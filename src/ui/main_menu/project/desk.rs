//! PROJECT in the app's look (`DESIGN.md`), built as SETTINGS is, so that a whole phone screen holds it:
//!
//! 1. the song and its four keys (`Save`, `Save as`, `Versions`, `Render`), with its length and when it was begun and
//!    saved in one window,
//! 2. `SETUP`: the tempo, the sample rate and the clock of the work on it, which starts again or is hidden,
//! 3. `TAGS`: a row for each text, its name at the left and its field at the right, then whether a render carries them,
//!    and the lock,
//! 4. `PERFORMANCE`: the monitor's block.
//!
//! What it shows and hides of a locked or hidden song is the plain look's ([`super`]).

use eframe::egui::{Align2, Id, Rect, TextEdit, Ui, pos2, vec2};

use super::{
    LINK_LIMIT, MainMenuAction, ProjectInfo, ProjectTab, SCROLL_MARGIN, TEXT_LIMIT, civil,
    duration, link_url, rate_text, scroll, scroll_to, tempo_step, text_field,
};
use crate::ui::settings_tab::{pick_field, switch, text_key, trough, words};
use crate::ui::widgets::gear;
use crate::ui::{UiCtx, performance};

// Sizes in U.
const GAP: f32 = 0.22;
const NAME: f32 = 1.35;
const CELL: f32 = 1.2;
const KEY: f32 = 1.3;
const CARD: f32 = NAME + CELL + KEY + 0.95;
const HEADING: f32 = 0.95;
const ROW: f32 = 1.65;
const TAG: f32 = 1.45;
const BLOCK: f32 = 5.0;
/// The space under a plate.
const FOOT: f32 = 0.3;
/// Where a tag's field begins.
const TAG_X: f32 = 4.0;
/// The widest the page gets.
const WIDEST: f32 = 24.0;

/// The `i`th of `n` equal parts of `row`, `gap` apart.
pub(in crate::ui::main_menu) fn share(row: Rect, i: usize, n: usize, gap: f32) -> Rect {
    let w = (row.width() - gap * (n - 1) as f32) / n as f32;
    let left = row.left() + i as f32 * (w + gap);
    Rect::from_x_y_ranges(left..=left + w, row.y_range())
}

/// A time in seconds since 1970 as a clock shows it: `23:55`.
pub(in crate::ui::main_menu) fn clock(secs: i64) -> String {
    let (_, time) = civil(secs);
    format!("{:02}:{:02}", time / 3600, time / 60 % 60)
}

/// The day of a time in seconds since 1970: `10 Oct 2026`.
pub(in crate::ui::main_menu) fn day(secs: i64) -> String {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let ((year, month, day), _) = civil(secs);
    format!("{day} {} {year}", MONTHS[month as usize - 1])
}

impl ProjectInfo {
    /// The song's name, and its length and tempo in a few words.
    pub(in crate::ui::main_menu) fn at_a_glance(&self) -> (String, String) {
        let name = match self.name.trim() {
            "" => "Untitled",
            name => name,
        };
        let length = duration(self.length_secs.max(0.0) as u64);
        let tempo = format!("{:.1}", self.tempo_bpm);
        let tempo = tempo.trim_end_matches(".0");
        (name.to_owned(), format!("{length}  ·  {tempo} BPM"))
    }
}

/// A plate's heading at `y`, and the plate of `rows` U under it, which moves `y` on.
fn plate(ui: &Ui, cx: &UiCtx, column: Rect, y: &mut f32, name: &str, rows: f32) -> Rect {
    let m = cx.m;
    let head = Rect::from_x_y_ranges(column.x_range(), *y..=*y + m.u(HEADING));
    let text = head
        .with_min_x(head.left() + m.u(0.1))
        .with_min_y(head.top() + m.u(0.2));
    let ink = gear::ink(cx, 0.55);
    gear::label(ui.painter(), cx, text, Align2::LEFT_CENTER, name, 8, ink);
    let r = Rect::from_x_y_ranges(column.x_range(), head.bottom()..=head.bottom() + m.u(rows));
    gear::front(ui.painter(), cx, r, m.u(0.2));
    *y = r.bottom() + m.u(FOOT);
    r
}

/// The next row of `plate`, `h` U high, from `y` on; a joint parts it from the one before.
fn row(ui: &Ui, cx: &UiCtx, plate: Rect, y: &mut f32, h: f32) -> Rect {
    let r = Rect::from_x_y_ranges(plate.x_range(), *y..=*y + cx.m.u(h));
    if *y > plate.top() + 0.5 {
        gear::joint(ui.painter(), cx, r.x_range(), r.top());
    }
    *y = r.bottom();
    r.shrink2(vec2(cx.m.u(0.45), 0.0))
}

