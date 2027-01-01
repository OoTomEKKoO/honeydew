//! What the Save dialog draws, and where ([`super`]).

use eframe::egui::{Context, Id, Key, Rect, TextEdit, Ui, pos2, vec2};

use super::{DialogAction, ExportFormat, Page, RenderPage, SaveDialog};
use crate::metrics::Metrics;
use crate::project_files::PresetKind;
use crate::render::{Remainder, RenderRange};
use crate::ui::UiCtx;
use crate::ui::main_menu::duration;
use crate::ui::settings_tab::{rail_of, switch, text_key, words};
use crate::ui::sheet::{self, Head};
use crate::ui::widgets::gear;

/// Heights in U: the name's field, a rail, a row with a switch or a key, the gap between parts, a rail's caption.
const FIELD: f32 = 1.5;
const RAIL: f32 = 1.4;
const ROW: f32 = 1.5;
const GAP: f32 = 0.3;
const CAPTION: f32 = 2.9;
/// How high the song's sheet is over its answers, on both pages: it does not jump between them.
const SONG: f32 = FIELD + 2.0 * RAIL + ROW + 4.0 * GAP;

/// Where everything goes in the sheet's room.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Places {
    pub field: Rect,
    /// The rails with the formats, and the format's row.
    pub rails: [Rect; 2],
    pub row: Rect,
    /// The two answers' trough.
    pub answers: Rect,
    /// The render page: `Range` and `Tail`, and the plate with the switches.
    pub choices: [Rect; 2],
    pub plate: Rect,
}

/// From the answers at the foot of `room` upwards; `song`: with the formats; `row`: with the format's row.
fn places(room: Rect, m: &Metrics, song: bool, row: bool) -> Places {
    let over = |below: f32, h: f32| {
        let foot = below - m.u(GAP);
        Rect::from_x_y_ranges(room.x_range(), foot - m.u(h)..=foot)
    };
    let answers = room.with_min_y(room.bottom() - m.u(sheet::ANSWER));
    let line = over(answers.top(), ROW);
    let low = over(line.top(), RAIL);
    let up = over(low.top(), RAIL);
    let plate = over(answers.top(), 2.0 * ROW);
    let tail = over(plate.top(), RAIL);
    Places {
        field: over(
            match (song, row) {
                (true, _) => up.top(),
                (false, true) => line.top(),
                (false, false) => answers.top(),
            },
            FIELD,
        ),
        rails: [up, low],
        row: line,
        answers,
        choices: [over(tail.top(), RAIL), tail],
        plate,
    }
}

impl Places {
    /// The four switches: the upper two, then the lower two.
    fn switches(&self, m: &Metrics) -> [Rect; 4] {
        let (up, low) = self.plate.split_top_bottom_at_fraction(0.5);
        let halves = |r: Rect| {
            let (a, b) = r.split_left_right_at_fraction(0.5);
            [a, b].map(|r| r.shrink2(vec2(m.u(0.4), 0.0)))
        };
        let ([a, b], [c, d]) = (halves(up), halves(low));
        [a, b, c, d]
    }

    /// The key beside `Save project version`.
    fn version(&self, m: &Metrics) -> Rect {
        let line = self.row.shrink2(vec2(m.u(0.45), m.u(0.2)));
        line.with_min_x(line.right() - m.u(3.6))
    }
}

/// The places of the song's dialog on `screen`, once it has come up.
#[cfg(test)]
pub(crate) fn layout(screen: Rect, m: &Metrics) -> Places {
    let wide = screen.width().min(m.u(sheet::WIDEST)) - 2.0 * m.u(sheet::EDGE);
    let foot = screen.bottom() - m.u(sheet::EDGE);
    let high = m.u(SONG + sheet::ANSWER);
    let room = Rect::from_min_size(
        pos2(screen.center().x - wide / 2.0, foot - high),
        vec2(wide, high),
    );
    places(room, m, true, true)
}

#[cfg(test)]
impl Places {
    /// The middle of the `i`th format, in their order.
    pub(crate) fn format(&self, i: usize) -> eframe::egui::Pos2 {
        let r = self.rails[i / 4];
        pos2(
            r.left() + r.width() * ((i % 4) as f32 + 0.5) / 4.0,
            r.center().y,
        )
    }
    fn answer(&self, i: f32) -> eframe::egui::Pos2 {
        let r = self.answers;
        pos2(r.left() + r.width() * (0.25 + 0.5 * i), r.center().y)
    }
    /// `Send`, and on the render page `Back`.
    pub(crate) fn send(&self) -> eframe::egui::Pos2 {
        self.answer(0.0)
    }
    /// `Save`, and on the render page `Render`; the one answer of a preset's too.
    pub(crate) fn save(&self) -> eframe::egui::Pos2 {
        self.answer(1.0)
    }
    /// The key that closes the sheet.
    pub(crate) fn close(&self, m: &Metrics) -> eframe::egui::Pos2 {
        let y = self.field.top() - m.u(sheet::HEAD) + m.u((0.35 + sheet::HEAD) / 2.0);
        pos2(self.answers.right() - m.u(1.15 / 2.0), y)
    }
    /// `Normalize level`, `High quality`, `Split mixer tracks`, `Enable master FX`.
    pub(crate) fn switch(&self, i: usize, m: &Metrics) -> eframe::egui::Pos2 {
        self.switches(m)[[0, 2, 1, 3][i]].center()
    }
}

