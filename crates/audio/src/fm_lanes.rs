//! What the MOD bar's FM does to every instrument that is not a Wavetable Osc (owner, 29.12.: chords key by key).
//!
//! [`crate::fm_carrier`] bends an instrument's whole output, so that a chord is bent by the sum of its keys' tones and rings
//! with their differences. Here every key has a lane: an instrument of its own, a delay line, and the tone's voice of that
//! key, which nothing else hears. An instrument whose keys hang together ([`Instrument::keys_meet`]: one voice, a glide, an
//! arpeggio) keeps to the first lane, bent by the newest key held.
//!
//! The delay is read as [`crate::fm_carrier`] does (its docs say what that sounds like), and cleaner: the tone comes at the
//! line's own rate, and where the reading runs faster than the line can carry, it takes the mean of what it runs over
//! instead of single samples, which is what would fold back.
//!
//! Real time: everything is allocated at construction; a lane that has gone silent rests.

use std::sync::Arc;

use crate::ProcessContext;
use crate::fm_carrier::{MAX_INDEX, MAX_WIDE, MIN_CENTRE, SWING_KEY, SWING_SECONDS, glide};
use crate::fm_mod::{FM_RELEASE_SECONDS, FmLink, FmSettings};
use crate::halfband::HalfBand;
use crate::instrument::Instrument;
use crate::wavetable_osc::{MAX_VOICES, envelope_seconds};

/// The lanes of an instrument whose keys do not meet.
pub const LANES: usize = 8;
/// The most frames at a time.
const CHUNK: usize = 128;
/// The highest rate of the lines, against the engine's.
const RATE: usize = 4;
/// How long a lane has to be silent to rest, in seconds (an echo may still come), and how quiet that is.
const REST_S: f32 = 4.0;
const REST: f32 = 1e-6;

/// One side of a lane: the signal at the high rate, and its running sum.
struct Line {
    buf: Box<[f32]>,
    sum: Box<[f64]>,
    at: usize,
    up: [HalfBand; 3],
    down: [HalfBand; 3],
}

impl Line {
    fn new(len: usize) -> Self {
        let len = len.next_power_of_two();
        Self {
            buf: vec![0.0; len].into_boxed_slice(),
            sum: vec![0.0; len].into_boxed_slice(),
            at: 0,
            up: [HalfBand::new(); 3],
            down: [HalfBand::new(); 3],
        }
    }

    fn clear(&mut self) {
        self.buf.fill(0.0);
        self.sum.fill(0.0);
        for hb in self.up.iter_mut().chain(&mut self.down) {
            hb.reset();
        }
    }

    fn push(&mut self, x: f32) {
        // The sum up to the middle between this sample and the last (the trapezium's rule).
        let mask = self.buf.len() - 1;
        let (last, sum) = (self.buf[self.at], self.sum[self.at]);
        self.at = (self.at + 1) & mask;
        self.buf[self.at] = x;
        self.sum[self.at] = sum + 0.5 * f64::from(last + x);
    }

    /// The four samples around `delay` samples ago, and how far it is from the second to the third.
    fn around(&self, delay: f32) -> ([usize; 4], f32) {
        let mask = self.buf.len() - 1;
        let back = delay as usize;
        let of = |k: usize| self.at.wrapping_sub(k) & mask;
        let at = [of(back + 2), of(back + 1), of(back), of(back.max(1) - 1)];
        (at, 1.0 - (delay - back as f32))
    }

    fn read(&self, delay: f32) -> f32 {
        let (at, x) = self.around(delay);
        let [ym1, y0, y1, y2] = at.map(|k| self.buf[k]);
        let c1 = 0.5 * (y1 - ym1);
        let c2 = ym1 - 2.5 * y0 + 2.0 * y1 - 0.5 * y2;
        let c3 = 0.5 * (y2 - ym1) + 1.5 * (y0 - y1);
        ((c3 * x + c2) * x + c1) * x + y0
    }

    /// The sum of everything up to `delay` samples ago.
    fn upto(&self, delay: f32) -> f64 {
        let (at, x) = self.around(delay);
        let (y0, y1) = (self.buf[at[1]], self.buf[at[2]]);
        self.sum[at[1]] + f64::from(x * (y0 + 0.5 * x * (y1 - y0)))
    }

