//! FIND and CLASH: what an EQ One's window makes of the spectra it is shown. Plain numbers in and out, no sound.

use crate::filter::view::{BANDS, QUIET, band_hz};

/// Bands to an octave ([`band_hz`]).
const OCTAVE: f32 = 50.568;
/// A spot may be this far from the next, in octaves, and how many are named at most.
const APART: f32 = 0.4;
const SPOTS: usize = 3;
/// How long it listens before it says anything (s), and after how long it forgets.
const LISTENS: f32 = 1.5;
const FORGETS: f32 = 5.0;
/// From here on a place stands out (dB), and this much of the time it has to.
const STANDS_OUT: f32 = 4.0;
const MOSTLY: f32 = 0.75;
/// And so far on average: less is an overtone that the notes of a line happen to share.
const RINGS: f32 = 9.0;

/// A place that rings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub hz: f32,
    /// How far it stands out of what is around it, dB.
    pub over: f32,
}

/// Looks for what rings: a narrow place that stands out of its surroundings nearly all the time, whatever is played. A note
/// stands out only as long as it lasts, and brings its overtones along; a resonance is there with every note, and alone.
#[derive(Clone, Debug)]
pub struct Finder {
    /// Per band how far it stood out, on average, and how much of the time.
    over: Vec<f32>,
    often: Vec<f32>,
    seconds: f32,
}

impl Default for Finder {
    fn default() -> Self {
        Self {
            over: vec![0.0; BANDS],
            often: vec![0.0; BANDS],
            seconds: 0.0,
        }
    }
}

impl Finder {
    /// Whether it has heard enough to say something.
    pub fn knows(&self) -> bool {
        self.seconds >= LISTENS
    }

    /// Another `dt` seconds of the sound, dB per band. Silence teaches it nothing.
    pub fn hear(&mut self, levels: &[f32], dt: f32) {
        let top = levels.iter().copied().fold(QUIET, f32::max);
        if levels.len() != BANDS || top < -60.0 || dt <= 0.0 {
            return;
        }
        self.seconds += dt;
        // All it heard counts the same at first, then the older less and less.
        let way = (dt / self.seconds.min(FORGETS)).min(1.0);
        let around = around(levels);
        for i in 0..BANDS {
            let here = match levels[i] > top - 50.0 {
                true => (levels[i] - around[i]).clamp(0.0, 24.0),
                false => 0.0,
            };
            self.over[i] += (here - self.over[i]) * way;
            self.often[i] += (f32::from(u8::from(here > STANDS_OUT)) - self.often[i]) * way;
        }
    }

    /// The worst places, the worst first.
    pub fn spots(&self) -> Vec<Spot> {
        if !self.knows() {
            return Vec::new();
        }
        let score = |i: usize| match self.often[i] >= MOSTLY && self.over[i] >= RINGS {
            true => self.over[i] * self.often[i] * matters(band_hz(i as f32)),
            false => 0.0,
        };
        let peak = |i: usize| {
            let near = i.saturating_sub(4)..(i + 5).min(BANDS);
            score(i) > 0.0 && near.clone().all(|k| self.over[k] <= self.over[i])
        };
        let peaks: Vec<usize> = (1..BANDS - 1).filter(|&i| peak(i)).collect();
        // A tone that is held: it is one of a row of overtones, of which three more are there.
        let there = |at: f32, i: usize| {
            (peaks.iter())
                .any(|&k| (k as f32 - at).abs() < 2.5 && self.over[k] > 0.4 * self.over[i])
        };
        let held = |i: usize| {
            (1..=10).any(|n| {
                let at = |m: i32| i as f32 + (m as f32 / n as f32).log2() * OCTAVE;
                (1..=10).filter(|&m| m != n && there(at(m), i)).count() >= 3
            })
        };
        let mut all: Vec<usize> = peaks.iter().copied().filter(|&i| !held(i)).collect();
        all.sort_by(|&a, &b| score(b).total_cmp(&score(a)));
        let mut found: Vec<usize> = Vec::new();
        for i in all {
            if (found.iter()).all(|&k| (k as f32 - i as f32).abs() > APART * OCTAVE) {
                found.push(i);
            }
            if found.len() == SPOTS {
                break;
            }
        }
        (found.into_iter())
            .map(|i| Spot {
                hz: band_hz(i as f32),
                over: self.over[i],
            })
            .collect()
    }
}

/// How much the ear minds a resonance there: most from 200 Hz to 6 kHz, and not at all in the bass, where one note is the
/// sound.
fn matters(hz: f32) -> f32 {
    match hz {
        h if h < 120.0 => 0.0,
        h if h < 200.0 => (h - 120.0) / 80.0,
        h if h < 6000.0 => 1.0,
        h => (1.0 - (h / 6000.0).log2() * 0.5).max(0.2),
    }
}

