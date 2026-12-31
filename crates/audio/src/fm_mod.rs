//! The FM Mod: the second module of the modular rack (ROADMAP section A). It sits between two Wavetable Oscs: the osc
//! above it is the modulator, the osc below it the carrier; the modulator's signal bends the carrier's read phase
//! (phase modulation, as a DX or Serum does it), so the pitch stays where the keys put it.
//!
//! How it is wired. The Mod itself makes no sound: it holds the settings (Amount, Mod Level, Velocity, Key Track, the
//! Amount's envelope, Anti-Alias) in an [`FmLink`] that the engine shares between the three modules when it builds the
//! rack ([`FmLink::new`]). The modulator osc lives inside the link (the module above the Mod is only a [`SharedOsc`]
//! that forwards its notes and params to it); the carrier ([`crate::wavetable_osc::WavetableOsc::with_fm`]) renders it
//! block by block, voice for voice, so the modulator's voice that plays a key bends the carrier's voice of the same
//! key. A carrier voice whose key has no modulator voice hears all modulator voices mixed.
//!
//! Real time: everything is allocated at construction (the modulator's voices, the carrier's chunk buffer); the settings
//! are atomics, the modulator sits behind a mutex that only the audio thread takes while the rack plays.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use crate::ProcessContext;
use crate::instrument::{Instrument, QUALITY, Quality};
use crate::wavetable_osc::WavetableOsc;

/// The module's type id (the next after the Wavetable Osc's 1011).
pub const FM_MOD: u16 = 1012;

/// Params: Enable, Amount, Mod Level, Velocity, Key Track, Anti-Alias, then the envelope of the amount.
pub const PARAMS: usize = 11;
pub const ENABLE: usize = 0;
pub const AMOUNT: usize = 1;
pub const MOD_LEVEL: usize = 2;
pub const VELOCITY: usize = 3;
pub const KEY_TRACK: usize = 4;
pub const ALIAS: usize = 5;
pub const ATTACK: usize = 6;
pub const DECAY: usize = 7;
pub const SUSTAIN: usize = 8;
pub const RELEASE: usize = 9;
/// The Amount multiplier menu's slot (added after the first prototype, so it is the last).
pub const MULTIPLIER: usize = 10;

/// The Amount multiplier menu: what the Amount knob's full turn is worth, times the base depth.
pub const MULTIPLIER_ITEMS: [&str; 4] = ["1x", "2x", "4x", "8x"];

/// The Mod Level's gain at 100 %: a bit above the modulator's own level, so a modulator heard on its own is not
/// quieter than the carrier.
pub const LEVEL_BOOST: f32 = 1.5;

/// The fixed release of the Amount's envelope (the knobs of Sustain and Release are gone; the slots stay so that
/// older songs load).
pub const FM_RELEASE_SECONDS: f32 = 0.06;

/// The Anti-Alias menu: how often the carrier is read per sample while FM runs.
pub const ALIAS_ITEMS: [&str; 3] = ["Off", "2x", "4x"];
/// The MOD bar's FM has more.
pub const TONE_ALIAS_ITEMS: [&str; 5] = ["Off", "2x", "4x", "8x", "16x"];
/// The highest of them.
pub const MAX_RATE: usize = 16;

/// The setting of a link only the MOD bar's FM has: how hard its tone's edges are, and how hard what it bends is driven.
pub(crate) const BITE: usize = PARAMS;
/// The others only it has: how long the amount stays at its top, where it falls to, and how its rise and its fall bend.
pub(crate) const HOLD: usize = PARAMS + 1;
pub(crate) const FLOOR: usize = PARAMS + 2;
pub(crate) const BEND_UP: usize = PARAMS + 3;
pub(crate) const BEND_DOWN: usize = PARAMS + 4;
const SETTINGS: usize = PARAMS + 5;

/// A soft clip: straight at first, ±1 from ±3 on.
#[inline]
pub(crate) fn soft(x: f32) -> f32 {
    let x = x.clamp(-3.0, 3.0);
    x * (27.0 + x * x) / (27.0 + 9.0 * x * x)
}

/// BITE at `v` on what is bent: driven into the clip at the high rate, and back to about the loudness it had. The gain in
/// front and the one behind.
pub(crate) fn driven(v: f32) -> (f32, f32) {
    let k = 1.0 + 3.0 * v * v;
    (k, k.powf(-0.88))
}

/// What the params start at: a moderate Amount, the modulator silent, no velocity or key scaling, 2x anti-alias, and an
/// envelope that holds the Amount (instant attack, full sustain).
pub const DEFAULTS: [f32; PARAMS] = [1.0, 0.3, 0.0, 0.0, 0.0, 0.5, 0.0, 1.0, 1.0, 0.48, 0.0];

