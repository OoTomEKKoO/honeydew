//! Slicer (ID 33): one loop cut into slices at its transients; slice k plays on key first + k.
//!
//! [`detect`] slices off the audio thread (the app thread, or a loop pick's worker) whenever the loop or the
//! Sensitivity changes, and the [`Slicer`] gets the slice starts as an `Arc`: the audio thread only plays them.
//! [`auto_clip`] is AUTO's pure half, the notes a re-detect writes into the current clip.

use std::f64::consts::TAU;
use std::ops::Range;
use std::sync::Arc;

use crate::ProcessContext;
use crate::instrument::Instrument;
use crate::sample::SampleData;

/// The Sensitivity before any `CSTM` is read (detector step 9). A new module writes 0.25 (the panel's default).
pub const SENSITIVITY_BEFORE_CSTM: f32 = 0.33;
/// At most this many slices.
pub const MAX_SLICES: usize = 128;
/// Slice 0's key when no other Slicer on the channel plays a key.
pub const DEFAULT_FIRST_NOTE: u8 = 48;
/// The velocity of AUTO's notes.
pub const AUTO_VELOCITY: f32 = 0.7;

// Detector D. Every constant is in file frames, as authored at 44.1 kHz: at other rates the times
// they stand for scale by 44100/rate.
const HOP: usize = 16;
const WINDOW: usize = 128;
const HIGH_PASS_A: f64 = 9.134e-5;
const HIGH_PASS_B: f64 = 0.96;
const HOPS_PER_MS: f64 = 2.7562;
/// sens·D ≥ 1 is an onset; its start moves back to the earliest frame of the last 28 with sens·D > 0.75.
const ONSET: f64 = 1.0;
const START: f64 = 0.75;
const BACK_HOPS: usize = 28;
/// Then forward to the first frame whose RMS (normalised) is above 5 %, then back to a zero crossing within 20 ms.
const RMS_FLOOR: f64 = 0.05;
const ZERO_CROSSING_FRAMES: usize = 882;
/// The next search resumes at frame round((pos + 2646 + 64)/16): slices are at least about 60 ms long.
const MIN_SLICE: usize = 2646;

/// One detector band (detector steps 4–5).
struct Band {
    /// The FFT bins it averages.
    bins: Range<usize>,
    /// Max-hold over frames i − hold … i.
    hold: usize,
    /// The envelope's release time constant.
    ms: f64,
    k: f64,
    floor: f64,
}

const LOW: Band = Band {
    bins: 1..6,
    hold: 55,
    ms: 15.0,
    k: 4.5,
    floor: 1e-10 / 1.8,
};
const HIGH: Band = Band {
    bins: 6..64,
    hold: 41,
    ms: 10.0,
    k: 5.0,
    floor: 1e-10 / 20.0,
};

/// The slice start frames of `sample` at `sensitivity`, ascending, at most [`MAX_SLICES`]. Sensitivity > 0 detects
/// onsets on the first channel (detector D). Sensitivity 0 (`M`) takes the file's cue markers. Either way, a
/// loop without any is one whole-file slice; an empty sample has none. App thread: it allocates.
pub fn detect(sample: &SampleData, sensitivity: f32) -> Vec<usize> {
    let frames = sample.frames();
    let mut starts = if sensitivity > 0.0 {
        match chosen_hits(sensitivity) {
            Some(_) => return Onsets::of(sample).chosen(sample, sensitivity),
            None => onsets(sample, f64::from(sensitivity)),
        }
    } else {
        let mut cues: Vec<usize> = sample.meta.cues.iter().map(|&cue| cue as usize).collect();
        cues.retain(|&cue| cue < frames);
        cues.sort_unstable();
        cues.dedup();
        cues.truncate(MAX_SLICES);
        cues
    };
    // No onset at all (a silent loop, or one too smooth for the Sensitivity) is one whole slice.
    if starts.is_empty() && frames > 0 {
        starts.push(0);
    }
    starts
}

/// The Sensitivity that stands for the hits that stand out by themselves.
pub const CLEAR_HITS: f32 = 1.5;
/// The Sensitivities from here on stand for a number of slices, one more each: 2 is one slice, 9 are eight.
pub const HITS_FROM: f32 = 2.0;

/// The Sensitivity that cuts at the hits that stand out most, into `slices` parts.
pub fn sensitivity_for(slices: usize) -> f32 {
    HITS_FROM + (slices.clamp(1, MAX_SLICES) - 1) as f32
}

/// What a Sensitivity beyond the detector's own (0 … 1) says: 0 for [`CLEAR_HITS`], or the number of slices.
pub fn chosen_hits(sensitivity: f32) -> Option<usize> {
    match sensitivity {
        v if v >= HITS_FROM => Some(1 + (v - HITS_FROM).round() as usize),
        v if v > 1.0 => Some(0),
        _ => None,
    }
}

fn onsets(sample: &SampleData, sensitivity: f64) -> Vec<usize> {
    Onsets::of(sample).starts(sample, sensitivity, MAX_SLICES)
}

/// A sample's onset strength over time: the slow part of [`detect`], after which every Sensitivity's starts are quick
/// to find ([`Self::starts`]). The audio editor keeps it while its slider moves. Off the audio thread: it allocates.
pub struct Onsets {
    peak: f32,
    d: Vec<f64>,
}

impl Onsets {
    pub fn of(sample: &SampleData) -> Self {
        // 1. A copy of the first channel, normalised to peak 1 over all channels.
        let channels = sample
            .left
            .iter()
            .chain(sample.right.iter().flat_map(|r| r.iter()));
        let peak = channels.fold(0.0_f32, |peak, s| peak.max(s.abs()));
        if peak == 0.0 {
            return Self {
                peak,
                d: Vec::new(),
            };
        }
        // The high-passes work on a copy of the normalised first channel.
        let x = |k: usize| f64::from(sample.left[k]) / f64::from(peak);
        let mut y: Vec<f64> = (0..sample.frames()).map(x).collect();
        // 2. Three high-passes.
        for _ in 0..3 {
            high_pass(&mut y);
        }
        Self {
            peak,
            d: detection(&y),
        }
    }

