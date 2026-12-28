//! The sheet that adds a track, opened from the playlist's `+` and by `Insert Channel` (owner's design,
//! `prototypes/drums2/3_menue_details.png`): keys with an icon in groups by what one wants to do, `BEAT`, `SYNTH`,
//! `SAMPLES` and `AUDIO`, and a line that opens the list of the instrument plugins. On a wide window the groups stand in
//! two halves.

use eframe::egui::{self, Align2, Area, Color32, Id, LayerId, Order, Rect, Sense, pos2, vec2};

use crate::icons::{IconId, draw_icon};
use crate::plugins::{self, PluginKind};
use crate::song::plugin::intern;
use crate::song::{ChannelKind, SynthKind};
use crate::theme::Tint;
use crate::ui::popup::{self, PopupItem, PopupResult};
use crate::ui::rack::glyph;
use crate::ui::sheet;
use crate::ui::widgets::gear;
use crate::ui::{UiCtx, anim};

/// What the add-channel popup creates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AddChannelPick {
    Kind(ChannelKind),
    /// An installed instrument plugin's `format:id` UID.
    Plugin(&'static str),
}

/// One key: what it adds, its name, a word under it ("" for none) and its icon.
type Key = (ChannelKind, &'static str, &'static str, IconId);

const fn synth(kind: SynthKind) -> ChannelKind {
    ChannelKind::Synth(kind)
}

/// A group: its heading, its light and its keys.
struct Group {
    name: &'static str,
    light: Tint,
    keys: &'static [Key],
}

const GROUPS: [Group; 4] = [
    Group {
        name: "BEAT",
        light: Tint::Red,
        keys: &[
            (ChannelKind::Drums, "Drums", "Pads + steps", IconId::StepSeq),
            (
                synth(SynthKind::Slicer),
                "Slicer",
                "Chop a loop",
                IconId::AudioClip,
            ),
            (ChannelKind::Rack, "Rack", "Empty", IconId::RackTab),
        ],
    },
    Group {
        name: "SYNTH",
        light: Tint::Green,
        keys: &[
            (
                synth(SynthKind::WavetableOsc),
                "Wavetable Osc",
                "",
                IconId::GraphLane,
            ),
            (
                synth(SynthKind::Sting),
                "Sting",
                "Bass + sequencer",
                IconId::PatternClip,
            ),
            (synth(SynthKind::SuperSaw), "SuperSaw", "", IconId::Piano),
            (
                synth(SynthKind::TransistorBass),
                "Transistor Bass",
                "",
                IconId::Piano,
            ),
            (synth(SynthKind::MiniSynth), "MiniSynth", "", IconId::Piano),
            (synth(SynthKind::GmSynth), "GMSynth", "", IconId::Piano),
            (synth(SynthKind::ThreeXOsc), "3x Osc", "", IconId::Piano),
        ],
    },
    Group {
        name: "SAMPLES",
        light: Tint::Ochre,
        keys: &[
            (
                synth(SynthKind::Sampler),
                "Sampler",
                "Play, stretch, slice",
                IconId::AudioClip,
            ),
            (
                synth(SynthKind::DwSampler),
                "DW Sampler",
                "",
                IconId::AudioClip,
            ),
            (
                synth(SynthKind::SoundFontPlayer),
                "SoundFont",
                "",
                IconId::Music,
            ),
            (
                ChannelKind::Instrument,
                "Instrument",
                "Sounds",
                IconId::Music,
            ),
        ],
    },
    Group {
        name: "AUDIO",
        light: Tint::Sky,
        keys: &[
            (
                ChannelKind::AudioRecord,
                "Record",
                "Microphone",
                IconId::AudioRecord,
            ),
            (
                ChannelKind::AudioClip,
                "Audio Clip",
                "From a file",
                IconId::AudioClip,
            ),
            (
                ChannelKind::EffectTrack,
                "Effect Track",
                "AUX",
                IconId::Mixer,
            ),
        ],
    },
];

