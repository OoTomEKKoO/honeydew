//! The header column and its expanded mini mixer.

use eframe::egui::epaint::ClippedShape;
use eframe::egui::{Color32, Event, Modifiers, PointerButton, Pos2, Rect, Shape, pos2, vec2};
use honeydew_audio::MeterSnapshot;
use honeydew_audio::device::{ModuleKey, ModuleMeter};

use super::*;
use crate::metrics::{DEFAULT_UI_SCALE, Metrics};
use crate::song::SynthKind;
use crate::theme::theme_by_id;
use crate::ui::main_screen::track_rows;
use crate::ui::offscreen::Offscreen;

/// U at ppp 1, t = ceil(32/16) = 2, and the default 2 U row.
const U: f32 = 32.0;
const T: f32 = 2.0;
const ROW_H: f32 = 64.0;

fn r(x0: f32, y0: f32, x1: f32, y1: f32) -> Rect {
    Rect::from_min_max(pos2(x0, y0), pos2(x1, y1))
}

fn m(ppp: f32) -> Metrics {
    Metrics::from_pixels_per_point(ppp, DEFAULT_UI_SCALE)
}

fn ids(placed: &[(NodeId, Rect)]) -> Vec<NodeId> {
    placed.iter().map(|p| p.0).collect()
}

// ---- the stack ----

#[test]
fn an_open_heads_controls_have_their_own_places_and_touch_without_a_gap() {
    // The least and the greatest row, and one between; the thin row of a collapsed track.
    for h in [2.0, 3.0, 4.0] {
        let row = r(0.0, 0.0, OPEN_W * U, h * U - 1.0);
        for kind in [RowKind::Primary, RowKind::Master, RowKind::Sub] {
            let placed = parts(kind, row, false, &m(1.0));
            for (i, (_, a)) in placed.iter().enumerate() {
                assert!(
                    row.contains_rect(*a) && a.height() > 0.9 * U,
                    "{kind:?} {a:?}"
                );
                assert!(a.width() > 0.9 * U);
                for (_, b) in &placed[i + 1..] {
                    assert!(!a.shrink(0.1).intersects(*b), "{a:?} {b:?}");
                }
            }
        }
        assert_eq!(
            ids(&parts(RowKind::Primary, row, false, &m(1.0))),
            [MUTE, SOLO, PAN, LEVEL]
        );
        // The master's `Unsolo All` takes M and S's place, so its pan and level line up with the others'.
        let master = parts(RowKind::Master, row, false, &m(1.0));
        let primary = parts(RowKind::Primary, row, false, &m(1.0));
        assert_eq!(ids(&master), [UNSOLO, PAN, LEVEL]);
        assert_eq!(master[0].1, primary[0].1.union(primary[1].1));
        assert_eq!(master[1..], primary[2..]);
        assert_eq!(ids(&parts(RowKind::Sub, row, false, &m(1.0))), [SLIDER]);
    }
    let thin = r(0.0, 0.0, OPEN_W * U, 0.625 * U);
    let placed = parts(RowKind::Primary, thin, true, &m(1.0));
    assert_eq!(ids(&placed), [MUTE, SOLO]);
    assert!(parts(RowKind::Master, thin, true, &m(1.0)).is_empty());
}

#[test]
fn the_fold_arrow_is_in_the_closed_cells_corner_and_beside_the_open_name() {
    let closed = fold_rect(row(1, CELL_W * U), false, &m(1.0));
    let cell = row(1, CELL_W * U);
    assert_eq!(closed.right_top(), cell.right_top());
    // Clear of the level at the cell's foot.
    assert!(closed.bottom() <= foot_meters(cell, &m(1.0)).top());
    let head = row(1, OPEN_W * U);
    let open = fold_rect(head, true, &m(1.0));
    for (_, r) in parts(RowKind::Primary, head, false, &m(1.0)) {
        assert!(!open.shrink(0.1).intersects(r));
    }
}

