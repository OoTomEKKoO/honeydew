//! The DECK (Honeydew's own): the app as a device. In portrait the lower part of the screen is a fixed surface of eight
//! knobs, two rows of keys, the transport and sixteen pads; the upper part is the display, which shows the song, the notes,
//! the sound or the mixer exactly as before.
//!
//! - **Rows**, top to bottom: the current track's modules, the tracks (while the playlist does not show them), the views,
//!   the knob pages, the knobs, the transport with the pads' modes, the pads. The lower rows never move, whatever is shown.
//! - **Views** ([`Place`]): a tap goes there; the lit one's tap goes back to the last one; a key held shows its view until
//!   it is let go. NOTES makes a track's first clip.
//! - **Modes** ([`Mode`]): PLAY (the scale's tones or the kit), STEPS (sixteen steps of the clip) and EDIT (fixed keys for
//!   the chosen notes, [`crate::ui::piano_roll::tools`]). The lit mode's tap folds the pads away for a taller display.
//! - **Hold and turn**: a step held makes the knobs of the STEP page turn that step's note.
//! - **Notes** leave as the on-screen keyboard's do ([`crate::ui::keyboard::Played`]), so recording takes them.
//!
//! Off (`Settings::deck`), in landscape and with the panel hidden, the transport bar and the keyboard are the old ones.

pub mod knobs;
pub mod pages;
pub mod parts;
pub mod skin;
pub mod steps;

use std::collections::HashMap;
use std::rc::Rc;

use eframe::egui::{Align2, Color32, Id, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use crate::haptics::{self, Kind as Feel};
use crate::history::Step as History;
use crate::icons::{IconId, draw_icon};
use crate::song::{AutomationTarget, Event, LaneKind, Song};
use crate::theme::channel_color;
use crate::ui::clips::ClipRef;
use crate::ui::keyboard::{Played, key_name};
use crate::ui::main_screen::{MainScreen, ScreenActions, ScreenInput};
use crate::ui::modules_browser::InsertAt;
use crate::ui::piano_roll::PianoRoll;
use crate::ui::piano_roll::notes::{in_scale, project_scale};
use crate::ui::piano_roll::tools::Tool;
use crate::ui::preview::ClipKey;
use crate::ui::rack::{PresetTarget, is_instrument};
use crate::ui::views::{AppCtx, Nav, Overlay, Slots, View, main_clip};
use crate::ui::{Finger, drums, fingers, focus_lost, sample_row, step_seq};
use knobs::{Bind, Dial, Set};
use pages::Page;
use parts::{Field as Chip, Paint, Pick, fields, plate, press, text};
use skin::{ANTHRACITE, Skin};
use steps::{PADS, Pen, Voice};

/// A key held longer than this shows its view only until it is let go; a step held longer is not taken away by the lift.
const PEEK_S: f64 = 0.3;
/// The shortest a pad's note sounds, in seconds: a quick tap is still a note.
const GATE_S: f64 = 0.06;
/// How long a step or an edit is heard as it is set.
const HEAR_S: f64 = 0.16;
/// The most of the screen's height the DECK takes.
const MOST: f32 = 0.64;

/// Where the display is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Place {
    #[default]
    Song,
    Notes,
    Sound,
    Mix,
    Browse,
}

impl Place {
    const ALL: [(Self, &'static str); 5] = [
        (Self::Song, "SONG"),
        (Self::Notes, "NOTES"),
        (Self::Sound, "SOUND"),
        (Self::Mix, "MIX"),
        (Self::Browse, "BROWSE"),
    ];

    /// The place `view` under `overlays` is.
    fn of(view: View, overlays: &[Overlay]) -> Self {
        for o in overlays.iter().rev() {
            match o {
                Overlay::Rack(_) => return Self::Sound,
                Overlay::PresetPicker { .. }
                | Overlay::ModulesBrowser { .. }
                | Overlay::SampleBrowser => return Self::Browse,
                _ => {}
            }
        }
        match view {
            View::Playlist => Self::Song,
            View::Mixer => Self::Mix,
            _ => Self::Notes,
        }
    }
}

/// What the pads do.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Play,
    Steps,
    Edit,
}

/// The notes a pad plays with its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Chord {
    #[default]
    Off,
    Fifth,
    Triad,
    Seventh,
    Octave,
}

impl Chord {
    const ALL: [Self; 5] = [
        Self::Off,
        Self::Fifth,
        Self::Triad,
        Self::Seventh,
        Self::Octave,
    ];

    fn name(self) -> &'static str {
        ["off", "fifth", "triad", "seventh", "octave"][self as usize]
    }

    /// The scale's tones above the pad's.
    fn degrees(self) -> &'static [usize] {
        match self {
            Self::Off | Self::Octave => &[0],
            Self::Fifth => &[0, 4],
            Self::Triad => &[0, 2, 4],
            Self::Seventh => &[0, 2, 4, 6],
        }
    }
}

/// The knobs' page: the mode's own, the track's, one of the chosen module's, or one of the drum sound's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Sheet {
    #[default]
    Mode,
    Track,
    Sound(usize),
    Module(usize),
}

/// What the current track's pads are for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Plays {
    Notes,
    Drums,
    Audio,
    Nothing,
}

/// A note the DECK sounds.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Sound {
    key: u8,
    velocity: f32,
    finger: Option<u64>,
    since: f64,
    /// When it ends; `None` while its pad is held.
    off: Option<f64>,
}

/// A finger on a pad.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Hand {
    finger: u64,
    pad: usize,
    since: f64,
    /// The lift does nothing more: the tap set the step, a knob turned meanwhile, or the hold was used.
    used: bool,
}

/// What the DECK keeps between frames.
#[derive(Default)]
pub struct State {
    /// The classic transport bar shows above it.
    pub bar: bool,
    mode: Mode,
    folded: bool,
    sheet: Sheet,
    last: Place,
    /// The view key held, and where its lift goes back to.
    peek: Option<(Place, Place)>,
    /// The chosen module of each channel, by ids.
    modules: HashMap<i32, i32>,
    pub(crate) pages: HashMap<u16, Rc<Vec<Page>>>,
    scroll: [f32; 3],
    channel: Option<usize>,
    hands: Vec<Hand>,
    sounds: Vec<Sound>,
    /// Notes struck again while they sound: they start in the next frame, after their note-off.
    again: Vec<Sound>,
    pub(crate) pen: Pen,
    pub(crate) sound: usize,
    pub(crate) bank: usize,
    pub(crate) octave: u8,
    pub(crate) velocity: f32,
    pub(crate) dynamic: f32,
    pub(crate) hold: bool,
    pub(crate) chord: Chord,
    /// The dial a finger is on, and its value as it was taken.
    pub(crate) turning: Option<(Bind, f32)>,
    /// The events a field's dial turns, as they were taken.
    grabbed: Vec<(usize, f64)>,
    /// A clip was changed by a dial: its undo step closes with the finger's lift.
    open: bool,
    pub(crate) rebuild: bool,
    pub(crate) rack_pending: bool,
    /// The drum hits EDIT copied.
    hits: Vec<Event>,
    ready: bool,
}

/// What the app lends the DECK besides [`AppCtx`].
pub struct Host<'a> {
    pub view: View,
    pub overlays: &'a [Overlay],
    pub slots: &'a mut Slots,
    pub screen: &'a mut MainScreen,
    pub input: ScreenInput<'a>,
}

/// The DECK's rows on the screen.
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub all: Rect,
    /// Points for one of the 412 units the width has.
    pub k: f32,
    pub modules: Rect,
    /// None while the display lists the tracks itself.
    pub tracks: Option<Rect>,
    /// The five views, then `•••`.
    pub views: [Rect; 6],
    pub sheets: Rect,
    pub knobs: [Rect; 8],
    /// Play, record, loop, undo, then the three modes.
    pub keys: [Rect; 7],
    /// None while folded.
    pub pads: Option<Rect>,
}

/// `rect` cut into `n` cells side by side, `gap` apart.
fn cells<const N: usize>(rect: Rect, gap: f32) -> [Rect; N] {
    let w = (rect.width() - gap * (N - 1) as f32) / N as f32;
    std::array::from_fn(|i| {
        let x = rect.left() + i as f32 * (w + gap);
        Rect::from_x_y_ranges(x..=x + w, rect.y_range())
    })
}

