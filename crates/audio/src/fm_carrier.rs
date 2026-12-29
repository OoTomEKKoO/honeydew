//! The FM carrier for every instrument that is not a Wavetable Osc (owner, 13.12.: the FM Mod works between all
//! instruments).
//!
//! The Wavetable Osc bends its own read phase. Another instrument is a black box that makes finished audio, so its
//! phase cannot be reached. What can be done to any signal is a *modulated delay*: `y(t) = x(t - d(t))` with `d`
//! following the modulator. For a sine that is exactly a phase modulation (the phase moves by `2π·f·d`), so the
//! pitch stays where the keys put it on average, as in a DX or Serum, and any instrument (MiniSynth, SuperSaw, 3x Osc,
//! GM Synth, DW Sampler, Slicer, ...) can be the carrier.
//!
//! What is different from the Wavetable's FM, honestly:
//! - The delay acts on the instrument's whole output, so a chord is bent as one signal, not voice by voice.
//! - The delay is a time, so the phase swing grows with the pitch (a high note gets more FM than a low one). `Key
//!   Track` takes it back a little; the Amount is tuned for the middle of the keyboard.
//! - The carrier answers a little later: the delay line needs a centre delay as large as the swing (1.6 ms per unit of
//!   Amount × multiplier). It follows the Amount and glides.
//!
//! Alias: the modulated read of a band-limited signal makes sidebands past Nyquist. With Anti-Alias on, the signal is
//! interpolated up 2x or 4x by half-band filters, read there with a cubic (Hermite) interpolator, and filtered back
//! down, as the Wavetable Osc does.
//!
//! Real time: everything is allocated at construction.

use std::sync::Arc;

use crate::ProcessContext;
use crate::fm_mod::{FM_CHUNK, FM_RELEASE_SECONDS, FmLink, FmSettings, MIXED_KEY};
use crate::halfband::HalfBand;
use crate::instrument::Instrument;
use crate::wavetable_osc::{MAX_VOICES, envelope_seconds};

/// The delay swing in seconds at an Amount × multiplier of 1 and a modulator at full scale: 1.6 cycles of a 1 kHz tone,
/// as the Wavetable's FM gives 1.6 cycles at any pitch.
const SWING_SECONDS: f32 = 0.0016;
/// The key the swing is right for, and the most it grows towards the low ones, for the MOD bar's tone. A swing that is a
/// time gives a bass next to no FM and a high note far too much; this takes most of that back (owner, 29.12.). An FM
/// Mod in a rack keeps the swing its songs were made with.
const SWING_KEY: f32 = 72.0;
const MAX_WIDE: f32 = 3.0;
/// The most Amount × multiplier there is (Amount 1, multiplier 8).
const MAX_INDEX: f32 = 8.0;
/// The shortest centre delay, in samples at the base rate: room for the interpolator.
const MIN_CENTRE: f32 = 3.0;
/// The centre delay's glide, about 30 ms: it follows the Amount slowly, so that a turned knob bends no more than a
/// vibrato would.
const CENTRE_GLIDE_SECONDS: f32 = 0.03;
/// The Amount's own glide, about 5 ms, as the Wavetable's.
const AMOUNT_GLIDE_SECONDS: f32 = 0.005;

/// One delay line with its half-band stages: a channel of the carrier's signal.
#[derive(Clone)]
struct Line {
    /// The history at the oversampled rate.
    buf: Vec<f32>,
    /// The sample written last.
    at: usize,
    up1: HalfBand,
    up2: [HalfBand; 2],
    dn1: HalfBand,
    dn2: [HalfBand; 2],
}

impl Line {
    fn new(len: usize) -> Self {
        Self {
            buf: vec![0.0; len],
            at: 0,
            up1: HalfBand::new(),
            up2: [HalfBand::new(); 2],
            dn1: HalfBand::new(),
            dn2: [HalfBand::new(); 2],
        }
    }

    fn clear(&mut self) {
        self.buf.fill(0.0);
        self.at = 0;
        self.up1.reset();
        self.dn1.reset();
        for hb in self.up2.iter_mut().chain(self.dn2.iter_mut()) {
            hb.reset();
        }
    }

