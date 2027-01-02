//! The sample picker: the drum row menu's `Load Sample` and the drum view's `+` add-drum button, in either drum editor;
//! and the audio clip editor's sample row icon button.
//!
//! - The side browser panel of [`PresetPicker`], titled [`TITLE`]. Its root lists `My Files`, the user folder, which
//!   holds `My Samples` and `My Recordings`; each lists its folders, then its audio files by name
//!   ([`ProjectFiles::sample_library`]). None are shipped; with imported content in the content folder the root then
//!   lists its `Drum Samples` categories, read-only.
//! - `Load Sample`: the row's slot takes the file as its sample, its path (`PTH1`, a user-root or, for original
//!   content, an app-root shorthand), its folder and its sample name; a custom pad name stays.
//! - `+`: a new slot on the next free pad, with the default slot params and no custom pad name, takes the file. Its
//!   row becomes the current one.
//! - The sample row: the audio clip's slot takes the file; a file with a tempo turns SYNC on ([`load_clip_sample`]).
//! - A tap on an empty cell of the current audio track ([`show_track`]): the first pick makes an audio clip there.
//!   An audio file dropped on the playlist (`ui::file_drag`) decodes and makes its clip the same way ([`drop_decode`],
//!   [`drop_clip`]).
//! - `Replace sample...` in the playlist clip's `More...` ([`show_replace`], issue #64): every clip playing the clip's
//!   sample takes the pick, once confirmed.
//! - A module's sample ([`show_module`]): `Custom` picked in a 3x Osc Shape menu, or the Slicer's `LOAD SAMPLE` or a
//!   tap on its waveform. The root lists `My Files`, then our own factory folder (3x Osc `Shapes`, Slicer `Loops`:
//!   listed from code, rendered only when played) and imported content's (`3xOsc Shapes`, `Loop Samples`) when it
//!   is there, its folders first at the root as every factory folder is. Ours list in index order (a factory folder
//!   keeps it). The pick sets the module's `CSTM` `PATH`.
//! - Issue #93: a Slicer's loop and a built-in Lemon plugin's sample
//!   ([`show_module`]) preview each pick on the sample strip, as a pad's do, and the picker stays open; its close loads
//!   the last pick.
//!
//! Every picker stays open after a pick, which applies once it is decoded and shows the sample strip, playing the file
//! once on the preview player (not the channel); the X, a click outside or Escape closes it and keeps the last pick. A
//! pad's or a clip's pick makes no undo step; the audio track's browse makes one, its clip. A 3x Osc's custom sample
//! closes on a pick, with no strip; a module's sample loads, a final edit, on that close ([`show_module`]): the rack is
//! not in its step, but a Slicer's AUTO clip is. Playing the sample in the song is the engine's: a slot with a path
//! plays its file, whatever its folder.
//!
//! A pick decodes on the preset picker's worker ([`decode_pick`]), which reads the file from disk on the desktop (the
//! web's copies are read at the pick), into a cache of its own that the app's takes when the pick applies: a pad's
//! `STR1` and a clip's SYNC stretch render there too, and a Slicer's loop is sliced there, so the engine build that
//! follows decodes, renders and slices nothing. Meanwhile the picked row pulses `LOADING...` (as the preset picker's)
//! and the strip shows the file's name only, its play button, waveform and progress label disabled or hidden; a new
//! pick replaces the one decoding, whose result is dropped; a close waits for it, drawing nothing and taking every
//! click (closing never reverts a pick), and so does a 3x Osc's custom-sample picker, which closes on its pick. On the
//! web, which has no threads, the decode runs at the pick and lands in its own frame, as before.
//!
//! A big file previews as it decodes (issues #131, #153): a user file's decode sends the strip its first seconds, then
//! longer parts, then the whole, which play on seamlessly ([`Decoding`], [`crate::ui::picker_preview`]), while the
//! pick still applies only once all of it landed. A new pick stops the decode it replaces.
//!
//! [`ProjectFiles::sample_library`]: crate::project_files::ProjectFiles::sample_library

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::sync::{Arc, Weak};

use eframe::egui;
use honeydew_audio::device::AudioCommand;
use honeydew_audio::sample::{DecodeError, SampleData, decode, decode_parts};

use super::preset_picker::{WORKER_LOST, block, outcome, spawn};
use super::{AppCtx, Nav, drum_editor};
use crate::audio_engine::fit_audio_clip;
use crate::audio_engine::slicer::{sensitivity, slices, write_auto_clip};
use crate::audio_link::AudioLink;
use crate::content::{LOOPS, ROOT, SAMPLES, SHAPES, content_path, web};
use crate::flm::chunk::{ContentPath, ContentRoot};
use crate::panels::inst::{slicer, three_osc};
use crate::project_files::{DRUM_SAMPLES, ProjectFiles, SAMPLE_EXTS, SAMPLES_FOLDER, load_pick};
use crate::sample_cache::{self, SampleCache, SampleKey, Waveform, disk_reader};
use crate::song::{Clip, DrumKit, Lane, LaneKind, ModuleInstance, PPQ, SamplerSlot, Song};
use crate::ui::clips::ClipRef;
use crate::ui::drums::PAD_COUNT;
use crate::ui::picker_preview::{Play, SampleStrip};
use crate::ui::preset_picker::{PickerAction, PresetPicker};
use crate::ui::preview::ClipKey;
use crate::ui::ridges::{self, Ridges};
use crate::ui::sample_row;
use crate::ui::sample_tags::Tag;

/// The picker's root title (the side panel's titles name what they list, as `Drumsets` and `Instruments` do).
pub const TITLE: &str = "Samples";

/// The open picker. It starts afresh on each opening, however it was last closed.
#[derive(Default)]
pub struct State {
    picker: Option<PresetPicker>,
    /// The channel's kit when the picker opened, or as its own last pick left it: another one (an undo under the
    /// picker) closes it, as its pad may be another pad now.
    kit: Option<DrumKit>,
    /// A pick began to decode this frame; and the pad the last one is for, which it keeps when the editor beside the
    /// picker names another meanwhile.
    fresh: bool,
    aim: Option<u8>,
    /// The module's type when a module's picker opened: another one (an undo under the picker) closes it.
    module_type: Option<u16>,
    /// The egui pass it was last drawn in: a gap means it was closed in between.
    pass: u64,
    /// [`ProjectFiles::library_changes`] as it last listed: an `Import` since is listed at once.
    changes: u64,
    /// The playlist audio-track picker's clip, by id in its lane, once its first pick made it.
    made: Option<u32>,
    /// A pick decoding on the worker ([`decode_pick`]), by its path.
    loading: Option<(PathBuf, Decoding)>,
    /// The picker was closed while its pick decodes: it stays, drawing nothing and taking every click, until the pick
    /// lands.
    closing: bool,
    /// `Replace sample...`'s last pick and its file's tempo, until the picker closes ([`show_replace`]).
    picked: Option<(PathBuf, Option<f32>)>,
    /// `Replace sample...`'s pick once its picker closed, for the app to confirm.
    pub(crate) replace: Option<Replace>,
    /// A module's last pick that landed, which its picker's close loads ([`show_module`]).
    last: Option<(PathBuf, Box<Decoded>)>,
    /// What a module was before its picker's picks went into it ([`show_module`]).
    before: Option<Box<Before>>,
    /// Why the last pick did not go into its module.
    failed: Option<String>,
    /// OK was tapped: the last pick stays.
    kept: bool,
    /// A picture draws the picker in a context of its own, whose passes count from 0: it is no new opening.
    #[cfg(test)]
    visited: bool,
}

impl State {
    /// The words of the open picker's ≡ menu.
    #[cfg(test)]
    pub(crate) fn menu(&self) -> Vec<String> {
        self.picker
            .as_ref()
            .map(PresetPicker::menu)
            .unwrap_or_default()
    }

    /// The open picker stays as it is, for a picture.
    #[cfg(test)]
    pub(crate) fn stay(&mut self, stay: bool) {
        self.visited = stay;
    }

    /// The open picker, for a picture: at `file`, whose waveform is on the strip.
    #[cfg(test)]
    pub(crate) fn visit(&mut self, files: &ProjectFiles, file: &Path) {
        self.visited = true;
        let picker = self.picker.as_mut().expect("open");
        picker.reveal(&*files.sample_library(), file);
        let bytes = std::fs::read(file).expect("the file");
        let data = Arc::new(honeydew_audio::sample::decode(&bytes).expect("audio"));
        show_strip(picker, file, Some(Waveform::new(data)));
    }
}

/// A module (or an FM source of the MOD bar) as it was when its picker opened.
pub(super) struct Before {
    channel: i32,
    /// The channel's name and what it comes from: an instrument's preset names its channel.
    name: (String, String),
    module: Option<ModuleInstance>,
    source: Option<crate::song::mods::ModSource>,
}

impl Before {
    pub(super) fn of(song: &Song, channel: usize, module: i32) -> Option<Self> {
        let c = song.channels.get(channel)?;
        let source =
            |s: &&crate::song::mods::ModSource| crate::song::mods::instance(s.id) == module;
        Some(Self {
            channel: c.id,
            name: (c.name.clone(), c.file.preset_name.clone()),
            module: c.rack.get(module).cloned(),
            source: c.file.mods.iter().find(source).cloned(),
        })
    }

    /// The module (it is there still) or its channel's name is another now.
    pub(super) fn changed(&self, song: &Song) -> bool {
        let Some(c) = song.channels.iter().find(|c| c.id == self.channel) else {
            return false;
        };
        let old = self.module.as_ref();
        let now = old.and_then(|m| c.rack.get(m.instance_id));
        now.is_some() && now != old
            || (&c.name, &c.file.preset_name) != (&self.name.0, &self.name.1)
    }

    pub(super) fn put_back(self, song: &mut Song) {
        let Some(c) = song.channels.iter_mut().find(|c| c.id == self.channel) else {
            return;
        };
        (c.name, c.file.preset_name) = self.name;
        if let Some(old) = self.module
            && let Some(now) = c.rack.get_mut(old.instance_id)
        {
            *now = old;
        }
        if let Some(old) = self.source
            && let Some(now) = c.file.mods.iter_mut().find(|s| s.id == old.id)
        {
            *now = old;
        }
    }
}

impl State {
    /// A module's picker went without OK, however that was: the module gets back what it had. Whether it did.
    pub(crate) fn put_back(&mut self, song: &mut Song) -> bool {
        self.kept = false;
        let before = self.before.take();
        let some = before.is_some();
        if let Some(before) = before {
            before.put_back(song);
        }
        some
    }
}

/// `Replace sample...`'s pick ([`show_replace`]): the clip whose sample it replaces, the file and its tempo.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Replace {
    pub key: ClipKey,
    pub path: PathBuf,
    pub tempo: Option<f32>,
}

impl State {
    /// The open picker's sample strip stops ([`super::Slots::stop_samples`]).
    pub(super) fn stop_sample(&mut self) {
        if let Some(picker) = &mut self.picker {
            picker.stop_sample();
        }
    }

    /// A pick is decoding on the worker.
    #[cfg(test)]
    pub(crate) fn loading(&self) -> bool {
        self.loading.is_some()
    }

    /// The sample strip's name, and whether it shows the waveform.
    #[cfg(test)]
    pub(crate) fn strip(&self) -> Option<(&str, bool)> {
        let picker = self.picker.as_ref()?;
        Some((picker.sample_name()?, picker.sample_data().is_some()))
    }
}

/// Starts the picker's frame: one not drawn last frame was closed in between and starts afresh. Returns whether it
/// does.
fn opening(state: &mut State, ui: &egui::Ui) -> bool {
    let pass = ui.ctx().cumulative_pass_nr();
    #[cfg(test)]
    if state.visited {
        state.pass = pass;
        return false;
    }
    if !crate::ui::file_drag::continuing(ui.ctx(), state.pass) {
        state.picker = None;
        (state.made, state.picked, state.last) = (None, None, None);
        (state.loading, state.closing) = (None, false);
    }
    state.pass = pass;
    state.picker.is_none() && !state.closing
}

/// What the worker made of a picked sample file ([`decode_pick`]).
pub(crate) struct Decoded {
    /// A cache of its own holding the file's sample, or the 3x Osc Custom table built from it, for the app's to take
    /// once the pick applies ([`SampleCache::absorb`]).
    pub samples: SampleCache,
    /// The sample and its waveform, for the sample strip: `None` for a table, or a file that does not decode.
    pub wave: Option<Waveform>,
    /// Why the file does not read or decode; `None` when it does, or is ours.
    pub error: Option<String>,
    /// Heard as a wavetable: its waves, and the sweep through them for the strip.
    pub sweep: Option<(Arc<Ridges>, Waveform)>,
}

/// What the sample strip shows and plays of a wavetable `sample`.
fn sweep_of(sample: &SampleData) -> Option<(Arc<Ridges>, Waveform)> {
    let cycles = ridges::cycles(sample)?;
    let heard = ridges::sweep(&cycles)?;
    Some((
        Arc::new(Ridges::of(&cycles)),
        Waveform::new(Arc::new(heard)),
    ))
}