    /// The onsets' start frames in `sample`, the one it was made of, at `sensitivity`, at most `max`.
    pub fn starts(&self, sample: &SampleData, sensitivity: f64, max: usize) -> Vec<usize> {
        let (d, len) = (&self.d, sample.frames());
        let x = |k: usize| f64::from(sample.left[k]) / f64::from(self.peak);
        // 7–8. Onsets, their starts, and the next search after each.
        let rms = |frame: usize| {
            let window = frame * HOP..(frame * HOP + WINDOW).min(len);
            (window.map(|k| x(k) * x(k)).sum::<f64>() / WINDOW as f64).sqrt()
        };
        let mut starts: Vec<usize> = Vec::new();
        let mut i = 0;
        while i < d.len() && starts.len() < max {
            if sensitivity * d[i] < ONSET {
                i += 1;
                continue;
            }
            let back = (i.saturating_sub(BACK_HOPS)..=i)
                .find(|&j| sensitivity * d[j] > START)
                .unwrap_or(i);
            // The forward move stops at the onset's own frame.
            let frame = (back..=i).find(|&j| rms(j) > RMS_FLOOR).unwrap_or(i);
            let pos = zero_crossing(x, frame * HOP);
            // Starts only grow: the search resumes at least 2703 frames on, and a start moves back at most 28 hops plus
            // 882 frames. "minimum slice 60 ms" holds for the last slice too, so no slice starts in the
            // last 60 ms (a loop cut mid-sound splatters into the zero-padded tail frames).
            if len - pos >= MIN_SLICE {
                starts.push(pos);
            }
            i = ((pos + MIN_SLICE + WINDOW / 2 + HOP / 2) / HOP).max(i + 1);
        }
        starts
    }
}

/// The sensitivity [`Onsets::clear`] looks for hits at, before it weighs them.
const EVERY: f64 = 0.33;

impl Onsets {
    /// The start frames of the hits that stand out, at most `max`: a hit counts by how much louder the sound gets there,
    /// against the strongest one of the sample. `amount` says how many: 0 only the strongest, 1 every onset there is.
    pub fn clear(&self, sample: &SampleData, amount: f32, max: usize) -> Vec<usize> {
        let rises = self.rises(sample, max);
        let most = rises.iter().map(|r| r.1).fold(0.0, f64::max);
        let floor = most * f64::from(1.0 - amount.clamp(0.0, 1.0)).powi(2);
        (rises.into_iter())
            .filter(|&(_, r)| amount >= 1.0 || r >= floor - 1e-9)
            .map(|(s, _)| s)
            .collect()
    }

    /// The slices a Sensitivity over 1 stands for ([`chosen_hits`]): the first begins with the sample.
    pub fn chosen(&self, sample: &SampleData, sensitivity: f32) -> Vec<usize> {
        let mut starts = match chosen_hits(sensitivity) {
            Some(n) if n > 0 => self.strongest(sample, n - 1),
            _ => self.clear(sample, 0.6, MAX_SLICES),
        };
        // Whatever is before the first hit belongs to it.
        if starts
            .first()
            .is_none_or(|&s| s > sample.sample_rate as usize / 200)
            && sample.frames() > 0
        {
            starts.insert(0, 0);
        }
        starts.truncate(MAX_SLICES);
        starts
    }

    /// The start frames of the `count` hits that stand out most, in time order; one at the very start is always there and
    /// does not count.
    pub fn strongest(&self, sample: &SampleData, count: usize) -> Vec<usize> {
        let mut rises = self.rises(sample, usize::MAX);
        rises.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        // What starts within the shortest slice there is, starts with the sample.
        let first = |s: usize| s < sample.sample_rate as usize / 200;
        let mut left = count;
        let mut starts: Vec<usize> = (rises.into_iter())
            .filter(|&(s, _)| {
                let takes = !first(s) && left > 0;
                left -= usize::from(takes);
                first(s) || takes
            })
            .map(|(s, _)| s)
            .collect();
        starts.sort_unstable();
        starts
    }

    /// Every onset, at most `max`, and how much louder the sound gets there.
    fn rises(&self, sample: &SampleData, max: usize) -> Vec<(usize, f64)> {
        let starts = self.starts(sample, EVERY, max);
        let window = (sample.sample_rate as usize / 40).max(1);
        let len = sample.frames();
        let loud = |from: usize, to: usize| {
            let part = &sample.left[from.min(len)..to.min(len)];
            let sum: f64 = part.iter().map(|&v| f64::from(v) * f64::from(v)).sum();
            (sum / part.len().max(1) as f64).sqrt()
        };
        let rise = |s: usize| (loud(s, s + window) - loud(s.saturating_sub(window), s)).max(0.0);
        starts.into_iter().map(|s| (s, rise(s))).collect()
    }
}

/// One high-pass from zero state: u = v + a(x − p); p += u; v = b·u; y = x − p.
fn high_pass(x: &mut [f64]) {
    let (mut p, mut v) = (0.0, 0.0);
    for s in x {
        let u = v + HIGH_PASS_A * (*s - p);
        p += u;
        v = HIGH_PASS_B * u;
        *s -= p;
    }
}

/// D per analysis frame (detector steps 3–6): frames of 128 at hop 16, zero-padded, n = floor((N + 143)/16).
fn detection(y: &[f64]) -> Vec<f64> {
    let n = (y.len() + WINDOW).div_ceil(HOP);
    let window: Vec<f64> = (0..WINDOW)
        .map(|k| 0.53836 - 0.46164 * (TAU * k as f64 / WINDOW as f64).cos())
        .collect();
    let gain: f64 = window.iter().sum();
    let (mut low, mut high) = (Vec::with_capacity(n), Vec::with_capacity(n));
    let (mut re, mut im) = ([0.0; WINDOW], [0.0; WINDOW]);
    for i in 0..n {
        for (k, (re, im)) in re.iter_mut().zip(&mut im).enumerate() {
            *re = y.get(i * HOP + k).map_or(0.0, |s| s * window[k]);
            *im = 0.0;
        }
        fft(&mut re, &mut im);
        let mean = |bins: Range<usize>| {
            let count = bins.len() as f64;
            bins.map(|k| (re[k].hypot(im[k]) / gain).powi(2))
                .sum::<f64>()
                / count
        };
        low.push(mean(LOW.bins));
        high.push(mean(HIGH.bins));
    }
    let (low, high) = (LOW.detect(&low), HIGH.detect(&high));
    low.iter().zip(&high).map(|(l, h)| l.max(*h)).collect()
}

impl Band {
    /// D_b per frame from the raw band: max-hold, then an envelope that follows rises at once and falls with time
    /// constant T; D_b = k·(E[i]/r − 1) where E[i] ≥ r = max(E[i − 1], ε), else 0.
    fn detect(&self, raw: &[f64]) -> Vec<f64> {
        let fall = (-1.0 / (HOPS_PER_MS * self.ms)).exp();
        let mut envelope = 0.0_f64;
        (0..raw.len())
            .map(|i| {
                let held = raw[i.saturating_sub(self.hold)..=i]
                    .iter()
                    .fold(0.0_f64, |held, &v| held.max(v));
                let r = envelope.max(self.floor);
                envelope = if held > envelope {
                    held
                } else {
                    held + (envelope - held) * fall
                };
                if envelope >= r {
                    self.k * (envelope / r - 1.0)
                } else {
                    0.0
                }
            })
            .collect()
    }
}

