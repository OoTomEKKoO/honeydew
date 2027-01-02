//! The sheet that comes up from the bottom of the window (owner's design), and what the
//! app's menus show on it: a track's actions as keys with icons ([`actions`]), a list in columns, a long one with a
//! search field ([`list`]), and a question over its big answer keys ([`question`]).
//!
//! All of them take the items of [`popup`]: [`popup::show`] sends every menu here by itself ([`Kind::of`]), so that every menu of the app looks and behaves the same.

use eframe::egui::{
    self, Align2, Area, Color32, Context, CornerRadius, Id, LayerId, Order, Rect, ScrollArea,
    Sense, Stroke, StrokeKind, TextEdit, Ui, pos2, scroll_area::ScrollBarVisibility, vec2,
};

use crate::icons::{IconId, draw_icon};
use crate::metrics::Metrics;
use crate::ui::popup::{self, NOTE, PopupItem, PopupResult};
use crate::ui::widgets::gear;
use crate::ui::{UiCtx, anim, focus};

/// Lanes and what goes in and out of them.
const LANES: crate::theme::Tint = crate::theme::Tint::Sky;
/// Deletes.
pub(crate) const DANGER: Color32 = Color32::from_rgb(0xd4, 0x62, 0x5a);

/// Measures in U: the edge at the sides and the bottom, the head with its grip, the gap between keys, a heading, an
/// action's key, a list's row, an answer's key, a line of a question, and the widest sheet.
pub(crate) const EDGE: f32 = 0.45;
pub(crate) const HEAD: f32 = 1.75;
const TITLE: f32 = 0.85;
const KEY: f32 = 1.95;
const ROW: f32 = 1.4;
/// How high an item with a picture is.
const PICTURED_ROW: f32 = 2.25;
pub(crate) const ANSWER: f32 = 1.8;
pub(crate) const WIDEST: f32 = 24.0;
/// The most of the window a sheet takes; past that its rows scroll.
const TALLEST: f32 = 0.86;
/// How long it takes to slide in, in seconds, and how far a pull on its head closes it, in U.
const RISE_S: f32 = 0.26;
const PULL: f32 = 1.5;
/// A list this long can be searched.
const SEARCHED: usize = 25;

/// Whether menus have the app's look: always, but for the tests that still measure the classic grid (`classic_test`).
pub(crate) fn styled(cx: &UiCtx) -> bool {
    housed(cx.theme)
}

/// [`styled`] by the theme alone.
pub(crate) fn housed(theme: &crate::theme::Theme) -> bool {
    #[cfg(test)]
    if !theme.options.roomy_menus && classic_test() {
        return false;
    }
    let _ = theme;
    true
}

/// Whether the running test still measures the classic layout, which the app no longer has: `classic_tests.txt` names
/// them. The list only ever gets shorter; when it is empty, the classic layout goes. A test finds itself by its
/// thread's name (`HONEYDEW_NO_CLASSIC` ignores the list: `tools/fork/classic-tests.sh`), so the tests need two threads or more (with one, the harness may run them all on its own).
#[cfg(test)]
fn classic_test() -> bool {
    use std::collections::HashSet;
    static LIST: std::sync::LazyLock<HashSet<&str>> =
        std::sync::LazyLock::new(|| include_str!("classic_tests.txt").lines().collect());
    std::thread_local! {
        static CLASSIC: bool = {
            let thread = std::thread::current();
            let name = thread.name().unwrap_or_default();
            assert!(name != "main", "run the tests with --test-threads=2 or more");
            std::env::var_os("HONEYDEW_NO_CLASSIC").is_none() && LIST.contains(name)
        };
    }
    CLASSIC.with(|classic| *classic)
}

/// What a menu of the app is: every one is a sheet from below (owner, 25.12.: like the sound browser).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    List,
    Question,
}

impl Kind {
    pub(crate) fn of<T>(items: &[PopupItem<T>]) -> Self {
        let heads = items.iter().filter(|i| i.is_header() && !i.is_note());
        let choices = items.iter().filter(|i| !i.is_header()).count();
        let asks = items.first().is_some_and(|i| {
            i.is_header() && !i.section && (i.label.ends_with('?') || i.label.chars().count() > 24)
        });
        if asks && heads.count() == 1 && (1..=3).contains(&choices) {
            Self::Question
        } else {
            Self::List
        }
    }
}

/// What a sheet's head says.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Head<'a> {
    pub title: &'a str,
    pub word: &'a str,
    /// A band of this colour stands before the title (a track's).
    pub color: Option<Color32>,
}

/// The sheet `id`, `body_h` points tall under its head (less where the window is low, which `body` learns from its
/// rect): the dim, the slide, the head with the grip that closes it when pulled down, and the key that closes it.
/// `body` draws in the rect it is given and says whether the sheet closes. Returns that, or that it was closed.
pub(crate) fn show(
    ctx: &Context,
    id: Id,
    cx: &UiCtx,
    head: Head,
    body_h: f32,
    body: impl FnOnce(&mut Ui, Rect) -> bool,
) -> bool {
    stand(ctx, None, id, cx, (head, None, true), body_h, body)
}

/// [`show`] as a plate of the housing's metal: it comes up from behind the transport (`bottom`), and the song over it
/// stays as bright as it is.
pub(crate) fn plate(
    ctx: &Context,
    id: Id,
    cx: &UiCtx,
    (head, bottom): (Head, f32),
    body_h: f32,
    body: impl FnOnce(&mut Ui, Rect) -> bool,
) -> bool {
    stand(ctx, None, id, cx, (head, Some(bottom), true), body_h, body)
}