/// Pad `i` of the 4 × 4 in `area`, left to right and top to bottom.
pub fn pad_rect(area: Rect, i: usize, k: f32) -> Rect {
    let gap = 5.0 * k;
    let row = cells::<4>(area, gap)[i % 4];
    let h = (area.height() - 3.0 * gap) / 4.0;
    let y = area.top() + (i / 4) as f32 * (h + gap);
    Rect::from_x_y_ranges(row.x_range(), y..=y + h)
}

impl Layout {
    /// The rows at the bottom of `screen`: with the tracks' or not, with the pads or `folded`.
    pub fn new(screen: Rect, tracks: bool, folded: bool) -> Self {
        let k = screen.width() / 412.0;
        // Heights in units; the pads take what the display can spare.
        const ROW: f32 = 34.0;
        const VIEWS: f32 = 38.0;
        const SHEETS: f32 = 34.0;
        const KNOB: f32 = 70.0;
        const KEYS: f32 = 40.0;
        const GAP: f32 = 5.0;
        // The tracks' row counts whether it shows or not: the rows below never move.
        let fixed = 6.0 + 2.0 * ROW + VIEWS + SHEETS + 2.0 * KNOB + KEYS + 7.0 * GAP + 9.0;
        let room = MOST * screen.height() / k - fixed - GAP;
        let pads = room.clamp(4.0 * 36.0, 4.0 * 62.0 + 15.0);
        // A squat screen (a small window) squeezes every row alike.
        let v = (0.72 * screen.height() / (k * (fixed + GAP + pads))).min(1.0) * k;
        let mut y = screen.bottom() - 9.0 * v;
        let (left, right) = (screen.left() + 7.0 * k, screen.right() - 7.0 * k);
        let mut row = |h: f32| {
            let rect = Rect::from_x_y_ranges(left..=right, y - h * v..=y);
            y -= (h + GAP) * v;
            rect
        };
        // Bottom up.
        let pads = (!folded).then(|| row(pads));
        let keys = row(KEYS);
        let knobs = row(2.0 * KNOB);
        let sheets = row(SHEETS);
        let views = row(VIEWS);
        let tracks = tracks.then(|| row(ROW));
        let modules = row(ROW);
        let halves = knobs.split_top_bottom_at_y(knobs.center().y);
        let (upper, lower) = (cells::<4>(halves.0, 0.0), cells::<4>(halves.1, 0.0));
        Self {
            all: screen.with_min_y(modules.top() - 7.0 * v),
            k,
            modules,
            tracks,
            views: cells(views, 4.0 * k),
            sheets,
            knobs: std::array::from_fn(|i| if i < 4 { upper[i] } else { lower[i - 4] }),
            keys: cells(keys, 4.0 * k),
            pads,
        }
    }
}

/// The tones of a pad: scale tone `pad` from the root of `octave` up, with the chord's.
fn pad_keys(song: &Song, octave: u8, chord: Chord, pad: usize) -> Vec<u8> {
    let (root, mask) = project_scale(song);
    let from = 12 * (i32::from(octave) + 1) + i32::from(root);
    let tones = || (from.max(0)..128).filter(|&k| in_scale(k as u8, root, mask));
    // Under Chromatic a chord is the major scale's.
    let whole = mask.count_ones() == 12;
    let Some(first) = tones().nth(pad) else {
        return Vec::new();
    };
    let mut keys: Vec<i32> = (chord.degrees().iter())
        .filter_map(|&d| match whole {
            true => Some(first + [0, 0, 4, 0, 7, 0, 11][d]),
            false => tones().nth(pad + d),
        })
        .collect();
    if chord == Chord::Octave {
        keys.push(first + 12);
    }
    keys.into_iter()
        .filter_map(|k| u8::try_from(k).ok().filter(|k| *k < 128))
        .collect()
}

/// A hit `at` this part of the pad's height (0 the top), at the velocity knob's value: the lower, the louder, by `dynamic`.
fn hit(velocity: f32, dynamic: f32, at: f32) -> f32 {
    let by_place = 0.25 + 0.95 * at.clamp(0.0, 1.0);
    (velocity * (1.0 - dynamic) + by_place * dynamic).clamp(0.05, 1.0)
}

impl State {
    fn start(&mut self) {
        if !std::mem::replace(&mut self.ready, true) {
            (self.octave, self.velocity, self.dynamic) = (3, 0.8, 0.5);
        }
    }

    /// Whether the tracks have a row: while the display does not list them.
    pub fn lists_tracks(view: View, overlays: &[Overlay]) -> bool {
        matches!(Place::of(view, overlays), Place::Notes | Place::Sound)
    }

    pub fn folded(&self) -> bool {
        self.folded
    }

    /// Nothing sounds and no finger is known any more: the DECK goes, or its channel does.
    pub fn release(&mut self) {
        self.hands.clear();
        self.sounds.clear();
        self.again.clear();
    }

    fn strike(&mut self, sound: Sound) {
        let known = self.sounds.iter().any(|s| s.key == sound.key);
        if known {
            self.sounds.retain(|s| s.key != sound.key);
            self.again.push(sound);
        } else {
            self.sounds.push(sound);
        }
    }

    /// Sounds `keys` for a moment.
    fn hear(&mut self, keys: &[u8], velocity: f32, now: f64) {
        for &key in keys {
            self.strike(Sound {
                key,
                velocity,
                finger: None,
                since: now,
                off: Some(now + HEAR_S),
            });
        }
    }

    /// The notes to hold this frame, and when the next one ends.
    fn played(&mut self, now: f64) -> (Vec<(u8, f32)>, Option<f64>) {
        self.sounds.retain(|s| s.off.is_none_or(|off| now < off));
        let held = self.sounds.iter().map(|s| (s.key, s.velocity)).collect();
        let next = self.sounds.iter().filter_map(|s| s.off).reduce(f64::min);
        (held, next)
    }
}

/// The clip the pads and EDIT work on: the current one while it holds notes or hits, else the main lane's.
fn target_clip(song: &Song, selected: usize, current: Option<ClipRef>) -> Option<ClipKey> {
    let kind = |k: &ClipKey| {
        song.channels
            .get(k.channel)?
            .lanes
            .get(k.lane)
            .map(|l| l.kind)
    };
    let fits = |k: &ClipKey| {
        k.channel == selected
            && matches!(kind(k), Some(LaneKind::Notes | LaneKind::Drums))
            && k.clip(song).is_some()
    };
    let current = current.map(ClipKey::from).filter(fits);
    current.or_else(|| main_clip(song, selected).filter(fits))
}

/// The track's first clip, a bar long, at the playhead's bar. None for a track without notes or hits.
fn make_clip(app: &mut AppCtx) -> Option<ClipKey> {
    let (channel, bar) = (*app.selected, app.song.time_sig.bar_beats());
    let tick = app.snapshot.map_or(0, |s| s.transport_tick);
    let ticks = u64::from(bar * crate::song::PPQ);
    let start = u32::try_from(tick / ticks * ticks).ok()?;
    let lane = app.song.channels.get_mut(channel)?.lanes.first_mut()?;
    if !matches!(lane.kind, LaneKind::Notes | LaneKind::Drums) {
        return None;
    }
    let id = lane.add_clip(start, f64::from(bar)).id;
    lane.file.current_clip_id = id;
    app.song_edited(true);
    Some(ClipKey {
        channel,
        lane: 0,
        id,
    })
}

fn clip_mut(song: &mut Song, key: ClipKey) -> Option<&mut crate::song::Clip> {
    let lane = song
        .channels
        .get_mut(key.channel)?
        .lanes
        .get_mut(key.lane)?;
    lane.clips.iter_mut().find(|c| c.id == key.id)
}

/// One frame of the DECK.
struct Frame<'a, 'b> {
    p: Paint<'a>,
    l: &'a Layout,
    state: &'a mut State,
    app: &'a mut AppCtx<'b>,
    host: Host<'a>,
    actions: &'a mut ScreenActions,
    navs: &'a mut Vec<Nav>,
    plays: Plays,
    clip: Option<ClipKey>,
    now: f64,
}

