//! Module settings in the engine: what a module's `CSTM` holds and what its card edits live, by the panel `#n` keys of
//! [`settings_from_cstm`]. A build reads every module's blob through it; a live edit arrives as `SetSetting` with the
//! same key. Instruments take theirs through `Instrument::set_setting`; of the effects, the Pitcher takes its note
//! enables, the Multiband its soloed band and the Analyzer the settings its analysis reads. The few a build derives
//! app-thread data from rebuild the engine instead ([`rebuilds`]).

use std::collections::HashMap;

use honeydew_audio::AudioEffect;
use honeydew_audio::gmsynth;
use honeydew_audio::{analyzer, eq_one, limiter_one};

use crate::panels::cstm::{
    DIRECTWAVE, Field, MULTIBAND_SOLO_BAND, PITCHER, SLICER, cstm_from_settings, settings_from_cstm,
};
use crate::song::Song;

/// A drum slot's `SetSetting` keys (instance −slot id), which the strip's `REV`, `Cut...` and `Poly` change live: its
/// `MAIN` reverse (@1036) and overlap (@1050) flags, on above 0, and its cut group (@1049).
pub const SLOT_REVERSE: u32 = 1036;
pub const SLOT_CUT_GROUP: u32 = 1049;
pub const SLOT_OVERLAP: u32 = 1050;
/// A drum slot's envelope bends (Honeydew's own; no `MAIN` offsets): the attack's, then the decay's and the release's.
pub const SLOT_CURVE: u32 = 5000;

/// A setting the engine reads only at build to derive app-thread data: the DW Sampler's zones
/// from its `PATh`, `ZONE` and `MIDI` blob, and the Slicer's slices from Sensitivity. An edit rebuilds the
/// engine instead of sending `SetSetting`; every other setting is live, GMSynth's waveA and waveB included
/// ([`prepare`]).
pub fn rebuilds(type_id: u16, key: u32) -> bool {
    let fields: &[Field] = match type_id {
        1 => DIRECTWAVE,
        33 => SLICER,
        _ => &[],
    };
    fields.iter().any(|field| field.n == key)
}

/// A GM Synth's custom tables as settings: for each oscillator that took a wavetable from a file, [`gmsynth::CUSTOM_A`] or
/// [`gmsynth::CUSTOM_B`] with the table's id, built here on the app thread the first time its content is used (one table for
/// every module holding the same content), or 0 (silent) when it cannot be built or too many tables are in use.
pub(crate) fn custom_tables(file: &crate::song::ModuleFileState) -> Vec<(u32, f32)> {
    let keys = [gmsynth::CUSTOM_A, gmsynth::CUSTOM_B];
    (file.tables.iter().zip(keys))
        .filter_map(|(table, key)| {
            let table = table.as_ref()?;
            let id = gmsynth::register_table(table.key, || {
                honeydew_audio::wavetable::FrameTable::from_cycles(&table.cycles())
            });
            Some((key, id.map_or(0.0, |id| id as f32)))
        })
        .collect()
}

/// App thread: builds what a live `SetSetting` of `key` = `value` on a `type_id` module needs, before it is sent. A
/// GMSynth's waveA and waveB are shape tables, built once per process (2 MB, a few ms) so the audio thread only takes
/// the built one (`gmsynth::prepare_setting`).
pub fn prepare(type_id: u16, key: u32, value: f32) {
    if type_id == 2 {
        gmsynth::prepare_setting(key, value);
    }
}

/// A setting that is on the screen and in the engine but not in the song (a Multiband's soloed band, a module's
/// key-learn: UI state): a new engine starts without it, so `AudioLink` sends it again.
pub fn screen_only(type_id: u16, key: u32) -> bool {
    (type_id == 36 && key == MULTIBAND_SOLO_BAND)
        || (type_id == eq_one::EQ_ONE && key == eq_one::LISTEN)
        || (type_id == limiter_one::LIMITER && key == limiter_one::BEFORE)
        || (type_id == analyzer::ANALYZER && analyzer::screen_only(key))
        || key == honeydew_audio::instrument::KEY_LEARN
}

