//! The audio clip's tools in the app: the audio editor's `WARP` and `SLICE` pages, the panel under the transport bar and
//! what they make of a drum loop. The pictures go to `target/preview/` (`cargo test --lib audio_tools`).

use std::path::Path;

use honeydew_audio::wav_writer::float32_wav;

use super::*;
use crate::flm::chunk::{ContentPath, ContentRoot};
use crate::song::{SamplerSlot, SlotFileState};
use crate::ui::preview::ClipKey;
use crate::ui::sample_row::{Ctl, Page};
use crate::ui::snapshot::Canvas;
use honeydew_audio::clip_edit::{ClipEdit, WarpMode};

/// A tall phone in portrait, 20 U wide as the app caps its scale there, and lying on its side.
const PHONE: egui::Vec2 = egui::vec2(860.0, 1880.0);
const LYING: egui::Vec2 = egui::vec2(1880.0, 860.0);
const RATE: u32 = 22_050;
type Hits = [(f64, f32); 10];
/// The loop's hits in beats, each with its strength: a played, slightly loose groove.
const HITS: Hits = [
    (0.0, 1.0),
    (0.52, 0.45),
    (1.03, 0.85),
    (1.5, 0.4),
    (1.78, 0.5),
    (2.05, 0.95),
    (2.55, 0.45),
    (3.06, 0.9),
    (3.5, 0.5),
    (3.77, 0.6),
];

/// Four beats at 120 BPM of decaying noise at `hits`.
fn drum_loop(hits: &[(f64, f32)]) -> Vec<u8> {
    float32_wav(RATE, &[drum_data(hits)])
}

fn drum_data(hits: &[(f64, f32)]) -> Vec<f32> {
    let beat = f64::from(RATE) / 2.0;
    let mut seed = 1u32;
    (0..(4.0 * beat) as usize)
        .map(|i| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let noise = (seed >> 16) as f32 / 32_768.0 - 1.0;
            let at = i as f64 / beat;
            let (start, gain) = *hits.iter().rev().find(|h| h.0 <= at).unwrap_or(&hits[0]);
            let age = (at - start) as f32;
            let body = (age * 160.0).sin() * 0.6 + noise * 0.4;
            gain * body * (-age * 7.0).exp()
        })
        .collect()
}

/// The app on a tall phone (or `screen`) with the loop as the clip of an audio track, its editor open on entry `lane`
/// of the list and its hits found.
/// `rig`'s screen as the owner's phone held upright.
pub(super) fn upright(rig: &mut Rig) {
    rig.screen = PHONE;
    (rig.app.settings.ui_scale, rig.app.settings.theme) = (160, 9);
    rig.app.settings.deck_layout = true;
}

