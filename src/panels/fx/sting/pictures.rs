//! The rows of small pictures on the Sting's SOUND and FX pages. Each is a choice (its controls stand under the main knobs)
//! and shows what its knobs do: on SOUND the wave, the envelope, the filter and the LFO as they are set, each worked out
//! by the voice's own laws; on FX one drawing per kind of effect.

use honeydew_audio::transistor_bass as voice;

use eframe::egui::{Painter, Pos2, lerp};

use super::*;

/// How many points a curve has.
pub(in crate::panels::fx) const POINTS: usize = 72;

/// One picture: its name, colour, curves (0 … 1, bottom to top), where their floor is, and whether it does anything.
pub(in crate::panels::fx) struct Picture {
    pub name: &'static str,
    pub color: Color32,
    pub curves: Vec<Vec<f32>>,
    pub floor: f32,
    pub live: bool,
}

pub(in crate::panels::fx) fn curve(f: impl Fn(f32) -> f32) -> Vec<f32> {
    (0..POINTS)
        .map(|i| f(i as f32 / (POINTS - 1) as f32))
        .collect()
}

/// Draws `pictures` side by side; a tap chooses one ([`PanelState::flags`] under `key`).
pub(in crate::panels::fx) fn row(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    state: &mut PanelState,
    key: &'static str,
    pictures: &[Picture],
) {
    let m = cx.m;
    let chosen = state.flags.get(key).copied().unwrap_or(0);
    let rects = gear::key_rects(rect, &vec![1.0; pictures.len()]);
    ui.interact(rect, id, Sense::click());
    for touch in touches(ui, id) {
        if let Touch::Release { at, tap: true, .. } = touch
            && let Some(k) = rects.iter().position(|r| r.contains(at))
            && k != chosen
        {
            state.flags.insert(key, k);
            crate::haptics::fine(ui.ctx());
        }
    }
    let painter = ui.painter();
    for (k, (picture, r)) in pictures.iter().zip(rects).enumerate() {
        let r = r.shrink2(vec2(m.u(0.08), 0.0));
        let on = k == chosen;
        gear::glass(painter, cx, r, m.u(0.24));
        let inner = r.shrink(m.u(0.16));
        let (head, body) = inner.split_top_bottom_at_y(inner.top() + m.u(0.55));
        let left = Align2::LEFT_CENTER;
        gear::label(
            painter,
            cx,
            head,
            left,
            picture.name,
            7,
            gear::ink(cx, if on { 1.0 } else { 0.55 }),
        );
        let body = body
            .with_min_y(body.top() + m.u(0.1))
            .with_max_y(body.bottom() - m.u(0.12));
        let color = if picture.live {
            picture.color
        } else {
            gear::ink(cx, 0.35)
        };
        for values in &picture.curves {
            drawing(painter, cx, body, values, picture.floor, color, on);
        }
        if on {
            // The housing's metal round the chosen one, as round the chosen clip.
            let w = m.u(0.07);
            gear::rim(painter, cx, r.shrink(w), m.u(0.16), w);
        }
    }
}

/// `values` over `area` in the app's one way to show a curve: fine bars from its `floor`, and along their ends the curve, a
/// fine lit line; paler on a picture that is not the chosen one.
pub(in crate::panels::fx) fn drawing(
    painter: &Painter,
    cx: &UiCtx,
    area: Rect,
    values: &[f32],
    floor: f32,
    color: Color32,
    on: bool,
) {
    let m = cx.m;
    let y = |v: f32| lerp(area.bottom()..=area.top(), v.clamp(0.0, 1.0));
    let last = values.len().saturating_sub(1).max(1) as f32;
    let at = |i: usize| pos2(area.left() + area.width() * i as f32 / last, y(values[i]));
    let line: Vec<Pos2> = (0..values.len()).map(at).collect();
    let step = m.u(gear::WAVE_STEP);
    let n = (area.width() / step).floor().max(1.0) as usize;
    let step = area.width() / n as f32;
    let strength = if on { 1.0 } else { 0.6 };
    for k in 0..n {
        let x = (k as f32 + 0.5) / n as f32;
        let v = values[(x * last).round() as usize];
        let (a, b) = (y(v), y(floor));
        let mid = area.left() + (k as f32 + 0.5) * step;
        let bar = Rect::from_x_y_ranges(mid - 0.3 * step..=mid + 0.3 * step, a.min(b)..=a.max(b));
        painter.rect_filled(bar, 0.0, color.gamma_multiply(0.3 * strength));
    }
    painter.add(gear::wire(
        line,
        1.2 * m.t(),
        color.gamma_multiply(strength),
    ));
}

