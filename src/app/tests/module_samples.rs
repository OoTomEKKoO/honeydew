//! A module's sample picker in the app: `Custom` in a 3x Osc Shape menu opens it, its pick sets the
//! module's `CSTM` `PATH` with no undo step (the rack is not covered by undo), the OSC tab names the file, and the
//! rebuilt engine plays the shape.

use std::f64::consts::TAU;
use std::path::Path;

use eframe::egui::Id;

use super::*;
use crate::audio_engine::SongAudioEngine;
use crate::audio_engine::samples::shape_path;
use crate::flm::chunk::{ContentPath, ContentRoot};
use crate::sample_cache::SampleKey;
use crate::sample_cache::tests::wav;
use crate::ui::picker_preview::LOADING;
use honeydew_audio::builtin_shapes::VOWEL_A_FORMANTS;
use honeydew_audio::device::AudioRenderer;

/// The 3x Osc's channel (after the rig's MiniSynth), and its instrument's instance id.
const CHANNEL: usize = 2;
const OSC: i32 = 2;
/// Osc 1's Shape spinner (`#2.1` on the OSC tab).
const SHAPE_1: u32 = 12100;

/// [`Rig::with_synth`] with our factory (the rig leaves it out), a 3x Osc channel (2), its rack open, with an empty log.
fn with_three_osc() -> Rig {
    let mut rig = Rig::with_synth();
    rig.app.files.factory = crate::content::factory();
    rig.app
        .add_channel(ChannelKind::Synth(SynthKind::ThreeXOsc), 0);
    rig.open_rack(CHANNEL);
    rig.slide_rack();
    rig.take();
    rig
}

fn control(n: u32) -> Id {
    Id::new(("rack", CHANNEL))
        .with(("module panel", OSC))
        .with(n)
}

/// Waits out the picker's slide-in and clicks its row `i`; a pick decoding on the worker lands before it returns.
fn picker_row(rig: &mut Rig, i: usize) {
    super::rack_wiring::picker_row(rig, i);
}

/// Osc 1's Shape `v` chevron: the next shape down the menu.
fn next_shape(rig: &mut Rig) {
    let r = rig.ctx.read_response(control(SHAPE_1)).unwrap().rect;
    rig.click(pos2(r.center().x, r.center().y + 1.6 * U));
}

fn osc(rig: &Rig) -> &crate::song::ModuleInstance {
    rig.app.song.find_module(CHANNEL, OSC).unwrap()
}

fn picker() -> Overlay {
    picker_on(CHANNEL)
}

fn picker_on(channel: usize) -> Overlay {
    Overlay::ModuleSamplePicker {
        channel,
        module: OSC,
    }
}

fn user_path(relative: &str) -> ContentPath {
    ContentPath::Shorthand {
        root: ContentRoot::User,
        relative: relative.into(),
    }
}

/// The message overlay's lines, if one shows.
fn message(rig: &Rig) -> Option<Vec<String>> {
    rig.overlays().into_iter().find_map(|o| match o {
        Overlay::Message { lines, .. } => Some(lines),
        _ => None,
    })
}

fn app_path(relative: &str) -> ContentPath {
    ContentPath::Shorthand {
        root: ContentRoot::App,
        relative: relative.into(),
    }
}

/// Where the last frame drew `text`.
fn place_of(rig: &Rig, text: &str) -> egui::Pos2 {
    let mut found = rig.out.shapes.iter().filter_map(|s| match &s.shape {
        egui::Shape::Text(t) if t.galley.text() == text => {
            Some(t.galley.rect.translate(t.pos.to_vec2()).center())
        }
        _ => None,
    });
    found.next().expect("drawn")
}

/// The texts the last frame drew.
fn texts(rig: &Rig) -> Vec<String> {
    let texts = rig.out.shapes.iter().filter_map(|s| match &s.shape {
        egui::Shape::Text(t) => Some(t.galley.text().to_owned()),
        _ => None,
    });
    texts.collect()
}

/// Steps osc 1's Shape from Sine to `Custom`, the last item: only that step opens the picker.
fn pick_custom(rig: &mut Rig) {
    for _ in 0..5 {
        next_shape(rig);
        assert_eq!(rig.overlays(), [Overlay::Rack(CHANNEL)]);
    }
    next_shape(rig);
    assert_eq!(osc(rig).params[1], 1.0, "Custom");
    assert_eq!(rig.overlays(), [Overlay::Rack(CHANNEL), picker()]);
}

#[test]
fn custom_opens_the_picker_whose_pick_sets_the_path_with_no_undo_step() {
    let mut rig = with_three_osc();
    // High enough for all its rows.
    rig.screen = vec2(1170.0, 1000.0);
    for _ in 0..12 {
        rig.frame(vec![]);
    }
    let steps = rig.app.history.steps();
    pick_custom(&mut rig);
    rig.take();
    // My Files, then our six shapes in index order (`builtin_shapes::SHAPES` is definition order).
    for _ in 0..3 {
        rig.frame(vec![]);
    }
    let shown = texts(&rig);
    let rows = [
        "My Files",
        "Glass",
        "Grit",
        "Reed",
        "Thin Pulse",
        "Vowel A",
        "Vowel O",
    ];
    let at = |name: &str| shown.iter().position(|t| t.eq_ignore_ascii_case(name));
    let order: Vec<_> = rows
        .iter()
        .map(|r| at(r).unwrap_or_else(|| panic!("{r}")))
        .collect();
    assert!(order.is_sorted(), "{shown:?}");
    picker_row(&mut rig, 5);
    assert_eq!(rig.overlays(), [Overlay::Rack(CHANNEL)]);
    let vowel = app_path("Built-in/Shapes/Vowel A.wav");
    assert_eq!(shape_path(osc(&rig)), Some(vowel.clone()));
    assert_eq!(rig.take(), ["ReplaceSong adopting no-resync"]);
    // The OSC tab names it.
    rig.frame(vec![]);
    assert!(texts(&rig).iter().any(|t| t == "Vowel A"));
    // The `PATH` saves and loads.
    let read = crate::flm::read(&crate::flm::write(&rig.app.song).unwrap()).unwrap();
    assert_eq!(
        shape_path(read.find_module(CHANNEL, OSC).unwrap()),
        Some(vowel)
    );
    // No undo step, for the pick or for Custom.
    assert_eq!(rig.app.history.steps(), steps);
}

#[test]
fn a_cancel_changes_nothing_and_a_user_file_takes_its_user_path() {
    let mut rig = with_three_osc();
    let name = "A custom waveform with a long file name";
    let file = format!("My Samples/{name}.wav");
    rig.app
        .files
        .keep_user_file(Path::new(&file), wav(&[0, 9000, 0, -9000]));
    pick_custom(&mut rig);
    rig.frame(vec![]);
    let song = rig.app.song.clone();
    rig.take();
    rig.frame(escape());
    assert_eq!(rig.overlays(), [Overlay::Rack(CHANNEL)]);
    assert_eq!((rig.app.song == song, rig.take()), (true, vec![]));
    // Custom again (away and back) opens it again: My Files, My Samples, the file.
    rig.app.song.channels[CHANNEL]
        .rack
        .get_mut(OSC)
        .unwrap()
        .params[1] = 5.0 / 6.0;
    next_shape(&mut rig);
    assert_eq!(rig.overlays(), [Overlay::Rack(CHANNEL), picker()]);
    for row in [0, 1, 0] {
        picker_row(&mut rig, row);
    }
    assert_eq!(shape_path(osc(&rig)), Some(user_path(&file)));
    // Truncated, keeping 5 tail characters.
    rig.frame(vec![]);
    let shown = texts(&rig);
    let label = shown
        .iter()
        .find(|t| t.ends_with(" name") && t.contains("..."));
    let (head, _) = label
        .unwrap_or_else(|| panic!("{shown:?}"))
        .split_once("...")
        .unwrap();
    assert!(name.starts_with(head) && head.len() > 5, "{head}");
}

#[test]
fn the_picker_closes_when_its_module_goes_or_becomes_another_type() {
    let mut rig = with_three_osc();
    pick_custom(&mut rig);
    rig.app.song.channels[CHANNEL].rack.modules.clear();
    rig.frame(vec![]);
    assert!(!rig.overlays().contains(&picker()));
    // Another type under the same instance id (an undo under the picker): its pick would be no 3x Osc's.
    let mut rig = with_three_osc();
    pick_custom(&mut rig);
    rig.frame(vec![]);
    let module = rig.app.song.channels[CHANNEL].rack.get_mut(OSC).unwrap();
    *module = crate::song::ModuleInstance::new(0, OSC);
    rig.frame(vec![]);
    assert!(!rig.overlays().contains(&picker()));
}

#[test]
fn the_picker_follows_its_channel_when_an_earlier_one_comes_back() {
    // As the SoundFont picker's: 3x Osc A (2) and B (3). A goes, the picker opens on B at 2, and Ctrl+Z brings A back
    // there: the picker moves with B to 3, and its pick is B's.
    let mut rig = with_three_osc();
    rig.app
        .add_channel(ChannelKind::Synth(SynthKind::ThreeXOsc), 0);
    rig.app.song.delete_channel(CHANNEL);
    rig.app.song_edited(SongEdit::Final, 0);
    rig.open_rack(CHANNEL);
    rig.app.navigate(Nav::Open(picker()));
    rig.frame(vec![]);
    // Ctrl+Z waits under the modal picker, so the undo comes from the app, as a MIDI controller's would.
    let ctx = rig.ctx.clone();
    rig.app.step(&ctx, crate::history::Step::Undo, 0);
    rig.frame(vec![]);
    assert_eq!(rig.overlays(), [Overlay::Rack(3), picker_on(3)]);
    picker_row(&mut rig, 5);
    let vowel = app_path("Built-in/Shapes/Vowel A.wav");
    let path = |rig: &Rig, c| shape_path(rig.app.song.find_module(c, OSC).unwrap());
    assert_eq!((path(&rig, 2), path(&rig, 3)), (None, Some(vowel)));
}

