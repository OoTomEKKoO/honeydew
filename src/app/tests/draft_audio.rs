//! Drafts (pictures only, no feature): slicing and warping inside the audio editor. Each picture is a real frame of the
//! app in portrait, with a drum loop open in the audio editor, and the proposed parts painted over it. Nothing here is
//! in the app. Run with `cargo test --lib draft_audio -- --nocapture`; the PNGs go to `target/preview/`.

use std::path::Path;

use honeydew_audio::wav_writer::float32_wav;

use super::*;
use crate::flm::chunk::{ContentPath, ContentRoot};
use crate::song::{SamplerSlot, SlotFileState};
use crate::ui::snapshot::Canvas;

/// A tall phone in portrait, 20 U wide as the app caps its scale there.
const PHONE: egui::Vec2 = egui::vec2(860.0, 1880.0);
/// `U` on it, and the drafts' panel height in U (today's is 5, which leaves the row about 1.4 under two bar rows).
const Z: f32 = 43.0;
const DRAFT_PANEL: f32 = 10.0;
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

/// The same loop warped onto the grid up to beat 2.5; the hit after beat 3 is still loose.
const WARPED: Hits = [
    (0.0, 1.0),
    (0.5, 0.45),
    (1.0, 0.85),
    (1.5, 0.4),
    (1.75, 0.5),
    (2.0, 0.95),
    (2.5, 0.45),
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

fn draft_rig(hits: &[(f64, f32)], panel: f32) -> Rig {
    let mut rig = Rig::new();
    crate::fonts::install(&rig.ctx);
    rig.screen = PHONE;
    rig.app.settings.preferred_kbd_size = panel;
    (rig.app.settings.ui_scale, rig.app.settings.theme) = (160, 9);
    rig.app
        .files
        .keep_user_file(Path::new("My Samples/loop.wav"), drum_loop(hits));
    rig.app.add_channel(ChannelKind::AudioClip, 0);
    rig.app.song.tempo_bpm = 120.0;
    let lane = &mut rig.app.song.channels[1].lanes[0];
    let clip = lane.add_clip(0, 4.0);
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
    lane.file.current_clip_id = 1;
    rig.app.song_edited(SongEdit::Final, 0);
    rig.edit(1);
    for _ in 0..12 {
        rig.frame(vec![]);
    }
    rig
}

/// Draws the app's frame with `over` painted on top and writes `<name>.png`.
fn picture(rig: &mut Rig, name: &str, over: &dyn Fn(&egui::Painter)) {
    let mut canvas = Canvas::new(PHONE.x as usize, PHONE.y as usize);
    // A new context's font textures come whole with its first frames, so the picture keeps every frame's.
    rig.ctx = egui::Context::default();
    crate::fonts::install(&rig.ctx);
    for last in [false, false, false, true] {
        rig.time += 0.1;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, PHONE)),
            time: Some(rig.time),
            ..Default::default()
        };
        let (app, rec) = (&mut rig.app, &rig.rec);
        let out = rig.ctx.run(input, |ctx| {
            app.frame(
                ctx,
                |_, _| Some(Box::new(rec.clone()) as Box<dyn AudioSink>),
            );
            let layer = egui::LayerId::new(egui::Order::Debug, egui::Id::new("draft"));
            over(&ctx.layer_painter(layer));
        });
        canvas.textures(&out);
        if last {
            canvas.paint(&rig.ctx, out);
        }
    }
    println!("preview written: {}", canvas.save(name).display());
}

// ---- the drafts' parts ----

use egui::{Align2, Color32, Rect, Shape, Stroke};

/// The channel's colour in the picture, the tile and panel fills of the theme, and its text.
const INK: Color32 = Color32::from_rgb(240, 45, 55);
const PANEL: Color32 = Color32::from_rgb(32, 34, 38);
const TILE: Color32 = Color32::from_rgb(51, 55, 61);
const TILE_FILL: Color32 = Color32::from_rgb(122, 40, 48);
const LINE: Color32 = Color32::from_rgb(78, 83, 92);
const TEXT: Color32 = Color32::from_rgb(222, 225, 230);
const DIM: Color32 = Color32::from_rgb(150, 156, 166);
const DARK: Color32 = Color32::from_rgb(20, 21, 24);

type P<'a> = &'a egui::Painter;

