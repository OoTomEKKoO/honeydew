//! The window of an Analyzer, pulled out of its card (owner, 1.1.): only the picture, floating over everything, so that one
//! can turn at a sound anywhere and watch it. A finger on it moves it, one at its lower right corner draws it larger or
//! smaller, each way as it likes; the X closes it. It can not be made small and laid aside, and no other module has one.

use eframe::egui::{Area, Color32, Context, Id, Order, Rect, Sense, Ui, Vec2, pos2, vec2};
use honeydew_audio::analyzer::{ANALYZER, PARAMS};
use honeydew_audio::device::{ModuleKey, ModuleMeter};

use crate::panels::{AnalyzerScreen, analyzer_tempo};
use crate::song::Song;
use crate::theme::channel_color;
use crate::ui::widgets::gear;
use crate::ui::{Touch, UiCtx, touches};

/// The least it can be, in U.
const LEAST: Vec2 = vec2(6.0, 4.0);

/// The window that is out: of which module, and where it stands.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pinned {
    channel: i32,
    instance_id: i32,
}

fn id() -> Id {
    Id::new("pinned window")
}

/// Where the last one stood: the next one opens there.
fn place_id() -> Id {
    id().with("place")
}

/// The card of module `instance_id` in the open rack wants its window out.
pub(crate) fn ask(ctx: &Context, instance_id: i32) {
    ctx.data_mut(|d| d.insert_temp(id().with("asked"), instance_id));
    ctx.request_repaint();
}

/// Where it stands, if it is out.
#[cfg(test)]
pub(crate) fn place(ctx: &Context) -> Option<Rect> {
    let out = ctx.data(|d| d.get_temp::<Pinned>(id())).is_some();
    out.then(|| ctx.data(|d| d.get_temp(place_id())))?
}

/// Where the pin of the card in sight is.
#[cfg(test)]
pub(crate) fn pin_id() -> Id {
    Id::new("analyzer pin")
}

#[cfg(test)]
pub(crate) fn pin(ctx: &Context) -> Option<eframe::egui::Pos2> {
    ctx.data(|d| d.get_temp(pin_id()))
}

/// Keeps `r` on the screen and not smaller than it can be read.
fn within(r: Rect, screen: Rect, least: Vec2) -> Rect {
    let size = r.size().max(least).min(screen.size());
    let most = (screen.max - size).max(screen.min);
    Rect::from_min_size(r.min.clamp(screen.min, most), size)
}

