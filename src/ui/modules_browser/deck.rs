//! The sample browser in the app's housing (`DESIGN.md`, owner's design): its keys in its
//! head, the coloured filters in a trough under it, a window of glass with the sounds or the start page's drawers, and the
//! player at its foot, right on the transport plate. It stands at the heights everything in the housing has
//! ([`crate::ui::split`]) and goes down behind the transport as one piece.

use std::path::Path;

use eframe::egui::layers::ShapeIdx;
use eframe::egui::{
    Align2, Color32, Context, Id, LayerId, Order, Painter, Pos2, Rect, Sense, Shape, Stroke,
    StrokeKind, Ui, Vec2, pos2, vec2,
};

use super::look::{star, wave};
use super::{Chip, Chrome, Layout, SideButton, SidePanel, glyph};
use crate::icons::{IconId, draw_icon};
use crate::metrics::Metrics;
use crate::theme::DISABLED_ALPHA;
use crate::ui::main_screen::deck::free;
use crate::ui::picker_preview::GEAR_STRIP_H;
use crate::ui::split::{self, Split};
use crate::ui::widgets::gear;
use crate::ui::{UiCtx, anim, focus, housing};

/// Measures in U: the room at the sides, the head with its keys, the filters' trough and the room between two troughs.
pub(super) const SIDE: f32 = 0.3;
const HEAD: f32 = 1.9;
const KEYS: [f32; 2] = [0.5, 1.75];
const KEY_W: f32 = 1.8;
const FILTERS: f32 = 1.35;
const GAP: f32 = 0.2;
/// So many filters show at once.
const SHOWN: usize = 8;
/// A row of a sound: five of them at the height the browser opens at.
pub(super) const SOUND: f32 = 1.81;
/// The start page: the drawers with the room under them, a heading, a shelf.
pub(super) const DRAWER: f32 = 3.9;
pub(super) const HEADING: f32 = 0.95;
pub(super) const SHELF: f32 = 1.74;
/// The start page of the modules: a line of its tiles, how many stand in one, and the keys over them.
pub(super) const TILE: f32 = 2.95;
pub(super) const COLUMNS: usize = 3;
pub(super) const KEYS_ROW: f32 = 1.5;
/// The least the browser works in: lower, it goes down as one piece.
const LEAST: f32 = 10.0;
/// Where a row's picture, its name and its star stand, in U from the row's left and right end.
const WAVE: [f32; 2] = [0.4, 6.0];
const NAME: f32 = 6.7;
const STAR_AT: f32 = 1.1;
/// A tap this near a row's right end is its star's, in U.
pub(super) const STAR_W: f32 = 2.9;
const WORD: f32 = 2.3;

/// A browser that stands on the transport plate.
#[derive(Default)]
pub(super) struct Deck {
    pub on: bool,
    /// It is the sample browser, whose key in the transport is lit.
    sounds: bool,
    split: Split,
    /// It took its place, in a room so many points high.
    room: Option<f32>,
    /// What the head and the transport leave, and the part of it the browser shows in.
    pub free: Option<Rect>,
    /// The editor beside it that stays in reach while it is open ([`SidePanel::beside`]).
    pub live: Option<Rect>,
    held: bool,
}

impl SidePanel {
    /// The browser stands in the housing, over the transport.
    pub(crate) fn open_half(&mut self) {
        self.stand("Search all sounds");
        self.deck.sounds = true;
    }

    /// So does the browser of anything else: its search line says `hint`.
    pub(crate) fn stand(&mut self, hint: &'static str) {
        self.deck.on = true;
        self.search.hint = Some(hint);
    }

    /// The editor in `live` stays in reach: a tap there is the editor's and closes nothing. To be said every frame.
    pub(crate) fn beside(&mut self, live: Option<Rect>) {
        self.deck.live = live;
    }

    /// Whether it stands there, in the app's look.
    pub(super) fn stands(&self) -> bool {
        self.deck.on
    }

    /// Whether the panel leaves part of the window in sight over it.
    pub(super) fn is_half(&self, screen: Rect) -> bool {
        self.deck.on && crate::metrics::is_portrait(screen)
    }