#[test]
fn the_meter_law() {
    let near = |a: f32, b: f32| (a - b).abs() < 1e-4;
    // 0 dB: (60/66)^1.6667.
    assert!(near(meter(1.0), (60.0f32 / 66.0).powf(1.6667)));
    // +6 dB reaches the top; louder is clamped.
    assert!(near(meter(10f32.powf(6.0 / 20.0)), 1.0));
    assert_eq!(meter(4.0), 1.0);
    // −60 dB is the bottom, and 0.001 or less is 0.
    assert!(meter(0.0011) > 0.0 && meter(0.0011) < 1e-3);
    assert_eq!(meter(0.001), 0.0);
    assert_eq!(meter(0.0), 0.0);
    assert_eq!(meter(f32::NAN), 0.0);
}

// ---- drawn ----

/// The master (0), a MiniSynth (1) with an automation track on its Pan (channel scope, lane 1) and one on its module's
/// param 1 (lane 2), and a Drums channel (2).
fn song() -> Song {
    let mut song = Song::default();
    song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
    song.add_channel(ChannelKind::Drums);
    let module = module(&song);
    let ch = &mut song.channels[1];
    ch.add_automation_lane(module);
    ch.add_automation_lane(AutomationTarget {
        instance_id: 0,
        param: 1,
    });
    song
}

/// The MiniSynth module's param 1.
fn module(song: &Song) -> AutomationTarget {
    AutomationTarget {
        instance_id: song.channels[1].rack.modules[0].instance_id,
        param: 1,
    }
}

struct Rig {
    screen: Offscreen,
    song: Song,
    expanded: bool,
    current: (usize, usize),
    press: f32,
    multitrack: bool,
    meters: Vec<ModuleMeter>,
    /// Every change since the rig was made, and the last touch.
    changes: Vec<(usize, AutomationTarget, f32)>,
    touch: Option<(usize, Touch)>,
    shapes: Vec<ClippedShape>,
}

impl Rig {
    fn new(expanded: bool) -> Self {
        let mut rig = Self {
            screen: Offscreen::new(),
            song: song(),
            expanded,
            current: (1, 0),
            press: 1.0,
            multitrack: false,
            meters: Vec::new(),
            changes: Vec::new(),
            touch: None,
            shapes: Vec::new(),
        };
        rig.frame(vec![]);
        rig
    }

    fn width(&self) -> f32 {
        if self.expanded {
            OPEN_W * U
        } else {
            CELL_W * U
        }
    }

    fn frame(&mut self, events: Vec<Event>) {
        let rows = track_rows(&self.song, false);
        let shown: Vec<(TrackRow, f32)> = (rows.iter().enumerate())
            .map(|(i, &row)| (row, i as f32 * ROW_H))
            .collect();
        let col = Column {
            left: 0.0,
            width: self.width(),
            open: f32::from(u8::from(self.expanded)),
            current: self.current,
            press: self.press,
            multitrack: self.multitrack,
            meters: Some(&self.meters),
        };
        let clip = r(0.0, 0.0, col.width, 540.0);
        let (song, mut out) = (&mut self.song, Output::default());
        self.shapes = self.screen.frame(events, &mut |ui, cx| {
            out = show(ui, cx, song, &shown, ROW_H, &col, clip);
        });
        self.changes.extend(out.changes);
        self.touch = out.touch.or(self.touch);
    }

