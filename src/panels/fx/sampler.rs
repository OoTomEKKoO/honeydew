//! The Sampler panel (type 1018), as high as every other module: the window ([`window`]) with the sound as this way of
//! playing has it, a row of pages with the field MODE, one row of six knobs, and one of a field and five keys. All of it is
//! always at the same place; a page changes what the knobs and the keys are.
//!
//! What is set for a slice is no param: it lies in the module's `CSTM` with the markers
//! ([`crate::audio_engine::slicer_data`]), as the Slicer's, and [`slices::follow`] carries it to the knobs and back. A song
//! with more sounds than one (zones) plays them all; the window shows the first.

use eframe::egui::{Color32, Id, Rect, Sense, Ui, vec2};
use honeydew_audio::sampler as s;

use crate::metrics::FontSize;
use crate::panels::build::*;
use crate::panels::{Ink, PanelState, flag};
use crate::song::ModuleInstance;
use crate::ui::widgets::gear::{self, Key};
use crate::ui::widgets::pick;
use crate::ui::{Touch, UiCtx, touches};

pub(in crate::panels) mod slices;
mod window;

/// The rows under the window, in U.
const PAGES_H: f32 = 1.4;
const KNOBS_H: f32 = 3.35;
const KEYS_H: f32 = 1.45;
const GAP: f32 = 0.1;
/// How far the last row goes into the card's lower rim, which nothing else needs.
const BELOW: f32 = 0.32;

/// The card's height in U: one block.
pub const HEIGHT: f32 = crate::panels::BLOCK;

/// LOAD: the name was tapped, and the rack opens the browser. STEP: an arrow beside it, back (0) or on (1).
pub const LOAD: &str = "sampler load";
pub const STEP: &str = "sampler step";
/// The page that is open ([`PAGES`]), and which half of it where it has two (screen only).
pub const PAGE: &str = "sampler page";
const HALF: &str = "sampler half";
/// START, END and the cuts are free of the beat (screen only).
const FREE: &str = "sampler free";
/// The window's id in the panel.
const WINDOW: u32 = 2;

const PAGES: [&str; 6] = ["PLAY", "FORM", "PITCH", "FILTER", "VOL ENV", "SLICE"];
const PLAY: usize = 0;
const FORM: usize = 1;
const PITCH: usize = 2;
const FILTER: usize = 3;
const AMP: usize = 4;
const SLICE: usize = 5;

/// The ways to play, in the order of the list. TEXTURE is only in the list of a song that plays it: GRAINS does all of it.
const WAYS: [(&str, usize); 5] = [
    ("SAMPLE", s::REPITCH),
    ("CYCLES", s::CYCLES),
    ("SPECTRAL", s::SPECTRAL),
    ("GRAINS", s::GRAINS),
    ("TEXTURE", s::TEXTURE),
];

fn page_of(state: &PanelState) -> usize {
    let page = state.flags.get(PAGE).copied().unwrap_or(0);
    page.min(PAGES.len() - 1)
}

fn half_of(state: &PanelState) -> usize {
    state.flags.get(HALF).copied().unwrap_or(0)
}

fn knob_cell(id: u32, label: &'static str) -> Part {
    knob(id, label)
        .label_ink(Ink::TextMuted)
        .font(FontSize::Pt8)
        .ink(Ink::Channel)
        .value_text()
        .margins(0.05, 0.05, 0.0, 0.05)
}

type Dials = &'static [(&'static str, usize)];

fn knobs(base: u32, of: Dials) -> Part {
    hstack((0u32..).zip(of).map(|(k, &(label, param))| {
        let part = knob_cell(base + k, label).p(param);
        match param {
            s::X_SHIFT => part.value_fn(|v| format!("{:+.0} Hz", s::shift_hz(v))),
            s::X_STRETCH => part.value_fn(|v| match s::stretch_times(v) {
                x if x < 9.95 => format!("{x:.1} x"),
                x => format!("{x:.0} x"),
            }),
            s::C_SCAN | s::G_SCAN | s::X_SCAN => part.value_fn(|v| match s::scan_speed(v) {
                0.0 => "0 %".to_owned(),
                x => format!("{:+.0} %", 100.0 * x),
            }),
            s::X_RELEASE => part.value_fn(|v| match s::space_seconds(v) {
                0.0 => "0".to_owned(),
                t if t < 1.0 => format!("{:.0} ms", 1000.0 * t),
                t => format!("{t:.1} s"),
            }),
            s::C_UNISON => part.value_fn(|v| s::unison(v).to_string()),
            _ => part,
        }
    }))
}

