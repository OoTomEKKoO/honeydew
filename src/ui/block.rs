//! The lower block of the piano roll and the audio editor, cut from the same piece as the drum editor's
//! ([`crate::ui::step_seq::deck`]): a plate with a rail of tabs, and under it a page with a window, a row of knobs and
//! rows of keys. It folds, gives way and stands beside the grid as that one does; here are its parts.

use eframe::egui::{Align2, Color32, Id, Rect, Response, Sense, Ui, pos2, vec2};

use crate::haptics;
use crate::metrics::Metrics;
use crate::ui::step_seq::deck::{Deck, PageSize, SIDE_KEYS, Split, full_name};
use crate::ui::widgets::{self, Control, gear};
use crate::ui::{UiCtx, housing};

/// A page's knobs and one row of keys, as tall as the drum editor's, and the gap between two rows, in U.
pub(crate) const KNOBS_H: f32 = 3.4;
pub(crate) const KEYS_H: f32 = 1.6;
pub(crate) const GAP: f32 = 0.1;
/// From how many times its height on a row of knobs or keys is cut in two.
const TWO: f32 = 1.65;
/// A tab's width, in U.
const TAB_W: f32 = 3.8;
/// The page's padding, in U.
const PAD: [f32; 2] = [0.25, 0.15];

/// The block's state in one editor.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Block {
    frame: Deck,
    /// The page shown, by its place in the tabs.
    pub page: usize,
    /// Its bar has a field on some of the pages: the tabs keep the room for it on every one, so that none moves.
    pub fields: bool,
}

impl Default for Block {
    fn default() -> Self {
        let mut frame = Deck::default();
        frame.bare = true;
        Self {
            frame,
            page: 0,
            fields: false,
        }
    }
}

impl Block {
    /// The editor has the block (the app's look), at the right of the grid with `side`.
    pub fn place(&mut self, on: bool, side: bool) {
        (self.frame.on, self.frame.side) = (on, side);
    }

    pub fn on(&self) -> bool {
        self.frame.on
    }

    /// The page's height and the least it works in, in U, and its share of a lower editor.
    pub fn size(&mut self, tall: f32, least: f32, share: f32) {
        self.frame.size = PageSize { tall, least, share };
    }

    /// The editor opens: the block stands unfolded, however it was left.
    pub fn opened(&mut self) {
        self.frame.opened();
    }

    /// The housing's part of a frame: the page moves toward its height, at most `goal` ([`Deck::goal`]).
    pub fn tick(
        &mut self,
        ctx: &eframe::egui::Context,
        goal: f32,
        editor: Rect,
        m: &Metrics,
    ) -> bool {
        self.frame.goal = Some(goal);
        self.frame.on && !self.frame.side && self.frame.tick(ctx, editor, m)
    }

    /// How tall its page stands now, in points.
    pub fn page_h(&self) -> f32 {
        self.frame.page_h()
    }

    /// Folds the page away at once.
    pub fn fold(&mut self) {
        self.frame.fold_now();
    }

    /// `editor` split for the block, its page moved on its way; `None` while the editor has none.
    pub fn split(&mut self, ui: &Ui, editor: Rect, m: &Metrics) -> Option<Split> {
        if self.frame.on && !self.frame.side {
            self.frame.tick(ui.ctx(), editor, m);
        }
        self.frame.split(editor, m)
    }

    /// The plate with the tabs `names`, and `label` at the right in `ink`. A tap on the tab that is shown folds the page.
    pub fn tabs(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        (id, split): (Id, Split),
        names: &[&str],
        label: &str,
        ink: Color32,
    ) {
        self.tabs_with(ui, cx, (id, split), names, (label, None), ink);
    }