/// Draws the DECK in `l` and takes its fingers. What it does to the transport, the history and the keys goes into `actions`,
/// where the display goes into `navs`, as the classic panel's.
pub fn show(
    state: &mut State,
    ui: &mut Ui,
    app: &mut AppCtx,
    host: Host,
    l: &Layout,
    actions: &mut ScreenActions,
    navs: &mut Vec<Nav>,
) {
    state.start();
    let channel = *app.selected;
    let ch = app.song.channels.get(channel);
    let ink = ch.map_or(ANTHRACITE.text, |c| {
        channel_color(c.hue, app.cx.theme).to_color32()
    });
    let plays = match ch.and_then(|c| c.lanes.first()).map(|l| l.kind) {
        Some(LaneKind::Notes) => Plays::Notes,
        Some(LaneKind::Drums) => Plays::Drums,
        Some(LaneKind::Audio) => Plays::Audio,
        _ => Plays::Nothing,
    };
    if state.channel != Some(channel) {
        state.release();
        (state.channel, state.bank, state.turning) = (Some(channel), 0, None);
        if matches!(state.sheet, Sheet::Sound(_) | Sheet::Module(_)) {
            state.sheet = Sheet::Module(0);
        }
    }
    let current = host.screen.clips.current_clip(app);
    let clip = target_clip(app.song, channel, current);
    // The step editor's row and the DECK's sound are one.
    if host.view == View::DrumEditor(channel) {
        state.sound = host.slots.drum_editor.step.selected;
    }
    let p = Paint {
        skin: &ANTHRACITE,
        ink,
        k: l.k,
    };
    // Whatever is no key takes the touch too: nothing below the DECK gets it.
    ui.interact(l.all, Id::new("deck"), Sense::click_and_drag());
    let case = l.all.with_max_y(l.all.bottom() + 20.0 * l.k);
    skin::shadow(
        ui.painter(),
        case,
        12.0 * l.k,
        -2.0,
        8.0 * l.k,
        p.skin.shadow.gamma_multiply(0.7),
    );
    skin::plate(ui.painter(), case, 12.0 * l.k, p.skin.case);
    let now = ui.input(|i| i.time);
    let mut f = Frame {
        p,
        l,
        state,
        app,
        host,
        actions,
        navs,
        plays,
        clip,
        now,
    };
    f.modules(ui);
    f.tracks(ui);
    f.views(ui);
    f.keys(ui);
    f.dials(ui);
    f.pads(ui);
    f.finish(ui);
}

impl Frame<'_, '_> {
    fn place(&self) -> Place {
        Place::of(self.host.view, self.host.overlays)
    }

    /// Goes to `place`. False where the track has no such view.
    fn go(&mut self, place: Place) -> bool {
        let channel = *self.app.selected;
        match place {
            Place::Song => {
                self.navs.push(Nav::Collapse);
                // The playlist shown again would be a toggle; from here it only closes what lies over it.
                self.navs.push(Nav::Show(View::Playlist));
            }
            Place::Mix => self.navs.extend([Nav::Collapse, Nav::Show(View::Mixer)]),
            Place::Notes => {
                let audio = main_clip(self.app.song, channel);
                let Some(key) = self.clip.or(audio).or_else(|| make_clip(self.app)) else {
                    return false;
                };
                self.clip = (self.plays != Plays::Audio).then_some(key);
                self.navs.push(Nav::EditClip(key));
            }
            Place::Sound => {
                if self.place() == Place::Browse {
                    self.navs.push(Nav::Close);
                }
                self.navs.push(Nav::Open(Overlay::Rack(channel)));
            }
            Place::Browse => {
                let modules = self.app.song.channels.get(channel);
                let modules = modules.map_or(&[][..], |c| &c.rack.modules);
                let instrument = modules.iter().find(|m| is_instrument(m.type_id));
                let overlay = match (self.plays, instrument) {
                    (Plays::Drums, _) => Overlay::PresetPicker {
                        channel,
                        target: PresetTarget::Drumset,
                    },
                    (Plays::Audio, _) => Overlay::SampleBrowser,
                    (_, Some(m)) => Overlay::PresetPicker {
                        channel,
                        target: PresetTarget::Module(m.instance_id),
                    },
                    _ => Overlay::ModulesBrowser {
                        channel,
                        at: InsertAt::End,
                    },
                };
                self.navs.push(Nav::Open(overlay));
            }
        }
        true
    }

    fn chosen_module(&self) -> Option<i32> {
        let ch = self.app.song.channels.get(*self.app.selected)?;
        let modules = &ch.rack.modules;
        let kept = self.state.modules.get(&ch.id).copied();
        kept.filter(|&id| ch.rack.get(id).is_some()).or_else(|| {
            let instrument = modules.iter().find(|m| is_instrument(m.type_id));
            instrument.or(modules.first()).map(|m| m.instance_id)
        })
    }

    fn modules(&mut self, ui: &mut Ui) {
        let chosen = self.chosen_module();
        let Some(ch) = self.app.song.channels.get(*self.app.selected) else {
            return;
        };
        let (channel_id, ids): (i32, Vec<i32>) = (
            ch.id,
            ch.rack.modules.iter().map(|m| m.instance_id).collect(),
        );
        let lit = matches!(self.state.sheet, Sheet::Module(_));
        let mut items: Vec<Chip> = (ch.rack.modules.iter())
            .map(|m| Chip {
                text: m.title().to_uppercase(),
                color: match Some(m.instance_id) == chosen {
                    true => self.p.ink,
                    false => Color32::TRANSPARENT,
                },
                on: lit && Some(m.instance_id) == chosen,
                dim: m.params.first().is_some_and(|&v| v < 0.5),
            })
            .collect();
        items.push(Chip {
            text: "+".to_owned(),
            color: Color32::TRANSPARENT,
            on: false,
            dim: false,
        });
        let id = Id::new(("deck modules", channel_id));
        match fields(
            ui,
            self.p,
            id,
            self.l.modules,
            &items,
            &mut self.state.scroll[0],
        ) {
            Some(Pick::Tap(i)) if i < ids.len() => {
                haptics::play(ui.ctx(), Feel::Key);
                // The lit one again: its card.
                if lit && chosen == Some(ids[i]) && self.place() != Place::Sound {
                    self.go(Place::Sound);
                }
                self.state.modules.insert(channel_id, ids[i]);
                self.state.sheet = Sheet::Module(0);
                self.host.slots.rack.nav_go = Some(i);
            }
            Some(Pick::Tap(_)) => {
                haptics::play(ui.ctx(), Feel::Key);
                self.navs.push(Nav::Open(Overlay::ModulesBrowser {
                    channel: *self.app.selected,
                    at: InsertAt::End,
                }));
            }
            Some(Pick::Hold(i)) if i < ids.len() => {
                let on = items[i].dim;
                haptics::toggle(ui.ctx(), on);
                let target = AutomationTarget {
                    instance_id: ids[i],
                    param: 0,
                };
                knobs::set_param(self.state, self.app, target, if on { 1.0 } else { 0.0 });
            }
            _ => {}
        }
    }

    fn tracks(&mut self, ui: &mut Ui) {
        let Some(rect) = self.l.tracks else {
            return;
        };
        let rows: Vec<_> = (self.host.input.tracks.iter())
            .filter(|t| t.lane == 0 && t.channel < self.app.song.channels.len())
            .collect();
        let items: Vec<Chip> = (rows.iter())
            .map(|t| Chip {
                text: self.app.song.channels[t.channel].name.clone(),
                color: channel_color(t.hue, self.app.cx.theme).to_color32(),
                on: t.channel == *self.app.selected,
                dim: t.hidden,
            })
            .collect();
        let id = Id::new("deck tracks");
        let pick = fields(ui, self.p, id, rect, &items, &mut self.state.scroll[1]);
        let Some(Pick::Tap(i)) = pick else {
            return;
        };
        let channel = rows[i].channel;
        if channel == *self.app.selected {
            return;
        }
        haptics::play(ui.ctx(), Feel::Key);
        let place = self.place();
        self.host
            .screen
            .clips
            .make_current_track(self.app, channel, 0);
        // The display stays what it is, on the new track.
        let current = self.host.screen.clips.current_clip(self.app);
        self.clip = target_clip(self.app.song, channel, current);
        self.plays = Plays::Nothing;
        if !self.go(place) {
            self.go(Place::Sound);
        }
        // The rest of the frame is the old track's; the next one is right.
        ui.ctx().request_repaint();
    }

