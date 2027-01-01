//! The app's fixed housing (`DESIGN.md`): the head plate over every view and the transport plate under it.
//!
//! - The **head plate**: Snap with the grid's size and `+ TRACK` in the left trough, the tempo and the song's name in the
//!   middle one, `AUTO`, `MAP`, `KEYS` and the menu in the right one. It stands at the same place in every view.
//! - The **transport plate**: the views, the transport and the history, each group in its trough. It stays at
//!   the bottom of the screen; only what is played (the keys, the pads) opens under it and pushes it up. Nothing folds out of
//!   it: what the old second row held has a place of its own (`BACK` / `NEXT` at the navigator's ends and in the rack's
//!   head, `CONTROL` on a hold of `AUTO`, `SOLO` in the editor's tab row, `HIDE` in `KEYS`).

use super::*;
use crate::theme::{LOOP_COLOR, RECORD_MATTE, Rgba};
use crate::ui::housing;
use widgets::gear;

/// The head plate's height, in U, and the transport plate's: the bar and the foot under it at the screen's bottom.
const HEAD_U: f32 = 1.54;
pub(crate) const BAR_U: f32 = 2.3;
/// How much more metal stands over the bar's troughs than under them: the edge of a plate that carries what is on it
/// (owner, 29.12.: it was too thin).
const EDGE_U: f32 = 0.16;
const FOOT_U: f32 = 0.3;
/// The keys' height as they first open.
pub(crate) const KEYS_U: f32 = 6.8;
/// The rows over the playlist in U: the song's parts, the loop and the time marks. An editor has the last two.
pub(crate) const PARTS_U: f32 = 0.66;
pub(crate) const LOOP_U: f32 = 0.74;
pub(crate) const MARKS_U: f32 = 0.88;
/// The bar button's glyph that is drawn as the EDITOR key's sign.
pub(super) const EDITOR_SIGN: &str = "editor";
/// A trough's distance from the plate's edges and from the next one, and its corners, in U.
const MARGIN: f32 = 0.13;
const SIDE: f32 = 0.14;
const GAP: f32 = 0.13;
const ROUND: f32 = 0.24;
/// The navigator's own plate over the transport, in U.
pub(crate) const MAP_U: f32 = 2.0;

/// The head plate's height in points on the screen: a little more under rounded corners.
fn head_h(m: &Metrics) -> f32 {
    let extra = match crate::corners::side_inset(true, 0.0, 0.0, m) > 0.0 {
        true => 0.16,
        false => 0.0,
    };
    m.floor_px(m.u(HEAD_U + extra))
}

/// The head plate's rect over `screen`.
pub(crate) fn head_rect(screen: Rect, m: &Metrics) -> Rect {
    screen.with_max_y(screen.top() + head_h(m))
}

/// The room between the head plate and the transport on `screen`, with no keys open.
pub(crate) fn free_h(screen: Rect, m: &Metrics) -> f32 {
    // The bar in whole pixels, as the panel lays it.
    let bar = crate::ui::panel_resize::collapsed(BAR_U, m);
    screen.height() - head_h(m) - bar - m.u(foot_u(m))
}

fn free_id() -> Id {
    Id::new("room between head and transport")
}

/// The room between the head plate and the transport plate as they stand now, where a sheet of the housing goes; `None`
/// before they were drawn.
pub(crate) fn free(ctx: &egui::Context) -> Option<Rect> {
    ctx.data(|d| d.get_temp::<Rect>(free_id()))
        .filter(|r| ctx.content_rect().contains_rect(*r) && r.is_positive())
}

/// How much plate stands under the bar while no keys are open, in U: enough that a rounded screen corner cuts no trough.
pub(crate) fn foot_u(m: &Metrics) -> f32 {
    let radius = crate::corners::side_inset(false, 0.0, 0.0, m) / m.u(1.0);
    FOOT_U.max((radius - ROUND) * 0.2)
}

/// The keys of the head plate.
#[derive(Clone, Copy, Debug, PartialEq)]
struct HeadSlots {
    left: Rect,
    right: Rect,
    snap: Rect,
    add: Rect,
    middle: Rect,
    bpm: Rect,
    name: Rect,
    auto: Rect,
    map: Rect,
    keys: Rect,
    menu: Rect,
}

