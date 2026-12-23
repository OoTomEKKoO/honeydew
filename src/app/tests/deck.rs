//! The DECK in the app: its pads, steps, knobs and keys on a portrait phone. The pictures go to `target/preview/`
//! (`cargo test --lib tests::deck`).

use super::audio_tools::{picture, picture_held, rig_on};
use super::*;
use crate::song::Event;
use crate::ui::deck::{Layout, State, pad_rect};
use egui::TouchPhase::{End, Move, Start};

const PHONE: egui::Vec2 = egui::vec2(860.0, 1880.0);

/// Drums (1) and a synth of `kind` (2, selected) on a phone with the DECK.
fn rig(kind: SynthKind) -> Rig {
    let mut rig = Rig::new();
    crate::fonts::install(&rig.ctx);
    rig.screen = PHONE;
    (rig.app.settings.ui_scale, rig.app.settings.theme) = (160, 9);
    rig.app.settings.deck = true;
    rig.app.add_default_drums(0);
    rig.app.add_bare_channel(ChannelKind::Synth(kind), 0);
    for _ in 0..3 {
        rig.frame(vec![]);
    }
    rig.take();
    rig
}

fn layout(rig: &Rig) -> Layout {
    let screen = egui::Rect::from_min_size(Pos2::ZERO, rig.screen);
    let nav = &rig.app.nav;
    let tracks = State::lists_tracks(nav.view, &nav.overlays);
    Layout::new(screen, tracks, rig.app.deck.folded())
}

/// Pad `i`'s middle, left to right and top to bottom.
fn pad(rig: &Rig, i: usize) -> Pos2 {
    let l = layout(rig);
    pad_rect(l.pads.expect("the pads show"), i, l.k).center()
}

/// Finger `id`'s step at `pos`; the first finger is egui's pointer too.
fn finger(id: u64, phase: egui::TouchPhase, pos: Pos2) -> Vec<egui::Event> {
    let mut events = vec![egui::Event::Touch {
        device_id: egui::TouchDeviceId(1),
        id: egui::TouchId(id),
        phase,
        pos,
        force: None,
    }];
    if id == 1 {
        let button = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        events.push(egui::Event::PointerMoved(pos));
        match phase {
            Start => events.push(button(true)),
            End => events.extend([button(false), egui::Event::PointerGone]),
            _ => {}
        }
    }
    events
}

fn tap(rig: &mut Rig, at: Pos2) {
    rig.frame(finger(1, Start, at));
    rig.frame(finger(1, End, at));
    rig.frame(vec![]);
}

fn view(rig: &mut Rig, i: usize) {
    let at = layout(rig).views[i].center();
    tap(rig, at);
    for _ in 0..12 {
        rig.frame(vec![]);
    }
}

fn key(rig: &mut Rig, i: usize) {
    let at = layout(rig).keys[i].center();
    tap(rig, at);
}

const STEPS: usize = 5;
const EDIT: usize = 6;

fn events(rig: &Rig, channel: usize) -> Vec<Event> {
    let lane = &rig.app.song.channels[channel].lanes[0];
    (lane.clips.iter())
        .flat_map(|c| c.events.iter().copied())
        .collect()
}

/// The note-ons logged since the last call, by key.
fn struck(rig: &mut Rig) -> Vec<u8> {
    (rig.take().iter())
        .filter_map(|c| c.strip_prefix("NoteOn ")?.split(' ').nth(1)?.parse().ok())
        .collect()
}

#[test]
fn pads_play_the_scale_and_several_at_once() {
    let mut rig = rig(SynthKind::MiniSynth);
    let (low, next) = (pad(&rig, 12), pad(&rig, 13));
    rig.frame(finger(1, Start, low));
    rig.frame(finger(2, Start, next));
    rig.frame(vec![]);
    let keys = struck(&mut rig);
    assert_eq!(keys.len(), 2, "{keys:?}");
    assert!(keys[1] > keys[0]);
    assert_eq!(rig.app.notes.len(), 2);
    rig.frame(finger(1, End, low));
    rig.frame(finger(2, End, next));
    rig.frame(vec![]);
    assert!(rig.app.notes.is_empty(), "{:?}", rig.app.notes);
}

