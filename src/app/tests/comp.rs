//! Two and three sounds in one clip, the whole way with a finger: a sound dropped into the audio editor, the sheet that asks
//! what becomes of it, the lanes and the `COMP` page. The pictures go to `target/preview/`.

use super::audio_tools::picture;
use super::blocks::{audio, desk, frames, press, row_of, slot, undo};
use super::*;
use crate::song::comp::{Comp, Part};
use crate::ui::audio_editor::COMP;
use crate::ui::file_drag;
use crate::ui::views::preset_picker::join_workers;
use honeydew_audio::wav_writer::float32_wav;

const RATE: u32 = 44_100;

/// `seconds` of short notes at `hz`, a fifth of a second each, in both sides.
fn notes(hz: f32, seconds: f32) -> Vec<u8> {
    let side = |gain: f32| -> Vec<f32> {
        (0..(seconds * RATE as f32) as usize)
            .map(|i| {
                let t = i as f32 / RATE as f32;
                let fall = (-(t % 0.2) * 9.0).exp();
                gain * fall * (t * hz * std::f32::consts::TAU).sin()
            })
            .collect()
    };
    float32_wav(RATE, &[side(0.7), side(0.5)])
}

/// Lets the worker and the streaming renders come home.
fn settle(rig: &mut Rig) {
    for _ in 0..12 {
        join_workers();
        frames(rig, 3);
    }
}

/// Drops the file `name` of `My Samples` onto the open editor's wave.
fn drop_in(rig: &mut Rig, name: &str) {
    let file = rig
        .app
        .files
        .user_dir()
        .expect("a folder")
        .join("My Samples")
        .join(name);
    let (y, [left, right]) = row_of(rig);
    let (from, to) = (pos2(300.0, 300.0), pos2(0.5 * (left + right), y + 200.0));
    rig.frame(vec![egui::Event::PointerMoved(from), press(from, true)]);
    file_drag::start(&rig.ctx, &file, name);
    for k in 0..=6 {
        let at = from + (to - from) * (k as f32 / 6.0);
        rig.frame(vec![egui::Event::PointerMoved(at)]);
    }
    rig.frame(vec![press(to, false)]);
    settle(rig);
    frames(rig, 25);
}

fn pick(rig: &mut Rig, way: &'static str) {
    rig.click_id(egui::Id::new("drop sheet").with(way));
    settle(rig);
    frames(rig, 30);
}

/// The editor on the clip's page with two more sounds in `My Samples`: one not quite as long as the loop, one half as long.
fn two(name: &str) -> Rig {
    let mut rig = audio(0, name);
    for (file, hz, seconds) in [("answer.wav", 330.0, 1.9), ("third.wav", 220.0, 1.0)] {
        let path = std::path::Path::new("My Samples").join(file);
        rig.app.files.keep_user_file(&path, notes(hz, seconds));
    }
    rig
}

fn comp(rig: &Rig) -> Comp {
    (**slot(rig).file.comp.as_ref().expect("lanes")).clone()
}

fn editor_id(id: impl std::hash::Hash) -> egui::Id {
    egui::Id::new("audio_editor").with(id)
}

fn page_id(id: impl std::hash::Hash) -> egui::Id {
    editor_id("comp").with(id)
}

/// The middle of lane `k` at share `t` of the clip.
fn at(rig: &Rig, k: usize, t: f64) -> egui::Pos2 {
    let key = rig
        .ctx
        .read_response(editor_id(("lane", k)))
        .expect("its key");
    let (_, [left, _]) = row_of(rig);
    let view = rig.app.slots.audio_editor.editor.view_of();
    let beat = t * 4.0 - view.left;
    pos2(left + beat as f32 * view.beat_w, key.rect.center().y)
}

fn swipe(rig: &mut Rig, k: usize, from: f64, to: f64, end: bool) {
    let (a, b) = (at(rig, k, from), at(rig, k, to));
    rig.press(a);
    for n in 1..=8 {
        rig.drag_to(a + (b - a) * (n as f32 / 8.0));
    }
    assert_eq!(at(rig, k, from), a, "the view stays under the finger");
    if end {
        rig.release(b);
        settle(rig);
    }
}

fn who(plan: &[Part], t: f64) -> usize {
    plan.iter().find(|p| t < p.end).expect("a part").lane
}

fn heard(rig: &Rig) -> Arc<honeydew_audio::sample::SampleData> {
    rig.app.audio.samples.heard(slot(rig)).expect("a sound")
}

