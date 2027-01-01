//! Sting's voice: one oscillator of a table, a filter with an envelope that accents charge up, a drive and three effects that
//! know the note and the accent. What it plays, and when, [`crate::sting`] decides.
//!
//! The sound is the owner's choice of the listening pages of 31.12. and 1.1. (`examples/klang9.rs` holds the draft, and can
//! render both beside each other). The oscillator and the ladder run at twice the rate, so that what the filter bends does
//! not fold back; what moves slowly (the envelopes, the glide, the cutoff) is worked out once a frame.
use crate::distortion::{self, DistortionState};
use crate::filter::{self, FilterState};
use crate::fm_tables;
use crate::halfband::HalfBand;
use crate::sting_effects::{Place, Setting};
use crate::wavetable::FrameTable;
use std::f32::consts::{PI, TAU};
use std::sync::{Arc, OnceLock};

/// What WAVE offers: the acid pulse and saw, the tables made for bending, and three of the old Sting's own waves, made clean.
pub const WAVES: [&str; 15] = [
    "Acid",
    "Basic Shapes",
    "Fold",
    "Kick",
    "Stack",
    "Zap",
    "Deep",
    "Twist",
    "Metal",
    "Growl",
    "Vowels",
    "Scramble",
    "Mouth",
    "Snarl",
    "Feedback Saw",
];

/// What the filter can be: Filter One's in four kinds, and a ladder of Sting's own that gives way softly.
pub const FILTERS: [&str; 5] = ["Acid", "Ladder", "Clean", "Scream", "Vowel"];
pub const ACID: usize = 0;
pub const LADDER: usize = 1;
pub const CLEAN: usize = 2;
pub const SCREAM: usize = 3;
pub const VOWEL: usize = 4;

/// What DRIVE can be, each with the place of SHAPE in Distortion One that suits a bass line.
pub const DRIVES: [&str; 7] = ["Off", "Tube", "Transistor", "Clip", "Fold", "Bits", "Tear"];
/// The last is the gain that leaves a line as loud as without the drive at a third of the knob, so that a turn of the list
/// compares the sounds and not their levels; further up the knob it still gets louder.
const DRIVE_KINDS: [(usize, f32, f32); 7] = [
    (distortion::TUBE, 0.4, 1.0),
    (distortion::TUBE, 0.4, 0.457),
    (distortion::TRANSISTOR, 0.1, 0.72),
    (distortion::CLIP, 0.6, 0.555),
    (distortion::FOLD, 0.2, 0.24),
    (distortion::BITS, 0.7, 0.55),
    (distortion::TEAR, 0.4, 0.125),
];
/// The gain that makes the filters as loud as the ladder, in the order of [`FILTERS`]: the drives were chosen by ear behind
/// the ladder, and every filter drives them alike.
const FILTER_GAINS: [f32; 5] = [0.588, 1.0, 0.659, 1.088, 1.147];
/// What the voice is louder by at its end.
const LEVEL: f32 = 1.7;

/// A wave as the voice reads it: its table, and the gain that makes each of 33 places of it as loud as the next.
struct Wave {
    table: Arc<FrameTable>,
    levels: Vec<f32>,
}

/// App thread: every wave but the first. Built once for all Stings there are, when the first of them is made, so that the
/// audio thread can turn WAVE without waiting for one.
fn waves() -> &'static [Wave] {
    static BUILT: OnceLock<Vec<Wave>> = OnceLock::new();
    BUILT.get_or_init(|| {
        (1..WAVES.len())
            .map(|k| {
                let table = match k {
                    1 => fm_tables::table(fm_tables::BASIC),
                    12 => old("VOWEL"),
                    13 => old("GROWL"),
                    14 => old("FB SAW"),
                    _ => {
                        // By its name: the list of tables has an order of its own.
                        let name = if k == 11 { "Phase Scramble" } else { WAVES[k] };
                        let number = fm_tables::OFFERED
                            .into_iter()
                            .find(|&n| fm_tables::name(n) == name)
                            .expect("a table of that name");
                        fm_tables::table(number)
                    }
                };
                let levels = even(&table);
                Wave { table, levels }
            })
            .collect()
    })
}

fn saw() -> &'static FrameTable {
    static SAW: OnceLock<FrameTable> = OnceLock::new();
    SAW.get_or_init(|| {
        let cycle = (0..2048)
            .map(|i| 1.0 - 2.0 * (i as f32 + 0.5) / 2048.0)
            .collect();
        FrameTable::from_cycles(&[cycle]).expect("a saw")
    })
}