/// FORM of GRAINS and SPECTRAL has a page more: what is done to all that sounds (TONE, SPACE).
const TONE: Dials = &[
    ("FILTER", s::G_COLOR),
    ("EVEN", s::G_EVEN),
    ("SWARM", s::G_SWARM),
    ("FEEDBACK", s::G_FEEDBACK),
    ("FORMANT", s::G_FORMANT),
];
const SPACE: Dials = &[
    ("LIFE", s::X_LIFE),
    ("RELEASE", s::X_RELEASE),
    ("DELAY", s::X_DELAY),
    ("LOW / HIGH", s::X_TILT),
    ("FEEDBACK", s::X_FEEDBACK),
];

/// The knobs of GRAINS on PLAY; the fourth is the one its DENSITY means: how many grains there are, how many lie over each
/// other, or, where the key counts them, the tone's colour.
const fn grains_play(fourth: (&'static str, usize)) -> [(&'static str, usize); 6] {
    [
        ("POSITION", s::G_POSITION),
        ("SCAN", s::G_SCAN),
        ("SIZE", s::G_SIZE),
        fourth,
        ("SPRAY", s::G_SPREAD),
        ("PITCH RND", s::G_PITCH),
    ]
}
const COUNTED: [(&str, usize); 6] = grains_play(("DENSITY", s::DENSITY));
const PACKED: [(&str, usize); 6] = grains_play(("OVERLAP", s::G_OVERLAP));
const KEYED: [(&str, usize); 6] = grains_play(("FORMANT", s::G_FORMANT));

/// The knobs of each way to play: on PLAY, and on FORM.
fn own(mode: usize, form: bool) -> Dials {
    match (mode, form) {
        (s::REPITCH, false) => &[
            ("SPEED", s::SPEED),
            ("DRIVE", s::DRIVE),
            ("WOBBLE", s::WOBBLE),
            ("AGE", s::AGE),
            ("TONE", s::TONE),
            ("LEVEL", s::LEVEL),
        ],
        (s::REPITCH, true) => &[
            ("PUNCH", s::R_PUNCH),
            ("FOLD", s::R_FOLD),
            ("CRUSH", s::R_CRUSH),
            ("RING", s::R_RING),
            ("SMEAR", s::R_SMEAR),
            ("MIX", s::R_MIX),
        ],
        (s::CYCLES, false) => &[
            ("POSITION", s::C_POSITION),
            ("SCAN", s::C_SCAN),
            ("WIDTH", s::C_WIDTH),
            ("WARP", s::C_WARP),
            ("ODD / EVEN", s::C_EVEN),
            ("LEVEL", s::LEVEL),
        ],
        (s::CYCLES, true) => &[
            ("WARP 2", s::C_WARP2),
            ("FM", s::C_FM),
            ("FOLD", s::C_FOLD),
            ("UNISON", s::C_UNISON),
            ("DETUNE", s::C_DETUNE),
            ("STEREO", s::C_STEREO),
        ],
        (s::SPECTRAL, false) => &[
            ("POSITION", s::X_POSITION),
            ("SCAN", s::X_SCAN),
            ("FORMANT", s::X_FORMANT),
            ("BEND", s::X_BEND),
            ("BLUR", s::X_BLUR),
            ("TO NOTE", s::X_NOTE),
        ],
        (s::SPECTRAL, true) => &[
            ("ROBOT", s::X_ROBOT),
            ("THIN", s::X_GATE),
            ("SCRAMBLE", s::X_SCATTER),
            ("FLIP", s::X_MIRROR),
            ("SHIFT", s::X_SHIFT),
            ("STRETCH", s::X_STRETCH),
        ],
        (s::TEXTURE, _) => &[
            ("SPEED", s::T_SPEED),
            ("SIZE", s::T_SIZE),
            ("SCATTER", s::T_SCATTER),
            ("SHIMMER", s::T_SHIMMER),
            ("WIDTH", s::T_WIDTH),
            ("LEVEL", s::LEVEL),
        ],
        (_, false) => &COUNTED,
        (_, true) => &[
            ("EDGE", s::G_EDGE),
            ("JITTER", s::G_TIMING),
            ("REVERSE", s::G_REVERSE),
            ("BURST", s::G_BURST),
            ("GLIDE", s::G_GLIDE),
            ("STEREO", s::G_STEREO),
        ],
    }
}