/// The filter's gain at `x` (0 … 1 is 20 Hz … 20 kHz) as a height, for the filter type, the cutoff and the resonance.
fn filter_height(kind: usize, cutoff: f32, reso: f32, x: f32) -> f32 {
    // The knob covers the lower part of the range, as the voice's cutoff law does without an envelope.
    let centre = 0.24 + 0.62 * cutoff;
    let w = 1000f32.powf(x - centre);
    let q = 0.7 + 7.0 * reso * reso;
    let second = |top: f32| top / ((1.0 - w * w).powi(2) + (w / q).powi(2)).sqrt();
    let pole = 1.0 / (1.0 + w * w).sqrt();
    let gain = match kind {
        // 24, 18, 12, 12 with a peak, 6 dB.
        0 => second(1.0) * pole * pole,
        1 => second(1.0) * pole,
        2 | 3 => second(1.0),
        4 => pole * (1.0 + 0.5 * reso),
        5 => second(w / q) * (1.0 + reso),
        6 => second(w / q).powi(2) * (1.0 + reso),
        7 => second(w * w) * w * pole,
        8 => second(w * w),
        _ => second((1.0 - w * w).abs()),
    };
    // −36 … +20 dB over the height.
    ((20.0 * gain.max(1e-4).log10() + 36.0) / 56.0).clamp(0.0, 1.0)
}

/// The LFO's picture on page `bank`: two cycles as it is set; live once it moves something.
fn lfo(params: &[f32], bank: usize, color: Color32) -> Picture {
    let b = &BANKS[bank];
    let shape = item_of(params[b.shape], LFO_SHAPES.len());
    let one_way = params[b.polar] < 0.5;
    let deepest = (0..b.targets.len())
        .map(|k| (params[(b.amt)(k)] - 0.5).abs() * 2.0)
        .fold(0.0f32, f32::max);
    let high = 0.35 + 0.65 * deepest;
    let value = |x: f32| {
        let v = s::lfo_picture(shape, 2.0 * x);
        if one_way {
            0.04 + 0.46 * (v + 1.0) * high
        } else {
            0.5 + 0.46 * v * high
        }
    };
    Picture {
        name: "LFO",
        color,
        curves: vec![curve(value)],
        floor: if one_way { 0.04 } else { 0.5 },
        live: deepest > 1e-3,
    }
}

/// The share of the envelope's picture before the note starts.
const RUN_UP: f32 = 0.08;

/// The envelope `fine` (evenly spaced in time) as its picture shows it: a short flat run-up, so that the rise stands clear
/// of the window's edge, and then a time line that is wide at the start and closes up towards the end, so that an attack
/// of a few milliseconds is as easy to see as a fall of seconds.
fn envelope(fine: &[f32]) -> Vec<f32> {
    let last = fine.len().saturating_sub(1) as f32;
    curve(|x| match (x - RUN_UP) / (1.0 - RUN_UP) {
        t if t < 0.0 => 0.0,
        t => fine[(t.powi(2) * last).round() as usize],
    })
}

/// The SOUND page's row.
pub(super) fn sound(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    state: &mut PanelState,
    _: Color32,
) -> Vec<usize> {
    let p = &module.params;
    if p.len() < s::PARAMS {
        return Vec::new();
    }
    let color = |a: Accent| a.color(&cx.theme.colors);
    let bank = item_of(p[s::BANK], voice::BANKS.len()) as u8;
    let wave = curve(|x| 0.5 + 0.44 * voice::wave_picture(bank, p[s::WAVEFORM], p[11], 1.5 * x));
    let bends = [p[s::ENV_CURVE], p[s::SMACK], p[s::ENV_ATTACK]];
    let shape = item_of(p[s::ENV_SHAPE], ENV_SHAPES.len()) as u8;
    let mut fine = vec![0.0; 16 * POINTS];
    let span = voice::env_span(p[5], p[s::ENV_ATTACK]);
    voice::env_picture(p[5], shape, bends, span, &mut fine);
    let mut fall = envelope(&fine);
    // As high as ENV MOD makes it, but always high enough to read its form.
    let depth = 0.55 + 0.38 * p[4];
    fall.iter_mut().for_each(|v| *v = 0.03 + *v * depth);
    let kind = item_of(p[s::SLOPE], FILTERS.len());
    let filter = curve(|x| filter_height(kind, p[s::CUTOFF], p[3], x));
    let pictures = [
        Picture {
            name: "OSC",
            color: color(Accent::Osc),
            curves: vec![wave],
            floor: 0.5,
            live: true,
        },
        Picture {
            name: "ENVELOPE",
            color: color(Accent::Envelope),
            curves: vec![fall],
            floor: 0.03,
            live: true,
        },
        Picture {
            name: "FILTER",
            color: color(Accent::Filter),
            curves: vec![filter],
            floor: 0.0,
            live: true,
        },
        lfo(p, 0, color(Accent::Lfo)),
    ];
    row(ui, cx, id, rect, state, SOUND_PICTURE, &pictures);
    Vec::new()
}

