//! The side browsers' panel in the app's look (owner's design, `prototypes/menus/1_browser.png`): a plate with its title
//! and a raised key that closes it, the path on a line of its own, the panel's buttons as the keys of a rail along its
//! foot, and rows that show what they are: a waveform, a folder, a category's light.

use std::path::Path;

use eframe::egui::{
    Align2, Color32, Context, Id, Painter, Rect, Sense, Ui, Vec2, lerp, pos2, vec2,
};

use super::{Chrome, Layout, SideButton, SidePanel, WIDTH};
use crate::icons::{IconId, draw_icon};
use crate::metrics::Metrics;
use crate::theme::DISABLED_ALPHA;
use crate::ui::widgets::gear;
use crate::ui::{UiCtx, anim, focus, sheet, thumbs};

/// Measures in U: the head with its grip, the edge at the sides, the path's line, the rail of keys with the room around
/// it, and a row's picture.
pub(super) const HEAD: f32 = 2.0;
pub(super) const EDGE: f32 = 0.45;
pub(super) const PATH: f32 = 1.35;
const FOOT: f32 = 1.9;
const RAIL: f32 = 1.45;
pub(super) const PICTURE: f32 = 5.5;
/// A big drawer with the gap under it, a row of the cabinet and one of a sound.
pub(super) const DRAWER: f32 = 4.6;
pub(super) const SHELF: f32 = 2.1;
pub(super) const SOUND: f32 = 2.0;
/// A heading between rows, in rows.
pub(super) const HEADING: f32 = 0.62;
/// The share of the window's height a browser opens at that leaves what is over it in sight.
const HALF: f32 = 0.62;
/// How far (U) its head is pulled to change its height, or to close it.
const PULL: f32 = 1.5;

/// A favourite's star, and what has no colour of its own.
pub(super) const STAR: Color32 = Color32::from_rgb(0xc9, 0xa2, 0x4c);

/// A browser that leaves the beat over it in sight: how high it stands (0 half, 1 full), where it goes, and how far its
/// head is pulled just now.
#[derive(Default)]
pub(super) struct Half {
    pub on: bool,
    tall: f32,
    full: bool,
    pull: f32,
}

impl SidePanel {
    /// The panel stands at half height when it opens; its head pulls it up.
    pub(crate) fn open_half(&mut self) {
        self.half.on = true;
        self.search.hint = Some("Search all sounds");
    }

    /// Whether the panel leaves part of the window in sight over it.
    pub(super) fn is_half(&self, screen: Rect) -> bool {
        self.half.on && crate::metrics::is_portrait(screen)
    }

    /// The panel's parts at rest.
    pub(super) fn gear_layout(
        &mut self,
        ctx: &Context,
        screen: Rect,
        chrome: &Chrome,
        m: &Metrics,
    ) -> Layout {
        let mut panel = super::layout(screen, 1.0, m).panel;
        if self.is_half(screen) {
            // Someone who types needs the room the keyboard leaves.
            self.half.full |= ctx.wants_keyboard_input();
            let to = if self.half.full { 1.0 } else { 0.0 };
            self.half.tall += anim::step(ctx, 0.75) * (to - self.half.tall);
            if (to - self.half.tall).abs() < 0.004 {
                self.half.tall = to;
            } else {
                ctx.request_repaint();
            }
            let high = screen.height() * lerp(HALF..=1.0, self.half.tall) - self.half.pull;
            panel.min.y = panel.max.y - high.clamp(m.u(6.0), screen.height());
        } else {
            panel.set_width(m.round_px(m.u(WIDTH)).min(screen.width()));
            if crate::metrics::is_portrait(screen) {
                panel = screen;
            }
        }
        let header = panel.with_max_y(panel.top() + m.u(HEAD));
        let foot = match self.keys_of(chrome).is_empty() {
            true => 0.0,
            false => m.u(FOOT),
        };
        Layout {
            panel,
            header,
            close: pos2(panel.right() - m.u(EDGE + 0.6), header.bottom() - m.u(0.85)),
            back: Rect::NOTHING,
            list: Rect::from_min_max(
                pos2(panel.left(), header.bottom()),
                panel.max - vec2(0.0, foot),
            ),
            first_button: pos2(panel.center().x, panel.bottom() - m.u(3.0)),
            button_step: 0.0,
        }
    }

    /// The buttons of `chrome` that are keys of the rail, `Search` having a line of its own: the menu's key last.
    fn keys_of(&self, chrome: &Chrome) -> Vec<usize> {
        let mut keys: Vec<usize> = (chrome.buttons.iter().enumerate())
            .filter(|(_, b)| !matches!(b, SideButton::Search | SideButton::SearchLine))
            .map(|(i, _)| i)
            .collect();
        keys.sort_by_key(|&i| matches!(chrome.buttons[i], SideButton::Menu(_)));
        keys
    }

