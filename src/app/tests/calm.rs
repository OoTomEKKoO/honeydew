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
    let over = area / f64::from(rig.screen.x * rig.screen.y);
    let mut who: Vec<_> = causes.into_iter().collect();
    who.sort_by_key(|c| std::cmp::Reverse(c.1));
    who.truncate(5);
    println!(
        "CALM {name:22} full {full:3} soon {some:3} | {verts:6} verts {:4} meshes {over:5.1}x over {ms:5.1} ms | {who:?}",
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
    let drawn = |rig: &Rig| {
        let seen = |s: &&egui::epaint::ClippedShape| !matches!(s.shape, egui::Shape::Noop);
        rig.out.shapes.iter().filter(seen).count()
    };
    let same = |rig: &mut Rig, name: &str| {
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
    };
    same(&mut rig, "rack");
    let at = rig.app.selected_channel;
    let id = rig.app.song.channels[at].id;
    let all = &mut rig.app.song.channels[at].file.mods;
    let new = ModSource::new(ModKind::Lfo, all);
    all.push(new);
    rig.app.slots.rack.mods.open((id, 1));
    same(&mut rig, "modulator");
    let mut rig = open();
    rig.app.settings.hardware_meters = false;
    for name in ["mixer", "sample_browser", "editor"] {
        rig.app.selected_channel = 2;
        key(&mut rig, name);
        same(&mut rig, name);
        key(&mut rig, name);
    }
}
