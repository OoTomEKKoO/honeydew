//! SONGS in the app's look (`DESIGN.md`), built as SETTINGS is: from the top down
//!
//! 1. the song that is open: its name, length and tempo in a window, and the keys `Save`, `Save as`, `New` and `Import`,
//! 2. the search, always there, and the order the list stands in,
//! 3. the open folder: the key out of it, its name and where it lies, `Select` and the folder's menu,
//! 4. what is in it, the folders in one plate and the songs in another, each row with its sign, its name and when it was
//!    changed, and a key at its end with everything that can be done with it: no select mode is needed for one song.
//!
//! While rows are selected their actions stand in a plate at the foot, which comes up from below; so does the preview of an
//! audio file. A folder's list slides in from the side it lies on. Every touch goes the same way as in the page's plain
//! look ([`SongsTab::settle`]).

use std::path::PathBuf;

use eframe::egui::emath::TSTransform;
use eframe::egui::{
    Align2, Color32, Id, Key, PointerButton, Rect, Sense, TextEdit, Ui, Vec2, pos2, vec2,
};

use super::{
    IMPORT_FOLDER, MainMenuAction, Popup, SongEntry, SongLibrary, SongsTab, TEXT_LIMIT, Tail,
    options_menu, visible,
};
use crate::icons::{IconId, draw_icon};
use crate::project_files::{is_audio, is_project};
use crate::theme::Tint;
use crate::ui::main_menu::file_ops::Opt;
use crate::ui::main_menu::{project, scroll, text_field};
use crate::ui::picker_preview::STRIP_H;
use crate::ui::search_bar::{Found, matching};
use crate::ui::settings_tab::{flat_key, pick_field, raised_key, text_key, trough, words};
use crate::ui::widgets::gear;
use crate::ui::{UiCtx, anim, focus, gesture, scroller, sheet};

// Sizes in U.
const GAP: f32 = 0.22;
const CARD: f32 = 3.45;
const KEY: f32 = 1.3;
const FIELD: f32 = 1.4;
const SORT_W: f32 = 3.7;
const PLACE: f32 = 1.4;
const HEADING: f32 = 0.95;
const ROW: f32 = 1.9;
const BAR_KEY: f32 = 1.15;
/// The widest the page gets.
const WIDEST: f32 = 24.0;

/// What a frame knows of the open folder: the places in it, which are never selected, and whether it is in the bin.
pub(super) struct Seen {
    pub places: Vec<PathBuf>,
    pub in_trash: bool,
}

/// When a file was changed, as its row says it; nothing where the library keeps only an order (the web).
fn changed(recency: u64) -> String {
    const DAY: i64 = 86_400;
    let Some(at) = i64::try_from(recency).ok().filter(|&s| s > 1_000_000_000) else {
        return String::new();
    };
    let at = at + crate::project_files::utc_offset();
    let now = crate::project_files::now_secs();
    match now.div_euclid(DAY) - at.div_euclid(DAY) {
        0 => format!("Today {}", project::clock(at)),
        1 => format!("Yesterday {}", project::clock(at)),
        _ => project::day(at),
    }
}

/// A row's sign, in the colour of what it is.
fn sign(ui: &Ui, cx: &UiCtx, well: Rect, entry: &SongEntry) {
    let painter = ui.painter();
    if entry.is_folder {
        let color = gear::hue(Tint::Ochre);
        let big = Rect::from_center_size(well.center(), well.size());
        crate::ui::modules_browser::look::folder(painter, cx.m, big, color);
        return;
    }
    let midi = (entry.path.extension()).is_some_and(|e| e.eq_ignore_ascii_case("mid"));
    let (icon, tint) = match () {
        () if is_audio(&entry.path) => (IconId::SampleBrowser, Tint::Grass),
        () if entry.is_archive() => (IconId::Download, Tint::Violet),
        () if midi => (IconId::MidiClip, Tint::Violet),
        () if is_project(&entry.path) => (IconId::PatternClip, Tint::Sky),
        () => (IconId::Manual, Tint::Olive),
    };
    draw_icon(painter, well, icon, gear::hue(tint), 0.6, cx.m);
}

