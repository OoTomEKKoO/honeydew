//! The Wavetable Osc: pitch, the phase rules (Rand 0 = always the same phase), unison, warp, release, and that the
//! audio thread allocates nothing.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use honeydew_audio::ProcessContext;
use honeydew_audio::instrument::Instrument;
use honeydew_audio::wavetable_osc::*;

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

const SR: f32 = 48_000.0;
const CONTEXT: ProcessContext = ProcessContext {
    sample_rate: SR,
    tempo_bpm: 120.0,
    start_beat: 0.0,
    playing: false,
};

fn render(osc: &mut WavetableOsc, frames: usize) -> (Vec<f32>, Vec<f32>) {
    let (mut l, mut r) = (vec![0.0; frames], vec![0.0; frames]);
    for (cl, cr) in l.chunks_mut(256).zip(r.chunks_mut(256)) {
        osc.process(cl, cr, CONTEXT);
    }
    (l, r)
}

fn osc(set: &[(usize, f32)]) -> WavetableOsc {
    let mut osc = WavetableOsc::new(SR);
    for &(i, v) in set {
        osc.set_parameter(i, v);
    }
    osc
}

fn rising_crossings(x: &[f32]) -> usize {
    x.windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0).count()
}

#[test]
fn silent_without_notes() {
    let mut o = osc(&[]);
    let (l, r) = render(&mut o, 4800);
    assert!(l.iter().chain(&r).all(|&s| s == 0.0));
}

#[test]
fn a_note_sounds_at_its_pitch() {
    // Table 0 (Sine to Saw) at position 0 is a sine: A4 is 440 rising crossings a second.
    let mut o = osc(&[(UNISON, 0.0), (RAND, 0.0)]);
    o.note_on(69, 1.0, 0.5);
    let (l, _) = render(&mut o, SR as usize);
    let hz = rising_crossings(&l[2000..]) as f32 / ((l.len() - 2000) as f32 / SR);
    assert!((437.0..=443.0).contains(&hz), "{hz} Hz");
}

#[test]
fn the_tuning_params_move_the_pitch() {
    // +1 octave: Oct item 4 of 0..6.
    let mut o = osc(&[(UNISON, 0.0), (RAND, 0.0), (OCT, 5.0 / 8.0)]);
    o.note_on(69, 1.0, 0.5);
    let (l, _) = render(&mut o, SR as usize);
    let hz = rising_crossings(&l[2000..]) as f32 / ((l.len() - 2000) as f32 / SR);
    assert!((874.0..=886.0).contains(&hz), "{hz} Hz");
}

#[test]
fn rand_zero_always_starts_at_the_same_phase() {
    let take = |seed_notes: usize| {
        let mut o = osc(&[(UNISON, 1.0), (RAND, 0.0), (PHASE, 0.25)]);
        for _ in 0..seed_notes {
            o.note_on(60, 0.5, 0.5);
            o.all_notes_off();
            let _ = render(&mut o, 256);
        }
        o.reset();
        o.note_on(64, 1.0, 0.5);
        render(&mut o, 512).0
    };
    assert_eq!(take(0), take(5));
}

#[test]
fn rand_above_zero_changes_the_start() {
    let first = |n: usize| {
        let mut o = osc(&[(UNISON, 0.0), (RAND, 1.0)]);
        for _ in 0..n {
            o.note_on(60, 1.0, 0.5);
        }
        o.reset();
        o.note_on(64, 1.0, 0.5);
        render(&mut o, 64).0
    };
    assert_ne!(first(0), first(3));
}

#[test]
fn unison_with_detune_makes_a_different_wider_sound() {
    let mut one = osc(&[(UNISON, 0.0), (RAND, 0.0)]);
    let mut many = osc(&[(UNISON, 1.0), (RAND, 0.0), (DETUNE, 0.5), (SPREAD, 1.0)]);
    one.note_on(60, 1.0, 0.5);
    many.note_on(60, 1.0, 0.5);
    let (l1, r1) = render(&mut one, 9600);
    let (l2, r2) = render(&mut many, 9600);
    assert_eq!(l1, r1, "one voice in the centre is mono");
    assert_ne!(l2, r2, "spread unison is stereo");
    assert_ne!(l1, l2);
}

