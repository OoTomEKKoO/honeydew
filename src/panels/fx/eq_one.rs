//! EQ ONE's panel (type 1022), one block high: the window with the sound and the line, the six bands, six knobs of the band
//! in hand, and what helps to hear and find.
//!
//! In the window the track's colour is what comes out; quiet over it stands what was taken away, bright what was added. The
//! line is worked out from the very numbers the sound goes through ([`e::Curve`]). A finger takes the nearest point and
//! moves it from wherever it came down, so that it never covers it. Two fingers bring the window closer; then one beside the
//! rings moves it, and a double tap there shows all again.

use std::sync::{Arc, Mutex};

use eframe::egui::{Align2, Color32, Context, Id, Pos2, Rect, Sense, Stroke, Ui, pos2, vec2};
use honeydew_audio::eq_one::find::{Clash, Finder, Spot, clash, overlap};
use honeydew_audio::eq_one::{self as e, view};
use honeydew_audio::filter::view as ear;

use super::display as shown;
use crate::metrics::FontSize;
use crate::panels::build::*;
use crate::panels::{Ink, PanelState};
use crate::params::hertz;
use crate::song::ModuleInstance;
use crate::ui::widgets::gear::{self, Key};
use crate::ui::widgets::{pick, picture};
use crate::ui::{Finger, Touch, UiCtx, touches};

const GAP: f32 = 0.1;
/// The band in hand, and with it its row of knobs (screen only).
const BAND: &str = "eq band";
/// What the window does besides: 0 nothing, or [`FIND`], [`CLASH`] (screen only).
const MODE: &str = "eq mode";
const FIND: usize = 1;
const CLASH: usize = 2;
/// The band a card begins with.
const FIRST: usize = 2;

const SHAPES: [&str; 4] = ["BELL", "LOW SHELF", "HIGH SHELF", "NOTCH"];
const SLOPES: [&str; 3] = ["12 DB", "24 DB", "48 DB"];

/// How many bars the window has, its reach up and down for the line (dB), and the sound's range (dB).
const BARS: usize = 170;
const REACH: f32 = 18.0;
const TOP: f32 = 20.0;
const BOTTOM: f32 = -48.0;
/// The line's points.
const POINTS: usize = 260;

pub(in crate::panels) fn panel() -> Panel {
    let rows = (0..e::BANDS).map(|b| {
        let cut = e::is_cut(b);
        let of = [
            ("FREQ", e::band(b, e::FREQ)),
            ("GAIN", e::band(b, e::GAIN)),
            ("WIDTH", e::band(b, e::WIDTH)),
            ("DYNAMIC", e::band(b, e::DYNAMIC)),
            ("MID - SIDE", e::band(b, e::SIDE)),
            ("OUT", e::OUT),
        ];
        let knobs = (0u32..).zip(of).map(|(k, (label, p))| {
            let id = 100 + 10 * b as u32 + k;
            // A cut takes all there is: no gain.
            if cut && label == "GAIN" {
                return spacer(id);
            }
            knob(id, label)
                .label_ink(Ink::TextMuted)
                .font(FontSize::Pt8)
                .ink(Ink::Channel)
                .value_text()
                .margins(0.05, 0.05, 0.0, 0.05)
                .p(p)
        });
        layer([hstack(knobs)]).show(Show::Flag(BAND, b))
    });
    let row = |id, draw: Draw, h: Size| display(id).draw(draw).h(h).margins(0.0, 0.0, GAP, 0.0);
    Panel::new(vstack([vstack([
        row(2, window, Size::Flex(1.0)),
        row(1, bands, Size::U(1.35)),
        layer(rows).h(Size::U(3.45)).margins(0.0, 0.0, GAP, 0.0),
        display(3).draw(foot).h(Size::U(1.45)),
    ])
    .margins(0.08, 0.12, -0.32, 0.12)]))
}

/// The tracks an EQ One of this rack can be held against: their ids and names. The rack lends them each frame.
pub(crate) fn lend_tracks(ctx: &Context, tracks: Vec<(i32, String)>) {
    ctx.data_mut(|d| d.insert_temp(Id::new("eq one tracks"), Arc::new(tracks)));
}

pub(super) fn tracks(ctx: &Context) -> Arc<Vec<(i32, String)>> {
    ctx.data(|d| d.get_temp(Id::new("eq one tracks")))
        .unwrap_or_default()
}

/// What the window heard so far.
#[derive(Default)]
struct Memory {
    finder: Finder,
    spots: Vec<Spot>,
    /// Both tracks' levels, slowly.
    own: Vec<f32>,
    other: Vec<f32>,
    clash: Option<Clash>,
    /// The band a finger holds, and its params as they were before.
    held: Option<(usize, [f32; e::PER_BAND])>,
    /// Two fingers closer and further, or one beside the points, move the window.
    view: View,
    pans: bool,
    spots_on: Vec<(u64, Pos2)>,
    spread: Option<(f32, f32)>,
}

