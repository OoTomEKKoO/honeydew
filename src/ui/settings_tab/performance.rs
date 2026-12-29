//! The performance page's displays (owner's go on the picture, 29.12.): what the app costs now and over the last minute,
//! every track's share with its modules under it, and what asked for the most frames ([`crate::ui::usage`]).

use eframe::egui::{Align2, Color32, Id, Painter, Rect, Ui, pos2, vec2};

use crate::metrics::Metrics;
use crate::theme::Tint;
use crate::ui::UiCtx;
use crate::ui::usage::{BINS, TrackLoad, Usage};
use crate::ui::widgets::gear;

/// Heights in U: the display, a track's row, a module's, one that asks for frames.
const NOW: f32 = 7.3;
const TRACK: f32 = 1.5;
const MODULE: f32 = 1.05;
const ASKER: f32 = 1.3;
/// So many that ask for frames show.
const ASKERS: usize = 5;
/// Where the bars begin, from the plate's left, and how far their right end is from its right.
const BARS: [f32; 2] = [6.9, 2.3];
/// The shown numbers follow the sound this often, s.
const LIVE_S: f32 = 0.25;

/// What the page keeps.
#[derive(Default)]
pub(super) struct Shown {
    /// The track whose modules show, by channel id.
    open: Option<i32>,
    /// The tracks by channel id, in the order of their loads as the page opened: they must not swap places while read.
    order: Vec<i32>,
    /// The frame that drew the page last.
    frame: u64,
}

/// One of the page's plates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Plate {
    Now,
    Tracks,
    Askers,
}

pub(super) const PLATES: [(&str, Plate); 3] = [
    ("NOW", Plate::Now),
    ("TRACKS", Plate::Tracks),
    ("WHAT ASKED FOR PICTURES, LAST MINUTE", Plate::Askers),
];

fn percent(load: f32) -> String {
    match 100.0 * load {
        p if p < 0.05 => "0 %".to_owned(),
        p if p < 9.95 => format!("{p:.1} %"),
        p => format!("{p:.0} %"),
    }
}

/// A row of small lamps, lit up to `v`.
fn lamps(p: &Painter, cx: &UiCtx, r: Rect, v: f32, ink: Color32) {
    let m = cx.m;
    gear::glass(p, cx, r, m.u(0.08));
    let hole = r.shrink(m.u(0.1));
    let n = (hole.width() / m.u(0.16)).floor().max(1.0);
    let step = hole.width() / n;
    let lit = (v.clamp(0.0, 1.0) * n).round();
    let off = gear::shade(cx, -0.2);
    for k in 0..n as usize {
        let at = pos2(hole.left() + k as f32 * step, hole.top());
        let lamp = Rect::from_min_size(at, vec2(0.68 * step, hole.height()));
        p.rect_filled(lamp, 0.0, if (k as f32) < lit { ink } else { off });
    }
}

impl Shown {
    /// The page shows in this frame, over `usage`: opened anew, the tracks are put in order.
    pub(super) fn begin(&mut self, ui: &Ui, usage: &Usage) {
        let frame = ui.ctx().cumulative_frame_nr();
        let anew = frame > self.frame + 1;
        self.frame = frame;
        let has = |id: &i32| usage.tracks.iter().any(|t| t.id == *id);
        if anew || self.order.len() != usage.tracks.len() || !self.order.iter().all(has) {
            let mut all: Vec<&TrackLoad> = usage.tracks.iter().collect();
            all.sort_by(|a, b| b.load.total_cmp(&a.load));
            self.order = all.iter().map(|t| t.id).collect();
        }
        (ui.ctx()).request_repaint_after(std::time::Duration::from_secs_f32(LIVE_S));
    }

