//! THEMES in the app's look: the main menu's page for choosing and making a solid theme ([`Look`]). It takes the menu's
//! whole room over the transport, which stays in reach.
//!
//! The gallery shows every theme as a small device of its own metal: a window with a sound in it, a knob and a row of
//! keys. A tap puts it in use at once. The user's own stand first, then the finished ones, then a list of the classic
//! themes. EDIT opens the editor on the one in use, COPY saves it once more under a name of its own, SHARE hands its
//! file on, and IMPORT reads one.
//!
//! The editor has the real mixer in the theme being made on top, and under it four pages: HOUSING, CONTROLS, DISPLAYS
//! and COLOURS. Everything in it goes together, and text and marks find their own strength on the metal
//! ([`crate::ui::contrast`]). Every change applies to the app at once. A theme left without SAVE stays among the user's
//! own until the app closes.
//!
//! A classic theme has colour roles in place of a metal: EDIT opens the theme creator on it ([`super::theme_creator`]).

use eframe::egui::{
    Align2, Color32, Id, Painter, Rangef, Rect, Sense, Stroke, StrokeKind, TextEdit, Ui, UiBuilder,
    pos2, vec2,
};
use honeydew_audio::MeterSnapshot;
use honeydew_audio::device::{ModuleKey, ModuleMeter};

use super::{MainMenuAction, scroll};
use crate::metrics::FontSize;
use crate::settings::Settings;
use crate::song::{ChannelKind, Song};
use crate::theme::look::{
    Bars, Cap, Clips, Edges, Finish, GLASSES, Grid, Keys, LIGHTS, Look, METALS, Meters, Palette,
    Piano, Play, Pointer, Rim, Waves, blend,
};
use crate::theme::{Rgba, Theme, Tint, USER_THEME_ID, builtin_themes};
use crate::ui::mixer::{MixerState, housed};
use crate::ui::scroller::Scroller;
use crate::ui::settings_tab::{fader, key_row, rail_of, text_key};
use crate::ui::widgets::{Control, gear};
use crate::ui::{UiCtx, focus, housing};

// Sizes in U.
const HEAD: f32 = 2.2;
const SIDE: f32 = 0.45;
const HEADING: f32 = 0.85;
const RAIL: f32 = 1.45;
/// A fader's row in the editor.
const FADER: f32 = 1.5;
/// A small sample and the name under it.
const SAMPLE: f32 = 1.8;
const NAME: f32 = 0.75;
/// A device of the gallery, three to a row.
const DEVICE: f32 = 4.7;
/// The editor's picture: at least its head and the knobs, at the most down to the faders' feet.
const PICTURE: [f32; 2] = [6.4, 13.0];

const PAGES: [&str; 4] = ["HOUSING", "CONTROLS", "DISPLAYS", "COLOURS"];

/// What the page asks of the main menu.
pub(super) enum Asked {
    Do(Box<MainMenuAction>),
    /// Back to SETTINGS.
    Back,
    /// The theme creator, on the classic theme in use.
    Classic,
}

/// The page's state.
#[derive(Default)]
pub struct Desk {
    /// The page of the editor, or the gallery.
    page: Option<usize>,
    /// The theme in the editor: its name and what it is made of.
    name: String,
    look: Look,
    /// Edited and not saved: it stands among the user's own while the app runs.
    kept: Option<Theme>,
    /// The classic themes' list is open.
    classics: bool,
    /// The built-in ones, resolved once.
    builtins: Vec<Theme>,
    offset: f32,
    kinetic: Scroller,
    content_h: f32,
    /// How often SURPRISE ME was tapped.
    dice: u64,
    /// The editor's picture: a small song and its mixer.
    song: Option<Box<(Song, MixerState)>>,
}

impl Desk {
    /// The gallery from its top.
    pub fn gallery(&mut self) {
        (self.page, self.offset) = (None, 0.0);
    }

    /// The editor on `theme`, the one in use; `false` if it is a classic one, which has no look.
    pub fn edit(&mut self, theme: &Theme, s: &Settings) -> bool {
        let Some(look) = &theme.look else {
            return false;
        };
        self.look = look.clone();
        self.name = match s.custom_theme.is_empty() {
            true => format!("My {}", theme.name),
            false => theme.name.clone(),
        };
        (self.page, self.offset) = (Some(0), 0.0);
        true
    }

    /// `theme` was deleted: an unsaved edit of it goes too.
    pub fn forget(&mut self, theme: &Theme) {
        self.kept = self.kept.take().filter(|k| k.name != theme.name);
    }

    /// Puts the theme being made in use.
    fn apply(&mut self, s: &mut Settings) -> Theme {
        let name = match self.name.trim() {
            "" => "My theme",
            name => name,
        };
        let theme = Theme::solid(USER_THEME_ID, name, self.look.clone());
        s.custom_theme = theme.to_json();
        theme
    }

