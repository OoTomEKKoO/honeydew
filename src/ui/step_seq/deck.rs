//! The step sequencer's lower block (owner's design, `prototypes/gear/ton_4_drums.png`): three tabs that all work on the
//! selected row, and nothing that opens or slides about.
//!
//! - `SAMPLE`: the row's sound, drawn by the host ([`crate::ui::drums::show_sample`]) in [`Deck::sample`].
//! - `GROOVE`: the pattern's tools, one a row: its name, what it is set to and the keys that do it: `EUCLID`, `RANDOM`,
//!   the row's own length and offset with the shift keys, and the swing. The fields that set a pattern write it live while a finger holds them, as one undo step.
//! - `VALUES`: the row's velocities, pans, pitches, repeats or chances as bars exactly under the grid's columns
//!   ([`super::StepSeqView::graph_lane`]), over the dice that moves them by chance.
//!
//! A tap on the tab that is shown folds the block down to its tabs, and up again; a low window starts with it folded.
//! While the editor is pulled lower the block gives way in stages, and its knobs keep their size: first the picture over
//! them gets lower and fades ([`PAGE_H`] to [`KNOBS_H`]), then the whole page slides shut ([`Deck::tick`]).
//!
//! On a phone on its side the block stands at the right of the rows ([`Deck::side`]), with a fourth tab, `PADS`; under
//! the other pages one row of pads stays.

use eframe::egui::{Align2, Color32, Id, Rangef, Rect, Sense, Ui, pos2, vec2};

use super::{StepAction, edit};
use crate::icons::{IconId, draw_icon};
use crate::metrics::Metrics;
use crate::song::{Clip, TimeSig};
use crate::ui::graph_lane::{self, Prop};
use crate::ui::widgets::{self, Bar, Control, ItemList, gear, item_list_index};
use crate::ui::{UiCtx, housing};

/// The tabs' bar and the page under it, in U; the page takes at most [`SHARE`] of a lower editor.
pub(crate) const BAR_H: f32 = 1.7;
const PAGE_H: f32 = 8.7;
const SHARE: f32 = 0.46;
/// What the page takes without the picture: a row of knobs over a row of keys. It is never lower.
const KNOBS_H: f32 = 5.4;
/// What the rows and their ruler keep before the page folds itself shut.
const ROWS_LEFT: f32 = 3.4;
/// Beside the rows: the block's share of the editor's width and its limits, the row of pads under a page, and the
/// room its tabs leave for the close key, in U.
const SIDE_SHARE: f32 = 0.37;
const SIDE_W: [f32; 2] = [10.0, 15.0];
const SIDE_PADS: f32 = 2.6;
pub(crate) const SIDE_KEYS: f32 = 6.2;
/// An editor lower than this starts with the page folded, in U.
const LOW: f32 = 19.0;
/// The groove page's names and where its keys start, as shares of its width; a trough of keys, and the dice's row under
/// the values, in U.
const NAMES_W: f32 = 0.135;
const KEYS_X: f32 = 0.63;
const TOOL_H: f32 = 1.55;
pub(super) const DICE_H: f32 = 1.75;
/// The longest a pad's own length goes.
pub(crate) const MAX_LEN: usize = 64;

/// The pages, in the tabs' order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    Sample,
    Groove,
    Values,
    /// What was played over the clip ([`crate::ui::rounds`]).
    Rounds,
}

const PAGES: [(Page, &str); 4] = [
    (Page::Sample, "SAMPLE"),
    (Page::Groove, "GROOVE"),
    (Page::Values, "VALUES"),
    (Page::Rounds, "ROUNDS"),
];

/// The groove page's fields.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Field {
    Hit,
    Rot,
    Density,
    Vary,
    Len,
    Offset,
    Amount,
    Swing,
}

