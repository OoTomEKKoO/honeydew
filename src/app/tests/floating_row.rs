//! The floating row in the three editors, in the app, the same in each: a zoom hides it, a release on the selection
//! brings it back. A tap on a showing selection deselects it, so a long press brings it back.

use super::*;

/// A two-finger pinch by 1.5 around `at`, which keeps the point under it in place.
fn zoom(rig: &mut Rig, at: Pos2) {
    rig.two_finger_zoom(at);
}

/// A long press at `at`: released in place 0.4 s after the press (the rig's frames are 0.1 s apart).
fn long_press(rig: &mut Rig, at: Pos2) {
    rig.press(at);
    for _ in 0..3 {
        rig.frame(vec![]);
    }
    rig.release(at);
}

/// A tap on the clip at `at`, which selects it, and a second one (no double tap), which shows its row.
fn two_taps(rig: &mut Rig, at: Pos2) {
    rig.click(at);
    for _ in 0..4 {
        rig.frame(vec![]);
    }
    rig.click(at);
}

/// Selects with `select` at `at`, then checks the row shows, a zoom hides it and a long press at the same place
/// (still on the selection) brings it back.
fn hides_and_comes_back(rig: &mut Rig, editor: &str, at: Pos2, select: fn(&mut Rig, Pos2)) {
    select(rig, at);
    rig.frame(vec![]);
    assert!(rig.painted("Copy"), "{editor}: shown");
    zoom(rig, at);
    assert!(!rig.painted("Copy"), "{editor}: hidden by the zoom");
    rig.frame(vec![]);
    assert!(!rig.painted("Copy"), "{editor}: still hidden");
    long_press(rig, at);
    rig.frame(vec![]);
    assert!(rig.painted("Copy"), "{editor}: back");
}

#[test]
fn every_editor_hides_its_floating_row_on_a_zoom_and_shows_it_again_on_the_selection() {
    let mut rig = Rig::with_drums_and_synth();
    // The playlist: a tap on a clip selects it, the next shows its row (on the synth, so that the drum editor's grid stays as it was).
    rig.app.song.channels[2].lanes[0].add_clip(0, 16.0);
    rig.frame(vec![]);
    hides_and_comes_back(&mut rig, "playlist", lane(2), two_taps);
    // The piano roll: a tap on an empty cell adds a note, a long press selects it. Near the grid's left edge, so
    // that the zoom's scroll stays in range and the note under the pointer.
    rig.edit(2);
    rig.slide_split();
    // The note starts on the step nearest the tap (up to 8 points right of it) and is a beat (64 points) long.
    let cell = pos2(60.0, 200.0);
    rig.click(cell);
    hides_and_comes_back(&mut rig, "piano roll", cell + vec2(10.0, 0.0), long_press);
    // The drum editor: a tap on a step adds a hit, a long press selects it.
    rig.edit(1);
    rig.slide_split();
    let step = rig.step(0, 2);
    rig.click(step);
    hides_and_comes_back(&mut rig, "drum editor", step, long_press);
}

#[test]
fn the_playlists_row_waits_at_the_grids_right_edge_while_the_selected_copy_is_past_it() {
    // Horizontally off-screen, the row is held at the viewport edge (x = … right edge − W). The
    // grid is x 48..1170; a beat is 38.4 points; the 6-button row is 384 wide (64 a button).
    let mut rig = Rig::with_drums_and_synth();
    rig.app.song.channels[1].lanes[0].add_clip(24 * crate::song::PPQ, 4.0);
    rig.frame(vec![]);
    // Beat 24 is x 969.6: the clip spans x 969.6..1123.2.
    two_taps(&mut rig, pos2(1060.0, header(1).y));
    rig.frame(vec![]);
    let copy = egui::Id::new(("clip_button", 0_usize));
    let duplicate = egui::Id::new(("clip_button", 1_usize));
    let row_left = |rig: &Rig| (rig.ctx.read_response(copy)).map(|r| r.rect.center().x - 32.0);
    let right = 1170.0 - 384.0 - 1.4 * 0.2 * U;
    assert_eq!(
        row_left(&rig).map(f32::round),
        // Centred on the finger (x 868..1252), but held inside the viewport: its frame ends at the grid's right edge.
        Some(right.round()),
        "centred on the finger, inside the viewport"
    );
    // Duplicate puts the copy right after the clip and selects it: beat 28 (still partly in view), then beat 32
    // (x 1276.8, past the grid). The row stays shown, the finger where it was.
    for _ in 0..2 {
        rig.click_id(duplicate);
        rig.frame(vec![]);
    }
    let starts: Vec<u32> = (rig.app.song.channels[1].lanes[0].clips.iter())
        .map(|c| c.start_tick / crate::song::PPQ)
        .collect();
    assert_eq!(starts, [24, 28, 32]);
    rig.frame(vec![]);
    let held = row_left(&rig).expect("the row");
    assert!(
        (held - right).abs() < 1e-2,
        "held at the right edge: {held}"
    );
}

