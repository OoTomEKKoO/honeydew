//! The preset picker as the side browser panel: a module's presets, the rack presets, the drum kits or the chord sets,
//! from a root down through folders.
//!
//! - The root lists `My Files`, the user's folder for the scope, then `Default` (the module's init preset; the drum kit
//!   scope's built-in kit; the chord scope's `Major`) in a module, drum kit or chord scope. A rack has no init preset.
//!   Then, after `Recently Deleted` if it is there, the factory folders' folders and presets
//!   ([`PresetPicker::with_factory`]: `My Files, 808, 909, …`): every folder, then every preset, each kind from our own
//!   bank first ([`crate::content`]), then from imported content the user dropped in, folder by folder. They are
//!   read-only: no file action applies in them.
//! - A folder lists its folders, then the scope's preset files by name (the file stem): `A-Z` in the user's files, in
//!   index order (the bytes of their paths) in a factory folder. In a factory folder a folder sharing a listed program's
//!   or preset's name holds its samples, and is left out; in the user's files only a DW program's is (`read`).
//!
//! **Ordering.** At the root: the fixed rows, then the factory folders' folders, then their presets, each factory
//! folder's in index order. Inside `My Files` (and `Recently Deleted`) the rows are `A-Z`; a factory bank keeps the
//! index order, the bytewise path order.
//!
//! Our bank's rows come before imported content's. Where a root row of ours has the name and kind (folder or
//! preset) of an imported content row, ours gives way: the user's own copy of that bank is the one they asked for, and
//! ours stays loadable from songs and templates. A folder and a preset of the same name both list. The `A-Z` compare
//! is natural ([`natural`]: `Grand 2` before `Grand 10`), not the file browser's. The Original Content folder lists as
//! a factory folder, so its rows keep the bytes' order, our stand-in for an index.
//! - Down the left edge: `Search`, which keeps the rows whose name holds the query. No `Sort` (the folder rule above is
//!   the only ordering; the Modules picker's is its own) and no `Filter`.
//! - The header: at the root its title (the module's name, [`RACK_TITLE`], [`DRUMSET_TITLE`] or [`CHORD_SETS_TITLE`]);
//!   inside a folder the Back arrow and the breadcrumb, the root's title then each folder down to the open one, joined
//!   with " | ". Back, Ctrl+Up (`leaveFolder`) go up a folder; at the root the arrow is hidden.
//! - A pick stays picked: the caller may keep the picker open, turn the audition strip on over its row
//!   ([`PresetPicker::audition_on`]) or show the sample strip ([`PresetPicker::set_sample`]). Every list refresh (a
//!   folder entered or left, a search, select mode) turns the audition off and stops the sample. The current row is
//!   the last pick, or, in a folder above it, the folder it was picked through.
//! - [`PresetPicker::in_modules`]: a list shown in the Modules browser's place, in the same panel. Its header has the
//!   Back arrow at its root too, where Back gives [`PickerAction::Back`].
//! - A long press then a drag on an audio file's row drags the file out to the playlist ([`crate::ui::file_drag`]).
//! - A Honeydew addition (#109, #123): each folder and file row ends in its mark ([`Mark`]): a folder's `›`,
//!   a file's extension, an audio file's too.
//!
//! - [`PresetPicker::show_mut`] adds `Select` and the ≡ options menu below them, with the file browser's actions
//!   (SONGS' [`FileActions`]) on the user's files: inside `My Files` and `Recently Deleted`, dimmed at the root, whose
//!   `Default` is no file. A secondary tap (right click) on a row there enters select mode, selects the row and opens
//!   the ≡ menu at the pointer. `Delete` puts a preset into `Recently Deleted` at its place below the user folder; the root
//!   lists that copy of `My Files` as `Recently Deleted` once it exists, where `Restore` and `Delete permanently`
//!   apply. `Create folder` and `Rename` ask for the name in a field over the list; `Delete permanently` asks first,
//!   and a failure shows its message, each in a popup over the panel, which stays open.
//!
//! The caller keeps a [`PresetPicker`] while it is open and loads what [`PresetPicker::show`] returns. A folder is
//! read when it opens, not every frame.
//!
//! **The Instruments picker** ([`PresetPicker::instruments`]) is this picker over the whole user folder and the
//! instrument categories ([`categories`]):
//! - the root lists `My Files`, then the categories; a category lists its presets in index order, unsorted;
//! - `My Files` lists every folder, and the instrument files, `.instr` and audio files ([`categories::EXTS`]), a
//!   `.flmpst` only when its `HEAD` names an instrument other than the Slicer;
//! - folders and presets alike in FontSize 4 (18 pt), as in every side browser;
//! - the left column is `Search`, with `Select` and ≡ only inside `My Files`;
//! - the search lists every folder and preset below the open folder, `My Files`' too at the root (a walk, made once a
//!   search needs it), with their folder's path from the root under the name ([`crate::ui::search_bar::paint_row`]). A
//!   found folder opens through the folders above it, and the search ends. An empty query is the open folder's normal
//!   listing, even with the search bar shown. The path's folders are joined with `/`.
//!
//! Every picker's rows are the side browsers' ([`crate::ui::search_bar::ROW_H`]).
//!
//! Honeydew change (#144, #155, #165): `My Files` ends in the library folders the user added on Android
//! ([`crate::ui::main_menu::library::library_folders`]), after its own rows: places, never selected, and read-only
//! inside, as a factory folder is. The search leaves them out.

use std::cell::OnceCell;
use std::cmp::Ordering;
use std::io;
use std::iter::Peekable;
use std::path::{Path, PathBuf};
use std::str::Chars;

use eframe::egui::{self, Align2, Context, Id, Pos2, Rect, Sense, pos2, vec2};

use crate::content;
use crate::project_files::content::{FOLD_CASE, inside};
use crate::project_files::export::slice;
use crate::project_files::{DWP_EXT, PRESET_EXT, SAMPLE_EXTS, SFZ_EXT, fits, is_audio};
use crate::ui::main_menu::library::RECENTLY_DELETED;
use crate::ui::main_menu::{
    CONVERTING, FILE_MANAGER, FileActions, MenuState, Opt, SongEntry, SongLibrary, Step, bin_crumb,
    options_menu,
};
use crate::ui::modules_browser::{
    self, Chip, Chrome, PanelClick, PanelRow, RowKind, SideButton, SidePanel, crumb_text, layout,
};
use crate::ui::picker_preview::{KeyStrip, Play, SampleStrip, Sound};
use crate::ui::popup::{self, PopupItem, PopupResult};
use crate::ui::sample_tags::{Shape, Tag, TagIndex, shape_of_file};
use crate::ui::search_bar::{Found, Mark, Query, Walk, matching};
use crate::ui::settings_tab::text_key;
use crate::ui::widgets::gear;
use crate::ui::{UiCtx, sheet, views};

/// The root row that opens the user's folder for the scope.
pub const MY_FILES: &str = "My Files";
/// The root row for a module scope's init preset (the module's defaults), the drum kit scope's built-in kit or the chord
/// scope's built-in set.
pub const DEFAULT: &str = "Default";
/// The rack scope's root title (the factory folder's name).
pub const RACK_TITLE: &str = "Rack Presets";
/// The drum kit scope's root title.
pub const DRUMSET_TITLE: &str = "Drumsets";
/// The chord set scope's root title.
pub const CHORD_SETS_TITLE: &str = "Chord Sets";

/// The left buttons: `Search`, then, with the file actions, `Select` and ≡, then `Import` if offered.
/// A key of `Sample type...` and a folder's row in `Move to...`, in U.
const TYPE_KEY: f32 = 1.75;
const MOVE_ROW: f32 = 1.6;
const SELECT: usize = 1;
const OPTIONS: usize = 2;
/// The button that copies a file in from outside ([`PresetPicker::with_import`]).
pub const IMPORT: &str = "Import";

/// What the user did in the picker this frame. A `Close` is the end of it: drop it. After a pick the caller keeps it
/// open or drops it, as its picker's rule says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PickerAction {
    /// `Import` ([`PresetPicker::with_import`]): the caller brings a file in; the picker stays open.
    Import,
    /// The close X, a click outside the panel, or Escape.
    Close,
    /// Back at the root of a list shown in the Modules browser's place ([`PresetPicker::in_modules`]).
    Back,
    /// `Default`: the module's init preset, its defaults; in the drum kit scope, the built-in kit; in the chord scope, the
    /// built-in set.
    Default,
    /// A preset file, by the path its library listed it under: read it with [`SongLibrary::read`].
    Pick(PathBuf),
}

/// The Instruments picker's title.
pub const INSTRUMENTS_TITLE: &str = "Instruments";

/// A second root beside `My Files` ([`PresetPicker::with_root`]).
#[derive(Clone, Debug, PartialEq, Eq)]
struct Extra {
    name: &'static str,
    /// The folder it opens; `None`: there is none, and the row is dimmed.
    path: Option<PathBuf>,
    /// The files it lists, in place of the scope's.
    exts: Vec<&'static str>,
}

/// What a row is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item<'a> {
    /// `My Files`, opening this folder; `None`: there is no user folder, and it is dimmed.
    MyFiles(Option<&'a Path>),
    /// The second root ([`PresetPicker::with_root`]).
    Extra(&'a Extra),
    Default,
    /// `Recently Deleted`: the bin's copy of `My Files`, at this path.
    Bin(&'a Path),
    /// One of the start page's big drawers.
    Place(Drawer),
    /// A folder or a preset of the open folder.
    Entry(&'a SongEntry),
    /// A folder or a preset the search found below the open folder.
    Found(&'a Found),
}

/// The drawers of the sample browser's start page: what the app brings, and the user's own two folders.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Drawer {
    Factory,
    Samples,
    Recordings,
}

impl Drawer {
    const ALL: [Self; 3] = [Self::Factory, Self::Samples, Self::Recordings];

    fn name(self) -> &'static str {
        match self {
            Self::Factory => "FACTORY",
            Self::Samples => "MY SAMPLES",
            Self::Recordings => "RECORDINGS",
        }
    }
}

/// The kinds the folders of `FACTORY` are listed by.
const KINDS: [&str; 4] = ["Drums", "Melodic", "Loops and voices", "Effects"];

/// The kind ([`KINDS`]) of the factory folder `name`.
fn kind_of(name: &str) -> usize {
    use Tag::*;
    let lower = name.to_lowercase();
    if ["loop", "vocal", "voice", "break", "phrase"]
        .iter()
        .any(|w| lower.contains(w))
    {
        return 2;
    }
    match crate::ui::sample_tags::tag_of(name) {
        Some(Kick | Snare | Clap | Hat | Cymbal | Tom | Perc | Sub808) => 0,
        Some(Bass | Lead | Pad | Pluck | Keys | Guitar | Strings | Brass | Synth) => 1,
        Some(Vocal) => 2,
        _ if lower.contains("percussion") || lower.contains("drum") => 0,
        _ => 3,
    }
}

/// A folder with more hits than this is a pack: its hits come after everyone else's in a search.
const PACK_MIN: usize = 6;

/// A sample's folder path without the `My Files/My Samples` every own sample sits under (owner, 12.12.): what is left
/// tells the packs apart. The folder itself, when nothing is left.
fn shorter(place: &str) -> &str {
    match place.strip_prefix("My Files/My Samples/") {
        Some(rest) if !rest.is_empty() => rest,
        _ => place,
    }
}

impl<'a> Item<'a> {
    /// The folder it is, which can have a star.
    fn folder_path(self) -> Option<&'a Path> {
        match self {
            Item::MyFiles(path) => path,
            Item::Extra(extra) => extra.path.as_deref(),
            Item::Entry(e) | Item::Found(Found { entry: e, .. }) => {
                e.is_folder.then_some(e.path.as_path())
            }
            Item::Default | Item::Bin(_) | Item::Place(_) => None,
        }
    }

    /// What its star is given to: a folder or a sound.
    fn starred_path(self) -> Option<&'a Path> {
        self.folder_path().or(self.audio())
    }

    fn name(self) -> &'a str {
        match self {
            Self::MyFiles(_) => MY_FILES,
            Self::Extra(extra) => extra.name,
            Self::Default => DEFAULT,
            Self::Place(place) => place.name(),
            Self::Bin(_) => RECENTLY_DELETED,
            Self::Entry(entry) => &entry.name,
            Self::Found(found) => &found.entry.name,
        }
    }

    /// The audio file it is.
    fn audio(self) -> Option<&'a Path> {
        let path = match self {
            Self::Entry(e) if !e.is_folder => &e.path,
            Self::Found(f) if !f.entry.is_folder => &f.entry.path,
            _ => return None,
        };
        is_audio(path).then_some(path)
    }

    /// A folder row: it opens.
    fn is_folder(self) -> bool {
        match self {
            Self::MyFiles(_) | Self::Extra(_) | Self::Bin(_) | Self::Place(_) => true,
            Self::Entry(e) => e.is_folder,
            Self::Found(f) => f.entry.is_folder,
            Self::Default => false,
        }
    }

    /// Its mark at the row's end ([`Mark`]): a folder's, else its file's extension. `Default` and the picker's own
    /// preset files (`own`, what every plain row there is) have none; an audio file always has its extension (Honeydew
    /// change, #123: the sample picker's own files are audio).
    fn mark(self, own: &str) -> Option<Mark<'a>> {
        let path = match self {
            _ if self.is_folder() => return Some(Mark::Folder),
            Self::Entry(entry) => &entry.path,
            Self::Found(found) => &found.entry.path,
            _ => return None,
        };
        let ext = path.extension()?.to_str()?;
        (is_audio(path) || !ext.eq_ignore_ascii_case(own)).then_some(Mark::Ext(ext))
    }
}

/// What a click asks of the picker.
enum Go {
    Done(PickerAction),
    /// A preset (`None`: `Default`), with the folders it was found in below the open one.
    Pick(Option<PathBuf>, Vec<PathBuf>),
    Nothing,
    Back,
    Open(SongEntry),
    /// A found folder: these folders, outermost first, then the search ends.
    Into(Vec<SongEntry>),
    /// A favourite folder, wherever it lies: the folders down to it.
    Favorite(PathBuf),
    /// The start page's `FACTORY`.
    Factory,
    /// A folder's star comes or goes.
    Star(PathBuf),
    /// Select mode: the row's selection toggles.
    Toggle(PathBuf),
    /// A tap on the header's breadcrumb part: back up to that folder.
    Crumb(usize),
    /// A secondary tap: select mode with the row selected, and the ≡ menu at this point.
    Context(PathBuf, Pos2),
    /// A pack's head: its hits show all or only a few.
    /// A filter chip: its tag toggles.
    Chip(usize),
    /// `Select` toggles select mode.
    Select,
    /// The ≡ menu.
    Options,
    /// The files by name, or the newest first.
    Sort,
    /// A new folder in the open one.
    NewFolder,
    /// Enter in the name field.
    Name,
    /// A row dragged out ([`drag_out`]): nothing more.
    Dragged,
}