    /// The browser's parts, wherever it stands on its way.
    pub(super) fn deck_layout(&mut self, ctx: &Context, screen: Rect, m: &Metrics) -> Layout {
        let room = free(ctx).unwrap_or(screen);
        let pass = ctx.cumulative_pass_nr();
        let sounds = self.deck.sounds;
        ctx.data_mut(|d| d.insert_temp(open_id(), (pass, sounds)));
        let mut panel = room;
        if self.is_half(screen) {
            let h = room.height();
            let deck = &mut self.deck;
            match deck.room.replace(h) {
                Some(was) => deck.split.keep(was, h),
                None => {
                    let f = places(room, m).first().copied().unwrap_or(0.0);
                    deck.split = Split { f, target: f };
                }
            }
            // Someone who types needs the room the keyboard leaves.
            if ctx.wants_keyboard_input() {
                deck.split.target = 0.0;
            }
            let step = anim::step(ctx, anim::PANEL_KEEP);
            if (deck.split).step(true, h * m.ppp(), step) {
                ctx.request_repaint();
            }
            panel = deck
                .split
                .housed(room, (m.u(LEAST), m.u(split::ONE_U)), m)
                .1;
        } else {
            panel.set_width(m.round_px(m.u(super::WIDTH)).min(room.width()));
        }
        self.deck.free = Some(room);
        let header = panel.with_max_y(panel.top() + m.u(HEAD));
        Layout {
            panel,
            header,
            close: pos2(panel.right() - m.u(SIDE + KEY_W / 2.0), header.center().y),
            list: panel.with_min_y(header.bottom()),
            first_button: pos2(panel.center().x, panel.bottom() - m.u(3.0)),
            button_step: 0.0,
        }
    }

    /// What of `panel` stands over the transport.
    pub(super) fn deck_shown(&self, panel: Rect) -> Rect {
        self.deck.free.map_or(panel, |r| panel.intersect(r))
    }

    /// The browser's body, its head with the keys and the rim it is pulled by. What was tapped: `None` the close key, or
    /// the button at that place of `chrome`; or whether it is to go back.
    pub(super) fn deck_head(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        at: &Layout,
        chrome: &Chrome,
        half: bool,
    ) -> Option<Tapped> {
        let m = cx.m;
        let id = chrome.id;
        let painter = ui.painter().clone();
        let mut tapped = None;
        housing::body(&painter, cx, at.panel);
        housing::edges(
            &painter,
            cx,
            at.panel,
            at.panel.with_min_y(at.panel.bottom()),
            self.deck.held,
        );
        if let (true, Some(room)) = (half, self.deck.free) {
            // Its whole head takes the finger; the keys lie over it.
            let rim = housing::rim(at.panel, m).union(at.header);
            let places = places(room, m);
            let (close, held) = split::pull_by(
                ui,
                (id.with("grab"), rim),
                &mut self.deck.split,
                (&places, m.u(LEAST)),
                room,
                cx,
            );
            self.deck.held = held;
            if close {
                tapped = Some(Tapped::Close);
            }
        }
        let [top, low] = KEYS.map(|y| at.panel.top() + m.u(y));
        let keys = self.deck_keys(chrome);
        let trough = Rect::from_min_max(
            pos2(
                at.panel.right() - m.u(SIDE + KEY_W * (keys.len() + 1) as f32),
                top,
            ),
            pos2(at.panel.right() - m.u(SIDE), low),
        );
        gear::glass(&painter, cx, trough, m.u(0.24));
        let cells = gear::key_rects(trough, &vec![1.0; keys.len() + 1]);
        for (n, &cell) in cells.iter().enumerate() {
            if n > 0 {
                let y = cell.y_range().shrink(m.u(0.35));
                let line = Stroke::new(m.t() * 0.4, gear::ink(cx, 0.12));
                painter.vline(cell.left(), y, line);
            }
            let Some(&i) = keys.get(n) else {
                let response = focus::interact(ui, cell, id.with("close"), Sense::click());
                let face = cell.shrink(m.u(0.07));
                let down = response.is_pointer_button_down_on();
                gear::key_cap(&painter, cx, face, None, down);
                sign(&painter, m, face.center(), Sign::Down, gear::ink(cx, 0.9));
                if response.clicked() {
                    crate::haptics::strong(ui.ctx());
                    tapped = Some(Tapped::Close);
                }
                continue;
            };
            let (label, on, enabled) = match chrome.buttons[i] {
                SideButton::Plain(label, enabled) => (label, false, enabled),
                SideButton::Toggle(label, on, enabled) => (label, on, enabled),
                SideButton::Menu(enabled) => ("options", false, enabled),
                _ => ("Search", self.search.shown(), true),
            };
            let response = focus::interact(ui, cell, id.with(label.to_lowercase()), Sense::click());
            // An icon has no word: its name is for screen readers.
            response.widget_info(|| {
                eframe::egui::WidgetInfo::labeled(eframe::egui::WidgetType::Button, enabled, label)
            });
            let face = cell.shrink(m.u(0.07));
            let down = enabled && response.is_pointer_button_down_on();
            gear::key_cap(&painter, cx, face, on.then_some(gear::light(cx)), down);
            let ink = match (enabled, on) {
                (false, _) => gear::ink(cx, 0.9 * DISABLED_ALPHA),
                (true, false) => gear::ink(cx, 0.9),
                (true, true) => gear::key_ink(cx, Some(gear::light(cx)), 1.0),
            };
            match key_sign(label) {
                Some(s) => sign(&painter, m, face.center(), s, ink),
                None => draw_icon(&painter, face, IconId::Import, ink, 0.6, m),
            }
            if response.clicked() && enabled {
                crate::haptics::fine(ui.ctx());
                self.menu_at = Some(pos2(cell.center().x, cell.bottom() + m.u(0.2)));
                tapped = Some(Tapped::Key(i));
            }
        }
        let mut left = at.panel.left() + m.u(SIDE);
        if chrome.back {
            let key = Rect::from_min_max(pos2(left, top), pos2(left + m.u(1.3), low));
            let mut response = focus::interact(ui, key, id.with("back"), Sense::click());
            let press = crate::ui::gesture::press(ui, &mut response, m, Vec2::length);
            gear::glass(&painter, cx, key, m.u(0.24));
            let down = response.is_pointer_button_down_on();
            gear::key_cap(&painter, cx, key.shrink(m.u(0.07)), None, down);
            sign(&painter, m, key.center(), Sign::Back, gear::ink(cx, 0.95));
            if press.long {
                crate::haptics::strong(ui.ctx());
                tapped = Some(Tapped::Home);
            } else if response.clicked() && !press.long_released {
                crate::haptics::strong(ui.ctx());
                tapped = Some(Tapped::Back);
            }
            left = key.right() + m.u(0.32);
        } else {
            left += m.u(0.25);
        }
        // Where it is, with the way there under it; at the start, what the pick is for.
        let parts: Vec<&str> = chrome.title.trim_start().split(" | ").collect();
        let quiet = gear::engraved(cx, 0.6);
        let (title, small, light) = match (&self.purpose, chrome.back, &parts[..]) {
            // Beside an editor what it is for changes while a folder is open: that goes before the way there.
            (Some((_, name, color)), true, [.., here]) if self.deck.live.is_some() => {
                (here.to_uppercase(), name.clone(), *color)
            }
            (_, true, [way @ .., here]) => {
                let way = way.get(1..).unwrap_or_default();
                let way = way.iter().rev().take(2).rev().copied();
                (
                    here.to_uppercase(),
                    way.collect::<Vec<_>>().join(" / "),
                    quiet,
                )
            }
            (Some((_, name, color)), ..) => ("SAMPLES".to_owned(), name.clone(), *color),
            _ => (parts.concat().to_uppercase(), String::new(), quiet),
        };
        let room = Rect::from_min_max(pos2(left, top), pos2(trough.left() - m.u(0.2), low));
        let align = Align2::LEFT_CENTER;
        let ink = gear::engraved(cx, 0.95);
        if small.is_empty() {
            gear::label(&painter, cx, room, align, &title, 11, ink);
        } else {
            let (up, under) = room.split_top_bottom_at_fraction(0.56);
            gear::label(&painter, cx, up, align, &title, 11, ink);
            gear::label(&painter, cx, under, align, &small, 7, light);
        }
        tapped
    }