#[test]
fn a_step_is_set_by_a_tap_and_taken_away_by_the_next() {
    let mut rig = rig(SynthKind::MiniSynth);
    key(&mut rig, STEPS);
    let at = pad(&rig, 4);
    // The track had no clip: the first step makes a bar.
    tap(&mut rig, at);
    let notes = events(&rig, 2);
    assert_eq!(notes.len(), 1);
    assert_eq!(notes[0].pos(), crate::song::PPQ);
    tap(&mut rig, at);
    assert!(events(&rig, 2).is_empty());
}

#[test]
fn a_held_step_turns_with_the_knob_and_stays() {
    let mut rig = rig(SynthKind::MiniSynth);
    key(&mut rig, STEPS);
    let at = pad(&rig, 0);
    tap(&mut rig, at);
    let velocity = |rig: &Rig| match events(rig, 2)[0] {
        Event::Note { velocity, .. } => velocity,
        _ => 0,
    };
    let before = velocity(&rig);
    // The VELOCITY knob is the fourth of the STEP page.
    let knob = layout(&rig).knobs[3].center();
    let undo = rig.app.history.can_undo();
    assert!(undo);
    rig.frame(finger(1, Start, at));
    rig.frame(finger(2, Start, knob));
    for i in 1..6 {
        rig.frame(finger(2, Move, knob + vec2(0.0, 25.0 * i as f32)));
    }
    let end = knob + vec2(0.0, 125.0);
    rig.frame(finger(2, End, end));
    rig.frame(finger(1, End, at));
    rig.frame(vec![]);
    assert_eq!(events(&rig, 2).len(), 1, "the lift took the step away");
    assert!(velocity(&rig) < before, "{} {before}", velocity(&rig));
}

#[test]
fn a_knob_turns_the_chosen_module_and_the_audio_hears_it() {
    let mut rig = rig(SynthKind::WavetableOsc);
    let sheets = layout(&rig).sheets;
    // The pages: PADS, TRACK, then the module's: go there by its field.
    let modules = layout(&rig).modules;
    tap(&mut rig, modules.left_center() + vec2(40.0, 0.0));
    assert!(sheets.is_positive());
    let before = rig.app.song.channels[2].rack.modules[0].params.clone();
    rig.take();
    let knob = layout(&rig).knobs[0].center();
    rig.frame(finger(1, Start, knob));
    for i in 1..5 {
        rig.frame(finger(1, Move, knob - vec2(0.0, 30.0 * i as f32)));
    }
    rig.frame(finger(1, End, knob - vec2(0.0, 120.0)));
    rig.frame(vec![]);
    let after = &rig.app.song.channels[2].rack.modules[0].params;
    let moved: Vec<usize> = (0..after.len())
        .filter(|&i| after[i] != before[i])
        .collect();
    assert_eq!(moved, [4], "the first knob is the wavetable's position");
    let sent = (rig.take().iter())
        .any(|c| c.starts_with("SetParam 2 ") && c.split(' ').nth(3) == Some("4"));
    assert!(sent);
}

#[test]
fn the_view_keys_go_there_back_and_only_look_while_held() {
    let mut rig = rig(SynthKind::MiniSynth);
    // NOTES makes the first clip.
    view(&mut rig, 1);
    assert_eq!(rig.app.nav.view, View::PianoRoll(2));
    assert_eq!(rig.app.song.channels[2].lanes[0].clips.len(), 1);
    view(&mut rig, 2);
    assert!(matches!(rig.app.nav.overlays[..], [Overlay::Rack(2)]));
    view(&mut rig, 3);
    assert_eq!(
        (rig.app.nav.view, rig.app.nav.overlays.len()),
        (View::Mixer, 0)
    );
    // The lit one goes back to where it came from.
    view(&mut rig, 3);
    assert!(matches!(rig.app.nav.overlays[..], [Overlay::Rack(2)]));
    view(&mut rig, 0);
    assert_eq!(
        (rig.app.nav.view, rig.app.nav.overlays.len()),
        (View::Playlist, 0)
    );
    // Held: the mixer for as long as the finger rests.
    let at = layout(&rig).views[3].center();
    rig.frame(finger(1, Start, at));
    for _ in 0..5 {
        rig.frame(vec![]);
    }
    assert_eq!(rig.app.nav.view, View::Mixer);
    rig.frame(finger(1, End, at));
    rig.frame(vec![]);
    assert_eq!(rig.app.nav.view, View::Playlist);
}

