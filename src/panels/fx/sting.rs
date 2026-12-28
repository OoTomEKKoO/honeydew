//! The Sting panel (type 1017), the first card of the one module system (owner, `prototypes/gear/README.md`): two blocks, each
//! as tall as a phone lying on its side has room for. The upper one is the instrument's main page and always there: the
//! generator's keys, the pattern in a roll ([`roll`]), its settings and the seven macro knobs. The lower one holds SOUND or
//! FX: a row of small pictures ([`pictures`]) that follow the knobs, the main knobs, which never move, and under them
//! the controls of the picture that was tapped.
//!
//! Colour says what a thing does, not where it is: the oscillator, the envelope, the filter and the LFO have the colours
//! of [`Accent`]; the pattern and the effects have the channel's.

use eframe::egui::{Align2, Color32, Id, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use honeydew_audio::sting as s;

use crate::metrics::FontSize;
use crate::panels::build::*;
use crate::panels::{Ink, PanelState};
use crate::song::ModuleInstance;
use crate::theme::Accent;
use crate::ui::widgets::gear::{self, Key};
use crate::ui::{Touch, UiCtx, touches};

pub(super) mod pictures;
mod roll;

/// MAP: the next tap on a target knob gives it to the page's LFO (screen only; one switch for SOUND, one for FX).
const MAP: [u32; 2] = [61, 62];
/// The picture that is chosen on the SOUND and on the FX page (screen only, like the page itself).
const SOUND_PICTURE: &str = "sting sound picture";
const FX_PICTURE: &str = "sting fx picture";

/// The upper block without the card's header, the gap and the lower block, in U: with the header the upper one is just as
/// high as every other module ([`BLOCK`](crate::panels::BLOCK)), its lowest knobs whole with a little metal under them (owner).
const MAIN_H: f32 = crate::panels::BLOCK - 1.5 - 0.25;
const GAP_H: f32 = 0.25 + crate::panels::BLOCK_GAP;
const LOWER_H: f32 = crate::panels::DOUBLE_BLOCK - 2.0 - MAIN_H - GAP_H;
/// The card's height in U: the blocks, its header (1.5) and the foot (0.5) of [`crate::ui::rack::content_rect`].
pub const HEIGHT: f32 = MAIN_H + GAP_H + LOWER_H + 2.0;
/// Where the lower block starts, in U under the card's top: the rack's scroll rests there too.
pub const LOWER_TOP: f32 = crate::panels::BLOCK + crate::panels::BLOCK_GAP * 0.5;

/// The rows, in U.
const KEYS_H: f32 = 1.45;
const LINE_H: f32 = 1.35;
const MACRO_H: f32 = 2.45;
const PICTURES_H: f32 = 2.35;
const MAIN_KNOBS_H: f32 = 4.3;
const CELL_H: f32 = 1.95;

/// A knob with its name over it.
fn knob_cell(id: u32, label: &'static str, param: usize) -> Part {
    knob(id, label)
        .p(param)
        .label_ink(Ink::TextMuted)
        .font(FontSize::Pt8)
        .margins(0.05, 0.05, 0.0, 0.05)
}

/// One of the big knobs of the lower block: its value stands under it.
fn main_knob(id: u32, label: &'static str, param: usize) -> Part {
    knob_cell(id, label, param).ink(Ink::Channel).value_text()
}

fn cell(id: u32, label: &'static str, param: usize) -> Part {
    h_slider(id, label).p(param).margins(0.1, 0.1, 0.1, 0.1)
}

fn picks(id: u32, draw: Draw) -> Part {
    display(id).draw(draw).margins(0.15, 0.15, 0.15, 0.15)
}

/// Two rows of four cells.
fn cells(upper: Vec<Part>, lower: Vec<Part>) -> Part {
    vstack([
        hstack(upper).h(Size::U(CELL_H)),
        hstack(lower).h(Size::U(CELL_H)),
    ])
}

/// One of the two LFOs: the SOUND page's (bank 0) and the FX page's own (bank 1). Their params, targets and the place
/// of their live offsets in the audio's view.
struct Bank {
    shape: usize,
    sync: usize,
    polar: usize,
    sel: usize,
    /// The param holding the depth of target `k`.
    amt: fn(usize) -> usize,
    rate: usize,
    targets: &'static [(usize, &'static str)],
    view: usize,
}

const BANKS: [Bank; 2] = [
    Bank {
        shape: s::LFO_SHAPE,
        sync: s::LFO_SYNC,
        polar: s::LFO_POLAR,
        sel: s::LFO_SEL,
        amt: s::lfo_amt,
        rate: 12,
        targets: &s::LFO_TARGETS,
        view: 3,
    },
    Bank {
        shape: s::LFO2_SHAPE,
        sync: s::LFO2_SYNC,
        polar: s::LFO2_POLAR,
        sel: s::LFO2_SEL,
        amt: s::lfo2_amt,
        rate: s::LFO2_RATE,
        targets: &s::FX_TARGETS,
        view: s::VIEW_FX,
    },
];

/// The depth of the target that is chosen: one slider per target, only that one's shows.
fn depth(base: u32, bank: usize) -> Part {
    let b = &BANKS[bank];
    layer(
        (0..b.targets.len())
            .map(|k| cell(base + k as u32, "DEPTH", (b.amt)(k)).show(Show::Item(b.sel, k))),
    )
}

/// The LFO's controls of `bank`: shape, sync and polarity, the rate and the depth of the chosen knob.
fn lfo_cells(bank: usize, base: u32) -> Part {
    let (scrubs, about): (Draw, Draw) = if bank == 0 {
        (lfo_picks::<0>, lfo_about::<0>)
    } else {
        (lfo_picks::<1>, lfo_about::<1>)
    };
    let row = cells(
        vec![picks(base, scrubs)],
        vec![
            cell(base + 1, "RATE", BANKS[bank].rate),
            depth(base + 10, bank),
            display(base + 2).draw(about).w(Size::Flex(2.0)),
        ],
    );
    tint(row, Accent::Lfo)
}

/// The param of FX knob `k` (the order of [`s::FX_SET_A`]) in knob set `inst` (0 the first, 1 the second copy that a
/// category gets when an earlier place holds it too).
fn kp(inst: usize, k: usize) -> usize {
    if inst == 0 {
        s::FX_SET_A[k]
    } else {
        s::FX_B0 + k
    }
}