/// `pos`, moved back to the latest zero crossing of `x` within the 20 ms before it (a frame that is 0, or whose sign
/// differs from the one before); `pos` itself when there is none.
fn zero_crossing(x: impl Fn(usize) -> f64, pos: usize) -> usize {
    (pos.saturating_sub(ZERO_CROSSING_FRAMES).max(1)..=pos)
        .rev()
        .find(|&k| x(k) == 0.0 || (x(k - 1) < 0.0) != (x(k) < 0.0))
        .unwrap_or(pos)
}

/// In-place radix-2 FFT (decimation in time) of `re` + i·`im`, whose equal length is a power of two. Denoise uses it too.
pub(crate) fn fft(re: &mut [f64], im: &mut [f64]) {
    let n = re.len();
    debug_assert!(n.is_power_of_two() && im.len() == n);
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let (sin, cos) = (-TAU / len as f64).sin_cos();
        for start in (0..n).step_by(len) {
            let (mut wr, mut wi) = (1.0, 0.0);
            for k in start..start + len / 2 {
                let m = k + len / 2;
                let (tr, ti) = (re[m] * wr - im[m] * wi, re[m] * wi + im[m] * wr);
                (re[m], im[m]) = (re[k] - tr, im[k] - ti);
                re[k] += tr;
                im[k] += ti;
                (wr, wi) = (wr * cos - wi * sin, wr * sin + wi * cos);
            }
        }
        len <<= 1;
    }
}

/// Slice 0's key: one above `highest`, the highest key another Slicer on the channel plays, else 48;
/// lowered so that the last of `slices` keys is at most 127.
pub fn first_note(highest: Option<u8>, slices: usize) -> u8 {
    let first = highest.map_or(usize::from(DEFAULT_FIRST_NOTE), |key| usize::from(key) + 1);
    first.min(128 - slices.clamp(1, 128)) as u8
}

/// AUTO's clip length in beats for a loop of `frames`: frames × tempo/(60·44100) when the file
/// carries its tempo, else max(4, the next power of 2 ≥ trunc(0.75·b)), b = frames × song BPM/(44100·60). Both
/// assume 44.1 kHz whatever the file's rate.
pub fn auto_clip_beats(frames: usize, loop_tempo: Option<f32>, song_bpm: f64) -> f64 {
    const FRAMES_PER_MINUTE: f64 = 60.0 * 44_100.0;
    match loop_tempo {
        Some(tempo) => frames as f64 * f64::from(tempo) / FRAMES_PER_MINUTE,
        None => {
            let b = frames as f64 * song_bpm / FRAMES_PER_MINUTE;
            ((0.75 * b) as u64).next_power_of_two().max(4) as f64
        }
    }
}

/// One note AUTO writes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AutoNote {
    pub key: u8,
    pub start_beats: f64,
    pub length_beats: f64,
    pub velocity: f32,
}

/// AUTO's notes: one per slice of a loop of `frames`, on key `first` + k, velocity 0.7.
/// The loop is laid over the clip's `clip_beats`, so a slice starts at start/frames × clip_beats
/// and lasts until the next slice (the last until the clip end); playback stays at the loop's own speed.
pub fn auto_clip(slices: &[usize], frames: usize, first: u8, clip_beats: f64) -> Vec<AutoNote> {
    let beat = |frame: usize| frame as f64 / frames as f64 * clip_beats;
    (slices.iter().enumerate())
        .filter_map(|(k, &start)| {
            let key = u8::try_from(usize::from(first) + k)
                .ok()
                .filter(|&key| key <= 127)?;
            let end = slices.get(k + 1).copied().unwrap_or(frames);
            Some(AutoNote {
                key,
                start_beats: beat(start),
                length_beats: beat(end) - beat(start),
                velocity: AUTO_VELOCITY,
            })
        })
        .collect()
}

/// Issue #91: the tempos [`tempo`] detects, in BPM.
pub const TEMPO_RANGE: (f64, f64) = (70.0, 180.0);
/// [`tempo`] reads at most this many seconds of a sample.
// ponytail: detector D on 30 s is ~80k 128-point FFTs on the app thread; a coarser hop if a phone ever stalls on it.
const TEMPO_SECONDS: usize = 30;
/// Detector D frames per envelope bin: 16 hops, 256 file frames (5.8 ms at 44.1 kHz).
const TEMPO_BIN: usize = 16;
/// D is capped here before its log: a first hit after silence rises from ε, and would outweigh every other.
const TEMPO_D_CAP: f64 = 100.0;
/// The weight toward 120 BPM: a log-normal, this many octaves wide (σ).
const TEMPO_PRIOR_OCTAVES: f64 = 1.0;