#[cfg(test)]
thread_local! {
    /// The picks [`decode_pick`] decoded on this thread: the UI thread's (a test's own) stays 0.
    static DECODES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many picks [`decode_pick`] decoded on this thread.
#[cfg(test)]
pub(crate) fn decodes_here() -> usize {
    DECODES.get()
}

/// A pick decoding on the worker ([`decoding`]): the parts of its sample as they come, then all the worker made of it.
pub(crate) struct Decoding {
    /// Ever longer parts of the sample, each with about how many frames the whole has; the last is the whole (`None`).
    parts: Receiver<(Waveform, Option<usize>)>,
    done: Receiver<Decoded>,
    /// Goes with the pick (a new pick, the picker closing), which stops its decode ([`Stream::alive`]).
    _alive: Arc<()>,
}

impl Decoding {
    /// The newest part since the last call.
    pub(crate) fn part(&self) -> Option<(Waveform, Option<usize>)> {
        self.parts.try_iter().last()
    }

    pub(crate) fn done(&self) -> Result<Decoded, TryRecvError> {
        self.done.try_recv()
    }
}

/// Where a pick's decode sends its parts ([`Decoding::parts`]).
pub(super) struct Stream {
    parts: Sender<(Waveform, Option<usize>)>,
    /// The pick's [`Decoding`] while it waits: once that is gone, the decode stops.
    alive: Weak<()>,
}

impl Stream {
    /// Decodes `file`, sending its parts as they come ([`decode_parts`]).
    fn decode(&self, file: &[u8]) -> Result<SampleData, DecodeError> {
        let stop = || self.alive.strong_count() == 0;
        let mut part = |part, whole| {
            let wave = Waveform::new(Arc::new(part));
            drop(self.parts.send((wave, Some(whole))));
        };
        decode_parts(file, &stop, &mut part)
    }
}

/// Decodes `key` from what `read` reads on the worker ([`decode_pick`]); with `strip` its parts stream to the strip as
/// they decode, but on the web, whose decode runs at once. A `table` is no sound to stream: it comes whole, with its sweep.
fn decoding(
    key: SampleKey,
    read: impl FnOnce() -> Result<Vec<u8>, String> + Send + 'static,
    shape: bool,
    into: Option<PickFor>,
    (strip, table): (bool, bool),
) -> Decoding {
    let (tx, parts) = mpsc::channel();
    let alive = Arc::new(());
    let stream = (strip && !table && cfg!(not(target_arch = "wasm32"))).then(|| Stream {
        parts: tx,
        alive: Arc::downgrade(&alive),
    });
    let done = spawn(move || {
        let mut decoded = decode_pick(key, read(), shape, into, stream.as_ref());
        if table {
            let wave = decoded.wave.as_ref();
            decoded.sweep = wave.and_then(|wave| sweep_of(&wave.data));
        }
        decoded
    });
    Decoding {
        parts,
        done,
        _alive: alive,
    }
}

/// What a pick goes into, as the pick will leave it: what the worker makes ready with the decode ([`decode_pick`]).
pub(super) enum PickFor {
    /// A pad's slot, the file given ([`load_sample`]): its `STR1` stretch and pitch's first frames render, and the rest
    /// streams in once the pick applies.
    Pad(SamplerSlot),
    /// A clip's or track's slot, the file given, with the song's BPM: SYNCed to the file's tempo
    /// ([`load_clip_sample`]), then its stretch renders.
    Clip(SamplerSlot, f64),
    /// A Slicer at this Sensitivity: the loop's slices, which the slice memo keeps by the loop's `Arc`, the one the
    /// app's cache takes ([`slices`]).
    Slicer(f32),
}

/// Decodes a picked file's `bytes` (empty for ours, which render from code) as the sample `key` ([`sample_key`]), or
/// with `shape` as a 3x Osc Custom table, into a cache of its own, and makes ready what the pick goes `into`. Runs on
/// the worker. A user file's sample goes to the `stream` as it decodes, the whole before what it goes into; a stopped
/// one makes nothing.
// ponytail: the cache's reader copies the file's bytes (2× a big file, briefly, on the worker); hand them over once if
// that ever matters.
pub(super) fn decode_pick(
    key: SampleKey,
    bytes: Result<Vec<u8>, String>,
    shape: bool,
    into: Option<PickFor>,
    stream: Option<&Stream>,
) -> Decoded {
    #[cfg(test)]
    DECODES.set(DECODES.get() + 1);
    let mut samples = SampleCache::default();
    let read = |_: &ContentPath| bytes.as_ref().ok().cloned();
    let stream = stream.filter(|_| !shape && matches!(key, SampleKey::File(_)));
    // The streamed decode's error, if it failed.
    let mut streamed = None;
    if let (Some(stream), Ok(file)) = (stream, &bytes) {
        let whole = stream.decode(file);
        if whole == Err(DecodeError::Cancelled) {
            return Decoded {
                samples,
                wave: None,
                error: None,
                sweep: None,
            };
        }
        streamed = Some(whole.as_ref().err().map(|err| format!("{err:?}")));
        samples.put(key.clone(), whole.ok().map(Arc::new));
    }
    samples.load_sample(key.clone(), shape, &read);
    let wave = samples.get(&key).map(Waveform::new);
    if let (Some(stream), Some(wave)) = (stream, &wave) {
        drop(stream.parts.send((wave.clone(), None)));
    }
    match (into, &wave) {
        // The pad plays its first frames at once, and the rest streams in once the pick applies (its
        // job goes with `samples`), as a `Stretch` re-import's.
        (Some(PickFor::Pad(slot)), Some(_)) => {
            samples.load_slot(&slot, &read);
            samples.stream_slot(&slot);
        }
        (Some(PickFor::Clip(mut slot, bpm)), Some(wave)) => {
            sync(&mut slot, wave.data.meta.tempo, bpm);
            samples.render_slot(&slot, &read);
        }
        (Some(PickFor::Slicer(sens)), Some(wave)) => drop(slices(&wave.data, sens)),
        _ => {}
    }
    let error = match bytes {
        _ if wave.is_some() || samples.shape(&key).is_some() => None,
        Err(err) => Some(err),
        Ok(bytes) => streamed.unwrap_or_else(|| decode(&bytes).err().map(|err| format!("{err:?}"))),
    };
    Decoded {
        samples,
        wave,
        error,
        sweep: None,
    }
}

/// The sample a pick of `path` plays: its shorthand's ([`module_path`], [`SampleKey::of_path`]); for a file outside the
/// folders, which no pick stores, its path.
pub(super) fn sample_key(files: &ProjectFiles, path: &Path) -> SampleKey {
    let plain = || ContentPath::Plain(path.to_string_lossy().into_owned());
    SampleKey::of_path(&module_path(files, path).unwrap_or_else(plain))
}

/// The worker's read of the pick `path`. The desktop's reads it through [`disk_reader`], as the DW Sampler's worker
/// does its zones: a user or content file from disk, our bundled member from its pack. Without one, the web's copy is
/// read now, and so is our bundled member, downloaded ([`web`]: one not in memory failed to download); a code-made file
/// of ours has no bytes: it renders from code ([`honeydew_audio::builtin_drums::builtin`]), which wins over any bytes
/// anyway.
fn pick_bytes(
    files: &ProjectFiles,
    path: &Path,
) -> impl FnOnce() -> Result<Vec<u8>, String> + Send + 'static {
    let disk = disk_reader(files).zip(module_path(files, path));
    let now = match (content_path(path), &disk) {
        (_, Some(_)) => None,
        (Some(ours), None) => Some(match sample_cache::reader(files)(&ours) {
            Some(bytes) => Ok(bytes),
            None if web::lost(files.factory, path) => Err(web::DOWNLOAD_FAILED.to_owned()),
            None => Ok(Vec::new()),
        }),
        (None, None) => Some(files.read_user_file(path)),
    };
    let read = || disk.and_then(|(read, file)| read(&file));
    move || now.unwrap_or_else(|| read().ok_or_else(|| UNREAD.to_owned()))
}

/// What the picker did this frame.
enum Shown {
    /// It stays open, with no pick landed.
    Open,
    /// It closed (the X, a click outside, Escape).
    Closed,
    /// A pick's decode landed; the picker stays open, its sample strip playing the pick.
    Picked(PathBuf, Box<Decoded>),
}

/// Shows the picker (a fresh one is `make`'s), modal, over the left of the screen, listing
/// [`ProjectFiles::sample_library`]: `Import` asks for a file, which it lists once it is in. A pick decodes on the
/// worker (as a 3x Osc table with `shape`), with what it goes `into` (of the song, the file and the files) made ready
/// there too, its row pulsing, and is [`Shown::Picked`] once it lands. With `strip`, it shows the sample strip, which
/// plays it on the preview player ([`preview`]) once decoded; without (a 3x Osc's custom sample), the picker closes on
/// the pick, waiting for it.
fn pick(
    state: &mut State,
    ui: &egui::Ui,
    app: &mut AppCtx,
    make: impl FnOnce(&ProjectFiles) -> PresetPicker,
    (strip, shape, kind): (bool, bool, Option<u16>),
    into: impl FnOnce(&Song, &Path, &ProjectFiles) -> Option<PickFor>,
) -> Shown {
    let ctx = ui.ctx();
    let files = &mut *app.files;
    let action = match state.closing {
        true => None,
        false => {
            // Issue #131: a fresh one opens where its kind (the samples', a module type's) was left, unless at its
            // file.
            let picker = state.picker.get_or_insert_with(|| {
                let mut picker = make(files);
                let place = egui::Id::new(TITLE).with(("place", kind));
                picker.keep_place(ctx, &*files.sample_library(), place);
                picker
            });
            let changes = files.library_changes();
            if std::mem::replace(&mut state.changes, changes) != changes {
                picker.reload();
            }
            picker.set_loading(state.loading.is_some());
            if strip && kind.is_some() {
                picker.keeps();
            }
            let cx = &app.cx;
            picker.set_favorites(&app.settings.favorite_folders);
            let action = files.with_sample_files(|library| picker.show_mut(ctx, cx, library));
            // What the file actions moved or deleted: the user's tags and favourites follow their files.
            drop(picker.take_moves());
            if let Some(favorites) = picker.favorites_changed(&app.settings.favorite_folders) {
                app.settings.favorite_folders = favorites;
            }
            action
        }
    };
    match action {
        Some(PickerAction::Import) => {
            if let Some(user) = files.user_dir() {
                files.import_audio(user.join(SAMPLES_FOLDER));
                // Once its files have come in, they are checked for twins of what is there.
                if let Some(picker) = &mut state.picker {
                    picker.expect_import();
                }
            }
        }
        Some(PickerAction::Close) => {
            close_waiting(state, app.audio);
            if !state.closing {
                return Shown::Closed;
            }
        }
        Some(PickerAction::Pick(path)) => {
            let (key, read) = (sample_key(files, &path), pick_bytes(files, &path));
            let into = into(app.song, &path, files);
            // It replaces a pick still decoding, which stops.
            let table = strip
                && (kind.is_some_and(takes_table)
                    || state.picker.as_ref().is_some_and(|p| p.is_table(&path)));
            let done = decoding(key, read, shape, into, (strip, table));
            if let (true, Some(picker)) = (strip, &mut state.picker) {
                show_strip(picker, &path, None);
            }
            (state.loading, state.fresh) = (Some((path, done)), true);
            if !strip {
                // A 3x Osc's custom sample closes on the pick.
                close_waiting(state, app.audio);
            }
        }
        Some(PickerAction::Default | PickerAction::Back) | None => {}
    }
    // OK closes it as the X does, but what is loaded stays, and what is still on its way comes.
    if state.picker.as_mut().is_some_and(PresetPicker::take_ok) {
        state.kept = true;
        close_waiting(state, app.audio);
        if !state.closing {
            return Shown::Closed;
        }
    }
    // What is decoded plays on the strip while the rest decodes (#131, #153).
    if let (Some((_, decoding)), Some(picker)) = (&state.loading, &mut state.picker)
        && let Some((wave, whole)) = decoding.part()
    {
        picker.grow_sample(Some(wave), whole);
    }
    let arrived = match state.loading.as_ref().map(|(_, done)| done.done()) {
        None => None,
        Some(Err(TryRecvError::Empty)) => {
            match state.closing {
                true => block(ctx),
                false => ctx.request_repaint(),
            }
            None
        }
        Some(done) => {
            let lost = |_| Decoded {
                samples: SampleCache::default(),
                wave: None,
                error: Some(WORKER_LOST.into()),
                sweep: None,
            };
            let (path, _) = state.loading.take().expect("loading");
            Some((path, done.unwrap_or_else(lost)))
        }
    };
    if let Some(picker) = &mut state.picker {
        if let (true, Some((_, decoded))) = (strip, &arrived) {
            match &decoded.sweep {
                Some((table, wave)) => picker.sweep_sample(table.clone(), wave.clone()),
                None => picker.grow_sample(decoded.wave.clone(), None),
            }
        }
        // In a playing song the module itself says what was picked.
        if strip && app.playing && kind.is_some_and(|t| !crate::song::plugin::is_plugin(t)) {
            picker.stop_sample();
            drop(picker.take_plays());
        }
        preview(picker, app.audio);
    }
    arrived.map_or(Shown::Open, |(path, decoded)| {
        Shown::Picked(path, Box::new(decoded))
    })
}