#[test]
fn a_second_sound_dropped_in_is_asked_about_and_swiped_into_the_first() {
    let mut rig = two("app_comp_before");
    let steps = rig.app.history.steps();
    let alone = heard(&rig);
    let before = rig.app.song.clone();
    drop_in(&mut rig, "answer.wav");
    assert!(rig.app.dropped.is_some(), "it asks");
    assert!(rig.app.song == before, "and nothing has changed yet");
    picture(&mut rig, "app_comp_ask");
    pick(&mut rig, "COMP");
    assert_eq!(rig.app.history.steps(), steps + 1);
    assert_eq!(rig.app.slots.audio_editor.editor.lane, COMP);
    let first = comp(&rig);
    assert_eq!((first.count(), first.now), (2, Some(0)));
    assert!(first.plan.iter().any(|p| p.lane == 1));
    // As long as it was, and the new one fitted to that.
    assert_eq!(heard(&rig).frames(), alone.frames());
    let lane = &first.lanes[0].file;
    assert!(
        (lane.stretch_ratio - 2.0 / 1.9).abs() < 1e-3,
        "{}",
        lane.stretch_ratio
    );
    assert_eq!(
        rig.app.song.channels[1].lanes[0].clips[0].loop_len_beats,
        4.0
    );
    // The engine plays what was put together, and the playlist shows it.
    let whole = rig.app.audio.samples.slot(slot(&rig)).expect("rendered");
    let here = slot(&rig).clone();
    let shown = rig.app.audio.samples.composite(&here).expect("a picture");
    assert!(Arc::ptr_eq(&shown.data, &whole));
    picture(&mut rig, "app_comp_two");

    // A swipe over the second half of the first beat and some of the next: whole cells of the grid, one step.
    rig.click_id(page_id("HALVES"));
    settle(&mut rig);
    let halves = comp(&rig).plan;
    assert_eq!((who(&halves, 0.2), who(&halves, 0.7)), (0, 1));
    let steps = rig.app.history.steps();
    swipe(&mut rig, 1, 0.15, 0.3, false);
    picture_with_finger(&mut rig, "app_comp_swipe");
    assert_eq!(comp(&rig).plan, halves, "until the finger is up");
    let to = at(&rig, 1, 0.3);
    rig.release(to);
    settle(&mut rig);
    let swiped = comp(&rig).plan;
    assert_eq!(rig.app.history.steps(), steps + 1);
    assert_eq!(
        [0.1, 0.2, 0.28, 0.45, 0.7].map(|t| who(&swiped, t)),
        [0, 1, 1, 0, 1]
    );
    let sixteenths = swiped
        .iter()
        .all(|p| (p.end * 64.0 - (p.end * 64.0).round()).abs() < 1e-9);
    assert!(sixteenths, "on the grid: {swiped:?}");
    undo(&mut rig);
    settle(&mut rig);
    assert_eq!(comp(&rig).plan, halves);
    // A tap takes one cell.
    let p = at(&rig, 1, 0.01);
    rig.click(p);
    settle(&mut rig);
    assert_eq!([0.005, 0.3].map(|t| who(&comp(&rig).plan, t)), [1, 0]);

    // Dice, the wells and KEEP.
    rig.click_id(page_id("DICE").with("DICE"));
    settle(&mut rig);
    let thrown = comp(&rig);
    assert_eq!(thrown.now, Some(2));
    rig.click_id(page_id("KEEP").with("KEEP"));
    frames(&mut rig, 3);
    assert!(comp(&rig).takes[2].as_ref().unwrap().held);
    rig.click_id(page_id(("take", 0usize)));
    settle(&mut rig);
    assert_eq!((comp(&rig).now, &comp(&rig).plan), (Some(0), &first.plan));
    picture(&mut rig, "app_comp_wells");

    // Saved and read again it is the same.
    let saved = crate::flm::write(&rig.app.song).expect("writes");
    let read = crate::flm::read(&saved).expect("reads");
    let sample = read.channels[1].lanes[0].clips[0].file.sample.as_deref();
    assert_eq!(sample.unwrap().file.comp.as_deref(), Some(&comp(&rig)));
    // And its sounds are the song's: for an export, for what is missing, for what may be deleted.
    let keys = crate::sample_cache::SampleCache::referenced(&rig.app.song);
    for name in ["loop.wav", "answer.wav"] {
        let has = |k: &crate::sample_cache::SampleKey| format!("{k:?}").contains(name);
        assert!(keys.iter().any(has), "{name}: {keys:?}");
    }
}

/// [`picture`] while the finger stays where it is.
fn picture_with_finger(rig: &mut Rig, name: &str) {
    super::audio_tools::picture_held(rig, name);
}

