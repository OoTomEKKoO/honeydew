//! A picture of the automation workflow's draft on the REAL app screen (design stage, preview only): the playlist of a
//! small song as the app draws it on a phone in portrait; the draft's new parts are painted over it afterwards.

use super::*;
use crate::song::{ChannelKind, Event, LaneKind, SynthKind};
use crate::ui::snapshot::Canvas;
use eframe::egui::Color32;

/// The phone: 22 U wide (U = 32 px at 100 %), a tall portrait screen.
const W: f32 = 704.0;
const H: f32 = 1240.0;

/// A song with a lead (two notes clips) and a bass (one clip), named and ready to be drawn.
fn song_rig(row_u: f32) -> Rig {
    let mut rig = Rig::new();
    rig.screen = vec2(W, H);
    rig.app
        .add_bare_channel(ChannelKind::Synth(SynthKind::MiniSynth), 0);
    rig.app
        .add_bare_channel(ChannelKind::Synth(SynthKind::MiniSynth), 0);
    let notes = |pos: u32, key: u8| Event::Note {
        pos,
        len_beats: 0.5,
        key,
        velocity: 200,
        pan: 127,
        slide: false,
    };
    for (index, (name, keys)) in [("Lead", [60u8, 64, 67, 72]), ("Bass", [36, 36, 43, 36])]
        .into_iter()
        .enumerate()
    {
        let ch = &mut rig.app.song.channels[index + 1];
        ch.name = name.to_owned();
        let lane = ch
            .lanes
            .iter()
            .position(|l| l.kind == LaneKind::Notes)
            .expect("a notes lane");
        for start in [0u32, 4] {
            let clip = ch.lanes[lane].add_clip(start * crate::song::PPQ, 4.0);
            for (i, k) in keys.iter().enumerate() {
                clip.events.push(notes(i as u32 * crate::song::PPQ, *k));
            }
        }
    }
    rig.app.selected_channel = 1;
    // The header column open, rows 3.6 U tall: room for the knobs and the draft's pill.
    rig.app.main_screen.column = (1.0, 1.0);
    rig.app.main_screen.row_u = Some(row_u);
    for _ in 0..4 {
        rig.frame(vec![]);
    }
    rig
}

#[test]
fn the_real_playlist_is_written_as_a_base_picture() {
    let mut rig = song_rig(4.2);
    let (w, h) = (W as usize, H as usize);
    let mut canvas = Canvas::new(w, h);
    rig.frame(vec![]);
    for set in &rig.texture_sets {
        let mut fake = egui::FullOutput::default();
        fake.textures_delta = set.clone();
        canvas.textures(&fake);
    }
    canvas.paint(&rig.ctx, rig.out.clone());
    println!(
        "preview written: {}",
        canvas.save("workflow_base").display()
    );
}

use crate::song::points::{Point, PointKey, set_points};
use crate::song::{AutomationTarget, PPQ};
use crate::ui::offscreen::Offscreen;

/// Curves of the draft, x and y in 0..1 over the clip's two bars.
const CUT: [(f32, f32); 6] = [
    (0.0, 0.25),
    (0.2, 0.3),
    (0.42, 0.8),
    (0.62, 0.55),
    (0.82, 0.9),
    (1.0, 0.45),
];
const RES: [(f32, f32); 4] = [(0.0, 0.2), (0.4, 0.2), (0.8, 0.6), (1.0, 0.7)];
const DRV: [(f32, f32); 3] = [(0.0, 0.5), (0.55, 0.5), (1.0, 0.5)];

fn find(rig: &Rig, name: &str) -> AutomationTarget {
    crate::ui::targets::target_modules(&rig.app.song.channels[1])
        .iter()
        .flat_map(|m| m.params.iter())
        .find(|(_, n)| n == name)
        .map(|(t, _)| *t)
        .expect("a target")
}

/// The song of the pictures; with `lanes` the Lead also has real automation lanes (as the app makes them today).
fn lead_rig(lanes: bool, row_u: f32) -> Rig {
    let mut rig = song_rig(row_u);
    if lanes {
        for (name, pts) in [
            ("FLT Freq", &CUT[..]),
            ("FLT Peak", &RES[..]),
            ("Overdrive", &DRV[..]),
        ] {
            let target = find(&rig, name);
            let lane = rig.app.song.channels[1].add_automation_lane(target);
            let clip = lane.add_clip(0, 8.0);
            let points = pts
                .iter()
                .map(|&(x, y)| Point {
                    tick: (x * 8.0 * PPQ as f32) as u32,
                    value: (y * 65534.0) as u16,
                    shape: Default::default(),
                })
                .collect();
            set_points(clip, PointKey::Automation, points);
        }
        for _ in 0..4 {
            rig.frame(vec![]);
        }
    }
    rig
}

/// The real app's last frame painted on a canvas of the screen's size.
fn painted(rig: &mut Rig) -> Canvas {
    let mut canvas = Canvas::new(W as usize, H as usize);
    rig.frame(vec![]);
    for set in &rig.texture_sets {
        let mut fake = egui::FullOutput::default();
        fake.textures_delta = set.clone();
        canvas.textures(&fake);
    }
    canvas.paint(&rig.ctx, rig.out.clone());
    canvas
}

