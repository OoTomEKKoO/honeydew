use eframe::egui::epaint::ClippedShape;
use eframe::egui::{self, Context, Event, PointerButton, RawInput, Shape, Vec2, pos2, vec2};

use super::*;
use crate::metrics::{DEFAULT_UI_SCALE, Metrics};
use crate::midi::CcLink;
use crate::theme::theme_by_id;
use crate::ui::ctrl_menu::CtrlAction;
use crate::ui::offscreen::key_tap;

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

fn area(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}

// Pad grid geometry.

// Strip geometry.

#[test]
fn strips_stack_at_the_area_height_over_the_rows_less_a_pixel() {
    let a = area(10.0, 20.0, 600.0, 200.0);
    assert_eq!(strip_rect(a, 4, 0, 1.0), area(10.0, 20.0, 600.0, 49.0));
    assert_eq!(strip_rect(a, 4, 3, 1.0), area(10.0, 170.0, 600.0, 49.0));
    assert_eq!(strip_rect(a, 4, 1, 2.0), area(10.0, 70.0, 600.0, 49.5));
}

#[test]
fn each_page_splits_the_layer_by_the_spec_weights() {
    // A 600 × 60 px strip at U = 32: a 96 px header, then the 504 px layer. Pages are 45 px rows, centred.
    let strip = area(0.0, 0.0, 600.0, 60.0);
    let widths = |page| {
        let (header, controls) = place_strip(page, strip, 32.0);
        assert_eq!(header, area(0.0, 0.0, 96.0, 60.0));
        for (_, r) in &controls {
            assert_eq!((r.top(), r.height()), (7.0, 45.0), "{page:?}");
        }
        controls
            .iter()
            .map(|(ctl, r)| (*ctl, r.left(), r.width()))
            .collect::<Vec<_>>()
    };
    use Ctl::*;
    // Weights 1 · 1 · 2 · 4 over 504 px.
    assert_eq!(
        widths(StripPage::Mix),
        [
            (Mute, 96.0, 63.0),
            (Solo, 159.0, 63.0),
            (Pan, 222.0, 126.0),
            (Level, 348.0, 252.0)
        ]
    );
    // 1 · 1 · 2 · 2 · 2, the knobs with 8 px (0.25 U) right margins: 480 px / 8.
    assert_eq!(
        widths(StripPage::Pitch),
        [
            (Sample, 96.0, 60.0),
            (Rev, 156.0, 60.0),
            (Pitch, 216.0, 120.0),
            (Stretch, 344.0, 120.0),
            (Start, 472.0, 120.0)
        ]
    );
    // Four flex 1 knobs with 8 px right margins: 472 / 4.
    assert_eq!(
        widths(StripPage::Envelope),
        [
            (Atk, 96.0, 118.0),
            (Dec, 222.0, 118.0),
            (Sus, 348.0, 118.0),
            (Rel, 474.0, 118.0)
        ]
    );
    // 2 · 1 · 1 · 2 · 1.2: 70 px per unit of weight.
    assert_eq!(
        widths(StripPage::Options),
        [
            (Hold, 96.0, 140.0),
            (Cut, 236.0, 70.0),
            (Poly, 306.0, 70.0),
            (Shift, 376.0, 140.0),
            (Aux, 516.0, 84.0)
        ]
    );
}

// Offscreen egui: the views in a real context, driven by synthetic pointer events (ppp 1, U = 32).

/// Points of vertical drag that move a knob a quarter of its range (0.24 per 192-point inch).
const KNOB_QUARTER: f32 = 200.0;
const SCREEN: Rect = Rect {
    min: pos2(0.0, 0.0),
    max: pos2(1000.0, 700.0),
};
const PADS: Rect = Rect {
    min: pos2(0.0, 0.0),
    max: pos2(1000.0, 400.0),
};
const STRIPS: Rect = Rect {
    min: pos2(0.0, 100.0),
    max: pos2(800.0, 292.0),
};
const U: f32 = 32.0;

#[derive(Clone, Copy, PartialEq)]
enum View {
    Pads,
    Strips,
}

struct Rig {
    ctx: Context,
    view: View,
    kit: DrumKit,
    state: DrumsState,
    /// The pads are locked (`lockpads`).
    locked: bool,
    actions: Vec<DrumsAction>,
    shapes: Vec<ClippedShape>,
    time: f64,
    /// The channel's CC links the strips are drawn with.
    links: Vec<CcLink>,
}

fn slot(name: &str, folder: &str) -> SamplerSlot {
    SamplerSlot {
        name: name.to_owned(),
        folder: folder.to_owned(),
        ..SamplerSlot::default()
    }
}

impl Rig {
    fn new(view: View) -> Self {
        let kit = DrumKit {
            slots: vec![
                slot("Kick 01", "Drum Samples\\Kick"),
                slot("Snare 01", "Drum Samples\\Snare"),
                slot("Hat 01", "Drum Samples\\Hat"),
            ],
            ..DrumKit::default()
        };
        let mut rig = Self {
            ctx: Context::default(),
            view,
            kit,
            state: DrumsState::default(),
            locked: false,
            actions: Vec::new(),
            shapes: Vec::new(),
            time: 0.0,
            links: Vec::new(),
        };
        rig.frame(vec![]);
        rig
    }

