//! Several fingers at once (owner, 29.12.: "while I hold a key everything else is dead"). egui knows one pointer, the
//! first finger's, and takes any second finger for a pinch. Here, before egui reads its input:
//!
//! - a finger on a control that reads its own touches ([`crate::ui::fingers`]: keys, pads, knobs, the machines' displays)
//!   is no part of a pinch: it gets a touch device of its own, so `multi_touch` sees only the fingers that are free;
//! - while such a finger holds the pointer and another one goes down on something else, the pointer goes over to that one:
//!   buttons, clips and lists work under it as they always do, and the first control goes on by its own touches.

use eframe::egui::{
    Context, Event, Id, Modifiers, PointerButton, Pos2, RawInput, TouchDeviceId, TouchId,
    TouchPhase, ahash::HashMap, pos2,
};

/// The first of the devices given to single fingers.
const OWN: u64 = 0x4841_4e44_0000;

#[derive(Clone, Copy, Debug)]
struct Down {
    id: TouchId,
    /// The device it was given, if it is on a control that reads it.
    own: Option<TouchDeviceId>,
    /// That control.
    on: Option<Id>,
}

#[derive(Clone, Default)]
struct Hands {
    down: Vec<Down>,
    /// The finger egui's backend has for the pointer (the first one down), and the one the app has.
    backend: Option<TouchId>,
    pointer: Option<TouchId>,
    /// The controls the fingers went down on in this frame.
    pressed: Vec<Id>,
}

fn hands_id() -> Id {
    Id::new("hands")
}

fn readers_id() -> Id {
    Id::new("hands' readers")
}

/// The control `id` reads its fingers itself; said in every frame it does.
pub(super) fn reads(ctx: &Context, id: Id) {
    let pass = ctx.cumulative_pass_nr();
    ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<HashMap<Id, u64>>(readers_id())
            .insert(id, pass)
    });
}

fn pinched_id() -> Id {
    Id::new("hands' pinched")
}

/// Two fingers on the control `id`, which reads them itself, are a pinch too (a preset list's small keys); said as
/// [`reads`] is.
pub(super) fn pinches(ctx: &Context, id: Id) {
    let pass = ctx.cumulative_pass_nr();
    ctx.data_mut(|d| d.insert_temp(pinched_id(), (id, pass)));
}

/// Whether a finger went down on the control `id` in this frame that is not the pointer.
pub(crate) fn pressed(ctx: &Context, id: Id) -> bool {
    ctx.data(|d| {
        d.get_temp::<Hands>(hands_id())
            .is_some_and(|h| h.pressed.contains(&id))
    })
}

/// Sorts the frame's touches. Call it on the raw input, before the frame.
pub(crate) fn sort(ctx: &Context, raw: &mut RawInput) {
    let touched = raw.events.iter().any(|e| matches!(e, Event::Touch { .. }));
    let lost = (raw.events.iter()).any(|e| matches!(e, Event::WindowFocused(false)));
    let mut hands: Hands = ctx.data(|d| d.get_temp(hands_id())).unwrap_or_default();
    if !touched && !lost && hands.pressed.is_empty() && hands.pointer == hands.backend {
        return;
    }
    hands.pressed.clear();
    let pass = ctx.cumulative_pass_nr();
    let readers = ctx.data_mut(|d| {
        let all = d.get_temp_mut_or_default::<HashMap<Id, u64>>(readers_id());
        all.retain(|_, last| *last + 2 >= pass);
        all.clone()
    });
    let pinched = (ctx.data(|d| d.get_temp::<(Id, u64)>(pinched_id())))
        .filter(|(_, last)| *last + 2 >= pass)
        .map(|(id, _)| id);
    // The last mouse button event the backend sends is of the touch before it.
    let mut backends = hands.pointer == hands.backend;
    let mut out = Vec::with_capacity(raw.events.len() + 4);
    for event in raw.events.drain(..) {
        match event {
            Event::Touch {
                id,
                phase,
                pos,
                force,
                device_id,
            } => {
                let was = hands.down.iter().find(|d| d.id == id).copied();
                let mut on = was.and_then(|w| w.on);
                let own = match phase {
                    TouchPhase::Start => {
                        let top =
                            super::topmost_widget_at(ctx, pos).filter(|w| readers.contains_key(w));
                        hands.pressed.extend(top);
                        on = top;
                        // The other finger's device where the two of them pinch.
                        let beside = (hands.down.iter())
                            .find(|d| top.is_some() && top == pinched && d.on == top)
                            .and_then(|d| d.own);
                        beside.or(top.map(|_| free_device(&hands.down)))
                    }
                    _ => was.and_then(|w| w.own),
                };
                out.push(Event::Touch {
                    device_id: own.unwrap_or(device_id),
                    id,
                    phase,
                    pos,
                    force,
                });
                match phase {
                    TouchPhase::Start => {
                        let first = hands.backend.is_none();
                        if first {
                            hands.backend = Some(id);
                        }
                        let holder = hands
                            .pointer
                            .and_then(|p| hands.down.iter().find(|d| d.id == p));
                        let gives = match hands.pointer {
                            // The backend still has a finger that gave the pointer away, whose taker has lifted.
                            None => !first,
                            Some(_) => own.is_none() && holder.is_some_and(|h| h.own.is_some()),
                        };
                        backends = first && hands.pointer.is_none();
                        if backends {
                            hands.pointer = Some(id);
                        } else if gives {
                            if hands.pointer.is_some() {
                                // Far off, so that it is no tap of the control it leaves.
                                let off = pos2(-1.0e4, -1.0e4);
                                out.extend([Event::PointerMoved(off), button(off, false)]);
                            }
                            out.extend([Event::PointerMoved(pos), button(pos, true)]);
                            hands.pointer = Some(id);
                        }
                        hands.down.retain(|d| d.id != id);
                        hands.down.push(Down { id, own, on });
                    }
                    TouchPhase::Move => {
                        backends = hands.backend == Some(id) && hands.pointer == Some(id);
                        if !backends && hands.pointer == Some(id) {
                            out.push(Event::PointerMoved(pos));
                        }
                    }
                    TouchPhase::End | TouchPhase::Cancel => {
                        backends = hands.backend == Some(id) && hands.pointer == Some(id);
                        if !backends && hands.pointer == Some(id) {
                            out.push(button(pos, false));
                            out.push(Event::PointerGone);
                        }
                        hands.down.retain(|d| d.id != id);
                        for of in [&mut hands.backend, &mut hands.pointer] {
                            of.take_if(|f| *f == id);
                        }
                    }
                }
            }
            Event::PointerMoved(_) | Event::PointerGone | Event::MouseMoved(_) if !backends => {}
            Event::PointerButton {
                button: PointerButton::Primary,
                ..
            } if !backends => {}
            Event::WindowFocused(false) => {
                // The lifts may never come.
                hands = Hands::default();
                backends = true;
                out.push(event);
            }
            other => out.push(other),
        }
    }
    raw.events = out;
    ctx.data_mut(|d| d.insert_temp(hands_id(), hands));
}

