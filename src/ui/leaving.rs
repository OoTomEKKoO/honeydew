//! How a window goes: whatever stands on the screen as a plate from below (a sheet, the browser, an editor's housing)
//! slides back down when it closes, however it was closed, on the rack's own law. Nothing of it can be touched on its
//! way: what is under it works at once, and what is drawn is a picture of its last frame.
//!
//! A sheet says each frame that it shows ([`shown`]); [`settle`], at the end of the frame, keeps what it drew, and one
//! that no longer shows goes. An editor and the main menu, which draw into the screen's own layer, are taken as they
//! close ([`drawn`], [`closes`]) and drawn on their way by the app ([`go`]).

use eframe::egui::layers::ShapeIdx;
use eframe::egui::{
    Color32, Context, Id, LayerId, Order, Rect, Ui, Vec2, epaint::ClippedShape, vec2,
};

use crate::ui::anim;

/// A sheet as the frame drew it.
#[derive(Clone)]
struct Shown {
    layer: LayerId,
    rect: Rect,
    /// The colour over the screen behind it.
    dim: Color32,
    /// So many of the layer's first shapes are not the sheet's own (its dim).
    skip: usize,
    shapes: Vec<ClippedShape>,
}

/// A window on its way out: how far it went, in points.
#[derive(Clone)]
struct Leaving {
    was: Shown,
    gone: f32,
}

#[derive(Clone, Default)]
struct Sheets {
    /// The sheets of this frame and the last one's, with their pictures.
    now: Vec<Shown>,
    last: Vec<Shown>,
    leaving: Vec<Leaving>,
    /// When the pictures were taken, in egui time.
    drawn: f64,
}

fn sheets_id() -> Id {
    Id::new("leaving sheets")
}

/// The sheet in `layer` stands at `rect` in this frame, over a screen under `dim`; the first `skip` shapes of its layer
/// stay where they are.
pub(crate) fn shown(ctx: &Context, layer: LayerId, rect: Rect, dim: Color32, skip: usize) {
    if !anim::enabled(ctx) {
        return;
    }
    let shown = Shown {
        layer,
        rect,
        dim,
        skip,
        shapes: Vec::new(),
    };
    ctx.data_mut(|d| {
        let sheets = d.get_temp_mut_or_default::<Sheets>(sheets_id());
        sheets.now.retain(|s| s.layer != layer);
        sheets.now.push(shown);
    });
}

/// One step on the way out of a window `h` points tall that went `gone`; `None` once it is out.
fn onward(ctx: &Context, gone: f32, h: f32) -> Option<f32> {
    let gone = gone + anim::step(ctx, anim::PANEL_KEEP) * (h - gone);
    (h - gone > 0.7).then_some(gone)
}