    fn frame(&mut self, events: Vec<Event>) {
        self.time += 1.0 / 60.0;
        let raw = RawInput {
            screen_rect: Some(SCREEN),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let (theme, m) = (
            theme_by_id(0),
            Metrics::from_pixels_per_point(1.0, DEFAULT_UI_SCALE),
        );
        let cx = UiCtx {
            theme: &theme,
            m: &m,
        };
        let (view, kit, state) = (self.view, &mut self.kit, &mut self.state);
        let (locked, links) = (self.locked, &self.links);
        let mut actions = Vec::new();
        let output = self.ctx.run(raw, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                actions = match view {
                    View::Pads => show_pads(ui, &cx, PADS, kit, state, None, locked),
                    View::Strips => show_strips(ui, &cx, STRIPS, kit, state, Color32::RED, links),
                };
            });
        });
        self.actions = actions;
        self.shapes = output.shapes;
    }

    fn button(&mut self, pos: Pos2, button: PointerButton, pressed: bool) {
        self.frame(vec![Event::PointerButton {
            pos,
            button,
            pressed,
            modifiers: Default::default(),
        }]);
    }

    fn press(&mut self, pos: Pos2) {
        self.frame(vec![Event::PointerMoved(pos)]);
        self.button(pos, PointerButton::Primary, true);
    }

    fn release(&mut self, pos: Pos2) {
        self.button(pos, PointerButton::Primary, false);
    }

    fn click(&mut self, pos: Pos2) {
        self.press(pos);
        self.release(pos);
    }

    /// Presses at `from`, moves by `by` in three steps, releases; returns every action reported on the way.
    fn drag(&mut self, from: Pos2, by: Vec2) -> Vec<DrumsAction> {
        self.press(from);
        let mut all = self.actions.clone();
        for k in 1..=3 {
            self.frame(vec![Event::PointerMoved(from + by * k as f32 / 3.0)]);
            all.extend(self.actions.clone());
        }
        self.release(from + by);
        all.extend(self.actions.clone());
        all
    }

    /// The centre of control `ctl` of strip `row` on the current page.
    fn at(&self, row: usize, ctl: Ctl) -> Pos2 {
        self.rect_at(row, ctl).center()
    }

    /// The rect of control `ctl` of strip `row` on the current page.
    fn rect_at(&self, row: usize, ctl: Ctl) -> Rect {
        let rows = self.kit.slots.len();
        let (_, controls) = place_strip(self.state.page, strip_rect(STRIPS, rows, row, 1.0), U);
        controls
            .into_iter()
            .find(|(c, _)| *c == ctl)
            .map(|(_, r)| r)
            .expect("on this page")
    }

    /// A horizontal slider's travel from 0 to 1: its track, 1 U shorter than the control.
    fn track(&self, row: usize, ctl: Ctl) -> f32 {
        self.rect_at(row, ctl).width() - U
    }

    fn header(&self, row: usize) -> Pos2 {
        let rows = self.kit.slots.len();
        place_strip(self.state.page, strip_rect(STRIPS, rows, row, 1.0), U)
            .0
            .center()
    }

    fn texts(&self) -> Vec<(String, Color32)> {
        self.shapes
            .iter()
            .filter_map(|c| match &c.shape {
                Shape::Text(t) => Some((t.galley.text().to_owned(), t.fallback_color)),
                _ => None,
            })
            .collect()
    }

    /// The centre of the first text shape reading `text`.
    fn text_at(&self, text: &str) -> Pos2 {
        self.shapes
            .iter()
            .find_map(|c| match &c.shape {
                Shape::Text(t) if t.galley.text().eq_ignore_ascii_case(text) => {
                    Some(t.pos + t.galley.rect.center().to_vec2())
                }
                _ => None,
            })
            .expect("drawn")
    }

    fn count(&self, text: &str) -> usize {
        self.texts()
            .iter()
            .filter(|(t, _)| t.eq_ignore_ascii_case(text))
            .count()
    }

    /// Whether the name on the pad at `at` is lit from behind: the chosen pad's, and the one a carried pad would land on.
    fn lit(&self, row: usize, at: Pos2) -> bool {
        let (theme, m) = (theme_by_id(0), Metrics::from_pixels_per_point(1.0, 100));
        let cx = UiCtx {
            theme: &theme,
            m: &m,
        };
        let ink = crate::ui::widgets::gear::key_ink(&cx, Some(lane_color(&self.kit, row)), 1.0);
        (self.shapes.iter()).any(|c| {
            matches!(&c.shape, Shape::Text(t) if t.fallback_color == ink
                && t.visual_bounding_rect().center().distance(at) < 20.0)
        })
    }

    /// The pads held (not picked up).
    fn held(&self) -> Vec<usize> {
        let held = self.state.fingers.iter().filter(|f| f.lifted.is_none());
        held.map(|f| f.pad).collect()
    }
}

/// The middles of the pads of a kit of `n` sounds.
fn centres(n: usize) -> Vec<Pos2> {
    let pads: Vec<usize> = (0..n).collect();
    let grid = pads::pad_grid(PADS, &pads, U);
    grid.cells.iter().map(|c| c.1.center()).collect()
}

/// A kit of `n` sounds.
fn kit_of(n: usize) -> DrumKit {
    let mut kit = DrumKit::default();
    for i in 0..n {
        kit.slots
            .push(slot(&format!("Take {i}"), "My Samples\\Kick"));
        kit.slots[i].file.id = i as u32 + 1;
    }
    kit
}

#[test]
fn a_kits_sounds_are_named_as_its_rows_and_a_new_kit_has_none() {
    let mut rig = Rig::new(View::Pads);
    for name in ["Kick", "Snare", "Hat"] {
        assert_eq!(rig.count(name), 1, "{name}");
    }
    rig.kit.slots[0].file.custom_pad_name = "Mine".into();
    rig.kit = DrumKit::default();
    rig.frame(vec![]);
    assert!(rig.texts().is_empty());
}

#[test]
fn a_pad_plays_until_its_finger_lifts_without_glissando() {
    let mut rig = Rig::new(View::Pads);
    rig.locked = true;
    let c = centres(3);
    rig.press(c[1]);
    assert_eq!(rig.actions, [DrumsAction::PadDown(1)]);
    assert_eq!(rig.held(), [1]);
    rig.frame(vec![Event::PointerMoved(c[2])]);
    assert!(rig.actions.is_empty());
    assert_eq!(rig.held(), [1]);
    rig.release(c[2]);
    assert_eq!(rig.actions, [DrumsAction::PadUp(1)]);
    assert!(rig.held().is_empty());
}

/// More sounds than a page holds: a quick swipe turns the page and ends the note, a slow drag picks the pad up.
#[test]
fn a_quick_swipe_turns_the_page() {
    let mut rig = Rig::new(View::Pads);
    rig.kit = kit_of(20);
    let c = centres(20);
    rig.frame(vec![touch(1, Start, c[5])]);
    rig.frame(vec![touch(1, Move, c[5] - vec2(60.0, 0.0))]);
    assert_eq!(rig.actions, [DrumsAction::PadUp(5)]);
    rig.frame(vec![touch(1, End, c[5] - vec2(60.0, 0.0))]);
    assert_eq!((rig.state.pad_page, rig.actions.len()), (1, 0));
    // The first seat of the second page is pad 16.
    rig.frame(vec![touch(1, Start, c[0])]);
    assert_eq!(rig.actions, [DrumsAction::PadDown(16)]);
    for _ in 0..20 {
        rig.frame(vec![]);
    }
    rig.frame(vec![touch(1, Move, c[0] + vec2(60.0, 0.0))]);
    assert!(rig.state.fingers[0].lifted.is_some());
    assert_eq!(rig.state.pad_page, 1);
}

#[test]
fn a_press_older_than_the_pads_state_plays_nothing() {
    // A song replace resets the pads while a press is held: the rest of that press, and its release, play nothing.
    let mut rig = Rig::new(View::Pads);
    let at = centres(3)[1];
    rig.press(at);
    assert_eq!(rig.actions, [DrumsAction::PadDown(1)]);
    rig.state = DrumsState::default();
    rig.frame(vec![]);
    assert!(rig.actions.is_empty());
    rig.release(at);
    assert!(rig.actions.is_empty());
}

#[test]
fn switching_the_page_switches_every_strip() {
    let mut rig = Rig::new(View::Strips);
    let pages = [
        (StripPage::Mix, &["Solo"][..]),
        (StripPage::Pitch, &["REV", "Pitch", "Stretch", "Start"][..]),
        (StripPage::Envelope, &["ATK", "DEC", "SUS", "REL"][..]),
        (
            StripPage::Options,
            &["Hold", "Cut...", "Poly", "Shift", "AUX"][..],
        ),
    ];
    for (page, _) in pages {
        rig.state.page = page;
        rig.frame(vec![]);
        for (other, others) in pages {
            for caption in others {
                let n = if other == page { 3 } else { 0 };
                assert_eq!(rig.count(caption), n, "{page:?}: {caption}");
            }
        }
    }
}