    fn opened<'a>(&self, usage: &'a Usage) -> Option<&'a TrackLoad> {
        let track = usage.tracks.iter().find(|t| Some(t.id) == self.open)?;
        (!track.modules.is_empty()).then_some(track)
    }

    /// How tall `plate` is, in U.
    pub(super) fn height(&self, plate: Plate, usage: &Usage) -> f32 {
        match plate {
            Plate::Now => NOW,
            Plate::Tracks => {
                let open =
                    (self.opened(usage)).map_or(0.0, |t| MODULE * t.modules.len() as f32 + 0.45);
                TRACK * usage.tracks.len().max(1) as f32 + open
            }
            Plate::Askers => ASKER * usage.askers().len().clamp(1, ASKERS) as f32,
        }
    }

    pub(super) fn show(&mut self, ui: &mut Ui, cx: &UiCtx, r: Rect, plate: Plate, usage: &Usage) {
        gear::front(ui.painter(), cx, r, cx.m.u(0.2));
        match plate {
            Plate::Now => now(ui, cx, r, usage),
            Plate::Tracks => self.tracks(ui, cx, r, usage),
            Plate::Askers => askers(ui, cx, r, usage),
        }
    }

    fn tracks(&mut self, ui: &mut Ui, cx: &UiCtx, r: Rect, usage: &Usage) {
        let m = cx.m;
        let (hi, mid) = (gear::ink(cx, 0.95), gear::ink(cx, 0.72));
        let p = ui.painter().clone();
        let bars = r.left() + m.u(BARS[0])..=r.right() - m.u(BARS[1]);
        let top = usage.tracks.iter().map(|t| t.load).fold(0.05, f32::max);
        let open = self.opened(usage).map(|t| t.id);
        let mut y = r.top();
        let mut tapped = None;
        for (n, id) in self.order.iter().enumerate() {
            let Some(track) = usage.tracks.iter().find(|t| t.id == *id) else {
                continue;
            };
            let line = Rect::from_x_y_ranges(r.x_range(), y..=y + m.u(TRACK));
            y = line.bottom();
            if n > 0 {
                gear::joint(&p, cx, line.x_range(), line.top());
            }
            let key = Id::new("performance track").with(*id);
            let tap = crate::ui::focus::interact(ui, line, key, eframe::egui::Sense::click());
            tap.widget_info(|| {
                eframe::egui::WidgetInfo::labeled(
                    eframe::egui::WidgetType::Button,
                    true,
                    &track.name,
                )
            });
            if tap.clicked() && !track.modules.is_empty() {
                tapped = Some(*id);
            }
            let mark = Rect::from_center_size(
                pos2(line.left() + m.u(0.45), line.center().y),
                vec2(m.u(0.1), m.u(0.8)),
            );
            p.rect_filled(mark, m.u(0.04), track.color);
            let name = line
                .with_min_x(line.left() + m.u(0.8))
                .with_max_x(line.left() + m.u(BARS[0] - 0.3));
            gear::label(&p, cx, name, Align2::LEFT_CENTER, &track.name, 10, hi);
            let bar = Rect::from_x_y_ranges(
                bars.clone(),
                line.center().y - m.u(0.28)..=line.center().y + m.u(0.28),
            );
            lamps(&p, cx, bar, track.load / top, track.color);
            let end = line.with_max_x(line.right() - m.u(0.45));
            let text = percent(track.load);
            gear::label(&p, cx, end, Align2::RIGHT_CENTER, &text, 10, hi);
            if open != Some(*id) {
                continue;
            }
            let h = m.u(MODULE * track.modules.len() as f32 + 0.2);
            let hole =
                Rect::from_x_y_ranges(r.left() + m.u(0.26)..=r.right() - m.u(0.26), y..=y + h);
            y = hole.bottom() + m.u(0.25);
            gear::glass(&p, cx, hole, m.u(0.18));
            let most = (track.modules.iter()).map(|x| x.1).fold(1e-4, f32::max);
            for (k, (name, load)) in track.modules.iter().enumerate() {
                let top = hole.top() + m.u(0.1 + MODULE * k as f32);
                let line = Rect::from_x_y_ranges(r.x_range(), top..=top + m.u(MODULE));
                let label = line
                    .with_min_x(r.left() + m.u(0.8))
                    .with_max_x(r.left() + m.u(BARS[0] - 0.3));
                gear::label(&p, cx, label, Align2::LEFT_CENTER, name, 9, mid);
                let whole = Rect::from_x_y_ranges(
                    bars.clone(),
                    line.center().y - m.u(0.09)..=line.center().y + m.u(0.09),
                )
                .shrink2(vec2(m.u(0.1), 0.0));
                p.rect_filled(whole, m.u(0.05), gear::ink(cx, 0.08));
                let lit = whole.with_max_x(whole.left() + whole.width() * load / most);
                p.rect_filled(lit, m.u(0.05), track.color.gamma_multiply(0.85));
                let end = line.with_max_x(line.right() - m.u(0.45));
                gear::label(&p, cx, end, Align2::RIGHT_CENTER, &percent(*load), 9, mid);
            }
        }
        if let Some(id) = tapped {
            self.open = (self.open != Some(id)).then_some(id);
            crate::haptics::expand(ui.ctx(), self.open.is_some());
            ui.ctx().request_repaint();
        }
    }
}