/// One of the old Sting's waves as a clean table of 33 places, without what folded back in it.
fn old(name: &str) -> Arc<FrameTable> {
    let bank = crate::transistor_bass::BANKS
        .iter()
        .position(|b| *b == name)
        .expect("a bank of that name") as u8;
    let cycles: Vec<Vec<f32>> = (0..=32)
        .map(|k| {
            let w = k as f32 / 32.0;
            (0..2048)
                .map(|i| crate::transistor_bass::wave_picture(bank, w, 0.0, i as f32 / 2048.0))
                .collect()
        })
        .collect();
    Arc::new(FrameTable::from_cycles(&cycles).expect("a wave"))
}

/// What evens a table's loudness out, by its partials up to the 24th, the lows counted less.
fn even(table: &FrameTable) -> Vec<f32> {
    const N: usize = 512;
    let (sin, cos): (Vec<f32>, Vec<f32>) = (0..N)
        .map(|i| (TAU * i as f32 / N as f32).sin_cos())
        .unzip();
    (0..=32)
        .map(|k| {
            let pair = table.pair(0, k as f32 / 32.0);
            let x: Vec<f32> = (0..N).map(|i| pair.read((i as u32) << 23)).collect();
            let mut sum = 0.0;
            for h in 1..=24 {
                let (mut a, mut b) = (0.0, 0.0);
                for (i, v) in x.iter().enumerate() {
                    a += v * cos[h * i % N];
                    b += v * sin[h * i % N];
                }
                sum += (a * a + b * b) / (256.0 * 256.0) * (0.5 + 0.12 * h as f32).min(1.4);
            }
            (0.55 / sum.sqrt().max(0.05)).clamp(0.4, 2.5)
        })
        .collect()
}

/// One cycle of wave `wave` at SHAPE `shape` for a picture, `phase` in 0 … 1. App thread.
pub fn picture(wave: usize, shape: f32, phase: f32) -> f32 {
    let at = (phase.rem_euclid(1.0) * 4_294_967_000.0) as u32;
    match wave.checked_sub(1).and_then(|k| waves().get(k)) {
        Some(w) => w.table.pair(3, shape).read(at),
        None => {
            let pair = saw().pair(3, 0.0);
            let s = pair.read(at);
            let pulse = 0.85 * (s - pair.read(at.wrapping_add(1 << 31)));
            pulse + (s - pulse) * shape
        }
    }
}

/// A one-pole filter.
#[derive(Clone, Copy, Default)]
struct Pole {
    z: f32,
}

impl Pole {
    fn low(&mut self, x: f32, g: f32) -> f32 {
        let v = (x - self.z) * g;
        let y = v + self.z;
        self.z = y + v;
        y
    }
    fn high(&mut self, x: f32, g: f32) -> f32 {
        x - self.low(x, g)
    }
}

/// [`Pole`]'s factor for a corner at `hz`.
fn corner(hz: f32, fs: f32) -> f32 {
    let g = (PI * (hz / fs).min(0.49)).tan();
    g / (1.0 + g)
}

/// The 303's ladder, but its input gives way softly, a little more on one side, as diodes do.
#[derive(Clone, Copy, Default)]
struct Ladder {
    y: [f32; 4],
    hp: Pole,
}

/// What of the ladder hangs on the cutoff and the resonance.
#[derive(Clone, Copy, Default)]
struct Rung {
    b: f32,
    back: f32,
    gain: f32,
}

impl Rung {
    fn new(fc: f32, r: f32, fs: f32) -> Self {
        let x = f64::from(fc) * std::f64::consts::FRAC_1_SQRT_2 / f64::from(fs);
        let b = (0.000_455_223_46 + 6.192_218_9 * x) / (1.0 + 12.358_354 * x + 4.415_634_5 * x * x);
        let k = (((((x + 7198.6997) * x - 5837.7917) * x - 476.47308) * x + 614.95611) * x
            + 213.87126)
            * x
            + 16.998792;
        let r64 = f64::from(r);
        let g = ((k / 17.0 - 1.0) * r64 + 1.0) * (1.0 + r64);
        Self {
            b: b as f32,
            back: k as f32 * r,
            gain: 2.0 * g as f32,
        }
    }
}

/// How the ladder's input gives way.
#[derive(Clone, Copy, Default)]
struct Warm {
    room: f32,
    lean: f32,
    /// What leaning makes of silence.
    rest: f32,
}

impl Warm {
    fn new(warm: f32) -> Self {
        let mut new = Self {
            room: 4.0 - 3.0 * warm,
            lean: 0.12 * warm,
            rest: 0.0,
        };
        new.rest = new.bent(new.lean);
        new
    }

    fn bent(self, v: f32) -> f32 {
        self.room * (v / self.room).tanh()
    }
}

/// What a number was last worked out to be, for one that seldom moves.
#[derive(Clone, Copy)]
struct Memo {
    from: f32,
    is: f32,
}