    fn views(&mut self, ui: &mut Ui) {
        let place = self.place();
        for (i, (to, name)) in Place::ALL.into_iter().enumerate() {
            let rect = self.l.views[i];
            let finger = press(ui, Id::new(("deck view", i)), rect);
            if finger.down {
                let target = if to == place { self.state.last } else { to };
                if target != place && self.go(target) {
                    haptics::play(ui.ctx(), Feel::Key);
                    self.state.peek = Some((to, place));
                    self.state.last = place;
                } else if target != place {
                    haptics::play(ui.ctx(), Feel::Reject);
                }
            }
            if let Some(held) = finger.up
                && let Some((_, back)) = self.state.peek.take_if(|p| p.0 == to)
                && held >= PEEK_S
                && to != Place::Browse
                && back != Place::Browse
            {
                haptics::play(ui.ctx(), Feel::Off);
                self.state.last = place;
                self.go(back);
            }
            let face = plate(
                ui,
                self.p,
                rect,
                to == place,
                finger.held.is_some(),
                Some(Color32::WHITE),
            );
            self.name(ui, face, name, to == place, 11.0);
        }
        let rect = self.l.views[5];
        let finger = press(ui, Id::new("deck more"), rect);
        if finger.down {
            self.state.bar = !self.state.bar;
            haptics::toggle(ui.ctx(), self.state.bar);
        }
        let face = plate(
            ui,
            self.p,
            rect,
            self.state.bar,
            finger.held.is_some(),
            Some(Color32::WHITE),
        );
        self.name(ui, face, "•••", self.state.bar, 11.0);
    }

    /// A key's name, over its light.
    fn name(&self, ui: &Ui, face: Rect, name: &str, on: bool, size: f32) {
        let k = self.p.k;
        let color = if on {
            self.p.skin.text
        } else {
            self.p.skin.text_mid
        };
        let at = (face.center() - vec2(0.0, 3.0 * k), Align2::CENTER_CENTER);
        text(ui, self.p, at, name, size, color, face.width() - 6.0 * k);
    }

    fn keys(&mut self, ui: &mut Ui) {
        let (undo, redo) = self.host.input.history;
        let solo = self.host.input.preview.is_some();
        let skin = self.p.skin;
        let playing = self.host.screen.playing;
        let armed = self.host.screen.armed;
        for i in 0..4 {
            let rect = self.l.keys[i];
            let id = Id::new(("deck transport", i));
            let finger = press(ui, id, rect);
            let on = [playing, armed, solo, false][i];
            let light = [skin.play, skin.record, self.p.ink, Color32::WHITE][i];
            let long = finger.up.is_some_and(|s| s >= parts::HOLD_S);
            match i {
                0 if finger.down => {
                    self.host.screen.playing = !playing;
                    haptics::transport(ui.ctx(), !playing);
                }
                // Held: back to where Play started, and from there to the song's start.
                0 if long => self.actions.rewind = true,
                1 if finger.down => {
                    self.host.screen.armed = !armed;
                    haptics::toggle(ui.ctx(), !armed);
                }
                2 if finger.down => {
                    if self.host.input.can_preview {
                        self.actions.preview = true;
                        haptics::toggle(ui.ctx(), !solo);
                    } else {
                        haptics::play(ui.ctx(), Feel::Reject);
                    }
                }
                // Held: the other way.
                3 if finger.up.is_some() => {
                    let (step, can) = match long {
                        true => (History::Redo, redo),
                        false => (History::Undo, undo),
                    };
                    if can {
                        self.actions.step = Some(step);
                    }
                    haptics::play(ui.ctx(), if can { Feel::Key } else { Feel::Reject });
                }
                _ => {}
            }
            let face = plate(ui, self.p, rect, on, finger.held.is_some(), Some(light));
            let k = self.p.k;
            let c = face.center() - vec2(0.0, 2.5 * k);
            match i {
                0 if playing => {
                    let stop = Rect::from_center_size(c, vec2(12.0, 12.0) * k);
                    ui.painter().rect_filled(stop, 2.0 * k, skin.play);
                }
                0 => skin::arrow(ui.painter(), c, 16.0 * k, 0, skin.play),
                1 => {
                    ui.painter().circle_filled(c, 6.5 * k, skin.record);
                }
                _ => {
                    let dim = i == 3 && !undo || i == 2 && !self.host.input.can_preview;
                    let color = if dim {
                        skin.text_low.gamma_multiply(0.6)
                    } else {
                        skin.text_mid
                    };
                    let icon = [IconId::SoloClip, IconId::Undo][i - 2];
                    let m = self.app.cx.m;
                    let size = 22.0 * k / m.u(1.0);
                    draw_icon(
                        ui.painter(),
                        Rect::from_center_size(c, face.size()),
                        icon,
                        color,
                        size_factor(size, m),
                        m,
                    );
                }
            }
        }
        for (i, (mode, name)) in [
            (Mode::Play, "PLAY"),
            (Mode::Steps, "STEPS"),
            (Mode::Edit, "EDIT"),
        ]
        .into_iter()
        .enumerate()
        {
            let rect = self.l.keys[4 + i];
            let finger = press(ui, Id::new(("deck mode", i)), rect);
            let on = self.state.mode == mode;
            if finger.down {
                if on {
                    self.state.folded = !self.state.folded;
                    haptics::toggle(ui.ctx(), !self.state.folded);
                } else {
                    (self.state.mode, self.state.folded) = (mode, false);
                    self.state.sheet = Sheet::Mode;
                    haptics::play(ui.ctx(), Feel::Key);
                }
                self.state.release();
            }
            let face = plate(
                ui,
                self.p,
                rect,
                on,
                finger.held.is_some(),
                Some(self.p.ink),
            );
            self.name(ui, face, name, on, 11.5);
        }
    }

    /// The kit's sounds by name; empty for a track of notes.
    fn sound_names(&self) -> Vec<String> {
        let ch = self.app.song.channels.get(*self.app.selected);
        let kit = ch.and_then(|c| c.drum_kit.as_ref());
        kit.filter(|_| self.plays == Plays::Drums)
            .map_or_else(Vec::new, |k| {
                (k.slots.iter())
                    .map(|s| s.display_name().to_owned())
                    .collect()
            })
    }

    fn voice(&self) -> Voice {
        match self.plays {
            Plays::Drums => Voice::Drum(self.state.sound.min(255) as u8),
            _ => Voice::Notes,
        }
    }

    /// The events the dials turn: the held steps' in STEPS, the chosen notes in EDIT.
    fn which(&mut self) -> Vec<bool> {
        let (song, sig) = (&*self.app.song, self.app.song.time_sig);
        let Some(key) = self.clip else {
            return Vec::new();
        };
        let Some(clip) = key.clip(song) else {
            return Vec::new();
        };
        let voice = self.voice();
        match (self.state.mode, voice) {
            (Mode::Edit, Voice::Notes) => roll(self.host.slots, key).chosen(song),
            (Mode::Edit, Voice::Drum(pad)) => (clip.events.iter())
                .map(|e| matches!(e, Event::Drum { pad: p, .. } if *p == pad))
                .collect(),
            _ => {
                let mut on = vec![false; clip.events.len()];
                for hand in &self.state.hands {
                    let step = self.state.bank * PADS + hand.pad;
                    for i in steps::at(clip, voice, step, sig) {
                        on[i] = true;
                    }
                }
                on
            }
        }
    }