    fn button(&mut self, pos: Pos2, pressed: bool) {
        self.frame(vec![
            Event::PointerMoved(pos),
            Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            },
        ]);
    }

    fn tap(&mut self, pos: Pos2) {
        self.frame(vec![Event::PointerMoved(pos)]);
        self.button(pos, true);
        self.button(pos, false);
    }

    fn drag(&mut self, from: Pos2, to: Pos2) {
        self.frame(vec![Event::PointerMoved(from)]);
        self.button(from, true);
        for k in 1..=4 {
            self.frame(vec![Event::PointerMoved(
                from + (to - from) * k as f32 / 4.0,
            )]);
        }
        self.button(to, false);
    }

    /// The filled rects of the last frame, in drawing order.
    fn rects(&self) -> Vec<(Rect, Color32)> {
        (self.shapes.iter())
            .filter_map(|s| match &s.shape {
                Shape::Rect(r) => Some((r.rect, r.fill)),
                _ => None,
            })
            .collect()
    }

    fn circles(&self) -> Vec<(Pos2, f32, Color32)> {
        (self.shapes.iter())
            .filter_map(|s| match &s.shape {
                Shape::Circle(c) => Some((c.center, c.radius, c.fill)),
                _ => None,
            })
            .collect()
    }

    /// The round discs of the last frame, a knob's face among them: middle and radius.
    fn discs(&self) -> Vec<(Pos2, f32)> {
        (self.shapes.iter())
            .filter_map(|s| match &s.shape {
                Shape::Mesh(mesh) if mesh.vertices.len() > 16 => {
                    let b = mesh.calc_bounds();
                    // As far from its middle everywhere: a square plate's corners are farther.
                    let far = (mesh.vertices.iter())
                        .map(|v| (v.pos - b.center()).length())
                        .fold(0.0, f32::max);
                    let round = far < 0.52 * b.width().min(b.height());
                    round.then_some((b.center(), 0.5 * b.width()))
                }
                _ => None,
            })
            .collect()
    }

    /// The texts of the last frame: text, colour, font size, galley rect.
    fn texts(&self) -> Vec<(String, Color32, f32, Rect)> {
        (self.shapes.iter())
            .filter_map(|s| match &s.shape {
                Shape::Text(t) => {
                    let format = &t.galley.job.sections[0].format;
                    let rect = t.galley.rect.translate(t.pos.to_vec2());
                    Some((
                        t.galley.text().to_owned(),
                        format.color,
                        format.font_id.size,
                        rect,
                    ))
                }
                _ => None,
            })
            .collect()
    }

    /// The convex polygons' points and fills.
    fn triangles(&self) -> Vec<(Vec<Pos2>, Color32)> {
        (self.shapes.iter())
            .filter_map(|s| match &s.shape {
                Shape::Path(p) if p.points.len() == 3 => Some((p.points.clone(), p.fill)),
                _ => None,
            })
            .collect()
    }

    /// The curves drawn: their first point and colour.
    fn curves(&self) -> Vec<(Pos2, Color32)> {
        (self.shapes.iter())
            .filter_map(|s| match &s.shape {
                Shape::Path(p) if p.points.len() == 17 => match p.stroke.color {
                    eframe::egui::epaint::ColorMode::Solid(c) => Some((p.points[0], c)),
                    _ => None,
                },
                _ => None,
            })
            .collect()
    }

    fn ink(&self, channel: usize) -> Color32 {
        let theme = theme_by_id(0);
        channel_color(self.song.channels[channel].hue, &theme).to_color32()
    }
}

fn colors() -> crate::theme::ThemeColors {
    theme_by_id(0).colors
}

/// Row `i`'s rect less its gap, in a column `w` wide.
fn row(i: usize, w: f32) -> Rect {
    r(0.0, i as f32 * ROW_H, w, (i + 1) as f32 * ROW_H - 1.0)
}

/// The colour lines of the last frame, short ones let into the metal: the filled rects 0.09 U wide at their place, as
/// high as the row they are in the middle of.
fn bars(rig: &Rig) -> Vec<(Rect, Color32)> {
    (rig.rects().into_iter())
        .filter(|(r, _)| (r.width() - 0.09 * U).abs() < 1e-3 && (r.left() - 0.07 * U).abs() < 1e-3)
        .filter_map(|(r, ink)| {
            let whole = (0..5).map(|i| row(i, 1.0));
            let of = whole.min_by(|a, b| {
                let far = |w: &Rect| (w.center().y - r.center().y).abs();
                far(a).total_cmp(&far(b))
            })?;
            assert!((r.height() - 0.4 * of.height()).abs() < 0.01);
            Some((r.with_min_y(of.top()).with_max_y(of.bottom()), ink))
        })
        .collect()
}

