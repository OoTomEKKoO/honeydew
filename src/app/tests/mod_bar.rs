//! The MOD bar under the rack ([`crate::ui::mod_bar`]): sources, what they are given to, motions and `INTO SONG`.

use eframe::egui::Id;

use super::audio_tools::picture;
use super::pictures::rig;
use super::*;
use crate::song::mods::{ModKind, ModSource, ModTarget};

fn frames(rig: &mut Rig, n: usize) {
    (0..n).for_each(|_| rig.frame(vec![]));
}

fn press(pos: Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

fn tap(rig: &mut Rig, at: Pos2) {
    rig.frame(vec![egui::Event::PointerMoved(at), press(at, true)]);
    rig.frame(vec![press(at, false)]);
    frames(rig, 3);
}

fn tap_id(rig: &mut Rig, id: Id) {
    let at = rig
        .ctx
        .read_response(id)
        .expect("it is there")
        .rect
        .center();
    tap(rig, at);
}

/// Pulls up from `at` by `by` points in `n` frames.
fn pull(rig: &mut Rig, at: Pos2, by: f32, n: usize) {
    rig.frame(vec![egui::Event::PointerMoved(at), press(at, true)]);
    for k in 1..=n {
        let to = at - vec2(0.0, by * k as f32 / n as f32);
        rig.frame(vec![egui::Event::PointerMoved(to)]);
    }
    rig.frame(vec![press(at - vec2(0.0, by), false)]);
    frames(rig, 3);
}

/// A phone with a synth's rack open and the bar under it, and the middle of a knob of the synth.
fn open() -> (Rig, Pos2) {
    let mut r = rig();
    r.screen = vec2(860.0, 1880.0);
    r.app
        .song
        .add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
    r.app.settings.theme = 9;
    r.app.theme = r.app.settings.theme();
    r.app.settings.preferred_kbd_size = 0.0;
    r.app.selected_channel = 1;
    r.app.settings.mod_bar = true;
    r.app.navigate(Nav::Open(Overlay::Rack(1)));
    frames(&mut r, 40);
    assert!(bar(&r).height() > 0.0);
    // The first knob of the synth's page that a finger can reach.
    let module = &r.app.song.channels[1].rack.modules[0];
    let (id, before) = (module.instance_id, r.app.song.clone());
    let panel = crate::panels::panel_for(module.type_id).unwrap();
    let places: Vec<Pos2> = (panel.root.leaves().iter())
        .filter(|l| l.param.is_some_and(|p| p > 0))
        .map(|l| {
            super::rack_wiring::rack_id(1)
                .with(("module panel", id))
                .with(l.id)
        })
        .filter_map(|id| r.ctx.read_response(id))
        .filter(|r| r.rect.is_positive() && r.rect.width() > 60.0)
        .map(|r| r.rect.center())
        .collect();
    for at in places {
        pull(&mut r, at, 40.0, 4);
        let turned = (r.app.song.channels[1].rack.modules[0].params.iter())
            .zip(&before.channels[1].rack.modules[0].params)
            .filter(|(a, b)| a != b && (*a - *b).abs() < 0.5)
            .count();
        r.app.song = before.clone();
        frames(&mut r, 2);
        if turned == 1 {
            return (r, at);
        }
    }
    panic!("no knob found");
}

/// The part of the synth's panel with its middle at `at`.
fn part_at(r: &Rig, at: Pos2) -> Id {
    let module = &r.app.song.channels[1].rack.modules[0];
    let panel = crate::panels::panel_for(module.type_id).unwrap();
    let ids = (panel.root.leaves().iter())
        .map(|l| {
            super::rack_wiring::rack_id(1)
                .with(("module panel", module.instance_id))
                .with(l.id)
        })
        .collect::<Vec<_>>();
    (ids.into_iter())
        .find(|&id| (r.ctx.read_response(id)).is_some_and(|r| r.rect.center() == at))
        .expect("a part")
}

fn mods(rig: &Rig) -> &[ModSource] {
    &rig.app.song.channels[1].file.mods
}

fn bar(rig: &Rig) -> egui::Rect {
    let bar = rig.ctx.read_response(Id::new("mod bar"));
    bar.map_or(egui::Rect::NOTHING, |r| r.rect)
}

#[test]
fn a_source_is_made_given_to_a_knob_and_written_into_the_song() {
    let (mut r, knob) = open();
    let before = r.app.song.channels[1].rack.clone();
    tap_id(&mut r, Id::new("mod bar").with("add"));
    picture(&mut r, "mod_kinds");
    tap_id(&mut r, Id::new(("mod kind", 0_usize)));
    assert_eq!(mods(&r).len(), 1);
    assert_eq!(mods(&r)[0].kind, ModKind::Lfo);
    // It is in the hand at once: the knob that turns takes it and stays where it is.
    pull(&mut r, knob, 60.0, 8);
    assert_eq!(r.app.song.channels[1].rack, before, "the knob did not turn");
    let t = mods(&r)[0].targets.clone();
    assert_eq!(t.len(), 1);
    assert!(t[0].depth > 0.05, "{}", t[0].depth);
    // Then a knob is a knob again.
    pull(&mut r, knob, 60.0, 8);
    assert_ne!(r.app.song.channels[1].rack, before);
    assert_eq!(mods(&r)[0].targets, t);
    for kind in [ModKind::Steps, ModKind::Envelope, ModKind::Motion] {
        let all = &mut r.app.song.channels[1].file.mods;
        let new = ModSource::new(kind, all);
        all.push(new);
    }
    frames(&mut r, 3);
    picture(&mut r, "mod_bar");
    let id = r.app.song.channels[1].id;
    tap_id(&mut r, Id::new("mod bar").with(("source", id, 1)));
    frames(&mut r, 20);
    picture(&mut r, "mod_source");
    // Its signal as automation: a lane with a clip, and the source rests.
    tap_id(
        &mut r,
        Id::new(("mod", (id, 1))).with("foot").with("TO AUTOMATION"),
    );
    let ch = &r.app.song.channels[1];
    let lane = (ch.lanes.iter())
        .find(|l| l.kind == LaneKind::Automation)
        .expect("a lane");
    assert_eq!(lane.target, Some(t[0].target));
    assert!(lane.clips[0].events.len() > 8);
    assert!(!mods(&r)[0].on);
    let written =
        crate::song::points::points(&lane.clips[0], crate::song::points::PointKey::Automation);
    assert!(written.len() > 4, "the editor has its points: {written:?}");
    // Its clip opens with the curve in it.
    let lane = ch.lanes.iter().position(|l| l.target == Some(t[0].target));
    let lane = lane.unwrap();
    let key = crate::ui::preview::ClipKey {
        channel: 1,
        lane,
        id: ch.lanes[lane].clips[0].id,
    };
    frames(&mut r, 3);
    picture(&mut r, "mod_written");
    r.app.navigate(Nav::EditClip(key));
    frames(&mut r, 40);
    picture(&mut r, "mod_written_open");
}

#[test]
fn a_motion_takes_the_move_and_the_knob_goes_back() {
    let (mut r, knob) = open();
    let before = r.app.song.channels[1].rack.clone();
    let all = &mut r.app.song.channels[1].file.mods;
    all.push(ModSource::new(ModKind::Motion, &[]));
    frames(&mut r, 3);
    // Held on the bar it is given; the finger may go.
    let id = r.app.song.channels[1].id;
    let slot = Id::new("mod bar").with(("source", id, 1));
    let at = r.ctx.read_response(slot).unwrap().rect.center();
    rig_hold(&mut r, at);
    picture(&mut r, "mod_given");
    pull(&mut r, knob, 90.0, 30);
    assert_eq!(
        r.app.song.channels[1].rack, before,
        "it stands where it did"
    );
    let s = &mods(&r)[0];
    assert_eq!((s.targets.len(), s.targets[0].depth), (1, 1.0));
    assert!(s.steps.iter().any(|&v| v > 0.55), "{:?}", s.steps);
    // The same bar is off with its key, and the rack stands lower again.
    r.app.settings.mod_bar = false;
    frames(&mut r, 2);
    assert!(!bar(&r).is_positive());
}

fn rig_hold(rig: &mut Rig, at: Pos2) {
    rig.frame(vec![egui::Event::PointerMoved(at), press(at, true)]);
    frames(rig, 40);
    rig.frame(vec![press(at, false)]);
    frames(rig, 2);
}

#[test]
fn a_knob_says_what_moves_it() {
    let (mut r, _) = open();
    let id = r.app.song.channels[1].id;
    let target = AutomationTarget {
        instance_id: r.app.song.channels[1].rack.modules[0].instance_id,
        param: 9,
    };
    for kind in [ModKind::Lfo, ModKind::Steps, ModKind::Random] {
        let all = &mut r.app.song.channels[1].file.mods;
        let mut new = ModSource::new(kind, all);
        if kind != ModKind::Random {
            new.targets.push(ModTarget {
                channel: id,
                target,
                depth: 0.4,
            });
        }
        all.push(new);
    }
    r.app.slots.rack.mods.ask_knob(id, target);
    frames(&mut r, 20);
    picture(&mut r, "mod_knob");
    tap_id(&mut r, Id::new("mod knob").with("add").with("+ RANDOM"));
    assert_eq!(mods(&r)[2].targets.len(), 1);
}

/// The plates of all kinds, and that the song goes on being played with beside them.
#[test]
fn the_plates_show_what_each_source_does_and_leave_the_rest_alone() {
    let (mut r, _) = open();
    let id = r.app.song.channels[1].id;
    for kind in ModKind::ALL {
        let all = &mut r.app.song.channels[1].file.mods;
        let mut new = ModSource::new(kind, all);
        match kind {
            ModKind::Lfo => {
                new.picks[crate::song::mods::SHAPE] = 4;
                new.params[crate::song::mods::DEPTH] = 0.55;
            }
            ModKind::Fm => new.params[0] = 0.8,
            ModKind::Curve => (new.picks[4], new.picks[2]) = (1, 1),
            ModKind::Follow => new.params[crate::song::mods::BEND] = 0.7,
            ModKind::Motion => {
                new.steps = (0..=64)
                    .map(|k| 0.5 + 0.3 * (k as f32 * 0.4).sin())
                    .collect()
            }
            _ => {}
        }
        all.push(new);
    }
    frames(&mut r, 3);
    for (k, kind) in ModKind::ALL.into_iter().enumerate() {
        r.app.slots.rack.mods.open((id, k as i32 + 1));
        frames(&mut r, 30);
        picture(&mut r, &format!("mod_plate_{}", kind.name().to_lowercase()));
    }
    // FM over time, and with a wavetable for its wave.
    let page = Id::new(("mod", (id, 9))).with("page");
    super::audio_tools::picture_of(&mut r, "mod_plate_fm_over_time", |ctx, _| {
        ctx.data_mut(|d| d.insert_temp(page, true));
        Vec::new()
    });
    r.app.song.channels[1].file.mods[8].picks[crate::song::mods::SHAPE] = 8;
    r.app.song.channels[1].file.mods[8].params[crate::song::mods::FM_POSITION] = 0.3;
    frames(&mut r, 10);
    picture(&mut r, "mod_plate_fm_table");
    // A tap on the bar's own key beside the plate acts, and the plate stays.
    let song = Id::new("mod bar").with("whose");
    tap_id(&mut r, song);
    tap_id(&mut r, song);
    assert!(r.app.slots.rack.mods.is_open((id, 9)));
    // An MSEG takes a point where it is tapped, and lets go of one tapped twice.
    r.app.slots.rack.mods.open((id, 2));
    frames(&mut r, 30);
    let draw = Id::new(("mod", (id, 2))).with("draw");
    let window = r.ctx.read_response(draw).unwrap().rect;
    let at = window.lerp_inside(vec2(0.12, 0.3));
    tap(&mut r, at);
    assert_eq!(mods(&r)[1].nodes.len(), 4);
    frames(&mut r, 60);
    for pressed in [true, false, true, false] {
        r.frame(vec![egui::Event::PointerMoved(at), press(at, pressed)]);
    }
    frames(&mut r, 3);
    assert_eq!(mods(&r)[1].nodes.len(), 3);
    // A ring tapped twice is straight again.
    r.app.song.channels[1].file.mods[1].nodes[0][2] = 0.9;
    let far = r.ctx.input(|i| i.time) + 1.0;
    while r.ctx.input(|i| i.time) < far {
        frames(&mut r, 10);
    }
    let field = window;
    let ring = {
        let v = crate::song::mods::nodes(&mods(&r)[1].nodes, 0.25);
        let u =
            crate::metrics::Metrics::from_pixels_per_point(1.0, crate::metrics::DEFAULT_UI_SCALE)
                .u(1.0);
        let (top, foot) = (field.top() + 1.36 * u, field.bottom() - 0.3 * u);
        let (left, right) = (field.left() + 0.34 * u, field.right() - 0.34 * u);
        pos2(left + 0.25 * (right - left), foot - v * (foot - top))
    };
    for pressed in [true, false, true, false] {
        r.frame(vec![egui::Event::PointerMoved(ring), press(ring, pressed)]);
    }
    frames(&mut r, 3);
    assert_eq!((mods(&r)[1].nodes.len(), mods(&r)[1].nodes[0][2]), (3, 0.5));
    // A step is pulled whole, and two taps take it away.
    r.app.song.channels[1].file.mods[1].nodes = crate::song::mods::shapes::stairs(4);
    frames(&mut r, 5);
    let u = crate::metrics::Metrics::from_pixels_per_point(1.0, crate::metrics::DEFAULT_UI_SCALE)
        .u(1.0);
    let place = |x: f32, v: f32| {
        let (top, foot) = (field.top() + 1.36 * u, field.bottom() - 0.3 * u);
        let (left, right) = (field.left() + 0.34 * u, field.right() - 0.34 * u);
        pos2(left + x * (right - left), foot - v * (foot - top))
    };
    picture(&mut r, "mod_plate_mseg_steps");
    pull(&mut r, place(0.375, 1.0 / 3.0), 2.0 * u, 6);
    let now = mods(&r)[1].nodes.clone();
    assert!(now[2][1] > 0.4 && now[2][1] == now[3][1], "{now:?}");
    assert_eq!((now.len(), now[1][1], now[4][1]), (8, 0.0, 2.0 / 3.0));
    frames(&mut r, 60);
    let on = place(0.375, now[2][1]);
    for pressed in [true, false, true, false] {
        r.frame(vec![egui::Event::PointerMoved(on), press(on, pressed)]);
    }
    frames(&mut r, 3);
    let now = mods(&r)[1].nodes.clone();
    assert!(
        now.len() == 6 && (now[1][0] - 0.499).abs() < 1e-3,
        "{now:?}"
    );
    // Its line goes through every point, an edge stands upright.
    let curve = &mut r.app.song.channels[1].file.mods[1];
    curve.nodes = crate::song::mods::shapes::ready(10);
    curve.picks[4] = 0;
    curve.params[crate::song::mods::SMOOTH] = 0.2;
    frames(&mut r, 5);
    picture(&mut r, "mod_plate_mseg_gallop");

    // Stairs have a step for each cell of the grid, and keep to it as the length is turned (owner, 2.1.).
    let curve = &mut r.app.song.channels[1].file.mods[1];
    curve.nodes = crate::song::mods::shapes::stairs(16);
    curve.picks[crate::song::mods::SNAP] = 3;
    frames(&mut r, 5);
    assert_eq!(mods(&r)[1].cells(), 16);
    let word = (r.out.shapes.iter().rev()).find_map(|s| match &s.shape {
        egui::Shape::Text(t) if t.galley.text() == "LENGTH" => Some(t.visual_bounding_rect()),
        _ => None,
    });
    let knob = word.expect("LENGTH").center() + egui::vec2(0.0, 1.5 * u);
    let steps = |r: &Rig| (mods(r)[1].cells(), mods(r)[1].nodes.len() / 2);
    pull(&mut r, knob, 1.2 * u, 6);
    let (cells, now) = steps(&r);
    assert!(cells < 16 && now == cells, "{cells} {now}");
    pull(&mut r, knob, -6.0 * u, 12);
    let (cells, now) = steps(&r);
    assert!(cells > 16 && now >= 16 && cells % now == 0, "{cells} {now}");
}

/// A knob tapped while a source's plate is open is moved by it; one that is turned is not (owner, 29.12.).
#[test]
fn a_tapped_knob_goes_to_the_source_whose_plate_is_open() {
    let (mut r, knob) = open();
    let id = r.app.song.channels[1].id;
    let lfo = ModSource::new(ModKind::Lfo, &[]);
    r.app.song.channels[1].file.mods.push(lfo);
    frames(&mut r, 3);
    let part = part_at(&r, knob);
    tap(&mut r, knob);
    assert!(mods(&r)[0].targets.is_empty(), "no plate is open");
    let before = r.app.song.channels[1].rack.clone();
    r.app.slots.rack.mods.open((id, 1));
    frames(&mut r, 40);
    // The rack makes room: its first module stands over the plate.
    let up = knob - r.ctx.read_response(part).unwrap().rect.center();
    assert!(up.y > 100.0, "{up:?}");
    pull(&mut r, knob - up, 40.0, 6);
    assert!(mods(&r)[0].targets.is_empty(), "it was turned");
    r.app.song.channels[1].rack = before.clone();
    frames(&mut r, 2);
    tap(&mut r, knob - up);
    assert_eq!(mods(&r)[0].targets.len(), 1);
    assert_eq!(mods(&r)[0].targets[0].depth, 0.5);
    assert_eq!(r.app.song.channels[1].rack, before);
    picture(&mut r, "mod_tapped");
}

/// Held once more, a source is in the hand again, and a tap on a knob it moves takes it off that knob (owner, 30.12.).
#[test]
fn a_source_in_the_hand_lets_go_of_a_knob_it_moves() {
    let (mut r, knob) = open();
    let id = r.app.song.channels[1].id;
    let lfo = ModSource::new(ModKind::Lfo, &[]);
    r.app.song.channels[1].file.mods.push(lfo);
    frames(&mut r, 3);
    let before = r.app.song.channels[1].rack.clone();
    let source = Id::new("mod bar").with(("source", id, 1));
    let at = r.ctx.read_response(source).unwrap().rect.center();
    for want in [1, 0, 1] {
        rig_hold(&mut r, at);
        tap(&mut r, knob);
        assert_eq!(mods(&r)[0].targets.len(), want);
    }
    // Out of the hand, a tap is only a tap.
    tap(&mut r, knob);
    assert_eq!(mods(&r)[0].targets.len(), 1);
    assert_eq!(r.app.song.channels[1].rack, before);
}

/// FM from the MOD bar bends the osc of its track: other partials, live and by the file.
#[test]
fn fm_bends_the_instrument_and_survives_a_file() {
    let mut song = Song::default();
    song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
    let play = |song: &Song| {
        use honeydew_audio::device::AudioRenderer;
        let mut engine = crate::audio_engine::SongAudioEngine::new(song, 48_000.0).unwrap();
        engine.note_on(1, 57, 1.0);
        let mut out = vec![0.0; 9_600];
        engine.render(&mut out, 2);
        out
    };
    let plain = play(&song);
    let mut fm = ModSource::new(ModKind::Fm, &[]);
    fm.params[crate::song::mods::FM_AMOUNT] = 0.6;
    song.channels[1].file.mods.push(fm.clone());
    let bent = play(&song);
    song.channels[1].file.mods[0].params[crate::song::mods::FM_AMOUNT] = 0.0;
    let straight = play(&song);
    song.channels[1].file.mods[0] = fm;
    let off = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(a, b)| (a - b).abs()).sum::<f32>();
    assert!(off(&straight, &bent) > 20.0, "{}", off(&straight, &bent));
    assert!(bent.iter().all(|v| v.is_finite()));
    song.channels[1].file.mods[0].on = false;
    assert_eq!(plain, play(&song), "off, the osc is as without it");
    song.channels[1].file.mods[0].on = true;
    let mut curve = ModSource::new(ModKind::Curve, &song.channels[1].file.mods);
    (curve.hold, curve.picks[4]) = ([0.1, 0.4], 1);
    song.channels[1].file.mods.push(curve);
    let bytes = crate::flm::write(&song).unwrap();
    let back = crate::flm::read(&bytes).unwrap();
    assert_eq!(back.channels[1].file.mods, song.channels[1].file.mods);
}