#[test]
fn strip_controls_edit_their_slot_params() {
    use DrumsAction::Param;
    let mut rig = Rig::new(View::Strips);
    // Mix: the pill flips Mute, the text toggle Solo, the sliders drag Pan and Level. The pill is the mixer's inverted
    // one: dot up in the channel colour while audible, down in `menuFill` once muted (issue #36).
    let dot = |rig: &Rig| {
        let rect = rig.rect_at(1, Ctl::Mute);
        (rig.shapes.iter()).find_map(|c| match &c.shape {
            Shape::Circle(c) if rect.contains(c.center) => {
                Some((c.center.y < rect.center().y, c.fill))
            }
            _ => None,
        })
    };
    let menu = theme_by_id(0).colors.menu_fill.to_color32();
    assert_eq!(dot(&rig), Some((true, Color32::RED)));
    rig.click(rig.at(1, Ctl::Mute));
    assert_eq!(rig.actions, [Param { slot: 1, param: 3 }]);
    assert_eq!(rig.kit.slots[1].params[3], 1.0);
    assert_eq!(dot(&rig), Some((false, menu)));
    rig.click(rig.at(2, Ctl::Solo));
    assert_eq!(rig.actions, [Param { slot: 2, param: 4 }]);
    assert_eq!(rig.kit.slots[2].params[4], 1.0);
    rig.click(rig.at(2, Ctl::Solo));
    assert_eq!(rig.kit.slots[2].params[4], 0.0);
    let quarter = rig.track(0, Ctl::Level) / 4.0;
    let all = rig.drag(rig.at(0, Ctl::Level), vec2(-quarter, 0.0));
    assert!(all.iter().all(|a| *a == Param { slot: 0, param: 0 }) && !all.is_empty());
    assert!(near(rig.kit.slots[0].params[0], 0.8531 - 0.25));
    let quarter = rig.track(0, Ctl::Pan) / 4.0;
    rig.drag(rig.at(0, Ctl::Pan), vec2(quarter, 0.0));
    assert!(near(rig.kit.slots[0].params[1], 0.75));
    // Pitch: Speed snaps to its 49 steps; Start is the other bound knob.
    rig.state.page = StripPage::Pitch;
    rig.frame(vec![]);
    // 60 points up is +0.075: 0.575 lands on step 28 of 48.
    rig.drag(rig.at(1, Ctl::Pitch), vec2(0.0, -60.0));
    assert_eq!(rig.kit.slots[1].params[2], 28.0 / 48.0);
    // Start drags at half the knob law: 0.12 of the range per inch.
    let all = rig.drag(rig.at(2, Ctl::Start), vec2(0.0, KNOB_QUARTER));
    assert!(all.contains(&Param { slot: 2, param: 10 }));
    assert!(near(rig.kit.slots[2].params[10], 0.375));
    // Envelope: ATK DEC SUS REL are params 6 to 9.
    rig.state.page = StripPage::Envelope;
    rig.frame(vec![]);
    // ATK starts at 0 and goes up; the others start at 1 and go down.
    for (ctl, p, dy) in [
        (Ctl::Atk, 6, -KNOB_QUARTER),
        (Ctl::Dec, 7, KNOB_QUARTER),
        (Ctl::Sus, 8, KNOB_QUARTER),
        (Ctl::Rel, 9, KNOB_QUARTER),
    ] {
        let all = rig.drag(rig.at(0, ctl), vec2(0.0, dy));
        assert!(all.contains(&Param { slot: 0, param: p }), "{ctl:?}");
    }
    assert!(near(rig.kit.slots[0].params[6], 0.25) && near(rig.kit.slots[0].params[9], 0.75));
    // Options: Hold is Length (5).
    rig.state.page = StripPage::Options;
    rig.frame(vec![]);
    let half = rig.track(1, Ctl::Hold) / 2.0;
    rig.drag(rig.at(1, Ctl::Hold), vec2(half, 0.0));
    assert!(near(rig.kit.slots[1].params[5], 0.5));
    // Nothing else moved.
    assert_eq!(rig.kit.slots[1].params[0], DRUM_SLOT_PARAMS[0].default);
}

#[test]
fn a_bound_strip_controls_press_is_its_slot_param_touch() {
    let mut rig = Rig::new(View::Strips);
    rig.kit.slots[1].file.id = 7;
    let press = |rig: &mut Rig, row, ctl| {
        rig.state.touch = None;
        let at = rig.at(row, ctl);
        rig.press(at);
        let touch = rig.state.touch.take();
        rig.release(at);
        touch.map(|t| (t.target.instance_id, t.target.param, t.pick))
    };
    // Instance −slot id, the slot param: Level is 0, Mute 3.
    assert_eq!(press(&mut rig, 1, Ctl::Level), Some((-7, 0, None)));
    assert_eq!(press(&mut rig, 1, Ctl::Mute), Some((-7, 3, None)));
    // Bound to no slot param: no touch.
    rig.state.page = StripPage::Pitch;
    rig.frame(vec![]);
    assert_eq!(press(&mut rig, 1, Ctl::Stretch), None);
    assert_eq!(press(&mut rig, 1, Ctl::Pitch), Some((-7, 2, None)));
}

#[test]
fn a_strip_controls_menu_unlinks_only_a_linked_slot_param_and_unbound_knobs_have_no_link_items() {
    let mut rig = Rig::new(View::Strips);
    rig.kit.slots[1].file.id = 7;
    // The channel links CC 20 to slot 7's Level (instance −7, param 0).
    rig.links = vec![CcLink {
        cc: 20,
        instance_id: -7,
        param: 0,
    }];
    let menu = |rig: &mut Rig, row, ctl| {
        let at = rig.at(row, ctl);
        rig.frame(vec![Event::PointerMoved(at)]);
        rig.button(at, PointerButton::Secondary, true);
        rig.button(at, PointerButton::Secondary, false);
        rig.frame(vec![]);
    };
    let escape = |rig: &mut Rig| rig.frame(key_tap(egui::Key::Escape, Default::default()));
    let unlink = |rig: &mut Rig, row, ctl| {
        menu(rig, row, ctl);
        // The secondary press was a touch of its own.
        rig.state.touch = None;
        rig.click(rig.text_at("Unlink from MIDI CC"));
        let touch = rig.state.touch.take();
        escape(rig);
        touch.map(|t| (t.target.instance_id, t.target.param, t.pick))
    };
    assert_eq!(
        unlink(&mut rig, 1, Ctl::Level),
        Some((-7, 0, Some(CtrlAction::UnlinkMidiCc)))
    );
    // Its Mute is not linked: dimmed, nothing picked.
    assert_eq!(unlink(&mut rig, 1, Ctl::Mute), None);
    // Stretch is bound to no slot param: Reset only.
    rig.state.page = StripPage::Pitch;
    rig.frame(vec![]);
    menu(&mut rig, 1, Ctl::Stretch);
    assert_eq!(rig.count("Reset"), 1);
    assert_eq!(rig.count("Link to MIDI CC"), 0);
}

#[test]
fn strip_controls_offer_fine_tune_control_for_slot_params_but_mute_and_solo() {
    let mut rig = Rig::new(View::Strips);
    let offers = |rig: &mut Rig, ctl| {
        let at = rig.at(1, ctl);
        rig.frame(vec![Event::PointerMoved(at)]);
        rig.button(at, PointerButton::Secondary, true);
        rig.button(at, PointerButton::Secondary, false);
        rig.frame(vec![]);
        let open = rig.count("Reset") == 1 || rig.count("Add automation track") == 1;
        assert!(open, "{ctl:?}: the menu is open");
        let offered = rig.count("Fine tune control") == 1;
        rig.frame(key_tap(egui::Key::Escape, Default::default()));
        rig.frame(vec![]);
        offered
    };
    // Mix page: Level and Pan, not Mute or Solo (their menus have no Reset: toggles).
    assert!(offers(&mut rig, Ctl::Level));
    assert!(offers(&mut rig, Ctl::Pan));
    assert!(!offers(&mut rig, Ctl::Mute));
    assert!(!offers(&mut rig, Ctl::Solo));
    // Pitch page: the Pitch knob (Speed, p2) and Start (p10); Stretch is bound to no slot param.
    rig.state.page = StripPage::Pitch;
    rig.frame(vec![]);
    assert!(offers(&mut rig, Ctl::Pitch));
    assert!(offers(&mut rig, Ctl::Start));
    assert!(!offers(&mut rig, Ctl::Stretch));
    // The envelope knobs (p6…p9) and Hold (Length, p5).
    rig.state.page = StripPage::Envelope;
    rig.frame(vec![]);
    for ctl in [Ctl::Atk, Ctl::Dec, Ctl::Sus, Ctl::Rel] {
        assert!(offers(&mut rig, ctl), "{ctl:?}");
    }
    rig.state.page = StripPage::Options;
    rig.frame(vec![]);
    assert!(offers(&mut rig, Ctl::Hold));
}