fn words(p: P, at: Pos2, a: Align2, s: &str, size: f32, c: Color32) {
    p.text(at, a, s, egui::FontId::proportional(size * Z), c);
}

/// A box in U from the picture's left edge and `top` (points).
fn at(top: f32, x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x * Z, top + y * Z), vec2(w * Z, h * Z))
}

/// The grid's rect and the controls' top, as the app laid them out.
fn places(rig: &Rig) -> (Rect, f32) {
    let grid = egui::Id::new("audio_editor").with("grid");
    let grid = rig.ctx.read_response(grid).expect("the grid").rect;
    (grid, grid.bottom() + 3.6 * Z)
}

/// Beat `b`'s x: a new view is 4 U a beat.
fn bx(g: Rect, b: f64) -> f32 {
    g.left() + b as f32 * 4.0 * Z
}

/// The lane list with the two new modes, `on` current.
fn lanes(p: P, g: Rect, on: usize) {
    let col = Rect::from_min_max(pos2(0.0, g.top()), pos2(g.left() - 3.0, g.bottom()));
    p.rect_filled(col, 0.0, TILE);
    let h = col.height() / 5.0;
    for (i, name) in ["VOL", "PAN", "SPEED", "WARP", "SLICE"].iter().enumerate() {
        let r = Rect::from_min_size(
            pos2(col.left(), col.top() + h * i as f32),
            vec2(col.width(), h),
        );
        let c = if i == on { Color32::WHITE } else { INK };
        words(p, r.center(), Align2::CENTER_CENTER, name, 0.42, c);
        if i == on {
            p.rect_filled(r.with_min_x(r.right() - 6.0), 0.0, TEXT);
        }
        if i == 3 {
            p.hline(r.x_range().shrink(8.0), r.top(), Stroke::new(2.0_f32, LINE));
        }
    }
}

/// A big value field: the whole tile is the slider, its fill from `from` to `to`.
fn tile(p: P, r: Rect, name: &str, value: &str, from: f32, to: f32) {
    p.rect_filled(r, 0.35 * Z, TILE);
    let x = |v: f32| r.left() + r.width() * v;
    let fill = Rect::from_x_y_ranges(x(from.min(to))..=x(from.max(to)), r.y_range());
    p.with_clip_rect(fill).rect_filled(r, 0.35 * Z, TILE_FILL);
    let edge = x(to).clamp(r.left() + 4.0, r.right() - 4.0);
    let foot = r.bottom() - 0.75 * Z..=r.bottom() - 0.2 * Z;
    p.vline(edge, foot, Stroke::new(6.0_f32, INK));
    let c = r.center_top();
    words(
        p,
        c + vec2(0.0, 0.6 * Z),
        Align2::CENTER_CENTER,
        name,
        0.42,
        DIM,
    );
    words(
        p,
        c + vec2(0.0, 1.55 * Z),
        Align2::CENTER_CENTER,
        value,
        0.85,
        Color32::WHITE,
    );
}

/// A field that opens a list.
fn pick(p: P, r: Rect, name: &str, value: &str) {
    p.rect_filled(r, 0.35 * Z, TILE);
    let c = r.center_top();
    words(
        p,
        c + vec2(0.0, 0.6 * Z),
        Align2::CENTER_CENTER,
        name,
        0.42,
        DIM,
    );
    words(
        p,
        c + vec2(-0.25 * Z, 1.55 * Z),
        Align2::CENTER_CENTER,
        value,
        0.75,
        Color32::WHITE,
    );
    let q = pos2(r.right() - 0.55 * Z, r.top() + 1.55 * Z);
    p.add(Shape::convex_polygon(
        vec![
            q + vec2(-8.0, -5.0),
            q + vec2(8.0, -5.0),
            q + vec2(0.0, 7.0),
        ],
        DIM,
        Stroke::NONE,
    ));
}

/// A big button: 0 plain, 1 on (a toggle), 2 the page's main action.
fn button(p: P, r: Rect, name: &str, look: u8) {
    let (fill, ink) = [(TILE, TEXT), (TEXT, DARK), (INK, Color32::WHITE)][look as usize];
    p.rect_filled(r, 0.35 * Z, fill);
    words(p, r.center(), Align2::CENTER_CENTER, name, 0.55, ink);
}