/// Issue #91: the tempo the playlist's `Match tempo...` starts from, in BPM, to
/// 0.01. The file's own (`meta.tempo`), else one detected from the onsets:
/// - the envelope is ln(1 + min(D, 100)) of detector D on the first channel (as [`detect`]'s), its maximum per 16 hops,
///   smoothed by one circular [¼ ½ ¼] pass, less its mean, over the first 30 s;
/// - its circular autocorrelation, summed at every half beat from ½ to 4 beats and weighted toward 120 BPM (a
///   log-normal, σ one octave), peaks at the tempo, searched over [`TEMPO_RANGE`] in steps of 0.01 BPM (the half beats
///   keep a groove in 8ths from reading at ⅔ of its tempo);
/// - a sample within 1 % (at most a quarter beat) of a whole number of beats at that tempo, a loop, gets the tempo of
///   exactly that many.
///
/// `None` for silence or no beat at all.
// ponytail: one tempo, octave errors included (a half-time groove can read at half its BPM); `Match tempo...` lets
// the user halve or double it.
pub fn tempo(sample: &SampleData) -> Option<f64> {
    if let Some(bpm) = sample.meta.tempo {
        return Some(f64::from(bpm));
    }
    let rate = f64::from(sample.sample_rate);
    let frames = sample
        .frames()
        .min(TEMPO_SECONDS * sample.sample_rate as usize);
    let bin = HOP * TEMPO_BIN;
    let bins = frames / bin;
    let peak = (sample.left[..frames].iter()).fold(0.0_f32, |peak, s| peak.max(s.abs()));
    if peak == 0.0 || bins < 2 {
        return None;
    }
    let mut y: Vec<f64> = (sample.left[..frames].iter())
        .map(|&s| f64::from(s / peak))
        .collect();
    for _ in 0..3 {
        high_pass(&mut y);
    }
    let d = detection(&y);
    let mut env: Vec<f64> = (d.chunks(TEMPO_BIN).take(bins))
        .map(|c| {
            c.iter()
                .fold(0.0_f64, |m, &v| m.max(v.min(TEMPO_D_CAP).ln_1p()))
        })
        .collect();
    // One [¼ ½ ¼] pass, circular: a hit a bin early or late still meets its repeats.
    let raw = env.clone();
    for (i, e) in env.iter_mut().enumerate() {
        *e = 0.25 * raw[(i + bins - 1) % bins] + 0.5 * raw[i] + 0.25 * raw[(i + 1) % bins];
    }
    let mean = env.iter().sum::<f64>() / bins as f64;
    env.iter_mut().for_each(|e| *e -= mean);
    // Envelope bins a beat at `bpm`.
    let per_beat = |bpm: f64| 60.0 * rate / bin as f64 / bpm;
    let lags = (4.0 * per_beat(TEMPO_RANGE.0)).ceil() as usize + 2;
    let acf: Vec<f64> = (0..lags)
        .map(|l| (0..bins).map(|i| env[i] * env[(i + l) % bins]).sum())
        .collect();
    let at = |lag: f64| {
        let i = lag as usize;
        acf[i] + (acf[i + 1] - acf[i]) * (lag - i as f64)
    };
    let score = |bpm: f64| {
        let p = per_beat(bpm);
        let prior = (-0.5 * ((bpm / 120.0).log2() / TEMPO_PRIOR_OCTAVES).powi(2)).exp();
        (1..=8).map(|k| at(f64::from(k) * p / 2.0)).sum::<f64>() * prior
    };
    let (lo, hi) = TEMPO_RANGE;
    let steps = ((hi - lo) * 100.0).round() as u32;
    let best = (0..=steps)
        .map(|i| lo + f64::from(i) / 100.0)
        .max_by(|a, b| score(*a).total_cmp(&score(*b)))?;
    if score(best) <= 0.0 {
        return None;
    }
    // A loop: a whole number of beats.
    let beats = sample.frames() as f64 / rate * best / 60.0;
    let whole = beats.round();
    let bpm = if whole >= 1.0 && (beats - whole).abs() <= (0.01 * beats).min(0.25) {
        best * whole / beats
    } else {
        best
    };
    Some((bpm * 100.0).round() / 100.0)
}

/// Voices in the pool, all allocated at build.
// Polyphony uses a fixed pool; beyond it a new slice takes the oldest voice.
// ponytail: fixed pool of 256; grow it if a song ever stacks more slices at once.
const VOICES: usize = 256;
/// How many sounding voices the playheads report ([`Slicer`]'s analysis).
pub const LIVE_VOICES: usize = 32;
/// The live setting key of slice `k`'s start: [`LIVE_START`] + k, the frame it now starts at (a marker moved while its
/// slice plays: a looping voice follows at once).
pub const LIVE_START: u32 = 1_000_000;
/// The live setting keys of one slice's settings: [`LIVE_SLICE`] + k × [`LIVE_FIELDS`] + the field ([`SliceField`]). They change
/// the settings of slice k in place, and of its sounding voices, so that a knob moved while a slice plays is heard at once
/// and the slice does not stop.
pub const LIVE_SLICE: u32 = 1_100_000;
/// The keys one slice takes.
pub const LIVE_FIELDS: u32 = 16;

/// The fields of a slice's settings that go live ([`LIVE_SLICE`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SliceField {
    Gain = 0,
    FadeIn = 1,
    FadeOut = 2,
    TrimStart = 3,
    TrimEnd = 4,
    /// 0 Global, 1 One-shot, 2 Gate, 3 Loop.
    Mode = 5,
    /// 0 or 1.
    Reverse = 6,
    Pan = 7,
    Pitch = 8,
}

impl SliceField {
    /// The live key of slice `k`'s field.
    pub fn key(self, k: usize) -> u32 {
        LIVE_SLICE + k as u32 * LIVE_FIELDS + self as u32
    }
}
/// The fast fade: target 0 with c = 0.01 per sample (the pad choke's), for MONO and Hold's release.
// Hold's "fades at 0.01 per sample" is this same exponential fast fade, not a linear ramp.
const FAST_FADE: f64 = 0.01;
/// The linear fade before a slice's end, in source frames.
const END_FADE: f64 = 512.0;
/// A fading or decaying voice ends below this.
const SILENT: f64 = 1e-4;
/// The params: Enable, Pitch, hidden p2, Attack, Decay, Sustain, MONO; their defaults.
const DEFAULTS: [f32; 7] = [1.0, 0.5, 0.0, 0.0, 1.0, 0.0, 0.0];
const PITCH: usize = 1;
const ATTACK: usize = 3;
const DECAY: usize = 4;
const SUSTAIN: usize = 5;
const MONO: usize = 6;

#[derive(Clone, Copy, Default, PartialEq)]
enum Stage {
    #[default]
    Idle,
    Attack,
    /// At 1, decaying toward 0 unless Decay > 0.99.
    Decay,
    Fade,
}

#[derive(Clone, Copy, Default)]
struct Voice {
    stage: Stage,
    key: u8,
    /// Sustain Hold: a note-off fades the voice.
    hold: bool,
    /// The source frame being read.
    pos: f64,
    /// The slice's end, where the 512-frame fade dips to 0.
    slice_end: f64,
    /// Where the voice ends: the slice end (Off) or the file end (Hold, To End).
    end: f64,
    gains: (f32, f32),
    env: f64,
    /// The attack coefficient, fixed at the start.
    attack: f64,
    age: u64,
    /// Per-slice settings (see [`SliceSettings`]); a voice of a slice without any has the neutral values.
    ///
    /// `+1` plays forward, `-1` reverse: then `pos` runs down from the slice end to `lo`.
    dir: f64,
    /// The slice's played range after its trims: `lo..hi` (source frames).
    lo: f64,
    hi: f64,
    /// Loop mode: `pos` wraps inside `lo..hi` until a note-off.
    looped: bool,
    /// Source frames played so far (the fade-in's ruler; it keeps counting across loop wraps).
    travel: f64,
    /// The fades' lengths in source frames (`0`: none, the fade-out at least [`END_FADE`]).
    fade_in: f64,
    fade_out: f64,
    /// The slice's gain on top of the velocity.
    gain: f32,
    /// This slice's Decay, `NaN` for the module's.
    decay_v: f32,
    /// The slice's index (the live markers and the playheads read it).
    slice: usize,
    /// The slice's own pitch as a speed factor on the module's.
    speed: f64,
    /// The note's velocity and pan (before the slice's pan), kept so that a live pan change can set the gains again.
    velocity: f32,
    note_pan: f32,
}

