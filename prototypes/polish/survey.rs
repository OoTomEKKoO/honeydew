//! Temporary: pictures of the app as it is.
use super::audio_tools::picture;
use super::*;
use crate::song::Event;
use egui::vec2;

fn rig() -> Rig {
    let mut rig = Rig::new();
    crate::fonts::install(&rig.ctx);
    rig.screen = vec2(860.0, 1880.0);
    (rig.app.settings.ui_scale, rig.app.settings.theme) = (160, 9);
    rig.app.main_screen.half_open = true;
    (rig.app.settings.preferred_kbd_size, rig.app.settings.recent_kbd_size) = (9.25, 9.25);
    rig
}

fn song(rig: &mut Rig) {
    rig.app.add_default_drums(0);
    for kind in [SynthKind::WavetableOsc, SynthKind::SuperSaw] {
        rig.app.add_bare_channel(ChannelKind::Synth(kind), 0);
    }
    for (c, notes) in [
        (1, vec![(0, 60), (128, 61), (256, 60), (384, 61), (64, 63), (192, 63), (320, 63), (448, 63)]),
        (2, vec![(0, 36), (96, 39), (192, 36), (288, 43), (384, 41)]),
        (3, vec![(0, 60), (0, 63), (0, 67), (256, 58), (256, 62), (256, 65)]),
    ] {
        let clip = rig.app.song.channels[c].lanes[0].add_clip(0, 4.0);
        for (at, key) in notes {
            clip.events.push(if c == 1 {
                Event::Drum { pos: at, len_beats: 0.25, pad: key - 60, velocity: 100, pan: 64, value: 0x7fff, repeat: 0, chance: 100 }
            } else {
                Event::Note { pos: at, len_beats: 0.7, key, velocity: 100, pan: 64, slide: false }
            });
        }
        clip.events.sort_by_key(Event::pos);
    }
    rig.app.selected_channel = 2;
    for _ in 0..4 {
        rig.frame(vec![]);
    }
}

fn shot(name: &str, set: impl Fn(&mut Rig)) {
    let mut rig = rig();
    song(&mut rig);
    set(&mut rig);
    for _ in 0..25 {
        rig.frame(vec![]);
    }
    picture(&mut rig, name);
}

#[test]
fn survey_a() {
    let mut empty = rig();
    picture(&mut empty, "s_empty");
    shot("s_playlist", |_| ());
    shot("s_roll", |r| r.app.navigate(Nav::Edit(2)));
    shot("s_drums", |r| {
        r.app.selected_channel = 1;
        r.app.navigate(Nav::Edit(1))
    });
}

#[test]
fn survey_b() {
    shot("s_mixer", |r| r.app.navigate(Nav::Show(View::Mixer)));
    shot("s_rack", |r| r.app.navigate(Nav::Open(Overlay::Rack(2))));
    shot("s_rack3", |r| {
        r.app.selected_channel = 3;
        r.app.navigate(Nav::Open(Overlay::Rack(3)))
    });
    shot("s_drumpads", |r| r.app.selected_channel = 1);
}

#[test]
fn survey_c() {
    shot("s_modules", |r| {
        r.app.navigate(Nav::Open(Overlay::ModulesBrowser { channel: 2, at: crate::ui::modules_browser::InsertAt::End }))
    });
    shot("s_browser", |r| r.app.navigate(Nav::Open(Overlay::SampleBrowser)));
    shot("s_presets", |r| {
        r.app.navigate(Nav::Open(Overlay::PresetPicker { channel: 2, target: crate::ui::rack::PresetTarget::RackReplace }))
    });
    shot("s_kbd", |r| r.app.navigate(Nav::Open(Overlay::KeyboardSettings)));
    shot("s_ctrl", |r| r.app.navigate(Nav::Open(Overlay::CtrlMenu)));
    for tab in crate::ui::main_menu::Tab::ALL {
        shot(&format!("s_menu_{tab:?}"), |r| r.app.navigate(Nav::Open(Overlay::MainMenu(tab))));
    }
}

#[test]
fn survey_d() {
    for (name, kind) in [("s_newdrums", ChannelKind::Drums), ("s_newinst", ChannelKind::Instrument), ("s_newsynth", ChannelKind::Synth(SynthKind::WavetableOsc))] {
        let mut rig = rig();
        rig.frame(vec![]);
        rig.app.add_channel(kind, 0);
        for _ in 0..25 {
            rig.frame(vec![]);
        }
        eprintln!("NAV {name}: {:?} {:?}", rig.app.nav.view, rig.app.nav.overlays);
        picture(&mut rig, name);
    }
    let mut menu = rig();
    menu.frame(vec![]);
    menu.frame(vec![]);
    menu.click(egui::pos2(430.0, 912.0));
    for _ in 0..12 {
        menu.frame(vec![]);
    }
    picture(&mut menu, "s_add");
}

#[test]
fn after_e() {
    shot("n_drums", |r| {
        r.app.selected_channel = 1;
        r.app.navigate(Nav::Edit(1))
    });
    shot("n_rows", |r| r.app.main_screen.row_u = Some(3.6));
    let mut new = rig();
    new.frame(vec![]);
    new.app.add_channel(ChannelKind::Synth(SynthKind::WavetableOsc), 0);
    for _ in 0..25 {
        new.frame(vec![]);
    }
    picture(&mut new, "n_newsynth");
    // What a tap on another track does with an editor open, and with the rack open.
    for (what, nav) in [("editor", Nav::Edit(2)), ("rack", Nav::Open(Overlay::Rack(2)))] {
        let mut r = rig();
        song(&mut r);
        r.app.navigate(nav);
        for _ in 0..25 {
            r.frame(vec![]);
        }
        for (at, p) in [("header", egui::pos2(43.0, 197.0)), ("clip", egui::pos2(190.0, 215.0))] {
            r.click(p);
            for _ in 0..40 {
                r.frame(vec![]);
            }
            eprintln!("TAP {what} {at}: sel {} {:?} {:?}", r.app.selected_channel, r.app.nav.view, r.app.nav.overlays);
        }
    }
}