fn head_slots(head: Rect, m: &Metrics) -> HeadSlots {
    let (gap, round) = (m.u(MARGIN), m.u(ROUND));
    let row = head
        .with_min_y(head.bottom() - m.u(HEAD_U))
        .shrink2(vec2(0.0, gap));
    let side = crate::corners::side_inset(true, row.top() - head.top(), round, m);
    let row = row.shrink2(vec2(m.u(SIDE).max(side), 0.0));
    // The keys are as wide on a wide screen as on a phone, and share a narrow one.
    let unit = (row.width() / 19.6).min(m.u(1.0));
    let left = row.with_max_x(row.left() + 5.6 * unit);
    let right = row.with_min_x(row.right() - 8.6 * unit);
    let [snap, add] = seat_slots(left, [1.0, 1.2], m);
    let [auto, map, keys, menu] = seat_slots(right, [1.0, 1.0, 1.0, 0.95], m);
    let middle = Rect::from_x_y_ranges(
        left.right() + gap..=(right.left() - gap).max(left.right() + gap),
        row.y_range(),
    );
    // The tempo keeps its width; the name has the rest.
    let split = middle.left() + (1.95 * unit).min(middle.width() * 0.5);
    let bpm = middle.with_max_x(split);
    let name = middle
        .with_min_x(split)
        .shrink2(vec2(m.u(0.12).min(middle.width() * 0.05), 0.0));
    HeadSlots {
        left,
        right,
        snap,
        add,
        middle,
        bpm,
        name,
        auto,
        map,
        keys,
        menu,
    }
}

/// The keys of the transport plate, and its three troughs.
#[derive(Clone, Copy, Debug, PartialEq)]
struct BarSlots {
    seats: [Rect; 3],
    views: [Rect; 5],
    rewind: Rect,
    play: Rect,
    rec: Rect,
    undo: Rect,
    redo: Rect,
}

/// The slots in the bar at the top of `plate`; `under`: how much lies between it and the screen's bottom, whose round
/// corners it keeps clear of. The keys push it out of their reach step by step, so that its width never jumps.
fn bar_slots(plate: Rect, under: f32, m: &Metrics) -> BarSlots {
    let round = m.u(ROUND);
    let row = plate
        .with_max_y(plate.top() + m.u(BAR_U))
        .with_min_y(plate.top() + m.u(EDGE_U))
        .shrink2(vec2(0.0, m.u(MARGIN)));
    let side = crate::corners::side_inset(false, m.u(MARGIN) + under.max(0.0), round, m);
    let row = row.shrink2(vec2(m.u(SIDE).max(side), 0.0));
    // On a wide screen the groups keep a phone's size and spread out: the views left, the transport in the middle.
    let gap = m.u(GAP);
    let unit = ((row.width() - 2.0 * gap) / 11.0).min(m.u(2.6));
    let views = row.with_max_x(row.left() + 4.95 * unit);
    let tail = row.with_min_x(row.right() - 1.95 * unit);
    let room = Rect::from_x_y_ranges(views.right() + gap..=tail.left() - gap, row.y_range());
    let w = (4.1 * unit).min(room.width());
    let middle = row
        .center()
        .x
        .clamp(room.left() + w / 2.0, room.right() - w / 2.0);
    let run = Rect::from_center_size(pos2(middle, row.center().y), vec2(w, row.height()));
    let [rewind, play, rec] = seat_slots(run, [1.0, 2.15, 1.0], m);
    let [undo, redo] = seat_slots(tail, [1.0; 2], m);
    BarSlots {
        seats: [views, run, tail],
        views: seat_slots(views, [1.0; 5], m),
        rewind,
        play,
        rec,
        undo,
        redo,
    }
}

/// A key of text in a trough: at rest the text alone, on or pressed a raised key, on lit from behind.
fn text_key(
    ui: &egui::Ui,
    cx: &UiCtx,
    response: &egui::Response,
    slot: Rect,
    text: &str,
    (on, light): (bool, Color32),
) {
    gear::key_face(ui, cx, response, slot, (on, light));
    let room = slot.shrink2(vec2(cx.m.u(0.08), 0.0));
    let ink = gear::key_ink(cx, on.then_some(light), 0.72);
    gear::label(ui.painter(), cx, room, Align2::CENTER_CENTER, text, 8, ink);
}

