//! The project reader: `.flm` / `.songtmpl` bytes → [`Song`].
//!
//! The fatal list fails the whole song, everything else is skipped or repaired, and the post-load fixups run. What it
//! repairs so that every song it returns can be saved again:
//! - the first channel is the master (id 0), and only it;
//! - channel ids that are missing, out of 0..=4095 or repeated get fresh ones (legacy files: 0..N−1);
//! - send buses below 1 or repeated, module ids below 2, above [`MAX_ID`] or repeated, and slot ids 0, above
//!   [`MAX_ID`] or repeated get fresh ones; every counter is raised above the ids it covers;
//! - a non-master channel without a `SEND` gets one to the master, a Drums channel without `RSMP` an empty kit;
//! - unknown chunks whose ids are not printable are dropped, and sample paths that are not app- or user-root
//!   shorthands are left empty.
//!
//! Memory: what the song holds is charged against a budget of [`BUDGET_BASE`] plus twice the file size (each item
//! pushed onto a `Vec` at twice its size, for the growth), so no input costs more than a few times its size
//! (strings are never longer than the bytes they come from).

use std::cmp::Ordering;
use std::collections::HashSet;
use std::mem::size_of;

use super::chunk::{
    Chunk, ChunkIter, ContentPath, ContentRoot, Cursor, FlmError, FlmErrorKind, MAGIC_CH01,
    MAGIC_CH02, MAGIC_CL01, MAGIC_CL02, MAGIC_DW01, MAGIC_RK01, MAGIC_SL01, MAGIC_SL02, MAGIC_SM01,
    MAGIC_TMPL, MAX_FILE_SIZE, Prefix, PrefixKind, file_chunks, text,
};
use crate::panels::cstm::settings_from_cstm;
use crate::params;
use crate::song::Section;
use crate::song::comp::{self, Comp, Part};
use crate::song::flips::{Flips, TAKES, Take};
use crate::song::mods::{
    MAX_NODES, MAX_SOURCES, MAX_STEPS, MAX_TARGETS, ModKind, ModSource, ModTarget,
};
use crate::song::plugin::{self, PluginParam, PluginRef};
use crate::song::points::{Shape, ShapeKind};
use crate::song::{
    AutomationTarget, CHANNEL_ID_LIMIT, Channel, ChannelKind, Clip, ClipFileState, DrumGrid,
    DrumKit, Event, KeyboardState, Lane, LaneKind, MetaState, MidiSend, Modulation, ModuleInstance,
    PPQ, PadCycle, Raw, RawChunk, SamplerSlot, SendState, Song, SynthKind, TimeSig,
};
use honeydew_audio::clip_edit::{ClipEdit, MAX_ITEMS, Pin, Slice, WarpMode};
use honeydew_audio::dwp::Cstm;

/// The memory every file may use whatever its size.
pub const BUDGET_BASE: usize = 64 << 20;
/// Module, slot and clip ids and their counters stay at or below this, so a counter + 1 never overflows.
pub const MAX_ID: u32 = 1 << 24;
/// Channel ids run 0..=4095, so no song has more channels.
const MAX_CHANNELS: usize = 4096;

/// [`read_with_notices`] without the notices.
pub fn read(bytes: &[u8]) -> Result<Song, FlmError> {
    read_with_notices(bytes).map(|(song, _)| song)
}

/// Reads a project, and the notices to show once it is open ("Missing rack for Channel #N skipped", N counting the
/// `CHNL`s from 1). Fails on the fatal list, on a file over the size limits, and on a file that would cost more
/// memory than its budget.
pub fn read_with_notices(bytes: &[u8]) -> Result<(Song, Vec<String>), FlmError> {
    let mut reader = Reader {
        budget: BUDGET_BASE.saturating_add(bytes.len().saturating_mul(2)),
        notices: Vec::new(),
    };
    let mut song = reader.song(bytes)?;
    song.seal_frozen();
    Ok((song, reader.notices))
}

/// Reads a module preset, `.flmpst`: an `RMOd` body without its prefix, whose `HEAD` names the module type. With
/// `into`, it reads as a module of that type, as a song's module does: a `HEAD` of another type fails, but a legacy
/// Reverb (12) reads into a Reverb v2 (32) by param name ([`preset_fits`]). The module has instance id 0: the rack it
/// goes into gives it one. Fails as a song's module does, without a `HEAD`, and over the size limits.
///
/// A legacy MiniSynth `.flms` or GMSynth `.flgsynth` (told by its magic, [`super::read_flms`],
/// [`super::read_flgsynth`]) reads as its module's preset, and fails `into` any other type.
pub fn read_preset(bytes: &[u8], into: Option<u16>) -> Result<ModuleInstance, FlmError> {
    const PATH: &str = "FLMPST";
    if let Some(module) = super::legacy::read(bytes) {
        let module = module?;
        if into.is_some_and(|into| into != module.type_id) {
            return Err(FlmError::new(PATH, FlmErrorKind::BadValue));
        }
        return Ok(module);
    }
    let mut reader = Reader::for_file(bytes, PATH)?;
    let head = head_type(bytes).ok_or_else(|| FlmError::new(PATH, FlmErrorKind::MissingChunk))?;
    let file_type = into.map_or(head, u32::from);
    // The prefix a rack's `RMOd` has: the type, and instance id 0.
    let payload = [&file_type.to_le_bytes()[..], &[0; 4], bytes].concat();
    let chunk = Chunk {
        id: *b"RMOd",
        payload: &payload,
        path: PATH.into(),
    };
    let mut module = reader.module(&chunk)?.1;
    if module.type_id == honeydew_audio::sting::STING {
        honeydew_audio::sting::settle(&mut module.params);
    }
    Ok(module)
}

/// Whether the module preset `bytes` reads into a module of type `type_id` ([`read_preset`]): its `HEAD` names that
/// type, or a legacy Reverb (12) for a Reverb v2 (32). Only the `HEAD` is looked at; a legacy `.flms` or `.flgsynth`
/// fits its own module by its magic, and so does a DW Sampler program (`.dwp`), which its own loader takes.
pub fn preset_fits(bytes: &[u8], type_id: u16) -> bool {
    if bytes.starts_with(b"DwPr") {
        return type_id == 1;
    }
    match super::legacy::legacy_type(bytes) {
        Some(legacy) => legacy == type_id,
        None => head_type(bytes).is_some_and(|head| fits(head, type_id.into())),
    }
}

/// The module type the preset `bytes` loads into ([`read_preset`] with no `into`): a DW Sampler program's (1), a legacy
/// `.flms` or `.flgsynth`'s by its magic, else the one its `HEAD` names. `None` for none of those.
pub fn preset_type(bytes: &[u8]) -> Option<u16> {
    if bytes.starts_with(b"DwPr") {
        return Some(1);
    }
    super::legacy::legacy_type(bytes).or_else(|| u16::try_from(head_type(bytes)?).ok())
}

/// The module type a module preset's `HEAD` names.
fn head_type(bytes: &[u8]) -> Option<u32> {
    let head = ChunkIter::new(bytes, "")
        .map_while(Result::ok)
        .find(|c| c.id == *b"HEAD")?;
    Some(u32::from_le_bytes(head.payload.get(..4)?.try_into().ok()?))
}

/// A module of type `head` (its `HEAD`) reads into a module of type `into` (its prefix): the same type, or a legacy
/// Reverb into a Reverb v2.
fn fits(head: u32, into: u32) -> bool {
    head == into || (into == 32 && head == 12)
}

/// Reads a drum kit template, `.tmpl`: `"LPMT" [PADS(22)] slot*`, the slots `SMPl` or legacy `SMPL` as in an
/// `RSMP`, each on the pad its `MAIN` pad index names. The slots keep the file's ids (fresh ones for missing or
/// repeated ids) and the counter covers them. Fails as a song's kit does, on another magic, and over the size
/// limits.
pub fn read_drumset(bytes: &[u8]) -> Result<DrumKit, FlmError> {
    const PATH: &str = "TMPL";
    let mut reader = Reader::for_file(bytes, PATH)?;
    Cursor::new(bytes, PATH).expect_magic(MAGIC_TMPL)?;
    // The `RSMP` of the same chunks, with lastSlotId 0: the slots' ids set the counter.
    let payload = [&MAGIC_SM01[..], &[0; 4], &bytes[4..]].concat();
    let chunk = Chunk {
        id: *b"RSMP",
        payload: &payload,
        path: PATH.into(),
    };
    Ok(reader.kit(&chunk)?.0)
}

/// A plugin module's `PLUG` (`flm::write`), without its state.
fn plugin_ref(chunk: &Chunk<'_>) -> Result<PluginRef, FlmError> {
    let mut reader = chunk.reader();
    let mut texts = [(); 4].map(|_| String::new());
    for value in &mut texts {
        *value = text(reader.vstr16()?);
    }
    let [format, id, name, vendor] = texts;
    let path = text(reader.vstr32()?);
    let count = reader.u32()? as usize;
    // Each param takes at least 10 bytes: a count past what is left is broken.
    if count > reader.remaining() / 10 {
        return Err(FlmError::new(&chunk.path, FlmErrorKind::BadValue));
    }
    let mut params = Vec::with_capacity(count);
    for _ in 0..count {
        let id = reader.u32()?;
        let default = reader.f32()?;
        params.push(PluginParam {
            id,
            default,
            name: text(reader.vstr16()?),
        });
    }
    Ok(PluginRef {
        format,
        id,
        name,
        vendor,
        path,
        params,
        ..PluginRef::default()
    })
}

/// Reads a rack preset, `.flmrack`: its modules in chain order. Their ids are the saving rack's, so each takes a
/// fresh one after `last_instance_id`, the counter of the rack they go into, which then covers them. A file that fails
/// (as a song's module does, or over the size limits) leaves the counter as it was.
pub fn read_rack(
    bytes: &[u8],
    last_instance_id: &mut i32,
) -> Result<Vec<ModuleInstance>, FlmError> {
    const PATH: &str = "FLMRACK";
    let mut reader = Reader::for_file(bytes, PATH)?;
    let mut last = *last_instance_id;
    let mut modules = Vec::new();
    let mut plugins = Vec::new();
    for chunk in ChunkIter::new(bytes, PATH) {
        let chunk = chunk?;
        if chunk.id == *b"HDPm" {
            plugins.extend(reader.plugin_module(&chunk)?);
        } else if matches!(&chunk.id, b"RMOd" | b"RMOD") {
            modules.push(reader.module(&chunk)?.1);
        }
    }
    // The plugin modules back at their places in the chain.
    plugins.sort_by_key(|&(position, ..)| position);
    for (position, _, module) in plugins {
        modules.insert(position.min(modules.len()), module);
    }
    for module in &mut modules {
        // Ids are ≥ 2 and at most MAX_ID.
        last = last.clamp(1, MAX_ID as i32) + 1;
        if last > MAX_ID as i32 {
            return Err(FlmError::new(PATH, FlmErrorKind::TooLarge));
        }
        module.instance_id = last;
        // Its sidechain named a channel of the song the rack was saved from.
        module.sidechain = None;
        module.fixed = false;
        if module.type_id == honeydew_audio::sting::STING {
            honeydew_audio::sting::settle(&mut module.params);
        }
    }
    *last_instance_id = last;
    Ok(modules)
}

/// The first id of the modules that are ours.
const OURS: u16 = 1000;

/// `Ok` when module `type_id` may carry the `CSTM` `payload` (the allowed modules, their minimum sizes, DirectWave's
/// magic and ZONE sizes). The writer checks the same.
pub(super) fn check_cstm(type_id: u16, payload: &[u8], path: &str) -> Result<(), FlmError> {
    // Of our own modules (from 1000 on) any may: one that was missing in a list here kept every song with it from being
    // written, and what the app keeps for the next start with it (30.12.).
    let ours = type_id >= OURS && crate::params::module_spec(type_id).is_some();
    if !ours && !matches!(type_id, 1 | 2 | 16 | 24 | 25 | 26 | 33 | 39 | 45 | 52) {
        return Err(FlmError::new(path, FlmErrorKind::BadValue));
    }
    let minimum = match type_id {
        1 => 4,
        2 => 8,
        24 => 16,
        26 => 128,
        _ => 0,
    };
    if payload.len() < minimum {
        return Err(FlmError::new(path, FlmErrorKind::TooShort));
    }
    if type_id == 1 {
        let mut reader = Cursor::new(payload, path);
        reader.expect_magic(MAGIC_DW01)?;
        for item in ChunkIter::new(reader.rest(), path) {
            let item = item?;
            if item.id == *b"ZONE" && item.payload.len() < 1065 {
                return Err(FlmError::new(&item.path, FlmErrorKind::TooShort));
            }
        }
    }
    Ok(())
}

