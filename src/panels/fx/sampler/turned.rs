//! What the knob in the hand does, large in the Sampler's window for as long as it is turned: the filter over the sound's
//! own spectrum, the envelope as a line, the grains as they fall. Every picture is worked out by the voice's own laws
//! ([`s::picture`]).

use eframe::egui::{Painter, Pos2};
use honeydew_audio::wavetable_osc::{envelope_seconds, glide_seconds};
use std::f32::consts::TAU;

use super::window::{BANDS, Known};
use super::*;

/// How long the picture stays after the knob is let go, and how long it takes to fade, in seconds.
const STAYS: f64 = 0.5;
const FADES: f64 = 0.25;

/// The bars of the sound as the window sees it now, so many of them.
type Bars<'a> = &'a dyn Fn(usize) -> Vec<(f32, f32)>;

/// The gain of the filter, `octaves` from its knob, at `x` (0 … 1 is 20 Hz … 20 kHz), as a height: −36 … +18 dB.
pub(super) fn gain_height(p: &[f32], octaves: f32, x: f32) -> f32 {
    height(s::picture::filtered(p, octaves, hz(x)))
}

fn hz(x: f32) -> f32 {
    20.0 * 1000.0_f32.powf(x)
}

fn height(gain: f32) -> f32 {
    ((20.0 * gain.max(1e-5).log10() + 36.0) / 54.0).clamp(0.0, 1.0)
}

/// The envelope of the level over a time line that is wide at the start and closes up, so that a short attack is as easy
/// to see as a long release.
pub(super) struct Envelope {
    /// Where the attack, the hold, the decay, the held key and the release end, 0 … 1.
    ends: [f32; 5],
    sustain: f32,
    punch: f32,
}

impl Envelope {
    pub(super) fn of(p: &[f32]) -> Self {
        let long = |i: usize| envelope_seconds(p[i]).sqrt();
        let hold = if p[s::HOLD] > 0.0 { long(s::HOLD) } else { 0.0 };
        let parts = [long(s::ATTACK), hold, long(s::DECAY), 0.0, long(s::RELEASE)];
        let sum: f32 = parts.iter().sum();
        let whole = 1.25 * sum;
        let mut at = 0.0;
        let ends = parts.map(|part| {
            at += if part == 0.0 && at > 0.0 {
                0.0
            } else {
                part / whole
            };
            at
        });
        // The held key has what is left, a fifth.
        Self {
            ends: [ends[0], ends[1], ends[2], ends[2] + 0.2, 1.0],
            sustain: p[s::SUSTAIN],
            punch: p[s::PUNCH],
        }
    }

    /// Its level at `x`, 1 at the top without PUNCH.
    pub(super) fn at(&self, x: f32) -> f32 {
        let [a, h, d, k, r] = self.ends;
        let part = |from: f32, to: f32| ((x - from) / (to - from).max(1e-4)).clamp(0.0, 1.0);
        // Falls are even in the ear, over a time line that is squeezed.
        let fall = |t: f32| (-4.6 * t * t).exp();
        let level = match x {
            x if x < a => part(0.0, a),
            x if x < h => 1.0,
            x if x < d => self.sustain + (1.0 - self.sustain) * fall(part(h, d)),
            x if x < k => self.sustain,
            _ => self.sustain * fall(part(k, r)),
        };
        // The hit of PUNCH is over after some hundredths of a second.
        level * (1.0 + 0.3 * self.punch * (-22.0 * (x - a).max(0.0)).exp())
            / (1.0 + 0.3 * self.punch)
    }
}

/// What the pictures are drawn with.
struct Desk<'a> {
    painter: &'a Painter,
    cx: &'a UiCtx<'a>,
    /// Where they are drawn, under the name and the value.
    field: Rect,
    p: &'a [f32],
    color: Color32,
    ink: Color32,
    faded: f32,
    known: &'a Known,
    bars: Bars<'a>,
}