/// How one slice ends its note.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SliceMode {
    /// The module's `SUST` decides (the original behaviour).
    #[default]
    Global,
    /// Plays the slice once; a note-off changes nothing.
    OneShot,
    /// Plays while the key is held, on past the slice end, and fades at the note-off.
    Gate,
    /// Repeats the slice until the note-off.
    Loop,
}

/// The settings of one slice, kept by the app next to the slice starts (the `HDSl` chunk of the module's `CSTM`). The
/// default changes nothing: a Slicer without settings plays bit-exactly as before.
///
/// Fades are fractions of the slice's (trimmed) length, at most half of it; trims are the fractions of the slice cut
/// off its start and end (so a slice can be shortened without moving its marker), each clamped to 0 … 0.9 and
/// together to 0.95.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SliceSettings {
    /// Linear gain, 1 = unchanged, up to [`MAX_SLICE_GAIN`].
    pub gain: f32,
    pub reverse: bool,
    pub mode: SliceMode,
    /// Fade-in and fade-out, 0 … 1 (of half the slice).
    pub fade_in: f32,
    pub fade_out: f32,
    /// The fractions of the slice cut from its start and end.
    pub trim_start: f32,
    pub trim_end: f32,
    /// This slice's Attack and Decay (0 … 1, the module's scale); `None` follows the module's knobs.
    pub attack: Option<f32>,
    pub decay: Option<f32>,
    /// Pitch in semitones (with the fine tuning folded in), ±[`MAX_SLICE_PITCH`], on top of the module's Pitch.
    pub pitch: f32,
    /// Pan, -1 (left) … 1 (right), added to the note's pan at half strength.
    pub pan: f32,
}

/// The most a slice's pitch reaches either way (semitones).
pub const MAX_SLICE_PITCH: f32 = 24.0;

/// The top of [`SliceSettings::gain`] (+6 dB).
pub const MAX_SLICE_GAIN: f32 = 2.0;

impl Default for SliceSettings {
    fn default() -> Self {
        Self {
            gain: 1.0,
            reverse: false,
            mode: SliceMode::Global,
            fade_in: 0.0,
            fade_out: 0.0,
            trim_start: 0.0,
            trim_end: 0.0,
            attack: None,
            decay: None,
            pitch: 0.0,
            pan: 0.0,
        }
    }
}

/// `parts` equal slices of a `frames`-long loop, as slice starts (`0`, `frames/parts`, …). `parts` is clamped to
/// 1 … [`MAX_SLICES`] and to `frames`; an empty loop has none. The grid split of the rebuilt Slicer.
pub fn grid_starts(frames: usize, parts: usize) -> Vec<usize> {
    if frames == 0 {
        return Vec::new();
    }
    let parts = parts.clamp(1, MAX_SLICES).min(frames);
    (0..parts).map(|k| k * frames / parts).collect()
}

/// `starts` made valid slice starts of a `frames`-long loop: sorted, without duplicates or starts past the end, at most
/// [`MAX_SLICES`]. A loop with none (but frames) is one whole slice. Manual markers go through this.
pub fn clean_starts(starts: &[usize], frames: usize) -> Vec<usize> {
    let mut starts: Vec<usize> = starts.iter().copied().filter(|&s| s < frames).collect();
    starts.sort_unstable();
    starts.dedup();
    starts.truncate(MAX_SLICES);
    if starts.is_empty() && frames > 0 {
        starts.push(0);
    }
    starts
}

/// The Slicer instrument: plays the slices of one loop. Built on the app thread with its loop, slice starts and first
/// key; nothing here allocates afterwards.
pub struct Slicer {
    sample: Option<Arc<SampleData>>,
    first: u8,
    /// Per-slice settings by slice index; slices past its end have the default.
    settings: Vec<SliceSettings>,
    /// The slice starts in play: the built ones, which a live marker move ([`LIVE_START`]) changes in place.
    starts: Vec<usize>,
    /// The playheads ([`Instrument::analysis`]): the number of sounding voices, then per voice its slice index and its
    /// position in the loop (0 … 1), the first [`LIVE_VOICES`] of them.
    live: Vec<f32>,
    device_rate: f32,
    params: [f32; 7],
    voices: Vec<Voice>,
    age: u64,
}

impl Slicer {
    /// The Slicer at `device_rate` playing `sample` (`None`: no loop, or a missing one, so silent) cut at `slices`
    /// ([`detect`]), slice 0 on key `first`.
    pub fn new(
        device_rate: f32,
        sample: Option<Arc<SampleData>>,
        slices: Arc<[usize]>,
        first: u8,
    ) -> Self {
        let starts = slices.to_vec();
        Self {
            sample,
            first,
            settings: vec![SliceSettings::default(); MAX_SLICES],
            starts,
            live: vec![0.0; 1 + 2 * LIVE_VOICES],
            device_rate,
            params: DEFAULTS,
            voices: vec![Voice::default(); VOICES],
            age: 0,
        }
    }

    /// The Slicer with per-slice settings ([`SliceSettings`]).
    /// Sets `field` of slice `k` ([`SliceField`]) to `value` and brings the slice's sounding voices along: gain, pitch, pan,
    /// the fades, the loop mode and its edges follow at once (a direction change waits for the next note). No allocation.
    fn set_slice_field(&mut self, k: usize, field: u32, value: f32) {
        let Some(slice) = self.settings.get_mut(k) else {
            return;
        };
        let unit = value.clamp(0.0, 1.0);
        match field {
            0 => slice.gain = value.clamp(0.0, MAX_SLICE_GAIN),
            1 => slice.fade_in = unit,
            2 => slice.fade_out = unit,
            3 => slice.trim_start = unit,
            4 => slice.trim_end = unit,
            5 => {
                slice.mode = match value.round() as i32 {
                    1 => SliceMode::OneShot,
                    2 => SliceMode::Gate,
                    3 => SliceMode::Loop,
                    _ => SliceMode::Global,
                }
            }
            6 => slice.reverse = value >= 0.5,
            7 => slice.pan = value.clamp(-1.0, 1.0),
            8 => slice.pitch = value.clamp(-MAX_SLICE_PITCH, MAX_SLICE_PITCH),
            _ => return,
        }
        let set = *slice;
        let frames = self.sample.as_ref().map_or(0, |s| s.frames());
        let Some((_, _, lo, hi)) = bounds(&self.starts, &self.settings, frames, k) else {
            return;
        };
        let len = (hi - lo) as f64;
        let fade = |f: f32| f64::from(f.clamp(0.0, 1.0)) * len * 0.5;
        let pan = 0.5 * set.pan;
        for voice in self
            .voices
            .iter_mut()
            .filter(|v| v.stage != Stage::Idle && v.slice == k)
        {
            voice.gain = set.gain;
            voice.speed = (f64::from(set.pitch) / 12.0).exp2();
            voice.fade_in = fade(set.fade_in);
            voice.fade_out = fade(set.fade_out);
            voice.looped = set.mode == SliceMode::Loop;
            voice.lo = lo as f64;
            voice.hi = hi as f64;
            voice.slice_end = if voice.dir < 0.0 {
                lo as f64
            } else {
                hi as f64
            };
            let p = (voice.note_pan + pan).clamp(0.0, 1.0);
            voice.gains = (
                voice.velocity * (2.0 - 2.0 * p).min(1.0),
                voice.velocity * (2.0 * p).min(1.0),
            );
        }
    }