#[test]
fn a_file_that_does_not_decode_shows_the_error_and_changes_nothing() {
    let mut rig = with_three_osc();
    rig.app
        .files
        .keep_user_file(Path::new("My Samples/Broken.wav"), b"RIFF".to_vec());
    pick_custom(&mut rig);
    rig.frame(vec![]);
    let song = rig.app.song.clone();
    rig.take();
    for row in [0, 1, 0] {
        picker_row(&mut rig, row);
    }
    let lines = message(&rig).expect("a message");
    assert_eq!(lines[0], crate::project_files::LOAD_FAILED);
    assert!(!rig.overlays().contains(&picker()));
    assert_eq!((rig.app.song == song, rig.take()), (true, vec![]));
}

#[test]
fn a_pick_tries_a_missing_file_again() {
    // A song's `PATH` names a file that is not there; once it is, picking it decodes it (a new pick forgets what
    // was missing).
    let mut rig = with_three_osc();
    let file = "My Samples/Wave.wav";
    let module = rig.app.song.channels[CHANNEL].rack.get_mut(OSC).unwrap();
    crate::project_files::load_pick(module, Path::new(file), &[], Some(user_path(file))).unwrap();
    rig.app.song_edited(SongEdit::Final, 0);
    let key = SampleKey::File(user_path(file));
    assert!(rig.app.audio.samples.missing().any(|k| *k == key));
    rig.app
        .files
        .keep_user_file(Path::new(file), wav(&[0, 9000, 0, -9000]));
    pick_custom(&mut rig);
    for row in [0, 1, 0] {
        picker_row(&mut rig, row);
    }
    assert_eq!(shape_path(osc(&rig)), Some(user_path(file)));
    assert!(rig.app.audio.samples.shape(&key).is_some());
}

/// Holds the pickers' worker until the guard drops: a pick stays loading.
fn hold() -> std::sync::MutexGuard<'static, ()> {
    crate::ui::views::preset_picker::WORKER_HOLD
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

#[test]
fn a_custom_shape_builds_its_table_on_the_worker_while_its_picker_hides_and_takes_every_click() {
    // The picker closes on the pick but waits for it, drawing nothing and taking every click, then goes once it
    // lands: the table built on the worker, with no undo step.
    let mut rig = with_three_osc();
    let file = Path::new("My Samples/Wave.wav");
    (rig.app.files).keep_user_file(file, wav(&[0, 9000, 0, -9000]));
    pick_custom(&mut rig);
    picker_row(&mut rig, 0);
    picker_row(&mut rig, 1);
    let (steps, shape) = (rig.app.history.steps(), osc(&rig).params[1]);
    let held = hold();
    super::rack_wiring::click_row(&mut rig, 0);
    rig.frame(vec![]);
    assert!(rig.app.slots.sample_picker.loading());
    assert_eq!(rig.overlays(), [Overlay::Rack(CHANNEL), picker()]);
    assert!(!rig.painted("Wave") && !rig.painted(LOADING), "hidden");
    assert_eq!(shape_path(osc(&rig)), None);
    // A click on the card under it reaches nothing.
    next_shape(&mut rig);
    assert_eq!(osc(&rig).params[1], shape);
    // Only the worker's decode, from the bytes read at the pick, can build the table now.
    (rig.app.files).keep_user_file(file, b"RIFF".to_vec());
    drop(held);
    super::rack_wiring::worker_done(&mut rig);
    assert_eq!(rig.overlays(), [Overlay::Rack(CHANNEL)]);
    let wave = user_path("My Samples/Wave.wav");
    assert_eq!(shape_path(osc(&rig)), Some(wave.clone()));
    assert!(
        rig.app
            .audio
            .samples
            .shape(&SampleKey::File(wave))
            .is_some()
    );
    assert_eq!(rig.app.history.steps(), steps);
    assert_eq!(
        crate::ui::views::sample_picker::decodes_here(),
        0,
        "decoded on the worker"
    );
}

/// The amplitude of the component at `f` Hz in `x` (48 kHz, Hann-windowed DFT).
fn amp(x: &[f32], f: f64) -> f64 {
    let n = x.len();
    let (mut re, mut im, mut sum) = (0.0, 0.0, 0.0);
    for (i, &v) in x.iter().enumerate() {
        let w = 0.5 - 0.5 * (TAU * i as f64 / n as f64).cos();
        let a = TAU * f * i as f64 / 48_000.0;
        (re, im, sum) = (
            re + w * v as f64 * a.cos(),
            im + w * v as f64 * a.sin(),
            sum + w,
        );
    }
    2.0 * re.hypot(im) / sum
}

/// Acceptance: a 3x Osc on `Vowel A` plays the vowel: of its first 16 harmonics at A4 the loudest is within one of
/// The first formant the display draws, where a Saw's is the fundamental.
#[test]
fn a_three_osc_on_vowel_a_renders_its_formant() {
    let mut rig = with_three_osc();
    pick_custom(&mut rig);
    picker_row(&mut rig, 5);
    let harmonics = |song: &Song| {
        let samples = &rig.app.audio.samples;
        let mut engine = SongAudioEngine::with_samples(song, 48_000.0, samples).unwrap();
        engine.note_on(CHANNEL, 69, 1.0);
        let mut out = vec![0.0; 2 * 48_000];
        engine.render(&mut out, 2);
        // The second half, left channel.
        let left: Vec<f32> = out.iter().step_by(2).skip(24_000).copied().collect();
        (1..=16)
            .map(|k| amp(&left, 440.0 * k as f64))
            .collect::<Vec<_>>()
    };
    let loudest = |h: &[f64]| {
        (1..=16)
            .max_by(|&a, &b| h[a - 1].total_cmp(&h[b - 1]))
            .unwrap()
    };
    let vowel = harmonics(&rig.app.song);
    assert!(vowel[loudest(&vowel) - 1] > 0.01, "{vowel:?}");
    let peak = loudest(&vowel) as f64;
    assert!(
        (peak - VOWEL_A_FORMANTS[0]).abs() <= 1.0,
        "{peak}: {vowel:?}"
    );
    let mut saw = rig.app.song.clone();
    saw.channels[CHANNEL].rack.get_mut(OSC).unwrap().params[1] = 0.5;
    assert_eq!(loudest(&harmonics(&saw)), 1);
}

// The Slicer's `LOAD SAMPLE`: it opens the picker, whose pick sets the module's `CSTM` `PATH` with no
// undo step; the card then shows the loop's waveform, and a `LOAD` button that opens the picker again, and the rebuilt engine
// plays the loop's slices.

/// The Slicer's instance id on its channel ([`CHANNEL`], after the rig's MiniSynth).
const SLICER: i32 = 2;
/// `LOAD SAMPLE`.
const LOAD: u32 = 1000;

/// [`Rig::with_synth`] with our factory (the rig leaves it out), a Slicer channel (2), its rack open, with an empty log.
fn with_slicer() -> Rig {
    let mut rig = Rig::with_synth();
    // A loaded Slicer's card is 18 U tall (its controls are under the waveform): the window shows all of it.
    rig.screen = vec2(1170.0, 1700.0);
    rig.app.files.factory = crate::content::factory();
    rig.app
        .add_bare_channel(ChannelKind::Synth(SynthKind::Slicer), 0);
    rig.open_rack(CHANNEL);
    rig.slide_rack();
    rig.take();
    rig
}

fn slicer(rig: &Rig) -> &crate::song::ModuleInstance {
    rig.app.song.find_module(CHANNEL, SLICER).unwrap()
}

fn loop_picker() -> Overlay {
    Overlay::ModuleSamplePicker {
        channel: CHANNEL,
        module: SLICER,
    }
}

/// The Slicer's loop: its `CSTM` `PATH`.
fn loop_of(rig: &Rig) -> Option<ContentPath> {
    crate::audio_engine::slicer::loop_path(slicer(rig))
}

/// The Slicer's `SENS` chunk.
fn sens_of(rig: &Rig) -> Option<Vec<u8>> {
    let blob = slicer(rig).file.custom_data.as_deref()?;
    let mut chunks = crate::flm::chunk::ChunkIter::new(blob, "CSTM").map_while(Result::ok);
    Some(chunks.find(|c| c.id == *b"SENS")?.payload.to_vec())
}

/// Gives the Slicer a `CSTM` of `SENS` `sens` alone, as a final edit.
fn set_sens(rig: &mut Rig, sens: &[u8]) {
    let mut w = crate::flm::chunk::ChunkWriter::default();
    w.chunk(*b"SENS", |w| w.raw(sens)).unwrap();
    let module = rig.app.song.channels[CHANNEL].rack.get_mut(SLICER).unwrap();
    module.file.custom_data = Some(w.into_bytes());
    rig.app.song_edited(SongEdit::Final, 0);
    rig.frame(vec![]);
    rig.take();
}

/// The waveform's interaction: where it is drawn (a tap there selects a slice).
fn wave() -> Id {
    Id::new(("rack", CHANNEL))
        .with(("module panel", SLICER))
        .with(2000)
        .with("wave")
}

/// The `LOAD` button that replaces a loaded loop (the waveform's tap selects slices now).
/// Scrolls the rack until control `id` of the Slicer's card is in view; its centre.
#[track_caller]
fn in_view(rig: &mut Rig, id: Id) -> egui::Pos2 {
    let menu = super::rack_wiring::menu_button(CHANNEL, SLICER);
    let over = rig.settled(menu).expect("the card").center() + vec2(-200.0, 60.0);
    for _ in 0..40 {
        let control = rig.ctx.read_response(id).expect("drawn");
        let at = control.rect.center();
        if control.interact_rect.contains(at) {
            return rig.settled(id).expect("drawn").center();
        }
        rig.wheel(over, -30.0);
        rig.frame(vec![]);
    }
    rig.missing("the control never came into view")
}

fn load_again() -> Id {
    Id::new(("rack", CHANNEL))
        .with(("module panel", SLICER))
        .with(4040)
}