/// A pick's error when the desktop's worker cannot read its file.
const UNREAD: &str = "The file could not be read.";

/// The picker closes, but a pick still decoding lands first: it is dropped, its sample stopped, and waits, drawing
/// nothing and taking every click (closing never reverts a pick).
fn close_waiting(state: &mut State, audio: &mut AudioLink) {
    let loading = state.loading.take();
    close(state, audio);
    (state.closing, state.loading) = (loading.is_some(), loading);
}

/// After a pick applied: a picker closed while it decoded closes now.
fn landed(state: &mut State, audio: &mut AudioLink) -> Option<Nav> {
    state.closing.then(|| {
        close(state, audio);
        Nav::Close
    })
}

/// Shows the sample strip for the pick `path` in `picker`: its name, and once it is decoded (`wave`) its waveform,
/// which plays from the start. Any sample playing stops.
pub(super) fn show_strip(picker: &mut PresetPicker, path: &Path, wave: Option<Waveform>) {
    let name = path.file_stem().unwrap_or_default().to_string_lossy();
    picker.set_sample(SampleStrip::new(name.into_owned(), wave));
}

/// Sends what `picker`'s sample strip asks of the preview player.
pub(super) fn preview(picker: &mut PresetPicker, audio: &mut AudioLink) {
    send_plays(picker.take_plays(), picker.sample_data(), audio);
}

/// Sends a sample strip's `plays` of its sample `data` to the preview player.
pub(super) fn send_plays(plays: Vec<Play>, data: Option<Arc<SampleData>>, audio: &mut AudioLink) {
    for play in plays {
        let command = match (play, &data) {
            (Play::From(from), Some(data)) => AudioCommand::Preview(Some((data.clone(), from))),
            (Play::More(more), Some(data)) => AudioCommand::PreviewMore(data.clone(), more),
            (Play::From(_) | Play::More(_), None) => continue,
            (Play::Stop, _) => AudioCommand::Preview(None),
        };
        audio.send(command);
    }
}

/// Decodes the audio file `path` on the worker for a sample strip alone (SONGS' preview, #106), as a pick decodes.
pub(super) fn decode_file(files: &ProjectFiles, path: &Path) -> Decoding {
    let (key, read) = (sample_key(files, path), pick_bytes(files, path));
    decoding(key, read, false, None, (true, false))
}

/// The picker closes: its sample stops, and it is dropped, with a pick still decoding.
fn close(state: &mut State, audio: &mut AudioLink) {
    if let Some(picker) = &mut state.picker {
        picker.closing();
        preview(picker, audio);
    }
    state.picker = None;
    (state.loading, state.closing) = (None, false);
}

/// A fresh picker over the user folder, our bundled `Samples` and imported content's `Drum Samples` in `files`,
/// with `Import` where `files` takes one ([`ProjectFiles::imports_audio`]): into `My Samples`.
pub(crate) fn picker(files: &ProjectFiles) -> PresetPicker {
    let user = files.user_dir().map(Path::to_owned);
    let ours = Path::new(ROOT).join(SAMPLES);
    PresetPicker::new(TITLE, user, SAMPLE_EXTS[0], false)
        .of_exts(&SAMPLE_EXTS)
        .with_tags()
        .with_factory(std::iter::once(ours).chain(files.content_folder(DRUM_SAMPLES)))
        .with_import(files.imports_audio())
        .recalled()
}

/// Where pad `pad` of the kit `was` is in `now`: at its place, or where its slot went. `None` once it is gone.
fn moved_pad(was: &DrumKit, now: &DrumKit, pad: u8) -> Option<u8> {
    let slot = was.slots.get(usize::from(pad))?;
    let same = |s: &SamplerSlot| s == slot;
    if was.slots.len() == now.slots.len() && !now.slots.iter().any(same)
        || now.slots.get(usize::from(pad)).is_some_and(same)
    {
        return Some(pad);
    }
    u8::try_from(now.slots.iter().position(same)?).ok()
}

/// Draws the picker for `channel`'s pad `pad` (`None`: a new pad, which the first pick adds and later picks reload),
/// modal, over the left of the screen, opening at the folder of the pad's sample with its row in view (at the root
/// without one), and gives the pad each pick once it is decoded, with no undo step; the pad becomes the drum editor's
/// (`drums`) current row. It stays open after a pick; the X, a click outside, Escape, or the channel's kit being gone
/// or changed by anything else close it. The app re-keys `channel` when channels move.
///
/// In the app's look the drum editor it was opened from stays in reach over it (owner, 1.1.): steps are set while sounds
/// are tried, and the editor's `+` or a row's `Load sample` say what the next pick is for. It then goes on over a
/// changed kit, its pad where that went.
pub fn show(
    state: &mut State,
    drums: &mut drum_editor::State,
    ui: &mut egui::Ui,
    app: &mut AppCtx,
    channel: usize,
    pad: &mut Option<u8>,
) -> Option<Nav> {
    let kit = (app.song.channels.get(channel)).and_then(|c| c.drum_kit.as_ref());
    // Not one that lies under a rack.
    let (rack, front) = (app.regions.rack, app.regions.front);
    let room = drums.live(ui.ctx(), channel).filter(|room| {
        let seen = room.shrink(app.cx.m.u(0.6));
        crate::ui::sheet::styled(&app.cx)
            && (!rack.intersect(seen).is_positive() || front.contains_rect(seen))
    });
    // The handle over the editor too: it is pulled while the browser is open (owner, 2.1.).
    let room = room.map(|room| {
        let rim = ui.ctx().read_response(crate::ui::split::rim_id());
        let rim = rim.filter(|r| r.interact_rect.y_range().contains(room.top()));
        rim.map_or(room, |r| room.with_min_y(r.interact_rect.top()))
    });
    let live = room.is_some();
    if live
        && let (Some(now), Some(was)) = (kit, state.kit.as_ref())
        && now != was
    {
        let moved = |p: Option<u8>| p.and_then(|p| moved_pad(was, now, p));
        (*pad, state.aim) = (moved(*pad), moved(state.aim));
        state.kit = Some(now.clone());
    }
    let mut start = None;
    if opening(state, ui) {
        state.kit = kit.cloned();
        // The row it is for, or the last one with the `+` after it, shows above the browser.
        let last = kit.map_or(0, |k| k.slots.len().saturating_sub(1));
        drums.reveal_row(pad.map_or(last, usize::from));
        // A pad with a sample opens at its folder, its row in view; an empty pad at the root, and so does a built-in
        // one-shot, which no folder lists.
        let path = pad.and_then(|p| kit?.slots.get(usize::from(p))?.file.path.as_ref());
        start = path.and_then(|p| app.files.resolve(p));
    }
    if kit.is_none() || kit != state.kit.as_ref() {
        close(state, app.audio);
        return Some(Nav::Close);
    }
    // The pad's slot as the pick will leave it.
    let at = pad.map(usize::from);
    let slot = |song: &Song, path: &Path, files: &ProjectFiles| {
        let mut kit = song.channels.get(channel)?.drum_kit.clone()?;
        let row = load_sample(&mut kit, at, path, files)?;
        Some(PickFor::Pad(kit.slots.swap_remove(row)))
    };
    // The title says which pad the pick is for.
    let whose = at.and_then(|row| {
        let kit = kit?;
        let name = crate::ui::drums::lane_title(kit.slots.get(row)?).to_owned();
        Some((name, crate::ui::drums::lane_color(kit, row)))
    });
    if let Some(picker) = &mut state.picker {
        picker.beside(room);
        if live {
            let new = || {
                (
                    "a new drum".to_owned(),
                    app.cx.theme.colors.accent.to_color32(),
                )
            };
            let (name, color) = whose.clone().unwrap_or_else(new);
            picker.for_what("Load sample", &name, color);
        }
    }
    let make = |files: &ProjectFiles| {
        let mut picker = picker(files);
        if let Some((name, color)) = &whose {
            picker.for_what("Load sample", name, *color);
        }
        if let Some(file) = &start {
            picker.reveal(&*files.sample_library(), file);
        }
        picker
    };
    let shown = pick(state, ui, app, make, (true, false, None), slot);
    if std::mem::take(&mut state.fresh) {
        state.aim = *pad;
    }
    let (path, decoded) = match shown {
        Shown::Open => return None,
        Shown::Closed => return Some(Nav::Close),
        Shown::Picked(path, decoded) => (path, *decoded),
    };
    let aim = state.aim;
    let kit = app.song.channels[channel].drum_kit.as_mut();
    if let Some(kit) = kit
        && let Some(row) = load_sample(kit, aim.map(usize::from), &path, app.files)
    {
        // What the user said a sample is has its colour on the lane too; its name cannot tell it.
        if let Some(tag) = state.picker.as_ref().and_then(|p| p.said(&path)) {
            let c = crate::ui::modules_browser::tag_tint(tag)
                .base()
                .to_color32();
            kit.slots[row].file.lane_color = Some([c.r(), c.g(), c.b()]);
        }
        // Rack state: no undo step. A pick into a pad that was there (the pad icon's) sets no song-changed flag; Add
        // Drum's pick, which adds the pad, sets it, and its later picks reload that pad with the flag already set.
        if aim.is_none() {
            app.files.song_changed();
            drums.reveal_row(row);
        }
        if *pad == aim {
            *pad = u8::try_from(row).ok();
        }
        state.kit = Some(kit.clone());
        drums.select_row(app.song, row);
        // A new pick tries the samples missing before again, and has the one the worker decoded.
        app.audio.samples.forget_missing();
        app.audio.samples.absorb(decoded.samples);
        app.pick_loaded();
    }
    landed(state, app.audio)
}

/// Draws the picker for the sampler slot of the audio clip `key` (the audio clip editor's sample row icon button), as
/// [`show`] does for a pad, and gives the slot each pick ([`load_clip_sample`]) with the file's tempo as the decode
/// reads it; a clip without a slot gets the default one first. No undo step. The X, a click outside, Escape, or the
/// clip being gone close it. The app re-keys `key` when channels or tracks move.
pub fn show_clip(
    state: &mut State,
    ui: &mut egui::Ui,
    app: &mut AppCtx,
    key: ClipKey,
) -> Option<Nav> {
    opening(state, ui);
    if key.clip(app.song).is_none() {
        close(state, app.audio);
        return Some(Nav::Close);
    }
    let slot = |song: &Song, path: &Path, files: &ProjectFiles| {
        let clip = key.clip(song)?;
        let worked = clip.file.sample.as_deref().map(|s| s.solo(s.picked()));
        clip_pick(worked, song, path, files)
    };
    let (path, decoded) = match pick(state, ui, app, picker, (true, false, None), slot) {
        Shown::Open => return None,
        Shown::Closed => return Some(Nav::Close),
        Shown::Picked(path, decoded) => (path, *decoded),
    };
    let tempo = decoded.wave.as_ref().and_then(|w| w.data.meta.tempo);
    let bpm = app.song.tempo_bpm;
    let samples = &mut app.audio.samples;
    if let Some(clip) = sample_row::clip_mut(app.song, key)
        && let Some(slot) = clip.file.sample.as_deref_mut()
        && slot.lanes() > 1
    {
        // The lane that is worked on gets it, as long as the clip is.
        let lane = slot.picked();
        if load_lane(slot, lane, &path, app.files, (tempo, bpm), |_| {
            samples.forget_missing();
            samples.absorb(decoded.samples);
            samples
        }) {
            app.files.song_changed();
            app.pick_loaded();
        }
        return landed(state, app.audio);
    }
    if let Some(clip) = sample_row::clip_mut(app.song, key) {
        let mut slot = clip.file.sample.as_deref().cloned().unwrap_or_default();
        if load_clip_sample(&mut slot, &path, app.files, tempo, bpm) {
            clip.file.sample = Some(Box::new(slot));
            app.audio.samples.forget_missing();
            app.audio.samples.absorb(decoded.samples);
            // A change.
            app.files.song_changed();
            app.pick_loaded();
        }
    }
    landed(state, app.audio)
}