impl SaveDialog {
    /// Shows the dialog over everything; call every frame while it is open. Where a keyboard is there anyway, the name field
    /// keeps its focus.
    pub fn show(&mut self, ctx: &Context, cx: &UiCtx) -> Option<DialogAction> {
        let m = cx.m;
        let id = Id::new("save_dialog");
        if self.selection_secs.is_none() && self.render.range == RenderRange::Selection {
            self.render.range = RenderRange::Full;
        }
        let (title, word) = match self.page {
            Page::Render => (self.file(), self.length()),
            Page::Formats => (
                (self.preset.map(PresetKind::title).or(self.fixed))
                    .unwrap_or("Save song")
                    .to_owned(),
                (self.preset)
                    .map_or(self.format.description(), PresetKind::format)
                    .to_owned(),
            ),
        };
        let head = Head {
            title: &title,
            word: &word,
            color: None,
        };
        let (song, row) = (self.is_song(), self.has_row());
        let height = match (song, row) {
            (true, _) => SONG,
            (false, true) => FIELD + ROW + 2.0 * GAP,
            (false, false) => FIELD + GAP,
        };
        // Whether the keyboard was up as the finger came down: a tap beside the sheet then only puts it away.
        let typing = id.with("typing");
        if ctx.input(|i| i.pointer.any_pressed()) {
            let on = ctx.memory(|mem| mem.focused() == Some(id.with("name")));
            ctx.data_mut(|d| d.insert_temp(typing, on));
        }
        let mut shown = Rect::EVERYTHING;
        let mut action = None;
        let closed = sheet::show(
            ctx,
            id,
            cx,
            head,
            m.u(height + sheet::ANSWER),
            |ui, room| {
                shown = room.expand(m.u(sheet::EDGE));
                shown.min.y = room.top() - m.u(sheet::HEAD);
                let at = places(room, m, song, row);
                action = match self.page {
                    Page::Formats => self.name_sheet(ui, cx, id, &at),
                    Page::Render => self.render_sheet(ui, cx, id, &at),
                };
                false
            },
        );
        let beside = ctx
            .input(|i| {
                i.pointer
                    .any_click()
                    .then(|| i.pointer.interact_pos())
                    .flatten()
            })
            .is_some_and(|p| !shown.contains(p));
        let typing = ctx.data(|d| d.get_temp::<bool>(typing)) == Some(true);
        if closed && !(beside && typing) {
            action = Some(DialogAction::Close);
        }
        action
    }

    /// The song's own dialog, with all the formats.
    fn is_song(&self) -> bool {
        self.preset.is_none() && self.fixed.is_none()
    }

    fn has_row(&self) -> bool {
        self.is_song() || self.format == ExportFormat::Midi
    }

    /// The file a render writes: with Split on, the stems' folder.
    fn file(&self) -> String {
        let ext = self.format.ext();
        match self.render.split {
            true => format!("{} - Multitrack {ext}", self.name),
            false => format!("{}.{ext}", self.name),
        }
    }

    fn length(&self) -> String {
        let secs = match self.render.range {
            RenderRange::Selection => self.selection_secs.unwrap_or(self.song_secs),
            _ => self.song_secs,
        };
        format!("Estimated length: {}", duration(secs.max(0.0) as u64))
    }