    /// Draws the page in `area`.
    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        area: Rect,
        s: &mut Settings,
        own: &[Theme],
    ) -> Option<Asked> {
        let m = cx.m;
        let id = Id::new("theme_desk");
        // Nothing gets through to the song.
        ui.interact(area, id, Sense::click_and_drag());
        let head = area.with_max_y(area.top() + m.u(HEAD));
        let bars = UiCtx {
            theme: cx.theme.bars(),
            m,
        };
        gear::metal(ui.painter(), cx, area, (0.05, -0.08));
        gear::metal(ui.painter(), &bars, head, (0.1, 0.02));
        gear::joint(ui.painter(), &bars, head.x_range(), head.bottom());
        let row = head.shrink2(vec2(m.u(SIDE), m.u(0.4)));
        let back = row.with_max_x(row.left() + m.u(1.5));
        gear::glass(ui.painter(), &bars, back, m.u(0.24));
        let touch = focus::interact(ui, back, id.with("back"), Sense::click());
        let face = back.shrink(m.u(0.07));
        if touch.is_pointer_button_down_on() {
            gear::raised(ui.painter(), &bars, face, None);
        }
        let ink = Stroke::new(1.1 * m.t(), gear::ink(&bars, 0.9));
        let (c, r) = (face.center(), m.u(0.28));
        let tip = pos2(c.x - 0.6 * r, c.y);
        (ui.painter()).line_segment([tip, tip + vec2(r, -r)], ink);
        (ui.painter()).line_segment([tip, tip + vec2(r, r)], ink);
        let gone = touch.clicked() || crate::ui::close_pressed(ui.ctx());
        let room = row.with_min_x(back.right() + m.u(0.4));
        let below = area.with_min_y(head.bottom());
        match self.page {
            Some(page) => {
                if gone {
                    self.gallery();
                    return None;
                }
                self.editor(ui, cx, &bars, (room, below), page, s, own)
            }
            None if gone => Some(Asked::Back),
            None => self.devices(ui, cx, &bars, (room, below), s, own),
        }
    }

    /// The gallery.
    fn devices(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        bars: &UiCtx,
        (room, below): (Rect, Rect),
        s: &mut Settings,
        own: &[Theme],
    ) -> Option<Asked> {
        let m = cx.m;
        let id = Id::new("theme_desk").with("gallery");
        let mut asked = None;
        let title = gear::engraved(bars, 1.0);
        gear::label(
            ui.painter(),
            bars,
            room,
            Align2::LEFT_CENTER,
            "THEMES",
            13,
            title,
        );
        let key = room.with_min_x(room.right() - m.u(4.0));
        if key_row(ui, bars, id.with("import"), key, &["IMPORT"]).is_some() {
            asked = Some(Asked::Do(Box::new(MainMenuAction::ImportTheme)));
        }
        if self.builtins.is_empty() {
            self.builtins = builtin_themes();
        }

        // What to do with the one in use stands still under the list.
        let foot = below.with_min_y(below.bottom() - m.u(RAIL + 0.6));
        let list = below.with_max_y(foot.top());
        let offset = scroll(
            ui,
            id.with("scroll"),
            m.u(1.0),
            &mut self.kinetic,
            list,
            self.content_h,
            &mut self.offset,
        );
        let outer = ui.clip_rect();
        ui.set_clip_rect(outer.intersect(list));
        let mut page = Page::new(list, offset, cx);
        let custom = !s.custom_theme.is_empty();
        let mut picked: Option<(Theme, bool)> = None;
        let mut fresh = false;

        page.heading(ui, cx, "MY THEMES");
        let kept = (self.kept.iter()).filter(|k| own.iter().all(|t| t.name != k.name));
        let mine: Vec<(&Theme, bool)> = (kept.map(|t| (t, true)))
            .chain(own.iter().map(|t| (t, false)))
            .collect();
        for (n, cell) in page
            .cells(3, DEVICE, mine.len() + 1)
            .into_iter()
            .enumerate()
        {
            let Some(&(theme, unsaved)) = mine.get(n) else {
                fresh |= new_device(ui, cx, id.with("new"), cell);
                continue;
            };
            let on = custom && cx.theme.name == theme.name;
            let name = match unsaved {
                true => format!("{} (not saved)", theme.name),
                false => theme.name.clone(),
            };
            if device(ui, cx, id.with(("own", n)), cell, theme, &name, on) {
                picked = Some((theme.clone(), false));
            }
        }

        page.heading(ui, cx, "FINISHED THEMES");
        let solid: Vec<&Theme> = self.builtins.iter().filter(|t| t.look.is_some()).collect();
        for (cell, theme) in page.cells(3, DEVICE, solid.len()).into_iter().zip(&solid) {
            let on = !custom && s.theme == theme.id;
            if device(ui, cx, id.with(theme.id), cell, theme, &theme.name, on) {
                picked = Some(((*theme).clone(), true));
            }
        }

        page.heading(ui, cx, "FONT");
        let row = page.row(1.9);
        gear::glass(ui.painter(), cx, row, m.u(0.24));
        for (n, cell) in gear::key_rects(row, &[1.0; crate::fonts::NAMES.len()])
            .into_iter()
            .enumerate()
        {
            if font_key(
                ui,
                cx,
                id.with(("font", n)),
                cell,
                n,
                usize::from(s.font) == n,
            ) {
                s.font = n as u8;
            }
        }
        page.gap(0.3);

        page.heading(ui, cx, "CLASSIC THEMES");
        let classic: Vec<&Theme> = self.builtins.iter().filter(|t| t.look.is_none()).collect();
        let row = page.row(1.9);
        let names: Vec<&str> = classic.iter().take(4).map(|t| t.name.as_str()).collect();
        let words = format!("{} …", names.join(", "));
        if list_key(ui, cx, id.with("classics"), row, &words, self.classics) {
            self.classics = !self.classics;
        }
        page.gap(0.1);
        for theme in classic.iter().filter(|_| self.classics) {
            let on = !custom && s.theme == theme.id;
            let row = page.row(1.5);
            if classic_row(ui, cx, id.with(theme.id), row, theme, on) {
                picked = Some(((*theme).clone(), true));
            }
        }
        page.gap(0.4);
        self.content_h = page.height();
        ui.set_clip_rect(outer);
        if fresh {
            self.look = cx.theme.look.clone().unwrap_or_default();
            let free = |n: &usize| own.iter().all(|t| t.name != format!("My theme {n}"));
            let n = (1..).find(free).unwrap_or(1);
            self.name = format!("My theme {n}");
            (self.page, self.offset) = (Some(0), 0.0);
            self.kept = Some(self.apply(s));
            return asked;
        }
        if let Some((theme, builtin)) = picked {
            crate::haptics::fine(ui.ctx());
            match builtin {
                true => (s.theme, s.custom_theme) = (theme.id, String::new()),
                false => s.custom_theme = theme.to_json(),
            }
        }

        gear::joint(ui.painter(), cx, foot.x_range(), foot.top());
        let rail = foot.shrink2(vec2(m.u(SIDE), 0.0));
        let rail = Rect::from_center_size(rail.center(), vec2(rail.width(), m.u(RAIL)));
        let keys = ["EDIT", "COPY", "SHARE"];
        // Only one of the user's own can go.
        let gone = Rect::from_min_max(pos2(rail.right() - m.u(4.4), rail.top()), rail.max);
        let rail = match custom {
            true => rail.with_max_x(gone.left() - m.u(0.3)),
            false => rail,
        };
        if custom && text_key(ui, cx, id.with("delete"), gone, "Delete", true) {
            let theme = cx.theme.clone();
            asked = Some(Asked::Do(Box::new(MainMenuAction::DeleteTheme(theme))));
        }
        match key_row(ui, cx, id.with("keys"), rail, &keys) {
            Some(0) if self.edit(cx.theme, s) => {}
            Some(0) => asked = Some(Asked::Classic),
            Some(1) => {
                let mut copy = cx.theme.clone();
                let taken = |name: &str| {
                    own.iter().any(|t| t.name == name)
                        || self.builtins.iter().any(|t| t.name == name)
                };
                copy.name = (2..)
                    .map(|n| format!("{} {n}", cx.theme.name))
                    .find(|name| !taken(name))
                    .unwrap_or_default();
                copy.id = USER_THEME_ID;
                s.custom_theme = copy.to_json();
                asked = Some(Asked::Do(Box::new(MainMenuAction::SaveTheme(copy))));
            }
            Some(_) => {
                asked = Some(Asked::Do(Box::new(MainMenuAction::ShareTheme(
                    cx.theme.clone(),
                ))))
            }
            None => {}
        }
        asked
    }

    /// The editor on its page `now`.
    #[allow(clippy::too_many_arguments)]
    fn editor(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        bars: &UiCtx,
        (room, below): (Rect, Rect),
        now: usize,
        s: &mut Settings,
        own: &[Theme],
    ) -> Option<Asked> {
        let m = cx.m;
        let id = Id::new("theme_desk").with("editor");
        let before = self.look.clone();
        let mut asked = None;
        let keys = room.with_min_x(room.right() - m.u(8.0));
        let tapped = key_row(ui, bars, id.with("head"), keys, &["SURPRISE ME", "SAVE"]);
        let field = room.with_max_x(keys.left() - m.u(0.3));
        let renamed = self.name_field(ui, bars, id.with("name"), field);
        match tapped {
            Some(0) => {
                self.dice += 1;
                let mut seed = ui.input(|i| i.time).to_bits() ^ self.dice.wrapping_mul(0x9E37_79B9);
                self.look = Look::surprise(|| {
                    // xorshift64*
                    seed = seed.max(1);
                    seed ^= seed >> 12;
                    seed ^= seed << 25;
                    seed ^= seed >> 27;
                    (seed.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 40) as f32 / (1u64 << 24) as f32
                });
            }
            Some(_) => {
                let theme = self.apply(s);
                self.name.clone_from(&theme.name);
                self.kept = None;
                asked = Some(Asked::Do(Box::new(MainMenuAction::SaveTheme(theme))));
            }
            None => {}
        }

        // The picture takes what the longest page leaves it.
        let page_h = 21.4;
        let free = below.height() / m.u(1.0) - page_h - RAIL - 1.3;
        let picture = below.shrink2(vec2(m.u(0.3), 0.0));
        let picture = Rect::from_min_size(
            picture.min + vec2(0.0, m.u(0.3)),
            vec2(picture.width(), m.u(free.clamp(PICTURE[0], PICTURE[1]))),
        );
        self.picture(ui, cx, picture);
        let tabs = Rect::from_min_size(
            pos2(below.left() + m.u(SIDE), picture.bottom() + m.u(0.45)),
            vec2(below.width() - m.u(2.0 * SIDE), m.u(RAIL)),
        );
        let items: Vec<(usize, &str)> = PAGES.into_iter().enumerate().collect();
        if let Some(page) = rail_of(ui, cx, id.with("tabs"), tabs, &items, now) {
            (self.page, self.offset) = (Some(page), 0.0);
        }

        let list = below.with_min_y(tabs.bottom() + m.u(0.2));
        let offset = scroll(
            ui,
            id.with("scroll"),
            m.u(1.0),
            &mut self.kinetic,
            list,
            self.content_h,
            &mut self.offset,
        );
        let outer = ui.clip_rect();
        ui.set_clip_rect(outer.intersect(list));
        let mut page = Page::new(list, offset, cx);
        let id = id.with(now);
        match now {
            0 => housing_page(ui, cx, id, &mut page, &mut self.look),
            1 => controls_page(ui, cx, id, &mut page, &mut self.look),
            2 => displays_page(ui, cx, id, &mut page, &mut self.look),
            _ => colours_page(ui, cx, id, &mut page, &mut self.look),
        }
        page.gap(0.4);
        self.content_h = page.height();
        ui.set_clip_rect(outer);
        if self.look != before || renamed {
            let theme = self.apply(s);
            // An edit of a saved one is not saved either.
            self.kept = (!own.contains(&theme)).then_some(theme);
        }
        asked
    }

    /// The theme's name, to type over. Whether it changed.
    fn name_field(&mut self, ui: &mut Ui, cx: &UiCtx, id: Id, rect: Rect) -> bool {
        let m = cx.m;
        let ink = gear::engraved(cx, 1.0);
        let high = ui.fonts_mut(|f| f.row_height(&m.font_id(FontSize::Pt12)));
        let line = Rect::from_center_size(rect.center(), vec2(rect.width(), high));
        ui.scope(|ui| {
            let v = ui.visuals_mut();
            v.text_cursor.stroke.color = ink;
            v.selection.bg_fill = ink.gamma_multiply(0.3);
            v.selection.stroke.color = ink;
            let edit = TextEdit::singleline(&mut self.name)
                .id(id)
                .char_limit(40)
                .frame(false)
                .margin(eframe::egui::Margin::ZERO)
                .text_color(ink)
                .font(m.font_id(FontSize::Pt12))
                .desired_width(line.width());
            let mut response = ui.put(line, edit);
            crate::android_text::edit(&mut response, &mut self.name, 40);
            response.changed()
        })
        .inner
    }

    /// The real mixer over a song, in the theme being made. It takes no touch.
    fn picture(&mut self, ui: &mut Ui, cx: &UiCtx, rect: Rect) {
        let m = cx.m;
        let (song, state) = &mut **self.song.get_or_insert_with(|| {
            Box::new((small_song(), {
                let mut state = MixerState::default();
                (state.selected, state.covered) = (Some(3), true);
                state
            }))
        });
        gear::glass(ui.painter(), cx, rect, m.u(0.28));
        let inner = rect.shrink(m.u(0.09));
        let mut ui = ui.new_child(UiBuilder::new().max_rect(inner).id_salt("theme picture"));
        ui.set_clip_rect(inner.intersect(ui.clip_rect()));
        ui.disable();
        ui.set_opacity(1.0);
        // The song behind it, with its lines and the playhead.
        let colors = &cx.theme.colors;
        let painter = ui.painter().clone();
        painter.rect_filled(inner, m.u(0.2), colors.background.to_color32());
        for k in 1..14 {
            let x = inner.left() + inner.width() * k as f32 / 14.0;
            let strong = if k % 4 == 2 { 0.16 } else { 0.07 };
            let line = Stroke::new(m.t() * 0.6, gear::grid(cx, gear::ink(cx, 1.0), strong));
            painter.vline(x, inner.y_range(), line);
        }
        let x = inner.left() + inner.width() * 2.0 / 14.0;
        painter.vline(x, inner.y_range(), Stroke::new(m.t(), gear::ink(cx, 1.0)));
        // The mixer goes on under the picture's edge.
        let outer = inner.with_min_y(inner.top() + m.u(0.75));
        let outer = outer.with_max_y(outer.top() + m.u(15.85));
        housing::body(&painter, cx, outer);
        let meters: Vec<ModuleMeter> = LEVELS
            .iter()
            .enumerate()
            .map(|(channel, &level)| ModuleMeter {
                key: ModuleKey {
                    channel,
                    instance_id: 0,
                },
                value: MeterSnapshot {
                    peak_left: level,
                    peak_right: 0.88 * level,
                    ..MeterSnapshot::default()
                },
                analysis: Vec::new(),
            })
            .collect();
        let body = outer.with_min_y(outer.top() + m.u(housing::RIM));
        housed::show_housed(
            &mut ui,
            cx,
            song,
            state,
            body,
            outer.height(),
            Some(&meters),
        );
        let window = outer.with_min_y(outer.bottom());
        housing::edges(&painter, cx, outer, window, false);
    }
}