/// `LOAD SAMPLE`, then the picker's row `row` (1–6: our loops), which its close loads.
fn load_loop(rig: &mut Rig, row: usize) {
    rig.frame(vec![]);
    rig.click_id(
        Id::new(("rack", CHANNEL))
            .with(("module panel", SLICER))
            .with(LOAD),
    );
    assert_eq!(rig.overlays(), [Overlay::Rack(CHANNEL), loop_picker()]);
    picker_row(rig, row);
    ok_picker(rig);
    assert_eq!(rig.overlays(), [Overlay::Rack(CHANNEL)]);
}

/// OK in the open picker: its last pick stays in the module.
fn ok_picker(rig: &mut Rig) {
    super::rack_wiring::ok_picker(rig);
}

#[test]
fn load_sample_opens_the_picker_whose_loop_pick_sets_the_path_with_no_undo_step() {
    let mut rig = with_slicer();
    let steps = rig.app.history.steps();
    // A Sensitivity of its own and AUTO off: the pick keeps them.
    let sens = [&0.6f32.to_le_bytes()[..], &[0]].concat();
    set_sens(&mut rig, &sens);
    assert!(texts(&rig).iter().any(|t| t == "LOAD SAMPLE"));
    assert!(rig.ctx.read_response(wave()).is_none());
    rig.click_id(
        Id::new(("rack", CHANNEL))
            .with(("module panel", SLICER))
            .with(LOAD),
    );
    assert_eq!(rig.overlays(), [Overlay::Rack(CHANNEL), loop_picker()]);
    // FACTORY: our six loops in index order.
    rig.tap_named("FACTORY");
    for _ in 0..3 {
        rig.frame(vec![]);
    }
    let shown = texts(&rig);
    let rows = [
        "Dust Break 84",
        "Foundry Drive 128",
        "Foundry Rush 172",
        "Pocket Groove 92",
        "Relay Bounce 100",
    ];
    let at = |name: &str| shown.iter().position(|t| t.eq_ignore_ascii_case(name));
    let order: Vec<_> = (rows.iter())
        .map(|r| at(r).unwrap_or_else(|| panic!("{r}")))
        .collect();
    assert!(order.is_sorted(), "{shown:?}");
    picker_row(&mut rig, 0);
    // Issue #93: the pick plays, the picker stays, and the Slicer has it at once (owner, 31.12.).
    assert_eq!(rig.overlays(), [Overlay::Rack(CHANNEL), loop_picker()]);
    let dust = app_path("Built-in/Loops/Dust Break 84.wav");
    assert_eq!(loop_of(&rig), Some(dust.clone()));
    rig.frame(vec![]);
    let heard = rig.take();
    assert!(heard.iter().any(|s| s.starts_with("Preview ")), "{heard:?}");
    assert!(rig.painted("Dust Break 84"));
    // The last is under the player, a scroll away.
    let list = Id::new("preset_picker");
    rig.reach(list.with("list"), list.with(("row", 5_usize)));
    assert!(rig.painted("Relay Roll 140"));
    ok_picker(&mut rig);
    assert_eq!(rig.overlays(), [Overlay::Rack(CHANNEL)]);
    assert_eq!(loop_of(&rig), Some(dust.clone()));
    assert_eq!(sens_of(&rig), Some(sens.clone()));
    assert_eq!(
        rig.take(),
        ["Preview stop", "ReplaceSong adopting no-resync"]
    );
    // The waveform takes the button's place: one column a device pixel.
    rig.frame(vec![]);
    assert!(!texts(&rig).iter().any(|t| t == "LOAD SAMPLE"));
    let area = rig.ctx.read_response(wave()).expect("the waveform").rect;
    let quads = crate::ui::audio_editor::mesh_quads(rig.out.shapes.iter().map(|s| &s.shape));
    let columns = (quads.iter())
        .filter(|(r, _)| area.contains_rect(*r) && r.width() < 2.0)
        .count();
    assert!(
        columns as f32 >= area.width() - 2.0,
        "{columns} in {area:?}"
    );
    // The `PATH` saves and loads.
    let read = crate::flm::read(&crate::flm::write(&rig.app.song).unwrap()).unwrap();
    let module = read.find_module(CHANNEL, SLICER).unwrap();
    assert_eq!(crate::audio_engine::slicer::loop_path(module), Some(dust));
    // No undo step (AUTO is off: no clip either).
    assert_eq!(rig.app.history.steps(), steps);
}

/// Owner, 31.12.: what is tapped in an instrument's browser is only tried. Closed without OK the module has its old sound
/// again, whatever was tried and however it was closed, and there is no undo step; with nothing tried nothing is built.
#[test]
fn a_module_picker_closed_without_ok_gives_the_old_sound_back() {
    let mut rig = with_slicer();
    load_loop(&mut rig, 1);
    rig.frame(vec![]);
    let (old, steps) = (slicer(&rig).clone(), rig.app.history.steps());
    for by_view in [false, true] {
        rig.app.navigate(Nav::Open(loop_picker()));
        picker_row(&mut rig, 4);
        assert_eq!(
            loop_of(&rig),
            Some(app_path("Built-in/Loops/Pocket Groove 92.wav"))
        );
        picker_row(&mut rig, 2);
        assert_ne!(slicer(&rig), &old);
        rig.take();
        match by_view {
            false => rig.frame(escape()),
            true => rig.app.nav.overlays.retain(|o| *o != loop_picker()),
        }
        rig.frame(vec![]);
        rig.frame(vec![]);
        assert!(!rig.overlays().contains(&loop_picker()));
        assert_eq!(slicer(&rig), &old, "by a view: {by_view}");
        assert!(rig.take().iter().any(|c| c.starts_with("ReplaceSong")));
        assert_eq!(rig.app.history.steps(), steps);
    }
}

#[test]
fn the_load_button_opens_the_picker_again_and_escape_changes_nothing() {
    let mut rig = with_slicer();
    load_loop(&mut rig, 1);
    rig.frame(vec![]);
    let song = rig.app.song.clone();
    rig.take();
    let load = in_view(&mut rig, load_again());
    rig.click(load);
    assert_eq!(rig.overlays(), [Overlay::Rack(CHANNEL), loop_picker()]);
    rig.frame(escape());
    assert_eq!(rig.overlays(), [Overlay::Rack(CHANNEL)]);
    assert_eq!((rig.app.song == song, rig.take()), (true, vec![]));
    // Another loop replaces it.
    let load = in_view(&mut rig, load_again());
    rig.click(load);
    picker_row(&mut rig, 4);
    ok_picker(&mut rig);
    assert_eq!(
        loop_of(&rig),
        Some(app_path("Built-in/Loops/Pocket Groove 92.wav"))
    );
}

/// A library loop dragged over the Slicer's card and let go there becomes its loop, as the picker's pick does: its
/// `PATH` names the file (one final edit, no undo step of its own), and a drag that ends off the card changes nothing.
#[test]
fn a_library_loop_dropped_on_the_slicer_card_becomes_its_loop() {
    use crate::ui::views::preset_picker::join_workers;
    let mut rig = with_slicer();
    rig.frame(vec![]);
    rig.frame(vec![]);
    let load = Id::new(("rack", CHANNEL))
        .with(("module panel", SLICER))
        .with(LOAD);
    let on_card = rig
        .ctx
        .read_response(load)
        .expect("LOAD SAMPLE")
        .rect
        .center();
    let file = Path::new(crate::content::ROOT).join("Loops/Dust Break 84.wav");
    // Let go off the card (the screen's far corner): nothing happens.
    crate::ui::file_drag::start(&rig.ctx, &file, "Dust Break 84");
    rig.frame(vec![egui::Event::PointerMoved(pos2(2.0, 2.0))]);
    join_workers();
    rig.frame(vec![]);
    assert_eq!(loop_of(&rig), None);
    // Let go on it: the loop is the file.
    crate::ui::file_drag::start(&rig.ctx, &file, "Dust Break 84");
    rig.frame(vec![egui::Event::PointerMoved(on_card)]);
    join_workers();
    rig.frame(vec![]);
    rig.frame(vec![]);
    assert_eq!(
        loop_of(&rig),
        Some(app_path("Built-in/Loops/Dust Break 84.wav"))
    );
    assert!(sens_of(&rig).is_some());
}

#[test]
fn a_user_loop_takes_its_user_path_and_the_channel_going_closes_the_picker() {
    let mut rig = with_slicer();
    let file = "My Samples/Mine.wav";
    rig.app
        .files
        .keep_user_file(Path::new(file), wav(&[0, 9000, 0, -9000]));
    rig.frame(vec![]);
    rig.click_id(
        Id::new(("rack", CHANNEL))
            .with(("module panel", SLICER))
            .with(LOAD),
    );
    for row in [0, 1, 0] {
        picker_row(&mut rig, row);
    }
    ok_picker(&mut rig);
    assert_eq!(loop_of(&rig), Some(user_path(file)));
    // A new Slicer gets a new module's Sensitivity with its loop: 0.25, AUTO on.
    assert_eq!(
        sens_of(&rig),
        Some([&0.25f32.to_le_bytes()[..], &[1]].concat())
    );
    rig.frame(vec![]);
    let load = in_view(&mut rig, load_again());
    rig.click(load);
    assert!(rig.overlays().contains(&loop_picker()));
    rig.app.song.delete_channel(CHANNEL);
    rig.frame(vec![]);
    assert!(!rig.overlays().contains(&loop_picker()));
}

/// Whether key `key` on the Slicer's channel sounds in the engine `song` builds from the rig's samples.
fn sounds(rig: &Rig, song: &Song, key: u8) -> bool {
    let samples = &rig.app.audio.samples;
    let mut engine = SongAudioEngine::with_samples(song, 48_000.0, samples).unwrap();
    engine.note_on(CHANNEL, key, 1.0);
    let mut out = vec![0.0; 2 * 12_000];
    engine.render(&mut out, 2);
    out.iter().any(|s| s.abs() > 1e-3)
}