    /// What is read on the way from `last` samples ago (as it was before the newest sample came) to `delay`.
    fn pass(&self, last: f32, delay: f32) -> f32 {
        let last = last + 1.0;
        let way = last - delay;
        let share = (way.abs() - 1.0).clamp(0.0, 1.0);
        let near = if share < 1.0 { self.read(delay) } else { 0.0 };
        if share == 0.0 {
            return near;
        }
        let mean = ((self.upto(delay) - self.upto(last)) / f64::from(way)) as f32;
        near + (mean - near) * share
    }
}

struct Lane {
    inner: Box<dyn Instrument>,
    lines: [Line; 2],
    /// The keys held, the one that bends, and how hard it was struck.
    held: u128,
    key: u8,
    velocity: f32,
    env: f32,
    attacking: bool,
    /// It was struck again while it still sounded: a slow attack begins from nothing once more.
    again: bool,
    amount: f32,
    centre: f32,
    wide: f32,
    last: f32,
    /// How many frames it has been silent; it rests from [`REST_S`] on.
    still: u32,
    resting: bool,
    age: u32,
}

impl Lane {
    fn clear(&mut self) {
        for line in &mut self.lines {
            line.clear();
        }
        (self.env, self.attacking, self.again) = (0.0, false, false);
        self.amount = -1.0;
        (self.still, self.resting) = (0, true);
    }
}

/// The settings of a block, as every lane takes them.
#[derive(Clone, Copy)]
struct Block {
    settings: FmSettings,
    attack: f32,
    decay: f32,
    release: f32,
    amount_glide: f32,
    centre_glide: f32,
}

/// See the module.
pub struct FmLanes {
    lanes: Vec<Lane>,
    link: Arc<FmLink>,
    sample_rate: f32,
    scratch: [Box<[f32]>; 2],
    tones: Box<[f32]>,
    count: u32,
    /// When each key was struck last, and the lane that took it.
    struck: [u32; 128],
    newest: usize,
    rate: usize,
}

impl FmLanes {
    /// App thread: `all` the same instrument, once for every lane.
    pub fn new(all: Vec<Box<dyn Instrument>>, link: Arc<FmLink>, sample_rate: f32) -> Self {
        let sample_rate = sample_rate.max(1.0);
        let swing = 2.0 * MAX_WIDE * SWING_SECONDS * MAX_INDEX * sample_rate;
        let len = RATE * (swing as usize + 16);
        let lane = |inner| Lane {
            inner,
            lines: [Line::new(len), Line::new(len)],
            held: 0,
            key: 60,
            velocity: 1.0,
            env: 0.0,
            attacking: false,
            again: false,
            amount: -1.0,
            centre: MIN_CENTRE,
            wide: 1.0,
            last: MIN_CENTRE,
            still: 0,
            resting: true,
            age: 0,
        };
        Self {
            lanes: all.into_iter().map(lane).collect(),
            link,
            sample_rate,
            scratch: [(); 2].map(|()| vec![0.0; CHUNK].into_boxed_slice()),
            tones: vec![0.0; MAX_VOICES * CHUNK * RATE].into_boxed_slice(),
            count: 0,
            struck: [0; 128],
            newest: 0,
            rate: 1,
        }
    }

    /// The lane for a new `key`: its own again, one at rest, one whose keys are up, the oldest.
    fn lane_for(&self, key: u8) -> usize {
        if self.lanes.len() < 2 || self.lanes[0].inner.keys_meet() {
            return 0;
        }
        let own = |l: &Lane| !l.resting && l.key == key;
        (self.lanes.iter().position(own))
            .or_else(|| self.lanes.iter().position(|l| l.resting && l.held == 0))
            .or_else(|| {
                (0..self.lanes.len()).min_by_key(|&k| {
                    let l = &self.lanes[k];
                    (
                        l.held != 0,
                        l.still == 0,
                        u32::MAX - self.count.wrapping_sub(l.age),
                    )
                })
            })
            .unwrap_or(0)
    }