impl Memo {
    const NONE: Self = Self {
        from: f32::NAN,
        is: 0.0,
    };

    fn of(&mut self, from: f32, work: impl Fn(f32) -> f32) -> f32 {
        if from != self.from {
            *self = Self {
                from,
                is: work(from),
            };
        }
        self.is
    }
}

impl Ladder {
    fn run(&mut self, input: f32, rung: Rung, warm: Warm, low: f32) -> f32 {
        let u = input - self.hp.high(rung.back * self.y[3], low);
        let y0 = warm.bent(u + warm.lean) - warm.rest;
        let b = rung.b;
        let [y1, y2, y3, y4] = &mut self.y;
        *y1 += 2.0 * b * (y0 - *y1 + *y2);
        *y2 += b * (*y1 - 2.0 * *y2 + *y3);
        *y3 += b * (*y2 - 2.0 * *y3 + *y4);
        *y4 += b * (*y3 - 2.0 * *y4);
        rung.gain * *y4
    }
}

/// The knobs of SOUND, each 0 … 1, and the choices beside them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sound {
    pub wave: usize,
    pub shape: f32,
    pub sub: f32,
    pub thick: f32,
    pub glide: f32,
    pub filter: usize,
    pub cutoff: f32,
    pub reso: f32,
    pub env: f32,
    pub attack: f32,
    pub decay: f32,
    pub accent: f32,
    /// 0 round, 1 snappy.
    pub bite: f32,
    pub drive: usize,
    pub amount: f32,
}

impl Default for Sound {
    fn default() -> Self {
        Self {
            wave: 0,
            shape: 1.0,
            sub: 0.0,
            thick: 0.0,
            glide: 0.5,
            filter: ACID,
            cutoff: 0.58,
            reso: 0.8,
            env: 0.65,
            attack: 0.0,
            decay: 0.45,
            accent: 0.5,
            bite: 0.3,
            drive: 0,
            amount: 0.35,
        }
    }
}

impl Sound {
    /// The knobs that glide, in the order of [`Voice::now`].
    fn knobs(&self) -> [f32; 7] {
        [
            self.cutoff,
            self.reso,
            self.shape,
            self.env,
            self.sub,
            self.thick,
            self.accent,
        ]
    }
}

/// The cutoff at rest of CUTOFF `v`: 30 Hz … 6 kHz, and the envelope opens it from there.
pub fn cutoff_hz(v: f32) -> f32 {
    30.0 * 200.0_f32.powf(v.max(0.0).powf(1.5))
}

/// Where CUTOFF stands for `hz`: [`cutoff_hz`] the other way round.
pub fn cutoff_of(hz: f32) -> f32 {
    ((hz / 30.0).max(1.0).ln() / 200.0_f32.ln())
        .powf(1.0 / 1.5)
        .min(1.0)
}

/// By how many octaves the envelope opens the filter at its top, without an accent.
pub fn env_octaves(env: f32) -> f32 {
    5.5 * env
}

/// How many octaves a single full accent adds at its top.
pub fn accent_octaves(accent: f32, reso: f32) -> f32 {
    accent * (0.8 + 0.35 * (1.0 + 0.9 * reso))
}

/// A tenth is left after `seconds`: what is left after a frame.
fn fall(seconds: f32, fs: f32) -> f32 {
    0.1_f32.powf(1.0 / (fs * seconds))
}

/// What of [`Sound`] and the rate is worked out when a knob moves, not for every frame.
#[derive(Clone, Copy, Default)]
struct Worked {
    /// How much of the envelope is left after a frame, without an accent and with a full one.
    decay: [f32; 2],
    glide: f32,
    attack: f32,
    quick: f32,
    slow: f32,
    up: f32,
    down: f32,
    accent: f32,
    charge: [f32; 2],
    flash: f32,
    knobs: f32,
}

/// How many frames the filter of Filter One keeps its cutoff.
const FILTER_EVERY: u32 = 8;
/// The voice sleeps once it is quieter than this.
const SILENCE: f32 = 1e-6;

pub struct Voice {
    fs: f32,
    sound: Sound,
    worked: Worked,
    now: [f32; 7],
    /// Knobs jump to their places until the first note.
    fresh: bool,
    phases: [u32; 3],
    sub: u32,
    ladders: [Ladder; 2],
    before: [Pole; 2],
    after: [Pole; 2],
    /// The corners of the three high-passes around the ladder, and of the one before it.
    corners: [f32; 3],
    down: [HalfBand; 2],
    house: FilterState,
    house_knobs: [f32; filter::PARAMS],
    every: u32,
    drive: DistortionState,
    pitch: f32,
    target: f32,
    sliding: bool,
    open: bool,
    hit: bool,
    meg: f32,
    veg: f32,
    vca: f32,
    charge: f32,
    slow: f32,
    accent: f32,
    accent_now: f32,
    flash: f32,
    places: [Place; 3],
    settings: [Setting; 3],
    /// Frames since anything was heard.
    idle: u32,
    /// The pitch in Hz, and CUTOFF in Hz ([`cutoff_hz`]).
    hz: Memo,
    cutoff: Memo,
}

