//! The channel properties dialog, the track menu's `Channel Settings`: the title and the close X over the
//! `Channel Name` field and the `Channel Color` slider (the hue, `CHHD` @1036). The `Channel Name` field is inline,
//! with `Enter Channel Name` as its hint. A floating dialog centred in the content area, above the transport bar, over
//! the screen dimmed to α 0.6. An instrument or drum channel's dialog is twice as wide, its MIDI input (Honeydew's
//! own, [`midi_rows`]) on the right.

use eframe::egui::{
    self, Align, Align2, Area, Color32, Id, Key, Margin, Order, Rect, Sense, TextEdit, Ui, vec2,
};

use super::{AppCtx, Nav};
use crate::icons::IconId;
use crate::metrics::FontSize;
use crate::midi::device::{MidiChoice, menu};
use crate::params::{menu_index, menu_value};
use crate::song::ChannelFileState;
use crate::theme::{Tone, channel_color, split_hue};
use crate::ui::UiCtx;
use crate::ui::widgets::{Button, Control, ParamMenu, button, h_slider, menu_button};

/// The box, in U.
const SIZE: [f32; 2] = [10.0, 11.0];
/// Inset of the rows from the box's sides.
const PAD: f32 = 0.5;
/// Rows from the box's top: (top, height), in U.
const TITLE: (f32, f32) = (0.25, 1.0);
const CAPTION: (f32, f32) = (1.5, 0.5);
const FIELD: (f32, f32) = (2.0, 1.25);
const SLIDER: (f32, f32) = (3.5, 2.0);
/// The colour palettes (Tag 4): three tones (vivid, pastel, deep) of [`PALETTE_SWATCHES`] ready colours, each a row of this
/// height, from this top, with this gap between the rows. No names: the colours say it. Each swatch is about 1.1 U wide and
/// 1.5 U tall, a good touch target.
const PALETTE_TOP: f32 = 5.7;
const PALETTE_ROW: f32 = 1.5;
const PALETTE_GAP: f32 = 0.2;
const PALETTE_SWATCHES: usize = 8;
/// The close X's cell at the top-right corner.
const CLOSE: f32 = 1.5;
/// The monitor and arm buttons' disc: 0.7 × half the rect height, as the rack's input row; and the gap after each.
const ICON_DISC: f32 = 0.7;
const BUTTON_GAP: f32 = 0.25;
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
    let Some(ch) = app.song.channels.get(channel) else {
        return Some(Nav::Close);
    };
    if crate::ui::sheet::styled(&app.cx) {
        return plate(ui.ctx(), app, channel, name);
    }
    let ctx = ui.ctx().clone();
    let (theme, m) = (app.cx.theme, app.cx.m);
    let c = &theme.colors;
    let (text, bg) = (c.text.to_color32(), c.background.to_color32());
    let screen = app.regions.screen;
    let area = app.regions.area;
    // Two columns for an instrument or drum channel, as wide as a floating dialog gets (min(20 U, W − 4 px)).
    let midi = ch.kind.plays_notes();
    let width = if midi {
        m.u(2.0 * SIZE[0]).min(screen.width() - 4.0 / m.ppp())
    } else {
        m.u(SIZE[0])
    };
    let rect = Rect::from_center_size(area.center(), vec2(width, m.u(SIZE[1])));
    let (left, right) = if midi {
        rect.split_left_right_at_fraction(0.5)
    } else {
        (rect, rect)
    };
    let rows = |column: Rect| {
        move |(top, h): (f32, f32)| {
            Rect::from_x_y_ranges(
                column.left() + m.u(PAD)..=column.right() - m.u(PAD),
                rect.top() + m.u(top)..=rect.top() + m.u(top + h),
            )
        }
    };
    let row = rows(left);
    let id = Id::new("channel_settings");
    // A dialog box (`dialog::dialog_box`): no animation, the screen dimmed to α 0.6 under the floating panel from the
    // first frame, over a backdrop that takes every click outside it.
    let backdrop = crate::ui::dialog::dialog_box(&ctx, id, (c, m), screen, rect);
    let escape = crate::ui::close_pressed(&ctx);
    let mut close = backdrop.clicked() || backdrop.secondary_clicked() || escape;
    let mut hue = ch.hue;
    // The MIDI layer's devices, by name.
    let devices: Vec<String> = (menu(app.midi_devices).into_iter())
        .filter_map(|c| match c {
            MidiChoice::Named(name) => Some(name),
            _ => None,
        })
        .collect();
    let (mut midi_edited, mut rescan) = (false, false);
    Area::new(id)
        .order(Order::Foreground)
        .fixed_pos(rect.min)
        .constrain(false)
        .fade_in(false)
        .show(&ctx, |ui| {
            ui.allocate_exact_size(rect.size(), Sense::hover());
            let painter = ui.painter().clone();
            let title = rows(rect)(TITLE);
            let font = m.font_id(FontSize::Pt12);
            painter.text(
                title.center(),
                Align2::CENTER_CENTER,
                "Channel Settings",
                font,
                text,
            );
            let caption = row(CAPTION);
            let font = m.font_id(FontSize::Pt8);
            painter.text(
                caption.left_center(),
                Align2::LEFT_CENTER,
                "Channel Name",
                font,
                text,
            );

            let field = row(FIELD);
            painter.rect_filled(field, 0.0, bg);
            let visuals = ui.visuals_mut();
            visuals.text_cursor.stroke.color = text;
            visuals.selection.bg_fill = c.accent.to_color32().gamma_multiply(0.5);
            visuals.selection.stroke.color = text;
            let edit = TextEdit::singleline(&mut *name)
                .id(id.with("name"))
                .hint_text("Enter Channel Name")
                .frame(false)
                .margin(Margin::symmetric(m.u(0.25) as i8, 0))
                .font(m.font_id(FontSize::Pt10))
                .text_color(text)
                .desired_width(f32::INFINITY)
                .min_size(field.size())
                .vertical_align(Align::Center);
            let mut response = ui.put(field, edit);
            crate::android_text::edit(&mut response, name, usize::MAX);
            if response.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                close = true;
            } else if crate::android_text::REFOCUS && ui.memory(|mem| mem.focused().is_none()) {
                // On Android a focused field opens the system text editor over the dialog, on iOS the keyboard:
                // there a tap on the field renames (#68).
                response.request_focus();
            }

            let ink = channel_color(hue, theme).to_color32();
            // The slider moves the hue inside the channel's tone; the palettes below pick tone and hue at once.
            let (tone, mut base) = split_hue(hue);
            let control = Control {
                menu: ParamMenu::Off,
                bipolar: false,
                ..Control::new(id.with("color"), row(SLIDER), "Channel Color", ink, base)
            };
            h_slider(ui, &app.cx, &control, &mut base, |_| String::new());
            hue = tone.offset() + base;
            hue = palettes(ui, &app.cx, id, &row, hue);
            if midi {
                let colors = &theme.colors;
                let contrast = colors
                    .best_contrasting(channel_color(hue, theme), &colors.contrast_candidates());
                let file = &mut app.song.channels[channel].file;
                let inks = (ink, contrast.to_color32());
                (midi_edited, rescan) =
                    midi_rows(ui, &app.cx, id, &rows(right), inks, &devices, file);
            }
            // The close X, as a click outside: the name applies.
            let x = Rect::from_min_size(
                rect.right_top() - vec2(m.u(CLOSE), 0.0),
                vec2(m.u(CLOSE), m.u(CLOSE)),
            );
            let surface = (c.menu_fill.to_color32(), 0.375);
            close |= crate::ui::buttons::close_x(ui, &app.cx, id.with("close"), x, surface, 0.6)
                .clicked();
        });
    let ch = &mut app.song.channels[channel];
    let mut edited = hue != ch.hue || midi_edited;
    app.midi_rescan |= rescan;
    ch.hue = hue;
    let renamed = name.trim();
    if close && !escape && !renamed.is_empty() && renamed != ch.name {
        ch.name = renamed.to_owned();
        edited = true;
    }
    if edited {
        app.param_edited();
    }
    if close {
        // Or the undo shortcut stays the field's until egui notices it is gone.
        ctx.memory_mut(|mem| mem.surrender_focus(id.with("name")));
    }
    close.then_some(Nav::Close)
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
                crate::haptics::pressed(ui.ctx(), &key, crate::haptics::Kind::Key);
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

