//! Non-destructive fades of an audio clip, written as ramps in its Level envelope (`Envelope(0)`, the clip's `VOL`
//! lane) so the audio engine needs nothing new: a fade-in is a point of value 0 at the start of the clip's window
//! and a point of the plateau value a fade later; a fade-out mirrors it at the end.
//!
//! The clip's window on its content is `offset_beats .. offset_beats + visible length` (a slice of a longer sample
//! plays only its part, so its fades sit at its part's edges), clamped to the loop. A ramp is recognised from the
//! points alone: the first point in the window at the window's start with value 0 followed by a higher one, the last
//! at its end with value 0 preceded by a higher one. Everything between stays what the user drew.

use super::points::{Point, PointKey, points, set_points};
use super::{Clip, PPQ};

/// The envelope the fades live in: the clip's Level.
const LEVEL: PointKey = PointKey::Envelope(0);

impl Clip {
    /// Its window on its content, in content ticks: (start, end), the end clamped to the loop.
    pub fn window(&self) -> Option<(u32, u32)> {
        let loop_end = self.loop_ticks()?;
        let start = (self.offset_beats * f64::from(PPQ)).round().max(0.0);
        let end = (start + self.visible_ticks()).min(loop_end);
        (end > start).then_some((start as u32, end as u32))
    }

    /// The fade-in and fade-out lengths in ticks (0: none).
    pub fn fades(&self) -> (u32, u32) {
        let Some((ws, we)) = self.window() else {
            return (0, 0);
        };
        let pts: Vec<Point> = points(self, LEVEL)
            .into_iter()
            .filter(|p| (ws..=we).contains(&p.tick))
            .collect();
        let fade_in = match pts.as_slice() {
            [a, b, ..] if a.tick == ws && a.value == 0 && b.value > 0 => b.tick - ws,
            _ => 0,
        };
        let fade_out = match pts.as_slice() {
            [.., a, b] if b.tick == we && b.value == 0 && a.value > 0 => we - a.tick,
            _ => 0,
        };
        (fade_in, fade_out)
    }

    /// Makes the fades `fade_in` and `fade_out` ticks long (clamped so that together they fit the window), keeping
    /// any other Level points; `plateau` is the Level value (u16) held between them when no other point says.
    pub fn set_fades(&mut self, plateau: u16, fade_in: u32, fade_out: u32) {
        let Some((ws, we)) = self.window() else {
            return;
        };
        let (old_in, old_out) = self.fades();
        let all = points(self, LEVEL);
        let inside = |p: &Point| (ws..=we).contains(&p.tick);
        // The window's own points without its ramps: those stay.
        let mut inner: Vec<Point> = all.iter().copied().filter(inside).collect();
        // A ramp is its two points (the one at the window's edge and the one a fade away).
        if old_out > 0 {
            inner.truncate(inner.len().saturating_sub(2));
        }
        if old_in > 0 {
            inner.drain(..inner.len().min(2));
        }
        let mut outer: Vec<Point> = all.iter().copied().filter(|p| !inside(p)).collect();
        let span = we - ws;
        let fade_in = fade_in.min(span);
        let fade_out = fade_out.min(span - fade_in);
        // Between the ramps the first and last inner point's values hold, else the plateau.
        let (first, last) = match (inner.first(), inner.last()) {
            (Some(a), Some(b)) => (a.value, b.value),
            _ => (plateau, plateau),
        };
        let mut window_points = Vec::new();
        if fade_in > 0 {
            window_points.push(Point {
                tick: ws,
                value: 0,
                ..Default::default()
            });
            if inner.first().is_none_or(|p| p.tick > ws + fade_in) {
                window_points.push(Point {
                    tick: ws + fade_in,
                    value: first,
                    ..Default::default()
                });
            }
        }
        window_points.extend(
            inner
                .iter()
                .copied()
                .filter(|p| p.tick >= ws + fade_in && (fade_out == 0 || p.tick <= we - fade_out)),
        );
        if fade_out > 0 {
            if inner.last().is_none_or(|p| p.tick < we - fade_out) {
                window_points.push(Point {
                    tick: we - fade_out,
                    value: last,
                    ..Default::default()
                });
            }
            window_points.push(Point {
                tick: we,
                value: 0,
                ..Default::default()
            });
        }
        // No fades and nothing left of the window's points: the envelope of the window is gone, as it was.
        outer.extend(window_points);
        outer.sort_by_key(|p| p.tick);
        set_points(self, LEVEL, outer);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::song::{Lane, LaneKind};

    fn audio_clip() -> Clip {
        let mut lane = Lane::new(LaneKind::Audio);
        let clip = lane.add_clip(0, 4.0);
        clip.visible_len_beats = 4.0;
        clip.clone()
    }

    #[test]
    fn fades_are_ramps_in_the_level_envelope_and_read_back() {
        let mut clip = audio_clip();
        assert_eq!(clip.fades(), (0, 0));
        clip.set_fades(60000, 64, 128);
        assert_eq!(clip.fades(), (64, 128));
        let pts = points(&clip, LEVEL);
        assert_eq!(pts.len(), 4);
        assert_eq!((pts[0].tick, pts[0].value), (0, 0));
        assert_eq!((pts[1].tick, pts[1].value), (64, 60000));
        assert_eq!(pts[3].value, 0);
        // Changing and removing them leaves nothing behind.
        clip.set_fades(60000, 32, 0);
        assert_eq!(clip.fades(), (32, 0));
        clip.set_fades(60000, 0, 0);
        assert_eq!(clip.fades(), (0, 0));
        assert!(points(&clip, LEVEL).is_empty());
    }

    #[test]
    fn a_users_level_points_stay_between_the_ramps() {
        let mut clip = audio_clip();
        set_points(
            &mut clip,
            LEVEL,
            vec![
                Point {
                    tick: 100,
                    value: 40000,
                    ..Default::default()
                },
                Point {
                    tick: 300,
                    value: 20000,
                    ..Default::default()
                },
            ],
        );
        clip.set_fades(65535, 50, 50);
        assert_eq!(clip.fades(), (50, 50));
        let pts = points(&clip, LEVEL);
        assert!(pts.iter().any(|p| p.tick == 100 && p.value == 40000));
        assert!(pts.iter().any(|p| p.tick == 300 && p.value == 20000));
        clip.set_fades(65535, 0, 0);
        let pts = points(&clip, LEVEL);
        assert_eq!(pts.len(), 2);
    }

    #[test]
    fn a_slice_of_a_longer_sample_fades_at_its_own_window_edges() {
        let mut clip = audio_clip();
        clip.offset_beats = 1.0;
        clip.visible_len_beats = 1.0;
        clip.set_fades(50000, 10, 10);
        let (ws, we) = (u32::from(PPQ as u16), 2 * u32::from(PPQ as u16));
        let pts = points(&clip, LEVEL);
        assert_eq!(pts.first().map(|p| p.tick), Some(ws));
        assert_eq!(pts.last().map(|p| p.tick), Some(we));
        assert_eq!(clip.fades(), (10, 10));
    }
}