#[test]
fn a_track_is_chosen_without_leaving_the_notes() {
    let mut rig = rig(SynthKind::MiniSynth);
    view(&mut rig, 1);
    let row = layout(&rig).tracks.expect("the tracks have a row");
    // The master, Drums, the synth.
    tap(&mut rig, row.center());
    for _ in 0..4 {
        rig.frame(vec![]);
    }
    assert_eq!(rig.app.selected_channel, 1);
    assert_eq!(rig.app.nav.view, View::DrumEditor(1));
}

#[test]
fn edit_moves_the_chosen_note() {
    let mut rig = rig(SynthKind::MiniSynth);
    key(&mut rig, STEPS);
    for i in [0, 4] {
        let at = pad(&rig, i);
        tap(&mut rig, at);
    }
    key(&mut rig, EDIT);
    let (select, later) = (pad(&rig, 15), pad(&rig, 6));
    tap(&mut rig, select);
    tap(&mut rig, later);
    let at: Vec<u32> = events(&rig, 2).iter().map(Event::pos).collect();
    assert_eq!(at, [32, 128]);
    // DELETE takes the chosen one only.
    let delete = pad(&rig, 3);
    tap(&mut rig, delete);
    assert_eq!(events(&rig, 2).len(), 1);
}

#[test]
fn landscape_and_the_setting_keep_the_keyboard() {
    let mut rig = rig(SynthKind::MiniSynth);
    let drawn = |rig: &Rig| rig.ctx.read_response(egui::Id::new("deck pads")).is_some();
    assert!(drawn(&rig));
    rig.app.settings.deck = false;
    rig.frame(vec![]);
    rig.frame(vec![]);
    assert!(!drawn(&rig));
    rig.app.settings.deck = true;
    rig.screen = egui::vec2(1880.0, 860.0);
    rig.frame(vec![]);
    rig.frame(vec![]);
    assert!(!drawn(&rig));
}

#[test]
fn the_lit_mode_folds_the_pads_and_the_bar_comes_back() {
    let mut rig = rig(SynthKind::MiniSynth);
    let tall = layout(&rig).all.height();
    key(&mut rig, 4);
    assert!(rig.app.deck.folded() && layout(&rig).all.height() < tall);
    key(&mut rig, 4);
    assert!(!rig.app.deck.folded());
    view(&mut rig, 5);
    assert!(rig.app.deck.bar);
}

#[test]
fn pictures_of_the_deck() {
    let mut rig = rig(SynthKind::WavetableOsc);
    let modules = layout(&rig).modules;
    tap(&mut rig, modules.left_center() + vec2(40.0, 0.0));
    view(&mut rig, 2);
    let at = pad(&rig, 9);
    rig.frame(finger(1, Start, at));
    rig.frame(finger(1, End, at));
    picture(&mut rig, "deck_sound");
    key(&mut rig, STEPS);
    for i in [0, 3, 6, 8, 11, 14] {
        let at = pad(&rig, i);
        tap(&mut rig, at);
    }
    view(&mut rig, 1);
    let at = pad(&rig, 3);
    rig.frame(finger(1, Start, at));
    picture_held(&mut rig, "deck_steps_held");
    rig.frame(finger(1, End, at));
    picture(&mut rig, "deck_steps");
    key(&mut rig, EDIT);
    picture(&mut rig, "deck_edit");
    view(&mut rig, 0);
    picture(&mut rig, "deck_song");
    rig.app.selected_channel = 1;
    key(&mut rig, 4);
    picture(&mut rig, "deck_drums");
    view(&mut rig, 5);
    picture(&mut rig, "deck_bar");
    view(&mut rig, 5);
    rig.app.add_channel(ChannelKind::AudioClip, 0);
    picture(&mut rig, "deck_audio");
    view(&mut rig, 4);
    picture(&mut rig, "deck_browse");
}

/// An audio track has its clip's tools where the pads are, whole.
#[test]
fn an_audio_clips_tools_stand_in_the_pads_place() {
    let mut rig = rig_on(PHONE, 3);
    rig.app.settings.deck = true;
    for _ in 0..12 {
        rig.frame(vec![]);
    }
    picture(&mut rig, "deck_warp");
    let area = layout(&rig).pads.expect("the pads' place");
    let tools = crate::ui::sample_row::id(crate::ui::sample_row::Ctl::Speed);
    if let Some(tool) = rig.ctx.read_response(tools) {
        assert!(area.expand(1.0).contains_rect(tool.rect), "{:?}", tool.rect);
    }
}