/// [`plate`] that the rest of the app goes on around (owner, 28.12.): a tap beside it is for what it hits, and the plate
/// stays until its X or a pull closes it. It is drawn into `host`, where the host's own order has it: a part of the rack,
/// under all that comes before that one (owner, 29.12.). [`top_id`] has where its top is.
pub(crate) fn beside(
    ctx: &Context,
    host: &mut Ui,
    id: Id,
    cx: &UiCtx,
    (head, bottom): (Head, f32),
    body_h: f32,
    body: impl FnOnce(&mut Ui, Rect) -> bool,
) -> bool {
    stand(
        ctx,
        Some(host),
        id,
        cx,
        (head, Some(bottom), false),
        body_h,
        body,
    )
}

/// Where [`beside`] writes the y of its plate's top.
pub(crate) fn top_id(id: Id) -> Id {
    id.with("top")
}

/// Where the app writes how often the user went to another view.
pub(crate) fn moves_id() -> Id {
    Id::new("moves between views")
}

fn stand(
    ctx: &Context,
    host: Option<&mut Ui>,
    id: Id,
    cx: &UiCtx,
    (head, bottom, alone): (Head, Option<f32>, bool),
    body_h: f32,
    body: impl FnOnce(&mut Ui, Rect) -> bool,
) -> bool {
    let m = cx.m;
    let mut screen = ctx.content_rect();
    screen.max.y = bottom.unwrap_or(screen.max.y);
    // One that has the screen to itself belongs to the view it was opened in, and goes with it. One beside the others
    // stays (owner, 29.12.: nothing closes by itself).
    let (opened, now) = (
        id.with("moves"),
        ctx.data(|d| d.get_temp::<u64>(moves_id())),
    );
    if popup::just_opened(ctx, id) {
        ctx.data_mut(|d| d.insert_temp(opened, now));
    }
    let left = alone && ctx.data(|d| d.get_temp::<Option<u64>>(opened)) != Some(now);
    let backdrop = alone.then(|| popup::backdrop(ctx, id));
    let beside = backdrop
        .as_ref()
        .is_some_and(|b| b.clicked() || b.secondary_clicked() || b.middle_clicked());
    // A part of another panel leaves the back key to that one.
    let mut close = left || host.is_none() && crate::ui::close_pressed(ctx) || beside;
    let head_h = match head.title {
        "" => 0.7,
        _ => HEAD,
    };
    let height = (m.u(head_h + EDGE) + body_h).min(TALLEST * screen.height());
    let width = screen.width().min(m.u(WIDEST));
    let rise = (anim::elapsed(ctx, id) / RISE_S).min(1.0);
    if rise < 1.0 {
        ctx.request_repaint();
    }
    // Quick at first, then it comes to rest softly.
    let rise = 1.0 - (1.0 - rise).powi(4);
    let pulled = id.with("pull");
    let pull = ctx.data(|d| d.get_temp::<f32>(pulled)).unwrap_or(0.0);
    let rect = Rect::from_min_size(
        pos2(
            screen.center().x - width / 2.0,
            screen.bottom() - height * rise + pull,
        ),
        vec2(width, height),
    );
    let ink = cx.theme.colors.background.to_color32();
    let dim = anim::dim(ink, anim::DIM_ALPHA * rise);
    let dim = if bottom.is_some() {
        Color32::TRANSPARENT
    } else {
        dim
    };
    let layer = LayerId::new(Order::Foreground, id);
    if host.is_none() {
        ctx.layer_painter(layer).rect_filled(screen, 0.0, dim);
    }
    // However far a hand pulled it, it goes away behind what it stands on.
    let seen = rect.with_max_y(rect.bottom().min(screen.bottom()));
    let fill = |ui: &mut Ui| {
        // The sheet swallows what misses its keys.
        ui.allocate_exact_size(rect.size(), Sense::hover());
        ui.interact(rect, id.with("sheet"), Sense::click_and_drag());
        if bottom.is_some() {
            ui.set_clip_rect(ui.clip_rect().intersect(screen));
        }
        let painter = ui.painter().clone();
        // One that stands on the housing goes on behind it: no round corners at its foot, through which one sees what it
        // covers.
        let foot = if bottom.is_some() { m.u(0.6) } else { 0.0 };
        metal_face(&painter, cx, rect.with_max_y(rect.bottom() + foot));
        let top = rect.with_max_y(rect.top() + m.u(head_h));
        let grab = ui.interact(top, id.with("head"), Sense::click_and_drag());
        if grab.dragged() {
            let to = (pull + grab.drag_delta().y).max(0.0);
            ui.data_mut(|d| d.insert_temp(pulled, to));
        }
        if grab.drag_stopped() {
            close |= pull > m.u(PULL);
            ui.data_mut(|d| d.remove::<f32>(pulled));
        }
        grip(&painter, cx, rect);
        if !head.title.is_empty() {
            close |= title(ui, cx, id, top, head);
        }
        let room = Rect::from_min_max(
            pos2(rect.left() + m.u(EDGE), top.bottom()),
            pos2(rect.right() - m.u(EDGE), rect.bottom() - m.u(EDGE)),
        );
        close |= body(ui, room);
    };
    match host {
        Some(host) => {
            ctx.data_mut(|d| d.insert_temp(top_id(id), rect.top()));
            let inner = egui::UiBuilder::new().id(id).max_rect(rect);
            fill(&mut host.new_child(inner));
        }
        None => {
            crate::ui::leaving::shown(ctx, layer, seen, dim, 1);
            Area::new(id)
                .order(Order::Foreground)
                .fixed_pos(rect.min)
                .constrain(false)
                .fade_in(false)
                .show(ctx, fill);
            popup::raise(ctx, id, backdrop.map_or(layer, |b| b.layer_id));
        }
    }
    if close {
        ctx.data_mut(|d| {
            d.remove::<f32>(pulled);
            d.remove::<String>(id.with("query"));
        });
        ctx.request_repaint();
    }
    close
}