pub(super) fn rig_on(screen: egui::Vec2, lane: usize) -> Rig {
    let mut rig = Rig::new();
    crate::fonts::install(&rig.ctx);
    rig.screen = screen;
    (rig.app.settings.ui_scale, rig.app.settings.theme) = (160, 9);
    // The panel keeps the classic look's height.
    rig.app.settings.deck_layout = true;
    rig.app
        .files
        .keep_user_file(Path::new("My Samples/loop.wav"), drum_loop(&HITS));
    rig.app.add_channel(ChannelKind::AudioClip, 0);
    rig.app.song.tempo_bpm = 120.0;
    let track = &mut rig.app.song.channels[1].lanes[0];
    let clip = track.add_clip(0, 4.0);
    clip.file.sample = Some(Box::new(SamplerSlot {
        name: "loop".into(),
        folder: "My Samples".into(),
        file: SlotFileState {
            path: Some(ContentPath::Shorthand {
                root: ContentRoot::User,
                relative: "My Samples/loop.wav".into(),
            }),
            ..SlotFileState::default()
        },
        ..SamplerSlot::default()
    }));
    track.file.current_clip_id = 1;
    rig.app.song_edited(SongEdit::Final, 0);
    rig.edit(1);
    for _ in 0..12 {
        rig.frame(vec![]);
    }
    // The keys the app's look closed as the editor opened: the panel is in their place. Changed settings bring the theme
    // anew, so it takes a frame first.
    rig.app.settings.preferred_kbd_size = rig.app.settings.recent_kbd_size;
    rig.frame(vec![]);
    // The clip's panel under the transport bar; what the app's look has in its place is `tests/blocks.rs`'s.
    rig.app.theme.options.roomy_menus = false;
    for _ in 0..12 {
        rig.frame(vec![]);
    }
    rig.app.slots.audio_editor.editor.lane = lane;
    // The gestures below are measured at 4 U a beat.
    let view = crate::ui::automation::geom::View::initial(None, rig.u());
    rig.app.slots.audio_editor.editor.set_view((1, 0, 1), view);
    for _ in 0..200 {
        rig.frame(vec![]);
        if lane < 3 || rig.app.slots.audio_editor.editor.tools.ready() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    rig.frame(vec![]);
    rig.take();
    rig
}

/// Writes the app's frame as `target/preview/<name>.png`.
pub(super) fn picture(rig: &mut Rig, name: &str) {
    picture_of(rig, name, |_, _| Vec::new());
}

/// [`picture`] with a finger: `events` of its `n`th frame, after the context and before the frame.
pub(super) fn picture_of(
    rig: &mut Rig,
    name: &str,
    events: impl Fn(&egui::Context, usize) -> Vec<egui::Event>,
) {
    let path = canvas_of(rig, events).save(name);
    println!("wrote {}", path.display());
}

/// The rig's screen, drawn.
pub(super) fn canvas_of(
    rig: &mut Rig,
    events: impl Fn(&egui::Context, usize) -> Vec<egui::Event>,
) -> Canvas {
    let size = rig.screen;
    let culls = rig.culls;
    let mut canvas = Canvas::new(size.x as usize, size.y as usize);
    // A new context's font textures come whole with its first frames, so the picture keeps every frame's.
    rig.ctx = egui::Context::default();
    crate::fonts::install(&rig.ctx);
    crate::fonts::apply(&rig.ctx, rig.app.settings.font);
    for (n, last) in [false, false, false, true].into_iter().enumerate() {
        rig.time += 0.1;
        let input = egui::RawInput {
            events: events(&rig.ctx, n),
            screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, size)),
            time: Some(rig.time),
            ..Default::default()
        };
        let (app, rec) = (&mut rig.app, &rig.rec);
        let out = rig.ctx.run(input, |ctx| {
            app.frame(
                ctx,
                |_, _| Some(Box::new(rec.clone()) as Box<dyn AudioSink>),
            );
            crate::ui::contrast::pass(ctx, &app.theme);
            if culls {
                crate::ui::covered::cull(ctx);
            }
        });
        canvas.textures(&out);
        if last {
            canvas.paint(&rig.ctx, out);
        }
    }
    canvas
}

#[test]
fn pictures_of_the_pages() {
    for (lane, name) in [(0, "clip"), (3, "warp"), (4, "slice")] {
        picture(&mut rig_on(PHONE, lane), &format!("tools_{name}"));
        picture(&mut rig_on(LYING, lane), &format!("tools_{name}_lying"));
    }
}

/// [`picture`] with a finger still down at the place it last was: the same context, whose font textures are asked for
/// again by another size limit.
pub(super) fn picture_held(rig: &mut Rig, name: &str) {
    // A limit no picture before had: the second one of a test would be black.
    static TAKEN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let side = 4096 - TAKEN.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let size = rig.screen;
    let mut canvas = Canvas::new(size.x as usize, size.y as usize);
    for last in [false, true] {
        rig.time += 0.02;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, size)),
            time: Some(rig.time),
            max_texture_side: Some(side),
            ..Default::default()
        };
        let (app, rec) = (&mut rig.app, &rig.rec);
        let out = rig.ctx.run(input, |ctx| {
            app.frame(
                ctx,
                |_, _| Some(Box::new(rec.clone()) as Box<dyn AudioSink>),
            );
            crate::ui::contrast::pass(ctx, &app.theme);
        });
        canvas.textures(&out);
        if last {
            canvas.paint(&rig.ctx, out);
        }
    }
    println!("preview written: {}", canvas.save(name).display());
}

const KEY: ClipKey = ClipKey {
    channel: 1,
    lane: 0,
    id: 1,
};

impl Rig {
    fn edit_of(&self) -> Option<&ClipEdit> {
        let clip = KEY.clip(&self.app.song)?;
        clip.file.sample.as_deref()?.file.edit.as_deref()
    }

    fn grid(&self) -> egui::Rect {
        let id = egui::Id::new("audio_editor").with("grid");
        self.ctx.read_response(id).expect("the grid").rect
    }