    /// The keys of `chrome` in the head, from what is reached for most to the menu.
    fn deck_keys(&self, chrome: &Chrome) -> Vec<usize> {
        let mut keys: Vec<usize> = (0..chrome.buttons.len())
            .filter(|&i| !matches!(chrome.buttons[i], SideButton::SearchLine))
            .collect();
        keys.sort_by_key(|&i| match chrome.buttons[i] {
            SideButton::Search => 0,
            SideButton::Toggle(..) => 1,
            SideButton::Plain(label, _) if label.starts_with("Sort") => 2,
            SideButton::Plain(..) => 3,
            _ => 4,
        });
        keys
    }

    /// The filters: a word over its category's colour, the lit ones raised with it in their word. Several at once; a
    /// swipe goes on to the next ones. Takes its height off `list`; returns the filter tapped.
    pub(super) fn filters(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        id: Id,
        chips: &[Chip],
        list: &mut Rect,
    ) -> Option<usize> {
        let m = cx.m;
        let trough = Rect::from_min_size(
            pos2(list.left() + m.u(SIDE), list.top() + m.u(0.12)),
            vec2(list.width() - 2.0 * m.u(SIDE), m.u(FILTERS)),
        );
        list.min.y = trough.bottom() + m.u(GAP);
        gear::glass(ui.painter(), cx, trough, m.u(0.24));
        let painter = ui.painter_at(trough);
        let w = trough.width() / SHOWN as f32;
        // The fixed ones have their places in front, a cut after them; the rest is swiped in the room beside.
        let fixed = chips.iter().take_while(|c| c.fixed).count();
        let cut = if fixed > 0 { m.u(0.14) } else { 0.0 };
        let run = trough.with_min_x(trough.left() + fixed as f32 * w + cut);
        if fixed > 0 {
            let line = Stroke::new(m.t() * 0.4, gear::ink(cx, 0.3));
            painter.vline(
                run.left() - cut / 2.0,
                trough.y_range().shrink(m.u(0.25)),
                line,
            );
        }
        let most = ((chips.len() - fixed) as f32 * w - run.width()).max(0.0);
        let drag = ui.interact(run, id.with("chips"), Sense::drag());
        let ctx = ui.ctx().clone();
        if drag.dragged() {
            self.chip_pos = (self.chip_pos - drag.drag_delta().x).clamp(0.0, most);
            self.chip_to = None;
            crate::haptics::notch(&ctx, id.with("chips"), self.chip_pos, w);
        } else if drag.drag_stopped() {
            // It rolls on and comes to rest on whole keys.
            let speed = ui.input(|i| i.pointer.velocity().x);
            let to = ((self.chip_pos - speed * 0.18) / w).round() * w;
            self.chip_to = Some(to.clamp(0.0, most));
        }
        if let Some(first) = self.chip_first.take() {
            // In the middle, so that its neighbours tell that it is one of many.
            let to = (first as f32 - ((SHOWN - fixed) / 2) as f32) * w;
            (self.chip_pos, self.chip_to) = (to.clamp(0.0, most), None);
        }
        if let Some(to) = self.chip_to {
            let left = to - self.chip_pos;
            if left.abs() < 0.3 || !anim::enabled(&ctx) {
                (self.chip_pos, self.chip_to) = (to, None);
            } else {
                self.chip_pos += anim::step(&ctx, 0.82) * left;
                ctx.request_repaint();
            }
        }
        let mut tapped = None;
        for (k, chip) in chips.iter().enumerate() {
            let (room, x) = match k.checked_sub(fixed) {
                None => (trough, trough.left() + k as f32 * w),
                Some(k) => (run, run.left() + k as f32 * w - self.chip_pos),
            };
            let cell = Rect::from_min_size(pos2(x, trough.top()), vec2(w, trough.height()));
            if cell.right() < room.left() + 0.5 || cell.left() > room.right() - 0.5 {
                continue;
            }
            let painter = painter.with_clip_rect(painter.clip_rect().intersect(room));
            let seat = cell.intersect(room);
            let response = focus::interact(ui, seat, id.with(("chip", k)), Sense::click());
            let face = cell.shrink(m.u(0.07));
            let down = response.is_pointer_button_down_on();
            gear::key_cap(&painter, cx, face, chip.on.then_some(chip.color), down);
            let ink = match chip.on {
                true => gear::key_ink(cx, Some(chip.color), 1.0),
                false => gear::ink(cx, 0.85),
            };
            let room = face.with_max_y(face.bottom() - m.u(0.3));
            let word = chip.label.to_uppercase();
            let mid = Align2::CENTER_CENTER;
            gear::label(
                &painter,
                cx,
                room.shrink2(vec2(m.u(0.04), 0.0)),
                mid,
                &word,
                8,
                ink,
            );
            let bar = Rect::from_center_size(
                pos2(cell.center().x, cell.bottom() - m.u(0.32)),
                vec2(m.u(0.72), m.u(0.075)),
            );
            painter.rect_filled(bar, bar.height() / 2.0, chip.color);
            if response.clicked() {
                crate::haptics::fine(&ctx);
                tapped = Some(k);
            }
        }
        tapped
    }