/// Issue #64: the picker of the playlist clip's `More...` `Replace sample...` for
/// the audio clip `key`, as [`show_clip`]'s, but a pick only plays in the sample strip, so picks can be compared. Its
/// close (the X, a click outside, Escape) hands the last pick that decoded to the app ([`State::replace`]), which
/// marks every clip playing the clip's sample on the playlist, asks `Replace the sample in N clips?`, and on `Replace` gives them the
/// file ([`replace_sample`]), one undo step. Only this clip's sample stays the sample row's icon ([`show_clip`]). The
/// clip being gone closes it with no pick.
pub fn show_replace(
    state: &mut State,
    ui: &mut egui::Ui,
    app: &mut AppCtx,
    key: ClipKey,
) -> Option<Nav> {
    opening(state, ui);
    if key.clip(app.song).is_none() {
        close(state, app.audio);
        return Some(Nav::Close);
    }
    let slot = |song: &Song, path: &Path, files: &ProjectFiles| {
        clip_pick(
            key.clip(song)?.file.sample.as_deref().cloned(),
            song,
            path,
            files,
        )
    };
    let nav = match pick(state, ui, app, picker, (true, false, None), slot) {
        Shown::Open => return None,
        Shown::Closed => Some(Nav::Close),
        Shown::Picked(path, decoded) => {
            let tempo = decoded.wave.as_ref().and_then(|w| w.data.meta.tempo);
            state.picked = decoded.error.is_none().then_some((path, tempo));
            app.audio.samples.forget_missing();
            app.audio.samples.absorb(decoded.samples);
            landed(state, app.audio)
        }
    };
    if nav.is_some() {
        let picked = state.picked.take();
        state.replace = picked.map(|(path, tempo)| Replace { key, path, tempo });
    }
    nav
}

/// The audio clips of `song` playing the sample `key` ([`SampleKey::of_slot`]), in any of their lanes, in song order.
pub(crate) fn playing(song: &Song, key: &SampleKey) -> Vec<ClipRef> {
    let plays = |c: &&Clip| {
        let slot = c.file.sample.as_deref();
        slot.is_some_and(|s| (s.sounds()).any(|s| SampleKey::of_slot(s).as_ref() == Some(key)))
    };
    let mut clips = Vec::new();
    for (channel, c) in song.channels.iter().enumerate() {
        for (lane, l) in (c.lanes.iter().enumerate()).filter(|(_, l)| l.kind == LaneKind::Audio) {
            let at = |c: &Clip| ClipRef {
                channel,
                lane,
                id: c.id,
            };
            clips.extend(l.clips.iter().filter(plays).map(at));
        }
    }
    clips
}

/// `Replace sample...`'s `Replace` ([`show_replace`]): every audio clip of `song` playing the sample `from` takes the
/// file at `path` as a clip's own pick gives it ([`load_clip_sample`]: SYNC by the file's `tempo`; its folder and rate
/// are the loader's). What is the clip's stays: its place, its length (one that followed its sample is pinned to what
/// it showed), its Level, Pan, Speed, Pitch and REV, its envelopes, and its channel's effects and automation. Each is
/// then fitted to its new sample ([`fit_audio_clip`]: @28 and the loop, which `samples` loads), and a content offset at
/// or past the new sample's end goes back to its start (clamped to the end, it would play nothing until its loop comes
/// round). Returns whether any clip took the file: none does for a file outside the user and content folders.
pub(crate) fn replace_sample(
    song: &mut Song,
    from: &SampleKey,
    path: &Path,
    files: &ProjectFiles,
    tempo: Option<f32>,
    samples: &mut SampleCache,
) -> bool {
    let (bpm, bar, clips) = (
        song.tempo_bpm,
        song.time_sig.bar_beats(),
        playing(song, from),
    );
    for &r in &clips {
        let Some(clip) = sample_row::clip_mut(song, r.into()) else {
            continue;
        };
        let shown = clip.visible_ticks() / f64::from(PPQ);
        let Some(slot) = clip.file.sample.as_deref_mut() else {
            continue;
        };
        // The same file for each: the first one not taking it is the first clip, unchanged.
        let mut took = true;
        slot.each_sound(|slot| {
            if SampleKey::of_slot(slot).as_ref() == Some(from) {
                took &= load_clip_sample(slot, path, files, tempo, bpm);
            }
        });
        if !took {
            return false;
        }
        if clip.visible_len_beats <= 0.0 {
            clip.visible_len_beats = shown;
        }
    }
    samples.load_live(song, song, &sample_cache::reader(files));
    for &r in &clips {
        if let Some(clip) = sample_row::clip_mut(song, r.into()) {
            // A clip's other lanes last as long as its first one does now.
            if let Some(slot) = clip.file.sample.as_deref_mut() {
                slot.fit_lanes(0, |s| sound_seconds(samples, s));
            }
            fit_audio_clip(clip, samples, bpm, bar);
            if clip.offset_beats >= clip.file.source_len_beats {
                clip.offset_beats = 0.0;
            }
        }
    }
    !clips.is_empty()
}

/// Draws the picker a tap on an empty cell of the current audio track opens, for `channel`'s audio lane `lane` at song
/// tick `tick`. The first pick makes an audio clip there holding it ([`load_clip_sample`], fitted to the sample:
/// [`fit_audio_clip`]), one undo step; each later pick reloads that clip, with none, so the whole browse is one clip
/// and one step. It stays open; the X, a click outside, Escape, or the lane being gone or no audio lane close it. The
/// app re-keys `channel` and `lane` when they move.
pub fn show_track(
    state: &mut State,
    ui: &mut egui::Ui,
    app: &mut AppCtx,
    (channel, lane, tick): (usize, usize, u32),
) -> Option<Nav> {
    opening(state, ui);
    let audio = (app.song.channels.get(channel)).and_then(|c| c.lanes.get(lane));
    if audio.is_none_or(|l| l.kind != LaneKind::Audio) {
        close(state, app.audio);
        return Some(Nav::Close);
    }
    // The slot the pick goes into: the clip the browse made, or a new one's.
    let made = state.made;
    let slot = |song: &Song, path: &Path, files: &ProjectFiles| {
        let clips = &song.channels.get(channel)?.lanes.get(lane)?.clips;
        let clip = made.and_then(|id| clips.iter().find(|c| c.id == id));
        let sample = clip.and_then(|c| c.file.sample.as_deref().cloned());
        clip_pick(sample, song, path, files)
    };
    let (path, decoded) = match pick(state, ui, app, picker, (true, false, None), slot) {
        Shown::Open => return None,
        Shown::Closed => return Some(Nav::Close),
        Shown::Picked(path, decoded) => (path, *decoded),
    };
    let tempo = decoded.wave.as_ref().and_then(|w| w.data.meta.tempo);
    let (bpm, bar) = (app.song.tempo_bpm, app.song.time_sig.bar_beats());
    let l = &mut app.song.channels[channel].lanes[lane];
    let made = state
        .made
        .and_then(|id| l.clips.iter().position(|c| c.id == id));
    let old = made.and_then(|i| l.clips[i].file.sample.as_deref().cloned());
    let mut slot = old.unwrap_or_default();
    if !load_clip_sample(&mut slot, &path, app.files, tempo, bpm) {
        return landed(state, app.audio);
    }
    app.audio.samples.forget_missing();
    app.audio.samples.absorb(decoded.samples);
    let clip = match made {
        Some(i) => &mut l.clips[i],
        None => l.add_clip(tick, f64::from(bar)),
    };
    clip.file.sample = Some(Box::new(slot));
    fit_audio_clip(clip, &app.audio.samples, bpm, bar);
    state.made = Some(clip.id);
    match made {
        None => app.song_edited(true),
        // A change.
        Some(_) => {
            app.files.song_changed();
            app.pick_loaded();
        }
    }
    landed(state, app.audio)
}

/// Draws the sample browser (the transport's button): the library's samples, over the left of the screen. A pick plays in the
/// sample strip and loads nothing; a long press and a drag on a row drags the file out to the playlist or a drum lane
/// ([`crate::ui::file_drag`]), which hides the browser for the drag. The X, a click outside or Escape close it.
pub fn show_browser(state: &mut State, ui: &mut egui::Ui, app: &mut AppCtx) -> Option<Nav> {
    opening(state, ui);
    match pick(state, ui, app, picker, (true, false, None), |_, _, _| None) {
        Shown::Open => None,
        Shown::Closed => Some(Nav::Close),
        Shown::Picked(..) => landed(state, app.audio),
    }
}

/// Draws the picker for the module with instance id `module` on `channel`, modal, over the left of the screen
/// ([`State`] as [`show`]'s), and gives the module its pick once it is decoded: its `CSTM` `PATH` names the file
/// ([`load_pick`], as the preset picker's shape pick), one final song edit: a new engine, which plays it, and no undo
/// step for the module (the rack is not covered by undo); a Slicer with its AUTO flag on also gets AUTO's clip, an undo
/// step, into `held` (the channel's piano roll clip) first ([`write_auto_clip`]). `Import` keeps a file in `My Samples`
/// and stays open, as [`show`]'s. A 3x Osc's pick (once it lands), the X, a click outside, Escape, or the module being
/// gone or now another type close it; only a pick changes the song (a cancelled `Custom` stays, silent without a file).
/// A file that does not decode shows `Failed to load project file` with its error in the picker's place and changes
/// nothing (a failure leaves the old table). The app re-keys `channel` when channels move.
///
/// Issue #52: a built-in Lemon plugin's editor asks for its sample this way where there is no file dialog (Android, the
/// browser): its pick or its close answers the editor ([`lemon_pick`]), which opens the file itself.
///
/// Issue #93: any other module's picker (a Slicer's, an osc's, FM's) stays open. Each pick goes into the module at once and
/// plays in the sample strip (not while the song plays: there the module is heard); the strip's key is OK, which keeps it
/// and closes, one edit and one undo step for the whole browse. Any other close (the X, a click outside, Back) gives the
/// module back what it had (owner, 31.12.). A plugin's editor cannot be given its old sample back: it takes the last pick
/// with OK only.
pub fn show_module(
    state: &mut State,
    ui: &mut egui::Ui,
    app: &mut AppCtx,
    channel: usize,
    module: i32,
    held: Option<(usize, u32)>,
) -> Option<Nav> {
    // An FM source of the MOD bar takes a wavetable as the Wavetable Osc does.
    let source = (app.song.channels.get(channel)).and_then(|c| {
        (c.file.mods.iter()).position(|s| crate::song::mods::instance(s.id) == module)
    });
    let type_id = match source {
        Some(_) => Some(honeydew_audio::wavetable_osc::WAVETABLE_OSC),
        None => app.song.find_module(channel, module).map(|m| m.type_id),
    };
    if opening(state, ui) {
        state.module_type = type_id;
        state.kept = false;
        state.before = Before::of(app.song, channel, module).map(Box::new);
    }
    let Some(type_id) = type_id.filter(|&t| Some(t) == state.module_type) else {
        close(state, app.audio);
        return Some(Nav::Close);
    };
    let make = |files: &ProjectFiles| module_picker(files, type_id);
    // A 3x Osc's closes on a pick, so no sample strip: hidden, it waits for the pick to land. Any other previews its picks
    // in the strip (a wavetable as a sweep) and loads the last one on its close.
    let shape = type_id == three_osc::TYPE_ID;
    let into = |song: &Song, path: &Path, files: &ProjectFiles| {
        slicer_pick(song.find_module(channel, module)?, path, files)
    };
    let plugin = (app.song.find_module(channel, module)).is_some_and(|m| m.file.plugin.is_some());
    let shown = pick(state, ui, app, make, (!shape, shape, Some(type_id)), into);
    let (path, decoded) = match shown {
        Shown::Open => return None,
        // A 3x Osc's and a plugin's close on their pick; the last of a plugin's counts.
        Shown::Picked(path, decoded) if shape || plugin => {
            if !state.closing {
                state.last = Some((path, decoded));
                return None;
            }
            (path, *decoded)
        }
        Shown::Closed if shape || plugin => match state.last.take().filter(|_| state.kept) {
            Some((path, decoded)) => (path, *decoded),
            None => {
                lemon_pick(app, channel, module, None);
                state.before = None;
                return Some(Nav::Close);
            }
        },
        Shown::Picked(path, decoded) => {
            // One that does not go in leaves what was there, and says so once it is to be kept.
            let done = apply(app, channel, (module, source), &path, *decoded);
            if done.is_ok() {
                app.pick_loaded();
            }
            state.failed = done.err();
            if !state.closing {
                return None;
            }
            return finish(state, app, (channel, module), held);
        }
        Shown::Closed => return finish(state, app, (channel, module), held),
    };
    close(state, app.audio);
    (state.last, state.before) = (None, None);
    // ponytail: the picker decoded the pick for nothing here (the plugin decodes it again); skip that if it ever drags.
    if lemon_pick(app, channel, module, Some(&path)) {
        return Some(Nav::Close);
    }
    match apply(app, channel, (module, source), &path, decoded) {
        Err(err) => Some(outcome(Err(err))),
        Ok(()) => {
            app.song_edited(true);
            Some(Nav::Close)
        }
    }
}