/// The frames a carrier renders at a time (its buffer holds this many per modulator voice).
pub const FM_CHUNK: usize = 512;

/// One block's snapshot of the Mod's settings, as the carrier reads them.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FmSettings {
    pub amount: f32,
    pub level: f32,
    pub velocity: f32,
    pub key_track: f32,
    /// 1 (Off), 2 or 4.
    pub oversample: usize,
    /// The Amount multiplier: 1, 2, 4 or 8.
    pub multiplier: f32,
    pub attack: f32,
    /// 1 holds the Amount; less fades it out, the sooner the lower.
    pub decay: f32,
    /// 0 for an FM Mod.
    pub bite: f32,
    /// 0 for none.
    pub hold: f32,
    pub sustain: f32,
    pub bends: [f32; 2],
}

/// The amount's envelope: rise, hold, and the fall to where it stays. The FM Mod's falls to nothing.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct AmountEnv {
    pub env: f32,
    pub attacking: bool,
    /// Frames it still stays at its top.
    held: f32,
}

/// The steps of an [`AmountEnv`] a frame.
#[derive(Clone, Copy, Debug)]
pub(crate) struct EnvRates {
    pub attack: f32,
    hold: f32,
    decay: f32,
    sustain: f32,
    bends: [f32; 2],
}

impl EnvRates {
    pub(crate) fn of(s: &FmSettings, sample_rate: f32) -> Self {
        let frames = |v: f32| crate::wavetable_osc::envelope_seconds(v) * sample_rate;
        Self {
            attack: 1.0 / frames(s.attack),
            hold: if s.hold > 0.0 { frames(s.hold) } else { 0.0 },
            // The FM Mod's at 100 % holds the amount for ever; lower settings fade it to nothing, the sooner the lower.
            decay: match s.decay >= 0.995 && s.sustain <= 0.0 {
                true => 0.0,
                false => (4.6 / frames(s.decay)).min(1.0),
            },
            sustain: s.sustain,
            bends: s.bends,
        }
    }
}

impl AmountEnv {
    pub(crate) const IDLE: Self = Self {
        env: 0.0,
        attacking: false,
        held: 0.0,
    };

    /// Where it is, as [`crate::wavetable_osc::envelope_place`] has it.
    pub(crate) fn place(&self, r: &EnvRates) -> f32 {
        let kept = if r.hold > 0.0 {
            self.held / r.hold
        } else {
            0.0
        };
        let on = (self.attacking, true);
        crate::wavetable_osc::envelope_place(self.env, on, kept, 0.0, r.sustain)
    }

    pub(crate) fn strike(&mut self) {
        *self = Self {
            attacking: true,
            ..Self::default()
        };
    }

    /// The next frame's height.
    #[inline]
    pub(crate) fn step(&mut self, r: &EnvRates) -> f32 {
        if self.attacking {
            self.env += r.attack;
            if self.env >= 1.0 {
                (self.env, self.attacking, self.held) = (1.0, false, r.hold);
            }
        } else if self.held >= 1.0 {
            self.held -= 1.0;
        } else {
            self.env += (r.sustain - self.env) * r.decay;
        }
        let skews = [r.bends[0], r.bends[1], 0.5];
        let on = self.attacking;
        crate::wavetable_osc::shaped_level(self.env, on, true, 0.0, r.sustain, skews)
    }
}

/// The settings and the modulator osc, shared by the three modules of one FM chain.
pub struct FmLink {
    settings: [AtomicU32; SETTINGS],
    pub(crate) modulator: Mutex<Modulator>,
    /// The modulator is the MOD bar's own tone.
    tone: bool,
    /// The track's [`Quality`], by its number.
    quality: AtomicU32,
    /// Where the newest note is in the amount's envelope, for the window's light.
    place: AtomicU32,
    /// The modulator's block as the engine rendered it at the Mod's turn, when effects sit between the modulator and
    /// the Mod ([`Self::render_pre`]).
    pub(crate) pre: Mutex<PreRender>,
}

/// The modulator's block rendered ahead, with the effects between it and the Mod applied: what the carrier hears.
#[derive(Default)]
pub(crate) struct PreRender {
    left: Vec<f32>,
    right: Vec<f32>,
    /// The mono mix of `left` and `right`: the signal that bends every carrier voice.
    pub(crate) mono: Vec<f32>,
    pub(crate) frames: usize,
    pub(crate) ready: bool,
}

