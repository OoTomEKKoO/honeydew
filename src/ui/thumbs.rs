//! The small waveforms the sample browser shows before its names: each file's outline and length, read on a worker of
//! their own while the row is in view, and kept while the app runs. The rows asked for last come first, so that a list
//! flung past reads what it stops at, not what it passed. The web has no threads: it shows none.

use std::path::Path;
use std::sync::Arc;

/// How many columns an outline has.
pub(crate) const COLUMNS: usize = 64;

/// What is this much quieter than the loudest frame at a file's end is silence: the outline stops before it, so that a short
/// hit with a long tail is no line.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
const SILENCE: f32 = 0.02;

/// A file's outline: how far the sound goes up and down in each column, from 0 to 255 of the loudest (quiet ones lifted a
/// little, as the ear has them), and its length in seconds. Up and down are each their own, so that one sound is told
/// from the next (owner, 26.12.).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Thumb {
    pub peaks: [[u8; 2]; COLUMNS],
    pub seconds: f32,
    /// Its waves, asked for as a wavetable.
    pub table: Option<crate::ui::ridges::Ridges>,
}

impl Thumb {
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    fn of(data: &honeydew_audio::sample::SampleData) -> Self {
        let sides = || {
            [Some(&data.left), data.right.as_ref()]
                .into_iter()
                .flatten()
        };
        let top = (sides().flat_map(|s| s.iter())).fold(0.0_f32, |p, v| p.max(v.abs()));
        let heard = |s: &[f32]| s.iter().rposition(|v| v.abs() > top * SILENCE);
        let frames = sides().filter_map(|s| heard(s)).max().map_or(0, |i| i + 1);
        let mut peaks = [[0.0_f32; 2]; COLUMNS];
        for (i, peak) in peaks.iter_mut().enumerate() {
            let at = |k: usize| k * frames / COLUMNS;
            for side in sides() {
                // A file shorter than the outline has its frames in several columns.
                let to = at(i + 1).max(at(i) + 1).min(side.len());
                let part = side.get(at(i)..to).unwrap_or_default();
                *peak = part
                    .iter()
                    .fold(*peak, |[up, down], v| [up.max(*v), down.max(-v)]);
            }
        }
        let loudest = peaks.iter().flatten().copied().fold(1e-6, f32::max);
        Self {
            peaks: peaks.map(|p| p.map(|p| ((p / loudest).powf(0.85) * 255.0).round() as u8)),
            seconds: data.left.len() as f32 / data.sample_rate.max(1) as f32,
            table: None,
        }
    }
}

/// `seconds` as a row shows them.
pub(crate) fn length(seconds: f32) -> String {
    match seconds {
        s if s < 10.0 => format!("{s:.2} s"),
        s if s < 60.0 => format!("{s:.1} s"),
        s => format!("{}:{:02}", s as u32 / 60, s as u32 % 60),
    }
}

/// The outline of the file at `path`, once it is known: the first call asks for it. A wavetable (`table`) has its waves
/// with it.
#[cfg(target_arch = "wasm32")]
pub(crate) fn get(_: &eframe::egui::Context, _: &Path, _: bool) -> Option<Arc<Thumb>> {
    None
}

/// The outline of the file at `path`, once it is known: the first call asks for it. A wavetable (`table`) has its waves
/// with it.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn get(ctx: &eframe::egui::Context, path: &Path, table: bool) -> Option<Arc<Thumb>> {
    let mut state = worker::STATE.lock().ok()?;
    if let Some(known) = state.known.get(&(path.to_owned(), table)) {
        return known.clone();
    }
    let wanted = (path.to_owned(), table);
    state.wanted.retain(|p| *p != wanted);
    state.wanted.push(wanted);
    if !std::mem::replace(&mut state.running, true) {
        let ctx = ctx.clone();
        let spawned = std::thread::Builder::new()
            .name("thumbs".into())
            .spawn(move || worker::run(&ctx));
        state.running = spawned.is_ok();
    }
    None
}