/// The plate of the housing's metal, round at its top, with the light on its edge and its shadow on what is behind.
pub(crate) fn metal_face(painter: &egui::Painter, cx: &UiCtx, rect: Rect) {
    let m = cx.m;
    let round = m.u(0.5);
    for k in 1..=4 {
        let up = rect.with_min_y(rect.top() - m.u(0.05) * k as f32);
        painter.rect_filled(up, round, Color32::from_black_alpha(26));
    }
    face(painter, cx, rect);
    gear::metal_round(
        painter,
        cx,
        rect.shrink2(vec2(m.t(), 0.0)),
        round,
        (0.03, -0.06),
    );
    let x = egui::Rangef::new(rect.left() + round, rect.right() - round);
    gear::sheen(painter, x, rect.top(), m.t() * 0.7, 96);
}

/// The dark slot in the middle of a sheet's upper rim, by which it is pulled shut: a groove in the metal, as on the
/// housing's rim.
pub(crate) fn grip(painter: &egui::Painter, cx: &UiCtx, sheet: Rect) {
    let m = cx.m;
    let grip = Rect::from_center_size(
        pos2(sheet.center().x, sheet.top() + m.u(0.26)),
        vec2(m.u(1.3), m.u(0.1)),
    );
    painter.rect_filled(grip, grip.height() / 2.0, gear::shade(cx, -0.55));
    let lit = grip.x_range().shrink(m.u(0.05));
    let shine = Stroke::new(m.t() * 0.35, Color32::from_white_alpha(40));
    painter.hline(lit, grip.bottom() + m.t() * 0.5, shine);
}

/// The sheet's plate, round at its top.
pub(crate) fn face(painter: &egui::Painter, cx: &UiCtx, rect: Rect) {
    let m = cx.m;
    let round = m.u(0.55) as u8;
    let radius = CornerRadius {
        nw: round,
        ne: round,
        sw: 0,
        se: 0,
    };
    painter.rect_filled(rect, radius, gear::shade(cx, 0.03));
    let line = Stroke::new(m.t() * 0.5, gear::ink(cx, 0.16));
    painter.rect_stroke(rect, radius, line, StrokeKind::Inside);
}