/// Where the sample browser stood when it was last drawn: its folder, search, lit chips and scroll. The next one opens
/// there (owner, 12.12.: the browser keeps its last state, closed and opened again too). Not kept in tests, which
/// share one process.
#[cfg(not(test))]
static MEMORY: std::sync::Mutex<Option<Memory>> = std::sync::Mutex::new(None);

#[cfg(not(test))]
struct Memory {
    folders: Vec<SongEntry>,
    query: String,
    tags: Vec<Tag>,
    shapes: Vec<Shape>,
    scroll: f32,
}

impl PresetPicker {
    /// Notes where this picker stands, if it is a sample browser (the one with tag chips).
    fn remember(&self) {
        #[cfg(not(test))]
        if self.tags
            && !self.visiting
            && let Ok(mut memory) = MEMORY.lock()
        {
            *memory = Some(Memory {
                folders: self.folders.clone(),
                query: self.panel.search_text().to_owned(),
                tags: self.tag_on.clone(),
                shapes: self.shape_on.clone(),
                scroll: self.panel.scroll_y,
            });
        }
    }

    /// Goes back to where the last sample browser stood, if there was one.
    #[cfg_attr(test, allow(unused_mut))]
    pub(crate) fn recalled(mut self) -> Self {
        #[cfg(not(test))]
        if self.tags
            && let Ok(memory) = MEMORY.lock()
            && let Some(m) = memory.as_ref()
        {
            self.folders = m.folders.clone();
            self.tag_on = m.tags.clone();
            self.shape_on = m.shapes.clone();
            if !m.query.is_empty() {
                self.panel.restore_search(&m.query);
            }
            self.panel.scroll_y = m.scroll;
        }
        self
    }
}

/// A popup over the panel.
enum Popup {
    /// The ≡ menu, centred on its button.
    Options(Pos2),
    /// A failure's message, with `OK`.
    Message(String),
    /// `Delete permanently`'s question, with `Yes` / `No`.
    Confirm(String),
    /// `Sample type...`: the tags as coloured chips to pick from (the sample picker's).
    Category,
    /// `Move to...`: the user's folders to move the selection into, by name and path.
    MoveTo(PathBuf),
    /// `Find duplicates` is reading the files; a cancel button shows the progress.
    Scan,
    /// The duplicates it found, asked about: `Yes` moves them to `Recently Deleted`.
    Dups(Vec<SongEntry>),
}

/// The open picker's state. Make a fresh one each time it opens.
pub struct PresetPicker {
    /// The root's title.
    title: String,
    /// A sample picker: its rows are tagged by their names (colour stripes), a line of filter chips sits under the
    /// search line, which is always in sight ([`Self::with_tags`]).
    tags: bool,
    /// The tags whose chips are lit: only samples with one of them are listed (folders always).
    tag_on: Vec<Tag>,
    /// It opened for one type of sound ([`Self::for_tag`]).
    visiting: bool,
    /// The user's own tags of samples, over what their names say ([`Self::with_tags`]).
    tag_index: TagIndex,
    /// How many folders the start page's `FACTORY` has, and how much is in each.
    factory_count: String,
    factory_counts: Vec<(PathBuf, String)>,
    /// The folders with a star, by path, in the order they got it, and those of them there are: the start page's
    /// `FAVORITES`.
    favorites: Vec<PathBuf>,
    /// The start page's `FACTORY` is open: at the root its folders stand, by kind.
    in_drawer: bool,
    /// How deep the favourite lies that was opened from the start page: the way back leads there at once.
    jumped: Option<usize>,
    starred: Vec<SongEntry>,
    /// How many sounds lie right in a folder of the start page.
    counts: Vec<(PathBuf, String)>,
    /// The user's files with the newest first, not by name.
    newest: bool,
    /// The same for one-shots and loops; both kinds of filter narrow the list down together.
    shape_on: Vec<Shape>,
    my_files: Option<PathBuf>,
    /// The scope's file types, any of them matched without case.
    exts: Vec<&'static str>,
    /// The root lists `Default`.
    default_row: bool,
    /// Only the presets that load into this module type are listed ([`Self::of_type`]).
    module_type: Option<u16>,
    /// A second root, listing other files ([`Self::with_root`]).
    extra: Option<Extra>,
    /// The factory folders whose folders and presets the root lists after `Default`.
    factory: Vec<PathBuf>,
    /// The root's factory rows, one listing per factory folder, read once; `None` reads them again.
    factory_listing: Option<Vec<Vec<SongEntry>>>,
    /// Display category paths and the real factory folders they merge; preset paths stay unchanged.
    factory_groups: Vec<(PathBuf, Vec<PathBuf>)>,
    /// The folders opened from the root, `My Files` (or `Recently Deleted`) first; empty at the root.
    folders: Vec<SongEntry>,
    /// The open folder's rows, read once; `None` reads them again (at the root: whether the bin is there).
    listing: Option<Vec<SongEntry>>,
    panel: SidePanel,
    /// The bin's copy of `My Files` while it exists, which the root lists (only with the file actions).
    bin: Option<PathBuf>,
    /// The library's bin ([`SongLibrary::trash`]), read with the listing: a folder in it is in the bin, however it
    /// was reached (the Instruments picker's `My Files` › `Recently Deleted`).
    trash: Option<PathBuf>,
    /// The selected rows' paths while in select mode.
    selection: Option<Vec<PathBuf>>,
    /// The ≡ menu's clipboard, question and moves, as SONGS has them. It lives while the picker is open.
    actions: FileActions,
    /// The left edge offers `Import`.
    import: bool,
    /// What `Rename` renames while the name field asks; `None`: `Create folder`.
    renaming: Option<SongEntry>,
    popup: Option<Popup>,
    /// A search left for a found folder: its text, how many folders were open then, and its scroll, so that Back
    /// brings the results back.
    search_return: Option<(String, usize, f32)>,
    /// `Find duplicates` under way.
    scan: Option<Scan>,
    /// An import was asked for: the next change of the folders starts counting [`Self::import_wait`].
    import_pending: bool,
    /// Frames left until the files an import brought are checked for duplicates (each new file starts it over).
    import_wait: u32,
    /// The scroll to give the list once the folder it is read again.
    pending_scroll: Option<f32>,
    /// The last pick, by its path (`None` in it: `Default`): the audition strip's row.
    picked: Option<Option<PathBuf>>,
    /// The folders open at the last pick, from the root down to the one it is in: their rows are current above it.
    picked_in: Vec<PathBuf>,
    /// A list shown in the Modules browser's place ([`Self::in_modules`]).
    nested: bool,
    /// The plays [`Self::set_sample`] made, until they are taken.
    held_plays: Vec<Play>,
    /// The Instruments picker's categories ([`Self::instruments`]); `None`: another picker.
    categories: Option<Vec<categories::Category>>,
    /// The search rows below the open folder, walked once a search needs them, until the folder is read again.
    found: OnceCell<Vec<Found>>,
    /// The folders (as `Found::place`) of the big packs among the search's hits, planned each frame ([`Self::plan_packs`]).
    packs: Vec<String>,
    /// The web: a pick of our bundled content waiting for its download ([`content::web::picked`]).
    download: Option<(PathBuf, content::web::Ticket)>,
    /// Where it keeps its place ([`Self::keep_place`]).
    place: Option<Id>,
    /// The library folders, which `My Files` lists after its own rows, read-only (Honeydew change, #144, #155, #165:
    /// [`crate::ui::main_menu::library::library_folders`]).
    roots: Vec<SongEntry>,
}

/// A `Find duplicates` run: the files still to read, the fingerprints seen (by length and hash) with the first file
/// that had each, and the twins found.
struct Scan {
    todo: Vec<SongEntry>,
    total: usize,
    seen: std::collections::HashMap<(usize, u64), SongEntry>,
    dups: Vec<SongEntry>,
    quiet: bool,
}

/// Where a picker was left: its folders open and its scroll.
type Place = (Vec<SongEntry>, f32);

impl PresetPicker {
    /// A picker for one scope, at its root.
    /// - `title`: the module's display name, [`RACK_TITLE`], [`DRUMSET_TITLE`] or [`CHORD_SETS_TITLE`].
    /// - `my_files`: the user's folder for the scope, which need not exist yet (it lists as empty); `None` dims
    ///   `My Files`.
    /// - `ext`: the scope's preset files, [`crate::project_files::PRESET_EXT`], [`crate::project_files::RACK_EXT`],
    ///   [`crate::project_files::DRUMSET_EXT`] or [`crate::project_files::CHORDS_EXT`], matched without case.
    /// - `default_row`: the root lists `Default` (a module, drum kit or chord set scope).
    pub fn new(
        title: impl Into<String>,
        my_files: Option<PathBuf>,
        ext: &'static str,
        default_row: bool,
    ) -> Self {
        Self {
            title: title.into(),
            tags: false,
            tag_on: Vec::new(),
            visiting: false,
            tag_index: TagIndex::default(),
            factory_count: String::new(),
            factory_counts: Vec::new(),
            favorites: Vec::new(),
            in_drawer: false,
            jumped: None,
            starred: Vec::new(),
            counts: Vec::new(),
            newest: false,
            shape_on: Vec::new(),
            my_files,
            exts: vec![ext],
            default_row,
            module_type: None,
            extra: None,
            factory: Vec::new(),
            factory_listing: None,
            factory_groups: Vec::new(),
            folders: Vec::new(),
            listing: None,
            panel: SidePanel::default(),
            bin: None,
            trash: None,
            selection: None,
            actions: FileActions::default(),
            import: false,
            renaming: None,
            popup: None,
            search_return: None,
            scan: None,
            import_pending: false,
            import_wait: 0,
            pending_scroll: None,
            picked: None,
            picked_in: Vec::new(),
            nested: false,
            held_plays: Vec::new(),
            categories: None,
            found: OnceCell::new(),
            packs: Vec::new(),
            download: None,
            place: None,
            roots: crate::ui::main_menu::library::library_rows(),
        }
    }

    /// The Instruments picker (see the module docs): `My Files` is the whole user folder, then `categories`. Give it
    /// [`INSTRUMENTS_TITLE`], [`categories::EXTS`] and no `Default`.
    pub fn instruments(self, categories: Vec<categories::Category>) -> Self {
        Self {
            categories: Some(categories),
            ..self
        }
    }

    /// A list shown in the Modules browser's place, in its panel: no slide-in, and the Back arrow at its root too, which
    /// gives [`PickerAction::Back`].
    pub fn in_modules(self) -> Self {
        Self {
            nested: true,
            panel: SidePanel::in_place(),
            ..self
        }
    }

    /// Lists the files of any of `exts` in place of `new`'s one type (the sample picker's audio files; MiniSynth's and
    /// GMSynth's legacy presets, [`crate::project_files::preset_exts`]).
    /// The picker as the previews show it: inside `My Files`, with `tags` lit.
    #[cfg(test)]
    pub(crate) fn preview(&mut self, lit: &[Tag], query: &str) {
        self.folders.push(folder(MY_FILES, Path::new("")));
        self.tag_on = lit.to_vec();
        if !query.is_empty() {
            self.panel.preview_search(query);
        }
    }

    /// A sample picker: rows tagged by their names, a line of filter chips, the search line in sight.
    pub fn with_tags(mut self) -> Self {
        self.tags = true;
        self.tag_index = TagIndex::load(self.my_files.as_deref());
        self.panel.scrub_enabled = true;
        self.panel.open_half();
        self.panel.show_search_line();
        self
    }

    /// What the pick is for, in the title's place: `title`, then whose it is in `color`.
    pub fn for_what(&mut self, title: &str, name: &str, color: eframe::egui::Color32) {
        self.panel.purpose = Some((title.to_owned(), format!("for {name}"), color));
    }

    /// The editor in `live` stays in reach beside it ([`SidePanel::beside`]).
    pub(crate) fn beside(&mut self, live: Option<eframe::egui::Rect>) {
        self.panel.beside(live);
    }