    /// The panel's plate, its head with the grip and the close key. `true`: it closes.
    pub(super) fn head(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        at: &Layout,
        chrome: &Chrome,
        screen: Rect,
    ) -> bool {
        let m = cx.m;
        let id = chrome.id;
        let painter = ui.painter().clone();
        let half = self.is_half(screen);
        let mut close = false;
        if half && self.half.tall < 1.0 {
            sheet::face(&painter, cx, at.panel);
            // The metal under the round corners, and the light on the plate's upper edge.
            let round = m.u(0.55);
            let body = at
                .panel
                .with_min_y(at.panel.top() + round)
                .shrink2(vec2(m.t(), 0.0));
            gear::metal(&painter, cx, body, (0.03, -0.06));
            let x = eframe::egui::Rangef::new(at.panel.left() + round, at.panel.right() - round);
            gear::sheen(&painter, x, at.panel.top(), m.t() * 0.7, 96);
        } else {
            gear::metal(&painter, cx, at.panel, (0.05, -0.06));
        }
        if half {
            let grab = ui.interact(at.header, id.with("grab"), Sense::click_and_drag());
            if grab.dragged() {
                self.half.pull += grab.drag_delta().y;
            }
            if grab.drag_stopped() {
                let pull = std::mem::take(&mut self.half.pull);
                // From where the finger left it, not from where it was.
                let high = screen.height() * lerp(HALF..=1.0, self.half.tall) - pull;
                self.half.tall = ((high / screen.height() - HALF) / (1.0 - HALF)).clamp(-0.6, 1.0);
                if pull < -m.u(PULL) {
                    self.half.full = true;
                } else if pull > m.u(PULL) {
                    close |= !self.half.full;
                    self.half.full = false;
                }
                crate::haptics::play(ui.ctx(), crate::haptics::Kind::DragEnd);
            }
            if grab.clicked() {
                self.half.full = !self.half.full;
            }
            let grip = Rect::from_center_size(
                pos2(at.panel.center().x, at.panel.top() + m.u(0.26)),
                vec2(m.u(1.3), m.u(0.1)),
            );
            painter.rect_filled(grip, grip.height() / 2.0, gear::ink(cx, 0.4));
        }
        let key = Rect::from_center_size(at.close, vec2(m.u(1.2), m.u(1.1)));
        let response = focus::interact(ui, key.expand(m.u(0.2)), id.with("close"), Sense::click());
        gear::raised(&painter, cx, key, None);
        let icon = if half {
            IconId::ChevronDown
        } else {
            IconId::Close
        };
        draw_icon(&painter, key, icon, gear::ink(cx, 0.9), 0.65, m);
        if response.clicked() {
            crate::haptics::strong(ui.ctx());
            close = true;
        }
        // The title: what the pick is for, else the list's own name.
        let own = chrome.title.trim_start().split(" | ").next().unwrap_or("");
        let row = Rect::from_x_y_ranges(
            at.panel.left() + m.u(EDGE + 0.1)..=key.left() - m.u(0.3),
            key.y_range(),
        );
        let left = Align2::LEFT_CENTER;
        let (title, word) = match &self.purpose {
            Some((title, name, color)) => (title.as_str(), Some((name.as_str(), *color))),
            None => (own, None),
        };
        let title = title.to_uppercase();
        gear::label(&painter, cx, row, left, &title, 12, gear::ink(cx, 0.95));
        if let Some((name, color)) = word {
            let x = row.left() + gear::width(&painter, cx, &title, 12.0) + m.u(0.45);
            gear::label(&painter, cx, row.with_min_x(x), left, name, 10, color);
        }
        close
    }