impl SongsTab {
    /// The page in `area` ([the module](self)).
    pub(super) fn show_desk(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        area: Rect,
        library: &mut dyn SongLibrary,
        seen: &Seen,
    ) -> Option<MainMenuAction> {
        let m = cx.m;
        let id = Id::new("main_menu_songs");
        let ctx = ui.ctx().clone();
        let field = id.with("search");
        let browser = id.with("browser");
        let width = area.width().min(m.u(WIDEST));
        let page = Rect::from_center_size(area.center(), vec2(width, area.height()));
        // Where there is room beside it, the list stands at the right of everything else, from the top down.
        let wide = !crate::metrics::is_portrait(area) && area.width() > m.u(WIDEST);
        let (page, beside) = match wide {
            true => (
                area.with_max_x(area.center().x - m.u(0.25)),
                area.with_min_x(area.center().x + m.u(0.25)),
            ),
            false => (page, page),
        };
        let mut y = page.top();
        let mut line = |h: f32| {
            let r = Rect::from_x_y_ranges(page.x_range(), y..=y + m.u(h));
            y = r.bottom() + m.u(GAP);
            r
        };
        let action = self.card(ui, cx, line(CARD), library);
        focus::open(ui, browser, page.union(beside));

        // The search and the order.
        let row = line(FIELD);
        let sort = row.with_min_x(row.right() - m.u(SORT_W));
        let find = row.with_max_x(sort.left() - m.u(GAP));
        let mut query = self.search.query().to_owned();
        // One of the page's places for the keyboard: `startSearch` finds its way back to it.
        focus::register(ui, field, find, focus::Kind::Container);
        if sheet::search_field(ui, cx, field, find, &mut query, "Search songs") {
            match query.is_empty() {
                true => self.search.end(),
                false => self.search.restore(&query),
            }
            self.scroll_home();
        }
        if pick_field(ui, cx, id.with(("side", 2_usize)), sort, self.sort.label()) {
            self.popup = Some((Popup::Sort, sort.center()));
        }

        // The open folder.
        self.place(ui, cx, line(PLACE), library, seen);
        let commit = match self.prompt {
            Some(_) => self.ask_name(ui, cx, line(FIELD)),
            None => None,
        };

        // What is in it, or what the search found below it.
        let query = self.search.query().to_owned();
        if !query.is_empty() && self.found.is_none() {
            self.found = Some(self.walk(library));
        }
        let listing = self.listing.clone().unwrap_or_default();
        let found = self.found.take();
        let rows: Vec<(&SongEntry, Option<&Found>)> =
            match found.as_deref().filter(|_| !query.is_empty()) {
                Some(found) => (matching(found, &query).into_iter())
                    .map(|f| (&f.entry, Some(f)))
                    .collect(),
                None => (visible(&listing, self.sort, &query).into_iter())
                    .map(|e| (e, None))
                    .collect(),
            };
        let is_place = |e: &SongEntry| seen.places.contains(&e.path);
        let all: Vec<PathBuf> = (rows.iter())
            .filter(|(e, _)| !is_place(e))
            .map(|(e, _)| e.path.clone())
            .collect();

        // The foot: the preview, and over it the selection's keys.
        let mut foot = beside;
        if self.preview.strip.is_some() {
            let up = self.risen(&ctx, id.with("strip rises"));
            let h = m.u(STRIP_H + 0.3);
            let plate = foot.with_min_y(foot.bottom() - h);
            let down = vec2(0.0, (1.0 - up) * (h + m.u(1.0)));
            ui.with_visual_transform(TSTransform::from_translation(down), |ui| {
                gear::front(ui.painter(), cx, plate, m.u(0.2));
                if let Some((_, strip)) = &mut self.preview.strip {
                    let room = plate.shrink2(vec2(m.u(0.1), m.u(0.15)));
                    strip.show(ui, cx, room, id.with("preview"));
                }
            });
            foot.max.y -= up * (h + m.u(GAP));
        }
        self.found = found.clone();
        let bar_pick = self.selection_keys(ui, cx, &mut foot, library, seen);
        // Level with the page's top the first heading needs no space over it.
        let y = if wide { beside.top() - m.u(0.15) } else { y };
        let list = Rect::from_x_y_ranges(beside.x_range(), y..=foot.bottom().max(y));
        let (clicked, context) = self.rows(ui, cx, list, &rows, seen);
        focus::close(&ctx, browser);

        let tail = Tail {
            all,
            clicked,
            context,
            bar_pick,
            commit,
        };
        self.settle(ui, cx, area, library, seen, tail, action)
    }