#[test]
fn every_head_starts_with_its_tracks_colour_bar_and_a_sub_tracks_is_dim() {
    for expanded in [false, true] {
        let mut rig = Rig::new(expanded);
        rig.frame(vec![]);
        let mut bars = bars(&rig);
        bars.sort_by(|a, b| a.0.top().total_cmp(&b.0.top()));
        let ink = |c| rig.ink(c);
        let drawn: Vec<_> = bars.iter().map(|b| b.1).collect();
        assert_eq!(drawn.len(), 5);
        assert_eq!([drawn[0], drawn[1], drawn[4]], [ink(0), ink(1), ink(2)]);
        // The sub-tracks' own: the track's colour sunk into the metal.
        assert_eq!(drawn[2], drawn[3]);
        assert!(drawn[2].r() < ink(1).r() && drawn[2] != ink(1));
        for (i, (bar, _)) in bars.iter().enumerate() {
            assert_eq!(bar.y_range(), row(i, 1.0).y_range());
        }
    }
}

#[test]
fn a_muted_tracks_icon_and_name_are_dim() {
    let mut rig = Rig::new(true);
    rig.song.channels[1].name = "Lead".into();
    let tone = |rig: &Rig| rig.texts().into_iter().find(|t| t.0 == "Lead").unwrap().1;
    rig.frame(vec![]);
    let live = tone(&rig);
    rig.song.channels[1].params.0[2] = 1.0;
    rig.frame(vec![]);
    assert!(
        tone(&rig).a() < live.a() / 2 + 10,
        "{:?} {live:?}",
        tone(&rig)
    );
}

#[test]
fn the_current_channels_rows_are_drawn_last() {
    let mut rig = Rig::new(false);
    let order = |rig: &Rig| -> Vec<usize> {
        (bars(rig).iter())
            .filter_map(|(b, _)| (0..5).find(|&i| b.y_range() == row(i, 1.0).y_range()))
            .collect()
    };
    assert_eq!(order(&rig), [0, 4, 1, 2, 3]);
    rig.current = (2, 0);
    rig.frame(vec![]);
    assert_eq!(order(&rig), [0, 1, 2, 3, 4]);
    rig.current = (0, 0);
    rig.frame(vec![]);
    assert_eq!(order(&rig), [1, 2, 3, 4, 0]);
}

#[test]
fn the_current_icon_grows_by_its_press_alone() {
    // What is drawn of row `i`'s icon: the shapes in the middle of its cell, clear of the row's edges.
    let icon = |rig: &Rig, i: usize| -> Rect {
        let row = row(i, 1.0);
        let cell = row.with_min_x(0.3 * U).with_max_x(1.9 * U);
        // Over the foot meter.
        let cell = cell.with_max_y(cell.bottom() - 0.4 * U);
        (rig.shapes.iter())
            .map(|s| s.shape.visual_bounding_rect())
            .filter(|r| r.is_positive() && cell.contains(r.center()) && r.width() < 1.9 * U)
            .filter(|r| r.height() > 0.15 * U && r.height() < 1.9 * U)
            .fold(Rect::NOTHING, Rect::union)
    };
    let mut rig = Rig::new(false);
    // The rows with an icon: the current one's first.
    let rows = [1, 0, 4];
    let rest = rows.map(|i| icon(&rig, i));
    assert!(rest.iter().all(|r| r.is_positive()), "{rest:?}");
    rig.press = 1.0 + 10.0 / 63.0;
    rig.frame(vec![]);
    let held = rows.map(|i| icon(&rig, i));
    let grown = |i: usize| held[i].width() > rest[i].width();
    let current = 0;
    assert!(grown(current), "{rest:?} {held:?}");
    assert!((held[current].center() - rest[current].center()).length() < 1.0);
    assert!((0..3).all(|i| i == current || held[i] == rest[i]));
}