impl Desk<'_> {
    fn at(&self, x: f32, y: f32) -> Pos2 {
        let f = self.field;
        pos2(
            f.left() + x * f.width(),
            f.bottom() - y.clamp(0.0, 1.0) * f.height(),
        )
    }

    fn tone(&self, c: Color32, t: f32) -> Color32 {
        c.gamma_multiply(t * self.faded)
    }

    fn line(&self, f: impl Fn(f32) -> f32, c: Color32, width: f32) {
        let n = 220;
        let points = (0..=n)
            .map(|k| k as f32 / n as f32)
            .map(|x| self.at(x, f(x)));
        let line = gear::wire(points.collect(), width * self.cx.m.t(), c);
        self.painter.add(line);
    }

    fn step(&self) -> (usize, f32) {
        let n = (self.field.width() / self.cx.m.u(gear::WAVE_STEP)) as usize;
        (n, self.field.width() / n.max(1) as f32)
    }

    /// Fine bars from `low` to `high` at each place.
    fn combs(&self, f: impl Fn(f32) -> (f32, f32), c: impl Fn(f32) -> Color32) {
        let (n, step) = self.step();
        for k in 0..n {
            let x = (k as f32 + 0.5) / n as f32;
            let (a, b) = f(x);
            let (a, b) = (self.at(x, a), self.at(x, b));
            let r = Rect::from_x_y_ranges(
                a.x - 0.32 * step..=a.x + 0.32 * step,
                a.y.min(b.y)..=a.y.max(b.y),
            );
            self.painter.rect_filled(r, 0.0, c(x));
        }
    }

    fn rule(&self, y: f32, t: f32) {
        let white = gear::grid(self.cx, Color32::WHITE, t);
        let r = Rect::from_x_y_ranges(
            self.field.x_range(),
            self.at(0.0, y).y - 0.25 * self.cx.m.t()..=self.at(0.0, y).y + 0.25 * self.cx.m.t(),
        );
        self.painter.rect_filled(r, 0.0, self.tone(white, 1.0));
    }

    /// Words under the field, each at its place.
    fn scale(&self, words: &[(f32, &str)]) {
        let m = self.cx.m;
        for (x, word) in words {
            let mid = self.at(*x, 0.0) + vec2(0.0, m.u(0.5));
            let r = Rect::from_center_size(mid, vec2(m.u(3.0), m.u(0.7)));
            let align = match *x {
                x if x < 0.05 => Align2::LEFT_CENTER,
                x if x > 0.95 => Align2::RIGHT_CENTER,
                _ => Align2::CENTER_CENTER,
            };
            let r = match *x {
                x if x < 0.05 => r.translate(vec2(m.u(1.5), 0.0)),
                x if x > 0.95 => r.translate(vec2(-m.u(1.5), 0.0)),
                _ => r,
            };
            let grey = self.tone(gear::ink(self.cx, 0.5), 1.0);
            gear::label(self.painter, self.cx, r, align, word, 7, grey);
        }
    }

    /// The sound's own spectrum: dim all of it, bright what is left under `gain`.
    fn spectrum(&self, gain: impl Fn(f32) -> f32) {
        let loud = |x: f32| self.known.spectrum[((x * BANDS as f32) as usize).min(BANDS - 1)];
        let left = |x: f32| {
            let db = 20.0 * gain(x).max(1e-5).log10();
            (loud(x) + db / 60.0).clamp(0.0, 1.0) * 0.66
        };
        self.combs(|x| (0.0, 0.66 * loud(x)), |_| self.tone(self.ink, 0.2));
        self.combs(|x| (0.0, left(x)), |_| self.tone(self.ink, 0.85));
        self.scale(&[(0.0, "20"), (0.233, "100"), (0.566, "1 k"), (0.9, "10 k")]);
    }
}

/// Which picture the param `held` has.
#[derive(Clone, Copy, PartialEq)]
enum Shown {
    Filter,
    FilterTime,
    Level,
    Touch,
    Pitch,
    Glide,
    Wave,
    Old,
    Speed,
    Wobble,
    Drops,
    Turns,
    Turn,
    Colour,
    Partials,
    Blur,
}