    /// How far what comes up from below has come, 0 to 1.
    fn risen(&self, ctx: &eframe::egui::Context, id: Id) -> f32 {
        anim::browser_slide(anim::elapsed(ctx, id))
    }

    /// The song that is open, and what is done with it.
    fn card(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        r: Rect,
        library: &dyn SongLibrary,
    ) -> Option<MainMenuAction> {
        let m = cx.m;
        let id = Id::new("main_menu_songs");
        gear::front(ui.painter(), cx, r, m.u(0.2));
        let inner = r.shrink(m.u(0.25));
        let window = inner.with_max_y(inner.bottom() - m.u(KEY + 0.2));
        gear::glass(ui.painter(), cx, window, m.u(0.2));
        let room = window.shrink2(vec2(m.u(0.35), m.u(0.14)));
        let (name, facts) = &self.song;
        let facts_w = gear::width(ui.painter(), cx, facts, 8.0).min(0.45 * room.width());
        let right = room.with_min_x(room.right() - facts_w);
        let left = room.with_max_x(right.left() - m.u(0.3));
        let (up, low) = left.split_top_bottom_at_fraction(0.36);
        let p = ui.painter();
        let at = Align2::LEFT_CENTER;
        gear::label(p, cx, up, at, "OPEN NOW", 7, gear::ink(cx, 0.5));
        gear::label(p, cx, low, at, name, 12, gear::ink(cx, 0.97));
        let quiet = gear::ink(cx, 0.6);
        let low = low.with_min_x(right.left()).with_max_x(right.right());
        gear::label(p, cx, low, Align2::RIGHT_CENTER, facts, 8, quiet);

        let keys = inner.with_min_y(inner.bottom() - m.u(KEY));
        trough(ui, cx, keys);
        let mut action = None;
        // Each key keeps the id of the plain look's button for the same thing.
        for (i, (name, key)) in [
            ("Save", id.with("save")),
            ("Save as", id.with(("big", 1_usize))),
            ("New", id.with(("big", 0_usize))),
            ("Import", id.with(("big", 2_usize))),
        ]
        .into_iter()
        .enumerate()
        {
            let cap = project::share(keys, i, 4, 0.0);
            if !text_key(ui, cx, key, cap, name, false) {
                continue;
            }
            match i {
                0 => action = Some(MainMenuAction::Save),
                1 => action = Some(MainMenuAction::SaveNew),
                2 => self.ask_new(cap.center(), library),
                _ if IMPORT_FOLDER => self.popup = Some((Popup::Import, cap.center())),
                _ => action = Some(MainMenuAction::Import),
            }
        }
        action
    }

