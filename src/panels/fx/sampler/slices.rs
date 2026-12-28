//! The Sampler's cuts: where they fall (the line under the window), a pad for each, and the knobs of the chosen one. All of
//! it lies in the module's `CSTM` ([`SliceData`]); the rack sees the blob change and tells the engine.

use std::sync::Arc;

use honeydew_audio::sample::SampleData;
use honeydew_audio::sampler::{MAX_BEND, MAX_ROLL, SliceFx};
use honeydew_audio::slicer::{MAX_SLICE_GAIN, MAX_SLICE_PITCH, SliceMode, SliceSettings};

use super::*;
use crate::audio_engine::slicer::{module_data, sensitivity};
use crate::audio_engine::slicer_data::SliceData;
use crate::panels::inst::slicer as old;

/// The chosen slice (screen only).
pub(super) const CHOSEN: u32 = old::SEL;

const PADS: u32 = 400;
const PLAY: u32 = 401;
/// The knobs and sliders of the chosen slice, by their ids in the panel.
const PITCH: u32 = 410;
const GAIN: u32 = 411;
const PAN: u32 = 412;
const FILTER: u32 = 413;
const CHANCE: u32 = 414;
const ROLL: u32 = 415;
const BEND: u32 = 416;
const FINE: u32 = 417;
const FADE_IN: u32 = 418;
const FADE_OUT: u32 = 419;
const START: u32 = 420;
const END: u32 = 421;

/// How much of a slice its trims may take, each.
const TRIM: f32 = 0.9;
/// The pads one page holds.
const PAGE: usize = 16;

/// Into how many even parts the sound can be cut.
const PARTS: [usize; 6] = [2, 4, 8, 16, 32, 64];
const CUTS: [&str; 8] = ["HITS", "2", "4", "8", "16", "32", "64", "OWN"];

/// How often a slice begins, from the slider.
fn rolls(v: f32) -> u8 {
    1 + (v.clamp(0.0, 1.0) * f32::from(MAX_ROLL - 1)).round() as u8
}

pub(super) fn filter_text(v: f32) -> String {
    match (200.0 * v - 100.0).round() as i32 {
        0 => "OPEN".to_owned(),
        n if n < 0 => format!("LP {}", -n),
        n => format!("HP {n}"),
    }
}

pub(super) fn page() -> Part {
    let knob = |id, label, text| knob_cell(id, label).value_fn(text);
    let cell = |id, label, text| cell(id, label).value_fn(text);
    let percent = |v: f32| ((100.0 * v).round() as i32).to_string();
    vstack([
        display(PADS)
            .draw(pads)
            .h(Size::U(PICTURES_H))
            .margins(0.1, 0.05, 0.1, 0.05),
        hstack([
            knob(PITCH, "PITCH", old::pitch_text).default(0.5),
            knob(GAIN, "GAIN", old::gain_text).default(1.0 / MAX_SLICE_GAIN),
            knob(PAN, "PAN", old::pan_text).default(0.5),
            knob(FILTER, "FILTER", filter_text).default(0.5),
            knob(CHANCE, "CHANCE", old::percent_text).default(1.0),
        ])
        .h(Size::U(KNOBS_H)),
        hstack([
            picks(PLAY, plays),
            cell(ROLL, "ROLL", |v| format!("x{}", rolls(v))),
            cell(BEND, "BEND", |v| {
                format!("{:+}", ((2.0 * v - 1.0) * MAX_BEND).round() as i32)
            })
            .default(0.5),
            cell(FINE, "FINE", old::fine_text).default(0.5),
        ])
        .h(Size::U(CELL_H)),
        hstack([
            cell(FADE_IN, "FADE IN", percent),
            cell(FADE_OUT, "FADE OUT", percent),
            cell(START, "START", percent),
            cell(END, "END", percent).default(1.0),
        ])
        .h(Size::U(CELL_H)),
    ])
}

/// What the controls show for slice `k`.
fn shown(data: &SliceData, k: usize) -> [(u32, f32); 12] {
    let (set, fx) = (data.settings_of(k), data.fx_of(k));
    let semitones = set.pitch.round();
    [
        (PITCH, 0.5 + 0.5 * semitones / MAX_SLICE_PITCH),
        (GAIN, set.gain / MAX_SLICE_GAIN),
        (PAN, 0.5 + 0.5 * set.pan),
        (FILTER, 0.5 + 0.5 * fx.filter),
        (CHANCE, fx.chance),
        (ROLL, f32::from(fx.roll - 1) / f32::from(MAX_ROLL - 1)),
        (BEND, 0.5 + 0.5 * fx.bend / MAX_BEND),
        (FINE, 0.5 + set.pitch - semitones),
        (FADE_IN, set.fade_in),
        (FADE_OUT, set.fade_out),
        (START, set.trim_start / TRIM),
        (END, 1.0 - set.trim_end / TRIM),
    ]
}