fn picture(held: usize) -> Option<(Shown, Accent)> {
    use Accent::{Envelope as Blue, Filter as Green, Fx, Mod, Osc};
    Some(match held {
        s::CUTOFF | s::RESO | s::F_ENV | s::F_KEY | s::F_DRIVE | s::F_VELOCITY => {
            (Shown::Filter, Green)
        }
        s::F_ATTACK | s::F_DECAY => (Shown::FilterTime, Green),
        s::ATTACK | s::HOLD | s::DECAY | s::SUSTAIN | s::RELEASE | s::PUNCH => (Shown::Level, Blue),
        s::VELOCITY => (Shown::Touch, Blue),
        s::SEMI | s::FINE | s::PITCH_ENV | s::PITCH_DECAY | s::DRIFT => (Shown::Pitch, Osc),
        s::GLIDE => (Shown::Glide, Osc),
        s::S_DRIVE | s::S_BIAS | s::S_CRUSH | s::S_TONE | s::S_MIX => (Shown::Wave, Mod),
        // The way to play has the sound's own colour, which stands for `Fx` here.
        s::DRIVE => (Shown::Wave, Fx),
        s::AGE | s::TONE => (Shown::Old, Fx),
        s::SPEED | s::T_SPEED | s::X_SPEED => (Shown::Speed, Fx),
        s::C_POSITION | s::C_SPEED | s::C_WIDTH => (Shown::Turns, Fx),
        s::C_WARP | s::C_EVEN => (Shown::Turn, Fx),
        s::X_FORMANT => (Shown::Colour, Fx),
        s::X_BEND | s::X_NOTE => (Shown::Partials, Fx),
        s::X_BLUR => (Shown::Blur, Fx),
        s::WOBBLE => (Shown::Wobble, Fx),
        s::T_SIZE..=s::T_WIDTH | s::DENSITY..=s::G_REVERSE => (Shown::Drops, Fx),
        _ => return None,
    })
}

/// Shows the picture of the knob that is held, and lets it fade once it is not.
#[allow(clippy::too_many_arguments)]
pub(super) fn run(
    ui: &mut Ui,
    cx: &UiCtx,
    window: Rect,
    module: &ModuleInstance,
    state: &mut PanelState,
    ink: Color32,
    known: &Known,
    bars: Bars,
) {
    let now = ui.input(|i| i.time);
    if let Some(held) = state.held_shown {
        state.shown = Some((held, None));
    } else if let Some((held, None)) = state.shown {
        state.shown = Some((held, Some(now)));
    }
    let Some((held, since)) = state.shown else {
        return;
    };
    let faded = since.map_or(1.0, |at| 1.0 - (now - at - STAYS).max(0.0) / FADES) as f32;
    let Some((shown, accent)) = picture(held).filter(|_| faded > 0.0) else {
        state.shown = None;
        return;
    };
    if since.is_some() {
        ui.ctx().request_repaint();
    }
    let color = match accent {
        Accent::Fx => gear::mix(ink, Color32::WHITE, 0.3),
        accent => accent.color(&cx.theme.colors),
    };
    let m = cx.m;
    let r = window.shrink(m.u(0.08));
    ui.painter()
        .rect_filled(r, m.u(0.2), gear::floor(cx).gamma_multiply(faded));
    let field = r
        .shrink2(vec2(m.u(0.35), 0.0))
        .with_min_y(r.top() + m.u(1.7))
        .with_max_y(r.bottom() - m.u(0.95));
    let painter = ui.painter().with_clip_rect(r);
    let desk = Desk {
        painter: &painter,
        cx,
        field,
        p: &module.params,
        color,
        ink,
        faded,
        known,
        bars,
    };
    if let Some(spec) = crate::params::SAMPLER.params.get(held) {
        let top = r
            .with_max_y(r.top() + m.u(1.5))
            .shrink2(vec2(m.u(0.35), 0.0));
        let name = spec.name.to_uppercase();
        let grey = desk.tone(gear::ink(cx, 0.7), 1.0);
        gear::label(&painter, cx, top, Align2::LEFT_CENTER, &name, 9, grey);
        let value = spec.display_text(module.params[held]);
        let white = desk.tone(gear::ink(cx, 1.0), 1.0);
        gear::label(&painter, cx, top, Align2::RIGHT_CENTER, &value, 14, white);
    }
    draw(&desk, shown, held);
}

