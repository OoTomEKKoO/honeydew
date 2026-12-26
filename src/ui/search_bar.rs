//! The browsers' search bar: one [`SearchBar`] in each browser that offers `Search`, the SONGS page
//! (`main_menu/songs.rs`) and the side browser panel of every picker (`modules_browser.rs`'s `SidePanel`). There is no
//! SHOP page, so no product browser has a bar.
//!
//! The browser keeps the rest: its `Search` button, lit while [`SearchBar::shown`]; select mode, which it leaves on
//! [`SearchBar::start`] and [`SearchBar::end`]; and Escape's order, bar → select mode → close.
//!
//! A non-empty query lists everything below the open folder, recursively: [`Walk`] gathers the folders and files below
//! it once, [`matching`] keeps those whose name holds the query without case, and each shows in a row of the usual
//! [`ROW_H`] with its folder's path from the browser's root under the name ([`paint_row`]). A found folder opens through
//! the folders above it ([`Found::folders`]), and the search ends. Both browsers use these.
//!
//! **Browser rows** ([`paint_row`], every side browser's and SONGS'): [`ROW_H`] tall, search results included; labels
//! 0.25 U in from either side, cut with an end ellipsis. A result with a folder path draws two lines centred in the row:
//! the name in FontSize 3 (an 18 pt name and the path do not fit the row), the path in FontSize 1 at α 0.6. The current
//! row (the last pick, or the folder holding it) is inverted, a `text` fill under `menuFill` ink, outside select mode;
//! a pressed row is lit `text` α 0.15, a hovered one α 0.05. In select mode a `controlFill` checkbox circle (radius
//! 0.2 U at x + 0.525 U) grows in, a selected row's with an inner `text` disc, and the label moves right 0.75 U. A
//! picker's row ends in its [`Mark`], the label stopping 0.25 U short of it.
//!
//! - A `Search` tap that shows the bar starts the search as Ctrl+F does (the field takes the keyboard, select mode is
//!   left).
//! - The caret's 60-frame cycle counts the frames drawn since the field took the keyboard: on for 30, off for 30. A
//!   hardware keyboard cannot be told from here, so it shows whenever the field has the keyboard.
//! - `Clear`'s label is 10 pt, as the main menu's light buttons; the selection band is `text` at the placeholder's
//!   alpha.
//! - egui's own extra field keys (Home, End, word steps, Ctrl+A/C/X/Z) stay.
//! - The results come depth first in the browser's own order, each folder followed by what is below it. The path's
//!   folders are joined with `/`; a row of the browser's root has an empty path.
//! - The walk skips the library's bin ([`crate::ui::main_menu::SongLibrary::trash`], by its path): deleted files are no results. A folder of
//!   the user's that is only named `Recently Deleted` is searched; searched inside the bin, its files are.
//! - The walk runs on the UI thread, once per open folder (the first non-empty query), bounded as the listings are:
//!   at most [`MAX_LISTED`] rows seen, files and folders, and [`WALK_DEPTH`] folders deep.

use std::path::{Path, PathBuf};
use std::rc::Rc;

use eframe::egui::{
    Align, Align2, Color32, Context, Id, Painter, Rect, RichText, Sense, Stroke, TextEdit, Ui,
    pos2, vec2,
};

use crate::icons::{IconId, draw_icon};
use crate::keymap;
use crate::metrics::{FontSize, Metrics};
use crate::ui::UiCtx;
use crate::ui::focus::{self, Dir, Kind};
use crate::ui::main_menu::SongEntry;
use crate::ui::main_menu::library::MAX_LISTED;
use crate::ui::widgets::{gear, truncated, truncated_bold};