/// The three palettes (Vivid, Pastel, Earth) as rows of swatches in the left column (`row`): a tap on a swatch gives the
/// channel that tone and hue. The current one wears a ring. Returns the (new) stored hue value.
fn palettes(ui: &mut Ui, cx: &UiCtx, id: Id, row: &dyn Fn((f32, f32)) -> Rect, hue: f32) -> f32 {
    let (m, colors) = (cx.m, &cx.theme.colors);
    let text = colors.text.to_color32();
    let (now_tone, now_base) = split_hue(hue);
    let mut chosen = hue;
    for (r, tone) in Tone::ALL.into_iter().enumerate() {
        let top = PALETTE_TOP + r as f32 * (PALETTE_ROW + PALETTE_GAP);
        let swatches = row((top, PALETTE_ROW));
        let w = swatches.width() / PALETTE_SWATCHES as f32;
        for k in 0..PALETTE_SWATCHES {
            let base = k as f32 / (PALETTE_SWATCHES - 1) as f32;
            // The touch cell is the whole share of the row; only the painted swatch leaves a gap.
            let cell = Rect::from_min_size(
                swatches.min + vec2(w * k as f32, 0.0),
                vec2(w, swatches.height()),
            );
            let response = ui.interact(cell, id.with(("swatch", r, k)), Sense::click());
            let color = channel_color(tone.offset() + base, cx.theme).to_color32();
            let shown = cell.shrink(m.u(0.07));
            ui.painter().rect_filled(shown, m.u(0.22), color);
            let current =
                tone == now_tone && (base - now_base).abs() < 0.5 / (PALETTE_SWATCHES - 1) as f32;
            if current {
                ui.painter().rect_stroke(
                    shown.expand(m.u(0.03)),
                    m.u(0.25),
                    egui::Stroke::new(2.5 * m.t(), text),
                    egui::StrokeKind::Outside,
                );
            }
            if response.clicked() {
                chosen = tone.offset() + base;
            }
        }
    }
    chosen
}

