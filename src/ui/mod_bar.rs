//! The MOD bar (owner, 28.12.): what moves knobs by itself ([`crate::song::mods`]), as a row of sources that stands under
//! the rack. A source held is given to a knob: the next knob turned, of whatever track, takes it, as far as it is turned.
//! Tapped, a source opens its plate: its signal, its knobs and all it moves. MOTION takes no depth but the move itself and
//! goes on with it.

use std::f32::consts::TAU;

use eframe::egui::{
    Align2, Color32, Id, Painter, Pos2, Rect, Response, Sense, Stroke, Ui, pos2, vec2,
};
use honeydew_audio::device::AudioCommand;

use crate::song::mods::{
    self, DEPTH, FADE, FROM, MAX_SOURCES, MAX_TARGETS, ModKind, ModSource, ModTarget, PER_BEAT,
    RATE, RATES, RELEASE, SHAPE, SHAPES, SKEW, SMOOTH, SPEEDS, START, STARTS, SUSTAIN, SWINGS,
    TOUCHES, WAYS, chosen,
};
use crate::song::{AutomationTarget, Channel, PPQ, Rack, Song};
use crate::theme::{Accent, Tint, channel_color};
use crate::ui::popup::{self, PopupItem};
use crate::ui::rack::ParamChange;
use crate::ui::views::AppCtx;
use crate::ui::widgets::{Control, ParamMenu, gear, h_slider};
use crate::ui::{UiCtx, block, sheet};

/// The bar's height in U.
pub(crate) const ROW: f32 = 2.3;
/// The least width of a source on it, and how many share it before it is pulled along.
const SLOT_W: f32 = 2.7;
/// A target's row on a plate.
const TARGET_H: f32 = 1.65;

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
    /// Beats and where the knob was.
    points: Vec<(f64, f32)>,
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
    Count,
    Hears,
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
    plate: Option<Plate>,
    list: Option<(List, Pos2)>,
    /// A knob of a source or a depth moved, and the hand is still on it.
    dirty: bool,
    along: f32,
    pub(crate) asked: Option<Asked>,
}

/// What a frame did to a source.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
enum Did {
    #[default]
    Nothing,
    /// The playing engine takes it as it is.
    Live,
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
        ModKind::Random => gear::tint(cx, Tint::Steel),
        ModKind::Touch => gear::tint(cx, Tint::Olive),
    }
}

/// How many cycles a picture shows.
fn cycles(kind: ModKind) -> f32 {
    if kind == ModKind::Lfo { 2.0 } else { 1.0 }
}

/// The signal of `source` over `r`: fine bars with a lit line on them, as every curve of the app.
fn draw(painter: &Painter, cx: &UiCtx, r: Rect, source: &ModSource, ink: Color32, width: f32) {
    let m = cx.m;
    let floor = match source.picks[SWINGS] {
        0 => 0.5,
        _ => 0.0,
    };
    let form = |x: f32| source.at((x * cycles(source.kind)).min(cycles(source.kind) - 1e-4));
    let y = |v: f32| r.bottom() - v.clamp(0.0, 1.0) * r.height();
    let step = m.u(gear::WAVE_STEP);
    let n = ((r.width() / step) as usize).max(1);
    for q in 0..n {
        let x = (q as f32 + 0.5) / n as f32;
        let (a, b) = (y(form(x)), y(floor));
        let c = r.left() + x * r.width();
        let bar = Rect::from_x_y_ranges(c - 0.3 * step..=c + 0.3 * step, a.min(b)..=a.max(b));
        painter.rect_filled(bar, 0.0, ink.gamma_multiply(0.3));
    }
    let points = (r.width() / (0.5 * m.t()).max(0.5)).clamp(48.0, 400.0) as usize;
    let line = (0..=points).map(|q| q as f32 / points as f32);
    let line = line.map(|x| pos2(r.left() + x * r.width(), y(form(x))));
    painter.add(gear::wire(line.collect(), width * m.t(), ink));
}

fn text(painter: &Painter, cx: &UiCtx, r: Rect, align: Align2, word: &str, pt: u8, ink: Color32) {
    gear::label(painter, cx, r, align, word, pt, ink);
}

const MID: Align2 = Align2::CENTER_CENTER;
const LEFT: Align2 = Align2::LEFT_CENTER;
const RIGHT: Align2 = Align2::RIGHT_CENTER;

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