#[test]
fn controls_and_labels_show_only_in_an_open_head() {
    let rig = Rig::new(false);
    // Closed, only the sub-tracks say what they are of, under their signs.
    let named = |t: &String| {
        rig.song.channels[1].lanes[1..]
            .iter()
            .any(|l| l.label.starts_with(t.split('.').next().unwrap()))
    };
    let texts: Vec<String> = rig.texts().into_iter().map(|t| t.0).collect();
    assert!(!texts.is_empty() && texts.iter().all(named), "{texts:?}");
    let knobs = rig.discs().into_iter().filter(|c| c.1 > 0.2 * U);
    assert_eq!(knobs.count(), 0, "no knob: {:?}", rig.discs());
    let rig = Rig::new(true);
    let texts: Vec<String> = rig.texts().into_iter().map(|t| t.0).collect();
    // The synth's and the drums' keys; the master has its own.
    for (key, n) in [("M", 2), ("S", 2), ("UNSOLO", 1), ("MASTER", 1)] {
        assert_eq!(
            texts.iter().filter(|t| *t == key).count(),
            n,
            "{key} {texts:?}"
        );
    }
}

#[test]
fn the_name_stands_beside_the_icon_on_the_upper_line_with_the_kinds_default() {
    let mut rig = Rig::new(true);
    rig.song.channels[1].name = "Lead".into();
    rig.song.channels[2].name = String::new();
    rig.song.add_channel(ChannelKind::EffectTrack);
    rig.song.channels[3].name = String::new();
    rig.frame(vec![]);
    let texts = rig.texts();
    let find = |label: &str| texts.iter().find(|t| t.0 == label).cloned().expect(label);
    let (_, color, _, rect) = find("Lead");
    assert_eq!(color, colors().text.to_color32());
    let head = row(1, OPEN_W * U);
    assert!(rect.left() >= NAME_X * U && rect.right() <= head.right() - PAN_W * U);
    assert!(rect.top() >= head.top() && rect.bottom() <= head.center().y + 1.0);
    for name in ["MASTER", "CHANNEL", "AUX"] {
        find(name);
    }
    // A sub-track row shows its track's name.
    let label = rig.song.channels[1].lanes[1].label.clone();
    let first = label.split(" : ").next().unwrap();
    assert!(row(2, OPEN_W * U).contains_rect(find(first).3));
}

#[test]
fn a_long_name_ends_before_the_pan_knob() {
    let mut rig = Rig::new(true);
    rig.song.channels[1].name =
        "A very long channel name that cannot fit in its row, not even at eight points".into();
    rig.frame(vec![]);
    let texts = rig.texts();
    let cut = texts
        .iter()
        .find(|t| t.0.starts_with("A "))
        .expect("a name");
    let pan = part(RowKind::Primary, 1, PAN);
    assert!(cut.3.right() <= pan.left() + 1.0, "{:?}", cut.3);
}

/// Row `i`'s part `id` in the open column.
fn part(kind: RowKind, i: usize, id: NodeId) -> Rect {
    (parts(kind, row(i, OPEN_W * U), false, &m(1.0)).into_iter())
        .find(|p| p.0 == id)
        .unwrap()
        .1
}

#[test]
fn a_tap_on_m_mutes_and_lights_the_key() {
    let mut rig = Rig::new(true);
    let mute = part(RowKind::Primary, 1, MUTE);
    let tone = |rig: &Rig| {
        (rig.texts().into_iter())
            .find(|t| t.0 == "M" && mute.contains(t.3.center()))
            .unwrap()
            .1
    };
    // The light behind the word (`gear::key_ink`).
    let light = gear::mix(
        Accent::Osc.color(&colors()),
        eframe::egui::Color32::WHITE,
        0.38,
    );
    assert_ne!(tone(&rig), light);
    // The whole area up to its edge takes the tap, not only the key drawn in it.
    rig.tap(mute.min + vec2(1.0, 1.0));
    let target = AutomationTarget {
        instance_id: 0,
        param: 2,
    };
    assert_eq!(rig.changes, [(1, target, 1.0)]);
    assert_eq!(rig.song.channels[1].params.0[2], 1.0);
    assert_eq!(tone(&rig), light);
    // The touch goes to the app's recent control.
    assert_eq!(rig.touch.map(|t| (t.0, t.1.target)), Some((1, target)));
}