/// The head's title, its word under it and the key that closes the sheet; whether that was tapped.
pub(crate) fn title(ui: &mut Ui, cx: &UiCtx, id: Id, top: Rect, head: Head) -> bool {
    let m = cx.m;
    let painter = ui.painter().clone();
    let mut text = top
        .with_min_y(top.top() + m.u(0.45))
        .with_max_y(top.bottom() - m.u(0.1))
        .shrink2(vec2(m.u(EDGE), 0.0));
    let key = Rect::from_min_max(pos2(text.right() - m.u(1.15), text.top()), text.max);
    let key = Rect::from_center_size(key.center(), vec2(m.u(1.15), m.u(1.0)));
    let response = focus::interact(ui, key.expand(m.u(0.2)), id.with("close"), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Close"));
    crate::haptics::pressed(ui.ctx(), &response, crate::haptics::Kind::Detent);
    gear::glass(&painter, cx, key, m.u(0.2));
    gear::key_face(ui, cx, &response, key, (false, gear::ink(cx, 1.0)));
    let ink = gear::ink(cx, 0.9);
    draw_icon(&painter, key, IconId::ChevronDown, ink, 0.75, m);
    text.max.x = key.left() - m.u(0.3);
    if let Some(color) = head.color {
        let bar = Rect::from_min_max(
            pos2(text.left(), text.top() + m.u(0.1)),
            pos2(text.left() + m.u(0.1), text.bottom() - m.u(0.1)),
        );
        painter.rect_filled(bar, bar.width() / 2.0, color);
        text.min.x = bar.right() + m.u(0.25);
    }
    let left = Align2::LEFT_CENTER;
    if head.word.is_empty() {
        gear::label(
            &painter,
            cx,
            text,
            left,
            head.title,
            12,
            gear::ink(cx, 0.95),
        );
    } else {
        let (up, low) = text.split_top_bottom_at_fraction(0.6);
        gear::label(&painter, cx, up, left, head.title, 12, gear::ink(cx, 0.95));
        gear::label(&painter, cx, low, left, head.word, 8, gear::ink(cx, 0.55));
    }
    response.clicked()
}

/// `items` in reading order: a column after the other.
fn in_order<T>(items: &[PopupItem<T>]) -> Vec<&PopupItem<T>> {
    let mut order: Vec<_> = items.iter().collect();
    order.sort_by_key(|i| (i.col, i.row));
    order
}

/// Where the items of a sheet `width` points wide lie, from its body's top: a heading or a note across it, the others in
/// `columns` cells of `cell_h`. Also the whole height.
fn flow<T>(
    items: &[&PopupItem<T>],
    width: f32,
    columns: usize,
    cell_h: f32,
    gap: f32,
    m: &Metrics,
) -> (Vec<Rect>, f32) {
    let w = (width - gap * (columns - 1) as f32) / columns as f32;
    let (mut y, mut col) = (0.0, 0);
    let mut cells = Vec::new();
    for item in items {
        if item.is_header() {
            if col > 0 {
                (y, col) = (y + cell_h + gap, 0);
            }
            cells.push(Rect::from_min_size(pos2(0.0, y), vec2(width, m.u(TITLE))));
            y += m.u(TITLE);
            continue;
        }
        cells.push(Rect::from_min_size(
            pos2(col as f32 * (w + gap), y),
            vec2(w, cell_h),
        ));
        col += 1;
        if col == columns {
            (y, col) = (y + cell_h + gap, 0);
        }
    }
    if col > 0 {
        y += cell_h + gap;
    }
    (cells, y)
}

/// The troughs the keys of a sheet lie in, and the places in them without a key ([`troughs`]).
type Sunk = (Vec<Rect>, Vec<Rect>);

/// The rows of `items` at `cells` in `room`, which scrolls them where they are taller: `paint` draws each one that is no
/// heading. Returns the item picked.
fn rows<T: Copy>(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    room: Rect,
    items: &[&PopupItem<T>],
    ((cells, height), sunk): ((Vec<Rect>, f32), Option<&Sunk>),
    paint: impl Fn(&Ui, Rect, &PopupItem<T>, bool),
) -> PopupResult<T> {
    let m = cx.m;
    let mut result = PopupResult {
        selected: None,
        close: false,
    };
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(room));
    // The troughs reach a little past the keys, and never past what the sheet goes down behind (owner, 2.1.).
    let clip = room.expand2(vec2(m.u(SEAT), 0.0)).intersect(ui.clip_rect());
    let mut area = ScrollArea::vertical()
        .id_salt(id.with("rows"))
        .max_height(room.height())
        .min_scrolled_height(room.height())
        .scroll_bar_visibility(ScrollBarVisibility::AlwaysHidden);
    // It opens at the item it stands for.
    let current = items.iter().position(|i| i.current);
    if let Some(i) = current.filter(|_| popup::just_opened(ui.ctx(), id)) {
        let to = cells[i].center().y - room.height() / 2.0;
        area = area.vertical_scroll_offset(to.clamp(0.0, (height - room.height()).max(0.0)));
    }
    area.show(&mut child, |ui| {
        let (all, _) = ui.allocate_exact_size(vec2(room.width(), height), Sense::hover());
        if let Some((troughs, free)) = sunk {
            ui.set_clip_rect(clip);
            for r in troughs {
                gear::glass(ui.painter(), cx, r.translate(all.min.to_vec2()), m.u(0.24));
            }
            // A place without a key is closed by a blank plate.
            for r in free {
                gear::seated(ui.painter(), cx, r.translate(all.min.to_vec2()), false);
            }
        }
        for (item, cell) in items.iter().zip(&cells) {
            let cell = cell.translate(all.min.to_vec2());
            if !ui.is_rect_visible(cell) {
                continue;
            }
            let Some(value) = item.id else {
                let text = item.label.trim_start_matches(NOTE).trim_end_matches(':');
                let (text, pts) = match item.is_note() {
                    true => (text.to_owned(), 7),
                    false => (text.to_uppercase(), 8),
                };
                let ink = gear::ink(cx, 0.55);
                let left = Align2::LEFT_CENTER;
                gear::label(ui.painter(), cx, cell, left, &text, pts, ink);
                continue;
            };
            let sense = match item.disabled {
                true => Sense::hover(),
                false => Sense::click(),
            };
            let response = focus::interact(ui, cell, id.with((item.col, item.row)), sense);
            response.widget_info(|| {
                egui::WidgetInfo::labeled(egui::WidgetType::Button, !item.disabled, &item.label)
            });
            crate::haptics::pressed(ui.ctx(), &response, crate::haptics::Kind::Detent);
            paint(ui, cell, item, response.is_pointer_button_down_on());
            if response.clicked() {
                result.selected = Some(value);
                result.close |= !item.keep_open;
            }
        }
    });
    // More rows below: they fade out toward the sheet's edge.
    if height > room.height() + 1.0 {
        let fade = room.with_min_y(room.bottom() - m.u(0.7));
        let to = gear::shade(cx, 0.03);
        crate::ui::buttons::gradient(ui.painter(), fade, to.gamma_multiply(0.0), to);
    }
    result
}

/// A long menu in columns, as many as its longest label leaves room for; `head` names it. From [`SEARCHED`] items on a
/// field searches them.
pub(crate) fn list<T: Copy>(
    ctx: &Context,
    id: Id,
    items: &[PopupItem<T>],
    head: Head,
    cx: &UiCtx,
) -> PopupResult<T> {
    let m = cx.m;
    let mut order = in_order(items);
    // A menu that begins with its own name has it in the head.
    let own = order.first().filter(|i| i.is_header() && !i.is_note());
    let name = own.map_or(String::new(), |i| i.label.trim_end_matches(':').to_owned());
    let mut head = head;
    if head.title.is_empty() && !name.is_empty() {
        head.title = &name;
        order.remove(0);
    }
    let picks = order.iter().filter(|i| !i.is_header()).count();
    let query_id = id.with("query");
    let mut query = ctx
        .data(|d| d.get_temp::<String>(query_id))
        .unwrap_or_default();
    if !query.is_empty() {
        let find = query.to_lowercase();
        order.retain(|i| !i.is_header() && i.label.to_lowercase().contains(&find));
    }
    let screen = ctx.content_rect();
    let width = screen.width().min(m.u(WIDEST)) - 2.0 * m.u(EDGE);
    let font = m.font_id_pt(10.0);
    let widest = ctx.fonts_mut(|f| {
        let labels = items.iter().filter(|i| !i.is_header());
        let widths: Vec<f32> = labels
            .map(|i| {
                let laid =
                    f.layout_no_wrap(i.label.to_string(), font.clone(), Color32::PLACEHOLDER);
                laid.size().x
            })
            .collect();
        // One long name (a file's) does not make a list of one column; a list of long ones shows them whole.
        let third = width / 3.0 - m.u(0.9 + SEAM);
        let long = widths.iter().filter(|w| **w > third).count();
        let all = widths.iter().copied().fold(0.0f32, f32::max);
        match 2 * long < widths.len() {
            true => all.min(third),
            false => all,
        }
    });
    let columns = ((width + m.u(SEAM)) / (widest + m.u(0.9 + SEAM))).floor();
    // Items with pictures lie two beside each other, a little higher: room for the picture, and for what they say.
    let pictured = items.iter().any(|i| i.picture.is_some());
    let columns = (columns as usize).clamp(1, if pictured { 2 } else { 4 });
    let columns = columns.min(picks.max(1));
    let row = m.u(if pictured { PICTURED_ROW } else { ROW });
    let laid = seated(&order, flow(&order, width, columns, row, m.u(SEAM), m), m);
    let sunk = troughs(&order, &laid.0, (width, columns), m);
    let field_h = if picks >= SEARCHED { m.u(1.75) } else { 0.0 };
    // While it is searched the sheet keeps its height.
    let height_id = id.with("height");
    let height = match query.is_empty() {
        true => laid.1,
        false => ctx.data(|d| d.get_temp(height_id)).unwrap_or(laid.1),
    };
    ctx.data_mut(|d| d.insert_temp(height_id, height));
    let mut result = PopupResult {
        selected: None,
        close: false,
    };
    result.close = show(ctx, id, cx, head, field_h + height, |ui, room| {
        let mut room = room;
        if field_h > 0.0 {
            let field = room.with_max_y(room.top() + m.u(1.5));
            room.min.y += field_h;
            if search_field(ui, cx, id.with("search"), field, &mut query, "Search") {
                ui.data_mut(|d| d.insert_temp(query_id, query.clone()));
                ui.ctx().request_repaint();
            }
        }
        let done = rows(
            ui,
            cx,
            id,
            room,
            &order,
            (laid, Some(&sunk)),
            |ui, cell, item, down| {
                entry(ui, cx, cell, item, down);
            },
        );
        result.selected = done.selected;
        done.close
    });
    result
}

