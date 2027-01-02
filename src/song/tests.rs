use super::*;

fn names(song: &Song) -> Vec<&str> {
    song.channels.iter().map(|c| c.name.as_str()).collect()
}

#[test]
fn a_new_song_holds_only_the_master() {
    let song = Song::default();
    assert_eq!(names(&song), ["MASTER"]);
    assert_eq!(song.master().kind, ChannelKind::Master);
    assert_eq!(song.master().hue, 0.6);
    // HEAD@264, the new-song default: the startup song. The Song options dialog's own default is 140.
    assert_eq!(song.tempo_bpm, 120.0);
    assert_eq!(
        song.time_sig,
        TimeSig {
            subdivision: 4,
            beats_per_bar: 4
        }
    );
}

#[test]
fn time_sig_steps_and_bars_count_0_as_1() {
    let sig = |subdivision, beats_per_bar| TimeSig {
        subdivision,
        beats_per_bar,
    };
    assert_eq!((sig(3, 7).steps_per_beat(), sig(3, 7).bar_beats()), (3, 7));
    assert_eq!((sig(0, 0).steps_per_beat(), sig(0, 0).bar_beats()), (1, 1));
    // b = TDIV byte 1 whatever the subdivision, never num·4/den.
    for (d, b) in [(4, 4), (4, 3), (2, 7), (8, 6), (4, 0)] {
        assert_eq!(sig(d, b).bar_beats(), u32::from(b.max(1)), "{d}/{b}");
    }
    assert_eq!(sig(4, 4).step_ticks(), 32.0);
    assert!((sig(3, 4).step_ticks() - 128.0 / 3.0).abs() < 1e-12);
    // Steps start at round(i·128/d).
    let starts = |d| (0..7).map(|i| sig(d, 4).step_start(i)).collect::<Vec<_>>();
    assert_eq!(starts(4), [0, 32, 64, 96, 128, 160, 192]);
    assert_eq!(starts(3), [0, 43, 85, 128, 171, 213, 256]);
    assert_eq!(starts(6), [0, 21, 43, 64, 85, 107, 128]);
    // Every tick lies in the last step starting at or before it, for every d up to a step a tick.
    for d in 1..=128u8 {
        let s = sig(d, 4);
        for i in 0..600 {
            let (a, b) = (s.step_start(i), s.step_start(i + 1));
            assert_eq!(s.step_of(a), i, "d {d} step {i}");
            if b > a {
                assert_eq!(s.step_of(b - 1), i, "d {d} step {i}");
            }
        }
    }
}

#[test]
fn repeated_names_get_the_next_number() {
    let mut song = Song::default();
    for _ in 0..3 {
        song.add_channel(ChannelKind::Drums);
    }
    assert_eq!(names(&song), ["MASTER", "Drums", "Drums 2", "Drums 3"]);
}

#[test]
fn the_smallest_free_number_is_used() {
    let mut song = Song::default();
    song.channels
        .push(Channel::new("Drums 2".to_owned(), ChannelKind::Drums, 0.0));
    song.add_channel(ChannelKind::Drums);
    song.add_channel(ChannelKind::Drums);
    assert_eq!(names(&song), ["MASTER", "Drums 2", "Drums", "Drums 3"]);
}

#[test]
fn an_audio_record_channel_is_named_record_and_its_channel_id() {
    // `Record <ID>`, the ID being CHHD@1080, which is never reused.
    let mut song = Song::default();
    song.add_channel(ChannelKind::Drums);
    song.delete_channel(1);
    song.add_channel(ChannelKind::AudioRecord);
    song.add_channel(ChannelKind::AudioRecord);
    assert_eq!(names(&song), ["MASTER", "Record 2", "Record 3"]);
    assert_eq!(song.channels[1].id, 2);
}

/// Every kind is named by its menu label, except that `Audio Record` is `Record <ID>`
/// ([`an_audio_record_channel_is_named_record_and_its_channel_id`]).
#[test]
fn names_are_the_menu_labels() {
    let mut song = Song::default();
    for kind in ChannelKind::ADDABLE {
        song.add_channel(kind);
    }
    for synth in SynthKind::ALL {
        song.add_channel(ChannelKind::Synth(synth));
    }
    assert_eq!(
        names(&song)[1..],
        [
            "Drums",
            "Instrument",
            "Audio Clip",
            // A send is `Effect <channel ID>`, not its menu label.
            "Effect 4",
            "Record 5",
            "Rack",
            "MiniSynth",
            "DW Sampler",
            "GMSynth",
            "Transistor Bass",
            "SuperSaw",
            "Slicer",
            "3x Osc",
            "SoundFont Player",
            "Wavetable Osc",
            "Sting",
            "Sampler",
        ]
    );
}

#[test]
fn hue_steps_by_the_golden_ratio_from_the_master_hue() {
    let mut song = Song::default();
    for _ in 0..3 {
        song.add_channel(ChannelKind::Instrument);
    }
    // fract(0.6 + n * 0.618034) for n = 1, 2, 3.
    for (channel, want) in song.channels[1..]
        .iter()
        .zip([0.218034, 0.836068, 0.454102])
    {
        assert!(
            (channel.hue - want).abs() < 1e-6,
            "{} vs {want}",
            channel.hue
        );
    }
}

#[test]
fn channel_params_default_to_rprm_and_name_level_pan_and_pitch_bend() {
    let mut p = ChannelParams::default();
    assert_eq!(p.0, [0.8531, 0.5, 0.0, 0.0, 0.5, 0.0]);
    assert_eq!((p.level(), p.pan(), p.pitch_bend()), (0.8531, 0.5, 0.5));
    p.0 = [0.1, 0.2, 0.3, 0.4, 0.6, 0.7];
    assert_eq!((p.level(), p.pan(), p.pitch_bend()), (0.1, 0.2, 0.6));
    assert_eq!(Channel::master().params, ChannelParams::default());
}

#[test]
fn instance_ids_start_at_2_and_are_never_reused() {
    let mut rack = Rack::default();
    assert_eq!(rack.last_instance_id, 1);
    assert_eq!(rack.add(6), 2);
    assert_eq!(rack.add(11), 3);
    assert_eq!(rack.remove(3).map(|m| m.type_id), Some(11));
    assert_eq!(rack.last_instance_id, 3);
    assert_eq!(rack.insert(0, 9), 4);
    assert_eq!(rack.add(13), 5);
    assert_eq!(rack.last_instance_id, 5);
    let ids: Vec<i32> = rack.modules.iter().map(|m| m.instance_id).collect();
    assert_eq!(ids, [4, 2, 5]);
    assert_eq!(rack.get(2).map(|m| m.type_id), Some(6));
    assert_eq!(rack.get(3), None);
    assert_eq!(rack.remove(3), None);
}

#[test]
fn modules_move_within_the_chain() {
    let mut rack = Rack::default();
    for type_id in [6, 9, 11] {
        rack.add(type_id);
    }
    let order = |rack: &Rack| {
        rack.modules
            .iter()
            .map(|m| m.instance_id)
            .collect::<Vec<_>>()
    };
    assert!(rack.move_up(3));
    assert_eq!(order(&rack), [3, 2, 4]);
    assert!(!rack.move_up(3), "already first");
    assert!(rack.move_down(2));
    assert_eq!(order(&rack), [3, 4, 2]);
    assert!(!rack.move_down(2), "already last");
    assert!(!rack.move_up(99));
}

#[test]
fn module_params_start_at_the_registry_defaults() {
    let m = ModuleInstance::new(6, 2); // Distortion
    assert_eq!(m.params.len(), 7);
    assert_eq!(m.params[1], 0.25);
    assert_eq!(m.common, CommonParams::default());
    assert_eq!(
        (m.common.post_gain(), m.common.mix(), m.common.wet_pan()),
        (0.5, 1.0, 0.5)
    );
    assert!(!m.minimized);
    // Instruments take their registry defaults too; unregistered ids start empty.
    assert_eq!(ModuleInstance::new(0, 2).params.len(), 44); // MiniSynth
    assert!(ModuleInstance::new(17, 2).params.is_empty());
}

#[test]
fn lane_0_follows_the_channel_kind() {
    let mut song = Song::default();
    for kind in [
        ChannelKind::EffectTrack,
        ChannelKind::Instrument,
        ChannelKind::Drums,
        ChannelKind::AudioClip,
        ChannelKind::AudioRecord,
        ChannelKind::Synth(SynthKind::SuperSaw),
    ] {
        song.add_channel(kind);
    }
    let level = Some(AutomationTarget {
        instance_id: 0,
        param: 0,
    });
    let lane0: Vec<(LaneKind, Option<AutomationTarget>)> = song
        .channels
        .iter()
        .map(|c| (c.lanes[0].kind, c.lanes[0].target))
        .collect();
    assert_eq!(
        lane0,
        [
            (LaneKind::Automation, level),
            (LaneKind::Automation, level),
            (LaneKind::Notes, None),
            (LaneKind::Drums, None),
            (LaneKind::Audio, None),
            (LaneKind::Audio, None),
            (LaneKind::Notes, None),
        ]
    );
    assert!(song.channels.iter().all(|c| c.lanes.len() == 1));
    // DESc @28: a channel param's lane is named by the param alone.
    assert_eq!(song.master().lanes[0].label, "Level");
}

#[test]
fn sends_get_unique_bus_ids_and_everything_routes_to_the_master() {
    let mut song = Song::default();
    song.add_channel(ChannelKind::EffectTrack);
    song.add_channel(ChannelKind::Drums);
    song.add_channel(ChannelKind::EffectTrack);
    let buses: Vec<(u32, i32, i32)> = song
        .channels
        .iter()
        .map(|c| (c.kind.file_kind(), c.bus_id, c.output_bus))
        .collect();
    assert_eq!(
        buses,
        [
            (0x000, -1, -1),
            (0x080, 1, -1),
            (0x100, -1, -1),
            (0x080, 2, -1)
        ]
    );
}

fn clip(start_tick: u32, visible: f64, looped: f64, offset: f64) -> Clip {
    Clip {
        id: 1,
        start_tick,
        visible_len_beats: visible,
        loop_len_beats: looped,
        offset_beats: offset,
        events: vec![Event::Automation {
            pos: 0,
            value: 0.5,
            control: true,
        }],
        muted: false,
        file: ClipFileState::default(),
    }
}

#[test]
fn song_tick_wraps_the_content_inside_the_visible_length() {
    let c = clip(512, 8.0, 4.0, 0.0);
    assert_eq!(c.song_tick(0), Some(512));
    assert_eq!(c.song_tick(100), Some(612));
    let ticks: Vec<u64> = c.events_in_song_range(0, 10_000).map(|(t, _)| t).collect();
    assert_eq!(ticks, [512, 1024]);
    // Offset 1 beat: content pos 0 lands 3 beats into the clip.
    assert_eq!(clip(512, 8.0, 4.0, 1.0).song_tick(0), Some(512 + 384));
    // Visible 2 beats: content pos 0 at offset 1 beat lies beyond the visible end.
    assert_eq!(clip(512, 2.0, 4.0, 1.0).song_tick(0), None);
    // Visible 0 means the loop length.
    assert_eq!(clip(512, 0.0, 4.0, 0.0).song_tick(511), Some(1023));
    assert_eq!(
        clip(512, 4.0, 0.0, 0.0).song_tick(0),
        None,
        "no loop length"
    );
}

#[test]
fn events_in_song_range_iterate_repetitions_in_time_order() {
    let mut c = clip(512, 11.0, 4.0, 1.0);
    c.events = [0, 128, 384]
        .map(|pos| Event::Note {
            pos,
            len_beats: 0.5,
            key: 60,
            velocity: Event::DEFAULT_VELOCITY,
            pan: Event::DEFAULT_PAN,
            slide: false,
        })
        .to_vec();
    // Content pos p plays at 512 + (p - 128) mod 512, repeated every 512 ticks for 1408 ticks.
    let ticks = |start, end| -> Vec<(u64, u32)> {
        c.events_in_song_range(start, end)
            .map(|(t, e)| (t, e.pos()))
            .collect()
    };
    assert_eq!(
        ticks(0, u64::MAX),
        [
            (512, 128),
            (768, 384),
            (896, 0),
            (1024, 128),
            (1280, 384),
            (1408, 0),
            (1536, 128),
            (1792, 384) // 1920 (pos 0) is at the visible end
        ]
    );
    assert_eq!(ticks(1024, 1408), [(1024, 128), (1280, 384)]);
    assert_eq!(ticks(0, 512), []);
}

#[test]
fn a_play_rounded_onto_the_next_repetition_is_heard_at_block_boundaries() {
    // Content pos 38 at offset 38.4 ticks plays at 511.6 + k·512, rounded to the next repetition's first tick.
    let mut c = clip(0, 16.0, 4.0, 0.3);
    c.events[0] = Event::Automation {
        pos: 38,
        value: 0.5,
        control: true,
    };
    let ticks =
        |start, end| -> Vec<u64> { c.events_in_song_range(start, end).map(|(t, _)| t).collect() };
    assert_eq!(ticks(0, 4096), [512, 1024, 1536, 2048]);
    for block in [1, 7, 100, 333, 512, 1000] {
        let blocks: Vec<u64> = (0..4096)
            .step_by(block)
            .flat_map(|start| ticks(start, (start + block as u64).min(4096)))
            .collect();
        assert_eq!(blocks, [512, 1024, 1536, 2048], "blocks of {block}");
    }
}

#[test]
fn clip_windows_wrap_offsets_past_the_loop_and_stop_at_the_visible_end() {
    let ticks = |c: &Clip| -> Vec<u64> {
        c.events_in_song_range(0, u64::MAX)
            .map(|(t, _)| t)
            .collect()
    };
    // An offset of a loop and a beat plays like an offset of one beat: content pos 0 lands 3 beats in.
    assert_eq!(
        ticks(&clip(0, 8.0, 4.0, 5.0)),
        ticks(&clip(0, 8.0, 4.0, 1.0))
    );
    assert_eq!(ticks(&clip(0, 8.0, 4.0, 5.0)), [384, 896]);
    // Visible shorter than the loop: one play at most, and none past the end.
    assert_eq!(ticks(&clip(0, 2.0, 4.0, 0.0)), [0]);
    assert!(ticks(&clip(0, 2.0, 4.0, 1.0)).is_empty());
    // No loop length: nothing plays.
    assert!(ticks(&clip(0, 4.0, 0.0, 0.0)).is_empty());
}

#[test]
fn every_kind_but_master_and_send_is_an_instrument_channel_in_files() {
    use SynthKind::*;
    for kind in [
        ChannelKind::Drums,
        ChannelKind::Instrument,
        ChannelKind::AudioClip,
        ChannelKind::AudioRecord,
        ChannelKind::Rack,
        ChannelKind::Synth(MiniSynth),
        ChannelKind::Synth(SoundFontPlayer),
    ] {
        assert_eq!(kind.file_kind(), 0x100, "{kind:?}");
    }
    assert_eq!(ChannelKind::Master.file_kind(), 0x000);
    assert_eq!(ChannelKind::EffectTrack.file_kind(), 0x080);
}

#[test]
fn lanes_allocate_clip_ids_from_1() {
    let mut lane = Lane::new(LaneKind::Notes);
    assert_eq!(lane.add_clip(0, 4.0).id, 1);
    assert_eq!(lane.add_clip(512, 4.0).id, 2);
    assert_eq!(lane.last_clip_id, 2);
}

