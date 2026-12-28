//! CAPTURE in the app ([`crate::ui::capture`]): the plate a held REC opens, and what is done with a sound from it: heard,
//! written as a file into the project's folder in `My Recordings`, laid into the song where it was played, or pulled to
//! wherever a sound can go ([`file_drag`]). While the plate is open nothing new is kept, so that what it shows stays.

use std::path::PathBuf;
use std::sync::Arc;

use eframe::egui;
use honeydew_audio::capture::CaptureBank;
use honeydew_audio::device::AudioCommand;
use honeydew_audio::sample::{SampleData, SampleMeta};
use honeydew_audio::wav_writer::float32_wav;

use super::HoneydewApp;
use crate::metrics::Metrics;
use crate::ui::UiCtx;
use crate::ui::capture::{Asked, Capture, Pick};
use crate::ui::file_drag::{self, Place};

pub(super) struct Captured {
    pub(super) plate: Capture,
    /// Where the output keeps what it played; none on the web.
    pub(super) bank: Option<Arc<CaptureBank>>,
}

impl Default for Captured {
    fn default() -> Self {
        Self {
            plate: Capture::default(),
            bank: crate::audio_link::bank().cloned(),
        }
    }
}

impl HoneydewApp {
    /// After the screens, each frame.
    pub(super) fn capture(&mut self, ctx: &egui::Context, m: &Metrics) {
        let asked = std::mem::take(&mut self.main_screen.capture_asked);
        let Some(bank) = self.captured.bank.clone() else {
            return;
        };
        let plate = &mut self.captured.plate;
        if asked {
            match plate.open {
                true => plate.open = false,
                false => plate.opened(),
            }
            bank.hold(plate.open);
        }
        if !plate.open {
            return;
        }
        let cx = UiCtx {
            theme: &self.theme,
            m,
        };
        let bottom = crate::ui::main_screen::deck::free(ctx).unwrap_or(ctx.content_rect());
        let bottom = bottom.bottom();
        let Some(asked) = plate.show(ctx, &cx, bottom, (&self.song, &bank)) else {
            return;
        };
        match asked {
            Asked::Close => {}
            Asked::Hear => {
                self.hear_captured(ctx, &bank);
                return;
            }
            Asked::Hush => {
                plate.heard = (0.0, 0.0);
                self.audio.send(AudioCommand::Preview(None));
                ctx.request_repaint();
                return;
            }
            Asked::Keep(k) => {
                if let Some(Pick::Source(id)) = plate.pick
                    && let Some(path) = self.captured_file(&bank, Pick::Source(id))
                {
                    self.captured.plate.keep(k, id, path);
                }
                return;
            }
            Asked::IntoSong => {
                let Some(pick) = plate.pick else {
                    return;
                };
                let tick = match pick {
                    Pick::Source(_) => plate.part().and_then(|p| p.tick),
                    Pick::Tray(k) => plate.tray[k].as_ref().and_then(|t| t.tick),
                };
                // Under the track it comes from, the whole song's at the end.
                let from = match pick {
                    Pick::Source(id) => self.song.channels.iter().position(|c| c.id == id),
                    Pick::Tray(_) => None,
                };
                let at = from.map_or(self.song.channels.len(), |c| c + 1);
                let bar = u64::from(self.song.time_sig.bar_beats() * crate::song::PPQ);
                let here = self.snapshot_tick() / bar * bar;
                // Played with the song standing, it goes to the playhead's bar.
                let tick = u32::try_from(tick.unwrap_or(here)).unwrap_or(0);
                if let Some(path) = self.captured_file(&bank, pick) {
                    let place = Place::Insert { at, tick };
                    self.import_paths(ctx, vec![path], Some(place), tick.into());
                }
            }
            Asked::Pull(pick) => {
                let name = self.captured.plate.name(pick).unwrap_or_default();
                if let Some(path) = self.captured_file(&bank, pick) {
                    file_drag::start(ctx, &path, &name);
                }
            }
        }
        self.captured.plate.open = false;
        bank.hold(false);
        ctx.request_repaint();
    }

    fn snapshot_tick(&mut self) -> u64 {
        self.audio.poll().map_or(0, |s| s.transport_tick)
    }

    /// The chosen sound as a file: the tray's own, or a new one.
    fn captured_file(&mut self, bank: &CaptureBank, pick: Pick) -> Option<PathBuf> {
        let id = match pick {
            Pick::Tray(k) => return self.captured.plate.tray[k].as_ref().map(|t| t.path.clone()),
            Pick::Source(id) => id,
        };
        let name = self.captured.plate.name(pick)?;
        let audio = bank.read(id, self.captured.plate.part()?);
        let bytes = float32_wav(bank.rate(), &audio);
        let kept = self
            .files
            .keep_bounce(&self.song.title.clone(), &name, bytes);
        // The plate and the clip show that it is there: no word over them.
        if kept.is_some() {
            self.files.take_flash();
        }
        kept
    }

    /// Plays the chosen sound alone, or stops it.
    fn hear_captured(&mut self, ctx: &egui::Context, bank: &CaptureBank) {
        let now = ctx.input(|i| i.time);
        let plate = &mut self.captured.plate;
        if plate.heard.1 > now {
            plate.heard = (0.0, 0.0);
            self.audio.send(AudioCommand::Preview(None));
            return;
        }
        let data = match plate.pick {
            Some(Pick::Source(id)) => plate.part().map(|part| {
                let [left, right] = bank.read(id, part);
                SampleData {
                    sample_rate: bank.rate(),
                    left: left.into(),
                    right: Some(right.into()),
                    meta: SampleMeta::default(),
                }
            }),
            Some(Pick::Tray(k)) => (plate.tray[k].as_ref())
                .and_then(|t| std::fs::read(&t.path).ok())
                .and_then(|bytes| honeydew_audio::sample::decode(&bytes).ok()),
            None => None,
        };
        let Some(data) = data else {
            return;
        };
        // The song gives way to it.
        if std::mem::take(&mut self.main_screen.playing) {
            self.audio.send(AudioCommand::Stop);
        }
        let secs = data.frames() as f64 / f64::from(data.sample_rate.max(1));
        plate.heard = (now, now + secs);
        ctx.request_repaint_after_secs(secs as f32 + 0.05);
        self.audio
            .send(AudioCommand::Preview(Some((Arc::new(data), 0))));
    }
}