impl MainScreen {
    /// The head plate over every view ([`Regions::head`]).
    pub(crate) fn head_plate(
        &mut self,
        ui: &mut egui::Ui,
        app: &mut AppCtx,
        input: ScreenInput,
        actions: &mut ScreenActions,
    ) {
        let cx = UiCtx {
            theme: app.cx.theme.bars(),
            m: app.cx.m,
        };
        let (m, head) = (cx.m, app.regions.head);
        if head.height() <= 0.0 {
            return;
        }
        let slots = head_slots(head, m);
        // The plate takes the touches between its keys, so that none reaches what lies under it.
        ui.interact(head, Id::new("head_plate"), Sense::click_and_drag());
        gear::metal(ui.painter(), &cx, head, (0.09, 0.0));
        gear::sheen(ui.painter(), head.x_range(), head.top(), m.t() * 0.5, 70);
        gear::joint(ui.painter(), &cx, head.x_range(), head.bottom() - m.t());
        for seat in [slots.left, slots.middle, slots.right] {
            gear::glass(ui.painter(), &cx, seat, m.u(ROUND));
        }
        let light = (input.tracks.iter().find(|t| t.channel == input.selected))
            .map_or(cx.theme.colors.text, |t| channel_color(t.hue, cx.theme))
            .to_color32();

        self.snap.size = app.settings.grid_size;
        self.snap_key(ui, &cx, slots.snap, light);
        app.settings.grid_size = self.snap.size;

        let add = focus::interact(ui, slots.add, Id::new("add_channel_button"), Sense::click());
        crate::ui::tooltip::tip(ui, slots.add, "Add track", None);
        text_key(ui, &cx, &add, slots.add, "+ TRACK", (false, light));
        crate::haptics::pressed(ui.ctx(), &add, crate::haptics::Kind::Button);
        if add.clicked() {
            self.add_channel_open = true;
        }

        let bpm = focus::interact(ui, slots.bpm, Id::new(("transport", "BPM")), Sense::click());
        crate::haptics::pressed(ui.ctx(), &bpm, crate::haptics::Kind::Button);
        crate::ui::tooltip::tip(ui, slots.bpm, "Tempo", Some("showTempo"));
        gear::key_face(ui, &cx, &bpm, slots.bpm, (false, light));
        if bpm.clicked() {
            actions.nav = Some(Nav::Toggle(Overlay::TempoEditor));
        }
        let seam = slots.bpm.bottom() - m.u(0.42);
        let (tempo, unit) = slots.bpm.split_top_bottom_at_y(seam);
        let text = transport_bpm_text(input.bpm);
        let at = Align2::CENTER_CENTER;
        let tempo = tempo.with_min_y(tempo.top() + m.u(0.1));
        gear::label(
            ui.painter(),
            &cx,
            tempo,
            at,
            &text,
            10,
            gear::ink(&cx, 0.95),
        );
        let unit = unit.with_max_y(unit.bottom() - m.u(0.1));
        gear::label(ui.painter(), &cx, unit, at, "BPM", 5, gear::ink(&cx, 0.5));
        let line = Rangef::new(
            slots.middle.top() + m.u(0.25),
            slots.middle.bottom() - m.u(0.25),
        );
        let edge = egui::Stroke::new(m.t() * 0.4, Color32::from_white_alpha(24));
        ui.painter().vline(slots.bpm.right(), line, edge);
        self.plate_name(ui, &cx, slots.name, app, input, actions);

        // A tap flips the automation view; a hold opens how it is recorded, and the menu of the control touched last.
        let auto = Id::new(("transport", "automation_view"));
        match self.hold_key(ui, &cx, auto, slots.auto, "AUTO", (self.a_view, light)) {
            Some(true) => self.auto_plate = true,
            Some(false) => actions.toggle_automation_view = true,
            None => {}
        }
        if self.auto_plate && self.auto_plate(ui.ctx(), &cx) {
            actions.nav = Some(Nav::Toggle(Overlay::CtrlMenu));
        }
        crate::ui::tooltip::tip(ui, slots.auto, "Automation (hold: how it records)", None);
        let map = Id::new(("transport", "navigator"));
        let map = focus::interact(ui, slots.map, map, Sense::click());
        crate::haptics::pressed(ui.ctx(), &map, crate::haptics::Kind::Button);
        crate::ui::tooltip::tip(ui, slots.map, "Navigator bar", None);
        let on = input.settings.navigator_bar;
        text_key(ui, &cx, &map, slots.map, "MAP", (on, light));
        if map.clicked() {
            actions.toggle_navigator = true;
        }
        // A tap shows and hides what is played, a hold opens its settings.
        let open = app.regions.keyboard.height() > 0.0 || app.regions.strip.height() > 0.0;
        let keys = Id::new(("transport", "keyboard_settings"));
        match self.hold_key(ui, &cx, keys, slots.keys, "KEYS", (open, light)) {
            Some(true) => actions.nav = Some(Nav::Toggle(Overlay::KeyboardSettings)),
            Some(false) => {
                let s = input.settings;
                let screen_h = app.regions.screen.height() - head.height() - m.u(self.drawer_u());
                let c = self.collapsed(m);
                let (preferred, recent) = (m.u(s.preferred_kbd_size), m.u(s.recent_kbd_size));
                let h = panel_resize::toggled(preferred, recent, c, screen_h, m);
                actions.panel_sizes = Some(Sizes::settled(h, c));
            }
            None => {}
        }
        crate::ui::tooltip::tip(
            ui,
            slots.keys,
            "Keyboard (hold: settings)",
            Some("toggleKeyboardPanel"),
        );

        let menu = focus::interact(ui, slots.menu, Id::new("app_logo"), Sense::click());
        crate::haptics::pressed(ui.ctx(), &menu, crate::haptics::Kind::Button);
        crate::ui::tooltip::tip(ui, slots.menu, "Main menu", None);
        gear::key_face(ui, &cx, &menu, slots.menu, (false, light));
        let ink = gear::ink(&cx, 0.95);
        draw_icon(ui.painter(), slots.menu, IconId::Menu, ink, 0.86, m);
        if menu.clicked() {
            actions.nav = Some(Nav::Toggle(Overlay::MainMenu(MenuTab::Songs)));
        }
    }

