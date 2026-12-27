//! The playlist's loop band: a row of its own over the time ruler with the song's play loop lying in it as a yellow bar with
//! a grip at each end (`DESIGN.md`: the loop looks the same in every ruler).
//!
//! - A **grip** dragged moves that end (past the other one they change places); the **middle** dragged moves the loop,
//!   its length kept; a drag in the empty row draws a new loop.
//! - A **tap** on the loop asks for the region menu (`Deselect` takes the loop off), a tap in the empty row makes a loop
//!   of four bars from the bar under the finger.
//! - Every edge lands on the Snap grid; each step of it is felt. A second finger ends the drag and puts the loop back.

use eframe::egui::{Align2, Color32, Id, PointerButton, Pos2, Rect, Sense, Stroke, Ui, pos2, vec2};

use crate::haptics::{self, Kind};
use crate::song::{PPQ, TimeSig};
use crate::ui::UiCtx;
use crate::ui::clips::TimeAxis;
use crate::ui::gesture;
use crate::ui::piano_roll::notes::snap_round;
use crate::ui::region::TimeRange;
use crate::ui::widgets::gear;

/// A grip's width as drawn, and how far around an end's line its touch reaches, in U.
const GRIP_W: f32 = 0.56;
const GRIP_TOUCH: f32 = 0.8;
/// The loop a tap makes, in bars.
const TAP_BARS: u32 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    Start,
    End,
    Middle,
    /// The empty row: a new loop.
    New,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Press {
    part: Part,
    origin: Pos2,
    was: Option<TimeRange>,
    moved: bool,
}

/// The band's touch.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LoopBand {
    press: Option<Press>,
}

/// The row the band lies in.
#[derive(Clone, Copy, Debug)]
pub struct BandRow {
    /// Its rect, from the grid's left edge to where the menu key starts.
    pub rect: Rect,
    pub axis: TimeAxis,
    /// The Snap grid in ticks; `None`: whole ticks.
    pub grid: Option<f64>,
    pub sig: TimeSig,
    pub range: Option<TimeRange>,
    pub ink: Color32,
    /// What a tap in the empty row makes; `None`: [`TAP_BARS`] from the bar under the finger.
    pub tap: Option<TimeRange>,
    /// The word LOOP stands beside the row already: the empty one does not say it again.
    pub named: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BandOutput {
    /// The loop is now this.
    pub range: Option<TimeRange>,
    /// The loop is to be none again (a cancelled first drag).
    pub cleared: bool,
    /// The loop was tapped here.
    pub menu: Option<Pos2>,
}

impl LoopBand {
    /// A finger holds the band: the touch is not the playlist's scroll.
    pub fn busy(&self) -> bool {
        self.press.is_some()
    }

    pub fn show(&mut self, ui: &mut Ui, id: Id, row: &BandRow, cx: &UiCtx) -> BandOutput {
        let m = cx.m;
        let mut out = BandOutput::default();
        let response = ui.interact(row.rect, id, Sense::click_and_drag());
        let (pressed, down, pos, two) = ui.input(|i| {
            let p = &i.pointer;
            let two = i.multi_touch().is_some_and(|t| t.num_touches > 1);
            let down = p.primary_down() && i.focused;
            (p.primary_pressed(), down, p.interact_pos(), two)
        });
        if pressed
            && response.is_pointer_button_down_on()
            && let Some(origin) = pos
        {
            self.press = Some(Press {
                part: part_at(row, origin.x, m.u(GRIP_TOUCH)),
                origin,
                was: row.range,
                moved: false,
            });
        }
        if let Some(press) = &mut self.press
            && let Some(p) = pos
        {
            if two {
                out.cleared = press.moved && press.was.is_none();
                out.range = press.was.filter(|_| press.moved);
                self.press = None;
            } else {
                if !press.moved && (p.x - press.origin.x).abs() > m.u(gesture::CALM_U) * 0.5 {
                    press.moved = true;
                    haptics::play(ui.ctx(), Kind::DragStart);
                }
                if press.moved {
                    let range = dragged(row, press, p.x);
                    if range.is_some() && range != row.range {
                        haptics::fine(ui.ctx());
                        out.range = range;
                    }
                }
                if !down {
                    if press.moved {
                        haptics::play(ui.ctx(), Kind::DragEnd);
                    } else if response.clicked_by(PointerButton::Primary) {
                        haptics::strong(ui.ctx());
                        match press.part {
                            Part::New => {
                                out.range = row.tap.or_else(|| Some(tapped(row, press.origin.x)));
                            }
                            _ => out.menu = Some(pos2(p.x, row.rect.center().y)),
                        }
                    }
                    self.press = None;
                }
            }
        }
        if !down {
            self.press = None;
        }
        let range = match out.cleared {
            true => None,
            false => out.range.or(row.range),
        };
        self.paint(ui, row, range, cx);
        out
    }

