//! The MOD bar (owner, 28.12.): what moves knobs by itself ([`crate::song::mods`]), as a row of sources that stands under
//! the rack. A source held is given to a knob: the next knob turned, of whatever track, takes it, as far as it is turned.
//! Tapped, a source opens its plate: its signal, its knobs and all it moves. MOTION takes no depth but the move itself and
//! goes on with it.

use std::f32::consts::TAU;

use eframe::egui::{
    Align2, Color32, Id, Painter, Pos2, Rect, Response, Sense, Stroke, Ui, layers::ShapeIdx, pos2,
    vec2,
};
use honeydew_audio::device::AudioCommand;
use honeydew_audio::fm_mod::MULTIPLIER_ITEMS;
use honeydew_audio::{fm_tables, fm_tone, mseg, snake, wavetable_osc};

use crate::song::mods::{
    self, BEGINS, BEND, CHANCE, DEPTH, FADE, FROM, MAX_SOURCES, MAX_STEPS, MAX_TARGETS, ModKind,
    ModSource, ModTarget, PER_BEAT, PLAYING, PLAYS, RATE, RATES, RELEASE, SHAPE, SHAPES, SKEW,
    SMOOTH, SNAP, SNAPS, SPEEDS, START, STARTS, SUSTAIN, SWINGS, THROWS, TOUCHES, WAYS, chosen,
    shapes,
};
use crate::song::{AutomationTarget, Channel, PPQ, Rack, Song};
use crate::theme::{Accent, Tint, channel_color};
use crate::ui::popup::{self, PopupItem};
use crate::ui::rack::ParamChange;
use crate::ui::views::AppCtx;
use crate::ui::widgets::{self, Control, ParamMenu, gear, h_slider};
use crate::ui::{UiCtx, anim, block, leaving, mod_window, sheet};

/// The bar's height in U.
pub(crate) const ROW: f32 = 2.3;
/// The least width of a source on it, and how many share it before it is pulled along.
const SLOT_W: f32 = 2.7;
/// The rows of a source's plate, which is as high as a module.
const KEYS_H: f32 = 1.5;
const PAGE_H: f32 = 3.42;
const FOOT_H: f32 = 1.5;
/// How long a tap takes at most, in seconds.
const TAP_S: f64 = 0.35;
/// How far a tapped knob is moved.
const TAPPED: f32 = 0.5;
/// A target's row on a plate.
const TARGET_H: f32 = 1.65;

/// How long the sources take to close a gap, in seconds.
const CLOSE_UP_S: f32 = 0.16;

/// FM's oversampling ([`honeydew_audio::fm_mod::ALIAS_ITEMS`]), as the keys write it.
const ALIAS: [&str; 5] = ["OFF", "2x", "4x", "8x", "16x"];

/// A source: its channel's id and its own.
type Key = (i32, i32);

/// A source given to the knobs.
#[derive(Clone, Copy, Debug)]
struct Armed {
    source: Key,
    /// A finger is on it still.
    held: bool,
    /// A knob took it.
    given: bool,
}

/// A knob that turns while a source is given.
#[derive(Clone, Copy, Debug)]
struct Turning {
    channel: i32,
    target: AutomationTarget,
    depth: f32,
}

/// The move of a knob as a motion takes it.
#[derive(Clone, Debug)]
struct Taking {
    source: Key,
    channel: i32,
    target: AutomationTarget,
    base: f32,
    /// Beats and where the knob was; they go on where the song comes round.
    points: Vec<(f64, f32)>,
    /// How many beats the song has gone back meanwhile.
    round: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Plate {
    /// The kinds to choose from.
    Kinds,
    Source(Key),
    /// All that moves one knob, of the channel with this id.
    Knob(i32, AutomationTarget),
}

/// A list a key of a source's plate opened.
#[derive(Clone, Copy, Debug)]
enum List {
    /// The words of one of its picks.
    Pick(usize),
    /// FM's wave, or its wavetable.
    Wave,
    /// An MSEG's curve ([`shapes`]).
    Curve,
    Count,
    Hears,
    /// The instrument FM bends.
    Into,
}

/// What the app does for a source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Asked {
    /// Its signal becomes automation of what it moves.
    IntoSong(Key),
}

/// See the module.
#[derive(Clone, Debug, Default)]
pub(crate) struct ModBar {
    /// It shows the song's sources, not the track's.
    song: bool,
    armed: Option<Armed>,
    turning: Option<Turning>,
    taking: Option<Taking>,
    /// A knob a finger went down on, with its channel's id and when.
    pressed: Option<(i32, AutomationTarget, f64)>,
    plate: Option<Plate>,
    list: Option<(List, Pos2)>,
    /// A knob of a source or a depth moved, and the hand is still on it.
    dirty: bool,
    /// The engine must be built anew once it is off.
    shaped: bool,
    /// What it holds in an MSEG's window.
    grab: Option<mod_window::Grab>,
    /// The hand draws in it, over its points too.
    draws: bool,
    /// When it last did.
    drew: Option<f64>,
    along: f32,
    pub(crate) asked: Option<Asked>,
    /// The FM source (by its instance) that a wavetable is to be picked for.
    pub(crate) table_for: Option<i32>,
    /// The rack's plate that the last frame drew, a source's or a knob's, and where its top was.
    seen: Option<Plate>,
    top: Option<f32>,
    /// How far the bar has come up with the rack, 0 … 1, and the frame that moved it last.
    risen: f32,
    moved: u64,
}

/// The windows' names for their ways out ([`leaving`]): the bar with all on it, a source's plate and a knob's.
pub(crate) const WINDOW: &str = "mod bar";
const PLATES: [&str; 2] = ["mod source", "mod knob"];

/// Which of [`PLATES`] a plate is: one that is a part of the rack. The new source's sheet has the screen to itself.
fn seat(plate: Plate) -> Option<usize> {
    match plate {
        Plate::Kinds => None,
        Plate::Source(_) => Some(0),
        Plate::Knob(..) => Some(1),
    }
}

/// The id of a plate of the rack: one for every source, so that another one's shows in its place at once.
fn plate_id(plate: Plate) -> Id {
    Id::new(PLATES[seat(plate).unwrap_or(0)])
}

/// What a frame did to a source.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Did {
    #[default]
    Nothing,
    /// The playing engine takes it as it is.
    Live,
    /// It has another shape: the engine is built with it as the hand lets go.
    Shaped,
    /// The engine is built with it.
    Built,
    Deleted,
}

pub(crate) fn color(cx: &UiCtx, kind: ModKind) -> Color32 {
    let colors = &cx.theme.colors;
    match kind {
        ModKind::Lfo => Accent::Lfo.color(colors),
        ModKind::Curve => gear::tint(cx, Tint::Green),
        ModKind::Steps => Accent::Fx.color(colors),
        ModKind::Motion => gear::tint(cx, Tint::Ochre),
        ModKind::Envelope => Accent::Envelope.color(colors),
        ModKind::Follow => gear::mix(gear::tint(cx, Tint::Coral), Color32::WHITE, 0.1),
        // Not the grey of the housing: it has to stand out on it (owner, 29.12.).
        ModKind::Random => gear::mix(gear::tint(cx, Tint::Teal), Color32::WHITE, 0.22),
        ModKind::Touch => gear::tint(cx, Tint::Olive),
        ModKind::Fm => gear::tint(cx, Tint::Rose),
    }
}

pub(super) fn text(
    painter: &Painter,
    cx: &UiCtx,
    r: Rect,
    align: Align2,
    word: &str,
    pt: u8,
    ink: Color32,
) {
    gear::label(painter, cx, r, align, word, pt, ink);
}

pub(super) const MID: Align2 = Align2::CENTER_CENTER;
pub(super) const LEFT: Align2 = Align2::LEFT_CENTER;
pub(super) const RIGHT: Align2 = Align2::RIGHT_CENTER;

fn find(song: &Song, (channel, id): Key) -> Option<(usize, usize)> {
    let c = song.channels.iter().position(|c| c.id == channel)?;
    let k = song.channels[c].file.mods.iter().position(|s| s.id == id)?;
    Some((c, k))
}

fn get(song: &Song, key: Key) -> Option<&ModSource> {
    find(song, key).map(|(c, k)| &song.channels[c].file.mods[k])
}

/// Where a param is and what it is called: `SAMPLER`, `Cutoff`, with the track before it where that is another.
fn place_of(song: &Song, owner: i32, t: &ModTarget) -> Option<(String, String)> {
    let c = song.channels.iter().position(|c| c.id == t.channel)?;
    let label = song.automation_label(c, t.target)?;
    let (param, module) = match label.split_once(" : ") {
        Some((param, module)) => (param.to_owned(), module.to_owned()),
        None => (label, "TRACK".to_owned()),
    };
    let place = match t.channel == owner && owner != 0 {
        true => module,
        false => format!("{} / {module}", song.channels[c].name),
    };
    Some((place.to_uppercase(), param))
}

/// A depth in words.
fn percent(d: f32) -> String {
    match (100.0 * d).round() as i32 {
        0 => "0".to_owned(),
        v => format!("{v:+}"),
    }
}

/// A time knob in words.
fn seconds(secs: f32) -> String {
    match secs < 1.0 {
        true => format!("{:.0} ms", 1000.0 * secs),
        false => format!("{secs:.2} s"),
    }
}

/// The move `points` round the knob's place `base` as a motion: as long as it was, up to the next whole bar of
/// `bar` beats (one or two beats where it was that short), with its first beat where it was in the song.
fn motion(points: &[(f64, f32)], base: f32, bar: f64) -> (f32, Vec<f32>) {
    let (Some(&(from, _)), Some(&(to, _))) = (points.first(), points.last()) else {
        return (4.0, vec![0.5]);
    };
    let long = to - from;
    // The hand is never off right on the beat.
    let most = ((MAX_STEPS - 1) / PER_BEAT) as f64;
    let beats = match long {
        l if l <= 1.2 => 1.0,
        l if l <= 2.2 && bar > 2.0 => 2.0,
        l => (bar * ((l - 0.2) / bar).ceil().max(1.0)).min((most / bar).floor() * bar),
    };
    let n = beats as usize * PER_BEAT;
    let at = |t: f64| {
        let k = points.partition_point(|p| p.0 <= t);
        let (a, b) = (points[k.saturating_sub(1)], points[k.min(points.len() - 1)]);
        match b.0 > a.0 {
            true => a.1 + (b.1 - a.1) * ((t - a.0) / (b.0 - a.0)).clamp(0.0, 1.0) as f32,
            false => a.1,
        }
    };
    let mut steps: Vec<f32> = (0..n)
        .map(|k| {
            let place = k as f64 / PER_BEAT as f64;
            // The time in the move that falls on this place of the loop.
            let t = from + (place - from).rem_euclid(beats);
            (0.5 + 0.5 * (at(t) - base)).clamp(0.0, 1.0)
        })
        .collect();
    steps.push(steps[0]);
    (beats as f32, steps)
}

