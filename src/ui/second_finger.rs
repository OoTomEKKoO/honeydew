//! Taps of a second finger (Tag 4): egui's pointer follows the first finger only, so while that finger holds a drag, a later
//! finger's touch reaches the widgets as an `Event::Touch` alone and presses nothing. This module recognises such a finger's
//! tap (down and up within [`TAP_S`], moved no further than egui's click distance) so that the controls that matter while a
//! hand is busy (the transport's buttons) can take it as a click ([`tapped`]). A tap by the first finger is the pointer's own
//! click and is not counted here.
//!
//! [`track`] runs once per frame, first in the app's update; [`tapped`] answers for any rect afterwards.

use eframe::egui::{Context, Event, Id, Pos2, Rect, TouchPhase};

/// The longest touch that still counts as a tap (seconds).
const TAP_S: f64 = 0.45;

/// The fingers as the last [`track`] left them, and the taps it found.
#[derive(Clone, Debug, Default)]
struct Fingers {
    /// The finger egui's pointer follows: the first one down while none was.
    primary: Option<u64>,
    /// The later fingers down now: id, when and where they went down.
    others: Vec<(u64, f64, Pos2)>,
    /// The taps of later fingers this frame, where they lifted.
    taps: Vec<Pos2>,
}

fn id() -> Id {
    Id::new("second_finger")
}

/// One frame of touch events: updates which fingers are down and which later fingers just tapped.
pub fn track(ctx: &Context) {
    let mut f = ctx
        .data(|d| d.get_temp::<Fingers>(id()))
        .unwrap_or_default();
    f.taps.clear();
    let click = ctx.options(|o| o.input_options.max_click_dist);
    let (events, time, lost) = ctx.input(|i| (i.events.clone(), i.time, crate::ui::focus_lost(i)));
    if lost {
        f = Fingers::default();
    }
    for event in events {
        let Event::Touch { id, phase, pos, .. } = event else {
            continue;
        };
        let id = id.0;
        match phase {
            TouchPhase::Start if f.primary.is_none() => f.primary = Some(id),
            TouchPhase::Start => f.others.push((id, time, pos)),
            TouchPhase::Move => {
                // A finger that wandered is a drag, not a tap.
                f.others
                    .retain(|&(i, _, from)| i != id || from.distance(pos) <= click);
            }
            TouchPhase::End | TouchPhase::Cancel if f.primary == Some(id) => {
                (f.primary, f.others) = (None, Vec::new());
            }
            TouchPhase::End | TouchPhase::Cancel => {
                if let Some(at) = f.others.iter().position(|o| o.0 == id) {
                    let (_, since, from) = f.others.remove(at);
                    if phase == TouchPhase::End
                        && time - since <= TAP_S
                        && from.distance(pos) <= click
                    {
                        f.taps.push(pos);
                    }
                }
            }
        }
    }
    ctx.data_mut(|d| d.insert_temp(id(), f));
}

/// A later finger tapped inside `rect` this frame.
pub fn tapped(ctx: &Context, rect: Rect) -> bool {
    ctx.data(|d| d.get_temp::<Fingers>(id()))
        .is_some_and(|f| f.taps.iter().any(|p| rect.contains(*p)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{RawInput, TouchDeviceId, TouchId, pos2, vec2};

    fn touch(finger: u64, phase: TouchPhase, pos: Pos2) -> Event {
        Event::Touch {
            device_id: TouchDeviceId(0),
            id: TouchId(finger),
            phase,
            pos,
            force: None,
        }
    }

    /// Runs one frame at `time` with `events`; whether the rect was tapped.
    fn frame(ctx: &Context, time: f64, events: Vec<Event>, rect: Rect) -> bool {
        let raw = RawInput {
            time: Some(time),
            events,
            ..Default::default()
        };
        let mut hit = false;
        let _ = ctx.run(raw, |ctx| {
            track(ctx);
            hit = tapped(ctx, rect);
        });
        hit
    }

    #[test]
    fn a_later_finger_taps_while_the_first_holds_but_the_first_fingers_own_tap_is_not_counted() {
        let ctx = Context::default();
        let button = Rect::from_min_size(pos2(100.0, 100.0), vec2(50.0, 50.0));
        let at = pos2(120.0, 120.0);
        // The first finger goes down far away and stays.
        assert!(!frame(
            &ctx,
            0.0,
            vec![touch(1, TouchPhase::Start, pos2(500.0, 500.0))],
            button
        ));
        // The second taps the button: down, then up 0.1 s later.
        assert!(!frame(
            &ctx,
            1.0,
            vec![touch(2, TouchPhase::Start, at)],
            button
        ));
        assert!(frame(
            &ctx,
            1.1,
            vec![touch(2, TouchPhase::End, at)],
            button
        ));
        // Only that frame.
        assert!(!frame(&ctx, 1.2, vec![], button));
        // A tap elsewhere is none for this rect, a slow press and a wander are no taps.
        let far = pos2(300.0, 300.0);
        assert!(!frame(
            &ctx,
            2.0,
            vec![touch(3, TouchPhase::Start, far)],
            button
        ));
        assert!(!frame(
            &ctx,
            2.1,
            vec![touch(3, TouchPhase::End, far)],
            button
        ));
        assert!(!frame(
            &ctx,
            3.0,
            vec![touch(4, TouchPhase::Start, at)],
            button
        ));
        assert!(!frame(
            &ctx,
            4.0,
            vec![touch(4, TouchPhase::End, at)],
            button
        ));
        assert!(!frame(
            &ctx,
            5.0,
            vec![touch(5, TouchPhase::Start, at)],
            button
        ));
        assert!(!frame(
            &ctx,
            5.05,
            vec![touch(5, TouchPhase::Move, at + vec2(80.0, 0.0))],
            button
        ));
        assert!(!frame(
            &ctx,
            5.1,
            vec![touch(5, TouchPhase::End, at + vec2(80.0, 0.0))],
            button
        ));
        // The first finger lifts; a lone finger's tap is the pointer's own click, not a second finger's.
        assert!(!frame(
            &ctx,
            6.0,
            vec![touch(1, TouchPhase::End, pos2(500.0, 500.0))],
            button
        ));
        assert!(!frame(
            &ctx,
            7.0,
            vec![touch(6, TouchPhase::Start, at)],
            button
        ));
        assert!(!frame(
            &ctx,
            7.1,
            vec![touch(6, TouchPhase::End, at)],
            button
        ));
    }
}