/// What of the ten octaves the window shows: from where, and how much of them (0 … 1).
#[derive(Clone, Copy, Debug, PartialEq)]
struct View {
    from: f32,
    span: f32,
}

impl Default for View {
    fn default() -> Self {
        Self {
            from: 0.0,
            span: 1.0,
        }
    }
}

impl View {
    /// The narrowest: an octave and a quarter.
    const LEAST: f32 = 0.125;

    fn held(self) -> Self {
        let span = self.span.clamp(Self::LEAST, 1.0);
        Self {
            from: self.from.clamp(0.0, 1.0 - span),
            span,
        }
    }

    /// Where the place `t` of all ten octaves stands in the window (0 … 1 in it).
    fn of(self, t: f32) -> f32 {
        (t - self.from) / self.span
    }

    fn at(self, x: f32) -> f32 {
        self.from + x * self.span
    }

    fn near(self) -> bool {
        self.span < 0.999
    }

    /// So that `t` is in the window, not at its very edge.
    fn shows(self, t: f32) -> Self {
        let edge = 0.12 * self.span;
        let from = (self.from).min(t - edge).max(t + edge - self.span);
        Self { from, ..self }.held()
    }
}

/// How it was and how it is (A and B): the one that sounds, and the params of both. A stands still from when the card
/// was opened: the first thing one turns is B's, so that A is always the way back.
#[derive(Clone, Debug, PartialEq)]
pub struct Sides {
    now: usize,
    of: [Vec<f32>; 2],
}

impl Sides {
    /// Takes in what `params` are now.
    fn hear(kept: &mut Option<Self>, params: &[f32]) -> usize {
        let sides = kept.get_or_insert_with(|| Self {
            now: 0,
            of: [params.to_vec(), params.to_vec()],
        });
        if sides.of[sides.now] != params {
            if sides.of[0] == sides.of[1] {
                sides.now = 1;
            }
            sides.of[sides.now] = params.to_vec();
        }
        sides.now
    }

    /// Lets side `to` sound, and says which params that moved.
    fn turn(&mut self, to: usize, params: &mut [f32]) -> Vec<usize> {
        self.now = to;
        let moved = (0..params.len()).filter(|&i| params[i] != self.of[to][i]);
        let moved: Vec<usize> = moved.collect();
        params.copy_from_slice(&self.of[to]);
        moved
    }
}

fn memory(ui: &Ui, instance_id: i32) -> Arc<Mutex<Memory>> {
    let id = ui.id().with(("eq one", instance_id));
    ui.data_mut(|d| d.get_temp_mut_or_default::<Arc<Mutex<Memory>>>(id).clone())
}

fn in_hand(st: &mut PanelState) -> usize {
    (*st.flags.entry(BAND).or_insert(FIRST)).min(e::BANDS - 1)
}

fn on(p: &[f32], b: usize) -> bool {
    p[e::band(b, e::ON)] >= 0.5
}

/// A band that does nothing yet and can become a bell: the one in hand before the others.
fn free(p: &[f32], hand: usize) -> Option<usize> {
    let idle = |&b: &usize| !e::is_cut(b) && (!on(p, b) || p[e::band(b, e::GAIN)] == 0.5);
    [hand, 2, 3, 1, 4].into_iter().find(idle)
}

/// Makes band `b` a bell and says which params that moved.
fn bell(p: &mut [f32], b: usize, hz: f32, db: f32, octaves: f32, keyed: bool) -> Vec<usize> {
    let set = [
        (e::ON, 1.0),
        (e::SHAPE, 0.0),
        (e::FREQ, e::freq_value(hz)),
        (e::GAIN, e::gain_value(db)),
        (e::WIDTH, e::width_value(octaves)),
        (e::DYNAMIC, f32::from(u8::from(keyed))),
        (e::SIDE, 0.5),
        (e::KEYED, f32::from(u8::from(keyed))),
    ];
    (set.into_iter())
        .map(|(k, v)| {
            p[e::band(b, k)] = v;
            e::band(b, k)
        })
        .collect()
}