/// A module's picker is over: with OK what went in stays, one final edit, else the module gets back what it had.
fn finish(
    state: &mut State,
    app: &mut AppCtx,
    (channel, id): (usize, i32),
    held: Option<(usize, u32)>,
) -> Option<Nav> {
    close(state, app.audio);
    let failed = state.failed.take();
    let changed = state.before.as_ref().is_some_and(|b| {
        Before::of(app.song, channel, id)
            .is_some_and(|now| (&now.module, &now.source) != (&b.module, &b.source))
    });
    if !state.kept {
        if state.put_back(app.song) && changed {
            app.pick_loaded();
        }
        return Some(Nav::Close);
    }
    (state.kept, state.before) = (false, None);
    if let Some(err) = failed {
        return Some(outcome(Err(err)));
    }
    if changed {
        if (app.song.find_module(channel, id))
            .is_some_and(|m| crate::audio_engine::slicer::plays_slices(m.type_id))
        {
            // A Slicer's new loop is a re-detect: AUTO's clip, the edit's undo step.
            let read = sample_cache::reader(app.files);
            let samples = &mut app.audio.samples;
            write_auto_clip(app.song, channel, id, samples, &read, false, held);
        }
        app.song_edited(true);
    }
    Some(Nav::Close)
}

/// Gives the module `id` of `channel` (with `source`: that FM source of the MOD bar) the picked file, or says why not.
fn apply(
    app: &mut AppCtx,
    channel: usize,
    (id, source): (i32, Option<usize>),
    path: &Path,
    decoded: Decoded,
) -> Result<(), String> {
    // Ours always render; any other file must decode.
    if let Some(err) = decoded.error {
        return Err(err);
    }
    let shorthand = module_path(app.files, path);
    let c = app.song.channels.get_mut(channel).ok_or(String::new())?;
    if source.is_some() || c.rack.get(id).is_some_and(|m| takes_table(m.type_id)) {
        // A wavetable: its frames go into the module, for the oscillator that asked.
        let wave = decoded.wave.as_ref();
        let table = wave.and_then(|wave| table_from_sample(&wave.data, path));
        let table = table.ok_or(TOO_SHORT)?;
        remember_table(channel, id, path);
        if let Some(at) = source {
            let ours = factory_item(path);
            let source = &mut c.file.mods[at];
            source.picks[crate::song::mods::SHAPE] = honeydew_audio::fm_tone::TABLE as u8;
            source.ours = ours.map_or(source.ours, |item| item as u8);
            source.table = ours.is_none().then_some(table);
        } else if let Some(module) = c.rack.get_mut(id) {
            if module.type_id == honeydew_audio::wavetable_osc::WAVETABLE_OSC {
                give_table(module, path, table);
            } else {
                let osc = usize::from(module.file.table_target.min(1));
                module.file.tables[osc] = Some(table);
            }
        }
        return Ok(());
    }
    if let Some(module) = c.rack.get_mut(id)
        && load_pick(module, path, &[], shorthand).is_ok()
    {
        // A Slicer starts its new loop from its defaults.
        crate::audio_engine::slicer::defaults_for_new_loop(module);
        // A new pick tries the samples missing before again, and has the loop or table the worker made.
        app.audio.samples.forget_missing();
        app.audio.samples.absorb(decoded.samples);
    }
    Ok(())
}

/// What a picked file that is no wavetable shows: too short to make a table.
const TOO_SHORT: &str = "The file is too short for a wavetable.";

/// The GM Synth's module type.
const GM_SYNTH: u16 = 2;

/// What module type `type_id` picks is a wavetable.
fn takes_table(type_id: u16) -> bool {
    type_id == GM_SYNTH || type_id == honeydew_audio::wavetable_osc::WAVETABLE_OSC
}

/// The wavetable a picked file's `sample` makes: its channels mixed to mono and cut into frames
/// ([`honeydew_audio::wavetable::cycles_from_samples`]: 2048 a frame when the length says so, else one cycle), 16 bits a
/// point, named by the file's name without its extension. `None` for a file too short.
pub(crate) fn table_from_sample(
    sample: &SampleData,
    path: &Path,
) -> Option<crate::song::TableData> {
    // A cut of a sample does not end where it began: played over and over, the jump at the turn of every cycle clicks
    // at the pitch. A ramp that takes the jump out closes each frame (Serum's "crossfade the ends", the cheap way).
    let cycles = ridges::cycles(sample)?;
    let name = path.file_stem()?.to_string_lossy();
    crate::song::TableData::new(
        &name,
        cycles[0].len(),
        honeydew_audio::wavetable::quantize(&cycles),
    )
}

/// Subtracts a straight ramp from `cycle` so that the sample after its last one (its first, as it repeats) follows on
/// without a jump: a frame cut out of a sample ends where it began, and does not click at the turn of the cycle.
pub(crate) fn close_cycle(cycle: &mut [f32]) {
    let n = cycle.len();
    if n < 2 {
        return;
    }
    let jump = cycle[n - 1] - cycle[0];
    for (i, v) in cycle.iter_mut().enumerate() {
        *v -= jump * i as f32 / n as f32;
    }
}

/// Answers the file request of the editor of module `module` on `channel` with `path` (`None`: cancelled) when it is a
/// built-in Lemon plugin's: the plugin opens the file itself, handed over first when this session keeps it in memory
/// (the web's). Whether it is one.
fn lemon_pick(app: &mut AppCtx, channel: usize, module: i32, path: Option<&Path>) -> bool {
    let Some(channel) = app.song.channels.get(channel) else {
        return false;
    };
    let lemon = (channel.rack.get(module))
        .and_then(|m| m.file.plugin.as_deref())
        .and_then(crate::plugins::builtin::of);
    let editor = crate::plugins::lemon_open(channel.id, module);
    let (Some(_), Some(editor)) = (lemon, editor) else {
        return false;
    };
    if let Some(path) = path
        && app.files.disk_user_dir().is_none()
        && let Ok(bytes) = app.files.read_user_file(path)
    {
        os_engine::sample::provide(path, bytes);
    }
    let answer = path.map(|p| os_plugkit::embed::Answer::Text(p.to_string_lossy().into_owned()));
    os_plugkit::embed::answer(editor as _, answer);
    true
}

/// A clip's or audio track's pick into its slot (`slot`, the default one when it has none): the slot takes the file
/// ([`load_clip_sample`]), to be SYNCed at the song's BPM once the worker reads the file's tempo. `None` when it
/// cannot.
fn clip_pick(
    slot: Option<SamplerSlot>,
    song: &Song,
    path: &Path,
    files: &ProjectFiles,
) -> Option<PickFor> {
    let (mut slot, bpm) = (slot.unwrap_or_default(), song.tempo_bpm);
    load_clip_sample(&mut slot, path, files, None, bpm).then_some(PickFor::Clip(slot, bpm))
}

/// Decodes the audio files `paths` dropped on the playlist (`ui::file_drag`) on the worker ([`spawn`]), each for a new
/// audio clip's slot as an audio track's pick decodes it ([`clip_pick`]); a file the slot does not take is left out.
pub(crate) fn drop_decode(
    song: &Song,
    paths: Vec<PathBuf>,
    files: &ProjectFiles,
) -> Receiver<Vec<(PathBuf, Decoded)>> {
    let jobs: Vec<_> = (paths.iter())
        .filter_map(|path| {
            let into = clip_pick(None, song, path, files)?;
            let (key, read) = (sample_key(files, path), pick_bytes(files, path));
            Some((path.clone(), key, read, into))
        })
        .collect();
    spawn(move || {
        (jobs.into_iter())
            .map(|(path, key, read, into)| {
                (path, decode_pick(key, read(), false, Some(into), None))
            })
            .collect()
    })
}

/// Decodes the file `path` dropped on pad `pad` of drum channel `channel` on the worker (Tag 4; `pad` = the kit's size: a new pad), the pad's slot made ready as a
/// pick into it makes it ([`show`]); the decode in a list of one, as [`drop_decode`]'s. `None` for a channel with no such pad
/// or a file the slot does not take.
pub(crate) fn drop_decode_pad(
    song: &Song,
    (channel, pad): (usize, usize),
    path: &Path,
    files: &ProjectFiles,
) -> Option<Receiver<Vec<(PathBuf, Decoded)>>> {
    let mut kit = song.channels.get(channel)?.drum_kit.clone()?;
    // A pad past the last one is the "new pad" row under the kit: the file makes a pad of its own.
    let at = (pad < kit.slots.len()).then_some(pad);
    let row = load_sample(&mut kit, at, path, files)?;
    let into = PickFor::Pad(kit.slots.swap_remove(row));
    let (key, read) = (sample_key(files, path), pick_bytes(files, path));
    let path = path.to_owned();
    Some(spawn(move || {
        let decoded = decode_pick(key, read(), false, Some(into), None);
        vec![(path, decoded)]
    }))
}

/// Decodes the loop `path` dropped on the Slicer with instance id `id` on channel `channel` on the worker, as a pick of it
/// decodes ([`slicer_pick`] gives the Sensitivity the worker slices at); the decode in a list of one, as [`drop_decode`]'s.
/// `None` for a channel without such a Slicer or a file it does not take.
pub(crate) fn drop_decode_slicer(
    song: &Song,
    (channel, id): (usize, i32),
    path: &Path,
    files: &ProjectFiles,
) -> Option<Receiver<Vec<(PathBuf, Decoded)>>> {
    let module = song.channels.get(channel)?.rack.get(id)?;
    // The other instruments take the file as it is.
    let into = slicer_pick(module, path, files);
    if into.is_none() {
        load_pick(&mut module.clone(), path, &[], module_path(files, path)).ok()?;
    }
    let (key, read) = (sample_key(files, path), pick_bytes(files, path));
    let path = path.to_owned();
    Some(spawn(move || {
        let decoded = decode_pick(key, read(), false, into, None);
        vec![(path, decoded)]
    }))
}

/// The decode of a file dropped on a Wavetable Osc's picture, on a worker: `None` when `id` of `channel` is no such
/// osc.
pub(crate) fn drop_decode_table(
    song: &Song,
    (channel, id): (usize, i32),
    path: &Path,
    files: &ProjectFiles,
) -> Option<Receiver<Vec<(PathBuf, Decoded)>>> {
    let module = song.channels.get(channel)?.rack.get(id)?;
    (module.type_id == honeydew_audio::wavetable_osc::WAVETABLE_OSC).then_some(())?;
    let (key, read) = (sample_key(files, path), pick_bytes(files, path));
    let path = path.to_owned();
    Some(spawn(move || {
        let decoded = decode_pick(key, read(), false, None, None);
        vec![(path, decoded)]
    }))
}

/// Gives the Wavetable Osc `id` of channel `channel` the dropped file `path` (as its decode left it) as its custom
/// table and sets its Table to `Custom`, as the picker's pick does. `false`, and nothing changed, for a file that did
/// not decode, is too short for a table, or a module that is no osc.
pub(crate) fn drop_table(
    song: &mut Song,
    (channel, id): (usize, i32),
    path: &Path,
    decoded: &Decoded,
) -> bool {
    use honeydew_audio::wavetable_osc as w;
    let Some(module) = song
        .channels
        .get_mut(channel)
        .and_then(|c| c.rack.get_mut(id))
        .filter(|m| m.type_id == w::WAVETABLE_OSC)
    else {
        return false;
    };
    let Some(table) = (decoded.wave.as_ref()).and_then(|wave| table_from_sample(&wave.data, path))
    else {
        return false;
    };
    give_table(module, path, table);
    remember_table(channel, id, path);
    true
}

/// Gives the Wavetable Osc `module` the `table` of the file `path`: one of ours by its name, which costs the song nothing,
/// any other with all its waves.
fn give_table(module: &mut ModuleInstance, path: &Path, table: crate::song::TableData) {
    use honeydew_audio::wavetable_osc as w;
    let ours = factory_item(path);
    module.params[w::TABLE] = w::table_value(ours.unwrap_or(w::CUSTOM_TABLE));
    module.file.tables[0] = ours.is_none().then_some(table);
}

/// Which of our tables the sound file `path` is.
fn factory_item(path: &Path) -> Option<usize> {
    (0..honeydew_audio::wavetable_osc::CUSTOM_TABLE)
        .find(|&item| factory_table(item) == path)
        .filter(|_| crate::content::is_factory(path))
}

/// The sound file our table `item` is in the browser.
fn factory_table(item: usize) -> PathBuf {
    let name = honeydew_audio::wavetable_osc::table_name(item);
    Path::new(ROOT)
        .join(crate::content::WAVETABLES)
        .join(format!("{name}.wav"))
}