    /// A key with two uses: a tap (`Some(false)`) and a hold (`Some(true)`).
    fn hold_key(
        &self,
        ui: &mut egui::Ui,
        cx: &UiCtx,
        id: Id,
        slot: Rect,
        text: &str,
        on: (bool, Color32),
    ) -> Option<bool> {
        let mut response = focus::interact(ui, slot, id, Sense::click_and_drag());
        let press = gesture::press(ui, &mut response, cx.m, Vec2::length);
        text_key(ui, cx, &response, slot, text, on);
        crate::haptics::pressed(ui.ctx(), &response, crate::haptics::Kind::Button);
        if press.long || response.secondary_clicked() {
            crate::haptics::play(ui.ctx(), crate::haptics::Kind::Expand);
            return Some(true);
        }
        if press.tap {
            crate::haptics::strong(ui.ctx());
            return Some(false);
        }
        None
    }

    /// The plate AUTO held opens: how a moved control is recorded, and `CONTROL`, the menu of the control touched last.
    /// Whether that was asked for.
    fn auto_plate(&mut self, ctx: &egui::Context, cx: &UiCtx) -> bool {
        let m = cx.m;
        let head = crate::ui::sheet::Head {
            title: "Automation",
            ..Default::default()
        };
        let id = Id::new("auto_plate");
        let (mut picked, mut control) = (None, false);
        let now = self.rec_mode;
        let close = crate::ui::sheet::show(ctx, id, cx, head, m.u(5.0), |ui, room| {
            let (up, low) = room.split_top_bottom_at_y(room.top() + m.u(3.0));
            let up = up.with_max_y(up.bottom() - m.u(0.15));
            gear::glass(ui.painter(), cx, up, m.u(0.24));
            for (k, slot) in gear::key_rects(up, &[1.0; 3]).into_iter().enumerate() {
                let mode = RecMode::ALL[k];
                let touch = focus::interact(ui, slot, id.with(mode.name()), Sense::click());
                crate::haptics::pressed(ui.ctx(), &touch, crate::haptics::Kind::Detent);
                let lit = (mode == now).then_some(gear::light(cx));
                let cap = slot.shrink(m.u(0.05));
                gear::key_cap(
                    ui.painter(),
                    cx,
                    cap,
                    lit,
                    touch.is_pointer_button_down_on(),
                );
                let room = cap.shrink2(vec2(m.u(0.15), m.u(0.45)));
                let (name, hint) = room.split_top_bottom_at_fraction(0.55);
                let mid = Align2::CENTER_CENTER;
                let ink = gear::key_ink(cx, lit, 0.95);
                gear::label(ui.painter(), cx, name, mid, mode.name(), 11, ink);
                let ink = gear::ink(cx, 0.6);
                gear::label(ui.painter(), cx, hint, mid, mode.short(), 7, ink);
                if touch.clicked() {
                    picked = Some(mode);
                }
            }
            let low = low.with_min_y(low.top() + m.u(0.15));
            gear::glass(ui.painter(), cx, low, m.u(0.24));
            let touch = focus::interact(ui, low, id.with("control"), Sense::click());
            crate::haptics::pressed(ui.ctx(), &touch, crate::haptics::Kind::Detent);
            let cap = low.shrink(m.u(0.12));
            gear::key_cap(
                ui.painter(),
                cx,
                cap,
                None,
                touch.is_pointer_button_down_on(),
            );
            let mid = Align2::CENTER_CENTER;
            let ink = gear::key_ink(cx, None, 0.95);
            gear::label(ui.painter(), cx, cap, mid, "LAST CONTROL", 10, ink);
            control = touch.clicked();
            control
        });
        if let Some(mode) = picked {
            self.rec_mode = mode;
        }
        self.auto_plate = !close;
        control
    }

    /// Snap: a tap switches it, a hold picks the grid.
    fn snap_key(&mut self, ui: &mut egui::Ui, cx: &UiCtx, slot: Rect, light: Color32) {
        let text = grid_name(self.snap.size, self.auto_grid.max(1.0));
        let touch = widgets::snap_touch(ui, Id::new("playlist_snap"), slot, cx);
        magnet_key(ui, cx, slot, (&text, self.snap.on, light));
        match touch {
            Some(widgets::SnapTouch::Menu) => self.snap_menu = true,
            Some(widgets::SnapTouch::Toggle) => {
                crate::haptics::fine(ui.ctx());
                self.snap.on = !self.snap.on;
            }
            None => {}
        }
        self.snap_list(ui, slot, cx);
    }