impl Voice {
    /// App thread.
    pub fn new(fs: f32) -> Self {
        waves();
        saw();
        let high = 2.0 * fs;
        let sound = Sound::default();
        let house_knobs = house(ACID);
        let mut voice = Self {
            fs,
            sound,
            worked: Worked::default(),
            now: sound.knobs(),
            fresh: true,
            phases: [0, 0x3000_0000, 0x9500_0000],
            sub: 0,
            ladders: [Ladder::default(); 2],
            before: [Pole::default(); 2],
            after: [Pole::default(); 2],
            corners: [corner(25.0, high), corner(30.0, high), corner(28.0, high)],
            down: [HalfBand::new(); 2],
            house: FilterState::new(&house_knobs, fs),
            house_knobs,
            every: 0,
            drive: DistortionState::steady(&dials(&sound), fs),
            pitch: 0.0,
            target: 0.0,
            sliding: false,
            open: false,
            hit: false,
            meg: 0.0,
            veg: 0.0,
            vca: 0.0,
            charge: 0.0,
            slow: 0.0,
            accent: 0.0,
            accent_now: 0.0,
            flash: 0.0,
            places: std::array::from_fn(|_| Place::new(fs)),
            settings: [Setting::default(); 3],
            idle: u32::MAX,
            hz: Memo::NONE,
            cutoff: Memo::NONE,
        };
        voice.work();
        voice
    }

    pub fn reset(&mut self) {
        let phases = [0, 0x3000_0000, 0x9500_0000];
        (self.phases, self.sub, self.fresh) = (phases, 0, true);
        self.ladders = [Ladder::default(); 2];
        self.before = [Pole::default(); 2];
        self.after = [Pole::default(); 2];
        self.down.iter_mut().for_each(HalfBand::reset);
        self.house.reset();
        self.drive.reset();
        (self.pitch, self.target) = (0.0, 0.0);
        (self.sliding, self.open, self.hit) = (false, false, false);
        (self.meg, self.veg, self.vca, self.slow) = (0.0, 0.0, 0.0, 0.0);
        (self.charge, self.accent, self.accent_now, self.flash) = (0.0, 0.0, 0.0, 0.0);
        self.places.iter_mut().for_each(Place::clear);
        self.idle = u32::MAX;
    }

    fn work(&mut self) {
        let (s, fs) = (&self.sound, self.fs);
        let time = 0.03 * 72f32.powf(s.decay);
        self.worked = Worked {
            decay: [1.0, 1.0 - 0.6 * s.accent].map(|by| fall(time * by, fs)),
            glide: 1.0 - fall(0.005 * 100f32.powf(s.glide), fs),
            attack: if s.attack > 0.0 {
                1.0 / (1.0 + 0.2 * s.attack * s.attack * fs)
            } else {
                1.0
            },
            quick: 1.0 - fall(0.0008, fs),
            slow: fall(1.4, fs),
            up: 1.0 - fall(0.0025, fs),
            down: 1.0 - fall(0.012, fs),
            accent: 1.0 - fall(0.004, fs),
            charge: [1.0 - fall(0.35, fs), 1.0 - fall(0.55, fs)],
            flash: (-1.0 / (fs * 0.09)).exp(),
            knobs: 1.0 - (-192.4 / fs).exp(),
        };
    }

    pub fn set(&mut self, sound: &Sound, fx: &[Setting; 3]) {
        if *sound != self.sound {
            let was = std::mem::replace(&mut self.sound, *sound);
            self.work();
            if was.filter != sound.filter {
                self.house_knobs = house(sound.filter);
                self.every = 0;
                self.house.reset();
                self.ladders = [Ladder::default(); 2];
            }
            if (was.drive, was.amount) != (sound.drive, sound.amount) {
                self.drive.refresh(&dials(sound), self.fs);
                if was.drive == 0 {
                    self.drive.reset();
                }
            }
        }
        for ((place, now), new) in self.places.iter_mut().zip(&mut self.settings).zip(fx) {
            if now.kind != new.kind {
                place.clear();
            }
            *now = *new;
        }
    }