impl ModBar {
    /// A knob's menu asks what moves it.
    pub(crate) fn ask_knob(&mut self, channel: i32, target: AutomationTarget) {
        self.plate = Some(Plate::Knob(channel, target));
    }

    /// Opens the plate of the source `key`: channel id, and its own.
    pub(crate) fn open(&mut self, key: (i32, i32)) {
        self.plate = Some(Plate::Source(key));
    }

    /// The source whose plate is open.
    pub(crate) fn opened(&self) -> Option<(i32, i32)> {
        match self.plate {
            Some(Plate::Source(key)) => Some(key),
            _ => None,
        }
    }

    #[cfg(test)]
    pub(crate) fn is_open(&self, key: (i32, i32)) -> bool {
        self.plate == Some(Plate::Source(key))
    }

    /// The bar goes: so does what it holds.
    pub(crate) fn hidden(&mut self) {
        (self.armed, self.turning, self.list) = (None, None, None);
        if !matches!(self.plate, Some(Plate::Knob(..))) {
            self.plate = None;
        }
    }

    /// The rack is closed.
    pub(crate) fn closed(&mut self) {
        self.hidden();
        (self.plate, self.seen, self.top, self.risen) = (None, None, None, 0.0);
    }

    /// The bar comes up with the rack, on its law. Returns how much of it is still under the edge, 1 … 0.
    pub(crate) fn rise(&mut self, ctx: &eframe::egui::Context) -> f32 {
        let frame = ctx.cumulative_frame_nr();
        if std::mem::replace(&mut self.moved, frame) != frame && self.risen < 1.0 {
            self.risen += anim::step(ctx, anim::PANEL_KEEP) * (1.0 - self.risen);
            if self.risen > 0.985 {
                self.risen = 1.0;
            }
            ctx.request_repaint();
        }
        1.0 - self.risen
    }

    /// Where a plate begins that covers the rack below it.
    pub(crate) fn top(&self) -> Option<f32> {
        self.top
    }

    /// The back key for the rack: what is open on it goes first. Whether there was something.
    pub(crate) fn back(&mut self) -> bool {
        self.list.take().is_some() || self.plate.take().is_some() || self.armed.take().is_some()
    }

    /// A source is given to the knobs.
    pub(crate) fn armed(&self) -> bool {
        self.armed.is_some()
    }

    /// A source's plate is open: the rack is high enough for a module over it, whose knobs it can take.
    pub(crate) fn open_plate(&self) -> bool {
        matches!(self.plate, Some(Plate::Source(_)))
    }

    /// The source that takes the knob tapped next: the one that is given, or whose plate is open.
    fn waits(&self) -> Option<Key> {
        match (self.armed, self.plate) {
            (Some(a), _) => Some(a.source),
            (None, Some(Plate::Source(key))) => Some(key),
            _ => None,
        }
    }

    /// The hand on the knobs of channel `channel` this frame: `pressed` just now, or it `turned` one. One let go soon and
    /// not turned was tapped, which is enough to give it to the source that waits for one (owner, 29.12.).
    pub(crate) fn touched(
        &mut self,
        ctx: &eframe::egui::Context,
        app: &mut AppCtx,
        channel: i32,
        (pressed, turned): (Option<AutomationTarget>, bool),
    ) {
        let (now, down) = ctx.input(|i| (i.time, i.pointer.any_down() || i.any_touches()));
        if let Some(target) = pressed.filter(|_| self.waits().is_some()) {
            self.pressed = Some((channel, target, now));
        }
        if turned || self.pressed.is_some_and(|p| now - p.2 > TAP_S) {
            self.pressed = None;
        }
        if let Some((channel, target, _)) = self.pressed.filter(|_| !down) {
            self.pressed = None;
            self.tapped(ctx, app, channel, target);
        }
    }

    /// See [`Self::touched`].
    fn tapped(
        &mut self,
        ctx: &eframe::egui::Context,
        app: &mut AppCtx,
        channel: i32,
        target: AutomationTarget,
    ) {
        let Some((c, k)) = self.waits().and_then(|key| find(app.song, key)) else {
            return;
        };
        let source = &mut app.song.channels[c].file.mods[k];
        if matches!(source.kind, ModKind::Motion | ModKind::Fm) {
            return;
        }
        let there = |t: &ModTarget| (t.channel, t.target) == (channel, target);
        let place = source.targets.iter().position(there);
        // In the hand it lets go of a knob that it moves already (owner, 30.12.); a plate that is only open does not.
        if let Some(k) = place.filter(|_| self.armed.is_some()) {
            source.targets.remove(k);
            source_given(&mut self.armed);
            self.armed = self.armed.filter(|a| a.held);
            crate::haptics::toggle(ctx, false);
            return app.song_edited(true);
        }
        if place.is_some() || source.targets.len() >= MAX_TARGETS {
            return crate::haptics::play(ctx, crate::haptics::Kind::Reject);
        }
        source.targets.push(ModTarget {
            channel,
            target,
            depth: TAPPED,
        });
        source_given(&mut self.armed);
        self.armed = self.armed.filter(|a| a.held);
        crate::haptics::toggle(ctx, true);
        app.song_edited(true);
    }

    /// The knobs a hand turned while a source was given (`changes`, whose channel was `before`): they go back to where
    /// they stood, and how far they were turned is what the source moves them by. A motion lets them turn and takes the move.
    pub(crate) fn turned(
        &mut self,
        song: &mut Song,
        channel: usize,
        before: &Rack,
        changes: &mut Vec<ParamChange>,
    ) -> Vec<(i32, AutomationTarget, f32)> {
        let Some(armed) = self.armed else {
            return Vec::new();
        };
        let motion = get(song, armed.source).is_some_and(|s| s.kind == ModKind::Motion);
        let ch = &mut song.channels[channel];
        let mut out = Vec::new();
        for c in changes.iter() {
            let target = AutomationTarget {
                instance_id: c.instance_id,
                param: c.index,
            };
            let base = before.get(c.instance_id).and_then(|m| m.param(c.index));
            let Some(base) = base else { continue };
            if motion {
                let taking = self.taking.get_or_insert_with(|| Taking {
                    source: armed.source,
                    channel: ch.id,
                    target,
                    base,
                    points: Vec::new(),
                    round: 0.0,
                });
                if (taking.channel, taking.target) == (ch.id, target) {
                    taking.points.push((f64::NAN, c.value));
                }
                continue;
            }
            if let Some(v) = ch.param_mut(target) {
                *v = base;
            }
            out.push((ch.id, target, c.value - base));
        }
        if !motion {
            changes.clear();
        }
        out
    }

    /// What [`Self::turned`] found, given to the source; and the end of a move a motion takes.
    pub(crate) fn give(
        &mut self,
        ctx: &eframe::egui::Context,
        app: &mut AppCtx,
        given: Vec<(i32, AutomationTarget, f32)>,
    ) {
        let down = ctx.input(|i| i.pointer.any_down() || i.any_touches());
        self.take(ctx, app, down);
        if !down {
            self.turning = None;
        }
        let Some(armed) = self.armed else { return };
        for (channel, target, by) in given {
            let Some((c, k)) = find(app.song, armed.source) else {
                continue;
            };
            let source = &mut app.song.channels[c].file.mods[k];
            let place =
                (source.targets.iter()).position(|t| (t.channel, t.target) == (channel, target));
            let same = |t: &Turning| (t.channel, t.target) == (channel, target);
            let from = match self.turning.filter(same) {
                Some(t) => t.depth,
                None => {
                    let depth = place.map_or(0.0, |k| source.targets[k].depth);
                    self.turning = Some(Turning {
                        channel,
                        target,
                        depth,
                    });
                    depth
                }
            };
            let depth = (from + by).clamp(-1.0, 1.0);
            let place = match place {
                Some(place) => place,
                None if source.targets.len() < MAX_TARGETS => {
                    source.targets.push(ModTarget {
                        channel,
                        target,
                        depth,
                    });
                    crate::haptics::toggle(ctx, true);
                    app.song_edited(true);
                    source_given(&mut self.armed);
                    continue;
                }
                None => {
                    crate::haptics::play(ctx, crate::haptics::Kind::Reject);
                    continue;
                }
            };
            // Each twentieth of the way is felt, its middle and its ends clearly.
            let was = std::mem::replace(&mut source.targets[place].depth, depth);
            let notch = |d: f32| (20.0 * d).round() as i32;
            if notch(was) != notch(depth) {
                crate::haptics::step(ctx, matches!(notch(depth), -20 | 0 | 20));
            }
            let (id, index) = (source.id, 32 + place as i32);
            self.send(app, c, id, index, 0.5 + 0.5 * depth);
            app.song_edited(false);
            self.dirty = true;
            source_given(&mut self.armed);
        }
        if self.armed.is_some_and(|a| a.given && !a.held) && !down {
            self.armed = None;
        }
    }

