//! The drum pads: dark raised plates with a small line in the lane's colour (owner's design, `prototypes/drums2`, D).
//! Only pads with a sound show, and as many share the room as there are: up to eight in two rows of four, up to
//! sixteen in two rows of eight, more on pages a quick sideways swipe turns. A square room takes 3 × 3 or 4 × 4, a
//! strip one row.

use super::*;
use crate::ui::widgets::gear;

/// Pads in the `PADS` map.
pub const PAD_COUNT: usize = 22;
/// The most pads one page holds, and the narrowest pad of a single row, in U.
const PAGE: usize = 16;
const NARROW: f32 = 1.45;
/// The gap between two pads, the room round them, and the page dots' line, in U.
const GAP: f32 = 0.16;
const MARGIN: f32 = 0.2;
const DOTS: f32 = 0.45;
/// A swipe: this far sideways (U) within this time of the press (s). Pads on pages are picked up only after it.
const SWIPE_U: f32 = 1.6;
const SWIPE_S: f64 = 0.28;

/// The kit pad (slot index, [`DrumKit::slot_on_pad`]) pad `pad` plays: its `PADS` entry (read as pad → slot), which
/// rearranging the pads swaps. The kit's slot order, its drum events and the step rows stay as they are. An entry past
/// the kit's slots is an unused pad.
pub fn pad_slot(kit: &DrumKit, pad: usize) -> usize {
    usize::from(kit.file.pads[pad])
}

/// The pads that play a sound, in pad order.
pub fn used_pads(kit: &DrumKit) -> Vec<usize> {
    (0..PAD_COUNT)
        .filter(|&p| kit.slot_on_pad(pad_slot(kit, p)).is_some())
        .collect()
}

/// The pads' places, in points.
#[derive(Clone, Debug, PartialEq)]
pub struct PadGrid {
    /// Each shown pad and its plate; a pad of page `n` lies `n` widths of the area to the right.
    pub cells: Vec<(usize, Rect)>,
    /// The seats of the last page that hold no pad.
    pub empty: Vec<Rect>,
    pub pages: usize,
    area: Rect,
}

/// Columns, rows and pages for `n` pads in an area `w` × `h` U.
fn shape(n: usize, w: f32, h: f32) -> (usize, usize, usize) {
    let (cols, rows) = if h < 3.6 || (w > 5.0 * h && n <= 8) {
        // One row: as many as are wide enough to hit.
        let fit = ((w / NARROW) as usize).clamp(1, PAGE);
        (n.clamp(1, fit), 1)
    } else if w > 1.35 * h {
        (if n <= 8 { 4 } else { 8 }, 2)
    } else if n <= 9 {
        (3, 3)
    } else {
        (4, 4)
    };
    (cols, rows, n.div_ceil(cols * rows).max(1))
}

/// The places of `pads` in `area` (points), `u` points a U.
pub fn pad_grid(area: Rect, pads: &[usize], u: f32) -> PadGrid {
    let (cols, rows, pages) = shape(pads.len(), area.width() / u, area.height() / u);
    let mut room = area.shrink(MARGIN * u);
    if pages > 1 {
        room.max.y -= DOTS * u;
    }
    let gap = GAP * u;
    let size = vec2(
        (room.width() - gap * (cols - 1) as f32) / cols as f32,
        (room.height() - gap * (rows - 1) as f32) / rows as f32,
    )
    .max(vec2(1.0, 1.0));
    let seat = |i: usize| {
        let (page, i) = (i / (cols * rows), i % (cols * rows));
        let x = page as f32 * area.width() + (i % cols) as f32 * (size.x + gap);
        let y = (i / cols) as f32 * (size.y + gap);
        Rect::from_min_size(room.min + vec2(x, y), size)
    };
    PadGrid {
        cells: pads
            .iter()
            .enumerate()
            .map(|(i, &p)| (p, seat(i)))
            .collect(),
        empty: (pads.len()..pages * cols * rows).map(seat).collect(),
        pages,
        area,
    }
}

