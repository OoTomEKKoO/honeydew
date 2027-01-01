//! The mixer in the housing (owner's pick): a head with what is chosen, the
//! master standing still at the left and the tracks sliding sideways beside it. A strip is a tape with its name, the pan, a
//! fader on a scale in dB with the running level beside it, its level in figures, and M and S. Pulled up all the way the
//! strips show what is in the tracks' racks too. The controls, their ids and their rules are those of the classic view.

use eframe::egui::{Color32, Sense, Stroke};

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
    /// This track's own equalizer.
    Eq(usize),
    /// One more module in this track's rack.
    Add(usize),
}

/// Measures in U: the head, the room at the sides, the master's strip and the groove beside it, the least a strip has.
const HEAD: f32 = 1.9;
const SIDE: f32 = 0.25;
const MASTER_W: f32 = 2.95;
const STRIP: f32 = 2.75;
/// A strip from its top: the tape, the pan with its value; and from its foot: M and S, the level in figures.
const TAPE: f32 = 0.82;
const PAN: f32 = 2.55;
/// The window of its equalizer.
const EQ: f32 = 1.75;
const KEYS: f32 = 1.45;
const VALUE: f32 = 0.8;
const GAP: f32 = 0.18;
/// The longest the controls of a strip get, with the longest fader; the racks come under them, a groove between.
const CONTROLS: f32 = 23.5;
const RACK_GAP: f32 = 0.45;
/// How far apart the modules' devices stand, and the room around them in their trough.
const DEVICE: f32 = 2.1;
const SEAT: f32 = 0.1;
/// The tests' name for a strip's trough of modules.
#[cfg(test)]
pub(crate) const TROUGH: NodeId = 99;
#[cfg(test)]
pub(crate) const EQ_WINDOW: NodeId = 98;

/// The rects of a strip's parts.
#[derive(Clone, Copy, Debug)]
struct Parts {
    tape: Rect,
    eq: Rect,
    pan: Rect,
    fader: Rect,
    value: Rect,
    keys: Rect,
    /// The trough of the track's modules; it goes on under the transport while the mixer is not pulled up all the way.
    modules: Rect,
    /// All of them but the modules.
    controls: Rect,
}

/// The parts of the strip `r`. The fader grows with it up to its longest; what is left under the controls then shows the
/// upper part of the racks, which are `racks` points high in a mixer that fills the view: nothing in them moves on the way.
/// What has no room is left out from the pan on: the fader and the keys stay the longest.
fn parts(r: Rect, racks: f32, m: &Metrics) -> Parts {
    let gap = m.u(GAP);
    let controls = r.with_max_y(r.bottom().min(r.top() + m.u(CONTROLS)));
    let top = controls.bottom() + m.u(RACK_GAP);
    let modules = match r.bottom() > top + 1.0 && racks > 0.0 {
        true => Rect::from_x_y_ranges(r.x_range(), top..=top + racks).shrink2(vec2(m.u(0.06), 0.0)),
        false => Rect::NOTHING,
    };
    let r = controls.shrink2(vec2(m.u(0.12), m.u(0.15)));
    let mut rest = r;
    let mut top = |h: f32| {
        let (part, low) = rest.split_top_bottom_at_y((rest.top() + h).min(rest.bottom()));
        rest = low.with_min_y((low.top() + gap).min(low.bottom()));
        part
    };
    let tape = top(m.u(TAPE));
    let least = TAPE + PAN + VALUE + KEYS + 5.0;
    let eq = match r.height() > m.u(least + EQ + GAP) {
        true => top(m.u(EQ)),
        false => Rect::NOTHING,
    };
    let pan = match r.height() > m.u(least) {
        true => top(m.u(PAN)),
        false => Rect::NOTHING,
    };
    let mut foot = |h: f32| {
        let (up, part) = rest.split_top_bottom_at_y((rest.bottom() - h).max(rest.top()));
        rest = up.with_max_y((up.bottom() - gap).max(up.top()));
        part
    };
    let keys = foot(m.u(KEYS));
    let value = foot(m.u(VALUE));
    Parts {
        tape,
        eq,
        pan,
        fader: rest,
        value,
        keys,
        modules,
        controls,
    }
}

