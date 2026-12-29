//! The Sampler's page SLICE, worked as the audio editor's: a tap on a slice chooses and plays it, its cuts are the grips over
//! the window, and the knobs and keys work on the chosen one. All of it lies in the module's `CSTM` ([`SliceData`]); the
//! rack sees the blob change and tells the engine.

use std::sync::Arc;

use honeydew_audio::sample::SampleData;
use honeydew_audio::sampler::{MAX_BEND, MAX_ROLL, SliceFx};
use honeydew_audio::slicer::{
    CLEAR_HITS, MAX_SLICE_GAIN, MAX_SLICE_PITCH, MAX_SLICES, SliceMode, SliceSettings, chosen_hits,
    sensitivity_for,
};

use super::*;
use crate::audio_engine::slicer::{module_data, sensitivity};
use crate::audio_engine::slicer_data::SliceData;
use crate::panels::inst::slicer as old;

/// The chosen slice (screen only).
pub(super) const CHOSEN: u32 = old::SEL;

/// The knobs of the chosen slice, by their ids in the panel.
const PITCH: u32 = 410;
const GAIN: u32 = 411;
const PAN: u32 = 412;
const FILTER: u32 = 413;
const CHANCE: u32 = 414;
const ROLL: u32 = 415;
const BEND: u32 = 416;
const FINE: u32 = 417;
const FADE: u32 = 418;
const DECAY: u32 = 419;
const START: u32 = 420;
const END: u32 = 421;

/// How much of a slice its trims may take, each.
const TRIM: f32 = 0.9;

/// Into how many even parts the sound can be cut.
const PARTS: [usize; 6] = [2, 4, 8, 16, 32, 64];
/// CUT AT: not at all, at the hits, into even parts, or by hand.
const CUTS: [&str; 9] = ["OFF", "HITS", "2", "4", "8", "16", "32", "64", "OWN"];
const OWN: usize = CUTS.len() - 1;

/// How often a slice can begin: what fits a beat, each a good way of the knob from the next.
const ROLLS: [u8; 9] = [1, 2, 3, 4, 5, 6, 8, 12, MAX_ROLL];

/// How often a slice begins, from its knob.
fn rolls(v: f32) -> u8 {
    ROLLS[s::item(v, ROLLS.len())]
}

/// Where the knob stands for `n` times, or the nearest to it.
fn rolled(n: u8) -> f32 {
    let k = ROLLS.iter().rposition(|&r| r <= n).unwrap_or(0);
    s::place(k, ROLLS.len())
}

fn filter_text(v: f32) -> String {
    match (200.0 * v - 100.0).round() as i32 {
        0 => "OPEN".to_owned(),
        n if n < 0 => format!("LP {}", -n),
        n => format!("HP {n}"),
    }
}

fn percent(v: f32) -> String {
    ((100.0 * v).round() as i32).to_string()
}