#[cfg(not(target_arch = "wasm32"))]
mod worker {
    use std::collections::HashMap;
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, LazyLock, Mutex};

    use super::Thumb;

    /// A larger file has no outline: it would take the worker seconds and the phone its memory.
    const LARGEST: u64 = 32 << 20;
    /// How many rows wait at the most, and how many outlines are kept.
    const WAITING: usize = 48;
    const KEPT: usize = 8000;

    #[derive(Default)]
    pub(super) struct State {
        /// `None`: the file has none (it does not decode, or is too large).
        pub known: HashMap<(PathBuf, bool), Option<Arc<Thumb>>>,
        /// The one asked for last is read first.
        pub wanted: Vec<(PathBuf, bool)>,
        pub running: bool,
    }

    pub(super) static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);

    pub(super) fn read(path: &Path, table: bool) -> Option<Arc<Thumb>> {
        let data = decoded(path)?;
        let mut thumb = Thumb::of(&data);
        if table {
            thumb.table = crate::ui::ridges::cycles(&data)
                .map(|cycles| crate::ui::ridges::Ridges::of(&cycles));
        }
        Some(Arc::new(thumb))
    }

    fn decoded(path: &Path) -> Option<Arc<honeydew_audio::sample::SampleData>> {
        // One of ours is no file: it lies in the app's own pack, or is made by code.
        if let Some(ours) = crate::content::content_path(path) {
            let factory = crate::content::factory();
            let key = crate::sample_cache::SampleKey::of_path(&ours);
            let mut samples = crate::sample_cache::SampleCache::default();
            samples.load_sample(key.clone(), false, &|p| {
                crate::sample_cache::bundled(factory, p)
            });
            return samples.get(&key);
        }
        if std::fs::metadata(path).ok()?.len() > LARGEST {
            return None;
        }
        let data = honeydew_audio::sample::decode(&std::fs::read(path).ok()?).ok()?;
        Some(Arc::new(data))
    }

    /// Reads what is wanted until nothing is.
    pub(super) fn run(ctx: &eframe::egui::Context) {
        loop {
            let next = {
                let Ok(mut state) = STATE.lock() else {
                    return;
                };
                let old = state.wanted.len().saturating_sub(WAITING);
                state.wanted.drain(..old);
                let next = state.wanted.pop();
                state.running = next.is_some();
                next
            };
            let Some((path, table)) = next else {
                return;
            };
            let thumb = read(&path, table);
            if let Ok(mut state) = STATE.lock() {
                if state.known.len() >= KEPT {
                    state.known.clear();
                }
                state.known.insert((path, table), thumb);
            }
            ctx.request_repaint();
            // The song's own threads come first.
            std::thread::sleep(std::time::Duration::from_millis(4));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_outline_has_the_loudest_column_full_and_the_files_length() {
        let left: Vec<f32> = (0..3200)
            .map(|i| if i < 1600 { 0.5 } else { 0.25 })
            .collect();
        let data = honeydew_audio::sample::SampleData {
            sample_rate: 1600,
            left: left.into(),
            right: None,
            meta: Default::default(),
        };
        let thumb = Thumb::of(&data);
        // All of it over the middle: nothing below.
        assert_eq!(
            (thumb.peaks[0], thumb.peaks[COLUMNS - 1]),
            ([255, 0], [141, 0])
        );
        assert_eq!(thumb.seconds, 2.0);
        assert_eq!(length(thumb.seconds), "2.00 s");
        assert_eq!(length(75.0), "1:15");
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn our_own_sounds_have_an_outline() {
        use crate::ui::main_menu::library::SongLibrary;
        let factory = crate::content::factory();
        let loops = std::path::Path::new(crate::content::ROOT).join("Loops");
        let files = factory.list(Some(&loops)).unwrap();
        let file = files.iter().find(|e| !e.is_folder).unwrap();
        let thumb = worker::read(&file.path, false).expect("an outline");
        assert!(thumb.peaks.iter().filter(|p| p[0] > 40).count() > 4);
        assert!(thumb.seconds > 0.0);
    }

    #[test]
    fn a_file_shorter_than_the_outline_has_one_too() {
        let data = honeydew_audio::sample::SampleData {
            sample_rate: 44_100,
            left: vec![1.0; 3].into(),
            right: None,
            meta: Default::default(),
        };
        assert!(Thumb::of(&data).peaks.contains(&[255, 0]));
    }
}