#[test]
fn a_tap_on_an_overlay_over_the_selection_brings_no_row_back() {
    // The rack draws in the editors' layer. A selected clip spans the grid under it; a tap on the rack's background
    // over the clip is the rack's, not the clip's.
    let mut rig = Rig::with_drums_and_synth();
    rig.app.song.channels[1].lanes[0].add_clip(0, 64.0);
    rig.frame(vec![]);
    let at = pos2(300.0, header(1).y);
    two_taps(&mut rig, at);
    rig.frame(vec![]);
    assert!(rig.painted("Copy"), "shown");
    zoom(&mut rig, at);
    assert!(!rig.painted("Copy"), "hidden by the zoom");
    rig.app.navigate(Nav::Open(Overlay::Rack(2)));
    rig.slide_rack();
    rig.click(pos2(645.0, header(1).y));
    rig.frame(vec![]);
    assert!(!rig.painted("Copy"), "still hidden");
    // The same long press with the rack closed brings it back (a tap on the selected current clip deselects it).
    rig.app.navigate(Nav::Close);
    // Sliding out, the rack resizes the editor's grid, which hides the row: the long press comes once it is out.
    rig.slide_rack();
    long_press(&mut rig, pos2(645.0, header(1).y));
    rig.frame(vec![]);
    assert!(rig.painted("Copy"), "back");
}

/// With a selection at `at` and its row shown: a zoom there hides the row, and a tap at `at` with the rack open over it
/// is the rack's, which brings no row back. The rack is closed again after.
fn a_tap_on_the_rack_is_not_the_editors(rig: &mut Rig, editor: &str, at: Pos2) {
    // The rig's rack: x 530..1170, down to the panel.
    let rack = egui::Rect::from_min_max(pos2(530.0, 0.0), pos2(1170.0, PANEL_TOP));
    assert!(rack.contains(at), "{editor}: under the rack");
    rig.frame(vec![]);
    assert!(rig.painted("Copy"), "{editor}: shown");
    zoom(rig, at);
    assert!(!rig.painted("Copy"), "{editor}: hidden by the zoom");
    rig.app.navigate(Nav::Open(Overlay::Rack(2)));
    rig.slide_rack();
    rig.click(at);
    rig.frame(vec![]);
    assert!(!rig.painted("Copy"), "{editor}: still hidden");
    rig.app.navigate(Nav::Close);
    // Sliding out, the rack resizes the editor's grid, which hides the row: the tap comes once it is out.
    rig.slide_rack();
}

#[test]
fn a_tap_on_the_rack_over_a_selection_brings_no_row_back_in_the_piano_roll() {
    // The piano roll's floating row takes `covered` too. With the rack closed, the same tap brings the row back.
    let mut rig = Rig::with_drums_and_synth();
    rig.edit(2);
    rig.slide_split();
    let cell = pos2(700.0, 200.0);
    rig.click(cell);
    // On the note: it starts on the step nearest the tap (up to 8 points right of it) and is a beat long.
    let on = cell + vec2(10.0, 0.0);
    long_press(&mut rig, on);
    a_tap_on_the_rack_is_not_the_editors(&mut rig, "piano roll", on);
    long_press(&mut rig, on);
    rig.frame(vec![]);
    assert!(rig.painted("Copy"), "back");
}

