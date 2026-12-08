//! The step pads in the keyboard's place (`stepPadsBelow`): the transport's switch, a tap that sets a step, a long press
//! that holds it so that a rack parameter moved meanwhile is locked to that step alone, a reset that removes the lock,
//! and CLEAR.

use super::*;

/// A drums channel (1) with a one-bar clip and an effect in its rack, selected, the pads on.
fn pads_rig() -> Rig {
    let mut rig = Rig::with_drums_and_synth();
    rig.frame(vec![]);
    let channel = &mut rig.app.song.channels[1];
    channel.lanes[0].add_clip(0, 4.0);
    channel.rack.add(6);
    rig.app.song_edited(SongEdit::Final, 0);
    rig.app.selected_channel = 1;
    rig.app.settings.step_pads_below = true;
    for _ in 0..4 {
        rig.frame(vec![]);
    }
    rig
}

/// The centre of pad `index` on the current page.
fn pad(rig: &Rig, index: usize) -> Pos2 {
    (rig.ctx)
        .read_response(egui::Id::new(("step pad", index)))
        .expect("the pads show")
        .rect
        .center()
}

/// A long press: held 0.4 s, released in place (the rig's frames are 0.1 s apart).
fn long_press(rig: &mut Rig, at: Pos2) {
    rig.press(at);
    for _ in 0..4 {
        rig.frame(vec![]);
    }
    rig.release(at);
    rig.frame(vec![]);
}

fn hits(rig: &Rig) -> usize {
    rig.app.song.channels[1].lanes[0].clips[0].events.len()
}

fn locks(rig: &Rig) -> Vec<crate::song::Lock> {
    rig.app.song.channels[1].lanes[0].clips[0]
        .file
        .locks
        .clone()
}

#[test]
fn the_pads_switch_flips_the_setting_and_turns_the_clip_editor_below_off() {
    let mut rig = Rig::with_drums_and_synth();
    rig.frame(vec![]);
    rig.app.settings.clip_editor_below = true;
    let at = (rig.ctx)
        .read_response(egui::Id::new(("transport", "step_pads")))
        .expect("the button shows")
        .rect
        .center();
    rig.click(at);
    assert!(rig.app.settings.step_pads_below);
    assert!(!rig.app.settings.clip_editor_below, "never both");
}

#[test]
fn a_tap_on_a_pad_sets_its_step_and_another_clears_it() {
    let mut rig = pads_rig();
    assert!(
        rig.app.main_screen.editor_below,
        "the pads take the keys' area"
    );
    assert_eq!(hits(&rig), 0);
    let at = pad(&rig, 2);
    rig.click(at);
    assert_eq!(hits(&rig), 1);
    rig.frame(vec![]);
    let at = pad(&rig, 2);
    rig.click(at);
    assert_eq!(hits(&rig), 0);
}

#[test]
fn a_held_step_locks_the_parameter_moved_and_letting_go_puts_the_saved_value_back() {
    let mut rig = pads_rig();
    let target = {
        let m = &rig.app.song.channels[1].rack.modules[0];
        (m.instance_id, m.params[1])
    };
    let saved = target.1;
    let at = pad(&rig, 4);
    long_press(&mut rig, at);
    assert_eq!(hits(&rig), 1, "a long press on an empty step sets it");
    assert!(rig.app.slots.drum_editor.step_pads.held.is_some());
    // The finger moves a knob of the rack: the song's parameter changes.
    rig.app.song.channels[1].rack.modules[0].params[1] = 0.9;
    rig.frame(vec![]);
    let l = locks(&rig);
    assert_eq!(l.len(), 1);
    assert_eq!((l[0].target.instance_id, l[0].target.param), (target.0, 1));
    assert!((l[0].value - 0.9).abs() < 1e-6);
    // Let go: a tap on the held pad. The knob is back at its saved value, the lock stays.
    let at = pad(&rig, 4);
    rig.click(at);
    assert!(rig.app.slots.drum_editor.step_pads.held.is_none());
    assert!((rig.app.song.channels[1].rack.modules[0].params[1] - saved).abs() < 1e-6);
    assert_eq!(locks(&rig).len(), 1);
    // Held again, the rack shows the locked value.
    let at = pad(&rig, 4);
    long_press(&mut rig, at);
    assert!((rig.app.song.channels[1].rack.modules[0].params[1] - 0.9).abs() < 1e-6);
}

#[test]
fn clear_removes_every_lock_of_the_held_step() {
    let mut rig = pads_rig();
    let at = pad(&rig, 4);
    long_press(&mut rig, at);
    rig.app.song.channels[1].rack.modules[0].params[1] = 0.9;
    rig.frame(vec![]);
    rig.app.song.channels[1].rack.modules[0].params[2] = 0.1;
    rig.frame(vec![]);
    assert_eq!(locks(&rig).len(), 2);
    let clear = (rig.ctx)
        .read_response(egui::Id::new(("transport", "clear")))
        .expect("CLEAR shows")
        .rect
        .center();
    rig.click(clear);
    rig.frame(vec![]);
    assert!(locks(&rig).is_empty());
    assert!(
        rig.app.slots.drum_editor.step_pads.held.is_some(),
        "the step stays held"
    );
}

#[test]
fn a_locked_parameter_reset_to_its_default_loses_its_lock() {
    let mut rig = pads_rig();
    let spec = crate::params::module_spec(rig.app.song.channels[1].rack.modules[0].type_id)
        .expect("a known module");
    let default = spec.params[1].default;
    let at = pad(&rig, 4);
    long_press(&mut rig, at);
    let moved = if default > 0.5 { 0.1 } else { 0.9 };
    rig.app.song.channels[1].rack.modules[0].params[1] = moved;
    rig.frame(vec![]);
    assert_eq!(locks(&rig).len(), 1);
    // A double tap on the knob resets it to its default: the lock goes, the knob shows the saved value again.
    rig.app.song.channels[1].rack.modules[0].params[1] = default;
    rig.frame(vec![]);
    assert!(locks(&rig).is_empty());
}