#[test]
fn the_cut_menu_picks_the_cut_group() {
    let mut rig = Rig::new(View::Strips);
    rig.state.page = StripPage::Options;
    rig.frame(vec![]);
    rig.click(rig.at(1, Ctl::Cut));
    rig.frame(vec![]);
    for item in CUT_ITEMS {
        assert_eq!(rig.count(item), 1, "{item}");
    }
    rig.click(rig.text_at("Cut group B"));
    assert_eq!(rig.actions, [DrumsAction::CutGroup(1)]);
    assert_eq!(rig.kit.slots[1].cut_group, 2);
    rig.frame(vec![]);
    assert_eq!(rig.count("Cut group B"), 0, "closed");
}

// ---- The strip controls' looks, value laws and actions ----

#[test]
fn the_strip_value_laws() {
    // Pitch: trunc(48v − 24), no sign or unit; truncated toward zero, not rounded (0.96 and −0.96 are 0).
    for (v, want) in [
        (0.0, "-24"),
        (0.25, "-12"),
        (0.48, "0"),
        (0.5, "0"),
        (0.52, "0"),
        (0.75, "12"),
        (1.0, "24"),
    ] {
        assert_eq!(pitch_text(v), want, "{v}");
    }
    // Stretch: ratio 2^(2v − 1), `%.2f`; the knob sits at log2(ratio)/2 + 0.5.
    for (v, ratio, text) in [(0.0, 0.5, "0.50"), (0.5, 1.0, "1.00"), (1.0, 2.0, "2.00")] {
        assert_eq!(stretch_ratio(v), ratio, "{v}");
        assert_eq!(stretch_text(v), text, "{v}");
        assert_eq!(stretch_value(ratio), v, "{ratio}");
    }
    assert_eq!(stretch_text(0.75), "1.41");
    // Out of the knob's range, or not a number: held to an end, or at rest.
    assert_eq!((stretch_value(4.0), stretch_value(f64::NAN)), (1.0, 0.5));
    // Shift: k = trunc(64v − 32), the centre step twice as wide (31/64 < v < 33/64 is 0).
    let below = |v: f32| f32::from_bits(v.to_bits() - 1);
    let above = |v: f32| f32::from_bits(v.to_bits() + 1);
    let (lo, hi) = (31.0 / 64.0, 33.0 / 64.0);
    assert_eq!(
        [lo, above(lo), 0.5, below(hi), hi].map(shift_step),
        [-1, 0, 0, 0, 1]
    );
    assert_eq!((shift_step(0.0), shift_step(1.0)), (-32, 32));
    // Text: trunc(k/128 beat × 400), percent of a sixteenth: k = 1 → 3, 8 → 25, 32 → 100.
    let at = |k: i32| (k + 32) as f32 / 64.0;
    for (k, want) in [
        (1, "3"),
        (5, "15"),
        (-5, "-15"),
        (8, "25"),
        (32, "100"),
        (0, "0"),
        (-1, "-3"),
        (-32, "-100"),
    ] {
        assert_eq!(shift_text(at(k)), want, "k {k}");
    }
}

impl Rig {
    /// Every text shape: text, centre, font size (px) and colour.
    fn text_shapes(&self) -> Vec<(String, Pos2, f32, Color32)> {
        (self.shapes.iter())
            .filter_map(|c| match &c.shape {
                Shape::Text(t) => Some((
                    t.galley.text().to_owned(),
                    t.pos + t.galley.rect.center().to_vec2(),
                    t.galley.job.sections[0].format.font_id.size,
                    t.fallback_color,
                )),
                _ => None,
            })
            .collect()
    }

    /// The text shapes centred inside `rect`.
    fn texts_in(&self, rect: Rect) -> Vec<(String, Pos2, f32, Color32)> {
        let shapes = self.text_shapes().into_iter();
        shapes.filter(|t| rect.contains(t.1)).collect()
    }

    /// The last disc drawn centred on `at`: radius and fill.
    fn disc(&self, at: Pos2) -> Option<(f32, Color32)> {
        (self.shapes.iter().rev()).find_map(|c| match &c.shape {
            Shape::Circle(c) if (c.center - at).length() < 0.01 => Some((c.radius, c.fill)),
            _ => None,
        })
    }

    /// A frame with the pointer gone: nothing hovered.
    fn away(&mut self) {
        self.frame(vec![Event::PointerGone]);
    }

    /// Opens control `ctl`'s parameter menu on strip `row` with a secondary click.
    fn param_menu(&mut self, row: usize, ctl: Ctl) {
        let at = self.at(row, ctl);
        self.frame(vec![Event::PointerMoved(at)]);
        self.button(at, PointerButton::Secondary, true);
        self.button(at, PointerButton::Secondary, false);
        self.frame(vec![]);
    }
}

fn colors() -> (Color32, Color32) {
    let colors = theme_by_id(0).colors;
    (colors.text.to_color32(), colors.module_fill.to_color32())
}

#[test]
fn strip_knobs_caption_a_left_column_and_show_a_fixed_8_pt_value_on_the_disc() {
    let mut rig = Rig::new(View::Strips);
    rig.kit.slots[0].params[10] = 0.0;
    let column = |rect: Rect| Rect::from_min_size(rect.min, vec2(1.25 * U, rect.height()));
    let check = |rig: &Rig, ctl: Ctl, caption: &str, value: Option<&str>| {
        let rect = rig.rect_at(0, ctl);
        let texts = rig.texts_in(rect);
        let (text, at, px, color) = texts
            .iter()
            .find(|t| t.0 == caption)
            .cloned()
            .unwrap_or_else(|| panic!("{caption}: {texts:?}"));
        assert_eq!((text.as_str(), px, color), (caption, 16.0, Color32::RED));
        assert!(
            (at - column(rect).center()).length() < 1.0,
            "{caption} at {at:?}"
        );
        let disc = rect.with_min_x(rect.left() + 1.25 * U);
        let values: Vec<_> = texts.iter().filter(|t| t.0 != caption).collect();
        match value {
            Some(value) => {
                assert_eq!(values.len(), 1, "{caption}: {values:?}");
                let (text, at, px, color) = values[0].clone();
                assert_eq!((text.as_str(), px, color), (value, 16.0, Color32::RED));
                assert!((at - disc.center()).length() < 1.0, "{value} at {at:?}");
            }
            None => assert!(values.is_empty(), "{caption}: {values:?}"),
        }
    };
    rig.state.page = StripPage::Pitch;
    rig.frame(vec![]);
    check(&rig, Ctl::Pitch, "Pitch", Some("0"));
    check(&rig, Ctl::Stretch, "Stretch", Some("1.00"));
    // Never fitted: the widest Start text stays 8 pt.
    check(&rig, Ctl::Start, "Start", Some("-500"));
    rig.state.page = StripPage::Envelope;
    rig.frame(vec![]);
    for (ctl, caption) in [
        (Ctl::Atk, "ATK"),
        (Ctl::Dec, "DEC"),
        (Ctl::Sus, "SUS"),
        (Ctl::Rel, "REL"),
    ] {
        check(&rig, ctl, caption, None);
    }
    rig.state.page = StripPage::Options;
    rig.frame(vec![]);
    check(&rig, Ctl::Shift, "Shift", Some("0"));
}

