//! Random modulator (`honeydew_audio::mseg::RANDOM`): the MSEG's card with another top. Where the MSEG draws its curve
//! editor, this one draws what the random wave does now: a trace that runs from right to left as the values arrive, with a
//! dot on the newest. Under it the dropdowns (the target, the shape, the trigger and `Map`; the rate, its speed, the
//! polarity and the colour) and the knobs (Amount, Smooth, Chaos, Steps, Pattern, and Hz while the trigger is Free).
//! Everything is on this one page; the rack wires its `Dest` and `Map` as the MSEG's ([`crate::panels::mseg_dest`]).

use eframe::egui::{Color32, Id, Pos2, Rect, Shape, Stroke, Ui, pos2};
use honeydew_audio::analysis;
use honeydew_audio::mseg::{
    self as m, AMOUNT, COLOR, HZ, MULT, POLARITY, R_CHAOS, R_SEED, R_SHAPE, R_STEPS, RATE, SMOOTH,
    TRIGGER,
};

use super::live_analysis;
use super::mseg::{DEST, MAP, color_index, palette};
use crate::panels::build::*;
use crate::ui::UiCtx;

/// The trace window's height, a dropdown row's and the knob row's, in U (the window is the MSEG's curve window cut in half).
const WINDOW: f32 = crate::panels::BLOCK - 2.1 - 2.0 * ROW - KNOBS;
const ROW: f32 = 1.65;
const KNOBS: f32 = 2.85;
/// Shows while the trigger is Free: the speed in Hz takes a knob, and the rate dropdowns rest.
const FREE: &str = "random free";

/// The card's height in U (as the MSEG's: the card's own header and foot are 2 U and a pixel).
pub const HEIGHT: f32 = WINDOW + 2.0 * ROW + KNOBS + 2.1;

/// How long the trace shows (seconds) at most and at least; it spans about two cycles in between.
const SPAN: (f64, f64) = (1.5, 8.0);

/// The trace's samples: (time, value 0…1), the newest last.
type Trace = Vec<(f64, f32)>;

/// The trace window: the wave of the last couple of cycles, the newest on the right.
fn trace(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    state: &mut PanelState,
    _ink: Color32,
) -> Vec<usize> {
    let (m, colors) = (cx.m, &cx.theme.colors);
    let t = m.t();
    let page = m::page(&module.params, 0);
    let color = palette(color_index(page), colors);
    // The knobs take the module's colour for their rings, the captions stay grey.
    state.tints = vec![(DEST..=DEST + 20, color)];
    let free = m::trigger_of(page) == 3;
    state.flags.insert(FREE, u8::from(free).into());
    let bipolar = page.get(POLARITY).is_some_and(|&v| v >= 0.5);
    // The window: how long it shows, from the cycle's length at 120 BPM (the tempo is not known here), or the Hz.
    let cycle_secs = if free {
        1.0 / m::hz_of(page.get(HZ).copied().unwrap_or(0.5)).max(0.01)
    } else {
        let last = (m::DIVISIONS.len() - 1) as f32;
        let at = (last * page.get(RATE).copied().unwrap_or(0.0))
            .round()
            .max(0.0) as usize;
        m::DIVISIONS[at.min(m::DIVISIONS.len() - 1)].0 * 0.5 / m::multiplier_of(page)
    };
    let span = (2.0 * cycle_secs).clamp(SPAN.0, SPAN.1);
    let now = ui.input(|i| i.time);
    let key = id.with("trace");
    let mut samples: Trace = ui.data(|d| d.get_temp(key)).unwrap_or_default();
    let running = module.params.first().is_some_and(|&on| on >= 0.5)
        && page.first().is_some_and(|&on| on >= 0.5);
    let live = live_analysis(ui, module.instance_id).and_then(|s| analysis::mseg(&s, 0));
    if let Some((value, _)) = live.filter(|_| running) {
        samples.push((now, value));
        crate::ui::anim::moves(ui.ctx());
    }
    samples.retain(|&(at, _)| now - at <= span);
    ui.data_mut(|d| d.insert_temp(key, samples.clone()));

    let painter = ui.painter();
    painter.rect_filled(rect, t * 3.0, colors.control_fill.to_color32());
    let inner = rect.shrink2(eframe::egui::vec2(t * 4.0, t * 6.0));
    let y_of = |v: f32| inner.bottom() - inner.height() * v.clamp(0.0, 1.0);
    // The middle and the quarters, faint; the middle is the base of a bipolar wave.
    let grid = colors.text.to_color32().gamma_multiply(0.1);
    for q in [0.0, 0.25, 0.5, 0.75, 1.0] {
        let strong = if bipolar && q == 0.5 { 2.0 } else { 1.0 };
        painter.line_segment(
            [pos2(inner.left(), y_of(q)), pos2(inner.right(), y_of(q))],
            Stroke::new(t * strong * 0.8, grid),
        );
    }
    if samples.len() >= 2 {
        let to_point = |&(at, v): &(f64, f32)| {
            let x = inner.right() - inner.width() * ((now - at) / span) as f32;
            pos2(x, y_of(v))
        };
        let points: Vec<Pos2> = samples.iter().map(to_point).collect();
        // Older parts fade out towards the left, in a few steps of the same thick line.
        let parts = 8;
        for k in 0..parts {
            let (a, b) = (points.len() * k / parts, points.len() * (k + 1) / parts);
            let strength = 0.15 + 0.85 * (k + 1) as f32 / parts as f32;
            let slice = &points[a.saturating_sub(1)..b.max(a + 1).min(points.len())];
            if slice.len() >= 2 {
                painter.add(Shape::line(
                    slice.to_vec(),
                    Stroke::new(t * 3.2, color.gamma_multiply(strength)),
                ));
            }
        }
        if let Some(&tip) = points.last() {
            painter.circle_filled(tip, t * 3.4, color);
            painter.circle_stroke(tip, t * 5.5, Stroke::new(t, color.gamma_multiply(0.5)));
        }
    }
    // The value now, in percent of the travel (±50 % round the middle when bipolar).
    if let (Some(&(_, v)), true) = (samples.last(), running) {
        let shown = if bipolar {
            100.0 * (v - 0.5)
        } else {
            100.0 * v
        };
        painter.text(
            pos2(rect.right() - t * 5.0, rect.top() + t * 4.0),
            eframe::egui::Align2::RIGHT_TOP,
            format!("{shown:+.0} %"),
            m.font_id(crate::metrics::FontSize::Pt10),
            color,
        );
    }
    Vec::new()
}

