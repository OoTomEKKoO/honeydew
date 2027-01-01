//! The Save dialog and its render page: a sheet from below ([`crate::ui::sheet`]), as every other menu (owner, 1.1.). Its
//! head says what is saved and as what kind of file; under it the name's field, the formats on two rails (`FLM FLP ZIP
//! MIDI`, `WAV FLAC OGG MP3`), a row for what the chosen format can be told, and the answers `Send` and `Save`.
//!
//! The row has, with FLM, `Save project version` (#69): it saves as `Save` does, with the song as a new project version
//! ([`crate::versions`]), and opens the versions window; with FLP (an FL Studio project and its samples, as a `.zip`)
//! `Include rendered audio` (off whenever a dialog opens): the project also holds each channel's render as an audio clip;
//! with MIDI `Apply note effects` (on by default, kept in the settings): the notes are written as the channels' note
//! effects play them; with rendered audio how long it gets. `Send` (#72) does what `Save` does, then hands the written
//! file to the system's share sheet ([`crate::project_files::FileProvider::share`]).
//!
//! `Save` with WAV, FLAC, OGG or MP3 turns the sheet into the render page, which is as high: `<name>.<ext>` (with Split on,
//! the stems' folder `<name> - Multitrack <ext>`) over the estimated length, the rails `Range` and `Tail`, the switches
//! `Normalize level`, `High quality`, `Split mixer tracks` and, only while that is on, `Enable master FX`, and the answers
//! `Back` and `Render`.
//!
//! The render options ([`RenderPage`]) all start off. The caller keeps them while the app runs and opens each dialog
//! with [`RenderPage::reopened`], which turns `Split mixer tracks` off.
//!
//! A preset's dialog (`Save preset`, `Save Rack preset`, `Save Drumset`) has the field and `Save` alone, a one-format one
//! (`Save as MIDI`) no rails; their titles are in the head.

mod sheets;

use crate::project_files::PresetKind;
use crate::render::{Remainder, RenderRange};
use crate::ui::main_menu::SONGS_FOLDER;

#[cfg(test)]
pub(crate) use sheets::Places as DialogLayout;
#[cfg(test)]
pub(crate) use sheets::layout;

const FLM_DESCRIPTION: &str = "Project (.flm)";

/// The formats, in order.
pub const FORMATS: [&str; 8] = ["FLM", "FLP", "ZIP", "MIDI", "WAV", "FLAC", "OGG", "MP3"];
/// The formats in the order of their rails.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ExportFormat {
    #[default]
    Flm,
    Flp,
    Zip,
    Midi,
    Wav,
    Flac,
    Ogg,
    Mp3,
}

impl ExportFormat {
    pub const ALL: [Self; 8] = [
        Self::Flm,
        Self::Flp,
        Self::Zip,
        Self::Midi,
        Self::Wav,
        Self::Flac,
        Self::Ogg,
        Self::Mp3,
    ];

    /// The stored format id.
    pub fn id(self) -> u8 {
        [0, 8, 6, 1, 2, 5, 7, 3][self as usize]
    }

    /// The format stored as `id`.
    pub fn from_id(id: u8) -> Option<Self> {
        Self::ALL.into_iter().find(|f| f.id() == id)
    }

    /// Its key's text.
    pub fn button(self) -> &'static str {
        FORMATS[self as usize]
    }

    /// What it is, under the sheet's title.
    pub fn description(self) -> &'static str {
        use ExportFormat::*;
        match self {
            Flm => FLM_DESCRIPTION,
            Flp => "Project (.flp)",
            Zip => "Project Archive",
            Midi => "MIDI Sequence",
            Wav => "Audio Wave",
            Flac => "Lossless FLAC Audio",
            Ogg | Mp3 => "Compressed Audio",
        }
    }

    /// The file extension, without the dot. FLP projects are saved as `.zip`.
    pub fn ext(self) -> &'static str {
        use ExportFormat::*;
        match self {
            Flm => "flm",
            Flp | Zip => "zip",
            Midi => "mid",
            Wav => "wav",
            Flac => "flac",
            Ogg => "ogg",
            Mp3 => "mp3",
        }
    }

    /// The folder under the user folder its files go to.
    pub fn folder(self) -> &'static str {
        use ExportFormat::*;
        match self {
            Flm | Flp | Zip => SONGS_FOLDER,
            Midi => crate::project_files::MIDI_FOLDER,
            Wav | Flac | Ogg | Mp3 => crate::project_files::TRACKS_FOLDER,
        }
    }

    /// Rendered audio: `Save` opens the render page.
    pub fn is_audio(self) -> bool {
        use ExportFormat::*;
        matches!(self, Wav | Flac | Ogg | Mp3)
    }

    /// Selectable: every format (FLP is the FL Studio project, `crate::flp::export`).
    pub fn available(self) -> bool {
        true
    }
}

