//! What stands still costs nothing (owner, 29.12.: the battery): which screens go on asking for frames, and how much each
//! frame draws.
use super::*;

/// One second at 120 Hz: how many of its frames asked for the next one at once, how many for one within 20 ms, who asked, and what a frame
/// costs: vertices, how many times over the screen is painted, and the milliseconds the CPU takes for it.
fn survey(rig: &mut Rig, name: &str, playing: bool) {
    let step = |rig: &mut Rig, tick: u64| {
        rig.time += 1.0 / 120.0 - 0.1;
        if tick > 0 {
            rig.rec.0.borrow_mut().tick = tick;
        }
        rig.frame(vec![]);
    };
    for _ in 0..25 {
        rig.frame(vec![]);
    }
    let (mut full, mut some, mut causes) = (0, 0, std::collections::BTreeMap::new());
    let begun = std::time::Instant::now();
    for k in 0..120u64 {
        step(rig, if playing { 1 + k * 2 } else { 0 });
        let wait = rig.out.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
        full += u32::from(wait.as_secs_f64() < 0.001);
        some += u32::from(wait.as_secs_f64() < 0.02);
        for c in rig.ctx.repaint_causes() {
            *causes.entry(format!("{}:{}", c.file, c.line)).or_insert(0) += 1;
        }
    }
    let ms = begun.elapsed().as_secs_f64() * 1000.0 / 120.0;
    let shapes = rig.out.shapes.clone();
    let meshes = rig.ctx.tessellate(shapes, rig.out.pixels_per_point);
    let (mut verts, mut area) = (0, 0.0_f64);
    for p in &meshes {
        if let egui::epaint::Primitive::Mesh(m) = &p.primitive {
            verts += m.vertices.len();
            for t in m.indices.chunks(3) {
                let v = |i: usize| m.vertices[t[i] as usize].pos;
                let clip = p.clip_rect;
                let (a, b, c) = (clip.clamp(v(0)), clip.clamp(v(1)), clip.clamp(v(2)));
                area += f64::from(((b - a).x * (c - a).y - (b - a).y * (c - a).x).abs()) / 2.0;
            }
        }
    }
    if std::env::var("CALM_AREAS").is_ok() && !playing {
        // Each shape's own share of the screen, the largest first.
        let mut kinds = std::collections::BTreeMap::<String, (usize, usize)>::new();
        let mut parts = std::collections::BTreeMap::<String, (f64, usize, usize)>::new();
        for s in rig.out.shapes.clone() {
            let kind = format!("{:?}", s.shape);
            let kind: String = kind.chars().take(5).collect();
            let r = s.shape.visual_bounding_rect().intersect(s.clip_rect);
            for p in rig.ctx.tessellate(vec![s], rig.out.pixels_per_point) {
                if let egui::epaint::Primitive::Mesh(m) = &p.primitive {
                    let mut a = 0.0;
                    for t in m.indices.chunks(3) {
                        let v = |i: usize| p.clip_rect.clamp(m.vertices[t[i] as usize].pos);
                        let (x, y, z) = (v(0), v(1), v(2));
                        a += f64::from(((y - x).x * (z - x).y - (y - x).y * (z - x).x).abs()) / 2.0;
                    }
                    let k = format!(
                        "{kind} {:?} {:4.0}x{:4.0} at {:4.0} {:?}",
                        m.texture_id,
                        r.width(),
                        r.height(),
                        r.top(),
                        m.vertices[0].color
                    );
                    let n = m.vertices.len();
                    let e = kinds.entry(format!("{kind} of {n}")).or_default();
                    (e.0, e.1) = (e.0 + n, e.1 + 1);
                    let e = parts.entry(k).or_default();
                    e.0 += a / f64::from(rig.screen.x * rig.screen.y);
                    e.1 += m.vertices.len();
                    e.2 += 1;
                }
            }
        }
        let mut kinds: Vec<_> = kinds.into_iter().collect();
        kinds.sort_by_key(|k| std::cmp::Reverse(k.1.0));
        for (k, (v, n)) in kinds.iter().take(25) {
            println!("  K {v:6} in {n:4} | {k}");
        }
        let mut parts: Vec<_> = parts.into_iter().collect();
        parts.sort_by(|a, b| b.1.0.total_cmp(&a.1.0));
        for (k, (a, v, n)) in parts.iter().take(26) {
            println!("  {a:5.2}x {v:6} v {n:3} | {k}");
        }
        parts.sort_by_key(|p| std::cmp::Reverse(p.1.1));
        for (k, (a, v, n)) in parts.iter().take(12) {
            println!("  V {v:6} {a:5.2}x {n:3} | {k}");
        }
    }
    // Nobody touches it and nothing plays: no frame is drawn, but for a blink now and then. While the song plays only the
    // app asks for the next, which keeps to a phone's 60 a second; the deck asks once a second (the machine's meters) and
    // a picked clip ten times (its blink).
    let own = |c: &String| {
        [
            "src/app.rs",
            "src/ui/main_screen/deck.rs",
            "src/ui/clips.rs",
        ]
        .iter()
        .any(|f| c.starts_with(f))
    };
    let calm = if playing {
        causes.keys().all(own)
    } else {
        full == 0 && some <= 12
    };
    assert!(
        calm,
        "{name}: {full} and {some} of 120 frames go on by themselves: {causes:?}"
    );
    let over = area / f64::from(rig.screen.x * rig.screen.y);
    let mut who: Vec<_> = causes.into_iter().collect();
    who.sort_by_key(|c| std::cmp::Reverse(c.1));
    who.truncate(5);
    // How often the screen is painted over itself: the screen of a phone is large, and each layer costs. The highest
    // is FM's plate with a wavetable in it, whose waves lie over each other in the picture.
    assert!(
        over < 6.6,
        "{name}: the screen is painted {over:.3} times over"
    );
    println!(
        "CALM {name:22} full {full:3} soon {some:3} | {verts:6} verts {:4} meshes {over:6.3}x over {ms:5.1} ms | {who:?}",
        meshes.len()
    );
}