/// Buttons joined to one switch, `on` picked.
fn switch(p: P, r: Rect, names: &[&str], on: usize) {
    p.rect_filled(r, 0.35 * Z, TILE);
    let w = r.width() / names.len() as f32;
    for (i, name) in names.iter().enumerate() {
        let c = Rect::from_min_size(pos2(r.left() + w * i as f32, r.top()), vec2(w, r.height()));
        if i == on {
            p.rect_filled(c.shrink(5.0), 0.28 * Z, TEXT);
        }
        let ink = if i == on { DARK } else { TEXT };
        words(p, c.center(), Align2::CENTER_CENTER, name, 0.55, ink);
    }
}

/// An arc knob with its name and value, the other way to make the controls big.
fn knob(p: P, r: Rect, name: &str, value: &str, from: f32, to: f32) {
    let (c, rad) = (r.center_top() + vec2(0.0, 1.35 * Z), 0.95 * Z);
    let arc = |a: f32, b: f32| -> Vec<Pos2> {
        (0..=40)
            .map(|i| {
                let v = a + (b - a) * i as f32 / 40.0;
                let t = (0.75 + 1.5 * v) * std::f32::consts::PI;
                c + rad * vec2(t.cos(), t.sin())
            })
            .collect()
    };
    p.add(Shape::line(arc(0.0, 1.0), Stroke::new(9.0_f32, TILE)));
    p.add(Shape::line(arc(from, to), Stroke::new(9.0_f32, INK)));
    let tip = *arc(from, to).last().expect("points");
    p.line_segment(
        [c + (tip - c) * 0.35, c + (tip - c) * 0.75],
        Stroke::new(6.0_f32, TEXT),
    );
    let b = r.center_top();
    words(
        p,
        b + vec2(0.0, 2.35 * Z),
        Align2::CENTER_CENTER,
        value,
        0.5,
        Color32::WHITE,
    );
    words(
        p,
        b + vec2(0.0, 2.95 * Z),
        Align2::CENTER_CENTER,
        name,
        0.4,
        DIM,
    );
}

/// The menu bubble over a picked marker or slice, its bottom centre at `tip`.
fn bubble(p: P, tip: Pos2, names: &[&str]) {
    let w = 3.0 * Z;
    let r = Rect::from_min_size(
        pos2(tip.x - w * names.len() as f32 / 2.0, tip.y - 2.6 * Z),
        vec2(w * names.len() as f32, 2.2 * Z),
    );
    p.rect_filled(r, 0.4 * Z, TEXT);
    p.add(Shape::convex_polygon(
        vec![
            tip + vec2(-14.0, -0.42 * Z),
            tip + vec2(14.0, -0.42 * Z),
            tip,
        ],
        TEXT,
        Stroke::NONE,
    ));
    for (i, name) in names.iter().enumerate() {
        let x = r.left() + w * (i as f32 + 0.5);
        words(
            p,
            pos2(x, r.center().y),
            Align2::CENTER_CENTER,
            name,
            0.5,
            DARK,
        );
        if i > 0 {
            p.vline(
                r.left() + w * i as f32,
                r.y_range().shrink(0.5 * Z),
                Stroke::new(2.0_f32, DIM),
            );
        }
    }
}

fn panel(p: P, top: f32) {
    p.rect_filled(
        Rect::from_min_max(pos2(0.0, top), PHONE.to_pos2()),
        0.0,
        PANEL,
    );
}

/// The two rows of the controls: 2.3 U buttons and 3 U fields.
const ROW_1: f32 = 0.35;
const ROW_2: f32 = 2.95;

fn slice_controls(p: P, top: f32) {
    panel(p, top);
    switch(p, at(top, 0.4, ROW_1, 9.4, 2.3), &["AT HITS", "AT GRID"], 0);
    button(p, at(top, 10.2, ROW_1, 4.5, 2.3), "CLEAR", 0);
    button(p, at(top, 15.1, ROW_1, 4.5, 2.3), "FADES", 1);
    tile(
        p,
        at(top, 0.4, ROW_2, 9.4, 3.0),
        "SENSITIVITY",
        "62 %",
        0.0,
        0.62,
    );
    button(p, at(top, 10.2, ROW_2, 4.5, 3.0), "TO CLIPS", 2);
    button(p, at(top, 15.1, ROW_2, 4.5, 3.0), "TO PADS", 2);
}