/// The render page's options. The default is the state at start: `Full song`,
/// `Leave remainder`, every toggle off.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RenderPage {
    pub range: RenderRange,
    pub remainder: Remainder,
    pub normalize: bool,
    pub high_quality: bool,
    /// `Split mixer tracks`.
    pub split: bool,
    /// `Enable master FX`: shown only while `split` is on, and kept while hidden.
    pub master_effects: bool,
}

impl RenderPage {
    /// The options a newly opened dialog starts with, from the last dialog's: all kept while the app runs, except
    /// `Split mixer tracks`, which resets to off.
    pub fn reopened(self) -> Self {
        Self {
            split: false,
            ..self
        }
    }
}

/// Which page the sheet shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    /// The name field, the formats, `Send` and `Save`.
    #[default]
    Formats,
    /// The render page of an audio format.
    Render,
}

/// What the user did in the dialog this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogAction {
    /// `Save`, or Enter in the name field, with a format that is not audio (a preset dialog's is FLM).
    Save(ExportFormat),
    /// `Render` on the render page, with its options (`master_effects` only with `split`). The format is
    /// [`SaveDialog::format`], the name [`SaveDialog::name`].
    Render(RenderPage),
    /// The close X, or Escape.
    Close,
    /// `Save project version`: save FLM with the song as a new version.
    SaveVersion,
}

/// The dialog's state while it is open. The caller keeps it from frame to frame.
pub struct SaveDialog {
    /// The `File Name` field.
    pub name: String,
    /// A preset's dialog; `None`: the song's.
    pub preset: Option<PresetKind>,
    /// A one-format dialog with this title and no format tabs ([`SaveDialog::save_as_midi`]).
    pub fixed: Option<&'static str>,
    /// The selected format.
    pub format: ExportFormat,
    pub page: Page,
    pub render: RenderPage,
    /// FLP's `Include rendered audio`.
    pub flp_audio: bool,
    /// MIDI's `Apply note effects` (#31): the notes as the channels' note effects play them. The caller keeps it.
    pub midi_effects: bool,
    /// `Send`, not `Save`, was pressed last: what [`DialogAction::Save`] or [`DialogAction::Render`] writes is shared.
    pub send: bool,
    /// The caller's estimated lengths in seconds, for `Estimated length:`: the song's (`Full song`, `Trim initial
    /// silence`) and the selection's. `None`: there is no selection, and the range spinner skips `Selection`.
    pub song_secs: f32,
    pub selection_secs: Option<f32>,
}