    /// Cuts what the panel drew in its layer to the room over the transport plate.
    pub(super) fn deck_cut(&self, ctx: &Context, id: Id) {
        let Some(free) = self.deck.free.filter(|_| self.deck.on) else {
            return;
        };
        // Its shadow falls a little way up.
        let room = free.with_min_y(ctx.content_rect().top());
        ctx.graphics_mut(|g| {
            if let Some(list) = g.get_mut(LayerId::new(Order::Foreground, id)) {
                for i in 0..list.next_idx().0 {
                    list.mutate_shape(ShapeIdx(i), |s| s.clip_rect = s.clip_rect.intersect(room));
                }
            }
        });
    }
}

fn open_id() -> Id {
    Id::new("sample browser in the housing")
}

fn beside_id() -> Id {
    Id::new("sample browser beside an editor")
}

/// The browser in `panel` leaves the editor in `live` in reach, this pass.
pub(super) fn stands_beside(ctx: &Context, live: Rect, panel: Rect) {
    let pass = ctx.cumulative_pass_nr();
    ctx.data_mut(|d| d.insert_temp(beside_id(), (pass, live, panel)));
}

/// The browser that leaves an editor in reach, as of this pass or the last: the editor's room, and its own.
fn beside(ctx: &Context) -> Option<(Rect, Rect)> {
    let pass = ctx.cumulative_pass_nr();
    ctx.data(|d| d.get_temp::<(u64, Rect, Rect)>(beside_id()))
        .filter(|(p, ..)| pass.saturating_sub(*p) <= 1)
        .map(|(_, live, panel)| (live, panel))
}

/// `at` is the editor's, though a browser is open over its lower part ([`SidePanel::beside`]).
pub(crate) fn leaves(ctx: &Context, at: Pos2) -> bool {
    beside(ctx).is_some_and(|(live, panel)| live.contains(at) && !panel.contains(at))
}

/// Where the browser over the lower part of the editor in `room` begins: the rows under it are to be reached by
/// scrolling.
pub(crate) fn roof(ctx: &Context, room: Rect) -> Option<f32> {
    beside(ctx)
        .filter(|(live, panel)| {
            // Its middle: `live` is the last pass's, and the editor's top moves as it grows by a row or is pulled.
            live.contains(room.center()) && panel.x_range().contains(room.center().x)
        })
        .map(|(_, panel)| panel.top())
}