fn apply(data: &mut SliceData, k: usize, key: u32, v: f32) {
    let v = v.clamp(0.0, 1.0);
    let both = 2.0 * v - 1.0;
    // A slider close to its middle means its middle.
    let still = |x: f32| if x.abs() < 0.015 { 0.0 } else { x };
    if let Some(fx) = data.fx_mut(k) {
        match key {
            FILTER => fx.filter = still(both),
            CHANCE => fx.chance = v,
            ROLL => fx.roll = rolls(v),
            BEND => fx.bend = (both * MAX_BEND).round(),
            _ => {}
        }
    }
    if let Some(set) = data.settings_mut(k) {
        let semitones = set.pitch.round();
        match key {
            PITCH => set.pitch = (both * MAX_SLICE_PITCH).round() + set.pitch - semitones,
            FINE => set.pitch = semitones + (0.5 * both).clamp(-0.49, 0.49),
            GAIN => set.gain = v * MAX_SLICE_GAIN,
            PAN => set.pan = still(both),
            FADE_IN => set.fade_in = v,
            FADE_OUT => set.fade_out = v,
            START => set.trim_start = v * TRIM,
            END => set.trim_end = (1.0 - v) * TRIM,
            _ => {}
        }
    }
}

/// The slice chosen among `count`.
pub(super) fn chosen(state: &PanelState, count: usize) -> usize {
    let k = state.settings.get(&CHOSEN).map_or(0, |&v| v as usize);
    k.min(count.saturating_sub(1))
}

/// Carries what the hand did to the controls of the chosen slice into the module, and gives them what they show now. The
/// window calls it in each pass, before anything of the page is drawn.
pub(super) fn follow(
    ui: &Ui,
    id: Id,
    module: &mut ModuleInstance,
    state: &mut PanelState,
    count: usize,
) {
    let k = chosen(state, count);
    let memory = id.with("slice shown");
    let mut data = module_data(module);
    let last = ui.data(|d| d.get_temp::<(usize, [(u32, f32); 12])>(memory));
    if let Some((of, was)) = last
        && of == k
        && count > 0
    {
        let mut moved = false;
        for (key, was) in was {
            let now = state.settings.get(&key).copied().unwrap_or(was);
            if (now - was).abs() > 1e-5 {
                apply(&mut data, k, key, now);
                moved = true;
            }
        }
        if moved {
            old::store(module, &data);
        }
    }
    let now = shown(&data, k);
    state.settings.extend(now);
    ui.data_mut(|d| d.insert_temp(memory, (k, now)));
}

/// The sound the window has, and its slices.
pub(super) fn loaded(ui: &Ui, module: &ModuleInstance) -> Option<(Arc<SampleData>, Arc<[usize]>)> {
    let path = crate::audio_engine::slicer::loop_path(module)?;
    let posted = ui.data(|d| d.get_temp::<old::Posted>(old::loop_id(&path)))?;
    let sample = posted.data.upgrade()?;
    let id = Id::new(("sampler slices", module.instance_id));
    let slices = old::shown_slices(ui, id, module, &sample);
    Some((sample, slices))
}

/// Where the sound is cut: at its hits, how readily, or into even parts.
pub(super) fn cuts(ui: &mut Ui, cx: &UiCtx, id: Id, rect: Rect, module: &mut ModuleInstance) {
    let Some((sample, slices)) = loaded(ui, module) else {
        return;
    };
    let mut data = module_data(module);
    let sense = sensitivity(module);
    let grid = |n: usize| {
        let even = honeydew_audio::slicer::grid_starts(sample.frames(), n);
        even.len() == slices.len() && even.iter().zip(slices.iter()).all(|(a, b)| a == b)
    };
    let cut = match data.manual {
        false => 0,
        true => PARTS.iter().position(|&n| grid(n)).map_or(7, |k| k + 1),
    };
    // The switches turn values of their own, which are then carried over.
    let mut hand = module.clone();
    let values = [cut as f32 / 7.0, sense];
    hand.params = values.to_vec();
    let specs = [
        Spec {
            menu: Some(NO_MENU),
            ..names(0, "CUT AT", &CUTS)
        },
        Spec {
            count: 101,
            menu: Some(NO_MENU),
            name: Box::new(move |k| match cut {
                0 => format!("{k} %"),
                _ => "-".to_owned(),
            }),
            ..names(1, "SENSE", &[""])
        },
    ];
    let changed = scrub_row(ui, cx, id, rect, &mut hand, false, &specs);
    if changed.contains(&0) {
        match (hand.params[0] * 7.0).round() as usize {
            0 => data.manual = false,
            7 => data.take_over(&slices),
            k => data.set_grid(sample.frames(), PARTS[k - 1]),
        }
        old::store(module, &data);
    }
    if changed.contains(&1) && cut == 0 {
        let blob = module.file.custom_data.as_deref().unwrap_or_default();
        if let Some(blob) = crate::panels::cstm::with_sensitivity(blob, hand.params[1]) {
            module.file.custom_data = Some(blob);
        }
    }
}