fn open() -> Rig {
    let mut rig = pictures::rig();
    pictures::song(&mut rig);
    rig.app.settings.mod_bar = true;
    rig.app.song_edited(SongEdit::Final, 0);
    for _ in 0..10 {
        rig.frame(vec![]);
    }
    rig
}

fn key(rig: &mut Rig, name: &str) {
    rig.click_id(egui::Id::new(("transport", name)));
}

/// A rack with `kind`'s instrument on it.
fn rack_with(kind: SynthKind) -> Rig {
    let mut rig = open();
    rig.app.add_bare_channel(ChannelKind::Synth(kind), 0);
    rig.app.song_edited(SongEdit::Final, 0);
    rig.app.selected_channel = rig.app.song.channels.len() - 1;
    for _ in 0..5 {
        rig.frame(vec![]);
    }
    key(&mut rig, "rack");
    rig
}

fn each(rig: &mut Rig, name: &str) {
    survey(rig, name, false);
    key(rig, "play");
    survey(rig, &format!("{name} PLAY"), true);
    key(rig, "play");
}

#[test]
fn calm_song() {
    let mut rig = open();
    each(&mut rig, "song");
    let clip = &rig.app.song.channels[2].lanes[0].clips[0];
    let at = crate::ui::clips::ClipRef {
        channel: 2,
        lane: 0,
        id: clip.id,
    };
    rig.app.main_screen.clips.selected = Some(at);
    each(&mut rig, "clip picked");
}

#[test]
fn calm_racks() {
    for kind in [SynthKind::WavetableOsc, SynthKind::Sampler] {
        let mut rig = rack_with(kind);
        each(&mut rig, &format!("rack {kind:?}"));
    }
}

#[test]
fn calm_mods() {
    use crate::song::mods::{ModKind, ModSource};
    let mut rig = rack_with(SynthKind::WavetableOsc);
    let at = rig.app.selected_channel;
    let id = rig.app.song.channels[at].id;
    for kind in ModKind::ALL {
        let all = &mut rig.app.song.channels[at].file.mods;
        let new = ModSource::new(kind, all);
        all.push(new);
    }
    each(&mut rig, "mods closed");
    for (k, kind) in ModKind::ALL.into_iter().enumerate() {
        rig.app.slots.rack.mods.open((id, k as i32 + 1));
        each(&mut rig, &format!("mod {}", kind.name()));
    }
}