impl PadGrid {
    /// The pad whose plate `p` is on while page `page` shows; the gaps belong to the nearest one.
    pub fn pad_at(&self, p: Pos2, page: usize) -> Option<usize> {
        if !self.area.contains(p) {
            return None;
        }
        let p = p + vec2(page as f32 * self.area.width(), 0.0);
        let reach = 2.0 * (self.cells.first()?.1.left() - self.area.left());
        (self.cells.iter())
            .map(|&(pad, r)| (pad, r.distance_to_pos(p)))
            .filter(|&(_, d)| d <= reach)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(pad, _)| pad)
    }

    /// Where pad `pad` lies while page `page` shows.
    pub fn place(&self, pad: usize, page: usize) -> Option<Rect> {
        let back = vec2(-(page as f32) * self.area.width(), 0.0);
        let cell = self.cells.iter().find(|c| c.0 == pad)?;
        Some(cell.1.translate(back))
    }
}

/// `name` in the middle of `room`, on two lines before it gets small, never cut into.
fn pad_name(painter: &Painter, cx: &UiCtx, room: Rect, name: &str, color: Color32) {
    if !room.is_positive() {
        return;
    }
    let laid = |pts: f32, any: bool| {
        let font = cx.m.font_id_pt(pts);
        let mut job =
            eframe::egui::text::LayoutJob::simple(name.to_owned(), font, color, room.width());
        job.halign = eframe::egui::Align::Center;
        job.wrap.break_anywhere = any;
        painter.layout_job(job)
    };
    // Every word stays whole.
    let whole = |pts: f32| {
        name.split_whitespace().all(|word| {
            let font = cx.m.font_id_pt(pts);
            let word = painter.layout_no_wrap(word.to_owned(), font, color);
            word.size().x <= room.width()
        })
    };
    let galley = [11.0, 10.0, 9.0, 8.0, 7.0, 6.0, 5.0]
        .into_iter()
        .filter(|&pts| whole(pts))
        .map(|pts| laid(pts, false))
        .find(|g| g.rows.len() <= 2 && g.size().y <= room.height())
        .unwrap_or_else(|| laid(6.0, true));
    let at = pos2(room.center().x, room.center().y - galley.size().y / 2.0);
    painter
        .with_clip_rect(room.intersect(painter.clip_rect()))
        .galley(at, galley, color);
}

/// One pad's plate: raised, tinted by `lit` (0 … 1), its edge in the lane's colour while it is the `chosen` one.
fn plate(painter: &Painter, cx: &UiCtx, r: Rect, ink: Color32, lit: f32, chosen: bool, name: &str) {
    let m = cx.m;
    if crate::ui::sheet::styled(cx) {
        return metal_plate(painter, cx, r, ink, lit, chosen, name);
    }
    let round = m.u(0.2).min(r.height() * 0.2);
    let tint = |t: f32| gear::mix(gear::shade(cx, t), ink, 0.5 * lit);
    gear::slab(painter, r, round, tint(0.11), tint(-0.03));
    let (width, color) = match chosen {
        true => (m.t() * 0.8, ink),
        false => (m.t() * 0.4, Color32::from_white_alpha(28)),
    };
    painter.rect_stroke(r, round, Stroke::new(width, color), StrokeKind::Inside);
    let thick = m.u(0.08);
    let bar = Rect::from_center_size(
        pos2(
            r.center().x,
            r.bottom() - (r.height() * 0.12).clamp(m.u(0.16), m.u(0.4)),
        ),
        vec2((r.width() * 0.36).min(m.u(1.1)), thick),
    );
    painter.rect_filled(
        bar,
        thick / 2.0,
        gear::mix(gear::floor(cx), ink, 0.75 + 0.25 * lit),
    );
    let strong = if chosen || lit > 0.3 { 1.0 } else { 0.78 };
    let room = r
        .shrink2(vec2(m.u(0.1), m.u(0.1)))
        .with_max_y(bar.top() - m.u(0.05));
    pad_name(painter, cx, room, name, gear::ink(cx, strong));
}