/// An instrument or drum channel's MIDI input in the right column (`row`), level with the left one's rows: the
/// `MIDI Input` caption; the `Device` menu, `All` and `devices` (and the chosen one while it is missing), level with
/// the name field; then the monitor (CHHD@1056) and arm (CHHD@1060) buttons, which the rack's audio-input row has on
/// an Audio Record channel, drawn as there (a `text` disc with a `moduleFill` icon, while on a disc in the channel
/// colour with the contrast colour: `inks`), and the `MIDI Channel` menu, `All` and 1…16, level with the slider. Where
/// MIDI input names no devices, the `MIDI Channel` menu takes the `Device` menu's place. Edits `file`. Whether
/// anything changed, and whether the device menu opened (the app lists the ports again).
fn midi_rows(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    row: &dyn Fn((f32, f32)) -> Rect,
    (ink, contrast): (Color32, Color32),
    devices: &[String],
    file: &mut ChannelFileState,
) -> (bool, bool) {
    let (m, colors) = (cx.m, &cx.theme.colors);
    let caption = row(CAPTION);
    let (font, text) = (m.font_id(FontSize::Pt8), colors.text.to_color32());
    (ui.painter()).text(
        caption.left_center(),
        Align2::LEFT_CENTER,
        "MIDI Input",
        font,
        text,
    );
    let mut changed = false;
    let mut buttons = row(SLIDER);
    let toggles = [
        (IconId::AudioRecord, "monitor", &mut file.input_monitoring),
        (IconId::Record, "arm", &mut file.record_armed),
    ];
    for (icon, name, on) in toggles {
        let (rect, rest) = buttons.split_left_right_at_x(buttons.left() + buttons.height());
        buttons = rest.with_min_x((rest.left() + m.u(BUTTON_GAP)).min(rest.right()));
        let b = Button {
            icon: Some(icon),
            shape: ICON_DISC,
            fill_on: ink,
            text_on: contrast,
            fill_off: text,
            text_off: Some(colors.module_fill.to_color32()),
            ..Button::new(id.with(name), rect, "", true, colors)
        };
        if button(ui, cx, &b, *on).clicked() {
            *on = !*on;
            changed = true;
        }
    }
    let field = row(FIELD);
    let side = Rect::from_center_size(buttons.center(), vec2(buttons.width(), field.height()));
    let (device, channel) = if MIDI_DEVICES {
        (Some(field), side)
    } else {
        (None, field)
    };
    let (menus, opened) = midi_menus(ui, cx, id, ink, (device, channel), devices, file);
    (changed | menus, opened)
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
            gear: crate::ui::sheet::styled(cx),
            boxed: crate::ui::sheet::styled(cx),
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
        gear: crate::ui::sheet::styled(cx),
        boxed: crate::ui::sheet::styled(cx),
        ..Control::new(
            id.with("midi channel"),
            channel,
            if crate::ui::sheet::styled(cx) {
                "Channel"
            } else {
                "MIDI Channel"
            },
            ink,
            0.0,
        )
    };
    if menu_button(ui, cx, &c, &MIDI_CHANNELS, &mut value).changed() {
        let i = menu_index(value, n);
        input.channel = (i > 0).then(|| (i - 1) as u8);
        changed = true;
    }
    (changed, opened)
}