/// How loud it is around each band: the middle one of the levels up to two thirds of an octave to both sides, without the
/// closest, so that a peak does not lift what it is measured by.
fn around(levels: &[f32]) -> Vec<f32> {
    let (far, near, step) = (34i32, 6i32, 4usize);
    let offsets: Vec<i32> = (near..=far).step_by(step).flat_map(|k| [-k, k]).collect();
    let mut room = Vec::with_capacity(offsets.len());
    (0..BANDS as i32)
        .map(|i| {
            room.clear();
            let inside = offsets.iter().map(|o| i + o);
            room.extend(
                inside
                    .filter(|k| (0..BANDS as i32).contains(k))
                    .map(|k| levels[k as usize]),
            );
            room.sort_by(f32::total_cmp);
            room[room.len() / 2]
        })
        .collect()
}

/// Where two tracks stand in each other's way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clash {
    pub low: f32,
    pub high: f32,
}

impl Clash {
    /// Its middle, and how many octaves it is wide.
    pub fn middle(&self) -> (f32, f32) {
        (
            (self.low * self.high).sqrt(),
            (self.high / self.low).log2().max(0.1),
        )
    }
}

/// How far both are in each other's way in every band, 0 … 1: where both are near the loudest they are themselves, as the
/// ear weighs pitches (3 dB an octave).
pub fn overlap(own: &[f32], other: &[f32]) -> Vec<f32> {
    let weighed = |levels: &[f32]| -> Vec<f32> {
        let tilt = |i: usize| 3.0 * (band_hz(i as f32) / 100.0).log2();
        let levels: Vec<f32> = (levels.iter().enumerate())
            .map(|(i, l)| l + tilt(i))
            .collect();
        let top = levels.iter().copied().fold(QUIET, f32::max);
        (levels.iter())
            .map(|l| match top > -50.0 {
                true => (1.0 - (top - l) / 24.0).clamp(0.0, 1.0),
                false => 0.0,
            })
            .collect()
    };
    let (a, b) = (weighed(own), weighed(other));
    a.iter().zip(&b).map(|(a, b)| a.min(*b)).collect()
}