    /// One lane's `n` frames of `scratch`, bent by `tone`, into `left` and `right`.
    fn bend(
        lane: &mut Lane,
        (left, right): (&mut [f32], &mut [f32]),
        scratch: &[Box<[f32]>; 2],
        tone: Option<&[f32]>,
        rate: usize,
        (b, sample_rate): (Block, f32),
    ) {
        let s = &b.settings;
        let height = ((f32::from(lane.key) - 36.0) / 72.0).clamp(0.0, 1.0);
        let velocity = 1.0 - s.velocity * (1.0 - lane.velocity);
        let target = s.amount * s.multiplier * velocity * (1.0 - s.key_track * height);
        let wide = ((SWING_KEY - f32::from(lane.key)) / 12.0 * 0.7)
            .exp2()
            .clamp(0.25, MAX_WIDE);
        // An attack no longer than the fall goes on from where it is.
        lane.again &= b.attack < b.release;
        let most = (lane.lines[0].buf.len() - 8) as f32;
        for i in 0..left.len() {
            // It goes on after the key: the instrument's own release fades both (owner, 29.12.).
            lane.env = if lane.again {
                lane.again = lane.env > b.release;
                (lane.env - b.release).max(0.0)
            } else if lane.attacking {
                let rising = lane.env + b.attack;
                lane.attacking = rising < 1.0;
                rising.min(1.0)
            } else {
                lane.env - lane.env * b.decay
            };
            if lane.amount < 0.0 {
                // It starts from silence: at once where it belongs.
                (lane.amount, lane.wide) = (target, wide);
                lane.centre = MIN_CENTRE + target * wide * SWING_SECONDS * sample_rate;
                lane.last = lane.centre * rate as f32;
            }
            lane.amount += (target - lane.amount) * b.amount_glide;
            lane.wide += (wide - lane.wide) * b.centre_glide;
            let swing = lane.wide * SWING_SECONDS * sample_rate;
            lane.centre += (MIN_CENTRE + target * swing - lane.centre) * b.centre_glide;
            let reach = (lane.centre - MIN_CENTRE).max(0.0);
            let depth = lane.amount * lane.env * swing;
            let mut delays = [0.0; RATE];
            for (j, delay) in delays[..rate].iter_mut().enumerate() {
                let bent = tone.map_or(0.0, |t| depth * t[i * rate + j]);
                // PULSE leans to one side: past the line's end it would be cut.
                let bent = bent.clamp(-reach, 2.0 * reach);
                *delay = ((lane.centre + bent) * rate as f32).clamp(3.0, most);
            }
            for (c, out) in [&mut *left, &mut *right].into_iter().enumerate() {
                let x = scratch[c][i];
                let line = &mut lane.lines[c];
                let mut high = [x; RATE];
                if rate > 1 {
                    let [p, q] = line.up[0].up(x);
                    if rate == 2 {
                        high[..2].copy_from_slice(&[p, q]);
                    } else {
                        // One stage after the other: the second is one filter over both of the first's samples.
                        let [a, b] = line.up[1].up(p);
                        let [c, d] = line.up[1].up(q);
                        high = [a, b, c, d];
                    }
                }
                let mut last = lane.last;
                for (v, &delay) in high[..rate].iter_mut().zip(&delays) {
                    line.push(*v);
                    *v = line.pass(last, delay);
                    last = delay;
                }
                out[i] += match rate {
                    1 => high[0],
                    2 => line.down[0].down(high[0], high[1]),
                    _ => {
                        let p = line.down[1].down(high[0], high[1]);
                        let q = line.down[1].down(high[2], high[3]);
                        line.down[0].down(p, q)
                    }
                };
            }
            lane.last = delays[rate - 1];
        }
    }
}

impl Instrument for FmLanes {
    fn set_parameter(&mut self, index: usize, value: f32) {
        for lane in &mut self.lanes {
            lane.inner.set_parameter(index, value);
        }
    }

    fn note_on(&mut self, key: u8, velocity: f32, pan: f32) {
        self.count = self.count.wrapping_add(1);
        let at = self.lane_for(key);
        let count = self.count;
        if let Some(v) = self.struck.get_mut(usize::from(key)) {
            *v = count;
        }
        self.newest = at;
        let Some(lane) = self.lanes.get_mut(at) else {
            return;
        };
        if lane.held == 0 {
            (lane.attacking, lane.again) = (true, !lane.resting);
            if lane.resting {
                lane.env = 0.0;
            }
        }
        (lane.resting, lane.still, lane.age) = (false, 0, count);
        lane.held |= 1_u128.checked_shl(key.into()).unwrap_or(0);
        (lane.key, lane.velocity) = (key, velocity);
        lane.inner.note_on(key, velocity, pan);
    }

