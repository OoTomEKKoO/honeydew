//! Two or three sounds as one: who plays when is a plan, and the change from one to the next is a short blend. Everything is
//! rendered before it plays, in order into a [`Stream`] as a stretch is ([`Stretching`]); the audio thread plays the result
//! like any other sample and knows nothing of lanes.

use std::sync::Arc;

use crate::drums::{PadSample, STREAM_FRAMES, Stream, Stretching, level_gain};
use crate::sample::{MAX_FRAMES, SampleData, SampleMeta};

/// How long a blend from one lane to the next lasts, in seconds: short enough that the next one's attack is all there, long
/// enough that nothing clicks. It ends where the next one begins.
pub const BLEND: f64 = 0.008;

/// What a lane plays: its sound as it is, or a stretch that is rendered as far as the plan needs it.
pub enum Source {
    Whole(Arc<SampleData>),
    Filling(Box<Stretching>),
}

/// One lane: its sound, and how the clip plays it.
pub struct Lane {
    /// `None`: a sound that is missing. Its parts are silent.
    pub source: Option<Source>,
    /// Its speed as a ratio: twice as fast lasts half as long.
    pub speed: f64,
    pub reverse: bool,
    /// Its level and pan, normalised as a slot has them.
    pub level: f32,
    pub pan: f32,
}

impl Lane {
    /// Its frames and their rate.
    fn size(&self) -> Option<(usize, u32, bool)> {
        Some(match self.source.as_ref()? {
            Source::Whole(s) => (s.frames(), s.sample_rate, s.right.is_some()),
            Source::Filling(s) => {
                let stream = s.stream();
                (stream.frames(), stream.sample_rate, stream.stereo())
            }
        })
    }

    /// How many frames a sound of it lasts as the clip plays it.
    fn lasts(&self) -> usize {
        let frames = self.size().map_or(0.0, |s| s.0 as f64 / self.speed);
        (frames.ceil() as usize).min(MAX_FRAMES)
    }

    fn gains(&self) -> [f32; 2] {
        // The pads' pan: the other side fades, the near one stays.
        let (level, pan) = (level_gain(self.level), 2.0 * self.pan - 1.0);
        [level * (1.0 - pan.max(0.0)), level * (1.0 + pan.min(0.0))]
    }
}

/// How many frames the clip of `a` lasts, and whether in stereo with `others`: what a plan of them renders to.
pub fn size(lanes: &[Lane]) -> (usize, bool) {
    let stereo = |lane: &Lane| {
        let gains = lane.gains();
        lane.size().is_some_and(|s| s.2) || gains[0] != gains[1]
    };
    (
        lanes.first().map_or(0, Lane::lasts),
        lanes.iter().any(stereo),
    )
}

/// A part of the plan in frames, with the length of the blend into it.
struct Part {
    from: usize,
    to: usize,
    lane: usize,
    blend: usize,
}

/// A plan being rendered.
pub struct Composing {
    lanes: Vec<Lane>,
    parts: Vec<Part>,
    stream: Arc<Stream>,
}

impl Composing {
    /// `plan`: up to which share of the sound which lane plays. It lasts as long as the first lane does, at its rate.
    pub fn new(lanes: Vec<Lane>, plan: &[(f64, usize)]) -> Self {
        let (frames, stereo) = size(&lanes);
        let rate = lanes.first().and_then(Lane::size).map_or(48_000, |s| s.1);
        let mut parts: Vec<Part> = Vec::with_capacity(plan.len());
        let mut from = 0;
        for (k, &(end, lane)) in plan.iter().enumerate() {
            let to = match k + 1 == plan.len() {
                true => frames,
                false => ((end * frames as f64).round() as usize).clamp(from, frames),
            };
            if to > from {
                let before = parts.last().map_or(0, |p| p.to - p.from);
                let most = (BLEND * f64::from(rate)) as usize;
                let blend = most.min(before / 2).min((to - from) / 2);
                parts.push(Part {
                    from,
                    to,
                    lane,
                    blend,
                });
            }
            from = to;
        }
        Self {
            lanes,
            parts,
            stream: Arc::new(Stream::new(rate, frames, stereo)),
        }
    }

    pub fn stream(&self) -> &Arc<Stream> {
        &self.stream
    }

    /// Whether the first frames cost the same whatever the sounds' length: not when one that is still to be stretched
    /// plays from its end.
    pub fn quick(&self) -> bool {
        let last = self.parts.iter().take_while(|p| p.from < STREAM_FRAMES);
        !last.map(|p| &self.lanes[p.lane]).any(|lane| {
            lane.reverse && matches!(lane.source, Some(Source::Filling(ref s)) if s.stream().filled() < s.stream().frames())
        })
    }