    /// The song's name on the plate, under it the song's scale and the CPU and memory readouts while they are on; a tap
    /// opens the project's page.
    fn plate_name(
        &mut self,
        ui: &mut egui::Ui,
        cx: &UiCtx,
        room: Rect,
        app: &AppCtx,
        input: ScreenInput,
        actions: &mut ScreenActions,
    ) {
        if room.width() < cx.m.u(1.0) {
            return;
        }
        let meta = &app.song.file.meta.display_title;
        let names = [meta.trim(), app.song.title.trim(), "New Song"];
        let title = names.into_iter().find(|n| !n.is_empty()).unwrap_or("");
        let mut small = Vec::new();
        if let Some(scale) = input.scale_name {
            small.push(scale.to_owned());
        }
        if input.settings.hardware_meters {
            self.ram.poll(ui.input(|i| i.time));
            ui.ctx().request_repaint_after(Duration::from_secs(1));
            let load = self.meter.smoothed.clamp(0.0, 1.0) * 100.0;
            let frames = self.frames(ui.ctx());
            small.push(format!("{load:.0} %  {frames} FPS  {}", self.ram.text()));
        }
        let tap = focus::interact(ui, room, Id::new("head_name"), Sense::click());
        if tap.clicked() {
            crate::haptics::fine(ui.ctx());
            self.performance_tap = input.settings.hardware_meters;
            actions.nav = Some(Nav::Open(Overlay::MainMenu(MenuTab::Project)));
        }
        let mid = room.center().y;
        let at = Align2::CENTER_CENTER;
        let ink = gear::ink(cx, 0.62);
        if small.is_empty() {
            gear::label(ui.painter(), cx, room, at, title, 9, ink);
            return;
        }
        let top = room.with_max_y(mid + cx.m.u(0.02));
        gear::label(ui.painter(), cx, top, Align2::CENTER_BOTTOM, title, 8, ink);
        let quiet = gear::ink(cx, 0.4);
        let under = room.with_min_y(mid + cx.m.u(0.08));
        let text = small.join("  ·  ");
        gear::label(ui.painter(), cx, under, Align2::CENTER_TOP, &text, 6, quiet);
    }