/// The end of a frame: keeps the pictures of the sheets that show, and draws those that closed on their way down.
pub(crate) fn settle(ctx: &Context) {
    let mut sheets =
        ctx.data_mut(|d| std::mem::take(d.get_temp_mut_or_default::<Sheets>(sheets_id())));
    if sheets.now.is_empty() && sheets.last.is_empty() && sheets.leaving.is_empty() {
        return;
    }
    // The pictures are only for the way out, so while nobody touches anything an older one will do: copying every shape
    // of every open plate in every frame of a playing song is dear.
    let (now, busy) = ctx.input(|i| {
        let touched = i.pointer.any_down() || i.pointer.any_released() || !i.events.is_empty();
        (i.time, touched)
    });
    let fresh = busy || now - sheets.drawn > 0.3;
    if fresh {
        sheets.drawn = now;
    }
    for sheet in &mut sheets.now {
        let was = sheets.last.iter_mut().find(|l| l.layer == sheet.layer);
        if let Some(was) = was.filter(|w| !fresh && w.rect == sheet.rect && !w.shapes.is_empty()) {
            sheet.shapes = std::mem::take(&mut was.shapes);
            continue;
        }
        sheet.shapes = ctx.graphics(|g| {
            let list = g.get(sheet.layer);
            list.map_or(Vec::new(), |l| {
                l.all_entries().skip(sheet.skip).cloned().collect()
            })
        });
    }
    let now = std::mem::take(&mut sheets.now);
    let closed = |s: &Shown| !now.iter().any(|n| n.layer == s.layer);
    let went = std::mem::take(&mut sheets.last).into_iter().filter(closed);
    (sheets.leaving).extend(went.map(|was| Leaving { was, gone: 0.0 }));
    // One that is opened again while it goes is there again.
    sheets.leaving.retain(|l| closed(&l.was));
    let layer = LayerId::new(Order::Middle, Id::new("leaving"));
    let screen = ctx.content_rect();
    sheets.leaving.retain_mut(|l| {
        // A plate over the transport goes behind it.
        let low = l.was.rect.bottom().min(screen.bottom());
        let h = (low - l.was.rect.top()).max(1.0);
        let Some(gone) = onward(ctx, l.gone, h) else {
            return false;
        };
        l.gone = gone;
        let painter = ctx.layer_painter(layer);
        if l.was.dim != Color32::TRANSPARENT {
            painter.rect_filled(screen, 0.0, l.was.dim.gamma_multiply(1.0 - gone / h));
        }
        let room = screen.with_max_y(low);
        draw(ctx, layer, &l.was.shapes, vec2(0.0, gone), room);
        true
    });
    if !sheets.leaving.is_empty() {
        ctx.request_repaint();
    }
    sheets.last = now;
    ctx.data_mut(|d| d.insert_temp(sheets_id(), sheets));
}

/// `shapes`, moved `by`, within `room`.
fn draw(ctx: &Context, layer: LayerId, shapes: &[ClippedShape], by: Vec2, room: Rect) {
    ctx.graphics_mut(|g| {
        let list = g.entry(layer);
        for s in shapes {
            let clip = s.clip_rect.translate(by).intersect(room);
            if clip.is_positive() {
                let mut shape = s.shape.clone();
                shape.translate(by);
                list.add(clip, shape);
            }
        }
    });
}

/// Where the next shape of `ui`'s layer goes: the start of a window's picture.
pub(crate) fn mark(ui: &Ui) -> ShapeIdx {
    (ui.ctx()).graphics_mut(|g| g.entry(ui.layer_id()).next_idx())
}

/// Draws what lies under a panel whose top is at `y`: nothing under the panel takes a touch, but what is drawn goes on
/// `corner` points under it, behind its round corners. A floor in the panel is not enough: egui gives a press to a thin
/// widget behind (the parts' row, the loop band) that sticks out from under a big one.
pub(crate) fn under<R>(ui: &mut Ui, y: f32, corner: f32, draw: impl FnOnce(&mut Ui) -> R) -> R {
    let clip = ui.clip_rect();
    if y >= clip.bottom() {
        return draw(ui);
    }
    let cut = clip.with_max_y(y.max(clip.top()));
    let from = mark(ui);
    ui.set_clip_rect(cut);
    let out = draw(ui);
    ui.set_clip_rect(clip);
    let (to, low) = (mark(ui), (y + corner).min(clip.bottom()));
    ui.ctx().graphics_mut(|g| {
        let list = g.entry(ui.layer_id());
        for k in from.0..to.0 {
            list.mutate_shape(ShapeIdx(k), |s| {
                if s.clip_rect.max.y == cut.bottom() {
                    s.clip_rect.max.y = low;
                }
            });
        }
    });
    out
}

/// The ids of a window that draws into the screen's own layer: what it drew, and its way out.
fn ids(window: &str) -> (Id, Id) {
    let id = Id::new("leaving window").with(window);
    (id.with("drawn"), id.with("way"))
}

/// `window` drew itself at `rect` since `from` ([`mark`]), over a screen under `dim`.
pub(crate) fn drawn(ui: &Ui, window: &str, from: ShapeIdx, rect: Rect, dim: Color32) {
    if !anim::enabled(ui.ctx()) {
        return;
    }
    let (id, way) = ids(window);
    let drawn = (ui.layer_id(), from, mark(ui), rect, dim);
    ui.data_mut(|d| {
        d.insert_temp(id, drawn);
        // It is there again, whatever was on its way out.
        d.remove::<Leaving>(way);
    });
}

