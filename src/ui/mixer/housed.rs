//! The mixer in the housing (owner's pick, `prototypes/midi/80_fertig_editoren.png`): a head with what is chosen, the
//! master standing still at the left and the tracks sliding sideways beside it. A strip is a tape with its name, the pan, a
//! fader on a scale in dB with the running level beside it, its level in figures, and M and S. Pulled up all the way the
//! strips show what is in the tracks' racks too. The controls, their ids and their rules are those of the classic view.

use eframe::egui::{Color32, Rangef, Sense, Stroke};

use super::*;
use crate::icons::IconId;
use crate::ui::focus;
use crate::ui::widgets::gear;

/// What the mixer asks of the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asked {
    Close,
    /// This track's rack, at the module with this instance id.
    Rack(usize, i32),
    /// One more module in this track's rack.
    Add(usize),
}

/// Measures in U: the head, the room at the sides, the master's strip and the groove beside it, the least a strip has.
const HEAD: f32 = 1.9;
const SIDE: f32 = 0.25;
const MASTER_W: f32 = 2.95;
const STRIP: f32 = 2.75;
/// A strip from its top: the tape, the pan with its value; and from its foot: M and S, the level in figures.
const TAPE: f32 = 0.75;
const PAN: f32 = 2.55;
const KEYS: f32 = 1.45;
const VALUE: f32 = 0.8;
const GAP: f32 = 0.18;
/// A module's row.
const MODULE: f32 = 1.1;
/// How high the mixer stands over the song, in U and as a share of the view.
const HOME: f32 = 25.0;
const HOME_SHARE: f32 = 0.63;

/// How high the housing of the mixer opens in a view `h` points tall.
pub fn home_h(h: f32, m: &Metrics) -> f32 {
    m.u(HOME).min(HOME_SHARE * h)
}

/// The rects of a strip's parts.
#[derive(Clone, Copy, Debug)]
struct Parts {
    tape: Rect,
    pan: Rect,
    fader: Rect,
    value: Rect,
    keys: Rect,
    modules: Rect,
}

/// The parts of the strip `r`, of whose height `modules` is the racks'. What has no room is left out from the pan on: the
/// fader and the keys stay the longest.
fn parts(r: Rect, modules: f32, m: &Metrics) -> Parts {
    let r = r.shrink2(vec2(m.u(0.12), m.u(0.15)));
    let gap = m.u(GAP);
    let mut rest = r;
    let mut top = |h: f32| {
        let (part, low) = rest.split_top_bottom_at_y((rest.top() + h).min(rest.bottom()));
        rest = low.with_min_y((low.top() + gap).min(low.bottom()));
        part
    };
    let tape = top(m.u(TAPE));
    let pan = match r.height() - modules > m.u(TAPE + PAN + VALUE + KEYS + 5.0) {
        true => top(m.u(PAN)),
        false => Rect::NOTHING,
    };
    let mut foot = |h: f32| {
        let (up, part) = rest.split_top_bottom_at_y((rest.bottom() - h).max(rest.top()));
        rest = up.with_max_y((up.bottom() - gap).max(up.top()));
        part
    };
    let modules = match modules > 0.0 {
        true => foot(modules),
        false => Rect::NOTHING,
    };
    let keys = foot(m.u(KEYS));
    let value = foot(m.u(VALUE));
    Parts {
        tape,
        pan,
        fader: rest,
        value,
        keys,
        modules,
    }
}

/// How high the racks' part of the strips is in a mixer `h` points tall that stands at `home` in its half height.
fn modules_h(h: f32, home: f32, m: &Metrics) -> f32 {
    let more = h - home - m.u(0.6);
    match more >= m.u(3.0 * MODULE) {
        true => more,
        false => 0.0,
    }
}

/// A fader's value for a level of `db` (`params::channel`'s law, which is the meters' too).
fn at_db(db: f32) -> f32 {
    ((db + 60.0) / 66.0).powf(1.0 / 0.6)
}