/// Gives the Wavetable Osc `module` a table nobody has heard yet, made of `seed` and far from the one it has now.
pub(crate) fn random_table(module: &mut ModuleInstance, seed: u64) -> bool {
    use honeydew_audio::wavetable_factory::random_table as made;
    use honeydew_audio::wavetable_osc as w;
    let old = module.file.tables[0].as_ref().map(|t| t.cycles());
    let (name, cycles) = made(seed, old.as_deref());
    let data = honeydew_audio::wavetable::quantize(&cycles);
    let Some(table) = crate::song::TableData::new(&name, cycles[0].len(), data) else {
        return false;
    };
    module.file.tables[0] = Some(table);
    module.params[w::TABLE] = w::table_value(w::CUSTOM_TABLE);
    true
}

/// The file each Wavetable Osc (channel, instance id) took its custom table from, for the arrows that step through the
/// files of its folder. Kept for this run of the app only: a loaded song holds the table, not where it came from.
static TABLE_FILES: std::sync::LazyLock<
    std::sync::Mutex<std::collections::HashMap<(usize, i32), PathBuf>>,
> = std::sync::LazyLock::new(Default::default);

fn remember_table(channel: usize, id: i32, path: &Path) {
    if let Ok(mut files) = TABLE_FILES.lock() {
        files.insert((channel, id), path.to_owned());
    }
}

/// The sound file after (`step` 1) or before (`step` -1) `current` in its folder, by name, wrapping round; `None` for a
/// folder that cannot be read or holds no other sound file.
pub(crate) fn neighbour_file(current: &Path, step: i32) -> Option<PathBuf> {
    let folder = current.parent()?;
    if crate::content::is_factory(current) {
        use crate::ui::main_menu::SongLibrary as _;
        let files = crate::content::factory().list(Some(folder)).ok()?;
        let at = files.iter().position(|e| e.path == current)?;
        let next = (at as i32 + step).rem_euclid(files.len() as i32) as usize;
        return Some(files[next].path.clone());
    }
    let mut files: Vec<PathBuf> = std::fs::read_dir(folder)
        .ok()?
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| {
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .map(str::to_lowercase);
            path.is_file() && ext.is_some_and(|e| SAMPLE_EXTS.contains(&e.as_str()))
        })
        .collect();
    files.sort_by_cached_key(|path| path.file_name().map(|n| n.to_string_lossy().to_lowercase()));
    let at = files.iter().position(|path| path == current)?;
    let next = (at as i32 + step).rem_euclid(files.len() as i32) as usize;
    (next != at).then(|| files.swap_remove(next))
}

/// Gives the Wavetable Osc `module` on `channel` the sound file next to (`step` 1) or before (-1) the one it took its
/// table from, in the same folder. From one of our own tables, or one whose file is not known (it came with the song, or
/// from the die), it goes on in ours. `false`, and nothing changed, when no other file makes a table.
pub(crate) fn step_table(channel: usize, module: &mut ModuleInstance, step: i32) -> bool {
    use honeydew_audio::wavetable_osc as w;
    let known = TABLE_FILES
        .lock()
        .ok()
        .and_then(|files| files.get(&(channel, module.instance_id)).cloned());
    // The file remembered is that of the table only while the table has its name.
    let item = w::table_item(module.params[w::TABLE]);
    let current = match &module.file.tables[0] {
        Some(table) if item == w::CUSTOM_TABLE => {
            known.filter(|path| path.file_stem().is_some_and(|s| *s == *table.name))
        }
        _ if item == w::CUSTOM_TABLE => None,
        _ => Some(factory_table(item)),
    };
    let current = current.or_else(|| Some(factory_table(w::BASIC_TABLE)));
    // Files that do not make a table (too short, unreadable) are skipped: up to the whole folder is tried.
    let mut from = current;
    for _ in 0..64 {
        let Some(path) = from.as_deref().and_then(|p| neighbour_file(p, step)) else {
            return false;
        };
        let plain = || ContentPath::Plain(path.to_string_lossy().into_owned());
        let key = SampleKey::of_path(&content_path(&path).unwrap_or_else(plain));
        let decoded = decode_pick(
            key,
            match crate::content::is_factory(&path) {
                true => Ok(Vec::new()),
                false => std::fs::read(&path).map_err(|e| e.to_string()),
            },
            false,
            None,
            None,
        );
        let table = decoded
            .wave
            .as_ref()
            .and_then(|wave| table_from_sample(&wave.data, &path));
        if let Some(table) = table {
            give_table(module, &path, table);
            remember_table(channel, module.instance_id, &path);
            return true;
        }
        from = Some(path);
    }
    false
}

/// Gives the Slicer `id` of channel `channel` the dropped loop `path`, as its decode (`decoded`) left it, as the picker's
/// pick does ([`show_module`]): its `PATH` names the file, `samples` takes the decode, and a Slicer with its AUTO flag on
/// gets AUTO's clip. `false`, and nothing changed, for a file that did not decode or the module does not take.
pub(crate) fn drop_slicer(
    song: &mut Song,
    (channel, id): (usize, i32),
    path: &Path,
    decoded: Decoded,
    files: &ProjectFiles,
    samples: &mut SampleCache,
) -> bool {
    let Some(module) = song
        .channels
        .get_mut(channel)
        .and_then(|c| c.rack.get_mut(id))
    else {
        return false;
    };
    if decoded.wave.is_none() || load_pick(module, path, &[], module_path(files, path)).is_err() {
        return false;
    }
    crate::audio_engine::slicer::defaults_for_new_loop(module);
    samples.forget_missing();
    samples.absorb(decoded.samples);
    let read = sample_cache::reader(files);
    write_auto_clip(song, channel, id, samples, &read, false, None);
    true
}

/// An audio clip at `tick` on the audio lane `lane` holding the dropped file `path`, as its decode (`decoded`) left it,
/// as an audio track's first pick makes one ([`show_track`]): fitted to its sample, which `samples` takes. Returns its
/// end tick; `None`, and no clip, for a file the slot does not take or that did not decode.
pub(crate) fn drop_clip(
    lane: &mut Lane,
    tick: u32,
    path: &Path,
    decoded: Decoded,
    files: &ProjectFiles,
    samples: &mut SampleCache,
    (bpm, bar): (f64, u32),
) -> Option<u32> {
    let tempo = decoded.wave.as_ref()?.data.meta.tempo;
    let mut slot = SamplerSlot::default();
    load_clip_sample(&mut slot, path, files, tempo, bpm).then_some(())?;
    samples.forget_missing();
    samples.absorb(decoded.samples);
    let clip = lane.add_clip(tick, f64::from(bar));
    clip.file.sample = Some(Box::new(slot));
    fit_audio_clip(clip, samples, bpm, bar);
    Some(tick.saturating_add(clip.visible_ticks().round() as u32))
}

/// A Slicer `module`'s pick of the loop `path`: the Sensitivity the pick leaves it ([`load_pick`]: its own, or a new
/// module's), at which the worker slices the loop. `None` for another module, or a file it does not take.
pub(super) fn slicer_pick(
    module: &ModuleInstance,
    path: &Path,
    files: &ProjectFiles,
) -> Option<PickFor> {
    let mut module = Some(module)
        .filter(|m| crate::audio_engine::slicer::plays_slices(m.type_id))?
        .clone();
    load_pick(&mut module, path, &[], module_path(files, path)).ok()?;
    Some(PickFor::Slicer(sensitivity(&module)))
}

/// A fresh picker for module type `type_id`'s sample: `My Files`, then its factory folders, ours first, then the imported
/// content's when it is there: the 3x Osc's shapes, the Slicer's loops (another type has none); with `Import` into `My
/// Samples` where `files` takes one, as [`picker`].
pub fn module_picker(files: &ProjectFiles, type_id: u16) -> PresetPicker {
    // The 3x Osc's shapes are a short list of its own. Every other sample module (DW Sampler, Slicer) gets the sample
    // browser of the drum pads: tags, search, Move to, and the last place it stood (owner, 12.12.), with the Slicer's
    // loops next to the samples.
    if type_id == three_osc::TYPE_ID {
        let factory = std::iter::once(Path::new(ROOT).join(SHAPES))
            .chain(files.content_folder("3xOsc Shapes"));
        return PresetPicker::new(
            TITLE,
            files.user_dir().map(Path::to_owned),
            SAMPLE_EXTS[0],
            false,
        )
        .of_exts(&SAMPLE_EXTS)
        .with_factory(factory)
        .with_import(files.imports_audio());
    }
    let factory: Vec<PathBuf> = match type_id {
        slicer::TYPE_ID => std::iter::once(Path::new(ROOT).join(LOOPS))
            .chain(files.content_folder("Loop Samples"))
            .collect(),
        _ => std::iter::once(Path::new(ROOT).join(SAMPLES))
            .chain(files.content_folder(DRUM_SAMPLES))
            .collect(),
    };
    let picker = PresetPicker::new(
        TITLE,
        files.user_dir().map(Path::to_owned),
        SAMPLE_EXTS[0],
        false,
    )
    .of_exts(&SAMPLE_EXTS)
    .with_tags()
    .with_factory(factory)
    .with_import(files.imports_audio());
    match takes_table(type_id) {
        true => picker.for_tag(Tag::Wavetable),
        false => picker.recalled(),
    }
}

/// The shorthand a module's `PATH` takes for the picked file `path`: our own `<built-in>/<rel>` is `@R@Built-in/<rel>`
/// ([`content_path`]), any other file its shorthand in `files` (`@L@`, or `@R@` for imported content). `None` for a
/// file outside them, which no `PATH` holds.
pub(crate) fn module_path(files: &ProjectFiles, path: &Path) -> Option<ContentPath> {
    content_path(path).or_else(|| files.shorthand(path))
}

/// Gives `slot` the sample file at `path`, in the user folder `user`: [`give_file`] with its user-root shorthand.
/// `None`, leaving `slot` as it was, for a file outside the user folder, which `PTH1` cannot hold.
pub(crate) fn give(slot: &mut SamplerSlot, path: &Path, user: &Path) -> Option<()> {
    let relative = path.strip_prefix(user).ok()?.to_str()?.replace('\\', "/");
    let shorthand = ContentPath::Shorthand {
        root: ContentRoot::User,
        relative,
    };
    give_file(slot, path, shorthand)
}

/// Gives `slot` the sample file at `path`, whose shorthand is `shorthand` (`@L@`, or `@R@` for imported content,
/// [`ProjectFiles::shorthand`]): its sample path, its folder and sample name (the file's, below that root) and its
/// `PRST` (the file's path and `<folder>/<name>`, as a module preset's is). A file in a library folder (Honeydew
/// change, #144) is named by its own path, and below the library folder's parent. The custom pad name (`MAIN`@1051) is
/// untouched; the clip's warp markers and slices go. `None`, leaving `slot` as it was, for a path with no name.
fn give_file(slot: &mut SamplerSlot, path: &Path, shorthand: ContentPath) -> Option<()> {
    let relative = match &shorthand {
        ContentPath::Shorthand { relative, .. } => relative.clone(),
        ContentPath::Plain(_) => {
            let root = crate::ui::main_menu::library::library_root_of(path)?;
            let below = path.strip_prefix(root.parent()?).ok()?;
            below.to_str()?.replace('\\', "/")
        }
    };
    let named = Path::new(&relative).with_extension("");
    let name = named.file_name()?.to_str()?.to_owned();
    let folder = named.parent()?.to_str()?.to_owned();
    slot.file.provenance = named.to_str()?.to_owned();
    (slot.name, slot.folder) = (name, folder);
    slot.file.path = Some(shorthand);
    // Markers and slices are of the old file.
    slot.file.edit = None;
    slot.file.flips = None;
    slot.file.preset_path = path.to_string_lossy().replace('\\', "/");
    Some(())
}

/// Gives `kit` the sample file at `path` ([`give_file`], its shorthand in `files`): the slot on pad `pad` takes it, or
/// (`None`) a new slot on the next free pad does. The custom pad name (`MAIN`@1051) is untouched: a new slot has none,
/// a loaded one keeps its own. Returns the pad, or `None` when nothing changed: no slot on `pad`, no free pad of the
/// [`PAD_COUNT`], or a file outside the user and content folders.
pub(crate) fn load_sample(
    kit: &mut DrumKit,
    pad: Option<usize>,
    path: &Path,
    files: &ProjectFiles,
) -> Option<usize> {
    match pad {
        Some(pad) => give_file(kit.slots.get_mut(pad)?, path, files.shorthand(path)?).map(|()| pad),
        None if kit.slots.len() < PAD_COUNT => {
            let mut slot = SamplerSlot::default();
            give_file(&mut slot, path, files.shorthand(path)?)?;
            kit.insert_slot(kit.slots.len(), slot);
            Some(kit.slots.len() - 1)
        }
        None => None,
    }
}