    /// Writes one high-rate sample.
    #[inline]
    fn push(&mut self, x: f32) {
        self.at += 1;
        if self.at == self.buf.len() {
            self.at = 0;
        }
        self.buf[self.at] = x;
    }

    /// The signal `delay` high-rate samples ago (at least 2), cubic-Hermite interpolated.
    #[inline]
    fn read(&self, delay: f32) -> f32 {
        let len = self.buf.len();
        let whole = delay.floor();
        let t = delay - whole;
        let back = whole as usize;
        // The sample `delay` back lies between the ones `back + 1` (older, y0) and `back` (newer, y1) back.
        let at = |k: usize| self.buf[(self.at + len * 2 - k) % len];
        let (ym1, y0, y1, y2) = (at(back + 2), at(back + 1), at(back), at(back - 1));
        let c1 = 0.5 * (y1 - ym1);
        let c2 = ym1 - 2.5 * y0 + 2.0 * y1 - 0.5 * y2;
        let c3 = 0.5 * (y2 - ym1) + 1.5 * (y0 - y1);
        // The sample `delay` back lies between y0 (older) and y1 (newer): `1 - t` of the way from y0 to y1.
        let x = 1.0 - t;
        ((c3 * x + c2) * x + c1) * x + y0
    }
}

/// An instrument as the carrier of an FM Mod: the instrument's output, read through a delay that the modulator moves.
pub struct FmCarrier {
    inner: Box<dyn Instrument>,
    link: Arc<FmLink>,
    sample_rate: f32,
    /// The instrument's block, and the room for the modulator's.
    scratch: [Vec<f32>; 2],
    modulator: Box<[f32]>,
    voices: Box<[f32]>,
    pre: Vec<f32>,
    lines: [Line; 2],
    /// The up-sampler of the modulator's offset.
    offset_up1: HalfBand,
    offset_up2: [HalfBand; 2],
    /// The oversampling factor the filters' history belongs to.
    factor: usize,
    centre: f32,
    amount: f32,
    /// The notes held, as a bit per key, and the last one's velocity and key.
    held: u128,
    velocity: f32,
    key: u8,
    /// The Amount's envelope, per carrier (one for all notes): like the Wavetable's, restarted by a note on a silent
    /// carrier.
    env: f32,
    attacking: bool,
}

impl FmCarrier {
    /// App thread: `inner` as the carrier of `link`, for blocks of up to `max_block` frames.
    pub fn new(
        inner: Box<dyn Instrument>,
        link: Arc<FmLink>,
        sample_rate: f32,
        max_block: usize,
    ) -> Self {
        let room = max_block.max(1);
        // The largest centre delay at the highest rate, and the interpolator's margin.
        let wide = if link.tone() { MAX_WIDE } else { 1.0 };
        let swing = (wide * SWING_SECONDS * MAX_INDEX * sample_rate) as usize + 16;
        let len = swing * 4 + 16;
        Self {
            inner,
            link,
            sample_rate: sample_rate.max(1.0),
            scratch: [vec![0.0; room], vec![0.0; room]],
            modulator: vec![0.0; FM_CHUNK].into_boxed_slice(),
            voices: vec![0.0; MAX_VOICES * FM_CHUNK].into_boxed_slice(),
            pre: vec![0.0; room],
            lines: [Line::new(len), Line::new(len)],
            offset_up1: HalfBand::new(),
            offset_up2: [HalfBand::new(); 2],
            factor: 1,
            centre: MIN_CENTRE,
            amount: -1.0,
            held: 0,
            velocity: 1.0,
            key: 60,
            env: 0.0,
            attacking: false,
        }
    }

    fn clear(&mut self) {
        for line in &mut self.lines {
            line.clear();
        }
        self.offset_up1.reset();
        for hb in &mut self.offset_up2 {
            hb.reset();
        }
        self.centre = MIN_CENTRE;
        self.amount = -1.0;
        self.env = 0.0;
        self.attacking = false;
    }