/// Draws the mixer in the housing's `rect`, `home` the height it has over the song. [`show`] in the app's look.
#[allow(clippy::too_many_arguments)]
pub fn show_housed(
    ui: &mut Ui,
    cx: &UiCtx,
    song: &mut Song,
    state: &mut MixerState,
    rect: Rect,
    home: f32,
    meters: Option<&[ModuleMeter]>,
) -> Vec<(usize, i32, f32)> {
    let m = cx.m;
    let base = ui.id().with("mixer");
    // Nothing between the strips reaches the song under them.
    ui.interact(rect, base.with("plate"), Sense::click_and_drag());
    let head = rect.with_max_y(rect.top() + m.u(HEAD));
    let soloed = any_soloed(song);
    let unsolo = paint_head(ui, cx, song, state, base, head, soloed);

    let body = rect
        .with_min_y(head.bottom())
        .shrink2(vec2(m.u(SIDE), 0.0))
        .with_max_y(rect.bottom() - m.u(0.15));
    let (order, master): (Vec<usize>, Vec<usize>) = (song.rack_order().into_iter())
        .partition(|&i| song.channels[i].kind != ChannelKind::Master);
    let area = body.with_min_x(body.left() + m.u(MASTER_W + 0.25));
    // As many whole strips as fit fill the width.
    let fit = (area.width() / m.u(STRIP)).floor().max(1.0);
    let unit = (area.width() / fit).min(m.u(1.35 * STRIP));
    let content = order.len() as f32 * unit;
    let tap = scroll_row(ui, state, area, (content, unit), m.u(1.0));
    let [left, right] = mini_mixer::meter_peaks(meters, 0);
    let peak = state.peak.update(left.max(right), ui.input(|i| i.time));
    let peak = (mini_mixer::meter(peak) > 0.0).then(|| {
        ui.ctx().request_repaint();
        20.0 * peak.log10()
    });
    let racks = modules_h(rect.height(), home, m);

    #[cfg(test)]
    state.placed.clear();
    let mut changes = Vec::new();
    for &i in &master {
        let strip = body.with_max_x(body.left() + m.u(MASTER_W));
        let whole = ui.interact(strip, base.with("master strip"), Sense::click());
        if whole.clicked() {
            state.selected = Some(i);
            state.peak.clipped = false;
        }
        let look = (parts(strip, racks, m), strip, peak);
        draw_strip(ui, cx, song, state, (base, i), look, meters, &mut changes);
    }
    // The groove between what stands still and what slides.
    let x = area.left() - m.u(0.12);
    let line = |ink| Stroke::new(m.t() * 0.6, ink);
    let y = Rangef::new(body.top() + m.u(0.1), body.bottom() - m.u(0.1));
    (ui.painter()).vline(x, y, line(gear::shade(cx, -0.65)));
    let lit = x + m.t() * 0.6;
    (ui.painter()).vline(lit, y, line(Color32::from_white_alpha(24)));

    let mut row = ui.new_child(UiBuilder::new().max_rect(area));
    row.set_clip_rect(area.intersect(ui.clip_rect()));
    for (p, &i) in order.iter().enumerate() {
        let left = area.left() + p as f32 * unit - state.scroll;
        if left >= area.right() || left + unit <= area.left() {
            continue;
        }
        let strip = Rect::from_min_size(pos2(left, area.top()), vec2(unit, area.height()));
        let parts = parts(strip, racks, m);
        if let Some(at) = tap
            && strip.contains(at)
            && ![parts.pan, parts.fader_touch(m), parts.keys]
                .iter()
                .any(|r| r.contains(at))
        {
            state.selected = Some(i);
        }
        let look = (parts, strip, None);
        draw_strip(
            &mut row,
            cx,
            song,
            state,
            (base, i),
            look,
            meters,
            &mut changes,
        );
    }
    // More strips beside the edge.
    let painter = ui.painter_at(area);
    if state.scroll > 1.0 {
        gear::fade_soft(&painter, cx, area.left(), m.u(0.35), area.y_range());
    }
    if content - state.scroll > area.width() + 1.0 {
        gear::fade_soft(&painter, cx, area.right(), -m.u(0.35), area.y_range());
    }

    let solo_taps: Vec<usize> = (changes.iter()).filter(|c| c.1 == 3).map(|c| c.0).collect();
    for x in solo_taps {
        changes.extend(smart_solo(song, x).into_iter().map(|(c, v)| (c, 3, v)));
    }
    if unsolo {
        changes.extend(unsolo_all(song).into_iter().map(|c| (c, 3, 0.0)));
    }
    // The master has the first place of the classic row.
    #[cfg(any(target_arch = "wasm32", test))]
    crate::app::live::mixer(
        ui,
        cx,
        song,
        (area.with_min_x(area.left() - unit), unit, state.scroll),
        base,
        state.covered,
    );
    changes
}

