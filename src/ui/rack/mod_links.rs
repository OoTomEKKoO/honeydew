//! The unified modulation system's links as the rack shows them (`ModLink`, saved in `HDMx`): the popup that lists a
//! source's targets with one bipolar amount each, and the rings the target knobs draw in the source's colour.
//!
//! The data edits here ([`add`], [`remove`], [`set_amount`]) are plain functions on the channel's `links`, so that any
//! source module (the Modulator now, the MSEG tabs next) uses the same popup and the same menus. The popup is drawn in
//! the app's dialog look, as the GM Synth's modulation inspector is (`panels::modulation::inspector`), and reports what
//! it did in an [`Outcome`]; the rack turns that into song edits (a drag of an amount is an ongoing edit, its end a
//! final one: one undo step).

use std::collections::HashMap;

use eframe::egui::{Align2, Area, Id, Order, Rect, ScrollArea, Sense, Ui, UiBuilder, pos2, vec2};

use crate::metrics::FontSize;
use crate::song::{AutomationTarget, Channel, ModLink, Song};
use crate::theme::Accent;
use crate::ui::widgets::{self, Control, Modulation, ParamMenu};
use crate::ui::{UiCtx, close_pressed, dialog};

/// The amount a new link starts at (+50 %), so that it shows at once.
pub const NEW_AMOUNT: f32 = 0.5;

/// How many link rows the popup shows before it scrolls.
const VISIBLE_ROWS: f32 = 4.0;
/// The popup's width in U, and the height of a row, of the title and of the button row.
const WIDTH: f32 = 18.0;
const ROW: f32 = 1.9;
const TITLE_H: f32 = 2.0;
const BUTTONS_H: f32 = 2.2;

/// The colour a source's output is drawn in, on its popup rows and on the rings of its targets. Output 0 is the
/// Modulator's; the MSEG tabs 1 to 3 will take the first three, so that a tab keeps its colour in its header, its curve
/// and its links.
pub fn accent(output: u8) -> Accent {
    match output {
        0 => Accent::Lfo,
        1 => Accent::Envelope,
        2 => Accent::Mod,
        _ => Accent::Filter,
    }
}

/// The name of each of channel `channel`'s links' targets, in the order of its `links`: `<channel> · <param>`, empty
/// where the target is gone (such a link does nothing, [`crate::audio_engine`]).
pub fn names(song: &Song, channel: usize) -> Vec<String> {
    let Some(ch) = song.channels.get(channel) else {
        return Vec::new();
    };
    (ch.file.links.iter())
        .map(|l| {
            let name = song.channels.iter().position(|c| c.id == l.channel);
            name.and_then(|i| {
                let label = song.automation_label(i, l.target)?;
                Some(format!("{} \u{b7} {label}", song.channels[i].name))
            })
            .unwrap_or_default()
        })
        .collect()
}

/// A ring on a target knob: how far a link can push the module param `param` of instance `instance_id`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ring {
    pub instance_id: i32,
    pub param: usize,
    /// The link's amount, or the sum of those on this param, −1…1 of the knob's travel.
    pub amount: f32,
    pub accent: Accent,
}

/// The rings of every link of the song that targets a module param on the channel with id `channel_id`; several links
/// on one param make one ring, of their summed amount and the first one's colour. Channel params (instance 0) have no
/// card to draw it on.
pub fn rings(song: &Song, channel_id: i32) -> Vec<Ring> {
    let mut rings: Vec<Ring> = Vec::new();
    let links = song.channels.iter().flat_map(|c| c.file.links.iter());
    for l in links.filter(|l| l.channel == channel_id && l.target.instance_id != 0) {
        let (instance_id, param) = (l.target.instance_id, l.target.param.max(0) as usize);
        match rings
            .iter_mut()
            .find(|r| (r.instance_id, r.param) == (instance_id, param))
        {
            Some(r) => r.amount = (r.amount + l.amount).clamp(-1.0, 1.0),
            None => rings.push(Ring {
                instance_id,
                param,
                amount: l.amount,
                accent: accent(l.output),
            }),
        }
    }
    rings
}