    /// As [`Self::tabs`], with `field`'s key at the label's place, where the row has it: whether it was tapped.
    pub fn tabs_with(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        (id, split): (Id, Split),
        names: &[&str],
        (label, field): (&str, Option<Key>),
        ink: Color32,
    ) -> bool {
        let m = cx.m;
        let whole = split.bar.union(split.page.unwrap_or(split.bar));
        // The whole plate takes the touches that hit nothing on it: none reaches the grid.
        ui.interact(whole, id.with("plate"), Sense::click_and_drag());
        let housed = housing::state(ui.ctx()).on;
        match housed {
            true => housing::block_at(ui.painter(), cx, whole),
            false => gear::plate(ui.painter(), cx, whole, m.u(0.3)),
        }
        let mut bar = split.bar.shrink2(vec2(m.u(0.2), m.u(0.12)));
        // On its side too: the editor has no rim to pull there, so the close key is the way back.
        if housed {
            bar.max.x = housing::tail(ui, cx, bar, ink) - m.u(0.05);
        }
        let n = names.len() as f32;
        let keys_w = match self.frame.side {
            true if housed => bar.width() - m.u(0.1),
            true => bar.width() - m.u(SIDE_KEYS),
            // A field beside them needs more room than a name.
            false if field.is_some() || self.fields => (bar.width() * 0.62).min(m.u(3.4) * n),
            false => (bar.width() * if housed { 0.72 } else { 0.6 })
                .min(m.u(if housed { 3.7 } else { TAB_W }) * n),
        };
        let folded = split.page.is_none();
        let keys: Vec<_> = (names.iter().enumerate())
            .map(|(k, text)| gear::Key::new(text, (k == self.page && !folded).then_some(ink)))
            .collect();
        let rail = bar.with_max_x(bar.left() + keys_w);
        if let Some(k) = gear::rail(ui, cx, id.with("tabs"), rail, &keys).tapped {
            haptics::fine(ui.ctx());
            if !self.frame.side {
                let h = split.above.height() + split.bar.height();
                self.frame.fold(folded || k != self.page, h);
            }
            self.page = k;
        }
        if !self.frame.side {
            let room = Rect::from_x_y_ranges(
                rail.right() + m.u(0.3)..=bar.right() - m.u(0.2),
                bar.y_range(),
            );
            if let Some(field) = field {
                let seat = Rect::from_x_y_ranges(
                    rail.right() + m.u(0.12)..=bar.right() - m.u(0.07),
                    bar.y_range(),
                );
                ui.data_mut(|d| d.remove::<(String, Color32)>(label_id()));
                let tapped = self::keys(ui, cx, (id.with("field"), seat), &[field], ink).is_some();
                return tapped;
            }
            full_name(ui.painter(), cx, room, label, ink);
            ui.data_mut(|d| d.remove::<(String, Color32)>(label_id()));
        } else {
            ui.data_mut(|d| d.insert_temp(label_id(), (label.to_owned(), ink)));
        }
        false
    }
}

/// Where the tabs of a block at the side leave its label for the page ([`keys`]).
fn label_id() -> Id {
    Id::new("block label")
}

/// The room of a page's parts in `page`.
pub(crate) fn area(page: Rect, m: &Metrics) -> Rect {
    page.shrink2(vec2(m.u(PAD[0]), m.u(PAD[1])))
}

/// Cuts a row of `h` U off the bottom of `room`, with the gap over it.
pub(crate) fn row(room: &mut Rect, h: f32, m: &Metrics) -> Rect {
    let top = room.bottom() - m.u(h);
    let row = room.with_min_y(top);
    room.max.y = top - m.u(GAP);
    row
}

/// A page's two parts in its `room`: the knobs and the keys under them. On a phone on its side, whose page is tall and
/// narrow, both stand in two rows ([`cells`]) and fill it.
pub(crate) fn parts(mut room: Rect, m: &Metrics) -> (Rect, Rect) {
    let tall = room.height() >= m.u(TWO * KNOBS_H + 2.0 * KEYS_H + GAP);
    let keys = row(&mut room, if tall { 2.0 * KEYS_H } else { KEYS_H }, m);
    let knobs = match tall {
        true => Rect::from_center_size(
            room.center(),
            vec2(room.width(), room.height().min(m.u(2.6 * KNOBS_H))),
        ),
        false => row(&mut room, KNOBS_H, m),
    };
    (knobs, keys)
}

/// The cells of `weights` in `rect`: one row, or two where it is as tall as two rows of `h` U and there are many.
pub(crate) fn cells(rect: Rect, weights: &[f32], h: f32, m: &Metrics) -> Vec<Rect> {
    if weights.len() < 4 || rect.height() < m.u(TWO * h) {
        return gear::key_rects(rect, weights);
    }
    let n = weights.len().div_ceil(2);
    let half = rect.center().y;
    let rows = [rect.with_max_y(half), rect.with_min_y(half)];
    (weights.chunks(n).zip(rows))
        .flat_map(|(row, rect)| {
            // A row with a place left keeps the width of the other's cells.
            let all: Vec<f32> = (row.iter().copied().chain(std::iter::repeat(1.0)))
                .take(n)
                .collect();
            gear::key_rects(rect, &all).into_iter().take(row.len())
        })
        .collect()
}