    /// A move that a motion takes goes on, or ends as the hand lets go.
    fn take(&mut self, ctx: &eframe::egui::Context, app: &mut AppCtx, down: bool) {
        let Some(taking) = &mut self.taking else {
            return;
        };
        // The song's beat; stopped, the time of the hand.
        let now = match app.snapshot.filter(|_| app.playing) {
            Some(s) => s.transport_tick as f64 / f64::from(PPQ),
            None => ctx.input(|i| i.time) * app.song.tempo_bpm / 60.0,
        };
        let mut now = now + taking.round;
        // The song came round while the knob turned: the move goes on.
        let last = (taking.points.iter().rev()).find(|p| !p.0.is_nan());
        if let Some(&(last, _)) = last
            && now + 0.05 < last
        {
            taking.round += (last - now).round().max(0.0);
            now = (now + (last - now).round()).max(last);
        }
        for p in &mut taking.points {
            if p.0.is_nan() {
                p.0 = now;
            }
        }
        // It holds still: that is part of the move too.
        if down
            && let Some(&(last, v)) = taking.points.last()
            && now > last + 0.1
        {
            taking.points.push((now, v));
        }
        let source = taking.source;
        if down {
            // What the source did to this knob before is not in the way of the new move.
            if let Some((c, k)) = find(app.song, source) {
                let id = app.song.channels[c].file.mods[k].id;
                self.send(app, c, id, DEPTH as i32, 0.0);
            }
            ctx.request_repaint();
            return;
        }
        let Some(mut taking) = self.taking.take() else {
            return;
        };
        if !app.playing
            && let Some(&(first, _)) = taking.points.first()
        {
            // Without the song the move begins with a bar.
            for p in &mut taking.points {
                p.0 -= first;
            }
        }
        let bar = f64::from(app.song.time_sig.bar_beats());
        let (beats, steps) = motion(&taking.points, taking.base, bar);
        let channel = (app.song.channels.iter()).position(|c| c.id == taking.channel);
        let Some(channel) = channel else { return };
        if let Some(v) = app.song.channels[channel].param_mut(taking.target) {
            *v = taking.base;
            self.send_param(app, channel, taking.target, taking.base);
        }
        let Some((c, k)) = find(app.song, source) else {
            return;
        };
        let all = &mut app.song.channels[c].file.mods;
        let own = |s: &ModSource| {
            (s.targets.first())
                .is_none_or(|t| (t.channel, t.target) == (taking.channel, taking.target))
        };
        // Every knob keeps a motion of its own.
        let k = match own(&all[k]) {
            true => k,
            false if all.len() < MAX_SOURCES => {
                let new = ModSource::new(ModKind::Motion, all);
                all.push(new);
                all.len() - 1
            }
            false => return crate::haptics::play(ctx, crate::haptics::Kind::Reject),
        };
        (all[k].beats, all[k].steps, all[k].on) = (beats, steps, true);
        if all[k].targets.is_empty() {
            all[k].targets.push(ModTarget {
                channel: taking.channel,
                target: taking.target,
                depth: 1.0,
            });
        }
        crate::haptics::play(ctx, crate::haptics::Kind::Confirm);
        source_given(&mut self.armed);
        app.song_edited(true);
    }

    fn send(&self, app: &mut AppCtx, channel: usize, id: i32, index: i32, value: f32) {
        let target = AutomationTarget {
            instance_id: mods::instance(id),
            param: index,
        };
        self.send_param(app, channel, target, value);
    }

    fn send_param(&self, app: &mut AppCtx, channel: usize, target: AutomationTarget, value: f32) {
        app.audio.send(AudioCommand::SetParam {
            channel,
            instance_id: target.instance_id,
            index: target.param,
            value: value.clamp(0.0, 1.0),
        });
    }

    /// The bar on its plate, for the rack of `channel`, and the plate a source opened.
    pub(crate) fn show(&mut self, ui: &mut Ui, app: &mut AppCtx, channel: usize) {
        let plate = app.regions.mods;
        if plate.height() <= 0.0 {
            self.hidden();
            let floor = app.regions.area.bottom();
            self.plates(ui, app, (0, 0), floor);
            return self.settle(ui, app);
        }
        let owner = match self.song {
            true => 0,
            false => channel,
        };
        let Some(id) = app.song.channels.get(owner).map(|c| c.id) else {
            return;
        };
        let bar = Id::new("mod bar");
        ui.interact(plate, bar, Sense::click_and_drag());
        // On its way up its foot is still behind what the rack stands on.
        let floor = match app.regions.map.height() > 0.0 {
            true => app.regions.map.top(),
            false => app.regions.transport.top(),
        };
        let seen = plate.with_max_y(plate.bottom().min(floor));
        let from = leaving::mark(ui);
        self.on_bar(ui, app, (owner, id), (plate, seen, bar));
        let whole = app.regions.rack.union(seen);
        leaving::drawn(ui, WINDOW, from, whole, Color32::TRANSPARENT);
        self.settle(ui, app);
    }

    /// The bar, all of which is at `plate` and shows in `seen`, and the plate that is open on it.
    fn on_bar(
        &mut self,
        ui: &mut Ui,
        app: &mut AppCtx,
        (owner, id): (usize, i32),
        (plate, seen, bar): (Rect, Rect, Id),
    ) {
        let cx = app.cx;
        let m = cx.m;
        let painter = ui.painter().with_clip_rect(seen);
        gear::metal(&painter, &cx, plate, (0.08, 0.02));
        gear::joint(&painter, &cx, plate.x_range(), plate.top());
        // Three troughs: whose sources they are, the sources, and a new one.
        let place = plate.shrink(m.u(0.16));
        let gap = m.u(0.12);
        let left = place.with_max_x(place.left() + m.u(1.95));
        let right = place.with_min_x(place.right() - m.u(1.65));
        let row = Rect::from_x_y_ranges(left.right() + gap..=right.left() - gap, place.y_range());
        for t in [left, row, right] {
            gear::glass(&painter, &cx, t, m.u(0.24));
        }
        let row = row.shrink(m.u(0.08));

        // Whose sources: the track's or the song's.
        let light = gear::light(&cx);
        let which = ui.interact(left, bar.with("whose"), Sense::click());
        crate::haptics::pressed(ui.ctx(), &which, crate::haptics::Kind::Button);
        crate::ui::tooltip::tip(ui, left, "Sources of the track or the song", None);
        let cap = left.shrink(m.u(0.1));
        gear::seated(
            &painter,
            &cx,
            cap,
            self.song || which.is_pointer_button_down_on(),
        );
        let (up, low) = left.split_top_bottom_at_fraction(0.5);
        let ink = |t| match self.song {
            true => light.gamma_multiply(t),
            false => gear::engraved(&cx, t),
        };
        text(
            &painter,
            &cx,
            up.with_min_y(up.top() + m.u(0.16)),
            MID,
            "MOD",
            9,
            ink(0.95),
        );
        let word = if self.song { "SONG" } else { "TRACK" };
        text(
            &painter,
            &cx,
            low.with_max_y(low.bottom() - m.u(0.16)),
            MID,
            word,
            7,
            ink(0.6),
        );
        if which.clicked() {
            self.song ^= true;
        }

        let all = app.song.channels[owner].file.mods.clone();
        let add = ui.interact(right, bar.with("add"), Sense::click());
        crate::haptics::pressed(ui.ctx(), &add, crate::haptics::Kind::Button);
        crate::ui::tooltip::tip(ui, right, "New source", None);
        let cap = right.shrink(m.u(0.1));
        gear::seated(&painter, &cx, cap, add.is_pointer_button_down_on());
        let more = gear::engraved(&cx, if all.len() < MAX_SOURCES { 0.9 } else { 0.35 });
        text(&painter, &cx, right, MID, "+", 14, more);
        if add.clicked() {
            match all.len() < MAX_SOURCES {
                true => self.plate = Some(Plate::Kinds),
                false => crate::haptics::play(ui.ctx(), crate::haptics::Kind::Reject),
            }
        }
        if let Some(t) = self.taking.as_ref().filter(|t| !t.points.is_empty()) {
            let bar = f64::from(app.song.time_sig.bar_beats());
            mod_window::recording(&painter, &cx, row, (&t.points, t.base), bar);
            ui.ctx().request_repaint();
            return;
        }
        if all.is_empty() {
            let words = "MOVES KNOBS BY ITSELF:  +";
            text(&painter, &cx, row, MID, words, 8, gear::ink(&cx, 0.45));
        }
        self.sources(ui, app, (row, bar), (owner, id), &all);
        // What was given may be gone, by an undo.
        self.armed = self.armed.filter(|a| find(app.song, a.source).is_some());
        self.plates(ui, app, (owner, id), plate.top());
    }

    /// The hand is off what it turned: one step to undo.
    fn settle(&mut self, ui: &Ui, app: &mut AppCtx) {
        if self.dirty && !ui.input(|i| i.pointer.any_down() || i.any_touches()) {
            self.dirty = false;
            match std::mem::take(&mut self.shaped) {
                true => app.song_edited(true),
                false => app.param_edited(),
            }
        }
    }

    /// The sources in `row`, side by side; more than fit are pulled along.
    fn sources(
        &mut self,
        ui: &mut Ui,
        app: &AppCtx,
        (row, bar): (Rect, Id),
        (owner, id): (usize, i32),
        all: &[ModSource],
    ) {
        if all.is_empty() {
            return;
        }
        let (cx, m) = (app.cx, app.cx.m);
        let w = (row.width() / all.len().max(4) as f32).max(m.u(SLOT_W));
        let max = (w * all.len() as f32 - row.width()).max(0.0);
        self.along = self.along.clamp(0.0, max);
        let painter = ui.painter().with_clip_rect(row.intersect(ui.clip_rect()));
        for (k, source) in all.iter().enumerate() {
            // One that goes lets the others move up softly.
            let place = bar.with(("place", id, source.id));
            let x = row.left()
                + ui.ctx()
                    .animate_value_with_time(place, k as f32 * w, CLOSE_UP_S)
                - self.along;
            let whole = Rect::from_x_y_ranges(x..=x + w, row.y_range());
            let seen = whole.intersect(row);
            if !seen.is_positive() {
                continue;
            }
            let key = (id, source.id);
            let sense = match max > 0.0 {
                true => Sense::click_and_drag(),
                false => Sense::click(),
            };
            let mut r = ui.interact(seen, bar.with(("source", id, source.id)), sense);
            crate::haptics::pressed(ui.ctx(), &r, crate::haptics::Kind::Button);
            if crate::ui::gesture::long_press(ui, &mut r, m) {
                crate::haptics::strong(ui.ctx());
                self.armed = Some(Armed {
                    source: key,
                    held: true,
                    given: false,
                });
                self.plate = None;
            }
            let armed = self.armed.filter(|a| a.source == key);
            if let Some(a) = self.armed.as_mut().filter(|a| a.source == key) {
                a.held = r.is_pointer_button_down_on();
            }
            if r.dragged() && armed.is_none() {
                self.along = (self.along - r.drag_delta().x).clamp(0.0, max);
            }
            if r.clicked() {
                match armed.is_some() {
                    true => self.armed = None,
                    // Tapped again, its plate goes.
                    false => {
                        let open = self.plate == Some(Plate::Source(key));
                        self.plate = (!open).then_some(Plate::Source(key));
                        (self.list, self.grab) = (None, None);
                    }
                }
            }
            let slot = whole.shrink(m.u(0.04));
            let ink = color(&cx, source.kind);
            let on = armed.is_some() || self.plate == Some(Plate::Source(key));
            let down = r.is_pointer_button_down_on();
            gear::seated(&painter, &cx, slot, on || down);
            let word = slot
                .with_max_y(slot.top() + m.u(0.66))
                .shrink2(vec2(m.u(0.16), 0.0));
            let t = if source.on { 0.9 } else { 0.4 };
            let write = match on {
                true => ink,
                false => gear::engraved(&cx, t),
            };
            match armed.is_some() {
                true => text(&painter, &cx, word, MID, "TURN A KNOB", 7, write),
                false => {
                    text(&painter, &cx, word, LEFT, source.kind.name(), 7, write);
                    let n = source.targets.len().to_string();
                    if source.kind != ModKind::Fm {
                        text(&painter, &cx, word, RIGHT, &n, 7, write.gamma_multiply(0.7));
                    }
                }
            }
            let pic = slot.with_min_y(word.bottom()).shrink(m.u(0.1));
            gear::glass(&painter, &cx, pic, m.u(0.1));
            let pic = pic.shrink2(vec2(m.u(0.1), m.u(0.12)));
            let now = shown(app, owner, source.id);
            let heard = heard(source.id, owner);
            if source.kind == ModKind::Follow {
                mod_window::hears(ui.ctx(), heard, now);
            }
            let bpm = app.song.tempo_bpm;
            mod_window::small(&painter, &cx, pic, (source, bpm), ink, (now, heard));
            if let Some(now) = now {
                follow(ui, heard.with("small"), now);
            }
        }
        if max > 0.0 {
            // Where it goes on: a breath of shade that comes with the way that is left (owner, 29.12.: it popped up).
            let reach = m.u(0.5);
            for (edge, reach, left) in [
                (row.left(), reach, self.along),
                (row.right(), -reach, max - self.along),
            ] {
                let share = 0.45 * (left / m.u(0.8)).clamp(0.0, 1.0);
                gear::fade_by(&painter, &cx, edge, (reach, share), row.y_range());
            }
        }
    }