#[test]
fn a_tap_on_s_toggles_solo_and_leaves_the_others_on() {
    let mut rig = Rig::new(true);
    let solo = part(RowKind::Primary, 1, SOLO);
    rig.tap(solo.center());
    assert_eq!(rig.song.channels[1].params.0[3], 1.0);
    let lit = gear::mix(
        Accent::Filter.color(&colors()),
        eframe::egui::Color32::WHITE,
        0.38,
    );
    let key = (rig.texts().into_iter())
        .find(|t| t.0 == "S" && solo.contains(t.3.center()))
        .unwrap();
    assert_eq!(key.1, lit);
    // Not exclusive: the drums' Solo goes on too, the synth's stays.
    rig.tap(part(RowKind::Primary, 4, SOLO).center());
    assert_eq!(
        (
            rig.song.channels[1].params.0[3],
            rig.song.channels[2].params.0[3]
        ),
        (1.0, 1.0)
    );
    rig.tap(solo.center());
    assert_eq!(rig.song.channels[1].params.0[3], 0.0);
    let solo3 = AutomationTarget {
        instance_id: 0,
        param: 3,
    };
    assert_eq!(
        rig.changes,
        [(1, solo3, 1.0), (2, solo3, 1.0), (1, solo3, 0.0)]
    );
}

#[test]
fn the_level_follows_a_sideways_drag_and_pan_a_vertical_one_and_a_double_tap_resets() {
    let mut rig = Rig::new(true);
    let level = part(RowKind::Primary, 1, LEVEL);
    let pan = part(RowKind::Master, 0, PAN);
    // Level: one and a half slots of travel for the whole range, one param edit stream of level changes only.
    rig.song.channels[1].params.0[0] = 0.5;
    rig.frame(vec![]);
    let slot = gear::level_parts(level, true, &m(1.0)).1.width();
    let from = level.center();
    rig.drag(from, from + vec2(0.3 * slot, 0.0));
    let v = rig.song.channels[1].params.0[0];
    assert!((v - 0.7).abs() < 0.01, "{v}");
    rig.drag(from, from + vec2(1500.0, 0.0));
    assert_eq!(rig.song.channels[1].params.0[0], 1.0);
    assert!(rig.changes.iter().all(|c| c.1.param == 0 && c.0 == 1));
    // A double tap: the Level reset, 0.85312.
    rig.tap(from);
    rig.tap(from);
    assert_eq!(rig.song.channels[1].params.0[0], widgets::UNITY);
    // The master's pan: dragged down to the left end, then reset to the middle.
    let mid = pan.center();
    rig.drag(mid, mid + vec2(0.0, 1500.0));
    assert_eq!(rig.song.channels[0].params.0[1], 0.0);
    rig.tap(mid);
    rig.tap(mid);
    assert_eq!(rig.song.channels[0].params.0[1], 0.5);
}

#[test]
fn the_closed_column_is_flat_and_has_no_mute_switch_or_level_drag() {
    // Both were tried (package 8) and taken out again on the owner's feedback: a held drag on the cell fought with moving the
    // track, and the switch was in the way.
    let mut rig = Rig::new(false);
    let cell = row(1, 2.0 * U);
    rig.song.channels[1].params.0[0] = 0.5;
    rig.frame(vec![]);
    // A drag up on the cell's right edge, held or not, changes no level.
    let from = pos2(cell.right() - 0.25 * U, cell.center().y);
    let up = from - vec2(0.0, 0.75 * cell.height());
    rig.frame(vec![Event::PointerMoved(from)]);
    rig.button(from, true);
    rig.screen.time += 0.35;
    rig.frame(vec![]);
    rig.frame(vec![Event::PointerMoved(up)]);
    rig.button(up, false);
    assert_eq!(rig.song.channels[1].params.0[0], 0.5);
    // A tap at the cell's bottom mutes nothing.
    rig.tap(pos2(cell.left() + 0.65 * U, cell.bottom() - 0.4 * U));
    assert_eq!(rig.song.channels[1].params.0[2], 0.0);
    assert!(rig.changes.is_empty(), "{:?}", rig.changes);
}

#[test]
fn the_pan_knob_and_the_level_are_drawn_inside_their_own_places() {
    let mut rig = Rig::new(true);
    rig.song.channels[1].params.0[1] = 1.0;
    rig.frame(vec![]);
    let pan = part(RowKind::Primary, 1, PAN);
    let radius = (rig.discs().into_iter())
        .filter(|c| pan.contains(c.0))
        .map(|c| c.1)
        .fold(0.0_f32, f32::max);
    assert!(
        radius > 0.25 * U && radius <= 0.5 * pan.height(),
        "{radius}"
    );
}