/// The sheet's measures, in U: a key's height, the gap between keys, a heading, the title with the grip over it, the
/// plugins' line, the edge, and the widest half.
const KEY_H: f32 = 1.6;
const GAP: f32 = 0.18;
const HEAD_H: f32 = 0.85;
const TITLE_H: f32 = 1.75;
const PLUGINS_H: f32 = 1.35;
const EDGE: f32 = 0.45;
const HALF_W: f32 = 17.0;
/// The keys of a group stand this many side by side.
const COLUMNS: usize = 3;
/// How long the sheet takes to slide in, in seconds, and how far down a pull closes it, in U.
const RISE_S: f32 = 0.18;
const PULL: f32 = 1.5;

/// The installed instrument plugins, the ones built in first.
pub fn plugin_items() -> Vec<PopupItem<AddChannelPick>> {
    let bundled = (plugins::builtin::all().iter())
        .filter(|p| p.instrument())
        .map(|p| (p.uid.to_owned(), p.name.to_owned(), "CLAP"));
    let installed = plugins::available()
        .into_iter()
        .filter(|p| p.kind == PluginKind::Instrument)
        .map(|p| (p.uid, p.name, p.format));
    std::iter::once(PopupItem::header(0, 0, "Plugins:"))
        .chain(
            (bundled.chain(installed).enumerate()).map(|(row, (uid, name, format))| {
                let pick = AddChannelPick::Plugin(intern(&uid));
                PopupItem::new(pick, 0, row + 1, format!("{name} ({format})"))
            }),
        )
        .collect()
}

/// The id of the key that adds `kind` on the sheet `id`.
pub fn key_id(id: Id, kind: ChannelKind) -> Id {
    id.with(kind.label())
}

/// How tall `groups` are over each other, in U.
fn stacked(groups: &[Group]) -> f32 {
    let rows = |g: &Group| g.keys.len().div_ceil(COLUMNS) as f32;
    groups
        .iter()
        .map(|g| HEAD_H + rows(g) * (KEY_H + GAP))
        .sum()
}