/// The block's state in one editor. Nothing of it is saved with the song but what its fields write.
#[derive(Clone, Debug, PartialEq)]
pub struct Deck {
    /// The host shows it (the drum editor; the bare grid of a test has none).
    pub on: bool,
    pub page: Page,
    /// Folded or not by hand; untouched, the editor's height decides.
    pub open: Option<bool>,
    /// The block stands at the right of the rows (a phone on its side); the host sets it.
    pub side: bool,
    /// Beside the rows, the pads show in place of the page.
    pub pads: bool,
    /// What the rows and their ruler take when all of them show, in points: the page gets all the room under them.
    pub(crate) rows_h: f32,
    /// The page's height on its way, in points ([`Self::tick`]).
    height: Option<f32>,
    /// It was unfolded by itself: once open it folds only when the rows need its room.
    grown: bool,
    /// Opened by hand in an editor this low: it stays until the editor gets lower still.
    forced: Option<f32>,
    /// `HIT`, `ROT`, `DEN` (%), `VAR` (%), and how far the dice moves a value (%): not part of the song.
    euclid: (usize, usize),
    random: (u8, u8),
    amount: u8,
    /// A held `LEN` or `OFS` field's (length, offset): the edit goes out when it is let go.
    pending: Option<(usize, usize)>,
    /// The field a finger changes, and whether it has written into the pattern (its end closes the undo step).
    held: Option<(Field, bool)>,
    seed: u64,
    /// The seed of the pattern a held `DEN` shows: it stays while it is held, so that only the density moves.
    preview_seed: u64,
    /// The page's rect in this frame, while `SAMPLE` shows: the host draws it.
    pub sample: Option<Rect>,
    /// What a held `SWING` was last put at, in %.
    swing: u8,
    /// The page's height, the least it works in (both in U) and its share of a lower editor: another editor's block
    /// ([`crate::ui::block`]) has its own.
    pub(crate) size: PageSize,
    /// In the housing: the most the page may take, in points. The page opens to its full height at once, and the editor
    /// makes room for it; the host moves it ([`Self::tick`]) before it lays the editor out.
    pub(crate) goal: Option<f32>,
    /// The frame [`Self::tick`] last moved the page in.
    ticked: Option<u64>,
    /// No pads beside the rows: the page has all of the block.
    pub(crate) bare: bool,
}

/// See [`Deck::size`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PageSize {
    pub tall: f32,
    pub least: f32,
    pub share: f32,
}

impl Default for Deck {
    fn default() -> Self {
        Self {
            on: false,
            page: Page::default(),
            open: None,
            side: false,
            pads: true,
            rows_h: f32::INFINITY,
            height: None,
            grown: false,
            forced: None,
            euclid: (4, 0),
            random: (50, 30),
            amount: 40,
            pending: None,
            held: None,
            seed: 0x9E37_79B9_7F4A_7C15,
            preview_seed: 1,
            sample: None,
            swing: 0,
            size: PageSize {
                tall: PAGE_H,
                least: KNOBS_H,
                share: SHARE,
            },
            goal: None,
            ticked: None,
            bare: false,
        }
    }
}

/// Where the block lies: the rows' part over it, its tabs, and its page while that is unfolded.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Split {
    pub above: Rect,
    pub bar: Rect,
    pub page: Option<Rect>,
    /// Beside the rows: the room of the pads, all of the block's or a row under the page.
    pub pads: Option<Rect>,
}

/// `name` at the right of `room`, all of it: smaller and on two lines before anything is cut.
pub(crate) fn full_name(
    painter: &eframe::egui::Painter,
    cx: &UiCtx,
    room: Rect,
    name: &str,
    ink: Color32,
) {
    name_in(painter, cx, room, name, ink, eframe::egui::Align::RIGHT);
}

/// [`full_name`] at the `side` of `room`.
pub(crate) fn name_in(
    painter: &eframe::egui::Painter,
    cx: &UiCtx,
    room: Rect,
    name: &str,
    ink: Color32,
    side: eframe::egui::Align,
) {
    if !room.is_positive() {
        return;
    }
    // A name of one long word breaks where it must.
    let laid = |pts: f32| {
        let mut job = eframe::egui::text::LayoutJob::simple(
            name.to_owned(),
            cx.m.font_id_pt(pts),
            ink,
            room.width(),
        );
        job.halign = side;
        painter.layout_job(job)
    };
    let fits =
        |g: &std::sync::Arc<eframe::egui::Galley>| g.rows.len() <= 2 && g.size().y <= room.height();
    let galley = [10.0, 9.0, 8.0, 7.0, 6.0]
        .into_iter()
        .map(laid)
        .find(fits)
        .unwrap_or_else(|| laid(5.0));
    let at = eframe::egui::pos2(
        side.align_size_within_range(0.0, room.x_range()).min,
        room.center().y - galley.size().y / 2.0,
    );
    painter.with_clip_rect(room).galley(at, galley, ink);
}

