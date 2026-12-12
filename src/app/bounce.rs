//! Bounce to audio (`More...` on a clip): the clip's channel, with its whole rack and the channel's fader and pan,
//! rendered over the clip's span plus the ring-out of its effects (a reverb or delay tail, up to the last audible frame),
//! and the result placed as a clip on a new Audio channel right under the source, starting where the clip does.
//!
//! The render is the export's ([`crate::render`]), solo on the channel and without the master's effects, run in slices
//! behind the busy screen like an export. The audio is written as a WAV file into a folder named after the song inside `My Recordings` and then goes in as a
//! dropped file does ([`HoneydewApp::import_paths`]), so the new clip is an ordinary audio clip (undoable, saved with
//! the song, editable in the audio editor). The source channel is muted by the bounce, so that only the bounce is heard (unmute it to hear both).

use eframe::egui;
use honeydew_audio::wav_writer::float32_wav;

use super::HoneydewApp;
use crate::project_files::export::{NO_AUDIO_RATE, slice};
use crate::render::{
    BounceRequest, Remainder, Render, RenderRange, RenderSpec, Stream, take_bounce_request,
};
use crate::sample_cache;
use crate::ui::file_drag::Place;
use crate::ui::views::{Nav, Overlay};

/// The busy screen's title while a bounce renders.
const TITLE: &str = "Bouncing to audio...";
/// The frames pass 1 renders per slice step.
const STEP_FRAMES: usize = 8 * 1024;

/// A bounce under way: pass 1 (`render`), then pass 2 collecting the frames (`stream`).
pub(super) struct Bounce {
    request: BounceRequest,
    rate: u32,
    render: Option<Render>,
    stream: Option<Stream>,
    audio: [Vec<f32>; 2],
}

impl HoneydewApp {
    /// Before the screens, each frame: a bounce asked for in this frame's UI starts (the transport stops), and one under
    /// way renders a slice. A finished one is written and placed; a failed one shows its message.
    pub(super) fn bounce_slice(&mut self, ctx: &egui::Context) {
        if self.bounce.is_none()
            && self.export.is_none()
            && let Some(request) = take_bounce_request(ctx)
        {
            self.start_bounce(request);
        }
        let Some(bounce) = &mut self.bounce else {
            return;
        };
        self.main_screen.playing = false;
        ctx.request_repaint();
        let mut over = slice();
        let outcome = loop {
            if let Some(stream) = &mut bounce.stream {
                if let Some([l, r]) = stream.step() {
                    bounce.audio[0].extend_from_slice(l);
                    bounce.audio[1].extend_from_slice(r);
                } else if stream.done() {
                    break Some(Ok(()));
                }
            } else if let Some(render) = &mut bounce.render {
                if render.step(STEP_FRAMES) {
                    let render = bounce.render.take().expect("render");
                    match render.finish() {
                        Ok(stream) => bounce.stream = Some(stream),
                        Err(e) => break Some(Err(e)),
                    }
                }
            } else {
                break Some(Ok(()));
            }
            if over() {
                break None;
            }
        };
        match outcome {
            None => self.navigate(Nav::Open(Overlay::Busy {
                title: TITLE.into(),
            })),
            Some(result) => {
                let bounce = self.bounce.take().expect("bounce");
                let screen = |o: &Overlay| matches!(o, Overlay::Busy { title } if title == TITLE);
                self.nav.overlays.retain(|o| !screen(o));
                match result {
                    Ok(()) => self.finish_bounce(ctx, bounce),
                    Err(error) => self.files.render_failed(&error),
                }
            }
        }
    }

    /// Builds the render of `request`: its channel soloed over the clip's span, no master effects, the tail left up to
    /// the last audible frame. A song that cannot render shows its message.
    fn start_bounce(&mut self, request: BounceRequest) {
        self.audio
            .samples
            .load(&self.song, &sample_cache::reader(&self.files));
        let rate = match self.song.sample_rate {
            0 => self.audio.sample_rate().unwrap_or(NO_AUDIO_RATE),
            rate => rate,
        };
        let mut song = self.song.clone();
        song.play_loop = Some((request.start, request.end));
        let spec = RenderSpec {
            range: RenderRange::Selection,
            remainder: Remainder::Leave,
            normalize: false,
            high_quality: true,
            rate,
            solo: Some(request.channel),
            master_effects: false,
        };
        match Render::new(&song, &self.audio.samples, spec) {
            Ok(render) => {
                self.navigate(Nav::Open(Overlay::Busy {
                    title: TITLE.into(),
                }));
                self.bounce = Some(Bounce {
                    request,
                    rate,
                    render: Some(render),
                    stream: None,
                    audio: [Vec::new(), Vec::new()],
                });
            }
            Err(error) => self.files.render_failed(&error),
        }
    }

    /// The rendered audio as a WAV in `My Recordings`, placed as a clip on a new Audio channel under the source.
    fn finish_bounce(&mut self, ctx: &egui::Context, bounce: Bounce) {
        let Bounce {
            request,
            rate,
            audio,
            ..
        } = bounce;
        let bytes = float32_wav(rate, &audio);
        // In a folder of the project's name inside `My Recordings`, named after the channel and counting up.
        let channel =
            (self.song.channels.get(request.channel)).map_or("Bounce", |c| c.name.as_str());
        let Some(path) = self
            .files
            .keep_bounce(&self.song.title.clone(), channel, bytes)
        else {
            return;
        };
        let place = Place::Insert {
            at: request.channel + 1,
            tick: request.start,
        };
        // The source stays silent from now on, so that the bounce is not heard twice (owner, 12.12.): muted before the
        // clip goes in, so one undo step takes both back.
        if let Some(source) = self.song.channels.get_mut(request.channel) {
            source.params.0[2] = 1.0;
        }
        self.import_paths(ctx, vec![path], Some(place), u64::from(request.start));
    }
}