    /// The plate that is open, on the bar.
    fn plates(&mut self, ui: &mut Ui, app: &mut AppCtx, (owner, id): (usize, i32), bottom: f32) {
        let (ctx, cx) = (ui.ctx().clone(), app.cx);
        let m = cx.m;
        self.top = None;
        // One that closed or gave way to the other kind shows once more, for its way down.
        let now = self.plate.and_then(seat);
        if let Some(was) = self.seen.take().filter(|w| seat(*w) != now) {
            let from = leaving::mark(ui);
            self.stands(ui, app, was, bottom);
            self.going(ui, was, (from, bottom), true);
        }
        let floor = ctx.content_rect().with_max_y(bottom);
        for name in PLATES {
            leaving::go(ui, name, floor, false);
        }
        let head = |title, word, color| sheet::Head { title, word, color };
        let close = match self.plate {
            None => return,
            Some(plate) if seat(plate).is_some() => {
                let from = leaving::mark(ui);
                let close = self.stands(ui, app, plate, bottom);
                self.going(ui, plate, (from, bottom), close);
                if !close && self.plate.is_some() {
                    self.top = ctx.data(|d| d.get_temp(sheet::top_id(plate_id(plate))));
                    self.seen = Some(plate);
                }
                close
            }
            Some(_) => {
                let mut picked = None;
                let mut kept = false;
                let head = head("NEW SOURCE", "what moves a knob", None);
                let h = m.u(11.6);
                let close = sheet::plate(
                    &ctx,
                    Id::new("mod kinds"),
                    &cx,
                    (head, bottom),
                    h,
                    |ui, room| {
                        picked = kinds(ui, &cx, room, id != 0);
                        picked.is_some()
                    },
                );
                if let Some(kind) = picked {
                    let all = &mut app.song.channels[owner].file.mods;
                    let source = ModSource::new(kind, all);
                    let key = (id, source.id);
                    all.push(source);
                    app.song_edited(true);
                    // At once in the hand: the next knob turned takes it. FM goes to an osc, not to a knob.
                    match kind {
                        ModKind::Fm => self.plate = Some(Plate::Source(key)),
                        _ => self.arm(key),
                    }
                    kept = kind == ModKind::Fm;
                    self.along = f32::INFINITY;
                    crate::haptics::play(&ctx, crate::haptics::Kind::Confirm);
                }
                close && !kept
            }
        };
        if close {
            (self.plate, self.list, self.grab) = (None, None, None);
            self.draws = false;
        }
    }

    /// The plate of `plate` was drawn since `from`; the rack takes its picture, and it `closes`.
    fn going(&self, ui: &Ui, plate: Plate, (from, bottom): (ShapeIdx, f32), closes: bool) {
        let ctx = ui.ctx();
        let top = ctx.data(|d| d.get_temp::<f32>(sheet::top_id(plate_id(plate))));
        let (Some(n), Some(top)) = (seat(plate), top) else {
            return;
        };
        let rect = ctx.content_rect().with_min_y(top).with_max_y(bottom);
        leaving::drawn(ui, PLATES[n], from, rect, Color32::TRANSPARENT);
        leaving::closes(ctx, PLATES[n], closes);
    }

    /// Draws a plate that is a part of the rack. Whether it closes.
    fn stands(&mut self, ui: &mut Ui, app: &mut AppCtx, plate: Plate, bottom: f32) -> bool {
        let (ctx, cx) = (ui.ctx().clone(), app.cx);
        let m = cx.m;
        let head = |title, word, color| sheet::Head { title, word, color };
        match plate {
            Plate::Kinds => true,
            Plate::Source(key) => {
                let Some((c, k)) = find(app.song, key) else {
                    return true;
                };
                let ch = &app.song.channels[c];
                let name = if key.0 == 0 {
                    "SONG".to_owned()
                } else {
                    ch.name.clone()
                };
                let hue = channel_color(ch.hue, cx.theme).to_color32();
                let was = ch.file.mods[k].clone();
                let head = head(was.kind.name(), &name, Some(hue));
                let mut now = was.clone();
                let mut did = Did::Nothing;
                // As high as a module (owner, 29.12.).
                let h = m.u(crate::panels::BLOCK - sheet::HEAD - sheet::EDGE);
                let id = plate_id(plate);
                let close = sheet::beside(&ctx, ui, id, &cx, (head, bottom), h, |ui, room| {
                    did = self.source(ui, app, (c, key), &mut now, room);
                    did == Did::Deleted || self.armed.is_some_and(|a| a.source == key)
                });
                // Stairs keep to the grid, however long the curve is now (owner, 2.1.).
                if matches!(did, Did::Live | Did::Built)
                    && now.cells() != was.cells()
                    && now.nodes == was.nodes
                    && shapes::are_stairs(&now.nodes)
                {
                    now.nodes = shapes::stairs(now.cells());
                    did = if did == Did::Live { Did::Shaped } else { did };
                }
                self.keep(&ctx, app, (c, k), &was, now, did);
                close
            }
            Plate::Knob(channel, target) => self.knob(ui, app, (channel, target), bottom),
        }
    }

    /// What a plate did to a source goes into the song, and to the engine.
    fn keep(
        &mut self,
        ctx: &eframe::egui::Context,
        app: &mut AppCtx,
        (c, k): (usize, usize),
        was: &ModSource,
        now: ModSource,
        did: Did,
    ) {
        match did {
            Did::Nothing => {}
            Did::Deleted => {
                app.song.channels[c].file.mods.remove(k);
                app.song_edited(true);
            }
            Did::Built => {
                app.song.channels[c].file.mods[k] = now;
                app.song_edited(true);
            }
            Did::Shaped => {
                app.song.channels[c].file.mods[k] = now;
                app.song_edited(false);
                (self.dirty, self.shaped) = (true, true);
                ctx.request_repaint();
            }
            Did::Live => {
                let id = now.id;
                let each = |at: i32, a: &[f32], b: &[f32]| -> Vec<(i32, f32)> {
                    (a.iter().zip(b).enumerate())
                        .filter(|(_, (a, b))| a != b)
                        .map(|(q, (_, b))| (at + q as i32, *b))
                        .collect()
                };
                let deep = |s: &ModSource| -> Vec<f32> {
                    s.targets.iter().map(|t| 0.5 + 0.5 * t.depth).collect()
                };
                let mut out = each(0, &was.params, &now.params);
                out.extend(each(32, &deep(was), &deep(&now)));
                out.extend(each(64, &was.steps, &now.steps));
                // The engine has the points only as long as there are as many.
                if !self.shaped {
                    let nodes = |s: &ModSource| s.nodes.concat();
                    out.extend(each(
                        crate::audio_engine::MOD_NODES,
                        &nodes(was),
                        &nodes(&now),
                    ));
                }
                for (index, v) in out {
                    self.send(app, c, id, index, v);
                }
                app.song.channels[c].file.mods[k] = now;
                app.song_edited(false);
                self.dirty = true;
                ctx.request_repaint();
            }
        }
    }