/// The sheet `id` over the window, while it is open: what was picked, and whether it closes (a pick, a tap beside it, a
/// pull down on its head, Escape).
pub fn show(ctx: &egui::Context, id: Id, cx: &UiCtx) -> PopupResult<AddChannelPick> {
    let m = cx.m;
    let screen = ctx.content_rect();
    // The plugins' list, over the sheet's place.
    let listed = id.with("plugins");
    if ctx.data(|d| d.get_temp::<bool>(listed)).unwrap_or(false) {
        let room = screen.shrink2(vec2(0.0, 0.06 * screen.height()));
        let result = popup::show(
            ctx,
            listed.with("list"),
            screen.center(),
            room,
            &plugin_items(),
            cx,
        );
        if result.close {
            ctx.data_mut(|d| d.remove::<bool>(listed));
        }
        return result;
    }
    let mut result = PopupResult {
        selected: None,
        close: false,
    };
    let backdrop = popup::backdrop(ctx, id);
    let escape = crate::ui::close_pressed(ctx);
    result.close |= escape || backdrop.clicked() || backdrop.secondary_clicked();

    let halves = screen.width() > screen.height() && screen.width() > m.u(1.3 * HALF_W);
    let (left, right) = GROUPS.split_at(if halves { 2 } else { GROUPS.len() });
    let plugins_h = PLUGINS_H + GAP;
    let tall = match halves {
        true => stacked(left).max(stacked(right) + plugins_h),
        false => stacked(left) + plugins_h,
    };
    let full = TITLE_H + tall + EDGE;
    // A window too low for the keys gets lower ones, all of them in reach.
    let scale = (screen.height() * 0.96 / m.u(full)).min(1.0);
    let u = |v: f32| m.u(v) * scale;
    let width = match halves {
        true => (screen.width()).min(m.u(2.0 * HALF_W)),
        false => screen.width().min(m.u(1.3 * HALF_W)),
    };
    let rise = (anim::elapsed(ctx, id) / RISE_S).min(1.0);
    if rise < 1.0 {
        ctx.request_repaint();
    }
    let rise = 1.0 - (1.0 - rise).powi(3);
    let pulled = id.with("pull");
    let pull = ctx.data(|d| d.get_temp::<f32>(pulled)).unwrap_or(0.0);
    let height = u(full);
    let top = screen.bottom() - height * rise + pull;
    let rect = Rect::from_min_size(
        pos2(screen.center().x - width / 2.0, top),
        vec2(width, height),
    );
    let ink = cx.theme.colors.background.to_color32();
    let dim = anim::dim(ink, anim::DIM_ALPHA * rise);
    let layer = LayerId::new(Order::Foreground, id);
    ctx.layer_painter(layer).rect_filled(screen, 0.0, dim);
    crate::ui::leaving::shown(ctx, layer, rect, dim, 1);
    Area::new(id)
        .order(Order::Foreground)
        .fixed_pos(rect.min)
        .constrain(false)
        .fade_in(false)
        .show(ctx, |ui| {
            // The sheet swallows what misses its keys.
            ui.allocate_exact_size(rect.size(), Sense::hover());
            ui.interact(rect, id.with("sheet"), Sense::click());
            let painter = ui.painter().clone();
            sheet::metal_face(&painter, cx, rect);
            // The head: the grip and the name; a pull down on it closes the sheet.
            let head = rect.with_max_y(rect.top() + u(TITLE_H));
            let grab = ui.interact(head, id.with("head"), Sense::click_and_drag());
            if grab.dragged() {
                let to = (pull + grab.drag_delta().y).max(0.0);
                ui.data_mut(|d| d.insert_temp(pulled, to));
            }
            if grab.drag_stopped() {
                result.close |= pull > m.u(PULL);
                ui.data_mut(|d| d.remove::<f32>(pulled));
            }
            sheet::grip(&painter, cx, rect);
            let edge = u(EDGE);
            let named = sheet::Head {
                title: "NEW TRACK",
                ..Default::default()
            };
            result.close |= sheet::title(ui, cx, id, head, named);

            let body = rect.with_min_y(head.bottom()).shrink2(vec2(edge, 0.0));
            let (one, two) = match halves {
                true => body.split_left_right_at_fraction(0.5),
                false => (body, body),
            };
            let gap = u(GAP);
            let mut place = |groups: &[Group], room: Rect| {
                let mut y = room.top();
                for group in groups {
                    let head = Rect::from_x_y_ranges(room.x_range(), y..=y + u(HEAD_H));
                    let quiet = gear::engraved(cx, 0.6);
                    gear::label(
                        &painter,
                        cx,
                        head,
                        Align2::LEFT_CENTER,
                        group.name,
                        8,
                        quiet,
                    );
                    y = head.bottom();
                    // The keys of a group lie in one trough; blank plates close the places left over.
                    let rows = group.keys.len().div_ceil(COLUMNS);
                    let trough = Rect::from_x_y_ranges(
                        room.x_range(),
                        y..=y + rows as f32 * u(KEY_H + GAP) - gap * 0.4,
                    );
                    gear::glass(&painter, cx, trough, m.u(0.22));
                    let seat = trough.shrink(m.u(0.09));
                    let gap = m.u(0.07);
                    let w = (seat.width() - gap * (COLUMNS - 1) as f32) / COLUMNS as f32;
                    let h = (seat.height() - gap * (rows - 1) as f32) / rows as f32;
                    let place = |i: usize| {
                        let (c, r) = ((i % COLUMNS) as f32, (i / COLUMNS) as f32);
                        let at = seat.min + vec2(c * (w + gap), r * (h + gap));
                        Rect::from_min_size(at, vec2(w, h))
                    };
                    for i in group.keys.len()..rows * COLUMNS {
                        let mut blank = painter.clone();
                        blank.multiply_opacity(0.45);
                        gear::seated(&blank, cx, place(i), false);
                    }
                    for (i, key) in group.keys.iter().enumerate() {
                        let key_rect = place(i);
                        if add_key(
                            ui,
                            cx,
                            key_id(id, key.0),
                            key_rect,
                            key,
                            gear::hue(group.light),
                        ) {
                            result.selected = Some(AddChannelPick::Kind(key.0));
                            result.close = true;
                        }
                    }
                    y += rows as f32 * u(KEY_H + GAP);
                }
                y
            };
            let y = match halves {
                true => {
                    place(left, one.with_max_x(one.right() - 0.5 * edge));
                    place(right, two.with_min_x(two.left() + 0.5 * edge))
                }
                false => place(left, body),
            };
            let room = if halves {
                two.with_min_x(two.left() + 0.5 * edge)
            } else {
                body
            };
            let seat = Rect::from_x_y_ranges(room.x_range(), y + gap..=y + gap + u(PLUGINS_H));
            let line =
                crate::ui::focus::interact(ui, seat, id.with("plugins line"), Sense::click());
            gear::glass(&painter, cx, seat, m.u(0.22));
            let cap = seat.shrink(m.u(0.09));
            gear::seated(&painter, cx, cap, line.is_pointer_button_down_on());
            let text = seat.shrink2(vec2(m.u(0.4), 0.0));
            let strong = gear::engraved(cx, 0.92);
            gear::label(
                &painter,
                cx,
                text,
                Align2::LEFT_CENTER,
                "PLUGINS",
                9,
                strong,
            );
            let count = format!("{} installed  ›", plugin_items().len() - 1);
            let quiet = gear::engraved(cx, 0.6);
            gear::label(&painter, cx, text, Align2::RIGHT_CENTER, &count, 8, quiet);
            if line.clicked() {
                crate::haptics::fine(ui.ctx());
                ui.data_mut(|d| d.insert_temp(listed, true));
                ui.ctx().request_repaint();
            }
        });
    popup::raise(ctx, id, backdrop.layer_id);
    if result.close {
        ctx.data_mut(|d| d.remove::<f32>(pulled));
    }
    result
}