/// Decodes an `EVN2` payload of a lane of `kind` whose `DESc` param is `file_param`, sorted by position.
/// Short or empty payloads give no events. Each event is charged to `budget`; `None` when it runs out.
pub(super) fn decode_events(
    payload: &[u8],
    kind: LaneKind,
    file_param: i32,
    budget: &mut usize,
) -> Option<Vec<Event>> {
    let mut reader = Cursor::new(payload, "");
    let Ok(size) = reader.u16().map(usize::from) else {
        return Some(Vec::new());
    };
    if size == 0 {
        return Some(Vec::new());
    }
    let count = reader.remaining() / size;
    *budget = budget.checked_sub(count.checked_mul(size_of::<Event>())?)?;
    let mut events = Vec::with_capacity(count);
    // The control-point sign: a control point's key is +(param + 1), which is negative for −2 and −3. With
    // param −1 the key is 0 and carries no sign: every point is a control point.
    let control_sign = i64::from(file_param) + 1 > 0;
    let unsigned = file_param == -1;
    for record in reader.rest().chunks_exact(size) {
        let mut item = Cursor::new(record, "");
        let pos = item.u32_or(0);
        let len_beats = item.f64_or(0.0);
        let key = item.i16_or(0);
        let a = item.u8_or(Event::DEFAULT_VELOCITY);
        let b = item.u8_or(Event::DEFAULT_PAN);
        let value = item.u16_or(Event::DEFAULT_PITCH);
        let repeat = item.u8_or(0);
        let at19 = item.u8_or(0);
        let slide = at19 != 0;
        events.push(match kind {
            LaneKind::Notes => Event::Note {
                pos,
                len_beats,
                key: key.clamp(0, 127) as u8,
                velocity: a,
                pan: b,
                slide,
            },
            LaneKind::Drums => Event::Drum {
                pos,
                len_beats,
                pad: key.clamp(0, 255) as u8,
                velocity: a,
                pan: b,
                value,
                repeat,
                // A drum record's @19 holds 100 − the chance; a file that never wrote it holds 0.
                chance: Event::ALWAYS - at19.min(Event::ALWAYS),
            },
            LaneKind::Automation => Event::Automation {
                pos,
                value: f32::from(value) / 65535.0,
                control: unsigned || (key > 0) == control_sign,
            },
            LaneKind::Audio => Event::Envelope {
                pos,
                env_param: (i32::from(key).abs() - 1) as i16,
                value: f32::from(value) / 65535.0,
                control: key > 0,
            },
        });
    }
    // Re-sorted by position, equal positions in file order. A stable sort takes scratch of half the events.
    if !events.is_sorted_by_key(Event::pos) {
        *budget = budget.checked_sub(count / 2 * size_of::<Event>())?;
        events.sort_by_key(Event::pos);
    }
    Some(events)
}

struct Reader {
    /// Bytes the song may still take.
    budget: usize,
    notices: Vec<String>,
}

/// A rack read, before its channel is paired and placed.
struct RackRead {
    kind: u32,
    channel: Channel,
    path: String,
    /// `CHHD` @1028.
    row: f64,
    /// `CHHD` base name: names the channel kind in our files ("<kind label> <id>").
    base_name: String,
    /// The kit's `MAIN@4` pad indexes in slot order, when they are not 0, 1, 2 …: drum hits are re-keyed by them.
    pads: Vec<f64>,
}

impl Reader {
    /// A reader for a preset file of `bytes`, with the budget a song of that size has.
    fn for_file(bytes: &[u8], path: &str) -> Result<Self, FlmError> {
        if bytes.len() > MAX_FILE_SIZE {
            return Err(FlmError::new(path, FlmErrorKind::TooLarge));
        }
        Ok(Self {
            budget: BUDGET_BASE.saturating_add(bytes.len().saturating_mul(2)),
            notices: Vec::new(),
        })
    }

    fn charge(&mut self, bytes: usize, path: &str) -> Result<(), FlmError> {
        self.budget = (self.budget.checked_sub(bytes))
            .ok_or_else(|| FlmError::new(path, FlmErrorKind::TooLarge))?;
        Ok(())
    }

    /// Keeps an unknown chunk, unless its id could not be written back.
    fn unknown(&mut self, chunk: &Chunk<'_>, into: &mut Vec<RawChunk>) -> Result<(), FlmError> {
        if !chunk.id.iter().all(|byte| (0x20..=0x7e).contains(byte)) {
            return Ok(());
        }
        self.charge(2 * size_of::<RawChunk>() + chunk.payload.len(), &chunk.path)?;
        into.push(RawChunk {
            id: chunk.id,
            payload: chunk.payload.to_vec(),
        });
        Ok(())
    }

    fn song(&mut self, bytes: &[u8]) -> Result<Song, FlmError> {
        let mut song = Song {
            tempo_bpm: 120.0,
            channels: Vec::new(),
            ..Song::default()
        };
        // An absent @353 is 0.
        song.file.play_truncated_notes = false;
        let mut next_channel_id = None;
        let mut racks = Vec::new();
        let mut chnls = Vec::new();
        for chunk in file_chunks(bytes)? {
            let chunk = chunk?;
            match &chunk.id {
                b"HEAD" => next_channel_id = head(&chunk, &mut song)?,
                b"TDIV" => {
                    let Some((&[subdivision, beats_per_bar], extra)) =
                        chunk.payload.split_first_chunk()
                    else {
                        return Err(FlmError::new(&chunk.path, FlmErrorKind::TooShort));
                    };
                    song.time_sig = TimeSig {
                        subdivision,
                        beats_per_bar,
                    };
                    song.file.time_sig_extra = extra.to_vec();
                }
                b"META" => song.file.meta = meta(chunk.payload),
                // A broken KEYB is only logged.
                b"KEYB" => song.file.keyboard = keyboard(&chunk).unwrap_or_default(),
                b"RACK" => {
                    if racks.len() >= MAX_CHANNELS {
                        return Err(FlmError::new(&chunk.path, FlmErrorKind::TooLarge));
                    }
                    racks.push(self.rack(&chunk)?);
                }
                b"CHNL" => {
                    self.charge(2 * size_of::<Chunk>() + chunk.path.len(), &chunk.path)?;
                    chnls.push(chunk);
                }
                b"HDVb" => {
                    self.charge(chunk.payload.len(), &chunk.path)?;
                    let versions = std::sync::Arc::make_mut(&mut song.file.versions);
                    if crate::versions::read(chunk.payload, &chunk.path, versions).is_err() {
                        self.unknown(&chunk, &mut song.file.unknown_chunks)?;
                    }
                }
                b"HDSe" => {
                    self.charge(2 * size_of::<Section>() + chunk.payload.len(), &chunk.path)?;
                    match section(&chunk) {
                        Some(section) => song.sections.push(section),
                        None => self.unknown(&chunk, &mut song.file.unknown_chunks)?,
                    }
                }
                // A track group (Tag 15, `flm::write`); a short one is kept as unknown.
                b"HDGr" => {
                    self.charge(
                        chunk.payload.len() + size_of::<crate::song::TrackGroup>(),
                        &chunk.path,
                    )?;
                    match group(&chunk) {
                        Some(group) => song.groups.push(group),
                        None => self.unknown(&chunk, &mut song.file.unknown_chunks)?,
                    }
                }
                // The project sample rate (PR #87, `flm::write`): a rate it does not offer is kept as unknown.
                b"HDSR" => match <[u8; 4]>::try_from(chunk.payload).map(u32::from_le_bytes) {
                    Ok(rate) if crate::song::SAMPLE_RATES.contains(&rate) => {
                        song.sample_rate = rate
                    }
                    _ => self.unknown(&chunk, &mut song.file.unknown_chunks)?,
                },
                // PROJECT's tag fields (#139, `flm::write`): four `vstr32` texts, else kept as unknown.
                b"HDTg" => {
                    self.charge(chunk.payload.len(), &chunk.path)?;
                    let mut r = chunk.reader();
                    let mut field = || r.vstr32().ok().map(text);
                    match [field(), field(), field(), field()] {
                        [Some(album), Some(genre), Some(year), Some(comment)] => {
                            let meta = &mut song.file.meta;
                            (meta.album, meta.genre, meta.year, meta.comment) =
                                (album, genre, year, comment);
                        }
                        _ => self.unknown(&chunk, &mut song.file.unknown_chunks)?,
                    }
                }
                _ => self.unknown(&chunk, &mut song.file.unknown_chunks)?,
            }
        }
        // Channels sort by rack kind, equal kinds in file order; CHNL i pairs with the i-th.
        racks.sort_by_key(|rack: &RackRead| rack.kind);
        for (order, rack) in racks.iter_mut().enumerate() {
            rack.channel.file.rack_order = Raw(Some(order));
        }
        for (index, chunk) in chnls.iter().enumerate() {
            match racks.get_mut(index) {
                Some(rack) => {
                    (rack.row, rack.base_name) = self.channel(chunk, &mut rack.channel)?
                }
                None => {
                    (self.notices).push(format!("Missing rack for Channel #{} skipped", index + 1))
                }
            }
        }
        if racks.is_empty() {
            return Err(FlmError::new("FLM", FlmErrorKind::MissingChunk));
        }
        if let Some(rack) = racks.iter().find(|rack| rack.channel.lanes.is_empty()) {
            return Err(FlmError::new(&rack.path, FlmErrorKind::MissingChunk));
        }
        // Channel 0 is the master, and only it.
        for (index, rack) in racks.iter_mut().enumerate() {
            rack.kind = match (index, rack.kind) {
                (0, _) => 0,
                (_, 0) => 0x100,
                (_, kind) => kind,
            };
        }
        racks.sort_by_key(|rack| rack.kind);
        for rack in &mut racks {
            settle_channel(rack);
        }
        let legacy = next_channel_id.is_none();
        assign_channel_ids(&mut racks, next_channel_id);
        let rows: Vec<f64> = racks.iter().map(|rack| rack.row).collect();
        let mut channels: Vec<Channel> = racks.into_iter().map(|rack| rack.channel).collect();
        if legacy {
            legacy_routing(&mut channels);
        }
        settle_routing(&mut channels, &mut song.file.last_send_bus);
        let max_id = channels.iter().map(|c| c.id).max().unwrap_or(0);
        song.file.next_channel_id =
            (next_channel_id.unwrap_or(0).max(max_id + 1)).min(CHANNEL_ID_LIMIT);
        // The channels take their playlist order (CHHD @1028), the master first. Duplicate rows are renumbered (every
        // other channel at or after one moves down a row, in file order); that keeps the order of distinct rows and
        // puts equal ones in file order, which is what a stable sort does.
        let mut order: Vec<usize> = (0..channels.len()).collect();
        let row = |a: usize, b: usize| rows[a].partial_cmp(&rows[b]).unwrap_or(Ordering::Equal);
        order.sort_by(|&a, &b| (a != 0).cmp(&(b != 0)).then(row(a, b)));
        // The master keeps channel index 0 and its own place among the rows (read first, it stays above an equal row).
        song.master_below = rows.first().and_then(|&master| {
            let above = order.iter().skip(1).rev().find(|&&c| rows[c] < master)?;
            Some(channels[*above].id)
        });
        let mut channels: Vec<Option<Channel>> = channels.into_iter().map(Some).collect();
        song.channels = order.iter().filter_map(|&i| channels[i].take()).collect();
        // A clip with no stored loop length gets the generic clip-update rule, as a new clip does: a MIDI import may
        // save clips it never updated, which would otherwise show nothing and play nothing.
        let bar = song.time_sig.bar_beats();
        let lanes = song.channels.iter_mut().flat_map(|c| &mut c.lanes);
        for clip in lanes.flat_map(|l| &mut l.clips) {
            if clip.loop_ticks().is_none() {
                clip.fit_loop(bar);
            }
        }
        settle_stings(&mut song.channels);
        // The track groups hold their invariants (Tag 15): a hand-made or damaged `HDGr` never breaks the playlist.
        song.normalize_groups();
        Ok(song)
    }