/// A browser stands on the transport plate, as of this pass or the last.
pub(crate) fn open(ctx: &Context) -> bool {
    let pass = ctx.cumulative_pass_nr();
    ctx.data(|d| d.get_temp::<(u64, bool)>(open_id()))
        .is_some_and(|(p, _)| pass.saturating_sub(p) <= 1)
}

/// The one that stands there ([`open`]) is the sample browser.
pub(crate) fn sounds(ctx: &Context) -> bool {
    open(ctx) && ctx.data(|d| d.get_temp::<(u64, bool)>(open_id()).is_some_and(|(_, s)| s))
}

/// The heights the browser snaps to in `room`, the first the one it opens at.
fn places(room: Rect, m: &Metrics) -> Vec<f32> {
    split::places(m.u(split::ONE_U), 0.0, room, m)
}

/// A tap in the browser's head.
#[derive(Clone, Copy)]
pub(super) enum Tapped {
    Close,
    Back,
    /// The back key held: all the way.
    Home,
    Key(usize),
}

/// The signs on the head's keys.
#[derive(Clone, Copy)]
enum Sign {
    Search,
    Select,
    Sort(bool),
    Folder,
    Menu,
    Down,
    Back,
}

fn key_sign(label: &str) -> Option<Sign> {
    Some(match label {
        "Search" => Sign::Search,
        "Select" => Sign::Select,
        "Sort: new" => Sign::Sort(true),
        "Sort: name" | "Sort" => Sign::Sort(false),
        "New folder" => Sign::Folder,
        "options" => Sign::Menu,
        _ => return None,
    })
}

/// Draws `sign` round `c`, all of them of one line.
fn sign(painter: &Painter, m: &Metrics, c: eframe::egui::Pos2, sign: Sign, ink: Color32) {
    let line = Stroke::new(m.u(0.068), ink);
    let at = |x: f32, y: f32| c + 0.88 * vec2(m.u(x), m.u(y));
    // One shape, so that on light metal all of it turns dark ([`crate::ui::contrast`]).
    let mut parts: Vec<Shape> = Vec::new();
    let mut path = |points: &[(f32, f32)]| {
        let points = points.iter().map(|&(x, y)| at(x, y)).collect();
        parts.push(Shape::line(points, line));
    };
    match sign {
        Sign::Search => {
            path(&[(0.13, 0.13), (0.33, 0.33)]);
            parts.push(Shape::circle_stroke(at(-0.05, -0.05), m.u(0.21), line));
        }
        Sign::Select => {
            let r = Rect::from_center_size(c, Vec2::splat(m.u(0.52)));
            path(&[(-0.14, 0.0), (-0.03, 0.12), (0.16, -0.12)]);
            let frame = Shape::rect_stroke(r, m.u(0.12), line, StrokeKind::Middle);
            parts.push(frame);
        }
        Sign::Sort(newest) => {
            // The arrow of the order that is on is the longer one.
            let (up, down) = if newest { (0.16, 0.3) } else { (0.3, 0.16) };
            path(&[(-0.17, 0.3), (-0.17, -up)]);
            path(&[(-0.31, 0.14 - up), (-0.17, -up), (-0.03, 0.14 - up)]);
            path(&[(0.17, -0.3), (0.17, down)]);
            path(&[(0.03, down - 0.14), (0.17, down), (0.31, down - 0.14)]);
        }
        Sign::Folder => {
            path(&[
                (-0.36, 0.28),
                (-0.36, -0.27),
                (-0.1, -0.27),
                (-0.01, -0.16),
                (0.36, -0.16),
                (0.36, 0.28),
                (-0.36, 0.28),
                (-0.36, -0.27),
            ]);
            path(&[(0.0, -0.05), (0.0, 0.18)]);
            path(&[(-0.115, 0.065), (0.115, 0.065)]);
        }
        Sign::Menu => {
            for x in [-0.25, 0.0, 0.25] {
                parts.push(Shape::circle_filled(at(x, 0.0), m.u(0.065), ink));
            }
        }
        Sign::Down => path(&[(-0.24, -0.11), (0.0, 0.13), (0.24, -0.11)]),
        Sign::Back => path(&[(0.11, -0.26), (-0.15, 0.0), (0.11, 0.26)]),
    }
    painter.add(Shape::Vec(parts));
}

/// The window the rows stand in: over the player's room, or down to the browser's foot. Cuts `list` to it.
pub(super) fn window(list: &mut Rect, m: &Metrics) {
    *list = Rect::from_min_max(
        list.min + vec2(m.u(SIDE), 0.0),
        list.max - vec2(m.u(SIDE), m.u(SIDE)),
    );
}

/// The joint the player's part of the plate begins with.
pub(super) fn player_joint(painter: &Painter, cx: &UiCtx, panel: Rect) {
    let y = panel.bottom() - cx.m.u(GEAR_STRIP_H);
    gear::joint(painter, cx, panel.x_range(), y);
}