impl Parts {
    /// Where a finger takes the fader: over its slot and cap, not over the level beside it.
    fn fader_touch(&self, m: &Metrics) -> Rect {
        let w = (self.fader.width() - m.u(0.6)).max(m.u(1.0));
        self.fader.with_max_x(self.fader.left() + w)
    }
}

/// The head: the word, the chosen track's name in its colour, `UNSOLO ALL` and the key that closes. Whether the solos go.
fn paint_head(
    ui: &mut Ui,
    cx: &UiCtx,
    song: &Song,
    state: &mut MixerState,
    base: Id,
    head: Rect,
    soloed: bool,
) -> bool {
    let m = cx.m;
    let row = head
        .shrink2(vec2(m.u(0.4), 0.0))
        .with_max_y(head.bottom() - m.u(0.25));
    let row = row.with_min_y(row.bottom() - m.u(1.4));
    let close = row.with_min_x(row.right() - m.u(1.65));
    let unsolo = Rect::from_x_y_ranges(
        close.left() - m.u(5.1)..=close.left() - m.u(0.25),
        row.y_range(),
    );
    for seat in [close, unsolo] {
        gear::glass(ui.painter(), cx, seat, m.u(0.24));
    }
    let light = gear::ink(cx, 1.0);
    let key = focus::interact(ui, close, base.with("close"), Sense::click());
    crate::haptics::pressed(ui.ctx(), &key, crate::haptics::Kind::Key);
    gear::key_face(ui, cx, &key, close, (false, light));
    let ink = gear::ink(cx, 0.85);
    draw_icon(ui.painter(), close, IconId::ChevronDown, ink, 0.8, m);
    if key.clicked() {
        state.asked = Some(Asked::Close);
    }
    let sense = match soloed {
        true => Sense::click(),
        false => Sense::hover(),
    };
    let key = focus::interact(ui, unsolo, base.with("unsolo"), sense);
    gear::key_face(ui, cx, &key, unsolo, (false, light));
    let ink = gear::ink(cx, if soloed { 0.95 } else { 0.35 });
    let mid = Align2::CENTER_CENTER;
    gear::label(ui.painter(), cx, unsolo, mid, "UNSOLO ALL", 8, ink);
    let gone = soloed && key.clicked();
    if gone {
        crate::haptics::strong(ui.ctx());
    }
    let left = Align2::LEFT_CENTER;
    let word = gear::width(ui.painter(), cx, "MIXER", 12.0);
    gear::label(
        ui.painter(),
        cx,
        row,
        left,
        "MIXER",
        12,
        gear::ink(cx, 0.95),
    );
    if let Some(c) = state.selected.and_then(|i| song.channels.get(i)) {
        let room = Rect::from_x_y_ranges(
            row.left() + word + m.u(0.5)..=unsolo.left() - m.u(0.3),
            row.y_range(),
        );
        let ink = channel_color(c.hue, cx.theme).to_color32();
        gear::label(ui.painter(), cx, room, left, &c.name, 9, ink);
    }
    gone
}

