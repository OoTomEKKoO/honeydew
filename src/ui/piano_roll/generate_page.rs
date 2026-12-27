//! The block's `GENERATE` page (owner, `prototypes/midi/8_generate.png`): what [`super::ideas`] writes, shaped by hand.
//!
//! - **The window** shows the picked idea with its curve, whose four points a finger lifts and lowers, and the chord of
//!   every bar; or, by `8 IDEAS`, eight ideas at once: a tap takes one into the clip and plays it.
//! - **The keys**: which parts are written, the style, the key, the bars, the speed; the rules ([`rules_sheet`]), what
//!   stays while new ideas come, `EVOLVE` (each pass of the loop changes a few notes), `KEEP` (a star: the idea keeps its
//!   place among the eight), and the big one that rolls new ideas.
//! - **The clip.** An idea goes into the clip by `NEW IDEA` or a tap on one, an undo step each. From then on every knob,
//!   key and rule changes the clip's notes at once; a clip with other notes in it is never touched by them, the window
//!   shows the idea quietly instead. What `EVOLVE` does is heard at every pass, and is one undo step when it ends.

use std::hash::{BuildHasher, RandomState};

use eframe::egui::{Align2, Color32, Id, Pos2, Rect, Sense, Shape, Stroke, Ui, pos2, vec2};

use super::compose::{KEYS, SCALE_CHOICES};
use super::ideas::{
    self, BARS, BASS, Brief, CHORDS, DENSITY, Idea, LEAPS, LOCKS, Lock, MELODY, Place, RANGE,
    REPEAT, RULES, SPEEDS, STARTS, STYLES, SURPRISE, SWING, Style,
};
use super::notes::{note, project_scale, sort};
use super::{BEAT, Menu, PianoRoll, PianoRollAction, edited};
use crate::haptics;
use crate::song::scales::{SCALE_MASKS, SCALES};
use crate::song::{Clip, Event, LaneKind, Song};
use crate::ui::UiCtx;
use crate::ui::block::{self, Key, Knob};
use crate::ui::popup::PopupItem;
use crate::ui::sheet;
use crate::ui::widgets::gear;

/// The page's height, the least it works in (its rows alone), in U, and its share of a lower editor.
pub(super) const SIZE: [f32; 3] = [12.8, 7.3, 0.56];

/// What the page keeps of a roll.
#[derive(Clone, Debug)]
pub(super) struct Page {
    pub brief: Brief,
    ideas: [Idea; 8],
    picked: usize,
    /// The next idea's number.
    next: u32,
    /// The window shows all eight.
    all: bool,
    lock: Lock,
    evolve: bool,
    /// Where the playhead was, for the loop's next pass; and `EVOLVE` left notes that are no undo step yet.
    passed: f64,
    owed: bool,
    /// The clip and the notes the page last wrote into it.
    wrote: Option<(Option<u32>, Vec<Event>)>,
    /// The clip's own notes while they are the melody ([`Lock::MyNotes`]).
    mine: Vec<Event>,
    /// The eight ideas written out, and for what.
    drawn: Option<(Asked, Vec<[Vec<Event>; 3]>)>,
    /// The rules' sheet is open.
    pub rules: bool,
}

/// All that the ideas' notes depend on.
#[derive(Clone, Debug, PartialEq)]
struct Asked {
    brief: Brief,
    ideas: [Idea; 8],
    scale: (u8, u16),
    beats: u32,
    kicks: Vec<f64>,
    mine: Option<Vec<Event>>,
}

/// What a popup of the page picks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Pick {
    Style(Style),
    Key(Option<u8>),
    Scale(Option<usize>),
    Octave(i8),
}

impl Page {
    pub fn new() -> Self {
        let number = 100 + (RandomState::new().hash_one(1u8) % 900) as u32;
        Self {
            brief: Brief::default(),
            ideas: std::array::from_fn(|k| Idea::new(number + k as u32, None)),
            picked: 0,
            next: number + 8,
            all: false,
            lock: Lock::Off,
            evolve: false,
            passed: 0.0,
            owed: false,
            wrote: None,
            mine: Vec::new(),
            drawn: None,
            rules: false,
        }
    }

    fn roll(&mut self) -> Idea {
        self.next += 1;
        Idea::new(self.next - 1, Some((self.ideas[self.picked], self.lock)))
    }

    /// `NEW IDEA`: a fresh one in the place of the picked one, or of the first that has no star.
    fn new_idea(&mut self) {
        let idea = self.roll();
        if self.ideas[self.picked].star
            && let Some(k) = self.ideas.iter().position(|i| !i.star)
        {
            self.picked = k;
        }
        self.ideas[self.picked] = idea;
    }

    /// `8 NEW IDEAS`: all but those with a star.
    fn new_ideas(&mut self) {
        let mut fresh = self.ideas;
        for (k, idea) in fresh.iter_mut().enumerate() {
            if !self.ideas[k].star {
                *idea = self.roll();
            }
        }
        self.ideas = fresh;
        // The first new one is in the clip.
        self.picked = (self.ideas.iter().position(|i| !i.star)).unwrap_or(self.picked);
    }