    /// Plays `key`: struck with `accent` (0 … 1) and as hard as `hard`, or slid into from the note that sounds.
    pub fn note(&mut self, key: f32, accent: f32, hard: f32, slid: bool) {
        self.target = key;
        if self.pitch == 0.0 || self.idle > 0 {
            self.pitch = key;
        }
        self.sliding = slid;
        if !slid {
            self.meg = 0.55 + 0.45 * hard;
            self.veg = hard;
            self.accent = accent;
            self.flash = self.flash.max(accent);
            self.hit = accent > 0.0;
        }
        (self.open, self.idle) = (true, 0);
    }

    /// Strikes the note that sounds once more, for a roll.
    pub fn again(&mut self, hard: f32) {
        (self.meg, self.veg, self.open, self.idle) = (hard, hard, true, 0);
    }

    pub fn close(&mut self) {
        (self.open, self.hit) = (false, false);
    }

    /// The envelope now, for the picture of the filter (0 … 1), and the cutoff it gives in Hz.
    pub fn place(&self) -> [f32; 2] {
        if self.idle > 0 {
            return [0.0, cutoff_hz(self.now[0])];
        }
        [
            self.slow,
            self.cutoff_at(self.slow, cutoff_hz(self.now[0])).0,
        ]
    }

    /// The pitch in Hz.
    fn hz(&mut self) -> f32 {
        self.hz
            .of(self.pitch, |pitch| 440.0 * ((pitch - 81.0) / 12.0).exp2())
    }

    /// The cutoff and the resonance with the envelope at `form`; at rest it is at `closed` Hz.
    fn cutoff_at(&self, form: f32, closed: f32) -> (f32, f32) {
        let [_, reso, _, env, _, _, accent] = self.now;
        let fill = self.meg * self.accent * accent;
        let octaves = 5.5 * env * form
            + 0.8 * fill
            + self.charge * (1.0 + 0.9 * reso)
            + (self.pitch - 50.0) / 36.0;
        let fc = (closed * octaves.exp2()).clamp(20.0, 19_000.0);
        (fc, (reso + 0.08 * self.accent_now).min(1.0) * 0.97)
    }

    /// Adds the voice to `left` and `right`; a sixteenth is `step` frames long.
    pub fn process(&mut self, left: &mut [f32], right: &mut [f32], step: f32) {
        // Nothing sounds, and every echo has died away.
        if self.idle > (4.0 * self.fs) as u32 {
            return;
        }
        let high = 2.0 * self.fs;
        let w = self.worked;
        let sound = self.sound;
        let wave = sound.wave.checked_sub(1).and_then(|k| waves().get(k));
        let ladder = sound.filter == LADDER;
        let filter_gain = FILTER_GAINS[sound.filter.min(FILTERS.len() - 1)];
        let goal = sound.knobs();
        if std::mem::take(&mut self.fresh) {
            self.now = goal;
        }
        for (left, right) in left.iter_mut().zip(right) {
            for (a, b) in self.now.iter_mut().zip(goal) {
                *a += (b - *a) * w.knobs;
            }
            let mut y = [0.0f32; 2];
            if self.open || self.vca > SILENCE {
                y = self.tone(wave, ladder, high, &w).map(|v| v * filter_gain);
                if sound.drive > 0 {
                    // An accent goes into it harder.
                    let push = 1.0 + 0.5 * self.accent_now;
                    let (l, r) = self.drive.process_frame(y[0] * push, y[1] * push);
                    let even = DRIVE_KINDS[sound.drive.min(DRIVE_KINDS.len() - 1)].2;
                    y = [l * even, r * even];
                }
            }
            y = y.map(|v| v * LEVEL);
            self.flash *= w.flash;
            let hz = self.hz();
            for (place, set) in self.places.iter_mut().zip(&self.settings) {
                y = place.run(set, y, hz, self.flash, self.open && self.hit, step);
            }
            if y[0].abs() + y[1].abs() > SILENCE || self.open {
                self.idle = 0;
            } else {
                self.idle = self.idle.saturating_add(1);
            }
            *left += y[0];
            *right += y[1];
        }
    }