/// The window over the rows, `draw`n in its room while it is tall enough; it fades before it is too low to work in.
pub(crate) fn window(ui: &mut Ui, cx: &UiCtx, rect: Rect, draw: impl FnOnce(&mut Ui, Rect)) {
    let m = cx.m;
    let seen = ((rect.height() / m.u(1.0) - 1.1) / 1.1).clamp(0.0, 1.0);
    if seen > 0.0 {
        let opacity = ui.opacity();
        ui.multiply_opacity(seen * seen * (3.0 - 2.0 * seen));
        gear::glass(ui.painter(), cx, rect, m.u(0.24));
        draw(ui, rect.shrink2(vec2(m.u(0.5), m.u(0.45))));
        ui.set_opacity(opacity);
    }
}

/// One knob of a row.
#[derive(Clone, Copy)]
pub(crate) struct Knob<'a> {
    pub name: &'a str,
    pub value: f32,
    pub default: f32,
    pub text: &'a dyn Fn(f32) -> String,
    /// It clicks from one of this many values to the next.
    pub steps: Option<usize>,
    /// Where it clicks and holds a little ([`Control::marks`]).
    pub marks: &'a [f32],
    /// It has nothing to turn now.
    pub off: bool,
}

/// What a finger did on a row of knobs: which one it turned to which value, and whether it let go in this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Turned {
    pub to: Option<(usize, f32)>,
    pub done: bool,
}

/// A row of knobs under `id`, `disabled` while there is nothing to turn.
pub(crate) fn knobs(
    ui: &mut Ui,
    cx: &UiCtx,
    (id, rect): (Id, Rect),
    knobs: &[Knob],
    ink: Color32,
    disabled: bool,
) -> Turned {
    let mut out = Turned::default();
    let turning = id.with("turning");
    let cells = cells(rect, &vec![1.0; knobs.len()], KNOBS_H, cx.m);
    let mut held = false;
    for (k, (knob, cell)) in knobs.iter().zip(cells).enumerate() {
        let c = Control {
            gear: true,
            disabled: disabled || knob.off,
            steps: knob.steps,
            marks: knob.marks,
            value_text: true,
            menu: widgets::ParamMenu::Unbound,
            label_color: Some(gear::ink(cx, 0.72)),
            ..Control::new(id.with(knob.name), cell, knob.name, ink, knob.default)
        };
        let mut v = knob.value;
        let response = widgets::knob(ui, cx, &c, &mut v, knob.text);
        if response.changed() && v != knob.value {
            out.to = Some((k, v));
            ui.data_mut(|d| d.insert_temp(turning, true));
        }
        held |= response.is_pointer_button_down_on() || response.dragged();
    }
    // Let go, or changed with no finger on it (its menu's `Reset`).
    if !held && ui.data_mut(|d| d.remove_temp::<bool>(turning)).is_some() {
        out.done = true;
    }
    out
}

/// One key of a row: its name, or a small name over its value.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Key<'a> {
    pub name: &'a str,
    pub value: Option<&'a str>,
    pub on: bool,
    pub disabled: bool,
    /// It opens a list: a trough with the list's sign, no key.
    pub list: bool,
    /// Its width, in keys.
    pub weight: f32,
    /// A sign in place of its name.
    pub icon: Option<crate::icons::IconId>,
}

impl<'a> Key<'a> {
    pub const fn new(name: &'a str) -> Self {
        Self {
            name,
            value: None,
            on: false,
            disabled: false,
            list: false,
            weight: 1.0,
            icon: None,
        }
    }

    pub const fn of(name: &'a str, value: &'a str) -> Self {
        Self {
            value: Some(value),
            ..Self::new(name)
        }
    }

    pub const fn lit(name: &'a str, on: bool) -> Self {
        Self {
            on,
            ..Self::new(name)
        }
    }
}

