//! The lower blocks of the piano roll and the audio editor in the app's look: what their knobs and keys do to the song,
//! each one undo step. The pictures go to `target/preview/`.

use super::*;
use crate::app::tests::audio_tools::{picture, rig_on};
use crate::app::tests::pictures;
use crate::song::Event;
use crate::ui::sample_row::RowAction;

/// The piano roll of the pictures' synth track (2) with the block on page `page`.
fn roll(page: usize) -> Rig {
    let mut rig = pictures::rig();
    pictures::song(&mut rig);
    rig.app.theme.options.roomy_menus = true;
    rig.app.selected_channel = 2;
    rig.app.song_edited(SongEdit::Final, 0);
    rig.app.navigate(Nav::Edit(2));
    frames(&mut rig, 4);
    // An editor opens with its block folded.
    rig.app.slots.piano_roll.block.opened();
    rig.app.slots.piano_roll.block.page = page;
    frames(&mut rig, 25);
    rig
}

pub(super) fn frames(rig: &mut Rig, n: usize) {
    (0..n).for_each(|_| rig.frame(vec![]));
}

fn part(row: &str, name: &str) -> egui::Id {
    egui::Id::new("piano_roll").with(row).with(name)
}

fn notes(rig: &Rig) -> Vec<Event> {
    rig.app.song.channels[2].lanes[0].clips[0].events.clone()
}

/// A finger turns knob `id` up by `by` points and lets go.
pub(super) fn turn(rig: &mut Rig, id: egui::Id, by: f32) {
    let at = rig.ctx.read_response(id).expect("drawn").rect.center();
    rig.press(at);
    for k in 1..=5 {
        rig.drag_to(at - vec2(0.0, by * k as f32 / 5.0));
    }
    rig.release(at - vec2(0.0, by));
    frames(rig, 3);
}

pub(super) fn undo(rig: &mut Rig) {
    let ctx = rig.ctx.clone();
    rig.app.step(&ctx, Step::Undo, 0);
    frames(rig, 2);
}

fn velocities(events: &[Event]) -> Vec<u8> {
    (events.iter())
        .filter_map(|e| match e {
            Event::Note { velocity, .. } => Some(*velocity),
            _ => None,
        })
        .collect()
}

#[test]
fn a_knob_of_the_edit_page_shapes_the_notes_in_one_undo_step() {
    let mut rig = roll(0);
    let (before, steps) = (notes(&rig), rig.app.history.steps());
    turn(&mut rig, part("edit knobs", "VELOCITY"), 60.0);
    let louder = notes(&rig);
    let pairs = velocities(&louder).into_iter().zip(velocities(&before));
    assert!(pairs.clone().all(|(a, b)| a > b), "{louder:?}");
    assert_eq!(rig.app.history.steps(), steps + 1);
    // The next knob goes on from there, and its undo leaves the first.
    turn(&mut rig, part("edit knobs", "PITCH"), 60.0);
    let key = |e: &[Event]| match e[0] {
        Event::Note { key, .. } => key,
        _ => 0,
    };
    assert!(key(&notes(&rig)) > key(&louder));
    assert_eq!(velocities(&notes(&rig)), velocities(&louder));
    assert_eq!(rig.app.history.steps(), steps + 2);
    undo(&mut rig);
    assert_eq!(notes(&rig), louder);
    undo(&mut rig);
    assert_eq!(notes(&rig), before);
}

#[test]
fn a_new_idea_goes_into_the_clip_and_then_follows_the_knobs() {
    let mut rig = roll(crate::ui::piano_roll::GENERATE_PAGE);
    let (mine, steps) = (notes(&rig), rig.app.history.steps());
    // A knob never touches notes that are not the page's.
    turn(&mut rig, part("ideas knobs", "DENSITY"), 40.0);
    assert_eq!(notes(&rig), mine);
    assert_eq!(rig.app.history.steps(), steps);
    rig.click_id(part("ideas foot", "NEW IDEA"));
    frames(&mut rig, 8);
    let idea = notes(&rig);
    assert_ne!(idea, mine);
    let clip = &rig.app.song.channels[2].lanes[0].clips[0];
    assert_eq!(clip.loop_len_beats, 16.0, "four bars");
    assert_eq!(rig.app.history.steps(), steps + 1);
    turn(&mut rig, part("ideas knobs", "DENSITY"), -160.0);
    let density = |rig: &Rig| rig.app.slots.piano_roll.rolls[&2].brief().knobs[0];
    assert!(density(&rig) < 0.5, "{}", density(&rig));
    assert!(notes(&rig).len() < idea.len());
    assert_eq!(rig.app.history.steps(), steps + 2);
    // A part's key is a step too.
    rig.click_id(part("ideas head", "CHORDS"));
    frames(&mut rig, 2);
    assert_eq!(rig.app.history.steps(), steps + 3);
    for _ in 0..3 {
        undo(&mut rig);
    }
    assert_eq!(notes(&rig), mine);
    // Undone, the notes are the user's again.
    turn(&mut rig, part("ideas knobs", "DENSITY"), 40.0);
    assert_eq!(notes(&rig), mine);
}

#[test]
fn the_transports_generate_opens_the_page() {
    let mut rig = roll(0);
    let ctx = rig.ctx.clone();
    let song = rig.app.song.clone();
    (rig.app.slots.piano_roll).open_generate(&ctx, &song, 2, true);
    frames(&mut rig, 3);
    assert!(
        rig.ctx
            .read_response(part("ideas foot", "NEW IDEA"))
            .is_some()
    );
}