fn warp_controls(p: P, top: f32) {
    panel(p, top);
    button(p, at(top, 0.4, ROW_1, 4.5, 2.3), "SYNC", 1);
    button(p, at(top, 5.3, ROW_1, 9.4, 2.3), "ALL HITS TO GRID", 2);
    button(p, at(top, 15.1, ROW_1, 4.5, 2.3), "CLEAR", 0);
    pick(p, at(top, 0.4, ROW_2, 5.6, 3.0), "MODE", "BEATS");
    tile(
        p,
        at(top, 6.4, ROW_2, 5.6, 3.0),
        "CLIP BPM",
        "118.4",
        0.0,
        0.45,
    );
    button(p, at(top, 12.4, ROW_2, 3.4, 3.0), "/ 2", 0);
    button(p, at(top, 16.2, ROW_2, 3.4, 3.0), "x 2", 0);
}

fn clip_controls(p: P, top: f32) {
    panel(p, top);
    button(p, at(top, 0.4, ROW_1, 9.4, 2.3), "loop.wav", 0);
    button(p, at(top, 10.2, ROW_1, 4.5, 2.3), "REVERSE", 0);
    button(p, at(top, 15.1, ROW_1, 4.5, 2.3), "NORMALIZE", 0);
    tile(p, at(top, 0.4, ROW_2, 4.5, 3.0), "LEVEL", "-2.5", 0.0, 0.8);
    tile(p, at(top, 5.3, ROW_2, 4.5, 3.0), "PAN", "C", 0.5, 0.5);
    tile(p, at(top, 10.2, ROW_2, 4.5, 3.0), "SPEED", "1.0x", 0.5, 0.5);
    tile(p, at(top, 15.1, ROW_2, 4.5, 3.0), "PITCH", "+3", 0.5, 0.56);
}

/// A marker: a line down the wave under a flag as wide as a fingertip needs, with `label`.
fn flag(p: P, g: Rect, x: f32, label: &str, fill: Color32, ink: Color32) {
    p.vline(x, g.y_range(), Stroke::new(3.0_f32, fill));
    let r = Rect::from_min_size(pos2(x, g.top()), vec2(0.95 * Z, 1.3 * Z));
    p.rect_filled(r, 5.0, fill);
    words(p, r.center(), Align2::CENTER_CENTER, label, 0.5, ink);
}

#[test]
fn draft_audio_slice() {
    let mut rig = draft_rig(&HITS, DRAFT_PANEL);
    let (g, top) = places(&rig);
    picture(&mut rig, "new_1_slice", &|p| {
        lanes(p, g, 4);
        for (i, h) in HITS.iter().enumerate() {
            let end = HITS.get(i + 1).map_or(4.0, |n| n.0);
            let r = Rect::from_x_y_ranges(bx(g, h.0)..=bx(g, end), g.y_range());
            if i == 5 {
                p.rect_filled(r, 0.0, INK.gamma_multiply(0.28));
            } else if i % 2 == 0 {
                p.rect_filled(r, 0.0, Color32::from_white_alpha(9));
            }
        }
        for (i, h) in HITS.iter().enumerate() {
            let (fill, ink) = if i == 5 {
                (INK, Color32::WHITE)
            } else {
                (TEXT, DARK)
            };
            flag(p, g, bx(g, h.0), &(i + 1).to_string(), fill, ink);
        }
        bubble(
            p,
            pos2(bx(g, 2.3), g.top() + 5.2 * Z),
            &["PLAY", "SPLIT", "DELETE"],
        );
        slice_controls(p, top);
    });
}