/// The frame of a row that is chosen, pressed or flashes.
pub(super) fn seat(rect: Rect, m: &Metrics) -> (Rect, f32) {
    (rect.shrink2(vec2(m.u(0.08), m.u(0.05))), m.u(0.16))
}

/// What a row of the browser shows.
pub(super) struct Sound<'a> {
    pub name: &'a str,
    pub place: Option<&'a str>,
    pub file: Option<&'a Path>,
    pub color: Color32,
    pub word: Option<&'a str>,
    pub star: bool,
    pub current: bool,
    pub down: bool,
    pub enabled: bool,
    /// Select mode: how far its dot has grown, and whether it is chosen.
    pub select: Option<(f32, bool)>,
    /// The symbol of what it is, where it has no wave.
    pub sign: Option<glyph::Sign>,
}

/// A star at `at`: filled for a favourite, else its outline.
fn star_mark(painter: &Painter, cx: &UiCtx, at: eframe::egui::Pos2, on: bool) {
    let r = cx.m.u(0.42);
    if on {
        star(painter, at, r);
        return;
    }
    let point = |k: usize| {
        let a = k as f32 * std::f32::consts::PI / 5.0 - std::f32::consts::FRAC_PI_2;
        at + if k.is_multiple_of(2) { r } else { 0.45 * r } * vec2(a.cos(), a.sin())
    };
    let line = Stroke::new(cx.m.u(0.045), gear::ink(cx, 0.4));
    painter.add(Shape::closed_line((0..10).map(point).collect(), line));
}

/// A sound whose type is `word` is a wavetable.
pub(super) fn is_table(word: Option<&str>) -> bool {
    word == Some(crate::ui::sample_tags::Tag::Wavetable.label())
}

/// One sound: its wave in its colour, its name over what is known of it, the word for what it is, and its star. The chosen
/// one is a raised cap with its wave in a window of its own.
pub(super) fn sound(painter: &Painter, cx: &UiCtx, rect: Rect, row: &Sound) {
    let m = cx.m;
    let (face, round) = seat(rect, m);
    let chosen = row.current && row.select.is_none();
    let slide = row.select.map_or(0.0, |(t, _)| m.u(0.95) * t);
    let window = Rect::from_x_y_ranges(
        rect.left() + m.u(WAVE[0] - 0.2) + slide..=rect.left() + m.u(WAVE[1]),
        rect.top() + m.u(0.17)..=rect.bottom() - m.u(0.17),
    );
    // Only between two rows that both lie in the glass.
    let line = Stroke::new(m.t() * 0.4, gear::ink(cx, 0.07));
    painter.hline(rect.x_range().shrink(m.u(0.25)), rect.bottom(), line);
    if chosen {
        gear::front(painter, cx, face, round);
        if row.file.is_some() {
            gear::glass(painter, cx, window, m.u(0.14));
        }
    } else if row.down {
        painter.rect_filled(face, round, gear::ink(cx, 0.07));
    }
    if let Some((t, on)) = row.select {
        let at = pos2(rect.left() + m.u(0.62), rect.center().y);
        painter.circle_filled(at, m.u(0.3) * t, gear::ink(cx, 0.14));
        if on {
            painter.circle_filled(at, m.u(0.17) * t, gear::light(cx));
        }
    }
    let faded = if row.enabled { 1.0 } else { DISABLED_ALPHA };
    let mut facts = Vec::new();
    if let Some(file) = row.file {
        let inner = window.shrink2(vec2(m.u(0.2), m.u(0.14)));
        let file = (file, is_table(row.word));
        facts.extend(wave(
            painter,
            cx,
            inner,
            file,
            row.color.gamma_multiply(faded),
        ));
        facts.extend(crate::ui::sample_tags::facts(row.name));
    }
    let mut small = facts.join("  ");
    if let Some(place) = row.place.filter(|p| !p.is_empty()) {
        if !small.is_empty() {
            small.push_str("  ·  ");
        }
        small.push_str(place);
    }
    let left = Align2::LEFT_CENTER;
    let light = |t: f32| match chosen {
        true => gear::engraved(cx, t),
        false => gear::ink(cx, t),
    };
    let mut end = rect.right() - m.u(if row.file.is_some() { WORD } else { 0.5 });
    if let Some(word) = row.word {
        // A module's name leaves its category room to be read whole ("Reverb & Delay").
        let wide = m.u(if row.file.is_some() { 2.4 } else { 3.8 });
        let room = Rect::from_x_y_ranges(end - wide..=end, rect.y_range());
        gear::label(painter, cx, room, Align2::RIGHT_CENTER, word, 7, row.color);
        end -= gear::width(painter, cx, word, 7.0).min(wide) + m.u(0.3);
    }
    // Without a wave the name stands at the left, after the symbol of what it is.
    let mut from = rect.left() + m.u(NAME);
    if row.file.is_none() {
        from = rect.left() + m.u(0.6) + slide;
        if let Some(sign) = row.sign {
            let side = m.u(1.4);
            let at = pos2(from + side / 2.0 - m.u(0.1), rect.center().y);
            let seat = Rect::from_center_size(at, Vec2::splat(side));
            if chosen {
                gear::glass(painter, cx, seat, m.u(0.2));
            }
            let color = row.color.gamma_multiply(faded);
            glyph::paint_in(painter, cx, (seat, m.u(1.15)), sign, color);
            from = seat.right() + m.u(0.35);
        }
    }
    let room = Rect::from_x_y_ranges(from..=end, rect.y_range());
    let ink = light(0.95 * faded);
    let cut = |room: Rect, text: &str, pts: f32, ink| {
        super::truncated(painter, room, left, text, m.font_id_pt(pts), ink, 0);
    };
    if small.is_empty() {
        cut(room, row.name, 10.0, ink);
    } else {
        let mid = room.center().y;
        cut(
            room.with_min_y(mid - m.u(0.62)).with_max_y(mid + m.u(0.12)),
            row.name,
            10.0,
            ink,
        );
        let under = room.with_min_y(mid + m.u(0.12)).with_max_y(mid + m.u(0.62));
        cut(under, &small, 7.0, light(0.5));
    }
    if row.enabled && row.file.is_some() {
        let at = pos2(rect.right() - m.u(STAR_AT), rect.center().y);
        star_mark(painter, cx, at, row.star);
    }
}

