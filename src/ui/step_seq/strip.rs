//! The SEQ strip under the step grid (owner's design, day 6): one row of four categories — `LANE` (`LEN`, `OFS`),
//! `EUCLID` (`HIT`, `ROT`, `SET`), `RANDOM` (`DEN`, `VAR`, `ROLL`, `MUT`) and `SHIFT` (`<`, `>`, `CLR`) — that work on the
//! selected row. A category is a small dark chip; a tap slides its container open to the right of its chip, the chips after
//! it are pushed aside, and several can be open at once. A field is the Wavetable Osc's `OCT`/`FIN` box: dark, its
//! 3-letter name in grey, its value in the channel colour, changed by dragging up and down. Two tabs at the bottom left of
//! the editor (the graph lane's, and `SEQ`) raise the strip: a tap, no free drag. The strip takes its room from the editor
//! like the graph lane does ([`GraphLane::reserve`]); the graph lane sits above it.

use eframe::egui::{
    Align2, Color32, CornerRadius, FontId, Id, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, pos2,
    vec2,
};

use super::{StepAction, edit};
use crate::metrics::Metrics;
use crate::song::{Clip, TimeSig};
use crate::ui::graph_lane::Prop;
use crate::ui::popup::{self, PopupItem};
use crate::ui::{UiCtx, anim};

/// The strip's height in U.
pub(crate) const STRIP_H: f32 = 2.6;
/// The tab's size, as the graph lane's tab.
const TAB_W: f32 = 1.7;
const TAB_H: f32 = 1.25;
const TAB_R: f32 = 0.4;
/// The animation's keep factor a frame (as the graph lane's tap).
const KEEP: f32 = 0.5;
const SNAP: f32 = 0.004;
/// The longest a pad's own length goes (the brief's 64).
pub(crate) const MAX_LEN: usize = 64;

// The design's colours: the editor's dark, the field box (the Wavetable Osc's), the category chip (a touch lighter), and the
// grey of a field's name.
const FIELD: Color32 = Color32::from_rgb(33, 34, 38);
const CHIP: Color32 = Color32::from_rgb(37, 38, 43);
const GREY: Color32 = Color32::from_rgb(128, 129, 134);

/// The categories: caption, its fields (3 letters) and its buttons.
const GROUPS: [(&str, &[&str], &[&str]); 6] = [
    ("LANE", &["LEN", "OFS"], &[]),
    ("EUCLID", &["HIT", "ROT"], &["SET"]),
    // The pattern's dice: they set and flip steps.
    ("RANDOM", &["DEN", "VAR"], &["ROLL", "MUT"]),
    // The values' dice: they only move the shown property of the row's hits, and set no step.
    ("DICE", &["AMT"], &["PROP"]),
    // The row's own swing (it moves the row's hits on odd steps) and the groove presets.
    ("GROOVE", &["SWG"], &["GRV"]),
    ("SHIFT", &[], &["<", ">", "CLR"]),
];

/// The groove presets: a name and the swing (%) it sets on a row, in the units of the `SWG` field (the share of a 32nd
/// the odd steps are late by, so that 69 is the triplet feel and the MPC's 54, 58 and 62 % sit below it).
const GROOVES: [(&str, u8); 6] = [
    ("Straight", 0),
    ("MPC 54", 19),
    ("MPC 58", 31),
    ("MPC 62", 50),
    ("Triplet", 69),
    ("Heavy", 81),
];

/// How many digits a field's largest value has, which fixes the field's width (so that nothing moves while it is dragged).
fn digits(field: &str) -> f32 {
    match field {
        "DEN" | "VAR" | "AMT" => 3.0,
        _ => 2.0,
    }
}

/// A drag on a field: which, where it started, the value it started from.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Drag {
    field: usize,
    from: i32,
    /// Which way the drag goes once it has left the calm zone: `Some(true)` up and down (it sets the value), `Some(false)`
    /// sideways (it scrolls the strip and leaves the value alone).
    vertical: Option<bool>,
}

