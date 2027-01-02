//! Sounds are added in the drum editor while its steps stay in reach (owner, 1.1.): the browser its `+` opens leaves the
//! editor live over it.
use super::pictures::{rig, song};
use super::*;
use eframe::egui::{Pos2, vec2};
use std::path::Path;

fn frames(rig: &mut Rig, n: usize) {
    (0..n).for_each(|_| rig.frame(vec![]));
}

/// A tap with a frame between its press and its lift, as a finger's.
fn tap(rig: &mut Rig, at: Pos2) {
    let press = |pressed| egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    rig.frame(vec![egui::Event::PointerMoved(at), press(true)]);
    rig.frame(vec![press(false)]);
    frames(rig, 4);
}

fn sounds(rig: &Rig) -> Vec<String> {
    let kit = rig.app.song.channels[1].drum_kit.as_ref().unwrap();
    kit.slots.iter().map(|s| s.name.clone()).collect()
}

fn hits(rig: &Rig, row: usize) -> usize {
    let clip = &rig.app.song.channels[1].lanes[0].clips[0];
    (clip.events.iter())
        .filter(|e| matches!(e, crate::song::Event::Drum { pad, .. } if usize::from(*pad) == row))
        .count()
}

/// Two sounds in `My Samples`, and the drum editor open.
fn drums() -> Rig {
    let mut rig = rig();
    song(&mut rig);
    for (n, name) in ["Alpha", "Beta"].iter().enumerate() {
        let tone: Vec<i16> = (0..4410).map(|i| ((i * (n + 7)) % 9000) as i16).collect();
        let path = format!("My Samples/{name}.wav");
        let wav = crate::sample_cache::tests::wav(&tone);
        rig.app.files.keep_user_file(Path::new(&path), wav);
    }
    rig.app.selected_channel = 1;
    rig.app.navigate(Nav::Edit(1));
    frames(&mut rig, 30);
    rig
}

/// Turns the wheel over the steps.
fn wheel(rig: &mut Rig, by: f32) {
    let at = step(rig, 1, 4);
    let scroll = egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: vec2(0.0, by),
        modifiers: egui::Modifiers::NONE,
    };
    rig.frame(vec![egui::Event::PointerMoved(at), scroll]);
    frames(rig, 30);
}

fn plus(rig: &mut Rig) {
    let at = rig
        .app
        .slots
        .drum_editor
        .step
        .add_rect()
        .expect("the editor");
    tap(rig, at.left_center() + vec2(20.0, 0.0));
    let open = Overlay::SamplePicker {
        channel: 1,
        pad: None,
    };
    assert_eq!(rig.overlays(), [open]);
    frames(rig, 30);
}

fn text_at(rig: &Rig, text: &str) -> Pos2 {
    let found = rig.out.shapes.iter().rev().find_map(|s| match &s.shape {
        egui::Shape::Text(t) if t.galley.text().eq_ignore_ascii_case(text) => {
            Some(t.visual_bounding_rect().center())
        }
        _ => None,
    });
    found.unwrap_or_else(|| panic!("{text:?} not painted"))
}

fn sound(rig: &mut Rig, name: &str) {
    let at = text_at(rig, name);
    tap(rig, at);
    for _ in 0..400 {
        if !rig.app.slots.sample_picker.loading() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
        rig.frame(vec![]);
    }
    frames(rig, 4);
}

fn step(rig: &Rig, row: usize, step: usize) -> Pos2 {
    let cell = rig.app.slots.drum_editor.step.cell_rect(row, step);
    cell.expect("the editor").center()
}

/// `+`, a sound, its steps, `+` again, another sound, its steps: all with the browser open.
#[test]
fn drums_are_added_one_after_another_while_their_steps_are_set() {
    let mut rig = drums();
    let had = sounds(&rig).len();
    wheel(&mut rig, -4000.0);
    plus(&mut rig);
    assert!(rig.painted("for a new drum"));
    let at = text_at(&rig, "MY SAMPLES");
    tap(&mut rig, at);
    sound(&mut rig, "Alpha");
    assert_eq!(sounds(&rig)[had..], ["Alpha"]);
    picture_of(&mut rig, "drums_add_alpha");
    assert!(rig.painted("for Alpha"), "what the next pick is for");
    let open = [Overlay::SamplePicker {
        channel: 1,
        pad: Some(had as u8),
    }];
    // The new row stands over the browser, and its steps and those of the others are set as ever.
    for (row, at) in [(had, 1), (had, 4), (had - 1, 2)] {
        let was = hits(&rig, row);
        let at = step(&rig, row, at);
        tap(&mut rig, at);
        assert_eq!(hits(&rig, row), was + 1, "row {row}");
        assert_eq!(rig.overlays(), open, "the browser stays");
    }
    // The next pick still is for the drum that was added, whatever row was tapped last.
    sound(&mut rig, "Beta");
    assert_eq!(sounds(&rig)[had..], ["Beta"]);
    sound(&mut rig, "Alpha");
    assert_eq!(sounds(&rig)[had..], ["Alpha"]);
    // `+` beside the open browser: the folder stays open, and the next sound is another drum.
    plus(&mut rig);
    assert!(rig.painted("for a new drum"));
    sound(&mut rig, "Beta");
    assert_eq!(sounds(&rig)[had..], ["Alpha", "Beta"]);
    assert!(!rig.painted("Tap a sound to hear it"));
    picture_of(&mut rig, "drums_add_beta");
    let at = step(&rig, had + 1, 3);
    tap(&mut rig, at);
    assert_eq!((hits(&rig, had), hits(&rig, had + 1)), (2, 1));
    // A tap outside both closes it, and the rows that were scrolled out from under it come back.
    let low = rig.app.slots.drum_editor.step.row_band().unwrap().0;
    let song = Pos2::new(600.0 / 2.0, 90.0);
    tap(&mut rig, song);
    assert_eq!(rig.overlays(), []);
    frames(&mut rig, 60);
    let back = rig.app.slots.drum_editor.step.row_band().unwrap().0;
    assert!(back > low + 50.0, "{low} {back}");
}