/// A pad as a cap of the housing's metal, with a small lamp under a window in its lane's colour. Struck, it is pressed in
/// and its light comes up from below; the `chosen` one stands out, its name lit from behind as on every key that is on.
fn metal_plate(
    painter: &Painter,
    cx: &UiCtx,
    r: Rect,
    ink: Color32,
    lit: f32,
    chosen: bool,
    name: &str,
) {
    let m = cx.m;
    let round = m.u(0.16).min(r.height() * 0.2);
    let down = lit >= 1.0;
    match (down, chosen) {
        (true, _) => gear::seated(painter, cx, r, true),
        (false, true) => gear::raised(painter, cx, r, Some(ink)),
        (false, false) => gear::front(painter, cx, r, round),
    }
    if !down {
        // The slope of its edges: light from above at the left, shade at the right and at its foot.
        let y = r.y_range().shrink(round);
        let edge = m.t() * 0.5;
        painter.vline(
            r.left() + edge,
            y,
            Stroke::new(edge, Color32::from_white_alpha(26)),
        );
        painter.vline(
            r.right() - edge,
            y,
            Stroke::new(edge, Color32::from_black_alpha(60)),
        );
        let x = r.x_range().shrink(round);
        painter.hline(
            x,
            r.bottom() - edge,
            Stroke::new(edge, Color32::from_black_alpha(80)),
        );
    }
    // The light under the metal while it sounds.
    if lit > 0.02 {
        let low = r.shrink(m.u(0.03)).with_min_y(r.center().y);
        let (none, full) = (Color32::TRANSPARENT, ink.gamma_multiply(0.34 * lit));
        let mut mesh = eframe::egui::Mesh::default();
        for (p, c) in [
            (low.left_top(), none),
            (low.right_top(), none),
            (low.right_bottom(), full),
            (low.left_bottom(), full),
        ] {
            mesh.colored_vertex(p, c);
        }
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        painter.add(eframe::egui::Shape::mesh(mesh));
    }
    let high = (r.height() * 0.05).clamp(m.u(0.08), m.u(0.13));
    let lamp = Rect::from_center_size(
        pos2(
            r.center().x,
            r.bottom() - (r.height() * 0.14).clamp(m.u(0.22), m.u(0.5)),
        ),
        vec2((r.width() * 0.4).min(m.u(1.2)), high),
    );
    painter.rect_filled(lamp.expand(m.t() * 0.7), high, gear::shade(cx, -0.7));
    if lit > 0.02 {
        gear::glow(painter, lamp, high / 2.0, m.u(0.16) * lit, ink);
    }
    let glass = gear::mix(gear::shade(cx, -0.7), ink, 0.62 + 0.38 * lit);
    painter.rect_filled(
        lamp,
        high / 2.0,
        gear::mix(glass, Color32::WHITE, 0.25 * lit),
    );
    let word = match chosen && !down {
        true => gear::key_ink(cx, Some(ink), 1.0),
        false => gear::engraved(cx, 0.9),
    };
    let room = (r.shrink2(vec2(m.u(0.12), m.u(0.1)))).with_max_y(lamp.top() - m.u(0.08));
    pad_name(painter, cx, room, name, word);
}