impl Deck {
    fn unfolded(&self, editor: Rect, m: &Metrics) -> bool {
        let roomy = editor.height() >= m.u(LOW) || editor.height() >= self.fit_height(m) - 1.0;
        (self.open).unwrap_or(self.grown || roomy)
    }

    /// The editor's height, in points, at which every row shows over the whole block.
    pub(crate) fn fit_height(&self, m: &Metrics) -> f32 {
        self.rows_h + m.u(BAR_H + self.size.tall)
    }

    /// The editor opens: the block stands unfolded again on its first page, however it was left.
    pub(crate) fn opened(&mut self) {
        (self.page, self.pads) = (Page::Sample, false);
        // Unfolded, however low the editor stands: with its rows' least and the knobs it always fits (owner, 27.12.).
        (self.open, self.forced, self.height) = (Some(true), Some(0.0), None);
    }

    /// Folded away, without a way there.
    pub(crate) fn fold_now(&mut self) {
        (self.open, self.forced, self.height) = (Some(false), None, None);
        self.grown = false;
    }

    /// Folded or unfolded by hand, in an editor `h` points tall.
    pub(crate) fn fold(&mut self, open: bool, h: f32) {
        self.open = Some(open);
        if open {
            self.forced = Some(h);
        }
    }

    /// Folded or unfolded as `other` is: the editor's two ways to show a lane have one block.
    pub(crate) fn fold_like(&mut self, other: &Self) {
        (self.open, self.forced) = (other.open, other.forced);
        (self.height, self.grown) = (other.height, other.grown);
    }

    /// How tall the page stands now, on its way or there, in points.
    pub(crate) fn page_h(&self) -> f32 {
        self.height.unwrap_or(0.0)
    }

    /// The height the page wants in `editor`, in points: 0 while it is folded, by hand or for want of room.
    fn wanted(&self, editor: Rect, m: &Metrics) -> f32 {
        let (h, knobs) = (editor.height(), m.u(self.size.least));
        if !self.unfolded(editor, m) {
            return 0.0;
        }
        if let Some(goal) = self.goal {
            let page = goal.min(m.u(self.size.tall));
            return if page >= knobs - 0.01 { page } else { 0.0 };
        }
        let room = (h * self.size.share)
            .max((h - m.u(BAR_H + ROWS_LEFT)).min(knobs))
            .max(h - m.u(BAR_H) - self.rows_h);
        if room >= knobs - 0.01 {
            return room.min(m.u(self.size.tall));
        }
        match self.forced {
            Some(at) if h > at - m.u(0.5) => knobs.min(h - m.u(BAR_H)).max(0.0),
            _ => 0.0,
        }
    }

    /// Moves the page toward the height it wants in `editor`: before anything of the frame is laid out by it.
    /// Once a frame, whoever asks first. Returns whether it moved.
    pub(crate) fn tick(&mut self, ctx: &eframe::egui::Context, editor: Rect, m: &Metrics) -> bool {
        let frame = Some(ctx.cumulative_frame_nr());
        if self.goal.is_some() && self.ticked == frame {
            return false;
        }
        self.ticked = frame;
        let was = self.height;
        self.grown |= self.open.is_none() && self.unfolded(editor, m);
        let wanted = self.wanted(editor, m);
        let step = crate::ui::anim::step(ctx, 0.74);
        let now = self.height.unwrap_or(wanted);
        // The picture's part follows the finger at once; only folding and unfolding take their time.
        let both = now >= m.u(self.size.least) - 0.01 && wanted > 0.0;
        let next = now + (wanted - now) * step;
        let there = both || (wanted - next).abs() < 0.5 / m.ppp();
        self.height = Some(if there { wanted } else { next });
        if !there {
            ctx.request_repaint();
        }
        was != self.height
    }

    /// The page shown, `None` while the pads have its place.
    fn shown(&self) -> Option<Page> {
        (!(self.side && self.pads)).then_some(self.page)
    }