/// The knobs of the chosen slice: those of the audio editor, and behind MORE the rest.
pub(super) fn knobs(half: usize) -> Part {
    let knob = |id, label, text| knob_cell(id, label).value_fn(text);
    match half {
        0 => hstack([
            knob(GAIN, "GAIN", old::gain_text).default(1.0 / MAX_SLICE_GAIN),
            knob(PITCH, "PITCH", old::pitch_text).default(0.5),
            knob(ROLL, "REPEAT", |v| format!("x{}", rolls(v))),
            knob(DECAY, "DECAY", percent).default(1.0),
            knob(FADE, "FADE", percent),
            knob(FILTER, "FILTER", filter_text).default(0.5),
        ]),
        _ => hstack([
            knob(PAN, "PAN", old::pan_text).default(0.5),
            knob(FINE, "FINE", old::fine_text).default(0.5),
            knob(BEND, "BEND", |v| {
                format!("{:+}", ((2.0 * v - 1.0) * MAX_BEND).round() as i32)
            })
            .default(0.5),
            knob(CHANCE, "CHANCE", old::percent_text).default(1.0),
        ]),
    }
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
        (ROLL, rolled(fx.roll)),
        (BEND, 0.5 + 0.5 * fx.bend / MAX_BEND),
        (FINE, 0.5 + set.pitch - semitones),
        (FADE, set.fade_in),
        (DECAY, 1.0 - set.fade_out),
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
            FADE => set.fade_in = v,
            DECAY => set.fade_out = 1.0 - v,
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

/// Which of [`CUTS`] the sound is cut by.
fn cut_by(module: &ModuleInstance, data: &SliceData, frames: usize, slices: &[usize]) -> usize {
    let grid = |n: usize| {
        let even = honeydew_audio::slicer::grid_starts(frames, n);
        even.len() == slices.len() && even.iter().zip(slices).all(|(a, b)| a == b)
    };
    match data.manual {
        _ if !on(&module.params, s::SLICE) => 0,
        false => 1,
        true => PARTS.iter().position(|&n| grid(n)).map_or(OWN, |k| k + 2),
    }
}

/// Cuts at the hits that stand out, unless the cuts or their number were set by hand before.
pub(super) fn at_the_hits(module: &mut ModuleInstance) {
    if module_data(module).manual || chosen_hits(sensitivity(module)).is_some() {
        return;
    }
    set_hits(module, CLEAR_HITS);
}

fn set_hits(module: &mut ModuleInstance, v: f32) {
    let blob = module.file.custom_data.as_deref().unwrap_or_default();
    if let Some(blob) = crate::panels::cstm::with_sensitivity(blob, v) {
        module.file.custom_data = Some(blob);
    }
}

/// The last row of the page: where the sound is cut and what is done to the chosen slice, or how that one plays.
pub(super) fn keys(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    (field, row): (Rect, Rect),
    module: &mut ModuleInstance,
    state: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let more = half_of(state) == 1;
    let id = id.with(("slice row", more));
    let found = loaded(ui, module);
    let (frames, slices) = match &found {
        Some((sample, slices)) => (sample.frames(), slices.clone()),
        None => (0, Arc::from([])),
    };
    let count = slices.len();
    let k = chosen(state, count);
    let mut data = module_data(module);
    let cut = cut_by(module, &data, frames, &slices);
    let live = cut > 0 && count > 0;
    let mut changed = Vec::new();
    let mut row = row;
    if more {
        const HOW: [&str; 4] = ["AS ALL", "WHOLE", "GATE", "LOOP"];
        let now = old::mode_index(data.settings_of(k).mode) as usize;
        if let Some(to) = pick::pick(ui, cx, (id.with("play"), field), "PLAY", &HOW, now, ink)
            && live
            && let Some(set) = data.settings_mut(k)
        {
            set.mode = match to {
                1 => SliceMode::OneShot,
                2 => SliceMode::Gate,
                3 => SliceMode::Loop,
                _ => SliceMode::Global,
            };
            old::store(module, &data);
        }
    } else if let Some(to) = pick::pick(ui, cx, (id.with("cut"), field), "CUT AT", &CUTS, cut, ink)
        && found.is_some()
    {
        match to {
            0 => {}
            1 => data.manual = false,
            OWN => data.take_over(&slices),
            to => data.set_grid(frames, PARTS[to - 2]),
        }
        if to > 0 {
            old::store(module, &data);
        }
        if to == 1 {
            at_the_hits(module);
        }
        if (to > 0) != on(&module.params, s::SLICE) {
            module.params[s::SLICE] = if to > 0 { 1.0 } else { 0.0 };
            changed.push(s::SLICE);
        }
    }
    if !more {
        let sense = row.with_max_x(row.left() + cx.m.u(2.7));
        row = row.with_min_x(sense.right() + cx.m.u(GAP));
        // Turned up, each step cuts at the one hit more that stands out most.
        let says = if cut == 0 {
            "-".to_owned()
        } else {
            count.to_string()
        };
        let cap = if cut == 1 { "HITS" } else { "SLICES" };
        let most = MAX_SLICES + 1;
        if let Some(to) = turned(
            ui,
            cx,
            (id.with("hits"), sense),
            (cap, &says),
            (count, most),
        ) && cut == 1
        {
            set_hits(module, sensitivity_for(to));
        }
    }
    let set = data.settings_of(k);
    let mute = data.fx_of(k).chance <= 0.0;
    let words: &[(&str, bool)] = match more {
        false => &[
            ("M", mute),
            ("SPLIT", false),
            ("JOIN", false),
            ("REV", set.reverse),
            ("MORE", false),
        ],
        true => &[("RESET", false), ("REV", set.reverse), ("MORE", true)],
    };
    let rail: Vec<Key> = (words.iter())
        .map(|&(word, lit)| Key::new(word, lit.then_some(ink)))
        .collect();
    let Some(tapped) = gear::rail(ui, cx, id, row, &rail).tapped else {
        return changed;
    };
    crate::haptics::fine(ui.ctx());
    let word = words[tapped].0;
    if word == "MORE" {
        state.flags.insert(HALF, usize::from(!more));
        return changed;
    }
    if !live {
        crate::haptics::play(ui.ctx(), crate::haptics::Kind::Reject);
        return changed;
    }
    match word {
        "M" => {
            if let Some(fx) = data.fx_mut(k) {
                fx.chance = if mute { 1.0 } else { 0.0 };
            }
        }
        "REV" => {
            if let Some(set) = data.settings_mut(k) {
                set.reverse = !set.reverse;
            }
        }
        // In its middle, as the audio editor does; both halves go on with what the whole had.
        "SPLIT" => {
            let end = slices.get(k + 1).copied().unwrap_or(frames);
            data.take_over(&slices);
            let mid = (slices[k] + end) / 2;
            if data.add_marker(mid as u32, frames as u32).is_none() {
                crate::haptics::play(ui.ctx(), crate::haptics::Kind::Reject);
            }
        }
        // With the next one; the last with the one before it.
        "JOIN" => {
            data.take_over(&slices);
            let gone = if k + 1 < count { k + 1 } else { k };
            if gone == 0 || !data.remove_marker(gone) {
                crate::haptics::play(ui.ctx(), crate::haptics::Kind::Reject);
            }
            state.settings.insert(CHOSEN, gone.saturating_sub(1) as f32);
        }
        _ => {
            if let Some(set) = data.settings_mut(k) {
                *set = SliceSettings::default();
            }
            if let Some(fx) = data.fx_mut(k) {
                *fx = SliceFx::default();
            }
        }
    }
    old::store(module, &data);
    changed
}

/// What the window says of a slice: what it does first of all.
pub(super) fn mark(set: &SliceSettings, fx: &SliceFx) -> Option<String> {
    Some(match () {
        () if fx.chance <= 0.0 => "MUTE".to_owned(),
        () if fx.chance < 1.0 => format!("{:.0} %", 100.0 * fx.chance),
        () if fx.roll > 1 => format!("x{}", fx.roll),
        () if set.pitch.round() != 0.0 => format!("{:+.0}", set.pitch),
        () if set.reverse => "REV".to_owned(),
        () if fx.bend != 0.0 => format!("{:+.0} >", fx.bend),
        () if fx.filter < 0.0 => "LP".to_owned(),
        () if fx.filter > 0.0 => "HP".to_owned(),
        () => return None,
    })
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
            (ROLL, 0.25),
            (BEND, 0.25),
            (FINE, 0.7),
            (FADE, 0.3),
            (DECAY, 0.6),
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