    /// The place at beat `b` of the clip, `y` U under the waveform's top: a new view is 4 U a beat.
    fn at_beat(&self, b: f64, y: f32) -> Pos2 {
        let (g, u) = (self.grid(), self.u());
        pos2(g.left() + b as f32 * 4.0 * u, g.top() + y * u)
    }

    pub(super) fn u(&self) -> f32 {
        self.screen.x.min(self.screen.y) / 20.0
    }

    /// Taps the key of `ctl` on the page's foot, or its row in the list of MORE.
    pub(super) fn tap_ctl(&mut self, ctl: Ctl) {
        let (list, name) = match ctl {
            Ctl::ToClips => (true, "To clips"),
            Ctl::Reset => (true, "Reset"),
            Ctl::SliceRev => (false, "REV"),
            Ctl::CutGrid => (false, "CUT AT"),
            Ctl::ToPads => (false, "TO PADS"),
            Ctl::Unpin => (false, "UNPIN"),
            Ctl::ClearWarp => (false, "CLEAR"),
            Ctl::Mode => (false, "MODE"),
            Ctl::FitBars => (false, "FIT"),
            Ctl::Normalize => (false, "NORM"),
            Ctl::Pick => (false, "LOAD"),
            Ctl::Rev => (false, "REV"),
            Ctl::Sync => (false, "SYNC"),
            _ => panic!("{ctl:?} has no key"),
        };
        if list {
            self.tap_named("MORE");
        }
        self.tap_named(name);
        self.frame(vec![]);
        self.frame(vec![]);
    }

    fn undo_once(&mut self) {
        self.frame(key_tap(egui::Key::Z, egui::Modifiers::COMMAND));
        self.frame(vec![]);
        self.frame(vec![]);
    }

    /// Turns the knob of `ctl` by the share `d` of its range.
    pub(super) fn slide(&mut self, ctl: Ctl, d: f32) {
        let (lane, name) = match ctl {
            Ctl::SliceRepeat => (4_usize, "REPEAT"),
            Ctl::SlicePitch => (4, "PITCH"),
            Ctl::Tighten => (3, "TIGHTEN"),
            Ctl::Bpm => (3, "CLIP BPM"),
            Ctl::Level => (2, "LEVEL"),
            Ctl::Pan => (2, "PAN"),
            Ctl::Speed => (2, "SPEED"),
            Ctl::Pitch => (2, "PITCH"),
            _ => panic!("{ctl:?} has no knob here"),
        };
        let id = egui::Id::new("audio_editor")
            .with(("knobs", lane))
            .with(name);
        let Some(knob) = self.ctx.read_response(id) else {
            self.missing(&format!("the knob {name}"))
        };
        let from = knob.rect.center();
        // The whole range in 1 / 0.24 inches of 192 points.
        self.haul(from, from - vec2(0.0, d * 192.0 / 0.24));
    }

    fn haul(&mut self, from: Pos2, to: Pos2) {
        self.press(from);
        for k in 1..=4 {
            self.drag_to(from + (to - from) * (k as f32 / 4.0));
        }
        self.release(to);
        self.frame(vec![]);
        self.frame(vec![]);
    }
}

#[test]
fn slicing_shows_at_once_and_reaches_the_song_with_the_first_thing_done() {
    let mut rig = rig_on(PHONE, 4);
    let Page::Slice(row) = page(&rig) else {
        panic!("{:?}", page(&rig));
    };
    // Most of the loop's ten hits.
    assert!((8..=12).contains(&row.count), "{row:?}");
    assert_eq!(rig.edit_of(), None);
    // A tap picks and plays the slice, no more.
    let at = rig.at_beat(2.2, 8.0);
    let whole = rig.app.slots.audio_editor.editor.view_of();
    rig.click(at);
    rig.frame(vec![]);
    let played = rig.take();
    assert!(
        played.iter().any(|c| c.starts_with("Preview")),
        "{played:?}"
    );
    assert_eq!(rig.edit_of(), None);
    let picked = rig
        .app
        .slots
        .audio_editor
        .editor
        .tools
        .picked
        .expect("a slice");
    rig.frame(vec![]);
    // Its fields and buttons: each one undo step.
    rig.tap_ctl(Ctl::SliceRev);
    let s = rig.edit_of().expect("sliced").slices[picked];
    assert!(s.reverse);
    rig.slide(Ctl::SliceRepeat, 0.6);
    let s = rig.edit_of().unwrap().slices[picked];
    assert!(s.repeat > 1 && s.reverse, "{s:?}");
    rig.slide(Ctl::SlicePitch, 0.13);
    picture(&mut rig, "tools_slice_picked");
    let s = rig.edit_of().unwrap().slices[picked];
    assert!(s.pitch > 0.0);
    rig.undo_once();
    assert_eq!(rig.edit_of().unwrap().slices[picked].pitch, 0.0);
    rig.undo_once();
    assert_eq!(rig.edit_of().unwrap().slices[picked].repeat, 1);
    rig.undo_once();
    assert_eq!(rig.edit_of(), None);
    // Back leaves the slice, which the tap brought close, and all is seen as before.
    let view = |rig: &Rig| rig.app.slots.audio_editor.editor.view_of();
    assert!(view(&rig).beat_w > 2.0 * whole.beat_w);
    assert!(rig.app.slots.audio_editor.editor.leave_focus());
    for _ in 0..40 {
        rig.frame(vec![]);
    }
    assert_eq!(view(&rig), whole);
    assert_eq!(rig.app.slots.audio_editor.editor.tools.picked, None);
    // At the grid: eighths.
    rig.tap_ctl(Ctl::CutGrid);
    let Page::Slice(row) = page(&rig) else {
        panic!();
    };
    assert_eq!((row.grid, row.count), (true, 8));
    picture(&mut rig, "tools_slice_grid");
}