/// One raised key: its icon in the group's light, its name and the word under it.
fn add_key(
    ui: &mut egui::Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    &(kind, name, word, icon): &Key,
    light: Color32,
) -> bool {
    let m = cx.m;
    let key = crate::ui::focus::interact(ui, rect, id, Sense::click());
    key.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
    crate::haptics::pressed(ui.ctx(), &key, crate::haptics::Kind::Confirm);
    let painter = ui.painter();
    let down = key.is_pointer_button_down_on();
    gear::seated(painter, cx, rect, down);
    let face = rect;
    // Its symbol shines in a small window of its own.
    let side = (0.74 * face.height()).min(0.27 * face.width());
    let window = Rect::from_center_size(
        pos2(
            face.left() + 0.13 * face.height() + side / 2.0,
            face.center().y,
        ),
        vec2(side, side),
    );
    gear::glass(painter, cx, window, m.u(0.12));
    match kind {
        ChannelKind::Synth(kind) => {
            let sign = glyph::sign(kind.type_id(), None);
            glyph::paint_in(painter, cx, (window, 0.74 * side), sign, light);
        }
        _ => draw_icon(painter, window, icon, light, 0.72, m),
    }
    let seat = window.expand2(vec2(m.u(0.16), 0.0));
    let text = face.with_min_x(seat.right()).shrink2(vec2(m.u(0.06), 0.0));
    let (strong, quiet) = (gear::engraved(cx, 0.95), gear::engraved(cx, 0.6));
    let left = Align2::LEFT_CENTER;
    if word.is_empty() {
        gear::label(painter, cx, text, left, name, 9, strong);
        return key.clicked();
    }
    let middle = text.center().y + 0.04 * text.height();
    let (up, low) = text.split_top_bottom_at_y(middle);
    let up = up.with_min_y(up.top() + 0.16 * text.height());
    gear::label(painter, cx, up, left, name, 9, strong);
    let low = low.with_max_y(low.bottom() - 0.16 * text.height());
    gear::label(painter, cx, low, left, word, 7, quiet);
    key.clicked()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nothing the app can add is missing on the sheet, and nothing stands there twice.
    #[test]
    fn every_kind_of_track_has_its_key() {
        let keys: Vec<ChannelKind> = GROUPS.iter().flat_map(|g| g.keys).map(|k| k.0).collect();
        let all: Vec<ChannelKind> = (ChannelKind::ADDABLE.into_iter())
            .chain(SynthKind::ALL.map(ChannelKind::Synth))
            .collect();
        for kind in &all {
            let n = keys.iter().filter(|k| *k == kind).count();
            assert_eq!(n, 1, "{}", kind.label());
        }
        assert_eq!(keys.len(), all.len());
    }

    #[test]
    fn installed_instrument_plugins_have_selectable_rows() {
        let menu = plugin_items();
        assert!(menu.iter().any(|item| matches!(item.id,
            Some(AddChannelPick::Plugin(uid)) if uid == crate::plugins::builtin::named("Lemon Trio").uid)));
        assert!(
            (menu.iter().filter(|item| !item.is_header()))
                .all(|item| matches!(item.id, Some(AddChannelPick::Plugin(_))))
        );
    }
}