    /// The plate of a source: its signal, its keys, its knobs, what it moves and what is done with it.
    fn source(
        &mut self,
        ui: &mut Ui,
        app: &AppCtx,
        (c, key): (usize, Key),
        s: &mut ModSource,
        room: Rect,
    ) -> Did {
        let cx = &app.cx;
        let m = cx.m;
        let (ink, id) = (color(cx, s.kind), Id::new(("mod", key)));
        let mut did = Did::Nothing;
        let mut top = room.top();
        let mut strip = |h: f32, gap: f32| {
            let r = Rect::from_x_y_ranges(room.x_range(), top..=top + m.u(h));
            top = r.bottom() + m.u(gap);
            r
        };
        let window = strip(
            room.height() / m.u(1.0) - KEYS_H - PAGE_H - FOOT_H - 0.3,
            0.12,
        );
        let page = id.with("page");
        let mut second = ui.data(|d| d.get_temp::<bool>(page)).unwrap_or(false);
        did = did.max(self.window(ui, app, (c, id), s, (window, second), ink));

        let hears = s
            .hears
            .and_then(|h| app.song.channels.iter().find(|c| c.id == h));
        let hears = hears.map_or("ITSELF".to_owned(), |c| c.name.to_uppercase());
        let count = s.steps.len().to_string();
        let long = format!("{} BEATS", s.beats);
        let list = |name, value| block::Key {
            list: true,
            ..block::Key::of(name, value)
        };
        let pick = |at: usize, words: &[&'static str]| {
            words[usize::from(s.picks[at]).min(words.len() - 1)]
        };
        let into = crate::audio_engine::fm_carrier(&app.song.channels[c], s);
        let into = into.and_then(|id| app.song.channels[c].rack.get(id));
        let into = into.map_or("NOTHING", |m| crate::ui::rack::module_name(m.type_id));
        let into = into.to_uppercase();
        let ways = list("POLARITY", pick(SWINGS, &WAYS));
        let starts = list("TRIGGER", pick(STARTS, &START));
        let on = block::Key {
            weight: 0.7,
            ..block::Key::lit("ON", s.on)
        };
        let table = match (s.tabled(), &s.table) {
            (false, _) => pick(SHAPE, &fm_tone::WAVES).to_owned(),
            (true, Some(own)) => own.name.to_uppercase(),
            (true, None) => fm_tables::name(s.ours.into()).to_uppercase(),
        };
        let shape = match self.draws {
            true => "DRAW",
            false => shapes::name(&s.nodes).unwrap_or("OWN"),
        };
        use List::{Count, Hears, Into, Pick, Wave};
        let (keys, lists): (Vec<block::Key>, Vec<List>) = match s.kind {
            ModKind::Lfo => (
                vec![list("SHAPE", pick(SHAPE, &SHAPES)), ways, starts],
                vec![Pick(SHAPE), Pick(SWINGS), Pick(STARTS)],
            ),
            ModKind::Curve => (
                vec![
                    list("LOOP", pick(PLAYS, &["ALL", "PART", "OFF"])),
                    list("SNAP", pick(SNAP, &SNAPS.map(|s| s.0))),
                    ways,
                    starts,
                    list("SHAPE", shape),
                ],
                vec![
                    Pick(PLAYS),
                    Pick(SNAP),
                    Pick(SWINGS),
                    Pick(STARTS),
                    List::Curve,
                ],
            ),
            ModKind::Random => (
                vec![list("MODE", pick(PLAYS, &THROWS)), ways, starts],
                vec![Pick(PLAYS), Pick(SWINGS), Pick(STARTS)],
            ),
            ModKind::Fm => (
                vec![
                    list("WAVE", &table),
                    list("INTO", &into),
                    list("MULTIPLIER", pick(PLAYS, &MULTIPLIER_ITEMS)),
                    list("ANTI-ALIAS", pick(SNAP, &ALIAS)),
                ],
                vec![Wave, Into, Pick(PLAYS), Pick(SNAP)],
            ),
            ModKind::Steps => (
                vec![list("STEPS", &count), ways, starts],
                vec![Count, Pick(SWINGS), Pick(STARTS)],
            ),
            ModKind::Motion => (
                vec![
                    starts,
                    block::Key {
                        disabled: true,
                        ..block::Key::of("LENGTH", &long)
                    },
                    block::Key::new("TURN AGAIN"),
                ],
                vec![Pick(STARTS)],
            ),
            ModKind::Envelope => (
                vec![ways, list("TRIGGER", pick(STARTS, &BEGINS))],
                vec![Pick(SWINGS), Pick(STARTS)],
            ),
            ModKind::Follow => (vec![list("INPUT", &hears), ways], vec![Hears, Pick(SWINGS)]),
            ModKind::Touch => (
                vec![list("SOURCE", pick(FROM, &TOUCHES)), ways],
                vec![Pick(FROM), Pick(SWINGS)],
            ),
        };
        let last = keys.len();
        let keys: Vec<_> = keys.into_iter().chain([on]).collect();
        let row = strip(KEYS_H, 0.08);
        if let Some((k, at)) = block::keys(ui, cx, (id.with("keys"), row), &keys, ink) {
            match lists.get(k) {
                Some(&l) => self.list = Some((l, at)),
                None if k == last => {
                    s.on ^= true;
                    did = Did::Built;
                }
                None => self.arm(key),
            }
        }
        did = did.max(self.lists(ui, app, c, s));

        // Its knobs, or what it moves; FM's second four.
        let rows = strip(PAGE_H, 0.1);
        let fm = s.kind == ModKind::Fm;
        did = did.max(match second {
            true if fm => knobs(ui, cx, (id.with("more"), rows), s, (ink, true)),
            true => targets(ui, app, (id, rows), s, ink),
            false => knobs(ui, cx, (id, rows), s, (ink, false)),
        });
        let foot = room.with_min_y(room.bottom() - m.u(FOOT_H));
        let count = s.targets.len();
        let moves = match count {
            0 => "NO TARGET".to_owned(),
            1 => "1 TARGET".to_owned(),
            n => format!("{n} TARGETS"),
        };

        let song = matches!(
            s.kind,
            ModKind::Lfo | ModKind::Curve | ModKind::Steps | ModKind::Motion | ModKind::Random
        ) && s.picks[STARTS] == 0
            && (s.kind != ModKind::Random || s.picks[PLAYS] != 2)
            && !s.targets.is_empty();
        let first = if fm { "TONE" } else { "KNOBS" };
        let mut keys = vec![
            block::Key::lit(first, !second),
            block::Key {
                weight: 1.6,
                ..block::Key::lit(if fm { "OVER TIME" } else { &moves }, second)
            },
        ];
        if !fm {
            keys.push(block::Key {
                disabled: !song,
                weight: 1.2,
                ..block::Key::new("TO AUTOMATION")
            });
        }
        keys.push(block::Key::new("DELETE"));
        let last = keys.len() - 1;
        match block::keys(ui, cx, (id.with("foot"), foot), &keys, ink) {
            Some((k, _)) if k < 2 => {
                second = k == 1;
                ui.data_mut(|d| d.insert_temp(page, second));
            }
            Some((k, _)) if k == last => did = Did::Deleted,
            Some(_) => {
                self.asked = Some(Asked::IntoSong(key));
                self.plate = None;
            }
            None => {}
        }
        did
    }

    fn arm(&mut self, source: Key) {
        self.armed = Some(Armed {
            source,
            held: false,
            given: false,
        });
    }

    /// The signal, large. An MSEG is drawn in it and steps are pulled up and down.
    fn window(
        &mut self,
        ui: &mut Ui,
        app: &AppCtx,
        (c, id): (usize, Id),
        s: &mut ModSource,
        (window, over_time): (Rect, bool),
        ink: Color32,
    ) -> Did {
        let cx = &app.cx;
        gear::glass(ui.painter(), cx, window, cx.m.u(0.24));
        let mut did = Did::Nothing;
        if s.kind == ModKind::Steps {
            let field = mod_window::field(cx, window);
            let r = ui.interact(window, id.with("draw"), Sense::click_and_drag());
            let hand = (r.interact_pointer_pos()).filter(|_| r.is_pointer_button_down_on());
            let memory = id.with("drawn");
            match hand {
                Some(p) => {
                    let to = (
                        ((p.x - field.left()) / field.width()).clamp(0.0, 1.0),
                        ((field.bottom() - p.y) / field.height()).clamp(0.0, 1.0),
                    );
                    let from = ui.data(|d| d.get_temp::<(f32, f32)>(memory)).unwrap_or(to);
                    ui.data_mut(|d| d.insert_temp(memory, to));
                    let still = from == to && !ui.input(|i| i.pointer.any_pressed());
                    if !still && stroke(s, from, to) {
                        did = Did::Live;
                        crate::haptics::fine(ui.ctx());
                    }
                }
                None => ui.data_mut(|d| {
                    d.remove::<(f32, f32)>(memory);
                }),
            }
        }
        let now = shown(app, c, s.id);
        let bpm = app.song.tempo_bpm;
        if s.kind == ModKind::Envelope || (s.kind == ModKind::Fm && over_time) {
            let place = now.and_then(|n| n.place);
            return mod_window::over_time(ui, cx, (id, window), s, ink, place);
        }
        if s.kind == ModKind::Fm {
            mod_window::fm(ui, cx, window, s, ink);
            return did;
        }
        let bar = app.song.time_sig.bar_beats() as f32;
        let feed = (now, heard(s.id, c));
        mod_window::large(ui, cx, window, (s, bpm, bar), ink, feed);
        if s.kind == ModKind::Curve {
            let hand = (&mut self.grab, self.draws);
            did = mod_window::mseg(ui, cx, (id, window), s, ink, hand);
            // Left alone for a while, a drawing shows its points and can be taken hold of (owner, 31.12.).
            let now = ui.input(|i| i.time);
            if !self.draws {
                self.drew = None;
            } else if self.grab.is_some() {
                self.drew = Some(now);
            } else if let Some(drew) = self.drew {
                let left = drew + DRAWN_FOR - now;
                match left > 0.0 {
                    true => {
                        (ui.ctx()).request_repaint_after(std::time::Duration::from_secs_f64(left))
                    }
                    false => {
                        (self.draws, self.drew) = (false, None);
                        mod_window::fewer(s);
                        did = Did::Shaped;
                    }
                }
            }
        }
        did
    }