/// The render of an edit lands on a worker's time, here in the middle of the next field's drag: that stays one undo step.
#[test]
fn a_render_that_lands_during_a_drag_does_not_split_its_undo_step() {
    let mut rig = rig_on(PHONE, 4);
    let at = rig.at_beat(2.2, 8.0);
    rig.click(at);
    rig.frame(vec![]);
    rig.frame(vec![]);
    let picked = (rig.app.slots.audio_editor.editor.tools.picked).expect("a slice");
    rig.tap_ctl(Ctl::SliceRev);
    let knob = egui::Id::new("audio_editor")
        .with(("knobs", 4_usize))
        .with("PITCH");
    let from = rig.settled(knob).expect("the knob").center();
    let way = vec2(0.0, -2.0 * rig.u());
    rig.press(from);
    rig.drag_to(from + way / 2.0);
    rig.app.slots.drum_editor.stretch_landed = true;
    rig.frame(vec![]);
    assert!(rig.app.slots.drum_editor.stretch_landed, "it waits");
    rig.drag_to(from + way);
    rig.release(from + way);
    rig.frame(vec![]);
    assert!(!rig.app.slots.drum_editor.stretch_landed);
    assert!(rig.edit_of().unwrap().slices[picked].pitch > 0.0);
    rig.undo_once();
    let s = rig.edit_of().unwrap().slices[picked];
    assert!(s.pitch == 0.0 && s.reverse, "{s:?}");
}

#[test]
fn a_held_slice_moves_and_a_flag_moves_the_cut() {
    let mut rig = rig_on(PHONE, 4);
    rig.tap_ctl(Ctl::CutGrid);
    // Slice 2 (beats 0.5 … 1) held, then dropped before slice 5 (beat 2).
    let from = rig.at_beat(0.75, 8.0);
    rig.press(from);
    rig.time += 0.4;
    rig.frame(vec![]);
    let to = rig.at_beat(1.9, 8.0);
    rig.drag_to(from + vec2(20.0, 0.0));
    rig.drag_to(to);
    picture_held(&mut rig, "tools_slice_lifted");
    rig.release(to);
    rig.frame(vec![]);
    let starts = |rig: &Rig| -> Vec<f64> {
        let slices = &rig.edit_of().expect("sliced").slices;
        slices.iter().map(|s| s.start * 8.0).collect()
    };
    assert_eq!(starts(&rig), [0.0, 2.0, 3.0, 1.0, 4.0, 5.0, 6.0, 7.0]);
    rig.frame(vec![]);
    // The flag of slice 6 (beat 2.5) half a beat's half to the left: the magnet takes it to the hit or line there.
    let flag = rig.at_beat(2.5, 0.7) + vec2(10.0, 0.0);
    rig.haul(flag, flag - vec2(rig.u(), 0.0));
    let moved = starts(&rig)[5];
    assert!(moved > 4.0 && moved < 4.9, "{moved}");
    // A quick drag scrolls: nothing changes.
    let before = rig.edit_of().cloned();
    let from = rig.at_beat(3.0, 9.0);
    rig.haul(from, from - vec2(3.0 * rig.u(), 0.0));
    assert_eq!(rig.edit_of().cloned(), before);
    // `Reset` puts everything back.
    rig.tap_ctl(Ctl::Reset);
    assert_eq!(rig.edit_of(), None);
}