/// Gives an audio clip's `slot` the sample file at `path` ([`give_file`], its shorthand in `files`). A file with a
/// tempo (`tempo`, the decode's `meta.tempo`) turns SYNC on with ratio fileBPM/songBPM (`bpm`). Without one (or without
/// a song tempo) the ratio is 1.0, so the old sample's stretch does not carry over, and SYNC stays as it was. Returns
/// whether the slot took the file.
pub(crate) fn load_clip_sample(
    slot: &mut SamplerSlot,
    path: &Path,
    files: &ProjectFiles,
    tempo: Option<f32>,
    bpm: f64,
) -> bool {
    if files
        .shorthand(path)
        .and_then(|s| give_file(slot, path, s))
        .is_none()
    {
        return false;
    }
    sync(slot, tempo, bpm);
    true
}

/// Gives lane `lane` of a clip's `slot` the sample file at `path`, as [`load_clip_sample`] gives it to a clip with one sound, and
/// makes it as long as the clip; where it is the first lane, the others as long as that is now. `absorbed` takes the decode into
/// the cache it returns, which says how long the sounds are. Returns whether the lane took the file.
pub(crate) fn load_lane<'a>(
    slot: &mut SamplerSlot,
    lane: usize,
    path: &Path,
    files: &ProjectFiles,
    (tempo, bpm): (Option<f32>, f64),
    absorbed: impl FnOnce(()) -> &'a mut SampleCache,
) -> bool {
    let target = match lane.checked_sub(1) {
        Some(k) => (slot.file.comp.as_mut()).and_then(|c| c.lanes.get_mut(k)),
        None => Some(&mut *slot),
    };
    if !target.is_some_and(|t| load_clip_sample(t, path, files, tempo, bpm)) {
        return false;
    }
    let samples = absorbed(());
    slot.fit_lanes(lane, |s| sound_seconds(samples, s));
    true
}

/// How long the file of `slot` is, in seconds, once `samples` has it.
pub(crate) fn sound_seconds(samples: &SampleCache, slot: &SamplerSlot) -> Option<f64> {
    let sample = samples.get(&SampleKey::of_slot(slot)?)?;
    Some(sample.frames() as f64 / f64::from(sample.sample_rate.max(1)))
}

