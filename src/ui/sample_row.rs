//! The audio clip's panel. It sits in the keyboard area instead of the keyboard while the current channel's main lane is
//! audio and a clip is current ([`current`]), and works on that clip. Its controls are big tiles that fill the area:
//! fields, whose whole face is the slider ([`widgets::field`]), and buttons.
//!
//! - **Pages** ([`Page`]) follow what is worked on, there are no tabs: the audio editor's lane list picks them. `Clip`
//!   (the lanes `VOL`, `PAN`, `SPEED`, and every other view): the sample, `REVERSE`, `NORMALIZE`, and the sliders
//!   `LEVEL`, `PAN`, `SPEED` (slot `PRMS` 0–2) and `PITCH` (`STR1` semitones as st/48 + 0.5). `Warp`: SYNC, the clip's
//!   tempo, the warp mode, `TIGHTEN` and `SWING`. `Slice`: where the clip is cut and what becomes of the slices; while
//!   one is picked, what is done to that slice.
//! - **Layout** ([`layout`]): two rows, the buttons over the taller fields, where the area is [`TWO_ROWS`] U tall
//!   (portrait's audio editor makes room for them, [`TOOLS_H`]); all in one row in a lower one (landscape).
//!
//! The panel draws from a [`Row`] and returns a [`RowAction`]; the app writes it as a song edit, ongoing while a field
//! drags and final (one undo step and an engine rebuild) on its release or a button's tap: a slot's value by [`apply`],
//! a clip's edit in `app/slicing.rs`.

use eframe::egui::{Color32, Id, Rect, Ui, pos2};

use super::UiCtx;
use super::keyboard_settings::pads_rect;
use super::preview::ClipKey;
use super::views::audio_editor;
use super::widgets::{self, Button, Control, ParamMenu};
use crate::metrics::{FontSize, Metrics};
use crate::params::{DRUM_SLOT_PARAMS, Fmt};
use crate::song::{Clip, LaneKind, SamplerSlot, Song};
use honeydew_audio::clip_edit::{MAX_SLICE_FADE, SLICE_FADE, Slice, WarpMode};
use honeydew_audio::sample_edit::speed_semitones;

/// The widest the controls get, U: on a wide screen they stay under the thumbs.
const MAX_W: f32 = 52.0;
/// The margin at the sides and the gap between two controls, U.
const MARGIN: f32 = 0.4;
const GAP: f32 = 0.35;
/// The two rows' heights, U, shrunk together in a lower area.
const BUTTONS_H: f32 = 2.3;
const FIELDS_H: f32 = 3.0;
/// An area this tall (U, under its top gap) shows two rows.
const TWO_ROWS: f32 = 3.9;
/// The area the audio editor asks of the keyboard panel in portrait, U: both rows whole, with their margins.
pub const TOOLS_H: f32 = 0.35 + BUTTONS_H + GAP + FIELDS_H + 0.4;
/// Pitch steps: −24 … +24 semitones.
const PITCH_STEPS: usize = 49;
/// The clip tempo's range, BPM.
const BPM: [f32; 2] = [40.0, 240.0];
/// A slice's gain, dB.
const GAIN: [f32; 2] = [-24.0, 12.0];
/// How often a slice may repeat.
pub const REPEATS: [u8; 8] = [1, 2, 3, 4, 6, 8, 12, 16];
/// The steps `AT GRID` cuts at: in beats, and as they read.
pub const CUT_STEPS: [(f64, &str); 6] = [
    (4.0, "1 BAR"),
    (2.0, "1/2"),
    (1.0, "1/4"),
    (0.5, "1/8"),
    (0.25, "1/16"),
    (0.125, "1/32"),
];