    pub fn of_exts(self, exts: &[&'static str]) -> Self {
        Self {
            exts: exts.to_vec(),
            ..self
        }
    }

    /// Lists only the presets whose `HEAD` names module type `type_id` (or that load into it: a legacy Reverb into a
    /// Reverb v2, [`crate::flm::preset_fits`]). A folder's presets are read when it opens.
    pub fn of_type(self, type_id: u16) -> Self {
        Self {
            module_type: Some(type_id),
            ..self
        }
    }

    /// Adds a root `name` beside `My Files`, opening `path` (`None` dims it) and listing the files of `exts` from there
    /// down, whatever they hold: the SoundFont Player's `My SoundFonts` (`.sf2` files are its presets). It is
    /// read-only: the file actions are not offered in it.
    pub fn with_root(
        self,
        name: &'static str,
        path: Option<PathBuf>,
        exts: &[&'static str],
    ) -> Self {
        let extra = Extra {
            name,
            path,
            exts: exts.to_vec(),
        };
        Self {
            extra: Some(extra),
            ..self
        }
    }

    /// Lists the folders and presets of each of `folders` (content folders, read-only) at the root, after `Default`.
    pub fn with_factory(self, folders: impl IntoIterator<Item = PathBuf>) -> Self {
        Self {
            factory: folders.into_iter().collect(),
            ..self
        }
    }

    /// Offers `Import` down the left edge, after the other buttons, when `import` ([`PickerAction::Import`]).
    pub fn with_import(self, import: bool) -> Self {
        Self { import, ..self }
    }

    /// Opens the folders from the root down to the file `path`'s, as taps on them would, and makes it the pick, its row
    /// scrolled into view as the list first shows (a pad's sample). It stops at the deepest folder listed on the way.
    /// Folders and the row match without case where the file system ignores it ([`FOLD_CASE`]).
    pub fn reveal(&mut self, library: &dyn SongLibrary, path: &Path) {
        self.open_to(library, path);
        self.picked = Some(Some(path.to_owned()));
        self.picked_in = self.folders.iter().map(|f| f.path.clone()).collect();
        self.panel.reveal = true;
    }

    /// Opens the folders from the root down to `path`, as taps on them would: to the folder `path` names, or a file's
    /// folder. It stops at the deepest folder listed on the way.
    pub fn open_to(&mut self, library: &dyn SongLibrary, path: &Path) {
        self.read_factory(library);
        loop {
            // The deepest folder row holding it: a factory folder lies inside the user folder.
            let rows = self.rows("").into_iter().filter_map(|item| match item {
                Item::MyFiles(Some(dir)) => Some(folder(MY_FILES, dir)),
                Item::Entry(e) if e.is_folder => Some(e.clone()),
                _ => None,
            });
            let next = rows.filter(|f| {
                inside(path, &f.path, FOLD_CASE)
                    || self.factory_groups.iter().any(|(shown, sources)| {
                        *shown == f.path && sources.iter().any(|p| inside(path, p, FOLD_CASE))
                    })
            });
            let Some(next) = next.max_by_key(|f| f.path.components().count()) else {
                break;
            };
            self.listing = Some(self.read_open(library, &next.path));
            self.folders.push(next);
        }
    }

    /// Issue #131: it keeps where it is left (its folders and scroll) under `id` in `ctx`'s memory,
    /// which lasts while the app runs, and opens there while still at its root (not opened at a file). Whether it did.
    pub fn keep_place(&mut self, ctx: &Context, library: &dyn SongLibrary, id: Id) -> bool {
        if self.visiting {
            return false;
        }
        self.place = Some(id);
        let place = ctx.data(|d| d.get_temp::<Place>(id));
        let Some((folders, scroll_y)) = place.filter(|_| self.folders.is_empty()) else {
            return false;
        };
        // A folder of a merged factory category lists from its sources.
        self.read_factory(library);
        (self.folders, self.listing, self.panel.scroll_y) = (folders, None, scroll_y);
        true
    }

    /// Issue #98: the preset `by` (−1 or 1) rows on from the file `current`, among the presets of the folder it is listed
    /// in ([`Self::reveal`]), round and round, in the order the rows show. From `None` (`Default`), or a file no folder
    /// lists, the first (`by` > 0) or last preset of the root's first folder (Honeydew change, #149: `My Files` where
    /// the root has none, a plugin's picker). `None` when there is no other to go to.
    pub fn step(
        &mut self,
        library: &dyn SongLibrary,
        current: Option<&Path>,
        by: i32,
    ) -> Option<PathBuf> {
        self.read_factory(library);
        if let Some(path) = current {
            self.reveal(library, path);
        }
        let presets = self.presets();
        let at = current.and_then(|c| presets.iter().position(|p| same_file(p, c)));
        let (presets, i) = match at {
            Some(at) => {
                let i = (at as i32 + by).rem_euclid(presets.len() as i32);
                (presets, i as usize)
            }
            None => {
                self.folders.clear();
                let rows = self.rows("");
                let first = (rows.iter())
                    .find_map(|item| match item {
                        Item::Entry(e) if e.is_folder => Some((*e).clone()),
                        _ => None,
                    })
                    .or_else(|| {
                        rows.iter().find_map(|item| match item {
                            Item::MyFiles(Some(dir)) => Some(folder(MY_FILES, dir)),
                            _ => None,
                        })
                    })?;
                self.listing = Some(self.read_open(library, &first.path));
                self.folders.push(first);
                let presets = self.presets();
                let i = if by > 0 {
                    0
                } else {
                    presets.len().checked_sub(1)?
                };
                (presets, i)
            }
        };
        let next = presets.into_iter().nth(i)?;
        current.is_none_or(|c| !same_file(&next, c)).then_some(next)
    }

    /// The open folder's presets, as its rows list them.
    fn presets(&self) -> Vec<PathBuf> {
        let rows = self.rows("").into_iter();
        rows.filter_map(|item| match item {
            Item::Entry(e) if !e.is_folder => Some(e.path.clone()),
            _ => None,
        })
        .collect()
    }

    /// Reads the open folder again: a file came into it from outside the picker (`Import`).
    pub fn reload(&mut self) {
        self.listing = None;
        if self.import_pending {
            self.import_wait = 90;
        }
    }

    /// The sample picker asked for an `Import`: once its files have come in, they are checked for duplicates.
    pub fn expect_import(&mut self) {
        self.import_pending = true;
    }

    /// `My Files` is the open folder.
    fn in_my_files(&self) -> bool {
        matches!(&self.folders[..], [open] if Some(&open.path) == self.my_files.as_ref())
    }

    /// The open folder is a library folder, or one inside it: read-only.
    fn in_library_folder(&self) -> bool {
        let open = self.folders.last();
        open.is_some_and(|f| self.roots.iter().any(|r| f.path.starts_with(&r.path)))
    }

    /// The open folder is the second root, or one inside it.
    fn in_extra(&self) -> bool {
        let root = self.folders.first();
        let extra = self.extra.as_ref().and_then(|e| e.path.as_ref());
        extra.is_some() && root.map(|r| &r.path) == extra
    }

    /// The module type it lists the presets of; `None` for a rack scope.
    pub fn module_type(&self) -> Option<u16> {
        self.module_type
    }

    /// Turns the audition strip on over the picked row (a pick loaded into an instrument), until the next refresh.
    pub fn audition_on(&mut self) {
        self.panel.audition.on = true;
        // Each pick moves the focus to the strip.
        self.panel.auditioned = false;
    }

    /// [`Self::audition_on`] over a drum kit's pick: the strip plays the kit's pads, their notes `pads` in pad order.
    pub fn audition_pads(&mut self, pads: Vec<u8>) {
        self.panel.audition.pads = pads;
        self.audition_on();
    }

    /// Shows the keys at the bottom of the panel (an instrument's presets, #98), in the channel's colour `ink`, labelled
    /// as `settings` say: they play its channel. Once: later calls keep them as they are, but for what they light,
    /// `lit` ([`KeyStrip::lit`]).
    pub fn keys_on(
        &mut self,
        ink: eframe::egui::Color32,
        settings: &crate::settings::Settings,
        lit: (u128, u128),
    ) {
        (self.panel.keys)
            .get_or_insert_with(|| KeyStrip::new(ink, settings.clone()))
            .lit = lit;
    }

    /// Releases the audition strip's held note and the keys' (take them after).
    pub fn release(&mut self) {
        self.panel.audition.release();
        self.panel.keys.iter_mut().for_each(KeyStrip::release);
    }

    /// Whether the audition strip is on.
    pub fn auditioning(&self) -> bool {
        self.panel.audition.on
    }

    /// The pick is loading on a worker: its row pulses `LOADING...`, with or without the audition strip. It does while
    /// its download runs too.
    pub fn set_loading(&mut self, loading: bool) {
        self.panel.audition.loading = loading || self.download.is_some();
    }

    /// The audition strip's and the keys' notes since the last call, for the picked module's channel.
    pub fn take_sounds(&mut self) -> Vec<Sound> {
        let mut sounds = self.panel.audition.take_sounds();
        sounds.extend(self.panel.keys.iter_mut().flat_map(KeyStrip::take_sounds));
        sounds
    }

    /// Shows `strip` for the last pick; any sample playing stops.
    pub fn set_sample(&mut self, strip: SampleStrip) {
        let mut plays = self.take_plays();
        if let Some(old) = &mut self.panel.sample {
            old.stop();
            plays.extend(old.take_plays());
        }
        let mut strip = strip;
        plays.extend(strip.take_plays());
        self.panel.sample = Some(strip);
        self.held_plays = plays;
    }

    /// The strip of an instrument's preset, which is in it already: `path`'s name (`None`: `Default`) and OK.
    pub(crate) fn name_pick(&mut self, path: Option<&Path>) {
        let name = path.and_then(Path::file_stem).map(|n| n.to_string_lossy());
        self.set_sample(SampleStrip::named(
            name.map_or_else(|| "Default".into(), |n| n.into_owned()),
        ));
    }

    /// Its strip's key is OK: picks load at once, and it keeps the last ([`Self::take_ok`]).
    pub(crate) fn keeps(&mut self) {
        self.panel.ok = true;
        if let Some(strip) = &mut self.panel.sample {
            strip.ok = strip.ok.or(Some(false));
        }
    }

    /// OK was tapped.
    pub(crate) fn take_ok(&mut self) -> bool {
        match &mut self.panel.sample {
            Some(SampleStrip { ok: Some(ok), .. }) => std::mem::take(ok),
            _ => false,
        }
    }

    /// Whether the file `path` is a wavetable, by its type.
    pub(crate) fn is_table(&self, path: &Path) -> bool {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        self.tags && self.tag_index.tag(path, &name) == Some(Tag::Wavetable)
    }

    /// The sample strip's pick is a wavetable: it plays `wave`, the sweep through `table`.
    pub(crate) fn sweep_sample(
        &mut self,
        table: std::sync::Arc<crate::ui::ridges::Ridges>,
        wave: crate::sample_cache::Waveform,
    ) {
        if let Some(strip) = &mut self.panel.sample {
            strip.table = Some(table);
            strip.grow(Some(wave), None);
        }
    }

    /// Opens with the chip of `tag` lit, all that has it in the list, for a module that takes nothing else. Where it is
    /// left does not matter to the next sample browser.
    pub(crate) fn for_tag(mut self, tag: Tag) -> Self {
        self.tag_on = vec![tag];
        self.visiting = true;
        self.panel.chip_first = Tag::ALL.iter().position(|t| *t == tag);
        self
    }

    /// The sample strip's sample decoded further ([`SampleStrip::grow`]).
    pub fn grow_sample(
        &mut self,
        wave: Option<crate::sample_cache::Waveform>,
        whole: Option<usize>,
    ) {
        if let Some(strip) = &mut self.panel.sample {
            strip.grow(wave, whole);
        }
    }

    /// The name the sample strip shows, if it shows one.
    #[cfg(test)]
    pub(crate) fn sample_name(&self) -> Option<&str> {
        self.panel.sample.as_ref().map(|s| s.name.as_str())
    }

    /// The sample strip's decoded sample, if it shows one.
    pub fn sample_data(&self) -> Option<std::sync::Arc<honeydew_audio::sample::SampleData>> {
        let wave = self.panel.sample.as_ref()?.wave.as_ref()?;
        Some(wave.data.clone())
    }

    /// What the sample strip asks of the preview player since the last call.
    pub fn take_plays(&mut self) -> Vec<Play> {
        let mut plays = std::mem::take(&mut self.held_plays);
        if let Some(strip) = &mut self.panel.sample {
            plays.extend(strip.take_plays());
        }
        plays
    }

    /// What the ≡ file actions moved (`Some` where to) or deleted since the last call, oldest first, for the open
    /// song's file to follow, as SONGS' moves do ([`crate::project_files::ProjectFiles::path_moved`]).
    pub fn take_moves(&mut self) -> Vec<(PathBuf, Option<PathBuf>)> {
        let moves = self.actions.take_moves();
        // A tag the user chose follows its file.
        for (from, to) in &moves {
            self.tag_index.moved(from, to.as_deref());
            // A star stays on its folder, and on those below one that moves.
            let follow = |path: PathBuf| match (path.strip_prefix(from), to) {
                (Err(_), _) => Some(path),
                (Ok(rest), Some(to)) if rest.as_os_str().is_empty() => Some(to.clone()),
                (Ok(rest), Some(to)) => Some(to.join(rest)),
                (Ok(_), None) => None,
            };
            let favorites = std::mem::take(&mut self.favorites);
            self.favorites = favorites.into_iter().filter_map(follow).collect();
        }
        moves
    }

    /// The favourite folders as the settings have them; the start page lists them anew once they are others.
    pub fn set_favorites(&mut self, paths: &[String]) {
        let same = paths.len() == self.favorites.len()
            && paths
                .iter()
                .zip(&self.favorites)
                .all(|(a, b)| Path::new(a) == b);
        if !same {
            self.favorites = paths.iter().map(PathBuf::from).collect();
            self.listing = None;
        }
    }

    /// The favourite folders, if they are no longer the settings' `paths`.
    pub fn favorites_changed(&self, paths: &[String]) -> Option<Vec<String>> {
        let now: Vec<String> = (self.favorites.iter())
            .map(|p| p.to_string_lossy().into_owned())
            .collect();
        (now != paths).then_some(now)
    }

    fn is_favorite(&self, path: &Path) -> bool {
        self.favorites.iter().any(|f| f == path)
    }

    /// Gives the folder `path` its star, or takes it. Whether it has one now.
    fn star(&mut self, path: PathBuf) -> bool {
        let had = self.is_favorite(&path);
        if had {
            self.favorites.retain(|f| *f != path);
        } else {
            self.favorites.push(path);
        }
        // What the start page lists is read again.
        if self.folders.is_empty() {
            self.listing = None;
        }
        !had
    }

    /// Reads what the start page shows: the favourites there are, and how much each of them and the user's two folders
    /// hold.
    fn read_start(&mut self, library: &dyn SongLibrary) {
        self.starred = (self.favorites.iter())
            .filter(|p| content::is_factory(p) || library.exists(p))
            .map(|p| {
                let name = (p.file_name()).map_or_else(String::new, |n| n.to_string_lossy().into());
                let name = match Some(p) == self.my_files.as_ref() {
                    true => MY_FILES.to_owned(),
                    false => name,
                };
                SongEntry {
                    is_folder: !is_audio(p),
                    ..folder(&name, p)
                }
            })
            .collect();
        let folders = self.starred.iter().filter(|e| e.is_folder);
        let paths = (folders.map(|e| &e.path))
            .cloned()
            .chain(self.own_folder(Drawer::Samples))
            .chain(self.own_folder(Drawer::Recordings));
        let mut counts: Vec<(PathBuf, String)> = Vec::new();
        for path in paths {
            if counts.iter().any(|(p, _)| *p == path) {
                continue;
            }
            let inside = library.list(Some(&path)).unwrap_or_default();
            let sounds = |e: &&SongEntry| {
                let ext = e
                    .path
                    .extension()
                    .map(|x| x.to_string_lossy().to_lowercase());
                !e.is_folder && ext.is_some_and(|x| self.exts.contains(&x.as_str()))
            };
            let folders = inside.iter().filter(|e| e.is_folder).count();
            let text = match inside.iter().filter(sounds).count() {
                0 if folders > 0 => folders_text(folders),
                0 => "empty".to_owned(),
                1 => "1 sound".to_owned(),
                n => format!("{n} sounds"),
            };
            counts.push((path, text));
        }
        self.counts = counts;
    }

    /// Where the drawer `place` of the user's files leads.
    fn own_folder(&self, place: Drawer) -> Option<PathBuf> {
        let name = match place {
            Drawer::Factory => return None,
            Drawer::Samples => crate::project_files::SAMPLES_FOLDER,
            Drawer::Recordings => crate::project_files::RECORDINGS_FOLDER,
        };
        Some(self.my_files.as_ref()?.join(name))
    }

    /// How many sounds lie in the folder `path` of the start page, as it says it.
    fn count_of(&self, path: &Path) -> Option<&str> {
        let mut all = self.counts.iter().chain(&self.factory_counts);
        let found = all.find(|(p, _)| p == path);
        found
            .map(|(_, text)| text.as_str())
            .filter(|t| !t.is_empty())
    }

    /// The sample strip stops, if it plays (take its plays after).
    pub fn stop_sample(&mut self) {
        if let Some(strip) = &mut self.panel.sample {
            strip.stop();
        }
    }

    /// The picker closes: the held note is released and the sample stops (take both after).
    pub fn closing(&mut self) {
        self.release();
        self.stop_sample();
    }

    /// Shows the picker over everything else, listing from `library`; call it every frame while it is open. It is
    /// modal and takes Escape as the Modules browser does (`SidePanel::show`). It offers no file action.
    pub fn show(
        &mut self,
        ctx: &Context,
        cx: &UiCtx,
        library: &dyn SongLibrary,
    ) -> Option<PickerAction> {
        let action = self.run(ctx, cx, &mut ReadOnly(library), false);
        self.downloaded(action)
    }

    /// [`Self::show`], with `Select` and the ≡ file actions on the user's files, which change `library`.
    pub fn show_mut(
        &mut self,
        ctx: &Context,
        cx: &UiCtx,
        library: &mut dyn SongLibrary,
    ) -> Option<PickerAction> {
        let action = self.run(ctx, cx, library, true);
        self.downloaded(action)
    }

    /// The web: a pick of our bundled content not in memory yet waits for its download, its row pulsing
    /// `LOADING...`, and comes out once that is done. Any other action, and the picker's close, drop it and stop the
    /// download (a close does not wait for a download, which can take tens of seconds).
    fn downloaded(&mut self, action: Option<PickerAction>) -> Option<PickerAction> {
        let pick = match action {
            Some(PickerAction::Pick(path)) => Some(path),
            Some(other) => {
                self.download = None;
                return Some(other);
            }
            None => None,
        };
        let picked = content::web::picked(&mut self.download, pick);
        self.panel.audition.loading |= self.download.is_some();
        picked.map(PickerAction::Pick)
    }

    fn run(
        &mut self,
        ctx: &Context,
        cx: &UiCtx,
        library: &mut dyn SongLibrary,
        actions: bool,
    ) -> Option<PickerAction> {
        if let Some(id) = self.place {
            let place: Place = (self.folders.clone(), self.panel.scroll_y);
            ctx.data_mut(|d| d.insert_temp(id, place));
        }
        if self.listing.is_none() {
            self.found = OnceCell::new();
            self.trash = library.trash();
            if self.tags && self.folders.is_empty() {
                self.read_start(&*library);
            }
            self.listing = Some(match self.folders.last() {
                Some(folder) => self.read_open(library, &folder.path),
                None => {
                    let bin = self.my_files.as_deref().and_then(|f| library.bin_path(f));
                    // A `My Files` that is the whole user folder (the Instruments picker's, the DW Sampler's) has the
                    // bin as one of its folders: its bin path is none, or the bin itself.
                    let whole = |bin: &PathBuf| Some(bin) == self.trash.as_ref();
                    self.bin = bin.filter(|bin| actions && !whole(bin) && library.exists(bin));
                    Vec::new()
                }
            });
        }
        // `Convert to FLAC`'s loading screen over everything, in place of the panel; its abort button or Escape stops
        // it, and the list shows the new file once it is done.
        if self.actions.converting() {
            if views::busy_abort(ctx, cx, CONVERTING) || crate::ui::close_pressed(ctx) {
                self.actions.abort_convert();
            } else if let Some(done) = self.actions.convert_step(library, &mut slice()) {
                self.changed(done);
            }
            ctx.request_repaint();
            return None;
        }
        // A list in the Modules browser's place draws in its panel: egui shows a new area only from its second frame.
        let id = Id::new(if self.nested {
            "modules_browser"
        } else {
            "preset_picker"
        });
        // The files an import brought are checked for twins once they have stopped coming.
        if self.import_wait > 0 {
            self.import_wait -= 1;
            ctx.request_repaint();
            if self.import_wait == 0 && self.scan.is_none() && self.popup.is_none() {
                self.start_scan(library, true);
            }
        }
        // Before the panel, which would take Escape.
        match &self.popup {
            Some(Popup::Category) => self.category_popup(ctx, cx, id, library),
            Some(Popup::MoveTo(_)) => self.move_popup(ctx, cx, id, library),
            Some(Popup::Scan) => self.scan_step(ctx, cx, id, library),
            Some(Popup::Dups(_)) => self.dups_popup(ctx, cx, id, library),
            Some(popup) => {
                self.popup_shown(popup_items(popup, self.menu_state()), ctx, cx, id, library);
            }
            None => {}
        }
        if self.folders.is_empty() && self.factory_listing.is_none() {
            self.read_factory(library);
        }
        // Out of `self` while it shows, as the rows borrow `self`.
        self.remember();
        let light = self.heard().map(|path| {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            self.tag_index
                .tag(path, &name)
                .map(modules_browser::tag_color)
        });
        let mut panel = std::mem::take(&mut self.panel);
        if let Some(strip) = &mut panel.sample {
            strip.light = light;
        }
        // Every list of this kind stands in the housing, as the sample browser does.
        if !self.tags {
            panel.stand("Search");
        }
        self.in_drawer &= self.tags;
        let header = self.header();
        // The start page: the places, and the favourites.
        let home = self.tags && self.folders.is_empty();
        let back = !self.folders.is_empty() || self.nested || home && self.in_drawer;
        let mut buttons = vec![SideButton::Search];
        // The user's presets only: a factory folder, the second root and the library folders are read-only.
        let mine = (!self.folders.is_empty() || self.nested)
            && !self.in_factory()
            && !self.in_extra()
            && !self.in_library_folder();
        let instruments = self.categories.is_some();
        // The Instruments picker shows them inside `My Files` only.
        if actions && (mine || !instruments) {
            let selecting = mine && self.selection.is_some();
            buttons.extend([
                SideButton::Toggle("Select", selecting, mine),
                // Anywhere a sound was heard it can be given its type.
                SideButton::Menu(mine || light.is_some()),
            ]);
        }
        let import = self.import.then_some(buttons.len());
        if import.is_some() {
            buttons.push(SideButton::Plain(IMPORT, true));
        }
        // The app's look has room for two more: the order of the files, and a new folder.
        let look = self.tags && actions;
        let sort = look.then_some(buttons.len());
        if look {
            let label = if self.newest {
                "Sort: new"
            } else {
                "Sort: name"
            };
            buttons.push(SideButton::Plain(label, mine));
            // From the start page it goes into the user's own samples.
            let enabled =
                mine && !self.in_trash() || home && !self.in_drawer && self.my_files.is_some();
            buttons.push(SideButton::Plain("New folder", enabled));
        }
        let start = home && self.tag_on.is_empty() && self.shape_on.is_empty();
        // Every page with sounds has the player at its foot, a page of folders none.
        let sounds = match self.in_drawer {
            true => (self.factory_listing.iter().flatten().flatten()).any(|e| !e.is_folder),
            false => self.starred.iter().any(|e| !e.is_folder),
        };
        let bare = start && panel.query().is_empty() && !sounds;
        // An instrument's presets have it for its OK.
        panel.player = self.tags && !bare || !self.tags && panel.ok;
        if start
            && !panel.player
            && let Some(strip) = &mut panel.sample
        {
            strip.stop();
            self.held_plays.extend(strip.take_plays());
            panel.sample = None;
        }
        let chips: Vec<Chip> = match self.tags {
            // One-shot or loop goes with every tag: in front, always in sight (owner, 1.1.).
            true => (Shape::ALL.iter())
                .map(|&shape| Chip {
                    label: shape.label(),
                    on: self.shape_on.contains(&shape),
                    color: cx.theme.colors.accent.to_color32(),
                    fixed: true,
                })
                .chain(Tag::ALL.iter().map(|&tag| Chip {
                    label: tag.label(),
                    on: self.tag_on.contains(&tag),
                    color: modules_browser::tag_color(tag),
                    fixed: false,
                }))
                .collect(),
            false => Vec::new(),
        };
        let chrome = Chrome {
            id,
            title: &header,
            back,
            buttons: &buttons,
            chips: &chips,
            popup: self.popup.is_some(),
        };
        self.plan_packs(&*library, panel.query());
        let lib = &*library;
        let click = panel.show(ctx, cx, &chrome, |query| {
            // An empty query is the normal folder listing, even with the bar shown; any other lists what is below
            // the open folder.
            // A lit chip lists every matching sample below the open folder as well (owner, 12.12.).
            let filtering = !self.tag_on.is_empty() || !self.shape_on.is_empty();
            let searching = !query.is_empty() || filtering;
            if start && !searching {
                return match self.in_drawer {
                    true => self.factory_page(),
                    false => self.start_page(),
                };
            }
            let rows = match searching {
                true => self.search_rows(query, lib),
                false => self.rows(query),
            };
            let mut rows = rows;
            let query_is_set = !query.is_empty();
            if !self.tag_on.is_empty() || !self.shape_on.is_empty() {
                // The lit chips: samples of those tags and shapes only, folders stay to browse on.
                let index = &self.tag_index;
                let wanted = |path: &Path, name: &str| {
                    (self.tag_on.is_empty()
                        || index
                            .tag(path, name)
                            .is_some_and(|tag| self.tag_on.contains(&tag)))
                        && (self.shape_on.is_empty()
                            || self.shape_on.contains(&shape_of_file(path, name)))
                };
                rows.retain(|item| match item {
                    Item::Entry(e) if !e.is_folder => wanted(&e.path, &e.name),
                    Item::Found(f) if !f.entry.is_folder => wanted(&f.entry.path, &f.entry.name),
                    // Folders only clutter the recursive list.
                    Item::Found(_) => query_is_set,
                    _ => true,
                });
            }
            if searching && self.tags {
                // Samples only: a folder never shows in a sample search.
                rows.retain(|item| !matches!(item, Item::Found(f) if f.entry.is_folder));
                rows = self.arrange(rows);
            }
            let color_of = modules_browser::tag_color;
            let tagged = |item: Item| match (self.tags, item) {
                (true, Item::Entry(e)) if !e.is_folder => self.tag_index.tag(&e.path, &e.name),
                (true, Item::Found(f)) if !f.entry.is_folder => {
                    self.tag_index.tag(&f.entry.path, &f.entry.name)
                }
                _ => None,
            };
            rows.into_iter()
                .map(|item| PanelRow {
                    file: item.audio(),
                    sign: None,
                    star: self.tags && item.starred_path().is_some_and(|p| self.is_favorite(p)),
                    accent: tagged(item).map(color_of),
                    name: item.name(),
                    folder: item.is_folder(),
                    sub: match item {
                        Item::Found(found) if self.tags => Some(shorter(&found.place)),
                        Item::Found(found) => Some(&found.place),
                        _ => None,
                    },
                    kind: match item {
                        Item::MyFiles(None) => RowKind::Disabled,
                        Item::Extra(Extra { path: None, .. }) => RowKind::Disabled,
                        Item::Entry(e) if self.selected(&e.path) => RowKind::Selected(item),
                        Item::Found(f) if self.selected(&f.entry.path) => RowKind::Selected(item),
                        _ => RowKind::Enabled(item),
                    },
                    picked: self.is_picked(item),
                    mark: match tagged(item) {
                        Some(tag) => Some(Mark::Pill(tag.label(), color_of(tag))),
                        None => item.mark(self.exts[0]),
                    },
                })
                .collect()
        });
        let selecting = mine && self.selection.is_some();
        // A library folder's row is a place: never selected.
        let place = |e: &SongEntry| self.roots.contains(e);
        let path_of = |item: Item| match item {
            Item::Entry(e) if !place(e) => Some(e.path.clone()),
            Item::Found(f) => Some(f.entry.path.clone()),
            _ => None,
        };
        let go = click.map(|click| match click {
            PanelClick::Close => Go::Done(PickerAction::Close),
            PanelClick::Button(i) if self.tags && i >= buttons.len() => Go::Chip(i - buttons.len()),
            PanelClick::Button(i) if Some(i) == import => Go::Done(PickerAction::Import),
            PanelClick::Button(i) if Some(i) == sort => Go::Sort,
            PanelClick::Button(i) if sort.is_some_and(|s| i == s + 1) => Go::NewFolder,
            PanelClick::Button(SELECT) => Go::Select,
            PanelClick::Button(_) => Go::Options,
            PanelClick::Back if self.folders.is_empty() && !self.in_drawer => {
                Go::Done(PickerAction::Back)
            }
            PanelClick::Back => Go::Back,
            PanelClick::Context(item, at) => match path_of(item) {
                Some(path) => Go::Context(path, at),
                None => Go::Nothing,
            },
            PanelClick::Enter => Go::Name,
            PanelClick::Row(Item::MyFiles(path)) => {
                Go::Open(folder(MY_FILES, path.unwrap_or(Path::new(""))))
            }
            PanelClick::Row(Item::Extra(extra)) => {
                let path = extra.path.as_deref().unwrap_or(Path::new(""));
                Go::Open(folder(extra.name, path))
            }
            PanelClick::Row(Item::Bin(path)) => Go::Open(folder(RECENTLY_DELETED, path)),
            PanelClick::Row(Item::Place(Drawer::Factory)) => Go::Factory,
            PanelClick::Row(Item::Place(place)) => match self.own_folder(place) {
                Some(path) => Go::Favorite(path),
                None => Go::Nothing,
            },
            PanelClick::Row(Item::Default) => Go::Pick(None, Vec::new()),
            PanelClick::Row(Item::Entry(e)) if selecting && !place(e) => Go::Toggle(e.path.clone()),
            PanelClick::Row(Item::Entry(e)) if start && e.is_folder && self.starred.contains(e) => {
                Go::Favorite(e.path.clone())
            }
            PanelClick::Row(Item::Entry(e)) if e.is_folder => Go::Open(e.clone()),
            PanelClick::Row(Item::Entry(e)) => Go::Pick(Some(e.path.clone()), Vec::new()),
            PanelClick::Row(Item::Found(f)) if selecting => Go::Toggle(f.entry.path.clone()),
            PanelClick::Row(Item::Found(f)) if f.entry.is_folder => Go::Into(f.folders()),
            PanelClick::Row(Item::Found(f)) => {
                // The folders it was found in, below the open one.
                let mut trail: Vec<PathBuf> = f.folders().into_iter().map(|f| f.path).collect();
                trail.pop();
                Go::Pick(Some(f.entry.path.clone()), trail)
            }
            PanelClick::Crumb(part) => Go::Crumb(part),
            PanelClick::Drag(item) => drag_out(ctx, item),
            PanelClick::Star(item) => match item.starred_path() {
                Some(path) => Go::Star(path.to_owned()),
                None => Go::Nothing,
            },
        });
        self.panel = panel;
        match go? {
            Go::Dragged => return None,
            Go::Pick(path, trail) => {
                let open = self.folders.iter().map(|f| f.path.clone());
                self.picked_in = open.chain(trail).collect();
                self.picked = Some(path.clone());
                return Some(path.map_or(PickerAction::Default, PickerAction::Pick));
            }
            Go::Done(action) => return Some(action),
            Go::Nothing => return None,
            Go::Back => {
                self.panel.start_slide(-1.0);
                // Out of one of the app's own folders it goes back into their drawer.
                self.in_drawer = self.folders.len() == 1
                    && self.jumped.is_none()
                    && self.tags
                    && self.in_factory();
                if self.jumped.take_if(|deep| *deep >= self.folders.len())
                    == Some(self.folders.len())
                {
                    self.folders.clear();
                }
                drop(self.folders.pop());
                // Back out of a folder a search led into: the search and its scroll come back.
                match self.search_return.take() {
                    Some((query, open, scroll)) if open == self.folders.len() => {
                        self.panel.restore_search(&query);
                        self.pending_scroll = Some(scroll);
                    }
                    _ => {}
                }
            }
            Go::Open(folder) => {
                self.panel.start_slide(1.0);
                self.search_return = None;
                self.folders.push(folder);
            }
            Go::Factory => {
                self.panel.start_slide(1.0);
                self.in_drawer = true;
            }
            Go::Favorite(path) => {
                self.in_drawer = false;
                self.panel.start_slide(1.0);
                self.search_return = None;
                self.open_to(library, &path);
                // One no row leads to (a folder of the phone's that is no place of the library's any more) opens as it is.
                if self.folders.last().is_none_or(|f| f.path != path) {
                    let name = path.file_name().unwrap_or_default().to_string_lossy();
                    self.folders = vec![folder(&name, &path)];
                }
                self.jumped = Some(self.folders.len());
            }
            Go::Star(path) => {
                let kind = match self.star(path) {
                    true => crate::haptics::Kind::On,
                    false => crate::haptics::Kind::Off,
                };
                crate::haptics::play(ctx, kind);
                return None;
            }
            Go::Into(folders) => {
                self.panel.start_slide(1.0);
                self.search_return = Some((
                    self.panel.search_text().to_owned(),
                    self.folders.len(),
                    self.panel.scroll_y,
                ));
                self.folders.extend(folders);
                self.panel.end_search();
            }
            Go::Toggle(path) => {
                let selection = self.selection.get_or_insert_default();
                match selection.iter().position(|p| *p == path) {
                    Some(at) => drop(selection.remove(at)),
                    None => selection.push(path),
                }
                return None;
            }
            Go::Crumb(part) => {
                // The bin's trail starts at its own folder, which the breadcrumb's first part already is.
                let target = part + usize::from(self.opened_from_bin_row());
                if target == 0 && self.in_drawer && self.folders.is_empty() {
                    crate::haptics::fine(ctx);
                    self.panel.start_slide(-1.0);
                    self.in_drawer = false;
                    return None;
                }
                if target == 0 {
                    self.in_drawer = false;
                }
                if target < self.folders.len() {
                    crate::haptics::fine(ctx);
                    self.panel.start_slide(-1.0);
                    self.folders.truncate(target);
                    self.search_return = None;
                    self.panel.end_search();
                } else {
                    return None;
                }
            }
            Go::Context(path, at) => {
                if self.selection.is_none() {
                    self.panel.refreshed();
                }
                let selection = self.selection.get_or_insert_default();
                if !selection.contains(&path) {
                    selection.push(path);
                }
                self.popup = Some(Popup::Options(at));
                return None;
            }
            Go::Chip(i) => {
                if let Some(&shape) = Shape::ALL.get(i) {
                    toggle(&mut self.shape_on, shape);
                } else if let Some(&tag) = Tag::ALL.get(i - Shape::ALL.len()) {
                    toggle(&mut self.tag_on, tag);
                }
                self.panel.refreshed();
                self.panel.scroll_y = 0.0;
                return None;
            }
            Go::Select => {
                crate::haptics::fine(ctx);
                self.selection = self.selection.is_none().then(Vec::new);
                self.panel.refreshed();
                return None;
            }
            Go::Sort => {
                self.newest = !self.newest;
                self.panel.refreshed();
                self.panel.scroll_y = 0.0;
                return None;
            }
            Go::NewFolder => {
                // From the start page it goes among those it lists, into `My Samples`.
                if self.folders.is_empty()
                    && let Some(user) = &self.my_files
                {
                    let name = crate::project_files::SAMPLES_FOLDER;
                    let samples = user.join(name);
                    self.folders = vec![folder(MY_FILES, user), folder(name, &samples)];
                    self.listing = Some(self.read_open(library, &samples));
                    self.panel.scroll_y = 0.0;
                }
                self.apply(Opt::CreateFolder, library);
                return None;
            }
            Go::Options => {
                crate::haptics::fine(ctx);
                // The `Search` button above it is gone where the line is always in sight.
                let slot = OPTIONS - usize::from(self.panel.search_always());
                let edge = || layout(ctx.content_rect(), 1.0, cx.m).button(slot);
                let at = self.panel.menu_at().unwrap_or_else(edge);
                self.popup = Some(Popup::Options(at));
                return None;
            }
            Go::Name => {
                let renaming = self.renaming.take();
                if let Some(text) = self.panel.take_prompt()
                    && !text.trim().is_empty()
                {
                    let dir = self.folders.last().map(|f| f.path.clone());
                    let done = self
                        .actions
                        .name(renaming.as_ref(), &text, dir.as_deref(), library);
                    self.changed(done);
                }
                return None;
            }
        }
        // The open folder changed: read it, from the top, with nothing selected.
        self.listing = None;
        self.panel.scroll_y = self.pending_scroll.take().unwrap_or(0.0);
        self.panel.refreshed();
        if let Some(selection) = &mut self.selection {
            selection.clear();
        }
        None
    }

    /// Shows the open popup, made of `items`, and does what was picked in it.
    fn popup_shown(
        &mut self,
        items: Items,
        ctx: &Context,
        cx: &UiCtx,
        id: Id,
        library: &mut dyn SongLibrary,
    ) {
        let center = ctx.content_rect().center();
        match items {
            Items::Options(at, items) => {
                let result = modal(ctx, cx, id.with("options menu"), at, &items);
                if result.close {
                    self.popup = None;
                }
                if let Some(opt) = result.selected {
                    self.apply(opt, library);
                }
            }
            Items::Answer(items) => {
                let result = modal(ctx, cx, id.with("message"), center, &items);
                if result.close {
                    self.popup = None;
                    // `OK`, or the question's answer: Escape or a click outside is no.
                    if let Some(done) = self
                        .actions
                        .answered(result.selected == Some(true), library)
                    {
                        self.changed(done);
                    }
                }
            }
        }
    }

    /// Does the ≡ menu's `opt` on the selection.
    fn apply(&mut self, opt: Opt, library: &mut dyn SongLibrary) {
        match opt {
            Opt::Category => {
                self.popup = Some(Popup::Category);
                return;
            }
            Opt::Duplicates => {
                self.start_scan(library, false);
                return;
            }
            Opt::MoveTo => {
                // The popup walks the folders like the browser: it starts at the top folder.
                self.popup = Some(match self.my_files.clone() {
                    None => {
                        Popup::Message("There is no other folder yet. Create one first.".into())
                    }
                    Some(top) => Popup::MoveTo(top),
                });
                return;
            }
            _ => {}
        }
        let dir = self.folders.last().map(|f| f.path.clone());
        match self.actions.apply(opt, self.picked(), dir, library) {
            Step::SelectAll => {
                let paths = self.shown().into_iter().map(|e| e.path.clone());
                self.selection = Some(paths.collect());
            }
            Step::Nothing => {
                // Cut leaves select mode: next comes the walk into the folder to paste in (owner, 12.12.).
                if opt == Opt::Cut {
                    self.selection = None;
                    self.panel.refreshed();
                }
            }
            Step::Ask(renaming, text) => {
                let title = match renaming {
                    Some(_) => "Enter name",
                    None => "Enter folder name",
                };
                self.renaming = renaming;
                self.panel.ask(title, text);
            }
            Step::Confirm(question) => self.popup = Some(Popup::Confirm(question)),
            Step::Changed(done) => self.changed(done),
            // An export may write into the folder; the selection stays.
            Step::Kept(done) => {
                self.listing = None;
                self.failed(done);
            }
        }
    }

    /// `Move to...`: the folders as the browser walks them (the open folder's name big on top, `Move here`, `Up`, then
    /// its subfolders; a tap on one goes into it). Not one huge tree (owner, 12.12.).
    fn move_popup(&mut self, ctx: &Context, cx: &UiCtx, id: Id, library: &mut dyn SongLibrary) {
        let Some(Popup::MoveTo(at)) = &self.popup else {
            return;
        };
        let at = at.clone();
        let Some(top) = self.my_files.clone() else {
            self.popup = None;
            return;
        };
        let selected: Vec<PathBuf> = self.selection.iter().flatten().cloned().collect();
        let trash = self.trash.clone();
        let mut subs: Vec<SongEntry> = self
            .read_open(library, &at)
            .into_iter()
            .filter(|e| e.is_folder && Some(&e.path) != trash.as_ref())
            // Never into what moves along.
            .filter(|e| !selected.iter().any(|s| e.path.starts_with(s)))
            .collect();
        subs.sort_by(|a, b| natural(&a.name, &b.name));
        // Where the open folder is below `My Files`.
        let mut title_text = MY_FILES.to_owned();
        if let Ok(rest) = at.strip_prefix(&top) {
            for part in rest.components() {
                title_text.push_str(" > ");
                title_text.push_str(&part.as_os_str().to_string_lossy());
            }
        }
        let here = self.folders.last().map(|f| f.path.clone());
        let can_move = Some(&at) != here.as_ref();
        // What a tap does: go into a folder (or up), or move here.
        enum Step2 {
            Go(PathBuf),
            Move,
            Close,
        }
        let mut step = None;
        let m = cx.m;
        let screen = ctx.content_rect();
        let mut rows: Vec<(&str, PathBuf, bool)> = Vec::new();
        if at != top
            && let Some(parent) = at.parent()
        {
            rows.push(("Up", parent.to_path_buf(), false));
        }
        rows.extend(subs.iter().map(|e| (e.name.as_str(), e.path.clone(), true)));
        let head = sheet::Head {
            title: "Move to",
            word: &title_text,
            color: None,
        };
        let sheet_id = id.with("move to");
        // As high for every folder, so that the key stays under the finger.
        let body = (0.6 * screen.height()).min(m.u(18.0));
        let closed = sheet::show(ctx, sheet_id, cx, head, body, |ui, room| {
            let (list, foot) = room.split_top_bottom_at_y(room.bottom() - m.u(1.75));
            let list = list.with_max_y(list.bottom() - m.u(0.3));
            if can_move {
                if text_key(ui, cx, id.with("move here"), foot, "Move here", false) {
                    step = Some(Step2::Move);
                }
            } else {
                let quiet = gear::engraved(cx, 0.6);
                let words = "They are in this folder. Pick another one.";
                gear::label(
                    ui.painter(),
                    cx,
                    foot,
                    Align2::CENTER_CENTER,
                    words,
                    9,
                    quiet,
                );
            }
            gear::glass(ui.painter(), cx, list, m.u(0.24));
            let list = list.shrink(m.u(0.08));
            let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(list));
            inner.set_clip_rect(list);
            egui::ScrollArea::vertical()
                .id_salt(id.with(("move list", &at)))
                .auto_shrink([false, false])
                .show(&mut inner, |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    for (name, target, deeper) in &rows {
                        let size = vec2(list.width(), m.u(MOVE_ROW));
                        let (rect, touch) = ui.allocate_exact_size(size, Sense::click());
                        let down = touch.is_pointer_button_down_on();
                        gear::seated(ui.painter(), cx, rect.shrink(m.u(0.05)), down);
                        let words = rect.shrink2(vec2(m.u(0.5), 0.0));
                        let ink = gear::engraved(cx, if *deeper { 0.95 } else { 0.7 });
                        let to = words.with_max_x(words.right() - m.u(1.2));
                        gear::label(ui.painter(), cx, to, Align2::LEFT_CENTER, name, 11, ink);
                        if *deeper {
                            let icon = Rect::from_center_size(
                                pos2(words.right() - m.u(0.4), words.center().y),
                                egui::Vec2::splat(m.u(0.9)),
                            );
                            crate::icons::draw_icon(
                                ui.painter(),
                                icon,
                                crate::icons::IconId::ChevronRight,
                                ink,
                                0.7,
                                m,
                            );
                        }
                        if touch.clicked() {
                            crate::haptics::fine(ui.ctx());
                            step = Some(Step2::Go(target.clone()));
                        }
                    }
                });
            false
        });
        if closed && step.is_none() {
            step = Some(Step2::Close);
        }
        match step {
            Some(Step2::Go(path)) => self.popup = Some(Popup::MoveTo(path)),
            Some(Step2::Close) => self.popup = None,
            Some(Step2::Move) => {
                self.popup = None;
                let picked = self.picked();
                let from = self.folders.last().map(|f| f.path.clone());
                self.actions.apply(Opt::Cut, picked, from, library);
                let done = match self
                    .actions
                    .apply(Opt::Paste, Vec::new(), Some(at), library)
                {
                    Step::Changed(done) => done,
                    _ => Ok(()),
                };
                self.changed(done);
            }
            None => {}
        }
    }

