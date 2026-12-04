//! The voice bus prototype ([`honeydew_audio::voice_bus`]): FM from the oscillator above into the one below, voice by
//! voice, with nothing allocated while it runs, the same voice slots in both oscillators, and the free modulator for
//! voices that cannot be paired. The two oscillators here are toys (a sine and a release); the real modules come later.
//! A benchmark (`cargo test --release -- --ignored --nocapture`) prints what the bus costs against the GM Synth.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::f64::consts::TAU;

use honeydew_audio::ProcessContext;
use honeydew_audio::gmsynth::GmSynth;
use honeydew_audio::instrument::Instrument;
use honeydew_audio::voice_bus::{BUS_BLOCK, BUS_VOICES, VoiceBus};

struct Counting;

thread_local! {
    static CALLS: Cell<usize> = const { Cell::new(0) };
}

fn count() {
    let _ = CALLS.try_with(|calls| calls.set(calls.get() + 1));
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        count();
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        count();
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        count();
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

fn allocator_calls(f: impl FnOnce()) -> usize {
    let before = CALLS.with(Cell::get);
    f();
    CALLS.with(Cell::get) - before
}

const RATE: f64 = 48_000.0;
/// A released voice fades out over this many frames, then it is free.
const RELEASE: u32 = 256;

#[derive(Clone, Copy, Default)]
struct ToyVoice {
    key: u8,
    velocity: f32,
    gate: bool,
    /// Frames since the release, while the voice fades out.
    released: u32,
    sounding: bool,
    /// Start serial: the smallest is the oldest.
    age: u64,
    phase: f64,
}

/// A sine oscillator with the GM Synth's voice allocation (the free voice from the top, else the oldest) and a short
/// linear release. `ratio` scales its frequency.
struct ToyOsc {
    voices: [ToyVoice; BUS_VOICES],
    serial: u64,
    ratio: f64,
}

/// How a carrier takes the modulator above it.
#[derive(Clone, Copy)]
enum Take {
    /// Voice i modulates voice i.
    PerVoice,
    /// Every modulator voice added into one signal, which every carrier voice hears.
    Free,
}

impl ToyOsc {
    fn new(ratio: f64) -> Self {
        Self {
            voices: [ToyVoice::default(); BUS_VOICES],
            serial: 0,
            ratio,
        }
    }

    fn note_on(&mut self, key: u8, velocity: f32) {
        let index = (0..BUS_VOICES)
            .rev()
            .find(|&i| !self.voices[i].sounding)
            .or_else(|| (0..BUS_VOICES).min_by_key(|&i| self.voices[i].age))
            .unwrap_or(0);
        self.serial += 1;
        self.voices[index] = ToyVoice {
            key,
            velocity,
            gate: true,
            released: 0,
            sounding: true,
            age: self.serial,
            phase: 0.0,
        };
    }

    fn note_off(&mut self, key: u8) {
        for voice in self
            .voices
            .iter_mut()
            .filter(|v| v.sounding && v.gate && v.key == key)
        {
            voice.gate = false;
        }
    }

    /// Which key each voice slot plays, `None` for a free one.
    fn slots(&self) -> [Option<u8>; BUS_VOICES] {
        std::array::from_fn(|i| self.voices[i].sounding.then_some(self.voices[i].key))
    }

    fn hz(&self, key: u8) -> f64 {
        440.0 * ((f64::from(key) - 69.0) / 12.0).exp2() * self.ratio
    }

    /// One block into `out`'s lanes. With `modulator` the carrier's phase is moved by `index` cycles times the
    /// modulator's sample: FM.
    #[allow(
        clippy::needless_range_loop,
        reason = "n indexes several arrays of one block at once"
    )]
    fn render(
        &mut self,
        modulator: Option<(&VoiceBus, f64, Take)>,
        out: &mut VoiceBus,
        frames: usize,
    ) {
        out.begin(frames);
        let mut free = [0.0_f32; BUS_BLOCK];
        if let Some((bus, _, Take::Free)) = modulator {
            bus.sum_lanes(&mut free);
        }
        for i in 0..BUS_VOICES {
            let step = self.ratio_step(self.voices[i].key);
            let voice = &mut self.voices[i];
            if !voice.sounding {
                continue;
            }
            let lane = &mut out.lanes[i];
            lane.active = true;
            lane.key = voice.key;
            lane.velocity = voice.velocity;
            lane.gate = voice.gate;
            for n in 0..frames {
                let amp = if voice.gate {
                    1.0
                } else {
                    (1.0 - f64::from(voice.released) / f64::from(RELEASE)).max(0.0)
                };
                let m = match modulator {
                    Some((bus, index, Take::PerVoice)) => index * f64::from(bus.lanes[i].signal[n]),
                    Some((_, index, Take::Free)) => index * f64::from(free[n]),
                    None => 0.0,
                };
                lane.signal[n] = ((TAU * (voice.phase + m)).sin() * amp) as f32 * voice.velocity;
                lane.phase[n] = voice.phase as f32;
                voice.phase = (voice.phase + step).fract();
                if !voice.gate {
                    voice.released += 1;
                    if voice.released >= RELEASE {
                        voice.sounding = false;
                    }
                }
            }
        }
    }

    fn ratio_step(&self, key: u8) -> f64 {
        self.hz(key) / RATE
    }
}

