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
        pill: egui::Rect::from_min_size(pos2(70.0, bottom - 31.0), vec2(236.0, 25.0)),
        clips: egui::Rect::from_min_max(pos2(316.0, top + 6.0), pos2(621.0, bottom - 6.0)),
    }
}

/// The value field's look (the Wavetable Osc's `OCT 0`): dark, the name grey, the value green.
fn pill(p: &egui::Painter, r: egui::Rect, name: &str, value: &str, ring: bool) {
    // Exactly the Wavetable value fields (OCT, SEM ...): the control fill, a rounded corner, the label in the
    // muted text colour on the left, the value in the lime green on the right.
    let lime = Color32::from_rgb(168, 208, 112);
    p.rect_filled(r, 7.0, Color32::from_rgb(49, 55, 59));
    if ring {
        p.rect_stroke(
            r.shrink(1.0),
            7.0,
            egui::Stroke::new(2.0_f32, lime),
            egui::StrokeKind::Inside,
        );
    }
    let f = egui::FontId::proportional(r.height() * 0.78);
    p.text(
        pos2(r.left() + 12.0, r.center().y),
        egui::Align2::LEFT_CENTER,
        name,
        f.clone(),
        Color32::from_gray(200).gamma_multiply(0.75),
    );
    p.text(
        pos2(r.right() - 12.0, r.center().y),
        egui::Align2::RIGHT_CENTER,
        value,
        f,
        lime,
    );
}

