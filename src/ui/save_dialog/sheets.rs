//! The Save dialog in the look of the app's other menus (owner, 31.12.): a sheet from below with the name, the formats
//! on two rails and its two answers, and a second one with what a render can be told.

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

/// The places of a sheet's parts, from above.
struct Rows<'a> {
    room: Rect,
    y: f32,
    m: &'a Metrics,
}

impl Rows<'_> {
    fn next(&mut self, h: f32) -> Rect {
        let r = Rect::from_x_y_ranges(self.room.x_range(), self.y..=self.y + self.m.u(h));
        self.y = r.bottom() + self.m.u(GAP);
        r
    }
}

impl SaveDialog {
    /// [`SaveDialog::show`] as a sheet.
    pub(super) fn sheet(&mut self, ctx: &Context, cx: &UiCtx) -> Option<DialogAction> {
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
        let song = self.preset.is_none() && self.fixed.is_none();
        let height = match self.page {
            Page::Render => 2.0 * RAIL + 2.0 * ROW + 3.0 * GAP,
            Page::Formats if song => FIELD + 2.0 * RAIL + ROW + 4.0 * GAP,
            Page::Formats if self.format == ExportFormat::Midi => FIELD + ROW + 2.0 * GAP,
            Page::Formats => FIELD + GAP,
        };
        let mut action = None;
        let closed = sheet::show(
            ctx,
            id,
            cx,
            head,
            m.u(height + sheet::ANSWER),
            |ui, room| {
                let rows = Rows {
                    room,
                    y: room.top(),
                    m,
                };
                let keys = room.with_min_y(room.bottom() - m.u(sheet::ANSWER));
                action = match self.page {
                    Page::Formats => self.name_sheet(ui, cx, id, rows, keys),
                    Page::Render => self.render_sheet(ui, cx, id, rows, keys),
                };
                false
            },
        );
        if closed {
            action = Some(DialogAction::Close);
        }
        action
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

    fn name_sheet(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        id: Id,
        mut rows: Rows,
        keys: Rect,
    ) -> Option<DialogAction> {
        let m = cx.m;
        let mut action = None;
        let edit = TextEdit::singleline(&mut self.name).id(id.with("name"));
        let mut field =
            crate::ui::main_menu::text_field(ui, cx, rows.next(FIELD), "File name", edit);
        crate::android_text::edit(&mut field, &mut self.name, usize::MAX);
        if field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
            action = self.save(false);
        } else if crate::android_text::REFOCUS && ui.memory(|mem| mem.focused().is_none()) {
            field.request_focus();
        }
        let song = self.preset.is_none() && self.fixed.is_none();
        if song {
            // What goes on being worked with, then what is listened to.
            for (k, four) in ExportFormat::ALL.chunks(4).enumerate() {
                let items: Vec<_> = (four.iter())
                    .map(|f| (usize::from(f.id()), f.button()))
                    .collect();
                let (r, now) = (rows.next(RAIL), usize::from(self.format.id()));
                if let Some(picked) = rail_of(ui, cx, id.with(("formats", k)), r, &items, now)
                    && let Some(format) = ExportFormat::from_id(picked as u8)
                {
                    self.format = format;
                }
            }
        }
        if song || self.format == ExportFormat::Midi {
            let row = rows.next(ROW);
            gear::front(ui.painter(), cx, row, m.u(0.2));
            let line = row.shrink2(vec2(m.u(0.45), 0.0));
            match self.format {
                ExportFormat::Flm => {
                    let key = Rect::from_min_max(
                        pos2(line.right() - m.u(3.6), line.top() + m.u(0.2)),
                        pos2(line.right(), line.bottom() - m.u(0.2)),
                    );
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
        if let Some(i) = sheet::answers(ui, cx, keys, labels, ids) {
            action = self.save(labels[i].0 == "Send");
        }
        action
    }

    fn render_sheet(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        id: Id,
        mut rows: Rows,
        keys: Rect,
    ) -> Option<DialogAction> {
        let m = cx.m;
        let some = self.selection_secs.is_some();
        let r = &mut self.render;
        let ranges = [(0, "Full song"), (1, "Trim start"), (2, "Selection")];
        let ranges = &ranges[..if some { 3 } else { 2 }];
        if let Some(k) = chosen(
            ui,
            cx,
            id,
            rows.next(RAIL),
            "Range",
            ranges,
            r.range as usize,
        ) {
            r.range = [
                RenderRange::Full,
                RenderRange::TrimSilence,
                RenderRange::Selection,
            ][k];
        }
        let tails = [(0, "Leave"), (1, "Cut"), (2, "Wrap")];
        let now = r.remainder as usize;
        if let Some(k) = chosen(ui, cx, id, rows.next(RAIL), "Tail", &tails, now) {
            r.remainder = [Remainder::Leave, Remainder::Cut, Remainder::Wrap][k];
        }
        let plate = rows.next(2.0 * ROW);
        gear::front(ui.painter(), cx, plate, m.u(0.2));
        gear::joint(ui.painter(), cx, plate.x_range(), plate.center().y);
        let (up, low) = plate.split_top_bottom_at_fraction(0.5);
        let halves = |r: Rect| {
            let (a, b) = r.split_left_right_at_fraction(0.5);
            [a, b].map(|r| r.shrink2(vec2(m.u(0.4), 0.0)))
        };
        let ([normalize, split], [high, master]) = (halves(up), halves(low));
        option(ui, cx, id, normalize, "Normalize level", &mut r.normalize);
        option(ui, cx, id, high, "High quality", &mut r.high_quality);
        option(ui, cx, id, split, "Split mixer tracks", &mut r.split);
        if r.split {
            let on = &mut r.master_effects;
            option(ui, cx, id, master, "Enable master FX", on);
        }
        let labels = [("Back", false), ("Render", false)];
        match sheet::answers(ui, cx, keys, &labels, |i| id.with(labels[i].0))? {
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
