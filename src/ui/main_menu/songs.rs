//! The main menu's SONGS tab: the left column of outline circles (`Back`, `Search`, `Sort`, `Select`, ≡), the
//! breadcrumb, the folder title and the song list, and the big light circles `New`, `Save` and `Import` at the right
//! edge.
//!
//! The folder title is large and bold ([`TITLE_FONT`], #73), with no gap above it: the breadcrumb's line is there only
//! inside a folder, so at the root the title is level with `Back`. One row height; the songs' names are in
//! [`ROW_FONT`], the folders' bold and a little larger, [`FOLDER_FONT`] (#79). The rows are the browsers'
//! ([`search_bar::paint_row`]): the current one is the song last opened here, or the folder holding it.
//!
//! `Back` at `My Songs` goes up to the user folder ([`SongLibrary::user_folder`], #73), titled [`crate::APP_NAME`]: its
//! folders (`My Songs`, `My Tracks`, `My Samples`, …, the bin, `Original Content`), which are places, never its files,
//! and nothing is made or pasted there. `Back` stops there. Below it every folder but `My Songs` lists every file: a tap
//! on an audio file previews it (below), and one on any other file that opens no song selects it, for its actions.
//! `My Songs` there is the root again. Every file action stays inside the user folder.
//!
//! Folders come first, then songs and project archives (`.zip`, in the same row style), each group in the chosen order
//! (`A-Z` by default, case-insensitive). The search bar ([`SearchBar`]) keeps the rows whose name holds the query,
//! ignoring case. A click on a song or an archive opens it, a click on a folder goes in, and `Back` comes out again. In
//! select mode a click toggles the row instead.
//!
//! The browser (the left column, the search bar, the breadcrumb, the title and the list, and the big circles, which
//! are its `newSongInBrowser` / `saveSongInBrowser` actions) is a focus container; its list is
//! [`crate::ui::focus::SONGS`], where the focus goes each time the page shows and on `showMainBrowser`. `startSearch`
//! (Ctrl+F) shows the bar while the focus is inside the browser and no popup, name field or dialog is open; Escape
//! hides it, else stops select mode, before the menu closes ([`SongsTab::escape`]). Each showing of the page resets
//! the search. A non-empty query lists the songs below the open folder, recursively (the side browser's rule,
//! [`crate::ui::search_bar::Walk`]), with the folder's path from `My Songs` under the name. The bar's browser rect is
//! the content left of the big circles' column, so the bar stops short of them.
//!
//! A secondary tap (right click) on a row enters select mode, selects the row and opens the ≡ menu at the pointer.
//!
//! Preview (#106, a Honeydew addition): a tap on an audio file shows the sample pickers' strip
//! ([`crate::ui::picker_preview::SampleStrip`]) under the list, which shrinks by its height: the file's name, then, once
//! the app decoded it ([`MainMenuAction::Preview`], [`SongsPreview::decoded`]), its waveform, playing once from the
//! start on the preview player. Honeydew change (#123, #130; #106's tap also selected it): the tap selects
//! nothing, and a second tap on the file stops it; a long press selects it (select mode, below). In select mode a tap
//! that selects an audio file previews it and one that unselects it stops it. A new pick, the folder read again
//! (another folder, a file action, the menu opening) and leaving SONGS stop it; the strip's own play button and
//! waveform work as in the pickers. A `.mid` tap still opens it as a song.
//!
//! Touch (#72, after Android reports): a long press on a row ([`gesture::long_press`]) enters select
//! mode and selects the row, without the menu (egui's own long touch opens none either); taps then add or remove rows. In select mode a bar under the list shows
//! `N selected` and the ≡ menu's enabled actions as buttons ([`BAR_H`]), wrapping into more lines when they do not fit.
//! `Delete` of more than one item asks first (`Move N items to Recently Deleted?`).
//!
//! [`MainMenu::show_render`](super::MainMenu::show_render) opens the user folder's folder that holds a render
//! (`My Tracks`), the render current: the render message's `Open My Tracks`.
//!
//! The ≡ menu has the file actions that apply to songs, archives and folders ([`file_ops`]); `Insert at playhead` never
//! does. `Send to playlist` is there while the selection holds audio files (#106): it is
//! [`MainMenuAction::SendToPlaylist`] of those, which the app makes as files dropped off the playlist are made (a new
//! audio track for each, its clip at the playhead, one undo step), closing the menu. `Unzip` is there while exactly one
//! archive is selected:
//! it is [`MainMenuAction::Unzip`], which the app does, and the list is read again once it has. `Create folder` and
//! `Rename` ask for the name in a field under the title (`Enter folder name`, `Enter name`): Enter does it, Escape or a
//! click elsewhere drops it. `Delete` copies into `Recently Deleted` (at its place below the user folder) and removes
//! the item; the bin is listed by the root once it exists and is a place, never part of a selection. Its breadcrumb
//! reads `Recently Deleted (automatically deleted after 30 days)`, shortened in the middle when the trail is wider than
//! its line. `Restore` puts an item back at its original place. `Delete permanently` asks first. A failure shows its
//! message. The folder is read again after every action.
//!
//! On the web `Export` downloads each song, and is disabled while a folder is selected (the browser cannot download
//! a folder); `Show in file browser...` is left out there, as there is no file manager. A phone's menu ends in `Send`
//! (#72), the selected files to the system's share sheet, disabled while a folder is selected.
//!
//! `New` opens its menu: `Empty`, the header `Templates`, then the template names in byte order ([`all_templates`]):
//! our factory's `Templates` folder ([`crate::content::factory`]) and, with imported content in the content folder
//! ([`crate::project_files::CONTENT_FOLDER`]), its templates ([`SongLibrary::templates`]); a name both have is listed
//! once, as ours. A template is [`MainMenuAction::NewFromTemplate`] of its file. Without any template `New` asks for
//! the empty song at once (a menu of `Empty` alone is no choice). The empty song (`New`, or `Empty`) comes through the
//! Song options dialog ([`SongOptionsDialog`]), drawn over the screen: `OK` makes it with the options, `Cancel` or
//! Escape makes none.
//!
//! `Import` opens its menu, `Import file`, `Import several files` (any number at once, into the library by their types) and
//! `Import folder`, where a folder can be imported ([`IMPORT_FOLDER`]);
//! on the web it picks a file at once.
//!
//! With imported content in the content folder the root also lists its demo songs as the read-only folder
//! [`super::library::DEMO_SONGS`] (the library refuses any change in it).