#[test]
fn a_tap_on_the_rack_over_a_selection_brings_no_row_back_in_the_step_view() {
    // The step view's floating row takes `covered` too. With the rack closed, the same tap brings the row back.
    let mut rig = Rig::with_drums_and_synth();
    rig.edit(1);
    rig.slide_split();
    // Under the rack: step 10, in the right half of the one bar on screen.
    let step = rig.step(0, 10);
    rig.click(step);
    long_press(&mut rig, step);
    a_tap_on_the_rack_is_not_the_editors(&mut rig, "step view", step);
    long_press(&mut rig, step);
    rig.frame(vec![]);
    assert!(rig.painted("Copy"), "back");
}

#[test]
fn a_tap_on_the_rack_over_a_selection_brings_no_row_back_in_the_drum_note_grid() {
    // The free note-grid's floating row takes `covered` too. (There a tap on the selected hit deselects it, so no
    // tap with the rack closed follows.)
    use crate::song::{DrumGrid, LaneKind};
    let mut rig = Rig::with_drums_and_synth();
    let drums = &mut rig.app.song.channels[1];
    let lane = drums.add_lane(LaneKind::Drums);
    drums.lanes[lane].grid = DrumGrid::Notes;
    drums.lanes[lane].add_clip(0, 16.0);
    rig.app.song_edited(SongEdit::Final, 0);
    let key = ClipKey {
        channel: 1,
        lane,
        id: 1,
    };
    rig.app.navigate(Nav::EditClip(key));
    rig.slide_split();
    rig.frame(vec![]);
    let grid = (rig
        .ctx
        .read_response(egui::Id::new("drum_grid").with("grid")))
    .unwrap()
    .rect;
    // A tap adds a hit (at 1 point a tick: 608..640, x 704..736), a tap on it selects it.
    let hit = pos2(710.0, grid.top() + U);
    rig.click(hit);
    // On the hit, which starts on the step nearest the tap.
    let hit = hit + vec2(10.0, 0.0);
    rig.click(hit);
    a_tap_on_the_rack_is_not_the_editors(&mut rig, "drum note grid", hit);
}

#[test]
fn two_taps_on_a_clip_of_another_track_show_the_row_over_it() {
    // The selection moves to another track row, which is no scroll of the track list: the finger's lift still
    // shows the row.
    let mut rig = Rig::with_drums_and_synth();
    // Long clips, and each tap well away from the last row (a 6-button row is 384 wide and, on the first track, has no room
    // above the clip: it sits below it, over the next track's tap).
    for channel in [1, 2] {
        rig.app.song.channels[channel].lanes[0].add_clip(0, 16.0);
    }
    rig.frame(vec![]);
    for (track, x) in [(1, 100.0), (2, 600.0), (1, 100.0)] {
        two_taps(&mut rig, pos2(x, header(track).y));
        rig.frame(vec![]);
        assert!(
            rig.painted("Copy"),
            "track {track}: shown over the tapped clip"
        );
    }
}

#[test]
fn a_scroll_of_the_track_list_hides_the_row_whether_by_a_few_points_or_by_whole_rows() {
    // The key is the list's scroll, not what is in view: a scroll by exactly a row (2 U = 64) puts the same tops in
    // view, with other rows.
    let mut rig = Rig::new();
    for _ in 0..6 {
        let kind = ChannelKind::Synth(SynthKind::MiniSynth);
        rig.app.add_bare_channel(kind, 0);
    }
    rig.app.song.channels[1].lanes[0].add_clip(0, 8.0);
    rig.frame(vec![]);
    let mut y = header(1).y;
    two_taps(&mut rig, pos2(100.0, y));
    rig.frame(vec![]);
    assert!(rig.painted("Copy"), "shown");
    for by in [10.0, 64.0] {
        let was = rig.app.main_screen.scroll_y;
        rig.wheel(pos2(600.0, 250.0), -by);
        for _ in 0..10 {
            rig.frame(vec![]);
        }
        y -= rig.app.main_screen.scroll_y - was;
        assert!((rig.app.main_screen.scroll_y - was - by).abs() < 0.1);
        assert!(!rig.painted("Copy"), "hidden by a scroll of {by}");
        rig.frame(vec![]);
        assert!(!rig.painted("Copy"), "{by}: it stays hidden");
        long_press(&mut rig, pos2(100.0, y.max(header(0).y)));
        rig.frame(vec![]);
        assert!(rig.painted("Copy"), "{by}: back on a long press");
    }
}