    /// The words of the ≡ menu as it would open now.
    #[cfg(test)]
    pub(crate) fn menu(&self) -> Vec<String> {
        let items = options_menu(self.menu_state());
        items.into_iter().map(|i| i.label.into_owned()).collect()
    }

    /// What `Sample type...` is for: the selected rows, or with none the sound heard last.
    fn to_tag(&self) -> Vec<PathBuf> {
        match &self.selection {
            Some(selection) if !selection.is_empty() => selection.clone(),
            _ => self.heard().map(Path::to_owned).into_iter().collect(),
        }
    }

    /// The sound in the player, by its file.
    fn heard(&self) -> Option<&Path> {
        let there = self.tags && self.panel.sample.is_some();
        self.picked
            .as_ref()
            .and_then(Option::as_deref)
            .filter(|_| there)
    }

    /// [`TagIndex::said`].
    pub(crate) fn said(&self, path: &Path) -> Option<Tag> {
        self.tag_index.said(path)
    }

    /// `Sample type...`: a sheet from below with a key for every tag, each with a lamp in its colour, and `Auto` to go
    /// back to what the name says; the choice is kept for the selected samples, for those in a selected folder, or for
    /// the one heard last ([`TagIndex`]).
    fn category_popup(&mut self, ctx: &Context, cx: &UiCtx, id: Id, library: &mut dyn SongLibrary) {
        let m = cx.m;
        let targets = self.to_tag();
        let name = |path: &Path| {
            let name = path.file_stem().unwrap_or_default();
            name.to_string_lossy().into_owned()
        };
        let word = match &targets[..] {
            [] => {
                self.popup = None;
                return;
            }
            [one] => name(one),
            many => format!("{} selected", many.len()),
        };
        // The key that is lit: the type all of them have.
        let of = |path: &PathBuf| {
            let file = path.file_name().unwrap_or_default().to_string_lossy();
            self.tag_index.tag(path, &file)
        };
        let first = of(&targets[0]);
        let now = first.filter(|_| targets.iter().all(|t| of(t) == first));
        let screen = ctx.content_rect();
        let columns = if screen.width() > screen.height() {
            8
        } else {
            4
        };
        // With `Auto` they fill whole rows.
        let rows = (Tag::ALL.len() + 1).div_ceil(columns);
        let head = sheet::Head {
            title: "Sample type",
            word: &word,
            color: now.map(modules_browser::tag_color),
        };
        let mut chosen: Option<Option<Tag>> = None;
        let sheet = id.with("sample type");
        let body = m.u(TYPE_KEY) * rows as f32;
        let mut close = sheet::show(ctx, sheet, cx, head, body, |ui, room| {
            gear::glass(ui.painter(), cx, room, m.u(0.24));
            let cell = vec2(
                room.width() / columns as f32,
                (room.height() / rows as f32).min(m.u(TYPE_KEY)),
            );
            let tags = std::iter::once(None).chain(Tag::ALL.into_iter().map(Some));
            for (slot, tag) in tags.enumerate() {
                let at = vec2((slot % columns) as f32, (slot / columns) as f32) * cell;
                let key = Rect::from_min_size(room.min + at, cell);
                let label = tag.map_or("Auto", Tag::label);
                let on = tag.is_some() && tag == now;
                let touch = crate::ui::focus::interact(ui, key, sheet.with(label), Sense::click());
                touch.widget_info(|| {
                    egui::WidgetInfo::selected(egui::WidgetType::Button, true, on, label)
                });
                crate::haptics::pressed(ui.ctx(), &touch, crate::haptics::Kind::Detent);
                let down = touch.is_pointer_button_down_on();
                let cap = key.shrink(m.u(0.04));
                let color = tag.map(modules_browser::tag_color);
                match color {
                    Some(light) if on => gear::raised(ui.painter(), cx, cap, Some(light)),
                    _ => gear::seated(ui.painter(), cx, cap, down),
                }
                let (up, low) = cap.split_top_bottom_at_fraction(0.44);
                let words = match color {
                    Some(color) => {
                        let lamp = vec2(m.u(0.75), m.u(0.17));
                        let lamp = Rect::from_center_size(up.center() + vec2(0.0, m.u(0.08)), lamp);
                        ui.painter().rect_filled(lamp, m.u(0.06), color);
                        low
                    }
                    None => cap,
                };
                let ink = gear::key_ink(cx, color.filter(|_| on), 0.95);
                let words = words.shrink2(vec2(m.u(0.08), 0.0));
                let text = match tag {
                    None => "Auto, by its name",
                    Some(_) => label,
                };
                gear::label(ui.painter(), cx, words, Align2::CENTER_CENTER, text, 9, ink);
                if touch.clicked() {
                    chosen = Some(tag);
                }
            }
            false
        });
        if let Some(tag) = chosen {
            let mut sounds = Vec::new();
            for path in targets {
                if self.is_sound(&path) {
                    sounds.push(path);
                } else {
                    let below = self.sounds_below(library, path);
                    sounds.extend(below.into_iter().map(|e| e.path));
                }
            }
            self.tag_index.set_all(&sounds, tag);
            // The rows show it at once, with no ticks over them.
            self.selection = None;
            self.panel.refreshed();
            close = true;
        }
        if close {
            self.popup = None;
        }
    }