    /// The rail along the panel's foot. Returns the button tapped, by its place in `chrome`.
    pub(super) fn foot(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        at: &Layout,
        chrome: &Chrome,
    ) -> Option<usize> {
        let m = cx.m;
        let keys = self.keys_of(chrome);
        if keys.is_empty() {
            return None;
        }
        let rail = Rect::from_min_max(
            pos2(
                at.panel.left() + m.u(EDGE),
                at.panel.bottom() - m.u(RAIL + 0.2),
            ),
            pos2(at.panel.right() - m.u(EDGE), at.panel.bottom() - m.u(0.2)),
        );
        let painter = ui.painter().clone();
        gear::glass(&painter, cx, rail, m.u(0.24));
        // The menu's key is as narrow as its icon.
        let weights: Vec<f32> = (keys.iter())
            .map(|&i| match chrome.buttons[i] {
                SideButton::Menu(_) => 0.6,
                SideButton::Plain(label, _) => 0.7 + 0.05 * label.len() as f32,
                _ => 1.0,
            })
            .collect();
        let mut tapped = None;
        for (&i, key) in keys.iter().zip(gear::key_rects(rail, &weights)) {
            let (label, on, enabled) = match chrome.buttons[i] {
                SideButton::Plain(label, enabled) => (label, false, enabled),
                SideButton::Toggle(label, on, enabled) => (label, on, enabled),
                SideButton::Menu(enabled) => ("options", false, enabled),
                SideButton::Search | SideButton::SearchLine => continue,
            };
            let id = chrome.id.with(label.to_lowercase());
            let response = focus::interact(ui, key, id, Sense::click());
            let face = key.shrink(m.u(0.07));
            if on || enabled && response.is_pointer_button_down_on() {
                gear::raised(&painter, cx, face, on.then_some(gear::light(cx)));
            }
            let ink = match (enabled, on) {
                (false, _) => gear::ink(cx, 0.9 * DISABLED_ALPHA),
                (true, false) => gear::ink(cx, 0.8),
                (true, true) => gear::key_ink(cx, Some(gear::light(cx)), 1.0),
            };
            if matches!(chrome.buttons[i], SideButton::Menu(_)) {
                draw_icon(&painter, face, IconId::Menu, ink, 0.6, m);
            } else {
                let room = face.shrink2(vec2(m.u(0.08), 0.0));
                let text = label.to_uppercase();
                gear::label(&painter, cx, room, Align2::CENTER_CENTER, &text, 9, ink);
            }
            if response.clicked() && enabled {
                crate::haptics::fine(ui.ctx());
                self.menu_at = Some(pos2(key.center().x, rail.top() - m.u(2.0)));
                tapped = Some(i);
            }
        }
        tapped
    }

    /// The key that leads one folder up, at the path line's left. Whether it was tapped.
    pub(super) fn up_key(&self, ui: &mut Ui, cx: &UiCtx, id: Id, line: Rect) -> bool {
        let m = cx.m;
        let key = Rect::from_center_size(
            pos2(line.left() + m.u(EDGE + 0.6), line.center().y),
            vec2(m.u(1.2), m.u(1.0)),
        );
        let back = ui.interact(key.expand(m.u(0.15)), id.with("back"), Sense::click());
        gear::raised(ui.painter(), cx, key, None);
        let ink = gear::ink(cx, 0.9);
        draw_icon(ui.painter(), key, IconId::ChevronLeft, ink, 0.65, m);
        if back.clicked() {
            crate::haptics::strong(ui.ctx());
        }
        back.clicked()
    }
}

/// What stands before a row's name, centred in the square `r`: a folder in `color`.
pub(super) fn folder(painter: &Painter, m: &Metrics, r: Rect, color: Color32) {
    let body = Rect::from_center_size(
        r.center() + vec2(0.0, m.u(0.05)),
        vec2(m.u(0.62), m.u(0.42)),
    );
    let tab = Rect::from_min_size(body.min - vec2(0.0, m.u(0.1)), vec2(m.u(0.28), m.u(0.1)));
    painter.rect_filled(tab, 0.0, color);
    painter.rect_filled(body, m.u(0.06), color);
}

/// The outline of the file at `path` in `r`, or a quiet line until it is known. Returns its length.
pub(super) fn wave(painter: &Painter, r: Rect, path: &Path, color: Color32) -> Option<f32> {
    let thumb = thumbs::get(painter.ctx(), path);
    let step = r.width() / thumbs::COLUMNS as f32;
    for i in 0..thumbs::COLUMNS {
        let peaks = (thumb.as_ref()).map_or([0.0; 2], |t| t.peaks[i].map(|p| f32::from(p) / 255.0));
        let x = r.left() + (i as f32 + 0.5) * step;
        let place = (r.center().y, 0.5 * r.height());
        gear::wave_bar(painter, (x, step), place, (-peaks[1], peaks[0]), color);
    }
    thumb.map(|t| t.seconds)
}

/// Where a drawer's front lies in its row's `rect`.
pub(super) fn drawer_rect<T>(rect: Rect, kind: &super::RowKind<T>, m: &Metrics) -> Rect {
    let (edge, gap) = (m.u(EDGE), m.u(0.2));
    let super::RowKind::Drawer(_, place) = kind else {
        return rect.shrink2(vec2(edge, 0.0));
    };
    let w = (rect.width() - 2.0 * edge - 2.0 * gap) / 3.0;
    let x = rect.left() + edge + f32::from(*place) * (w + gap);
    Rect::from_min_size(pos2(x, rect.top()), vec2(w, rect.height() - gap))
}