/// The panel's controls.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ctl {
    // Clip.
    Pick,
    Rev,
    Normalize,
    Level,
    Pan,
    Speed,
    Pitch,
    // Warp; SYNC is Clip's too, in one row.
    Sync,
    FitBars,
    ToBeat,
    /// The block's `PIN ALL` ([`crate::ui::audio_editor`]): a marker on every hit.
    PinAll,
    Unpin,
    Mode,
    ClearWarp,
    Bpm,
    Tighten,
    Swing,
    Sens,
    // Slice.
    CutHits,
    CutGrid,
    Dice,
    Reset,
    CutStep,
    ToClips,
    ToPads,
    // A picked slice.
    All,
    SliceRev,
    SliceMute,
    Split,
    Join,
    // FLIP ([`crate::ui::audio_editor`]): a new take, the one there as its knobs stand now, take `k`, and `KEEP`.
    Flip,
    FlipAgain,
    Take(u8),
    /// The slices the takes are made of.
    Original,
    Keep,
    /// The song gets the page's locks.
    FlipStore,
    // COMP ([`crate::ui::audio_editor`]): the plan of picture `k`, a thrown one, the one in well `k`, and its `KEEP`.
    Pattern(u8),
    CompDice,
    CompTake(u8),
    CompKeep,
    /// Lane `k` plays all through, or goes out of the clip.
    LaneAll(u8),
    LaneOut(u8),
    SliceGain,
    SlicePitch,
    SliceRepeat,
    SliceDecay,
    SliceFade,
    SlicePart,
}

/// What the panel works on (module docs).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Page {
    #[default]
    Clip,
    Warp(WarpRow),
    Slice(SliceRow),
}

/// What the Warp page shows.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WarpRow {
    /// A marker is picked: `TO BEAT` and `UNPIN` work on it.
    pub picked: bool,
    /// There is something for `CLEAR`.
    pub warped: bool,
    pub mode: WarpMode,
    /// The clip's own tempo, BPM.
    pub bpm: f32,
    pub tighten: f32,
    pub swing: f32,
    pub sens: f32,
    /// How many hits the Sensitivity finds.
    pub hits: usize,
    /// How many markers there are.
    pub pins: usize,
}

/// What the Slice page shows.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SliceRow {
    /// The clip is cut at the grid, not at its hits; at the grid every [`CUT_STEPS`] `step`.
    pub grid: bool,
    pub step: usize,
    pub sens: f32,
    /// How many slices there are.
    pub count: usize,
    /// There is something for `RESET`.
    pub edited: bool,
    /// The picked slice.
    pub picked: Option<Slice>,
    /// The fade `FADE` shows, in ms: the picked slice's, else the longest there is.
    pub fade: f32,
}

/// The id of the panel's control `ctl`.
pub fn id(ctl: Ctl) -> Id {
    Id::new("sample_row").with(ctl)
}

/// What the panel shows: the slot's values, the sliders' normalised.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Row<'a> {
    pub page: Page,
    /// The sample's name.
    pub name: &'a str,
    pub level: f32,
    pub pan: f32,
    pub speed: f32,
    /// `STR1` pitch as st/48 + 0.5.
    pub pitch: f32,
    pub reverse: bool,
    pub sync: bool,
    /// How it is stretched, also where the warp page does not show.
    pub mode: WarpMode,
}

impl<'a> Row<'a> {
    /// `slot`'s values; a clip without a slot shows the default slot's.
    pub fn of(slot: Option<&SamplerSlot>, name: &'a str, page: Page) -> Self {
        let default = SamplerSlot::default();
        let slot = slot.unwrap_or(&default);
        let [level, pan, speed, ..] = slot.params;
        Self {
            page,
            name,
            level,
            pan,
            speed,
            // A file may hold any pitch: the slider shows it at its end.
            pitch: (slot.file.pitch_semitones / 48.0 + 0.5).clamp(0.0, 1.0) as f32,
            reverse: slot.file.reverse,
            sync: slot.file.stretch_mode != 0,
            mode: (slot.file.edit.as_ref()).map_or_else(WarpMode::default, |e| e.mode),
        }
    }

    /// Field `ctl`'s value, 0 … 1 (a button has none).
    pub(crate) fn get(self, ctl: Ctl) -> f32 {
        let warp = match self.page {
            Page::Warp(w) => w,
            _ => WarpRow::default(),
        };
        let slices = match self.page {
            Page::Slice(s) => s,
            _ => SliceRow::default(),
        };
        let s = slices.picked.unwrap_or(Slice::new(0.0, 1.0));
        match ctl {
            Ctl::Level => self.level,
            Ctl::Pan => self.pan,
            Ctl::Speed => self.speed,
            Ctl::Pitch => self.pitch,
            Ctl::Bpm => share(BPM, warp.bpm),
            Ctl::Tighten => warp.tighten,
            Ctl::Swing => warp.swing,
            Ctl::Sens if matches!(self.page, Page::Warp(_)) => warp.sens,
            Ctl::Sens => slices.sens,
            Ctl::CutStep => crate::params::menu_value(slices.step, CUT_STEPS.len()),
            Ctl::SliceGain => share(GAIN, decibels(s.gain)),
            Ctl::SlicePitch => share([-24.0, 24.0], s.pitch),
            Ctl::SliceRepeat => {
                let i = REPEATS.iter().rposition(|&n| n <= s.repeat).unwrap_or(0);
                crate::params::menu_value(i, REPEATS.len())
            }
            Ctl::SliceDecay => s.decay,
            Ctl::SliceFade => fade_knob(slices.fade),
            Ctl::SlicePart => s.part,
            _ => 0.0,
        }
    }