fn song_with_distortion() -> (Song, i32) {
    let mut song = Song::default();
    song.add_channel(ChannelKind::Instrument);
    let id = song.channel_mut(1).unwrap().rack.add(6);
    (song, id)
}

#[test]
fn automation_labels_read_param_colon_module() {
    let (mut song, id) = song_with_distortion();
    let channel = song.channel_mut(1).unwrap();
    let lane = channel.add_automation_lane(AutomationTarget {
        instance_id: id,
        param: 1,
    });
    assert_eq!(lane.kind, LaneKind::Automation);
    assert_eq!(lane.label, "Drive : Distortion");
    let pitch = AutomationTarget {
        instance_id: 0,
        param: 4,
    };
    assert_eq!(
        channel.automation_label(pitch).as_deref(),
        Some("Pitch Bend")
    );
    // So a renamed channel leaves its lanes' names right.
    channel.name = "Lead".to_owned();
    assert_eq!(
        channel.automation_label(pitch).as_deref(),
        Some("Pitch Bend")
    );
    let missing = AutomationTarget {
        instance_id: 99,
        param: 1,
    };
    assert_eq!(channel.automation_label(missing), None);
    assert_eq!(channel.add_automation_lane(missing).label, "");
    assert_eq!(channel.lanes.len(), 3);
}

#[test]
fn negative_params_target_the_module_common_params() {
    let (mut song, id) = song_with_distortion();
    let mix = AutomationTarget {
        instance_id: id,
        param: AutomationTarget::MIX,
    };
    let channel = song.channel_mut(1).unwrap();
    assert_eq!(
        channel.automation_label(mix).as_deref(),
        Some("Mix : Distortion")
    );
    assert_eq!(channel.param(mix), Some(1.0));
    *channel.param_mut(mix).unwrap() = 0.25;
    let module = song.find_module(1, id).unwrap();
    assert_eq!(module.common.mix(), 0.25);
    for (param, label, value) in [
        (AutomationTarget::POST_GAIN, "Post Gain : Distortion", 0.5),
        (AutomationTarget::WET_PAN, "Wet Pan : Distortion", 0.5),
    ] {
        let target = AutomationTarget {
            instance_id: id,
            param,
        };
        assert_eq!(
            song.channels[1].automation_label(target).as_deref(),
            Some(label)
        );
        assert_eq!(song.channels[1].param(target), Some(value));
    }
    let past = AutomationTarget {
        instance_id: id,
        param: -4,
    };
    assert_eq!(song.channels[1].param(past), None);
}

#[test]
fn targets_resolve_channel_and_module_params() {
    let (mut song, id) = song_with_distortion();
    let channel = song.channel_mut(1).unwrap();
    let level = AutomationTarget {
        instance_id: 0,
        param: 0,
    };
    *channel.param_mut(level).unwrap() = 0.3;
    assert_eq!(channel.params.level(), 0.3);
    let drive = AutomationTarget {
        instance_id: id,
        param: 1,
    };
    assert_eq!(channel.param(drive), Some(0.25));
    *channel.param_mut(drive).unwrap() = 0.75;
    assert_eq!(song.find_module(1, id).unwrap().params[1], 0.75);
    assert_eq!(
        song.channels[1].param(AutomationTarget {
            instance_id: 0,
            param: 6,
        }),
        None
    );
    assert_eq!(song.find_module(1, 99), None);
    assert_eq!(song.find_module(9, id), None);
}

#[test]
fn only_a_drums_channel_gets_a_kit_and_it_starts_with_the_default_kit() {
    let mut song = Song::default();
    for kind in ChannelKind::ADDABLE {
        song.add_channel(kind);
    }
    for channel in &song.channels {
        let expected = (channel.kind == ChannelKind::Drums).then(DrumKit::default_kit);
        assert_eq!(channel.drum_kit, expected, "{}", channel.name);
    }
    // `Default` stays the empty kit, the one a file reader fills.
    assert!(DrumKit::default().slots.is_empty());
}

/// The default kit's pads, in pad order.
const DEFAULT_PADS: [&str; 8] = [
    "Kick",
    "Snare",
    "Clap",
    "Closed Hat",
    "Open Hat",
    "Tom",
    "Perc",
    "Crash",
];

#[test]
fn the_default_kit_has_named_pads_on_built_in_one_shots() {
    // 4–14 pads, as a `.tmpl` kit has.
    let kit = DrumKit::default_kit();
    assert!((4..=14).contains(&kit.slots.len()));
    let pads: Vec<&str> = kit.slots.iter().map(SamplerSlot::pad_name).collect();
    assert_eq!(pads, DEFAULT_PADS);
    for (slot, pad) in kit.slots.iter().zip(DEFAULT_PADS) {
        assert_eq!(slot.folder, format!("Built-in/{pad}"));
        assert_eq!(slot.name, format!("Synth {pad}"));
    }
    // Open and closed hats choke each other (MAIN@1049); nothing else does.
    let cuts: Vec<u8> = kit.slots.iter().map(|s| s.cut_group).collect();
    assert_eq!(cuts, [0, 0, 0, 1, 1, 0, 0, 0]);
}

#[test]
fn every_default_kit_slot_starts_at_the_registry_defaults() {
    for slot in &DrumKit::default_kit().slots {
        assert_eq!(slot.params, SamplerSlot::default().params, "{}", slot.name);
        assert_eq!(slot.params[0], 0.8531, "Level is unity");
    }
}

#[test]
fn the_default_kits_pads_play_48_up() {
    let kit = DrumKit::default_kit();
    let n = kit.slots.len();
    let notes: Vec<Option<u8>> = (0..=n).map(|pad| kit.pad_note(pad)).collect();
    let mut expected: Vec<Option<u8>> = (48..48 + n as u8).map(Some).collect();
    expected.push(None);
    assert_eq!(notes, expected);
}

#[test]
fn a_slot_starts_at_the_registry_defaults() {
    let slot = SamplerSlot::default();
    assert_eq!(
        slot.params,
        // Level 0.8531 is unity (0 dB), the `PRMS` default.
        [0.8531, 0.5, 0.5, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 0.5]
    );
    assert_eq!(slot.cut_group, 0);
    assert_eq!((slot.name.as_str(), slot.folder.as_str()), ("", ""));
}

#[test]
fn the_pad_name_is_the_last_part_of_the_folder() {
    let slot = |folder: &str| SamplerSlot {
        folder: folder.to_owned(),
        ..SamplerSlot::default()
    };
    assert_eq!(slot("Drum Samples\\Kick").pad_name(), "Kick");
    assert_eq!(slot("My Samples/Hats").pad_name(), "Hats");
    assert_eq!(slot("Snare").pad_name(), "Snare");
    assert_eq!(slot("").pad_name(), "");
}

#[test]
fn slot_i_sits_on_pad_i() {
    let kit = DrumKit {
        slots: vec![
            SamplerSlot {
                name: "Kick 01".to_owned(),
                ..SamplerSlot::default()
            },
            SamplerSlot::default(),
        ],
        ..DrumKit::default()
    };
    assert_eq!(kit.slot_on_pad(0).map(|s| s.name.as_str()), Some("Kick 01"));
    assert_eq!(kit.slot_on_pad(1), Some(&SamplerSlot::default()));
    assert_eq!(kit.slot_on_pad(2), None);
    assert_eq!(DrumKit::default().slot_on_pad(0), None);
}

#[test]
fn a_pad_without_a_stored_note_sends_48_plus_its_index() {
    let kit = |n| DrumKit {
        slots: vec![SamplerSlot::default(); n],
        ..DrumKit::default()
    };
    assert_eq!(
        [0, 1, 2, 3].map(|pad| kit(3).pad_note(pad)),
        [Some(48), Some(49), Some(50), None]
    );
    // Past pad 79 the default is no MIDI key.
    assert_eq!(
        (kit(81).pad_note(79), kit(81).pad_note(80)),
        (Some(127), None)
    );
}

#[test]
fn a_new_lane_has_no_swing() {
    let mut song = Song::default();
    song.add_channel(ChannelKind::Drums);
    assert_eq!(song.channels[1].lanes[0].swing, 0.0);
    assert_eq!(Lane::new(LaneKind::Notes).swing, 0.0);
}

#[test]
fn a_synth_channel_starts_with_its_instrument_module() {
    let mut song = Song::default();
    song.add_channel(ChannelKind::Instrument);
    for synth in SynthKind::ALL {
        song.add_channel(ChannelKind::Synth(synth));
    }
    // The instrument type ids, in menu order.
    let ids = SynthKind::ALL.map(SynthKind::type_id);
    assert_eq!(ids, [0, 1, 2, 19, 23, 33, 39, 52, 1011, 1017, 1018]);
    for (channel, id) in song.channels[2..].iter().zip(ids) {
        assert_eq!(channel.rack.modules, [ModuleInstance::new(id, 2)]);
        assert_eq!(channel.rack.last_instance_id, 2);
    }
    // The other kinds start with an empty rack.
    assert!(song.channels[..2].iter().all(|c| c.rack.modules.is_empty()));
}

fn ids(song: &Song) -> Vec<i32> {
    song.channels.iter().map(|c| c.id).collect()
}

#[test]
fn channels_get_unique_ids_and_the_master_has_0() {
    let mut song = Song::default();
    for _ in 0..3 {
        song.add_channel(ChannelKind::Drums);
    }
    assert_eq!(ids(&song), [0, 1, 2, 3]);
    song.delete_channel(2);
    song.add_channel(ChannelKind::Drums);
    assert_eq!(ids(&song), [0, 1, 3, 4]);
    // New channels show their sub-tracks.
    assert!(song.channels.iter().all(|c| !c.zipped));
}

#[test]
fn an_inserted_channel_takes_the_index_and_follows_the_add_rules() {
    let mut song = Song::default();
    song.add_channel(ChannelKind::Drums);
    song.add_channel(ChannelKind::Drums);
    assert_eq!(song.insert_channel(1, ChannelKind::Drums), Some(1));
    assert_eq!(names(&song), ["MASTER", "Drums 3", "Drums", "Drums 2"]);
    assert_eq!(ids(&song), [0, 3, 1, 2]);
    assert!(song.channels[1].drum_kit.is_some());
    let send = song.insert_channel(1, ChannelKind::EffectTrack).unwrap();
    assert_eq!(song.channels[send].bus_id, 1);
}

#[test]
fn a_clone_goes_below_its_source_with_a_new_id_and_name() {
    let mut song = Song::default();
    song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
    song.add_channel(ChannelKind::Drums);
    let synth = &mut song.channels[1];
    synth.lanes[0].add_clip(128, 4.0);
    synth.add_lane(LaneKind::Notes);
    synth.zipped = true;
    synth.params.0[1] = 0.25;
    synth.file.guid = [7; 16];
    assert_eq!(song.clone_channel(1), 2);
    assert_eq!(
        names(&song),
        ["MASTER", "MiniSynth", "MiniSynth 2", "Drums"]
    );
    assert_eq!(ids(&song), [0, 1, 3, 2]);
    // Everything else is the source's: hue, params, rack, lanes and their clips, the hidden sub-tracks.
    let (source, copy) = (&song.channels[1], &song.channels[2]);
    // But not its file identity: the copy's GUID is its own.
    assert_ne!(copy.file.guid, source.file.guid);
    assert_ne!(copy.file.guid, [0; 16]);
    assert_eq!(
        Channel {
            name: source.name.clone(),
            id: source.id,
            file: source.file.clone(),
            ..copy.clone()
        },
        *source
    );
}

#[test]
fn a_cloned_send_owns_a_bus_of_its_own() {
    let mut song = Song::default();
    song.add_channel(ChannelKind::EffectTrack);
    song.add_channel(ChannelKind::Drums);
    song.channels[2].output_bus = 1;
    let copy = song.clone_channel(1);
    assert_eq!(song.channels[copy].bus_id, 2);
    assert_eq!(
        song.channels[3].output_bus, 1,
        "the drums still use the first"
    );
}

/// A clone's modulators move the clone's own knobs, not its source's; what they reach in another track they still do
/// (owner, 31.12.: they kept the old track's mappings).
#[test]
fn a_cloned_tracks_modulators_move_its_own_knobs() {
    use crate::song::mods::{ModKind, ModSource, ModTarget};
    let mut song = Song::default();
    song.add_channel(ChannelKind::Instrument);
    song.add_channel(ChannelKind::Instrument);
    let (own, other) = (song.channels[1].id, song.channels[2].id);
    let module = song.channels[1].rack.add(23);
    let target = AutomationTarget {
        instance_id: module,
        param: 3,
    };
    let to = |channel| ModTarget {
        channel,
        target,
        depth: 0.4,
    };
    let mut source = ModSource::new(ModKind::Lfo, &[]);
    source.targets = vec![to(own), to(other)];
    source.hears = Some(own);
    let ch = &mut song.channels[1];
    ch.file.mods.push(source);
    ch.file.modulations.push(crate::song::Modulation {
        modulator: 1,
        slot: 0,
        channel: own,
        target,
    });
    ch.rack.modules[0].sidechain = Some(own);
    let before = song.channels[1].clone();
    let copy = song.clone_channel(1);
    let new = song.channels[copy].id;
    assert_ne!(new, own);
    let file = &song.channels[copy].file;
    assert_eq!(file.mods[0].targets, [to(new), to(other)]);
    assert_eq!(file.mods[0].hears, Some(new));
    assert_eq!(file.modulations[0].channel, new);
    assert_eq!(song.channels[copy].rack.modules[0].sidechain, Some(new));
    assert_eq!(song.channels[1], before, "the source keeps its own");
}

#[test]
fn deleting_a_send_routes_its_users_to_the_master_and_the_master_stays() {
    let mut song = Song::default();
    song.add_channel(ChannelKind::EffectTrack);
    song.add_channel(ChannelKind::Drums);
    song.add_channel(ChannelKind::Instrument);
    song.channels[2].output_bus = 1;
    song.channels[3].output_bus = 1;
    song.delete_channel(1);
    assert_eq!(names(&song), ["MASTER", "Drums", "Instrument"]);
    assert!(song.channels.iter().all(|c| c.output_bus == -1));
    song.delete_channel(0);
    song.delete_channel(9);
    assert_eq!(names(&song), ["MASTER", "Drums", "Instrument"]);
}

#[test]
fn new_tracks_go_after_the_last_track_that_is_not_automation() {
    let mut channel = Channel::new("Drums".to_owned(), ChannelKind::Drums, 0.0);
    channel.add_automation_lane(AutomationTarget {
        instance_id: 0,
        param: 1,
    });
    assert_eq!(channel.new_lane_index(), 1);
    assert_eq!(channel.add_lane(LaneKind::Notes), 1);
    assert_eq!(channel.new_lane_index(), 2);
    assert_eq!(channel.add_lane(LaneKind::Drums), 2);
    let kinds: Vec<LaneKind> = channel.lanes.iter().map(|l| l.kind).collect();
    assert_eq!(
        kinds,
        [
            LaneKind::Drums,
            LaneKind::Notes,
            LaneKind::Drums,
            LaneKind::Automation
        ]
    );
}