#[test]
fn draft_audio_warp() {
    let mut rig = draft_rig(&WARPED, DRAFT_PANEL);
    let (g, top) = places(&rig);
    picture(&mut rig, "new_2_warp", &|p| {
        lanes(p, g, 3);
        // The marker band: pinned markers, the hits found but not pinned, and each part's stretch.
        let band = Rect::from_min_max(g.min, pos2(g.right(), g.top() + 1.5 * Z));
        p.rect_filled(band, 0.0, Color32::from_black_alpha(110));
        let grip = |x: f32, r: f32, fill: Color32| {
            p.circle_filled(pos2(x, band.center().y), r * Z, fill);
        };
        for b in [0.5, 1.5, 1.75, 2.5, 3.5, 3.77] {
            grip(bx(g, b), 0.16, DIM);
            p.vline(
                bx(g, b),
                band.bottom()..=band.bottom() + 0.5 * Z,
                Stroke::new(2.0_f32, DIM),
            );
        }
        for b in [0.0, 1.0, 2.0, 4.0] {
            p.vline(
                bx(g, b),
                band.center().y..=g.bottom(),
                Stroke::new(3.0_f32, TEXT),
            );
            grip(bx(g, b), 0.42, TEXT);
        }
        // The one under the finger: from where it was to the beat it snaps to.
        let (x, to) = (bx(g, 3.06), bx(g, 3.0));
        p.vline(x, band.center().y..=g.bottom(), Stroke::new(4.0_f32, INK));
        p.extend(Shape::dashed_line(
            &[pos2(to, band.bottom()), pos2(to, g.bottom())],
            Stroke::new(3.0_f32, INK),
            12.0,
            10.0,
        ));
        grip(x, 0.6, INK);
        for (b, s) in [(0.5, "97 %"), (1.5, "98 %"), (2.5, "105 %"), (3.5, "100 %")] {
            let y = band.bottom() + 0.95 * Z;
            words(p, pos2(bx(g, b), y), Align2::CENTER_CENTER, s, 0.45, TEXT);
        }
        bubble(p, pos2(x, g.top() + 6.2 * Z), &["TO BEAT", "DELETE"]);
        warp_controls(p, top);
    });
}

#[test]
fn draft_audio_clip() {
    let mut rig = draft_rig(&HITS, DRAFT_PANEL);
    let (g, top) = places(&rig);
    picture(&mut rig, "new_3_clip", &|p| {
        lanes(p, g, 0);
        // The fades, pulled at the clip's top corners.
        let shade = Color32::from_black_alpha(130);
        for (from, to) in [(0.0, 0.45), (4.0, 3.2)] {
            let (a, b) = (bx(g, from), bx(g, to));
            let handle = pos2(b, g.top() + 0.8 * Z);
            p.add(Shape::convex_polygon(
                vec![pos2(a, g.top()), pos2(b, g.top()), pos2(a, g.bottom())],
                shade,
                Stroke::NONE,
            ));
            p.line_segment(
                [pos2(a, g.bottom()), pos2(b, g.top())],
                Stroke::new(4.0_f32, TEXT),
            );
            p.circle_filled(handle, 0.5 * Z, TEXT);
        }
        clip_controls(p, top);
    });
}

/// Today's screen, and the two ways to draw the controls one over the other.
#[test]
fn draft_audio_today() {
    let mut rig = draft_rig(&HITS, crate::ui::keyboard_settings::PANEL_H);
    picture(&mut rig, "new_0_today", &|_| {});
}

#[test]
fn draft_audio_knobs() {
    let mut rig = draft_rig(&HITS, DRAFT_PANEL);
    let (_, top) = places(&rig);
    picture(&mut rig, "new_4_knobs", &|p| {
        clip_controls(p, top);
        p.rect_filled(at(top, 0.0, ROW_2 - 0.1, 20.0, 4.0), 0.0, PANEL);
        for (i, (n, v, a, b)) in [
            ("LEVEL", "-2.5 dB", 0.0, 0.8),
            ("PAN", "C", 0.5, 0.5),
            ("SPEED", "1.0x", 0.5, 0.5),
            ("PITCH", "+3 st", 0.5, 0.56),
        ]
        .into_iter()
        .enumerate()
        {
            knob(
                p,
                at(top, 0.4 + 4.9 * i as f32, ROW_2, 4.5, 3.2),
                n,
                v,
                a,
                b,
            );
        }
    });
}

// ---- round two: slices as things to grab, the loupe, the pitch lane ----

/// The lane list with the `PITCH` lane too.
fn lanes_6(p: P, g: Rect, on: usize) {
    let col = Rect::from_min_max(pos2(0.0, g.top()), pos2(g.left() - 3.0, g.bottom()));
    p.rect_filled(col, 0.0, TILE);
    let h = col.height() / 6.0;
    for (i, name) in ["VOL", "PAN", "SPEED", "PITCH", "WARP", "SLICE"]
        .iter()
        .enumerate()
    {
        let r = Rect::from_min_size(
            pos2(col.left(), col.top() + h * i as f32),
            vec2(col.width(), h),
        );
        let c = if i == on { Color32::WHITE } else { INK };
        words(p, r.center(), Align2::CENTER_CENTER, name, 0.42, c);
        if i == on {
            p.rect_filled(r.with_min_x(r.right() - 6.0), 0.0, TEXT);
        }
        if i == 4 {
            p.hline(r.x_range().shrink(8.0), r.top(), Stroke::new(2.0_f32, LINE));
        }
    }
}