/// Every module's saved settings as `(channel, instance_id, key, value)`, each module's in key order: what a build
/// applies. A module without a blob, or with one the `CSTM` reader rejects, has a new module's (its new blob's), so one
/// An edit's engine takes over from a module that had others (a `Default` preset, an undo) takes them, as a fresh build
/// has them.
pub(super) fn saved(song: &Song) -> Vec<(usize, i32, u32, f32)> {
    let mut out = Vec::new();
    for (channel, ch) in song.channels.iter().enumerate() {
        for module in &ch.rack.modules {
            if module.type_id == honeydew_audio::sampler::SAMPLER {
                let notes = f32::from(crate::song::scales::notes_of(song));
                out.push((
                    channel,
                    module.instance_id,
                    honeydew_audio::sampler::LIVE_SCALE,
                    notes,
                ));
            }
            let read = |blob: &[u8]| settings_from_cstm(module.type_id, blob);
            let new = || cstm_from_settings(module.type_id, &HashMap::new(), None);
            let blob = module.file.custom_data.as_deref();
            let Some(settings) = blob.and_then(read).or_else(|| read(&new()?)) else {
                continue;
            };
            let mut settings: Vec<(u32, f32)> = settings.into_iter().collect();
            // A GM Synth's wavetables from files come with its settings, not from its blob.
            if module.type_id == 2 {
                settings.extend(custom_tables(&module.file));
            }
            settings.sort_by_key(|&(key, _)| key);
            out.extend(
                settings
                    .into_iter()
                    .map(|(key, value)| (channel, module.instance_id, key, value)),
            );
        }
    }
    out
}

