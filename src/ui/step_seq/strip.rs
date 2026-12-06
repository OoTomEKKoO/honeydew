//! The SEQ strip under the step grid (owner's design, day 6): one row of four categories — `LANE` (`LEN`, `OFS`),
//! `EUCLID` (`HIT`, `ROT`, `SET`), `RANDOM` (`DEN`, `VAR`, `ROLL`, `MUT`) and `SHIFT` (`<`, `>`, `CLR`) — that work on the
//! selected row. A category is a small dark chip; a tap slides its container open to the right of its chip, the chips after
//! it are pushed aside, and several can be open at once. A field is the Wavetable Osc's `OCT`/`FIN` box: dark, its
//! 3-letter name in grey, its value in the channel colour, changed by dragging up and down. Two tabs at the bottom left of
//! the editor (the graph lane's, and `SEQ`) raise the strip: a tap, no free drag. The strip takes its room from the editor
//! like the graph lane does ([`GraphLane::reserve`]); the graph lane sits above it.

use eframe::egui::{
    Align2, Color32, CornerRadius, FontId, Id, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2,
};

use super::{StepAction, edit};
use crate::metrics::Metrics;
use crate::song::{Clip, TimeSig};
use crate::ui::{UiCtx, anim};

/// The strip's height in U.
pub(crate) const STRIP_H: f32 = 1.9;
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
const GROUPS: [(&str, &[&str], &[&str]); 4] = [
    ("LANE", &["LEN", "OFS"], &[]),
    ("EUCLID", &["HIT", "ROT"], &["SET"]),
    ("RANDOM", &["DEN", "VAR"], &["ROLL", "MUT"]),
    ("SHIFT", &[], &["<", ">", "CLR"]),
];

/// A drag on a field: which, where it started, the value it started from.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Drag {
    field: usize,
    from: i32,
}

/// The strip's state in one editor. Nothing of it is saved with the song but the lane lengths it sets.
#[derive(Clone, Debug, PartialEq)]
pub struct SeqStrip {
    /// Raised (or rising).
    pub open: bool,
    /// How far it is raised, 0…1.
    shown: f32,
    /// Which categories are open, and how far (0…1) each has slid out.
    pub cats: [bool; 4],
    slid: [f32; 4],
    /// `HIT`, `ROT`, `DEN` (%), `VAR` (%): not part of the song.
    euclid: (usize, usize),
    random: (u8, u8),
    /// A `LEN` or `OFS` drag's value while it runs, the edit goes out on release: (len, offset).
    pending: Option<(usize, usize)>,
    drag: Option<Drag>,
    seed: u64,
}