/// One strip in `strip`, its controls and what they changed.
#[allow(clippy::too_many_arguments)]
fn draw_strip(
    ui: &mut Ui,
    cx: &UiCtx,
    song: &mut Song,
    state: &mut MixerState,
    (base, i): (Id, usize),
    (parts, strip, peak): (Parts, Rect, Option<f32>),
    meters: Option<&[ModuleMeter]>,
    changes: &mut Vec<(usize, i32, f32)>,
) {
    let m = cx.m;
    let channel = &mut song.channels[i];
    let master = channel.kind == ChannelKind::Master;
    let color = channel_color(channel.hue, cx.theme).to_color32();
    let links = links::links(&channel.file.cc_links);
    let params = &mut channel.params.0;
    let mid = Align2::CENTER_CENTER;
    let painter = ui.painter().clone();
    if state.selected == Some(i) {
        // The chosen one is a cap of lighter metal.
        let face = strip.shrink2(vec2(m.u(0.03), 0.0));
        let tones = (gear::shade(cx, 0.26), gear::shade(cx, 0.09));
        painter.rect_filled(face.expand(0.5 * m.t()), m.u(0.18), gear::shade(cx, -0.5));
        gear::slab(&painter, face, m.u(0.18), tones.0, tones.1);
        let x = Rangef::new(face.left() + m.u(0.2), face.right() - m.u(0.2));
        gear::sheen(&painter, x, face.top(), m.t() * 0.6, 96);
    }

    // The tape with the track's name.
    let tape = gear::mix(color, gear::shade(cx, -0.3), 0.18);
    let tones = (
        gear::mix(tape, Color32::WHITE, 0.05),
        gear::mix(tape, Color32::BLACK, 0.07),
    );
    gear::slab(&painter, parts.tape, m.u(0.06), tones.0, tones.1);
    let written = gear::mix(tape, Color32::from_rgb(14, 15, 17), 0.9);
    let room = parts.tape.shrink2(vec2(m.u(0.12), 0.0));
    gear::label(&painter, cx, room, mid, &channel.name, 8, written);

    let control = |leaf: NodeId, r: Rect, default: f32| Control {
        menu: ParamMenu::bound(links::has(&links, 0, leaf as i32)),
        fine_tune: fine_tune::channel_param(leaf as i32),
        gear: true,
        ..Control::new(base.with((i, leaf)), r, "", color, default)
    };
    #[cfg(test)]
    state.placed.extend([
        ((i, FADER), parts.fader_touch(m)),
        ((i, KNOB), parts.pan),
        ((i, MUTE), parts.keys.with_max_x(parts.keys.center().x)),
    ]);
    let mut changed = Vec::new();
    if parts.pan.is_positive() {
        let c = Control {
            value_text: true,
            bipolar: true,
            ring_text: false,
            ..control(KNOB, parts.pan, 0.5)
        };
        let pan = |v| CHANNEL_PARAMS[1].display_text(v);
        if widgets::knob(ui, cx, &c, &mut params[1], pan).changed() {
            changed.push(KNOB);
        }
    }
    if parts.fader.height() > m.u(1.0) {
        let c = control(FADER, parts.fader_touch(m), widgets::UNITY);
        let level = |v| CHANNEL_PARAMS[0].display_text(v);
        let peaks = mini_mixer::meter_peaks(meters, i).map(mini_mixer::meter);
        let bars = parts.fader.with_min_x(parts.fader.right() - m.u(0.48));
        if gear::mix_fader(ui, cx, &c, &mut params[0], level, (bars, peaks, &DBS)).changed() {
            changed.push(FADER);
        }
    }
    gear::glass(&painter, cx, parts.value, m.u(0.1));
    let level = CHANNEL_PARAMS[0].display_text(params[0]);
    let room = parts.value.shrink2(vec2(m.u(0.08), 0.0));
    gear::label(
        &painter,
        cx,
        room,
        mid,
        &level,
        7,
        gear::key_ink(cx, Some(color), 1.0),
    );

    if master {
        // The highest level of late; red once it was too high, until the strip is tapped.
        let clipped = state.peak.clipped;
        gear::glass(&painter, cx, parts.keys, m.u(0.14));
        if clipped {
            let ink = crate::theme::RECORD_MATTE.to_color32();
            painter.rect_filled(parts.keys, m.u(0.14), ink.gamma_multiply(0.75));
        }
        let (up, low) = parts.keys.split_top_bottom_at_fraction(0.45);
        let quiet = gear::ink(cx, if clipped { 0.95 } else { 0.55 });
        gear::label(
            &painter,
            cx,
            up.translate(vec2(0.0, m.u(0.08))),
            mid,
            "PEAK",
            5,
            quiet,
        );
        let text = peak.map_or("-inf".to_owned(), |db| {
            Fmt::new(1, "").sign(Sign::Positive).apply(f64::from(db))
        });
        let ink = match clipped {
            true => gear::ink(cx, 1.0),
            false => crate::theme::PLAY_COLOR.to_color32(),
        };
        gear::label(
            &painter,
            cx,
            low.translate(vec2(0.0, -m.u(0.08))),
            mid,
            &text,
            8,
            ink,
        );
    } else {
        let red = crate::theme::RECORD_MATTE.to_color32();
        let yellow = crate::theme::LOOP_COLOR.to_color32();
        let half = gear::key_rects(parts.keys, &[1.0, 1.0]);
        for (leaf, slot, name, light) in [(MUTE, half[0], "M", red), (SOLO, half[1], "S", yellow)] {
            let c = control(leaf, slot, 0.0);
            let face = slot.shrink2(vec2(m.u(0.05), 0.0));
            let value = &mut params[leaf as usize];
            if gear::switch_key(ui, cx, &c, face, (name, light), value).changed() {
                changed.push(leaf);
            }
        }
    }
    changes.extend(
        changed
            .iter()
            .map(|&leaf| (i, leaf as i32, params[leaf as usize])),
    );
    for leaf in [FADER, KNOB, MUTE, SOLO] {
        let target = AutomationTarget {
            instance_id: 0,
            param: leaf as i32,
        };
        if let Some(touch) = Touch::new(target, widgets::signal(ui, base.with((i, leaf)))) {
            state.touch = Some((i, touch));
        }
    }

    if parts.modules.is_positive() {
        let r = parts.modules;
        gear::glass(&painter, cx, r, m.u(0.14));
        let rows = (r.height() / m.u(MODULE)).floor().max(1.0) as usize;
        let h = r.height() / rows as f32;
        // The last row adds one more, or leads to those that have no row here.
        let all = &channel.rack.modules;
        let shown = all.len().min(rows - 1);
        for k in 0..=shown {
            let slot =
                Rect::from_min_size(pos2(r.left(), r.top() + k as f32 * h), vec2(r.width(), h));
            let row = ui.interact(slot, base.with((i, "module", k)), Sense::click());
            crate::haptics::pressed(ui.ctx(), &row, crate::haptics::Kind::Key);
            gear::key_face(ui, cx, &row, slot, (false, color));
            let ask = match all.get(k).filter(|_| k < shown) {
                Some(module) => {
                    let lamp = pos2(slot.left() + m.u(0.32), slot.center().y);
                    let on = module.params.first().is_none_or(|&v| v >= 0.5);
                    let ink = if on { color } else { gear::shade(cx, 0.2) };
                    painter.circle_filled(lamp, m.u(0.09), ink);
                    let name = match crate::song::plugin::is_plugin(module.type_id) {
                        true => module.title(),
                        false => crate::ui::rack::module_name(module.type_id),
                    };
                    let room = slot
                        .with_min_x(lamp.x + m.u(0.22))
                        .with_max_x(slot.right() - m.u(0.1));
                    let ink = gear::ink(cx, if on { 0.9 } else { 0.45 });
                    gear::label(&painter, cx, room, Align2::LEFT_CENTER, name, 6, ink);
                    Asked::Rack(i, module.instance_id)
                }
                None => match all.get(shown) {
                    Some(next) => {
                        let text = format!("+{} more", all.len() - shown);
                        gear::label(&painter, cx, slot, mid, &text, 6, gear::ink(cx, 0.55));
                        Asked::Rack(i, next.instance_id)
                    }
                    None => {
                        gear::label(&painter, cx, slot, mid, "+", 11, gear::ink(cx, 0.7));
                        Asked::Add(i)
                    }
                },
            };
            if row.clicked() {
                state.asked = Some(ask);
            }
        }
    }
}