/// How high the racks' trough is under strips `body` points tall in a mixer that fills the view.
fn racks_h(body: f32, m: &Metrics) -> f32 {
    let h = body - m.u(CONTROLS + RACK_GAP + 0.1);
    if h < m.u(DEVICE + 2.0 * SEAT) { 0.0 } else { h }
}

/// How far apart the devices stand in a trough `h` high, and how many: whole ones fill it.
fn pitch(h: f32, m: &Metrics) -> (f32, usize) {
    let seat = h - 2.0 * m.u(SEAT);
    let places = (seat / m.u(DEVICE)).floor().max(1.0);
    (seat / places, places as usize)
}

/// How high the editor's window with the mixer stands to show two whole devices under the controls and nothing of a third,
/// if it is `full` high when it fills the view.
pub(crate) fn two_devices(full: f32, m: &Metrics) -> Option<f32> {
    let racks = racks_h(full - taken(m), m);
    let (pitch, places) = pitch(racks, m);
    (racks > 0.0 && places > 2)
        .then(|| taken(m) + m.u(CONTROLS + RACK_GAP + SEAT) + 2.0 * pitch - m.u(0.18))
}

/// What the head and the frame take of the window's height, in points.
fn taken(m: &Metrics) -> f32 {
    m.u(HEAD + 0.15 + crate::ui::housing::RIM)
}

/// A fader's value for a level of `db` (`params::channel`'s law, which is the meters' too).
fn at_db(db: f32) -> f32 {
    ((db + 60.0) / 66.0).powf(1.0 / 0.6)
}