    /// The list a key opened, and what is picked from it.
    fn lists(&mut self, ui: &Ui, app: &AppCtx, c: usize, s: &mut ModSource) -> Did {
        let Some((list, at)) = self.list else {
            return Did::Nothing;
        };
        let mut items: Vec<PopupItem<usize>> = Vec::new();
        let mut add = |id: usize, word: String, current: bool| {
            let row = items.len();
            items.push(PopupItem {
                current,
                ..PopupItem::new(id, 0, row, word)
            });
        };
        let carriers = crate::audio_engine::fm_carriers(&app.song.channels[c]);
        let into = crate::audio_engine::fm_carrier(&app.song.channels[c], s);
        const COUNTS: [usize; 7] = [2, 4, 6, 8, 12, 16, 32];
        match list {
            List::Pick(k) => {
                let snaps = SNAPS.map(|s| s.0);
                let words: &[&str] = match (k, s.kind) {
                    (STARTS, ModKind::Envelope) => &BEGINS,
                    (PLAYS, ModKind::Fm) => &MULTIPLIER_ITEMS,
                    (SNAP, ModKind::Fm) => &ALIAS,
                    (SHAPE, _) => &SHAPES,
                    (SWINGS, _) => &WAYS,
                    (STARTS, _) if s.can_freerun() => &START,
                    (STARTS, _) => &START[..2],
                    (PLAYS, ModKind::Random) => &THROWS,
                    (PLAYS, _) => &PLAYING,
                    (SNAP, _) => &snaps,
                    _ => &TOUCHES,
                };
                for (q, w) in words.iter().enumerate() {
                    add(q, (*w).to_owned(), usize::from(s.picks[k]) == q);
                }
            }
            List::Wave => {
                // Ours, the one it has from a file, and the way to another. What a song from before has beside them (a
                // plain wave, an older table) stays until another is picked.
                for item in fm_tables::OFFERED {
                    let on = s.tabled() && s.table.is_none() && usize::from(s.ours) == item;
                    let name = fm_tables::name(item).to_owned();
                    add(fm_tone::TABLE + item, name, on);
                }
                if let Some(own) = &s.table {
                    add(OWN_TABLE, own.name.clone(), s.tabled());
                }
                add(FROM_FILE, "From a file...".to_owned(), false);
            }
            List::Curve => {
                add(DRAW, "Draw".to_owned(), self.draws);
                for (q, word) in ["Random", "Mirror", "Upside down", "Shift"]
                    .iter()
                    .enumerate()
                {
                    add(CHANGES + q, (*word).to_owned(), false);
                }
                let now = shapes::name(&s.nodes).filter(|_| !self.draws);
                for (q, word) in shapes::NAMES.iter().enumerate() {
                    add(q, (*word).to_owned(), now == Some(word));
                }
            }
            List::Count => {
                for n in COUNTS {
                    add(n, n.to_string(), s.steps.len() == n);
                }
            }
            List::Into => {
                for id in &carriers {
                    let module = app.song.channels[c].rack.get(*id);
                    let name = module.map_or("", |m| crate::ui::rack::module_name(m.type_id));
                    add(*id as usize, name.to_owned(), into == Some(*id));
                }
            }
            List::Hears => {
                add(usize::MAX, "ITSELF".to_owned(), s.hears.is_none());
                for (q, c) in app.song.channels.iter().enumerate() {
                    add(q, c.name.clone(), s.hears == Some(c.id));
                }
            }
        }
        let (ctx, id) = (ui.ctx(), Id::new("mod list"));
        let out = popup::show(ctx, id, at, ctx.content_rect(), &items, &app.cx);
        if out.close {
            self.list = None;
        }
        let Some(picked) = out.selected else {
            return Did::Nothing;
        };
        self.list = None;
        match list {
            List::Pick(k) => s.picks[k] = picked as u8,
            List::Wave if picked == FROM_FILE => {
                self.table_for = Some(mods::instance(s.id));
                return Did::Nothing;
            }
            List::Wave => {
                s.picks[SHAPE] = fm_tone::TABLE as u8;
                if picked != OWN_TABLE {
                    (s.ours, s.table) = ((picked - fm_tone::TABLE) as u8, None);
                }
            }
            List::Curve if picked == DRAW => {
                self.draws ^= true;
                if self.draws {
                    return Did::Nothing;
                }
                mod_window::fewer(s);
                return Did::Shaped;
            }
            List::Curve => {
                self.draws = false;
                s.pointed();
                let cells = s.cells();
                s.nodes = match picked.checked_sub(CHANGES) {
                    None if shapes::NAMES[picked] == "STAIRS" => shapes::stairs(cells),
                    None => shapes::ready(picked),
                    Some(0) => {
                        // Never the same twice: the clock's last bits.
                        let seed = ui
                            .input(|i| i.time)
                            .to_bits()
                            .wrapping_mul(0x9e37_79b9_7f4a_7c15);
                        shapes::thrown(seed, cells)
                    }
                    Some(1) => shapes::mirrored(&s.nodes),
                    Some(2) => shapes::turned(&s.nodes),
                    Some(_) => shapes::shifted(&s.nodes, 1.0 / cells.max(8) as f32),
                };
            }
            List::Count => {
                // A longer row goes on with what is there.
                let old = s.steps.clone();
                s.steps = (0..picked).map(|k| old[k % old.len().max(1)]).collect();
            }
            List::Into => s.into = i32::try_from(picked).ok(),
            List::Hears => s.hears = app.song.channels.get(picked).map(|c| c.id),
        }
        Did::Built
    }

    /// The plate over one knob: every source of its track and of the song that moves it, by how far, and the others to
    /// add. Whether it closes.
    fn knob(
        &mut self,
        ui: &mut Ui,
        app: &mut AppCtx,
        (channel, target): (i32, AutomationTarget),
        bottom: f32,
    ) -> bool {
        let ctx = &ui.ctx().clone();
        let cx = app.cx;
        let m = cx.m;
        let owners = [channel, 0];
        let owners = &owners[usize::from(channel == 0)..];
        let all: Vec<(usize, usize, i32, ModSource)> = (app.song.channels.iter().enumerate())
            .filter(|(_, c)| {
                owners.contains(&c.id)
                    || (c.file.mods.iter()).any(|s| s.depth_on(channel, target).is_some())
            })
            .flat_map(|(q, c)| {
                (c.file.mods.iter().enumerate()).map(move |(k, s)| (q, k, c.id, s.clone()))
            })
            .collect();
        let (on, off): (Vec<_>, Vec<_>) =
            (all.into_iter()).partition(|(.., s)| s.depth_on(channel, target).is_some());
        let at = ModTarget {
            channel,
            target,
            depth: 0.0,
        };
        let Some((place, name)) = place_of(app.song, channel, &at) else {
            return true;
        };
        let title = name.to_uppercase();
        let head = sheet::Head {
            title: &title,
            word: &place,
            color: None,
        };
        let built = built_in(app.song, channel, target);
        let (built_on, built_off): (Vec<_>, Vec<_>) = built.into_iter().partition(|b| b.on);
        let count = (on.len() + built_on.len()).min(ROWS);
        let mut other: Option<(&BuiltIn, Did, f32)> = None;
        let rows = count.max(1) as f32;
        let h = m.u(rows * (TARGET_H + 0.08) + 0.2 + 1.6 + 0.1);
        let mut deep: Option<(usize, usize, ModSource, Did)> = None;
        let id = plate_id(Plate::Knob(channel, target));
        let close = sheet::beside(ctx, ui, id, &cx, (head, bottom), h, |ui, room| {
            let foot = room
                .with_min_y(room.bottom() - m.u(1.7))
                .with_max_y(room.bottom() - m.u(0.1));
            if count == 0 {
                let r = room.with_max_y(foot.top() - m.u(0.12));
                gear::glass(ui.painter(), &cx, r, m.u(0.2));
                let words = "NO MODULATOR ON IT YET";
                text(ui.painter(), &cx, r, MID, words, 8, gear::ink(&cx, 0.5));
            }
            let place = |row: usize| {
                let y = room.top() + m.u(row as f32 * (TARGET_H + 0.08));
                Rect::from_x_y_ranges(room.x_range(), y..=y + m.u(TARGET_H))
            };
            for (row, b) in (on.len()..count).zip(&built_on) {
                let mut d = b.depth;
                let words = ("IN THE RACK", b.name.as_str());
                let id = id.with(("built in", b.module, b.slot));
                let ink = Accent::Lfo.color(&cx.theme.colors);
                let did = target_row(ui, &cx, (id, place(row)), words, &mut d, ink);
                if did != Did::Nothing {
                    other = Some((b, did, d));
                }
            }
            for (row, (c, k, owner, s)) in on.iter().take(ROWS).enumerate() {
                let r = place(row);
                let whose = if *owner == 0 { "SONG" } else { "TRACK" };
                let mut d = s.depth_on(channel, target).unwrap_or(0.0);
                let ink = color(&cx, s.kind);
                let words = (whose, s.kind.name());
                let out = target_row(ui, &cx, (id.with((owner, s.id)), r), words, &mut d, ink);
                if out != Did::Nothing {
                    let mut now = s.clone();
                    match out {
                        Did::Deleted => now
                            .targets
                            .retain(|t| (t.channel, t.target) != (channel, target)),
                        _ => {
                            for t in &mut now.targets {
                                if (t.channel, t.target) == (channel, target) {
                                    t.depth = d;
                                }
                            }
                        }
                    }
                    let did = if out == Did::Deleted { Did::Built } else { out };
                    deep = Some((*c, *k, now, did));
                }
            }
            let free: Vec<_> = (off.iter())
                .filter(|(.., s)| {
                    s.targets.len() < MAX_TARGETS
                        && !matches!(s.kind, ModKind::Motion | ModKind::Fm)
                })
                .take(5)
                .collect();
            let more = &built_off[..built_off.len().min(6 - free.len())];
            let words: Vec<String> = (free.iter())
                .map(|(.., s)| format!("+ {}", s.kind.name()))
                .chain(more.iter().map(|b| format!("+ {}", b.name)))
                .collect();
            let keys: Vec<_> = words.iter().map(|w| block::Key::new(w)).collect();
            if keys.is_empty() {
                let words = "NEW ONES COME FROM THE MOD BAR";
                text(
                    ui.painter(),
                    &cx,
                    foot,
                    MID,
                    words,
                    8,
                    gear::engraved(&cx, 0.6),
                );
            } else if let Some((k, _)) =
                block::keys(ui, &cx, (id.with("add"), foot), &keys, gear::light(&cx))
            {
                match free.get(k) {
                    Some((c, k, _, s)) => {
                        let mut now = s.clone();
                        now.targets.push(ModTarget { depth: 0.5, ..at });
                        deep = Some((*c, *k, now, Did::Built));
                    }
                    None => other = Some((&more[k - free.len()], Did::Built, 0.0)),
                }
            }
            false
        });
        if let Some((c, k, now, did)) = deep {
            let was = app.song.channels[c].file.mods[k].clone();
            self.keep(ctx, app, (c, k), &was, now, did);
        }
        if let Some((b, did, depth)) = other {
            let ch = &mut app.song.channels[b.channel];
            if did == Did::Live {
                let v = 0.5 + 0.5 * depth;
                if let Some(m) = ch.rack.get_mut(b.module) {
                    m.params[b.amount] = v;
                }
                let target = AutomationTarget {
                    instance_id: b.module,
                    param: b.amount as i32,
                };
                self.send_param(app, b.channel, target, v);
                app.song_edited(false);
                self.dirty = true;
            } else {
                let to = (did == Did::Built).then_some((channel, target));
                crate::ui::rack::retarget(&mut ch.file.modulations, b.module, b.slot, to);
                if let Some(m) = ch.rack.get_mut(b.module).filter(|_| to.is_some()) {
                    crate::ui::rack::waken_custom(m, b.slot);
                    if m.type_id == mseg::MSEG {
                        // Its page may be off.
                        m.params[mseg::page_base(usize::from(b.slot))] = 1.0;
                    }
                }
                app.song_edited(true);
            }
        }
        close
    }
}

/// Rows on a knob's plate at most.
const ROWS: usize = 6;

/// An output of a Snake or an MSEG in a rack: what moved knobs before the MOD bar, and still does.
#[derive(Debug)]
struct BuiltIn {
    channel: usize,
    module: i32,
    slot: u8,
    /// Its Amount among the module's params.
    amount: usize,
    depth: f32,
    name: String,
    /// It moves the knob.
    on: bool,
}

/// The outputs of the modules that move `target` of the track `channel`, and the free ones of that track.
fn built_in(song: &Song, channel: i32, target: AutomationTarget) -> Vec<BuiltIn> {
    let mut out = Vec::new();
    for (c, ch) in song.channels.iter().enumerate() {
        for m in &ch.rack.modules {
            let snake = m.type_id == snake::SNAKE;
            let slots = match snake {
                true => snake::TARGETS,
                false if m.type_id == mseg::MSEG => mseg::PAGES,
                false => continue,
            };
            for slot in 0..slots {
                let to = (ch.file.modulations.iter())
                    .find(|x| (x.modulator, usize::from(x.slot)) == (m.instance_id, slot));
                let on = to.is_some_and(|x| (x.channel, x.target) == (channel, target));
                // A module does not move itself.
                let free = to.is_none() && ch.id == channel && target.instance_id != m.instance_id;
                if !on && !free {
                    continue;
                }
                let amount = match snake {
                    true => snake::AMOUNTS[slot],
                    false => mseg::page_base(slot) + mseg::AMOUNT,
                };
                let Some(&v) = m.params.get(amount) else {
                    continue;
                };
                let name = crate::ui::rack::module_name(m.type_id).to_uppercase();
                out.push(BuiltIn {
                    channel: c,
                    module: m.instance_id,
                    slot: slot as u8,
                    amount,
                    depth: 2.0 * v - 1.0,
                    name: format!("{name} {}", slot + 1),
                    on,
                });
            }
        }
    }
    out
}