    fn rack(&mut self, chunk: &Chunk<'_>) -> Result<RackRead, FlmError> {
        let (prefix, children) = chunk.container_expect(PrefixKind::U32Magic, &[MAGIC_RK01])?;
        let Prefix::U32Magic(kind, _) = prefix else {
            return Err(FlmError::new(&chunk.path, FlmErrorKind::BadValue));
        };
        self.charge(2 * size_of::<Channel>(), &chunk.path)?;
        // The kind is set once the channel is read (a Drums `Channel::new` would bring the default kit).
        let mut channel = Channel::new(String::new(), ChannelKind::Instrument, 0.6);
        channel.lanes.clear();
        let mut module_ids = Vec::new();
        let mut plugins = Vec::new();
        let mut pads = Vec::new();
        for child in children {
            let child = child?;
            match &child.id {
                b"RHED" => {
                    if child.payload.len() < 16 {
                        return Err(FlmError::new(&child.path, FlmErrorKind::TooShort));
                    }
                    let mut reader = child.reader();
                    reader.i32()?;
                    channel.rack.last_instance_id = reader.i32()?;
                    channel.bus_id = reader.i32()?;
                    channel.output_bus = reader.i32()?;
                    channel.file.rack_header_extra = reader.rest().to_vec();
                }
                b"RPRM" => {
                    if child.payload.len() < 24 {
                        return Err(FlmError::new(&child.path, FlmErrorKind::TooShort));
                    }
                    let mut reader = child.reader();
                    for value in &mut channel.params.0 {
                        *value = reader.f32()?;
                    }
                    channel.file.params_extra = reader.rest().to_vec();
                }
                b"CCLK" => channel.file.cc_links = child.payload.to_vec(),
                b"RSMP" => {
                    let (kit, kit_pads) = self.kit(&child)?;
                    channel.drum_kit = Some(kit);
                    let identity = kit_pads.iter().enumerate().all(|(i, &pad)| pad == i as f64);
                    pads = if identity { Vec::new() } else { kit_pads };
                }
                b"RMOd" | b"RMOD" => {
                    let (id, module) = self.module(&child)?;
                    module_ids.push(id);
                    channel.rack.modules.push(module);
                }
                b"HDPm" => plugins.extend(self.plugin_module(&child)?),
                _ => self.unknown(&child, &mut channel.file.rack_unknown_chunks)?,
            }
        }
        // The plugin modules back at their places in the chain.
        plugins.sort_by_key(|&(position, ..)| position);
        for (position, id, module) in plugins {
            let at = position.min(module_ids.len());
            module_ids.insert(at, id);
            channel.rack.modules.insert(at, module);
        }
        // Module ids are ≥ 2 and unique; the counter covers them.
        let rack = &mut channel.rack;
        let valid = |id: u32| (2..=MAX_ID).contains(&id);
        let max = module_ids
            .iter()
            .copied()
            .filter(|&id| valid(id))
            .max()
            .unwrap_or(0);
        rack.last_instance_id = (rack.last_instance_id.clamp(1, MAX_ID as i32)).max(max as i32);
        let mut used = HashSet::new();
        for (module, id) in rack.modules.iter_mut().zip(module_ids) {
            if valid(id) && used.insert(id) {
                module.instance_id = id as i32;
            } else {
                rack.last_instance_id += 1;
                module.instance_id = rack.last_instance_id;
            }
        }
        rack.settle_eq();
        Ok(RackRead {
            kind,
            channel,
            path: chunk.path.clone(),
            row: 0.0,
            base_name: String::new(),
            pads,
        })
    }

    /// An `RSMP`, and its slots' `MAIN@4` pad indexes in slot order.
    fn kit(&mut self, chunk: &Chunk<'_>) -> Result<(DrumKit, Vec<f64>), FlmError> {
        let (prefix, children) = chunk.container_expect(PrefixKind::MagicU32, &[MAGIC_SM01])?;
        let Prefix::MagicU32(_, last_slot_id) = prefix else {
            return Err(FlmError::new(&chunk.path, FlmErrorKind::BadValue));
        };
        let mut kit = DrumKit::default();
        let mut slots = Vec::new();
        for child in children {
            let child = child?;
            match &child.id {
                b"PADS" => {
                    let Some((pads, _)) = child.payload.split_first_chunk() else {
                        return Err(FlmError::new(&child.path, FlmErrorKind::TooShort));
                    };
                    kit.file.pads = *pads;
                }
                b"SMPl" | b"SMPL" => slots.push(self.slot(&child)?),
                _ => self.unknown(&child, &mut kit.file.unknown_chunks)?,
            }
        }
        // Slot ids are ≥ 1, unique in the kit and ≤ lastSlotId; the first in file order keeps its id.
        let valid = |id: u32| (1..=MAX_ID).contains(&id);
        let max = (slots.iter())
            .map(|(_, s)| s.file.id)
            .filter(|&id| valid(id))
            .max()
            .unwrap_or(0);
        kit.file.last_slot_id = last_slot_id.min(MAX_ID).max(max);
        let mut used = HashSet::new();
        for (_, slot) in &mut slots {
            if !(valid(slot.file.id) && used.insert(slot.file.id)) {
                kit.file.last_slot_id += 1;
                slot.file.id = kit.file.last_slot_id;
            }
            // A pad's stretch mode is on exactly when its ratio is not 1, which is what the writer
            // saves, whatever mode the file held (`raw_stretch_state` keeps the file's, so a record that differs is
            // rewritten).
            slot.file.stretch_mode = u8::from(slot.file.stretch_ratio != 1.0);
        }
        // A slot sits on the pad its `MAIN` pad index names: slot i on pad i.
        slots.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (pads, slots) = slots.into_iter().unzip();
        kit.slots = slots;
        Ok((kit, pads))
    }

    /// A slot and its `MAIN` pad index.
    fn slot(&mut self, chunk: &Chunk<'_>) -> Result<(f64, SamplerSlot), FlmError> {
        self.slot_or_lane(chunk, false)
    }

    /// `lane`: it is another lane of an audio clip, which has none of its own.
    fn slot_or_lane(
        &mut self,
        chunk: &Chunk<'_>,
        lane: bool,
    ) -> Result<(f64, SamplerSlot), FlmError> {
        let (mut comp, mut lanes) = (None, Vec::new());
        let (prefix, children) =
            chunk.container_expect(PrefixKind::Magic, &[MAGIC_SL02, MAGIC_SL01])?;
        self.charge(2 * size_of::<SamplerSlot>(), &chunk.path)?;
        let mut slot = SamplerSlot::default();
        let mut pad_index = -1.0;
        let (mut has_main, mut has_link) = (false, false);
        let (mut strc, mut str1) = (None, None);
        for child in children {
            let child = child?;
            match &child.id {
                b"MAIN" => {
                    if child.payload.len() < 1036 {
                        return Err(FlmError::new(&child.path, FlmErrorKind::TooShort));
                    }
                    has_main = true;
                    let mut reader = child.reader();
                    reader.i32()?;
                    pad_index = reader.f64()?;
                    slot.name = reader.char::<512>()?;
                    slot.folder = reader.char::<512>()?.replace('\\', "/");
                    slot.file.reverse = reader.u8_or(0) != 0;
                    slot.file.beat_offset = reader.f64_or(0.0);
                    slot.file.beat_offset_control = reader.f32_or(0.5);
                    slot.cut_group = reader.u8_or(0);
                    slot.file.overlapping_voices = reader.u8_or(1) != 0;
                    let mut name = reader.clone();
                    if let Ok(custom) = name.vstr16() {
                        slot.file.custom_pad_name = text(custom);
                        reader = name;
                    }
                    slot.file.main_extra = reader.rest().to_vec();
                }
                b"LINk" => {
                    if child.payload.len() < 4 {
                        return Err(FlmError::new(&child.path, FlmErrorKind::TooShort));
                    }
                    has_link = true;
                    let mut reader = child.reader();
                    slot.file.id = reader.u32()?;
                    slot.file.output_bus = reader.i32_or(-1);
                    slot.file.midi_key = reader.u16_or(u16::MAX);
                    slot.file.send_target = reader.i32_or(-1);
                    slot.file.link_extra = reader.rest().to_vec();
                }
                b"STRC" | b"STR1" => {
                    if child.payload.len() < 17 {
                        return Err(FlmError::new(&child.path, FlmErrorKind::TooShort));
                    }
                    let mut reader = child.reader();
                    let state = (reader.u8()?, reader.f64()?, reader.f64()?);
                    if child.id == *b"STR1" {
                        str1 = Some(state);
                        slot.file.raw_str1 = Raw(Some(child.payload.to_vec()));
                    } else {
                        strc = Some(state);
                        slot.file.raw_strc = Raw(Some(child.payload.to_vec()));
                    }
                }
                b"PTH1" => slot.file.path = child.reader().content_path16().ok().filter(writable),
                b"PATH" => {
                    slot.file.path = child.reader().content_path::<2048>().ok().filter(writable)
                }
                b"HDCl" => match <[u8; 3]>::try_from(child.payload) {
                    Ok(color) => slot.file.lane_color = Some(color),
                    Err(_) => self.unknown(&child, &mut slot.file.unknown_chunks)?,
                },
                b"HDCv" => match curves(&child) {
                    Some(curves) => slot.file.curves = curves,
                    None => self.unknown(&child, &mut slot.file.unknown_chunks)?,
                },
                b"HDWp" => match clip_edit(child.reader()) {
                    Some(edit) => {
                        self.charge(child.payload.len(), &child.path)?;
                        slot.file.edit = Some(Box::new(edit));
                    }
                    None => self.unknown(&child, &mut slot.file.unknown_chunks)?,
                },
                b"HDFl" => match flips(&child) {
                    Some(flips) => {
                        self.charge(child.payload.len(), &child.path)?;
                        slot.file.flips = Some(Box::new(flips));
                    }
                    None => self.unknown(&child, &mut slot.file.unknown_chunks)?,
                },
                b"HDCm" if !lane => match who_plays(&child) {
                    Some(plays) => {
                        self.charge(2 * child.payload.len(), &child.path)?;
                        comp = Some(plays);
                    }
                    None => self.unknown(&child, &mut slot.file.unknown_chunks)?,
                },
                b"HDLa" if !lane && lanes.len() + 1 < comp::LANES => {
                    lanes.push(self.slot_or_lane(&child, true)?.1)
                }
                b"PRST" => {
                    let mut reader = child.reader();
                    if let (Ok(path), Ok(provenance)) = (reader.vstr32(), reader.vstr32()) {
                        slot.file.preset_path = text(path);
                        slot.file.provenance = text(provenance);
                    }
                }
                b"PRMS" => {
                    let mut reader = child.reader();
                    for value in slot.params.iter_mut().take(child.payload.len() / 4) {
                        *value = reader.f32()?;
                    }
                }
                _ => self.unknown(&child, &mut slot.file.unknown_chunks)?,
            }
        }
        // A slot needs its MAIN and (in the v2 layout) its LINk id.
        if !has_main || (!has_link && prefix == Prefix::Magic(MAGIC_SL02)) {
            return Err(FlmError::new(&chunk.path, FlmErrorKind::MissingChunk));
        }
        if let Some(flips) = slot.file.flips.as_mut().filter(|f| f.now.is_none()) {
            flips.find(slot.file.edit.as_ref().map_or(&[], |e| &e.slices));
        }
        if !lanes.is_empty() {
            // Lanes without a plan that is known are there, and A plays.
            let mut comp = comp.unwrap_or_else(|| Comp::new(SamplerSlot::default(), Vec::new()));
            comp.lanes = lanes;
            let count = comp.count();
            comp.picked = comp.picked.min(count - 1);
            comp::mend(&mut comp.plan, count);
            (comp.takes.iter_mut().flatten()).for_each(|t| comp::mend(&mut t.plan, count));
            slot.file.comp = Some(Box::new(comp));
        }
        // STR1 wins; STRC alone forces mode 1 and rounds the pitch ratio to semitones.
        let state = str1.or_else(|| {
            strc.map(|(_, ratio, pitch)| {
                // A pitch of 0 or less has no finite log.
                let semitones = Some((12.0 * pitch.log2()).round()).filter(|s| s.is_finite());
                (1, ratio, semitones.unwrap_or(0.0))
            })
        });
        if let Some(state) = state {
            (
                slot.file.stretch_mode,
                slot.file.stretch_ratio,
                slot.file.pitch_semitones,
            ) = state;
            slot.file.raw_stretch_state = Raw(Some(state));
        }
        Ok((pad_index, slot))
    }

