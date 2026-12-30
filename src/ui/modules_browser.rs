//! The Modules side browser: the modules a rack can add, by section, with search. The rack opens it from `Add Module`
//! and from a card's `Insert above` / `Insert below` / `Replace`; the caller keeps a [`ModulesBrowser`] while it is
//! open and applies a pick with [`add_module`], a `Paste` of the clipboard's modules with [`crate::ui::rack::paste`].
//! `Rack Preset` and `Instrument` hand over to the rack preset list and the Instruments list, shown in the same panel
//! (`ui::views::preset_picker`), whose Back comes back here.
//!
//! The SYNTH section (`3x Osc` to `Transistor Bass`) is a section like the others: a pick adds an instrument module
//! with the registry defaults and a fresh id, from `Add Module` and from `Insert above` / `Insert below` / `Replace`,
//! like any module. But `Paste` puts instrument modules only into a channel whose primary lane is a notes lane, and
//! the picker follows the same rule: on any other channel (drums, audio, effect track, master) the list leaves out
//! `Instrument`, the SYNTH section and the plugin instruments, and on all but a drum channel the NOTE EFFECT section
//! too (issue #40). The caller says which with
//! `show`'s [`Takes`], from [`crate::ui::rack::takes`], whose instruments are the one predicate `Paste` and a rack
//! preset's load use too.
//!
//! The current row is the last pick of the session.
//!
//! `Paste` is always listed and enabled: the clipboard holds the modules a card's `Copy` or the rack's `Copy Rack` put
//! there, and what does not fit the channel is the caller's `Cannot paste module`.
//!
//! `Sort` orders the list ([`ModuleOrdering`]): the picker's own "Category" is the sections table; its menu offers
//! `A-Z` and `Category` (never `Top Level`), the current one highlighted. Each opening is in Category unless the stored
//! `ModuleBrowserOrdering` names an ordering ([`crate::settings::Settings::module_ordering`], set into
//! [`ModulesBrowser::sort`]); the caller stores a pick there at once. "Top Level"'s item types are the actions, the
//! instruments and the effects (note effects included), its per-type index the module type id, and it has no section
//! rows; A-Z leaves out the grouping flags and so sorts the actions in with the modules.
//!
//! The panel itself, `SidePanel`, is shared with the preset picker ([`crate::ui::preset_picker`]).

pub(crate) mod deck;
pub(crate) mod look;

use eframe::egui::text::{CCursor, CCursorRange};
use eframe::egui::text_edit::TextEditState;
use eframe::egui::{
    Align, Align2, Area, Color32, Context, Id, Key, LayerId, Order, Pos2, Rect, Sense, TextEdit,
    emath::TSTransform, pos2, vec2,
};

use crate::icons::{IconId, draw_icon};
use crate::keymap;
use crate::metrics::{FontSize, Metrics};
use crate::params::{self, Role};
use crate::song::{ModuleInstance, Rack, SynthKind};
use crate::theme::DISABLED_ALPHA;
use crate::ui::buttons::{close_x, outline_circle_button};
use crate::ui::picker_preview::{Audition, GEAR_STRIP_H, KEYS_H, KeyStrip, STRIP_H, SampleStrip};
use crate::ui::popup::{PopupItem, PopupResult};
use crate::ui::preset_picker::{modal, natural};
use crate::ui::rack::glyph::{self, Sign};
use crate::ui::search_bar::{self, Mark, RowLook, SearchBar};
use crate::ui::widgets::{gear, shrink, truncated, truncated_bold};
use crate::ui::{Finger, UiCtx, anim, fingers, focus, focus_lost, scroller, sheet};
use honeydew_audio::lemon;

use Entry::Module as M;
use SynthKind as S;

/// An entry of the list: the three actions, an instrument or an effect.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Entry {
    Paste,
    RackPreset,
    /// The Instruments list, whose pick adds an instrument loaded with the preset.
    Instrument,
    /// An instrument module; addable only into a channel that takes instruments.
    Synth(SynthKind),
    /// An effect or note effect, by type id.
    Module(u16),
    /// An installed third-party plugin (desktop): an instrument is addable only into a channel that takes instruments.
    Plugin(PluginEntry),
    /// A section header that folds its entries (the Category list): a tap opens or closes it, it is never added.
    Section(&'static str),
}

/// An installed plugin as the list shows it ([`crate::plugins::available`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PluginEntry {
    /// `format:id`.
    pub uid: &'static str,
    /// Its name and format, `Name (VST3)`.
    pub name: &'static str,
    pub instrument: bool,
}

impl Entry {
    /// The module's symbol; the actions have none.
    fn sign(self) -> Option<Sign> {
        match self {
            Self::Synth(kind) => Some(glyph::sign(kind.type_id(), None)),
            Self::Module(id) => Some(glyph::sign(id, None)),
            Self::Plugin(plugin) => {
                let id = crate::song::plugin::PLUGIN_EFFECT;
                Some(glyph::sign(id, Some(plugin.uid)))
            }
            Self::Paste | Self::RackPreset | Self::Instrument | Self::Section(_) => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Paste => "Paste",
            Self::RackPreset => "Rack Preset",
            Self::Instrument => "Instrument",
            Self::Synth(kind) => kind.label(),
            Self::Module(id) => params::module_spec(id).map_or("", |s| s.display_name),
            Self::Plugin(plugin) => plugin.name,
            Self::Section(label) => label,
        }
    }
}

/// The sections of the installed plugins, after [`SECTIONS`]: instruments, then effects.
fn plugin_sections() -> [(&'static str, Vec<Entry>); 2] {
    use crate::song::plugin::intern;
    let (mut instruments, mut effects) = (Vec::new(), Vec::new());
    for plugin in crate::plugins::available() {
        let instrument = plugin.kind == crate::plugins::PluginKind::Instrument;
        let entry = Entry::Plugin(PluginEntry {
            uid: intern(&plugin.uid),
            name: intern(&format!("{} ({})", plugin.name, plugin.format)),
            instrument,
        });
        if instrument {
            &mut instruments
        } else {
            &mut effects
        }
        .push(entry);
    }
    [
        ("PLUGIN INSTRUMENTS", instruments),
        ("PLUGIN EFFECTS", effects),
    ]
}

/// A row of the list: a section header (upper case, on a darker band) or an entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    Section(&'static str),
    Item(Entry),
}

impl Row {
    /// The section label or the entry name.
    pub fn name(self) -> &'static str {
        match self {
            Self::Section(label) => label,
            Self::Item(entry) => entry.name(),
        }
    }
}

/// The plugin the browser no longer offers: Room One took its place, as it did the Lemon Reverb's (owner, 30.12.).
const GONE: &str = "Lemon Delay";

/// The Modules sections: [`SECTIONS`], then Lemon Studio's built-in plugins ([`crate::plugins::builtin`]), on every
/// platform, in their own, LEMON STUDIO (#86): the instruments, then the effects, each by name.
fn sections() -> Vec<(Option<&'static str>, Vec<Entry>)> {
    let mut lemon: Vec<_> = (crate::plugins::builtin::all().iter())
        .filter(|plugin| plugin.name != GONE)
        .map(|plugin| PluginEntry {
            uid: plugin.uid,
            name: plugin.name,
            instrument: plugin.instrument(),
        })
        .collect();
    lemon.sort_by(|a, b| (b.instrument.cmp(&a.instrument)).then_with(|| natural(a.name, b.name)));
    // Honeydew's own Lemon Limiter is a module, not a plugin, but it belongs here and nowhere else (owner, 12.12.): it
    // joins the effects by name.
    let mut lemon: Vec<(bool, Entry)> = (lemon.into_iter())
        .map(|p| (p.instrument, Entry::Plugin(p)))
        .chain([(false, M(lemon::LIMITER))])
        .collect();
    lemon.sort_by(|a, b| (b.0.cmp(&a.0)).then_with(|| natural(a.1.name(), b.1.name())));
    let lemon = (
        Some("LEMON STUDIO"),
        lemon.into_iter().map(|(_, e)| e).collect(),
    );
    (SECTIONS.iter())
        .map(|&(header, entries)| (header, entries.to_vec()))
        .chain([lemon])
        .collect()
}

/// The alpha of a chip that is not lit.
const CHIP_OFF_ALPHA: f32 = 0.55;

/// The height of the line of filter chips.
/// A chip's height (U), its font a size up from before.
const CHIP_H: f32 = 1.6;

/// A tile's height in rows, its gap, the tint of its fill and the alpha of its examples line.
const TILE_H: f32 = 1.7;
const TILE_GAP: f32 = 0.3;
const TILE_RADIUS: f32 = 0.45;
const TILE_SUB_ALPHA: f32 = 0.7;
/// The text size of a coloured row (smaller than a plain row's).
const COLOR_ROW_FONT: FontSize = FontSize::Pt14;

/// A category's colour: one of the app's sixteen, the same as its modules' symbols have in the rack.
pub(crate) fn section_color(label: &str) -> Color32 {
    use crate::theme::Tint as T;
    gear::hue(match label {
        "INSTRUMENTS" => T::Green,
        "MODULATORS" => T::Magenta,
        "DYNAMICS" => T::Ochre,
        "EQ & FILTER" => T::Sky,
        "DISTORTION" => T::Coral,
        "REVERB & DELAY" => T::Indigo,
        "MOVEMENT" => T::Violet,
        "STEREO" => T::Teal,
        "PITCH & TIME" => T::Blue,
        "NOTE EFFECTS" => T::Rose,
        "LEMON STUDIO" => T::Olive,
        "PLUGIN EFFECTS" => T::Steel,
        "PLUGIN INSTRUMENTS" => T::Orange,
        _ => T::Sand,
    })
}

/// A category's symbol, that of its best known module.
fn section_sign(label: &str) -> Sign {
    match label {
        "INSTRUMENTS" => Sign::Keys,
        "MODULATORS" => Sign::Lfo,
        "DYNAMICS" => Sign::Comp,
        "EQ & FILTER" => Sign::Eq,
        "DISTORTION" => Sign::Drive,
        "REVERB & DELAY" => Sign::Reverb,
        "MOVEMENT" => Sign::Chorus,
        "STEREO" => Sign::Width,
        "PITCH & TIME" => Sign::Pitch,
        "NOTE EFFECTS" => Sign::Arp,
        "TOOLS" => Sign::Tuner,
        "LEMON STUDIO" => Sign::Synth,
        _ => Sign::Plugin,
    }
}

/// A category's name as the tiles, the crumb and the pills show it.
pub(crate) fn section_name(label: &str) -> &'static str {
    match label {
        "INSTRUMENTS" => "Instruments",
        "MODULATORS" => "Modulators",
        "DYNAMICS" => "Dynamics",
        "EQ & FILTER" => "EQ & Filter",
        "DISTORTION" => "Distortion",
        "REVERB & DELAY" => "Reverb & Delay",
        "MOVEMENT" => "Movement",
        "STEREO" => "Stereo",
        "PITCH & TIME" => "Pitch & Time",
        "NOTE EFFECTS" => "Note Effects",
        "TOOLS" => "Tools",
        "LEMON STUDIO" => "Lemon Studio",
        _ => "Plugins",
    }
}

/// A sample tag's colour (the sample browser's filters, waves and words): one of the app's sixteen, the same for the
/// sound wherever it shows.
///
/// No two are alike (owner, 29.12.): there are more kinds of sound than colours, so seven are a much lighter or a much
/// darker one.
pub(crate) fn tag_color(tag: crate::ui::sample_tags::Tag) -> Color32 {
    use crate::ui::sample_tags::Tag;
    let color = gear::hue(tag_tint(tag));
    match tag {
        Tag::Lead | Tag::Keys | Tag::Riser | Tag::Ambient | Tag::Fx => {
            gear::mix(color, Color32::WHITE, 0.5)
        }
        Tag::Guitar | Tag::Brass => gear::mix(color, Color32::BLACK, 0.42),
        _ => color,
    }
}

/// Which of the sixteen a sample tag has.
pub(crate) fn tag_tint(tag: crate::ui::sample_tags::Tag) -> crate::theme::Tint {
    use crate::theme::Tint as T;
    use crate::ui::sample_tags::Tag;
    match tag {
        Tag::Kick => T::Red,
        Tag::Snare => T::Orange,
        Tag::Clap => T::Coral,
        Tag::Hat => T::Ochre,
        Tag::Cymbal => T::Sand,
        Tag::Tom => T::Rose,
        Tag::Perc => T::Magenta,
        Tag::Sub808 => T::Violet,
        Tag::Bass => T::Grass,
        Tag::Vocal => T::Sky,
        Tag::Lead => T::Rose,
        Tag::Pad => T::Blue,
        Tag::Pluck => T::Olive,
        Tag::Keys => T::Ochre,
        Tag::Guitar => T::Orange,
        Tag::Strings => T::Indigo,
        Tag::Brass => T::Ochre,
        Tag::Wavetable => T::Teal,
        Tag::Synth => T::Green,
        Tag::Riser => T::Sky,
        Tag::Noise => T::Steel,
        Tag::Ambient => T::Indigo,
        Tag::Fx => T::Green,
    }
}

/// The category an entry is listed under, for its colour in a search result or the A-Z list.
fn section_of(entry: Entry) -> Option<&'static str> {
    sections()
        .into_iter()
        .find(|(_, entries)| entries.contains(&entry))
        .and_then(|(header, _)| header)
        .or(match entry {
            Entry::Plugin(p) if !p.instrument => Some("PLUGIN EFFECTS"),
            Entry::Plugin(_) => Some("PLUGIN INSTRUMENTS"),
            _ => None,
        })
}