/// How the chosen slice ends.
fn plays(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    state: &mut PanelState,
    _: Color32,
) -> Vec<usize> {
    let count = loaded(ui, module).map_or(0, |(_, s)| s.len());
    let k = chosen(state, count);
    let mut data = module_data(module);
    let mut hand = module.clone();
    hand.params = vec![old::mode_index(data.settings_of(k).mode) as f32 / 3.0];
    let specs = [Spec {
        menu: Some(NO_MENU),
        ..names(0, "PLAY", &["AS ALL", "WHOLE", "GATE", "LOOP"])
    }];
    let changed = scrub_row(ui, cx, id, rect, &mut hand, true, &specs);
    if !changed.is_empty()
        && count > 0
        && let Some(set) = data.settings_mut(k)
    {
        set.mode = match (hand.params[0] * 3.0).round() as i32 {
            1 => SliceMode::OneShot,
            2 => SliceMode::Gate,
            3 => SliceMode::Loop,
            _ => SliceMode::Global,
        };
        old::store(module, &data);
    }
    Vec::new()
}

/// What is done to the chosen slice with one tap, and the pages of the pads when there are more than one.
pub(super) fn tools(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    row: Rect,
    module: &mut ModuleInstance,
    state: &mut PanelState,
    ink: Color32,
) {
    let count = loaded(ui, module).map_or(0, |(_, s)| s.len());
    if count == 0 {
        return;
    }
    let k = chosen(state, count);
    let mut data = module_data(module);
    let back = data.settings_of(k).reverse;
    let mut keys = vec![
        Key::new("REVERSE", back.then_some(ink)),
        Key::new("RESET", None),
    ];
    let paged = count > PAGE;
    if paged {
        for word in ["<", ">"] {
            keys.push(Key {
                weight: 0.5,
                ..Key::new(word, None)
            });
        }
    }
    let wide = cx.m.u(if paged { 7.4 } else { 6.0 }).min(row.width());
    let place = row.with_min_x(row.right() - wide);
    let id = id.with(paged);
    let Some(key) = gear::rail(ui, cx, id, place, &keys).tapped else {
        return;
    };
    crate::haptics::fine(ui.ctx());
    match key {
        0 => {
            if let Some(set) = data.settings_mut(k) {
                set.reverse = !back;
            }
            old::store(module, &data);
        }
        1 => {
            if let Some(set) = data.settings_mut(k) {
                *set = SliceSettings::default();
            }
            if let Some(fx) = data.fx_mut(k) {
                *fx = SliceFx::default();
            }
            old::store(module, &data);
        }
        key => {
            let last = (count - 1) / PAGE;
            let now = k / PAGE;
            let next = if key == 2 {
                now.checked_sub(1).unwrap_or(last)
            } else {
                (now + 1) % (last + 1)
            };
            state.settings.insert(CHOSEN, (next * PAGE) as f32);
        }
    }
}

/// What a pad says of its slice: what it does first of all.
fn mark(set: &SliceSettings, fx: &SliceFx) -> Option<String> {
    Some(match () {
        () if fx.chance < 1.0 => format!("{:.0} %", 100.0 * fx.chance),
        () if fx.roll > 1 => format!("x{}", fx.roll),
        () if set.reverse => "REV".to_owned(),
        () if set.pitch.round() != 0.0 => format!("{:+.0}", set.pitch),
        () if fx.bend != 0.0 => format!("{:+.0} >", fx.bend),
        () if fx.filter < 0.0 => "LP".to_owned(),
        () if fx.filter > 0.0 => "HP".to_owned(),
        () => return None,
    })
}