fn draw(desk: &Desk, shown: Shown, held: usize) {
    let p = desk.p;
    let bright = desk.tone(desk.color, 1.0);
    let soft = |t: f32| desk.tone(desk.color, t);
    let white = desk.tone(gear::ink(desk.cx, 0.9), 1.0);
    match shown {
        Shown::Filter => {
            desk.spectrum(|x| s::picture::filtered(p, 0.0, hz(x)));
            // Where the envelope, the keys or the velocity take it.
            let reach: &[f32] = match held {
                s::F_KEY => &[-2.0 * p[s::F_KEY], 2.0 * p[s::F_KEY]],
                s::F_VELOCITY => &[-4.0 * p[s::F_VELOCITY]],
                _ => &[s::picture::filter_reach(p)],
            };
            for &by in reach.iter().filter(|by| by.abs() > 0.05) {
                desk.line(|x| gain_height(p, by, x), soft(0.45), 1.0);
            }
            desk.line(|x| gain_height(p, 0.0, x), bright, 2.0);
        }
        Shown::FilterTime => {
            let [a, d] = [s::F_ATTACK, s::F_DECAY].map(|i| envelope_seconds(p[i]).sqrt());
            let a = if p[s::F_ATTACK] > 0.0 { a } else { 0.0 };
            let top = 0.92 * a / (a + d);
            let level = |x: f32| match x < top {
                true => x / top.max(1e-4),
                false => (-4.6 * ((x - top) / (1.0 - top)).powi(2)).exp(),
            };
            desk.combs(|x| (0.0, 0.92 * level(x)), |_| soft(0.3));
            desk.line(|x| 0.92 * level(x), bright, 2.0);
        }
        Shown::Level => {
            let env = Envelope::of(p);
            let [a, h, d, k, _] = env.ends;
            // The part that is turned stands out.
            let part = match held {
                s::ATTACK | s::PUNCH => (0.0, a),
                s::HOLD => (a, h),
                s::DECAY => (h, d),
                s::SUSTAIN => (d, k),
                _ => (k, 1.0),
            };
            let mine = |x: f32| x >= part.0 && x <= part.1;
            let tone = |x: f32| soft(if mine(x) { 0.8 } else { 0.25 });
            desk.combs(|x| (0.0, 0.94 * env.at(x)), tone);
            desk.line(|x| 0.94 * env.at(x), bright, 2.0);
            let mid = |a: f32, b: f32| 0.5 * (a + b);
            let mut words = vec![(mid(0.0, a), "A"), (mid(h, d), "D"), (mid(d, k), "S")];
            words.push((mid(k, 1.0), "R"));
            if h - a > 0.06 {
                words.push((mid(a, h), "H"));
            }
            words.iter_mut().for_each(|w| w.0 = w.0.clamp(0.051, 0.949));
            desk.scale(&words);
        }
        Shown::Touch => {
            let level = |x: f32| 0.94 * (1.0 - p[s::VELOCITY] * (1.0 - x));
            desk.combs(|x| (0.0, level(x)), |_| soft(0.4));
            desk.line(level, bright, 2.0);
            desk.scale(&[(0.0, "SOFT"), (1.0, "HARD")]);
        }
        Shown::Pitch => {
            // Three octaves to either side, over the time the envelope takes: always one of a few, so that a turn of
            // DECAY is seen as one.
            let y = |semitones: f32| 0.5 + semitones / 72.0;
            for octave in -2..=2 {
                desk.rule(
                    y(12.0 * octave as f32),
                    if octave == 0 { 0.2 } else { 0.08 },
                );
            }
            let tune = (48.0 * p[s::SEMI] - 24.0).round();
            let fine = 2.0 * p[s::FINE] - 1.0;
            // FINE and DRIFT are less than a semitone: the picture is closer there.
            let close = if matches!(held, s::FINE | s::DRIFT) {
                12.0
            } else {
                1.0
            };
            let long = envelope_seconds(p[s::PITCH_DECAY]);
            let spans = [(0.25, "0.25 s"), (1.0, "1 s"), (4.0, "4 s"), (16.0, "16 s")];
            let fits = spans.into_iter().find(|&(span, _)| span >= 1.5 * long);
            let (span, end) = match close > 1.0 {
                true => spans[2],
                false => fits.unwrap_or(spans[3]),
            };
            let line = |x: f32| {
                let x = span * x;
                let env = (48.0 * p[s::PITCH_ENV] - 24.0) * (-4.6 * x / long).exp();
                let drift = 0.3 * p[s::DRIFT] * ((2.8 * x).sin() + 0.6 * (6.8 * x + 1.0).sin());
                match close > 1.0 {
                    true => y(close * (fine + drift)),
                    false => y(tune + fine + env),
                }
            };
            desk.combs(|x| (0.5, line(x)), |_| soft(0.3));
            desk.line(line, bright, 2.0);
            desk.scale(&[(0.0, "0"), (1.0, end)]);
        }
        Shown::Glide => {
            let long = glide_seconds(p[s::GLIDE]);
            let y = |x: f32| {
                let t = if long <= 0.0 { 1.0 } else { (x - 0.2) / long };
                0.25 + 0.5 * if x < 0.2 { 0.0 } else { t.clamp(0.0, 1.0) }
            };
            desk.combs(|x| (0.0, y(x)), |_| soft(0.3));
            desk.line(y, bright, 2.0);
            desk.scale(&[(0.2, "0"), (0.7, "0.5 s"), (1.0, "0.8 s")]);
        }
        Shown::Wave if held == s::S_TONE => {
            let at = 300.0 * 66.0_f32.powf(p[s::S_TONE]);
            let gain = |x: f32| match p[s::S_TONE] < 0.999 {
                true => 1.0 / (1.0 + (hz(x) / at).powi(2)).sqrt(),
                false => 1.0,
            };
            desk.spectrum(gain);
            desk.line(|x| height(gain(x)), bright, 2.0);
        }
        Shown::Wave => {
            let wave = |x: f32| 0.8 * (TAU * 1.5 * x).sin();
            let out = |x: f32| match held {
                s::DRIVE => s::picture::taped(p, wave(x)),
                _ => s::picture::shaped(p, wave(x)),
            };
            let y = |v: f32| 0.5 + 0.48 * v;
            desk.rule(0.5, 0.15);
            desk.combs(|x| (0.5, y(out(x))), |_| soft(0.35));
            desk.line(|x| y(wave(x)), desk.tone(gear::ink(desk.cx, 0.4), 1.0), 1.0);
            desk.line(|x| y(out(x)), bright, 2.0);
        }
        Shown::Old => {
            desk.spectrum(|x| s::picture::aged(p, hz(x)));
            desk.line(|x| height(s::picture::aged(p, hz(x))), bright, 2.0);
        }
        Shown::Speed => {
            let speed = match held {
                s::SPEED => s::tape_speed(p[s::SPEED]),
                held => s::texture_speed(p[held]),
            };
            // Above as it is, dim; and under it as long as it lasts now.
            let (n, _) = desk.step();
            let own = (desk.bars)(n);
            let read = |x: f32| {
                let k = (x * n as f32) as usize;
                own.get(k).copied().unwrap_or((0.0, 0.0))
            };
            let at = |mid: f32, half: f32, (a, b): (f32, f32)| (mid + half * a, mid + half * b);
            let grey = desk.tone(gear::ink(desk.cx, 0.4), 1.0);
            desk.combs(|x| at(0.84, 0.15, read(x)), |_| grey);
            desk.combs(
                |x| at(0.33, 0.32, read(x * speed)),
                |_| desk.tone(desk.ink, 1.0),
            );
            if speed > 1.0 {
                let x = desk.at(1.0 / speed, 0.0).x;
                let t = 0.5 * desk.cx.m.t();
                let r = Rect::from_x_y_ranges(x - t..=x + t, desk.field.y_range());
                desk.painter.rect_filled(r, 0.0, white);
            }
        }
        Shown::Wobble => {
            let deep = p[s::WOBBLE] * p[s::WOBBLE];
            // Two seconds, a semitone to either side.
            let y = |x: f32| {
                let t = 2.0 * x;
                0.5 + 0.6 * deep * (0.6 * (TAU * 0.7 * t).sin() + 0.12 * (TAU * 6.4 * t).sin())
            };
            desk.rule(0.5, 0.15);
            desk.combs(|x| (0.5, y(x)), |_| soft(0.35));
            desk.line(y, bright, 2.0);
            desk.scale(&[(0.0, "0"), (0.5, "1 s"), (1.0, "2 s")]);
        }
        Shown::Drops => drops(desk, held, white),
        Shown::Turns => {
            let at = passed(p, 0.0);
            let near = |t: f32, a: f32| 1.0 - (t - a).abs() * 40.0;
            let light = |t: f32| match held {
                // As far as it goes in a second of a sound of two.
                s::C_SPEED => {
                    let on = (t - at).rem_euclid(1.0) <= p[s::C_SPEED].max(0.02);
                    if on { 0.45 } else { 0.0 }
                }
                s::C_WIDTH => {
                    let off = 0.04 * p[s::C_WIDTH];
                    let sides = near(t, at - off).max(near(t, at + off));
                    near(t, at).max(0.7 * sides)
                }
                _ => near(t, at),
            };
            turns(
                desk.painter,
                desk.cx,
                desk.field,
                &desk.known.turns,
                desk.tone(desk.ink, 1.0),
                light,
            );
        }
        Shown::Turn => {
            let all = &desk.known.turns;
            let own = all.get((passed(p, 0.0) * all.len() as f32) as usize);
            let read = |x: f32| match own {
                Some(own) => {
                    own[((x.rem_euclid(1.0) * own.len() as f32) as usize).min(own.len() - 1)]
                }
                None => (TAU * x).sin(),
            };
            let y = |v: f32| 0.5 + 0.3 * v;
            let out = |x: f32| s::picture::turn(p, &read, x);
            desk.rule(0.5, 0.15);
            desk.combs(|x| (0.5, y(out(2.0 * x))), |_| soft(0.35));
            let grey = desk.tone(gear::ink(desk.cx, 0.4), 1.0);
            desk.line(|x| y(read(2.0 * x)), grey, 1.0);
            desk.line(|x| y(out(2.0 * x)), bright, 2.0);
        }
        Shown::Colour => {
            let by = s::formant_semitones(p[s::X_FORMANT]) / 12.0;
            // Ten octaves lie between 20 Hz and 20 kHz.
            let off = by / 1000.0_f32.log2();
            let loud = |x: f32| match (0.0..1.0).contains(&x) {
                true => desk.known.spectrum[((x * BANDS as f32) as usize).min(BANDS - 1)],
                false => 0.0,
            };
            desk.combs(|x| (0.0, 0.8 * loud(x)), |_| desk.tone(desk.ink, 0.22));
            desk.combs(|x| (0.0, 0.8 * loud(x - off)), |_| soft(0.8));
            desk.scale(&[(0.0, "20"), (0.233, "100"), (0.566, "1 k"), (0.9, "10 k")]);
        }
        Shown::Partials => {
            // The partials of a tone a little off the note: where they were, and where they are now.
            let bend = 2.0 * p[s::X_BEND] - 1.0;
            let note = 130.8;
            let x = |hz: f32| (hz / 60.0).log2() / (8_000.0_f32 / 60.0).log2();
            let stick = |hz: f32, h: f32, w: f32, c: Color32| {
                let (a, b) = (desk.at(x(hz), 0.0), desk.at(x(hz), h));
                let w = w * desk.cx.m.t();
                let r = Rect::from_x_y_ranges(a.x - w..=a.x + w, b.y..=a.y);
                desk.painter.rect_filled(r, 0.0, c);
            };
            let grey = desk.tone(gear::ink(desk.cx, 0.35), 1.0);
            for k in 1..=30 {
                let own = note * k as f32 * [1.04, 0.97, 1.02][k % 3];
                let h = 0.92 / (k as f32).powf(0.45);
                stick(own, h, 0.5, grey);
                stick(
                    s::moved_partial(own, note, bend, p[s::X_NOTE]),
                    h,
                    1.6,
                    bright,
                );
            }
        }
        Shown::Blur => {
            let blur = p[s::X_BLUR];
            // Four hits, and how long each stays.
            let long = (4.0 * blur * blur).max(0.02);
            let level = |x: f32| {
                let t = 2.0 * x;
                let into = t.rem_euclid(0.5);
                let own = (-18.0 * into).exp();
                let before = (0..=(t / 0.5) as i32).map(|k| (-(t - 0.5 * k as f32) / long).exp());
                (own, own.max(before.fold(0.0, f32::max)))
            };
            desk.combs(|x| (0.0, 0.94 * level(x).1), |_| soft(0.4));
            desk.combs(|x| (0.0, 0.94 * level(x).0), |_| desk.tone(desk.ink, 0.9));
            desk.line(|x| 0.94 * level(x).1, bright, 2.0);
            desk.scale(&[(0.0, "0"), (0.5, "1 s"), (1.0, "2 s")]);
        }
    }
}