    /// A module and the instance id from its prefix (checked by the rack).
    fn module(&mut self, chunk: &Chunk<'_>) -> Result<(u32, ModuleInstance), FlmError> {
        let (prefix, mut children) = chunk.container(PrefixKind::TwoU32)?;
        let Prefix::TwoU32(file_type, instance_id) = prefix else {
            return Err(FlmError::new(&chunk.path, FlmErrorKind::BadValue));
        };
        let type_id = (u16::try_from(file_type).ok())
            .filter(|&id| params::module_spec(id).is_some())
            .ok_or_else(|| FlmError::new(&chunk.path, FlmErrorKind::BadValue))?;
        let mut module = ModuleInstance::new(type_id, 0);
        // The module, its params and its three default strings.
        let cost = 2 * size_of::<ModuleInstance>() + 4 * module.params.len() + 64;
        self.charge(cost, &chunk.path)?;
        let mut legacy_reverb = false;
        let mut saved_params = 0;
        for child in children.by_ref() {
            let child = child?;
            match &child.id {
                b"HEAD" => {
                    if child.payload.len() < 9 {
                        return Err(FlmError::new(&child.path, FlmErrorKind::TooShort));
                    }
                    let mut reader = child.reader();
                    let head_type = reader.u32()?;
                    legacy_reverb = head_type != file_type;
                    if !fits(head_type, file_type) {
                        return Err(FlmError::new(&child.path, FlmErrorKind::BadValue));
                    }
                    module.file.head_reserved = reader.u32()?;
                    module.file.head_enabled = reader.u8()?;
                    module.file.head_extra = reader.rest().to_vec();
                }
                b"DESC" => {
                    if child.payload.len() < 512 {
                        return Err(FlmError::new(&child.path, FlmErrorKind::TooShort));
                    }
                    let mut reader = child.reader();
                    module.file.category = reader.char::<256>()?.replace('\\', "/");
                    module.file.preset_name = reader.char::<256>()?;
                    // Then a vstr16 preset path, or u32 0 for none.
                    let mut path = reader.clone();
                    if child.payload.get(512..516) == Some(&[0; 4]) {
                        reader.skip(4)?;
                    } else if let Ok(bytes) = path.vstr16() {
                        module.file.preset_path = text(bytes);
                        reader = path;
                    }
                    module.file.desc_extra = reader.rest().to_vec();
                }
                // An unreadable PRST fails the song.
                b"PRST" => {
                    let mut reader = child.reader();
                    module.file.source_path = text(reader.vstr32()?);
                    module.file.provenance = text(reader.vstr32()?);
                }
                b"ADD1" => {
                    let Some((&[minimized, low, high], extra)) = child.payload.split_first_chunk()
                    else {
                        return Err(FlmError::new(&child.path, FlmErrorKind::TooShort));
                    };
                    module.minimized = minimized != 0;
                    (module.file.key_low, module.file.key_high) = key_range(low as i8, high as i8);
                    module.file.add1_extra = extra.to_vec();
                }
                b"PRMS" => {
                    let mut reader = child.reader();
                    let values: Vec<f32> = (0..child.payload.len() / 4)
                        .map_while(|_| reader.f32().ok())
                        .collect();
                    saved_params = values.len();
                    if legacy_reverb {
                        legacy_reverb_params(&mut module.params, &values);
                    } else if plugin::is_plugin(type_id) && !values.is_empty() {
                        // A plugin module's params are Enable and then the plugin's, as many as it has.
                        self.charge(4 * values.len(), &child.path)?;
                        module.params = values;
                    } else {
                        let saved = values.len();
                        // What the first Sting kept is spread over more params than there are now.
                        if type_id == honeydew_audio::sting::STING
                            && honeydew_audio::sting::is_first(&values)
                        {
                            honeydew_audio::sting::upgrade(&mut module.params, &values);
                            continue;
                        }
                        for (param, value) in module.params.iter_mut().zip(values) {
                            *param = value;
                        }
                        // Half Time's Length moved to a param of its own (GitHub #122).
                        if type_id == honeydew_audio::half_time::HALF_TIME {
                            honeydew_audio::half_time::upgrade(&mut module.params, saved);
                        }
                        if type_id == honeydew_audio::filter::FILTER {
                            honeydew_audio::filter::upgrade(&mut module.params, saved);
                        }
                        if type_id == honeydew_audio::wavetable_osc::WAVETABLE_OSC {
                            honeydew_audio::wavetable_osc::upgrade(&mut module.params, saved);
                        }
                        if type_id == honeydew_audio::sampler::SAMPLER {
                            honeydew_audio::sampler::upgrade(&mut module.params, saved);
                        }
                    }
                }
                b"SMPR" => {
                    let mut reader = child.reader();
                    for value in module.common.0.iter_mut().take(child.payload.len() / 4) {
                        *value = reader.f32()?;
                    }
                }
                b"CSTM" => {
                    check_cstm(type_id, child.payload, &child.path)?;
                    module.file.custom_data = Some(child.payload.to_vec());
                }
                // A GM Synth's or a Wavetable Osc's wavetable from a file (the osc keeps its one in slot 0); one that
                // does not read is skipped (the oscillator is silent).
                b"HDWt"
                    if type_id == 2 || type_id == honeydew_audio::wavetable_osc::WAVETABLE_OSC =>
                {
                    self.charge(child.payload.len(), &child.path)?;
                    if let Some((osc, table)) = table_chunk(child.payload) {
                        module.file.tables[osc] = Some(table);
                    }
                }
                b"PLUG" if plugin::is_plugin(type_id) => {
                    let state = module
                        .file
                        .plugin
                        .take()
                        .map(|p| p.state)
                        .unwrap_or_default();
                    let mut read = plugin_ref(&child)?;
                    self.charge(read.params.len() * size_of::<PluginParam>(), &child.path)?;
                    read.state = state;
                    module.file.plugin = Some(Box::new(read));
                }
                // Honeydew's own sidechain (`flm::write`).
                b"HDSc" => module.sidechain = child.reader().i32().ok(),
                b"HDEq" => module.fixed = true,
                b"PSTA" if plugin::is_plugin(type_id) => {
                    self.charge(child.payload.len(), &child.path)?;
                    let plugin = module.file.plugin.get_or_insert_default();
                    plugin.state = child.payload.into();
                }
                _ => self.unknown(&child, &mut module.file.unknown_chunks)?,
            }
        }
        // An Analyzer that had only its switch kept the rest in its blob.
        if type_id == honeydew_audio::analyzer::ANALYZER && saved_params <= 1 {
            let blob = module.file.custom_data.as_deref();
            let old = blob.and_then(|b| settings_from_cstm(type_id, b));
            if let Some(old) = old {
                honeydew_audio::analyzer::upgrade(&mut module.params, |n| old.get(&n).copied());
            }
        }
        // A DW Sampler's `PATh` floats are its Attack and Release init values, applied (with the params) once
        // its program loads, which needs the file (`panels::cstm::load_dw_program`); until then they are kept.
        if type_id == 1 {
            let blob = module.file.custom_data.as_deref().unwrap_or_default();
            module.keep_program_init(Cstm::read(blob).program.and_then(|p| p.init));
        }
        // Legacy RMOD: u8 minimized, i8 keyLow, i8 keyHigh after the chunks.
        if chunk.id == *b"RMOD" {
            let tail = children.remainder();
            module.minimized |= tail.first().is_some_and(|&minimized| minimized != 0);
            if let [_, low, high, ..] = *tail {
                (module.file.key_low, module.file.key_high) = key_range(low as i8, high as i8);
            }
        }
        Ok((instance_id, module))
    }

    /// An `HDPm` (`flm::write`): its position in the chain and its module (Honeydew's own type) with the instance id
    /// from its `RMOd`. `None` for a layout other than 1 or no `RMOd`, which is skipped as an unknown chunk would be.
    fn plugin_module(
        &mut self,
        chunk: &Chunk<'_>,
    ) -> Result<Option<(usize, u32, ModuleInstance)>, FlmError> {
        let (Prefix::TwoU32(position, 1), children) = chunk.container(PrefixKind::TwoU32)? else {
            return Ok(None);
        };
        for child in children {
            let child = child?;
            if child.id == *b"RMOd" {
                let (id, module) = self.module(&child)?;
                if plugin::is_own(module.type_id) {
                    return Ok(Some((position as usize, id, module)));
                }
            }
        }
        Ok(None)
    }

    /// Reads a `CHNL` into its rack's channel; returns its playlist row and base name.
    fn channel(
        &mut self,
        chunk: &Chunk<'_>,
        channel: &mut Channel,
    ) -> Result<(f64, String), FlmError> {
        let (_, children) =
            chunk.container_expect(PrefixKind::U32Magic, &[MAGIC_CH02, MAGIC_CH01])?;
        let (mut row, mut base_name) = (0.0, String::new());
        let mut targets = HashSet::new();
        // Audio clips' samples get slot ids after the kit's, in file order (CLSm).
        let mut next_slot = channel
            .drum_kit
            .as_ref()
            .map_or(0, |kit| kit.file.last_slot_id);
        for child in children {
            let child = child?;
            match &child.id {
                b"CHHD" => (row, base_name) = header(&child, channel)?,
                b"SEND" => {
                    let send = send(&child);
                    // A repeated target is ignored.
                    if targets.insert(send.target_channel_id) {
                        self.charge(2 * size_of::<SendState>(), &child.path)?;
                        channel.file.sends.push(send);
                    }
                }
                // An `HDTk` is the master's tempo lane (`flm::write`).
                b"TRKH" | b"HDTk" => {
                    if let Some(lane) = self.lane(&child, &mut next_slot)? {
                        channel.lanes.push(lane);
                    }
                }
                // Honeydew's own MIDI input (`flm::write`); what does not read is All.
                b"HDMi" => {
                    let mut reader = child.reader();
                    let input = &mut channel.file.midi_input;
                    let device = reader.vstr32().map(text).unwrap_or_default();
                    input.device = (!device.is_empty()).then_some(device);
                    let ch = reader.u32_or(0);
                    input.channel = (1..=16).contains(&ch).then(|| ch as u8 - 1);
                }
                // Honeydew's own MIDI sends (`flm::write`); a repeated target is ignored.
                b"HDMs" => {
                    let mut reader = child.reader();
                    let sends = &mut channel.file.midi_sends;
                    while let (Ok(id), Ok(on)) = (reader.i32(), reader.u32()) {
                        let send = MidiSend {
                            target_channel_id: id,
                            enabled: on != 0,
                        };
                        if !sends.iter().any(|s| s.target_channel_id == id) {
                            self.charge(size_of::<MidiSend>(), &child.path)?;
                            sends.push(send);
                        }
                    }
                }
                // Honeydew's own Modulator targets (`flm::write`): an `HDM2` has each one's page, an older `HDMd` has none
                // (page 0). A Modulator's page's repeated target is ignored.
                tag @ (b"HDMd" | b"HDM2") => {
                    let mut reader = child.reader();
                    let paged = tag == b"HDM2";
                    while let Ok(modulator) = reader.i32() {
                        let slot = if paged { reader.i32() } else { Ok(0) };
                        let (Ok(slot), Ok(id), Ok(instance_id), Ok(param)) =
                            (slot, reader.i32(), reader.i32(), reader.i32())
                        else {
                            break;
                        };
                        let slot = slot.clamp(0, 255) as u8;
                        let modulations = &mut channel.file.modulations;
                        if !modulations
                            .iter()
                            .any(|m| (m.modulator, m.slot) == (modulator, slot))
                        {
                            self.charge(size_of::<Modulation>(), &child.path)?;
                            modulations.push(Modulation {
                                modulator,
                                slot,
                                channel: id,
                                target: AutomationTarget { instance_id, param },
                            });
                        }
                    }
                }
                // Honeydew's own MOD bar (`flm::write`), as far as it reads.
                b"HDFz" => {
                    let clip = (child.children().filter_map(Result::ok)).find(|c| c.id == *b"CLIP");
                    if let Some(clip) = clip {
                        let clip = self.clip(&clip, LaneKind::Audio, 0, &mut next_slot)?;
                        // Sealed once the whole song is read.
                        channel.rack.frozen = Some(crate::song::freeze::Frozen {
                            clip: std::sync::Arc::new(clip),
                            seal: 0,
                        });
                    }
                }
                b"HDQu" => {
                    let number = child.reader().u32_or(0) as usize;
                    channel.file.quality = honeydew_audio::instrument::Quality::of(number);
                }
                b"HDMo" => {
                    let mut reader = child.reader();
                    let version = reader.u32_or(0);
                    if (1..=5).contains(&version) {
                        while channel.file.mods.len() < MAX_SOURCES
                            && let Some(source) = mod_source(&mut reader, version)
                        {
                            let size = size_of::<ModSource>()
                                + 4 * source.steps.len()
                                + 12 * source.nodes.len();
                            self.charge(size, &child.path)?;
                            channel.file.mods.push(source);
                        }
                    }
                }
                _ => self.unknown(&child, &mut channel.file.channel_unknown_chunks)?,
            }
        }
        if channel.lanes.is_empty() {
            return Err(FlmError::new(&chunk.path, FlmErrorKind::MissingChunk));
        }
        Ok((row, base_name))
    }