    /// Renders the frames up to `upto` not written yet, and publishes them.
    pub fn fill(&mut self, upto: usize) {
        let (from, upto) = (self.stream.filled(), upto.min(self.stream.frames()));
        if from >= upto {
            return;
        }
        let mut out = [vec![0.0; upto - from], Vec::new()];
        if self.stream.stereo() {
            out[1] = vec![0.0; upto - from];
        }
        let rate = f64::from(self.stream.sample_rate);
        for (k, part) in self.parts.iter().enumerate() {
            // A lane comes in over the end of the part before it, and goes out over its own.
            let out_over = self.parts.get(k + 1).map_or(0, |next| next.blend);
            let (begin, end) = (part.from - part.blend, part.to);
            let (a, b) = (begin.max(from), end.min(upto));
            if a >= b {
                continue;
            }
            let Some(lane) = self.lanes.get_mut(part.lane) else {
                continue;
            };
            let (Some((frames, lane_rate, _)), gains) = (lane.size(), lane.gains()) else {
                continue;
            };
            if frames == 0 {
                continue;
            }
            let step = lane.speed * f64::from(lane_rate) / rate;
            let reverse = lane.reverse;
            let sound = match lane.source.as_mut() {
                Some(Source::Whole(s)) => PadSample::Whole(s.clone()),
                Some(Source::Filling(s)) => {
                    let need = (b as f64 * step) as usize + 2;
                    s.fill(if reverse { frames } else { need });
                    PadSample::Streaming(s.stream().clone())
                }
                None => continue,
            };
            let quarter = std::f32::consts::FRAC_PI_2;
            for o in a..b {
                let mut gain = 1.0;
                if o < part.from {
                    gain *= (quarter * (o - begin) as f32 / part.blend as f32).sin();
                }
                if o + out_over >= end {
                    gain *= (quarter * (o + out_over - end) as f32 / out_over as f32).cos();
                }
                // A lane shorter than the clip begins again.
                let pos = (o as f64 * step) % frames as f64;
                let (i, t) = (pos as usize, pos.fract() as f32);
                for (side, out) in out
                    .iter_mut()
                    .enumerate()
                    .filter(|(_, out)| !out.is_empty())
                {
                    let at = |i: usize| match frames.checked_sub(i + 1) {
                        Some(back) => sound.at(side, if reverse { back } else { i }),
                        None => 0.0,
                    };
                    let mut value = at(i);
                    if t > 0.0 {
                        value += (at(i + 1) - value) * t;
                    }
                    out[o - from] += gain * gains[side] * value;
                }
            }
        }
        let [left, right] = &out;
        (self.stream).push(left, (!right.is_empty()).then_some(right));
    }