/// The Modules sections, in order. The first group has no header. Ids by display name; where a name is shared
/// (Reverb, Limiter, Autoduck) the current, non-legacy id.
const SECTIONS: [(Option<&str>, &[Entry]); 12] = [
    (None, &[Entry::Paste, Entry::RackPreset, Entry::Instrument]),
    (
        Some("INSTRUMENTS"),
        &[
            Entry::Synth(S::ThreeXOsc),
            Entry::Synth(S::DwSampler),
            Entry::Synth(S::GmSynth),
            Entry::Synth(S::MiniSynth),
            Entry::Synth(S::Sampler),
            // Not the old Slicer: the Sampler's SLICE took its place, songs that have it play on (owner, 29.12.).
            Entry::Synth(S::SoundFontPlayer),
            Entry::Synth(S::SuperSaw),
            Entry::Synth(S::Sting),
            Entry::Synth(S::TransistorBass),
            M(honeydew_audio::wavetable_osc::WAVETABLE_OSC),
        ],
    ),
    // The modulators: what moves other modules' parameters (the FM Mod, the MSEGs, the Random, and the Modulator, an
    // envelope/LFO/random source, which used to sit in MISC). The Snake is a note effect (owner, 12.12.).
    (
        Some("MODULATORS"),
        &[
            M(honeydew_audio::fm_mod::FM_MOD),
            M(honeydew_audio::mseg::MSEG),
            M(honeydew_audio::mseg::RANDOM),
            M(honeydew_audio::modulator::MODULATOR),
        ],
    ),
    // The old ECHO, LEVEL, FILTER and MISC were split by what a module does (feedback of the owner, 12.12.: nobody knew
    // what lay in MISC). No module was dropped: every id of the four lists is in one of the sections below.
    (
        Some("DYNAMICS"),
        &[
            M(29),
            M(8),
            M(honeydew_audio::de_esser::DE_ESSER),
            M(honeydew_audio::denoise::DENOISE),
            M(27),
            M(20),
            M(28),
            M(36),
            M(honeydew_audio::ott::OTT),
            M(honeydew_audio::trance_gate::TRANCE_GATE),
        ],
    ),
    (
        Some("EQ & FILTER"),
        &[
            M(40),
            M(honeydew_audio::dynamic_eq::DYNAMIC_EQ),
            M(3),
            M(9),
            M(honeydew_audio::filter::FILTER),
            M(7),
            M(30),
        ],
    ),
    // One module for all of it; the old Distortion (6) and the Waveshaper (41) play on in songs that have them (owner,
    // 29.12.).
    (
        Some("DISTORTION"),
        &[M(honeydew_audio::distortion::DISTORTION)],
    ),
    // Room One is all of them; the old Reverb (32), Reverb 2 (35), Tape Delay (18) and Trance Delay (16) play on in songs
    // that have them, and so do the Lemon ones ([`GONE`]; owner, 30.12.).
    (
        Some("REVERB & DELAY"),
        &[M(honeydew_audio::room_one::ROOM_ONE)],
    ),
    (Some("MOVEMENT"), &[M(11), M(13), M(14), M(46), M(43)]),
    (Some("STEREO"), &[M(34), M(44), M(15)]),
    (
        Some("PITCH & TIME"),
        &[M(25), M(45), M(honeydew_audio::half_time::HALF_TIME), M(42)],
    ),
    (
        Some("NOTE EFFECTS"),
        &[
            M(51),
            M(47),
            M(49),
            M(50),
            M(48),
            M(honeydew_audio::snake::SNAKE),
        ],
    ),
    (Some("TOOLS"), &[M(26), M(24), M(4)]),
];

/// The Modules picker's orderings, in creation order, each with its `ModuleBrowserOrdering` id.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ModuleOrdering {
    /// Every entry by its name, natural alphanumeric ([`natural`]).
    AZ = 1,
    /// By item type, then the per-type index ([`Entry::top_level`]), else alphanumeric. Never in this picker's menu.
    TopLevel = 2,
    /// The sections, each under its header row: the [`SECTIONS`] table. The picker's own.
    #[default]
    Category = 3,
}

impl ModuleOrdering {
    const ALL: [Self; 3] = [Self::AZ, Self::TopLevel, Self::Category];
    /// What `Sort`'s menu offers.
    const MENU: [Self; 2] = [Self::AZ, Self::Category];

    pub fn label(self) -> &'static str {
        match self {
            Self::AZ => "A-Z",
            Self::TopLevel => "Top Level",
            Self::Category => "Category",
        }
    }

    /// Its stored `ModuleBrowserOrdering`.
    pub fn id(self) -> i32 {
        self as i32
    }

    /// The ordering stored as `id`, if any.
    pub fn from_id(id: i32) -> Option<Self> {
        Self::ALL.into_iter().find(|o| o.id() == id)
    }
}

impl Entry {
    /// "Top Level"'s item type and per-type index: the actions, which have none, then the instruments, then the
    /// effects and note effects, each by module type id.
    fn top_level(self) -> (u8, u16) {
        match self {
            Self::Paste | Self::RackPreset | Self::Instrument | Self::Section(_) => (0, 0),
            Self::Synth(kind) => (1, kind.type_id()),
            Self::Module(id) => (2, id),
            Self::Plugin(plugin) => (if plugin.instrument { 1 } else { 2 }, u16::MAX),
        }
    }
}

/// What a channel's rack takes besides effects, each kind taking what the one before it does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Takes {
    Effects,
    /// A drum channel's: its hits pass them (issue #40).
    NoteEffects,
    /// A notes channel's: instruments and note effects.
    Instruments,
}

/// The list for `query` in `sort`: the entries whose name contains it, ignoring case, and that the channel takes
/// (`takes`, [`Entry::fits`]). In `Category` each section header is kept while one of its entries is; the other
/// orderings have no section rows.
pub fn rows(query: &str, sort: ModuleOrdering, takes: Takes) -> Vec<Row> {
    let query = search_bar::Query::new(query);
    // Room One is what one looks for under any of these; it carries none of them in its name.
    let also = |e: &Entry| match e {
        Entry::Module(honeydew_audio::room_one::ROOM_ONE) => ["Reverb", "Delay", "Echo", "Hall"],
        _ => [""; 4],
    };
    let hit = |e: &&Entry| {
        let named = |name: &&str| !name.is_empty() && query.matches(name);
        e.fits(takes) && (query.matches(e.name()) || also(e).iter().any(named))
    };
    let plugins = plugin_sections();
    let sections = sections();
    if sort != ModuleOrdering::Category {
        let entries = sections.iter().flat_map(|(_, entries)| entries.iter());
        let entries = entries.chain(plugins.iter().flat_map(|(_, entries)| entries));
        let mut entries: Vec<Entry> = entries.filter(hit).copied().collect();
        let key = |e: &Entry| match sort {
            ModuleOrdering::TopLevel => e.top_level(),
            _ => (0, 0),
        };
        entries.sort_by(|a, b| (key(a).cmp(&key(b))).then_with(|| natural(a.name(), b.name())));
        return entries.into_iter().map(Row::Item).collect();
    }
    let mut rows = Vec::new();
    let plugins = plugins
        .iter()
        .map(|(header, entries)| (Some(*header), &entries[..]));
    let sections = sections
        .iter()
        .map(|(header, entries)| (*header, &entries[..]));
    for (header, entries) in sections.chain(plugins) {
        let mut hits = entries.iter().filter(hit).map(|&e| Row::Item(e)).peekable();
        if let (Some(header), Some(_)) = (header, hits.peek()) {
            rows.push(Row::Section(header));
        }
        rows.extend(hits);
    }
    rows
}

/// Where a picked module goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InsertAt {
    /// `Add Module`: the end of the chain. A note effect goes after the note effects at the top instead, as note
    /// effects sit before the instrument.
    End,
    /// `Insert above` the module with this instance id; [`InsertAt::End`] if it is gone.
    Above(i32),
    /// `Insert below` the module with this instance id; [`InsertAt::End`] if it is gone.
    Below(i32),
    /// `Replace` the module with this instance id: it goes, and the pick takes its place. [`InsertAt::End`] if it is
    /// gone.
    Replace(i32),
}

/// Adds module `type_id` at `at`, with its registry defaults and a fresh instance id, which it returns.
pub fn add_module(rack: &mut Rack, type_id: u16, at: InsertAt) -> i32 {
    let next_to = match at {
        InsertAt::End => None,
        InsertAt::Above(id) => rack.index_of(id),
        InsertAt::Below(id) => rack.index_of(id).map(|i| i + 1),
        InsertAt::Replace(id) => {
            let index = rack.index_of(id);
            if let Some(i) = index {
                rack.modules.remove(i);
            }
            index
        }
    };
    let note = |id| params::module_spec(id).is_some_and(|s| s.role == Role::NoteEffect);
    let index = next_to.unwrap_or_else(|| {
        if note(type_id) {
            rack.modules.iter().take_while(|m| note(m.type_id)).count()
        } else {
            rack.modules.len()
        }
    });
    rack.insert(index, type_id)
}

/// Adds a module hosting plugin `uid` at `at`, where [`add_module`] would add a module, started on the channel with id
/// `channel_id` ([`crate::plugins::add`]); its instance id, or why the plugin did not start (the rack unchanged).
pub fn add_plugin(
    rack: &mut Rack,
    channel_id: i32,
    uid: &str,
    at: InsertAt,
) -> Result<i32, String> {
    let end = rack.modules.len();
    let (index, replaced) = match at {
        InsertAt::End => (end, None),
        InsertAt::Above(id) => (rack.index_of(id).unwrap_or(end), None),
        InsertAt::Below(id) => (rack.index_of(id).map_or(end, |i| i + 1), None),
        InsertAt::Replace(id) => (rack.index_of(id).unwrap_or(end), Some(id)),
    };
    let added = crate::plugins::add(rack, channel_id, uid, index)?;
    if let Some(id) = replaced {
        rack.remove(id);
    }
    Ok(added)
}

/// Adds a copy of `module` (a clipboard or rack preset module) at `at`, where [`add_module`] would add its type, with a
/// fresh instance id, which it returns. Everything else is copied: params, common params, `CSTM`, the card's minimized
/// state.
pub fn paste_module(rack: &mut Rack, module: &ModuleInstance, at: InsertAt) -> i32 {
    let instance_id = add_module(rack, module.type_id, at);
    let pasted = rack.get_mut(instance_id).expect("just added");
    *pasted = ModuleInstance {
        instance_id,
        ..module.clone()
    };
    instance_id
}

// Sizes in U. The width is 18 U, at most the screen's; a portrait screen's whole width
// ([`is_portrait`](crate::metrics::is_portrait)).
const WIDTH: f32 = 18.0;
/// The header: 2 U, a 1 px `text` line under it, the X 1.5 U wide 0.25 U from the right edge, the Back
/// arrow (icon 43) 1.5 U wide at the left.
const HEADER_H: f32 = 2.0;
const CLOSE_W: f32 = 1.5;
const CLOSE_RIGHT: f32 = 0.25;
const BACK_W: f32 = 1.5;
/// The name field's title line.
const CRUMB_H: f32 = 0.7;
/// The left column of round buttons, and the list right of it.
const COLUMN_W: f32 = 2.0;
const BUTTON_D: f32 = 1.5;
/// Between the header and the first button.
const BUTTON_GAP: f32 = 0.5;
/// Between one button and the next; the gap under the header stays [`BUTTON_GAP`].
const BUTTON_APART: f32 = 0.25;
/// The buttons' labels: 8 pt, shrunk to fit the button.
const BUTTON_LABEL_PT: u8 = 8;
/// Left padding of the title and the name field's text (a row's own is [`search_bar::paint_row`]'s).
const PAD_X: f32 = 0.5;
/// Icon size factor of the close X (as the transport's), and of the ≡ button's icon (as SONGS').
const CLOSE_ICON: f32 = 0.7;
const MENU_ICON: f32 = 0.6;
/// The longest name the name field takes, in characters (as SONGS').
const NAME_LIMIT: usize = 255;
/// The tail a too-long title keeps after its middle ellipsis.
const TAIL_K: usize = 5;
/// The Back arrow's icon size factor.
const BACK_ICON: f32 = 0.7;
/// `text` alpha of a section header's band (disabled rows: [`DISABLED_ALPHA`]).
const SECTION_ALPHA: f32 = 0.05;
/// Every row's name: folders and items alike, one size in every side browser (the folder rows' FontSize 4); a found
/// row with a path is the exception ([`search_bar::paint_row`]). A section header's label is FontSize 3.
const ROW_FONT: FontSize = FontSize::Pt18;
const SECTION_FONT: FontSize = FontSize::Pt12;
/// A section header's label inset from the row's left.
const SECTION_PAD: f32 = 0.25;
/// Row flash on pick: a tapped item row is lit with `text` at this alpha, fading out linearly over [`FLASH_S`]
/// seconds.
const FLASH_ALPHA: f32 = 0.6;
const FLASH_S: f64 = 0.3;

/// What the user did in the browser this frame. Either way the browser is done: drop it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BrowserAction {
    /// The close X, a click outside the panel, or Escape.
    Close,
    /// An instrument, effect or note effect, by type id; add it with [`add_module`].
    Pick(u16),
    /// An installed plugin, by `format:id`; add it with [`add_plugin`].
    Plugin(&'static str),
    /// `Paste`: add the clipboard's modules with [`crate::ui::rack::paste`].
    Paste,
    /// `Rack Preset`: open the rack preset list in the browser's place.
    RackPreset,
    /// `Instrument`: open the Instruments list in the browser's place, for the same insert point.
    Instrument,
}

impl Entry {
    /// What a click on the entry does.
    fn action(self) -> BrowserAction {
        match self {
            Self::Paste => BrowserAction::Paste,
            Self::RackPreset => BrowserAction::RackPreset,
            Self::Instrument => BrowserAction::Instrument,
            Self::Synth(kind) => BrowserAction::Pick(kind.type_id()),
            Self::Module(id) => BrowserAction::Pick(id),
            Self::Plugin(plugin) => BrowserAction::Plugin(plugin.uid),
            // Handled by the browser before it asks (`ModulesBrowser::show`).
            Self::Section(_) => BrowserAction::Close,
        }
    }

    /// Whether the entry is listed for a channel that `takes` it: `Instrument` and the instruments only where an
    /// instrument goes, the note effects also on a drum channel.
    fn fits(self, takes: Takes) -> bool {
        let note = |id| params::module_spec(id).is_some_and(|s| s.role == Role::NoteEffect);
        let instrument = |id| params::module_spec(id).is_some_and(|s| s.role == Role::Instrument);
        match self {
            Self::Instrument | Self::Synth(_) => takes == Takes::Instruments,
            // An instrument module (the Wavetable Osc) goes only where an instrument does.
            Self::Module(id) if instrument(id) => takes == Takes::Instruments,
            Self::Module(id) if note(id) => takes >= Takes::NoteEffects,
            Self::Plugin(plugin) if plugin.instrument => takes == Takes::Instruments,
            Self::Module(_)
            | Self::Plugin(_)
            | Self::Paste
            | Self::RackPreset
            | Self::Section(_) => true,
        }
    }
}