/// Where CYCLES stands in the sound for a head at `at`, in what plays of it.
pub(super) fn passed(p: &[f32], at: f32) -> f32 {
    let (a, b) = (p[s::START].min(p[s::END]), p[s::START].max(p[s::END]));
    let long = (b - a).max(1e-3);
    a + ((at - a).max(0.0) / long + p[s::C_POSITION]).rem_euclid(1.0) * long
}

/// The turns cut out of the sound, one behind the other, the first in front; `light` says how brightly the one at a place
/// (0 … 1) stands out.
pub(super) fn turns(
    painter: &Painter,
    cx: &UiCtx,
    r: Rect,
    all: &[Vec<f32>],
    ink: Color32,
    light: impl Fn(f32) -> f32,
) {
    let m = cx.m;
    if all.is_empty() {
        return;
    }
    // As many as can be told apart, the lit ones always among them.
    let n = all.len().min(24);
    let (wide, high) = (0.2 * r.width(), 0.5 * r.height());
    let faded = f32::from(ink.a()) / 255.0;
    for k in (0..n).rev() {
        let p = k as f32 / (n - 1).max(1) as f32;
        let half = 0.5 / n as f32;
        // The brightest of those this line stands for.
        let (which, lit) = (0..all.len())
            .map(|q| (q, q as f32 / all.len().max(2).saturating_sub(1) as f32))
            .filter(|(_, t)| (t - p).abs() <= half + 0.5 / all.len() as f32)
            .map(|(q, t)| (q, light(t).clamp(0.0, 1.0)))
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap_or((k, 0.0));
        let turn = &all[which];
        let area = Rect::from_min_size(
            pos2(r.left() + wide * p, r.top() + high * (1.0 - p)),
            vec2(r.width() - wide, r.height() - high),
        );
        let line: Vec<Pos2> = (0..=turn.len())
            .map(|q| {
                let v = (turn[q % turn.len()] / 1.9).clamp(-1.0, 1.0);
                let x = area.left() + q as f32 / turn.len() as f32 * area.width();
                pos2(x, area.center().y - 0.5 * area.height() * v)
            })
            .collect();
        let far = ink.gamma_multiply(0.72 - 0.5 * p);
        let white = gear::mix(ink, Color32::WHITE, 0.55).gamma_multiply(faded);
        let tone = gear::mix(far, white, lit);
        painter.add(gear::wire(line, (0.8 + 1.2 * lit) * m.t(), tone));
    }
}