    /// A frame of the voice before its drive.
    fn tone(&mut self, wave: Option<&Wave>, ladder: bool, high: f32, w: &Worked) -> [f32; 2] {
        let [_, reso, shape, env, sub_much, thick, accent] = self.now;
        let sound = self.sound;
        let glide = if self.sliding { w.glide } else { w.quick };
        self.pitch += (self.target - self.pitch) * glide;
        let hz = self.hz();
        // An accent makes the envelope shorter, by its strength.
        self.meg *= w.decay[0] + (w.decay[1] - w.decay[0]) * self.accent;
        self.veg *= w.slow;
        self.slow += (self.meg - self.slow) * w.attack;
        // Bite: a steeper start of the fall.
        let form = self.slow + sound.bite * (self.slow * self.slow - self.slow);
        // One accent after another rises higher, as in the 303.
        let much = self.accent * accent;
        let fill = self.meg * much;
        self.charge += if fill > self.charge {
            (1.5 * fill - self.charge) * w.charge[0]
        } else {
            -self.charge * w.charge[1]
        };
        self.accent_now += (much - self.accent_now) * w.accent;
        let closed = self.cutoff.of(self.now[0], cutoff_hz);
        let (fc, r) = self.cutoff_at(form, closed);
        // ENV opens a table as well as the filter, or it would stand still while the note falls.
        let place = match wave {
            Some(_) => (shape + env * form).clamp(0.0, 1.0),
            None => shape,
        };
        let level = FrameTable::level_for(hz, high);
        let (gain, pair, pulse) = match wave {
            Some(wave) => {
                let x = 32.0 * place;
                let i = (x as usize).min(31);
                let g = wave.levels[i] + (wave.levels[i + 1] - wave.levels[i]) * (x - i as f32);
                (1.25 * g, wave.table.pair(level, place), false)
            }
            None => (1.0, saw().pair(level, 0.0), true),
        };
        let one = |phase: &mut u32, hz: f32| {
            let s = pair.read(*phase);
            let v = if pulse {
                let pulse = 0.85 * (s - pair.read(phase.wrapping_add(1 << 31)));
                pulse + (s - pulse) * place
            } else {
                gain * s
            };
            *phase = phase.wrapping_add((hz / high * 4_294_967_296.0) as u32);
            v
        };
        // The gate rises in a millisecond and falls in six, a curve without a corner.
        let level = if self.open {
            self.veg * (0.7 + (0.5 + 0.25 * sound.bite) * self.accent_now)
        } else {
            0.0
        };
        let to = if level > self.vca { w.up } else { w.down };
        self.vca += (level - self.vca) * to;
        let rung = if ladder {
            Rung::new(fc, r, high)
        } else {
            Rung::default()
        };
        // Near its own ringing the ladder is clearer when it is driven less.
        let warm = 0.6 - 0.25 * ((reso - 0.8) * 5.0).clamp(0.0, 1.0);
        let push = 1.0 + 0.5 * self.accent_now * warm;
        let warm = if ladder {
            Warm::new(warm)
        } else {
            Warm::default()
        };
        let stereo = thick > 1e-3;
        let (up, low) = if stereo {
            let cents = 0.004 + 0.016 * thick;
            (hz * cents.exp2(), hz * (-cents).exp2())
        } else {
            (hz, hz)
        };
        let t = 0.8 * thick;
        let share = 1.0 / (1.0 + t * t).sqrt();
        let mut y = [0.0f32; 2];
        let mut sub = [0.0f32; 2];
        for (half, sub) in sub.iter_mut().enumerate() {
            let mid = one(&mut self.phases[0], hz);
            let x = if stereo {
                let a = one(&mut self.phases[1], up);
                let b = one(&mut self.phases[2], low);
                [(mid + t * a) * share, (mid + t * b) * share]
            } else {
                [mid; 2]
            };
            self.sub = (self.sub).wrapping_add((0.5 * hz / high * 4_294_967_296.0) as u32);
            if sub_much > 1e-3 {
                let s = (TAU * (self.sub as f32 / 4_294_967_296.0)).sin();
                *sub = 0.9 * (1.6 * s).tanh() * sub_much;
            }
            for c in 0..if stereo { 2 } else { 1 } {
                let v = if ladder {
                    let input = self.before[c].high(x[c], self.corners[0]) * push;
                    let v = self.ladders[c].run(input, rung, warm, self.corners[1]);
                    let v = self.after[c].high(v, self.corners[2]);
                    self.vca * (v + *sub) * 0.25
                } else {
                    x[c]
                };
                y[c] = if half == 0 {
                    v
                } else {
                    self.down[c].down(y[c], v)
                };
            }
        }
        if !stereo {
            y[1] = y[0];
            // So that THICK opens without a click.
            self.ladders[1] = self.ladders[0];
            self.before[1] = self.before[0];
            self.after[1] = self.after[0];
            self.down[1] = self.down[0];
        }
        if !ladder {
            if self.every == 0 {
                self.house_knobs[filter::CUTOFF] =
                    ((fc / 20.0).ln() / 1000f32.ln()).clamp(0.0, 1.0);
                self.house_knobs[filter::RESO] = 0.75 * r;
                self.house.refresh(&self.house_knobs, self.fs);
            }
            self.every = (self.every + 1) % FILTER_EVERY;
            let (l, r) = self.house.process_frame(0.5 * y[0], 0.5 * y[1]);
            let low = 0.125 * (sub[0] + sub[1]);
            y = [l, r].map(|v| self.vca * (0.5 * v + low));
        }
        y
    }
}