/// Each effect place's big knob, under its picture and with its effect's name: how much of it is heard. One per category and knob set, the place's shows.
fn mix_knob(place: usize) -> Part {
    layer((0..8usize).map(|view| {
        let mix = [4, 10, 14, 19][view / 2];
        main_knob(
            900 + (place * 8 + view) as u32,
            honeydew_audio::sting_fx::CATEGORIES[view / 2],
            kp(view % 2, mix),
        )
        .show(Show::Item(s::FX_VIEW0 + place, view))
    }))
}

/// The controls of effect place `place`: what stands in it, and that category's sliders (one set for each of the category's two
/// knob sets).
fn fx_cells(place: usize) -> Part {
    const PICKS: [Draw; 4] = [fx_picks::<0>, fx_picks::<1>, fx_picks::<2>, fx_picks::<3>];
    let sliders = layer((0..8usize).map(|view| {
        let id = 1000 + (place * 400 + view * 40) as u32;
        let k = |n: usize| kp(view % 2, n);
        // The drive's two filters close in from the outer ends (owner, day 14): the low-pass from the left, the high-pass
        // from the right.
        let all: Vec<Part> = match view / 2 {
            0 => vec![
                cell(id, "DRIVE", k(1)),
                cell(id + 1, "LP", k(3)),
                cell(id + 2, "HP", k(2)).inverted(),
                cell(id + 3, "VOL", k(5)),
                cell(id + 4, "ACCENT", k(6)),
            ],
            1 => vec![
                cell(id, "FREQ", k(8)),
                cell(id + 1, "RES / FB", k(9)),
                cell(id + 2, "ACCENT", k(11)),
            ],
            2 => vec![cell(id, "AMOUNT", k(13)), cell(id + 1, "ACCENT", k(15))],
            _ => vec![
                cell(id, "RATE", k(17)),
                cell(id + 1, "DEPTH", k(18)),
                cell(id + 2, "ACCENT", k(20)),
            ],
        };
        let mut all = all.into_iter();
        let mut row =
            |from: u32| hstack((0..3).map(|n| all.next().unwrap_or_else(|| spacer(id + from + n))));
        vstack([row(10), row(20)]).show(Show::Item(s::FX_VIEW0 + place, view))
    }));
    hstack([
        picks(800 + place as u32, PICKS[place]).w(Size::Flex(1.0)),
        sliders.w(Size::Flex(3.0)),
    ])
    .h(Size::U(2.0 * CELL_H))
}

pub(in crate::panels) fn panel() -> Panel {
    let accent = |part, a| tint(part, a);
    let main = vstack([
        display(2)
            .draw(top_keys)
            .h(Size::U(KEYS_H))
            .margins(0.0, 0.05, 0.15, 0.05),
        // The pattern's roll, or with CHAIN on the chain in its place.
        hstack([layer([
            display(3)
                .draw(roll::show)
                .show(Show::Item(s::CHAIN_VIEW, 0)),
            display(7)
                .draw(chain_grid)
                .show(Show::Item(s::CHAIN_VIEW, 1)),
        ])])
        .margins(0.0, 0.05, 0.1, 0.05)
        .h(Size::Flex(1.0)),
        display(5)
            .draw(settings_line)
            .h(Size::U(LINE_H))
            .margins(0.0, 0.05, 0.1, 0.05),
        hstack([
            knob_cell(201, "DENSITY", s::DENSITY),
            knob_cell(202, "VARY", s::TYPES),
            knob_cell(203, "JUMPS", s::JUMPS),
            knob_cell(204, "ACCENT", s::ACCENTS),
            knob_cell(205, "SLIDE", s::SLIDES),
            knob_cell(206, "SWING", s::SWING),
            knob_cell(207, "RATCHET", s::RATCHET),
        ])
        .h(Size::U(MACRO_H)),
    ])
    .h(Size::U(MAIN_H));
    let sound = vstack([
        display(70)
            .draw(pictures::sound)
            .h(Size::U(PICTURES_H))
            .margins(0.1, 0.05, 0.1, 0.05),
        hstack([
            accent(main_knob(26, "WAVE", s::WAVEFORM), Accent::Osc),
            accent(main_knob(23, "ENV MOD", 4), Accent::Envelope),
            accent(main_knob(24, "DECAY", 5), Accent::Envelope),
            accent(main_knob(21, "CUTOFF", s::CUTOFF), Accent::Filter),
            accent(main_knob(22, "RESO", 3), Accent::Filter),
        ])
        .h(Size::U(MAIN_KNOBS_H)),
        layer([
            accent(
                cells(
                    vec![
                        picks(74, osc_pick),
                        cell(27, "SUB", s::SUB),
                        cell(185, "BODY", s::BODY),
                        cell(28, "DETUNE", s::DETUNE),
                    ],
                    vec![
                        cell(35, "UNISON", s::UNISON),
                        cell(36, "NOISE", s::NOISE),
                        cell(39, "PW", 11),
                        cell(30, "GLIDE", s::SLIDE_TIME),
                    ],
                ),
                Accent::Osc,
            )
            .show(Show::Flag(SOUND_PICTURE, 0)),
            accent(
                cells(
                    vec![
                        picks(180, env_pick),
                        cell(33, "ATTACK", s::ENV_ATTACK),
                        cell(34, "CURVE", s::ENV_CURVE),
                        cell(181, "SMACK", s::SMACK),
                    ],
                    vec![
                        cell(25, "ACCENT", 6),
                        cell(184, "GATE", s::GATE),
                        cell(182, "TO WAVE", s::ENV_WAVE),
                        cell(183, "TO PITCH", s::ENV_PITCH),
                    ],
                ),
                Accent::Envelope,
            )
            .show(Show::Flag(SOUND_PICTURE, 1)),
            accent(
                cells(
                    vec![
                        picks(29, filter_pick),
                        cell(32, "KEY TRACK", s::KEY_TRACK),
                        cell(37, "WOBBLE", s::WOBBLE),
                        spacer(38),
                    ],
                    vec![spacer(40)],
                ),
                Accent::Filter,
            )
            .show(Show::Flag(SOUND_PICTURE, 2)),
            lfo_cells(0, 100).show(Show::Flag(SOUND_PICTURE, 3)),
        ])
        .h(Size::Flex(1.0)),
    ]);
    let mut places: Vec<Part> = (0..4)
        .map(|place| fx_cells(place).show(Show::Flag(FX_PICTURE, place)))
        .collect();
    places.push(lfo_cells(1, 300).show(Show::Flag(FX_PICTURE, 4)));
    let fx = vstack([
        display(71)
            .draw(pictures::fx)
            .h(Size::U(PICTURES_H))
            .margins(0.1, 0.05, 0.1, 0.05),
        // The fifth cell is empty: the LFO's picture is over it.
        hstack((0..4).map(mix_knob).chain([spacer(42)])).h(Size::U(MAIN_KNOBS_H)),
        layer(places).h(Size::Flex(1.0)),
    ]);
    Panel::new(vstack([
        main,
        spacer(41).h(Size::U(GAP_H)),
        vstack([
            hstack([
                display(1).draw(page_keys),
                // A sliver that draws nothing: the LFOs' rings and what a tap means while MAP is on.
                display(60).draw(map_hook).w(Size::U(0.05)),
            ])
            .h(Size::U(KEYS_H)),
            layer([sound.show(Show::Tab(0)), fx.show(Show::Tab(1))]).h(Size::Flex(1.0)),
        ])
        .h(Size::Flex(1.0)),
    ]))
    .underlay(|ui, cx, _, _, _, content, _| {
        // Both blocks are of one cast: only a groove tells the lower one from the main one.
        let y = content.top() + cx.m.u(LOWER_TOP - 1.5);
        gear::groove(ui.painter(), cx, content.x_range(), y);
    })
}