#[test]
fn warp_changes_the_wave_and_off_does_not() {
    let plain = |mode: f32, amount: f32| {
        let mut o = osc(&[
            (UNISON, 0.0),
            (RAND, 0.0),
            (TABLE, 1.0 / 12.0),
            (WARP1_MODE, mode),
            (WARP1_AMOUNT, amount),
        ]);
        o.note_on(48, 1.0, 0.5);
        render(&mut o, 2048).0
    };
    let off = plain(0.0, 0.0);
    assert_eq!(off, plain(0.0, 1.0), "Off ignores its amount");
    let all: Vec<_> = (honeydew_audio::wavetable_osc::WARPS_OFFERED[1..].iter())
        .map(|&mode| plain(mode as f32 / (WARP_MODES.len() - 1) as f32, 0.8))
        .collect();
    for (k, a) in all.iter().enumerate() {
        assert_ne!(&off, a, "{k}");
        // Each is a sound of its own.
        assert!(all[..k].iter().all(|b| a != b), "{k}");
    }
}

#[test]
fn a_released_note_dies_out() {
    let mut o = osc(&[(UNISON, 0.0)]);
    o.note_on(60, 1.0, 0.5);
    let _ = render(&mut o, 2048);
    o.note_off(60);
    let _ = render(&mut o, 9600);
    let (l, r) = render(&mut o, 512);
    assert!(l.iter().chain(&r).all(|&s| s == 0.0));
}

#[test]
fn the_audio_thread_allocates_nothing() {
    let mut o = osc(&[(UNISON, 1.0), (WARP1_MODE, 0.5), (WARP1_AMOUNT, 0.5)]);
    let mut l = vec![0.0; 256];
    let mut r = vec![0.0; 256];
    let before = CALLS.with(Cell::get);
    for key in 40..60 {
        o.note_on(key, 0.8, 0.5);
        o.set_parameter(POSITION, key as f32 / 100.0);
        o.set_parameter(TABLE, 0.5);
        o.process(&mut l, &mut r, CONTEXT);
    }
    o.all_notes_off();
    o.process(&mut l, &mut r, CONTEXT);
    assert_eq!(CALLS.with(Cell::get) - before, 0);
}

/// The largest step between neighbouring samples.
fn max_step(x: &[f32]) -> f32 {
    x.windows(2)
        .map(|w| (w[1] - w[0]).abs())
        .fold(0.0, f32::max)
}

#[test]
fn a_position_jump_glides_instead_of_clicking() {
    // FM Sweep changes a lot from frame to frame, so a hard switch of the position would be a step as big as the
    // difference of the two waves. The reference is an osc that stood on the end position from the start: its own
    // steps are what the wave there needs, and the jump must not make a bigger one.
    let set = |position: f32| {
        let mut o = osc(&[
            (UNISON, 0.0),
            (RAND, 0.0),
            (TABLE, 5.0 / 12.0),
            (POSITION, position),
        ]);
        o.note_on(36, 1.0, 0.5);
        let _ = render(&mut o, 4800);
        o
    };
    let (reference, _) = render(&mut set(1.0), 4800);
    let mut o = set(0.0);
    o.set_parameter(POSITION, 1.0);
    let (after, _) = render(&mut o, 4800);
    let (settled, jump) = (max_step(&reference), max_step(&after));
    assert!(
        jump < settled * 1.5,
        "step {jump} after the jump, {settled} on the end position"
    );
}

#[test]
fn turning_level_or_warp_during_a_note_never_steps() {
    let mut o = osc(&[(UNISON, 0.0), (RAND, 0.0), (WARP1_MODE, 0.5)]);
    o.note_on(36, 1.0, 0.5);
    let _ = render(&mut o, 4800);
    let (before, _) = render(&mut o, 256);
    o.set_parameter(LEVEL, 0.1);
    o.set_parameter(WARP1_AMOUNT, 0.9);
    let (after, _) = render(&mut o, 256);
    assert!(max_step(&after) < max_step(&before) * 4.0 + 0.02);
}