#[test]
fn strip_knobs_reset_to_their_own_values_rel_to_0() {
    let mut rig = Rig::new(View::Strips);
    let reset = |rig: &mut Rig, ctl: Ctl| {
        // A second apart from any other touch, then two touch-downs: the second resets.
        rig.time += 1.0;
        let at = rig.at(1, ctl);
        rig.click(at);
        rig.press(at);
        rig.release(at);
    };
    rig.state.page = StripPage::Envelope;
    rig.frame(vec![]);
    for (ctl, p, want) in [
        (Ctl::Atk, 6, 0.0),
        (Ctl::Dec, 7, 1.0),
        (Ctl::Sus, 8, 1.0),
        (Ctl::Rel, 9, 0.0),
    ] {
        rig.kit.slots[1].params[p] = 0.3;
        reset(&mut rig, ctl);
        assert_eq!(rig.kit.slots[1].params[p], want, "{ctl:?}");
    }
    rig.state.page = StripPage::Pitch;
    rig.frame(vec![]);
    for (ctl, p) in [(Ctl::Pitch, 2), (Ctl::Start, 10)] {
        rig.kit.slots[1].params[p] = 0.3;
        reset(&mut rig, ctl);
        assert_eq!(rig.kit.slots[1].params[p], 0.5, "{ctl:?}");
    }
}

#[test]
fn rev_poly_and_solo_are_discs_lit_in_text_when_on() {
    let (text, module_fill) = colors();
    let mut rig = Rig::new(View::Strips);
    // (page, control, k, label px)
    for (page, ctl, k, px) in [
        (StripPage::Pitch, Ctl::Rev, 0.9, 16.0),
        (StripPage::Options, Ctl::Poly, 0.8, 20.0),
        (StripPage::Mix, Ctl::Solo, 0.9, 16.0),
    ] {
        rig.state.page = page;
        rig.away();
        let rect = rig.rect_at(1, ctl);
        let r = k * 0.5 * rect.width().min(rect.height());
        let look = |rig: &Rig| {
            let label = rig.texts_in(rect).into_iter().next().expect("a label");
            let disc = rig.disc(rect.center()).expect("a disc");
            assert!(near(disc.0, r), "{ctl:?}: {} vs {r}", disc.0);
            assert_eq!(label.2, px, "{ctl:?}");
            (disc.1, label.3)
        };
        // `Poly` starts on (MAIN@1050 defaults to 1), the others off.
        let on = ctl == Ctl::Poly;
        let lit = |on: bool| {
            if on {
                (text, module_fill)
            } else {
                (module_fill, text)
            }
        };
        assert_eq!(look(&rig), lit(on), "{ctl:?}");
        rig.click(rect.center());
        rig.away();
        assert_eq!(look(&rig), lit(!on), "{ctl:?} flipped");
        // A press grows the disc by 5 %.
        rig.press(rect.center());
        rig.frame(vec![]);
        let grown = rig.disc(rect.center()).expect("a disc").0;
        assert!(near(grown, 1.05 * r), "{ctl:?}: {grown}");
        rig.release(rect.center());
        rig.click(rect.center());
    }
}

#[test]
fn rev_and_poly_toggle_the_slots_main_flags() {
    let mut rig = Rig::new(View::Strips);
    rig.state.page = StripPage::Pitch;
    rig.frame(vec![]);
    rig.click(rig.at(1, Ctl::Rev));
    assert_eq!(rig.actions, [DrumsAction::Reverse(1)]);
    assert!(rig.kit.slots[1].file.reverse);
    rig.click(rig.at(1, Ctl::Rev));
    assert!(!rig.kit.slots[1].file.reverse);
    rig.state.page = StripPage::Options;
    rig.frame(vec![]);
    rig.click(rig.at(2, Ctl::Poly));
    assert_eq!(rig.actions, [DrumsAction::Poly(2)]);
    assert!(!rig.kit.slots[2].file.overlapping_voices);
    // Neither is bound to a slot param: no touch, and no parameter menu.
    assert_eq!(rig.state.touch, None);
    rig.param_menu(2, Ctl::Poly);
    assert_eq!(rig.count("Add automation track"), 0);
}

#[test]
fn the_icon_button_is_a_hidden_disc_under_a_text_icon_and_asks_for_the_pads_sample_picker() {
    let (text, module_fill) = colors();
    let mut rig = Rig::new(View::Strips);
    rig.state.page = StripPage::Pitch;
    rig.away();
    let rect = rig.rect_at(2, Ctl::Sample);
    let r = 0.9 * 0.5 * rect.width().min(rect.height());
    let disc = rig.disc(rect.center()).expect("a disc");
    assert!(near(disc.0, r) && disc.1 == module_fill, "{disc:?}");
    // Every tap acts: no on state.
    for _ in 0..2 {
        rig.click(rect.center());
        assert_eq!(rig.actions, [DrumsAction::LoadSample(2)]);
        rig.away();
        assert_eq!(rig.disc(rect.center()).map(|d| d.1), Some(module_fill));
    }
    // The icon is the only ink: no `text` disc of the button's size behind it.
    let behind = |c: &ClippedShape| {
        matches!(&c.shape, Shape::Circle(c)
            if c.fill == text && c.radius > r / 2.0 && rect.contains(c.center))
    };
    assert!(!rig.shapes.iter().any(behind));
}

#[test]
fn stretch_follows_the_finger_in_its_text_and_sets_the_str1_ratio_on_release() {
    let mut rig = Rig::new(View::Strips);
    rig.state.page = StripPage::Pitch;
    rig.frame(vec![]);
    let at = rig.at(1, Ctl::Stretch);
    rig.press(at);
    for k in 1..=3 {
        rig.frame(vec![Event::PointerMoved(
            at - vec2(0.0, KNOB_QUARTER * k as f32 / 3.0),
        )]);
        assert!(rig.actions.is_empty(), "{:?}", rig.actions);
    }
    // Held: the slot keeps ratio 1, the knob reads 2^(2·0.75 − 1).
    let str1 = |rig: &Rig| {
        let file = &rig.kit.slots[1].file;
        (file.stretch_mode, file.stretch_ratio)
    };
    assert_eq!(str1(&rig), (0, 1.0));
    assert_eq!(rig.count("1.41"), 1);
    rig.release(at - vec2(0.0, KNOB_QUARTER));
    assert_eq!(rig.actions, [DrumsAction::Stretch(1)]);
    let (mode, ratio) = str1(&rig);
    assert!(
        mode == 1 && (ratio - 2f64.sqrt()).abs() < 1e-6,
        "{mode} {ratio}"
    );
    rig.frame(vec![]);
    assert_eq!(rig.count("1.41"), 1, "the knob shows the stored ratio");
    // `Reset` from the parameter menu, with no finger on the knob, applies at once: ratio 1, mode 0.
    rig.param_menu(1, Ctl::Stretch);
    rig.click(rig.text_at("Reset"));
    assert_eq!(rig.actions, [DrumsAction::Stretch(1)]);
    assert_eq!(str1(&rig), (0, 1.0));
    // The same ratio again does nothing: a double tap at 1.00.
    rig.time += 1.0;
    rig.click(at);
    rig.press(at);
    assert!(rig.actions.is_empty());
    rig.release(at);
    assert!(rig.actions.is_empty());
    assert_eq!(str1(&rig), (0, 1.0));
}