/// A tap on a ruler at `tap` (`one_frame`: pressed and released in one frame, a touchpad's tap-to-click) seeks to
/// `tick`; once the output reports it there, no floating row shows and the play box sits on the ruler (y 0 down: the
/// editors fill the window) with its left edge on `x`, the new playhead's.
fn ruler_tap(rig: &mut Rig, editor: &str, tap: Pos2, one_frame: bool, (tick, x): (u64, f32)) {
    rig.take();
    if one_frame {
        rig.frame(vec![egui::Event::PointerMoved(tap)]);
        rig.frame(vec![button_event(tap, true), button_event(tap, false)]);
    } else {
        rig.click(tap);
    }
    assert_eq!(rig.take(), [format!("Seek {tick}")], "{editor}");
    rig.rec.0.borrow_mut().tick = tick;
    // The play box fades in, a fifth of the way a frame.
    for _ in 0..40 {
        rig.frame(vec![]);
    }
    assert!(!rig.painted("Copy"), "{editor}: no row");
    let shown = rig.play_box_in(0.0..ROWS + U);
    assert_eq!(shown, Some((r3(x), 255)), "{editor}: the play box");
}

#[test]
fn a_ruler_tap_deselects_seeks_and_shows_the_play_box_where_it_tapped() {
    let mut rig = Rig::with_drums_and_synth();
    // The playlist: a tap on a clip selects it. Its ruler: tick 0 on the grid's left edge (2 U + t, t = 2 points),
    // a beat 1.2 U.
    rig.app.song.channels[2].lanes[0].add_clip(0, 16.0);
    rig.frame(vec![]);
    two_taps(&mut rig, lane(2));
    rig.frame(vec![]);
    assert!(rig.painted("Copy"), "playlist: shown");
    let left = 2.0 * U + 2.0;
    let beat = |b: f32| pos2(left + b * 1.2 * U, RULER_Y);
    ruler_tap(&mut rig, "playlist", beat(5.0), false, (640, beat(5.0).x));
    // The piano roll, a beat 2 U: a tap on an empty cell adds a note, a long press selects it.
    rig.edit(2);
    rig.slide_split();
    let cell = pos2(60.0, 200.0);
    rig.click(cell);
    long_press(&mut rig, cell + vec2(10.0, 0.0));
    rig.frame(vec![]);
    assert!(rig.painted("Copy"), "piano roll: shown");
    // The roll's ruler starts at its own grid's edge, not the playlist's column.
    let grid = egui::Id::new("piano_roll").with("grid");
    let grid = rig.settled(grid).expect("the roll's grid");
    let beat = |b: f32| pos2(grid.left() + b * 2.0 * U, grid.top() - 10.0);
    ruler_tap(&mut rig, "piano roll", beat(3.0), false, (384, beat(3.0).x));
    // Nothing selected (the note made the loop a bar), a touchpad's tap.
    let b1 = beat(1.0);
    ruler_tap(&mut rig, "roll, one frame", b1, true, (128, b1.x));
    // Content the song never plays (the clip shows only its first two beats): the seek goes where the clip's origin
    // plays it, and the playhead shows there, folded into the loop.
    rig.app.song.channels[2].lanes[0].clips[0].visible_len_beats = 2.0;
    let b3 = beat(3.0);
    ruler_tap(&mut rig, "roll, unplayed", b3, false, (384, b3.x));
    // The drum editor: a tap on a step adds a hit, a long press selects it. On the ruler, step 4 is tick 128.
    rig.edit(1);
    rig.slide_split();
    let step = rig.step(0, 2);
    rig.click(step);
    long_press(&mut rig, step);
    rig.frame(vec![]);
    assert!(rig.painted("Copy"), "drum editor: shown");
    let (x0, step_w) = (rig.app.slots.drum_editor.step.time_axis()).expect("drawn");
    let (tap, x) = (pos2(rig.step(0, 4).x, grid.top() - 10.0), x0 + 4.0 * step_w);
    ruler_tap(&mut rig, "drum editor", tap, false, (128, x));
}