    /// `TRKH`; `None` (skipped) without a `DESc` or with an unknown lane kind. The first `DESc` is read first,
    /// then the clips as they come (none is held back unread).
    fn lane(&mut self, chunk: &Chunk<'_>, next_slot: &mut u32) -> Result<Option<Lane>, FlmError> {
        let Some(desc) = (chunk.children()).find_map(|c| c.ok().filter(|c| c.id == *b"DESc"))
        else {
            return Ok(None);
        };
        let Some((mut lane, file_param)) = self.desc(&desc)? else {
            return Ok(None);
        };
        let mut seen_desc = false;
        for child in chunk.children() {
            let child = child?;
            match &child.id {
                b"CLIP" => {
                    let clip = self.clip(&child, lane.kind, file_param, next_slot)?;
                    lane.clips.push(clip);
                }
                b"DESc" if !seen_desc => seen_desc = true,
                // A hidden track (`flm::write`).
                b"HDHd" => lane.hidden = true,
                // A collapsed track (`flm::write`).
                b"HDCo" => lane.collapsed = true,
                _ => self.unknown(&child, &mut lane.file.unknown_chunks)?,
            }
        }
        // Clips are sorted by start tick; the counter covers their ids.
        lane.clips.sort_by_key(|clip| clip.start_tick);
        let max = lane.clips.iter().map(|clip| clip.id).max().unwrap_or(0);
        lane.last_clip_id = lane.last_clip_id.max(max).min(MAX_ID);
        Ok(Some(lane))
    }

    /// `DESc`: the lane it describes and its file param; `None` for an unknown lane kind.
    fn desc(&mut self, chunk: &Chunk<'_>) -> Result<Option<(Lane, i32)>, FlmError> {
        if chunk.payload.len() < 1052 {
            return Err(FlmError::new(&chunk.path, FlmErrorKind::TooShort));
        }
        let kind = match chunk.payload[0] {
            0 => LaneKind::Notes,
            1 => LaneKind::Automation,
            2 => LaneKind::Audio,
            3 => LaneKind::Drums,
            _ => return Ok(None),
        };
        self.charge(2 * size_of::<Lane>(), &chunk.path)?;
        let mut reader = chunk.reader();
        reader.skip(1)?;
        let mut lane = Lane::new(kind);
        // @1: a drum lane's grid (any byte but 0 is a notes lane); other lanes keep it as read.
        match (kind, reader.u8()?) {
            (LaneKind::Drums, 0) => {}
            (LaneKind::Drums, _) => lane.grid = DrumGrid::Notes,
            (_, flag) => lane.file.flag = flag,
        }
        reader.u16()?;
        let instance_id = reader.i32()?;
        let file_param = reader.i32()?;
        lane.swing = reader.f64()?;
        lane.last_clip_id = reader.u32()?;
        lane.file.current_clip_id = reader.u32()?;
        lane.label = reader.char::<1024>()?;
        // Without the vstr32 (older files) the char name is the custom label.
        let mut custom = reader.clone();
        lane.file.custom_label = match custom.vstr32() {
            Ok(label) => {
                reader = custom;
                text(label)
            }
            Err(_) => lane.label.clone(),
        };
        lane.file.desc_extra = reader.rest().to_vec();
        if kind == LaneKind::Automation {
            let param = AutomationTarget::model_param(instance_id, file_param);
            lane.target = Some(AutomationTarget { instance_id, param });
        }
        Ok(Some((lane, file_param)))
    }

    fn clip(
        &mut self,
        chunk: &Chunk<'_>,
        kind: LaneKind,
        file_param: i32,
        next_slot: &mut u32,
    ) -> Result<Clip, FlmError> {
        let (prefix, children) =
            chunk.container_expect(PrefixKind::U32Magic, &[MAGIC_CL02, MAGIC_CL01])?;
        let Prefix::U32Magic(start_tick, _) = prefix else {
            return Err(FlmError::new(&chunk.path, FlmErrorKind::BadValue));
        };
        self.charge(2 * size_of::<Clip>(), &chunk.path)?;
        let mut clip = Clip {
            id: 0,
            start_tick,
            visible_len_beats: 0.0,
            loop_len_beats: 0.0,
            offset_beats: 0.0,
            events: Vec::new(),
            muted: false,
            file: ClipFileState::default(),
        };
        for child in children {
            let child = child?;
            match &child.id {
                // A visible length ≤ 0 stays: it means the source or loop length (`Clip::visible_ticks`).
                b"CLHd" => {
                    let mut reader = child.reader();
                    clip.visible_len_beats = reader.f64_or(0.0);
                    clip.loop_len_beats = reader.f64_or(0.0);
                    clip.offset_beats = reader.f64_or(0.0);
                    clip.id = reader.u32_or(0);
                    clip.file.source_len_beats = reader.f64_or(0.0);
                    clip.muted = reader.u8_or(0) != 0;
                    clip.file.header_extra = reader.rest().to_vec();
                }
                b"ZOOM" => {
                    let mut reader = child.reader();
                    for value in &mut clip.file.zoom {
                        *value = reader.f64_or(*value);
                    }
                }
                b"EVN2" => {
                    let path = &child.path;
                    clip.events = decode_events(child.payload, kind, file_param, &mut self.budget)
                        .ok_or_else(|| FlmError::new(path, FlmErrorKind::TooLarge))?;
                    // Kept only when encoding the events would not give the bytes back. The writer's records are
                    // 20 bytes, so other sizes never do: no trial encode for them (it would cost more than the
                    // payload for small records). For 20-byte ones the trial is transient and costs about 1.6–1.8×
                    // the payload (the encoded bytes, a vector of event references and its sort scratch).
                    let canonical = child.payload.starts_with(&20_u16.to_le_bytes())
                        && super::write::encode_events(&clip.events, kind, file_param).as_deref()
                            == Some(child.payload);
                    if !canonical {
                        self.charge(child.payload.len(), path)?;
                        clip.file.raw_events = Raw(Some(child.payload.to_vec()));
                    }
                }
                // Legacy: no record size, 20-byte records. Written back as EVN2.
                b"EVNT" => {
                    let mut payload = 20_u16.to_le_bytes().to_vec();
                    payload.extend_from_slice(child.payload);
                    clip.events = decode_events(&payload, kind, file_param, &mut self.budget)
                        .ok_or_else(|| FlmError::new(&child.path, FlmErrorKind::TooLarge))?;
                }
                b"HDSh" if matches!(kind, LaneKind::Automation | LaneKind::Audio) => {
                    self.charge(2 * child.payload.len(), &child.path)?;
                    clip.file.shapes = shapes(child.payload);
                }
                b"HDLp" if matches!(kind, LaneKind::Notes | LaneKind::Drums) => {
                    clip.file.loop_free = loop_free(child.payload);
                }
                b"HDLn" if kind == LaneKind::Drums => {
                    self.charge(2 * child.payload.len(), &child.path)?;
                    clip.file.pad_cycles = pad_cycles(child.payload);
                }
                b"HDSw" if kind == LaneKind::Drums => {
                    self.charge(2 * child.payload.len(), &child.path)?;
                    clip.file.pad_swings = pad_swings(child.payload);
                }
                b"CLSm" => {
                    let (_, mut sample) = self.slot(&child)?;
                    *next_slot = (*next_slot + 1).min(MAX_ID);
                    sample.file.id = *next_slot;
                    clip.file.sample = Some(Box::new(sample));
                }
                _ => self.unknown(&child, &mut clip.file.unknown_chunks)?,
            }
        }
        Ok(clip)
    }
}

/// An `HDWt` (`flm::write`): the oscillator (0 or 1) and its table; `None` for a chunk that is cut short, names another
/// oscillator, or holds no whole frame.
fn table_chunk(payload: &[u8]) -> Option<(usize, crate::song::TableData)> {
    let (&osc, rest) = payload.split_first()?;
    let table = table_body(rest)?;
    (osc < 2).then_some((usize::from(osc), table))
}

/// A wavetable as an `HDWt` has it after its oscillator.
fn table_body(rest: &[u8]) -> Option<crate::song::TableData> {
    let (frame_len, rest) = rest.split_first_chunk::<2>()?;
    let (name_len, rest) = rest.split_first_chunk::<2>()?;
    let name_len = usize::from(u16::from_le_bytes(*name_len));
    let (name, values) = (rest.get(..name_len)?, rest.get(name_len..)?);
    let data: Vec<i16> = values
        .as_chunks::<2>()
        .0
        .iter()
        .map(|b| i16::from_le_bytes(*b))
        .collect();
    crate::song::TableData::new(
        &String::from_utf8_lossy(name),
        usize::from(u16::from_le_bytes(*frame_len)),
        data,
    )
}

/// One source of an `HDMo`; `None` for one that is cut short or holds what no source has.
fn mod_source(r: &mut Cursor<'_>, version: u32) -> Option<ModSource> {
    fn unit(r: &mut Cursor<'_>) -> Option<f32> {
        r.f32().ok().filter(|v| (0.0..=1.0).contains(v))
    }
    let id = r.i32().ok().filter(|id| (1..1 << 24).contains(id))?;
    let kind = *ModKind::ALL.get(r.u32().ok()? as usize)?;
    let mut source = ModSource::new(kind, &[]);
    (source.id, source.on) = (id, r.u32().ok()? != 0);
    // Version 1 had eight knobs, and used seven of them.
    let knobs = match version {
        1 => 8,
        2..=4 => 12,
        _ => source.params.len(),
    };
    for k in 0..knobs {
        let v = unit(r)?;
        if version > 1 || k < 7 {
            source.params[k] = v;
        }
    }
    if version < 3 {
        // The rates began at 8 bars, and an envelope's one bend lay over all of it.
        use crate::song::mods::{BEND, BEND_FALL, BEND_OUT, RATE, RATES, knob_at};
        match kind {
            ModKind::Lfo | ModKind::Curve | ModKind::Steps | ModKind::Random => {
                let last = RATES.len() - 2;
                let was = (source.params[RATE] * last as f32).round() as usize;
                source.params[RATE] = knob_at(was + 1, RATES.len());
            }
            ModKind::Envelope => {
                for k in [BEND, BEND_FALL, BEND_OUT] {
                    source.params[k] = 0.5;
                }
            }
            _ => {}
        }
    }
    if version < 5 {
        // Neither envelope held its top, and FM's fell to nothing or not at all.
        use crate::song::mods::{FM_DECAY, FM_HOLD, FM_SUSTAIN, HOLD};
        match kind {
            ModKind::Envelope => source.params[HOLD] = 0.0,
            ModKind::Fm => {
                let stays = source.params[FM_DECAY] >= 0.995;
                source.params[FM_HOLD] = 0.0;
                source.params[FM_SUSTAIN] = f32::from(u8::from(stays));
                for k in [
                    crate::song::mods::FM_POSITION,
                    crate::song::mods::FM_RISES,
                    crate::song::mods::FM_FALLS,
                ] {
                    source.params[k] = ModSource::new(kind, &[]).params[k];
                }
            }
            _ => {}
        }
    }
    if version < 4 && kind == ModKind::Fm {
        // The ratios went down to 1 : 4 only.
        use crate::song::mods::{FM_RATIO, knob_at};
        use honeydew_audio::fm_tone::{FIRST_RATIOS, RATIOS};
        let was = crate::song::mods::chosen(&FIRST_RATIOS, source.params[FM_RATIO]);
        source.params[FM_RATIO] = knob_at(was, RATIOS.len());
    }
    source.picks[..4].copy_from_slice(&r.u32().ok()?.to_le_bytes());
    if version > 1 {
        source.picks[4..].copy_from_slice(&r.u32().ok()?.to_le_bytes());
    }
    if version < 4 && kind == ModKind::Fm && source.picks[crate::song::mods::SNAP] == 1 {
        // 2x was what a new one had, and 4x is what is clean.
        source.picks[crate::song::mods::SNAP] = 2;
    }
    source.hears = r.i32().ok().map(Some)?.filter(|&id| id != i32::MIN);
    source.beats = r.f32().ok().filter(|v| (0.25..=1024.0).contains(v))?;
    source.steps.clear();
    for _ in 0..r.u32().ok().filter(|&n| n as usize <= MAX_STEPS)? {
        source.steps.push(unit(r)?);
    }
    // A curve of version 1 is its steps.
    source.nodes.clear();
    if version > 1 {
        source.hold = [unit(r)?, unit(r)?];
        source.into = r.i32().ok().map(Some)?.filter(|&id| id != i32::MIN);
        for _ in 0..r.u32().ok().filter(|&n| n as usize <= MAX_NODES)? {
            source.nodes.push([unit(r)?, unit(r)?, unit(r)?]);
        }
        source.nodes.sort_by(|a, b| a[0].total_cmp(&b[0]));
    }
    if version > 4 {
        source.ours = u8::try_from(r.u32().ok()?).ok()?;
        for _ in 0..r.u32().ok().filter(|&n| n <= 1)? {
            let long = r.u32().ok()? as usize;
            source.table = table_body(r.take(long).ok()?);
        }
    }
    for _ in 0..r.u32().ok().filter(|&n| n as usize <= MAX_TARGETS)? {
        source.targets.push(ModTarget {
            channel: r.i32().ok()?,
            target: AutomationTarget {
                instance_id: r.i32().ok()?,
                param: r.i32().ok()?,
            },
            depth: r.f32().ok().filter(|v| (-1.0..=1.0).contains(v))?,
        });
    }
    Some(source)
}