/// Draws the window that is out. `racked`: the channel whose rack is open; `meters`: what the audio last said, if it runs.
pub(crate) fn show(
    ctx: &Context,
    cx: &UiCtx,
    song: &Song,
    racked: Option<usize>,
    meters: Option<&[ModuleMeter]>,
) {
    let asked: Option<i32> = ctx.data_mut(|d| d.remove_temp(id().with("asked")));
    if let Some((instance_id, c)) = asked.zip(racked.and_then(|c| song.channels.get(c))) {
        let new = Pinned {
            channel: c.id,
            instance_id,
        };
        // Its own pin puts it back.
        ctx.data_mut(|d| match d.get_temp::<Pinned>(id()) == Some(new) {
            true => d.remove::<Pinned>(id()),
            false => d.insert_temp(id(), new),
        });
    }
    let Some(pinned) = ctx.data(|d| d.get_temp::<Pinned>(id())) else {
        return;
    };
    let found = (song.channels.iter().enumerate())
        .find(|(_, c)| c.id == pinned.channel)
        .and_then(|(k, c)| Some((k, c, c.rack.get(pinned.instance_id)?)))
        .filter(|(.., m)| m.type_id == ANALYZER && m.params.len() >= PARAMS);
    let Some((index, channel, module)) = found else {
        ctx.data_mut(|d| d.remove::<Pinned>(id()));
        return;
    };

    let m = cx.m;
    let screen = ctx.content_rect().shrink(m.u(0.2));
    let least = vec2(m.u(LEAST.x), m.u(LEAST.y));
    let first = || {
        let size = vec2(m.u(13.0).min(0.7 * screen.width()), m.u(6.5));
        Rect::from_min_size(pos2(screen.right() - size.x, screen.top() + m.u(3.0)), size)
    };
    let place = ctx.data(|d| d.get_temp::<Rect>(place_id()));
    let mut r = within(place.unwrap_or_else(first), screen, least);
    let on = module.params[0] >= 0.5;
    if on {
        honeydew_audio::filter::view::look();
    }
    let key = ModuleKey {
        channel: index,
        instance_id: pinned.instance_id,
    };
    let slab = (meters.filter(|_| on))
        .and_then(|all| all.iter().find(|m| m.key == key))
        .map(|m| std::sync::Arc::<[f32]>::from(&m.analysis[..]));
    // As in the card: only what changes asks for the next frame.
    let shown_id = id().with("shown");
    let shown: Option<std::sync::Arc<[f32]>> = ctx.data(|d| d.get_temp(shown_id));
    if let Some(slab) = slab.clone().filter(|s| Some(s) != shown.as_ref()) {
        let millis = if crate::app::eco_screen(ctx) { 33 } else { 16 };
        ctx.request_repaint_after(std::time::Duration::from_millis(millis));
        ctx.data_mut(|d| d.insert_temp(shown_id, slab));
    }
    let other = (module.sidechain)
        .and_then(|id| song.channels.iter().find(|c| c.id == id))
        .map(|c| c.name.to_uppercase());
    let ink = channel_color(channel.hue, cx.theme).to_color32();
    let (mut close, at) = (false, r.min);
    let body = |ui: &mut Ui| {
        ui.allocate_exact_size(r.size(), Sense::hover());
        let move_id = id().with("move");
        ui.interact(r, move_id, Sense::click_and_drag());
        for touch in touches(ui, move_id) {
            if let Touch::Drag(_, by) = touch {
                r = within(r.translate(by), screen, least);
            }
        }
        let round = m.u(0.28);
        for k in 1..=4 {
            let out = r.expand(m.u(0.05) * k as f32);
            let shadow = Color32::from_black_alpha(30);
            ui.painter().rect_filled(out, round, shadow);
        }
        ui.painter().rect_filled(r, round, gear::shade(cx, -0.62));
        let screen_of = AnalyzerScreen {
            params: &module.params,
            other,
            slab,
            id: id().with(pinned.instance_id),
            ink,
            tempo: analyzer_tempo(ui),
        };
        let f = screen_of.show(ui, cx, r);

        // The corner that draws it larger: three short lines, and room for a finger.
        let corner = r.right_bottom();
        let grip_id = id().with("size");
        let hit = Rect::from_min_max(corner - Vec2::splat(m.u(1.4)), corner);
        ui.interact(hit, grip_id, Sense::click_and_drag());
        for touch in touches(ui, grip_id) {
            if let Touch::Drag(at, _) = touch {
                let to = at.min(screen.max);
                r.max = pos2(to.x.max(r.left() + least.x), to.y.max(r.top() + least.y));
            }
        }
        for k in 1..=3 {
            let far = m.u(0.16) * k as f32;
            let at = corner - Vec2::splat(m.u(0.22));
            let line = [at - vec2(far, 0.0), at - vec2(0.0, far)];
            ui.painter()
                .line_segment(line, (0.8 * m.t(), gear::ink(cx, 0.6)));
        }

        let at = pos2(f.right() - m.u(0.42), f.top() + m.u(0.38));
        let hit = Rect::from_center_size(at, Vec2::splat(m.u(1.4)));
        let x = ui.interact(hit, id().with("close"), Sense::click());
        close = x.clicked();
        let face = Rect::from_center_size(at, Vec2::splat(m.u(0.84)));
        let down = x.is_pointer_button_down_on().then_some(ink);
        gear::raised(ui.painter(), cx, face, down);
        let a = m.u(0.18);
        for s in [-1.0, 1.0] {
            let line = [at + vec2(-a, -a * s), at + vec2(a, a * s)];
            ui.painter()
                .line_segment(line, (1.1 * m.t(), gear::ink(cx, 0.9)));
        }
    };
    Area::new(id())
        .order(Order::Foreground)
        .fixed_pos(at)
        .constrain(false)
        .fade_in(false)
        .show(ctx, body);
    ctx.data_mut(|d| {
        d.insert_temp(place_id(), r);
        if close {
            d.remove::<Pinned>(id());
        }
    });
    if close {
        ctx.request_repaint();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_stays_on_the_screen() {
        let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(400.0, 800.0));
        let least = vec2(100.0, 80.0);
        let at = |x: f32, y: f32, w: f32, h: f32| {
            within(Rect::from_min_size(pos2(x, y), vec2(w, h)), screen, least)
        };
        assert_eq!(at(390.0, -50.0, 200.0, 100.0).min, pos2(200.0, 0.0));
        assert_eq!(at(0.0, 0.0, 10.0, 10.0).size(), least);
        assert_eq!(at(50.0, 50.0, 900.0, 900.0), screen);
    }
}