/// A curve in `r` (x, y in 0..1, y up): a plain white line with a dot per point.
fn curve(p: &egui::Painter, r: egui::Rect, pts: &[(f32, f32)], col: Color32, w: f32) {
    let at = |(x, y): (f32, f32)| pos2(r.left() + x * r.width(), r.bottom() - y * r.height());
    let line: Vec<_> = pts.iter().map(|q| at(*q)).collect();
    p.add(egui::Shape::line(line.clone(), egui::Stroke::new(w, col)));
    for q in line {
        p.circle_filled(q, w * 1.4, col);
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
        // The clip under an automation overlay is dimmed a little; its notes stay readable.
        p.rect_filled(clips, 0.0, Color32::from_black_alpha(70));
        // The curve over the Lead's two clips, as one line over both.
        curve(p, clips.shrink2(vec2(6.0, 34.0)), pts, Color32::WHITE, 2.5);
    };
    // A: folded lanes, the pill in the Lead's header, the curve over its clips.
    let mut a = painted(&mut lead_rig(false, ROW));
    over(&mut a, size, &mut |p, _, _| {
        pill(p, sp.pill, "CUT", "74", false);
        curve_in(p, &CUT);
    });
    // B: the pill held and dragged: the app's popup list at the finger, the curve of the chosen one.
    let mut b = painted(&mut lead_rig(false, ROW));
    over(&mut b, size, &mut |p, ui, cx| {
        pill(p, sp.pill, "RES", "31", true);
        curve_in(p, &RES);
        p.circle_filled(
            sp.pill.center() + vec2(40.0, 4.0),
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
            pos2(sp.clips.left() + 62.0, sp.pill.top() - 4.0),
            ctx.content_rect(),
            &items,
            cx,
        );
    });
    // C: the long tap: the lanes of the clip as rows under it (the app's real automation rows).
    let mut c = painted(&mut lead_rig(true, ROW));
    over(&mut c, size, &mut |p, _, _| {
        let r = spots(3.4).pill;
        pill(p, r, "CUT", "74", true);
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
    let (h1, h2) = (52 + 2 * (ROW * 32.0) as usize + 100, 600usize);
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

// ---------------------------------------------------------------------------------------------------------
// Track header redesign: three proposals next to the real header, folded and open.
// ---------------------------------------------------------------------------------------------------------

const HEAD_W: f32 = 316.0;
const FIELD: Color32 = Color32::from_rgb(49, 55, 59);
const LIME: Color32 = Color32::from_rgb(168, 208, 112);
const HEAD_BG: Color32 = Color32::from_rgb(54, 58, 68);
const RED: Color32 = Color32::from_rgb(247, 80, 90);
const MINT: Color32 = Color32::from_rgb(70, 240, 180);

fn rr(x: f32, y: f32, w: f32, h: f32) -> egui::Rect {
    egui::Rect::from_min_size(pos2(x, y), vec2(w, h))
}

fn txt(p: &egui::Painter, at: egui::Pos2, a: egui::Align2, s: &str, size: f32, c: Color32) {
    p.text(at, a, s, egui::FontId::proportional(size), c);
}

/// A value field in the Wavetable style: label grey on the left, value lime on the right.
fn field(p: &egui::Painter, r: egui::Rect, label: &str, value: &str, fill: Option<(f32, Color32)>) {
    p.rect_filled(r, 8.0, FIELD);
    if let Some((amount, c)) = fill {
        let f = egui::Rect::from_min_size(r.min, vec2(r.width() * amount, r.height()));
        p.rect_filled(f, 8.0, c.gamma_multiply(0.45));
    }
    let s = r.height() * 0.55;
    txt(
        p,
        pos2(r.left() + 10.0, r.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        s,
        Color32::from_gray(200).gamma_multiply(0.75),
    );
    txt(
        p,
        pos2(r.right() - 10.0, r.center().y),
        egui::Align2::RIGHT_CENTER,
        value,
        s,
        LIME,
    );
}

fn chip(p: &egui::Painter, r: egui::Rect, label: &str, on: bool, c: Color32) {
    p.rect_filled(r, 8.0, if on { c } else { FIELD });
    txt(
        p,
        r.center(),
        egui::Align2::CENTER_CENTER,
        label,
        r.height() * 0.55,
        if on {
            Color32::from_gray(25)
        } else {
            Color32::from_gray(200).gamma_multiply(0.8)
        },
    );
}

/// A ring knob with its value inside.
fn knob(p: &egui::Painter, c: egui::Pos2, d: f32, v: f32, col: Color32, label: &str) {
    let rad = d / 2.0 - 3.0;
    let arc = |from: f32, to: f32| -> Vec<egui::Pos2> {
        (0..=24)
            .map(|i| {
                let a = (135.0 + (from + (to - from) * i as f32 / 24.0) * 270.0).to_radians();
                pos2(c.x + rad * a.cos(), c.y + rad * a.sin())
            })
            .collect()
    };
    p.add(egui::Shape::line(
        arc(0.0, 1.0),
        egui::Stroke::new(3.5_f32, Color32::from_gray(80)),
    ));
    p.add(egui::Shape::line(
        arc(0.0, v),
        egui::Stroke::new(3.5_f32, col),
    ));
    txt(p, c, egui::Align2::CENTER_CENTER, label, d * 0.26, col);
}

fn glyph(p: &egui::Painter, r: egui::Rect) {
    // The piano-keys icon of the track tab, drawn simply.
    let g = egui::Rect::from_center_size(r.center(), vec2(18.0, 14.0));
    p.rect_filled(g, 2.0, Color32::from_gray(25));
    for i in 1..4 {
        p.line_segment(
            [
                pos2(g.left() + i as f32 * 4.5, g.top()),
                pos2(g.left() + i as f32 * 4.5, g.bottom()),
            ],
            egui::Stroke::new(1.0_f32, Color32::from_gray(150)),
        );
    }
}

/// Variant A: tab on the left, name and chips on top, two small knobs, the pill on the bottom.
fn head_a(p: &egui::Painter, o: egui::Pos2, h: f32, open: bool, name: &str, col: Color32) {
    p.rect_filled(rr(o.x, o.y, HEAD_W, h), 0.0, HEAD_BG);
    p.rect_filled(rr(o.x, o.y, 44.0, h), 0.0, col);
    glyph(p, rr(o.x, o.y + 6.0, 44.0, 28.0));
    txt(
        p,
        pos2(o.x + 54.0, o.y + 22.0),
        egui::Align2::LEFT_CENTER,
        name,
        18.0,
        col,
    );
    chip(p, rr(o.x + 214.0, o.y + 8.0, 40.0, 28.0), "M", false, col);
    chip(p, rr(o.x + 262.0, o.y + 8.0, 44.0, 28.0), "S", false, col);
    if open {
        knob(p, pos2(o.x + 100.0, o.y + 68.0), 52.0, 0.5, col, "C");
        knob(p, pos2(o.x + 190.0, o.y + 68.0), 52.0, 0.8, col, "0 dB");
        field(
            p,
            rr(o.x + 54.0, o.y + h - 34.0, 252.0, 28.0),
            "CUT",
            "74",
            None,
        );
    } else {
        p.rect_filled(
            rr(o.x + 54.0, o.y + h - 14.0, 252.0, 6.0),
            3.0,
            Color32::from_gray(75),
        );
        p.rect_filled(rr(o.x + 54.0, o.y + h - 14.0, 200.0, 6.0), 3.0, col);
    }
}

/// Variant B: value bars instead of knobs (big touch targets, readable numbers), the pill under them.
fn head_b(p: &egui::Painter, o: egui::Pos2, h: f32, open: bool, name: &str, col: Color32) {
    p.rect_filled(rr(o.x, o.y, HEAD_W, h), 0.0, HEAD_BG);
    p.rect_filled(rr(o.x, o.y, 6.0, h), 0.0, col);
    glyph(p, rr(o.x + 8.0, o.y + 6.0, 36.0, 28.0));
    p.rect_filled(
        rr(o.x + 8.0, o.y + 6.0, 36.0, 28.0),
        6.0,
        col.gamma_multiply(0.0),
    );
    txt(
        p,
        pos2(o.x + 52.0, o.y + 22.0),
        egui::Align2::LEFT_CENTER,
        name,
        18.0,
        col,
    );
    chip(p, rr(o.x + 214.0, o.y + 8.0, 40.0, 28.0), "M", false, col);
    chip(p, rr(o.x + 262.0, o.y + 8.0, 44.0, 28.0), "S", false, col);
    if open {
        field(
            p,
            rr(o.x + 14.0, o.y + 42.0, 292.0, 26.0),
            "VOL",
            "0.0 dB",
            Some((0.8, col)),
        );
        field(
            p,
            rr(o.x + 14.0, o.y + 72.0, 292.0, 26.0),
            "PAN",
            "C",
            Some((0.5, col)),
        );
        field(
            p,
            rr(o.x + 14.0, o.y + 102.0, 292.0, 26.0),
            "CUT",
            "74",
            None,
        );
    } else {
        field(
            p,
            rr(o.x + 14.0, o.y + 36.0, 292.0, 24.0),
            "VOL",
            "0.0 dB",
            Some((0.8, col)),
        );
    }
}

/// Variant C: a coloured strip with name and chips, a body with one big knob and two stacked fields.
fn head_c(p: &egui::Painter, o: egui::Pos2, h: f32, open: bool, name: &str, col: Color32) {
    p.rect_filled(rr(o.x, o.y, HEAD_W, h), 0.0, HEAD_BG);
    p.rect_filled(rr(o.x, o.y, HEAD_W, 32.0), 0.0, col);
    glyph(p, rr(o.x + 4.0, o.y + 2.0, 36.0, 28.0));
    txt(
        p,
        pos2(o.x + 46.0, o.y + 16.0),
        egui::Align2::LEFT_CENTER,
        name,
        18.0,
        Color32::from_gray(25),
    );
    chip(p, rr(o.x + 214.0, o.y + 3.0, 40.0, 26.0), "M", false, col);
    chip(p, rr(o.x + 262.0, o.y + 3.0, 44.0, 26.0), "S", false, col);
    if open {
        knob(p, pos2(o.x + 58.0, o.y + 80.0), 76.0, 0.8, col, "0 dB");
        field(
            p,
            rr(o.x + 112.0, o.y + 42.0, 194.0, 28.0),
            "PAN",
            "C",
            None,
        );
        field(
            p,
            rr(o.x + 112.0, o.y + 76.0, 194.0, 28.0),
            "CUT",
            "74",
            None,
        );
        p.rect_filled(
            rr(o.x + 112.0, o.y + 110.0, 194.0, 6.0),
            3.0,
            Color32::from_gray(75),
        );
    } else {
        field(
            p,
            rr(o.x + 8.0, o.y + 36.0, 140.0, 24.0),
            "VOL",
            "0 dB",
            Some((0.8, col)),
        );
        field(
            p,
            rr(o.x + 156.0, o.y + 36.0, 152.0, 24.0),
            "CUT",
            "74",
            None,
        );
    }
}

#[test]
fn the_track_header_redesigns_are_written_as_one_picture() {
    let (cw, gap, title) = (HEAD_W as usize, 24usize, 56usize);
    let (hf, ho) = (64usize, 134usize);
    let rows = 2usize;
    let col_h = rows * hf + 40 + rows * ho;
    let mut big = Canvas::new(4 * cw + 3 * gap, title + col_h + 16);
    // The real header today, folded and open (Lead, Bass).
    for (open, rig_u, y) in [(false, 2.0, title), (true, 4.2, title + rows * hf + 40)] {
        let mut rig = song_rig(rig_u);
        let c = painted(&mut rig);
        let r = (rig_u * 32.0) as usize;
        blit(&mut big, &c, (0, 52 + r), (cw, rows * r), (0, y));
        let _ = open;
    }
    let size = vec2(big.w as f32, big.h as f32);
    over(&mut big, size, &mut |p, _, _| {
        let heads: [(
            &str,
            fn(&egui::Painter, egui::Pos2, f32, bool, &str, Color32),
        ); 3] = [("A", head_a), ("B", head_b), ("C", head_c)];
        let titles = [
            "Heute",
            "A  Tab links, kleine Knobs, Pille unten",
            "B  Wertebalken statt Knobs",
            "C  Farbstreifen, ein grosser Knob",
        ];
        for (i, t) in titles.iter().enumerate() {
            txt(
                p,
                pos2((i * (cw + gap)) as f32 + 6.0, 28.0),
                egui::Align2::LEFT_CENTER,
                t,
                22.0,
                Color32::from_gray(235),
            );
        }
        for (i, (_, f)) in heads.iter().enumerate() {
            let x = ((i + 1) * (cw + gap)) as f32;
            for (r, (name, col)) in [("Lead", RED), ("Bass", MINT)].iter().enumerate() {
                f(
                    p,
                    pos2(x, (title + r * hf) as f32),
                    hf as f32,
                    false,
                    name,
                    *col,
                );
                f(
                    p,
                    pos2(x, (title + rows * hf + 40 + r * ho) as f32),
                    ho as f32,
                    true,
                    name,
                    *col,
                );
            }
        }
    });
    println!("preview written: {}", big.save("header_redesign").display());
}

/// Variant C, second round: the pan knob small on the far left, the volume as a bordered bar slider and the
/// scrubber pill under it. `w` is the header's width; when it gets narrow the labels go first, then the name is cut.
fn head_c2(p: &egui::Painter, o: egui::Pos2, w: f32, h: f32, open: bool, name: &str, col: Color32) {
    let narrow = w < 200.0;
    let mid = w < 260.0;
    p.rect_filled(rr(o.x, o.y, w, h), 0.0, HEAD_BG);
    p.rect_filled(rr(o.x, o.y, w, 32.0), 0.0, col);
    let chip_w = if narrow { 30.0 } else { 40.0 };
    let chips = 2.0 * chip_w + 14.0;
    let icon = if narrow { 0.0 } else { 40.0 };
    if !narrow {
        glyph(p, rr(o.x + 4.0, o.y + 2.0, 36.0, 28.0));
    }
    let room = w - icon - chips - 14.0;
    let max = (room / 10.0).floor() as usize;
    let shown = if name.chars().count() > max {
        format!(
            "{}…",
            name.chars().take(max.saturating_sub(1)).collect::<String>()
        )
    } else {
        name.to_string()
    };
    txt(
        p,
        pos2(o.x + icon + 6.0, o.y + 16.0),
        egui::Align2::LEFT_CENTER,
        &shown,
        18.0,
        Color32::from_gray(25),
    );
    chip(
        p,
        rr(o.x + w - 2.0 * chip_w - 14.0, o.y + 3.0, chip_w, 26.0),
        "M",
        false,
        col,
    );
    chip(
        p,
        rr(o.x + w - chip_w - 6.0, o.y + 3.0, chip_w, 26.0),
        "S",
        false,
        col,
    );
    let lab = |s: &'static str| if mid { "" } else { s };
    // The volume bar: a light border in the track colour, the fill shows the level.
    let bar = |p: &egui::Painter, r: egui::Rect, label: &str, value: &str, amount: f32| {
        p.rect_filled(r, 8.0, FIELD);
        p.rect_filled(
            egui::Rect::from_min_size(r.min, vec2(r.width() * amount, r.height())),
            8.0,
            col.gamma_multiply(0.45),
        );
        p.rect_stroke(
            r,
            8.0,
            egui::Stroke::new(1.5_f32, col.gamma_multiply(0.7)),
            egui::StrokeKind::Inside,
        );
        let s = r.height() * 0.55;
        txt(
            p,
            pos2(r.left() + 10.0, r.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            s,
            Color32::from_gray(210),
        );
        txt(
            p,
            pos2(r.right() - 10.0, r.center().y),
            egui::Align2::RIGHT_CENTER,
            value,
            s,
            LIME,
        );
    };
    if open {
        let kd = if narrow { 40.0 } else { 48.0 };
        knob(
            p,
            pos2(o.x + 8.0 + kd / 2.0, o.y + 32.0 + (h - 32.0) / 2.0),
            kd,
            0.5,
            col,
            "C",
        );
        let x = o.x + kd + 16.0;
        let fw = w - kd - 24.0;
        bar(p, rr(x, o.y + 42.0, fw, 28.0), lab("VOL"), "0.0 dB", 0.8);
        field(p, rr(x, o.y + 76.0, fw, 28.0), lab("CUT"), "74", None);
    } else {
        let half = (w - 24.0) / 2.0;
        bar(
            p,
            rr(o.x + 8.0, o.y + 36.0, half, 24.0),
            lab("VOL"),
            "0 dB",
            0.8,
        );
        field(
            p,
            rr(o.x + 16.0 + half, o.y + 36.0, half, 24.0),
            lab("CUT"),
            "74",
            None,
        );
    }
}

#[test]
fn the_track_header_variant_c_is_written_with_narrow_widths() {
    let widths = [316.0_f32, 232.0, 168.0];
    let (gap, title, hf, ho) = (28usize, 56usize, 64usize, 112usize);
    let total_w = widths.iter().map(|w| *w as usize).sum::<usize>() + 2 * gap;
    let col_h = 2 * hf + 44 + 2 * ho;
    let mut big = Canvas::new(total_w, title + col_h + 16);
    let size = vec2(big.w as f32, big.h as f32);
    over(&mut big, size, &mut |p, _, _| {
        let mut x = 0.0_f32;
        for (i, w) in widths.iter().enumerate() {
            let t = ["Breit (heute)", "Mittel", "Schmal"][i];
            txt(
                p,
                pos2(x + 6.0, 28.0),
                egui::Align2::LEFT_CENTER,
                &format!("{t}  {w:.0} px"),
                22.0,
                Color32::from_gray(235),
            );
            for (r, (name, col)) in [("Lead", RED), ("Bass", MINT)].iter().enumerate() {
                head_c2(
                    p,
                    pos2(x, (title + r * hf) as f32),
                    *w,
                    hf as f32,
                    false,
                    name,
                    *col,
                );
                head_c2(
                    p,
                    pos2(x, (title + 2 * hf + 44 + r * ho) as f32),
                    *w,
                    ho as f32,
                    true,
                    name,
                    *col,
                );
            }
            x += *w + gap as f32;
        }
    });
    println!("preview written: {}", big.save("header_c_narrow").display());
}

/// Cuts `s` to what fits `room` px at about `px` per character, with an ellipsis.
fn fit(s: &str, room: f32, px: f32) -> String {
    let max = (room / px).floor().max(1.0) as usize;
    if s.chars().count() > max {
        format!(
            "{}…",
            s.chars().take(max.saturating_sub(1)).collect::<String>()
        )
    } else {
        s.to_string()
    }
}

/// Variant C, third round: pan is always there (a small knob on the left), the volume is the biggest control, the
/// scrubber is a slim grey field with only "module · parameter" (abbreviated, cut with an ellipsis if still too long).
fn head_c3(
    p: &egui::Painter,
    o: egui::Pos2,
    w: f32,
    open: bool,
    name: &str,
    target: &str,
    col: Color32,
) -> f32 {
    let narrow = w < 200.0;
    let h = if open { 100.0 } else { 66.0 };
    p.rect_filled(rr(o.x, o.y, w, h), 0.0, HEAD_BG);
    p.rect_filled(rr(o.x, o.y, w, 30.0), 0.0, col);
    let chip_w = if narrow { 30.0 } else { 40.0 };
    let icon = if narrow { 0.0 } else { 38.0 };
    if !narrow {
        glyph(p, rr(o.x + 3.0, o.y + 1.0, 36.0, 28.0));
    }
    let room = w - icon - 2.0 * chip_w - 24.0;
    txt(
        p,
        pos2(o.x + icon + 6.0, o.y + 15.0),
        egui::Align2::LEFT_CENTER,
        &fit(name, room, 10.0),
        18.0,
        Color32::from_gray(25),
    );
    chip(
        p,
        rr(o.x + w - 2.0 * chip_w - 14.0, o.y + 2.0, chip_w, 26.0),
        "M",
        false,
        col,
    );
    chip(
        p,
        rr(o.x + w - chip_w - 6.0, o.y + 2.0, chip_w, 26.0),
        "S",
        false,
        col,
    );
    let vol = |p: &egui::Painter, r: egui::Rect| {
        p.rect_filled(r, 9.0, FIELD);
        p.rect_filled(
            egui::Rect::from_min_size(r.min, vec2(r.width() * 0.8, r.height())),
            9.0,
            col.gamma_multiply(0.45),
        );
        p.rect_stroke(
            r,
            9.0,
            egui::Stroke::new(1.5_f32, col.gamma_multiply(0.7)),
            egui::StrokeKind::Inside,
        );
        txt(
            p,
            pos2(r.right() - 10.0, r.center().y),
            egui::Align2::RIGHT_CENTER,
            "0.0 dB",
            r.height() * 0.5,
            LIME,
        );
    };
    let scrub = |p: &egui::Painter, r: egui::Rect| {
        p.rect_filled(r, 7.0, FIELD);
        txt(
            p,
            pos2(r.left() + 9.0, r.center().y),
            egui::Align2::LEFT_CENTER,
            &fit(target, r.width() - 14.0, 8.0),
            13.0,
            Color32::from_gray(200).gamma_multiply(0.7),
        );
    };
    let kd = if open { 38.0 } else { 30.0 };
    knob(
        p,
        pos2(
            o.x + 8.0 + kd / 2.0,
            o.y + 30.0 + if open { 24.0 } else { 18.0 },
        ),
        kd,
        0.5,
        col,
        "",
    );
    let x = o.x + kd + 14.0;
    let fw = w - kd - 22.0;
    if open {
        vol(p, rr(x, o.y + 38.0, fw, 32.0));
        scrub(p, rr(o.x + 8.0, o.y + 74.0, w - 16.0, 20.0));
    } else {
        let vw = fw * 0.58;
        vol(p, rr(x, o.y + 36.0, vw, 26.0));
        scrub(p, rr(x + vw + 6.0, o.y + 36.0, fw - vw - 6.0, 26.0));
    }
    h
}

#[test]
fn the_track_header_variant_c_third_round_is_written() {
    let widths = [316.0_f32, 232.0, 168.0];
    let (gap, title) = (28usize, 56usize);
    let total_w = widths.iter().map(|w| *w as usize).sum::<usize>() + 2 * gap;
    let mut big = Canvas::new(total_w, title + 2 * 66 + 44 + 2 * 100 + 16);
    let size = vec2(big.w as f32, big.h as f32);
    over(&mut big, size, &mut |p, _, _| {
        let mut x = 0.0_f32;
        for (i, w) in widths.iter().enumerate() {
            let t = ["Breit", "Mittel", "Schmal"][i];
            txt(
                p,
                pos2(x + 6.0, 28.0),
                egui::Align2::LEFT_CENTER,
                &format!("{t}  {w:.0} px"),
                22.0,
                Color32::from_gray(235),
            );
            let rows = [
                ("Lead", "MINI · CUT", RED),
                ("Bass", "TRANSISTOR · RESONANCE", MINT),
            ];
            for (r, (name, target, col)) in rows.iter().enumerate() {
                head_c3(
                    p,
                    pos2(x, (title + r * 66) as f32),
                    *w,
                    false,
                    name,
                    target,
                    *col,
                );
                head_c3(
                    p,
                    pos2(x, (title + 2 * 66 + 44 + r * 100) as f32),
                    *w,
                    true,
                    name,
                    target,
                    *col,
                );
            }
            x += *w + gap as f32;
        }
    });
    println!("preview written: {}", big.save("header_c3").display());
}

/// Fully folded header (64 px, the smallest row), three proposals. Pan never disappears; the volume is the biggest.
fn fold_k(
    k: usize,
    p: &egui::Painter,
    o: egui::Pos2,
    w: f32,
    name: &str,
    target: &str,
    col: Color32,
    auto: bool,
) {
    let h = 64.0;
    let narrow = w < 200.0;
    p.rect_filled(rr(o.x, o.y, w, h), 0.0, HEAD_BG);
    let bar = |p: &egui::Painter, r: egui::Rect, label: &str| {
        p.rect_filled(r, 9.0, FIELD);
        p.rect_filled(
            egui::Rect::from_min_size(r.min, vec2(r.width() * 0.8, r.height())),
            9.0,
            col.gamma_multiply(0.45),
        );
        p.rect_stroke(
            r,
            9.0,
            egui::Stroke::new(1.5_f32, col.gamma_multiply(0.7)),
            egui::StrokeKind::Inside,
        );
        if !label.is_empty() {
            txt(
                p,
                pos2(r.left() + 10.0, r.center().y),
                egui::Align2::LEFT_CENTER,
                label,
                r.height() * 0.5,
                Color32::from_gray(225),
            );
        }
        txt(
            p,
            pos2(r.right() - 10.0, r.center().y),
            egui::Align2::RIGHT_CENTER,
            "0.0 dB",
            r.height() * 0.46,
            LIME,
        );
    };
    let scrub = |p: &egui::Painter, r: egui::Rect| {
        p.rect_filled(r, 7.0, FIELD);
        txt(
            p,
            pos2(r.left() + 8.0, r.center().y),
            egui::Align2::LEFT_CENTER,
            &fit(target, r.width() - 12.0, 7.5),
            12.0,
            Color32::from_gray(200).gamma_multiply(0.7),
        );
    };
    let ms = |p: &egui::Painter, x: f32, y: f32, cw: f32, ch: f32, stacked: bool| {
        if stacked {
            chip(p, rr(x, y + 4.0, cw, ch), "M", false, col);
            chip(p, rr(x, y + 4.0 + ch + 4.0, cw, ch), "S", false, col);
        } else {
            chip(p, rr(x, y, cw, ch), "M", false, col);
            chip(p, rr(x + cw + 6.0, y, cw, ch), "S", false, col);
        }
    };
    match k {
        // K1: thin colour stripe; name and chips on top; pan, volume and the scrubber below.
        1 => {
            p.rect_filled(rr(o.x, o.y, 6.0, h), 0.0, col);
            txt(
                p,
                pos2(o.x + 16.0, o.y + 17.0),
                egui::Align2::LEFT_CENTER,
                &fit(name, w - 110.0, 10.0),
                18.0,
                col,
            );
            ms(p, o.x + w - 92.0, o.y + 4.0, 40.0, 26.0, false);
            knob(p, pos2(o.x + 28.0, o.y + 47.0), 26.0, 0.5, col, "");
            let x = o.x + 46.0;
            let rest = w - 54.0;
            if narrow {
                bar(p, rr(x, o.y + 34.0, rest, 24.0), "");
            } else {
                let vw = rest * 0.58;
                bar(p, rr(x, o.y + 34.0, vw, 24.0), "");
                scrub(p, rr(x + vw + 6.0, o.y + 34.0, rest - vw - 6.0, 24.0));
            }
        }
        // K2: colour tab with the icon; name and chips on top; pan and a wide volume bar below.
        2 => {
            p.rect_filled(rr(o.x, o.y, 44.0, h), 0.0, col);
            glyph(p, rr(o.x, o.y + 18.0, 44.0, 28.0));
            txt(
                p,
                pos2(o.x + 54.0, o.y + 17.0),
                egui::Align2::LEFT_CENTER,
                &fit(name, w - 150.0, 10.0),
                18.0,
                col,
            );
            if auto {
                p.circle_filled(pos2(o.x + w - 100.0, o.y + 17.0), 4.0, LIME);
            }
            ms(p, o.x + w - 92.0, o.y + 4.0, 40.0, 26.0, false);
            knob(p, pos2(o.x + 66.0, o.y + 47.0), 26.0, 0.5, col, "");
            bar(p, rr(o.x + 86.0, o.y + 34.0, w - 94.0, 24.0), "");
        }
        // K3: everything in one band: pan, a tall volume bar that carries the name, M and S stacked on the right.
        _ => {
            p.rect_filled(rr(o.x, o.y, 6.0, h), 0.0, col);
            knob(p, pos2(o.x + 30.0, o.y + 32.0), 34.0, 0.5, col, "");
            let right = if narrow { 40.0 } else { 46.0 };
            bar(
                p,
                rr(o.x + 52.0, o.y + 10.0, w - 52.0 - right - 14.0, 44.0),
                &fit(name, w - 190.0, 10.0),
            );
            ms(p, o.x + w - right - 6.0, o.y + 2.0, right, 26.0, true);
            if auto {
                p.circle_filled(pos2(o.x + w - right - 14.0 - 6.0, o.y + 10.0), 3.5, LIME);
            }
            let _ = scrub;
        }
    }
}

#[test]
fn the_fully_folded_track_header_is_written_as_three_proposals() {
    let widths = [316.0_f32, 168.0];
    let (gap, title) = (28usize, 56usize);
    let total_w = (3 * 316 + 3 * 168) / 1 + 5 * gap;
    let mut big = Canvas::new(total_w / 1, title + 2 * 64 + 16);
    let size = vec2(big.w as f32, big.h as f32);
    over(&mut big, size, &mut |p, _, _| {
        let mut x = 0.0_f32;
        let names = [
            "K1  Streifen, zwei Zeilen",
            "K2  Farbtab, Pan + Lautstaerke",
            "K3  Ein Band: Name im Balken",
        ];
        for k in 1..=3usize {
            for w in widths {
                if w > 200.0 {
                    txt(
                        p,
                        pos2(x + 6.0, 28.0),
                        egui::Align2::LEFT_CENTER,
                        names[k - 1],
                        20.0,
                        Color32::from_gray(235),
                    );
                }
                let rows = [
                    ("Lead", "MINI · CUT", RED, true),
                    ("Bass", "TRANSISTOR · RES", MINT, false),
                ];
                for (r, (name, target, col, auto)) in rows.iter().enumerate() {
                    fold_k(
                        k,
                        p,
                        pos2(x, (title + r * 64) as f32),
                        w,
                        name,
                        target,
                        *col,
                        *auto,
                    );
                }
                x += w + gap as f32;
            }
        }
    });
    println!("preview written: {}", big.save("header_fold").display());
}

/// A rounded popup list in the app's colours: rows of text, the active one lifted and in lime.
fn rounded_list(
    p: &egui::Painter,
    at: egui::Pos2,
    w: f32,
    items: &[&str],
    active: usize,
) -> egui::Rect {
    let row = 38.0;
    let r = rr(at.x, at.y, w, items.len() as f32 * row + 12.0);
    p.rect_filled(
        r.translate(vec2(0.0, 3.0)),
        14.0,
        Color32::from_black_alpha(70),
    );
    p.rect_filled(r, 14.0, Color32::from_rgb(40, 45, 52));
    for (i, s) in items.iter().enumerate() {
        let y = r.top() + 6.0 + i as f32 * row;
        if i == active {
            p.rect_filled(rr(r.left() + 6.0, y, w - 12.0, row), 9.0, FIELD);
        }
        txt(
            p,
            pos2(r.left() + 18.0, y + row / 2.0),
            egui::Align2::LEFT_CENTER,
            s,
            17.0,
            if i == active {
                LIME
            } else {
                Color32::from_gray(215)
            },
        );
    }
    r
}

/// The new track header (variant C) drawn over a real row of height `h`.
fn new_head(p: &egui::Painter, top: f32, h: f32, name: &str, target: &str, col: Color32) {
    let _ = h;
    head_d(p, pos2(0.0, top), HEAD_W, true, name, target, col);
}

#[test]
fn the_timeline_is_written_as_one_picture() {
    let size = vec2(W, H);
    const ROW: f32 = 4.2;
    let sp = spots(ROW);
    let clips = sp.clips;
    let (lead_top, row_h) = (52.0 + ROW * 32.0, ROW * 32.0);
    let scrub_y = lead_top + 74.0 + 10.0;
    // The automation lives INSIDE each clip: the clip is muted (dark, little colour; the notes stay readable
    // through it), a thin light frame marks the clip's inside, and the curve is drawn within that frame.
    let halves = [
        egui::Rect::from_min_max(clips.min, pos2(clips.min.x + 150.0, clips.max.y)),
        egui::Rect::from_min_max(pos2(clips.min.x + 152.0, clips.min.y), clips.max),
    ];
    let dim = |p: &egui::Painter| {
        for c in halves {
            p.rect_filled(c, 0.0, Color32::from_black_alpha(75));
        }
    };
    let line = |p: &egui::Painter, pts: &[(f32, f32)]| {
        for c in halves {
            curve(p, c.shrink2(vec2(14.0, 30.0)), pts, Color32::WHITE, 2.0);
        }
    };
    // 1: the selected lane over the clip: the clip dimmed, the notes readable, one white curve.
    let mut a = painted(&mut lead_rig(false, ROW));
    over(&mut a, size, &mut |p, _, _| {
        new_head(p, lead_top, row_h, "Lead", "MINI · CUT", RED);
        dim(p);
        line(p, &CUT);
    });
    // 2: the scrubber dragged: a rounded list rising out of it over the timeline, the curve follows.
    let mut b = painted(&mut lead_rig(false, ROW));
    over(&mut b, size, &mut |p, _, _| {
        new_head(p, lead_top, row_h, "Lead", "MINI · RES", RED);
        dim(p);
        line(p, &RES);
        let names = [
            "MINI · CUT",
            "MINI · RES",
            "MINI · DRV",
            "DLY · MIX",
            "AMP · ATK",
        ];
        let h = names.len() as f32 * 38.0 + 12.0;
        rounded_list(
            p,
            pos2(clips.left() + 10.0, scrub_y - h + 8.0),
            190.0,
            &names,
            1,
        );
        p.circle_filled(pos2(150.0, scrub_y), 24.0, Color32::from_white_alpha(60));
    });
    // 3: a long tap: all lanes of the clip as rows under it, the chosen one is the one over the clip.
    let mut c = painted(&mut lead_rig(true, ROW));
    over(&mut c, size, &mut |p, _, _| {
        let top = 52.0 + ROW * 32.0;
        new_head(p, top, ROW * 32.0, "Lead", "MINI · CUT", RED);
        // The automation clips: dark, with a lighter curve and a soft area under it, unlike the MIDI clips.
        let rowh = ROW * 32.0;
        let light = Color32::from_rgb(255, 175, 180);
        for (i, pts) in [&CUT[..], &RES[..], &DRV[..]].iter().enumerate() {
            let y = top + rowh * (i + 1) as f32;
            let r = egui::Rect::from_min_max(
                pos2(clips.left(), y + 2.0),
                pos2(clips.right(), y + rowh - 2.0),
            );
            p.rect_filled(r, 0.0, Color32::from_rgb(36, 33, 40));
            let inner = r.shrink2(vec2(6.0, 14.0));
            let at = |(x, v): (f32, f32)| {
                pos2(
                    inner.left() + x * inner.width(),
                    inner.bottom() - v * inner.height(),
                )
            };
            let line: Vec<_> = pts.iter().map(|q| at(*q)).collect();
            for pair in line.windows(2) {
                p.add(egui::Shape::convex_polygon(
                    vec![
                        pair[0],
                        pair[1],
                        pos2(pair[1].x, inner.bottom()),
                        pos2(pair[0].x, inner.bottom()),
                    ],
                    RED.gamma_multiply(0.35),
                    egui::Stroke::NONE,
                ));
            }
            p.add(egui::Shape::line(line, egui::Stroke::new(2.0_f32, light)));
        }
    });
    // 4: REC held: the modes in a rounded list above the REC button.
    let mut d = painted(&mut lead_rig(false, ROW));
    over(&mut d, size, &mut |p, _, _| {
        let h = 2.0 * 38.0 + 12.0;
        let r = rounded_list(p, pos2(130.0, 1075.0 - h), 250.0, &["Touch", "Latch"], 0);
        for (i, sub) in [
            "schreibt nur beim Anfassen",
            "haelt den Wert nach dem Loslassen",
        ]
        .iter()
        .enumerate()
        {
            txt(
                p,
                pos2(
                    r.left() + 82.0 + if i == 1 { 10.0 } else { 0.0 },
                    r.top() + 6.0 + 19.0 + i as f32 * 38.0,
                ),
                egui::Align2::LEFT_CENTER,
                sub,
                11.0,
                Color32::from_gray(200).gamma_multiply(0.55),
            );
        }
    });
    let (gap, title) = (24usize, 56usize);
    let (cw, w) = (W as usize, 2 * W as usize + 24);
    let (h1, h2) = (52 + 2 * (ROW * 32.0) as usize + 100, 600usize);
    let mut big = Canvas::new(w, title + h1 + gap + title + h2 + gap);
    blit(&mut big, &a, (0, 0), (cw, h1), (0, title));
    blit(&mut big, &b, (0, 0), (cw, h1), (cw + gap, title));
    let y2 = title + h1 + gap + title;
    blit(&mut big, &c, (0, 0), (cw, h2), (0, y2));
    blit(&mut big, &d, (0, 1240 - h2), (cw, h2), (cw + gap, y2));
    let bigsize = vec2(big.w as f32, big.h as f32);
    over(&mut big, bigsize, &mut |p, _, _| {
        let t = |x: f32, y: f32, s: &str| {
            txt(
                p,
                pos2(x, y + 22.0),
                egui::Align2::LEFT_CENTER,
                s,
                22.0,
                Color32::from_gray(235),
            )
        };
        t(
            8.0,
            4.0,
            "1  Gewaehlte Lane ueber dem Clip, Clip abgedunkelt",
        );
        t(
            (cw + gap) as f32 + 8.0,
            4.0,
            "2  Scrubber ziehen: runde Liste, Kurve folgt",
        );
        t(
            8.0,
            (title + h1 + gap) as f32 + 4.0,
            "3  Lang halten: alle Lanes des Clips darunter",
        );
        t(
            (cw + gap) as f32 + 8.0,
            (title + h1 + gap) as f32 + 4.0,
            "4  REC lang halten: Aufnahme-Modus",
        );
    });
    println!("preview written: {}", big.save("timeline").display());
}

/// Header, round four: the original layout, smaller knobs. Mute and Solo stacked on the far left, the colour tab with
/// the name, the biggest knob is the volume, on the far right the pan knob over the slim scrubber. Knob captions in the
/// grey capitals of the value fields (VOL, PAN).
fn head_d(
    p: &egui::Painter,
    o: egui::Pos2,
    w: f32,
    open: bool,
    name: &str,
    target: &str,
    col: Color32,
) -> f32 {
    let narrow = w < 240.0;
    let h = if open { 134.0 } else { 64.0 };
    p.rect_filled(rr(o.x, o.y, w, h), 0.0, HEAD_BG);
    let (cw, ch) = (
        if narrow { 30.0 } else { 34.0 },
        if open { 34.0 } else { 26.0 },
    );
    // The colour tab on the far left, then Mute over Solo on its inner side.
    let tab_x = o.x;
    let tab_w = (w * 0.17).clamp(40.0, 62.0);
    p.rect_filled(rr(tab_x, o.y, tab_w, h), 0.0, col);
    txt(
        p,
        pos2(tab_x + 5.0, o.y + 13.0),
        egui::Align2::LEFT_CENTER,
        &fit(name, tab_w - 6.0, 9.5),
        16.0,
        Color32::from_gray(25),
    );
    if open {
        glyph(p, rr(tab_x, o.y + h - 46.0, tab_w, 34.0));
    }
    let ms_x = tab_x + tab_w + 5.0;
    let (my, sy) = if open {
        (o.y + h / 2.0 - ch - 4.0, o.y + h / 2.0 + 4.0)
    } else {
        (o.y + 4.0, o.y + 34.0)
    };
    chip(p, rr(ms_x, my, cw, ch), "M", false, col);
    chip(p, rr(ms_x, sy, cw, ch), "S", false, col);
    let right = (w * 0.3).clamp(76.0, 104.0);
    let rx = o.x + w - right - 6.0;
    let cap = |p: &egui::Painter, x: f32, y: f32, s: &str| {
        txt(
            p,
            pos2(x, y),
            egui::Align2::CENTER_CENTER,
            s,
            12.0,
            Color32::from_gray(200).gamma_multiply(0.75),
        );
    };
    // The volume knob: the biggest.
    let vx0 = ms_x + cw + 4.0;
    let vcx = (vx0 + rx) / 2.0;
    let vd = if open {
        (rx - vx0 - 8.0).clamp(30.0, 96.0)
    } else {
        50.0
    };
    if open {
        cap(p, vcx, o.y + 14.0, "VOL");
    }
    knob(
        p,
        pos2(vcx, o.y + if open { 26.0 + vd / 2.0 } else { h / 2.0 }),
        vd,
        0.8,
        col,
        if open { "0.0 dB" } else { "" },
    );
    // Pan over the scrubber, on the far right.
    let rcx = rx + right / 2.0;
    if open {
        cap(p, rcx, o.y + 14.0, "PAN");
        knob(p, pos2(rcx, o.y + 24.0 + 25.0), 50.0, 0.5, col, "C");
    } else {
        knob(p, pos2(rcx, o.y + 13.0), 22.0, 0.5, col, "");
    }
    // The scrubber: two lines, the module on top and the parameter under it (both cut with an ellipsis).
    let sh = if open { 40.0 } else { 28.0 };
    let sr = rr(rx, o.y + h - sh - if open { 6.0 } else { 4.0 }, right, sh);
    p.rect_filled(sr, 7.0, FIELD);
    let (module, param) = target.split_once(" · ").unwrap_or((target, ""));
    txt(
        p,
        pos2(sr.left() + 8.0, sr.top() + sh * 0.3),
        egui::Align2::LEFT_CENTER,
        &fit(module, sr.width() - 12.0, 7.0),
        11.0,
        Color32::from_gray(200).gamma_multiply(0.55),
    );
    txt(
        p,
        pos2(sr.left() + 8.0, sr.top() + sh * 0.72),
        egui::Align2::LEFT_CENTER,
        &fit(param, sr.width() - 12.0, 7.5),
        12.5,
        Color32::from_gray(200).gamma_multiply(0.8),
    );
    h
}

#[test]
fn the_track_header_round_four_is_written() {
    let widths = [316.0_f32, 260.0, 220.0];
    let (gap, title) = (28usize, 56usize);
    let total_w = widths.iter().map(|w| *w as usize).sum::<usize>() + 2 * gap;
    let mut big = Canvas::new(total_w, title + 2 * 64 + 44 + 2 * 134 + 16);
    let size = vec2(big.w as f32, big.h as f32);
    over(&mut big, size, &mut |p, _, _| {
        let mut x = 0.0_f32;
        for (i, w) in widths.iter().enumerate() {
            let t = ["Breit", "Mittel", "Schmal"][i];
            txt(
                p,
                pos2(x + 6.0, 28.0),
                egui::Align2::LEFT_CENTER,
                &format!("{t}  {w:.0} px"),
                22.0,
                Color32::from_gray(235),
            );
            let rows = [
                ("Lead", "MINI · CUT", RED),
                ("Bass", "TRANSISTOR · RES", MINT),
            ];
            for (r, (name, target, col)) in rows.iter().enumerate() {
                head_d(
                    p,
                    pos2(x, (title + r * 64) as f32),
                    *w,
                    false,
                    name,
                    target,
                    *col,
                );
                head_d(
                    p,
                    pos2(x, (title + 2 * 64 + 44 + r * 134) as f32),
                    *w,
                    true,
                    name,
                    target,
                    *col,
                );
            }
            x += *w + gap as f32;
        }
    });
    println!("preview written: {}", big.save("header_d").display());
}