/// PR #87: an idea written while the song plays is heard at once, the next one too, without a stop. Play and Space
/// stay live under the page, which stays open.
#[test]
fn an_idea_is_heard_while_the_song_plays_on_and_play_and_space_leave_the_page_open() {
    let mut rig = roll(crate::ui::piano_roll::GENERATE_PAGE);
    let new = part("ideas foot", "NEW IDEA");
    let open = |rig: &Rig| rig.ctx.read_response(new).is_some();
    let heard = |rig: &Rig| {
        let song = rig.app.audio.built_song().expect("an engine");
        song.channels[2].lanes[0].clips[0].events.clone()
    };
    rig.click_id(egui::Id::new(("transport", "play")));
    frames(&mut rig, 2);
    assert!(rig.app.main_screen.playing && open(&rig));
    rig.click_id(new);
    frames(&mut rig, 8);
    let first = notes(&rig);
    assert!(first.len() > 6, "{first:?}");
    assert_eq!(heard(&rig), first);
    rig.click_id(new);
    frames(&mut rig, 8);
    assert_ne!(notes(&rig), first);
    assert_eq!(heard(&rig), notes(&rig), "the next idea plays");
    assert!(rig.app.main_screen.playing);
    let space = |pressed| egui::Event::Key {
        key: egui::Key::Space,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    for playing in [false, true] {
        rig.frame(vec![space(true), space(false)]);
        frames(&mut rig, 2);
        assert_eq!(rig.app.main_screen.playing, playing);
        assert!(open(&rig), "the page stays open");
    }
}

/// An idea longer than the clip grows the clip, its loop and its set length, so that all of it plays; the undo gives
/// the clip its notes and both lengths back in one step.
#[test]
fn an_idea_longer_than_the_clip_grows_it_and_one_undo_gives_its_length_back() {
    let mut rig = roll(crate::ui::piano_roll::GENERATE_PAGE);
    let clip = &mut rig.app.song.channels[2].lanes[0].clips[0];
    clip.events.clear();
    (clip.loop_len_beats, clip.visible_len_beats) = (4.0, 4.0);
    rig.app.song_edited(SongEdit::Final, 0);
    frames(&mut rig, 3);
    let shape = |rig: &Rig| {
        let c = &rig.app.song.channels[2].lanes[0].clips[0];
        (c.loop_len_beats, c.visible_len_beats, c.events.is_empty())
    };
    assert_eq!(shape(&rig), (4.0, 4.0, true));
    let steps = rig.app.history.steps();
    rig.click_id(part("ideas foot", "NEW IDEA"));
    frames(&mut rig, 8);
    assert_eq!(shape(&rig), (16.0, 16.0, false));
    assert_eq!(rig.app.history.steps(), steps + 1);
    undo(&mut rig);
    assert_eq!(shape(&rig), (4.0, 4.0, true));
}

/// #107: the page's lists open one at a time: a tap beside an open one only closes it, also on the other list's key.
#[test]
fn the_ideas_lists_open_one_at_a_time_and_a_tap_beside_one_only_closes_it() {
    let mut rig = roll(crate::ui::piano_roll::GENERATE_PAGE);
    let at = |rig: &Rig, name: &str| {
        let key = rig.ctx.read_response(part("ideas head", name));
        key.expect("the key").rect.center()
    };
    let (style, key) = (at(&rig, "STYLE"), at(&rig, "KEY"));
    let brief = rig.app.slots.piano_roll.rolls[&2].brief();
    let open = |rig: &Rig| crate::ui::modal_was_open(&rig.ctx);
    assert!(!open(&rig));
    rig.click(style);
    frames(&mut rig, 12);
    assert!(open(&rig));
    rig.click(key);
    frames(&mut rig, 12);
    assert!(!open(&rig), "the tap closed the list and opened none");
    rig.click(key);
    frames(&mut rig, 12);
    assert!(open(&rig));
    assert_eq!(rig.app.slots.piano_roll.rolls[&2].brief(), brief);
}

pub(super) fn audio(lane: usize, name: &str) -> Rig {
    let mut rig = rig_on(egui::vec2(860.0, 1880.0), lane);
    rig.app.theme.options.roomy_menus = true;
    rig.app.main_screen.half_open = true;
    rig.app.navigate(Nav::Show(View::Playlist));
    frames(&mut rig, 12);
    rig.app.navigate(Nav::Edit(1));
    rig.app.slots.audio_editor.editor.refit();
    frames(&mut rig, 40);
    // It opens folded, as low as the wave needs; a tap on its page's tab opens the page under it.
    let tabs = rig.ctx.read_response(desk("block", "tabs"));
    let tabs = tabs.expect("the tabs").rect;
    let tab = lane.saturating_sub(2) as f32;
    rig.click(tabs.left_center() + vec2(tabs.width() * (2.0 * tab + 1.0) / 10.0, 0.0));
    frames(&mut rig, 30);
    picture(&mut rig, name);
    frames(&mut rig, 3);
    rig
}

/// Whatever zoom a clip was left at, it shows whole when its editor is opened again, also by way of the mixer.
#[test]
fn a_clip_shows_whole_whenever_its_editor_comes_back() {
    use crate::ui::automation::geom::View as Zoom;
    use crate::ui::views::View;
    let mut rig = audio(0, "app_audio_back");
    let whole = rig.app.slots.audio_editor.editor.view_of();
    for way in [View::Mixer, View::Playlist] {
        for half in [true, false] {
            let close = Zoom {
                left: 1.0,
                beat_w: 3.0 * whole.beat_w,
                ..whole
            };
            (rig.app.slots.audio_editor.editor).set_view((1, 0, 1), close);
            frames(&mut rig, 3);
            assert_eq!(rig.app.slots.audio_editor.editor.view_of(), close);
            rig.app.main_screen.half_open = half;
            rig.app.navigate(Nav::Show(way));
            frames(&mut rig, 5);
            rig.app.navigate(Nav::Edit(1));
            frames(&mut rig, 40);
            let now = rig.app.slots.audio_editor.editor.view_of();
            assert_eq!(now.left, 0.0, "{way:?} {half}");
            assert!(
                (now.beat_w / whole.beat_w - 1.0).abs() < 0.03,
                "{way:?} {half}: {now:?}"
            );
        }
    }
}

pub(super) fn desk(row: &str, name: &str) -> egui::Id {
    egui::Id::new("audio_editor").with(row).with(name)
}

pub(super) fn press(pos: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

pub(super) fn slot(rig: &Rig) -> &crate::song::SamplerSlot {
    (rig.app.song.channels[1].lanes[0].clips[0]
        .file
        .sample
        .as_deref())
    .unwrap()
}

#[test]
fn the_audio_editors_clip_page_works_on_the_clip() {
    let mut rig = audio(0, "app_audio_clip");
    let steps = rig.app.history.steps();
    let level = slot(&rig).params[0];
    let knobs = egui::Id::new("audio_editor").with(("knobs", 2usize));
    turn(&mut rig, knobs.with("LEVEL"), -40.0);
    assert!(slot(&rig).params[0] < level);
    assert_eq!(rig.app.history.steps(), steps + 1);
    rig.click_id(desk("clip foot", "REV"));
    frames(&mut rig, 2);
    assert!(slot(&rig).file.reverse);
    rig.click_id(desk("clip foot", "LOOP"));
    frames(&mut rig, 2);
    assert_eq!(rig.app.song.play_loop, Some((0, 512)));
    rig.click_id(desk("clip foot", "LOOP"));
    frames(&mut rig, 2);
    assert_eq!(rig.app.song.play_loop, None);
    let muted = |rig: &Rig| rig.app.song.channels[1].lanes[0].clips[0].muted;
    rig.click_id(desk("clip foot", "M"));
    frames(&mut rig, 2);
    assert!(muted(&rig));
    rig.click_id(desk("clip foot", "M"));
    frames(&mut rig, 2);
    assert!(!muted(&rig));
    // The warp's mode is here too, as on the page beside.
    let mode = |rig: &Rig| slot(rig).file.edit.as_ref().map(|e| e.mode);
    let was = mode(&rig);
    rig.click_id(desk("block", "field").with("MODE"));
    frames(&mut rig, 2);
    assert_ne!(mode(&rig), was);
    // `MORE` lists the curves.
    rig.click_id(desk("clip foot", "MORE"));
    frames(&mut rig, 12);
    picture(&mut rig, "app_audio_more");
    assert_eq!(rig.app.slots.audio_editor.asked, None::<RowAction>);
}

#[test]
fn the_audio_editors_warp_and_slice_pages_work_on_the_clip() {
    let mut rig = audio(3, "app_audio_warp");
    rig.click_id(desk("warp foot", "PIN ALL"));
    frames(&mut rig, 3);
    let pins = |rig: &Rig| slot(rig).file.edit.as_ref().map_or(0, |e| e.pins.len());
    assert!(pins(&rig) >= 5, "{}", pins(&rig));
    picture(&mut rig, "app_audio_pins");
    frames(&mut rig, 3);
    rig.click_id(desk("warp foot", "CLEAR"));
    frames(&mut rig, 3);
    assert_eq!(pins(&rig), 0);
    let mut rig = audio(4, "app_audio_slice");
    rig.app.slots.audio_editor.editor.tools.picked = Some(5);
    frames(&mut rig, 3);
    rig.click_id(desk("slice foot", "M"));
    frames(&mut rig, 3);
    let muted = |rig: &Rig| {
        let edit = slot(rig).file.edit.as_ref();
        edit.is_some_and(|e| e.slices.get(5).is_some_and(|s| s.mute))
    };
    assert!(muted(&rig));
    // What sounds alone lights up, and no line runs through it.
    let places = slot(&rig).file.edit.as_ref().expect("cut").places();
    rig.app.slots.audio_editor.editor.tools.lit =
        Some(((places[2].0, places[6].1), rig.time + 0.1));
    picture(&mut rig, "app_audio_slice_lit");
    picture(&mut rig, "app_audio_slice_picked");
}

/// Playing, the sound behind the playhead lights up; and on a phone on its side the block stands beside it.
#[test]
fn the_audio_editor_is_written_as_pictures() {
    let mut rig = rig_on(egui::vec2(1880.0, 860.0), 0);
    rig.app.theme.options.roomy_menus = true;
    rig.app.slots.drum_editor.beside = true;
    frames(&mut rig, 30);
    picture(&mut rig, "app_audio_side");
    let mut rig = audio(0, "app_audio_clip2");
    rig.app.slots.audio_editor.editor.block.fold();
    rig.click_id(egui::Id::new(("transport", "play")));
    rig.frame(vec![]);
    rig.rec.0.borrow_mut().tick = 200;
    frames(&mut rig, 25);
    picture(&mut rig, "app_audio_playing");
    let mut rig = roll(2);
    rig.app.navigate(Nav::Edit(2));
    rig.app.slots.drum_editor.beside = true;
    rig.screen = egui::vec2(1880.0, 860.0);
    frames(&mut rig, 25);
    picture(&mut rig, "app_roll_values_side");
}

/// The middle of the row over the sound, and the grid's left and right edge there.
pub(super) fn row_of(rig: &Rig) -> (f32, [f32; 2]) {
    let grid = egui::Id::new("audio_editor").with("grid");
    let r = rig.ctx.read_response(grid).expect("the grid").rect;
    (
        r.top() + 0.4 * rig.app.u_px / rig.ctx.pixels_per_point(),
        [r.left(), r.right()],
    )
}

#[test]
fn the_fade_row_pulls_a_fade_and_its_curve_in_one_step() {
    let mut rig = audio(0, "app_audio_fade0");
    let clip = |rig: &Rig| rig.app.song.channels[1].lanes[0].clips[0].clone();
    let steps = rig.app.history.steps();
    assert_eq!(clip(&rig).fades(), (0, 0));
    let (y, [left, right]) = row_of(&rig);
    let u = rig.app.u_px / rig.ctx.pixels_per_point();
    // To the right makes it longer, in the soft curve it starts with.
    let from = egui::pos2(left + 0.3 * u, y);
    rig.press(from);
    for k in 1..=8 {
        rig.drag_to(from + egui::vec2(0.5 * u * k as f32, 0.0));
    }
    picture(&mut rig, "app_audio_fade_pull");
    rig.release(from + egui::vec2(4.0 * u, 0.0));
    frames(&mut rig, 3);
    let (fade, _) = clip(&rig).fades();
    assert!(fade > 20, "{fade}");
    assert_eq!(clip(&rig).fade_curves()[0], crate::song::fades::SOFT);
    assert_eq!(rig.app.history.steps(), steps + 1);
    // Up it is there sooner, as long as it was.
    let grip = egui::pos2(left + 4.0 * u, y);
    rig.press(grip);
    for k in 1..=8 {
        rig.drag_to(grip - egui::vec2(0.0, 0.5 * u * k as f32));
    }
    rig.release(grip - egui::vec2(0.0, 4.0 * u));
    frames(&mut rig, 3);
    assert_eq!(clip(&rig).fades().0, fade);
    assert_eq!(clip(&rig).fade_curves()[0], 0);
    assert_eq!(rig.app.history.steps(), steps + 2);
    // The other end has its own.
    let from = egui::pos2(right - 0.3 * u, y);
    rig.press(from);
    for k in 1..=8 {
        rig.drag_to(from - egui::vec2(0.6 * u * k as f32, 0.0));
    }
    rig.release(from - egui::vec2(4.8 * u, 0.0));
    frames(&mut rig, 3);
    assert_eq!(clip(&rig).fades().0, fade);
    assert!(clip(&rig).fades().1 > 20);
    frames(&mut rig, 240);
    picture(&mut rig, "app_audio_fades");
    // What is saved comes back.
    let saved = crate::flm::write(&rig.app.song).expect("writes");
    let song = crate::flm::read(&saved).expect("reads");
    let read = &song.channels[1].lanes[0].clips[0];
    assert_eq!(read.fades(), clip(&rig).fades());
    assert_eq!(read.fade_curves(), clip(&rig).fade_curves());
}

#[test]
fn a_held_marker_comes_closer_and_the_view_goes_back() {
    let mut rig = audio(3, "app_audio_hits");
    rig.click_id(desk("warp foot", "PIN ALL"));
    frames(&mut rig, 3);
    let at = |rig: &Rig| rig.app.slots.audio_editor.editor.view_of();
    let home = at(&rig);
    let (y, [left, right]) = row_of(&rig);
    let edit = slot(&rig).file.edit.clone().expect("a plan");
    let dst = edit.pins[2].dst;
    let beats = 4.0;
    let x = left + (dst * beats - home.left) as f32 * home.beat_w;
    assert!(x < right);
    let steps = rig.app.history.steps();
    rig.press(egui::pos2(x, y));
    frames(&mut rig, 70);
    let close = at(&rig);
    assert!(
        close.beat_w > 2.0 * home.beat_w,
        "{} {}",
        close.beat_w,
        home.beat_w
    );
    let now = left + (dst * beats - close.left) as f32 * close.beat_w;
    assert!(
        (now - x).abs() < 1.0,
        "it stays under the finger: {now} {x}"
    );
    let u = rig.app.u_px / rig.ctx.pixels_per_point();
    for k in 1..=6 {
        rig.drag_to(egui::pos2(x + 0.3 * u * k as f32, y));
    }
    picture(&mut rig, "app_audio_close");
    rig.release(egui::pos2(x + 1.8 * u, y));
    frames(&mut rig, 1);
    let moved = slot(&rig).file.edit.as_ref().expect("a plan").pins[2].dst;
    assert!(
        moved > dst && moved - dst < 0.05,
        "a fine way: {}",
        moved - dst
    );
    assert_eq!(rig.app.history.steps(), steps + 1);
    assert_eq!(at(&rig), close, "it waits");
    frames(&mut rig, 120);
    assert_eq!(at(&rig), home);
}

#[test]
fn the_slices_fade_knob_is_for_all_of_them_or_the_picked_one() {
    let mut rig = audio(4, "app_audio_slices");
    let knobs = egui::Id::new("audio_editor").with(("knobs", 4usize));
    turn(&mut rig, knobs.with("FADE"), 60.0);
    let fades = |rig: &Rig| -> Vec<f32> {
        let edit = slot(rig).file.edit.as_ref().expect("cut");
        edit.slices.iter().map(|s| s.fade[0]).collect()
    };
    let all = fades(&rig);
    assert!(
        all.len() > 2 && all.iter().all(|&ms| ms > 2.0 && ms == all[0]),
        "{all:?}"
    );
    rig.app.slots.audio_editor.editor.tools.picked = Some(1);
    frames(&mut rig, 3);
    turn(&mut rig, knobs.with("FADE"), 40.0);
    let one = fades(&rig);
    assert!(
        one[1] > all[1] && one[0] == all[0] && one[2] == all[2],
        "{one:?}"
    );
    picture(&mut rig, "app_audio_slice_fades");
}

/// An editor that opens over its clip pushes the clip's track up to its edge; one whose clip is in sight anyway leaves
/// the song where it is, and the song still scrolls under a finger.
#[test]
fn an_opening_editor_pushes_its_clip_up() {
    let open = |channel: usize| {
        let mut rig = pictures::rig();
        pictures::song(&mut rig);
        for _ in 0..11 {
            let kind = crate::song::ChannelKind::Synth(crate::song::SynthKind::SuperSaw);
            rig.app.add_bare_channel(kind, 0);
            let song = &mut rig.app.song;
            let notes = song.channels[2].lanes[0].clips[0].events.clone();
            let new = song.channels.last_mut().unwrap();
            new.lanes[0].add_clip(0, 4.0).events = notes;
        }
        rig.app.theme.options.roomy_menus = true;
        rig.app.settings.half_open_editors = true;
        rig.app.main_screen.half_open = true;
        rig.app.selected_channel = channel;
        rig.app.song_edited(SongEdit::Final, 0);
        frames(&mut rig, 4);
        rig.app.main_screen.scroll_y = 0.0;
        frames(&mut rig, 4);
        rig.app.navigate(Nav::Edit(channel));
        let mut seen = vec![rig.app.main_screen.scroll_y];
        for _ in 0..60 {
            frames(&mut rig, 1);
            seen.push(rig.app.main_screen.scroll_y);
        }
        (rig, seen)
    };
    let (rig, seen) = open(1);
    assert!(seen.iter().all(|&y| y == 0.0), "{seen:?}");
    assert!(rig.app.main_screen.lifting.is_none());

    let (mut rig, seen) = open(13);
    let end = *seen.last().unwrap();
    assert!(end > 0.0, "{seen:?}");
    assert!(seen.windows(2).all(|w| w[1] >= w[0]), "one way: {seen:?}");
    assert!(
        seen.iter().any(|&y| y > 0.0 && y < end),
        "it glides: {seen:?}"
    );
    assert!(rig.app.main_screen.lifting.is_none(), "it lets go");
    // It is not held: the song goes where a finger takes it.
    rig.app.main_screen.scroll_y = 0.0;
    frames(&mut rig, 10);
    assert_eq!(rig.app.main_screen.scroll_y, 0.0);
    let (mut rig, _) = open(13);
    picture(&mut rig, "next_lift");
}

/// Every cut has a grip of its own over the fades (owner, 27.12.: the fades' grips lay on the cuts), a held fade comes
/// closer without its slice running away, and the part of a slice that repeats is slid along its foot.
#[test]
fn a_cut_is_moved_a_fade_held_and_a_repeats_part_slid_with_a_finger() {
    let mut rig = audio(4, "app_audio_cuts");
    let u = rig.app.u_px / rig.ctx.pixels_per_point();
    let (y, [left, _]) = row_of(&rig);
    let view = |rig: &Rig| rig.app.slots.audio_editor.editor.view_of();
    let home = view(&rig);
    let x = |v: crate::ui::automation::geom::View, share: f64| {
        left + (share * 4.0 - v.left) as f32 * v.beat_w
    };
    let edit = |rig: &Rig| slot(rig).file.edit.clone().expect("a plan");
    // The slice is picked, so that its fades' grips show, and its cut still moves under the finger.
    rig.app.slots.audio_editor.editor.tools.picked = Some(2);
    frames(&mut rig, 2);
    let from = egui::pos2(x(home, 0.25), y);
    rig.press(from);
    for k in 1..=4 {
        rig.drag_to(from + vec2(0.35 * u * k as f32, 0.0));
    }
    rig.release(from + vec2(1.4 * u, 0.0));
    frames(&mut rig, 3);
    let plan = edit(&rig);
    let cut = plan.places()[2].0;
    let way = (cut - 0.25) * 4.0 * f64::from(home.beat_w);
    assert!(
        (way - 1.4 * f64::from(u)).abs() < 0.5 * f64::from(u),
        "{way}"
    );
    // The start's fade, held: the slice's start is still where it was, but for the fade itself.
    let fades = y + 0.95 * u;
    let grip = egui::pos2(x(home, cut) + 0.35 * u, fades);
    rig.press(grip);
    frames(&mut rig, 70);
    let close = view(&rig);
    assert!(close.beat_w > 2.0 * home.beat_w);
    let off = x(close, cut) - x(home, cut);
    assert!(off.abs() < 0.5 * u, "the slice ran off by {off}");
    rig.release(grip);
    frames(&mut rig, 150);
    // Four times, backwards: the foot's bar slides the part.
    let mut plan = edit(&rig);
    (plan.slices[5].repeat, plan.slices[5].reverse) = (4, true);
    let clip = &mut rig.app.song.channels[1].lanes[0].clips[0];
    clip.file.sample.as_mut().unwrap().file.edit = Some(plan.clone());
    rig.app.slots.audio_editor.editor.tools.picked = Some(5);
    frames(&mut rig, 4);
    picture(&mut rig, "app_audio_repeat");
    let grid = rig
        .ctx
        .read_response(egui::Id::new("audio_editor").with("grid"));
    let low = grid.expect("drawn").rect.bottom() - 0.5 * u;
    let place = plan.places()[5];
    let from = egui::pos2(x(home, place.0) + 0.4 * u, low);
    let steps = rig.app.history.steps();
    rig.press(from);
    let long = x(home, place.1) - x(home, place.0);
    for k in 1..=16 {
        rig.drag_to(from + vec2(0.75 * long * k as f32 / 16.0, 0.0));
    }
    picture(&mut rig, "app_audio_repeat_slid");
    rig.release(from + vec2(0.75 * long, 0.0));
    frames(&mut rig, 3);
    let part = edit(&rig).slices[5].part;
    // All of the way but what it takes to tell a slide from a tap.
    assert!(part > 0.5 && part < 1.0, "{part}");
    assert_eq!(rig.app.history.steps(), steps + 1);
    // The knob does the same, where the number of slices was.
    let knobs = egui::Id::new("audio_editor").with(("knobs", 4usize));
    turn(&mut rig, knobs.with("PART"), 60.0);
    assert!(edit(&rig).slices[5].part > part + 0.05);
}

/// A song's screen with keys on and off, the notes' block, the rack and the drums, in one look of the keys.
fn looks_of_keys(keys: crate::theme::look::Keys, theme: u32) {
    let mut rig = roll(1);
    let all = crate::theme::look::finished();
    let mut look = all.into_iter().find(|t| t.0 == theme).unwrap().3;
    look.keys = keys;
    rig.app.theme = crate::theme::Theme::solid(9, "Graphite", look);
    rig.app.song.channels[1].params.0[2] = 1.0;
    rig.app.song.channels[3].params.0[3] = 1.0;
    rig.app.song.play_loop = Some((0, 1024));
    rig.app.main_screen.column = (1.0, 1.0);
    frames(&mut rig, 6);
    let name = format!("look_keys_{keys:?}_{theme}").to_lowercase();
    picture(&mut rig, &format!("{name}_roll"));
    rig.app.navigate(Nav::Edit(1));
    frames(&mut rig, 30);
    picture(&mut rig, &format!("{name}_drums"));
}

#[test]
fn inverted_keys_are_pictures() {
    use crate::theme::look::Keys;
    looks_of_keys(Keys::Inverted, 9);
    looks_of_keys(Keys::Inverted, 22);
}

#[test]
fn the_other_looks_of_keys_are_pictures() {
    use crate::theme::look::Keys;
    looks_of_keys(Keys::Raised, 9);
    looks_of_keys(Keys::LitEdge, 9);
}

/// `FLIP`: every tap a new take of the loop, the takes stay to compare, the one that plays tapped brings back what was
/// there, `KEEP` holds one against new takes, and a held slice stays as it is. All of it is in the song: after a save and a
/// reload the takes are there, and one is pulled out as a sound.
#[test]
fn flip_makes_takes_of_a_loop() {
    let mut rig = audio(5, "app_audio_flip_first");
    let key = |name: &'static str| {
        egui::Id::new("audio_editor")
            .with("flip")
            .with(name)
            .with(name)
    };
    let take = |k: usize| egui::Id::new("audio_editor").with("flip").with(("take", k));
    let slices = |rig: &Rig| {
        let edit = slot(rig).file.edit.as_deref();
        edit.map_or(Vec::new(), |e| e.slices.clone())
    };
    assert!(slices(&rig).is_empty());
    rig.click_id(key("FLIP"));
    frames(&mut rig, 6);
    let first = slices(&rig);
    assert!(first.len() > 4);
    let grid = rig
        .ctx
        .read_response(egui::Id::new("audio_editor").with("grid"));
    let grid = grid.expect("the sound").rect;
    let at = pos2(grid.left() + 0.2 * grid.width(), grid.center().y);
    rig.frame(vec![egui::Event::PointerMoved(at), press(at, true)]);
    frames(&mut rig, 40);
    rig.frame(vec![press(at, false)]);
    frames(&mut rig, 6);
    assert_eq!(
        slices(&rig),
        first,
        "a held slice is locked and nothing else"
    );
    for _ in 0..3 {
        rig.click_id(key("FLIP"));
        frames(&mut rig, 6);
    }
    let last = slices(&rig);
    assert_ne!(last, first);
    picture(&mut rig, "app_audio_flip");
    // Back to the first take, then to the loop as it was.
    rig.click_id(take(0));
    frames(&mut rig, 6);
    assert_eq!(slices(&rig), first);
    rig.click_id(take(0));
    frames(&mut rig, 6);
    assert_eq!(slices(&rig), first, "once more it only plays");
    rig.click_id(egui::Id::new("audio_editor").with("flip").with("original"));
    frames(&mut rig, 6);
    assert!(slices(&rig).is_empty());
    picture(&mut rig, "app_audio_flip_original");
    rig.click_id(take(3));
    frames(&mut rig, 6);
    assert_eq!(slices(&rig), last);
    rig.click_id(key("KEEP"));
    frames(&mut rig, 6);
    assert_eq!(slices(&rig), last);
    for _ in 0..4 {
        rig.click_id(key("FLIP"));
        frames(&mut rig, 6);
    }
    let takes = |rig: &Rig| slot(rig).file.flips.clone().expect("takes");
    assert_eq!(
        takes(&rig).takes[3].as_ref().map(|t| &t.slices),
        Some(&last)
    );
    assert_eq!(takes(&rig).locks.len(), 1);
    picture(&mut rig, "app_audio_flip_kept");
    let bytes = crate::flm::write(&rig.app.song).expect("a song");
    let read = crate::flm::read(&bytes).expect("the same");
    let again = (read.channels.iter().flat_map(|c| &c.lanes))
        .flat_map(|l| &l.clips)
        .find_map(|c| c.file.sample.as_ref()?.file.flips.clone());
    assert_eq!(again, Some(takes(&rig)));
    // The editor as after a start of the app: the takes come from the song.
    rig.app.slots.audio_editor.editor.tools.flips = Default::default();
    frames(&mut rig, 3);
    rig.click_id(take(3));
    frames(&mut rig, 6);
    assert_eq!(slices(&rig), last);
    // An undo takes the pick back and leaves the takes.
    let ctx = rig.ctx.clone();
    let well = ctx.read_response(take(3)).expect("a well").rect.center();
    rig.frame(vec![egui::Event::PointerMoved(well), press(well, true)]);
    for k in 1..8 {
        let p = well - egui::vec2(0.0, 30.0 * k as f32);
        rig.frame(vec![egui::Event::PointerMoved(p)]);
    }
    assert!(
        crate::ui::file_drag::dragging(&ctx),
        "it is under the finger"
    );
}

/// A finger on a slice brings it close, `FLIP` and `ORIGINAL` are for it alone then, a tap beside it goes on to the next one,
/// and its key and Android's Back lead back to the very view from before. The ORIGINAL outlives all of it.
#[test]
fn a_tapped_slice_comes_into_focus_and_is_flipped_alone() {
    let mut rig = audio(5, "app_audio_focus_first");
    let own = |name: &'static str| egui::Id::new("audio_editor").with("flip").with(name);
    let (flip, original) = (own("FLIP").with("FLIP"), own("original"));
    let view = |rig: &Rig| rig.app.slots.audio_editor.editor.view_of();
    let focus = |rig: &Rig| rig.app.slots.audio_editor.editor.tools.focus();
    let slices = |rig: &Rig| {
        let edit = slot(rig).file.edit.as_deref();
        edit.map_or(Vec::new(), |e| e.slices.clone())
    };
    let flips = |rig: &Rig| slot(rig).file.flips.clone().expect("takes");
    let grid = rig
        .ctx
        .read_response(egui::Id::new("audio_editor").with("grid"));
    let grid = grid.expect("the sound").rect;
    let tap = |rig: &mut Rig, share: f32| {
        rig.click(pos2(grid.left() + share * grid.width(), grid.center().y));
        frames(rig, 30);
    };
    let whole = view(&rig);
    tap(&mut rig, 0.3);
    let i = focus(&rig).expect("in focus");
    let near = view(&rig);
    assert!(near.beat_w > 2.0 * whole.beat_w, "{near:?}");
    picture(&mut rig, "app_audio_focus");
    assert!(slot(&rig).file.edit.is_none(), "a look changes nothing");
    // The ORIGINAL plays: a take of its own comes of it, with only this slice another one.
    let steps = rig.app.history.steps();
    rig.click_id(flip);
    frames(&mut rig, 6);
    assert_eq!(rig.app.history.steps(), steps + 1);
    let base = flips(&rig).base;
    let changed = |a: &[honeydew_audio::clip_edit::Slice]| -> Vec<usize> {
        assert_eq!(a.len(), base.len());
        (0..a.len()).filter(|&k| a[k] != base[k]).collect()
    };
    assert_eq!(changed(&slices(&rig)), [i]);
    assert_eq!((flips(&rig).now, focus(&rig)), (Some(0), Some(i)));
    // Again and again in the same well, every time another one.
    for _ in 0..10 {
        let was = slices(&rig);
        rig.click_id(flip);
        frames(&mut rig, 6);
        assert_ne!(slices(&rig), was);
        assert_eq!(changed(&slices(&rig)), [i]);
    }
    assert!(flips(&rig).takes[1].is_none());
    assert_eq!(view(&rig), near);
    picture(&mut rig, "app_audio_focus_flipped");
    // The one beside it: what is left of it at the edge is enough for the finger.
    tap(&mut rig, 0.95);
    assert_eq!(focus(&rig), Some(i + 1));
    assert!(view(&rig).left > near.left);
    rig.click_id(flip);
    frames(&mut rig, 6);
    assert_eq!(changed(&slices(&rig)), [i, i + 1]);
    rig.click_id(original);
    frames(&mut rig, 6);
    assert_eq!(changed(&slices(&rig)), [i], "only this one is brought back");
    // A held take stays as it is: the throw is a new one.
    rig.click_id(own("KEEP").with("KEEP"));
    frames(&mut rig, 6);
    let held = flips(&rig).takes[0].clone();
    rig.click_id(flip);
    frames(&mut rig, 6);
    assert_eq!(
        (flips(&rig).now, flips(&rig).takes[0].clone()),
        (Some(1), held)
    );
    // Its key leads back to the very view, and so does Back.
    let field = egui::Id::new("audio_editor").with("block").with("field");
    let name = format!("SLICE {}", i + 2);
    rig.click_id(field.with(name.as_str()));
    frames(&mut rig, 30);
    assert_eq!((focus(&rig), view(&rig)), (None, whole));
    tap(&mut rig, 0.3);
    assert_eq!(focus(&rig), Some(i));
    let back = |pressed| egui::Event::Key {
        key: egui::Key::BrowserBack,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    rig.frame(vec![back(true), back(false)]);
    frames(&mut rig, 30);
    assert_eq!((focus(&rig), view(&rig)), (None, whole));
    assert!(rig.app.nav.overlays.is_empty(), "no question whether to go");
    // By hand on the other page, where the take goes along.
    let tabs = rig.ctx.read_response(desk("block", "tabs")).unwrap().rect;
    let page = |rig: &mut Rig, k: usize| {
        let x = tabs.left() + tabs.width() * (k as f32 + 0.5) / TABS as f32;
        rig.click(pos2(x, tabs.center().y));
        frames(rig, 30);
    };
    page(&mut rig, 2);
    tap(&mut rig, 0.3);
    assert_eq!(focus(&rig), Some(i));
    let before = (slices(&rig), flips(&rig));
    rig.click_id(desk("slice foot", "M"));
    frames(&mut rig, 6);
    assert_eq!(flips(&rig).takes[1].as_ref().unwrap().slices, slices(&rig));
    assert_ne!(slices(&rig), before.0);
    undo(&mut rig);
    assert_eq!((slices(&rig), flips(&rig)), before);
    page(&mut rig, 3);
    assert_eq!(focus(&rig), Some(i), "between the two pages it stays");
    page(&mut rig, 0);
    frames(&mut rig, 20);
    assert_eq!(view(&rig), whole);
    page(&mut rig, 3);
    rig.click_id(original);
    frames(&mut rig, 6);
    assert!(slices(&rig).is_empty());
    assert_eq!(flips(&rig).base, base, "bit for bit");
}

/// How many pages the block has.
const TABS: usize = 5;

/// The field over the heads: LOOP takes the loop away and brings it back, the position opens a list of places, and a menu
/// goes with the view it was opened in.
#[test]
fn the_head_field_jumps_and_loops() {
    let mut rig = roll(1);
    let id = |name: &'static str| egui::Id::new(("head field", name));
    rig.app.song.play_loop = Some((512, 1024));
    rig.app.navigate(Nav::Show(View::Playlist));
    frames(&mut rig, 4);
    rig.click_id(id("Loop"));
    frames(&mut rig, 2);
    assert_eq!(rig.app.song.play_loop, None);
    rig.click_id(id("Loop"));
    frames(&mut rig, 2);
    assert_eq!(rig.app.song.play_loop, Some((512, 1024)));

    rig.click_id(id("Position"));
    frames(&mut rig, 20);
    let backdrop = egui::Id::new("places").with("backdrop");
    picture(&mut rig, "places");
    assert!(rig.ctx.read_response(backdrop).is_some());
    rig.app.navigate(Nav::Edit(1));
    frames(&mut rig, 4);
    assert!(rig.ctx.read_response(backdrop).is_none());
}

/// CAPTURE: REC held opens the plate with what was heard, the song and the tracks that sounded, `INTO SONG` lays one down
/// where it was played as a track of its own, and the tray keeps one for later.
#[test]
fn capture_brings_back_what_was_heard() {
    use crate::audio_engine::SongAudioEngine;
    use honeydew_audio::device::AudioRenderer;
    let mut rig = roll(1);
    let bank = std::sync::Arc::new(crate::ui::capture::CaptureBank::default());
    let song = rig.app.song.clone();
    let samples = crate::sample_cache::SampleCache::default();
    let made =
        SongAudioEngine::with_input_and_capture(&song, 48_000.0, &samples, None, Some(&bank));
    let mut engine = made.expect("an engine");
    engine.play();
    let mut out = vec![0.0; 2 * 480];
    for _ in 0..600 {
        engine.render(&mut out, 2);
    }
    rig.app.captured.bank = Some(bank.clone());
    let rec = rig.ctx.read_response(egui::Id::new(("transport", "REC")));
    let rec = rec.expect("REC").rect.center();
    rig.frame(vec![egui::Event::PointerMoved(rec), press(rec, true)]);
    frames(&mut rig, 45);
    rig.frame(vec![press(rec, false)]);
    frames(&mut rig, 20);
    assert!(!rig.app.main_screen.armed, "a hold arms nothing");
    assert!(rig.app.captured.plate.open);
    let id = egui::Id::new("capture");
    let track = song.channels[2].id;
    rig.click_id(id.with(("source", track)));
    frames(&mut rig, 3);
    rig.click_id(id.with("keys").with("+ TRAY"));
    frames(&mut rig, 3);
    assert!(rig.app.captured.plate.tray[0].is_some());
    picture(&mut rig, "capture");
    let n = rig.app.song.channels.len();
    // A tap beside the part takes it there, a tap in it plays it, and another choice stops it.
    let tape = rig.ctx.read_response(id.with("tape")).unwrap().rect;
    let before = rig.app.captured.plate.part().unwrap();
    rig.click(tape.right_center() - vec2(20.0, 0.0));
    frames(&mut rig, 3);
    let after = rig.app.captured.plate.part().unwrap();
    assert!(after.from > before.from, "{before:?} {after:?}");
    rig.click(tape.right_center() - vec2(60.0, 0.0));
    assert!(rig.app.captured.plate.heard.1 > 0.0);
    frames(&mut rig, 40);
    picture(&mut rig, "capture_heard");
    // The first grip to the tape's beginning.
    let x = tape.left() + 30.0 + after.from as f32 / 288_000.0 * (tape.width() - 60.0);
    let grip = pos2(x, tape.center().y);
    rig.frame(vec![egui::Event::PointerMoved(grip), press(grip, true)]);
    for k in 1..=10 {
        let to = pos2(x + (tape.left() - x) * k as f32 / 10.0, grip.y);
        rig.frame(vec![egui::Event::PointerMoved(to)]);
    }
    rig.frame(vec![press(tape.left_center(), false)]);
    frames(&mut rig, 3);
    let longer = rig.app.captured.plate.part().unwrap();
    assert!(
        longer.from < after.from && longer.to == after.to,
        "{after:?} {longer:?}"
    );
    let now = rig.ctx.input(|i| i.time);
    assert!(rig.app.captured.plate.heard.1 <= now);
    picture(&mut rig, "capture_longer");
    // Two fingers draw the tape nearer, and what is taken stays; one finger on its seconds moves it along.
    let view = |rig: &Rig| rig.app.captured.plate.view.unwrap();
    let all = view(&rig);
    let touch = |id, phase, x: f32| egui::Event::Touch {
        device_id: egui::TouchDeviceId(0),
        id: egui::TouchId(id),
        phase,
        pos: pos2(x, tape.center().y),
        force: None,
    };
    let mid = tape.center().x;
    let at = |x: f32| egui::Event::PointerMoved(pos2(x, tape.center().y));
    use egui::TouchPhase::{End, Move, Start};
    rig.frame(vec![
        touch(1, Start, mid - 20.0),
        at(mid - 20.0),
        press(pos2(mid - 20.0, tape.center().y), true),
    ]);
    rig.frame(vec![touch(2, Start, mid + 20.0)]);
    for k in 1..=10 {
        let x = 20.0 + 6.0 * k as f32;
        rig.frame(vec![
            touch(1, Move, mid - x),
            at(mid - x),
            touch(2, Move, mid + x),
        ]);
    }
    rig.frame(vec![touch(2, End, mid + 80.0)]);
    let lift = pos2(mid - 80.0, tape.center().y);
    rig.frame(vec![
        touch(1, End, lift.x),
        press(lift, false),
        egui::Event::PointerGone,
    ]);
    frames(&mut rig, 3);
    let near = view(&rig);
    assert!(near.1 - near.0 < 0.6 * (all.1 - all.0), "{all:?} {near:?}");
    assert_eq!(rig.app.captured.plate.part(), Some(longer));
    picture(&mut rig, "capture_near");
    let secs = tape.left_top() + vec2(40.0, 12.0);
    rig.frame(vec![egui::Event::PointerMoved(secs), press(secs, true)]);
    for k in 1..=5 {
        rig.frame(vec![egui::Event::PointerMoved(
            secs + vec2(10.0 * k as f32, 0.0),
        )]);
    }
    rig.frame(vec![press(secs + vec2(50.0, 0.0), false)]);
    frames(&mut rig, 3);
    assert!(view(&rig).0 < near.0, "{near:?} {:?}", view(&rig));
    rig.click_id(id.with("keys").with("INTO SONG"));
    for _ in 0..200 {
        frames(&mut rig, 1);
        if rig.app.song.channels.len() > n {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(!rig.app.captured.plate.open);
    assert_eq!(rig.app.song.channels.len(), n + 1);
    let new = &rig.app.song.channels[3];
    assert_eq!(new.lanes[0].clips[0].start_tick % 512, 0);
    frames(&mut rig, 10);
    picture(&mut rig, "capture_into_song");
}

/// AUTO held: how a moved control is recorded, and the menu of the last control.
#[test]
fn auto_held_opens_the_ways_to_record() {
    let mut rig = roll(1);
    rig.app.main_screen.auto_plate = true;
    frames(&mut rig, 20);
    let id = egui::Id::new("auto_plate");
    picture(&mut rig, "auto_plate");
    rig.click_id(id.with("Latch"));
    frames(&mut rig, 3);
    assert_eq!(
        rig.app.main_screen.rec_mode,
        crate::ui::main_screen::RecMode::Latch
    );
    rig.click_id(id.with("control"));
    frames(&mut rig, 3);
    assert!(rig.app.nav.overlays.contains(&Overlay::CtrlMenu));
}

/// ROUNDS: keys played over the running clip without REC are kept pass by pass; a tapped one plays with the clip and
/// leaves the song alone until `ON TOP` or `KEEP`.
#[test]
fn rounds_are_heard_before_they_are_kept() {
    let mut rig = roll(1);
    let notes = |rig: &Rig| rig.app.song.channels[2].lanes[0].clips[0].events.clone();
    let was = notes(&rig);
    let now = |tick: u64, playing: bool| crate::app::note_record::Now {
        channel: 2,
        lane: Some(0),
        channels: vec![2],
        armed: false,
        playing,
        counting_in: false,
        jumped: false,
        tick,
        monitors: Vec::new(),
    };
    let ctx = rig.ctx.clone();
    let play = |rig: &mut Rig, tick: u64, keys: &[(u8, bool)]| {
        rig.app.note_record.keys = (keys.iter())
            .map(|&(k, on)| (2, k, on.then_some(0.8)))
            .collect();
        rig.app.rounds(&ctx, &now(tick, true));
        rig.app.note_record.keys.clear();
    };
    for (pass, key) in [(0, 60), (1, 63), (2, 67)] {
        for q in 0..4_u64 {
            let at = 512 * pass + 128 * q;
            play(&mut rig, at, &[(key + q as u8, true)]);
            play(&mut rig, at + 64, &[(key + q as u8, false)]);
        }
    }
    play(&mut rig, 3 * 512, &[]);
    assert_eq!(notes(&rig), was, "nothing is written by playing");
    let tabs = rig
        .ctx
        .read_response(egui::Id::new("piano_roll").with("block").with("tabs"));
    let tabs = tabs.expect("the tabs").rect;
    rig.click(tabs.left_center() + egui::vec2(0.875 * tabs.width(), 0.0));
    frames(&mut rig, 5);
    let id = egui::Id::new("rounds");
    rig.click_id(id.with(("well", 1_usize)));
    frames(&mut rig, 5);
    let heard = rig.app.with_round(&rig.app.song).expect("a round is heard");
    assert_eq!(
        heard.channels[2].lanes[0].clips[0].events.len(),
        was.len() + 4
    );
    assert_eq!(notes(&rig), was, "hearing writes nothing");
    picture(&mut rig, "rounds");
    crate::ui::rounds::page_ask(&rig.ctx, crate::ui::rounds::Ask::Keep);
    frames(&mut rig, 3);
    let kept = notes(&rig);
    assert_eq!(kept.len(), 4);
    assert!(matches!(
        kept[1],
        crate::song::Event::Note {
            pos: 128,
            key: 64,
            ..
        }
    ));
    assert!(rig.app.with_round(&rig.app.song).is_none());
}

/// A slice pulled out of the audio editor is a sound of its own: dropped on the playlist it makes a track, whose editor
/// opens.
#[test]
fn a_slice_pulled_out_lands_in_the_song_with_its_editor_open() {
    let mut rig = audio(2, "app_audio_pull");
    let n = rig.app.song.channels.len();
    let ctx = rig.ctx.clone();
    let free = pos2(400.0, 760.0);
    let start = pos2(400.0, 1500.0);
    rig.frame(vec![egui::Event::PointerMoved(start), press(start, true)]);
    crate::ui::file_drag::pull(&ctx, crate::ui::file_drag::Pull::Slice((0.0, 0.25)));
    frames(&mut rig, 3);
    assert!(
        crate::ui::file_drag::dragging(&ctx),
        "the slice is under the finger"
    );
    for k in 0..8 {
        let at = start + (free - start) * (k as f32 / 7.0);
        rig.frame(vec![egui::Event::PointerMoved(at)]);
    }
    super::audio_tools::picture_held(&mut rig, "slice_in_the_air");
    rig.frame(vec![press(free, false)]);
    for _ in 0..200 {
        frames(&mut rig, 1);
        if rig.app.song.channels.len() > n {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert_eq!(rig.app.song.channels.len(), n + 1);
    frames(&mut rig, 10);
    let at = rig.app.selected_channel;
    let clip = &rig.app.song.channels[at].lanes[0].clips[0];
    let sample = clip.file.sample.as_deref().expect("a sound");
    assert!(sample.name.contains("slice"), "{}", sample.name);
    assert_eq!(rig.app.nav.view, View::AudioEditor(at));
    picture(&mut rig, "slice_landed");
}

/// The rack, the editors and the mixer lie on each other as they were opened (owner, 29.12.): what was opened last is in
/// front, what lies behind it stays open and works where it is seen, and a key closes its panel wherever it lies.
#[test]
fn panels_lie_on_each_other_and_nothing_closes_by_itself() {
    use crate::ui::views::{Overlay, View};
    let mut rig = roll(0);
    let racked = |rig: &Rig| matches!(rig.overlays()[..], [Overlay::Rack(2)]);
    let on_roll = |rig: &Rig| matches!(rig.app.nav.view, View::PianoRoll(2));
    let key = |rig: &mut Rig, name: &str| {
        rig.click_id(egui::Id::new(("transport", name)));
        frames(rig, 14);
    };
    key(&mut rig, "editor");
    assert!(!racked(&rig) && rig.app.nav.view == View::Playlist);
    rig.app.settings.mod_bar = true;
    // The rack with a modulator's window, then the editor: it stands before both, and both are still open.
    key(&mut rig, "rack");
    let id = rig.app.song.channels[2].id;
    let mods = &mut rig.app.song.channels[2].file.mods;
    let source = crate::song::mods::ModSource::new(crate::song::mods::ModKind::Lfo, mods);
    let source_key = (id, source.id);
    mods.push(source);
    rig.app.slots.rack.mods.open(source_key);
    frames(&mut rig, 14);
    picture(&mut rig, "stack_rack_mod");
    key(&mut rig, "editor");
    assert!(racked(&rig) && on_roll(&rig) && rig.app.nav.rack_behind);
    assert!(rig.app.slots.rack.mods.is_open(source_key));
    picture(&mut rig, "stack_editor_first");
    let front = rig.app.main_screen.front.expect("the editor in front");
    // Its whole face is its own: no tap and no drag on it reaches the rack.
    let rack = rig.app.song.channels[2].rack.clone();
    for k in 0..40 {
        let at = front.min
            + front.size() * egui::vec2((k % 5) as f32 / 5.0 + 0.1, (k / 5) as f32 / 8.0 + 0.02);
        let hit = rig.ctx.layer_id_at(at).map(|l| l.order);
        let screen = [None, Some(egui::Order::Background)];
        assert!(
            screen.contains(&hit),
            "a window lies over the editor at {at:?}"
        );
    }
    assert_eq!(rack, rig.app.song.channels[2].rack);
    // The browser over them closes nothing.
    key(&mut rig, "sample_browser");
    assert!(rig.app.slots.rack.mods.is_open(source_key) && on_roll(&rig));
    key(&mut rig, "sample_browser");
    assert!(racked(&rig) && on_roll(&rig));
    // RACK closes the rack behind the editor, and opens it again before it.
    key(&mut rig, "rack");
    assert!(!racked(&rig) && on_roll(&rig));
    key(&mut rig, "rack");
    assert!(racked(&rig) && on_roll(&rig) && !rig.app.nav.rack_behind);
    picture(&mut rig, "stack_rack_first");
    // EDITOR closes the editor behind it, and nothing else.
    key(&mut rig, "editor");
    assert!(racked(&rig) && rig.app.nav.view == View::Playlist);
    // The mixer over the editor: the editor is there again once it closes.
    key(&mut rig, "editor");
    key(&mut rig, "mixer");
    assert!(racked(&rig) && rig.app.nav.view == View::Mixer);
    assert!(rig.app.nav.under.is_some());
    key(&mut rig, "mixer");
    assert!(racked(&rig) && on_roll(&rig));
    // Its key closes it behind the mixer.
    key(&mut rig, "mixer");
    key(&mut rig, "editor");
    assert!(rig.app.nav.view == View::Mixer && rig.app.nav.under.is_none());
    // SONG: everything down.
    key(&mut rig, "song");
    assert!(rig.overlays().is_empty() && rig.app.nav.view == View::Playlist);
}

/// The rack drawn up over the whole song, a hair short of its highest place: no press on it, of a tap or of a drag, reaches what lies under it.
#[test]
fn the_rack_lets_no_touch_through() {
    let mut rig = roll(0);
    rig.click_id(egui::Id::new(("transport", "editor")));
    frames(&mut rig, 20);
    rig.click_id(egui::Id::new(("transport", "rack")));
    rig.app.slots.rack.rest = Some(1702.0);
    frames(&mut rig, 40);
    rig.app.song.section_at(0, 1 << 16);
    rig.app.song.section_at(1 << 16, 1 << 17);
    frames(&mut rig, 2);
    let before = rig.app.song.sections.clone();
    let head = rig.app.main_screen.scroll_y;
    let screen = rig.ctx.content_rect();
    // Under it lie the song's parts and its loop band, under the keys of the rack's own head.
    let mut held = Vec::new();
    for k in 0..66 {
        let at = pos2(
            screen.width() * ((k % 22) as f32 + 0.5) / 22.0,
            82.0 + (k / 22) as f32 * 5.0,
        );
        rig.frame(vec![egui::Event::PointerMoved(at)]);
        rig.frame(vec![press(at, true)]);
        if rig.app.main_screen.parts.busy() {
            held.push(at);
        }
        // Let go elsewhere, so that no key of the rack does its work.
        let off = pos2(430.0, at.y);
        rig.frame(vec![egui::Event::PointerMoved(off)]);
        rig.frame(vec![press(off, false)]);
        assert_eq!(rig.overlays(), [crate::ui::views::Overlay::Rack(2)]);
        rig.app.slots.rack.rest = Some(1702.0);
    }
    let top = rig.app.main_screen.rack_top;
    assert!(
        held.is_empty(),
        "the rack at {top}: PARTS took the press at {held:?}"
    );
    assert_eq!(rig.app.song.sections.clone(), before);
    assert_eq!(rig.app.main_screen.scroll_y, head);
}