/// The Slicer's slices as the engine sees them: one note each in AUTO's clip.
fn slices(rig: &Rig) -> usize {
    let samples = &rig.app.audio.samples;
    let clip = crate::audio_engine::slicer_auto_clip(&rig.app.song, CHANNEL, SLICER, samples);
    clip.unwrap().1.len()
}

#[test]
fn the_rebuilt_slicer_slices_the_loop_at_its_cues_at_sensitivity_0() {
    let mut rig = with_slicer();
    load_loop(&mut rig, 1);
    let key = SampleKey::of_path(&loop_of(&rig).unwrap());
    let sample = rig.app.audio.samples.get(&key).expect("rendered");
    // A new module's 0.25 (`SENS` from the pick): the detector's slices (the cues count only at 0).
    let detected = honeydew_audio::slicer::detect(&sample, 0.25).len();
    assert!(detected > 1);
    assert_eq!(slices(&rig), detected);
    // Sensitivity 0: one slice per cue, each a key from 48.
    let module = rig.app.song.channels[CHANNEL].rack.get_mut(SLICER).unwrap();
    let previous = module.file.custom_data.as_deref();
    module.file.custom_data =
        crate::panels::cstm::cstm_from_settings(33, &[(3100, 0.0)].into(), previous);
    rig.app.song_edited(SongEdit::Final, 0);
    assert_eq!(
        sens_of(&rig),
        Some([&0.0f32.to_le_bytes()[..], &[1]].concat())
    );
    let cues = sample.meta.cues.len();
    assert!(cues > 1);
    assert_eq!(slices(&rig), cues);
    let song = rig.app.song.clone();
    assert!(sounds(&rig, &song, 48 + cues as u8 - 1));
    assert!(!sounds(&rig, &song, 48 + cues as u8));
}

/// Acceptance: a new Slicer channel, `LOAD SAMPLE`, a factory loop: its first slice sounds on key 48 (the default
/// first note), and key 60 sounds slice 13.
#[test]
fn a_new_slicer_on_a_factory_loop_plays_its_slices() {
    let mut rig = with_slicer();
    load_loop(&mut rig, 4);
    assert!(slices(&rig) > 13, "{}", slices(&rig));
    let song = rig.app.song.clone();
    assert!(sounds(&rig, &song, 48) && sounds(&rig, &song, 60));
    assert!(!sounds(&rig, &song, 47));
}

#[test]
fn a_loop_decodes_on_the_worker_and_lands_with_autos_clip_in_one_undo_step() {
    // `LOAD SAMPLE`'s pick decodes on the worker; its picker closed meanwhile waits, hidden and taking every click
    // until it lands: the loop, and AUTO's clip in one undo step.
    let mut rig = with_slicer();
    let file = Path::new("My Samples/Beat.wav");
    let beat = wav(&[0, 9000, 0, -9000, 0, 6000, 0, -6000]);
    (rig.app.files).keep_user_file(file, beat);
    let id = add_clip(&mut rig, 0.0);
    let before = clip(&rig, id).clone();
    rig.click_id(
        Id::new(("rack", CHANNEL))
            .with(("module panel", SLICER))
            .with(LOAD),
    );
    picker_row(&mut rig, 0);
    picker_row(&mut rig, 1);
    let held = hold();
    super::rack_wiring::click_row(&mut rig, 0);
    rig.frame(vec![]);
    assert!(rig.app.slots.sample_picker.loading());
    assert!(rig.painted(LOADING), "the picked row pulses");
    ok_picker(&mut rig);
    rig.frame(vec![]);
    assert_eq!(rig.overlays(), [Overlay::Rack(CHANNEL), loop_picker()]);
    assert!(!rig.painted("Beat") && !rig.painted(LOADING), "hidden");
    assert_eq!((loop_of(&rig), clip(&rig, id)), (None, &before));
    // Only the worker's decode, from the bytes read at the pick, can slice the loop now.
    (rig.app.files).keep_user_file(file, b"RIFF".to_vec());
    drop(held);
    super::rack_wiring::worker_done(&mut rig);
    assert_eq!(rig.overlays(), [Overlay::Rack(CHANNEL)]);
    assert_eq!(loop_of(&rig), Some(user_path("My Samples/Beat.wav")));
    let (beats, notes) = auto_clip(&rig);
    assert!(!notes.is_empty());
    assert_eq!(
        (clip(&rig, id).events.clone(), clip(&rig, id).loop_len_beats),
        (notes, beats)
    );
    assert_eq!(
        crate::ui::views::sample_picker::decodes_here(),
        0,
        "decoded on the worker"
    );
    // One undo step takes the clip back; the loop stays (the rack is not covered by undo).
    let beat = loop_of(&rig);
    rig.frame(z(egui::Modifiers::NONE));
    assert_eq!((loop_of(&rig), clip(&rig, id)), (beat, &before));
}

#[test]
fn a_loop_picks_slices_are_detected_on_the_worker() {
    // `LOAD SAMPLE`'s decode slices the loop at the Sensitivity the pick leaves (a new module's 0.25),
    // so AUTO's clip and the build that follow detect nothing on the UI thread.
    let mut rig = with_slicer();
    let file = Path::new("My Samples/Beat.wav");
    let beat = wav(&[0, 9000, 0, -9000, 0, 6000, 0, -6000]);
    (rig.app.files).keep_user_file(file, beat);
    let id = add_clip(&mut rig, 0.0);
    rig.click_id(
        Id::new(("rack", CHANNEL))
            .with(("module panel", SLICER))
            .with(LOAD),
    );
    picker_row(&mut rig, 0);
    picker_row(&mut rig, 1);
    let detects = crate::audio_engine::slicer::detects_here();
    super::rack_wiring::click_row(&mut rig, 0);
    super::rack_wiring::worker_done(&mut rig);
    ok_picker(&mut rig);
    assert_eq!(loop_of(&rig), Some(user_path("My Samples/Beat.wav")));
    let (_, notes) = auto_clip(&rig);
    assert!(!notes.is_empty());
    assert_eq!(clip(&rig, id).events, notes);
    assert_eq!(
        crate::audio_engine::slicer::detects_here(),
        detects,
        "sliced on the worker"
    );
}

// ---- `Import` in the module sample picker (web), AUTO's clip ----

/// The web's module sample picker (the Slicer's `LOAD SAMPLE`, 3x Osc's `Custom`) offers `Import` as the drum sample
/// picker does: the file goes into `My Samples`, the open picker lists it at once, and a pick loads it. The desktop's
/// has none.
#[test]
fn import_in_the_module_sample_picker_keeps_an_audio_file_in_my_samples() {
    use crate::project_files::ProjectFiles;
    use crate::project_files::mem::MemFiles;
    for kind in [SynthKind::Slicer, SynthKind::Sampler, SynthKind::ThreeXOsc] {
        let mut rig = Rig::with_synth();
        let bytes = wav(&[0, 9000, 0, -9000]);
        rig.app.files =
            ProjectFiles::with_provider(Box::new(MemFiles::with_file("Mine.wav", &bytes)));
        rig.app.add_channel(ChannelKind::Synth(kind), 0);
        let picker = Overlay::ModuleSamplePicker {
            channel: CHANNEL,
            module: SLICER,
        };
        rig.app.navigate(Nav::Open(picker.clone()));
        picker_row(&mut rig, 0);
        picker_row(&mut rig, 1);
        rig.frame(vec![]);
        assert!(rig.color_of("Mine").is_none(), "{kind:?}");
        rig.click_id(Id::new("preset_picker").with("import"));
        rig.frame(vec![]);
        let kept = rig
            .app
            .files
            .read_user_file(Path::new("My Samples/Mine.wav"));
        assert_eq!(kept.unwrap(), bytes, "{kind:?}");
        assert!(rig.overlays().contains(&picker), "{kind:?} stays open");
        rig.frame(vec![]);
        assert!(rig.color_of("Mine").is_some(), "{kind:?} lists it");
        picker_row(&mut rig, 0);
        if kind != SynthKind::ThreeXOsc {
            ok_picker(&mut rig);
        }
        assert!(!rig.overlays().contains(&picker), "{kind:?}");
        let module = slicer(&rig);
        let path = crate::audio_engine::slicer::loop_path(module).or_else(|| shape_path(module));
        assert_eq!(path, Some(user_path("My Samples/Mine.wav")), "{kind:?}");
    }
    // The desktop's has none.
    let mut rig = Rig::with_synth();
    rig.app.files = crate::project_files::ProjectFiles::on_disk(
        &std::env::temp_dir().join("honeydew-q6-no-such-folder"),
    );
    rig.app
        .add_channel(ChannelKind::Synth(SynthKind::Slicer), 0);
    rig.app.navigate(Nav::Open(loop_picker()));
    picker_row(&mut rig, 0);
    rig.frame(vec![]);
    assert!(
        super::rack_wiring::button(&rig, "search") && !super::rack_wiring::button(&rig, "import")
    );
}

/// Adds a clip of one note of its own to the Slicer's channel as the playlist's `+Clip` does (`clips::add_clip`, no
/// `DESc`@24), as a final edit; its id.
fn add_clip(rig: &mut Rig, tick: f64) -> u32 {
    let lane = &mut rig.app.song.channels[CHANNEL].lanes[0];
    let id = crate::ui::clips::add_clip(lane, tick, 128.0, 4);
    let clip = lane.clips.iter_mut().find(|c| c.id == id).unwrap();
    clip.events.push(crate::song::Event::Note {
        pos: 0,
        len_beats: 1.0,
        key: 30,
        velocity: 100,
        pan: crate::song::Event::DEFAULT_PAN,
        slide: false,
    });
    rig.app.song_edited(SongEdit::Final, 0);
    rig.frame(vec![]);
    rig.take();
    id
}

/// The Slicer channel's clip `id`.
fn clip(rig: &Rig, id: u32) -> &crate::song::Clip {
    let lane = &rig.app.song.channels[CHANNEL].lanes[0];
    lane.clips.iter().find(|c| c.id == id).unwrap()
}

