//! What `FLIP` makes of a slice beyond turning, repeating and tuning it (chosen by the owner out of sixteen listened to, 1.1.
//! and 2.1.): a few voices, each a plain read of a slice, as a tape is played. The clip's stretch does not touch them: they
//! are about speed themselves.

use std::sync::LazyLock;

use super::{ClipEdit, Slice, Span};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Shape {
    #[default]
    Plain,
    /// Repeats that gather pace, and come up as they go.
    Roll,
    /// Four repeats, each a step higher.
    Ladder,
    /// Three in the time of two: with the slice after it, whose place it takes.
    Triplet,
    /// The starts of four slices in its place.
    Micro,
    /// The next slice sucked in backwards before it comes.
    Suck,
    /// It runs down as a tape does.
    Stop,
    /// It gets going from standing still.
    SpinUp,
    /// It falls an octave on its way.
    Dive,
}

impl Shape {
    pub const ALL: [Self; 9] = [
        Self::Plain,
        Self::Roll,
        Self::Ladder,
        Self::Triplet,
        Self::Micro,
        Self::Suck,
        Self::Stop,
        Self::SpinUp,
        Self::Dive,
    ];

    /// What is written on the slice.
    pub fn name(self) -> &'static str {
        match self {
            Self::Plain => "",
            Self::Roll => "ROLL",
            Self::Ladder => "LADDER",
            Self::Triplet => "TRIPLET",
            Self::Micro => "MICRO",
            Self::Suck => "SUCK",
            Self::Stop => "STOP",
            Self::SpinUp => "SPIN UP",
            Self::Dive => "DIVE",
        }
    }

    /// Its byte in a file: its place in [`Self::ALL`], which only grows at its end.
    pub fn byte(self) -> u8 {
        Self::ALL.iter().position(|s| *s == self).unwrap_or(0) as u8
    }

    pub fn from_byte(byte: u8) -> Self {
        Self::ALL
            .get(usize::from(byte))
            .copied()
            .unwrap_or_default()
    }
}

/// How a voice moves through its source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Curve {
    Even,
    Stop,
    SpinUp,
    Dive,
}

/// How far a voice that falls an octave has come, at each 256th of its time.
static DIVE: LazyLock<[f64; 257]> = LazyLock::new(|| {
    let speed = |t: f64| (-t.powf(1.4)).exp2();
    let mut way = [0.0; 257];
    for k in 1..257 {
        let (a, b) = ((k - 1) as f64 / 256.0, k as f64 / 256.0);
        way[k] = way[k - 1] + (speed(a) + 4.0 * speed(0.5 * (a + b)) + speed(b)) / 6.0 / 256.0;
    }
    way
});

impl Curve {
    /// How far it has come at the share `t` of its time, in shares of what it would play at full speed.
    pub(super) fn travel(self, t: f64) -> f64 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Self::Even => t,
            Self::Stop => t - t.powf(2.5) / 2.5,
            Self::SpinUp => {
                const UP: f64 = 0.62;
                match t < UP {
                    true => UP * (t / UP).powf(2.3) / 2.3,
                    false => UP / 2.3 + t - UP,
                }
            }
            Self::Dive => {
                let k = ((t * 256.0) as usize).min(255);
                DIVE[k] + (DIVE[k + 1] - DIVE[k]) * (t * 256.0 - k as f64)
            }
        }
    }
}