/// `window` is on its way out.
pub(crate) fn going(ctx: &Context, window: &str) -> bool {
    ctx.data(|d| d.get_temp::<Leaving>(ids(window).1)).is_some()
}

/// The frame that drew `window` ends, and it `closes`.
pub(crate) fn closes(ctx: &Context, window: &str, closes: bool) {
    type Drawn = (LayerId, ShapeIdx, ShapeIdx, Rect, Color32);
    let (id, way) = ids(window);
    let drawn = ctx.data_mut(|d| {
        let drawn = d.get_temp::<Drawn>(id);
        d.remove::<Drawn>(id);
        drawn
    });
    let Some((layer, from, to, rect, dim)) = drawn.filter(|_| closes) else {
        return;
    };
    let shapes = ctx.graphics(|g| {
        let list = g.get(layer);
        list.map_or(Vec::new(), |l| {
            let n = to.0.saturating_sub(from.0);
            l.all_entries().skip(from.0).take(n).cloned().collect()
        })
    });
    let was = Shown {
        layer,
        rect,
        dim,
        skip: 0,
        shapes,
    };
    ctx.data_mut(|d| d.insert_temp(way, Leaving { was, gone: 0.0 }));
    ctx.request_repaint();
}

/// `window` that closed, on its way over what is drawn in `view`: down, or out to the right with `aside`.
pub(crate) fn go(ui: &Ui, window: &str, view: Rect, aside: bool) {
    let (_, way) = ids(window);
    let Some(mut l) = ui.data(|d| d.get_temp::<Leaving>(way)) else {
        return;
    };
    let ctx = ui.ctx();
    let far = match aside {
        true => view.right() - l.was.rect.left(),
        false => view.bottom() - l.was.rect.top(),
    }
    .max(1.0);
    let Some(gone) = onward(ctx, l.gone, far) else {
        ctx.data_mut(|d| d.remove::<Leaving>(way));
        return;
    };
    l.gone = gone;
    if l.was.dim != Color32::TRANSPARENT {
        let dim = l.was.dim.gamma_multiply(1.0 - gone / far);
        ui.painter().rect_filled(view, 0.0, dim);
    }
    let by = match aside {
        true => vec2(gone, 0.0),
        false => vec2(0.0, gone),
    };
    draw(ctx, ui.layer_id(), &l.was.shapes, by, view);
    ctx.data_mut(|d| d.insert_temp(way, l));
    ctx.request_repaint();
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{self, pos2};

    fn frame(ctx: &Context, open: bool) -> usize {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(400.0, 800.0))),
            ..Default::default()
        };
        let out = ctx.run(input, |ctx| {
            if open {
                let layer = LayerId::new(Order::Foreground, Id::new("sheet"));
                let rect = Rect::from_min_max(pos2(0.0, 400.0), pos2(400.0, 800.0));
                ctx.layer_painter(layer)
                    .rect_filled(rect, 0.0, Color32::RED);
                shown(ctx, layer, rect, Color32::TRANSPARENT, 0);
            }
            settle(ctx);
        });
        let red =
            |s: &&ClippedShape| matches!(&s.shape, egui::Shape::Rect(r) if r.fill == Color32::RED);
        out.shapes.iter().filter(red).count()
    }

    #[test]
    fn a_closed_sheet_goes_down_and_is_gone() {
        let ctx = Context::default();
        anim::enable(&ctx);
        assert_eq!((frame(&ctx, true), frame(&ctx, true)), (1, 1));
        let mut frames = 0;
        while frame(&ctx, false) == 1 {
            frames += 1;
            assert!(frames < 30);
        }
        assert!(frames > 4, "{frames}");
        assert_eq!(frame(&ctx, false), 0);
        // Opened again, it is drawn once.
        assert_eq!(frame(&ctx, true), 1);
    }
}
