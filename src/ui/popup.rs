//! What a menu offers ([`PopupItem`]) and [`show`], which brings it up as a sheet of the housing ([`super::sheet`]).

use std::borrow::Cow;

use eframe::egui::{self, Area, Color32, Context, Id, LayerId, Order, Pos2, Rect, Sense};

use crate::ui::{UiCtx, sheet};

// Sizes in U.

/// The mark of a note ([`PopupItem::is_note`]); not drawn.
pub const NOTE: char = '\u{1}';

/// One cell of a popup. Cells sit at (`col`, `row`); the grid is as large as the highest column and row.
#[derive(Clone, Debug, PartialEq)]
pub struct PopupItem<T> {
    /// What selecting the item returns; `None` makes it a header: section font, never selectable.
    pub id: Option<T>,
    pub label: Cow<'static, str>,
    pub col: usize,
    pub row: usize,
    /// Dimmed and not selectable.
    pub disabled: bool,
    /// A small filled circle at the right edge ("new content", "option active").
    pub dot: bool,
    /// Selecting the item does not close the popup.
    pub keep_open: bool,
    /// The value the menu stands for: drawn as a `background` bar with a `text` label.
    pub current: bool,
    /// A destructive item (a delete): its label in red.
    pub danger: bool,
    /// A header drawn as a section heading: a fine line under its label, in a softer ink. Menus with several sections use it (the track menu).
    pub section: bool,
    /// A small picture at the right of the label, in its colour.
    pub(crate) picture: Option<(super::widgets::picture::Picture, Color32)>,
    /// A few small words under the label: what the item is good for.
    pub(crate) says: &'static str,
}

impl<T> PopupItem<T> {
    pub fn new(id: T, col: usize, row: usize, label: impl Into<Cow<'static, str>>) -> Self {
        Self {
            id: Some(id),
            ..Self::header(col, row, label)
        }
    }

    pub fn header(col: usize, row: usize, label: impl Into<Cow<'static, str>>) -> Self {
        Self {
            id: None,
            label: label.into(),
            col,
            row,
            disabled: false,
            dot: false,
            keep_open: false,
            current: false,
            danger: false,
            section: false,
            picture: None,
            says: "",
        }
    }

    /// Its label is red: it takes something away, as marked or by its own word. Every key that deletes is red in the
    /// whole app (owner, 27.12.).
    pub fn red(&self) -> bool {
        !self.is_header() && (self.danger || sheet::deletes(&self.label))
    }

    pub fn is_header(&self) -> bool {
        self.id.is_none()
    }

    /// A note: a header whose label begins with [`NOTE`]. Smaller and paler than the items, in a row only half as high
    /// (a control's help sentence).
    pub fn is_note(&self) -> bool {
        self.is_header() && self.label.starts_with(NOTE)
    }
}

/// What the popup wants this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PopupResult<T> {
    /// The item selected this frame.
    pub selected: Option<T>,
    /// The caller should stop showing the popup: a click outside it, Escape, or an item that is not `keep_open`.
    pub close: bool,
}

/// Whether popup `id` was opened this frame: it was not shown the frame before (callers show it every frame while it
/// is open), or never. Every pass of the frame agrees.
pub(crate) fn just_opened(ctx: &Context, id: Id) -> bool {
    let (key, frame) = (id.with("opened"), ctx.cumulative_frame_nr());
    ctx.data_mut(|d| {
        let (opened, seen) = d.get_temp::<(u64, u64)>(key).unwrap_or((frame, frame));
        let opened = if seen + 1 < frame { frame } else { opened };
        d.insert_temp(key, (opened, frame));
        opened == frame
    })
}

