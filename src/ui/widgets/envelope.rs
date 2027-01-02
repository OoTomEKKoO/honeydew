//! One look and one hand for every envelope (owner, 30.12.: "Envelope Optik auch überall gleich"): a ruler of time over a
//! grid, bars and a line, points to pull at the ends of the stages, a ring in the middle of each to bend it, the part that
//! is held tinted, and a light line where a note is in it.
//!
//! Time runs over the window by ear, short stages wide and long ones close: a millisecond and five seconds are both there
//! to be taken hold of. How much time fits goes in steps, and never less while a hand is on it, or the ground would move
//! under the finger.

use eframe::egui::{Align2, Color32, Id, Pos2, Rect, Sense, Stroke, Ui, pos2, vec2};

use super::gear;
use crate::ui::UiCtx;

pub const ATTACK: usize = 0;
pub const HOLD: usize = 1;
pub const DECAY: usize = 2;
pub const SUSTAIN: usize = 3;
pub const RELEASE: usize = 4;
/// How rise, fall and release bend; ½ is as the stage goes by itself.
pub const BENDS: [usize; 3] = [5, 6, 7];

/// The knobs of an envelope by the places above, 0 … 1.
pub type Values = [f32; 8];

/// What an envelope's window knows of the envelope it shows.
pub struct Look<'a> {
    /// How long stage [`ATTACK`], [`HOLD`], [`DECAY`] or [`RELEASE`] takes with its knob at a value (s).
    pub secs: &'a dyn Fn(usize, f32) -> f32,
    /// How much of its way stage 0 (rise), 1 (fall) or 2 (release) with this bend has gone after this part of its time.
    pub way: &'a dyn Fn(usize, f32, f32) -> f32,
    /// How high in the window nothing and all of it stand.
    pub reach: (f32, f32),
    pub ink: Color32,
    /// It has a release; without one the window ends while the key is held.
    pub release: bool,
    /// Where a note is in it: whole numbers are the stages (rise, hold, fall, held, release), the rest the way in it.
    pub now: Option<f32>,
}

/// Where the held key's part ends, and how much of the window is there for the stages before it: with a release, and
/// without.
const HELD_TO: [f32; 2] = [0.72, 1.0];
const BEFORE: [f32; 2] = [0.67, 0.94];
/// How near a finger comes to a point or a ring, in U.
const REACH: f32 = 0.85;
/// A stage narrower than this has no room for its ring, in U.
const RING_ROOM: f32 = 0.9;

const SPANS: [f32; 7] = [0.2, 0.5, 1.0, 2.0, 5.0, 10.0, 20.0];

/// The times of a window: how much it shows before the key goes up and after.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Axis {
    before: f32,
    after: f32,
    /// Which of [`HELD_TO`] and [`BEFORE`].
    kind: usize,
}

/// Where a time stands on its part of the window, 0 … 1, `span` seconds at its end; and back.
fn place(t: f32, span: f32) -> f32 {
    (t.max(0.0) / SHORT).ln_1p() / (span / SHORT).ln_1p()
}
fn time_at(x: f32, span: f32) -> f32 {
    SHORT * (x.clamp(0.0, 1.0) * (span / SHORT).ln_1p()).exp_m1()
}
/// What is much shorter than this lies evenly, what is longer by ear (s).
const SHORT: f32 = 0.005;

impl Axis {
    fn of(times: [f32; 4], release: bool) -> Self {
        let step = |t: f32| *SPANS.iter().find(|&&s| s >= t).unwrap_or(&SPANS[6]);
        Self {
            before: step(times[0] + times[1] + times[2]),
            after: step(times[3]),
            kind: usize::from(!release),
        }
    }

    fn held_to(&self) -> f32 {
        HELD_TO[self.kind]
    }

    fn wide(&self) -> f32 {
        BEFORE[self.kind]
    }

    fn x(&self, t: f32) -> f32 {
        self.wide() * place(t, self.before)
    }

    fn out(&self, t: f32) -> f32 {
        self.held_to() + (1.0 - self.held_to()) * place(t, self.after)
    }
}