    /// Whether `path` is a file this picker lists, by its name.
    fn is_sound(&self, path: &Path) -> bool {
        (path.extension().and_then(|e| e.to_str()))
            .is_some_and(|e| self.exts.iter().any(|x| x.eq_ignore_ascii_case(e)))
    }

    /// Every sample file the user keeps, shallowest and shortest names first (the copy that stays among twins).
    fn sample_files(&self, library: &dyn SongLibrary) -> Vec<SongEntry> {
        match self.my_files.clone() {
            Some(top) => self.sounds_below(library, top),
            None => Vec::new(),
        }
    }

    /// The files in `top` and below it.
    fn sounds_below(&self, library: &dyn SongLibrary, top: PathBuf) -> Vec<SongEntry> {
        const MAX_FOLDERS: usize = 2000;
        let (mut files, mut stack, mut seen) = (Vec::new(), vec![top], 0);
        while let Some(dir) = stack.pop() {
            seen += 1;
            if seen > MAX_FOLDERS {
                break;
            }
            for e in self.read_open(library, &dir) {
                let binned =
                    Some(&e.path) == self.trash.as_ref() || Some(&e.path) == self.bin.as_ref();
                match (e.is_folder, binned) {
                    (_, true) => {}
                    (true, _) => stack.push(e.path),
                    (false, _) => files.push(e),
                }
            }
        }
        files.sort_by(|a, b| {
            let depth = |e: &SongEntry| e.path.components().count();
            (depth(a), a.name.len(), &a.path).cmp(&(depth(b), b.name.len(), &b.path))
        });
        files
    }