/// A star of the radius `r` round `at`: a favourite's.
pub(super) fn star(painter: &Painter, at: eframe::egui::Pos2, r: f32) {
    let mut mesh = eframe::egui::Mesh::default();
    mesh.colored_vertex(at, STAR);
    for k in 0..10 {
        let a = k as f32 * std::f32::consts::PI / 5.0 - std::f32::consts::FRAC_PI_2;
        let r = if k % 2 == 0 { r } else { 0.45 * r };
        mesh.colored_vertex(at + r * vec2(a.cos(), a.sin()), STAR);
    }
    for k in 0..10 {
        mesh.add_triangle(0, 1 + k, 1 + (k + 1) % 10);
    }
    painter.add(mesh);
}

/// The slot a finger pulls a drawer by, with the light on its lower lip.
fn pull(painter: &Painter, cx: &UiCtx, at: Rect) {
    let round = at.height() / 2.0;
    gear::glass(painter, cx, at, round);
    let lip = Rect::from_min_size(
        pos2(at.left() + round, at.bottom()),
        vec2(at.width() - 2.0 * round, cx.m.t() * 0.6),
    );
    painter.rect_filled(lip, 0.0, Color32::from_white_alpha(46));
}

/// The plate of the player with the keys under it, before the list: round upper corners and the light on their edge.
pub(super) fn plate(painter: &Painter, cx: &UiCtx, r: Rect) {
    let m = cx.m;
    let round = m.u(0.4);
    // Its edge, then its face, the lower corners outside the panel.
    let cut = painter.with_clip_rect(painter.clip_rect().intersect(r));
    let whole = r.with_max_y(r.bottom() + 2.0 * round);
    cut.rect_filled(whole, round, gear::shade(cx, -0.6));
    let face = Rect::from_min_max(r.min + vec2(0.0, 0.8 * m.t()), whole.max);
    gear::slab(
        &cut,
        face,
        round,
        gear::shade(cx, 0.1),
        gear::shade(cx, -0.04),
    );
    let x = eframe::egui::Rangef::new(face.left() + round, face.right() - round);
    gear::sheen(&cut, x, face.top(), m.t() * 0.6, 84);
}

/// The soft shadow the player's `plate` throws on the list that goes under it: short and faint, as a plate this close has.
pub(super) fn shadow(painter: &Painter, cx: &UiCtx, plate: Rect) {
    let (y, reach) = (plate.top(), cx.m.u(0.28));
    let mut mesh = eframe::egui::Mesh::default();
    for (y, alpha) in [(y - reach, 0), (y, 58)] {
        mesh.colored_vertex(pos2(plate.left(), y), Color32::from_black_alpha(alpha));
        mesh.colored_vertex(pos2(plate.right(), y), Color32::from_black_alpha(alpha));
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 3, 2);
    painter.add(mesh);
}

/// A big drawer: its name, how much is in it, and the slot a finger pulls it by.
pub(super) fn drawer(painter: &Painter, cx: &UiCtx, r: Rect, tile: &Tile) {
    let m = cx.m;
    let face = if tile.down { r.shrink(m.u(0.05)) } else { r };
    gear::front(painter, cx, face, m.u(0.18));
    if tile.down {
        painter.rect_filled(face, m.u(0.18), gear::ink(cx, 0.06));
    }
    let line = |y: f32, h: f32| {
        let at = pos2(r.center().x, r.top() + y * r.height());
        Rect::from_center_size(at, vec2(r.width() - m.u(0.5), m.u(h)))
    };
    let mid = Align2::CENTER_CENTER;
    let ink = gear::ink(cx, 0.95);
    gear::label(painter, cx, line(0.34, 0.9), mid, tile.name, 11, ink);
    if let Some(sub) = tile.sub {
        gear::label(
            painter,
            cx,
            line(0.51, 0.6),
            mid,
            sub,
            7,
            gear::ink(cx, 0.55),
        );
    }
    let at = pos2(r.center().x, r.top() + 0.8 * r.height());
    let slot = Rect::from_center_size(at, vec2((0.43 * r.width()).min(m.u(3.0)), m.u(0.32)));
    pull(painter, cx, slot);
}