/// What each effect place shows (its category, and whether an earlier place holds the same one: then it has the second set
/// of knobs), worked out here each frame; the engine never reads it. A song from before the places keeps its order: it
/// moves into them, once, and the old param is cleared. Returns the params the engine must hear of.
fn settle_places(module: &mut ModuleInstance) -> Vec<usize> {
    let mut changed = Vec::new();
    if module.params[s::FX_ORDER] != 0.0 {
        let order = honeydew_audio::sting_fx::order_of(module.params[s::FX_ORDER]);
        for (n, &cat) in order.iter().enumerate() {
            module.params[s::FX_SLOT0 + n] = f32::from(cat.min(3)) / 3.0;
            changed.push(s::FX_SLOT0 + n);
        }
        module.params[s::FX_ORDER] = 0.0;
        changed.push(s::FX_ORDER);
    }
    let mut seen = [0usize; 4];
    for place in 0..4 {
        let cat = item_of(module.params[s::FX_SLOT0 + place], 4);
        module.params[s::FX_VIEW0 + place] = (cat * 2 + seen[cat].min(1)) as f32 / 7.0;
        seen[cat] += 1;
    }
    changed
}

/// The category and the knob set (0 or 1) that effect place `place` shows.
fn place_view(params: &[f32], place: usize) -> (usize, usize) {
    let view = item_of(params[s::FX_VIEW0 + place], 8);
    (view / 2, view % 2)
}

/// The param and the names of the type switch of category `cat` with knob set `set`.
fn fx_types(cat: usize, set: usize) -> (usize, &'static [&'static str]) {
    match (cat, set) {
        (0, 0) => (kp(0, 0), &["OFF", "TUBE", "303", "CLIP", "FOLD", "CRUSH"]),
        // The 303's diode chain is in the voice: the second set has none.
        (0, _) => (kp(1, 0), &["OFF", "TUBE", "OFF", "CLIP", "FOLD", "CRUSH"]),
        (1, _) => (kp(set, 7), &honeydew_audio::sting_fx::RES_MODES),
        (2, _) => (kp(set, 12), &honeydew_audio::sting_fx::SHIFT_MODES),
        _ => (kp(set, 16), &["OFF", "CHORUS", "FLANGER", "WIDENER"]),
    }
}

/// What stands in effect place `P` and its type, one over the other. A category can stand in two places (a drive twice in a
/// row): the second one has its own knobs. A third one swaps with the first holder, so that no category is in more than
/// two.
fn fx_picks<const P: usize>(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    _: Color32,
) -> Vec<usize> {
    if module.params.len() < s::PARAMS {
        return Vec::new();
    }
    let slot = s::FX_SLOT0 + P;
    let before = item_of(module.params[slot], 4);
    let (cat, set) = place_view(&module.params, P);
    let (upper, lower) = rect.split_top_bottom_at_fraction(0.5);
    let gap = vec2(0.0, cx.m.u(0.12));
    let categories = &honeydew_audio::sting_fx::CATEGORIES;
    let place = [names(slot, ["FX 1", "FX 2", "FX 3", "FX 4"][P], categories)];
    let mut changed = scrub_row(
        ui,
        cx,
        id.with("category"),
        upper.shrink2(gap),
        module,
        true,
        &place,
    );
    if changed.contains(&slot) {
        let after = item_of(module.params[slot], 4);
        let holders: Vec<usize> = (0..4)
            .filter(|&o| o != P && item_of(module.params[s::FX_SLOT0 + o], 4) == after)
            .collect();
        if holders.len() >= 2 {
            module.params[s::FX_SLOT0 + holders[0]] = before as f32 / 3.0;
            changed.push(s::FX_SLOT0 + holders[0]);
        }
    }
    let (param, types) = fx_types(cat, set);
    let types = [names(param, "TYPE", types)];
    let id = id.with(("type", cat, set));
    changed.extend(scrub_row(
        ui,
        cx,
        id,
        lower.shrink2(gap),
        module,
        true,
        &types,
    ));
    changed
}

/// The oscillator's bank.
fn osc_pick(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    _: Color32,
) -> Vec<usize> {
    let banks = [names(
        s::BANK,
        "OSC",
        &honeydew_audio::transistor_bass::BANKS,
    )];
    scrub_row(ui, cx, id, rect, module, true, &banks)
}

const ENV_SHAPES: [&str; 5] = ["EXP", "LIN", "REVERSE", "PUMP", "BOUNCE"];

/// The filter envelope's form.
fn env_pick(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    _: Color32,
) -> Vec<usize> {
    let shapes = [names(s::ENV_SHAPE, "SHAPE", &ENV_SHAPES)];
    scrub_row(ui, cx, id, rect, module, true, &shapes)
}

const FILTERS: [&str; 10] = [
    "LP 24", "LP 18", "LP 12", "LP 12 PK", "LP 6", "BAND", "BAND 12", "HIGH", "HIGH 12", "NOTCH",
];