fn peak(channel: usize, left: f32, right: f32) -> ModuleMeter {
    ModuleMeter {
        key: ModuleKey {
            channel,
            instance_id: 0,
        },
        value: MeterSnapshot {
            peak_left: left,
            peak_right: right,
            ..MeterSnapshot::default()
        },
        analysis: Vec::new(),
    }
}

#[test]
fn the_running_level_is_at_the_closed_cells_foot_and_in_the_open_heads_fader() {
    let level_bars = |rig: &Rig, at: Rect, ink: Color32| -> Vec<Rect> {
        (rig.rects().into_iter())
            .filter(|&(b, f)| f == ink && b.height() < 0.2 * U && at.contains_rect(b))
            .map(|p| p.0)
            .collect()
    };
    let mut rig = Rig::new(false);
    rig.meters = vec![peak(1, 1.0, 0.1), peak(2, 1.0, 0.0)];
    rig.frame(vec![]);
    let cell = row(1, CELL_W * U);
    // Under the icon, which has bars of the same colour.
    let under = |r: Rect| r.with_min_y(r.center().y + 0.5 * U);
    let foot = level_bars(&rig, under(cell), rig.ink(1));
    // Two rows of small lights, the left side's over the right one's, each as many as its level is high.
    let rows = |lights: &[Rect]| {
        let top = lights.iter().map(|r| r.top()).fold(f32::MAX, f32::min);
        let upper = lights.iter().filter(|r| r.top() < top + 0.5).count();
        (upper, lights.len() - upper)
    };
    let lit = |peak: f32, n: f32| (meter(peak) * n).round() as usize;
    let (left, right) = rows(&foot);
    let n = ((CELL_W - BAR_W - 0.4) / 0.17).floor();
    // The last one is the clip light's, red at full scale.
    assert!(left > right && right == lit(0.1, n), "{left} {right} {n}");
    // The silent side stays dark.
    let one = rows(&level_bars(&rig, under(row(4, CELL_W * U)), rig.ink(2)));
    assert_eq!(one, (left, 0));
    rig.expanded = true;
    rig.frame(vec![]);
    let level = part(RowKind::Primary, 1, LEVEL);
    let (left, right) = rows(&level_bars(&rig, level, rig.ink(1)));
    assert!(left > right && right > 0, "{left} {right}");
    // None at the foot any more.
    assert_eq!(level_bars(&rig, under(cell), rig.ink(1)).len(), 0);
}

#[test]
fn hidden_sub_tracks_show_a_down_triangle_in_the_cell() {
    let mut rig = Rig::new(false);
    assert!(rig.triangles().is_empty());
    rig.song.channels[1].zipped = true;
    rig.frame(vec![]);
    // Rows now: master, synth, drums. The cell is what the colour bar leaves of the head.
    let cell = row(1, 2.0 * U);
    let (cx, b) = (cell.center().x + BAR_W * U / 2.0, cell.bottom());
    assert_eq!(
        rig.triangles(),
        [(
            vec![
                pos2(cx - 2.0 * T, b - 4.0 * T),
                pos2(cx + 2.0 * T, b - 4.0 * T),
                pos2(cx, b - 2.0 * T)
            ],
            rig.ink(1)
        )]
    );
}

/// An automation lane is seen at a glance: a curve in its channel's colour stands in its head, closed and open, and no other
/// head has one; the current one's is brighter.
#[test]
fn an_automation_lanes_head_shows_a_curve() {
    for open in [false, true] {
        let mut rig = Rig::new(open);
        let curves = |rig: &Rig| rig.curves();
        let rest = curves(&rig);
        let lanes = (rig
            .song
            .channels
            .iter()
            .flat_map(|c| c.lanes.iter().skip(1)))
        .filter(|l| l.kind == LaneKind::Automation);
        assert_eq!(rest.len(), lanes.count(), "{rest:?}");
        assert!(rest.iter().all(|c| c.1 == rig.ink(1)), "{rest:?}");
        rig.current = (1, 2);
        rig.frame(vec![]);
        let now = curves(&rig);
        let lit = now.iter().filter(|c| c.1 != rig.ink(1)).count();
        assert_eq!((now.len(), lit), (rest.len(), 1));
    }
}