/// The editor's handle is pulled up and down while the browser stands over its lower rows (owner, 2.1.).
#[test]
fn the_editor_behind_the_browser_goes_with_its_handle() {
    let mut rig = drums();
    wheel(&mut rig, -4000.0);
    plus(&mut rig);
    let open = rig.overlays();
    let press = |pressed, pos| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    let rim = |rig: &Rig| {
        let r = rig.ctx.read_response(egui::Id::new("editor_rim"));
        r.expect("the handle").interact_rect
    };
    for by in [90.0_f32, -160.0] {
        let was = rim(&rig);
        // Also at its very top, over the editor itself.
        let from = was.center_top() + vec2(0.0, 3.0);
        rig.frame(vec![egui::Event::PointerMoved(from)]);
        rig.frame(vec![press(true, from)]);
        for n in 1..=10 {
            let at = from + vec2(0.0, by * n as f32 / 10.0);
            rig.frame(vec![egui::Event::PointerMoved(at)]);
        }
        frames(&mut rig, 3);
        rig.frame(vec![press(false, from + vec2(0.0, by))]);
        frames(&mut rig, 40);
        let now = rim(&rig).top() - was.top();
        assert!(now * by > 0.0 && now.abs() > 40.0, "{by}: {now}");
        assert_eq!(rig.overlays(), open, "the browser stays");
    }
}

/// A row that goes while the browser is open takes its place as what the pick is for with it.
#[test]
fn a_drum_that_went_is_not_what_the_next_sound_is_for() {
    let mut rig = drums();
    wheel(&mut rig, -4000.0);
    plus(&mut rig);
    let at = text_at(&rig, "MY SAMPLES");
    tap(&mut rig, at);
    sound(&mut rig, "Alpha");
    let row = sounds(&rig).len() - 1;
    let pad = |rig: &Rig| match rig.overlays()[..] {
        [Overlay::SamplePicker { pad, .. }] => pad,
        _ => panic!("{:?}", rig.overlays()),
    };
    let kit = |rig: &mut Rig| rig.app.song.channels[1].drum_kit.take().unwrap();
    // A knob of it turned: it is the same drum.
    let mut now = kit(&mut rig);
    now.slots[row].name = "Mine".into();
    rig.app.song.channels[1].drum_kit = Some(now);
    frames(&mut rig, 3);
    assert_eq!(pad(&rig), Some(row as u8));
    // Another one went from over it.
    let mut now = kit(&mut rig);
    now.slots.remove(0);
    rig.app.song.channels[1].drum_kit = Some(now);
    frames(&mut rig, 3);
    assert_eq!(pad(&rig), Some(row as u8 - 1));
    let mut now = kit(&mut rig);
    now.slots.pop();
    rig.app.song.channels[1].drum_kit = Some(now);
    frames(&mut rig, 3);
    assert_eq!(pad(&rig), None);
}

/// One-shot and loop keep their places in front while the types are swiped.
#[test]
fn one_shot_and_loop_stay_in_front_of_the_types() {
    let mut rig = drums();
    wheel(&mut rig, -4000.0);
    plus(&mut rig);
    let ids = egui::Id::new("preset_picker");
    let place = |rig: &Rig, k: usize| {
        let chip = rig.ctx.read_response(ids.with(("chip", k)));
        chip.map(|r| r.rect)
    };
    let (shot, kick) = (place(&rig, 0).unwrap(), place(&rig, 2).unwrap());
    assert!(text_at(&rig, "ONE-SHOT").x < text_at(&rig, "LOOP").x);
    assert!(text_at(&rig, "LOOP").x < kick.left());
    let press = |pressed, pos| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    let from = kick.center() + vec2(200.0, 0.0);
    rig.frame(vec![egui::Event::PointerMoved(from), press(true, from)]);
    for n in 1..=10 {
        let at = from - vec2(18.0 * n as f32, 0.0);
        rig.frame(vec![egui::Event::PointerMoved(at)]);
    }
    rig.frame(vec![press(false, from - vec2(180.0, 0.0))]);
    frames(&mut rig, 40);
    assert_eq!(place(&rig, 0), Some(shot));
    assert!(place(&rig, 2).is_none_or(|r| r.left() < kick.left() || r.width() < kick.width()));
    tap(&mut rig, shot.center());
    assert!(rig.painted("Alpha"), "no name says loop: a one-shot");
    tap(&mut rig, shot.center());
    let at = place(&rig, 1).unwrap().center();
    tap(&mut rig, at);
    assert!(!rig.painted("Alpha"));
}

fn picture_of(rig: &mut Rig, name: &str) {
    super::audio_tools::picture(rig, name);
}