/// What the engine needs of an FM Mod's module to run the effects between the modulator and the Mod on the
/// modulator's signal alone (owner, 13.12.): the link, and which of the channel's effects they are.
pub struct FmPre {
    pub link: Arc<FmLink>,
    /// The instance id of the modulator instrument above the Mod.
    pub source: i32,
    /// The channel's effect indices between the modulator and the Mod.
    pub effects: std::ops::Range<usize>,
}

/// The key a non-wavetable modulator's one mixed signal is filed under: no real note has it, so every carrier voice
/// hears it as "all modulator voices mixed".
pub(crate) const MIXED_KEY: i16 = 1000;

/// The instrument above an FM Mod. A Wavetable Osc is rendered voice for voice, so that the carrier voice of a key
/// is bent by the modulator voice of the same key. Any other instrument (MiniSynth, SuperSaw, 3x Osc, GM Synth,
/// DW Sampler, Slicer, ...) is rendered as it is, and its mono mix bends every carrier voice (owner, 12.12.: the Mod is
/// universal between instruments).
pub enum Modulator {
    Wave(Box<WavetableOsc>),
    Other(Box<OtherModulator>),
    /// The MOD bar's own ([`crate::fm_tone`]), voice for voice too.
    Tone(Box<crate::fm_tone::FmTone>),
}

/// A modulator that is not a Wavetable Osc: the instrument, whether its Enable is on, and the block it renders to.
pub struct OtherModulator {
    instrument: Box<dyn Instrument>,
    enabled: bool,
    left: Box<[f32]>,
    right: Box<[f32]>,
}

impl Modulator {
    /// App thread: wraps `instrument`, with room for the largest chunk.
    pub fn other(instrument: Box<dyn Instrument>) -> Self {
        Self::Other(Box::new(OtherModulator {
            instrument,
            enabled: true,
            left: vec![0.0; FM_CHUNK].into_boxed_slice(),
            right: vec![0.0; FM_CHUNK].into_boxed_slice(),
        }))
    }

    pub(crate) fn render(
        &mut self,
        left: &mut [f32],
        right: &mut [f32],
        buf: &mut [f32],
        gain: f32,
        context: ProcessContext,
    ) -> [i16; crate::wavetable_osc::MAX_VOICES] {
        let mut keys = [-1_i16; crate::wavetable_osc::MAX_VOICES];
        match self {
            Self::Wave(osc) => return osc.render_modulator(left, right, buf, gain),
            Self::Tone(tone) => return tone.render(left.len().min(right.len()), 1, buf),
            Self::Other(o) => {
                let n = left.len().min(right.len()).min(FM_CHUNK).min(buf.len());
                if !o.enabled || n == 0 {
                    return keys;
                }
                o.left[..n].fill(0.0);
                o.right[..n].fill(0.0);
                o.instrument
                    .process(&mut o.left[..n], &mut o.right[..n], context);
                let mut peak = 0.0_f32;
                for i in 0..n {
                    let mono = 0.5 * (o.left[i] + o.right[i]);
                    buf[i] = mono;
                    peak = peak.max(mono.abs());
                    left[i] += o.left[i] * gain;
                    right[i] += o.right[i] * gain;
                }
                // Silence is no modulator voice: the carrier then reads plainly and does not oversample.
                if peak > 1e-5 {
                    keys[0] = MIXED_KEY;
                }
            }
        }
        keys
    }

    /// The MOD bar's tone at `rate` values a sample ([`crate::fm_tone::FmTone::render`]).
    pub(crate) fn render_tone(
        &mut self,
        frames: usize,
        rate: usize,
        buf: &mut [f32],
        heard: crate::fm_tone::Heard,
    ) -> [i16; crate::wavetable_osc::MAX_VOICES] {
        match self {
            Self::Tone(tone) => {
                tone.heard(heard);
                tone.render(frames, rate, buf)
            }
            _ => [-1; crate::wavetable_osc::MAX_VOICES],
        }
    }

    /// The modulator as a plain instrument: its voices mixed into `left` and `right`, as a rack would hear it.
    fn render_plain(&mut self, left: &mut [f32], right: &mut [f32], context: ProcessContext) {
        match self {
            Self::Tone(_) => {}
            Self::Wave(osc) => {
                if osc.is_enabled() {
                    osc.process(left, right, context);
                }
            }
            Self::Other(o) => {
                if o.enabled {
                    o.instrument.process(left, right, context);
                }
            }
        }
    }