#[test]
fn calm_panels() {
    let mut rig = open();
    for name in ["mixer", "sample_browser", "editor", "rack"] {
        rig.app.selected_channel = 2;
        key(&mut rig, name);
        each(&mut rig, name);
        key(&mut rig, name);
    }
}

#[test]
fn calm_parts() {
    use crate::song::mods::{ModKind, ModSource};
    let mut rig = rack_with(SynthKind::WavetableOsc);
    survey(&mut rig, "rack", false);
    let at = rig.app.selected_channel;
    let id = rig.app.song.channels[at].id;
    let all = &mut rig.app.song.channels[at].file.mods;
    let new = ModSource::new(ModKind::Lfo, all);
    all.push(new);
    rig.app.slots.rack.mods.open((id, 1));
    survey(&mut rig, "mod", false);
}

/// Leaving out what a plate covers changes nothing one sees: the same screens with and without it, pixel by pixel.
#[test]
fn what_is_left_out_was_not_seen() {
    use crate::song::mods::{ModKind, ModSource};
    let mut rig = rack_with(SynthKind::WavetableOsc);
    // The meters in the head read the machine, which is another number each time.
    rig.app.settings.hardware_meters = false;
    same(&mut rig, "rack");
    let at = rig.app.selected_channel;
    let id = rig.app.song.channels[at].id;
    let all = &mut rig.app.song.channels[at].file.mods;
    let new = ModSource::new(ModKind::Lfo, all);
    all.push(new);
    rig.app.slots.rack.mods.open((id, 1));
    same(&mut rig, "modulator");
}

#[test]
fn what_is_left_out_of_the_panels_was_not_seen() {
    let mut rig = open();
    rig.app.settings.hardware_meters = false;
    for name in ["mixer", "sample_browser", "editor"] {
        rig.app.selected_channel = 2;
        key(&mut rig, name);
        same(&mut rig, name);
        key(&mut rig, name);
    }
}

/// See [`what_is_left_out_was_not_seen`].
fn same(rig: &mut Rig, name: &str) {
    let drawn = |rig: &Rig| {
        let seen = |s: &&egui::epaint::ClippedShape| !matches!(s.shape, egui::Shape::Noop);
        rig.out.shapes.iter().filter(seen).count()
    };
    for _ in 0..25 {
        rig.frame(vec![]);
    }
    let time = rig.time;
    rig.culls = false;
    rig.frame(vec![]);
    let whole = drawn(rig);
    let all = audio_tools::canvas_of(rig, |_, _| Vec::new());
    rig.culls = true;
    rig.time = time;
    rig.frame(vec![]);
    let fewer = drawn(rig);
    let left = audio_tools::canvas_of(rig, |_, _| Vec::new());
    let differ = (all.px.iter().zip(&left.px))
        .filter(|(a, b)| a.abs_diff(**b) > 2)
        .count();
    println!("CULL {name:10} {whole} -> {fewer} shapes, {differ} values differ");
    if differ > 0 {
        all.save(&format!("cull_{name}_all"));
        left.save(&format!("cull_{name}_left"));
    }
    assert!(fewer < whole, "{name}: nothing was left out");
    assert!(differ < 40, "{name}: {differ} values differ");
}