#[test]
fn a_module_param_track_shows_a_slider_bound_to_the_param() {
    let mut rig = Rig::new(true);
    // Row 2 is the Pan lane (channel scope: no slider), row 3 the module lane.
    let target = module(&rig.song);
    let (pan, module) = (part(RowKind::Sub, 2, SLIDER), part(RowKind::Sub, 3, SLIDER));
    let slot = |rig: &Rig, at: Rect| {
        // The slot every slider has, as long as the cap's travel.
        let want = gear::level_parts(at, false, &m(1.0)).1;
        rig.shapes.iter().any(|s| {
            let r = s.shape.visual_bounding_rect();
            matches!(s.shape, Shape::Mesh(_))
                && r.height() < 0.3 * U
                && (r.center() - want.center()).length() < 0.1 * U
                && (r.width() - want.width()).abs() < 0.1 * U
        })
    };
    assert!(!slot(&rig, pan) && slot(&rig, module));
    // It shows the live value and sets it.
    let v0 = rig.song.channels[1].param(target).unwrap();
    let travel = 1.5 * gear::level_parts(module, false, &m(1.0)).1.width();
    let from = module.center();
    rig.drag(from, from + vec2(0.1 * travel, 0.0));
    let v = rig.song.channels[1].param(target).unwrap();
    assert!((v - (v0 + 0.1).min(1.0)).abs() < 1e-3, "{v0} → {v}");
    assert_eq!(rig.changes.last(), Some(&(1, target, v)));
    // A double tap: the param's reset value.
    let spec = crate::app::auto_record::spec(&rig.song.channels[1], target).unwrap();
    rig.tap(from);
    rig.tap(from);
    assert_eq!(rig.song.channels[1].param(target), Some(spec.reset));
}

#[test]
fn an_armed_channel_keeps_its_dot_in_the_icons_ink() {
    let mut rig = Rig::new(false);
    rig.song.add_channel(ChannelKind::AudioRecord);
    rig.song.channels[3].file.record_armed = true;
    rig.multitrack = true;
    rig.frame(vec![]);
    let cell = row(5, 2.0 * U);
    let dot = (rig.circles().into_iter())
        .find(|c| (c.1 - 0.1 * U).abs() < 1e-3)
        .unwrap();
    assert_eq!(
        (dot.0, dot.2),
        (cell.min + vec2((0.3 + BAR_W) * U, 0.3 * U), rig.ink(3))
    );
}

#[test]
fn a_tremolo_max_tracks_slider_below_min_lowers_min_in_the_song() {
    // Module 46 (Tremolo): Max below Min lowers Min to it, as the effect does with the audio's copy. Row 3's lane
    // automates a Tremolo's Max (p3) instead.
    let mut rig = Rig::new(true);
    let old = module(&rig.song);
    let ch = &mut rig.song.channels[1];
    let id = ch.rack.add(46);
    let tremolo = ch.rack.get_mut(id).unwrap();
    (tremolo.params[3], tremolo.params[4]) = (0.8, 0.5);
    let max = AutomationTarget {
        instance_id: id,
        param: 3,
    };
    let lane = ch.lanes.iter_mut().find(|l| l.target == Some(old)).unwrap();
    lane.target = Some(max);
    rig.frame(vec![]);
    let slider = part(RowKind::Sub, 3, SLIDER);
    let travel = 1.5 * gear::level_parts(slider, false, &m(1.0)).1.width();
    let from = slider.center();
    rig.drag(from, from - vec2(0.5 * travel, 0.0));
    let params = &rig.song.channels[1].rack.get(id).unwrap().params;
    assert!((params[3] - 0.3).abs() < 1e-3, "{}", params[3]);
    assert_eq!(params[4], params[3], "Min follows Max down");
}