    /// `editor` split for the block; `None` while the host shows none.
    pub(crate) fn split(&self, editor: Rect, m: &Metrics) -> Option<Split> {
        if !self.on {
            return None;
        }
        if self.side {
            let w = (editor.width() * SIDE_SHARE).clamp(m.u(SIDE_W[0]), m.u(SIDE_W[1]));
            let left = m.round_px(editor.right() - w);
            let block = editor.with_min_x(left);
            let (bar, room) = block.split_top_bottom_at_y(m.round_px(block.top() + m.u(BAR_H)));
            if self.bare {
                return Some(Split {
                    above: editor.with_max_x(left - m.t()),
                    bar,
                    page: Some(room),
                    pads: None,
                });
            }
            let row = match self.pads {
                true => room.top(),
                false => m.round_px(room.bottom() - m.u(SIDE_PADS).min(0.35 * room.height())),
            };
            return Some(Split {
                above: editor.with_max_x(left - m.t()),
                bar,
                page: (!self.pads).then(|| room.with_max_y(row)),
                pads: Some(room.with_min_y(row)),
            });
        }
        // An editor pulled shut faster than the page folds takes the page along: it never stands over its own tabs.
        let most = (editor.height() - m.u(BAR_H)).max(0.0);
        let page_h = (self.height.unwrap_or_else(|| self.wanted(editor, m))).min(most);
        let page_top = m.round_px(editor.bottom() - page_h);
        let bar_top = m.round_px(page_top - m.u(BAR_H)).max(editor.top());
        // On its way shut the page keeps its size and goes down behind the editor's edge.
        let full = page_h.max(m.u(self.size.least));
        let page = match page_h >= full {
            true => editor.with_min_y(page_top),
            false => Rect::from_x_y_ranges(editor.x_range(), page_top..=page_top + full),
        };
        Some(Split {
            above: editor.with_max_y(bar_top),
            bar: Rect::from_x_y_ranges(editor.x_range(), bar_top..=page_top),
            page: (page_h > 0.0).then_some(page),
            pads: None,
        })
    }

    /// The page of the values' bars, while it shows.
    pub(crate) fn values(&self, split: Option<Split>, m: &Metrics) -> Option<Rect> {
        let page = split.filter(|_| self.shown() == Some(Page::Values))?.page?;
        Some(page.with_max_y(page.bottom() - m.u(0.25)))
    }

    /// The plate, the tabs and the row's name at the right.
    /// The free grid has no steps, so no groove page (`groove`).
    pub(crate) fn tabs(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        split: Split,
        groove: bool,
        name: &str,
        ink: Color32,
    ) {
        let m = cx.m;
        let whole = split.bar.union(split.page.unwrap_or(split.bar));
        let housed = housing::state(ui.ctx()).on;
        match housed {
            true => housing::block_at(ui.painter(), cx, whole),
            false => gear::plate(ui.painter(), cx, whole, m.u(0.3)),
        }
        let mut bar = split.bar.shrink2(vec2(m.u(0.2), m.u(0.12)));
        // On its side too: the editor has no rim to pull there, so the close key is the way back.
        if housed {
            bar.max.x = housing::tail(ui, cx, bar, ink) - m.u(0.05);
        }
        let share = if groove { 0.74 } else { 0.6 };
        let keys_w = match self.side {
            true if housed => bar.width() - m.u(0.1),
            true => bar.width() - m.u(SIDE_KEYS),
            false => (bar.width() * share).min(m.u(15.8 * share)),
        };
        let folded = split.page.is_none();
        let pages: Vec<_> = (self.side.then_some((None, "PADS")).into_iter())
            .chain(PAGES.map(|(page, name)| (Some(page), name)))
            .filter(|p| groove || p.0 != Some(Page::Groove))
            .collect();
        let shown = self.shown();
        let key = |&(page, text): &(Option<Page>, &'static str)| {
            let on = page == shown && (self.side || !folded);
            gear::Key::new(text, on.then_some(ink))
        };
        let keys: Vec<_> = pages.iter().map(key).collect();
        let rail = bar.with_max_x(bar.left() + keys_w);
        if let Some(k) = gear::rail(ui, cx, Id::new("drum deck tabs"), rail, &keys).tapped {
            crate::haptics::fine(ui.ctx());
            let page = pages[k].0;
            if self.side {
                self.pads = page.is_none();
            } else {
                self.open = Some(folded || page != shown);
                if folded {
                    self.forced = Some(split.above.height() + split.bar.height());
                }
            }
            self.page = page.unwrap_or(self.page);
        }
        if self.side {
            self.sample = split.page.filter(|_| self.shown() == Some(Page::Sample));
            return;
        }
        let room = Rect::from_x_y_ranges(
            rail.right() + m.u(0.3)..=bar.right() - m.u(0.2),
            bar.y_range(),
        );
        full_name(ui.painter(), cx, room, name, ink);
        self.sample = split.page.filter(|_| self.page == Page::Sample);
    }

