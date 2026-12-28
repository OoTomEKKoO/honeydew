//! A wavetable as the sample browser shows it: in bars as every sound, but one wave behind the other, going back into the
//! picture, so that a list tells what kind of table each is (owner, build 10). While it is heard the lit wave drives
//! through the table with the sound.

use eframe::egui::{self, Color32, Mesh, Painter, Pos2, Rect, Shape, pos2, vec2};
use honeydew_audio::sample::SampleData;
use honeydew_audio::wavetable::{self, FrameTable};

use crate::ui::UiCtx;
use crate::ui::widgets::gear;

/// How many waves of the table are kept, and how many points of each.
const WAVES: usize = 17;
const POINTS: usize = 96;
/// How many stand in the picture.
const DEEP: usize = 5;

/// The waves of a table, from its first frame to its last.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Ridges {
    /// How many frames the table has.
    pub frames: usize,
    /// [`WAVES`] times [`POINTS`] values, 127 the loudest point of the table.
    points: Vec<i8>,
}

/// A sound's channels as one, the frames of a table cut out of it, each closed ([`close_cycle`]).
///
/// [`close_cycle`]: crate::ui::views::sample_picker::close_cycle
pub(crate) fn cycles(sample: &SampleData) -> Option<Vec<Vec<f32>>> {
    let mono: Vec<f32> = match &sample.right {
        Some(right) => (sample.left.iter().zip(right.iter()))
            .map(|(l, r)| 0.5 * (l + r))
            .collect(),
        None => sample.left.to_vec(),
    };
    let mut cycles = wavetable::cycles_from_samples(&mono, None)?;
    for cycle in &mut cycles {
        crate::ui::views::sample_picker::close_cycle(cycle);
    }
    Some(cycles)
}

impl Ridges {
    pub(crate) fn of(cycles: &[Vec<f32>]) -> Self {
        let last = cycles.len().saturating_sub(1);
        let raw: Vec<f32> = (0..WAVES)
            .flat_map(|k| {
                let cycle = &cycles[(k * last + (WAVES - 1) / 2) / (WAVES - 1)];
                (0..POINTS).map(move |i| cycle[i * (cycle.len() - 1) / (POINTS - 1)])
            })
            .collect();
        let top = raw.iter().fold(1e-6_f32, |t, v| t.max(v.abs()));
        Self {
            frames: cycles.len(),
            points: raw.iter().map(|v| (v / top * 127.0) as i8).collect(),
        }
    }

    /// The value (-1 to 1) of the wave at `depth` of the table, `x` of the way through its cycle.
    fn value(&self, depth: f32, x: f32) -> f32 {
        let split = |t: f32, n: usize| {
            let at = t.clamp(0.0, 1.0) * (n - 1) as f32;
            let first = (at as usize).min(n - 2);
            (first, at - first as f32)
        };
        let ((k, deep), (i, along)) = (split(depth, WAVES), split(x, POINTS));
        let point = |k: usize, i: usize| f32::from(self.points[k * POINTS + i]) / 127.0;
        let wave = |k: usize| egui::lerp(point(k, i)..=point(k, i + 1), along);
        egui::lerp(wave(k)..=wave(k + 1), deep)
    }
}

/// What a wavetable plays in the browser: one note, on which the table is gone through from its first wave to its last.
pub(crate) fn sweep(cycles: &[Vec<f32>]) -> Option<SampleData> {
    /// The note C3, how long it goes through the table and how long it stands on the first and the last wave, and its
    /// ends, in seconds.
    const PITCH: f32 = 130.81;
    const WAY: f32 = 1.9;
    const STAND: f32 = 0.15;
    const RISE: f32 = 0.01;
    const FALL: f32 = 0.2;
    const RATE: u32 = 44_100;
    let table = FrameTable::from_cycles(cycles)?;
    let level = FrameTable::level_for(PITCH, RATE as f32);
    let long = WAY + 2.0 * STAND + FALL;
    let step = (f64::from(PITCH) / f64::from(RATE) * 4_294_967_296.0) as u32;
    let left: Vec<f32> = (0..(long * RATE as f32) as usize)
        .map(|i| {
            let t = i as f32 / RATE as f32;
            let pair = table.pair(level, (t - STAND) / WAY);
            let loud = (t / RISE).min((long - t) / FALL).clamp(0.0, 1.0);
            0.4 * loud * pair.read(step.wrapping_mul(i as u32))
        })
        .collect();
    Some(SampleData {
        sample_rate: RATE,
        left: left.into(),
        right: None,
        ..Default::default()
    })
}

/// Where in the table a sweep ([`sweep`]) is, `share` of its whole length played.
pub(crate) fn place(share: f32) -> f32 {
    let long = 1.9 + 2.0 * 0.15 + 0.2;
    ((share * long - 0.15) / 1.9).clamp(0.0, 1.0)
}