#[test]
fn new_channel_ids_are_unique_whatever_the_ids_before() {
    // Channels as a reader might leave them: every id 0.
    let mut song = Song::default();
    for _ in 0..3 {
        song.channels
            .push(Channel::new("Drums".to_owned(), ChannelKind::Drums, 0.0));
    }
    song.add_channel(ChannelKind::Drums);
    song.clone_channel(1);
    song.insert_channel(1, ChannelKind::Instrument);
    let mut fresh: Vec<i32> = vec![
        song.channels[1].id,
        song.channels[3].id,
        song.channels[6].id,
    ];
    fresh.sort_unstable();
    assert_eq!(fresh, [1, 2, 3]);
}

// --- Project-file state and new-song defaults ---

#[test]
fn song_file_defaults_are_the_new_song_values() {
    let file = SongFileState::default();
    assert_eq!(file.version, "4.10.19");
    assert_eq!(file.selected_channel, 0);
    assert_eq!(file.last_send_bus, 0);
    assert_eq!(file.playhead_beats, 0.0);
    assert_eq!(file.playlist_view, [0.0, 0.0, 0.01, 0.02]);
    assert_eq!(file.guid, [0; 16]);
    assert!(file.show_sharps);
    assert!(file.play_truncated_notes);
    assert_eq!(file.next_channel_id, 1);
    assert!(file.head_extra.is_empty() && file.time_sig_extra.is_empty());
    assert!(file.unknown_chunks.is_empty());
    let song = Song::default();
    assert_eq!(song.play_loop, None);
    assert_eq!(song, Song::default());
}

#[test]
fn meta_and_keyboard_defaults_are_the_new_song_values() {
    let meta = MetaState::default();
    assert_eq!(meta.created, "?");
    assert_eq!(meta.editing_seconds, 0.0);
    assert_eq!(
        (&*meta.author, &*meta.display_title, &*meta.info_url),
        ("", "", "")
    );
    assert!(!meta.locked);
    assert_eq!(meta.modified, "Never / demo project");
    assert!(meta.extra.is_empty());
    let keyboard = KeyboardState::default();
    assert_eq!(keyboard.chord_json, DEFAULT_CHORD_JSON);
    assert_eq!(
        (
            keyboard.vertical_mode,
            keyboard.set_state,
            keyboard.octave_shift
        ),
        (0, 0, 0)
    );
    assert_eq!(keyboard.chord_set_name, "Major");
    assert_eq!((keyboard.velocity, keyboard.timing), (0.5, 0.0));
    assert!(!keyboard.hold && keyboard.extra.is_empty());
}

#[test]
fn the_default_chord_set_is_eight_chords_in_the_chords_schema() {
    let json: serde_json::Value = serde_json::from_str(DEFAULT_CHORD_JSON).unwrap();
    assert_eq!(json["rootNote"], 0);
    let chords = json["chords"].as_array().unwrap();
    assert_eq!(chords.len(), 8);
    for chord in chords {
        let keys: Vec<&str> = chord
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(keys, ["baseNote", "extensions", "octave", "quality"]);
    }
    // Pretty-printed with a 4-space indent.
    assert!(
        DEFAULT_CHORD_JSON.starts_with("{\n    \"chords\": [\n        {\n            \"baseNote\"")
    );
}

#[test]
fn send_and_channel_file_defaults() {
    let send = SendState::default();
    assert_eq!(
        (
            send.target_channel_id,
            send.enabled,
            send.linear_gain,
            send.enabled_init,
            send.level_init,
            send.level
        ),
        (0, 1.0, 1.0, 1.0, 0.8531, 0.8531)
    );
    assert!(send.extra.is_empty());
    let channel = ChannelFileState::default();
    assert_eq!(channel.view, [0.0; 2]);
    assert!(!channel.input_monitoring && !channel.record_armed);
    assert_eq!(channel.guid, [0; 16]);
    assert_eq!(channel.preset_name, "");
    assert!(channel.sends.is_empty() && channel.cc_links.is_empty());
}

#[test]
fn module_lane_and_clip_file_defaults() {
    let module = ModuleFileState::default();
    assert_eq!((module.head_reserved, module.head_enabled), (0, 1));
    assert_eq!(
        (
            &*module.category,
            &*module.preset_name,
            &*module.preset_path,
            &*module.source_path,
            &*module.provenance
        ),
        ("Default", "Default", "", "", "Default/Default")
    );
    assert_eq!((module.key_low, module.key_high), (0, 127));
    assert_eq!(module.custom_data, None);
    let lane = LaneFileState::default();
    assert_eq!((lane.flag, lane.current_clip_id), (0, 0));
    assert_eq!(lane.custom_label, "");
    let clip = ClipFileState::default();
    assert_eq!(clip.source_len_beats, 0.0);
    assert_eq!(clip.zoom, [0.0, 0.0, 1.0 / 192.0, 1.0 / 96.0]);
    assert!(clip.sample.is_none());
}

#[test]
fn kit_and_slot_file_defaults() {
    let kit = KitFileState::default();
    assert_eq!(kit.last_slot_id, 0);
    assert_eq!(kit.pads, std::array::from_fn(|i| i as u8));
    let slot = SlotFileState::default();
    assert_eq!(slot.id, 0);
    assert!(!slot.reverse);
    assert_eq!((slot.beat_offset, slot.beat_offset_control), (0.0, 0.5));
    assert!(slot.overlapping_voices);
    assert_eq!(slot.custom_pad_name, "");
    assert_eq!(
        (slot.output_bus, slot.midi_key, slot.send_target),
        (-1, 0xFFFF, -1)
    );
    assert_eq!(
        (slot.stretch_mode, slot.stretch_ratio, slot.pitch_semitones),
        (0, 1.0, 0.0)
    );
    assert_eq!(slot.path, None);
    assert_eq!((&*slot.preset_path, &*slot.provenance), ("", ""));
}

#[test]
fn raw_bytes_never_make_two_songs_differ() {
    let clip = ClipFileState {
        raw_events: Raw(Some(vec![1, 2, 3])),
        ..ClipFileState::default()
    };
    assert_eq!(clip, ClipFileState::default());
}

#[test]
fn a_new_channel_sends_to_the_master_and_has_a_guid_of_its_own() {
    let mut song = Song::default();
    song.add_channel(ChannelKind::Drums);
    song.add_channel(ChannelKind::Drums);
    assert_eq!(song.master().file.sends, []);
    for channel in &song.channels[1..] {
        assert_eq!(channel.file.sends, [SendState::default()]);
        assert_ne!(channel.file.guid, [0; 16]);
    }
    assert_ne!(song.channels[1].file.guid, song.channels[2].file.guid);
    // The new song's master and song GUIDs come with the first save: `Song::default()` stays one value.
    assert_eq!(song.master().file.guid, [0; 16]);
    assert_eq!(song.file.next_channel_id, 3);
}

#[test]
fn a_send_on_an_effect_track_targets_the_master_too() {
    let mut song = Song::default();
    song.add_channel(ChannelKind::EffectTrack);
    assert_eq!(song.channels[1].file.sends.len(), 1);
    assert_eq!(song.channels[1].file.sends[0].target_channel_id, 0);
}

#[test]
fn channel_ids_follow_the_song_counter_and_stop_below_4095() {
    let mut song = Song::default();
    song.file.next_channel_id = 9;
    song.add_channel(ChannelKind::Drums);
    assert_eq!(song.channels[1].id, 9);
    assert_eq!(song.file.next_channel_id, 10);
    // The counter never goes back: an id is never reused.
    song.delete_channel(1);
    song.add_channel(ChannelKind::Drums);
    assert_eq!(song.channels[1].id, 10);
    // HEAD@354 must stay below 4096, so the last id is 4094.
    song.file.next_channel_id = 4094;
    assert_eq!(song.insert_channel(1, ChannelKind::Drums), Some(1));
    assert_eq!(song.channels[1].id, 4094);
    let count = song.channels.len();
    assert_eq!(song.insert_channel(1, ChannelKind::Drums), None);
    song.add_channel(ChannelKind::Drums);
    assert_eq!(song.clone_channel(1), 1);
    assert_eq!(song.channels.len(), count);
    assert_eq!(song.file.next_channel_id, 4095);
}

#[test]
fn a_send_takes_the_bus_after_the_song_counter() {
    let mut song = Song::default();
    song.file.last_send_bus = 3;
    song.add_channel(ChannelKind::EffectTrack);
    assert_eq!(song.channels[1].bus_id, 4);
    assert_eq!(song.file.last_send_bus, 4);
    song.clone_channel(1);
    assert_eq!(song.channels[2].bus_id, 5);
    assert_eq!(song.file.last_send_bus, 5);
    // A bus already above the counter (an edited song) still gets a fresh number.
    song.channels[2].bus_id = 9;
    song.add_channel(ChannelKind::EffectTrack);
    assert_eq!(song.channels[3].bus_id, 10);
    assert_eq!(song.file.last_send_bus, 10);
}

#[test]
fn deleting_a_send_moves_the_sends_to_it_to_the_master() {
    let mut song = Song::default();
    song.add_channel(ChannelKind::EffectTrack);
    song.add_channel(ChannelKind::Drums);
    let send_id = song.channels[1].id;
    let drums = &mut song.channels[2];
    drums.output_bus = 1;
    drums.file.sends = vec![
        SendState {
            target_channel_id: send_id,
            level: 0.25,
            ..SendState::default()
        },
        SendState::default(),
    ];
    song.delete_channel(1);
    let drums = &song.channels[1];
    assert_eq!(drums.output_bus, -1);
    // The master already had a send: the one to the deleted channel goes.
    assert_eq!(drums.file.sends, [SendState::default()]);
    // A channel whose only send went to it keeps one, now to the master.
    let mut song = Song::default();
    song.add_channel(ChannelKind::EffectTrack);
    song.add_channel(ChannelKind::Drums);
    song.channels[2].file.sends[0].target_channel_id = song.channels[1].id;
    song.delete_channel(1);
    assert_eq!(song.channels[1].file.sends[0].target_channel_id, 0);
}

#[test]
fn a_new_drum_kit_numbers_its_slots_from_1() {
    let kit = DrumKit::default_kit();
    let ids: Vec<u32> = kit.slots.iter().map(|s| s.file.id).collect();
    assert_eq!(ids, [1, 2, 3, 4, 5, 6, 7, 8]);
    assert_eq!(kit.file.last_slot_id, 8);
    assert_eq!(
        kit.slot_by_id(3).map(|s| s.name.as_str()),
        Some("Synth Clap")
    );
    assert_eq!(kit.slot_by_id(9), None);
}

#[test]
fn an_inserted_slot_gets_the_next_id_even_when_cloned() {
    let mut kit = DrumKit::default_kit();
    let copy = kit.slots[0].clone();
    assert_eq!(kit.insert_slot(1, copy), 9);
    assert_eq!(kit.slots[1].file.id, 9);
    assert_eq!(kit.slots[1].name, kit.slots[0].name);
    assert_eq!(kit.file.last_slot_id, 9);
    // Past the end: appended.
    assert_eq!(kit.insert_slot(99, SamplerSlot::default()), 10);
    assert_eq!(kit.slots.last().unwrap().file.id, 10);
    let mut ids: Vec<u32> = kit.slots.iter().map(|s| s.file.id).collect();
    ids.dedup();
    assert_eq!(ids.len(), kit.slots.len());
}

#[test]
fn a_negative_instance_targets_the_drum_slot_with_that_id() {
    let mut song = Song::default();
    song.add_channel(ChannelKind::Drums);
    let drums = &mut song.channels[1];
    let slot = AutomationTarget {
        instance_id: -3,
        param: 1,
    };
    assert_eq!(drums.param(slot), Some(0.5));
    *drums.param_mut(slot).unwrap() = 0.25;
    assert_eq!(drums.drum_kit.as_ref().unwrap().slots[2].params[1], 0.25);
    for missing in [(-9, 1), (-3, 11), (-3, -1), (i32::MIN, 0)] {
        let target = AutomationTarget {
            instance_id: missing.0,
            param: missing.1,
        };
        assert_eq!(drums.param(target), None);
        assert!(drums.param_mut(target).is_none());
    }
    assert_eq!(song.master().param(slot), None);
}

#[test]
fn a_slot_plays_its_stored_midi_note() {
    let mut slot = SamplerSlot::default();
    assert_eq!(slot.midi_note(), None);
    slot.file.midi_key = 36;
    assert_eq!(slot.midi_note(), Some(36));
    slot.file.midi_key = 128;
    assert_eq!(slot.midi_note(), None);
    let mut kit = DrumKit::default_kit();
    kit.slots[2].file.midi_key = 40;
    assert_eq!(kit.pad_note(2), Some(40));
    assert_eq!(kit.pad_note(3), Some(51));
}

#[test]
fn automation_lanes_are_kept_in_file_order() {
    let mut channel = Channel::new("Synth".to_owned(), ChannelKind::Instrument, 0.0);
    channel.rack.add(9);
    channel.rack.add(9);
    let lane = |instance_id, param| AutomationTarget { instance_id, param };
    for (instance, param) in [
        (3, 1),
        (2, AutomationTarget::MIX),
        (2, 4),
        (0, 1),
        (2, AutomationTarget::POST_GAIN),
        (2, AutomationTarget::WET_PAN),
    ] {
        channel.add_automation_lane(lane(instance, param));
    }
    let targets: Vec<_> = channel.lanes.iter().filter_map(|l| l.target).collect();
    // (inst & 0xFF) · 65536 + (file param & 0xFFFF), with the file codes Post Gain −3, Mix −2, Wet Pan 0x7FC2.
    assert_eq!(
        targets,
        [
            lane(0, 1),
            lane(2, 4),
            lane(2, AutomationTarget::WET_PAN),
            lane(2, AutomationTarget::POST_GAIN),
            lane(2, AutomationTarget::MIX),
            lane(3, 1),
        ]
    );
    assert_eq!(channel.lanes[0].kind, LaneKind::Notes);
}

#[test]
fn the_file_codes_of_common_params_round_trip() {
    for (model, file) in [
        (-1, -3),
        (-2, -2),
        (-3, 0x7FC2),
        (-4, -1),
        (-7, -4),
        (0, 0),
        (5, 5),
    ] {
        assert_eq!(AutomationTarget::file_param(2, model), file);
        assert_eq!(AutomationTarget::model_param(2, file), model);
    }
    assert_eq!(AutomationTarget::model_param(2, 0x7FC0), -1);
    assert_eq!(AutomationTarget::model_param(2, 0x7FC1), -2);
    // Channel and drum-slot params are not mapped.
    for instance in [0, -3] {
        assert_eq!(AutomationTarget::file_param(instance, -2), -2);
        assert_eq!(AutomationTarget::model_param(instance, -3), -3);
    }
}

#[test]
fn a_clip_without_a_visible_length_shows_its_source_then_its_loop() {
    let mut clip = clip(0, 0.0, 4.0, 0.0);
    assert_eq!(clip.visible_ticks(), 512.0);
    clip.file.source_len_beats = 2.5;
    assert_eq!(clip.visible_ticks(), 320.0);
    clip.visible_len_beats = 1.0;
    assert_eq!(clip.visible_ticks(), 128.0);
}

#[test]
fn a_new_lane_zooms_its_clips_by_kind() {
    let mut drums = Lane::new(LaneKind::Drums);
    assert_eq!(
        drums.add_clip(0, 4.0).file.zoom,
        ClipFileState::default().zoom
    );
    let mut audio = Lane::new(LaneKind::Audio);
    assert_eq!(
        audio.add_clip(0, 4.0).file.zoom,
        [0.0, 127.0, 1.0 / 96.0, 2.0]
    );
}

