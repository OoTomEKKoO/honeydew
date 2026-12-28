//! The MOD bar under the rack ([`crate::ui::mod_bar`]): sources, what they are given to, motions and `INTO SONG`.

use eframe::egui::Id;

use super::audio_tools::picture;
use super::pictures::rig;
use super::*;
use crate::song::mods::{ModKind, ModSource, ModTarget};

fn frames(rig: &mut Rig, n: usize) {
    (0..n).for_each(|_| rig.frame(vec![]));
}

fn press(pos: Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

fn tap(rig: &mut Rig, at: Pos2) {
    rig.frame(vec![egui::Event::PointerMoved(at), press(at, true)]);
    rig.frame(vec![press(at, false)]);
    frames(rig, 3);
}

fn tap_id(rig: &mut Rig, id: Id) {
    let at = rig
        .ctx
        .read_response(id)
        .expect("it is there")
        .rect
        .center();
    tap(rig, at);
}

/// Pulls up from `at` by `by` points in `n` frames.
fn pull(rig: &mut Rig, at: Pos2, by: f32, n: usize) {
    rig.frame(vec![egui::Event::PointerMoved(at), press(at, true)]);
    for k in 1..=n {
        let to = at - vec2(0.0, by * k as f32 / n as f32);
        rig.frame(vec![egui::Event::PointerMoved(to)]);
    }
    rig.frame(vec![press(at - vec2(0.0, by), false)]);
    frames(rig, 3);
}

/// A phone with a synth's rack open and the bar under it, and the middle of a knob of the synth.
fn open() -> (Rig, Pos2) {
    let mut r = rig();
    r.screen = vec2(860.0, 1880.0);
    r.app
        .song
        .add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
    r.app.settings.theme = 9;
    r.app.theme = r.app.settings.theme();
    r.app.settings.preferred_kbd_size = 0.0;
    r.app.selected_channel = 1;
    r.app.settings.mod_bar = true;
    r.app.navigate(Nav::Open(Overlay::Rack(1)));
    frames(&mut r, 40);
    assert!(bar(&r).height() > 0.0);
    // The first knob of the synth's page that a finger can reach.
    let module = &r.app.song.channels[1].rack.modules[0];
    let (id, before) = (module.instance_id, r.app.song.clone());
    let panel = crate::panels::panel_for(module.type_id).unwrap();
    let places: Vec<Pos2> = (panel.root.leaves().iter())
        .filter(|l| l.param.is_some_and(|p| p > 0))
        .map(|l| {
            super::rack_wiring::rack_id(1)
                .with(("module panel", id))
                .with(l.id)
        })
        .filter_map(|id| r.ctx.read_response(id))
        .filter(|r| r.rect.is_positive() && r.rect.width() > 60.0)
        .map(|r| r.rect.center())
        .collect();
    for at in places {
        pull(&mut r, at, 40.0, 4);
        let turned = (r.app.song.channels[1].rack.modules[0].params.iter())
            .zip(&before.channels[1].rack.modules[0].params)
            .filter(|(a, b)| a != b && (*a - *b).abs() < 0.5)
            .count();
        r.app.song = before.clone();
        frames(&mut r, 2);
        if turned == 1 {
            return (r, at);
        }
    }
    panic!("no knob found");
}

fn mods(rig: &Rig) -> &[ModSource] {
    &rig.app.song.channels[1].file.mods
}

fn bar(rig: &Rig) -> egui::Rect {
    let bar = rig.ctx.read_response(Id::new("mod bar"));
    bar.map_or(egui::Rect::NOTHING, |r| r.rect)
}

#[test]
fn a_source_is_made_given_to_a_knob_and_written_into_the_song() {
    let (mut r, knob) = open();
    let before = r.app.song.channels[1].rack.clone();
    tap_id(&mut r, Id::new("mod bar").with("add"));
    picture(&mut r, "mod_kinds");
    tap_id(&mut r, Id::new(("mod kind", 0_usize)));
    assert_eq!(mods(&r).len(), 1);
    assert_eq!(mods(&r)[0].kind, ModKind::Lfo);
    // It is in the hand at once: the knob that turns takes it and stays where it is.
    pull(&mut r, knob, 60.0, 8);
    assert_eq!(r.app.song.channels[1].rack, before, "the knob did not turn");
    let t = mods(&r)[0].targets.clone();
    assert_eq!(t.len(), 1);
    assert!(t[0].depth > 0.05, "{}", t[0].depth);
    // Then a knob is a knob again.
    pull(&mut r, knob, 60.0, 8);
    assert_ne!(r.app.song.channels[1].rack, before);
    assert_eq!(mods(&r)[0].targets, t);
    for kind in [ModKind::Steps, ModKind::Envelope, ModKind::Motion] {
        let all = &mut r.app.song.channels[1].file.mods;
        let new = ModSource::new(kind, all);
        all.push(new);
    }
    frames(&mut r, 3);
    picture(&mut r, "mod_bar");
    let id = r.app.song.channels[1].id;
    tap_id(&mut r, Id::new("mod bar").with(("source", id, 1)));
    frames(&mut r, 20);
    picture(&mut r, "mod_source");
    // Its signal as automation: a lane with a clip, and the source rests.
    tap_id(
        &mut r,
        Id::new(("mod", (id, 1))).with("foot").with("INTO SONG"),
    );
    let ch = &r.app.song.channels[1];
    let lane = (ch.lanes.iter())
        .find(|l| l.kind == LaneKind::Automation)
        .expect("a lane");
    assert_eq!(lane.target, Some(t[0].target));
    assert!(lane.clips[0].events.len() > 8);
    assert!(!mods(&r)[0].on);
}

#[test]
fn a_motion_takes_the_move_and_the_knob_goes_back() {
    let (mut r, knob) = open();
    let before = r.app.song.channels[1].rack.clone();
    let all = &mut r.app.song.channels[1].file.mods;
    all.push(ModSource::new(ModKind::Motion, &[]));
    frames(&mut r, 3);
    // Held on the bar it is given; the finger may go.
    let id = r.app.song.channels[1].id;
    let slot = Id::new("mod bar").with(("source", id, 1));
    let at = r.ctx.read_response(slot).unwrap().rect.center();
    rig_hold(&mut r, at);
    picture(&mut r, "mod_given");
    pull(&mut r, knob, 90.0, 30);
    assert_eq!(
        r.app.song.channels[1].rack, before,
        "it stands where it did"
    );
    let s = &mods(&r)[0];
    assert_eq!((s.targets.len(), s.targets[0].depth), (1, 1.0));
    assert!(s.steps.iter().any(|&v| v > 0.55), "{:?}", s.steps);
    // The same bar is off with its key, and the rack stands lower again.
    r.app.settings.mod_bar = false;
    frames(&mut r, 2);
    assert!(!bar(&r).is_positive());
}

fn rig_hold(rig: &mut Rig, at: Pos2) {
    rig.frame(vec![egui::Event::PointerMoved(at), press(at, true)]);
    frames(rig, 40);
    rig.frame(vec![press(at, false)]);
    frames(rig, 2);
}

#[test]
fn a_knob_says_what_moves_it() {
    let (mut r, _) = open();
    let id = r.app.song.channels[1].id;
    let target = AutomationTarget {
        instance_id: r.app.song.channels[1].rack.modules[0].instance_id,
        param: 9,
    };
    for kind in [ModKind::Lfo, ModKind::Steps, ModKind::Random] {
        let all = &mut r.app.song.channels[1].file.mods;
        let mut new = ModSource::new(kind, all);
        if kind != ModKind::Random {
            new.targets.push(ModTarget {
                channel: id,
                target,
                depth: 0.4,
            });
        }
        all.push(new);
    }
    r.app.slots.rack.mods.ask_knob(id, target);
    frames(&mut r, 20);
    picture(&mut r, "mod_knob");
    tap_id(&mut r, Id::new("mod knob").with("add").with("+ RANDOM"));
    assert_eq!(mods(&r)[2].targets.len(), 1);
}