/// [`load_clip_sample`]'s SYNC: a file with a tempo (`tempo`) turns it on with ratio fileBPM/songBPM (`bpm`); without
/// one (or without a song tempo) the ratio is 1.0 and SYNC stays as it was.
fn sync(slot: &mut SamplerSlot, tempo: Option<f32>, bpm: f64) {
    slot.file.stretch_ratio = 1.0;
    if let Some(tempo) = tempo
        && bpm > 0.0
    {
        (slot.file.stretch_mode, slot.file.stretch_ratio) = (1, f64::from(tempo) / bpm);
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::project_files::mem::MemFiles;
    use crate::ui::drums::row_lines;

    /// The default kit (pads Kick … Crash, ids 1–8), its Snare with its own params.
    fn kit() -> DrumKit {
        let mut kit = DrumKit::default_kit();
        kit.slots[1].params[0] = 0.3;
        kit
    }

    fn user_path(relative: &str) -> ContentPath {
        ContentPath::Shorthand {
            root: ContentRoot::User,
            relative: relative.into(),
        }
    }

    #[test]
    fn a_pick_decodes_into_a_cache_of_its_own_or_says_why_not() {
        use crate::sample_cache::tests::wav;
        let key = SampleKey::File(user_path("My Samples/Wave.wav"));
        let bytes = || Ok(wav(&[0, 9000, 0, -9000]));
        // A sample: the cache holds it, and the strip its waveform.
        let sample = decode_pick(key.clone(), bytes(), false, None, None);
        assert_eq!(sample.samples.get(&key).map(|s| s.frames()), Some(4));
        assert_eq!(sample.wave.map(|w| w.data.frames()), Some(4));
        assert_eq!(sample.error, None);
        // A 3x Osc shape: its table only.
        let shape = decode_pick(key.clone(), bytes(), true, None, None);
        assert!(shape.samples.shape(&key).is_some() && shape.samples.get(&key).is_none());
        assert!(shape.wave.is_none() && shape.error.is_none());
        // A file that does not decode, or does not read: why.
        let broken = decode_pick(key.clone(), Ok(b"RIFF".to_vec()), false, None, None);
        assert!(broken.wave.is_none() && broken.error.is_some());
        let gone = decode_pick(key.clone(), Err("gone".into()), true, None, None);
        assert_eq!(gone.error.as_deref(), Some("gone"));
        // Ours render from code, with no bytes.
        let dust = SampleKey::of_path(&ContentPath::Shorthand {
            root: ContentRoot::App,
            relative: "Built-in/Loops/Dust Break 84.wav".into(),
        });
        let ours = decode_pick(dust, Ok(Vec::new()), false, None, None);
        assert!(ours.wave.is_some() && ours.error.is_none());
        // Issues #131, #153: a big file's first seconds go to the strip first, then the whole, the cache's; a stopped
        // decode makes nothing.
        let long = wav(&vec![1000; 5 * 44_100]);
        let (tx, parts) = std::sync::mpsc::channel();
        let alive = Arc::new(());
        let (parts_of, alive_of) = (tx, Arc::downgrade(&alive));
        let stream = Stream {
            parts: parts_of,
            alive: alive_of,
        };
        let picked = decode_pick(key.clone(), Ok(long.clone()), false, None, Some(&stream));
        let parts: Vec<_> = parts.try_iter().collect();
        let frames: Vec<_> = (parts.iter())
            .map(|(wave, whole)| (wave.data.frames(), *whole))
            .collect();
        let s = 44_100;
        assert_eq!(frames, [(2 * s, Some(5 * s)), (5 * s, None)]);
        let cached = picked.samples.get(&key).expect("cached");
        assert!(Arc::ptr_eq(&parts[1].0.data, &cached) && picked.error.is_none());
        drop(alive);
        let stopped = decode_pick(key.clone(), Ok(long), false, None, Some(&stream));
        assert!(stopped.wave.is_none() && stopped.samples.get(&key).is_none());
    }

    #[test]
    fn load_sample_gives_the_rows_slot_the_files_path_folder_and_name_and_keeps_its_custom_name() {
        // On the desktop: an absolute path in the user folder.
        let user = PathBuf::from("/home/me/studio");
        let files = ProjectFiles::on_disk(&user);
        let path = user.join("My Samples/Kicks/Big Kick.wav");
        let mut kit = kit();
        let before = kit.clone();
        assert_eq!(load_sample(&mut kit, Some(1), &path, &files), Some(1));
        let slot = &kit.slots[1];
        assert_eq!(
            slot.file.path,
            Some(user_path("My Samples/Kicks/Big Kick.wav"))
        );
        // The pad name lines: the file's folder over its name.
        assert_eq!(row_lines(slot), ("Kicks", "Big Kick"));
        assert_eq!(slot.folder, "My Samples/Kicks");
        // PRST: the source path, and `<folder>/<name>`.
        assert_eq!(
            slot.file.preset_path,
            "/home/me/studio/My Samples/Kicks/Big Kick.wav"
        );
        assert_eq!(slot.file.provenance, "My Samples/Kicks/Big Kick");
        // Nothing else changes: the slot's id and params, and the other slots.
        let mut rest = slot.clone();
        rest.name.clone_from(&before.slots[1].name);
        rest.folder.clone_from(&before.slots[1].folder);
        rest.file.path = None;
        (rest.file.preset_path, rest.file.provenance) = (String::new(), String::new());
        assert_eq!(rest, before.slots[1]);
        assert_eq!(kit.slots.len(), before.slots.len());
        assert_eq!(kit.slots[0], before.slots[0]);
        assert_eq!(kit.file, before.file);
        // A custom name stays, over no second line.
        kit.slots[0].file.custom_pad_name = "Mine".into();
        load_sample(&mut kit, Some(0), &path, &files);
        assert_eq!(kit.slots[0].file.custom_pad_name, "Mine");
        assert_eq!(
            (kit.slots[0].name.as_str(), row_lines(&kit.slots[0])),
            ("Big Kick", ("Mine", ""))
        );
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn the_root_lists_the_original_drum_samples_after_my_files() {
        use crate::project_files::CONTENT_FOLDER;
        use crate::project_files::content::tests::{Temp, fake_tree};
        use crate::ui::preset_picker::MY_FILES;
        let tmp = Temp::new("sample-picker");
        let names = |files: &ProjectFiles, path: &[&str]| {
            picker(files).names_in(&*files.sample_library(), path)
        };
        let files = ProjectFiles::on_disk(&tmp.0);
        assert_eq!(names(&files, &[]), [MY_FILES, "Wavetables"]);
        fake_tree(&tmp.0.join(CONTENT_FOLDER));
        assert_eq!(
            names(&files, &[]),
            [MY_FILES, "Wavetables", "Kick", "Snare"]
        );
        assert_eq!(names(&files, &["Kick"]), ["Gen Kick"]);
        assert_eq!(names(&files, &[MY_FILES]), ["My Recordings", "My Samples"]);
        let mut picked = picker(&files);
        picked.names_in(&*files.sample_library(), &["Snare"]);
        let path = picked.path_of("Gen Snare").unwrap();
        let mut kit = kit();
        assert_eq!(load_sample(&mut kit, Some(0), &path, &files), Some(0));
        assert_eq!(kit.slots[0].folder, "Drum Samples/Snare");
    }

    /// The rows of a 3x Osc's sample picker over `files`, once the folders `path` are opened.
    fn shape_rows(files: &ProjectFiles, path: &[&str]) -> Vec<String> {
        module_picker(files, three_osc::TYPE_ID).names_in(&*files.sample_library(), path)
    }

    #[test]
    fn a_three_osc_picker_lists_my_files_then_our_shapes_and_names_them_built_in() {
        use crate::ui::preset_picker::MY_FILES;
        // The web: no content folder.
        let files = ProjectFiles::with_provider(Box::new(MemFiles::default()));
        let shapes = ["Glass", "Grit", "Reed", "Thin Pulse", "Vowel A", "Vowel O"];
        assert_eq!(shape_rows(&files, &[]), [&[MY_FILES][..], &shapes].concat());
        let mut picked = module_picker(&files, three_osc::TYPE_ID);
        picked.names_in(&*files.sample_library(), &[]);
        let vowel = picked.path_of("Vowel A").unwrap();
        let app = |relative: &str| ContentPath::Shorthand {
            root: ContentRoot::App,
            relative: relative.into(),
        };
        assert_eq!(
            module_path(&files, &vowel),
            Some(app("Built-in/Shapes/Vowel A.wav"))
        );
        // Another module lists no shapes of ours.
        let other = module_picker(&files, 0).names_in(&*files.sample_library(), &[]);
        assert_eq!(other, [MY_FILES, "Wavetables"]);
        // A user file takes its user path; a file outside the folders none.
        let user = PathBuf::from("/home/me/studio");
        let disk = ProjectFiles::on_disk(&user);
        let mine = user.join("My Samples/Wave.wav");
        assert_eq!(
            module_path(&disk, &mine),
            Some(user_path("My Samples/Wave.wav"))
        );
        assert_eq!(module_path(&disk, Path::new("/tmp/Wave.wav")), None);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn the_original_3xosc_shapes_are_listed_with_ours() {
        use crate::project_files::CONTENT_FOLDER;
        use crate::project_files::content::tests::{Temp, fake_tree};
        use crate::ui::preset_picker::MY_FILES;
        let tmp = Temp::new("module-sample-picker");
        let files = ProjectFiles::on_disk(&tmp.0);
        fake_tree(&tmp.0.join(CONTENT_FOLDER));
        // The root's folders first (every factory folder before every file), then our shapes.
        let rows = shape_rows(&files, &[]);
        assert_eq!(rows[..2], [MY_FILES, "HQ"]);
        assert_eq!((rows.len(), rows.last()), (2 + 6, Some(&"Vowel O".into())));
        assert_eq!(shape_rows(&files, &["HQ"]), ["Gen Shape"]);
        let mut picked = module_picker(&files, three_osc::TYPE_ID);
        picked.names_in(&*files.sample_library(), &["HQ"]);
        let path = picked.path_of("Gen Shape").unwrap();
        let original = ContentPath::Shorthand {
            root: ContentRoot::App,
            relative: "3xOsc Shapes/HQ/Gen Shape.wav".into(),
        };
        assert_eq!(module_path(&files, &path), Some(original));
    }

    /// Our six loops, in index order.
    const LOOPS: [&str; 6] = [
        "Dust Break 84",
        "Foundry Drive 128",
        "Foundry Rush 172",
        "Pocket Groove 92",
        "Relay Bounce 100",
        "Relay Roll 140",
    ];

    /// The rows of a Slicer's sample picker over `files`, once the folders `path` are opened.
    fn loop_rows(files: &ProjectFiles, path: &[&str]) -> Vec<String> {
        module_picker(files, slicer::TYPE_ID).names_in(&*files.sample_library(), path)
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_bundled_sample_pick_decodes_on_the_worker() {
        use crate::content::bundle::{Kind, tests::fixture};
        use crate::project_files::content::tests::Temp;
        let tmp = Temp::new("bundled-pick");
        let sine: Vec<f32> = (0..4410).map(|i| (i as f32 * 0.0627).sin() * 0.5).collect();
        let flac = honeydew_audio::flac_writer::flac(44_100, 16, &[sine]);
        let kick = vec![("K1.flac", flac)];
        let bundle = fixture(
            &tmp.0.join("content"),
            &[(Kind::Samples, "Samples/Kick/", kick)],
        );
        let mut files = ProjectFiles::on_disk(&tmp.0.join("user"));
        let factory = crate::content::Factory::new(Vec::new()).with_bundle(bundle);
        files.factory = Box::leak(Box::new(factory));
        let path = Path::new(ROOT).join("Samples/Kick/K1.flac");
        let picked = decode_pick(
            sample_key(&files, &path),
            pick_bytes(&files, &path)(),
            false,
            None,
            None,
        );
        assert!(picked.wave.is_some(), "{:?}", picked.error);
    }

    #[test]
    fn a_slicer_picker_lists_my_files_then_our_loops_and_names_them_built_in() {
        use crate::ui::preset_picker::MY_FILES;
        // The web: no content folder.
        let files = ProjectFiles::with_provider(Box::new(MemFiles::default()));
        assert_eq!(loop_rows(&files, &[]), [&[MY_FILES][..], &LOOPS].concat());
        let mut picked = module_picker(&files, slicer::TYPE_ID);
        picked.names_in(&*files.sample_library(), &[]);
        let dust = picked.path_of("Dust Break 84").unwrap();
        let app = ContentPath::Shorthand {
            root: ContentRoot::App,
            relative: "Built-in/Loops/Dust Break 84.wav".into(),
        };
        assert_eq!(module_path(&files, &dust), Some(app));
        // A 3x Osc lists no loops, a Slicer no shapes.
        let shapes = shape_rows(&files, &[]);
        assert!(
            !shapes.iter().any(|r| LOOPS.contains(&r.as_str())),
            "{shapes:?}"
        );
        assert!(!loop_rows(&files, &[]).contains(&"Glass".into()));
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn the_original_loop_samples_are_listed_with_ours() {
        use crate::project_files::CONTENT_FOLDER;
        use crate::project_files::content::tests::{Temp, fake_tree};
        use crate::ui::preset_picker::MY_FILES;
        let tmp = Temp::new("module-loop-picker");
        let files = ProjectFiles::on_disk(&tmp.0);
        fake_tree(&tmp.0.join(CONTENT_FOLDER));
        // The root's folders first (every factory folder before every file), then our loops.
        let rows = loop_rows(&files, &[]);
        assert_eq!(rows, [&[MY_FILES, "Sliced Drums"][..], &LOOPS].concat());
        assert_eq!(loop_rows(&files, &["Sliced Drums"]), ["Gen Loop"]);
        let mut picked = module_picker(&files, slicer::TYPE_ID);
        picked.names_in(&*files.sample_library(), &["Sliced Drums"]);
        let path = picked.path_of("Gen Loop").unwrap();
        let original = ContentPath::Shorthand {
            root: ContentRoot::App,
            relative: "Loop Samples/Sliced Drums/Gen Loop.flac".into(),
        };
        assert_eq!(module_path(&files, &path), Some(original));
    }

    #[test]
    fn a_sample_from_the_content_folder_takes_an_app_root_path() {
        let user = PathBuf::from("/home/me/studio");
        let files = ProjectFiles::on_disk(&user);
        let path = user.join("Original Content/Drum Samples/Kick/Gen Kick.wav");
        let mut kit = kit();
        assert_eq!(load_sample(&mut kit, Some(0), &path, &files), Some(0));
        let slot = &kit.slots[0];
        let app = ContentPath::Shorthand {
            root: ContentRoot::App,
            relative: "Drum Samples/Kick/Gen Kick.wav".into(),
        };
        assert_eq!(slot.file.path, Some(app));
        // The folder below the content root, as the content's own kits name it (`Drum Samples\…`).
        assert_eq!(slot.folder, "Drum Samples/Kick");
        assert_eq!(row_lines(slot), ("Kick", "Gen Kick"));
    }

    #[test]
    fn a_new_pad_takes_the_next_free_pad_the_default_params_and_no_custom_name() {
        // On the web: the user folder is the empty path, and paths are relative to it.
        let path = Path::new("My Recordings/Song Rec.ogg");
        let files = ProjectFiles::with_provider(Box::new(MemFiles::default()));
        let mut kit = kit();
        assert_eq!(load_sample(&mut kit, None, path, &files), Some(8));
        assert_eq!(kit.slots.len(), 9);
        let slot = &kit.slots[8];
        // A new id, the default slot params, no MIDI note, no cut group.
        assert_eq!((slot.file.id, kit.file.last_slot_id), (9, 9));
        assert_eq!(slot.params, SamplerSlot::default().params);
        assert_eq!((slot.midi_note(), slot.cut_group), (None, 0));
        // The pad name lines: no custom name (`MAIN`@1051), so the file's folder over its name.
        assert_eq!(row_lines(slot), ("My Recordings", "Song Rec"));
        assert_eq!(slot.file.custom_pad_name, "");
        assert_eq!(slot.folder, "My Recordings");
        assert_eq!(
            slot.file.path,
            Some(user_path("My Recordings/Song Rec.ogg"))
        );
        assert_eq!(slot.file.preset_path, "My Recordings/Song Rec.ogg");
        assert_eq!(slot.file.provenance, "My Recordings/Song Rec");
    }

    #[test]
    fn a_clips_slot_takes_the_file_and_its_folder_and_a_tempo_turns_sync_on() {
        // A file with a tempo turns SYNC on with ratio fileBPM/songBPM: mode 1, ratio = the output/source length
        // multiplier.
        let user = Path::new("/home/me/studio");
        let files = ProjectFiles::on_disk(user);
        let path = user.join("My Samples/Loops/Funk 96.wav");
        let mut slot = SamplerSlot::default();
        slot.params[0] = 0.3;
        slot.file.pitch_semitones = 5.0;
        let before = slot.clone();
        assert!(load_clip_sample(
            &mut slot,
            &path,
            &files,
            Some(96.0),
            120.0
        ));
        assert_eq!(
            slot.file.path,
            Some(user_path("My Samples/Loops/Funk 96.wav"))
        );
        assert_eq!(
            (slot.name.as_str(), slot.folder.as_str()),
            ("Funk 96", "My Samples/Loops")
        );
        assert_eq!(slot.file.provenance, "My Samples/Loops/Funk 96");
        assert_eq!((slot.file.stretch_mode, slot.file.stretch_ratio), (1, 0.8));
        // The row's other values stay.
        assert_eq!(
            (slot.params, slot.file.pitch_semitones),
            (before.params, 5.0)
        );
        // No tempo: the old sample's stretch does not carry over (ratio 1.0); the SYNC button stays as it was.
        let mut synced = before.clone();
        (synced.file.stretch_mode, synced.file.stretch_ratio) = (1, 1.25);
        assert!(load_clip_sample(&mut synced, &path, &files, None, 120.0));
        assert_eq!(
            (synced.file.stretch_mode, synced.file.stretch_ratio),
            (1, 1.0)
        );
        // No song tempo: no ratio to compute either.
        assert!(load_clip_sample(&mut slot, &path, &files, Some(96.0), 0.0));
        assert_eq!((slot.file.stretch_mode, slot.file.stretch_ratio), (1, 1.0));
        // A file outside the user folder changes nothing.
        let mut outside = before.clone();
        assert!(!load_clip_sample(
            &mut outside,
            Path::new("/tmp/a.wav"),
            &files,
            Some(96.0),
            120.0
        ));
        assert_eq!(outside, before);
    }

    #[test]
    fn nothing_changes_without_a_slot_a_free_pad_or_a_file_in_the_user_folder() {
        let user = Path::new("/home/me/studio");
        let files = ProjectFiles::on_disk(user);
        let path = user.join("My Samples/Hat.flac");
        let mut kit = kit();
        let before = kit.clone();
        // No slot on pad 8.
        assert_eq!(load_sample(&mut kit, Some(8), &path, &files), None);
        // A file outside the user folder: `PTH1` holds no plain path.
        assert_eq!(
            load_sample(&mut kit, Some(0), Path::new("/tmp/Hat.flac"), &files),
            None
        );
        assert_eq!(kit, before);
        // The 22 pads in use.
        while kit.slots.len() < PAD_COUNT {
            kit.insert_slot(kit.slots.len(), SamplerSlot::default());
        }
        let full = kit.clone();
        assert_eq!(load_sample(&mut kit, None, &path, &files), None);
        assert_eq!(kit, full);
    }
}

#[cfg(test)]
mod table_tests {
    use super::*;

    fn sample(left: Vec<f32>, right: Option<Vec<f32>>) -> SampleData {
        SampleData {
            sample_rate: 48_000,
            left: left.into(),
            right: right.map(Into::into),
            meta: Default::default(),
        }
    }

    /// A frame that ends high and begins low is closed: the step from its last point to its first is no bigger than
    /// the steps inside it.
    #[test]
    fn a_cut_frame_is_closed_so_that_it_does_not_click() {
        let mut cycle: Vec<f32> = (0..2048).map(|i| i as f32 / 2048.0 - 0.5).collect();
        let before = cycle[2047] - cycle[0];
        close_cycle(&mut cycle);
        let step = (cycle[0] - cycle[2047]).abs();
        assert!(before.abs() > 0.9 && step < 0.01, "{before} -> {step}");
        // A table made from a file is closed in every frame.
        let wave: Vec<f32> = (0..3 * 2048).map(|i| (i % 2048) as f32 / 2048.0).collect();
        let table = table_from_sample(&sample(wave, None), Path::new("saw.wav")).unwrap();
        for frame in table.data.chunks(2048) {
            let jump = (f32::from(frame[0]) - f32::from(frame[2047])).abs() / 32768.0;
            assert!(jump < 0.01, "jump {jump}");
        }
    }

    #[test]
    fn a_picked_file_becomes_a_wavetable_named_by_its_file() {
        let wave: Vec<f32> = (0..3 * 2048)
            .map(|i| (i as f32 * 0.01).sin() * 0.5)
            .collect();
        let table =
            table_from_sample(&sample(wave.clone(), None), Path::new("/x/My Pad.wav")).unwrap();
        assert_eq!(
            (table.name.as_str(), table.frame_len, table.frames()),
            ("My Pad", 2048, 3)
        );
        // Stereo is mixed to mono: opposite channels cancel, equal ones keep their level.
        let neg: Vec<f32> = wave.iter().map(|v| -v).collect();
        let cancelled =
            table_from_sample(&sample(wave.clone(), Some(neg)), Path::new("a.wav")).unwrap();
        assert!(cancelled.data.iter().all(|v| *v == 0));
        let same =
            table_from_sample(&sample(wave.clone(), Some(wave)), Path::new("a.wav")).unwrap();
        assert_eq!(same.data, table.data);
        // A file too short, and one with no name, make none.
        assert!(table_from_sample(&sample(vec![0.3], None), Path::new("a.wav")).is_none());
        assert!(table_from_sample(&sample(vec![0.0; 100], None), Path::new("")).is_none());
    }

    /// A file dropped on a Wavetable Osc's picture becomes its custom table and the Table menu says `Custom`; any other
    /// module, and a file too short for a table, change nothing.
    #[test]
    fn a_dropped_file_becomes_the_oscs_custom_table() {
        use honeydew_audio::wavetable_osc as w;
        let wave: Vec<f32> = (0..2 * 2048)
            .map(|i| (i as f32 * 0.01).sin() * 0.5)
            .collect();
        let decoded = |data: Vec<f32>| Decoded {
            samples: SampleCache::default(),
            wave: Some(Waveform::new(Arc::new(sample(data, None)))),
            error: None,
            sweep: None,
        };
        let mut song = Song::default();
        song.add_channel(crate::song::ChannelKind::Rack);
        let id = song.channels[1].rack.add(w::WAVETABLE_OSC);
        let other = song.channels[1].rack.add(w::WAVETABLE_OSC + 1);
        let at = (1, id);
        // Too short: nothing changes.
        assert!(!drop_table(
            &mut song,
            at,
            Path::new("a.wav"),
            &decoded(vec![0.3])
        ));
        assert!(song.channels[1].rack.get(id).unwrap().file.tables[0].is_none());
        // A good file: the table is in and Table is the last item (Custom).
        assert!(drop_table(
            &mut song,
            at,
            Path::new("/x/Pad.wav"),
            &decoded(wave.clone())
        ));
        let osc = song.channels[1].rack.get(id).unwrap();
        assert_eq!(osc.file.tables[0].as_ref().unwrap().name, "Pad");
        assert_eq!(osc.params[w::TABLE], 1.0);
        // Another module takes none.
        assert!(!drop_table(
            &mut song,
            (1, other),
            Path::new("a.wav"),
            &decoded(wave)
        ));
    }
}