/// The filter's type.
fn filter_pick(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    _: Color32,
) -> Vec<usize> {
    let types = [names(s::SLOPE, "FILTER", &FILTERS)];
    scrub_row(ui, cx, id, rect, module, true, &types)
}

const LFO_SHAPES: [&str; 6] = ["SINE", "TRI", "SAW", "SQUARE", "S&H", "NOTE"];
const LFO_SYNCS: [&str; 8] = [
    "FREE", "1/16", "1/8", "1/4", "1/2", "1 BAR", "2 BARS", "4 BARS",
];

/// An LFO's shape, sync and polarity.
fn lfo_picks<const B: usize>(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    _: Color32,
) -> Vec<usize> {
    let specs = [
        names(BANKS[B].shape, "SHAPE", &LFO_SHAPES),
        names(BANKS[B].sync, "SYNC", &LFO_SYNCS),
        names(BANKS[B].polar, "POLAR", &["UNI", "BI"]),
    ];
    scrub_row(ui, cx, id, rect, module, true, &specs)
}

/// The name of the knob the depth belongs to, or how to give the LFO one.
fn lfo_about<const B: usize>(
    ui: &mut Ui,
    cx: &UiCtx,
    _: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    if module.params.len() < s::PARAMS {
        return Vec::new();
    }
    let bank = &BANKS[B];
    let mapped = |k: usize| (module.params[(bank.amt)(k)] - 0.5).abs() > 1e-4;
    let any = (0..bank.targets.len()).any(mapped);
    let sel = item_of(module.params[bank.sel], bank.targets.len());
    let (title, text, color) = match (any, mapped(sel)) {
        (false, _) => (
            "NOTHING MAPPED YET",
            "TAP MAP, THEN A KNOB",
            gear::ink(cx, 0.8),
        ),
        (true, true) => ("DEPTH IS FOR", bank.targets[sel].1, ink),
        (true, false) => ("DEPTH IS FOR", "-", ink),
    };
    let room = rect.shrink2(vec2(cx.m.u(0.4), rect.height() * 0.14));
    let (upper, lower) = room.split_top_bottom_at_fraction(0.45);
    let left = Align2::LEFT_CENTER;
    gear::label(ui.painter(), cx, upper, left, title, 7, gear::ink(cx, 0.5));
    gear::label(ui.painter(), cx, lower, left, text, 9, color);
    Vec::new()
}

/// The lower block's own row: SOUND and FX on the left; on the right MAP, and on the FX page the effects' main switch.
fn page_keys(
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
    let row = Rect::from_x_y_ranges(rect.x_range(), rect.top()..=rect.bottom() - m.u(0.1));
    let row = row.shrink2(vec2(m.u(0.05), 0.0));
    let on = |yes: bool, light: Color32| yes.then_some(light);
    let page = state.tab.min(1);
    let pages = [
        Key::new("SOUND", on(page == 0, ink)),
        Key::new("FX", on(page == 1, ink)),
    ];
    let left = row.with_max_x(row.left() + m.u(5.6));
    let mut changed = Vec::new();
    if let Some(k) = gear::rail(ui, cx, id.with("pages"), left, &pages).tapped {
        state.tab = k;
        crate::haptics::fine(ui.ctx());
    }
    let page = state.tab.min(1);
    let violet = Accent::Lfo.color(&cx.theme.colors);
    let map = state.settings.get(&MAP[page]).is_some_and(|&v| v >= 0.5);
    let fx_on = module.params[s::FX_ON] >= 0.5;
    let mut keys = vec![Key::new("MAP", on(map, violet))];
    if page == 1 {
        keys.push(Key::new("FX ON", on(fx_on, ink)));
    }
    let right = row.with_min_x(row.right() - m.u(2.8) * keys.len() as f32);
    match gear::rail(ui, cx, id.with(("switches", page)), right, &keys).tapped {
        Some(0) => {
            state
                .settings
                .insert(MAP[page], if map { 0.0 } else { 1.0 });
            crate::haptics::toggle(ui.ctx(), !map);
        }
        Some(_) => {
            module.params[s::FX_ON] = if fx_on { 0.0 } else { 1.0 };
            changed.push(s::FX_ON);
            crate::haptics::toggle(ui.ctx(), !fx_on);
        }
        None => {}
    }
    if page == 1 {
        let id = id.with("fx on menu");
        let key = right.with_min_x(right.center().x);
        crate::ui::widgets::add_field(ui, id, id.with(0), key, s::FX_ON);
    }
    if map {
        let room = Rect::from_x_y_ranges(left.right()..=right.left(), row.y_range());
        let room = room.shrink2(vec2(m.u(0.3), 0.0));
        let centre = Align2::CENTER_CENTER;
        gear::label(ui.painter(), cx, room, centre, "TAP A KNOB", 8, violet);
    }
    changed
}

/// A menu param's item index.
fn item_of(v: f32, count: usize) -> usize {
    ((count - 1) as f32 * v.clamp(0.0, 1.0)).round() as usize
}

fn map_on(state: &PanelState) -> bool {
    let page = MAP[state.tab.min(1)];
    state.settings.get(&page).is_some_and(|&v| v >= 0.5)
}