/// Shows the popup centred on `center`, kept inside `bounds`, in the foreground layer. Call every frame
/// while it is open. `id` names the popup; item widgets get ids derived from it and their (column, row).
///
/// The popup is modal. A full-screen backdrop just below it takes every click outside the popup, so those
/// clicks close it (`close`) and never reach the widgets underneath, and Escape closes it too. A backdrop that
/// first appears this frame cannot have seen the click that opened the popup. Both stay above any dialog or panel,
/// the one it opened from too (#118, [`raise`]).
///
/// Escape is consumed here, so with two popups open the one shown first in the frame takes it: show a popup opened
/// over another before that one (egui still draws the newer on top), as a container shows its popups before its
/// own Escape check.
///
/// In the app's look a list too long for a pop-up and a question come up as a sheet instead ([`sheet`]).
///
/// It opens with the menu sweep, on frame time: the screen dims (`background` α 0.6) at once (once however popups nest:
/// the first shown in the frame dims it, under itself), a 2 px bar grows at the popup's left edge to full height, then
/// the fill grows rightwards to full width ([`Sweep`]); the items show once it ends (frame 21 at 60 fps). The items take
/// input from the first frame, and a close is instant. A popup not shown for a frame opens from the start again.
pub fn show<T: Copy>(
    ctx: &Context,
    id: Id,
    _center: Pos2,
    _bounds: Rect,
    items: &[PopupItem<T>],
    cx: &UiCtx,
) -> PopupResult<T> {
    match sheet::Kind::of(items) {
        sheet::Kind::List => sheet::list(ctx, id, items, sheet::Head::default(), cx),
        sheet::Kind::Question => sheet::question(ctx, id, items, cx),
    }
}

/// The backdrop of popup `id` ([`crate::ui::backdrop`], which marks the pass): a full-screen area `id.with("backdrop")`
/// that takes every click outside the popup, in the popup's own order (`Foreground`), so that it lies over the dialog
/// or panel the popup opened from, under the popup ([`raise`]).
pub(crate) fn backdrop(ctx: &Context, id: Id) -> egui::Response {
    crate::ui::modal_shown(ctx);
    crate::ui::focus::modal(ctx, Order::Foreground);
    let screen = ctx.content_rect();
    Area::new(id.with("backdrop"))
        .order(Order::Foreground)
        .fixed_pos(screen.min)
        .constrain(false)
        .fade_in(false)
        .sense(Sense::click_and_drag())
        .show(ctx, |ui| {
            ui.allocate_exact_size(screen.size(), Sense::hover())
        })
        .response
}

