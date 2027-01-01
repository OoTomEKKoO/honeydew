use eframe::egui::{Event, PointerButton, Pos2, Rect, pos2, vec2};

use super::*;
use crate::panels::tests::Rig;

fn button(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    }
}

fn rig() -> Rig {
    let rect = Rect::from_min_size(pos2(10.0, 10.0), vec2(600.0, 500.0));
    let mut rig = Rig::new(e::EQ_ONE, panel(), rect);
    rig.frame(vec![]);
    rig
}

fn tap(rig: &mut Rig, at: Pos2) {
    rig.frame(vec![Event::PointerMoved(at)]);
    rig.frame(vec![button(at, true)]);
    rig.frame(vec![button(at, false)]);
    // Two taps are not one double tap.
    for _ in 0..40 {
        rig.frame(vec![]);
    }
}

fn part(r: Rect, x: f32) -> Pos2 {
    pos2(r.left() + x * r.width(), r.center().y)
}

/// A finger far from the points moves the nearest one, by as much as it goes, and a double tap lays it flat.
#[test]
fn a_finger_moves_the_nearest_point() {
    let mut rig = rig();
    let window = rig.rect_of(2);
    let (freq, gain) = (e::band(3, e::FREQ), e::band(3, e::GAIN));
    let before = rig.module.params.clone();
    let mut at = pos2(window.left() + 0.66 * window.width(), window.top() + 20.0);
    rig.frame(vec![Event::PointerMoved(at)]);
    rig.frame(vec![button(at, true)]);
    for _ in 0..10 {
        at += vec2(4.0, 3.0);
        rig.frame(vec![Event::PointerMoved(at)]);
    }
    rig.frame(vec![button(at, false)]);
    let p = &rig.module.params;
    let wide = p[freq] - before[freq];
    assert!((wide - 40.0 / window.width()).abs() < 0.02, "{wide}");
    assert!(p[gain] < 0.42, "{}", p[gain]);
    let others = (1..e::PARAMS).filter(|i| ![freq, gain].contains(i));
    assert!(others.into_iter().all(|i| p[i] == before[i]));
    assert_eq!(rig.state.flags[BAND], 3);
    for _ in 0..40 {
        rig.frame(vec![]);
    }
    let down = 0.02 + 0.96 * (1.0 - rig.module.params[gain]);
    let at = pos2(
        window.left() + rig.module.params[freq] * window.width(),
        window.top() + 0.85 * down * window.height(),
    );
    rig.frame(vec![Event::PointerMoved(at)]);
    for _ in 0..2 {
        rig.frame(vec![button(at, true)]);
        rig.frame(vec![button(at, false)]);
    }
    assert_eq!(rig.module.params[gain], 0.5);
}

/// A key takes its band, and wakes it; the one in hand goes off and on.
#[test]
fn a_band_key_takes_and_switches() {
    let mut rig = rig();
    let keys = rig.rect_of(1);
    let cut = e::band(e::LOW_CUT, e::ON);
    tap(&mut rig, part(keys, 0.08));
    assert_eq!((rig.state.flags[BAND], rig.module.params[cut]), (0, 1.0));
    tap(&mut rig, part(keys, 0.25));
    assert_eq!((rig.state.flags[BAND], rig.module.params[cut]), (1, 1.0));
    assert_eq!(rig.module.params[e::band(1, e::ON)], 1.0);
    tap(&mut rig, part(keys, 0.25));
    assert_eq!(rig.module.params[e::band(1, e::ON)], 0.0);
}

/// LISTEN goes along with the band, and off again; SAME LEVEL is a switch of the sound.
#[test]
fn listen_is_of_the_band_in_hand() {
    let mut rig = rig();
    let (keys, foot) = (rig.rect_of(1), rig.rect_of(3));
    tap(&mut rig, part(foot, 0.36));
    assert_eq!(rig.state.settings[&e::LISTEN], 3.0);
    tap(&mut rig, part(keys, 0.58));
    assert_eq!(rig.state.settings[&e::LISTEN], 4.0);
    tap(&mut rig, part(foot, 0.36));
    assert_eq!(rig.state.settings[&e::LISTEN], 0.0);
    tap(&mut rig, part(foot, 0.9));
    assert_eq!(rig.module.params[e::SAME_LEVEL], 1.0);
}

/// FIX and MAKE ROOM take a band that does nothing yet, and none that is at work.
#[test]
fn what_is_found_goes_to_a_free_band() {
    let mut p = e::DEFAULTS.to_vec();
    assert_eq!(free(&p, 2), Some(2));
    assert_eq!(free(&p, e::HIGH_CUT), Some(2));
    bell(&mut p, 2, 430.0, -5.0, 0.25, false);
    assert!((e::hz(p[e::band(2, e::FREQ)]) - 430.0).abs() < 0.5);
    assert_eq!(free(&p, 2), Some(3));
    for b in [3, 1, 4] {
        assert_eq!(free(&p, 2), Some(b));
        bell(&mut p, b, 60.0, -6.0, 1.0, true);
        assert_eq!(p[e::band(b, e::KEYED)], 1.0);
    }
    assert_eq!(free(&p, 2), None);
}
