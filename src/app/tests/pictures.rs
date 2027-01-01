//! Pictures of the whole app, for the owner and for the look of a change (`target/preview/app_*.png`).
use super::audio_tools::picture;
use super::*;
use crate::song::Event;
use egui::vec2;

pub(super) fn rig() -> Rig {
    let mut rig = Rig::new();
    crate::fonts::install(&rig.ctx);
    rig.screen = vec2(860.0, 1880.0);
    (rig.app.settings.ui_scale, rig.app.settings.theme) = (160, 9);
    rig.app.main_screen.half_open = true;
    rig.app.slots.drum_editor.beside = true;
    (
        rig.app.settings.preferred_kbd_size,
        rig.app.settings.recent_kbd_size,
    ) = (9.25, 9.25);
    rig.app.theme.options.roomy_menus = true;
    rig.culls = true;
    rig
}

pub(super) fn song(rig: &mut Rig) {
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

fn drums(r: &mut Rig) {
    r.app.selected_channel = 1;
    r.app.navigate(Nav::Edit(1));
}

/// The drum editor: upright with its block open and pulled lower, and on its side with each of its tabs.
#[test]
fn the_drum_editor_is_written_as_pictures() {
    shot("app_drums", drums);
    shot("app_drums_open", |r| {
        drums(r);
        r.app.slots.drum_editor.step.deck.open = Some(true);
        r.app.main_screen.half_open = false;
    });
    shot("app_drums_low", |r| {
        drums(r);
        r.app.slots.drum_editor.step.deck.open = Some(true);
    });
}

/// However the drum editor is opened, it stands there with the sample and its envelope unfolded (owner, 27.12.).
#[test]
fn the_drum_editor_opens_on_the_sample() {
    use crate::ui::step_seq::deck::Page;
    let mut r = rig();
    song(&mut r);
    drums(&mut r);
    (0..40).for_each(|_| r.frame(vec![]));
    let deck = &r.app.slots.drum_editor.step.deck;
    assert!(deck.page == Page::Sample && deck.page_h() > 0.0);
    // Folded and closed: the next time it is open again.
    r.app.slots.drum_editor.step.deck.fold(false, 0.0);
    r.app.navigate(Nav::Show(View::Playlist));
    (0..40).for_each(|_| r.frame(vec![]));
    drums(&mut r);
    (0..40).for_each(|_| r.frame(vec![]));
    assert!(r.app.slots.drum_editor.step.deck.page_h() > 0.0);
}

/// The envelope in the sample window on a theme of light metal: its line stays white over any sound.
#[test]
fn the_drum_envelope_on_light_metal_is_a_picture() {
    shot("app_drums_light", |r| {
        silver(r);
        drums(r);
        r.app.slots.drum_editor.step.deck.open = Some(true);
        r.app.main_screen.half_open = false;
    });
}

/// The groove page: every row has its own swing beside its other tools.
#[test]
fn the_groove_page_is_a_picture() {
    shot("app_drums_groove", |r| {
        drums(r);
        r.app.slots.drum_editor.step.deck.page = crate::ui::step_seq::deck::Page::Groove;
        r.app.slots.drum_editor.step.deck.open = Some(true);
        r.app.main_screen.half_open = false;
    });
}

/// A sound carried over the song: a metal pointer on a lit slot shows where its new track goes in, or on an audio track
/// where its clip starts.
#[test]
fn a_sound_carried_over_the_song_is_a_picture() {
    for (name, y, light) in [("app_drop", 440.0, false), ("app_drop_light", 440.0, true)] {
        let mut r = rig();
        song(&mut r);
        if light {
            silver(&mut r);
        }
        for _ in 0..25 {
            r.frame(vec![]);
        }
        // Taken up under the tracks, as from the browser, then over them.
        let (from, at) = (egui::pos2(420.0, 1100.0), egui::pos2(420.0, y));
        super::audio_tools::picture_of(&mut r, name, |ctx, n| match n {
            1 => vec![
                egui::Event::PointerMoved(from),
                egui::Event::PointerButton {
                    pos: from,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: Default::default(),
                },
            ],
            2 | 3 => {
                let file = std::path::Path::new("Vinyl Snare.wav");
                crate::ui::file_drag::start(ctx, file, "Vinyl Snare");
                vec![egui::Event::PointerMoved(at)]
            }
            _ => Vec::new(),
        });
    }
}

pub(super) fn silver(r: &mut Rig) {
    let mut themes = crate::theme::builtin_themes().into_iter();
    let theme = themes.rfind(|t| t.name == "Silver Deck");
    let theme = theme.expect("the theme");
    r.app.settings.theme = theme.id;
    r.app.theme = theme;
    r.app.theme.options.roomy_menus = true;
}

/// The drum editor in the keyboard's place (`clip_editor_below`): upright as high as its rows need, on its side beside
/// its block all the same.
#[test]
fn the_drum_editor_in_the_keyboards_place_is_written_as_pictures() {
    shot("app_drums_below", |r| {
        r.app.settings.clip_editor_below = true;
        drums(r);
    });
    shot("app_drums_below_side", |r| {
        r.app.settings.clip_editor_below = true;
        r.screen = vec2(1880.0, 860.0);
        drums(r);
    });
}

/// The drum editor on its side, with each of its tabs.
#[test]
fn the_drum_editor_is_written_on_its_side() {
    use crate::ui::step_seq::deck::Page;
    for (name, page) in [
        ("pads", None),
        ("sample", Some(Page::Sample)),
        ("groove", Some(Page::Groove)),
        ("values", Some(Page::Values)),
    ] {
        shot(&format!("app_drums_side_{name}"), |r| {
            r.screen = vec2(1880.0, 860.0);
            drums(r);
            r.frame(vec![]);
            let deck = &mut r.app.slots.drum_editor.step.deck;
            deck.pads = page.is_none();
            deck.page = page.unwrap_or_default();
            r.app.main_screen.playing = page.is_none();
        });
    }
}

/// The sheet that adds a track, on a phone upright and on its side.
#[test]
fn the_new_track_sheet_is_written_as_pictures() {
    shot("app_new_track", |r| {
        r.app.main_screen.add_channel_open = true
    });
    shot("app_new_track_side", |r| {
        r.screen = vec2(1880.0, 860.0);
        r.app.main_screen.add_channel_open = true;
    });
}

/// The drum editor's block while it is pulled smaller: the window fades, the knobs keep their size.
#[test]
fn the_drum_block_pulled_smaller_is_written_as_pictures() {
    for (name, f) in [("a", 0.45), ("b", 0.6), ("c", 0.68)] {
        shot(&format!("app_drums_pull_{name}"), |r| {
            drums(r);
            r.app.slots.drum_editor.step.deck.open = Some(true);
            for _ in 0..25 {
                r.frame(vec![]);
            }
            r.app.main_screen.split = crate::ui::split::Split { f, target: f };
        });
    }
}

/// The drum editor with the sounds its `+` opens: the steps stay in sight over them.
#[test]
fn a_drum_is_added_beside_the_steps() {
    shot("drums_add", |r| {
        drums(r);
        (0..30).for_each(|_| r.frame(vec![]));
        r.app.navigate(Nav::Open(Overlay::SamplePicker {
            channel: 1,
            pad: None,
        }));
        (0..30).for_each(|_| r.frame(vec![]));
    });
}

/// The browsers, the settings and the pop-up menus, on a phone upright.
#[test]
fn the_menus_are_written_as_pictures() {
    use crate::ui::rack::PresetTarget;
    let open = |overlay: Overlay| move |r: &mut Rig| r.app.navigate(Nav::Open(overlay.clone()));
    shot(
        "menu_samples",
        open(Overlay::SamplePicker {
            channel: 1,
            pad: Some(0),
        }),
    );
    shot("menu_sounds", open(Overlay::SampleBrowser));
    shot(
        "menu_presets",
        open(Overlay::PresetPicker {
            channel: 1,
            target: PresetTarget::Drumset,
        }),
    );
    shot("menu_track", |r| {
        r.app.main_screen.track_menu = {
            r.app.theme.options.roomy_menus = true;
            Some((2, 0, pos2(200.0, 400.0)))
        };
    });
}

/// SETTINGS' start page and three of its topics.
#[test]
fn the_settings_are_written_as_pictures() {
    use crate::ui::views::MenuTab;
    for (name, topic) in [
        ("", None),
        ("_audio", Some(0)),
        ("_rec", Some(1)),
        ("_look", Some(3)),
    ] {
        shot(&format!("menu_settings{name}"), |r| {
            r.app.theme.options.roomy_menus = true;
            r.app.slots.settings_tab.show_topic(topic);
            r.app
                .navigate(Nav::Open(Overlay::MainMenu(MenuTab::Settings)));
        });
    }
}

/// SETTINGS' performance page over a playing song, a track's modules out.
#[test]
fn the_performance_page_is_written_as_a_picture() {
    use crate::ui::views::MenuTab;
    let mut rig = rig();
    song(&mut rig);
    rig.time += 100.0;
    let play = egui::Id::new(("transport", "play"));
    rig.click_id(play);
    for k in 0..400_u64 {
        rig.time += 0.05;
        rig.rec.0.borrow_mut().tick = 1 + 20 * k;
        let heavy = if (220..300).contains(&k) { 0.27 } else { 0.0 };
        let wave = (k as f32 * 0.5).sin();
        let channels: Vec<_> = (rig.app.song.channels.iter())
            .map(|c| {
                (
                    c.id,
                    c.rack
                        .modules
                        .iter()
                        .map(|m| m.instance_id)
                        .collect::<Vec<_>>(),
                )
            })
            .collect();
        let mut loads = Vec::new();
        for (i, (_, ids)) in channels.iter().enumerate() {
            let whole = [0.012, 0.024, 0.104, 0.062][i % 4];
            let mut key = |instance_id, load| {
                let key = honeydew_audio::device::ModuleKey {
                    channel: i,
                    instance_id,
                };
                loads.push((key, load));
            };
            key(0, whole);
            for (n, id) in ids.iter().enumerate() {
                key(*id, whole * [0.62, 0.21, 0.12, 0.05][n % 4]);
            }
        }
        {
            let mut rec = rig.rec.0.borrow_mut();
            rec.loads = loads;
            rec.cpu_load = 0.23 + 0.05 * wave + heavy;
        }
        rig.frame(vec![]);
    }
    rig.app.slots.settings_tab.show_topic(Some(6));
    (rig.app).navigate(Nav::Open(Overlay::MainMenu(MenuTab::Settings)));
    for _ in 0..25 {
        rig.frame(vec![]);
    }
    let bass = rig.app.song.channels[2].id;
    rig.click_id(egui::Id::new("performance track").with(bass));
    for _ in 0..5 {
        rig.frame(vec![]);
    }
    let text = |rig: &Rig, t: &str| rig.painted(t);
    assert!(text(&rig, "Wavetable Osc"), "its modules show");
    assert!(text(&rig, "10 %"), "the track's load shows");
    picture(&mut rig, "menu_settings_performance");
}

/// The sample browser over a user folder with real files: its start page, a folder with its pick playing, and the same
/// pulled up and with the phone held sideways.
#[test]
fn the_sample_browser_is_written_as_pictures() {
    let user = std::env::temp_dir().join(format!("honeydew-browser-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let folder = user.join("My Samples").join("Garage Drums");
    for name in [
        "Garage Drums",
        "Vocals",
        "Field recordings",
        "Bass one shots",
    ] {
        std::fs::create_dir_all(user.join("My Samples").join(name)).unwrap();
    }
    let names = [
        "Kick deep 01",
        "Kick punchy",
        "Snare tight",
        "Clap room",
        "Hat closed 3",
        "Hat open long",
        "Perc wood",
        "Bass stab C",
        "Loop shuffle 132",
        "Vocal chop a very long name that does not fit",
    ];
    let mut paths = Vec::new();
    for (n, name) in names.iter().enumerate() {
        // A burst that dies away, each file its own length and shape.
        let samples: Vec<i16> = (0..4000 + 5000 * n)
            .map(|i| {
                let t = i as f32 / 44_100.0;
                let hit = (t * (8.0 + n as f32)) % 1.0;
                let env = (-(6.0 + 3.0 * (n % 4) as f32) * hit).exp();
                ((t * 900.0 * (1 + n) as f32).sin() * env * 30_000.0) as i16
            })
            .collect();
        let path = folder.join(format!("{name}.wav"));
        std::fs::write(&path, crate::sample_cache::tests::wav(&samples)).unwrap();
        paths.push(path);
    }
    for (name, wide, at) in [
        ("browser_light_start", false, None),
        ("browser_light", false, Some(9)),
        ("browser_start", false, None),
        ("browser_folder", false, Some(9)),
        ("browser_wide", true, Some(1)),
    ] {
        let mut rig = rig();
        if wide {
            rig.screen = vec2(1880.0, 860.0);
        }
        song(&mut rig);
        if name.contains("light") {
            rig.app.settings.theme = 22;
            rig.app.theme = rig.app.settings.theme();
        }
        rig.app.theme.options.roomy_menus = true;
        rig.app.files = crate::project_files::ProjectFiles::on_disk(&user);
        rig.app.settings.favorite_folders = (["Garage Drums", "Vocals", "Bass one shots"].iter())
            .map(|n| {
                user.join("My Samples")
                    .join(n)
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        rig.app.navigate(Nav::Open(Overlay::SamplePicker {
            channel: 1,
            pad: Some(0),
        }));
        for _ in 0..12 {
            rig.frame(vec![]);
        }
        if let Some(n) = at {
            let app = &mut rig.app;
            app.slots.sample_picker.visit(&app.files, &paths[n]);
        }
        for _ in 0..40 {
            rig.frame(vec![]);
            std::thread::sleep(std::time::Duration::from_millis(8));
        }
        picture(&mut rig, name);
    }
    std::fs::remove_dir_all(&user).unwrap();
}

/// `Sample type...` in the sample browser: the sound heard last, picked ones and those of a filtered list take the type
/// chosen on the sheet, their rows and the player show it, and a new browser still knows it.
#[test]
fn a_sample_takes_the_type_chosen_for_it() {
    use crate::ui::sample_tags::{Tag, TagIndex};
    let user = std::env::temp_dir().join(format!("honeydew-types-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let folder = user.join("My Samples").join("Found sounds");
    std::fs::create_dir_all(&folder).unwrap();
    let names = ["Door", "Glass 2", "Kick soft", "Radio", "Steps", "Train"];
    for (n, name) in names.iter().enumerate() {
        let samples: Vec<i16> = (0..9000 + 4000 * n)
            .map(|i| {
                let t = i as f32 / 44_100.0;
                let env = (-(5.0 + n as f32) * ((t * 9.0) % 1.0)).exp();
                ((t * 700.0 * (1 + n) as f32).sin() * env * 30_000.0) as i16
            })
            .collect();
        let wav = crate::sample_cache::tests::wav(&samples);
        std::fs::write(folder.join(format!("{name}.wav")), wav).unwrap();
    }
    let path = |name: &str| folder.join(format!("{name}.wav"));
    let mut rig = rig();
    song(&mut rig);
    rig.app.theme.options.roomy_menus = true;
    rig.app.files = crate::project_files::ProjectFiles::on_disk(&user);
    rig.app.navigate(Nav::Open(Overlay::SamplePicker {
        channel: 1,
        pad: Some(0),
    }));
    let settle = |r: &mut Rig| {
        for _ in 0..40 {
            r.frame(vec![]);
            std::thread::sleep(std::time::Duration::from_millis(4));
        }
    };
    settle(&mut rig);
    {
        let app = &mut rig.app;
        app.slots.sample_picker.visit(&app.files, &path("Door"));
    }
    settle(&mut rig);
    let ids = egui::Id::new("preset_picker");
    let known = |name: &str| {
        let file = format!("{name}.wav");
        TagIndex::load(Some(&user)).tag(&path(name), &file)
    };
    // Through the browser's menu, whose first entry it is where nothing else can be done.
    let choose = |rig: &mut Rig, label: &str, shot: Option<&str>| {
        rig.click_id(ids.with("options"));
        settle(rig);
        let menu = ids.with("options menu");
        let texts = rig.app.slots.sample_picker.menu();
        let row = (texts.iter().position(|t| t == "Sample type..."))
            .unwrap_or_else(|| panic!("no way to {label}: {texts:?}"));
        rig.click_id(menu.with((0_usize, row)));
        settle(rig);
        if let Some(shot) = shot {
            picture(rig, shot);
        }
        rig.click_id(ids.with("sample type").with(label));
        settle(rig);
    };
    picture(&mut rig, "sample_type_before");
    assert_eq!(known("Door"), None);
    choose(&mut rig, "Snare", Some("sample_type_sheet"));
    assert_eq!(known("Door"), Some(Tag::Snare));
    picture(&mut rig, "sample_type_after");
    choose(&mut rig, "Auto", None);
    assert_eq!(known("Door"), None);

    // Two picked ones at once; the ticks go with it.
    rig.click_id(ids.with("select"));
    settle(&mut rig);
    for n in [1_usize, 3] {
        rig.click_id(ids.with(("row", n)));
        settle(&mut rig);
    }
    choose(&mut rig, "Vocal", None);
    assert_eq!(
        ["Door", "Glass 2", "Kick soft", "Radio"].map(known),
        [None, Some(Tag::Vocal), Some(Tag::Kick), Some(Tag::Vocal)]
    );

    // From the start page, in the list a lit filter shows: the sound heard there.
    for _ in 0..4 {
        if rig.ctx.read_response(ids.with("back")).is_some() {
            rig.click_id(ids.with("back"));
            settle(&mut rig);
        }
    }
    // After one-shot and loop.
    let chip = 2 + Tag::ALL.iter().position(|t| *t == Tag::Kick).unwrap();
    rig.click_id(ids.with(("chip", chip)));
    settle(&mut rig);
    rig.click_id(ids.with(("row", 0_usize)));
    settle(&mut rig);
    rig.screen = vec2(1880.0, 860.0);
    settle(&mut rig);
    eprintln!(
        "B {:?} {:?}",
        rig.app.slots.sample_picker.menu(),
        rig.overlays()
    );
    choose(&mut rig, "Tom", Some("sample_type_sheet_side"));
    assert_eq!(known("Kick soft"), Some(Tag::Tom));
    std::fs::remove_dir_all(&user).unwrap();
}

/// A long press on a folder gives it its star, which the settings keep; its drawer opens it, and another long press takes
/// the star away.
#[test]
fn a_folder_held_in_the_sample_browser_becomes_a_favourite() {
    let user = std::env::temp_dir().join(format!("honeydew-stars-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let breaks = user.join("My Samples").join("Breaks");
    std::fs::create_dir_all(&breaks).unwrap();
    std::fs::write(
        breaks.join("Kick.wav"),
        crate::sample_cache::tests::wav(&[0; 400]),
    )
    .unwrap();
    let mut rig = rig();
    song(&mut rig);
    rig.app.theme.options.roomy_menus = true;
    rig.app.files = crate::project_files::ProjectFiles::on_disk(&user);
    rig.app.navigate(Nav::Open(Overlay::SamplePicker {
        channel: 1,
        pad: Some(0),
    }));
    for _ in 0..12 {
        rig.frame(vec![]);
    }
    let folder = |n: usize| egui::Id::new("preset_picker").with(("folder", n));
    let there = |rig: &Rig, n: usize| rig.ctx.read_response(folder(n)).map(|r| r.rect);
    // The user's own folder lies in the second drawer, MY SAMPLES.
    let drawer = there(&rig, 1).expect("the drawer");
    rig.click(drawer.center());
    for _ in 0..20 {
        rig.frame(vec![]);
    }
    let hold = |rig: &mut Rig, id: egui::Id| {
        let at = rig.ctx.read_response(id).expect("a row").rect.center();
        rig.press(at);
        for _ in 0..30 {
            rig.frame(vec![]);
        }
        rig.release(at);
        rig.frame(vec![]);
        rig.frame(vec![]);
    };
    let row = |n: usize| egui::Id::new("preset_picker").with(("row", n));
    let last = (0..12)
        .rev()
        .find(|&n| rig.ctx.read_response(row(n)).is_some());
    hold(&mut rig, row(last.expect("its row")));
    let path = breaks.to_string_lossy().into_owned();
    assert_eq!(rig.app.settings.favorite_folders, [path]);
    rig.click_id(egui::Id::new("preset_picker").with("back"));
    for _ in 0..20 {
        rig.frame(vec![]);
    }
    // Under the three drawers and the heading its row stands in the note's place now, and leads into it.
    let drawer = there(&rig, 4).expect("a row");
    rig.click(drawer.center());
    for _ in 0..20 {
        rig.frame(vec![]);
    }
    assert!(there(&rig, 4).is_none(), "the folder is open");
    // The way back leads to the start page at once, not through the folders it lies in.
    rig.click_id(egui::Id::new("preset_picker").with("back"));
    for _ in 0..20 {
        rig.frame(vec![]);
    }
    hold(&mut rig, folder(4));
    assert!(rig.app.settings.favorite_folders.is_empty());
    std::fs::remove_dir_all(&user).unwrap();
}

/// The sheets that ask: a question whose answer takes something away, a message, and a long list.
#[test]
fn the_questions_are_written_as_pictures() {
    shot("menu_question", |r| {
        r.app.theme.options.roomy_menus = true;
        r.app.navigate(Nav::Open(Overlay::Message {
            tag: "test",
            lines: vec![
                "Delete the folder Garage Drums?".into(),
                "Its 10 files go to Recently Deleted.".into(),
            ],
            confirm: Some(("Delete".into(), "Keep".into())),
            extra: None,
        }));
    });
    shot("menu_message", |r| {
        r.app.theme.options.roomy_menus = true;
        r.app.navigate(Nav::Open(Overlay::Message {
            tag: "test",
            lines: vec!["The song was exported.".into()],
            confirm: None,
            extra: None,
        }));
    });
}

/// The sample browser opens at half height over the beat; its head pulls it up and, from half height, away.
#[test]
fn the_sample_browser_is_pulled_up_and_away_by_its_head() {
    let mut rig = rig();
    song(&mut rig);
    rig.app.theme.options.roomy_menus = true;
    let open = Overlay::SamplePicker {
        channel: 1,
        pad: Some(0),
    };
    rig.app.navigate(Nav::Open(open.clone()));
    let settle = |rig: &mut Rig| {
        for _ in 0..40 {
            rig.frame(vec![]);
        }
    };
    let pull = |rig: &mut Rig, from: f32, to: f32| {
        let at = |y: f32| pos2(400.0, y);
        rig.press(at(from));
        for i in 1..=6 {
            rig.drag_to(at(from + (to - from) * i as f32 / 6.0));
        }
        rig.release(at(to));
        settle(rig);
    };
    settle(&mut rig);
    // It opens one module high right over the transport, which stays in sight as the song over it does.
    let free = crate::ui::main_screen::deck::free(&rig.ctx).unwrap();
    let u = rig.screen.x / 20.0;
    let head = free.bottom() - crate::ui::split::ONE_U * u + 20.0;
    pull(&mut rig, head, free.top());
    assert_eq!(rig.overlays(), std::slice::from_ref(&open));
    // Now it stands at the top: pulled down it has its own height again, and pulled down once more it goes.
    pull(&mut rig, free.top() + 20.0, head);
    assert_eq!(rig.overlays(), [open]);
    pull(&mut rig, head, free.bottom() - 60.0);
    assert!(rig.overlays().is_empty());
}

/// A phone on its side shows the drum editor's rows beside its block after a song was opened too, which is how the app
/// always starts on a phone: the load made the editor's state anew and forgot it. At the smallest scale as well.
#[test]
fn an_opened_song_keeps_the_drum_editors_layout_on_its_side() {
    for scale in [60, 100, 160, 200] {
        for below in [false, true] {
            let mut r = rig();
            r.app.settings.ui_scale = scale;
            r.app.settings.clip_editor_below = below;
            song(&mut r);
            r.app.song_edited(SongEdit::Replaced, 0);
            r.frame(vec![]);
            drums(&mut r);
            // A phone's size: 2.6 by 5.7 inches, an inch being six times 32 pixels here.
            r.screen = vec2(495.0, 1100.0);
            r.frame(vec![]);
            assert!(!r.app.main_screen.beside, "upright at {scale}");
            // The phone is turned while the editor is open.
            r.screen = vec2(1100.0, 495.0);
            r.frame(vec![]);
            assert!(r.app.main_screen.beside, "{scale} %, below: {below}");
            assert!(r.app.slots.drum_editor.side);
        }
    }
}

/// The piano roll: open over half the view, in the keyboard's place with a note taken hold of, and on its side.
#[test]
fn the_piano_roll_is_written_as_pictures() {
    let roll = |r: &mut Rig| {
        r.app.theme.options.roomy_menus = true;
        r.app.selected_channel = 2;
        r.app.navigate(Nav::Edit(2));
    };
    shot("app_roll", roll);
    shot("app_roll_below", |r| {
        r.app.settings.clip_editor_below = true;
        roll(r);
    });
    shot("app_roll_side", |r| {
        r.screen = vec2(1880.0, 860.0);
        roll(r);
    });
}

/// The piano roll's other pages: the notes' values, the generator with an idea in the clip, its eight ideas and its rules.
#[test]
fn the_piano_rolls_pages_are_written_as_pictures() {
    let page = |r: &mut Rig, page: usize| {
        r.app.theme.options.roomy_menus = true;
        r.app.selected_channel = 2;
        r.app.navigate(Nav::Edit(2));
        (0..4).for_each(|_| r.frame(vec![]));
        r.app.slots.piano_roll.block.opened();
        r.app.slots.piano_roll.block.page = page;
        (0..4).for_each(|_| r.frame(vec![]));
    };
    shot("app_roll_note", |r| page(r, 0));
    shot("app_roll_groove", |r| page(r, 1));
    shot("app_roll_values", |r| page(r, 2));
    shot("app_roll_generate", |r| {
        page(r, 3);
        r.app
            .slots
            .piano_roll
            .rolls
            .get_mut(&2)
            .unwrap()
            .try_idea(130, false);
    });
    shot("app_roll_eight", |r| {
        page(r, 3);
        r.app
            .slots
            .piano_roll
            .rolls
            .get_mut(&2)
            .unwrap()
            .try_idea(130, true);
    });
    shot("app_roll_rules", |r| {
        page(r, 3);
        let roll = r.app.slots.piano_roll.rolls.get_mut(&2).unwrap();
        roll.try_idea(130, false);
        roll.open_rules();
    });
    shot("app_roll_generate_side", |r| {
        r.screen = vec2(1880.0, 860.0);
        page(r, 3);
    });
}

/// The rack in its housing: half open, over an open editor, full and on a phone on its side.
#[test]
fn the_rack_is_written_as_pictures() {
    let open = |r: &mut Rig, half: bool| {
        r.app.settings.rack_half_open = half;
        r.app.selected_channel = 2;
        for id in [0x0e, honeydew_audio::sting::STING] {
            let _ = r.app.song.channels[2].rack.add(id);
        }
        r.app.navigate(Nav::Toggle(Overlay::Rack(2)));
    };
    shot("app_rack_half", |r| open(r, true));
    shot("app_rack_full", |r| open(r, false));
    // On light metal the frame of the wavetable's window is light too.
    shot("app_rack_light", |r| {
        silver(r);
        open(r, false);
    });
    shot("app_rack_side", |r| {
        r.screen = vec2(1880.0, 860.0);
        open(r, true);
    });
}

/// The fields that open a list, on the modules that have the most of them, and on light metal.
#[test]
fn the_list_fields_are_written_as_pictures() {
    let show = |r: &mut Rig, id: u16| {
        r.app.settings.rack_half_open = false;
        r.app.selected_channel = 2;
        let _ = r.app.song.channels[2].rack.add(id);
        let rack = &mut r.app.song.channels[2].rack;
        rack.modules.retain(|m| m.type_id == id);
        r.app.navigate(Nav::Toggle(Overlay::Rack(2)));
    };
    shot("app_fields_mseg", |r| show(r, honeydew_audio::mseg::MSEG));
    shot("app_fields_light", |r| {
        silver(r);
        show(r, honeydew_audio::mseg::MSEG);
    });
}

/// The housing's rim pulls an editor: its own height holds it again, a pull to the bottom closes it, and on the way down
/// and on every opening its rows keep their height, with no frame of giant notes.
#[test]
fn a_housed_editor_is_pulled_by_its_rim_and_opens_fitted() {
    let mut r = rig();
    song(&mut r);
    r.screen = vec2(860.0, 1880.0);
    r.app.navigate(Nav::Edit(2));
    let settle = |r: &mut Rig| {
        for _ in 0..40 {
            r.frame(vec![]);
        }
    };
    settle(&mut r);
    let rim = |r: &Rig| {
        let id = egui::Id::new("editor_rim");
        r.ctx.read_response(id).expect("the rim").rect.center()
    };
    let row = |r: &Rig| {
        let rolls = &r.app.slots.piano_roll.rolls;
        rolls.values().next().expect("a roll").row_height()
    };
    let pull = |r: &mut Rig, by: f32, fitted: f32| {
        let from = rim(r);
        r.press(from);
        for i in 1..=40 {
            r.drag_to(from + vec2(0.0, by * i as f32 / 40.0));
            assert_eq!(row(r), fitted, "the rows keep their height");
        }
        r.release(from + vec2(0.0, by));
    };
    let (home, fitted, u) = (rim(&r).y, row(&r), r.app.u_px);
    pull(&mut r, 3.0 * u, fitted);
    settle(&mut r);
    assert!(rim(&r).y > home + 2.0 * u);
    let back = home - rim(&r).y + 0.4 * u;
    pull(&mut r, back, fitted);
    settle(&mut r);
    assert!((rim(&r).y - home).abs() < 1.5, "{} {home}", rim(&r).y);
    // Down to the bottom it closes; opened again it is fitted from its first frame on.
    pull(&mut r, 1880.0 - home - 3.0 * u, fitted);
    settle(&mut r);
    assert!(matches!(r.app.nav.view, View::Playlist));
    r.app.navigate(Nav::Edit(2));
    for frame in 0..40 {
        r.frame(vec![]);
        assert!(
            (row(&r) - fitted).abs() < 0.02,
            "{frame}: {} {fitted}",
            row(&r)
        );
    }
    assert!((rim(&r).y - home).abs() < 1.5);
}

/// The editors with a loop set, which runs to the screen's edge, and the views that stand between the plate and the bar.
#[test]
fn loops_and_the_other_views_are_written_as_pictures() {
    let looped = |r: &mut Rig| {
        for c in [1, 2] {
            r.app.song.channels[c].lanes[0].clips[0].loop_len_beats = 2.0;
        }
        r.app.song.play_loop = Some((256, 9000));
    };
    shot("app_loop_roll", |r| {
        looped(r);
        r.app.navigate(Nav::Edit(2));
    });
    shot("app_loop_drums", |r| {
        looped(r);
        r.app.navigate(Nav::Edit(1));
    });
}

/// A phone turned with the piano roll open: the rows are fitted to the new shape, as if it had opened there.
#[test]
fn a_turned_phone_fits_the_open_editor_afresh() {
    let row = |turned: bool| {
        let mut r = rig();
        song(&mut r);
        // The keys away, as an editor puts them when it opens upright.
        r.app.settings.preferred_kbd_size = 0.0;
        (0..30).for_each(|_| r.frame(vec![]));
        let side = vec2(1880.0, 860.0);
        if !turned {
            r.screen = side;
        }
        r.app.navigate(Nav::Edit(2));
        (0..30).for_each(|_| r.frame(vec![]));
        r.screen = side;
        (0..30).for_each(|_| r.frame(vec![]));
        let rolls = &r.app.slots.piano_roll.rolls;
        rolls.values().next().expect("a roll").row_height()
    };
    let (a, b) = (row(true), row(false));
    assert!((a - b).abs() < 0.02, "{a} {b}");
}

/// Whatever stood open before, an editor opens at its one height with the keys away; its block pushes it up, so that the
/// grid keeps its rows; and EDITOR in the transport opens and closes it.
#[test]
fn every_editor_opens_as_high_as_it_needs_and_its_block_pushes_it_up() {
    let mut r = rig();
    song(&mut r);
    let settle = |r: &mut Rig| (0..60).for_each(|_| r.frame(vec![]));
    let rim = |r: &Rig| {
        let rim = r.ctx.read_response(egui::Id::new("editor_rim"));
        rim.expect("the rim").rect.center().y
    };
    let editor = egui::Id::new(("transport", "editor"));
    settle(&mut r);
    // The keyboard is open.
    r.open_keys();
    settle(&mut r);
    let tall = |r: &Rig| r.app.settings.preferred_kbd_size;
    assert!(tall(&r) > 5.0, "{}", tall(&r));
    r.app.selected_channel = 2;
    r.click_id(editor);
    settle(&mut r);
    assert!(matches!(r.app.nav.view, View::PianoRoll(2)));
    let home = rim(&r);
    assert!(tall(&r) < 3.0, "the keys are away");
    // Never the whole screen, and never a slit.
    assert!((0.2..0.6).contains(&(home / 1880.0)), "{home}");
    picture(&mut r, "app_editor_home");
    // The drums stand as high as their rows: fewer sounds stand lower, and nothing is left empty under them.
    let drums = |r: &mut Rig, n: usize| {
        r.app.navigate(Nav::Show(View::Playlist));
        settle(r);
        let kit = r.app.song.channels[1].drum_kit.as_mut().expect("a kit");
        kit.slots.truncate(n);
        r.app.navigate(Nav::Edit(1));
        settle(r);
        rim(r)
    };
    let all = drums(&mut r, 16);
    picture(&mut r, "app_drums_all");
    let four = drums(&mut r, 4);
    picture(&mut r, "app_drums_four");
    assert!(four > all + 4.0 * r.app.u_px, "{all} {four}");
    // A new kit with two sounds, one or none stands lower still, never over the whole view.
    for clip in &mut r.app.song.channels[1].lanes[0].clips {
        clip.events.clear();
    }
    let mut above = four;
    for n in [2, 1, 0] {
        let now = drums(&mut r, n);
        match n {
            0 => assert!((now - above).abs() < 1.5, "one row's room to add the first"),
            _ => assert!(now > above + r.app.u_px, "{n}: {above} {now}"),
        }
        if n == 1 {
            picture(&mut r, "app_drums_one");
        }
        above = now;
        // Its block opened with it, on the sample; folded away, the editor sinks.
        r.app.slots.drum_editor.step.deck.fold(false, 0.0);
        settle(&mut r);
        assert!(rim(&r) > now + 4.0 * r.app.u_px, "{n}: {now} {}", rim(&r));
    }
    r.app.navigate(Nav::Edit(2));
    settle(&mut r);
    assert!((rim(&r) - home).abs() < 1.5, "{} {home}", rim(&r));
    r.click_id(editor);
    settle(&mut r);
    assert!(matches!(r.app.nav.view, View::Playlist));
    r.app.navigate(Nav::Edit(2));
    settle(&mut r);
    assert!((rim(&r) - home).abs() < 1.5, "{} {home}", rim(&r));
    // The block opens under the grid and takes it nothing.
    let grid = |r: &Rig| {
        let grid = r
            .ctx
            .read_response(egui::Id::new("piano_roll").with("grid"));
        grid.expect("the grid").rect.height()
    };
    let was = grid(&r);
    let tabs = egui::Id::new("piano_roll").with("block").with("tabs");
    let rail = r.ctx.read_response(tabs).expect("the tabs").rect;
    r.click(rail.left_center() + vec2(rail.width() / 6.0, 0.0));
    settle(&mut r);
    let (up, now) = (home - rim(&r), grid(&r));
    picture(&mut r, "app_editor_block");
    assert!(up > 2.0 * r.app.u_px, "{up}");
    assert!((now - was).abs() < 2.0, "{was} {now}");
}

/// The picked clip's grips are the frame itself, thicker where it is pulled; repeating is a small key in its title.
#[test]
fn the_clips_grips_lengthen_and_repeat_it() {
    let mut r = rig();
    song(&mut r);
    let settle = |r: &mut Rig| (0..12).for_each(|_| r.frame(vec![]));
    settle(&mut r);
    let id = egui::Id::new(("clip", 2usize, 0usize, 1));
    let rect = |r: &Rig| r.ctx.read_response(id).expect("the clip").rect;
    let at = rect(&r).center();
    r.click(at);
    settle(&mut r);
    (0..60).for_each(|_| r.frame(vec![]));
    picture(&mut r, "app_clip_grips");
    let long = |r: &Rig| {
        let c = &r.app.song.channels[2].lanes[0].clips[0];
        (c.visible_ticks(), c.loop_len_beats)
    };
    let (was, _) = long(&r);
    let clip = rect(&r);
    let pull = |r: &mut Rig, from: egui::Pos2, by: f32| {
        r.press(from);
        for k in 1..=10 {
            r.drag_to(from + vec2(by * k as f32 / 10.0, 0.0));
        }
        r.release(from + vec2(by, 0.0));
        (0..30).for_each(|_| r.frame(vec![]));
    };
    let end = egui::pos2(clip.right(), clip.top() + 0.62 * clip.height());
    pull(&mut r, end, clip.width());
    assert!(
        (long(&r).0 - 2.0 * was).abs() < 0.01,
        "{:?} {was}",
        long(&r)
    );
    // The key repeats what it is now.
    let clip = rect(&r);
    let u = r.app.u_px / r.ctx.pixels_per_point();
    let key = clip.right_top() + vec2(-0.45 * u, 0.36 * u);
    let (was, _) = long(&r);
    pull(&mut r, key, clip.width());
    let (now, looped) = long(&r);
    assert!(now > 1.5 * was, "{now} {was}");
    assert!(looped * 128.0 <= was + 0.01, "{looped} {was}");
    picture(&mut r, "app_clip_repeated");
}

/// The mixer in the housing over the song and pulled up, and the tempo's plate.
#[test]
fn the_mixer_and_the_tempo_are_written_as_pictures() {
    let mut r = rig();
    song(&mut r);
    r.app.navigate(Nav::Show(View::Mixer));
    for _ in 0..4 {
        r.frame(vec![]);
    }
    picture(&mut r, "app_mixer");
    // Pulled up all the way it shows what is in the racks.
    let split = &mut r.app.main_screen.split;
    assert!(split.target > 0.3, "it leaves the song in sight");
    split.target = 0.0;
    r.app.main_screen.fitted.as_mut().unwrap().1 = false;
    for _ in 0..4 {
        r.frame(vec![]);
    }
    picture(&mut r, "app_mixer_full");
    // A module's row leads to its card in the rack.
    let id = r.app.song.channels[2].rack.modules[0].instance_id;
    r.app.slots.mixer.asked = Some(crate::ui::mixer::housed::Asked::Rack(2, id));
    r.frame(vec![]);
    assert_eq!(r.app.nav.overlays, [Overlay::Rack(2)]);
    r.app.navigate(Nav::Close);
    r.app.navigate(Nav::Collapse);
    r.app.navigate(Nav::Open(Overlay::TempoEditor));
    for _ in 0..4 {
        r.frame(vec![]);
    }
    picture(&mut r, "app_tempo");
}

/// A finger works the mixer in the housing: its fader, its keys, the row of strips and the rim's keys; and it pulls the
/// tempo's scale.
#[test]
fn a_finger_works_the_mixer_and_the_tempos_scale() {
    use crate::ui::mixer::housed;
    let mut r = rig();
    song(&mut r);
    for _ in 0..8 {
        let mut c = r.app.song.channels[3].clone();
        c.id = 40 + r.app.song.channels.len() as i32;
        r.app.song.channels.push(c);
    }
    let settle = |r: &mut Rig| (0..40).for_each(|_| r.frame(vec![]));
    r.app.navigate(Nav::Show(View::Mixer));
    settle(&mut r);
    // The ids are the classic mixer's: (channel, param) in the view's.
    let find = |r: &Rig, i: usize, leaf: u32| {
        let all = r.app.slots.mixer.placed.iter();
        let mut of = all.filter(|p| p.0 == (i, leaf));
        of.next().map(|p| p.1)
    };
    let fader = find(&r, 2, 0).expect("a fader");
    let unity = r.app.song.channels[2].params.0[0];
    let u = r.app.u_px / r.ctx.pixels_per_point();
    let cap = egui::pos2(fader.right() - 0.6 * u, fader.center().y);
    r.press(cap);
    for k in 1..=5 {
        r.drag_to(cap + vec2(0.0, k as f32 * 0.6 * u));
    }
    r.release(cap + vec2(0.0, 3.0 * u));
    settle(&mut r);
    let level = r.app.song.channels[2].params.0[0];
    assert!(level < unity - 0.1, "{unity} {level}");
    let mute = find(&r, 2, 2).expect("M");
    r.click(mute.center());
    r.frame(vec![]);
    assert!(r.app.song.channels[2].params.0[2] > 0.5);
    // A tap on the name makes the track the current one, and a sideways pull there slides the row.
    let place = find(&r, 1, housed::EQ_WINDOW)
        .expect("its equalizer")
        .center_top()
        - vec2(0.0, 0.6 * u);
    r.click(place);
    settle(&mut r);
    assert_eq!(r.app.selected_channel, 1);
    r.press(place + vec2(8.0 * u, 0.0));
    for k in 1..=10 {
        r.drag_to(place + vec2((8.0 - 0.8 * k as f32) * u, 0.0));
    }
    r.release(place);
    assert!(
        r.app.slots.mixer.scroll > 4.0 * u,
        "{}",
        r.app.slots.mixer.scroll
    );
    settle(&mut r);
    // The master stands still.
    assert!(find(&r, 0, 0).is_some_and(|m| m.left() < 1.0 * u));
    r.app.slots.mixer.asked = Some(crate::ui::mixer::housed::Asked::Close);
    r.frame(vec![]);
    assert_eq!(r.app.nav.view, View::Playlist);
    settle(&mut r);

    r.app.navigate(Nav::Open(Overlay::TempoEditor));
    settle(&mut r);
    let scale = r
        .ctx
        .read_response(egui::Id::new("tempo_editor").with("scale"));
    let at = scale.expect("the scale").rect.center();
    let (was, steps) = (r.app.song.tempo_bpm, r.app.history.steps());
    r.press(at);
    for k in 1..=6 {
        r.drag_to(at - vec2(0.55 * u * k as f32, 0.0));
    }
    r.release(at - vec2(3.3 * u, 0.0));
    settle(&mut r);
    let now = r.app.song.tempo_bpm;
    assert!(now > was + 6.0 && now < was + 12.0, "{was} {now}");
    assert_eq!(r.app.history.steps(), steps + 1);
    let key = |r: &Rig, name: &str| {
        let key = r
            .ctx
            .read_response(egui::Id::new("tempo_editor").with(name));
        key.expect("a key").rect.center()
    };
    let minus = key(&r, "-10");
    r.click(minus);
    settle(&mut r);
    assert!((r.app.song.tempo_bpm - (now - 10.0)).abs() < 1.0);
    let close = key(&r, "close");
    r.click(close);
    settle(&mut r);
    assert!(r.app.nav.overlays.is_empty());
}

/// The heights everything stands at, in the look of a few themes (build 4).
#[test]
fn the_solid_themes_are_written_as_pictures() {
    for (id, name) in [
        (9, "graphite"),
        (22, "silver"),
        (24, "cream"),
        (28, "forest"),
        (23, "white"),
        (26, "espresso"),
    ] {
        let mut r = rig();
        r.app.settings.theme = id;
        r.app.theme = crate::theme::theme_by_id(id);
        r.app.theme.options.roomy_menus = true;
        song(&mut r);
        r.app.navigate(Nav::Show(View::Mixer));
        for _ in 0..40 {
            r.frame(vec![]);
        }
        picture(&mut r, &format!("theme_{name}_mixer"));
        if id == 9 {
            let h = r.app.main_screen.view_h;
            let u = r.app.u_px / r.ctx.pixels_per_point();
            r.app.main_screen.split.target = 1.0 - crate::ui::split::TWO_U * u / h;
            r.app.main_screen.fitted.as_mut().unwrap().1 = false;
            for _ in 0..40 {
                r.frame(vec![]);
            }
            picture(&mut r, "app_mixer_two");
        }
        r.app.navigate(Nav::Collapse);
        r.app.navigate(Nav::Toggle(Overlay::Rack(2)));
        for _ in 0..40 {
            r.frame(vec![]);
        }
        picture(&mut r, &format!("theme_{name}_rack"));
    }
}

/// THEMES: a tap on the theme in SETTINGS opens the gallery, a tap on a device puts it in use, EDIT opens the editor,
/// whose changes apply at once, and what is not saved stays among the user's own.
#[test]
fn themes_are_picked_and_made_on_a_page_of_their_own() {
    let mut r = rig();
    song(&mut r);
    r.app.settings.theme = 9;
    r.app
        .navigate(Nav::Open(Overlay::MainMenu(views::MenuTab::Settings)));
    let settle = |r: &mut Rig| {
        for _ in 0..14 {
            r.frame(vec![]);
        }
    };
    settle(&mut r);
    r.click_id(egui::Id::new("settings_tab").with("quick").with(0usize));
    settle(&mut r);
    assert_eq!(
        r.overlays(),
        [Overlay::MainMenu(views::MenuTab::ThemeCreator)]
    );
    picture(&mut r, "themes_gallery");
    let desk = egui::Id::new("theme_desk");
    r.click_id(desk.with("gallery").with(22u32));
    settle(&mut r);
    assert_eq!(r.app.settings.theme, 22);
    assert!(r.app.settings.custom_theme.is_empty());
    r.click_id(desk.with("gallery").with("keys").with(0usize));
    settle(&mut r);
    let editor = desk.with("editor");
    let mut look = r.app.theme.look.clone().unwrap();
    for (k, name) in ["housing", "controls", "displays", "colours"]
        .into_iter()
        .enumerate()
    {
        r.click_id(editor.with("tabs").with(k));
        settle(&mut r);
        picture(&mut r, &format!("themes_editor_{name}"));
        let change = [
            editor.with(0usize).with(("metal", 8usize)),
            editor.with(1usize).with("knobs").with(2usize),
            editor.with(2usize).with("glass").with(2usize),
            editor.with(3usize).with(("palette", 5usize)),
        ][k];
        r.click_id(change);
        settle(&mut r);
        let now = r.app.theme.look.clone().unwrap();
        assert_ne!(now, look, "{name}");
        look = now;
    }
    picture(&mut r, "themes_editor_neon");
    assert_eq!(r.app.theme.name, "My Silver Deck");
    r.click_id(desk.with("back"));
    settle(&mut r);
    picture(&mut r, "themes_gallery_own");
    assert_eq!(r.app.theme.look.as_ref(), Some(&look));

    // DELETE asks first; then the theme is gone, and the finished one it was made from is in use again.
    let gallery = desk.with("gallery");
    for (row, there) in [(2_usize, true), (1, false)] {
        r.click_id(gallery.with("delete"));
        settle(&mut r);
        assert!(matches!(r.overlays().last(), Some(Overlay::Message { .. })));
        if there {
            picture(&mut r, "themes_delete");
        }
        r.click_id(egui::Id::new("message").with((0_usize, row)));
        settle(&mut r);
        assert_eq!(!r.app.settings.custom_theme.is_empty(), there);
    }
    assert_eq!(r.app.theme.name, "Silver Deck");
    assert!(r.ctx.read_response(gallery.with("delete")).is_none());

    // Another font writes the whole app at once.
    for n in 0..crate::fonts::NAMES.len() {
        r.click_id(gallery.with(("font", n)));
        settle(&mut r);
        assert_eq!(usize::from(r.app.settings.font), n);
        picture(&mut r, &format!("themes_font_{n}"));
    }
    // A key of the transport puts the page away and opens what it is for.
    r.click_id(desk.with("back"));
    settle(&mut r);
    assert_eq!(r.overlays(), [Overlay::MainMenu(views::MenuTab::Settings)]);
}

/// The track heads' lights and fader, the mixer with full racks, and the plates of a track and a part, in the theme the
/// owner uses.
#[test]
fn heads_full_racks_and_plates_are_written_as_pictures() {
    use honeydew_audio::device::{ModuleKey, ModuleMeter};
    let mut r = rig();
    r.app.settings.theme = 10;
    r.app.theme = crate::theme::theme_by_id(10);
    r.app.theme.options.roomy_menus = true;
    song(&mut r);
    let level = |channel, l: f32, rr: f32| ModuleMeter {
        key: ModuleKey {
            channel,
            instance_id: 0,
        },
        value: honeydew_audio::MeterSnapshot {
            peak_left: l,
            peak_right: rr,
            ..Default::default()
        },
        analysis: Vec::new(),
    };
    r.rec.0.borrow_mut().meters = vec![
        level(0, 0.9, 0.7),
        level(1, 0.5, 0.3),
        level(2, 0.25, 0.32),
        level(3, 1.3, 0.8),
    ];
    let settle = |r: &mut Rig| (0..40).for_each(|_| r.frame(vec![]));
    // The audio starts with the first touch.
    r.click(pos2(600.0, 1500.0));
    settle(&mut r);
    picture(&mut r, "next_heads");
    r.app.main_screen.column = (1.0, 1.0);
    settle(&mut r);
    picture(&mut r, "next_heads_open");
    r.app.main_screen.column = (0.0, 0.0);

    // More modules than the trough has places.
    let module = r.app.song.channels[2].rack.modules[0].clone();
    for k in 0..7 {
        let mut more = module.clone();
        more.instance_id = 100 + k;
        r.app.song.channels[2].rack.modules.push(more);
    }
    r.app.navigate(Nav::Show(View::Mixer));
    settle(&mut r);
    picture(&mut r, "next_mixer");
    r.app.main_screen.split.target = 0.0;
    r.app.main_screen.fitted.as_mut().unwrap().1 = false;
    settle(&mut r);
    picture(&mut r, "next_mixer_full");
    r.app.navigate(Nav::Collapse);
    settle(&mut r);

    let name = r.app.song.channels[2].name.clone();
    r.app
        .navigate(Nav::Open(Overlay::ChannelSettings { channel: 2, name }));
    settle(&mut r);
    picture(&mut r, "next_track");
    r.app.navigate(Nav::Close);
    settle(&mut r);
    r.app.main_screen.track_menu = Some((2, 0, pos2(200.0, 400.0)));
    settle(&mut r);
    picture(&mut r, "next_track_menu");
    r.app.main_screen.track_menu = None;
    settle(&mut r);
    let id = egui::Id::new(("clip", 2usize, 0usize, 1));
    let at = r.ctx.read_response(id).expect("the clip").rect.center();
    r.click(at);
    settle(&mut r);
    picture(&mut r, "next_clip_menu");
}

/// The keys coming up over a mixer that fills the view cover its modules, which stay where they are; and between its
/// places the mixer goes smoothly, its foot at the transport all the time.
#[test]
fn the_mixer_stays_behind_the_keys_and_moves_in_one_piece() {
    use crate::ui::mixer::housed::TROUGH;
    let mut r = rig();
    song(&mut r);
    r.app.theme.options.roomy_menus = true;
    r.app.settings.half_open_editors = true;
    let settle = |r: &mut Rig| (0..40).for_each(|_| r.frame(vec![]));
    for c in [1, 2, 2, 2, 2, 2, 2, 3] {
        let mut more = r.app.song.channels[2].rack.modules[0].clone();
        let modules = &mut r.app.song.channels[c].rack.modules;
        more.instance_id = 100 + modules.len() as i32;
        modules.push(more);
    }
    r.app.navigate(Nav::Show(View::Mixer));
    settle(&mut r);
    let at = |r: &Rig, leaf| {
        let placed = &r.app.slots.mixer.placed;
        placed.iter().find(|p| p.0 == (2, leaf)).unwrap().1
    };
    let mute = crate::ui::mixer::MUTE;
    let half = at(&r, mute).bottom();
    let edge = |r: &Rig| r.app.main_screen.split.f * r.app.main_screen.view_h;
    r.app.main_screen.fitted.as_mut().unwrap().1 = false;
    // Up and down again: the controls' foot never goes under the place it had, nor does it jump.
    let mut last = half;
    let up = r.app.main_screen.split.target;
    for target in [0.0, up] {
        r.app.main_screen.split.target = target;
        for k in 0..40 {
            let was = edge(&r);
            r.frame(vec![]);
            let (now, way) = (at(&r, mute).bottom(), (edge(&r) - was).abs());
            assert!(now <= half + 1.0, "{target} {k}: {now} under {half}");
            assert!((now - last).abs() < way + 1.5, "{target} {k}: {last} {now}");
            last = now;
        }
    }
    assert!((last - half).abs() < 1.0);
    // Two modules high.
    let screen = &mut r.app.main_screen;
    let m = crate::metrics::Metrics::new(&r.ctx, r.app.settings.ui_scale);
    let full = r.app.slots.mixer.home.expect("its height");
    let two = crate::ui::mixer::housed::two_devices(full, &m).expect("room for two");
    screen.split.target = 1.0 - two / screen.view_h;
    settle(&mut r);
    picture(&mut r, "next_mixer_two");
    r.app.main_screen.split.target = 0.0;
    settle(&mut r);
    let (trough, fader) = (at(&r, TROUGH), at(&r, crate::ui::mixer::FADER));
    assert!(trough.is_positive());
    // A finger pulls the transport up over it.
    settle(&mut r);
    let from = pos2(384.0, 1790.0);
    r.press(from);
    let low = r.app.main_screen.panel.unwrap();
    for (k, h) in [150.0, 400.0, 650.0, 800.0].into_iter().enumerate() {
        for part in 1..=10 {
            let before = [0.0, 150.0, 400.0, 650.0][k];
            r.drag_to(from - vec2(0.0, before + (h - before) * part as f32 / 10.0));
        }
        let now = r.app.main_screen.panel.unwrap();
        assert!(now > low + 0.5 * h, "{h}: {low} {now}");
        let now = at(&r, TROUGH);
        if now.is_positive() {
            let same = |a: egui::Rect, b: egui::Rect| {
                a.min.distance(b.min) < 0.1 && a.max.distance(b.max) < 0.1
            };
            assert!(same(now, trough), "{h}: {now} {trough}");
            assert!(same(at(&r, crate::ui::mixer::FADER), fader), "{h}");
        }
        if k == 1 {
            super::audio_tools::picture_held(&mut r, "next_mixer_keys");
        }
    }
}

/// The keys or the pads under the transport with one struck, on the metal of theme `theme`.
fn struck(name: &str, theme: u32, (channel, piano): (usize, bool), at: egui::Vec2) {
    let mut r = rig();
    song(&mut r);
    r.app.settings.theme = theme;
    r.app.theme = crate::theme::theme_by_id(theme);
    r.app.theme.options.roomy_menus = true;
    r.app.settings.piano_keys = piano;
    r.app.selected_channel = channel;
    let settle = |r: &mut Rig| (0..40).for_each(|_| r.frame(vec![]));
    settle(&mut r);
    r.click_id(egui::Id::new(("transport", "keyboard_settings")));
    settle(&mut r);
    // The keys' area.
    let key = egui::Id::new(("transport", "editor"));
    let bar = r.ctx.read_response(key).expect("the bar").rect.bottom();
    let area = egui::Rect::from_min_max(pos2(0.0, bar + 20.0), r.screen.to_pos2());
    r.press(area.lerp_inside(at));
    settle(&mut r);
    super::audio_tools::picture_held(&mut r, name);
}

#[test]
fn the_keys_are_part_of_the_housing() {
    struck("next_keys_dark", 9, (2, false), vec2(0.45, 0.85));
    struck("next_keys_light", 10, (2, false), vec2(0.45, 0.85));
    struck("next_piano_dark", 9, (2, true), vec2(0.4, 0.3));
}

#[test]
fn the_pads_are_part_of_the_housing() {
    struck("next_pads_dark", 9, (1, false), vec2(0.4, 0.3));
    struck("next_pads_light", 10, (1, false), vec2(0.4, 0.3));
}

/// The housing on a phone with rounded corners: what lies in them is rounded with them.
#[test]
fn the_housing_follows_the_screens_corners() {
    let size = rig().screen;
    crate::corners::round_all(egui::Rect::from_min_size(egui::Pos2::ZERO, size), 56.0);
    struck("corner_pads", 22, (1, false), vec2(0.4, 0.3));
    struck("corner_pads_dark", 9, (1, false), vec2(0.4, 0.3));
}

/// Automation in the playlist, drawn, stepped and over notes; and a clip's keys beside open track heads, where the grid is
/// narrower than their row: they lie over the heads and work.
#[test]
fn automation_clips_and_a_clips_keys_beside_open_heads() {
    use crate::song::{AutomationTarget, Lane, LaneKind};
    let mut r = rig();
    song(&mut r);
    let settle = |r: &mut Rig| (0..40).for_each(|_| r.frame(vec![]));
    let point = |pos, value| Event::Automation {
        pos,
        value,
        control: true,
    };
    let sweep = (0..=64).map(|i| {
        let x = i as f32 / 64.0;
        point(i * 16, 0.5 - 0.45 * (x * 9.0).cos() * (1.0 - 0.5 * x))
    });
    let steps = [(0, 0.2), (128, 0.8), (256, 0.45), (512, 1.0), (768, 0.1)];
    let steps = steps.map(|(pos, v)| point(pos, v)).to_vec();
    for (c, events, label) in [
        (2, sweep.collect::<Vec<_>>(), "Cutoff"),
        (3, steps, "Volume"),
    ] {
        let mut lane = Lane::new(LaneKind::Automation);
        // One of a module's param, one of the track's own.
        let module = (r.app.song.channels[c].rack.modules)
            .first()
            .map_or(0, |i| i.instance_id);
        lane.label = label.into();
        lane.target = Some(AutomationTarget {
            instance_id: if c == 2 { module } else { 0 },
            param: 0,
        });
        if c == 2 {
            let label = r.app.song.channels[c].automation_label(lane.target.expect("a target"));
            lane.label = label.expect("a module's param");
        }
        lane.add_clip(0, 8.0).events = events;
        r.app.song.channels[c].lanes.push(lane);
    }
    settle(&mut r);
    picture(&mut r, "next_automation");
    r.app.main_screen.column = (1.0, 1.0);
    settle(&mut r);
    picture(&mut r, "next_automation_heads");
    r.app.main_screen.column = (0.0, 0.0);
    let lane = r.app.song.channels[2].lanes.len() - 1;
    let id = r.app.song.channels[2].lanes[lane].clips[0].id;
    r.app.settings.navigator_bar = true;
    r.app.navigate(Nav::EditClip(crate::ui::preview::ClipKey {
        channel: 2,
        lane,
        id,
    }));
    settle(&mut r);
    picture(&mut r, "next_automation_editor");
    // Single points.
    let lane = r.app.song.channels[3].lanes.len() - 1;
    let id = r.app.song.channels[3].lanes[lane].clips[0].id;
    r.app.navigate(Nav::EditClip(crate::ui::preview::ClipKey {
        channel: 3,
        lane,
        id,
    }));
    settle(&mut r);
    picture(&mut r, "look_points");
    // Steps, as DRAW makes them: bars, one of them chosen.
    let heights = [0.3, 0.55, 0.8, 0.4, 0.9, 0.2, 0.65, 0.5];
    let all =
        (heights.iter().zip(0u32..)).flat_map(|(&v, k)| [point(k * 64, v), point(k * 64 + 63, v)]);
    r.app.song.channels[3].lanes[lane].clips[0].events = all.collect();
    settle(&mut r);
    picture(&mut r, "look_steps");
}

/// On a phone, whose width is 14 or 15 U, a clip's keys show beside open track heads too, where the grid is narrower than
/// their row: they lie over the heads, and work.
#[test]
fn a_clips_keys_show_beside_open_heads() {
    for (width, picture_of) in [(392.0, Some("next_clip_heads")), (330.0, None)] {
        let mut r = rig();
        r.screen = egui::vec2(width, 850.0);
        song(&mut r);
        let settle = |r: &mut Rig| (0..40).for_each(|_| r.frame(vec![]));
        r.app.main_screen.column = (1.0, 1.0);
        settle(&mut r);
        let id = egui::Id::new(("clip", 2usize, 0usize, 1));
        let clip = r.ctx.read_response(id).expect("the clip").rect;
        let at = pos2(clip.left() + 40.0, clip.center().y);
        // The first tap only selects it (owner); the second brings its keys.
        r.click(at);
        settle(&mut r);
        let none = r.ctx.read_response(egui::Id::new(("clip_button", 0usize)));
        assert!(none.is_none(), "the first tap");
        r.click(at);
        settle(&mut r);
        let key = |r: &Rig, i: usize| {
            let key = r.ctx.read_response(egui::Id::new(("clip_button", i)));
            key.expect("the clip's keys show").rect
        };
        let (first, last) = (key(&r, 0), key(&r, 5));
        // A tap while they show deselects the clip; two more bring them back.
        r.click(at);
        settle(&mut r);
        assert!(
            r.ctx
                .read_response(egui::Id::new(("clip_button", 0usize)))
                .is_none()
        );
        for _ in 0..2 {
            r.click(at);
            settle(&mut r);
        }
        assert!(
            first.left() >= 0.0 && last.right() <= width,
            "{first:?} {last:?}"
        );
        assert!(first.left() < clip.left(), "over the heads");
        r.click(key(&r, 1).center());
        settle(&mut r);
        let clips = r.app.song.channels[2].lanes[0].clips.len();
        assert_eq!(clips, 2, "Duplicate");
        if let Some(name) = picture_of {
            r.click(at);
            settle(&mut r);
            r.click(at);
            settle(&mut r);
            picture(&mut r, name);
        }
    }
}

/// The map stands on the transport, whatever is open over it, and takes its room from what stands above (owner).
#[test]
fn the_map_stands_on_the_transport_under_every_editor_and_the_rack() {
    let mut r = rig();
    song(&mut r);
    let settle = |r: &mut Rig| (0..40).for_each(|_| r.frame(vec![]));
    let map = |r: &Rig| r.ctx.read_response(egui::Id::new("navigator_bar"));
    // The keys away, as an editor puts them.
    r.app.settings.preferred_kbd_size = 0.0;
    settle(&mut r);
    assert!(map(&r).is_none(), "off");
    r.app.settings.navigator_bar = true;
    settle(&mut r);
    let at = map(&r).expect("the map").rect;
    for nav in [
        Nav::Edit(2),
        Nav::Collapse,
        Nav::Show(View::Mixer),
        Nav::Collapse,
        Nav::Open(Overlay::Rack(2)),
    ] {
        r.app.navigate(nav.clone());
        settle(&mut r);
        assert_eq!(map(&r).expect("the map").rect, at, "{nav:?}");
    }
}

/// A phone's songs, for the pictures of SONGS.
struct Songs;

impl crate::ui::main_menu::SongLibrary for Songs {
    fn list(
        &self,
        folder: Option<&std::path::Path>,
    ) -> std::io::Result<Vec<crate::ui::main_menu::SongEntry>> {
        let day = 86_400;
        let now = crate::project_files::now_secs() as u64 / day * day + 15 * 3600;
        let entry = |name: &str, ago: Option<u64>| crate::ui::main_menu::SongEntry {
            name: name.into(),
            path: folder.unwrap_or(std::path::Path::new("")).join(name),
            is_folder: ago.is_none(),
            recency: now - ago.unwrap_or(0) * day,
        };
        Ok(match folder {
            Some(_) => vec![
                entry("Night Drive.flm", Some(2)),
                entry("Slow Rain.flm", Some(40)),
            ],
            None => vec![
                entry("Demo Songs", None),
                entry("Album 2026", None),
                entry("Basement Dub.flm", Some(0)),
                entry("Cold Coffee.flm", Some(1)),
                entry("Lantern.flm", Some(6)),
                entry("Lantern stems.zip", Some(6)),
                entry("Old Tape.wav", Some(75)),
                entry("Paper Moon.flm", Some(120)),
                entry("Sketch 14.flm", Some(200)),
            ],
        })
    }

    fn read(&self, _: &std::path::Path) -> std::io::Result<Vec<u8>> {
        Err(std::io::ErrorKind::NotFound.into())
    }

    fn store(&mut self, _: &str, _: &[u8]) -> std::io::Result<()> {
        Ok(())
    }

    fn places(&self) -> Vec<PathBuf> {
        vec!["Demo Songs".into()]
    }

    fn user_folder(&self) -> Option<PathBuf> {
        Some("Honeydew".into())
    }
}

/// The menu's PROJECT and SONGS pages in the housing's look, on a phone upright and on its side: what stands in them, a
/// folder, a selection and a song's own menu.
#[test]
fn the_menus_project_and_songs_are_written_as_pictures() {
    menu_pictures(false);
}

/// The song, a rack and the mixer in each of the fonts.
#[test]
fn every_font_on_the_song_and_the_mixer_is_a_picture() {
    let mut r = rig();
    r.app.settings.theme = 9;
    song(&mut r);
    for n in 0..crate::fonts::NAMES.len() {
        r.app.settings.font = n as u8;
        picture(&mut r, &format!("font_{n}_song"));
    }
    r.app.navigate(Nav::Show(views::View::Mixer));
    (0..14).for_each(|_| r.frame(vec![]));
    for n in 0..crate::fonts::NAMES.len() {
        r.app.settings.font = n as u8;
        picture(&mut r, &format!("font_{n}_mixer"));
    }
}

#[test]
fn a_phone_on_its_side_menus_project_and_songs_are_pictures() {
    menu_pictures(true);
}

fn menu_pictures(side: bool) {
    let settle = |r: &mut Rig| (0..40).for_each(|_| r.frame(vec![]));
    let open = |tab| {
        let mut r = if side { phone_on_its_side() } else { rig() };
        song(&mut r);
        r.app.song.title = "Basement Dub".into();
        r.app.files.library = Box::new(Songs);
        r.app.navigate(Nav::Open(Overlay::MainMenu(tab)));
        settle(&mut r);
        r
    };
    let name = |n: &str| format!("next_menu_{n}{}", if side { "_side" } else { "" });
    picture(&mut open(views::MenuTab::Project), &name("project"));
    let mut r = open(views::MenuTab::Songs);
    picture(&mut r, &name("songs"));
    let row = |n: &str| egui::Id::new("main_menu_songs").with(("row", PathBuf::from(n)));
    let more = |n: &str| egui::Id::new("main_menu_songs").with(("more", PathBuf::from(n)));
    r.click_id(more("Album 2026"));
    settle(&mut r);
    let menu = egui::Id::new("main_menu_songs").with("options");
    let item = r.ctx.read_response(menu.with((0_usize, 0_usize)));
    assert!(item.is_some(), "the row's own menu");
    picture(&mut r, &name("songs_menu"));
    if side {
        return;
    }
    let mut r = open(views::MenuTab::Songs);
    r.click_id(row("Album 2026"));
    settle(&mut r);
    assert!(
        r.ctx
            .read_response(row("Album 2026/Night Drive.flm"))
            .is_some()
    );
    picture(&mut r, &name("songs_folder"));
    let mut r = open(views::MenuTab::Songs);
    r.click_id(egui::Id::new("main_menu_songs").with(("side", 3_usize)));
    r.click_id(row("Cold Coffee.flm"));
    r.click_id(row("Lantern.flm"));
    settle(&mut r);
    picture(&mut r, &name("songs_select"));
}

/// On a phone on its side everything comes from below and goes back down (owner): the mixer, an editor, the browser and the
/// rack, each a little further each frame.
#[test]
fn on_its_side_every_card_comes_from_below_and_goes_back() {
    let mut r = rig();
    r.screen = egui::vec2(1880.0, 860.0);
    song(&mut r);
    crate::ui::anim::enable(&r.ctx);
    let settle = |r: &mut Rig| (0..24).for_each(|_| r.frame(vec![]));
    settle(&mut r);
    let going = |r: &Rig| crate::ui::leaving::going(&r.ctx, "editor");
    for open in [Nav::Show(View::Mixer), Nav::Edit(2)] {
        r.app.navigate(open.clone());
        let mut last = 1.0;
        for _ in 0..4 {
            r.frame(vec![]);
            let at = r.app.main_screen.split.whole().f;
            assert!(at > 0.0 && at <= last, "{open:?}: {at} after {last}");
            last = at;
        }
        assert!(last < 0.9, "{open:?}: {last}");
        settle(&mut r);
        assert_eq!(r.app.main_screen.split.whole().f, 0.0, "{open:?}");
        assert!(!going(&r));
        // The transport's SONG key, as a finger closes it.
        r.click(pos2(334.0, 780.0));
        assert!(going(&r), "{open:?} goes down: {:?}", r.app.nav.view);
        settle(&mut r);
        assert!(!going(&r), "{open:?} is gone");
    }
    // The rack in its place at the right, all the way.
    let rack = |r: &Rig| {
        let area = r.ctx.content_rect();
        let m = crate::metrics::Metrics::new(&r.ctx, r.app.settings.ui_scale);
        let regions = crate::ui::main_screen::Regions::new(area, &m).with_head(m.u(1.0));
        regions.with_rack(r.app.slots.rack.open, &m)
    };
    let closed = rack(&r);
    assert_eq!(closed.rack.top(), closed.area.bottom());
    assert_eq!(closed.editor, closed.area);
    r.app.navigate(Nav::Open(Overlay::Rack(2)));
    (0..3).for_each(|_| r.frame(vec![]));
    let coming = rack(&r);
    assert_eq!(coming.rack.x_range(), closed.rack.x_range());
    assert!(coming.rack.top() < closed.rack.top() && coming.rack.top() > coming.area.top());
    assert_eq!(coming.editor, closed.area, "the song goes on under it");
    settle(&mut r);
    let open = rack(&r);
    // Up to the top of the screen, over the head plate.
    assert_eq!(open.rack, open.area.with_min_x(open.rack.left()));
    assert_eq!(open.editor.right(), open.rack.left());
}

/// The owner's phone on its side in its real size (about 37 U wide, 17 U high: five rows of steps, as the owner sees them), with the song.
/// [`rig`]'s scale is held down by an upright screen's width and not by this one's, so `U` is 51 px here.
fn phone_on_its_side() -> Rig {
    let mut r = rig();
    r.screen = egui::vec2(1870.0, 864.0);
    song(&mut r);
    r.app.song.play_loop = Some((0, 512));
    crate::ui::anim::enable(&r.ctx);
    (0..20).for_each(|_| r.frame(vec![]));
    r
}

/// Its cards, each open and on its way out.
fn side_pictures(cards: Vec<(Nav, &str)>) {
    let mut r = phone_on_its_side();
    for (nav, name) in cards {
        r.app.navigate(nav.clone());
        (0..24).for_each(|_| r.frame(vec![]));
        picture(&mut r, &format!("quer_{name}"));
        r.app.nav.overlays.clear();
        r.app.navigate(Nav::Show(View::Playlist));
        (0..24).for_each(|_| r.frame(vec![]));
    }
    picture(&mut r, "quer_song");
}

#[test]
fn a_phone_on_its_side_mixer_and_samples_are_pictures() {
    let samples = Nav::Toggle(Overlay::SampleBrowser);
    side_pictures(vec![
        (Nav::Show(View::Mixer), "mixer"),
        (samples, "samples"),
    ]);
}

#[test]
fn a_phone_on_its_side_editors_are_pictures() {
    side_pictures(vec![(Nav::Edit(2), "noten"), (Nav::Edit(1), "drums")]);
}

#[test]
fn a_phone_on_its_side_keys_and_map_are_a_picture() {
    let mut r = phone_on_its_side();
    r.app.settings.navigator_bar = true;
    let keys = egui::Id::new(("transport", "keyboard_settings"));
    r.click_id(keys);
    (0..30).for_each(|_| r.frame(vec![]));
    picture(&mut r, "quer_keys");
}

#[test]
fn a_phone_on_its_side_rack_is_a_picture() {
    let mut r = phone_on_its_side();
    r.app.navigate(Nav::Open(Overlay::Rack(2)));
    r.frame(vec![]);
    picture(&mut r, "quer_rack_kommt");
    (0..24).for_each(|_| r.frame(vec![]));
    picture(&mut r, "quer_rack");
    // It stands between the head plate and the transport, and one whole module fits (owner).
    let m = crate::metrics::Metrics::new(&r.ctx, r.app.settings.ui_scale);
    let screen = r.ctx.content_rect();
    let regions = crate::ui::main_screen::Regions::sized(screen, m.u(2.44), 2.14, &m);
    let regions = regions.with_head(m.u(1.54)).with_rack(1.0, &m);
    assert_eq!(regions.rack.top(), regions.head.bottom());
    assert_eq!(regions.rack.bottom(), regions.area.bottom());
    assert_eq!(regions.editor.right(), regions.rack.left());
    let one = crate::ui::rack::side_metrics(regions.area, &m);
    let card = one.u(crate::panels::BLOCK);
    assert!(card < regions.rack.height() && card > 0.9 * regions.rack.height());
    // With effects after it: their signs stand in the column, a tap goes to one.
    let rack = &mut r.app.song.channels[2].rack;
    for kind in [3, 32, honeydew_audio::sting::STING] {
        crate::ui::rack::insert(rack, kind, crate::ui::modules_browser::InsertAt::End);
    }
    (0..24).for_each(|_| r.frame(vec![]));
    picture(&mut r, "quer_rack_effekte");
}

/// The loop's dotted lines end with the last track's row (owner).
#[test]
fn the_loops_lines_end_with_the_last_row() {
    let mut r = rig();
    song(&mut r);
    r.app.song.play_loop = Some((0, 512));
    (0..5).for_each(|_| r.frame(vec![]));
    let m = crate::metrics::Metrics::new(&r.ctx, r.app.settings.ui_scale);
    let ink = crate::ui::main_screen::deck::loop_ink().gamma_multiply(0.55);
    let low = (r.out.shapes.iter())
        .filter_map(|s| match &s.shape {
            egui::Shape::LineSegment { points, stroke } if stroke.color == ink => {
                Some(points[1].y.min(s.clip_rect.bottom()))
            }
            _ => None,
        })
        .fold(0.0, f32::max);
    // The head plate, the rows of parts, loop and marks, then the master and three tracks of 2 U.
    let end = m.u(1.54 + 0.58 + 0.7 + 0.88 + 4.0 * 2.0);
    assert!((low - end).abs() < m.u(0.3), "{low} {end}");
}

/// The playhead of metal and the piano roll's field, upright as well.
#[test]
fn the_note_field_and_the_playhead_are_a_picture() {
    let mut r = rig();
    song(&mut r);
    r.app.navigate(Nav::Edit(2));
    (0..24).for_each(|_| r.frame(vec![]));
    picture(&mut r, "b6_notenfeld");
}

/// Sting in the rack, upright: the whole card is in view.
#[test]
fn a_sting_at_the_height_of_a_module_is_a_picture() {
    let mut r = rig();
    song(&mut r);
    let rack = &mut r.app.song.channels[2].rack;
    let at = crate::ui::modules_browser::InsertAt::Above(rack.modules[0].instance_id);
    crate::ui::rack::insert(rack, honeydew_audio::sting::STING, at);
    r.app.navigate(Nav::Open(Overlay::Rack(2)));
    (0..30).for_each(|_| r.frame(vec![]));
    picture(&mut r, "b6_sting");
}

/// The picker of modules, its start page and a category.
/// The rack of the third track with the modules over it.
fn modules_over_the_rack(r: &mut Rig) {
    r.app.navigate(Nav::Open(Overlay::Rack(2)));
    (0..8).for_each(|_| r.frame(vec![]));
    let at = crate::ui::modules_browser::InsertAt::End;
    r.app
        .navigate(Nav::Open(Overlay::ModulesBrowser { channel: 2, at }));
    (0..12).for_each(|_| r.frame(vec![]));
}

#[test]
fn the_modules_picker_is_a_picture() {
    let mut r = rig();
    song(&mut r);
    modules_over_the_rack(&mut r);
    picture(&mut r, "b6_auswahl");
}

#[test]
fn the_presets_in_the_modules_place_are_a_picture() {
    let mut r = rig();
    song(&mut r);
    modules_over_the_rack(&mut r);
    r.app.nav.overlays.pop();
    let target =
        crate::ui::rack::PresetTarget::Module(r.app.song.channels[2].rack.modules[0].instance_id);
    r.app
        .navigate(Nav::Open(Overlay::PresetPicker { channel: 2, target }));
    (0..12).for_each(|_| r.frame(vec![]));
    picture(&mut r, "b6_presets");
}

#[test]
fn a_phone_on_its_side_modules_picker_is_a_picture() {
    let mut r = phone_on_its_side();
    modules_over_the_rack(&mut r);
    picture(&mut r, "quer_auswahl");
}

/// A folded group: its members' clips small on its lane, its arrow clear of the level at the cell's foot.
#[test]
fn a_folded_group_is_a_picture() {
    let mut r = rig();
    song(&mut r);
    let g = r.app.song.create_group(&[1, 2, 3]).expect("a group");
    (0..10).for_each(|_| r.frame(vec![]));
    picture(&mut r, "b6_gruppe_offen");
    r.app.song.groups[g].folded = true;
    (0..20).for_each(|_| r.frame(vec![]));
    picture(&mut r, "b6_gruppe_zu");
}

/// The sheet of `+ TRACK`.
#[test]
fn the_new_track_sheet_is_a_picture() {
    let mut r = rig();
    song(&mut r);
    r.app.main_screen.add_channel_open = true;
    picture(&mut r, "b6_new_track");
}

/// The rim of windows and keys (the theme editor's `RIM OF WINDOWS AND KEYS`): the double one on a card and its bars, dark
/// and light. The soft one is in every other picture.
#[test]
fn the_double_rim_is_written_as_pictures() {
    use crate::theme::look::Rim;
    use crate::theme::{Theme, USER_THEME_ID};
    for name in ["Graphite", "Silver Deck"] {
        let file = format!("app_rim_double_{}", name.to_lowercase().replace(' ', "_"));
        shot(&file, |r| {
            let of = |t: &Theme| t.look.is_some() && t.name == name;
            let themes = crate::theme::builtin_themes();
            let made = themes.into_iter().find(of).and_then(|t| t.look);
            let mut look = made.expect("the theme");
            assert_eq!(look.rim, Rim::Soft);
            look.rim = Rim::Double;
            // It is kept with the theme.
            r.app.settings.custom_theme = Theme::solid(USER_THEME_ID, "Mine", look).to_json();
            r.app.theme = r.app.settings.theme();
            assert_eq!(r.app.theme.skin.map(|s| s.rim), Some(Rim::Double));
            r.app.settings.rack_half_open = false;
            r.app.selected_channel = 2;
            let _ = r.app.song.channels[2].rack.add(honeydew_audio::mseg::MSEG);
            r.app.navigate(Nav::Toggle(Overlay::Rack(2)));
        });
    }
}

/// The n-th knob, lights, slider cap and slider track of the theme editor on a card and in the mixer.
fn control_shapes(name: &str) {
    use crate::theme::look::{CapShape, KnobLights, KnobShape, Track};
    use crate::theme::{Theme, USER_THEME_ID};
    for n in 0..3 {
        let set = |r: &mut Rig| {
            let of = |t: &Theme| t.look.is_some() && t.name == name;
            let themes = crate::theme::builtin_themes();
            let mut look = (themes.into_iter().find(of))
                .and_then(|t| t.look)
                .expect("the theme");
            (look.knob_shape, look.knob_lights) = (KnobShape::ALL[n], KnobLights::ALL[n]);
            (look.cap_shape, look.track) = (CapShape::ALL[n], Track::ALL[n]);
            r.app.settings.custom_theme = Theme::solid(USER_THEME_ID, "Mine", look).to_json();
            r.app.theme = r.app.settings.theme();
            assert_eq!(
                r.app.theme.skin.map(|s| s.knob_shape),
                Some(KnobShape::ALL[n])
            );
            r.app.selected_channel = 2;
        };
        let file = name.to_lowercase().replace(' ', "_");
        shot(&format!("app_controls_{n}_rack_{file}"), |r| {
            set(r);
            r.app.settings.rack_half_open = false;
            r.app.navigate(Nav::Toggle(Overlay::Rack(2)));
        });
        shot(&format!("app_controls_{n}_mixer_{file}"), |r| {
            set(r);
            r.app.navigate(Nav::Show(View::Mixer));
        });
    }
}

#[test]
fn the_control_shapes_on_dark_metal_are_written_as_pictures() {
    control_shapes("Graphite");
}

#[test]
fn the_control_shapes_on_light_metal_are_written_as_pictures() {
    control_shapes("Silver Deck");
}

/// The editor's picture has every knob, cap and track on it, and on a phone on its side it stands beside the pages.
#[test]
fn the_theme_editor_on_its_side_has_its_picture_beside_the_pages() {
    let mut r = phone_on_its_side();
    r.app
        .navigate(Nav::Open(Overlay::MainMenu(views::MenuTab::Settings)));
    let settle = |r: &mut Rig| (0..24).for_each(|_| r.frame(vec![]));
    settle(&mut r);
    r.click_id(egui::Id::new("settings_tab").with("quick").with(0usize));
    settle(&mut r);
    let desk = egui::Id::new("theme_desk");
    r.click_id(desk.with("gallery").with("keys").with(0usize));
    settle(&mut r);
    r.click_id(desk.with("editor").with("tabs").with(1usize));
    settle(&mut r);
    picture(&mut r, "quer_theme_editor");
    let pages = r
        .ctx
        .read_response(desk.with("editor").with("tabs").with(0usize));
    assert!(pages.expect("the pages").rect.left() > 900.0);
}

/// The rows over the playlist with parts, a loop and the playhead's grip, plain, armed and on light metal.
#[test]
fn the_rows_over_the_playlist_are_pictures() {
    for (n, armed, light) in [(0, false, false), (1, true, false), (2, false, true)] {
        let mut rig = rig();
        song(&mut rig);
        if light {
            rig.app.settings.theme = 22;
            rig.app.theme = rig.app.settings.theme();
        }
        rig.app.main_screen.column = (1.0, 1.0);
        rig.app.song.play_loop = Some((512, 1536));
        for (start, end, name) in [(0, 1024, "INTRO"), (1024, 3072, "VERSE")] {
            let at = rig.app.song.section_at(start, end);
            rig.app.song.sections[at].name = name.to_owned();
        }
        rig.app.settings.count_in = false;
        rig.app.main_screen.armed = armed;
        rig.click_id(egui::Id::new(("transport", "play")));
        rig.rec.0.borrow_mut().tick = 330;
        for _ in 0..25 {
            rig.frame(vec![]);
        }
        picture(&mut rig, &format!("look_head_{n}"));
    }
}

/// The transport plate over the keys, and a member's rows in a group beside open heads, on dark and light metal.
#[test]
fn plates_over_keys_and_groups_are_pictures() {
    for (theme, name) in [(9, "graphite"), (22, "silver")] {
        shot(&format!("look_group_{name}"), |r| {
            r.app.settings.theme = theme;
            r.app.theme = r.app.settings.theme();
            r.app.main_screen.column = (1.0, 1.0);
            r.app.song.create_group(&[1, 2]).expect("a group");
            r.app.selected_channel = if theme == 9 { 3 } else { 1 };
            r.frame(vec![]);
            r.click_id(egui::Id::new(("transport", "keyboard_settings")));
        });
    }
}

/// Rows shorter than their pattern: a post at their end, what they play again sunk into the plate.
#[test]
fn rows_with_their_own_length_are_a_picture() {
    shot("look_lane_length", |r| {
        drums(r);
        let clip = &mut r.app.song.channels[1].lanes[0].clips[0];
        let sig = crate::song::TimeSig::default();
        let mut pads: Vec<u8> = (clip.events.iter())
            .filter_map(|e| match e {
                Event::Drum { pad, .. } => Some(*pad),
                _ => None,
            })
            .collect();
        pads.sort_unstable();
        pads.dedup();
        for (pad, len) in pads.into_iter().zip([12, 5, 8]) {
            crate::ui::step_seq::edit::set_cycle(clip, pad, len, 0, sig);
        }
    });
}

/// The heads' field, a track's colour and a group, with open and closed heads, the loop on and off.
#[test]
fn the_field_over_the_heads_is_a_picture() {
    for (looped, l) in [(true, "on"), (false, "off")] {
        for (open, name) in [(1.0, "open"), (0.0, "closed")] {
            shot(&format!("look_field_{l}_{name}"), |r| {
                r.app.settings.theme = 9;
                r.app.theme = r.app.settings.theme();
                r.app.main_screen.column = (open, open);
                r.app.song.create_group(&[1, 2]).expect("a group");
                r.app.song.play_loop = looped.then_some((512, 1536));
                r.app.selected_channel = 3;
            });
        }
    }
}

/// A group in the song: the whole of it lies deeper.
fn group(name: &str, theme: u8) {
    shot(name, |r| {
        r.app.settings.theme = theme.into();
        r.app.theme = r.app.settings.theme();
        r.app.main_screen.column = (1.0, 1.0);
        r.app.song.create_group(&[1, 2, 3]).expect("a group");
    });
}

#[test]
fn a_group_is_written_as_a_picture() {
    group("group", 9);
    group("group_light", 22);
}

/// The Wavetable Osc's card in the app, with a finger at `at` (parts of the screen).
fn osc_card(name: &str, theme: u8, taps: &[[f32; 2]], hold: Option<[f32; 2]>) {
    use honeydew_audio::wavetable_osc as w;
    let mut r = rig();
    r.app.files.factory = crate::content::factory();
    song(&mut r);
    r.app.settings.theme = theme.into();
    r.app.theme = r.app.settings.theme();
    r.app.settings.preferred_kbd_size = 0.0;
    let osc = &mut r.app.song.channels[2].rack.modules[0];
    osc.params[w::UNISON] = 4.0 / 7.0;
    for (param, value) in [
        (w::POSITION, 0.4),
        (w::SPREAD, 0.8),
        (w::DETUNE, 0.5),
        (w::ATTACK, 0.45),
        (w::DECAY, 0.6),
        (w::SUSTAIN, 0.6),
        (w::RELEASE, 0.6),
        (w::PLAY, 1.0),
        (w::GLIDE, 0.35),
        (w::STACK, 1.0),
        (w::SUB, 0.4),
        (w::DRIFT, 0.2),
    ] {
        osc.params[param] = value;
    }
    if TABLE.get() > 0 {
        let (name, cycles) =
            honeydew_audio::wavetable_factory::random_table(TABLE.get() as u64, None);
        let data = honeydew_audio::wavetable::quantize(&cycles);
        osc.params[w::TABLE] = w::table_value(w::CUSTOM_TABLE);
        osc.file.tables[0] = crate::song::TableData::new(&name, cycles[0].len(), data);
    }
    r.app.navigate(Nav::Open(Overlay::Rack(2)));
    (0..20).for_each(|_| r.frame(vec![]));
    let at = |[x, y]: [f32; 2]| pos2(x * r.screen.x, y * r.screen.y);
    let (taps, hold): (Vec<_>, _) = (taps.iter().copied().map(at).collect(), hold.map(at));
    for tap in taps {
        r.press(tap);
        r.frame(vec![]);
        r.release(tap);
        // The waves of the rows and of the pick are read beside the app.
        (0..40).for_each(|_| {
            r.frame(vec![]);
            std::thread::sleep(std::time::Duration::from_millis(15));
        });
    }
    match hold {
        Some(at) => {
            r.press(at);
            (0..2).for_each(|_| r.frame(vec![]));
            super::audio_tools::picture_held(&mut r, name);
        }
        // A new context would forget which fields are shown.
        None => super::audio_tools::picture_held(&mut r, name),
    }
}

thread_local!(static TABLE: std::cell::Cell<usize> = const { std::cell::Cell::new(0) });

#[test]
fn osc_card_plain() {
    osc_card("osc_plain", 9, &[], None);
}

#[test]
fn osc_card_light() {
    TABLE.set(12);
    osc_card("osc_light", 22, &[], None);
}

#[test]
fn osc_card_voices() {
    TABLE.set(21);
    osc_card("osc_voices", 9, &[[0.95, 0.682]], None);
}

#[test]
fn osc_card_detune() {
    osc_card("osc_detune", 9, &[], Some([0.218, 0.826]));
}

#[test]
fn osc_card_attack() {
    osc_card("osc_attack", 9, &[], Some([0.08, 0.893]));
}

/// The browser an osc's picture opens: the wavetables, and one of them heard.
#[test]
fn osc_card_browser() {
    for (theme, name) in [(9, "osc_browser"), (22, "osc_browser_light")] {
        osc_card(name, theme, &[[0.5, 0.71], [0.5, 0.75]], None);
    }
}

/// The theme editor upright, on the pages with sliders; and what is dim or off on light metal.
#[test]
fn the_theme_editor_and_light_metal_are_written_as_pictures() {
    for page in 0..3_usize {
        let mut r = rig();
        r.app
            .navigate(Nav::Open(Overlay::MainMenu(views::MenuTab::Settings)));
        let settle = |r: &mut Rig| (0..24).for_each(|_| r.frame(vec![]));
        settle(&mut r);
        r.click_id(egui::Id::new("settings_tab").with("quick").with(0usize));
        settle(&mut r);
        let desk = egui::Id::new("theme_desk");
        r.click_id(desk.with("gallery").with("keys").with(0usize));
        settle(&mut r);
        r.click_id(desk.with("editor").with("tabs").with(page));
        settle(&mut r);
        picture(&mut r, &format!("theme_editor_{page}"));
    }
    for theme in [20, 21, 23] {
        shot(&format!("app_light_{theme}"), |r| {
            r.app.settings.theme = theme;
            r.app.theme = r.app.settings.theme();
        });
    }
}

/// The sign of EDITOR is as dark on light metal as the others.
#[test]
fn the_editors_sign_is_dark_on_light_metal() {
    let mut r = rig();
    r.app.settings.theme = 23;
    r.app.theme = r.app.settings.theme();
    (0..4).for_each(|_| r.frame(vec![]));
    let sign = (r.out.shapes.iter()).find_map(|c| match &c.shape {
        egui::Shape::Vec(parts) => match parts[..] {
            [egui::Shape::Rect(ref a), egui::Shape::Rect(ref b)] => Some((a.stroke.color, b.fill)),
            _ => None,
        },
        _ => None,
    });
    let (edge, low) = sign.expect("the sign");
    assert!(edge.r() < 90 && low.r() < 90, "{edge:?} {low:?}");
}

/// How far under the top of `row` the word for its value is painted, in whole pixels.
fn thumb_under(rig: &Rig, row: egui::Rect) -> Option<i32> {
    (rig.out.shapes.iter()).find_map(|c| match &c.shape {
        egui::Shape::Text(t) if t.galley.text().ends_with("dB") => {
            let y = t.visual_bounding_rect().center().y;
            row.y_range()
                .contains(y)
                .then(|| (y - row.top()).round() as i32)
        }
        _ => None,
    })
}

/// The ≡ menu of a module has its levels over its actions, and a tap on its name does nothing.
#[test]
fn a_modules_menu_has_its_levels_and_its_actions() {
    let mut rig = rig();
    song(&mut rig);
    rig.app.navigate(Nav::Open(Overlay::Rack(2)));
    for _ in 0..40 {
        rig.frame(vec![]);
    }
    let instance = rig.app.song.channels[2].rack.modules[0].instance_id;
    let rack = egui::Id::new(("rack", 2_usize));
    let card = rack.with(("rack card", instance));
    let menu = rack.with(("rack card menu", instance));
    let open = |rig: &Rig| rig.ctx.read_response(menu.with(-1_i32)).is_some();
    for part in ["header", "icon"] {
        rig.click_id(card.with(part));
        for _ in 0..30 {
            rig.frame(vec![]);
        }
        assert!(!open(&rig) && !rig.painted("Post Gain"), "{part}");
    }
    rig.click_id(card.with("menu"));
    // While the plate rises the faders ride on it: each stays as far under the first as it is at the end.
    let mut faders = Vec::new();
    for _ in 0..40 {
        rig.frame(vec![]);
        let Some(row) = rig.ctx.read_response(menu.with(-1_i32)) else {
            continue;
        };
        faders.push(thumb_under(&rig, row.rect));
    }
    assert!(open(&rig));
    let rest = *faders.last().unwrap();
    assert!(rest.is_some());
    assert!(faders.iter().all(|f| *f == rest), "{faders:?}");
    picture(&mut rig, "app_module_menu");
    // Each of the three is moved by a drag, and is heard as that param.
    for (index, was) in [(-1_i32, 0.5_f32), (-2, 1.0), (-3, 0.5)] {
        let r = rig.ctx.read_response(menu.with(index)).unwrap().rect;
        let from = r.center();
        rig.press(from);
        for k in 1..6 {
            rig.drag_to(from - vec2(0.05 * k as f32 * r.width(), 0.0));
        }
        rig.release(from - vec2(0.25 * r.width(), 0.0));
        rig.frame(vec![]);
        let module = &mut rig.app.song.channels[2].rack.modules[0];
        let now = *module.param_mut(index).unwrap();
        assert!(now < was - 0.05, "{index}: {now}");
    }
    assert!(open(&rig), "it stays open");
}

/// The browser of an instrument: its key is OK, before and after a pick, and OK keeps what was tapped. And the ≡ menu of the
/// rack with QUALITY.
#[test]
fn an_instruments_browser_has_ok_and_the_racks_menu_its_quality() {
    let mut rig = rig();
    rig.app.files.factory = crate::content::factory();
    song(&mut rig);
    rig.app.song.channels[2]
        .rack
        .add(honeydew_audio::wavetable_osc::WAVETABLE_OSC);
    let osc = rig.app.song.channels[2].rack.modules.last().unwrap();
    let (module, before) = (osc.instance_id, osc.clone());
    let still = |rig: &mut Rig| (0..40).for_each(|_| rig.frame(vec![]));
    rig.app.navigate(Nav::Open(Overlay::Rack(2)));
    still(&mut rig);
    rig.click_id(egui::Id::new(("rack", 2_usize)).with("rack menu button"));
    still(&mut rig);
    picture(&mut rig, "app_rack_quality");
    rig.frame(escape());
    still(&mut rig);
    rig.app.navigate(Nav::Open(Overlay::ModuleSamplePicker {
        channel: 2,
        module,
    }));
    still(&mut rig);
    assert!(rig.painted("OK"));
    // Into the factory's sounds, then the second of its list.
    for _ in 0..2 {
        super::rack_wiring::picker_row(&mut rig, 1);
        still(&mut rig);
    }
    rig.app.slots.sample_picker.stay(true);
    picture(&mut rig, "app_browser_ok");
    rig.frame(vec![]);
    rig.app.slots.sample_picker.stay(false);
    let now = |rig: &Rig| rig.app.song.channels[2].rack.get(module).unwrap().clone();
    let picked = now(&rig);
    assert_ne!(picked, before, "it is in the osc at once");
    super::rack_wiring::ok_picker(&mut rig);
    assert_eq!(rig.overlays(), [Overlay::Rack(2)]);
    assert_eq!(now(&rig), picked);
}

/// The presets of an instrument have OK too: a tap is heard at once, closing without OK gives the instrument and its
/// channel's name back, a view switch as well, and OK keeps the last tap. An effect's presets stay as they were.
#[test]
fn an_instruments_presets_go_back_without_ok() {
    use crate::ui::rack::PresetTarget;
    let mut rig = rig();
    rig.app.files.factory = crate::content::factory();
    song(&mut rig);
    let still = |rig: &mut Rig| (0..40).for_each(|_| rig.frame(vec![]));
    let synth = rig.app.song.channels[3].rack.modules[0].instance_id;
    let now = |rig: &Rig| {
        let c = &rig.app.song.channels[3];
        let module = c.rack.modules[0].clone();
        (module, c.name.clone(), c.file.preset_name.clone())
    };
    let before = now(&rig);
    let open = |rig: &mut Rig| {
        rig.app.navigate(Nav::Open(Overlay::Rack(3)));
        still(rig);
        rig.app.navigate(Nav::Open(Overlay::PresetPicker {
            channel: 3,
            target: PresetTarget::Module(synth),
        }));
        still(rig);
        assert!(rig.painted("OK"));
    };
    // The first of our folders (after the user's files and `Default`), and a preset in it.
    let try_one = |rig: &mut Rig, row: usize| {
        super::rack_wiring::picker_root(rig);
        for row in [2, row] {
            super::rack_wiring::picker_row(rig, row);
            still(rig);
        }
        now(rig)
    };
    open(&mut rig);
    let first = try_one(&mut rig, 0);
    assert_ne!(first.0, before.0, "it is in the synth at once");
    super::rack_wiring::picker_row(&mut rig, 1);
    let second = now(&rig);
    assert_ne!(second.0, first.0);
    super::rack_wiring::close_picker(&mut rig);
    rig.frame(vec![]);
    assert_eq!(rig.overlays(), [Overlay::Rack(3)]);
    assert_eq!(now(&rig), before);
    // The picker may go in another way.
    open(&mut rig);
    assert_ne!(try_one(&mut rig, 0).0, before.0);
    rig.app.navigate(Nav::Close);
    still(&mut rig);
    assert_eq!(now(&rig), before);
    // Kept.
    open(&mut rig);
    let kept = try_one(&mut rig, 0);
    super::rack_wiring::ok_picker(&mut rig);
    assert_eq!(rig.overlays(), [Overlay::Rack(3)]);
    still(&mut rig);
    assert_eq!(now(&rig), kept);
    open(&mut rig);
    try_one(&mut rig, 0);
    rig.app.slots.preset_picker.stay = true;
    picture(&mut rig, "app_presets_ok");
    rig.frame(vec![]);
    rig.app.slots.preset_picker.stay = false;
    super::rack_wiring::close_picker(&mut rig);
    still(&mut rig);
    // An effect's are kept with the tap.
    let effect = rig.app.song.channels[3].rack.add(24);
    rig.app.song.channels[3]
        .rack
        .get_mut(effect)
        .unwrap()
        .common
        .0[1] = 0.3;
    rig.app.navigate(Nav::Open(Overlay::PresetPicker {
        channel: 3,
        target: PresetTarget::Module(effect),
    }));
    still(&mut rig);
    assert!(!rig.painted("OK"));
    super::rack_wiring::picker_row(&mut rig, 1);
    super::rack_wiring::close_picker(&mut rig);
    let now = rig.app.song.channels[3].rack.get(effect).unwrap();
    assert_ne!(now.common.0[1], 0.3);
}

/// The Save dialog's sheets: a project, rendered audio with its second sheet, a track as MIDI and a preset.
#[test]
fn the_save_sheets_are_written_as_pictures() {
    use crate::ui::save_dialog::{ExportFormat, Page, SaveDialog};
    let save = |name: &str, dialog: &dyn Fn() -> SaveDialog| {
        shot(name, |r| {
            r.app.theme.options.roomy_menus = true;
            r.app.slots.export.dialog = Some(dialog());
            r.app.navigate(Nav::Open(Overlay::SaveDialog {
                name: "Basement Dub".into(),
            }));
        });
    };
    let song = || SaveDialog {
        song_secs: 125.0,
        ..SaveDialog::new("Basement Dub")
    };
    save("save_project", &song);
    save("save_wav", &|| SaveDialog {
        format: ExportFormat::Wav,
        ..song()
    });
    save("save_render", &|| {
        let mut d = SaveDialog {
            format: ExportFormat::Wav,
            page: Page::Render,
            selection_secs: Some(8.0),
            ..song()
        };
        (d.render.high_quality, d.render.split) = (true, true);
        d
    });
    save("save_midi", &|| SaveDialog::save_as_midi("Bass"));
}
