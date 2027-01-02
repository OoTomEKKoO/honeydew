//! Holding a handle still zooms in on it (owner): a marker, a cut or a fade that is
//! held for [`HOLD_S`] is set finely, in a picture that shows [`SHOWN_S`] of the sound. The handle stays where it is on the
//! screen, under the finger. [`BACK_S`] after it is let go the view returns to exactly what it was; a finger that takes
//! a handle again before that keeps it close.

use eframe::egui::{Context, Rect};

use super::View;
use crate::haptics;

pub(super) const HOLD_S: f64 = 0.6;
pub(super) const BACK_S: f64 = 0.4;
/// How long the zoom itself takes, and how much of the sound it ends at, in seconds.
pub(super) const ZOOM_S: f64 = 0.3;
const SHOWN_S: f64 = 0.22;
/// Less than this much closer is not worth a zoom.
const LEAST: f32 = 1.4;

/// What a finger does with the handles in this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Finger {
    /// It holds one, or anything else on the grid.
    pub down: bool,
    /// The handle it holds and has not moved yet: its x.
    pub still: Option<f32>,
}

#[derive(Clone, Copy, Debug)]
struct Trip {
    from: View,
    to: View,
    since: f64,
}

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Fine {
    /// The view it returns to, while it is close.
    home: Option<View>,
    trip: Option<Trip>,
    still: Option<f64>,
    left: Option<f64>,
}

impl Fine {
    /// The view it goes back to.
    pub fn home(&self) -> Option<View> {
        self.home
    }

    /// It is on its way in: the finger's handle waits.
    pub fn moving(&self) -> bool {
        self.trip.is_some() && self.left.is_none()
    }

    /// The user chose another view: that one stays.
    pub fn drop(&mut self) {
        *self = Self::default();
    }

    /// The view of this frame, from `view`; `beats_s`: beats a second, `limits`: the beat widths the zoom allows.
    /// Whether the zoom in began just now is the second value.
    pub fn step(
        &mut self,
        ctx: &Context,
        view: View,
        finger: Finger,
        (grid, beats_s, limits): (Rect, f64, [f32; 2]),
    ) -> (View, bool) {
        let now = ctx.input(|i| i.time);
        let mut began = false;
        self.still = finger.still.map(|_| self.still.unwrap_or(now));
        if finger.down {
            if self.left.take().is_some() {
                // Taken again: it stays as close as it is now.
                self.trip = None;
            }
        } else if self.home.is_some() {
            self.left.get_or_insert(now);
        }
        let near = (f64::from(grid.width()) / (SHOWN_S * beats_s)) as f32;
        let near = near.clamp(limits[0], limits[1]);
        if let (Some(x), Some(since), None) = (finger.still, self.still, self.home)
            && near > LEAST * view.beat_w
        {
            if now - since >= HOLD_S {
                let off = f64::from(x - grid.left());
                let left = view.left + off / f64::from(view.beat_w) - off / f64::from(near);
                let to = View {
                    left: left.max(0.0),
                    beat_w: near,
                    ..view
                };
                self.home = Some(view);
                self.trip = Some(Trip {
                    from: view,
                    to,
                    since: now,
                });
                haptics::strong(ctx);
                began = true;
            } else {
                ctx.request_repaint();
            }
        }
        if let (Some(home), Some(left), None) = (self.home, self.left, self.trip) {
            if now - left >= BACK_S {
                self.trip = Some(Trip {
                    from: view,
                    to: home,
                    since: now,
                });
            } else {
                ctx.request_repaint();
            }
        }
        let Some(trip) = self.trip else {
            return (view, began);
        };
        ctx.request_repaint();
        let t = ((now - trip.since) / ZOOM_S).clamp(0.0, 1.0);
        if t >= 1.0 {
            self.trip = None;
            if self.left.is_some() {
                self.drop();
            }
            return (trip.to, began);
        }
        (between(trip.from, trip.to, t), began)
    }
}

/// How much of the width the slice in focus has: beside it a piece of its neighbours is seen.
const SHARE: f64 = 0.7;

/// The slice in focus ([`super::Tools::aim`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Aim {
    /// The view goes to it where this changes: its place in the row, how many there are, the take.
    pub key: (usize, usize, Option<usize>),
    /// From where to where it lies, left to right, in shares of the clip.
    pub place: (f64, f64),
    /// As it is written on it.
    pub number: usize,
}

/// The view close to one slice, and the one from before it, which it goes back to.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Near {
    home: Option<View>,
    key: Option<(usize, usize, Option<usize>)>,
    trip: Option<Trip>,
    /// How far the neighbours have stepped back, 0 … 1.
    dark: f32,
}

impl Near {
    pub fn home(&self) -> Option<View> {
        self.home
    }