#[test]
fn the_other_pages_work_on_the_lane_that_is_picked() {
    let mut rig = two("app_comp_lanes0");
    drop_in(&mut rig, "answer.wav");
    pick(&mut rig, "COMP");
    let tab = |rig: &mut Rig, k: usize| {
        let tabs = rig.ctx.read_response(desk("block", "tabs")).unwrap().rect;
        let x = tabs.left() + tabs.width() * (k as f32 + 0.5) / 5.0;
        rig.click(pos2(x, tabs.center().y));
        frames(rig, 40);
    };
    tab(&mut rig, 3);
    assert_eq!(slot(&rig).picked(), 1);
    picture(&mut rig, "app_comp_flip");
    // A roll of B's slices leaves A as it is.
    let steps = rig.app.history.steps();
    let a = slot(&rig).solo(0);
    rig.click_id(editor_id("flip").with("FLIP").with("FLIP"));
    settle(&mut rig);
    assert_eq!(rig.app.history.steps(), steps + 1);
    assert_eq!(slot(&rig).solo(0), a);
    assert!(slot(&rig).lane(1).file.flips.is_some());
    // A tap on the other wave picks it, and so does its key; neither is a step.
    let steps = rig.app.history.steps();
    let p = at(&rig, 0, 0.4);
    rig.click(p);
    frames(&mut rig, 4);
    assert_eq!((slot(&rig).picked(), rig.app.history.steps()), (0, steps));
    rig.click_id(editor_id(("lane", 1usize)));
    frames(&mut rig, 4);
    assert_eq!((slot(&rig).picked(), rig.app.history.steps()), (1, steps));
    // A slice of B in focus.
    tab(&mut rig, 2);
    let p = at(&rig, 1, 0.3);
    rig.click(p);
    frames(&mut rig, 60);
    assert!(rig.app.slots.audio_editor.editor.tools.focus().is_some());
    picture(&mut rig, "app_comp_slice_focus");
    tab(&mut rig, 1);
    picture(&mut rig, "app_comp_warp");
    // B's level, not A's.
    tab(&mut rig, 0);
    let level = [0, 1].map(|k| slot(&rig).lane(k).params[0]);
    super::blocks::turn(&mut rig, editor_id(("knobs", 2usize)).with("LEVEL"), -40.0);
    let now = [0, 1].map(|k| slot(&rig).lane(k).params[0]);
    assert!(now[0] == level[0] && now[1] < level[1], "{level:?} {now:?}");
    picture(&mut rig, "app_comp_clip");
}

#[test]
fn a_third_sound_joins_and_a_lane_goes_again() {
    let mut rig = two("app_comp_three0");
    drop_in(&mut rig, "answer.wav");
    pick(&mut rig, "COMP");
    let plan = comp(&rig).plan;
    drop_in(&mut rig, "third.wav");
    picture(&mut rig, "app_comp_ask_third");
    pick(&mut rig, "COMP");
    assert_eq!((comp(&rig).count(), &comp(&rig).plan), (3, &plan));
    // Half as long: it comes twice.
    assert!((comp(&rig).lanes[1].file.stretch_ratio - 1.0).abs() < 1e-2);
    rig.click_id(page_id("TRADE"));
    settle(&mut rig);
    swipe(&mut rig, 2, 0.8, 0.95, true);
    assert_eq!(who(&comp(&rig).plan, 0.9), 2);
    picture(&mut rig, "app_comp_three");
    // No fourth: the other ways are still there.
    drop_in(&mut rig, "third.wav");
    rig.click_id(egui::Id::new("drop sheet").with("COMP"));
    frames(&mut rig, 3);
    assert!(rig.app.dropped.is_some());
    rig.click_id(egui::Id::new("drop sheet").with("close"));
    frames(&mut rig, 30);
    assert!(rig.app.dropped.is_none());
    // Its key has a list on this page; B goes, and what it played is A's.
    let steps = rig.app.history.steps();
    rig.click_id(editor_id(("lane", 1usize)));
    frames(&mut rig, 30);
    picture(&mut rig, "app_comp_lane_menu");
    rig.tap_named("Remove from the clip");
    settle(&mut rig);
    assert_eq!(
        (comp(&rig).count(), rig.app.history.steps()),
        (2, steps + 1)
    );
    assert_eq!(comp(&rig).lanes[0].name, "third");
}

#[test]
fn a_plan_is_pulled_out_as_a_sound() {
    let mut rig = two("app_comp_pull0");
    drop_in(&mut rig, "answer.wav");
    pick(&mut rig, "COMP");
    let ctx = rig.ctx.clone();
    let n = rig.app.song.channels.len();
    let (from, free) = (pos2(400.0, 1500.0), pos2(400.0, 760.0));
    rig.frame(vec![egui::Event::PointerMoved(from), press(from, true)]);
    file_drag::pull(&ctx, file_drag::Pull::Comp(0));
    frames(&mut rig, 3);
    assert!(file_drag::dragging(&ctx));
    for k in 0..8 {
        rig.frame(vec![egui::Event::PointerMoved(
            from + (free - from) * (k as f32 / 7.0),
        )]);
    }
    rig.frame(vec![press(free, false)]);
    settle(&mut rig);
    assert_eq!(rig.app.song.channels.len(), n + 1);
}