impl SaveDialog {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            preset: None,
            fixed: None,
            format: ExportFormat::Flm,
            page: Page::Formats,
            render: RenderPage::default(),
            flp_audio: false,
            midi_effects: true,
            send: false,
            song_secs: 0.0,
            selection_secs: None,
        }
    }

    /// The track menu's `Save as MIDI` dialog: MIDI only, titled `Save as MIDI`.
    pub fn save_as_midi(name: impl Into<String>) -> Self {
        Self {
            fixed: Some("Save as MIDI"),
            format: ExportFormat::Midi,
            ..Self::new(name)
        }
    }

    /// `Save` (or with `send`, `Send`): saves a project format, opens the render page for an audio one.
    fn save(&mut self, send: bool) -> Option<DialogAction> {
        self.send = send;
        if self.format.is_audio() {
            self.page = Page::Render;
            return None;
        }
        Some(DialogAction::Save(self.format))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metrics::{DEFAULT_UI_SCALE, Metrics};
    use crate::project_files::PresetKind;
    use crate::theme::theme_by_id;
    use crate::ui::UiCtx;
    use ExportFormat::*;
    use eframe::egui::{
        self, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Shape, pos2,
    };

    const SCREEN: Rect = Rect {
        min: pos2(0.0, 0.0),
        max: pos2(1170.0, 540.0),
    };
    const U: f32 = 32.0;

    fn metrics() -> Metrics {
        Metrics::from_pixels_per_point(1.0, DEFAULT_UI_SCALE)
    }

    #[test]
    fn the_formats_are_in_row_order_with_their_stored_ids() {
        let buttons = ExportFormat::ALL.map(ExportFormat::button);
        assert_eq!(
            buttons,
            ["FLM", "FLP", "ZIP", "MIDI", "WAV", "FLAC", "OGG", "MP3"]
        );
        assert_eq!(
            ExportFormat::ALL.map(ExportFormat::id),
            [0, 8, 6, 1, 2, 5, 7, 3]
        );
        for f in ExportFormat::ALL {
            assert_eq!(ExportFormat::from_id(f.id()), Some(f));
        }
        assert_eq!(ExportFormat::from_id(4), None);
        assert_eq!(ExportFormat::default(), Flm);
    }

    #[test]
    fn the_formats_with_a_writer_are_selectable() {
        let available: Vec<_> = (ExportFormat::ALL.into_iter())
            .filter(|f| f.available())
            .collect();
        assert_eq!(available, ExportFormat::ALL);
    }

    #[test]
    fn each_format_has_its_description_folder_and_extension() {
        let table = [
            (Flm, FLM_DESCRIPTION, "My Songs", "flm", false),
            (Flp, "Project (.flp)", "My Songs", "zip", false),
            (Zip, "Project Archive", "My Songs", "zip", false),
            (Midi, "MIDI Sequence", "My MIDI", "mid", false),
            (Wav, "Audio Wave", "My Tracks", "wav", true),
            (Flac, "Lossless FLAC Audio", "My Tracks", "flac", true),
            (Ogg, "Compressed Audio", "My Tracks", "ogg", true),
            (Mp3, "Compressed Audio", "My Tracks", "mp3", true),
        ];
        for (f, description, folder, ext, audio) in table {
            assert_eq!(f.description(), description, "{f:?}");
            assert_eq!(f.folder(), folder, "{f:?}");
            assert_eq!(f.ext(), ext, "{f:?}");
            assert_eq!(f.is_audio(), audio, "{f:?}");
            assert!(
                !f.description().contains("Studio"),
                "{f:?} names the product"
            );
        }
    }

    #[test]
    fn the_render_options_start_off_and_only_split_resets_on_reopening() {
        let fresh = RenderPage::default();
        assert_eq!(
            (fresh.range, fresh.remainder),
            (RenderRange::Full, Remainder::Leave)
        );
        assert!(!fresh.normalize && !fresh.high_quality && !fresh.split && !fresh.master_effects);
        let last = RenderPage {
            range: RenderRange::TrimSilence,
            remainder: Remainder::Wrap,
            normalize: true,
            high_quality: true,
            split: true,
            master_effects: true,
        };
        assert_eq!(
            last.reopened(),
            RenderPage {
                split: false,
                ..last
            }
        );
        // A new dialog starts on the format row with the fresh options.
        let d = SaveDialog::new("x");
        assert_eq!((d.format, d.page, d.render), (Flm, Page::Formats, fresh));
    }

    /// Nothing overlaps, and all of it is on the sheet, on a phone held either way and on a desktop.
    #[test]
    fn the_sheets_parts_lie_under_each_other() {
        let screen = |w: f32, h: f32| Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(w * U, h * U));
        for screen in [screen(13.0, 28.0), screen(28.0, 13.0), SCREEN] {
            let l = layout(screen, &metrics());
            for page in [
                &[l.field, l.rails[0], l.rails[1], l.row, l.answers][..],
                &[l.choices[0], l.choices[1], l.plate, l.answers],
            ] {
                for r in page {
                    assert!(screen.contains_rect(*r), "{r:?} on {screen:?}");
                }
                for pair in page.windows(2) {
                    assert!(pair[0].bottom() < pair[1].top(), "{pair:?}");
                }
            }
            assert!(l.field.top() - 1.75 * U > screen.top());
        }
    }

    struct Rig {
        ctx: egui::Context,
        dialog: SaveDialog,
        time: f64,
        screen: Rect,
    }

    impl Rig {
        fn new() -> Self {
            Self::with(SaveDialog::new("New Song"))
        }

        fn with(dialog: SaveDialog) -> Self {
            let mut rig = Self {
                ctx: egui::Context::default(),
                dialog,
                time: 0.0,
                screen: SCREEN,
            };
            for _ in 0..2 {
                rig.frame(vec![]);
            }
            rig
        }

        fn run(&mut self, events: Vec<Event>) -> (Option<DialogAction>, Vec<Shape>) {
            self.time += 0.1;
            let raw = RawInput {
                screen_rect: Some(self.screen),
                time: Some(self.time),
                events,
                ..Default::default()
            };
            let (theme, m) = (theme_by_id(0), metrics());
            let cx = UiCtx {
                theme: &theme,
                m: &m,
            };
            let mut action = None;
            let output = self.ctx.run(raw, |ctx| action = self.dialog.show(ctx, &cx));
            (action, output.shapes.into_iter().map(|s| s.shape).collect())
        }

        fn frame(&mut self, events: Vec<Event>) -> Option<DialogAction> {
            self.run(events).0
        }

        fn click(&mut self, pos: Pos2) -> Option<DialogAction> {
            let button = |pressed| Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            };
            self.frame(vec![Event::PointerMoved(pos)]);
            self.frame(vec![button(true)])
                .or(self.frame(vec![button(false)]))
        }

        fn key(&mut self, key: Key) -> Option<DialogAction> {
            self.frame(crate::ui::offscreen::key_tap(key, Modifiers::NONE))
        }

        /// The strings drawn this frame.
        fn drawn(&mut self) -> Vec<String> {
            let (_, shapes) = self.run(vec![]);
            texts(&shapes).into_iter().map(|(t, ..)| t).collect()
        }

        /// Whether `text` is drawn, in whatever case.
        fn says(&mut self, text: &str) -> bool {
            self.drawn().iter().any(|t| t.eq_ignore_ascii_case(text))
        }

        /// Picks `format` on its rail and presses `SAVE`.
        fn save_as(&mut self, format: ExportFormat) -> Option<DialogAction> {
            let l = layout(self.screen, &metrics());
            let i = ExportFormat::ALL.iter().position(|&f| f == format).unwrap();
            assert_eq!(self.click(l.format(i)), None);
            self.click(l.save())
        }
    }

    #[test]
    fn save_send_and_the_close_x_act() {
        let l = layout(SCREEN, &metrics());
        let mut rig = Rig::new();
        assert_eq!(rig.click(l.send()), Some(DialogAction::Save(Flm)));
        assert!(rig.dialog.send);
        assert_eq!(rig.click(l.save()), Some(DialogAction::Save(Flm)));
        assert!(!rig.dialog.send);
        assert_eq!(rig.click(l.close(&metrics())), Some(DialogAction::Close));
        // The sheet swallows what misses its keys.
        assert_eq!(
            rig.click(l.field.center_bottom() + egui::vec2(0.0, 4.0)),
            None
        );
    }

    #[test]
    fn a_picked_format_is_described_and_save_saves_a_project_format() {
        let l = layout(SCREEN, &metrics());
        for (i, format) in [(2, Zip), (3, Midi), (0, Flm)] {
            let mut rig = Rig::new();
            assert_eq!(rig.click(l.format(i)), None);
            assert_eq!(rig.dialog.format, format);
            assert!(rig.says(format.description()));
            assert_eq!(rig.click(l.save()), Some(DialogAction::Save(format)));
            assert_eq!(rig.dialog.page, Page::Formats);
        }
    }

    #[test]
    fn save_with_an_audio_format_opens_the_render_page_and_back_returns() {
        let l = layout(SCREEN, &metrics());
        let mut rig = Rig::new();
        rig.dialog.song_secs = 2.7;
        assert_eq!(rig.save_as(Wav), None);
        assert_eq!(rig.dialog.page, Page::Render);
        let drawn = rig.drawn();
        for s in [
            "New Song.wav",
            "Estimated length: 0m 2s",
            "Normalize level",
            "High quality",
            "Split mixer tracks",
            "Full song",
            "Leave",
            "Range",
            "Tail",
            "Render",
        ] {
            assert!(
                drawn.iter().any(|t| t.eq_ignore_ascii_case(s)),
                "{s} is not drawn: {drawn:?}"
            );
        }
        for gone in [
            "Enable master FX",
            "Save",
            "Send",
            "File Name",
            "WAV",
            "Audio Wave",
        ] {
            assert!(
                !drawn.iter().any(|t| t.eq_ignore_ascii_case(gone)),
                "{gone} is drawn"
            );
        }
        // The format row's places do nothing here.
        assert_eq!(rig.click(l.format(0)), None);
        assert_eq!((rig.dialog.format, rig.dialog.page), (Wav, Page::Render));
        assert_eq!(rig.click(l.send()), None);
        assert_eq!(rig.dialog.page, Page::Formats);
        assert!(rig.drawn().iter().any(|t| t.eq_ignore_ascii_case("Save")));
        // Enter in the name field does what Save does.
        rig.save_as(Flac);
        rig.click(l.send());
        assert_eq!(rig.dialog.page, Page::Formats);
        // The field takes the focus back in the frame after the page switch.
        rig.frame(vec![]);
        assert_eq!(rig.key(Key::Enter), None);
        assert_eq!(rig.dialog.page, Page::Render);
        assert!(
            rig.drawn()
                .iter()
                .any(|t| t.eq_ignore_ascii_case("New Song.flac"))
        );
    }

    #[test]
    fn render_returns_the_toggled_options_and_the_close_x_and_escape_close() {
        let l = layout(SCREEN, &metrics());
        let mut rig = Rig::new();
        rig.save_as(Wav);
        assert_eq!(rig.click(l.switch(0, &metrics())), None);
        assert_eq!(rig.click(l.switch(1, &metrics())), None);
        let expected = RenderPage {
            normalize: true,
            high_quality: true,
            ..RenderPage::default()
        };
        assert_eq!(rig.dialog.render, expected);
        assert_eq!(rig.click(l.save()), Some(DialogAction::Render(expected)));
        assert_eq!(rig.click(l.switch(1, &metrics())), None);
        assert!(!rig.dialog.render.high_quality);
        assert_eq!(rig.click(l.close(&metrics())), Some(DialogAction::Close));
        assert_eq!(rig.key(Key::Escape), Some(DialogAction::Close));
    }

    #[test]
    fn split_titles_the_render_page_with_the_stems_folder() {
        let l = layout(SCREEN, &metrics());
        let mut rig = Rig::new();
        rig.save_as(Flac);
        assert!(
            rig.drawn()
                .iter()
                .any(|t| t.eq_ignore_ascii_case("New Song.flac"))
        );
        rig.click(l.switch(2, &metrics()));
        assert!(
            rig.drawn()
                .iter()
                .any(|t| t.eq_ignore_ascii_case("New Song - Multitrack flac"))
        );
        rig.click(l.switch(2, &metrics()));
        assert!(
            rig.drawn()
                .iter()
                .any(|t| t.eq_ignore_ascii_case("New Song.flac"))
        );
    }

    #[test]
    fn enable_master_effects_shows_only_while_split_is_on() {
        let l = layout(SCREEN, &metrics());
        let mut rig = Rig::new();
        rig.save_as(Flac);
        // Hidden: its place takes no click.
        assert_eq!(rig.click(l.switch(3, &metrics())), None);
        assert!(!rig.dialog.render.master_effects);
        rig.click(l.switch(2, &metrics()));
        assert!(rig.dialog.render.split);
        assert!(
            rig.drawn()
                .iter()
                .any(|t| t.eq_ignore_ascii_case("Enable master FX"))
        );
        rig.click(l.switch(3, &metrics()));
        assert!(rig.dialog.render.master_effects);
        rig.click(l.switch(2, &metrics()));
        assert!(!rig.dialog.render.split);
        assert!(
            !rig.drawn()
                .iter()
                .any(|t| t.eq_ignore_ascii_case("Enable master FX"))
        );
        // It keeps its state while hidden, but `Render` reports it off: it only acts with Split on.
        assert!(rig.dialog.render.master_effects);
        let Some(DialogAction::Render(page)) = rig.click(l.save()) else {
            panic!("no render");
        };
        assert!(!page.split && !page.master_effects);
        assert!(rig.dialog.render.master_effects);
        rig.click(l.switch(2, &metrics()));
        let Some(DialogAction::Render(page)) = rig.click(l.save()) else {
            panic!("no render");
        };
        assert!(page.split && page.master_effects);
    }

    #[test]
    fn a_long_name_keeps_its_extension_in_the_render_title() {
        // A phone held upright.
        let screen = Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(13.0 * U, 28.0 * U));
        for format in [Wav, Flac] {
            let mut rig = Rig::with(SaveDialog {
                format,
                page: Page::Render,
                ..SaveDialog::new(
                    "A song with a name far too long for the title line of the band ".repeat(2),
                )
            });
            rig.screen = screen;
            rig.frame(vec![]);
            let drawn = rig.drawn();
            let ext = format!(".{}", format.ext());
            let title = (drawn.iter())
                .find(|t| t.starts_with("A song"))
                .expect("no title");
            assert!(title.contains("...") && title.ends_with(&ext), "{title}");
        }
    }

    #[test]
    fn a_kept_selection_range_without_a_selection_reads_as_full_song() {
        let mut rig = Rig::with(SaveDialog {
            format: Wav,
            page: Page::Render,
            render: RenderPage {
                range: RenderRange::Selection,
                ..RenderPage::default()
            },
            ..SaveDialog::new("A")
        });
        let drawn = rig.drawn();
        assert!(
            drawn.iter().any(|t| t.eq_ignore_ascii_case("Full song")),
            "{drawn:?}"
        );
        assert_eq!(rig.dialog.render.range, RenderRange::Full);
    }

    #[test]
    fn save_as_midi_has_one_format_its_title_and_saves_midi() {
        let l = layout(SCREEN, &metrics());
        let mut rig = Rig::with(SaveDialog::save_as_midi("Bass"));
        for s in ["Save as MIDI", "MIDI Sequence", "Apply note effects"] {
            assert!(rig.says(s), "{s} is not drawn");
        }
        for gone in FORMATS {
            assert!(!rig.says(gone), "{gone} is drawn");
        }
        assert_eq!(rig.click(l.save()), Some(DialogAction::Save(Midi)));
    }

    #[test]
    fn escape_closes() {
        let mut rig = Rig::new();
        assert_eq!(rig.key(Key::Escape), Some(DialogAction::Close));
    }

    #[test]
    fn the_name_field_has_the_focus_takes_typing_and_enter_saves() {
        let mut rig = Rig::new();
        // Select all, then type over it.
        rig.frame(vec![Event::Key {
            key: Key::A,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::COMMAND,
        }]);
        assert_eq!(rig.frame(vec![Event::Text("Groove".into())]), None);
        assert_eq!(rig.dialog.name, "Groove");
        assert_eq!(rig.key(Key::Enter), Some(DialogAction::Save(Flm)));
    }

    /// Every text the dialog drew: its string, where it starts and its size.
    fn texts(shapes: &[Shape]) -> Vec<(String, Pos2, egui::Vec2)> {
        (shapes.iter())
            .filter_map(|s| match s {
                Shape::Text(t) => Some((t.galley.text().to_owned(), t.pos, t.galley.size())),
                _ => None,
            })
            .collect()
    }

    /// The rails choose, and without a selection there is none to choose; the estimate follows.
    #[test]
    fn range_and_tail_are_chosen_on_their_rails() {
        let l = layout(SCREEN, &metrics());
        // The `i`th of `n` keys on a rail, past its caption.
        let key = |r: Rect, i: f32, n: f32| {
            let left = r.left() + 2.9 * U;
            pos2(left + (r.right() - left) * (i + 0.5) / n, r.center().y)
        };
        let [range, tail] = l.choices;
        let mut rig = Rig::new();
        rig.save_as(Wav);
        assert!(!rig.says("Selection"));
        rig.click(key(range, 1.0, 2.0));
        assert_eq!(rig.dialog.render.range, RenderRange::TrimSilence);
        rig.click(key(range, 0.0, 2.0));
        assert_eq!(rig.dialog.render.range, RenderRange::Full);
        rig.dialog.song_secs = 125.0;
        rig.dialog.selection_secs = Some(3.5);
        assert!(rig.says("Estimated length: 2m 5s"));
        rig.click(key(range, 2.0, 3.0));
        assert_eq!(rig.dialog.render.range, RenderRange::Selection);
        assert!(rig.says("Estimated length: 0m 3s"));
        for (i, to) in [Remainder::Leave, Remainder::Cut, Remainder::Wrap]
            .into_iter()
            .enumerate()
        {
            rig.click(key(tail, i as f32, 3.0));
            assert_eq!(rig.dialog.render.remainder, to);
        }
    }

    /// A tap beside the sheet puts the keyboard away first, and closes it where there is none.
    #[test]
    fn a_tap_beside_closes_only_what_is_not_being_written() {
        let mut rig = Rig::new();
        assert_eq!(rig.click(pos2(5.0, 5.0)), None);
        rig.save_as(Wav);
        assert_eq!(rig.click(pos2(5.0, 5.0)), Some(DialogAction::Close));
    }

    #[test]
    fn a_preset_has_its_name_and_save_alone() {
        let l = layout(SCREEN, &metrics());
        for kind in [PresetKind::Module, PresetKind::Rack] {
            let mut rig = Rig::new();
            rig.dialog.preset = Some(kind);
            assert!(rig.says(kind.title()) && rig.says(kind.format()) && rig.says("Save"));
            for gone in FORMATS.into_iter().chain([FLM_DESCRIPTION, "Send"]) {
                assert!(!rig.says(gone), "{gone} is drawn");
            }
            assert_eq!(rig.click(l.save()), Some(DialogAction::Save(Flm)));
        }
    }
}