#[test]
fn shift_writes_the_beat_offset_and_its_control_value_when_its_step_changes() {
    let mut rig = Rig::new(View::Strips);
    rig.state.page = StripPage::Options;
    rig.frame(vec![]);
    let at = rig.at(1, Ctl::Shift);
    let file = |rig: &Rig| rig.kit.slots[1].file.clone();
    // 216 points up: v = 0.77, k = 17, offset 17/128 beat, shown as 53 (% of a sixteenth). Written at the release.
    let all = rig.drag(at, vec2(0.0, -216.0));
    assert_eq!(all, [DrumsAction::Shift(1)]);
    let after = file(&rig);
    assert_eq!(after.beat_offset, 17.0 / 128.0);
    assert!(near(after.beat_offset_control, 0.77), "{after:?}");
    rig.frame(vec![]);
    assert_eq!(rig.count("53"), 1);
    // A move inside the step (8 points: +0.01) writes nothing, @1045 included.
    rig.time += 1.0;
    let all = rig.drag(at, vec2(0.0, -8.0));
    assert!(all.is_empty(), "{all:?}");
    assert_eq!(file(&rig), after);
}

#[test]
fn a_stretch_that_lands_on_the_stored_ratio_does_nothing() {
    // A stretch to the stored ratio does nothing. At ratio 2 the knob is at its top: down, then back up past it, ends
    // where it started.
    let mut rig = Rig::new(View::Strips);
    (
        rig.kit.slots[1].file.stretch_mode,
        rig.kit.slots[1].file.stretch_ratio,
    ) = (1, 2.0);
    rig.state.page = StripPage::Pitch;
    rig.frame(vec![]);
    let at = rig.at(1, Ctl::Stretch);
    rig.press(at);
    let mut all = Vec::new();
    for dy in [50.0, 100.0, -100.0, -300.0] {
        rig.frame(vec![Event::PointerMoved(at + vec2(0.0, dy))]);
        all.extend(rig.actions.clone());
    }
    assert_eq!(rig.count("2.00"), 1, "back at the top");
    rig.release(at - vec2(0.0, 300.0));
    all.extend(rig.actions.clone());
    assert!(all.is_empty(), "{all:?}");
    assert_eq!(rig.kit.slots[1].file.stretch_ratio, 2.0);
}

#[test]
fn the_cut_menu_shows_no_current_item() {
    // Its current item is never synced from the slot; the header badge is the only display.
    let mut rig = Rig::new(View::Strips);
    rig.kit.slots[1].cut_group = 2;
    rig.state.page = StripPage::Options;
    rig.frame(vec![]);
    rig.click(rig.at(1, Ctl::Cut));
    rig.frame(vec![]);
    let color = |rig: &Rig, item: &str| rig.texts().into_iter().find(|t| t.0 == item).map(|t| t.1);
    let plain = color(&rig, "Cut group A");
    assert!(plain.is_some());
    for item in CUT_ITEMS {
        assert_eq!(color(&rig, item), plain, "{item}");
    }
}

#[test]
fn the_header_cells_keep_their_room_but_are_neither_drawn_nor_sensed() {
    // The host's row headers (the step view's) fill them.
    let mut rig = Rig::new(View::Strips);
    rig.frame(vec![]);
    assert!(rig.texts().iter().all(|(t, _)| t != "Hat"), "a header name");
    rig.click(rig.header(1));
    rig.frame(vec![Event::PointerMoved(rig.header(1))]);
    rig.button(rig.header(1), PointerButton::Secondary, true);
    rig.button(rig.header(1), PointerButton::Secondary, false);
    assert!(rig.actions.is_empty());
    assert!(rig.header(1).x < rig.at(1, Ctl::Mute).x);
}

#[test]
fn the_level_slider_resets_to_its_own_value_not_the_stored_default() {
    let mut rig = Rig::new(View::Strips);
    assert_eq!(rig.kit.slots[1].params[0], 0.8531);
    // A double tap resets the strip's Level to 0.90909, not to the 0.8531 a new slot stores, on the second
    // touch-down.
    let at = rig.at(1, Ctl::Level);
    rig.click(at);
    assert_eq!(rig.kit.slots[1].params[0], 0.8531);
    rig.press(at);
    assert_eq!(rig.kit.slots[1].params[0], 0.90909);
    assert_eq!(rig.actions, [DrumsAction::Param { slot: 1, param: 0 }]);
    rig.release(at);
    // Other bound controls reset to their stored default.
    let pan = rig.at(1, Ctl::Pan);
    rig.kit.slots[1].params[1] = 0.75;
    // A second apart, so these two clicks are not the third and fourth of a run.
    rig.time += 1.0;
    rig.click(pan);
    rig.click(pan);
    assert_eq!(rig.kit.slots[1].params[1], 0.5);
}

#[test]
fn a_tap_within_one_frame_still_plays_the_pad() {
    let mut rig = Rig::new(View::Pads);
    let at = centres(3)[2];
    rig.frame(vec![Event::PointerMoved(at)]);
    let button = |pressed| Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    };
    rig.frame(vec![button(true), button(false)]);
    assert_eq!(
        rig.actions,
        [DrumsAction::PadDown(2), DrumsAction::PadUp(2)]
    );
    assert!(rig.state.fingers.is_empty());
    // A tap beside the pads still does nothing (the gaps between them belong to the nearest one).
    let beside = PADS.right_bottom() + vec2(4.0, 4.0);
    rig.frame(vec![Event::PointerMoved(beside)]);
    let off = |pressed| Event::PointerButton {
        pos: beside,
        button: PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    };
    rig.frame(vec![off(true), off(false)]);
    assert!(rig.actions.is_empty());
}

#[test]
fn a_row_header_shows_the_custom_name_alone_else_the_folder_over_the_file_name() {
    // Line 1 is the custom name (`MAIN`@1051) if present, else the sample file's parent folder; line 2, the file name
    // (`MAIN`@12), only without a custom name.
    let mut slot = SamplerSlot {
        name: "Big Kick".into(),
        folder: "My Samples/Kicks".into(),
        ..SamplerSlot::default()
    };
    assert_eq!(row_lines(&slot), ("Kicks", "Big Kick"));
    slot.file.custom_pad_name = "Mine".into();
    assert_eq!(row_lines(&slot), ("Mine", ""));
}

#[test]
fn the_meter_level_is_minus_60_to_plus_6_db_over_0_to_1() {
    // f = (20·log10 L + 60)/66 = 0.30303·log10 L + 0.90909, 0 below L = 0.001, capped at 1.
    assert_eq!(meter_level(0.0), 0.0);
    assert_eq!(meter_level(0.0009), 0.0);
    assert!(meter_level(0.001).abs() < 1e-6);
    assert!((meter_level(1.0) - 60.0 / 66.0).abs() < 1e-6);
    assert!((meter_level(0.1) - 40.0 / 66.0).abs() < 1e-6);
    assert_eq!(meter_level(4.0), 1.0);
}

// Touches and rearranging.

fn touch(id: u64, phase: egui::TouchPhase, pos: Pos2) -> Event {
    Event::Touch {
        device_id: egui::TouchDeviceId(0),
        id: egui::TouchId(id),
        phase,
        pos,
        force: None,
    }
}

use egui::TouchPhase::{End, Move, Start};

#[test]
fn every_finger_plays_its_own_pad_and_one_on_a_held_pad_ends_that_note_first() {
    let mut rig = Rig::new(View::Pads);
    let c = centres(3);
    rig.frame(vec![touch(1, Start, c[0])]);
    rig.frame(vec![touch(2, Start, c[1])]);
    assert_eq!(rig.actions, [DrumsAction::PadDown(1)]);
    assert_eq!(rig.held(), [0, 1]);
    // A third finger on pad 0: the first finger's note ends, then pad 0 plays again; the first finger's lift is
    // nothing more.
    rig.frame(vec![touch(3, Start, c[0] + vec2(5.0, 0.0))]);
    assert_eq!(
        rig.actions,
        [DrumsAction::PadUp(0), DrumsAction::PadDown(0)]
    );
    assert_eq!(rig.held(), [1, 0]);
    rig.frame(vec![touch(1, End, c[0])]);
    assert!(rig.actions.is_empty());
    rig.frame(vec![touch(2, End, c[1]), touch(3, End, c[0])]);
    assert_eq!(rig.actions, [DrumsAction::PadUp(1), DrumsAction::PadUp(0)]);
    assert!(rig.state.fingers.is_empty());
}