/// Raises popup `id` and its `backdrop` to the top of their order each frame while it is the latest opened of the
/// popups open (shown this frame or the one before): over any dialog or panel a press raised, and over the popups it
/// opened over, whichever is shown first. egui keeps the order of layers raised together: the backdrop, made first,
/// stays under the popup, and a press on it (which raises it) cannot lift it over the popup.
pub(crate) fn raise(ctx: &Context, id: Id, backdrop: LayerId) {
    let frame = ctx.cumulative_frame_nr();
    let top = ctx.data_mut(|d| {
        let open = d.get_temp_mut_or_default::<Vec<(Id, u64)>>(Id::new("open popups"));
        open.retain(|&(_, seen)| seen + 1 >= frame);
        match open.iter_mut().find(|(p, _)| *p == id) {
            Some(p) => p.1 = frame,
            None => open.push((id, frame)),
        }
        open.last().is_some_and(|&(p, _)| p == id)
    });
    if top {
        ctx.move_to_top(backdrop);
        ctx.move_to_top(LayerId::new(Order::Foreground, id));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metrics::DEFAULT_UI_SCALE;
    use crate::metrics::Metrics;
    use crate::theme::theme_by_id;
    use crate::ui::anim;
    use crate::ui::offscreen::key_tap;
    use eframe::egui::{Event, PointerButton, RawInput};
    use eframe::egui::{pos2, vec2};

    /// `U` = 32 points at ppp 1.
    fn metrics() -> Metrics {
        Metrics::from_pixels_per_point(1.0, DEFAULT_UI_SCALE)
    }

    fn item(col: usize, row: usize, label: &'static str) -> PopupItem<usize> {
        PopupItem::new(col * 10 + row, col, row, label)
    }

    // Offscreen egui: the popup in a real context, driven by synthetic pointer events.
    const MENU_ID: &str = "test_popup";

    struct Rig {
        ctx: Context,
        items: Vec<PopupItem<usize>>,
        pointer: Pos2,
        time: f64,
    }

    const BOUNDS: Rect = Rect {
        min: pos2(0.0, 0.0),
        max: pos2(800.0, 600.0),
    };
    const CENTER: Pos2 = pos2(400.0, 300.0);

    impl Rig {
        fn new(items: Vec<PopupItem<usize>>) -> Self {
            let mut rig = Self {
                ctx: Context::default(),
                items,
                pointer: Pos2::ZERO,
                time: 0.0,
            };
            // The first frames size the area; settle before any input. (The opening sweep is off in unit tests unless a
            // test enables it, as `sweep_tests` do.)
            for _ in 0..6 {
                rig.frame(vec![]);
            }
            rig
        }

        fn frame(&mut self, events: Vec<Event>) -> PopupResult<usize> {
            self.frame_with_shapes(events).0
        }

        fn frame_with_shapes(
            &mut self,
            events: Vec<Event>,
        ) -> (PopupResult<usize>, Vec<egui::epaint::ClippedShape>) {
            self.time += 0.1;
            let raw = RawInput {
                screen_rect: Some(BOUNDS),
                time: Some(self.time),
                events,
                ..Default::default()
            };
            let (theme, m) = (theme_by_id(0), metrics());
            let cx = UiCtx {
                theme: &theme,
                m: &m,
            };
            let mut result = None;
            let output = self.ctx.run(raw, |ctx| {
                result = Some(show(
                    ctx,
                    Id::new(MENU_ID),
                    CENTER,
                    BOUNDS,
                    &self.items,
                    &cx,
                ));
            });
            (result.unwrap(), output.shapes)
        }

        /// How strongly each label was painted (its glyphs' alpha), by label.
        fn label_alphas(&mut self) -> Vec<(String, f32)> {
            let (_, shapes) = self.frame_with_shapes(vec![]);
            let strongest = |t: &egui::epaint::TextShape| {
                let rows = t.galley.rows.iter();
                let inks = rows.flat_map(|r| r.visuals.mesh.vertices.iter().map(|v| v.color.a()));
                f32::from(inks.max().unwrap_or(0)) / 255.0
            };
            (shapes.into_iter())
                .filter_map(|clipped| match clipped.shape {
                    egui::Shape::Text(t) => Some((t.galley.text().to_owned(), strongest(&t))),
                    _ => None,
                })
                .collect()
        }

        /// Centre of the cell at (`col`, `row`).
        fn cell(&self, col: usize, row: usize) -> Pos2 {
            self.cell_rect(col, row).center()
        }

        fn cell_rect(&self, col: usize, row: usize) -> Rect {
            let id = Id::new(MENU_ID).with((col, row));
            self.ctx.read_response(id).expect("the item").rect
        }

        /// Moves to `pos`, presses and releases; returns the result of the release frame.
        fn click(&mut self, pos: Pos2) -> PopupResult<usize> {
            self.click_with(pos, PointerButton::Primary)
        }

        fn click_with(&mut self, pos: Pos2, button: PointerButton) -> PopupResult<usize> {
            let button = |pressed| Event::PointerButton {
                pos,
                button,
                pressed,
                modifiers: Default::default(),
            };
            self.frame(vec![Event::PointerMoved(pos)]);
            self.pointer = pos;
            self.frame(vec![button(true)]);
            self.frame(vec![button(false)])
        }
    }

    fn menu() -> Vec<PopupItem<usize>> {
        vec![
            PopupItem::header(0, 0, "Head:"),
            item(0, 1, "Plain"),
            PopupItem {
                disabled: true,
                ..item(0, 2, "Off")
            },
            PopupItem {
                keep_open: true,
                ..item(0, 3, "Stay")
            },
            item(1, 1, "Second"),
        ]
    }

    #[test]
    fn selecting_an_item_returns_its_id_and_closes() {
        let mut rig = Rig::new(menu());
        let at = rig.cell(0, 1);
        assert_eq!(
            rig.click(at),
            PopupResult {
                selected: Some(1),
                close: true
            }
        );
        let at = rig.cell(1, 1);
        assert_eq!(
            rig.click(at),
            PopupResult {
                selected: Some(11),
                close: true
            }
        );
    }

    #[test]
    fn a_keep_open_item_selects_without_closing() {
        let mut rig = Rig::new(menu());
        let at = rig.cell(0, 3);
        assert_eq!(
            rig.click(at),
            PopupResult {
                selected: Some(3),
                close: false
            }
        );
    }

    #[test]
    fn headers_and_disabled_items_do_nothing() {
        let mut rig = Rig::new(menu());
        // The first heading is the sheet's title.
        let (_, shapes) = rig.frame_with_shapes(vec![]);
        for at in [text_rect(&shapes, "Head").center(), rig.cell(0, 2)] {
            assert_eq!(
                rig.click(at),
                PopupResult {
                    selected: None,
                    close: false
                },
                "{at:?}"
            );
        }
    }

    #[test]
    fn only_disabled_items_are_dimmed() {
        let mut rig = Rig::new(vec![
            PopupItem::header(0, 0, "Name:"),
            item(0, 1, "Plain"),
            PopupItem {
                disabled: true,
                ..item(0, 2, "Off")
            },
            PopupItem::header(1, 0, "More:"),
            item(1, 1, "Other"),
        ]);
        let alphas = rig.label_alphas();
        let alpha = |label: &str| alphas.iter().find(|(l, _)| l == label).unwrap().1;
        assert_eq!(alpha("Plain"), alpha("Other"));
        assert!(alpha("Plain") > 0.8 && alpha("MORE") > 0.5, "{alphas:?}");
        assert!(
            (alpha("Off") / alpha("Plain") - 0.35).abs() < 0.02,
            "{alphas:?}"
        );
    }

    #[test]
    fn a_click_outside_closes() {
        let mut rig = Rig::new(menu());
        assert_eq!(
            rig.click(pos2(5.0, 5.0)),
            PopupResult {
                selected: None,
                close: true
            }
        );
    }

    #[test]
    fn a_secondary_or_middle_click_outside_closes_too() {
        for button in [PointerButton::Secondary, PointerButton::Middle] {
            let mut rig = Rig::new(menu());
            assert_eq!(
                rig.click_with(pos2(5.0, 5.0), button),
                PopupResult {
                    selected: None,
                    close: true
                },
                "{button:?}"
            );
        }
    }

    #[test]
    fn the_popup_appears_at_full_strength_without_a_fade() {
        // `fade_in(false)`: it comes up from below, but from its first visible frame its keys are as strong as at rest
        // (an egui fade starts near 0 and lowers every shape's opacity).
        let rest = Rig::new(menu()).label_alphas();
        let mut rig = Rig {
            ctx: Context::default(),
            items: menu(),
            pointer: Pos2::ZERO,
            time: 0.0,
        };
        anim::enable(&rig.ctx);
        let mut seen = 0;
        for _ in 0..4 {
            // Frames 10 ms apart, well inside egui's fade time (the rig steps 100 ms).
            rig.time -= 0.09;
            let shown = rig.label_alphas();
            for label in &shown {
                assert!(rest.contains(label), "{label:?}");
            }
            seen += shown.len();
        }
        assert!(seen > 0);
    }

    /// One frame with up to two popups open, `inner` shown first, then `outer`, over a red screen rect in the
    /// background layer. Returns each shown popup's result and what was painted.
    fn nested_frame(
        ctx: &Context,
        time: f64,
        events: Vec<Event>,
        inner: bool,
        outer: bool,
    ) -> [Option<PopupResult<usize>>; 2] {
        let raw = RawInput {
            screen_rect: Some(BOUNDS),
            time: Some(time),
            events,
            ..Default::default()
        };
        let (theme, m) = (theme_by_id(0), metrics());
        let cx = UiCtx {
            theme: &theme,
            m: &m,
        };
        let mut results = [None, None];
        let _ = ctx.run(raw, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.painter().rect_filled(BOUNDS, 0.0, Color32::RED);
            });
            if inner {
                let items = [item(0, 0, "Inner")];
                results[0] = Some(show(ctx, Id::new("inner"), INNER_AT, BOUNDS, &items, &cx));
            }
            if outer {
                let items = [item(0, 0, "Outer")];
                results[1] = Some(show(ctx, Id::new("outer"), CENTER, BOUNDS, &items, &cx));
            }
        });
        results
    }

    const INNER_AT: Pos2 = pos2(400.0, 330.0);

    #[test]
    fn a_nested_popup_shown_before_its_parent_paints_on_top_and_takes_escape_first() {
        // `show` consumes Escape, so the first popup shown in a frame takes it. A popup opened over another is shown
        // before it (as the main menu draws its tabs before its own Escape check), and stays on top: egui stacks
        // areas by when they appeared, not by the order of the calls.
        let ctx = Context::default();
        let mut time = 0.0;
        let mut frame = |events: Vec<Event>, inner: bool, outer: bool| {
            time += 0.1;
            nested_frame(&ctx, time, events, inner, outer)
        };
        for _ in 0..3 {
            frame(vec![], false, true);
        }
        for _ in 0..3 {
            frame(vec![], true, true);
        }
        // Paint order: the screen, then the outer popup, then the inner one.
        let raw = RawInput {
            screen_rect: Some(BOUNDS),
            time: Some(10.0),
            ..Default::default()
        };
        let (theme, m) = (theme_by_id(0), metrics());
        let cx = UiCtx {
            theme: &theme,
            m: &m,
        };
        let shapes = ctx
            .run(raw, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    ui.painter().rect_filled(BOUNDS, 0.0, Color32::RED);
                });
                show(
                    ctx,
                    Id::new("inner"),
                    INNER_AT,
                    BOUNDS,
                    &[item(0, 0, "Inner")],
                    &cx,
                );
                show(
                    ctx,
                    Id::new("outer"),
                    CENTER,
                    BOUNDS,
                    &[item(0, 0, "Outer")],
                    &cx,
                );
            })
            .shapes;
        let index = |label: &str| {
            shapes
                .iter()
                .position(|c| matches!(&c.shape, egui::Shape::Text(t) if t.galley.text() == label))
                .unwrap()
        };
        let screen = shapes
            .iter()
            .position(|c| matches!(&c.shape, egui::Shape::Rect(r) if r.fill == Color32::RED))
            .unwrap();
        assert!(screen < index("Outer") && index("Outer") < index("Inner"));
        // Each dims what is under it.
        let dim = anim::dim(theme.colors.background.to_color32(), anim::DIM_ALPHA);
        let dims: Vec<usize> = (shapes.iter().enumerate())
            .filter(|(_, c)| matches!(&c.shape, egui::Shape::Rect(r) if r.fill == dim && r.rect == BOUNDS))
            .map(|(i, _)| i)
            .collect();
        assert!(
            dims.len() == 2 && dims[0] < index("Outer") && index("Outer") < dims[1],
            "{dims:?}"
        );

        let escape = || key_tap(egui::Key::Escape, Default::default());
        let closed = |r: Option<PopupResult<usize>>| r.unwrap().close;
        // One press closes the inner popup only; the next one the outer.
        let [inner, outer] = frame(escape(), true, true);
        assert!(closed(inner) && !closed(outer));
        let [_, outer] = frame(escape(), false, true);
        assert!(closed(outer));
    }

    #[test]
    fn a_held_escape_closes_the_inner_popup_only_and_its_repeats_close_nothing() {
        // A press of a key already held is ignored.
        let ctx = Context::default();
        let mut time = 0.0;
        let mut frame = |events: Vec<Event>, inner: bool| {
            time += 0.1;
            nested_frame(&ctx, time, events, inner, true)
        };
        for inner in [false, false, false, true, true, true] {
            frame(vec![], inner);
        }
        let [press, release] =
            <[Event; 2]>::try_from(key_tap(egui::Key::Escape, Default::default())).unwrap();
        let closed = |r: Option<PopupResult<usize>>| r.unwrap().close;
        let [inner, outer] = frame(vec![press.clone()], true);
        assert!(closed(inner) && !closed(outer));
        // Still held: egui marks the OS's auto-repeats so, and the outer popup stays.
        for _ in 0..3 {
            let [_, outer] = frame(vec![press.clone()], false);
            assert!(!closed(outer));
        }
        let [_, outer] = frame(vec![release], false);
        assert!(!closed(outer));
        let [_, outer] = frame(vec![press], false);
        assert!(closed(outer));
    }

    #[test]
    fn escape_closes() {
        let mut rig = Rig::new(menu());
        let escape = |pressed| Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Default::default(),
        };
        assert_eq!(
            rig.frame(vec![escape(true)]),
            PopupResult {
                selected: None,
                close: true
            }
        );
    }

    #[test]
    fn the_current_item_is_a_lit_key_with_a_lamp() {
        let theme = theme_by_id(0);
        let m = metrics();
        let cx = UiCtx {
            theme: &theme,
            m: &m,
        };
        let mut rig = Rig::new(vec![
            item(0, 0, "Plain"),
            PopupItem {
                current: true,
                ..item(0, 1, "Now")
            },
        ]);
        let (_, shapes) = rig.frame_with_shapes(vec![]);
        let ink = |label: &str| {
            shapes.iter().find_map(|c| match &c.shape {
                egui::Shape::Text(t) if t.galley.text() == label => {
                    Some(t.galley.job.sections[0].format.color)
                }
                _ => None,
            })
        };
        use crate::ui::widgets::gear;
        let light = gear::light(&cx);
        assert_eq!(ink("Plain"), Some(gear::key_ink(&cx, None, 0.95)));
        assert_eq!(ink("Now"), Some(gear::key_ink(&cx, Some(light), 0.95)));
        // The lamp on it, and on none of the others.
        let lamps = |cell: Rect| {
            let lit = (shapes.iter())
                .filter(|c| matches!(&c.shape, egui::Shape::Circle(o) if cell.contains(o.center)));
            lit.count()
        };
        assert!(lamps(rig.cell_rect(0, 1)) > 0);
        assert_eq!(lamps(rig.cell_rect(0, 0)), 0);
    }

    /// One column of `rows` items.
    fn column(rows: usize) -> Vec<PopupItem<usize>> {
        (0..rows).map(|r| item(0, r, "x")).collect()
    }

    #[test]
    fn a_popup_taller_than_the_screen_scrolls() {
        // Far more rows than the sheet has room for.
        let mut rig = Rig::new(column(90));
        let last = Id::new(MENU_ID).with((0_usize, 89_usize));
        let first = rig.cell(0, 0);
        assert!(rig.ctx.read_response(last).is_none(), "below the edge");
        rig.frame(vec![Event::PointerMoved(first)]);
        for _ in 0..40 {
            rig.frame(vec![Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: vec2(0.0, -200.0),
                modifiers: Default::default(),
            }]);
        }
        for _ in 0..10 {
            rig.frame(vec![]);
        }
        let at = rig.cell(0, 89);
        assert!(BOUNDS.contains(at));
        assert_eq!(rig.click(at).selected, Some(89));
    }

    /// 90 one-row columns: one after the other in the sheet, whose rows they fill, it scrolls down.
    fn wide() -> Rig {
        Rig::new((0..90).map(|c| item(c, 0, "x")).collect())
    }

    /// Whether the last frame laid out the item in column `col`.
    fn shows(rig: &Rig, col: usize) -> bool {
        (rig.ctx.read_response(Id::new(MENU_ID).with((col, 0_usize)))).is_some()
    }

    #[test]
    fn a_popup_of_many_columns_scrolls_by_the_wheel() {
        // The SoundFont Player's patch menu: a bank of 128 patches is 11 columns of 12.
        let mut rig = wide();
        assert!(!shows(&rig, 89));
        let at = rig.cell(1, 0);
        rig.frame(vec![Event::PointerMoved(at)]);
        for _ in 0..40 {
            rig.frame(vec![Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: vec2(0.0, -200.0),
                modifiers: Default::default(),
            }]);
        }
        for _ in 0..10 {
            rig.frame(vec![]);
        }
        let last = rig.cell(89, 0);
        assert_eq!(rig.click(last).selected, Some(890));
    }

    #[test]
    fn a_popup_of_many_columns_scrolls_by_a_drag() {
        let mut rig = wide();
        // A drag that starts on an item scrolls and selects nothing.
        let button = |pos, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        while !shows(&rig, 89) {
            let bottom = pos2(CENTER.x, BOUNDS.bottom() - 60.0);
            rig.frame(vec![Event::PointerMoved(bottom)]);
            rig.frame(vec![button(bottom, true)]);
            let mut at = bottom;
            for _ in 0..10 {
                at.y -= 25.0;
                rig.frame(vec![Event::PointerMoved(at)]);
            }
            let released = rig.frame(vec![button(at, false)]);
            assert_eq!(
                released,
                PopupResult {
                    selected: None,
                    close: false
                }
            );
            for _ in 0..10 {
                rig.frame(vec![]);
            }
            assert!(!shows(&rig, 0) || shows(&rig, 89), "it went on");
        }
        let last = rig.cell(89, 0);
        assert_eq!(rig.click(last).selected, Some(890));
    }

    /// Where the last frame painted `text`.
    fn text_rect(shapes: &[egui::epaint::ClippedShape], text: &str) -> Rect {
        let found = shapes.iter().find_map(|c| match &c.shape {
            egui::Shape::Text(t) if t.galley.text() == text => {
                Some(t.galley.rect.translate(t.pos.to_vec2()))
            }
            _ => None,
        });
        found.unwrap_or_else(|| panic!("{text:?} not drawn"))
    }

    #[test]
    fn a_scrolling_popup_opens_with_its_current_item_in_view_each_time_it_opens() {
        // 90 items; the current one is far down. egui keeps a scroll area's offset, so a popup opened again
        // would stay where it was left: it scrolls to the current item whenever it opens, and only then.
        let items = (0..90).map(|c| PopupItem {
            current: c == 80,
            ..PopupItem::new(c, c, 0, format!("c{c}"))
        });
        let mut rig = Rig::new(items.collect());
        let in_view = |rig: &mut Rig, text: &str| {
            let (_, shapes) = rig.frame_with_shapes(vec![]);
            (shapes.iter())
                .any(|c| matches!(&c.shape, egui::Shape::Text(t) if t.galley.text() == text))
        };
        assert!(in_view(&mut rig, "c80") && !in_view(&mut rig, "c0"));
        // Scrolled away by the wheel, it stays there while open.
        rig.frame(vec![Event::PointerMoved(CENTER)]);
        for _ in 0..40 {
            rig.frame(vec![Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: vec2(0.0, 300.0),
                modifiers: Default::default(),
            }]);
        }
        assert!(in_view(&mut rig, "c0") && !in_view(&mut rig, "c80"));
        // Closed (not shown for a few frames) and opened again: the current item is back in view.
        for _ in 0..3 {
            let _ = rig.ctx.run(RawInput::default(), |_| {});
        }
        assert!(in_view(&mut rig, "c80") && !in_view(&mut rig, "c0"));
    }

    #[test]
    fn labels_may_be_owned() {
        let theme_names = ["Classic Gray".to_owned(), "Slate".to_owned()];
        let mut rig = Rig::new(
            theme_names
                .iter()
                .enumerate()
                .map(|(i, name)| PopupItem::new(i, 0, i, name.clone()))
                .collect(),
        );
        let at = rig.cell(0, 1);
        assert_eq!(rig.click(at).selected, Some(1));
    }
}