/// One item of a list: a cap of metal in the list's trough, lit and with a lamp while it is the one the menu stands for.
fn entry<T>(ui: &Ui, cx: &UiCtx, cell: Rect, item: &PopupItem<T>, down: bool) {
    let m = cx.m;
    let mut painter = ui.painter().clone();
    let lit = (item.current && !down).then_some(gear::light(cx));
    match lit {
        Some(_) => gear::raised(&painter, cx, cell, lit),
        None => gear::seated(&painter, cx, cell, down),
    }
    if item.disabled {
        painter.multiply_opacity(0.35);
    }
    let ink = match item.red() && !item.disabled {
        true => DANGER,
        false => gear::key_ink(cx, lit, 0.95),
    };
    let mut text = cell.shrink2(vec2(m.u(0.35), m.u(0.1)));
    if item.current {
        let at = pos2(cell.left() + m.u(0.36), cell.center().y);
        gear::lamp(&painter, cx, at, true, gear::light(cx));
        text = text.shrink2(vec2(m.u(0.25), 0.0));
    }
    if item.dot {
        let at = pos2(text.right() - m.u(0.08), text.center().y);
        painter.circle_filled(at, m.u(0.1), gear::light(cx));
        text.max.x -= m.u(0.3);
    }
    let Some((picture, tint)) = &item.picture else {
        let at = Align2::CENTER_CENTER;
        gear::label(&painter, cx, text, at, &item.label, 10, ink);
        return;
    };
    // The picture in a window of its own at the right, the name and what it says beside it.
    let glass = cell.shrink(m.u(0.2));
    let glass = glass.with_min_x(glass.right() - 0.42 * cell.width());
    gear::trough(&painter, cx, glass);
    let inner = glass.shrink2(vec2(m.u(0.25), m.u(0.2)));
    crate::ui::widgets::picture::paint(&painter, cx, inner, picture, *tint);
    text.max.x = glass.left() - m.u(0.15);
    let left = Align2::LEFT_CENTER;
    if item.says.is_empty() {
        gear::label(&painter, cx, text, left, &item.label, 10, ink);
        return;
    }
    let (up, low) = text.split_top_bottom_at_fraction(0.56);
    gear::label(&painter, cx, up, left, &item.label, 10, ink);
    let quiet = ink.gamma_multiply(0.62);
    gear::label(&painter, cx, low, left, item.says, 7, quiet);
}

/// A search field in the look of the sheets: a window with a glass, `hint` while it is empty and a cross that empties it.
/// Whether `query` changed.
pub(crate) fn search_field(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    query: &mut String,
    hint: &str,
) -> bool {
    let m = cx.m;
    gear::glass(ui.painter(), cx, rect, m.u(0.28));
    let glass = Rect::from_min_size(rect.min, vec2(rect.height(), rect.height()));
    let quiet = gear::ink(cx, 0.55);
    draw_icon(ui.painter(), glass, IconId::Search, quiet, 0.6, m);
    let cross = Rect::from_min_max(pos2(rect.right() - rect.height(), rect.top()), rect.max);
    let mut text = rect.with_min_x(glass.right());
    let mut changed = false;
    if !query.is_empty() {
        text.max.x = cross.left();
        let clear = ui.interact(cross, id.with("clear"), Sense::click());
        draw_icon(ui.painter(), cross, IconId::Close, quiet, 0.5, m);
        if clear.clicked() {
            query.clear();
            changed = true;
        }
    }
    let before = query.clone();
    let edit = TextEdit::singleline(query)
        .id(id)
        .frame(false)
        .margin(egui::Margin::ZERO)
        .font(m.font_id_pt(10.0))
        .text_color(gear::ink(cx, 0.95))
        .vertical_align(egui::Align::Center)
        .hint_text(egui::RichText::new(hint).color(quiet));
    let mut response = ui.put(text, edit);
    // The phone's own keyboard types into it in place.
    crate::android_text::edit(&mut response, query, 64);
    changed | (*query != before)
}