    /// The `ROUNDS` page, while it shows.
    pub(crate) fn rounds(&self, ui: &mut Ui, cx: &UiCtx, split: Split, ink: Color32) {
        if let Some(page) = split.page.filter(|_| self.shown() == Some(Page::Rounds)) {
            crate::ui::rounds::page(ui, cx, page, ink);
        }
    }

    /// A tap on the current row's header (`fold` opened, and `was` not open before): with the block, its `SAMPLE` page
    /// shows, unfolded, instead of the drum mixer's strips over the grid.
    pub(crate) fn header_tap(&mut self, was: bool, fold: &mut super::Fold) {
        if self.on && fold.open && !was {
            fold.open = false;
            (self.page, self.open, self.pads) = (Page::Sample, Some(true), false);
        }
    }

    /// A fresh seed for a random tap: a step of a small generator, so that two taps never share one.
    fn fresh_seed(&mut self) -> u64 {
        self.seed = self
            .seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.seed
    }

    /// The groove page in `page`, and the edit a tap, a drag or a release made. `pad` is the selected row, `clip` the clip
    /// it is in, `prop` the property the values page shows (what the dice moves), `swing` the row's own swing (0…1).
    pub(super) fn groove(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        page: Rect,
        (clip, sig, pad, prop): (Option<&Clip>, TimeSig, u8, Prop),
        swing: f32,
        ink: Color32,
    ) -> Option<StepAction> {
        let m = cx.m;
        let has_clip = clip.is_some();
        let span = clip.map_or((16, 0), |c| edit::lane_span(c, pad, sig));
        let (len, offset) = self.pending.unwrap_or(span);
        let area = page.shrink2(vec2(m.u(0.3), m.u(0.15)));
        let h = area.height() / 4.0;
        // A tool a row: its name in the metal, what it is set to, and at the right the keys that do it.
        let row = |r: usize| {
            let top = area.top() + r as f32 * h;
            Rect::from_x_y_ranges(area.x_range(), top..=top + h)
        };
        let at = |f: f32| area.left() + f * area.width();
        let (names, middle, right) = (at(NAMES_W), at((NAMES_W + KEYS_X) / 2.0), at(KEYS_X));
        let cells = |r: usize| {
            let row = row(r);
            [
                row.with_min_x(names).with_max_x(middle),
                row.with_min_x(middle).with_max_x(right - m.u(0.1)),
            ]
        };
        for (r, name) in ["EUCLID", "RANDOM", "LANE", "GROOVE"]
            .into_iter()
            .enumerate()
        {
            let row = row(r);
            if r > 0 {
                gear::joint(ui.painter(), cx, row.x_range(), row.top());
            }
            let ink = gear::engraved(cx, 0.8);
            let room = row.with_max_x(names).with_min_x(row.left() + m.u(0.1));
            gear::label(ui.painter(), cx, room, Align2::LEFT_CENTER, name, 9, ink);
        }
        let mut action = None;
        let fields = [
            (Field::Hit, "HITS", 0, 0),
            (Field::Rot, "ROTATE", 0, 1),
            (Field::Density, "DENSITY", 1, 0),
            (Field::Vary, "VARY", 1, 1),
            (Field::Len, "LENGTH", 2, 0),
            (Field::Offset, "OFFSET", 2, 1),
        ];
        for (field, name, r, c) in fields {
            let at = (field, name, cells(r)[c]);
            let done = self.field(ui, cx, at, (len, offset), has_clip, pad, ink);
            action = done.or(action);
        }
        let keys: [&[(&str, &str)]; 3] = [
            &[("SET", "SET")],
            &[("ROLL", "ROLL"), ("MUT", "MUTATE")],
            &[("<", "<"), (">", ">"), ("CLR", "CLEAR")],
        ];
        for (r, keys) in keys.into_iter().enumerate() {
            if let Some(key) = tool_keys(ui, cx, row(r).with_min_x(right), keys, has_clip) {
                action = Some(self.key(key, pad, len, prop));
            }
        }
        // The row's own swing, heard while it is pulled, over the width of the tools above.
        if self.held.is_none_or(|h| h.0 != Field::Swing) {
            self.swing = (100.0 * swing).round() as u8;
        }
        let seat = row(3).with_min_x(names).with_max_x(area.right());
        let at = (Field::Swing, "SWING", seat);
        let done = self.field(ui, cx, at, (len, offset), has_clip, pad, ink);
        action = done.or(action);
        action
    }