/// An `HDCv`: the bends of a drum envelope's three stages; `None` for one that is cut short or no bend at all.
fn curves(chunk: &Chunk<'_>) -> Option<[f32; 3]> {
    let mut r = chunk.reader();
    let mut curves = [0.0; 3];
    for curve in &mut curves {
        *curve = r.f32().ok().filter(|v| (0.0..=1.0).contains(v))?;
    }
    Some(curves)
}

/// An `HDWp` (`flm::write`), mended ([`ClipEdit::mend`]); `None` for one that is cut short, counts more than a plan holds
/// or has another version.
fn clip_edit(mut r: Cursor<'_>) -> Option<ClipEdit> {
    if r.u8().ok()? != 1 {
        return None;
    }
    let mut edit = ClipEdit {
        mode: WarpMode::from_byte(r.u8().ok()?),
        tighten: r.f32().ok()?,
        swing: r.f32().ok()?,
        ..ClipEdit::default()
    };
    let count = |n: u32| (n as usize <= MAX_ITEMS).then_some(n);
    for _ in 0..count(r.u32().ok()?)? {
        edit.hits.push(r.f64().ok()?);
    }
    for _ in 0..count(r.u32().ok()?)? {
        edit.pins.push(Pin {
            src: r.f64().ok()?,
            dst: r.f64().ok()?,
            hand: r.u8().ok()? != 0,
        });
    }
    for _ in 0..count(r.u32().ok()?)? {
        let mut s = Slice::new(r.f64().ok()?, r.f64().ok()?);
        (s.gain, s.pitch, s.decay) = (r.f32().ok()?, r.f32().ok()?, r.f32().ok()?);
        s.repeat = r.u8().ok()?;
        let flags = r.u8().ok()?;
        (s.reverse, s.mute) = (flags & 1 != 0, flags & 2 != 0);
        edit.slices.push(s);
    }
    // The slices' own fades, where the file has them.
    for s in &mut edit.slices {
        let (Ok(fade_in), Ok(fade_out)) = (r.f32(), r.f32()) else {
            break;
        };
        s.fade = [fade_in, fade_out];
    }
    // Which part of each repeats.
    for s in &mut edit.slices {
        let Ok(part) = r.f32() else {
            break;
        };
        s.part = part;
    }
    for s in &mut edit.slices {
        let Ok(shape) = r.u8() else {
            break;
        };
        s.shape = honeydew_audio::clip_edit::Shape::from_byte(shape);
    }
    edit.mend();
    Some(edit)
}

/// An `HDFl` (`flm::write`). A take that holds nothing sensible is left out; `None` for a version not known. Version 1 had
/// the locked slices by where they start in the source, and left open which take plays ([`Flips::find`]).
fn flips(chunk: &Chunk<'_>) -> Option<Flips> {
    let mut r = chunk.reader();
    let version = r.u8().ok().filter(|v| (1..=2).contains(v))?;
    let mut flips = Flips::default();
    for v in &mut flips.amounts.0 {
        *v = r.f32().ok().filter(|v| (0.0..=1.0).contains(v))?;
    }
    flips.cut = r.u8().ok()? != 0;
    flips.next = usize::from(r.u8().ok()?) % TAKES;
    if version > 1 {
        flips.now = Some(usize::from(r.u8().ok()?)).filter(|&k| k < TAKES);
    }
    let count = r.u32().ok().filter(|&n| n as usize <= MAX_ITEMS)?;
    let mut starts = Vec::new();
    for _ in 0..count {
        match version {
            1 => starts.push(r.f64().ok()?),
            _ => flips.locks.push(r.u32().ok()? as usize),
        }
    }
    while let Ok(well) = r.u8() {
        let flags = r.u8().ok()?;
        let (held, hand) = (flags & 1 != 0, flags & 2 != 0);
        let seed = u64::from(r.u32().ok()?) | u64::from(r.u32().ok()?) << 32;
        let len = r.u32().ok()? as usize;
        let slices = clip_edit(Cursor::new(r.take(len).ok()?, ""))?.slices;
        if slices.is_empty() {
            continue;
        }
        match flips.takes.get_mut(usize::from(well)) {
            Some(take) => {
                *take = Some(Take {
                    seed,
                    slices,
                    held,
                    hand,
                })
            }
            None => flips.base = slices,
        }
    }
    let of = |start: &f64| flips.base.iter().position(|s| s.start == *start);
    flips.locks.extend(starts.iter().filter_map(of));
    flips.now = flips.now.filter(|&k| flips.takes[k].is_some());
    Some(flips)
}

/// An `HDCm` (`flm::write`), its lanes still to come; `None` for a version not known or one cut short.
fn who_plays(chunk: &Chunk<'_>) -> Option<Comp> {
    let mut r = chunk.reader();
    r.u8().ok().filter(|&v| v == 1)?;
    let mut comp = Comp::new(SamplerSlot::default(), Vec::new());
    comp.takes = Default::default();
    comp.picked = r.u8().ok()?.into();
    comp.next = usize::from(r.u8().ok()?) % comp::TAKES;
    comp.now = Some(usize::from(r.u8().ok()?)).filter(|&k| k < comp::TAKES);
    while let Ok(well) = r.u8() {
        let held = r.u8().ok()? != 0;
        let count = r.u32().ok().filter(|&n| n as usize <= comp::MAX_PARTS)?;
        let mut plan = Vec::new();
        for _ in 0..count {
            plan.push(Part {
                end: r.f64().ok()?,
                lane: r.u8().ok()?.into(),
            });
        }
        match comp.takes.get_mut(usize::from(well)) {
            Some(take) => *take = Some(comp::Take { plan, held }),
            None => comp.plan = plan,
        }
    }
    comp.now = comp.now.filter(|&k| comp.takes[k].is_some());
    Some(comp)
}

/// An `HDLp` (`flm::write`): a flags byte (bit 0: the loop was set by hand) and a count byte. Records after them (pad
/// lengths, written by builds 9 and 10 of the fork, which were taken out again) are ignored. A short payload is no flag.
fn loop_free(payload: &[u8]) -> bool {
    payload.first().is_some_and(|flags| flags & 1 != 0)
}

/// An `HDSw` (`flm::write`): 8-byte records of u8 pad, 3 reserved bytes, f32 amount. An amount that is no number is no
/// entry, others are held to 0…1; sorted by pad with one entry per pad (the last record wins).
fn pad_swings(payload: &[u8]) -> Vec<(u8, f32)> {
    let mut swings: Vec<(u8, f32)> = (payload.as_chunks::<8>().0.iter())
        .map(|r| (r[0], f32::from_le_bytes([r[4], r[5], r[6], r[7]])))
        .filter(|s| !s.1.is_nan())
        .map(|(pad, amount)| (pad, amount.clamp(0.0, 1.0)))
        .collect();
    swings.reverse();
    swings.sort_by_key(|s| s.0);
    swings.dedup_by_key(|s| s.0);
    swings
}

/// An `HDLn` (`flm::write`): 12-byte records of u8 pad, 3 reserved bytes, u32 length in ticks, u32 offset in ticks. A
/// length of 0 is no entry, an offset is taken modulo the length; the result is sorted by pad with one entry per pad (the
/// last record wins), whatever order the file holds them in.
fn pad_cycles(payload: &[u8]) -> Vec<PadCycle> {
    let mut cycles: Vec<PadCycle> = (payload.as_chunks::<12>().0.iter())
        .filter_map(|r| {
            let word = |at: usize| u32::from_le_bytes([r[at], r[at + 1], r[at + 2], r[at + 3]]);
            let len_ticks = word(4);
            (len_ticks > 0).then(|| PadCycle {
                pad: r[0],
                len_ticks,
                offset_ticks: word(8) % len_ticks,
            })
        })
        .collect();
    cycles.reverse();
    cycles.sort_by_key(|c| c.pad);
    cycles.dedup_by_key(|c| c.pad);
    cycles
}

/// An `HDSh` (`flm::write`): 6-byte records of u32 tick, u8 shape, u8 tension. An unknown shape is skipped, a tension
/// over 100 % is 100 %; the last record at a tick counts, and the straight line is no entry.
fn shapes(payload: &[u8]) -> Vec<(u32, Shape)> {
    let mut shapes: Vec<(u32, Shape)> = (payload.as_chunks::<6>().0.iter())
        .filter_map(|r| {
            let tick = u32::from_le_bytes([r[0], r[1], r[2], r[3]]);
            let kind = *ShapeKind::ALL.get(usize::from(r[4]))?;
            let tension = r[5].min(100);
            Some((tick, Shape { kind, tension }))
        })
        .collect();
    // Stable, then the last at each tick first, which `dedup` keeps.
    shapes.sort_by_key(|s| s.0);
    shapes.reverse();
    shapes.dedup_by_key(|s| s.0);
    shapes.reverse();
    shapes.retain(|s| s.1 != Shape::default());
    shapes
}

/// `HEAD`; returns @354, the next channel id, `None` when absent (legacy routing).
fn head(chunk: &Chunk<'_>, song: &mut Song) -> Result<Option<i32>, FlmError> {
    if chunk.payload.len() < 328 {
        return Err(FlmError::new(&chunk.path, FlmErrorKind::TooShort));
    }
    let mut reader = chunk.reader();
    song.file.selected_channel = reader.i32()?;
    song.file.last_send_bus = reader.i32()?;
    song.title = reader.char::<256>()?;
    // Any f64 on file (no number reads as 0): the engine gets one in the app's range.
    let (lo, hi) = crate::song::TEMPO_RANGE;
    song.tempo_bpm = reader.f64()?.clamp(lo, hi);
    // A reversed loop is swapped; start = end is none.
    let (start, end) = (reader.f64()?, reader.f64()?);
    let ticks = |beats: f64| {
        (beats * f64::from(PPQ))
            .round()
            .clamp(0.0, f64::from(u32::MAX)) as u32
    };
    let (start, end) = (ticks(start.min(end)), ticks(start.max(end)));
    song.play_loop = (start < end).then_some((start, end));
    song.file.playhead_beats = reader.f64()?;
    for view in &mut song.file.playlist_view {
        *view = reader.f64()?;
    }
    if let Ok(guid) = reader.take(16) {
        song.file.guid.copy_from_slice(guid);
    }
    song.key_root = reader.i32_or(0);
    song.key_scale = reader.i32_or(0);
    song.file.show_sharps = reader.u8_or(1) != 0;
    song.file.play_truncated_notes = reader.u8_or(0) != 0;
    if reader.remaining() < 4 {
        return Ok(None);
    }
    let next = reader.u32()?;
    if next >= 4096 {
        return Err(FlmError::new(&chunk.path, FlmErrorKind::BadValue));
    }
    let mut version = reader.clone();
    if let Ok(bytes) = version.vstr32() {
        song.file.version = text(bytes);
        reader = version;
    }
    song.file.head_extra = reader.rest().to_vec();
    Ok(Some(next as i32))
}

/// `META`: fields that are cut short take their loader defaults.
/// An `HDGr` (`flm::write`); `None` for a short one or one whose member count the payload cannot hold.
fn group(chunk: &Chunk<'_>) -> Option<crate::song::TrackGroup> {
    let mut r = chunk.reader();
    let (bus, folded, count) = (r.i32().ok()?, r.u8().ok()?, r.u32().ok()? as usize);
    (count <= chunk.payload.len() / 4).then_some(())?;
    let members = (0..count)
        .map(|_| r.i32().ok())
        .collect::<Option<Vec<_>>>()?;
    Some(crate::song::TrackGroup {
        bus,
        members,
        folded: folded != 0,
    })
}