#[test]
fn warp_markers_are_set_moved_and_tightened() {
    let mut rig = rig_on(PHONE, 3);
    let hits = rig.app.slots.audio_editor.editor.tools.hits().to_vec();
    let near = |b: f64| {
        let far = |h: &f64| (h * 4.0 - b).abs();
        *hits
            .iter()
            .min_by(|a, c| far(a).total_cmp(&far(c)))
            .unwrap()
    };
    // A tap on the late hit's dot pins it where it is.
    let hit = near(3.06);
    let at = rig.at_beat(hit * 4.0, 1.0);
    rig.click(at);
    rig.frame(vec![]);
    let pin = rig.edit_of().expect("a marker").pins[0];
    assert!((pin.src - hit).abs() < 1e-9 && (pin.dst - hit).abs() < 1e-9 && pin.hand);
    let slot = KEY
        .clip(&rig.app.song)
        .unwrap()
        .file
        .sample
        .clone()
        .unwrap();
    assert_eq!((slot.file.stretch_mode, slot.file.stretch_ratio), (1, 1.0));
    rig.frame(vec![]);
    // Dragged near the beat, it lands on it; the loupe shows on the way.
    let to = rig.at_beat(3.02, 1.0);
    rig.press(at);
    rig.drag_to(at - vec2(0.7 * rig.u(), 0.0));
    rig.drag_to(at + vec2(0.3 * rig.u(), 0.0));
    picture_held(&mut rig, "tools_warp_loupe");
    rig.drag_to(to);
    rig.release(to);
    rig.frame(vec![]);
    assert!((rig.edit_of().unwrap().pins[0].dst - 0.75).abs() < 1e-9);
    rig.frame(vec![]);
    rig.tap_ctl(Ctl::Unpin);
    assert!(rig.edit_of().is_none_or(|e| e.pins.is_empty()));
    // `TIGHTEN` all the way: every hit on a sixteenth.
    rig.slide(Ctl::Tighten, 1.0);
    let edit = rig.edit_of().expect("tightened").clone();
    assert!(edit.pins.len() >= 6, "{edit:?}");
    for p in &edit.pins {
        assert!(
            (p.dst * 16.0 - (p.dst * 16.0).round()).abs() < 1e-6,
            "{p:?}"
        );
    }
    picture(&mut rig, "tools_warp_tight");
    // A drum loop is warped as a beat, until another mode is picked.
    assert_eq!(edit.mode, WarpMode::Beats);
    rig.tap_ctl(Ctl::Mode);
    assert_eq!(rig.edit_of().unwrap().mode, WarpMode::Tones);
    rig.tap_ctl(Ctl::ClearWarp);
    assert_eq!(rig.edit_of(), None);
    // Tones for a clip without markers is kept, not taken for "nothing done".
    rig.tap_ctl(Ctl::Mode);
    assert_eq!(rig.edit_of().unwrap().mode, WarpMode::Tones);
}

#[test]
fn the_clip_s_tempo_stretches_it_and_fits_whole_bars() {
    let mut rig = rig_on(PHONE, 3);
    let ratio = |rig: &Rig| {
        let slot = KEY
            .clip(&rig.app.song)
            .unwrap()
            .file
            .sample
            .clone()
            .unwrap();
        slot.file.stretch_ratio
    };
    rig.slide(Ctl::Bpm, 0.1);
    assert!(
        (ratio(&rig) - 140.0 / 120.0).abs() < 0.01,
        "{}",
        ratio(&rig)
    );
    rig.tap_ctl(Ctl::FitBars);
    assert!((ratio(&rig) - 1.0).abs() < 1e-3, "{}", ratio(&rig));
}

#[test]
fn a_fade_is_pulled_at_the_clip_s_corner() {
    let mut rig = rig_on(PHONE, 0);
    let corner = rig.at_beat(0.0, 0.85) + vec2(0.6 * rig.u(), 0.0);
    rig.haul(corner, corner + vec2(4.0 * rig.u(), 0.0));
    let fades = |rig: &Rig| KEY.clip(&rig.app.song).unwrap().fades();
    assert_eq!(fades(&rig), (128, 0));
    let end = rig.at_beat(4.0, 0.85) - vec2(0.6 * rig.u(), 0.0);
    rig.haul(end, end - vec2(2.0 * rig.u(), 0.0));
    assert_eq!(fades(&rig), (128, 64));
    picture(&mut rig, "tools_fades");
    rig.undo_once();
    assert_eq!(fades(&rig), (128, 0));
}