/// The partials of the sound over its time, the low ones at the bottom: the louder, the brighter and the thicker.
pub(super) fn partials(
    painter: &Painter,
    cx: &UiCtx,
    r: Rect,
    all: &[f32],
    (start, span): (f64, f64),
    ink: Color32,
) {
    let rows = s::picture::ROWS;
    if all.len() < super::window::COLUMNS * rows {
        return;
    }
    let cells = (r.width() / cx.m.u(gear::WAVE_STEP) / 1.5) as usize;
    let (w, h) = (r.width() / cells.max(1) as f32, r.height() / rows as f32);
    for q in 0..cells {
        let at = start + (q as f64 + 0.5) / cells as f64 * span;
        let column =
            ((at * super::window::COLUMNS as f64) as usize).min(super::window::COLUMNS - 1);
        for row in 0..rows {
            let a = all[column * rows + row];
            if a < 0.03 {
                continue;
            }
            let c = pos2(
                r.left() + (q as f32 + 0.5) * w,
                r.bottom() - (row as f32 + 0.5) * h,
            );
            let bar = Rect::from_center_size(c, vec2(w + 0.2, h * (0.12 + 0.76 * a)));
            let tone = gear::mix(ink, Color32::WHITE, 0.5 * a * a).gamma_multiply(0.12 + 0.88 * a);
            painter.rect_filled(bar, 0.0, tone);
        }
    }
}