/// How far the bar moves the breadcrumbs and the list down while it shows, in U.
pub(crate) const DROP: f32 = 1.75;
/// The bar's inset from the browser's left edge (past the 1.5 U button column at x + 0.25 U) and top, the width it
/// leaves out, and its height, in U.
const LEFT: f32 = 1.5 + ROW_PAD;
const TOP: f32 = 0.25;
const SHORT: f32 = LEFT + ROW_PAD;
const H: f32 = 1.5;
/// `Clear`, at the bar's right end.
const CLEAR_W: f32 = 2.0;
/// The field's text margins, left and right, top and bottom.
const MARGIN_X: f32 = 0.5;
const MARGIN_Y: f32 = 0.25;
/// The empty field's `Search` placeholder: `text` at this alpha.
const HINT_ALPHA: f32 = 0.25;
/// The caret's blink: a cycle of this many drawn frames, shown for its first half.
const BLINK_FRAMES: u32 = 60;
/// The longest text, in characters (as SONGS' name fields).
const TEXT_LIMIT: usize = 255;
/// Every browser row's height, search results included, in U.
pub(crate) const ROW_H: f32 = 1.5;
/// A row's label inset on either side, in U.
const ROW_PAD: f32 = 0.6;
/// [`ROW_PAD`] for the chips' line, which sits flush with the row names.
pub(crate) const ROW_PAD_U: f32 = ROW_PAD;
/// A search result's two lines: the name's and the path's heights (FontSize 3 and 1), in U, and the path's alpha.
const NAME_LINE: f32 = 0.75;
const PLACE_LINE: f32 = 0.5;
const PLACE_ALPHA: f32 = 0.6;
/// `text` alphas of a pressed and a hovered row.
const PRESSED_ALPHA: f32 = 0.15;
const HOVER_ALPHA: f32 = 0.05;
/// Select mode's checkbox: its centre in from the row's left, its radius and its selected disc's, the label's shift,
/// in U.
const CHECK_X: f32 = 0.525;
const CHECK_R: f32 = 0.2;
const CHECK_DOT: f32 = 0.1;
const CHECK_SHIFT: f32 = 0.75;
/// How deep the walk goes below the open folder.
const WALK_DEPTH: usize = 16;

/// A folder or file the search found below the open folder: its folder's path from the browser's root, and the folders
/// from the open one down to it, which a found folder opens through ([`Found::folders`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Found {
    pub entry: SongEntry,
    pub place: String,
    /// The folders between the open folder and `entry`, outermost first; shared by the rows of one folder.
    trail: Rc<Vec<SongEntry>>,
}

impl Found {
    /// The folders a tap on a found folder opens, from the open folder's first child down to the folder itself.
    pub(crate) fn folders(&self) -> Vec<SongEntry> {
        let mut folders = (*self.trail).clone();
        folders.push(self.entry.clone());
        folders
    }
}

/// The folders and files below a folder, gathered for the search ([`Walk::add`]): at most [`MAX_LISTED`] rows seen,
/// [`WALK_DEPTH`] folders deep, the library's bin left out.
#[derive(Default)]
pub(crate) struct Walk {
    pub found: Vec<Found>,
    seen: usize,
    /// The library's bin ([`crate::ui::main_menu::SongLibrary::trash`]): deleted files are no results.
    bin: Option<PathBuf>,
}

impl Walk {
    /// A walk that leaves out `bin`, the library's [`crate::ui::main_menu::SongLibrary::trash`].
    pub(crate) fn skipping(bin: Option<PathBuf>) -> Self {
        Self {
            bin,
            ..Self::default()
        }
    }

    /// Adds `rows`, at `place`, each folder followed by what is below it: `list` gives a folder's rows in the
    /// browser's order.
    pub(crate) fn add(
        &mut self,
        list: &dyn Fn(&Path) -> Vec<SongEntry>,
        rows: Vec<SongEntry>,
        place: &str,
    ) {
        self.add_at(list, rows, place, &Rc::default());
    }