    /// One part of a block: `left` and `right` (the output, where the modulator's audible mix goes first), the
    /// instrument's signal for them in `scratch[..][from..from + n]`.
    fn run(
        &mut self,
        left: &mut [f32],
        right: &mut [f32],
        from: usize,
        settings: FmSettings,
        has_pre: bool,
        context: ProcessContext,
    ) {
        let n = left.len();
        // The modulator's signal for this part.
        let mut keys = [-1_i16; MAX_VOICES];
        if has_pre {
            self.modulator[..n].copy_from_slice(&self.pre[from..from + n]);
            keys[0] = MIXED_KEY;
        } else if let Ok(mut modulator) = self.link.modulator.lock() {
            keys = modulator.render(left, right, &mut self.voices, settings.level, context);
            self.modulator[..n].fill(0.0);
            for (slot, &key) in keys.iter().enumerate() {
                if key >= 0 {
                    for (m, v) in self.modulator[..n].iter_mut().zip(&self.voices[slot * n..]) {
                        *m += v;
                    }
                }
            }
        }
        let sounding = keys.iter().any(|&k| k >= 0);

        let rate = self.sample_rate;
        let factor = if settings.amount > 0.0 && (sounding || self.centre > MIN_CENTRE + 0.5) {
            settings.oversample
        } else {
            1
        };
        if factor != self.factor {
            // Another rate: the history of the lines and filters belongs to the old one.
            self.factor = factor;
            for line in &mut self.lines {
                line.clear();
            }
            self.offset_up1.reset();
            for hb in &mut self.offset_up2 {
                hb.reset();
            }
        }
        let k = factor;
        let attack = 1.0 / (envelope_seconds(settings.attack) * rate);
        let decay = if settings.decay >= 0.995 {
            0.0
        } else {
            (4.6 / (envelope_seconds(settings.decay) * rate)).min(1.0)
        };
        let release = 1.0 / (FM_RELEASE_SECONDS * rate);
        let key_scale =
            1.0 - settings.key_track * ((f32::from(self.key) - 36.0) / 72.0).clamp(0.0, 1.0);
        let velocity_scale = 1.0 - settings.velocity * (1.0 - self.velocity);
        let target = settings.amount * settings.multiplier * velocity_scale * key_scale;
        let amount_glide = 1.0 - (-1.0 / (AMOUNT_GLIDE_SECONDS * rate)).exp();
        let centre_glide = 1.0 - (-1.0 / (CENTRE_GLIDE_SECONDS * rate)).exp();
        let wide = match self.link.tone() {
            true => ((SWING_KEY - f32::from(self.key)) / 12.0 * 0.7)
                .exp2()
                .clamp(0.25, MAX_WIDE),
            false => 1.0,
        };
        let swing = wide * SWING_SECONDS * rate;
        let gate = self.held != 0;
        for i in 0..n {
            self.env = if !gate {
                (self.env - release).max(0.0)
            } else if self.attacking {
                let rising = self.env + attack;
                self.attacking = rising < 1.0;
                rising.min(1.0)
            } else {
                self.env - self.env * decay
            };
            self.amount = if self.amount < 0.0 {
                target
            } else {
                self.amount + (target - self.amount) * amount_glide
            };
            // The centre delay follows the swing the Amount allows (not the envelope: that would move the delay, and
            // so the pitch, with every note).
            let centre_target = MIN_CENTRE + target * swing;
            self.centre += (centre_target - self.centre) * centre_glide;
            let reach = (self.centre - MIN_CENTRE).max(0.0);
            let offset = (self.amount * self.env * self.modulator[i] * swing).clamp(-reach, reach);
            // The offset at the oversampled rate.
            let mut offsets = [offset; 4];
            if k > 1 {
                let [a, b] = self.offset_up1.up(offset);
                if k == 2 {
                    offsets[..2].copy_from_slice(&[a, b]);
                } else {
                    let [c, d] = self.offset_up2[0].up(a);
                    let [e, f] = self.offset_up2[1].up(b);
                    offsets = [c, d, e, f];
                }
            }
            for (c, out) in [&mut *left, &mut *right].into_iter().enumerate() {
                let x = self.scratch[c][from + i];
                let line = &mut self.lines[c];
                // The signal at the oversampled rate.
                let mut high = [x; 4];
                match k {
                    1 => {}
                    2 => {
                        let [a, b] = line.up1.up(x);
                        high[..2].copy_from_slice(&[a, b]);
                    }
                    _ => {
                        let [a, b] = line.up1.up(x);
                        let [c0, d0] = line.up2[0].up(a);
                        let [e0, f0] = line.up2[1].up(b);
                        high = [c0, d0, e0, f0];
                    }
                }
                let mut read = [0.0_f32; 4];
                for j in 0..k {
                    line.push(high[j]);
                    let delay = ((self.centre + offsets[j]) * k as f32).max(3.0);
                    read[j] = line.read(delay);
                }
                out[i] += match k {
                    1 => read[0],
                    2 => line.dn1.down(read[0], read[1]),
                    _ => {
                        let a = line.dn2[0].down(read[0], read[1]);
                        let b = line.dn2[1].down(read[2], read[3]);
                        line.dn1.down(a, b)
                    }
                };
            }
        }
    }
}