    fn paint(&self, ui: &Ui, row: &BandRow, range: Option<TimeRange>, cx: &UiCtx) {
        let m = cx.m;
        let painter = ui.painter_at(row.rect);
        let trough = match crate::ui::sheet::styled(cx) {
            true => gear::milled_row(&painter, cx, row.rect),
            false => {
                painter.rect_filled(row.rect, 0.0, gear::shade(cx, -0.5));
                row.rect
            }
        };
        let painter = painter.with_clip_rect(painter.clip_rect().intersect(trough));
        let Some(r) = range else {
            if !row.named {
                let room = row.rect.shrink2(vec2(m.u(0.25), 0.0));
                let quiet = gear::ink(cx, 0.35);
                gear::label(&painter, cx, room, Align2::LEFT_CENTER, "LOOP", 7, quiet);
            }
            return;
        };
        let (x0, x1) = (row.axis.x(r.start.into()), row.axis.x(r.end.into()));
        // A loop that goes on past the view runs to its very edge: the ends lie outside, clipped.
        let bar = Rect::from_x_y_ranges(x0..=x1.max(x0 + m.u(0.2)), trough.y_range())
            .shrink2(vec2(0.0, m.u(0.05)));
        let round = m.u(0.1);
        let held = |part| self.press.is_some_and(|p| p.moved && p.part == part);
        let strength = if held(Part::Middle) { 0.42 } else { 0.28 };
        painter.rect_filled(
            bar,
            round,
            gear::mix(gear::shade(cx, -0.4), row.ink, strength),
        );
        let w = m.u(GRIP_W).min(bar.width() / 2.0);
        for (part, x) in [(Part::Start, bar.left()), (Part::End, bar.right() - w)] {
            let grip = Rect::from_min_size(pos2(x, bar.top()), vec2(w, bar.height()));
            let tone = if held(part) { 0.3 } else { 0.0 };
            let face = gear::mix(row.ink, Color32::WHITE, tone);
            let (up, down) = (
                gear::mix(face, Color32::WHITE, 0.12),
                gear::mix(face, Color32::BLACK, 0.16),
            );
            gear::slab(&painter, grip, round, up, down);
            if w < m.u(0.3) {
                continue;
            }
            for d in [-0.07, 0.07] {
                let at = grip.center().x + m.u(d);
                let line = [
                    pos2(at, grip.center().y - m.u(0.12)),
                    pos2(at, grip.center().y + m.u(0.12)),
                ];
                let dark = Color32::from_black_alpha(150);
                painter.line_segment(line, Stroke::new(m.u(0.05), dark));
            }
        }
        // The word in what the view shows of the loop, at its left end.
        let seen = bar.shrink2(vec2(w + m.u(0.2), 0.0)).intersect(row.rect);
        if seen.width() > m.u(1.0) {
            let seen = seen.with_min_x(seen.left().max(row.rect.left() + m.u(0.25)));
            let text = name(r, row.sig);
            gear::label(&painter, cx, seen, Align2::LEFT_CENTER, &text, 7, row.ink);
        }
    }
}

/// What a press at `x` holds: an end within `reach` of its line (inside the loop at most a third of it, so that its
/// middle can always be held), the loop, or the empty row.
fn part_at(row: &BandRow, x: f32, reach: f32) -> Part {
    let Some(r) = row.range else { return Part::New };
    let (x0, x1) = (row.axis.x(r.start.into()), row.axis.x(r.end.into()));
    let inside = reach.min((x1 - x0) / 3.0);
    if x >= x0 - reach && x <= x0 + inside {
        Part::Start
    } else if x >= x1 - inside && x <= x1 + reach {
        Part::End
    } else if x > x0 && x < x1 {
        Part::Middle
    } else {
        Part::New
    }
}

/// The loop with `press`'s finger at `x`; none while it would have no length.
fn dragged(row: &BandRow, press: &Press, x: f32) -> Option<TimeRange> {
    let snap = |tick: f64| snap_round(tick.max(0.0), row.grid) as u32;
    let travel = row.axis.tick(x) - row.axis.tick(press.origin.x);
    let ends = match (press.part, press.was) {
        (Part::Start, Some(r)) => (snap(f64::from(r.start) + travel), r.end),
        (Part::End, Some(r)) => (r.start, snap(f64::from(r.end) + travel)),
        (Part::Middle, Some(r)) => {
            let start = snap(f64::from(r.start) + travel);
            (start, start + (r.end - r.start))
        }
        _ => (snap(row.axis.tick(press.origin.x)), snap(row.axis.tick(x))),
    };
    (ends.0 != ends.1).then(|| TimeRange {
        start: ends.0.min(ends.1),
        end: ends.0.max(ends.1),
    })
}

/// The loop a tap at `x` makes.
fn tapped(row: &BandRow, x: f32) -> TimeRange {
    let bar = PPQ * row.sig.bar_beats();
    let start = (row.axis.tick(x).max(0.0) as u32) / bar * bar;
    TimeRange {
        start,
        end: start + TAP_BARS * bar,
    }
}

/// `LOOP 2 bars`, or its beats while it is no whole number of bars.
fn name(r: TimeRange, sig: TimeSig) -> String {
    let (len, bar) = (r.end - r.start, PPQ * sig.bar_beats());
    let text = |n: f32, unit: &str| {
        let s = if n == 1.0 { "" } else { "s" };
        format!("LOOP {n} {unit}{s}")
    };
    if len % bar == 0 {
        return text((len / bar) as f32, "bar");
    }
    let beats = (len as f32 / PPQ as f32 * 100.0).round() / 100.0;
    text(beats, "beat")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::offscreen::Offscreen;
    use eframe::egui::{Event, Modifiers};

    const U: f32 = 32.0;
    /// The row from x 100 on, a beat 32 points wide (a tick is a quarter point): a bar is 128 points.
    const ROW: Rect = Rect {
        min: pos2(100.0, 0.0),
        max: pos2(1100.0, 26.0),
    };
    const SIG: TimeSig = TimeSig {
        subdivision: 4,
        beats_per_bar: 4,
    };

    struct Rig {
        screen: Offscreen,
        band: LoopBand,
        range: Option<TimeRange>,
        menu: Option<Pos2>,
    }

    impl Rig {
        fn new(range: Option<(u32, u32)>) -> Self {
            Self {
                screen: Offscreen::new(),
                band: LoopBand::default(),
                range: range.map(|(start, end)| TimeRange { start, end }),
                menu: None,
            }
        }

        fn frame(&mut self, events: Vec<Event>) {
            let row = BandRow {
                rect: ROW,
                axis: TimeAxis {
                    origin: 100.0,
                    beat_w: 32.0,
                },
                grid: Some(128.0),
                sig: SIG,
                range: self.range,
                ink: Color32::GREEN,
                tap: None,
                named: false,
            };
            let (band, mut out) = (&mut self.band, BandOutput::default());
            self.screen.frame(events, &mut |ui, cx| {
                out = band.show(ui, Id::new("band"), &row, cx);
            });
            if out.cleared {
                self.range = None;
            }
            self.range = out.range.or(self.range);
            self.menu = out.menu.or(self.menu);
        }

        fn button(&mut self, x: f32, pressed: bool) {
            let pos = pos2(x, 13.0);
            self.frame(vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ]);
        }

        fn drag(&mut self, from: f32, to: f32) {
            self.frame(vec![Event::PointerMoved(pos2(from, 13.0))]);
            self.button(from, true);
            for k in 1..=4 {
                let x = from + (to - from) * k as f32 / 4.0;
                self.frame(vec![Event::PointerMoved(pos2(x, 13.0))]);
            }
            self.button(to, false);
        }

        fn ends(&self) -> Option<(u32, u32)> {
            self.range.map(|r| (r.start, r.end))
        }
    }