impl ProjectTab {
    /// The page in `area` ([the module](self)).
    pub(super) fn show_desk(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        area: Rect,
        info: &mut ProjectInfo,
    ) -> Option<MainMenuAction> {
        let m = cx.m;
        let id = Id::new("main_menu_project");
        let offset = scroll(
            ui,
            id.with("scroll"),
            m.u(1.0),
            &mut self.kinetic,
            area,
            self.content_h,
            &mut self.scroll,
        );
        let clip = ui.clip_rect();
        let edge = vec2(m.u(0.1), 0.0);
        ui.set_clip_rect(clip.intersect(area.expand2(edge)));
        let width = area.width().min(m.u(WIDEST));
        let column = Rect::from_center_size(area.center(), vec2(width, area.height()));
        // Where there is room beside them, the tags stand at the right of everything else.
        let wide = !crate::metrics::is_portrait(area) && area.width() > m.u(WIDEST);
        let (column, beside) = match wide {
            true => (
                area.with_max_x(area.center().x - m.u(0.25)),
                area.with_min_x(area.center().x + m.u(0.25)),
            ),
            false => (column, column),
        };
        let top = area.top() - offset;
        let mut y = top + m.u(0.05);

        let card = Rect::from_x_y_ranges(column.x_range(), y..=y + m.u(CARD));
        y = card.bottom() + m.u(FOOT * 0.5);
        let mut action = card_of(ui, cx, card, info);

        // The tempo and the rate.
        let clock = !info.metadata_locked || info.time_spent_secs >= 0.0;
        let rows = if clock { 3.0 } else { 2.0 };
        let r = plate(ui, cx, column, &mut y, "SETUP", rows * ROW);
        let mut at = r.top();
        let line = row(ui, cx, r, &mut at, ROW);
        words(ui, cx, line, "Tempo", "");
        action = tempo(ui, cx, line, info).or(action);
        let line = row(ui, cx, r, &mut at, ROW);
        let field = control(cx, line, 5.6);
        words(
            ui,
            cx,
            line.with_max_x(field.left()),
            "Sample rate",
            match info.project_rate {
                0 => "Follows the phone",
                _ => "Fixed for this song",
            },
        );
        let rate = match (info.project_rate, info.sample_rate) {
            (0, Some(rate)) => format!("Auto  {}", rate_text(rate)),
            (0, None) => "Auto".into(),
            (rate, _) => rate_text(rate),
        };
        if pick_field(ui, cx, id.with("sample_rate"), field, &rate) {
            self.rate_popup = Some(field.center());
        }

        if clock {
            let line = row(ui, cx, r, &mut at, ROW);
            action = work_time(ui, cx, line, info).or(action);
        }
        // At the right from the page's top on, where the first heading needs no space over it.
        let mut right = top - m.u(0.15);
        let at = if wide { &mut right } else { &mut y };
        action = tags(ui, cx, beside, at, info).or(action);

        let r = plate(ui, cx, column, &mut y, "PERFORMANCE", BLOCK + 0.85);
        // Its first line holds a key, which stands higher than the words.
        let block = r
            .shrink2(vec2(m.u(0.45), m.u(0.25)))
            .with_min_y(r.top() + m.u(0.6));
        // The block draws a copy: `Clear` goes to the app's own counters (#124).
        if performance::show(ui, cx, block, &info.performance) {
            action = Some(MainMenuAction::ClearPerformance);
        }

        self.content_h = y.max(right) - top;
        if std::mem::take(&mut self.scroll_to_performance) {
            let span = (block.top() - top, block.bottom() - top);
            let max = (self.content_h - area.height()).max(0.0);
            let margin = m.u(SCROLL_MARGIN);
            self.scroll = scroll_to(self.scroll, area.height(), span, margin, max);
            ui.ctx().request_repaint();
        }
        ui.set_clip_rect(clip);
        self.rate_menu(ui, cx, area, info).or(action)
    }
}

/// The place of a control `w` U wide at the right end of `line`.
fn control(cx: &UiCtx, line: Rect, w: f32) -> Rect {
    let h = cx.m.u(1.15);
    let y = line.center().y - h / 2.0;
    Rect::from_x_y_ranges(line.right() - cx.m.u(w)..=line.right(), y..=y + h)
}