#[test]
fn the_custom_item_is_silent_without_a_file_and_plays_the_files_table() {
    use honeydew_audio::wavetable::FrameTable;
    use std::sync::Arc;
    // The last item of the Table menu is Custom.
    let mut o = osc(&[(TABLE, 1.0), (UNISON, 0.0), (RAND, 0.0)]);
    o.note_on(69, 1.0, 0.5);
    let (silent, _) = render(&mut o, 2048);
    assert!(silent.iter().all(|&s| s == 0.0), "no file: silent");
    // A table of two sine frames: A4 again, 440 rising crossings a second.
    let cycle: Vec<f32> = (0..256)
        .map(|i| (std::f32::consts::TAU * i as f32 / 256.0).sin())
        .collect();
    let table = FrameTable::from_cycles(&[cycle.clone(), cycle]).unwrap();
    o.set_custom_table(Some(Arc::new(table)));
    let (l, _) = render(&mut o, SR as usize);
    let hz = rising_crossings(&l[2000..]) as f32 / ((l.len() - 2000) as f32 / SR);
    assert!((437.0..=443.0).contains(&hz), "{hz} Hz");
    // Choosing a built-in table again leaves the custom one unused.
    o.set_parameter(TABLE, 0.0);
    let (l, _) = render(&mut o, 4800);
    assert!(l.iter().any(|&s| s != 0.0));
}

/// The peak of `x` over `[from, to)` frames.
fn peak(x: &[f32], from: usize, to: usize) -> f32 {
    x[from..to].iter().fold(0.0_f32, |m, v| m.max(v.abs()))
}

#[test]
fn a_slow_attack_swells_and_the_default_is_as_quick_as_before() {
    // 0.8 on the knob is about 0.9 s.
    let mut slow = osc(&[(ATTACK, 0.8)]);
    slow.note_on(60, 1.0, 0.5);
    let (l, _) = render(&mut slow, SR as usize);
    assert!(
        peak(&l, 0, 2400) < 0.1 * peak(&l, 40_000, 48_000),
        "a slow swell"
    );
    let mut quick = osc(&[]);
    quick.note_on(60, 1.0, 0.5);
    let (l, _) = render(&mut quick, 9600);
    assert!(
        peak(&l, 2400, 4800) > 0.8 * peak(&l, 4800, 9600),
        "the default attack is quick"
    );
}

#[test]
fn the_decay_glides_to_the_sustain_level_and_stays() {
    // Quick attack, decay about 70 ms, sustain half.
    let mut o = osc(&[(ATTACK, 0.0), (DECAY, 0.5), (SUSTAIN, 0.5)]);
    o.note_on(60, 1.0, 0.5);
    let (l, _) = render(&mut o, SR as usize);
    let (early, late, end) = (
        peak(&l, 100, 1500),
        peak(&l, 30_000, 36_000),
        peak(&l, 42_000, 48_000),
    );
    assert!(late < 0.7 * early, "it decays: {early} then {late}");
    assert!(
        (end / late - 1.0).abs() < 0.1,
        "and stays: {late} then {end}"
    );
}

#[test]
fn the_release_time_sets_how_long_a_released_note_rings() {
    let tail = |release: f32| {
        let mut o = osc(&[(RELEASE, release)]);
        o.note_on(60, 1.0, 0.5);
        render(&mut o, 4800);
        o.note_off(60);
        let (l, _) = render(&mut o, 24_000);
        peak(&l, 12_000, 24_000)
    };
    assert!(
        tail(0.0) < 1e-4,
        "a 1 ms release is silent half a second later"
    );
    assert!(tail(0.8) > 0.1, "a 0.9 s release still rings");
}