/// What source `id` of the track at `c` puts out now.
fn shown(app: &AppCtx, c: usize, id: i32) -> Option<mod_window::Now> {
    let key = (c, mods::instance(id));
    let of = |index: i32| {
        (app.snapshot.iter().flat_map(|s| &s.modulated))
            .find(|m| (m.key.channel, m.key.instance_id) == key && m.index == index)
            .map(|m| m.value)
            .filter(|v| v.is_finite())
    };
    let signal = of(0)?;
    Some(mod_window::Now {
        signal,
        place: of(1),
    })
}

/// The next frame, if what a source puts out has moved.
pub(super) fn follow(ui: &Ui, id: Id, now: mod_window::Now) {
    crate::ui::anim::follows(ui.ctx(), id, now.signal);
    crate::ui::anim::follows(ui.ctx(), id.with("place"), now.place.unwrap_or(0.0));
}

/// Where what FOLLOW hears is kept.
fn heard(id: i32, c: usize) -> Id {
    Id::new(("mod heard", c, id))
}

fn source_given(armed: &mut Option<Armed>) {
    if let Some(a) = armed {
        a.given = true;
    }
}

/// A hand's way from `from` to `to` (0 … 1 both ways) in a row of steps; whether that changed it.
fn stroke(s: &mut ModSource, from: (f32, f32), to: (f32, f32)) -> bool {
    let before = s.steps.clone();
    let n = s.steps.len();
    if n < 2 {
        return false;
    }
    let (a, b) = if from.0 <= to.0 {
        (from, to)
    } else {
        (to, from)
    };
    let height = |x: f32| match b.0 - a.0 > 1e-4 {
        true => a.1 + (b.1 - a.1) * ((x - a.0) / (b.0 - a.0)).clamp(0.0, 1.0),
        false => to.1,
    };
    let at = |x: f32| ((x * n as f32) as usize).min(n - 1);
    for k in at(a.0)..=at(b.0) {
        let v = match k == at(to.0) {
            true => to.1,
            false => height((k as f32 + 0.5) / n as f32),
        };
        // Whole twentieths: two steps are easily made alike.
        s.steps[k] = (v * 20.0).round() / 20.0;
    }
    s.steps != before
}

/// The knobs of a source; `more`: those of FM's second row.
fn knobs(
    ui: &mut Ui,
    cx: &UiCtx,
    (id, row): (Id, Rect),
    s: &mut ModSource,
    (ink, more): (Color32, bool),
) -> Did {
    use crate::audio_engine::mod_time as time;
    let free = s.freerun();
    let rate = |v: f32| match free {
        true => match mods::hertz(v) {
            hz if hz < 10.0 => format!("{hz:.2} Hz"),
            hz => format!("{hz:.1} Hz"),
        },
        false => chosen(&RATES, v).0.to_owned(),
    };
    let rates = (!free).then_some(RATES.len());
    let speed = |v: f32| chosen(&SPEEDS, v).0.to_owned();
    let hundred = |v: f32| format!("{:.0}", 100.0 * v);
    let skew = |v: f32| percent(2.0 * v - 1.0);
    let fade = |v: f32| match v {
        0.0 => "OFF".to_owned(),
        v => seconds(4.0 * v * v),
    };
    let attack = |v: f32| seconds(time(v, 0.001, 3.0));
    let decay = |v: f32| seconds(time(v, 0.005, 5.0));
    let up = |v: f32| seconds(time(v, 0.001, 0.3));
    let down = |v: f32| seconds(time(v, 0.02, 2.0));
    let gain = |v: f32| format!("{:+.0} dB", 36.0 * v - 12.0);
    let opens = |v: f32| match v < 0.01 {
        true => "ALWAYS".to_owned(),
        false => format!("{:.0} dB", 60.0 * v - 60.0),
    };
    let ratio = |v: f32| chosen(&fm_tone::RATIOS, v).0.to_owned();
    let cents = |v: f32| format!("{} ct", percent(fm_tone::cents(v) / 100.0));
    let quick = |v: f32| seconds(5000.0_f32.powf(v) / 1000.0);
    let or_none = |secs: f32| match secs > 0.0 {
        true => seconds(secs),
        false => "OFF".to_owned(),
    };
    let holds = |v: f32| or_none(wavetable_osc::hold_seconds(v));
    let hold = |v: f32| or_none(mods::stage_secs(1, v));
    let new = ModSource::new(s.kind, &[]);
    type Text<'a> = &'a dyn Fn(f32) -> String;
    let rated: (&str, usize, Text, Option<usize>) = ("RATE", RATE, &rate, rates);
    let depth: (&str, usize, Text, Option<usize>) = ("DEPTH", DEPTH, &hundred, None);
    let smooth: (&str, usize, Text, Option<usize>) = ("SMOOTH", SMOOTH, &hundred, None);
    let all: Vec<(&str, usize, Text, Option<usize>)> = match s.kind {
        ModKind::Lfo => vec![
            rated,
            depth,
            ("SKEW", SKEW, &skew, None),
            smooth,
            ("FADE IN", FADE, &fade, None),
        ],
        ModKind::Curve => vec![
            ("LENGTH", RATE, &rate, rates),
            depth,
            smooth,
            ("FADE IN", FADE, &fade, None),
        ],
        ModKind::Steps => vec![rated, depth, smooth, ("FADE IN", FADE, &fade, None)],
        ModKind::Random => vec![
            rated,
            depth,
            ("SKEW", BEND, &skew, None),
            smooth,
            ("CHANCE", CHANCE, &hundred, None),
        ],
        ModKind::Fm if more => vec![
            ("VELOCITY", mods::FM_VELOCITY, &hundred, None),
            ("KEY TRACK", mods::FM_KEY, &hundred, None),
            ("ATTACK", mods::FM_ATTACK, &quick, None),
            ("HOLD", mods::FM_HOLD, &holds, None),
            ("DECAY", mods::FM_DECAY, &quick, None),
            ("SUSTAIN", mods::FM_SUSTAIN, &hundred, None),
        ],
        ModKind::Fm => vec![
            ("AMOUNT", mods::FM_AMOUNT, &hundred, None),
            ("RATIO", mods::FM_RATIO, &ratio, Some(fm_tone::RATIOS.len())),
            ("FINE", mods::FM_FINE, &cents, None),
            ("FEEDBACK", mods::FM_FEEDBACK, &hundred, None),
            ("BITE", mods::FM_BITE, &hundred, None),
            ("POSITION", mods::FM_POSITION, &hundred, None),
        ],
        ModKind::Motion => vec![("SPEED", RATE, &speed, Some(SPEEDS.len())), depth, smooth],
        ModKind::Envelope => vec![
            ("ATTACK", RATE, &attack, None),
            ("HOLD", mods::HOLD, &hold, None),
            ("DECAY", SKEW, &decay, None),
            ("SUSTAIN", SUSTAIN, &hundred, None),
            ("RELEASE", RELEASE, &decay, None),
            depth,
        ],
        ModKind::Follow => vec![
            ("GAIN", RATE, &gain, None),
            ("THRESHOLD", BEND, &opens, None),
            ("ATTACK", SKEW, &up, None),
            ("RELEASE", RELEASE, &down, None),
            depth,
        ],
        ModKind::Touch => vec![("VALUE", RATE, &hundred, None), depth, smooth],
    };
    // Where a wave of the table stands by itself.
    let marks = match (&s.table, s.tabled() && s.kind == ModKind::Fm) {
        (_, false) => Vec::new(),
        (Some(own), _) => widgets::table_marks(own.frames(), None),
        (None, _) => {
            let item = usize::from(s.ours);
            let shapes = (item == fm_tables::BASIC).then_some(BASIC_SHAPES);
            widgets::table_marks(fm_tables::table(item).frames(), shapes)
        }
    };
    let list: Vec<block::Knob> = (all.iter())
        .map(|&(name, at, text, steps)| block::Knob {
            name,
            value: s.params[at],
            default: new.params[at],
            text,
            steps,
            marks: if name == "POSITION" { &marks } else { &[] },
            // A plain wave has one place only.
            off: (name == "VALUE" && s.picks[FROM] != 0) || (name == "POSITION" && !s.tabled()),
        })
        .collect();
    let out = block::knobs(ui, cx, (id.with("knobs"), row), &list, ink, false);
    match out.to {
        Some((k, v)) => {
            s.params[all[k].1] = v;
            Did::Live
        }
        None => Did::Nothing,
    }
}

/// How many waves `Basic Shapes` goes through, one a quarter of its way.
pub(crate) const BASIC_SHAPES: usize = 5;
/// What [`List::Wave`] gives beside [`fm_tone::TABLE`] with a table's number.
const OWN_TABLE: usize = 1000;
const FROM_FILE: usize = 1001;
/// How long DRAW stays on after the last stroke (s).
const DRAWN_FOR: f64 = 1.5;
/// What [`List::Curve`] gives beside a ready curve's number.
const DRAW: usize = 1000;
const CHANGES: usize = 1001;