    /// The scale it writes in.
    fn scale(&self, song: &Song) -> (u8, u16) {
        let (root, mask) = project_scale(song);
        (
            self.brief.key.unwrap_or(root),
            (self.brief.scale).map_or(mask, |i| SCALE_MASKS[i.min(SCALE_MASKS.len() - 1)]),
        )
    }

    fn key_name(&self, song: &Song) -> String {
        let (root, mask) = self.scale(song);
        let index = match self.brief.scale {
            Some(i) => i,
            None => crate::song::scales::scale_from_stored(song.key_scale),
        };
        // Without a scale it writes in minor.
        let name = match mask.count_ones() {
            3..=10 => SCALES[index.min(SCALES.len() - 1)],
            _ => "Minor",
        };
        let name = name.strip_suffix(" Natural").unwrap_or(name);
        format!("{} {name}", KEYS[usize::from(root % 12)])
    }

    /// Any rules, chords, knobs and course: `Surprise me`.
    fn surprise(&mut self) {
        let hash = RandomState::new();
        let dice = |k: u32| (hash.hash_one(k) % 1000) as f32 / 1000.0;
        let b = &mut self.brief;
        b.rules = (0..15)
            .filter(|&k| dice(k) < 0.4)
            .map(|k| 1 << k)
            // Triplets are rare: they turn the whole feel.
            .filter(|&r| r != ideas::rule::TRIPLETS || dice(90) < 0.3)
            .sum();
        for (k, v) in b.knobs.iter_mut().enumerate() {
            *v = 0.1 + 0.8 * dice(20 + k as u32);
        }
        b.knobs[SWING] *= 0.5;
        b.curve = std::array::from_fn(|k| dice(30 + k as u32));
        b.degrees = std::array::from_fn(|k| match k {
            0 => 1,
            _ => 1 + (dice(40 + k as u32) * 7.0) as u8,
        });
    }
}

/// The beats of the song's kicks under `clip`, over `beats`: the hits of the first drum clip there, on the pads named
/// after a kick, else on the first pad.
fn kicks(song: &Song, clip: &Clip, beats: f64) -> Vec<f64> {
    let end = clip.start_tick.saturating_add((beats * BEAT) as u32);
    for channel in &song.channels {
        let Some(kit) = &channel.drum_kit else {
            continue;
        };
        let kick = |pad: u8| {
            let named = |name: &str| {
                let name = name.to_lowercase();
                name.contains("kick") || name.contains("bd") || name.contains("bass drum")
            };
            match kit.slots.iter().any(|s| named(&s.name)) {
                true => (kit.slots.get(usize::from(pad))).is_some_and(|s| named(&s.name)),
                false => pad == 0,
            }
        };
        let lanes = channel.lanes.iter().filter(|l| l.kind == LaneKind::Drums);
        for drums in lanes.flat_map(|l| &l.clips) {
            let long = drums.visible_len_beats.max(drums.loop_len_beats) * BEAT;
            let over = drums.start_tick < end
                && f64::from(drums.start_tick) + long > f64::from(clip.start_tick);
            let round = drums.loop_len_beats * BEAT;
            if !over || round < 1.0 {
                continue;
            }
            let shift = f64::from(clip.start_tick) - f64::from(drums.start_tick);
            let mut out: Vec<f64> = (drums.events.iter())
                .filter_map(|e| match e {
                    Event::Drum { pos, pad, .. } if kick(*pad) => Some(f64::from(*pos)),
                    _ => None,
                })
                .flat_map(|pos| {
                    let first = (pos - shift).rem_euclid(round);
                    (0..)
                        .map(move |n| (first + f64::from(n) * round) / BEAT)
                        .take_while(|b| *b < beats)
                })
                .collect();
            if !out.is_empty() {
                out.sort_by(f64::total_cmp);
                return out;
            }
        }
    }
    Vec::new()
}

#[cfg(test)]
impl PianoRoll {
    /// For the pictures: the ideas from `number` on, all eight or one, the first of them in the clip.
    pub(crate) fn try_idea(&mut self, number: u32, all: bool) {
        self.generate.ideas = std::array::from_fn(|k| Idea::new(number + k as u32, None));
        self.generate.ideas[3].star = true;
        self.generate.all = all;
    }

    pub(crate) fn brief(&self) -> Brief {
        self.generate.brief
    }

    pub(crate) fn open_rules(&mut self) {
        self.generate.rules = true;
    }
}

impl PianoRoll {
    /// What the block says beside its tabs on this page.
    pub(super) fn idea_label(&self) -> String {
        let page = &self.generate;
        let idea = page.ideas[page.picked];
        match idea.age {
            0 => format!("Idea {}", idea.number),
            n => format!("Idea {}.{n}", idea.number),
        }
    }