/// The pages that are the same for every way to play, by page and half.
const SHARED: [(usize, usize, Dials); 6] = [
    (
        PITCH,
        0,
        &[
            ("SEMI", s::SEMI),
            ("FINE", s::FINE),
            ("ENV", s::PITCH_ENV),
            ("DECAY", s::PITCH_DECAY),
            ("DRIFT", s::DRIFT),
            ("GLIDE", s::GLIDE),
        ],
    ),
    (
        FILTER,
        0,
        &[
            ("CUTOFF", s::CUTOFF),
            ("RESO", s::RESO),
            ("ENV", s::F_ENV),
            ("KEY", s::F_KEY),
            ("DRIVE", s::F_DRIVE),
            ("VELOCITY", s::F_VELOCITY),
        ],
    ),
    (
        FILTER,
        1,
        &[
            ("ENV", s::F_ENV),
            ("ATTACK", s::F_ATTACK),
            ("HOLD", s::F_HOLD),
            ("DECAY", s::F_DECAY),
            ("SUSTAIN", s::F_SUSTAIN),
            ("VELOCITY", s::F_VELOCITY),
        ],
    ),
    (
        FILTER,
        2,
        &[
            ("DRIVE", s::S_DRIVE),
            ("BIAS", s::S_BIAS),
            ("CRUSH", s::S_CRUSH),
            ("TONE", s::S_TONE),
            ("MIX", s::S_MIX),
            ("LEVEL", s::LEVEL),
        ],
    ),
    (
        AMP,
        0,
        &[
            ("ATTACK", s::ATTACK),
            ("HOLD", s::HOLD),
            ("DECAY", s::DECAY),
            ("SUSTAIN", s::SUSTAIN),
            ("RELEASE", s::RELEASE),
            ("LEVEL", s::LEVEL),
        ],
    ),
    (
        AMP,
        1,
        &[
            ("VELOCITY", s::VELOCITY),
            ("HIT", s::PUNCH),
            ("PAN", s::PAN),
            ("GLIDE", s::GLIDE),
            ("LOOP FADE", s::LOOP_FADE),
            ("LEVEL", s::LEVEL),
        ],
    ),
];

/// The grains always overlap: OVERLAP says how much. On the beat there is a number of them again.
const PACKS_FULL: Show = Show::All(&[Show::Item(s::G_PACK, s::NO_GAPS), Show::Item(s::TO_BEAT, 0)]);
const KEY_OFF: Show = Show::Not(&Show::Item(s::G_PACK, s::BY_KEY));

pub(in crate::panels) fn panel() -> Panel {
    let ways = (0..s::MODES.len()).flat_map(|mode| {
        [false, true].map(|form| {
            let base = 100 + 20 * mode as u32 + if form { 10 } else { 0 };
            let page = if form { FORM } else { PLAY };
            let of = own(mode, form);
            let all = match (mode, form) {
                (s::GRAINS, false) => vec![
                    knobs(base, &COUNTED).show(Show::All(&[Show::Not(&PACKS_FULL), KEY_OFF])),
                    knobs(600, &PACKED).show(PACKS_FULL),
                    knobs(610, &KEYED).show(Show::Not(&KEY_OFF)),
                ],
                (s::GRAINS | s::SPECTRAL, true) => {
                    let more = if mode == s::GRAINS { TONE } else { SPACE };
                    vec![
                        knobs(base, of).show(Show::Flag(HALF, 0)),
                        knobs(620 + 10 * mode as u32, more).show(Show::Flag(HALF, 1)),
                    ]
                }
                _ => vec![knobs(base, of)],
            };
            let one = layer([layer(all).show(Show::Item(s::MODE, mode))]);
            one.show(Show::Flag(PAGE, page))
        })
    });
    let shared = SHARED.iter().zip(0u32..).map(|(&(page, half, of), k)| {
        layer([knobs(300 + 10 * k, of).show(match page {
            PITCH => Show::Always,
            _ => Show::Flag(HALF, half),
        })])
        .show(Show::Flag(PAGE, page))
    });
    let cut = [0, 1].map(|half| {
        layer([slices::knobs(half).show(Show::Flag(HALF, half))]).show(Show::Flag(PAGE, SLICE))
    });
    let row = |id: u32, draw: Draw, h: f32| {
        (display(id).draw(draw).h(Size::U(h))).margins(0.0, 0.0, GAP, 0.0)
    };
    Panel::new(vstack([vstack([
        display(WINDOW)
            .draw(window::show)
            .h(Size::Flex(1.0))
            .margins(0.0, 0.0, GAP, 0.0),
        row(1, pages, PAGES_H + GAP),
        layer(ways.chain(shared).chain(cut))
            .h(Size::U(KNOBS_H + GAP))
            .margins(0.0, 0.0, GAP, 0.0),
        display(3).draw(keys).h(Size::U(KEYS_H)),
    ])
    .margins(0.08, 0.12, -BELOW, 0.12)]))
}