/// The pads of `kit` in `rect` (points), `chosen` the row the editor works on. Every finger ([`fingers`]) plays the pad
/// it goes down on, until it lifts, wherever it goes (no glissando); a finger on a pad another finger holds ends that
/// one's note first, as does a finger down again without its lift. Unless `locked` (`lockpads`), a held pad moved more
/// than trunc(1.5 U) on x or y is picked up and its note ends: it follows the finger, a little smaller, while the pad it
/// would land on is outlined. Dropped on another pad it swaps the two ([`DrumsAction::Swap`]); dropped anywhere else
/// nothing happens. With more pads than a page holds a quick sideways swipe turns the page, and a pad is picked up only
/// once the finger has rested. A focus loss lets go of every finger (the lift may never come). Held pads are released
/// only by a frame of this view: see [`DrumsState::fingers`].
pub fn show_pads(
    ui: &mut Ui,
    cx: &UiCtx,
    rect: Rect,
    kit: &DrumKit,
    state: &mut DrumsState,
    chosen: Option<usize>,
    locked: bool,
) -> Vec<DrumsAction> {
    let m = cx.m;
    let u = m.u(1.0);
    let grid = pad_grid(rect, &used_pads(kit), u);
    let response = ui.interact(rect, ui.id().with("drum pads"), Sense::click_and_drag());
    state.pad_page = state.pad_page.min(grid.pages - 1);
    let page = state.pad_page;
    let paged = grid.pages > 1;
    let now = ui.input(|i| i.time);

    let mut actions = Vec::new();
    if ui.input(focus_lost) {
        let held = state.fingers.drain(..).filter(|f| f.lifted.is_none());
        actions.extend(held.map(|f| DrumsAction::PadUp(f.pad)));
    }
    let reach = (1.5 * u * m.ppp()).trunc() / m.ppp();
    let mut turned = page;
    for finger in fingers(ui, response.id) {
        match finger {
            Finger::Down(id, at) => {
                let pad = grid.pad_at(at, page);
                // The finger's own hold (its lift was lost) and another finger's hold on this pad end first.
                let ended = (state.fingers).extract_if(.., |f| {
                    f.id == id || (Some(f.pad) == pad && f.lifted.is_none())
                });
                let held = ended.filter(|f| f.lifted.is_none());
                actions.extend(held.map(|f| DrumsAction::PadUp(f.pad)));
                let Some(pad) = pad else {
                    continue;
                };
                // A pad is struck like a key.
                crate::haptics::play(ui.ctx(), crate::haptics::Kind::Key);
                state.fingers.push(PadFinger {
                    id,
                    pad,
                    at,
                    origin: at,
                    since: now,
                    lifted: None,
                });
                actions.push(DrumsAction::PadDown(pad));
            }
            Finger::Move(id, at) => {
                let Some(i) = state.fingers.iter().position(|f| f.id == id) else {
                    continue;
                };
                let f = &mut state.fingers[i];
                f.at = at;
                let (d, quick) = (at - f.origin, now - f.since < SWIPE_S);
                if f.lifted.is_some() {
                    continue;
                }
                if paged && quick {
                    if d.x.abs() > SWIPE_U * u && d.x.abs() > 1.5 * d.y.abs() {
                        turned = match d.x < 0.0 {
                            true => (page + 1).min(grid.pages - 1),
                            false => page.saturating_sub(1),
                        };
                        let f = state.fingers.remove(i);
                        actions.push(DrumsAction::PadUp(f.pad));
                    }
                } else if !locked && (d.x.abs() > reach || d.y.abs() > reach) {
                    f.lifted = Some(0.0);
                    actions.push(DrumsAction::PadUp(f.pad));
                }
            }
            Finger::Up(id, at) => {
                let Some(i) = state.fingers.iter().position(|f| f.id == id) else {
                    continue;
                };
                let f = state.fingers.remove(i);
                match (f.lifted, grid.pad_at(at, page)) {
                    (None, _) => actions.push(DrumsAction::PadUp(f.pad)),
                    (Some(_), Some(to)) if to != f.pad => {
                        actions.push(DrumsAction::Swap(f.pad, to))
                    }
                    _ => {}
                }
            }
        }
    }
    if turned != page {
        state.pad_page = turned;
        crate::haptics::fine(ui.ctx());
    }
    // The page slides into place.
    let goal = state.pad_page as f32;
    let step = crate::ui::anim::step(ui.ctx(), 0.72);
    state.pad_slide += (goal - state.pad_slide) * step;
    if (goal - state.pad_slide).abs() < 0.002 {
        state.pad_slide = goal;
    } else {
        ui.ctx().request_repaint();
    }
    for f in &mut state.fingers {
        if let Some(shrink) = &mut f.lifted {
            *shrink += 0.2 * (1.0 - *shrink);
            ui.ctx().request_repaint();
        }
    }

    let painter = ui.painter_at(rect);
    let slide = vec2(-state.pad_slide * rect.width(), 0.0);
    let styled = crate::ui::sheet::styled(cx);
    if styled {
        // They lie in one trough in the metal.
        let mut trough = rect.shrink(m.u(MARGIN - 0.12));
        if paged {
            trough.max.y -= m.u(DOTS);
        }
        gear::glass(&painter, cx, trough, m.u(0.24));
    }
    for seat in &grid.empty {
        let seat = seat.translate(slide);
        if seat.intersects(rect) {
            if styled {
                // A blank plate closes a place without a sound.
                let mut blank = painter.clone();
                blank.multiply_opacity(0.4);
                gear::front(&blank, cx, seat, m.u(0.16).min(seat.height() * 0.2));
                continue;
            }
            let color = gear::shade(cx, -0.34);
            painter.rect_filled(seat, m.u(0.2).min(seat.height() * 0.2), color);
        }
    }
    let look = |pad: usize| {
        let row = pad_slot(kit, pad);
        let name = kit.slot_on_pad(row).map_or("", lane_title);
        let peak = state.peaks.get(row).copied().unwrap_or(0.0);
        (
            row,
            lane_color(kit, row),
            meter_level(peak).powf(1.6667),
            name,
        )
    };
    for &(pad, seat) in &grid.cells {
        let seat = seat.translate(slide);
        if !seat.intersects(rect) {
            continue;
        }
        let of = |f: &&PadFinger| f.pad == pad;
        if state.fingers.iter().any(|f| of(&f) && f.lifted.is_some()) {
            // Picked up: its seat is empty.
            painter.rect_filled(seat, m.u(0.2), gear::shade(cx, -0.34));
            continue;
        }
        let held = state.fingers.iter().any(|f| of(&f));
        let (row, ink, level, name) = look(pad);
        let target = (state.fingers.iter())
            .any(|f| f.lifted.is_some() && grid.pad_at(f.at, page) == Some(pad));
        let lit = if held { 1.0 } else { level };
        let seat = if held { seat.shrink(m.u(0.04)) } else { seat };
        let seat = crate::corners::fit(seat, ui.ctx().content_rect(), m);
        plate(
            &painter,
            cx,
            seat,
            ink,
            lit,
            target || chosen == Some(row),
            name,
        );
    }
    if paged {
        for i in 0..grid.pages {
            let x = rect.center().x + (i as f32 - (grid.pages - 1) as f32 / 2.0) * m.u(0.5);
            let near = 1.0 - (state.pad_slide - i as f32).abs().min(1.0);
            let at = pos2(x, rect.bottom() - m.u(MARGIN + 0.5 * DOTS - 0.1));
            painter.circle_filled(
                at,
                m.u(0.08 + 0.03 * near),
                gear::ink(cx, 0.25 + 0.6 * near),
            );
        }
    }
    // Picked-up pads over everything, under their fingers.
    for f in &state.fingers {
        if let Some(shrink) = f.lifted
            && let Some(seat) = grid.place(f.pad, page)
        {
            let size = seat.size() * (1.0 - 0.12 * shrink);
            let (_, ink, _, name) = look(f.pad);
            let at = Rect::from_center_size(f.at, size);
            plate(ui.painter(), cx, at, ink, 0.4, true, name);
        }
    }
    actions
}