#[cfg(test)]
mod sweep_tests {
    //! How a popup's list comes up, frame by frame.
    use super::*;
    use crate::metrics::DEFAULT_UI_SCALE;
    use crate::metrics::Metrics;
    use crate::theme::theme_by_id;
    use crate::ui::anim;
    use eframe::egui::pos2;
    use eframe::egui::{Event, PointerButton, RawInput, Shape, epaint::ClippedShape};

    const SCREEN: Rect = Rect {
        min: pos2(0.0, 0.0),
        max: pos2(800.0, 600.0),
    };
    const CENTER: Pos2 = pos2(400.0, 300.0);
    const ID: &str = "sweep";

    fn items() -> Vec<PopupItem<usize>> {
        ["Load Sample", "Clone", "Delete"]
            .into_iter()
            .enumerate()
            .map(|(row, label)| PopupItem::new(row, 0, row, label))
            .collect()
    }

    /// The popup shown for `frames` drawn frames at ppp `ppp` (each 1/60 s on), with `events` in the last. Returns
    /// the last frame's result, shapes and whether it asked for another frame at once.
    struct Rig {
        ctx: Context,
        ppp: f32,
        time: f64,
    }

    impl Rig {
        fn new(ppp: f32) -> Self {
            let ctx = Context::default();
            anim::enable(&ctx);
            Self {
                ctx,
                ppp,
                time: 0.0,
            }
        }

