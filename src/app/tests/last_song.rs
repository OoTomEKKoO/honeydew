//! Reopening the last song (#58): a start opens the song file open at the last exit again.

use super::*;
use crate::project_files::content::tests::{Temp, put};
use crate::ui::main_menu::{NativeLibrary, SONGS_FOLDER};

/// A start with the settings `spy` holds, and its songs on disk in `user`'s songs folder.
fn start(spy: &Spy, user: &std::path::Path) -> HoneydewApp {
    let mut app = HoneydewApp::with_storage(Some(Box::new(spy.clone())));
    app.files = without_factory(ProjectFiles::on_disk(user));
    app.files.codec = synthetic_codec();
    app.files.library = Box::new(NativeLibrary::at(user.join(SONGS_FOLDER)));
    app
}

#[test]
fn a_start_opens_the_song_saved_before_the_last_exit_again() {
    let user = Temp::new("last-song");
    let beat = user.0.join(SONGS_FOLDER).join("Beat.flm");
    put(&beat, &synthetic_file(1, FORMAT_VERSION, ""));
    let spy = Spy::default();
    // The first start: the song opens from SONGS, gets a channel and is saved; then the app closes.
    let mut rig = Rig::new();
    rig.app = start(&spy, &user.0);
    rig.app.song = rig.app.files.replace(Replace::Open(beat)).unwrap();
    rig.app.song_replaced(&rig.ctx);
    rig.app.add_default_drums(0);
    rig.app.files.save(&rig.app.song);
    rig.frame(vec![]);
    assert!(!rig.app.files.modified(), "saved");
    // The next start opens it again, as saved.
    let ctx = egui::Context::default();
    let mut app = start(&spy, &user.0);
    app.restore_last_song(&ctx);
    assert_eq!((&app.song.title[..], app.song.channels.len()), ("Beat", 3));
    assert!(!app.files.modified());
    // That start ended while it opened the song (`interruptedWhenLoadingSong` is still set): the next opens none.
    let mut app = start(&spy, &user.0);
    app.restore_last_song(&ctx);
    assert_eq!(app.song.channels.len(), 1, "the new song");
}

#[test]
fn a_start_opens_the_view_and_the_rack_of_the_last_exit_again() {
    let user = Temp::new("last-screen");
    let beat = user.0.join(SONGS_FOLDER).join("Beat.flm");
    put(&beat, &synthetic_file(1, FORMAT_VERSION, ""));
    let spy = Spy::default();
    let mut rig = Rig::new();
    rig.app = start(&spy, &user.0);
    rig.app.song = rig.app.files.replace(Replace::Open(beat)).unwrap();
    rig.app.song_replaced(&rig.ctx);
    rig.app.add_default_drums(0);
    rig.app.files.save(&rig.app.song);
    // The mixer is open with channel 2's rack over it.
    rig.app.nav.view = View::Mixer;
    rig.app.nav.overlays.push(Overlay::Rack(2));
    rig.frame(vec![]);
    assert_eq!(rig.app.settings.last_screen, "mixer;rack:2");
    // The next start brings both back.
    let ctx = egui::Context::default();
    let mut app = start(&spy, &user.0);
    app.restore_last_song(&ctx);
    assert_eq!(app.nav.view, View::Mixer);
    assert_eq!(app.nav.overlays, vec![Overlay::Rack(2)]);
    // The selected track is the channel whose rack is shown.
    assert_eq!(app.selected_channel, 2);
    // A channel the song does not have opens nothing.
    app.settings.last_screen = "drum:9;rack:9".into();
    app.nav = Navigation::default();
    app.restore_screen();
    assert_eq!(app.nav.view, View::Playlist);
    assert!(app.nav.overlays.is_empty());
}

/// Android ends the app while it is away: it comes back with the rack at its height, on its module, with the MOD plate open,
/// and an editor as high as a hand made it (owner, 31.12.: windows were no longer open as before).
#[test]
fn a_start_puts_the_windows_back_where_they_stood_as_the_app_left() {
    use crate::song::mods::{ModKind, ModSource};
    let mut rig = Rig::with_synth();
    rig.app.song.channels[1].rack.add(6);
    let last = rig.app.song.channels[1].rack.modules.last().unwrap();
    let on = last.instance_id;
    let source = ModSource::new(ModKind::Random, &[]);
    let key = (rig.app.song.channels[1].id, source.id);
    rig.app.song.channels[1].file.mods.push(source);
    rig.app.nav.view = View::Mixer;
    rig.app.nav.overlays.push(Overlay::Rack(1));
    rig.frame(vec![]);
    let coarse = rig.app.settings.last_screen.clone();
    assert_eq!(coarse, "mixer;rack:1", "no detail while it runs");
    rig.app.slots.rack.rest = Some(312.5);
    rig.app.slots.rack.go(on);
    for _ in 0..30 {
        rig.frame(vec![]);
    }
    rig.app.main_screen.fitted = Some((View::Mixer, false));
    rig.app.main_screen.split.target = 0.3;
    // (This look has no MOD bar, which would shut its plate with the next frame.)
    rig.app.slots.rack.mods.open(key);
    let places = rig.app.screen_places();
    assert!(places.contains(&format!("module:{on}")), "{places}");
    rig.frame(vec![egui::Event::WindowFocused(false)]);
    let stored = rig.app.settings.last_screen.clone();
    assert!(stored.starts_with("mixer;rack:1|"), "{stored}");
    // A new start of the same song.
    let mut next = Rig::with_synth();
    next.app.song = rig.app.song.clone();
    next.app.settings.last_screen = format!("{coarse}|{places}");
    next.app.restore_screen();
    assert_eq!(next.app.nav.view, View::Mixer);
    assert_eq!(next.app.slots.rack.rest, Some(312.5));
    assert_eq!(next.app.slots.rack.mods.opened(), Some(key));
    assert_eq!(next.app.main_screen.split.target, 0.3);
    assert_eq!(next.app.main_screen.fitted, Some((View::Mixer, false)));
    // What does not read, or is gone, opens nothing.
    next.app.slots.rack.mods.back();
    next.app.settings.last_screen =
        "mixer;rack:1|split:x;height:nan;module:;plate:9:9;new:1".into();
    next.app.restore_screen();
    assert_eq!(next.app.slots.rack.mods.opened(), None);
}