#[test]
fn a_save_stamp_dates_the_song_and_gives_missing_guids() {
    let mut song = Song::default();
    song.add_channel(ChannelKind::Drums);
    song.file.version = "4.7.14".into();
    song.stamp_save("2026-10-11 09:08:07");
    assert_eq!(song.file.meta.created, "2026-10-11 09-08-07");
    assert_eq!(song.file.meta.modified, "2026-10-11 09:08:07");
    assert_eq!(song.file.version, "4.10.19");
    let guids = [
        song.file.guid,
        song.channels[0].file.guid,
        song.channels[1].file.guid,
    ];
    assert!(guids.iter().all(|g| *g != [0; 16]));
    assert!(guids[0] != guids[1] && guids[1] != guids[2] && guids[0] != guids[2]);
    // A second save keeps the creation date and every GUID.
    song.stamp_save("2026-10-12 10:00:00");
    assert_eq!(song.file.meta.created, "2026-10-11 09-08-07");
    assert_eq!(song.file.meta.modified, "2026-10-12 10:00:00");
    assert_eq!(song.file.guid, guids[0]);
    assert_eq!(song.channels[1].file.guid, guids[2]);
}

#[test]
fn what_is_not_an_edit_is_kept_from_the_current_song() {
    let mut old = Song::default();
    old.add_channel(ChannelKind::Drums);
    old.add_channel(ChannelKind::Drums);
    let mut current = old.clone();
    current.delete_channel(1);
    current.tempo_bpm = 99.0;
    current.title = "Saved".into();
    current.play_loop = Some((0, 512));
    current.file.playhead_beats = 3.0;
    current.file.selected_channel = 1;
    current.file.playlist_view = [1.0; 4];
    current.file.meta.editing_seconds = 60.0;
    // The lock (META@776) is set by a confirmation, never an edit: no undo takes it back.
    current.file.meta.locked = true;
    // The PROJECT texts: META@520 display title, author, link.
    current.file.meta.display_title = "Shown".into();
    current.channels[1].file.view = [2.0, 3.0];
    current.stamp_save("2026-10-11 09:08:07");
    let mut restored = old.clone();
    restored.keep_unedited(&current);
    // The edits are the restored song's ...
    assert_eq!(restored.tempo_bpm, old.tempo_bpm);
    assert_eq!(restored.channels.len(), 3);
    // ... the rest is the current one's, per channel by id.
    assert_eq!(restored.title, "Saved");
    assert_eq!(restored.play_loop, Some((0, 512)));
    assert_eq!(restored.file.meta, current.file.meta);
    assert_eq!(
        (
            restored.file.version.as_str(),
            restored.file.guid,
            restored.file.playhead_beats
        ),
        (current.file.version.as_str(), current.file.guid, 3.0)
    );
    assert_eq!(
        (restored.file.selected_channel, restored.file.playlist_view),
        (1, [1.0; 4])
    );
    assert_eq!(
        restored.channels[0].file.guid,
        current.channels[0].file.guid
    );
    assert_eq!(
        restored.channels[1].file.guid, old.channels[1].file.guid,
        "gone from the current song"
    );
    assert_eq!(restored.channels[2].file.view, [2.0, 3.0]);
}

#[test]
fn deleting_a_channel_drops_the_send_automation_aimed_at_it() {
    let mut song = Song::default();
    song.add_channel(ChannelKind::EffectTrack);
    song.add_channel(ChannelKind::Drums);
    let id = song.channels[1].id;
    let drums = &mut song.channels[2];
    for param in [0x1000 + id, 0x2000 + id, 0x1000 + id + 1, 1] {
        drums.add_automation_lane(AutomationTarget {
            instance_id: 0,
            param,
        });
    }
    song.delete_channel(1);
    let params: Vec<i32> = (song.channels[1].lanes.iter())
        .filter_map(|l| l.target.map(|t| t.param))
        .collect();
    assert_eq!(params, [1, 0x1000 + id + 1]);
}

#[test]
fn the_master_is_never_moved_or_cloned() {
    let mut song = Song::default();
    song.add_channel(ChannelKind::Drums);
    assert_eq!(song.insert_channel(0, ChannelKind::Drums), Some(1));
    assert_eq!(song.master().kind, ChannelKind::Master);
    let count = song.channels.len();
    assert_eq!(song.clone_channel(0), 0);
    assert_eq!(song.channels.len(), count);
}

#[test]
fn channel_and_common_param_names_come_from_the_registry() {
    assert_eq!(ChannelParams::name(4).as_deref(), Some("Pitch Bend"));
    assert_eq!(ChannelParams::name(6), None);
    assert_eq!(CommonParams::default().0, [0.5, 1.0, 0.5]);
}

#[test]
fn channel_params_7_to_133_are_midi_ccs_and_sends_name_their_target() {
    // 0-5 are RPRM, 6 has no name, 7-133 are MIDI CC 0-126 (no CC 127), by name where MIDI 1.0 defines one.
    let name = ChannelParams::name;
    let names = [
        (0, "Level"),
        (5, "Aftertouch"),
        (7, "CC 0 Bank Select"),
        (8, "CC 1 Modulation"),
        (10, "CC 3"),
    ];
    for (i, want) in names
        .into_iter()
        .chain([(71, "CC 64 Sustain"), (133, "CC 126 Mono On")])
    {
        assert_eq!(name(i).as_deref(), Some(want), "{i}");
    }
    for i in [6, 134, 0x1000, 0x2000] {
        assert_eq!(name(i), None, "{i}");
    }
    // The lane's auto name is the param's name.
    let channel = Channel::master();
    let label = |param| {
        channel.automation_label(AutomationTarget {
            instance_id: 0,
            param,
        })
    };
    assert_eq!(label(71).as_deref(), Some("CC 64 Sustain"));
    assert_eq!(label(134), None);
    // The send labels "Enable Send (to <name>)" and "Send Level (to <name>)", with the target's id below 4096 in the
    // low bits.
    let send = |i| ChannelParams::send_name(i, "Effect 3");
    assert_eq!(send(0x1003).as_deref(), Some("Enable Send (to Effect 3)"));
    assert_eq!(send(0x2003).as_deref(), Some("Send Level (to Effect 3)"));
    assert_eq!(send(0x1FFF).as_deref(), Some("Enable Send (to Effect 3)"));
    // Each range's first and last index, and the neighbours just outside them.
    assert_eq!(send(0x1000).as_deref(), Some("Enable Send (to Effect 3)"));
    assert_eq!(send(0x2000).as_deref(), Some("Send Level (to Effect 3)"));
    assert_eq!(send(0x2FFF).as_deref(), Some("Send Level (to Effect 3)"));
    for i in [0, 71, 0xFFF, 0x3000] {
        assert_eq!(send(i), None, "{i}");
    }
}

#[test]
fn a_channel_that_differs_only_in_guid_or_view_is_the_same_edit() {
    let mut song = Song::default();
    song.add_channel(ChannelKind::Drums);
    let a = song.channels[1].clone();
    let mut b = a.clone();
    b.file.guid = [9; 16];
    b.file.view = [1.0, 2.0];
    assert!(a.same_edit(&b) && b.same_edit(&a));
    b.hue = 0.1;
    assert!(!a.same_edit(&b));
    let mut c = a.clone();
    c.id = 7;
    c.file.guid = [9; 16];
    assert!(!a.same_edit(&c));
}

#[test]
fn deleting_a_send_routes_its_users_by_their_next_send() {
    // An instrument sends to A, then B; with A gone it outputs to B, as a save and load would give (RHED[12] is the
    // bus of the first send to a send channel).
    let mut song = Song::default();
    song.add_channel(ChannelKind::EffectTrack);
    song.add_channel(ChannelKind::EffectTrack);
    song.add_channel(ChannelKind::Drums);
    let (a, b) = (song.channels[1].id, song.channels[2].id);
    let drums = &mut song.channels[3];
    drums.output_bus = 1;
    drums.file.sends = [a, b]
        .map(|target_channel_id| SendState {
            target_channel_id,
            ..SendState::default()
        })
        .to_vec();
    song.delete_channel(1);
    assert_eq!(song.channels[2].output_bus, 2);
    assert_eq!(
        song.channels[2].file.sends.len(),
        2,
        "the one to A now goes to the master"
    );
    assert_eq!(
        output_bus(&song.channels[2].file.sends, &song.send_buses()),
        2
    );
    let saved = crate::flm::read(&crate::flm::write(&song).unwrap()).unwrap();
    assert_eq!(saved, song);
}

#[test]
fn a_preset_loads_into_a_module_which_keeps_its_id_and_placement_and_default_resets_it() {
    let mut module = ModuleInstance::new(6, 7);
    module.minimized = true;
    (module.file.key_low, module.file.key_high) = (10, 90);
    module.file.add1_extra = vec![9];
    let mut preset = ModuleInstance::new(6, 0);
    preset.params[1] = 0.9;
    preset.common.0[1] = 0.3;
    preset.file.custom_data = Some(vec![1, 2]);
    preset.file.category = "Old".into();
    module.load_preset(preset.clone());
    let placed = |file: ModuleFileState| ModuleFileState {
        key_low: 10,
        key_high: 90,
        add1_extra: vec![9],
        ..file
    };
    let loaded = ModuleInstance {
        instance_id: 7,
        minimized: true,
        file: placed(preset.file.clone()),
        ..preset
    };
    assert_eq!(module, loaded);

    // Its DESC and PRST name the file it came from, from the user folder.
    let user = std::path::Path::new("/home/u/studio");
    module.name_preset(&user.join("My Presets/Distortion/Crunch.flmpst"), user);
    let f = &module.file;
    assert_eq!(
        [
            &f.category,
            &f.preset_name,
            &f.preset_path,
            &f.source_path,
            &f.provenance
        ],
        [
            "My Presets/Distortion",
            "Crunch",
            "My Presets/Distortion/Crunch.flmpst",
            "/home/u/studio/My Presets/Distortion/Crunch.flmpst",
            "My Presets/Distortion/Crunch"
        ]
    );

    // `Default`: the registry defaults, no CSTM, named Default, still in its place.
    module.load_default();
    let default = ModuleInstance {
        minimized: true,
        file: placed(ModuleFileState::default()),
        ..ModuleInstance::new(6, 7)
    };
    assert_eq!(module, default);
}

#[test]
fn a_new_drum_channels_first_lane_is_a_step_lane() {
    // A new drum channel's first lane has flag 0.
    let mut song = Song::default();
    song.add_channel(ChannelKind::Drums);
    let lane = &song.channels[1].lanes[0];
    assert_eq!((lane.kind, lane.grid), (LaneKind::Drums, DrumGrid::Steps));
    assert_eq!(Lane::new(LaneKind::Drums).grid, DrumGrid::Steps);
    assert_eq!((DrumGrid::Steps as u8, DrumGrid::Notes as u8), (0, 1));
}

#[test]
fn a_loop_shorter_than_a_tick_is_no_loop() {
    // A file may hold any loop length; one under a tick would repeat millions of times on a screen (or in Unlink
    // loop). Like a loop of 0, nothing plays, as the audio bridge refuses the clip.
    for looped in [1e-6, 1e-9, 0.5 / f64::from(PPQ)] {
        let c = clip(0, 4.0, looped, 0.0);
        assert_eq!(c.loop_ticks(), None, "{looped}");
        assert_eq!(c.song_tick(0), None, "{looped}");
        assert_eq!(c.events_in_song_range(0, 512).count(), 0, "{looped}");
    }
    // One tick is a loop.
    let c = clip(0, 4.0 / f64::from(PPQ), 1.0 / f64::from(PPQ), 0.0);
    assert_eq!(c.loop_ticks(), Some(1.0));
    assert_eq!(c.events_in_song_range(0, 512).count(), 4);
}

#[test]
fn deleting_a_channel_keeps_the_files_selection_and_pad_sends_in_range() {
    // HEAD @0 indexes the channels, and a slot's LINk @10 names a channel by id.
    let mut song = Song::default();
    song.add_channel(ChannelKind::EffectTrack);
    song.add_channel(ChannelKind::Drums);
    let send_id = song.channels[1].id;
    song.file.selected_channel = 2;
    let kit = song.channels[2].drum_kit.as_mut().unwrap();
    kit.slots[0].file.send_target = send_id;
    kit.slots[1].file.send_target = 0;
    song.delete_channel(1);
    assert_eq!(song.file.selected_channel, 1);
    let kit = song.channels[1].drum_kit.as_ref().unwrap();
    assert_eq!(kit.slots[0].file.send_target, -1);
    assert_eq!(kit.slots[1].file.send_target, 0);
}

#[test]
fn fit_loop_takes_the_smallest_power_of_two_bars_and_shrinks() {
    let point = |pos| Event::Automation {
        pos,
        value: 0.5,
        control: true,
    };
    let note = |pos, len_beats| Event::Note {
        pos,
        len_beats,
        key: 60,
        velocity: Event::DEFAULT_VELOCITY,
        pan: Event::DEFAULT_PAN,
        slide: false,
    };
    let fit = |events: Vec<Event>, b, loop_beats| {
        let mut c = Lane::new(LaneKind::Automation)
            .add_clip(0, loop_beats)
            .clone();
        c.events = events;
        c.fit_loop(b);
        c.loop_len_beats
    };
    // Empty: one bar, however long the loop was.
    assert_eq!(fit(vec![], 4, 16.0), 4.0);
    assert_eq!(fit(vec![], 3, 1.0), 3.0);
    assert_eq!(fit(vec![], 0, 1.0), 1.0);
    // A point has no length (b·2^k ≥ the last point): 512 fits 4 beats, 513 needs 8, 1025 needs 16 (not 12).
    assert_eq!(fit(vec![point(511)], 4, 64.0), 4.0);
    assert_eq!(fit(vec![point(512)], 4, 4.0), 4.0);
    assert_eq!(fit(vec![point(513)], 4, 4.0), 8.0);
    assert_eq!(fit(vec![point(1024)], 4, 4.0), 8.0);
    assert_eq!(fit(vec![point(1025)], 4, 4.0), 16.0);
    // b = 3: 3, 6, 12.
    assert_eq!(fit(vec![point(384)], 3, 3.0), 3.0);
    assert_eq!(fit(vec![point(385)], 3, 3.0), 6.0);
    assert_eq!(fit(vec![point(800)], 3, 48.0), 12.0);
    // A note counts to its end.
    assert_eq!(fit(vec![note(0, 4.0)], 4, 1.0), 4.0);
    assert_eq!(fit(vec![note(0, 7.0)], 4, 1.0), 8.0);
    assert_eq!(fit(vec![note(0, 7.0)], 3, 1.0), 12.0);
    // The refit never writes the visible length: a set one stays, even when it equals the loop; a length of 0 stays 0
    // and follows the loop through `visible_ticks`.
    let mut c = Lane::new(LaneKind::Automation).add_clip(0, 8.0).clone();
    c.visible_len_beats = 8.0;
    c.fit_loop(4);
    assert_eq!((c.loop_len_beats, c.visible_len_beats), (4.0, 8.0));
    c.visible_len_beats = 12.0;
    c.fit_loop(4);
    assert_eq!((c.loop_len_beats, c.visible_len_beats), (4.0, 12.0));
    c.visible_len_beats = 0.0;
    c.events = vec![point(600)];
    c.fit_loop(4);
    assert_eq!((c.loop_len_beats, c.visible_len_beats), (8.0, 0.0));
}