/// Filter `kind` with its cutoff at `hz`, for a picture: how loud a pitch comes out of it. App thread.
pub fn filter_picture(kind: usize, reso: f32, hz: f32) -> filter::Setup {
    let mut p = house(kind);
    p[filter::CUTOFF] = ((hz / 20.0).ln() / 1000f32.ln()).clamp(0.0, 1.0);
    p[filter::RESO] = 0.75 * reso;
    if kind == LADDER {
        p[filter::CHARACTER] = filter::LADDER as f32 / (filter::CHARACTERS.len() - 1) as f32;
    }
    filter::Setup::new(&p, 0.0, 48_000.0)
}

/// Filter One's knobs for filter `kind` of [`FILTERS`].
fn house(kind: usize) -> [f32; filter::PARAMS] {
    let mut p = filter::DEFAULTS;
    let (of, character) = match kind {
        CLEAN => (filter::LOW_PASS, filter::CLEAN),
        SCREAM => (filter::LOW_PASS, filter::SCREAM),
        VOWEL => (filter::VOWEL, filter::CLEAN),
        _ => (filter::LOW_PASS, filter::ACID),
    };
    filter::set_kind(&mut p, of);
    p[filter::CHARACTER] = character as f32 / (filter::CHARACTERS.len() - 1) as f32;
    (p[filter::SHAPE], p[filter::OPTION]) = (filter::shape_rest(of), 0.5);
    p
}