        fn frame(
            &mut self,
            show: bool,
            events: Vec<Event>,
        ) -> (PopupResult<usize>, Vec<ClippedShape>, bool) {
            self.time += 1.0 / 60.0;
            let mut raw = RawInput {
                screen_rect: Some(SCREEN),
                time: Some(self.time),
                events,
                ..Default::default()
            };
            raw.viewports
                .entry(raw.viewport_id)
                .or_default()
                .native_pixels_per_point = Some(self.ppp);
            let theme = theme_by_id(0);
            let m = Metrics::from_pixels_per_point(self.ppp, DEFAULT_UI_SCALE);
            let cx = UiCtx {
                theme: &theme,
                m: &m,
            };
            let mut result = PopupResult {
                selected: None,
                close: false,
            };
            let output = self.ctx.run(raw, |ctx| {
                if show {
                    result = super::show(ctx, Id::new(ID), CENTER, SCREEN, &items(), &cx);
                }
            });
            let now = output.viewport_output[&egui::ViewportId::ROOT]
                .repaint_delay
                .is_zero();
            (result, output.shapes, now)
        }
    }

    #[test]
    fn the_screen_dims_as_the_list_rises_into_its_place() {
        for ppp in [1.0, 2.0] {
            let mut rig = Rig::new(ppp);
            let ink = theme_by_id(0).colors.background.to_color32();
            let key = Id::new(ID).with((0_usize, 1_usize));
            let (mut was, mut top) = (0, f32::INFINITY);
            for n in 1..=30 {
                let (_, shapes, again) = rig.frame(true, vec![]);
                // The dim, over the whole screen and under the sheet, never weaker than the frame before.
                let dims: Vec<u8> = (shapes.iter())
                    .filter_map(|c| match &c.shape {
                        Shape::Rect(r) if r.rect == SCREEN => Some(r.fill.a()),
                        _ => None,
                    })
                    .collect();
                assert_eq!(dims.len(), 1, "ppp {ppp} frame {n}");
                assert!(dims[0] >= was, "frame {n}");
                was = dims[0];
                // Its keys come up with it, and stop where they lie.
                if let Some(at) = rig.ctx.read_response(key).filter(|_| n > 1) {
                    assert!(at.rect.top() <= top, "frame {n}");
                    top = at.rect.top();
                }
                if n > 24 {
                    assert!(!again, "at rest it asks for no more frames ({n})");
                }
            }
            assert_eq!(was, ink.gamma_multiply(anim::DIM_ALPHA).a());
            assert!(top < SCREEN.bottom() - 30.0);
        }
    }

    #[test]
    fn an_item_can_be_picked_while_it_comes_up_and_a_click_outside_closes_at_once() {
        let mut rig = Rig::new(1.0);
        let key = Id::new(ID).with((0_usize, 1_usize));
        let button = |pos, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        // As soon as it has come up far enough to be under a finger.
        let mut at = None;
        for n in 1..=12 {
            rig.frame(true, vec![]);
            at = rig.ctx.read_response(key).map(|r| r.rect.center());
            if n > 5 && at.is_some() {
                break;
            }
        }
        let at = at.expect("the item");
        rig.frame(true, vec![Event::PointerMoved(at)]);
        rig.frame(true, vec![button(at, true)]);
        let (result, ..) = rig.frame(true, vec![button(at, false)]);
        assert_eq!(result.selected, Some(1));
        // Reopened: from the start again. A click outside on its second frame closes it.
        rig.frame(false, vec![]);
        rig.frame(true, vec![]);
        let out = pos2(5.0, 5.0);
        rig.frame(true, vec![Event::PointerMoved(out)]);
        rig.frame(true, vec![button(out, true)]);
        let (result, ..) = rig.frame(true, vec![button(out, false)]);
        assert!(result.close);
    }
}