/// The middle of pad `index` of a kit whose first `n` pads have sounds, in the pads' area `area`.
#[cfg(test)]
pub fn pad_centre(area: Rect, n: usize, index: usize, u: f32) -> Pos2 {
    let pads: Vec<usize> = (0..n).collect();
    pad_grid(area, &pads, u).cells[index].1.center()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(w: f32, h: f32) -> Rect {
        Rect::from_min_size(pos2(10.0, 20.0), vec2(w * 32.0, h * 32.0))
    }

    /// The pads share the room by their number: large ones for a small kit, pages for a large one; every pad is in the
    /// area on its page, and none lies on another.
    #[test]
    fn the_pads_share_the_room_by_their_number() {
        for (n, w, h, cols, rows, pages) in [
            (5, 15.0, 7.0, 4, 2, 1),
            (8, 15.0, 7.0, 4, 2, 1),
            (12, 15.0, 7.0, 8, 2, 1),
            (22, 15.0, 7.0, 8, 2, 2),
            (8, 12.0, 11.0, 3, 3, 1),
            (16, 12.0, 11.0, 4, 4, 1),
            (8, 12.0, 2.8, 8, 1, 1),
            (12, 12.0, 2.8, 8, 1, 2),
        ] {
            assert_eq!(shape(n, w, h), (cols, rows, pages), "{n} in {w} x {h}");
            let area = area(w, h);
            let pads: Vec<usize> = (0..n).collect();
            let g = pad_grid(area, &pads, 32.0);
            assert_eq!(g.cells.len() + g.empty.len(), cols * rows * pages);
            for (i, &(pad, _)) in g.cells.iter().enumerate() {
                let page = i / (cols * rows);
                let seat = g.place(pad, page).unwrap();
                assert!(area.contains_rect(seat), "pad {pad} of {n}: {seat:?}");
                assert_eq!(g.pad_at(seat.center(), page), Some(pad));
                assert!((g.cells[..i].iter()).all(|c| !c.1.intersects(g.cells[i].1)));
            }
        }
    }

    /// The gap between two pads plays the nearer one, a place outside the area none.
    #[test]
    fn a_gap_plays_the_nearer_pad() {
        let area = area(15.0, 7.0);
        let g = pad_grid(area, &[3, 7], 32.0);
        let edge = g.cells[0].1.right_center();
        assert_eq!(g.pad_at(edge + vec2(1.0, 0.0), 0), Some(3));
        assert_eq!(g.pad_at(area.left_top() - vec2(1.0, 0.0), 0), None);
    }
}