/// Draws the mixer in the housing's `rect`, `full` the height it has when it fills the view. [`show`] in the app's look.
#[allow(clippy::too_many_arguments)]
pub fn show_housed(
    ui: &mut Ui,
    cx: &UiCtx,
    song: &mut Song,
    state: &mut MixerState,
    rect: Rect,
    full: f32,
    meters: Option<&[ModuleMeter]>,
) -> Vec<(usize, i32, f32)> {
    let m = cx.m;
    let base = ui.id().with("mixer");
    #[cfg(test)]
    ui.data_mut(|d| d.insert_temp(Id::new("mixer base"), base));
    // Nothing between the strips reaches the song under them.
    ui.interact(rect, base.with("plate"), Sense::click_and_drag());
    let head = rect.with_max_y(rect.top() + m.u(HEAD));
    let soloed = any_soloed(song);
    let unsolo = paint_head(ui, cx, song, state, base, head, soloed);

    let body = rect
        .with_min_y(head.bottom())
        .shrink2(vec2(m.u(SIDE), 0.0))
        .with_max_y(rect.bottom() - m.u(0.11));
    // The strips go on behind the transport; their field's lower edge is seen where the controls end, and from there on up
    // only once the whole mixer shows.
    let whole = (rect.top() + full - m.u(crate::ui::housing::RIM + 0.11)).max(body.bottom());
    let longer = (body.height() - m.u(CONTROLS)).max(0.0);
    let foot = whole.min(body.bottom() + 3.0 * longer);
    let clip = ui.clip_rect();
    // The tracks stand as they do in the song (owner, 30.12.), wherever the file has them.
    let (order, master): (Vec<usize>, Vec<usize>) =
        (song.playlist().into_iter()).partition(|&i| song.channels[i].kind != ChannelKind::Master);
    let area = body
        .with_min_x(body.left() + m.u(MASTER_W))
        .with_max_x(rect.right());
    // As many whole strips as fit fill the width.
    let fit = (area.width() / m.u(STRIP)).floor().max(1.0);
    let unit = (area.width() / fit).min(m.u(1.35 * STRIP));
    let content = order.len() as f32 * unit;
    let tap = scroll_row(ui, state, area, (content, unit), m.u(1.0));
    let [left, right] = mini_mixer::meter_peaks(meters, 0);
    let peak = state.peak.update(left.max(right), ui.input(|i| i.time));
    let peak = (mini_mixer::meter(peak) > 0.0).then(|| {
        crate::ui::anim::moves(ui.ctx());
        20.0 * peak.log10()
    });
    let racks = racks_h(full - taken(m), m);

    #[cfg(test)]
    state.placed.clear();
    let mut changes = Vec::new();
    ui.set_clip_rect(clip.with_max_y(clip.bottom().min(foot)));
    for &i in &master {
        let strip = body.with_min_x(rect.left()).with_max_x(area.left());
        let whole = ui.interact(strip, base.with("master strip"), Sense::click());
        if whole.clicked() {
            state.selected = Some(i);
            state.peak.clipped = false;
        }
        let look = (parts(strip, racks, m), peak);
        draw_strip(ui, cx, song, state, (base, i), look, meters, &mut changes);
    }
    ui.set_clip_rect(clip);
    // The joints between the strips; the one beside the master stands still.
    let y = body.with_max_y(foot).y_range().shrink(m.t());
    let seam = |painter: &eframe::egui::Painter, x: f32| {
        let line = |ink| Stroke::new(m.t() * 0.6, ink);
        painter.vline(x, y, line(gear::shade(cx, -0.65)));
        painter.vline(x + m.t() * 0.6, y, line(Color32::from_white_alpha(24)));
    };

    let mut row = ui.new_child(UiBuilder::new().max_rect(area));
    row.set_clip_rect(area.with_max_y(foot).intersect(clip));
    for (p, &i) in order.iter().enumerate() {
        let left = area.left() + p as f32 * unit - state.scroll;
        if left >= area.right() || left + unit <= area.left() {
            continue;
        }
        let strip = Rect::from_min_size(pos2(left, area.top()), vec2(unit, area.height()));
        let parts = parts(strip, racks, m);
        if let Some(at) = tap
            && strip.contains(at)
            && ![parts.eq, parts.pan, parts.fader_touch(m), parts.keys]
                .iter()
                .any(|r| r.contains(at))
        {
            state.selected = Some(i);
        }
        let look = (parts, None);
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
        seam(row.painter(), strip.right() - m.t() * 0.6);
    }
    seam(ui.painter(), area.left() - m.t() * 0.6);
    crate::ui::housing::field(
        ui.painter(),
        cx,
        body.with_min_x(rect.left())
            .with_max_x(rect.right())
            .with_max_y(foot),
    );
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
    crate::haptics::pressed(ui.ctx(), &key, crate::haptics::Kind::Button);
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
    (parts, peak): (Parts, Option<f32>),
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
        // The chosen one is of lighter metal, from joint to joint.
        let tones = (gear::shade(cx, 0.26), gear::shade(cx, 0.09));
        gear::slab(&painter, parts.controls, 0.0, tones.0, tones.1);
    }

    // The name on a strip of matt tape that lies in a trough of its own.
    gear::glass(&painter, cx, parts.tape, m.u(0.12));
    let tape = parts.tape.shrink(m.u(0.11));
    let matt = gear::mix(color, Color32::from_rgb(0x8c, 0x8a, 0x86), 0.24);
    let tones = (gear::tone(matt, 0.04), gear::tone(matt, -0.07));
    gear::slab(&painter, tape, m.u(0.03), tones.0, tones.1);
    let written = gear::mix(matt, Color32::from_rgb(14, 15, 17), 0.9);
    let room = tape.shrink2(vec2(m.u(0.08), 0.0));
    gear::label(&painter, cx, room, mid, &channel.name, 8, written);

    if parts.eq.is_positive() {
        let eq = channel.rack.own_eq();
        let heard = eq.and_then(|eq| {
            let of =
                |mm: &&ModuleMeter| mm.key.channel == i && mm.key.instance_id == eq.instance_id;
            meters?.iter().find(of)
        });
        crate::panels::small_eq(
            ui,
            cx,
            parts.eq,
            eq,
            heard.map(|mm| &mm.analysis[..]),
            color,
        );
        let tap = focus::interact(ui, parts.eq, base.with((i, "eq")), Sense::click());
        crate::haptics::pressed(ui.ctx(), &tap, crate::haptics::Kind::Button);
        if tap.clicked() {
            state.asked = Some(Asked::Eq(i));
        }
    }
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
        ((i, TROUGH), parts.modules),
        ((i, EQ_WINDOW), parts.eq),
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
        gear::mix(color, Color32::WHITE, 0.3),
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
            false => crate::ui::widgets::gear::light(cx),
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
        let at = (base, i);
        if let Some(ask) = devices(ui, cx, channel.rack.shown(), at, parts.modules) {
            state.asked = Some(ask);
        }
    }
}