/// Two unison voices sound at Blend 0 (both stand off the middle), and with an even count the two nearest the middle
/// are the full ones, so that four voices are as loud as three.
#[test]
fn unison_two_sounds_and_even_counts_have_no_silent_middle() {
    for unison in 1..=8 {
        let weights: Vec<f32> = (0..unison).map(|u| unison_weight(unison, u, 0.0)).collect();
        assert!(weights.contains(&1.0), "unison {unison}: {weights:?}");
        assert!(weights.iter().all(|w| (0.0..=1.0).contains(w)));
    }
    assert_eq!(unison_weight(2, 0, 0.0), 1.0);
    assert_eq!(unison_weight(4, 3, 1.0), 1.0);
    assert!(unison_weight(4, 3, 0.0) < 1e-6);
}

/// Every warp mode but Sync (a hard one) that starts at 0 ends at a whole number: the wave stays closed, no click at the turn of the cycle.
#[test]
fn the_new_warp_modes_keep_the_wave_closed() {
    for mode in (0..WARP_MODES.len()).filter(|&m| !["Sync", "Stutter"].contains(&WARP_MODES[m])) {
        for amount in [0.0, 0.3, 1.0] {
            let start = warp(mode, 0.0, amount);
            // Exactly the end of the cycle: it must wrap to the start (0), not land on another point of the table.
            let end = warp(mode, 1.0, amount);
            assert!(start.abs() < 1e-4, "mode {mode}: start {start}");
            assert!(
                !(1e-2..=0.99).contains(&end),
                "mode {mode} amount {amount}: end {end}"
            );
        }
    }
}

// ---- The FM Mod: the osc below it is the carrier, the osc above it the modulator.

use honeydew_audio::fm_mod::{self, FmLink, FmMod, SharedOsc};

/// A chain: a modulator osc, an FM Mod with `mod_set`, a carrier osc. Returns the three modules as the rack has them.
fn chain(
    mod_set: &[(usize, f32)],
    modulator_set: &[(usize, f32)],
) -> (SharedOsc, FmMod, WavetableOsc) {
    let mut modulator = osc(modulator_set);
    modulator.set_tempo_bpm(120.0);
    let link = FmLink::new(fm_mod::Modulator::Wave(Box::new(modulator)), 256);
    let mut fm = FmMod::new(Some(link.clone()));
    for &(i, v) in mod_set {
        fm.set_parameter(i, v);
    }
    (SharedOsc(link.clone()), fm, osc(&[]).with_fm(link))
}

fn play_chain(c: &mut (SharedOsc, FmMod, WavetableOsc), key: u8, frames: usize) -> Vec<f32> {
    c.0.note_on(key, 1.0, 0.5);
    c.2.note_on(key, 1.0, 0.5);
    let (l, _) = render(&mut c.2, frames);
    l
}

#[test]
fn without_amount_and_mod_level_the_carrier_is_the_plain_osc() {
    let mut plain = osc(&[]);
    plain.note_on(60, 1.0, 0.5);
    let (reference, _) = render(&mut plain, 4800);
    let mut c = chain(&[(fm_mod::AMOUNT, 0.0), (fm_mod::MOD_LEVEL, 0.0)], &[]);
    let with_mod = play_chain(&mut c, 60, 4800);
    assert!(
        reference
            .iter()
            .zip(&with_mod)
            .all(|(a, b)| (a - b).abs() < 1e-6),
        "a Mod at zero changes the carrier"
    );
}

#[test]
fn amount_bends_the_carrier_and_stays_finite() {
    let mut plain = osc(&[]);
    plain.note_on(60, 1.0, 0.5);
    let (reference, _) = render(&mut plain, 4800);
    // The modulator an octave up (OCT +1 is item 5 of 9).
    let mut c = chain(&[(fm_mod::AMOUNT, 0.6)], &[(OCT, 5.0 / 8.0)]);
    let bent = play_chain(&mut c, 60, 4800);
    let diff: f32 = reference
        .iter()
        .zip(&bent)
        .map(|(a, b)| (a - b).abs())
        .sum();
    assert!(diff > 10.0, "amount changed nothing: {diff}");
    assert!(bent.iter().all(|s| s.is_finite() && s.abs() < 4.0));
}