    fn dials(&mut self, ui: &mut Ui) {
        // The pages of this track in this mode.
        let own = match (self.plays, self.state.mode) {
            (Plays::Audio | Plays::Nothing, _) => None,
            (_, Mode::Play) => Some("PADS"),
            (_, Mode::Steps) => Some("STEP"),
            (Plays::Drums, Mode::Edit) => Some("SOUND"),
            (_, Mode::Edit) => Some("NOTE"),
        };
        let module = self.chosen_module();
        let module = module.and_then(|id| {
            let ch = self.app.song.channels.get(*self.app.selected)?;
            ch.rack.get(id).cloned()
        });
        let pages = module.as_ref().map(|m| knobs::module_pages(self.state, m));
        let mut sheets: Vec<(Sheet, String)> = Vec::new();
        sheets.extend(own.map(|name| (Sheet::Mode, name.to_owned())));
        if self.plays == Plays::Drums {
            let sounds = knobs::SOUND_PAGES.iter().enumerate();
            sheets.extend(sounds.map(|(i, n)| (Sheet::Sound(i), (*n).to_owned())));
        }
        sheets.push((Sheet::Track, "TRACK".to_owned()));
        if let Some(pages) = &pages {
            sheets.extend(
                (pages.iter().enumerate()).map(|(i, p)| (Sheet::Module(i), p.name.clone())),
            );
        }
        let mut sheet = self.state.sheet;
        if !sheets.iter().any(|s| s.0 == sheet) {
            // A module with fewer pages, or a track the mode has no page for.
            let first = sheets.iter().find(|s| matches!(s.0, Sheet::Module(_)));
            sheet = match (sheet, first) {
                (Sheet::Module(_) | Sheet::Mode, Some(s)) => s.0,
                _ => sheets[0].0,
            };
        }
        let items: Vec<Chip> = (sheets.iter())
            .map(|(s, name)| Chip {
                text: name.clone(),
                color: if *s == sheet {
                    self.p.ink
                } else {
                    Color32::TRANSPARENT
                },
                on: *s == sheet,
                dim: false,
            })
            .collect();
        let id = Id::new(("deck pages", *self.app.selected));
        if let Some(Pick::Tap(i)) = fields(
            ui,
            self.p,
            id,
            self.l.sheets,
            &items,
            &mut self.state.scroll[2],
        ) {
            haptics::play(ui.ctx(), Feel::Key);
            sheet = sheets[i].0;
            self.state.sheet = sheet;
        }
        let c4 = self.app.middle_c_is_c4;
        let mut which = Vec::new();
        let mut dials: Vec<Dial> = match sheet {
            Sheet::Track => knobs::track_dials(self.app),
            Sheet::Sound(page) => knobs::sound_dials(self.app, self.state.sound, page),
            Sheet::Module(i) => match (&module, pages.as_ref().and_then(|p| p.get(i))) {
                (Some(m), Some(page)) => knobs::module_dials(self.app, m, page),
                _ => Vec::new(),
            },
            Sheet::Mode if self.state.mode == Mode::Play => {
                knobs::play_dials(self.state, self.app, self.plays == Plays::Drums)
            }
            Sheet::Mode => {
                which = self.which();
                let sig = self.app.song.time_sig;
                let clip = self.clip.and_then(|k| k.clip(self.app.song));
                let one_bar = (sig.bar_beats() * sig.steps_per_beat()) as usize;
                let notes = knobs::Notes {
                    events: clip.map_or(&[], |c| &c.events),
                    which: &which,
                    sig,
                    count: clip.map_or(one_bar, |c| steps::count(c, sig)),
                    sounds: self.sound_names(),
                };
                knobs::note_dials(
                    self.state,
                    self.app.song,
                    &notes,
                    self.state.mode == Mode::Steps,
                    c4,
                )
            }
        };
        let was = self.state.turning.map(|t| t.0);
        let turned = knobs::show(
            ui,
            self.p,
            self.state,
            self.app,
            self.host.slots,
            &self.l.knobs,
            &mut dials,
        );
        if turned.touched.is_none() || turned.touched != was {
            self.state.grabbed.clear();
        }
        match turned.change {
            Some((Bind::Set(set), v, _)) => self.set(set, v),
            Some((Bind::Field(field), v, from)) => self.turn(field, v, from, &which),
            _ => {}
        }
        if turned.touched.is_some() {
            // The steps held meanwhile were held for the knob.
            self.state.hands.iter_mut().for_each(|h| h.used = true);
        }
    }

    fn set(&mut self, set: Set, v: f32) {
        let sig = self.app.song.time_sig;
        match set {
            Set::Bar => {
                let clip = self.clip.and_then(|k| k.clip(self.app.song));
                let banks = clip
                    .map_or(1, |c| steps::count(c, sig).div_ceil(PADS))
                    .max(1);
                self.state.bank = knobs::picked(v, banks);
            }
            Set::Sound => self.choose_sound(knobs::picked(v, self.sound_names().len())),
            Set::Bars => {
                let bars = steps::BARS[knobs::picked(v, steps::BARS.len())];
                if let Some(clip) = self.clip.and_then(|k| clip_mut(self.app.song, k)) {
                    steps::set_bars(clip, bars, sig);
                    self.state.open = true;
                    self.app.song_edited(false);
                }
            }
            set => knobs::apply_set(self.state, self.app, set, v),
        }
    }

    /// Field `field`'s dial went to `v`; its finger took it at `from`.
    fn turn(&mut self, field: steps::Field, v: f32, from: f32, which: &[bool]) {
        if !which.contains(&true) {
            knobs::set_pen(&mut self.state.pen, self.app.song, field, v);
            return;
        }
        let sig = self.app.song.time_sig;
        let by = knobs::moved(self.app.song, field, from, v);
        let Some(key) = self.clip else {
            return;
        };
        if let Some(clip) = clip_mut(self.app.song, key) {
            if self.state.grabbed.is_empty() {
                self.state.grabbed = steps::grab(&clip.events, which, field, sig);
            }
            steps::turn(&mut clip.events, &self.state.grabbed, field, by, sig);
        }
        if self.plays == Plays::Notes {
            roll(self.host.slots, key).edited_in_place(self.app.song);
        }
        self.state.open = true;
        self.app.song_edited(false);
    }

    fn choose_sound(&mut self, sound: usize) {
        self.state.sound = sound;
        self.host.slots.drum_editor.step.selected = sound;
    }

    fn pads(&mut self, ui: &mut Ui) {
        let Some(area) = self.l.pads else {
            return;
        };
        if self.plays == Plays::Audio {
            if let Some(row) = self.host.input.sample_row {
                self.actions.sample_row = sample_row::show(ui, &self.app.cx, area, self.p.ink, row);
            }
            return;
        }
        let id = Id::new("deck pads");
        ui.interact(area, id, Sense::click_and_drag());
        if ui.input(focus_lost) {
            self.state.release();
        }
        for f in fingers(ui, id) {
            match f {
                Finger::Down(finger, at) => {
                    let pad = (0..PADS).find(|&i| {
                        pad_rect(area, i, self.l.k)
                            .expand(2.5 * self.l.k)
                            .contains(at)
                    });
                    if let Some(pad) = pad {
                        let rect = pad_rect(area, pad, self.l.k);
                        let low = (at.y - rect.top()) / rect.height();
                        self.down(ui, finger, pad, low);
                    }
                }
                Finger::Up(finger, _) => self.up(ui, finger),
                Finger::Move(..) => {}
            }
        }
        self.held(ui);
        for i in 0..PADS {
            self.pad(ui, i, pad_rect(area, i, self.l.k));
        }
    }

    /// The kit's slot under pad `pad`, counted from the lower left as on every pad box, and its key.
    fn slot(&self, pad: usize) -> Option<(usize, u8)> {
        let ch = self.app.song.channels.get(*self.app.selected)?;
        let kit = ch.drum_kit.as_ref()?;
        let slot = drums::pad_slot(kit, upward(pad));
        Some((slot, kit.pad_note(slot)?))
    }