/// AUTO's clip for the Slicer as the engine sees the song now: its length in beats and its notes.
fn auto_clip(rig: &Rig) -> (f64, Vec<crate::song::Event>) {
    let samples = &rig.app.audio.samples;
    crate::audio_engine::slicer_auto_clip(&rig.app.song, CHANNEL, SLICER, samples).unwrap()
}

/// Drags the Sensitivity knob up by `px` and lets go.
fn turn_sensitivity(rig: &mut Rig, px: f32) {
    let knob = Id::new(("rack", CHANNEL))
        .with(("module panel", SLICER))
        .with(3100);
    let at = in_view(rig, knob);
    rig.press(at);
    rig.drag_to(at - egui::vec2(0.0, px / 2.0));
    rig.drag_to(at - egui::vec2(0.0, px));
    rig.release(at - egui::vec2(0.0, px));
    rig.frame(vec![]);
}

/// The Slicer card's momentary `AUTO`: the button row's (4062) once a loop is loaded, else the module row's (3700).
fn press_auto(rig: &mut Rig) {
    let id = if loop_of(rig).is_some() { 4062 } else { 3700 };
    rig.click_id(
        Id::new(("rack", CHANNEL))
            .with(("module panel", SLICER))
            .with(id),
    );
}

#[test]
fn auto_on_a_loop_pick_and_a_sensitivity_change_rewrite_the_current_clip_in_their_undo_step() {
    // AUTO = 1: a slice re-detect rewrites the current clip, one note per slice, velocity 0.7. An app-made
    // song: no piano roll open, no `DESc`@24, so the first notes lane's first clip.
    let mut rig = with_slicer();
    let id = add_clip(&mut rig, 0.0);
    let before = clip(&rig, id).clone();
    load_loop(&mut rig, 1);
    let (beats, notes) = auto_clip(&rig);
    assert_eq!(clip(&rig, id).events, notes);
    assert_eq!(
        (
            clip(&rig, id).loop_len_beats,
            clip(&rig, id).visible_len_beats
        ),
        (beats, beats)
    );
    let velocities = notes
        .iter()
        .all(|n| matches!(n, crate::song::Event::Note { velocity: 179, .. }));
    assert!(notes.len() > 1 && velocities);
    // The pick's own undo step: its clip; the loop stays (the rack is not covered by undo).
    let picked = loop_of(&rig);
    rig.frame(z(egui::Modifiers::NONE));
    assert_eq!((clip(&rig, id), loop_of(&rig)), (&before, picked));
    rig.frame(z(egui::Modifiers::SHIFT));
    assert_eq!(clip(&rig, id).events, notes);
    // Another Sensitivity re-detects: the clip follows, once the knob is let go.
    let edited: Vec<_> = notes[..1].to_vec();
    let lane = &mut rig.app.song.channels[CHANNEL].lanes[0];
    lane.clips[0].events.clone_from(&edited);
    rig.app.song_edited(SongEdit::Final, 0);
    rig.frame(vec![]);
    turn_sensitivity(&mut rig, 60.0);
    let sens = sens_of(&rig).unwrap();
    assert!(
        f32::from_le_bytes(sens[..4].try_into().unwrap()) > 0.25,
        "{sens:?}"
    );
    let (_, redetected) = auto_clip(&rig);
    assert_eq!(clip(&rig, id).events, redetected);
    // One undo takes the clip back; the Sensitivity stays.
    rig.frame(z(egui::Modifiers::NONE));
    assert_eq!(clip(&rig, id).events, edited);
    assert_eq!(sens_of(&rig), Some(sens));
}

#[test]
fn auto_writes_the_clip_the_piano_roll_edits() {
    // Two clips; the piano roll opened on the second (a tap on it in the playlist): AUTO writes that one.
    let mut rig = with_slicer();
    let (first, second) = (add_clip(&mut rig, 0.0), add_clip(&mut rig, 1024.0));
    let untouched = clip(&rig, first).clone();
    rig.app.navigate(Nav::EditClip(crate::ui::preview::ClipKey {
        channel: CHANNEL,
        lane: 0,
        id: second,
    }));
    rig.frame(vec![]);
    rig.app.navigate(Nav::Open(loop_picker()));
    picker_row(&mut rig, 1);
    ok_picker(&mut rig);
    assert_eq!(
        loop_of(&rig),
        Some(app_path("Built-in/Loops/Dust Break 84.wav"))
    );
    assert_eq!(clip(&rig, second).events, auto_clip(&rig).1);
    assert_eq!(clip(&rig, first), &untouched);
}

#[test]
fn auto_off_leaves_the_clip_alone_and_the_auto_button_rewrites_it_once() {
    let mut rig = with_slicer();
    set_sens(&mut rig, &[&0.25f32.to_le_bytes()[..], &[0]].concat());
    load_loop(&mut rig, 1);
    // No clip: the button makes no edit.
    rig.frame(vec![]);
    let song = rig.app.song.clone();
    rig.take();
    press_auto(&mut rig);
    assert_eq!((rig.app.song == song, rig.take()), (true, vec![]));
    let id = add_clip(&mut rig, 0.0);
    let before = clip(&rig, id).clone();
    turn_sensitivity(&mut rig, 60.0);
    assert_eq!(clip(&rig, id), &before, "a Sensitivity change");
    // The AUTO button: a one-shot rewrite whatever the flag says, which it leaves off.
    rig.take();
    press_auto(&mut rig);
    let (beats, notes) = auto_clip(&rig);
    assert_eq!(clip(&rig, id).events, notes);
    assert_eq!(clip(&rig, id).loop_len_beats, beats);
    assert_eq!(rig.take(), ["ReplaceSong adopting"]);
    assert_eq!(sens_of(&rig).unwrap()[4], 0);
    // Once: an edit after it stays through more frames.
    rig.app.song.channels[CHANNEL].lanes[0].clips[0]
        .events
        .truncate(1);
    rig.frame(vec![]);
    rig.frame(vec![]);
    assert_eq!(clip(&rig, id).events.len(), 1);
}

#[test]
fn a_loop_from_the_slicers_preset_picker_writes_autos_clip_too() {
    // The card's preset picker lists the loops in the module's user folder (`My Presets/Slicer`): a loop and a module
    // preset both load on the worker (`finish`).
    use super::rack_wiring::worker_done;
    use crate::project_files::ProjectFiles;
    use crate::project_files::mem::MemFiles;
    use crate::ui::rack::PresetTarget;
    let mut rig = with_slicer();
    rig.app.files = ProjectFiles::with_provider(Box::new(MemFiles::default()));
    let dir = rig.app.files.presets_dir(33).unwrap();
    rig.app
        .files
        .keep_user_file(&dir.join("Mine.wav"), wav(&[0, 9000, 0, -9000]));
    let id = add_clip(&mut rig, 0.0);
    let picker = Overlay::PresetPicker {
        channel: CHANNEL,
        target: PresetTarget::Module(SLICER),
    };
    rig.app.navigate(Nav::Open(picker.clone()));
    picker_row(&mut rig, 0);
    picker_row(&mut rig, 0);
    worker_done(&mut rig);
    let file = dir.join("Mine.wav");
    let shorthand = rig.app.files.shorthand(&file);
    assert_eq!(loop_of(&rig), shorthand);
    let (beats, notes) = auto_clip(&rig);
    assert!(!notes.is_empty());
    assert_eq!(
        (clip(&rig, id).events.clone(), clip(&rig, id).loop_len_beats),
        (notes.clone(), beats)
    );
    // A Slicer preset that names the loop: a re-detect too.
    let preset = crate::flm::write_preset(slicer(&rig)).unwrap();
    let preset_path = dir.join("Mine Preset.flmpst");
    rig.app.files.keep_user_file(&preset_path, preset);
    // The picker stays open after a pick: closed, it opens again at its root.
    super::rack_wiring::close_picker(&mut rig);
    rig.app.song.channels[CHANNEL].lanes[0].clips[0]
        .events
        .clear();
    rig.app.song_edited(SongEdit::Final, 0);
    rig.frame(vec![]);
    rig.app.navigate(Nav::Open(picker));
    picker_row(&mut rig, 0);
    picker_row(&mut rig, 1);
    worker_done(&mut rig);
    assert_eq!(slicer(&rig).file.preset_name, "Mine Preset");
    assert_eq!(clip(&rig, id).events, notes);
}

/// With the piano roll open on the second of two clips, every AUTO write goes there and leaves the first alone: a
/// loop from the card's preset picker (`finish`, on the worker), a Sensitivity release (the rack's re-detect) and the
/// `AUTO` button. Each path hands the roll's clip down from the overlay dispatch.
#[test]
fn every_auto_write_takes_the_clip_the_piano_roll_edits() {
    use super::rack_wiring::worker_done;
    use crate::project_files::ProjectFiles;
    use crate::project_files::mem::MemFiles;
    use crate::ui::rack::PresetTarget;
    let mut rig = with_slicer();
    rig.app.files = ProjectFiles::with_provider(Box::new(MemFiles::default()));
    let dir = rig.app.files.presets_dir(33).unwrap();
    let bytes = wav(&[0, 9000, 0, -9000, 0, 6000, 0, -6000]);
    rig.app.files.keep_user_file(&dir.join("Mine.wav"), bytes);
    let (first, second) = (add_clip(&mut rig, 0.0), add_clip(&mut rig, 1024.0));
    let untouched = clip(&rig, first).clone();
    rig.app.navigate(Nav::EditClip(crate::ui::preview::ClipKey {
        channel: CHANNEL,
        lane: 0,
        id: second,
    }));
    rig.frame(vec![]);
    rig.open_rack(CHANNEL);
    rig.slide_rack();
    // The second clip's notes back to one of its own, as a final edit.
    let reset = |rig: &mut Rig| {
        let lane = &mut rig.app.song.channels[CHANNEL].lanes[0];
        let clip = lane.clips.iter_mut().find(|c| c.id == second).unwrap();
        clip.events.truncate(1);
        clip.events[0] = untouched.events[0];
        rig.app.song_edited(SongEdit::Final, 0);
        rig.frame(vec![]);
    };
    let written = |rig: &Rig, what: &str| {
        assert_eq!(clip(rig, second).events, auto_clip(rig).1, "{what}");
        assert_eq!(clip(rig, first), &untouched, "{what}");
    };
    // (c) A loop from the card's preset picker.
    let picker = Overlay::PresetPicker {
        channel: CHANNEL,
        target: PresetTarget::Module(SLICER),
    };
    rig.app.navigate(Nav::Open(picker));
    picker_row(&mut rig, 0);
    picker_row(&mut rig, 0);
    worker_done(&mut rig);
    assert!(loop_of(&rig).is_some());
    written(&rig, "a preset picker loop");
    // The picker stays open after a pick; closed, the card under it takes the knob.
    super::rack_wiring::close_picker(&mut rig);
    // (a) A Sensitivity release.
    reset(&mut rig);
    assert_ne!(clip(&rig, second).events, auto_clip(&rig).1);
    turn_sensitivity(&mut rig, 60.0);
    written(&rig, "a Sensitivity release");
    // (b) The AUTO button.
    reset(&mut rig);
    press_auto(&mut rig);
    written(&rig, "the AUTO button");
}