/// All a source moves, a row each; more than fit are pulled along.
fn targets(
    ui: &mut Ui,
    app: &AppCtx,
    (id, rows): (Id, Rect),
    s: &mut ModSource,
    ink: Color32,
) -> Did {
    let (cx, m) = (&app.cx, app.cx.m);
    let owner = (app.song.channels.iter())
        .find(|c| {
            c.file
                .mods
                .iter()
                .any(|o| o.id == s.id && o.kind == s.kind && o.targets == s.targets)
        })
        .map_or(0, |c| c.id);
    if s.targets.is_empty() {
        gear::glass(ui.painter(), cx, rows, m.u(0.2));
        let words = "TAP A KNOB IN THE RACK: IT MOVES IT";
        text(ui.painter(), cx, rows, MID, words, 8, gear::ink(cx, 0.5));
        return Did::Nothing;
    }
    let mut did = Did::Nothing;
    let step = m.u(TARGET_H + 0.08);
    let builder = eframe::egui::UiBuilder::new().max_rect(rows);
    let mut child = ui.new_child(builder);
    let mut gone = None;
    eframe::egui::ScrollArea::vertical()
        .id_salt(id.with("goes"))
        .auto_shrink([false; 2])
        .scroll_bar_visibility(eframe::egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .show(&mut child, |ui| {
            let size = vec2(rows.width(), step * s.targets.len() as f32);
            let (whole, _) = ui.allocate_exact_size(size, Sense::hover());
            for (k, t) in s.targets.iter_mut().enumerate() {
                let y = whole.top() + k as f32 * step;
                let r = Rect::from_x_y_ranges(rows.x_range(), y..=y + m.u(TARGET_H));
                let (place, name) = place_of(app.song, owner, t)
                    .unwrap_or_else(|| ("GONE".to_owned(), "-".to_owned()));
                let id = id.with(("goes", t.channel, t.target.instance_id, t.target.param));
                match target_row(ui, cx, (id, r), (&place, &name), &mut t.depth, ink) {
                    Did::Deleted => gone = Some(k),
                    out => did = did.max(out),
                }
            }
        });
    if let Some(k) = gone {
        s.targets.remove(k);
        did = Did::Built;
    }
    did
}

/// One thing a source moves: where it is, how far, and the red key that lets it go ([`Did::Deleted`]).
fn target_row(
    ui: &mut Ui,
    cx: &UiCtx,
    (id, r): (Id, Rect),
    (place, name): (&str, &str),
    depth: &mut f32,
    ink: Color32,
) -> Did {
    let m = cx.m;
    let painter = ui.painter().clone();
    let (left, right) = r.split_left_right_at_x(r.left() + 0.44 * r.width());
    let window = left.shrink2(vec2(0.0, m.u(0.06)));
    gear::glass(&painter, cx, window, m.u(0.2));
    let lamp = Rect::from_min_max(
        window.min + vec2(m.u(0.2), m.u(0.32)),
        pos2(window.left() + m.u(0.3), window.bottom() - m.u(0.32)),
    );
    painter.rect_filled(lamp, m.u(0.05), ink);
    let words = window
        .with_min_x(lamp.right() + m.u(0.26))
        .shrink2(vec2(0.0, 0.12 * r.height()));
    let (up, low) = words.split_top_bottom_at_fraction(0.42);
    let inside = painter.with_clip_rect(window.shrink(m.u(0.1)).intersect(ui.clip_rect()));
    text(&inside, cx, up, LEFT, place, 7, gear::ink(cx, 0.55));
    text(&inside, cx, low, LEFT, name, 9, gear::ink(cx, 1.0));
    let shut = right.with_min_x(right.right() - m.u(1.5));
    let seat = Rect::from_center_size(shut.center(), vec2(m.u(1.24), m.u(1.24)));
    let off: Response = ui.interact(shut, id.with("off"), Sense::click());
    crate::haptics::pressed(ui.ctx(), &off, crate::haptics::Kind::Button);
    gear::glass(&painter, cx, seat, m.u(0.22));
    let down = off.is_pointer_button_down_on();
    gear::seated(&painter, cx, seat.shrink(m.u(0.06)), down);
    let (d, red) = (m.u(0.17), Stroke::new(1.5 * m.t(), sheet::DANGER));
    let c = seat.center();
    painter.line_segment([c - vec2(d, d), c + vec2(d, d)], red);
    painter.line_segment([c + vec2(-d, d), c + vec2(d, -d)], red);
    let control = Control {
        gear: true,
        bipolar: true,
        menu: ParamMenu::Unbound,
        label_color: Some(gear::engraved(cx, 0.8)),
        ..Control::new(
            id.with("depth"),
            Rect::from_x_y_ranges(right.left() + m.u(0.1)..=shut.left(), right.y_range()),
            "DEPTH",
            ink,
            0.5,
        )
    };
    let mut v = 0.5 + 0.5 * *depth;
    let moved = h_slider(ui, cx, &control, &mut v, |v| percent(2.0 * v - 1.0));
    if off.clicked() {
        return Did::Deleted;
    }
    match moved.changed() {
        true => {
            *depth = 2.0 * v - 1.0;
            Did::Live
        }
        false => Did::Nothing,
    }
}

/// The kinds of source to choose from; the one tapped.
fn kinds(ui: &mut Ui, cx: &UiCtx, room: Rect, track: bool) -> Option<ModKind> {
    const WHAT: [&str; 9] = [
        "swings",
        "you draw it",
        "a value a step",
        "your own turning",
        "on every note",
        "hears a track",
        "never the same",
        "keys and a knob",
        "bends an osc",
    ];
    let m = cx.m;
    let painter = ui.painter().clone();
    let place = room.with_max_y(room.bottom() - m.u(0.15));
    gear::glass(&painter, cx, place, m.u(0.24));
    let inner = place.shrink(m.u(0.08));
    let size = vec2(inner.width() / 3.0, inner.height() / 3.0);
    let mut picked = None;
    for (k, kind) in ModKind::ALL.into_iter().enumerate() {
        let min = inner.min + vec2(size.x * (k % 3) as f32, size.y * (k / 3) as f32);
        let slot = Rect::from_min_size(min, size).shrink(m.u(0.05));
        let r = ui.interact(slot, Id::new(("mod kind", k)), Sense::click());
        crate::haptics::pressed(ui.ctx(), &r, crate::haptics::Kind::Button);
        gear::seated(&painter, cx, slot, r.is_pointer_button_down_on());
        let low_h = m.u(1.55);
        let pic = slot.with_max_y(slot.bottom() - low_h).shrink(m.u(0.12));
        gear::glass(&painter, cx, pic, m.u(0.12));
        let mut like = ModSource::new(kind, &[]);
        if kind == ModKind::Motion {
            like.steps = (0..=48)
                .map(|q| {
                    let x = q as f32 / 48.0;
                    0.5 + 0.38 * (TAU * x).sin() * (1.0 - 0.6 * x) + 0.05 * (31.0 * x).sin()
                })
                .collect();
        }
        if kind == ModKind::Touch {
            like.picks[FROM] = 1;
        }
        // The song has no osc of its own.
        let can = track || kind != ModKind::Fm;
        like.on = can;
        let pic = pic.shrink(m.u(0.2));
        let rest = (None, Id::NULL);
        mod_window::small(&painter, cx, pic, (&like, 120.0), color(cx, kind), rest);
        let low = slot
            .with_min_y(slot.bottom() - low_h)
            .shrink2(vec2(0.0, m.u(0.1)));
        let (a, b) = low.split_top_bottom_at_fraction(0.52);
        text(
            &painter,
            cx,
            a,
            MID,
            kind.name(),
            9,
            gear::engraved(cx, if can { 0.95 } else { 0.4 }),
        );
        let what = if can { WHAT[k] } else { "on a track" };
        text(&painter, cx, b, MID, what, 7, gear::engraved(cx, 0.6));
        if r.clicked() && can {
            picked = Some(kind);
        }
    }
    picked
}

/// The automation of `source` for a target whose knob stands at `base`, from song beat `from` on: beats from there and
/// values, and how many beats; at `bpm`, for what SMOOTH rounds.
pub(crate) fn written(
    source: &ModSource,
    depth: f32,
    base: f32,
    (from, bpm): (f64, f64),
) -> (f64, Vec<(f64, f32)>) {
    let cycle = source.cycle();
    // Whole bars, one cycle at least.
    let beats = (cycle / 4.0 - 1e-6).ceil().max(1.0) * 4.0;
    let n = (beats * PER_BEAT as f64) as usize;
    let secs = (cycle * 60.0 / bpm) as f32;
    let all = source.trace((from / cycle + 1e-9, beats / cycle), secs, n);
    let all: Vec<f32> = (all.into_iter())
        .map(|v| (base + depth * source.params[DEPTH] * source.swing(v)).clamp(0.0, 1.0))
        .collect();
    // A point on a straight way says nothing.
    let mut out = vec![(0.0, all[0])];
    let mut from = 0;
    for k in 2..=n {
        let way = (all[k] - all[from]) / (k - from) as f32;
        let off = |j: usize| (all[from] + way * (j - from) as f32 - all[j]).abs() > 4e-3;
        if (from + 1..k).any(off) {
            from = k - 1;
            out.push((from as f64 / PER_BEAT as f64, all[from]));
        }
    }
    if n - from > 1 {
        out.push(((n - 1) as f64 / PER_BEAT as f64, all[n - 1]));
    }
    (beats, out)
}

/// The colours of the rings on the knobs of channel `channel` that sources move: target, how far, the kind, both ways.
pub(crate) fn rings(song: &Song, channel: i32) -> Vec<(AutomationTarget, f32, ModKind, bool)> {
    (song.channels.iter())
        .flat_map(|c: &Channel| &c.file.mods)
        .filter(|s| s.on)
        .flat_map(|s| {
            (s.targets.iter().filter(|t| t.channel == channel)).map(move |t| {
                let both = s.picks[SWINGS] == 0 || s.kind == ModKind::Motion;
                let way = if s.picks[SWINGS] == 2 { -1.0 } else { 1.0 };
                let d = t.depth * s.params[DEPTH];
                (t.target, if both { d.abs() } else { way * d }, s.kind, both)
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_move_fills_whole_beats_from_where_it_was() {
        // From beat 5 to beat 7.9, up by a half: a loop of four beats that begins on beat 1 of it.
        let points: Vec<_> = (0..=29)
            .map(|k| (5.0 + 0.1 * f64::from(k), 0.3 + 0.5 * k as f32 / 29.0))
            .collect();
        let (beats, steps) = motion(&points, 0.3, 4.0);
        assert_eq!((beats, steps.len()), (4.0, 65));
        assert!((steps[16] - 0.5).abs() < 0.01, "where it began");
        assert!((steps[62] - 0.75).abs() < 0.02, "where it ended");
        assert!(
            (steps[2] - 0.75).abs() < 0.01,
            "it waits there for the loop"
        );
    }

    #[test]
    fn a_hand_draws_steps() {
        let mut s = ModSource::new(ModKind::Steps, &[]);
        assert!(stroke(&mut s, (0.0, 0.5), (0.99, 0.5)));
        assert!(s.steps.iter().all(|&v| v == 0.5));
    }

    #[test]
    fn an_lfo_is_written_as_automation() {
        let s = ModSource::new(ModKind::Lfo, &[]);
        let (beats, points) = written(&s, 0.25, 0.5, (8.0, 120.0));
        assert_eq!(beats, 4.0);
        assert!(points.iter().all(|p| (0.24..=0.76).contains(&p.1)));
        assert!(points.iter().any(|p| p.1 > 0.74) && points.iter().any(|p| p.1 < 0.26));
    }
}