    /// The clip holds what the page wrote: the page's keys and knobs change it.
    fn live(&self, song: &Song) -> bool {
        (self.generate.wrote.as_ref()).is_some_and(|(id, events)| {
            *id == self.clip_id && self.clip(song).is_some_and(|c| c.events == *events)
        })
    }

    /// The eight ideas' notes, written afresh only when something they depend on changed.
    fn ideas(&mut self, song: &Song) -> &[[Vec<Event>; 3]] {
        let beats = song.time_sig.bar_beats();
        let page = &self.generate;
        let long = f64::from(page.brief.bars) * f64::from(beats);
        let asked = Asked {
            brief: page.brief,
            ideas: page.ideas.map(|i| Idea { star: false, ..i }),
            scale: page.scale(song),
            beats,
            kicks: match (page.brief.has(ideas::rule::KICK), self.clip(song)) {
                (true, Some(clip)) => kicks(song, clip, long),
                _ => Vec::new(),
            },
            mine: (page.lock == Lock::MyNotes).then(|| page.mine.clone()),
        };
        if !(page.drawn.as_ref()).is_some_and(|d| d.0 == asked) {
            let place = Place {
                scale: asked.scale,
                bpb: f64::from(beats),
                kicks: &asked.kicks,
                mine: asked.mine.as_deref(),
            };
            let written = (asked.ideas.iter())
                .map(|idea| ideas::write(&asked.brief, idea, place))
                .collect();
            self.generate.drawn = Some((asked, written));
        }
        (self.generate.drawn.as_ref()).map_or(&[], |d| &d.1)
    }

    /// The picked idea goes into the clip, which is as long as it: `heard` in passing (`EVOLVE`), else as an edit,
    /// `done` or while a finger still turns something.
    fn write_idea(
        &mut self,
        song: &mut Song,
        (heard, done): (bool, bool),
        actions: &mut Vec<PianoRollAction>,
    ) {
        let picked = self.generate.picked;
        let mut events = self.ideas(song)[picked].concat();
        sort(&mut events, &mut Vec::new());
        let bpb = song.time_sig.bar_beats();
        let bars = f64::from(self.generate.brief.bars) * f64::from(bpb);
        let id = self.clip_id;
        let Some(clip) = self.clip_mut(song) else {
            return;
        };
        let changed = clip.events != events || clip.loop_len_beats != bars;
        if changed {
            clip.events.clone_from(&events);
            clip.loop_len_beats = bars;
            clip.fit_loop(bpb);
            if clip.visible_len_beats > 0.0 {
                clip.visible_len_beats = clip.visible_len_beats.max(clip.loop_len_beats);
            }
            self.selected = vec![false; events.len()];
        }
        self.generate.wrote = Some((id, events));
        match (heard, done) {
            (true, _) if changed => {
                self.generate.owed = true;
                actions.push(PianoRollAction::Audition);
            }
            (true, _) => {}
            (false, true) => {
                self.generate.owed = false;
                edited(actions, true);
            }
            (false, false) if changed => edited(actions, false),
            (false, false) => {}
        }
    }

    /// `EVOLVE` as the song goes round: the next change at every pass, the undo step when the song stops, the key goes
    /// off, or something else wrote into the clip. `now`: the content tick that sounds.
    pub(super) fn evolve(
        &mut self,
        song: &mut Song,
        now: Option<f64>,
        actions: &mut Vec<PianoRollAction>,
    ) {
        let page = &self.generate;
        if !page.evolve && !page.owed {
            return;
        }
        let live = self.live(song);
        let going = self.generate.evolve && live;
        let page = &mut self.generate;
        match now.filter(|_| going) {
            Some(tick) => {
                let round = tick + 1.0 < page.passed;
                page.passed = tick;
                if round {
                    page.ideas[page.picked].age += 1;
                    self.write_idea(song, (true, false), actions);
                }
            }
            None => {
                page.passed = 0.0;
                if std::mem::take(&mut page.owed) {
                    edited(actions, true);
                }
                // The user's own notes went in: it has nothing to change any more.
                page.evolve &= live;
            }
        }
    }

    /// The roll goes: `EVOLVE` ends with it.
    pub(super) fn end_evolve(&mut self, actions: &mut Vec<PianoRollAction>) {
        self.generate.evolve = false;
        self.generate.rules = false;
        if std::mem::take(&mut self.generate.owed) {
            edited(actions, true);
        }
    }