/// The draft's new parts over the real picture: `f` paints them (and may open the app's own popups).
fn over(
    canvas: &mut Canvas,
    size: egui::Vec2,
    f: &mut dyn FnMut(&egui::Painter, &mut egui::Ui, &crate::ui::UiCtx),
) {
    let mut o = Offscreen::with_app_font();
    o.ctx.set_pixels_per_point(1.0);
    o.screen = egui::Rect::from_min_size(Pos2::ZERO, size);
    o.ctx.options_mut(|v| v.warn_on_id_clash = false);
    let mut last = None;
    for _ in 0..4 {
        let out = o.full_frame(Vec::new(), &mut |ui, cx| {
            let painter = ui.painter().clone();
            f(&painter, ui, cx);
        });
        canvas.textures(&out);
        last = Some(out);
    }
    canvas.paint(&o.ctx, last.expect("a frame"));
}

/// Where the Lead's header, clips and pill lie in the pictures (read off the real layout).
struct Spots {
    pill: egui::Rect,
    clips: egui::Rect,
}

fn spots(row_u: f32) -> Spots {
    // The master row, then the Lead's row, each `row_u` U tall (U = 32 px), under the 52 px ruler.
    let r = row_u * 32.0;
    let (top, bottom): (f32, f32) = (52.0 + r, 52.0 + 2.0 * r);
    Spots {
        pill: egui::Rect::from_min_size(pos2(70.0, top + 5.0), vec2(236.0, 30.0)),
        clips: egui::Rect::from_min_max(pos2(316.0, top + 6.0), pos2(621.0, bottom - 6.0)),
    }
}

/// The value field's look (the Wavetable Osc's `OCT 0`): dark, the name grey, the value green.
fn pill(p: &egui::Painter, r: egui::Rect, name: &str, value: &str, ring: bool) {
    let green = Color32::from_rgb(160, 215, 110);
    // Same look as the Wavetable OCT field: dark rounded field, grey label, green value.
    p.rect_filled(r, 12.0, Color32::from_rgb(26, 28, 36));
    if ring {
        p.rect_stroke(
            r,
            12.0,
            egui::Stroke::new(2.5_f32, green),
            egui::StrokeKind::Outside,
        );
    }
    // A tiny curve glyph says "automation" without a word.
    let g = egui::Rect::from_center_size(pos2(r.left() + 20.0, r.center().y), vec2(20.0, 14.0));
    let line: Vec<_> = [(0.0, 0.8), (0.35, 0.2), (0.65, 0.7), (1.0, 0.1)]
        .iter()
        .map(|(x, y)| pos2(g.left() + x * g.width(), g.top() + y * g.height()))
        .collect();
    p.add(egui::Shape::line(line, egui::Stroke::new(2.0_f32, green)));
    let f = egui::FontId::proportional(r.height() * 0.6);
    p.text(
        pos2(r.left() + 38.0, r.center().y),
        egui::Align2::LEFT_CENTER,
        name,
        f.clone(),
        Color32::from_gray(150),
    );
    p.text(
        pos2(r.right() - 14.0, r.center().y),
        egui::Align2::RIGHT_CENTER,
        value,
        f,
        green,
    );
}

/// A curve in `r` (x, y in 0..1, y up): a soft area under a bright line, with a dot per point.
fn curve(p: &egui::Painter, r: egui::Rect, pts: &[(f32, f32)], col: Color32, w: f32) {
    let at = |(x, y): (f32, f32)| pos2(r.left() + x * r.width(), r.bottom() - y * r.height());
    let line: Vec<_> = pts.iter().map(|q| at(*q)).collect();
    for pair in line.windows(2) {
        let fill = Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 40);
        p.add(egui::Shape::convex_polygon(
            vec![
                pair[0],
                pair[1],
                pos2(pair[1].x, r.bottom()),
                pos2(pair[0].x, r.bottom()),
            ],
            fill,
            egui::Stroke::NONE,
        ));
    }
    p.add(egui::Shape::line(line.clone(), egui::Stroke::new(w, col)));
    for q in line {
        p.circle_filled(q, w * 1.8, Color32::from_gray(25));
        p.circle_filled(q, w * 1.3, col);
    }
}

/// Copies `w` x `h` pixels from `src` at (`sx`, `sy`) to `dst` at (`dx`, `dy`).
fn blit(
    dst: &mut Canvas,
    src: &Canvas,
    (sx, sy): (usize, usize),
    (w, h): (usize, usize),
    (dx, dy): (usize, usize),
) {
    for row in 0..h {
        let s = ((sy + row) * src.w + sx) * 4;
        let d = ((dy + row) * dst.w + dx) * 4;
        dst.px[d..d + w * 4].copy_from_slice(&src.px[s..s + w * 4]);
    }
}