    /// The open folder's line: the key out of it, its name over the way to it, `Select` and the folder's menu.
    fn place(&mut self, ui: &mut Ui, cx: &UiCtx, r: Rect, library: &dyn SongLibrary, seen: &Seen) {
        let m = cx.m;
        let id = Id::new("main_menu_songs");
        let up = !self.folders.is_empty() || self.up.is_none() && library.user_folder().is_some();
        let key = r.with_max_x(r.left() + m.u(1.5));
        if up {
            let tapped = raised_key(
                ui,
                cx,
                id.with(("side", 0_usize)),
                key,
                "Back",
                None,
                |ui, r| {
                    let ink = gear::ink(cx, 0.9);
                    draw_icon(ui.painter(), r, IconId::ChevronLeft, ink, 0.7, m);
                },
            );
            // `leaveFolder` (`Go back`) is this key's; not while a field has the keyboard.
            let typing = ui.ctx().wants_keyboard_input();
            if tapped || !typing && crate::keymap::pressed(ui.ctx(), "leaveFolder") {
                self.go_back(library);
            }
        } else {
            gear::glass(ui.painter(), cx, key, m.u(0.2));
            crate::ui::modules_browser::look::folder(ui.painter(), m, key, gear::hue(Tint::Ochre));
        }
        let menu = r.with_min_x(r.right() - m.u(1.5));
        let select = Rect::from_min_max(
            pos2(menu.left() - m.u(GAP + 3.0), r.top()),
            pos2(menu.left() - m.u(GAP), r.bottom()),
        );
        let on = self.selection.is_some() && !self.single;
        let light = on.then(|| gear::light(cx));
        let word = if on { "Done" } else { "Select" };
        let picked = raised_key(
            ui,
            cx,
            id.with(("side", 3_usize)),
            select,
            word,
            light,
            |ui, r| {
                let ink = gear::key_ink(cx, light, 0.95);
                let word = word.to_uppercase();
                gear::label(ui.painter(), cx, r, Align2::CENTER_CENTER, &word, 9, ink);
            },
        );
        if picked {
            self.selection = (!on).then(Vec::new);
            self.single = false;
        }
        let more = raised_key(
            ui,
            cx,
            id.with(("side", 4_usize)),
            menu,
            "Folder menu",
            None,
            |ui, r| {
                let ink = gear::ink(cx, 0.9);
                draw_icon(ui.painter(), r, IconId::Menu, ink, 0.6, m);
            },
        );
        if more {
            self.popup = Some((Popup::Options, menu.center()));
        }
        let room = Rect::from_min_max(
            pos2(key.right() + m.u(0.35), r.top()),
            pos2(select.left() - m.u(0.3), r.bottom()),
        );
        let trail = self.breadcrumb(seen.in_trash);
        words(ui, cx, room, self.title(), &trail);
    }

    /// The name field of `Create folder` or `Rename`: `Some` once it ends, `true` with `Enter`.
    fn ask_name(&mut self, ui: &mut Ui, cx: &UiCtx, r: Rect) -> Option<bool> {
        let id = Id::new("main_menu_songs").with("prompt");
        let open = self.popup.is_none() && crate::ui::close_pressed(ui.ctx());
        let prompt = self.prompt.as_mut()?;
        prompt.caret(ui.ctx(), id);
        let title = prompt.title();
        let edit = TextEdit::singleline(&mut prompt.text)
            .id(id)
            .char_limit(TEXT_LIMIT);
        let mut response = text_field(ui, cx, r, title, edit);
        crate::android_text::edit(&mut response, &mut prompt.text, TEXT_LIMIT);
        if std::mem::take(&mut prompt.focus) {
            response.request_focus();
        }
        let ended = response
            .lost_focus()
            .then(|| ui.input(|i| i.key_pressed(Key::Enter)));
        open.then_some(false).or(ended)
    }