/// The audio output sleeps only while nothing is to be heard, and wakes with the first touch or sound (owner, 29.12.).
#[test]
fn the_sound_sleeps_as_the_setting_says() {
    let asleep = |rig: &Rig| rig.rec.0.borrow().resting;
    let wait = |rig: &mut Rig, seconds: u32| {
        for _ in 0..2 * seconds {
            rig.time += 0.4;
            rig.frame(vec![]);
        }
    };
    // As the frame does that sees the app go; the sign itself is one for all the tests of this process.
    let leave = |rig: &mut Rig| {
        let playing = rig.app.main_screen.playing;
        rig.app.rest_audio(&rig.ctx, playing, playing, true);
    };
    let mut rig = open();
    let at = egui::pos2(4.0, 1000.0);
    let press = |pressed| egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    };
    key(&mut rig, "play");
    key(&mut rig, "play");
    assert_eq!(rig.app.settings.audio_sleep, 1, "in the background only");
    wait(&mut rig, 60);
    assert!(!asleep(&rig), "it is never asleep in front of one's eyes");
    leave(&mut rig);
    assert!(asleep(&rig), "the app is left");
    rig.frame(vec![egui::Event::PointerMoved(at), press(true)]);
    rig.frame(vec![press(false)]);
    assert!(!asleep(&rig), "a touch wakes it");
    // A song goes on being heard over another app.
    key(&mut rig, "play");
    leave(&mut rig);
    assert!(!asleep(&rig), "it plays");
    rig.app.settings.audio_sleep = 2;
    wait(&mut rig, 40);
    assert!(!asleep(&rig), "it still plays");
    key(&mut rig, "play");
    wait(&mut rig, 25);
    assert!(!asleep(&rig), "not yet");
    wait(&mut rig, 10);
    assert!(asleep(&rig), "still for half a minute");
    // Whatever makes a sound wakes it, a key of a MIDI keyboard too.
    rig.app.audio.send(AudioCommand::NoteOn {
        channel: 2,
        key: 60,
        velocity: 1.0,
    });
    rig.frame(vec![]);
    assert!(!asleep(&rig), "a note");
    rig.app.settings.audio_sleep = 0;
    leave(&mut rig);
    wait(&mut rig, 60);
    assert!(!asleep(&rig), "never");
}

/// What a frame costs while modulators move the Wavetable Osc that is seen, in each of its warps: milliseconds for the
/// frame, for its triangles, and the corners of those. A measure to read, no test:
/// `cargo test --lib --config 'profile.test.package.honeydew.opt-level=3' calm_moved -- --ignored --nocapture --test-threads 1`.
#[test]
#[ignore = "a measure"]
fn calm_moved_wavetables() {
    use honeydew_audio::wavetable_osc as w;
    let mut rig = rack_with(SynthKind::WavetableOsc);
    let at = rig.app.selected_channel;
    let mut measure = |name: &str, warps: [usize; 2], moved: &[usize], flat: bool| {
        let id = {
            let module = &mut rig.app.song.channels[at].rack.modules[0];
            let of = |mode: usize| mode as f32 / (w::WARP_MODES.len() - 1) as f32;
            module.params[w::WARP1_MODE] = of(warps[0]);
            module.params[w::WARP2_MODE] = of(warps[1]);
            module.instance_id
        };
        let view = crate::panels::table_flat_id(id);
        rig.ctx.data_mut(|d| d.insert_temp(view, flat));
        for _ in 0..25 {
            rig.frame(vec![]);
        }
        let (mut drawn, mut cut, mut verts) = (0.0, 0.0, 0);
        const FRAMES: usize = 60;
        for k in 0..FRAMES {
            let params = &mut rig.app.song.channels[at].rack.modules[0].params;
            for (n, &p) in moved.iter().enumerate() {
                params[p] = 0.5 + 0.45 * (0.13 * (1.0 + 0.3 * n as f32) * k as f32).sin();
            }
            let begun = std::time::Instant::now();
            rig.frame(vec![]);
            drawn += begun.elapsed().as_secs_f64() * 1000.0;
            let shapes = rig.out.shapes.clone();
            let begun = std::time::Instant::now();
            let meshes = rig.ctx.tessellate(shapes, rig.out.pixels_per_point);
            cut += begun.elapsed().as_secs_f64() * 1000.0;
            for p in &meshes {
                if let egui::epaint::Primitive::Mesh(m) = &p.primitive {
                    verts += m.vertices.len();
                }
            }
        }
        let n = FRAMES as f64;
        println!(
            "MOVED {name:24} frame {:6.2} ms, triangles {:5.2} ms, {} corners",
            drawn / n,
            cut / n,
            verts / FRAMES
        );
    };
    let (pos, amount) = (w::POSITION, w::WARP1_AMOUNT);
    measure("still", [0, 0], &[], false);
    measure("position", [0, 0], &[pos], false);
    measure("position, 2D", [0, 0], &[pos], true);
    for warp in w::WARPS_OFFERED {
        let name = w::WARP_MODES[warp];
        measure(&format!("{name} by position"), [warp, 0], &[pos], false);
        measure(&format!("{name} by both"), [warp, 0], &[pos, amount], false);
    }
    let both = [pos, amount, w::WARP2_AMOUNT];
    measure("Pull and Smear", [11, 15], &both, false);
    measure("Pull and Smear, 2D", [11, 15], &both, true);
}
