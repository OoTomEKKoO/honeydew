//! The channel properties dialog, the track menu's `Channel Settings`: the title and the close X over the
//! `Channel Name` field and the `Channel Color` slider (the hue, `CHHD` @1036). The `Channel Name` field is inline,
//! with `Enter Channel Name` as its hint. A floating dialog centred in the content area, above the transport bar, over
//! the screen dimmed to α 0.6. An instrument or drum channel's dialog is twice as wide, its MIDI input (Honeydew's
//! own, [`midi_rows`]) on the right.

use eframe::egui::{
    self, Align, Align2, Color32, Id, Key, Margin, Rect, Sense, TextEdit, Ui, vec2,
};

use super::{AppCtx, Nav};
use crate::metrics::FontSize;
use crate::midi::device::{MidiChoice, menu};
use crate::params::{menu_index, menu_value};
use crate::song::ChannelFileState;
use crate::theme::channel_color;
use crate::ui::UiCtx;
use crate::ui::widgets::{Control, ParamMenu, menu_button};

/// MIDI input names its devices: not on Android or iOS, which have no MIDI input yet.
const MIDI_DEVICES: bool = cfg!(not(mobile));
/// The `MIDI Channel` menu: All, then 1…16, six to a column.
const MIDI_CHANNELS: [&str; 17] = [
    "All", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16",
];

/// Shows `channel`'s dialog, modal, `name` holding its field's text. The name applies on Enter, which closes the
/// dialog, or on a click outside, which closes it too; a blank one is ignored, and Escape closes it without the name
/// (as the Save dialog's Escape drops its field). The colour applies as the
/// slider moves, the MIDI input as it is picked. All are param edits (the audio never reads them): one undo step each,
/// a drag's at its release. A gone channel closes it.
pub fn show(ui: &mut egui::Ui, app: &mut AppCtx, channel: usize, name: &mut String) -> Option<Nav> {
    if app.song.channels.get(channel).is_none() {
        return Some(Nav::Close);
    }
    plate(ui.ctx(), app, channel, name)
}

/// The parts of the plate from its top, in U, and the room between them.
const PLATE_FIELD: f32 = 1.4;
const PLATE_COLORS: f32 = 2.9;
const PLATE_MIDI: f32 = 1.4;
const PLATE_NAME: f32 = 0.5;
const PLATE_ROOM: f32 = 0.35;

/// [`show`] in the app's look: a plate of the housing's metal that comes up from behind the transport, with the name in a
/// window, the app's sixteen colours and, for a track that plays notes, its MIDI input.
fn plate(ctx: &egui::Context, app: &mut AppCtx, channel: usize, name: &mut String) -> Option<Nav> {
    use crate::ui::{sheet, widgets::gear};
    let m = app.cx.m;
    let cx = &app.cx;
    let id = Id::new("channel_settings");
    crate::ui::modal_shown(ctx);
    let devices: Vec<String> = (menu(app.midi_devices).into_iter())
        .filter_map(|c| match c {
            MidiChoice::Named(name) => Some(name),
            _ => None,
        })
        .collect();
    let ch = &mut app.song.channels[channel];
    let ink = channel_color(ch.hue, cx.theme).to_color32();
    let midi = ch.kind.plays_notes();
    let mut body = PLATE_FIELD + PLATE_ROOM + PLATE_COLORS;
    if midi {
        body += 2.0 * PLATE_ROOM + PLATE_NAME + PLATE_MIDI;
    }
    if midi && MIDI_DEVICES {
        body += PLATE_ROOM + PLATE_MIDI;
    }
    let head = sheet::Head {
        title: "TRACK",
        color: Some(ink),
        ..Default::default()
    };
    let bottom = app.regions.transport.top();
    let escape = crate::ui::close_pressed(ctx);
    let (mut edited, mut rescan) = (false, false);
    let shut = sheet::plate(ctx, id, cx, (head, bottom), m.u(body), |ui, room| {
        let mut top = room.top();
        let mut strip = |h: f32| {
            let r = Rect::from_x_y_ranges(room.x_range(), top..=top + m.u(h));
            top = r.bottom() + m.u(PLATE_ROOM);
            r
        };
        let done = name_field(ui, cx, id, strip(PLATE_FIELD), "Track name", name);
        let now = Some(crate::theme::Tint::of_hue(ch.hue));
        if let Some(t) = gear::swatches(ui, cx, id, strip(PLATE_COLORS), now) {
            ch.hue = t.hue();
            edited = true;
        }
        if midi {
            let name = strip(PLATE_NAME);
            let quiet = gear::engraved(cx, 0.55);
            gear::label(
                ui.painter(),
                cx,
                name,
                Align2::LEFT_CENTER,
                "MIDI INPUT",
                8,
                quiet,
            );
            let device = MIDI_DEVICES.then(|| strip(PLATE_MIDI));
            let row = strip(PLATE_MIDI);
            let keys = row.with_max_x(row.left() + 0.56 * row.width() - m.u(0.12));
            let menu = row.with_min_x(keys.right() + m.u(0.24));
            gear::glass(ui.painter(), cx, keys, m.u(0.24));
            let file = &mut ch.file;
            let red = crate::theme::RECORD_MATTE.to_color32();
            let toggles = [
                ("MONITOR", "monitor", &mut file.input_monitoring, ink),
                ("ARM", "arm", &mut file.record_armed, red),
            ];
            let seat = keys.shrink(m.u(0.1));
            let half = (seat.width() - m.u(0.08)) / 2.0;
            for (k, (label, leaf, on, light)) in toggles.into_iter().enumerate() {
                let at = seat.min + vec2(k as f32 * (half + m.u(0.08)), 0.0);
                let slot = Rect::from_min_size(at, vec2(half, seat.height()));
                let key = crate::ui::focus::interact(ui, slot, id.with(leaf), Sense::click());
                crate::haptics::pressed(ui.ctx(), &key, crate::haptics::Kind::Button);
                if key.clicked() {
                    *on ^= true;
                    edited = true;
                }
                let painter = ui.painter();
                gear::seated(painter, cx, slot, *on || key.is_pointer_button_down_on());
                let lamp = egui::pos2(slot.left() + m.u(0.45), slot.center().y);
                gear::lamp(painter, cx, lamp, *on, light);
                let room = slot
                    .with_min_x(lamp.x + m.u(0.3))
                    .with_max_x(slot.right() - m.u(0.15));
                let ink = gear::engraved(cx, 0.9);
                gear::label(painter, cx, room, Align2::LEFT_CENTER, label, 9, ink);
            }
            let (menus, opened) = midi_menus(ui, cx, id, ink, (device, menu), &devices, file);
            edited |= menus;
            rescan = opened;
        }
        done
    });
    // Asked twice, the back key says yes only once.
    let closed = shut || escape;
    let renamed = name.trim();
    if closed && !escape && !renamed.is_empty() && renamed != ch.name {
        ch.name = renamed.to_owned();
        edited = true;
    }
    app.midi_rescan |= rescan;
    if edited {
        app.param_edited();
    }
    if closed {
        ctx.memory_mut(|mem| mem.surrender_focus(id.with("name")));
    }
    closed.then_some(Nav::Close)
}