/// How loud each strip of the picture is, its fader and its pan.
const LEVELS: [f32; 7] = [0.42, 0.62, 0.35, 0.3, 0.12, 0.3, 0.09];

/// The song in the editor's picture.
fn small_song() -> Song {
    let mut song = Song::default();
    let parts = [
        ("Drums", Tint::Red, 0.86, 0.5),
        ("Bass", Tint::Orange, 0.8, 0.5),
        ("Wavetable", Tint::Green, 0.76, 0.38),
        ("Pad", Tint::Sky, 0.7, 0.62),
        ("Break 120", Tint::Violet, 0.76, 0.5),
        ("SuperSaw", Tint::Ochre, 0.67, 0.5),
    ];
    while song.channels.len() <= parts.len() {
        song.add_channel(ChannelKind::Instrument);
    }
    song.channels.truncate(parts.len() + 1);
    song.channels[0].hue = Tint::Steel.hue();
    for (channel, (name, tint, level, pan)) in song.channels.iter_mut().skip(1).zip(parts) {
        (channel.name, channel.hue) = (name.into(), tint.hue());
        (channel.params.0[0], channel.params.0[1]) = (level, pan);
    }
    song
}

/// Where the next row of a scrolling page goes.
struct Page {
    left: f32,
    right: f32,
    top: f32,
    y: f32,
    u: f32,
}

