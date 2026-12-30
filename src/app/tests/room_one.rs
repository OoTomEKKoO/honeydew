//! ROOM ONE worked by a finger in the whole app: its pages, its lists of pictures, and the grips of its window.
use super::audio_tools::{picture, picture_held};
use super::pictures::{rig, silver, song};
use super::*;
use honeydew_audio::room_one as r;

fn press(at: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

/// Where `text` stands, the last one drawn of it (a list lies over the card).
fn at(rig: &Rig, text: &str) -> egui::Pos2 {
    let found = rig.out.shapes.iter().rev().find_map(|s| match &s.shape {
        egui::Shape::Text(t) if t.galley.text() == text => Some(t.visual_bounding_rect().center()),
        _ => None,
    });
    found.unwrap_or_else(|| panic!("{text} is not drawn"))
}

fn tap(rig: &mut Rig, text: &str) {
    let p = at(rig, text);
    rig.frame(vec![egui::Event::PointerMoved(p), press(p, true)]);
    rig.frame(vec![press(p, false)]);
    for _ in 0..14 {
        rig.frame(vec![]);
    }
}

fn drag(rig: &mut Rig, from: egui::Pos2, by: f32) {
    rig.frame(vec![egui::Event::PointerMoved(from), press(from, true)]);
    for k in 1..=10 {
        let p = from + egui::vec2(by * k as f32 / 10.0, 0.0);
        rig.frame(vec![egui::Event::PointerMoved(p)]);
    }
    rig.frame(vec![press(from + egui::vec2(by, 0.0), false)]);
    rig.frame(vec![]);
}

fn param(rig: &Rig, i: usize) -> f32 {
    rig.app.song.channels[2].rack.modules[1].params[i]
}

/// A song whose Wavetable Osc goes through Room One, and the rack on it.
fn with_room_one() -> Rig {
    let mut rig = rig();
    song(&mut rig);
    rig.app.settings.rack_half_open = false;
    let rack = &mut rig.app.song.channels[2].rack;
    rack.modules.truncate(1);
    let _ = rack.add(r::ROOM_ONE);
    rig.app.song_edited(SongEdit::Final, 0);
    rig.app.navigate(Nav::Toggle(Overlay::Rack(2)));
    for _ in 0..40 {
        rig.frame(vec![]);
    }
    rig
}

#[test]
fn a_finger_works_room_one() {
    let mut rig = with_room_one();
    tap(&mut rig, "Room One");
    picture(&mut rig, "app_room_echo");

    tap(&mut rig, "LOOP FX");
    tap(&mut rig, "FX 1");
    picture_held(&mut rig, "app_room_effects");
    tap(&mut rig, "STUTTER");
    assert_eq!(r::step(param(&rig, r::FX_1), r::EFFECTS.len()), r::STUTTER);
    let knobs: Vec<f32> = (0..3)
        .map(|k| param(&rig, r::FX_1 + r::KNOBS + k))
        .collect();
    assert_eq!(
        knobs,
        r::start(r::STUTTER),
        "its knobs stand where it is heard"
    );
    // Its own knobs are there, and the first row of keys is its.
    let _ = at(&rig, "COUNT");
    tap(&mut rig, "ROOM");
    tap(&mut rig, "KIND");
    picture_held(&mut rig, "app_room_kinds");
    tap(&mut rig, "SPRING");
    assert_eq!(r::step(param(&rig, r::KIND), r::KINDS.len()), r::SPRING);

    // The grip of the room, then TIME's.
    let module = &mut rig.app.song.channels[2].rack.modules[1];
    (module.params[r::TIME], module.params[r::LENGTH]) = (8.0 / 13.0, 0.5);
    rig.frame(vec![]);
    let (l, one, two) = (param(&rig, r::LENGTH), at(&rig, "1"), at(&rig, "2"));
    let beat = (two.x - one.x) / 4.0;
    let long = r::secs(r::SPRING, 0.5) * rig.app.song.tempo_bpm as f32 / 60.0;
    let grip = egui::pos2(one.x + long.min(7.76) * beat, one.y);
    drag(&mut rig, grip, -0.8 * beat);
    assert!(
        param(&rig, r::LENGTH) < l,
        "{l} -> {}",
        param(&rig, r::LENGTH)
    );
    let grip = egui::pos2(one.x + beat, one.y);
    drag(&mut rig, grip, -0.5 * beat);
    assert_eq!(r::beats(param(&rig, r::TIME)), 0.5);
}

#[test]
fn room_one_on_light_metal_is_a_picture() {
    let mut rig = with_room_one();
    silver(&mut rig);
    tap(&mut rig, "Room One");
    tap(&mut rig, "ROOM");
    picture(&mut rig, "app_room_light");
}