    /// Field `ctl`'s name, its value `v` as text, its default and its steps.
    pub(crate) fn name_of(self, ctl: Ctl) -> &'static str {
        name(self, ctl)
    }

    pub(crate) fn text(self, ctl: Ctl, v: f32) -> String {
        text(self, ctl, v)
    }

    /// `EVERY`'s step alone.
    pub(crate) fn step_name(self, v: f32) -> String {
        CUT_STEPS[crate::params::menu_index(v, CUT_STEPS.len())]
            .1
            .to_owned()
    }

    pub(crate) fn default_of(self, ctl: Ctl) -> f32 {
        standing(ctl, self.get(ctl)).0
    }

    pub(crate) fn steps_of(self, ctl: Ctl) -> Option<usize> {
        standing(ctl, 0.0).1
    }

    /// The panel's controls: the buttons' row and the fields' row, each with its share of the width.
    fn rows(self, one_row: bool) -> [Vec<(Ctl, f32)>; 2] {
        let even = |ctls: &[Ctl]| ctls.iter().map(|&c| (c, 1.0)).collect::<Vec<_>>();
        match self.page {
            Page::Clip if one_row => [
                vec![(Ctl::Pick, 1.4)],
                even(&[
                    Ctl::Level,
                    Ctl::Pan,
                    Ctl::Speed,
                    Ctl::Pitch,
                    Ctl::Rev,
                    Ctl::Sync,
                ]),
            ],
            Page::Clip => [
                vec![(Ctl::Pick, 2.0), (Ctl::Rev, 1.0), (Ctl::Normalize, 1.0)],
                even(&[Ctl::Level, Ctl::Pan, Ctl::Speed, Ctl::Pitch]),
            ],
            Page::Warp(w) => [
                if w.picked {
                    even(&[Ctl::ToBeat, Ctl::Unpin, Ctl::Mode, Ctl::ClearWarp])
                } else {
                    even(&[Ctl::Sync, Ctl::FitBars, Ctl::Mode, Ctl::ClearWarp])
                },
                even(&[Ctl::Bpm, Ctl::Tighten, Ctl::Swing, Ctl::Sens]),
            ],
            Page::Slice(s) if s.picked.is_some() => [
                even(&[
                    Ctl::All,
                    Ctl::SliceRev,
                    Ctl::SliceMute,
                    Ctl::Split,
                    Ctl::Join,
                ]),
                even(&[
                    Ctl::SliceGain,
                    Ctl::SlicePitch,
                    Ctl::SliceRepeat,
                    Ctl::SliceDecay,
                ]),
            ],
            Page::Slice(s) => {
                let how = if s.grid { Ctl::CutStep } else { Ctl::Sens };
                [
                    even(&[Ctl::CutHits, Ctl::CutGrid, Ctl::Dice, Ctl::Reset]),
                    vec![(how, 2.0), (Ctl::ToClips, 1.0), (Ctl::ToPads, 1.0)],
                ]
            }
        }
    }

    /// Button `ctl`'s name, whether it is lit and whether it takes a tap.
    pub(crate) fn button(self, ctl: Ctl) -> (&'static str, bool, bool) {
        let (mut picked, mut warped) = (false, false);
        if let Page::Warp(w) = self.page {
            (picked, warped) = (w.picked, w.warped);
        }
        let s = match self.page {
            Page::Slice(s) => s,
            _ => SliceRow::default(),
        };
        let slice = s.picked.unwrap_or(Slice::new(0.0, 1.0));
        match ctl {
            Ctl::Rev => ("REVERSE", self.reverse, true),
            Ctl::Normalize => ("NORMALIZE", false, true),
            Ctl::Sync => ("SYNC", self.sync, true),
            Ctl::FitBars => ("FIT TO BARS", false, true),
            Ctl::ToBeat => ("TO BEAT", false, picked),
            Ctl::Unpin => ("UNPIN", false, picked),
            Ctl::ClearWarp => ("CLEAR", false, warped),
            Ctl::CutHits => ("AT HITS", !s.grid, true),
            Ctl::CutGrid => ("AT GRID", s.grid, true),
            Ctl::Dice => ("DICE", false, s.count > 1),
            Ctl::Reset => ("RESET", false, s.edited),
            Ctl::ToClips => ("TO CLIPS", false, s.count > 1),
            Ctl::ToPads => ("TO PADS", false, s.count > 1),
            Ctl::All => ("ALL", false, true),
            Ctl::SliceRev => ("REVERSE", slice.reverse, true),
            Ctl::SliceMute => ("MUTE", slice.mute, true),
            Ctl::Split => ("SPLIT", false, true),
            Ctl::Join => ("JOIN", false, s.count > 1),
            _ => ("", false, true),
        }
    }
}