    /// `Find duplicates`: reads the user's samples a few a frame ([`Self::scan_step`]). `quiet`: after an import,
    /// nothing is said if there are none.
    fn start_scan(&mut self, library: &dyn SongLibrary, quiet: bool) {
        self.import_pending = false;
        self.import_wait = 0;
        let mut todo = self.sample_files(library);
        let total = todo.len();
        todo.reverse();
        self.scan = Some(Scan {
            todo,
            total,
            seen: std::collections::HashMap::new(),
            dups: Vec::new(),
            quiet,
        });
        self.popup = Some(Popup::Scan);
    }

    /// One frame of the scan: a few files read and fingerprinted (length and hash of the bytes; a file that has the
    /// fingerprint of an earlier one is its twin), the progress in a popup with `Cancel`.
    fn scan_step(&mut self, ctx: &Context, cx: &UiCtx, id: Id, library: &mut dyn SongLibrary) {
        use std::hash::{Hash, Hasher};
        let Some(scan) = &mut self.scan else {
            self.popup = None;
            return;
        };
        for _ in 0..4 {
            let Some(entry) = scan.todo.pop() else {
                break;
            };
            let Ok(bytes) = library.read(&entry.path) else {
                continue;
            };
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            bytes.hash(&mut hasher);
            match scan.seen.entry((bytes.len(), hasher.finish())) {
                std::collections::hash_map::Entry::Occupied(_) => scan.dups.push(entry),
                std::collections::hash_map::Entry::Vacant(slot) => {
                    slot.insert(entry);
                }
            }
        }
        let (done, total) = (scan.total - scan.todo.len(), scan.total);
        let finished = scan.todo.is_empty();
        let items = [
            PopupItem::header(0, 0, format!("Looking for duplicates... {done}/{total}")),
            PopupItem::new(false, 0, 1, "Cancel"),
        ];
        let center = ctx.content_rect().center();
        let result = modal(ctx, cx, id.with("scan"), center, &items);
        ctx.request_repaint();
        if result.close {
            self.scan = None;
            self.popup = None;
        } else if finished && let Some(scan) = self.scan.take() {
            self.popup = match (scan.dups.is_empty(), scan.quiet) {
                (true, true) => None,
                (true, false) => Some(Popup::Message("No duplicates found.".into())),
                (false, _) => Some(Popup::Dups(scan.dups)),
            };
        }
    }

    /// The duplicates found, asked about: `Yes` moves them to `Recently Deleted`, the first copy of each stays.
    fn dups_popup(&mut self, ctx: &Context, cx: &UiCtx, id: Id, library: &mut dyn SongLibrary) {
        let Some(Popup::Dups(dups)) = &self.popup else {
            return;
        };
        let n = dups.len();
        let line = format!(
            "{n} duplicate sample{} found (same content, another name or folder). Move {} to Recently Deleted? The first copy of each stays.",
            if n == 1 { "" } else { "s" },
            if n == 1 { "it" } else { "them" },
        );
        let items = [
            PopupItem::header(0, 0, line),
            PopupItem::new(true, 0, 1, "Yes"),
            PopupItem::new(false, 0, 2, "No"),
        ];
        let center = ctx.content_rect().center();
        let result = modal(ctx, cx, id.with("duplicates"), center, &items);
        if !result.close {
            return;
        }
        let dups = match self.popup.take() {
            Some(Popup::Dups(dups)) => dups,
            _ => Vec::new(),
        };
        if result.selected == Some(true) {
            let dir = self.folders.last().map(|f| f.path.clone());
            if let Step::Changed(done) = self.actions.apply(Opt::Delete, dups, dir, library) {
                self.changed(done);
            }
        }
    }

    /// An action ran that may have changed the folder: read it again and select nothing; a failure shows its message.
    fn changed(&mut self, done: Result<(), String>) {
        self.listing = None;
        if let Some(selection) = &mut self.selection {
            selection.clear();
        }
        self.failed(done);
    }

    fn failed(&mut self, done: Result<(), String>) {
        if let Err(message) = done {
            self.popup = Some(Popup::Message(message));
        }
    }

    fn selected(&self, path: &Path) -> bool {
        self.selection
            .as_ref()
            .is_some_and(|s| s.iter().any(|p| p == path))
    }

    /// The files and folders the list shows: the open folder's for the query, or the search's results.
    fn shown(&self) -> Vec<&SongEntry> {
        let query = self.panel.query();
        let found = self.found.get().map(|found| matching(found, query));
        let listing_below =
            !query.is_empty() || !self.tag_on.is_empty() || !self.shape_on.is_empty();
        match found.filter(|_| listing_below) {
            Some(found) => found.into_iter().map(|f| &f.entry).collect(),
            None => (self.rows(query).into_iter())
                .filter_map(|item| match item {
                    Item::Entry(e) => Some(e),
                    _ => None,
                })
                .collect(),
        }
    }

    /// The selected rows in the list's order, by their file names (the rows show a preset's stem).
    fn picked(&self) -> Vec<SongEntry> {
        let shown = self.shown();
        let picked = shown.into_iter().filter(|e| self.selected(&e.path));
        let named = |e: &SongEntry| SongEntry {
            name: e
                .path
                .file_name()
                .map_or_else(|| e.name.clone(), |n| n.to_string_lossy().into_owned()),
            ..e.clone()
        };
        picked.map(named).collect()
    }

    /// The open folder is the library's bin or in it: the bin's copy of `My Files` from the root's row, or the
    /// Instruments picker's `My Files` › `Recently Deleted`. The ≡ menu then offers `Restore` and `Delete permanently`
    /// (which asks), never `Delete`, which would remove a binned file for good.
    fn in_trash(&self) -> bool {
        let open = self.folders.last().map(|f| &f.path);
        open.zip(self.trash.as_ref())
            .is_some_and(|(open, trash)| open.starts_with(trash))
    }

    /// The open folder was reached through the root's bin row (the header's trail then starts with the bin's note).
    fn opened_from_bin_row(&self) -> bool {
        self.bin.is_some() && self.folders.first().map(|f| &f.path) == self.bin.as_ref()
    }

    /// What the ≡ menu depends on.
    fn menu_state(&self) -> MenuState {
        let picked = self.picked();
        let wav = |e: &SongEntry| {
            !e.is_folder && (e.path.extension()).is_some_and(|x| x.eq_ignore_ascii_case("wav"))
        };
        MenuState {
            selected: picked.len(),
            wav: matches!(&picked[..], [e] if wav(e)),
            in_trash: self.in_trash(),
            paste: self.actions.can_paste(),
            // The web downloads each file: a folder cannot be.
            export: !cfg!(mobile)
                && (cfg!(not(target_arch = "wasm32")) || picked.iter().all(|e| !e.is_folder)),
            reveal: FILE_MANAGER,
            category: self.tags && !self.to_tag().is_empty(),
            // In what the app brings, and on the start page, a sound can be given its type and nothing else.
            type_only: self.tags && !self.in_own_folder(),
            duplicates: self.tags
                && !self.folders.is_empty()
                && !self.in_factory()
                && !self.in_extra()
                && !self.in_library_folder(),
            move_to: self.tags
                && !self.folders.is_empty()
                && !self.in_factory()
                && !self.in_extra()
                && !self.in_library_folder(),
            ..MenuState::default()
        }
    }

    /// The open folder is one of the user's, which the file actions change.
    fn in_own_folder(&self) -> bool {
        !self.folders.is_empty()
            && !self.in_factory()
            && !self.in_extra()
            && !self.in_library_folder()
    }

    /// The open folder is a factory folder, or one inside it, or a category: read-only.
    fn in_factory(&self) -> bool {
        let first = self.folders.first().map(|f| &f.path);
        first.is_some_and(|f| self.factory.iter().any(|d| f.starts_with(d))) || self.in_category()
    }

    /// The open folder is one of the Instruments picker's categories.
    fn in_category(&self) -> bool {
        (self.folders.first()).is_some_and(|f| self.category(&f.path).is_some())
    }

    /// The category whose folder is `path`.
    fn category(&self, path: &Path) -> Option<&categories::Category> {
        let categories = self.categories.as_deref().unwrap_or_default();
        categories.iter().find(|c| c.folder.path == path)
    }