#[test]
fn mod_level_makes_the_modulator_audible() {
    let mut quiet = chain(
        &[(fm_mod::AMOUNT, 0.0), (fm_mod::MOD_LEVEL, 0.0)],
        &[(OCT, 5.0 / 8.0)],
    );
    let mut loud = chain(
        &[(fm_mod::AMOUNT, 0.0), (fm_mod::MOD_LEVEL, 1.0)],
        &[(OCT, 5.0 / 8.0)],
    );
    let a = play_chain(&mut quiet, 60, 4800);
    let b = play_chain(&mut loud, 60, 4800);
    let energy = |x: &[f32]| x.iter().map(|s| s * s).sum::<f32>();
    assert!(
        energy(&b) > energy(&a) * 1.3,
        "{} vs {}",
        energy(&b),
        energy(&a)
    );
}

#[test]
fn a_disabled_mod_or_modulator_bends_nothing() {
    let mut plain = osc(&[]);
    plain.note_on(60, 1.0, 0.5);
    let (reference, _) = render(&mut plain, 4800);
    let mut off = chain(&[(fm_mod::AMOUNT, 1.0), (ENABLE, 0.0)], &[]);
    let a = play_chain(&mut off, 60, 4800);
    assert!(reference.iter().zip(&a).all(|(r, b)| (r - b).abs() < 1e-6));
    let mut silent = chain(&[(fm_mod::AMOUNT, 1.0)], &[(ENABLE, 0.0)]);
    let b = play_chain(&mut silent, 60, 4800);
    assert!(reference.iter().zip(&b).all(|(r, b)| (r - b).abs() < 1e-6));
}

#[test]
fn the_key_track_takes_the_fm_out_of_high_notes() {
    let bend = |track: f32| {
        let mut plain = osc(&[]);
        plain.note_on(100, 1.0, 0.5);
        let (reference, _) = render(&mut plain, 4800);
        let mut c = chain(
            // Anti-alias off: the filters' delay would otherwise differ from the plain reference by itself.
            &[
                (fm_mod::AMOUNT, 0.12),
                (fm_mod::KEY_TRACK, track),
                (fm_mod::ALIAS, 0.0),
            ],
            &[(OCT, 5.0 / 8.0)],
        );
        let out = play_chain(&mut c, 100, 4800);
        reference
            .iter()
            .zip(&out)
            .map(|(a, b)| (a - b).abs())
            .sum::<f32>()
    };
    assert!(
        bend(1.0) < bend(0.0) * 0.5,
        "{} vs {}",
        bend(1.0),
        bend(0.0)
    );
}

#[test]
fn every_anti_alias_step_runs_and_the_chain_allocates_nothing() {
    for step in [0.0, 0.5, 1.0] {
        let mut c = chain(
            &[
                (fm_mod::AMOUNT, 0.9),
                (fm_mod::ALIAS, step),
                (fm_mod::MOD_LEVEL, 0.5),
            ],
            &[(UNISON, 1.0), (OCT, 5.0 / 8.0)],
        );
        c.2.set_parameter(UNISON, 1.0);
        let mut l = vec![0.0; 1024];
        let mut r = vec![0.0; 1024];
        let before = CALLS.with(Cell::get);
        for key in 40..56 {
            c.0.note_on(key, 0.8, 0.5);
            c.2.note_on(key, 0.8, 0.5);
            c.2.process(&mut l, &mut r, CONTEXT);
        }
        c.0.all_notes_off();
        c.2.all_notes_off();
        c.2.process(&mut l, &mut r, CONTEXT);
        assert_eq!(CALLS.with(Cell::get) - before, 0, "step {step}");
        assert!(l.iter().chain(&r).all(|s| s.is_finite()));
    }
}