/// The open browser's state. Make a fresh one each time it opens.
#[derive(Default)]
pub struct ModulesBrowser {
    panel: SidePanel,
    /// The list's ordering: set it from `ModuleBrowserOrdering` as the browser opens.
    pub sort: ModuleOrdering,
    /// A pick from `Sort`'s menu, the active ordering included: take it and store it as `ModuleBrowserOrdering`.
    pub sort_picked: Option<ModuleOrdering>,
    /// `Sort`'s menu, open, centred on its button.
    sort_menu: Option<Pos2>,
    /// The last pick: the current row.
    picked: Option<Entry>,
    /// The category whose list is open (the Category list's start page is the tiles of the categories: a tap on a tile
    /// opens it, Back returns). A search or the A-Z list lists every hit, whatever is open.
    open: Option<&'static str>,
}

impl ModulesBrowser {
    /// The browser coming back from a list shown in its place (`Instrument`, `Rack Preset`): no slide-in.
    pub fn in_place() -> Self {
        Self {
            panel: SidePanel::in_place(),
            ..Self::default()
        }
    }

    /// Back to the start page of tiles.
    #[cfg(test)]
    pub(crate) fn unfold(&mut self) {
        self.open = None;
    }

    /// Drilled into category `label`, as a tap on its tile does.
    #[cfg(test)]
    pub(crate) fn open_section(&mut self, label: &'static str) {
        self.open = Some(label);
        self.panel.refreshed();
    }

    /// A browser showing category `open` and the search `query`, for the picture previews.
    #[cfg(test)]
    pub(crate) fn preview(&mut self, open: Option<&'static str>, query: &str) {
        self.open = open;
        self.panel.search.preview(query);
    }

    /// The way the browser opens: the start page of tiles, the search line in sight.
    pub fn fold_all(&mut self) {
        self.open = None;
        self.panel.search.show_idle();
        self.panel.stand("Search all modules");
    }

    /// Shows the panel over everything else; call it every frame while it is open. `takes`: what the channel takes, so
    /// whether `Instrument`, the SYNTH and the NOTE EFFECT rows are listed. See `SidePanel::show` for how it is modal
    /// and takes Escape.
    pub fn show(&mut self, ctx: &Context, cx: &UiCtx, takes: Takes) -> Option<BrowserAction> {
        let id = Id::new("modules_browser");
        // Before the panel, which would take Escape: the menu takes it first.
        if let Some(at) = self.sort_menu {
            let menu = ModuleOrdering::MENU.map(|o| (o, o.label()));
            let result = sort_menu(ctx, cx, id, at, &menu, self.sort);
            self.sort_picked = result.selected.or(self.sort_picked);
            if let Some(sort) = result.selected.filter(|&s| s != self.sort) {
                // A sort is a list refresh, from the top.
                self.sort = sort;
                self.panel.refreshed();
                self.panel.scroll_y = 0.0;
            }
            if result.close {
                self.sort_menu = None;
            }
        }
        let crumb = self
            .open
            .map(|label| crumb_text(["Modules", section_name(label)]));
        let stands = self.panel.stands(cx);
        let chrome = Chrome {
            id,
            title: crumb.as_deref().unwrap_or("Modules"),
            back: self.open.is_some(),
            // In the housing the search has a key in the head.
            buttons: match stands {
                true => &[SideButton::Plain("Sort", true), SideButton::Search],
                false => &[SideButton::Plain("Sort", true), SideButton::SearchLine],
            },
            popup: self.sort_menu.is_some(),
            chips: &[],
        };
        let (sort, picked, open) = (self.sort, self.picked, self.open);
        let click = self.panel.show(ctx, cx, &chrome, |query| {
            let all = rows(query, sort, takes);
            let start = query.is_empty() && sort == ModuleOrdering::Category;
            let mut list: Vec<PanelRow<'_, Entry>> = Vec::new();
            let plain = |name, kind, picked| PanelRow {
                name,
                folder: false,
                sub: None,
                kind,
                picked,
                mark: None,
                accent: None,
                file: None,
                star: false,
                sign: None,
            };
            if start && open.is_none() {
                // The start page: the actions, then the categories as tiles, two to a line.
                let mut groups: Vec<(&'static str, Vec<&'static str>)> = Vec::new();
                for r in &all {
                    match *r {
                        Row::Item(e) if groups.is_empty() => {
                            list.push(plain(e.name(), RowKind::Enabled(e), false));
                        }
                        Row::Section(label) => groups.push((label, Vec::new())),
                        Row::Item(e) => {
                            if let Some(group) = groups.last_mut() {
                                group.1.push(e.name());
                            }
                        }
                    }
                }
                if stands {
                    // The ways to other lists are keys side by side.
                    let of = list.len() as u8;
                    for (place, row) in list.iter_mut().enumerate() {
                        if let RowKind::Enabled(entry) = row.kind {
                            row.kind = RowKind::Key(entry, place as u8, of);
                        }
                    }
                }
                let mut left = true;
                for (label, names) in groups {
                    let title = section_name(label);
                    let examples: Vec<&str> = names.iter().copied().take(3).collect();
                    let more = if names.len() > 3 { ", ..." } else { "" };
                    list.push(PanelRow {
                        sub: Some(crate::song::plugin::intern(&format!(
                            "{}{more}",
                            examples.join(", ")
                        ))),
                        mark: Some(Mark::Ext(crate::song::plugin::intern(
                            &names.len().to_string(),
                        ))),
                        accent: Some(section_color(label)),
                        sign: Some(section_sign(label)),
                        ..plain(title, RowKind::Tile(Entry::Section(label), !left), false)
                    });
                    left = !left;
                }
                return list;
            }
            // A category's list (Back leaves it), or a search's or the A-Z list's hits: flat, each with a bar in its
            // category's colour and, in the hits, a pill naming the category.
            let mut here: Option<&'static str> = None;
            for r in all {
                match r {
                    Row::Section(label) => here = Some(label),
                    Row::Item(entry) => {
                        if start && here != open {
                            continue;
                        }
                        let label = here.or_else(|| section_of(entry));
                        // The actions (Paste, Rack Preset, Instrument) have no category: in a hit list they wear a
                        // grey `Action` pill, so that every hit ends in a chip.
                        let action =
                            matches!(entry, Entry::Paste | Entry::RackPreset | Entry::Instrument);
                        list.push(PanelRow {
                            accent: label.map(section_color),
                            sign: entry.sign(),
                            mark: match (start, label) {
                                (false, Some(l)) => {
                                    Some(Mark::Pill(section_name(l), section_color(l)))
                                }
                                (false, None) if action => {
                                    Some(Mark::Pill("Action", section_color("TOOLS")))
                                }
                                _ => None,
                            },
                            ..plain(entry.name(), RowKind::Enabled(entry), Some(entry) == picked)
                        });
                    }
                }
            }
            list
        })?;
        match click {
            PanelClick::Close => Some(BrowserAction::Close),
            // No row here is a folder of the user's.
            PanelClick::Star(_) => None,
            PanelClick::Row(Entry::Section(label)) => {
                self.open = Some(label);
                self.panel.start_slide(1.0);
                self.panel.refreshed();
                self.panel.scroll_y = 0.0;
                None
            }
            // The back key held leads to the start page too.
            PanelClick::Back | PanelClick::Crumb(0) => {
                self.open = None;
                self.panel.start_slide(-1.0);
                self.panel.refreshed();
                self.panel.scroll_y = 0.0;
                None
            }
            PanelClick::Row(entry) => {
                let action = entry.action();
                if matches!(action, BrowserAction::Pick(_) | BrowserAction::Plugin(_)) {
                    self.picked = Some(entry);
                }
                Some(action)
            }
            // `Sort`, the one button the panel hands back.
            PanelClick::Button(i) => {
                let edge = || layout(ctx.content_rect(), 1.0, cx.m).button(i);
                self.sort_menu = Some(self.panel.menu_at().unwrap_or_else(edge));
                None
            }
            // The browser asks for no name and has no select mode.
            PanelClick::Enter
            | PanelClick::Context(..)
            | PanelClick::Drag(_)
            | PanelClick::Crumb(_) => None,
        }
    }
}

/// `Sort`'s menu of the panel `id`, centred on `at`: one row per ordering, the `current` one highlighted.
pub(crate) fn sort_menu<T: Copy + PartialEq>(
    ctx: &Context,
    cx: &UiCtx,
    id: Id,
    at: Pos2,
    orderings: &[(T, &'static str)],
    current: T,
) -> PopupResult<T> {
    let items: Vec<_> = (orderings.iter().enumerate())
        .map(|(row, &(sort, label))| PopupItem {
            current: sort == current,
            ..PopupItem::new(sort, 0, row, label)
        })
        .collect();
    modal(ctx, cx, id.with("sort menu"), at, &items)
}

// ---- the side browser panel, which the preset picker shares ----

/// A round button down the panel's left edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SideButton<'a> {
    /// `Search`: toggles the search bar ([`SearchBar`]), which hands its query to the rows. The panel handles it.
    Search,
    /// Any other: its label, and whether it is enabled (else dimmed and inert). A click is the caller's.
    Plain(&'a str, bool),
    /// [`Self::Plain`] that is lit (a filled circle, as an open search's) while on: its label, whether it is on, and
    /// whether it is enabled (`Select`). One lit is select mode: Escape, `startSearch` and the search bar's hiding
    /// leave it with a [`PanelClick::Button`] for it, as a tap would.
    Toggle(&'a str, bool, bool),
    /// The ≡ options button (icon 27), enabled or not. Its id is `options`.
    Menu(bool),
    /// No button is drawn: the panel handles search (Ctrl+F, the bar and its query) while the caller's search line is
    /// always in sight (the Modules browser). Put it last, so that the other buttons keep their places.
    SearchLine,
}

/// The panel around its rows.
pub(crate) struct Chrome<'a> {
    pub id: Id,
    /// The header's text, top-left in large text: the root's title, or inside a folder its [`crumb_text`].
    pub title: &'a str,
    /// Inside a folder, or in a list shown in another's place: the Back arrow shows at the header's left, and Back,
    /// Ctrl+Up (`leaveFolder`) give [`PanelClick::Back`]. Otherwise it is hidden.
    pub back: bool,
    /// Down the left edge, in order.
    pub buttons: &'a [SideButton<'a>],
    /// A line of filter chips under the search line, scrolled sideways by a drag; empty: none.
    pub chips: &'a [Chip<'a>],
    /// A popup of the caller's is open over the panel (its ≡ menu, a message): it has the keyboard, so `startSearch`
    /// waits.
    pub popup: bool,
}

/// The header's text inside a folder: the breadcrumb path joined with " | ", after 5 leading spaces (room for the
/// Back arrow).
pub(crate) fn crumb_text<'a>(parts: impl IntoIterator<Item = &'a str>) -> String {
    let parts: Vec<&str> = parts.into_iter().collect();
    format!("     {}", parts.join(" | "))
}

/// A filter chip under the search line: a tap on it comes back as [`PanelClick::Button`] with the index
/// `buttons.len() + its place`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Chip<'a> {
    pub label: &'a str,
    /// Lit: its filter is on.
    pub on: bool,
    /// Its colour when lit, and the dot before its label.
    pub color: Color32,
}

/// How a row looks, and what a click on it gives.
pub(crate) enum RowKind<T> {
    /// A section header on a `text` α 0.05 band; inert.
    Section,
    /// A category tile of the Modules start page: two tiles share one line (`true`: the right one). The row's name is
    /// the tile's title, its `sub` the line of examples under it, its `mark` (an `Ext`) the count at the top right,
    /// and `accent` its colour. A click gives this.
    Tile(T, bool),
    /// A big metal drawer, three to a line (this one's place in it): its name, how much is in it (`sub`) and a finger
    /// pull. A click gives this.
    Drawer(T, u8),
    /// A slim drawer in a cabinet of them, of which it is the first and the last. A click gives this.
    Shelf(T),
    /// A key among others in one trough: its place and how many there are. A click gives this.
    Key(T, u8, u8),
    /// A quiet line that says what to do here; inert.
    Note,
    /// A click gives this.
    Enabled(T),
    /// [`Self::Enabled`], selected in select mode: its checkbox has the inner disc.
    Selected(T),
    /// Dimmed and inert.
    Disabled,
}

/// A row of the list.
pub(crate) struct PanelRow<'a, T> {
    pub name: &'a str,
    /// A folder: a tap opens it, which is its own feedback, so it never flashes.
    pub folder: bool,
    /// A search result's folder path, under the name ([`search_bar::paint_row`]).
    pub sub: Option<&'a str>,
    pub kind: RowKind<T>,
    /// The current row: the last pick, or the folder holding it, drawn inverted outside select mode. The audition strip
    /// sits over a picked item row while it is on, and its loading pulse (a `text` fill under `menuFill` text) over a
    /// plain one: a picked row is not inverted while it loads.
    pub picked: bool,
    /// Its mark at the right end (the pickers' folders and files).
    pub mark: Option<Mark<'a>>,
    /// A colour stripe at its left edge (a category's colour in a search result), a tile's colour.
    pub accent: Option<Color32>,
    /// The audio file it is: the app's look shows its outline and length ([`crate::ui::thumbs`]).
    pub file: Option<&'a std::path::Path>,
    /// A folder with a star.
    pub star: bool,
    /// The symbol of the module it is, or of its kind on a tile.
    pub sign: Option<Sign>,
}