fn bands(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    r: Rect,
    module: &mut ModuleInstance,
    st: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let hand = in_hand(st);
    let keys = [0, 1, 2, 3, 4, 5].map(|k| Key::new("", (k == hand).then_some(ink)));
    let tapped = gear::rail(ui, cx, id, r, &keys).tapped;
    let (w, m) = (r.width() / e::BANDS as f32, cx.m);
    for b in 0..e::BANDS {
        let p = &module.params;
        let middle = pos2(r.left() + w * (b as f32 + 0.5), r.center().y);
        let c = match (b == hand, on(p, b)) {
            (true, _) => picture::bright(ink),
            (_, true) => gear::ink(cx, 0.85),
            _ => gear::ink(cx, 0.4),
        };
        // Its number, as on its ring, and its form.
        let at = Rect::from_center_size(middle - vec2(m.u(0.42), 0.0), vec2(m.u(0.7), m.u(0.9)));
        let number = (b + 1).to_string();
        gear::label(ui.painter(), cx, at, Align2::CENTER_CENTER, &number, 10, c);
        let at = Rect::from_center_size(middle + vec2(m.u(0.32), 0.0), vec2(m.u(0.8), m.u(0.36)));
        let form = form(p, b).map(|[x, y]| at.min + vec2(x, 1.0 - y) * at.size());
        (ui.painter()).add(gear::wire(
            form.collect(),
            1.1 * m.t(),
            c.gamma_multiply(0.85),
        ));
        if on(p, b) {
            let at = pos2(middle.x, r.top() + m.u(0.27));
            ui.painter().circle_filled(at, m.u(0.07), ink);
        }
    }
    let Some(b) = tapped else {
        return Vec::new();
    };
    crate::haptics::fine(ui.ctx());
    st.flags.insert(BAND, b);
    {
        let memory = memory(ui, module.instance_id);
        let mut memory = memory.lock().unwrap_or_else(|m| m.into_inner());
        memory.view = memory.view.shows(module.params[e::band(b, e::FREQ)]);
    }
    // The one in hand is switched on and off; one that is off comes on as it is taken.
    let switch = e::band(b, e::ON);
    if b != hand && on(&module.params, b) {
        return Vec::new();
    }
    module.params[switch] = if on(&module.params, b) { 0.0 } else { 1.0 };
    vec![switch]
}

/// Band `b`'s form in small: points in a room of 1 by 1.
fn form(p: &[f32], b: usize) -> impl Iterator<Item = [f32; 2]> {
    let (shape, up) = (
        e::shape_of(b, p[e::band(b, e::SHAPE)]),
        p[e::band(b, e::GAIN)] >= 0.5,
    );
    let rise = |t: f32| t * t * (3.0 - 2.0 * t);
    let step = move |x: f32, at: f32| rise(((x - at) / 0.45 + 0.5).clamp(0.0, 1.0));
    (0..=24).map(move |k| {
        let x = k as f32 / 24.0;
        let y = match (b, shape) {
            (e::LOW_CUT, _) => step(x, 0.25),
            (e::HIGH_CUT, _) => 1.0 - step(x, 0.75),
            (_, e::LOW_SHELF) => 1.0 - step(x, 0.5),
            (_, e::HIGH_SHELF) => step(x, 0.5),
            (_, e::NOTCH) => 1.0 - (-((x - 0.5) / 0.09).powi(2)).exp(),
            _ => (-((x - 0.5) / 0.2).powi(2)).exp(),
        };
        let turned = !e::is_cut(b) && shape != e::NOTCH && !up;
        [x, if turned { 1.0 - y } else { y }]
    })
}