#[test]
fn a_clip_with_a_set_visible_length_keeps_it_when_the_loop_changes_and_a_new_one_follows_the_loop()
{
    // The length is the visible length (CLHd@0) if it is > 0, else the loop.
    // A new clip has 0, so its length grows and shrinks with the loop; once the clip has been resized, its length
    // stays fixed and the content loops inside it. A resize to exactly the loop length is still a set length.
    let note = |pos| Event::Note {
        pos,
        len_beats: 0.25,
        key: 60,
        velocity: Event::DEFAULT_VELOCITY,
        pan: Event::DEFAULT_PAN,
        slide: false,
    };
    let beats = |c: &Clip| c.visible_ticks() / f64::from(PPQ);
    let plays =
        |c: &Clip, end| -> Vec<u64> { c.events_in_song_range(0, end).map(|(t, _)| t).collect() };

    // New: 0 = the loop, two bars after a note at beat 5, one again once it goes.
    let mut new = Lane::new(LaneKind::Notes).add_clip(0, 4.0).clone();
    assert_eq!((new.visible_len_beats, beats(&new)), (0.0, 4.0));
    new.events = vec![note(5 * 128)];
    new.fit_loop(4);
    assert_eq!(
        (new.loop_len_beats, new.visible_len_beats, beats(&new)),
        (8.0, 0.0, 8.0)
    );
    assert_eq!(plays(&new, 4096), [640]);
    new.events.clear();
    new.fit_loop(4);
    assert_eq!(
        (new.loop_len_beats, new.visible_len_beats, beats(&new)),
        (4.0, 0.0, 4.0)
    );

    // Resized to the loop length: the loop grows past it, the length stays and the note beyond it is not heard.
    let mut sized = Lane::new(LaneKind::Notes).add_clip(0, 4.0).clone();
    sized.visible_len_beats = 4.0;
    sized.events = vec![note(5 * 128)];
    sized.fit_loop(4);
    assert_eq!(
        (sized.loop_len_beats, sized.visible_len_beats, beats(&sized)),
        (8.0, 4.0, 4.0)
    );
    assert_eq!(plays(&sized, 4096), Vec::<u64>::new());
    // Two bars shown of an 8-beat loop, then the loop shrinks to 4: the length stays 8 and the content repeats.
    let mut sized = Lane::new(LaneKind::Notes).add_clip(0, 8.0).clone();
    sized.visible_len_beats = 8.0;
    sized.events = vec![note(0)];
    sized.fit_loop(4);
    assert_eq!(
        (sized.loop_len_beats, sized.visible_len_beats, beats(&sized)),
        (4.0, 8.0, 8.0)
    );
    assert_eq!(plays(&sized, 4096), [0, 512]);

    // An audio clip of 0 shows its source length (CLHd@0 → @28), whatever the loop does.
    let mut audio = Lane::new(LaneKind::Audio).add_clip(0, 4.0).clone();
    audio.file.source_len_beats = 5.0;
    audio.fit_loop(4);
    assert_eq!(
        (audio.loop_len_beats, audio.visible_len_beats, beats(&audio)),
        (8.0, 0.0, 5.0)
    );
}

#[test]
fn an_audio_clips_loop_also_holds_its_source_in_4_2_m_beats() {
    // CLHd@8: L = max(b·2^k ≥ the last envelope point, 4·2^m ≥ trunc(4·S)/4), ≥ 4 and b.
    let envelope = |pos| Event::Envelope {
        pos,
        env_param: 0,
        value: 0.5,
        control: true,
    };
    let fit = |source: f64, events: Vec<Event>, b| {
        let mut c = Lane::new(LaneKind::Audio).add_clip(0, 1.0).clone();
        c.file.source_len_beats = source;
        c.events = events;
        c.fit_loop(b);
        c.loop_len_beats
    };
    // A 16-beat source and no points keeps 16.
    assert_eq!(fit(16.0, vec![], 4), 16.0);
    // trunc(4·5.3)/4 = 5.25 → 8; trunc(4·4.2)/4 = 4.0 → 4 (whole quarter beats).
    assert_eq!(fit(5.3, vec![], 4), 8.0);
    assert_eq!(fit(4.2, vec![], 4), 4.0);
    // The envelope side wins when it is longer: 9 beats → 16. A last point on 8 beats keeps 8; a tick past needs 16.
    assert_eq!(fit(5.0, vec![envelope(9 * 128)], 4), 16.0);
    assert_eq!(fit(5.0, vec![envelope(8 * 128)], 4), 8.0);
    assert_eq!(fit(5.0, vec![envelope(8 * 128 + 1)], 4), 16.0);
    // Never below 4 or b: a 1-beat source at b = 3 is 4, at b = 6 is 6.
    assert_eq!(fit(1.0, vec![], 3), 4.0);
    assert_eq!(fit(1.0, vec![], 6), 6.0);
    // The source side counts in 4·2^m, not b·2^k: 5 beats at b = 3 is 8, not 6.
    assert_eq!(fit(5.0, vec![], 3), 8.0);
}

#[test]
fn deleting_a_channel_before_the_selected_one_keeps_it_selected() {
    // [M, A, B, C] with B selected; A goes, and HEAD @0 follows B to index 2.
    let mut song = Song::default();
    for _ in 0..3 {
        song.add_channel(ChannelKind::Instrument);
    }
    let b = song.channels[2].id;
    song.file.selected_channel = 2;
    song.delete_channel(1);
    assert_eq!(song.file.selected_channel, 1);
    assert_eq!(song.channels[1].id, b);
    // The selected one itself: the next takes its index, or the last when it was the last.
    song.delete_channel(1);
    assert_eq!(song.file.selected_channel, 1);
    song.delete_channel(1);
    assert_eq!(song.file.selected_channel, 0);
}

#[test]
fn plays_to_draw_bounds_the_plays_a_pixel_not_the_passes() {
    // A 4-tick loop of 100 000 notes over a million beats: a pass a pixel, but 100 000 plays in each.
    let mut c = clip(0, 1e6, 4.0 / f64::from(PPQ), 0.0);
    c.events = (0..100_000)
        .map(|i| Event::Automation {
            pos: i % 4,
            value: 0.5,
            control: true,
        })
        .collect();
    assert_eq!(c.plays_to_draw(0, 64, 4.0).count(), 0);
    // At most 128 rows' worth a pixel: 128 events in a pass of a pixel draw, 129 do not.
    c.events.truncate(128);
    assert_eq!(c.plays_to_draw(0, 64, 4.0).count(), 128 * 16);
    c.events.clear();
    c.events.extend((0..129).map(|i| Event::Automation {
        pos: i % 4,
        value: 0.5,
        control: true,
    }));
    assert_eq!(c.plays_to_draw(0, 64, 4.0).count(), 0);
    assert_eq!(c.plays_to_draw(0, 64, 3.9).count(), 129 * 16);
}

#[test]
fn drum_slot_automation_labels_read_param_colon_pad_name() {
    // The pad name is the row header's first line: the custom pad name, else the sample's folder.
    let mut song = Song::default();
    song.add_channel(ChannelKind::Drums);
    let channel = song.channel_mut(1).unwrap();
    let id = channel.drum_kit.as_ref().unwrap().slots[1].file.id;
    let speed = AutomationTarget {
        instance_id: -(id as i32),
        param: 2,
    };
    assert_eq!(
        channel.automation_label(speed).as_deref(),
        Some("Speed : Snare")
    );
    let slot = &mut channel.drum_kit.as_mut().unwrap().slots[1];
    slot.file.custom_pad_name = "Rim".into();
    assert_eq!(channel.add_automation_lane(speed).label, "Speed : Rim");
    // A param past the slot's, a slot the kit lacks.
    let past = AutomationTarget { param: 11, ..speed };
    assert_eq!(channel.automation_label(past), None);
    let gone = AutomationTarget {
        instance_id: -99,
        ..speed
    };
    assert_eq!(channel.automation_label(gone), None);
}

#[test]
fn a_slots_display_name_is_its_custom_pad_name_else_its_folder() {
    let mut slot = SamplerSlot {
        name: "Big Kick".into(),
        folder: "Drum Samples/Kick".into(),
        ..SamplerSlot::default()
    };
    assert_eq!(slot.display_name(), "Kick");
    slot.file.custom_pad_name = "Mine".into();
    assert_eq!(slot.display_name(), "Mine");
}

#[test]
fn a_drum_slot_lane_without_a_pad_name_reads_the_sample_name_else_the_param_alone() {
    let mut song = Song::default();
    song.add_channel(ChannelKind::Drums);
    let channel = song.channel_mut(1).unwrap();
    let slot = &mut channel.drum_kit.as_mut().unwrap().slots[1];
    slot.folder.clear();
    let speed = AutomationTarget {
        instance_id: -(slot.file.id as i32),
        param: 2,
    };
    assert_eq!(
        channel.automation_label(speed).as_deref(),
        Some("Speed : Synth Snare")
    );
    channel.drum_kit.as_mut().unwrap().slots[1].name.clear();
    assert_eq!(channel.automation_label(speed).as_deref(), Some("Speed"));
}

/// A song: master, `Effect 1` (a send), and a Drums channel (id 2) sending to the master and to it at 0.4.
fn send_song() -> Song {
    let mut song = Song::default();
    song.add_channel(ChannelKind::EffectTrack);
    song.add_channel(ChannelKind::Drums);
    song.channels[2].file.sends.push(SendState {
        target_channel_id: 1,
        level: 0.4,
        ..SendState::default()
    });
    song
}

#[test]
fn send_params_are_the_channels_sends() {
    // 0x1000 + id is Enable Send, 0x2000 + id Send Level, of the send to channel id.
    let mut song = send_song();
    let ch = &mut song.channels[2];
    let target = |param| AutomationTarget {
        instance_id: 0,
        param,
    };
    assert_eq!(ch.param(target(0x2001)), Some(0.4));
    assert_eq!(ch.param(target(0x1000)), Some(1.0));
    // No send to channel 5: no param.
    assert_eq!(ch.param(target(0x1005)), None);
    *ch.param_mut(target(0x1001)).unwrap() = 0.0;
    assert_eq!(ch.file.sends[1].enabled, 0.0);
}

#[test]
fn send_lanes_are_named_after_their_target_channel() {
    let mut song = send_song();
    let target = |param| AutomationTarget {
        instance_id: 0,
        param,
    };
    let label = |song: &Song, param| song.automation_label(2, target(param));
    assert_eq!(
        label(&song, 0x2001).as_deref(),
        Some("Send Level (to Effect 1)")
    );
    assert_eq!(
        label(&song, 0x1000).as_deref(),
        Some("Enable Send (to MASTER)")
    );
    // Other params read as the channel names them; a send to no channel has no name.
    assert_eq!(label(&song, 0).as_deref(), Some("Level"));
    assert_eq!(label(&song, 0x2009), None);
    song.channels[1].name = "Verb".into();
    assert_eq!(
        label(&song, 0x2001).as_deref(),
        Some("Send Level (to Verb)")
    );
}

#[test]
fn a_point_on_the_loop_end_plays_just_before_the_next_passs_content_0() {
    // fit_loop keeps a point on the loop end; it plays with the next pass's content 0, before it, so the lower
    // position lands last at the tie (as `honeydew_audio::automation` dispatches one), at any offset, in time order.
    let point = |pos, value| Event::Automation {
        pos,
        value,
        control: true,
    };
    for (offset, want) in [
        (
            0.0,
            [(0, 0.9), (0, 0.2), (128, 0.5), (256, 0.9), (256, 0.2)],
        ),
        (
            1.0,
            [(0, 0.5), (128, 0.9), (128, 0.2), (256, 0.5), (384, 0.9)],
        ),
    ] {
        let mut c = Lane::new(LaneKind::Automation).add_clip(0, 2.0).clone();
        (c.visible_len_beats, c.offset_beats) = (4.0, offset);
        c.events = vec![point(0, 0.2), point(128, 0.5), point(256, 0.9)];
        let plays: Vec<(u64, f32)> = (c.events_in_song_range(0, 512))
            .map(|(tick, e)| match *e {
                Event::Automation { value, .. } => (tick, value),
                _ => unreachable!(),
            })
            .take(5)
            .collect();
        assert_eq!(plays, want, "offset {offset}");
    }
}

#[test]
fn a_new_playlist_order_moves_the_channels_and_the_masters_place_and_a_save_keeps_both() {
    // Master, a send, a Drums channel with a second track, a MiniSynth: ids 0..=3.
    let mut song = Song::default();
    song.add_channel(ChannelKind::EffectTrack);
    song.add_channel(ChannelKind::Drums);
    song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
    song.channels[2].add_lane(LaneKind::Notes);
    song.file.selected_channel = 2;
    assert_eq!(song.playlist(), [0, 1, 2, 3]);
    // The send to the bottom; the file's selected channel (an index) stays on its channel.
    assert!(song.set_playlist(&[0, 2, 3, 1]));
    assert_eq!(ids(&song), [0, 2, 3, 1]);
    assert_eq!(song.playlist(), [0, 1, 2, 3]);
    assert_eq!(song.file.selected_channel, 1);
    // The master moves too, and stays channel 0: below the MiniSynth.
    assert!(song.set_playlist(&[1, 2, 0, 3]));
    assert_eq!(ids(&song), [0, 2, 3, 1]);
    assert_eq!(song.master_below, Some(3));
    assert_eq!(song.playlist(), [1, 2, 0, 3]);
    // No order, or the same one, changes nothing.
    for order in [&[1, 2, 0, 3][..], &[0, 1, 2], &[0, 1, 2, 2], &[0, 1, 2, 4]] {
        assert!(!song.set_playlist(order), "{order:?}");
    }
    // The rows a save writes (@1028) bring both back; the racks stay in kind order.
    let saved = crate::flm::read(&crate::flm::write(&song).unwrap()).unwrap();
    assert_eq!(ids(&saved), [0, 2, 3, 1]);
    assert_eq!(saved.master_below, Some(3));
    assert_eq!(saved.channels[1].lanes.len(), 2);
    // A clone of the channel above the master goes between them; a delete of it leaves the master below the next one
    // up, and of the top one, first.
    let copy = song.clone_channel(2);
    assert_eq!(song.master_below, Some(song.channels[copy].id));
    assert_eq!(song.playlist(), [1, 2, 3, 0, 4]);
    song.delete_channel(3);
    assert_eq!(song.playlist(), [1, 2, 0, 3]);
    song.delete_channel(2);
    song.delete_channel(1);
    assert_eq!((song.playlist(), song.master_below), (vec![0, 1], None));
}

#[test]
fn a_scale_change_reloads_an_untouched_default_chord_set_and_leaves_a_loaded_one() {
    use crate::song::chords::ChordSet;
    let mut song = Song::default();
    // Minor Natural (id 10): the Minor default, in C, root 0.
    song.set_key_scale(10);
    let k = &song.file.keyboard;
    assert_eq!(song.key_scale, 10);
    assert_eq!(
        k.chord_json,
        ChordSet::default_set(true).transposed(0).to_json()
    );
    assert_eq!(
        (k.chord_set_name.as_str(), k.set_state),
        ("Minor", SET_DEFAULT)
    );
    // Back to a major scale: the built-in set itself.
    song.set_key_scale(1);
    assert_eq!(song.file.keyboard.chord_json, DEFAULT_CHORD_JSON);
    assert_eq!(song.file.keyboard.chord_set_name, "Major");
    // A loaded set stays.
    song.file.keyboard.set_state = SET_LOADED;
    song.file.keyboard.chord_set_name = "Mine".into();
    song.set_key_scale(10);
    let k = &song.file.keyboard;
    assert_eq!(
        (k.chord_json.as_str(), k.chord_set_name.as_str()),
        (DEFAULT_CHORD_JSON, "Mine")
    );
    assert_eq!(song.key_scale, 10);
}