    /// The plate at the foot while rows are selected: how many, and what can be done with them. It takes its height off
    /// `foot`. The action that was tapped.
    fn selection_keys(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        foot: &mut Rect,
        library: &dyn SongLibrary,
        seen: &Seen,
    ) -> Option<Opt> {
        let m = cx.m;
        let count = self.selection.as_ref().filter(|_| !self.single)?.len();
        let id = Id::new("main_menu_songs");
        let up = self.risen(ui.ctx(), id.with("bar rises"));
        // What does not need the picked rows is in the folder's menu.
        let items: Vec<_> = (options_menu(self.menu_state(library, seen.in_trash)).into_iter())
            .filter(|i| !i.disabled && !matches!(i.id, None | Some(Opt::CreateFolder | Opt::Paste)))
            .collect();
        // The keys side by side, a new line where one does not fit; each line reaches from edge to edge.
        let inner = foot.x_range().shrink(m.u(0.25));
        let (gap, step) = (0.0, m.u(BAR_KEY));
        let mut lines: Vec<Vec<f32>> = vec![Vec::new()];
        let mut x = inner.min;
        for item in &items {
            let w = gear::width(ui.painter(), cx, &item.label.to_uppercase(), 9.0) + m.u(0.8);
            if x + w > inner.max && x > inner.min {
                lines.push(Vec::new());
                x = inner.min;
            }
            lines.last_mut().expect("a line").push(w);
            x += w + gap;
        }
        let row = lines.len() - 1;
        let mut places = Vec::new();
        for (row, line) in lines.iter().enumerate() {
            let room = inner.span() - gap * line.len().saturating_sub(1) as f32;
            let more = (room - line.iter().sum::<f32>()) / line.len().max(1) as f32;
            let mut x = inner.min;
            for w in line {
                places.push((x, row, w + more));
                x += w + more + gap;
            }
        }
        let head = m.u(0.95);
        let h = head + (row + 1) as f32 * step + m.u(0.25);
        let plate = foot.with_min_y(foot.bottom() - h);
        foot.max.y -= up * (h + m.u(GAP));
        let down = vec2(0.0, (1.0 - up) * (h + m.u(1.0)));
        ui.with_visual_transform(TSTransform::from_translation(down), |ui| {
            gear::front(ui.painter(), cx, plate, m.u(0.2));
            let title = plate
                .with_max_y(plate.top() + head)
                .shrink2(vec2(m.u(0.35), 0.0));
            let text = match count {
                0 => "TAP THE SONGS TO SELECT".to_owned(),
                n => format!("{n} SELECTED"),
            };
            let ink = gear::ink(cx, 0.75);
            gear::label(ui.painter(), cx, title, Align2::LEFT_CENTER, &text, 8, ink);
            let keys = Rect::from_x_y_ranges(
                inner,
                plate.top() + head..=plate.top() + head + (row + 1) as f32 * step,
            );
            trough(ui, cx, keys);
            let mut pick = None;
            for (item, (x, row, w)) in items.iter().zip(places) {
                let at = pos2(x, plate.top() + head + row as f32 * step);
                let cap = Rect::from_min_size(at, vec2(w, m.u(BAR_KEY)));
                let danger = item.label.starts_with("Delete");
                let key = id.with(("bar", item.row));
                if text_key(ui, cx, key, cap, &item.label, danger) {
                    pick = item.id;
                }
            }
            pick
        })
        .inner
    }