fn foot(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    r: Rect,
    module: &mut ModuleInstance,
    st: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let gap = cx.m.u(GAP);
    let room = r.width() - 3.0 * gap;
    let mut left = r.left();
    let [field, middle, act, sides] = [0.235, 0.405, 0.215, 0.145].map(|share| {
        let part = Rect::from_x_y_ranges(left..=left + share * room, r.y_range());
        left = part.right() + gap;
        part
    });
    let hand = in_hand(st);
    let mode = st.flags.get(MODE).copied().unwrap_or(0);
    let mut changed = Vec::new();

    if mode == CLASH {
        let tracks = tracks(ui.ctx());
        let names: Vec<String> = std::iter::once("OFF".to_owned())
            .chain(tracks.iter().map(|t| t.1.to_uppercase()))
            .collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let now = (module.sidechain)
            .and_then(|id| tracks.iter().position(|t| t.0 == id))
            .map_or(0, |k| k + 1);
        let at = (id.with("against"), field);
        if let Some(k) = pick::pick(ui, cx, at, "AGAINST", &names, now, ink) {
            module.sidechain = k.checked_sub(1).map(|k| tracks[k].0);
        }
    } else {
        let names: &[&str] = if e::is_cut(hand) { &SLOPES } else { &SHAPES };
        let p = e::band(hand, e::SHAPE);
        let now = e::shape_of(hand, module.params[p]);
        let cap = if e::is_cut(hand) { "SLOPE" } else { "SHAPE" };
        let at = (id.with("shape"), field);
        if let Some(k) = pick::pick(ui, cx, at, cap, names, now, ink) {
            module.params[p] = k as f32 / (names.len() - 1) as f32;
            changed.push(p);
        }
    }

    let listens = st.settings.get(&e::LISTEN).is_some_and(|v| *v > 0.0);
    let lit = |on: bool| on.then_some(ink);
    let keys = [
        Key::new("LISTEN", lit(listens)),
        Key::new("FIND", lit(mode == FIND)),
        Key::new("CLASH", lit(mode == CLASH)),
    ];
    let mut listen = listens;
    match gear::rail(ui, cx, id.with("help"), middle, &keys).tapped {
        Some(0) => listen = !listens,
        Some(k) => _ = st.flags.insert(MODE, if mode == k { 0 } else { k }),
        None => {}
    }
    // It goes along with the band in hand.
    let heard = if listen { (hand + 1) as f32 } else { 0.0 };
    if st.settings.get(&e::LISTEN) != Some(&heard) {
        st.settings.insert(e::LISTEN, heard);
    }

    let memory = memory(ui, module.instance_id);
    let mut memory = memory.lock().unwrap_or_else(|m| m.into_inner());
    let free = free(&module.params, hand);
    let spot = memory.spots.first().copied().filter(|_| free.is_some());
    let way = memory.clash.filter(|_| free.is_some());
    let (word, light, works) = match mode {
        FIND => match spot {
            Some(s) => (format!("FIX {}", short(s.hz)), None, true),
            None => ("FIX".to_owned(), None, false),
        },
        CLASH => ("MAKE ROOM".to_owned(), None, way.is_some()),
        _ => {
            let same = module.params[e::SAME_LEVEL] >= 0.5;
            ("SAME LEVEL".to_owned(), lit(same), true)
        }
    };
    let key = [Key::new(&word, light)];
    let tapped = ui
        .add_enabled_ui(works, |ui| {
            gear::rail(ui, cx, id.with("act"), act, &key).tapped
        })
        .inner;
    if tapped.is_some() && works {
        crate::haptics::strong(ui.ctx());
        match (mode, free) {
            (FIND, Some(b)) => {
                if let Some(s) = spot {
                    let db = -(0.8 * s.over).clamp(3.0, 12.0);
                    changed.extend(bell(&mut module.params, b, s.hz, db, 0.25, false));
                    st.flags.insert(BAND, b);
                    // What is left is heard anew.
                    (memory.finder, memory.spots) = Default::default();
                }
            }
            (CLASH, Some(b)) => {
                if let Some(c) = way {
                    let (hz, wide) = c.middle();
                    let wide = wide.clamp(0.5, 2.0);
                    changed.extend(bell(&mut module.params, b, hz, -6.0, wide, true));
                    st.flags.insert(BAND, b);
                }
            }
            _ => {
                let p = &mut module.params[e::SAME_LEVEL];
                *p = if *p >= 0.5 { 0.0 } else { 1.0 };
                changed.push(e::SAME_LEVEL);
            }
        }
    } else if tapped.is_none() && !works {
        let veil = gear::shade(cx, -0.5).gamma_multiply(0.45);
        ui.painter()
            .rect_filled(act.shrink(cx.m.u(0.07)), cx.m.u(0.2), veil);
    }

    // How it was, and how it is.
    let now = Sides::hear(&mut st.sides, &module.params);
    let keys = [0, 1].map(|k| Key::new(["A", "B"][k], lit(k == now)));
    if let Some(k) = gear::rail(ui, cx, id.with("sides"), sides, &keys).tapped
        && let Some(sides) = st.sides.as_mut().filter(|s| s.now != k)
    {
        crate::haptics::fine(ui.ctx());
        changed.extend(sides.turn(k, &mut module.params));
    }
    changed
}

/// A pitch in few letters.
fn short(hz: f32) -> String {
    match hz {
        h if h < 1000.0 => format!("{h:.0}"),
        h => format!("{:.1}K", h / 1000.0),
    }
}

fn pitch(t: f32) -> f32 {
    20.0 * 1000.0_f32.powf(t)
}

fn height(db: f32) -> f32 {
    ((db - BOTTOM) / (TOP - BOTTOM)).clamp(0.0, 1.0)
}