    /// The rows of `folder`, wherever it is below the root: a category's presets, or the folder's listing ([`read`]),
    /// in the second root's file types inside it, a factory folder's samples left out; in the Instruments picker's `My
    /// Files` a `.flmpst` only when it is an instrument's ([`categories::preset_file`]).
    fn read_open(&self, library: &dyn SongLibrary, folder: &Path) -> Vec<SongEntry> {
        if let Some(category) = self.category(folder) {
            return category.items.clone();
        }
        let extra = self.extra.as_ref().filter(|e| {
            let path = e.path.as_deref();
            path.is_some_and(|p| folder.starts_with(p))
        });
        let (exts, module_type) = match extra {
            Some(extra) => (&extra.exts[..], None),
            None => (&self.exts[..], self.module_type),
        };
        let factory = self.factory.iter().any(|d| folder.starts_with(d));
        let group = self.factory_groups.iter().find(|(path, _)| path == folder);
        let mut rows = match group {
            Some((_, sources)) => sources
                .iter()
                .flat_map(|path| read(library, path, exts, module_type, factory))
                .collect(),
            None => read(library, folder, exts, module_type, factory),
        };
        if self.categories.is_some() {
            let instrument = |e: &SongEntry| {
                let preset =
                    (e.path.extension()).is_some_and(|x| x.eq_ignore_ascii_case(PRESET_EXT));
                !preset
                    || library
                        .read(&e.path)
                        .is_ok_and(|b| categories::lists_preset(&b))
            };
            rows.retain(|e| e.is_folder || instrument(e));
        }
        rows
    }

    /// The search's folders and files below the open folder ([`search_bar::Walk`]), walked once: in a folder its rows;
    /// at the root those of `My Files`, the second root, the factory folders and the categories, as the root lists
    /// them. Each folder lists in the picker's order ([`Self::ordered`]).
    fn found(&self, library: &dyn SongLibrary) -> &[Found] {
        self.found.get_or_init(|| {
            let list = |folder: &Path| self.ordered(folder, self.read_open(library, folder));
            let mut walk = Walk::skipping(library.trash());
            match self.folders.last() {
                Some(open) => {
                    let place: Vec<&str> = self.folders.iter().map(|f| f.name.as_str()).collect();
                    walk.add(&list, list(&open.path), &place.join("/"));
                }
                None => {
                    // `Default` is a row of its own; the bin's presets are deleted, no results.
                    let rows = self.rows("").into_iter().filter_map(|item| match item {
                        Item::MyFiles(Some(path)) => Some(folder(MY_FILES, path)),
                        Item::Extra(Extra {
                            name,
                            path: Some(path),
                            ..
                        }) => Some(folder(name, path)),
                        Item::Entry(e) => Some(e.clone()),
                        _ => None,
                    });
                    walk.add(&list, rows.collect(), "");
                }
            }
            walk.found
        })
    }

    /// `rows` of `folder` in the order the picker lists them: a category's as they are, a factory folder's by index
    /// ([`indexed`]), the user's folders first, then files, each `A-Z`.
    fn ordered(&self, folder: &Path, mut rows: Vec<SongEntry>) -> Vec<SongEntry> {
        if self.category(folder).is_some() {
            return rows;
        }
        match self.factory.iter().any(|d| folder.starts_with(d)) {
            true => rows
                .sort_by(|a, b| (b.is_folder.cmp(&a.is_folder)).then_with(|| a.path.cmp(&b.path))),
            false => rows.sort_by(|a, b| {
                (b.is_folder.cmp(&a.is_folder)).then_with(|| natural(&a.name, &b.name))
            }),
        }
        rows
    }

    /// Finds the packs among this frame's hits: folders holding more than [`PACK_MIN`] audio hits ([`Self::arrange`]).
    fn plan_packs(&mut self, library: &dyn SongLibrary, query: &str) {
        let filtering = !self.tag_on.is_empty() || !self.shape_on.is_empty();
        if !self.tags || (query.is_empty() && !filtering) {
            self.packs.clear();
            return;
        }
        let mut counts: Vec<(&str, usize)> = Vec::new();
        for found in matching(self.found(library), query) {
            if found.entry.is_folder {
                continue;
            }
            match counts.iter_mut().find(|(place, _)| *place == found.place) {
                Some((_, n)) => *n += 1,
                None => counts.push((&found.place, 1)),
            }
        }
        self.packs = (counts.into_iter())
            .filter(|(_, n)| *n > PACK_MIN)
            .map(|(place, _)| place.to_owned())
            .collect();
    }

    /// The hits of a sample search as one flat list of samples (owner, 12.12.: no folders, no heads): the loose and
    /// small folders' samples first, the hits of big packs after them, so that a big pack does not bury the rest.
    fn arrange<'a>(&'a self, rows: Vec<Item<'a>>) -> Vec<Item<'a>> {
        let in_pack = |item: &Item| matches!(item, Item::Found(f) if self.packs.contains(&f.place));
        let (packed, mut loose): (Vec<_>, Vec<_>) = rows.into_iter().partition(in_pack);
        loose.extend(packed);
        loose
    }

    /// The search rows for `query`: at the root `Default` if its name holds it, then the found folders and presets that
    /// do.
    fn search_rows<'a>(&'a self, query: &str, library: &dyn SongLibrary) -> Vec<Item<'a>> {
        let default = self.folders.is_empty() && self.default_row;
        let default = default && Query::new(query).matches(DEFAULT);
        let default = default.then_some(Item::Default);
        default
            .into_iter()
            .chain(self.found_rows(query, self.found(library)))
            .collect()
    }

    /// The search rows of `found` whose name holds `query`, ignoring case.
    fn found_rows<'a>(&self, query: &str, found: &'a [Found]) -> Vec<Item<'a>> {
        matching(found, query)
            .into_iter()
            .map(Item::Found)
            .collect()
    }

    /// Reads the root's factory rows: the folders and presets of every factory folder. A row of our own bank gives way
    /// to an imported content row of the same name and kind.
    fn read_factory(&mut self, library: &dyn SongLibrary) {
        let read = |folder: &PathBuf| read(library, folder, &self.exts, self.module_type, true);
        let mut listings: Vec<Vec<SongEntry>> = self.factory.iter().map(read).collect();
        self.factory_groups.clear();
        self.factory_counts.clear();
        if self.module_type == Some(1) {
            for (root, listing) in self.factory.iter().zip(&mut listings) {
                let mut merged = Vec::new();
                for mut entry in std::mem::take(listing) {
                    if entry.is_folder {
                        let source = entry.path.clone();
                        entry.name = categories::category(1, &entry.name)
                            .unwrap_or(&entry.name)
                            .to_owned();
                        entry.path = root.join(&entry.name);
                        if let Some((_, sources)) = self
                            .factory_groups
                            .iter_mut()
                            .find(|(path, _)| *path == entry.path)
                        {
                            sources.push(source);
                            continue;
                        }
                        self.factory_groups.push((entry.path.clone(), vec![source]));
                    }
                    merged.push(entry);
                }
                *listing = merged;
            }
        }
        let theirs: Vec<(bool, String)> = (listings.iter().flatten())
            .filter(|e| !content::is_factory(&e.path))
            .map(|e| (e.is_folder, e.name.clone()))
            .collect();
        let clash = |e: &SongEntry| (theirs.iter()).any(|(f, n)| *f == e.is_folder && *n == e.name);
        for listing in &mut listings {
            listing.retain(|e| !content::is_factory(&e.path) || !clash(e));
        }
        let folders = listings.iter().flatten().filter(|e| e.is_folder);
        let sounds = listings.iter().flatten().filter(|e| !e.is_folder);
        // Loops and wave shapes lie in no folder.
        self.factory_count = match (folders.clone().count(), sounds.count()) {
            (0, 1) => "1 sound".to_owned(),
            (0, n) if n > 1 => format!("{n} sounds"),
            (n, _) => folders_text(n),
        };
        // The start page counts them as it is read; `FACTORY` shows how much is in each.
        if self.tags {
            for e in folders {
                let inside = library.list(Some(&e.path)).unwrap_or_default();
                let text = match inside.iter().filter(|e| !e.is_folder).count() {
                    0 => folders_text(inside.len()),
                    1 => "1 sound".to_owned(),
                    n => format!("{n} sounds"),
                };
                self.factory_counts.push((e.path.clone(), text));
            }
        }
        self.factory_listing = Some(listings);
    }

    /// The rows for `query`: at the root `My Files`, then `Default` in a module scope, then `Recently Deleted` once it
    /// holds the scope's presets, then the factory folders' folders, then their presets: each kind from every factory
    /// folder in turn, ours first, each folder's in index order (the DW Sampler's `EXP` categories after the others);
    /// in a folder its folders, then its presets, each `A-Z` in the user's files and in index order in a factory
    /// folder. Only those whose name holds `query`, ignoring case.
    fn rows(&self, query: &str) -> Vec<Item<'_>> {
        if self.folders.is_empty() {
            let lower = Query::new(query);
            let my_files = Item::MyFiles(self.my_files.as_deref());
            let root = std::iter::once(my_files)
                .chain(self.extra.as_ref().map(Item::Extra))
                .chain(self.default_row.then_some(Item::Default))
                .chain(self.bin.as_deref().map(Item::Bin));
            let root = root.filter(|item| lower.matches(item.name()));
            let factory = self.factory_listing.as_deref().unwrap_or_default();
            let mut factory: Vec<_> = factory.iter().flat_map(|f| indexed(f, query)).collect();
            // At the root: every folder before every preset; the sort is stable, so each kind keeps the folders' order.
            factory.sort_by_key(|e| !e.is_folder);
            let categories = self.categories.as_deref().unwrap_or_default();
            let categories =
                (categories.iter().map(|c| &c.folder)).filter(|e| lower.matches(&e.name));
            let rows = root.chain(factory.into_iter().chain(categories).map(Item::Entry));
            return rows.collect();
        }
        let listing = self.listing.as_deref().unwrap_or_default();
        // A category keeps its index order.
        if self.in_category() {
            let lower = Query::new(query);
            let rows = listing.iter().filter(|e| lower.matches(&e.name));
            return rows.map(Item::Entry).collect();
        }
        let mut rows = indexed(listing, query);
        if !self.in_factory() {
            rows.sort_by(|a, b| {
                let age = match self.newest && !a.is_folder {
                    true => b.recency.cmp(&a.recency),
                    false => Ordering::Equal,
                };
                (b.is_folder.cmp(&a.is_folder))
                    .then(age)
                    .then_with(|| natural(&a.name, &b.name))
            });
        }
        // `My Files` ends in the library folders.
        let lower = Query::new(query);
        let roots = (self
            .in_my_files()
            .then_some(&self.roots)
            .into_iter()
            .flatten())
        .filter(|e| lower.matches(&e.name));
        rows.into_iter().chain(roots).map(Item::Entry).collect()
    }

    /// The sample browser's start page: three big drawers for what the
    /// app brings and the user's own sounds, and `FAVORITES`, the folders with a star, as the rows of a cabinet.
    fn start_page<'a>(&'a self) -> Vec<PanelRow<'a, Item<'a>>> {
        let mut rows = Vec::new();
        for (i, place) in Drawer::ALL.into_iter().enumerate() {
            let sub = match self.own_folder(place) {
                Some(path) => (self.counts.iter())
                    .find(|(p, _)| *p == path)
                    .map(|(_, text)| text.as_str()),
                None => Some(self.factory_count.as_str()),
            };
            let item = Item::Place(place);
            rows.push(PanelRow {
                sub,
                ..plain_row(item, RowKind::Drawer(item, i as u8))
            });
        }
        let shelf = |item: Item<'a>, name: Option<&'a str>, sub| PanelRow {
            sub,
            name: name.unwrap_or(item.name()),
            ..plain_row(item, RowKind::Shelf(item))
        };
        let folders = || self.starred.iter().filter(|e| e.is_folder);
        let sounds = || self.starred.iter().filter(|e| !e.is_folder);
        rows.push(head_row("Favourites"));
        if self.starred.is_empty() {
            rows.push(PanelRow {
                name: "Hold a folder or tap a star to keep it here",
                ..plain_row(Item::Default, RowKind::Note)
            });
        }
        rows.extend(folders().map(|e| PanelRow {
            star: true,
            ..shelf(Item::Entry(e), None, self.count_of(&e.path))
        }));
        rows.extend(sounds().map(|e| PanelRow {
            star: true,
            ..self.sound_row(e)
        }));
        let more = self.my_files.is_some() || self.bin.is_some();
        rows.extend(more.then(|| head_row("More")));
        let phone = self.my_files.as_deref().map(|p| Item::MyFiles(Some(p)));
        rows.extend(phone.map(|item| shelf(item, Some("On the phone"), None)));
        let bin = self.bin.as_deref().map(Item::Bin);
        rows.extend(bin.map(|item| shelf(item, Some("Deleted files"), None)));
        rows
    }

    /// The row of the sound `e` on a page of folders.
    fn sound_row<'a>(&self, e: &'a SongEntry) -> PanelRow<'a, Item<'a>> {
        let item = Item::Entry(e);
        let kind = match self.selected(&e.path) {
            true => RowKind::Selected(item),
            false => RowKind::Enabled(item),
        };
        let tag = self.tag_index.tag(&e.path, &e.name);
        let color = tag.map(modules_browser::tag_color);
        PanelRow {
            file: item.audio(),
            star: self.is_favorite(&e.path),
            accent: color,
            mark: tag.zip(color).map(|(t, c)| Mark::Pill(t.label(), c)),
            picked: self.is_picked(item),
            ..plain_row(item, kind)
        }
    }

    /// The start page's `FACTORY`: the folders the app brings and those of imported content, by kind, then the sounds
    /// that lie in none.
    fn factory_page(&self) -> Vec<PanelRow<'_, Item<'_>>> {
        let all = self.factory_listing.as_deref().unwrap_or_default();
        let folders: Vec<&SongEntry> = all.iter().flatten().filter(|e| e.is_folder).collect();
        let mut rows = Vec::new();
        for (kind, name) in KINDS.into_iter().enumerate() {
            let of: Vec<_> = (folders.iter())
                .filter(|e| kind_of(&e.name) == kind)
                .collect();
            if of.is_empty() {
                continue;
            }
            rows.push(head_row(name));
            for e in of {
                let item = Item::Entry(e);
                rows.push(PanelRow {
                    star: self.is_favorite(&e.path),
                    sub: self.count_of(&e.path),
                    ..plain_row(item, RowKind::Shelf(item))
                });
            }
        }
        rows.extend((all.iter().flatten().filter(|e| !e.is_folder)).map(|e| self.sound_row(e)));
        rows
    }

    /// The rows' names, for `query`, once the folders `path` are opened from the root one by one, as clicks would.
    #[cfg(test)]
    pub(crate) fn names_in(&mut self, library: &dyn SongLibrary, path: &[&str]) -> Vec<String> {
        self.read_factory(library);
        for name in path {
            let rows = self.rows("");
            let folder = match rows.into_iter().find(|i| i.name() == *name) {
                Some(Item::MyFiles(Some(path))) => SongEntry {
                    name: MY_FILES.into(),
                    path: path.to_owned(),
                    is_folder: true,
                    recency: 0,
                },
                Some(Item::Entry(e)) if e.is_folder => e.clone(),
                Some(Item::Extra(Extra {
                    name,
                    path: Some(path),
                    ..
                })) => folder(name, path),
                other => panic!("{name}: {other:?}"),
            };
            self.folders.push(folder);
            let path = self.folders.last().unwrap().path.clone();
            self.listing = Some(self.read_open(library, &path));
        }
        self.rows("")
            .into_iter()
            .map(|i| i.name().to_owned())
            .collect()
    }

    /// The root's title.
    #[cfg(test)]
    pub(crate) fn root_title(&self) -> &str {
        &self.title
    }

    /// The path of the row named `name`, a file the picker would pick.
    #[cfg(test)]
    pub(crate) fn path_of(&self, name: &str) -> Option<PathBuf> {
        match self.rows("").into_iter().find(|i| i.name() == name)? {
            Item::Entry(e) if !e.is_folder => Some(e.path.clone()),
            _ => None,
        }
    }

    /// The header's text: the root's title at the root; in a folder the breadcrumb ([`crumb_text`]) from the root's
    /// title down to the open folder. The bin's crumb is its note (`Recently Deleted (automatically deleted after 30
    /// days)`), as SONGS': first in the trail from the root's bin row, or in its place below the Instruments picker's
    /// `My Files`.
    fn header(&self) -> String {
        if self.folders.is_empty() && self.in_drawer {
            return crumb_text([self.title.as_str(), Drawer::Factory.name()]);
        }
        if self.folders.is_empty() {
            // The Back arrow shows at a nested list's root too.
            return match self.nested {
                true => crumb_text([self.title.as_str()]),
                false => self.title.clone(),
            };
        }
        let (first, folders) = match self.opened_from_bin_row() {
            true => (bin_crumb(), &self.folders[1..]),
            false => (self.title.clone(), &self.folders[..]),
        };
        // The bin opened as a folder of `My Files` (the Instruments picker's) reads as the bin's note too.
        let names: Vec<String> = (folders.iter())
            .map(|f| match Some(&f.path) == self.trash.as_ref() {
                true => bin_crumb(),
                false => f.name.clone(),
            })
            .collect();
        crumb_text(std::iter::once(first.as_str()).chain(names.iter().map(String::as_str)))
    }

    /// `item` is the last pick.
    fn is_picked(&self, item: Item) -> bool {
        match (item, &self.picked) {
            (Item::Default, Some(None)) => true,
            (Item::Entry(e), Some(_)) if e.is_folder => self.holds_pick(&e.path),
            (Item::MyFiles(Some(path)) | Item::Bin(path), Some(_)) => self.holds_pick(path),
            (
                Item::Extra(Extra {
                    path: Some(path), ..
                }),
                Some(_),
            ) => self.holds_pick(path),
            (Item::Entry(e), Some(Some(path))) => same_file(&e.path, path),
            (Item::Found(f), Some(Some(path))) => {
                !f.entry.is_folder && same_file(&f.entry.path, path)
            }
            _ => false,
        }
    }

    /// `folder`, a row of the open folder, is the one the last pick was made in, or one above it.
    fn holds_pick(&self, folder: &Path) -> bool {
        let depth = self.folders.len();
        let open = self.folders.iter().map(|f| &f.path);
        self.picked_in.get(depth).is_some_and(|f| f == folder) && open.eq(&self.picked_in[..depth])
    }
}

