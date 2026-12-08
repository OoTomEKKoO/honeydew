//! The step sequencer's `Lock` item of the graph lane (Honeydew's own parameter locks, [`crate::song::Lock`]): a hit of
//! the selected row plays a rack parameter of its channel at a value of its own, as the piano roll's `Lock` item does for
//! notes. Three tabs hold one parameter each (a tap on a tab shows its lane, a second tap on the shown tab opens the
//! parameter list), and under them the lane shows a bar over each hit at its locked value. A drag paints the locks of the
//! row's hits under the finger.
//!
//! The pure parts (which parameters a channel offers, clearing, following moved hits) are the piano roll's
//! ([`crate::ui::piano_roll::locks`]); a drum hit is a note of its pad's key.

use eframe::egui::{Align2, Id, Pos2, Rangef, Rect, Sense, Ui, pos2, vec2};

use super::{StepAction, StepSeqView, edit, id, popup};
use crate::song::{AutomationTarget, Channel, Clip, Event, TimeSig};
use crate::theme::Rgba;
use crate::ui::graph_lane::{self, Prop};
use crate::ui::piano_roll::locks as roll;
use crate::ui::popup::PopupItem;
use crate::ui::{UiCtx, pinch_press, primary_down_live, widgets};

/// The `Lock` item's state in one editor (nothing of it is saved with the song).
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct LockUi {
    /// The three tabs' parameters and the shown tab.
    targets: [Option<AutomationTarget>; 3],
    tab: usize,
    /// The parameter list: where it opens, and the module it shows (`None`: the list of modules).
    menu: Option<Pos2>,
    module: Option<usize>,
    /// A paint drag under way, and whether it has changed a lock.
    drag: Option<bool>,
}