/// The rect of the window, where a dragged library file is dropped ([`crate::ui::rack`]).
pub fn window_rect(
    module: &ModuleInstance,
    state: &PanelState,
    content: Rect,
    u: f32,
) -> Option<Rect> {
    let panel = crate::panels::panel_for(s::SAMPLER)?;
    (crate::panels::place(panel, module, state, content, u).iter())
        .find(|(leaf, _)| leaf.id == WINDOW)
        .map(|(_, r)| *r)
}

fn on(params: &[f32], param: usize) -> bool {
    params.get(param).is_some_and(|&v| v >= 0.5)
}

fn mode_of(module: &ModuleInstance) -> usize {
    s::item(module.params[s::MODE], s::MODES.len())
}

/// Gives a field or a key its long-press menu (automation, MIDI).
fn menu(ui: &mut Ui, id: Id, rect: Rect, param: usize) {
    let own = id.with("menu");
    crate::ui::widgets::add_field(ui, own, own.with(0), rect, param);
}

/// The field for the list `items` of `param`.
#[allow(clippy::too_many_arguments)]
fn list(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    (cap, param): (&str, usize),
    items: &[&str],
    ink: Color32,
) -> Vec<usize> {
    let id = id.with(cap);
    let now = s::item(module.params[param], items.len());
    menu(ui, id, rect, param);
    match pick::pick(ui, cx, (id, rect), cap, items, now, ink) {
        Some(k) => {
            module.params[param] = s::place(k, items.len());
            vec![param]
        }
        None => Vec::new(),
    }
}

/// A field without a list: a value with many steps, turned up and down in place.
fn turned(
    ui: &mut Ui,
    cx: &UiCtx,
    (id, rect): (Id, Rect),
    (cap, value): (&str, &str),
    (now, count): (usize, usize),
) -> Option<usize> {
    ui.interact(rect, id, Sense::click_and_drag());
    let rest = id.with("rest");
    let mut next = now as i32;
    for touch in touches(ui, id) {
        match touch {
            Touch::Press(_) => ui.data_mut(|d| d.insert_temp(rest, 0.0_f32)),
            Touch::Drag(_, delta) => {
                let step = cx.m.u(if count > 100 { 0.2 } else { 0.5 });
                let mut way = ui.data(|d| d.get_temp::<f32>(rest)).unwrap_or(0.0) - delta.y;
                let steps = (way / step).trunc();
                way -= steps * step;
                next += steps as i32;
                ui.data_mut(|d| d.insert_temp(rest, way));
            }
            Touch::Release { .. } => ui.data_mut(|d| d.remove::<f32>(rest)),
        }
    }
    let held = ui.data(|d| d.get_temp::<f32>(rest)).is_some();
    pick::paint(ui.painter(), cx, rect, (cap, value), None, held);
    let next = next.clamp(0, count as i32 - 1) as usize;
    (next != now).then(|| {
        crate::haptics::fine(ui.ctx());
        next
    })
}

/// The pages, and the field with the way to play.
fn pages(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    state: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    if module.params.len() < s::PARAMS {
        return Vec::new();
    }
    let m = cx.m;
    let mode = mode_of(module);
    let mut changed = Vec::new();
    let field = rect.with_min_x(rect.right() - m.u(4.1));
    let count = if mode == s::TEXTURE { 5 } else { 4 };
    let words: Vec<&str> = WAYS[..count].iter().map(|w| w.0).collect();
    let now = WAYS.iter().position(|w| w.1 == mode).unwrap_or(0);
    let mode_id = id.with("mode");
    menu(ui, mode_id, field, s::MODE);
    if let Some(k) = pick::pick(ui, cx, (mode_id, field), "MODE", &words, now, ink) {
        module.params[s::MODE] = s::place(WAYS[k].1, s::MODES.len());
        if page_of(state) == FORM {
            state.flags.insert(HALF, 0);
        }
        changed.push(s::MODE);
        // What the three characters were of GRAINS has fields of its own now.
        if WAYS[k].1 == s::GRAINS && module.params[s::CHARACTER] > 0.0 {
            module.params[s::CHARACTER] = 0.0;
            changed.push(s::CHARACTER);
        }
    }
    let row = rect.with_max_x(field.left() - m.u(GAP));
    let page = page_of(state);
    let keys: Vec<Key> = (PAGES.iter().enumerate())
        .map(|(k, word)| Key::new(word, (k == page).then_some(ink)))
        .collect();
    if let Some(k) = gear::rail(ui, cx, id, row, &keys).tapped
        && k != page
    {
        state.flags.insert(PAGE, k);
        state.flags.insert(HALF, 0);
        crate::haptics::fine(ui.ctx());
        // The page of the slices cuts the sound, as the audio editor's does; CUT AT has OFF.
        let loaded = crate::audio_engine::slicer::loop_path(module).is_some();
        if k == SLICE && loaded && !on(&module.params, s::SLICE) {
            module.params[s::SLICE] = 1.0;
            changed.push(s::SLICE);
            slices::at_the_hits(module);
        }
    }
    changed
}