/// A row of keys under `id`: the one tapped, with its middle.
pub(crate) fn keys(
    ui: &mut Ui,
    cx: &UiCtx,
    (id, rect): (Id, Rect),
    keys: &[Key],
    ink: Color32,
) -> Option<(usize, eframe::egui::Pos2)> {
    let gap = cx.m.u(0.08);
    let weights: Vec<f32> = keys.iter().map(|k| k.weight).collect();
    let mut tapped = None;
    let cells = cells(rect, &weights, KEYS_H, cx.m);
    // The place left in the second row says what is shown, as the tabs' row does on a phone held upright.
    if let [first, .., last] = cells[..]
        && last.top() > first.top()
        && last.right() < rect.right() - 1.0
        && let Some((label, ink)) = ui.data(|d| d.get_temp::<(String, Color32)>(label_id()))
    {
        let room = Rect::from_min_max(last.right_top(), rect.right_bottom()).shrink(cx.m.u(0.15));
        gear::label(
            ui.painter(),
            cx,
            room,
            Align2::CENTER_CENTER,
            &label,
            10,
            ink,
        );
    }
    for (k, (key, cell)) in keys.iter().zip(cells).enumerate() {
        let face = cell.shrink2(vec2(gap, gap));
        if self::key(ui, cx, (id.with(key.name), face), key, ink).clicked() {
            haptics::fine(ui.ctx());
            tapped = Some((k, face.center()));
        }
    }
    tapped
}

/// A key: flat in its seat, raised under a finger and while it is on, then with its light.
pub(crate) fn key(
    ui: &mut Ui,
    cx: &UiCtx,
    (id, rect): (Id, Rect),
    key: &Key,
    ink: Color32,
) -> Response {
    let m = cx.m;
    let sense = match key.disabled {
        true => Sense::hover(),
        false => Sense::click(),
    };
    let response = ui.interact(rect, id, sense);
    let painter = ui.painter();
    match key.list {
        true => gear::trough(painter, cx, rect),
        false => gear::glass(painter, cx, rect, m.u(0.22)),
    }
    let down = response.is_pointer_button_down_on();
    let light = key.on.then_some(ink);
    if key.on || down || !key.list {
        gear::key_cap(painter, cx, rect.shrink(m.u(0.06)), light, down);
    }
    let strength: f32 = match (key.disabled, key.on || down) {
        (true, _) => 0.25,
        (_, true) => 1.0,
        _ => 0.66,
    };
    let light = light.filter(|_| !key.disabled);
    let mut room = rect.shrink2(vec2(m.u(0.1), 0.0));
    if key.list {
        let way = m.u(0.8);
        let at = pos2(rect.right() - 0.55 * way, rect.center().y);
        gear::list_sign(painter, cx, at, ink.gamma_multiply(0.85));
        room.max.x = rect.right() - way;
    }
    if let Some(icon) = key.icon {
        let color = gear::key_ink(cx, light, strength.max(0.9));
        crate::icons::draw_icon(painter, room, icon, color, 1.0, m);
        return response;
    }
    let centre = Align2::CENTER_CENTER;
    match key.value {
        None => {
            let color = match crate::ui::sheet::deletes(key.name) {
                true => crate::ui::sheet::DANGER.gamma_multiply(strength.max(0.4)),
                false => gear::key_ink(cx, light, strength),
            };
            gear::label(painter, cx, room, centre, key.name, 9, color);
        }
        Some(value) => {
            let mid = room.top() + room.height() * 0.42;
            let strong = gear::key_ink(cx, light, strength.max(0.9));
            let quiet = gear::ink(cx, 0.5);
            let top = Rect::from_min_max(room.min + vec2(0.0, m.u(0.12)), pos2(room.right(), mid));
            gear::label(painter, cx, top, centre, key.name, 7, quiet);
            let low = room.with_min_y(mid).with_max_y(room.bottom() - m.u(0.14));
            gear::label(painter, cx, low, centre, value, 10, strong);
        }
    }
    response
}

/// A round handle on a line, as the drum editor's envelope has.
pub(crate) fn handle(ui: &Ui, cx: &UiCtx, at: eframe::egui::Pos2, ink: Color32, held: bool) {
    let m = cx.m;
    let r = m.u(if held { 0.34 } else { 0.28 });
    let fill = if held { ink } else { gear::shade(cx, -0.45) };
    let stroke = eframe::egui::Stroke::new(m.u(0.06), ink);
    ui.painter().circle(at, r, fill, stroke);
}