/// The rings that belong on the card of module `instance_id`, by param, as its knobs draw them.
pub fn card_rings(
    rings: &[Ring],
    instance_id: i32,
    colors: &crate::theme::ThemeColors,
) -> HashMap<usize, Modulation> {
    (rings.iter())
        .filter(|r| r.instance_id == instance_id)
        .map(|r| {
            let ring = Modulation {
                amount: r.amount,
                color: r.accent.color(colors),
                now: None,
            };
            (r.param, ring)
        })
        .collect()
}

/// A link from `source`'s output `output` to `target` on channel `channel` at [`NEW_AMOUNT`]; whether it was added (the
/// same link twice is one).
pub fn add(
    links: &mut Vec<ModLink>,
    source: i32,
    output: u8,
    channel: i32,
    target: AutomationTarget,
) -> bool {
    let same = |l: &ModLink| {
        (l.source, l.output, l.channel, l.target) == (source, output, channel, target)
    };
    if links.iter().any(same) {
        return false;
    }
    links.push(ModLink {
        source,
        output,
        channel,
        target,
        amount: NEW_AMOUNT,
    });
    true
}

/// Link `index` removed; whether there was one.
pub fn remove(links: &mut Vec<ModLink>, index: usize) -> bool {
    (index < links.len()).then(|| links.remove(index)).is_some()
}

/// Link `index`'s amount set, held to −1…1; whether it changed.
pub fn set_amount(links: &mut [ModLink], index: usize, amount: f32) -> bool {
    let amount = amount.clamp(-1.0, 1.0);
    match links.get_mut(index) {
        Some(l) if l.amount != amount => {
            l.amount = amount;
            true
        }
        _ => false,
    }
}

/// The amount's text, `+37 %`.
fn percent(amount: f32) -> String {
    format!("{:+.0} %", (100.0 * amount).round())
}

/// What the popup did in a frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Outcome {
    /// The song's links changed: `Some(false)` mid-drag (an ongoing edit), `Some(true)` for a completed one.
    pub edited: Option<bool>,
    /// `+ Target` was pressed: open the target menu.
    pub add_target: bool,
    /// `+ Recent` was pressed: link the recent control.
    pub add_recent: bool,
    /// `Done`, a tap outside or Escape.
    pub close: bool,
}