mod desk;

use std::cmp::Ordering;
use std::path::{Path, PathBuf};

use eframe::egui::text::{CCursor, CCursorRange};
use eframe::egui::text_edit::TextEditState;
use eframe::egui::{Context, Id, Pos2, Rect, Ui};

use super::MainMenuAction;
use super::file_ops::{FILE_MANAGER, FileActions, MenuState, Moved, Opt, Step, options_menu};
use super::library::{BIN_DAYS, RECENTLY_DELETED, SONGS_FOLDER, SongEntry, SongLibrary};
use crate::content::{self, Factory};
use crate::project_files::is_audio;
use crate::sample_cache::Waveform;
use crate::ui::UiCtx;
use crate::ui::focus;
use crate::ui::picker_preview::{Play, SampleStrip};
use crate::ui::popup::{self, PopupItem};
use crate::ui::scroller::Scroller;
use crate::ui::search_bar::{Found, SearchBar, Walk};
use crate::ui::song_options::{SongOptionsAction, SongOptionsDialog};

// Sizes in U.
/// The longest name, in characters.
const TEXT_LIMIT: usize = 255;

/// `Import` has a menu with `Import folder`: everywhere but the web, which picks no folders to copy.
const IMPORT_FOLDER: bool = cfg!(not(target_arch = "wasm32"));

/// The `Sort` menu's orderings, as in the file browsers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sort {
    #[default]
    AZ,
    ZA,
    /// The most recently changed first.
    Recent,
}

impl Sort {
    const ALL: [Sort; 3] = [Sort::AZ, Sort::ZA, Sort::Recent];

    /// Its stored `SongBrowserOrdering`: its place in the menu.
    pub fn id(self) -> u8 {
        self as u8
    }

    /// The ordering stored as `id`, if any.
    pub fn from_id(id: u8) -> Option<Self> {
        Self::ALL.get(usize::from(id)).copied()
    }

    fn label(self) -> &'static str {
        match self {
            Sort::AZ => "A-Z",
            Sort::ZA => "Z-A",
            Sort::Recent => "Recent",
        }
    }
}

/// The rows to show: the entries whose name holds `query` (ignoring case), folders first, then songs, each group in
/// `sort` order. Names compare without case, then byte by byte. The library folders (Honeydew change, #144) come after
/// the user folder's own, in the order added.
pub fn visible<'a>(entries: &'a [SongEntry], sort: Sort, query: &str) -> Vec<&'a SongEntry> {
    let query = query.to_lowercase();
    let mut rows: Vec<_> = entries
        .iter()
        .filter(|e| e.name.to_lowercase().contains(&query))
        .collect();
    let roots = super::library::library_folders();
    let root = |e: &SongEntry| roots.iter().position(|r| *r == e.path);
    rows.sort_by(|a, b| {
        let folders = b
            .is_folder
            .cmp(&a.is_folder)
            .then_with(|| root(a).cmp(&root(b)));
        folders.then_with(|| match sort {
            Sort::AZ => by_name(a, b),
            Sort::ZA => by_name(b, a),
            Sort::Recent => b.recency.cmp(&a.recency).then_with(|| by_name(a, b)),
        })
    });
    rows
}

/// The name field of `Create folder` or `Rename`.
struct Prompt {
    /// What `Rename` renames; `None`: `Create folder`.
    rename: Option<SongEntry>,
    text: String,
    /// Just opened: the field takes the keyboard focus.
    focus: bool,
}

impl Prompt {
    fn new(rename: Option<SongEntry>, text: String) -> Self {
        Self {
            rename,
            text,
            focus: true,
        }
    }

    /// The cursor at the end of the name as the field opens, not where the last name field left it.
    fn caret(&self, ctx: &Context, field: Id) {
        if self.focus {
            let mut state = TextEditState::load(ctx, field).unwrap_or_default();
            let end = CCursor::new(self.text.chars().count());
            state.cursor.set_char_range(Some(CCursorRange::one(end)));
            state.store(ctx, field);
        }
    }