/// The drawing of effect category `cat`: a bent sine, a comb's teeth, a sine rung by another, two voices drifting apart.
fn effect(cat: usize) -> Vec<Vec<f32>> {
    use std::f32::consts::TAU;
    match cat {
        0 => vec![curve(|x| 0.5 + 0.42 * (3.0 * (TAU * 1.5 * x).sin()).tanh())],
        1 => vec![curve(|x| {
            0.12 + 0.76 * (TAU * 2.5 * x * (0.6 + 0.4 * x)).cos().abs()
        })],
        2 => vec![curve(|x| {
            0.5 + 0.44 * (TAU * x).sin() * (TAU * 6.0 * x).sin()
        })],
        _ => [0.0, 0.16]
            .map(|late| curve(move |x| 0.5 + 0.36 * (TAU * (1.5 * x - late)).sin()))
            .to_vec(),
    }
}

/// The FX page's row: the four places in the order the sound runs through them, then the page's own LFO.
pub(super) fn fx(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    state: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let p = &module.params;
    if p.len() < s::PARAMS {
        return Vec::new();
    }
    let on = p[s::FX_ON] >= 0.5;
    let mut pictures: Vec<Picture> = (0..4)
        .map(|place| {
            let (cat, set) = place_view(p, place);
            let (kind, types) = fx_types(cat, set);
            Picture {
                name: honeydew_audio::sting_fx::CATEGORIES[cat],
                color: ink,
                curves: effect(cat),
                floor: if cat == 1 { 0.0 } else { 0.5 },
                live: on && item_of(p[kind], types.len()) > 0,
            }
        })
        .collect();
    pictures.push(lfo(p, 1, Accent::Lfo.color(&cx.theme.colors)));
    row(ui, cx, id, rect, state, FX_PICTURE, &pictures);
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The whole attack is in the envelope's picture, at every length of attack and fall: it starts at nothing, inside the
    /// window, and the peak stands clear of both ends.
    #[test]
    fn the_envelope_picture_shows_the_whole_attack() {
        for (decay, attack) in [(0.0, 0.0), (0.3, 0.2), (1.0, 0.1), (0.2, 1.0), (1.0, 1.0)] {
            let mut fine = vec![0.0; 16 * POINTS];
            let span = voice::env_span(decay, attack);
            voice::env_picture(decay, 0, [0.0, 0.0, attack], span, &mut fine);
            let shown = envelope(&fine);
            assert!(shown[..4].iter().all(|&v| v == 0.0), "{decay} {attack}");
            let peak = (0..POINTS).max_by(|&a, &b| shown[a].total_cmp(&shown[b]));
            let peak = peak.unwrap();
            assert!((5..POINTS - 8).contains(&peak), "{decay} {attack}: {peak}");
            // A fall much shorter than the attack leaves little of it, also to the ear.
            assert!(shown[peak] > 0.1, "{decay} {attack}: {}", shown[peak]);
        }
    }

    /// The filter's picture stays in its window and has the form of its name: a low-pass falls, a high-pass rises, a notch
    /// has its hole at the cutoff.
    #[test]
    fn the_filter_picture_has_the_form_of_its_type() {
        for kind in 0..FILTERS.len() {
            for (cutoff, reso) in [(0.0, 0.0), (0.5, 0.5), (1.0, 1.0)] {
                let ends = [0.0, 0.3, 0.7, 1.0].map(|x| filter_height(kind, cutoff, reso, x));
                assert!(ends.iter().all(|v| (0.0..=1.0).contains(v)), "{kind}");
            }
        }
        let at = |kind, x| filter_height(kind, 0.4, 0.2, x);
        assert!(at(0, 0.1) > at(0, 0.9) && at(8, 0.1) < at(8, 0.9));
        assert!(at(9, 0.24 + 0.62 * 0.4) < 0.1);
    }
}