/// A category on the start page of the modules, in the trough of them all: its symbol in its colour, its name under it, as
/// the keys of the transport. `col` and `line` are its place.
pub(super) fn tile(
    painter: &Painter,
    cx: &UiCtx,
    r: Rect,
    (sign, name, color): (Option<glyph::Sign>, &str, Color32),
    (col, line): (usize, usize),
    down: bool,
) {
    let m = cx.m;
    let hair = Stroke::new(m.t() * 0.4, gear::ink(cx, 0.12));
    if col > 0 {
        painter.vline(r.left(), r.y_range().shrink(m.u(0.35)), hair);
    }
    if line > 0 {
        painter.hline(r.x_range().shrink(m.u(0.35)), r.top(), hair);
    }
    if down {
        gear::raised(painter, cx, r.shrink(m.u(0.07)), None);
    }
    let side = m.u(1.5);
    let at = pos2(r.center().x, r.top() + 0.4 * r.height());
    let seat = Rect::from_center_size(at, Vec2::splat(side));
    if let Some(sign) = sign {
        glyph::paint_in(painter, cx, (seat, side), sign, color);
    }
    let room = Rect::from_x_y_ranges(
        r.x_range().shrink(m.u(0.1)),
        seat.bottom()..=r.bottom() - m.u(0.2),
    );
    let (mid, word) = (Align2::CENTER_CENTER, name.to_uppercase());
    gear::label(painter, cx, room, mid, &word, 8, gear::ink(cx, 0.9));
}

/// One of the `of` keys side by side in the trough of `row`, the `place`th: a way into another list.
pub(super) fn key_rect(row: Rect, (place, of): (u8, u8), m: &Metrics) -> Rect {
    let trough = key_trough(row, m);
    let w = trough.width() / f32::from(of.max(1));
    Rect::from_min_size(
        pos2(trough.left() + f32::from(place) * w, trough.top()),
        vec2(w, trough.height()),
    )
}

fn key_trough(row: Rect, m: &Metrics) -> Rect {
    row.with_max_y(row.bottom() - m.u(GAP))
}

/// Draws that key, the first one the trough of them all.
pub(super) fn key(painter: &Painter, cx: &UiCtx, row: Rect, at: (u8, u8), name: &str, down: bool) {
    let m = cx.m;
    if at.0 == 0 {
        gear::glass(painter, cx, key_trough(row, m), m.u(0.24));
    }
    let cell = key_rect(row, at, m);
    if at.0 > 0 {
        let y = cell.y_range().shrink(m.u(0.35));
        painter.vline(
            cell.left(),
            y,
            Stroke::new(m.t() * 0.4, gear::ink(cx, 0.12)),
        );
    }
    if down {
        gear::raised(painter, cx, cell.shrink(m.u(0.07)), None);
    }
    let word = name.to_uppercase();
    let mid = Align2::CENTER_CENTER;
    gear::label(painter, cx, cell, mid, &word, 9, gear::ink(cx, 0.9));
}