    /// The folder's plates in `list`: the row tapped, and the row held or right clicked.
    #[allow(clippy::type_complexity)]
    fn rows(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        list: Rect,
        rows: &[(&SongEntry, Option<&Found>)],
        seen: &Seen,
    ) -> (
        Option<(SongEntry, Vec<SongEntry>, bool)>,
        Option<(PathBuf, Option<eframe::egui::Pos2>)>,
    ) {
        let m = cx.m;
        let id = Id::new("main_menu_songs");
        let ctx = ui.ctx().clone();
        let split = rows.iter().filter(|(e, _)| e.is_folder).count();
        let (folders, songs) = rows.split_at(split);
        let plural = |n: usize, one: &str, many: &str| match n {
            1 => format!("1 {one}"),
            n => format!("{n} {many}"),
        };
        let plates = [
            (folders, plural(folders.len(), "FOLDER", "FOLDERS")),
            (songs, plural(songs.len(), "SONG", "SONGS")),
        ];
        let plate_h = |n: usize| match n {
            0 => 0.0,
            n => m.u(HEADING + ROW * n as f32 + 0.3),
        };
        let content = plate_h(folders.len()) + plate_h(songs.len()) + m.u(0.2);
        let offset = match self.new_song {
            // Under the Song options dialog the list keeps still: the wheel is the dialog's.
            Some(_) => self.scroll,
            None => scroll(
                ui,
                id.with("scroll"),
                m.u(1.0),
                &mut self.kinetic,
                list,
                content,
                &mut self.scroll,
            ),
        };
        // In the margin beside the plates, and under the rows: a finger on the thumb drags it (#111), a tap
        // is the row's or its key's.
        let thumb = id.with("scrollbar");
        let ink = gear::ink(cx, 0.8);
        let bar = list.with_max_x(list.right() + m.u(0.4));
        scroller::list_scrollbar(ui, thumb, bar, m.u(1.0), content, &mut self.scroll, ink);
        // A folder's page comes in from the side it lies on.
        let depth = self.folders.len() + 2 * usize::from(self.up.is_some());
        let place = id.with(("slides", depth, self.title().to_owned()));
        let t = match self.way == 0.0 {
            true => 1.0,
            false => anim::browser_slide(anim::elapsed(&ctx, place)),
        };
        if t >= 1.0 {
            self.way = 0.0;
        } else {
            ctx.request_repaint();
        }
        let aside = vec2(self.way * (1.0 - t) * 0.5 * list.width(), 0.0);
        let selecting = self.selection.is_some() && !self.single;
        let clip = ui.clip_rect();
        focus::open(ui, Id::new(focus::SONGS), list);
        let (mut clicked, mut context) = (None, None);
        ui.with_visual_transform(TSTransform::from_translation(aside), |ui| {
            ui.set_clip_rect(clip.intersect(list.expand2(vec2(m.u(0.1), 0.0))));
            if rows.is_empty() {
                let text = match self.search.query().is_empty() {
                    true => "NOTHING IN HERE YET",
                    false => "NOTHING FOUND",
                };
                let at = list.with_max_y(list.top() + m.u(3.0));
                let ink = gear::ink(cx, 0.5);
                gear::label(ui.painter(), cx, at, Align2::CENTER_CENTER, text, 9, ink);
            }
            let mut y = list.top() - offset;
            for (rows, title) in &plates {
                if rows.is_empty() {
                    continue;
                }
                let head = Rect::from_x_y_ranges(list.x_range(), y..=y + m.u(HEADING));
                let text = head
                    .with_min_x(head.left() + m.u(0.1))
                    .with_min_y(head.top() + m.u(0.2));
                let quiet = gear::ink(cx, 0.55);
                gear::label(ui.painter(), cx, text, Align2::LEFT_CENTER, title, 8, quiet);
                let plate = Rect::from_x_y_ranges(
                    list.x_range(),
                    head.bottom()..=head.bottom() + m.u(ROW * rows.len() as f32),
                );
                y = plate.bottom() + m.u(0.3);
                gear::front(ui.painter(), cx, plate, m.u(0.2));
                for (n, &(entry, found)) in rows.iter().enumerate() {
                    let top = plate.top() + m.u(ROW) * n as f32;
                    let row = Rect::from_x_y_ranges(plate.x_range(), top..=top + m.u(ROW));
                    if !row.intersects(list) {
                        continue;
                    }
                    if n > 0 {
                        gear::joint(ui.painter(), cx, row.x_range(), row.top());
                    }
                    let place = seen.places.contains(&entry.path);
                    let mut response = focus::interact(
                        ui,
                        row.intersect(list),
                        id.with(("row", &entry.path)),
                        Sense::click(),
                    );
                    let long = gesture::long_press(ui, &mut response, m);
                    let right = response.clicked_by(PointerButton::Secondary);
                    if (right || long) && !place {
                        let at = response.interact_pointer_pos().unwrap_or(row.center());
                        context = Some((entry.path.clone(), (!long).then_some(at)));
                    }
                    if response.clicked() {
                        crate::haptics::play(&ctx, crate::haptics::Kind::Detent);
                        let folders = found.map_or_else(|| vec![entry.clone()], Found::folders);
                        clicked = Some((entry.clone(), folders, found.is_some()));
                    }
                    let down = response.is_pointer_button_down_on();
                    self.row(ui, cx, row, entry, found, (selecting && !place, down));
                    if place || selecting {
                        continue;
                    }
                    let more = row.with_min_x(row.right() - m.u(1.7));
                    let key = id.with(("more", &entry.path));
                    let touch = more.intersect(list);
                    if touch.is_positive()
                        && flat_key(ui, cx, key, touch, "Song menu", |ui, down| {
                            let ink = gear::ink(cx, if down { 1.0 } else { 0.55 });
                            draw_icon(ui.painter(), more, IconId::More, ink, 0.5, m);
                        })
                    {
                        self.selection = Some(vec![entry.path.clone()]);
                        self.single = true;
                        self.popup = Some((Popup::Options, more.center()));
                    }
                }
            }
        });
        ui.set_clip_rect(clip);
        focus::close(&ctx, Id::new(focus::SONGS));
        (clicked, context)
    }