/// `v` as its share of `range`, and back.
fn share(range: [f32; 2], v: f32) -> f32 {
    ((v - range[0]) / (range[1] - range[0])).clamp(0.0, 1.0)
}

fn unshare(range: [f32; 2], v: f32) -> f32 {
    range[0] + (range[1] - range[0]) * v
}

/// A slice's fade in ms at its knob's `v`, finer where it is short, and back.
fn fade_ms(v: f32) -> f32 {
    SLICE_FADE + (MAX_SLICE_FADE - SLICE_FADE) * v.clamp(0.0, 1.0).powi(3)
}

fn fade_knob(ms: f32) -> f32 {
    ((ms - SLICE_FADE) / (MAX_SLICE_FADE - SLICE_FADE))
        .max(0.0)
        .cbrt()
}

fn decibels(gain: f32) -> f32 {
    20.0 * gain.max(1e-4).log10()
}

/// The clip tempo field `v` sets, in tenths of a BPM.
pub fn bpm_of(v: f32) -> f32 {
    (unshare(BPM, v) * 10.0).round() / 10.0
}

/// Writes field `ctl`'s value `v` into slice `s`; whether it is one of a slice's.
pub fn set_slice(s: &mut Slice, ctl: Ctl, v: f32) -> bool {
    match ctl {
        Ctl::SliceGain => {
            // Half decibels.
            let db = (unshare(GAIN, v) * 2.0).round() / 2.0;
            s.gain = if db == 0.0 {
                1.0
            } else {
                10f32.powf(db / 20.0)
            };
        }
        Ctl::SlicePitch => s.pitch = unshare([-24.0, 24.0], v).round(),
        Ctl::SliceRepeat => {
            // By hand it is that again, whatever a take made of it.
            s.shape = Default::default();
            s.repeat = REPEATS[crate::params::menu_index(v, REPEATS.len())];
        }
        Ctl::SliceDecay => s.decay = v.max(0.05),
        Ctl::SliceFade => s.fade = [fade_ms(v); 2],
        Ctl::SlicePart => s.part = v.clamp(0.0, 1.0),
        _ => return false,
    }
    true
}

/// What the user did on the panel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RowAction {
    /// The sample's button: open the sample picker for the slot.
    Pick,
    /// Control `ctl` is now `v`; `done`: the gesture ended (a field's release, a toggle's tap, a reset).
    Set { ctl: Ctl, v: f32, done: bool },
    /// Button `ctl` was tapped.
    Tap(Ctl),
}

/// The clip the row edits on `channel`: none unless the channel's main lane is audio and shows (not hidden, `Hide track`,
/// or `show_hidden`: Settings `Show hidden tracks`); then the audio editor's clip for the channel (`editor`), else the
/// main lane's current clip (`DESc`@24).
pub fn current(
    song: &Song,
    channel: usize,
    editor: &audio_editor::State,
    show_hidden: bool,
) -> Option<ClipKey> {
    let main = song.channels.get(channel)?.lanes.first()?;
    if main.kind != LaneKind::Audio || main.hidden && !show_hidden {
        return None;
    }
    editor.current(song, channel).or_else(|| {
        let id = main.file.current_clip_id;
        let key = ClipKey {
            channel,
            lane: 0,
            id,
        };
        main.clips.iter().any(|c| c.id == id).then_some(key)
    })
}