/// One of the keys of the last row.
enum Do {
    /// Switches the param.
    Flip(usize),
    Loop,
    /// Opens this half of the page.
    Half(usize),
    Snap,
}

/// The last row: a field, and the keys of the page.
fn keys(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    state: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    if module.params.len() < s::PARAMS {
        return Vec::new();
    }
    let m = cx.m;
    let (page, mode, half) = (page_of(state), mode_of(module), half_of(state));
    let field = rect.with_max_x(rect.left() + m.u(3.3));
    let row = rect.with_min_x(field.right() + m.u(GAP));
    if page == SLICE {
        return slices::keys(ui, cx, id, (field, row), module, state, ink);
    }
    let mut field_of = |ui: &mut Ui, what: (&str, usize), items: &[&str]| {
        list(ui, cx, id, field, module, what, items, ink)
    };
    let mut changed = match (page, mode) {
        (PLAY, s::GRAINS) => field_of(ui, ("DENSITY", s::G_PACK), &s::PACKS),
        (FORM, s::GRAINS) if half == 0 => field_of(ui, ("SHAPE", s::G_SHAPE), &s::SHAPES),
        (FORM, s::GRAINS) => {
            let mut changed = field_of(ui, ("SCALE", s::G_NOTES), &s::GRAIN_NOTES);
            if !changed.is_empty() && module.params[s::CHARACTER] > 0.0 {
                module.params[s::CHARACTER] = 0.0;
                changed.push(s::CHARACTER);
            }
            changed
        }
        (FORM, s::REPITCH) => field_of(ui, ("RING", s::R_RING_TO), &s::RINGS),
        (FORM, s::CYCLES) => field_of(ui, ("WARP 2", s::C_WARP2_KIND), &s::WARPS2),
        (FORM, s::SPECTRAL) => field_of(ui, ("KEEP", s::X_KEEP), &s::KEEPS),
        (PLAY | FORM, _) => {
            let cap = match mode {
                s::REPITCH => "SOUND",
                s::CYCLES => "WARP",
                s::SPECTRAL => "QUALITY",
                _ => "GRAINS",
            };
            field_of(ui, (cap, s::CHARACTER), &s::characters(mode))
        }
        (PITCH, _) => return pitch_row(ui, cx, id, (field, row), module, state, ink),
        (FILTER, _) if half == 2 => field_of(ui, ("SHAPER", s::SHAPER), &s::SHAPERS),
        (FILTER, _) => field_of(ui, ("FILTER", s::FILTER), &s::FILTERS),
        _ => field_of(ui, ("KEYS", s::PLAY), &s::PLAYS),
    };
    let looped = s::item(module.params[s::LOOP], s::LOOPS.len());
    let all: &[(&str, Do)] = match page {
        FORM if mode == s::GRAINS => &[
            ("GRAIN", Do::Half(0)),
            ("TONE", Do::Half(1)),
            ("HITS", Do::Flip(s::G_HITS)),
        ],
        FORM if mode == s::SPECTRAL => &[("SHAPE", Do::Half(0)), ("SPACE", Do::Half(1))],
        FILTER => &[
            ("FILTER", Do::Half(0)),
            ("ENVELOPE", Do::Half(1)),
            ("SHAPER", Do::Half(2)),
        ],
        AMP => &[
            ("ENVELOPE", Do::Half(0)),
            ("MORE", Do::Half(1)),
            ("PLAY ON", Do::Flip(s::ON_RELEASE)),
            ("SNAP", Do::Snap),
        ],
        _ => &[
            ("LOOP", Do::Loop),
            ("REV", Do::Flip(s::REVERSE)),
            ("FREEZE", Do::Flip(s::FREEZE)),
            ("TO BEAT", Do::Flip(s::TO_BEAT)),
            ("KEY", Do::Flip(s::KEY)),
        ],
    };
    let free = state.flags.get(FREE) == Some(&1);
    let rail: Vec<Key> = (all.iter())
        .map(|(word, what)| {
            let lit = match what {
                Do::Flip(param) => on(&module.params, *param),
                Do::Loop => looped > 0,
                Do::Half(k) => half == *k,
                Do::Snap => !free,
            };
            // Its third state has its own word.
            let word = if looped == 2 && *word == "LOOP" {
                "PING"
            } else {
                word
            };
            Key::new(word, lit.then_some(ink))
        })
        .collect();
    let tapped = gear::rail(ui, cx, id.with(page), row, &rail).tapped;
    for (r, (_, what)) in gear::key_rects(row, &vec![1.0; all.len()]).iter().zip(all) {
        match what {
            Do::Flip(param) => menu(ui, id.with(param), *r, *param),
            Do::Loop => menu(ui, id.with(s::LOOP), *r, s::LOOP),
            _ => {}
        }
    }
    let Some((_, what)) = tapped.and_then(|k| all.get(k)) else {
        return changed;
    };
    match *what {
        Do::Flip(param) => {
            let now = !on(&module.params, param);
            module.params[param] = if now { 1.0 } else { 0.0 };
            crate::haptics::toggle(ui.ctx(), now);
            changed.push(param);
            // An old song's GRAINS in BEATS: what TO BEAT is now.
            if param == s::TO_BEAT
                && mode == s::GRAINS
                && s::item(module.params[s::CHARACTER], 3) == 1
            {
                module.params[s::CHARACTER] = 0.0;
                changed.push(s::CHARACTER);
            }
        }
        Do::Loop => {
            let next = (looped + 1) % s::LOOPS.len();
            module.params[s::LOOP] = s::place(next, s::LOOPS.len());
            crate::haptics::toggle(ui.ctx(), next > 0);
            changed.push(s::LOOP);
        }
        Do::Half(k) => {
            state.flags.insert(HALF, k);
            crate::haptics::fine(ui.ctx());
        }
        Do::Snap => {
            state.flags.insert(FREE, usize::from(!free));
            crate::haptics::toggle(ui.ctx(), free);
        }
    }
    changed
}