    fn name_sheet(&mut self, ui: &mut Ui, cx: &UiCtx, id: Id, at: &Places) -> Option<DialogAction> {
        let m = cx.m;
        let mut action = None;
        let edit = TextEdit::singleline(&mut self.name).id(id.with("name"));
        let mut field = crate::ui::main_menu::text_field(ui, cx, at.field, "File name", edit);
        crate::android_text::edit(&mut field, &mut self.name, usize::MAX);
        if field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
            action = self.save(false);
        } else if crate::android_text::REFOCUS && ui.memory(|mem| mem.focused().is_none()) {
            field.request_focus();
        }
        if self.is_song() {
            // What goes on being worked with, then what is listened to.
            for (k, four) in ExportFormat::ALL.chunks(4).enumerate() {
                let items: Vec<_> = (four.iter())
                    .map(|f| (usize::from(f.id()), f.button()))
                    .collect();
                let (r, now) = (at.rails[k], usize::from(self.format.id()));
                if let Some(picked) = rail_of(ui, cx, id.with(("formats", k)), r, &items, now)
                    && let Some(format) = ExportFormat::from_id(picked as u8)
                {
                    self.format = format;
                }
            }
        }
        if self.has_row() {
            let row = at.row;
            gear::front(ui.painter(), cx, row, m.u(0.2));
            let line = row.shrink2(vec2(m.u(0.45), 0.0));
            match self.format {
                ExportFormat::Flm => {
                    let key = at.version(m);
                    let room = line.with_max_x(key.left() - m.u(0.2));
                    words(ui, cx, room, "Save project version", "");
                    if text_key(ui, cx, id.with("version"), key, "Save", false) {
                        action = Some(DialogAction::SaveVersion);
                    }
                }
                ExportFormat::Flp => {
                    let on = &mut self.flp_audio;
                    option(ui, cx, id, line, "Include rendered audio", on);
                }
                ExportFormat::Midi => {
                    let on = &mut self.midi_effects;
                    option(ui, cx, id, line, "Apply note effects", on);
                }
                _ => words(ui, cx, line, &self.length(), ""),
            }
        }
        // A preset is saved only.
        let labels: &[_] = match self.preset {
            Some(_) => &[("Save", false)],
            None => &[("Send", false), ("Save", false)],
        };
        let ids = |i: usize| id.with(labels[i].0);
        if let Some(i) = sheet::answers(ui, cx, at.answers, labels, ids) {
            action = self.save(labels[i].0 == "Send");
        }
        action
    }

    fn render_sheet(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        id: Id,
        at: &Places,
    ) -> Option<DialogAction> {
        let m = cx.m;
        let some = self.selection_secs.is_some();
        let r = &mut self.render;
        let ranges = [(0, "Full song"), (1, "Trim start"), (2, "Selection")];
        let ranges = &ranges[..if some { 3 } else { 2 }];
        if let Some(k) = chosen(ui, cx, id, at.choices[0], "Range", ranges, r.range as usize) {
            r.range = [
                RenderRange::Full,
                RenderRange::TrimSilence,
                RenderRange::Selection,
            ][k];
        }
        let tails = [(0, "Leave"), (1, "Cut"), (2, "Wrap")];
        let now = r.remainder as usize;
        if let Some(k) = chosen(ui, cx, id, at.choices[1], "Tail", &tails, now) {
            r.remainder = [Remainder::Leave, Remainder::Cut, Remainder::Wrap][k];
        }
        let plate = at.plate;
        gear::front(ui.painter(), cx, plate, m.u(0.2));
        gear::joint(ui.painter(), cx, plate.x_range(), plate.center().y);
        let [normalize, split, high, master] = at.switches(m);
        option(ui, cx, id, normalize, "Normalize level", &mut r.normalize);
        option(ui, cx, id, high, "High quality", &mut r.high_quality);
        option(ui, cx, id, split, "Split mixer tracks", &mut r.split);
        if r.split {
            let on = &mut r.master_effects;
            option(ui, cx, id, master, "Enable master FX", on);
        }
        let labels = [("Back", false), ("Render", false)];
        match sheet::answers(ui, cx, at.answers, &labels, |i| id.with(labels[i].0))? {
            0 => {
                self.page = Page::Formats;
                None
            }
            _ => Some(DialogAction::Render(RenderPage {
                // Kept while hidden, but it only acts with Split on.
                master_effects: self.render.split && self.render.master_effects,
                ..self.render
            })),
        }
    }
}

/// A switch at the right of `line`, which a tap anywhere on it flips.
fn option(ui: &mut Ui, cx: &UiCtx, id: Id, line: Rect, name: &str, on: &mut bool) {
    let end = line.with_min_x(line.right() - cx.m.u(1.75));
    let room = line.with_max_x(end.left() - cx.m.u(0.15));
    words(ui, cx, room, name, "");
    *on ^= switch(ui, cx, id.with(name), line, end, name, Some(*on));
}

/// A rail with its caption at the left.
fn chosen(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    line: Rect,
    caption: &str,
    items: &[(usize, &str)],
    now: usize,
) -> Option<usize> {
    let rail = line.with_min_x(line.left() + cx.m.u(CAPTION));
    words(ui, cx, line.with_max_x(rail.left()), caption, "");
    rail_of(ui, cx, id.with(caption), rail, items, now)
}