/// The grains of a second (of TEXTURE: of a third of one) as they fall: each as long as it is and as high as its pitch,
/// its own rise and fall under it; beside the line where they would stand without chance.
fn drops(desk: &Desk, held: usize, white: Color32) {
    let p = desk.p;
    let texture = held < s::DENSITY;
    let (span, long, rate) = match texture {
        true => {
            let long = s::grain_seconds(p[s::T_SIZE]);
            (0.8, long, 2.0 / long)
        }
        false => (
            1.0,
            s::grain_seconds(p[s::G_SIZE]),
            s::grains_a_second(p[s::DENSITY]),
        ),
    };
    let n = ((span + long) * rate).ceil().min(260.0) as usize;
    let dice = |k: usize, of: f32| (((k as f32 + 1.0) * of).sin() * 43_758.547).rem_euclid(1.0);
    let both = |k: usize, of: f32| 2.0 * dice(k, of) - 1.0;
    desk.rule(0.5, 0.15);
    let m = desk.cx.m;
    // How high they stand: the more there are at once, the finer.
    let row = m.u(0.6);
    let mut all: Vec<(f32, f32, f32, bool)> = Vec::with_capacity(n);
    for k in 0..n {
        let at = k as f32 / rate - long;
        let (up, off, back) = match texture {
            true => {
                let high = dice(k, 12.9898) < 0.5 * p[s::T_SHIMMER];
                let side = both(k, 78.233) * p[s::T_WIDTH] * 0.3;
                let off = both(k, 39.425) * p[s::T_SCATTER] * 0.12;
                (if high { 0.3 } else { 0.0 } + side * 0.4, off, false)
            }
            false => {
                let deep = p[s::G_PITCH] * p[s::G_PITCH];
                let up = both(k, 12.9898) * (0.36 * deep).max(0.0);
                let side = both(k, 78.233) * p[s::G_SPREAD] * 0.2;
                (
                    up + side,
                    both(k, 39.425) * 0.3 / rate,
                    dice(k, 4.137) < p[s::G_REVERSE],
                )
            }
        };
        all.push(((at + off) / span, long / span, 0.5 + up, back));
    }
    let strength = (14.0 / (long * rate).max(1.0)).clamp(0.12, 0.85);
    for (k, &(x, w, y, back)) in all.iter().enumerate() {
        let steps = ((w * desk.field.width()) / m.u(gear::WAVE_STEP)).clamp(3.0, 60.0) as usize;
        let tone = match back {
            true => desk.tone(gear::ink(desk.cx, 0.9), 0.8 * strength),
            false => {
                let c = gear::mix(desk.ink, Color32::WHITE, 0.1 + 0.3 * dice(k, 91.7));
                desk.tone(c, strength)
            }
        };
        let step = w * desk.field.width() / steps as f32;
        for q in 0..steps {
            let t = (q as f32 + 0.5) / steps as f32;
            // Backwards, a grain leans the other way.
            let lean = if back { 1.0 - t } else { t };
            let bell = (0.5 - 0.5 * (TAU * lean.powf(0.7)).cos()).max(0.05);
            let c = desk.at(x + w * t, y);
            if c.x < desk.field.left() || c.x > desk.field.right() {
                continue;
            }
            let r = Rect::from_center_size(c, vec2(0.64 * step, 2.0 * row * bell));
            desk.painter.rect_filled(r, 0.0, tone);
        }
    }
    // One of them in full, to see how long it is.
    let x = desk.at(0.5 - 0.5 * long / span, 0.0).x;
    let to = desk.at(0.5 + 0.5 * long / span, 0.0).x;
    let y = desk.field.bottom() - m.u(0.1);
    let line = Rect::from_x_y_ranges(x..=to, y - 0.5 * m.t()..=y + 0.5 * m.t());
    desk.painter.rect_filled(line, 0.0, white);
    let end = match texture {
        true => "0.8 s",
        false => "1 s",
    };
    let words = format!("{:.0} ms", 1000.0 * long);
    desk.scale(&[(0.0, "0"), (0.5, &words), (1.0, end)]);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The envelope's picture rises to its top, stands at SUSTAIN and is over at the end, however it is set.
    #[test]
    fn the_envelopes_picture_shows_every_part() {
        for (a, h, d, sus, r) in [
            (0.0, 0.0, 0.6, 1.0, 0.3),
            (0.5, 0.4, 0.5, 0.4, 0.8),
            (1.0, 0.0, 0.0, 0.0, 0.0),
        ] {
            let mut p = s::DEFAULTS;
            for (i, v) in [s::ATTACK, s::HOLD, s::DECAY, s::SUSTAIN, s::RELEASE]
                .into_iter()
                .zip([a, h, d, sus, r])
            {
                p[i] = v;
            }
            let env = Envelope::of(&p);
            assert!(env.ends.windows(2).all(|w| w[0] <= w[1]), "{:?}", env.ends);
            assert!(env.at(0.0) < 0.05 && env.at(1.0) < 0.02 + 0.02 * sus);
            assert!(env.at(env.ends[0]) > 0.98);
            let held = 0.5 * (env.ends[2] + env.ends[3]);
            assert!((env.at(held) - sus).abs() < 0.02);
        }
    }

    /// Every knob of the card that changes the sound has its picture, but for LEVEL and PAN.
    #[test]
    fn every_knob_has_its_picture() {
        for param in 0..s::PARAMS {
            let knob = matches!(
                crate::params::SAMPLER.params[param].kind,
                crate::params::ParamKind::Continuous { .. }
            );
            let none = matches!(
                param,
                s::LEVEL | s::PAN | s::START | s::END | s::LOOP_START | s::LOOP_FADE | s::ROOT
            );
            if knob && param != s::ENABLE {
                assert_eq!(picture(param).is_none(), none, "{param}");
            }
        }
    }
}