impl Default for SeqStrip {
    fn default() -> Self {
        Self {
            open: false,
            shown: 0.0,
            cats: [false; 4],
            slid: [0.0; 4],
            euclid: (4, 0),
            random: (50, 30),
            pending: None,
            drag: None,
            seed: 0x9E37_79B9_7F4A_7C15,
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
    pub fn tab(&mut self, ui: &mut Ui, cx: &UiCtx, area: Rect, graph_x: f32, ink: Color32) {
        let m = cx.m;
        let px = 1.0 / m.ppp();
        let half = m.u(TAB_W) / 2.0;
        let x = graph_x + m.u(TAB_W + 0.3);
        let bottom = area.bottom() - m.u(self.reserve()) + 2.0 * px;
        let tab = Rect::from_x_y_ranges(
            m.round_px(x - half)..=m.round_px(x + half),
            m.round_px(bottom - m.u(TAB_H))..=bottom,
        );
        let response = ui.interact(
            tab.intersect(area),
            Id::new("seq strip tab"),
            Sense::click(),
        );
        crate::ui::tooltip::tip(ui, tab, "Sequencer tools", None);
        if response.clicked() {
            self.open = !self.open;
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

    /// Draws the strip in `rect` (its full height while it is up, a slice while it rises) and returns the edit a tap or
    /// a release made. `pad` is the selected row, `clip` the clip it is in, `ink` the channel colour.
    pub fn show(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        rect: Rect,
        (clip, sig, pad): (Option<&Clip>, TimeSig, u8),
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
        let mut action = None;
        let u = m.u(1.0);
        let (cy, ch) = (full.top() + 0.3 * u, full.height() - 0.6 * u);
        let mut x = full.left() + 0.5 * u;
        let (mut field_ix, mut group_ix) = (0, 0);
        for (g, &(caption, fields, buttons)) in GROUPS.iter().enumerate() {
            let t = self.slid[g];
            let open = self.cats[g];
            let cap_w = (if open || t > 0.0 { 0.5 } else { 0.4 } * caption.len() as f32
                + if open || t > 0.0 { 0.8 } else { 0.6 })
                * u;
            let fw = |n: &str, v: &str| (0.4 * n.len() as f32 + 0.44 * v.len() as f32 + 0.9) * u;
            let bw = |b: &str| (0.42 * b.chars().count() as f32 + 0.8) * u;
            let value = |f: usize| -> i32 {
                match f {
                    0 => len as i32,
                    1 => offset as i32,
                    2 => self.euclid.0 as i32,
                    3 => self.euclid.1 as i32,
                    4 => i32::from(self.random.0),
                    _ => i32::from(self.random.1),
                }
            };
            let texts: Vec<String> = (0..fields.len())
                .map(|i| value(field_ix + i).to_string())
                .collect();
            let inner: f32 = fields
                .iter()
                .zip(&texts)
                .map(|(n, v)| fw(n, v) + 0.12 * u)
                .sum::<f32>()
                + buttons.iter().map(|b| bw(b) + 0.12 * u).sum::<f32>();
            let w = cap_w + (inner + 0.1 * u) * t;
            let shown_open = t > 0.0;
            // A closed chip is smaller than an open container.
            let c = if shown_open {
                Rect::from_min_size(pos2(x, cy), vec2(w, ch))
            } else {
                Rect::from_center_size(pos2(x + w * 0.5, cy + ch * 0.5), vec2(w, ch * 0.72))
            };
            painter.rect_filled(c, if shown_open { 0.45 * u } else { 0.34 * u }, CHIP);
            let cap = Rect::from_min_size(c.min, vec2(cap_w, c.height()));
            let id = Id::new(("seq strip chip", g));
            if ui
                .interact(cap.intersect(rect), id, Sense::click())
                .clicked()
            {
                self.cats[g] = !self.cats[g];
            }
            painter.text(
                cap.center(),
                Align2::CENTER_CENTER,
                caption,
                FontId::proportional(u * if shown_open { 0.5 } else { 0.4 }),
                if open { ink } else { Color32::from_gray(190) },
            );
            if shown_open {
                // The fields slide out from behind the caption: they are clipped to the container.
                let inside = painter.with_clip_rect(c.intersect(rect));
                let slide = -(inner * (1.0 - t));
                let (fy, fh) = (c.top() + 0.14 * u, c.height() - 0.28 * u);
                let mut fx = x + cap_w + slide;
                for (i, (n, v)) in fields.iter().zip(&texts).enumerate() {
                    let r = Rect::from_min_size(pos2(fx, fy), vec2(fw(n, v), fh));
                    inside.rect_filled(r, 0.35 * u, FIELD);
                    inside.text(
                        r.left_center() + vec2(0.4 * u, 0.0),
                        Align2::LEFT_CENTER,
                        *n,
                        FontId::proportional(u * 0.5),
                        GREY,
                    );
                    inside.text(
                        r.right_center() - vec2(0.4 * u, 0.0),
                        Align2::RIGHT_CENTER,
                        v,
                        FontId::proportional(u * 0.5),
                        ink,
                    );
                    if t >= 1.0 {
                        let f = field_ix + i;
                        if let Some(a) = self.field_input(
                            ui,
                            m,
                            r.intersect(rect),
                            f,
                            (len, offset),
                            clip.is_some(),
                            pad,
                        ) {
                            action = Some(a);
                        }
                    }
                    fx += fw(n, v) + 0.12 * u;
                }
                for b in buttons {
                    let r = Rect::from_min_size(pos2(fx, fy), vec2(bw(b), fh));
                    let lit = *b == "SET" || *b == "ROLL";
                    inside.rect_filled(r, 0.35 * u, if lit { ink } else { FIELD });
                    inside.text(
                        r.center(),
                        Align2::CENTER_CENTER,
                        *b,
                        FontId::proportional(u * 0.46),
                        if lit {
                            Color32::from_rgb(20, 20, 24)
                        } else {
                            Color32::from_gray(205)
                        },
                    );
                    if t >= 1.0 && clip.is_some() {
                        let id = Id::new(("seq strip button", *b));
                        if ui.interact(r.intersect(rect), id, Sense::click()).clicked() {
                            action = Some(self.button(b, pad, len));
                        }
                    }
                    fx += bw(b) + 0.12 * u;
                }
            }
            x += w + 0.15 * u;
            field_ix += fields.len();
            group_ix += 1;
        }
        let _ = group_ix;
        action
    }

    /// The edit a button tap makes on row `pad` of `len` steps.
    fn button(&mut self, name: &str, pad: u8, len: usize) -> StepAction {
        let seed = self.fresh_seed();
        match name {
            "SET" => StepAction::Euclid {
                pad,
                hits: self.euclid.0.min(len),
                rotation: self.euclid.1,
            },
            "ROLL" => StepAction::Roll {
                pad,
                density: f32::from(self.random.0) / 100.0,
                variation: f32::from(self.random.1) / 100.0,
                seed,
            },
            "MUT" => StepAction::Mutate {
                pad,
                amount: f32::from(self.random.1) / 100.0,
                seed,
            },
            "<" => StepAction::Rotate { pad, right: false },
            ">" => StepAction::Rotate { pad, right: true },
            _ => StepAction::Clear { pad },
        }
    }

    /// A drag up and down on field `f`: up raises the value. `LEN` and `OFS` go out as an edit on release; the others
    /// are the strip's own and change at once.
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
        let from = match f {
            0 => len as i32,
            1 => offset as i32,
            2 => self.euclid.0 as i32,
            3 => self.euclid.1 as i32,
            4 => i32::from(self.random.0),
            _ => i32::from(self.random.1),
        };
        if response.drag_started() {
            self.drag = Some(Drag { field: f, from });
        }
        let mut action = None;
        if response.dragged()
            && let Some(drag) = self.drag.filter(|d| d.field == f)
        {
            let total = response.total_drag_delta().unwrap_or_default().y;
            // A percentage goes by smaller steps than a step count.
            let per = if f >= 4 { 0.12 } else { 0.35 } * m.u(1.0);
            let value = drag.from - (total / per).round() as i32;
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
                _ => {}
            }
        }
        if response.drag_stopped() {
            self.drag = None;
            if let Some((len, offset)) = self.pending.take() {
                action = Some(StepAction::SetCycle { pad, len, offset });
            }
        }
        action
    }
}