/// An `HDSe` (`flm::write`); `None` for a short one or one with no range or hue, which the reader keeps as unknown.
fn section(chunk: &Chunk<'_>) -> Option<Section> {
    let mut r = chunk.reader();
    let (start, end, hue) = (r.u32().ok()?, r.u32().ok()?, r.f32().ok()?);
    let name = text(r.vstr32().ok()?);
    (start < end && hue.is_finite()).then_some(Section {
        start,
        end,
        name,
        hue,
    })
}

fn meta(bytes: &[u8]) -> MetaState {
    let field = |offset: usize, size: usize| {
        let field = bytes.get(offset..)?;
        let field = &field[..field.len().min(size)];
        Some(text(
            &field[..field.iter().position(|&b| b == 0).unwrap_or(field.len())],
        ))
    };
    let mut meta = MetaState::default();
    meta.created = field(0, 256).unwrap_or(meta.created);
    meta.editing_seconds = Cursor::new(bytes.get(256..).unwrap_or_default(), "").f64_or(0.0);
    meta.author = field(264, 256).unwrap_or_default();
    meta.display_title = field(520, 256).unwrap_or_default();
    meta.locked = bytes.get(776).is_some_and(|&locked| locked != 0);
    meta.info_url = field(777, 2048).unwrap_or_default();
    meta.modified = field(2825, 256).unwrap_or(meta.modified);
    meta.extra = bytes.get(3081..).unwrap_or_default().to_vec();
    meta
}

/// `KEYB`.
fn keyboard(chunk: &Chunk<'_>) -> Result<KeyboardState, FlmError> {
    let mut reader = chunk.reader();
    let mut keyboard = KeyboardState {
        chord_json: text(reader.vstr32()?),
        vertical_mode: reader.u32_or(0),
        set_state: reader.u32_or(0),
        ..KeyboardState::default()
    };
    if reader.remaining() >= 4 {
        keyboard.chord_set_name = text(reader.vstr32()?);
    }
    keyboard.octave_shift = reader.i32_or(0);
    keyboard.velocity = reader.f32_or(0.5);
    keyboard.timing = reader.f32_or(0.0);
    keyboard.hold = reader.u8_or(0) != 0;
    keyboard.extra = reader.rest().to_vec();
    Ok(keyboard)
}

/// `CHHD` into `channel`; returns the playlist row and the base name.
fn header(chunk: &Chunk<'_>, channel: &mut Channel) -> Result<(f64, String), FlmError> {
    if chunk.payload.len() < 1040 {
        return Err(FlmError::new(&chunk.path, FlmErrorKind::TooShort));
    }
    let mut reader = chunk.reader();
    let display = reader.char::<1024>()?;
    channel.zipped = reader.u32()? != 0;
    let row = reader.f64()?;
    // The hue carries Honeydew's colour tone in its value ([`crate::theme::split_hue`]): `[0,1]` vivid, `[2,3]` pastel, `[4,5]` neon.
    channel.hue = reader.f32()?.clamp(0.0, 5.0);
    channel.file.view = [reader.f64_or(0.0), reader.f64_or(0.0)];
    channel.file.input_monitoring = reader.u32_or(0) != 0;
    channel.file.record_armed = reader.u32_or(0) != 0;
    if let Ok(guid) = reader.take(16) {
        channel.file.guid.copy_from_slice(guid);
    }
    channel.id = reader.i32_or(-1);
    let mut names = [const { String::new() }; 3];
    for name in &mut names {
        let mut next = reader.clone();
        let Ok(bytes) = next.vstr32() else {
            break;
        };
        *name = text(bytes);
        reader = next;
    }
    let [base_name, preset_name, custom_name] = names;
    channel.file.names = Raw(Some((base_name.clone(), custom_name.clone())));
    // The display name counts only when all three are empty: it is then the custom name.
    channel.name = [&custom_name, &preset_name, &base_name, &display]
        .into_iter()
        .find(|name| !name.is_empty())
        .cloned()
        .unwrap_or_default();
    channel.file.preset_name = preset_name;
    channel.file.header_extra = reader.rest().to_vec();
    Ok((row, base_name))
}

/// `SEND`; missing fields take the defaults.
fn send(chunk: &Chunk<'_>) -> SendState {
    let mut reader = chunk.reader();
    let default = SendState::default();
    SendState {
        target_channel_id: reader.i32_or(default.target_channel_id),
        enabled: reader.f32_or(default.enabled),
        linear_gain: reader.f32_or(default.linear_gain),
        enabled_init: reader.f32_or(default.enabled_init),
        level_init: reader.f32_or(default.level_init),
        level: reader.f32_or(default.level),
        extra: reader.rest().to_vec(),
    }
}

/// ADD1: an inverted range is swapped, then a negative low clamped to 0 (and a high below it raised to it, so a
/// range read once reads the same again).
fn key_range(low: i8, high: i8) -> (i8, i8) {
    let (low, high) = if low > high { (high, low) } else { (low, high) };
    let low = low.max(0);
    (low, high.max(low))
}

/// Reverb v2 (32) with a legacy Reverb (12) HEAD: the legacy params by name.
fn legacy_reverb_params(params: &mut [f32], legacy: &[f32]) {
    let (Some(new), Some(old)) = (params::module_spec(32), params::module_spec(12)) else {
        return;
    };
    for (spec, value) in old.params.iter().zip(legacy) {
        let to = (new.params.iter()).position(|p| !p.name.is_empty() && p.name == spec.name);
        if let Some(param) = to.and_then(|i| params.get_mut(i)) {
            *param = *value;
        }
    }
}

/// A sample path a file can hold: a shorthand into the content or user root, or (Honeydew change, #144) an absolute
/// path, a library folder's file, which reads only while its folder is added
/// ([`crate::project_files::ProjectFiles::resolve`]).
pub(super) fn writable(path: &ContentPath) -> bool {
    match path {
        ContentPath::Shorthand { root, .. } => matches!(root, ContentRoot::App | ContentRoot::User),
        ContentPath::Plain(path) => std::path::Path::new(path).is_absolute(),
    }
}

/// What moves a knob of a first Sting goes on moving the one that took its place ([`honeydew_audio::sting::successor`]).
/// Where there is none, a modulation ends; an automation stays in the song with its clips, on a param that does not exist.
fn settle_stings(channels: &mut [Channel]) {
    use honeydew_audio::sting;
    let mut taken = HashSet::new();
    for channel in channels.iter_mut() {
        for module in &mut channel.rack.modules {
            if module.type_id == sting::STING && sting::settle(&mut module.params) {
                taken.insert((channel.id, module.instance_id));
            }
        }
    }
    if taken.is_empty() {
        return;
    }
    let moved = |id: i32, target: &mut AutomationTarget| -> bool {
        if !taken.contains(&(id, target.instance_id)) {
            return true;
        }
        let old = usize::try_from(target.param).ok();
        let Some(new) = old.and_then(sting::successor) else {
            // The strip of the module itself (its level, its pan) is below zero and stays.
            if target.param >= 0 {
                target.param += 1000;
            }
            return target.param < 0;
        };
        target.param = new as i32;
        true
    };
    for channel in channels {
        for target in channel.lanes.iter_mut().filter_map(|l| l.target.as_mut()) {
            moved(channel.id, target);
        }
        (channel.file.modulations).retain_mut(|m| moved(m.channel, &mut m.target));
        for source in &mut channel.file.mods {
            (source.targets).retain_mut(|t| moved(t.channel, &mut t.target));
        }
    }
}

/// The channel's lane order, kind, name and kit, once its rack and CHNL are read.
fn settle_channel(rack: &mut RackRead) {
    let channel = &mut rack.channel;
    // Lanes that are not automation first, in file order; then automation in file order.
    channel
        .lanes
        .sort_by_key(|lane| lane.target.map_or(i32::MIN, AutomationTarget::file_order));
    channel.kind = channel_kind(rack.kind, &rack.base_name, channel);
    if channel.name.is_empty() {
        channel.name = channel.kind.label().to_owned();
    }
    match channel.kind {
        ChannelKind::Drums => {
            channel.drum_kit.get_or_insert_with(DrumKit::default);
        }
        // Every channel whose lane 0 is not audio has an RSMP: only a non-default one is kept.
        _ if channel.drum_kit == Some(DrumKit::default()) => channel.drum_kit = None,
        _ => {}
    }
    if channel.kind != ChannelKind::EffectTrack {
        channel.bus_id = -1;
    }
    rekey_hits(channel, &rack.pads);
}

/// Drum hits are keyed by `MAIN@4` pad index and the model's by slot position: with the kit's pads not
/// 0, 1, 2 … (`pads`, in slot order; empty when they are), each hit takes its slot's position. A hit on a pad without
/// a slot plays nothing in the app: it stays past the slots, or goes to pad 255 (past the slots of any kit of under
/// 256) when its key is now a slot's position.
fn rekey_hits(channel: &mut Channel, pads: &[f64]) {
    if pads.is_empty() {
        return;
    }
    let position = |key: u8| pads.iter().position(|&pad| pad == f64::from(key));
    let lanes = channel
        .lanes
        .iter_mut()
        .filter(|l| l.kind == LaneKind::Drums);
    for event in lanes.flat_map(|l| &mut l.clips).flat_map(|c| &mut c.events) {
        if let Event::Drum { pad, .. } = event {
            *pad = match position(*pad) {
                Some(slot) => u8::try_from(slot).unwrap_or(u8::MAX),
                None if usize::from(*pad) < pads.len() => u8::MAX,
                None => *pad,
            };
        }
    }
}

/// The kind of a channel of file kind `file_kind`: our base names ("<kind label> <id>") name it; else the main lane
/// and the generator module tell.
fn channel_kind(file_kind: u32, base_name: &str, channel: &Channel) -> ChannelKind {
    match file_kind {
        0 => return ChannelKind::Master,
        0x80 => return ChannelKind::EffectTrack,
        _ => {}
    }
    let main = channel.lanes[0].kind;
    let fits = |kind: &ChannelKind| match kind {
        ChannelKind::Drums => main == LaneKind::Drums,
        ChannelKind::AudioClip | ChannelKind::AudioRecord => main == LaneKind::Audio,
        ChannelKind::Instrument | ChannelKind::Rack | ChannelKind::Synth(_) => {
            main == LaneKind::Notes
        }
        ChannelKind::Master | ChannelKind::EffectTrack => false,
    };
    let label = match base_name.rsplit_once(' ') {
        Some((label, id)) if !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()) => label,
        _ => base_name,
    };
    let mut kinds =
        (ChannelKind::ADDABLE.into_iter()).chain(SynthKind::ALL.map(ChannelKind::Synth));
    if let Some(kind) = kinds.find(|kind| fits(kind) && kind.label() == label) {
        return kind;
    }
    match main {
        LaneKind::Drums => ChannelKind::Drums,
        LaneKind::Audio => ChannelKind::AudioClip,
        _ => {
            let generator = channel.rack.modules.first().map(|module| module.type_id);
            (SynthKind::ALL.into_iter())
                .find(|synth| Some(synth.type_id()) == generator)
                .map_or(ChannelKind::Instrument, ChannelKind::Synth)
        }
    }
}

/// Channel ids: the master 0; legacy files 0..N−1 in channel order; otherwise the file's, with
/// missing, out-of-range and repeated ones given the next free ids from the song's counter (@354).
fn assign_channel_ids(racks: &mut [RackRead], next_channel_id: Option<i32>) {
    let Some(next) = next_channel_id else {
        for (id, rack) in racks.iter_mut().enumerate() {
            rack.channel.id = id as i32;
        }
        return;
    };
    let mut used = HashSet::from([0]);
    let mut fresh = Vec::new();
    for (index, rack) in racks.iter_mut().enumerate() {
        let id = rack.channel.id;
        if index == 0 {
            rack.channel.id = 0;
        } else if !((1..=CHANNEL_ID_LIMIT).contains(&id) && used.insert(id)) {
            fresh.push(index);
        }
    }
    let start = next.clamp(1, CHANNEL_ID_LIMIT);
    let mut free = (start..=CHANNEL_ID_LIMIT)
        .chain(1..start)
        .filter(|id| !used.contains(id));
    for index in fresh {
        racks[index].channel.id = free.next().expect("at most 4096 channels: an id is free");
    }
}