    /// The transport plate: the bar and, with no keys under it, its foot.
    pub(super) fn bar(
        &mut self,
        ui: &mut egui::Ui,
        regions: &Regions,
        cx: &UiCtx,
        input: ScreenInput,
        actions: &mut ScreenActions,
    ) {
        let m = cx.m;
        let plate = regions.transport;
        let under = regions.screen.bottom() - plate.top() - m.u(BAR_U);
        let slots = bar_slots(plate, under, m);
        let top = head_rect(regions.screen, m).bottom();
        let free = regions.screen.with_min_y(top).with_max_y(plate.top());
        (ui.ctx()).data_mut(|d| d.insert_temp(free_id(), free));
        // The same metal the housing ends in, a fine joint between them.
        gear::metal(
            ui.painter(),
            cx,
            plate,
            (housing::FOOT, housing::FOOT - 0.07),
        );
        // Its upper edge: the joint to what stands on it, and a lip high enough to be seen as the plate's thickness.
        let lip = plate.with_max_y(plate.top() + m.u(0.18));
        let (up, low) = (gear::shade(cx, 0.3), gear::shade(cx, housing::FOOT));
        gear::slab(ui.painter(), lip, 0.0, up, low);
        gear::joint(ui.painter(), cx, plate.x_range(), plate.top());
        for seat in slots.seats {
            gear::glass(ui.painter(), cx, seat, m.u(ROUND));
        }
        let rack_open = regions.rack_shows();
        let light = (input.tracks.iter().find(|t| t.channel == input.selected))
            .map_or(cx.theme.colors.text, |t| channel_color(t.hue, cx.theme))
            .to_color32();
        let button = |ui: &mut egui::Ui, name: &str, slot, look: BarButton| {
            let look = BarButton { light, ..look };
            let response = bar_button(ui, cx, Id::new(("transport", name)), slot, look);
            if !look.disabled {
                crate::haptics::pressed(ui.ctx(), &response, crate::haptics::Kind::Button);
            }
            response.clicked()
        };
        let mut nav = None;
        // From the mix and the material to the song, its clip and the clip's sound (the owner's order).
        let [mixer, browser, song, editor, rack] = slots.views;
        let samples = crate::ui::modules_browser::deck::sounds(ui.ctx());
        let mixing = input.view == View::Mixer || self.under == Some(View::Mixer);
        // A key is lit as long as its panel is open, in front or behind, and closes it where it lies (owner, 29.12.).
        let under = self.under;
        let editing = !matches!(input.view, View::Mixer | View::Playlist)
            || under.is_some_and(|v| v != View::Mixer);
        let look = BarButton::icon(IconId::MidiClip).caption("SONG");
        if button(
            ui,
            "song",
            song,
            look.lit(!rack_open && !mixing && !samples),
        ) {
            nav = Some(match (rack_open, input.view) {
                (true, View::Playlist) => Nav::Toggle(Overlay::Rack(input.selected)),
                _ => Nav::Show(View::Playlist),
            });
        }
        let look = BarButton::glyph(EDITOR_SIGN).caption("EDITOR");
        if button(ui, "editor", editor, look.lit(editing)) {
            match editing {
                true => nav = Some(Nav::Shut(false)),
                false => actions.editor = true,
            }
        }
        let look = BarButton::icon(IconId::Mixer).caption("MIXER");
        if button(ui, "mixer", mixer, look.lit(mixing)) {
            nav = Some(match mixing {
                true => Nav::Shut(true),
                false => Nav::Show(View::Mixer),
            });
        }
        let look = BarButton::icon(IconId::RackTab).caption("RACK");
        if button(ui, "rack", rack, look.lit(rack_open)) {
            nav = Some(Nav::Toggle(Overlay::Rack(input.selected)));
        }
        // A sound carried onto RACK: its ring fills for a second, then the rack opens for the drop.
        if crate::ui::file_drag::dragging(ui.ctx()) && !rack_open {
            use crate::ui::file_drag::{DWELL_S, dwell, dwell_ring};
            let over = ui.input(|i| i.pointer.interact_pos().is_some_and(|p| rack.contains(p)));
            let progress = dwell(ui.ctx(), Id::new("rack key dwell"), over, DWELL_S);
            let radius = rack.width().min(rack.height()) * 0.5;
            dwell_ring(ui, cx, rack.center(), radius, progress);
            if progress >= 1.0 {
                crate::haptics::strong(ui.ctx());
                nav = Some(Nav::Toggle(Overlay::Rack(input.selected)));
            }
        }
        let look = BarButton::icon(IconId::SampleBrowser).caption("SAMPLES");
        if button(ui, "sample_browser", browser, look.lit(samples)) {
            nav = Some(Nav::Toggle(Overlay::SampleBrowser));
        }

        let look = BarButton::icon(IconId::Rewind).caption("REWIND");
        if button(ui, "REWIND", slots.rewind, look) {
            crate::haptics::strong(ui.ctx());
            actions.rewind = true;
        }
        self.play_key(ui, cx, slots.play, light);
        self.rec_key(ui, cx, slots.rec);

        let (can_undo, can_redo) = input.history;
        for (slot, name, icon, can, step) in [
            (slots.undo, "Undo", IconId::Undo, can_undo, Step::Undo),
            (slots.redo, "Redo", IconId::Redo, can_redo, Step::Redo),
        ] {
            let caption = if step == Step::Undo { "UNDO" } else { "REDO" };
            let look = BarButton::icon(icon).caption(caption).enabled(can);
            if button(ui, name, slot, look) {
                actions.step = Some(step);
            }
        }
        actions.nav = nav.or(actions.nav.take());
        let play = if self.playing { "Stop" } else { "Play" };
        for (slot, tip, action) in [
            (mixer, "Main mixer", Some("showMainMixer")),
            (rack, "Channel rack", Some("showRack")),
            (browser, "Sample browser", None),
            (slots.rewind, "Rewind", Some("rewind")),
            (slots.play, play, Some("play")),
            (slots.rec, "Record", Some("armRecord")),
            (editor, "Clip editor", None),
            (slots.undo, "Undo", Some("undo")),
            (slots.redo, "Redo", Some("redo")),
        ] {
            crate::ui::tooltip::tip(ui, slot, tip, action);
        }
    }

    /// Play: always a raised key, its triangle (its square while playing) green.
    fn play_key(&mut self, ui: &mut egui::Ui, cx: &UiCtx, slot: Rect, light: Color32) {
        let m = cx.m;
        let play = bar_response(ui, Id::new(("transport", "play")), slot, false);
        let feel = match self.playing {
            true => crate::haptics::Kind::Stop,
            false => crate::haptics::Kind::Play,
        };
        crate::haptics::pressed(ui.ctx(), &play, feel);
        if play.clicked() {
            crate::haptics::transport(ui.ctx(), !self.playing);
            self.playing = !self.playing;
        }
        let look = BarButton::default().lit(self.playing).raised();
        paint_bar_button(ui, cx, &play, slot, BarButton { light, ..look });
        let ink = cx.theme.play().to_color32();
        let (at, r) = (slot.center(), m.u(0.36));
        let shape = match self.playing {
            true => {
                let h = r * 0.82;
                vec![
                    at + vec2(-h, -h),
                    at + vec2(h, -h),
                    at + vec2(h, h),
                    at + vec2(-h, h),
                ]
            }
            // Its weight lies on the key's middle, a third of the way in from the upright side.
            false => vec![
                at + vec2(-0.72 * r, -r),
                at + vec2(1.05 * r, 0.0),
                at + vec2(-0.72 * r, r),
            ],
        };
        let edge = egui::Stroke::new(m.t(), ink);
        (ui.painter()).add(egui::Shape::convex_polygon(shape, ink, edge));
    }