/// A name to type in a window of glass, `hint` while it is empty. Whether Enter ended it.
pub(super) fn name_field(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    hint: &str,
    name: &mut String,
) -> bool {
    use crate::ui::widgets::gear;
    let m = cx.m;
    gear::glass(ui.painter(), cx, rect, m.u(0.24));
    let text = gear::ink(cx, 0.95);
    let visuals = ui.visuals_mut();
    visuals.text_cursor.stroke.color = text;
    visuals.selection.bg_fill = gear::light(cx).gamma_multiply(0.4);
    visuals.selection.stroke.color = text;
    let edit = TextEdit::singleline(&mut *name)
        .id(id.with("name"))
        .hint_text(egui::RichText::new(hint).color(gear::ink(cx, 0.4)))
        .frame(false)
        .margin(Margin::symmetric(m.u(0.4) as i8, 0))
        .font(m.font_id(FontSize::Pt10))
        .text_color(text)
        .desired_width(f32::INFINITY)
        .min_size(rect.size())
        .vertical_align(Align::Center);
    let mut response = ui.put(rect, edit);
    crate::android_text::edit(&mut response, name, usize::MAX);
    if response.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
        return true;
    }
    if crate::android_text::REFOCUS && ui.memory(|mem| mem.focused().is_none()) {
        response.request_focus();
    }
    false
}

/// The menus of [`midi_rows`]: the device's, where there are any, and the MIDI channel's.
fn midi_menus(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    ink: Color32,
    (device, channel): (Option<Rect>, Rect),
    devices: &[String],
    file: &mut ChannelFileState,
) -> (bool, bool) {
    let mut changed = false;
    let input = &mut file.midi_input;
    let mut opened = false;
    if let Some(rect) = device {
        let chosen = input.device.clone();
        let named = devices.iter().map(String::as_str);
        let mut items: Vec<&str> = std::iter::once("All").chain(named).collect();
        // A device unplugged stays chosen, and matches nothing until it is back.
        items.extend(
            chosen
                .as_deref()
                .filter(|d| !devices.iter().any(|x| x == d)),
        );
        let at = (chosen.as_deref()).and_then(|d| items.iter().skip(1).position(|x| *x == d));
        let mut value = menu_value(at.map_or(0, |i| i + 1), items.len());
        let c = Control {
            menu: ParamMenu::Off,
            gear: true,
            boxed: true,
            ..Control::new(id.with("device"), rect, "Device", ink, 0.0)
        };
        let response = menu_button(ui, cx, &c, &items, &mut value);
        opened = response.clicked();
        if response.changed() {
            let i = menu_index(value, items.len());
            input.device = (i > 0).then(|| items[i].to_owned());
            changed = true;
        }
    }
    let n = MIDI_CHANNELS.len();
    let mut value = menu_value(input.channel.map_or(0, |c| usize::from(c) + 1), n);
    let c = Control {
        menu: ParamMenu::Off,
        column_len: Some(6),
        gear: true,
        boxed: true,
        ..Control::new(id.with("midi channel"), channel, "Channel", ink, 0.0)
    };
    if menu_button(ui, cx, &c, &MIDI_CHANNELS, &mut value).changed() {
        let i = menu_index(value, n);
        input.channel = (i > 0).then(|| (i - 1) as u8);
        changed = true;
    }
    (changed, opened)
}