/// Which way a voice reads its slice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Way {
    On,
    /// Backwards from the slice's end.
    Back,
    /// Backwards, so that it arrives at the slice's start.
    Into,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Swell {
    Flat(f32),
    /// The slice itself, giving way to what is sucked in.
    Yield,
    Suck,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Voice {
    /// Where it plays and how long, in shares of the clip.
    pub(super) at: f64,
    pub(super) len: f64,
    /// The slice it reads, by its place in the list.
    pub(super) slice: usize,
    pub(super) rate: f64,
    pub(super) way: Way,
    pub(super) curve: Curve,
    swell: Swell,
}

impl Voice {
    /// Its level at the share `t` of its time.
    pub(super) fn gain(&self, t: f64) -> f32 {
        let t = t as f32;
        match self.swell {
            Swell::Flat(g) => g,
            Swell::Yield => (1.6 * (1.0 - t)).clamp(0.0, 1.0),
            Swell::Suck => 0.9 * t * t,
        }
    }

    /// As parts of the clip `edit`, for drawing: a curve in a few straight ones. `s` and `index`: the slice it is on.
    pub(super) fn draw(&self, edit: &ClipEdit, s: &Slice, index: usize, spans: &mut Vec<Span>) {
        // Of the two of a SUCK, each is seen where it is the louder.
        let (a, b) = match self.swell {
            Swell::Flat(_) => (0.0, 1.0),
            Swell::Yield => (0.0, 0.6),
            Swell::Suck => (0.6, 1.0),
        };
        let parts = if self.curve == Curve::Even && (a, b) == (0.0, 1.0) {
            1
        } else {
            8
        };
        let own = edit.slices.get(self.slice).unwrap_or(s);
        let (lo, hi) = (edit.warped(own.start), edit.warped(own.end));
        let src = |t: f64| {
            let way = self.curve.travel(t) * self.len * self.rate;
            let x = match self.way {
                Way::On => lo + way,
                Way::Back => hi - way,
                Way::Into => lo + self.len * self.rate - way,
            };
            (edit.unwarped(x.clamp(lo, hi)), (lo..=hi).contains(&x))
        };
        let gain = if s.mute { 0.0 } else { s.gain };
        for k in 0..parts {
            let t = |k: usize| a + (b - a) * k as f64 / parts as f64;
            let (t0, t1) = (t(k), t(k + 1));
            let ((x0, _), (x1, there)) = (src(t0), src(t1));
            let level = match there || x0 != x1 {
                true => gain * self.gain(0.5 * (t0 + t1)),
                false => 0.0,
            };
            spans.push(Span {
                out: (self.at + t0 * self.len, self.at + t1 * self.len),
                src: (x0, x1),
                level: (level, level),
                ringing: (level, (0.0, 1.0), 1.0),
                slice: index,
            });
        }
    }
}

/// What plays in a slice's place instead of it.
pub(super) struct Figure {
    pub(super) voices: Vec<Voice>,
    /// Its place, over which it rings and fades.
    pub(super) place: (f64, f64),
}

/// The figure of each slice, `None` for one that plays as it is.
pub(super) fn figures(slices: &[Slice], places: &[(f64, f64)]) -> Vec<Option<Figure>> {
    let n = slices.len();
    let mut all: Vec<Option<Figure>> = Vec::with_capacity(n);
    for (i, s) in slices.iter().enumerate() {
        // A TRIPLET before it has its place.
        if i > 0
            && slices[i - 1].shape == Shape::Triplet
            && all[i - 1].as_ref().is_some_and(|f| !f.voices.is_empty())
        {
            all.push(Some(Figure {
                voices: Vec::new(),
                place: places[i],
            }));
            continue;
        }
        let (at, end) = places[i];
        let whole = end - at;
        let voice = |from: f64, len: f64, slice: usize| Voice {
            at: at + from * whole,
            len: len * whole,
            slice,
            rate: 1.0,
            way: if s.reverse { Way::Back } else { Way::On },
            curve: Curve::Even,
            swell: Swell::Flat(1.0),
        };
        let mut place = places[i];
        let run = |curve: Curve| {
            vec![Voice {
                curve,
                ..voice(0.0, 1.0, i)
            }]
        };
        let voices = match s.shape {
            Shape::Plain => {
                all.push(None);
                continue;
            }
            Shape::Roll => [
                (0.0, 0.25, 0.6),
                (0.25, 0.25, 0.7),
                (0.5, 0.125, 0.75),
                (0.625, 0.125, 0.82),
                (0.75, 0.125, 0.9),
                (0.875, 0.125, 1.0),
            ]
            .map(|(from, len, gain)| Voice {
                swell: Swell::Flat(gain),
                ..voice(from, len, i)
            })
            .to_vec(),
            Shape::Ladder => [0.0f64, 3.0, 7.0, 12.0]
                .iter()
                .enumerate()
                .map(|(k, up)| Voice {
                    rate: (up / 12.0).exp2(),
                    ..voice(0.25 * k as f64, 0.25, i)
                })
                .collect(),
            Shape::Triplet => {
                // The last slice has none after it: three in its own time.
                let both = match places.get(i + 1) {
                    Some(next) => {
                        place.1 = next.1;
                        (next.1 - at) / whole
                    }
                    None => 1.0,
                };
                (0..3)
                    .map(|k| {
                        let of = if k == 2 && i + 1 < n { i + 1 } else { i };
                        voice(both * f64::from(k) / 3.0, both / 3.0, of)
                    })
                    .collect()
            }
            Shape::Micro => [0, 5, 2, 7]
                .iter()
                .enumerate()
                .map(|(k, far)| voice(0.25 * k as f64, 0.25, (i + far) % n))
                .collect(),
            Shape::Suck => vec![
                Voice {
                    swell: Swell::Yield,
                    ..voice(0.0, 1.0, i)
                },
                Voice {
                    way: Way::Into,
                    swell: Swell::Suck,
                    ..voice(0.0, 1.0, (i + 1) % n)
                },
            ],
            Shape::Stop => run(Curve::Stop),
            Shape::SpinUp => run(Curve::SpinUp),
            Shape::Dive => run(Curve::Dive),
        };
        all.push(Some(Figure { voices, place }));
    }
    all
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use super::*;

    /// Four slices of a steady tone, each at a pitch of its own.
    fn tones() -> (SampleData, ClipEdit) {
        let n = 40_000;
        let left: Vec<f32> = (0..n)
            .map(|i| {
                let hz = [200.0, 300.0, 400.0, 500.0][i * 4 / n];
                0.5 * (i as f32 * hz / 40_000.0 * std::f32::consts::TAU).sin()
            })
            .collect();
        let sample = SampleData {
            sample_rate: 40_000,
            left: left.into(),
            ..SampleData::default()
        };
        let edit = ClipEdit {
            slices: (0..4)
                .map(|k| Slice::new(f64::from(k) / 4.0, f64::from(k + 1) / 4.0))
                .collect(),
            ..ClipEdit::default()
        };
        (sample, edit)
    }

    fn play(s: &SampleData, edit: &ClipEdit, frames: usize, step: usize) -> Vec<f32> {
        let mut r = Render::new(s, edit, frames, 0.0);
        let mut out = Vec::new();
        while out.len() < frames {
            out.extend(r.upto(out.len() + step).0);
        }
        assert_eq!(out.len(), frames);
        out
    }

    /// How often it goes through zero upwards: its pitch.
    fn turns(x: &[f32]) -> usize {
        x.windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0).count()
    }

    #[test]
    fn every_shape_stays_in_its_place_and_clicks_nowhere() {
        let (s, plain) = tones();
        let was = play(&s, &plain, 40_000, 1000);
        for shape in Shape::ALL {
            for (mode, reverse) in [(WarpMode::Tones, false), (WarpMode::Repitch, true)] {
                let mut edit = plain.clone();
                edit.mode = mode;
                (edit.slices[1].shape, edit.slices[1].reverse) = (shape, reverse);
                let out = play(&s, &edit, 40_000, 1000);
                assert_eq!(out, play(&s, &edit, 40_000, 7777), "{shape:?} in any steps");
                assert!(
                    out.iter().all(|v| v.is_finite() && v.abs() < 1.1),
                    "{shape:?}"
                );
                let jump = out
                    .windows(2)
                    .fold(0.0f32, |m, w| m.max((w[1] - w[0]).abs()));
                assert!(jump < 0.1, "{shape:?}: {jump}");
                let same = |r: std::ops::Range<usize>| {
                    out[r.clone()]
                        .iter()
                        .zip(&was[r])
                        .all(|(a, b)| (a - b).abs() < 1e-4)
                };
                assert!(same(0..9_800), "{shape:?} before it");
                if shape != Shape::Triplet {
                    assert!(same(20_200..40_000), "{shape:?} after it");
                }
                assert_eq!(
                    shape == Shape::Plain && !reverse,
                    same(10_200..19_800),
                    "{shape:?}"
                );
                // Drawn from its start to its end, without a hole.
                let spans = edit.spans();
                let holes = spans
                    .windows(2)
                    .filter(|w| (w[0].out.1 - w[1].out.0).abs() > 1e-9);
                assert_eq!(holes.count(), 0, "{shape:?}");
                assert!((spans.last().unwrap().out.1 - 1.0).abs() < 1e-9);
            }
        }
    }

    #[test]
    fn shapes_move_the_pitch_as_their_names_say() {
        let (s, plain) = tones();
        let of = |shape| {
            let mut edit = plain.clone();
            edit.slices[1].shape = shape;
            let out = play(&s, &edit, 40_000, 1000);
            let part = |a: usize, b: usize| turns(&out[10_000 + a..10_000 + b]);
            [
                part(0, 2500),
                part(2500, 5000),
                part(5000, 7500),
                part(7500, 10_000),
            ]
        };
        let [a, .., d] = of(Shape::Stop);
        assert!(a > 2 * d, "stop {a} {d}");
        let [a, .., d] = of(Shape::SpinUp);
        assert!(d > 2 * a, "spin up {a} {d}");
        let [a, .., d] = of(Shape::Dive);
        assert!(a > d + 5 && d >= 9, "dive {a} {d}");
        let [a, b, c, d] = of(Shape::Ladder);
        assert!(a < b && b < c && c < d, "ladder {a} {b} {c} {d}");
    }

    #[test]
    fn bytes_go_there_and_back() {
        for shape in Shape::ALL {
            assert_eq!(Shape::from_byte(shape.byte()), shape);
        }
        assert_eq!(Shape::from_byte(200), Shape::Plain);
    }
}