/// A folder or a favourite: a metal shelf with how much is in it, its star and the way in.
pub(super) fn shelf(painter: &Painter, cx: &UiCtx, rect: Rect, row: &Sound, starred: bool) {
    let m = cx.m;
    let face = rect.shrink2(vec2(m.u(0.1), m.u(0.055)));
    let round = m.u(0.14);
    gear::front(painter, cx, face, round);
    if row.down {
        painter.rect_filled(face, round, gear::ink(cx, 0.07));
    }
    let faded = if row.enabled { 1.0 } else { DISABLED_ALPHA };
    let slide = row.select.map_or(0.0, |(t, _)| m.u(0.95) * t);
    if let Some((t, on)) = row.select {
        let at = pos2(rect.left() + m.u(0.62), rect.center().y);
        painter.circle_filled(at, m.u(0.3) * t, gear::shade(cx, -0.5));
        if on {
            painter.circle_filled(at, m.u(0.17) * t, gear::light(cx));
        }
    }
    let y = rect.center().y;
    let way = pos2(rect.right() - m.u(0.68), y);
    let line = Stroke::new(m.u(0.07), gear::engraved(cx, 0.6 * faded));
    let points = [(-0.09, -0.2), (0.11, 0.0), (-0.09, 0.2)];
    let points = points.map(|(x, y)| way + vec2(m.u(x), m.u(y))).to_vec();
    painter.add(Shape::line(points, line));
    if starred {
        star_mark(painter, cx, pos2(rect.right() - m.u(1.5), y), row.star);
    }
    let mut room = Rect::from_x_y_ranges(
        face.left() + m.u(0.5) + slide..=rect.right() - m.u(2.1),
        rect.y_range(),
    );
    if let Some(count) = row.place.filter(|p| !p.is_empty()) {
        let ink = gear::engraved(cx, 0.55);
        gear::label(painter, cx, room, Align2::RIGHT_CENTER, count, 7, ink);
        room.max.x -= gear::width(painter, cx, count, 7.0) + m.u(0.3);
    }
    let (left, ink) = (Align2::LEFT_CENTER, gear::engraved(cx, 0.95 * faded));
    super::truncated(painter, room, left, row.name, m.font_id_pt(10.0), ink, 0);
}

/// Where the drawer `place` of the three stands in its row's `rect`.
pub(super) fn drawer_rect(rect: Rect, place: u8, m: &Metrics) -> Rect {
    // As much of the trough shows under them as beside them; their own shadow lies in it.
    let inner = rect.with_max_y(rect.bottom() - m.u(0.3)).shrink(m.u(0.13));
    let inner = inner.with_max_y(inner.bottom() + m.u(0.05));
    let gap = m.u(0.08);
    let w = (inner.width() - 2.0 * gap) / 3.0;
    let x = inner.left() + f32::from(place) * (w + gap);
    Rect::from_min_size(pos2(x, inner.top()), vec2(w, inner.height()))
}

/// The light of the drawer `place`: the app's sounds, the user's own, what was recorded.
fn drawer_light(place: u8) -> Color32 {
    use crate::theme::Tint;
    gear::hue([Tint::Green, Tint::Sky, Tint::Red][usize::from(place.min(2))])
}

/// One of the three drawers: its name, how much is in it, its light and the slot a finger pulls it by.
pub(super) fn drawer(painter: &Painter, cx: &UiCtx, r: Rect, place: u8, row: &Sound) {
    let m = cx.m;
    let r = if row.down { r.shrink(m.u(0.04)) } else { r };
    gear::front(painter, cx, r, m.u(0.16));
    let line = |y: f32, h: f32| {
        let at = pos2(r.center().x, r.top() + m.u(y));
        Rect::from_center_size(at, vec2(r.width() - m.u(0.3), m.u(h)))
    };
    let mid = Align2::CENTER_CENTER;
    gear::label(
        painter,
        cx,
        line(0.75, 0.8),
        mid,
        row.name,
        10,
        gear::engraved(cx, 0.95),
    );
    if let Some(sub) = row.place {
        gear::label(
            painter,
            cx,
            line(1.3, 0.5),
            mid,
            sub,
            7,
            gear::engraved(cx, 0.55),
        );
    }
    let at = pos2(r.center().x, r.top() + m.u(1.68));
    let bar = Rect::from_center_size(at, vec2(m.u(0.7), m.u(0.075)));
    painter.rect_filled(bar, bar.height() / 2.0, drawer_light(place));
    let at = pos2(r.center().x, r.top() + m.u(2.55));
    let slot = Rect::from_center_size(at, vec2((0.46 * r.width()).min(m.u(2.9)), m.u(0.46)));
    let round = slot.height() / 2.0;
    gear::glass(painter, cx, slot, round);
    // The lip the finger takes.
    let lip = slot
        .shrink2(vec2(m.u(0.12), m.u(0.13)))
        .translate(vec2(0.0, m.u(0.03)));
    let tones = (gear::shade(cx, 0.2), gear::shade(cx, 0.02));
    gear::slab(painter, lip, lip.height() / 2.0, tones.0, tones.1);
}

/// The trough of the start page's drawers or shelves, `all` their rows, as far as `list` shows it.
pub(super) fn trough(painter: &Painter, cx: &UiCtx, all: Rect, list: Rect) -> Rect {
    let seen = all.intersect(list);
    if seen.height() > cx.m.u(0.3) {
        gear::glass(painter, cx, seen, cx.m.u(0.24));
    }
    seen
}
