//! The DECK's touch parts: keys, rows of fields and texts, drawn with the [`Skin`] and read finger by finger, so that a key
//! works while another finger holds a pad.

use eframe::egui::{
    Align2, Color32, FontId, Id, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2,
};

use super::skin::{self, Skin};
use crate::ui::{Finger, Touch, fingers, focus_lost, touches};

/// What every part draws with: the skin, the track's colour and the DECK's scale (points for 1/412 of the width).
#[derive(Clone, Copy)]
pub struct Paint<'a> {
    pub skin: &'a Skin,
    pub ink: Color32,
    pub k: f32,
}

/// A key's finger this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Press {
    /// It went down on the key in this frame.
    pub down: bool,
    /// It lifted, after this many seconds.
    pub up: Option<f64>,
    /// It is down, for this many seconds so far.
    pub held: Option<f64>,
}

/// The finger on key `id` in `rect`, whichever finger it is.
pub fn press(ui: &mut Ui, id: Id, rect: Rect) -> Press {
    #[derive(Clone, Copy)]
    struct Held {
        finger: u64,
        since: f64,
        pass: u64,
    }
    ui.interact(rect, id, Sense::click_and_drag());
    let (now, pass) = (ui.input(|i| i.time), ui.ctx().cumulative_pass_nr());
    let key = id.with("deck finger");
    // A frame without the key (its row went away) lets the finger go.
    let mut held = (ui.data(|d| d.get_temp::<Held>(key)))
        .filter(|h| h.pass + 1 == pass && !ui.input(focus_lost));
    let mut out = Press::default();
    for f in fingers(ui, id) {
        match f {
            Finger::Down(finger, _) if held.is_none() => {
                held = Some(Held {
                    finger,
                    since: now,
                    pass,
                });
                out.down = true;
            }
            Finger::Up(finger, _) if held.is_some_and(|h| h.finger == finger) => {
                out.up = held.take().map(|h| now - h.since);
            }
            _ => {}
        }
    }
    out.held = held.map(|h| now - h.since);
    ui.data_mut(|d| match held {
        Some(h) => d.insert_temp(key, Held { pass, ..h }),
        None => d.remove::<Held>(key),
    });
    if held.is_some() {
        ui.ctx().request_repaint();
    }
    out
}

/// `text` at `at`, `size` DECK units tall, made smaller where it is wider than `most` points.
pub fn text(
    ui: &Ui,
    p: Paint,
    at: (Pos2, Align2),
    text: &str,
    size: f32,
    color: Color32,
    most: f32,
) {
    let font = |s: f32| FontId::proportional((s * p.k).max(4.0));
    let lay = |s: f32| ui.painter().layout_no_wrap(text.to_owned(), font(s), color);
    let mut galley = lay(size);
    if galley.size().x > most && most > 0.0 {
        let smaller = size * (most / galley.size().x).max(0.72);
        galley = lay(smaller);
        // Still too wide: cut, with a point in place of the rest.
        let mut n = text.chars().count();
        while galley.size().x > most && n > 1 {
            n -= 1;
            let cut: String = text.chars().take(n).chain(['.']).collect();
            galley = ui.painter().layout_no_wrap(cut, font(smaller), color);
        }
    }
    let rect = at.1.anchor_size(at.0, galley.size());
    ui.painter().galley(rect.min, galley, color);
}

/// A key's plate, sinking under the finger, with its light in `light` when it is `on`. Returns its face, for the caller's
/// label.
pub fn plate(ui: &Ui, p: Paint, rect: Rect, on: bool, down: bool, light: Option<Color32>) -> Rect {
    let plate = if on { p.skin.key_on } else { p.skin.key };
    let r = 8.0 * p.k;
    let sunk = if down { 1.0 } else { 0.0 };
    let face = skin::raised(ui.painter(), rect, r, plate, p.skin, sunk);
    if let Some(color) = light {
        let bar = Rect::from_center_size(
            pos2(face.center().x, face.bottom() - 5.0 * p.k),
            vec2(13.0 * p.k, 2.4 * p.k),
        );
        skin::light(ui.painter(), bar, on.then_some(color), 1.0, 1.0, p.skin);
    }
    face
}

/// A field of a [`fields`] row.
#[derive(Clone, Debug)]
pub struct Field {
    pub text: String,
    /// Its colour: a chosen field is lit in it, another only has a stripe of it (none for [`Color32::TRANSPARENT`]).
    pub color: Color32,
    pub on: bool,
    /// Switched off: its text is dim.
    pub dim: bool,
}

/// What a [`fields`] row reports: the field tapped, or held.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    Tap(usize),
    Hold(usize),
}

/// How long a finger rests on a field for a [`Pick::Hold`], in seconds.
pub const HOLD_S: f64 = 0.45;

/// The fields' left edges and widths, `gap` apart: the first `grow` of them spread over `width` where all fit, else each as
/// wide as its text.
pub fn widths(natural: &[f32], grow: usize, width: f32, gap: f32) -> Vec<(f32, f32)> {
    let gaps = gap * natural.len().saturating_sub(1) as f32;
    let total: f32 = natural.iter().sum::<f32>() + gaps;
    let extra = ((width - total) / grow.max(1) as f32).max(0.0);
    let mut x = 0.0;
    (natural.iter().enumerate())
        .map(|(i, w)| {
            let extra = if i < grow { extra } else { 0.0 };
            let field = (x, w + extra);
            x += w + extra + gap;
            field
        })
        .collect()
}