impl StepSeqView {
    /// The `Lock` item over `values` for the selected row `pad` of `clip`, whose channel is `channel`. Returns the lock
    /// edit a paint or the list made.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn lock_lane(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        values: Rect,
        l: &super::Layout,
        clip: Option<&Clip>,
        channel: &Channel,
        (color, sig, pad): (Rgba, TimeSig, u8),
    ) -> Option<StepAction> {
        let (m, colors) = (cx.m, &cx.theme.colors);
        let px = 1.0 / l.ppp;
        let lane_id = id().with("lock lane");
        let painter = ui.painter_at(values);
        let options = roll::lockable(channel);
        // A target the channel no longer offers (its instrument was removed) is none.
        for slot in &mut self.locks.targets {
            if slot.is_some_and(|t| !options.iter().any(|(o, _)| *o == t)) {
                *slot = None;
            }
        }
        let ink = color.to_color32();
        let mut action = None;
        // The tabs: solid, the shown one in the channel colour, the others in `menuFill`; only the name, centred.
        let tab_h = m.u(1.0).min(values.height() / 2.0);
        let gap = m.t();
        let tab_w = (values.width() - 2.0 * gap) / 3.0;
        for i in 0..3 {
            let x = values.left() + i as f32 * (tab_w + gap);
            let tab = Rect::from_min_size(pos2(x, values.top()), vec2(tab_w, tab_h));
            let response = ui.interact(tab, lane_id.with(("tab", i)), Sense::click());
            let shown = self.locks.tab == i;
            painter.rect_filled(
                tab,
                0.0,
                if shown {
                    ink
                } else {
                    colors.menu_fill.to_color32()
                },
            );
            let name = (self.locks.targets[i])
                .and_then(|t| options.iter().find(|(o, _)| *o == t))
                .map_or("+", |(_, n)| n.as_str());
            widgets::shrink(
                &painter,
                m,
                tab.shrink2(vec2(m.u(0.2), 0.0)),
                Align2::CENTER_CENTER,
                name,
                10,
                if shown {
                    colors.module_fill.to_color32()
                } else {
                    colors.text.to_color32()
                },
            );
            if response.clicked() {
                crate::haptics::fine(ui.ctx());
                if shown && !options.is_empty() {
                    // Opens on the modules, or on the shown parameter's module.
                    let modules = roll::lockable_modules(channel);
                    self.locks.module = self.shown_target().and_then(|t| {
                        modules
                            .iter()
                            .position(|m| m.params.iter().any(|(o, _)| *o == t))
                    });
                    self.locks.menu = Some(tab.left_bottom() + vec2(m.u(4.0), 0.0));
                } else {
                    self.locks.tab = i;
                }
            }
        }
        if let Some(at) = self.locks.menu {
            action = self.lock_menu(ui.ctx(), at, channel, cx);
        }
        let (Some(target), true) = (self.shown_target(), values.height() > tab_h + gap) else {
            return action;
        };
        let area = values.with_min_y(values.top() + tab_h + gap);
        let bipolar = roll::is_bipolar(channel, target);
        let prop = if bipolar { Prop::Pan } else { Prop::Velocity };
        // The value of a lock as the drum bars read it (`drum_bar`'s byte of the prop).
        let byte = |v: f32| (v.clamp(0.0, 1.0) * f32::from(prop.max())).round() as u16;
        graph_lane::drum_band(&painter, area, prop, cx);
        let events = clip.map_or(&[][..], |c| &c.events);

        // The paint: at touch-down and at every move, the row's hits in the step under x lock to the value under y.
        let response = ui.interact(area, lane_id.with("paint"), Sense::drag());
        let live = primary_down_live(ui, response.id);
        let pinch = pinch_press(ui, response.id);
        if response.drag_started() && live && !pinch {
            self.locks.drag = Some(false);
            self.graph_lock = ui.input(|i| i.pointer.press_origin());
        }
        if response.dragged()
            && live
            && !pinch
            && self.locks.drag.is_some()
            && let Some(p) = response.interact_pointer_pos()
            && let Some(clip) = clip
        {
            let at = (graph_lane::drum_paint_x(&mut self.graph_lock, p, m) - l.x0) / l.step_w;
            let v = if bipolar {
                graph_lane::v_centred(area, p.y, m)
            } else {
                graph_lane::v_at(area, p.y)
            }
            .clamp(0.0, 1.0);
            let step = at as usize;
            let eligible = self.selection.is_empty() || self.selection.contains(&(pad, step));
            // Sent only when it changes a lock of an eligible hit.
            let changes = at >= 0.0
                && eligible
                && events.iter().any(|e| {
                    edit::cell_of(e, sig) == Some((pad, step))
                        && clip.lock(e.pos(), pad, target).map(|k| k.value) != Some(v)
                });
            if changes {
                self.locks.drag = Some(true);
                crate::haptics::fine(ui.ctx());
                return Some(StepAction::Lock {
                    pad,
                    step,
                    target,
                    value: v,
                });
            }
        }
        if (response.drag_stopped() || !live || pinch)
            && let Some(sent) = self.locks.drag.take()
        {
            return sent.then_some(StepAction::LockEnd).or(action);
        }

        // The bars: a locked hit at its value, a hit without a lock faintly at the saved one.
        let base = roll::base_value(channel, target);
        let painter = ui.painter_at(area);
        for e in events {
            let Event::Drum { pad: p, pos, .. } = *e else {
                continue;
            };
            if p != pad {
                continue;
            }
            let step = edit::step_of(pos, sig);
            let start = l.snap(l.x0 + step as f32 * l.step_w);
            let end = l.snap(l.x0 + (step + 1) as f32 * l.step_w);
            let x = Rangef::new(start + 2.0 * px, (end - 3.0 * px).max(start + 3.0 * px));
            let chosen = self.selection.contains(&(pad, step));
            match clip.and_then(|c| c.lock(pos, pad, target)) {
                Some(lock) => {
                    let fill = if chosen {
                        crate::ui::clips::mix(color, colors.text, graph_lane::SELECTED_TINT)
                            .to_color32()
                    } else {
                        ink
                    };
                    graph_lane::drum_bar(&painter, prop, byte(lock.value), x, area, fill, m);
                }
                None => {
                    if let Some(v) = base {
                        let faint = ink.gamma_multiply(0.3);
                        graph_lane::drum_bar(&painter, prop, byte(v), x, area, faint, m);
                    }
                }
            }
        }
        action
    }

    /// The shown tab's parameter.
    fn shown_target(&self) -> Option<AutomationTarget> {
        self.locks.targets[self.locks.tab.min(2)]
    }

    /// The parameter list for the shown tab: `Clear locks` first (it removes the shown parameter's locks and empties the
    /// tab), then one row per module of the channel's rack, and a module's parameters under it, in columns.
    fn lock_menu(
        &mut self,
        ctx: &eframe::egui::Context,
        at: Pos2,
        channel: &Channel,
        cx: &UiCtx,
    ) -> Option<StepAction> {
        let modules = roll::lockable_modules(channel);
        // A module that is gone since the menu opened sends it back to the list.
        let level = self.locks.module.filter(|&m| m < modules.len());
        const PER_COLUMN: usize = 9;
        // Picks: `CLEAR`, `BACK`, a module (`MODULE + its index`) or, on the second level, the index of a parameter of the
        // shown module.
        const CLEAR: usize = usize::MAX;
        const BACK: usize = usize::MAX - 1;
        const MODULE: usize = 1 << 20;
        let target = self.shown_target();
        let mut items = Vec::new();
        match level {
            None => {
                items.push(PopupItem::new(CLEAR, 0, 0, "Clear locks"));
                for (i, module) in modules.iter().enumerate() {
                    let slot = i + 1;
                    items.push(PopupItem {
                        current: target.is_some_and(|t| module.params.iter().any(|(o, _)| *o == t)),
                        keep_open: true,
                        ..PopupItem::new(
                            MODULE + i,
                            slot / PER_COLUMN,
                            slot % PER_COLUMN,
                            format!("{}  \u{203a}", module.title),
                        )
                    });
                }
            }
            Some(m) => {
                items.push(PopupItem {
                    keep_open: true,
                    ..PopupItem::new(BACK, 0, 0, format!("\u{2039}  {}", modules[m].title))
                });
                for (i, (t, name)) in modules[m].params.iter().enumerate() {
                    let slot = i + 1;
                    items.push(PopupItem {
                        current: target == Some(*t),
                        ..PopupItem::new(i, slot / PER_COLUMN, slot % PER_COLUMN, name.clone())
                    });
                }
            }
        }
        let result = popup::show(
            ctx,
            Id::new(("step lock menu", level)),
            at,
            ctx.content_rect(),
            &items,
            cx,
        );
        let tab = self.locks.tab.min(2);
        let mut close = result.close;
        let mut action = None;
        match result.selected {
            Some(CLEAR) => {
                if let Some(target) = target {
                    action = Some(StepAction::ClearLocks { target });
                }
                self.locks.targets[tab] = None;
                close = true;
            }
            Some(BACK) => self.locks.module = None,
            Some(i) if i >= MODULE => {
                self.locks.module = Some(i - MODULE).filter(|&m| m < modules.len());
                ctx.request_repaint();
            }
            Some(i) => {
                let picked = level.and_then(|m| modules[m].params.get(i));
                self.locks.targets[tab] = picked.map(|(t, _)| *t);
                close = true;
            }
            None => {}
        }
        if close {
            self.locks.menu = None;
        }
        action
    }
}