/// The strip's state in one editor. Nothing of it is saved with the song but the lane lengths it sets.
#[derive(Clone, Debug, PartialEq)]
pub struct SeqStrip {
    /// Raised (or rising).
    pub open: bool,
    /// How far it is raised, 0…1.
    shown: f32,
    /// Which categories are open, and how far (0…1) each has slid out.
    pub cats: [bool; 6],
    slid: [f32; 6],
    /// `HIT`, `ROT`, `DEN` (%), `VAR` (%): not part of the song.
    euclid: (usize, usize),
    random: (u8, u8),
    /// `AMT` (%): how far the dice moves a property's values.
    amount: u8,
    /// `SWG` (%): the row's swing, kept while its drag runs (else the field shows what the row's hits have).
    swing: u8,
    /// The `GRV` preset list, open at this point.
    groove_menu: Option<Pos2>,
    /// A `LEN` or `OFS` drag's value while it runs, the edit goes out on release: (len, offset).
    pending: Option<(usize, usize)>,
    drag: Option<Drag>,
    seed: u64,
    /// The seed of the pattern a `DEN` drag previews: it stays while the drag runs, so that only the density moves.
    preview_seed: u64,
    /// How far the strip is scrolled sideways, in pixels, and how wide its content is (as of the last frame).
    scroll: f32,
    content_w: f32,
    /// The category opened last, which scrolls into full view (`None` once the strip is scrolled by hand), and the
    /// scroll it is heading for.
    focus: Option<usize>,
    goal: f32,
    /// The `SEQ` tab's own sideways shift from its place beside the graph lane's tab, in U (a drag moves it).
    pub tab_shift: f32,
    /// A field drag has written a preview into the pattern, so its end closes the undo step.
    previewed: bool,
}

impl Default for SeqStrip {
    fn default() -> Self {
        Self {
            open: false,
            shown: 0.0,
            cats: [false; 6],
            slid: [0.0; 6],
            euclid: (4, 0),
            random: (50, 30),
            amount: 40,
            swing: 0,
            groove_menu: None,
            pending: None,
            drag: None,
            seed: 0x9E37_79B9_7F4A_7C15,
            preview_seed: 1,
            scroll: 0.0,
            content_w: 0.0,
            focus: None,
            goal: 0.0,
            tab_shift: 0.0,
            previewed: false,
        }
    }
}

impl SeqStrip {
    /// The room the strip takes now, in U.
    pub fn reserve(&self) -> f32 {
        self.shown * STRIP_H
    }