fn window(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    r: Rect,
    module: &mut ModuleInstance,
    st: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let m = cx.m;
    let (hole, groove) = shown::rooms(cx, r);
    let f = shown::field(cx, hole);
    let high = |db: f32| f.center().y - (db / REACH).clamp(-1.0, 1.0) * 0.48 * f.height();
    let rate = match crate::panels::sample_rate(ui) {
        r if r > 0.0 => r,
        _ => 48_000.0,
    };
    let memory = memory(ui, module.instance_id);
    let mut memory = memory.lock().unwrap_or_else(|m| m.into_inner());

    // The fingers.
    let mut changed = Vec::new();
    ui.interact(r, id, Sense::click_and_drag());
    if zoom(ui, &mut memory, id, f)
        && let Some((b, was)) = memory.held.take()
    {
        // Two fingers hold the window, and what the first one moved on its way goes back.
        let of = e::band(b, 0)..e::band(b, 0) + e::PER_BAND;
        module.params[of.clone()].copy_from_slice(&was);
        changed.extend(of);
    }
    let pinched = memory.spread.is_some();
    let line = e::Curve::new(&module.params, rate, None, 0, &[1.0; e::BANDS]);
    let place = |view: View, hz: f32| f.left() + view.of(shown::place(hz)) * f.width();
    // Where a band's ring stands; none that lies beside the window.
    let point = |view: View, p: &[f32], b: usize| {
        let hz = e::hz(p[e::band(b, e::FREQ)]);
        let x = place(view, hz);
        let there = !view.near() || (f.left()..=f.right()).contains(&x);
        there.then(|| {
            pos2(
                x.clamp(f.left() + m.u(0.3), f.right() - m.u(0.3)),
                high(line.db(hz)).clamp(f.top() + m.u(0.26), f.bottom() - m.u(0.26)),
            )
        })
    };
    for touch in touches(ui, id) {
        match touch {
            _ if pinched => {}
            Touch::Press(at) => {
                let (p, view) = (&module.params, memory.view);
                let near = (0..e::BANDS)
                    .filter(|b| on(p, *b))
                    .filter_map(|b| Some((b, point(view, p, b)?.distance(at))))
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    // Close up, a finger beside the rings moves the window.
                    .filter(|(_, far)| !view.near() || *far < m.u(1.1));
                memory.pans = near.is_none();
                if let Some((b, _)) = near {
                    let of = e::band(b, 0);
                    memory.held = Some((b, std::array::from_fn(|k| p[of + k])));
                    st.flags.insert(BAND, b);
                    crate::haptics::play(ui.ctx(), crate::haptics::Kind::DragStart);
                }
            }
            Touch::Drag(_, by) => {
                let span = memory.view.span;
                let Some((b, _)) = memory.held else {
                    if memory.pans && memory.view.near() {
                        memory.view.from -= by.x / f.width() * span;
                        memory.view = memory.view.held();
                    }
                    continue;
                };
                let (freq, gain, width) = (
                    e::band(b, e::FREQ),
                    e::band(b, e::GAIN),
                    e::band(b, e::WIDTH),
                );
                let p = &mut module.params;
                p[freq] = (p[freq] + span * by.x / f.width()).clamp(0.0, 1.0);
                // Up and down a cut gets its hump, which is all it has besides.
                let other = if e::is_cut(b) { width } else { gain };
                p[other] = (p[other] - by.y / (0.96 * f.height())).clamp(0.0, 1.0);
                changed.extend([freq, other]);
            }
            Touch::Release { double, .. } => {
                if double && memory.held.is_none() && memory.view.near() {
                    memory.view = View::default();
                    crate::haptics::fine(ui.ctx());
                }
                if let (true, Some((b, _))) = (double, memory.held) {
                    // Nothing of it any more, where it stands.
                    let (p, v) = match e::is_cut(b) {
                        true => (e::ON, 0.0),
                        false => (e::GAIN, 0.5),
                    };
                    module.params[e::band(b, p)] = v;
                    changed.push(e::band(b, p));
                    crate::haptics::fine(ui.ctx());
                }
                memory.held = None;
            }
        }
    }
    if ui.input(crate::ui::focus_lost) || !ui.input(|i| i.pointer.any_down() || i.any_touches()) {
        memory.held = None;
    }
    let view = memory.view;
    #[cfg(test)]
    ui.data_mut(|d| d.insert_temp(Id::new("eq one view"), view));
    let across = |hz: f32| place(view, hz);
    let hand = in_hand(st);
    let mode = st.flags.get(MODE).copied().unwrap_or(0);

    // The sound.
    ear::look();
    let slab = crate::panels::live_analysis_fast(ui, module.instance_id);
    let works = module.params[0] >= 0.5;
    let own = slab.as_deref().and_then(view::own).filter(|_| works);
    let own = own.filter(|h| shown::sounding(Some(h)).is_some());
    let other = (slab.as_deref().and_then(view::other)).filter(|_| mode == CLASH);
    let moved = (slab.as_deref().and_then(view::moved)).filter(|_| own.is_some());
    let dt = ui.input(|i| i.stable_dt).min(0.1);
    listen(&mut memory, mode, own.as_ref(), other.as_ref(), dt);

    shown::display(ui, cx, r);
    let p = ui.painter().clone();
    grid(&p, cx, f, view, across, high);
    let glass = gear::shade(cx, -0.6);
    let slate = gear::mix(picture::slate(cx), Color32::from_rgb(150, 172, 196), 0.2);
    let red = gear::hue(crate::theme::Tint::Red);
    let step = f.width() / BARS as f32;
    let y = |v: f32| f.bottom() - v * f.height();
    let mut bars = picture::Bars::default();
    let both = match mode == CLASH && memory.clash.is_some() {
        true => overlap(&memory.own, &memory.other),
        false => Vec::new(),
    };
    for k in 0..BARS {
        let (lo, hi) = (
            pitch(view.at(k as f32 / BARS as f32)),
            pitch(view.at((k + 1) as f32 / BARS as f32)),
        );
        let x = f.left() + step * k as f32;
        let mut bar = |a: f32, b: f32, c: Color32| {
            if b > a {
                let r = Rect::from_x_y_ranges(x..=x + 0.68 * step, y(b)..=y(a));
                bars.add(r, c, c);
            }
        };
        let [came, goes] = match &own {
            Some(h) => shown::loudness(h, lo, hi).map(height),
            None => [0.0; 2],
        };
        bar(0.0, came.min(goes).max(0.006), gear::mix(glass, ink, 0.6));
        if mode != CLASH {
            bar(goes, came, gear::mix(glass, slate, 0.75));
            bar(came, goes, picture::bright(ink));
            continue;
        }
        bar(came, goes, gear::mix(glass, ink, 0.6));
        let Some(other) = &other else { continue };
        let there = height(shown::loudness(other, lo, hi)[0]);
        bar(goes, there, gear::mix(glass, slate, 0.6));
        let i = (view.at((k as f32 + 0.5) / BARS as f32) * ear::BANDS as f32) as usize;
        if both.get(i).is_some_and(|v| *v > 0.25) {
            bar(0.0, there.min(goes), gear::mix(red, Color32::WHITE, 0.12));
            let mark = groove.top() + m.u(0.02)..=groove.top() + m.u(0.12);
            p.rect_filled(Rect::from_x_y_ranges(x..=x + step, mark), 0.0, red);
        }
    }
    bars.paint(&p);

    // The lines: how it is set, quietly, where DYNAMIC holds some of it back, and what is at work now.
    let now = super::wavetable_osc::live_params(ui, module, st);
    let wire = |channel: usize, moved: &[f32; e::BANDS], wide: f32, c: Color32| {
        let line = e::Curve::new(&now, rate, None, channel, moved);
        let points = (0..=POINTS).filter_map(|k| {
            let t = k as f32 / POINTS as f32;
            let db = line.db(pitch(view.at(t)));
            (db > -1.1 * REACH).then(|| pos2(f.left() + t * f.width(), high(db)))
        });
        p.add(gear::wire(points.collect(), wide * m.t(), c));
    };
    let all = [1.0; e::BANDS];
    let strong = if works { 240 } else { 90 };
    let sided = (0..e::BANDS).any(|b| on(&now, b) && now[e::band(b, e::SIDE)] != 0.5);
    if sided {
        wire(1, &all, 0.8, gear::mix(slate, Color32::WHITE, 0.25));
    }
    if moved.is_some_and(|m| m != all) {
        wire(0, &all, 0.7, Color32::from_white_alpha(80));
    }
    wire(
        0,
        &moved.unwrap_or(all),
        1.1,
        Color32::from_white_alpha(strong),
    );

    // The scale, and the cap of the band in hand in it.
    let here = across(e::hz(module.params[e::band(hand, e::FREQ)]));
    let stands = on(&module.params, hand) && f.x_range().expand(1.0).contains(here);
    for (hz, word) in marks(view) {
        if (across(hz) - here).abs() > m.u(0.9) || !stands {
            let c = Color32::from_white_alpha(if hz == 1000.0 { 235 } else { 160 });
            shown::mark(ui, cx, across(hz), groove, word, c);
        }
    }
    if stands {
        let size = vec2(m.u(0.34), groove.height() - m.u(0.1));
        let cap = Rect::from_center_size(pos2(here, groove.center().y), size);
        gear::cap(&p, cx, cap);
        let mark = Rect::from_center_size(cap.center(), vec2(m.u(0.06), m.u(0.28)));
        p.rect_filled(mark, 1.0, ink);
    }
    let order = (0..e::BANDS).filter(|b| *b != hand).chain([hand]);
    for b in order.filter(|b| on(&module.params, *b)) {
        if let Some(at) = point(view, &module.params, b) {
            ring(&p, cx, f, at, b, (b == hand).then_some(groove.top()), ink);
        }
    }

    if mode == FIND {
        let text = match own.is_some() {
            true if memory.finder.knows() => "NOTHING STANDS OUT",
            true => "LISTENING",
            false => "PLAY TO FIND",
        };
        if memory.spots.is_empty() {
            tag(
                &p,
                cx,
                f,
                f.center().x,
                text,
                Color32::from_white_alpha(200),
            );
        }
        let shown = |s: &&Spot| f.x_range().contains(across(s.hz));
        for (k, spot) in memory.spots.iter().filter(shown).enumerate() {
            let x = across(spot.hz);
            let bright = if k == 0 { 150 } else { 70 };
            let w = 0.5 * m.t();
            let pole = Rect::from_x_y_ranges(x - w..=x + w, f.top() + m.u(0.5)..=f.bottom());
            p.rect_filled(pole, 0.0, Color32::from_white_alpha(bright));
            let text = format!("{}  +{:.0}", short(spot.hz), spot.over);
            let c = Color32::from_white_alpha(if k == 0 { 255 } else { 180 });
            tag(&p, cx, f, x, &text, c);
        }
    }
    if mode == CLASH {
        let name = tracks(ui.ctx())
            .iter()
            .find(|t| Some(t.0) == module.sidechain)
            .map(|t| t.1.to_uppercase());
        let text = match (name, memory.clash) {
            (None, _) => "CHOOSE A TRACK".to_owned(),
            (Some(_), None) if own.is_none() => "PLAY TO COMPARE".to_owned(),
            (Some(n), None) => format!("FREE OF {n}"),
            (Some(n), Some(c)) => format!("{n}  {} - {} HZ", short(c.low), short(c.high)),
        };
        let x = memory.clash.map_or(f.center().x, |c| across(c.middle().0));
        tag(&p, cx, f, x, &text, Color32::WHITE);
    }
    if let (Some((b, _)), 0) = (memory.held, mode) {
        let of = |k: usize| module.params[e::band(b, k)];
        let hz = hertz(e::hz(of(e::FREQ))).to_uppercase();
        let text = match e::is_cut(b) {
            true => format!("{}   {hz}", b + 1),
            false => format!("{}   {hz}   {:+.1} DB", b + 1, e::gain_db(of(e::GAIN))),
        };
        tag(&p, cx, f, here, &text, Color32::WHITE);
    }
    changed
}