/// The caps of a group of keys stand this far apart, and from the edge of their trough, in U.
const SEAM: f32 = 0.08;
const SEAT: f32 = 0.13;

/// `laid` with room for the edge of the last trough under it, and of the first one over it where no heading stands there.
fn seated<T>(
    items: &[&PopupItem<T>],
    (mut cells, height): (Vec<Rect>, f32),
    m: &Metrics,
) -> (Vec<Rect>, f32) {
    let over = match items.first() {
        Some(first) if !first.is_header() => m.u(SEAT),
        _ => 0.0,
    };
    for cell in &mut cells {
        *cell = cell.translate(vec2(0.0, over));
    }
    (cells, over + height + m.u(SEAT))
}

/// The troughs of the groups in `cells` (a heading's cell is none), and the places in them without a key.
fn troughs<T>(
    items: &[&PopupItem<T>],
    cells: &[Rect],
    (width, columns): (f32, usize),
    m: &Metrics,
) -> Sunk {
    let (mut out, mut free) = (Vec::<Rect>::new(), Vec::new());
    let mut open = false;
    for (i, (item, cell)) in items.iter().zip(cells).enumerate() {
        if item.is_header() {
            open = false;
            continue;
        }
        let own = Rect::from_x_y_ranges(0.0..=width, cell.y_range());
        match out.last_mut().filter(|_| open) {
            Some(last) => *last = last.union(own),
            None => out.push(own),
        }
        open = true;
        // The rest of a row that ends early.
        let next = items.get(i + 1).zip(cells.get(i + 1));
        if next.is_none_or(|(n, c)| n.is_header() || c.top() > cell.top() + 1.0) {
            let step = cell.width() + m.u(SEAM);
            let mut at = cell.translate(vec2(step, 0.0));
            for _ in 1..columns {
                if at.right() > width + 1.0 {
                    break;
                }
                free.push(at);
                at = at.translate(vec2(step, 0.0));
            }
        }
    }
    let seat = m.u(SEAT);
    (out.into_iter().map(|r| r.expand(seat)).collect(), free)
}

/// A track's menu: `head` over groups of keys, each with its icon over its name: a plate of the housing's metal from behind
/// the transport (`bottom`), the keys caps of the same metal in a trough for each group.
pub(crate) fn actions<T: Copy>(
    ctx: &Context,
    id: Id,
    items: &[PopupItem<T>],
    head: Head,
    icon: impl Fn(T) -> IconId,
    bottom: f32,
    cx: &UiCtx,
) -> PopupResult<T> {
    actions_under(ctx, id, items, head, icon, bottom, cx, (0.0, |_, _| {}))
}

/// [`actions`] under something of the caller's own: `above` draws it in the rect it is given, `above_h` U tall.
#[expect(clippy::too_many_arguments)]
pub(crate) fn actions_under<T: Copy>(
    ctx: &Context,
    id: Id,
    items: &[PopupItem<T>],
    head: Head,
    icon: impl Fn(T) -> IconId,
    bottom: f32,
    cx: &UiCtx,
    (above_h, above): (f32, impl FnOnce(&mut Ui, Rect)),
) -> PopupResult<T> {
    let m = cx.m;
    let order = in_order(items);
    let screen = ctx.content_rect();
    let width = screen.width().min(m.u(WIDEST)) - 2.0 * m.u(EDGE);
    let columns = if width > m.u(20.0) { 6 } else { 4 };
    let laid = seated(
        &order,
        flow(&order, width, columns, m.u(KEY), m.u(SEAM), m),
        m,
    );
    let sunk = troughs(&order, &laid.0, (width, columns), m);
    let height = laid.1;
    let mut result = PopupResult {
        selected: None,
        close: false,
    };
    let own = m.u(above_h);
    result.close = plate(ctx, id, cx, (head, bottom), own + height, |ui, room| {
        let (top, room) = room.split_top_bottom_at_y(room.top() + own);
        if own > 0.0 {
            above(ui, top);
        }
        let room = room.with_max_y(room.bottom() + m.u(0.2));
        let done = rows(
            ui,
            cx,
            id,
            room,
            &order,
            (laid, Some(&sunk)),
            |ui, cell, item, down| {
                let mut painter = ui.painter().clone();
                if item.disabled {
                    painter.multiply_opacity(0.35);
                }
                // The second group is of the lanes.
                let danger = item.red() && !item.disabled;
                let light = match (danger, item.col) {
                    _ if item.disabled => gear::ink(cx, 1.0),
                    (true, _) => DANGER,
                    (_, 1) => gear::hue(LANES),
                    _ => gear::light(cx),
                };
                let face = if down { cell.shrink(m.u(0.03)) } else { cell };
                gear::seated(ui.painter(), cx, cell, down);
                let (up, low) = face.split_top_bottom_at_fraction(0.52);
                if let Some(id) = item.id {
                    let seat = Rect::from_center_size(
                        up.center() + vec2(0.0, m.u(0.1)),
                        egui::Vec2::splat(m.u(1.0)),
                    );
                    draw_icon(&painter, seat, icon(id), light, 0.8, m);
                }
                let ink = if danger {
                    DANGER
                } else {
                    gear::engraved(cx, 0.95)
                };
                two_lines(
                    &painter,
                    cx,
                    low.shrink2(vec2(m.u(0.1), m.u(0.06))),
                    &item.label,
                    ink,
                );
            },
        );
        result.selected = done.selected;
        done.close
    });
    result
}

