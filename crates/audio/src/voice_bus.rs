//! The voice bus (prototype): the fixed lanes one rack's voice modules pass between them, from top to bottom.
//!
//! A rack that holds a Mod module between two oscillators needs the upper oscillator's signal, voice by voice, in the
//! lower one. The bus carries it: one **lane** per voice with the voice's samples for one block, its phase (for Sync)
//! and a few notes about the voice (key, velocity, whether the key is still held). The oscillator above writes its lanes,
//! the module below reads them. Nothing here allocates: the lanes are fixed arrays, and a bus is made once when the
//! engine is built. A rack runs on one thread, module after module, so no lock or atomic is needed.
//!
//! This file is a prototype to prove the design (`tests/voice_bus.rs`); no module uses it yet.

/// The voices a bus has lanes for. The GM Synth has the same number; the real modules fix their own limit from the
/// worst-case test.
pub const BUS_VOICES: usize = 4;

/// The frames a lane holds: the block the voice modules render in (the GM Synth's `BLOCK` too).
pub const BUS_BLOCK: usize = 32;

/// One voice's signal for one block, and what the modules below need to know about the voice.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lane {
    /// The voice's samples, `frames` of them are valid.
    pub signal: [f32; BUS_BLOCK],
    /// The voice oscillator's phase in cycles (0..1) at each sample: Sync restarts the carrier when it wraps.
    pub phase: [f32; BUS_BLOCK],
    /// The voice's key (0..=127) and velocity (0..=1).
    pub key: u8,
    pub velocity: f32,
    /// The key is still held (the release has not started).
    pub gate: bool,
    /// The voice sounds: a silent lane is skipped by the modules below.
    pub active: bool,
}

impl Lane {
    const SILENT: Lane = Lane {
        signal: [0.0; BUS_BLOCK],
        phase: [0.0; BUS_BLOCK],
        key: 0,
        velocity: 0.0,
        gate: false,
        active: false,
    };
}

/// The lanes of one rack, one per voice.
#[derive(Clone, Debug, PartialEq)]
pub struct VoiceBus {
    pub lanes: [Lane; BUS_VOICES],
    /// The frames of the current block (at most [`BUS_BLOCK`]).
    pub frames: usize,
}

impl Default for VoiceBus {
    fn default() -> Self {
        Self::new()
    }
}

impl VoiceBus {
    pub const fn new() -> Self {
        Self {
            lanes: [Lane::SILENT; BUS_VOICES],
            frames: 0,
        }
    }

    /// Starts a block of `frames` frames (clamped to [`BUS_BLOCK`]) with every lane silent.
    pub fn begin(&mut self, frames: usize) {
        self.frames = frames.min(BUS_BLOCK);
        for lane in &mut self.lanes {
            lane.active = false;
            lane.signal[..BUS_BLOCK].fill(0.0);
        }
    }

    /// Adds the lanes of the block into `out` (the voices mixed down: where a group of voice modules ends).
    pub fn mix_down(&self, out: &mut [f32]) {
        for lane in self.lanes.iter().filter(|lane| lane.active) {
            for (o, s) in out.iter_mut().zip(&lane.signal[..self.frames]) {
                *o += s;
            }
        }
    }

    /// All lanes added into one signal: what a **free modulator** gives every carrier voice, when modulator and
    /// carrier do not hear the same notes and their voices cannot be paired one by one.
    pub fn sum_lanes(&self, out: &mut [f32; BUS_BLOCK]) {
        out.fill(0.0);
        for lane in self.lanes.iter().filter(|lane| lane.active) {
            for (o, s) in out.iter_mut().zip(&lane.signal[..self.frames]) {
                *o += s;
            }
        }
    }
}