/// A track's `modules` as small devices under each other in their `trough`: a metal front with the module's symbol in a
/// dark window and its name under it, and after the last one a `+`. What was tapped.
fn devices(
    ui: &mut Ui,
    cx: &UiCtx,
    modules: &[crate::song::ModuleInstance],
    (base, channel): (Id, usize),
    trough: Rect,
) -> Option<Asked> {
    use crate::ui::rack::glyph;
    let m = cx.m;
    let mid = Align2::CENTER_CENTER;
    let painter = ui.painter().clone();
    gear::glass(&painter, cx, trough, m.u(0.14));
    let seat = trough.shrink(m.u(SEAT));
    // Whole devices fill the trough; what has no room slides in from below, as the names in the rack's head do.
    let (pitch, places) = pitch(trough.height(), m);
    let id = base.with((channel, "modules"));
    let at = slide(ui, id, trough, pitch, modules.len() + 1, places);
    let clip = ui.clip_rect();
    // None of the next device shows below the last whole one.
    let window = trough
        .shrink(m.u(0.03))
        .with_max_y(seat.bottom() - m.u(0.08));
    ui.set_clip_rect(clip.intersect(window));
    let painter = ui.painter().clone();
    let mut asked = None;
    for k in 0..=modules.len() {
        let slot = Rect::from_min_size(
            pos2(seat.left(), seat.top() + (k as f32 - at) * pitch),
            vec2(seat.width(), pitch - m.u(0.1)),
        );
        if slot.top() >= ui.clip_rect().bottom() || slot.bottom() <= ui.clip_rect().top() {
            continue;
        }
        let row = ui.interact(slot, base.with((channel, "module", k)), Sense::click());
        crate::haptics::pressed(ui.ctx(), &row, crate::haptics::Kind::Button);
        let ask = match modules.get(k) {
            Some(module) => {
                let on = module.params.first().is_none_or(|&v| v >= 0.5);
                let down = row.is_pointer_button_down_on();
                gear::front(&painter, cx, slot, m.u(0.12));
                let window = slot.shrink(m.u(0.14)).with_max_y(slot.bottom() - m.u(0.62));
                gear::glass(&painter, cx, window, m.u(0.08));
                let edge = (window.height() * 0.78).min(window.width() * 0.6);
                glyph::paint(&painter, cx, (window, edge), glyph::of(module), on);
                if down {
                    painter.rect_filled(slot, m.u(0.12), Color32::from_black_alpha(50));
                }
                let name = match crate::song::plugin::is_plugin(module.type_id) {
                    true => module.title(),
                    false => crate::ui::rack::module_name(module.type_id),
                };
                let room = Rect::from_x_y_ranges(
                    slot.left() + m.u(0.1)..=slot.right() - m.u(0.1),
                    window.bottom() + m.u(0.04)..=slot.bottom() - m.u(0.06),
                );
                let ink = gear::ink(cx, if on { 0.92 } else { 0.5 });
                gear::label(&painter, cx, room, mid, &name.to_uppercase(), 5, ink);
                Asked::Rack(channel, module.instance_id)
            }
            None => {
                gear::key_face(ui, cx, &row, slot, (false, gear::light(cx)));
                let (c, arm) = (slot.center(), m.u(0.24));
                let stroke = Stroke::new(m.t() * 0.7, gear::ink(cx, 0.55));
                painter.hline(c.x - arm..=c.x + arm, c.y, stroke);
                painter.vline(c.x, c.y - arm..=c.y + arm, stroke);
                Asked::Add(channel)
            }
        };
        if row.clicked() {
            asked = Some(ask);
        }
    }
    ui.set_clip_rect(clip);
    asked
}

/// How far a trough of devices is pulled, between frames: its place in devices, the finger's grip on it (where it came
/// down, the place then, and whether it pulls), and how fast it goes.
#[derive(Clone, Copy, Debug, Default)]
struct Pulled {
    at: f32,
    grip: Option<(Pos2, f32, bool)>,
    speed: f32,
}