/// The carrier's expected sample n for a voice that plays `key` with a sine modulator of `ratio`, in plain f64.
fn expected_fm(
    key: u8,
    velocity: f32,
    carrier_ratio: f64,
    modulator_ratio: f64,
    index: f64,
    n: usize,
) -> f64 {
    let hz = |ratio: f64| 440.0 * ((f64::from(key) - 69.0) / 12.0).exp2() * ratio;
    let t = n as f64 / RATE;
    let m = (TAU * hz(modulator_ratio) * t).sin();
    (TAU * (hz(carrier_ratio) * t + index * m)).sin() * f64::from(velocity)
}

/// Renders `blocks` blocks of modulator above carrier for held notes and returns the carrier's mixed-down output.
fn run(
    keys_modulator: &[u8],
    keys_carrier: &[u8],
    blocks: usize,
    take: Take,
    index: f64,
) -> Vec<f32> {
    let mut modulator = ToyOsc::new(2.0);
    let mut carrier = ToyOsc::new(1.0);
    for &key in keys_modulator {
        modulator.note_on(key, 1.0);
    }
    for &key in keys_carrier {
        carrier.note_on(key, 1.0);
    }
    let (mut above, mut below) = (VoiceBus::new(), VoiceBus::new());
    let mut out = Vec::with_capacity(blocks * BUS_BLOCK);
    for _ in 0..blocks {
        modulator.render(None, &mut above, BUS_BLOCK);
        carrier.render(Some((&above, index, take)), &mut below, BUS_BLOCK);
        let mut mixed = [0.0_f32; BUS_BLOCK];
        below.mix_down(&mut mixed);
        out.extend_from_slice(&mixed);
    }
    out
}

#[test]
fn fm_modulates_each_carrier_voice_with_its_own_modulator_voice() {
    // A chord on both oscillators: voice i of the carrier hears voice i of the modulator, so each note keeps its own
    // ratio (the modulator runs at twice each note's pitch).
    let keys = [60, 64, 67];
    let out = run(&keys, &keys, 40, Take::PerVoice, 0.7);
    let worst = (0..out.len())
        .map(|n| {
            let want: f64 = keys
                .iter()
                .map(|&key| expected_fm(key, 1.0, 1.0, 2.0, 0.7, n))
                .sum();
            (f64::from(out[n]) - want).abs()
        })
        .fold(0.0, f64::max);
    assert!(
        worst < 2e-3,
        "the chord differs from plain f64 FM by {worst}"
    );
}

#[test]
fn pairing_voice_by_voice_differs_from_one_summed_modulator() {
    // The same chord, but with the modulator's voices added into one signal for all carrier voices: another sound.
    // This is what the pairing buys, and why the modulator must not be a mono sum when the notes are the same.
    let keys = [60, 64, 67];
    let paired = run(&keys, &keys, 40, Take::PerVoice, 0.7);
    let summed = run(&keys, &keys, 40, Take::Free, 0.7);
    let gap = paired
        .iter()
        .zip(&summed)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0, f32::max);
    assert!(gap > 0.2, "paired and summed FM should differ, gap {gap}");
}

#[test]
fn a_free_modulator_gives_every_carrier_voice_the_same_signal() {
    // One held modulator note (an arpeggio's single step) against a carrier chord: each carrier voice is modulated by
    // that one signal, so the output is the carrier voices with the same modulator phase.
    let carrier_keys = [60, 64];
    let out = run(&[48], &carrier_keys, 40, Take::Free, 0.5);
    let worst = (0..out.len())
        .map(|n| {
            let t = n as f64 / RATE;
            let hz = |key: u8, ratio: f64| 440.0 * ((f64::from(key) - 69.0) / 12.0).exp2() * ratio;
            let m = (TAU * hz(48, 2.0) * t).sin();
            let want: f64 = carrier_keys
                .iter()
                .map(|&key| (TAU * (hz(key, 1.0) * t + 0.5 * m)).sin())
                .sum();
            (f64::from(out[n]) - want).abs()
        })
        .fold(0.0, f64::max);
    assert!(
        worst < 2e-3,
        "the free modulator differs from plain f64 FM by {worst}"
    );
}

#[test]
fn both_oscillators_put_the_same_notes_in_the_same_slots() {
    // Voice stealing and releases included: five notes on four voices, a release, a new note. The two allocators run
    // the same code on the same events, so a carrier slot always meets the modulator's slot of the same note.
    let mut modulator = ToyOsc::new(2.0);
    let mut carrier = ToyOsc::new(1.0);
    let (mut above, mut below) = (VoiceBus::new(), VoiceBus::new());
    let events: [(bool, u8); 9] = [
        (true, 60),
        (true, 64),
        (true, 67),
        (true, 71),
        (true, 74),
        (false, 64),
        (true, 55),
        (false, 60),
        (true, 50),
    ];
    for (on, key) in events {
        for osc in [&mut modulator, &mut carrier] {
            if on {
                osc.note_on(key, 1.0);
            } else {
                osc.note_off(key);
            }
        }
        modulator.render(None, &mut above, BUS_BLOCK);
        carrier.render(Some((&above, 0.5, Take::PerVoice)), &mut below, BUS_BLOCK);
        assert_eq!(
            modulator.slots(),
            carrier.slots(),
            "after key {key} on={on}"
        );
    }
}