/// The clip `key` names.
pub fn clip_mut(song: &mut Song, key: ClipKey) -> Option<&mut Clip> {
    let lane = song
        .channels
        .get_mut(key.channel)?
        .lanes
        .get_mut(key.lane)?;
    lane.clips.iter_mut().find(|c| c.id == key.id)
}

/// Writes slot control `ctl`'s value `v` into `slot`; the others are the clip's edit, not slot values.
pub fn set(slot: &mut SamplerSlot, ctl: Ctl, v: f32) {
    match ctl {
        Ctl::Level => slot.params[0] = v,
        Ctl::Pan => slot.params[1] = v,
        Ctl::Speed => slot.params[2] = v,
        Ctl::Pitch => slot.file.pitch_semitones = semitones(v).round().into(),
        Ctl::Rev => slot.file.reverse = v >= 0.5,
        Ctl::Sync => slot.file.stretch_mode = u8::from(v >= 0.5),
        _ => {}
    }
}

/// Writes control `ctl`'s value `v` into the slot of `key`'s clip, giving a clip without one the default slot. Returns
/// whether the song changed.
pub fn apply(song: &mut Song, key: ClipKey, ctl: Ctl, v: f32) -> bool {
    let Some(clip) = clip_mut(song, key) else {
        return false;
    };
    let mut slot = clip.file.sample.as_deref().cloned().unwrap_or_default();
    slot.work(|lane| set(lane, ctl, v));
    let changed = clip.file.sample.as_deref() != Some(&slot);
    if changed {
        clip.file.sample = Some(Box::new(slot));
    }
    changed
}

/// `48v − 24` in f32, Pitch's semitone law (Speed's is the engine's [`speed_semitones`]).
fn semitones(v: f32) -> f32 {
    48.0f32.mul_add(v, -24.0)
}

/// `%.1f dB` (dB = 66·v^0.6 − 60), `-inf.` at v = 0.
pub fn level_text(v: f32) -> String {
    if v <= 0.0 {
        return "-inf.".to_owned();
    }
    let db = 66.0f32.mul_add(v.powf(0.6), -60.0);
    Fmt::new(1, " dB").apply(db.into())
}

/// `center` or `%d%% left|right`, as the slot's Pan reads.
pub fn pan_text(v: f32) -> String {
    DRUM_SLOT_PARAMS[1].display_text(v)
}

/// `1.0x` or `%+d st`, trunc(48v − 24) as the engine plays it ([`speed_semitones`]).
pub fn speed_text(v: f32) -> String {
    match speed_semitones(v) {
        0 => "1.0x".to_owned(),
        n => format!("{n:+} st"),
    }
}

/// `%s%d st`, lround(48v − 24): `+` on raised pitches.
pub fn pitch_text(v: f32) -> String {
    let n = semitones(v).round() as i32;
    let sign = if n > 0 { "+" } else { "" };
    format!("{sign}{n} st")
}

/// The name a field shows over its value, and the value as text.
fn name(row: Row, ctl: Ctl) -> &'static str {
    match ctl {
        Ctl::Level => "LEVEL",
        Ctl::Pan => "PAN",
        Ctl::Speed => "SPEED",
        Ctl::Pitch | Ctl::SlicePitch => "PITCH",
        Ctl::Bpm => "CLIP BPM",
        Ctl::Tighten => "TIGHTEN",
        Ctl::Swing => "SWING",
        Ctl::Sens if matches!(row.page, Page::Warp(_)) => "HITS",
        Ctl::Sens => "SENSITIVITY",
        Ctl::CutStep => "EVERY",
        Ctl::SliceGain => "GAIN",
        Ctl::SliceRepeat => "REPEAT",
        Ctl::SliceDecay => "DECAY",
        Ctl::SliceFade => "FADE",
        Ctl::SlicePart => "PART",
        _ => "",
    }
}