/// Takes in what is heard now.
fn listen(
    memory: &mut Memory,
    mode: usize,
    own: Option<&ear::Heard>,
    other: Option<&ear::Heard>,
    dt: f32,
) {
    let side = |h: &ear::Heard, k: usize| h.levels.iter().map(|l| l[k]).collect::<Vec<f32>>();
    if mode == FIND {
        if let Some(h) = own {
            memory.finder.hear(&side(h, 1), dt);
            memory.spots = memory.finder.spots();
        }
    } else if !memory.spots.is_empty() || memory.finder.knows() {
        (memory.finder, memory.spots) = Default::default();
    }
    if mode != CLASH {
        memory.own.clear();
        memory.other.clear();
        memory.clash = None;
        return;
    }
    // Up at once, down slowly: a kick and a bass that take turns are in each other's way too.
    let slow = |kept: &mut Vec<f32>, now: Vec<f32>| {
        kept.resize(now.len(), ear::QUIET);
        for (k, n) in kept.iter_mut().zip(now) {
            *k = n.max(*k - 12.0 * dt);
        }
    };
    if let (Some(a), Some(b)) = (own, other) {
        slow(&mut memory.own, side(a, 1));
        slow(&mut memory.other, side(b, 0));
        memory.clash = clash(&overlap(&memory.own, &memory.other));
    }
}