impl Instrument for FmCarrier {
    fn set_parameter(&mut self, index: usize, value: f32) {
        self.inner.set_parameter(index, value);
    }

    fn note_on(&mut self, key: u8, velocity: f32, pan: f32) {
        if self.held == 0 {
            self.env = 0.0;
            self.attacking = true;
        }
        if key < 128 {
            self.held |= 1 << key;
        }
        (self.key, self.velocity) = (key, velocity);
        self.inner.note_on(key, velocity, pan);
    }

    fn note_off(&mut self, key: u8) {
        if key < 128 {
            self.held &= !(1 << key);
        }
        self.inner.note_off(key);
    }

    fn all_notes_off(&mut self) {
        self.held = 0;
        self.inner.all_notes_off();
    }

    fn reset(&mut self) {
        self.held = 0;
        self.clear();
        self.inner.reset();
    }

    fn process(&mut self, left: &mut [f32], right: &mut [f32], context: ProcessContext) {
        let frames = left.len().min(right.len());
        let room = self.scratch[0].len();
        let settings = self.link.settings();
        let mut start = 0;
        while start < frames {
            // The instrument renders a block at a time into the scratch; the delay reads it in chunks.
            let n = (frames - start).min(room);
            for ch in &mut self.scratch {
                ch[..n].fill(0.0);
            }
            let [sl, sr] = &mut self.scratch;
            self.inner.process(&mut sl[..n], &mut sr[..n], context);
            // A block the engine rendered ahead (effects between the modulator and the Mod) is heard once.
            let mut pre = std::mem::take(&mut self.pre);
            let has_pre = start == 0 && n == frames && self.link.take_pre(frames, &mut pre);
            self.pre = pre;
            let mut done = 0;
            while done < n {
                let c = (n - done).min(FM_CHUNK);
                let a = start + done;
                self.run(
                    &mut left[a..a + c],
                    &mut right[a..a + c],
                    done,
                    settings,
                    has_pre,
                    context,
                );
                done += c;
            }
            start += n;
        }
    }

    fn set_tempo_bpm(&mut self, bpm: f32) {
        self.inner.set_tempo_bpm(bpm);
    }

    fn set_controller(&mut self, index: usize, value: f32) {
        self.inner.set_controller(index, value);
    }

    fn takes_pedal(&self) -> bool {
        self.inner.takes_pedal()
    }

    fn set_setting(&mut self, key: u32, value: f32) {
        self.inner.set_setting(key, value);
    }

    fn set_slide(&mut self, pitch: f32, pan: f32, velocity: f32) {
        self.inner.set_slide(pitch, pan, velocity);
    }

    fn freezes_when_disabled(&self) -> bool {
        self.inner.freezes_when_disabled()
    }

    fn analysis(&self) -> &[f32] {
        self.inner.analysis()
    }
}