/// Where there is no file dialog (Android, the browser; here a phone's, its files in memory as the browser's), Tesla
/// opens a sample from the sample picker and saves it into the user folder's My Recordings, never over a file there.
#[test]
fn tesla_opens_from_the_picker_and_saves_into_my_recordings() {
    use os_plugkit::embed::{self, Input};
    /// Ctrl and `key` on Tesla's editor `editor` (its shortcuts).
    fn ctrl(rig: &mut Rig, editor: embed::Parent, key: char) {
        let input = Input::Key {
            sym: key as u32,
            text: Some(key),
        };
        embed::input(editor, input, (true, false, false));
        rig.frame(vec![]);
        rig.frame(vec![]);
    }
    embed::set_host_files(true);
    let mut rig = Rig::with_synth();
    rig.app.add_bare_channel(ChannelKind::Instrument, 0);
    let channel = &mut rig.app.song.channels[CHANNEL];
    let id = channel.id;
    let uid = crate::plugins::builtin::named("Tesla").uid;
    let module = crate::plugins::add(&mut channel.rack, id, uid, 0).unwrap();
    rig.app.song_edited(SongEdit::Final, 0);
    rig.app
        .files
        .keep_user_file(Path::new("My Samples/Kick.wav"), wav(&[0, 9000, 0, -9000]));
    rig.open_rack(CHANNEL);
    rig.slide_rack();
    let editor = crate::plugins::lemon_open(id, module).expect("its card shows its editor") as _;
    ctrl(&mut rig, editor, 'o');
    let picker = Overlay::ModuleSamplePicker {
        channel: CHANNEL,
        module,
    };
    assert_eq!(rig.overlays(), [Overlay::Rack(CHANNEL), picker]);
    // My Files, My Samples, the file, which the close opens.
    for row in [0, 1, 0] {
        picker_row(&mut rig, row);
    }
    ok_picker(&mut rig);
    rig.frame(vec![]);
    ctrl(&mut rig, editor, 's');
    ctrl(&mut rig, editor, 's');
    let user = (rig.app.files.user_dir().unwrap()).join(crate::project_files::RECORDINGS_FOLDER);
    for name in ["Kick.wav", "Kick (1).wav"] {
        assert!(rig.app.files.user_file_exists(&user.join(name)), "{name}");
    }
}

/// #117: Tesla's `Send to arranger as audio clip` (Shift+C) keeps its sample in My Recordings and puts it on a new
/// Audio channel at the playhead, as SONGS' `Send to playlist` does, in one undo step.
#[test]
fn teslas_send_to_the_arranger_puts_its_sample_on_a_new_track_at_the_playhead() {
    use os_plugkit::embed::{self, Input};
    let mut rig = Rig::with_synth();
    rig.app.add_bare_channel(ChannelKind::Instrument, 0);
    let channel = &mut rig.app.song.channels[CHANNEL];
    let id = channel.id;
    let uid = crate::plugins::builtin::named("Tesla").uid;
    let module = crate::plugins::add(&mut channel.rack, id, uid, 0).unwrap();
    rig.app.song_edited(SongEdit::Final, 0);
    rig.open_rack(CHANNEL);
    rig.slide_rack();
    let editor = crate::plugins::lemon_open(id, module).expect("its card shows its editor") as _;
    // A sample dropped on Tesla's window.
    let name = format!("tesla-send-{}", std::process::id());
    let file = std::env::temp_dir().join(format!("{name}.wav"));
    std::fs::write(&file, wav(&[0, 9000, 0, -9000])).unwrap();
    let path = file.to_string_lossy().into_owned();
    embed::input(editor, Input::Drop { path }, (false, false, false));
    rig.frame(vec![]);
    rig.rec.0.borrow_mut().tick = 2 * u64::from(crate::song::PPQ);
    let (channels, steps) = (rig.app.song.channels.len(), rig.app.history.steps());
    let key = Input::Key {
        sym: 'c' as u32,
        text: Some('C'),
    };
    embed::input(editor, key, (false, true, false));
    rig.frame(vec![]);
    crate::ui::views::preset_picker::join_workers();
    rig.frame(vec![]);
    rig.frame(vec![]);
    let user = (rig.app.files.user_dir().unwrap()).join(crate::project_files::RECORDINGS_FOLDER);
    let kept = user.join(format!("{name}.wav"));
    assert!(rig.app.files.user_file_exists(&kept));
    let song = &rig.app.song;
    assert_eq!(song.channels.len(), channels + 1);
    let new = song.channels.last().unwrap();
    assert_eq!(new.kind, ChannelKind::AudioClip);
    let starts: Vec<u32> = new.lanes[0].clips.iter().map(|c| c.start_tick).collect();
    assert_eq!(starts, [2 * crate::song::PPQ]);
    assert_eq!(rig.app.history.steps(), steps + 1);
    let _ = std::fs::remove_file(file);
}

/// Issue #52: where there is no file dialog (Android, the browser; here a phone's), Lemon Trio's sample page opens the
/// sample picker, and the plugin opens its pick (one the session keeps in memory, as the browser's are). Issue #93: each
/// pick only plays on the preview player and the picker stays; its close stops the preview and the plugin opens the
/// last pick.
#[test]
fn a_lemon_trios_sample_picker_previews_each_pick_and_the_plugin_opens_the_last() {
    use lemon_3x_osc::view::{CROP_X, CROP_Y, rr, sample_card};
    use os_plugkit::embed::{self, Button, Input};
    embed::set_host_files(true);
    let mut rig = Rig::with_synth();
    rig.app.add_bare_channel(ChannelKind::Instrument, 0);
    let channel = &mut rig.app.song.channels[CHANNEL];
    let id = channel.id;
    let uid = crate::plugins::builtin::named("Lemon Trio").uid;
    let module = crate::plugins::add(&mut channel.rack, id, uid, 0).unwrap();
    rig.app.song_edited(SongEdit::Final, 0);
    let (kick, snare) = ("My Samples/Kick.wav", "My Samples/Snare.wav");
    rig.app
        .files
        .keep_user_file(Path::new(kick), wav(&[0, 9000, 0, -9000]));
    rig.app
        .files
        .keep_user_file(Path::new(snare), wav(&[4000; 44_100]));
    rig.open_rack(CHANNEL);
    rig.slide_rack();
    let editor = crate::plugins::lemon_open(id, module).expect("its card shows its editor") as _;
    // Clicks at the centre of the editor's view rect `r`: its sample page's tab, then the page.
    let mut click = |r: os_ui::Rect| {
        let scale = embed::backing_scale(editor);
        let (x, y) = (
            (r.cx() - CROP_X as f32) * scale,
            (r.cy() - CROP_Y as f32) * scale,
        );
        let none = (false, false, false);
        let btn = Button::Left;
        embed::input(
            editor,
            Input::Down {
                x,
                y,
                btn,
                dbl: false,
            },
            none,
        );
        embed::input(editor, Input::Up { btn }, none);
        rig.frame(vec![]);
        rig.frame(vec![]);
    };
    click(rr(91.0, 135.0, 26.0, 71.0));
    click(sample_card());
    let picker = Overlay::ModuleSamplePicker {
        channel: CHANNEL,
        module,
    };
    assert_eq!(rig.overlays(), [Overlay::Rack(CHANNEL), picker.clone()]);
    let opened = |rig: &mut Rig, file: &str| {
        crate::plugins::store_states(&mut rig.app.song);
        let module = rig.app.song.channels[CHANNEL].rack.get(module).unwrap();
        let state = &module.file.plugin.as_ref().unwrap().state;
        String::from_utf8_lossy(state).contains(file)
    };
    // My Files, My Samples, Kick: it plays, and the picker stays.
    for row in [0, 1, 0] {
        picker_row(&mut rig, row);
    }
    rig.frame(vec![]);
    assert_eq!(rig.overlays(), [Overlay::Rack(CHANNEL), picker.clone()]);
    assert!(rig.take().contains(&"Preview 4 frames from 0".to_owned()));
    // Snare (a second long) replaces it; the plugin has neither yet.
    picker_row(&mut rig, 1);
    rig.frame(vec![]);
    assert_eq!(rig.overlays(), [Overlay::Rack(CHANNEL), picker]);
    assert!(
        rig.take()
            .contains(&"Preview 44100 frames from 0".to_owned())
    );
    assert!(!opened(&mut rig, kick) && !opened(&mut rig, snare));
    // The close stops the preview, and the plugin opens the last pick.
    ok_picker(&mut rig);
    rig.frame(vec![]);
    assert_eq!(rig.overlays(), [Overlay::Rack(CHANNEL)]);
    assert!(rig.take().contains(&"Preview stop".to_owned()));
    assert!(opened(&mut rig, snare), "the plugin opened the last pick");
}