    /// REC: a tap arms, a hold opens CAPTURE ([`crate::ui::capture`]).
    fn rec_key(&mut self, ui: &mut egui::Ui, cx: &UiCtx, slot: Rect) {
        let mut rec = bar_response(ui, Id::new(("transport", "REC")), slot, false);
        crate::haptics::pressed(ui.ctx(), &rec, crate::haptics::Kind::Confirm);
        let press = gesture::press(ui, &mut rec, cx.m, Vec2::length);
        if press.long {
            self.capture_asked = true;
            // A click at once: a long press' own effect builds up and is felt after the plate is there.
            crate::haptics::play(ui.ctx(), crate::haptics::Kind::Expand);
        }
        if press.tap {
            crate::haptics::strong(ui.ctx());
            self.armed = !self.armed;
        }
        let look = BarButton::icon(IconId::Record).caption("REC");
        let look = look.ink(Some(RECORD_MATTE)).lit(self.armed);
        let light = RECORD_MATTE.to_color32();
        paint_bar_button(ui, cx, &rec, slot, BarButton { light, ..look });
        let armed = self.armed;
        rec.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, armed, "Arm recording")
        });
    }

    /// The playlist's left end beside its rows of parts, loop and time marks, in the metal of the track heads: where the
    /// song stands (`place`: its bar and its time) in a window, and the loop's key (`looped`).
    pub(super) fn row_names(
        &self,
        ui: &egui::Ui,
        cx: &UiCtx,
        (head, column): (Rect, Rect),
        place: (&str, &str),
        looped: bool,
    ) -> Option<HeadTap> {
        let m = cx.m;
        let painter = ui.painter();
        let corner = head.with_max_x(column.right());
        // One plate with the rows beside it and the head over it, level with the heads under it.
        let tones = (gear::HEAD_TONE, gear::HEAD_TONE);
        gear::metal(painter, cx, corner, tones);
        // It runs on into the rows; beside the marks it ends, else a sliver of it stood out into them (owner, 28.12.).
        let rows = corner.with_max_y(corner.top() + m.u(PARTS_U + LOOP_U));
        let joint = rows
            .with_min_x(corner.right())
            .with_max_x(corner.right() + m.t());
        gear::metal(painter, cx, joint, tones);
        housing::seam(painter, cx, corner.x_range(), corner.bottom());
        let inner = Rect::from_min_max(
            corner.min + vec2(m.u(0.12), m.u(0.08)),
            corner.max - vec2(m.u(0.12), m.u(0.2)),
        );
        let ink = loop_ink();
        // A dark trough with a yellow word; the loop on, its key stands in it, as everywhere.
        let key = |r: Rect, name: &str, on: bool, pts: u8| {
            gear::glass(painter, cx, r, m.u(0.2));
            let cap = r.shrink(m.u(0.06));
            gear::key_cap(painter, cx, cap, on.then_some(ink), false);
            let word = cap.shrink2(vec2(m.u(0.06), 0.0));
            let tone = if on {
                gear::key_ink(cx, Some(ink), 1.0)
            } else {
                ink
            };
            gear::label(painter, cx, word, Align2::CENTER_CENTER, name, pts, tone);
        };
        let window = |r: Rect| gear::glass(painter, cx, r, m.u(0.2));
        let touch = |r: Rect, name: &'static str| {
            let touch = focus::interact(ui, r, Id::new(("head field", name)), Sense::click());
            touch.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
            crate::haptics::pressed(ui.ctx(), &touch, crate::haptics::Kind::Button);
            touch.clicked()
        };
        let (bar, time) = place;
        let (at, looper);
        let (left, mid) = (Align2::LEFT_CENTER, Align2::CENTER_CENTER);
        if inner.width() > m.u(3.4) {
            // PARTS is only the name of the row beside it; under it the loop's key, as tall as its row and the marks.
            let x = inner.right() - m.u(1.7);
            let row = corner.with_min_x(x).with_max_y(corner.top() + m.u(PARTS_U));
            let word = row.with_max_x(inner.right());
            gear::label(painter, cx, word, mid, "PARTS", 7, gear::engraved(cx, 0.6));
            looper = inner.with_min_x(x).with_min_y(row.bottom() + m.u(0.06));
            key(looper, "LOOP", looped, 8);
            let r = inner.with_max_x(inner.left() + m.u(2.5));
            window(r);
            let room = r.shrink2(vec2(m.u(0.24), m.u(0.2)));
            let (up, low) = room.split_top_bottom_at_fraction(0.6);
            gear::label(painter, cx, up, left, bar, 12, gear::ink(cx, 1.0));
            gear::label(painter, cx, low, left, time, 7, gear::ink(cx, 0.55));
            at = r;
        } else {
            let (up, low) = inner.split_top_bottom_at_fraction(0.46);
            let r = up.with_max_y(up.bottom() - m.u(0.04));
            window(r);
            let room = r.shrink2(vec2(m.u(0.12), 0.0));
            gear::label(painter, cx, room, mid, bar, 9, gear::ink(cx, 1.0));
            looper = low.with_min_y(low.top() + m.u(0.04));
            key(looper, "LOOP", looped, 7);
            at = r;
        }
        match (touch(at, "Position"), touch(looper, "Loop")) {
            (true, _) => Some(HeadTap::Place),
            (_, true) => Some(HeadTap::Loop),
            _ => None,
        }
    }

    /// What a tap on the field over the heads does: LOOP takes the loop away and brings the last one back (without one the
    /// first four bars from the playhead's), the position opens a list of places to go to.
    pub(super) fn head_field(&mut self, ui: &egui::Ui, app: &mut AppCtx, tap: Option<HeadTap>) {
        let bar = app.song.time_sig.bar_beats() * PPQ;
        let now = app.snapshot.map_or(0, |s| s.transport_tick);
        self.last_loop = app.song.play_loop.or(self.last_loop);
        match tap {
            Some(HeadTap::Place) => self.places = true,
            Some(HeadTap::Loop) if app.song.play_loop.is_some() => app.song.play_loop = None,
            Some(HeadTap::Loop) => {
                let from = u32::try_from(now).unwrap_or(0) / bar * bar;
                app.song.play_loop = self.last_loop.or(Some((from, from + 4 * bar)));
            }
            None => {}
        }
        if !self.places {
            return;
        }
        let places = places(app.song, bar);
        let items: Vec<PopupItem<u32>> = std::iter::once(PopupItem::header(0, 0, "Go to:"))
            .chain(places.into_iter().enumerate().map(|(k, (tick, name))| {
                let mut item = PopupItem::new(tick, 0, k + 1, name);
                item.current = u64::from(tick) == now;
                item
            }))
            .collect();
        let ctx = ui.ctx();
        let id = Id::new("places");
        let at = ctx.content_rect();
        let out = crate::ui::popup::show(ctx, id, at.center(), at, &items, &app.cx);
        if let Some(tick) = out.selected {
            app.set_playhead(tick.into());
        }
        if out.close {
            self.places = false;
            ctx.request_repaint();
        }
    }
}