/// The place of the `trough` with `count` devices, `pitch` points apart, `places` of which show at once: a finger pulls it
/// up and down, with a fine tick for each device, and let go it comes to rest on a whole one.
fn slide(ui: &Ui, id: Id, trough: Rect, pitch: f32, count: usize, places: usize) -> f32 {
    let last = count.saturating_sub(places) as f32;
    let mut p: Pulled = ui.ctx().data(|d| d.get_temp(id)).unwrap_or_default();
    let (pressed, down, pos, dt) = ui.input(|i| {
        let q = &i.pointer;
        let dt = i.stable_dt.clamp(0.001, 0.05);
        (q.primary_pressed(), q.primary_down(), q.interact_pos(), dt)
    });
    let was = p.at;
    let on_top = |at: Pos2| {
        trough.intersect(ui.clip_rect()).contains(at)
            && (ui.ctx().layer_id_at(at)).is_none_or(|l| l == ui.layer_id())
    };
    if let Some(at) = pos.filter(|&at| pressed && last > 0.0 && on_top(at)) {
        p.grip = Some((at, p.at, false));
    }
    match (p.grip, pos) {
        (Some((from, start, pulls)), Some(at)) if down => {
            let way = at - from;
            // A pull sideways is the mixer's.
            if !pulls && way.x.abs() > 0.5 * pitch && way.x.abs() > way.y.abs() {
                p.grip = None;
            } else if pulls || way.y.abs() > 0.14 * pitch {
                p.at = (start - way.y / pitch).clamp(-0.25, last + 0.25);
                p.speed = 0.6 * p.speed + 0.4 * (p.at - was) / dt;
                p.grip = Some((from, start, true));
            }
        }
        _ => {
            if p.grip.take().is_some() {
                // A flick goes on for as far as it was fast.
                p.speed = (p.speed * 0.16).clamp(-3.0, 3.0);
            }
            let to = (p.at + p.speed).round().clamp(0.0, last);
            p.speed = to - p.at;
            let step = p.speed * (1.0 - (-dt / 0.07).exp());
            p.at = if (to - p.at).abs() < 0.01 {
                to
            } else {
                p.at + step
            };
            p.speed = to - p.at;
        }
    }
    if p.at.round() != was.round() {
        crate::haptics::play(ui.ctx(), crate::haptics::Kind::Detent);
    }
    if p.at != was || p.grip.is_some() {
        ui.ctx().request_repaint();
    }
    ui.ctx().data_mut(|d| d.insert_temp(id, p));
    p.at
}

/// The marks of a fader's scale: their names and places.
pub(crate) static DBS: std::sync::LazyLock<Vec<(&'static str, f32)>> =
    std::sync::LazyLock::new(|| {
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
        let racks = racks_h(m.u(38.0), &m);
        let mut last = 0.0;
        for h in [8.0, 13.7, 25.0, 27.0, 38.0] {
            let r = Rect::from_min_size(pos2(10.0, 20.0), vec2(m.u(2.8), m.u(h)));
            let p = parts(r, racks, &m);
            assert_eq!(p.modules.is_positive(), h > 24.5, "{h}");
            let all = [p.tape, p.eq, p.pan, p.fader, p.value, p.keys, p.modules];
            let all: Vec<Rect> = all.into_iter().filter(|r| r.is_positive()).collect();
            for pair in all.windows(2) {
                assert!(pair[0].bottom() <= pair[1].top() + 0.01, "{h}: {pair:?}");
            }
            assert!(
                all[..6.min(all.len() - 1)]
                    .iter()
                    .all(|a| r.contains_rect(*a)),
                "{h}"
            );
            assert!(p.fader.height() > m.u(3.0), "{h}: {:?}", p.fader);
            // The pull never makes the fader shorter, and the racks stand still under it once they show.
            assert!(p.fader.height() >= last || !p.pan.is_positive());
            last = p.fader.height();
            if p.modules.is_positive() {
                let top = m.u(CONTROLS + RACK_GAP);
                assert!((p.modules.top() - r.top() - top).abs() < 0.01, "{h}");
                assert!((p.modules.height() - racks).abs() < 0.01, "{h}");
            }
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
