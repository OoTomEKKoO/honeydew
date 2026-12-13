//! The Sting panel (type 1017): three pages (SEQ, SOUND, DRIVE). SEQ has every control of the pattern generator in a
//! compact card: GENERATE, MUTATE, FILL and LOCK, the pattern slots A to D, six switches that scrub (scale, root, length,
//! direction, rate, loop) and six macro knobs. With EXPAND a piano roll of the pattern opens over them: the notes as
//! blocks on the keys, an accent as a bright block, a slide as a bridge to the next note, a rest as a gap. A tap on a
//! step sets its note (or clears it), the two strips under the roll switch a step's accent and slide.

use eframe::egui::{Align2, Color32, Id, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use honeydew_audio::sting as s;

use super::trance_gate::pills;
use crate::metrics::FontSize;
use crate::panels::build::*;
use crate::panels::{Ink, PanelState};
use crate::song::ModuleInstance;
use crate::ui::{Touch, UiCtx, touches};

/// `EXPAND`: the card grows and the piano roll shows (screen only).
const EXPAND: u32 = 20;
const BUTTONS: f32 = 1.5;
const SCRUB: f32 = 1.3;
/// The air inside a group's soft backdrop, above and below its rows, and the gap between groups.
const PAD: f32 = 0.4;
const KNOBS: f32 = 2.8;
/// The card's height in U: the tab strip, the rows and the card's header and bottom edge.
pub const HEIGHT: f32 = 1.25 + BUTTONS + 4.0 * SCRUB + 3.0 * PAD + KNOBS + PAD + 1.5;
/// With `EXPAND` the card is this much taller, for the roll.
pub const EXPANDED_HEIGHT: f32 = HEIGHT + 9.0;
/// The semitones the roll shows: two octaves and the top note.
const ROWS: usize = 25;

pub fn expanded(state: &PanelState) -> bool {
    // Only the SEQ page has a roll to open: the other pages keep their height.
    (state.tab == 0 || state.tab2 == Some(0))
        && state.settings.get(&EXPAND).is_some_and(|&v| v >= 0.5)
}

fn knob_cell(id: u32, label: &'static str, param: usize) -> Part {
    knob(id, label)
        .p(param)
        .label_ink(Ink::TextMuted)
        .font(FontSize::Pt10)
        .margins(0.1, 0.1, 0.1, 0.1)
}

/// A very soft dark plate behind a group of controls.
fn backdrop(
    ui: &mut Ui,
    cx: &UiCtx,
    _: Id,
    rect: Rect,
    _: &mut ModuleInstance,
    _: &mut PanelState,
    _: Color32,
) -> Vec<usize> {
    ui.painter()
        .rect_filled(rect, cx.m.u(0.6), Color32::from_black_alpha(46));
    Vec::new()
}

/// `content` on a soft backdrop; `id` is the backdrop's control id.
fn group(id: u32, content: Part) -> Part {
    layer([
        display(id).draw(backdrop).margins(0.05, 0.1, 0.05, 0.1),
        content.margins(0.2, 0.25, 0.2, 0.25),
    ])
}

/// A row of one scrub display, `rows` high.
fn scrub_part(id: u32, draw: Draw) -> Part {
    display(id).draw(draw).margins(0.05, 0.0, 0.05, 0.0)
}

pub(in crate::panels) fn panel() -> Panel {
    Panel::new(vstack([
        tabs(0, "SEQ · SOUND · DRIVE").h(Size::U(1.25)),
        // The SEQ page.
        vstack([
            hstack([
                display(2).draw(buttons).margins(0.1, 0.05, 0.1, 0.05),
                text_toggle(EXPAND, "EXPAND").w(Size::U(3.2)),
            ])
            .h(Size::U(BUTTONS)),
            hstack([display(3).draw(roll).margins(0.1, 0.1, 0.1, 0.1)])
                .h(Size::Flex(1.0))
                .show(Show::Setting(EXPAND, 1)),
            // The pattern: which slot, which seed, whether the knobs rewrite it.
            group(15, scrub_part(4, scrubs_pattern)).h(Size::U(SCRUB + PAD)),
            // The notes: scale, root, transpose, octave and the length.
            group(
                16,
                vstack([scrub_part(5, scrubs_key), scrub_part(12, scrubs_shift)]),
            )
            .h(Size::U(2.0 * SCRUB + PAD)),
            // How it plays.
            group(17, scrub_part(13, scrubs_play)).h(Size::U(SCRUB + PAD)),
            group(
                18,
                hstack([
                    knob_cell(6, "DENSITY", s::DENSITY),
                    knob_cell(7, "TYPES", s::TYPES),
                    knob_cell(8, "JUMPS", s::JUMPS),
                    knob_cell(9, "ACCENT", s::ACCENTS),
                    knob_cell(10, "SLIDE", s::SLIDES),
                    knob_cell(11, "SWING", s::SWING),
                    knob_cell(14, "RATCHET", s::RATCHET),
                ]),
            )
            .h(Size::U(KNOBS + PAD)),
        ])
        .show(Show::Tab(0)),
        // The SOUND page: the filter and its envelope, the oscillator and the voice.
        vstack([
            group(
                31,
                vstack([
                    hstack([
                        knob_cell(21, "CUTOFF", 2),
                        knob_cell(22, "RESO", 3),
                        knob_cell(23, "ENV MOD", 4),
                        knob_cell(24, "DECAY", 5),
                        knob_cell(25, "ACCENT", 6),
                        knob_cell(32, "KEY TRACK", s::KEY_TRACK),
                    ]),
                    hstack([
                        knob_cell(33, "ATTACK", s::ENV_ATTACK),
                        knob_cell(34, "CURVE", s::ENV_CURVE),
                        knob_cell(37, "WOBBLE", s::WOBBLE),
                        display(29).draw(filter_scrub).w(Size::Flex(3.0)),
                    ]),
                ]),
            )
            .h(Size::Flex(2.0)),
            group(
                38,
                hstack([
                    knob_cell(27, "SUB", s::SUB),
                    knob_cell(28, "DETUNE", s::DETUNE),
                    knob_cell(35, "UNISON", s::UNISON),
                    knob_cell(36, "NOISE", s::NOISE),
                    knob_cell(30, "SLIDE TIME", s::SLIDE_TIME),
                    v_slider(26, "WAVE").p(1),
                ]),
            )
            .h(Size::Flex(1.0)),
        ])
        .show(Show::Tab(1)),
        // The DRIVE page, as the Transistor Bass's.
        vstack([
            hstack([
                toggle(41, "").p(7),
                knob_cell(42, "DRIVE HP", 8),
                knob_cell(43, "DRIVE", 9),
                knob_cell(44, "DRIVE VOL.", 10),
            ]),
            hstack([
                v_slider(45, "PW").p(11),
                v_slider(46, "LFO SPEED").p(12),
                v_slider(47, "LFO->PW").p(13),
            ]),
        ])
        .show(Show::Tab(2)),
    ]))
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

/// GENERATE, MUTATE, FILL and LOCK.
fn buttons(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    _ink: Color32,
) -> Vec<usize> {
    if module.params.len() < s::PARAMS {
        return Vec::new();
    }
    let locked = module.params[s::LOCK] > 0.5;
    let labels = [
        "GENERATE",
        "MUTATE",
        "FILL",
        if locked { "LOCKED" } else { "LOCK" },
    ];
    let Some(k) = pills(ui, cx, id, rect, &labels, &[2.4, 1.6, 1.0, 1.2]) else {
        return Vec::new();
    };
    let slot = s::slot_of(module.params[s::SLOT]);
    let generator = s::Generator::from_params(&module.params);
    crate::haptics::fine(ui.ctx());
    match k {
        // A locked slot is left alone by the two that rewrite it.
        0 if !locked => {
            // A new seed, kept in the Seed param: the pattern can be found again by its number.
            let n = (seed(ui) % s::SEEDS as u64) as usize;
            module.params[s::SEED] = s::seed_value(n);
            let pattern = s::generate(s::seed_of(module.params[s::SEED]), generator);
            let mut changed = write(&mut module.params, slot, &pattern);
            changed.push(s::SEED);
            changed
        }
        1 if !locked => {
            let current = s::read_pattern(&module.params, slot);
            let pattern = s::mutate(&current, seed(ui), generator);
            write(&mut module.params, slot, &pattern)
        }
        2 => {
            module.params[s::FILL] = if module.params[s::FILL] > 0.5 {
                0.0
            } else {
                1.0
            };
            vec![s::FILL]
        }
        3 => {
            module.params[s::LOCK] = if locked { 0.0 } else { 1.0 };
            vec![s::LOCK]
        }
        _ => Vec::new(),
    }
}

/// One scrub switch: its param, caption, how many items it has, their names and how wide it is (a share of the row).
struct Spec<'a> {
    param: usize,
    caption: &'a str,
    count: usize,
    name: Box<dyn Fn(usize) -> String + 'a>,
    span: f32,
}

/// A switch over a list of names.
fn names<'a>(param: usize, caption: &'a str, items: &'a [&'a str]) -> Spec<'a> {
    Spec {
        param,
        caption,
        count: items.len(),
        name: Box::new(move |i| items[i.min(items.len() - 1)].to_string()),
        span: 1.0,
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
    }
}