fn text(row: Row, ctl: Ctl, v: f32) -> String {
    let percent = |v: f32| format!("{:.0} %", v * 100.0);
    match ctl {
        Ctl::Level => level_text(v),
        Ctl::Pan => pan_text(v),
        Ctl::Speed => speed_text(v),
        Ctl::Pitch => pitch_text(v),
        Ctl::SlicePitch => pitch_text(v),
        Ctl::Bpm => format!("{:.1}", bpm_of(v)),
        Ctl::Sens => match row.page {
            Page::Warp(w) => format!("{} · {}", percent(v), w.hits),
            Page::Slice(s) => format!("{} · {} slices", percent(v), s.count),
            Page::Clip => percent(v),
        },
        Ctl::CutStep => {
            let step = CUT_STEPS[crate::params::menu_index(v, CUT_STEPS.len())].1;
            match row.page {
                Page::Slice(s) => format!("{step} · {} slices", s.count),
                _ => step.to_owned(),
            }
        }
        Ctl::SliceGain => {
            let db = (unshare(GAIN, v) * 2.0).round() / 2.0;
            format!("{db:+.1} dB")
        }
        Ctl::SliceRepeat => format!("x{}", REPEATS[crate::params::menu_index(v, REPEATS.len())]),
        Ctl::SliceFade => format!("{:.0} ms", fade_ms(v)),
        _ => percent(v),
    }
}

/// Where each control of `row` goes in the keys area `keys` (module docs), on whole device pixels.
pub fn layout(row: Row, keys: Rect, m: &Metrics) -> Vec<(Ctl, Rect)> {
    let area = pads_rect(keys, m);
    let w = area.width().min(m.u(MAX_W)) - 2.0 * m.u(MARGIN);
    let (left, gap) = (area.center().x - w / 2.0, m.u(GAP));
    let line = |ctls: Vec<(Ctl, f32)>, top: f32, h: f32| {
        let shares: f32 = ctls.iter().map(|c| c.1).sum();
        let unit = (w - gap * (ctls.len() as f32 - 1.0)) / shares;
        let mut x = left;
        let place = move |(ctl, share): (Ctl, f32)| {
            let from = x;
            x += unit * share + gap;
            let (a, b) = (pos2(from, top), pos2(from + unit * share, top + h));
            let px = |p: eframe::egui::Pos2| pos2(m.round_px(p.x), m.round_px(p.y));
            (ctl, Rect::from_min_max(px(a), px(b)))
        };
        ctls.into_iter().map(place).collect::<Vec<_>>()
    };
    let one = area.height() < m.u(TWO_ROWS);
    let [buttons, fields] = row.rows(one);
    let foot = m.u(MARGIN);
    if one {
        let h = (area.height() - foot / 2.0).clamp(m.u(1.0), m.u(FIELDS_H));
        let all = buttons.into_iter().chain(fields).collect();
        return line(all, area.top(), h);
    }
    let k = ((area.height() - foot - gap) / m.u(BUTTONS_H + FIELDS_H)).min(1.0);
    let (a, b) = (m.u(BUTTONS_H) * k, m.u(FIELDS_H) * k);
    // Spare height goes above and below.
    let top = area.top() + ((area.height() - foot - gap - a - b) / 2.0).max(0.0);
    let mut all = line(buttons, top, a);
    all.extend(line(fields, top + a + gap, b));
    all
}