/// The card.
pub(in crate::panels) fn panel() -> Panel {
    let cell = |part: Part| part.margins(0.1, 0.1, 0.1, 0.1);
    let b = m::page_base(0);
    let dropdown = |id: u32, label: &'static str, p: usize| {
        cell(spinner(id, label).p(b + p).compact().stacked())
    };
    Panel::new(vstack([
        hstack([display(2).draw(trace).margins(0.1, 0.1, 0.1, 0.1)]).h(Size::U(WINDOW)),
        hstack([
            cell(
                spinner(DEST, "Dest")
                    .items(&["none"])
                    .picker()
                    .compact()
                    .stacked(),
            ),
            dropdown(4, "Shape", R_SHAPE),
            dropdown(5, "Trigger", TRIGGER),
            cell(text_toggle(MAP, "Map").font(crate::metrics::FontSize::Pt12)),
        ])
        .h(Size::U(ROW)),
        hstack([
            // Free (Hz) takes the cycle's length from the Hz knob: the rate dropdowns rest.
            cell(
                spinner(6, "Rate")
                    .p(b + RATE)
                    .compact()
                    .stacked()
                    .enabled(Show::Not(&FREE_SHOW)),
            ),
            cell(
                spinner(7, "Speed")
                    .p(b + MULT)
                    .compact()
                    .stacked()
                    .enabled(Show::Not(&FREE_SHOW)),
            ),
            dropdown(8, "Polarity", POLARITY),
            dropdown(9, "Color", COLOR),
        ])
        .h(Size::U(ROW)),
        hstack([
            knob(10, "Amount").p(b + AMOUNT),
            knob(11, "Smooth").p(b + SMOOTH),
            knob(12, "Chaos").p(b + R_CHAOS),
            knob(13, "Steps").p(b + R_STEPS),
            knob(14, "Pattern").p(b + R_SEED),
            knob(15, "Hz").p(b + HZ).show(Show::Flag(FREE, 1)),
        ])
        .h(Size::U(KNOBS)),
    ]))
}

/// "Free" as the flag the card sets each frame.
const FREE_SHOW: Show = Show::Flag(FREE, 1);

#[cfg(test)]
mod tests {
    use super::*;

    /// The card's controls fit its content and none overlap.
    #[test]
    fn every_control_fits_the_card_and_none_overlap() {
        let u = 32.0;
        let card = Rect::from_min_size(pos2(0.0, 0.0), eframe::egui::vec2(16.96 * u, HEIGHT * u));
        let content = crate::ui::rack::content_rect(card, HEIGHT, u);
        let module = ModuleInstance::new(m::RANDOM, 1);
        let panel = panel();
        let placed = crate::panels::place(&panel, &module, &PanelState::default(), content, u);
        assert!(placed.len() >= 12, "{} controls", placed.len());
        for (leaf, rect) in &placed {
            assert!(
                content.expand(0.5).contains_rect(*rect),
                "#{} {rect:?} outside {content:?}",
                leaf.id
            );
        }
        for (i, (a, ra)) in placed.iter().enumerate() {
            for (b, rb) in &placed[i + 1..] {
                assert!(
                    !ra.shrink(0.5).intersects(rb.shrink(0.5)),
                    "#{} and #{} overlap",
                    a.id,
                    b.id
                );
            }
        }
    }

    /// A new Random modulator's page is on, on a quarter note's Glide at full Chaos, and the module's other pages are off.
    #[test]
    fn a_new_random_modulator_starts_with_a_glide_at_full_chaos() {
        let module = ModuleInstance::new(m::RANDOM, 1);
        let page = m::page(&module.params, 0);
        assert!(page[0] >= 0.5);
        assert_eq!(page[R_SHAPE], 0.0);
        assert_eq!(page[R_CHAOS], 1.0);
        assert!(m::page(&module.params, 1)[0] < 0.5);
    }
}