/// A row of separate round fields that a finger scrolls sideways when they do not fit.
pub fn fields(
    ui: &mut Ui,
    p: Paint,
    id: Id,
    rect: Rect,
    items: &[Field],
    scroll: &mut f32,
) -> Option<Pick> {
    #[derive(Clone, Copy)]
    struct Down {
        field: usize,
        since: f64,
        done: bool,
    }
    let (gap, k) = (5.0 * p.k, p.k);
    let font = FontId::proportional(11.5 * k);
    // A sign (`+`) keeps its size.
    let grow = items.iter().filter(|f| f.text.chars().count() > 1).count();
    let natural: Vec<f32> = (items.iter())
        .map(|f| {
            let text = ui
                .painter()
                .layout_no_wrap(f.text.clone(), font.clone(), p.skin.text);
            (text.size().x + 22.0 * k).clamp(38.0 * k, 150.0 * k)
        })
        .collect();
    let cells = widths(&natural, grow, rect.width(), gap);
    let end = cells.last().map_or(0.0, |c| c.0 + c.1);
    let most = (end - rect.width()).max(0.0);
    ui.interact(rect, id, Sense::click_and_drag());
    let now = ui.input(|i| i.time);
    let key = id.with("field down");
    let mut down: Option<Down> = ui.data(|d| d.get_temp(key));
    let at = |x: f32, scroll: f32| {
        let x = x - rect.left() + scroll;
        cells.iter().position(|c| (c.0..c.0 + c.1).contains(&x))
    };
    let mut pick = None;
    for t in touches(ui, id) {
        match t {
            Touch::Press(pos) => {
                down = at(pos.x, *scroll).map(|field| Down {
                    field,
                    since: now,
                    done: false,
                });
            }
            Touch::Drag(_, by) => {
                *scroll -= by.x;
                // A row that scrolls picks nothing.
                if most > 0.0 {
                    down = None;
                }
            }
            Touch::Release { .. } => {
                if let Some(d) = down.take().filter(|d| !d.done) {
                    pick = Some(Pick::Tap(d.field));
                }
            }
        }
    }
    if ui.input(focus_lost) {
        down = None;
    }
    if let Some(d) = down.as_mut().filter(|d| !d.done) {
        if now - d.since >= HOLD_S {
            d.done = true;
            pick = Some(Pick::Hold(d.field));
        }
        ui.ctx().request_repaint();
    }
    *scroll = scroll.clamp(0.0, most);
    ui.data_mut(|m| match down {
        Some(d) => m.insert_temp(key, d),
        None => m.remove::<Down>(key),
    });
    let clip = ui.clip_rect();
    ui.set_clip_rect(clip.intersect(rect.expand2(vec2(0.0, 4.0 * k))));
    for (i, (f, c)) in items.iter().zip(&cells).enumerate() {
        let r = Rect::from_min_size(
            pos2(rect.left() + c.0 - *scroll, rect.top()),
            vec2(c.1, rect.height()),
        );
        if !r.intersects(rect) {
            continue;
        }
        field(ui, p, r, f, down.is_some_and(|d| d.field == i));
    }
    ui.set_clip_rect(clip);
    pick
}

fn field(ui: &Ui, p: Paint, rect: Rect, f: &Field, down: bool) {
    let (painter, k, r) = (ui.painter(), p.k, 9.0 * p.k);
    let base = if f.on {
        skin::mix(p.skin.field, f.color, 0.34)
    } else {
        p.skin.field
    };
    let base = if down {
        skin::mix(base, p.skin.text, 0.1)
    } else {
        base
    };
    painter.rect_filled(rect, r, base);
    let edge = match f.on {
        true => Stroke::new(1.4 * k.max(0.7), f.color),
        false => Stroke::new(1.0_f32, p.skin.edge),
    };
    painter.rect_stroke(rect, r, edge, StrokeKind::Inside);
    let striped = !f.on && f.color.a() > 0;
    if striped {
        let bar = Rect::from_center_size(
            pos2(rect.center().x, rect.bottom() - 4.5 * k),
            vec2((rect.width() - 24.0 * k).max(8.0 * k), 2.0 * k),
        );
        painter.rect_filled(bar, k, skin::mix(p.skin.field, f.color, 0.75));
    }
    let color = match (f.on, f.dim) {
        (_, true) => p.skin.text_low.gamma_multiply(0.6),
        (true, _) => p.skin.text,
        _ => p.skin.text_mid,
    };
    let c = rect.center() - vec2(0.0, if striped { 1.5 * k } else { 0.0 });
    text(
        ui,
        p,
        (c, Align2::CENTER_CENTER),
        &f.text,
        11.5,
        color,
        rect.width() - 10.0 * k,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fields_fill_the_row_or_keep_their_width() {
        let few = widths(&[50.0, 30.0], 2, 200.0, 10.0);
        assert_eq!(few, [(0.0, 105.0), (115.0, 85.0)]);
        let many = widths(&[90.0; 4], 4, 200.0, 10.0);
        assert_eq!(many[3], (300.0, 90.0));
        assert!(widths(&[], 0, 100.0, 5.0).is_empty());
        let sign = widths(&[50.0, 30.0], 1, 200.0, 10.0);
        assert_eq!(sign, [(0.0, 160.0), (170.0, 30.0)]);
    }
}