    fn set_parameter(&mut self, index: usize, value: f32) {
        match self {
            Self::Wave(osc) => osc.set_parameter(index, value),
            Self::Tone(tone) => tone.set_parameter(index, value),
            Self::Other(o) => {
                // Enable (param 0) gates the render here: the Mod's module never runs the modulator itself.
                if index == 0 {
                    o.enabled = value >= 0.5;
                }
                o.instrument.set_parameter(index, value);
            }
        }
    }

    pub(crate) fn instrument(&mut self) -> &mut dyn Instrument {
        match self {
            Self::Tone(tone) => &mut **tone,
            Self::Wave(osc) => &mut **osc,
            Self::Other(o) => &mut *o.instrument,
        }
    }
}

impl FmLink {
    /// App thread: a link around `modulator`, the osc above the Mod, with the default settings.
    pub fn new(modulator: Modulator, max_block: usize) -> Arc<Self> {
        let room = max_block.max(1);
        Arc::new(Self {
            settings: std::array::from_fn(|k| {
                let bend = if [BEND_UP, BEND_DOWN].contains(&k) {
                    0.5
                } else {
                    0.0
                };
                AtomicU32::new(DEFAULTS.get(k).copied().unwrap_or(bend).to_bits())
            }),
            tone: matches!(modulator, Modulator::Tone(_)),
            quality: AtomicU32::new(0),
            place: AtomicU32::new(0),
            modulator: Mutex::new(modulator),
            pre: Mutex::new(PreRender {
                left: vec![0.0; room],
                right: vec![0.0; room],
                mono: vec![0.0; room],
                frames: 0,
                ready: false,
            }),
        })
    }

    /// Takes the setting [`QUALITY`]; `false` for another one.
    pub(crate) fn takes_quality(&self, key: u32, value: f32) -> bool {
        if key == QUALITY {
            self.quality.store(value as u32, Ordering::Relaxed);
        }
        key == QUALITY
    }

    /// Says where the newest note is in the amount's envelope.
    pub(crate) fn show(&self, place: f32) {
        self.place.store(place.to_bits(), Ordering::Relaxed);
    }

    pub(crate) fn place(&self) -> f32 {
        f32::from_bits(self.place.load(Ordering::Relaxed))
    }

    /// Whether the modulator is the MOD bar's own tone.
    pub(crate) fn tone(&self) -> bool {
        self.tone
    }

    /// Audio thread, at the Mod's turn in the rack when effects sit between the modulator and the Mod: renders the
    /// modulator's block plain (one voice mix, no per-voice signal: the effects see a stereo signal), lets `effects`
    /// work on it, and keeps its mono mix for the carrier. The modulator's audible mix (× Mod Level) goes into `left` and
    /// `right`. A carrier that finds the block ([`Self::take_pre`]) bends by it.
    pub fn render_pre<E>(
        &self,
        left: &mut [f32],
        right: &mut [f32],
        context: ProcessContext,
        effects: impl FnOnce(&mut [f32], &mut [f32]) -> Result<(), E>,
    ) -> Result<(), E> {
        let level = self.settings().level;
        let (Ok(mut modulator), Ok(mut pre)) = (self.modulator.lock(), self.pre.lock()) else {
            return Ok(());
        };
        let n = left.len().min(right.len()).min(pre.left.len());
        pre.ready = false;
        if n == 0 {
            return Ok(());
        }
        let PreRender {
            left: pl,
            right: pr,
            mono,
            frames,
            ready,
        } = &mut *pre;
        pl[..n].fill(0.0);
        pr[..n].fill(0.0);
        modulator.render_plain(&mut pl[..n], &mut pr[..n], context);
        effects(&mut pl[..n], &mut pr[..n])?;
        for i in 0..n {
            mono[i] = 0.5 * (pl[i] + pr[i]);
            left[i] += pl[i] * level;
            right[i] += pr[i] * level;
        }
        *frames = n;
        *ready = true;
        Ok(())
    }

    /// The most frames a pre-rendered block holds.
    pub(crate) fn capacity(&self) -> usize {
        self.pre.lock().map_or(0, |pre| pre.mono.len())
    }

    /// The carrier, at its turn: copies the block [`Self::render_pre`] made for `frames` frames into `into`, and
    /// takes it (a block is heard once). `false` when there is none, and the carrier renders the modulator itself.
    pub(crate) fn take_pre(&self, frames: usize, into: &mut [f32]) -> bool {
        let Ok(mut pre) = self.pre.lock() else {
            return false;
        };
        if !pre.ready || pre.frames != frames || into.len() < frames {
            return false;
        }
        pre.ready = false;
        into[..frames].copy_from_slice(&pre.mono[..frames]);
        true
    }