    /// The page in `page`; `now`: the content tick that sounds while the song plays.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn generate_page(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        (id, page): (Id, Rect),
        now: Option<f64>,
        ink: Color32,
        song: &mut Song,
        actions: &mut Vec<PianoRollAction>,
    ) {
        let m = cx.m;
        let was = self.generate.brief;
        let mut room = block::area(page, m);
        let foot = block::row(&mut room, block::KEYS_H, m);
        let knobs = block::row(&mut room, block::KNOBS_H, m);
        let head = block::row(&mut room, block::KEYS_H, m);
        let shut = self.recording || self.clip(song).is_none();

        // Something let go in this frame, and an idea is to go into the clip whatever is in it now.
        let (mut done, mut write) = (false, false);
        let all = self.generate.all;
        block::window(ui, cx, room, |ui, inner| {
            if all {
                let out = self.eight(ui, cx, (id, inner), now, ink, song);
                if let Some(k) = out.filter(|_| !shut) {
                    self.generate.picked = k;
                    write = true;
                }
            } else {
                done |= self.course(ui, cx, (id, inner), now, ink, song);
            }
        });

        let b = self.generate.brief;
        let style = STYLES.iter().find(|s| s.1 == b.style).map_or("", |s| s.0);
        let key = self.generate.key_name(song);
        let bars = b.bars.to_string();
        let keys = [
            Key::lit("CHORDS", b.parts[CHORDS]),
            Key::lit("MELODY", b.parts[MELODY]),
            Key {
                weight: 0.85,
                ..Key::lit("BASS", b.parts[BASS])
            },
            Key {
                weight: 1.5,
                list: true,
                ..Key::of("STYLE", style)
            },
            Key {
                weight: 1.5,
                list: true,
                ..Key::of("KEY", &key)
            },
            Key {
                weight: 0.8,
                ..Key::of("BARS", &bars)
            },
            Key {
                weight: 0.85,
                ..Key::of("SPEED", SPEEDS[b.speed.min(3)].0)
            },
        ];
        if let Some((k, at)) = block::keys(ui, cx, (id.with("ideas head"), head), &keys, ink) {
            let page = &mut self.generate;
            match k {
                0..=2 => {
                    let mut parts = b.parts;
                    parts[k] = !parts[k];
                    // One part at least is written.
                    if parts.contains(&true) {
                        page.brief.parts = parts;
                    }
                }
                3 => self.menu = Some(Menu::Style(at)),
                4 => self.menu = Some(Menu::Key(at)),
                5 => {
                    let i = BARS.iter().position(|n| *n == b.bars).unwrap_or(0);
                    page.brief.bars = BARS[(i + 1) % BARS.len()];
                }
                _ => page.brief.speed = (b.speed + 1) % SPEEDS.len(),
            }
        }

        let percent = |v: f32| format!("{:.0} %", 100.0 * v);
        let with = |k: usize, v: f32| {
            let mut b = b;
            b.knobs[k] = v;
            b
        };
        let range = |v: f32| format!("{} oct", with(RANGE, v).octaves());
        let repeat = |v: f32| match with(REPEAT, v).repeats() {
            0 => "off".to_owned(),
            1 => "1 bar".to_owned(),
            n => format!("{n} bars"),
        };
        const NAMES: [&str; 6] = ["DENSITY", "RANGE", "LEAPS", "REPEAT", "SWING", "SURPRISE"];
        let texts: [&dyn Fn(f32) -> String; 6] =
            [&percent, &range, &percent, &repeat, &percent, &percent];
        let rest = Brief::of(b.style).knobs;
        let cells: [Knob; 6] = std::array::from_fn(|k| Knob {
            name: NAMES[k],
            value: b.knobs[k],
            default: rest[k],
            text: texts[k],
            steps: None,
            off: false,
        });
        debug_assert_eq!(
            [DENSITY, RANGE, LEAPS, REPEAT, SWING, SURPRISE],
            [0, 1, 2, 3, 4, 5]
        );
        let turned = block::knobs(ui, cx, (id.with("ideas knobs"), knobs), &cells, ink, false);
        if let Some((k, v)) = turned.to {
            self.generate.brief.knobs[k] = v;
        }
        done |= turned.done;

        let on = format!("{} on", b.rules.count_ones());
        let page = &self.generate;
        let lock = LOCKS.iter().find(|l| l.1 == page.lock).map_or("", |l| l.0);
        let keys = [
            Key::of("RULES", &on),
            Key {
                on: page.lock != Lock::Off,
                weight: 1.1,
                ..Key::of("LOCK", lock)
            },
            Key::lit("EVOLVE", page.evolve),
            Key {
                weight: 0.85,
                ..Key::lit("KEEP", page.ideas[page.picked].star)
            },
            Key::new(if all { "CURVE" } else { "8 IDEAS" }),
            Key {
                on: true,
                weight: 2.1,
                disabled: shut,
                ..Key::new(if all { "8 NEW IDEAS" } else { "NEW IDEA" })
            },
        ];
        if let Some((k, _)) = block::keys(ui, cx, (id.with("ideas foot"), foot), &keys, ink) {
            match k {
                0 => self.generate.rules = true,
                1 => self.next_lock(song),
                2 => {
                    self.generate.evolve = !self.generate.evolve;
                    // It has to be in the clip to change there.
                    write |= self.generate.evolve && !self.live(song) && !shut;
                }
                3 => {
                    let page = &mut self.generate;
                    let idea = &mut page.ideas[page.picked];
                    idea.star = !idea.star;
                }
                4 => self.generate.all = !all,
                _ => {
                    match all {
                        true => self.generate.new_ideas(),
                        false => self.generate.new_idea(),
                    }
                    write = true;
                }
            }
        }
        let live = self.live(song);
        self.settle((was, live), (write, done), song, actions);
        // A tapped idea is heard: a stopped song starts at the clip.
        if write && all && now.is_none() && !self.recording {
            let start = self.clip(song).map_or(0, |c| u64::from(c.start_tick));
            actions.push(PianoRollAction::Seek(start));
            actions.push(PianoRollAction::Play);
        }
    }

    /// Writes what changed since brief `was` into the clip, if it is the page's (`live`) or `write` says so; `done`: a
    /// finger let go of a knob or a point. A key changes in one step, a knob over many frames.
    fn settle(
        &mut self,
        (was, live): (Brief, bool),
        (write, done): (bool, bool),
        song: &mut Song,
        actions: &mut Vec<PianoRollAction>,
    ) {
        let b = self.generate.brief;
        let turning = b.knobs != was.knobs || b.curve != was.curve;
        let stepped = Brief {
            knobs: was.knobs,
            curve: was.curve,
            ..b
        } != was;
        if write || live && (stepped || done) {
            self.write_idea(song, (false, true), actions);
        } else if live && turning {
            self.write_idea(song, (false, false), actions);
        }
    }

    /// `LOCK` goes on; `My notes` only with notes in the clip that are the user's.
    fn next_lock(&mut self, song: &Song) {
        let live = self.live(song);
        let own: Vec<Event> = (self.clip(song).into_iter())
            .flat_map(|c| c.events.iter().copied())
            .filter(|e| note(e).is_some())
            .collect();
        let page = &mut self.generate;
        let i = LOCKS.iter().position(|l| l.1 == page.lock).unwrap_or(0);
        page.lock = LOCKS[(i + 1) % LOCKS.len()].1;
        if page.lock == Lock::MyNotes {
            if live || own.is_empty() {
                page.lock = Lock::Off;
            } else {
                page.mine = own;
            }
        }
    }

    /// The window with one idea: its notes over the bars, the curve they follow with its four points, the chords' names.
    /// Whether a finger let go of a point.
    fn course(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        (id, inner): (Id, Rect),
        now: Option<f64>,
        ink: Color32,
        song: &Song,
    ) -> bool {
        let m = cx.m;
        let live = self.live(song);
        let picked = self.generate.picked;
        let parts = self.ideas(song)[picked].clone();
        let page = &mut self.generate;
        let (b, scale) = (page.brief, page.scale(song));
        let painter = ui.painter().clone();
        let bars = usize::from(b.bars);
        let bar = BEAT * f64::from(song.time_sig.bar_beats());
        let end = bar * bars as f64;
        let x = |tick: f64| inner.left() + (tick / end) as f32 * inner.width();
        let names = inner.with_min_y(inner.bottom() - m.u(0.9));
        let field = inner.with_max_y(names.top());
        for i in 0..bars {
            let r =
                Rect::from_x_y_ranges(x(i as f64 * bar)..=x((i + 1) as f64 * bar), inner.y_range());
            let quiet = if i % 2 == 0 { 9 } else { 14 };
            painter.rect_filled(r, 0.0, Color32::from_white_alpha(quiet));
            if i > 0 {
                let line = Stroke::new(m.t() * 0.5, Color32::from_white_alpha(30));
                painter.vline(r.left(), inner.y_range(), line);
            }
            if page.lock != Lock::MyNotes {
                let (_, name) = ideas::chord_name(&b, b.chord_of(i), scale);
                let room = r.intersect(names).shrink2(vec2(m.u(0.1), 0.0));
                gear::label(
                    &painter,
                    cx,
                    room,
                    Align2::CENTER_CENTER,
                    &name,
                    8,
                    gear::ink(cx, 0.55),
                );
            }
        }
        // The melody over its reach; without one, whatever is written, from its lowest to its highest key.
        let melody = &parts[MELODY];
        let curved = b.parts[MELODY] && page.lock != Lock::MyNotes;
        let shown: Vec<Event> = match melody.is_empty() {
            true => parts.concat(),
            false => melody.clone(),
        };
        let keys = || shown.iter().filter_map(note).map(|n| f32::from(n.2));
        let (mut lo, mut hi) = (keys().fold(127.0, f32::min), keys().fold(0.0, f32::max));
        if curved {
            let reach = ideas::reach(&b, scale);
            (lo, hi) = (lo.min(reach.0), hi.max(reach.1));
        }
        let (lo, hi) = (lo - 1.0, hi.max(lo + 4.0) + 1.0);
        let y = |key: f32| field.bottom() - (key - lo) / (hi - lo) * field.height();
        let strength = if live { 1.0 } else { 0.5 };
        strokes(
            &painter,
            cx,
            &shown,
            now.filter(|_| live),
            ink.gamma_multiply(strength),
            (&x, &y),
        );
        if !curved {
            return false;
        }
        let reach = ideas::reach(&b, scale);
        let high = |v: f32| y(reach.0 + v * (reach.1 - reach.0));
        let n = 48;
        let line: Vec<Pos2> = (0..=n)
            .map(|i| {
                let t = i as f32 / n as f32;
                pos2(
                    inner.left() + t * inner.width(),
                    high(ideas::curve_at(&b.curve, t)),
                )
            })
            .collect();
        painter.add(Shape::line(
            line,
            Stroke::new(m.u(0.06), gear::ink(cx, 0.85)),
        ));
        // A finger anywhere in the window has the nearest point.
        let area = ui.interact(
            inner.expand(m.u(0.3)),
            id.with("course"),
            Sense::click_and_drag(),
        );
        let at = |k: usize| inner.left() + k as f32 / 3.0 * inner.width();
        let hold = id.with("held point");
        let mut held: Option<(usize, f32)> = ui.data(|d| d.get_temp(hold));
        let mut done = false;
        if area.drag_started()
            && let Some(p) = ui.input(|i| i.pointer.press_origin())
        {
            let k = (0..4).min_by(|a, b| (at(*a) - p.x).abs().total_cmp(&(at(*b) - p.x).abs()));
            let k = k.unwrap_or(0);
            // It keeps its distance from the finger, so that nothing jumps.
            held = Some((k, high(b.curve[k]) - p.y));
            haptics::play(ui.ctx(), haptics::Kind::DragStart);
        }
        if let (Some((k, off)), Some(p), true) = (held, area.interact_pointer_pos(), area.dragged())
        {
            let (top, bottom) = (high(1.0), high(0.0));
            let v = (bottom - (p.y + off)) / (bottom - top).max(1.0);
            page.brief.curve[k] = v.clamp(0.0, 1.0);
        }
        if held.is_some() && !area.is_pointer_button_down_on() {
            (held, done) = (None, true);
            haptics::play(ui.ctx(), haptics::Kind::DragEnd);
        }
        ui.data_mut(|d| match held {
            Some(h) => d.insert_temp(hold, h),
            None => d.remove::<(usize, f32)>(hold),
        });
        for k in 0..4 {
            let p = pos2(at(k), high(b.curve[k]));
            block::handle(ui, cx, p, ink, held.is_some_and(|h| h.0 == k));
        }
        done
    }

    /// The window with all eight; the one tapped.
    fn eight(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        (id, inner): (Id, Rect),
        now: Option<f64>,
        ink: Color32,
        song: &Song,
    ) -> Option<usize> {
        let m = cx.m;
        let live = self.live(song);
        let inner = inner.expand2(vec2(m.u(0.3), m.u(0.25)));
        let written = self.ideas(song).to_vec();
        let page = &self.generate;
        let end = BEAT * f64::from(song.time_sig.bar_beats()) * f64::from(page.brief.bars);
        let (w, h) = (inner.width() / 4.0, inner.height() / 2.0);
        let mut tapped = None;
        for (k, (idea, parts)) in page.ideas.iter().zip(&written).enumerate() {
            let min = inner.min + vec2((k % 4) as f32 * w, (k / 4) as f32 * h);
            let cell = Rect::from_min_size(min, vec2(w, h)).shrink(m.u(0.08));
            let response = ui.interact(cell, id.with(("idea", k)), Sense::click());
            if response.clicked() {
                haptics::fine(ui.ctx());
                tapped = Some(k);
            }
            let painter = ui.painter_at(cell.expand(m.u(0.06)));
            let picked = k == page.picked;
            match picked || response.is_pointer_button_down_on() {
                true => gear::raised(&painter, cx, cell, None),
                false => {
                    let faint = Color32::from_white_alpha(12);
                    painter.rect_filled(cell, m.u(0.15), faint);
                }
            }
            // What tells the ideas apart: the melody, else the bass, else the chords.
            let first = |k: &usize| !parts[*k].is_empty();
            let told = [MELODY, BASS, CHORDS].into_iter().find(first);
            let notes = told.map_or(&[][..], |k| &parts[k]);
            let keys = || notes.iter().filter_map(note).map(|n| f32::from(n.2));
            let (lo, hi) = (keys().fold(127.0, f32::min), keys().fold(0.0, f32::max));
            let (lo, hi) = (lo - 1.0, hi.max(lo + 6.0) + 1.0);
            let field = Rect::from_min_max(
                cell.min + vec2(m.u(0.2), m.u(0.2)),
                cell.max - vec2(m.u(0.2), m.u(0.75)),
            );
            let x = |tick: f64| field.left() + (tick / end) as f32 * field.width();
            let y = |key: f32| field.bottom() - (key - lo) / (hi - lo) * field.height();
            let sounds = now.filter(|_| live && picked);
            strokes(&painter, cx, notes, sounds, ink, (&x, &y));
            let foot = cell
                .with_min_y(cell.bottom() - m.u(0.7))
                .shrink2(vec2(m.u(0.2), 0.0));
            let strong = if picked { 0.95 } else { 0.5 };
            let number = idea.number.to_string();
            gear::label(
                &painter,
                cx,
                foot,
                Align2::LEFT_CENTER,
                &number,
                7,
                gear::ink(cx, strong),
            );
            if idea.star {
                star(
                    &painter,
                    pos2(foot.right() - m.u(0.2), foot.center().y),
                    m.u(0.27),
                    ink,
                );
            }
        }
        tapped
    }

    /// The menus of the page's `STYLE` and `KEY` keys.
    pub(super) fn pick_items(&self, style: bool, song: &Song) -> Vec<PopupItem<Pick>> {
        let b = &self.generate.brief;
        let item = |pick: Pick, col: usize, row: usize, label: String, on: bool| PopupItem {
            current: on,
            ..PopupItem::new(pick, col, row, label)
        };
        if style {
            return (STYLES.iter().enumerate())
                .map(|(i, (name, s))| {
                    item(
                        Pick::Style(*s),
                        i / 5,
                        i % 5,
                        (*name).to_owned(),
                        *s == b.style,
                    )
                })
                .collect();
        }
        let (root, _) = project_scale(song);
        let project = format!("Project ({})", KEYS[usize::from(root % 12)]);
        let mut items = vec![
            PopupItem::header(0, 0, "KEY"),
            item(Pick::Key(None), 0, 1, project, b.key.is_none()),
            PopupItem::header(1, 0, "SCALE"),
            item(
                Pick::Scale(None),
                1,
                1,
                "Project".to_owned(),
                b.scale.is_none(),
            ),
            PopupItem::header(2, 0, "OCTAVE"),
        ];
        items.extend((0..12u8).map(|k| {
            let name = KEYS[usize::from(k)].to_owned();
            item(
                Pick::Key(Some(k)),
                0,
                2 + usize::from(k),
                name,
                b.key == Some(k),
            )
        }));
        items.extend(SCALE_CHOICES.iter().take(15).enumerate().map(|(i, &s)| {
            let name = SCALES[s].to_owned();
            item(Pick::Scale(Some(s)), 1, 2 + i, name, b.scale == Some(s))
        }));
        items.extend(
            (-2..=2i8)
                .rev()
                .enumerate()
                .map(|(i, o)| item(Pick::Octave(o), 2, 1 + i, format!("{o:+}"), b.octave == o)),
        );
        items
    }

    pub(super) fn picked(
        &mut self,
        pick: Pick,
        song: &mut Song,
        actions: &mut Vec<PianoRollAction>,
    ) {
        let (was, live) = (self.generate.brief, self.live(song));
        let b = &mut self.generate.brief;
        match pick {
            Pick::Style(style) => start_from(b, Brief::of(style)),
            Pick::Key(key) => b.key = key,
            Pick::Scale(scale) => b.scale = scale,
            Pick::Octave(o) => b.octave = o,
        }
        let done = self.generate.brief != was;
        self.settle((was, live), (false, done), song, actions);
    }

    /// The sheet of the rules (`RULES`): where to start from, every rule as a key, the four chords, and what clears,
    /// rolls or saves them. The clip follows every tap, as with the page's keys.
    pub(super) fn rules_sheet(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        id: Id,
        ink: Color32,
        song: &mut Song,
        actions: &mut Vec<PianoRollAction>,
    ) {
        if !self.generate.rules {
            return;
        }
        let m = cx.m;
        let (was, live) = (self.generate.brief, self.live(song));
        let scale = self.generate.scale(song);
        let word = format!("{} on", was.rules.count_ones());
        let head = sheet::Head {
            title: "Rules",
            word: &word,
            color: None,
        };
        const ROW: f32 = 1.55;
        const TITLE: f32 = 0.95;
        // Two rows of starts, the rules in threes, the chords, and the last row.
        let rows = 2 + RULES.iter().map(|g| g.1.len().div_ceil(3)).sum::<usize>() + 1;
        let tall = 1.9;
        let body = m.u(rows as f32 * ROW + 4.0 * TITLE + tall + 0.5);
        let mine = self.my_rules;
        let page = &mut self.generate;
        let mut save = false;
        let close = sheet::show(ui.ctx(), id.with("rules"), cx, head, body, |ui, room| {
            // In a low window every row gives a little.
            let k = (room.height() / body).min(1.0);
            let mut top = room.top();
            let mut line = |h: f32| {
                let r = Rect::from_x_y_ranges(room.x_range(), top..=top + m.u(h) * k);
                top = r.bottom();
                r
            };
            let title = |ui: &Ui, r: Rect, text: &str| {
                let at = r.with_max_y(r.bottom() - m.u(0.1));
                gear::label(
                    ui.painter(),
                    cx,
                    at,
                    Align2::LEFT_BOTTOM,
                    text,
                    7,
                    gear::ink(cx, 0.55),
                );
            };
            title(ui, line(TITLE), "START FROM");
            let b = page.brief;
            let mut starts: Vec<Key> = (STYLES[..STARTS].iter())
                .map(|(name, style)| Key::lit(name, *style == b.style && Some(b) != mine))
                .collect();
            starts.push(Key {
                disabled: mine.is_none(),
                ..Key::lit("My Rules", Some(b) == mine)
            });
            for (r, keys) in starts.chunks(4).enumerate() {
                let at = (id.with(("start", r)), line(ROW));
                if let Some((k, _)) = block::keys(ui, cx, at, keys, ink) {
                    match (STYLES[..STARTS].get(4 * r + k), mine) {
                        (Some(s), _) => start_from(&mut page.brief, Brief::of(s.1)),
                        (None, Some(mine)) => page.brief = mine,
                        _ => {}
                    }
                }
            }
            for (g, (name, rules)) in RULES.iter().enumerate() {
                title(ui, line(TITLE), name);
                if g == 2 {
                    let names: Vec<(String, String)> =
                        (0..4).map(|k| ideas::chord_name(&b, k, scale)).collect();
                    let cells = gear::key_rects(line(tall), &[1.0; 4]);
                    for (k, (cell, (numeral, name))) in cells.into_iter().zip(&names).enumerate() {
                        let face = cell.shrink(m.u(0.08));
                        let key = Key::of(numeral, name);
                        let r = block::key(ui, cx, (id.with(("chord", k)), face), &key, ink);
                        // A tap goes on to the next chord of the scale.
                        if r.clicked() {
                            haptics::fine(ui.ctx());
                            page.brief.degrees[k] = page.brief.degrees[k] % 7 + 1;
                        }
                    }
                }
                for (r, chunk) in rules.chunks(3).enumerate() {
                    let keys: Vec<Key> = (chunk.iter())
                        .map(|(bit, name)| Key::lit(name, b.has(*bit)))
                        .collect();
                    let at = (id.with(("rule", g, r)), line(ROW));
                    if let Some((k, _)) = block::keys(ui, cx, at, &keys, ink) {
                        page.brief.rules ^= chunk[k].0;
                    }
                }
            }
            line(0.4);
            let keys = ["Clear all", "Surprise me", "Save as my rules"].map(Key::new);
            let at = (id.with("rules foot"), line(ROW));
            match block::keys(ui, cx, at, &keys, ink) {
                Some((0, _)) => page.brief.rules = 0,
                Some((1, _)) => page.surprise(),
                Some(_) => save = true,
                None => {}
            }
            false
        });
        if save {
            self.my_rules = Some(self.generate.brief);
        }
        self.generate.rules = !close;
        let done = self.generate.brief != was;
        self.settle((was, live), (false, done), song, actions);
    }
}