/// The way `of` a stage that falls as it is drawn: one that stays up to the last and then drops, or is not down yet when its
/// time is over, comes down to its point in an even bow, where the true line would fall upon it like a wall (owner, 31.12.
/// and 2.1.). The true line is left from its middle on, or later, where it is steep enough to get there by itself.
fn landed(of: &dyn Fn(f32) -> f32, t: f32) -> f32 {
    if t <= 0.5 {
        return of(t);
    }
    // What is left at `x`, and how far it would go from there as quickly as it goes there.
    let at = |x: f32| (1.0 - of(x), (of(x) - of(x - 0.01)) * (1.0 - x) / 0.01);
    let Some(from) = (50..100)
        .map(|x| x as f32 / 100.0)
        .find(|x| at(*x).1 < at(*x).0)
    else {
        return of(t);
    };
    if t <= from {
        return of(t);
    }
    let (left, falls) = at(from);
    let u = (1.0 - t) / (1.0 - from);
    of(t).max(1.0 - u * (2.0 * left - falls + (falls - left) * u))
}

/// The envelope as it lies on its axis.
struct Drawn<'a, 'b> {
    v: &'a Values,
    look: &'a Look<'b>,
    axis: Axis,
    times: [f32; 4],
}

impl<'a, 'b> Drawn<'a, 'b> {
    fn new(v: &'a Values, look: &'a Look<'b>, axis: Axis) -> Self {
        let times = [ATTACK, HOLD, DECAY, RELEASE].map(|k| (look.secs)(k, v[k]));
        Self {
            v,
            look,
            axis,
            times,
        }
    }

    /// The ends of rise, hold and fall, where the key goes up and where it is out.
    fn ends(&self) -> [f32; 5] {
        let [a, h, d, r] = self.times;
        [
            self.axis.x(a),
            self.axis.x(a + h),
            self.axis.x(a + h + d),
            self.axis.held_to(),
            self.axis.out(r),
        ]
    }

    fn level(&self, x: f32) -> f32 {
        let [a, h, d, r] = self.times;
        let ends = self.ends();
        let sustain = self.v[SUSTAIN];
        let way = |k: usize, t: f32| {
            let of = |t: f32| (self.look.way)(k, self.v[BENDS[k]], t);
            let t = t.clamp(0.0, 1.0);
            match k {
                0 => of(t),
                _ => landed(&of, t),
            }
        };
        let up = self.axis.held_to();
        if x >= up && self.look.release {
            let t = time_at((x - up) / (1.0 - up), self.axis.after);
            return sustain * (1.0 - way(2, t / r.max(1e-6)));
        }
        let t = time_at(x / self.axis.wide(), self.axis.before);
        if x < ends[0] {
            way(0, t / a.max(1e-6))
        } else if x < ends[1] {
            1.0
        } else if x < ends[2] {
            1.0 + (sustain - 1.0) * way(1, (t - a - h) / d.max(1e-6))
        } else {
            sustain
        }
    }

    /// The points a hand pulls: the tops of rise and hold, the ends of fall and held key, the end.
    fn points(&self) -> Vec<Pos2> {
        let s = self.v[SUSTAIN];
        let [a, h, d, up, out] = self.ends();
        let mut all = vec![pos2(a, 1.0), pos2(h, 1.0), pos2(d, s)];
        if self.look.release {
            all.extend([pos2(up, s), pos2(out, 0.0)]);
        }
        all
    }

    /// The rings, of the stages that are wider than `least` and go anywhere.
    fn rings(&self, least: f32) -> [Option<Pos2>; 3] {
        let [a, h, d, up, out] = self.ends();
        let s = self.v[SUSTAIN];
        let ring = |from: f32, to: f32, high: f32| {
            let x = 0.5 * (from + to);
            (to - from > least && high > 0.05).then(|| pos2(x, self.level(x)))
        };
        [
            ring(0.0, a, 1.0),
            ring(h, d, 1.0 - s),
            ring(up, out, if self.look.release { s } else { 0.0 }),
        ]
    }