    pub fn dark(&self) -> f32 {
        self.dark
    }

    /// The user's fingers took the view: it stays where they leave it, and the way back is still to the one from before.
    pub fn stay(&mut self) {
        self.trip = None;
    }

    /// The view of this frame, from `view`, with the slice `aim` in focus in a clip of `beats`; `settled`: the view to come
    /// back to, where `view` is only a closer look for now.
    pub fn step(
        &mut self,
        ctx: &Context,
        view: View,
        settled: Option<View>,
        aim: Option<(Aim, f64)>,
        (grid, limits): (Rect, [f32; 2]),
    ) -> View {
        let now = ctx.input(|i| i.time);
        let to = match aim {
            Some((aim, beats)) if self.key != Some(aim.key) => {
                self.home.get_or_insert(settled.unwrap_or(view));
                self.key = Some(aim.key);
                let (a, b) = (aim.place.0 * beats, aim.place.1 * beats);
                let width = f64::from(grid.width());
                let beat_w =
                    ((SHARE * width / (b - a).max(1e-9)) as f32).clamp(limits[0], limits[1]);
                let left = 0.5 * (a + b) - 0.5 * width / f64::from(beat_w);
                Some(View {
                    left: left.max(0.0),
                    beat_w,
                    ..view
                })
            }
            None if self.key.take().is_some() => self.home.take(),
            _ => None,
        };
        if let Some(to) = to {
            self.trip = Some(Trip {
                from: view,
                to,
                since: now,
            });
        }
        let goal = f32::from(u8::from(aim.is_some()));
        let by = (crate::ui::anim::frame_dt(ctx) / ZOOM_S as f32).min(1.0);
        self.dark += (goal - self.dark).clamp(-by, by);
        if self.dark != goal {
            ctx.request_repaint();
        }
        let Some(trip) = self.trip else {
            return view;
        };
        ctx.request_repaint();
        let t = ((now - trip.since) / ZOOM_S).clamp(0.0, 1.0);
        if t >= 1.0 {
            self.trip = None;
            return trip.to;
        }
        between(trip.from, trip.to, t)
    }
}

/// The view at the share `t` of the way: the zoom runs evenly to the eye, and one place of the picture stands still.
fn between(a: View, b: View, t: f64) -> View {
    let t = t * t * (3.0 - 2.0 * t);
    let (wa, wb) = (f64::from(a.beat_w), f64::from(b.beat_w));
    let w = wa * (wb / wa).powf(t);
    let share = match (1.0 / wb - 1.0 / wa).abs() > 1e-12 {
        true => (1.0 / w - 1.0 / wa) / (1.0 / wb - 1.0 / wa),
        false => t,
    };
    View {
        left: a.left + (b.left - a.left) * share,
        beat_w: w as f32,
        ..a
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{RawInput, pos2};

    #[test]
    fn a_held_handle_zooms_in_under_the_finger_and_back_to_the_very_view() {
        let ctx = Context::default();
        let grid = Rect::from_min_max(pos2(40.0, 0.0), pos2(840.0, 400.0));
        let home = View {
            left: 0.5,
            beat_w: 200.0,
            rows: [0.0, 127.0],
        };
        let (mut fine, mut view) = (Fine::default(), home);
        let x = |v: View, beat: f64| 40.0 + (beat - v.left) * f64::from(v.beat_w);
        let handle = x(home, 2.75) as f32;
        let mut now = 0.0;
        let mut run = |fine: &mut Fine, view: &mut View, finger: Finger, seconds: f64| {
            let end = now + seconds;
            while now < end {
                now += 1.0 / 60.0;
                let input = RawInput {
                    time: Some(now),
                    ..RawInput::default()
                };
                let _ = ctx.run(input, |ctx| {
                    *view = fine.step(ctx, *view, finger, (grid, 2.0, [1.0, 1e5])).0;
                });
                if finger.still.is_some() {
                    assert!((x(*view, 2.75) - f64::from(handle)).abs() < 0.1);
                }
            }
        };
        let hold = Finger {
            down: true,
            still: Some(handle),
        };
        run(&mut fine, &mut view, hold, 0.5);
        assert_eq!(view, home, "not yet");
        run(&mut fine, &mut view, hold, 0.6);
        assert!(view.beat_w > 5.0 * home.beat_w);
        let close = view;
        // Taken again at once it stays close, then it goes back to the very view.
        run(&mut fine, &mut view, Finger::default(), 0.3);
        let moved = Finger {
            down: true,
            still: None,
        };
        run(&mut fine, &mut view, moved, 2.0);
        assert_eq!(view, close);
        run(&mut fine, &mut view, Finger::default(), 1.6);
        assert_eq!(view, home);
        assert!(fine.home().is_none());
    }
}