/// Draws the panel in the keys area `area` ([`layout`]; nothing while the area is 0 tall) in the channel colour `ink`,
/// showing `row`. The tiles are `menuFill`, over the panel's `controlFill`.
pub fn show(ui: &mut Ui, cx: &UiCtx, area: Rect, ink: Color32, row: Row) -> Option<RowAction> {
    if area.height() == 0.0 {
        return None;
    }
    let (m, colors) = (cx.m, &cx.theme.colors);
    let text_color = colors.text.to_color32();
    let mut action = None;
    for (ctl, rect) in layout(row, area, m) {
        let fields = !name(row, ctl).is_empty();
        if fields {
            let mut v = row.get(ctl);
            let (default, steps) = standing(ctl, v);
            let c = Control {
                steps,
                menu: ParamMenu::Unbound,
                ..Control::new(id(ctl), rect, name(row, ctl), ink, default)
            };
            let c = Control {
                bipolar: matches!(ctl, Ctl::Pan | Ctl::Speed | Ctl::Pitch | Ctl::SlicePitch),
                ..c
            };
            let r = widgets::field(ui, cx, &c, &mut v, |v| text(row, ctl, v));
            if r.changed() || r.drag_stopped() {
                let done = !r.dragged();
                action = Some(RowAction::Set { ctl, v, done });
            }
            continue;
        }
        let (label, on, enabled) = row.button(ctl);
        // The one action a page is for stands out.
        let main = matches!(ctl, Ctl::ToClips | Ctl::ToPads) && enabled;
        let b = Button {
            corner: m.u(0.35),
            fill_on: if main { ink } else { text_color },
            fill_off: colors.menu_fill.to_color32(),
            text_on: if main {
                on_ink(ink)
            } else {
                colors.menu_fill.to_color32()
            },
            text_off: Some(text_color.gamma_multiply(if enabled { 1.0 } else { 0.35 })),
            font: if rect.width() < m.u(3.2) {
                FontSize::Pt6
            } else {
                FontSize::Pt8
            },
            disabled: !enabled,
            menu: ParamMenu::Off,
            ..Button::new(id(ctl), rect, label, false, colors)
        };
        let tapped = widgets::button(ui, cx, &b, on || main).clicked();
        match ctl {
            // Two lines: what it is over what it holds. A tap opens the picker, or goes on to the next mode.
            Ctl::Pick => {
                let name = if row.name.is_empty() {
                    "LOAD"
                } else {
                    row.name
                };
                let name = widgets::truncated_text(
                    ui.painter(),
                    name,
                    m.font_id(FontSize::Pt14),
                    rect.width() - m.u(0.4),
                    3,
                );
                widgets::name_and_value(ui, cx, rect, "SAMPLE", &name, text_color);
            }
            Ctl::Mode => {
                if let Page::Warp(w) = row.page {
                    widgets::name_and_value(ui, cx, rect, "MODE", w.mode.name(), text_color);
                }
            }
            _ => {}
        }
        if tapped {
            action = Some(match ctl {
                Ctl::Pick => RowAction::Pick,
                Ctl::Rev | Ctl::Sync => RowAction::Set {
                    ctl,
                    v: if on { 0.0 } else { 1.0 },
                    done: true,
                },
                _ => RowAction::Tap(ctl),
            });
        }
    }
    action
}

/// Field `ctl`'s default and its steps; `v` is its value now.
fn standing(ctl: Ctl, v: f32) -> (f32, Option<usize>) {
    match ctl {
        Ctl::Level => (DRUM_SLOT_PARAMS[0].default, None),
        Ctl::Pan | Ctl::Speed => (0.5, None),
        Ctl::Pitch | Ctl::SlicePitch => (0.5, Some(PITCH_STEPS)),
        Ctl::CutStep => (
            crate::params::menu_value(3, CUT_STEPS.len()),
            Some(CUT_STEPS.len()),
        ),
        Ctl::SliceRepeat => (0.0, Some(REPEATS.len())),
        Ctl::SliceGain => (share(GAIN, 0.0), None),
        Ctl::SliceDecay => (1.0, None),
        Ctl::SliceFade | Ctl::SlicePart => (0.0, None),
        // One slice at its left end, one more for each step.
        Ctl::Sens => (0.0, Some(MOST_SLICES)),
        // As the field shows it: a tempo has no default but its own.
        Ctl::Bpm => (v, None),
        _ => (0.0, None),
    }
}

/// The most slices `HITS` cuts a clip into (owner, 26.12.).
pub const MOST_SLICES: usize = 32;

/// Where `HITS` stands for `count` slices, and how many it asks for at `v`.
pub fn hits_knob(count: usize) -> f32 {
    crate::params::menu_value(count.clamp(1, MOST_SLICES) - 1, MOST_SLICES)
}

pub fn hits_asked(v: f32) -> usize {
    crate::params::menu_index(v, MOST_SLICES) + 1
}

/// The Sensitivity a clip starts at: the hits at least a quarter as strong as the strongest
/// ([`honeydew_audio::slicer::Onsets::clear`]).
pub const DEFAULT_SENS: f32 = 0.5;

/// Black or white, whichever reads on `ink`.
pub(crate) fn on_ink(ink: Color32) -> Color32 {
    let light =
        0.299 * f32::from(ink.r()) + 0.587 * f32::from(ink.g()) + 0.114 * f32::from(ink.b());
    if light > 150.0 {
        Color32::BLACK
    } else {
        Color32::WHITE
    }
}

#[cfg(test)]
mod tests;