    /// Where a note stands (see [`Look::now`]).
    fn at(&self, now: f32) -> f32 {
        let (stage, t) = (now.floor(), now.fract());
        let [a, h, d, r] = self.times;
        match stage as i32 {
            i32::MIN..=0 => self.axis.x(t * a),
            1 => self.axis.x(a + t * h),
            2 => self.axis.x(a + h + t * d),
            3 => {
                let from = self.axis.x(a + h + d);
                from + t * (self.axis.held_to() - from)
            }
            _ => self.axis.out(t * r),
        }
    }
}

/// What a finger holds, how far beside it the finger lies, and the times the window had as it came down.
#[derive(Clone, Copy)]
struct Hold {
    what: usize,
    off: eframe::egui::Vec2,
    axis: Axis,
    moved: bool,
}

/// Whether a hand is on the envelope under `id`.
pub fn held(ui: &Ui, id: Id) -> bool {
    ui.data(|d| d.get_temp::<Hold>(id.with("hold")).is_some())
}

/// The knob whose stage takes `t` seconds.
fn knob_for(secs: &dyn Fn(usize, f32) -> f32, k: usize, t: f32) -> f32 {
    let (mut low, mut high) = (0.0, 1.0);
    for _ in 0..24 {
        let mid = 0.5 * (low + high);
        if secs(k, mid) < t {
            low = mid;
        } else {
            high = mid;
        }
    }
    // As good as nothing is nothing.
    if high < 1e-3 || t < 0.6e-3 { 0.0 } else { high }
}