impl Page {
    fn new(list: Rect, offset: f32, cx: &UiCtx) -> Self {
        let (u, top) = (cx.m.u(1.0), list.top() - offset);
        Self {
            left: list.left() + SIDE * u,
            right: list.right() - SIDE * u,
            top,
            y: top,
            u,
        }
    }

    fn height(&self) -> f32 {
        self.y - self.top
    }

    fn gap(&mut self, h: f32) {
        self.y += h * self.u;
    }

    /// The next row, `h` U high, with a gap under it.
    fn row(&mut self, h: f32) -> Rect {
        let y = self.y;
        self.gap(h);
        let row = Rect::from_x_y_ranges(self.left..=self.right, y..=self.y);
        self.gap(0.12);
        row
    }

    fn heading(&mut self, ui: &Ui, cx: &UiCtx, text: &str) {
        self.gap(0.18);
        let row = self.row(HEADING);
        let row = row.with_min_x(row.left() + 0.12 * self.u);
        let ink = gear::engraved(cx, 0.62);
        gear::label(ui.painter(), cx, row, Align2::LEFT_CENTER, text, 8, ink);
    }

    /// `n` cells of height `h`, `columns` to a row.
    fn cells(&mut self, columns: usize, h: f32, n: usize) -> Vec<Rect> {
        let gap = 0.22 * self.u;
        let w = (self.right - self.left - (columns - 1) as f32 * gap) / columns as f32;
        let mut cells = Vec::with_capacity(n);
        for k in 0..n {
            if k % columns == 0 && k > 0 {
                self.gap(h + 0.2);
            }
            let left = self.left + (k % columns) as f32 * (w + gap);
            let min = pos2(left, self.y);
            cells.push(Rect::from_min_size(min, vec2(w, h * self.u)));
        }
        self.gap(h + 0.12);
        cells
    }
}

/// The ring round what is chosen.
fn ring(painter: &Painter, cx: &UiCtx, rect: Rect, round: f32) {
    let m = cx.m;
    let ink = gear::engraved(cx, 1.0);
    let stroke = Stroke::new(1.2 * m.t(), ink);
    painter.rect_stroke(rect, round, stroke, StrokeKind::Outside);
}

/// A row of samples with names under them, `draw` painting number `k` in its window; the one tapped.
#[allow(clippy::too_many_arguments)]
fn samples(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    page: &mut Page,
    names: &[&str],
    now: Option<usize>,
    draw: impl Fn(&Painter, Rect, usize),
) -> Option<usize> {
    let m = cx.m;
    let mut picked = None;
    for (k, cell) in (page
        .cells(names.len(), SAMPLE + NAME, names.len())
        .into_iter())
    .enumerate()
    {
        let (window, name) = cell.split_top_bottom_at_y(cell.top() + m.u(SAMPLE));
        let touch = focus::interact(ui, cell, id.with(k), Sense::click());
        crate::haptics::pressed(ui.ctx(), &touch, crate::haptics::Kind::Detent);
        gear::glass(ui.painter(), cx, window, m.u(0.2));
        draw(ui.painter(), window.shrink(m.u(0.08)), k);
        if now == Some(k) {
            ring(ui.painter(), cx, window, m.u(0.2));
        }
        let ink = gear::engraved(cx, if now == Some(k) { 1.0 } else { 0.62 });
        gear::label(
            ui.painter(),
            cx,
            name,
            Align2::CENTER_CENTER,
            names[k],
            8,
            ink,
        );
        if touch.clicked() {
            picked = Some(k);
        }
    }
    picked
}