    /// The dice in `row` under the values: how far it moves them, and the key that throws it over the hits of row `pad`
    /// in `prop`, the value shown.
    pub(super) fn dice(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        row: Rect,
        (has_clip, pad, prop): (bool, u8, Prop),
        ink: Color32,
    ) -> Option<StepAction> {
        let row = row.with_max_x(row.right() - cx.m.u(0.3));
        let key = row.with_min_x(row.right() - (0.36 * row.width()).min(cx.m.u(5.0)));
        let slider = row.with_max_x(key.left() - cx.m.u(0.1));
        let amount = (Field::Amount, "AMOUNT", slider);
        self.field(ui, cx, amount, (1, 0), has_clip, pad, ink);
        tool_keys(ui, cx, key, &[("PROP", "DICE")], has_clip).map(|k| self.key(k, pad, 1, prop))
    }

    /// The edit a key's tap makes on row `pad` of `len` steps.
    fn key(&mut self, name: &str, pad: u8, len: usize, prop: Prop) -> StepAction {
        let seed = self.fresh_seed();
        match name {
            "SET" => StepAction::Euclid {
                pad,
                hits: self.euclid.0.min(len),
                rotation: self.euclid.1,
                final_edit: true,
            },
            "ROLL" => {
                // The pattern a held `DEN` shows from now on is this one.
                self.preview_seed = seed;
                self.roll(pad, true)
            }
            "MUT" => StepAction::Mutate {
                pad,
                amount: f32::from(self.random.1) / 100.0,
                seed,
            },
            "PROP" => StepAction::RandomProp {
                pad,
                prop,
                amount: f32::from(self.amount) / 100.0,
                seed,
            },
            "<" => StepAction::Rotate { pad, right: false },
            ">" => StepAction::Rotate { pad, right: true },
            _ => StepAction::Clear { pad },
        }
    }

    fn roll(&self, pad: u8, final_edit: bool) -> StepAction {
        StepAction::Roll {
            pad,
            density: f32::from(self.random.0) / 100.0,
            variation: f32::from(self.random.1) / 100.0,
            seed: self.preview_seed,
            final_edit,
        }
    }