/// A row of the cabinet, its first and last (`ends`) with the cabinet's round corners: a name, how much is behind it, a
/// favourite's star, and the chevron.
pub(super) fn shelf(
    painter: &Painter,
    cx: &UiCtx,
    r: Rect,
    tile: &Tile,
    starred: bool,
    (first, last): (bool, bool),
) {
    let m = cx.m;
    // Each is cut from the cabinet's whole front: the corners that are not its own lie outside the clip.
    let cut = painter.with_clip_rect(painter.clip_rect().intersect(Rect::from_min_max(
        pos2(
            r.left() - m.u(0.2),
            r.top() - if first { m.u(0.2) } else { 0.0 },
        ),
        pos2(
            r.right() + m.u(0.2),
            r.bottom() + if last { m.u(0.2) } else { 0.0 },
        ),
    )));
    let round = m.u(0.2);
    let whole = Rect::from_min_max(
        pos2(r.left(), r.top() - if first { 0.0 } else { 2.0 * round }),
        pos2(r.right(), r.bottom() + if last { 0.0 } else { 2.0 * round }),
    );
    gear::front(&cut, cx, whole, round);
    if !first {
        gear::joint(painter, cx, r.x_range(), r.top());
    }
    if tile.down {
        painter.rect_filled(r, 0.0, gear::ink(cx, 0.06));
    }
    let y = r.center().y;
    let seat = Rect::from_center_size(pos2(r.right() - m.u(0.65), y), Vec2::splat(m.u(0.9)));
    let quiet = gear::ink(cx, 0.6);
    draw_icon(painter, seat, IconId::ChevronRight, quiet, 0.65, m);
    // The star keeps its place, so that the numbers stand under each other.
    let at = pos2(r.right() - m.u(2.75), y);
    if starred {
        star(painter, at, m.u(0.3));
    }
    let room = Rect::from_x_y_ranges(r.left() + m.u(0.5)..=at.x - m.u(0.6), r.y_range());
    let name = gear::width(painter, cx, tile.name, 11.0).min(room.width());
    let ink = gear::ink(cx, 0.95);
    gear::label(painter, cx, room, Align2::LEFT_CENTER, tile.name, 11, ink);
    if let Some(sub) = tile.sub {
        let rest = room.with_min_x(room.left() + name + m.u(0.4));
        // A word that has no room for itself stays away rather than run together with the name.
        if rest.width() > gear::width(painter, cx, sub, 7.0) {
            let ink = gear::ink(cx, 0.55);
            gear::label(painter, cx, rest, Align2::RIGHT_CENTER, sub, 7, ink);
        }
    }
}

/// What a tile shows.
pub(super) struct Tile<'a> {
    pub name: &'a str,
    pub sub: Option<&'a str>,
    pub count: Option<&'a str>,
    pub folder: bool,
    pub color: Color32,
    pub down: bool,
}

/// A tile of a start page: a raised key with its light.
pub(super) fn tile(painter: &Painter, cx: &UiCtx, r: Rect, tile: &Tile) {
    let m = cx.m;
    gear::raised(painter, cx, r, None);
    if tile.down {
        painter.rect_filled(r, m.u(0.18), tile.color.gamma_multiply(0.16));
    }
    let left = Align2::LEFT_CENTER;
    let mut room = r.shrink2(vec2(m.u(0.4), m.u(0.25)));
    if tile.folder {
        let seat = Rect::from_center_size(
            pos2(room.left() + m.u(0.35), room.center().y),
            Vec2::splat(m.u(0.9)),
        );
        folder(painter, m, seat, tile.color);
        room.min.x = seat.right() + m.u(0.25);
    } else {
        let bar = Rect::from_min_size(room.min, vec2(m.u(0.12), room.height()));
        gear::glow(painter, bar, m.u(0.06), m.u(0.14), tile.color);
        painter.rect_filled(bar, m.u(0.06), tile.color);
        room.min.x = bar.right() + m.u(0.3);
    }
    if let Some(count) = tile.count {
        let at = room.with_min_x(room.right() - m.u(0.8));
        let ink = gear::ink(cx, 0.45);
        gear::label(painter, cx, at, Align2::RIGHT_CENTER, count, 8, ink);
        room.max.x = at.left();
    }
    match tile.sub.filter(|s| !s.is_empty()) {
        Some(sub) => {
            let (up, low) = room.split_top_bottom_at_fraction(0.55);
            gear::label(painter, cx, up, left, tile.name, 10, gear::ink(cx, 0.95));
            super::truncated(
                painter,
                low,
                left,
                sub,
                m.font_id_pt(7.0),
                gear::ink(cx, 0.5),
                0,
            );
        }
        None => gear::label(painter, cx, room, left, tile.name, 10, gear::ink(cx, 0.95)),
    }
}