/// Starts from `new`, in the key, the scale and the length `b` had.
fn start_from(b: &mut Brief, new: Brief) {
    *b = Brief {
        key: b.key,
        scale: b.scale,
        bars: b.bars,
        ..new
    };
}

/// `events` as slim strokes, those at content tick `now` bright.
fn strokes(
    painter: &eframe::egui::Painter,
    cx: &UiCtx,
    events: &[Event],
    now: Option<f64>,
    ink: Color32,
    (x, y): (&dyn Fn(f64) -> f32, &dyn Fn(f32) -> f32),
) {
    let m = cx.m;
    let light = cx.theme.colors.text.to_color32();
    for (pos, len, key) in events.iter().filter_map(note) {
        let sounds = now.is_some_and(|now| (pos..pos + len).contains(&now));
        let (from, to) = (x(pos), x(pos + len) - m.t());
        let r = Rect::from_x_y_ranges(
            from..=to.max(from + m.u(0.1)),
            y(f32::from(key)) - m.u(0.07)..=y(f32::from(key)) + m.u(0.07),
        );
        let fill = if sounds {
            gear::mix(ink, light, 0.7)
        } else {
            ink
        };
        painter.rect_filled(r, m.t(), fill);
    }
}

/// The star of a kept idea.
fn star(painter: &eframe::egui::Painter, at: Pos2, r: f32, ink: Color32) {
    let tip = |k: usize| {
        let a = std::f32::consts::PI * (k as f32 / 5.0 - 0.5);
        let r = if k.is_multiple_of(2) { r } else { r * 0.42 };
        at + vec2(a.cos(), a.sin()) * r
    };
    // Five tips on a middle: each a convex kite.
    for k in 0..5 {
        let points = vec![at, tip((2 * k + 9) % 10), tip(2 * k), tip(2 * k + 1)];
        painter.add(Shape::convex_polygon(points, ink, Stroke::NONE));
    }
}