    /// One row: its sign, or in select mode its tick, its name, and under it when it was changed or where it lies.
    fn row(
        &self,
        ui: &Ui,
        cx: &UiCtx,
        r: Rect,
        entry: &SongEntry,
        found: Option<&Found>,
        (selecting, down): (bool, bool),
    ) {
        let m = cx.m;
        let picked = (self.selection.as_ref()).is_some_and(|s| s.contains(&entry.path));
        // Its sign says that it is a song.
        let name = match entry.is_folder {
            true => &entry.name,
            false => entry.name.strip_suffix(".flm").unwrap_or(&entry.name),
        };
        let song = is_project(&entry.path) && !entry.is_archive();
        let open = !entry.is_folder && song && name == self.song.0;
        // The folder the open song was taken from, or a render that is shown here.
        let current = (self.current.as_ref()).is_some_and(|c| match entry.is_folder {
            true => c.starts_with(&entry.path),
            false => *c == entry.path && !song,
        });
        let light = gear::light(cx);
        if down || picked {
            ui.painter()
                .rect_filled(r, m.u(0.18), gear::ink(cx, if down { 0.06 } else { 0.09 }));
        }
        let well = Rect::from_center_size(
            pos2(r.left() + m.u(1.0), r.center().y),
            Vec2::splat(m.u(1.25)),
        );
        gear::glass(ui.painter(), cx, well, m.u(0.2));
        match selecting {
            true if picked => draw_icon(ui.painter(), well, IconId::Confirm, light, 0.65, m),
            true => {}
            false => sign(ui, cx, well, entry),
        }
        let room = Rect::from_min_max(
            pos2(well.right() + m.u(0.35), r.top()),
            pos2(r.right() - m.u(1.7), r.bottom()),
        );
        let (mut word, mut ink) = (
            match found {
                Some(f) => f.place.clone(),
                None if entry.is_folder => String::new(),
                None => changed(entry.recency),
            },
            gear::ink(cx, 0.95),
        );
        if open || current {
            ink = light;
        }
        if open {
            word = match word.is_empty() {
                true => "Open now".into(),
                false => format!("Open now  ·  {word}"),
            };
        }
        name_and_word(ui, cx, room, (name, ink), &word);
    }
}

/// A row's name in `ink`, with its word under it where it has one.
fn name_and_word(ui: &Ui, cx: &UiCtx, room: Rect, (name, ink): (&str, Color32), word: &str) {
    let (p, left) = (ui.painter(), Align2::LEFT_CENTER);
    if word.is_empty() {
        return gear::label(p, cx, room, left, name, 10, ink);
    }
    let both = Rect::from_center_size(room.center(), vec2(room.width(), cx.m.u(1.2)));
    let (up, low) = both.split_top_bottom_at_fraction(0.56);
    gear::label(p, cx, up, left, name, 10, ink);
    gear::label(p, cx, low, left, word, 7, gear::ink(cx, 0.55));
}