/// A factory folder's rows for `query` (a factory bank keeps the index order): those whose name holds `query`, ignoring
/// case; folders first, then files, each by the bytes of their paths.
fn indexed<'a>(entries: &'a [SongEntry], query: &str) -> Vec<&'a SongEntry> {
    let query = Query::new(query);
    let mut rows: Vec<_> = (entries.iter())
        .filter(|e| query.matches(&e.name))
        .collect();
    rows.sort_by(|a, b| (b.is_folder.cmp(&a.is_folder)).then_with(|| a.path.cmp(&b.path)));
    rows
}

/// The `A-Z` compare of the user's files, natural alphanumeric: a run of digits by its value, anything else without
/// case, so `Grand 2` comes before `Grand 10`; names that tie so (`Grand 02`, `Grand 2`) compare by their bytes.
pub(crate) fn natural(a: &str, b: &str) -> Ordering {
    let (mut x, mut y) = (a.chars().peekable(), b.chars().peekable());
    loop {
        let order = match (x.peek().copied(), y.peek().copied()) {
            (None, None) => return a.cmp(b),
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(c), Some(d)) if c.is_ascii_digit() && d.is_ascii_digit() => {
                let (n, m) = (number(&mut x), number(&mut y));
                n.len().cmp(&m.len()).then_with(|| n.cmp(&m))
            }
            (Some(c), Some(d)) => {
                x.next();
                y.next();
                c.to_lowercase().cmp(d.to_lowercase())
            }
        };
        if order.is_ne() {
            return order;
        }
    }
}

/// The digits at the start of `chars`, taken off it, without their leading zeros.
fn number(chars: &mut Peekable<Chars>) -> String {
    let digits: String = std::iter::from_fn(|| chars.next_if(char::is_ascii_digit)).collect();
    digits.trim_start_matches('0').to_owned()
}

/// A long press then a drag on `item`: an audio file's row drags the file out to the playlist
/// ([`crate::ui::file_drag`]).
fn drag_out(ctx: &Context, item: Item) -> Go {
    let entry = match item {
        Item::Entry(e) => e,
        Item::Found(f) => &f.entry,
        _ => return Go::Dragged,
    };
    if !entry.is_folder && crate::project_files::is_audio(&entry.path) {
        crate::ui::file_drag::start(ctx, &entry.path, &entry.name);
    }
    Go::Dragged
}

/// A row of the start page and its drawers without anything beside its name.
fn plain_row<'a>(item: Item<'a>, kind: RowKind<Item<'a>>) -> PanelRow<'a, Item<'a>> {
    PanelRow {
        file: None,
        star: false,
        accent: None,
        name: item.name(),
        folder: item.is_folder(),
        sub: None,
        kind,
        picked: false,
        mark: None,
        sign: None,
    }
}

/// A heading between them.
fn head_row(name: &str) -> PanelRow<'_, Item<'_>> {
    PanelRow {
        name,
        ..plain_row(Item::Default, RowKind::Section)
    }
}

/// How a drawer says that `n` folders are in it.
fn folders_text(n: usize) -> String {
    match n {
        0 => "empty".to_owned(),
        1 => "1 folder".to_owned(),
        n => format!("{n} folders"),
    }
}

/// `a` and `b` name the same file: component by component, without case where the file system ignores it
/// ([`FOLD_CASE`]), as a revealed pad sample's path may be written ([`PresetPicker::reveal`]).
fn same_file(a: &Path, b: &Path) -> bool {
    inside(a, b, FOLD_CASE) && inside(b, a, FOLD_CASE)
}

fn folder(name: &str, path: &Path) -> SongEntry {
    SongEntry {
        name: name.into(),
        path: path.to_owned(),
        is_folder: true,
        recency: 0,
    }
}

/// A popup's items: the ≡ menu at its button, or a message's lines and choices (`true` is `OK` or `Yes`).
enum Items {
    Options(Pos2, Vec<PopupItem<Opt>>),
    Answer(Vec<PopupItem<bool>>),
}

/// The items of `popup`, the ≡ menu's from `state`. A message is its line, then `OK`; the question its line, then
/// `Yes` / `No` (as the app's messages).
fn popup_items(popup: &Popup, state: MenuState) -> Items {
    let (line, choices): (&str, &[(bool, &'static str)]) = match popup {
        Popup::Options(at) => return Items::Options(*at, options_menu(state)),
        Popup::Message(line) => (line, &[(true, "OK")]),
        Popup::Confirm(line) => (line, &[(true, "Yes"), (false, "No")]),
        // Drawn by their own functions, never listed here.
        Popup::Category | Popup::MoveTo(_) | Popup::Scan | Popup::Dups(_) => ("", &[]),
    };
    let header = PopupItem::header(0, 0, line.to_owned());
    let choices = (1..)
        .zip(choices)
        .map(|(row, &(yes, label))| PopupItem::new(yes, 0, row, label));
    Items::Answer(std::iter::once(header).chain(choices).collect())
}

/// `items` in a popup centred on `at` inside the screen, modal over the panel too ([`popup::show`]).
pub(crate) fn modal<T: Copy>(
    ctx: &Context,
    cx: &UiCtx,
    id: Id,
    at: Pos2,
    items: &[PopupItem<T>],
) -> PopupResult<T> {
    // The panels under it learn that a popup is open (or was a moment ago): the press that picks an item is not a press
    // on the control below it ([`popup_swallows_press`]).
    let frame = ctx.cumulative_frame_nr();
    ctx.data_mut(|d| d.insert_temp(Id::new("popup shown in frame"), frame));
    popup::show(ctx, id, at, ctx.content_rect(), items, cx)
}

/// Whether the press that is down now began while a popup was open: a tap on one of its items must not count as a
/// press on the control under it (a knob would show what it does for the length of the tap). Call it once a frame.
pub(crate) fn popup_swallows_press(ctx: &Context) -> bool {
    let (frame, key) = (
        ctx.cumulative_frame_nr(),
        Id::new("press began under a popup"),
    );
    let shown: Option<u64> = ctx.data(|d| d.get_temp(Id::new("popup shown in frame")));
    let down = ctx.input(|i| i.pointer.any_down());
    let mut swallowed: bool = ctx.data(|d| d.get_temp(key)).unwrap_or(false);
    if !down {
        swallowed = false;
    } else if shown.is_some_and(|f| f + 1 >= frame) {
        swallowed = true;
    }
    ctx.data_mut(|d| d.insert_temp(key, swallowed));
    swallowed
}

/// A library seen through [`PresetPicker::show`]: it lists and reads, and changes nothing.
struct ReadOnly<'a>(&'a dyn SongLibrary);

impl SongLibrary for ReadOnly<'_> {
    fn list(&self, folder: Option<&Path>) -> io::Result<Vec<SongEntry>> {
        self.0.list(folder)
    }

    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        self.0.read(path)
    }

    fn store(&mut self, _: &str, _: &[u8]) -> io::Result<()> {
        Err(io::ErrorKind::Unsupported.into())
    }

    /// The search leaves the bin out ([`crate::ui::search_bar::Walk`]).
    fn trash(&self) -> Option<PathBuf> {
        self.0.trash()
    }
}

/// `folder`'s folders and files of any of `exts`, each file named by its stem; with `module_type`, only the presets that
/// load into that module type ([`crate::project_files::fits`]). A missing or unreadable folder is empty, and so is an
/// unreadable preset.
///
/// A folder sharing a program's stem, without case, is that program's sample folder and is left out: a DW program's
/// zones are in the folder next to the `.dwp` that has the `.dwp`'s base name, and the Essential Pianos presets keep
/// theirs so too.
/// - `hide_samples` (a read-only factory or content folder): a program is any listed file but an audio file
///   ([`SAMPLE_EXTS`]); a picker that lists no programs there (the sample picker) lists the folder.
/// - Otherwise (the user's files): only a `.dwp` or `.sfz`, listed or not, without case (an `.sfz` the instrument
///   builder makes keeps its samples so). A folder the user makes beside their preset of its name is theirs, and lists.
fn read(
    library: &dyn SongLibrary,
    folder: &Path,
    exts: &[&str],
    module_type: Option<u16>,
    hide_samples: bool,
) -> Vec<SongEntry> {
    let entries = library.list(Some(folder)).unwrap_or_default();
    // The `.dwp` and `.sfz` files' stems, listed or not, before `keep` names the files by their stems.
    let program =
        |x: &std::ffi::OsStr| x.eq_ignore_ascii_case(DWP_EXT) || x.eq_ignore_ascii_case(SFZ_EXT);
    let dwps: Vec<String> = (entries.iter())
        .map(|e| e.path.as_path())
        .filter(|name| name.extension().is_some_and(program))
        .filter_map(|name| Some(name.file_stem()?.to_string_lossy().to_lowercase()))
        .collect();
    let keep = |mut entry: SongEntry| {
        if !entry.is_folder {
            let name = Path::new(&entry.name);
            if !name
                .extension()
                .is_some_and(|e| exts.iter().any(|x| e.eq_ignore_ascii_case(x)))
            {
                return None;
            }
            // ponytail: reads each `.flmpst` whole for its HEAD, once per folder opened; a header-only read on the
            // library if user folders grow large.
            if !fits(name, module_type, || library.read(&entry.path).ok()) {
                return None;
            }
            entry.name = name.file_stem()?.to_string_lossy().into_owned();
        }
        Some(entry)
    };
    let listed: Vec<SongEntry> = entries.into_iter().filter_map(keep).collect();
    let audio = |e: &SongEntry| {
        let ext = e.path.extension();
        ext.is_some_and(|x| SAMPLE_EXTS.iter().any(|a| x.eq_ignore_ascii_case(a)))
    };
    let programs: Vec<String> = match hide_samples {
        true => (listed.iter())
            .filter(|e| !e.is_folder && !audio(e))
            .filter_map(|e| Some(e.path.file_stem()?.to_string_lossy().to_lowercase()))
            .collect(),
        false => dwps,
    };
    let samples = |e: &SongEntry| e.is_folder && programs.contains(&e.name.to_lowercase());
    listed.into_iter().filter(|e| !samples(e)).collect()
}

pub mod categories;

#[cfg(test)]
mod tests;

/// Turns `value` on in a list of lit filters, or off when it is lit.
fn toggle<T: PartialEq>(lit: &mut Vec<T>, value: T) {
    match lit.iter().position(|v| *v == value) {
        Some(at) => {
            lit.remove(at);
        }
        None => lit.push(value),
    }
}