/// The summed difference from a plain osc of `frames` frames of the chain from frame `from` on.
fn bend_from(fm: &[(usize, f32)], from: usize, frames: usize) -> f32 {
    let mut plain = osc(&[]);
    plain.note_on(60, 1.0, 0.5);
    let (reference, _) = render(&mut plain, frames);
    let mut c = chain(fm, &[(OCT, 5.0 / 8.0)]);
    let out = play_chain(&mut c, 60, frames);
    reference[from..]
        .iter()
        .zip(&out[from..])
        .map(|(a, b)| (a - b).abs())
        .sum()
}

#[test]
fn the_amount_multiplier_scales_the_fm() {
    let at = |m: f32| {
        bend_from(
            &[
                (fm_mod::AMOUNT, 0.05),
                (fm_mod::MULTIPLIER, m),
                (fm_mod::ALIAS, 0.0),
            ],
            0,
            4800,
        )
    };
    assert!(at(1.0) > at(0.0) * 3.0, "{} vs {}", at(1.0), at(0.0));
}

#[test]
fn a_decay_below_full_fades_the_fm_out_and_full_holds_it() {
    let late = |decay: f32| {
        bend_from(
            &[
                (fm_mod::AMOUNT, 0.15),
                (fm_mod::DECAY, decay),
                (fm_mod::ALIAS, 0.0),
            ],
            24_000,
            48_000,
        )
    };
    let (held, faded) = (late(1.0), late(0.3));
    assert!(faded < held * 0.2, "{faded} vs {held}");
}

// ---- Any instrument can be the modulator above an FM Mod (owner, 12.12.).

use honeydew_audio::minisynth::MiniSynth;
use honeydew_audio::supersaw::SuperSaw;

/// An FM chain whose modulator is `source`, a carrier osc below.
fn other_chain(
    source: Box<dyn honeydew_audio::instrument::Instrument>,
    amount: f32,
) -> (SharedOsc, FmMod, WavetableOsc) {
    let link = FmLink::new(fm_mod::Modulator::other(source), 256);
    let mut fm = FmMod::new(Some(link.clone()));
    fm.set_parameter(fm_mod::AMOUNT, amount);
    fm.set_parameter(fm_mod::MOD_LEVEL, 0.0);
    (SharedOsc(link.clone()), fm, osc(&[]).with_fm(link))
}

#[test]
fn another_instrument_as_modulator_bends_the_carrier_and_stays_finite() {
    let mut plain = osc(&[]);
    plain.note_on(60, 1.0, 0.5);
    let (reference, _) = render(&mut plain, 4800);
    for source in [
        Box::new(MiniSynth::new(SR).unwrap()) as Box<dyn honeydew_audio::instrument::Instrument>,
        Box::new(SuperSaw::new(SR)),
    ] {
        let mut c = other_chain(source, 0.6);
        let bent = play_chain(&mut c, 60, 4800);
        let diff: f32 = reference
            .iter()
            .zip(&bent)
            .map(|(a, b)| (a - b).abs())
            .sum();
        assert!(diff > 10.0, "the modulator changed nothing: {diff}");
        assert!(bent.iter().all(|s| s.is_finite() && s.abs() < 4.0));
    }
}

#[test]
fn a_silent_other_modulator_leaves_the_carrier_plain() {
    let mut plain = osc(&[]);
    plain.note_on(60, 1.0, 0.5);
    let (reference, _) = render(&mut plain, 4800);
    // No note on the modulator: nothing bends.
    let mut c = other_chain(Box::new(MiniSynth::new(SR).unwrap()), 1.0);
    c.2.note_on(60, 1.0, 0.5);
    let (l, _) = render(&mut c.2, 4800);
    assert!(reference.iter().zip(&l).all(|(a, b)| (a - b).abs() < 1e-6));
}

// ---- Any instrument as the carrier below an FM Mod: a delay the modulator moves (owner, 13.12.).

use honeydew_audio::fm_carrier::FmCarrier;
use std::sync::Arc;