/// The LFO's routes: a press on a target knob while MAP is on gives the knob to the LFO (at +50 %) or takes it away
/// again; a press on a mapped knob otherwise selects it for the depth knob. Every mapped knob gets its ring.
fn map_hook(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    _: Rect,
    module: &mut ModuleInstance,
    state: &mut PanelState,
    _: Color32,
) -> Vec<usize> {
    if module.params.len() < s::PARAMS {
        return Vec::new();
    }
    let mut changed = Vec::new();
    changed.extend(settle_places(module));
    let light = Accent::Lfo.color(&cx.theme.colors);
    // The LFOs' live offsets from the audio (only fetched once a knob is mapped: they keep the card repainting).
    let any = BANKS
        .iter()
        .any(|b| (0..b.targets.len()).any(|k| (module.params[(b.amt)(k)] - 0.5).abs() > 1e-4));
    let live = any
        .then(|| super::live_analysis_fast(ui, module.instance_id))
        .flatten();
    // The rings: from the knob's value by the depth, both ways round it (the LFO swings both ways). The FX page's LFO
    // goes second, so that its ring is the one a knob on the FX page shows.
    for b in &BANKS {
        for (k, &(param, _)) in b.targets.iter().enumerate() {
            let amount = module.params[(b.amt)(k)] * 2.0 - 1.0;
            let bipolar = module.params[b.polar] >= 0.5;
            if amount.abs() > 1e-4 {
                state.rings.insert(
                    param,
                    crate::ui::widgets::Modulation {
                        // A one-way LFO (UNI) shows the span it really has: up for a depth above the middle, down below
                        // it; a two-way one (BI) shows both ways. In the colour everything that moves by itself has.
                        amount: if bipolar { amount.abs() } else { amount },
                        color: light,
                        // The dot runs with the LFO: the knob's value plus what the LFO adds now.
                        now: live
                            .as_ref()
                            .and_then(|slab| slab.get(b.view + k))
                            .map(|m| (module.params[param] + m).clamp(0.0, 1.0)),
                        bipolar,
                    },
                );
            }
        }
    }
    // A press that has just begun on a target knob.
    let held = state.held_shown;
    let last: Option<usize> = ui.data(|d| d.get_temp(id.with("held")));
    ui.data_mut(|d| match held {
        Some(p) => d.insert_temp(id.with("held"), p),
        None => d.remove::<usize>(id.with("held")),
    });
    let Some(param) = held.filter(|&p| Some(p) != last) else {
        return changed;
    };
    // The page decides which LFO a press belongs to (DRIVE and RES FREQ are targets of both).
    let b = &BANKS[state.tab.min(1)];
    let Some(k) = b.targets.iter().position(|&(p, _)| p == param) else {
        return changed;
    };
    let at = (b.amt)(k);
    let mapped = (module.params[at] - 0.5).abs() > 1e-4;
    if map_on(state) {
        if mapped {
            module.params[at] = 0.5;
        } else {
            module.params[at] = 0.75;
        }
        changed.push(at);
        crate::haptics::fine(ui.ctx());
    }
    if mapped || module.params[at] != 0.5 {
        let sel = if b.targets.len() > 1 {
            k as f32 / (b.targets.len() - 1) as f32
        } else {
            0.0
        };
        if module.params[b.sel] != sel {
            module.params[b.sel] = sel;
            changed.push(b.sel);
        }
    }
    changed
}

/// A seed that differs on every press.
fn seed(ui: &Ui) -> u64 {
    (ui.input(|i| i.time) * 1000.0) as u64 ^ ui.ctx().cumulative_frame_nr().rotate_left(32)
}

/// Writes `pattern` into slot `slot`; the params it changed.
fn write(params: &mut [f32], slot: usize, pattern: &[s::Step; s::STEPS]) -> Vec<usize> {
    let mut changed = Vec::new();
    for (i, step) in pattern.iter().enumerate() {
        let at = s::PATTERN0 + slot * s::STEPS + i;
        let value = s::encode(*step);
        if (params[at] - value).abs() > 1e-6 {
            params[at] = value;
            changed.push(at);
        }
    }
    changed
}

/// Writes the pattern the Seed param and the macros give into the slot that is shown.
fn write_seed(params: &mut [f32]) -> Vec<usize> {
    let slot = s::slot_of(params[s::SLOT]);
    let generator = s::Generator::from_params(params);
    let pattern = s::generate(s::seed_of(params[s::SEED]), generator);
    write(params, slot, &pattern)
}

/// The top row: the die (a new pattern), MUTATE, FILL (held), LOCK and LIVE in one rail; the patterns A to D and the CHAIN in
/// the other.
fn top_keys(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    if module.params.len() < s::PARAMS {
        return Vec::new();
    }
    let m = cx.m;
    let ctx = ui.ctx().clone();
    let split = rect.left() + rect.width() * 0.545;
    let (left, right) = rect.split_left_right_at_x(split);
    let light = |on: bool| on.then_some(ink);
    let locked = module.params[s::LOCK] > 0.5;
    let live = module.params[s::LIVE] > 0.5;
    // A fill that sounds lights its key, whoever started it.
    let filling = super::live_analysis_fast(ui, module.instance_id)
        .is_some_and(|slab| slab.get(2).is_some_and(|&f| f > 0.5));
    let keys = [
        Key {
            face: Some(draw_die),
            weight: 0.9,
            ..Key::new("", None)
        },
        Key {
            weight: 1.35,
            ..Key::new("MUTATE", None)
        },
        Key::new("FILL", light(filling)),
        Key::new("LOCK", light(locked)),
        Key::new("LIVE", light(live)),
    ];
    let touch = gear::rail(ui, cx, id, left.with_max_x(split - m.u(0.12)), &keys);
    let mut changed = Vec::new();
    // Each key feels like what it does: a made pattern clicks, a locked slot refuses, a fill rolls, LOCK switches.
    match touch.tapped {
        Some(0 | 1) if locked => crate::haptics::play(&ctx, crate::haptics::Kind::Reject),
        Some(0) => {
            crate::haptics::strong(&ctx);
            // A new seed, kept in the Seed param: the pattern can be found again by its number.
            let n = (seed(ui) % s::SEEDS as u64) as usize;
            module.params[s::SEED] = s::seed_value(n);
            changed.push(s::SEED);
            changed.extend(write_seed(&mut module.params));
        }
        Some(1) => {
            crate::haptics::fine(&ctx);
            let slot = s::slot_of(module.params[s::SLOT]);
            let current = s::read_pattern(&module.params, slot);
            let generator = s::Generator::from_params(&module.params);
            let pattern = s::mutate(&current, seed(ui), generator);
            changed.extend(write(&mut module.params, slot, &pattern));
        }
        Some(3) => {
            crate::haptics::toggle(&ctx, !locked);
            module.params[s::LOCK] = if locked { 0.0 } else { 1.0 };
            changed.push(s::LOCK);
        }
        Some(4) => {
            crate::haptics::toggle(&ctx, !live);
            module.params[s::LIVE] = if live { 0.0 } else { 1.0 };
            changed.push(s::LIVE);
        }
        _ => {}
    }
    // FILL plays only while it is held: the press rolls a new fill number and switches the fill on, the release switches it
    // off again. A FILL that automation switched on is left alone.
    let by_hand = id.with("fill held by hand");
    let was_down = ui.data(|d| d.get_temp::<bool>(by_hand)).unwrap_or(false);
    let down = touch.held == Some(2);
    if down && !was_down {
        crate::haptics::play(&ctx, crate::haptics::Kind::Roll);
        module.params[s::FILL] = 1.0;
        let old = (module.params[s::FILL_NUM] * (s::FILLS - 1) as f32).round() as usize;
        let mut n = (seed(ui) % s::FILLS as u64) as usize;
        if n == old {
            n = (n + 1) % s::FILLS;
        }
        module.params[s::FILL_NUM] = n as f32 / (s::FILLS - 1) as f32;
        changed.extend([s::FILL, s::FILL_NUM]);
    } else if !down && was_down {
        module.params[s::FILL] = 0.0;
        changed.push(s::FILL);
    }
    ui.data_mut(|d| d.insert_temp(by_hand, down));

    // A to D show (and edit) that pattern, CHAIN the chain; the chain goes on playing whichever is shown.
    let shown = if module.params[s::CHAIN_VIEW] >= 0.5 {
        4
    } else {
        s::slot_of(module.params[s::SLOT])
    };
    let slots: Vec<Key> = ["A", "B", "C", "D", "CHAIN"]
        .iter()
        .enumerate()
        .map(|(k, name)| Key {
            weight: if k == 4 { 1.4 } else { 1.0 },
            ..Key::new(name, light(shown == k))
        })
        .collect();
    let slot_id = id.with("slots");
    let right = right.with_min_x(split + m.u(0.12));
    if let Some(k) = gear::rail(ui, cx, slot_id, right, &slots).tapped {
        crate::haptics::fine(&ctx);
        module.params[s::CHAIN_VIEW] = if k == 4 { 1.0 } else { 0.0 };
        changed.push(s::CHAIN_VIEW);
        if k < 4 {
            module.params[s::SLOT] = k as f32 / 3.0;
            changed.push(s::SLOT);
        }
    }
    crate::ui::widgets::add_field(ui, slot_id, slot_id, right, s::SLOT);
    // With LIVE on, a turn of the generator's macros writes the pattern again from the same seed, so that one setting
    // always gives one pattern.
    let macros: Vec<f32> = LIVE_PARAMS.iter().map(|&i| module.params[i]).collect();
    let before: Option<Vec<f32>> = ui.data(|d| d.get_temp(id.with("macros")));
    let turned = before.is_some_and(|b| b != macros);
    ui.data_mut(|d| d.insert_temp(id.with("macros"), macros));
    if turned && module.params[s::LIVE] > 0.5 && module.params[s::LOCK] <= 0.5 {
        changed.extend(write_seed(&mut module.params));
    }
    changed
}