    fn down(&mut self, ui: &Ui, finger: u64, pad: usize, low: f32) {
        let ctx = ui.ctx().clone();
        let now = self.now;
        let mut hand = Hand {
            finger,
            pad,
            since: now,
            used: false,
        };
        match self.state.mode {
            Mode::Play => {
                let velocity = hit(self.state.velocity, self.state.dynamic, low);
                let keys = match self.plays {
                    Plays::Drums => {
                        let Some((slot, key)) = self.slot(pad) else {
                            return;
                        };
                        self.choose_sound(slot);
                        let names = self.sound_names();
                        haptics::drum(&ctx, names.get(slot).map_or("", |n| n), velocity);
                        vec![key]
                    }
                    Plays::Notes => {
                        let keys = pad_keys(
                            self.app.song,
                            self.state.octave,
                            self.state.chord,
                            upward(pad),
                        );
                        if let Some(&key) = keys.first() {
                            haptics::pad(&ctx, key, velocity);
                            // The next step gets the note last played.
                            self.state.pen.key = key;
                        }
                        keys
                    }
                    _ => return,
                };
                let latch = self.state.hold && self.plays == Plays::Notes;
                let latched = |s: &Sound| s.off.is_none() && s.finger.is_none();
                if latch
                    && keys
                        .iter()
                        .any(|k| self.state.sounds.iter().any(|s| s.key == *k && latched(s)))
                {
                    self.state.sounds.retain(|s| !keys.contains(&s.key));
                } else {
                    for key in keys {
                        self.state.strike(Sound {
                            key,
                            velocity,
                            finger: (!latch).then_some(finger),
                            since: now,
                            off: None,
                        });
                    }
                }
            }
            Mode::Steps => {
                if self.plays == Plays::Nothing {
                    return;
                }
                if self.clip.is_none() {
                    self.clip = make_clip(self.app);
                }
                let (voice, sig, pen) = (self.voice(), self.app.song.time_sig, self.state.pen);
                let step = self.state.bank * PADS + pad;
                let Some(clip) = self.clip.and_then(|k| clip_mut(self.app.song, k)) else {
                    return;
                };
                if steps::at(clip, voice, step, sig).is_empty() {
                    if !steps::put(clip, voice, step, sig, &pen) {
                        haptics::play(&ctx, Feel::Reject);
                        return;
                    }
                    hand.used = true;
                    self.state.grabbed.clear();
                    let velocity = f32::from(pen.velocity) / 255.0;
                    haptics::play_at(&ctx, Feel::StepOn, velocity);
                    self.app.quiet_edited();
                    let key = match voice {
                        Voice::Notes => Some(pen.key),
                        Voice::Drum(slot) => {
                            let ch = &self.app.song.channels[*self.app.selected];
                            (ch.drum_kit.as_ref()).and_then(|k| k.pad_note(usize::from(slot)))
                        }
                    };
                    // Heard at once, unless the song plays it anyway.
                    if let Some(key) =
                        key.filter(|_| !self.host.screen.playing && !self.host.screen.armed)
                    {
                        self.state.hear(&[key], velocity, now);
                    }
                }
            }
            Mode::Edit => {
                haptics::play(&ctx, Feel::Key);
                if self.plays == Plays::Drums {
                    self.edit_drums(&ctx, pad);
                } else if pad != SELECT {
                    self.edit_notes(&ctx, NOTE_TOOLS[pad].1);
                }
            }
        }
        self.state.hands.push(hand);
    }

    fn up(&mut self, ui: &Ui, finger: u64) {
        let now = self.now;
        for s in (self.state.sounds.iter_mut()).chain(&mut self.state.again) {
            if s.finger == Some(finger) {
                (s.finger, s.off) = (None, Some(now.max(s.since + GATE_S)));
            }
        }
        let Some(i) = self.state.hands.iter().position(|h| h.finger == finger) else {
            return;
        };
        let hand = self.state.hands.remove(i);
        if hand.used {
            return;
        }
        match self.state.mode {
            // A tap on a set step takes it away; one held was looked at.
            Mode::Steps if now - hand.since < PEEK_S => {
                let (voice, sig) = (self.voice(), self.app.song.time_sig);
                let step = self.state.bank * PADS + hand.pad;
                let clip = self.clip.and_then(|k| clip_mut(self.app.song, k));
                if clip.is_some_and(|c| steps::clear(c, voice, step, sig)) {
                    self.state.grabbed.clear();
                    haptics::play(ui.ctx(), Feel::StepOff);
                    self.app.quiet_edited();
                }
            }
            Mode::Edit if hand.pad == SELECT && self.plays == Plays::Notes => {
                self.edit_notes(ui.ctx(), Tool::Next);
            }
            _ => {}
        }
    }

    /// The fingers that rest: SELECT held takes every note.
    fn held(&mut self, ui: &Ui) {
        if self.state.mode != Mode::Edit || self.plays != Plays::Notes {
            return;
        }
        let now = self.now;
        let resting = (self.state.hands.iter_mut())
            .find(|h| h.pad == SELECT && !h.used && now - h.since >= parts::HOLD_S);
        if let Some(hand) = resting {
            hand.used = true;
            haptics::play(ui.ctx(), Feel::LongPress);
            self.edit_notes(ui.ctx(), Tool::All);
        } else if self.state.hands.iter().any(|h| !h.used) {
            ui.ctx().request_repaint();
        }
    }

    fn edit_notes(&mut self, ctx: &eframe::egui::Context, tool: Tool) {
        let Some(key) = self.clip else {
            haptics::play(ctx, Feel::Reject);
            return;
        };
        let playhead = (self.app.snapshot.filter(|_| self.host.screen.playing))
            .and_then(|s| steps::local(key.clip(self.app.song)?, s.transport_tick));
        let done = roll(self.host.slots, key).tool(ctx, self.app.song, tool, playhead);
        if done.edited {
            self.app.song_edited(true);
        } else if !done.selected {
            haptics::play(ctx, Feel::Reject);
        }
        if !self.host.screen.playing && !self.host.screen.armed {
            self.state.hear(&done.sound, 0.7, self.now);
        }
    }

    fn edit_drums(&mut self, ctx: &eframe::egui::Context, pad: usize) {
        use step_seq::edit;
        let (sig, sounds) = (self.app.song.time_sig, self.sound_names().len());
        let tool = DRUM_TOOLS[pad].1;
        if let DrumTool::Sound(by) = tool {
            let last = sounds.saturating_sub(1) as i32;
            let to = (self.state.sound as i32 + by).clamp(0, last) as usize;
            self.choose_sound(to);
            let ch = &self.app.song.channels[*self.app.selected];
            let key = ch.drum_kit.as_ref().and_then(|k| k.pad_note(to));
            self.state.hear(key.as_slice(), 0.8, self.now);
            return;
        }
        let slot = self.state.sound.min(255) as u8;
        let hits = std::mem::take(&mut self.state.hits);
        let mut copied = None;
        let mut changed = false;
        if let Some(key) = self.clip {
            let swing = (self.app.song.channels.get(key.channel))
                .and_then(|c| c.lanes.get(key.lane))
                .map_or(0.0, |l| l.swing);
            if let Some(clip) = clip_mut(self.app.song, key) {
                let (before, len) = (clip.events.clone(), clip.loop_len_beats);
                match tool {
                    DrumTool::Louder(by) => {
                        let on: Vec<bool> = (clip.events.iter())
                            .map(|e| matches!(e, Event::Drum { pad, .. } if *pad == slot))
                            .collect();
                        let held = steps::grab(&clip.events, &on, steps::Field::Velocity, sig);
                        steps::turn(&mut clip.events, &held, steps::Field::Velocity, by, sig);
                    }
                    DrumTool::Rotate(right) => edit::rotate(clip, slot, right, (sig, swing)),
                    DrumTool::Fill(every) => edit::fill(clip, slot, every, sig),
                    DrumTool::Clear => edit::clear(clip, slot),
                    DrumTool::Double => {
                        let bar = f64::from(sig.bar_beats());
                        let bars = (clip.loop_len_beats / bar).ceil().max(1.0) as u32;
                        if bars <= 32 {
                            steps::set_bars(clip, 2 * bars, sig);
                        }
                    }
                    DrumTool::Reverse => steps::reverse(clip, slot, sig),
                    DrumTool::Quantize => steps::quantize(clip, slot, sig),
                    DrumTool::Copy => copied = Some(steps::copy(clip, slot)),
                    DrumTool::Paste if !hits.is_empty() => steps::paste(clip, slot, &hits),
                    DrumTool::Paste | DrumTool::Sound(_) => {}
                }
                changed = clip.events != before || clip.loop_len_beats != len;
            }
        }
        let kept = copied.filter(|c| !c.is_empty());
        let done = changed || kept.is_some();
        self.state.hits = kept.unwrap_or(hits);
        if changed {
            self.app.song_edited(true);
        }
        if !done {
            haptics::play(ctx, Feel::Reject);
        }
    }