    fn note_off(&mut self, key: u8) {
        let bit = 1_u128.checked_shl(key.into()).unwrap_or(0);
        for lane in self.lanes.iter_mut().filter(|l| l.held & bit != 0) {
            lane.held &= !bit;
            // Back to the newest key still held.
            if lane.key == key && lane.held != 0 {
                let held = (0..128_u8).filter(|&k| lane.held >> k & 1 == 1);
                let newest = held.max_by_key(|&k| self.struck[usize::from(k)]);
                lane.key = newest.unwrap_or(key);
            }
            lane.inner.note_off(key);
        }
    }

    fn all_notes_off(&mut self) {
        for lane in &mut self.lanes {
            lane.held = 0;
            lane.inner.all_notes_off();
        }
    }

    fn reset(&mut self) {
        for lane in &mut self.lanes {
            lane.held = 0;
            lane.clear();
            lane.inner.reset();
        }
    }

    fn process(&mut self, left: &mut [f32], right: &mut [f32], context: ProcessContext) {
        let settings = self.link.settings();
        let rate = settings.oversample.min(RATE);
        if rate != self.rate {
            // Another rate: what the lines hold belongs to the old one.
            self.rate = rate;
            for lane in &mut self.lanes {
                lane.lines.iter_mut().for_each(Line::clear);
                lane.last = lane.centre * rate as f32;
            }
        }
        let sr = self.sample_rate;
        let block = Block {
            settings,
            attack: 1.0 / (envelope_seconds(settings.attack) * sr),
            decay: match settings.decay >= 0.995 {
                true => 0.0,
                false => (4.6 / (envelope_seconds(settings.decay) * sr)).min(1.0),
            },
            release: 1.0 / (FM_RELEASE_SECONDS * sr),
            amount_glide: glide(crate::fm_carrier::AMOUNT_GLIDE_SECONDS, sr),
            centre_glide: glide(crate::fm_carrier::CENTRE_GLIDE_SECONDS, sr),
        };
        let seconds = f64::from(1.0 / sr) * f64::from(context.tempo_bpm) / 60.0;
        let mut start = 0;
        for (left, right) in left.chunks_mut(CHUNK).zip(right.chunks_mut(CHUNK)) {
            let n = left.len();
            let heard = (self.lanes.iter().filter(|l| !l.resting))
                .fold(0, |all, l| all | 1_u128 << (l.key & 127));
            let keys = match self.link.modulator.lock() {
                Ok(mut modulator) => modulator.render_tone(n, rate, &mut self.tones, heard),
                Err(_) => [-1; MAX_VOICES],
            };
            let now = ProcessContext {
                start_beat: context.start_beat + start as f64 * seconds,
                ..context
            };
            for lane in self.lanes.iter_mut().filter(|l| !l.resting) {
                let [sl, sr_] = &mut self.scratch;
                sl[..n].fill(0.0);
                sr_[..n].fill(0.0);
                lane.inner.process(&mut sl[..n], &mut sr_[..n], now);
                let loud = |s: &[f32]| s[..n].iter().any(|v| v.abs() > REST);
                lane.still = match lane.held != 0 || loud(sl) || loud(sr_) {
                    true => 0,
                    false => lane.still + n as u32,
                };
                let slot = keys.iter().position(|&k| k == i16::from(lane.key));
                let part = n * rate;
                let tone = slot.map(|s| &self.tones[s * part..(s + 1) * part]);
                Self::bend(
                    lane,
                    (&mut *left, &mut *right),
                    &self.scratch,
                    tone,
                    rate,
                    (block, sr),
                );
                if lane.still as f32 > REST_S * sr {
                    lane.clear();
                }
            }
            start += n;
        }
    }

    fn set_tempo_bpm(&mut self, bpm: f32) {
        for lane in &mut self.lanes {
            lane.inner.set_tempo_bpm(bpm);
        }
    }

    fn set_controller(&mut self, index: usize, value: f32) {
        for lane in &mut self.lanes {
            lane.inner.set_controller(index, value);
        }
    }

    fn takes_pedal(&self) -> bool {
        self.lanes.first().is_some_and(|l| l.inner.takes_pedal())
    }

    fn set_setting(&mut self, key: u32, value: f32) {
        for lane in &mut self.lanes {
            lane.inner.set_setting(key, value);
        }
    }