/// The popup for the links of source module `source` on `channel`, with its `title`. `names` are the targets' names
/// for all the channel's links ([`names`]); `recent` says whether a control was touched lately (`+ Recent` shows only
/// then). Edits the amounts and deletes rows in `channel.file.links` itself.
pub fn popup(
    ui: &Ui,
    cx: &UiCtx,
    channel: &mut Channel,
    source: i32,
    title: &str,
    names: &[String],
    recent: bool,
) -> Outcome {
    let ctx = ui.ctx().clone();
    let (m, c) = (cx.m, &cx.theme.colors);
    let ink = c.text.to_color32();
    let screen = ctx.content_rect();
    let mine: Vec<usize> = (channel.file.links.iter().enumerate())
        .filter(|(_, l)| l.source == source)
        .map(|(i, _)| i)
        .collect();
    let rows = (mine.len() as f32).clamp(1.0, VISIBLE_ROWS);
    let height = TITLE_H + rows * ROW + BUTTONS_H + 0.5;
    let size = vec2(m.u(WIDTH).min(screen.width() - m.u(1.0)), m.u(height));
    let min = screen.center() - size / 2.0;
    let rect = Rect::from_min_size(pos2(m.round_px(min.x), m.round_px(min.y)), size);
    let id = Id::new(("links popup", channel.id, source));
    let backdrop = dialog::dialog_box(&ctx, id, (c, m), screen, rect);
    let mut out = Outcome {
        close: backdrop.clicked() || backdrop.secondary_clicked() || close_pressed(&ctx),
        ..Outcome::default()
    };
    let pad = m.u(1.0);
    let mut deleted = None;
    Area::new(id)
        .order(Order::Foreground)
        .fixed_pos(rect.min)
        .constrain(false)
        .fade_in(false)
        .show(&ctx, |ui| {
            ui.allocate_exact_size(rect.size(), Sense::hover());
            let head = Rect::from_x_y_ranges(
                rect.left() + pad..=rect.right() - pad,
                rect.top() + m.u(0.3)..=rect.top() + m.u(TITLE_H - 0.3),
            );
            widgets::shrink(
                ui.painter(),
                m,
                head,
                Align2::CENTER_CENTER,
                title,
                FontSize::Pt18.points() as u8,
                ink,
            );
            let list = Rect::from_x_y_ranges(
                rect.left() + pad..=rect.right() - pad,
                rect.top() + m.u(TITLE_H)..=rect.top() + m.u(TITLE_H + rows * ROW),
            );
            if mine.is_empty() {
                ui.painter().text(
                    list.center(),
                    Align2::CENTER_CENTER,
                    "No targets yet.",
                    m.font_id(FontSize::Pt12),
                    ink.gamma_multiply(0.7),
                );
            }
            let mut list_ui = ui.new_child(UiBuilder::new().max_rect(list));
            ScrollArea::vertical()
                .id_salt(id.with("scroll"))
                .auto_shrink([false, false])
                .show(&mut list_ui, |ui| {
                    for &i in &mine {
                        let (row, _) =
                            ui.allocate_exact_size(vec2(list.width(), m.u(ROW)), Sense::hover());
                        let link = channel.file.links[i];
                        let accent = accent(link.output).color(c);
                        let name = names.get(i).filter(|n| !n.is_empty());
                        // The colour mark, then the target's name (dimmed while the target is gone).
                        let dot = Rect::from_center_size(
                            pos2(row.left() + m.u(0.3), row.center().y),
                            vec2(m.u(0.5), m.u(0.5)),
                        );
                        ui.painter().rect_filled(dot, 0.0, accent);
                        let label = name.map_or("(target gone)", |n| n.as_str());
                        let label_rect = Rect::from_x_y_ranges(
                            row.left() + m.u(0.8)..=row.left() + m.u(6.4),
                            row.y_range(),
                        );
                        widgets::shrink(
                            ui.painter(),
                            m,
                            label_rect,
                            Align2::LEFT_CENTER,
                            label,
                            10,
                            if name.is_some() {
                                ink
                            } else {
                                ink.gamma_multiply(0.5)
                            },
                        );
                        // The bipolar amount: a slider centred on 0, its text beside it.
                        let slider = Rect::from_x_y_ranges(
                            row.left() + m.u(6.6)..=row.left() + m.u(12.2),
                            row.y_range(),
                        )
                        .shrink2(vec2(0.0, m.u(0.2)));
                        let mut v = 0.5 * (link.amount + 1.0);
                        let control = Control {
                            menu: ParamMenu::Off,
                            ..Control::new(id.with(("amount", i)), slider, "", accent, 0.5)
                        };
                        let r = widgets::fine_tune_slider(ui, cx, &control, &mut v, |v| {
                            percent(2.0 * v - 1.0)
                        });
                        if r.changed() && set_amount(&mut channel.file.links, i, 2.0 * v - 1.0) {
                            out.edited = out.edited.max(Some(!r.dragged()));
                        }
                        if r.drag_stopped() {
                            out.edited = Some(true);
                        }
                        let text = Rect::from_x_y_ranges(
                            row.left() + m.u(12.3)..=row.left() + m.u(14.8),
                            row.y_range(),
                        );
                        ui.painter().text(
                            text.center(),
                            Align2::CENTER_CENTER,
                            percent(channel.file.links[i].amount),
                            m.font_id(FontSize::Pt12),
                            ink,
                        );
                        let x = Rect::from_x_y_ranges(
                            row.right() - m.u(1.9)..=row.right(),
                            row.y_range(),
                        )
                        .shrink2(vec2(0.0, m.u(0.2)));
                        let b = dialog::button(id.with(("delete", i)), x, "\u{d7}", c, m);
                        if widgets::button(ui, cx, &b, false).clicked() {
                            deleted = Some(i);
                        }
                    }
                });
            // `+ Target`, `+ Recent` (while there is a recent control) and `Done`, side by side.
            let labels: Vec<&str> = [Some("+ Target"), recent.then_some("+ Recent"), Some("Done")]
                .into_iter()
                .flatten()
                .collect();
            let bar = Rect::from_x_y_ranges(
                rect.left() + pad..=rect.right() - pad,
                rect.bottom() - m.u(BUTTONS_H)..=rect.bottom() - m.u(0.5),
            );
            let gap = m.u(0.3);
            let w = (bar.width() - gap * (labels.len() - 1) as f32) / labels.len() as f32;
            for (k, label) in labels.iter().enumerate() {
                let x = bar.left() + k as f32 * (w + gap);
                let at =
                    Rect::from_x_y_ranges(x..=x + w, bar.y_range()).shrink2(vec2(0.0, m.u(0.3)));
                let b = dialog::button(id.with(("button", *label)), at, label, c, m);
                if widgets::button(ui, cx, &b, false).clicked() {
                    match *label {
                        "+ Target" => out.add_target = true,
                        "+ Recent" => out.add_recent = true,
                        _ => out.close = true,
                    }
                }
            }
        });
    if let Some(i) = deleted
        && remove(&mut channel.file.links, i)
    {
        out.edited = Some(true);
    }
    ctx.request_repaint();
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::song::{ChannelKind, SynthKind};

    const CUTOFF: AutomationTarget = AutomationTarget {
        instance_id: 3,
        param: 1,
    };

    #[test]
    fn links_are_added_once_changed_within_bounds_and_removed() {
        let mut links = Vec::new();
        assert!(add(&mut links, 5, 0, 1, CUTOFF));
        assert!(!add(&mut links, 5, 0, 1, CUTOFF), "the same link is one");
        assert!(
            add(&mut links, 5, 1, 1, CUTOFF),
            "another output is another link"
        );
        assert_eq!(links[0].amount, NEW_AMOUNT);
        assert!(set_amount(&mut links, 0, -3.0));
        assert_eq!(links[0].amount, -1.0, "held to -100 %");
        assert!(!set_amount(&mut links, 0, -1.0), "no change, no edit");
        assert!(!set_amount(&mut links, 9, 0.5) && !remove(&mut links, 9));
        assert!(remove(&mut links, 0));
        assert_eq!(links.len(), 1);
    }

    #[test]
    fn target_names_and_rings_follow_the_links() {
        let mut song = Song::default();
        song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
        let id = song.channels[1].id;
        let filter = song.channels[1].rack.add(9);
        let target = AutomationTarget {
            instance_id: filter,
            param: 1,
        };
        for amount in [0.5, 0.25] {
            add(&mut song.channels[1].file.links, 7, 0, id, target);
            let last = song.channels[1].file.links.len() - 1;
            set_amount(&mut song.channels[1].file.links, last, amount);
        }
        // The same link twice is one, so one ring of its amount; a second source's adds up.
        assert_eq!(song.channels[1].file.links.len(), 1);
        add(&mut song.channels[1].file.links, 8, 1, id, target);
        let rings = rings(&song, id);
        assert_eq!(rings.len(), 1);
        assert_eq!(rings[0].amount, 0.25 + NEW_AMOUNT);
        assert_eq!(rings[0].accent, accent(0), "the first link's colour");
        assert!(super::rings(&song, id + 100).is_empty());
        let names = names(&song, 1);
        assert_eq!(names.len(), 2);
        assert!(names.iter().all(|n| n.starts_with(&song.channels[1].name)));
        // A link whose target is gone has no name and no ring on a card.
        song.channels[1].file.links[0].target.instance_id = 99;
        assert_eq!(super::names(&song, 1)[0], "");
        let colors = crate::theme::theme_by_id(0).colors;
        let card = card_rings(&super::rings(&song, id), filter, &colors);
        assert_eq!(card.get(&1).map(|r| r.amount), Some(NEW_AMOUNT));
    }
}