/// A chain of an octave-up Wavetable modulator and `inner` as the carrier; the Mod set to `amount`, Mod Level 0.
fn carrier_chain(
    inner: Box<dyn Instrument>,
    amount: f32,
    alias: f32,
) -> (SharedOsc, FmMod, FmCarrier, Arc<FmLink>) {
    let mut modulator = osc(&[(OCT, 5.0 / 8.0)]);
    modulator.set_tempo_bpm(120.0);
    let link = FmLink::new(fm_mod::Modulator::Wave(Box::new(modulator)), 256);
    let mut fm = FmMod::new(Some(link.clone()));
    fm.set_parameter(fm_mod::AMOUNT, amount);
    fm.set_parameter(fm_mod::MOD_LEVEL, 0.0);
    fm.set_parameter(fm_mod::ALIAS, alias);
    let carrier = FmCarrier::new(inner, link.clone(), SR, 256);
    (SharedOsc(link.clone()), fm, carrier, link)
}

fn play_carrier(
    c: &mut (SharedOsc, FmMod, FmCarrier, Arc<FmLink>),
    key: u8,
    frames: usize,
) -> Vec<f32> {
    c.0.note_on(key, 1.0, 0.5);
    c.2.note_on(key, 1.0, 0.5);
    let (mut l, mut r) = (vec![0.0; frames], vec![0.0; frames]);
    for (cl, cr) in l.chunks_mut(256).zip(r.chunks_mut(256)) {
        c.2.process(cl, cr, CONTEXT);
    }
    l
}

#[test]
fn a_carrier_without_amount_passes_the_instrument_on_with_a_short_delay() {
    let mut plain = osc(&[]);
    plain.note_on(60, 1.0, 0.5);
    let (reference, _) = render(&mut plain, 9600);
    let mut c = carrier_chain(Box::new(osc(&[])), 0.0, 0.0);
    let out = play_carrier(&mut c, 60, 9600);
    let energy = |x: &[f32]| x[2000..].iter().map(|s| s * s).sum::<f32>();
    let ratio = energy(&out) / energy(&reference);
    assert!((0.9..1.1).contains(&ratio), "energy {ratio}");
    assert_eq!(
        rising_crossings(&out[2000..]),
        rising_crossings(&reference[2000..])
    );
}

#[test]
fn another_instrument_as_carrier_is_bent() {
    let mut plain = osc(&[]);
    plain.note_on(60, 1.0, 0.5);
    let (reference, _) = render(&mut plain, 48_000);
    for alias in [0.0, 0.5, 1.0] {
        let mut c = carrier_chain(Box::new(osc(&[])), 0.5, alias);
        let bent = play_carrier(&mut c, 60, 48_000);
        let diff: f32 = reference
            .iter()
            .zip(&bent)
            .map(|(a, b)| (a - b).abs())
            .sum();
        assert!(diff > 100.0, "alias {alias}: no bend ({diff})");
        assert!(
            bent.iter().all(|s| s.is_finite() && s.abs() < 4.0),
            "alias {alias}"
        );
    }
}

/// A phase modulation moves the phase, not the average frequency: with a light index the carrier keeps its cycles.
#[test]
fn a_light_modulation_keeps_the_carriers_pitch() {
    let mut plain = osc(&[]);
    plain.note_on(60, 1.0, 0.5);
    let (reference, _) = render(&mut plain, 48_000);
    for alias in [0.0, 1.0] {
        let mut c = carrier_chain(Box::new(osc(&[])), 0.05, alias);
        let bent = play_carrier(&mut c, 60, 48_000);
        let (a, b) = (rising_crossings(&reference), rising_crossings(&bent));
        assert!(
            (a as f32 - b as f32).abs() <= a as f32 * 0.02,
            "alias {alias}: {a} cycles vs {b}"
        );
    }
}

