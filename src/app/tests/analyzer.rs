//! The Analyzer worked by a finger in the whole app: its pages, its ≡ menu, and the window that is pulled out of it.
use super::audio_tools::picture_held;
use super::pictures::{rig, song};
use super::*;
use crate::ui::pinned;
use honeydew_audio::analyzer as a;
use honeydew_audio::device::{ModuleKey, ModuleMeter};

const TRACK: usize = 2;

fn press(at: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

fn at(rig: &Rig, text: &str) -> egui::Pos2 {
    let found = rig.out.shapes.iter().rev().find_map(|s| match &s.shape {
        egui::Shape::Text(t) if t.galley.text() == text => Some(t.visual_bounding_rect().center()),
        _ => None,
    });
    found.unwrap_or_else(|| panic!("{text} is not drawn"))
}

fn tap_at(rig: &mut Rig, p: egui::Pos2) {
    rig.frame(vec![egui::Event::PointerMoved(p), press(p, true)]);
    rig.frame(vec![press(p, false)]);
    for _ in 0..14 {
        rig.frame(vec![]);
    }
}

fn tap(rig: &mut Rig, text: &str) {
    let p = at(rig, text);
    tap_at(rig, p);
}

fn drag(rig: &mut Rig, from: egui::Pos2, by: egui::Vec2) {
    rig.frame(vec![egui::Event::PointerMoved(from), press(from, true)]);
    for k in 1..=10 {
        rig.frame(vec![egui::Event::PointerMoved(from + by * k as f32 / 10.0)]);
    }
    rig.frame(vec![press(from + by, false)]);
    rig.frame(vec![]);
}

fn params(rig: &Rig) -> Vec<f32> {
    let rack = &rig.app.song.channels[TRACK].rack;
    rack.modules.last().unwrap().params.clone()
}

/// What an Analyzer with `params` says of a few seconds of a saw.
fn heard(params: &[f32], instance_id: i32) -> ModuleMeter {
    let mut effect = honeydew_audio::AudioEffect::new(a::ANALYZER, 48_000.0).unwrap();
    for (k, v) in params.iter().enumerate() {
        effect.set_parameter(k, *v).unwrap();
    }
    for block in 0..200 {
        honeydew_audio::filter::view::look();
        let saw = |t: usize| ((block * 800 + t) as f32 * 110.0 / 48_000.0).fract();
        let mut left: Vec<f32> = (0..800).map(|t| 0.5 * saw(t) - 0.25).collect();
        let mut right: Vec<f32> = left.iter().map(|v| 0.7 * v).collect();
        let context = honeydew_audio::ProcessContext {
            sample_rate: 48_000.0,
            tempo_bpm: 120.0,
            start_beat: block as f64 / 30.0,
            playing: true,
        };
        effect.process(&mut left, &mut right, context).unwrap();
    }
    ModuleMeter {
        key: ModuleKey {
            channel: TRACK,
            instance_id,
        },
        value: Default::default(),
        analysis: effect.analysis().to_vec(),
    }
}

#[test]
fn a_finger_works_the_analyzer_and_pulls_its_window_out() {
    let mut rig = rig();
    song(&mut rig);
    rig.app.settings.rack_half_open = false;
    let rack = &mut rig.app.song.channels[TRACK].rack;
    rack.modules.truncate(1);
    let instance_id = rack.add(a::ANALYZER);
    rig.app.song_edited(SongEdit::Final, 0);
    rig.app.navigate(Nav::Toggle(Overlay::Rack(TRACK)));
    (0..40).for_each(|_| rig.frame(vec![]));
    tap(&mut rig, "Analyzer");
    rig.rec.0.borrow_mut().meters = vec![heard(&params(&rig), instance_id)];
    // The audio runs from the first tap on.
    (0..6).for_each(|_| rig.frame(vec![]));
    picture_held(&mut rig, "app_analyzer");

    // A page is a tap, and no edit: there is no step to take back.
    for page in [a::PHASE, a::SCOPE, a::LEVEL, a::STEREO, a::SPECTRUM] {
        tap(&mut rig, a::PAGES[page]);
        assert_eq!(a::item(params(&rig)[a::PAGE], 5), page);
    }
    tap(&mut rig, "PEAKS");
    assert_eq!(a::item(params(&rig)[a::HOLD], 3), 2);

    // What is set once and left alone is in the card's ≡ menu.
    rig.click_id(super::rack_wiring::menu_button(TRACK, instance_id));
    (0..20).for_each(|_| rig.frame(vec![]));
    tap(&mut rig, "HERTZ");
    picture_held(&mut rig, "app_analyzer_menu");
    assert_eq!(params(&rig)[a::LINEAR], 1.0);
    tap(&mut rig, "OCTAVES");
    tap_at(&mut rig, egui::pos2(430.0, 300.0));

    // The pin stands at the window's upper right corner.
    let u = crate::metrics::Metrics::new(&rig.ctx, rig.app.settings.ui_scale).u(1.0);
    let x = pinned::pin(&rig.ctx).expect("the pin");
    tap_at(&mut rig, x);
    let place = pinned::place(&rig.ctx).expect("its window is out");
    println!(
        "A {:?} {:?}",
        pinned::place(&rig.ctx),
        rig.ctx.content_rect()
    );
    picture_held(&mut rig, "app_analyzer_pinned");

    // It stays while the rack goes, and can be moved and drawn larger.
    rig.app.navigate(Nav::Toggle(Overlay::Rack(TRACK)));
    (0..30).for_each(|_| rig.frame(vec![]));
    drag(&mut rig, place.center(), egui::vec2(-60.0, 120.0));
    let moved = pinned::place(&rig.ctx).expect("still out");
    assert!(moved.min.y > place.min.y + 90.0, "{place:?} {moved:?}");
    assert!((moved.size() - place.size()).length() < 1.0);
    let corner = moved.right_bottom() - egui::vec2(4.0, 4.0);
    drag(&mut rig, corner, egui::vec2(30.0, 90.0));
    let larger = pinned::place(&rig.ctx).expect("still out");
    assert!(larger.height() > moved.height() + 60.0);
    assert!((larger.min - moved.min).length() < 1.0);
    picture_held(&mut rig, "app_analyzer_floating");

    // The X closes it whole.
    let x = egui::pos2(larger.right() - 0.81 * u, larger.top() + 0.81 * u);
    tap_at(&mut rig, x);
    assert_eq!(pinned::place(&rig.ctx), None);
}