/// The marks of a fader's scale: their names and places.
static DBS: std::sync::LazyLock<Vec<(&'static str, f32)>> = std::sync::LazyLock::new(|| {
    [
        ("+6", 6.0),
        ("0", 0.0),
        ("-6", -6.0),
        ("-12", -12.0),
        ("-24", -24.0),
        ("-48", -48.0),
    ]
    .map(|(name, db)| (name, at_db(db)))
    .to_vec()
});

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::offscreen::metrics;

    #[test]
    fn a_strips_parts_stand_under_each_other_at_every_height() {
        let m = metrics();
        for h in [8.0, 14.0, 23.0, 34.0] {
            let r = Rect::from_min_size(pos2(10.0, 20.0), vec2(m.u(2.8), m.u(h)));
            let racks = modules_h(m.u(h), m.u(23.0), &m);
            assert_eq!(racks > 0.0, h > 30.0);
            let p = parts(r, racks, &m);
            let all = [p.tape, p.pan, p.fader, p.value, p.keys, p.modules];
            let all: Vec<Rect> = all.into_iter().filter(|r| r.is_positive()).collect();
            for pair in all.windows(2) {
                assert!(pair[0].bottom() <= pair[1].top() + 0.01, "{h}: {pair:?}");
            }
            assert!(all.iter().all(|a| r.contains_rect(*a)), "{h}");
            assert!(p.fader.height() > m.u(3.0), "{h}: {:?}", p.fader);
        }
    }

    #[test]
    fn the_scale_stands_where_the_fader_says_it() {
        for db in [6.0, 0.0, -12.0, -48.0] {
            let text = CHANNEL_PARAMS[0].display_text(at_db(db));
            let said: f32 = text.trim_end_matches(" dB").parse().unwrap();
            assert!((said - db).abs() < 0.06, "{db}: {text}");
        }
    }
}