/// Setting `key` = `value` on `effect`; a key the effect does not take is ignored. Real-time safe.
/// - Pitcher (25): a note button C…B (#5–#16, on from 0.5) sets that note enable. Scale (#20) and Key (#21) only set
///   The panel's spinners; the buttons they rewrite arrive as their own keys.
/// - Multiband (36): [`MULTIBAND_SOLO_BAND`] solos band k − 1 for k = 1…3, none for 0.
/// - Analyzer (26): what is on its screen only ([`analyzer::screen_only`]). What an old one kept in its blob became
///   params as its song was read.
pub(super) fn apply(effect: &mut AudioEffect, key: u32, value: f32) {
    match effect.type_id() {
        25 => {
            let note = PITCHER[..12].iter().position(|field| field.n == key);
            if let (Some(note), Some(mut notes)) = (note, effect.pitcher_notes()) {
                notes[note] = value >= 0.5;
                let _ = effect.set_pitcher_notes(notes);
            }
        }
        analyzer::ANALYZER => effect.set_screen(key, value),
        // The band that is heard alone, 1 … 6, or 0.
        eq_one::EQ_ONE if key == eq_one::LISTEN => {
            effect.set_eq_listen((value.round() as usize).checked_sub(1));
        }
        limiter_one::LIMITER if key == limiter_one::BEFORE => effect.set_before(value >= 0.5),
        36 if key == MULTIBAND_SOLO_BAND => {
            let band = (value.max(0.0).round() as usize).checked_sub(1);
            let _ = effect.set_multiband_solo_band(band.filter(|&band| band < 3));
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::f32::consts::TAU;

    use honeydew_audio::device::AudioRenderer;
    use honeydew_audio::pitcher::DEFAULT_NOTES;
    use honeydew_audio::{AudioEffect, ProcessContext};

    use super::super::SongAudioEngine;
    use crate::panels::cstm::{MULTIBAND_SOLO_BAND, cstm_from_settings};
    use crate::song::{ChannelKind, Song, SynthKind};

    /// The Sampler is told the notes of the song's scale, and again when it changes.
    #[test]
    fn a_sampler_knows_the_notes_of_the_song() {
        use honeydew_audio::sampler::{LIVE_SCALE, SAMPLER};
        let mut song = Song::default();
        song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
        let id = 5;
        let module = crate::song::ModuleInstance::new(SAMPLER, id);
        song.channels[1].rack.modules = vec![module];
        let told = |song: &Song| {
            let all = super::saved(song);
            let own = all.iter().find(|s| s.2 == LIVE_SCALE).copied();
            own.map(|s| (s.0, s.1, s.3 as u16))
        };
        assert_eq!(told(&song), Some((1, id, 0xFFF)));
        song.key_scale = 1;
        assert_eq!(told(&song), Some((1, id, 0b1010_1011_0101)));
    }

    const RATE: f32 = 8_000.0;
    /// Channel 1's modules: its MiniSynth is 2, then the Pitcher and the Multiband.
    const PITCHER: i32 = 3;
    const MULTIBAND: i32 = 4;

    /// The note enables of `notes` (pitch classes, 0 = C).
    fn mask(notes: &[usize]) -> [bool; 12] {
        std::array::from_fn(|note| notes.contains(&note))
    }

    /// A Pitcher blob with the note buttons (#5–#16) of `notes`.
    fn pitcher_blob(notes: [bool; 12]) -> Option<Vec<u8>> {
        let settings: HashMap<u32, f32> = (0..12)
            .map(|note| (5 + note as u32, f32::from(u8::from(notes[note]))))
            .collect();
        cstm_from_settings(25, &settings, None)
    }

    /// Channel 1: a MiniSynth, a Pitcher holding `cstm`, then a Multiband.
    fn engine(cstm: Option<Vec<u8>>) -> SongAudioEngine {
        let mut song = Song {
            tempo_bpm: 120.0,
            ..Song::default()
        };
        song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
        let rack = &mut song.channels[1].rack;
        assert_eq!((rack.add(25), rack.add(36)), (PITCHER, MULTIBAND));
        rack.get_mut(PITCHER).unwrap().file.custom_data = cstm;
        SongAudioEngine::new(&song, RATE).unwrap()
    }

    fn notes(engine: &SongAudioEngine) -> [bool; 12] {
        let effect = engine.audio.effect(1, PITCHER).unwrap();
        effect.pitcher_notes().unwrap()
    }

    /// One second of a `hz` sine through `effect`; returns the left output.
    fn through(effect: &mut AudioEffect, hz: f32) -> Vec<f32> {
        let mut left: Vec<f32> = (0..RATE as usize)
            .map(|i| (TAU * hz * i as f32 / RATE).sin() * 0.4)
            .collect();
        let mut right = left.clone();
        let context = ProcessContext {
            sample_rate: RATE,
            tempo_bpm: 120.0,
            start_beat: 0.0,
            playing: true,
        };
        effect.process(&mut left, &mut right, context).unwrap();
        left
    }

    /// The pitch the engine's Pitcher makes of a 220 Hz A3 at its fastest Speed, from its upward zero crossings
    /// once the glide settles.
    fn heard(engine: &mut SongAudioEngine) -> f32 {
        let effect = engine.audio.effect_mut(1, PITCHER).unwrap();
        effect.set_parameter(1, 1.0).unwrap();
        let tail = through(effect, 220.0).split_off(5_000);
        let crossings = tail.windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0);
        crossings.count() as f32 * RATE / tail.len() as f32
    }

    #[test]
    fn the_analyzers_screen_reaches_the_audio() {
        use honeydew_audio::analysis::analyzer::seen;
        use honeydew_audio::analyzer as a;
        let mut song = Song::default();
        song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
        let slot = song.channels[1].rack.add(a::ANALYZER);
        let mut engine = SongAudioEngine::new(&song, RATE).unwrap();
        let page = |engine: &SongAudioEngine| {
            let effect = engine.audio.effect(1, slot).unwrap();
            seen(effect.analysis()).unwrap().page()
        };
        assert_eq!(page(&engine), a::SPECTRUM);
        engine.set_setting(1, slot, a::PAGE_NOW, a::item_value(a::STEREO, 5));
        assert_eq!(page(&engine), a::STEREO);
        // Both sides as one.
        engine.set_setting(1, slot, a::HEAR_MONO, 1.0);
        let context = ProcessContext {
            sample_rate: RATE,
            tempo_bpm: 120.0,
            start_beat: 0.0,
            playing: true,
        };
        let mut left: Vec<f32> = (0..9600).map(|i| (i as f32 * 0.1).sin()).collect();
        let mut right = vec![0.0; left.len()];
        let effect = engine.audio.effect_mut(1, slot).unwrap();
        effect.process(&mut left, &mut right, context).unwrap();
        assert_eq!(left[9000..], right[9000..]);
        assert!(left[9000..].iter().any(|v| v.abs() > 0.4));
    }

    #[test]
    fn the_settings_the_engine_derives_app_thread_data_from_rebuild_it() {
        use super::rebuilds;
        // The DW Sampler's (its zones come from its whole blob), the Slicer's Sensitivity (its slices).
        assert!(rebuilds(1, 11800) && rebuilds(33, 3100));
        // GMSynth's waveA and waveB (their shapes are built by `prepare` first) and PB RANGE, a Pitcher note, the
        // Multiband's band: live.
        assert!(!rebuilds(2, 21100) && !rebuilds(2, 21200) && !rebuilds(2, 36100));
        assert!(!rebuilds(25, 5) && !rebuilds(36, MULTIBAND_SOLO_BAND));
        assert!(!rebuilds(25, 3100) && !rebuilds(33, 21100));
    }

    #[test]
    fn a_pitcher_without_a_blob_snaps_to_c_minor() {
        assert_eq!(notes(&engine(None)), DEFAULT_NOTES);
    }

    #[test]
    fn a_loaded_pitcher_corrects_to_its_saved_mask() {
        // Only D and G: A3 goes to G3, 2 semitones down (D4 is 5 up).
        let mut engine = engine(pitcher_blob(mask(&[2, 7])));
        assert_eq!(notes(&engine), mask(&[2, 7]));
        let hz = heard(&mut engine);
        assert!((hz - 196.0).abs() < 10.0, "{hz}");
    }

    /// A Pitcher whose blob goes away (its `Default` preset, an undo) in an edit that re-syncs a rolling transport is
    /// taken over with a new module's notes, as a fresh build of the edited song has them.
    #[test]
    fn a_pitcher_whose_blob_goes_away_through_a_re_sync_takes_the_new_module_notes() {
        let mut old = engine(pitcher_blob(mask(&[2, 7])));
        old.play();
        old.render(&mut [0.0; 512], 2);
        let mut new = engine(None).adopting_edit(true, Vec::new());
        new.take_over(&mut old);
        assert_eq!(notes(&new), notes(&engine(None)));
    }

    #[test]
    fn a_live_note_edit_reaches_the_pitcher() {
        let mut engine = engine(pitcher_blob(mask(&[2, 7])));
        // The A button (#14) on, then D (#7) and G (#12) off: A3 stays A3.
        engine.set_setting(1, PITCHER, 14, 1.0);
        assert_eq!(notes(&engine), mask(&[2, 7, 9]));
        engine.set_setting(1, PITCHER, 7, 0.0);
        engine.set_setting(1, PITCHER, 12, 0.0);
        assert_eq!(notes(&engine), mask(&[9]));
        let hz = heard(&mut engine);
        assert!((hz - 220.0).abs() < 10.0, "{hz}");
        // Scale (#20) and Key (#21) only set the spinners; the buttons they rewrite come as their own keys. A NaN, and
        // a note key on another module, change nothing.
        engine.set_setting(1, PITCHER, 20, 1.0);
        engine.set_setting(1, PITCHER, 21, 3.0);
        engine.set_setting(1, PITCHER, 5, f32::NAN);
        engine.set_setting(1, MULTIBAND, 5, 1.0);
        assert_eq!(notes(&engine), mask(&[9]));
    }

    #[test]
    fn the_soloed_band_reaches_the_multiband() {
        // An 80 Hz tone is in the Low band: soloing High mutes it, soloing Low or none keeps it.
        let mut engine = engine(None);
        let mut energy = |band: f32| {
            engine.set_setting(1, MULTIBAND, MULTIBAND_SOLO_BAND, band);
            let effect = engine.audio.effect_mut(1, MULTIBAND).unwrap();
            effect.reset();
            through(effect, 80.0).iter().map(|s| s * s).sum::<f32>()
        };
        let (all, low, high, none) = (energy(0.0), energy(1.0), energy(3.0), energy(0.0));
        assert!(low > 10.0 * high, "Low {low}, High {high}");
        assert!(
            all > 10.0 * high && none > 10.0 * high,
            "{all} {none} {high}"
        );
    }
}
