//! The playlist screen: time ruler, tracks, transport bar and keyboard.
//! Bands and keys are laid out by pure functions; the painters below consume their rects.

use std::ops::Range;
use std::time::Duration;

use eframe::egui::{
    self, Align2, Color32, Id, Painter, PointerButton, Pos2, Rangef, Rect, Sense, Vec2, pos2, vec2,
};

use honeydew_audio::device::{AudioCommand, OutputSnapshot};

use crate::history::Step;
use crate::icons::{IconId, draw_icon};
use crate::metrics::{FontSize, Metrics};
use crate::settings::Settings;
use crate::song::{ChannelKind, LaneKind, PPQ, Song, TimeSig};
use crate::theme::{RECORD_COLOR, channel_color};
use crate::ui::add_channel_menu::{self, AddChannelPick};
use crate::ui::automation::value::time_items;
use crate::ui::buttons::{filled_circle_button, floating_button, gradient};
use crate::ui::clips::{Clips, LiveTake, TimeAxis, grid_ticks, song_end_beats};
use crate::ui::ctrl_menu::Touch;
use crate::ui::drum_grid::edit::{MARK_GAP, grid_lines};
use crate::ui::focus;
use crate::ui::keyboard_settings::{
    KeyboardMode, PANEL_H, keys_rect, knob_rects, panel_target, panel_tick, piano_rect, strip_rect,
    wheel_rects,
};
use crate::ui::loop_band::{BandRow, LoopBand};
use crate::ui::mini_mixer;
use crate::ui::panel_resize::{self, PanelGrab, Sizes, Zone};
use crate::ui::piano_roll::notes::{GridSize, Snap};
use crate::ui::popup::PopupItem;
use crate::ui::preview::ClipKey;
use crate::ui::region::{self, TimeRange};
use crate::ui::sample_row;
use crate::ui::scroller::{self, Axis, Scroller, X, Y, Zones};
use crate::ui::tempo::transport_bpm_text;
use crate::ui::timeline::{self, KnobGesture, PlayheadKnob, RULER_H, RangeRuler, RangeSelect};
use crate::ui::track_menu::{TrackOp, track_menu};
use crate::ui::transport_extras::{self, Load, RamReadout, SystemMemory};
use crate::ui::views::{AppCtx, MenuTab, Nav, Overlay, View};
use crate::ui::widgets;
use crate::ui::{UiCtx, chord_editor, chord_keyboard, gesture, keyboard, popup, sheet, wheels};

pub(crate) mod deck;

/// The gap between the row an opening editor pushes up and its edge, in U.
const LIFT_GAP: f32 = 0.15;

// Sizes in U unless noted.
/// The transport bar's height, in U: the bottom panel's button bar, above the keyboard settings strip.
pub(crate) const TRANSPORT_H: f32 = 1.75;
/// The collapsed header column's width, in U (Tag 4: 2 U, room for the mute switch under the symbol).
const HEADER_W: f32 = mini_mixer::CELL_W;
/// The expanded header column's per-frame law c ← c + 0.4·(t − c), snapping to t within 0.05 (the drum mixer column's law).
/// Its width is [`mini_mixer::OPEN_W`].
const COLUMN_RATE: f32 = 0.4;
const COLUMN_SNAP: f32 = 0.05;
const ROW_H: f32 = 2.0;
/// The rows' zoom range, in U (zoom y in [0.24/U, 0.5/U] rows a pixel).
const ROW_RANGE: [f32; 2] = [2.0, 100.0 / 24.0];
/// One beat of the grid at zoom 0 (the reference of [`MainScreen::zoom`]).
const BEAT_W: f32 = 1.2;
/// The rows' scrollbar: its thickness and the band across it that takes a drag. A thin bar on the track area's right
/// edge, as the browser's, grabbable within half a U.
const BAR_W: f32 = 0.15;
const BAR_HIT: f32 = 0.5;
/// The floating panel buttons' column on the screen's right edge: the logo, the rack tab and the `↖` sit 2.1 U in from
/// it. The moved graph tab keeps clear of it (#114).
pub(crate) const CORNER_W: f32 = 2.1;
/// The gap that the chrome a drag moves (the rack tab, the graph tab, the close ribbon) keeps from the fixed controls
/// along its way, in U (#114).
pub(crate) const CLEAR_U: f32 = 0.25;
/// The add-channel `+`: the disc diameter, and the length of each bar of the plus inside it, tip to tip.
const ADD_D: f32 = 2.0;
const PLUS_LEN: f32 = 1.12;
/// The gap between the last row and the `+`.
const ADD_GAP: f32 = 0.75;
/// Room for the `+` below the last row: the gap, the circle, and the gap again below it.
const ADD_ROOM: f32 = 2.0 * ADD_GAP + ADD_D;
/// One slot of the wide transport bar, b.
const SLOT_W: f32 = 1.75;
/// The narrow transport bar's height in U, and what its open drawer adds.
pub(crate) const NARROW_H: f32 = 2.4;
pub(crate) const DRAWER_H: f32 = 2.4;
/// The drawer's way takes this many seconds; under `Animation` reduced it is there at once ([`crate::ui::anim::step`]).
const DRAWER_S: f32 = 0.2;
const DRAWER_KEEP: f32 = 0.66;
/// How far over and under the narrow bar's upper edge its grip takes a finger, in U.
const GRIP_OVER: f32 = 0.4;
const GRIP_UNDER: f32 = 0.45;
/// The CONTROL button's slot in the centre group.
const CTRL_SLOT: f32 = 4.0;
/// The scale name and a disabled icon: `text` at these alphas.
const SCALE_ALPHA: f32 = 0.6;
const DISABLED_ALPHA: f32 = 0.25;
/// A hovered transport button's colours, × this.
const HOVER_GAIN: f32 = 1.25;
/// A captioned button's icon (or tempo) and caption move up together by this, in U, so the pair is centred in its row:
/// from the icon art's top (about its centre − 0.3 U) to the 6 pt caption's bottom (about 0.13 U under the bottom
/// third's centre) is centred on the slot's centre.
const CAPTION_LIFT: f32 = 0.2;
/// The shadow over the content above the keyboard panel: its height in U, and its alpha at the panel (×255).
const SHADOW_H: f32 = 0.3;
const SHADOW_ALPHA: u8 = 26;
/// The armed multitrack channel's dot in its header: its radius, and its centre's offset from the header's top-left
/// corner on both axes.
const ARMED_DOT_R: f32 = 0.1;
const ARMED_DOT_AT: f32 = 0.3;

/// One track row of the playlist: a channel's track (lane). Built every frame, so it copies no name.
#[derive(Clone, Copy)]
pub struct TrackRow {
    pub channel: usize,
    /// The lane in the channel; 0 is the primary track.
    pub lane: usize,
    pub icon: IconId,
    /// Channel hue, see [`channel_color`].
    pub hue: f32,
    /// A primary track of an Audio Record channel whose rack arm button is on (CHHD@1060): with multitrack recording
    /// on, its header shows the armed dot.
    pub armed: bool,
    /// A hidden track (`Hide track`), shown by Settings `Show hidden tracks`: drawn dimmed.
    pub hidden: bool,
    /// A collapsed track (`Collapse`, #83): a thin row.
    pub collapsed: bool,
    /// The row's place in a track group (Tag 15), and the group's colour (its bus' hue).
    pub group: GroupRole,
    pub group_hue: f32,
}

/// What a row is in a track group ([`crate::song::TrackGroup`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroupRole {
    None,
    /// The group's header row, its bus channel's: `members` channels follow it unless it is `folded`.
    Header {
        folded: bool,
        members: usize,
    },
    /// A member's row, under the group's bracket; `last` ends the bracket.
    Member {
        last: bool,
    },
}

/// A collapsed track's row height, as a share of a full row's (#83): 5/8, 1.25 U at the default 2 U row, where the name
/// and the mini mute and `Solo` fit with room (#100).
pub const COLLAPSED_ROW: f32 = 0.625;

impl TrackRow {
    /// The row's height in full rows: [`COLLAPSED_ROW`] for a collapsed track.
    pub fn rows(&self) -> f32 {
        if self.collapsed { COLLAPSED_ROW } else { 1.0 }
    }
}

/// The playlist's rows, top to bottom: each channel's ([`Song::playlist`] order) primary track, then its sub-tracks
/// unless they are hidden (`Hide tracks`); a track `Hide track` hid only with `show_hidden` (Settings `Show hidden
/// tracks`), so a channel whose every track is hidden has no row. A primary header shows the channel kind's icon, a
/// sub-track's its own kind's.
pub fn track_rows(song: &Song, show_hidden: bool) -> Vec<TrackRow> {
    let mut rows = Vec::new();
    let playlist = song.playlist();
    for &channel in &playlist {
        let ch = &song.channels[channel];
        // A track group (Tag 15): the bus' row is the group's header, the members' rows stand under its bracket and
        // go while the group is folded.
        let (group, group_hue) = match song.group_of_bus(ch.id) {
            Some(g) => {
                let g = &song.groups[g];
                (
                    GroupRole::Header {
                        folded: g.folded,
                        members: g.members.len(),
                    },
                    ch.hue,
                )
            }
            None => match song.group_of_member(ch.id) {
                Some(g) => {
                    let g = &song.groups[g];
                    let last = (playlist.iter().rev())
                        .map(|&c| song.channels[c].id)
                        .find(|id| g.members.contains(id));
                    let hue = (song.channels.iter())
                        .find(|c| c.id == g.bus)
                        .map_or(ch.hue, |c| c.hue);
                    if g.folded {
                        continue;
                    }
                    (
                        GroupRole::Member {
                            last: last == Some(ch.id),
                        },
                        hue,
                    )
                }
                None => (GroupRole::None, ch.hue),
            },
        };
        let header = matches!(group, GroupRole::Header { .. });
        let shown = if ch.zipped || header {
            1
        } else {
            ch.lanes.len()
        };
        let lanes = ch.lanes.iter().enumerate().take(shown);
        for (lane, l) in lanes.filter(|(_, l)| show_hidden || !l.hidden) {
            rows.push(TrackRow {
                channel,
                lane,
                icon: if lane == 0 && ch.rack.frozen.is_some() {
                    IconId::Freeze
                } else if lane == 0 {
                    kind_icon(ch.kind)
                } else {
                    lane_icon(l.kind)
                },
                hue: ch.hue,
                armed: lane == 0 && ch.kind == ChannelKind::AudioRecord && ch.file.record_armed,
                hidden: l.hidden,
                collapsed: l.collapsed,
                group,
                group_hue,
            });
        }
    }
    rows
}

/// The channels `tracks` has rows of, top to bottom, once each.
fn shown_channels(tracks: &[TrackRow]) -> Vec<usize> {
    let mut channels: Vec<usize> = tracks.iter().map(|t| t.channel).collect();
    channels.dedup();
    channels
}

/// The whole playlist order for `shown`, a new order of the channels with rows: a channel without one (every track
/// hidden) keeps its place.
fn whole_order(song: &Song, shown: &[usize]) -> Vec<usize> {
    let mut next = shown.iter().copied();
    (song.playlist().into_iter())
        .map(|c| match shown.contains(&c) {
            true => next.next().unwrap_or(c),
            false => c,
        })
        .collect()
}

/// One frame of a track header's drag: the finger puts channel `dragged`'s primary row's top `raw` full rows
/// (fractional) below the first row's top, in `order`, the channels as the rows show them (channel `c` is `rows[c]` full
/// rows tall: a collapsed track's row counts its own height, #100). The target is `raw` clamped to [0, last] (the rows'
/// height less the dragged channel's); the channel there swaps places with the dragged one. Returns where to draw the
/// dragged primary's top: `raw`, at 0.05 of the finger past either end (the rubber band). The channel that holds the
/// target is the one whose swap lands the dragged primary nearest the target, and strictly nearer than it is: a one-row
/// channel is the target row's own, and no swap undoes itself under a still finger.
fn drag_step(order: &mut [usize], rows: &[f32], dragged: usize, raw: f32) -> f32 {
    let last = rows.iter().sum::<f32>() - rows[dragged];
    let target = raw.clamp(0.0, last);
    let starts: Vec<f32> = (order.iter())
        .scan(0.0, |row, &c| Some(std::mem::replace(row, *row + rows[c])))
        .collect();
    if let Some(d) = order.iter().position(|&c| c == dragged) {
        // Where the dragged primary lands, swapped with the channel at place `x`.
        let lands = |x: usize| match x <= d {
            true => starts[x],
            false => starts[x] + rows[order[x]] - rows[dragged],
        };
        let miss = |x: usize| (lands(x) - target).abs();
        if let Some(x) = (0..order.len())
            .min_by(|&a, &b| miss(a).total_cmp(&miss(b)))
            .filter(|&x| miss(x) < miss(d))
        {
            order.swap(d, x);
        }
    }
    match raw {
        r if r < 0.0 => r * 0.05,
        r if r > last => last + (r - last) * 0.05,
        r => r,
    }
}

/// A sub-track header's icon: automation takes the master's (whose primary is its Level automation track).
fn lane_icon(kind: LaneKind) -> IconId {
    match kind {
        LaneKind::Notes => IconId::Piano,
        LaneKind::Drums => IconId::StepSeq,
        LaneKind::Audio => IconId::AudioClip,
        LaneKind::Automation => IconId::Browser,
    }
}

/// The icon in a channel's primary track header and mixer strip.
pub fn kind_icon(kind: ChannelKind) -> IconId {
    match kind {
        ChannelKind::Master => IconId::Browser,
        ChannelKind::Drums => IconId::StepSeq,
        ChannelKind::Instrument | ChannelKind::Rack | ChannelKind::Synth(_) => IconId::Piano,
        ChannelKind::AudioClip => IconId::AudioClip,
        ChannelKind::AudioRecord => IconId::AudioRecord,
        ChannelKind::EffectTrack => IconId::Routing,
    }
}

/// Vertical extents of the four bands, in points from the top of the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bands {
    pub ruler: Rangef,
    pub tracks: Rangef,
    pub transport: Rangef,
    pub keyboard: Rangef,
}

/// Splits a screen `screen_h` points tall into the four bands for a UI unit of `u` points and a keyboard panel (the
/// transport bar of `rows` rows over the keys) `panel_h` points tall, at the screen's bottom (the panel's height is its
/// preferred height, animated).
pub fn band_layout(screen_h: f32, u: f32, panel_h: f32, bar_u: f32) -> Bands {
    let bar = u * bar_u;
    let transport = Rangef::new(screen_h - panel_h, screen_h - panel_h + bar);
    let keyboard = Rangef::new(transport.max, screen_h);
    let ruler = Rangef::new(0.0, u * RULER_H);
    Bands {
        ruler,
        tracks: Rangef::new(ruler.max, transport.min.max(ruler.max)),
        transport,
        keyboard,
    }
}

/// What the user did on the playlist screen this frame. Play / Stop shows in [`MainScreen::playing`].
#[derive(Default)]
pub struct ScreenActions {
    /// The channel kind or plugin picked in the add-channel popup.
    pub add: Option<AddChannelPick>,
    /// The channel whose track header was clicked.
    pub header: Option<usize>,
    /// The track menu's pick, for track `.1` of channel `.0` (`Insert Channel` shows the add-channel popup instead,
    /// see [`Self::insert`]).
    pub track: Option<(usize, usize, TrackOp)>,
    /// `Insert Channel`'s pick: the channel kind or plugin, to go in at the index.
    pub insert: Option<(usize, AddChannelPick)>,
    /// A held track header's drag dropped: the channels' new playlist order, their indices top to bottom
    /// ([`Song::set_playlist`]). The rows show the drag live meanwhile.
    pub reorder: Option<Vec<usize>>,
    /// The channel (index) whose drag `reorder` ends: it joins or leaves the track group it was dropped in or out of.
    pub reorder_moved: Option<usize>,
    /// A dragged track released on a group header after [`JOIN_S`]: (the track's channel, the group's bus channel).
    pub group_join: Option<(usize, usize)>,
    /// A group header's fold arrow was tapped: the bus channel's index.
    pub group_fold: Option<(usize, bool)>,
    /// The keyboard keys held, and those tapped (pressed and lifted) within this frame, which sound for a short gate.
    pub keys: keyboard::Played,
    /// REWIND was clicked.
    pub rewind: bool,
    /// A transport button, the logo corner, the rack tab, a track header (its rack) or a clip's `Edit` (its
    /// editor).
    pub nav: Option<Nav>,
    /// `Undo` or `Redo` was clicked.
    pub step: Option<Step>,
    /// EDITOR was tapped with no editor open: the current track's clip opens in its own.
    pub editor: bool,
    /// SOLO CLIP was clicked.
    pub preview: bool,
    /// The transport's navigator switch was clicked: the app flips Settings `Navigator bar`.
    pub toggle_navigator: bool,
    /// The transport's A button was tapped: the automation view flips.
    pub toggle_automation_view: bool,
    /// A stepper (◀ −1, ▶ +1) was tapped with the rack open: the rack moves its active module that many.
    pub rack_step: i32,
    /// The transport bar's GENERATE was clicked (the piano roll only, PR #87): open its `Generate` panel.
    pub generate: bool,
    /// The transport's clip editor button was clicked: the app flips Settings `clipEditorBelow`.
    pub toggle_clip_editor: bool,
    /// The transport's pen was tapped, or its popup's `Stepped` picked (an automation clip only): the app flips that mode.
    pub pen: Option<PenTap>,
    /// A ruler's tap this frame, in any view ([`AppCtx::set_playhead`]): the playhead's song tick.
    pub playhead: Option<u64>,
    /// A playhead knob's drag let go, the playlist's or an editor's ([`AppCtx::seek`]): seek to this song tick, playing
    /// or stopped.
    pub seek: Option<u64>,
    /// The sample row's action, for its clip ([`ScreenInput::sample_row`]).
    pub sample_row: Option<sample_row::RowAction>,
    /// The keyboard panel's new sizes, in points: a hand resize let go, or the tap toggle ([`panel_resize`]).
    pub panel_sizes: Option<Sizes>,
    /// The width of a white key the piano was just zoomed to, in U, for the settings.
    pub key_width: Option<f32>,
    /// The pitch and mod wheels' moves and press, for the current channel ([`wheels::wheels`]).
    pub wheels: wheels::Wheels,
    /// The chord keyboard's note-ons and note-offs, in order, for the current channel's live input.
    pub chord_notes: Vec<chord_keyboard::Note>,
    /// The chord editor's edit: strip `.0`'s chord is now `.1` (in the set in use, transposed to the key).
    pub chord_edit: Option<(usize, crate::song::chords::Chord)>,
}

/// Which of the automation editor's transport buttons was tapped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PenTap {
    /// The pen's tap: draw mode on or off.
    Draw,
    /// The pen popup's `Stepped`: stepped drawing on or off.
    Stepped,
}

/// What the playlist screen draws from, besides its own state.
#[derive(Clone, Copy)]
pub struct ScreenInput<'a> {
    /// The view shown: the Mixer button is lit in the mixer.
    pub view: View,
    /// The rows, from [`track_rows`]: `tracks[0]` is the master track.
    pub tracks: &'a [TrackRow],
    /// The channel the keyboard plays: its colour marks the root keys and fills the pressed ones, and the rack tab
    /// opens its rack.
    pub selected: usize,
    /// The keyboard's labels and the CPU / RAM readouts follow them.
    pub settings: &'a Settings,
    /// This frame's output snapshot, if the audio runs: it places the playhead while playing and fills the
    /// CPU bar.
    pub audio: Option<&'a OutputSnapshot>,
    /// The song's tempo, for the BPM button.
    pub bpm: f64,
    /// There is something to undo, and something to redo: `Undo` and `Redo` take taps.
    pub history: (bool, bool),
    /// The clip SOLO CLIP plays alone, while it is on: SOLO CLIP is lit, and the playlist dims every other clip.
    pub preview: Option<ClipKey>,
    /// The current track has a current clip: SOLO CLIP shows.
    pub can_preview: bool,
    /// The song scale's name, while it is not Chromatic ([`scale_name`]).
    pub scale_name: Option<&'a str>,
    /// The sample row's values while it replaces the keyboard ([`sample_row::current`]: the selected channel's main
    /// lane is audio and a clip is current).
    pub sample_row: Option<sample_row::Row<'a>>,
    /// The current channel's hex pads replace the keyboard ([`crate::ui::views::drum_editor::pads_channel`]: its first
    /// lane is a drum lane), in every view; the app draws them after the chrome.
    pub pads: bool,
    /// How touches play the keyboard.
    pub keyboard: keyboard::KeyInput,
    /// The keys are a piano (`Classic`, `Scale`, or an automation lane's piano), which may show a second row; false
    /// for the chord kinds, whose keyboard the piano stands in for in one row.
    pub piano: bool,
    /// An overlay lies over the pointer ([`crate::ui::views::covered`]): no resize grab or wheel zoom starts there.
    pub covered: bool,
    /// The current channel's MOD (CC 1) and PITCH values, which the wheels show.
    pub wheels: [f32; 2],
    /// The chord keyboard replaces the piano (kinds `Chords` and `Strum` on a notes channel), playing this.
    pub chords: Option<chord_keyboard::ChordInput<'a>>,
}

/// Where views and overlays go this frame: the bands of [`band_layout`] across the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Regions {
    pub screen: Rect,
    /// The head plate over the content ([`deck`]); no height in the classic layout.
    pub head: Rect,
    /// The content area, above the transport bar: the view and the rack share it.
    pub area: Rect,
    /// The view shown (the playlist's ruler and tracks, an editor or the mixer): the area left of the rack, at least
    /// 1 U wide, so it is resized, not covered, as the rack slides in ([`Self::with_rack`]).
    pub editor: Rect,
    /// The rack at its slide ([`crate::ui::rack::rack_rect`]): just past the area's right edge while closed.
    pub rack: Rect,
    pub transport: Rect,
    /// The navigator's plate in the housing, on the transport: everything else stands on it. No height while it is off.
    pub map: Rect,
    /// The MOD bar's plate under the rack ([`crate::ui::mod_bar`]). No height while it is off.
    pub mods: Rect,
    /// The editor or the mixer where it stands before the rack; no size where nothing does.
    pub front: Rect,
    /// The keys' area (the pads', the sample row's): the keyboard band, less the settings strip while that is open
    /// ([`Self::with_strip`]).
    pub keyboard: Rect,
    /// The keyboard settings strip, under the transport bar: 3 or 6.25 U tall while open, none when closed.
    pub strip: Rect,
    /// The CONTROL button, for anchoring its menu.
    pub ctrl: Rect,
}

impl Regions {
    /// The regions of `screen` with the keyboard panel at its default height, [`PANEL_H`] U, under a one-row bar.
    pub fn new(screen: Rect, m: &Metrics) -> Self {
        let c = panel_resize::collapsed(TRANSPORT_H, m);
        let h = panel_target(PANEL_H, screen.height(), c, m);
        Self::sized(screen, h, TRANSPORT_H, m)
    }

    /// The regions of `screen` with the keyboard panel `panel_h` points tall under a transport bar `bar_u` U tall
    /// ([`panel_target`], [`band_layout`]).
    pub fn sized(screen: Rect, panel_h: f32, bar_u: f32, m: &Metrics) -> Self {
        let bands = band_layout(screen.height(), m.u(1.0), panel_h, bar_u);
        let band = |y: Rangef| {
            Rect::from_x_y_ranges(
                screen.x_range(),
                screen.top() + y.min..=screen.top() + y.max,
            )
        };
        let transport = band(bands.transport);
        let keyboard = band(bands.keyboard);
        let area = band(Rangef::new(bands.ruler.min, bands.tracks.max));
        Self {
            screen,
            head: screen.with_max_y(screen.top()),
            area,
            editor: area,
            rack: crate::ui::rack::rack_rect(area, 0.0, crate::metrics::is_portrait(screen), m),
            transport,
            map: transport.with_max_y(transport.top()),
            mods: transport.with_max_y(transport.top()),
            front: Rect::NOTHING,
            keyboard,
            strip: strip_rect(transport, 0.0, m),
            ctrl: ctrl_rect(transport, m),
        }
    }

    /// The regions with the keyboard settings strip `strip_h` U tall (0: closed): it sits in the bottom panel under the
    /// transport bar and the keys start below it.
    pub fn with_strip(self, strip_h: f32, m: &Metrics) -> Self {
        let panel = Rect::from_min_max(self.transport.min, self.keyboard.max);
        let strip = strip_rect(self.transport, strip_h, m);
        Self {
            keyboard: keys_rect(panel, strip),
            strip,
            ..self
        }
    }

    /// The regions under a head plate `h` points tall.
    pub fn with_head(self, h: f32) -> Self {
        let top = (self.screen.top() + h).min(self.area.bottom());
        Self {
            head: self.screen.with_max_y(top),
            area: self.area.with_min_y(top),
            editor: self.editor.with_min_y(top),
            ..self
        }
    }

    /// The regions with the navigator's plate on the transport, where the room over it stays high enough for the view.
    pub fn with_map(self, m: &Metrics) -> Self {
        let y = m.round_px(self.area.bottom() - m.u(deck::MAP_U));
        if y - self.area.top() < m.u(crate::ui::navigator::MIN_AREA_U) {
            return self;
        }
        Self {
            map: self.area.with_min_y(y),
            area: self.area.with_max_y(y),
            editor: self.editor.with_max_y(y),
            ..self
        }
    }

    /// The regions with the MOD bar under the rack, where the room over it is enough for the rack.
    /// `under`: the share of it that is still behind the area's bottom edge.
    pub fn with_mods(self, m: &Metrics, under: f32) -> Self {
        let h = m.u(crate::ui::mod_bar::ROW);
        let y = m.round_px(self.area.bottom() - (1.0 - under) * h);
        if y - self.area.top() < m.u(6.0) {
            return self;
        }
        Self {
            mods: self.area.with_min_y(y).with_max_y(y + h),
            area: self.area.with_max_y(y),
            editor: self.editor.with_max_y(y),
            ..self
        }
    }

    /// The regions while the keyboard panel is hidden: the editor area reaches the bottom of the screen, and the
    /// transport bar and the keyboard lie below it, off screen (what is drawn there is clipped and takes no input).
    pub fn without_panel(self) -> Self {
        let down = Vec2::new(0.0, self.screen.bottom() - self.transport.top());
        Self {
            area: self.area.with_max_y(self.screen.bottom()),
            editor: self.editor.with_max_y(self.screen.bottom()),
            rack: self.rack.with_max_y(self.screen.bottom()),
            transport: self.transport.translate(down),
            keyboard: self.keyboard.translate(down),
            strip: self.strip.translate(down),
            ctrl: self.ctrl.translate(down),
            ..self
        }
    }

    /// Any part of the rack is on the screen.
    pub fn rack_shows(&self) -> bool {
        self.rack.left() < self.area.right() && self.rack.top() < self.area.bottom()
    }

    /// The share of the area the half open rack covers. In the housing it stands as high as every editor, one module
    /// under its head ([`crate::ui::split::ONE_U`]), with the keys open too, so that nothing jumps from one to the other.
    pub fn rack_half(&self, m: &Metrics) -> f32 {
        if self.head.height() <= 0.0 {
            return crate::ui::rack::half_place(self.area, m);
        }
        let home = m.u(crate::ui::split::ONE_U);
        let rest = self.area.height() - home;
        match rest >= m.u(crate::ui::split::PLAYLIST_MIN_U) {
            true => home / self.area.height().max(1.0),
            false => 1.0,
        }
    }

    /// The regions with the rack slid in by `open` (0 closed … 1 open): the view's width is max(rack left − area left,
    /// 1 U), so the rack only overlaps it below 1 U. In a portrait window the view is what is over the rack's sheet, no lower
    /// than over the half open one: on its way up to the full height the sheet covers a view that stays as it is.
    pub fn with_rack(self, open: f32, m: &Metrics) -> Self {
        let portrait = crate::metrics::is_portrait(self.screen);
        let half = self.rack_half(m);
        let rack = crate::ui::rack::rack_rect_over(self.area, open, portrait, half, m);
        // In the housing it comes from below on a phone on its side too, in its place at the right (owner: everything comes
        // and goes one way). The view gives way once it stands: until then it goes on under it.
        if !portrait && self.head.height() > 0.0 {
            let place = crate::ui::rack::side_rect(self.area, m);
            // Closed it is all under the edge, to the last pixel.
            let down = match open <= 0.0 {
                true => self.area.bottom() - place.top(),
                false => m.round_px((1.0 - open) * place.height()),
            };
            let right = match open >= 1.0 {
                true => place.left().max(self.area.left() + m.u(1.0)),
                false => self.area.right(),
            };
            return Self {
                editor: self.area.with_max_x(right),
                rack: place.translate(Vec2::new(0.0, down)),
                ..self
            };
        }
        if portrait && open < 1.0 {
            let bottom = self.area.bottom() - open.min(half) * self.area.height();
            // The view goes on behind the round corners of the housing.
            let bottom = match self.head.height() > 0.0 {
                true => (bottom + m.u(0.5)).min(self.area.bottom()),
                false => bottom,
            };
            return Self {
                editor: self.area.with_max_y(bottom),
                rack,
                ..self
            };
        }
        let right = if portrait {
            self.area.left()
        } else {
            rack.left()
        };
        let right = right.max(self.area.left() + m.u(1.0));
        Self {
            editor: self.area.with_max_x(right),
            rack,
            ..self
        }
    }
}

/// Transient state of the playlist screen.
#[derive(Default)]
pub struct MainScreen {
    /// Toggled by the play button; the app sends `Play` / `Stop` when it changes.
    pub playing: bool,
    /// The keyboard panel's height in points as last drawn, on its way to the preferred height ([`Self::panel_h`]);
    /// `None` before the first frame.
    pub(crate) panel: Option<f32>,
    /// The panel is still on its way to its height this frame: an editor in its place fits its content afresh meanwhile.
    pub(crate) panel_moving: bool,
    /// The transport bar's height in U as last laid out ([`bar_height`]), its drawer closed; 0 before the first frame,
    /// which counts as [`TRANSPORT_H`].
    pub(crate) bar_u: f32,
    /// The narrow bar's drawer, the row of its other buttons: how far it is open (0…1), and its target.
    pub(crate) drawer: (f32, f32),
    /// The app's fixed housing ([`deck`]): the head plate over the views and a bar with nothing to fold out; `foot`: what
    /// stands under that bar now, in U.
    pub(crate) housed: bool,
    pub(crate) foot: f32,
    /// What the Auto grid comes to at the playlist's zoom, in ticks, for the Snap key on the head plate.
    auto_grid: f64,
    /// A pull on the bar that opened or closed the drawer: how much of its travel is left before it resizes the keys.
    pull: Option<f32>,
    /// The hand resize, tap toggle and scroll zone over the bar and the strip, with the keys' fling.
    pub(crate) grab: PanelGrab,
    /// Where the grab may start: the last drawn bar and strip (none while the panel is hidden).
    zone: Option<Zone>,
    /// This frame's grab, before the layout ([`Self::grab`]): its scroll and zoom move the keys.
    grabbed: panel_resize::Grabbed,
    /// The piano's scroll and zoom, which the scroll zone moves; both rows share it.
    pub(crate) keys_view: keyboard::KeyView,
    /// Initial centering waits until the piano has a visible viewport.
    keys_initialized: bool,
    /// The keyboard panel's height when open while it slides open or shut.
    rigid: Option<f32>,
    /// Each channel's last piano view, by channel id, and the channel whose view `keys_view` is ([`Self::keys_for`]).
    keys_views: std::collections::HashMap<i32, keyboard::KeyView>,
    keys_owner: Option<i32>,
    /// The chord keyboard's fingers, voices and highlights.
    pub(crate) chords: chord_keyboard::ChordKeyboard,
    /// PITCH's last move left it off 0.5: a frame without the wheels springs it back ([`Self::pitch_back`]).
    pitch_bent: bool,
    /// REC: toggled by its button; the app disarms it at any stop.
    pub armed: bool,
    /// The play-start point, a song tick: where Play last started or the last seek went; REV goes back to it.
    pub play_start: u64,
    /// The takes being recorded, which the playlist draws as live bars; the app sets them every frame.
    pub takes: Vec<LiveTake>,
    /// The add-channel popup is open; it is centred on the `+`.
    pub(crate) add_channel_open: bool,
    /// The track menu is open for track `.1` of channel `.0`, centred on the point.
    pub(crate) track_menu: Option<(usize, usize, Pos2)>,
    /// `Insert Channel`'s add-channel popup is open: the index the pick goes in at, and the popup's centre.
    pub(crate) insert: Option<(usize, Pos2)>,
    /// How far the track rows are scrolled up, in points (0 = the master row is at the top).
    pub(crate) scroll_y: f32,
    /// How far the timeline is scrolled: the beat at the grid's left edge.
    pub(crate) scroll_x: f64,
    /// How many beats the playlist's grid shows and how far its view can go right (beats), as the last frame drew it: the
    /// transport's steppers jump by the first, up to the second.
    view_span: (f64, f64),
    /// The track rows' area in the last frame, which the navigator's rectangle stands for.
    track_area: Option<Rect>,
    /// Horizontal zoom: a beat is [`BEAT_W`] times two to this power.
    pub(crate) zoom: f32,
    /// Vertical zoom: a track row's height in U ([`ROW_RANGE`]). `None` until the first frame of a song, which takes
    /// the song's stored view (HEAD@296 zoom y) through the same clamp.
    pub(crate) row_u: Option<f32>,
    /// The scroll and zoom controller.
    scroller: Scroller,
    /// The selected clip and the gesture on it.
    pub clips: Clips,
    /// The time range on the ruler, in song ticks.
    pub(crate) region: RangeSelect,
    /// The loop band's touch.
    band: LoopBand,
    /// The touch on the row of the song's parts.
    pub(crate) parts: crate::ui::sections::PartsRow,
    knob: PlayheadKnob,
    ram: RamReadout,
    /// When the frames of the last second were drawn, for the readout beside the CPU's.
    drawn: std::collections::VecDeque<f64>,
    /// The shared performance data's smoothed load, for the `CPU` meter; the app sets it every frame.
    pub meter: Load,
    /// The CPU/RAM readout was tapped: the app opens PROJECT scrolled to the Performance block, once.
    pub performance_tap: bool,
    /// The keyboard panel (transport bar and keyboard) is hidden: the transport's ↘ hid it, and the `↖` shows it
    /// again ([`Self::show_keyboard_button`]).
    pub panel_hidden: bool,
    /// The clip editor is drawn in the keys' area this frame (`clipEditorBelow`; the app sets it before the chrome):
    /// the panel then draws only its transport bar, with no keys, pads, chords or wheels over the editor, and lets the
    /// notes and the wheels go like a hidden panel does.
    pub editor_below: bool,
    /// `clipEditorBelow` was on (and the view not the mixer) as the last frame was laid out: turning it off closes the
    /// editor that showed below, whatever the panel's state (the app sets it).
    pub below_wanted: bool,
    /// The open editor had the phone on its side as the last frame was laid out (the app sets it).
    pub was_side: bool,
    /// While an automation clip is open: its draw mode and its stepped style (the app sets it every frame), for the
    /// transport's pen; `None` otherwise, which hides it.
    pub pen: Option<(bool, bool)>,
    /// The pen's popup is open (a long press on the pen), centred here.
    pen_menu: Option<Pos2>,
    /// The keyboard settings strip was open as the last frame was laid out (`app/panel.rs`).
    pub(crate) strip_open: bool,
    /// The last touch on the master's keys, which play nothing, in egui time: its notice shows for 2 s.
    notice_at: Option<f64>,
    /// The header column's expansion c (0: 2 U, 1: 8.25 U at the default rows) and its target, which a tap on the current track's header
    /// toggles.
    pub(crate) column: (f32, f32),
    /// The playlist is zoomed far out, and the heads narrowed themselves for it ([`Self::fold_far_out`]).
    far_out: (bool, bool),
    /// A header press is held past its long press: the touch is the header's, and the scroller's no more. (Undecided,
    /// it is the scroller's too: their calm zones are the same 0.5 U up or down.)
    header_busy: bool,
    /// The hold on a header, until its release.
    hold: Option<HeaderHold>,
    /// The ruler's Snap button: what the playhead knob's drop and the ruler's taps and range snap to.
    pub(crate) snap: Snap,
    /// The snap-mode list is open.
    snap_menu: bool,
    /// The list of places to go to is open (a tap on the position).
    places: bool,
    /// The loop there was last, for LOOP to bring back.
    last_loop: Option<(u32, u32)>,
    /// A mini-mixer control's touch (its channel and param), for the app's recent control; the app takes it.
    pub touch: Option<(usize, Touch)>,
    /// Each channel's active automation target (by channel id): what its header scrubber shows and the clips' overlay draws.
    /// It follows the control the user touched last ([`crate::app`]'s recent control) and the scrubber's drag.
    pub(crate) active: Vec<(i32, crate::song::AutomationTarget)>,
    /// The channels (by id) whose active automation shows over their clips.
    pub(crate) overlay: Vec<i32>,
    /// REC's mode for the automation it records ([`RecMode`]). REC held opens the list that sets it.
    pub(crate) rec_mode: RecMode,
    /// The automation view (the transport's A) is on: automation lanes of the selected channel show, their clips dark with
    /// the parameter in the name; a tap on a note clip opens its editor in automation mode.
    pub(crate) a_view: bool,
    /// REC's mode list is open.
    rec_menu: bool,
    /// REC was held: the app opens CAPTURE.
    pub(crate) capture_asked: bool,
    /// The plate AUTO held opens is there ([`deck`]).
    pub(crate) auto_plate: bool,
    /// The time (UI seconds) the list closes at after a pick: it stays a moment, the pick lit, so it is seen.
    rec_close_at: Option<f64>,
    /// REC's hold already opened the list in this press.
    rec_held: bool,
    /// The playlist / clip-editor split: the app lays an open clip editor out under the playlist by it.
    pub(crate) split: crate::ui::split::Split,
    /// A clip editor opens on half the view ([`crate::ui::split::OPEN_SPLIT`]) instead of the whole of it. The app sets it.
    pub(crate) half_open: bool,
    /// The height of the view the split was last laid out in, and whether a finger holds the rim of what stands in it.
    pub(crate) view_h: f32,
    pub(crate) rimmed: bool,
    /// The channel whose drum editor is open, and whether it still has the height that fits its rows: until a hand
    /// gives it another. The next opening fits it again (owner, 25.12.).
    pub(crate) fitted: Option<(View, bool)>,
    /// An editor is opening under the song and pushes the current track up with its edge: the track area's height the
    /// frame before, 0 at first ([`Self::lift`]). Over once it stands, or with the next touch.
    pub(crate) lifting: Option<f32>,
    /// Where the rack's upper edge was in the last frame.
    #[cfg(test)]
    pub(crate) rack_top: f32,
    /// The view the shown one was opened over ([`crate::ui::views::Navigation::under`]; the app sets it).
    pub(crate) under: Option<View>,
    /// Where the editor or the mixer stood before the rack in the last frame.
    pub(crate) front: Option<Rect>,
    /// The panel's height a hand resize asks for, in points: the panel itself is held a little at the one that fits
    /// ([`crate::ui::split::magnet`]).
    pulled: Option<f32>,
    /// The last resize was let go at the height that fits.
    pub(crate) held: bool,
    /// The drum editor's rows stand beside its block ([`crate::ui::views::drum_editor::beside`]) this frame.
    pub(crate) beside: bool,
}

/// How REC writes automation, as in Logic Pro: each mode overwrites only the range of the curve it writes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum RecMode {
    /// Writes only while the control is touched; let go, the parameter follows the curve that was there again.
    #[default]
    Touch,
    /// From the first touch on it keeps writing the control's last value until the take stops.
    Latch,
    /// Overwrites everything the playhead passes, from the take's start, touched or not.
    Write,
}

impl RecMode {
    const ALL: [Self; 3] = [Self::Touch, Self::Latch, Self::Write];

    fn name(self) -> &'static str {
        match self {
            Self::Touch => "Touch",
            Self::Latch => "Latch",
            Self::Write => "Write",
        }
    }

    fn hint(self) -> &'static str {
        match self {
            Self::Touch => "writes only while you touch it",
            Self::Latch => "keeps the last value after you let go",
            Self::Write => "overwrites all that the playhead passes",
        }
    }

    /// [`Self::hint`] under a key.
    fn short(self) -> &'static str {
        match self {
            Self::Touch => "while touched",
            Self::Latch => "keeps the last",
            Self::Write => "over everything",
        }
    }
}

/// A track header held past its 300 ms.
#[derive(Clone, Debug)]
struct HeaderHold {
    /// The track row it went down on and its top then in full rows ([`MainScreen::placed`]), the touch-down point and
    /// the scroll then.
    row: usize,
    start: f32,
    origin: Pos2,
    scroll: f32,
    /// It moved off the calm zone vertically after the hold: a reorder.
    dragging: bool,
    /// While it drags: the channels in the order the rows show ([`drag_step`]), and where the dragged primary's top
    /// shows, in full rows.
    live: Option<(Vec<usize>, f32)>,
    /// Where on its row the finger went down, in full rows from the row's top.
    grab: f32,
    /// While it drags: the group header (a channel index) the finger rests on and since when (seconds). Released after
    /// [`JOIN_S`] there, the track joins that group.
    join: Option<(usize, f64)>,
}

/// How long a dragged track must rest on a group header before its release joins the group (seconds).
pub const JOIN_S: f64 = 1.0;

impl MainScreen {
    /// REC's mode list: a rounded card over the transport bar, above REC, with a line on each mode. It is an area of
    /// its own, above the playlist, so its taps reach it and not the clips under it.
    fn rec_menu(&mut self, ui: &mut egui::Ui, cx: &UiCtx, rec: Rect) {
        let (m, c) = (cx.m, &cx.theme.colors);
        let row = m.u(1.6);
        let n = RecMode::ALL.len() as f32;
        let card = Rect::from_min_size(
            pos2(rec.center().x - m.u(4.5), rec.top() - n * row - m.u(0.8)),
            vec2(m.u(9.0), n * row),
        );
        let mut picked = None;
        egui::Area::new(Id::new("rec_menu"))
            .order(egui::Order::Tooltip)
            .fixed_pos(card.min)
            .show(ui.ctx(), |ui| {
                ui.set_min_size(card.size());
                let p = ui.painter();
                p.rect_filled(card.expand(m.u(0.3)), m.u(0.6), c.menu_fill.to_color32());
                for (i, mode) in RecMode::ALL.into_iter().enumerate() {
                    let line = Rect::from_min_size(
                        pos2(card.left(), card.top() + i as f32 * row),
                        vec2(card.width(), row),
                    );
                    let on = self.rec_mode == mode;
                    if on {
                        p.rect_filled(line, m.u(0.4), c.control_fill.to_color32());
                    }
                    let text = c.text.to_color32();
                    let ink = if on {
                        Color32::from_rgb(168, 208, 112)
                    } else {
                        text
                    };
                    let at = pos2(line.left() + m.u(0.5), line.center().y);
                    p.text(
                        at - vec2(0.0, m.u(0.3)),
                        Align2::LEFT_CENTER,
                        mode.name(),
                        m.font_id(FontSize::Pt12),
                        ink,
                    );
                    p.text(
                        at + vec2(0.0, m.u(0.4)),
                        Align2::LEFT_CENTER,
                        mode.hint(),
                        m.font_id(FontSize::Pt8),
                        text.gamma_multiply(0.6),
                    );
                    if ui
                        .interact(line, Id::new(("rec_mode", i)), Sense::click())
                        .clicked()
                    {
                        picked = Some(mode);
                    }
                }
            });
        let now = ui.input(|i| i.time);
        if let Some(mode) = picked {
            self.rec_mode = mode;
            crate::haptics::step(ui.ctx(), true);
            self.rec_close_at = Some(now + 0.8);
        }
        if let Some(at) = self.rec_close_at {
            if now >= at {
                (self.rec_close_at, self.rec_menu) = (None, false);
            } else {
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_millis(100));
            }
        } else if ui.input(|i| i.pointer.any_pressed())
            && ui
                .input(|i| i.pointer.interact_pos())
                .is_some_and(|at| !card.contains(at))
            && !self.rec_held
        {
            self.rec_menu = false;
        }
    }

    /// `channel`'s active automation target, if it has one.
    pub(crate) fn active_target(&self, channel: i32) -> Option<crate::song::AutomationTarget> {
        (self.active.iter().find(|a| a.0 == channel)).map(|a| a.1)
    }

    /// Makes `target` the active one of `channel`.
    pub(crate) fn set_active_target(
        &mut self,
        channel: i32,
        target: crate::song::AutomationTarget,
    ) {
        match self.active.iter_mut().find(|a| a.0 == channel) {
            Some(a) => a.1 = target,
            None => self.active.push((channel, target)),
        }
    }

    /// The frames drawn in the last second, this one with them.
    pub(crate) fn frames(&mut self, ctx: &egui::Context) -> usize {
        let now = ctx.input(|i| i.time);
        if self.drawn.back() != Some(&now) {
            self.drawn.push_back(now);
        }
        while self.drawn.front().is_some_and(|t| *t < now - 1.0) {
            self.drawn.pop_front();
        }
        self.drawn.len()
    }

    /// The transport `RAM` readout's last value (`NNN MB`; `--` where the platform does not report it; empty before the
    /// first read).
    pub fn ram_text(&self) -> &str {
        self.ram.text()
    }

    /// The machine's memory at the readout's last read, where the platform reports it.
    pub fn system_memory(&self) -> Option<SystemMemory> {
        self.ram.system()
    }

    /// The playlist view in `app.regions.editor`: the time ruler, the track rows with their clips, the `+` with
    /// its popup and the playhead. The track headers' gestures are [`Self::header_gestures`]; the clips are edited
    /// in place (see [`Clips`]), and a clip's `Edit` opens its editor.
    pub fn playlist(
        &mut self,
        ui: &mut egui::Ui,
        app: &mut AppCtx,
        input: ScreenInput,
        actions: &mut ScreenActions,
    ) {
        let cx = app.cx;
        let UiCtx { theme, m } = cx;
        let ScreenInput {
            tracks,
            audio,
            settings,
            ..
        } = input;
        let c = &theme.colors;
        let text = c.text.to_color32();
        let editor = app.regions.editor;
        self.snap.size = app.settings.grid_size;
        let rows_u = self.head_rows();
        let (ruler_area, track_area) =
            editor.split_top_bottom_at_y(editor.top() + rows_h(rows_u, m));
        self.track_area = Some(track_area);
        self.fold_far_out(ui);
        self.column.0 = column_step(self.column.0, self.column.1);
        if self.column.0 != self.column.1 {
            ui.ctx().request_repaint();
        }
        // The header column, then a t gap: the time ruler and the grid start after it.
        let column = track_area.with_max_x(track_area.left() + self.header_w(m));
        let grid = track_area.with_min_x(column.right() + m.t());
        let content = Self::content(app.song, tracks);
        if self.row_u.is_none() {
            let unit = zoom_unit(&app.song.file, m);
            let view = &mut app.song.file.playlist_view;
            self.restore_view(view, unit, track_area, content, m);
        }

        // Scrolling first: the rows, the clips and the `+` are placed from the new offsets. The view follows the
        // playhead while the song plays with Settings `Continuous scrolling during playback` on.
        self.lift(ui, app, tracks, track_area, m);
        let before = self.view();
        let playing = self.playing && settings.continuous_scroll;
        let lead = app.audio.playhead_lead();
        let follow = (audio.filter(|_| playing))
            .map(|s| s.transport_tick.saturating_add_signed(lead) as f64 / f64::from(PPQ));
        // The clip under the playhead of a playing song is lit.
        self.clips.live = follow_tick(audio, self.playing, lead);
        let scroll = self.scroll(
            ui,
            ruler_area,
            track_area,
            content,
            (follow, !app.covered),
            m,
        );
        let row_h = self.row_h(m);
        let axis = self.axis(grid.left(), m);
        // The head: the song's parts, the loop band and the time marks, from the grid's left edge on.
        let head = ruler_area.with_min_x(grid.left());
        let marks = head.with_min_y(head.bottom() - m.u(rows_u[2]));
        ui.painter()
            .rect_filled(ruler_area, 0.0, c.background.to_color32());
        match self.housed {
            true => timeline::slim_marks(ui.painter(), marks, axis, app.song.time_sig, &cx),
            false => timeline::song_marks(ui.painter(), marks, axis, app.song.time_sig, &cx),
        }
        let rows = visible_rows(scroll, track_area.height(), row_h, tracks.len());
        // A hold ends with its press, wherever that was.
        if ui.input(|i| !i.pointer.any_down() && !i.pointer.any_released()) {
            self.hold = None;
        }
        let placed = self.placed(tracks);
        let visible = |at: f32| at + 1.0 > rows.start as f32 && at < rows.end as f32;
        let top_of = |at: f32| track_area.top() - scroll + at * row_h;
        let shown: Vec<(TrackRow, f32)> = (placed.iter())
            .filter(|p| visible(p.1))
            .map(|&(i, at)| (tracks[i], top_of(at)))
            .collect();
        let track_painter = ui.painter_at(track_area);
        // The current track's row is lit, once there are two channels.
        let current = (app.song.channels.len() >= 2).then(|| self.clips.current_track(app));
        paint_track_rows(
            &track_painter,
            track_area,
            grid.left(),
            &shown,
            axis,
            (app.song.time_sig, row_h, current, self.snap.size),
            &cx,
        );
        // The loop goes down to the last row there is, not on through the empty room under it (owner).
        let last = (top_of(content.rows as f32).min(grid.bottom())).max(grid.top());
        self.paint_loop(ui, app, grid.with_max_y(last), axis);
        crate::ui::sections::tint(ui, grid, &shown, row_h, axis, &app.song.sections, &cx);
        // Headers sense clicks only, so a drag starting on one still scrolls once it leaves the calm zone. A header keeps
        // its track row's id wherever it shows, so a hold follows its track; the held one is sensed off screen too.
        let mut lanes = Vec::new();
        self.header_busy = false;
        for &(i, at) in &placed {
            let held = self.hold.as_ref().is_some_and(|h| h.row == i);
            if !visible(at) && !held {
                continue;
            }
            let TrackRow { channel, lane, .. } = tracks[i];
            let (top, h) = (top_of(at), row_h * tracks[i].rows());
            let row = Rect::from_x_y_ranges(track_area.x_range(), top..=top + h);
            let lane_rect = row.with_min_x(grid.left());
            // The whole head takes its gestures; its controls are drawn over it later, so they take their own touches.
            let header = row.intersect(column);
            let mut response = ui.interact(
                header.intersect(track_area),
                Id::new(("track_header", i)),
                Sense::click(),
            );
            let track = (i, channel, lane, at);
            self.header_gestures(ui, app, &mut response, track, scroll, tracks, actions);
            if !visible(at) {
                continue;
            }
            // Clips leave the 1-px gap under the row clear.
            lanes.push((
                channel,
                lane,
                lane_rect.with_max_y(lane_rect.bottom() - 1.0 / m.ppp()),
            ));
        }
        let (preview, takes) = (input.preview, &self.takes);
        self.clips.left_calm = self.scroller.left_calm();
        // The channels whose active automation shows over their clips.
        self.clips.overlays = (app.song.channels.iter().enumerate())
            .filter(|(_, ch)| self.overlay.contains(&ch.id))
            .filter_map(|(i, ch)| Some((i, self.active_target(ch.id)?)))
            .collect();
        let snap = self.snap;
        if let Some(nav) = self
            .clips
            .show(ui, app, grid, &lanes, axis, preview, takes, snap)
        {
            actions.nav = Some(nav);
        }
        group_previews(ui, app, tracks, &lanes, grid, axis);
        #[cfg(any(target_arch = "wasm32", test))]
        crate::app::live::playlist(
            ui,
            &cx,
            app.song,
            (grid, &lanes, axis),
            (app.covered, app.settings.show_hidden_tracks),
        );
        // Children get the touch first: a held header, a marquee (or the hold that starts one) takes it from the
        // scroller; a ruler press waiting for its long press leaves it the scroller's until a range starts.
        if self.header_busy
            || self.clips.busy(ui.input(|i| i.time))
            || crate::ui::file_drag::dragging(ui.ctx())
        {
            self.scroller.yield_touch();
        }
        let snap = self
            .snap
            .active(grid_ticks(axis, app.song.time_sig, m), app.song.time_sig);
        self.song_head(ui, app, head, axis, snap, actions);
        let ruler_at = self.region(ui, app, marks, axis, snap, actions);
        let song_len = (content.end + 1.0 / 128.0) * f64::from(PPQ);
        timeline::scroll_thumb(&ui.painter_at(marks), marks, axis, (0.0, song_len), &cx);
        if self.region.pending() {
            self.scroller.claim();
        } else if self.region.dragging() || self.band.busy() || self.parts.busy() {
            self.scroller.yield_touch();
        }
        // The rows' scrollbar, over the clips on the track area's right edge.
        let mut axes = self.axes(track_area, content, m);
        let was = axes;
        let bar = track_area.with_min_x(track_area.right() - m.u(BAR_W));
        let id = Id::new("track_scrollbar");
        scroller::scrollbar(ui, id, bar, m.u(BAR_HIT), &mut axes[Y], text);
        self.take(axes, was, m);
        // The transport's playhead, playing or stopped (a tap on the ruler sets it; tick 0 without an output), and its
        // line, which shows whatever the play state. While the knob is dragged the line and the disc follow the
        // finger: its beat clamped to [view-left beat, song end] and rounded to the Snap unit; the drop seeks there,
        // and the playhead stays on it until the output reports a tick in that beat, or for a quarter second
        // (`PlayheadKnob::line_x`).
        // The upper clamp is never under one bar (the time signature's), so that with no
        // clips the knob moves between bar 1 and bar 2 rather than locking to 0. Ruling: a song ending inside the
        // first bar keeps that bar too. Rendering and export keep the song's own end.
        let tick = audio.map(|s| s.transport_tick);
        let end = song_end_beats(app.song).max(f64::from(app.song.time_sig.bar_beats()));
        let end = end * f64::from(PPQ);
        let ruler_at = RangeRuler {
            playhead: tick.map(|t| t as f64),
            ..ruler_at
        };
        // Drawn at the smooth playhead (`AudioLink::playhead_lead`), never used for an edit.
        let drawn = tick.map_or(0, |t| t.saturating_add_signed(lead));
        let x = (self.knob).line_x(ui, m, &ruler_at, end, axis.x(drawn as f64));
        let playhead = Some(x).filter(|&x| grid.x_range().contains(x));
        // Over the clips and under their selection chrome (the slot they left), painted from the column's right edge:
        // the column covers only what lies left of it, so at beat 0 the line's left half shows in the t gap.
        let line_painter = ui.painter_at(track_area.with_min_x(column.right()));
        let trail = (ui.ctx()).animate_bool_with_time(Id::new("playhead_trail"), self.playing, 0.2);
        let mut line = Vec::new();
        // It ends with the last track (owner, 29.12.).
        let foot = tracks.iter().map(|t| t.rows()).sum::<f32>() * row_h - scroll;
        let ends = grid.with_max_y((grid.top() + foot.max(0.0)).min(grid.bottom()));
        if trail > 0.0 && grid.x_range().contains(x) {
            line.push(playhead_trail(ends, x, trail, &cx));
        }
        line.extend(timeline::playhead_line_shapes(ends, x, &cx));
        match self.clips.line_slot.take() {
            Some(slot) => line_painter.set(slot, line),
            None => line_painter.extend(line),
        }

        // The header column over it (the mini mixer at c = 1), the current channel's rows last.
        let col = mini_mixer::Column {
            left: column.left(),
            width: column.width(),
            open: self.column.0,
            current: self.clips.current_track(app),
            press: self.cell_press(ui, row_h * m.ppp() - 1.0),
            multitrack: settings.multitrack_recording,
            meters: audio
                .filter(|s| !s.stream_failed)
                .map(|s| &s.module_meters[..]),
        };
        let out = mini_mixer::show(ui, &cx, app.song, &shown, row_h, &col, column);
        // A hidden track's header dimmed, as its clips are ([`Clips::show`]).
        let veil = (c.background.to_color32()).gamma_multiply(crate::ui::clips::HIDDEN_VEIL);
        for &(t, top) in shown.iter().filter(|(t, _)| t.hidden) {
            let row = Rect::from_x_y_ranges(column.x_range(), top..=top + row_h * t.rows());
            ui.painter_at(track_area).rect_filled(row, 0.0, veil);
        }
        if !out.changes.is_empty() {
            app.channel_param_edited();
        }
        for (channel, target, value) in out.changes {
            app.audio.send(AudioCommand::SetParam {
                channel,
                instance_id: target.instance_id,
                index: target.param,
                value,
            });
        }
        self.touch = out.touch.or(self.touch);
        let auto = grid_ticks(axis, app.song.time_sig, m);
        self.auto_grid = auto;
        if self.housed {
            let tick = app.snapshot.map_or(0, |s| s.transport_tick);
            let (beat, bar) = (
                tick / u64::from(PPQ),
                u64::from(app.song.time_sig.bar_beats()),
            );
            let step = tick % u64::from(PPQ) * 4 / u64::from(PPQ);
            let at = format!("{}.{}.{}", beat / bar + 1, beat % bar + 1, step + 1);
            let secs = tick as f64 / f64::from(PPQ) * 60.0 / app.song.tempo_bpm;
            let time = format!("{}:{:04.1}", (secs / 60.0) as u64, secs % 60.0);
            let looped = app.song.play_loop.is_some();
            let tap = self.row_names(ui, &cx, (ruler_area, column), (&at, &time), looped);
            self.head_field(ui, app, tap);
        } else {
            let add = self.ruler_corner(ui, &cx, ruler_area, column, auto);
            // While the popup is open its backdrop takes every click, so these are only ever clicks that open it.
            self.add_channel_open |= add.clicked();
        }
        self.clips.row.over_heads(ui, &cx);
        // An empty song (the master alone) also has a big `+` in the middle of the playlist.
        if tracks.len() <= 1 {
            let rows_bottom = top_of(content.rows as f32);
            let center = first_track_center(app.regions.screen, track_area, rows_bottom);
            let id = Id::new("add_first_track");
            let outer_clip = ui.clip_rect();
            ui.set_clip_rect(outer_clip.intersect(track_area));
            let big = filled_circle_button(ui, id, center, m.u(ADD_D), text);
            for bar in plus_bars(center, m) {
                ui.painter().rect_filled(bar, 0.0, c.menu_fill.to_color32());
            }
            ui.set_clip_rect(outer_clip);
            if big.clicked() {
                crate::haptics::fine(ui.ctx());
                self.add_channel_open = true;
            }
        }
        let screen = ui.max_rect();
        actions.add = self.add_channel_popup(ui.ctx(), &cx);
        actions.track = self.track_menu(
            ui.ctx(),
            app.song,
            (screen, app.regions.transport.top()),
            &cx,
        );
        actions.insert = self.insert_popup(ui.ctx(), &cx);

        // Before the knob, which covers it at beat 0 and takes the touches there while it shows. The grid size is an
        // app setting (#53): its menu's pick is saved with the settings.
        if !self.housed {
            self.snap_input(ui, ruler_area, &cx);
            app.settings.grid_size = self.snap.size;
        }
        // The playhead knob rides the live playhead on the time ruler's middle line (`timeline::PlayheadKnob`), fading
        // in while the playhead is on the grid and the drum editor's rule holds ([`timeline::knob_shown`]), out
        // otherwise. A tap plays; a drag shows and seeks to the snapped beat above.
        let knob = Id::new("playhead_knob");
        self.knob.armed = self.armed;
        self.knob.handle = true;
        let shown = playhead.is_some();
        match (self.knob).show(ui, knob, marks, x, shown, &cx) {
            // A tap plays; on a playing song it stops it, as one on the marks beside it.
            Some(KnobGesture::Tap) if self.playing => {
                app.set_playhead(app.snapshot.map_or(0, |s| s.transport_tick));
            }
            Some(KnobGesture::Tap) => self.playing = true,
            Some(KnobGesture::Drop(x)) => {
                actions.seek = Some(self.knob.drop_tick(ui, &ruler_at, end, x));
            }
            None => {}
        }
        // The keymap's editing actions, after the popups (the snap menu's too), which take Escape first
        // (`ui/edit_keys.rs`); paste and Add clip land on the snap mode's grid, as the insert menu does.
        let auto = grid_ticks(axis, app.song.time_sig, m);
        self.clips
            .keys(ui, app, self.snap.grid(auto, app.song.time_sig));
        // The navigator bar (Tag 4) over the playlist's bottom edge; in the housing it stands on the transport
        // ([`Self::map`]).
        self.view_span = self.span(app.song, m);
        if !self.housed
            && settings.navigator_bar
            && let Some(bar) = crate::ui::navigator::bar_rect(track_area, m)
        {
            self.navigate(ui, app, tracks, tick, bar);
        }
        // A file dragged over the playlist: where it would land.
        let rows: Vec<_> = (placed.iter())
            .map(|&(i, at)| {
                let t = tracks[i];
                (t.channel, t.lane, top_of(at), row_h * t.rows())
            })
            .collect();
        let unit = self.snap.grid(auto, app.song.time_sig);
        let area = (track_area, grid);
        crate::ui::file_drag::playlist(ui, &cx, app.song, area, (&rows, row_h), axis, unit);
        // A library file held over a track's header for a second makes that track current (the rack's Slicer takes the
        // drop), with a short vibration to say so.
        // Not while the rack is open: a file carried to the Slicer in it has no use for the headers behind the rack, and a
        // dwell there changed the channel under the drag.
        let rack_open = app.regions.rack_shows();
        if !rack_open
            && let Some((channel, lane)) =
                crate::ui::file_drag::header_dwell(ui, &cx, column, &rows)
            && (channel, lane) != self.clips.current_track(app)
        {
            self.make_current(app, channel, lane, actions);
        }
        self.keep_view(app, before);
    }

    /// What the playlist scrolls over in `song`: one with no clips counts one bar, so that it neither opens at the closest
    /// zoom nor stops scrolling. Any clip's end is its own.
    fn content(song: &Song, tracks: &[TrackRow]) -> Content {
        Content {
            rows: tracks.iter().map(TrackRow::rows).sum::<f32>().into(),
            end: Some(song_end_beats(song))
                .filter(|&e| e > 0.0)
                .unwrap_or(f64::from(song.time_sig.bar_beats())),
            d: song.time_sig.subdivision,
        }
    }

    /// The beats in view, and how far the time scrolls.
    fn span(&self, song: &Song, m: &Metrics) -> (f64, f64) {
        let beats = f64::from(self.grid_w(m) / self.axis(0.0, m).beat_w);
        (beats, 2.0 * Self::content(song, &[]).end - beats)
    }

    /// The width of the grid as the playlist was last laid out.
    fn grid_w(&self, m: &Metrics) -> f32 {
        (self.track_area.map_or(0.0, |a| a.width()) - self.header_w(m) - m.t()).max(1.0)
    }

    /// A view that moved from `before` goes into the song, saved with it (HEAD@296; no edit, nor an unsaved change).
    fn keep_view(&self, app: &mut AppCtx, before: (f64, f32, f32, Option<f32>)) {
        let m = app.cx.m;
        if before != self.view() {
            let (beat_w, row_h) = (self.axis(0.0, m).beat_w, self.row_h(m));
            let unit = zoom_unit(&app.song.file, m);
            app.song.file.playlist_view = [
                self.scroll_x,
                f64::from(self.scroll_y / row_h),
                f64::from(unit / beat_w),
                f64::from(unit / row_h),
            ];
        }
    }

    /// The navigator in the housing (Tag 4): a plate of its own on the transport, whatever stands over it. `BACK` and `NEXT`
    /// at its ends go one view width on, the zoom and the rows kept.
    pub fn map(&mut self, ui: &mut egui::Ui, app: &mut AppCtx, input: ScreenInput) {
        let plate = app.regions.map;
        if plate.height() <= 0.0 {
            return;
        }
        let before = self.view();
        let bar = crate::ui::navigator::plate(ui, &app.cx, plate);
        if let Some(by) = crate::ui::navigator::steps(ui, &app.cx, plate) {
            crate::haptics::strong(ui.ctx());
            let (beats, max) = self.span(app.song, app.cx.m);
            self.scroll_x = (self.scroll_x + f64::from(by) * beats).clamp(0.0, max.max(0.0));
            self.scroller = Scroller::default();
        }
        let tick = input.audio.map(|s| s.transport_tick);
        self.navigate(ui, app, input.tracks, tick, bar);
        self.keep_view(app, before);
    }

    /// The navigator `bar`: the whole project small, the view a rectangle in it, which a drag moves.
    fn navigate(
        &mut self,
        ui: &mut egui::Ui,
        app: &mut AppCtx,
        tracks: &[TrackRow],
        tick: Option<u64>,
        bar: Rect,
    ) {
        let m = app.cx.m;
        let Some(track_area) = self.track_area else {
            return;
        };
        let content = Self::content(app.song, tracks);
        let grid_w = self.grid_w(m);
        let (axis, row_h) = (self.axis(0.0, m), self.row_h(m));
        let view = crate::ui::navigator::View {
            beat: self.scroll_x,
            beats: f64::from(grid_w / axis.beat_w),
            row: f64::from(self.scroll_y / row_h),
            rows: f64::from(track_area.height() / row_h),
        };
        let at = (&*app.song, tracks, tick);
        let out = crate::ui::navigator::show(ui, &app.cx, bar, at, (view, content.end));
        // A second finger's move while one holds the bar zooms the time around the view's middle.
        let pinch = crate::ui::navigator::zoom_delta(ui);
        // The view must not jump when the fingers change: once a second finger has touched during a hold, the hold's
        // spot is ignored until every finger is up (the pointer then moves to the other finger and would re-centre).
        let two = ui.input(|i| i.multi_touch().is_some_and(|t| t.num_touches >= 2));
        let locked_id = Id::new("navigator_locked");
        let locked = ui.data_mut(|d| {
            let was = d.get_temp::<bool>(locked_id).unwrap_or(false);
            let now = out.held && (was || two);
            d.insert_temp(locked_id, now);
            now || two
        });
        if out.held && (pinch - 1.0).abs() > 1e-4 {
            let mut axes = self.axes(track_area, content, m);
            let was = axes;
            let middle = axes[X].pos + f64::from(grid_w) * axes[X].zoom / 2.0;
            axes[X].zoom = axes[X].clamp_zoom(axes[X].zoom / f64::from(pinch));
            axes[X].pos = middle - f64::from(grid_w) * axes[X].zoom / 2.0;
            axes[X] = axes[X].clamped();
            self.take(axes, was, m);
            self.scroller = Scroller::default();
        }
        if let Some((beat, row)) = out
            .target
            .filter(|_| !locked && (pinch - 1.0).abs() <= 1e-4)
        {
            self.scroller = Scroller::default();
            let max_x = (2.0 * content.end - view.beats).max(0.0);
            self.scroll_x = (beat - view.beats / 2.0).clamp(0.0, max_x);
            let max_y = (content.rows as f32 * row_h - track_area.height()).max(0.0);
            self.scroll_y = ((row - view.rows / 2.0) as f32 * row_h).clamp(0.0, max_y);
        }
    }

    /// One frame of the current header cell's press feedback: the cell's vertical scale. While a header is held past
    /// its 300 ms the knob law grows it (a ← 0.6·a), and let go it wobbles back ([`widgets::pulse`]); `h` is the cell's
    /// height in device pixels.
    fn cell_press(&self, ui: &egui::Ui, h: f32) -> f32 {
        widgets::pulse(ui, Id::new("header_cell"), self.hold.is_some(), h)
    }

    /// The head's left end, over the track heads: the Snap key with the grid's size beside it (closed: the key alone), and
    /// under them the key that adds a track. The Snap key's touches are [`Self::snap_input`]'s.
    fn ruler_corner(
        &mut self,
        ui: &mut egui::Ui,
        cx: &UiCtx,
        ruler: Rect,
        column: Rect,
        grid_ticks: f64,
    ) -> egui::Response {
        use widgets::gear;
        let m = cx.m;
        let corner = ruler.with_max_x(column.right());
        gear::plate(ui.painter(), cx, corner, 0.0);
        // Both keys come from the rail as a phone's rounded corner leaves it, so that they stay one over the other.
        let rail = corner_rail(corner, ui.ctx().content_rect(), m);
        let (snap, add) = corner_keys(rail, m);
        let painter = ui.painter_at(corner);
        gear::glass(&painter, cx, rail, m.u(0.24));
        // Folded, the key is as wide as the one under it; it makes room for the grid's size as the column opens.
        let short = (snap.left() + m.u(1.3)).min(snap.right());
        let key = snap.with_max_x(egui::lerp(snap.right()..=short, self.column.0));
        let light = cx.theme.colors.text.to_color32();
        let icon = match self.snap.on {
            true => {
                gear::raised(&painter, cx, key.shrink(m.u(0.05)), None);
                IconId::Snap
            }
            false => IconId::SnapOff,
        };
        let strength = if self.snap.on { 1.0 } else { 0.4 };
        // The magnet's ink lies a little left of its icon's middle.
        let at = key.translate(vec2(m.u(0.08), m.u(0.03)));
        draw_icon(&painter, at, icon, light.gamma_multiply(strength), 0.62, m);
        let room = snap.with_min_x(key.right()).shrink2(vec2(m.u(0.12), 0.0));
        if room.width() > m.u(0.8) {
            let mut painter = painter.clone();
            painter.multiply_opacity(self.column.0);
            let text = grid_name(self.snap.size, grid_ticks);
            let ink = gear::ink(cx, strength * 0.9);
            gear::label(&painter, cx, room, Align2::CENTER_CENTER, &text, 8, ink);
        }
        let response = focus::interact(ui, add, Id::new("add_channel_button"), Sense::click());
        crate::ui::tooltip::tip(ui, add, "Add track", None);
        gear::raised(&painter, cx, add.shrink(m.u(0.05)), None);
        let ink = match response.is_pointer_button_down_on() {
            true => gear::ink(cx, 1.0),
            false => gear::ink(cx, 0.85),
        };
        if self.column.0 > 0.5 {
            gear::label(&painter, cx, add, Align2::CENTER_CENTER, "+ TRACK", 9, ink);
        } else {
            let (at, arm) = (add.center(), m.u(0.24));
            let line = egui::Stroke::new(m.t() * 0.9, ink);
            painter.line_segment([at - vec2(arm, 0.0), at + vec2(arm, 0.0)], line);
            painter.line_segment([at - vec2(0.0, arm), at + vec2(0.0, arm)], line);
        }
        if response.clicked() {
            crate::haptics::fine(ui.ctx());
        }
        response
    }

    /// The Snap button's touches ([`Self::ruler_corner`] draws it) and its snap-mode list. Sensed before the playhead
    /// knob, whose square covers it at beat 0: the knob, drawn on top, takes the touches there while it shows (the
    /// disc above the magnet); faded out, it takes none and the button has them.
    fn snap_input(&mut self, ui: &mut egui::Ui, ruler: Rect, cx: &UiCtx) {
        let m = cx.m;
        let corner = ruler.with_max_x(ruler.left() + self.header_w(m));
        let rect = corner_keys(corner_rail(corner, ui.ctx().content_rect(), m), m).0;
        match widgets::snap_touch(ui, Id::new("playlist_snap"), rect, cx) {
            Some(widgets::SnapTouch::Menu) => self.snap_menu = true,
            Some(widgets::SnapTouch::Toggle) => {
                crate::haptics::fine(ui.ctx());
                self.snap.on = !self.snap.on;
            }
            None => {}
        }
        self.snap_list(ui, rect, cx);
    }

    /// The open list of grids over the Snap key `rect`.
    fn snap_list(&mut self, ui: &egui::Ui, rect: Rect, cx: &UiCtx) {
        if self.snap_menu {
            let items = time_items(self.snap);
            let ctx = ui.ctx();
            let id = Id::new("playlist_snap_menu");
            let result = popup::show(ctx, id, rect.center(), ctx.content_rect(), &items, cx);
            if let Some(pick) = result.selected {
                self.snap = pick.snap(self.snap);
            }
            if result.close {
                self.snap_menu = false;
                ctx.request_repaint();
            }
        }
    }

    /// The gestures of the header of track row `i` (track `lane` of `channel`) of `tracks`, with a vertical-only calm
    /// zone ([`gesture::vertical`]):
    /// - a tap makes a track current (and its channel), and on the current track toggles the header column;
    /// - a hold (300 ms) makes the track current and shows nothing; released without dragging it opens the track's menu
    ///   at the release point; a channel's primary row (any channel's) dragged vertically moves the channel, live by
    ///   [`drag_step`], and its drop is [`ScreenActions::reorder`];
    /// - more than 0.5 U of vertical travel before the hold leaves the touch to the playlist's scroll;
    /// - a secondary click makes the track current and opens its menu at the pointer.
    #[allow(clippy::too_many_arguments)]
    fn header_gestures(
        &mut self,
        ui: &egui::Ui,
        app: &mut AppCtx,
        response: &mut egui::Response,
        (i, channel, lane, at): (usize, usize, usize, f32),
        scroll: f32,
        tracks: &[TrackRow],
        actions: &mut ScreenActions,
    ) {
        let (m, row_h) = (app.cx.m, self.row_h(app.cx.m));
        let p = gesture::press(ui, response, m, gesture::vertical);
        self.header_busy |= p.long || p.held;
        if p.tap {
            // A track header opening (or closing its column) is felt (owner, 12.12.).
            crate::haptics::fine(ui.ctx());
            let fold = match tracks[i].group {
                GroupRole::Header { folded, .. } => response
                    .interact_pointer_pos()
                    .filter(|&p| {
                        let open = self.column.0 > 0.5 && !tracks[i].collapsed;
                        mini_mixer::fold_rect(response.rect, open, m).contains(p)
                    })
                    .map(|_| !folded),
                _ => None,
            };
            if let Some(fold) = fold {
                actions.group_fold = Some((channel, fold));
            } else if (channel, lane) == self.clips.current_track(app) {
                self.column.1 = 1.0 - self.column.1;
                self.far_out.1 = false;
            } else {
                self.make_current(app, channel, lane, actions);
            }
        }
        if p.long {
            crate::haptics::play(ui.ctx(), crate::haptics::Kind::LongPress);
            self.make_current(app, channel, lane, actions);
            let origin = ui.input(|i| i.pointer.press_origin());
            self.hold = origin.map(|origin| HeaderHold {
                row: i,
                start: at,
                origin,
                scroll,
                dragging: false,
                live: None,
                grab: (origin.y - response.rect.top()) / row_h,
                join: None,
            });
        }
        // The group header a dragged track rests on, if it may join it: found from the rows as they show now.
        let rest = (self.hold.as_ref())
            .filter(|h| h.row == i && h.dragging && (p.held || p.long_released))
            .and_then(|h| {
                let pos = ui.input(|i| i.pointer.interact_pos()).unwrap_or(h.origin);
                let finger = h.start + (pos.y - h.origin.y + scroll - h.scroll) / row_h + h.grab;
                let ch = app.song.channels.get(channel)?;
                let own = app.song.group_of_member(ch.id);
                // The rows as they stand, not as the live drag shows them: a header does not slip away under the
                // finger (the drag keeps its order while the finger rests on one).
                let mut top = 0.0;
                tracks.iter().find_map(|t| {
                    let at = top;
                    top += t.rows();
                    let GroupRole::Header { .. } = t.group else {
                        return None;
                    };
                    let g = app.song.group_of_bus(app.song.channels[t.channel].id)?;
                    let fits = t.channel != channel
                        && (at..at + t.rows()).contains(&finger)
                        && app.song.can_be_grouped(channel)
                        && own != Some(g);
                    fits.then_some(t.channel)
                })
            });
        if let Some(hold) = self
            .hold
            .as_mut()
            .filter(|h| h.row == i && (p.held || p.long_released))
        {
            let now = ui.input(|i| i.time);
            hold.join = match (rest, hold.join) {
                (Some(c), Some((was, since))) if c == was => Some((c, since)),
                (Some(c), _) => Some((c, now)),
                (None, _) => None,
            };
            if hold.join.is_some() {
                ui.ctx().request_repaint();
            }
            // The interact position: a finger's lift clears the latest one in its release frame (`PointerGone`, #68).
            let pos = ui
                .input(|i| i.pointer.interact_pos())
                .unwrap_or(hold.origin);
            let dy = pos.y - hold.origin.y;
            // Only a channel's first row drags (its primary's, unless that is hidden), any channel's.
            let first = tracks.iter().position(|t| t.channel == channel) == Some(i);
            hold.dragging |= dy.abs() > m.u(gesture::CALM_U) && first;
            if hold.dragging {
                let primaries = || shown_channels(tracks);
                let mut heights = vec![0.0; app.song.channels.len()];
                for t in tracks {
                    heights[t.channel] += t.rows();
                }
                let resting = rest.is_some();
                let (order, at) = hold.live.get_or_insert_with(|| (primaries(), 0.0));
                let was = (order.clone(), *at);
                // The row's top plus the finger's travel in full rows (and any scroll since).
                let raw = hold.start + (dy + scroll - hold.scroll) / row_h;
                // Resting on a group header, the rows keep their order: the track floats over the header.
                let mut stepped = order.clone();
                *at = drag_step(&mut stepped, &heights, channel, raw);
                if !resting {
                    *order = stepped;
                }
                if (&*order, *at) != (&was.0, was.1) {
                    ui.ctx().request_repaint();
                }
                let joined = hold.join.filter(|(_, since)| now - since >= JOIN_S);
                if let (true, Some((group, _))) = (p.long_released, joined) {
                    actions.group_join = Some((channel, group));
                } else if p.long_released && *order != primaries() {
                    actions.reorder = Some(whole_order(app.song, order));
                    actions.reorder_moved = Some(channel);
                }
            } else if p.long_released {
                self.track_menu = Some((channel, lane, pos));
            }
        }
        // The join ring: fills around the group header's cell while a dragged track rests on it.
        if let Some((target, since)) = self.hold.as_ref().and_then(|h| h.join) {
            let first = tracks.iter().position(|t| t.channel == channel) == Some(i);
            if target == channel && first {
                let f = ((ui.input(|i| i.time) - since) / JOIN_S).clamp(0.0, 1.0) as f32;
                let cell = response
                    .rect
                    .with_max_x(response.rect.left() + m.u(mini_mixer::CELL_W));
                join_ring(ui, cell.center(), m.u(0.7), f);
            }
        }
        if p.long_released {
            self.hold = None;
        }
        // A secondary tap selects the track, then opens its menu at the click.
        if response.clicked_by(PointerButton::Secondary) {
            self.make_current(app, channel, lane, actions);
            let at = response
                .interact_pointer_pos()
                .unwrap_or(response.rect.center());
            self.track_menu = Some((channel, lane, at));
        }
    }

    /// Where each track row shows: its index in `tracks` and its top in full rows from the first row's (fractional: a
    /// collapsed track's row is [`COLLAPSED_ROW`] tall), in drawing order. While a header drags, in the order the drag
    /// left, the dragged channel's rows last, at the finger.
    fn placed(&self, tracks: &[TrackRow]) -> Vec<(usize, f32)> {
        let primaries = shown_channels(tracks).len();
        let live = (self.hold.as_ref())
            .and_then(|h| Some((tracks.get(h.row)?.channel, h.live.as_ref()?)))
            .filter(|(_, (order, _))| order.len() == primaries);
        let stack = |rows: &mut dyn Iterator<Item = usize>| -> Vec<(usize, f32)> {
            let top =
                |y: &mut f32, i: usize| Some((i, std::mem::replace(y, *y + tracks[i].rows())));
            rows.scan(0.0, top).collect()
        };
        let Some((dragged, (order, at))) = live else {
            return stack(&mut (0..tracks.len()));
        };
        let stacked = stack(
            &mut (order.iter())
                .flat_map(|&c| (0..tracks.len()).filter(move |&i| tracks[i].channel == c)),
        );
        let (mut placed, mut floating, mut y) = (Vec::new(), Vec::new(), *at);
        for &(i, top) in &stacked {
            match tracks[i].channel == dragged {
                true => {
                    floating.push((i, y));
                    y += tracks[i].rows();
                }
                false => placed.push((i, top)),
            }
        }
        placed.extend(floating);
        placed
    }

    /// Ends a header's hold: a change of the channels under it (an undo, say) leaves its drag nothing to move.
    pub(crate) fn cancel_hold(&mut self) {
        self.hold = None;
    }

    /// Track `lane` of `channel` becomes the playlist's current track ([`Clips::make_current_track`]: the clips'
    /// taps and the headers share one), and its channel becomes current, the master's too (its rack holds the master
    /// effects).
    fn make_current(
        &mut self,
        app: &mut AppCtx,
        channel: usize,
        lane: usize,
        actions: &mut ScreenActions,
    ) {
        self.clips.make_current_track(app, channel, lane);
        actions.header = Some(channel);
    }

    /// The rows over the tracks in U: the song's parts, the loop, the time marks.
    fn head_rows(&self) -> [f32; 3] {
        match self.housed {
            true => [deck::PARTS_U, deck::LOOP_U, deck::MARKS_U],
            false => [PARTS_H, LOOP_H, MARKS_H],
        }
    }

    /// The header column's width: 2 U closed, [`mini_mixer::OPEN_W`] open, and between in the animation.
    fn header_w(&self, m: &Metrics) -> f32 {
        m.u(HEADER_W + (mini_mixer::OPEN_W - HEADER_W) * self.column.0)
    }

    /// Open track heads narrow themselves as the playlist is zoomed far out, where the song needs the room, and open again
    /// as it is zoomed back in, unless they were tapped in between. Never under a finger, which would lose its place.
    fn fold_far_out(&mut self, ui: &egui::Ui) {
        if ui.input(|i| i.pointer.any_down() || i.any_touches()) {
            return;
        }
        let beat_u = BEAT_W * self.zoom.exp2();
        let (was, folded) = self.far_out;
        let far = beat_u < if was { FAR_IN } else { FAR_OUT };
        if far == was {
            return;
        }
        self.far_out = (far, far && self.column.1 == 1.0);
        match (far, folded) {
            (true, _) => self.column.1 = 0.0,
            (false, true) => self.column.1 = 1.0,
            _ => {}
        }
    }

    /// The rows of the `head` over its time marks: the song's parts ([`crate::ui::sections::PartsRow`]) and the loop band
    /// ([`LoopBand`]). A tap on a part opens its dialog, one beside them makes a new part and opens that one's.
    fn song_head(
        &mut self,
        ui: &mut egui::Ui,
        app: &mut AppCtx,
        head: Rect,
        axis: TimeAxis,
        grid: Option<f64>,
        actions: &mut ScreenActions,
    ) {
        use crate::ui::sections::{self, PartTap};
        let cx = app.cx;
        let m = cx.m;
        // The menu key floats over the head's right end.
        let head = match self.housed {
            true => head,
            false => head.with_max_x((app.regions.screen.right() - m.u(2.2)).min(head.right())),
        };
        let [parts_u, loop_u, _] = self.head_rows();
        let parts = head.with_max_y(head.top() + m.u(parts_u));
        let band = Rect::from_min_size(parts.left_bottom(), vec2(head.width(), m.u(loop_u)));
        self.parts.named = self.housed;
        let id = Id::new("playlist_parts");
        let bar = PPQ * app.song.time_sig.bar_beats();
        let snap = (grid, bar);
        let out = (self.parts).show(ui, id, parts, axis, snap, &app.song.sections, &cx);
        if let Some((i, start, end)) = out.moved {
            let part = &mut app.song.sections[i];
            (part.start, part.end) = (start, end);
            app.param_edited();
        }
        if let Some(tap) = out.tap {
            let part = match tap {
                PartTap::Section(i) => i,
                PartTap::Empty(tick) => {
                    let (start, end) = sections::new_part(&app.song.sections, tick, bar);
                    let part = app.song.section_at(start, end);
                    app.param_edited();
                    part
                }
            };
            actions.nav = Some(crate::ui::views::section_settings::open(app.song, part));
        }
        let row = BandRow {
            rect: band,
            axis,
            grid,
            sig: app.song.time_sig,
            range: (app.song.play_loop).map(|(start, end)| TimeRange { start, end }),
            ink: deck::loop_ink(),
            tap: None,
            named: self.housed,
        };
        let out = (self.band).show(ui, Id::new("playlist_loop"), &row, &cx);
        if out.cleared {
            app.song.play_loop = None;
        }
        if let Some(r) = out.range {
            app.song.play_loop = Some((r.start, r.end));
        }
        if let Some(at) = out.menu {
            self.region.open_menu(at);
        }
    }

    /// The loop on the `grid`: a breath of its colour from its start to its end, down over the playlist's rows, between two
    /// dotted lines.
    fn paint_loop(&self, ui: &egui::Ui, app: &AppCtx, grid: Rect, axis: TimeAxis) {
        let Some((start, end)) = app.song.play_loop else {
            return;
        };
        let (m, ink) = (app.cx.m, deck::loop_ink());
        let painter = ui.painter_at(grid);
        let x = axis.x(start.into())..=axis.x(end.into());
        let area = Rect::from_x_y_ranges(x.clone(), grid.y_range());
        painter.rect_filled(area, 0.0, ink.gamma_multiply(0.055));
        for x in [*x.start(), *x.end()] {
            if grid.x_range().contains(x) {
                // At the song's start the whole line shows beside the heads.
                let x = x.max(grid.left() + m.u(0.025));
                painter.extend(egui::Shape::dashed_line(
                    &[pos2(x, grid.top()), pos2(x, grid.bottom())],
                    egui::Stroke::new(m.u(0.045), ink.gamma_multiply(0.55)),
                    m.u(0.13),
                    m.u(0.13),
                ));
            }
        }
    }

    /// The ruler's gestures over `strip` ([`RangeSelect`]) in song ticks on the Snap `grid` (whole ticks with Snap
    /// off): a tap sets the playhead, and the range is the song's play loop, its edges in the keyboard channel's
    /// colour. A region item is one final edit on every lane ([`region::edit_lanes`]) at the transport's playhead.
    /// The menu ends with `Section…` (#80, [`crate::ui::sections`]). Returns the ruler, for the playhead knob.
    fn region(
        &mut self,
        ui: &mut egui::Ui,
        app: &mut AppCtx,
        strip: Rect,
        axis: TimeAxis,
        grid: Option<f64>,
        actions: &mut ScreenActions,
    ) -> RangeRuler {
        let playhead = app.snapshot.map_or(0, |s| s.transport_tick);
        let ink = deck::loop_ink();
        let at = RangeRuler {
            strip,
            axis,
            grid,
            sig: app.song.time_sig,
            ink,
            range: (app.song.play_loop).map(|(start, end)| TimeRange { start, end }),
            playhead: Some(playhead as f64),
        };
        self.region.banded = true;
        let items = crate::ui::sections::region_items;
        let out = (self.region).show_with(ui, Id::new("playlist_region"), &at, &items, &app.cx);
        if let Some(range) = out.range {
            app.song.play_loop = range.map(|r| (r.start, r.end));
        }
        let section_settings = crate::ui::views::section_settings::open;
        if let Some(tick) = out.playhead {
            // A ruler tap deselects: the floating row goes.
            self.clips.deselect();
            app.set_playhead(tick.into());
        }
        let Some((op, range)) = out.pick else {
            return at;
        };
        if op == region::RegionOp::Section {
            let n = app.song.sections.len();
            let section = app.song.section_at(range.start, range.end);
            if app.song.sections.len() > n {
                app.param_edited();
            }
            app.song.play_loop = None;
            actions.nav = Some(section_settings(app.song, section));
            return at;
        }
        let before: Vec<_> = app.song.channels.iter().map(|c| c.lanes.clone()).collect();
        let (p, bar) = (
            u32::try_from(playhead).unwrap_or(u32::MAX),
            app.song.time_sig.bar_beats(),
        );
        region::edit_lanes(&mut app.song.channels, op, range, p, bar);
        if !op.keeps_loop() {
            app.song.play_loop = None;
        }
        if app.song.channels.iter().map(|c| &c.lanes).ne(&before) {
            app.song_edited(true);
        }
        at
    }

    /// What every view shares, drawn over it: the keyboard panel (the transport bar and the keyboard) unless it is
    /// hidden. The corner buttons go over the rack ([`Self::corner_buttons`]).
    pub fn chrome(
        &mut self,
        ui: &mut egui::Ui,
        cx: &UiCtx,
        input: ScreenInput,
        regions: &Regions,
        actions: &mut ScreenActions,
    ) {
        if !self.panel_hidden {
            // A focus container, for `showTransport`.
            let panel = regions.transport.union(regions.keyboard);
            // A 0.3 U shadow above it: transparent down to black at α 0.1.
            let shadow = panel
                .with_max_y(panel.top())
                .with_min_y(panel.top() - cx.m.u(SHADOW_H));
            gradient(
                ui.painter(),
                shadow,
                Color32::TRANSPARENT,
                Color32::from_black_alpha(SHADOW_ALPHA),
            );
            focus::container(ui, Id::new(focus::TRANSPORT), panel, |ui| {
                self.keyboard_panel(ui, cx, input, regions, actions)
            });
        } else {
            // Hidden: no grab starts, the chord keyboard's notes stop and a bent PITCH springs back.
            self.zone = None;
            actions.chord_notes = self.chords.release_all();
            self.pitch_back(actions);
        }
    }

    /// The floating panel buttons, bottom to top as they stack over the rack ([`open_panel_button`]): the
    /// show-keyboard button (while the panel is hidden), the rack tab (it toggles the rack of `selected`, coloured
    /// `ink`) and the logo. The app draws them over the rack and under every other overlay.
    /// - The main menu's key (≡), 1.7 U wide in the screen's top right corner; its touch area reaches the screen's edges.
    ///   Hidden while the rack is open across the full width.
    /// - Rack tab: a 1.5 U × 2.43 U pill, its left edge 2.1 U from the screen's right edge, at `tab_place` in the
    ///   space the content area leaves it ([`rack_tab`](crate::ui::rack::rack_tab): 0 at the top, 1 at the bottom,
    ///   0.5 centred; PR #87: a drag up or down moves it, kept in that space, and the app keeps the place in
    ///   `Settings`); while its top is under 2.75 U from the screen's top it moves right by the difference. Icon 88 in
    ///   the channel colour; touch area to the screen's right edge. Hidden while the rack is open. Returns the place
    ///   it then has.
    pub fn corner_buttons(
        &mut self,
        ui: &mut egui::Ui,
        cx: &UiCtx,
        (selected, ink): (usize, Color32),
        regions: &Regions,
        actions: &mut ScreenActions,
        tab_place: f32,
    ) -> f32 {
        let m = cx.m;
        let text = cx.theme.colors.text.to_color32();
        self.show_keyboard_button(ui, cx, regions.screen);
        let (screen, area) = (regions.screen, regions.area);
        let rack_open = regions.rack_shows();
        let mut place = tab_place;

        // On the head plate and the bar every one of them has its key; the bar's RACK key also takes a dragged file.
        if self.housed {
            return place;
        }
        // The narrow bar has a RACK key; the tab then only takes a dragged file, and stands in for a hidden bar.
        let narrow = regions.transport.height() > m.u(TRANSPORT_H) * 1.1;
        let tab = !narrow || self.panel_hidden || crate::ui::file_drag::dragging(ui.ctx());
        // Beside the drum editor's block the tab is a key next to the editor's own, off the pads and the knobs.
        if self.beside && !rack_open {
            let key = Rect::from_min_size(
                pos2(screen.right() - m.u(6.1), screen.top() + m.u(0.1)),
                vec2(m.u(1.5), m.u(1.34)),
            );
            let tab = focus::interact(ui, key, Id::new("edge_tab"), Sense::click());
            crate::ui::tooltip::tip(ui, key, "Channel rack", Some("showRack"));
            widgets::gear::glass(ui.painter(), cx, key, m.u(0.2));
            let down = tab.is_pointer_button_down_on();
            let face = key.shrink(m.u(if down { 0.09 } else { 0.05 }));
            widgets::gear::raised(ui.painter(), cx, face, None);
            draw_icon(ui.painter(), key, IconId::RackTab, ink, 0.7, m);
            if tab.clicked() {
                crate::haptics::fine(ui.ctx());
                actions.nav = Some(Nav::Toggle(Overlay::Rack(selected)));
            }
        } else if !rack_open && tab {
            let pill = rack_tab_pill(regions, place, m);
            let hit = pill.with_max_x(screen.right());
            let icon = (IconId::RackTab, ink);
            let tab = open_panel_button(ui, Id::new("edge_tab"), (pill, hit), icon, cx);
            crate::ui::tooltip::tip(ui, hit, "Channel rack", Some("showRack"));
            // A drag up or down moves the tab along the edge with the finger, kept in its space; a tap still toggles
            // the rack.
            let held = Id::new("edge_tab place");
            let travel =
                rack_tab_pill(regions, 1.0, m).top() - rack_tab_pill(regions, 0.0, m).top();
            if tab.drag_started() {
                ui.data_mut(|d| d.insert_temp(held, place));
            } else if tab.dragged() && travel > 0.0 {
                let from = ui.data(|d| d.get_temp::<f32>(held)).unwrap_or(place);
                let moved = tab.total_drag_delta().unwrap_or_default().y / travel;
                place = (from + moved).clamp(0.0, 1.0);
            }
            if tab.drag_stopped() {
                ui.data_mut(|d| d.remove::<f32>(held));
            }
            if tab.clicked() {
                actions.nav = Some(Nav::Toggle(Overlay::Rack(selected)));
            }
            // A library file dragged onto the tab: its ring fills for a second, then the rack opens, so that the file
            // can be dropped on a Slicer in it.
            if crate::ui::file_drag::dragging(ui.ctx()) {
                let at_pointer = ui.input(|i| i.pointer.interact_pos());
                let over = at_pointer.is_some_and(|p| hit.contains(p));
                let key = Id::new("edge_tab dwell");
                let progress =
                    crate::ui::file_drag::dwell(ui.ctx(), key, over, crate::ui::file_drag::DWELL_S);
                let radius = pill.width().min(pill.height()) * 0.5;
                crate::ui::file_drag::dwell_ring(ui, cx, pill.center(), radius, progress);
                if progress >= 1.0 {
                    crate::haptics::strong(ui.ctx());
                    actions.nav = Some(Nav::Toggle(Overlay::Rack(selected)));
                }
            }
        }

        let eps = 0.5 / m.ppp();
        if regions.rack.left() > area.left() + eps || regions.rack.top() > area.top() + eps {
            let key = Rect::from_min_size(
                pos2(screen.right() - m.u(1.8), screen.top() + m.u(0.06)),
                vec2(m.u(1.7), m.u(1.44)),
            );
            let key = crate::corners::fit(key, screen, m);
            let hit = Rect::from_x_y_ranges(
                key.left() - m.u(0.3)..=screen.right(),
                screen.top()..=screen.top() + m.u(1.7),
            );
            let menu = focus::interact(ui, hit, Id::new("app_logo"), Sense::click());
            crate::ui::tooltip::tip(ui, hit, "Main menu", None);
            let painter = ui.painter();
            widgets::gear::glass(painter, cx, key, m.u(0.22));
            let down = menu.is_pointer_button_down_on();
            let face = key.shrink(m.u(if down { 0.09 } else { 0.05 }));
            widgets::gear::raised(painter, cx, face, None);
            draw_icon(painter, key, IconId::Menu, text, 0.8, m);
            if menu.clicked() {
                crate::haptics::fine(ui.ctx());
                actions.nav = Some(Nav::Toggle(Overlay::MainMenu(MenuTab::Songs)));
            }
        }
        place
    }

    /// Moves the drawer on its way, before anything of the frame is laid out by it.
    pub(crate) fn tick_drawer(&mut self, ctx: &egui::Context) {
        let left = self.drawer.1 - self.drawer.0;
        if left == 0.0 {
            return;
        }
        ctx.request_repaint();
        let k = match crate::ui::anim::step(ctx, DRAWER_KEEP) {
            1.0 => 1.0,
            _ => crate::ui::anim::frame_dt(ctx) / DRAWER_S,
        };
        self.drawer.0 += left.clamp(-k, k);
    }

    /// How far the drawer shows, 0…1: its way eased at both ends.
    fn drawer_open(&self) -> f32 {
        let t = self.drawer.0;
        t * t * (3.0 - 2.0 * t)
    }

    /// The keyboard panel's height this frame: the first frame takes `target` ([`panel_target`]) at once; then it moves
    /// a [`panel_tick`] by the frame's time and asks for the next frame until it is there.
    pub fn panel_h(&mut self, ctx: &egui::Context, target: f32, m: &Metrics) -> f32 {
        // A hand resize holds the height the finger gave it.
        if let Some(h) = self.panel.filter(|_| self.grab.resizing()) {
            self.rigid = None;
            ctx.data_mut(|d| d.remove::<f32>(Id::new("keys under the edge")));
            return h;
        }
        let k = crate::ui::anim::step(ctx, crate::ui::anim::PANEL_KEEP);
        let was = self.panel;
        let h = self.panel.map_or(target, |h| panel_tick(h, target, k, m));
        self.panel_moving = h != target;
        // Opening from the bar alone or closing to it, the keys keep the height they have when open: they slide as one piece
        // of hardware, nothing on them gets smaller (owner, 28.12.).
        let shut = self.collapsed(m) + m.u(1.0);
        self.rigid = match (was, self.rigid) {
            _ if h == target => None,
            (_, Some(full)) => Some(full.max(target)),
            (Some(was), None) if target <= shut => Some(was),
            (Some(was), None) if was <= shut => Some(target),
            _ => None,
        };
        let hidden = self.rigid.map_or(0.0, |full| (full - h).max(0.0));
        ctx.data_mut(|d| d.insert_temp(Id::new("keys under the edge"), hidden));
        if h != target {
            ctx.request_repaint();
        }
        *self.panel.insert(h)
    }

    /// c, the collapsed panel's height in points: the transport bar alone, as last laid out.
    pub fn collapsed(&self, m: &Metrics) -> f32 {
        let bar = if self.bar_u > 0.0 {
            self.bar_u
        } else {
            TRANSPORT_H
        };
        panel_resize::collapsed(bar, m)
    }

    /// The bar's drawer adds this much to the panel's height, in U: the keys keep theirs, the view above gives it.
    pub(crate) fn drawer_u(&self) -> f32 {
        match self.bar_u > TRANSPORT_H {
            _ if self.housed => self.foot,
            true => DRAWER_H * self.drawer_open(),
            false => 0.0,
        }
    }

    /// A pull on the narrow bar moves its drawer first: up opens it, down closes it, and only what the finger travels
    /// past that resizes the keys. Returns the rest of `grow`.
    fn pull_drawer(&mut self, ui: &egui::Ui, grow: f32, m: &Metrics) -> f32 {
        if self.housed || self.bar_u <= TRANSPORT_H || grow == 0.0 {
            return grow;
        }
        let to = if grow > 0.0 { 1.0 } else { 0.0 };
        if self.pull.is_none() {
            self.pull = Some(0.0);
            if self.drawer.1 != to {
                self.drawer.1 = to;
                self.pull = Some(m.u(DRAWER_H + 1.0));
                crate::haptics::expand(ui.ctx(), to > 0.0);
            }
        }
        let left = self.pull.get_or_insert(0.0);
        let taken = left.min(grow.abs());
        *left -= taken;
        grow - taken.copysign(grow)
    }

    /// The channel of id `id` is current: the channel that was current keeps the piano's view, and `id`'s last one
    /// comes back. A channel never current keeps the view as it stands. Session memory only: no file field holds it.
    pub(crate) fn keys_for(&mut self, id: Option<i32>) {
        if id == self.keys_owner {
            return;
        }
        if let Some(old) = self.keys_owner {
            self.keys_views.insert(old, self.keys_view);
        }
        if let Some(&view) = id.and_then(|id| self.keys_views.get(&id)) {
            self.keys_view = view;
        }
        self.keys_owner = id;
    }

    /// The views of the channels whose ids `gone` takes are forgotten, as is the owner if it is one: the view shown stays.
    /// A new song's channels may share the old song's ids; a new channel may take the id of one an undo took away
    /// (undo restores the id counter).
    pub(crate) fn forget_keys_views(&mut self, gone: impl Fn(i32) -> bool) {
        self.keys_views.retain(|&id, _| !gone(id));
        self.keys_owner = self.keys_owner.filter(|&id| !gone(id));
    }

    /// The hand resize of the keyboard panel, before the frame's layout: a grab on the last drawn bar or strip sets the
    /// height at once, so the frame lays the panel out where the finger is; let go, it settles by
    /// [`panel_resize::released`], returned for the settings. `covered`: an overlay other than the rack and the strip
    /// is open (the rack never lies over the bar). `fit`: the height of the clip editor in the keys' place that fits it, at
    /// which the resize is held a little. Its scroll and zoom move the keys in the chrome.
    pub fn grab(
        &mut self,
        ui: &egui::Ui,
        m: &Metrics,
        covered: bool,
        screen_h: f32,
        fit: Option<f32>,
    ) -> Option<Sizes> {
        let zone = self.zone.clone().filter(|_| !self.panel_hidden)?;
        let mut grabbed = self.grab.track(ui, &zone, covered, m);
        let screen_h = screen_h - m.u(self.drawer_u());
        grabbed.grow = self.pull_drawer(ui, grabbed.grow, m);
        // A pull that went into the drawer alone leaves the keys as they are.
        if self.pull.is_some_and(|left| left > 0.0) {
            grabbed.released = None;
        }
        if !self.grab.resizing() {
            self.pull = None;
        }
        self.grabbed = grabbed;
        let h = self.panel?;
        let c = self.collapsed(m);
        let home = fit
            .map(|fit| c + fit)
            .filter(|&home| home < panel_resize::full(screen_h, c, m));
        if grabbed.grow != 0.0 {
            let raw = self.pulled.unwrap_or(h) + grabbed.grow;
            let raw = raw.clamp(c, panel_resize::full(screen_h, c, m));
            self.pulled = Some(raw);
            let shown = home.map_or(raw, |home| crate::ui::split::magnet(raw, home, m));
            if home == Some(shown) && shown != h {
                crate::haptics::play(ui.ctx(), crate::haptics::Kind::Detent);
            }
            self.panel = Some(shown);
            ui.ctx().request_repaint();
        }
        if !self.grab.resizing() {
            self.pulled = None;
        }
        let last_dy = grabbed.released?;
        let to = panel_resize::released(h, last_dy, c, screen_h, m);
        let to = home
            .filter(|&home| crate::ui::split::held(to, home, m))
            .unwrap_or(to);
        self.held = home == Some(to);
        Some(Sizes::settled(to, c))
    }

    /// The grab's zone for the next frame, and the tap toggle: a tap on an empty part of the bar or the strip toggles
    /// by [`panel_resize::toggled`], reported in [`ScreenActions::panel_sizes`].
    fn zone_and_tap(
        &mut self,
        ui: &mut egui::Ui,
        m: &Metrics,
        input: ScreenInput,
        regions: &Regions,
        wheels: bool,
        actions: &mut ScreenActions,
    ) {
        // The scroll zone leaves out the wheels' column while they show.
        let wheels_w = if wheels { m.u(4.0) } else { 0.0 };
        // The strip's knobs take their own drags (`Velocity`, and `Timing` in Chords).
        let knobs = match input.chords {
            Some(c) if !input.pads && input.sample_row.is_none() => {
                let mode = if c.strum {
                    KeyboardMode::Strum
                } else {
                    KeyboardMode::Chords
                };
                knob_rects(regions.strip, true, mode, m)
            }
            _ => Vec::new(),
        };
        let zone = Zone {
            bar: regions.transport,
            strip: regions.strip,
            knobs,
            scroll_left: regions.transport.left() + wheels_w,
        };
        // On the housing's bar only a pull and `KEYS` move the keys: nothing opens by itself.
        if !self.housed && panel_resize::tap(ui, &zone, m) && actions.panel_sizes.is_none() {
            let s = input.settings;
            let screen_h = regions.screen.height() - m.u(self.drawer_u());
            let c = self.collapsed(m);
            let (preferred, recent) = (m.u(s.preferred_kbd_size), m.u(s.recent_kbd_size));
            let h = panel_resize::toggled(preferred, recent, c, screen_h, m);
            actions.panel_sizes = Some(Sizes::settled(h, c));
        }
        self.zone = Some(zone);
    }

    /// The keyboard panel: the transport bar with the editors' buttons, and the keyboard (the drum view has its pads
    /// there instead, and an audio clip its sample row).
    fn keyboard_panel(
        &mut self,
        ui: &mut egui::Ui,
        cx: &UiCtx,
        input: ScreenInput,
        regions: &Regions,
        actions: &mut ScreenActions,
    ) {
        // With the clip editor in the keys' area, the backdrop covers the transport bar alone: the editor, drawn before
        // the chrome, shows through under it.
        let below = self.editor_below;
        let panel = Rect::from_min_max(
            regions.transport.min,
            if below {
                regions.transport.max
            } else {
                regions.keyboard.max
            },
        );
        let keys = keys_body(ui.ctx(), regions.keyboard);
        let shown = !below && wheels_shown(input, keys, cx.m);
        keyboard::panel_backdrop(ui.painter(), panel, shown.then_some(keys), cx);
        self.zone_and_tap(ui, cx.m, input, regions, shown, actions);
        let grabbed = std::mem::take(&mut self.grabbed);
        match self.housed {
            true => {
                let theme = cx.theme.bars();
                self.bar(ui, regions, &UiCtx { theme, m: cx.m }, input, actions);
            }
            false => self.transport(ui, regions, cx, input, actions),
        }
        if below {
            // No keys under the editor: the chord keyboard's notes stop and a bent PITCH springs back.
            actions.chord_notes = self.chords.release_all();
            self.pitch_back(actions);
            return;
        }
        let underline = (input.tracks.iter().find(|t| t.channel == input.selected))
            .map_or(cx.theme.colors.text, |t| channel_color(t.hue, cx.theme));
        let ink = underline.to_color32();
        // Shut, the keys' area has no height, a hair less than none in whole pixels: nothing in it is drawn, and what is held
        // ends.
        let open = regions.keyboard.height() > 0.0;
        // The chord keyboard, while it shows instead of the piano.
        let chords = input
            .chords
            .filter(|_| !input.pads && input.sample_row.is_none() && open);
        match chords {
            Some(chords) => {
                let rect = chord_keyboard::chord_rect(keys, input.settings.show_wheels, cx.m);
                if chords.editor {
                    // The strips shrink to the bottom; the editor edits the target strip's chord from the keys' top
                    // down, under the strips, which are drawn over it and take the touches there first. It shows the
                    // strip the last frame left targeted.
                    let (editor, strips) = chord_editor::editor_rects(rect, cx.m);
                    let target = self.chords.target.min(chords.set.chords.len() - 1);
                    let chord = &chords.set.chords[target];
                    let edited = chord_editor::chord_editor(ui, cx, editor, chord);
                    actions.chord_notes = self.chords.show(ui, cx, strips, underline, chords);
                    actions.chord_edit = edited.chord.map(|c| (target, c));
                    let pitches = edited.held.map(|c| c.inversion(0, chords.shift));
                    let notes = self.chords.editor_voice(pitches, chords.velocity);
                    actions.chord_notes.extend(notes);
                } else {
                    // A button held as the editor closed (another finger's `Close Editor`) lets its chord go.
                    actions.chord_notes = self.chords.editor_voice(None, chords.velocity);
                    let notes = self.chords.show(ui, cx, rect, underline, chords);
                    actions.chord_notes.extend(notes);
                }
            }
            None => actions.chord_notes = self.chords.release_all(),
        }
        match input.sample_row {
            _ if input.pads || !open => {}
            _ if chords.is_some() => {}
            Some(row) => {
                actions.sample_row = sample_row::show(ui, cx, keys, ink, row);
            }
            None => {
                let rect = piano_rect(keys, shown, cx.m);
                if !self.keys_initialized && rect.is_positive() {
                    if self.housed {
                        // As wide as they were last; the very first time one octave fills the width (owner, 28.12.).
                        self.keys_view.white_w = match input.settings.key_width {
                            w if w > 0.0 => w,
                            _ => (rect.width() / cx.m.u(7.0)).clamp(1.0, 8.0),
                        };
                    }
                    let shown = rect.width() / cx.m.u(self.keys_view.white_w);
                    let middle_c = keyboard::slots(0..=59, None);
                    self.keys_view.left = match self.housed && shown < 9.0 {
                        true => middle_c,
                        false => middle_c + 0.5 - shown / 2.0,
                    };
                    self.keys_initialized = true;
                }
                // The second row shows over a keys area taller than 3.25 U.
                let piano = keyboard::Piano {
                    rect,
                    two_rows: keyboard::second_row(
                        input.piano,
                        input.settings.show_two_rows,
                        keys,
                        cx.m,
                    ),
                    view: self.keys_view,
                };
                // The scroll zone's moves, kept in range for the layout shown.
                self.keys_view = piano.moved(grabbed.scroll, grabbed.zoom, cx.m);
                if grabbed.zoom.is_some() {
                    actions.key_width = Some(self.keys_view.white_w);
                }
                let piano = keyboard::Piano {
                    view: self.keys_view,
                    ..piano
                };
                actions.keys =
                    keyboard::keyboard(ui, piano, cx, ink, input.settings, input.keyboard);
                if !input.keyboard.enabled {
                    self.master_notice(ui, cx, rect, input.covered);
                }
            }
        }
        if self.housed && (regions.keyboard.top() - regions.transport.bottom()).abs() < 2.0 {
            // The transport plate ends over the keys in a turned-down edge (owner, 27.12.).
            let theme = cx.theme.bars();
            let (x, y) = (regions.keyboard.x_range(), regions.transport.bottom());
            let bars = UiCtx { theme, m: cx.m };
            widgets::gear::shelf(ui.painter(), &bars, x, y);
        }
        if shown {
            let rects = wheel_rects(keys, cx.m);
            let enabled = input.keyboard.enabled;
            actions.wheels = wheels::wheels(ui, cx, rects, ink, input.wheels, enabled);
            if let Some(&(_, v)) = (actions.wheels.moves.iter()).rfind(|m| m.0 == wheels::PITCH) {
                self.pitch_bent = v != 0.5;
            }
        } else {
            self.pitch_back(actions);
        }
    }

    /// The master's keys play nothing: a touch on them (the piano `rect`, under no overlay unless `covered`) shows
    /// `Select a channel with notes to use the keyboard` (12 pt `text`) centred over them, on a box of the best-contrasting
    /// theme colour at α 0.7·a, a = √min(2 − t, 1), t the seconds since the last touch: gone after 2 s.
    fn master_notice(&mut self, ui: &egui::Ui, cx: &UiCtx, rect: Rect, covered: bool) {
        let (now, pressed) = ui.input(|i| {
            (
                i.time,
                i.pointer
                    .primary_pressed()
                    .then(|| i.pointer.press_origin())
                    .flatten(),
            )
        });
        if pressed.is_some_and(|p| rect.contains(p)) && !covered {
            self.notice_at = Some(now);
        }
        let Some(t) = self
            .notice_at
            .map(|at| (now - at) as f32)
            .filter(|&t| t < 2.0)
        else {
            self.notice_at = None;
            return;
        };
        ui.ctx().request_repaint();
        let a = (2.0 - t).min(1.0).sqrt();
        let (c, m, theme) = (&cx.theme.colors, cx.m, cx.theme);
        let text = "Select a channel with notes to use the keyboard";
        let ink = c.text.to_color32().gamma_multiply(a);
        let galley = ui
            .painter()
            .layout_no_wrap(text.to_owned(), m.font_id(FontSize::Pt12), ink);
        let pad = vec2(m.u(0.5), m.u(0.25));
        let back = theme
            .colors
            .best_contrasting(c.text, &c.contrast_candidates());
        let box_ = Rect::from_center_size(rect.center(), galley.size() + 2.0 * pad);
        ui.painter()
            .rect_filled(box_, 0.0, back.to_color32().gamma_multiply(0.7 * a));
        ui.painter().galley(box_.min + pad, galley, ink);
    }

    /// A frame without the wheels, which so never see a PITCH drag end (the panel hidden, toggled down, the setting
    /// off): a bent PITCH springs back to 0.5, as its release would.
    fn pitch_back(&mut self, actions: &mut ScreenActions) {
        if std::mem::take(&mut self.pitch_bent) {
            actions.wheels.moves.push((wheels::PITCH, 0.5));
        }
    }

    /// While the keyboard panel is hidden, the show-keyboard `↖`: a floating 1.5 U disc ([`floating_button`]) whose right
    /// edge is 0.6 U from the screen's and whose bottom is 0.2 U above it, icon 11 in `text`, touched from its left and
    /// top edges to the screen's corner. A tap shows the panel again (the screen re-lays out from the next frame).
    fn show_keyboard_button(&mut self, ui: &mut egui::Ui, cx: &UiCtx, screen: Rect) {
        if !self.panel_hidden {
            return;
        }
        let (m, corner) = (cx.m, screen.right_bottom());
        let disc = show_keys_disc(screen, m);
        let hit = disc.with_max_x(corner.x).with_max_y(corner.y);
        let id = Id::new("show_keyboard");
        let button = floating_button(ui, cx, id, disc, disc.width() / 2.0, hit);
        crate::ui::tooltip::tip(ui, disc, "Show keyboard panel", Some("showTransport"));
        draw_icon(
            ui.painter(),
            disc,
            IconId::Detach,
            cx.theme.colors.text.to_color32(),
            1.0,
            m,
        );
        if button.clicked() {
            self.panel_hidden = false;
            ui.ctx().request_repaint();
        }
    }

    /// The scroll and zoom controller over the playlist: touch scroll y over the track `area`, touch scroll x over the
    /// grid columns from the `ruler` top down; the wheel zooms the rows over the headers and the time over the ruler,
    /// and scrolls both over the grid, where a trackpad pinch zooms the time; two fingers zoom the axes of the first
    /// one's zones. With `follow` (the playhead, in beats) the view's left edge keeps the playhead a quarter in while
    /// the song is longer than the view, and one-finger horizontal scrolling is off. Any horizontal scroll or zoom
    /// hides the insert menu and the ruler's region `+` and cancels a ruler press waiting for its long press. No new
    /// touch, wheel or pinch is the playlist's while one of its popups is open, nor the wheel and pinch without `wheel`
    /// (an overlay covers the pointer). A track header's press holds the rows only once its hold has taken the touch
    /// (its calm zone is the scroller's y one). The headers' column is [`Self::header_w`] wide. Returns the vertical
    /// offset snapped to whole device pixels (for painting).
    fn scroll(
        &mut self,
        ui: &mut egui::Ui,
        ruler: Rect,
        area: Rect,
        content: Content,
        (follow, wheel): (Option<f64>, bool),
        m: &Metrics,
    ) -> f32 {
        let headers = area.with_max_x(area.left() + self.header_w(m));
        let grid = area.with_min_x(headers.right() + m.t());
        // The playlist's grid holds the focus for its editing actions.
        focus::register(ui, Id::new("playlist grid"), grid, focus::Kind::Container);
        let ruler = ruler.with_min_x(grid.left());
        let zones = Zones {
            touch: [ruler.union(grid), area],
            // Not the rows under a held header: its drag measures rows at their height then.
            wheel_zoom: [
                ruler,
                match self.hold {
                    Some(_) => Rect::NOTHING,
                    None => headers,
                },
            ],
            wheel_scroll: grid,
            pinch: grid,
        };
        let mut axes = self.axes(area, content, m);
        let was = axes;
        let follow = follow.filter(|_| content.end > axes[X].span());
        let popup = self.add_channel_open
            || self.track_menu.is_some()
            || self.insert.is_some()
            || self.snap_menu
            || self.places;
        let opts = scroller::Options {
            covered: popup || !wheel,
            follow: follow.is_some(),
        };
        let id = Id::new("track_scroll");
        let report = (self.scroller).update(ui, id, m.u(1.0), &zones, &mut axes, opts);
        if let Some(playhead) = follow {
            scroller::follow(&mut axes[X], playhead);
        }
        self.take(axes, was, m);
        // The rows' range counts the `+` room in points: a row zoom changes it, and the zoom clamped the position to the
        // range before it, so it is kept to the new one now (else it springs back from past the end).
        if axes[Y].zoom != was[Y].zoom {
            let [_, y] = self.axes(area, content, m);
            let pos = y.pos.clamp(y.range[0], y.max());
            if pos != y.pos {
                self.scroll_y = (pos / y.zoom) as f32;
            }
        }
        if report.scrolled[X] || report.zoomed[X] {
            self.clips.view_moved();
            self.region.view_moved();
        }
        m.round_px(self.scroll_y)
    }

    /// The view as the scroller's axes: x in beats over the grid, over 0 … 2·(song end + 1/128); y in rows over the
    /// track `area`, over the rows and the room for the `+`.
    fn axes(&self, area: Rect, c: Content, m: &Metrics) -> [Axis; 2] {
        let grid = area.with_min_x(area.left() + self.header_w(m) + m.t());
        let (beat_w, row_h) = (self.axis(0.0, m).beat_w, self.row_h(m));
        let range = 2.0 * (c.end + 1.0 / 128.0);
        let mut zoom_range = time_zoom(c.d, m);
        // The farthest out also shows the whole song.
        zoom_range[1] = zoom_range[1].max(c.end / f64::from(grid.width()));
        let x = Axis {
            pos: self.scroll_x,
            zoom: 1.0 / f64::from(beat_w),
            range: [0.0, range],
            zoom_range,
            view: grid.x_range(),
        };
        let zoom = 1.0 / f64::from(row_h);
        let y = Axis {
            pos: f64::from(self.scroll_y / row_h),
            zoom,
            range: [0.0, rows_range(c.rows, zoom, m)],
            zoom_range: [ROW_RANGE[1], ROW_RANGE[0]].map(|u| 1.0 / f64::from(m.u(u))),
            view: area.y_range(),
        };
        [x, y]
    }

    /// Takes back what changed in `axes` since `was` ([`Self::axes`]).
    fn take(&mut self, [x, y]: [Axis; 2], [wx, wy]: [Axis; 2], m: &Metrics) {
        if x.zoom != wx.zoom {
            self.zoom = ((1.0 / x.zoom) as f32 / m.u(BEAT_W)).log2();
        }
        if x.pos != wx.pos {
            self.scroll_x = x.pos;
        }
        if y.zoom != wy.zoom {
            self.row_u = Some((1.0 / y.zoom) as f32 / m.u(1.0));
        }
        if y != wy {
            self.scroll_y = (y.pos / y.zoom) as f32;
        }
    }

    /// An opening editor takes the row of the clip it shows along as its edge comes up, so that the clip stands right
    /// over it in full. The row is only pushed: one that is in sight anyway stays where it is, and once the editor
    /// stands, or a finger comes down, the song scrolls as ever.
    fn lift(&mut self, ui: &egui::Ui, app: &AppCtx, tracks: &[TrackRow], area: Rect, m: &Metrics) {
        let Some(was) = self.lifting else {
            return;
        };
        if ui.input(|i| i.pointer.any_pressed()) || area.height() <= 0.0 {
            self.lifting = None;
            return;
        }
        let (channel, lane) = self.clips.current_track(app);
        let row = (self.placed(tracks).into_iter())
            .find(|&(i, _)| (tracks[i].channel, tracks[i].lane) == (channel, lane));
        let Some((i, at)) = row else {
            self.lifting = None;
            return;
        };
        let row_h = self.row_h(m);
        let (top, h) = (at * row_h, tracks[i].rows() * row_h);
        // The song goes on a little behind the editor's round corners (`Split::housed`).
        let room = area.height() - m.u(0.5 + LIFT_GAP);
        // A row higher than what is left shows its top.
        let least = (top + h - room).min(top);
        let away = self.scroll_y.clamp(least, top.max(least)) - self.scroll_y;
        // As far as the edge came up at once, and a row that was out of sight glides in.
        let pushed = (was - area.height()).max(0.0);
        let step =
            pushed.max(away.abs() * crate::ui::anim::step(ui.ctx(), crate::ui::anim::PANEL_KEEP));
        if away.abs() <= step.max(1.0 / m.ppp()) {
            self.scroll_y += away;
        } else {
            self.scroll_y += step * away.signum();
        }
        let stands = self.split.f == self.split.target && was == area.height();
        self.lifting = (!stands || away != 0.0).then_some(area.height());
        if self.lifting.is_some() {
            ui.ctx().request_repaint();
        }
    }

    /// What a view change is told by.
    fn view(&self) -> (f64, f32, f32, Option<f32>) {
        (self.scroll_x, self.scroll_y, self.zoom, self.row_u)
    }

    /// The view the song stores (HEAD@296), applied on open in this order: zoom y, scroll y, zoom x, scroll x. The
    /// zooms are beats and rows a `unit` points ([`zoom_unit`]: U, or a device pixel), scroll x in beats, scroll y in
    /// rows. Each zoom goes through its clamp (zoom x also through the range/view cap, so a short song zooms in
    /// further) and is written back to the song at once, at f32 precision; each scroll is clamped by the view only,
    /// the song keeping it as stored until the view next moves. A zoom that is not a positive number reads as the
    /// default (0.01, 0.02 a device pixel), a scroll that is not finite as 0.
    fn restore_view(
        &mut self,
        stored: &mut [f64; 4],
        unit: f32,
        area: Rect,
        c: Content,
        m: &Metrics,
    ) {
        // The old song's fling or spring goes with it.
        self.scroller = Scroller::default();
        let [x, y, zoom_x, zoom_y] = *stored;
        let (ppp, unit) = (f64::from(m.ppp()), f64::from(unit));
        let zoom = |v: f64, default: f64| match v.is_finite() && v > 0.0 {
            true => v / unit,
            false => default * ppp,
        };
        let at = |v: f64| if v.is_finite() { v } else { 0.0 };
        let [mut ax, mut ay] = self.axes(area, c, m);
        ay.zoom = ay.clamp_zoom(zoom(zoom_y, 0.02));
        ay.range[1] = rows_range(c.rows, ay.zoom, m);
        ay.pos = at(y);
        ay = ay.clamped();
        // The range/view cap: no more than the whole range shows.
        ax.zoom_range[1] = ax.zoom_range[1].min(ax.range[1] / f64::from(ax.view.span()));
        ax.zoom = ax.clamp_zoom(zoom(zoom_x, 0.01));
        ax.pos = at(x);
        ax = ax.clamped();
        stored[2] = f64::from((ax.zoom * unit) as f32);
        stored[3] = f64::from((ay.zoom * unit) as f32);
        self.zoom = ((1.0 / ax.zoom) as f32 / m.u(BEAT_W)).log2();
        self.scroll_x = ax.pos;
        self.row_u = Some((1.0 / ay.zoom) as f32 / m.u(1.0));
        self.scroll_y = (ay.pos / ay.zoom) as f32;
    }

    /// A track row's height, in points.
    pub(crate) fn row_h(&self, m: &Metrics) -> f32 {
        m.u(self.row_u.unwrap_or(ROW_H))
    }

    /// The timeline of a grid whose left edge is at `grid_left`, scrolled and zoomed.
    fn axis(&self, grid_left: f32, m: &Metrics) -> TimeAxis {
        let beat_w = m.u(BEAT_W) * self.zoom.exp2();
        TimeAxis {
            origin: grid_left - self.scroll_x as f32 * beat_w,
            beat_w,
        }
    }

    /// Shows the add-channel popup if it is open, centred on `anchor`. Returns the pick.
    fn add_channel_popup(&mut self, ctx: &egui::Context, cx: &UiCtx) -> Option<AddChannelPick> {
        if !self.add_channel_open {
            return None;
        }
        let id = Id::new("add_channel_popup");
        let result = add_channel_menu::show(ctx, id, cx);
        if result.close {
            self.add_channel_open = false;
            // Nothing else triggers a frame to redraw without the popup, or with the new row.
            ctx.request_repaint();
        }
        result.selected
    }

    /// Shows the track menu if it is open. Returns its pick with the track; `Insert Channel` opens the add-channel
    /// popup at the same place instead ([`Self::insert_popup`]).
    fn track_menu(
        &mut self,
        ctx: &egui::Context,
        song: &Song,
        (screen, bottom): (Rect, f32),
        cx: &UiCtx,
    ) -> Option<(usize, usize, TrackOp)> {
        let (channel, lane, at) = self.track_menu?;
        let items = track_menu(song, channel, lane);
        let id = Id::new("track_menu");
        let result = match song.channels.get(channel) {
            // The app's look: a sheet from below under the track's name.
            Some(ch) if sheet::styled(cx) && !items.is_empty() => {
                let word = match ch.kind {
                    ChannelKind::Master => "Master".to_owned(),
                    _ => format!("Track {channel}"),
                };
                let head = sheet::Head {
                    title: &ch.name,
                    word: &word,
                    color: Some(channel_color(ch.hue, cx.theme).to_color32()),
                };
                let keys = crate::ui::track_menu::sheet_items(items.clone());
                sheet::actions(ctx, id, &keys, head, TrackOp::icon, bottom, cx)
            }
            _ => popup::show(ctx, id, at, screen, &items, cx),
        };
        if result.close || items.is_empty() {
            self.track_menu = None;
            ctx.request_repaint();
        }
        match result.selected? {
            TrackOp::InsertChannel => {
                self.insert = Some((channel, at));
                None
            }
            op => Some((channel, lane, op)),
        }
    }

    /// `Insert Channel`'s add-channel popup, while it is open. Returns the pick with the index it goes in at:
    /// the long-pressed channel's, so the new channel lands above it.
    fn insert_popup(&mut self, ctx: &egui::Context, cx: &UiCtx) -> Option<(usize, AddChannelPick)> {
        let (at, _) = self.insert?;
        let id = Id::new("insert_channel_popup");
        let result = add_channel_menu::show(ctx, id, cx);
        if result.close {
            self.insert = None;
            ctx.request_repaint();
        }
        result.selected.map(|kind| (at, kind))
    }

    /// The transport bar, its buttons in the slots of [`transport_slots`]. Sets REWIND's click, the navigation its
    /// buttons ask for (the transport's before any other), the `Undo` / `Redo` step and the SOLO CLIP click, and a tap
    /// on the CPU/RAM readout ([`ScreenActions::performance`]).
    fn transport(
        &mut self,
        ui: &mut egui::Ui,
        regions: &Regions,
        cx: &UiCtx,
        input: ScreenInput,
        actions: &mut ScreenActions,
    ) {
        let rect = regions.transport;
        let (c, m) = (&cx.theme.colors, cx.m);
        // Its `controlFill` is the keyboard panel's backdrop ([`keyboard::panel_backdrop`]).
        let text = c.text.to_color32();
        let top = rect.top() - regions.screen.top();
        // The pen gives way to the rack's steppers: with the rack open it is not shown (the clip editor below the
        // playlist keeps it).
        let rack_open = regions.rack_shows();
        let parts = BarParts {
            meters: input.settings.hardware_meters,
            solo: input.can_preview,
            pen: self.pen.is_some() && !rack_open,
            generate: matches!(input.view, View::PianoRoll(_)),
        };
        let slots = transport_slots(rect, top, parts, m);
        // What lies in the drawer shows and takes touches as far as it is open.
        let (whole, open) = (ui.clip_rect(), self.drawer_open());
        let drawer = slots.drawer.map(|d| (d, rect.with_max_y(d.bottom())));
        let place = |ui: &mut egui::Ui, slot: Rect| match drawer {
            Some((d, seen)) if d.contains(slot.center()) => {
                ui.set_clip_rect(whole.intersect(seen));
                ui.multiply_opacity(open);
            }
            _ => ui.set_clip_rect(whole),
        };
        let light = (input.tracks.iter().find(|t| t.channel == input.selected))
            .map_or(c.text, |t| channel_color(t.hue, cx.theme))
            .to_color32();
        widgets::gear::plate(ui.painter(), cx, rect, 0.0);
        for &seat in &slots.seats {
            ui.scope(|ui| {
                place(ui, seat);
                widgets::gear::glass(ui.painter(), cx, seat, m.u(0.26));
            });
        }
        if slots.drawer.is_some() {
            self.grip(ui, cx, rect);
        }
        let button = |ui: &mut egui::Ui, name: &str, slot, look: BarButton| {
            let look = BarButton { light, ..look };
            let id = Id::new(("transport", name));
            let response = ui
                .scope(|ui| {
                    place(ui, slot);
                    bar_button(ui, cx, id, slot, look)
                })
                .inner;
            // Felt as the finger goes down, not as it leaves (owner, 25.12.).
            if !look.disabled {
                crate::haptics::pressed(ui.ctx(), &response, crate::haptics::Kind::Key);
            }
            response
        };
        let mut nav = None;

        // The views. The narrow bar names all three; showing one closes the rack over it.
        if let Some(slot) = slots.song {
            let on = !rack_open && input.view != View::Mixer;
            let look = BarButton::icon(IconId::MidiClip).caption("SONG").lit(on);
            if button(ui, "song", slot, look).clicked() {
                nav = Some(match (rack_open, input.view) {
                    (true, View::Playlist) => Nav::Toggle(Overlay::Rack(input.selected)),
                    _ => Nav::Show(View::Playlist),
                });
            }
        }
        let mixer = BarButton::icon(IconId::Mixer)
            .caption("MIXER")
            .lit(input.view == View::Mixer && !(rack_open && slots.rack.is_some()));
        if button(ui, "mixer", slots.mixer, mixer).clicked() {
            nav = Some(Nav::Show(View::Mixer));
        }
        if let Some(slot) = slots.rack {
            let look = BarButton::icon(IconId::RackTab)
                .caption("RACK")
                .lit(rack_open);
            if button(ui, "rack", slot, look).clicked() {
                nav = Some(Nav::Toggle(Overlay::Rack(input.selected)));
            }
        }
        // The clip editor's button: the editor of the current clip shows in the keyboard's place (`clipEditorBelow`),
        // lit while it does.
        let clip_editor = BarButton::icon(IconId::PatternClip)
            .caption("EDITOR")
            .lit(input.settings.clip_editor_below);
        if button(ui, "clip_editor", slots.clip_editor, clip_editor).clicked() {
            actions.toggle_clip_editor = true;
        }
        // The automation view: lit while on. A tap flips it ([`ScreenActions::toggle_automation_view`]).
        let auto = BarButton::glyph("A").caption("AUTO").lit(self.a_view);
        if button(ui, "automation_view", slots.auto, auto).clicked() {
            crate::haptics::strong(ui.ctx());
            actions.toggle_automation_view = true;
        }
        // The sample browser (Tag 4): the library's samples, to drag onto the playlist and the drum lanes.
        let browser = BarButton::icon(IconId::SampleBrowser).caption("SAMPLES");
        if button(ui, "sample_browser", slots.browser, browser).clicked() {
            nav = Some(Nav::Toggle(Overlay::SampleBrowser));
        }
        // In an automation clip, beside the browser's button: the pen. A tap turns draw mode on or off; a long press
        // opens a small popup with `Stepped` (the stroke becomes steps), shown by a dot on the pen. Lit while drawing.
        if let (Some((draw, stepped)), Some(at)) = (self.pen, slots.pen) {
            let id = Id::new(("transport", "pen"));
            let (response, press) = ui
                .scope(|ui| {
                    place(ui, at);
                    let mut response = focus::interact(ui, at, id, Sense::click_and_drag());
                    let press = gesture::press(ui, &mut response, m, Vec2::length);
                    let look = BarButton::icon(IconId::Pencil).caption("DRAW").lit(draw);
                    paint_bar_button(ui, cx, &response, at, BarButton { light, ..look });
                    if stepped {
                        let dot = at.center() + vec2(0.3, -0.3) * at.width();
                        ui.painter().circle_filled(dot, m.u(0.14), light);
                    }
                    (response, press)
                })
                .inner;
            if press.long || response.secondary_clicked() {
                self.pen_menu = Some(pos2(at.center().x, at.top() - m.u(1.0)));
            } else if press.tap {
                actions.pen = Some(PenTap::Draw);
            }
        } else {
            self.pen_menu = None;
        }
        if let (Some(center), Some((_, stepped))) = (self.pen_menu, self.pen) {
            let items = [PopupItem {
                current: stepped,
                ..PopupItem::new(PenTap::Stepped, 0, 0, "Stepped")
            }];
            let result = popup::show(
                ui.ctx(),
                Id::new("pen_menu"),
                center,
                regions.screen,
                &items,
                cx,
            );
            if let Some(pick) = result.selected {
                actions.pen = Some(pick);
            }
            if result.close {
                self.pen_menu = None;
            }
        }
        // The navigator bar's switch (Tag 4), lit while the bar is on: it hides and shows the bar over the playlist.
        let switch = BarButton::icon(IconId::Navigator)
            .caption("MAP")
            .lit(input.settings.navigator_bar);
        if button(ui, "navigator", slots.navigator, switch).clicked() {
            actions.toggle_navigator = true;
        }
        // The steppers: with the rack open they move its active module one back or on; in the playlist they jump the
        // view one view-width left or right (the zoom and the rows stay), the next view starting where this one ends.
        // A tick says it was taken.
        let steps = rack_open || input.view == View::Playlist;
        if steps || slots.drawer.is_some() {
            for (name, slot, icon, caption, by) in [
                (
                    "step_prev",
                    slots.step_prev,
                    IconId::ChevronLeft,
                    "BACK",
                    -1,
                ),
                (
                    "step_next",
                    slots.step_next,
                    IconId::ChevronRight,
                    "NEXT",
                    1,
                ),
            ] {
                let look = BarButton::icon(icon).caption(caption).enabled(steps);
                if button(ui, name, slot, look).clicked() {
                    crate::haptics::strong(ui.ctx());
                    if rack_open {
                        actions.rack_step = by;
                    } else {
                        let (beats, max) = self.view_span;
                        self.scroll_x =
                            (self.scroll_x + f64::from(by) * beats).clamp(0.0, max.max(0.0));
                        self.scroller = Scroller::default();
                    }
                }
            }
        }
        let strip = BarButton::icon(IconId::KeyboardSettings)
            .caption("KEYS")
            .lit(regions.strip.height() > 0.0);
        if button(ui, "keyboard_settings", slots.keys, strip).clicked() {
            nav = Some(Nav::Toggle(Overlay::KeyboardSettings));
        }
        // PR #87: GENERATE (`IconId::Randomize`), in the piano roll only, at the scale room's right end: it opens the
        // roll's `Generate` panel.
        if let Some(at) = slots.generate {
            let look = BarButton::icon(IconId::Randomize).caption("GENERATE");
            actions.generate = button(ui, "generate", at, look).clicked();
        }
        if let Some(name) = input.scale_name {
            // No control: a tap there is a tap on the empty bar. Its room ends where GENERATE's starts.
            let font = m.font_id(FontSize::Pt8);
            let ink = text.gamma_multiply(SCALE_ALPHA);
            let room = match (slots.generate, slots.drawer) {
                (Some(at), None) => slots.scale.with_max_x(at.left()),
                _ => slots.scale,
            };
            ui.scope(|ui| {
                place(ui, room);
                let painter = ui.painter();
                widgets::truncated(painter, room, Align2::LEFT_CENTER, name, font, ink, 5);
            });
        }

        // Centre group: REC, REWIND, play, tempo, CONTROL.
        // REC: a plain arm toggle, hint `Arm recording`. Armed, its icon is in the record colour.
        let rec = bar_response(ui, Id::new(("transport", "REC")), slots.rec, false);
        crate::haptics::pressed(ui.ctx(), &rec, crate::haptics::Kind::Confirm);
        // A hold on REC opens the mode list (Touch / Latch / Write) instead of arming.
        if rec.is_pointer_button_down_on() && !self.rec_held {
            let since = ui.input(|i| i.time - i.pointer.press_start_time().unwrap_or(i.time));
            if since > 0.5 {
                self.rec_held = true;
                (self.rec_menu, self.rec_close_at) = (true, None);
                crate::haptics::play(ui.ctx(), crate::haptics::Kind::LongPress);
            }
        }
        if rec.clicked() && !std::mem::take(&mut self.rec_held) {
            crate::haptics::strong(ui.ctx());
            self.armed = !self.armed;
        }
        if self.rec_menu {
            self.rec_menu(ui, cx, slots.rec);
        }
        let look = BarButton::icon(IconId::Record).caption("REC");
        paint_bar_button(
            ui,
            cx,
            &rec,
            slots.rec,
            BarButton {
                light: RECORD_COLOR.to_color32(),
                ..look.ink(Some(RECORD_COLOR)).lit(self.armed)
            },
        );
        let armed = self.armed;
        rec.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, armed, "Arm recording")
        });
        let rewind = BarButton::icon(IconId::Rewind).caption("REWIND");
        // Like REC and Play, REWIND clicks under the finger (owner, day 13).
        if button(ui, "REWIND", slots.rewind, rewind).clicked() {
            crate::haptics::strong(ui.ctx());
            actions.rewind = true;
        }
        // Play: a raised key, lit and with a stop square while playing.
        let play = bar_response(ui, Id::new(("transport", "play")), slots.play, false);
        let feel = match self.playing {
            true => crate::haptics::Kind::Stop,
            false => crate::haptics::Kind::Play,
        };
        crate::haptics::pressed(ui.ctx(), &play, feel);
        if play.clicked() {
            crate::haptics::transport(ui.ctx(), !self.playing);
            self.playing = !self.playing;
        }
        let icon = if self.playing {
            IconId::Stop
        } else {
            IconId::Play
        };
        let look = BarButton {
            light,
            ..BarButton::icon(icon).lit(self.playing).raised()
        };
        paint_bar_button(ui, cx, &play, slots.play, look);
        let bpm = BarButton::default().caption("BPM");
        if button(ui, "BPM", slots.bpm, bpm).clicked() {
            nav = Some(Nav::Toggle(Overlay::TempoEditor));
        }
        let font = m.font_id(FontSize::Pt12);
        let bpm = transport_bpm_text(input.bpm);
        let tempo = content_rect(slots.bpm, true, m).center();
        (ui.painter()).text(tempo, Align2::CENTER_CENTER, bpm, font, text);
        let control = BarButton::icon(IconId::Knob).caption("CONTROL");
        if button(ui, "CONTROL", slots.control, control).clicked() {
            nav = Some(Nav::Toggle(Overlay::CtrlMenu));
        }

        // SOLO CLIP while the current track has a current clip: lit, and uncaptioned, while on.
        if input.can_preview {
            let on = input.preview.is_some();
            let solo = BarButton::icon(IconId::SoloClip).caption("SOLO").lit(on);
            actions.preview = button(ui, "SOLO CLIP", slots.solo, solo).clicked();
        }

        // Right: Undo and Redo always, greyed and deaf while there is nothing to step; the meters; ↘.
        let (can_undo, can_redo) = input.history;
        for (slot, name, icon, can, step) in [
            (slots.undo, "Undo", IconId::Undo, can_undo, Step::Undo),
            (slots.redo, "Redo", IconId::Redo, can_redo, Step::Redo),
        ] {
            let caption = if step == Step::Undo { "UNDO" } else { "REDO" };
            let look = BarButton::icon(icon).caption(caption).enabled(can);
            if button(ui, name, slot, look).clicked() {
                actions.step = Some(step);
            }
        }
        if let Some(slot) = slots.meters {
            let now = ui.input(|i| i.time);
            self.ram.poll(now);
            // The readout reads the memory on frames only.
            ui.ctx().request_repaint_after(Duration::from_secs(1));
            let tapped = ui.scope(|ui| {
                place(ui, slot);
                let (load, ram) = (self.meter.smoothed, self.ram.text());
                transport_extras::meters(ui.painter(), cx, slot, load, ram);
                let id = Id::new(("transport", "meters"));
                ui.interact(slot, id, Sense::click()).clicked()
            });
            if tapped.inner {
                self.performance_tap = true;
                nav = Some(Nav::Open(Overlay::MainMenu(MenuTab::Project)));
            }
        }
        // It only hides the keyboard panel, in every view; the `↖` brings it back. The view and the overlays stay.
        let hide = BarButton::icon(IconId::Hide).caption("HIDE");
        if button(ui, "hide", slots.hide, hide).clicked() {
            self.panel_hidden = true;
        }
        actions.nav = nav.or(actions.nav.take());
        transport_tips(ui, &slots, input.can_preview, self.playing);
    }

    /// The narrow bar's grip on its top edge: a tap opens and closes the drawer, as a pull on the bar does.
    fn grip(&mut self, ui: &mut egui::Ui, cx: &UiCtx, bar: Rect) {
        let m = cx.m;
        let at = pos2(bar.center().x, bar.top() + m.u(0.07));
        // All of the bar's upper edge takes the finger, a little over it too; the buttons lie on top of it.
        let hit = Rect::from_x_y_ranges(
            bar.x_range(),
            bar.top() - m.u(GRIP_OVER)..=bar.top() + m.u(GRIP_UNDER),
        );
        let id = Id::new(("transport", "drawer"));
        let grip = ui.interact(hit, id, Sense::click_and_drag());
        crate::ui::tooltip::tip(ui, hit, "More buttons", None);
        let to = match grip.drag_delta().y {
            _ if grip.clicked() => 1.0 - self.drawer.1,
            y if y < 0.0 => 1.0,
            y if y > 0.0 => 0.0,
            _ => self.drawer.1,
        };
        if to != self.drawer.1 {
            crate::haptics::expand(ui.ctx(), to > 0.0);
            self.drawer.1 = to;
            ui.ctx().request_repaint();
        }
        let line = Rect::from_center_size(at, vec2(m.u(1.5), m.u(0.09)));
        let strength = if grip.is_pointer_button_down_on() {
            0.9
        } else {
            0.4
        };
        let ink = widgets::gear::ink(cx, strength);
        ui.painter().rect_filled(line, line.height() / 2.0, ink);
    }
}

/// The transport's tooltips ([`crate::ui::tooltip::tip`]): each slot's control while it shows, with its keymap action.
/// `solo`: SOLO CLIP shows.
fn transport_tips(ui: &egui::Ui, slots: &TransportSlots, solo: bool, playing: bool) {
    let play = if playing { "Stop" } else { "Play" };
    let tips = [
        (Some(slots.browser), "Sample browser", None),
        (Some(slots.navigator), "Navigator bar", None),
        (Some(slots.mixer), "Main mixer", Some("showMainMixer")),
        (Some(slots.keys), "Keyboard settings", Some("kbdSettings")),
        (
            Some(slots.clip_editor),
            "Clip editor instead of the keyboard",
            None,
        ),
        (slots.pen, "Draw automation (long press: stepped)", None),
        (Some(slots.rec), "Record", Some("armRecord")),
        (Some(slots.rewind), "Rewind", Some("rewind")),
        (Some(slots.play), play, Some("play")),
        (Some(slots.bpm), "Tempo", Some("showTempo")),
        (Some(slots.control), "Recent control", None),
        (solo.then_some(slots.solo), "Solo clip", None),
        (Some(slots.undo), "Undo", Some("undo")),
        (Some(slots.redo), "Redo", Some("redo")),
        (
            Some(slots.hide),
            "Hide keyboard panel",
            Some("showTransport"),
        ),
    ];
    for (slot, label, action) in tips {
        if let Some(slot) = slot {
            crate::ui::tooltip::tip(ui, slot, label, action);
        }
    }
}

/// A transport button's look ([`bar_button`]).
#[derive(Clone, Copy, Default)]
struct BarButton<'a> {
    icon: Option<IconId>,
    caption: &'a str,
    lit: bool,
    /// The icon's colour instead of `text`.
    ink: Option<crate::theme::Rgba>,
    disabled: bool,
    /// A raised key even at rest (Play).
    raised: bool,
    /// The light of a lit key.
    light: Color32,
    /// A letter drawn in place of an icon (the automation button's A).
    glyph: &'a str,
}

impl<'a> BarButton<'a> {
    fn glyph(glyph: &'a str) -> Self {
        Self {
            glyph,
            ..Self::default()
        }
    }

    fn icon(icon: IconId) -> Self {
        Self {
            icon: Some(icon),
            ..Self::default()
        }
    }

    fn caption(self, caption: &'a str) -> Self {
        Self { caption, ..self }
    }

    fn lit(self, lit: bool) -> Self {
        Self { lit, ..self }
    }

    fn raised(self) -> Self {
        Self {
            raised: true,
            ..self
        }
    }

    fn ink(self, ink: Option<crate::theme::Rgba>) -> Self {
        Self { ink, ..self }
    }

    fn enabled(self, enabled: bool) -> Self {
        Self {
            disabled: !enabled,
            ..self
        }
    }
}

/// Where a transport button in `slot` centres its icon (or tempo) and lays out its caption: the
/// slot, lifted by [`CAPTION_LIFT`] when `captioned`.
fn content_rect(slot: Rect, captioned: bool, m: &Metrics) -> Rect {
    let lift = if captioned { m.u(CAPTION_LIFT) } else { 0.0 };
    slot.translate(vec2(0.0, -lift))
}

/// A transport button over `slot` ([`bar_response`], [`paint_bar_button`]).
fn bar_button(
    ui: &mut egui::Ui,
    cx: &UiCtx,
    id: Id,
    slot: Rect,
    look: BarButton,
) -> egui::Response {
    let response = bar_response(ui, id, slot, look.disabled);
    paint_bar_button(ui, cx, &response, slot, look);
    response
}

/// A transport button's input over `slot`: a click; while `disabled` its taps are taken and dropped (none reaches the
/// bar's tap toggle under it), and it is no focus target.
fn bar_response(ui: &mut egui::Ui, id: Id, slot: Rect, disabled: bool) -> egui::Response {
    if disabled {
        let mut response = ui.interact(slot, id, Sense::click());
        response.flags.remove(egui::response::Flags::CLICKED);
        response
    } else {
        focus::interact(ui, slot, id, Sense::click())
    }
}

/// A transport button's look over `slot`: its icon over its 6 pt caption. At rest it lies flat in its seat; pressed or lit
/// it is a raised key, lit with its light at the lower edge, which fades in and out. A hovering mouse (on `response`)
/// brightens it. Disabled, it is at α 0.25.
fn paint_bar_button(
    ui: &egui::Ui,
    cx: &UiCtx,
    response: &egui::Response,
    slot: Rect,
    look: BarButton,
) {
    use widgets::gear;
    let m = cx.m;
    let hover = !look.disabled && widgets::hovered(ui, response);
    let pressed = !look.disabled && response.is_pointer_button_down_on();
    let lit = ui
        .ctx()
        .animate_bool_with_time(response.id.with("lit"), look.lit, 0.12);
    let key = slot.shrink(m.u(if pressed { 0.09 } else { 0.05 }));
    let up = if look.raised || pressed { 1.0 } else { lit };
    if up > 0.0 {
        let mut painter = ui.painter().clone();
        painter.multiply_opacity(up);
        // Play stands out all the time, with nothing lit in it.
        let light = (lit > 0.0 && !look.raised).then_some(look.light);
        gear::raised(&painter, cx, key, light);
    } else {
        gear::rest(ui.painter(), cx, key);
    }
    // Dark on light metal is fainter than light on dark at the same strength.
    let alpha = match (look.disabled, crate::ui::contrast::on_light()) {
        (true, true) => 0.55,
        (true, false) => DISABLED_ALPHA,
        _ => 1.0,
    };
    let tone = |color: Color32| match hover {
        true => brighter(color, HOVER_GAIN).gamma_multiply(alpha),
        false => color.gamma_multiply(alpha),
    };
    // On, what stands on the key is lit from behind.
    let shining = gear::key_ink(cx, Some(look.light), 1.0);
    let ink = (look.ink)
        .map_or(gear::ink(cx, 0.95), crate::theme::Rgba::to_color32)
        .lerp_to_gamma(shining, lit);
    let captioned = !look.caption.is_empty();
    let content = content_rect(slot, captioned, m);
    if let Some(icon) = look.icon {
        let scale = if captioned { 0.86 } else { 1.0 };
        draw_icon(ui.painter(), content, icon, tone(ink), scale, m);
    }
    if look.glyph == deck::EDITOR_SIGN {
        // A screen with its lower part lit: what opens under the song.
        let (r, t) = (m.u(1.0), m.t().max(1.0 / m.ppp()));
        let frame = Rect::from_center_size(content.center(), vec2(0.78, 0.62) * r);
        let edge = egui::Stroke::new(1.5 * t, tone(ink));
        let low = Rect::from_min_max(
            pos2(frame.left() + 0.12 * r, frame.center().y + 0.03 * r),
            frame.max - vec2(0.12, 0.11) * r,
        );
        // One shape, so that it turns dark as one on light metal ([`crate::ui::contrast`]).
        let (round, middle) = (m.u(0.12), egui::StrokeKind::Middle);
        ui.painter().add(egui::Shape::Vec(vec![
            egui::epaint::RectShape::stroke(frame, round, edge, middle).into(),
            egui::epaint::RectShape::filled(low, m.u(0.04), tone(ink)).into(),
        ]));
    }
    if look.glyph == "A" {
        // The A is drawn as strokes, not text: clean at any size, whatever the font.
        let r = 0.36 * m.u(1.0);
        let c = content.center();
        let stroke = egui::Stroke::new(1.6 * m.t().max(1.0 / m.ppp()), tone(ink));
        let (apex, left, right) = (
            c + vec2(0.0, -r),
            c + vec2(-r * 0.86, r),
            c + vec2(r * 0.86, r),
        );
        let (bar_l, bar_r) = (left.lerp(apex, 0.36), right.lerp(apex, 0.36));
        let painter = ui.painter();
        painter.line_segment([left, apex], stroke);
        painter.line_segment([apex, right], stroke);
        painter.line_segment([bar_l, bar_r], stroke);
    }
    if captioned {
        let mid = content.center().y;
        let at = Rect::from_x_y_ranges(
            slot.x_range().shrink(m.u(0.04)),
            mid + m.u(0.42)..=mid + m.u(0.86),
        );
        let ink = tone(gear::ink(cx, 0.6).lerp_to_gamma(shining, lit));
        gear::label(
            ui.painter(),
            cx,
            at,
            Align2::CENTER_CENTER,
            look.caption,
            7,
            ink,
        );
    }
}

/// `color` with its RGB × `gain`, clamped, alpha unchanged.
fn brighter(color: Color32, gain: f32) -> Color32 {
    let [r, g, b, a] = color.to_srgba_unmultiplied();
    let up = |c: u8| (f32::from(c) * gain).round().min(255.0) as u8;
    Color32::from_rgba_unmultiplied(up(r), up(g), up(b), a)
}

/// The pitch and mod wheels show: the `showWheels` setting is on, the keys area is over 3.25 U tall, and the keys are a
/// piano or the chord keyboard, not the pads or the sample row.
fn wheels_shown(input: ScreenInput, keys: Rect, m: &Metrics) -> bool {
    input.settings.show_wheels
        && keys.height() > m.u(keyboard::TWO_ROWS_MIN)
        && !input.pads
        && input.sample_row.is_none()
}

/// R: the right group's inset from the panel's right edge, 3.75 U while the panel's top is less than 1.5 U from the
/// screen's (the logo corner is beside it), else 0. The left group's matching inset L needs a window with a top margin,
/// which the app's windows never have, so it is always 0.
fn right_inset(top: f32, m: &Metrics) -> f32 {
    if top < m.u(1.5) { m.u(3.75) } else { 0.0 }
}

/// Whether a transport bar `w` wide whose top is `top` points below the screen's is the narrow one: one row of the main
/// buttons over a drawer with the others. The wide one holds them all: its left group needs two slots left of REC
/// (w ≥ 9 b), the right group the 0.5 U gap, SOLO CLIP and n slots right of CONTROL, n = 4 with the CPU/RAM `meters`,
/// else 3 (w ≥ (7 + 2n)·b + 1 U + 2R).
pub fn bar_narrow(w: f32, top: f32, meters: bool, m: &Metrics) -> bool {
    let b = m.u(SLOT_W);
    let n = if meters { 4.0 } else { 3.0 };
    let right = (7.0 + 2.0 * n) * b + m.u(1.0) + 2.0 * right_inset(top, m);
    w < 9.0 * b || w < right
}

/// The transport bar's height in U without its drawer ([`bar_narrow`]).
pub fn bar_height(w: f32, top: f32, meters: bool, m: &Metrics) -> f32 {
    match bar_narrow(w, top, meters, m) {
        true => NARROW_H,
        false => TRANSPORT_H,
    }
}

/// Where the recent control's menu opens: over CONTROL in the wide `bar`, over the middle of the narrow one.
fn ctrl_rect(bar: Rect, m: &Metrics) -> Rect {
    match bar.height() > m.u(TRANSPORT_H) * 1.1 {
        true => Rect::from_center_size(bar.center(), Vec2::splat(m.u(SLOT_W))),
        false => transport_slot(bar, CTRL_SLOT, m),
    }
}

/// What shows in the transport bar only at times ([`transport_slots`]).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BarParts {
    /// The CPU/RAM setting.
    pub meters: bool,
    /// The current track has a current clip.
    pub solo: bool,
    /// An automation clip is open: the pen.
    pub pen: bool,
    /// The piano roll shows.
    pub generate: bool,
}

/// The transport bar's slots, and the room left for the scale name.
#[derive(Clone, Debug, PartialEq)]
pub struct TransportSlots {
    /// The narrow bar's views beside the mixer: the playlist and the rack. The wide one has the rack's tab instead.
    pub song: Option<Rect>,
    pub rack: Option<Rect>,
    /// The sample browser's button.
    pub browser: Rect,
    /// The navigator bar's switch.
    pub navigator: Rect,
    pub mixer: Rect,
    pub keys: Rect,
    /// The clip editor's button (`clipEditorBelow`).
    pub clip_editor: Rect,
    /// The automation view's button.
    pub auto: Rect,
    /// The pen (draw mode; a long press opens its `Stepped` popup), in an automation clip only, and in the wide bar only
    /// where the room up to REC holds it.
    pub pen: Option<Rect>,
    /// The scale name's room.
    pub scale: Rect,
    /// GENERATE (PR #87), in the piano roll only; none when the wide bar's scale room is narrower than a slot.
    pub generate: Option<Rect>,
    pub rec: Rect,
    pub rewind: Rect,
    pub play: Rect,
    pub bpm: Rect,
    pub control: Rect,
    /// The steppers: the rack's active module, or the playlist's view, one back or on.
    pub step_prev: Rect,
    pub step_next: Rect,
    pub solo: Rect,
    pub undo: Rect,
    pub redo: Rect,
    /// CPU over RAM, with the meters on.
    pub meters: Option<Rect>,
    /// ↘, which hides the panel.
    pub hide: Rect,
    /// The seats the buttons lie in.
    pub seats: Vec<Rect>,
    /// The narrow bar's drawer: its slots over `drawer`'s bottom edge are seen as far as it is open.
    pub drawer: Option<Rect>,
}

/// The slots of the transport `bar`, whose top is `top` points below the screen's.
/// - Wide ([`TRANSPORT_H`] tall), each b × b (b = 1.75 U): the centre group REC, REWIND, Play, BPM, CONTROL from the bar's
///   centre − 2.5 b, Play centred, between the steppers; Mixer, the keyboard settings, the clip editor's button, the sample
///   browser's and the A (then the pen) at the left, the scale name up to REC; SOLO CLIP 0.5 U right of CONTROL; the
///   navigator's switch, Undo, Redo, CPU/RAM and ↘ right-aligned to the right edge − R ([`right_inset`]).
/// - Narrow: the bottom [`NARROW_H`] has the three groups used all the time: the views, REC / REWIND / Play, tempo / Undo.
///   What the bar is taller than that is the open drawer, with every other button in one row under the scale name.
pub fn transport_slots(bar: Rect, top: f32, parts: BarParts, m: &Metrics) -> TransportSlots {
    match bar.height() > m.u(TRANSPORT_H) * 1.1 {
        true => narrow_slots(bar, parts, m),
        false => wide_slots(bar, top, parts, m),
    }
}

/// `n` slots side by side in `seat`, by their `weights`.
fn seat_slots<const N: usize>(seat: Rect, weights: [f32; N], m: &Metrics) -> [Rect; N] {
    let rects = widgets::gear::key_rects(seat.shrink(m.u(0.04)), &weights);
    std::array::from_fn(|i| rects[i])
}

fn narrow_slots(bar: Rect, parts: BarParts, m: &Metrics) -> TransportSlots {
    let main = bar.with_min_y(bar.bottom() - m.u(NARROW_H));
    let drawer = main.translate(vec2(0.0, -m.u(DRAWER_H)));
    let drawer = drawer.with_max_y(main.top());
    let (side, gap) = (m.u(0.2), m.u(0.2));
    let row = main.shrink2(vec2(side, m.u(0.14)));
    // The groups by the weights of their keys, Play the widest.
    const PLAY_W: f32 = 1.7;
    let unit = (row.width() - 2.0 * gap) / (7.0 + PLAY_W);
    let views = row.with_max_x(row.left() + 3.0 * unit);
    let run = Rect::from_min_size(
        pos2(views.right() + gap, row.top()),
        vec2((2.0 + PLAY_W) * unit, row.height()),
    );
    let tail = row.with_min_x(run.right() + gap);
    let [song, mixer, rack] = seat_slots(views, [1.0; 3], m);
    let [rec, rewind, play] = seat_slots(run, [1.0, 1.0, PLAY_W], m);
    let [bpm, undo] = seat_slots(tail, [1.0; 2], m);
    let (names, seat) = drawer.split_top_bottom_at_y(drawer.top() + m.u(0.42));
    let seat = seat.shrink2(vec2(side, 0.0));
    let count = [true; 10]
        .into_iter()
        .chain([parts.solo, parts.pen, parts.generate, parts.meters]);
    let count = count.filter(|&on| on).count();
    let rects = widgets::gear::key_rects(seat.shrink(m.u(0.04)), &vec![1.0; count]);
    let mut rects = rects.into_iter();
    let mut next = || rects.next().unwrap_or(Rect::NOTHING);
    let (redo, auto, keys, browser) = (next(), next(), next(), next());
    let (clip_editor, navigator, step_prev, step_next) = (next(), next(), next(), next());
    let control = next();
    let solo = if parts.solo { next() } else { control };
    let pen = parts.pen.then(&mut next);
    let generate = parts.generate.then(&mut next);
    let hide = next();
    let meters = parts.meters.then(&mut next);
    TransportSlots {
        song: Some(song),
        rack: Some(rack),
        browser,
        navigator,
        mixer,
        keys,
        clip_editor,
        auto,
        pen,
        scale: names.shrink2(vec2(m.u(0.5), 0.0)),
        generate,
        rec,
        rewind,
        play,
        bpm,
        control,
        step_prev,
        step_next,
        solo,
        undo,
        redo,
        meters,
        hide,
        seats: vec![views, run, tail, seat],
        drawer: Some(drawer),
    }
}

fn wide_slots(bar: Rect, top: f32, parts: BarParts, m: &Metrics) -> TransportSlots {
    let b = m.u(SLOT_W);
    let slot = |left: f32| Rect::from_min_size(pos2(left, bar.top()), Vec2::splat(b));
    let centre = |i: f32| transport_slot(bar, i, m);
    let right = bar.right() - right_inset(top, m);
    let hide = slot(right - b);
    let meters = parts.meters.then(|| slot(hide.left() - b));
    let redo = slot(meters.unwrap_or(hide).left() - b);
    let undo = slot(redo.left() - b);
    let control = centre(CTRL_SLOT);
    let solo = slot(control.right() + m.u(0.5));
    let (mixer, keys) = (slot(bar.left()), slot(bar.left() + b));
    let clip_editor = slot(bar.left() + 2.0 * b);
    let browser = slot(bar.left() + 3.0 * b);
    let rec = centre(0.0);
    let navigator = slot(undo.left() - b);
    let auto = slot(browser.right());
    let pen = parts
        .pen
        .then(|| slot(auto.right()))
        .filter(|at| at.right() <= rec.left());
    let scale_start = pen.unwrap_or(auto).right();
    let scale = Rect::from_x_y_ranges(scale_start..=rec.left().max(scale_start), bar.y_range());
    let generate = (parts.generate && scale.width() >= b).then(|| slot(scale.right() - b));
    let (step_prev, step_next) = (centre(-1.0), centre(5.0));
    let seat = |from: Rect, to: Rect| from.union(to).shrink2(vec2(m.u(0.03), m.u(0.06)));
    TransportSlots {
        song: None,
        rack: None,
        browser,
        navigator,
        mixer,
        keys,
        clip_editor,
        auto,
        pen,
        scale,
        generate,
        rec,
        rewind: centre(1.0),
        play: centre(2.0),
        bpm: centre(3.0),
        control,
        step_prev,
        step_next,
        solo,
        undo,
        redo,
        meters,
        hide,
        seats: vec![
            seat(mixer, pen.unwrap_or(auto)),
            seat(rec, control),
            seat(navigator, hide),
        ],
        drawer: None,
    }
}

/// Slot `i` of the transport's centre group in its row `rect`: REC is 0, play 2, CONTROL 4.
fn transport_slot(rect: Rect, i: f32, m: &Metrics) -> Rect {
    let slot_w = m.u(SLOT_W);
    let left = rect.center().x + (i - 2.5) * slot_w;
    Rect::from_x_y_ranges(left..=left + slot_w, rect.y_range())
}

/// The song scale's name in the bar: the short root name and the scale, e.g. `G Minor Natural`, while the project
/// scale is not Chromatic.
pub fn scale_name(song: &Song) -> Option<String> {
    use crate::ui::keyboard_settings::{CHROMATIC, SCALES, scale_from_stored};
    let scale = scale_from_stored(song.key_scale);
    (scale != CHROMATIC).then(|| {
        let root = keyboard::key_name(song.key_root.rem_euclid(12) as u8, false, false);
        format!("{root} {}", SCALES[scale])
    })
}

/// One drawn frame of the header column's expansion `c` toward `t`.
fn column_step(c: f32, t: f32) -> f32 {
    let c = c + COLUMN_RATE * (t - c);
    if (c - t).abs() < COLUMN_SNAP { t } else { c }
}

/// A beat narrower than this (U) folds the track heads, one as wide as the other opens them again.
const FAR_OUT: f32 = 0.3;
const FAR_IN: f32 = 0.4;

/// The playlist's head: the row of the song's parts, the loop band's and the time marks', in U.
const PARTS_H: f32 = 0.72;
const LOOP_H: f32 = 0.78;
const MARKS_H: f32 = 1.35;

/// The height in points of the playlist's head with the rows `rows` (U), cut to whole device pixels.
fn rows_h(rows: [f32; 3], m: &Metrics) -> f32 {
    (rows.iter().sum::<f32>() * m.u_px()).trunc() / m.ppp()
}

/// The classic head's height.
#[cfg(test)]
pub(crate) fn head_h(m: &Metrics) -> f32 {
    rows_h([PARTS_H, LOOP_H, MARKS_H], m)
}

/// The tick a playing song sounds at, smooth ([`crate::audio_link::AudioLink::playhead_lead`]).
fn follow_tick(audio: Option<&OutputSnapshot>, playing: bool, lead: i64) -> Option<f64> {
    (audio.filter(|_| playing)).map(|s| s.transport_tick.saturating_add_signed(lead) as f64)
}

/// The light a playing playhead at `x` draws behind it over `grid`, at `strength` 0…1.
pub(crate) fn playhead_trail(grid: Rect, x: f32, strength: f32, cx: &UiCtx) -> egui::Shape {
    // One soft fall in many narrow bands: it is steepest at the line and runs out without an edge. The bands' colours are
    // spread by a hair from one to the next row, so that no step of the screen's 256 shades reads as a line.
    let (w, m) = (cx.m.u(TRAIL_W), cx.m);
    let text = cx.theme.colors.text.to_color32();
    let mut mesh = egui::Mesh::default();
    let bands = 32;
    let rows = ((grid.height() / m.u(0.5)).ceil() as u32).max(1);
    for j in 0..=rows {
        let y = grid.top() + grid.height() * j as f32 / rows as f32;
        for i in 0..=bands {
            let t = i as f32 / bands as f32;
            let at = x - w * (1.0 - t);
            let dither = if (i + j) % 2 == 0 { 0.4 } else { -0.4 };
            let alpha = 255.0 * TRAIL_LIGHT * strength * t * t * (0.35 + 0.65 * t);
            let shade = if i == 0 {
                0.0
            } else {
                (alpha + dither).max(0.0)
            };
            let color = text.gamma_multiply(shade / 255.0);
            mesh.colored_vertex(pos2(at, y), color);
        }
    }
    let n = bands + 1;
    for j in 0..rows {
        for i in 0..bands {
            let a = j * n + i;
            mesh.add_triangle(a, a + 1, a + n);
            mesh.add_triangle(a + 1, a + n, a + n + 1);
        }
    }
    egui::Shape::mesh(mesh)
}

/// The keys' own rect where the panel shows `keyboard` of them: while they slide in or out they reach below the screen.
pub(crate) fn keys_body(ctx: &egui::Context, keyboard: Rect) -> Rect {
    let hidden = ctx.data(|d| d.get_temp::<f32>(Id::new("keys under the edge")));
    keyboard.with_max_y(keyboard.bottom() + hidden.unwrap_or(0.0))
}

/// How far the playhead's light reaches back, in U.
const TRAIL_W: f32 = 2.4;
/// How bright that light is at the playhead: a hint, not a beam (owner, 25.12.).
const TRAIL_LIGHT: f32 = 0.11;

/// The keys in the head's `rail`: Snap over the one that adds a track, of one size.
fn corner_keys(rail: Rect, m: &Metrics) -> (Rect, Rect) {
    let room = rail.shrink(m.u(0.06));
    let (top, bottom) = room.split_top_bottom_at_fraction(0.5);
    let gap = m.u(0.03);
    (
        top.with_max_y(top.bottom() - gap),
        bottom.with_min_y(bottom.top() + gap),
    )
}

/// The one rail both keys sit in: as far from the column's left as from its right, where it is clear of the playhead's
/// handle at the song's start, and clear of a rounded corner of the window `screen`.
fn corner_rail(corner: Rect, screen: Rect, m: &Metrics) -> Rect {
    crate::corners::fit(corner.shrink2(vec2(m.u(0.2), m.u(0.12))), screen, m)
}

/// The grid's size on the Snap key: the fixed one, or what Auto comes to at this zoom.
pub(crate) fn grid_name(size: GridSize, auto: f64) -> String {
    if size != GridSize::Auto {
        return size.label();
    }
    let whole = 4.0 * f64::from(PPQ);
    match whole / auto {
        n if n >= 1.0 => format!("1/{}", n.round()),
        n => format!("{} bars", (1.0 / n).round()),
    }
}

/// What the playlist scrolls over: the track rows, the song's end in beats ([`song_end_beats`]) and d = TDIV byte 0.
#[derive(Clone, Copy, Debug)]
struct Content {
    /// In full rows: a collapsed track's is [`COLLAPSED_ROW`] of one.
    rows: f64,
    end: f64,
    d: u8,
}

/// The playlist's time zoom limits in beats a point: 0.04/d … 48/d beats a U, d = TDIV byte 0 (0 read as 1), so a beat
/// is d/48 U … 25·d U wide. ([`MainScreen::axes`] lets zoomMax show the whole song too; the song's open also caps it
/// at range/view width, only there: [`MainScreen::restore_view`].)
fn time_zoom(d: u8, m: &Metrics) -> [f64; 2] {
    let du = f64::from(d.max(1)) * f64::from(m.u(1.0));
    [1.0 / (25.0 * du), 48.0 / du]
}

/// The points a unit of the song's stored view zooms spans: U, or a device pixel while they are per pixel (a song the
/// app has not converted, [`crate::song::Song::zooms_to_units`]).
fn zoom_unit(file: &crate::song::SongFileState, m: &Metrics) -> f32 {
    match file.zooms_per_u() {
        true => m.u(1.0),
        false => 1.0 / m.ppp(),
    }
}

/// The rows' scroll range, in rows (`zoom` rows a point): every row, then the room for the `+`.
fn rows_range(rows: f64, zoom: f64, m: &Metrics) -> f64 {
    rows + f64::from(m.u(ADD_ROOM)) * zoom
}

#[cfg(test)]
/// Height of everything the track area scrolls: all rows (`row_h` points each), then room for the `+`.
fn content_height(rows: usize, row_h: f32, m: &Metrics) -> f32 {
    rows as f32 * row_h + m.u(ADD_ROOM)
}

/// The rows (of `count`, each `row_h` tall) that touch a view `view_h` tall scrolled by `offset`.
fn visible_rows(offset: f32, view_h: f32, row_h: f32, count: usize) -> Range<usize> {
    let first = (offset / row_h).floor().max(0.0) as usize;
    let end = ((offset + view_h) / row_h).ceil().max(0.0) as usize;
    first.min(count)..end.min(count)
}

/// Top edge of row `index` when the rows (`row_h` points each) are scrolled by `offset`.
#[cfg(test)]
fn row_top(area: Rect, offset: f32, index: usize, row_h: f32) -> f32 {
    area.top() - offset + index as f32 * row_h
}

/// A folded group's lane: a quiet preview of where its members have clips, one thin stripe per member track in the
/// member's colour, as bars over the group's own lane (at most [`PREVIEW_STRIPES`] stripes).
fn group_previews(
    ui: &egui::Ui,
    app: &AppCtx,
    tracks: &[TrackRow],
    lanes: &[(usize, usize, Rect)],
    grid: Rect,
    axis: TimeAxis,
) {
    let painter = ui.painter().with_clip_rect(grid);
    for &(channel, lane, rect) in lanes {
        let folded = tracks.iter().any(|t| {
            (t.channel, t.lane) == (channel, lane)
                && matches!(t.group, GroupRole::Header { folded: true, .. })
        });
        let Some(g) = folded
            .then(|| app.song.group_of_bus(app.song.channels[channel].id))
            .flatten()
        else {
            continue;
        };
        let stripes: Vec<(&crate::song::Lane, f32)> = (app.song.groups[g].members.iter())
            .filter_map(|&id| app.song.channels.iter().find(|c| c.id == id))
            .flat_map(|c| c.lanes.iter().map(move |l| (l, c.hue)))
            .filter(|(l, _)| !l.clips.is_empty())
            .take(PREVIEW_STRIPES)
            .collect();
        if stripes.is_empty() {
            continue;
        }
        let body = rect.shrink2(vec2(0.0, rect.height() * 0.14));
        let h = body.height() / stripes.len() as f32;
        for (k, (l, hue)) in stripes.iter().enumerate() {
            let small = crate::ui::sheet::styled(&app.cx);
            let ink = channel_color(*hue, app.cx.theme).to_color32();
            let (top, bottom) = (body.top() + h * k as f32, body.top() + h * (k + 1) as f32);
            let gap = (h * 0.18).min(2.0);
            for clip in &l.clips {
                let r = crate::ui::clips::clip_rect(clip, rect, axis);
                let bar = Rect::from_x_y_ranges(r.x_range(), top + gap..=bottom - gap);
                if small {
                    crate::ui::clips::paint_small(&painter, &app.cx, clip, *hue, bar);
                    continue;
                }
                painter.rect_filled(bar, h * 0.25, ink.gamma_multiply(0.85));
            }
        }
    }
}

/// Most stripes a folded group's preview shows.
const PREVIEW_STRIPES: usize = 6;

/// The join ring: a faint circle of radius `r` about `c` with an arc over it, `f` (0 to 1) of the way round from the
/// top, in the accent colour; full, a release joins the group.
fn join_ring(ui: &egui::Ui, c: Pos2, r: f32, f: f32) {
    let accent = crate::ui::widgets::gear::hue(crate::theme::Tint::Sky);
    let w = r * 0.22;
    let painter = ui.painter();
    painter.circle_stroke(c, r, egui::Stroke::new(w, Color32::from_white_alpha(50)));
    let n = 32;
    let points: Vec<Pos2> = (0..=((n as f32 * f) as usize))
        .map(|k| {
            let a = -std::f32::consts::FRAC_PI_2 + k as f32 / n as f32 * std::f32::consts::TAU;
            c + vec2(a.cos(), a.sin()) * r
        })
        .collect();
    if points.len() > 1 {
        painter.add(egui::Shape::line(points, egui::Stroke::new(w, accent)));
    }
}

/// The bars of the add-channel plus centred on `center`: horizontal, then vertical. A plain plus with no ring,
/// [`PLUS_LEN`] long and `t` thick, on whole pixels; the length takes the stroke's parity so the arms are equal.
fn plus_bars(center: Pos2, m: &Metrics) -> [Rect; 2] {
    let ppp = m.ppp();
    let t = m.t() * ppp;
    let arm = ((m.u(PLUS_LEN) * ppp - t) / 2.0).round();
    // The square where the bars cross, in device pixels.
    let cross = Rect::from_min_size(
        (center * ppp - Vec2::splat(t / 2.0)).round(),
        Vec2::splat(t),
    );
    [cross.expand2(vec2(arm, 0.0)), cross.expand2(vec2(0.0, arm))].map(|r| r / ppp)
}

/// The show-keyboard `↖`'s 1.5 U disc on `screen`: its right edge 0.6 U from the screen's, its bottom 0.2 U above it.
/// The rack tab's pill in `regions` at `place` (`Settings::rack_tab_place`; [`rack_tab`](crate::ui::rack::rack_tab)):
/// no lower than the transport bar, or than the `↖` in the corner under it while the panel is hidden (the bar off
/// screen, #114). The open rack's collapse tab sits at its height.
pub fn rack_tab_pill(regions: &Regions, place: f32, m: &Metrics) -> Rect {
    let floor = match regions.transport.top() < regions.screen.bottom() {
        true => regions.area.bottom(),
        false => show_keys_disc(regions.screen, m).top(),
    };
    crate::ui::rack::rack_tab(regions.screen, regions.area, floor, m.u(1.0), place)
}

fn show_keys_disc(screen: Rect, m: &Metrics) -> Rect {
    let corner = screen.right_bottom();
    Rect::from_min_max(
        corner - vec2(m.u(CORNER_W), m.u(1.7)),
        corner - vec2(m.u(0.6), m.u(0.2)),
    )
}

/// A zero-size rect at `p`, to centre an icon on a point.
/// A floating panel button ([`floating_button`]: the logo, the rack tab) of `shape`, rounded to a circle or a pill,
/// sensing `hit`, with its icon `icon` in `ink` at scale 1, centred.
fn open_panel_button(
    ui: &mut egui::Ui,
    id: Id,
    (shape, hit): (Rect, Rect),
    (icon, ink): (IconId, Color32),
    cx: &UiCtx,
) -> egui::Response {
    let r = shape.width().min(shape.height()) / 2.0;
    let response = floating_button(ui, cx, id, shape, r, hit);
    draw_icon(ui.painter(), shape, icon, ink, 1.0, cx.m);
    response
}

/// Paints the grid of `axis` over `rect` from `grid_left` on, and the rows of `tracks`, each from its top edge, in it
/// (rows above or below the rect are clipped by the painter, so a scrolled caller passes just the visible rows). The
/// header column left of it is [`mini_mixer::show`]'s.
/// - The empty grid lies a shade deeper than the rows; the `current` track's row is lit. A device pixel stays free under
///   each row.
/// - Every second group of [`GROUP_BARS`] bars is a touch lighter, over the rows and below them, so that the song's
///   length reads at a glance.
/// - The lines go down over the whole grid, fainter the finer they are: bars, beats, and the marks at least 0.6 U apart
///   (the drum free grid's [`marks`](crate::ui::drum_grid::edit::marks)), or at the grid `size` ([`grid_lines`], #53).
fn paint_track_rows(
    painter: &Painter,
    rect: Rect,
    grid_left: f32,
    tracks: &[(TrackRow, f32)],
    axis: TimeAxis,
    (sig, row_h, current, size): (TimeSig, f32, Option<(usize, usize)>, GridSize),
    cx: &UiCtx,
) {
    let UiCtx { theme, m } = *cx;
    let c = &theme.colors;
    let bg = c.background.to_color32();
    let mix = widgets::gear::mix;
    painter.rect_filled(rect, 0.0, bg);
    let px = 1.0 / m.ppp();
    let grid = rect.with_min_x(grid_left.max(axis.x(0.0)));
    let painter = &painter.with_clip_rect(painter.clip_rect().intersect(grid));
    painter.rect_filled(grid, 0.0, mix(bg, c.control_fill.to_color32(), 0.4));
    for &(ref track, top) in tracks {
        let lane = Rect::from_x_y_ranges(grid.x_range(), top..=top + row_h * track.rows());
        painter.rect_filled(lane, 0.0, bg);
        let fill = match current == Some((track.channel, track.lane)) {
            true => c.module_fill,
            false => c.control_fill,
        };
        let lane = lane.with_max_y(lane.bottom() - px);
        painter.rect_filled(lane, 0.0, fill.to_color32());
    }
    let (t0, t1) = (axis.tick(grid.left()), axis.tick(grid.right()));
    let group = f64::from(PPQ * sig.bar_beats() * GROUP_BARS);
    let mut k = (t0 / group).floor() as i64 | 1;
    while (k as f64) * group < t1 {
        let x = axis.x(k as f64 * group)..=axis.x((k + 1) as f64 * group);
        let band = Rect::from_x_y_ranges(x, grid.y_range());
        painter.rect_filled(band, 0.0, widgets::gear::ink(cx, 0.035));
        k += 2;
    }
    for (tick, w) in grid_lines(t0, t1, axis.beat_w, m.u(1.0), sig, MARK_GAP, size) {
        let x = m.round_px(axis.x(tick)) - (w / 2.0).floor() * px;
        // 4 px a bar, 2 a beat, 1 finer.
        let strength = match w {
            w if w >= 4.0 => 1.0,
            w if w >= 2.0 => 0.6,
            _ => 0.35,
        };
        let line = Rect::from_x_y_ranges(x..=x + (w - 1.0).max(1.0) * px, grid.y_range());
        painter.rect_filled(line, 0.0, widgets::gear::grid(cx, bg, strength));
    }
}

/// Centre of the empty song's big `+`: on the centre of the whole `screen`, not of the playlist, so the open rack never
/// moves it, midway between the master's row (its bottom `rows_bottom`) and the bottom of `track_area`.
fn first_track_center(screen: Rect, track_area: Rect, rows_bottom: f32) -> Pos2 {
    pos2(screen.center().x, (rows_bottom + track_area.bottom()) / 2.0)
}

/// So many bars of the grid make a light or a dark group.
const GROUP_BARS: u32 = 4;

/// The armed multitrack dot of `header`: its centre and radius.
pub(crate) fn armed_dot(header: Rect, m: &Metrics) -> (Pos2, f32) {
    (
        header.left_top() + Vec2::splat(m.u(ARMED_DOT_AT)),
        m.u(ARMED_DOT_R),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio_link::AudioLink;
    use crate::metrics::DEFAULT_UI_SCALE;
    use crate::project_files::ProjectFiles;
    use crate::project_files::mem::MemFiles;
    use crate::song::{Event, LaneKind, Song, SynthKind};
    use crate::theme::{Rgba, theme_by_id};
    use crate::ui::clips::ClipRef;
    use crate::ui::clips::Part;
    use crate::ui::offscreen::Offscreen;
    use crate::ui::views::{AppCtx, SongEdit};

    thread_local! {
        /// The transport plays at this song tick with Settings `Continuous scrolling during playback` on, in [`frame`].
        static FOLLOW: std::cell::Cell<Option<u64>> = const { std::cell::Cell::new(None) };
        /// The rig shows the navigator bar (it lies over the clips' bottom edge, so most tests leave it off).
        static NAVIGATOR: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
        /// Files in the user folder, in [`frame`]: (path, bytes).
        static USER_FILES: std::cell::RefCell<Vec<(&'static str, Vec<u8>)>> =
            const { std::cell::RefCell::new(Vec::new()) };
    }

    /// The steppers sit beside the centre group: ◀ right before REC, ▶ right after CONTROL, one slot each, in a row.
    #[test]
    fn the_steppers_sit_beside_rec_and_control() {
        let m = Metrics::from_pixels_per_point(1.0, DEFAULT_UI_SCALE);
        let bar = Rect::from_min_size(pos2(0.0, 700.0), vec2(m.u(30.0), m.u(TRANSPORT_H)));
        let slots = transport_slots(bar, 700.0, BarParts::default(), &m);
        assert_eq!(slots.step_prev.right(), slots.rec.left());
        assert_eq!(slots.step_next.left(), slots.control.right());
        assert_eq!(slots.step_prev.top(), slots.rec.top());
        assert_eq!(slots.step_prev.size(), slots.rec.size());
    }

    #[test]
    fn each_channel_gets_its_last_keyboard_view_back() {
        let mut screen = MainScreen::default();
        let a = keyboard::KeyView {
            left: 40.0,
            white_w: 3.0,
        };
        let b = keyboard::KeyView {
            left: 10.0,
            white_w: 1.5,
        };
        screen.keys_for(Some(1));
        screen.keys_view = a;
        screen.keys_for(Some(2));
        assert_eq!(screen.keys_view, a, "never current: the view as it stands");
        screen.keys_view = b;
        screen.keys_for(Some(1));
        assert_eq!(screen.keys_view, a);
        screen.keys_for(Some(1));
        assert_eq!(screen.keys_view, a, "still current: nothing moves");
        screen.keys_for(Some(2));
        assert_eq!(screen.keys_view, b);
    }

    #[test]
    fn icons_follow_the_kind() {
        let icon = |kind: ChannelKind| kind_icon(kind) as u8;
        assert_eq!(icon(ChannelKind::Master), 0);
        assert_eq!(icon(ChannelKind::Drums), 1);
        assert_eq!(icon(ChannelKind::Instrument), 2);
        assert_eq!(icon(ChannelKind::Rack), 2);
        assert_eq!(icon(ChannelKind::Synth(SynthKind::SuperSaw)), 2);
        assert_eq!(icon(ChannelKind::AudioClip), 21);
        assert_eq!(icon(ChannelKind::AudioRecord), 22);
        assert_eq!(icon(ChannelKind::EffectTrack), 44);
    }

    #[test]
    fn a_narrow_bar_has_the_main_keys_over_a_drawer_with_every_other_one() {
        let m = Metrics::from_pixels_per_point(1.0, DEFAULT_UI_SCALE);
        let (u, low) = (m.u(1.0), 300.0);
        // With the meters: 27.25 U; without: 23.75 U; and 9 b for the left group.
        assert!(!bar_narrow(27.25 * u, low, true, &m));
        assert!(bar_narrow(27.25 * u - 1.0, low, true, &m));
        assert!(!bar_narrow(23.75 * u, low, false, &m));
        assert!(bar_narrow(23.75 * u - 1.0, low, false, &m));
        // A panel top under 1.5 U moves the right group 3.75 U in: 2R more.
        assert!(bar_narrow(30.0 * u, m.u(1.4), true, &m));
        assert!(!bar_narrow(34.75 * u, m.u(1.4), true, &m));
        // The narrow bar with its drawer open: no two slots overlap, all lie in the bar, and only the eight main ones
        // lie under the drawer.
        let h = NARROW_H + DRAWER_H;
        let bar = Rect::from_min_size(pos2(0.0, 100.0), vec2(16.0 * u, h * u));
        let parts = BarParts {
            meters: true,
            solo: true,
            pen: true,
            generate: true,
        };
        let s = transport_slots(bar, 300.0, parts, &m);
        let main = [
            s.song.unwrap(),
            s.mixer,
            s.rack.unwrap(),
            s.rec,
            s.rewind,
            s.play,
            s.bpm,
            s.undo,
        ];
        let rest = [
            s.redo,
            s.auto,
            s.keys,
            s.browser,
            s.clip_editor,
            s.navigator,
            s.step_prev,
            s.step_next,
            s.control,
            s.solo,
            s.pen.unwrap(),
            s.generate.unwrap(),
            s.hide,
            s.meters.unwrap(),
        ];
        let drawer = s.drawer.unwrap();
        assert_eq!(
            (drawer.top(), drawer.bottom()),
            (100.0, 100.0 + DRAWER_H * u)
        );
        for r in main {
            assert!(bar.contains_rect(r) && r.top() >= drawer.bottom(), "{r:?}");
            assert!(r.width() > 1.4 * u, "a finger's width: {r:?}");
        }
        for r in rest {
            assert!(drawer.contains_rect(r) && r.width() > u, "{r:?}");
        }
        let all: Vec<Rect> = main.into_iter().chain(rest).collect();
        for (i, a) in all.iter().enumerate() {
            for b in &all[i + 1..] {
                assert!(!a.shrink(0.1).intersects(*b), "{a:?} {b:?}");
            }
        }
        // Closed, the drawer's slots hang over the bar, where nothing of them shows.
        let closed = bar.with_min_y(drawer.bottom());
        let shut = transport_slots(closed, 300.0, parts, &m);
        assert_eq!((shut.play, shut.redo), (s.play, s.redo));
        let b = 1.75 * u;
        // One row: SOLO CLIP 0.5 U right of CONTROL, the scale name up to REC.
        let bar = Rect::from_min_size(pos2(0.0, 100.0), vec2(36.0 * u, b));
        let s = transport_slots(bar, 300.0, BarParts::default(), &m);
        assert_eq!(s.solo.left(), s.control.right() + 0.5 * u);
        assert_eq!(s.scale.right(), s.rec.left());
        // One row: the clip editor's button follows the keyboard settings, then the sample browser's, and the scale
        // name starts after it. No pen and stairs outside an automation clip.
        assert_eq!(
            (s.clip_editor.left(), s.browser.left(), s.scale.left()),
            (s.keys.right(), s.clip_editor.right(), s.auto.right())
        );
        assert_eq!(s.pen, None);
        // In an automation clip the pen follows the A button (one row), and the scale name after it.
        let in_clip = transport_slots(
            bar,
            300.0,
            BarParts {
                pen: true,
                ..BarParts::default()
            },
            &m,
        );
        let pen = in_clip.pen.unwrap();
        assert_eq!(
            (pen.left(), in_clip.scale.left()),
            (in_clip.auto.right(), pen.right())
        );
        assert_eq!((s.meters, s.redo.right()), (None, s.hide.left()));
    }

    /// The navigator bar (Tag 4) draws over the playlist's bottom edge. A tap on it does nothing (the view must not jump to where
    /// the finger lands); a drag along it moves the view by the finger's own travel: right moves the time on, left back.
    #[test]
    fn a_drag_on_the_navigator_bar_moves_the_view_and_a_tap_does_not() {
        NAVIGATOR.set(true);
        let mut rig = Rig::new(song_with_a_clip());
        rig.frame(vec![]);
        let before = (rig.screen.scroll_x, rig.screen.scroll_y);
        let bar = rig
            .ctx
            .read_response(Id::new("navigator_bar"))
            .expect("the bar shows")
            .rect;
        assert!(bar.height() > 0.0 && bar.bottom() < 380.0, "{bar:?}");
        // A tap at 60 % along the bar moves nothing.
        let at = pos2(bar.left() + 0.6 * bar.width(), bar.center().y);
        rig.click(at);
        rig.frame(vec![]);
        assert_eq!((rig.screen.scroll_x, rig.screen.scroll_y), before);
        // A drag to the right by a quarter of the bar moves the time on by a quarter of the song's span.
        let from = pos2(bar.left() + 0.3 * bar.width(), bar.center().y);
        let to = from + vec2(0.25 * bar.width(), 0.0);
        rig.frame(vec![egui::Event::PointerMoved(from)]);
        rig.frame(vec![button(from, true)]);
        for k in 1..=5 {
            rig.frame(vec![egui::Event::PointerMoved(
                from + (to - from) * k as f32 / 5.0,
            )]);
        }
        rig.frame(vec![button(to, false)]);
        assert!(
            rig.screen.scroll_x > before.0 + 5.0,
            "{} → {}",
            before.0,
            rig.screen.scroll_x
        );
        // And back to the left, past the start: the view stops at the song's beginning.
        let back = from - vec2(0.3 * bar.width(), 0.0);
        rig.frame(vec![egui::Event::PointerMoved(to)]);
        rig.frame(vec![button(to, true)]);
        for k in 1..=5 {
            rig.frame(vec![egui::Event::PointerMoved(
                to + (back - to) * k as f32 / 5.0,
            )]);
        }
        rig.frame(vec![button(back, false)]);
        assert!(rig.screen.scroll_x < 2.0, "{}", rig.screen.scroll_x);
        NAVIGATOR.set(false);
    }

    /// While one finger holds the navigator bar, a second finger's move changes the playlist's horizontal zoom (the time's),
    /// around the middle of the view; the first finger alone does not.
    #[test]
    fn a_second_finger_zooms_the_time_while_one_holds_the_navigator_bar() {
        use egui::{TouchDeviceId, TouchId, TouchPhase};
        NAVIGATOR.set(true);
        let mut rig = Rig::new(song_with_a_clip());
        rig.frame(vec![]);
        let bar = rig
            .ctx
            .read_response(Id::new("navigator_bar"))
            .expect("the bar shows")
            .rect;
        let touch = |id, phase, pos| egui::Event::Touch {
            device_id: TouchDeviceId(1),
            id: TouchId(id),
            phase,
            pos,
            force: None,
        };
        let a = pos2(bar.left() + 0.3 * bar.width(), bar.center().y);
        let before = rig.screen.zoom;
        // The first finger down on the bar, with the pointer events an integration sends.
        rig.frame(vec![egui::Event::PointerMoved(a)]);
        rig.frame(vec![touch(1, TouchPhase::Start, a), button(a, true)]);
        assert!(
            (rig.screen.zoom - before).abs() < 1e-6,
            "one finger does not zoom"
        );
        // The second finger starts away from it and moves out, to the right: the distance grows, the time zooms in.
        let b = a + vec2(100.0, -200.0);
        rig.frame(vec![touch(2, TouchPhase::Start, b)]);
        for k in 1..=5 {
            rig.frame(vec![touch(
                2,
                TouchPhase::Move,
                b + vec2(30.0 * k as f32, 0.0),
            )]);
        }
        assert!(
            rig.screen.zoom > before + 0.05,
            "{} → {}",
            before,
            rig.screen.zoom
        );
        rig.frame(vec![
            touch(2, TouchPhase::End, b),
            touch(1, TouchPhase::End, a),
            button(a, false),
        ]);
        NAVIGATOR.set(false);
    }

    #[test]
    fn bands_stack_ruler_tracks_transport_keyboard() {
        // A 5 U panel (160 points at U = 32): the transport bar 1.75 U, the keys the rest.
        let b = band_layout(540.0, 32.0, 160.0, TRANSPORT_H);
        assert_eq!(b.ruler, Rangef::new(0.0, timeline::RULER_H * 32.0));
        assert_eq!(b.transport, Rangef::new(380.0, 380.0 + 1.75 * 32.0));
        assert_eq!(b.keyboard, Rangef::new(436.0, 540.0));
        assert_eq!(b.tracks, Rangef::new(b.ruler.max, b.transport.min));
    }

    #[test]
    fn the_panel_is_its_preferred_height_in_u_by_default_5_u() {
        // `preferredKbdSize`, 5 U by default; it replaces the old quarter-of-the-screen measurement, so the whole panel
        // follows the UI unit.
        for (scale, u) in [(100, 32.0), (150, 48.0)] {
            let m = Metrics::from_pixels_per_point(1.0, scale);
            assert_eq!(m.u(1.0), u);
            let r = Regions::new(crate::ui::offscreen::SCREEN, &m);
            assert_eq!(r.transport.top(), 540.0 - 5.0 * u, "U {u}");
            assert_eq!(r.transport.height(), 1.75 * u);
            assert_eq!(
                (r.keyboard.top(), r.keyboard.bottom()),
                (r.transport.bottom(), 540.0)
            );
            assert_eq!(r.area.bottom(), r.transport.top());
            // Sized: any height, the screen's at most.
            let tall = Regions::sized(crate::ui::offscreen::SCREEN, 8.0 * u, TRANSPORT_H, &m);
            assert_eq!(tall.transport.top(), 540.0 - 8.0 * u);
            assert_eq!(tall.keyboard.height(), 6.25 * u);
        }
    }

    #[test]
    fn the_empty_songs_add_button_is_midway_below_the_master_on_the_screen_centre() {
        let m = Metrics::from_pixels_per_point(1.0, 100); // U = 32
        // A playlist narrower than the screen (as with the rack open): the screen's centre counts.
        let screen = Rect::from_x_y_ranges(0.0..=1170.0, 0.0..=540.0);
        let area = Regions::new(screen, &m).area.with_max_x(585.0);
        let at = first_track_center(screen, area, 112.0);
        assert_eq!(at, pos2(585.0, (112.0 + area.bottom()) / 2.0));
    }

    #[test]
    fn the_empty_song_plus_is_two_hairline_bars_spanning_about_half_the_disc() {
        // UI scale 100 % and 110 % at ppp 1, 2 and 1.5: U is 32, 64, 35, 70, 48 and 53 px, t 2, 4, 3, 5, 3 and 4 px.
        for (ppp, scale) in [
            (1.0, 100),
            (2.0, 100),
            (1.0, 110),
            (2.0, 110),
            (1.5, 100),
            (1.5, 110),
        ] {
            let m = Metrics::from_pixels_per_point(ppp, scale);
            let what = format!("ppp {ppp}, U {}", m.u_px());
            let center = pos2(500.3, 230.5);
            // The two bars the screen paints over the disc (this checks the helper, not the painted shapes).
            let [h, v] = plus_bars(center, &m);
            // Whole device pixels divided by a fractional ppp are not exact in f32: compare those to 0.001 px.
            let eps = if ppp.fract() == 0.0 { 0.0 } else { 1e-3 };
            let near = |a: f32, b: f32| (a - b).abs() * ppp <= eps;
            assert!(
                near(h.height(), m.t()) && near(v.width(), m.t()),
                "{what}: {h:?} {v:?}"
            );
            assert!(near(h.width(), v.height()), "{what}: {h:?} {v:?}");
            let px = 1.0 / ppp;
            assert!((h.width() - m.u(1.12)).abs() <= px, "{what}: {h:?}");
            // A symmetric cross on whole pixels, within half a pixel of the disc centre.
            assert!((h.center() - v.center()).length() * ppp <= eps, "{what}");
            assert!((h.center() - center).abs().max_elem() <= px / 2.0, "{what}");
            for edge in [h.min, h.max, v.min, v.max] {
                let d = edge * ppp;
                assert!((d - d.round()).abs().max_elem() <= eps, "{what}: {edge:?}");
            }
        }
    }

    #[test]
    fn the_rows_scroll_over_every_row_and_the_room_for_the_plus() {
        // 9 rows of 64 plus 112 for the `+` (0.75 U, 2 U, 0.75 U) = 688 in a 301-tall area: 387 to scroll.
        let m = Metrics::from_pixels_per_point(1.0, 100);
        assert_eq!(content_height(9, m.u(ROW_H), &m), 688.0);
        let zoom = 1.0 / 64.0;
        assert_eq!(rows_range(9.0, zoom, &m), 10.75);
        let y = |rows| Axis {
            pos: 0.0,
            zoom,
            range: [0.0, rows_range(rows, zoom, &m)],
            zoom_range: [zoom; 2],
            view: Rangef::new(0.0, 301.0),
        };
        assert_eq!(y(9.0).max() * 64.0, 387.0);
        // Content that fits never scrolls.
        assert_eq!(y(1.0).max(), 0.0);
    }

    #[test]
    fn only_rows_touching_the_view_are_visible() {
        // 64-tall rows in a 301-tall view.
        assert_eq!(visible_rows(0.0, 301.0, 64.0, 9), 0..5);
        assert_eq!(visible_rows(32.0, 301.0, 64.0, 9), 0..6);
        assert_eq!(visible_rows(64.0, 301.0, 64.0, 9), 1..6);
        assert_eq!(visible_rows(371.0, 301.0, 64.0, 9), 5..9);
        // Fewer rows than the view holds, and no rows at all.
        assert_eq!(visible_rows(0.0, 301.0, 64.0, 2), 0..2);
        assert_eq!(visible_rows(0.0, 301.0, 64.0, 0), 0..0);
        // Scrolled past everything (cannot happen once clamped): empty, not out of bounds.
        assert_eq!(visible_rows(1000.0, 301.0, 64.0, 9), 9..9);
    }

    /// What one [`frame`] reports: the metrics, the track area, the song edit and the navigation.
    struct Frame {
        m: Metrics,
        area: Rect,
        edit: Option<SongEdit>,
        nav: Option<Nav>,
        /// The song tick a ruler tap asked the playhead to go to.
        playhead: Option<u64>,
        /// The track menu's pick, and the insert popup's.
        track: Option<(usize, usize, TrackOp)>,
        insert: Option<(usize, AddChannelPick)>,
        reorder: Option<Vec<usize>>,
        /// The playhead knob's drop: the song tick it seeks to.
        seek: Option<u64>,
        /// Where the track grid starts.
        grid_left: f32,
        shapes: Vec<egui::epaint::ClippedShape>,
    }

    /// One frame of the playlist and the chrome for `song` in an offscreen context (1170 x 540 points, 1 pixel
    /// per point) at the UI-scale index `scale`. `selected` is the keyboard's channel; Preview plays `preview` alone.
    #[allow(clippy::too_many_arguments)]
    fn frame(
        ctx: &egui::Context,
        screen: &mut MainScreen,
        song: &mut Song,
        time: &mut f64,
        scale: u32,
        selected: &mut usize,
        preview: Option<ClipKey>,
        events: Vec<egui::Event>,
    ) -> Frame {
        *time += 0.1;
        let size = vec2(1170.0, 540.0);
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            events,
            time: Some(*time),
            ..Default::default()
        };
        let theme = theme_by_id(0);
        let tracks = track_rows(song, false);
        let follow = FOLLOW.get();
        let output_snapshot = follow.map(|tick| OutputSnapshot {
            transport_tick: tick,
            heard_tick: tick,
            ..snapshot(0.0, false)
        });
        // The navigator bar (Tag 4) lies over the playlist's bottom edge: the clip tests' touches there are not its.
        let settings = Settings {
            continuous_scroll: follow.is_some(),
            navigator_bar: NAVIGATOR.get(),
            ..Settings::default()
        };
        let mut audio = AudioLink::default();
        let mut files = ProjectFiles::with_provider(Box::new(MemFiles::default()));
        USER_FILES.with_borrow(|user| {
            for (path, bytes) in user {
                files.keep_user_file(std::path::Path::new(path), bytes.clone());
            }
        });
        let mut result = None;
        let output = ctx.run(input, |ctx| {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(ctx, |ui| {
                    let m = Metrics::new(ctx, scale);
                    let cx = UiCtx {
                        theme: &theme,
                        m: &m,
                    };
                    let input = ScreenInput {
                        view: View::Playlist,
                        tracks: &tracks,
                        selected: 0,
                        settings: &settings,
                        audio: output_snapshot.as_ref(),
                        bpm: 140.0,
                        history: (false, false),
                        preview,
                        can_preview: false,
                        scale_name: None,
                        sample_row: None,
                        pads: false,
                        keyboard: Default::default(),
                        piano: true,
                        covered: false,
                        wheels: [0.0, 0.5],
                        chords: None,
                    };
                    let regions = Regions::new(ui.max_rect(), &m);
                    let mut app = AppCtx {
                        cx,
                        regions,
                        song: &mut *song,
                        audio: &mut audio,
                        selected: &mut *selected,
                        snapshot: None,
                        playing: false,
                        armed: false,
                        previewing: false,
                        middle_c_is_c4: false,
                        settings: &mut Settings::default(),
                        ghost_notes: true,
                        files: &mut files,
                        edit: None,
                        answer: None,
                        covered: false,
                        playhead: None,
                        seek: None,
                        midi_devices: &[],
                        midi_rescan: false,
                    };
                    let mut actions = ScreenActions::default();
                    screen.playlist(ui, &mut app, input, &mut actions);
                    let (edit, playhead) = (app.edit, app.playhead);
                    screen.chrome(ui, &cx, input, &regions, &mut actions);
                    let tab = (input.selected, Color32::WHITE);
                    let _ = screen.corner_buttons(ui, &cx, tab, &regions, &mut actions, 0.5);
                    let panel_h = size.y - regions.transport.top();
                    let tracks = band_layout(size.y, m.u(1.0), panel_h, TRANSPORT_H).tracks;
                    result = Some(Frame {
                        m,
                        area: Rect::from_x_y_ranges(0.0..=size.x, head_h(&m)..=tracks.max),
                        edit,
                        nav: actions.nav,
                        playhead,
                        track: actions.track,
                        insert: actions.insert,
                        reorder: actions.reorder,
                        seek: actions.seek,
                        grid_left: screen.header_w(&m) + m.t(),
                        shapes: Vec::new(),
                    });
                });
        });
        let mut result = result.unwrap();
        result.shapes = output.shapes;
        result
    }

    /// One [`frame`] at UI scale 100 %; returns the metrics and the track area.
    fn run_frame(
        ctx: &egui::Context,
        screen: &mut MainScreen,
        song: &mut Song,
        time: &mut f64,
        events: Vec<egui::Event>,
    ) -> (Metrics, Rect) {
        run_frame_at(ctx, screen, song, time, 100, events)
    }

    /// [`run_frame`] at the UI-scale index `scale`.
    fn run_frame_at(
        ctx: &egui::Context,
        screen: &mut MainScreen,
        song: &mut Song,
        time: &mut f64,
        scale: u32,
        events: Vec<egui::Event>,
    ) -> (Metrics, Rect) {
        let f = frame(ctx, screen, song, time, scale, &mut 0, None, events);
        (f.m, f.area)
    }

    fn song_with_channels(n: usize) -> Song {
        let mut song = Song::default();
        for _ in 0..n {
            song.add_channel(ChannelKind::Drums);
        }
        song
    }

    fn wheel(dy: f32) -> egui::Event {
        egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0.0, dy),
            modifiers: Default::default(),
        }
    }

    fn button(pos: Pos2, pressed: bool) -> egui::Event {
        egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        }
    }

    #[test]
    fn wheel_scrolls_eight_channels_until_the_last_row_fits_the_track_area() {
        let ctx = egui::Context::default();
        let (mut screen, mut time) = (MainScreen::default(), 0.0);
        let mut song = song_with_channels(8); // master + 8 = 9 rows
        let (mut m, mut area) = run_frame(&ctx, &mut screen, &mut song, &mut time, vec![]);
        let last = song.channels.len() - 1;
        // Not scrolled: the last row is far below the area.
        assert!(row_top(area, screen.scroll_y, last, m.u(ROW_H)) > area.bottom());

        let over_rows = area.center();
        run_frame(
            &ctx,
            &mut screen,
            &mut song,
            &mut time,
            vec![egui::Event::PointerMoved(over_rows), wheel(-5000.0)],
        );
        for _ in 0..60 {
            (m, area) = run_frame(&ctx, &mut screen, &mut song, &mut time, vec![]);
        }
        let max = content_height(song.channels.len(), m.u(ROW_H), &m) - area.height();
        assert_eq!(screen.scroll_y, max);
        let top = row_top(area, screen.scroll_y, last, m.u(ROW_H));
        let last_row = Rect::from_x_y_ranges(area.x_range(), top..=top + m.u(ROW_H));
        assert!(
            area.contains_rect(last_row),
            "{last_row:?} not inside {area:?}"
        );

        // Wheeling back up returns to the top.
        run_frame(&ctx, &mut screen, &mut song, &mut time, vec![wheel(5000.0)]);
        for _ in 0..60 {
            run_frame(&ctx, &mut screen, &mut song, &mut time, vec![]);
        }
        assert_eq!(screen.scroll_y, 0.0);
    }

    #[test]
    fn wheel_outside_the_track_area_does_not_scroll() {
        let ctx = egui::Context::default();
        let (mut screen, mut time) = (MainScreen::default(), 0.0);
        let mut song = song_with_channels(8);
        let (_, area) = run_frame(&ctx, &mut screen, &mut song, &mut time, vec![]);
        let over_keyboard = pos2(300.0, area.bottom() + 150.0);
        run_frame(
            &ctx,
            &mut screen,
            &mut song,
            &mut time,
            vec![egui::Event::PointerMoved(over_keyboard), wheel(-500.0)],
        );
        for _ in 0..30 {
            run_frame(&ctx, &mut screen, &mut song, &mut time, vec![]);
        }
        assert_eq!(screen.scroll_y, 0.0);
    }

    #[test]
    fn vertical_drag_scrolls_but_not_when_it_starts_on_the_add_button() {
        let ctx = egui::Context::default();
        let (mut screen, mut time) = (MainScreen::default(), 0.0);
        let mut song = song_with_channels(8);
        let (_, area) = run_frame(&ctx, &mut screen, &mut song, &mut time, vec![]);

        // Drag up by 100 points over the rows: the content follows the pointer.
        let from = pos2(300.0, area.center().y);
        let to = from - vec2(0.0, 100.0);
        run_frame(
            &ctx,
            &mut screen,
            &mut song,
            &mut time,
            vec![egui::Event::PointerMoved(from)],
        );
        run_frame(
            &ctx,
            &mut screen,
            &mut song,
            &mut time,
            vec![button(from, true)],
        );
        run_frame(
            &ctx,
            &mut screen,
            &mut song,
            &mut time,
            vec![egui::Event::PointerMoved(to)],
        );
        run_frame(
            &ctx,
            &mut screen,
            &mut song,
            &mut time,
            vec![button(to, false)],
        );
        assert_eq!(screen.scroll_y, 100.0);
        // The release flings (the last move was 100 points); let it run out.
        for _ in 0..200 {
            run_frame(&ctx, &mut screen, &mut song, &mut time, vec![]);
        }

        // Scroll to the end, then drag down starting on the head's `+` key: nothing moves.
        screen.scroll_y = f32::MAX;
        run_frame(&ctx, &mut screen, &mut song, &mut time, vec![]);
        let end = screen.scroll_y;
        let key = ctx.read_response(Id::new("add_channel_button")).unwrap();
        let plus = key.rect.center();
        let to = plus + vec2(0.0, 40.0);
        run_frame(
            &ctx,
            &mut screen,
            &mut song,
            &mut time,
            vec![egui::Event::PointerMoved(plus)],
        );
        run_frame(
            &ctx,
            &mut screen,
            &mut song,
            &mut time,
            vec![button(plus, true)],
        );
        run_frame(
            &ctx,
            &mut screen,
            &mut song,
            &mut time,
            vec![egui::Event::PointerMoved(to)],
        );
        run_frame(
            &ctx,
            &mut screen,
            &mut song,
            &mut time,
            vec![button(to, false)],
        );
        assert_eq!(screen.scroll_y, end);
    }

    fn snapshot(cpu_load: f32, stream_failed: bool) -> OutputSnapshot {
        OutputSnapshot {
            transport_tick: 0,
            cpu_load,
            module_meters: Vec::new(),
            stream_failed,
            ..OutputSnapshot::default()
        }
    }

    /// An offscreen rig and a painter of the playlist's transport bar (the default panel's) that asserts, every frame, that
    /// it neither rewinds nor navigates; `f` gets them with REC's slot and the arm as the last frame left it.
    fn with_transport(
        f: impl FnOnce(
            &mut Offscreen,
            &mut dyn FnMut(&mut egui::Ui, &UiCtx),
            Rect,
            &std::cell::Cell<bool>,
        ),
    ) {
        let (tracks, settings) = (track_rows(&Song::default(), false), Settings::default());
        let input = ScreenInput {
            view: View::Playlist,
            tracks: &tracks,
            selected: 0,
            settings: &settings,
            audio: None,
            bpm: 140.0,
            history: (false, false),
            preview: None,
            can_preview: false,
            scale_name: None,
            sample_row: None,
            pads: false,
            keyboard: Default::default(),
            piano: true,
            covered: false,
            wheels: [0.0, 0.5],
            chords: None,
        };
        let regions = Regions::new(
            crate::ui::offscreen::SCREEN,
            &crate::ui::offscreen::metrics(),
        );
        let bar = regions.transport;
        let mut screen = MainScreen::default();
        let armed = std::cell::Cell::new(false);
        let mut paint = |ui: &mut egui::Ui, cx: &UiCtx| {
            let mut actions = ScreenActions::default();
            screen.transport(ui, &regions, cx, input, &mut actions);
            assert!(!actions.rewind && actions.nav.is_none());
            armed.set(screen.armed);
        };
        let rec = transport_slot(bar, 0.0, &crate::ui::offscreen::metrics());
        f(&mut Offscreen::new(), &mut paint, rec, &armed);
    }

    #[test]
    fn rec_toggles_the_arm_and_lights_its_key_while_armed() {
        with_transport(|rig, paint, rec, armed| {
            let light = |shapes: &[egui::epaint::ClippedShape], slot: Rect| {
                shapes.iter().any(|s| {
                    matches!(&s.shape, egui::Shape::Rect(r)
                        if slot.contains_rect(r.rect) && (1..12).contains(&r.fill.a()) && r.fill.r() > r.fill.g())
                })
            };
            let ink = |shapes: &[egui::epaint::ClippedShape]| {
                let caption = shapes.iter().find_map(|s| match &s.shape {
                    egui::Shape::Text(t) if t.galley.text() == "REC" => {
                        Some(t.galley.rows[0].visuals.mesh.vertices[0].color)
                    }
                    _ => None,
                });
                let disc = shapes.iter().find_map(|s| match &s.shape {
                    egui::Shape::Circle(c) if rec.contains(c.center) => Some(c.fill),
                    _ => None,
                });
                (caption, disc)
            };
            let idle = rig.frame(vec![], paint);
            // Its disc is always red; armed, the key is raised with a breath of red behind its sign.
            let red = crate::theme::RECORD_COLOR.to_color32();
            assert_eq!(ink(&idle).1, Some(red));
            assert!(!armed.get() && !light(&idle, rec));
            let at = rec.center();
            for on in [true, false] {
                rig.frame(vec![egui::Event::PointerMoved(at)], paint);
                rig.frame(vec![button(at, true)], paint);
                rig.frame(vec![button(at, false)], paint);
                assert_eq!(armed.get(), on);
                for _ in 0..10 {
                    rig.frame(vec![], paint);
                }
                assert_eq!(light(&rig.frame(vec![], paint), rec), on);
            }
        });
    }

    #[test]
    fn a_tap_just_inside_recs_right_edge_arms_and_does_not_rewind() {
        // REV's slot starts at REC's right edge, within egui's 5 px snap radius of the tap.
        with_transport(|rig, paint, rec, armed| {
            let at = pos2(rec.right() - 2.0, rec.center().y);
            rig.frame(vec![egui::Event::PointerMoved(at)], paint);
            rig.frame(vec![button(at, true)], paint);
            // `paint` asserts that no frame rewinds.
            rig.frame(vec![button(at, false)], paint);
            assert!(armed.get());
        });
    }

    #[test]
    fn rec_tells_accessibility_tools_it_is_the_arm_recording_toggle() {
        use egui::accesskit::{NodeId, Role, Toggled};
        let (tracks, settings) = (track_rows(&Song::default(), false), Settings::default());
        let input = ScreenInput {
            view: View::Playlist,
            tracks: &tracks,
            selected: 0,
            settings: &settings,
            audio: None,
            bpm: 140.0,
            history: (false, false),
            preview: None,
            can_preview: false,
            scale_name: None,
            sample_row: None,
            pads: false,
            keyboard: Default::default(),
            piano: true,
            covered: false,
            wheels: [0.0, 0.5],
            chords: None,
        };
        let (theme, m) = (theme_by_id(0), crate::ui::offscreen::metrics());
        let cx = UiCtx {
            theme: &theme,
            m: &m,
        };
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        for armed in [false, true] {
            let mut screen = MainScreen {
                armed,
                ..MainScreen::default()
            };
            let raw = egui::RawInput {
                screen_rect: Some(crate::ui::offscreen::SCREEN),
                ..Default::default()
            };
            let output = ctx.run(raw, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let regions = Regions::new(crate::ui::offscreen::SCREEN, &m);
                    let mut actions = ScreenActions::default();
                    screen.transport(ui, &regions, &cx, input, &mut actions);
                });
            });
            let update = output
                .platform_output
                .accesskit_update
                .expect("accesskit on");
            let id = Id::new(("transport", "REC"));
            let node = update.nodes.iter().find(|(n, _)| *n == NodeId(id.value()));
            let node = node.map(|(_, node)| node).expect("a REC node");
            assert_eq!(node.role(), Role::CheckBox);
            assert_eq!(node.label(), Some("Arm recording"));
            let toggled = if armed { Toggled::True } else { Toggled::False };
            assert_eq!(node.toggled(), Some(toggled));
        }
    }

    /// Moves to `pos`, presses and releases the primary button, one frame each.
    fn click(
        ctx: &egui::Context,
        screen: &mut MainScreen,
        song: &mut Song,
        time: &mut f64,
        scale: u32,
        pos: Pos2,
    ) {
        for events in [
            vec![egui::Event::PointerMoved(pos)],
            vec![button(pos, true)],
            vec![button(pos, false)],
        ] {
            run_frame_at(ctx, screen, song, time, scale, events);
        }
    }

    #[test]
    fn a_click_outside_the_open_popup_closes_it_without_reaching_the_widget_below() {
        // Scale 60 %: the popup is small enough to leave the play button uncovered.
        let scale = 60;
        let ctx = egui::Context::default();
        let (mut screen, mut time) = (MainScreen::default(), 0.0);
        let mut song = song_with_channels(0);
        for _ in 0..3 {
            run_frame_at(&ctx, &mut screen, &mut song, &mut time, scale, vec![]);
        }
        let (m, area) = run_frame_at(&ctx, &mut screen, &mut song, &mut time, scale, vec![]);
        let plus = first_track_center(area, area, row_top(area, 0.0, 1, m.u(ROW_H)));
        click(&ctx, &mut screen, &mut song, &mut time, scale, plus);
        assert!(screen.add_channel_open, "the + did not open the popup");
        // The click that opened it does not close it.
        for _ in 0..3 {
            run_frame_at(&ctx, &mut screen, &mut song, &mut time, scale, vec![]);
        }
        assert!(screen.add_channel_open, "the popup closed by itself");

        // The Snap key lies above the sheet.
        let snap = ctx.read_response(Id::new("playlist_snap")).unwrap().rect;
        let (snap, on) = (snap.left_center() + vec2(4.0, 0.0), screen.snap.on);
        click(&ctx, &mut screen, &mut song, &mut time, scale, snap);
        assert!(!screen.add_channel_open, "the outside click did not close");
        assert_eq!(screen.snap.on, on, "the outside click toggled Snap");

        // With the popup gone, the same click does reach the key.
        click(&ctx, &mut screen, &mut song, &mut time, scale, snap);
        assert_eq!(screen.snap.on, !on);
    }

    #[test]
    fn a_click_in_the_corner_of_the_plus_square_does_not_open_the_popup() {
        let ctx = egui::Context::default();
        let (mut screen, mut time) = (MainScreen::default(), 0.0);
        let mut song = song_with_channels(0);
        for _ in 0..3 {
            run_frame(&ctx, &mut screen, &mut song, &mut time, vec![]);
        }
        let (m, area) = run_frame(&ctx, &mut screen, &mut song, &mut time, vec![]);
        let plus = first_track_center(area, area, row_top(area, 0.0, 1, m.u(ROW_H)));
        let r = m.u(ADD_D) / 2.0;
        // Inside the bounding square, outside the disc.
        click(
            &ctx,
            &mut screen,
            &mut song,
            &mut time,
            100,
            plus + vec2(0.9 * r, 0.9 * r),
        );
        assert!(!screen.add_channel_open);
        // Near the rim on the axis is still the disc.
        click(
            &ctx,
            &mut screen,
            &mut song,
            &mut time,
            100,
            plus + vec2(0.9 * r, 0.0),
        );
        assert!(screen.add_channel_open);
    }

    /// Master, Drums (1) and MiniSynth (2), with a one-bar clip of two notes on the MiniSynth at bar 2. At UI
    /// scale 100 % (U 32) a beat is 38.4 points from the grid's left edge at x 48, and track row `i` spans
    /// y 48 + 64 i ..; the clip spans x 201.6 ..= 355.2, y 176 ..= 239.
    fn song_with_a_clip() -> Song {
        let mut song = Song::default();
        song.add_channel(ChannelKind::Drums);
        song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
        let note = |pos, key| Event::Note {
            pos,
            len_beats: 1.0,
            key,
            velocity: Event::DEFAULT_VELOCITY,
            pan: Event::DEFAULT_PAN,
            slide: false,
        };
        song.channels[2].lanes[0].add_clip(512, 4.0).events = vec![note(0, 60), note(256, 67)];
        // The song ends at beat 64, off screen on the master's track: the time scrolls over 0 … 128 beats, and the
        // range/view cap leaves the rig's 38.4 points a beat.
        song.channels[0].lanes[0].add_clip(60 * PPQ, 4.0);
        song
    }

    /// Beat 6 of the MiniSynth's clip (beats 4 … 8 of track 2).
    const CLIP: Pos2 = pos2(294.4, 246.5);
    /// A beat's width in the rig: [`Rig::new`] stores it as the song's view (HEAD@296 zoom x, at ppp 1), which a song
    /// at least 15 beats long keeps (the range/view cap).
    const BEAT_PT: f32 = 38.4;
    /// The grid's left edge: the 2 U column and t = 2 points (U = 32).
    const GRID_X: f32 = 66.0;
    /// The track rows' top: the head's height at U = 32.
    const TOP: f32 = 91.0;

    /// The playlist with its own song, for the clip tests.
    struct Rig {
        ctx: egui::Context,
        screen: MainScreen,
        song: Song,
        time: f64,
        /// The keyboard's channel.
        selected: usize,
        /// The clip Preview plays alone.
        preview: Option<ClipKey>,
    }

    impl Rig {
        fn new(mut song: Song) -> Self {
            if song.file.playlist_view[2] == 0.01 {
                song.file.playlist_view[2] = 1.0 / f64::from(BEAT_PT);
            }
            let mut rig = Self {
                ctx: egui::Context::default(),
                screen: MainScreen::default(),
                song,
                time: 0.0,
                selected: 1,
                preview: None,
            };
            rig.frame(vec![]);
            rig
        }

        /// The current clip: the current track's own.
        fn current_clip(&self) -> Option<ClipRef> {
            self.screen.clips.clip_for(&self.song, self.selected, false)
        }

        fn frame(&mut self, events: Vec<egui::Event>) -> Frame {
            let Self {
                ctx,
                screen,
                song,
                time,
                selected,
                preview,
            } = self;
            frame(ctx, screen, song, time, 100, selected, *preview, events)
        }

        /// Runs a frame per event list; returns the strongest song edit and the last navigation.
        fn frames(&mut self, frames: Vec<Vec<egui::Event>>) -> (Option<SongEdit>, Option<Nav>) {
            let (mut edit, mut nav) = (None, None);
            for events in frames {
                let f = self.frame(events);
                edit = edit.max(f.edit);
                nav = f.nav.or(nav);
            }
            (edit, nav)
        }

        fn click(&mut self, pos: Pos2) -> (Option<SongEdit>, Option<Nav>) {
            self.frames(vec![
                vec![egui::Event::PointerMoved(pos)],
                vec![button(pos, true)],
                vec![button(pos, false)],
            ])
        }

        /// The rect of widget `id` as the last frame laid it out, after one more frame: egui reads widget rects
        /// from the frame before the one that just ran.
        fn rect_of(&mut self, id: Id) -> Option<Rect> {
            self.frame(vec![]);
            self.ctx.read_response(id).map(|r| r.rect)
        }

        /// Where widget `id` comes to rest: menus slide in.
        fn rest_of(&mut self, id: Id) -> Option<Rect> {
            let mut at = None;
            for _ in 0..30 {
                let now = self.rect_of(id);
                if now.is_some() && now == at {
                    break;
                }
                at = now;
            }
            at
        }

        fn click_id(&mut self, id: Id) -> (Option<SongEdit>, Option<Nav>) {
            let rect = self.rest_of(id).expect("the widget was drawn");
            self.click(rect.center())
        }

        /// Taps the clip at `pos` twice, no double tap: current and selected, its floating buttons show.
        fn buttons(&mut self, pos: Pos2) {
            self.click(pos);
            self.frames(vec![vec![]; 3]);
            self.click(pos);
            self.frames(vec![vec![]; 3]);
        }

        /// Presses at `from`, moves to `to` in two steps and releases there. Returns each frame's edit.
        fn drag(&mut self, from: Pos2, to: Pos2) -> Vec<Option<SongEdit>> {
            let mid = from + (to - from) / 2.0;
            [
                vec![egui::Event::PointerMoved(from)],
                vec![button(from, true)],
                vec![egui::Event::PointerMoved(mid)],
                vec![egui::Event::PointerMoved(to)],
                vec![button(to, false)],
            ]
            .into_iter()
            .map(|events| self.frame(events).edit)
            .collect()
        }

        fn clips(&self, channel: usize) -> &[crate::song::Clip] {
            &self.song.channels[channel].lanes[0].clips
        }

        /// Taps the insert menu's `New Clip`.
        fn plus(&mut self) -> (Option<SongEdit>, Option<Nav>) {
            self.click_id(Id::new("clip_insert").with(0))
        }

        /// A tap at `pos` 0.1 s long, then another 0.1 s later: released 0.2 s apart, a double tap.
        fn double_tap(&mut self, pos: Pos2) -> (Option<SongEdit>, Option<Nav>) {
            self.frames(vec![
                vec![egui::Event::PointerMoved(pos)],
                vec![button(pos, true)],
                vec![button(pos, false)],
                vec![button(pos, true)],
                vec![button(pos, false)],
            ])
        }

        /// A press at `pos` held 0.4 s, then released there: a long press.
        fn long_press(&mut self, pos: Pos2) -> (Option<SongEdit>, Option<Nav>) {
            self.frames(vec![
                vec![egui::Event::PointerMoved(pos)],
                vec![button(pos, true)],
                vec![],
                vec![],
                vec![],
                vec![button(pos, false)],
            ])
        }

        /// The insert menu is drawn, a frame on.
        fn plus_shown(&mut self) -> bool {
            let f = self.frame(vec![]);
            (f.shapes.iter())
                .any(|s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.text() == "New Clip"))
        }

        /// Taps the MiniSynth's clip and lets the double-tap window pass: current and selected, it drags at once.
        fn current(&mut self) {
            self.click(CLIP);
            self.frame(vec![]);
            self.frame(vec![]);
        }
    }

    /// The MiniSynth's clip of [`song_with_a_clip`].
    const SYNTH_CLIP: ClipRef = ClipRef {
        channel: 2,
        lane: 0,
        id: 1,
    };

    /// On the ruler, over beat `b`.
    fn ruler(b: f32) -> Pos2 {
        pos2(GRID_X + b * BEAT_PT, 70.0)
    }

    impl Rig {
        /// A long press on the ruler over beat `from` (held 0.3 s), dragged to `to` and released: the range.
        fn select(&mut self, from: f32, to: f32) {
            self.frame(vec![egui::Event::PointerMoved(ruler(from))]);
            self.frame(vec![button(ruler(from), true)]);
            self.time += 0.21;
            self.frame(vec![]);
            self.frame(vec![egui::Event::PointerMoved(ruler(to))]);
            self.frame(vec![button(ruler(to), false)]);
        }

        /// Selects beats `from..to` and taps the `+` under the released edge: the region menu opens.
        fn region(&mut self, from: f32, to: f32) {
            self.select(from, to);
            self.click_id(Id::new("playlist_region").with("plus"));
        }

        /// Clicks the region menu's item in `row`; returns the strongest song edit. (A disabled one is there and takes no
        /// tap.)
        fn region_item(&mut self, row: usize) -> Option<SongEdit> {
            let item = Id::new("playlist_region").with("menu").with((0_usize, row));
            self.click_id(item).0
        }

        /// The sheet of `(channel, lane)`'s track menu: its key for `op`, which reads as `label` if it has more than one.
        fn track_key(&self, (channel, lane): (usize, usize), op: TrackOp) -> Id {
            let items = crate::ui::track_menu::sheet_items(track_menu(&self.song, channel, lane));
            let item = items
                .iter()
                .find(|i| i.id == Some(op))
                .expect("on the menu");
            Id::new("track_menu").with((item.col, item.row))
        }

        /// Clicks widget `id` at rest; the track menu's and the insert menu's picks.
        fn pick(
            &mut self,
            id: Id,
        ) -> (
            Option<(usize, usize, TrackOp)>,
            Option<(usize, AddChannelPick)>,
        ) {
            // A key below the sheet's foot comes up by the wheel.
            let mut at = self.rest_of(id).expect("the key is there");
            for _ in 0..4 {
                let seen = self.ctx.read_response(id).map(|r| r.interact_rect);
                if seen.is_some_and(|r| r.height() > 0.9 * at.height()) {
                    break;
                }
                self.frame(vec![
                    egui::Event::PointerMoved(at.center() - vec2(0.0, at.height())),
                    egui::Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: vec2(0.0, -at.height()),
                        modifiers: egui::Modifiers::NONE,
                    },
                ]);
                at = self.rest_of(id).expect("the key is there");
            }
            let at = at.center();
            let (mut track, mut insert) = (None, None);
            for events in [
                vec![egui::Event::PointerMoved(at)],
                vec![button(at, true)],
                vec![button(at, false)],
            ] {
                let f = self.frame(events);
                (track, insert) = (track.or(f.track), insert.or(f.insert));
            }
            (track, insert)
        }
    }

    /// Every play of channel `channel`'s main-lane clips as (song tick, key), in time order.
    fn plays(song: &Song, channel: usize) -> Vec<(u64, u8)> {
        let mut plays: Vec<_> = (song.channels[channel].lanes[0].clips.iter())
            .flat_map(|c| {
                c.events_in_song_range(0, 100_000).map(|(t, e)| match *e {
                    Event::Note { key, .. } => (t, key),
                    _ => (t, 0),
                })
            })
            .collect();
        plays.sort();
        plays
    }

    #[test]
    fn the_playlists_bars_are_tdiv_byte_1_beats() {
        // TDIV: byte 1 = beats per bar b, byte 0 = the subdivision.
        for (d, b) in [(4u8, 3u8), (3, 7)] {
            let mut song = song_with_a_clip();
            song.time_sig = TimeSig {
                subdivision: d,
                beats_per_bar: b,
            };
            let mut rig = Rig::new(song);
            let f = rig.frame(vec![]);
            let bar_x = |n: f32| GRID_X + n * f32::from(b) * BEAT_PT;
            // The ruler's bar-3 label 0.15 U right of the bar line two bars right of the grid's left edge.
            let labels: Vec<f32> = (f.shapes.iter())
                .filter_map(|s| match &s.shape {
                    egui::Shape::Text(t) if t.galley.text() == "3" && t.pos.y < TOP => {
                        Some(t.pos.x)
                    }
                    _ => None,
                })
                .collect();
            assert!(
                labels
                    .iter()
                    .any(|&x| (x - bar_x(2.0) - 0.15 * 32.0).abs() < 0.5),
                "b {b}: {labels:?}"
            );
            // The rows' 3 px bar lines (thinner beat lines between), every b beats, on the pixel grid.
            let lines: Vec<f32> = (f.shapes.iter())
                .filter_map(|s| match &s.shape {
                    egui::Shape::Rect(r)
                        if (r.rect.width() - 3.0).abs() < 1e-3
                            && r.rect.y_range() == f.area.y_range() =>
                    {
                        Some(r.rect.center().x)
                    }
                    _ => None,
                })
                .collect();
            assert!(
                lines.iter().any(|&x| (x - bar_x(1.0)).abs() <= 1.0),
                "b {b}: {lines:?}"
            );
            assert!(
                !lines
                    .iter()
                    .any(|&x| (x - GRID_X - 4.0 * BEAT_PT).abs() <= 1.0),
                "b {b}: {lines:?}"
            );
            // A tap on the empty current track shows the insert menu, whose `New Clip` adds a one-bar clip: b beats.
            let drums = pos2(GRID_X + 0.3 * BEAT_PT, 183.0);
            rig.click(drums);
            rig.plus();
            assert_eq!(rig.clips(1)[0].loop_len_beats, f64::from(b));
        }
    }

    #[test]
    fn a_take_being_recorded_is_a_two_tone_bar_on_its_track() {
        // Two beats on the Drums row (from Y_1 = TOP + 64, 63 tall), from the grid's left edge.
        let mut rig = Rig::new(song_with_a_clip());
        let take = |channel| LiveTake {
            channel,
            lane: 0,
            start: 0.0,
            end: 256.0,
            clip: None,
        };
        rig.screen.takes = vec![take(1), take(7)];
        let f = rig.frame(vec![]);
        let theme = theme_by_id(0);
        let rects: Vec<(Rect, Color32)> = (f.shapes.iter())
            .filter_map(|s| match &s.shape {
                egui::Shape::Rect(r) if r.rect.x_range() == Rangef::new(GRID_X, 142.0) => {
                    Some((r.rect, r.fill))
                }
                _ => None,
            })
            .collect();
        let color = channel_color(rig.song.channels[1].hue, &theme).to_color32();
        // A recording clip: its clip box is x 50 … 126 (2 beats' x, 126.8, truncated), Y_1 + 1 … Y_2 − t − 1; a
        // channel-colour box a pixel in from its top and bottom, then a content-colour one 3 px in. A take on a channel that does not exist draws nothing.
        let [(outer, outer_fill), (inner, inner_fill)] = rects[..] else {
            panic!("{rects:?}")
        };
        let rect =
            |y0: f32, y1: f32| Rect::from_min_max(pos2(GRID_X, TOP + y0), pos2(142.0, TOP + y1));
        assert_eq!((outer, outer_fill), (rect(66.0, 124.0), color));
        assert_eq!(inner, rect(68.0, 122.0));
        assert_ne!(inner_fill, outer_fill);
    }

    // ---- the rows and clips as the playlist draws them ----

    /// Row `i`'s fill right of the headers (x [`GRID_X`]): y [`TOP`] + 64 i, 63 tall (a pixel of gap under it).
    fn row_fills(f: &Frame, rows: usize) -> Vec<Color32> {
        (0..rows)
            .filter_map(|i| {
                let top = TOP + 64.0 * i as f32;
                f.shapes.iter().find_map(|s| match &s.shape {
                    egui::Shape::Rect(r)
                        if r.rect.left() == GRID_X
                            && (r.rect.top() - top).abs() < 1e-3
                            && (r.rect.height() - 63.0).abs() < 1e-3 =>
                    {
                        Some(r.fill)
                    }
                    _ => None,
                })
            })
            .collect()
    }

    #[test]
    fn the_current_tracks_row_is_module_fill_once_there_are_two_channels() {
        let c = theme_by_id(0).colors;
        let (module, control) = (c.module_fill.to_color32(), c.control_fill.to_color32());
        // The keyboard's channel, Drums (row 1), has the current track.
        let mut rig = Rig::new(song_with_a_clip());
        assert_eq!(row_fills(&rig.frame(vec![]), 3), [control, module, control]);
        // A tap on the MiniSynth's clip makes its track current.
        rig.click(CLIP);
        assert_eq!(row_fills(&rig.frame(vec![]), 3), [control, control, module]);
        // The master alone, its track current: fewer than 2 channels, every row `controlFill`.
        let mut rig = Rig::new(Song::default());
        rig.selected = 0;
        assert_eq!(row_fills(&rig.frame(vec![]), 1), [control]);
        // The master and one instrument: two channels, the current track lit.
        let mut song = Song::default();
        song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
        let mut rig = Rig::new(song);
        assert_eq!(row_fills(&rig.frame(vec![]), 2), [control, module]);
    }

    #[test]
    fn the_grids_lines_go_down_all_of_it_fainter_the_finer_they_are_at_least_0_6_u_apart() {
        // 38.4 points a beat at U 32: half beats are 19.2 apart, 0.6 U, and quarters would be closer. Bars 3 px, beats and
        // half beats 1 px and fainter, each on its mark rounded to the pixel grid.
        let bg = theme_by_id(0).colors.background.to_color32();
        let lines = |shapes: &[egui::epaint::ClippedShape], y: Rangef| -> Vec<(f32, f32, u8)> {
            let inks = [1.0, 0.6, 0.35].map(|k| bg.gamma_multiply(k));
            let mut lines: Vec<_> = (shapes.iter())
                .filter_map(|s| match &s.shape {
                    egui::Shape::Rect(r)
                        if r.rect.y_range() == y
                            && r.rect.width() < 4.0
                            && inks.contains(&r.fill) =>
                    {
                        Some((r.rect.left(), r.rect.width(), r.fill.a()))
                    }
                    _ => None,
                })
                .collect();
            lines.sort_by(|a, b| a.0.total_cmp(&b.0));
            lines
        };
        let (beat, half) = (bg.gamma_multiply(0.6).a(), bg.gamma_multiply(0.35).a());
        let mut rig = Rig::new(song_with_a_clip());
        let f = rig.frame(vec![]);
        let want = [
            (64.0, 3.0, 255),
            (85.0, 1.0, half),
            (103.0, 1.0, beat),
            (124.0, 1.0, half),
            (142.0, 1.0, beat),
            (162.0, 1.0, half),
            (180.0, 1.0, beat),
            (200.0, 1.0, half),
            (218.0, 3.0, 255),
        ];
        assert_eq!(lines(&f.shapes, f.area.y_range())[..9], want);
        // At ppp 2 the same marks in half-point pixels.
        let m = Metrics::from_pixels_per_point(2.0, DEFAULT_UI_SCALE);
        let theme = theme_by_id(0);
        let cx = UiCtx {
            theme: &theme,
            m: &m,
        };
        let song = song_with_a_clip();
        let tracks: Vec<(TrackRow, f32)> = (track_rows(&song, false).into_iter())
            .zip([48.0, 112.0, 176.0])
            .collect();
        let axis = TimeAxis {
            origin: 48.0,
            beat_w: BEAT_PT,
        };
        let rect = Rect::from_min_max(pos2(0.0, 48.0), pos2(1170.0, 380.0));
        let rows = (TimeSig::default(), 64.0, None, GridSize::Auto);
        let out = egui::Context::default().run(egui::RawInput::default(), |ctx| {
            let panel = egui::CentralPanel::default().frame(egui::Frame::NONE);
            panel.show(ctx, |ui| {
                paint_track_rows(ui.painter(), rect, 48.0, &tracks, axis, rows, &cx);
            });
        });
        let want = [
            (47.0, 1.5, 255),
            (67.0, 0.5, half),
            (86.0, 0.5, beat),
            (105.5, 0.5, half),
            (124.5, 0.5, beat),
            (144.0, 0.5, half),
            (162.5, 0.5, beat),
            (182.5, 0.5, half),
            (200.5, 1.5, 255),
        ];
        assert_eq!(lines(&out.shapes, rect.y_range())[..9], want);
    }

    #[test]
    fn only_the_current_tracks_current_clip_has_the_rim() {
        // A one-bar Drums clip from beat 0 (x 66 … 219), and the MiniSynth's (x 219 … 373).
        let mut song = song_with_a_clip();
        song.channels[1].lanes[0].add_clip(0, 4.0);
        let mut rig = Rig::new(song);
        let rim = |rig: &mut Rig| {
            rig.frame(vec![]);
            rig.screen.clips.rim
        };
        assert_eq!(rim(&mut rig), None);
        // A tap makes the MiniSynth's clip current, and its track the current track.
        rig.click(CLIP);
        let synth = rim(&mut rig).expect("a rim");
        assert_eq!(
            (synth.left(), synth.right()),
            (219.0, 373.0),
            "the clip's box"
        );
        assert!((TOP + 128.0..TOP + 192.0).contains(&synth.center().y));
        // A long press selects the Drums clip with its handles; the current clip stays the only one outlined.
        rig.long_press(pos2(80.0, 183.0));
        let drums = ClipRef {
            channel: 1,
            lane: 0,
            id: 1,
        };
        assert_eq!(rig.screen.clips.selected, Some(drums));
        assert_eq!(rim(&mut rig), Some(synth));
        // The Drums track made current (a tap on its empty space after the one that deselects): its track has no
        // current clip, and the MiniSynth's track is no longer current.
        rig.click(pos2(600.0, 183.0));
        rig.click(pos2(600.0, 183.0));
        assert_eq!(rim(&mut rig), None);
    }

    /// The miniature bars (t = 2 px tall) on track row `row`, left to right: (x, colour).
    fn bars(f: &Frame, row: f32) -> Vec<(f32, Color32)> {
        let ys = Rangef::new(TOP + 64.0 * row, TOP + 64.0 * (row + 1.0));
        let mut bars: Vec<(f32, Color32)> = (f.shapes.iter())
            .filter_map(|s| match &s.shape {
                egui::Shape::Rect(r) if r.rect.height() == 2.0 && ys.contains(r.rect.top()) => {
                    Some((r.rect.left(), r.fill))
                }
                _ => None,
            })
            .collect();
        bars.sort_by(|a, b| a.0.total_cmp(&b.0));
        bars
    }

    /// The MiniSynth's clip shown twice (repeats at x 203 and 357; notes on beats 0 and 2 of each), and a Drums clip
    /// with a hit at beat 0.
    fn song_with_repeats() -> Song {
        let mut song = song_with_a_clip();
        song.channels[2].lanes[0].clips[0].visible_len_beats = 8.0;
        song.channels[1].lanes[0].add_clip(0, 4.0).events = vec![Event::Drum {
            chance: Event::ALWAYS,
            pos: 0,
            len_beats: 0.25,
            pad: 0,
            velocity: 100,
            pan: Event::DEFAULT_PAN,
            value: 0x7FFF,
            repeat: 0,
        }];
        song
    }

    #[test]
    fn a_muted_clip_dims_every_repeat() {
        let mut rig = Rig::new(song_with_repeats());
        let plain = bars(&rig.frame(vec![]), 2.0);
        assert_eq!(
            plain.iter().map(|b| b.0).collect::<Vec<_>>(),
            [219.0, 296.0, 373.0, 450.0]
        );
        let bright = plain[0].1;
        assert!(plain.iter().all(|b| b.1 == bright));
        rig.song.channels[2].lanes[0].clips[0].muted = true;
        let muted = bars(&rig.frame(vec![]), 2.0);
        let dim = muted[0].1;
        assert_ne!(dim, bright);
        assert!(muted.iter().all(|b| b.1 == dim));
    }

    #[test]
    fn preview_dims_every_clip_but_the_one_it_plays() {
        let mut rig = Rig::new(song_with_repeats());
        let f = rig.frame(vec![]);
        let (synth, drums) = (bars(&f, 2.0), bars(&f, 1.0));
        assert_eq!(drums.len(), 1);
        rig.preview = Some(ClipKey {
            channel: 2,
            lane: 0,
            id: 1,
        });
        let f = rig.frame(vec![]);
        assert_eq!(bars(&f, 2.0), synth);
        assert_ne!(bars(&f, 1.0)[0].1, drums[0].1);
    }

    #[test]
    fn a_selected_clip_dims_its_repeats_but_the_one_under_the_selection_while_its_handles_show() {
        let mut rig = Rig::new(song_with_repeats());
        let bright = bars(&rig.frame(vec![]), 2.0)[0].1;
        // A tap on repeat 1 (beat 6 of the clip, x 434) selects the clip there with its handles: repeat 0 dims.
        rig.click(pos2(450.0, 246.5));
        let inks: Vec<Color32> = bars(&rig.frame(vec![]), 2.0).iter().map(|b| b.1).collect();
        let dim = inks[0];
        assert_ne!(dim, bright);
        assert_eq!(inks, [dim, dim, bright, bright]);
        let inks = |rig: &mut Rig, row| -> Vec<Color32> {
            bars(&rig.frame(vec![]), row).iter().map(|b| b.1).collect()
        };
        // A drag of the end handle (at x 526.8; pressed 6 points right of it, past the clip on its repeat 2) four beats
        // on: three repeats, and the handle's touch-down kept the picked one.
        // (the loop handle in the upper half of the edge: the clip keeps repeating its loop as it grows)
        let handle = pos2(526.8 + 6.0, TOP + 128.0 + 10.0);
        rig.drag(handle, handle + vec2(4.0 * BEAT_PT, 0.0));
        assert_eq!(rig.clips(2)[0].visible_len_beats, 12.0);
        assert_eq!(inks(&mut rig, 2.0), [dim, dim, bright, bright, dim, dim]);
        // The MiniSynth and the Drums swap places (a track reorder): the selection follows to row 1 with its repeat.
        rig.song.channels.swap(1, 2);
        let swap = |c, l| Some((if c == 1 || c == 2 { 3 - c } else { c }, l));
        rig.screen.clips.rekey(swap);
        rig.selected = 1;
        assert_eq!(inks(&mut rig, 1.0), [dim, dim, bright, bright, dim, dim]);
        // While a touch hides the handles, nothing is dimmed.
        let body = pos2(278.4, 182.5);
        rig.frame(vec![egui::Event::PointerMoved(body)]);
        rig.frame(vec![button(body, true)]);
        assert_eq!(inks(&mut rig, 1.0), [bright; 6]);
    }

    /// The selection's fill boxes (`text` at α 0.10 … 0.20) the frame drew, with their alpha.
    fn selection_fills(f: &Frame) -> Vec<(Rect, u8)> {
        let [tr, tg, tb, _] = theme_colors().text.to_color32().to_srgba_unmultiplied();
        (rects(f).into_iter())
            .filter_map(|(r, fill)| {
                let [cr, cg, cb, a] = fill.to_srgba_unmultiplied();
                // Unmultiplied from about 26/255 of alpha: a few steps off.
                let near = |x: u8, y: u8| x.abs_diff(y) <= 8;
                let text = near(cr, tr) && near(cg, tg) && near(cb, tb);
                // Over the track rows (the transport's dividers are `text` too).
                (text && (25..=52).contains(&a) && f.area.contains_rect(r)).then_some((r, a))
            })
            .collect()
    }

    /// Every stroked rect the frame drew over the track rows.
    fn strokes(f: &Frame) -> Vec<Rect> {
        (f.shapes.iter())
            .filter_map(|s| match &s.shape {
                egui::Shape::Rect(r)
                    if r.stroke.width > 0.0
                        && r.rect.left() >= GRID_X
                        && r.rect.top() >= TOP
                        && r.rect.bottom() <= 380.0 =>
                {
                    Some(r.rect)
                }
                _ => None,
            })
            .collect()
    }

    /// A press held on empty space at `from`, then dragged to `to` and released: a marquee.
    fn marquee(rig: &mut Rig, [from, to]: [Pos2; 2]) {
        rig.frame(vec![egui::Event::PointerMoved(from)]);
        rig.frame(vec![button(from, true)]);
        rig.frames(vec![vec![]; 4]);
        rig.frame(vec![egui::Event::PointerMoved(to)]);
        rig.frame(vec![button(to, false)]);
    }

    /// From the master's empty row (x 400) to (100, 200): across the Drums clip of [`grouped`] and the MiniSynth's.
    const ACROSS: [Pos2; 2] = [pos2(400.0, 119.0), pos2(100.0, 239.0)];

    /// [`song_with_a_clip`] with a one-bar Drums clip from beat 0 (row 1, x 50 … 219.6) besides the MiniSynth's (row 2,
    /// x 219.6 … 373.2).
    fn grouped() -> Song {
        let mut song = song_with_a_clip();
        song.channels[1].lanes[0].add_clip(0, 4.0);
        song
    }

    #[test]
    fn a_marquee_group_gets_one_pulsing_box_over_its_clips_and_no_outline() {
        // One box from the earliest start to the latest end, the first selected row's top (Y_1 = TOP + 64) to the last's
        // bottom (Y_3 = TOP + 192); only the marquee itself is drawn (no outline on the clips after).
        let mut rig = Rig::new(grouped());
        marquee(&mut rig, ACROSS);
        assert_eq!(rig.screen.clips.group.len(), 2);
        let f = rig.frame(vec![]);
        let sbox = Rect::from_min_max(pos2(GRID_X, TOP + 64.0), pos2(373.2, TOP + 192.0));
        let fills: Vec<Rect> = selection_fills(&f).into_iter().map(|f| f.0).collect();
        assert_eq!(fills, [sbox]);
        // (The keys of the group's row have edges, over it.)
        let on: Vec<Rect> = strokes(&f);
        assert!(on.iter().all(|r| !sbox.contains_rect(*r)), "{on:?}");
    }

    #[test]
    fn the_selection_box_pulses_text_at_0_15_plus_0_05_cos_ten_times_a_second_and_comes_to_rest() {
        // A long press selects the MiniSynth's clip without making it current: its box (x 219.6 … 373.2, row 2's
        // TOP + 128 … TOP + 192) and no outline at all. The rig's frames are a tenth of a second apart, as the box asks.
        let mut rig = Rig::new(song_with_a_clip());
        rig.long_press(CLIP);
        let sbox = Rect::from_min_max(pos2(219.6, TOP + 128.0), pos2(373.2, TOP + 192.0));
        let asks =
            |rig: &Rig| (rig.ctx.repaint_causes().iter()).any(|c| c.file.ends_with("clips.rs"));
        let mut light = || {
            let f = rig.frame(vec![]);
            assert_eq!(strokes(&f), []);
            assert!(asks(&rig));
            let fills = selection_fills(&f);
            assert_eq!(fills.len(), 1);
            assert_eq!(fills[0].0, sbox);
            fills[0].1
        };
        let alphas: Vec<u8> = (0..80).map(|_| light()).collect();
        let alpha = |t: f64| {
            let turn = std::f64::consts::TAU * t / (80.0 / 60.0);
            let a = 0.15 + 0.05 * turn.cos() as f32;
            Rgba {
                a,
                ..theme_colors().text
            }
            .to_color32()
            .to_srgba_unmultiplied()[3]
        };
        // The box came with the press, some frames ago; from there it fits to a step of alpha everywhere.
        let fits = |came: usize| {
            (alphas.iter().enumerate())
                .all(|(k, &a)| a.abs_diff(alpha((came + k) as f64 * 0.1)) <= 1)
        };
        assert!((0..12).any(fits), "{alphas:?}");
        assert_eq!(alphas.iter().min().unwrap().abs_diff(26), 0, "0.10");
        assert!(alphas.iter().max().unwrap().abs_diff(51) <= 1, "0.20");
        // Nobody touches anything for twelve seconds: it stays at its brightest, and no more frames are asked for.
        for _ in 0..60 {
            let f = rig.frame(vec![]);
            assert_eq!(selection_fills(&f).len(), 1);
        }
        assert!(!asks(&rig));
        assert!(selection_fills(&rig.frame(vec![]))[0].1.abs_diff(51) <= 1);
        // Deselected: no box, and nothing asks for frames.
        rig.click(pos2(600.0, CLIP.y));
        let f = rig.frame(vec![]);
        assert_eq!(selection_fills(&f), []);
        rig.frames(vec![vec![]; 10]);
        assert!(!asks(&rig));
    }

    /// The selection's grips as the last frame drew them: the start's, the end's, the bar's of an audio clip that can be
    /// stretched. (The loop's key in the title comes from [`loop_key`].)
    fn handle_bodies(rig: &Rig) -> Vec<Rect> {
        let of = |part| (rig.screen.clips.grips.iter()).find(move |(p, _)| *p == part);
        ([Part::Start, Part::End, Part::Scale].into_iter())
            .filter_map(|part| of(part).map(|(_, r)| *r))
            .collect()
    }

    /// [`handle_bodies`] a frame on.
    fn next_handles(rig: &mut Rig) -> Vec<Rect> {
        rig.frame(vec![]);
        handle_bodies(rig)
    }

    /// The key in a clip's title that repeats it.
    fn loop_key(rig: &Rig) -> Option<Rect> {
        let key = |(p, r): &(Part, Rect)| (*p == Part::Loop).then_some(*r);
        rig.screen.clips.grips.iter().find_map(key)
    }

    /// [`song_with_a_clip`] with an Audio Clip channel (3) whose one-bar clip from beat 0 does not loop: row 3, x 50 …
    /// 219.6, y 240 … 304.
    fn with_audio() -> Song {
        let mut song = song_with_a_clip();
        song.add_channel(ChannelKind::AudioClip);
        song.channels[3].lanes[0].add_clip(0, 4.0);
        song
    }

    #[test]
    fn the_handles_are_a_start_and_an_end_capsule_and_a_bar_under_a_lone_audio_clip_that_does_not_loop()
     {
        // A notes clip: a grip on its rim in the middle of its left and right edge, taller than wide, and the key that
        // repeats it inside its title at the right end.
        let mut rig = Rig::new(song_with_a_clip());
        rig.long_press(CLIP);
        rig.frames(vec![vec![]; 3]);
        let h = next_handles(&mut rig);
        assert_eq!(h.len(), 2);
        let clip = Rect::from_x_y_ranges(219.6..=373.2, TOP + 128.0..=TOP + 192.0);
        for (grip, edge) in h.iter().zip([clip.left(), clip.right()]) {
            assert!((grip.center().x - edge).abs() < 4.0, "{grip:?}");
            assert!(grip.height() > grip.width() && clip.y_range().contains(grip.center().y));
        }
        let key = loop_key(&rig).expect("the key");
        assert!(clip.contains_rect(key) && key.right() > clip.right() - 8.0);
        assert!(key.bottom() < h[1].top(), "over the grip: {key:?} {h:?}");
        // An audio clip that does not loop: and the bar, wider than tall, under its right end.
        let mut rig = Rig::new(with_audio());
        rig.long_press(pos2(120.0, 311.0));
        rig.frames(vec![vec![]; 3]);
        let h = next_handles(&mut rig);
        assert_eq!(h.len(), 3);
        assert_eq!(loop_key(&rig), None);
        assert!(
            h[2].width() > h[2].height() && h[2].center().y > 340.0,
            "{h:?}"
        );
        assert!(h[2].center().x < h[1].left() && h[2].center().x > h[0].right());
        // Looping, no bar.
        rig.song.channels[3].lanes[0].clips[0].visible_len_beats = 5.0;
        assert_eq!(next_handles(&mut rig).len(), 2);
        // Nor with two clips selected, even two audio clips that do not loop (the second from beat 5, x 242 … 395.6).
        let mut song = with_audio();
        song.channels[3].lanes[0].add_clip(5 * PPQ, 4.0);
        let mut rig = Rig::new(song);
        marquee(&mut rig, [pos2(414.8, 319.0), pos2(70.0, 339.0)]);
        assert_eq!(rig.screen.clips.group.len(), 2);
        rig.frames(vec![vec![]; 3]);
        let h = next_handles(&mut rig);
        assert!(h.len() == 2 && h[1].right() > 411.6, "{h:?}");
    }

    #[test]
    fn a_handles_touch_hides_by_its_rule_and_a_clips_touch_hides_them_all() {
        // The audio clip's handles: start, end, bar.
        let mut rig = Rig::new(with_audio());
        rig.long_press(pos2(120.0, 311.0));
        rig.frames(vec![vec![]; 3]);
        let all = next_handles(&mut rig);
        let xs = |h: &[Rect]| h.iter().map(|r| r.center().x).collect::<Vec<f32>>();
        let shown = |rig: &mut Rig, at: Pos2| -> Vec<f32> {
            rig.frame(vec![egui::Event::PointerMoved(at)]);
            rig.frame(vec![button(at, true)]);
            let held = xs(&next_handles(rig));
            // Held past 0.3 s: a long press, which keeps the selection (a tap would toggle it).
            rig.frames(vec![vec![]; 3]);
            rig.frame(vec![button(at, false)]);
            rig.frames(vec![vec![]; 3]);
            held
        };
        // The end one hides the bar; the bar hides the other two; the start one hides none.
        let [start, end, bar] = [all[0], all[1], all[2]].map(|r| r.center());
        assert_eq!(shown(&mut rig, end), [start.x, end.x]);
        assert_eq!(shown(&mut rig, bar), [bar.x]);
        assert_eq!(shown(&mut rig, start), [start.x, end.x, bar.x]);
        // A touch on the clip hides them all.
        let mut rig = Rig::new(with_audio());
        rig.long_press(pos2(120.0, 311.0));
        rig.frames(vec![vec![]; 3]);
        assert_eq!(next_handles(&mut rig).len(), 3);
        assert_eq!(shown(&mut rig, pos2(120.0, 311.0)), Vec::<f32>::new());
    }

    #[test]
    fn the_handles_pop_in_grow_while_held_and_wobble_once_let_go() {
        // The other editor handles' animations, e.g. the audio editor's stretch handle. The pop-in is the editors'
        // 1.0515·sin(1.885·(1 − a)), a ← 0.6·a a 60 Hz frame (the rig's frames are 0.1 s: 6 of them); held, a handle
        // grows by up to 10 px over 0.1 s; let go, it wobbles from there, 10·cos(2πs/0.12)·(1 − s/0.3) px for 0.3 s
        // (the knob law). The end grip is 8.64 wide (0.27 U).
        let a = |frames: u32| crate::ui::step_seq::pop_in(0.6, f64::from(frames) * 0.1);
        let end = |rig: &Rig| handle_bodies(rig).get(1).map(|r| r.width());
        let near = |r: f32, want: f32| (r - want).abs() < 1e-3;
        let mut rig = Rig::new(song_with_a_clip());
        rig.long_press(CLIP);
        // Scale 0 on the first frame: nothing drawn yet.
        assert_eq!(next_handles(&mut rig), []);
        let scale = |k| crate::ui::automation::pop_scale(a(k));
        let w = |k: f32, grown: f32| 8.64 * k + grown;
        assert!(near(
            {
                rig.frame(vec![]);
                end(&rig)
            }
            .unwrap(),
            w(scale(1), 0.0)
        ));
        let at = next_handles(&mut rig)[1].center();
        // Held (a long press, which keeps the selection): +10 px from 0.1 s on.
        rig.frame(vec![egui::Event::PointerMoved(at)]);
        rig.frame(vec![button(at, true)]);
        for _ in 0..4 {
            let held = {
                rig.frame(vec![]);
                end(&rig).unwrap()
            };
            assert!(near(held, w(1.0, 10.0)), "{held}");
        }
        rig.frame(vec![button(at, false)]);
        let wobble =
            |s: f64| (10.0 * (std::f64::consts::TAU * s / 0.12).cos() * (1.0 - s / 0.3)) as f32;
        for s in [0.1, 0.2, 0.3] {
            let r = {
                rig.frame(vec![]);
                end(&rig).unwrap()
            };
            assert!(
                near(r, w(1.0, wobble(s))),
                "{s}: {r} vs {}",
                w(1.0, wobble(s))
            );
        }
        assert!(near(
            {
                rig.frame(vec![]);
                end(&rig)
            }
            .unwrap(),
            w(1.0, 0.0)
        ));
    }

    #[test]
    fn a_live_marquee_draws_no_selection_and_its_release_shows_it_popping_in_from_p_0() {
        // The handles come on release after a drag. A clip selected for a while, then a marquee from the master's empty
        // row across the Drums and MiniSynth clips: while it is live its group shows no box and no handles; released,
        // both show, the handles' pop-in from its start (radius 0) and the fill from p = 0 (α 0.20).
        let mut rig = Rig::new(grouped());
        rig.long_press(CLIP);
        rig.frames(vec![vec![]; 10]);
        let [from, to] = ACROSS;
        rig.frame(vec![egui::Event::PointerMoved(from)]);
        rig.frame(vec![button(from, true)]);
        rig.frames(vec![vec![]; 4]);
        rig.frame(vec![egui::Event::PointerMoved(to)]);
        let f = rig.frame(vec![]);
        assert_eq!(rig.screen.clips.group.len(), 2);
        // The only box is the marquee's own (`text` α 0.2).
        let marquee = Rect::from_two_pos(from, to);
        assert_eq!(selection_fills(&f), [(marquee, 51)]);
        assert_eq!(handle_bodies(&rig), []);
        rig.frame(vec![button(to, false)]);
        let f = rig.frame(vec![]);
        let sbox = Rect::from_min_max(pos2(GRID_X, TOP + 64.0), pos2(373.2, TOP + 192.0));
        let alpha = Rgba {
            a: 0.2,
            ..theme_colors().text
        };
        assert_eq!(
            selection_fills(&f),
            [(sbox, alpha.to_color32().to_srgba_unmultiplied()[3])]
        );
        // The handles pop in from scale 0: drawn from the next frame on.
        assert_eq!(handle_bodies(&rig), []);
        assert_eq!(next_handles(&mut rig).len(), 2);
    }

    #[test]
    fn a_touch_in_the_groups_frame_hides_its_handles() {
        // The group's box, on its empty part (row 1 right of the Drums clip): the touch acts on the group whole.
        let mut rig = Rig::new(grouped());
        marquee(&mut rig, ACROSS);
        rig.frames(vec![vec![]; 3]);
        assert_eq!(next_handles(&mut rig).len(), 2);
        let p = pos2(300.0, 183.0);
        rig.frame(vec![egui::Event::PointerMoved(p)]);
        rig.frame(vec![button(p, true)]);
        let f = rig.frame(vec![]);
        assert_eq!(handle_bodies(&rig), []);
        assert_eq!(selection_fills(&f).len(), 1);
    }

    #[test]
    fn a_handles_tap_only_deselects_for_a_clip_and_for_a_group() {
        // An empty-space tap, wherever the handle: the selection goes and no clip becomes current.
        let mut rig = Rig::new(grouped());
        rig.click(CLIP);
        rig.frames(vec![vec![]; 3]);
        assert_eq!(rig.current_clip(), Some(SYNTH_CLIP));
        // The current clip's end handle.
        let end = |rig: &mut Rig| next_handles(rig)[1].center();
        let at = end(&mut rig);
        rig.click(at);
        assert_eq!(rig.screen.clips.selected, None);
        assert_eq!(rig.current_clip(), Some(SYNTH_CLIP));
        // Another clip's (the Drums clip long pressed, not current).
        rig.long_press(pos2(80.0, 183.0));
        rig.frames(vec![vec![]; 3]);
        let at = end(&mut rig);
        rig.click(at);
        assert_eq!(rig.screen.clips.selected, None);
        assert_eq!(rig.current_clip(), Some(SYNTH_CLIP));
        // The group's end handle.
        marquee(&mut rig, ACROSS);
        rig.frames(vec![vec![]; 3]);
        assert_eq!(rig.screen.clips.group.len(), 2);
        let at = end(&mut rig);
        rig.click(at);
        assert_eq!(rig.screen.clips.group, []);
        assert_eq!(rig.current_clip(), Some(SYNTH_CLIP));
    }

    #[test]
    fn the_third_handles_drag_stretches_a_decodable_sample_on_release() {
        // 2 s of silence at 44.1 kHz in the user folder, at 120 BPM: 4 beats, the audio clip's whole loop. Its third
        // handle (the bar under its right end) dragged two beats on: the end law (6 beats), then on release the audio
        // editor's stretch for 1.5 × the sample's 4 beats, the STR1 ratio 1.5 and SYNC on.
        let mut song = with_audio();
        song.tempo_bpm = 120.0;
        let path = crate::flm::chunk::ContentPath::Shorthand {
            root: crate::flm::chunk::ContentRoot::User,
            relative: "My Samples/silence.wav".into(),
        };
        let mut slot = crate::song::SamplerSlot::default();
        slot.file.path = Some(path);
        song.channels[3].lanes[0].clips[0].file.sample = Some(Box::new(slot));
        let wav = crate::sample_cache::tests::wav(&[0; 88_200]);
        USER_FILES.with_borrow_mut(|f| *f = vec![("My Samples/silence.wav", wav)]);
        let mut rig = Rig::new(song);
        rig.click(pos2(120.0, 311.0));
        rig.frames(vec![vec![]; 3]);
        let third = next_handles(&mut rig)[2].center();
        let edits = rig.drag(third, third + vec2(2.0 * BEAT_PT, 0.0));
        USER_FILES.with_borrow_mut(Vec::clear);
        assert_eq!(edits.last(), Some(&Some(SongEdit::Final)));
        let clip = &rig.song.channels[3].lanes[0].clips[0];
        let slot = clip.file.sample.as_deref().unwrap();
        assert_eq!(clip.visible_len_beats, 6.0);
        assert_eq!((slot.file.stretch_mode, slot.file.stretch_ratio), (1, 1.5));
    }

    #[test]
    fn a_groups_handles_resize_each_of_its_clips_by_the_handle_law() {
        // The group's end handle drags every clip's end by the same snapped beat; the start one every start, each at
        // most its end less half a step.
        let mut rig = Rig::new(grouped());
        marquee(&mut rig, ACROSS);
        rig.frames(vec![vec![]; 3]);
        let h = next_handles(&mut rig);
        let (right, left) = (h[1].center(), h[0].center());
        // The left grip lies half under the track heads, at the song's start: its touch reaches into the grid.
        let left = pos2(GRID_X + 6.0, left.y);
        rig.drag(right, right + vec2(BEAT_PT, 0.0));
        let len = |rig: &Rig, c: usize| {
            rig.clips(c)
                .iter()
                .map(|c| c.visible_len_beats)
                .collect::<Vec<_>>()
        };
        assert_eq!((len(&rig, 1), len(&rig, 2)), (vec![5.0], vec![5.0]));
        rig.frame(vec![]);
        rig.drag(left, left + vec2(9.0 * BEAT_PT, 0.0));
        let starts = |rig: &Rig, c: usize| {
            rig.clips(c)
                .iter()
                .map(|c| c.start_tick)
                .collect::<Vec<_>>()
        };
        // Ends at beats 5 and 9: starts 16 ticks (half a step at d = 4) before them.
        assert_eq!(
            (starts(&rig, 1), starts(&rig, 2)),
            (vec![640 - 16], vec![1152 - 16])
        );
    }

    #[test]
    fn a_clip_being_recorded_shows_only_as_its_live_bar() {
        // The live take bar: the take's clip (MiniSynth row, y 176 ..= 239, from beat 4) shows as the bar from its
        // start to the playhead (beat 5), its notes live in it: nothing of it past the bar.
        let mut rig = Rig::new(song_with_a_clip());
        let fills_past = |rig: &mut Rig| {
            let f = rig.frame(vec![]);
            let past = pos2(64.0 + 6.5 * BEAT_PT, 246.5);
            (f.shapes.iter())
                .filter(|s| matches!(&s.shape, egui::Shape::Rect(r) if r.rect.contains(past)))
                .count()
        };
        let drawn = fills_past(&mut rig);
        let id = rig.song.channels[2].lanes[0].clips[0].id;
        rig.screen.takes = vec![LiveTake {
            channel: 2,
            lane: 0,
            start: 512.0,
            end: 640.0,
            clip: Some(id),
        }];
        assert!(
            fills_past(&mut rig) < drawn,
            "the clip is not drawn past the bar"
        );
    }

    #[test]
    fn the_armed_dot_is_a_tenth_of_u_three_tenths_in_from_the_headers_corner() {
        for (ppp, scale) in [(1.0, DEFAULT_UI_SCALE), (2.0, 200)] {
            let m = Metrics::from_pixels_per_point(ppp, scale);
            let header = Rect::from_min_size(pos2(0.0, 100.0), vec2(m.u(1.5), m.u(2.0)));
            let (center, r) = armed_dot(header, &m);
            assert_eq!(center, pos2(m.u(0.3), 100.0 + m.u(0.3)), "ppp {ppp}");
            assert_eq!(r, m.u(0.1), "ppp {ppp}");
        }
    }

    #[test]
    fn a_ruler_range_is_the_play_loop_and_its_plus_menu_edits_the_song_in_one_final_edit() {
        let mut rig = Rig::new(song_with_a_clip());
        // Beats 2 to 6, across the clip's start (it plays 60 at beat 4 and 67 at beat 6).
        rig.select(2.0, 6.0);
        assert_eq!(rig.song.play_loop, Some((256, 768)));
        rig.click_id(Id::new("playlist_region").with("plus"));
        // `Delete space`: the clip's part in the range goes, its rest moves 4 beats earlier; the loop goes too.
        assert_eq!(rig.region_item(6), Some(SongEdit::Final));
        assert_eq!(plays(&rig.song, 2), [(256, 67)]);
        assert_eq!(rig.song.play_loop, None);
        // `Duplicate` keeps it.
        rig.region(2.0, 4.0);
        assert_eq!(rig.region_item(2), Some(SongEdit::Final));
        assert_eq!(rig.song.play_loop, Some((256, 512)));
        assert_eq!(plays(&rig.song, 2), [(256, 67), (512, 67)]);
    }

    #[test]
    fn the_loop_range_shrinks_to_one_snap_unit_or_one_tick_with_snap_off() {
        // Issue #41. Zoomed in to 2^2.5 times the default beat (6.8 U a beat), Auto follows the grid's half steps (16
        // ticks): beat 2 to 2.15 is beat 2 to 2.125.
        let mut rig = Rig::new(song_with_a_clip());
        rig.screen.zoom = 2.5;
        rig.frame(vec![]);
        let beat = |b: f32| b * 2.5f32.exp2();
        rig.select(beat(2.0), beat(2.15));
        assert_eq!(rig.song.play_loop, Some((256, 272)));
        // Snap off, a fresh range (a press on an edge would drag it): one tick.
        (rig.screen.snap.on, rig.song.play_loop) = (false, None);
        rig.select(beat(2.0), beat(2.01));
        assert_eq!(rig.song.play_loop, Some((256, 257)));
    }

    #[test]
    fn the_playlists_playhead_items_need_the_playhead_outside_the_range() {
        // No output: the playhead is at tick 0.
        let mut rig = Rig::new(song_with_a_clip());
        // From beat 2 back to beat 0, under the playhead knob (its square reaches 0.84 beat): beats 0 to 2.
        rig.region(2.0, 0.0);
        assert_eq!(rig.song.play_loop, Some((0, 256)));
        assert_eq!(rig.region_item(3), None);
        assert_eq!(rig.clips(2).len(), 1);
        rig.frame(vec![egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }]);
        // The clip's bar: `Copy to playhead` inserts a copy of it at the song start, pushing the rest.
        rig.region(4.0, 8.0);
        assert_eq!(rig.region_item(3), Some(SongEdit::Final));
        assert_eq!(
            plays(&rig.song, 2),
            [(0, 60), (256, 67), (1024, 60), (1280, 67)]
        );
    }

    #[test]
    fn a_tap_on_the_ruler_asks_for_the_playhead_on_the_nearest_grid_line() {
        let mut rig = Rig::new(song_with_a_clip());
        rig.frame(vec![egui::Event::PointerMoved(ruler(3.4))]);
        rig.frame(vec![button(ruler(3.4), true)]);
        // The beat grid at the default zoom.
        assert_eq!(
            rig.frame(vec![button(ruler(3.4), false)]).playhead,
            Some(384)
        );
        assert_eq!(rig.song.play_loop, None);
    }

    #[test]
    fn a_tap_selects_a_clip_a_second_one_shows_its_buttons_and_a_third_deselects_it() {
        let mut rig = Rig::new(song_with_a_clip());
        assert_eq!(rig.click(CLIP), (None, None));
        assert_eq!(rig.screen.clips.selected, Some(SYNTH_CLIP));
        assert_eq!(rig.current_clip(), Some(SYNTH_CLIP));
        assert_eq!(rig.selected, 2, "its channel takes the keyboard");
        // Current and selected: the next tap (released 0.4 s later, no double tap) brings its buttons.
        let row = Id::new(("clip_button", 0_usize));
        assert!(rig.rect_of(row).is_none());
        rig.frame(vec![]);
        assert_eq!(rig.click(CLIP), (None, None));
        assert_eq!(rig.screen.clips.selected, Some(SYNTH_CLIP));
        assert!(rig.rect_of(row).is_some());
        // A tap while they show deselects it; it stays current.
        rig.frames(vec![vec![]; 3]);
        assert_eq!(rig.click(CLIP), (None, None));
        assert_eq!(rig.screen.clips.selected, None);
        assert_eq!(rig.current_clip(), Some(SYNTH_CLIP));
        // And the next selects it again.
        rig.frame(vec![]);
        rig.click(CLIP);
        assert_eq!(rig.screen.clips.selected, Some(SYNTH_CLIP));
    }

    #[test]
    fn a_tap_beside_a_clip_deselects_then_toggles_the_insert_menu_whose_new_clip_adds_a_bar() {
        let mut rig = Rig::new(song_with_a_clip());
        rig.click(CLIP);
        // Past the clip's end and its end handle, in beat 9.2 of the same (current) track: first it only deselects.
        let beside = pos2(GRID_X + 9.2 * BEAT_PT, CLIP.y);
        assert_eq!(rig.click(beside), (None, None));
        assert_eq!(rig.screen.clips.selected, None);
        assert!(!rig.plus_shown());
        // Then the insert menu; a second tap on that cell hides it, a third shows it again.
        assert_eq!(rig.click(beside), (None, None));
        assert!(rig.plus_shown());
        rig.click(beside);
        assert!(!rig.plus_shown());
        rig.click(beside);
        assert!(rig.plus_shown());
        assert_eq!(rig.clips(2).len(), 1);
        // `New Clip` adds a bar at the snapped beat (beat 9: a beat at this zoom), current and selected.
        assert_eq!(rig.plus().0, Some(SongEdit::Final));
        let added = &rig.clips(2)[1];
        assert_eq!(
            (added.id, added.start_tick, added.loop_len_beats),
            (2, 1152, 4.0)
        );
        let new = ClipRef {
            id: 2,
            ..SYNTH_CLIP
        };
        assert_eq!(rig.screen.clips.selected, Some(new));
        assert_eq!(rig.current_clip(), Some(new));
        assert!(!rig.plus_shown());
        // A tap on another cell of the track moves it there; any other press hides it.
        let further = pos2(GRID_X + 14.3 * BEAT_PT, CLIP.y);
        rig.click(further);
        rig.click(further);
        assert!(rig.plus_shown());
        rig.click(further + vec2(2.0 * BEAT_PT, 0.0));
        assert!(rig.plus_shown());
        rig.click(pos2(600.0, 119.0));
        assert!(!rig.plus_shown());
    }

    #[test]
    fn a_tap_on_another_tracks_empty_space_makes_it_current_and_new_clip_adds_a_clip_there() {
        let mut rig = Rig::new(song_with_a_clip());
        rig.selected = 2;
        // The drums' track is not current: the first tap makes it so (its channel takes the keyboard).
        let drums = pos2(GRID_X + 0.3 * BEAT_PT, 183.0);
        assert_eq!(rig.click(drums), (None, None));
        assert_eq!(rig.selected, 1);
        assert!(!rig.plus_shown());
        rig.click(drums);
        assert_eq!(rig.plus().0, Some(SongEdit::Final));
        assert_eq!(rig.clips(1)[0].start_tick, 0);
        // Honeydew change (#124): the master's automation track (current, its keys silent) takes a new clip
        // too, a bar at the snapped beat (14), driving the track's target: the master's Level (its volume).
        let master = pos2(600.0, 119.0);
        for _ in 0..2 {
            assert_eq!(rig.click(master), (None, None));
            assert!(!rig.plus_shown());
        }
        rig.click(master);
        assert!(rig.plus_shown());
        assert_eq!(rig.plus().0, Some(SongEdit::Final));
        let added = &rig.clips(0)[1];
        assert_eq!((added.start_tick, added.loop_len_beats), (14 * PPQ, 4.0));
        let level = crate::song::AutomationTarget {
            instance_id: 0,
            param: 0,
        };
        assert_eq!(rig.song.channels[0].lanes[0].target, Some(level));
        assert_eq!(rig.selected, 0);
    }

    #[test]
    fn a_double_tap_on_a_clip_opens_its_editor_and_the_window_is_0_3_s_release_to_release() {
        let mut rig = Rig::new(song_with_a_clip());
        let edit = Nav::EditClip(ClipKey {
            channel: 2,
            lane: 0,
            id: 1,
        });
        // Select, then within 0.3 s open; the second tap leaves the selection as it was.
        assert_eq!(rig.double_tap(CLIP), (None, Some(edit)));
        assert_eq!(rig.screen.clips.selected, Some(SYNTH_CLIP));
        // Released 0.3 s apart: no double tap (the second tap deselects).
        for _ in 0..3 {
            rig.frame(vec![]);
        }
        assert_eq!(rig.click(CLIP), (None, None));
        assert_eq!(rig.screen.clips.selected, None);
        // A quick tap on a clip that is not current never opens: it makes it current.
        let mut song = song_with_a_clip();
        song.channels[1].lanes[0].add_clip(0, 4.0);
        let mut rig = Rig::new(song);
        let drums = pos2(GRID_X + 0.4 * BEAT_PT, 183.0);
        rig.frames(vec![
            vec![egui::Event::PointerMoved(CLIP)],
            vec![button(CLIP, true)],
            vec![button(CLIP, false)],
            vec![egui::Event::PointerMoved(drums)],
            vec![button(drums, true)],
        ]);
        assert_eq!(rig.frame(vec![button(drums, false)]).nav, None);
        let drum_clip = ClipRef {
            channel: 1,
            lane: 0,
            id: 1,
        };
        assert_eq!(rig.current_clip(), Some(drum_clip));
    }

    #[test]
    fn a_long_press_on_a_clip_shows_its_handles_and_row_without_making_it_current() {
        let mut song = song_with_a_clip();
        song.channels[1].lanes[0].add_clip(0, 4.0);
        let mut rig = Rig::new(song);
        rig.click(CLIP);
        let drums = pos2(GRID_X + 0.4 * BEAT_PT, 183.0);
        rig.long_press(drums);
        let drum_clip = ClipRef {
            channel: 1,
            lane: 0,
            id: 1,
        };
        assert_eq!(rig.screen.clips.selected, Some(drum_clip));
        assert_eq!(rig.current_clip(), Some(SYNTH_CLIP));
        assert_eq!(rig.selected, 2);
        rig.frames(vec![vec![]; 3]);
        assert_eq!(handle_bodies(&rig).len(), 2);
        // Its buttons wait for a touch on it once it is selected; a long press there keeps it selected.
        let row = Id::new(("clip_button", 0_usize));
        assert!(rig.rect_of(row).is_none());
        rig.long_press(drums);
        assert!(rig.rect_of(row).is_some());
        assert_eq!(rig.screen.clips.selected, Some(drum_clip));
    }

    /// The filled rects of `f` centred on `at`, as their sizes.
    fn squares(f: &Frame, at: Pos2) -> Vec<f32> {
        (f.shapes.iter())
            .filter_map(|s| match &s.shape {
                egui::Shape::Rect(r) if (r.rect.center() - at).length() < 0.5 => {
                    Some(r.rect.width())
                }
                _ => None,
            })
            .collect()
    }

    /// The song with a drum clip under the MiniSynth's (both beats 4 to 8, rows 1 and 2).
    fn two_rows() -> Song {
        let mut song = song_with_a_clip();
        song.channels[1].lanes[0].add_clip(512, 4.0);
        song
    }

    const DRUM_CLIP: ClipRef = ClipRef {
        channel: 1,
        lane: 0,
        id: 1,
    };

    #[test]
    fn the_shared_long_press_time_and_calm_zone_decide_a_touch_on_a_clip() {
        // `gesture::LONG_PRESS_S` and `CALM_U` (0.3 s; 0.5 U, 16 points at U = 32) on a clip that is not current:
        // released at 0.28 s, or moved 0.45 U, the press is a tap (it makes the clip current); at 0.32 s it is a long
        // press (selected, not current); moved 0.55 U before its 300 ms it is cancelled (nothing).
        let after = |secs: f64, by: f32| {
            let mut rig = Rig::new(song_with_a_clip());
            rig.frame(vec![egui::Event::PointerMoved(CLIP)]);
            rig.frame(vec![button(CLIP, true)]);
            let mut to = CLIP;
            // Each frame is 0.1 s on, the release's too.
            let mut held = 0.1;
            if by != 0.0 {
                to = CLIP + vec2(by, 0.0);
                rig.frame(vec![egui::Event::PointerMoved(to)]);
                held += 0.1;
            }
            rig.time += secs - held;
            rig.frame(vec![button(to, false)]);
            (rig.current_clip(), rig.screen.clips.selected)
        };
        let synth = Some(SYNTH_CLIP);
        assert_eq!(after(0.28, 0.0), (synth, synth));
        assert_eq!(after(0.32, 0.0), (None, synth));
        assert_eq!(after(0.2, 0.45 * 32.0), (synth, synth));
        assert_eq!(after(0.2, 0.55 * 32.0), (None, None));
    }

    #[test]
    fn a_long_press_on_empty_space_grows_the_marquee_and_its_drag_selects_the_clips_it_touches_live()
     {
        let mut rig = Rig::new(two_rows());
        let from = pos2(GRID_X + 0.4 * BEAT_PT, 183.0);
        rig.frame(vec![egui::Event::PointerMoved(from)]);
        rig.frame(vec![button(from, true)]);
        rig.frame(vec![]);
        // 0.2 s in: 3 U·(4.4333·0.2 − 0.33) (U = 32).
        let f = rig.frame(vec![]);
        let side = 96.0 * (0.2 * 4.4333 - 0.33);
        assert!(
            squares(&f, from).iter().any(|w| (w - side).abs() < 0.5),
            "{:?}",
            squares(&f, from)
        );
        rig.frame(vec![]);
        let f = rig.frame(vec![]);
        assert!(!squares(&f, from).iter().any(|w| (w - 96.0).abs() < 0.5));
        assert_eq!(rig.screen.clips.selected, None);
        // Dragged into the MiniSynth's clip: the rectangle touches both clips, the selection already.
        let to = CLIP;
        rig.frame(vec![egui::Event::PointerMoved(to)]);
        assert_eq!(rig.screen.clips.selected, None);
        assert_eq!(rig.screen.clips.group, [DRUM_CLIP, SYNTH_CLIP]);
        rig.frame(vec![button(to, false)]);
        assert!(rig.rest_of(Id::new(("clip_button", 0_usize))).is_some());
        // The group's Delete takes both, as one edit.
        assert_eq!(
            rig.click_id(Id::new(("clip_button", 2_usize))).0,
            Some(SongEdit::Final)
        );
        assert!(rig.clips(1).is_empty() && rig.clips(2).is_empty());
    }

    #[test]
    fn the_group_moves_as_one_and_a_tap_on_one_of_its_clips_makes_it_the_selection() {
        let mut rig = Rig::new(two_rows());
        let from = pos2(GRID_X + 0.4 * BEAT_PT, 183.0);
        let to = CLIP;
        rig.frames(vec![
            vec![egui::Event::PointerMoved(from)],
            vec![button(from, true)],
            vec![],
            vec![],
            vec![],
            vec![egui::Event::PointerMoved(to)],
            vec![button(to, false)],
        ]);
        assert_eq!(rig.screen.clips.group, [DRUM_CLIP, SYNTH_CLIP]);
        // A drag in its frame moves both a beat on at once.
        let edits = rig.drag(CLIP, CLIP + vec2(BEAT_PT, 0.0));
        assert_eq!(edits.last(), Some(&Some(SongEdit::Final)));
        assert_eq!(
            (rig.clips(1)[0].start_tick, rig.clips(2)[0].start_tick),
            (640, 640)
        );
        // A tap on one: the group goes, the clip is current and selected.
        rig.frame(vec![]);
        rig.click(CLIP + vec2(BEAT_PT, 0.0));
        assert!(rig.screen.clips.group.is_empty());
        assert_eq!(rig.screen.clips.selected, Some(SYNTH_CLIP));
        assert_eq!(rig.current_clip(), Some(SYNTH_CLIP));
    }

    #[test]
    fn a_shown_rows_card_pops_in() {
        // From nothing on the frame the row shows.
        let mut rig = Rig::new(song_with_a_clip());
        // The floating row is one rounded `menuFill` card, 4 slots of 1.6 U by 1.5 U (204.8 × 48 points at U = 32).
        let menu_fill = theme_colors().menu_fill.to_color32();
        let heights = |f: &Frame| -> Vec<f32> {
            (rects(f).into_iter())
                .filter(|(r, fill)| {
                    *fill == menu_fill && (r.width() / r.height() - 204.8 / 48.0).abs() < 0.05
                })
                .map(|(r, _)| r.height())
                .collect()
        };
        rig.frame(vec![egui::Event::PointerMoved(CLIP)]);
        rig.frame(vec![button(CLIP, true)]);
        let shown = rig.frame(vec![button(CLIP, false)]);
        // The first frame, the pop-in at 0: the card has no size yet.
        assert!(heights(&shown).iter().all(|&h| h < 1.0));
        // 0.1 s on (6 frames at 60 Hz): past full size; then 48 points, as the settled card.
        let next = heights(&rig.frame(vec![]));
        assert!(next.iter().all(|&h| h > 48.0), "{next:?}");
        let settled = heights(&rig.frame(vec![]));
        assert!(
            settled.iter().all(|&h| (h - 48.0).abs() < 1e-3),
            "{settled:?}"
        );
    }

    #[test]
    fn a_clip_that_is_not_current_drags_only_after_300_ms_and_an_earlier_move_cancels_the_touch() {
        let mut rig = Rig::new(song_with_a_clip());
        // Moved 0.1 s after the touch-down: cancelled, the selection hidden, nothing moved.
        let edits = rig.drag(CLIP, CLIP + vec2(2.0 * BEAT_PT, 0.0));
        assert!(edits.iter().all(Option::is_none), "{edits:?}");
        assert_eq!(rig.clips(2)[0].start_tick, 512);
        assert_eq!(rig.screen.clips.selected, None);
        assert_eq!(rig.current_clip(), None);
        // Held 0.4 s first: it drags (and stays not current).
        let to = CLIP + vec2(2.0 * BEAT_PT, 0.0);
        let (edit, _) = rig.frames(vec![
            vec![egui::Event::PointerMoved(CLIP)],
            vec![button(CLIP, true)],
            vec![],
            vec![],
            vec![],
            vec![egui::Event::PointerMoved(to)],
            vec![button(to, false)],
        ]);
        assert_eq!(edit, Some(SongEdit::Final));
        assert_eq!(rig.clips(2)[0].start_tick, 768);
        assert_eq!(rig.screen.clips.selected, Some(SYNTH_CLIP));
        assert_eq!(rig.current_clip(), None);
    }

    #[test]
    fn dragging_a_clip_moves_it_on_the_beat_grid_and_its_release_is_the_final_edit() {
        let mut rig = Rig::new(song_with_a_clip());
        // Current, it drags at once.
        rig.current();
        // Up and right by 1.4 beats: it stays in its row, one beat later.
        let edits = rig.drag(CLIP, CLIP + vec2(1.4 * BEAT_PT, -30.0));
        assert_eq!(rig.clips(2)[0].start_tick, 640);
        assert!(edits.contains(&Some(SongEdit::Ongoing)), "{edits:?}");
        assert_eq!(edits.last(), Some(&Some(SongEdit::Final)));
        assert_eq!(
            rig.screen.clips.selected,
            Some(ClipRef {
                channel: 2,
                lane: 0,
                id: 1
            })
        );
        // The drag did not pan the playlist.
        assert_eq!((rig.screen.scroll_x, rig.screen.scroll_y), (0.0, 0.0));
    }

    #[test]
    fn a_notes_clip_drags_onto_another_channels_notes_track_but_never_onto_a_drum_or_audio_row() {
        // Clips drag between tracks of any channel by lane kind. Rows: the master, Drums (1), the MiniSynth (2) with
        // its clip, an audio channel (3) and a second MiniSynth (4).
        let mut song = song_with_a_clip();
        song.add_channel(ChannelKind::AudioClip);
        song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
        let mut rig = Rig::new(song);
        rig.current();
        let row = |i: f32| pos2(CLIP.x, TOP + 64.0 * i + 32.0);
        // Over the drum row, then the audio row (as near the second synth's row as its own): it stays on its own.
        rig.drag(CLIP, row(1.0));
        rig.drag(CLIP, row(3.0));
        assert_eq!(rig.clips(2).len(), 1);
        // Over the second synth's row: it moves there, still the current and selected clip.
        let edits = rig.drag(CLIP, row(4.0));
        assert!(rig.clips(2).is_empty());
        assert_eq!(rig.clips(4).len(), 1);
        let moved = ClipRef {
            channel: 4,
            lane: 0,
            id: 1,
        };
        assert_eq!(rig.current_clip(), Some(moved));
        assert_eq!(rig.screen.clips.selected, Some(moved));
        assert_eq!(edits.last(), Some(&Some(SongEdit::Final)));
    }

    #[test]
    fn a_tap_on_a_clip_makes_its_channel_current_the_masters_too() {
        let mut song = song_with_a_clip();
        // A clip on the master's automation lane, from a file (the rig's song has one at beat 60 already).
        song.channels[0].lanes[0].add_clip(512, 4.0);
        let mut rig = Rig::new(song);
        assert_eq!(rig.selected, 1);
        rig.click(CLIP);
        assert_eq!(rig.selected, 2);
        rig.click(pos2(CLIP.x, 119.0));
        assert_eq!(
            rig.screen.clips.selected,
            Some(ClipRef {
                channel: 0,
                lane: 0,
                id: 2
            })
        );
        assert_eq!(rig.selected, 0);
    }

    #[test]
    fn a_drag_ends_with_exactly_one_final_edit_even_when_it_comes_back_to_its_start() {
        let finals = |edits: &[Option<SongEdit>]| {
            edits
                .iter()
                .filter(|&&e| e == Some(SongEdit::Final))
                .count()
        };
        let mut rig = Rig::new(song_with_a_clip());
        rig.current();
        let away = CLIP + vec2(2.0 * BEAT_PT, 0.0);
        let edits: Vec<_> = [
            vec![egui::Event::PointerMoved(CLIP)],
            vec![button(CLIP, true)],
            vec![egui::Event::PointerMoved(away)],
            vec![egui::Event::PointerMoved(CLIP)],
            vec![button(CLIP, false)],
        ]
        .into_iter()
        .map(|events| rig.frame(events).edit)
        .collect();
        assert_eq!(rig.clips(2)[0].start_tick, 512);
        assert_eq!(finals(&edits), 1, "{edits:?}");
        let edits = rig.drag(CLIP, away);
        assert_eq!(rig.clips(2)[0].start_tick, 768);
        assert_eq!(finals(&edits), 1, "{edits:?}");
    }

    #[test]
    fn a_pinch_that_starts_on_a_clip_leaves_the_clip_where_it_was() {
        use egui::TouchPhase::{End, Move, Start};
        let touch = |id, phase, pos| egui::Event::Touch {
            device_id: egui::TouchDeviceId(1),
            id: egui::TouchId(id),
            phase,
            pos,
            force: None,
        };
        // The first finger drives the pointer, as an integration does.
        let first = |phase, pos| {
            let pointer = match phase {
                Start => vec![button(pos, true)],
                Move => vec![egui::Event::PointerMoved(pos)],
                _ => vec![button(pos, false), egui::Event::PointerGone],
            };
            [vec![touch(1, phase, pos)], pointer].concat()
        };
        let mut rig = Rig::new(song_with_a_clip());
        rig.current();
        // Its visible length is the loop's (stored as 0).
        let before = rig.clips(2)[0].clone();
        let (away, other) = (CLIP + vec2(2.0 * BEAT_PT, 0.0), CLIP + vec2(300.0, 0.0));
        rig.frame(vec![egui::Event::PointerMoved(CLIP)]);
        let edits: Vec<_> = [
            first(Start, CLIP),
            first(Move, away),
            vec![touch(2, Start, other)],
            first(Move, away - vec2(BEAT_PT, 0.0)),
            vec![touch(2, Move, other + vec2(BEAT_PT, 0.0))],
            // The second finger lifts first; the first one moves on.
            vec![touch(2, End, other + vec2(BEAT_PT, 0.0))],
            first(Move, away + vec2(BEAT_PT, 0.0)),
            first(End, away + vec2(BEAT_PT, 0.0)),
        ]
        .into_iter()
        .map(|events| rig.frame(events).edit)
        .collect();
        assert_eq!(rig.clips(2)[0], before);
        assert_ne!(rig.screen.zoom, 0.0, "no pinch");
        // The drag's ongoing edits, then one final edit when the second finger lands, and nothing after it.
        assert_eq!(edits[1], Some(SongEdit::Ongoing), "{edits:?}");
        assert_eq!(edits[2], Some(SongEdit::Final), "{edits:?}");
        assert!(edits[3..].iter().all(Option::is_none), "{edits:?}");

        // The second finger lands before the first one moves: the drag that starts then writes nothing.
        let mut rig = Rig::new(song_with_a_clip());
        rig.current();
        rig.frame(vec![egui::Event::PointerMoved(CLIP)]);
        let edits: Vec<_> = [
            first(Start, CLIP),
            vec![touch(2, Start, other)],
            first(Move, away),
            vec![touch(2, End, other)],
            first(End, away),
        ]
        .into_iter()
        .map(|events| rig.frame(events).edit)
        .collect();
        assert_eq!(rig.clips(2)[0], before);
        assert!(edits.iter().all(Option::is_none), "{edits:?}");
    }

    /// Touch `id`'s `phase` at `pos`; the first finger (1) also drives the pointer, as an integration does.
    fn finger(id: u64, phase: egui::TouchPhase, pos: Pos2) -> Vec<egui::Event> {
        use egui::TouchPhase::{Move, Start};
        let touch = egui::Event::Touch {
            device_id: egui::TouchDeviceId(1),
            id: egui::TouchId(id),
            phase,
            pos,
            force: None,
        };
        let pointer = match (id, phase) {
            (1, Start) => vec![button(pos, true)],
            (1, Move) => vec![egui::Event::PointerMoved(pos)],
            (1, _) => vec![button(pos, false), egui::Event::PointerGone],
            _ => vec![],
        };
        [vec![touch], pointer].concat()
    }

    #[test]
    fn a_pinch_on_a_held_clip_that_is_not_current_puts_the_selection_back() {
        use egui::TouchPhase::{End, Start};
        let mut rig = Rig::new(two_rows());
        // The drum clip selected; the second finger lands while the first holds the synth clip.
        rig.long_press(pos2(CLIP.x, 183.0));
        assert_eq!(rig.screen.clips.selected, Some(DRUM_CLIP));
        let other = CLIP + vec2(300.0, 0.0);
        rig.frame(vec![egui::Event::PointerMoved(CLIP)]);
        rig.frame(finger(1, Start, CLIP));
        assert_eq!(
            rig.screen.clips.selected,
            Some(SYNTH_CLIP),
            "the touch-down's"
        );
        let (edit, _) = rig.frames(vec![
            finger(2, Start, other),
            vec![],
            vec![],
            vec![],
            finger(2, End, other),
            finger(1, End, CLIP),
        ]);
        assert_eq!(edit, None);
        assert_eq!(rig.screen.clips.selected, Some(DRUM_CLIP));
        assert_eq!(rig.clips(2)[0].start_tick, 512);
    }

    #[test]
    fn a_pinch_during_a_group_drag_puts_every_clip_back_in_one_final_edit() {
        use egui::TouchPhase::{End, Move, Start};
        let mut rig = Rig::new(two_rows());
        let from = pos2(GRID_X + 0.4 * BEAT_PT, 183.0);
        rig.frames(vec![
            vec![egui::Event::PointerMoved(from)],
            vec![button(from, true)],
            vec![],
            vec![],
            vec![],
            vec![egui::Event::PointerMoved(CLIP)],
            vec![button(CLIP, false)],
        ]);
        assert_eq!(rig.screen.clips.group, [DRUM_CLIP, SYNTH_CLIP]);
        let starts = |rig: &Rig| (rig.clips(1)[0].start_tick, rig.clips(2)[0].start_tick);
        let (away, other) = (CLIP + vec2(2.0 * BEAT_PT, 0.0), CLIP + vec2(300.0, 0.0));
        rig.frame(vec![egui::Event::PointerMoved(CLIP)]);
        rig.frame(finger(1, Start, CLIP));
        assert_eq!(
            rig.frame(finger(1, Move, away)).edit,
            Some(SongEdit::Ongoing)
        );
        assert_eq!(starts(&rig), (768, 768), "both moved");
        assert_eq!(
            rig.frame(finger(2, Start, other)).edit,
            Some(SongEdit::Final)
        );
        assert_eq!(starts(&rig), (512, 512), "both back");
        let (edit, _) = rig.frames(vec![
            finger(1, Move, away + vec2(BEAT_PT, 0.0)),
            finger(2, End, other),
            finger(1, End, away),
        ]);
        assert_eq!(edit, None);
        assert_eq!(starts(&rig), (512, 512));
    }

    #[test]
    fn a_quick_pinch_on_an_empty_lane_adds_no_clip() {
        use egui::TouchPhase::{End, Move, Start};
        let touch = |id, phase, pos| egui::Event::Touch {
            device_id: egui::TouchDeviceId(1),
            id: egui::TouchId(id),
            phase,
            pos,
            force: None,
        };
        // A drum clip at beat 60, so that the time has room to scroll (0 … twice the song's length).
        let mut song = song_with_a_clip();
        song.channels[1].lanes[0].add_clip(60 * PPQ, 4.0);
        let mut rig = Rig::new(song);
        // Beat 8 of the MiniSynth lane; the first finger stays put while the second one moves.
        let (at, other) = (pos2(GRID_X + 8.6 * BEAT_PT, CLIP.y), pos2(800.0, CLIP.y));
        let edits: Vec<_> = [
            vec![egui::Event::PointerMoved(at)],
            vec![touch(1, Start, at), button(at, true)],
            vec![touch(2, Start, other)],
            vec![touch(2, Move, other + vec2(BEAT_PT, 0.0))],
            vec![touch(2, End, other + vec2(BEAT_PT, 0.0))],
            vec![
                touch(1, End, at),
                button(at, false),
                egui::Event::PointerGone,
            ],
        ]
        .into_iter()
        .map(|events| rig.frame(events).edit)
        .collect();
        assert!(edits.iter().all(Option::is_none), "{edits:?}");
        assert_eq!(rig.clips(2).len(), 1);
        assert_eq!(rig.selected, 1, "the pinch made no track current");
        // Taps after it still do: the track becomes current, then `New Clip` adds a clip.
        rig.click(at);
        assert_eq!(rig.selected, 2);
        rig.click(at);
        assert_eq!(rig.plus().0, Some(SongEdit::Final));
        assert_eq!(rig.clips(2).len(), 2);
    }

    #[test]
    fn a_focus_loss_ends_a_clip_drag_and_a_stale_press_drags_nothing() {
        let mut rig = Rig::new(song_with_a_clip());
        rig.current();
        let step = |k: f32| CLIP + vec2(k * BEAT_PT, 0.0);
        let edits: Vec<_> = [
            vec![egui::Event::PointerMoved(CLIP)],
            vec![button(CLIP, true)],
            vec![egui::Event::PointerMoved(step(1.0))],
            vec![egui::Event::WindowFocused(false)],
            // egui keeps the button down: back in the window, the pointer only hovers.
            vec![
                egui::Event::WindowFocused(true),
                egui::Event::PointerMoved(step(3.0)),
            ],
            vec![egui::Event::PointerMoved(step(4.0))],
        ]
        .into_iter()
        .map(|events| rig.frame(events).edit)
        .collect();
        assert_eq!(rig.clips(2)[0].start_tick, 640);
        assert_eq!(
            edits[2..],
            [Some(SongEdit::Ongoing), Some(SongEdit::Final), None, None]
        );
        // A press gone stale before it moved: the hover that egui takes for its drag moves nothing either.
        let mut rig = Rig::new(song_with_a_clip());
        rig.current();
        let edits: Vec<_> = [
            vec![egui::Event::PointerMoved(CLIP)],
            vec![button(CLIP, true)],
            vec![egui::Event::WindowFocused(false)],
            vec![egui::Event::PointerMoved(step(1.0))],
            vec![egui::Event::PointerMoved(step(2.0))],
        ]
        .into_iter()
        .map(|events| rig.frame(events).edit)
        .collect();
        assert_eq!(rig.clips(2)[0].start_tick, 512);
        assert!(edits.iter().all(Option::is_none), "{edits:?}");
    }

    #[test]
    fn a_move_that_arrives_with_the_lift_still_moves_the_clip() {
        let mut rig = Rig::new(song_with_a_clip());
        rig.current();
        let to = CLIP + vec2(2.0 * BEAT_PT, 0.0);
        rig.frame(vec![egui::Event::PointerMoved(CLIP)]);
        rig.frame(vec![button(CLIP, true)]);
        rig.frame(vec![egui::Event::PointerMoved(CLIP + vec2(BEAT_PT, 0.0))]);
        assert_eq!(rig.clips(2)[0].start_tick, 640);
        // A touch: the last move, the lift and the pointer gone in one frame.
        let f = rig.frame(vec![
            egui::Event::PointerMoved(to),
            button(to, false),
            egui::Event::PointerGone,
        ]);
        assert_eq!(rig.clips(2)[0].start_tick, 768);
        assert_eq!(f.edit, Some(SongEdit::Final));
    }

    #[test]
    fn a_drag_that_starts_on_a_floating_button_moves_nothing_under_it() {
        let mut song = song_with_a_clip();
        // Two bars on the drums, under the MiniSynth clip's buttons.
        song.channels[1].lanes[0].add_clip(0, 8.0);
        let mut rig = Rig::new(song);
        rig.buttons(CLIP);
        let copy = rig.rect_of(Id::new(("clip_button", 0_usize))).unwrap();
        let edits = rig.drag(copy.center(), copy.center() + vec2(2.0 * BEAT_PT, 0.0));
        assert!(edits.iter().all(Option::is_none), "{edits:?}");
        assert_eq!(rig.clips(1)[0].start_tick, 0);
        assert_eq!(
            rig.screen.clips.selected,
            Some(ClipRef {
                channel: 2,
                lane: 0,
                id: 1
            })
        );
        assert_eq!(rig.screen.scroll_x, 0.0);
    }

    #[test]
    fn a_clip_near_the_last_tick_scrolled_to_draws_without_overflow() {
        // A clip no song makes, but a file can hold: the beat lines over it lie past u32 ticks.
        let mut song = song_with_a_clip();
        let clip = &mut song.channels[2].lanes[0].clips[0];
        (clip.start_tick, clip.visible_len_beats) = (u32::MAX - 10_000, 1000.0);
        let mut rig = Rig::new(song);
        rig.screen.scroll_x = f64::from(u32::MAX / PPQ) + 100.0;
        rig.frame(vec![]);
    }

    #[test]
    fn a_narrow_selected_clip_still_moves_from_most_of_its_width() {
        let mut song = song_with_a_clip();
        // A beat long: 38.4 points, little more than a handle's 1 U zone. The start handle's zone takes its left third
        // at most.
        song.channels[2].lanes[0].clips[0].visible_len_beats = 1.0;
        let mut rig = Rig::new(song);
        let at = pos2(219.6 + 0.4 * BEAT_PT, CLIP.y);
        rig.click(at);
        rig.drag(at, at + vec2(BEAT_PT, 0.0));
        let clip = &rig.clips(2)[0];
        assert_eq!((clip.start_tick, clip.visible_len_beats), (640, 1.0));
    }

    #[test]
    fn a_change_from_outside_mid_drag_ends_the_drag() {
        let mut rig = Rig::new(song_with_a_clip());
        rig.current();
        let to = CLIP + vec2(2.0 * BEAT_PT, 0.0);
        rig.frame(vec![egui::Event::PointerMoved(CLIP)]);
        rig.frame(vec![button(CLIP, true)]);
        rig.frame(vec![egui::Event::PointerMoved(CLIP + vec2(BEAT_PT, 0.0))]);
        assert_eq!(rig.clips(2)[0].start_tick, 640);
        // An undo puts the clip back while the button is still down.
        rig.song.channels[2].lanes[0].clips[0].start_tick = 512;
        let edits: Vec<_> = [vec![egui::Event::PointerMoved(to)], vec![button(to, false)]]
            .into_iter()
            .map(|events| rig.frame(events).edit)
            .collect();
        assert_eq!(rig.clips(2)[0].start_tick, 512);
        assert_eq!(edits, [None, None]);
    }

    #[test]
    fn the_key_in_the_title_repeats_the_clip_and_its_end_grip_only_lengthens_it() {
        let mut rig = Rig::new(song_with_a_clip());
        rig.click(CLIP);
        let before = rig.clips(2)[0].clone();
        assert_eq!(before.loop_len_beats, 4.0);
        rig.frames(vec![vec![]; 3]);
        let top = loop_key(&rig).expect("the key").center();
        rig.drag(top, top + vec2(2.0 * BEAT_PT, 0.0));
        let clip = &rig.clips(2)[0];
        // Two beats on: 6 beats long, still looping every 4: the pattern repeats from the old end.
        assert_eq!((clip.visible_len_beats, clip.loop_len_beats), (6.0, 4.0));
        // The end handle below lengthens without repeating: the loop grows with the clip.
        let mut rig = Rig::new(song_with_a_clip());
        rig.click(CLIP);
        rig.frames(vec![vec![]; 3]);
        let bottom = handle_bodies(&rig)[1].center();
        rig.drag(bottom, bottom + vec2(2.0 * BEAT_PT, 0.0));
        let clip = &rig.clips(2)[0];
        assert_eq!((clip.visible_len_beats, clip.loop_len_beats), (6.0, 6.0));
        assert_eq!(clip.start_tick, before.start_tick);
    }

    #[test]
    fn the_handles_of_the_selected_clip_resize_it() {
        let mut rig = Rig::new(song_with_a_clip());
        rig.click(CLIP);
        rig.frames(vec![vec![]; 3]);
        let end = handle_bodies(&rig)[1].center();
        let edits = rig.drag(end, end + vec2(2.2 * BEAT_PT, 0.0));
        assert_eq!(edits.last(), Some(&Some(SongEdit::Final)));
        let clip = &rig.clips(2)[0];
        assert_eq!((clip.start_tick, clip.visible_len_beats), (512, 6.0));
        // The left one trims a beat off the start, the notes staying where they were.
        rig.frame(vec![]);
        let start = handle_bodies(&rig)[0].center();
        rig.drag(start, start + vec2(BEAT_PT, 0.0));
        let clip = &rig.clips(2)[0];
        assert_eq!(
            (clip.start_tick, clip.visible_len_beats, clip.offset_beats),
            (640, 5.0, 1.0)
        );
    }

    /// `Copy` fills the clipboard and edits nothing; `Duplicate` (#68) puts the copy right after.
    #[test]
    fn copy_duplicate_snap_and_delete_edit_the_song_and_edit_opens_the_editor() {
        let button = |i: usize| Id::new(("clip_button", i));
        let mut rig = Rig::new(song_with_a_clip());
        rig.buttons(CLIP);
        rig.frame(vec![]);
        assert_eq!(rig.click_id(button(0)).0, None);
        assert_eq!(rig.clips(2).len(), 1);
        assert_eq!(rig.click_id(button(1)).0, Some(SongEdit::Final));
        let starts: Vec<_> = rig.clips(2).iter().map(|c| (c.id, c.start_tick)).collect();
        assert_eq!(starts, [(1, 512), (2, 1024)]);
        assert_eq!(
            rig.screen.clips.selected,
            Some(ClipRef {
                channel: 2,
                lane: 0,
                id: 2
            })
        );
        // Snap puts the copy back on the beat grid.
        rig.song.channels[2].lanes[0].clips[1].start_tick = 1000;
        rig.frame(vec![]);
        assert_eq!(rig.click_id(button(3)).0, Some(SongEdit::Final));
        assert_eq!(rig.clips(2)[1].start_tick, 1024);
        let copy = ClipKey {
            channel: 2,
            lane: 0,
            id: 2,
        };
        assert_eq!(rig.click_id(button(4)), (None, Some(Nav::EditClip(copy))));
        assert_eq!(rig.click_id(button(2)).0, Some(SongEdit::Final));
        assert_eq!(rig.clips(2).iter().map(|c| c.id).collect::<Vec<_>>(), [1]);
        assert_eq!(rig.screen.clips.selected, None);
        // Without a selection there are no buttons.
        rig.frame(vec![]);
        assert_eq!(rig.rect_of(button(0)), None);
    }

    #[test]
    fn more_opens_the_clip_dropdown_whose_unlink_loop_edits_the_song() {
        let mut song = song_with_a_clip();
        song.channels[2].lanes[0].clips[0].visible_len_beats = 6.0;
        let mut rig = Rig::new(song);
        rig.buttons(CLIP);
        rig.frame(vec![]);
        rig.click_id(Id::new(("clip_button", 5_usize)));
        rig.frame(vec![]);
        let unlink = Id::new("clip_more").with((0_usize, 1_usize));
        assert_eq!(rig.click_id(unlink).0, Some(SongEdit::Final));
        let clip = &rig.clips(2)[0];
        assert_eq!((clip.loop_len_beats, clip.events.len()), (6.0, 3));
    }

    #[test]
    fn more_mutes_and_unmutes_the_clip_as_final_edits() {
        let mut rig = Rig::new(song_with_a_clip());
        rig.buttons(CLIP);
        let more = Id::new(("clip_button", 5_usize));
        let item = |row: usize| Id::new("clip_more").with((0_usize, row));
        rig.click_id(more);
        assert_eq!(rig.click_id(item(3)).0, Some(SongEdit::Final));
        assert!(rig.clips(2)[0].muted);
        rig.click_id(more);
        assert_eq!(rig.click_id(item(4)).0, Some(SongEdit::Final));
        assert!(!rig.clips(2)[0].muted);
    }

    /// A wheel turn of `delta` points with the pointer at `at`.
    fn wheel_at(rig: &mut Rig, at: Pos2, delta: Vec2) {
        rig.frame(vec![
            egui::Event::PointerMoved(at),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta,
                modifiers: egui::Modifiers::NONE,
            },
        ]);
    }

    #[test]
    fn the_playlist_wheel_zooms_the_time_on_the_ruler_the_rows_on_the_headers_and_scrolls_on_the_grid()
     {
        // Zoom ← clamp(zoom·(1 − 0.001·dy)) about the pointer, egui's raw wheel delta.
        let mut song = song_with_a_clip();
        for _ in 0..6 {
            song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
        }
        song.channels[1].lanes[0].add_clip(60 * PPQ, 4.0);
        let mut rig = Rig::new(song);
        let m = rig.frame(vec![]).m;
        rig.screen.scroll_y = 64.0;
        // The ruler: the time only, the beat under the pointer kept (dy 200: a beat 1/0.8 as wide).
        let at = pos2(400.0, 70.0);
        let before = rig.screen.axis(GRID_X, &m).tick(at.x);
        wheel_at(&mut rig, at, vec2(0.0, 200.0));
        assert!(
            (rig.screen.zoom - 1.25f32.log2()).abs() < 1e-5,
            "{}",
            rig.screen.zoom
        );
        assert!((rig.screen.axis(GRID_X, &m).tick(at.x) - before).abs() < 0.01);
        assert_eq!((rig.screen.scroll_y, rig.screen.row_u), (64.0, Some(2.0)));
        // The headers: the rows only, the row position under the pointer kept.
        let at = pos2(24.0, 300.0);
        let (x, zoom) = (rig.screen.scroll_x, rig.screen.zoom);
        let row_at = |rig: &Rig| (rig.screen.scroll_y + at.y - TOP) / rig.screen.row_h(&m);
        let before = row_at(&rig);
        wheel_at(&mut rig, at, vec2(0.0, 200.0));
        assert_eq!(rig.screen.row_u, Some(2.5));
        assert!((row_at(&rig) - before).abs() < 1e-4);
        assert_eq!((rig.screen.scroll_x, rig.screen.zoom), (x, zoom));
        // Rows are 2 U … 100/24 U.
        wheel_at(&mut rig, at, vec2(0.0, 900.0));
        assert_eq!(rig.screen.row_u, Some(100.0 / 24.0));
        wheel_at(&mut rig, at, vec2(0.0, -2000.0));
        assert_eq!(rig.screen.row_u, Some(2.0));
        // The grid: both ways, the zooms as they were (a beat is 48 points now).
        let (x, y, zoom) = (rig.screen.scroll_x, rig.screen.scroll_y, rig.screen.zoom);
        wheel_at(&mut rig, pos2(600.0, 200.0), vec2(-48.0, -30.0));
        assert!(
            (rig.screen.scroll_x - x - 1.0).abs() < 1e-4,
            "{}",
            rig.screen.scroll_x - x
        );
        assert_eq!(rig.screen.scroll_y, y + 30.0);
        assert_eq!((rig.screen.zoom, rig.screen.row_u), (zoom, Some(2.0)));
    }

    #[test]
    fn the_playlists_time_zoom_is_d_over_48_to_25_d_u_a_beat() {
        // (0.01/U)·4/d … (12/U)·4/d beats a pixel; d = TDIV byte 0.
        for d in [4u8, 3] {
            let mut song = song_with_a_clip();
            song.time_sig.subdivision = d;
            let mut rig = Rig::new(song);
            let m = rig.frame(vec![]).m;
            for _ in 0..10 {
                wheel_at(&mut rig, pos2(400.0, 70.0), vec2(0.0, -5000.0));
            }
            let beat_u = rig.screen.axis(GRID_X, &m).beat_w / m.u(1.0);
            assert!(
                (beat_u - f32::from(d) / 48.0).abs() < 1e-4,
                "d {d}: {beat_u}"
            );
            for _ in 0..20 {
                wheel_at(&mut rig, pos2(400.0, 70.0), vec2(0.0, 900.0));
            }
            let beat_u = rig.screen.axis(GRID_X, &m).beat_w / m.u(1.0);
            assert!(
                (beat_u - 25.0 * f32::from(d)).abs() < 1e-2,
                "d {d}: {beat_u}"
            );
        }
    }

    #[test]
    fn a_songs_stored_row_zoom_applies_through_the_clamp() {
        // HEAD@296 zoom y is rows a pixel: 1/80 → 80 px = 2.5 U at U = 32.
        for (zoom_y, row_u) in [
            (1.0 / 80.0, 2.5),
            (0.02, 2.0),
            (0.001, 100.0 / 24.0),
            (0.0, 2.0),
        ] {
            let mut song = song_with_a_clip();
            song.file.playlist_view[3] = zoom_y;
            let rig = Rig::new(song);
            assert_eq!(rig.screen.row_u, Some(row_u), "{zoom_y}");
        }
    }

    #[test]
    fn a_marquee_drag_never_scrolls_the_playlist() {
        let mut song = song_with_a_clip();
        for _ in 0..6 {
            song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
        }
        let mut rig = Rig::new(song);
        rig.screen.scroll_y = 64.0;
        // Held 0.4 s on empty space, then dragged 50 points up and left.
        let from = pos2(600.0, 250.0);
        let to = from - vec2(50.0, 50.0);
        rig.frames(vec![
            vec![egui::Event::PointerMoved(from)],
            vec![button(from, true)],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![egui::Event::PointerMoved(from - vec2(25.0, 25.0))],
            vec![egui::Event::PointerMoved(to)],
            vec![button(to, false)],
        ]);
        assert_eq!((rig.screen.scroll_x, rig.screen.scroll_y), (0.0, 64.0));
    }

    #[test]
    fn a_group_dragged_past_the_song_start_keeps_its_shape() {
        // The drums' clip at beat 4 first in the group, the synth's at beat 1; 3 beats left stops at the song start for
        // the synth's, and the drums' keeps its 3 beats on it.
        let mut song = song_with_a_clip();
        song.channels[2].lanes[0].clips[0].start_tick = PPQ;
        song.channels[1].lanes[0].add_clip(4 * PPQ, 4.0);
        let mut rig = Rig::new(song);
        rig.screen.clips.group = vec![
            ClipRef {
                channel: 1,
                lane: 0,
                id: 1,
            },
            SYNTH_CLIP,
        ];
        rig.frame(vec![]);
        let from = pos2(GRID_X + 5.0 * BEAT_PT, 183.0);
        let edits = rig.drag(from, from - vec2(3.0 * BEAT_PT, 0.0));
        assert_eq!(edits.last(), Some(&Some(SongEdit::Final)));
        assert_eq!(
            (rig.clips(1)[0].start_tick, rig.clips(2)[0].start_tick),
            (3 * PPQ, 0)
        );
    }

    #[test]
    fn the_playlist_view_is_stored_in_the_song_and_restored_from_it() {
        // The view (position, zooms) is stored in the song, HEAD@296 (scroll x in beats, scroll y in rows, zoom x in
        // beats a pixel, zoom y in rows a pixel).
        let mut song = song_with_a_clip();
        for _ in 0..6 {
            song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
        }
        song.channels[1].lanes[0].add_clip(60 * PPQ, 4.0);
        let mut rig = Rig::new(song);
        let m = rig.frame(vec![]).m;
        wheel_at(&mut rig, pos2(24.0, 300.0), vec2(0.0, 200.0));
        wheel_at(&mut rig, pos2(400.0, 70.0), vec2(0.0, 300.0));
        wheel_at(&mut rig, pos2(600.0, 200.0), vec2(-90.0, -40.0));
        rig.frame(vec![]);
        let screen = &rig.screen;
        let (row_h, beat_w) = (screen.row_h(&m), screen.axis(0.0, &m).beat_w);
        let want = [
            screen.scroll_x,
            f64::from(screen.scroll_y / row_h),
            f64::from(1.0 / beat_w),
            f64::from(1.0 / row_h),
        ];
        assert!(want[0] > 0.0 && want[1] > 0.0, "{want:?}");
        assert_eq!(rig.song.file.playlist_view, want);
        // Saved and opened again: the same scroll and rows.
        let bytes = crate::flm::write(&rig.song).unwrap();
        let song = crate::flm::read(&bytes).unwrap();
        assert_eq!(song.file.playlist_view, want);
        let again = Rig::new(song);
        assert_eq!(again.screen.row_u, rig.screen.row_u);
        assert!((again.screen.scroll_x - rig.screen.scroll_x).abs() < 1e-9);
        assert!((again.screen.scroll_y - rig.screen.scroll_y).abs() < 1e-3);
    }

    #[test]
    fn a_songs_view_opens_zoom_y_scroll_y_zoom_x_scroll_x_and_writes_the_clamped_zooms_back() {
        // The stored playlist view, HEAD@296, device pixels at ppp 1. The song ends at beat 64 and has 9 rows; the
        // track area is 301 points tall, the grid 1120 wide (after the 1.5 U column and t).
        let mut song = song_with_a_clip();
        for _ in 0..6 {
            song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
        }
        // Rows 1000 px, a beat 2 px, scrolled to row 7 and beat 1.5.
        song.file.playlist_view = [1.5, 7.0, 0.5, 0.001];
        let mut rig = Rig::new(song);
        let m = rig.frame(vec![]).m;
        // 1, 2: zoom y clamps to 100/24 U rows; then scroll y clamps by those rows (9.84 rows, 2.26 shown): row 7 stays.
        assert_eq!(rig.screen.row_u, Some(100.0 / 24.0));
        assert!((rig.screen.scroll_y / rig.screen.row_h(&m) - 7.0).abs() < 1e-4);
        // 3, 4: zoom x clamps to 25·d U … d/48 U a beat and to the range/view cap: the whole range, 2·(64 + 1/128)
        // beats, over the grid; then scroll x clamps by that zoom, to 0.
        let range = 2.0 * (64.0 + 1.0 / 128.0);
        let beat_w = rig.screen.axis(GRID_X, &m).beat_w;
        assert!(
            (1104.0 / f64::from(beat_w) - range).abs() < 1e-3,
            "{beat_w}"
        );
        assert_eq!(rig.screen.scroll_x, 0.0);
        // The clamped zooms go back into the song at once (f32); the scrolls stay as stored until the view moves.
        let view = rig.song.file.playlist_view;
        assert_eq!(view[..3], [1.5, 7.0, f64::from((range / 1104.0) as f32)]);
        assert!((view[3] - 0.0075).abs() < 1e-9 && view[3] == f64::from(view[3] as f32));
        rig.frame(vec![]);
        assert_eq!(rig.song.file.playlist_view, view);
        // A default view: 0.01 beats a pixel (100 points a beat here), the song long enough for it.
        let mut song = song_with_a_clip();
        song.channels[0].lanes[0].add_clip(400 * PPQ, 4.0);
        let mut rig = Rig::new(song);
        rig.screen.row_u = None;
        rig.song.file.playlist_view[2] = 0.01;
        assert_eq!(rig.frame(vec![]).m.u(1.0), 32.0);
        assert!((rig.screen.axis(GRID_X, &m).beat_w - 100.0).abs() < 1e-3);
    }

    #[test]
    fn follow_playhead_keeps_the_playhead_a_quarter_in_and_turns_the_one_finger_time_scroll_off() {
        // The song is 64 beats long, longer than the 1120/38.4 beats shown.
        let mut song = song_with_a_clip();
        for _ in 0..6 {
            song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
        }
        let mut rig = Rig::new(song);
        let shown = 1104.0 / f64::from(BEAT_PT);
        rig.screen.playing = true;
        FOLLOW.set(Some(40 * u64::from(PPQ)));
        rig.frame(vec![]);
        assert!((rig.screen.scroll_x - (40.0 - shown / 4.0)).abs() < 1e-3);
        // One finger on empty space, sideways and down: the time stays on the playhead, the rows scroll.
        let (from, to) = (pos2(600.0, 300.0), pos2(300.0, 200.0));
        rig.frames(vec![
            vec![egui::Event::PointerMoved(from)],
            vec![button(from, true)],
            vec![egui::Event::PointerMoved(pos2(450.0, 250.0))],
            vec![egui::Event::PointerMoved(to)],
            vec![button(to, false)],
        ]);
        assert!((rig.screen.scroll_x - (40.0 - shown / 4.0)).abs() < 1e-3);
        assert_eq!(rig.screen.scroll_y, 100.0);
        // The playhead moves on, and the view with it.
        FOLLOW.set(Some(50 * u64::from(PPQ)));
        rig.frame(vec![]);
        let at = 50.0 - shown / 4.0;
        assert!((rig.screen.scroll_x - at).abs() < 1e-3);
        // Stopped: the view stays.
        rig.screen.playing = false;
        FOLLOW.set(Some(60 * u64::from(PPQ)));
        rig.frame(vec![]);
        assert!((rig.screen.scroll_x - at).abs() < 1e-3);
        // A song no longer than the view does not follow.
        let mut song = song_with_a_clip();
        song.channels[0].lanes[0].clips.clear();
        let mut rig = Rig::new(song);
        rig.screen.playing = true;
        FOLLOW.set(Some(6 * u64::from(PPQ)));
        rig.frame(vec![]);
        assert_eq!(rig.screen.scroll_x, 0.0);
        FOLLOW.set(None);
    }

    #[test]
    fn a_sideways_scroll_or_zoom_hides_clip_plus_and_the_region_plus_and_cancels_a_ruler_press() {
        let mut rig = Rig::new(song_with_a_clip());
        // The insert menu on the current (drums) track's empty space.
        let drums = pos2(GRID_X + 10.3 * BEAT_PT, 183.0);
        rig.click(drums);
        assert!(rig.plus_shown());
        // The rows' zoom keeps it; a sideways wheel over the grid hides it.
        wheel_at(&mut rig, pos2(24.0, 300.0), vec2(0.0, 100.0));
        assert!(rig.plus_shown());
        wheel_at(&mut rig, pos2(600.0, 300.0), vec2(-40.0, 0.0));
        assert!(!rig.plus_shown());
        // The ruler's region `+` goes at a time zoom.
        let plus = Id::new("playlist_region").with("plus");
        rig.select(2.0, 6.0);
        assert!(rig.rect_of(plus).is_some());
        wheel_at(&mut rig, pos2(600.0, 70.0), vec2(0.0, 100.0));
        assert!(rig.rect_of(plus).is_none());
        // A ruler press dragged sideways before its long press scrolls the time and starts no range.
        rig.song.play_loop = None;
        let (x, at) = (rig.screen.scroll_x, ruler(10.0));
        rig.frames(vec![
            vec![egui::Event::PointerMoved(at)],
            vec![button(at, true)],
            vec![egui::Event::PointerMoved(at - vec2(60.0, 0.0))],
            vec![],
            vec![],
            vec![],
            vec![button(at - vec2(60.0, 0.0), false)],
        ]);
        assert_eq!(rig.song.play_loop, None);
        let m = rig.frame(vec![]).m;
        let beat_w = rig.screen.axis(GRID_X, &m).beat_w;
        assert!((rig.screen.scroll_x - x - f64::from(60.0 / beat_w)).abs() < 1e-4);
    }

    #[test]
    fn the_rows_scrollbar_shows_the_visible_share_and_its_drag_scrolls_them() {
        // 9 rows and the `+` room are 688 points, `h` of them show (the track area's height).
        let mut rig = Rig::new(song_with_channels(8));
        let h = rig.frame(vec![]).area.height();
        let bar = Id::new("track_scrollbar");
        let thumb = rig.rect_of(bar).expect("drawn");
        assert!((thumb.height() - h * h / 688.0).abs() < 1e-3, "{thumb:?}");
        // Its grab: half a U in from the right edge.
        assert_eq!((thumb.top(), thumb.center().x), (TOP, 1170.0 - 8.0));
        // A drag of 50 points moves the rows 50·688/h points; the thumb follows the finger.
        let (from, to) = (thumb.center(), thumb.center() + vec2(0.0, 50.0));
        rig.frames(vec![
            vec![egui::Event::PointerMoved(from)],
            vec![button(from, true)],
            vec![egui::Event::PointerMoved(to)],
            vec![button(to, false)],
        ]);
        assert!((rig.screen.scroll_y - 50.0 * 688.0 / h).abs() < 1e-3);
        assert!((rig.rect_of(bar).expect("drawn").top() - TOP - 50.0).abs() < 1e-3);
        // All rows showing (2 rows and the `+` room, 240 points): no bar.
        let mut rig = Rig::new(song_with_channels(1));
        assert_eq!(rig.rect_of(bar), None);
    }

    #[test]
    fn two_fingers_zoom_both_axes_on_the_grid_and_only_the_time_on_the_ruler() {
        // The first finger's zone decides; zoom ← zoom·|(d − Δ)/d| about the other finger.
        use egui::TouchPhase::{End, Move, Start};
        let touch = |id, phase, pos| egui::Event::Touch {
            device_id: egui::TouchDeviceId(1),
            id: egui::TouchId(id),
            phase,
            pos,
            force: None,
        };
        let pinch = |rig: &mut Rig, first: Pos2| {
            let (b, c) = (first + vec2(200.0, 100.0), first + vec2(300.0, 150.0));
            rig.frames(vec![
                vec![egui::Event::PointerMoved(first)],
                vec![touch(1, Start, first), button(first, true)],
                vec![touch(2, Start, b)],
                vec![touch(2, Move, c)],
                vec![touch(2, End, c)],
                vec![
                    touch(1, End, first),
                    button(first, false),
                    egui::Event::PointerGone,
                ],
            ]);
        };
        let mut song = song_with_channels(8);
        song.channels[0].lanes[0].add_clip(60 * PPQ, 4.0);
        let mut rig = Rig::new(song);
        let m = rig.frame(vec![]).m;
        // On empty grid: 200 → 300 points apart sideways and 100 → 150 down, both 1.5 times.
        pinch(&mut rig, pos2(500.0, 150.0));
        let beat_w = rig.screen.axis(GRID_X, &m).beat_w;
        assert!((beat_w - 1.5 * BEAT_PT).abs() < 1e-3, "{beat_w}");
        let row_u = rig.screen.row_u.expect("set");
        assert!((row_u - 3.0).abs() < 1e-5, "{row_u}");
        // On the ruler: the time only.
        pinch(&mut rig, pos2(500.0, 70.0));
        let beat_w = rig.screen.axis(GRID_X, &m).beat_w;
        assert!((beat_w - 2.25 * BEAT_PT).abs() < 1e-3, "{beat_w}");
        assert_eq!(rig.screen.row_u, Some(row_u));
    }

    #[test]
    fn the_open_clamps_each_scroll_by_its_already_clamped_zoom() {
        // The stored view (HEAD@296). y: 20 px rows clamp to 2 U; under them 10.75 rows scroll over 4.7 shown, so row 5
        // stays (the stored zoom would show every row and clamp it to 0).
        let mut song = song_with_a_clip();
        for _ in 0..6 {
            song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
        }
        // x: the song ends at beat 400; 0.5 beats a pixel clamps to zoomMax 0.375 (420.75 beats shown, max 379.3), so
        // beat 300 stays (the stored zoom would show 561 beats and clamp it to 239).
        song.channels[0].lanes[0].add_clip(396 * PPQ, 4.0);
        song.file.playlist_view = [300.0, 5.0, 0.5, 0.05];
        let mut rig = Rig::new(song);
        let m = rig.frame(vec![]).m;
        assert_eq!(rig.screen.row_u, Some(2.0));
        assert!(
            (rig.screen.scroll_y / rig.screen.row_h(&m) - 5.0).abs() < 1e-4,
            "{}",
            rig.screen.scroll_y
        );
        assert!(
            (rig.screen.scroll_x - 300.0).abs() < 1e-9,
            "{}",
            rig.screen.scroll_x
        );
    }

    #[test]
    fn the_stored_view_is_in_device_pixels_or_u() {
        // HEAD@296 per device pixel (a song without the zoom-units flag). At 2 pixels a point, rows of 2.5·U_px
        // pixels are 2.5 U, and 0.01 beats a pixel is a beat of 50 points.
        let m = Metrics::from_pixels_per_point(2.0, DEFAULT_UI_SCALE);
        let mut screen = MainScreen::default();
        let mut stored = [0.0, 0.0, 0.01, 1.0 / f64::from(2.5 * m.u_px())];
        let area = Rect::from_min_max(pos2(0.0, 48.0), pos2(1170.0, 349.0));
        let content = Content {
            rows: 3.0,
            end: 64.0,
            d: 4,
        };
        screen.restore_view(&mut stored, 1.0 / m.ppp(), area, content, &m);
        assert!((screen.row_u.expect("set") - 2.5).abs() < 1e-5);
        assert!((screen.axis(0.0, &m).beat_w - 50.0).abs() < 1e-3);
        // Written back in device pixels too.
        assert!(
            (stored[2] - 0.01).abs() < 1e-9
                && (stored[3] * f64::from(2.5 * m.u_px()) - 1.0).abs() < 1e-6
        );
        // Per U: 0.5 rows and 0.8 beats a U are rows of 2 U and beats of 1.25 U, written back as they are.
        let mut stored = [0.0, 0.0, 0.8, 0.5];
        screen.restore_view(&mut stored, m.u(1.0), area, content, &m);
        assert!((screen.row_u.expect("set") - 2.0).abs() < 1e-5);
        assert!((screen.axis(0.0, &m).beat_w - m.u(1.25)).abs() < 1e-3);
        assert!((stored[2] - 0.8).abs() < 1e-6 && (stored[3] - 0.5).abs() < 1e-6);
    }

    #[test]
    fn only_a_song_without_clips_counts_one_bar_for_the_view() {
        // An empty song's range is 2·(1 bar + 1/128) beats, so its open caps the zoom there; a 2-beat song keeps its
        // own end, 2·(2 + 1/128).
        let beat_w = |song: Song| {
            let mut rig = Rig::new(song);
            let m = rig.frame(vec![]).m;
            rig.screen.axis(0.0, &m).beat_w
        };
        let empty = song_with_channels(1);
        assert!((1104.0 / beat_w(empty) - 2.0 * (4.0 + 1.0 / 128.0)).abs() < 1e-3);
        let mut short = song_with_channels(1);
        short.channels[1].lanes[0].add_clip(0, 2.0);
        assert!((1104.0 / beat_w(short) - 2.0 * (2.0 + 1.0 / 128.0)).abs() < 1e-3);
    }

    #[test]
    fn the_wheel_over_the_headers_does_not_zoom_under_a_held_header() {
        // A header held past its long press, not dragged.
        let mut song = song_with_a_clip();
        for _ in 0..6 {
            song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
        }
        let mut rig = Rig::new(song);
        let at = pos2(20.0, 150.0);
        rig.frames(vec![
            vec![egui::Event::PointerMoved(at)],
            vec![button(at, true)],
            vec![],
            vec![],
            vec![],
            vec![],
        ]);
        assert!(rig.screen.hold.is_some(), "held");
        let row_u = rig.screen.row_u;
        wheel_at(&mut rig, at, vec2(0.0, 200.0));
        assert_eq!(
            rig.screen.row_u, row_u,
            "the wheel zoomed the rows under a held header"
        );
    }

    #[test]
    fn a_fling_does_not_carry_into_the_next_song() {
        // A fling under way when the app opens another song stops with it.
        let mut song = song_with_a_clip();
        for _ in 0..6 {
            song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
        }
        let mut rig = Rig::new(song.clone());
        let (from, to) = (pos2(600.0, 300.0), pos2(600.0, 200.0));
        rig.frames(vec![
            vec![egui::Event::PointerMoved(from)],
            vec![button(from, true)],
            vec![egui::Event::PointerMoved(pos2(600.0, 250.0))],
            vec![button(to, false)],
        ]);
        // The app replaces the song (app.rs resets row_u, scroll_x): its stored view (row 0) applies.
        song.file.playlist_view = [0.0, 0.0, 1.0 / f64::from(BEAT_PT), 0.02];
        rig.song = song;
        rig.screen.row_u = None;
        rig.screen.scroll_x = 0.0;
        rig.frame(vec![]);
        assert_eq!(
            rig.screen.scroll_y, 0.0,
            "the old song's fling moved the new song's view"
        );
    }

    #[test]
    fn an_empty_lane_touch_calm_on_each_axis_is_a_tap_that_shows_clip_plus() {
        // 0.4 U both ways is over 0.5 U from the touch-down (Euclidean), but neither axis left its own calm zone: a
        // tap, which shows the insert menu on the current (drums) track.
        let mut rig = Rig::new(song_with_a_clip());
        let at = pos2(48.0 + 10.3 * BEAT_PT, 183.0);
        let moved = at + vec2(12.8, 12.8);
        rig.frames(vec![
            vec![egui::Event::PointerMoved(at)],
            vec![button(at, true)],
            vec![egui::Event::PointerMoved(moved)],
            vec![button(moved, false)],
        ]);
        assert!(rig.plus_shown());
    }

    #[test]
    fn a_row_zoom_keeps_the_rows_in_their_new_range() {
        // The rows' range counts the `+` room in points, so a row zoom shrinks it in rows: the zoom's own clamp came
        // before that, and the rows must not sit past the new end (nor spring back from it under the next press).
        let mut rig = Rig::new(song_with_a_clip());
        let f = rig.frame(vec![]);
        let (m, h) = (f.m, f.area.height());
        wheel_at(
            &mut rig,
            pos2(24.0, f.area.bottom() - 10.0),
            vec2(0.0, 1000.0 / 3.0),
        );
        let row_h = rig.screen.row_h(&m);
        assert!((row_h - 96.0).abs() < 1e-3, "{row_h}");
        let max = (3.0 * row_h + 112.0 - h).max(0.0);
        let at = rig.screen.scroll_y;
        assert!(at <= max + 1e-3, "{at} > {max}");
        for _ in 0..30 {
            rig.frame(vec![]);
        }
        assert_eq!(rig.screen.scroll_y, at);
    }

    #[test]
    fn the_timeline_pans_and_zooms_and_the_clips_follow() {
        // A drum clip at beat 60: the song is 64 beats long, so the time scrolls over 0 … 128 beats.
        let mut song = song_with_a_clip();
        song.channels[1].lanes[0].add_clip(60 * PPQ, 4.0);
        let mut rig = Rig::new(song);
        // A drag on empty space pans left by 100 points, 1:1 once out of the calm zone, its last move too slow to
        // fling; the clip is hit where it is drawn now.
        let at = |x: f32| vec![egui::Event::PointerMoved(pos2(x, 119.0))];
        rig.frames(vec![
            at(700.0),
            vec![button(pos2(700.0, 119.0), true)],
            at(650.0),
            at(602.0),
            at(600.0),
            vec![button(pos2(600.0, 119.0), false)],
        ]);
        assert!((rig.screen.scroll_x - 100.0 / f64::from(BEAT_PT)).abs() < 1e-4);
        rig.click(CLIP - vec2(100.0, 0.0));
        assert_eq!(
            rig.screen.clips.selected,
            Some(ClipRef {
                channel: 2,
                lane: 0,
                id: 1
            })
        );
        // A pinch or Ctrl + wheel zooms around the pointer.
        let m = rig.frame(vec![]).m;
        let at = pos2(200.0, 119.0);
        let before = rig.screen.axis(GRID_X, &m).tick(at.x);
        rig.frame(vec![egui::Event::PointerMoved(at), egui::Event::Zoom(2.0)]);
        assert_eq!(rig.screen.zoom, 1.0);
        assert!((rig.screen.axis(GRID_X, &m).tick(at.x) - before).abs() < 0.01);
        // Shift + wheel scrolls sideways, no further than twice (the song's length + 1/128) less the beats shown.
        let shift_wheel = egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0.0, -50_000.0),
            modifiers: egui::Modifiers::SHIFT,
        };
        rig.frame(vec![egui::Event::PointerMoved(at), shift_wheel]);
        rig.frame(vec![]);
        let shown = f64::from((1170.0 - GRID_X) / rig.screen.axis(GRID_X, &m).beat_w);
        assert!(
            (rig.screen.scroll_x - (2.0 * (64.0 + 1.0 / 128.0) - shown)).abs() < 1e-3,
            "{}",
            rig.screen.scroll_x
        );
    }

    #[test]
    fn each_primary_track_is_followed_by_its_sub_tracks_unless_they_are_hidden() {
        let mut song = song_with_a_clip();
        song.channels[1].add_lane(LaneKind::Notes);
        song.channels[2].add_automation_lane(crate::song::AutomationTarget {
            instance_id: 0,
            param: 1,
        });
        let rows = |song: &Song| -> Vec<(usize, usize, u8)> {
            let rows = track_rows(song, false);
            rows.iter()
                .map(|r| (r.channel, r.lane, r.icon as u8))
                .collect()
        };
        // The primary shows its channel kind; a sub-track its own kind (automation as the master's Level track).
        assert_eq!(
            rows(&song),
            [(0, 0, 0), (1, 0, 1), (1, 1, 2), (2, 0, 2), (2, 1, 0)]
        );
        song.channels[1].zipped = true;
        assert_eq!(rows(&song), [(0, 0, 0), (1, 0, 1), (2, 0, 2), (2, 1, 0)]);
        assert!(
            track_rows(&song, false)
                .iter()
                .all(|r| r.hue == song.channels[r.channel].hue)
        );
    }

    /// A right click, which is how a long press reaches the headers.
    fn secondary_click(rig: &mut Rig, pos: Pos2) -> Frame {
        let button = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: Default::default(),
        };
        rig.frame(vec![egui::Event::PointerMoved(pos)]);
        rig.frame(vec![button(true)]);
        rig.frame(vec![button(false)])
    }

    /// The centre of row `row`'s header (2 U rows below the ruler, U = 32).
    fn header_at(row: usize) -> Pos2 {
        // Over the icon: an open head has its keys under it.
        pos2(32.0, TOP + row as f32 * 64.0 + 22.0)
    }

    fn track_item(col: usize, row: usize) -> Id {
        Id::new("track_menu").with((col, row))
    }

    #[test]
    fn a_long_press_on_a_header_opens_its_track_menu_whose_pick_is_reported() {
        let mut rig = Rig::new(song_with_a_clip());
        // Not a click: the rack stays shut and no track is picked.
        let f = secondary_click(&mut rig, header_at(2));
        assert_eq!((f.nav, f.track), (None, None));
        let settings = rig.track_key((2, 0), TrackOp::ChannelSettings);
        let (track, _) = rig.pick(settings);
        assert_eq!(track, Some((2, 0, TrackOp::ChannelSettings)));
        rig.frames(vec![vec![]; 12]);
        assert_eq!(rig.rect_of(settings), None, "the menu closed");
        // A disabled item (`Delete Track`, the only notes track) picks nothing and keeps the menu open.
        secondary_click(&mut rig, header_at(2));
        let delete = rig.track_key((2, 0), TrackOp::DeleteTrack);
        assert_eq!(rig.pick(delete), (None, None));
        assert!(rig.rect_of(settings).is_some(), "still open");
    }

    /// Presses `pos` with the mouse and holds it still, a frame every 0.1 s, until just before `secs`: the next
    /// frame lands at `secs` after the press.
    fn hold(rig: &mut Rig, pos: Pos2, secs: f64) {
        rig.frame(vec![egui::Event::PointerMoved(pos)]);
        rig.frame(vec![button(pos, true)]);
        let start = rig.time;
        while rig.time + 0.1 < start + secs - 1e-9 {
            rig.frame(vec![]);
        }
        rig.time = start + secs - 0.1;
    }

    // Track header gestures.

    #[test]
    fn a_mouse_held_still_300_ms_on_a_header_selects_and_its_release_opens_the_menu_there() {
        // The MiniSynth's row and the drums' row (the keyboard starts on the drums).
        for (row, channel) in [(2, 2), (1, 1)] {
            let mut rig = Rig::new(song_with_a_clip());
            rig.selected = 3 - channel;
            // 1.25 U to the right during the hold: sideways is calm, the zone being vertical only.
            let at = header_at(row) + vec2(40.0, 3.0);
            hold(&mut rig, header_at(row), 0.2);
            rig.frame(vec![egui::Event::PointerMoved(at)]);
            assert_eq!(rig.selected, 3 - channel, "not before the 300 ms");
            // The hold makes the track current and shows nothing.
            let f = rig.frame(vec![]);
            assert_eq!((f.nav, rig.selected), (None, channel));
            assert_eq!(rig.screen.track_menu, None);
            // Released there: the menu, centred on the release point.
            let f = rig.frame(vec![button(at, false)]);
            assert_eq!((f.nav, f.track, f.reorder), (None, None, None), "no click");
            assert_eq!(rig.screen.track_menu, Some((channel, 0, at)));
            assert!(rig.rect_of(track_item(1, 1)).is_some(), "Channel Settings");
        }
    }

    #[test]
    fn a_tap_on_a_header_selects_its_track_then_toggles_the_column() {
        let mut rig = Rig::new(song_with_a_clip());
        // Released at 250 ms: a tap. The MiniSynth's track becomes current; no rack, no menu.
        hold(&mut rig, header_at(2), 0.25);
        let f = rig.frame(vec![button(header_at(2), false)]);
        assert_eq!((f.nav, rig.selected), (None, 2));
        rig.frame(vec![]);
        assert_eq!(rig.screen.track_menu, None);
        assert_eq!(rig.screen.column, (0.0, 0.0));
        // A tap on the current track opens the column: c ← c + 0.4·(1 − c) a frame, snapping within 0.05.
        rig.click(header_at(2));
        let mut widths = Vec::new();
        for _ in 0..7 {
            let f = rig.frame(vec![]);
            widths.push(rig.screen.header_w(&f.m) / 32.0);
        }
        // From the frame after the tap: 0.4, 0.64, 0.784 …, snapping at 0.953 (within 0.05 of 1).
        let want = [0.4, 0.64, 0.784, 0.8704, 0.92224, 1.0, 1.0].map(|c: f32| 2.0 + 3.2 * c);
        for (w, want) in widths.iter().zip(want) {
            assert!((w - want).abs() < 1e-3, "{widths:?}");
        }
        // The grid starts t = 2 points after it.
        let f = rig.frame(vec![]);
        assert!(
            (f.grid_left - (5.2 * 32.0 + 2.0)).abs() < 1.0,
            "{}",
            f.grid_left
        );
        // Two taps: no double-tap action, the second closes it again.
        rig.click(header_at(2));
        assert_eq!(rig.screen.column.1, 0.0);
        rig.click(header_at(1));
        assert_eq!(
            (rig.selected, rig.screen.column.1),
            (1, 0.0),
            "another track: selected"
        );
    }

    #[test]
    fn two_taps_on_the_masters_header_select_its_track_then_toggle_the_column() {
        let mut rig = Rig::new(song_with_a_clip());
        rig.click(header_at(0));
        rig.frame(vec![]);
        assert_eq!((rig.selected, rig.screen.column.1), (0, 0.0));
        rig.click(header_at(0));
        assert_eq!((rig.selected, rig.screen.column.1), (0, 1.0));
        // Another track: selected, the column stays.
        rig.click(header_at(2));
        assert_eq!((rig.selected, rig.screen.column.1), (2, 1.0));
    }

    #[test]
    fn half_a_u_down_before_the_hold_scrolls_the_playlist_instead() {
        // Nine channels: the rows scroll.
        let mut song = song_with_a_clip();
        for _ in 0..7 {
            song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
        }
        let mut rig = Rig::new(song);
        rig.screen.scroll_y = 64.0;
        let from = header_at(3);
        rig.frame(vec![egui::Event::PointerMoved(from)]);
        rig.frame(vec![button(from, true)]);
        // 0.45 U down: still calm, and the playlist holds still.
        rig.frame(vec![egui::Event::PointerMoved(from + vec2(0.0, 14.4))]);
        assert_eq!(rig.screen.scroll_y, 64.0);
        // 0.55 U: the playlist takes the touch.
        rig.frame(vec![egui::Event::PointerMoved(from + vec2(0.0, 17.6))]);
        rig.frame(vec![egui::Event::PointerMoved(from + vec2(0.0, 30.0))]);
        assert!(rig.screen.scroll_y < 64.0, "{}", rig.screen.scroll_y);
        for _ in 0..4 {
            rig.frame(vec![]);
        }
        let f = rig.frame(vec![button(from + vec2(0.0, 30.0), false)]);
        assert_eq!((f.nav, f.reorder), (None, None));
        assert_eq!(rig.screen.track_menu, None);
        assert_eq!(rig.selected, 1, "nothing selected");
    }

    /// The song of [`song_with_a_clip`] and another MiniSynth: four one-row channels.
    fn four_rows() -> Rig {
        let mut song = song_with_a_clip();
        song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
        Rig::new(song)
    }

    // Track header reorder and secondary tap.

    #[test]
    fn a_hold_then_a_vertical_drag_swaps_the_channel_live_and_drops_it_on_release() {
        let mut rig = four_rows();
        hold(&mut rig, header_at(1), 0.3);
        rig.frame(vec![]);
        assert_eq!(rig.selected, 1);
        // Two rows down at once: the Drums and the channel in row 3 swap; row 2 stays. Live: nothing is reported, and
        // the playlist does not scroll.
        let to = header_at(3);
        let f = rig.frame(vec![egui::Event::PointerMoved(to)]);
        assert_eq!(f.reorder, None);
        assert_eq!(rig.screen.scroll_y, 0.0);
        // Up past the top: the target is row 0, so the master swaps with it, to the Drums' old row 3.
        let up = header_at(0) - vec2(0.0, 40.0);
        rig.frame(vec![egui::Event::PointerMoved(up)]);
        rig.frame(vec![egui::Event::PointerMoved(to)]);
        let f = rig.frame(vec![button(to, false)]);
        assert_eq!(f.reorder, Some(vec![0, 3, 2, 1]), "dropped");
        rig.frame(vec![]);
        assert_eq!(rig.screen.track_menu, None, "no menu after a drag");
        // The master's row drags like any primary row.
        hold(&mut rig, header_at(0), 0.3);
        rig.frame(vec![]);
        rig.frame(vec![egui::Event::PointerMoved(header_at(2))]);
        let f = rig.frame(vec![button(header_at(2), false)]);
        assert_eq!(f.reorder, Some(vec![2, 1, 0, 3]));
    }

    #[test]
    fn a_finger_held_on_a_header_drags_its_channel_and_drops_it_where_it_lifts() {
        // As Android's integration sends a finger (#68): a touch event with the pointer's, and the lift's `PointerGone`,
        // which clears the latest position in the release frame.
        use egui::TouchPhase::{End, Move, Start};
        let finger = |phase, pos| {
            let touch = egui::Event::Touch {
                device_id: egui::TouchDeviceId(1),
                id: egui::TouchId(1),
                phase,
                pos,
                force: None,
            };
            let pointer = match phase {
                Start => vec![egui::Event::PointerMoved(pos), button(pos, true)],
                Move => vec![egui::Event::PointerMoved(pos)],
                _ => vec![button(pos, false), egui::Event::PointerGone],
            };
            [vec![touch], pointer].concat()
        };
        let mut rig = four_rows();
        rig.frame(finger(Start, header_at(1)));
        for _ in 0..3 {
            rig.frame(vec![]);
        }
        rig.frame(finger(Move, header_at(2)));
        rig.frame(finger(Move, header_at(3)));
        let f = rig.frame(finger(End, header_at(3)));
        // A row at a time: the Drums swap with row 2's channel, then row 3's (it dropped back in row 1 before).
        assert_eq!(f.reorder, Some(vec![0, 2, 3, 1]));
    }

    #[test]
    fn the_target_row_is_the_start_row_plus_the_travel_rounded() {
        // Pressed low in row 1 (start row 1.9, floor 1): 0.4 rows down rounds back to row 1, though the finger is in
        // row 2; 0.6 rows rounds to row 2.
        for (travel, want) in [(0.4, None), (0.6, Some(vec![0, 2, 1, 3]))] {
            let mut rig = four_rows();
            // Low in the row, at the cell's left edge: the closed column's mute switch is in the middle of it.
            let at = header_at(1) + vec2(-30.0, 25.6);
            hold(&mut rig, at, 0.3);
            rig.frame(vec![]);
            let to = at + vec2(0.0, travel * 64.0);
            rig.frame(vec![egui::Event::PointerMoved(to)]);
            let f = rig.frame(vec![button(to, false)]);
            assert_eq!(f.reorder, want, "{travel} rows");
        }
    }

    #[test]
    fn the_dragged_row_follows_the_finger_with_a_rubber_band_past_the_ends_and_keeps_its_header_id()
    {
        let mut rig = four_rows();
        // Where each track row's header ends (its top may be clipped), below the tracks' top, two frames on
        // (`read_response` gives the pass before the last).
        let bottoms = |rig: &mut Rig| -> Vec<f32> {
            rig.frame(vec![]);
            rig.frame(vec![]);
            let rect = |i: usize| rig.ctx.read_response(Id::new(("track_header", i)));
            (0..4)
                .map(|i| ((rect(i).expect("drawn").rect.bottom() - TOP) * 100.0).round() / 100.0)
                .collect()
        };
        hold(&mut rig, header_at(1), 0.3);
        rig.frame(vec![]);
        // A row down: the Drums swap with row 2, whose header shows in row 1.
        rig.frame(vec![egui::Event::PointerMoved(header_at(2))]);
        assert_eq!(bottoms(&mut rig), [64.0, 192.0, 128.0, 256.0]);
        // A quarter row on: the Drums' header with the finger, the rest in their rows.
        rig.frame(vec![egui::Event::PointerMoved(
            header_at(2) + vec2(0.0, 16.0),
        )]);
        assert_eq!(bottoms(&mut rig), [64.0, 208.0, 128.0, 256.0]);
        // 2.5 rows past the top (row −2.5): it shows at 0.05 of that, row −0.125, and the master swaps to its row 2.
        rig.frame(vec![egui::Event::PointerMoved(
            header_at(1) - vec2(0.0, 3.5 * 64.0),
        )]);
        assert_eq!(bottoms(&mut rig), [192.0, 56.0, 128.0, 256.0]);
        // The screen alone moves no song: after the drop the rows are as the song has them.
        rig.frame(vec![button(header_at(1), false)]);
        assert_eq!(bottoms(&mut rig), [64.0, 128.0, 192.0, 256.0]);
    }

    /// Ten one-row channels, row 1's header held 300 ms and dragged off its calm zone and back: a drag in place.
    fn ten_rows_dragging() -> Rig {
        let mut song = song_with_a_clip();
        for _ in 0..7 {
            song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
        }
        let mut rig = Rig::new(song);
        hold(&mut rig, header_at(1), 0.3);
        rig.frame(vec![]);
        rig.frame(vec![egui::Event::PointerMoved(
            header_at(1) + vec2(0.0, 20.0),
        )]);
        rig.frame(vec![egui::Event::PointerMoved(header_at(1))]);
        rig
    }

    #[test]
    fn a_scroll_under_a_still_finger_moves_the_target_row_with_it() {
        // The mouse goes sideways onto the grid (the calm zone is vertical only) and its wheel scrolls a row on.
        let mut rig = ten_rows_dragging();
        let on_grid = pos2(600.0, header_at(1).y);
        wheel_at(&mut rig, on_grid, vec2(0.0, -64.0));
        assert_eq!(rig.screen.scroll_y, 64.0);
        let f = rig.frame(vec![button(on_grid, false)]);
        assert_eq!(f.reorder, Some(vec![0, 2, 1, 3, 4, 5, 6, 7, 8, 9]));
    }

    #[test]
    fn the_wheel_over_the_headers_does_not_zoom_the_rows_under_a_header_drag() {
        // The zoom rescaled the rows under the start row and scroll measured at the old height, so a still finger
        // dropped the track a row on.
        let mut rig = ten_rows_dragging();
        let row_u = rig.screen.row_u;
        wheel_at(&mut rig, header_at(1), vec2(0.0, 500.0));
        assert_eq!(rig.screen.row_u, row_u);
        let f = rig.frame(vec![button(header_at(1), false)]);
        assert_eq!(f.reorder, None);
        // Without a hold it zooms.
        wheel_at(&mut rig, header_at(1), vec2(0.0, 500.0));
        assert_ne!(rig.screen.row_u, row_u);
    }

    #[test]
    fn a_sub_track_row_never_starts_a_drag_and_its_release_opens_the_menu() {
        let mut song = song_with_a_clip();
        song.channels[1].add_lane(LaneKind::Drums);
        let mut rig = Rig::new(song);
        hold(&mut rig, header_at(2), 0.3);
        rig.frame(vec![]);
        let to = header_at(3);
        rig.frame(vec![egui::Event::PointerMoved(to)]);
        let f = rig.frame(vec![button(to, false)]);
        assert_eq!(f.reorder, None);
        assert_eq!(rig.screen.track_menu, Some((1, 1, to)));
    }

    #[test]
    fn a_secondary_click_selects_the_track_and_opens_its_menu_there() {
        let mut rig = four_rows();
        assert_eq!(rig.selected, 1);
        let at = header_at(3) + vec2(4.0, 6.0);
        secondary_click(&mut rig, at);
        assert_eq!(rig.selected, 3);
        assert_eq!(rig.screen.track_menu, Some((3, 0, at)));
    }

    #[test]
    fn a_drag_step_swaps_the_channel_whose_swap_lands_the_dragged_primary_nearest_the_target() {
        // One-row channels: the target row's own channel, however far: a swap, not an insert.
        let mut order = vec![0, 1, 2, 3, 4];
        assert_eq!(drag_step(&mut order, &[1.0; 5], 1, 4.0), 4.0);
        assert_eq!(order, [0, 4, 2, 3, 1]);
        // Rows: master 0, A 1-2, B 3, C 4-6.
        let counts = [1.0, 2.0, 1.0, 3.0];
        let mut order = vec![0, 1, 2, 3];
        let mut step = |raw: f32| {
            let at = drag_step(&mut order, &counts, 1, raw);
            (order.clone(), at)
        };
        // A row down, A's primary lands in row 2 swapped with B; it stays there under a still finger.
        assert_eq!(step(2.0), (vec![0, 2, 1, 3], 2.0));
        assert_eq!(step(2.0).0, [0, 2, 1, 3]);
        // In row 3 a swap with C (landing in row 5) is no nearer; in row 4 it is, and a still finger keeps it.
        assert_eq!(step(3.0).0, [0, 2, 1, 3]);
        assert_eq!(step(4.0).0, [0, 2, 3, 1]);
        assert_eq!(step(4.0).0, [0, 2, 3, 1]);
        // The last row for A is 5 (7 rows, less its extra track): past it, 0.05 of the finger.
        let (order, at) = step(7.0);
        assert_eq!(order, [0, 2, 3, 1]);
        assert!((at - 5.1).abs() < 1e-6, "{at}");
        // Past the top, the master swaps down to A's place.
        assert_eq!(step(-1.0), (vec![1, 2, 3, 0], -0.05));
    }

    #[test]
    fn insert_channel_shows_the_add_channel_popup_whose_pick_goes_in_at_the_track() {
        let mut rig = Rig::new(song_with_a_clip());
        secondary_click(&mut rig, header_at(1));
        let insert = rig.track_key((1, 0), TrackOp::InsertChannel);
        assert_eq!(rig.pick(insert), (None, None), "the screen handles it");
        // `Instrument` on the sheet.
        let item =
            add_channel_menu::key_id(Id::new("insert_channel_popup"), ChannelKind::Instrument);
        let (_, insert) = rig.pick(item);
        assert_eq!(
            insert,
            Some((1, AddChannelPick::Kind(ChannelKind::Instrument)))
        );
        rig.frames(vec![vec![]; 12]);
        assert_eq!(rig.rect_of(item), None);
    }

    #[test]
    fn a_sub_track_row_shows_and_edits_its_own_clips_and_menu() {
        let mut song = song_with_a_clip();
        let lane = song.channels[2].add_lane(LaneKind::Notes);
        song.channels[2].lanes[lane].add_clip(0, 4.0);
        let mut rig = Rig::new(song);
        // Row 3 is the MiniSynth's second notes track: its clip (beats 0 to 4) selects there.
        let clip = pos2(GRID_X + 2.0 * BEAT_PT, header_at(3).y);
        rig.click(clip);
        assert_eq!(
            rig.screen.clips.selected,
            Some(ClipRef {
                channel: 2,
                lane: 1,
                id: 1
            })
        );
        // A tap beside it clears the selection; on that (current) track the next shows the insert menu, whose
        // `New Clip` adds a bar.
        let empty = pos2(GRID_X + 10.0 * BEAT_PT, header_at(3).y);
        rig.click(empty);
        rig.click(empty);
        assert_eq!(rig.plus().0, Some(SongEdit::Final));
        assert_eq!(rig.song.channels[2].lanes[1].clips.len(), 2);
        assert_eq!(rig.clips(2).len(), 1, "the primary's are untouched");
        // Its menu is the sub-track's: `Delete Track` is enabled (two notes tracks).
        secondary_click(&mut rig, header_at(3));
        let delete = rig.track_key((2, 1), TrackOp::DeleteTrack);
        let (track, _) = rig.pick(delete);
        assert_eq!(track, Some((2, 1, TrackOp::DeleteTrack)));
    }

    // ---- the keymap's editing and zoom actions (`ui/edit_keys.rs`) ----

    impl Rig {
        /// A press of `key` with `mods` and its release, in one frame; the frame's song edit.
        fn key(&mut self, key: egui::Key, mods: egui::Modifiers) -> Option<SongEdit> {
            self.frame(crate::ui::edit_keys::tests::tap(key, mods).into())
                .edit
        }

        fn starts(&self, channel: usize) -> Vec<(u32, u32)> {
            (self.clips(channel).iter())
                .map(|c| (c.id, c.start_tick))
                .collect()
        }
    }

    #[test]
    fn the_editing_keys_copy_cut_delete_and_paste_the_selected_clips_at_the_touched_beat() {
        use egui::{Key, Modifiers};
        let cmd = Modifiers::COMMAND;
        let mut rig = Rig::new(song_with_a_clip());
        // The touch on the clip, at beat 6, is the grid cursor.
        rig.click(CLIP);
        assert_eq!(rig.key(Key::C, cmd), None);
        assert_eq!(rig.key(Key::V, cmd), Some(SongEdit::Final));
        assert_eq!(rig.starts(2), [(1, 512), (2, 768)]);
        let pasted = ClipRef {
            id: 2,
            ..SYNTH_CLIP
        };
        assert_eq!(rig.screen.clips.selected, Some(pasted));
        assert_eq!(rig.key(Key::Delete, Modifiers::NONE), Some(SongEdit::Final));
        assert_eq!(rig.starts(2), [(1, 512)]);
        assert_eq!(rig.screen.clips.selected, None);
        // Nothing selected: nothing to delete.
        assert_eq!(rig.key(Key::Delete, Modifiers::NONE), None);
        // Cut: on the clipboard and gone; paste puts it back at the cursor.
        rig.click(CLIP);
        assert_eq!(rig.key(Key::X, cmd), Some(SongEdit::Final));
        assert_eq!(rig.starts(2), []);
        assert_eq!(rig.key(Key::V, cmd), Some(SongEdit::Final));
        assert_eq!(rig.starts(2), [(3, 768)]);
    }

    #[test]
    fn escape_deselects_and_enter_selects_the_clip_at_the_cursor_or_adds_one() {
        use egui::{Key, Modifiers};
        let mut rig = Rig::new(song_with_a_clip());
        rig.click(CLIP);
        assert_eq!(rig.screen.clips.selected, Some(SYNTH_CLIP));
        assert_eq!(rig.key(Key::Escape, Modifiers::NONE), None);
        assert_eq!(rig.screen.clips.selected, None);
        // `Select clip`: the clip under the cursor, current and selected, no edit.
        rig.song.channels[2].lanes[0].file.current_clip_id = 0;
        assert_eq!(rig.key(Key::Enter, Modifiers::NONE), None);
        assert_eq!(rig.screen.clips.selected, Some(SYNTH_CLIP));
        assert_eq!(rig.current_clip(), Some(SYNTH_CLIP));
        assert_eq!(rig.starts(2), [(1, 512)]);
        // With no clip there, `Add clip`: a bar on the cursor's track from its beat, current and selected.
        assert_eq!(rig.key(Key::Delete, Modifiers::NONE), Some(SongEdit::Final));
        assert_eq!(rig.key(Key::Enter, Modifiers::NONE), Some(SongEdit::Final));
        assert_eq!(rig.starts(2), [(2, 768)]);
        assert_eq!(rig.clips(2)[0].loop_len_beats, 4.0);
        let added = ClipRef {
            id: 2,
            ..SYNTH_CLIP
        };
        assert_eq!(rig.screen.clips.selected, Some(added));
    }

    #[test]
    fn a_lone_clip_pastes_onto_the_touched_track_of_its_kind() {
        use egui::{Key, Modifiers};
        let cmd = Modifiers::COMMAND;
        let mut song = song_with_a_clip();
        song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
        song.channels[3].lanes[0].add_clip(0, 16.0);
        let mut rig = Rig::new(song);
        rig.click(CLIP);
        rig.key(Key::C, cmd);
        // The other synth's clip, a row lower at beat 6: the cursor goes to its track.
        rig.click(CLIP + vec2(0.0, 64.0));
        assert_eq!(rig.key(Key::V, cmd), Some(SongEdit::Final));
        assert_eq!(rig.starts(3), [(1, 0), (2, 768)]);
        assert_eq!(rig.starts(2), [(1, 512)]);
    }

    #[test]
    fn the_cursor_and_the_clip_clipboard_follow_a_reorder_and_a_lane_insert() {
        use egui::{Key, Modifiers};
        let cmd = Modifiers::COMMAND;
        let mut song = song_with_a_clip();
        song.channels[2].lanes[0].add_clip(1536, 4.0);
        let mut rig = Rig::new(song);
        // The cursor on the synth's track at beat 6; both its clips (a group) on the clipboard.
        rig.click(CLIP);
        let second = ClipRef {
            id: 2,
            ..SYNTH_CLIP
        };
        rig.screen.clips.selected = None;
        rig.screen.clips.group = vec![SYNTH_CLIP, second];
        rig.key(Key::C, cmd);
        // A reorder: the synth (2) and the drums (1) swap, as the app re-keys the playlist after one.
        rig.song.channels.swap(1, 2);
        let swap = |c: usize| match c {
            1 => 2,
            2 => 1,
            c => c,
        };
        rig.screen.clips.rekey(|c, l| Some((swap(c), l)));
        // Two clips go back on their own track, which moved with the clipboard: the earliest on the cursor.
        assert_eq!(rig.key(Key::V, cmd), Some(SongEdit::Final));
        assert_eq!(rig.starts(1), [(1, 512), (2, 1536), (3, 768), (4, 1792)]);
        // A lane inserted above the synth's notes lane: its track is lane 1 now, and the cursor follows it there.
        let mut synth = rig.song.channels.remove(1);
        synth
            .lanes
            .insert(0, crate::song::Lane::new(LaneKind::Notes));
        rig.song.channels.insert(1, synth);
        rig.screen
            .clips
            .rekey(|c, l| Some((c, if c == 1 { l + 1 } else { l })));
        rig.key(Key::Escape, Modifiers::NONE);
        assert_eq!(rig.key(Key::Enter, Modifiers::NONE), None, "Select clip");
        let under = ClipRef {
            channel: 1,
            lane: 1,
            id: 1,
        };
        assert_eq!(rig.screen.clips.selected, Some(under));
        assert!(rig.song.channels[1].lanes[0].clips.is_empty());
        // Its track gone, the clip goes from the clipboard: nothing to paste.
        rig.screen
            .clips
            .rekey(|c, l| ((c, l) != (1, 1)).then_some((c, l)));
        assert_eq!(rig.key(Key::V, cmd), None);
    }

    #[test]
    fn the_editing_keys_paste_and_add_clips_on_the_snap_modes_grid() {
        use crate::ui::piano_roll::SnapMode;
        use egui::{Key, Modifiers};
        let cmd = Modifiers::COMMAND;
        let mut rig = Rig::new(song_with_a_clip());
        // The cursor a hair before beat 6: the beat grid puts a paste on beat 6 (768), the bar grid on beat 4 (512).
        rig.click(CLIP);
        rig.key(Key::C, cmd);
        rig.screen.snap.mode = SnapMode::Bar;
        assert_eq!(rig.key(Key::V, cmd), Some(SongEdit::Final));
        assert_eq!(rig.starts(2), [(1, 512), (2, 512)]);
        // Add clip with no clip at the cursor (both gone): on beat 4 too.
        rig.screen.clips.selected = Some(SYNTH_CLIP);
        rig.key(Key::Delete, Modifiers::NONE);
        rig.screen.clips.selected = Some(ClipRef {
            id: 2,
            ..SYNTH_CLIP
        });
        rig.key(Key::Delete, Modifiers::NONE);
        assert_eq!(rig.key(Key::Enter, Modifiers::NONE), Some(SongEdit::Final));
        assert_eq!(rig.starts(2), [(3, 512)]);
    }

    // The left column, the mini mixer (expanded track headers) and the playhead line.

    /// The rig with its column fully expanded (c = 1).
    fn expanded(song: Song) -> Rig {
        let mut rig = Rig::new(song);
        rig.screen.column = (1.0, 1.0);
        rig.frame(vec![]);
        rig
    }

    fn texts(f: &Frame) -> Vec<(String, Color32, f32, Rect)> {
        (f.shapes.iter())
            .filter_map(|s| match &s.shape {
                egui::Shape::Text(t) => {
                    let format = &t.galley.job.sections[0].format;
                    let rect = t.galley.rect.translate(t.pos.to_vec2());
                    Some((
                        t.galley.text().to_owned(),
                        format.color,
                        format.font_id.size,
                        rect,
                    ))
                }
                _ => None,
            })
            .collect()
    }

    /// The filled rects of `f` in paint order, groups flattened.
    fn rects(f: &Frame) -> Vec<(Rect, Color32)> {
        fn walk(shape: &egui::Shape, out: &mut Vec<(Rect, Color32)>) {
            match shape {
                egui::Shape::Rect(r) => out.push((r.rect, r.fill)),
                egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
                _ => {}
            }
        }
        let mut out = Vec::new();
        f.shapes.iter().for_each(|s| walk(&s.shape, &mut out));
        out
    }

    fn theme_colors() -> crate::theme::ThemeColors {
        theme_by_id(0).colors
    }

    #[test]
    fn the_time_ruler_and_the_grid_start_t_after_the_column_on_a_background_ruler_row() {
        // U = 32: t = 2 points.
        let mut rig = Rig::new(song_with_a_clip());
        let f = rig.frame(vec![]);
        assert_eq!(f.grid_left, 64.0 + 2.0);
        let c = theme_colors();
        let rects = rects(&f);
        // The head is a `background` panel over the full width.
        assert!(rects.contains(&(
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1170.0, TOP)),
            c.background.to_color32()
        )));
        // The lanes too: the clip's lane (the MiniSynth's, not the current track: `controlFill`) starts at the grid.
        let lane = (rects.iter()).find(|(r, fill)| {
            *fill == c.control_fill.to_color32() && (r.top() - TOP - 128.0).abs() < 1e-3
        });
        assert_eq!(lane.map(|l| l.0.left()), Some(66.0));
        let f = expanded(song_with_a_clip()).frame(vec![]);
        assert!(
            (f.grid_left - (5.2 * 32.0 + 2.0)).abs() < 1.0,
            "{}",
            f.grid_left
        );
    }

    #[test]
    fn the_snap_button_is_always_in_the_rulers_top_left_and_a_tap_toggles_snap() {
        // Rect (0, 0, 1.5 U, ruler h − 1 px), on by default.
        let mut rig = Rig::new(song_with_a_clip());
        assert!(rig.screen.snap.on);
        // Left of the play box's touch area, which covers the rest of the cell at beat 0.
        rig.click(LEFT_OF_KNOB);
        assert!(!rig.screen.snap.on);
        // Expanded too.
        let mut rig = expanded(song_with_a_clip());
        rig.click(pos2(24.0, 23.5));
        assert!(!rig.screen.snap.on);
    }

    /// In the Snap button's cell, left of the play box's touch area (from 0.56 U left of the playhead at the grid's
    /// left, x 50: from 32.08), which covers the rest of the cell at beat 0 and takes its touches.
    const LEFT_OF_KNOB: Pos2 = pos2(8.0, 23.5);

    #[test]
    fn a_long_press_on_snap_opens_the_snap_list_whose_pick_turns_snap_on() {
        let mut rig = Rig::new(song_with_a_clip());
        rig.screen.snap.on = false;
        hold(&mut rig, LEFT_OF_KNOB, 0.4);
        rig.frame(vec![]);
        rig.frame(vec![button(LEFT_OF_KNOB, false)]);
        // The popup grows in first.
        for _ in 0..30 {
            rig.frame(vec![]);
        }
        let f = rig.frame(vec![]);
        let labels: Vec<String> = texts(&f).into_iter().map(|t| t.0).collect();
        for label in ["Auto", "1/4 Step", "Beat", "Bar"] {
            assert!(labels.contains(&label.to_owned()), "{label}: {labels:?}");
        }
        let at = texts(&f)
            .into_iter()
            .find(|t| t.0 == "Bar")
            .unwrap()
            .3
            .center();
        rig.click(at);
        assert_eq!(
            rig.screen.snap,
            crate::ui::piano_roll::notes::Snap {
                on: true,
                mode: crate::ui::piano_roll::notes::SnapMode::Bar,
                ..Default::default()
            }
        );
    }

    #[test]
    fn with_snap_off_a_ruler_tap_takes_the_tick_under_it() {
        let mut rig = Rig::new(song_with_a_clip());
        rig.screen.snap.on = false;
        let at = pos2(66.0 + 3.4 * BEAT_PT, 70.0);
        rig.frame(vec![egui::Event::PointerMoved(at)]);
        rig.frame(vec![button(at, true)]);
        // 3.4 beats: tick 435 (whole ticks), not the beat line 384.
        assert_eq!(rig.frame(vec![button(at, false)]).playhead, Some(435));
    }

    #[test]
    fn the_corner_names_the_grids_size_and_the_add_key_over_open_heads() {
        let shown = |rig: &mut Rig| -> Vec<String> {
            let texts = texts(&rig.frame(vec![]));
            texts.into_iter().map(|t| t.0).collect()
        };
        let mut rig = Rig::new(song_with_a_clip());
        let closed = shown(&mut rig);
        // Folded heads leave room for the two keys' signs only (they are drawn, not written).
        let said = |words: &[String], word: &str| words.iter().any(|w| w == word);
        assert!(!said(&closed, "+ TRACK") && !said(&closed, "1/4"));
        assert!(
            rig.ctx
                .read_response(Id::new("add_channel_button"))
                .is_some()
        );
        // Auto comes to a beat at this zoom; a fixed size names itself.
        let mut rig = expanded(song_with_a_clip());
        let open = shown(&mut rig);
        assert!(open.contains(&"+ TRACK".to_owned()) && open.contains(&"1/4".to_owned()));
        rig.screen.snap.size = GridSize::ALL[3];
        let size = rig.screen.snap.size.label();
        assert!(shown(&mut rig).contains(&size), "{size}");
        // The key asks for a track.
        rig.click_id(Id::new("add_channel_button"));
        assert!(rig.screen.add_channel_open);
    }

    #[test]
    fn while_the_column_opens_its_controls_fade_in_with_it() {
        let mut rig = Rig::new(song_with_a_clip());
        rig.click(header_at(2));
        rig.click(header_at(2));
        let solo = |f: &Frame| texts(f).iter().filter(|t| t.0 == "S").count();
        let mut last = 0.0;
        for _ in 0..7 {
            rig.frame(vec![]);
            assert!(rig.screen.column.0 >= last);
            last = rig.screen.column.0;
        }
        // Open: one S per channel but the master's.
        assert_eq!((last, solo(&rig.frame(vec![]))), (1.0, 2));
        rig.click(header_at(2));
        for _ in 0..12 {
            rig.frame(vec![]);
        }
        assert_eq!((rig.screen.column.0, solo(&rig.frame(vec![]))), (0.0, 0));
    }

    #[test]
    fn at_c_1_only_the_header_part_takes_the_header_gestures_and_the_controls_edit_as_params() {
        let mut rig = expanded(song_with_a_clip());
        rig.selected = 2;
        rig.click(header_at(2));
        // That made row 2 current (it was the keyboard's channel already); now its M key.
        rig.screen.column = (1.0, 1.0);
        let mute = pos2(0.7 * 32.0, TOP + 128.0 + 48.0);
        let (edit, _) = rig.click(mute);
        assert_eq!(edit, Some(SongEdit::ChannelParam));
        assert_eq!(rig.song.channels[2].params.0[2], 1.0);
        assert_eq!(rig.screen.column.1, 1.0, "not a header tap");
        // The control's touch is the app's recent control.
        assert_eq!(
            rig.screen.touch.map(|t| (t.0, t.1.target.param)),
            Some((2, 2))
        );
        // The icon cell is still the header: a tap on the current track collapses the column.
        rig.click(header_at(2));
        assert_eq!(rig.screen.column.1, 0.0);
    }

    #[test]
    fn a_held_header_grows_its_icon_by_the_knob_law_and_wobbles_back() {
        let mut rig = Rig::new(song_with_a_clip());
        rig.selected = 2;
        // The icon's width: what is drawn in the middle of the closed cell, clear of its edges.
        let icon = |f: &Frame| {
            let cell = Rect::from_x_y_ranges(9.0..=62.0, TOP + 130.0..=TOP + 180.0);
            (f.shapes.iter())
                .map(|s| s.shape.visual_bounding_rect())
                .filter(|r| r.is_positive() && cell.contains(r.center()) && r.width() < 60.0)
                .filter(|r| r.height() > 5.0 && r.height() < 60.0)
                .fold(Rect::NOTHING, Rect::union)
                .width()
        };
        let rest = icon(&rig.frame(vec![]));
        let cell = |f: &Frame| 63.0 * icon(f) / rest;
        hold(&mut rig, header_at(2), 0.4);
        let mut heights = Vec::new();
        for _ in 0..4 {
            heights.push(cell(&rig.frame(vec![])));
        }
        // Held: 63·(1 + (1 − max(0.01, q))·10/63), q = 0.6 a sixtieth of a second from the hold (the knobs' own law,
        // `widgets::pulse`): with the rig's 0.1 s frames, 1 − 0.6⁷ of the 10 px a frame after it, then 0.99 of them.
        let grown = |k: f32| 63.0 + k * 10.0;
        assert!(
            (heights[0] - grown(1.0 - 0.6f32.powi(7))).abs() < 1.0,
            "{heights:?}"
        );
        assert!(
            heights[1..].iter().all(|h| (h - grown(0.99)).abs() < 1.0),
            "{heights:?}"
        );
        rig.frame(vec![button(header_at(2), false)]);
        let mut back = Vec::new();
        for _ in 0..12 {
            back.push(cell(&rig.frame(vec![])));
        }
        // Let go: it wobbles (overshoots below 63) and settles at 63.
        assert!(back.iter().any(|&h| h < 63.0), "{back:?}");
        assert!((back[11] - 63.0).abs() < 0.1, "{back:?}");
    }

    #[test]
    fn the_playhead_line_shows_stopped_under_the_header_column_and_the_box_on_the_ruler() {
        // No output: the playhead is at tick 0, the grid's left edge (x 50). What shows of each rect: its part inside
        // its clip. At beat 0 the line's left half falls in the t gap and shows; the header column, right edge x 48,
        // is drawn over it.
        let mut rig = Rig::new(song_with_a_clip());
        let f = rig.frame(vec![]);
        let mut shapes: Vec<(Rect, Color32)> = Vec::new();
        for s in &f.shapes {
            let group = match &s.shape {
                egui::Shape::Vec(v) => v.clone(),
                shape => vec![shape.clone()],
            };
            for shape in group {
                // The line's rod is a mesh: it has no fill here.
                let fill = match &shape {
                    egui::Shape::Rect(r) => r.fill,
                    egui::Shape::Mesh(_) => Color32::TRANSPARENT,
                    _ => continue,
                };
                let r = shape.visual_bounding_rect().intersect(s.clip_rect);
                shapes.push((r, fill));
            }
        }
        let tracks = f.area.y_range();
        let on_x = |r: Rect| {
            r.y_range() == down(tracks) && r.left() >= 48.0 && r.x_range().contains(GRID_X)
        };
        let line = (shapes.iter()).position(|&(r, fill)| fill == Color32::TRANSPARENT && on_x(r));
        let shadow = (shapes.iter())
            .position(|&(r, fill)| fill == Color32::BLACK.gamma_multiply(0.4) && on_x(r));
        // A track head's colour line.
        let header = (shapes.iter()).position(|&(r, _)| {
            (r.width() - 0.09 * 32.0).abs() < 0.01
                && (r.left() - 0.07 * 32.0).abs() < 0.01
                && r.top() < TOP + 32.0
        });
        let (line, shadow, header) = (
            line.expect("the line"),
            shadow.expect("its shadow"),
            header.expect("the master row"),
        );
        // Shadow, line, then the header column over them.
        assert!(shadow < line && line < header, "{shadow} {line} {header}");
        // The play box on the ruler, its left edge on the playhead; armed, its icon is REC.
        assert_eq!(box_x(&f), Some(GRID_X));
        assert!(!timeline::testing::play_box_armed(&f.shapes));
        rig.screen.armed = true;
        let f = rig.frame(vec![]);
        assert!(timeline::testing::play_box_armed(&f.shapes));
    }

    #[test]
    fn the_playhead_line_lies_over_the_clips_and_under_the_selections_frame() {
        // The MiniSynth's clip (beats 4 to 8), selected; the playhead dropped on beat 5, inside it.
        let mut rig = Rig::new(song_with_a_clip());
        rig.click(CLIP);
        rig.screen.knob.dropped = Some((640, rig.time + 0.1));
        let f = rig.frame(vec![]);
        let text = theme_colors().text.to_color32();
        // Flattened in paint order (the line is a group: its shadows and a rod).
        let mut order = Vec::new();
        for s in &f.shapes {
            match &s.shape {
                egui::Shape::Vec(v) => order.extend(v.iter().cloned()),
                shape => order.push(shape.clone()),
            }
        }
        let x = GRID_X + 5.0 * BEAT_PT;
        let line = (order.iter()).position(|s| {
            let r = s.visual_bounding_rect();
            matches!(s, egui::Shape::Mesh(_))
                && r.y_range() == down(f.area.y_range())
                && (r.center().x - x).abs() < 1.0
        });
        // The selection's chrome is its pulsing box (beats 4 … 8 of row 2) and its handles; the light outline is the
        // current clip's, drawn with it.
        let sbox = Rect::from_min_max(
            pos2(GRID_X + 4.0 * BEAT_PT, TOP + 128.0),
            pos2(GRID_X + 8.0 * BEAT_PT, TOP + 192.0),
        );
        let frame = (order.iter()).position(|s| {
            matches!(s, egui::Shape::Rect(r) if (r.rect.min - sbox.min).length() < 1e-3 && (r.rect.max - sbox.max).length() < 1e-3)
        });
        let clip = (order.iter()).position(|s| matches!(s, egui::Shape::Rect(r) if r.rect.contains(CLIP) && r.fill != text && r.rect.width() < 200.0));
        let (line, frame, clip) = (
            line.expect("the line"),
            frame.expect("the frame"),
            clip.expect("the clip"),
        );
        assert!(clip < line && line < frame, "{clip} {line} {frame}");
    }

    /// How far down the playlist's playhead line goes in [`song_with_a_clip`]: over its three rows (the master's and two
    /// tracks'), not to the foot of the `area` (owner, 29.12.).
    fn down(area: egui::Rangef) -> egui::Rangef {
        egui::Rangef::new(area.min, area.min + 3.0 * 64.0)
    }

    /// The playlist's playhead line: the x of its rod down the track area, if drawn.
    fn line_x(f: &Frame) -> Option<f32> {
        (timeline::testing::rods(&f.shapes))
            .find(|r| r.y_range() == down(f.area.y_range()))
            .map(|r| crate::ui::timeline::testing::line_x(r, 1.0))
    }

    /// `x` to a thousandth of a point.
    fn r3(x: f32) -> f32 {
        (x * 1000.0).round() / 1000.0
    }

    /// The playhead x the play box shows ([`r3`]), if drawn.
    fn box_x(f: &Frame) -> Option<f32> {
        timeline::testing::play_box_x(&f.shapes, 32.0).map(r3)
    }

    #[test]
    fn a_touch_lift_keeps_the_line_and_the_box_on_the_dropped_beat() {
        // egui clears the latest position on the `PointerGone` that ends a touch in its release frame; the line and the
        // box must not flash back to the transport's tick for that frame.
        let mut rig = Rig::new(song_with_a_clip());
        let (from, to) = (pos2(GRID_X, 70.0), GRID_X + 5.3 * BEAT_PT);
        rig.frame(vec![egui::Event::PointerMoved(from)]);
        rig.frame(vec![button(from, true)]);
        rig.frame(vec![egui::Event::PointerMoved(pos2(to - 10.0, 70.0))]);
        let f = rig.frame(vec![egui::Event::PointerMoved(pos2(to, 70.0))]);
        let held = (line_x(&f), box_x(&f));
        assert_eq!(
            held,
            (Some(GRID_X + 5.0 * BEAT_PT), Some(GRID_X + 5.0 * BEAT_PT))
        );
        let f = rig.frame(vec![
            button(pos2(to, 70.0), false),
            egui::Event::PointerGone,
        ]);
        assert_eq!((line_x(&f), box_x(&f)), held);
        assert_eq!(f.seek, Some(640));
    }

    #[test]
    fn while_the_knob_is_dragged_the_line_and_the_box_follow_the_finger_on_the_snap_grid() {
        // Beat = the finger's (pressed on the playhead: no grab offset), clamped to [view-left beat, song end], rounded
        // to the snap unit (unrounded with Snap off); the drop seeks there. No output: tick 0, x 50.
        let drag = |rig: &mut Rig, from: f32, to: f32| -> (Option<f32>, Option<f32>, Option<u64>) {
            let from = pos2(from, 70.0);
            rig.frame(vec![egui::Event::PointerMoved(from)]);
            rig.frame(vec![button(from, true)]);
            rig.frame(vec![egui::Event::PointerMoved(pos2(to - 10.0, 70.0))]);
            let f = rig.frame(vec![egui::Event::PointerMoved(pos2(to, 70.0))]);
            let shown = (line_x(&f), box_x(&f));
            let seek = rig.frame(vec![button(pos2(to, 70.0), false)]).seek;
            // Let the dropped knob go back to the (absent) output's tick 0.
            rig.time += 1.0;
            rig.frame(vec![]);
            (shown.0, shown.1, seek)
        };
        let beat = |b: f32| GRID_X + b * BEAT_PT;
        // The song ends at the MiniSynth's clip end, beat 8 (tick 1024).
        let mut rig = Rig::new(song_with_a_clip());
        // Snap on (Auto: a beat at this zoom): beat 5.3 → 5.
        assert_eq!(
            drag(&mut rig, GRID_X, beat(5.3)),
            (Some(beat(5.0)), Some(beat(5.0)), Some(640))
        );
        // Snap off: unrounded, the tick under the finger.
        rig.screen.snap.on = false;
        let (line, play_box, seek) = drag(&mut rig, GRID_X, beat(5.3));
        // Tick 678: the box on it, the line on its nearest pixel.
        let x = GRID_X + 678.0 / 128.0 * BEAT_PT;
        assert_eq!(
            (line, play_box, seek),
            (Some(x.round()), Some(r3(x)), Some(678))
        );
        // Bar mode: to the nearest bar (4 beats).
        rig.screen.snap = crate::ui::piano_roll::notes::Snap {
            on: true,
            mode: crate::ui::piano_roll::notes::SnapMode::Bar,
            ..Default::default()
        };
        let x = beat(4.0);
        assert_eq!(
            drag(&mut rig, GRID_X, beat(5.3)),
            (Some(x.round()), Some(r3(x)), Some(512))
        );
        // Past the song end: its end; scrolled, never left of the view-left beat.
        assert_eq!(drag(&mut rig, GRID_X, beat(9.9)).2, Some(1024));
        // A 64-beat song scrolled 2 beats, the playhead held at beat 3 (a drop the output has not reported yet):
        // dragged onto the header column, it stops at the view-left beat 2.
        let mut song = song_with_a_clip();
        song.channels[1].lanes[0].add_clip(0, 64.0);
        let mut rig = Rig::new(song);
        rig.screen.snap.on = false;
        rig.screen.scroll_x = 2.0;
        rig.screen.knob.dropped = Some((384, rig.time + 100.0));
        rig.frame(vec![]);
        let (line, _, seek) = drag(&mut rig, GRID_X + BEAT_PT, 20.0);
        assert_eq!((line, seek), (Some(GRID_X), Some(256)));
    }

    #[test]
    fn plus_clip_duplicate_and_the_floating_snap_take_the_snap_unit() {
        let bar = crate::ui::piano_roll::notes::Snap {
            on: true,
            mode: crate::ui::piano_roll::notes::SnapMode::Bar,
            ..Default::default()
        };
        let button = |i: usize| Id::new(("clip_button", i));
        // The MiniSynth's clip shows 6 beats from beat 4: Duplicate rounds its length up to the unit, 2 bars.
        let mut song = song_with_a_clip();
        song.channels[2].lanes[0].clips[0].visible_len_beats = 6.0;
        let mut rig = Rig::new(song);
        rig.screen.snap = bar;
        rig.buttons(CLIP);
        rig.frame(vec![]);
        assert_eq!(rig.click_id(button(1)).0, Some(SongEdit::Final));
        assert_eq!(rig.clips(2)[1].start_tick, 512 + 1024);
        // The floating Snap: to the nearest bar (900 → 1024; a beat would be 896).
        rig.song.channels[2].lanes[0].clips[1].start_tick = 900;
        rig.frame(vec![]);
        assert_eq!(rig.click_id(button(3)).0, Some(SongEdit::Final));
        assert_eq!(rig.clips(2)[1].start_tick, 1024);
        // `New Clip` at beat 13.6: the nearest bar line, beat 12 (a beat would be 14).
        let mut rig = Rig::new(song_with_a_clip());
        rig.screen.snap = bar;
        rig.click(CLIP);
        let beside = pos2(GRID_X + 13.6 * BEAT_PT, CLIP.y);
        rig.click(beside);
        rig.click(beside);
        assert_eq!(rig.plus().0, Some(SongEdit::Final));
        assert_eq!(rig.clips(2)[1].start_tick, 12 * 128);
        // With Snap off a drag moves to the whole tick under the finger: 0.6 beat is 76.8 ticks.
        let mut rig = Rig::new(song_with_a_clip());
        rig.screen.snap.on = false;
        rig.current();
        rig.drag(CLIP, CLIP + vec2(0.6 * BEAT_PT, 0.0));
        assert_eq!(rig.clips(2)[0].start_tick, 512 + 77);
    }

    // ---- touch `Paste` and a press held over a focus loss ----

    /// Empty space on the MiniSynth's track (row 2, y 176 … 239), at beat 12, on the row's middle.
    const EMPTY_2: Pos2 = pos2(GRID_X + 12.0 * BEAT_PT, 246.5);

    impl Rig {
        /// The insert menu's `Paste` rect as a frame with no input draws it.
        fn paste(&mut self) -> Option<Rect> {
            self.frame(vec![]);
            self.rect_of(Id::new("clip_insert").with(1))
        }

        fn right_click(&mut self, pos: Pos2) {
            let secondary = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Secondary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            self.frames(vec![
                vec![egui::Event::PointerMoved(pos)],
                vec![secondary(true)],
                vec![secondary(false)],
            ]);
        }
    }

    #[test]
    fn a_press_on_empty_space_held_over_a_focus_loss_is_no_tap() {
        // Item 4: `decide` ran before the stale guard, so the stale press was a tap that made the track current.
        let mut rig = Rig::new(song_with_a_clip());
        assert_eq!(rig.selected, 1);
        rig.frames(vec![
            vec![egui::Event::PointerMoved(EMPTY_2)],
            vec![button(EMPTY_2, true)],
            vec![egui::Event::WindowFocused(false)],
            vec![egui::Event::WindowFocused(true)],
            vec![button(EMPTY_2, false)],
        ]);
        assert_eq!(rig.selected, 1, "no track made current");
        assert!(!rig.plus_shown());
    }

    #[test]
    fn a_long_press_or_a_right_click_on_empty_space_shows_the_insert_menu_whose_paste_pastes_at_its_beat()
     {
        // Nothing copied: the menu shows all the same, its `Paste` dimmed and doing nothing (the menu stays).
        let mut rig = Rig::new(song_with_a_clip());
        rig.long_press(EMPTY_2);
        let dead = rig.paste().expect("the insert menu");
        assert_eq!(rig.click(dead.center()), (None, None));
        assert!(rig.paste().is_some());
        rig.click(pos2(600.0, 119.0));
        assert_eq!(rig.paste(), None);
        rig.right_click(EMPTY_2);
        assert!(rig.paste().is_some());
        // The clip copied (the clipboard alone), then deselected.
        rig.buttons(CLIP);
        assert_eq!(rig.click_id(Id::new(("clip_button", 0_usize))).0, None);
        rig.click(EMPTY_2 + vec2(BEAT_PT, 0.0));
        assert_eq!(rig.screen.clips.selected, None);
        let held_at = EMPTY_2 + vec2(BEAT_PT, 10.0);
        rig.frames(vec![
            vec![egui::Event::PointerMoved(held_at)],
            vec![button(held_at, true)],
            vec![],
            vec![],
            vec![],
        ]);
        assert!(rig.paste().is_some(), "the menu shows before lifting");
        rig.frame(vec![button(held_at, false)]);
        let paste = rig.paste().expect("the Paste button");
        // Its tap pastes the clip on that track at the snapped beat (13): one final edit, the copy selected.
        assert_eq!(rig.click(paste.center()).0, Some(SongEdit::Final));
        assert_eq!(rig.starts(2), [(1, 512), (2, 1664)]);
        let pasted = ClipRef {
            id: 2,
            ..SYNTH_CLIP
        };
        assert_eq!(rig.screen.clips.selected, Some(pasted));
        assert_eq!(rig.paste(), None);
        // A right click on empty space shows it too; any other press hides it, and so does a sideways scroll.
        let far = EMPTY_2 + vec2(6.0 * BEAT_PT, 0.0);
        rig.click(far);
        rig.right_click(far);
        assert!(rig.paste().is_some());
        rig.click(pos2(600.0, 119.0));
        assert_eq!(rig.paste(), None);
        rig.right_click(far);
        assert!(rig.paste().is_some());
        wheel_at(&mut rig, pos2(600.0, 300.0), vec2(-40.0, 0.0));
        assert_eq!(rig.paste(), None);
        // A long press that dragged is a marquee only, and one held over a focus loss nothing.
        rig.frames(vec![
            vec![egui::Event::PointerMoved(far)],
            vec![button(far, true)],
            vec![],
            vec![],
            vec![],
        ]);
        let moved = rig.frame(vec![egui::Event::PointerMoved(far + vec2(60.0, 0.0))]);
        assert!(
            !moved.shapes.iter().any(|s| matches!(&s.shape,
            egui::Shape::Text(t) if t.galley.text() == "Paste")),
            "drag hides Paste in the same frame"
        );
        rig.frame(vec![button(far + vec2(60.0, 0.0), false)]);
        assert_eq!(rig.paste(), None);
        rig.frames(vec![
            vec![egui::Event::PointerMoved(far)],
            vec![button(far, true)],
            vec![],
            vec![],
            vec![],
            vec![egui::Event::WindowFocused(false)],
            vec![egui::Event::WindowFocused(true)],
            vec![button(far, false)],
        ]);
        assert_eq!(rig.paste(), None);
    }
}