    fn add_at(
        &mut self,
        list: &dyn Fn(&Path) -> Vec<SongEntry>,
        rows: Vec<SongEntry>,
        place: &str,
        trail: &Rc<Vec<SongEntry>>,
    ) {
        for entry in rows {
            if self.seen >= MAX_LISTED {
                return;
            }
            if entry.is_folder && self.bin.as_ref() == Some(&entry.path) {
                continue;
            }
            self.seen += 1;
            let below = (entry.is_folder && trail.len() < WALK_DEPTH).then(|| {
                let place = match place {
                    "" => entry.name.clone(),
                    _ => format!("{place}/{}", entry.name),
                };
                let mut deeper = (**trail).clone();
                deeper.push(entry.clone());
                (place, Rc::new(deeper), list(&entry.path))
            });
            self.found.push(Found {
                entry,
                place: place.to_owned(),
                trail: trail.clone(),
            });
            if let Some((place, trail, rows)) = below {
                self.add_at(list, rows, &place, &trail);
            }
        }
    }
}

/// What a search line asks for (owner, 12.12.): words in any order that must all be in the text (`kick psy`; a `*` is
/// the same as a space, so `kick*psy` and `Kick *Psy` work too), and `-word` to leave out what holds it. Case is ignored.
/// One word is what it always was: the text holds it.
#[derive(Clone, Debug, Default)]
pub(crate) struct Query {
    words: Vec<String>,
    without: Vec<String>,
}

impl Query {
    /// Reads the line `text`.
    pub(crate) fn new(text: &str) -> Self {
        let lower = text.to_lowercase();
        let mut query = Self::default();
        for word in lower.split(|c: char| c.is_whitespace() || c == '*') {
            match word.strip_prefix('-') {
                // A lone `-` is still being typed.
                Some("") => {}
                Some(out) => query.without.push(out.to_owned()),
                None if !word.is_empty() => query.words.push(word.to_owned()),
                None => {}
            }
        }
        query
    }

    /// Whether `text` fits: all the words in it, none of the left-out ones.
    pub(crate) fn matches(&self, text: &str) -> bool {
        let lower = text.to_lowercase();
        self.words.iter().all(|w| lower.contains(w.as_str()))
            && !self.without.iter().any(|w| lower.contains(w.as_str()))
    }
}

/// The rows of `found` that `query` fits, in their order. One word looks at the name only (every path starts with
/// `My Files`, so a path hit would flood the list); several words may also be found in the folder path, so that
/// `kick psy` finds `Kick 01` in a `Psy` folder.
pub(crate) fn matching<'a>(found: &'a [Found], query: &str) -> Vec<&'a Found> {
    let query = Query::new(query);
    let with_path = query.words.len() > 1;
    (found.iter())
        .filter(|f| match with_path {
            true => query.matches(&format!("{} {}", f.entry.name, f.place)),
            false => query.matches(&f.entry.name),
        })
        .collect()
}

/// How a browser row looks ([`paint_row`]).
pub(crate) struct RowLook<'a> {
    pub name: &'a str,
    /// A search result's folder path from the browser's root: a second line under the name, unless empty.
    pub place: Option<&'a str>,
    /// The name's font on a one-line row.
    pub font: FontSize,
    /// The label's colour: `text`, or dimmed.
    pub ink: Color32,
    /// The last pick, or the folder holding it: inverted, unless in select mode.
    pub current: bool,
    pub pressed: bool,
    /// A desktop pointer is over it.
    pub hovered: bool,
    /// Select mode: how far its checkbox has grown in (0 to 1), and whether the row is selected.
    pub select: Option<(f32, bool)>,
    /// The name in a heavier stroke ([`truncated_bold`]): SONGS' folders.
    pub bold: bool,
    /// What it shows at its right end, the label stopping short of it.
    pub mark: Option<Mark<'a>>,
    /// The app's look: a hairline under the row, the current one a raised key with its `light` at the side, room for
    /// the caller's picture before the name (`lead`, in U) and for what it writes at the end (`trail`).
    pub gear: bool,
    pub lead: f32,
    pub trail: f32,
    pub light: Option<Color32>,
}