#[test]
fn a_held_pad_moved_past_trunc_1_5_u_is_picked_up_unless_the_pads_are_locked() {
    // U = 32: trunc(48) px on x or y.
    let mut rig = Rig::new(View::Pads);
    let c = centres(3)[0];
    rig.frame(vec![touch(1, Start, c)]);
    rig.frame(vec![touch(1, Move, c + vec2(48.0, -48.0))]);
    assert!(rig.actions.is_empty());
    assert_eq!(rig.held(), [0]);
    rig.frame(vec![touch(1, Move, c + vec2(0.0, 49.0))]);
    assert_eq!(rig.actions, [DrumsAction::PadUp(0)]);
    assert!(rig.held().is_empty() && rig.state.fingers[0].lifted.is_some());
    // Locked, the pad stays held wherever the finger goes.
    let mut rig = Rig::new(View::Pads);
    rig.locked = true;
    rig.frame(vec![touch(1, Start, c)]);
    rig.frame(vec![touch(1, Move, c + vec2(200.0, 100.0))]);
    assert!(rig.actions.is_empty());
    assert_eq!(rig.held(), [0]);
}

/// Pad 0 picked up by finger 1 and carried to `to`; the frame that picks it up is the first of its shrinking.
fn carry(rig: &mut Rig, to: Pos2) {
    let c = centres(3)[0];
    rig.frame(vec![touch(1, Start, c)]);
    rig.frame(vec![touch(1, Move, to)]);
}

#[test]
fn dropping_on_another_pad_swaps_the_two_and_anywhere_else_does_nothing() {
    let c = centres(3);
    let mut rig = Rig::new(View::Pads);
    carry(&mut rig, c[2]);
    rig.frame(vec![]);
    // Lit while it is under the finger's pad.
    assert!(rig.lit(2, c[2]) && !rig.lit(1, c[1]));
    rig.frame(vec![touch(1, End, c[2])]);
    assert_eq!(rig.actions, [DrumsAction::Swap(0, 2)]);
    assert!(rig.state.fingers.is_empty());
    // Between the pads, or back home: nothing.
    for to in [pos2(2.0, 2.0), c[0] + vec2(0.0, 30.0)] {
        let mut rig = Rig::new(View::Pads);
        carry(&mut rig, c[2]);
        rig.frame(vec![touch(1, Move, to)]);
        rig.frame(vec![touch(1, End, to)]);
        assert!(rig.actions.is_empty(), "{to:?}");
    }
}

#[test]
fn a_finger_down_again_without_its_lift_lets_go_of_its_pad_first() {
    // A lost lift (the finger id reused): the old hold ends, so its note never hangs.
    let mut rig = Rig::new(View::Pads);
    let c = centres(3);
    rig.frame(vec![touch(1, Start, c[0])]);
    rig.frame(vec![touch(1, Start, c[2])]);
    assert_eq!(
        rig.actions,
        [DrumsAction::PadUp(0), DrumsAction::PadDown(2)]
    );
    assert_eq!(rig.held(), [2]);
}

// ---- the pad Send menu ----

#[test]
fn the_aux_menu_is_default_the_send_channels_and_create_fx_channel() {
    let sends = [(4, "Effect 4".to_owned()), (9, "Verb".to_owned())];
    let items = |target| -> Vec<(String, bool)> {
        aux_menu(target, &sends)
            .into_iter()
            .map(|i| (i.label.into_owned(), i.current))
            .collect()
    };
    let item = |label: &str, current| (label.to_owned(), current);
    // The current target highlighted.
    assert_eq!(
        items(-1),
        [
            item("Default", true),
            item("Effect 4", false),
            item("Verb", false),
            item("Create FX Channel", false),
        ]
    );
    assert_eq!(items(9)[2], item("Verb", true));
    // A file's 0 (the master) is no item: none is current.
    assert!(items(0).iter().all(|(_, current)| !current));
}

#[test]
fn the_aux_menu_sets_the_pads_send_target() {
    let mut rig = Rig::new(View::Strips);
    rig.state.page = StripPage::Options;
    rig.state.sends = vec![(4, "Effect 4".to_owned())];
    rig.frame(vec![]);
    let open = |rig: &mut Rig| {
        rig.click(rig.at(1, Ctl::Aux));
        rig.frame(vec![]);
    };
    open(&mut rig);
    rig.click(rig.text_at("Effect 4"));
    assert_eq!(rig.actions, [DrumsAction::SendTarget(1)]);
    assert_eq!(rig.kit.slots[1].file.send_target, 4);
    rig.frame(vec![]);
    assert_eq!(rig.count("Effect 4"), 0, "closed");
    open(&mut rig);
    rig.click(rig.text_at("Default"));
    assert_eq!(rig.actions, [DrumsAction::SendTarget(1)]);
    assert_eq!(rig.kit.slots[1].file.send_target, -1);
    // `Create FX Channel` is the host's: a new send channel the pad then targets.
    rig.frame(vec![]);
    open(&mut rig);
    rig.click(rig.text_at("Create FX Channel"));
    assert_eq!(rig.actions, [DrumsAction::CreateFxChannel(1)]);
    assert_eq!(rig.kit.slots[1].file.send_target, -1);
}

#[test]
fn create_fx_channel_targets_a_new_effect_channel_from_the_pad() {
    let mut song = crate::song::Song::default();
    song.add_channel(crate::song::ChannelKind::Drums);
    song.add_channel(crate::song::ChannelKind::EffectTrack);
    assert_eq!(send_channels(&song), [(2, "Effect 2".to_owned())]);
    assert_eq!(create_pad_send(&mut song, 1, 3), Some(3));
    let new = &song.channels[3];
    assert_eq!(
        (new.kind, new.name.as_str()),
        (crate::song::ChannelKind::EffectTrack, "Effect 3")
    );
    let kit = song.channels[1].drum_kit.as_ref().unwrap();
    assert_eq!(kit.slots[3].file.send_target, 3);
    // No such slot: no channel.
    assert_eq!(create_pad_send(&mut song, 1, 99), None);
    assert_eq!(song.channels.len(), 4);
}

/// The lane header's one line: a custom name, else the kind its folder or its sample's name tells, else the folder.
#[test]
fn a_lane_is_titled_by_its_kind() {
    let title = |name: &str, folder: &str| lane_title(&slot(name, folder)).to_owned();
    assert_eq!(title("808 01", "Drum Samples\\Closed Hat"), "Closed Hat");
    assert_eq!(title("Deep Warehouse Kick 04", "My Samples"), "Kick");
    assert_eq!(title("Door 7", "Field Recordings"), "Field Recordings");
    let mut named = slot("Deep Kick", "My Samples");
    named.file.custom_pad_name = "Mine".into();
    assert_eq!(lane_title(&named), "Mine");
}