    pub(crate) fn set(&self, index: usize, value: f32) {
        if let Some(slot) = self.settings.get(index) {
            slot.store(value.to_bits(), Ordering::Relaxed);
        }
    }

    fn get(&self, index: usize) -> f32 {
        f32::from_bits(self.settings[index].load(Ordering::Relaxed))
    }

    pub(crate) fn settings(&self) -> FmSettings {
        let items = match self.tone {
            true => TONE_ALIAS_ITEMS.len(),
            false => ALIAS_ITEMS.len(),
        };
        let alias = ((self.get(ALIAS) * (items - 1) as f32).round() as usize).min(items - 1);
        let mult = ((self.get(MULTIPLIER) * (MULTIPLIER_ITEMS.len() - 1) as f32).round() as usize)
            .min(MULTIPLIER_ITEMS.len() - 1);
        // A disabled Mod bends nothing and leaves the modulator silent.
        let on = self.get(ENABLE) >= 0.5;
        FmSettings {
            amount: if on { self.get(AMOUNT) } else { 0.0 },
            level: if on {
                self.get(MOD_LEVEL) * LEVEL_BOOST
            } else {
                0.0
            },
            velocity: self.get(VELOCITY),
            key_track: self.get(KEY_TRACK),
            oversample: (1 << alias)
                .min(Quality::of(self.quality.load(Ordering::Relaxed) as usize).most()),
            bite: self.get(BITE),
            attack: self.get(ATTACK),
            decay: self.get(DECAY),
            hold: self.get(HOLD),
            sustain: self.get(FLOOR),
            bends: [self.get(BEND_UP), self.get(BEND_DOWN)],
            multiplier: [1.0, 2.0, 4.0, 8.0][mult],
        }
    }
}

/// The FM Mod as a rack module: it takes its params into the link and sounds nothing itself.
pub struct FmMod {
    link: Option<Arc<FmLink>>,
}

impl FmMod {
    /// A Mod with the chain it belongs to; `None` when it has no osc on both sides (it then does nothing).
    pub fn new(link: Option<Arc<FmLink>>) -> Self {
        Self { link }
    }
}

impl Instrument for FmMod {
    fn set_parameter(&mut self, index: usize, value: f32) {
        if let Some(link) = &self.link
            && index < PARAMS
            && value.is_finite()
        {
            link.set(index, value.clamp(0.0, 1.0));
        }
    }

    fn set_setting(&mut self, key: u32, value: f32) {
        if let Some(link) = &self.link {
            link.takes_quality(key, value);
        }
    }

    fn note_on(&mut self, _key: u8, _velocity: f32, _pan: f32) {}

    fn note_off(&mut self, _key: u8) {}

    fn all_notes_off(&mut self) {}

    fn reset(&mut self) {}

    fn process(&mut self, _left: &mut [f32], _right: &mut [f32], _context: ProcessContext) {}
}

/// The osc above an FM Mod: a rack module that only forwards to the modulator osc inside the [`FmLink`], which the
/// carrier below the Mod renders. It adds nothing to the mix itself.
pub struct SharedOsc(pub Arc<FmLink>);

impl SharedOsc {
    fn with(&self, f: impl FnOnce(&mut dyn Instrument)) {
        if let Ok(mut modulator) = self.0.modulator.lock() {
            f(modulator.instrument());
        }
    }
}

impl Instrument for SharedOsc {
    fn set_parameter(&mut self, index: usize, value: f32) {
        if let Ok(mut modulator) = self.0.modulator.lock() {
            modulator.set_parameter(index, value);
        }
    }

    fn note_on(&mut self, key: u8, velocity: f32, pan: f32) {
        self.with(|osc| osc.note_on(key, velocity, pan));
    }

    fn note_off(&mut self, key: u8) {
        self.with(|osc| osc.note_off(key));
    }

    fn all_notes_off(&mut self) {
        self.with(|osc| osc.all_notes_off());
    }

    fn reset(&mut self) {
        self.with(|osc| osc.reset());
    }

    fn process(&mut self, _left: &mut [f32], _right: &mut [f32], _context: ProcessContext) {}

    fn set_controller(&mut self, index: usize, value: f32) {
        self.with(|osc| osc.set_controller(index, value));
    }

    fn set_tempo_bpm(&mut self, bpm: f32) {
        self.with(|osc| osc.set_tempo_bpm(bpm));
    }

    fn set_setting(&mut self, key: u32, value: f32) {
        self.with(|osc| osc.set_setting(key, value));
    }

    fn set_slide(&mut self, pitch: f32, pan: f32, velocity: f32) {
        self.with(|osc| osc.set_slide(pitch, pan, velocity));
    }
}
