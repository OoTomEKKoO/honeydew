//! Effect and note-effect panels, one file per module. Each file has `panel()` and
//! `REFERENCE`, the section table's rects for the data-driven test.

pub(super) use pitcher_2::derive_scale;
pub(crate) use scale::couple_scale;
pub(crate) use tremolo::couple_param;

use std::sync::Arc;

use eframe::egui::{Id, Ui};
use honeydew_audio::MeterSnapshot;

mod analyzer;
mod arpeggiator;
mod autoduck;
mod autoduck_legacy;
mod chorus;
mod comb_filter;
mod compressor;
mod display;
mod distortion;
mod equalizer;
mod filter;
mod flanger;
mod gate;
mod graphic_eq;
mod leveller;
mod limiter;
mod limiter_legacy;
mod multi_fx;
mod multiband;
mod note_echo;
mod phaser;
mod pitcher;
mod pitcher_2;
mod randomizer;
mod reverb;
mod reverb_2;
mod reverb_legacy;
mod scale;
mod spacer;
mod spreader;
mod stereoizer;
mod tape_delay;
mod tape_stop;
mod transpose;
mod tremolo;
mod tuned_eq;
mod tuner;
mod waveshaper;
mod wow_flutter;
// Not in `modules!`: Honeydew's own effects, outside the registry's `modules()`.
pub(super) mod de_esser;
pub(super) mod denoise;
pub(super) mod distortion_one;
pub(super) mod dual_filter;
mod dual_filter_overlay;
pub(super) mod dynamic_eq;
pub(crate) mod eq_one;
pub(super) mod filter_one;
pub(super) mod fm_mod;
pub(super) mod half_time;
pub(super) mod lemon;
pub(super) mod limiter_one;
pub(super) mod modulator;
pub(super) mod mseg;
pub(super) mod ott;
pub(super) mod random;
pub(super) mod room_one;
pub(super) mod sampler;
pub(super) mod snake;
pub(super) mod sting;
pub(super) mod trance_delay;
pub(super) mod trance_gate;
pub(super) mod wavetable_osc;

modules! {
    3 => equalizer,
    4 => multi_fx,
    5 => limiter_legacy,
    6 => distortion,
    7 => graphic_eq,
    8 => compressor,
    9 => filter,
    10 => autoduck_legacy,
    11 => chorus,
    12 => reverb_legacy,
    13 => flanger,
    14 => phaser,
    15 => stereoizer,
    18 => tape_delay,
    20 => leveller,
    24 => tuner,
    25 => pitcher,
    26 => analyzer,
    27 => gate,
    28 => limiter,
    29 => autoduck,
    30 => tuned_eq,
    32 => reverb,
    34 => spacer,
    35 => reverb_2,
    36 => multiband,
    40 => comb_filter,
    41 => waveshaper,
    42 => tape_stop,
    43 => wow_flutter,
    44 => spreader,
    45 => pitcher_2,
    46 => tremolo,
    47 => note_echo,
    48 => transpose,
    49 => randomizer,
    50 => scale,
    51 => arpeggiator,
}

/// Where the rack posts a module's latest meter (a [`MeterSnapshot`]) for its panel's draws, in egui temp data: under
/// the id of the `ui` the panel draws in. It lives with the panels, below the rack, so they need not reach up into it.
fn meter_id(ui: &Ui, instance_id: i32) -> Id {
    ui.id().with(("module meter", instance_id))
}

/// Where the rack posts the module's analysis (`honeydew_audio::analysis`), beside its meter.
fn analysis_id(ui: &Ui, instance_id: i32) -> Id {
    meter_id(ui, instance_id).with("analysis")
}

/// The rack's hand-off to the panel draws: module `instance_id`'s meter and analysis this frame, or `None` without a
/// running stream, so the draws rest and stop polling.
pub fn post_feed(ui: &Ui, instance_id: i32, feed: Option<(MeterSnapshot, &[f32])>) {
    let (meter, analysis) = (meter_id(ui, instance_id), analysis_id(ui, instance_id));
    ui.data_mut(|d| match feed {
        Some((value, slab)) => {
            d.insert_temp(meter, value);
            d.insert_temp(analysis, Arc::<[f32]>::from(slab));
        }
        None => {
            d.remove_temp::<MeterSnapshot>(meter);
            d.remove_temp::<Arc<[f32]>>(analysis);
        }
    });
}

/// The module's analysis as the rack posted it ([`post_feed`]); `None` outside a rack or without a running stream.
/// While there is one, the next frame comes within 50 ms, as for [`leveller::live_meter`]: the audio moves with no
/// input to repaint for.
pub(crate) fn live_analysis(ui: &Ui, instance_id: i32) -> Option<Arc<[f32]>> {
    live_analysis_within(ui, instance_id, 50)
}

/// [`live_analysis`] for a picture that follows the sound closely (a spectrum, a moving filter): the next frame comes within
/// 16 ms, about 60 a second, while there is a running stream.
pub(crate) fn live_analysis_fast(ui: &Ui, instance_id: i32) -> Option<Arc<[f32]>> {
    live_analysis_within(ui, instance_id, 16)
}

fn live_analysis_within(ui: &Ui, instance_id: i32, millis: u64) -> Option<Arc<[f32]>> {
    let slab = ui.data(|d| d.get_temp(analysis_id(ui, instance_id)));
    // A stream that stands still has nothing new to show: only what changes asks for the next frame.
    let shown_id = analysis_id(ui, instance_id).with("shown");
    let shown: Option<Arc<[f32]>> = ui.data(|d| d.get_temp(shown_id));
    if slab.is_some() && slab != shown {
        let millis = match crate::app::eco_screen(ui.ctx()) {
            true => millis.max(33),
            false => millis,
        };
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(millis));
        ui.data_mut(|d| d.insert_temp(shown_id, slab.clone().unwrap_or_default()));
    }
    slab
}

/// Where a wave of the Wavetable Osc's table stands by itself on the way of its WT POS ([`widgets::table_marks`]).
pub(crate) fn wavetable_marks(module: &crate::song::ModuleInstance) -> Vec<f32> {
    use honeydew_audio::wavetable_osc as w;
    let item = w::table_item(module.params.get(w::TABLE).copied().unwrap_or(0.0));
    if item == w::CUSTOM_TABLE {
        let own = module.file.tables[0].as_ref();
        return own.map_or_else(Vec::new, |t| {
            crate::ui::widgets::table_marks(t.frames(), None)
        });
    }
    let shapes = (item == w::BASIC_TABLE).then_some(crate::ui::mod_bar::BASIC_SHAPES);
    crate::ui::widgets::table_marks(w::table(item).frames(), shapes)
}
