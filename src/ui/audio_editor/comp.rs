//! Two or three sounds in one clip, and `COMP`, the block's page that says which of them plays when (owner, 2.1.: for questions
//! and answers).
//!
//! The lanes share the editor's height, each in its own colour with its key at the left. The other pages work on the one
//! that is picked ([`crate::song::SamplerSlot::worked`]); a tap on another one or on its key picks that, which is no edit.
//! On `COMP` all are seen alike: what plays is lit, and a swipe brings its part, on the grid, into the lane it runs through.
//! Under them `PLAYS` shows the plan, and the page has pictures that lay one out at once, dice, and four wells to compare
//! plans in ([`crate::song::comp`]).

use eframe::egui::{Align2, Color32, Id, Painter, Pos2, Rect, Response, Sense, Ui, pos2, vec2};

use super::{AudioEditor, Peaks};
use crate::icons::{IconId, draw_icon};
use crate::metrics::Metrics;
use crate::song::PPQ;
use crate::song::comp::{Comp, LANES, NAMES, Part, Pattern, TAKES, Take, mend, spans};
use crate::ui::block::{self, Key};
use crate::ui::clips::TimeAxis;
use crate::ui::popup::{self, PopupItem};
use crate::ui::sample_row::{Ctl, RowAction};
use crate::ui::scroller::Scroller;
use crate::ui::widgets::gear;
use crate::ui::{UiCtx, file_drag, focus, gesture, primary_down_live};

/// The colours of the lanes: copper, petrol and ochre, calm as the clips' own.
pub(crate) const COLORS: [Color32; LANES] = [
    Color32::from_rgb(206, 116, 84),
    Color32::from_rgb(74, 146, 178),
    Color32::from_rgb(196, 158, 72),
];
/// What does not play.
const SILENT: Color32 = Color32::from_gray(62);
/// The letters on the coloured blocks of the plan.
const LETTER: Color32 = Color32::from_rgb(18, 18, 20);
/// How high the row with the plan is, in U.
const PLAYS: f32 = 1.25;
/// So many rounds of a short sound are drawn at most.
const ROUNDS: usize = 64;

/// A swipe over the lanes: where it began, and the plan as it would leave it.
#[derive(Debug)]
struct Swipe {
    from: Pos2,
    lane: usize,
    moved: bool,
    plan: Option<Vec<Part>>,
}

/// The lanes of the clip that is shown, as the page has them.
#[derive(Default)]
pub(crate) struct Comping {
    /// How many there are, A with them, and the one the other pages work on.
    pub(super) count: usize,
    pub(super) picked: usize,
    plan: Vec<Part>,
    takes: [Option<Take>; TAKES],
    now: Option<usize>,
    swipe: Option<Swipe>,
    /// A press on a lane that is not the picked one: a tap picks it.
    other: Option<(Pos2, usize)>,
    /// A lane key's list is open, over the key.
    menu: Option<(usize, Pos2)>,
    /// The bars of each lane, one for each round of a sound shorter than the clip.
    pub(super) peaks: [Vec<Peaks>; LANES],
}

/// What a lane key's list offers.
#[derive(Clone, Copy, Debug, PartialEq)]
enum LanePick {
    All,
    Out,
}

impl Comping {
    /// Takes over what the clip has.
    pub(super) fn follow(&mut self, comp: Option<&Comp>) {
        let count = comp.map_or(1, Comp::count);
        if count != self.count {
            (self.swipe, self.other, self.menu) = (None, None, None);
        }
        self.count = count;
        let Some(comp) = comp else {
            (self.picked, self.now) = (0, None);
            self.plan.clear();
            self.takes = Default::default();
            return;
        };
        self.picked = comp.picked.min(count - 1);
        self.now = comp.now;
        if self.plan != comp.plan {
            self.plan.clone_from(&comp.plan);
        }
        if self.takes != comp.takes {
            self.takes.clone_from(&comp.takes);
        }
    }

    /// A touch that does not end as it began (a pinch, the editor closing).
    pub(super) fn end_touch(&mut self) {
        (self.swipe, self.other) = (None, None);
    }

    /// The plan as it is drawn: a swipe's while one goes on.
    pub(super) fn shown(&self) -> &[Part] {
        let swiped = self.swipe.as_ref().and_then(|s| s.plan.as_ref());
        swiped.unwrap_or(&self.plan)
    }