/// The song: its name, what there is to know of it, and its keys.
fn card_of(ui: &mut Ui, cx: &UiCtx, r: Rect, info: &ProjectInfo) -> Option<MainMenuAction> {
    let m = cx.m;
    let id = Id::new("main_menu_project");
    gear::front(ui.painter(), cx, r, m.u(0.2));
    let inner = r.shrink(m.u(0.25));
    let window = inner.with_max_y(inner.bottom() - m.u(KEY + 0.2));
    let p = ui.painter();
    gear::glass(p, cx, window, m.u(0.2));
    let room = window.shrink2(vec2(m.u(0.35), 0.0));
    let (name, facts) = info.at_a_glance();
    let head = room.with_max_y(room.top() + m.u(NAME));
    let facts_w = gear::width(p, cx, &facts, 8.0).min(0.45 * head.width());
    let left = head.with_max_x(head.right() - facts_w - m.u(0.3));
    let ink = gear::ink(cx, 0.97);
    gear::label(p, cx, left, Align2::LEFT_CENTER, &name, 13, ink);
    let right = head.with_min_x(head.right() - facts_w);
    let quiet = gear::ink(cx, 0.6);
    gear::label(p, cx, right, Align2::RIGHT_CENTER, &facts, 8, quiet);

    // Hidden, the dates are; on a locked song they are gone.
    let hidden = info.time_spent_secs < 0.0;
    if !(hidden && info.metadata_locked) {
        let date = |at: Option<i64>, none: &str| match at {
            _ if hidden => "Hidden".to_owned(),
            Some(s) => format!("{}, {}", day(s), clock(s)),
            None => none.to_owned(),
        };
        let cells = [
            ("STARTED", date(info.started_on, "-")),
            ("LAST SAVED", date(info.last_saved_on, "Not yet")),
        ];
        let line = room
            .with_min_y(head.bottom())
            .with_max_y(head.bottom() + m.u(CELL));
        for (i, (name, value)) in cells.into_iter().enumerate() {
            let cell = share(line, i, 2, m.u(0.6));
            let (up, low) = cell.split_top_bottom_at_fraction(0.42);
            let left = Align2::LEFT_CENTER;
            gear::label(p, cx, up, left, name, 7, gear::ink(cx, 0.5));
            gear::label(p, cx, low, left, &value, 9, gear::ink(cx, 0.92));
        }
    }

    let keys = inner.with_min_y(inner.bottom() - m.u(KEY));
    trough(ui, cx, keys);
    let mut action = None;
    for (i, (name, key, act)) in [
        ("Save", id.with("Save"), MainMenuAction::Save),
        ("Save as", id.with("Save New"), MainMenuAction::SaveNew),
        (
            "Versions",
            id.with("versions"),
            MainMenuAction::ViewVersions,
        ),
        (
            "Render",
            id.with("Quick Render"),
            MainMenuAction::QuickRender,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        if text_key(ui, cx, key, share(keys, i, 4, 0.0), name, false) {
            action = Some(act);
        }
    }
    action
}

/// The tempo between its two keys, at the right end of `line`.
fn tempo(ui: &mut Ui, cx: &UiCtx, line: Rect, info: &ProjectInfo) -> Option<MainMenuAction> {
    let m = cx.m;
    let id = Id::new("main_menu_project");
    let r = control(cx, line, 7.4);
    let w = m.u(1.7);
    let window = r.shrink2(vec2(w + m.u(0.18), 0.0));
    gear::glass(ui.painter(), cx, window, m.u(0.2));
    let bpm = format!("{:.1} BPM", info.tempo_bpm);
    let ink = gear::ink(cx, 0.95);
    let center = Align2::CENTER_CENTER;
    gear::label(ui.painter(), cx, window, center, &bpm, 10, ink);
    let mut action = None;
    for (i, name, step) in [(0_usize, "−", -1.0), (2, "+", 1.0)] {
        let key = match i {
            0 => r.with_max_x(r.left() + w),
            _ => r.with_min_x(r.right() - w),
        };
        if text_key(ui, cx, id.with(("tempo", i)), key, name, false) {
            action = Some(MainMenuAction::SetTempo(tempo_step(info.tempo_bpm, step)));
        }
    }
    action
}

/// The texts, whether a render carries them, and the lock.
fn tags(
    ui: &mut Ui,
    cx: &UiCtx,
    column: Rect,
    y: &mut f32,
    info: &mut ProjectInfo,
) -> Option<MainMenuAction> {
    let m = cx.m;
    let id = Id::new("main_menu_project");
    let locked = info.metadata_locked;
    let mut action = None;
    let fields = [
        ("Title:", "Title", &mut info.title, TEXT_LIMIT),
        ("Author:", "Artist", &mut info.author, TEXT_LIMIT),
        ("Album:", "Album", &mut info.album, TEXT_LIMIT),
        ("Genre:", "Genre", &mut info.genre, TEXT_LIMIT),
        ("Year:", "Year", &mut info.year, TEXT_LIMIT),
        ("Comment:", "Comment", &mut info.comment, TEXT_LIMIT),
        ("Online link:", "Link", &mut info.link, LINK_LIMIT),
    ];
    // Locked, an empty field other than the title and the artist goes.
    let fields: Vec<_> = (fields.into_iter())
        .filter(|(key, _, v, _)| matches!(*key, "Title:" | "Author:") || !locked || !v.is_empty())
        .collect();
    // The genre and the year share a row where both are there.
    let shared = ["Genre:", "Year:"]
        .iter()
        .all(|k| fields.iter().any(|f| f.0 == *k));
    let lines = fields.len() - usize::from(shared);
    let rows = TAG * lines as f32 + ROW + if locked { 0.0 } else { ROW };
    let r = plate(ui, cx, column, y, "TAGS", rows);
    let mut at = r.top();
    let mut line = Rect::NOTHING;
    for (key, name, value, limit) in fields {
        let second = shared && key == "Year:";
        if !second {
            line = row(ui, cx, r, &mut at, TAG);
        }
        let mut cell = line;
        let mut inset = m.u(TAG_X);
        if shared && key == "Genre:" {
            cell.max.x = line.right() - m.u(5.6);
        }
        if second {
            cell.min.x = line.right() - m.u(5.2);
            inset = m.u(1.9);
        }
        let label = cell.with_max_x(cell.left() + inset - m.u(0.2));
        words(ui, cx, label, name, "");
        let mut field = Rect::from_min_max(
            pos2(cell.left() + inset, line.center().y - m.u(0.56)),
            pos2(cell.right(), line.center().y + m.u(0.56)),
        );
        if limit == LINK_LIMIT && !value.is_empty() {
            let open = field.with_min_x(field.right() - m.u(2.6));
            field.max.x = open.left() - m.u(GAP);
            // A link that is no web address shows the key all the same, which then opens nothing.
            if text_key(ui, cx, id.with("open"), open, "Open", false)
                && let Some(url) = link_url(value)
            {
                action = Some(MainMenuAction::OpenLink(url));
            }
        }
        let edit = TextEdit::singleline(&mut *value)
            .id(id.with(key))
            .char_limit(limit)
            .interactive(!locked);
        let hint = if locked { "" } else { "Tap to write" };
        let mut response = text_field(ui, cx, field, hint, edit);
        crate::android_text::edit(&mut response, value, limit);
        // The field counts characters; the file counts bytes.
        value.truncate(value.floor_char_boundary(limit));
    }
    let name = "Write tags on export";
    let line = row(ui, cx, r, &mut at, ROW);
    let end = line.with_min_x(line.right() - m.u(2.0));
    words(
        ui,
        cx,
        line.with_max_x(end.left()),
        "Tags in the render",
        "",
    );
    let on = Some(info.write_tags);
    info.write_tags ^= switch(ui, cx, id.with(name), line, end, name, on);
    if !locked {
        let line = row(ui, cx, r, &mut at, ROW);
        let key = control(cx, line, 3.2);
        let room = line.with_max_x(key.left() - m.u(0.2));
        words(
            ui,
            cx,
            room,
            "Lock the tags",
            "For good, nobody can change them again",
        );
        if text_key(ui, cx, id.with("lock"), key, "Lock", true) {
            action = Some(MainMenuAction::LockMetadata);
        }
    }
    action
}

/// The clock of the work on the song: from zero again, or hidden for good.
fn work_time(ui: &mut Ui, cx: &UiCtx, line: Rect, info: &ProjectInfo) -> Option<MainMenuAction> {
    let time = info.time_spent_secs;
    let id = Id::new("main_menu_project");
    let keys = control(cx, line, 6.6);
    let gap = cx.m.u(GAP);
    let mut action = None;
    let mut left = line.right();
    for (i, name, act, shown) in [
        (1, "Hide", MainMenuAction::HideTimeSpent, time >= 0.0),
        (0, "Reset", MainMenuAction::ResetTimeSpent, time > 0.0),
    ] {
        if !shown || info.metadata_locked {
            continue;
        }
        let key = share(keys, i, 2, 0.0);
        left = key.left() - gap;
        if text_key(ui, cx, id.with(name), key, name, i == 0) {
            action = Some(act);
        }
    }
    let word = match time < 0.0 {
        true => "Hidden".to_owned(),
        false => duration(time as u64),
    };
    words(ui, cx, line.with_max_x(left), "Work time", &word);
    action
}