#[test]
fn the_bus_and_both_oscillators_never_allocate() {
    let mut modulator = ToyOsc::new(2.0);
    let mut carrier = ToyOsc::new(1.0);
    let (mut above, mut below) = (VoiceBus::new(), VoiceBus::new());
    let calls = allocator_calls(|| {
        for step in 0..4000_u32 {
            if step % 50 == 0 {
                let key = 48 + (step / 50 % 24) as u8;
                for osc in [&mut modulator, &mut carrier] {
                    osc.note_on(key, 0.8);
                }
            }
            if step % 70 == 35 {
                let key = 48 + (step / 70 % 24) as u8;
                for osc in [&mut modulator, &mut carrier] {
                    osc.note_off(key);
                }
            }
            let take = if step % 2 == 0 {
                Take::PerVoice
            } else {
                Take::Free
            };
            let frames = 1 + (step as usize % BUS_BLOCK);
            modulator.render(None, &mut above, frames);
            carrier.render(Some((&above, 0.6, take)), &mut below, frames);
            let mut mixed = [0.0_f32; BUS_BLOCK];
            below.mix_down(&mut mixed);
        }
    });
    assert_eq!(calls, 0, "the render path allocated {calls} times");
}

/// What the bus costs against a GM Synth at its heaviest (4 notes, 4 unison copies): run with
/// `cargo test --release -p honeydew-audio --test voice_bus -- --ignored --nocapture`. The cloud machine is not a
/// phone, so read the ratios, not the nanoseconds.
#[test]
#[ignore = "a benchmark: run it in release mode and read the output"]
fn bench_the_bus_against_the_gm_synth() {
    use std::time::Instant;
    const FRAMES: usize = 256;
    const BLOCKS: usize = 4000;

    let mut synth = GmSynth::new(RATE as f32);
    synth.set_parameter(42, 1.0);
    for key in [48, 55, 60, 64] {
        synth.note_on(key, 1.0, 0.5);
    }
    let context = ProcessContext {
        sample_rate: RATE as f32,
        tempo_bpm: 120.0,
        start_beat: 0.0,
        playing: false,
    };
    let (mut left, mut right) = (vec![0.0_f32; FRAMES], vec![0.0_f32; FRAMES]);
    for _ in 0..200 {
        synth.process(&mut left, &mut right, context);
    }
    let start = Instant::now();
    for _ in 0..BLOCKS {
        left.fill(0.0);
        right.fill(0.0);
        synth.process(&mut left, &mut right, context);
    }
    let gm = start.elapsed().as_secs_f64() * 1e9 / (BLOCKS * FRAMES) as f64;

    let mut modulator = ToyOsc::new(2.0);
    let mut carrier = ToyOsc::new(1.0);
    for key in [48, 55, 60, 64] {
        modulator.note_on(key, 1.0);
        carrier.note_on(key, 1.0);
    }
    let (mut above, mut below) = (VoiceBus::new(), VoiceBus::new());
    let blocks = BLOCKS * FRAMES / BUS_BLOCK;
    let start = Instant::now();
    let mut sink = 0.0_f32;
    for _ in 0..blocks {
        modulator.render(None, &mut above, BUS_BLOCK);
        carrier.render(Some((&above, 0.5, Take::PerVoice)), &mut below, BUS_BLOCK);
        let mut mixed = [0.0_f32; BUS_BLOCK];
        below.mix_down(&mut mixed);
        sink += mixed[0];
    }
    let toys = start.elapsed().as_secs_f64() * 1e9 / (blocks * BUS_BLOCK) as f64;

    // The bus alone: clearing two buses and mixing one down, with the oscillators out of the way.
    let start = Instant::now();
    for _ in 0..blocks {
        above.begin(BUS_BLOCK);
        below.begin(BUS_BLOCK);
        for lane in &mut below.lanes {
            lane.active = true;
        }
        let mut mixed = [0.0_f32; BUS_BLOCK];
        below.mix_down(&mut mixed);
        sink += mixed[0];
    }
    let bus = start.elapsed().as_secs_f64() * 1e9 / (blocks * BUS_BLOCK) as f64;

    println!("GM Synth, 4 notes, 4 unison copies: {gm:7.1} ns per frame");
    println!("2 toy oscillators with FM via bus : {toys:7.1} ns per frame");
    println!(
        "the bus alone (2 clears, 1 mix)   : {bus:7.1} ns per frame = {:.1} % of the GM Synth ({sink})",
        100.0 * bus / gm
    );
}