/// The pattern's settings in one line. A new seed writes the pattern from it at once.
fn settings_line(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    _: Color32,
) -> Vec<usize> {
    if module.params.len() < s::PARAMS {
        return Vec::new();
    }
    gear::glass(ui.painter(), cx, rect, cx.m.u(0.24));
    let mut scale = names(s::SCALE, "SCALE", &s::SCALES);
    scale.span = 1.7;
    let seeds = Spec {
        count: s::SEEDS,
        name: Box::new(|i| format!("#{}", i + 1)),
        down: true,
        ..names(s::SEED, "SEED", &[""])
    };
    let specs = [
        scale,
        names(s::ROOT, "KEY", &s::ROOTS),
        numbers(s::OCTAVE, "OCT", 5, -2, ""),
        numbers(s::TRANSPOSE, "TRANSP", 25, -12, ""),
        names(s::RATE, "RATE", &s::RATE_NAMES),
        numbers(s::LENGTH, "LENGTH", s::STEPS, 1, ""),
        names(s::DIRECTION, "DIR", &["FWD", "BWD", "PING", "RAND"]),
        names(s::LOOP, "LOOP", &["RST", "FREE"]),
        seeds,
    ];
    let mut changed = scrub_row(ui, cx, id, rect, module, false, &specs);
    if changed.contains(&s::SEED) && module.params[s::LOCK] <= 0.5 {
        changed.extend(write_seed(&mut module.params));
    }
    changed
}

/// A die showing five: the GENERATE button's face.
fn draw_die(ui: &Ui, r: Rect, ink: Color32) {
    let side = r.width().min(r.height()) * 0.62;
    let die = Rect::from_center_size(r.center(), vec2(side, side));
    let painter = ui.painter();
    painter.rect_stroke(
        die,
        side * 0.22,
        Stroke::new(side * 0.09, ink),
        StrokeKind::Inside,
    );
    for (dx, dy) in [
        (-1.0, -1.0),
        (1.0, -1.0),
        (0.0, 0.0),
        (-1.0, 1.0),
        (1.0, 1.0),
    ] {
        painter.circle_filled(
            pos2(
                die.center().x + dx * side * 0.26,
                die.center().y + dy * side * 0.26,
            ),
            side * 0.08,
            ink,
        );
    }
}

/// One scrub switch: its param, caption, how many items it has, their names and how wide it is (a share of the row).
pub(super) struct Spec<'a> {
    pub param: usize,
    pub caption: &'a str,
    pub count: usize,
    pub name: Box<dyn Fn(usize) -> String + 'a>,
    pub span: f32,
    /// The param the long-press menu (automation) belongs to, when it is not `param`.
    pub menu: Option<usize>,
    /// A drag down steps on (the seed: owner, day 14).
    pub down: bool,
}

/// [`Spec::menu`] of a switch that turns no param of the module.
pub(super) const NO_MENU: usize = usize::MAX;

/// A switch over a list of names.
pub(super) fn names<'a>(param: usize, caption: &'a str, items: &'a [&'a str]) -> Spec<'a> {
    Spec {
        param,
        caption,
        count: items.len(),
        name: Box::new(move |i| items[i.min(items.len() - 1)].to_string()),
        span: 1.0,
        menu: None,
        down: false,
    }
}

/// A switch over `count` numbers shown as `first + i`.
fn numbers<'a>(
    param: usize,
    caption: &'a str,
    count: usize,
    first: i32,
    suffix: &'static str,
) -> Spec<'a> {
    Spec {
        param,
        caption,
        count,
        name: Box::new(move |i| {
            let n = first + i as i32;
            if first < 0 && n > 0 {
                format!("+{n}{suffix}")
            } else {
                format!("{n}{suffix}")
            }
        }),
        span: 1.0,
        menu: None,
        down: false,
    }
}