/// What was tapped in the field over the heads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum HeadTap {
    /// The position: a list of places to go to.
    Place,
    /// LOOP.
    Loop,
}

/// The places of `song` the playhead goes to: its start, its loop, its parts, every so many bars, and its end.
fn places(song: &Song, bar: u32) -> Vec<(u32, String)> {
    let end = (song_end_beats(song) * f64::from(PPQ)).ceil() as u32;
    let mut all = vec![(0, "Start".to_owned())];
    all.extend(song.play_loop.map(|(s, _)| (s, "Loop".to_owned())));
    all.extend(song.sections.iter().map(|s| (s.start, s.name.clone())));
    let bars = end.div_ceil(bar);
    // At most two dozen bars, a round number of them apart.
    let step = [1, 2, 4, 8, 16, 32]
        .into_iter()
        .find(|s| bars / s <= 24)
        .unwrap_or(64);
    all.extend(
        (step..bars)
            .step_by(step as usize)
            .map(|b| (b * bar, format!("Bar {}", b + 1))),
    );
    if end > 0 {
        all.push((end, "End".to_owned()));
    }
    all
}

/// The key of a magnet with the grid's size beside it (`on`: snapping), wherever a grid has one.
pub(crate) fn magnet_key(
    ui: &egui::Ui,
    cx: &UiCtx,
    slot: Rect,
    (text, on, light): (&str, bool, Color32),
) {
    let m = cx.m;
    let painter = ui.painter();
    let cap = slot.shrink(m.u(0.05));
    gear::key_cap(painter, cx, cap, on.then_some(light), false);
    let icon = if on { IconId::Snap } else { IconId::SnapOff };
    let ink = gear::key_ink(cx, on.then_some(light), 0.45);
    // Beside each other where the key is wide, over each other in a square one.
    let (sign, room, align) = match slot.width() > 1.35 * slot.height() {
        true => {
            let x = slot.left() + 0.3 * slot.width();
            let room = slot
                .with_min_x(x + m.u(0.42))
                .with_max_x(slot.right() - m.u(0.1));
            (pos2(x, slot.center().y), room, Align2::LEFT_CENTER)
        }
        false => {
            let mid = slot.center().y;
            let room = Rect::from_center_size(
                pos2(slot.center().x, mid + m.u(0.2)),
                vec2(slot.width() - m.u(0.12), m.u(0.45)),
            );
            let sign = pos2(slot.center().x, mid - m.u(0.3));
            (sign, room, Align2::CENTER_CENTER)
        }
    };
    let at = Rect::from_center_size(sign + vec2(m.u(0.05), 0.0), Vec2::splat(m.u(1.0)));
    let size = if align == Align2::LEFT_CENTER {
        0.6
    } else {
        0.5
    };
    draw_icon(painter, at, icon, ink, size, m);
    gear::label(painter, cx, room, align, text, 8, ink);
}

/// The colour a loop has in every ruler.
pub(crate) fn loop_ink() -> Color32 {
    let color: Rgba = LOOP_COLOR;
    color.to_color32()
}