/// Beats `from` to `to` of `data` as a waveform filling `r`.
fn wave(p: P, r: Rect, data: &[f32], from: f64, to: f64, ink: Color32) {
    let beat = f64::from(RATE) / 2.0;
    let n = r.width() as usize;
    let frame = |x: usize| ((from + (to - from) * x as f64 / n as f64) * beat).max(0.0) as usize;
    for x in 0..n {
        let (a, b) = (frame(x).min(data.len()), frame(x + 1).min(data.len()));
        let (lo, hi) = (data[a..b.max(a + 1).min(data.len())].iter())
            .fold((0.0f32, 0.0f32), |(l, h), v| (l.min(*v), h.max(*v)));
        let y = |v: f32| r.center().y - v * r.height() / 2.0;
        p.vline(
            r.left() + x as f32 + 0.5,
            y(hi) - 0.5..=y(lo) + 0.5,
            Stroke::new(1.0_f32, ink),
        );
    }
}

/// The slices' tints, lines and numbers; the picked one lit.
fn slices(p: P, g: Rect, hits: &[(f64, f32)], picked: Option<usize>) {
    for (i, h) in hits.iter().enumerate() {
        let end = hits.get(i + 1).map_or(4.0, |n| n.0);
        let r = Rect::from_x_y_ranges(bx(g, h.0)..=bx(g, end), g.y_range());
        if picked == Some(i) {
            p.rect_filled(r, 0.0, INK.gamma_multiply(0.28));
        } else if i % 2 == 0 {
            p.rect_filled(r, 0.0, Color32::from_white_alpha(9));
        }
    }
    for (i, h) in hits.iter().enumerate() {
        let (fill, ink) = if picked == Some(i) {
            (INK, Color32::WHITE)
        } else {
            (TEXT, DARK)
        };
        flag(p, g, bx(g, h.0), &(i + 1).to_string(), fill, ink);
    }
}

#[test]
fn draft_audio_slice_picked() {
    // Slice 6 repeats four times: its hit sounds at each quarter of its length.
    let mut sound = HITS.to_vec();
    for k in 1..4 {
        sound.insert(5 + k, (2.05 + 0.125 * k as f64, 0.95));
    }
    let mut rig = draft_rig(&sound, DRAFT_PANEL);
    let (g, top) = places(&rig);
    picture(&mut rig, "idea_1_slice_picked", &|p| {
        lanes_6(p, g, 5);
        slices(p, g, &HITS, Some(5));
        for k in 1..4 {
            let x = bx(g, 2.05 + 0.125 * f64::from(k));
            p.extend(Shape::dashed_line(
                &[pos2(x, g.top() + 1.5 * Z), pos2(x, g.bottom())],
                Stroke::new(2.0_f32, INK),
                8.0,
                8.0,
            ));
        }
        for (b, note) in [(2.3, "x4  +5"), (0.77, "REV")] {
            let c = pos2(bx(g, b), g.bottom() - 0.8 * Z);
            words(p, c, Align2::CENTER_CENTER, note, 0.45, Color32::WHITE);
        }
        panel(p, top);
        for (i, (name, look)) in [("REVERSE", 0), ("MUTE", 0), ("SPLIT", 0), ("JOIN", 0)]
            .into_iter()
            .enumerate()
        {
            button(
                p,
                at(top, 0.4 + 4.9 * i as f32, ROW_1, 4.5, 2.3),
                name,
                look,
            );
        }
        let x = |i: u8| 0.4 + 4.9 * f32::from(i);
        tile(p, at(top, x(0), ROW_2, 4.5, 3.0), "GAIN", "0.0", 0.0, 0.85);
        tile(p, at(top, x(1), ROW_2, 4.5, 3.0), "PITCH", "+5", 0.5, 0.6);
        tile(p, at(top, x(2), ROW_2, 4.5, 3.0), "REPEAT", "x4", 0.0, 0.5);
        tile(
            p,
            at(top, x(3), ROW_2, 4.5, 3.0),
            "DECAY",
            "100 %",
            0.0,
            1.0,
        );
    });
}