/// `text` centred in `room` on one line, or broken at a word into two when it is too long for one.
fn two_lines(painter: &egui::Painter, cx: &UiCtx, room: Rect, text: &str, ink: Color32) {
    let laid = |pts: f32| {
        let font = cx.m.font_id_pt(pts);
        let mut job = egui::text::LayoutJob::simple(text.to_owned(), font, ink, room.width());
        job.halign = egui::Align::Center;
        painter.layout_job(job)
    };
    let fits = |g: &std::sync::Arc<egui::Galley>| {
        g.rows.len() <= 2 && g.size().y <= room.height() + 1.0 && g.size().x <= room.width() + 1.0
    };
    let galley = [8.0, 7.5, 7.0, 6.5, 6.0]
        .into_iter()
        .map(laid)
        .find(fits)
        .unwrap_or_else(|| laid(5.5));
    let at = pos2(room.center().x, room.center().y - galley.size().y / 2.0);
    painter.galley(at, galley, ink);
}

/// Answer keys side by side in `room`: the last one is the safe answer and has the light; a `danger` one is red. The
/// `i`th key's id is `ids(i)`. Returns the one tapped.
pub(crate) fn answers(
    ui: &mut Ui,
    cx: &UiCtx,
    room: Rect,
    labels: &[(&str, bool)],
    ids: impl Fn(usize) -> Id,
) -> Option<usize> {
    let m = cx.m;
    gear::glass(ui.painter(), cx, room, m.u(0.24));
    let room = room.shrink(m.u(SEAT));
    let gap = m.u(SEAM);
    let n = labels.len().max(1) as f32;
    let w = (room.width() - gap * (n - 1.0)) / n;
    let mut tapped = None;
    for (i, &(label, danger)) in labels.iter().enumerate() {
        let key = Rect::from_min_size(
            pos2(room.left() + i as f32 * (w + gap), room.top()),
            vec2(w, room.height()),
        );
        let response = focus::interact(ui, key, ids(i), Sense::click());
        response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
        let kind = match danger {
            true => crate::haptics::Kind::Confirm,
            false => crate::haptics::Kind::Detent,
        };
        crate::haptics::pressed(ui.ctx(), &response, kind);
        let down = response.is_pointer_button_down_on();
        let safe = i + 1 == labels.len() && !danger;
        if safe && !down {
            gear::raised(ui.painter(), cx, key, Some(gear::light(cx)));
        } else {
            gear::seated(ui.painter(), cx, key, down);
        }
        let ink = match danger {
            true => DANGER,
            false => gear::key_ink(cx, safe.then_some(gear::light(cx)), 0.95),
        };
        let text = key.shrink2(vec2(m.u(0.2), 0.0));
        gear::label(
            ui.painter(),
            cx,
            text,
            Align2::CENTER_CENTER,
            label,
            11,
            ink,
        );
        if response.clicked() {
            tapped = Some(i);
        }
    }
    tapped
}

/// A key's label that says it deletes or removes.
pub(crate) fn deletes(label: &str) -> bool {
    let label = label.trim_start().to_lowercase();
    label.starts_with("delete") || label.starts_with("remove")
}

/// An answer's label that takes something away.
pub(crate) fn takes_away(label: &str) -> bool {
    let label = label.to_lowercase();
    ["delete", "remove", "discard", "clear", "empty", "replace"]
        .iter()
        .any(|w| label.contains(w))
}