    /// The tone of lane `k` at share `t` of the clip.
    pub(super) fn tone(&self, k: usize, t: f64) -> Color32 {
        let on = spans(self.shown()).any(|(a, b, lane)| lane == k && (a..b).contains(&t));
        if on { COLORS[k] } else { SILENT }
    }

    /// A press on a lane that is not picked: `Some` with the lane as it is tapped. The pages below get nothing of it, which
    /// the second value says.
    pub(super) fn other_lane(
        &mut self,
        ui: &Ui,
        grid: &Response,
        strips: &[Rect],
        m: &Metrics,
    ) -> (Option<usize>, bool) {
        let (pressed, pos, multi) = ui.input(|i| {
            let p = &i.pointer;
            (
                p.primary_pressed(),
                p.interact_pos(),
                i.multi_touch().is_some(),
            )
        });
        if pressed
            && grid.is_pointer_button_down_on()
            && let Some(at) = pos
        {
            let on = strips.iter().position(|r| r.contains(at));
            self.other = on.filter(|&k| k != self.picked).map(|k| (at, k));
        }
        let Some((from, k)) = self.other else {
            return (None, false);
        };
        if multi || gesture::left_calm(from, pos, m.u(1.0)) {
            // It scrolls or zooms.
            self.other = None;
            return (None, true);
        }
        if primary_down_live(ui, grid.id) {
            return (None, true);
        }
        self.other = None;
        (Some(k), true)
    }

    /// The swipe on the `COMP` page: the plan it leaves, once the finger is up. `end` is the clip's length in beats, `step`
    /// the grid's in beats, and whether it holds.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn swiping(
        &mut self,
        ui: &Ui,
        grid: &Response,
        scroller: &mut Scroller,
        strips: &[Rect],
        (axis, end): (TimeAxis, f64),
        (step, snaps): (f64, bool),
        m: &Metrics,
    ) -> Option<Vec<Part>> {
        let down = primary_down_live(ui, grid.id);
        let (pressed, pos, multi) = ui.input(|i| {
            let p = &i.pointer;
            (
                p.primary_pressed(),
                p.interact_pos(),
                i.multi_touch().is_some(),
            )
        });
        let stale = !down && ui.input(|i| i.pointer.primary_down());
        if multi || stale || ui.input(|i| !i.focused || crate::ui::focus_lost(i)) {
            self.swipe = None;
            return None;
        }
        if pressed
            && grid.is_pointer_button_down_on()
            && let Some(from) = pos
            && let Some(lane) = strips.iter().position(|r| r.contains(from))
        {
            self.swipe = Some(Swipe {
                from,
                lane,
                moved: false,
                plan: None,
            });
            // The view stays where it is under the finger.
            scroller.yield_touch();
        }
        let swipe = self.swipe.as_mut()?;
        if let Some(at) = pos.filter(|_| down) {
            swipe.moved |= gesture::left_calm(swipe.from, Some(at), m.u(1.0));
            let beat = |x: f32| axis.tick(x) / f64::from(PPQ);
            let (a, b) = (beat(swipe.from.x), beat(at.x));
            let (a, b) = (a.min(b), a.max(b));
            // Free of the grid a swipe is as long as it is; a tap takes the grid's cell either way.
            let (a, b) = match snaps || !swipe.moved {
                true => {
                    let from = (a / step + 1e-6).floor();
                    let to = (b / step - 1e-6).ceil().max(from + 1.0);
                    (from * step, to * step)
                }
                false => (a, b),
            };
            let plan = (a < end && b > 0.0).then(|| {
                let mut plan = Comp::swiped(&self.plan, (a / end, b / end), swipe.lane);
                mend(&mut plan, self.count);
                plan
            });
            if plan != swipe.plan {
                // A step of the grid is felt.
                if snaps && swipe.plan.is_some() {
                    crate::haptics::step(ui.ctx(), false);
                }
                swipe.plan = plan;
            }
            ui.ctx().request_repaint();
            return None;
        }
        let plan = self.swipe.take()?.plan?;
        (plan != self.plan).then_some(plan)
    }
}