/// The widest place where the two are in each other's way, if there is one.
pub fn clash(overlap: &[f32]) -> Option<Clash> {
    let mut best: Option<(f32, usize, usize)> = None;
    let (mut from, mut sum, mut gap) = (None, 0.0, 0);
    for i in 0..=overlap.len() {
        let here = overlap.get(i).copied().unwrap_or(0.0);
        if here > 0.25 {
            from = from.or(Some(i));
            sum += here;
            gap = 0;
        } else if let Some(start) = from {
            gap += 1;
            // Holes of a sixth of an octave do not part it.
            if gap > 8 || i == overlap.len() {
                if best.is_none_or(|b| sum > b.0) && sum > 4.0 {
                    best = Some((sum, start, i - gap));
                }
                (from, sum, gap) = (None, 0.0, 0);
            }
        }
    }
    best.map(|(_, a, b)| Clash {
        low: band_hz(a as f32 - 0.5),
        high: band_hz(b as f32 + 0.5),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place(hz: f32) -> f32 {
        (hz / 20.0).log2() * OCTAVE - 0.5
    }

    /// A spectrum of an even noise with `peaks` (Hz, dB over it), each a tenth of an octave wide.
    fn sound(peaks: &[(f32, f32)], seed: u32) -> Vec<f32> {
        (0..BANDS)
            .map(|i| {
                let grain = ((i as u32 ^ seed).wrapping_mul(2_654_435_761) >> 24) as f32 / 128.0;
                let fall = -30.0 - 3.0 * (i as f32 / OCTAVE);
                let hump = |&(hz, db): &(f32, f32)| {
                    db * (-((i as f32 - place(hz)) / (0.06 * OCTAVE)).powi(2)).exp()
                };
                fall + grain + peaks.iter().map(hump).fold(0.0, f32::max)
            })
            .collect()
    }

    fn heard(of: impl Fn(usize) -> Vec<f32>) -> Vec<Spot> {
        let mut f = Finder::default();
        for k in 0..300 {
            f.hear(&of(k), 1.0 / 60.0);
        }
        f.spots()
    }

    /// Different notes, each with its overtones, through a body that rings at 430 Hz
    /// (notes that share no overtone: one they all have stands out as well, and is a ring to the ear).
    #[test]
    fn it_finds_what_rings_and_not_what_is_played() {
        let notes = [220.0, 261.6, 329.6, 293.7, 196.0, 349.2];
        let spots = heard(|k| {
            let f = notes[k / 20 % notes.len()];
            let mut peaks: Vec<(f32, f32)> = (1..8).map(|h| (f * h as f32, 16.0)).collect();
            peaks.push((430.0, 10.0));
            sound(&peaks, k as u32)
        });
        assert_eq!(spots.len(), 1, "{spots:?}");
        assert!((spots[0].hz / 430.0).log2().abs() < 0.04, "{spots:?}");
        assert!((5.0..13.0).contains(&spots[0].over), "{spots:?}");
    }

    /// One note held for ever is no fault of the sound, nor is the bass drum's low end.
    #[test]
    fn a_held_note_and_the_bass_are_left_alone() {
        let note: Vec<(f32, f32)> = (1..9).map(|h| (261.6 * h as f32, 18.0)).collect();
        assert_eq!(heard(|k| sound(&note, k as u32)), []);
        assert_eq!(heard(|k| sound(&[(55.0, 18.0)], k as u32)), []);
        assert_eq!(heard(|k| sound(&[], k as u32)), []);
    }

    #[test]
    fn two_that_ring_come_the_worse_one_first() {
        let spots = heard(|k| sound(&[(700.0, 11.0), (2900.0, 15.0)], k as u32));
        let hz: Vec<f32> = spots.iter().map(|s| s.hz).collect();
        assert!(
            hz.len() == 2 && (hz[0] / 2900.0).log2().abs() < 0.04,
            "{spots:?}"
        );
    }

    #[test]
    fn a_kick_and_a_bass_clash_down_low() {
        let track = |peaks: &[(f32, f32)]| -> Vec<f32> {
            (0..BANDS)
                .map(|i| {
                    let hump = |&(hz, w): &(f32, f32)| {
                        60.0 * (-((i as f32 - place(hz)) / (w * OCTAVE)).powi(2)).exp()
                    };
                    -80.0 + peaks.iter().map(hump).fold(0.0, f32::max)
                })
                .collect()
        };
        let kick = track(&[(55.0, 0.8)]);
        let bass = track(&[(65.0, 0.8), (700.0, 1.0)]);
        let c = clash(&overlap(&bass, &kick)).expect("they do");
        assert!(c.low < 58.0 && c.high > 65.0 && c.high < 130.0, "{c:?}");
        let hat = track(&[(9000.0, 0.8)]);
        assert_eq!(clash(&overlap(&hat, &kick)), None);
        assert_eq!(clash(&overlap(&vec![QUIET; BANDS], &kick)), None);
    }

    /// The same from a real sound: a bass that plays four notes, through a body that rings at 430 Hz
    /// (notes that share no overtone: one they all have stands out as well, and is a ring to the ear).
    #[test]
    fn it_finds_a_ring_in_a_playing_bass() {
        let rate = 48_000.0;
        for ring in [0.0, 0.05] {
            let mut effect = crate::AudioEffect::new(super::super::EQ_ONE, rate).unwrap();
            let context = crate::ProcessContext {
                sample_rate: rate,
                tempo_bpm: 120.0,
                start_beat: 0.0,
                playing: true,
            };
            let (mut f, mut t, mut seed) = (Finder::default(), 0.0f32, 1u32);
            for frame in 0..240 {
                if frame > 100 {
                    let near = |s: &Spot| (s.hz / 430.0).log2().abs() < 0.04;
                    let spots = f.spots();
                    assert_eq!(spots.len(), usize::from(ring > 0.0), "{frame} {spots:?}");
                    assert!(spots.iter().all(near), "{frame} {spots:?}");
                }
                crate::filter::view::look();
                let mut left: Vec<f32> = (0..800)
                    .map(|_| {
                        t += 1.0 / rate;
                        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                        let noise = (seed >> 8) as f32 / 8_388_608.0 - 1.0;
                        let root = [58.3, 65.4, 49.0, 77.8][(t * 4.0) as usize % 4];
                        let saws = [1.0, 2.0, 3.01].map(|k| 0.2 * ((t * root * k).fract() - 0.5));
                        let ring = ring * (std::f32::consts::TAU * 430.0 * t).sin();
                        saws.iter().sum::<f32>() + ring + 0.01 * noise
                    })
                    .collect();
                let mut right = left.clone();
                effect.process(&mut left, &mut right, context).unwrap();
                let heard = super::super::view::own(effect.analysis()).unwrap();
                let levels: Vec<f32> = heard.levels.iter().map(|l| l[1]).collect();
                f.hear(&levels, 1.0 / 60.0);
            }
        }
    }
}