/// A library file held over a track header while the rack is open (the finger went to the left edge on its way to the
/// Slicer) does nothing: it crashed the app on the phone, and the headers are of no use there.
#[test]
fn a_drag_dwelling_on_a_header_with_the_rack_open_does_not_crash() {
    let mut rig = with_slicer();
    rig.frame(vec![]);
    rig.frame(vec![]);
    let file = Path::new(crate::content::ROOT).join("Loops/Dust Break 84.wav");
    // The finger is down (the drag ends with its press), started away from the headers.
    rig.press(pos2(900.0, 400.0));
    crate::ui::file_drag::start(&rig.ctx, &file, "Dust Break 84");
    let mut chosen = Vec::new();
    for index in 0..4 {
        for _ in 0..16 {
            rig.frame(vec![egui::Event::PointerMoved(super::header(index))]);
        }
        chosen.push((rig.app.selected_channel, rig.overlays()));
    }
    rig.frame(vec![]);
    // The headers behind the open rack do nothing: the Slicer's channel and rack stay as they were.
    assert!(chosen.iter().all(|c| c == &chosen[0]), "{chosen:?}");
    assert_eq!(chosen[0].0, CHANNEL);
}

/// The same on a portrait phone, where the rack covers the playlist's width.
#[test]
fn a_drag_dwelling_on_a_header_with_the_rack_open_does_not_crash_in_portrait() {
    let mut rig = with_slicer();
    rig.screen = vec2(390.0, 800.0);
    rig.frame(vec![]);
    rig.frame(vec![]);
    let file = Path::new(crate::content::ROOT).join("Loops/Dust Break 84.wav");
    rig.press(pos2(300.0, 600.0));
    crate::ui::file_drag::start(&rig.ctx, &file, "Dust Break 84");
    for y in [120.0, 160.0, 200.0, 240.0, 280.0, 320.0] {
        for _ in 0..16 {
            rig.frame(vec![egui::Event::PointerMoved(pos2(15.0, y))]);
        }
    }
    rig.frame(vec![]);
}

/// A file carried over a loaded Slicer's card, its left margin and its knobs, held for seconds and let go, in a portrait
/// phone window: nothing may crash.
#[test]
fn a_drag_held_over_the_loaded_slicers_left_edge_and_knobs_does_not_crash() {
    for (screen, xs) in [(vec2(390.0, 1000.0), [2.0, 15.0, 70.0])] {
        let mut rig = with_slicer();
        load_loop(&mut rig, 1);
        rig.screen = screen;
        rig.frame(vec![]);
        rig.frame(vec![]);
        let file = Path::new(crate::content::ROOT).join("Loops/Dust Break 84.wav");
        for x in xs {
            for y in [300.0, 600.0, 900.0] {
                rig.press(pos2(screen.x * 0.5, screen.y - 40.0));
                crate::ui::file_drag::start(&rig.ctx, &file, "Dust Break 84");
                for _ in 0..12 {
                    rig.frame(vec![egui::Event::PointerMoved(pos2(x, y))]);
                }
                rig.release(pos2(x, y));
                rig.frame(vec![]);
                rig.frame(vec![]);
                join_workers_for_test();
            }
        }
    }
}

fn join_workers_for_test() {
    crate::ui::views::preset_picker::join_workers();
}

/// A new loop (dropped on the card) starts the Slicer from its defaults: the slice data and the module's params are reset,
/// the Sensitivity stays.
#[test]
fn a_new_loop_resets_the_slicers_slice_data_and_params_but_keeps_the_sensitivity() {
    use crate::audio_engine::slicer_data::SliceData;
    use crate::ui::views::preset_picker::join_workers;
    let mut rig = with_slicer();
    set_sens(&mut rig, &[&0.5f32.to_le_bytes()[..], &[0]].concat());
    let default_pitch = crate::song::ModuleInstance::new(33, 0).params[1];
    {
        let module = rig.app.song.channels[CHANNEL].rack.get_mut(SLICER).unwrap();
        module.params[1] = 0.9;
        module.params[3] = 0.6;
        let mut data = SliceData::default();
        data.set_grid(88_200, 4);
        data.settings_mut(1).unwrap().gain = 1.5;
        let blob = module.file.custom_data.clone().unwrap();
        module.file.custom_data = Some(data.write_into(&blob));
    }
    rig.app.song_edited(SongEdit::Final, 0);
    rig.frame(vec![]);
    rig.frame(vec![]);
    let load = Id::new(("rack", CHANNEL))
        .with(("module panel", SLICER))
        .with(LOAD);
    let on_card = rig
        .ctx
        .read_response(load)
        .expect("LOAD SAMPLE")
        .rect
        .center();
    let file = Path::new(crate::content::ROOT).join("Loops/Dust Break 84.wav");
    crate::ui::file_drag::start(&rig.ctx, &file, "Dust Break 84");
    rig.frame(vec![egui::Event::PointerMoved(on_card)]);
    join_workers();
    rig.frame(vec![]);
    rig.frame(vec![]);
    let module = slicer(&rig);
    assert!(loop_of(&rig).is_some());
    assert_eq!(
        SliceData::read(module.file.custom_data.as_deref().unwrap()),
        SliceData::default()
    );
    assert_eq!((module.params[1], module.params[3]), (default_pitch, 0.0));
    let sens = sens_of(&rig).unwrap();
    assert_eq!(
        f32::from_le_bytes(sens[..4].try_into().unwrap()),
        0.5,
        "the Sensitivity stays"
    );
}

// ---- the Sampler ----

/// A part of the Sampler's window.
fn in_window(part: &str) -> Id {
    Id::new(("rack", CHANNEL))
        .with(("module panel", SLICER))
        .with(2)
        .with(part)
}

/// [`with_slicer`] with a Sampler instead, and a loop dropped on its window.
fn with_loaded_sampler() -> Rig {
    use crate::ui::views::preset_picker::join_workers;
    let mut rig = Rig::with_synth();
    rig.screen = vec2(1170.0, 2300.0);
    rig.app.files.factory = crate::content::factory();
    rig.app
        .add_bare_channel(ChannelKind::Synth(SynthKind::Sampler), 0);
    rig.open_rack(CHANNEL);
    rig.slide_rack();
    rig.frame(vec![]);
    let window = rig.ctx.read_response(in_window("load"));
    let on_card = window.expect("LOAD A SOUND").rect.center();
    let file = Path::new(crate::content::ROOT).join("Loops/Dust Break 84.wav");
    crate::ui::file_drag::start(&rig.ctx, &file, "Dust Break 84");
    rig.frame(vec![egui::Event::PointerMoved(on_card)]);
    join_workers();
    (0..3).for_each(|_| rig.frame(vec![]));
    rig.take();
    rig
}