/// `count` lanes one under the other in `room`.
pub(super) fn strips(room: Rect, count: usize) -> Vec<Rect> {
    let high = room.height() / count.max(1) as f32;
    let strip = |k: usize| {
        let top = room.top() + k as f32 * high;
        Rect::from_x_y_ranges(
            room.x_range(),
            top + 1.0..=(top + high - 1.0).max(top + 2.0),
        )
    };
    (0..count).map(strip).collect()
}

/// Where the lanes lie on the `COMP` page, whose window is `grid`, and the row with the plan under them.
pub(super) fn rooms(grid: Rect, m: &Metrics) -> (Rect, Rect) {
    grid.split_top_bottom_at_y(grid.bottom() - m.u(PLAYS))
}

/// The plan `plan` as coloured blocks in `r`, dimmed by `on`; with their letters, if `names`.
fn blocks(
    painter: &Painter,
    cx: &UiCtx,
    r: Rect,
    parts: impl Iterator<Item = (f64, f64, usize)>,
    (on, names): (f32, bool),
) {
    let m = cx.m;
    for (a, b, k) in parts {
        let x = |t: f64| r.left() + t as f32 * r.width();
        let gap = (0.1 * (x(b) - x(a))).min(1.0);
        let part = Rect::from_x_y_ranges(x(a) + gap..=x(b) - gap, r.y_range());
        painter.rect_filled(part, m.u(0.1), COLORS[k].gamma_multiply(on));
        if names && part.intersect(painter.clip_rect()).width() > m.u(0.5) {
            let seen = part.intersect(painter.clip_rect());
            gear::label(
                painter,
                cx,
                seen,
                Align2::CENTER_CENTER,
                NAMES[k],
                9,
                LETTER,
            );
        }
    }
}

/// What plays on lane `k`, under its bars: its parts lit and framed.
pub(super) fn parts(
    painter: &Painter,
    cx: &UiCtx,
    strip: Rect,
    plan: &[Part],
    k: usize,
    x: &dyn Fn(f64) -> f32,
) {
    let m = cx.m;
    for (a, b, _) in spans(plan).filter(|p| p.2 == k) {
        let (x0, x1) = (x(a), x(b));
        if x1 < strip.left() || x0 > strip.right() {
            continue;
        }
        let gap = (0.1 * (x1 - x0)).min(1.5);
        let part = Rect::from_x_y_ranges(x0 + gap..=x1 - gap, strip.y_range());
        painter.rect_filled(part, m.u(0.15), COLORS[k].gamma_multiply(0.24));
        let line = eframe::egui::Stroke::new(1.5_f32, COLORS[k].gamma_multiply(0.8));
        painter.rect_stroke(part, m.u(0.15), line, eframe::egui::StrokeKind::Inside);
    }
}

/// The row under the lanes: who plays when, in one line, with its name at the left in `column`.
pub(super) fn plays(
    painter: &Painter,
    cx: &UiCtx,
    (row, column): (Rect, Rect),
    plan: &[Part],
    x: &dyn Fn(f64) -> f32,
) {
    let m = cx.m;
    let y = row.top() + m.u(0.12)..=row.bottom() - m.u(0.1);
    let name = Rect::from_x_y_ranges(column.x_range(), y.clone());
    gear::label(
        painter,
        cx,
        name.shrink2(vec2(m.u(0.08), 0.0)),
        Align2::CENTER_CENTER,
        "PLAYS",
        7,
        gear::ink(cx, 0.7),
    );
    let whole = Rect::from_x_y_ranges(x(0.0)..=x(1.0), y);
    let painter = painter.with_clip_rect(painter.clip_rect().intersect(row));
    blocks(&painter, cx, whole, spans(plan), (1.0, true));
}

/// How often a sound `own` beats long begins in a clip of `end`.
pub(super) fn rounds(own: f64, end: f64) -> usize {
    match own > 0.0 && own < 0.999 * end {
        true => ((end / own - 1e-3).ceil() as usize).clamp(1, ROUNDS),
        false => 1,
    }
}