/// Distortion One's knobs for DRIVE: one stage, the choice and the knob.
fn dials(sound: &Sound) -> [f32; distortion::PARAMS] {
    let (kind, shape, _) = DRIVE_KINDS[sound.drive.min(DRIVE_KINDS.len() - 1)];
    let mut p = distortion::DEFAULTS;
    (p[distortion::ON_A], p[distortion::ON_B]) = (1.0, 0.0);
    p[distortion::TYPE_A] = kind as f32 / (distortion::TYPES.len() - 1) as f32;
    (p[distortion::DRIVE], p[distortion::SHAPE]) = (sound.amount, shape);
    p[distortion::MIX] = 1.0;
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sting_effects as e;

    const FS: f32 = 48_000.0;
    const STEP: f32 = 5400.0;

    /// Eight sixteenths, the first and the fifth accented, the third slid into the fourth.
    fn bar(voice: &mut Voice) -> Vec<[f32; 2]> {
        let mut out = Vec::new();
        for (k, key) in [50.0, 50.0, 62.0, 53.0, 50.0, 57.0, 50.0, 62.0]
            .into_iter()
            .enumerate()
        {
            voice.note(key, f32::from(u8::from(k % 4 == 0)), 1.0, k == 3);
            for part in 0..2 {
                if part == 1 && k != 2 {
                    voice.close();
                }
                let n = STEP as usize / 2;
                let (mut l, mut r) = (vec![0.0; n], vec![0.0; n]);
                voice.process(&mut l, &mut r, STEP);
                out.extend(l.into_iter().zip(r).map(|(l, r)| [l, r]));
            }
        }
        out
    }

    fn rms(x: &[[f32; 2]]) -> f32 {
        (x.iter().map(|v| v[0] * v[0] + v[1] * v[1]).sum::<f32>() / (2 * x.len()) as f32).sqrt()
    }

    const DRY: [Setting; 3] = [Setting {
        kind: 0,
        knobs: [0.5; 4],
    }; 3];

    #[test]
    fn every_wave_filter_and_drive_sounds_and_none_runs_away() {
        let mut heard: Vec<(String, f32)> = Vec::new();
        let mut voice = Voice::new(FS);
        let base = Sound::default();
        let mut play = |name: String, sound: Sound| {
            voice.reset();
            voice.set(&sound, &DRY);
            let x = bar(&mut voice);
            let top = x.iter().flatten().fold(0.0f32, |t, v| t.max(v.abs()));
            assert!(top.is_finite() && top < 1.5, "{name}: {top}");
            heard.push((name, 20.0 * rms(&x).log10()));
        };
        for (k, name) in WAVES.iter().enumerate() {
            play(
                (*name).into(),
                Sound {
                    wave: k,
                    shape: if k == 0 { 1.0 } else { 0.1 },
                    ..base
                },
            );
        }
        for (k, name) in FILTERS.iter().enumerate() {
            play(format!("filter {name}"), Sound { filter: k, ..base });
            let edge = Sound {
                filter: k,
                reso: 1.0,
                cutoff: 1.0,
                env: 1.0,
                accent: 1.0,
                bite: 1.0,
                thick: 1.0,
                sub: 1.0,
                ..base
            };
            play(format!("filter {name}, all open"), edge);
        }
        for (k, name) in DRIVES.iter().enumerate() {
            play(format!("drive {name}"), Sound { drive: k, ..base });
        }
        println!("{heard:.1?}");
        for (name, db) in &heard {
            // Turning a list compares sounds, not levels.
            if !name.ends_with("open") {
                assert!((-31.5..-25.0).contains(db), "{name}: {db} dB");
            }
        }
    }

    #[test]
    fn every_effect_changes_the_sound_with_every_knob_and_falls_silent() {
        let mut voice = Voice::new(FS);
        let sound = Sound::default();
        let mut play = |kind: usize, knobs: [f32; 4]| {
            voice.reset();
            let mut fx = DRY;
            fx[1] = Setting { kind, knobs };
            voice.set(&sound, &fx);
            let x = bar(&mut voice);
            voice.close();
            let n = 12 * FS as usize;
            let (mut l, mut r) = (vec![0.0; n], vec![0.0; n]);
            voice.process(&mut l, &mut r, STEP);
            let end = l[n - 4800..].iter().fold(0.0f32, |t, v| t.max(v.abs()));
            assert!(end < 1e-3, "{}: {end}", e::KINDS[kind]);
            x
        };
        let dry = play(0, [0.5; 4]);
        for kind in 1..e::KINDS.len() {
            let rest = play(kind, e::RESTS[kind]);
            let name = e::KINDS[kind];
            let db = 20.0 * (rms(&rest) / rms(&dry)).log10();
            println!("{name}: {db:.1} dB");
            assert!(db.abs() < 4.5, "{name}: {db} dB louder");
            for k in 0..4 {
                let mut knobs = e::RESTS[kind];
                knobs[k] = if knobs[k] > 0.5 { 0.0 } else { 1.0 };
                let other = play(kind, knobs);
                let apart: Vec<[f32; 2]> = (rest.iter().zip(&other))
                    .map(|(a, b)| [a[0] - b[0], a[1] - b[1]])
                    .collect();
                assert!(rms(&apart) > 0.02 * rms(&rest), "{name}, knob {k}");
            }
        }
    }

    /// One ear alone, or a phone's speaker, keeps what WIDENER and THICK spread.
    #[test]
    fn what_is_wide_stays_whole_in_mono() {
        let mut voice = Voice::new(FS);
        let mut level = |thick: f32, kind: usize| {
            voice.reset();
            let mut fx = DRY;
            fx[0] = Setting {
                kind,
                knobs: [0.5, 0.5, 0.0, 1.0],
            };
            let sound = Sound {
                thick,
                ..Sound::default()
            };
            voice.set(&sound, &fx);
            let x = bar(&mut voice);
            let mono: Vec<[f32; 2]> = x.iter().map(|v| [0.5 * (v[0] + v[1]); 2]).collect();
            20.0 * (rms(&mono) / rms(&x)).log10()
        };
        assert!(level(0.0, 0) > -0.01);
        assert!(level(1.0, 0) > -2.0);
        assert!(level(0.0, e::WIDENER) > -3.0);
    }

    #[test]
    fn accents_in_a_row_rise_and_their_strength_counts() {
        let top = |accents: [f32; 4]| {
            let mut voice = Voice::new(FS);
            voice.set(&Sound::default(), &DRY);
            let mut tops = Vec::new();
            for a in accents {
                voice.note(50.0, a, 1.0, false);
                let mut top = 0.0f32;
                for _ in 0..40 {
                    let (mut l, mut r) = ([0.0; 64], [0.0; 64]);
                    voice.process(&mut l, &mut r, STEP);
                    top = top.max(voice.place()[1]);
                }
                voice.close();
                tops.push(top);
            }
            tops
        };
        let all = top([1.0; 4]);
        assert!(all[1] > all[0] && all[2] > all[1], "{all:?}");
        let some = top([0.5; 4]);
        let none = top([0.0; 4]);
        assert!(all[0] > some[0] && some[0] > none[0]);
    }

    #[test]
    fn a_slide_goes_there_without_a_strike() {
        let mut voice = Voice::new(FS);
        voice.set(&Sound::default(), &DRY);
        let run = |voice: &mut Voice, n: usize| {
            let (mut l, mut r) = (vec![0.0; n], vec![0.0; n]);
            voice.process(&mut l, &mut r, STEP);
        };
        voice.note(50.0, 0.0, 1.0, false);
        run(&mut voice, 4800);
        let before = voice.meg;
        voice.note(62.0, 1.0, 1.0, true);
        run(&mut voice, 480);
        assert!(voice.meg < before);
        assert!(voice.pitch > 50.5 && voice.pitch < 61.5, "{}", voice.pitch);
        run(&mut voice, 24_000);
        assert!((voice.pitch - 62.0).abs() < 0.05);
    }
}