#[test]
fn draft_audio_shuffle() {
    let mut rig = draft_rig(&HITS, DRAFT_PANEL);
    let (g, top) = places(&rig);
    let data = drum_data(&HITS);
    picture(&mut rig, "idea_2_shuffle", &|p| {
        lanes_6(p, g, 5);
        slices(p, g, &HITS, None);
        // Slice 3 in the air: a hole where it was, the place it drops to, and itself under the finger.
        let hole = Rect::from_x_y_ranges(bx(g, 1.03)..=bx(g, 1.5), g.y_range());
        p.rect_filled(hole, 0.0, Color32::from_rgb(12, 13, 15));
        p.vline(bx(g, 2.55), g.y_range(), Stroke::new(10.0_f32, INK));
        let air = Rect::from_center_size(
            pos2(bx(g, 2.45), g.center().y + 1.5 * Z),
            vec2(hole.width() * 1.1, g.height() * 0.62),
        );
        p.rect_filled(
            air.translate(vec2(10.0, 14.0)),
            0.3 * Z,
            Color32::from_black_alpha(150),
        );
        p.rect_filled(air, 0.3 * Z, Color32::from_rgb(110, 32, 40));
        wave(p, air.shrink(6.0), &data, 1.03, 1.5, TEXT);
        p.rect_stroke(
            air,
            0.3 * Z,
            Stroke::new(4.0_f32, INK),
            egui::StrokeKind::Outside,
        );
        let tag = Rect::from_min_size(air.min, vec2(0.95 * Z, 1.3 * Z));
        p.rect_filled(tag, 5.0, INK);
        words(
            p,
            tag.center(),
            Align2::CENTER_CENTER,
            "3",
            0.5,
            Color32::WHITE,
        );
        panel(p, top);
        let hits = ["AT HITS", "AT GRID"];
        switch(p, at(top, 0.4, ROW_1, 9.4, 2.3), &hits, 0);
        button(p, at(top, 10.2, ROW_1, 4.5, 2.3), "DICE", 1);
        button(p, at(top, 15.1, ROW_1, 4.5, 2.3), "RESET", 0);
        let wide = at(top, 0.4, ROW_2, 9.4, 3.0);
        tile(p, wide, "SENSITIVITY", "62 %", 0.0, 0.62);
        button(p, at(top, 10.2, ROW_2, 4.5, 3.0), "TO CLIPS", 2);
        button(p, at(top, 15.1, ROW_2, 4.5, 3.0), "TO PADS", 2);
    });
}

#[test]
fn draft_audio_loupe() {
    let mut rig = draft_rig(&WARPED, DRAFT_PANEL);
    let (g, top) = places(&rig);
    let data = drum_data(&WARPED);
    picture(&mut rig, "idea_3_warp_loupe", &|p| {
        lanes_6(p, g, 4);
        let band = Rect::from_min_max(g.min, pos2(g.right(), g.top() + 1.5 * Z));
        p.rect_filled(band, 0.0, Color32::from_black_alpha(110));
        let y = band.center().y;
        for b in [0.5, 1.5, 1.75, 2.5, 3.5, 3.77] {
            p.circle_filled(pos2(bx(g, b), y), 0.16 * Z, DIM);
        }
        for b in [0.0, 1.0, 2.0, 4.0] {
            p.vline(bx(g, b), y..=g.bottom(), Stroke::new(3.0_f32, TEXT));
            p.circle_filled(pos2(bx(g, b), y), 0.42 * Z, TEXT);
        }
        let x = bx(g, 3.06);
        p.vline(x, y..=g.bottom(), Stroke::new(4.0_f32, INK));
        p.circle_filled(pos2(x, y), 0.6 * Z, INK);
        // The loupe, beside the finger: the hit and the beat eight times as wide.
        let lens = Rect::from_min_size(
            pos2(g.left() + 1.2 * Z, g.top() + 3.0 * Z),
            vec2(10.4 * Z, 8.0 * Z),
        );
        p.rect_filled(
            lens.translate(vec2(8.0, 12.0)),
            0.5 * Z,
            Color32::from_black_alpha(150),
        );
        p.rect_filled(lens, 0.5 * Z, Color32::from_rgb(26, 28, 32));
        let (from, to) = (2.88, 3.2);
        let lx = |b: f64| lens.left() + lens.width() * ((b - from) / (to - from)) as f32;
        let inner = lens.shrink2(vec2(4.0, 1.2 * Z));
        wave(p, inner, &data, from, to, Color32::from_rgb(200, 130, 138));
        p.extend(Shape::dashed_line(
            &[
                pos2(lx(3.0), lens.top() + 1.3 * Z),
                pos2(lx(3.0), lens.bottom()),
            ],
            Stroke::new(3.0_f32, TEXT),
            12.0,
            9.0,
        ));
        p.vline(
            lx(3.06),
            lens.top() + 1.3 * Z..=lens.bottom(),
            Stroke::new(5.0_f32, INK),
        );
        p.rect_stroke(
            lens,
            0.5 * Z,
            Stroke::new(4.0_f32, TEXT),
            egui::StrokeKind::Inside,
        );
        let head = pos2(lens.center().x, lens.top() + 0.75 * Z);
        words(
            p,
            head,
            Align2::CENTER_CENTER,
            "BEAT 4   30 ms late",
            0.55,
            Color32::WHITE,
        );
        panel(p, top);
        button(p, at(top, 0.4, ROW_1, 4.5, 2.3), "SYNC", 1);
        button(p, at(top, 5.3, ROW_1, 4.5, 2.3), "TO BEAT", 2);
        button(p, at(top, 10.2, ROW_1, 4.5, 2.3), "UNPIN", 0);
        button(p, at(top, 15.1, ROW_1, 4.5, 2.3), "CLEAR", 0);
        pick(p, at(top, 0.4, ROW_2, 4.5, 3.0), "MODE", "BEATS");
        let x = |i: u8| 0.4 + 4.9 * f32::from(i);
        tile(
            p,
            at(top, x(1), ROW_2, 4.5, 3.0),
            "CLIP BPM",
            "118.4",
            0.0,
            0.45,
        );
        tile(
            p,
            at(top, x(2), ROW_2, 4.5, 3.0),
            "TIGHTEN",
            "70 %",
            0.0,
            0.7,
        );
        tile(
            p,
            at(top, x(3), ROW_2, 4.5, 3.0),
            "SWING",
            "12 %",
            0.0,
            0.12,
        );
    });
}