/// The scrub switches of a row: drag up and down to go through the items, a tap goes on.
fn scrub_row(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    specs: &[Spec],
) -> Vec<usize> {
    if module.params.len() < s::PARAMS {
        return Vec::new();
    }
    let (m, colors) = (cx.m, &cx.theme.colors);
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
        let count = spec.count;
        let current =
            ((count - 1) as f32 * module.params[spec.param].clamp(0.0, 1.0)).round() as usize;
        let (acc_id, down_id) = (id.with((k, "acc")), id.with((k, "down")));
        let mut next = current;
        // A long list (the seeds) goes faster than a short one.
        let step = if count > 40 { m.u(0.15) } else { m.u(0.7) };
        for touch in touches(ui, id.with(k)) {
            match touch {
                Touch::Press(_) => ui.data_mut(|d| {
                    d.insert_temp(acc_id, 0.0f32);
                    d.insert_temp(down_id, true);
                }),
                Touch::Drag(_, delta) => {
                    let mut acc: f32 = ui.data(|d| d.get_temp(acc_id)).unwrap_or(0.0);
                    acc -= delta.y;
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
        let fill = colors.control_fill.to_color32();
        ui.painter().rect_filled(
            r,
            m.u(0.4),
            if pressed {
                fill.gamma_multiply(1.6)
            } else {
                fill
            },
        );
        let text = colors.text.to_color32();
        ui.painter().text(
            pos2(r.left() + m.u(0.4), r.center().y),
            Align2::LEFT_CENTER,
            spec.caption,
            m.font_id(FontSize::Pt8),
            text.gamma_multiply(0.5),
        );
        ui.painter().text(
            pos2(r.right() - m.u(0.4), r.center().y),
            Align2::RIGHT_CENTER,
            (spec.name)(next.min(count - 1)),
            m.font_id(FontSize::Pt10),
            colors.accent.to_color32(),
        );
    }
    changed
}

const LENGTHS: [&str; 16] = [
    "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16",
];

/// The filter's type as a scrub switch, centred in its cell.
fn filter_scrub(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    _ink: Color32,
) -> Vec<usize> {
    let r = Rect::from_center_size(rect.center(), vec2(rect.width(), cx.m.u(SCRUB)));
    scrub_row(
        ui,
        cx,
        id,
        r,
        module,
        &[names(
            s::SLOPE,
            "FILTER",
            &["LP 24", "LP 12", "LP 6", "BAND", "HIGH", "NOTCH"],
        )],
    )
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

/// Row one: the pattern slot, the seed and LIVE. A new seed writes the slot's pattern from it at once; with LIVE on,
/// a turn of the generator's macros writes it again from the same seed, so one setting always gives one pattern.
fn scrubs_pattern(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    _ink: Color32,
) -> Vec<usize> {
    if module.params.len() < s::PARAMS {
        return Vec::new();
    }
    let slots = ["A", "B", "C", "D"];
    let mut changed = scrub_row(
        ui,
        cx,
        id,
        rect,
        module,
        &[
            names(s::SLOT, "PATTERN", &slots),
            Spec {
                param: s::SEED,
                caption: "SEED",
                count: s::SEEDS,
                name: Box::new(|i| format!("#{}", i + 1)),
                span: 1.3,
            },
            names(s::LIVE, "LIVE", &["OFF", "ON"]),
        ],
    );
    let macros: Vec<f32> = LIVE_PARAMS.iter().map(|&i| module.params[i]).collect();
    let before: Option<Vec<f32>> = ui.data(|d| d.get_temp(id.with("macros")));
    ui.data_mut(|d| d.insert_temp(id.with("macros"), macros.clone()));
    let turned = before.is_some_and(|b| b != macros);
    let new_seed = changed.contains(&s::SEED);
    if module.params[s::LOCK] <= 0.5 && (new_seed || (turned && module.params[s::LIVE] > 0.5)) {
        let slot = s::slot_of(module.params[s::SLOT]);
        let generator = s::Generator::from_params(&module.params);
        let pattern = s::generate(s::seed_of(module.params[s::SEED]), generator);
        changed.extend(write(&mut module.params, slot, &pattern));
    }
    changed
}

/// Row two: the scale (every scale of the app) and the root.
fn scrubs_key(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    _ink: Color32,
) -> Vec<usize> {
    let mut scale = names(s::SCALE, "SCALE", &s::SCALES);
    scale.span = 1.5;
    let mut root = names(s::ROOT, "ROOT", &s::ROOTS);
    root.span = 0.75;
    scrub_row(
        ui,
        cx,
        id,
        rect,
        module,
        &[scale, root, numbers(s::TRANSPOSE, "TRANSPOSE", 25, -12, "")],
    )
}

/// Row three: the octave and the pattern length.
fn scrubs_shift(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    _ink: Color32,
) -> Vec<usize> {
    scrub_row(
        ui,
        cx,
        id,
        rect,
        module,
        &[
            numbers(s::OCTAVE, "OCTAVE", 5, -2, ""),
            names(s::LENGTH, "LENGTH", &LENGTHS),
        ],
    )
}

/// Row four: direction, rate and loop.
fn scrubs_play(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    _ink: Color32,
) -> Vec<usize> {
    scrub_row(
        ui,
        cx,
        id,
        rect,
        module,
        &[
            names(s::DIRECTION, "DIR", &["FWD", "BWD", "PING", "RAND"]),
            names(s::RATE, "RATE", &s::RATE_NAMES),
            names(s::LOOP, "LOOP", &["RST", "FREE"]),
        ],
    )
}

/// Where the roll's parts lie in `rect`: the keys, the grid, and the two strips under it (accents, slides).
struct Layout {
    keys: Rect,
    grid: Rect,
    accents: Rect,
    slides: Rect,
}

impl Layout {
    fn new(rect: Rect, m: &crate::metrics::Metrics) -> Self {
        let strip = m.u(0.8);
        let roll = Rect::from_min_max(
            rect.min,
            pos2(rect.right(), rect.bottom() - 2.0 * strip - m.u(0.2)),
        );
        let keys_w = m.u(1.2);
        let grid = Rect::from_min_max(pos2(roll.left() + keys_w, roll.top()), roll.right_bottom());
        let cell = |row: f32| {
            Rect::from_min_size(
                pos2(grid.left(), roll.bottom() + m.u(0.1) + row * strip),
                vec2(grid.width(), strip),
            )
        };
        Self {
            keys: Rect::from_min_max(roll.min, pos2(roll.left() + keys_w, roll.bottom())),
            grid,
            accents: cell(0.0),
            slides: cell(1.0),
        }
    }

    fn row_height(&self) -> f32 {
        self.grid.height() / ROWS as f32
    }

    fn column(&self, x: f32) -> usize {
        (((x - self.grid.left()) / (self.grid.width() / s::STEPS as f32))
            .floor()
            .max(0.0) as usize)
            .min(s::STEPS - 1)
    }
}

/// The scale degree whose key lies nearest to semitone `semitone` over the root.
fn degree_near(scale: usize, semitone: i32) -> u8 {
    (0..s::degrees(scale))
        .min_by_key(|&d| (s::key_of(0, scale, d) - semitone).abs())
        .unwrap_or(0) as u8
}

/// The piano roll of the pattern, with its two strips; a tap edits a step.
fn roll(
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
    let layout = Layout::new(rect, m);
    let slot = s::slot_of(module.params[s::SLOT]);
    let scale = ((module.params[s::SCALE] * 6.0).round() as usize).min(6);
    let length = s::length_of(module.params[s::LENGTH]);
    let mut pattern = s::read_pattern(&module.params, slot);
    let mut changed = Vec::new();
    ui.interact(rect, id, Sense::click_and_drag());
    for touch in touches(ui, id) {
        let Touch::Release { at, tap: true, .. } = touch else {
            continue;
        };
        let i = layout.column(at.x);
        if i >= length {
            continue;
        }
        if layout
            .accents
            .contains(pos2(at.x, layout.accents.center().y))
            && at.y >= layout.accents.top()
            && at.y <= layout.accents.bottom()
        {
            if !pattern[i].rest {
                pattern[i].accent = !pattern[i].accent;
                changed.push(i);
            }
        } else if at.y >= layout.slides.top() && at.y <= layout.slides.bottom() {
            if !pattern[i].rest && i + 1 < length {
                pattern[i].slide = !pattern[i].slide;
                changed.push(i);
            }
        } else if layout.grid.contains(at) {
            let row = ((layout.grid.bottom() - at.y) / layout.row_height()).floor() as i32;
            let degree = degree_near(scale, row.clamp(0, ROWS as i32 - 1));
            if !pattern[i].rest && pattern[i].degree == degree {
                pattern[i] = s::Step::REST;
            } else {
                pattern[i] = s::Step {
                    rest: false,
                    degree,
                    ..pattern[i]
                };
            }
            changed.push(i);
        }
    }
    let mut written = Vec::new();
    for i in changed {
        let at = s::PATTERN0 + slot * s::STEPS + i;
        module.params[at] = s::encode(pattern[i]);
        written.push(at);
    }
    if !written.is_empty() {
        crate::haptics::fine(ui.ctx());
    }
    draw_roll(ui, cx, &layout, ink, &pattern, scale, length, module);
    let _ = colors;
    written
}

#[allow(clippy::too_many_arguments)]
fn draw_roll(
    ui: &mut Ui,
    cx: &UiCtx,
    layout: &Layout,
    ink: Color32,
    pattern: &[s::Step; s::STEPS],
    scale: usize,
    length: usize,
    module: &ModuleInstance,
) {
    let (m, colors) = (cx.m, &cx.theme.colors);
    let text = colors.text.to_color32();
    let painter = ui.painter();
    let (grid, rh) = (layout.grid, layout.row_height());
    painter.rect_filled(grid, m.u(0.3), text.gamma_multiply(0.06));
    let root = (module.params[s::ROOT] * 11.0).round() as i32;
    let lit: Vec<i32> = (0..s::degrees(scale))
        .map(|d| s::key_of(0, scale, d))
        .collect();
    for row in 0..ROWS {
        let top = grid.bottom() - (row as f32 + 1.0) * rh;
        let r = Rect::from_min_size(pos2(grid.left(), top), vec2(grid.width(), rh));
        let black = matches!((row as i32 + root).rem_euclid(12), 1 | 3 | 6 | 8 | 10);
        if black {
            painter.rect_filled(r, 0.0, Color32::from_black_alpha(40));
        }
        let key = Rect::from_min_size(pos2(layout.keys.left(), top), vec2(layout.keys.width(), rh))
            .shrink(0.5);
        let in_scale = lit.contains(&(row as i32));
        painter.rect_filled(
            key,
            m.u(0.1),
            if black {
                text.gamma_multiply(if in_scale { 0.3 } else { 0.12 })
            } else {
                text.gamma_multiply(if in_scale { 0.5 } else { 0.22 })
            },
        );
        if row % 12 == 0 {
            painter.text(
                key.center(),
                Align2::CENTER_CENTER,
                format!("{}{}", s::ROOTS[root as usize], 2 + row / 12),
                m.font_id(FontSize::Pt8),
                Color32::from_gray(235),
            );
        }
    }
    let w = grid.width() / s::STEPS as f32;
    for i in 0..=s::STEPS {
        let x = grid.left() + i as f32 * w;
        painter.line_segment(
            [pos2(x, grid.top()), pos2(x, grid.bottom())],
            Stroke::new(
                m.u(if i % 4 == 0 { 0.05 } else { 0.02 }),
                text.gamma_multiply(0.18),
            ),
        );
    }
    // The strips' names, in the key column.
    for (strip, name) in [(layout.accents, "ACC"), (layout.slides, "SLD")] {
        painter.text(
            pos2(layout.keys.center().x, strip.center().y),
            Align2::CENTER_CENTER,
            name,
            m.font_id(FontSize::Pt8),
            text.gamma_multiply(0.5),
        );
    }
    // The steps past the length are dimmed.
    if length < s::STEPS {
        painter.rect_filled(
            Rect::from_min_max(
                pos2(grid.left() + length as f32 * w, grid.top()),
                grid.right_bottom(),
            ),
            0.0,
            Color32::from_black_alpha(90),
        );
    }
    let row_of =
        |step: &s::Step| (s::key_of(0, scale, usize::from(step.degree)) as usize).min(ROWS - 1);
    for (i, step) in pattern.iter().enumerate().take(length) {
        let x = grid.left() + i as f32 * w;
        // The accent and slide strips: a dot per step.
        let dot = |strip: Rect, on: bool| {
            let c = pos2(x + w * 0.5, strip.center().y);
            if on {
                painter.circle_filled(c, m.u(0.22), ink);
            } else {
                painter.circle_stroke(
                    c,
                    m.u(0.22),
                    Stroke::new(m.u(0.05), text.gamma_multiply(0.25)),
                );
            }
        };
        dot(layout.accents, step.accent && !step.rest);
        dot(layout.slides, step.slide && !step.rest);
        if step.rest {
            continue;
        }
        let row = row_of(step);
        let top = grid.bottom() - (row as f32 + 1.0) * rh;
        let note =
            Rect::from_min_size(pos2(x + w * 0.06, top + rh * 0.1), vec2(w * 0.88, rh * 0.8));
        let colour = if step.accent {
            ink
        } else {
            ink.gamma_multiply(0.55)
        };
        painter.rect_filled(note, m.u(0.12), colour);
        if step.accent {
            painter.rect_stroke(
                note,
                m.u(0.12),
                Stroke::new(m.u(0.06), Color32::from_gray(235)),
                StrokeKind::Outside,
            );
        }
        // A slide: a bridge from the note's end to the next note's height.
        if step.slide
            && let Some(next) = pattern.get(i + 1).filter(|n| !n.rest && i + 1 < length)
        {
            let ny = grid.bottom() - (row_of(next) as f32 + 0.5) * rh;
            painter.line_segment(
                [
                    pos2(note.right(), note.center().y),
                    pos2(x + w + w * 0.06, ny),
                ],
                Stroke::new(m.u(0.1), ink.gamma_multiply(0.7)),
            );
        }
    }
    // The step that sounds now: a faint column.
    if let Some(slab) = super::live_analysis_fast(ui, module.instance_id)
        && let Some(&at) = slab.first()
        && at >= 0.0
    {
        let i = at as usize;
        let column = Rect::from_min_size(
            pos2(grid.left() + i as f32 * w, grid.top()),
            vec2(w, grid.height()),
        );
        ui.painter()
            .rect_filled(column, 0.0, Color32::from_white_alpha(16));
    }
}