    /// The text-input box's title.
    fn title(&self) -> &'static str {
        match self.rename {
            Some(_) => "Enter name",
            None => "Enter folder name",
        }
    }
}

/// The `Sort` menu, the current order highlighted.
fn sort_menu(current: Sort) -> Vec<PopupItem<Sort>> {
    Sort::ALL
        .into_iter()
        .enumerate()
        .map(|(row, sort)| PopupItem {
            current: sort == current,
            ..PopupItem::new(sort, 0, row, sort.label())
        })
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Popup {
    Sort,
    Options,
    /// `New`'s menu, over [`SongsTab::templates`].
    New,
    /// `Import`'s menu ([`IMPORT_FOLDER`]).
    Import,
}

/// `New`'s menu: `Empty`, the header `Templates`, then the `templates`; an item holds the index of
/// the template it opens (`None`: the empty song).
fn new_menu(templates: &[SongEntry]) -> Vec<PopupItem<Option<usize>>> {
    let head = [
        PopupItem::new(None, 0, 0, "Empty"),
        PopupItem::header(0, 1, "Templates"),
    ];
    let templates = templates.iter().enumerate();
    let templates = templates.map(|(i, t)| PopupItem::new(Some(i), 0, i + 2, t.name.clone()));
    head.into_iter().chain(templates).collect()
}

/// `New`'s templates: the `.songtmpl` files of our factory's `Templates` folder, then the library's
/// ([`SongLibrary::templates`], the Original Content's), each named by its stem, in byte order. A name that both have
/// is ours (the menu lists it once).
pub(super) fn all_templates(factory: &Factory, library: &dyn SongLibrary) -> Vec<SongEntry> {
    let folder = Path::new(content::ROOT).join(content::TEMPLATES);
    let ours = factory.list(Some(&folder)).unwrap_or_default();
    let mut all: Vec<SongEntry> = (ours.into_iter().filter(|e| !e.is_folder))
        .filter_map(|e| {
            let name = e.name.strip_suffix(".songtmpl")?.to_owned();
            Some(SongEntry { name, ..e })
        })
        .collect();
    for theirs in library.templates() {
        if all.iter().all(|t| t.name != theirs.name) {
            all.push(theirs);
        }
    }
    all.sort_by(|a, b| a.name.as_bytes().cmp(b.name.as_bytes()));
    all
}

/// SONGS' preview of an audio file (#106): the sample strip under the list, and what it asks of the preview player.
#[derive(Default)]
pub struct SongsPreview {
    /// The file and its strip, while it shows.
    strip: Option<(PathBuf, SampleStrip)>,
    /// What a strip that went asked for, until taken.
    plays: Vec<Play>,
}

impl SongsPreview {
    /// Shows `path`'s strip, its name only until the app decoded it; one playing stops.
    fn pick(&mut self, path: &Path) {
        self.end();
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        self.strip = Some((path.to_owned(), SampleStrip::new(name.into_owned(), None)));
    }

    /// `path`'s decode got further (`wave`, with about `whole` frames still to come) or landed (`whole` `None`; `wave`
    /// `None`: it does not decode): its strip, if it still shows, plays it, from the start or on from where it is
    /// ([`SampleStrip::grow`]).
    pub fn decoded(&mut self, path: &Path, wave: Option<Waveform>, whole: Option<usize>) {
        if let Some((shown, strip)) = &mut self.strip
            && shown == path
        {
            strip.grow(wave, whole);
        }
    }

    /// The strip goes, stopped.
    pub fn end(&mut self) {
        if let Some((_, mut strip)) = self.strip.take() {
            strip.stop();
            self.plays.extend(strip.take_plays());
        }
    }

    /// The strip stops, if it plays (Play started the song).
    pub fn stop(&mut self) {
        if let Some((_, strip)) = &mut self.strip {
            strip.stop();
        }
    }

    /// What to send to the preview player since the last call, in order.
    pub fn take_plays(&mut self) -> Vec<Play> {
        let mut plays = std::mem::take(&mut self.plays);
        if let Some((_, strip)) = &mut self.strip {
            plays.extend(strip.take_plays());
        }
        plays
    }

    /// The decoded sample the strip plays.
    pub fn data(&self) -> Option<std::sync::Arc<honeydew_audio::sample::SampleData>> {
        Some(self.strip.as_ref()?.1.wave.as_ref()?.data.clone())
    }
}

/// Where SONGS was left: its folders, the top above `My Songs`, the scroll and the current song.
type Place = (Vec<SongEntry>, Option<PathBuf>, f32, Option<PathBuf>);

/// What a frame of the list gathered, for [`SongsTab::settle`].
struct Tail {
    /// What `Select all` selects.
    all: Vec<PathBuf>,
    /// The tapped row, the folders above it for a found one, and whether it is one.
    clicked: Option<(SongEntry, Vec<SongEntry>, bool)>,
    /// The row held or right clicked, and where its menu opens.
    context: Option<(PathBuf, Option<Pos2>)>,
    /// Select mode's key that was tapped.
    bar_pick: Option<Opt>,
    /// The name field ended: with `Enter`, or dropped.
    commit: Option<bool>,
}

/// The SONGS tab's state.
#[derive(Default)]
pub(super) struct SongsTab {
    /// The folders opened from the root, outermost first.
    folders: Vec<SongEntry>,
    /// Above `My Songs` (#73): the user folder ([`SongLibrary::user_folder`]) the folders are opened from, the top.
    up: Option<PathBuf>,
    /// The open folder's entries, read once; `None` reads them again.
    listing: Option<Vec<SongEntry>>,
    /// The search's songs below the open folder, walked once a query needs them, until the folder is read again.
    found: Option<Vec<Found>>,
    /// The list's order: the caller keeps it as `SongBrowserOrdering` ([`super::MainMenu::show`]).
    pub(super) sort: Sort,
    search: SearchBar,
    /// The frame the page last drew in: a gap means it shows anew.
    drawn: Option<u64>,
    /// The selected rows' paths while in select mode.
    pub(super) selection: Option<Vec<PathBuf>>,
    /// The row picked only for its own menu (its key in the app's look): no select mode, and none once the menu closes.
    single: bool,
    /// The way the page last went, for its slide: into a folder (1) or out of it (-1).
    way: f32,
    /// What the app's look shows of the song that is open: its name, and its length and tempo.
    pub(super) song: (String, String),
    /// How far the list is scrolled up, in points, and its touch and fling ([`scroll`]).
    scroll: f32,
    kinetic: Scroller,
    /// The open popup and the point it is centred on.
    popup: Option<(Popup, Pos2)>,
    /// The name field, while `Create folder` or `Rename` asks.
    prompt: Option<Prompt>,
    /// The ≡ menu's clipboard, `Delete permanently`'s question and what moved.
    actions: FileActions,
    /// The song templates `New`'s menu offers, read as it opens.
    templates: Vec<SongEntry>,
    /// Where `New`'s menu reads our templates: `None`, [`crate::content::factory`].
    pub(super) factory: Option<&'static Factory>,
    /// The Song options dialog, while it asks for a new empty song.
    new_song: Option<SongOptionsDialog>,
    /// The song last opened from the list: the current row, or the folder holding it.
    current: Option<PathBuf>,
    /// `Delete` of several items, waiting for its question's answer.
    deleting: Option<Vec<SongEntry>>,
    /// The preview of a tapped audio file (#106).
    pub(super) preview: SongsPreview,
}

impl SongsTab {
    /// The open folder, `None` at the root (`My Songs`).
    pub(super) fn folder(&self) -> Option<&std::path::Path> {
        (self.folders.last().map(|f| f.path.as_path())).or(self.up.as_deref())
    }

    /// Sets the list's order: its menu's pick, or the stored `SongBrowserOrdering`, which `Restore default settings`
    /// may change. A new one drops the search's results, walked in the old order, so they follow it.
    pub(super) fn set_sort(&mut self, sort: Sort) {
        if std::mem::replace(&mut self.sort, sort) != sort {
            self.found = None;
        }
    }

    /// Reads the open folder again on the next frame.
    pub(super) fn refresh(&mut self) {
        self.listing = None;
    }

    /// Paints the tab in `area` and handles its input.
    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        area: Rect,
        library: &mut dyn SongLibrary,
    ) -> Option<MainMenuAction> {
        let id = Id::new("main_menu_songs");
        let ctx = ui.ctx().clone();
        // Each showing of the page (the menu opening on it, or its tab coming back) resets the search and moves the
        // focus into the list.
        let frame = ctx.cumulative_frame_nr();
        // Issue #131: a song load resets the menu, but SONGS opens where it was left (its folders,
        // scroll and current song), kept in egui's memory while the app runs.
        let place = id.with("place");
        if self.drawn.is_none()
            && let Some(kept) = ctx.data(|d| d.get_temp::<Place>(place))
        {
            (self.folders, self.up, self.scroll, self.current) = kept;
        }
        let kept: Place = (
            self.folders.clone(),
            self.up.clone(),
            self.scroll,
            self.current.clone(),
        );
        ctx.data_mut(|d| d.insert_temp(place, kept));
        if self.drawn.is_none_or(|f| frame > f + 1) {
            self.search = SearchBar::default();
            focus::enter(&ctx, Id::new(focus::SONGS));
        }
        self.drawn = Some(frame);
        let (browser_id, field) = (id.with("browser"), id.with("search"));
        let modal = self.popup.is_some() || self.prompt.is_some() || self.new_song.is_some();
        if !modal && self.search.start_key(&ctx, browser_id, field) {
            self.searched();
            // The field is always there and takes the keyboard itself.
            ctx.memory_mut(|mem| mem.request_focus(field));
        }
        if self.listing.is_none() {
            self.preview.end();
            let folder = self.folder();
            // An unreadable folder shows as empty.
            self.listing = Some(library.list(folder).unwrap_or_default());
            self.found = None;
        }
        // `Recently Deleted` and `Unzipped songs`: places, never selected; the menu changes inside the bin.
        let places = library.places();
        let trash = library.trash();
        let in_trash = self
            .folders
            .first()
            .is_some_and(|f| trash.as_ref() == Some(&f.path));

        let seen = desk::Seen { places, in_trash };
        self.show_desk(ui, cx, area, library, &seen)
    }

    /// The step back out of the open folder; above `My Songs` the user folder.
    fn go_back(&mut self, library: &dyn SongLibrary) {
        if self.folders.pop().is_none() {
            self.up = library.user_folder();
        }
        self.open_folder_changed();
        self.way = -1.0;
    }

    /// `New` was tapped at `at`: its menu, or without a template the empty song's options at once.
    fn ask_new(&mut self, at: Pos2, library: &dyn SongLibrary) {
        let factory = self.factory.unwrap_or_else(content::factory);
        self.templates = all_templates(factory, library);
        match self.templates.is_empty() {
            true => self.new_song = Some(SongOptionsDialog::default()),
            false => self.popup = Some((Popup::New, at)),
        }
    }

    /// Does what the frame's taps ask for (`tail`), then shows the open menu and the Song options dialog over everything.
    #[allow(clippy::too_many_arguments)]
    fn settle(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        area: Rect,
        library: &mut dyn SongLibrary,
        seen: &desk::Seen,
        tail: Tail,
        mut action: Option<MainMenuAction>,
    ) -> Option<MainMenuAction> {
        let id = Id::new("main_menu_songs");
        let is_place = |path: &Path| seen.places.iter().any(|p| p == path);
        let in_trash = seen.in_trash;
        let Tail {
            all,
            clicked,
            context,
            bar_pick,
            commit,
        } = tail;
        // Honeydew change (#123, #130): a tap previews an audio file and a second one stops it, selecting nothing;
        // in select mode one that selects it previews it and one that unselects it stops.
        let tapped = (clicked.as_ref())
            .filter(|(e, ..)| !e.is_folder && is_audio(&e.path))
            .map(|(e, ..)| e.path.clone());
        if let Some((entry, folders, found)) = clicked {
            if self.selection.is_some() && !is_place(&entry.path) {
                let selection = self.selection.get_or_insert_default();
                if let Some(at) = selection.iter().position(|p| *p == entry.path) {
                    selection.remove(at);
                } else {
                    selection.push(entry.path);
                }
            } else if entry.is_folder {
                self.folders.extend(folders);
                // `My Songs` from above it is the root again, with its places.
                if self.up.is_some()
                    && self.folders.first().map(|f| f.path.as_path()) == library.root()
                {
                    self.up = None;
                    self.folders.remove(0);
                }
                self.open_folder_changed();
                self.way = 1.0;
                // A found folder ends the search.
                if found {
                    self.search.end();
                }
            } else if !crate::project_files::is_project(&entry.path) {
                // Any other file that opens no song: a tap selects it, for its actions.
                if !is_audio(&entry.path) {
                    self.selection = Some(vec![entry.path]);
                }
            } else {
                self.current = Some(entry.path.clone());
                action = Some(MainMenuAction::Open(entry.path));
            }
        }
        if let Some(path) = tapped {
            let shown = self.preview.strip.as_ref().is_some_and(|(p, _)| *p == path);
            let play = (self.selection.as_ref()).map_or(!shown, |s| s.contains(&path));
            if play {
                self.preview.pick(&path);
                action = Some(MainMenuAction::Preview(path));
            } else if shown {
                self.preview.end();
            }
        }
        // A secondary tap or a long press: select mode with the row selected; a secondary tap also opens the ≡ menu at
        // the pointer.
        if let Some((path, at)) = context {
            let selection = self.selection.get_or_insert_default();
            if !selection.contains(&path) {
                selection.push(path);
            }
            if let Some(at) = at {
                self.popup = Some((Popup::Options, at));
            }
        }
        if let Some(opt) = bar_pick {
            action = self.apply(opt, library, all.clone()).or(action);
        }

        // Popups last, over everything.
        if let Some((kind, at)) = self.popup {
            let ctx = ui.ctx().clone();
            let close = match kind {
                Popup::New => {
                    let items = new_menu(&self.templates);
                    let result = popup::show(&ctx, id.with("new"), at, area, &items, cx);
                    match result.selected {
                        Some(Some(i)) => {
                            let path = self.templates[i].path.clone();
                            action = Some(MainMenuAction::NewFromTemplate(path));
                        }
                        Some(None) => self.new_song = Some(SongOptionsDialog::default()),
                        None => {}
                    }
                    result.close
                }
                Popup::Import => {
                    let items = [
                        PopupItem::new(0_u8, 0, 0, "Import file"),
                        PopupItem::new(1_u8, 0, 1, "Import several files"),
                        PopupItem::new(2_u8, 0, 2, "Import folder"),
                    ];
                    let result = popup::show(&ctx, id.with("import"), at, area, &items, cx);
                    action = match result.selected {
                        Some(0) => Some(MainMenuAction::Import),
                        Some(1) => Some(MainMenuAction::ImportFiles),
                        Some(_) => Some(MainMenuAction::ImportFolder),
                        None => action,
                    };
                    result.close
                }
                Popup::Sort => {
                    let result =
                        popup::show(&ctx, id.with("sort"), at, area, &sort_menu(self.sort), cx);
                    if let Some(sort) = result.selected {
                        self.set_sort(sort);
                    }
                    result.close
                }
                Popup::Options => {
                    let mut items = options_menu(self.menu_state(library, in_trash));
                    if self.single {
                        // One row's own menu: what is the folder's stands in the folder's.
                        use Opt::{CreateFolder, Paste, SelectAll};
                        let own = |i: &PopupItem<Opt>| {
                            !matches!(i.id, Some(SelectAll | CreateFolder | Paste))
                        };
                        items.retain(own);
                        (items.iter_mut().enumerate()).for_each(|(row, item)| item.row = row);
                    }
                    let result = popup::show(&ctx, id.with("options"), at, area, &items, cx);
                    if let Some(opt) = result.selected {
                        action = self.apply(opt, library, all).or(action);
                    }
                    // The menu of one row's own key leaves no row picked.
                    if result.close && std::mem::take(&mut self.single) {
                        self.selection = None;
                    }
                    result.close
                }
            };
            if close {
                self.popup = None;
                ctx.request_repaint();
            }
        }
        if let Some(enter) = commit
            && let Some(prompt) = self.prompt.take()
            && enter
            && !prompt.text.trim().is_empty()
        {
            let dir = self.open_dir(library);
            let renaming = prompt.rename.as_ref();
            let done = (self.actions).name(renaming, &prompt.text, dir.as_deref(), library);
            action = self.changed(done).or(action);
        }
        // The Song options dialog, over everything.
        let screen = ui.max_rect();
        if let Some(dialog) = &mut self.new_song {
            match dialog.show(ui, cx, screen) {
                Some(SongOptionsAction::Ok(options)) => {
                    self.new_song = None;
                    action = Some(MainMenuAction::NewSong(options));
                }
                Some(SongOptionsAction::Cancel) => self.new_song = None,
                None => {}
            }
        }
        action
    }

    /// The search bar showed or hid (`startSearch`, a `Search` tap): select mode is left and the list refreshes.
    fn searched(&mut self) {
        self.selection = None;
        self.scroll_home();
    }

    /// Escape in the browser: empties the search (leaving select mode, the focus on its place), else
    /// stops select mode. Returns whether it did either; if not, the menu closes.
    pub(super) fn escape(&mut self, ctx: &eframe::egui::Context) -> bool {
        if self.search.shown() {
            // Nor does its text come back: the field on the page is empty now.
            self.search.restore("");
            self.search.end();
            self.scroll_home();
            // The search field's place stays the focus: `startSearch` works from there.
            focus::move_to(ctx, Id::new("main_menu_songs").with("search"));
        } else if self.selection.is_none() {
            return false;
        }
        self.selection = None;
        true
    }

    /// What the ≡ menu (and select mode's bar) depends on; `in_trash`: the open folder is in the bin.
    fn menu_state(&self, library: &dyn SongLibrary, in_trash: bool) -> MenuState {
        let picked = self.picked();
        MenuState {
            selected: picked.len(),
            archive: matches!(&picked[..], [e] if e.is_archive()),
            // `Convert to FLAC` needs the pickers' loading screen.
            wav: false,
            audio: picked.iter().any(|e| !e.is_folder && is_audio(&e.path)),
            in_trash,
            paste: self.actions.can_paste(),
            export: !cfg!(mobile)
                && (cfg!(not(target_arch = "wasm32")) || picked.iter().all(|e| !e.is_folder)),
            reveal: FILE_MANAGER,
            // Original content (`Demo Songs`): what would change it is dimmed.
            // The user folder's top holds the app's files: nothing is made or pasted there.
            locked_folder: (self.open_dir(library)).is_some_and(|d| library.read_only(&d))
                || self.up.is_some() && self.folders.is_empty(),
            locked_picked: picked.iter().any(|e| library.read_only(&e.path)),
            // A library folder's file has no document to share (Honeydew change, #144).
            send: cfg!(mobile).then(|| {
                let shared = |e: &SongEntry| super::library::library_root_of(&e.path).is_none();
                picked.iter().all(|e| !e.is_folder && shared(e))
            }),
            ..MenuState::default()
        }
    }

    /// The selected rows, in the folder's order, or the search's.
    fn picked(&self) -> Vec<SongEntry> {
        let Some(selection) = &self.selection else {
            return Vec::new();
        };
        let found = self
            .found
            .as_deref()
            .filter(|_| !self.search.query().is_empty());
        let entries: Vec<&SongEntry> = match found {
            Some(found) => found.iter().map(|f| &f.entry).collect(),
            None => self.listing.iter().flatten().collect(),
        };
        (entries.into_iter())
            .filter(|e| selection.contains(&e.path))
            .cloned()
            .collect()
    }

    /// The search's songs below the open folder ([`Walk`]): each folder in the page's order, the path from `My Songs`.
    fn walk(&self, library: &dyn SongLibrary) -> Vec<Found> {
        let ordered = |entries: &[SongEntry]| -> Vec<SongEntry> {
            visible(entries, self.sort, "")
                .into_iter()
                .cloned()
                .collect()
        };
        let list = |folder: &Path| ordered(&library.list(Some(folder)).unwrap_or_default());
        let names = self.folders.iter().map(|f| f.name.as_str());
        let place: Vec<&str> = std::iter::once(self.top()).chain(names).collect();
        let mut walk = Walk::skipping(library.trash());
        let rows = ordered(self.listing.as_deref().unwrap_or_default());
        walk.add(&list, rows, &place.join("/"));
        walk.found
    }

    /// The open folder, the library's root at the root.
    fn open_dir(&self, library: &dyn SongLibrary) -> Option<PathBuf> {
        self.folder().or(library.root()).map(Path::to_owned)
    }

    /// Does the ≡ menu's `opt` on the selection; `all` is what `Select all` selects.
    fn apply(
        &mut self,
        opt: Opt,
        library: &mut dyn SongLibrary,
        all: Vec<PathBuf>,
    ) -> Option<MainMenuAction> {
        let dir = self.open_dir(library);
        if opt == Opt::Unzip {
            // The ≡ menu offers it for exactly one archive.
            let picked = self.picked();
            return match &picked[..] {
                [e] if e.is_archive() => Some(MainMenuAction::Unzip(e.path.clone())),
                _ => None,
            };
        }
        let picked = self.picked();
        if opt == Opt::SendToPlaylist {
            let files = picked
                .into_iter()
                .filter(|e| !e.is_folder && is_audio(&e.path));
            return Some(MainMenuAction::SendToPlaylist(
                files.map(|e| e.path).collect(),
            ));
        }
        if opt == Opt::Delete && picked.len() > 1 {
            let question = format!("Move {} items to {RECENTLY_DELETED}?", picked.len());
            self.deleting = Some(picked);
            return Some(MainMenuAction::ConfirmDelete(question));
        }
        match self.actions.apply(opt, picked, dir, library) {
            Step::SelectAll => self.selection = Some(all),
            Step::Nothing => {}
            Step::Ask(rename, text) => self.prompt = Some(Prompt::new(rename, text)),
            Step::Confirm(question) => return Some(MainMenuAction::ConfirmDelete(question)),
            Step::Changed(done) => return self.changed(done),
            // An export may write into the folder; the selection stays.
            Step::Kept(done) => {
                self.listing = None;
                return done.err().map(MainMenuAction::Message);
            }
        }
        None
    }

    /// `Delete permanently`'s question, or that of a `Delete` of several, was answered: `yes` removes what it asked
    /// about.
    pub(super) fn delete_answered(
        &mut self,
        yes: bool,
        library: &mut dyn SongLibrary,
    ) -> Option<MainMenuAction> {
        if let Some(picked) = self.deleting.take() {
            let dir = self.open_dir(library);
            let step = yes.then(|| self.actions.apply(Opt::Delete, picked, dir, library));
            return match step {
                Some(Step::Changed(done)) => self.changed(done),
                _ => None,
            };
        }
        let done = self.actions.answered(yes, library)?;
        self.changed(done)
    }

    /// Opens the user folder's folder that holds `file` (`My Tracks`, for a render) from its top, with `file` current.
    pub(super) fn show_render(&mut self, file: &Path, library: &dyn SongLibrary) {
        let user = library.user_folder();
        let listed = user.as_deref().and_then(|u| library.list(Some(u)).ok());
        let place =
            (listed.into_iter().flatten()).find(|e| e.is_folder && file.starts_with(&e.path));
        self.up = place.as_ref().and(user);
        self.folders = place.into_iter().collect();
        self.current = Some(file.to_owned());
        self.selection = None;
        self.open_folder_changed();
    }

    /// What the file actions moved (`Some` where to) or deleted since the last call, oldest first.
    pub(super) fn take_moves(&mut self) -> Vec<Moved> {
        self.actions.take_moves()
    }

    /// An action ran that may have changed the folder: read it again and select nothing. A failure becomes its
    /// message.
    fn changed(&mut self, done: Result<(), String>) -> Option<MainMenuAction> {
        self.listing = None;
        if let Some(selection) = &mut self.selection {
            selection.clear();
        }
        done.err().map(MainMenuAction::Message)
    }

    /// The list back at its top, a fling stopped.
    fn scroll_home(&mut self) {
        (self.scroll, self.kinetic) = (0.0, Scroller::default());
    }

    /// The open folder changed: read it, from the top.
    fn open_folder_changed(&mut self) {
        self.listing = None;
        self.scroll_home();
        if let Some(selection) = &mut self.selection {
            selection.clear();
        }
    }

    /// The folders above the open one, from the root: empty at the root. In the bin the first is `Recently Deleted
    /// (automatically deleted after 30 days)` in place of the bin's own name and `My Songs`.
    fn breadcrumb(&self, in_trash: bool) -> String {
        let Some((_, above)) = self.folders.split_last() else {
            return String::new();
        };
        let (first, below) = match in_trash {
            true => (bin_crumb(), above.get(1..).unwrap_or_default()),
            false => (self.top().to_owned(), above),
        };
        std::iter::once(first.as_str())
            .chain(below.iter().map(|f| f.name.as_str()))
            .collect::<Vec<_>>()
            .join(" / ")
    }

    /// The open folder's name.
    fn title(&self) -> &str {
        self.folders.last().map_or(self.top(), |f| &f.name)
    }

    /// Where the folders are opened from: `My Songs`, or the user folder above it.
    fn top(&self) -> &'static str {
        match self.up {
            Some(_) => crate::APP_NAME,
            None => SONGS_FOLDER,
        }
    }
}