/// Draws the table in `rect` in `color`, the lit wave at `at` (0 to 1) of the way through it.
pub(crate) fn paint(p: &Painter, cx: &UiCtx, rect: Rect, table: &Ridges, color: Color32, at: f32) {
    let glass = gear::shade(cx, -0.44);
    let swing = rect.height() * 0.36;
    // As fine as the bars of a sound, and whole on the screen's pixels.
    let px = 1.0 / p.ctx().pixels_per_point();
    let wide = (cx.m.u(0.032) / px).round().max(1.0) * px;
    let pitch = wide + (cx.m.u(0.032) / px).round().max(1.0) * px;
    // The waves from the back to the front, and among them the lit one.
    let mut depths: Vec<(f32, bool)> = (0..DEEP)
        .map(|k| (k as f32 / (DEEP - 1) as f32, false))
        .filter(|(d, _)| (d - at).abs() > 0.04)
        .collect();
    depths.push((at, true));
    depths.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut mesh = Mesh::default();
    let mut lines = Vec::new();
    for (d, lit) in depths {
        // The sweep has gone by it: only its outline is left, so that the lit one is seen through it.
        let passed = d < at;
        let s = 1.0 / (1.0 + 0.88 * d);
        let half = rect.width() * 0.5 * s;
        let mid = egui::lerp((rect.bottom() - swing)..=(rect.top() + swing * s), d);
        let left = rect.center().x - half;
        let tip = |x: f32| mid - table.value(d, (x - left) / (2.0 * half)) * swing * s;
        let foot = mid + swing * s;
        if !passed {
            let up = gear::mix(glass, color, if lit { 1.0 } else { 0.62 - 0.32 * d });
            let low = gear::mix(glass, color, 0.12);
            let first = ((left + wide) / pitch).ceil() as i32;
            let last = ((left + 2.0 * half - wide) / pitch).floor() as i32;
            for i in first..=last {
                let x = i as f32 * pitch;
                let top = tip(x);
                // What is behind the wave does not show through between its bars.
                quad(
                    &mut mesh,
                    [x - 0.5 * pitch, x + 0.5 * pitch, top, foot],
                    [glass; 2],
                );
                quad(
                    &mut mesh,
                    [x - 0.5 * wide, x + 0.5 * wide, top, foot],
                    [up, low],
                );
            }
        }
        if lit || passed {
            // Its outline, thin and quiet.
            let ink = match lit {
                true => gear::mix(color, Color32::WHITE, 0.34).gamma_multiply(0.75),
                false => color.gamma_multiply(0.35),
            };
            let count = (half / px).max(1.0) as usize;
            let line: Vec<Pos2> = (0..=count)
                .map(|i| left + 2.0 * half * i as f32 / count as f32)
                .map(|x| pos2(x, tip(x)))
                .collect();
            lines.push((mesh.vertices.len(), gear::wire(line, cx.m.t() * 0.45, ink)));
        }
    }
    // The lit wave hides what is behind it, never an outline: those are of the waves before it, drawn after it.
    p.add(Shape::mesh(mesh));
    p.extend(lines.into_iter().map(|(_, line)| line));
}

/// A rect from `x0`, `x1`, `y0`, `y1`, one colour at its top and one at its foot.
fn quad(mesh: &mut Mesh, [x0, x1, y0, y1]: [f32; 4], [up, low]: [Color32; 2]) {
    let k = mesh.vertices.len() as u32;
    let at = pos2(x0, y0);
    let size = vec2(x1 - x0, (y1 - y0).max(0.0));
    mesh.colored_vertex(at, up);
    mesh.colored_vertex(at + vec2(size.x, 0.0), up);
    mesh.colored_vertex(at + vec2(0.0, size.y), low);
    mesh.colored_vertex(at + size, low);
    mesh.add_triangle(k, k + 1, k + 2);
    mesh.add_triangle(k + 1, k + 3, k + 2);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table() -> Vec<Vec<f32>> {
        honeydew_audio::wavetable_factory::cycles(1).unwrap()
    }

    #[test]
    fn a_sweep_goes_through_the_whole_table_without_a_click() {
        let heard = sweep(&table()).unwrap();
        assert!((2.2..2.6).contains(&(heard.left.len() as f32 / heard.sample_rate as f32)));
        let top = heard.left.iter().fold(0.0_f32, |t, v| t.max(v.abs()));
        assert!((0.2..=1.0).contains(&top), "{top}");
        assert!(heard.left[0].abs() < 1e-3 && heard.left.last().unwrap().abs() < 1e-3);
        assert_eq!((place(0.0), place(1.0)), (0.0, 1.0));
        assert!((place(0.5) - 0.5).abs() < 0.06);
    }

    #[test]
    fn the_picture_keeps_the_first_and_the_last_wave() {
        let cycles = table();
        let ridges = Ridges::of(&cycles);
        assert_eq!(ridges.frames, cycles.len());
        let first: Vec<f32> = (0..9).map(|i| ridges.value(0.0, i as f32 / 8.0)).collect();
        let last: Vec<f32> = (0..9).map(|i| ridges.value(1.0, i as f32 / 8.0)).collect();
        assert_ne!(first, last);
        // One lone cycle makes a table too.
        assert_eq!(Ridges::of(&cycles[..1]).frames, 1);
    }
}