/// The scrub switches of a row: drag up and down to go through the items, a tap goes on. `boxed`: each in a dark window of
/// its own; else they share the one drawn under them.
pub(super) fn scrub_row(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    boxed: bool,
    specs: &[Spec],
) -> Vec<usize> {
    if specs.iter().any(|sp| sp.param >= module.params.len()) {
        return Vec::new();
    }
    let m = cx.m;
    let gap = m.u(0.25);
    let shares: f32 = specs.iter().map(|sp| sp.span).sum();
    let unit_w = (rect.width() - gap * (specs.len() - 1) as f32) / shares;
    let mut changed = Vec::new();
    let mut x = rect.left();
    for (k, spec) in specs.iter().enumerate() {
        let w = unit_w * spec.span;
        let r = Rect::from_min_size(pos2(x, rect.top()), vec2(w, rect.height()));
        x += w + gap;
        ui.interact(r, id.with(k), Sense::click_and_drag());
        // A knob's menu on a long press: Reset, MIDI link, Add automation track (the panel adds it).
        // A switch over no param has none.
        let menu = spec.menu.unwrap_or(spec.param);
        if menu != NO_MENU {
            crate::ui::widgets::add_field(ui, id, id.with(k), r, menu);
        }
        let count = spec.count;
        let current =
            ((count - 1) as f32 * module.params[spec.param].clamp(0.0, 1.0)).round() as usize;
        let (acc_id, down_id) = (id.with((k, "acc")), id.with((k, "down")));
        let axis_id = id.with((k, "axis"));
        let mut next = current;
        // A long list (the seeds) goes faster than a short one.
        let step = if count > 100 { m.u(0.15) } else { m.u(0.7) };
        for touch in touches(ui, id.with(k)) {
            match touch {
                Touch::Press(_) => ui.data_mut(|d| {
                    d.insert_temp(acc_id, 0.0f32);
                    d.insert_temp(down_id, true);
                    d.remove::<bool>(axis_id);
                }),
                Touch::Drag(_, delta) => {
                    // A drag that starts sideways is no scrub: only an up and down drag turns the switch.
                    let vertical = ui.data_mut(|d| {
                        *d.get_temp_mut_or_insert_with(axis_id, || delta.y.abs() >= delta.x.abs())
                    });
                    if !vertical {
                        continue;
                    }
                    let mut acc: f32 = ui.data(|d| d.get_temp(acc_id)).unwrap_or(0.0);
                    acc -= if spec.down { -delta.y } else { delta.y };
                    while acc >= step {
                        next = (next + 1).min(count - 1);
                        acc -= step;
                    }
                    while acc <= -step {
                        next = next.saturating_sub(1);
                        acc += step;
                    }
                    ui.data_mut(|d| d.insert_temp(acc_id, acc));
                }
                Touch::Release { tap, .. } => {
                    if tap {
                        next = (next + 1) % count;
                    }
                    ui.data_mut(|d| d.remove::<bool>(down_id));
                }
            }
        }
        if next != current {
            crate::haptics::fine(ui.ctx());
            module.params[spec.param] = next as f32 / (count - 1) as f32;
            changed.push(spec.param);
        }
        let pressed = ui.data(|d| d.get_temp::<bool>(down_id)).unwrap_or(false);
        let painter = ui.painter();
        if boxed {
            gear::glass(painter, cx, r, m.u(0.24));
        } else if k > 0 {
            let x = r.left() - gap / 2.0;
            let inset = r.height() * 0.24;
            painter.line_segment(
                [pos2(x, r.top() + inset), pos2(x, r.bottom() - inset)],
                Stroke::new(m.t() * 0.4, gear::ink(cx, 0.16)),
            );
        }
        if pressed {
            painter.rect_filled(r, m.u(0.24), Color32::from_white_alpha(14));
        }
        // The caption over the value, each in its own half and never wider than the cell.
        let (upper, lower) = r
            .shrink2(vec2(m.u(0.1), r.height() * 0.1))
            .split_top_bottom_at_fraction(0.44);
        let centre = Align2::CENTER_CENTER;
        gear::label(
            painter,
            cx,
            upper,
            centre,
            spec.caption,
            7,
            gear::ink(cx, 0.5),
        );
        let value = (spec.name)(next.min(count - 1));
        gear::label(painter, cx, lower, centre, &value, 9, gear::ink(cx, 1.0));
    }
    changed
}

/// The params whose turn writes the pattern again while LIVE is on.
const LIVE_PARAMS: [usize; 6] = [
    s::DENSITY,
    s::JUMPS,
    s::ACCENTS,
    s::SLIDES,
    s::SCALE,
    s::LENGTH,
];

/// The entry names of the chain's palette and cells: empty, A to D, FILL.
const CHAIN_NAMES: [&str; 6] = ["-", "A", "B", "C", "D", "FILL"];