#[test]
fn mixed_added_or_replaced_it_is_one_sound_and_one_step() {
    let mut rig = two("app_comp_ways0");
    let steps = rig.app.history.steps();
    let before = rig.app.song.clone();
    let alone = heard(&rig);
    let back = |rig: &mut Rig| {
        undo(rig);
        settle(rig);
        let clip = |song: &Song| song.channels[1].lanes[0].clips[0].clone();
        assert_eq!(clip(&rig.app.song), clip(&before));
        let bytes = |song: &Song| crate::flm::write(song).expect("writes");
        assert!(
            bytes(&rig.app.song) == bytes(&before),
            "the whole song is as it was"
        );
    };
    drop_in(&mut rig, "answer.wav");
    pick(&mut rig, "MIX");
    assert_eq!(rig.app.history.steps(), steps + 1);
    let mixed = heard(&rig);
    assert!(slot(&rig).file.comp.is_none() && mixed.right.is_some());
    assert_eq!(mixed.frames(), alone.frames());
    let energy = |s: &[f32]| s.iter().map(|v| f64::from(v * v)).sum::<f64>();
    assert!(energy(&mixed.left) > 1.2 * energy(&alone.left));
    picture(&mut rig, "app_comp_mix");
    back(&mut rig);

    drop_in(&mut rig, "answer.wav");
    pick(&mut rig, "ADD TO END");
    let added = heard(&rig);
    let n = alone.frames();
    assert!((added.frames() as f64 - 1.95 * n as f64).abs() < 0.01 * n as f64);
    let same = |a: &[f32], b: &[f32]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 2e-3);
    assert!(same(&added.left[..n], &alone.left));
    let clip = &rig.app.song.channels[1].lanes[0].clips[0];
    assert!(
        (clip.visible_ticks() / 128.0 - 7.8).abs() < 0.05,
        "{}",
        clip.visible_ticks()
    );
    picture(&mut rig, "app_comp_add");
    back(&mut rig);

    drop_in(&mut rig, "answer.wav");
    pick(&mut rig, "REPLACE");
    frames(&mut rig, 30);
    rig.click(rig.text_rect("Replace").center());
    settle(&mut rig);
    assert_eq!(slot(&rig).name, "answer");
    assert!(slot(&rig).file.comp.is_none());

    // Of a clip with lanes it is the picked one.
    back(&mut rig);
    drop_in(&mut rig, "answer.wav");
    pick(&mut rig, "COMP");
    drop_in(&mut rig, "third.wav");
    pick(&mut rig, "REPLACE");
    assert_eq!(comp(&rig).lanes[0].name, "third");
    assert_eq!((slot(&rig).name.as_str(), comp(&rig).count()), ("loop", 2));
}

/// What goes through a song's sounds finds those of every lane: replacing one, and the new paths of an unpacked archive.
#[test]
fn a_lanes_sound_is_replaced_and_moved_like_any_other() {
    use crate::sample_cache::SampleKey;
    use crate::ui::views::sample_picker::{playing, replace_sample};
    let mut rig = two("app_comp_replace0");
    drop_in(&mut rig, "answer.wav");
    pick(&mut rig, "COMP");
    let b = SampleKey::of_slot(&comp(&rig).lanes[0]).expect("its file");
    assert_eq!(playing(&rig.app.song, &b).len(), 1);
    let file = rig
        .app
        .files
        .user_dir()
        .expect("a folder")
        .join("My Samples/third.wav");
    let app = &mut rig.app;
    let (song, samples) = (&mut app.song, &mut app.audio.samples);
    assert!(replace_sample(song, &b, &file, &app.files, None, samples));
    assert_eq!(
        (slot(&rig).name.as_str(), comp(&rig).lanes[0].name.as_str()),
        ("loop", "third")
    );
    assert!(playing(&rig.app.song, &b).is_empty());
    let path = comp(&rig).lanes[0].file.path.clone().expect("a path");
    let to = std::cell::RefCell::new(Vec::new());
    crate::project_files::relink(&mut rig.app.song, &|p| {
        to.borrow_mut().push(p.clone());
        None
    });
    assert!(to.borrow().contains(&path), "{to:?}");
}

/// A clip with one sound has the page too: it says how a second one comes in.
#[test]
fn the_page_says_how_a_second_sound_comes_in() {
    let mut rig = audio(6, "app_comp_empty");
    assert_eq!(rig.app.slots.audio_editor.editor.lane, COMP);
    assert!(slot(&rig).file.comp.is_none());
    frames(&mut rig, 3);
}