    /// The whole sound: what is left of it rendered now. With each lane's stretch, whole too, for the next plan of them.
    pub fn finish(mut self) -> (SampleData, Vec<Option<SampleData>>) {
        while self.stream.filled() < self.stream.frames() {
            self.fill(self.stream.filled() + STREAM_FRAMES);
        }
        let stretches = self.lanes.into_iter().map(|lane| match lane.source {
            Some(Source::Filling(s)) => Some(s.finish()),
            _ => None,
        });
        let whole = self.stream.whole(SampleMeta::default());
        (whole, stretches.collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 48_000;

    fn tone(hz: f32, frames: usize, rate: u32, stereo: bool) -> Arc<SampleData> {
        let wave = |phase: f32| -> Arc<[f32]> {
            let at = |i: usize| (std::f32::consts::TAU * hz * i as f32 / rate as f32 + phase).sin();
            (0..frames).map(|i| 0.5 * at(i)).collect()
        };
        Arc::new(SampleData {
            sample_rate: rate,
            left: wave(0.7),
            right: stereo.then(|| wave(1.9)),
            meta: SampleMeta::default(),
        })
    }

    fn lane(sound: &Arc<SampleData>) -> Lane {
        Lane {
            source: Some(Source::Whole(sound.clone())),
            speed: 1.0,
            reverse: false,
            level: crate::drums::DEFAULTS[0],
            pan: 0.5,
        }
    }

    fn jump(data: &[f32]) -> f32 {
        let steps = data.windows(2).map(|w| (w[1] - w[0]).abs());
        steps.fold(0.0, f32::max)
    }

    /// Across its seams the sound jumps no further from one sample to the next than its lanes do by themselves: where two of
    /// them sound in a blend, no further than both at equal power.
    #[test]
    fn a_change_of_lanes_does_not_click() {
        let n = 48_000;
        let sounds = [
            tone(110.0, n, RATE, false),
            tone(173.0, n, RATE, true),
            tone(391.0, n, RATE, false),
        ];
        let plan: Vec<(f64, usize)> = (1..=23).map(|k| (k as f64 / 23.0, k % 3)).collect();
        let (out, _) = Composing::new(sounds.iter().map(lane).collect(), &plan).finish();
        assert_eq!((out.frames(), out.sample_rate), (n, RATE));
        // What both sounds do by themselves, and what coming and going in a blend adds: no step beyond it.
        let blend = 0.5 * std::f32::consts::FRAC_PI_2 * 2f32.sqrt() / (BLEND as f32 * RATE as f32);
        let own = jump(&sounds[1].left).hypot(jump(&sounds[2].left)) + blend;
        for side in [&out.left, out.right.as_ref().unwrap()] {
            assert!(jump(side) <= own, "{} {own}", jump(side));
            // Equally loud through the blends.
            let loud = side.iter().map(|x| x * x).sum::<f32>() / n as f32;
            assert!((loud - 0.125).abs() < 0.006, "{loud}");
        }
    }

    /// Where only A plays it is A, to the last bit, and in the middle of a part it is the lane alone.
    #[test]
    fn a_part_is_its_lane_untouched() {
        let (a, b) = (
            tone(110.0, 9_000, RATE, true),
            tone(200.0, 9_000, RATE, true),
        );
        let only = Composing::new(vec![lane(&a), lane(&b)], &[(1.0, 0)]);
        let (out, _) = only.finish();
        let near = |x: &[f32], y: &[f32]| x.iter().zip(y).all(|(x, y)| (x - y).abs() < 2e-4);
        assert!(near(&out.left, &a.left));
        let both = Composing::new(vec![lane(&a), lane(&b)], &[(0.5, 0), (1.0, 1)]);
        let (out, _) = both.finish();
        // B's first sample is all there: the blend is over when it begins.
        assert!(near(&out.left[4_500..], &b.left[4_500..]));
        assert!(near(&out.left[..4_500 - 384], &a.left[..4_500 - 384]));
    }

    /// Another rate, a shorter lane, one that runs backwards and one that is missing.
    #[test]
    fn lanes_of_all_kinds_fit_a() {
        let a = tone(110.0, 10_000, RATE, false);
        let b = tone(50.0, 2_205, 22_050, false);
        let mut back = lane(&b);
        back.reverse = true;
        let plan = [(0.2, 0), (1.0, 1)];
        let (out, _) = Composing::new(vec![lane(&a), back], &plan).finish();
        assert_eq!(out.frames(), 10_000);
        // 2 205 frames at 22 050 Hz are 4 800 at 48 000: it begins again there.
        let (x, y) = (&out.left[2_500..4_700], &out.left[7_300..9_500]);
        assert!(x.iter().zip(y).all(|(x, y)| (x - y).abs() < 1e-4));
        let end = f32::from(2_500_u16) * 22_050.0 / 48_000.0;
        let want = b.left[2_204 - end as usize];
        assert!((x[0] - want).abs() < 0.01);
        let mut gone = lane(&b);
        gone.source = None;
        let (out, _) = Composing::new(vec![lane(&a), gone], &plan).finish();
        assert_eq!(out.frames(), 10_000);
        assert!(out.left[2_000..].iter().all(|&x| x == 0.0));
    }

    /// A stretched lane renders with the plan, as far as it is needed, and comes out whole for the next plan; one at a
    /// time or all at once gives the same.
    #[test]
    fn a_stretched_lane_streams_into_the_plan() {
        let a = tone(110.0, 40_000, RATE, false);
        let b = tone(200.0, 20_000, RATE, false);
        let plan = [(0.5, 0), (1.0, 1)];
        let lanes = || {
            let mut second = lane(&b);
            second.source = Some(Source::Filling(Box::new(Stretching::new(&b, 2.0, 0.0))));
            vec![lane(&a), second]
        };
        let mut slow = Composing::new(lanes(), &plan);
        assert!(slow.quick());
        slow.fill(STREAM_FRAMES);
        assert_eq!(slow.stream().filled(), STREAM_FRAMES);
        let (slow, made) = slow.finish();
        let whole = Arc::new(made[1].clone().expect("the stretch of B"));
        assert!(made[0].is_none() && whole.frames() == 40_000);
        let (fast, _) = Composing::new(vec![lane(&a), lane(&whole)], &plan).finish();
        assert!(slow.left == fast.left);
        let mut back = lanes();
        back[1].reverse = true;
        assert!(Composing::new(back, &plan).quick(), "it plays later");
        let mut back = lanes();
        back[1].reverse = true;
        assert!(!Composing::new(back, &[(1.0, 1)]).quick());
    }

    /// Level, pan and speed are those of a pad that plays the lane.
    #[test]
    fn a_lane_keeps_its_level_its_pan_and_its_speed() {
        let a = tone(110.0, 12_000, RATE, false);
        let mut first = lane(&a);
        (first.speed, first.pan, first.level) = (2.0, 1.0, 0.0);
        let (out, _) = Composing::new(vec![first], &[(1.0, 0)]).finish();
        assert_eq!(out.frames(), 6_000);
        assert!(out.left.iter().all(|&x| x == 0.0));
        let right = out.right.as_ref().unwrap();
        assert!((right[1_000] - 0.001 * a.left[2_000]).abs() < 1e-5);
    }
}