/// A pad for each slice: a tap chooses it and plays it.
fn pads(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    state: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let m = cx.m;
    gear::glass(ui.painter(), cx, rect, m.u(0.24));
    let mid = Align2::CENTER_CENTER;
    let Some((sample, slices)) = loaded(ui, module).filter(|(_, s)| !s.is_empty()) else {
        let word = "LOAD A SOUND FIRST";
        gear::label(ui.painter(), cx, rect, mid, word, 8, gear::ink(cx, 0.45));
        return Vec::new();
    };
    let count = slices.len();
    let mut k = chosen(state, count);
    let first = k / PAGE * PAGE;
    let here = (count - first).min(PAGE);
    let rows = if here > 8 { 2 } else { 1 };
    // Every page of a sound has pads of one size.
    let across = if count > PAGE || here > 8 { 8 } else { here };
    let inner = rect.shrink(m.u(0.06));
    let (w, h) = (inner.width() / across as f32, inner.height() / rows as f32);
    let place = |n: usize| {
        let at = vec2((n % across) as f32 * w, (n / across) as f32 * h);
        Rect::from_min_size(inner.min + at, vec2(w, h)).shrink(m.u(0.05))
    };
    ui.interact(rect, id, Sense::click());
    for touch in touches(ui, id) {
        if let Touch::Press(at) = touch
            && let Some(n) = (0..here).find(|&n| place(n).contains(at))
        {
            k = first + n;
            state.settings.insert(CHOSEN, k as f32);
            state.settings.insert(old::AUDITION, (k + 1) as f32);
            crate::haptics::fine(ui.ctx());
        }
    }
    // The pads light up with the slices that sound.
    let live = crate::panels::live_analysis_fast(ui, module.instance_id);
    let heads = live.map_or_else(Vec::new, |l| s::Playing::read(&l, 0).heads);
    let sounding = |k: usize| {
        let end = slices.get(k + 1).map_or(sample.frames(), |&e| e);
        let inside = |at: f32| (slices[k]..end).contains(&((at * sample.frames() as f32) as usize));
        (heads.iter())
            .filter(|(at, _)| inside(*at))
            .fold(0.0_f32, |a, (_, level)| a.max(*level))
    };
    let data = module_data(module);
    let painter = ui.painter();
    for n in 0..here {
        let (slice, r) = (first + n, place(n));
        let light = (slice == k).then_some(ink);
        gear::key_cap(painter, cx, r, light, false);
        let loud = sounding(slice).clamp(0.0, 1.0);
        if loud > 0.01 {
            painter.rect_filled(r, m.u(0.16), ink.gamma_multiply(0.35 * loud));
        }
        let mark = mark(&data.settings_of(slice), &data.fx_of(slice));
        let (up, low) = match (&mark, rows) {
            (Some(_), 1) => r.split_top_bottom_at_fraction(0.6),
            (Some(_), _) => (r.with_max_x(r.center().x), r.with_min_x(r.center().x)),
            _ => (r, r),
        };
        let size = if rows == 1 { 11 } else { 9 };
        let color = gear::key_ink(cx, light, 0.8);
        gear::label(painter, cx, up, mid, &(slice + 1).to_string(), size, color);
        if let Some(mark) = mark {
            gear::label(
                painter,
                cx,
                low,
                mid,
                &mark,
                7,
                gear::key_ink(cx, light, 0.55),
            );
        }
    }
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each control sets what it shows, and only that.
    #[test]
    fn what_a_control_sets_is_what_it_shows() {
        let moved = [
            (PITCH, 0.75),
            (GAIN, 0.25),
            (PAN, 0.8),
            (FILTER, 0.2),
            (CHANCE, 0.4),
            (ROLL, 0.2),
            (BEND, 0.25),
            (FINE, 0.7),
            (FADE_IN, 0.3),
            (FADE_OUT, 0.6),
            (START, 0.1),
            (END, 0.5),
        ];
        for (key, v) in moved {
            let mut data = SliceData::default();
            let before = shown(&data, 2);
            apply(&mut data, 2, key, v);
            for ((k, a), (_, b)) in before.into_iter().zip(shown(&data, 2)) {
                let want = if k == key { v } else { a };
                assert!((b - want).abs() < 1e-4, "{key}: {k} shows {b}, not {want}");
            }
            assert_eq!(data.settings_of(1), SliceSettings::default());
            assert_eq!(data.fx_of(1), SliceFx::default());
        }
    }
}