/// A rail of the choices `all`; the one `now` is raised, and a tap changes it.
fn choose<T: Copy + PartialEq>(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    page: &mut Page,
    all: &[(T, &'static str)],
    now: &mut T,
) {
    let items: Vec<(usize, &str)> = all.iter().enumerate().map(|(k, (_, l))| (k, *l)).collect();
    let on = all.iter().position(|(v, _)| v == now).unwrap_or(usize::MAX);
    if let Some(k) = rail_of(ui, cx, id, page.row(RAIL), &items, on) {
        *now = all[k].0;
    }
}

/// How a fader's value reads.
#[derive(Clone, Copy)]
enum Reads {
    /// From the middle, down and up.
    Off,
    Share,
    /// The marks round the knobs.
    Marks,
}

fn slider(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    page: &mut Page,
    (name, reads, rest): (&str, Reads, f32),
    value: &mut f32,
) {
    let m = cx.m;
    let row = page.row(FADER);
    let ink = gear::engraved(cx, 0.75);
    let word = row.with_min_x(row.left() + m.u(0.12));
    gear::label(ui.painter(), cx, word, Align2::LEFT_CENTER, name, 8, ink);
    let slot = row
        .with_min_x(row.left() + m.u(5.4))
        .with_max_x(row.right() - m.u(2.2));
    fader(ui, cx, id, slot, value, rest, gear::light(cx));
    let off = (200.0 * *value - 100.0).round();
    let shown = match reads {
        Reads::Off if off > 0.0 => format!("+{off:.0} %"),
        Reads::Off => format!("{:.0} %", off + 0.0),
        Reads::Marks if *value < 0.04 => "none".into(),
        Reads::Marks if (*value - rest).abs() < 0.04 => "normal".into(),
        _ => format!("{:.0} %", 100.0 * *value),
    };
    gear::label(ui.painter(), cx, word, Align2::RIGHT_CENTER, &shown, 8, ink);
}

fn note(ui: &Ui, cx: &UiCtx, page: &mut Page, text: &str) {
    let ink = gear::engraved(cx, 0.6);
    let row = page.row(1.2);
    gear::label(ui.painter(), cx, row, Align2::CENTER_CENTER, text, 8, ink);
}

fn housing_page(ui: &mut Ui, cx: &UiCtx, id: Id, page: &mut Page, look: &mut Look) {
    let m = cx.m;
    page.heading(ui, cx, "METAL");
    let near = nearest(look.metal, METALS.map(Rgba::hex));
    for (k, cell) in page.cells(6, 1.55, METALS.len()).into_iter().enumerate() {
        let touch = focus::interact(ui, cell, id.with(("metal", k)), Sense::click());
        crate::haptics::pressed(ui.ctx(), &touch, crate::haptics::Kind::Detent);
        let tone = Rgba::hex(METALS[k]).to_color32();
        let painter = ui.painter();
        painter.rect_filled(cell, m.u(0.2), Color32::from_black_alpha(210));
        let plate = cell.shrink(m.u(0.08));
        gear::slab(
            painter,
            plate,
            m.u(0.14),
            gear::tone(tone, 0.12),
            gear::tone(tone, -0.05),
        );
        if near == Some(k) {
            ring(painter, cx, cell, m.u(0.2));
        }
        if touch.clicked() {
            look.metal = Rgba::hex(METALS[k]);
        }
    }
    page.heading(ui, cx, "HEAD AND TRANSPORT BAR");
    let items: Vec<(usize, &str)> = Bars::ALL
        .iter()
        .enumerate()
        .map(|(k, b)| (k, b.label()))
        .collect();
    // A finished theme's own tone counts as the nearest of the four.
    let own = look.bars_tone.map(|_| look.bars_skin().metal);
    let on = match own {
        Some(own) => nearest(
            own,
            [0, 1, 2, 3].map(|k| {
                let one = Look {
                    bars: Bars::ALL[k],
                    bars_tone: None,
                    ..look.clone()
                };
                one.bars_skin().metal
            }),
        )
        .unwrap_or(0),
        None => Bars::ALL.iter().position(|b| *b == look.bars).unwrap_or(0),
    };
    if let Some(k) = rail_of(ui, cx, id.with("bars"), page.row(RAIL), &items, on) {
        (look.bars, look.bars_tone) = (Bars::ALL[k], None);
    }
    page.heading(ui, cx, "FINISH");
    let all = labelled(Finish::ALL, Finish::label);
    choose(ui, cx, id.with("finish"), page, &all, &mut look.finish);
    page.heading(ui, cx, "EDGES");
    let all = [Edges::Fine, Edges::Massive, Edges::Round].map(|e| (e, e.label()));
    choose(ui, cx, id.with("edges"), page, &all, &mut look.edges);
    page.heading(ui, cx, "RIM OF WINDOWS AND KEYS");
    let all = labelled(Rim::ALL, Rim::label);
    choose(ui, cx, id.with("rim"), page, &all, &mut look.rim);
    page.gap(0.35);
    for (name, reads, value) in [
        ("BRIGHTNESS", Reads::Off, &mut look.brightness),
        ("WARMTH", Reads::Off, &mut look.warmth),
        ("CONTRAST", Reads::Off, &mut look.contrast),
        ("LIGHT ON EDGES", Reads::Share, &mut look.edge_light),
    ] {
        slider(ui, cx, id.with(name), page, (name, reads, 0.5), value);
    }
    note(
        ui,
        cx,
        page,
        "Text and marks adjust themselves to stay readable.",
    );
}

/// Which of `all` is most like `c`: what a finished theme is made of need not be one of the editor's own.
fn nearest<const N: usize>(c: Rgba, all: [Rgba; N]) -> Option<usize> {
    let far = |k: usize| {
        let o = all[k];
        (c.r - o.r).powi(2) + (c.g - o.g).powi(2) + (c.b - o.b).powi(2)
    };
    (0..N).min_by(|&a, &b| far(a).total_cmp(&far(b)))
}

/// The choices of a set with their words.
fn labelled<T: Copy>(all: &[T], label: fn(T) -> &'static str) -> Vec<(T, &'static str)> {
    all.iter().map(|&v| (v, label(v))).collect()
}

fn controls_page(ui: &mut Ui, cx: &UiCtx, id: Id, page: &mut Page, look: &mut Look) {
    let m = cx.m;
    let caps: Vec<&str> = Cap::ALL.iter().map(|c| c.label()).collect();
    // Each sample is the real thing, in a theme that differs in this alone.
    let with = |change: &dyn Fn(&mut Look)| {
        let mut one = look.clone();
        change(&mut one);
        Theme::solid(USER_THEME_ID, "", one)
    };
    let knobs: Vec<Theme> = (Cap::ALL.iter())
        .map(|&c| with(&|l| (l.knobs, l.knobs_tone, l.knob_scale) = (c, None, 0.0)))
        .collect();
    let faders: Vec<Theme> = (Cap::ALL.iter())
        .map(|&c| with(&|l| (l.caps, l.caps_tone) = (c, None)))
        .collect();
    let boards: Vec<Theme> = (PIANOS.iter()).map(|&p| with(&|l| l.piano = p)).collect();
    let light = gear::light(cx);

    page.heading(ui, cx, "KNOBS");
    let place = |cap: Cap, own: Option<Rgba>| match own {
        Some(_) => None,
        None => Cap::ALL.iter().position(|c| *c == cap),
    };
    let now = place(look.knobs, look.knobs_tone);
    let picked = samples(
        ui,
        cx,
        id.with("knobs"),
        page,
        &caps,
        now,
        |painter, r, k| {
            let cx = UiCtx {
                theme: &knobs[k],
                m,
            };
            let c = Control::new(Id::NULL, r, "", light, 0.0);
            gear::knob_face(painter, &cx, r.center(), 1.55 * r.height(), 0.68, &c, false);
        },
    );
    if let Some(k) = picked {
        (look.knobs, look.knobs_tone) = (Cap::ALL[k], None);
    }
    page.heading(ui, cx, "POINTER");
    let all = labelled(Pointer::ALL, Pointer::label);
    choose(ui, cx, id.with("pointer"), page, &all, &mut look.pointer);
    page.heading(ui, cx, "FADER CAPS");
    let now = place(look.caps, look.caps_tone);
    let picked = samples(
        ui,
        cx,
        id.with("caps"),
        page,
        &caps,
        now,
        |painter, r, k| {
            let cap = Rect::from_center_size(r.center(), vec2(0.78, 0.9) * r.height());
            let own = faders[k].skin.map_or(Color32::GRAY, |s| s.cap.to_color32());
            let edge = gear::tone(own, 0.24);
            painter.rect_filled(cap.expand(0.35 * m.t()), m.u(0.1), edge);
            gear::slab(
                painter,
                cap,
                m.u(0.1),
                gear::tone(own, 0.22),
                gear::tone(own, -0.08),
            );
            for n in [-2.0, -1.0, 1.0, 2.0] {
                let y = cap.center().y + 0.18 * n * cap.height();
                let groove = Stroke::new(0.6 * m.t(), gear::tone(own, -0.4));
                painter.hline(cap.x_range().shrink(m.u(0.14)), y, groove);
            }
            let line = Stroke::new(m.t(), light);
            painter.hline(cap.x_range().shrink(m.u(0.12)), cap.center().y, line);
        },
    );
    if let Some(k) = picked {
        (look.caps, look.caps_tone) = (Cap::ALL[k], None);
    }
    page.heading(ui, cx, "KEYS THAT ARE ON");
    let all = labelled(Keys::ALL, Keys::label);
    choose(ui, cx, id.with("keys"), page, &all, &mut look.keys);
    page.heading(ui, cx, "KEYBOARD");
    let names = PIANOS.map(Piano::label);
    let now = PIANOS.iter().position(|p| *p == look.piano);
    let picked = samples(
        ui,
        cx,
        id.with("piano"),
        page,
        &names,
        now,
        |painter, r, k| {
            let c = &boards[k].colors;
            let r = Rect::from_center_size(
                r.center(),
                vec2(r.width().min(m.u(3.1)), 0.84 * r.height()),
            );
            let w = r.width() / 7.0;
            for n in 0..7 {
                let key = Rect::from_min_size(
                    pos2(r.left() + n as f32 * w, r.top()),
                    vec2(w, r.height()),
                );
                painter.rect_filled(
                    key.shrink2(vec2(0.3 * m.t(), 0.0)),
                    m.u(0.05),
                    c.white_key.to_color32(),
                );
            }
            for n in [1, 2, 4, 5, 6] {
                let x = r.left() + n as f32 * w;
                let key = Rect::from_x_y_ranges(
                    x - 0.3 * w..=x + 0.3 * w,
                    r.top()..=r.top() + 0.6 * r.height(),
                );
                painter.rect_filled(key, 0.0, c.black_key.to_color32());
            }
        },
    );
    if let Some(k) = picked {
        look.piano = PIANOS[k];
    }
    page.heading(ui, cx, "LEVEL METERS");
    let all = labelled(Meters::ALL, Meters::label);
    choose(ui, cx, id.with("meters"), page, &all, &mut look.meters);
    page.gap(0.35);
    let scale = ("KNOB SCALE", Reads::Marks, 0.6);
    slider(ui, cx, id.with("scale"), page, scale, &mut look.knob_scale);
}

const PIANOS: [Piano; 4] = [Piano::Piano, Piano::Dark, Piano::Ivory, Piano::Reversed];

fn displays_page(ui: &mut Ui, cx: &UiCtx, id: Id, page: &mut Page, look: &mut Look) {
    let m = cx.m;
    let light = gear::light(cx);
    page.heading(ui, cx, "DISPLAY GLASS");
    let names = GLASSES.map(|(name, _)| name);
    let now = nearest(look.glass, GLASSES.map(|(_, g)| Rgba::hex(g)));
    let picked = samples(
        ui,
        cx,
        id.with("glass"),
        page,
        &names,
        now,
        |painter, r, k| {
            painter.rect_filled(r, m.u(0.14), Rgba::hex(GLASSES[k].1).to_color32());
            wave(
                painter,
                r.shrink2(vec2(m.u(0.3), m.u(0.2))),
                m.u(0.16),
                light,
            );
        },
    );
    if let Some(k) = picked {
        look.glass = Rgba::hex(GLASSES[k].1);
    }
    page.heading(ui, cx, "LIGHT OF TEXT AND SYMBOLS");
    let names = LIGHTS.map(|(name, _)| name);
    let now = nearest(look.light, LIGHTS.map(|(_, l)| Rgba::hex(l)));
    let glass = look.glass.to_color32();
    let picked = samples(
        ui,
        cx,
        id.with("light"),
        page,
        &names,
        now,
        |painter, r, k| {
            painter.rect_filled(r, m.u(0.14), glass);
            let ink = Rgba::hex(LIGHTS[k].1).to_color32();
            gear::label(painter, cx, r, Align2::CENTER_CENTER, "120", 12, ink);
        },
    );
    if let Some(k) = picked {
        look.light = Rgba::hex(LIGHTS[k].1);
    }
    page.heading(ui, cx, "GRID LINES");
    let all = [Grid::Quiet, Grid::Normal, Grid::Clear].map(|g| (g, g.label()));
    choose(ui, cx, id.with("grid"), page, &all, &mut look.grid);
    page.heading(ui, cx, "CLIPS");
    let all = labelled(Clips::ALL, Clips::label);
    choose(ui, cx, id.with("clips"), page, &all, &mut look.clips);
    page.heading(ui, cx, "WAVES");
    let all = labelled(Waves::ALL, Waves::label);
    choose(ui, cx, id.with("waves"), page, &all, &mut look.waves);
    page.gap(0.35);
    for (name, reads, rest, value) in [
        ("BRIGHTNESS", Reads::Off, 0.5, &mut look.shine),
        ("GLOW", Reads::Share, 0.5, &mut look.glow),
        ("CLIP STRENGTH", Reads::Share, 0.6, &mut look.clip_strength),
    ] {
        slider(ui, cx, id.with(name), page, (name, reads, rest), value);
    }
}

fn colours_page(ui: &mut Ui, cx: &UiCtx, id: Id, page: &mut Page, look: &mut Look) {
    let m = cx.m;
    page.heading(ui, cx, "ONE PALETTE FOR THE WHOLE APP");
    for (k, &palette) in Palette::ALL.iter().enumerate() {
        let row = page.row(1.75);
        let touch = focus::interact(ui, row, id.with(("palette", k)), Sense::click());
        crate::haptics::pressed(ui.ctx(), &touch, crate::haptics::Kind::Detent);
        let on = look.palette == palette;
        gear::glass(ui.painter(), cx, row, m.u(0.22));
        if on || touch.is_pointer_button_down_on() {
            let face = row.shrink(m.u(0.07));
            gear::raised(ui.painter(), cx, face, on.then_some(gear::light(cx)));
        }
        let word = row.with_min_x(row.left() + m.u(0.5));
        let ink = gear::key_ink(cx, on.then_some(gear::light(cx)), 0.75);
        gear::label(
            ui.painter(),
            cx,
            word,
            Align2::LEFT_CENTER,
            palette.label(),
            9,
            ink,
        );
        let strip = row.with_min_x(row.left() + m.u(3.3)).shrink(m.u(0.2));
        ui.painter().rect_filled(strip, m.u(0.12), gear::floor(cx));
        let inner = strip.shrink(m.u(0.08));
        let w = inner.width() / 16.0;
        for (n, tint) in Tint::ALL.iter().enumerate() {
            let at = Rect::from_min_size(
                pos2(inner.left() + n as f32 * w, inner.top()),
                vec2(w, inner.height()),
            );
            let color = palette.of(tint.base()).to_color32();
            let chip = at.shrink2(vec2(m.u(0.03), 0.0));
            ui.painter().rect_filled(chip, m.u(0.08), color);
        }
        if touch.clicked() {
            look.palette = palette;
        }
    }
    page.heading(ui, cx, "ACCENT");
    let seat = page.row(2.9);
    if let Some(tint) = gear::swatches(ui, cx, id.with("accent"), seat, Some(look.accent)) {
        look.accent = tint;
    }
    page.heading(ui, cx, "PLAY KEY");
    let all = labelled(Play::ALL, Play::label);
    choose(ui, cx, id.with("play"), page, &all, &mut look.play);
    note(ui, cx, page, "Loop stays yellow, recording stays red.");
}

/// A sound in `rect`, its bars `step` apart.
fn wave(painter: &Painter, rect: Rect, step: f32, ink: Color32) {
    let n = (rect.width() / step).floor().max(1.0) as usize;
    let left = rect.center().x - 0.5 * n as f32 * step;
    for k in 0..n {
        let t = k as f32;
        let high = 0.3 + 0.35 * (0.9 * t).sin().abs() + 0.35 * (2.3 * t + 0.6).sin().abs();
        let x = left + (t + 0.5) * step;
        let at = (rect.center().y, 0.5 * rect.height());
        gear::wave_bar(painter, (x, step), at, (-high, high), ink);
    }
}

/// `theme` as a small device in `cell` with `name` under it, `on` while it is in use. Whether it was tapped.
fn device(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    cell: Rect,
    theme: &Theme,
    name: &str,
    on: bool,
) -> bool {
    let m = cx.m;
    let touch = focus::interact(ui, cell, id, Sense::click());
    if !ui.clip_rect().intersects(cell) {
        return false;
    }
    let (body, word) = cell.split_top_bottom_at_y(cell.bottom() - m.u(0.95));
    let painter = ui.painter();
    let round = m.u(0.28);
    let own = UiCtx { theme, m };
    // Everything on it is in its own colours.
    gear::set_look(theme);
    let held = if touch.is_pointer_button_down_on() {
        0.06
    } else {
        0.0
    };
    painter.rect_filled(
        body.expand(0.6 * m.t()),
        round,
        Color32::from_black_alpha(120),
    );
    let tones = (
        gear::shade(&own, 0.14 + held),
        gear::shade(&own, -0.06 + held),
    );
    gear::slab(painter, body, round, tones.0, tones.1);
    let edge = Rangef::new(body.left() + round, body.right() - round);
    gear::sheen(painter, edge, body.top(), m.t() * 0.6, 70);
    let inner = body.shrink(m.u(0.3));
    let (up, low) = inner.split_top_bottom_at_y(inner.bottom() - m.u(1.0));
    let up = up.with_max_y(up.bottom() - m.u(0.2));
    let window = up.with_max_x(up.left() + 0.58 * up.width());
    gear::glass(painter, &own, window, m.u(0.14));
    let light = gear::light(&own);
    wave(
        painter,
        window.shrink2(vec2(m.u(0.2), m.u(0.25))),
        m.u(0.16),
        light,
    );
    let dial = up.with_min_x(window.right() + m.u(0.1));
    let c = Control::new(Id::NULL, dial, "", light, 0.0);
    let d = (1.25 * dial.height()).min(1.12 * dial.width());
    gear::knob_face(painter, &own, dial.center(), d, 0.7, &c, false);
    gear::glass(painter, &own, low, m.u(0.14));
    let tints = [None, Some(Tint::Red), Some(Tint::Ochre), Some(Tint::Sky)];
    for (k, key) in gear::key_rects(low, &[1.0; 4]).into_iter().enumerate() {
        if k == 0 {
            gear::raised(painter, &own, key.shrink(m.u(0.06)), Some(light));
        }
        let color = tints[k].map_or(light, |t| gear::tint(&own, t));
        let mark = Rect::from_center_size(key.center(), vec2(m.u(0.42), m.u(0.14)));
        painter.rect_filled(mark, m.u(0.05), color);
    }
    gear::set_look(cx.theme);
    if on {
        ring(painter, cx, body.expand(m.u(0.06)), round);
    }
    let ink = gear::engraved(cx, if on { 1.0 } else { 0.7 });
    gear::label(painter, cx, word, Align2::CENTER_CENTER, name, 9, ink);
    touch.clicked()
}

/// A font's key: its name and some figures, written in it. Whether it was tapped.
fn font_key(ui: &mut Ui, cx: &UiCtx, id: Id, cell: Rect, n: usize, on: bool) -> bool {
    let m = cx.m;
    let touch = focus::interact(ui, cell, id, Sense::click());
    let name = crate::fonts::NAMES[n];
    touch.widget_info(|| {
        let kind = eframe::egui::WidgetType::RadioButton;
        eframe::egui::WidgetInfo::selected(kind, true, on, name)
    });
    crate::haptics::pressed(ui.ctx(), &touch, crate::haptics::Kind::Detent);
    let light = on.then_some(gear::light(cx));
    let face = cell.shrink(m.u(0.07));
    if on || touch.is_pointer_button_down_on() {
        gear::raised(ui.painter(), cx, face, light);
    }
    let family = crate::fonts::family(ui.ctx(), n);
    let (up, low) = face
        .shrink2(vec2(0.0, m.u(0.22)))
        .split_top_bottom_at_fraction(0.56);
    let write = |at: Rect, text: &str, pts: f32, ink: Color32| {
        let font = eframe::egui::FontId::new(m.font_id_pt(pts).size, family.clone());
        ui.painter()
            .text(at.center(), Align2::CENTER_CENTER, text, font, ink);
    };
    write(up, name, 11.0, gear::key_ink(cx, light, 0.9));
    write(low, "120.0 BPM", 8.0, gear::key_ink(cx, light, 0.55));
    touch.clicked()
}

/// The empty place for a new theme.
fn new_device(ui: &mut Ui, cx: &UiCtx, id: Id, cell: Rect) -> bool {
    let m = cx.m;
    let touch = focus::interact(ui, cell, id, Sense::click());
    let (body, word) = cell.split_top_bottom_at_y(cell.bottom() - m.u(0.95));
    let painter = ui.painter();
    gear::glass(painter, cx, body, m.u(0.28));
    let ink = gear::ink(
        cx,
        if touch.is_pointer_button_down_on() {
            1.0
        } else {
            0.75
        },
    );
    let (c, r, line) = (body.center(), m.u(0.5), Stroke::new(1.2 * m.t(), ink));
    painter.hline(c.x - r..=c.x + r, c.y, line);
    painter.vline(c.x, c.y - r..=c.y + r, line);
    let ink = gear::engraved(cx, 0.7);
    gear::label(
        painter,
        cx,
        word,
        Align2::CENTER_CENTER,
        "New theme",
        9,
        ink,
    );
    touch.clicked()
}

/// The key that opens and closes the classic themes' list.
fn list_key(ui: &mut Ui, cx: &UiCtx, id: Id, row: Rect, words: &str, open: bool) -> bool {
    let m = cx.m;
    let touch = focus::interact(ui, row, id, Sense::click());
    gear::front(ui.painter(), cx, row, m.u(0.22));
    let room = row.shrink2(vec2(m.u(0.5), 0.0));
    let ink = gear::engraved(cx, 0.9);
    let words_at = room.with_max_x(room.right() - m.u(1.2));
    gear::label(
        ui.painter(),
        cx,
        words_at,
        Align2::LEFT_CENTER,
        words,
        9,
        ink,
    );
    let (c, r) = (pos2(room.right() - m.u(0.3), room.center().y), m.u(0.24));
    let up = if open { -1.0 } else { 1.0 };
    let line = Stroke::new(m.t(), ink);
    let tip = pos2(c.x, c.y + 0.5 * up * r);
    (ui.painter()).line_segment([tip, tip + vec2(-r, -up * r)], line);
    (ui.painter()).line_segment([tip, tip + vec2(r, -up * r)], line);
    touch.clicked()
}

/// One of the classic themes: its colours and its name.
fn classic_row(ui: &mut Ui, cx: &UiCtx, id: Id, row: Rect, theme: &Theme, on: bool) -> bool {
    let m = cx.m;
    let touch = focus::interact(ui, row, id, Sense::click());
    gear::glass(ui.painter(), cx, row, m.u(0.2));
    let light = on.then_some(gear::light(cx));
    if on || touch.is_pointer_button_down_on() {
        gear::raised(ui.painter(), cx, row.shrink(m.u(0.07)), light);
    }
    let c = &theme.colors;
    for (k, color) in [c.background, c.module_fill, c.accent]
        .into_iter()
        .enumerate()
    {
        let at = pos2(
            row.left() + m.u(0.4 + 0.75 * k as f32),
            row.center().y - m.u(0.3),
        );
        let chip = Rect::from_min_size(at, vec2(m.u(0.65), m.u(0.6)));
        ui.painter().rect_filled(chip, m.u(0.1), color.to_color32());
        let edge = blend(color, Rgba::hex(0xFFFFFF), 0.2).to_color32();
        let edge = Stroke::new(0.4 * m.t(), edge);
        (ui.painter()).rect_stroke(chip, m.u(0.1), edge, StrokeKind::Inside);
    }
    let word = row.with_min_x(row.left() + m.u(3.0));
    let ink = gear::key_ink(cx, light, 0.85);
    gear::label(
        ui.painter(),
        cx,
        word,
        Align2::LEFT_CENTER,
        &theme.name,
        10,
        ink,
    );
    touch.clicked()
}