/// Legacy routing (HEAD without @354): each non-master channel sends to the send channel whose bus is its
/// `RHED[12]`, else to the master; each drum slot to the send channel whose bus is its LINk@4, else its channel.
fn legacy_routing(channels: &mut [Channel]) {
    let buses: Vec<(i32, i32)> = (channels.iter())
        .filter(|c| c.kind == ChannelKind::EffectTrack && c.bus_id >= 1)
        .map(|c| (c.bus_id, c.id))
        .collect();
    let send_to = |bus: i32| buses.iter().find(|(b, _)| *b == bus).map(|&(_, id)| id);
    for channel in channels.iter_mut().skip(1) {
        let target = send_to(channel.output_bus).unwrap_or(0);
        channel.file.sends = vec![SendState {
            target_channel_id: target,
            ..SendState::default()
        }];
        for slot in channel.drum_kit.iter_mut().flat_map(|kit| &mut kit.slots) {
            slot.file.send_target = send_to(slot.file.output_bus).unwrap_or(-1);
        }
    }
}

/// Send buses unique and ≥ 1 with HEAD@4 above them; a SEND on every non-master channel (none on the master);
/// each output bus derived from the SENDs (`RHED[12]`).
fn settle_routing(channels: &mut [Channel], last_send_bus: &mut i32) {
    let valid = |bus: i32| (1..=MAX_ID as i32).contains(&bus);
    let sends = channels
        .iter()
        .filter(|c| c.kind == ChannelKind::EffectTrack);
    let max = sends
        .map(|c| c.bus_id)
        .filter(|&bus| valid(bus))
        .max()
        .unwrap_or(0);
    *last_send_bus = (*last_send_bus).clamp(0, MAX_ID as i32).max(max);
    let mut used = HashSet::new();
    for channel in channels
        .iter_mut()
        .filter(|c| c.kind == ChannelKind::EffectTrack)
    {
        if !(valid(channel.bus_id) && used.insert(channel.bus_id)) {
            *last_send_bus += 1;
            channel.bus_id = *last_send_bus;
        }
    }
    channels[0].file.sends.clear();
    for channel in channels.iter_mut().skip(1) {
        if channel.file.sends.is_empty() {
            channel.file.sends.push(SendState::default());
        }
    }
    let buses: Vec<(i32, i32)> = (channels.iter())
        .filter(|c| c.kind == ChannelKind::EffectTrack)
        .map(|c| (c.id, c.bus_id))
        .collect();
    for channel in channels.iter_mut() {
        channel.output_bus = crate::song::output_bus(&channel.file.sends, &buses);
    }
}

#[cfg(test)]
mod table_tests {
    use super::*;

    fn chunk(osc: u8, frame_len: u16, name: &str, values: &[i16]) -> Vec<u8> {
        let mut p = vec![osc];
        p.extend(frame_len.to_le_bytes());
        p.extend((name.len() as u16).to_le_bytes());
        p.extend(name.as_bytes());
        values.iter().for_each(|v| p.extend(v.to_le_bytes()));
        p
    }

    /// An Analyzer of a song from before it had params takes its page and its settings along from its blob.
    #[test]
    fn an_old_analyzer_reads_with_its_settings() {
        use crate::panels::cstm::cstm_from_settings;
        use honeydew_audio::analyzer as a;
        let mut song = Song::default();
        let id = song.channels[0].rack.add(a::ANALYZER);
        let module = song.channels[0].rack.get_mut(id).unwrap();
        let old = [(19, 3.0), (14, 0.0), (17, 0.75)].into_iter().collect();
        module.file.custom_data = cstm_from_settings(a::ANALYZER, &old, None);
        let read_back = |song: &Song| {
            let read = read(&crate::flm::write(song).unwrap()).unwrap();
            read.channels[0].rack.modules.last().unwrap().params.clone()
        };
        // With its params it keeps those, whatever the blob says.
        assert_eq!(read_back(&song), a::DEFAULTS);
        song.channels[0]
            .rack
            .get_mut(id)
            .unwrap()
            .params
            .truncate(1);
        let params = read_back(&song);
        assert_eq!(a::item(params[a::PAGE], a::PAGES.len()), a::STEREO);
        assert_eq!((params[a::CHANNEL], params[a::GAIN]), (0.0, 0.75));
        assert_eq!(params[a::TILT], a::DEFAULTS[a::TILT]);
    }

    /// A module of ours that keeps a blob never keeps its song from being written.
    #[test]
    fn every_module_of_ours_may_carry_data() {
        for id in (OURS..OURS + 200).filter(|&id| crate::params::module_spec(id).is_some()) {
            assert!(check_cstm(id, &[1], "").is_ok(), "{id}");
        }
        assert!(check_cstm(3, &[1], "").is_err());
    }

    #[test]
    fn a_damaged_table_chunk_reads_as_nothing_and_a_good_one_as_its_table() {
        let (osc, table) = table_chunk(&chunk(1, 4, "Pad", &[1, 2, 3, 4, 5, 6, 7, 8, 9])).unwrap();
        assert_eq!(
            (osc, table.name.as_str(), table.frame_len, table.frames()),
            (1, "Pad", 4, 2)
        );
        assert!(
            table_chunk(&chunk(2, 4, "x", &[1, 2, 3, 4])).is_none(),
            "no third oscillator"
        );
        assert!(
            table_chunk(&chunk(0, 4, "x", &[1, 2, 3])).is_none(),
            "no whole frame"
        );
        assert!(
            table_chunk(&chunk(0, 1, "x", &[1, 2, 3, 4])).is_none(),
            "a frame needs two points"
        );
        let mut cut = chunk(0, 4, "name", &[1, 2, 3, 4]);
        cut.truncate(6);
        assert!(table_chunk(&cut).is_none(), "cut inside the name");
        assert!(table_chunk(&[]).is_none() && table_chunk(&[0, 1]).is_none());
    }
}

#[cfg(test)]
mod flip_tests {
    use super::*;

    /// The takes as the APK of 2.1. wrote them: the locks are starts in the source, and nothing says which one plays.
    #[test]
    fn takes_of_version_1_keep_their_locks_and_their_original() {
        let mut bytes: Vec<u8> = vec![1];
        (0..6).for_each(|_| bytes.extend(0.5_f32.to_le_bytes()));
        bytes.extend([1, 2]);
        bytes.extend(2_u32.to_le_bytes());
        // One of them is no slice's any more.
        bytes.extend(0.5_f64.to_le_bytes());
        bytes.extend(0.3_f64.to_le_bytes());
        let slices = |second: f32| {
            let mut plan: Vec<u8> = vec![1, 0];
            plan.extend([0; 16]);
            plan.extend(2_u32.to_le_bytes());
            for (a, b, pitch) in [(0.0_f64, 0.5_f64, 0.0), (0.5, 1.0, second)] {
                plan.extend([a.to_le_bytes(), b.to_le_bytes()].concat());
                for v in [1.0, pitch, 1.0_f32] {
                    plan.extend(v.to_le_bytes());
                }
                plan.extend([1, 0]);
            }
            plan
        };
        for (well, held, pitch) in [(255, 0, 0.0), (1, 1, 7.0)] {
            bytes.extend([well, held]);
            bytes.extend(9_u64.to_le_bytes());
            let plan = slices(pitch);
            bytes.extend((plan.len() as u32).to_le_bytes());
            bytes.extend(plan);
        }
        let chunk = Chunk {
            id: *b"HDFl",
            payload: &bytes,
            path: String::new(),
        };
        let mut read = flips(&chunk).expect("takes");
        assert_eq!(
            (read.locks.as_slice(), read.next, read.cut),
            (&[1][..], 2, true)
        );
        let take = read.takes[1].clone().expect("a take");
        assert!(take.held && !take.hand && take.seed == 9);
        assert_eq!(read.base.len(), 2);
        assert!(read.base.iter().all(Slice::is_plain));
        read.find(&take.slices);
        assert_eq!(read.now, Some(1));
        let base = read.base.clone();
        read.find(&base);
        assert_eq!(read.now, None);
    }
}

#[cfg(test)]
mod mod_tests {
    use super::*;

    /// A MOD bar of before Build 10: eight knobs, four picks and a curve that was drawn.
    #[test]
    fn a_source_of_version_1_keeps_what_it_did() {
        let mut bytes: Vec<u8> = Vec::new();
        let mut word = |b: [u8; 4]| bytes.extend(b);
        word(3_i32.to_le_bytes());
        word((ModKind::Curve as u32).to_le_bytes());
        word(1_u32.to_le_bytes());
        for v in [0.2, 0.5, 0.0, 0.0, 0.1, 0.0, 1.0, 0.0_f32] {
            word(v.to_le_bytes());
        }
        word([0, 1, 1, 0]);
        word(i32::MIN.to_le_bytes());
        word(4.0_f32.to_le_bytes());
        word(3_u32.to_le_bytes());
        for v in [0.0, 1.0, 0.5_f32] {
            word(v.to_le_bytes());
        }
        word(0_u32.to_le_bytes());
        let mut r = Cursor::new(&bytes, "test");
        let s = mod_source(&mut r, 1).unwrap();
        let new = ModSource::new(ModKind::Curve, &[]);
        assert_eq!((s.id, s.steps.len(), s.nodes.len()), (3, 3, 0));
        assert_eq!(s.params[7..], new.params[7..], "what it did not have");
        assert_eq!(s.picks[..5], [0, 1, 1, 0, 0]);
        assert_eq!(s.at(0.5), 1.0);
    }

    /// FM's ratios of before they went as far down as up are the same ones.
    #[test]
    fn an_older_fm_keeps_its_ratio() {
        use crate::song::mods::{FM_DECAY, FM_HOLD, FM_RATIO, FM_SUSTAIN, chosen};
        for (k, ratio) in [(0, 0.25), (2, 1.0), (3, 1.5), (15, 16.0)] {
            let mut bytes: Vec<u8> = Vec::new();
            for word in [1_u32, ModKind::Fm as u32, 1] {
                bytes.extend(word.to_le_bytes());
            }
            let mut params = [0.0_f32; 12];
            params[FM_RATIO] = k as f32 / 15.0;
            // Its amount fell to nothing, or not at all.
            params[FM_DECAY] = if k == 0 { 1.0 } else { 0.6 };
            params.iter().for_each(|v| bytes.extend(v.to_le_bytes()));
            bytes.extend([0; 8]);
            bytes.extend(i32::MIN.to_le_bytes());
            bytes.extend(4.0_f32.to_le_bytes());
            bytes.extend(0_u32.to_le_bytes());
            bytes.extend([0; 8]);
            bytes.extend(i32::MIN.to_le_bytes());
            bytes.extend([0; 8]);
            let s = mod_source(&mut Cursor::new(&bytes, "test"), 3).unwrap();
            let now = chosen(&honeydew_audio::fm_tone::RATIOS, s.params[FM_RATIO]).1;
            assert_eq!(now, ratio);
            let stays = f32::from(u8::from(k == 0));
            assert_eq!((s.params[FM_HOLD], s.params[FM_SUSTAIN]), (0.0, stays));
            assert!(!s.tabled() && s.table.is_none());
        }
    }

    /// An ENVELOPE of before it had a HOLD goes over its top as it did.
    #[test]
    fn an_older_envelope_has_no_hold() {
        use crate::song::mods::{HOLD, SKEW, SUSTAIN};
        let mut bytes: Vec<u8> = Vec::new();
        for word in [1_u32, ModKind::Envelope as u32, 1] {
            bytes.extend(word.to_le_bytes());
        }
        let mut params = ModSource::new(ModKind::Envelope, &[]).params;
        (params[SKEW], params[SUSTAIN]) = (0.4, 0.2);
        for v in &params[..12] {
            bytes.extend(v.to_le_bytes());
        }
        bytes.extend([0, 1, 0, 0, 0, 0, 0, 0]);
        bytes.extend(i32::MIN.to_le_bytes());
        bytes.extend(4.0_f32.to_le_bytes());
        bytes.extend(0_u32.to_le_bytes());
        bytes.extend([0; 8]);
        bytes.extend(i32::MIN.to_le_bytes());
        bytes.extend([0; 8]);
        let s = mod_source(&mut Cursor::new(&bytes, "test"), 4).unwrap();
        assert_eq!(s.times()[1], 0.0);
        assert_eq!((s.params[SKEW], s.params[SUSTAIN]), (0.4, 0.2));
        assert!(s.params[HOLD] == 0.0 && s.at(0.0) < 0.01);
    }
}