fn grid(
    p: &eframe::egui::Painter,
    cx: &UiCtx,
    f: Rect,
    view: View,
    across: impl Fn(f32) -> f32,
    high: impl Fn(f32) -> f32,
) {
    let thin = 0.6 * cx.m.t();
    for (hz, _) in marks(view) {
        let tens = [100.0, 1000.0, 10_000.0].contains(&hz);
        let c = gear::ink(cx, if tens { 0.13 } else { 0.06 });
        let r = Rect::from_center_size(pos2(across(hz), f.center().y), vec2(thin, f.height()));
        p.rect_filled(r, 0.0, c);
    }
    for db in [-12.0, -6.0, 0.0, 6.0, 12.0] {
        let c = gear::ink(cx, if db == 0.0 { 0.22 } else { 0.06 });
        let r = Rect::from_center_size(pos2(f.center().x, high(db)), vec2(f.width(), thin));
        p.rect_filled(r, 0.0, c);
    }
}

/// The ring of band `b`, with its number over it, or under it where there is no room: the line goes through it and is seen
/// (owner, 1.1.). The one in `hand` is wider and stands on the scale.
fn ring(
    p: &eframe::egui::Painter,
    cx: &UiCtx,
    f: Rect,
    at: Pos2,
    b: usize,
    hand: Option<f32>,
    ink: Color32,
) {
    let m = cx.m;
    let round = m.u(if hand.is_some() { 0.26 } else { 0.2 });
    let c = match hand {
        Some(_) => picture::bright(ink),
        None => gear::mix(ink, Color32::WHITE, 0.25),
    };
    if let Some(foot) = hand {
        let w = 0.35 * m.t();
        let pole = Rect::from_x_y_ranges(at.x - w..=at.x + w, at.y + round..=foot);
        p.rect_filled(pole, 0.0, ink);
    }
    // A fine line (owner, 1.1.) with a breath of dark at its sides, by which it is seen on the bars as well.
    let wide = m.t() * if hand.is_some() { 0.75 } else { 0.5 };
    p.circle_stroke(
        at,
        round,
        Stroke::new(wide + 0.9 * m.t(), Color32::from_black_alpha(120)),
    );
    p.circle_stroke(at, round, Stroke::new(wide, c));
    let up = at.y - round - m.u(0.34);
    let y = if up > f.top() + m.u(0.16) {
        up
    } else {
        at.y + round + m.u(0.34)
    };
    let room = Rect::from_center_size(pos2(at.x, y), vec2(m.u(0.42), m.u(0.44)));
    p.rect_filled(room, m.u(0.1), Color32::from_black_alpha(90));
    let c = if hand.is_some() { Color32::WHITE } else { c };
    gear::label(
        p,
        cx,
        room.expand(m.u(0.1)),
        Align2::CENTER_CENTER,
        &(b + 1).to_string(),
        8,
        c,
    );
}