#[test]
fn to_clips_cuts_the_clip_and_keeps_the_edit() {
    let mut rig = rig_on(PHONE, 4);
    rig.tap_ctl(Ctl::CutGrid);
    let at = rig.at_beat(1.2, 8.0);
    rig.click(at);
    rig.frame(vec![]);
    rig.frame(vec![]);
    rig.tap_ctl(Ctl::SliceRev);
    rig.tap_ctl(Ctl::ToClips);
    let clips = &rig.app.song.channels[1].lanes[0].clips;
    let mut starts: Vec<u32> = clips.iter().map(|c| c.start_tick).collect();
    starts.sort_unstable();
    assert_eq!(starts, (0..8).map(|k| k * 64).collect::<Vec<_>>());
    let edited = |c: &crate::song::Clip| c.file.sample.as_ref().unwrap().file.edit.is_some();
    assert!(clips.iter().all(edited));
    assert_eq!(rig.app.nav.view, View::Playlist);
    picture(&mut rig, "tools_to_clips");
}

#[test]
fn to_pads_makes_a_drum_track_that_plays_the_loop() {
    to_pads(false);
}

#[test]
fn to_pads_of_a_reversed_clip_plays_it_backwards_too() {
    to_pads(true);
}

fn to_pads(reverse: bool) {
    let mut rig = rig_on(PHONE, 4);
    let clip = &mut rig.app.song.channels[1].lanes[0].clips[0];
    clip.file.sample.as_mut().unwrap().file.reverse = reverse;
    rig.frame(vec![]);
    rig.frame(vec![]);
    rig.tap_ctl(Ctl::ToPads);
    let song = &rig.app.song;
    assert_eq!(song.channels.len(), 3);
    assert!(song.channels[1].lanes[0].clips[0].muted);
    let drums = &song.channels[2];
    let kit = drums.drum_kit.as_ref().expect("a kit");
    let events = &drums.lanes[0].clips[0].events;
    assert_eq!(kit.slots.len(), events.len());
    assert!(events.len() >= 8, "{events:?}");
    // It sounds as the loop did: the same loudness beat by beat.
    let render = |song: &crate::song::Song, rig: &Rig| {
        use honeydew_audio::device::AudioRenderer;
        let samples = &rig.app.audio.samples;
        let mut engine =
            crate::audio_engine::SongAudioEngine::with_samples(song, 48_000.0, samples).unwrap();
        engine.play();
        let mut out = vec![0.0f32; 48_000 * 2 * 2];
        engine.render(&mut out, 2);
        (out.chunks(24_000)
            .map(|c| c.iter().map(|v| v * v).sum::<f32>().sqrt()))
        .collect::<Vec<_>>()
    };
    let pads = render(song, &rig);
    let mut alone = song.clone();
    alone.channels[2].lanes[0].clips.clear();
    alone.channels[1].lanes[0].clips[0].muted = false;
    let clip = render(&alone, &rig);
    for (a, b) in pads.iter().zip(&clip) {
        assert!((a - b).abs() < 0.15 * b.max(1.0), "{pads:?}\n{clip:?}");
    }
    if !reverse {
        picture(&mut rig, "tools_to_pads");
    }
    rig.undo_once();
    assert_eq!(rig.app.song.channels.len(), 2);
    assert!(!rig.app.song.channels[1].lanes[0].clips[0].muted);
}

#[test]
fn normalize_sets_the_level_that_the_peak_needs() {
    let mut rig = rig_on(PHONE, 0);
    let level = |rig: &Rig| {
        KEY.clip(&rig.app.song)
            .unwrap()
            .file
            .sample
            .clone()
            .unwrap()
            .params[0]
    };
    let before = level(&rig);
    rig.tap_ctl(Ctl::Normalize);
    let after = level(&rig);
    assert!(after > before, "{before} {after}");
    rig.tap_ctl(Ctl::Normalize);
    assert_eq!(level(&rig), after);
}

/// What the panel shows of the clip.
fn page(rig: &Rig) -> Page {
    let app = &rig.app;
    let editor = &app.slots.audio_editor.editor;
    crate::app::slicing::page(&app.song, &app.audio.samples, app.nav.view, editor, KEY)
}