/// The move `points` round the knob's place `base` as a motion: so long that it fills whole beats, with its first beat
/// where it was in the song.
fn motion(points: &[(f64, f32)], base: f32) -> (f32, Vec<f32>) {
    let (Some(&(from, _)), Some(&(to, _))) = (points.first(), points.last()) else {
        return (4.0, vec![0.5]);
    };
    let long = to - from;
    let beats = [1.0, 2.0, 4.0, 8.0, 16.0, 32.0];
    let beats = (beats.into_iter())
        .find(|b| long <= b + 0.2)
        .unwrap_or(32.0_f64);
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
        self.plate = None;
    }

    /// A source is given to the knobs.
    pub(crate) fn armed(&self) -> bool {
        self.armed.is_some()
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
                    crate::haptics::strong(ctx);
                    app.song_edited(true);
                    source_given(&mut self.armed);
                    continue;
                }
                None => {
                    crate::haptics::play(ctx, crate::haptics::Kind::Reject);
                    continue;
                }
            };
            source.targets[place].depth = depth;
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
        for p in &mut taking.points {
            if p.0.is_nan() {
                p.0 = now;
            }
        }
        if let Some(&(last, v)) = taking.points.last() {
            // The song came round while the knob turned: what is before counts no more.
            if now + 0.05 < last {
                taking.points = vec![(now, v)];
            }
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
        let (beats, steps) = motion(&taking.points, taking.base);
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
        let cx = app.cx;
        let m = cx.m;
        let owner = match self.song {
            true => 0,
            false => channel,
        };
        let Some(id) = app.song.channels.get(owner).map(|c| c.id) else {
            return;
        };
        let bar = Id::new("mod bar");
        ui.interact(plate, bar, Sense::click_and_drag());
        let painter = ui.painter().with_clip_rect(plate);
        gear::metal(&painter, &cx, plate, (0.08, 0.02));
        gear::joint(&painter, &cx, plate.x_range(), plate.top());
        let place = plate.shrink2(vec2(m.u(0.16), m.u(0.16)));
        gear::glass(&painter, &cx, place, m.u(0.24));
        let inner = place.shrink(m.u(0.08));
        let (left, rest) = inner.split_left_right_at_x(inner.left() + m.u(1.9));
        let (row, right) = rest.split_left_right_at_x(rest.right() - m.u(1.6));

        // Whose sources: the track's or the song's.
        let light = gear::light(&cx);
        let which = ui.interact(left, bar.with("whose"), Sense::click());
        crate::haptics::pressed(ui.ctx(), &which, crate::haptics::Kind::Key);
        crate::ui::tooltip::tip(ui, left, "Sources of the track or the song", None);
        gear::key_face(ui, &cx, &which, left.shrink(m.u(0.04)), (self.song, light));
        let (up, low) = left.split_top_bottom_at_fraction(0.5);
        let ink = |t| gear::key_ink(&cx, self.song.then_some(light), t);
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
        crate::haptics::pressed(ui.ctx(), &add, crate::haptics::Kind::Key);
        crate::ui::tooltip::tip(ui, right, "New source", None);
        gear::key_face(ui, &cx, &add, right.shrink(m.u(0.04)), (false, light));
        let more = gear::ink(&cx, if all.len() < MAX_SOURCES { 0.85 } else { 0.3 });
        text(&painter, &cx, right, MID, "+", 14, more);
        if add.clicked() {
            match all.len() < MAX_SOURCES {
                true => self.plate = Some(Plate::Kinds),
                false => crate::haptics::play(ui.ctx(), crate::haptics::Kind::Reject),
            }
        }
        if all.is_empty() {
            let words = "MOVES KNOBS BY ITSELF:  +";
            text(&painter, &cx, row, MID, words, 8, gear::ink(&cx, 0.45));
        }
        self.sources(ui, app, (row, bar), (owner, id), &all);
        // What was given may be gone, by an undo.
        self.armed = self.armed.filter(|a| find(app.song, a.source).is_some());
        self.plates(ui, app, (owner, id), plate.top());
        self.settle(ui, app);
    }

    /// The hand is off what it turned: one step to undo.
    fn settle(&mut self, ui: &Ui, app: &mut AppCtx) {
        if self.dirty && !ui.input(|i| i.pointer.any_down() || i.any_touches()) {
            self.dirty = false;
            app.param_edited();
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
        let shown = |id: i32, index: i32| {
            let key = |k: &honeydew_audio::device::ModuleKey| {
                (k.channel, k.instance_id) == (owner, mods::instance(id))
            };
            (app.snapshot.iter().flat_map(|s| &s.modulated))
                .find(|m| key(&m.key) && m.index == index)
                .map(|m| m.value)
                .filter(|v| v.is_finite())
        };
        for (k, source) in all.iter().enumerate() {
            let x = row.left() + k as f32 * w - self.along;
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
            crate::haptics::pressed(ui.ctx(), &r, crate::haptics::Kind::Key);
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
                    false => self.plate = Some(Plate::Source(key)),
                }
            }
            let slot = whole.shrink(m.u(0.04));
            let ink = color(&cx, source.kind);
            let on = armed.is_some() || self.plate == Some(Plate::Source(key));
            let down = r.is_pointer_button_down_on();
            gear::key_cap(&painter, &cx, slot, on.then_some(ink), down);
            let word = slot
                .with_max_y(slot.top() + m.u(0.66))
                .shrink2(vec2(m.u(0.16), 0.0));
            let t = if source.on { 0.9 } else { 0.4 };
            let write = gear::key_ink(&cx, on.then_some(ink), t);
            match armed.is_some() {
                true => text(&painter, &cx, word, MID, "TURN A KNOB", 7, write),
                false => {
                    text(&painter, &cx, word, LEFT, source.kind.name(), 7, write);
                    let n = source.targets.len().to_string();
                    let write = gear::key_ink(&cx, on.then_some(ink), 0.55);
                    text(&painter, &cx, word, RIGHT, &n, 7, write);
                }
            }
            let pic = slot.with_min_y(word.bottom()).shrink(m.u(0.1));
            gear::glass(&painter, &cx, pic, m.u(0.1));
            let pic = pic.shrink2(vec2(m.u(0.1), m.u(0.12)));
            let ink = if source.on {
                ink
            } else {
                ink.gamma_multiply(0.35)
            };
            draw(&painter, &cx, pic, source, ink, 1.0);
            if let Some(v) = shown(source.id, 0) {
                let x = shown(source.id, 1).map_or(1.0, |p| p / cycles(source.kind));
                let at = pos2(
                    pic.left() + x * pic.width(),
                    pic.bottom() - v * pic.height(),
                );
                painter.circle_filled(at, m.u(0.1), gear::mix(ink, Color32::WHITE, 0.6));
                ui.ctx().request_repaint();
            }
        }
        if max > 0.0 {
            // Where it goes on.
            let reach = m.u(0.7);
            if self.along > 1.0 {
                gear::fade(&painter, &cx, row.left(), reach, row.y_range());
            }
            if self.along < max - 1.0 {
                gear::fade(&painter, &cx, row.right(), -reach, row.y_range());
            }
        }
    }

    /// The plate that is open, on the bar.
    fn plates(&mut self, ui: &Ui, app: &mut AppCtx, (owner, id): (usize, i32), bottom: f32) {
        let (ctx, cx) = (ui.ctx().clone(), app.cx);
        let m = cx.m;
        let head = |title, word, color| sheet::Head { title, word, color };
        let close = match self.plate {
            None => return,
            Some(Plate::Kinds) => {
                let mut picked = None;
                let head = head("NEW SOURCE", "what moves a knob", None);
                let h = m.u(8.2);
                let close = sheet::plate(
                    &ctx,
                    Id::new("mod kinds"),
                    &cx,
                    (head, bottom),
                    h,
                    |ui, room| {
                        picked = kinds(ui, &cx, room);
                        picked.is_some()
                    },
                );
                if let Some(kind) = picked {
                    let all = &mut app.song.channels[owner].file.mods;
                    let source = ModSource::new(kind, all);
                    let key = (id, source.id);
                    all.push(source);
                    app.song_edited(true);
                    // At once in the hand: the next knob turned takes it.
                    self.armed = Some(Armed {
                        source: key,
                        held: false,
                        given: false,
                    });
                    self.along = f32::INFINITY;
                    crate::haptics::play(&ctx, crate::haptics::Kind::Confirm);
                }
                close
            }
            Some(Plate::Source(key)) => {
                let Some((c, k)) = find(app.song, key) else {
                    self.plate = None;
                    return;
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
                let rows = was.targets.len().clamp(1, 4) as f32;
                let h =
                    m.u(4.4 + 0.14 + 1.6 + 0.1 + 3.5 + 0.2 + rows * (TARGET_H + 0.08) + 0.12 + 1.6);
                let id = Id::new(("mod source", key));
                let close = sheet::plate(&ctx, id, &cx, (head, bottom), h, |ui, room| {
                    did = self.source(ui, app, (c, key), &mut now, room);
                    did == Did::Deleted || self.armed.is_some_and(|a| a.source == key)
                });
                self.keep(&ctx, app, (c, k), &was, now, did);
                close
            }
            Some(Plate::Knob(channel, target)) => self.knob(&ctx, app, (channel, target), bottom),
        };
        if close {
            (self.plate, self.list) = (None, None);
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
        let window = strip(4.4, 0.14);
        did = did.max(self.window(ui, app, (c, id), s, window, ink));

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
        let ways = list("SWINGS", pick(SWINGS, &WAYS));
        let starts = list("STARTS", pick(STARTS, &START));
        let on = block::Key {
            weight: 0.7,
            ..block::Key::lit("ON", s.on)
        };
        use List::{Count, Hears, Pick};
        let (keys, lists): (Vec<block::Key>, Vec<List>) = match s.kind {
            ModKind::Lfo => (
                vec![list("SHAPE", pick(SHAPE, &SHAPES)), ways, starts],
                vec![Pick(SHAPE), Pick(SWINGS), Pick(STARTS)],
            ),
            ModKind::Curve | ModKind::Random => {
                (vec![ways, starts], vec![Pick(SWINGS), Pick(STARTS)])
            }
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
            ModKind::Envelope => (vec![ways], vec![Pick(SWINGS)]),
            ModKind::Follow => (vec![list("HEARS", &hears), ways], vec![Hears, Pick(SWINGS)]),
            ModKind::Touch => (
                vec![list("FROM", pick(FROM, &TOUCHES)), ways],
                vec![Pick(FROM), Pick(SWINGS)],
            ),
        };
        let last = keys.len();
        let keys: Vec<_> = keys.into_iter().chain([on]).collect();
        let row = strip(1.6, 0.1);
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
        did = did.max(self.lists(ui, app, s));

        did = did.max(knobs(ui, cx, (id, strip(3.5, 0.1)), s, ink));
        gear::groove(ui.painter(), cx, room.x_range(), top);
        top += m.u(0.1);
        let foot = room.with_min_y(room.bottom() - m.u(1.6));
        let rows = Rect::from_x_y_ranges(room.x_range(), top..=foot.top() - m.u(0.12));
        did = did.max(targets(ui, app, (id, rows), s, ink));

        let song = matches!(
            s.kind,
            ModKind::Lfo | ModKind::Curve | ModKind::Steps | ModKind::Motion | ModKind::Random
        ) && s.picks[STARTS] == 0
            && !s.targets.is_empty();
        let keys = [
            block::Key {
                weight: 1.5,
                ..block::Key::new("GIVE TO A KNOB")
            },
            block::Key {
                disabled: !song,
                ..block::Key::new("INTO SONG")
            },
            block::Key::new("DELETE"),
        ];
        match block::keys(ui, cx, (id.with("foot"), foot), &keys, ink) {
            Some((0, _)) => self.arm(key),
            Some((1, _)) => {
                self.asked = Some(Asked::IntoSong(key));
                self.plate = None;
            }
            Some((2, _)) => did = Did::Deleted,
            _ => {}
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

    /// The signal, large. A curve is drawn into it and steps are pulled up and down.
    fn window(
        &mut self,
        ui: &mut Ui,
        app: &AppCtx,
        (c, id): (usize, Id),
        s: &mut ModSource,
        window: Rect,
        ink: Color32,
    ) -> Did {
        let cx = &app.cx;
        let m = cx.m;
        let painter = ui.painter().clone();
        gear::glass(&painter, cx, window, m.u(0.24));
        let field = window.shrink2(vec2(m.u(0.3), m.u(0.4)));
        let mut did = Did::Nothing;
        if matches!(s.kind, ModKind::Curve | ModKind::Steps) {
            let r = ui.interact(window, id.with("draw"), Sense::click_and_drag());
            let at = r
                .interact_pointer_pos()
                .filter(|_| r.is_pointer_button_down_on());
            let memory = id.with("drawn");
            match at {
                Some(p) => {
                    let unit = |p: Pos2| {
                        (
                            ((p.x - field.left()) / field.width()).clamp(0.0, 1.0),
                            ((field.bottom() - p.y) / field.height()).clamp(0.0, 1.0),
                        )
                    };
                    let to = unit(p);
                    let from = ui.data(|d| d.get_temp::<(f32, f32)>(memory)).unwrap_or(to);
                    ui.data_mut(|d| d.insert_temp(memory, to));
                    if from == to && !ui.input(|i| i.pointer.any_pressed()) {
                        // Held still.
                    } else if stroke(s, from, to) {
                        did = Did::Live;
                        crate::haptics::fine(ui.ctx());
                    }
                }
                None => ui.data_mut(|d| {
                    d.remove::<(f32, f32)>(memory);
                }),
            }
        }
        let parts = match s.kind {
            ModKind::Steps => s.steps.len().max(1),
            _ => 8,
        };
        for q in 1..parts {
            let x = field.left() + field.width() * q as f32 / parts as f32;
            let r = Rect::from_x_y_ranges(x..=x + 0.5 * m.t(), field.y_range());
            let strong = if q % 4 == 0 { 0.16 } else { 0.06 };
            painter.rect_filled(r, 0.0, gear::grid(cx, Color32::WHITE, strong));
        }
        if s.kind == ModKind::Motion && s.steps.is_empty() {
            let words = "HOLD MOTION AND TURN A KNOB";
            text(&painter, cx, field, MID, words, 9, gear::ink(cx, 0.6));
            return did;
        }
        draw(&painter, cx, field, s, ink, 1.8);
        let key = (c, mods::instance(s.id));
        let shown = |index: i32| {
            (app.snapshot.iter().flat_map(|s| &s.modulated))
                .find(|m| (m.key.channel, m.key.instance_id) == key && m.index == index)
                .map(|m| m.value)
                .filter(|v| v.is_finite())
        };
        if let Some(v) = shown(0) {
            let x = shown(1).map_or(1.0, |p| p / cycles(s.kind));
            let at = pos2(
                field.left() + x * field.width(),
                field.bottom() - v * field.height(),
            );
            let now =
                Rect::from_x_y_ranges(at.x - 0.5 * m.t()..=at.x + 0.5 * m.t(), field.y_range());
            painter.rect_filled(now, 0.0, Color32::from_white_alpha(120));
            gear::grip(&painter, cx, at, m.u(0.24), Some(ink));
            ui.ctx().request_repaint();
        }
        did
    }

    /// The list a key opened, and what is picked from it.
    fn lists(&mut self, ui: &Ui, app: &AppCtx, s: &mut ModSource) -> Did {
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
        const COUNTS: [usize; 7] = [2, 4, 6, 8, 12, 16, 32];
        match list {
            List::Pick(k) => {
                let words: &[&str] = match k {
                    SHAPE => &SHAPES,
                    SWINGS => &WAYS,
                    STARTS => &START,
                    _ => &TOUCHES,
                };
                for (q, w) in words.iter().enumerate() {
                    add(q, (*w).to_owned(), usize::from(s.picks[k]) == q);
                }
            }
            List::Count => {
                for n in COUNTS {
                    add(n, n.to_string(), s.steps.len() == n);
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
            List::Count => {
                // A longer row goes on with what is there.
                let old = s.steps.clone();
                s.steps = (0..picked).map(|k| old[k % old.len().max(1)]).collect();
            }
            List::Hears => s.hears = app.song.channels.get(picked).map(|c| c.id),
        }
        Did::Built
    }

    /// The plate over one knob: every source of its track and of the song that moves it, by how far, and the others to
    /// add. Whether it closes.
    fn knob(
        &mut self,
        ctx: &eframe::egui::Context,
        app: &mut AppCtx,
        (channel, target): (i32, AutomationTarget),
        bottom: f32,
    ) -> bool {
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
        let rows = on.len().clamp(1, 5) as f32;
        let h = m.u(rows * (TARGET_H + 0.08) + 0.2 + 1.6 + 0.1);
        let mut deep: Option<(usize, usize, ModSource, Did)> = None;
        let id = Id::new("mod knob");
        let close = sheet::plate(ctx, id, &cx, (head, bottom), h, |ui, room| {
            let foot = room
                .with_min_y(room.bottom() - m.u(1.7))
                .with_max_y(room.bottom() - m.u(0.1));
            if on.is_empty() {
                let r = room.with_max_y(foot.top() - m.u(0.12));
                gear::glass(ui.painter(), &cx, r, m.u(0.2));
                let words = "NOTHING MOVES IT YET";
                text(ui.painter(), &cx, r, MID, words, 8, gear::ink(&cx, 0.5));
            }
            for (row, (c, k, owner, s)) in on.iter().take(5).enumerate() {
                let y = room.top() + m.u(row as f32 * (TARGET_H + 0.08));
                let r = Rect::from_x_y_ranges(room.x_range(), y..=y + m.u(TARGET_H));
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
                .filter(|(.., s)| s.targets.len() < MAX_TARGETS && s.kind != ModKind::Motion)
                .take(5)
                .collect();
            let words: Vec<String> = (free.iter())
                .map(|(.., s)| format!("+ {}", s.kind.name()))
                .collect();
            let keys: Vec<_> = words.iter().map(|w| block::Key::new(w)).collect();
            if keys.is_empty() {
                let words = "NEW SOURCES COME FROM THE MOD BAR";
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
                let (c, k, _, s) = free[k];
                let mut now = s.clone();
                now.targets.push(ModTarget { depth: 0.5, ..at });
                deep = Some((*c, *k, now, Did::Built));
            }
            false
        });
        if let Some((c, k, now, did)) = deep {
            let was = app.song.channels[c].file.mods[k].clone();
            self.keep(ctx, app, (c, k), &was, now, did);
        }
        close
    }
}

fn source_given(armed: &mut Option<Armed>) {
    if let Some(a) = armed {
        a.given = true;
    }
}

/// A hand's way from `from` to `to` (0 … 1 both ways) in a curve or a row of steps; whether that changed it.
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
    if s.kind == ModKind::Steps {
        let at = |x: f32| ((x * n as f32) as usize).min(n - 1);
        for k in at(a.0)..=at(b.0) {
            let v = match k == at(to.0) {
                true => to.1,
                false => height((k as f32 + 0.5) / n as f32),
            };
            // Whole twentieths: two steps are easily made alike.
            s.steps[k] = (v * 20.0).round() / 20.0;
        }
    } else {
        let last = (n - 1) as f32;
        let (first, end) = ((a.0 * last).round() as usize, (b.0 * last).round() as usize);
        for k in first..=end.min(n - 1) {
            s.steps[k] = height(k as f32 / last);
        }
    }
    s.steps != before
}

/// The knobs of a source.
fn knobs(ui: &mut Ui, cx: &UiCtx, (id, row): (Id, Rect), s: &mut ModSource, ink: Color32) -> Did {
    use crate::audio_engine::mod_time as time;
    let rate = |v: f32| chosen(&RATES, v).0.to_owned();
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
    let new = ModSource::new(s.kind, &[]);
    type Text<'a> = &'a dyn Fn(f32) -> String;
    let rated: (&str, usize, Text, Option<usize>) = ("RATE", RATE, &rate, Some(RATES.len()));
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
        ModKind::Curve => vec![("LENGTH", RATE, &rate, Some(RATES.len())), depth, smooth],
        ModKind::Steps | ModKind::Random => vec![rated, depth, smooth],
        ModKind::Motion => vec![("SPEED", RATE, &speed, Some(SPEEDS.len())), depth, smooth],
        ModKind::Envelope => vec![
            ("ATTACK", RATE, &attack, None),
            ("DECAY", SKEW, &decay, None),
            ("SUSTAIN", SUSTAIN, &hundred, None),
            ("RELEASE", RELEASE, &decay, None),
            depth,
        ],
        ModKind::Follow => vec![
            ("GAIN", RATE, &gain, None),
            ("ATTACK", SKEW, &up, None),
            ("RELEASE", RELEASE, &down, None),
            depth,
        ],
        ModKind::Touch => vec![("VALUE", RATE, &hundred, None), depth, smooth],
    };
    let list: Vec<block::Knob> = (all.iter())
        .map(|&(name, at, text, steps)| block::Knob {
            name,
            value: s.params[at],
            default: new.params[at],
            text,
            steps,
            off: name == "VALUE" && s.picks[FROM] != 0,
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
        let words = "HOLD IT IN THE BAR AND TURN A KNOB";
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
    crate::haptics::pressed(ui.ctx(), &off, crate::haptics::Kind::Key);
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
fn kinds(ui: &mut Ui, cx: &UiCtx, room: Rect) -> Option<ModKind> {
    const WHAT: [&str; 8] = [
        "swings",
        "you draw it",
        "a value a step",
        "your own turning",
        "on every note",
        "hears a track",
        "never the same",
        "keys and a knob",
    ];
    let m = cx.m;
    let painter = ui.painter().clone();
    let place = room.with_max_y(room.bottom() - m.u(0.15));
    gear::glass(&painter, cx, place, m.u(0.24));
    let inner = place.shrink(m.u(0.08));
    let size = vec2(inner.width() / 4.0, inner.height() / 2.0);
    let mut picked = None;
    for (k, kind) in ModKind::ALL.into_iter().enumerate() {
        let min = inner.min + vec2(size.x * (k % 4) as f32, size.y * (k / 4) as f32);
        let slot = Rect::from_min_size(min, size).shrink(m.u(0.05));
        let r = ui.interact(slot, Id::new(("mod kind", k)), Sense::click());
        crate::haptics::pressed(ui.ctx(), &r, crate::haptics::Kind::Key);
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
        draw(
            &painter,
            cx,
            pic.shrink(m.u(0.2)),
            &like,
            color(cx, kind),
            1.2,
        );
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
            gear::engraved(cx, 0.95),
        );
        text(&painter, cx, b, MID, WHAT[k], 7, gear::ink(cx, 0.6));
        if r.clicked() {
            picked = Some(kind);
        }
    }
    picked
}

/// The automation of `source` for a target whose knob stands at `base`, from song beat `from` on: beats from there and
/// values, and how many beats.
pub(crate) fn written(
    source: &ModSource,
    depth: f32,
    base: f32,
    from: f64,
) -> (f64, Vec<(f64, f32)>) {
    let cycle = source.cycle();
    // Whole bars, one cycle at least.
    let beats = (cycle / 4.0 - 1e-6).ceil().max(1.0) * 4.0;
    let n = (beats * PER_BEAT as f64) as usize;
    let at = |k: usize| {
        let t = from + k as f64 / PER_BEAT as f64;
        let v = match source.kind {
            ModKind::Random => {
                let rate = chosen(&RATES, source.params[RATE]).1;
                mods::dice((t / rate + 1e-9).floor() as i64, source.id)
            }
            _ => source.at((t / cycle + 1e-9).rem_euclid(1.0) as f32),
        };
        (base + depth * source.params[DEPTH] * source.swing(v)).clamp(0.0, 1.0)
    };
    let all: Vec<f32> = (0..=n).map(at).collect();
    let mut out: Vec<(f64, f32)> = Vec::new();
    for k in 0..n {
        // A point on a straight way says nothing.
        let straight = k > 0 && (all[k + 1] - 2.0 * all[k] + all[k - 1]).abs() < 2e-3;
        if !straight {
            out.push((k as f64 / PER_BEAT as f64, all[k]));
        }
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
        let (beats, steps) = motion(&points, 0.3);
        assert_eq!((beats, steps.len()), (4.0, 65));
        assert!((steps[16] - 0.5).abs() < 0.01, "where it began");
        assert!((steps[62] - 0.75).abs() < 0.02, "where it ended");
        assert!(
            (steps[2] - 0.75).abs() < 0.01,
            "it waits there for the loop"
        );
    }

    #[test]
    fn a_hand_draws_steps_and_curves() {
        let mut s = ModSource::new(ModKind::Steps, &[]);
        assert!(stroke(&mut s, (0.0, 0.5), (0.99, 0.5)));
        assert!(s.steps.iter().all(|&v| v == 0.5));
        let mut s = ModSource::new(ModKind::Curve, &[]);
        assert!(stroke(&mut s, (1.0, 1.0), (0.0, 0.0)));
        assert!((s.at(0.5) - 0.5).abs() < 0.02 && s.at(0.99) > 0.95);
    }

    #[test]
    fn an_lfo_is_written_as_automation() {
        let s = ModSource::new(ModKind::Lfo, &[]);
        let (beats, points) = written(&s, 0.25, 0.5, 8.0);
        assert_eq!(beats, 4.0);
        assert!(points.iter().all(|p| (0.24..=0.76).contains(&p.1)));
        assert!(points.iter().any(|p| p.1 > 0.74) && points.iter().any(|p| p.1 < 0.26));
    }
}