    #[test]
    fn a_grip_moves_its_end_and_the_middle_the_whole_loop_on_the_snap_grid() {
        // Bars 2 and 3: x 228 … 484.
        let mut rig = Rig::new(Some((512, 1536)));
        rig.drag(484.0, 484.0 + 130.0);
        assert_eq!(rig.ends(), Some((512, 2048)));
        rig.drag(228.0, 228.0 + 60.0);
        assert_eq!(rig.ends(), Some((768, 2048)));
        rig.drag(450.0, 450.0 - 64.0);
        assert_eq!(rig.ends(), Some((512, 1792)));
        // Never before the song's start, its length kept.
        rig.drag(400.0, 0.0);
        assert_eq!(rig.ends(), Some((0, 1280)));
        // An end drawn past the other one: they change places.
        rig.drag(100.0, 100.0 + 480.0);
        assert_eq!(rig.ends(), Some((1280, 1920)));
        assert_eq!(rig.menu, None);
        assert!(!rig.band.busy());
    }

    #[test]
    fn an_empty_row_takes_a_drag_and_a_tap_for_a_new_loop_and_a_tap_on_the_loop_opens_its_menu() {
        let mut rig = Rig::new(None);
        rig.drag(100.0 + 128.0, 100.0 + 320.0);
        assert_eq!(rig.ends(), Some((512, 1280)));
        rig.button(324.0, true);
        rig.button(324.0, false);
        assert_eq!(rig.menu, Some(pos2(324.0, 13.0)));
        assert_eq!(rig.ends(), Some((512, 1280)));
        let mut rig = Rig::new(None);
        rig.frame(vec![]);
        rig.button(100.0 + 140.0, true);
        rig.button(100.0 + 140.0, false);
        assert_eq!(rig.ends(), Some((512, 512 + 4 * 512)));
    }

    #[test]
    fn a_short_loop_can_still_be_held_in_its_middle() {
        let row = BandRow {
            rect: ROW,
            axis: TimeAxis {
                origin: 100.0,
                beat_w: 32.0,
            },
            grid: None,
            sig: SIG,
            tap: None,
            named: false,
            range: Some(TimeRange { start: 0, end: 128 }),
            ink: Color32::GREEN,
        };
        let at = |x| part_at(&row, x, GRIP_TOUCH * U);
        assert_eq!(at(116.0), Part::Middle);
        assert_eq!((at(101.0), at(131.0)), (Part::Start, Part::End));
        assert_eq!((at(90.0), at(150.0)), (Part::Start, Part::End));
        assert_eq!(at(200.0), Part::New);
    }

    #[test]
    fn the_name_counts_bars_and_else_beats() {
        let of = |end| name(TimeRange { start: 0, end }, SIG);
        assert_eq!(of(512), "LOOP 1 bar");
        assert_eq!(of(1024), "LOOP 2 bars");
        assert_eq!(of(768), "LOOP 6 beats");
        assert_eq!(of(64), "LOOP 0.5 beats");
    }
}