/// The four numbers, and the sound's load over the last minute.
fn now(ui: &Ui, cx: &UiCtx, r: Rect, usage: &Usage) {
    let m: &Metrics = cx.m;
    let p = ui.painter();
    let (hi, mid, low) = (gear::ink(cx, 0.95), gear::ink(cx, 0.72), gear::ink(cx, 0.5));
    let window = r.shrink(m.u(0.26));
    gear::glass(p, cx, window, m.u(0.2));
    let (fps, ms) = usage.frames.shown;
    let load = format!("{:.0}", 100.0 * usage.load.clamp(0.0, 1.0));
    let cells = [
        ("SOUND", load, "%"),
        (
            "PICTURES",
            fps.map_or("-".to_owned(), |f| format!("{f:.0}")),
            "FPS",
        ),
        ("DRAWING", format!("{ms:.1}"), "ms"),
        ("DROPOUTS", usage.underruns.to_string(), ""),
    ];
    let w = window.width() / 4.0;
    for (i, (name, value, unit)) in cells.iter().enumerate() {
        let cell = Rect::from_min_size(
            pos2(
                window.left() + i as f32 * w + m.u(0.4),
                window.top() + m.u(0.3),
            ),
            vec2(w - m.u(0.5), m.u(1.9)),
        );
        let head = cell.with_max_y(cell.top() + m.u(0.6));
        gear::label(p, cx, head, Align2::LEFT_CENTER, name, 7, low);
        let line = cell.with_min_y(cell.top() + m.u(0.65));
        gear::label(p, cx, line, Align2::LEFT_CENTER, value, 17, hi);
        let after = line.left() + gear::width(p, cx, value, 17.0) + m.u(0.15);
        let unit_at = line.with_min_x(after).with_min_y(line.top() + m.u(0.2));
        gear::label(p, cx, unit_at, Align2::LEFT_CENTER, unit, 8, mid);
    }
    let graph = Rect::from_min_max(
        pos2(window.left() + m.u(0.4), window.top() + m.u(2.7)),
        pos2(window.right() - m.u(0.4), window.bottom() - m.u(0.8)),
    );
    for k in 0..=2 {
        let y = graph.bottom() - graph.height() * k as f32 / 2.0;
        p.hline(graph.x_range(), y, (1.0 / m.ppp(), gear::ink(cx, 0.1)));
    }
    let step = graph.width() / BINS as f32;
    let (green, red) = (gear::hue(Tint::Green), gear::hue(Tint::Red));
    let time = ui.input(|i| i.time);
    for (k, v) in usage.minute(time).enumerate() {
        let x = graph.left() + (k as f32 + 0.5) * step;
        let h = (graph.height() * v).max(1.0 / m.ppp());
        let bar = Rect::from_x_y_ranges(
            x - 0.38 * step..=x + 0.38 * step,
            graph.bottom() - h..=graph.bottom(),
        );
        p.rect_filled(bar, 0.0, if v > 0.85 { red } else { green });
    }
    let foot = Rect::from_min_max(graph.left_bottom(), pos2(graph.right(), window.bottom()));
    gear::label(p, cx, foot, Align2::LEFT_CENTER, "1 MINUTE AGO", 7, low);
    gear::label(p, cx, foot, Align2::RIGHT_CENTER, "NOW", 7, low);
}

fn askers(ui: &Ui, cx: &UiCtx, r: Rect, usage: &Usage) {
    let m = cx.m;
    let p = ui.painter();
    let all = usage.askers();
    let line = |i: usize| {
        let top = r.top() + m.u(ASKER) * i as f32;
        Rect::from_x_y_ranges(r.x_range(), top..=top + m.u(ASKER)).shrink2(vec2(m.u(0.45), 0.0))
    };
    let (hi, mid) = (gear::ink(cx, 0.95), gear::ink(cx, 0.72));
    if all.is_empty() {
        gear::label(p, cx, line(0), Align2::LEFT_CENTER, "Nothing", 10, mid);
    }
    for (i, (name, sum, most)) in all.iter().take(ASKERS).enumerate() {
        let line = line(i);
        if i > 0 {
            gear::joint(p, cx, r.x_range(), line.top());
        }
        gear::label(p, cx, line, Align2::LEFT_CENTER, name, 10, hi);
        let text = match most {
            1 => format!("{sum}, 1 a second"),
            most => format!("{sum}, up to {most} a second"),
        };
        gear::label(p, cx, line, Align2::RIGHT_CENTER, &text, 9, mid);
    }
}
