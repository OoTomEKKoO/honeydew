//! Sting's steps worked by a finger in the whole app, as on the phone: in the rack, which scrolls under the same finger.
use super::pictures::{rig, song};
use super::*;
use honeydew_audio::sting as s;

fn press(at: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

fn text_at(r: &Rig, text: &str) -> egui::Pos2 {
    let found = r.out.shapes.iter().rev().find_map(|s| match &s.shape {
        egui::Shape::Text(t) if t.galley.text() == text => Some(t.visual_bounding_rect().center()),
        _ => None,
    });
    found.unwrap_or_else(|| panic!("{text} is not drawn"))
}

/// A finger goes down at `from`, rests `still` frames, and moves by `by`, with the events Android sends for it.
fn swipe(r: &mut Rig, from: egui::Pos2, by: egui::Vec2, still: usize) {
    use egui::TouchPhase::{End, Move, Start};
    let touch = |phase, pos| egui::Event::Touch {
        device_id: egui::TouchDeviceId(0),
        id: egui::TouchId(1),
        phase,
        pos,
        force: None,
    };
    let moved = egui::Event::PointerMoved;
    r.frame(vec![touch(Start, from), moved(from), press(from, true)]);
    (0..still).for_each(|_| r.frame(vec![]));
    for k in 1..=10 {
        let p = from + by * k as f32 / 10.0;
        r.frame(vec![touch(Move, p), moved(p)]);
    }
    let to = from + by;
    r.frame(vec![
        touch(End, to),
        press(to, false),
        egui::Event::PointerGone,
    ]);
    (0..8).for_each(|_| r.frame(vec![]));
}

/// A note is moved up and down and drawn longer, at once and after the finger has rested, and the rack stays where it is.
#[test]
fn a_finger_moves_a_note_and_draws_it_longer() {
    for still in [0, 12] {
        let mut r = rig();
        song(&mut r);
        let rack = &mut r.app.song.channels[2].rack;
        let at = crate::ui::modules_browser::InsertAt::Above(rack.modules[0].instance_id);
        crate::ui::rack::insert(rack, s::STING, at);
        r.app.navigate(Nav::Open(Overlay::Rack(2)));
        (0..30).for_each(|_| r.frame(vec![]));
        let now = |r: &Rig| s::read_pattern(&r.app.song.channels[2].rack.modules[0].params, 0);
        let (before, keys) = (now(&r), text_at(&r, "NOTE"));
        // The sixth step, an F with nothing beside it: see `b6_sting.png`.
        assert!(before[5].on && !before[4].on);
        let (scale, u) = (text_at(&r, "ROLL").x / 695.0, r.screen.x / 860.0);
        assert!((scale - u).abs() < 0.05, "{scale} {u}");
        let note = egui::pos2(335.0 * u, keys.y - 122.0 * u);

        swipe(&mut r, note, egui::vec2(0.0, -90.0 * u), still);
        let up = now(&r);
        assert!(
            up[5].on && up[5].degree > before[5].degree,
            "{still}: {up:?}"
        );
        let rows = text_at(&r, "NOTE");
        assert!((rows.y - keys.y).abs() < 1.0, "the rack moved");

        swipe(&mut r, note, egui::vec2(96.0 * u, 0.0), still);
        let long = now(&r);
        assert!(
            long[5].tie && long[6].tie && long[7].on,
            "{still}: {long:?}"
        );
        super::audio_tools::picture(&mut r, "sting_long_note");
    }
}