impl AudioEditor {
    /// The lanes' keys beside their `strips`, in `column`: a tap picks one (on `COMP`, where none is, it opens its list, as
    /// holding it does anywhere). The lane that was picked.
    pub(super) fn lane_keys(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        id: Id,
        (column, strips): (Rect, &[Rect]),
        comp: bool,
    ) -> Option<usize> {
        let m = cx.m;
        let mut picked = None;
        for (k, strip) in strips.iter().enumerate() {
            let seat = Rect::from_x_y_ranges(column.x_range(), strip.y_range());
            let seat = seat.shrink2(vec2(m.u(0.1), m.u(0.06)));
            let id = id.with(("lane", k));
            let key = Key {
                on: !comp && k == self.comping.picked,
                ..Key::new(NAMES[k])
            };
            let touch = block::key(ui, cx, (id, seat), &key, COLORS[k]);
            let wide = if comp {
                seat.width() - m.u(0.3)
            } else {
                m.u(0.5)
            };
            let high = m.u(if comp { 0.2 } else { 0.12 });
            let mark = Rect::from_center_size(
                seat.center_bottom() - vec2(0.0, m.u(0.38)),
                vec2(wide, high),
            );
            ui.painter().rect_filled(mark, 0.4 * high, COLORS[k]);
            crate::haptics::pressed(ui.ctx(), &touch, crate::haptics::Kind::Detent);
            let held = gesture::press(ui, &mut touch.clone(), m, eframe::egui::Vec2::length).held;
            if held && touch.is_pointer_button_down_on() || comp && touch.clicked() {
                self.comping.menu = Some((k, seat.center()));
            } else if touch.clicked() {
                picked = (k != self.comping.picked).then_some(k);
            }
        }
        if let Some((k, at)) = self.comping.menu {
            let items = [
                PopupItem::header(0, 0, format!("Lane {}", NAMES[k])),
                PopupItem::new(LanePick::All, 0, 1, "Plays all through"),
                PopupItem::new(LanePick::Out, 0, 2, "Remove from the clip"),
            ];
            let bounds = ui.ctx().content_rect();
            let out = popup::show(ui.ctx(), id.with("lane menu"), at, bounds, &items, cx);
            if out.close {
                self.comping.menu = None;
                ui.ctx().request_repaint();
            }
            self.desk.asked = match out.selected {
                Some(LanePick::All) => Some(RowAction::Tap(Ctl::LaneAll(k as u8))),
                Some(LanePick::Out) => Some(RowAction::Tap(Ctl::LaneOut(k as u8))),
                None => self.desk.asked,
            };
        }
        picked
    }

    /// What the block says beside the tabs on this page.
    pub(super) fn comp_says(&self) -> String {
        match self.comping.count > 1 {
            true => "swipe".to_owned(),
            false => "1 sound".to_owned(),
        }
    }