/// The envelope over `rect` with its ruler, and the hand on it; which of `v` it moved. The glass is the caller's.
pub fn edit(
    ui: &mut Ui,
    cx: &UiCtx,
    (id, rect): (Id, Rect),
    v: &mut Values,
    look: &Look,
) -> Vec<usize> {
    let m = cx.m;
    let field = field(cx, rect);
    let hold_id = id.with("hold");
    let mut hold: Option<Hold> = ui.data(|d| d.get_temp(hold_id));
    let times = [ATTACK, HOLD, DECAY, RELEASE].map(|k| (look.secs)(k, v[k]));
    let mut axis = Axis::of(times, look.release);
    if let Some(h) = &mut hold {
        axis.before = axis.before.max(h.axis.before);
        axis.after = axis.after.max(h.axis.after);
        h.axis = axis;
    }
    let smooth = |what: &str, v: f32| {
        let to = ui
            .ctx()
            .animate_value_with_time(id.with(what), v.ln(), 0.14);
        to.exp()
    };
    let axis = Axis {
        before: smooth("before", axis.before),
        after: smooth("after", axis.after),
        ..axis
    };
    let (low, high) = look.reach;
    let on = |p: Pos2| {
        pos2(
            field.left() + p.x * field.width(),
            field.bottom() - (low + (high - low) * p.y).clamp(0.0, 1.0) * field.height(),
        )
    };
    let least = m.u(RING_ROOM) / field.width();
    let r = ui.interact(rect, id, Sense::click_and_drag());
    let hand = (r.interact_pointer_pos()).filter(|_| r.is_pointer_button_down_on());
    let mut changed = Vec::new();
    match hand {
        Some(p) => {
            let drawn = Drawn::new(v, look, axis);
            let first = hold.is_none();
            let now = hold.or_else(|| {
                let rings = drawn.rings(least);
                let points = drawn.points().into_iter().map(Some).enumerate();
                (points.chain((5..).zip(rings)))
                    .filter_map(|(k, q)| Some((k, on(q?) - p)))
                    .filter(|(_, off)| off.length() < m.u(REACH))
                    // Two on one place: the later one, that has room to its right.
                    .min_by(|a, b| {
                        let far = |x: &(usize, eframe::egui::Vec2)| (x.1.length(), 9 - x.0);
                        let (a, b) = (far(a), far(b));
                        a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))
                    })
                    .map(|(what, off)| Hold {
                        what,
                        off,
                        axis,
                        moved: false,
                    })
            });
            hold = now;
            if first && now.is_some() {
                crate::haptics::play(ui.ctx(), crate::haptics::Kind::DragStart);
            }
            let by = ui.input(|i| i.pointer.delta());
            if let Some(h) = &mut hold
                && by != eframe::egui::Vec2::ZERO
            {
                h.moved = true;
                let q = p + h.off;
                let x = ((q.x - field.left()) / field.width()).clamp(0.0, 1.0);
                let up = (field.bottom() - q.y) / field.height();
                let up = ((up - low) / (high - low)).clamp(0.0, 1.0);
                let t = time_at((x / axis.wide()).min(1.0), axis.before);
                let [a, hold_s, ..] = drawn.times;
                let was = *v;
                let mut put = |k: usize, to: f32| {
                    if v[k] != to {
                        v[k] = to;
                        changed.push(k);
                    }
                };
                let knob = |k: usize, t: f32| knob_for(look.secs, k, t);
                let level = (high - low).abs() > 0.02;
                match h.what {
                    0 => put(ATTACK, knob(ATTACK, t)),
                    1 => put(HOLD, knob(HOLD, t - a)),
                    2 => {
                        put(DECAY, knob(DECAY, t - a - hold_s));
                        if level {
                            put(SUSTAIN, up);
                        }
                    }
                    3 if level => put(SUSTAIN, up),
                    3 => {}
                    4 => {
                        let x = ((x - axis.held_to()) / (1.0 - axis.held_to())).max(0.0);
                        put(RELEASE, knob(RELEASE, time_at(x, axis.after)));
                    }
                    ring => {
                        // Up is up, whichever way the stage goes and the window stands.
                        let stage = ring - 5;
                        let k = BENDS[stage];
                        let now = was[k];
                        let more = (look.way)(stage, (now + 0.05).min(1.0), 0.5)
                            - (look.way)(stage, (now - 0.05).max(0.0), 0.5);
                        let rises = if stage == 0 { more } else { -more };
                        let sign = rises.signum() * (high - low).signum();
                        put(
                            k,
                            (now - sign * 0.8 * by.y / field.height()).clamp(0.0, 1.0),
                        );
                    }
                }
                if !changed.is_empty() {
                    crate::haptics::fine(ui.ctx());
                }
            }
        }
        None => {
            // A ring tapped twice stands straight again.
            if r.double_clicked()
                && let Some(p) = r.interact_pointer_pos()
            {
                let rings = Drawn::new(v, look, axis).rings(least);
                for (ring, k) in rings.iter().zip(BENDS) {
                    if ring.is_some_and(|q| on(q).distance(p) < m.u(REACH)) && v[k] != 0.5 {
                        v[k] = 0.5;
                        changed.push(k);
                        crate::haptics::play(ui.ctx(), crate::haptics::Kind::Off);
                    }
                }
            }
            hold = None;
        }
    }
    ui.data_mut(|d| match hold {
        Some(h) => {
            d.insert_temp(hold_id, h);
        }
        None => d.remove::<Hold>(hold_id),
    });
    let drawn = Drawn::new(v, look, axis);
    paint(ui, cx, field, &drawn, hold.map(|h| h.what), least);
    if let Some(now) = look.now.filter(|n| n.is_finite()) {
        crate::ui::anim::follows(ui.ctx(), id.with("now"), now);
    }
    changed
}

/// The part of `rect` the line is drawn in: under the ruler, and clear of the edges.
fn field(cx: &UiCtx, rect: Rect) -> Rect {
    let m = cx.m;
    Rect::from_min_max(
        rect.min + vec2(m.u(0.4), m.u(0.72)),
        rect.max - vec2(m.u(0.4), m.u(0.3)),
    )
}

/// How a time is written on a ruler.
pub fn word(t: f32) -> String {
    match t {
        0.0 => "0".to_owned(),
        t if t < 1.0 => format!("{:.0} ms", 1000.0 * t),
        t => format!("{t:.0} s"),
    }
}

const TIMES: [f32; 10] = [0.0, 0.01, 0.05, 0.1, 0.2, 0.5, 1.0, 2.0, 5.0, 10.0];