#[test]
fn the_automation_workflow_is_written_as_one_picture_on_the_real_screen() {
    let size = vec2(W, H);
    const ROW: f32 = 4.2;
    let sp = spots(ROW);
    let clips = sp.clips;
    let curve_in = |p: &egui::Painter, pts: &[(f32, f32)]| {
        // The curve over the Lead's two clips, as one line over both.
        curve(
            p,
            clips.shrink2(vec2(6.0, 34.0)),
            pts,
            Color32::from_rgb(190, 240, 130),
            2.5,
        );
    };
    // A: folded lanes, the pill in the Lead's header, the curve over its clips.
    let mut a = painted(&mut lead_rig(false, ROW));
    over(&mut a, size, &mut |p, _, _| {
        pill(p, sp.pill, "AUT", "FLT Freq", false);
        curve_in(p, &CUT);
    });
    // B: the pill held and dragged: the app's popup list at the finger, the curve of the chosen one.
    let mut b = painted(&mut lead_rig(false, ROW));
    over(&mut b, size, &mut |p, ui, cx| {
        pill(p, sp.pill, "AUT", "FLT Peak", true);
        curve_in(p, &RES);
        p.circle_filled(
            sp.pill.center() + vec2(50.0, 24.0),
            26.0,
            Color32::from_white_alpha(70),
        );
        let names = ["FLT Freq", "FLT Peak", "Overdrive", "DELAY Mix", "AMP Atk"];
        let items: Vec<_> = names
            .iter()
            .enumerate()
            .map(|(i, n)| {
                let mut item = crate::ui::popup::PopupItem::new(i as u32, 0, i, *n);
                item.current = i == 1;
                item
            })
            .collect();
        let ctx = ui.ctx().clone();
        let _ = crate::ui::popup::show(
            &ctx,
            egui::Id::new("scrub list"),
            pos2(sp.pill.center().x + 40.0, sp.pill.bottom() + 6.0),
            ctx.content_rect(),
            &items,
            cx,
        );
    });
    // C: the long tap: the lanes of the clip as rows under it (the app's real automation rows).
    let mut c = painted(&mut lead_rig(true, 3.4));
    over(&mut c, size, &mut |p, _, _| {
        let r = spots(3.4).pill;
        pill(p, r, "AUT", "FLT Freq", true);
    });
    // D: REC held: the app's popup with the recording modes over the transport bar.
    let mut d = painted(&mut lead_rig(false, ROW));
    over(&mut d, size, &mut |_, ui, cx| {
        let items: Vec<_> = ["Overdub", "Touch", "Latch", "Replace"]
            .iter()
            .enumerate()
            .map(|(i, n)| {
                let mut item = crate::ui::popup::PopupItem::new(i as u32, 0, i, *n);
                item.current = i == 0;
                item
            })
            .collect();
        let ctx = ui.ctx().clone();
        let _ = crate::ui::popup::show(
            &ctx,
            egui::Id::new("rec modes"),
            pos2(205.0, 1000.0),
            ctx.content_rect(),
            &items,
            cx,
        );
    });
    // The one big picture: A and B above, C and D below, each cropped to what matters, with a title line each.
    let (gap, title) = (24usize, 56usize);
    let (cw, w) = (W as usize, 2 * W as usize + 24);
    let (h1, h2) = (52 + 2 * (ROW * 32.0) as usize + 36, 600usize);
    let mut big = Canvas::new(w, title + h1 + gap + title + h2 + gap);
    blit(&mut big, &a, (0, 0), (cw, h1), (0, title));
    blit(&mut big, &b, (0, 0), (cw, h1), (cw + gap, title));
    let y2 = title + h1 + gap + title;
    blit(&mut big, &c, (0, 0), (cw, h2), (0, y2));
    blit(&mut big, &d, (0, 1240 - h2), (cw, h2), (cw + gap, y2));
    let bigsize = vec2(big.w as f32, big.h as f32);
    over(&mut big, bigsize, &mut |p, _, _| {
        let f = egui::FontId::proportional(24.0);
        let ink = Color32::from_gray(235);
        let at = |x: f32, y: f32, n: &str, s: &str| {
            p.circle_filled(
                pos2(x + 16.0, y + 22.0),
                16.0,
                Color32::from_rgb(70, 74, 90),
            );
            p.text(
                pos2(x + 16.0, y + 22.0),
                egui::Align2::CENTER_CENTER,
                n,
                f.clone(),
                ink,
            );
            p.text(
                pos2(x + 44.0, y + 22.0),
                egui::Align2::LEFT_CENTER,
                s,
                f.clone(),
                ink,
            );
        };
        at(8.0, 4.0, "1", "Pille im Track-Kopf, Kurve ueber dem Clip");
        at(
            (cw + gap) as f32 + 8.0,
            4.0,
            "2",
            "Pille halten und ziehen: Liste am Finger",
        );
        at(
            8.0,
            (title + h1 + gap) as f32 + 4.0,
            "3",
            "Lang halten: die Lanes des Clips als Gruppe darunter",
        );
        at(
            (cw + gap) as f32 + 8.0,
            (title + h1 + gap) as f32 + 4.0,
            "4",
            "REC lang halten: Aufnahme-Modus",
        );
    });
    println!("preview written: {}", big.save("workflow_real").display());
}