/// The bin's breadcrumb.
pub(crate) fn bin_crumb() -> String {
    format!("{RECENTLY_DELETED} (automatically deleted after {BIN_DAYS} days)")
}

/// Names without case first, then byte by byte, so that the order is total.
fn by_name(a: &SongEntry, b: &SongEntry) -> Ordering {
    a.name
        .to_lowercase()
        .cmp(&b.name.to_lowercase())
        .then_with(|| a.name.cmp(&b.name))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, is_folder: bool, recency: u64) -> SongEntry {
        SongEntry {
            name: name.to_owned(),
            path: PathBuf::from(format!("/songs/{name}")),
            is_folder,
            recency,
        }
    }

    fn sample() -> Vec<SongEntry> {
        vec![
            entry("beta.flm", false, 30),
            entry("Alpha.flm", false, 10),
            entry("Demo songs", true, 5),
            entry("Gamma.flm", false, 20),
            entry("Archive", true, 40),
        ]
    }

    fn names(rows: &[&SongEntry]) -> Vec<String> {
        rows.iter().map(|e| e.name.clone()).collect()
    }

    #[test]
    fn folders_come_first_then_songs_in_the_chosen_order() {
        let entries = sample();
        assert_eq!(
            names(&visible(&entries, Sort::AZ, "")),
            [
                "Archive",
                "Demo songs",
                "Alpha.flm",
                "beta.flm",
                "Gamma.flm"
            ]
        );
        assert_eq!(
            names(&visible(&entries, Sort::ZA, "")),
            [
                "Demo songs",
                "Archive",
                "Gamma.flm",
                "beta.flm",
                "Alpha.flm"
            ]
        );
        assert_eq!(
            names(&visible(&entries, Sort::Recent, "")),
            [
                "Archive",
                "Demo songs",
                "beta.flm",
                "Gamma.flm",
                "Alpha.flm"
            ]
        );
    }

    #[test]
    fn equal_names_without_case_keep_a_fixed_order() {
        let entries = vec![entry("b.flm", false, 0), entry("B.flm", false, 0)];
        assert_eq!(names(&visible(&entries, Sort::AZ, "")), ["B.flm", "b.flm"]);
        assert_eq!(
            names(&visible(&entries, Sort::Recent, "")),
            ["B.flm", "b.flm"]
        );
    }

    #[test]
    fn search_keeps_names_holding_the_query_ignoring_case() {
        let entries = sample();
        assert_eq!(names(&visible(&entries, Sort::AZ, "MA")), ["Gamma.flm"]);
        assert_eq!(
            names(&visible(&entries, Sort::AZ, "a.F")),
            ["Alpha.flm", "beta.flm", "Gamma.flm"]
        );
        assert_eq!(names(&visible(&entries, Sort::AZ, "demo")), ["Demo songs"]);
        assert!(visible(&entries, Sort::AZ, "zzz").is_empty());
    }

    #[test]
    fn the_sort_menu_highlights_the_current_order() {
        let menu = sort_menu(Sort::ZA);
        let cells: Vec<_> = menu
            .iter()
            .map(|i| (i.label.as_ref(), i.row, i.current, i.id))
            .collect();
        assert_eq!(
            cells,
            [
                ("A-Z", 0, false, Some(Sort::AZ)),
                ("Z-A", 1, true, Some(Sort::ZA)),
                ("Recent", 2, false, Some(Sort::Recent)),
            ]
        );
    }

    #[test]
    fn the_breadcrumb_names_the_folders_above_the_open_one() {
        let mut tab = SongsTab::default();
        assert_eq!(
            (tab.breadcrumb(false).as_str(), tab.title()),
            ("", "My Songs")
        );
        tab.folders.push(entry("Demo songs", true, 0));
        assert_eq!(
            (tab.breadcrumb(false).as_str(), tab.title()),
            ("My Songs", "Demo songs")
        );
        tab.folders.push(entry("Old", true, 0));
        assert_eq!(
            (tab.breadcrumb(false).as_str(), tab.title()),
            ("My Songs / Demo songs", "Old")
        );
    }

    /// The bin breadcrumb reads `Recently Deleted (automatically deleted after 30 days)`.
    #[test]
    fn the_bin_breadcrumb_says_how_long_files_are_kept() {
        let note = "Recently Deleted (automatically deleted after 30 days)";
        let mut tab = SongsTab::default();
        tab.folders.push(entry("Recently Deleted", true, 0));
        assert_eq!(
            (tab.breadcrumb(true).as_str(), tab.title()),
            (note, "Recently Deleted")
        );
        // The bin stands in for the root in the trail.
        tab.folders.push(entry("My Songs", true, 0));
        assert_eq!(
            (tab.breadcrumb(true).as_str(), tab.title()),
            (note, "My Songs")
        );
        tab.folders.push(entry("F", true, 0));
        assert_eq!(
            (tab.breadcrumb(true), tab.title()),
            (format!("{note} / My Songs"), "F")
        );
    }
}