    /// Draws pad `i` in `rect`.
    fn pad(&self, ui: &Ui, i: usize, rect: Rect) {
        let (p, k) = (self.p, self.p.k);
        let down = self.state.hands.iter().any(|h| h.pad == i);
        let face = self.face(i, down);
        let plate = if face.idle {
            p.skin.pad_off
        } else {
            p.skin.pad
        };
        let r = 9.0 * k;
        let body = skin::raised(
            ui.painter(),
            rect,
            r,
            plate,
            p.skin,
            if down { 1.0 } else { 0.0 },
        );
        let color = face.color.unwrap_or(p.ink);
        skin::fall(ui.painter(), body, r, color, face.glow);
        let inner = body.shrink2(vec2(6.0 * k, 0.0));
        let bar = Rect::from_min_size(
            pos2(inner.left(), body.top() + 5.0 * k),
            vec2(inner.width(), 2.8 * k),
        );
        let bright = if face.dim {
            skin::mix(p.skin.groove, color, 0.6)
        } else {
            color
        };
        let lit = (face.lit > 0.0).then_some(bright);
        skin::light(ui.painter(), bar, lit, face.lit, face.glow, p.skin);
        if face.framed {
            let edge = Stroke::new(1.8 * k, Color32::WHITE.gamma_multiply(0.92));
            ui.painter().rect_stroke(body, r, edge, StrokeKind::Inside);
        }
        let ink = if face.strong {
            p.skin.text
        } else {
            p.skin.text_low
        };
        let at = (pos2(inner.left(), body.top() + 12.0 * k), Align2::LEFT_TOP);
        text(ui, p, at, &face.name, 10.5, ink, inner.width());
        if let Some(dir) = face.arrow {
            let c = body.right_bottom() - vec2(13.0, 12.0) * k;
            skin::arrow(ui.painter(), c, 9.0 * k, dir, p.skin.text_mid);
        } else if !face.note.is_empty() {
            let at = (
                pos2(inner.left(), body.bottom() - 6.0 * k),
                Align2::LEFT_BOTTOM,
            );
            text(ui, p, at, &face.note, 9.0, p.skin.text_low, inner.width());
        }
    }

    fn face(&self, i: usize, down: bool) -> Face {
        let input = &self.host.input.keyboard;
        let sounds = |key: u8| {
            let mine = self.state.sounds.iter().find(|s| s.key == key);
            match mine {
                Some(s) => 0.55 + 0.45 * s.velocity,
                None if (input.notes | input.sounding) >> key & 1 == 1 => 0.6,
                None => 0.0,
            }
        };
        let glow = if down { 0.8 } else { 0.0 };
        match (self.state.mode, self.plays) {
            (_, Plays::Nothing) => Face {
                idle: true,
                ..Face::default()
            },
            (Mode::Play, Plays::Drums) => {
                let Some((slot, key)) = self.slot(i) else {
                    return Face {
                        idle: true,
                        ..Face::default()
                    };
                };
                let names = self.sound_names();
                let glow = f32::max(glow, sounds(key));
                Face {
                    name: names.get(slot).cloned().unwrap_or_default(),
                    lit: 1.0,
                    dim: glow == 0.0,
                    glow,
                    framed: slot == self.state.sound,
                    strong: true,
                    ..Face::default()
                }
            }
            (Mode::Play, _) => {
                let song = &*self.app.song;
                let keys = pad_keys(song, self.state.octave, Chord::Off, upward(i));
                let Some(&key) = keys.first() else {
                    return Face {
                        idle: true,
                        ..Face::default()
                    };
                };
                let root = key % 12 == project_scale(song).0;
                let glow = f32::max(glow, sounds(key));
                Face {
                    name: key_name(key, true, self.app.middle_c_is_c4),
                    lit: if root || glow > 0.0 { 1.0 } else { 0.0 },
                    dim: glow == 0.0,
                    glow,
                    strong: root || glow > 0.0,
                    ..Face::default()
                }
            }
            (Mode::Steps, _) => self.step_face(i, down),
            (Mode::Edit, Plays::Drums) => {
                let (name, tool) = DRUM_TOOLS[i];
                Face {
                    name: name.to_owned(),
                    arrow: match tool {
                        DrumTool::Rotate(right) => Some(if right { 0 } else { 2 }),
                        DrumTool::Sound(by) => Some(if by > 0 { 3 } else { 1 }),
                        _ => None,
                    },
                    glow,
                    lit: glow,
                    strong: true,
                    ..Face::default()
                }
            }
            (Mode::Edit, _) => {
                let (name, tool) = NOTE_TOOLS[i];
                let roll = self
                    .clip
                    .and_then(|k| self.host.slots.piano_roll.rolls.get(&k.channel));
                let chosen = roll.map_or(0, PianoRoll::selected_count);
                let select = i == SELECT;
                let needs = matches!(
                    tool,
                    Tool::Delete | Tool::Split | Tool::Copy | Tool::Duplicate
                );
                Face {
                    name: name.to_owned(),
                    note: match (select, chosen) {
                        (true, 0) => "hold: all".to_owned(),
                        (true, n) => format!("{n} chosen"),
                        _ => String::new(),
                    },
                    arrow: match tool {
                        Tool::Tones(by) => Some(if by > 0 { 3 } else { 1 }),
                        Tool::Steps(by) => Some(if by > 0 { 0 } else { 2 }),
                        _ => None,
                    },
                    glow,
                    lit: if select && chosen > 0 { 1.0 } else { glow },
                    strong: !needs || chosen > 0,
                    ..Face::default()
                }
            }
        }
    }

    fn step_face(&self, i: usize, down: bool) -> Face {
        let sig = self.app.song.time_sig;
        let step = self.state.bank * PADS + i;
        let one_bar = (sig.bar_beats() * sig.steps_per_beat()) as usize;
        let Some(clip) = self.clip.and_then(|k| k.clip(self.app.song)) else {
            return Face {
                name: (step + 1).to_string(),
                idle: step >= one_bar,
                ..Face::default()
            };
        };
        let voice = self.voice();
        let level = steps::level(clip, voice, step, sig);
        let tied = level.is_none() && voice == Voice::Notes && steps::tied(clip, step, sig);
        let tick = self.app.snapshot.map_or(0, |s| s.transport_tick);
        let runs = self.host.screen.playing && steps::playing(clip, tick, sig) == Some(step);
        let note = match (voice, level) {
            (Voice::Notes, Some(_)) => {
                let events = steps::at(clip, voice, step, sig);
                let keys = events.iter().filter_map(|&e| match clip.events[e] {
                    Event::Note { key, .. } => Some(key_name(key, true, self.app.middle_c_is_c4)),
                    _ => None,
                });
                keys.collect::<Vec<_>>().join(" ")
            }
            _ => String::new(),
        };
        // The beats' first steps are easier to find.
        let beat = step.is_multiple_of(sig.steps_per_beat() as usize);
        Face {
            name: (step + 1).to_string(),
            note,
            lit: level.unwrap_or(if tied { 1.0 } else { 0.0 }),
            dim: tied,
            glow: match (runs, level) {
                (true, Some(v)) => 0.5 + 0.5 * v,
                (true, None) => 0.25,
                _ if down => 0.7,
                _ => 0.0,
            },
            color: (runs && level.is_none()).then_some(Color32::WHITE),
            framed: down && level.is_some(),
            strong: beat || level.is_some(),
            idle: step >= steps::count(clip, sig),
            ..Face::default()
        }
    }