/// What the user clicked in the panel this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PanelClick<T> {
    /// The close X, a click outside the panel, or Escape.
    Close,
    /// The left button at this index (never `Search`); also the lit [`SideButton::Toggle`] that select mode leaves.
    Button(usize),
    /// An enabled row; also the picked row a second finger re-picks through the audition strip.
    Row(T),
    /// A secondary tap (right click) on an enabled row, where the panel offers select mode (an enabled
    /// [`SideButton::Toggle`]): the caller enters select mode, selects the row and opens its ≡ menu at this point.
    Context(T, Pos2),
    /// Enter in the name field [`SidePanel::ask`] opened: take the name with [`SidePanel::take_prompt`].
    Enter,
    /// Back up one folder: the header's Back arrow, or `leaveFolder` (Ctrl+Up, Cmd+Up on a Mac), shown inside a
    /// folder only ([`Chrome::back`]).
    Back,
    /// A long press then a drag on an item row: the caller may drag it out ([`crate::ui::file_drag`]).
    Drag(T),
    /// A long press on a folder (a sample picker's): its star comes or goes.
    Star(T),
    /// A tap on a part of the header's breadcrumb: go up to that part (0 is the root).
    Crumb(usize),
}

/// The open panel's state: the search, the scroll, the slide-in. Make a fresh one each time it opens: every opening
/// starts with the search reset and the keyboard focus moved into the browser.
#[derive(Default)]
pub(crate) struct SidePanel {
    search: SearchBar,
    /// It has drawn: the focus went into its list.
    opened: bool,
    /// The audition strip was on last frame: it took the focus as it came on.
    pub auditioned: bool,
    /// How far the list is scrolled up, in points.
    pub scroll_y: f32,
    /// It takes another panel's place, already in place: no slide-in.
    in_place: bool,
    /// The next frame scrolls the picked row just into view, once.
    pub reveal: bool,
    /// The name field, while the caller asks for a name.
    prompt: Option<Prompt>,
    /// How far the chip line is scrolled sideways, in points.
    chip_pos: f32,
    /// The chips' page.
    chip_page: usize,
    /// Where the housing's filters come to rest.
    chip_to: Option<f32>,
    /// The chip to stand in view when it opens.
    pub(crate) chip_first: Option<usize>,
    /// The audition strip over the picked row (instrument presets).
    pub audition: Audition,
    /// The sample strip at the bottom (sample pickers), once a sample is picked.
    pub sample: Option<SampleStrip>,
    /// The strip's place at the bottom is always taken, before the first pick too (the sample browser's folders), and
    /// the list comes to rest on whole rows over it.
    pub player: bool,
    /// Where the list goes to rest after a finger let it go.
    glide: Option<f32>,
    /// The keys at the bottom (an instrument's presets, #98).
    pub keys: Option<KeyStrip>,
    /// Row flash on pick: the item row last tapped, by index and name (a list read again may move another row to that
    /// index: the flash then shows on none), and when (input time, in seconds), while its flash runs.
    flash: Option<(usize, String, f64)>,
    /// Hold-and-drag over the rows plays each one the finger passes (a sample picker's, owner 12.12.): turned on by the
    /// picker.
    pub scrub_enabled: bool,
    /// A long press on a row started a scrub that the finger still carries on.
    scrub: bool,
    /// The long press has been told apart already (a scrub, or a drag-out): it is not decided again until the finger
    /// lifts.
    scrub_decided: bool,
    /// The row the scrub played last, so that a row plays once while the finger is on it.
    scrub_last: Option<usize>,
    /// This press already picked its row (held a moment): its release is no second pick, and its long press no select.
    hold_picked: bool,
    /// The breadcrumb's sideways scroll (points) and the path it was last placed for.
    crumb_scroll: f32,
    crumb_path: String,
    /// A category was opened (+1) or left (-1), and how far the slide is (0 to 1): the rows glide in from that side (owner 12.12.).
    slide: Option<(f32, f32)>,
    /// The app's look: a browser that opens at half the window's height.
    deck: deck::Deck,
    /// What a pick is for: the title in the panel's place, whose it is, and that one's colour.
    pub purpose: Option<(String, String, Color32)>,
    /// Where the menu of the button tapped last goes, in the app's look.
    menu_at: Option<Pos2>,
}

/// The sample strip's height in U; the app's look gives it a taller waveform and a play key.
fn strip_h(gear: bool) -> f32 {
    if gear { GEAR_STRIP_H } else { STRIP_H }
}

/// How long (seconds) the rows glide in after a category opens or closes.
const SLIDE_SECS: f32 = 0.2;

/// How long (seconds) a finger rests on a sample row before the row is picked and its audition starts (owner, 12.12.:
/// a hold only picks; a drag down scrolls).
const HOLD_PICK_S: f64 = 0.12;

/// The selection dots' swell: its length (seconds) and each row's delay behind the one above (share of the length).
const CHECK_SECS: f64 = 0.22;
const CHECK_STAGGER: f32 = 0.03;

/// How far a flung list rolls on, in seconds of its speed, and how much of the way is left after a 60th of one.
const FLING_S: f32 = 0.22;
const GLIDE_KEEP: f32 = 0.86;

/// How near the list's top or bottom edge (in U) the finger scrolls the list along while it scrubs, and how fast (U per
/// second) at the very edge.
const SCRUB_EDGE: f32 = 1.5;
const SCRUB_SPEED: f32 = 14.0;

/// The name field over the list ([`SidePanel::ask`]).
struct Prompt {
    title: &'static str,
    text: String,
    /// Just opened: the field takes the keyboard focus, its cursor at the end.
    focus: bool,
}

/// Where the parts of the panel go on `screen`, at slide-in position `p` (0 = just off the left edge, 1 = in place):
/// the panel is drawn at x + (p − 1)·W.
pub(crate) struct Layout {
    pub panel: Rect,
    pub header: Rect,
    pub close: Pos2,
    /// The Back arrow's touch area, inside a folder.
    pub back: Rect,
    /// Below the header, right of the button column. An open search bar moves its top down 1.75 U.
    pub list: Rect,
    /// The centre of the first left button.
    first_button: Pos2,
    button_step: f32,
}

impl Layout {
    /// The centre of the left button at `i`.
    pub fn button(&self, i: usize) -> Pos2 {
        self.first_button + vec2(0.0, i as f32 * self.button_step)
    }
}

pub(crate) fn layout(screen: Rect, p: f32, m: &Metrics) -> Layout {
    let w = match crate::metrics::is_portrait(screen) {
        true => screen.width(),
        false => m.u(WIDTH).min(screen.width()),
    };
    let w = m.round_px(w);
    let left = m.round_px(screen.left() + (p - 1.0) * w);
    let panel = Rect::from_min_size(pos2(left, screen.top()), vec2(w, screen.height()));
    let header = panel.with_max_y(panel.top() + m.u(HEADER_H));
    Layout {
        panel,
        header,
        close: pos2(
            panel.right() - m.u(CLOSE_RIGHT + CLOSE_W / 2.0),
            header.center().y,
        ),
        back: header.with_max_x(left + m.u(BACK_W)),
        list: Rect::from_min_max(pos2(left + m.u(COLUMN_W), header.bottom()), panel.max),
        first_button: pos2(
            left + m.u(COLUMN_W) / 2.0,
            header.bottom() + m.u(BUTTON_GAP + BUTTON_D / 2.0),
        ),
        button_step: m.u(BUTTON_D + BUTTON_APART),
    }
}

impl SidePanel {
    /// A search showing `query`, for the picture previews.
    #[cfg(test)]
    pub(crate) fn preview_search(&mut self, query: &str) {
        self.search.preview(query);
    }

    /// The rows glide in from the right (`dir` 1: a folder opened) or the left (-1: back up).
    pub(crate) fn start_slide(&mut self, dir: f32) {
        self.slide = Some((0.0, dir));
    }

    /// Whether the search line is always in sight (so there is no `Search` button).
    pub(crate) fn search_always(&self) -> bool {
        self.search.always()
    }

    /// The search line in sight from the start, the keyboard not taken (a sample picker).
    pub(crate) fn show_search_line(&mut self) {
        self.search.show_idle();
    }

    /// Asks for a name in a field over the list (`Create folder`, `Rename`), under the small `title`, starting with
    /// `text`. Enter gives [`PanelClick::Enter`], and [`Self::take_prompt`] the name; Escape or a click elsewhere
    /// drops it, and the panel stays open.
    pub(crate) fn ask(&mut self, title: &'static str, text: String) {
        self.prompt = Some(Prompt {
            title,
            text,
            focus: true,
        });
    }

    /// The search query; empty while the bar is hidden.
    pub(crate) fn query(&self) -> &str {
        self.search.query()
    }

    /// The name [`Self::ask`] asked for, once Enter gave [`PanelClick::Enter`]; it closes the field.
    pub(crate) fn take_prompt(&mut self) -> Option<String> {
        self.prompt.take().map(|p| p.text)
    }

    /// A panel that takes another's place on screen, already in place: no slide-in (the SoundFont picker's patches).
    pub(crate) fn in_place() -> Self {
        Self {
            in_place: true,
            ..Self::default()
        }
    }

