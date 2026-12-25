//! Pictures of the whole app, for the owner and for the look of a change (`target/preview/app_*.png`).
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
    (
        rig.app.settings.preferred_kbd_size,
        rig.app.settings.recent_kbd_size,
    ) = (9.25, 9.25);
    rig
}

fn song(rig: &mut Rig) {
    rig.app.add_default_drums(0);
    for kind in [SynthKind::WavetableOsc, SynthKind::SuperSaw] {
        rig.app.add_bare_channel(ChannelKind::Synth(kind), 0);
    }
    for (c, notes) in [
        (
            1,
            vec![
                (0, 60),
                (128, 61),
                (256, 60),
                (384, 61),
                (64, 63),
                (192, 63),
                (320, 63),
                (448, 63),
            ],
        ),
        (2, vec![(0, 36), (96, 39), (192, 36), (288, 43), (384, 41)]),
        (
            3,
            vec![(0, 60), (0, 63), (0, 67), (256, 58), (256, 62), (256, 65)],
        ),
    ] {
        let clip = rig.app.song.channels[c].lanes[0].add_clip(0, 4.0);
        for (at, key) in notes {
            clip.events.push(if c == 1 {
                Event::Drum {
                    pos: at,
                    len_beats: 0.25,
                    pad: key - 60,
                    velocity: 100,
                    pan: 64,
                    value: 0x7fff,
                    repeat: 0,
                    chance: 100,
                }
            } else {
                Event::Note {
                    pos: at,
                    len_beats: 0.7,
                    key,
                    velocity: 100,
                    pan: 64,
                    slide: false,
                }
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

/// The playlist on a phone held upright: as it opens, and with the drawer out.
#[test]
fn the_playlist_is_written_as_pictures() {
    shot("app_playlist", |r| r.app.main_screen.column = (1.0, 1.0));
    shot("app_playlist_drawer", |r| {
        r.app.main_screen.drawer = (1.0, 1.0);
        r.app.song.play_loop = Some((512, 1536));
        for (start, end, name) in [(0, 1024, "INTRO"), (1024, 3072, "VERSE")] {
            let at = r.app.song.section_at(start, end);
            r.app.song.sections[at].name = name.to_owned();
        }
        r.app.song.channels[2].lanes[0].clips[0].muted = true;
        r.app.song.channels[3].params.0[2] = 1.0;
        r.app.main_screen.column = (1.0, 1.0);
    });
}

/// The playlist under a light and two other themes, playing, with the keyboard's piano colours.
#[test]
fn the_playlist_is_written_under_other_themes() {
    for theme in [0, 2, 5] {
        shot(&format!("app_playlist_theme{theme}"), |r| {
            r.app.settings.theme = theme;
            r.app.main_screen.column = (1.0, 1.0);
            r.app.song.play_loop = Some((512, 1536));
            r.app.song.section_at(0, 1024);
            r.app.main_screen.playing = true;
        });
    }
}

/// Playing, a clip under the playhead and closed track heads.
#[test]
fn the_playlist_is_written_while_it_plays() {
    let mut rig = rig();
    song(&mut rig);
    rig.app.settings.count_in = false;
    rig.click_id(egui::Id::new(("transport", "play")));
    rig.frame(vec![]);
    rig.rec.0.borrow_mut().tick = 300;
    for _ in 0..25 {
        rig.frame(vec![]);
    }
    assert!(rig.app.main_screen.playing);
    picture(&mut rig, "app_playlist_playing");
}