#[test]
fn a_clip_saved_without_a_loop_length_loads_with_one_that_holds_its_notes() {
    // A MIDI import may save clips it never updated: no visible and no loop length.
    let mut song = Song::default();
    song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
    let clip = song.channels[1].lanes[0].add_clip(0, 0.0);
    clip.events.push(Event::Note {
        pos: 9 * PPQ,
        len_beats: 1.0,
        key: 60,
        velocity: 100,
        pan: 127,
        slide: false,
    });
    let saved = crate::flm::read(&crate::flm::write(&song).unwrap()).unwrap();
    // The generic clip-update rule: 4 beats doubled until the note's end (beat 10) is inside.
    assert_eq!(saved.channels[1].lanes[0].clips[0].loop_len_beats, 16.0);
}

#[test]
fn a_range_of_plays_is_what_walking_every_event_of_every_pass_finds() {
    // The plays in a range come from the passes' sorted positions near it: the same plays, in the same order, as a
    // walk over every event of every pass, whatever the offset, loop, visible length and positions past the loop.
    let mut state = 99_u64;
    let mut next = |n: u64| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state % n
    };
    for _ in 0..200 {
        let looped = (1 + next(16)) as f64 / 2.0;
        let mut c = clip(
            next(512) as u32,
            next(80) as f64 / 3.0,
            looped,
            next(40) as f64 / 7.0,
        );
        let past = next(4) == 0;
        let span = (looped * f64::from(PPQ)) as u64 * if past { 2 } else { 1 };
        let mut positions: Vec<u32> = (0..next(40)).map(|_| next(span + 1) as u32).collect();
        positions.sort();
        c.events = (positions.into_iter())
            .map(|pos| Event::Automation {
                pos,
                value: 0.5,
                control: true,
            })
            .collect();
        let (lp, visible) = (c.loop_ticks().unwrap(), c.visible_ticks());
        let off = match (c.offset_beats * f64::from(PPQ)).rem_euclid(lp) {
            0.0 => lp,
            off => off,
        };
        let rel = |pos: u32| (f64::from(pos) - c.offset_beats * f64::from(PPQ)).rem_euclid(lp);
        for _ in 0..20 {
            let start = next(6000);
            let end = start + next(3000);
            let mut want = Vec::new();
            for k in 0..(visible / lp) as u64 + 3 {
                let late = c.events.iter().filter(|e| f64::from(e.pos()) >= off);
                let early = c.events.iter().filter(|e| f64::from(e.pos()) < off);
                for e in late.chain(early) {
                    let t = rel(e.pos()) + k as f64 * lp;
                    let tick = u64::from(c.start_tick) + t.round() as u64;
                    if t < visible && (start..end).contains(&tick) {
                        want.push((tick, e.pos()));
                    }
                }
            }
            let got: Vec<_> = (c.events_in_song_range(start, end))
                .map(|(tick, e)| (tick, e.pos()))
                .collect();
            assert_eq!(got, want, "{start}..{end} of {c:?}");
        }
    }
}

#[test]
fn the_masters_tempo_lane_is_saved_apart_and_read_back() {
    // An `HDTk`, which FL Studio Mobile skips as an unknown chunk: it automates no tempo.
    let mut song = Song::default();
    let lane = song.channels[0].add_automation_lane(TEMPO_TARGET);
    assert_eq!(lane.label, "Tempo");
    lane.add_clip(0, 4.0).events.push(Event::Automation {
        pos: 0,
        value: 0.5,
        control: true,
    });
    let bytes = crate::flm::write(&song).unwrap();
    assert_eq!(bytes.windows(4).filter(|w| *w == b"HDTk").count(), 1);
    let read = crate::flm::read(&bytes).unwrap();
    let lane = &read.channels[0].lanes[1];
    assert_eq!(
        (lane.target, lane.label.as_str()),
        (Some(TEMPO_TARGET), "Tempo")
    );
    assert_eq!(lane.clips[0].events.len(), 1);
}

#[test]
fn a_sidechain_is_saved_apart_read_back_and_goes_with_its_source() {
    // An `HDSc` in the keyed module's `RMOd`, which FL Studio Mobile skips; none at all without a sidechain.
    let mut song = Song::default();
    song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
    song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
    let compressor = song.channels[2].rack.add(8);
    let plain = crate::flm::write(&song).unwrap();
    let source = song.channels[1].id;
    song.channels[2].rack.modules[1].sidechain = Some(source);
    let bytes = crate::flm::write(&song).unwrap();
    assert_eq!(bytes.windows(4).filter(|w| *w == b"HDSc").count(), 1);
    let read = crate::flm::read(&bytes).unwrap();
    let module = read.channels[2].rack.get(compressor).unwrap();
    assert_eq!(module.sidechain, Some(source));
    song.channels[2].rack.modules[1].sidechain = None;
    assert_eq!(crate::flm::write(&song).unwrap(), plain);
    // Deleting the source clears it.
    song.channels[2].rack.modules[1].sidechain = Some(source);
    song.delete_channel(1);
    assert_eq!(song.channels[1].rack.modules[1].sidechain, None);
}

/// The track's own equalizer stays the last whatever comes and goes, and a file keeps it.
#[test]
fn a_tracks_own_equalizer_is_always_the_last_and_is_saved() {
    let mut song = Song::default();
    song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
    let rack = &mut song.channels[1].rack;
    let (eq, new) = rack.open_eq();
    assert!(new);
    assert_eq!(rack.open_eq(), (eq, false));
    let first = rack.add(8);
    let second = rack.insert(99, 32);
    let order = |r: &Rack| r.modules.iter().map(|m| m.instance_id).collect::<Vec<_>>();
    let synth = rack.modules[0].instance_id;
    assert_eq!(order(rack), [synth, first, second, eq]);
    assert!(!rack.move_down(second) && !rack.move_up(eq));
    assert_eq!(rack.shown().len(), 3);
    rack.modules[3].params[3] = 0.25;
    let read = crate::flm::read(&crate::flm::write(&song).unwrap()).unwrap();
    let back = read.channels[1].rack.own_eq().expect("it is saved");
    assert_eq!((back.instance_id, back.params[3]), (eq, 0.25));
    assert_eq!(read.channels[1].rack.shown().len(), 3);
    // Another app that left the mark on a module in the middle: it goes where it belongs.
    song.channels[1].rack.modules.rotate_right(1);
    let read = crate::flm::read(&crate::flm::write(&song).unwrap()).unwrap();
    assert!(read.channels[1].rack.own_eq().is_some());
}

#[test]
fn a_modulator_and_its_target_survive_a_save_and_go_with_the_targets_channel() {
    // The Modulator in an `HDPm`, keyed by channel 1, and its target (channel 1's Pan) in its channel's `HDMd`.
    let mut song = Song::default();
    song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
    song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
    let id = song.channels[2]
        .rack
        .add(honeydew_audio::modulator::MODULATOR);
    let source = song.channels[1].id;
    let ch = &mut song.channels[2];
    let module = ch.rack.get_mut(id).unwrap();
    (module.params[2], module.sidechain) = (0.3, Some(source));
    let pan = AutomationTarget {
        instance_id: 0,
        param: 1,
    };
    ch.file.modulations.push(crate::song::Modulation {
        modulator: id,
        slot: 0,
        channel: source,
        target: pan,
    });
    let bytes = crate::flm::write(&song).unwrap();
    assert_eq!(bytes.windows(4).filter(|w| *w == b"HDM2").count(), 1);
    let read = crate::flm::read(&bytes).unwrap();
    assert_eq!(read.channels[2].rack, song.channels[2].rack);
    assert_eq!(
        read.channels[2].file.modulations,
        song.channels[2].file.modulations
    );
    // Deleting the target's channel clears it.
    song.delete_channel(1);
    assert_eq!(song.channels[1].file.modulations, []);
}

/// An MSEG's pages each keep their own target over a save, and its three pages' params come back whole.
#[test]
fn an_msegs_pages_keep_their_targets_and_params_over_a_save() {
    use honeydew_audio::mseg as g;
    let mut song = Song::default();
    song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
    let id = song.channels[1].rack.add(g::MSEG);
    let channel = song.channels[1].id;
    let ch = &mut song.channels[1];
    let params = &mut ch.rack.get_mut(id).unwrap().params;
    assert_eq!(params.len(), g::MODULE_PARAMS);
    (params[g::page_base(1)], params[g::page_base(2) + g::SMOOTH]) = (1.0, 0.6);
    for (slot, param) in [(0, 1), (2, 2)] {
        ch.file.modulations.push(crate::song::Modulation {
            modulator: id,
            slot,
            channel,
            target: AutomationTarget {
                instance_id: 0,
                param,
            },
        });
    }
    let bytes = crate::flm::write(&song).unwrap();
    let read = crate::flm::read(&bytes).unwrap();
    assert_eq!(read.channels[1].rack, song.channels[1].rack);
    assert_eq!(
        read.channels[1].file.modulations,
        song.channels[1].file.modulations
    );
}

/// A Random modulator keeps its params (shape, chaos, steps, seed) and its target over a save.
#[test]
fn a_random_modulator_keeps_its_params_and_target_over_a_save() {
    use honeydew_audio::mseg as g;
    let mut song = Song::default();
    song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
    let id = song.channels[1].rack.add(g::RANDOM);
    let channel = song.channels[1].id;
    let ch = &mut song.channels[1];
    let at = g::page_base(0);
    let params = &mut ch.rack.get_mut(id).unwrap().params;
    assert_eq!(params.len(), g::MODULE_PARAMS);
    (params[at + g::R_SHAPE], params[at + g::R_SEED]) = (4.0 / 6.0, 0.25);
    ch.file.modulations.push(crate::song::Modulation {
        modulator: id,
        slot: 0,
        channel,
        target: AutomationTarget {
            instance_id: 0,
            param: 1,
        },
    });
    let bytes = crate::flm::write(&song).unwrap();
    let read = crate::flm::read(&bytes).unwrap();
    assert_eq!(read.channels[1].rack, song.channels[1].rack);
    assert_eq!(
        read.channels[1].file.modulations,
        song.channels[1].file.modulations
    );
}

#[test]
fn a_snake_module_keeps_all_its_params_over_a_save() {
    use honeydew_audio::snake;
    let mut song = Song::default();
    song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
    let id = song.channels[1].rack.add(snake::SNAKE);
    let module = song.channels[1].rack.get_mut(id).unwrap();
    assert_eq!(module.params.len(), snake::PARAMS);
    (
        module.params[snake::NOTES + 3],
        module.params[snake::STEP_ON + 5],
    ) = (0.8, 0.0);
    (module.params[snake::SHAPE], module.params[snake::PAGE]) = (5.0 / 7.0, 0.4);
    let bytes = crate::flm::write(&song).unwrap();
    let read = crate::flm::read(&bytes).unwrap();
    assert_eq!(read.channels[1].rack, song.channels[1].rack);
    let kept = read.channels[1].rack.get(id).unwrap();
    assert_eq!(kept.params[snake::NOTES + 3], 0.8);
    assert_eq!(kept.params[snake::STEP_ON + 5], 0.0);
}

#[test]
fn a_channels_midi_input_is_saved_apart_and_a_song_without_one_writes_none() {
    // An `HDMi`, which FL Studio Mobile skips as an unknown chunk, only when set.
    let mut song = Song::default();
    song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
    let plain = crate::flm::write(&song).unwrap();
    assert!(!plain.windows(4).any(|w| w == b"HDMi"));
    let input = &mut song.channels[1].file.midi_input;
    input.device = Some("Keys".to_owned());
    input.channel = Some(15);
    let bytes = crate::flm::write(&song).unwrap();
    assert_eq!(bytes.windows(4).filter(|w| *w == b"HDMi").count(), 1);
    let read = crate::flm::read(&bytes).unwrap();
    assert_eq!(
        read.channels[1].file.midi_input,
        song.channels[1].file.midi_input
    );
    assert_eq!(read.channels[1].file.channel_unknown_chunks, []);
}

#[test]
fn a_hidden_track_is_saved_apart_and_a_song_with_none_hidden_writes_as_before() {
    // An `HDHd` in the track's `TRKH`, which FL Studio Mobile skips as an unknown chunk: there the track shows.
    let mut song = Song::default();
    song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
    song.channels[1].add_lane(LaneKind::Notes);
    song.channels[1].lanes[1].add_clip(0, 4.0);
    let before = crate::flm::write(&song).unwrap();
    assert!(!before.windows(4).any(|w| w == b"HDHd"));
    song.channels[1].lanes[1].hidden = true;
    let bytes = crate::flm::write(&song).unwrap();
    assert_eq!(bytes.windows(4).filter(|w| *w == b"HDHd").count(), 1);
    let read = crate::flm::read(&bytes).unwrap();
    let hidden: Vec<Vec<bool>> = (read.channels.iter())
        .map(|c| c.lanes.iter().map(|l| l.hidden).collect())
        .collect();
    assert_eq!(hidden, [vec![false], vec![false, true]]);
    assert_eq!(read.channels[1].lanes[1].clips.len(), 1);
    // Shown again, the song writes what it wrote before it was hidden.
    song.channels[1].lanes[1].hidden = false;
    assert_eq!(crate::flm::write(&song).unwrap(), before);
}

#[test]
fn shaped_automation_segments_round_trip_through_flm_and_default_ones_write_the_same_bytes() {
    use super::points::{self, Point, PointKey, Shape, ShapeKind};
    let mut song = Song::default();
    let target = AutomationTarget {
        instance_id: 0,
        param: 1,
    };
    song.channels[0]
        .add_automation_lane(target)
        .add_clip(0, 4.0);
    fn clip(song: &mut Song) -> &mut Clip {
        &mut song.channels[0].lanes.last_mut().unwrap().clips[0]
    }
    let pt = |tick, value| Point {
        tick,
        value,
        ..Point::default()
    };
    let line = vec![pt(0, 0), pt(256, 65534), pt(384, 1000)];
    points::set_points(clip(&mut song), PointKey::Automation, line.clone());
    let plain = crate::flm::write(&song).unwrap();
    let mut shaped = line.clone();
    shaped[1].shape = Shape {
        kind: ShapeKind::Smooth,
        tension: 70,
    };
    points::set_points(clip(&mut song), PointKey::Automation, shaped.clone());
    let bytes = crate::flm::write(&song).unwrap();
    let hdsh = |b: &[u8]| b.windows(4).filter(|w| *w == b"HDSh").count();
    assert_eq!((hdsh(&plain), hdsh(&bytes)), (0, 1));
    let mut read = crate::flm::read(&bytes).unwrap();
    let back = clip(&mut read).clone();
    assert_eq!(points::points(&back, PointKey::Automation), shaped);
    assert_eq!(back.events, clip(&mut song).events, "the shaped steps");
    // Back to the line: the bytes as before.
    points::set_points(clip(&mut song), PointKey::Automation, line);
    assert_eq!(crate::flm::write(&song).unwrap(), plain);
}