/// Lanes tell themselves apart by colour: each kind has its own, a second lane of a kind another tone, and a colour given
/// by hand wins and leaves the others as they are.
#[test]
fn every_lane_of_a_kit_has_a_colour_of_its_own() {
    let mut kit = DrumKit::default();
    for (name, folder) in [
        ("Kick 01", "Kick"),
        ("Snare 01", "Snare"),
        ("Kick 02", "Kick"),
        ("Kick 03", "Kick"),
        ("Door", "Field"),
        ("Tap", "Field"),
    ] {
        kit.insert_slot(kit.slots.len(), slot(name, folder));
    }
    let colors = |kit: &DrumKit| -> Vec<Color32> { (0..6).map(|i| lane_color(kit, i)).collect() };
    let all = colors(&kit);
    for a in 0..6 {
        for b in 0..a {
            assert_ne!(all[a], all[b], "lanes {a} and {b}");
        }
    }
    kit.slots[1].file.lane_color = Some([1, 2, 3]);
    let given = colors(&kit);
    assert_eq!(given[1], lane_look([1, 2, 3]));
    assert_eq!((given[0], &given[2..]), (all[0], &all[2..]));
    assert_eq!(lane_color(&kit, 9), Color32::GRAY);
}

/// The finger's way over the sample window, a frame each, as the page draws it: [`envelope`] under `id`.
fn over_the_window(
    area: Rect,
    kit: &mut DrumKit,
    time: WaveTime,
    way: &[Pos2],
) -> Vec<DrumsAction> {
    let m = Metrics::from_pixels_per_point(1.0, DEFAULT_UI_SCALE);
    let theme = theme_by_id(0);
    let cx = UiCtx {
        theme: &theme,
        m: &m,
    };
    let ctx = Context::default();
    let (mut state, mut done) = (DrumsState::default(), Vec::new());
    let press = |pos: Pos2, pressed: bool| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    };
    let (first, last) = (way[0], way[way.len() - 1]);
    let mut frames = vec![vec![Event::PointerMoved(first)], vec![press(first, true)]];
    frames.extend(way[1..].iter().map(|&p| vec![Event::PointerMoved(p)]));
    frames.push(vec![press(last, false)]);
    for (i, events) in frames.into_iter().enumerate() {
        let raw = RawInput {
            screen_rect: Some(SCREEN),
            time: Some(i as f64 / 60.0),
            events,
            ..Default::default()
        };
        let _ = ctx.run(raw, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                done.extend(envelope(
                    ui,
                    &cx,
                    area,
                    Id::new("window"),
                    0,
                    &mut kit.slots[0],
                    &mut state,
                    Color32::RED,
                    time,
                    |_, _, _, _| {},
                ));
            });
        });
    }
    done
}

const HALF_SECOND: WaveTime = WaveTime {
    window: 0.5,
    played: 0.5,
    age: 0.0,
};

/// The sample window's points stand where the engine's times are, and a drag moves the nearest one to the finger's time.
#[test]
fn the_envelopes_points_follow_the_time_and_the_finger() {
    let m = Metrics::from_pixels_per_point(1.0, DEFAULT_UI_SCALE);
    let area = Rect::from_min_size(pos2(100.0, 100.0), vec2(800.0, 120.0));
    // As a new sample has it: it starts at the very start, at full level.
    let fresh = SamplerSlot::default();
    let points = Curve::new(area, &fresh, HALF_SECOND, &m).points();
    assert_eq!(points[0], area.left_bottom());
    assert_eq!(points[1], area.left_top());
    // 100 ms of attack are a fifth of half a second.
    let mut kit = DrumKit::default();
    kit.insert_slot(0, slot("Kick 01", "Kick"));
    kit.slots[0].params[6] = engine::attack_value(0.1);
    let points = Curve::new(area, &kit.slots[0], HALF_SECOND, &m).points();
    assert!(
        (points[1].x - (area.left() + 160.0)).abs() < 1.0,
        "{points:?}"
    );

    // The finger lands beside the attack's point and moves it 80 points: 50 ms more.
    let start = points[1] + vec2(20.0, 15.0);
    let way = [start, start + vec2(40.0, 0.0), start + vec2(80.0, 0.0)];
    let done = over_the_window(area, &mut kit, HALF_SECOND, &way);
    let seconds = engine::attack_seconds(kit.slots[0].params[6]);
    assert!((seconds - 0.15).abs() < 0.005, "{seconds}");
    assert!(done.contains(&DrumsAction::Param { slot: 0, param: 6 }));
    let mut others = kit.slots[0].params;
    others[6] = fresh.params[6];
    assert_eq!(others, slot("", "").params);
}

/// Whatever the times are, no point stands on another one or out of the window, so each can always be taken; a release
/// brought to nothing is pulled out again.
#[test]
fn every_point_of_the_envelope_can_always_be_taken() {
    let m = Metrics::from_pixels_per_point(1.0, DEFAULT_UI_SCALE);
    let area = Rect::from_min_size(pos2(100.0, 100.0), vec2(800.0, 120.0));
    let mut kit = DrumKit::default();
    kit.insert_slot(0, slot("Kick 01", "Kick"));
    let values = [0.0, 0.2, 0.5, 1.0];
    for i in 0..4usize.pow(5) {
        let pick = |k: u32| values[i / 4usize.pow(k) % 4];
        let slot = &mut kit.slots[0];
        for (k, param) in [5, 6, 7, 8, 9].into_iter().enumerate() {
            slot.params[param] = pick(k as u32);
        }
        let points = Curve::new(area, slot, HALF_SECOND, &m).points();
        for a in 1..5 {
            let p = points[a];
            assert!(area.expand2(vec2(m.u(1.3), 0.1)).contains(p), "{points:?}");
            for b in 1..a {
                let way = (points[b] - p).length();
                assert!(way > m.u(POINT_GAP) - 0.1, "{a} {b} {way} {points:?}");
            }
        }
    }
    // The level at nothing too, where the sustain's point stands in the release's place.
    let slot = &mut kit.slots[0];
    slot.params = SamplerSlot::default().params;
    (slot.params[7], slot.params[8], slot.params[9]) = (0.3, 0.0, 0.0);
    let at = Curve::new(area, slot, HALF_SECOND, &m).points()[4];
    over_the_window(area, &mut kit, HALF_SECOND, &[at, at + vec2(64.0, 0.0)]);
    let seconds = engine::fall_seconds(kit.slots[0].params[9]);
    assert!((seconds - 0.04).abs() < 0.005, "{seconds}");
}

/// The pitch and the stretch leave the envelope where it is; the sustain's point sets the Hold sideways and the level up
/// and down.
#[test]
fn only_its_own_knobs_move_the_envelope() {
    let m = Metrics::from_pixels_per_point(1.0, DEFAULT_UI_SCALE);
    let area = Rect::from_min_size(pos2(100.0, 100.0), vec2(800.0, 120.0));
    let mut kit = DrumKit::default();
    kit.insert_slot(0, slot("Kick 01", "Kick"));
    let slot = &mut kit.slots[0];
    (slot.params[6], slot.params[7], slot.params[8]) = (0.2, 0.3, 0.5);
    let before = Curve::new(area, slot, HALF_SECOND, &m).points();
    slot.params[2] = 0.75;
    slot.file.beat_offset = 0.25;
    let stretched = WaveTime {
        played: 1.0,
        ..HALF_SECOND
    };
    assert_eq!(before, Curve::new(area, slot, stretched, &m).points());

    let at = before[3];
    let way = [at, at + vec2(-40.0, 0.0), at + vec2(-240.0, 30.0)];
    over_the_window(area, &mut kit, HALF_SECOND, &way);
    let params = kit.slots[0].params;
    // From 80 % of the window by 240 of its 800 points.
    assert!((params[5] - 0.5).abs() < 0.03, "{params:?}");
    assert!((params[8] - 0.25).abs() < 0.01, "{params:?}");
}