#[test]
fn draft_audio_pitch() {
    let mut rig = draft_rig(&HITS, DRAFT_PANEL);
    let (g, top) = places(&rig);
    let steps = [0, 0, 3, 0, 7, 5, 3, 0, -2, -5];
    picture(&mut rig, "idea_4_pitch", &|p| {
        lanes_6(p, g, 3);
        let row = g.height() / 25.0;
        let y = |st: i32| g.center().y - st as f32 * row;
        // The rows of the scale, the root brighter.
        for st in -12i32..=12 {
            let tint = match st.rem_euclid(12) {
                0 => 26,
                2 | 3 | 5 | 7 | 8 | 10 => 9,
                _ => continue,
            };
            let r =
                Rect::from_x_y_ranges(g.left()..=bx(g, 4.0), y(st) - row / 2.0..=y(st) + row / 2.0);
            p.rect_filled(r, 0.0, Color32::from_white_alpha(tint));
        }
        for (i, (h, st)) in HITS.iter().zip(steps).enumerate() {
            let end = HITS.get(i + 1).map_or(4.0, |n| n.0);
            let r = Rect::from_x_y_ranges(
                bx(g, h.0) + 2.0..=bx(g, end) - 2.0,
                y(st) - row * 0.75..=y(st) + row * 0.75,
            );
            let on = i == 4;
            p.rect_filled(r, 0.25 * Z, if on { TEXT } else { INK });
            let text = if st > 0 {
                format!("+{st}")
            } else {
                st.to_string()
            };
            let ink = if on { DARK } else { Color32::WHITE };
            words(p, r.center(), Align2::CENTER_CENTER, &text, 0.5, ink);
        }
        panel(p, top);
        button(p, at(top, 0.4, ROW_1, 9.4, 2.3), "SNAP TO SCALE", 1);
        button(p, at(top, 10.2, ROW_1, 4.5, 2.3), "DICE", 0);
        button(p, at(top, 15.1, ROW_1, 4.5, 2.3), "RESET", 0);
        pick(p, at(top, 0.4, ROW_2, 6.1, 3.0), "SCALE", "A MINOR");
        tile(p, at(top, 6.9, ROW_2, 6.1, 3.0), "SHIFT ALL", "0", 0.5, 0.5);
        tile(
            p,
            at(top, 13.4, ROW_2, 6.2, 3.0),
            "GLIDE",
            "20 ms",
            0.0,
            0.1,
        );
    });
}
