//! A song section's dialog (#80, a Honeydew addition), in the `Channel Settings` dialog's style
//! ([`super::channel_settings`]): the `Section Settings` title and the close X over the `Section Name` field, the
//! `Section Color` caption with `Color` in the picked colour, the channel colour slider (the hue) and `Delete`. The
//! playlist ruler's `Section…` and a tap on a section's name there open it.

use eframe::egui::{self, Align2, Id, Rect, Sense};

use super::{AppCtx, Nav, Overlay};
use crate::song::Song;
use crate::theme::channel_color;

/// Opens section `section`'s dialog, its field holding the section's name.
pub fn open(song: &Song, section: usize) -> Nav {
    let name = (song.sections.get(section)).map_or_else(String::new, |s| s.name.clone());
    Nav::Open(Overlay::SectionSettings { section, name })
}

/// Shows section `section`'s dialog, modal, `name` holding its field's text. As the channel's: the name applies on
/// Enter or a click outside (or the X), which close it, a blank one ignored, and Escape closes it without the name; the
/// colour applies as the slider moves. `Delete` removes the section and closes it. Each is an undo step with no
/// rebuild (the audio never reads sections), a drag's at its release. A gone section closes it.
pub fn show(ui: &mut egui::Ui, app: &mut AppCtx, section: usize, name: &mut String) -> Option<Nav> {
    if app.song.sections.get(section).is_none() {
        return Some(Nav::Close);
    }
    plate(ui.ctx(), app, section, name)
}

/// [`show`] in the app's look, as the track's ([`super::channel_settings`]): a plate from behind the transport.
fn plate(ctx: &egui::Context, app: &mut AppCtx, section: usize, name: &mut String) -> Option<Nav> {
    use crate::ui::{sheet, widgets::gear};
    /// The name's window, the colours, the key that deletes, and the room between them, in U.
    const PARTS: [f32; 3] = [1.4, 2.9, 1.4];
    const ROOM: f32 = 0.35;
    let cx = &app.cx;
    let m = cx.m;
    let id = Id::new("section_settings");
    crate::ui::modal_shown(ctx);
    let s = &mut app.song.sections[section];
    let head = sheet::Head {
        title: "PART",
        color: Some(channel_color(s.hue, cx.theme).to_color32()),
        ..Default::default()
    };
    let body = m.u(PARTS.iter().sum::<f32>() + 2.0 * ROOM);
    let bottom = app.regions.transport.top();
    let escape = crate::ui::close_pressed(ctx);
    let (mut edited, mut delete) = (false, false);
    let shut = sheet::plate(ctx, id, cx, (head, bottom), body, |ui, room| {
        let mut top = room.top();
        let [field, colors, last] = PARTS.map(|h| {
            let r = Rect::from_x_y_ranges(room.x_range(), top..=top + m.u(h));
            top = r.bottom() + m.u(ROOM);
            r
        });
        let done = super::channel_settings::name_field(ui, cx, id, field, "Part name", name);
        let now = Some(crate::theme::Tint::of_hue(s.hue));
        if let Some(t) = gear::swatches(ui, cx, id, colors, now) {
            s.hue = t.hue();
            edited = true;
        }
        let red = sheet::DANGER;
        gear::glass(ui.painter(), cx, last, m.u(0.24));
        let key = crate::ui::focus::interact(ui, last, id.with("delete"), Sense::click());
        crate::haptics::pressed(ui.ctx(), &key, crate::haptics::Kind::Button);
        gear::key_face(ui, cx, &key, last, (false, red));
        gear::label(
            ui.painter(),
            cx,
            last,
            Align2::CENTER_CENTER,
            "DELETE",
            10,
            red,
        );
        delete = key.clicked();
        done || delete
    });
    // Asked twice, the back key says yes only once.
    let closed = shut || escape;
    let renamed = name.trim();
    if closed && !escape && !renamed.is_empty() && renamed != s.name {
        s.name = renamed.to_owned();
        edited = true;
    }
    if delete {
        app.song.sections.remove(section);
        edited = true;
    }
    if edited {
        app.param_edited();
    }
    if closed {
        ctx.memory_mut(|mem| mem.surrender_focus(id.with("name")));
    }
    closed.then_some(Nav::Close)
}