#[test]
fn a_hand_set_loop_round_trips_through_flm_and_a_song_without_one_writes_the_same_bytes() {
    let mut song = Song::default();
    let li = song.channels[0].add_lane(LaneKind::Drums);
    song.channels[0].lanes[li].add_clip(0, 4.0);
    let plain = crate::flm::write(&song).unwrap();
    assert!(!plain.windows(4).any(|w| w == b"HDLp"));
    let c = &mut song.channels[0].lanes[li].clips[0];
    c.loop_len_beats = 3.25;
    c.file.loop_free = true;
    let bytes = crate::flm::write(&song).unwrap();
    assert_eq!(bytes.windows(4).filter(|w| *w == b"HDLp").count(), 1);
    let read = crate::flm::read(&bytes).unwrap();
    let back = &read.channels[0].lanes[li].clips[0];
    assert_eq!(back.loop_len_beats, 3.25);
    assert!(back.file.loop_free);
    // Without it the bytes are as before (an older reader's file loads and writes back unchanged).
    let c = &mut song.channels[0].lanes[li].clips[0];
    (c.loop_len_beats, c.file.loop_free) = (4.0, false);
    assert_eq!(crate::flm::write(&song).unwrap(), plain);
}

#[test]
fn gm_synth_wavetables_round_trip_through_flm_and_a_song_without_any_writes_the_same_bytes() {
    let mut song = Song::default();
    song.add_channel(ChannelKind::Synth(SynthKind::GmSynth));
    let plain = crate::flm::write(&song).unwrap();
    assert!(!plain.windows(4).any(|w| w == b"HDWt"));
    let frames: Vec<i16> = (0..4 * 256)
        .map(|i| ((i * 37) % 2000) as i16 - 1000)
        .collect();
    let a = TableData::new("Bright Pad", 256, frames.clone()).unwrap();
    let b = TableData::new("Äh", 128, frames[..512].to_vec()).unwrap();
    assert_eq!((a.frames(), b.frames()), (4, 4));
    song.channels[1].rack.modules[0].file.tables = [Some(a.clone()), Some(b.clone())];
    let bytes = crate::flm::write(&song).unwrap();
    assert_eq!(bytes.windows(4).filter(|w| *w == b"HDWt").count(), 2);
    let read = crate::flm::read(&bytes).unwrap();
    assert_eq!(
        read.channels[1].rack.modules[0].file.tables,
        [Some(a), Some(b)]
    );
    // One oscillator alone, and none, write as before.
    song.channels[1].rack.modules[0].file.tables[1] = None;
    let one = crate::flm::read(&crate::flm::write(&song).unwrap()).unwrap();
    assert!(one.channels[1].rack.modules[0].file.tables[1].is_none());
    song.channels[1].rack.modules[0].file.tables[0] = None;
    assert_eq!(crate::flm::write(&song).unwrap(), plain);
}

#[test]
fn table_data_refuses_what_is_no_whole_frame_and_keys_its_content() {
    assert!(
        TableData::new("x", 1, vec![0; 8]).is_none(),
        "a frame needs two points"
    );
    assert!(
        TableData::new("x", 64, vec![0; 63]).is_none(),
        "no whole frame"
    );
    assert!(
        TableData::new("x", 64, vec![0; TableData::MAX_POINTS + 64]).is_none(),
        "too long"
    );
    let t = TableData::new("x", 4, vec![1, 2, 3, 4, 5]).unwrap();
    assert_eq!(t.data.len(), 4, "the rest is dropped");
    let same = TableData::new("other name", 4, vec![1, 2, 3, 4]).unwrap();
    let other = TableData::new("x", 4, vec![1, 2, 3, 5]).unwrap();
    let longer = TableData::new("x", 2, vec![1, 2, 3, 4]).unwrap();
    assert_eq!(t.key, same.key, "the same content, whatever it is called");
    assert_ne!(t.key, other.key);
    assert_ne!(t.key, longer.key, "the frame length is part of it");
}

#[test]
fn midi_sends_are_saved_apart_and_go_with_their_target() {
    // An `HDMs`, which FL Studio Mobile skips as an unknown chunk, only on a channel with MIDI sends.
    let mut song = Song::default();
    for _ in 0..3 {
        song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
    }
    let plain = crate::flm::write(&song).unwrap();
    assert!(!plain.windows(4).any(|w| w == b"HDMs"));
    let [b, c] = [2, 3].map(|i| song.channels[i].id);
    let send = |target_channel_id, enabled| MidiSend {
        target_channel_id,
        enabled,
    };
    song.channels[1].file.midi_sends = vec![send(b, true), send(c, false)];
    let bytes = crate::flm::write(&song).unwrap();
    assert_eq!(bytes.windows(4).filter(|w| *w == b"HDMs").count(), 1);
    let read = crate::flm::read(&bytes).unwrap();
    assert_eq!(read.channels[1].file, song.channels[1].file);
    // With none left the bytes are as before.
    let mut cleared = song.clone();
    cleared.channels[1].file.midi_sends.clear();
    assert_eq!(crate::flm::write(&cleared).unwrap(), plain);
    // Deleting a target takes its MIDI send.
    song.delete_channel(3);
    assert_eq!(song.channels[1].file.midi_sends, [send(b, true)]);
}

#[test]
fn the_mod_bars_sources_are_saved_apart_and_forget_a_deleted_track() {
    use mods::{ModKind, ModSource, ModTarget};
    let mut song = Song::default();
    for _ in 0..2 {
        song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
    }
    let plain = crate::flm::write(&song).unwrap();
    assert!(!plain.windows(4).any(|w| w == b"HDMo"));
    let b = song.channels[2].id;
    for kind in ModKind::ALL {
        let mut source = ModSource::new(kind, &song.channels[1].file.mods);
        source.hears = (kind == ModKind::Follow).then_some(b);
        if kind == ModKind::Fm {
            source.picks[mods::SHAPE] = honeydew_audio::fm_tone::TABLE as u8;
            source.ours = 4;
            source.table = TableData::new("Mine", 4, vec![0, 9000, 0, -9000, 1, 2, 3, 4]);
            assert!(source.table.is_some());
        }
        if kind == ModKind::Motion {
            // The longest one, with its end.
            source.beats = 32.0;
            source.steps = vec![0.25; 32 * mods::PER_BEAT + 1];
        }
        source.targets.push(ModTarget {
            channel: b,
            target: AutomationTarget {
                instance_id: 0,
                param: 1,
            },
            depth: -0.25,
        });
        song.channels[1].file.mods.push(source);
    }
    let read = crate::flm::read(&crate::flm::write(&song).unwrap()).unwrap();
    assert_eq!(read.channels[1].file, song.channels[1].file);
    song.delete_channel(2);
    let mods = &song.channels[1].file.mods;
    assert!(
        mods.iter()
            .all(|s| s.targets.is_empty() && s.hears.is_none())
    );
}

#[test]
fn sections_are_saved_apart_and_a_song_with_none_writes_as_before() {
    // An `HDSe` per section (#80), which FL Studio Mobile skips as an unknown chunk.
    let mut song = Song::default();
    song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
    let before = crate::flm::write(&song).unwrap();
    assert!(!before.windows(4).any(|w| w == b"HDSe"));
    let intro = song.section_at(0, 16 * PPQ);
    song.sections[intro].name = "Intro ✓".into();
    let verse = song.section_at(16 * PPQ, 48 * PPQ);
    assert_eq!(song.section_at(0, 16 * PPQ), intro, "a range's own section");
    assert_eq!(song.sections[verse].name, "Section 2");
    assert_ne!(song.sections[intro].hue, song.sections[verse].hue);
    let bytes = crate::flm::write(&song).unwrap();
    assert_eq!(bytes.windows(4).filter(|w| *w == b"HDSe").count(), 2);
    assert_eq!(crate::flm::read(&bytes).unwrap().sections, song.sections);
    song.sections.clear();
    assert_eq!(crate::flm::write(&song).unwrap(), before);
}

#[test]
fn a_collapsed_track_is_saved_apart_and_a_song_with_none_collapsed_writes_as_before() {
    // An empty `HDCo` in the track's `TRKH` (#83), which FL Studio Mobile skips as an unknown chunk.
    let mut song = Song::default();
    song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
    song.channels[1].lanes[0].add_clip(0, 4.0);
    let before = crate::flm::write(&song).unwrap();
    song.channels[1].lanes[0].collapsed = true;
    let bytes = crate::flm::write(&song).unwrap();
    assert_eq!(bytes.windows(4).filter(|w| *w == b"HDCo").count(), 1);
    let read = crate::flm::read(&bytes).unwrap();
    let collapsed: Vec<bool> = (read.channels.iter())
        .map(|c| c.lanes[0].collapsed)
        .collect();
    assert_eq!(collapsed, [false, true]);
    assert_eq!(read.channels[1].lanes[0].clips.len(), 1);
    // Expanded again, the song writes what it wrote before.
    song.channels[1].lanes[0].collapsed = false;
    assert_eq!(crate::flm::write(&song).unwrap(), before);
}

#[test]
fn the_tag_fields_are_saved_apart_and_a_song_with_none_writes_as_before() {
    // #139: an `HDTg` of PROJECT's album, genre, year and comment, which FL Studio Mobile skips as an unknown chunk.
    let mut song = Song::default();
    song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
    let before = crate::flm::write(&song).unwrap();
    assert!(!before.windows(4).any(|w| w == b"HDTg"));
    let meta = &mut song.file.meta;
    meta.album = "Demos ✓".into();
    meta.genre = "House".into();
    meta.year = "2026".into();
    meta.comment = "Made on a phone".into();
    let bytes = crate::flm::write(&song).unwrap();
    assert_eq!(bytes.windows(4).filter(|w| *w == b"HDTg").count(), 1);
    assert_eq!(crate::flm::read(&bytes).unwrap().file.meta, song.file.meta);
    song.file.meta = MetaState::default();
    assert_eq!(crate::flm::write(&song).unwrap(), before);
}

#[test]
fn a_wavetable_osc_round_trips_through_flm_with_its_params() {
    use honeydew_audio::wavetable_osc as w;
    let mut song = Song::default();
    song.add_channel(ChannelKind::Rack);
    let id = song.channels[1].rack.add(w::WAVETABLE_OSC);
    let module = song.channels[1].rack.get_mut(id).unwrap();
    assert_eq!(module.params.len(), w::PARAMS);
    assert_eq!(module.params[w::RAND], 0.0, "the spec's defaults");
    module.params[w::TABLE] = 4.0 / 12.0;
    module.params[w::POSITION] = 0.37;
    module.params[w::UNISON] = 5.0 / 7.0;
    module.params[w::WARP1_MODE] = 0.75;
    let expected = module.params.clone();
    let read = crate::flm::read(&crate::flm::write(&song).unwrap()).unwrap();
    let back = &read.channels[1].rack.modules[0];
    assert_eq!(back.type_id, w::WAVETABLE_OSC);
    assert_eq!(back.params.len(), expected.len());
    for (a, b) in back.params.iter().zip(&expected) {
        assert!((a - b).abs() < 1e-3, "{a} vs {b}");
    }
}

/// The Wavetable Osc's custom table (slot 0) is in the file and comes back with the song: the reader once took `HDWt`
/// from a GM Synth only (type 2), so a reloaded osc said `Custom` and played silent.
#[test]
fn a_wavetable_osc_custom_table_survives_a_save_and_a_reload() {
    use honeydew_audio::wavetable_osc::{TABLE, WAVETABLE_OSC};
    let mut song = Song::default();
    song.add_channel(ChannelKind::Rack);
    let id = song.channels[1].rack.add(WAVETABLE_OSC);
    let frames: Vec<i16> = (0..4 * 256)
        .map(|i| ((i * 37) % 2000) as i16 - 1000)
        .collect();
    let table = TableData::new("My Table", 256, frames).unwrap();
    let osc = song.channels[1].rack.get_mut(id).unwrap();
    osc.params[TABLE] = 1.0;
    osc.file.tables[0] = Some(table.clone());
    let bytes = crate::flm::write(&song).unwrap();
    assert_eq!(bytes.windows(4).filter(|w| *w == b"HDWt").count(), 1);
    let read = crate::flm::read(&bytes).unwrap();
    let osc = read.channels[1].rack.get(id).unwrap();
    assert_eq!(osc.file.tables[0].as_ref(), Some(&table));
    assert_eq!(osc.params[TABLE], 1.0);
    // Written again it is the same bytes (the chunk is not kept as an unknown one besides the table).
    assert_eq!(crate::flm::write(&read).unwrap(), bytes);
}

/// A drum hit of the tests below.
#[cfg(test)]
fn cycle_hit(pos: u32, pad: u8) -> Event {
    Event::Drum {
        chance: Event::ALWAYS,
        pos,
        len_beats: 0.0,
        pad,
        velocity: 200,
        pan: 128,
        value: Event::DEFAULT_PITCH,
        repeat: 0,
    }
}

/// The steps (32 ticks) a pad's hits play at over the first `to` ticks of a clip that starts at 0.
#[cfg(test)]
fn cycle_steps(clip: &Clip, pad: u8, to: u64) -> Vec<u64> {
    let mut steps: Vec<u64> = clip
        .drum_plays(0, to)
        .filter(|(_, e)| matches!(e, Event::Drum { pad: p, .. } if *p == pad))
        .map(|(tick, _)| tick / 32)
        .collect();
    steps.sort_unstable();
    steps
}

#[test]
fn a_pad_cycle_runs_free_across_the_loop_passes_while_other_pads_follow_the_loop() {
    // A 16-step pattern (4 beats), shown for 32 steps; pad 1 has a 7-step cycle with hits on its steps 1, 4 and 6.
    let mut lane = Lane::new(LaneKind::Drums);
    let clip = lane.add_clip(0, 4.0);
    clip.visible_len_beats = 8.0;
    clip.events = vec![
        cycle_hit(0, 0),
        cycle_hit(0, 1),
        cycle_hit(3 * 32, 1),
        cycle_hit(5 * 32, 1),
        // Past the cycle: silent.
        cycle_hit(9 * 32, 1),
    ];
    clip.events.sort_by_key(Event::pos);
    clip.file.pad_cycles = vec![PadCycle {
        pad: 1,
        len_ticks: 7 * 32,
        offset_ticks: 0,
    }];
    let end = 32 * 32;
    // The other pad follows the loop: 0 and 16.
    assert_eq!(cycle_steps(clip, 0, end), [0, 16]);
    // The cycle goes on counting: 0, 3, 5 | 7, 10, 12 | 14, 17, 19 | 21, 24, 26 | 28, 31 (step 17 is its step 4).
    assert_eq!(
        cycle_steps(clip, 1, end),
        [0, 3, 5, 7, 10, 12, 14, 17, 19, 21, 24, 26, 28, 31]
    );
    // A window in the middle finds the same plays.
    let mid: Vec<u64> = clip
        .drum_plays(15 * 32, 20 * 32)
        .filter(|(_, e)| matches!(e, Event::Drum { pad: 1, .. }))
        .map(|(tick, _)| tick / 32)
        .collect();
    assert_eq!(
        mid.iter()
            .copied()
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>(),
        [17, 19]
    );
    // An offset rotates the cycle: with 3 steps of offset the hit on step 4 plays first.
    clip.file.pad_cycles[0].offset_ticks = 3 * 32;
    assert_eq!(cycle_steps(clip, 1, 7 * 32), [0, 2, 4]);
    // Without cycles the clip plays exactly as `events_in_song_range` does.
    clip.file.pad_cycles.clear();
    let plain: Vec<_> = clip.events_in_song_range(0, end).map(|(t, _)| t).collect();
    let drum: Vec<_> = clip.drum_plays(0, end).map(|(t, _)| t).collect();
    assert_eq!(plain, drum);
}