fn paint(ui: &Ui, cx: &UiCtx, field: Rect, drawn: &Drawn, hold: Option<usize>, least: f32) {
    let m = cx.m;
    let painter = ui.painter().with_clip_rect(
        ui.clip_rect()
            .intersect(field.expand2(vec2(m.u(0.4), m.u(0.72)))),
    );
    let ink = drawn.look.ink;
    let (low, high) = drawn.look.reach;
    let y = |v: f32| field.bottom() - (low + (high - low) * v).clamp(0.0, 1.0) * field.height();
    let x = |v: f32| field.left() + v * field.width();
    let ends = drawn.ends();

    // The time the key is held: tinted over the line, and its bars stronger under it, so that nothing is painted twice.
    let held = x(ends[2])..=x(ends[3]);
    let level = y(drawn.level(0.5 * (ends[2] + ends[3])));
    let kept = match high > low {
        true => field.top()..=level,
        false => level..=field.bottom(),
    };
    painter.rect_filled(
        Rect::from_x_y_ranges(held.clone(), kept),
        0.0,
        ink.gamma_multiply(0.11),
    );
    // The ruler and its lines.
    let row = field.top() - m.u(0.62)..=field.top() - m.u(0.12);
    let mut free = f32::NEG_INFINITY;
    let mut mark = |at: f32, word: &str, strong: bool| {
        let line = Rect::from_x_y_ranges(at..=at + 0.5 * m.t(), field.y_range());
        let light = if strong { 0.2 } else { 0.1 };
        painter.rect_filled(line, 0.0, gear::grid(cx, Color32::WHITE, light));
        let wide = gear::width(&painter, cx, word, 7.0);
        if at > free && at + wide < field.right() + m.u(0.3) {
            let r = Rect::from_x_y_ranges(at..=at + wide + m.u(0.2), row.clone());
            let ink = gear::ink(cx, if strong { 0.8 } else { 0.55 });
            gear::label(&painter, cx, r, Align2::LEFT_CENTER, word, 7, ink);
            free = at + wide + m.u(0.35);
        }
    };
    for t in TIMES {
        let at = drawn.axis.x(t);
        if at < drawn.axis.wide() - 0.02 {
            mark(x(at), &word(t), t == 0.0);
        }
    }
    if drawn.look.release {
        mark(x(drawn.axis.held_to()), "UP", true);
    }
    for t in TIMES[2..].iter().filter(|_| drawn.look.release) {
        let at = drawn.axis.out(*t);
        if at < 0.99 {
            mark(x(at), &word(*t), false);
        }
    }
    for q in 1..4 {
        let at = field.top() + field.height() * q as f32 / 4.0;
        let line = Rect::from_x_y_ranges(field.x_range(), at..=at + 0.5 * m.t());
        painter.rect_filled(line, 0.0, gear::grid(cx, Color32::WHITE, 0.05));
    }

    // The bars and the line; the line has a point at every end of a stage, however short it is.
    let step = m.u(gear::WAVE_STEP);
    let n = ((field.width() / step) as usize).max(1);
    for q in 0..n {
        let at = (q as f32 + 0.5) / n as f32;
        let (a, b) = (y(drawn.level(at)), y(0.0));
        let bar =
            Rect::from_x_y_ranges(x(at) - 0.3 * step..=x(at) + 0.3 * step, a.min(b)..=a.max(b));
        let light = if held.contains(&x(at)) { 0.4 } else { 0.26 };
        painter.rect_filled(bar, 0.0, ink.gamma_multiply(light));
    }
    let count = (field.width() / (0.5 * m.t()).max(0.5)).clamp(64.0, 500.0) as usize;
    let mut line: Vec<Pos2> = (0..=count)
        .map(|k| k as f32 / count as f32)
        .map(|v| pos2(v, drawn.level(v)))
        .collect();
    line.extend(drawn.points());
    line.push(pos2(0.0, 0.0));
    line.sort_by(|a, b| a.x.total_cmp(&b.x));
    let line = line.iter().map(|p| pos2(x(p.x), y(p.y))).collect();
    painter.add(gear::wire(line, 1.8 * m.t(), ink));

    for (k, ring) in drawn.rings(least).iter().enumerate() {
        if let Some(q) = ring {
            let c = pos2(x(q.x), y(q.y));
            let big = if hold == Some(5 + k) { 0.2 } else { 0.14 };
            painter.circle_filled(c, m.u(big), gear::shade(cx, -0.5));
            painter.circle_stroke(c, m.u(big), Stroke::new(m.t(), ink));
        }
    }
    if let Some(now) = drawn.look.now.filter(|n| n.is_finite()) {
        let at = drawn.at(now);
        let line =
            Rect::from_x_y_ranges(x(at) - 0.5 * m.t()..=x(at) + 0.5 * m.t(), field.y_range());
        painter.rect_filled(line, 0.0, Color32::from_white_alpha(120));
        let c = pos2(x(at), y(drawn.level(at)));
        painter.circle_filled(c, m.u(0.12), gear::mix(ink, Color32::WHITE, 0.7));
    }
    for (k, q) in drawn.points().iter().enumerate() {
        let size = if hold == Some(k) { 0.3 } else { 0.22 };
        gear::grip(&painter, cx, pos2(x(q.x), y(q.y)), m.u(size), Some(ink));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn secs(k: usize, v: f32) -> f32 {
        if k == HOLD && v <= 0.0 {
            return 0.0;
        }
        0.001 * 5000.0_f32.powf(v)
    }

    /// The knob a point's place stands for is the one that puts it there, and the line goes through every point.
    #[test]
    fn a_point_stands_where_its_knob_has_it() {
        let way = |_: usize, _: f32, t: f32| t;
        let look = Look {
            secs: &secs,
            way: &way,
            reach: (0.0, 1.0),
            ink: Color32::WHITE,
            release: true,
            now: None,
        };
        let v = [0.3, 0.27, 0.6, 0.4, 0.5, 0.5, 0.5, 0.5];
        let axis = Axis::of([ATTACK, HOLD, DECAY, RELEASE].map(|k| secs(k, v[k])), true);
        let d = Drawn::new(&v, &look, axis);
        let ends = d.ends();
        let t = time_at(ends[1] / axis.wide(), axis.before) - d.times[0];
        assert!((knob_for(&secs, HOLD, t) - v[HOLD]).abs() < 0.01);
        let t = time_at((ends[4] - ends[3]) / (1.0 - ends[3]), axis.after);
        assert!((knob_for(&secs, RELEASE, t) - v[RELEASE]).abs() < 0.01);
        assert_eq!(knob_for(&secs, HOLD, 0.0), 0.0);
        for p in d.points() {
            assert!((d.level(p.x) - p.y).abs() < 0.02, "{p:?}");
        }
        assert!(ends.is_sorted() && d.at(1.5) > ends[0] && d.at(4.5) > ends[3]);
    }

    /// However far DECAY and RELEASE are bent, the line comes to its point evenly and does not drop to it (owner, twice).
    #[test]
    fn a_bent_fall_is_drawn_without_a_wall() {
        use honeydew_audio::wavetable_osc as w;
        for k in 0..=20 {
            let bend = k as f32 / 20.0;
            let decay = |t: f32| 1.0 - w::fall((-4.6 * t).exp(), bend);
            let release = |t: f32| 1.0 - w::fall(1.0 - t, bend);
            let bar = |t: f32| crate::song::mods::bent_stage(1, bend, t);
            for (name, of) in [
                ("decay", &decay as &dyn Fn(f32) -> f32),
                ("release", &release),
                ("bar", &bar),
            ] {
                let line: Vec<f32> = (0..=200).map(|x| landed(of, x as f32 / 200.0)).collect();
                assert!((line[200] - 1.0).abs() < 1e-3, "{name} {bend}");
                for (x, d) in line.windows(2).enumerate().skip(100) {
                    let step = d[1] - d[0];
                    assert!((-1e-4..0.025).contains(&step), "{name} {bend} {x}: {step}");
                }
            }
        }
    }
}