/// PITCH: the key the sound has its own pitch on, how long it is taken to be, and whether it follows the beat and the keys.
fn pitch_row(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    (field, row): (Rect, Rect),
    module: &mut ModuleInstance,
    state: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let m = cx.m;
    let mut changed = Vec::new();
    let c4 = state.flags.get(flag::OCTAVE_OFFSET) == Some(&1);
    let root = (module.params[s::ROOT] * 127.0).round() as usize;
    let name = crate::ui::keyboard::key_name(root as u8, true, c4);
    let cap = if on(&module.params, s::SLICE) {
        "FIRST KEY"
    } else {
        "ROOT"
    };
    let own = id.with("root");
    menu(ui, own, field, s::ROOT);
    if let Some(k) = turned(ui, cx, (own, field), (cap, &name), (root, 128)) {
        module.params[s::ROOT] = k as f32 / 127.0;
        changed.push(s::ROOT);
    }
    let long = row.with_max_x(row.left() + m.u(3.9));
    let what = ("LENGTH", s::BEATS);
    changed.extend(list(ui, cx, id, long, module, what, &s::BEAT_LENGTHS, ink));
    let row = row.with_min_x(long.right() + m.u(GAP));
    let two = [("TO BEAT", s::TO_BEAT), ("KEY", s::KEY)];
    let keys = two.map(|(word, param)| Key::new(word, on(&module.params, param).then_some(ink)));
    let tapped = gear::rail(ui, cx, id.with("pitch keys"), row, &keys).tapped;
    for (r, (_, param)) in gear::key_rects(row, &[1.0; 2]).iter().zip(two) {
        menu(ui, id.with(param), *r, param);
    }
    if let Some(k) = tapped {
        let param = two[k].1;
        let now = !on(&module.params, param);
        module.params[param] = if now { 1.0 } else { 0.0 };
        crate::haptics::toggle(ui.ctx(), now);
        changed.push(param);
    }
    changed
}