#[test]
fn pad_cycles_round_trip_through_flm_and_a_song_without_any_writes_the_same_bytes() {
    let mut song = Song::default();
    let li = song.channels[0].add_lane(LaneKind::Drums);
    song.channels[0].lanes[li].add_clip(0, 4.0);
    let plain = crate::flm::write(&song).unwrap();
    assert!(!plain.windows(4).any(|w| w == b"HDLn"));
    let cycles = vec![
        PadCycle {
            pad: 1,
            len_ticks: 7 * 32,
            offset_ticks: 64,
        },
        PadCycle {
            pad: 4,
            len_ticks: 5 * 32,
            offset_ticks: 0,
        },
    ];
    song.channels[0].lanes[li].clips[0].file.pad_cycles = cycles.clone();
    let bytes = crate::flm::write(&song).unwrap();
    assert_eq!(bytes.windows(4).filter(|w| *w == b"HDLn").count(), 1);
    let read = crate::flm::read(&bytes).unwrap();
    assert_eq!(read.channels[0].lanes[li].clips[0].file.pad_cycles, cycles);
    // Without them the bytes are as before: a song of an older build loads and writes back unchanged.
    song.channels[0].lanes[li].clips[0].file.pad_cycles.clear();
    assert_eq!(crate::flm::write(&song).unwrap(), plain);
    let old = crate::flm::read(&plain).unwrap();
    assert!(
        old.channels[0].lanes[li].clips[0]
            .file
            .pad_cycles
            .is_empty()
    );
}

#[test]
fn a_pads_own_swing_round_trips_through_flm_and_a_song_without_any_writes_the_same_bytes() {
    let mut song = Song::default();
    let li = song.channels[0].add_lane(LaneKind::Drums);
    song.channels[0].lanes[li].add_clip(0, 4.0);
    let plain = crate::flm::write(&song).unwrap();
    song.channels[0].lanes[li].clips[0].file.pad_swings = vec![(1, 0.5), (4, 0.0)];
    let bytes = crate::flm::write(&song).unwrap();
    let read = crate::flm::read(&bytes).unwrap();
    let clip = &read.channels[0].lanes[li].clips[0];
    assert_eq!(clip.file.pad_swings, [(1, 0.5), (4, 0.0)]);
    // A pad without its own has the lane's.
    assert_eq!([0, 1, 4].map(|p| clip.pad_swing(p, 0.3)), [0.3, 0.5, 0.0]);
    song.channels[0].lanes[li].clips[0].file.pad_swings.clear();
    assert_eq!(crate::flm::write(&song).unwrap(), plain);
}

#[test]
fn a_drum_hits_chance_round_trips_through_flm_and_a_file_without_one_reads_always() {
    let mut song = Song::default();
    let li = song.channels[0].add_lane(LaneKind::Drums);
    let clip = song.channels[0].lanes[li].add_clip(0, 4.0);
    clip.events = vec![cycle_hit(0, 0), cycle_hit(32, 1)];
    let plain = crate::flm::write(&song).unwrap();
    // A hit that always plays writes the byte as before.
    let read = crate::flm::read(&plain).unwrap();
    assert!(matches!(
        read.channels[0].lanes[li].clips[0].events[0],
        Event::Drum { chance: 100, .. }
    ));
    if let Event::Drum { chance, .. } = &mut song.channels[0].lanes[li].clips[0].events[1] {
        *chance = 35;
    }
    let bytes = crate::flm::write(&song).unwrap();
    let read = crate::flm::read(&bytes).unwrap();
    let chances: Vec<u8> = read.channels[0].lanes[li].clips[0]
        .events
        .iter()
        .map(|e| match *e {
            Event::Drum { chance, .. } => chance,
            _ => 0,
        })
        .collect();
    assert_eq!(chances, [100, 35]);
}

#[test]
fn a_chance_draw_is_stable_and_matches_the_percent_over_many_passes() {
    assert!((0..1000).all(|t| Event::chance_plays(100, t * 32, 3)));
    assert!(!(0..1000).any(|t| Event::chance_plays(0, t * 32, 3)));
    let played = (0..10_000)
        .filter(|&t| Event::chance_plays(30, t * 32, 3))
        .count();
    assert!((2700..3300).contains(&played), "{played}");
    assert_eq!(
        Event::chance_plays(50, 4096, 2),
        Event::chance_plays(50, 4096, 2)
    );
}

#[test]
fn the_playlist_draws_a_pad_cycle_as_it_plays_and_unlinking_writes_it_out() {
    let mut lane = Lane::new(LaneKind::Drums);
    let clip = lane.add_clip(0, 4.0);
    clip.visible_len_beats = 8.0;
    clip.events = vec![cycle_hit(0, 1), cycle_hit(3 * 32, 1)];
    clip.file.pad_cycles = vec![PadCycle {
        pad: 1,
        len_ticks: 7 * 32,
        offset_ticks: 0,
    }];
    let drawn: Vec<u64> = clip
        .plays_to_draw(0, 32 * 32, 0.0)
        .map(|(t, _)| t / 32)
        .collect();
    // Free-running, in time order: 0 3 | 7 10 | 14 17 | 21 24 | 28 31.
    assert_eq!(drawn, [0, 3, 7, 10, 14, 17, 21, 24, 28, 31]);
    let id = clip.id;
    assert!(crate::ui::clips::unlink_loop(&mut lane.clips[0]));
    let clip = lane.clips.iter().find(|c| c.id == id).unwrap();
    assert!(
        clip.file.pad_cycles.is_empty(),
        "written out, no cycle left"
    );
    let steps: Vec<u32> = clip.events.iter().map(|e| e.pos() / 32).collect();
    assert_eq!(steps, [0, 3, 7, 10, 14, 17, 21, 24, 28, 31]);
}

/// An audio clip's slot with warp markers and slices.
#[cfg(test)]
fn sliced_song() -> (Song, honeydew_audio::clip_edit::ClipEdit) {
    use honeydew_audio::clip_edit::{ClipEdit, Pin, Slice, WarpMode};
    let mut edit = ClipEdit {
        mode: WarpMode::Beats,
        hits: vec![0.0, 0.26, 0.5],
        pins: vec![Pin {
            src: 0.26,
            dst: 0.25,
            hand: true,
        }],
        tighten: 0.5,
        swing: 0.25,
        slices: vec![Slice::new(0.5, 1.0), Slice::new(0.0, 0.5)],
    };
    let s = &mut edit.slices[1];
    (s.gain, s.pitch, s.repeat, s.decay) = (0.5, 7.0, 4, 0.5);
    (s.reverse, s.mute) = (true, true);
    let mut song = Song::default();
    song.add_channel(ChannelKind::Rack);
    let lane = &mut song.channels[1].lanes[0];
    lane.kind = LaneKind::Audio;
    let mut slot = SamplerSlot {
        name: "loop".into(),
        ..SamplerSlot::default()
    };
    slot.file.edit = Some(Box::new(edit.clone()));
    lane.add_clip(0, 4.0).file.sample = Some(Box::new(slot));
    (song, edit)
}

/// The edit in a song's first audio clip.
#[cfg(test)]
fn stored_edit(song: &Song) -> Option<&honeydew_audio::clip_edit::ClipEdit> {
    let slot = song.channels[1].lanes[0].clips[0].file.sample.as_deref()?;
    slot.file.edit.as_deref()
}

/// The takes of `FLIP` come back with what is made of their slices, which are held and which slices are locked.
#[test]
fn the_takes_of_a_flip_survive_a_save_and_a_reload() {
    use crate::song::flips::{Flips, Take};
    use honeydew_audio::clip_edit::{Shape, Slice};
    let (mut song, _) = sliced_song();
    let mut flips = Flips {
        base: vec![Slice::new(0.0, 0.5), Slice::new(0.5, 1.0)],
        cut: true,
        next: 3,
        locks: vec![1],
        now: Some(2),
        ..Flips::default()
    };
    flips.amounts.0[4] = 0.75;
    for (k, shape) in [(0, Shape::Stop), (2, Shape::Ladder)] {
        let mut slices = flips.base.clone();
        slices[1].shape = shape;
        flips.takes[k] = Some(Take {
            seed: u64::MAX - k as u64,
            slices,
            held: k == 2,
            hand: k == 0,
        });
    }
    let slot = |song: &mut Song| {
        let sample = song.channels[1].lanes[0].clips[0].file.sample.take();
        sample.unwrap().file.flips
    };
    let sample = song.channels[1].lanes[0].clips[0].file.sample.as_mut();
    let sample = sample.unwrap();
    sample.file.flips = Some(Box::new(flips.clone()));
    sample.file.edit.as_mut().unwrap().slices[0].shape = Shape::SpinUp;
    let bytes = crate::flm::write(&song).unwrap();
    let mut read = crate::flm::read(&bytes).unwrap();
    let shape = stored_edit(&read).unwrap().slices[0].shape;
    assert_eq!(shape, Shape::SpinUp);
    assert_eq!(slot(&mut read).as_deref(), Some(&flips));
}

/// A clip's markers and slices (`HDWp`) come back as they were; a clip without any writes nothing new, so songs from
/// before them, and FL Studio Mobile's, are the same bytes.
#[test]
fn warp_markers_and_slices_survive_a_save_and_a_reload() {
    let (mut song, edit) = sliced_song();
    let bytes = crate::flm::write(&song).unwrap();
    assert_eq!(bytes.windows(4).filter(|w| *w == b"HDWp").count(), 1);
    let read = crate::flm::read(&bytes).unwrap();
    assert_eq!(stored_edit(&read), Some(&edit));
    // The part of a slice that repeats, slid along, too.
    let slot = song.channels[1].lanes[0].clips[0].file.sample.as_mut();
    let kept = slot.unwrap().file.edit.as_mut().unwrap();
    kept.slices[1].part = 0.4;
    let slid = (**kept).clone();
    let bytes = crate::flm::write(&song).unwrap();
    assert_eq!(stored_edit(&crate::flm::read(&bytes).unwrap()), Some(&slid));
    // Saved again it is the same (the reader fills in the default slot's `LINk` once).
    let again = crate::flm::write(&read).unwrap();
    let twice = crate::flm::read(&again).unwrap();
    assert_eq!(stored_edit(&twice), Some(&edit));
    assert!(crate::flm::write(&twice).unwrap() == again);
    let slot = song.channels[1].lanes[0].clips[0].file.sample.as_mut();
    slot.unwrap().file.edit = None;
    let plain = crate::flm::write(&song).unwrap();
    assert!(!plain.windows(4).any(|w| w == b"HDWp" || w == b"HDFl"));
    assert_eq!(stored_edit(&crate::flm::read(&plain).unwrap()), None);
}

/// A plan of a later version is not guessed at: the clip opens without it, and saving keeps the chunk.
#[test]
fn a_clip_edit_of_another_version_opens_plain_and_is_kept() {
    let (song, _) = sliced_song();
    let mut bytes = crate::flm::write(&song).unwrap();
    let at = bytes.windows(4).position(|w| w == b"HDWp").unwrap() + 8;
    assert_eq!(bytes[at], 1);
    bytes[at] = 9;
    let read = crate::flm::read(&bytes).unwrap();
    assert_eq!(stored_edit(&read), None);
    let again = crate::flm::write(&read).unwrap();
    assert!(again.windows(4).any(|w| w == b"HDWp"));
}

/// QUALITY of a track: in its own chunk, only when it is not full.
#[test]
fn a_tracks_quality_survives_a_file() {
    use honeydew_audio::instrument::Quality;
    let mut song = Song::default();
    song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
    let plain = crate::flm::write(&song).unwrap();
    assert!(!plain.windows(4).any(|w| w == b"HDQu"));
    assert!(!song.eases());
    song.channels[1].file.quality = Quality::Low;
    let read = crate::flm::read(&crate::flm::write(&song).unwrap()).unwrap();
    assert_eq!(read.channels[1].file.quality, Quality::Low);
    assert!(read.eases());
    // A frozen track does not hang on it: it was rendered in full.
    let seal = song.seal(1);
    song.full_quality();
    assert_eq!((song.seal(1), song.eases()), (seal, false));
}

/// The lanes of an audio clip come back, each with what was done to it, with the plan and its takes. A clip without any
/// writes none of it, and an app that does not know them reads the clip as it was.
#[test]
fn the_lanes_of_a_clip_survive_a_save_and_a_reload() {
    use crate::song::comp::{Comp, Pattern};
    let (mut song, edit) = sliced_song();
    let plain = crate::flm::write(&song).unwrap();
    let ours = [b"HDCm", b"HDLa"];
    let known = |bytes: &[u8]| {
        bytes
            .windows(4)
            .filter(|w| ours.iter().any(|o| w == *o))
            .count()
    };
    assert_eq!(known(&plain), 0);
    let old = crate::flm::read(&plain).unwrap();
    let slot = |song: &Song| (song.channels[1].lanes[0].clips[0].file.sample.clone()).unwrap();
    assert!(slot(&old).file.comp.is_none());
    let mut b = (*slot(&song)).clone();
    b.name = "answer".into();
    (b.file.stretch_mode, b.file.stretch_ratio) = (1, 1.25);
    b.params[0] = 0.5;
    let mut comp = Comp::new(b.clone(), Pattern::Trade.plan(2, &[]));
    comp.add(SamplerSlot {
        name: "third".into(),
        ..SamplerSlot::default()
    });
    assert!(comp.throw(4) && comp.keep() && comp.throw(5));
    comp.picked = 1;
    let sample = song.channels[1].lanes[0].clips[0].file.sample.as_mut();
    sample.unwrap().file.comp = Some(Box::new(comp.clone()));
    let bytes = crate::flm::write(&song).unwrap();
    assert_eq!(known(&bytes), 3);
    let read = crate::flm::read(&bytes).unwrap();
    let back = slot(&read).file.comp.clone().unwrap();
    assert_eq!((&back.plan, &back.takes), (&comp.plan, &comp.takes));
    assert_eq!((back.picked, back.now, back.next), (1, comp.now, comp.next));
    assert_eq!(back.lanes[0].file.edit.as_deref(), Some(&edit));
    assert_eq!(back.lanes[0].params, b.params);
    assert_eq!(back.lanes[0].file.stretch_ratio, 1.25);
    assert_eq!(back.lanes[1].name, "third");
    // What is read is written as it was: lane for lane, whatever a reader fills in the first time.
    let again = crate::flm::write(&read).unwrap();
    let twice = crate::flm::read(&again).unwrap();
    assert_eq!(slot(&twice).file.comp, slot(&read).file.comp);
    assert_eq!(known(&again), 3);
    assert!(crate::flm::write(&twice).unwrap() == again);
    // Of a later version the plan is not guessed at: A plays, and the other sounds are there.
    let mut later = bytes.clone();
    let at = later.windows(4).position(|w| w == b"HDCm").unwrap() + 8;
    later[at] = 9;
    let read = slot(&crate::flm::read(&later).unwrap());
    let comp = read.file.comp.as_ref().unwrap();
    assert_eq!(
        (comp.plan.len(), comp.plan[0].lane, comp.count()),
        (1, 0, 3)
    );
}