/// The pitches the scale names: more of them from close up.
fn marks(view: View) -> impl Iterator<Item = (f32, &'static str)> {
    const MORE: [(f32, &str); 11] = [
        (30.0, "30"),
        (70.0, "70"),
        (150.0, "150"),
        (300.0, "300"),
        (700.0, "700"),
        (1500.0, "1.5K"),
        (3000.0, "3K"),
        (4000.0, "4K"),
        (7000.0, "7K"),
        (14_000.0, "14K"),
        (400.0, "400"),
    ];
    let more = MORE.into_iter().filter(move |_| view.span < 0.55);
    let inside = move |hz: f32| (0.02..0.98).contains(&view.of(shown::place(hz)));
    (shown::MARKS.into_iter().chain(more)).filter(move |(hz, _)| !view.near() || inside(*hz))
}

/// Two fingers on the window bring it closer and further and move it; whether they just began to.
fn zoom(ui: &Ui, memory: &mut Memory, id: Id, f: Rect) -> bool {
    for step in crate::ui::fingers_on(ui, |w| w == id) {
        match step {
            Finger::Down(n, p) => memory.spots_on.push((n, p)),
            Finger::Move(n, p) => (memory.spots_on.iter_mut())
                .filter(|s| s.0 == n)
                .for_each(|s| s.1 = p),
            Finger::Up(n, _) => memory.spots_on.retain(|s| s.0 != n),
        }
    }
    if ui.input(crate::ui::focus_lost) || !ui.input(|i| i.pointer.any_down() || i.any_touches()) {
        memory.spots_on.clear();
    }
    let [(_, a), (_, b), ..] = memory.spots_on[..] else {
        // The finger that stays moves nothing until it lifts.
        if memory.spots_on.is_empty() {
            memory.spread = None;
        }
        return false;
    };
    let share = |x: f32| (x - f.left()) / f.width();
    let now = (
        (a.x - b.x).abs().max(0.08 * f.width()),
        share(0.5 * (a.x + b.x)),
    );
    let began = memory.spread.is_none();
    let (wide, middle) = memory.spread.replace(now).unwrap_or(now);
    // What was between the fingers stays there.
    let under = memory.view.at(middle);
    let span = (memory.view.span * wide / now.0).clamp(View::LEAST, 1.0);
    memory.view = View {
        from: under - now.1 * span,
        span,
    }
    .held();
    began
}

/// A word on a dark ground at the window's top, over `x` as far as there is room.
fn tag(p: &eframe::egui::Painter, cx: &UiCtx, f: Rect, x: f32, text: &str, c: Color32) {
    let m = cx.m;
    let w = gear::width(p, cx, text, 7.0) + m.u(0.5);
    let half = (0.5 * w).min(0.5 * f.width());
    let at = pos2(
        x.clamp(f.left() + half, f.right() - half),
        f.top() + m.u(0.25),
    );
    let r = Rect::from_center_size(at, vec2(w, m.u(0.56)));
    p.rect_filled(r, m.u(0.12), Color32::from_black_alpha(200));
    gear::label(p, cx, r, Align2::CENTER_CENTER, text, 7, c);
}

/// The small window of a track's equalizer in the mixer: its line and its sound; `None` while it was never opened.
pub(crate) fn small(
    ui: &Ui,
    cx: &UiCtx,
    r: Rect,
    module: Option<&ModuleInstance>,
    slab: Option<&[f32]>,
    ink: Color32,
) {
    const N: usize = 26;
    let m = cx.m;
    let p = ui.painter();
    gear::glass(p, cx, r, m.u(0.16));
    let f = r.shrink2(vec2(m.u(0.16), m.u(0.14)));
    let works = module.is_some_and(|e| e.params[0] >= 0.5);
    let glass = gear::shade(cx, -0.6);
    if works {
        ear::look_from_afar();
        if let Some(h) = slab
            .and_then(view::own)
            .filter(|h| shown::sounding(Some(h)).is_some())
        {
            let step = f.width() / N as f32;
            let c = gear::mix(glass, ink, 0.45);
            let mut bars = picture::Bars::default();
            for k in 0..N {
                let at = |k: usize| pitch(k as f32 / N as f32);
                let v = height(shown::loudness(&h, at(k), at(k + 1))[1]);
                let x = f.left() + step * k as f32;
                let y = f.bottom() - v * f.height()..=f.bottom();
                bars.add(Rect::from_x_y_ranges(x..=x + 0.7 * step, y), c, c);
            }
            bars.paint(p);
        }
    }
    let y = |db: f32| f.center().y - (db / REACH).clamp(-1.0, 1.0) * 0.5 * f.height();
    let line = match module.filter(|_| works) {
        Some(e) => {
            let line = e::Curve::new(&e.params, 48_000.0, None, 0, &[1.0; e::BANDS]);
            (0..=64)
                .map(|k| k as f32 / 64.0)
                .map(|t| pos2(f.left() + t * f.width(), y(line.db(pitch(t)))))
                .collect()
        }
        None => vec![pos2(f.left(), y(0.0)), pos2(f.right(), y(0.0))],
    };
    let c = match works {
        true => picture::bright(ink),
        false => gear::ink(cx, 0.28),
    };
    p.add(gear::wire(line, 1.4 * m.t(), c));
}

#[cfg(test)]
mod tests;