fn press(at: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

/// `LOAD A SOUND` opens the picker, and a sound that is dropped on the window plays: the rebuilt engine sounds on a key.
#[test]
fn the_sampler_loads_a_sound_from_its_window() {
    let mut rig = with_loaded_sampler();
    assert_eq!(
        loop_of(&rig),
        Some(app_path("Built-in/Loops/Dust Break 84.wav"))
    );
    assert!(sounds(&rig, &rig.app.song, 60));
    rig.click_id(in_window("load again"));
    assert_eq!(rig.overlays(), [Overlay::Rack(CHANNEL), loop_picker()]);
}

/// The START flag follows the finger, live, and stays before END.
#[test]
fn a_flag_of_the_sampler_follows_the_finger() {
    use honeydew_audio::sampler as s;
    let mut rig = with_loaded_sampler();
    let field = rig.ctx.read_response(in_window("rail")).unwrap().rect;
    let at = |x: f32| pos2(field.left() + x * field.width(), field.center().y);
    rig.frame(vec![
        egui::Event::PointerMoved(at(0.005)),
        press(at(0.005), true),
    ]);
    for x in [0.1, 0.2, 0.25] {
        rig.frame(vec![egui::Event::PointerMoved(at(x))]);
    }
    let start = slicer(&rig).params[s::START];
    assert!((start - 0.25).abs() < 0.01, "{start}");
    rig.frame(vec![egui::Event::PointerMoved(at(1.0))]);
    rig.frame(vec![press(at(1.0), false)]);
    let p = &slicer(&rig).params;
    assert!(p[s::START] < p[s::END] && p[s::END] == 1.0);
    assert!(sounds(&rig, &rig.app.song, 60));
}

/// A double tap on the sound comes close to where it was, the next one shows all of it again, and neither moves POSITION.
#[test]
fn a_double_tap_on_the_sampler_comes_close_and_goes_back() {
    use honeydew_audio::sampler as s;
    let mut rig = with_loaded_sampler();
    let module = rig.app.song.channels[CHANNEL].rack.get_mut(SLICER).unwrap();
    module.params[s::MODE] = s::place(s::GRAINS, s::MODES.len());
    module.params[s::G_POSITION] = 0.3;
    rig.app.song_edited(SongEdit::Final, 0);
    // Long enough that the next tap is one of its own, and the way there is done.
    let rest = |rig: &mut Rig| (0..60).for_each(|_| rig.frame(vec![]));
    rest(&mut rig);
    let field = rig.ctx.read_response(in_window("sound")).unwrap().rect;
    let at = |x: f32| pos2(field.left() + x * field.width(), field.center().y);
    let place = |rig: &Rig| slicer(rig).params[s::G_POSITION];
    let twice = |rig: &mut Rig, x: f32| {
        for _ in 0..2 {
            rig.frame(vec![egui::Event::PointerMoved(at(x)), press(at(x), true)]);
            rig.frame(vec![press(at(x), false)]);
        }
        rest(rig);
    };
    let tapped = |rig: &mut Rig, x: f32| {
        rig.click(at(x));
        rest(rig);
        place(rig)
    };
    twice(&mut rig, 0.7);
    assert!((place(&rig) - 0.3).abs() < 1e-6, "{}", place(&rig));
    let (left, middle) = (tapped(&mut rig, 0.1), tapped(&mut rig, 0.5));
    assert!((middle - 0.7).abs() < 0.02, "{middle}");
    assert!(left > 0.45 && left < middle, "{left}");
    twice(&mut rig, 0.5);
    let out = tapped(&mut rig, 0.1);
    assert!((out - 0.1).abs() < 0.02, "{out}");
}

/// Cut into slices, a tap on the sound chooses the slice there and plays its key; its knobs then turn that slice alone.
#[test]
fn a_tap_on_a_slice_of_the_sampler_plays_it() {
    use honeydew_audio::sampler as s;
    let mut rig = with_loaded_sampler();
    let module = rig.app.song.channels[CHANNEL].rack.get_mut(SLICER).unwrap();
    module.params[s::SLICE] = 1.0;
    let mut data = crate::audio_engine::slicer::module_data(module);
    data.set_grid(100_000, 4);
    let blob = data.write_into(module.file.custom_data.as_deref().unwrap());
    module.file.custom_data = Some(blob);
    rig.app.song_edited(SongEdit::Final, 0);
    (0..3).for_each(|_| rig.frame(vec![]));
    rig.take();
    let field = rig.ctx.read_response(in_window("sound")).unwrap().rect;
    // Inside the first slice: before the first of the markers behind it, and away from the edge.
    rig.click(pos2(field.left() + 0.06 * field.width(), field.center().y));
    rig.frame(vec![]);
    let sent = rig.take();
    let notes: Vec<_> = sent.iter().filter(|c| c.contains("NoteOn")).collect();
    assert_eq!(notes.len(), 1, "{sent:?}");
    assert!(notes[0].contains("60"), "{sent:?}");
}

/// On SLICE a double tap on the sound comes close to that slice; up in the rail it makes a needle where none is, and takes
/// the one away that it hits.
#[test]
fn double_taps_on_the_slices_come_close_and_make_and_take_needles() {
    use honeydew_audio::sampler as s;
    let mut rig = with_loaded_sampler();
    let module = rig.app.song.channels[CHANNEL].rack.get_mut(SLICER).unwrap();
    module.params[s::SLICE] = 1.0;
    let keys = crate::sample_cache::SampleCache::referenced(&rig.app.song);
    let found = keys.iter().find_map(|k| rig.app.audio.samples.get(k));
    let frames = found.unwrap().frames();
    let module = rig.app.song.channels[CHANNEL].rack.get_mut(SLICER).unwrap();
    let mut data = crate::audio_engine::slicer::module_data(module);
    data.set_grid(frames, 4);
    let blob = data.write_into(module.file.custom_data.as_deref().unwrap());
    module.file.custom_data = Some(blob);
    rig.app.song_edited(SongEdit::Final, 0);
    let rest = |rig: &mut Rig| (0..60).for_each(|_| rig.frame(vec![]));
    rest(&mut rig);
    let page = place_of(&rig, "SLICE");
    rig.click(page);
    rest(&mut rig);
    let rail = rig.ctx.read_response(in_window("rail")).unwrap().rect;
    let sound = rig.ctx.read_response(in_window("sound")).unwrap().rect;
    let twice = |rig: &mut Rig, at: egui::Pos2| {
        for _ in 0..2 {
            rig.frame(vec![egui::Event::PointerMoved(at), press(at, true)]);
            rig.frame(vec![press(at, false)]);
        }
        rest(rig);
    };
    let markers = |rig: &Rig| {
        let data = crate::audio_engine::slicer::module_data(slicer(rig));
        data.markers.clone()
    };
    let x = |share: f32| sound.left() + share * sound.width();
    twice(&mut rig, pos2(x(0.4), rail.center().y));
    assert_eq!(markers(&rig).len(), 5);
    twice(&mut rig, pos2(x(0.4), rail.center().y));
    assert_eq!(markers(&rig).len(), 4);
    // On the sound no new needle, but the second quarter fills most of the window.
    twice(&mut rig, pos2(x(0.4), sound.center().y));
    assert_eq!(markers(&rig).len(), 4);
    twice(&mut rig, pos2(x(0.5), rail.center().y));
    assert_eq!(markers(&rig).len(), 5);
    let cut = markers(&rig)[2] as f32 / frames as f32;
    assert!((cut - 0.375).abs() < 0.02, "{cut}");
}

/// The arrow beside the name goes on to the next sound of the folder, which then plays.
#[test]
fn the_samplers_arrow_goes_to_the_next_sound() {
    use crate::ui::views::preset_picker::join_workers;
    let mut rig = with_loaded_sampler();
    let first = loop_of(&rig);
    rig.click_id(in_window("sound after"));
    (0..2).for_each(|_| rig.frame(vec![]));
    join_workers();
    (0..4).for_each(|_| rig.frame(vec![]));
    let next = loop_of(&rig);
    assert!(next.is_some() && next != first, "{next:?}");
    assert!(sounds(&rig, &rig.app.song, 60));
    rig.click_id(in_window("sound before"));
    (0..2).for_each(|_| rig.frame(vec![]));
    join_workers();
    (0..4).for_each(|_| rig.frame(vec![]));
    assert_eq!(loop_of(&rig), first);
}

/// A song that is closed without a save has the Sampler's sound again at the next start, however it came in: picked in
/// the browser, dropped on the window or caught with CAPTURE; also when its rack is open at the start.
#[test]
fn the_samplers_sound_outlives_a_close_without_a_save() {
    use crate::project_files::content::tests::{Temp, put};
    let user = Temp::new("sampler-close");
    let mine = user.0.join("My Samples/Mine.wav");
    let wave: Vec<f32> = (0..48_000).map(|t| 0.5 * (t as f32 * 0.05).sin()).collect();
    put(
        &mine,
        &honeydew_audio::wav_writer::float32_wav(48_000, &[wave]),
    );
    let mut rig = with_loaded_sampler();
    rig.app.files = crate::project_files::ProjectFiles::on_disk(&user.0);
    rig.app.files.factory = crate::content::factory();
    let on_card = rig
        .ctx
        .read_response(in_window("sound"))
        .unwrap()
        .rect
        .center();
    crate::ui::file_drag::start(&rig.ctx, &mine, "Mine");
    rig.frame(vec![egui::Event::PointerMoved(on_card)]);
    crate::ui::views::preset_picker::join_workers();
    (0..3).for_each(|_| rig.frame(vec![]));
    let had = loop_of(&rig).expect("dropped");
    assert_eq!(
        had,
        ContentPath::Shorthand {
            root: ContentRoot::User,
            relative: "My Samples/Mine.wav".into()
        }
    );
    let screen = rig.app.settings.last_screen.clone();
    rig.app.exit();
    let mut next = Rig::new();
    next.screen = rig.screen;
    next.app.files = crate::project_files::ProjectFiles::on_disk(&user.0);
    next.app.files.factory = crate::content::factory();
    next.app.settings.last_screen = screen;
    let ctx = next.ctx.clone();
    next.app.restore_last_song(&ctx);
    assert_eq!(next.overlays(), [Overlay::Rack(CHANNEL)]);
    for k in 0..30 {
        assert_eq!(loop_of(&next), Some(had.clone()), "frame {k}");
        next.frame(vec![]);
    }
    assert!(sounds(&next, &next.app.song, 60));
}

/// The pages under FORM, and what they show: GRAINS has GRAIN and TONE and its key HITS, SPECTRAL has SPACE. The point of an
/// envelope is pulled in its window.
#[test]
fn the_samplers_pages_under_form_are_a_tap_away() {
    use honeydew_audio::sampler as s;
    let mut rig = with_loaded_sampler();
    let rest = |rig: &mut Rig| (0..30).for_each(|_| rig.frame(vec![]));
    let tap = |rig: &mut Rig, word: &str| {
        let at = place_of(rig, word);
        rig.click(at);
        rest(rig);
    };
    let play_as = |rig: &mut Rig, mode: usize| {
        let module = rig.app.song.channels[CHANNEL].rack.get_mut(SLICER).unwrap();
        module.params[s::MODE] = s::place(mode, s::MODES.len());
        rig.app.song_edited(SongEdit::Final, 0);
        rest(rig);
    };
    play_as(&mut rig, s::GRAINS);
    // A new one leaves no gaps; on the beat there is a number of them.
    assert!(rig.painted("OVERLAP") && !rig.painted("ENHANCE"));
    tap(&mut rig, "TO BEAT");
    assert!(!rig.painted("OVERLAP") && rig.painted("FREEZE"));
    tap(&mut rig, "FORM");
    assert!(rig.painted("JITTER") && !rig.painted("FREEZE"));
    tap(&mut rig, "TONE");
    assert!(rig.painted("SWARM") && rig.painted("SCALE") && !rig.painted("JITTER"));
    tap(&mut rig, "HITS");
    assert_eq!(slicer(&rig).params[s::G_HITS], 1.0);
    assert!(sounds(&rig, &rig.app.song, 60));
    play_as(&mut rig, s::SPECTRAL);
    tap(&mut rig, "SPACE");
    assert!(rig.painted("LIFE") && rig.painted("LOW / HIGH"));
    assert!(sounds(&rig, &rig.app.song, 60));
    // The end of the attack is pulled to the right: it takes longer.
    tap(&mut rig, "VOL ENV");
    assert!(rig.painted("UP") && !rig.painted("Dust Break 84"));
    let was = slicer(&rig).params[s::ATTACK];
    let id = Id::new(("rack", CHANNEL))
        .with(("module panel", SLICER))
        .with(2)
        .with(("envelope", false));
    let r = rig.ctx.read_response(id).expect("the envelope").rect;
    let top = (0..40).map(|k| pos2(r.left() + 6.0 + k as f32 * 4.0, r.top() + 0.18 * r.height()));
    for from in top {
        rig.frame(vec![egui::Event::PointerMoved(from), press(from, true)]);
        for k in 1..6 {
            let to = from + vec2(12.0 * k as f32, 0.0);
            rig.frame(vec![egui::Event::PointerMoved(to)]);
        }
        rig.frame(vec![press(from + vec2(60.0, 0.0), false)]);
        rest(&mut rig);
        if slicer(&rig).params[s::ATTACK] > was {
            return;
        }
    }
    panic!("the attack stays at {was}");
}