    /// One field: `LEN` and `OFS` go out as an edit when they are let go; `HIT`, `ROT` and `DEN` write the pattern live
    /// while they are held (one undo step, closed at the end); `VAR` and the dice's amount only set how strong a roll, a
    /// mutation or the dice is.
    #[allow(clippy::too_many_arguments)]
    fn field(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        (field, name, rect): (Field, &'static str, Rect),
        (len, offset): (usize, usize),
        has_clip: bool,
        pad: u8,
        ink: Color32,
    ) -> Option<StepAction> {
        let last = len.saturating_sub(1).max(1);
        // The field's lowest and highest value, where it stands, and where `Reset` puts it.
        let (low, high, now, reset) = match field {
            Field::Hit => (0, len.max(1), self.euclid.0.min(len), 4.min(len)),
            Field::Rot => (0, last, self.euclid.1.min(last), 0),
            Field::Density => (0, 100, usize::from(self.random.0), 50),
            Field::Vary => (0, 100, usize::from(self.random.1), 30),
            Field::Len => (1, MAX_LEN, len, 16),
            Field::Offset => (0, last, offset.min(last), 0),
            Field::Amount => (0, 100, usize::from(self.amount), 40),
            Field::Swing => (0, 100, usize::from(self.swing), 0),
        };
        let room = (high - low) as f32;
        let at = |v: usize| (v.saturating_sub(low)) as f32 / room;
        let value_of = |v: f32| low + (v * room).round() as usize;
        let percent = matches!(
            field,
            Field::Density | Field::Vary | Field::Amount | Field::Swing
        );
        let text = |v: f32| match percent {
            true => format!("{} %", value_of(v)),
            false => value_of(v).to_string(),
        };
        let id = Id::new(("drum deck field", name));
        let c = Control {
            gear: true,
            disabled: !has_clip && matches!(field, Field::Len | Field::Offset | Field::Swing),
            label_color: Some(gear::ink(cx, 0.62)),
            ..Control::new(id, rect, name, ink, at(reset))
        };
        // While it is held the slider keeps the finger's own place: a field of a few steps still moves smoothly.
        let place = id.with("place");
        let held = self.held.filter(|h| h.0 == field);
        let kept = held.and_then(|_| ui.data(|d| d.get_temp::<f32>(place)));
        let mut v = kept.unwrap_or_else(|| at(now));
        let response = widgets::h_slider(ui, cx, &c, &mut v, text);
        let mut action = None;
        if response.changed() {
            if held.is_none() {
                self.held = Some((field, false));
                if field == Field::Density {
                    // A fresh pattern for this drag: the density alone moves while it runs.
                    self.preview_seed = self.fresh_seed();
                }
            }
            ui.data_mut(|d| d.insert_temp(place, v));
            let next = value_of(v);
            if next != now {
                crate::haptics::fine(ui.ctx());
                match field {
                    Field::Hit => self.euclid.0 = next,
                    Field::Rot => self.euclid.1 = next,
                    Field::Density => self.random.0 = next as u8,
                    Field::Vary => self.random.1 = next as u8,
                    Field::Len => self.pending = Some((next, offset.min(next - 1))),
                    Field::Offset => self.pending = Some((len, next.min(len - 1))),
                    Field::Amount => self.amount = next as u8,
                    Field::Swing => self.swing = next as u8,
                }
                action = self.live(field, pad, len, false).filter(|_| has_clip);
                if action.is_some() {
                    self.held = Some((field, true));
                }
            }
        }
        // Let go (or changed by a key, with no finger on it).
        if let Some((_, wrote)) = self.held.filter(|h| h.0 == field)
            && !response.is_pointer_button_down_on()
            && !response.dragged()
        {
            self.held = None;
            ui.data_mut(|d| d.remove::<f32>(place));
            if let Some((len, offset)) = self.pending.take() {
                action = Some(StepAction::SetCycle { pad, len, offset });
            } else if wrote {
                action = self.live(field, pad, len, true);
            }
        }
        action
    }

    /// The pattern a held field writes.
    fn live(&self, field: Field, pad: u8, len: usize, final_edit: bool) -> Option<StepAction> {
        match field {
            Field::Hit | Field::Rot => Some(StepAction::Euclid {
                pad,
                hits: self.euclid.0.min(len),
                rotation: self.euclid.1,
                final_edit,
            }),
            Field::Density => Some(self.roll(pad, final_edit)),
            Field::Swing => Some(StepAction::PadSwing {
                pad,
                share: f32::from(self.swing) / 100.0,
                final_edit,
            }),
            _ => None,
        }
    }
}

/// Caps of metal side by side in one trough at `room`, each a (key, word): the key of the one tapped. Dim and dead unless
/// `live`.
fn tool_keys(
    ui: &mut Ui,
    cx: &UiCtx,
    room: Rect,
    keys: &[(&'static str, &str)],
    live: bool,
) -> Option<&'static str> {
    let m = cx.m;
    let high = m.u(TOOL_H).min(room.height() - m.u(0.1));
    let trough = Rect::from_center_size(room.center(), vec2(room.width(), high));
    gear::glass(ui.painter(), cx, trough, m.u(0.22));
    let (seat, gap) = (trough.shrink(m.u(0.08)), m.u(0.06));
    let n = keys.len() as f32;
    let w = (seat.width() - gap * (n - 1.0)) / n;
    let mut tapped = None;
    for (k, &(key, word)) in keys.iter().enumerate() {
        let at = pos2(seat.left() + k as f32 * (w + gap), seat.top());
        let cap = Rect::from_min_size(at, vec2(w, seat.height()));
        let sense = if live { Sense::click() } else { Sense::hover() };
        let response = crate::ui::focus::interact(ui, cap, Id::new(("drum deck key", key)), sense);
        response.widget_info(|| {
            eframe::egui::WidgetInfo::labeled(eframe::egui::WidgetType::Button, live, word)
        });
        crate::haptics::pressed(ui.ctx(), &response, crate::haptics::Kind::Key);
        let down = response.is_pointer_button_down_on();
        let mut painter = ui.painter().clone();
        gear::seated(&painter, cx, cap, down);
        if !live {
            painter.multiply_opacity(0.35);
        }
        let ink = match key {
            "CLR" => crate::ui::sheet::DANGER,
            _ => gear::engraved(cx, 0.92),
        };
        let icon = match key {
            "<" => Some(IconId::ChevronLeft),
            ">" => Some(IconId::ChevronRight),
            _ => None,
        };
        match icon {
            Some(icon) => draw_icon(&painter, cap, icon, ink, 0.8, m),
            None => gear::label(&painter, cx, cap, Align2::CENTER_CENTER, word, 9, ink),
        }
        if response.clicked() {
            tapped = Some(key);
        }
    }
    tapped
}

/// The values page's list at the left of `strip` (the first `n` of the drum editor's properties, `item` the shown one, under
/// `id`) and its window under the columns of `l`: returns the bars' room and the line for their values.
pub(crate) fn values_frame(
    ui: &mut Ui,
    cx: &UiCtx,
    (id, strip): (Id, Rect),
    l: &super::Layout,
    n: usize,
    ink: Color32,
    item: &mut usize,
) -> (Rect, Rect) {
    const NAMES: [&str; 5] = ["VEL", "PAN", "PITCH", "REPEAT", "CHANCE"];
    let m = cx.m;
    let rail = strip
        .with_max_x(strip.left() + l.header_w)
        .shrink(m.u(0.12));
    let names = ItemList {
        gear: true,
        ..ItemList::new(id, rail, &NAMES[..n], Bar::Left, ink)
    };
    item_list_index(ui, cx, &names, item);
    let window = strip
        .shrink2(vec2(0.0, m.u(0.12)))
        .with_min_x(l.grid_left());
    gear::glass(ui.painter(), cx, window, m.u(0.24));
    let numbers = window.with_min_y(window.bottom() - m.u(0.85));
    let values = Rect::from_x_y_ranges(window.x_range(), window.top() + m.u(0.3)..=numbers.top());
    (values, numbers)
}

/// One hit's bar between `x` in the values window, and its value in the line under it.
pub(crate) fn value(
    ui: &Ui,
    cx: &UiCtx,
    prop: Prop,
    v: u16,
    x: Rangef,
    (values, numbers): (Rect, Rect),
    ink: Color32,
) {
    let slim = (x.span() * 0.1).min(cx.m.u(0.12));
    let bar = Rangef::new(x.min + slim, x.max - slim);
    graph_lane::gear_bar(&ui.painter_at(values), cx, prop, v, bar, values, ink);
    let center = Align2::CENTER_CENTER;
    let room = Rect::from_x_y_ranges(x, numbers.y_range());
    let text = prop.text(v);
    let strong = gear::ink(cx, 0.9);
    gear::label(&ui.painter_at(numbers), cx, room, center, &text, 8, strong);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metrics::DEFAULT_UI_SCALE;

    /// The block takes its room from the bottom, never more than its share, and folds to its tabs; without the host there
    /// is none.
    #[test]
    fn the_block_takes_its_room_from_the_bottom_and_folds_to_its_tabs() {
        let m = Metrics::from_pixels_per_point(1.0, DEFAULT_UI_SCALE);
        let editor = |h: f32| Rect::from_min_size(pos2(0.0, 30.0), vec2(m.u(17.0), m.u(h)));
        let mut deck = Deck::default();
        assert_eq!(deck.split(editor(24.0), &m), None);
        deck.on = true;
        let split = deck.split(editor(24.0), &m).unwrap();
        let page = split.page.unwrap();
        assert_eq!(page.bottom(), editor(24.0).bottom());
        assert_eq!(
            (split.above.bottom(), split.bar.bottom()),
            (split.bar.top(), page.top())
        );
        assert!((page.height() - m.u(PAGE_H)).abs() <= 1.0);
        // A low window starts folded; unfolded by hand it still leaves the rows the larger part.
        assert_eq!(deck.split(editor(12.0), &m).unwrap().page, None);
        deck.open = Some(true);
        let low = deck.split(editor(12.0), &m).unwrap();
        assert!(low.page.unwrap().height() <= 0.47 * editor(12.0).height());
        deck.open = Some(false);
        assert_eq!(deck.split(editor(24.0), &m).unwrap().page, None);
    }
}