/// A plate makes the rack higher, and the module at its top stays there, open and shut (owner, 31.12.: Filter One went
/// down and the synth over it took its place).
#[test]
fn the_module_at_the_top_stays_there_as_a_plate_opens_and_shuts() {
    let mut r = rig();
    r.screen = vec2(860.0, 1880.0);
    r.app.song.add_channel(ChannelKind::Rack);
    let rack = &mut r.app.song.channels[1].rack;
    rack.add(honeydew_audio::wavetable_osc::WAVETABLE_OSC);
    rack.add(honeydew_audio::filter::FILTER);
    r.app.settings.theme = 9;
    r.app.theme = r.app.settings.theme();
    r.app.settings.preferred_kbd_size = 0.0;
    r.app.selected_channel = 1;
    r.app.settings.mod_bar = true;
    let source = ModSource::new(ModKind::Random, &[]);
    let key = (r.app.song.channels[1].id, source.id);
    r.app.song.channels[1].file.mods.push(source);
    r.app.navigate(Nav::Open(Overlay::Rack(1)));
    frames(&mut r, 40);
    let filter = r.app.song.channels[1].rack.modules[1].clone();
    let under_edge = |r: &Rig| {
        let panel = crate::panels::panel_for(filter.type_id).unwrap();
        let card = super::rack_wiring::rack_id(1).with(("module panel", filter.instance_id));
        let tops =
            (panel.root.leaves().into_iter()).filter_map(|l| r.ctx.read_response(card.with(l.id)));
        tops.map(|c| c.rect.top()).fold(f32::MAX, f32::min) - r.app.main_screen.rack_top
    };
    r.app.slots.rack.nav_step = 1;
    frames(&mut r, 60);
    let at = under_edge(&r);
    assert!(at < 400.0, "it is at the top: {at}");
    for round in 0..2 {
        r.app.slots.rack.mods.open(key);
        frames(&mut r, 60);
        let open = under_edge(&r);
        assert!(
            (open - at).abs() < 2.0,
            "open, round {round}: {open}, was {at}"
        );
        assert_eq!(r.app.slots.rack.at(), Some(filter.instance_id));
        r.app.slots.rack.mods.back();
        frames(&mut r, 60);
        let shut = under_edge(&r);
        assert!(
            (shut - at).abs() < 2.0,
            "shut, round {round}: {shut}, was {at}"
        );
    }
}