    /// The end of the frame: the notes to the app, and what waited for a finger's lift.
    fn finish(&mut self, ui: &Ui) {
        if !self.state.hold {
            // HOLD turned off lets go of what it held.
            self.state
                .sounds
                .retain(|s| s.finger.is_some() || s.off.is_some());
        }
        let (held, next) = self.state.played(self.now);
        self.actions.keys = Played {
            held: match self.host.input.keyboard.enabled {
                true => held,
                false => Vec::new(),
            },
            tapped: Vec::new(),
        };
        // Struck again: off in this frame, on in the next.
        if !self.state.again.is_empty() {
            let again = std::mem::take(&mut self.state.again);
            self.state.sounds.extend(again);
            ui.ctx().request_repaint();
        }
        if let Some(next) = next {
            let wait = (next - self.now).max(0.0) as f32;
            ui.ctx().request_repaint_after_secs(wait);
        }
        self.state.settle(self.app, self.host.slots, self.clip);
    }
}

impl State {
    /// Closes what a dial opened once its finger is up: the clip's undo step, a note effect's rebuild, the drum strips' state.
    fn settle(&mut self, app: &mut AppCtx, slots: &mut Slots, clip: Option<ClipKey>) {
        if self.turning.is_some() {
            return;
        }
        let rebuild = std::mem::take(&mut self.rebuild);
        if std::mem::take(&mut self.open) {
            if let Some(key) = clip {
                // The roll's own selection goes along; without one the clip is put in order all the same.
                if let Some(roll) = slots.piano_roll.rolls.get_mut(&key.channel) {
                    roll.sort_in_place(app.song);
                }
                if let Some(clip) = clip_mut(app.song, key) {
                    steps::sort(clip);
                }
            }
            app.song_edited(true);
        } else if rebuild {
            app.song_edited(true);
        }
        if std::mem::take(&mut self.rack_pending) {
            app.rack_state_edited();
        }
    }
}

/// The piano roll of `key`'s clip, opened on it if it was elsewhere.
fn roll(slots: &mut Slots, key: ClipKey) -> &mut PianoRoll {
    let roll = (slots.piano_roll.rolls.entry(key.channel))
        .or_insert_with(|| PianoRoll::new(key.channel, key.lane, Some(key.id)));
    roll.open(key.lane, key.id);
    roll
}

/// Pad `i` (left to right, top to bottom) counted from the lower left up.
fn upward(i: usize) -> usize {
    4 * (3 - i / 4) + i % 4
}

/// The icon size factor that draws an icon `u` U wide.
fn size_factor(u: f32, m: &crate::metrics::Metrics) -> f32 {
    // `icon_edge` is linear in it.
    let one = crate::icons::icon_edge(100.0, m) / 100.0;
    m.u(u) / one.max(1e-3)
}

/// How a pad looks.
#[derive(Clone, Debug, Default)]
struct Face {
    name: String,
    /// The small line at the bottom.
    note: String,
    arrow: Option<u8>,
    /// The light bar's length, 0 off.
    lit: f32,
    /// The bar is on standby: lit, but weak.
    dim: bool,
    /// The light on the pad.
    glow: f32,
    color: Option<Color32>,
    framed: bool,
    strong: bool,
    /// Nothing is on it.
    idle: bool,
}

/// The pad of EDIT that selects.
const SELECT: usize = 15;

/// EDIT's pads on a track of notes.
const NOTE_TOOLS: [(&str, Tool); PADS] = [
    ("OCT +", Tool::Octave(1)),
    ("UP", Tool::Tones(1)),
    ("DUPLICATE", Tool::Duplicate),
    ("DELETE", Tool::Delete),
    ("EARLIER", Tool::Steps(-1)),
    ("DOWN", Tool::Tones(-1)),
    ("LATER", Tool::Steps(1)),
    ("SPLIT", Tool::Split),
    ("OCT -", Tool::Octave(-1)),
    ("SHORTER", Tool::Length(false)),
    ("LONGER", Tool::Length(true)),
    ("JOIN", Tool::Join),
    ("QUANTIZE", Tool::Quantize),
    ("COPY", Tool::Copy),
    ("PASTE", Tool::Paste),
    ("SELECT", Tool::Next),
];

#[derive(Clone, Copy, Debug, PartialEq)]
enum DrumTool {
    Louder(f64),
    Sound(i32),
    Rotate(bool),
    Fill(usize),
    Double,
    Clear,
    Reverse,
    Quantize,
    Copy,
    Paste,
}

/// EDIT's pads on a drum track: they work on the chosen sound's hits.
const DRUM_TOOLS: [(&str, DrumTool); PADS] = [
    ("LOUDER", DrumTool::Louder(0.1)),
    ("SOUND", DrumTool::Sound(1)),
    ("DOUBLE", DrumTool::Double),
    ("CLEAR", DrumTool::Clear),
    ("EARLIER", DrumTool::Rotate(false)),
    ("SOUND", DrumTool::Sound(-1)),
    ("LATER", DrumTool::Rotate(true)),
    ("REVERSE", DrumTool::Reverse),
    ("SOFTER", DrumTool::Louder(-0.1)),
    ("FILL 4", DrumTool::Fill(4)),
    ("FILL 2", DrumTool::Fill(2)),
    ("FILL 1", DrumTool::Fill(1)),
    ("QUANTIZE", DrumTool::Quantize),
    ("COPY", DrumTool::Copy),
    ("PASTE", DrumTool::Paste),
    ("FILL 3", DrumTool::Fill(3)),
];

/// The skin the app draws with.
pub const SKIN: &Skin = &ANTHRACITE;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::song::scales::scale_to_stored;

    #[test]
    fn the_lower_rows_never_move_and_the_display_keeps_its_share() {
        let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(412.0, 900.0));
        let (a, b) = (
            Layout::new(screen, true, false),
            Layout::new(screen, false, false),
        );
        assert_eq!(
            (a.pads, a.keys, a.knobs, a.views),
            (b.pads, b.keys, b.knobs, b.views)
        );
        assert!(a.all.height() <= 0.65 * screen.height(), "{:?}", a.all);
        assert!(a.all.height() > b.all.height());
        let folded = Layout::new(screen, false, true);
        assert!(folded.pads.is_none() && folded.all.height() < b.all.height() - 150.0);
        // Pads stay big enough for a thumb, and nothing overlaps.
        let pad = pad_rect(a.pads.unwrap(), 0, a.k);
        assert!(pad.height() >= 40.0 && pad.width() >= 90.0, "{pad:?}");
        assert!(a.modules.bottom() < a.tracks.unwrap().top());
        assert!(a.knobs[4].bottom() < a.keys[0].top());
        // A small window squeezes it.
        let small = Rect::from_min_size(pos2(0.0, 0.0), vec2(500.0, 600.0));
        let l = Layout::new(small, true, false);
        assert!(l.all.top() > 0.2 * small.height(), "{:?}", l.all);
    }

    #[test]
    fn the_pads_climb_the_scale_from_the_lower_left() {
        let song = Song {
            key_scale: scale_to_stored(0),
            ..Song::default()
        };
        assert_eq!((upward(12), upward(15), upward(0)), (0, 3, 12));
        let tones: Vec<u8> = (0..4)
            .map(|p| pad_keys(&song, 3, Chord::Off, p)[0])
            .collect();
        assert_eq!(tones, [48, 50, 52, 53]);
        assert_eq!(pad_keys(&song, 3, Chord::Triad, 0), [48, 52, 55]);
        assert_eq!(pad_keys(&song, 3, Chord::Triad, 1), [50, 53, 57]);
        assert_eq!(pad_keys(&song, 3, Chord::Octave, 0), [48, 60]);
        // Past the last key a pad is empty, not wrong.
        assert!(pad_keys(&song, 9, Chord::Seventh, 15).is_empty());
    }

    #[test]
    fn a_hit_lower_on_the_pad_is_louder() {
        assert_eq!(hit(0.8, 0.0, 0.0), hit(0.8, 0.0, 1.0));
        assert!(hit(0.8, 0.5, 0.9) > hit(0.8, 0.5, 0.2));
        assert!(hit(1.0, 1.0, 1.0) <= 1.0);
    }

    #[test]
    fn a_note_struck_again_goes_off_first() {
        let mut state = State::default();
        let sound = |finger| Sound {
            key: 60,
            velocity: 0.5,
            finger: Some(finger),
            since: 0.0,
            off: None,
        };
        state.strike(sound(1));
        assert_eq!(state.played(0.0).0.len(), 1);
        state.strike(sound(2));
        assert!(state.played(0.0).0.is_empty());
        assert_eq!(state.again.len(), 1);
    }
}