/// The first device no finger that is down has.
fn free_device(down: &[Down]) -> TouchDeviceId {
    (OWN..)
        .map(TouchDeviceId)
        .find(|d| down.iter().all(|f| f.own != Some(*d)))
        .expect("fewer fingers than numbers")
}

fn button(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Rect, Sense, vec2};

    struct Rig {
        ctx: Context,
        backend: Option<u64>,
        /// Key fingers' steps, the button's clicks, the most fingers a pinch had.
        seen: (usize, usize, usize),
    }

    impl Rig {
        fn frame(&mut self, touches: &[(u64, TouchPhase, Pos2)]) {
            let mut raw = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 200.0))),
                ..Default::default()
            };
            for &(finger, phase, pos) in touches {
                raw.events.push(Event::Touch {
                    device_id: TouchDeviceId(1),
                    id: TouchId(finger),
                    phase,
                    pos,
                    force: None,
                });
                // As egui-winit does.
                if self.backend.is_none_or(|b| b == finger) {
                    self.backend = Some(finger).filter(|_| phase != TouchPhase::End);
                    raw.events.push(Event::PointerMoved(pos));
                    match phase {
                        TouchPhase::Start => raw.events.push(button(pos, true)),
                        TouchPhase::End => {
                            raw.events.extend([button(pos, false), Event::PointerGone])
                        }
                        _ => {}
                    }
                }
            }
            sort(&self.ctx, &mut raw);
            let seen = &mut self.seen;
            let _ = self.ctx.run(raw, |ctx| {
                eframe::egui::CentralPanel::default().show(ctx, |ui| {
                    let rect = |x: f32| Rect::from_min_size(pos2(x, 50.0), vec2(80.0, 80.0));
                    let key = Id::new("key");
                    ui.interact(rect(20.0), key, Sense::click_and_drag());
                    let steps = crate::ui::fingers(ui, key);
                    let down = |f: &&crate::ui::Finger| matches!(f, crate::ui::Finger::Down(..));
                    seen.0 += steps.iter().filter(down).count();
                    let tap = ui.interact(rect(150.0), Id::new("button"), Sense::click());
                    seen.1 += usize::from(tap.clicked());
                    let two = ui.input(|i| i.multi_touch().map_or(0, |t| t.num_touches));
                    seen.2 = seen.2.max(two);
                });
            });
        }
    }

    const KEY: Pos2 = pos2(50.0, 90.0);
    const BUTTON: Pos2 = pos2(190.0, 90.0);
    const FREE: Pos2 = pos2(300.0, 90.0);
    use TouchPhase::{End, Move, Start};

    fn rig() -> Rig {
        let mut rig = Rig {
            ctx: Context::default(),
            backend: None,
            seen: (0, 0, 0),
        };
        rig.frame(&[]);
        rig.frame(&[]);
        rig
    }

    #[test]
    fn a_held_key_leaves_the_pointer_to_the_next_finger() {
        let mut rig = rig();
        rig.frame(&[(1, Start, KEY)]);
        for _ in 0..3 {
            rig.frame(&[(2, Start, BUTTON)]);
            rig.frame(&[(1, Move, KEY)]);
            rig.frame(&[(2, End, BUTTON)]);
        }
        assert_eq!(rig.seen, (1, 3, 0), "key downs, clicks, pinch");
        // The key's finger lifts, the next first finger is the pointer again.
        rig.frame(&[(1, End, KEY)]);
        rig.frame(&[(3, Start, BUTTON)]);
        rig.frame(&[(3, End, BUTTON)]);
        assert_eq!(rig.seen, (1, 4, 0));
    }

    #[test]
    fn a_finger_on_a_key_is_no_part_of_a_pinch() {
        let mut rig = rig();
        rig.frame(&[(1, Start, KEY)]);
        rig.frame(&[(2, Start, FREE)]);
        rig.frame(&[(2, Move, FREE + vec2(9.0, 0.0))]);
        assert_eq!(rig.seen.2, 0);
        rig.frame(&[(3, Start, FREE - vec2(20.0, 0.0))]);
        rig.frame(&[(3, Move, FREE - vec2(30.0, 0.0))]);
        assert_eq!(rig.seen.2, 2);
    }
}