    pub fn with_settings(mut self, settings: Arc<[SliceSettings]>) -> Self {
        for (own, given) in self.settings.iter_mut().zip(settings.iter()) {
            *own = *given;
        }
        self
    }
}

/// Slice `k`'s frames: its start, its end (the next start, or the loop's end), and the played range `lo..hi` inside
/// them after the trims ([`SliceSettings`]), which is never empty. `None` past the last slice.
pub(crate) fn bounds(
    starts: &[usize],
    settings: &[SliceSettings],
    frames: usize,
    k: usize,
) -> Option<(usize, usize, usize, usize)> {
    let &start = starts.get(k)?;
    let slice_end = starts.get(k + 1).copied().unwrap_or(frames).max(start);
    let set = settings.get(k).copied().unwrap_or_default();
    let (cut_start, cut_end) = trims(set.trim_start, set.trim_end);
    let whole = slice_end.saturating_sub(start);
    let lo = (start + (whole as f64 * cut_start) as usize)
        .min(slice_end.saturating_sub(1))
        .max(start);
    let hi = slice_end
        .saturating_sub((whole as f64 * cut_end) as usize)
        .max(lo + 1)
        .min(slice_end.max(lo + 1));
    Some((start, slice_end, lo, hi))
}

/// The S curve of a fade: smootherstep of `t` clamped to 0 … 1 (0 at 0, 0.5 at 0.5, 1 at 1; flat at both ends, and
/// steeper between them than smoothstep: a pronounced S).
pub fn s_curve(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

/// The slice trims as clamped fractions (each 0 … 0.9, together at most 0.95; a non-finite one is 0).
fn trims(start: f32, end: f32) -> (f64, f64) {
    let clean = |v: f32| {
        if v.is_finite() {
            f64::from(v).clamp(0.0, 0.9)
        } else {
            0.0
        }
    };
    let (start, end) = (clean(start), clean(end));
    let scale = (0.95 / (start + end)).min(1.0);
    (start * scale, end * scale)
}

/// The pad envelope's x = 0.95v + 0.05 as x⁴, for a knob value `v`.
fn x4_of(v: f32) -> f64 {
    (0.95 * f64::from(v) + 0.05).powi(4)
}

/// The Decay coefficient of knob value `v`: instant (c = 1) when v < 0.001 or 50x⁴ < 0.001; Decay > 0.99 = no decay.
fn decay_of(v: f32) -> f64 {
    match (v, 50.0 * x4_of(v)) {
        (v, _) if v > 0.99 => 0.0,
        (v, slow) if v < 0.001 || slow < 0.001 => 1.0,
        (_, slow) => 0.0002 / slow,
    }
}

/// Pitch bend and slide events are ignored: the trait's no-op `set_controller`.
impl Instrument for Slicer {
    /// The playheads: [`Slicer`]'s `live`.
    fn analysis(&self) -> &[f32] {
        &self.live
    }

    /// [`LIVE_START`] + k moves slice k's start (a marker dragged while it plays); no allocation. A sounding looping
    /// voice of a slice whose edges moved takes the new range at the next block.
    fn set_setting(&mut self, key: u32, value: f32) {
        if !value.is_finite() {
            return;
        }
        if key >= LIVE_SLICE {
            let rel = key - LIVE_SLICE;
            self.set_slice_field((rel / LIVE_FIELDS) as usize, rel % LIVE_FIELDS, value);
            return;
        }
        let Some(k) = key.checked_sub(LIVE_START).map(|k| k as usize) else {
            return;
        };
        let frames = self.sample.as_ref().map_or(0, |s| s.frames());
        if let Some(start) = self.starts.get_mut(k)
            && frames > 0
        {
            *start = (value.max(0.0) as usize).min(frames - 1);
        }
    }

    fn set_parameter(&mut self, index: usize, value: f32) {
        if let Some(param) = self.params.get_mut(index) {
            *param = value;
        }
    }

    fn note_on(&mut self, key: u8, velocity: f32, pan: f32) {
        let Some(sample) = &self.sample else { return };
        let Some(k) = key.checked_sub(self.first).map(usize::from) else {
            return;
        };
        // Keys past the last slice play nothing.
        let frames = sample.frames();
        let Some((_, _, lo, hi)) = bounds(&self.starts, &self.settings, frames, k) else {
            return;
        };
        let set = self.settings.get(k).copied().unwrap_or_default();
        // MONO is on at any nonzero value.
        if self.params[MONO] != 0.0 {
            for voice in self.voices.iter_mut().filter(|v| v.stage != Stage::Idle) {
                voice.stage = Stage::Fade;
            }
        }
        // Off 0, Hold 1, To End 2: trunc(2v) in f64. A slice's own mode overrides it: One-shot Off, Gate Hold, Loop
        // holds too (a note-off ends the repeating).
        let sustain = match set.mode {
            SliceMode::Global => (f64::from(self.params[SUSTAIN]) * 2.0).trunc(),
            SliceMode::OneShot => 0.0,
            SliceMode::Gate | SliceMode::Loop => 1.0,
        };
        let looped = set.mode == SliceMode::Loop;
        let attack_v = set.attack.unwrap_or(self.params[ATTACK]);
        let attack = if attack_v < 0.001 {
            1.0
        } else {
            0.0002 / (500.0 * x4_of(attack_v))
        };
        let len = (hi - lo) as f64;
        let fade = |f: f32| f64::from(f.clamp(0.0, 1.0)) * len * 0.5;
        // The slice's pan moves the note's, at half strength: -1 … 1 is a quarter turn either way.
        let slice_pan = if set.pan.is_finite() {
            set.pan.clamp(-1.0, 1.0)
        } else {
            0.0
        };
        let note_pan = pan.clamp(0.0, 1.0);
        let pan = (pan + 0.5 * slice_pan).clamp(0.0, 1.0);
        let velocity = velocity.clamp(0.0, 1.0);
        let (lo, hi) = (lo as f64, hi as f64);
        let (pos, end, dir) = if set.reverse {
            // Backwards from the slice's end; To End and Hold run on to the file's start.
            (hi - 1.0, if sustain == 0.0 { lo } else { 0.0 }, -1.0)
        } else {
            (lo, if sustain == 0.0 { hi } else { frames as f64 }, 1.0)
        };
        self.age += 1;
        let voice = (self.voices.iter_mut())
            .min_by_key(|v| (v.stage != Stage::Idle, v.age))
            .expect("VOICES > 0");
        *voice = Voice {
            stage: Stage::Attack,
            key,
            hold: sustain == 1.0,
            pos,
            slice_end: if set.reverse { lo } else { hi },
            end,
            gains: (
                velocity * (2.0 - 2.0 * pan).min(1.0),
                velocity * (2.0 * pan).min(1.0),
            ),
            env: 0.0,
            attack,
            age: self.age,
            dir,
            lo,
            hi,
            looped,
            travel: 0.0,
            fade_in: fade(set.fade_in),
            fade_out: fade(set.fade_out),
            gain: set.gain.clamp(0.0, MAX_SLICE_GAIN),
            decay_v: set.decay.unwrap_or(f32::NAN),
            slice: k,
            speed: (f64::from(set.pitch.clamp(-MAX_SLICE_PITCH, MAX_SLICE_PITCH)) / 12.0).exp2(),
            velocity,
            note_pan,
        };
    }

    /// Sustain Hold fades the key's voices; Off and To End play on.
    fn note_off(&mut self, key: u8) {
        for voice in self.voices.iter_mut() {
            if voice.stage != Stage::Idle && voice.key == key && voice.hold {
                voice.stage = Stage::Fade;
            }
        }
    }

    fn all_notes_off(&mut self) {
        for voice in self.voices.iter_mut() {
            if voice.stage != Stage::Idle && voice.hold {
                voice.stage = Stage::Fade;
            }
        }
    }

    fn reset(&mut self) {
        self.voices.fill(Voice::default());
    }

    /// Enable off freezes the voices; they resume when it is back on.
    fn freezes_when_disabled(&self) -> bool {
        true
    }

    fn process(&mut self, left: &mut [f32], right: &mut [f32], _context: ProcessContext) {
        let Some(sample) = &self.sample else { return };
        // Pitch and speed together, by resampling: ratio 2^(s·(1/12)), all in f64.
        let semitones = pitch_steps(self.params[PITCH]);
        let step = f64::from(sample.sample_rate) / f64::from(self.device_rate)
            * (semitones * (1.0 / 12.0)).exp2();
        // The pad envelope's coefficients: instant (c = 1) when v < 0.001 or 50x⁴ < 0.001; Decay > 0.99 = no decay.
        let module_decay = decay_of(self.params[DECAY]);
        let (source_l, source_r) = (
            &sample.left[..],
            sample.right.as_deref().unwrap_or(&sample.left),
        );
        // A looping voice follows its slice's edges as they move (live markers, [`LIVE_START`]).
        let frames = sample.frames();
        let (starts, settings) = (&self.starts, &self.settings);
        for voice in self
            .voices
            .iter_mut()
            .filter(|v| v.looped && v.stage != Stage::Idle)
        {
            if let Some((_, _, lo, hi)) = bounds(starts, settings, frames, voice.slice) {
                voice.lo = lo as f64;
                voice.hi = hi as f64;
            }
        }
        for voice in self.voices.iter_mut().filter(|v| v.stage != Stage::Idle) {
            for (out_l, out_r) in left.iter_mut().zip(right.iter_mut()) {
                match voice.stage {
                    Stage::Attack => {
                        voice.env += (5.0 - voice.env) * voice.attack;
                        if voice.env > 1.0 {
                            voice.env = 1.0;
                            voice.stage = Stage::Decay;
                        }
                    }
                    Stage::Decay => {
                        let decay = if voice.decay_v.is_nan() {
                            module_decay
                        } else {
                            decay_of(voice.decay_v)
                        };
                        voice.env -= voice.env * decay;
                    }
                    Stage::Fade => voice.env -= voice.env * FAST_FADE,
                    Stage::Idle => {}
                }
                // A looping voice wraps inside its slice; the others end at `end`.
                if voice.looped {
                    if voice.dir > 0.0 && voice.pos >= voice.hi {
                        voice.pos = voice.lo + (voice.pos - voice.hi);
                    } else if voice.dir < 0.0 && voice.pos < voice.lo {
                        voice.pos = voice.hi - (voice.lo - voice.pos).min(voice.hi - voice.lo);
                    }
                }
                let done = if voice.dir > 0.0 {
                    voice.pos >= voice.end
                } else {
                    voice.pos < voice.end
                };
                if done || (voice.stage != Stage::Attack && voice.env < SILENT) {
                    voice.stage = Stage::Idle;
                    break;
                }
                // The dip before the slice's end (its start, played backwards), at least END_FADE long: linear for the
                // default one, an S curve for a fade of the slice's own.
                let window = END_FADE.max(voice.fade_out);
                let to_end = (voice.slice_end - voice.pos) * voice.dir;
                let dip = if voice.looped || to_end <= 0.0 {
                    1.0
                } else if voice.fade_out > 0.0 {
                    s_curve(to_end / window)
                } else {
                    (to_end / window).clamp(0.0, 1.0)
                };
                let rise = if voice.fade_in > 0.0 {
                    s_curve(voice.travel / voice.fade_in)
                } else {
                    1.0
                };
                let gain = (voice.env * dip * rise) as f32 * voice.gain;
                let at = voice.pos.clamp(0.0, (sample.frames() - 1) as f64);
                *out_l += lerp(source_l, at) * gain * voice.gains.0;
                *out_r += lerp(source_r, at) * gain * voice.gains.1;
                let moved = step * voice.speed;
                voice.pos += moved * voice.dir;
                voice.travel += moved;
            }
        }
        // The playheads for the panel.
        let mut count = 0;
        for voice in self.voices.iter().filter(|v| v.stage != Stage::Idle) {
            if count < LIVE_VOICES {
                self.live[1 + 2 * count] = voice.slice as f32;
                self.live[2 + 2 * count] =
                    (voice.pos / frames.max(1) as f64).clamp(0.0, 1.0) as f32;
            }
            count += 1;
        }
        self.live[0] = count.min(LIVE_VOICES) as f32;
    }
}

/// Pitch (p1) in semitones: s = trunc(f64(v)·48 − 24), exact, so at v = f32(k/48)
/// some k land one semitone off k − 24. The playback ratio and the `%d` text both use it.
pub fn pitch_steps(v: f32) -> f64 {
    (f64::from(v) * 48.0 - 24.0).trunc()
}

/// `x` at fractional frame `pos` (< its length) by linear interpolation; the last frame holds.
fn lerp(x: &[f32], pos: f64) -> f32 {
    let i = pos as usize;
    let (a, b) = (x[i], x.get(i + 1).copied().unwrap_or(x[i]));
    a + (b - a) * (pos - i as f64) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each number more is one slice more, the hits that stand out most first; quiet ones do not come by themselves.
    #[test]
    fn a_number_of_hits_is_that_many_slices() {
        // Eight hits, every other one much quieter.
        let left: Vec<f32> = (0..96_000)
            .map(|n| {
                let (k, t) = (n / 12_000, (n % 12_000) as f32 / 48_000.0);
                let loud = if k % 2 == 0 { 0.8 } else { 0.1 };
                loud * (-t * 30.0).exp() * (t * 5_000.0).sin()
            })
            .collect();
        let sample = SampleData {
            sample_rate: 48_000,
            left: left.into(),
            ..Default::default()
        };
        for n in 1..=8 {
            let starts = detect(&sample, sensitivity_for(n));
            assert_eq!((starts.len(), starts[0] < 240), (n, true), "{starts:?}");
        }
        let loud = detect(&sample, CLEAR_HITS);
        assert_eq!(loud.len(), 4, "{loud:?}");
        assert!(
            loud.iter().all(|s| (s + 1_000) % 24_000 < 2_000),
            "{loud:?}"
        );
        assert_eq!(chosen_hits(0.8), None);
    }

    #[test]
    fn the_fft_matches_a_dft() {
        let input: Vec<f64> = (0..128)
            .map(|k| ((k * 37 % 101) as f64 / 50.0 - 1.0) + (TAU * 5.3 * k as f64 / 128.0).sin())
            .collect();
        let (mut re, mut im) = (input.clone(), vec![0.0; 128]);
        fft(&mut re, &mut im);
        for bin in 0..128 {
            let (mut dr, mut di) = (0.0, 0.0);
            for (k, x) in input.iter().enumerate() {
                let phase = -TAU * (bin * k) as f64 / 128.0;
                dr += x * phase.cos();
                di += x * phase.sin();
            }
            assert!(
                (re[bin] - dr).abs() < 1e-9 && (im[bin] - di).abs() < 1e-9,
                "bin {bin}"
            );
        }
    }

    /// The gain of three high-passes at `hz` (44.1 kHz), measured on a settled sine.
    fn high_pass_gain(hz: f64) -> f64 {
        let n = 44_100 * 4;
        let mut x: Vec<f64> = (0..n)
            .map(|t| (TAU * hz * t as f64 / 44_100.0).sin())
            .collect();
        for _ in 0..3 {
            high_pass(&mut x);
        }
        x[n - 44_100..]
            .iter()
            .fold(0.0_f64, |peak, s| peak.max(s.abs()))
    }

    #[test]
    fn three_high_passes_are_3_db_down_near_27_hz() {
        assert!(
            (high_pass_gain(27.0) - 0.5_f64.sqrt()).abs() < 0.05,
            "{}",
            high_pass_gain(27.0)
        );
        assert!(high_pass_gain(1000.0) > 0.99);
        assert!(high_pass_gain(5.0) < 0.03);
    }

    #[test]
    fn frames_cover_the_loop_and_its_window_tail() {
        // n = floor((N + 143)/16).
        for (len, frames) in [(0, 8), (1, 9), (16, 9), (17, 10), (1000, 71)] {
            assert_eq!(detection(&vec![0.0; len]).len(), frames, "{len}");
        }
    }

    #[test]
    fn a_band_rises_by_k_times_its_ratio_and_falls_with_its_time_constant() {
        // Detector step 5's literals: (band, h, T ms, k, ε).
        for (band, hold, ms, k, floor) in [
            (&LOW, 55, 15.0_f64, 4.5, 1e-10 / 1.8),
            (&HIGH, 41, 10.0, 5.0, 1e-10 / 20.0),
        ] {
            let mut raw = vec![1.0; 10];
            raw.extend([2.0; 100]);
            let d = band.detect(&raw);
            assert_eq!(d[0], k * (1.0 / floor - 1.0), "from nothing: E/ε");
            assert_eq!(d[1..10], [0.0; 9]);
            assert_eq!(d[10], k * (2.0 - 1.0));
            assert!(d[11..].iter().all(|&d| d == 0.0));

            // 2 is held for h frames, then E falls by exp(−1/(2.7562·T)) per frame: a return to 1 after m frames of
            // falling rises from 2·fall^m.
            let m = 60;
            let mut raw = vec![2.0];
            raw.extend(vec![0.0; hold + m]);
            raw.push(1.0);
            let fall = (-1.0 / (2.7562 * ms)).exp();
            let want = k * (1.0 / (2.0 * fall.powi(m as i32)) - 1.0);
            let got = band.detect(&raw)[hold + m + 1];
            assert!((got - want).abs() < 1e-9, "{got} vs {want}");
        }
    }

    /// `tempo` (#91): a factory loop's tempo marker wins; without it, each loop's onsets give its own BPM exactly,
    /// but the two-step at 172 reads at half time (its snare is every 2 beats), which `Match tempo...`'s `Double`
    /// fixes. Silence has none.
    #[test]
    fn tempo_is_the_markers_else_each_factory_loops_from_its_onsets() {
        for l in &crate::builtin_loops::LOOPS {
            let mut sample = l.render().unwrap();
            let bpm = f64::from(l.bpm);
            assert_eq!(tempo(&sample), Some(bpm), "{}: marker", l.name);
            sample.meta.tempo = None;
            let want = if l.bpm == 172 { bpm / 2.0 } else { bpm };
            assert_eq!(tempo(&sample), Some(want), "{}: detected", l.name);
        }
        let silence = SampleData {
            sample_rate: 44_100,
            left: vec![0.0; 44_100 * 4].into(),
            right: None,
            meta: Default::default(),
        };
        assert_eq!(tempo(&silence), None);
    }
}