#[test]
fn a_block_rendered_ahead_replaces_the_modulator_and_is_heard_once() {
    let frames = 256;
    let mut c = carrier_chain(Box::new(osc(&[])), 0.6, 0.0);
    c.0.note_on(60, 1.0, 0.5);
    c.2.note_on(60, 1.0, 0.5);
    let run = |c: &mut (SharedOsc, FmMod, FmCarrier, Arc<FmLink>), silence: bool| {
        let (mut l, mut r) = (vec![0.0; frames], vec![0.0; frames]);
        c.3.render_pre(&mut l, &mut r, CONTEXT, |pl, pr| -> Result<(), ()> {
            // An effect between the modulator and the Mod: here one that silences it.
            if silence {
                pl.fill(0.0);
                pr.fill(0.0);
            }
            Ok(())
        })
        .unwrap();
        let (mut out_l, mut out_r) = (vec![0.0; frames], vec![0.0; frames]);
        c.2.process(&mut out_l, &mut out_r, CONTEXT);
        out_l
    };
    // Warm up so that the delay line is full, then compare a silenced modulator with a plain carrier.
    for _ in 0..8 {
        run(&mut c, true);
    }
    let silenced = run(&mut c, true);
    let mut plain = osc(&[]);
    plain.note_on(60, 1.0, 0.5);
    let mut reference = Vec::new();
    for _ in 0..10 {
        reference = render(&mut plain, frames).0;
    }
    let energy = |x: &[f32]| x.iter().map(|s| s * s).sum::<f32>();
    assert!(
        (energy(&silenced) / energy(&reference) - 1.0).abs() < 0.1,
        "a silenced modulator bends nothing"
    );
}

/// The audio thread allocates nothing in the FM carrier either: the delay line, the filters and the buffers are made
/// at construction, with and without a block rendered ahead.
#[test]
fn the_fm_carrier_and_the_block_rendered_ahead_allocate_nothing() {
    let frames = 256;
    let mut c = carrier_chain(Box::new(osc(&[])), 0.5, 1.0);
    c.0.note_on(60, 1.0, 0.5);
    c.2.note_on(60, 1.0, 0.5);
    let (mut l, mut r) = (vec![0.0; frames], vec![0.0; frames]);
    // One warm-up block (first use of the mutexes and thread-locals).
    c.2.process(&mut l, &mut r, CONTEXT);
    CALLS.with(|calls| calls.set(0));
    for round in 0..64 {
        if round % 2 == 0 {
            c.3.render_pre(&mut l, &mut r, CONTEXT, |pl, _| -> Result<(), ()> {
                pl.fill(0.1);
                Ok(())
            })
            .unwrap();
        }
        c.2.process(&mut l, &mut r, CONTEXT);
    }
    let calls = CALLS.with(Cell::get);
    assert_eq!(calls, 0, "{calls} allocator calls on the audio thread");
}

/// Nor in the MOD bar's FM, neither key by key nor in the osc.
#[test]
fn the_tone_that_bends_allocates_nothing() {
    use honeydew_audio::fm_lanes::{FmLanes, LANES};
    use honeydew_audio::fm_tone::{FmToneModule, Toned};
    use honeydew_audio::minisynth::MiniSynth;
    let link = FmToneModule::link(SR, 512, None);
    let lane = |_| Box::new(MiniSynth::new(SR).unwrap()) as Box<dyn Instrument>;
    let lanes = FmLanes::new((0..LANES).map(lane).collect(), link.clone(), SR);
    let mut lanes = Toned::new(Box::new(lanes), link);
    let link = FmToneModule::link(SR, 512, None);
    let mut wave = Toned::new(Box::new(osc(&[]).with_fm(link.clone())), link);
    let (mut l, mut r) = (vec![0.0; 256], vec![0.0; 256]);
    for all in [&mut lanes, &mut wave] {
        all.note_on(60, 1.0, 0.5);
        all.process(&mut l, &mut r, CONTEXT);
        CALLS.with(|calls| calls.set(0));
        for round in 0..64 {
            let key = 48 + round % 12;
            all.note_on(key, 1.0, 0.5);
            all.process(&mut l, &mut r, CONTEXT);
            all.note_off(key);
        }
        let calls = CALLS.with(Cell::get);
        assert_eq!(calls, 0, "{calls} allocator calls on the audio thread");
    }
}