    fn set_slide(&mut self, pitch: f32, pan: f32, velocity: f32) {
        for lane in &mut self.lanes {
            lane.inner.set_slide(pitch, pan, velocity);
        }
    }

    fn freezes_when_disabled(&self) -> bool {
        (self.lanes.first()).is_some_and(|l| l.inner.freezes_when_disabled())
    }

    /// The newest key's.
    fn analysis(&self) -> &[f32] {
        (self.lanes.get(self.newest)).map_or(&[], |l| l.inner.analysis())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fm_mod::{ALIAS, AMOUNT};
    use crate::fm_tone::{self, FmToneModule, Toned, WAVES};
    use crate::minisynth::MiniSynth;
    use crate::wavetable_osc::WavetableOsc;

    const SR: f32 = 48_000.0;

    fn context() -> ProcessContext {
        ProcessContext {
            sample_rate: SR,
            tempo_bpm: 120.0,
            start_beat: 0.0,
            playing: false,
        }
    }

    /// `make`'s instrument bent by `wave` at 1 : 1, `keys` played for a second and a half; what comes after the first half.
    fn heard(osc: bool, wave: usize, (amount, alias): (f32, f32), keys: &[u8]) -> Vec<f32> {
        let link = FmToneModule::link(SR, 512);
        link.set(AMOUNT, amount);
        link.set(ALIAS, alias);
        let mut tone = FmToneModule(link.clone());
        tone.set_parameter(fm_tone::WAVE, wave as f32 / (WAVES.len() - 1) as f32);
        tone.set_parameter(fm_tone::RATIO, 0.5);
        let inner: Box<dyn Instrument> = if osc {
            let mut osc = WavetableOsc::new(SR).with_fm(link.clone());
            // Its brightest: the saw of the basic table.
            osc.set_parameter(crate::wavetable_osc::POSITION, 0.667);
            Box::new(osc)
        } else {
            let lane = |_| Box::new(MiniSynth::new(SR).unwrap()) as Box<dyn Instrument>;
            Box::new(FmLanes::new(
                (0..LANES).map(lane).collect(),
                link.clone(),
                SR,
            ))
        };
        let mut all = Toned::new(inner, link);
        for &key in keys {
            all.note_on(key, 0.8, 0.5);
        }
        let mut out = Vec::new();
        for _ in 0..140 {
            let (mut l, mut r) = (vec![0.0; 512], vec![0.0; 512]);
            all.process(&mut l, &mut r, context());
            out.extend(l);
        }
        out.split_off(out.len() - (1 << 15))
    }

    /// With a long RELEASE the tone goes on under it: the last of a note is as bright as its first (owner, 29.12.).
    #[test]
    fn a_long_release_stays_bent_to_its_end() {
        use crate::wavetable_osc::RELEASE;
        for lanes in [false, true] {
            let link = FmToneModule::link(SR, 512);
            link.set(AMOUNT, 0.6);
            let osc = || {
                let mut osc = WavetableOsc::new(SR);
                osc.set_parameter(RELEASE, 0.9);
                osc
            };
            let inner: Box<dyn Instrument> = match lanes {
                false => Box::new(osc().with_fm(link.clone())),
                true => {
                    let lane = |_| Box::new(osc()) as Box<dyn Instrument>;
                    let all = (0..LANES).map(lane).collect();
                    Box::new(FmLanes::new(all, link.clone(), SR))
                }
            };
            let mut all = Toned::new(inner, link.clone());
            // How bright a tenth of a second is, whatever its level.
            let bright = |all: &mut Toned| {
                let (mut l, mut r) = (vec![0.0; 4_800], vec![0.0; 4_800]);
                for (l, r) in l.chunks_mut(480).zip(r.chunks_mut(480)) {
                    all.process(l, r, context());
                }
                let power = |x: &mut dyn Iterator<Item = f32>| x.map(|v| v * v).sum::<f32>();
                let steps = power(&mut l.windows(2).map(|w| w[1] - w[0]));
                (steps / power(&mut l.iter().copied())).sqrt()
            };
            all.note_on(57, 0.8, 0.5);
            let held = (0..4).map(|_| bright(&mut all)).last().unwrap();
            all.note_off(57);
            let after: Vec<f32> = (0..12).map(|_| bright(&mut all)).collect();
            for v in &after {
                assert!((v / held - 1.0).abs() < 0.25, "{lanes} {held} {after:?}");
            }
        }
    }

    /// The power of `x` in dB that is on none of `notes`' overtones, against all of it.
    fn foreign(x: &[f32], notes: &[f64]) -> f64 {
        let n = x.len();
        let mut re: Vec<f64> = (0..n)
            .map(|i| {
                let t = std::f64::consts::TAU * i as f64 / n as f64;
                let window = 0.358_75 - 0.488_29 * t.cos() + 0.141_28 * (2.0 * t).cos()
                    - 0.011_68 * (3.0 * t).cos();
                f64::from(x[i]) * window
            })
            .collect();
        let mut im = vec![0.0; n];
        fft(&mut re, &mut im);
        let bin = f64::from(SR) / n as f64;
        let (mut all, mut strange) = (0.0, 0.0);
        // Up to 18 kHz: right under the top the last filter lets through what no ear hears.
        for k in (30.0 / bin) as usize..(18_000.0 / bin) as usize {
            let hz = k as f64 * bin;
            let power = re[k] * re[k] + im[k] * im[k];
            all += power;
            let near = |f: &f64| (hz - (hz / f).round().max(1.0) * f).abs() < 8.0 * bin;
            if !notes.iter().any(near) {
                strange += power;
            }
        }
        10.0 * (strange / all).log10()
    }

    fn fft(re: &mut [f64], im: &mut [f64]) {
        let n = re.len();
        let bits = n.trailing_zeros();
        for i in 0..n {
            let j = i.reverse_bits() >> (usize::BITS - bits);
            if i < j {
                re.swap(i, j);
                im.swap(i, j);
            }
        }
        let mut half = 1;
        while half < n {
            for k in 0..half {
                let (s, c) = (-std::f64::consts::PI * k as f64 / half as f64).sin_cos();
                for a in (k..n).step_by(2 * half) {
                    let b = a + half;
                    let (x, y) = (re[b] * c - im[b] * s, re[b] * s + im[b] * c);
                    (re[b], im[b]) = (re[a] - x, im[a] - y);
                    (re[a], im[a]) = (re[a] + x, im[a] + y);
                }
            }
            half *= 2;
        }
    }

    fn hz(key: u8) -> f64 {
        440.0 * ((f64::from(key) - 69.0) / 12.0).exp2()
    }

    /// Nothing sounds that is not an overtone of the key: no mirrored notes.
    #[test]
    fn what_is_bent_stays_in_tune() {
        for osc in [true, false] {
            let of = |wave, set, key| foreign(&heard(osc, wave, set, &[key]), &[hz(key)]);
            for key in [48, 60, 72] {
                // The instrument's own, without FM.
                let plain = of(0, (0.0, 1.0), key);
                for (wave, name) in WAVES.iter().enumerate().take(7) {
                    let all = [0.0, 0.5, 1.0].map(|alias| of(wave, (0.3, alias), key));
                    assert!(
                        all[2] < (plain + 5.0).max(-50.0),
                        "{name}, key {key}: {all:.1?}"
                    );
                }
            }
        }
    }

    /// Two keys sound like the two of them one by one.
    #[test]
    fn a_chord_is_its_keys() {
        for osc in [true, false] {
            for wave in [0, 2] {
                let mut both = heard(osc, wave, (0.3, 1.0), &[60, 67]);
                for key in [60, 67] {
                    let one = heard(osc, wave, (0.3, 1.0), &[key]);
                    both.iter_mut().zip(one).for_each(|(b, o)| *b -= o);
                }
                let left = both.iter().fold(0.0_f32, |m, v| m.max(v.abs()));
                assert!(left < 1e-5, "{}: {left}", WAVES[wave]);
            }
        }
    }

    /// What eight keys cost, in the share of the time they last (printed, for a look with `--release`).
    #[test]
    fn what_eight_keys_cost() {
        for osc in [true, false] {
            let _ = heard(osc, 2, (0.3, 1.0), &[60]);
            let start = std::time::Instant::now();
            let keys = [48, 52, 55, 59, 60, 64, 67, 71];
            let out = heard(osc, 2, (0.3, 1.0), &keys);
            let share = start.elapsed().as_secs_f32() / (140.0 * 512.0 / SR);
            println!("{osc}: {:.1} %", 100.0 * share);
            assert!(out.iter().all(|v| v.is_finite()));
        }
    }
}