/// The chain: a palette (the brush: A, B, C, D, FILL or an eraser) over the 16 cells. A finger on a cell paints the
/// brush into it, dragging across cells paints each; a cell that already holds the brush is cleared instead (the whole
/// swipe then clears). The chain ends at the first empty cell; the cell that plays shows lit.
fn chain_grid(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    if module.params.len() < s::PARAMS {
        return Vec::new();
    }
    let (m, colors) = (cx.m, &cx.theme.colors);
    let text = colors.text.to_color32();
    gear::glass(ui.painter(), cx, rect, m.u(0.24));
    let gap = m.u(0.2);
    // Laid out like a recorder: a head (caption, length, play switch), the chain as a strip of small blocks, and
    // under it big keys that append a pattern at the end. No brush, no empty giant cells.
    let inner = rect.shrink2(vec2(m.u(0.35), m.u(0.35)));
    let head_h = m.u(1.2);
    let head = Rect::from_min_size(inner.min, vec2(inner.width(), head_h));
    let switch = Rect::from_min_size(
        pos2(head.right() - m.u(3.8), head.top()),
        vec2(m.u(3.8), head_h),
    );
    let cols = s::CHAIN_STEPS;
    let rows = s::CHAIN_STEPS / cols;
    let block_h = m.u(1.7);
    let strip = Rect::from_min_size(
        pos2(inner.left(), head.bottom() + gap * 2.0),
        vec2(
            inner.width(),
            block_h * rows as f32 + gap * (rows - 1) as f32,
        ),
    );
    let block_w = (strip.width() - gap * (cols - 1) as f32) / cols as f32;
    let block = |i: usize| {
        let (r, c) = (i / cols, i % cols);
        Rect::from_min_size(
            pos2(
                strip.left() + c as f32 * (block_w + gap),
                strip.top() + r as f32 * (block_h + gap),
            ),
            vec2(block_w, block_h),
        )
    };
    // Keys: A B C D FILL and a back key, one row, taking the rest of the room.
    let keys = Rect::from_min_max(pos2(inner.left(), strip.bottom() + gap * 4.5), inner.max);
    let (key_cols, key_rows) = (6usize, 1usize);
    let key_w = (keys.width() - gap * (key_cols - 1) as f32) / key_cols as f32;
    let key_h = ((keys.height() - gap) / key_rows as f32).min(m.u(5.0));
    let key = |k: usize| {
        let (r, c) = (k / key_cols, k % key_cols);
        Rect::from_min_size(
            pos2(
                keys.left() + c as f32 * (key_w + gap),
                keys.top() + r as f32 * (key_h + gap),
            ),
            vec2(key_w, key_h),
        )
    };
    ui.interact(rect, id, Sense::click_and_drag());
    let mut changed = Vec::new();
    let len = s::chain_len(&module.params);
    let read =
        |params: &[f32]| -> Vec<u8> { (0..len).map(|i| s::chain_entry(params, i)).collect() };
    for touch in touches(ui, id) {
        let Touch::Release { at, tap: true, .. } = touch else {
            continue;
        };
        let mut list = read(&module.params);
        let mut edited = false;
        if switch.contains(at) {
            let on = module.params[s::CHAIN_ON] < 0.5;
            module.params[s::CHAIN_ON] = if on { 1.0 } else { 0.0 };
            changed.push(s::CHAIN_ON);
            crate::haptics::toggle(ui.ctx(), on);
        } else if let Some(k) = (0..6).find(|&k| key(k).contains(at)) {
            if k < 5 && list.len() < s::CHAIN_STEPS {
                list.push(k as u8 + 1);
                edited = true;
            } else if k == 5 && !list.is_empty() {
                list.pop();
                edited = true;
            }
        } else if let Some(i) = (0..len).find(|&i| block(i).contains(at)) {
            // A block that is tapped leaves the chain, and the ones after it move up.
            list.remove(i);
            edited = true;
        }
        if edited {
            for i in 0..s::CHAIN_STEPS {
                let v = list.get(i).copied().unwrap_or(0);
                if s::chain_entry(&module.params, i) != v {
                    changed.push(s::set_chain_entry(&mut module.params, i, v));
                }
            }
            crate::haptics::play(ui.ctx(), crate::haptics::Kind::Tick);
        }
    }
    changed.dedup();
    let playing = super::live_analysis_fast(ui, module.instance_id)
        .and_then(|slab| slab.get(s::VIEW_STEP).copied())
        .filter(|&v| v >= 0.0)
        .map(|v| v as usize);
    let len = s::chain_len(&module.params);
    let chain_on = module.params[s::CHAIN_ON] >= 0.5;
    let painter = ui.painter();
    let dark = Color32::from_black_alpha(230);
    painter.text(
        pos2(head.left() + m.u(0.1), head.center().y),
        Align2::LEFT_CENTER,
        "CHAIN",
        m.font_id(FontSize::Pt10),
        text.gamma_multiply(0.7),
    );
    painter.text(
        pos2(switch.left() - m.u(0.5), head.center().y),
        Align2::RIGHT_CENTER,
        if len == 0 {
            "EMPTY".to_string()
        } else {
            format!("{len} / {}", s::CHAIN_STEPS)
        },
        m.font_id(FontSize::Pt10),
        text.gamma_multiply(0.5),
    );
    painter.rect_filled(
        switch,
        m.u(0.5),
        if chain_on {
            ink
        } else {
            Color32::from_black_alpha(90)
        },
    );
    painter.text(
        switch.center(),
        Align2::CENTER_CENTER,
        if chain_on { "PLAYING" } else { "OFF" },
        m.font_id(FontSize::Pt10),
        if chain_on {
            dark
        } else {
            text.gamma_multiply(0.6)
        },
    );
    for i in 0..s::CHAIN_STEPS {
        let r = block(i);
        let entry = s::chain_entry(&module.params, i);
        if i >= len {
            painter.rect_filled(r, m.u(0.4), Color32::from_black_alpha(40));
            continue;
        }
        let lit = chain_on && playing == Some(i);
        painter.rect_filled(
            r,
            m.u(0.4),
            ink.gamma_multiply(if lit { 1.0 } else { 0.85 }),
        );
        if lit {
            painter.rect_stroke(
                r,
                m.u(0.4),
                Stroke::new(m.u(0.2), Color32::WHITE),
                eframe::egui::StrokeKind::Inside,
            );
        }
        let room = r.shrink(m.u(0.06));
        let color = Color32::from_black_alpha(if lit { 230 } else { 190 });
        let name = CHAIN_NAMES[usize::from(entry)];
        gear::label(painter, cx, room, Align2::CENTER_CENTER, name, 12, color);
    }
    painter.text(
        pos2(keys.left() + m.u(0.1), keys.top() - gap * 1.8),
        Align2::LEFT_CENTER,
        "TAP TO ADD   -   TAP A BLOCK TO REMOVE IT",
        m.font_id(FontSize::Pt8),
        text.gamma_multiply(0.4),
    );
    for k in 0..6 {
        let r = key(k);
        painter.rect_filled(r, m.u(0.6), Color32::from_black_alpha(85));
        painter.text(
            r.center(),
            Align2::CENTER_CENTER,
            if k == 5 { "DEL" } else { CHAIN_NAMES[k + 1] },
            m.font_id(FontSize::Pt14),
            if k == 5 {
                text.gamma_multiply(0.6)
            } else {
                ink
            },
        );
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every control of the card has its own `#n`: two controls with one number work as one.
    #[test]
    fn every_control_has_its_own_number() {
        let panel = panel();
        let mut ids: Vec<u32> = panel.root.leaves().iter().map(|l| l.id).collect();
        let count = ids.len();
        ids.sort_unstable();
        let twice: Vec<u32> = ids
            .windows(2)
            .filter(|w| w[0] == w[1])
            .map(|w| w[0])
            .collect();
        ids.dedup();
        assert_eq!(
            ids.len(),
            count,
            "a control number is used twice: {twice:?}"
        );
    }
}