    /// The page: the pictures that lay out a plan, and under them `DICE`, the plans in their wells and `KEEP`.
    pub(super) fn comp_page(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        (id, rect): (Id, Rect),
        ink: Color32,
    ) {
        let m = cx.m;
        let id = id.with("comp");
        let count = self.comping.count;
        if count < 2 {
            let room = block::area(rect, m);
            let (up, low) = room.split_top_bottom_at_fraction(0.5);
            let mid = Align2::CENTER_CENTER;
            let (loud, quiet) = (gear::ink(cx, 0.9), gear::ink(cx, 0.6));
            let first = up.with_min_y(up.bottom() - m.u(1.0));
            let first_says = "Drag a second sound onto the wave";
            gear::label(ui.painter(), cx, first, mid, first_says, 11, loud);
            let second = low.with_max_y(low.top() + m.u(0.9));
            let says = "Then you swipe who plays when.";
            gear::label(ui.painter(), cx, second, mid, says, 9, quiet);
            return;
        }
        let (turn, foot) = block::parts(block::area(rect, m), m);
        let mut asked = None;
        for (k, (r, (pattern, name))) in (gear::key_rects(turn, &[1.0; 5]).into_iter())
            .zip(Pattern::ALL)
            .enumerate()
        {
            let r = r.shrink2(vec2(m.u(0.08), m.u(0.04)));
            let touch = focus::interact(ui, r, id.with(name), Sense::click());
            crate::haptics::pressed(ui.ctx(), &touch, crate::haptics::Kind::Detent);
            let painter = ui.painter();
            gear::glass(painter, cx, r, m.u(0.22));
            let down = touch.is_pointer_button_down_on();
            gear::key_cap(painter, cx, r.shrink(m.u(0.06)), None, down);
            let text = r.with_max_y(r.top() + 0.36 * r.height());
            let tone = gear::ink(cx, 0.8);
            let word = text.shrink2(vec2(m.u(0.1), 0.0));
            gear::label(painter, cx, word, Align2::CENTER_CENTER, name, 9, tone);
            let low = Rect::from_min_max(
                pos2(r.left() + m.u(0.28), text.bottom() + m.u(0.05)),
                pos2(r.right() - m.u(0.28), r.bottom() - m.u(0.3)),
            );
            picture(painter, cx, low, &drawn(pattern, count), count);
            if touch.clicked() {
                asked = Some(Ctl::Pattern(k as u8));
            }
        }
        let seats = block::cells(foot, &[1.5, 1.0, 1.0, 1.0, 1.0, 1.2], block::KEYS_H, m);
        let held = |k: usize| self.comping.takes[k].as_ref().is_some_and(|t| t.held);
        let full = (0..TAKES).all(held);
        let dice = Key {
            disabled: full,
            ..Key::new("DICE")
        };
        if block::keys(ui, cx, (id.with("DICE"), seats[0]), &[dice], ink).is_some() {
            asked = Some(Ctl::CompDice);
        }
        let now = self.comping.now;
        let keep = Key {
            disabled: now.is_none(),
            on: now.is_some_and(held),
            ..Key::new("KEEP")
        };
        if block::keys(ui, cx, (id.with("KEEP"), seats[TAKES + 1]), &[keep], ink).is_some() {
            asked = Some(Ctl::CompKeep);
        }
        for (k, take) in self.comping.takes.iter().enumerate() {
            let well = seats[k + 1].shrink2(vec2(m.u(0.05), 0.0));
            gear::glass(ui.painter(), cx, well, m.u(0.2));
            let Some(take) = take else {
                let dash = Rect::from_center_size(well.center(), vec2(m.u(0.4), m.u(0.05)));
                ui.painter().rect_filled(dash, 0.0, gear::ink(cx, 0.2));
                continue;
            };
            let touch = focus::interact(ui, well, id.with(("take", k)), Sense::click_and_drag());
            crate::haptics::pressed(ui.ctx(), &touch, crate::haptics::Kind::Detent);
            let on = now == Some(k);
            let painter = ui.painter();
            let room = well.shrink2(vec2(m.u(0.2), m.u(0.28)));
            let tone = if on { 1.0 } else { 0.5 };
            blocks(painter, cx, room, spans(&take.plan), (tone, false));
            if on {
                gear::rim(painter, cx, well.shrink(m.u(0.03)), m.u(0.18), m.u(0.06));
            }
            if take.held {
                let at = pos2(well.right() - m.u(0.3), well.top() + m.u(0.3));
                let seat = Rect::from_center_size(at, vec2(m.u(0.2), m.u(0.2)));
                draw_icon(painter, seat, IconId::Locked, gear::ink(cx, 0.9), 0.5, m);
            }
            if touch.clicked() {
                asked = Some(Ctl::CompTake(k as u8));
            } else if touch.drag_started() {
                file_drag::pull(ui.ctx(), file_drag::Pull::Comp(k));
            }
        }
        if let Some(ctl) = asked {
            self.desk.asked = Some(RowAction::Tap(ctl));
        }
    }
}

/// The plan a picture shows: `ANSWER`'s is an example, as the real one is made of the sound's own pauses.
fn drawn(pattern: Pattern, count: usize) -> Vec<Part> {
    let quiet: Vec<bool> = (0..16).map(|k| matches!(k, 3 | 7..=9 | 13..=15)).collect();
    pattern.plan(count, &quiet)
}

/// A plan in small, lane under lane.
fn picture(painter: &Painter, cx: &UiCtx, r: Rect, plan: &[Part], count: usize) {
    let row = r.height() / count as f32;
    for lane in 0..count {
        let top = r.top() + lane as f32 * row;
        let line = Rect::from_x_y_ranges(r.x_range(), top + 1.0..=top + row - 1.0);
        painter.rect_filled(line, cx.m.u(0.08), Color32::from_black_alpha(90));
        let mine = spans(plan).filter(|p| p.2 == lane);
        blocks(painter, cx, line, mine, (0.95, false));
    }
}