/// A question (the first item, a heading) over its answers.
pub(crate) fn question<T: Copy>(
    ctx: &Context,
    id: Id,
    items: &[PopupItem<T>],
    cx: &UiCtx,
) -> PopupResult<T> {
    let m = cx.m;
    let order = in_order(items);
    let ask = order.first().map_or("", |i| i.label.as_ref());
    let choices: Vec<_> = order.iter().filter(|i| !i.is_header()).collect();
    let screen = ctx.content_rect();
    let width = screen.width().min(m.u(WIDEST)) - 2.0 * m.u(EDGE);
    let galley = ctx.fonts_mut(|f| {
        f.layout(
            ask.to_owned(),
            m.font_id_pt(12.0),
            gear::ink(cx, 0.95),
            width,
        )
    });
    let text_h = galley.size().y + m.u(0.7);
    let mut result = PopupResult {
        selected: None,
        close: false,
    };
    let height = text_h + m.u(ANSWER);
    result.close = show(ctx, id, cx, Head::default(), height, |ui, room| {
        ui.painter()
            .galley(room.min + vec2(0.0, m.u(0.15)), galley, Color32::WHITE);
        let keys = room.with_min_y(room.bottom() - m.u(ANSWER));
        let red = takes_away(ask);
        let labels: Vec<_> = (choices.iter().enumerate())
            .map(|(i, c)| {
                let danger =
                    c.red() || (red || takes_away(&c.label)) && i == 0 && choices.len() > 1;
                (c.label.as_ref(), danger)
            })
            .collect();
        let ids = |i: usize| id.with((choices[i].col, choices[i].row));
        let tapped = answers(ui, cx, keys, &labels, ids);
        let picked = tapped.map(|i| choices[i]).filter(|c| !c.disabled);
        result.selected = picked.and_then(|c| c.id);
        picked.is_some_and(|c| !c.keep_open)
    });
    result
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Event, PointerButton, Pos2, RawInput};

    use super::*;
    use crate::metrics::Metrics;
    use crate::theme::theme_by_id;
    use crate::ui::popup;

    const SCREEN: Rect = Rect {
        min: pos2(0.0, 0.0),
        max: pos2(860.0, 1880.0),
    };

    fn rows(n: usize) -> Vec<PopupItem<usize>> {
        (0..n)
            .map(|i| PopupItem {
                current: i == 3,
                ..PopupItem::new(i, 0, i, format!("Scale number {i}"))
            })
            .collect()
    }

    #[test]
    fn a_question_has_a_few_answers_and_all_else_is_a_list() {
        assert_eq!(Kind::of(&rows(6)), Kind::List);
        assert_eq!(Kind::of(&rows(40)), Kind::List);
        let ask = |answers: usize| {
            let mut items = vec![PopupItem::header(0, 0, "Delete the track?")];
            items.extend((0..answers).map(|i| PopupItem::new(i, 0, i + 1, "Yes")));
            items
        };
        assert_eq!(Kind::of(&ask(2)), Kind::Question);
        assert_eq!(Kind::of(&ask(5)), Kind::List, "that many are a list");
    }

    #[test]
    fn the_answer_that_takes_something_away_is_known_by_its_word() {
        assert!(
            deletes("DELETE") && deletes("Remove from the library") && !deletes("Recently Deleted")
        );
        assert!(PopupItem::new(1, 0, 0, "Delete").red() && !PopupItem::new(1, 0, 0, "Copy").red());
        assert!(takes_away("Delete the track?") && takes_away("Discard"));
        assert!(!takes_away("Keep") && !takes_away("Save"));
    }

    /// A plate over the transport that a finger pulls shut goes away behind the transport, however far it was pulled.
    #[test]
    fn a_plate_pulled_shut_never_covers_the_transport() {
        let ctx = Context::default();
        crate::fonts::install(&ctx);
        crate::ui::anim::enable(&ctx);
        let m = Metrics::from_pixels_per_point(1.0, crate::metrics::DEFAULT_UI_SCALE);
        let theme = theme_by_id(9);
        let cx = UiCtx {
            m: &m,
            theme: &theme,
        };
        let (id, bottom, body) = (Id::new("plate"), 1780.0, 400.0);
        let (mut open, mut time, mut gone) = (true, 0.0, 0);
        let mut frame = |events: Vec<Event>| {
            time += 1.0 / 60.0;
            let input = RawInput {
                screen_rect: Some(SCREEN),
                time: Some(time),
                events,
                ..Default::default()
            };
            let out = ctx.run(input, |ctx| {
                if open {
                    let head = Head {
                        title: "TRACK",
                        ..Default::default()
                    };
                    open = !plate(ctx, id, &cx, (head, bottom), body, |ui, room| {
                        let key = room.with_min_y(room.bottom() - 80.0);
                        ui.painter().rect_filled(key, 0.0, Color32::RED);
                        false
                    });
                } else {
                    gone += 1;
                }
                crate::ui::leaving::settle(ctx);
            });
            for s in out.shapes {
                let seen = s.clip_rect.intersect(s.shape.visual_bounding_rect());
                assert!(
                    !seen.is_positive() || seen.bottom() <= bottom + 0.5,
                    "{seen}"
                );
            }
            open
        };
        for _ in 0..40 {
            assert!(frame(vec![]));
        }
        let from = pos2(300.0, bottom - body - m.u(EDGE + HEAD) + m.u(0.3));
        let button = |pos: Pos2, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        frame(vec![Event::PointerMoved(from), button(from, true)]);
        let mut at = from;
        for _ in 0..10 {
            at.y += 20.0;
            assert!(frame(vec![Event::PointerMoved(at)]));
        }
        assert!(!frame(vec![button(at, false)]), "pulled so far, it closes");
        for _ in 0..30 {
            frame(vec![]);
        }
        assert!(gone >= 30);
    }

    /// Shows `items` as a pop-up of the app's look for some frames, clicking at `at` in the end. Returns the pick.
    fn picked(items: &[PopupItem<usize>], at: Option<Pos2>, name: Option<&str>) -> Option<usize> {
        let ctx = Context::default();
        crate::fonts::install(&ctx);
        let mut theme = theme_by_id(9);
        theme.options.roomy_menus = true;
        let mut canvas = crate::ui::snapshot::Canvas::new(860, 1880);
        let mut pick = None;
        for frame in 0..14 {
            let press = |pressed| Event::PointerButton {
                pos: at.unwrap_or_default(),
                button: PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            };
            let events = match (at, frame) {
                (Some(at), 10) => vec![Event::PointerMoved(at)],
                (Some(_), 11) => vec![press(true)],
                (Some(_), 12) => vec![press(false)],
                _ => vec![],
            };
            let input = RawInput {
                screen_rect: Some(SCREEN),
                time: Some(f64::from(frame) * 0.05),
                events,
                ..Default::default()
            };
            let out = ctx.run(input, |ctx| {
                let m = Metrics::new(ctx, 160);
                let cx = UiCtx {
                    theme: &theme,
                    m: &m,
                };
                let id = Id::new("menu");
                let r = popup::show(ctx, id, pos2(300.0, 700.0), SCREEN, items, &cx);
                pick = pick.or(r.selected);
            });
            canvas.textures(&out);
            if let (13, Some(name)) = (frame, name) {
                canvas.paint(&ctx, out);
                canvas.save(name);
            }
        }
        pick
    }

    #[test]
    fn a_long_list_is_picked_from_in_its_sheet() {
        let items = rows(40);
        picked(&items, None, Some("menu_list"));
        // Somewhere in the grid of keys low on the screen; above it is outside.
        assert!(picked(&items, Some(pos2(200.0, 1500.0)), None).is_some());
        assert_eq!(picked(&items, Some(pos2(400.0, 60.0)), None), None);
    }

    #[test]
    fn a_short_list_is_picked_from_in_its_sheet_too() {
        picked(&rows(6), None, Some("menu_short"));
        assert_eq!(picked(&rows(6), Some(pos2(300.0, 700.0)), None), None);
        assert!(picked(&rows(6), Some(pos2(300.0, 1820.0)), None).is_some());
    }
}