    /// Steps the raise and the slide animations one frame (landing at once with animations off).
    pub fn step(&mut self, ctx: &eframe::egui::Context) {
        let mut moving = false;
        let mut approach = |now: &mut f32, target: f32| {
            if *now == target {
                return;
            }
            let next = *now + (target - *now) * anim::step(ctx, KEEP);
            *now = if !anim::enabled(ctx) || (target - next).abs() < SNAP {
                target
            } else {
                moving = true;
                next
            };
        };
        approach(&mut self.shown, if self.open { 1.0 } else { 0.0 });
        for (slid, open) in self.slid.iter_mut().zip(self.cats) {
            approach(slid, if open { 1.0 } else { 0.0 });
        }
        if moving {
            ctx.request_repaint();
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

    /// The `SEQ` tab, beside the graph lane's tab (its centre `graph_x`), over the strip's top: the same tab, `SEQ` in the
    /// channel colour `ink`. A tap raises or lowers the strip.
    pub fn tab(&mut self, ui: &mut Ui, cx: &UiCtx, area: Rect, _graph_x: f32, ink: Color32) {
        let m = cx.m;
        let px = 1.0 / m.ppp();
        let half = m.u(TAB_W) / 2.0;
        // Beside the graph lane's tab, plus a shift of its own that a sideways drag gives it: the two tabs move apart.
        let lo = area.left() + half + px;
        let hi = (area.right() - half - px).max(lo);
        // By default at the editor's right edge, as far in as the graph lane's tab is from the left one, so that the two
        // sit symmetric; the shift moves it from there.
        let anchor = area.right() - m.u(super::GRAPH_KNOB_X);
        let x = (anchor + m.u(self.tab_shift)).clamp(lo, hi);
        let bottom = area.bottom() - m.u(self.reserve()) + 2.0 * px;
        let tab = Rect::from_x_y_ranges(
            m.round_px(x - half)..=m.round_px(x + half),
            m.round_px(bottom - m.u(TAB_H))..=bottom,
        );
        let response = ui.interact(
            tab.intersect(area),
            Id::new("seq strip tab"),
            Sense::click_and_drag(),
        );
        crate::ui::tooltip::tip(ui, tab, "Sequencer tools", None);
        if response.clicked() {
            self.open = !self.open;
            crate::haptics::strong(ui.ctx());
        }
        if response.dragged() {
            // Only along the editor: the tab moves, the strip stays.
            let moved = (x + response.drag_delta().x).clamp(lo, hi);
            self.tab_shift = (moved - anchor) / m.u(1.0);
        }
        let colors = &cx.theme.colors;
        let painter = ui.painter_at(area);
        let r = m.u(TAB_R).round().clamp(0.0, 255.0) as u8;
        let round = |r: u8| CornerRadius {
            nw: r,
            ne: r,
            sw: 0,
            se: 0,
        };
        let s = 2.0 * px;
        let shadow = Rect::from_min_max(tab.min - vec2(s, s), pos2(tab.right() + s, tab.bottom()));
        painter.rect_filled(shadow, round(r + 2), Color32::from_black_alpha(102));
        let gain = if response.hovered() { 1.25 } else { 1.0 };
        let c = colors.background;
        let fill = crate::theme::Rgba {
            r: c.r * gain,
            g: c.g * gain,
            b: c.b * gain,
            ..c
        };
        painter.rect_filled(tab, round(r), fill.to_color32());
        let rim = colors.text.to_color32().gamma_multiply(0.28);
        painter.rect_stroke(tab, round(r), Stroke::new(px, rim), StrokeKind::Inside);
        painter.text(
            tab.center(),
            Align2::CENTER_CENTER,
            "SEQ",
            FontId::proportional(m.u(0.5)),
            ink,
        );
    }

    /// Draws the strip in `rect` (its full height while it is up, a slice while it rises) and returns the edit a tap, a
    /// drag or a release made. `pad` is the selected row, `clip` the clip it is in, `prop` the property the graph lane
    /// shows (what the dice button randomizes), `ink` the channel colour.
    pub fn show(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        rect: Rect,
        (clip, sig, pad, prop): (Option<&Clip>, TimeSig, u8, Prop),
        ink: Color32,
    ) -> Option<StepAction> {
        if self.shown <= 0.0 {
            return None;
        }
        let m = cx.m;
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 0.0, cx.theme.colors.background.to_color32());
        // The strip's own height is fixed and it rises into view: its content is laid out for the full height.
        let full = Rect::from_min_size(
            pos2(rect.left(), rect.bottom() - m.u(STRIP_H)),
            vec2(rect.width(), m.u(STRIP_H)),
        );
        let (len, offset) = clip.map_or((16, 0), |c| edit::lane_span(c, pad, sig));
        let (len, offset) = self.pending.unwrap_or((len, offset));
        // The swing the row's hits have, unless its field is being dragged.
        let swing = if self.drag.is_some_and(|d| d.field == 7) {
            self.swing
        } else {
            clip.and_then(|c| edit::row_swing_of(c, pad, sig))
                .map_or(0, |a| (a * 100.0).round() as u8)
        };
        let u = m.u(1.0);
        // The strip scrolls sideways when its content is wider than the screen: a drag on it (the chips and fields take
        // their own touches, which are registered after this and so win) or the wheel.
        let max_scroll = (self.content_w - rect.width() + u).max(0.0);
        let max_scroll = max_scroll.max(self.goal);
        self.scroll = self.scroll.clamp(0.0, max_scroll);
        let bed = ui.interact(rect, Id::new("seq strip bed"), Sense::drag());
        if bed.dragged() {
            self.focus = None;
            self.scroll = (self.scroll - bed.drag_delta().x).clamp(0.0, max_scroll);
        }
        if bed.hovered() {
            // Only the sideways wheel: up and down is for the fields' values.
            let wheel = ui.input(|i| i.smooth_scroll_delta);
            if wheel.x != 0.0 {
                self.focus = None;
            }
            self.scroll = (self.scroll - wheel.x).clamp(0.0, max_scroll);
        }
        let mut action = None;
        let (cy, ch) = (full.top() + 0.3 * u, full.height() - 0.6 * u);
        let origin = full.left() + 0.5 * u - self.scroll;
        let mut x = origin;
        let mut field_ix = 0;
        // Where each category starts in the content and how wide it is when open.
        let mut spans = [(0.0_f32, 0.0_f32); GROUPS.len()];
        let dice = match prop {
            Prop::Velocity => "VEL",
            Prop::Pan => "PAN",
            Prop::Pitch => "PIT",
            Prop::Repeat => "REP",
            Prop::Chance => "CHA",
        };
        for (g, &(caption, fields, buttons)) in GROUPS.iter().enumerate() {
            let t = self.slid[g];
            // The animation's own curve on top of the approach: everything of a chip follows it continuously, so that
            // nothing jumps when a category starts to open or has just closed.
            let te = t * t * (3.0 - 2.0 * t);
            let open = self.cats[g];
            let lerp = |a: f32, b: f32| a + (b - a) * te;
            let chars = caption.len() as f32;
            let cap_w = lerp(0.42 * chars + 0.7, 0.46 * chars + 0.8) * u;
            let cap_font = u * lerp(0.5, 0.6);
            // A field is its name over its value, as wide as its largest value needs.
            let fw = |n: &str| (0.62 * digits(n) + 1.0) * u;
            let label = |b: &str| {
                if b == "PROP" {
                    dice.to_string()
                } else {
                    b.to_string()
                }
            };
            let bw = |b: &str| {
                let lead = if b == "PROP" { 1.1 } else { 0.0 };
                (0.46 * label(b).chars().count() as f32 + 0.9 + lead) * u
            };
            let value = |f: usize| -> i32 {
                match f {
                    0 => len as i32,
                    1 => offset as i32,
                    2 => self.euclid.0 as i32,
                    3 => self.euclid.1 as i32,
                    4 => i32::from(self.random.0),
                    5 => i32::from(self.random.1),
                    6 => i32::from(self.amount),
                    _ => i32::from(swing),
                }
            };
            let texts: Vec<String> = (0..fields.len())
                .map(|i| value(field_ix + i).to_string())
                .collect();
            let inner: f32 = fields.iter().map(|n| fw(n) + 0.14 * u).sum::<f32>()
                + buttons.iter().map(|b| bw(b) + 0.14 * u).sum::<f32>();
            let w = cap_w + (inner + 0.12 * u) * te;
            spans[g] = (x - origin, 0.46 * chars * u + 0.8 * u + inner + 0.12 * u);
            // A closed chip is smaller than an open container, and the height grows with it.
            let h = ch * lerp(0.74, 1.0);
            let c = Rect::from_center_size(pos2(x + w * 0.5, cy + ch * 0.5), vec2(w, h));
            painter.rect_filled(c, u * lerp(0.45, 0.6), CHIP);
            let cap = Rect::from_min_size(c.min, vec2(cap_w, c.height()));
            let id = Id::new(("seq strip chip", g));
            if ui
                .interact(cap.intersect(rect), id, Sense::click())
                .clicked()
            {
                self.cats[g] = !self.cats[g];
                self.focus = self.cats[g].then_some(g);
                crate::haptics::strong(ui.ctx());
            }
            painter.text(
                cap.center(),
                Align2::CENTER_CENTER,
                caption,
                FontId::proportional(cap_font),
                if open { ink } else { Color32::from_gray(190) },
            );
            if t > 0.0 {
                // The fields slide out from behind the caption: they are clipped to the container.
                let inside = painter.with_clip_rect(c.intersect(rect));
                let slide = -(inner * (1.0 - te));
                let (fy, fh) = (c.top() + 0.2 * u, c.height() - 0.4 * u);
                let mut fx = x + cap_w + slide;
                for (i, n) in fields.iter().enumerate() {
                    let f = field_ix + i;
                    let r = Rect::from_min_size(pos2(fx, fy), vec2(fw(n), fh));
                    inside.rect_filled(r, 0.45 * u, FIELD);
                    inside.text(
                        pos2(r.center().x, r.top() + 0.42 * u),
                        Align2::CENTER_CENTER,
                        *n,
                        FontId::proportional(u * 0.5),
                        GREY,
                    );
                    inside.text(
                        pos2(r.center().x, r.bottom() - 0.58 * u),
                        Align2::CENTER_CENTER,
                        texts[i].clone(),
                        FontId::proportional(u * 0.8),
                        ink,
                    );
                    if t >= 1.0 {
                        let at = r.intersect(c).intersect(rect);
                        if let Some(a) =
                            self.field_input(ui, m, at, f, (len, offset), clip.is_some(), pad)
                        {
                            action = Some(a);
                        }
                    }
                    fx += fw(n) + 0.14 * u;
                }
                for b in buttons {
                    let r = Rect::from_min_size(pos2(fx, fy), vec2(bw(b), fh));
                    let lit = *b == "SET" || *b == "ROLL";
                    inside.rect_filled(r, 0.45 * u, if lit { ink } else { FIELD });
                    let face = if lit {
                        Color32::from_rgb(20, 20, 24)
                    } else {
                        Color32::from_gray(205)
                    };
                    if *b == "PROP" {
                        // A die, then the property it moves.
                        let die = Rect::from_center_size(
                            pos2(r.left() + 0.85 * u, r.center().y),
                            vec2(0.9 * u, 0.9 * u),
                        );
                        paint_die(&inside, die, ink);
                        inside.text(
                            pos2((r.left() + 1.45 * u + r.right()) / 2.0, r.center().y),
                            Align2::CENTER_CENTER,
                            label(b),
                            FontId::proportional(u * 0.62),
                            face,
                        );
                    } else {
                        inside.text(
                            r.center(),
                            Align2::CENTER_CENTER,
                            label(b),
                            FontId::proportional(u * 0.7),
                            face,
                        );
                    }
                    if t >= 1.0 && clip.is_some() {
                        let id = Id::new(("seq strip button", *b));
                        let at = r.intersect(c).intersect(rect);
                        if ui.interact(at, id, Sense::click()).clicked() {
                            crate::haptics::fine(ui.ctx());
                            if *b == "GRV" {
                                self.groove_menu = Some(at.left_top() - vec2(0.0, 0.2 * u));
                            } else {
                                action = Some(self.button(b, pad, len, prop));
                            }
                        }
                    }
                    fx += bw(b) + 0.14 * u;
                }
            }
            x += w + 0.2 * u;
            field_ix += fields.len();
        }
        if let Some(at) = self.groove_menu
            && let Some(a) = self.groove_popup(ui, cx, at, pad)
        {
            action = Some(a);
        }
        self.content_w = x - origin + 0.5 * u;
        // The category opened last slides into full view, smoothly: the strip heads for the scroll that shows all of it.
        match self.focus.filter(|&g| self.cats[g]) {
            Some(g) => {
                let (start, width) = spans[g];
                let view = rect.width() - u;
                let mut goal = self.scroll;
                if start + width - goal > view {
                    goal = start + width - view;
                }
                if start - goal < 0.0 {
                    goal = start;
                }
                self.goal = goal.max(0.0);
                if (self.goal - self.scroll).abs() > 0.5 {
                    self.scroll += (self.goal - self.scroll) * 0.2;
                    ui.ctx().request_repaint();
                }
            }
            None => self.goal = 0.0,
        }
        action
    }

    /// The edit a button tap makes on row `pad` of `len` steps.
    /// The `GRV` preset list at `at`: the presets for the selected row in the first column, for every row in the second.
    fn groove_popup(&mut self, ui: &mut Ui, cx: &UiCtx, at: Pos2, pad: u8) -> Option<StepAction> {
        let mut items = vec![
            PopupItem::header(0, 0, "ROW"),
            PopupItem::header(1, 0, "ALL ROWS"),
        ];
        for (i, (name, percent)) in GROOVES.iter().enumerate() {
            items.push(PopupItem::new(
                u32::from(*percent),
                0,
                i + 1,
                format!("{name}  {percent}%"),
            ));
            items.push(PopupItem::new(
                1000 + u32::from(*percent),
                1,
                i + 1,
                format!("{name}  {percent}%"),
            ));
        }
        let ctx = ui.ctx().clone();
        let result = popup::show(
            &ctx,
            Id::new("seq groove menu"),
            at,
            ctx.content_rect(),
            &items,
            cx,
        );
        if result.close {
            self.groove_menu = None;
        }
        result.selected.map(|picked| StepAction::RowSwing {
            pad,
            all: picked >= 1000,
            percent: (picked % 1000) as u8,
            final_edit: true,
        })
    }

    fn button(&mut self, name: &str, pad: u8, len: usize, prop: Prop) -> StepAction {
        let seed = self.fresh_seed();
        match name {
            "SET" => StepAction::Euclid {
                pad,
                hits: self.euclid.0.min(len),
                rotation: self.euclid.1,
                final_edit: true,
            },
            "ROLL" => {
                // The pattern a `DEN` drag previews from now on is this one.
                self.preview_seed = seed;
                StepAction::Roll {
                    pad,
                    density: f32::from(self.random.0) / 100.0,
                    variation: f32::from(self.random.1) / 100.0,
                    seed,
                    final_edit: true,
                }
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

    /// A drag up and down on field `f`: up raises the value. `LEN` and `OFS` go out as an edit on release; `HIT`, `ROT`
    /// and `DEN` write the pattern live while the drag runs (the preview: one undo step when it ends); `VAR` is the
    /// strip's own, it only sets how strong a roll, a mutation or the dice is.
    #[allow(clippy::too_many_arguments)]
    fn field_input(
        &mut self,
        ui: &mut Ui,
        m: &Metrics,
        r: Rect,
        f: usize,
        (len, offset): (usize, usize),
        has_clip: bool,
        pad: u8,
    ) -> Option<StepAction> {
        let response = ui.interact(r, Id::new(("seq strip field", f)), Sense::drag());
        let current = |s: &Self| match f {
            0 => len as i32,
            1 => offset as i32,
            2 => s.euclid.0 as i32,
            3 => s.euclid.1 as i32,
            4 => i32::from(s.random.0),
            5 => i32::from(s.random.1),
            6 => i32::from(s.amount),
            _ => i32::from(s.swing),
        };
        if response.drag_started() {
            self.drag = Some(Drag {
                field: f,
                from: current(self),
                vertical: None,
            });
            if f == 4 {
                // A fresh pattern for this drag, the density alone moves while it runs.
                self.preview_seed = self.fresh_seed();
            }
        }
        // The pattern the live fields write.
        let live = |s: &Self, final_edit: bool| match f {
            2 | 3 => Some(StepAction::Euclid {
                pad,
                hits: s.euclid.0.min(len),
                rotation: s.euclid.1,
                final_edit,
            }),
            4 => Some(StepAction::Roll {
                pad,
                density: f32::from(s.random.0) / 100.0,
                variation: f32::from(s.random.1) / 100.0,
                seed: s.preview_seed,
                final_edit,
            }),
            7 => Some(StepAction::RowSwing {
                pad,
                all: false,
                percent: s.swing,
                final_edit,
            }),
            _ => None,
        };
        let mut action = None;
        // Which way the drag goes decides what it does: up and down sets the value, sideways scrolls the strip and leaves
        // every value alone (a swipe along the strip must not turn the fields it starts on).
        if response.dragged()
            && let Some(drag) = self.drag.as_mut().filter(|d| d.field == f)
            && drag.vertical.is_none()
        {
            let total = response.total_drag_delta().unwrap_or_default();
            if total.length() >= 0.35 * m.u(1.0) {
                drag.vertical = Some(total.y.abs() > total.x.abs());
            }
        }
        if response.dragged()
            && let Some(drag) = self
                .drag
                .filter(|d| d.field == f && d.vertical == Some(false))
        {
            self.focus = None;
            self.scroll -= response.drag_delta().x;
            let _ = drag;
        }
        if response.dragged()
            && let Some(drag) = self
                .drag
                .filter(|d| d.field == f && d.vertical == Some(true))
        {
            let total = response.total_drag_delta().unwrap_or_default().y;
            // A percentage goes by smaller steps than a step count.
            let per = if f >= 4 { 0.16 } else { 0.45 } * m.u(1.0);
            let value = drag.from - (total / per).round() as i32;
            let before = current(self);
            let cap = |max: usize| value.clamp(0, max as i32) as usize;
            match f {
                0 if has_clip => {
                    let l = value.clamp(1, MAX_LEN as i32) as usize;
                    self.pending = Some((l, offset.min(l - 1)));
                }
                1 if has_clip => self.pending = Some((len, cap(len - 1))),
                2 => self.euclid.0 = cap(MAX_LEN),
                3 => self.euclid.1 = cap(MAX_LEN - 1),
                4 => self.random.0 = cap(100) as u8,
                5 => self.random.1 = cap(100) as u8,
                6 => self.amount = cap(100) as u8,
                7 => self.swing = cap(94) as u8,
                _ => {}
            }
            let after = match f {
                0 => self.pending.map_or(before, |p| p.0 as i32),
                1 => self.pending.map_or(before, |p| p.1 as i32),
                _ => current(self),
            };
            if after != before {
                crate::haptics::fine(ui.ctx());
                if has_clip {
                    action = live(self, false);
                    self.previewed |= action.is_some();
                }
            }
        }
        if response.drag_stopped() {
            self.drag = None;
            if let Some((len, offset)) = self.pending.take() {
                action = Some(StepAction::SetCycle { pad, len, offset });
            } else if has_clip && std::mem::take(&mut self.previewed) {
                // The preview's last edit closes its undo step.
                action = live(self, true);
            }
        }
        action
    }
}

/// A die in `r`: a rounded square with its five pips, in `ink`.
fn paint_die(painter: &eframe::egui::Painter, r: Rect, ink: Color32) {
    painter.rect_stroke(
        r,
        r.width() * 0.22,
        Stroke::new((r.width() * 0.12).max(1.0), ink),
        StrokeKind::Inside,
    );
    let pip = r.width() * 0.09;
    let d = r.width() * 0.26;
    for (dx, dy) in [(-d, -d), (d, -d), (0.0, 0.0), (-d, d), (d, d)] {
        painter.circle_filled(r.center() + vec2(dx, dy), pip.max(0.6), ink);
    }
}