/// What a picker row shows at its right end (a Honeydew addition, #109, #123): a folder's
/// `›` (icon 10), a file's extension (an audio file's too), dimmed as a search row's path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mark<'a> {
    Folder,
    Ext(&'a str),
    /// A small round label in a colour, dark text on it: a category in a search result, a sample's tag.
    Pill(&'a str, Color32),
}

/// The text on a coloured tile, pill or chip: dark grey, not black (owner, 12.12.).
pub(crate) fn ink_on(_color: Color32) -> Color32 {
    Color32::from_rgb(58, 60, 66)
}

/// A pill's side padding and its height.
const PILL_PAD: f32 = 0.4;
const PILL_H: f32 = 0.85;

/// A mark's icon box at the row's right end, and its icons' size factor.
const MARK_W: f32 = 1.0;
const MARK_ICON: f32 = 0.75;

/// Paints `mark` in `ink` at the right end of the row `rect`, inside its label inset, and gives the width it takes.
fn paint_mark(painter: &Painter, m: &Metrics, rect: Rect, mark: Mark, ink: Color32) -> f32 {
    let right = rect.right() - m.u(ROW_PAD);
    let icon = |id| {
        let square = Rect::from_x_y_ranges(right - m.u(MARK_W)..=right, rect.y_range());
        draw_icon(painter, square, id, ink, MARK_ICON, m);
        m.u(MARK_W)
    };
    match mark {
        Mark::Folder => icon(IconId::Collapse),
        Mark::Pill(label, color) => {
            let font = m.font_id(FontSize::Pt8);
            let ink = ink_on(color);
            let galley = painter.layout_no_wrap(label.to_owned(), font, ink);
            let (pad, height) = (m.u(PILL_PAD), m.u(PILL_H));
            let width = galley.size().x + 2.0 * pad;
            let pill = Rect::from_min_size(
                pos2(right - width, rect.center().y - height / 2.0),
                vec2(width, height),
            );
            painter.rect_filled(pill, corner(m).min(height / 2.0), color);
            painter.galley(
                pos2(pill.left() + pad, pill.center().y - galley.size().y / 2.0),
                galley,
                ink,
            );
            width
        }
        Mark::Ext(ext) => {
            let at = pos2(right, rect.center().y);
            let (text, font) = (
                format!(".{}", ext.to_lowercase()),
                m.font_id(FontSize::Pt10),
            );
            let dim = ink.gamma_multiply(PLACE_ALPHA);
            painter
                .text(at, Align2::RIGHT_CENTER, text, font, dim)
                .width()
        }
    }
}

/// [`paint_mark`] in the app's look: quieter, a category as a word in its colour.
fn paint_gear_mark(painter: &Painter, cx: &UiCtx, rect: Rect, mark: Mark) -> f32 {
    let m = cx.m;
    let right = rect.right() - m.u(ROW_PAD);
    let (text, color) = match mark {
        Mark::Folder => {
            let square = Rect::from_x_y_ranges(right - m.u(0.8)..=right, rect.y_range());
            draw_icon(
                painter,
                square,
                IconId::ChevronRight,
                gear::ink(cx, 0.45),
                0.65,
                m,
            );
            return m.u(0.8);
        }
        Mark::Pill(label, color) => (label.to_owned(), color),
        Mark::Ext(ext) => (ext.to_lowercase(), gear::ink(cx, 0.45)),
    };
    let at = pos2(right, rect.center().y);
    let font = m.font_id_pt(8.0);
    (painter.text(at, Align2::RIGHT_CENTER, text, font, color)).width()
}

/// The rounded shape of a row's mark (the picked row, a press, the flash) inside the row's `rect`, and its radius.
pub(crate) fn row_shape(rect: Rect, m: &Metrics) -> (Rect, f32) {
    let shape = rect.shrink2(vec2(m.u(0.15), m.u(0.08)));
    (shape, corner(m))
}

/// The corner radius of the browsers' shapes (rows' marks, the search line, its Clear button, the chips): a rounded
/// rectangle as the category tiles and the parameter scrubbers, not a pill (owner, 12.12.).
pub(crate) fn corner(m: &Metrics) -> f32 {
    m.u(0.45)
}

/// Paints a browser row in `rect` (see the module docs).
pub(crate) fn paint_row(painter: &Painter, cx: &UiCtx, rect: Rect, row: &RowLook) {
    let (c, m) = (&cx.theme.colors, cx.m);
    let text = c.text.to_color32();
    let mut ink = row.ink;
    // The marks are rounded, as the rest of the app (owner, 12.12.).
    let (shape, radius) = row_shape(rect, m);
    if row.gear {
        let line = rect.with_min_y(rect.bottom() - m.t() * 0.4);
        // The seam between two rows starts where the names do.
        let line = line
            .with_min_x(line.left() + m.u(ROW_PAD + row.lead))
            .with_max_x(line.right() - m.u(ROW_PAD));
        gear::groove(painter, cx, line.x_range(), line.bottom() - m.t() * 0.5);
        if row.current && row.select.is_none() {
            // A metal front with its name in the light of what it is.
            gear::front(painter, cx, shape, m.u(0.16));
            let light = row.light.unwrap_or(crate::ui::widgets::gear::light(cx));
            ink = gear::key_ink(cx, Some(light), 1.0);
        } else if row.pressed || row.hovered {
            let alpha = if row.pressed { 0.1 } else { HOVER_ALPHA };
            painter.rect_filled(shape, m.u(0.18), gear::ink(cx, alpha));
        }
    } else if row.current && row.select.is_none() {
        painter.rect_filled(shape, radius, text);
        ink = c.menu_fill.to_color32();
    } else if row.pressed || row.hovered {
        let alpha = if row.pressed {
            PRESSED_ALPHA
        } else {
            HOVER_ALPHA
        };
        painter.rect_filled(shape, radius, text.gamma_multiply(alpha));
    }
    let mut label = rect.shrink2(vec2(m.u(ROW_PAD), 0.0));
    if let Some((t, selected)) = row.select {
        let at = pos2(rect.left() + m.u(CHECK_X), rect.center().y);
        painter.circle_filled(at, m.u(CHECK_R) * t, c.control_fill.to_color32());
        if selected {
            painter.circle_filled(at, m.u(CHECK_DOT) * t, text);
        }
        label.min.x += m.u(CHECK_SHIFT) * t;
    }
    label.min.x += m.u(row.lead);
    label.max.x -= m.u(row.trail);
    if let Some(mark) = row.mark {
        let room = rect.with_max_x(rect.right() - m.u(row.trail));
        label.max.x -= match (row.gear, mark) {
            (true, mark) => paint_gear_mark(painter, cx, room, mark),
            (false, mark) => paint_mark(painter, m, room, mark, ink),
        } + m.u(ROW_PAD);
    }
    let left = Align2::LEFT_CENTER;
    let draw = if row.bold { truncated_bold } else { truncated };
    match row.place.filter(|p| !p.is_empty()) {
        Some(place) => {
            let top = label.center().y - m.u(NAME_LINE + PLACE_LINE) / 2.0;
            let name = label.with_min_y(top).with_max_y(top + m.u(NAME_LINE));
            let line = label
                .with_min_y(name.bottom())
                .with_max_y(name.bottom() + m.u(PLACE_LINE));
            let font = match row.gear {
                true => m.font_id_pt(11.0),
                false => m.font_id(FontSize::Pt14),
            };
            draw(painter, name, left, row.name, font, ink, 0);
            let pts = if row.gear {
                7.0
            } else {
                FontSize::Pt8.points()
            };
            let (font, dim) = (m.font_id_pt(pts), ink.gamma_multiply(PLACE_ALPHA));
            truncated(painter, line, left, place, font, dim, 0);
        }
        None => {
            let font = match row.gear {
                true => m.font_id_pt(12.0),
                false => m.font_id(row.font),
            };
            draw(painter, label, left, row.name, font, ink, 0);
        }
    }
}

/// One browser's search: the bar, its field's text and the query the list filters by.
#[derive(Default)]
pub(crate) struct SearchBar {
    /// What the empty field of the app's look says, where that is more than `Search`.
    pub(crate) hint: Option<&'static str>,
    shown: bool,
    /// The field's text. It stays while the bar hides, so showing it again brings its filter back.
    text: String,
    /// The list's filter: the text trimmed, from the frame after an edit; empty while the bar hides.
    query: String,
    /// The field takes the keyboard as it draws next.
    focus: bool,
    /// The bar was shown by [`Self::show_idle`] and not started since: Escape then leaves the browser at once, as long
    /// as the field is empty and has no focus (see [`Self::idle`]).
    idle: bool,
    /// The line is always in sight ([`Self::show_idle`]): ending a search empties it but does not hide it.
    always: bool,
    /// The field was edited: the query follows on the next frame.
    edited: bool,
    /// The keyboard focus was on the field last frame.
    on_field: bool,
    /// Frames drawn since the field took the keyboard: the caret's blink.
    blink: u32,
}

impl SearchBar {
    /// The bar shows, and `Search` is lit.
    pub(crate) fn shown(&self) -> bool {
        self.shown
    }

    /// The list's filter: empty for the normal folder listing.
    pub(crate) fn query(&self) -> &str {
        &self.query
    }

    /// `startSearch`: a hidden bar shows with its field's text as the query; either way the field takes the keyboard.
    /// The browser leaves select mode and refreshes its list.
    pub(crate) fn start(&mut self) {
        if !self.shown {
            self.shown = true;
            self.query = self.text.trim().to_owned();
        }
        self.idle = false;
        self.focus = true;
    }

    /// The bar shows `query` as typed again, the keyboard not taken: a search left to look into a found folder comes
    /// back with its results.
    pub(crate) fn restore(&mut self, query: &str) {
        self.shown = true;
        self.idle = false;
        self.text = query.to_owned();
        self.query = query.to_owned();
    }

    /// A bar showing `query` as typed, for the picture previews.
    #[cfg(test)]
    pub(crate) fn preview(&mut self, query: &str) {
        self.shown = true;
        self.idle = false;
        self.text = query.to_owned();
        self.query = query.to_owned();
    }

    /// The bar shows with an empty query, the keyboard not taken: the Modules browser opens with its search line in sight,
    /// and the soft keyboard comes only when the line is tapped. A bar already shown is left as it is.
    pub(crate) fn show_idle(&mut self) {
        if !self.shown {
            self.shown = true;
            self.idle = true;
            self.query.clear();
        }
        self.always = true;
    }

    /// The line stays in sight when a search ends ([`Self::show_idle`]).
    pub(crate) fn always(&self) -> bool {
        self.always
    }

    /// A bar that was only there to be tapped goes: the browser has a key for it.
    pub(crate) fn put_away(&mut self) {
        if self.idle() {
            self.shown = false;
            self.idle = false;
        }
        self.always = false;
    }

    /// The bar is only there to be tapped: shown by [`Self::show_idle`], never started, nothing typed.
    pub(crate) fn idle(&self) -> bool {
        self.idle && self.query.is_empty()
    }

    /// Escape, or a tap on a lit `Search`: the bar hides and the query clears; the field keeps its text. The browser
    /// leaves select mode.
    pub(crate) fn end(&mut self) {
        self.query.clear();
        self.edited = false;
        if self.always {
            self.text.clear();
            self.idle = true;
        } else {
            self.shown = false;
        }
    }

    /// `startSearch` (Ctrl+F; Cmd+F on a Mac) for the browser in focus container `browser`, whose field is `field`: it
    /// is taken only while the keyboard focus is inside the browser, and then [`Self::start`]s with the focus on the
    /// field. Returns whether it did.
    pub(crate) fn start_key(&mut self, ctx: &Context, browser: Id, field: Id) -> bool {
        let within = focus::within(ctx, browser) || ctx.memory(|m| m.has_focus(field));
        if !(within && keymap::pressed(ctx, "startSearch")) {
            return false;
        }
        self.start();
        focus::focus(ctx, field);
        true
    }

    /// The bar in browser rect `browser` (x, y, w): (x + 1.75 U, y + 0.25 U, w − 2 U, 1.5 U).
    pub(crate) fn rect(browser: Rect, m: &Metrics) -> Rect {
        let size = vec2(browser.width() - m.u(SHORT), m.u(H));
        Rect::from_min_size(browser.min + vec2(m.u(LEFT), m.u(TOP)), size)
    }

    /// Draws the shown bar for browser rect `browser`: the `menuFill` band, the field `field` (a focus target of the
    /// browser) and `Clear` (`field.with("clear")`). Returns whether the query changed this frame (last frame's edit):
    /// the browser refreshes its list.
    pub(crate) fn show(&mut self, ui: &mut Ui, cx: &UiCtx, field: Id, browser: Rect) -> bool {
        let bar = Self::rect(browser, cx.m);
        self.show_in(ui, cx, field, bar)
    }

    /// [`Self::show`] in `bar`.
    pub(crate) fn show_in(&mut self, ui: &mut Ui, cx: &UiCtx, field: Id, bar: Rect) -> bool {
        let refresh = std::mem::take(&mut self.edited);
        if refresh {
            self.query = self.text.trim().to_owned();
        }
        let (c, m) = (&cx.theme.colors, cx.m);
        let text = c.text.to_color32();
        let look = crate::ui::sheet::styled(cx);
        // A rounded rectangle, not a pill (owner, 12.12.).
        let pill = corner(m);
        if look {
            gear::glass(ui.painter(), cx, bar, m.u(0.28));
            let glass = bar.with_max_x(bar.left() + bar.height());
            draw_icon(
                ui.painter(),
                glass,
                IconId::Search,
                gear::ink(cx, 0.55),
                0.6,
                m,
            );
        } else {
            let fill = c.menu_fill.to_color32();
            ui.painter().rect_filled(bar, pill, fill);
            ui.painter().rect_stroke(
                bar,
                pill,
                Stroke::new(1.0_f32, text.gamma_multiply(0.25)),
                eframe::egui::StrokeKind::Inside,
            );
        }
        let (rect, clear) = bar.split_left_right_at_x(bar.right() - m.u(CLEAR_W));
        let rect = match look {
            true => rect.with_min_x(rect.left() + bar.height() - m.u(MARGIN_X)),
            false => rect,
        };
        let ctx = ui.ctx().clone();
        // A target of the browser's focus, with no `open` of its own (Enter does nothing).
        focus::register(ui, field, rect, Kind::Container);
        // Up and Down are no keys of the field: they move the focus out of it.
        if ctx.memory(|mem| mem.has_focus(field)) {
            const OUT: [(&str, Dir); 2] = [("focusUp", Dir::Up), ("focusDown", Dir::Down)];
            let keys = keymap::for_os(ctx.os());
            let out = ctx.input_mut(|i| {
                (OUT.iter())
                    .find(|(action, _)| keys.consume_press(i, action))
                    .map(|&(_, dir)| dir)
            });
            if let Some(dir) = out {
                ctx.memory_mut(|mem| mem.surrender_focus(field));
                focus::move_dir(&ctx, dir);
            }
        }
        // The keyboard focus arriving on the field (Tab, an arrow) gives it the typing focus; the field taking it moves
        // the keyboard focus there.
        let typing = ctx.memory(|mem| mem.has_focus(field));
        let on = focus::focused(&ctx) == Some(field);
        let arrived = on && !std::mem::replace(&mut self.on_field, on);
        let take = std::mem::take(&mut self.focus) || arrived && !typing;
        if take {
            self.blink = 0;
            focus::move_to(&ctx, field);
        }
        let caret = typing && self.blink % BLINK_FRAMES < BLINK_FRAMES / 2;
        if typing {
            self.blink += 1;
            ctx.request_repaint();
        }
        let hint = match look {
            true => self.hint.unwrap_or("Search"),
            false => "Search",
        };
        let hint = RichText::new(hint).color(text.gamma_multiply(HINT_ALPHA));
        let edit = TextEdit::singleline(&mut self.text)
            .id(field)
            .char_limit(TEXT_LIMIT)
            .frame(false)
            .font(m.font_id_pt(if look { 10.0 } else { 12.0 }))
            .text_color(text)
            .hint_text(hint)
            .margin(vec2(m.u(MARGIN_X), m.u(MARGIN_Y)))
            .desired_width(rect.width())
            .min_size(rect.size())
            .vertical_align(Align::Center)
            // Enter does nothing: there is no commit step.
            .return_key(None);
        let mut response = ui
            .scope(|ui| {
                let v = ui.visuals_mut();
                let ink = if caret { text } else { Color32::TRANSPARENT };
                v.text_cursor.stroke = Stroke::new(1.0 / m.ppp(), ink);
                v.text_cursor.blink = false;
                v.selection.bg_fill = text.gamma_multiply(HINT_ALPHA);
                v.selection.stroke.color = text;
                ui.put(rect, edit)
            })
            .inner;
        if response.clicked() {
            crate::haptics::fine(ui.ctx());
        }
        crate::android_text::edit_inline(&mut response, &mut self.text, TEXT_LIMIT);
        if take {
            response.request_focus();
        }
        let mut edited = response.changed();
        // `Clear` is a round pill of its own inside the line's right end.
        let clear = clear.shrink2(vec2(m.u(0.1), m.u(0.25)));
        let clear_response = focus::interact(ui, clear, field.with("clear"), Sense::click());
        if look {
            // A cross, while there is something to clear.
            if !self.text.is_empty() {
                let ink = gear::ink(cx, 0.6);
                draw_icon(ui.painter(), clear, IconId::Close, ink, 0.5, m);
            }
        } else {
            let shade = if clear_response.is_pointer_button_down_on() {
                0.3
            } else {
                0.15
            };
            ui.painter()
                .rect_filled(clear, corner(m), text.gamma_multiply(shade));
            ui.painter().text(
                clear.center(),
                Align2::CENTER_CENTER,
                "Clear",
                m.font_id(FontSize::Pt8),
                text,
            );
        }
        if clear_response.clicked() {
            crate::haptics::fine(ui.ctx());
            self.text.clear();
            edited = true;
            // The field keeps the keyboard: typing goes on into it from the next frame.
            response.request_focus();
            self.blink = 0;
        }
        if edited {
            self.edited = true;
            ctx.request_repaint();
        }
        refresh
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    fn entry(path: &str, is_folder: bool) -> SongEntry {
        let path = PathBuf::from(path);
        SongEntry {
            name: path.file_name().unwrap().to_string_lossy().into_owned(),
            path,
            is_folder,
            recency: 0,
        }
    }

    #[test]
    fn the_walk_stops_after_max_listed_rows_folders_included() {
        // One folder holding MAX_LISTED files: the folder is the first row seen, so one file is left out.
        let files = |_: &Path| -> Vec<SongEntry> {
            (0..MAX_LISTED)
                .map(|i| entry(&format!("F/{i}.flm"), false))
                .collect()
        };
        let mut walk = Walk::default();
        walk.add(&files, vec![entry("F", true)], "");
        assert_eq!(walk.found.len(), MAX_LISTED);
        assert!(walk.found[0].entry.is_folder);
        assert_eq!(
            walk.found.last().unwrap().entry.name,
            format!("{}.flm", MAX_LISTED - 2)
        );
    }
}

#[cfg(test)]
mod query_tests {
    use super::Query;

    /// Words in any order, `*` as a space, `-word` to leave out, case ignored, one word as it always was.
    #[test]
    fn several_words_in_any_order_and_minus_leaves_out() {
        let q = |t: &str| Query::new(t);
        assert!(q("kick psy").matches("Psy_Kick_03"));
        assert!(q("Kick *Psy").matches("My Files/Psy Pack Kick 7"));
        assert!(q("kick*psy").matches("kick psy"));
        assert!(!q("kick psy").matches("Kick_03"));
        assert!(q("kick -loop").matches("Kick_03"));
        assert!(!q("kick -loop").matches("Kick_Loop_03"));
        // A lone minus is still being typed: it leaves nothing out yet.
        assert!(q("kick -").matches("Kick_03"));
        assert!(q("HAT").matches("hihat"));
        assert!(q("").matches("anything"));
    }
}