    /// Shows the panel over everything else; call it every frame while it is open. `rows` gives the list for the
    /// search query (empty while the bar is hidden: the normal folder listing). The panel is modal: a click outside it
    /// (primary, secondary or middle) closes it and never reaches the widgets underneath.
    ///
    /// The browser below the header (its buttons, search bar and list) is focus container `id.with("browser")`, its list
    /// `id.with("rows")`, where the focus goes as the panel opens. `startSearch` (Ctrl+F) shows the search bar while the
    /// focus is inside the browser.
    ///
    /// Escape: this consumes it, and acts in order: it drops an open name field, else hides the search bar,
    /// else leaves select mode, else closes. In the app the panel is an overlay above the rack, and the app hands Escape to
    /// the topmost overlay only (`views::take_escape`, `Slots::overlays`), so one press closes the panel and the
    /// rack under it never sees it. A caller outside that mechanism must call this before any other consumer of
    /// Escape in the frame, or that consumer takes the key and the panel stays open. The backdrop that blocks
    /// the clicks sits at `Order::Middle`, so everything it must cover (the rack and its screens) has to live
    /// below `Order::Middle`; a layer at or above it is not blocked.
    pub fn show<'r, T: Copy>(
        &mut self,
        ctx: &Context,
        cx: &UiCtx,
        chrome: &Chrome,
        rows: impl FnOnce(&str) -> Vec<PanelRow<'r, T>>,
    ) -> Option<PanelClick<T>> {
        let (c, m) = (&cx.theme.colors, cx.m);
        let (text, ink) = (c.text.to_color32(), c.background.to_color32());
        let screen = ctx.content_rect();
        let id = chrome.id;
        if sheet::styled(cx) && self.deck.on {
            self.search.put_away();
        }
        // The slide-in: p ← (p + 1)/2 a drawn frame, the screen dimmed to α 0.6·p. The panel's touch areas move with it
        // (egui's widgets are where they are painted).
        let p = match self.in_place {
            true => 1.0,
            false => anim::browser_slide(anim::elapsed(ctx, id)),
        };
        if p < 1.0 {
            ctx.request_repaint();
        }
        let gear = sheet::styled(cx);
        // Laid out at rest: the touch handlers never check the animation. Only the drawing slides (below).
        let at = match gear {
            true if self.deck.on => self.deck_layout(ctx, screen, m),
            true => self.gear_layout(screen, chrome, m),
            false => layout(screen, 1.0, m),
        };
        // In the housing it stands on the transport plate, which stays in reach under it.
        let decked = gear && self.deck.on;
        let shown = match decked {
            true => self.deck_shown(at.panel),
            false => at.panel,
        };
        // From the left; in the housing from below, as everything there comes, on a phone on its side too (owner).
        let half = gear && (self.is_half(screen) || !crate::metrics::is_portrait(screen));
        let slide = match half {
            true => vec2(0.0, m.round_px((1.0 - p) * at.panel.height())),
            false => vec2(m.round_px((p - 1.0) * at.panel.width()), 0.0),
        };
        // One in the housing stands beside the song as an editor does: nothing is dimmed.
        let dim = if decked { 0.0 } else { anim::DIM_ALPHA };
        // The dim, straight into the backdrop's layer: egui shows it even in the frame it first lays the area out.
        ctx.layer_painter(LayerId::new(Order::Middle, id.with("backdrop")))
            .rect_filled(screen, 0.0, anim::dim(ink, dim * p));
        if gear {
            let layer = LayerId::new(Order::Foreground, id);
            let at = match half {
                // Its way down ends behind the transport.
                true => shown.with_min_y((shown.top() + slide.y).min(shown.bottom())),
                false => shown.translate(slide),
            };
            crate::ui::leaving::shown(ctx, layer, at, anim::dim(ink, dim * p), 0);
        }

        // The popup's backdrop (popup.rs): below the panel, above the screens.
        let backdrop = match self.deck.free.filter(|_| decked) {
            Some(free) => crate::ui::backdrop_above(ctx, id, free.bottom()),
            None => crate::ui::backdrop(ctx, id),
        };
        let (browser_id, rows_id, field) = (id.with("browser"), id.with("rows"), id.with("query"));
        if !std::mem::replace(&mut self.opened, true) {
            focus::enter(ctx, rows_id);
        }
        // After a pick that turned the audition strip on, the focus sits on the strip, outside the browser.
        let strip_id = id.with("audition");
        if self.audition.on && !std::mem::replace(&mut self.auditioned, true) {
            focus::move_to(ctx, strip_id);
        }
        self.auditioned &= self.audition.on;
        // Select mode, as a tap on its lit toggle leaves it; a secondary tap enters it where it is offered.
        let selecting = (chrome.buttons.iter())
            .position(|b| matches!(b, SideButton::Toggle(_, true, _)))
            .map(PanelClick::Button);
        let selectable =
            (chrome.buttons.iter()).any(|b| matches!(b, SideButton::Toggle(_, _, true)));
        // The checkboxes grow in as select mode starts.
        // The selection dots swell out of nothing, row after row from the top, on the clock (not per frame, so a slow
        // frame of a big folder cannot show them half grown first, owner 12.12.): 0 → 1 over `CHECK_SECS`.
        let checks = match selecting {
            Some(_) if anim::enabled(ctx) => {
                let (key, now) = (id.with("select since"), ctx.input(|i| i.time));
                let since = ctx.data_mut(|d| *d.get_temp_mut_or_insert_with(key, || now));
                let lin = (((now - since) / CHECK_SECS) as f32).clamp(0.0, 1.0);
                if lin < 1.0 {
                    ctx.request_repaint();
                }
                Some(lin)
            }
            Some(_) => Some(1.0),
            None => {
                ctx.data_mut(|d| d.remove::<f64>(id.with("select since")));
                None
            }
        };
        // Row `i`'s dot: later rows start a little after, ease-out.
        let swell = |lin: f32, i: usize| {
            let t = (lin * (1.0 + CHECK_STAGGER * 14.0) - CHECK_STAGGER * i.min(14) as f32)
                .clamp(0.0, 1.0);
            1.0 - (1.0 - t).powi(3)
        };
        let outside =
            backdrop.clicked() || backdrop.secondary_clicked() || backdrop.middle_clicked();
        // A key of the transport plate that leads elsewhere closes it on the way.
        let away = decked
            && ["song", "editor", "mixer", "rack", "sample_browser"]
                .iter()
                .any(|name| {
                    let key = ctx.read_response(Id::new(("transport", *name)));
                    key.is_some_and(|r| r.clicked())
                });
        let mut click = (outside || away).then_some(PanelClick::Close);
        // Escape drops an open name field first, then hides the search bar (leaving select mode, the focus on
        // `Search`), else leaves select mode, else closes.
        if crate::ui::close_pressed(ctx) && self.prompt.take().is_none() {
            let idle = self.search.idle() && !ctx.memory(|m| m.has_focus(field));
            if self.search.shown() && !idle {
                self.search.end();
                self.refreshed();
                // The focus stays in the browser: on `Search`, or, where the line has no button, on `Sort`.
                let button = if self.search.always() {
                    "sort"
                } else {
                    "search"
                };
                focus::move_to(ctx, id.with(button));
                click = click.or(selecting);
            } else {
                click = click.or(selecting).or(Some(PanelClick::Close));
            }
        }
        let search = (chrome.buttons.iter())
            .any(|b| matches!(b, SideButton::Search | SideButton::SearchLine));
        // The app's look has the search line always in sight.
        if gear && search && !decked {
            self.search.show_idle();
        }
        let free = self.prompt.is_none() && !chrome.popup;
        if search && free && self.search.start_key(ctx, browser_id, field) {
            self.refreshed();
            click = click.or(selecting);
        }
        // The keys a text field would take are its own.
        let keys = keymap::for_os(ctx.os());
        let typing = ctx.wants_keyboard_input();
        if chrome.back && !typing && ctx.input_mut(|i| keys.consume_press(i, "leaveFolder")) {
            click = click.or(Some(PanelClick::Back));
        }

        Area::new(id)
            .order(Order::Foreground)
            .fixed_pos(shown.min)
            .constrain(false)
            .fade_in(false)
            .show(ctx, |ui| {
                // The whole panel, so it swallows the clicks that hit no control.
                ui.allocate_exact_size(shown.size(), Sense::hover());
                if decked {
                    ui.set_clip_rect(ui.clip_rect().intersect(shown.with_min_y(screen.top())));
                }
                let painter = ui.painter().clone();
                if gear {
                    // Its head's keys are part of the browser: the focus on one keeps the browser's own keys.
                    focus::open(ui, browser_id, at.panel);
                }
                if decked {
                    match self.deck_head(ui, cx, &at, chrome, self.is_half(screen)) {
                        Some(deck::Tapped::Close) => click = Some(PanelClick::Close),
                        Some(deck::Tapped::Back) => click = Some(PanelClick::Back),
                        Some(deck::Tapped::Home) => click = Some(PanelClick::Crumb(0)),
                        Some(deck::Tapped::Key(i)) => match chrome.buttons[i] {
                            SideButton::Search => {
                                match self.search.shown() {
                                    true => self.search.end(),
                                    false => self.search.start(),
                                }
                                self.refreshed();
                                click = click.or(selecting);
                            }
                            _ => click = Some(PanelClick::Button(i)),
                        },
                        None => {}
                    }
                } else if gear {
                    if self.head(ui, cx, &at, chrome) {
                        click = Some(PanelClick::Close);
                    }
                } else {
                    painter.rect_filled(at.panel, 0.0, c.menu_fill.to_color32());
                    // The header's text runs up to the close X: the title at the root, the breadcrumb in a folder (its
                    // leading spaces clear the Back arrow).
                    let close_left = at.close.x - m.u(CLOSE_W / 2.0);
                    let title = Rect::from_x_y_ranges(
                        at.panel.left() + m.u(PAD_X)..=close_left - m.u(PAD_X),
                        at.header.y_range(),
                    );
                    let (font, left) = (m.font_id(FontSize::Pt18), Align2::LEFT_CENTER);
                    if chrome.back {
                        if let Some(part) =
                            self.crumbs(ui, &painter, title, chrome, text, (id, false), m)
                        {
                            crate::haptics::fine(ui.ctx());
                            click = Some(PanelClick::Crumb(part));
                        }
                    } else {
                        truncated(&painter, title, left, chrome.title, font, text, TAIL_K);
                    }
                    let px = 1.0 / m.ppp();
                    let line = at.header.with_min_y(at.header.bottom() - px);
                    painter.rect_filled(line, 0.0, text);
                    // The shared close X on the panel's `menuFill`.
                    let cell = Rect::from_center_size(at.close, vec2(m.u(CLOSE_W), m.u(CLOSE_W)));
                    let surface = (c.menu_fill.to_color32(), 0.5);
                    let close = close_x(ui, cx, id.with("close"), cell, surface, CLOSE_ICON);
                    if close.clicked() {
                        crate::haptics::strong(ui.ctx());
                        click = Some(PanelClick::Close);
                    }
                    if chrome.back {
                        let back = ui.interact(at.back, id.with("back"), Sense::click());
                        draw_icon(&painter, at.back, IconId::Previous, text, BACK_ICON, m);
                        if back.clicked() {
                            crate::haptics::strong(ui.ctx());
                            click = Some(PanelClick::Back);
                        }
                    }
                }

                // The browser: the left buttons, the search bar and the list.
                let browser = at.panel.with_min_y(at.header.bottom());
                if !gear {
                    focus::open(ui, browser_id, browser);
                }
                // Search toggles the bar; the others are the caller's.
                let d = m.u(BUTTON_D);
                // The `Search` button is not drawn where the line is always in sight; the buttons below it move up.
                let mut slot = 0;
                // The player and the keys under it are one plate before the list.
                let plate = (self.sample.is_some() || self.player).then(|| {
                    let top = at.list.bottom() - m.u(strip_h(gear));
                    at.panel.with_min_y(top)
                });
                match plate {
                    Some(_) if decked => deck::player_joint(&painter, cx, at.panel),
                    Some(plate) if gear => look::plate(&painter, cx, plate),
                    _ => {}
                }
                if gear
                    && !decked
                    && let Some(i) = self.foot(ui, cx, &at, chrome)
                {
                    click = Some(PanelClick::Button(i));
                }
                let round = if gear { &[] } else { chrome.buttons };
                for (i, &button) in round.iter().enumerate() {
                    let (label, icon, enabled) = match button {
                        SideButton::SearchLine => continue,
                        SideButton::Search if self.search.always() => continue,
                        SideButton::Search => ("Search", None, true),
                        SideButton::Plain(label, enabled)
                        | SideButton::Toggle(label, _, enabled) => (label, None, enabled),
                        SideButton::Menu(enabled) => ("options", Some(IconId::Menu), enabled),
                    };
                    let center = at.button(slot);
                    slot += 1;
                    let mut color = text;
                    if !enabled {
                        color = text.gamma_multiply(DISABLED_ALPHA);
                    }
                    // By label: `modules_browser` / `search` is the Search button's id.
                    let button_id = id.with(label.to_lowercase());
                    let response = outline_circle_button(ui, button_id, center, d, color, m);
                    if response.clicked() && enabled {
                        crate::haptics::fine(ui.ctx());
                        match button {
                            SideButton::Search => {
                                // The line that is only in sight takes the keyboard; a started one hides.
                                match self.search.shown() && !self.search.idle() {
                                    true => self.search.end(),
                                    false => self.search.start(),
                                }
                                self.refreshed();
                                click = click.or(selecting);
                            }
                            _ => click = Some(PanelClick::Button(i)),
                        }
                    }
                    let on = match button {
                        // Lit while a search is going on, not while the line is only in sight.
                        SideButton::Search => self.search.shown() && !self.search.idle(),
                        SideButton::Toggle(_, on, _) => on,
                        _ => false,
                    };
                    if on {
                        painter.circle_filled(center, d / 2.0, text);
                        color = ink;
                    }
                    match icon {
                        Some(icon) => {
                            draw_icon(&painter, response.rect(), icon, color, MENU_ICON, m)
                        }
                        None => {
                            let (rect, align) = (response.rect(), Align2::CENTER_CENTER);
                            shrink(&painter, m, rect, align, label, BUTTON_LABEL_PT, color);
                        }
                    }
                }

                let row_h = m.round_px(m.u(search_bar::ROW_H));
                let mut list = at.list;
                // The sample strip takes the panel's bottom; the list shrinks by its height.
                if let Some(strip) = &mut self.sample {
                    let over = at.panel.with_max_y(at.list.bottom());
                    list.max.y -= m.u(strip_h(gear));
                    strip.show(ui, cx, over, id);
                } else if self.player && gear {
                    list.max.y -= m.u(strip_h(gear));
                    let over = at.panel.with_max_y(at.list.bottom());
                    SampleStrip::blank(&painter, cx, over);
                }
                // As do the keys.
                if let Some(keys) = &mut self.keys {
                    list.max.y -= m.u(KEYS_H);
                    keys.show(ui, cx, at.panel.with_max_y(at.list.bottom()), id);
                }
                if self.search.shown() {
                    let edited = if gear {
                        let line = list.with_max_y(list.top() + m.u(1.45));
                        list.min.y = line.bottom() + m.u(0.15);
                        let line = line.shrink2(vec2(m.u(look::EDGE), 0.0));
                        self.search.show_in(ui, cx, field, line)
                    } else {
                        list.min.y += m.u(search_bar::DROP);
                        self.search.show(ui, cx, field, browser)
                    };
                    if edited {
                        self.refreshed();
                    }
                }

                if decked && !chrome.chips.is_empty() {
                    if let Some(k) = self.filters(ui, cx, id, chrome.chips, &mut list) {
                        click = Some(PanelClick::Button(chrome.buttons.len() + k));
                    }
                } else if !chrome.chips.is_empty() {
                    // One line of chips, each as wide as its word needs. They come in pages: as many as fit whole;
                    // a swipe sideways turns to the next page with one haptic click, sliding (owner, 12.12.).
                    let (chip_h, gap) = match gear {
                        true => (m.u(1.3), m.u(0.16)),
                        false => (m.u(CHIP_H), m.u(0.3)),
                    };
                    let strip = list.with_max_y(list.top() + chip_h + 2.0 * gap);
                    list.min.y = strip.bottom();
                    let mut strip_painter = ui.painter_at(strip);
                    let font = match gear {
                        true => m.font_id_pt(9.0),
                        false => m.font_id(FontSize::Pt10),
                    };
                    let (pad, side) = match gear {
                        true => (m.u(0.5), m.u(look::EDGE)),
                        false => (m.u(0.7), m.u(search_bar::ROW_PAD_U)),
                    };
                    let widths: Vec<f32> = (chrome.chips.iter())
                        .map(|chip| {
                            let galley =
                                painter.layout_no_wrap(chip.label.to_owned(), font.clone(), text);
                            galley.size().x + 2.0 * pad
                        })
                        .collect();
                    // The pages: chip k's page and its x within it.
                    let page_w = strip.width();
                    let mut places: Vec<(usize, f32)> = Vec::new();
                    let (mut page, mut x) = (0_usize, side);
                    for w in &widths {
                        if x + w > page_w - side && x > side {
                            page += 1;
                            x = side;
                        }
                        places.push((page, x));
                        x += w + gap;
                    }
                    let pages = places.last().map_or(1, |(p, _)| p + 1);
                    self.chip_page = self.chip_page.min(pages - 1);
                    let drag = ui.interact(strip, id.with("chips"), Sense::drag());
                    let target = self.chip_page as f32 * page_w;
                    if drag.dragged() {
                        // The page follows the finger, with a little give past the ends.
                        let lo = -0.25 * page_w;
                        let hi = (pages - 1) as f32 * page_w + 0.25 * page_w;
                        self.chip_pos = (self.chip_pos - drag.drag_delta().x).clamp(lo, hi);
                    } else if drag.drag_stopped() {
                        // Past a fifth of a page, or flung: the next page that way, one click.
                        let from = self.chip_page as f32 * page_w;
                        let fling = ui.input(|i| i.pointer.delta().x);
                        let moved = self.chip_pos - from;
                        let turn = match (moved, fling) {
                            (d, _) if d > 0.2 * page_w => 1,
                            (d, _) if d < -0.2 * page_w => -1,
                            (_, f) if f < -4.0 => 1,
                            (_, f) if f > 4.0 => -1,
                            _ => 0,
                        };
                        let next =
                            (self.chip_page as i64 + turn).clamp(0, pages as i64 - 1) as usize;
                        if next != self.chip_page {
                            crate::haptics::strong(ui.ctx());
                        }
                        self.chip_page = next;
                    } else {
                        // Slide to the page (ease-out), no snapping by hand.
                        let dt = ui.input(|i| i.stable_dt).min(0.1);
                        let step = 1.0 - (-dt / 0.07).exp();
                        self.chip_pos += (target - self.chip_pos) * step;
                        if (target - self.chip_pos).abs() < 0.5 {
                            self.chip_pos = target;
                        } else {
                            ctx.request_repaint();
                        }
                    }
                    let origin = strip.left() - self.chip_pos;
                    let matte = |c: Color32| if gear { crate::ui::drums::calm(c) } else { c };
                    if gear {
                        let trough = Rect::from_min_max(
                            pos2(strip.left() + side, strip.top() + gap),
                            pos2(strip.right() - side, strip.bottom() - gap),
                        );
                        gear::glass(&strip_painter, cx, trough, m.u(0.24));
                        // What moves in the trough does not leave it.
                        strip_painter.set_clip_rect(trough.intersect(strip));
                        // The room a page has left over goes between its chips.
                        for p in 0..pages {
                            let of: Vec<usize> =
                                (0..places.len()).filter(|&k| places[k].0 == p).collect();
                            let Some(&end) = of.last() else { continue };
                            let left = page_w - side - (places[end].1 + widths[end]);
                            if of.len() > 1 && (p + 1 < pages || pages == 1) {
                                let more = left.max(0.0) / (of.len() - 1) as f32;
                                for (n, &k) in of.iter().enumerate() {
                                    places[k].1 += more * n as f32;
                                }
                            }
                        }
                    }
                    for (k, (chip, width)) in chrome.chips.iter().zip(&widths).enumerate() {
                        let (page, x) = places[k];
                        let pill = Rect::from_min_size(
                            pos2(origin + page as f32 * page_w + x, strip.top() + gap),
                            vec2(*width, chip_h),
                        );
                        if pill.right() < strip.left() || pill.left() > strip.right() {
                            continue;
                        }
                        if gear {
                            // A word over its category's colour; on, a key lit in it.
                            if chip.on {
                                let key = pill.shrink(m.u(0.07));
                                gear::raised(&strip_painter, cx, key, Some(matte(chip.color)));
                            } else {
                                let bar = Rect::from_center_size(
                                    pos2(pill.center().x, pill.bottom() - m.u(0.15)),
                                    vec2(pill.width() - m.u(0.6), m.u(0.07)),
                                );
                                let light = matte(chip.color).gamma_multiply(0.85);
                                strip_painter.rect_filled(bar, bar.height() / 2.0, light);
                            }
                            strip_painter.text(
                                pill.center() - vec2(0.0, m.u(0.05)),
                                Align2::CENTER_CENTER,
                                chip.label,
                                font.clone(),
                                gear::key_ink(cx, chip.on.then_some(matte(chip.color)), 0.8),
                            );
                        } else {
                            let radius = search_bar::corner(m);
                            // Every chip is filled with its colour; a lit one is full and ringed, the others softer.
                            let ink_color = search_bar::ink_on(chip.color);
                            let fill = match chip.on {
                                true => chip.color,
                                false => chip.color.gamma_multiply(CHIP_OFF_ALPHA),
                            };
                            strip_painter.rect_filled(pill, radius, fill);
                            if chip.on {
                                let ring = eframe::egui::Stroke::new(3.0_f32, text);
                                strip_painter.rect_stroke(
                                    pill,
                                    radius,
                                    ring,
                                    eframe::egui::StrokeKind::Inside,
                                );
                            }
                            strip_painter.text(
                                pill.center(),
                                Align2::CENTER_CENTER,
                                chip.label,
                                font.clone(),
                                ink_color,
                            );
                        }
                        let response = crate::ui::focus::interact(
                            ui,
                            pill.intersect(strip),
                            id.with(("chip", k)),
                            Sense::click(),
                        );
                        if response.clicked() {
                            crate::haptics::fine(ui.ctx());
                            click = Some(PanelClick::Button(chrome.buttons.len() + k));
                        }
                    }
                }

                if gear && chrome.back && !decked {
                    // The path on a line of its own, after the key that leads one folder up.
                    let line = list.with_max_y(list.top() + m.u(look::PATH));
                    list.min.y = line.bottom();
                    if self.up_key(ui, cx, id, line) {
                        click = Some(PanelClick::Back);
                    }
                    let path = Rect::from_x_y_ranges(
                        line.left() + m.u(look::EDGE + 1.5)..=line.right() - m.u(look::EDGE),
                        line.y_range(),
                    );
                    if let Some(part) = self.crumbs(ui, &painter, path, chrome, text, (id, true), m)
                    {
                        crate::haptics::fine(ui.ctx());
                        click = Some(PanelClick::Crumb(part));
                    }
                }

                if let Some(prompt) = &mut self.prompt {
                    let label = list.with_max_y(list.top() + m.u(CRUMB_H));
                    let field = Rect::from_x_y_ranges(
                        list.x_range(),
                        label.bottom()..=label.bottom() + row_h,
                    );
                    list.min.y = field.bottom();
                    let font = m.font_id(FontSize::Pt8);
                    let left = label.left_center() + vec2(m.u(PAD_X), 0.0);
                    painter.text(left, Align2::LEFT_CENTER, prompt.title, font, text);
                    painter.rect_filled(field, 0.0, c.control_fill.to_color32());
                    let field_id = id.with("prompt");
                    if prompt.focus {
                        // The cursor at the end of the name, not where the last name field left it.
                        let mut state = TextEditState::load(ui.ctx(), field_id).unwrap_or_default();
                        let end = CCursor::new(prompt.text.chars().count());
                        state.cursor.set_char_range(Some(CCursorRange::one(end)));
                        state.store(ui.ctx(), field_id);
                    }
                    let edit = TextEdit::singleline(&mut prompt.text)
                        .id(field_id)
                        .char_limit(NAME_LIMIT)
                        .frame(false)
                        .font(m.font_id(FontSize::Pt10))
                        .text_color(text)
                        .margin(vec2(m.u(PAD_X), 0.0))
                        .desired_width(field.width())
                        .min_size(field.size())
                        .vertical_align(Align::Center);
                    let mut response = ui.put(field, edit);
                    crate::android_text::edit(&mut response, &mut prompt.text, NAME_LIMIT);
                    if std::mem::take(&mut prompt.focus) {
                        response.request_focus();
                    }
                    // Enter names; anything else that takes the focus away drops the field.
                    if response.lost_focus() {
                        match ui.input(|i| i.key_pressed(Key::Enter)) {
                            true => click = Some(PanelClick::Enter),
                            false => self.prompt = None,
                        }
                    }
                }

                if decked {
                    deck::window(&mut list, m);
                }
                // Drags and the wheel scroll; rows sense clicks only, so a drag that starts on one still scrolls.
                let rows = rows(self.search.query());
                // A list with colours or filter chips draws all its rows in the smaller size, so that they line up.
                // The module lists' coloured rows are a little smaller; the sample lists keep the full row font (owner, 12.12.).
                let compact = chrome.chips.is_empty() && rows.iter().any(|r| r.accent.is_some());
                // Where each row starts and how tall it is: tiles are taller, and two of them share a line.
                let cols = if decked { deck::COLUMNS } else { 2 };
                let nth = |i: usize| {
                    (rows[..i].iter())
                        .filter(|r| matches!(r.kind, RowKind::Tile(..)))
                        .count()
                };
                let places: Vec<usize> = (0..rows.len()).map(nth).collect();
                let tile_h = match decked {
                    true => m.round_px(m.u(deck::TILE)),
                    false => m.round_px(row_h * TILE_H),
                };
                let mut tops = Vec::with_capacity(rows.len());
                let mut heights = Vec::with_capacity(rows.len());
                let mut content_h = 0.0_f32;
                // Over the player as many rows as fit whole, each a little higher or lower for it.
                let even = gear
                    && self.player
                    && !rows.iter().any(|r| {
                        let plain = matches!(r.kind, RowKind::Enabled(_) | RowKind::Selected(_));
                        !plain && !matches!(r.kind, RowKind::Disabled)
                    });
                // The housing's rows are one height: a lower browser shows fewer of them.
                let paged = rows.iter().any(|r| {
                    let shelf = matches!(r.kind, RowKind::Drawer(..) | RowKind::Shelf(..));
                    let tile = matches!(r.kind, RowKind::Tile(..) | RowKind::Key(..));
                    shelf || tile || matches!(r.kind, RowKind::Section | RowKind::Note)
                });
                if decked && !paged {
                    gear::glass(&painter, cx, list, m.u(0.24));
                    list = list.shrink(m.u(0.05));
                }
                let row_h = if decked { m.u(deck::SOUND) } else { row_h };
                for (i, row) in rows.iter().enumerate() {
                    match row.kind {
                        RowKind::Drawer(_, place) => {
                            let h = m.round_px(m.u(deck::DRAWER));
                            heights.push(h);
                            if place > 0 {
                                tops.push(tops.last().copied().unwrap_or(0.0));
                            } else {
                                tops.push(content_h);
                                content_h += h;
                            }
                        }
                        RowKind::Key(_, place, _) => {
                            let h = m.round_px(m.u(deck::KEYS_ROW));
                            heights.push(h);
                            if place > 0 {
                                tops.push(tops.last().copied().unwrap_or(0.0));
                            } else {
                                tops.push(content_h);
                                content_h += h;
                            }
                        }
                        RowKind::Tile(..) => {
                            heights.push(tile_h);
                            if !places[i].is_multiple_of(cols) {
                                tops.push(tops.last().copied().unwrap_or(0.0));
                            } else {
                                tops.push(content_h);
                                content_h += tile_h;
                            }
                        }
                        _ => {
                            let h = match row.kind {
                                RowKind::Section if decked => m.round_px(m.u(deck::HEADING)),
                                RowKind::Note if decked => m.round_px(m.u(deck::SHELF)),
                                RowKind::Section if gear => m.round_px(row_h * look::HEADING),
                                RowKind::Shelf(..) => m.round_px(m.u(deck::SHELF)),
                                _ => row_h,
                            };
                            tops.push(content_h);
                            heights.push(h);
                            content_h += h;
                        }
                    }
                }
                if std::mem::take(&mut self.reveal)
                    && let Some(i) = rows.iter().position(|r| r.picked)
                {
                    let top = tops[i];
                    let shown = self.scroll_y.max(top + heights[i] - list.height());
                    self.scroll_y = shown.min(top);
                }
                let drag = ui.interact(list, id.with("list"), Sense::drag());
                let mut moved = drag.drag_delta().y;
                let finger = ui.input(|i| i.pointer.latest_pos());
                // A scrub ends with the finger's lift; while it runs the list does not follow the finger, it scrolls
                // only when the finger nears its top or bottom edge.
                if !ui.input(|i| i.pointer.any_down()) {
                    self.scrub = false;
                    self.scrub_decided = false;
                    self.scrub_last = None;
                    self.hold_picked = false;
                }
                if self.scrub {
                    moved = 0.0;
                    if let Some(p) = finger {
                        let edge = m.u(SCRUB_EDGE);
                        let near = |d: f32| ((edge - d) / edge).clamp(0.0, 1.0);
                        let (up, down) = (near(p.y - list.top()), near(list.bottom() - p.y));
                        let dt = ui.input(|i| i.stable_dt).min(0.1);
                        moved += (up - down) * m.u(SCRUB_SPEED) * dt;
                        if up > 0.0 || down > 0.0 {
                            ctx.request_repaint();
                        }
                    }
                } else if crate::ui::file_drag::dragging(ctx) {
                    // A row dragged out of the list leaves it where it is.
                    moved = 0.0;
                } else if drag.contains_pointer() {
                    moved += ui.input(|i| i.smooth_scroll_delta.y);
                }
                let most = (content_h - list.height()).max(0.0);
                if even {
                    // A flung list rolls on, and it always comes to rest on whole rows.
                    let held = drag.is_pointer_button_down_on() || drag.dragged() || self.scrub;
                    if drag.drag_stopped() && !self.scrub {
                        let speed = ui.input(|i| i.pointer.velocity().y);
                        let to = self.scroll_y - speed * FLING_S;
                        self.glide = Some((to / row_h).round() * row_h);
                    } else if held || moved != 0.0 {
                        self.glide = None;
                    } else if self.glide.is_none() && !ui.input(|i| i.pointer.any_down()) {
                        let to = (self.scroll_y / row_h).round() * row_h;
                        self.glide = ((to - self.scroll_y).abs() > 0.01).then_some(to);
                    }
                    if let Some(to) = self.glide {
                        let to = to.clamp(0.0, most);
                        let left = to - self.scroll_y;
                        if left.abs() < 0.3 || !anim::enabled(ctx) {
                            (self.scroll_y, self.glide) = (to, None);
                        } else {
                            self.scroll_y += anim::step(ctx, GLIDE_KEEP) * left;
                            ctx.request_repaint();
                        }
                    }
                }
                self.scroll_y = (self.scroll_y - moved).clamp(0.0, most);
                let scroll = m.round_px(self.scroll_y);
                if gear {
                    crate::haptics::notch(ctx, id, self.scroll_y, row_h);
                }

                let mut painter = ui.painter_at(list);
                focus::open(ui, rows_id, list);
                // The picked row's full rect, what a click on it gives, its index and name, for the audition strip.
                let mut picked = None;
                // The flashing row's full rect, when it shows.
                let mut flashed = None;
                let now = ui.input(|i| i.time);
                // The slide after a category opens (from the right) or closes (from the left): a short way, ease-out cubic,
                // coming out of the glass. It goes by the frames that are drawn, not by the clock: reading a folder takes
                // a frame or two, and by the clock it had then lost half of its way (owner, 29.12.: it stuttered).
                let shift = match self.slide {
                    Some((at, dir)) if anim::enabled(ui.ctx()) && at < 1.0 => {
                        let k = 1.0 - at;
                        let step = ui.input(|i| i.unstable_dt).min(1.0 / 50.0);
                        self.slide = Some((at + step / SLIDE_SECS, dir));
                        ui.ctx().request_repaint();
                        painter.multiply_opacity(1.0 - k * k);
                        dir * k * k * k * list.width() * 0.14
                    }
                    _ => {
                        self.slide = None;
                        0.0
                    }
                };
                // Nothing else is asked for while it moves.
                if decked && self.slide.is_none() {
                    // The outlines of what comes next are read before it is in sight, those in sight first of all.
                    let y = |i: usize| tops[i] - scroll;
                    let near = |i: &usize| {
                        let y = y(*i);
                        y < 2.5 * list.height() && y > -1.5 * list.height()
                    };
                    let far = |i: &usize| {
                        let mid = 0.5 * list.height();
                        -((y(*i) - mid).abs() as i64)
                    };
                    let mut order: Vec<usize> = (0..rows.len()).filter(near).collect();
                    order.sort_by_key(far);
                    for row in order.into_iter().map(|i| &rows[i]) {
                        let word = match row.mark {
                            Some(Mark::Pill(word, _)) => Some(word),
                            _ => None,
                        };
                        if let Some(file) = row.file {
                            crate::ui::thumbs::get(ctx, file, deck::is_table(word));
                        }
                    }
                }
                // The start page's troughs: the drawers', and one for each run of shelves.
                let mut seats: Vec<(usize, Rect)> = Vec::new();
                if decked && paged {
                    let at = |i: usize| {
                        let top = list.top() - scroll + tops[i];
                        Rect::from_x_y_ranges(list.x_range(), top..=top + heights[i])
                            .translate(vec2(shift, 0.0))
                    };
                    for (i, row) in rows.iter().enumerate() {
                        let whole = match row.kind {
                            RowKind::Drawer(_, 0) => at(i).with_max_y(at(i).bottom() - m.u(0.3)),
                            RowKind::Drawer(..) | RowKind::Section => continue,
                            RowKind::Key(..) => continue,
                            _ => at(i),
                        };
                        let follows = i > 0
                            && !matches!(rows[i - 1].kind, RowKind::Section | RowKind::Drawer(..));
                        match seats.last_mut().filter(|_| follows) {
                            Some((_, seat)) => *seat = seat.union(whole),
                            None => seats.push((i, whole)),
                        }
                    }
                    for (_, seat) in &mut seats {
                        *seat =
                            deck::trough(&painter, cx, seat.expand2(vec2(0.0, m.u(0.05))), list);
                    }
                }
                let seat_of = |i: usize| (seats.iter().rev()).find(|(k, _)| *k <= i).map(|s| s.1);
                for (i, row) in rows.into_iter().enumerate() {
                    let (row_h, top) = (heights[i], list.top() - scroll + tops[i]);
                    let rect = Rect::from_x_y_ranges(list.x_range(), top..=top + row_h)
                        .translate(vec2(shift, 0.0));
                    let item = !row.folder && row.picked;
                    if let (true, RowKind::Enabled(pick) | RowKind::Selected(pick)) =
                        (item, &row.kind)
                    {
                        picked = Some((rect, *pick, i, row.name));
                    }
                    if top >= list.bottom() || top + row_h <= list.top() {
                        continue;
                    }
                    let mut look = RowLook {
                        name: row.name,
                        place: row.sub,
                        font: ROW_FONT,
                        ink: text,
                        current: row.picked && !(item && self.audition.loading),
                        pressed: false,
                        hovered: false,
                        select: None,
                        bold: false,
                        mark: row.mark,
                        gear,
                        lead: 0.0,
                        trail: 0.0,
                        light: row.accent,
                    };
                    match row.kind {
                        RowKind::Section if decked => {
                            let label = rect.with_min_x(rect.left() + m.u(0.25));
                            let (left, name) = (Align2::LEFT_CENTER, row.name.to_uppercase());
                            gear::label(
                                &painter,
                                cx,
                                label,
                                left,
                                &name,
                                8,
                                gear::engraved(cx, 0.6),
                            );
                            continue;
                        }
                        RowKind::Section if gear => {
                            let label = rect.with_min_x(rect.left() + m.u(look::EDGE + 0.1));
                            let left = Align2::LEFT_CENTER;
                            let (name, ink) = (row.name.to_uppercase(), gear::ink(cx, 0.55));
                            gear::label(&painter, cx, label, left, &name, 8, ink);
                            continue;
                        }
                        RowKind::Section => {
                            painter.rect_filled(rect, 0.0, text.gamma_multiply(SECTION_ALPHA));
                            let label = rect.with_min_x(rect.left() + m.u(SECTION_PAD));
                            let font = m.font_id(SECTION_FONT);
                            truncated(
                                &painter,
                                label,
                                Align2::LEFT_CENTER,
                                row.name,
                                font,
                                text,
                                0,
                            );
                            continue;
                        }
                        RowKind::Note => {
                            let room = rect.shrink2(vec2(m.u(look::EDGE + 0.1), 0.0));
                            let left = Align2::LEFT_CENTER;
                            gear::label(&painter, cx, room, left, row.name, 9, gear::ink(cx, 0.5));
                            continue;
                        }
                        RowKind::Drawer(pick, _) | RowKind::Shelf(pick) => {
                            let face = match row.kind {
                                RowKind::Drawer(_, place) => deck::drawer_rect(rect, place, m),
                                _ => rect,
                            };
                            let mut response = crate::ui::focus::interact(
                                ui,
                                face.intersect(list),
                                id.with(("folder", i)),
                                Sense::click(),
                            );
                            let calm = eframe::egui::Vec2::length;
                            let press = crate::ui::gesture::press(ui, &mut response, m, calm);
                            let shown = deck::Sound {
                                name: row.name,
                                place: row.sub,
                                file: None,
                                color: row.accent.unwrap_or(look::STAR),
                                word: None,
                                star: row.star,
                                current: false,
                                down: response.is_pointer_button_down_on(),
                                enabled: true,
                                select: None,
                                sign: None,
                            };
                            let cut = seat_of(i).map_or(painter.clone(), |seat| {
                                painter.with_clip_rect(painter.clip_rect().intersect(seat))
                            });
                            // Its star's own place at the right end.
                            let star = matches!(row.kind, RowKind::Shelf(_))
                                && row.star
                                && (response.interact_pointer_pos())
                                    .is_some_and(|p| p.x > face.right() - m.u(deck::STAR_W))
                                && (response.interact_pointer_pos())
                                    .is_some_and(|p| p.x < face.right() - m.u(1.05));
                            match row.kind {
                                RowKind::Drawer(_, place) => {
                                    deck::drawer(&cut, cx, face, place, &shown);
                                }
                                _ => deck::shelf(&cut, cx, face, &shown, row.star),
                            }
                            if press.long || star && response.clicked() && !press.long_released {
                                click = Some(PanelClick::Star(pick));
                            } else if response.clicked() && !press.long_released {
                                crate::haptics::fine(ui.ctx());
                                click = Some(PanelClick::Row(pick));
                            }
                            continue;
                        }
                        RowKind::Key(pick, place, of) => {
                            let key = deck::key_rect(rect, (place, of), m);
                            let response = crate::ui::focus::interact(
                                ui,
                                key.intersect(list),
                                id.with(("key", i)),
                                Sense::click(),
                            );
                            let down = response.is_pointer_button_down_on();
                            deck::key(&painter, cx, rect, (place, of), row.name, down);
                            if response.clicked() {
                                crate::haptics::fine(ui.ctx());
                                click = Some(PanelClick::Row(pick));
                            }
                            continue;
                        }
                        RowKind::Tile(pick, right) => {
                            // A category tile: tinted in the category's colour, its title, the examples, the count.
                            let gap = m.u(TILE_GAP);
                            let w = (rect.width() - 3.0 * gap) / 2.0;
                            let x = rect.left() + gap + if right { w + gap } else { 0.0 };
                            let tile = Rect::from_min_size(
                                pos2(x, rect.top() + gap / 2.0),
                                vec2(w, rect.height() - gap),
                            );
                            let color = row.accent.unwrap_or(text);
                            if decked {
                                let w = rect.width() / cols as f32;
                                let x = rect.left() + (places[i] % cols) as f32 * w;
                                let tile = Rect::from_min_size(
                                    pos2(x, rect.top()),
                                    vec2(w, rect.height()),
                                );
                                let response = crate::ui::focus::interact(
                                    ui,
                                    tile.intersect(list),
                                    id.with(("tile", i)),
                                    Sense::click(),
                                );
                                let color = row.accent.unwrap_or(look::STAR);
                                let at = (places[i] % cols, places[i] / cols);
                                let down = response.is_pointer_button_down_on();
                                let shown = (row.sign, row.name, color);
                                deck::tile(&painter, cx, tile, shown, at, down);
                                if response.clicked() {
                                    crate::haptics::fine(ui.ctx());
                                    click = Some(PanelClick::Row(pick));
                                }
                                continue;
                            }
                            if gear {
                                let gap = m.u(0.2);
                                let edge = m.u(look::EDGE);
                                let w = (rect.width() - 2.0 * edge - gap) / 2.0;
                                let x = rect.left() + edge + if right { w + gap } else { 0.0 };
                                let tile = Rect::from_min_size(
                                    pos2(x, rect.top() + gap / 2.0),
                                    vec2(w, rect.height() - gap),
                                );
                                let response = crate::ui::focus::interact(
                                    ui,
                                    tile.intersect(list),
                                    id.with(("tile", i)),
                                    Sense::click(),
                                );
                                let count = match row.mark {
                                    Some(Mark::Ext(count)) => Some(count),
                                    _ => None,
                                };
                                let shown = look::Tile {
                                    sign: row.sign,
                                    name: row.name,
                                    sub: row.sub,
                                    count,
                                    folder: row.folder,
                                    color: row.accent.unwrap_or(look::STAR),
                                    down: response.is_pointer_button_down_on(),
                                };
                                look::tile(&painter, cx, tile, &shown);
                                if response.clicked() {
                                    crate::haptics::fine(ui.ctx());
                                    click = Some(PanelClick::Row(pick));
                                }
                                continue;
                            }
                            painter.rect_filled(tile, m.u(TILE_RADIUS), color);
                            let pad = m.u(0.7);
                            let title = Rect::from_x_y_ranges(
                                tile.left() + pad..=tile.right() - m.u(1.6),
                                tile.top() + m.u(0.2)..=tile.center().y + m.u(0.1),
                            );
                            let font = m.font_id(FontSize::Pt12);
                            let ink = search_bar::ink_on(color);
                            truncated_bold(
                                &painter,
                                title,
                                Align2::LEFT_CENTER,
                                row.name,
                                font,
                                ink,
                                0,
                            );
                            if let Some(sub) = row.sub {
                                let line = Rect::from_x_y_ranges(
                                    tile.left() + pad..=tile.right() - m.u(0.4),
                                    tile.center().y..=tile.bottom() - m.u(0.2),
                                );
                                let dim = ink.gamma_multiply(TILE_SUB_ALPHA);
                                let font = m.font_id(FontSize::Pt8);
                                truncated(&painter, line, Align2::LEFT_CENTER, sub, font, dim, 0);
                            }
                            if let Some(Mark::Ext(count)) = row.mark {
                                let at = pos2(tile.right() - m.u(0.5), tile.top() + m.u(0.5));
                                let font = m.font_id(FontSize::Pt8);
                                painter.text(
                                    at,
                                    Align2::RIGHT_TOP,
                                    count,
                                    font,
                                    ink.gamma_multiply(0.7),
                                );
                            }
                            let response = crate::ui::focus::interact(
                                ui,
                                tile.intersect(list),
                                id.with(("tile", i)),
                                Sense::click(),
                            );
                            if response.clicked() {
                                crate::haptics::fine(ui.ctx());
                                click = Some(PanelClick::Row(pick));
                            }
                            continue;
                        }
                        RowKind::Enabled(pick) | RowKind::Selected(pick) => {
                            let row_id = id.with(("row", i));
                            let response = crate::ui::focus::interact(
                                ui,
                                rect.intersect(list),
                                row_id,
                                Sense::click(),
                            );
                            let mut sideways = false;
                            let mut held = false;
                            if row.folder && self.scrub_enabled && selecting.is_none() {
                                let press = crate::ui::gesture::press(
                                    ui,
                                    &mut response.clone(),
                                    m,
                                    eframe::egui::Vec2::length,
                                );
                                held = press.long_released;
                                if press.long {
                                    click = Some(PanelClick::Star(pick));
                                }
                            }
                            if !row.folder && self.scrub_enabled {
                                let press = crate::ui::gesture::press(
                                    ui,
                                    &mut response.clone(),
                                    m,
                                    eframe::egui::Vec2::length,
                                );
                                // How long this press has rested, and whether it has left the calm zone.
                                let rest = ui.input(|i| {
                                    let (o, p) =
                                        (i.pointer.press_origin()?, i.pointer.latest_pos()?);
                                    let t = i.time - i.pointer.press_start_time()?;
                                    Some((
                                        t,
                                        crate::ui::gesture::left_calm(o, Some(p), m.u(1.0)),
                                        p - o,
                                    ))
                                });
                                if selecting.is_none()
                                    && !self.hold_picked
                                    && !row.picked
                                    && response.is_pointer_button_down_on()
                                    && let Some((t, left, _)) = rest
                                    && !left
                                {
                                    if t >= HOLD_PICK_S {
                                        // Resting on a sample picks it (its audition starts); no second pick on release.
                                        self.hold_picked = true;
                                        crate::haptics::fine(ui.ctx());
                                        click = Some(PanelClick::Row(pick));
                                        self.flash = Some((i, row.name.to_owned(), now));
                                    } else {
                                        ctx.request_repaint_after_secs((HOLD_PICK_S - t) as f32);
                                    }
                                }
                                // Select mode: the row under the long press is selected, and the finger can carry on
                                // over more.
                                if press.long && !self.hold_picked && selecting.is_some() {
                                    crate::haptics::strong(ui.ctx());
                                    click = Some(PanelClick::Row(pick));
                                    self.scrub_last = Some(i);
                                }
                                // Rested and then moved along the list: it plays each row it passes (in select mode,
                                // selects each); held long and moved across it, the row is dragged out
                                // ([`crate::ui::file_drag`]): further and surer than a wobble.
                                let travel = rest.filter(|(_, left, _)| *left).map(|(.., d)| d);
                                let may_scrub = match selecting.is_some() {
                                    true => press.held,
                                    false => self.hold_picked,
                                };
                                if let (true, false, Some(d)) =
                                    (may_scrub, self.scrub_decided, travel)
                                    && d.y.abs() > d.x.abs()
                                {
                                    self.scrub_decided = true;
                                    self.scrub = true;
                                    self.scrub_last = Some(i);
                                    crate::haptics::fine(ui.ctx());
                                }
                                sideways = press.held
                                    && !self.scrub
                                    && rest.is_some_and(|(_, _, d)| {
                                        d.length() > m.u(1.0) && d.x.abs() > d.y.abs()
                                    });
                            }
                            if !row.folder
                                && !self.scrub
                                && match self.scrub_enabled {
                                    true => sideways,
                                    false => crate::ui::file_drag::row_dragged(ui, &response, m),
                                }
                            {
                                click = Some(PanelClick::Drag(pick));
                            }
                            if self.scrub
                                && !row.folder
                                && self.scrub_last != Some(i)
                                && finger.is_some_and(|p| rect.intersect(list).contains(p))
                            {
                                self.scrub_last = Some(i);
                                crate::haptics::fine(ui.ctx());
                                click = Some(PanelClick::Row(pick));
                                if selecting.is_none() {
                                    self.flash = Some((i, row.name.to_owned(), now));
                                }
                            }
                            let starred = decked
                                && self.scrub_enabled
                                && selecting.is_none()
                                && (response.interact_pointer_pos())
                                    .is_some_and(|p| p.x > rect.right() - m.u(deck::STAR_W));
                            if response.clicked() && !self.hold_picked && !held && starred {
                                click = Some(PanelClick::Star(pick));
                            } else if response.clicked() && !self.hold_picked && !held {
                                crate::haptics::fine(ui.ctx());
                                click = Some(PanelClick::Row(pick));
                                // Row flash on pick: every tap on an item row starts it over, a re-tap of the
                                // picked row too; a tap in select mode only selects.
                                if !row.folder && selecting.is_none() {
                                    self.flash = Some((i, row.name.to_owned(), now));
                                }
                            }
                            if selectable && !self.scrub_enabled && response.secondary_clicked() {
                                crate::haptics::strong(ui.ctx());
                                let at = response.interact_pointer_pos().unwrap_or(rect.center());
                                click = Some(PanelClick::Context(pick, at));
                            }
                            look.pressed = response.is_pointer_button_down_on();
                            look.hovered = crate::ui::widgets::hovered(ui, &response);
                            let selected = matches!(row.kind, RowKind::Selected(_));
                            look.select = checks.map(|t| (swell(t, i), selected));
                        }
                        RowKind::Disabled => {
                            look.ink = text.gamma_multiply(DISABLED_ALPHA);
                            look.select = checks.map(|t| (swell(t, i), false));
                        }
                    }
                    if (self.flash.as_ref()).is_some_and(|(f, name, _)| *f == i && name == row.name)
                    {
                        flashed = Some(rect);
                    }
                    // A coloured row (a category's module, a tagged sample): the text a little smaller; the pill at the
                    // right says the category, no bar at the left (owner, 12.12.: too restless).
                    let text_rect = rect;
                    if decked {
                        let shown = deck::Sound {
                            name: row.name,
                            place: row.sub,
                            file: row.file,
                            color: row.accent.unwrap_or(gear::ink(cx, 0.6)),
                            word: match row.mark {
                                Some(Mark::Pill(word, _)) => Some(word),
                                _ => None,
                            },
                            star: row.star,
                            current: look.current,
                            down: look.pressed || look.hovered,
                            enabled: !matches!(row.kind, RowKind::Disabled),
                            select: look.select,
                            sign: row.sign,
                        };
                        let cut = seat_of(i).map_or(painter.clone(), |seat| {
                            painter.with_clip_rect(painter.clip_rect().intersect(seat))
                        });
                        match row.folder {
                            true => deck::shelf(&cut, cx, text_rect, &shown, self.scrub_enabled),
                            false => deck::sound(&cut, cx, text_rect, &shown),
                        }
                        continue;
                    }
                    if compact && matches!(row.kind, RowKind::Enabled(_) | RowKind::Selected(_)) {
                        look.font = COLOR_ROW_FONT;
                    }
                    // The app's look: a picture before the name, and a sample's length after it.
                    let pictured = gear && (row.folder || row.file.is_some());
                    let playing = look.current && row.file.is_some();
                    if pictured {
                        look.lead = match row.folder {
                            true => 0.0,
                            false => look::PICTURE + 0.5,
                        };
                        if row.file.is_some() {
                            look.trail = if playing { 3.3 } else { 2.2 };
                            // Its length says more than its type.
                            look.mark = look.mark.filter(|k| !matches!(k, Mark::Ext(_)));
                        }
                    }
                    if row.star {
                        look.trail = 0.9;
                    }
                    let sign = row.sign.filter(|_| gear);
                    if sign.is_some() {
                        look.lead = 1.75;
                    }
                    search_bar::paint_row(&painter, cx, text_rect, &look);
                    if let Some(sign) = sign {
                        let x = rect.left() + m.u(search_bar::ROW_PAD_U);
                        let seat = Rect::from_center_size(
                            pos2(x + m.u(0.65), rect.center().y),
                            vec2(m.u(1.35), m.u(1.35)),
                        );
                        gear::glass(&painter, cx, seat, m.u(0.2));
                        let on = !matches!(row.kind, RowKind::Disabled);
                        glyph::paint(&painter, cx, (seat, m.u(1.05)), sign, on);
                    }
                    if pictured {
                        let shift = look.select.map_or(0.0, |(t, _)| m.u(0.75) * t);
                        let x = rect.left() + m.u(search_bar::ROW_PAD_U) + shift;
                        if let Some(file) = row.file {
                            // Only behind the sound it is dark; it has its own colour whether it is chosen or not.
                            let seat = Rect::from_min_size(
                                pos2(x - m.u(0.05), rect.top() + m.u(0.28)),
                                vec2(m.u(look::PICTURE), rect.height() - m.u(0.56)),
                            );
                            gear::glass(&painter, cx, seat, m.u(0.12));
                            let seat = seat.shrink2(vec2(m.u(0.16), m.u(0.1)));
                            let color = row.accent.unwrap_or(gear::ink(cx, 0.55));
                            let seconds = look::wave(&painter, cx, seat, (file, false), color);
                            let mut end = Rect::from_x_y_ranges(
                                rect.right() - m.u(look.trail + 0.4)..=rect.right() - m.u(0.6),
                                rect.y_range(),
                            );
                            if playing {
                                let at = pos2(end.right() - m.u(0.35), rect.center().y);
                                let icon = Rect::from_center_size(at, vec2(m.u(1.0), m.u(1.0)));
                                let green = crate::ui::widgets::gear::light(cx);
                                draw_icon(&painter, icon, IconId::Play, green, 0.75, m);
                                end.max.x -= m.u(1.1);
                            }
                            if let Some(length) = seconds {
                                let ink = gear::ink(cx, 0.5);
                                let right = Align2::RIGHT_CENTER;
                                gear::label(&painter, cx, end, right, &length, 8, ink);
                            }
                        } else if row.star {
                            let at = pos2(rect.right() - m.u(2.0), rect.center().y);
                            look::star(&painter, at, m.u(0.3));
                        }
                    }
                }
                focus::close(ctx, rows_id);
                // The loading pulse over the picked row, the audition strip's or not (a Slicer's or a sample picker's
                // pick decoding on the worker pulses too).
                let shown = picked.filter(|(rect, ..)| rect.intersect(list).is_positive());
                if let Some((rect, ..)) = shown {
                    self.audition.paint(&painter, cx, rect, now);
                }
                if self.audition.on {
                    // Over the picked row, after it: it takes the touch before the row does.
                    if let Some((rect, ..)) = shown {
                        ui.interact(rect.intersect(list), strip_id, Sense::click_and_drag());
                    }
                    if ui.input(focus_lost) {
                        self.audition.release();
                    }
                    let steps = fingers(ui, strip_id);
                    let tapped = steps.iter().any(|s| matches!(s, Finger::Down(..)));
                    if self.audition.touch(&steps, picked.map(|(rect, ..)| rect))
                        && let Some((_, pick, ..)) = picked
                    {
                        click = Some(PanelClick::Row(pick));
                    }
                    // Enter is the strip's while it has the focus; a note it holds goes as the focus leaves.
                    let (pressed, down) = match focus::focused(ctx) == Some(strip_id) && !typing {
                        true => {
                            ctx.input_mut(|i| (keys.consume_press(i, "open"), keys.down(i, "open")))
                        }
                        false => (false, false),
                    };
                    self.audition.key(pressed, down);
                    // Row flash on pick: the strip takes a re-tap of the picked row and Enter on it (they play it):
                    // those flash it too.
                    if let (true, Some((_, _, i, name))) = (tapped || pressed, picked) {
                        self.flash = Some((i, name.to_owned(), now));
                    }
                }
                // Row flash on pick, over the row and whatever marks it (the loading pulse), from the frame after the
                // tap: a picker that closes on its pick shows no flash at all. It repaints only while it runs.
                if let Some((.., t0)) = self.flash {
                    let left = 1.0 - ((now - t0) / FLASH_S) as f32;
                    match left > 0.0 {
                        true => {
                            if let (true, Some(rect)) = (now > t0, flashed) {
                                let fill = text.gamma_multiply(FLASH_ALPHA * left);
                                let (shape, radius) = match decked {
                                    true => deck::seat(rect, m),
                                    false => search_bar::row_shape(rect, m),
                                };
                                painter.rect_filled(shape, radius, fill);
                            }
                            ui.ctx().request_repaint();
                        }
                        false => self.flash = None,
                    }
                }
                // Over the rows: a finger on the thumb drags it (#111).
                let (bar, u) = (id.with("scrollbar"), m.u(1.0));
                let list = match decked {
                    // On the metal beside the glass.
                    true => list.with_max_x(at.panel.right() - m.u(0.03)),
                    false => list,
                };
                scroller::list_scrollbar(ui, bar, list, u, content_h, &mut self.scroll_y, text);
                focus::close(ctx, browser_id);
                // The audition strip is no part of the browser: a focus target of its own, over the picked row, in view
                // or not.
                if let (true, Some((rect, ..))) = (self.audition.on, picked) {
                    focus::register(ui, strip_id, rect, focus::Kind::Container);
                }
            });
        // The slide, on what the panel drew this frame (its layer only).
        ctx.transform_layer_shapes(
            LayerId::new(Order::Foreground, id),
            TSTransform::from_translation(slide),
        );
        if decked {
            self.deck_cut(ctx, id);
        }
        if click.is_some() {
            // Nothing else redraws the screen without the panel, or with its new rows.
            ctx.request_repaint();
        }
        click
    }

    /// The search shows `query` again, as typed before (a found folder was left).
    pub(crate) fn restore_search(&mut self, query: &str) {
        self.search.restore(query);
        self.refreshed();
    }

    /// The text of the search as typed.
    pub(crate) fn search_text(&self) -> &str {
        self.search.query()
    }

    /// The search ends as a found folder opens: the bar hides, its query cleared, the list refreshed.
    pub(crate) fn end_search(&mut self) {
        self.search.end();
        self.refreshed();
    }

    /// The header's breadcrumb inside a folder: the parts in a line the finger moves sideways (it starts with the end
    /// in view), a tap on a part going up to it ([`PanelClick::Crumb`], owner 12.12.). Gives the tapped part.
    #[allow(clippy::too_many_arguments)]
    fn crumbs(
        &mut self,
        ui: &mut eframe::egui::Ui,
        painter: &eframe::egui::Painter,
        area: Rect,
        chrome: &Chrome,
        text: Color32,
        (id, small): (Id, bool),
        m: &Metrics,
    ) -> Option<usize> {
        use eframe::egui::TextFormat;
        use eframe::egui::text::{CCursor, LayoutJob};
        // The line of its own that the app's look gives the path needs no room for the arrow.
        let lead = match small {
            true => 0,
            false => chrome.title.len() - chrome.title.trim_start().len(),
        };
        let parts: Vec<&str> = chrome.title.trim_start().split(" | ").collect();
        let font = m.font_id(if small {
            FontSize::Pt10
        } else {
            FontSize::Pt18
        });
        let format = |color| TextFormat::simple(font.clone(), color);
        // One galley of the whole breadcrumb (its text is the title as it is), the parts in their own colours.
        let mut job = LayoutJob::default();
        job.append(&chrome.title[..lead], 0.0, format(text));
        let mut chars = chrome.title[..lead].chars().count();
        let mut bounds = Vec::new();
        for (k, part) in parts.iter().enumerate() {
            if k > 0 {
                job.append(" | ", 0.0, format(text.gamma_multiply(0.5)));
                chars += 3;
            }
            let ink = match k + 1 == parts.len() {
                true => text,
                false => text.gamma_multiply(0.7),
            };
            job.append(part, 0.0, format(ink));
            bounds.push((chars, chars + part.chars().count()));
            chars += part.chars().count();
        }
        let galley = painter.layout_job(job);
        let x_of = |c: usize| galley.pos_from_cursor(CCursor::new(c)).left();
        let spans: Vec<(f32, f32)> = bounds.iter().map(|(a, b)| (x_of(*a), x_of(*b))).collect();
        // The spaces clear the Back arrow; the line moves right of them.
        let (start, end) = (spans[0].0, spans[spans.len() - 1].1);
        let area = area.with_min_x(area.left() + start);
        let max = (end - start - area.width()).max(0.0);
        // A new path shows its end.
        if self.crumb_path != chrome.title {
            self.crumb_path = chrome.title.to_owned();
            self.crumb_scroll = max;
        }
        let response = ui.interact(area, id.with("crumbs"), Sense::click_and_drag());
        self.crumb_scroll = (self.crumb_scroll - response.drag_delta().x).clamp(0.0, max);
        // The galley's left, so that part 0 starts at the area's left minus the scroll.
        let left = area.left() - start - self.crumb_scroll;
        let at = pos2(left, area.center().y - galley.size().y / 2.0);
        painter.with_clip_rect(area).galley(at, galley, text);
        let tap = response
            .clicked()
            .then(|| response.interact_pointer_pos())
            .flatten()?;
        let x = tap.x - left;
        spans
            .iter()
            .position(|(a, b)| x >= *a - m.u(0.3) && x <= *b + m.u(0.3))
    }

    /// Where the menu of the button tapped last goes, over the rail: the app's look; `None` in the classic one, whose
    /// buttons stand down the edge ([`Layout::button`]).
    pub(crate) fn menu_at(&self) -> Option<Pos2> {
        self.menu_at
    }

    /// The list was refreshed (a search, a folder entered or left, a sort, select mode): the audition strip turns off
    /// and the sample strip stops.
    pub(crate) fn refreshed(&mut self) {
        // The rows change: no flash stays on what is now another row.
        self.flash = None;
        self.audition.off();
        if let Some(strip) = &mut self.sample {
            strip.stop();
        }
    }
}

#[cfg(test)]
mod tests;
