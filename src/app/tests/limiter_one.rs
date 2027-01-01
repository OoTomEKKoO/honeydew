//! Limiter One worked by a finger in the whole app.
use super::audio_tools::picture;
use super::pictures::{rig, song};
use super::*;
use honeydew_audio::limiter_one as l;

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

#[test]
fn a_finger_works_limiter_one() {
    let mut rig = rig();
    song(&mut rig);
    rig.app.settings.rack_half_open = false;
    let rack = &mut rig.app.song.channels[2].rack;
    rack.modules.truncate(1);
    let _ = rack.add(l::LIMITER);
    rig.app.song_edited(SongEdit::Final, 0);
    rig.app.navigate(Nav::Toggle(Overlay::Rack(2)));
    for _ in 0..40 {
        rig.frame(vec![]);
    }
    tap(&mut rig, "Limiter One");
    picture(&mut rig, "app_limiter_one");
    let params = |rig: &Rig| rig.app.song.channels[2].rack.modules[1].params.clone();
    tap(&mut rig, "MAX");
    assert_eq!(l::target(params(&rig)[l::TARGET]), l::MAX);
    assert_eq!(params(&rig)[l::AUTO], 1.0);
    // A hand on LOUD takes it from AUTO.
    let knob = at(&rig, "LOUD") + egui::vec2(0.0, 30.0);
    rig.frame(vec![egui::Event::PointerMoved(knob), press(knob, true)]);
    for k in 1..=10 {
        let p = knob - egui::vec2(0.0, 6.0 * k as f32);
        rig.frame(vec![egui::Event::PointerMoved(p)]);
    }
    rig.frame(vec![press(knob - egui::vec2(0.0, 60.0), false)]);
    rig.frame(vec![]);
    assert!(params(&rig)[l::LOUD] > l::DEFAULTS[l::LOUD]);
    assert_eq!(params(&rig)[l::AUTO], 0.0);
    picture(&mut rig, "app_limiter_one_hand");
    tap(&mut rig, "AUTO");
    assert_eq!(params(&rig)[l::AUTO], 1.0);
}
