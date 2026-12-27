//! The keyboard panel's layout each frame: the transport bar's rows by the window's width, and the panel's height in U
//! by its rules ([`panel_resize`]):
//! - a change of rows keeps a collapsed panel collapsed and an open one at least the new bar + 0.75 U;
//! - the keyboard settings strip shows a hidden panel as it opens, and opens a collapsed one, or one with no keys area
//!   under it, to min(M, max(recent, c + strip + 6.5 U)); it closes itself once the panel is hidden or collapsed;
//! - in portrait an open panel is at least tall enough for an audio clip's tools while its editor shows
//!   ([`TOOLS_H`]), and its own height again after.

use eframe::egui;

use crate::metrics::Metrics;
use crate::settings::Settings;
use crate::ui::keyboard_settings::{panel_target, strip_height};
use crate::ui::main_screen::{MainScreen, Regions, TRANSPORT_H, bar_height, deck};
use crate::ui::panel_resize::{self, Sizes, collapsed};
use crate::ui::sample_row::TOOLS_H;
use crate::ui::views::Overlay;

/// The regions of `screen` for the keyboard panel (before the rack and the strip go in), and the open strip's height
/// in U (0 while closed). `grabbed`: a hand resize let go this frame, which the panel aims at at once. `strip_n`: the
/// strip's controls for the current channel ([`crate::ui::keyboard_settings::strip_controls`]). `tools`: an audio clip's
/// editor is the view. `side`: the drum editor has the pads beside its rows, and the keys give it their room. `keys_h`: the height the drum editor
/// in the keys' place wants for itself, in points. The app's settings, its
/// keyboard panel and its overlays are the ones it lays out by.
#[allow(clippy::too_many_arguments)]
pub(super) fn panel_layout(
    ctx: &egui::Context,
    screen: egui::Rect,
    grabbed: Option<Sizes>,
    (strip_n, tools, side, keys_h): (usize, bool, bool, Option<f32>),
    s: &mut Settings,
    ms: &mut MainScreen,
    overlays: &mut Vec<Overlay>,
    m: &Metrics,
    housed: bool,
) -> (Regions, f32) {
    // In the housing the head plate stands over everything, and the bar has a foot at the screen's bottom, which the keys
    // take as they open.
    let head = match housed {
        true => deck::head_rect(screen, m).height(),
        false => 0.0,
    };
    ms.housed = housed;
    if housed {
        let c = collapsed(deck::BAR_U, m);
        let open = ((ms.panel.unwrap_or(c) - c) / m.u(1.5)).clamp(0.0, 1.0);
        ms.foot = deck::foot_u(m) * (1.0 - open);
        ms.panel_hidden = false;
    }
    // The drawer moves first: the panel's height and the bar's are laid out by the same place of it.
    ms.tick_drawer(ctx);
    // The panel's own heights leave the bar's drawer out: it takes its room from the view above, and the keys stay.
    let drawer = m.u(ms.drawer_u());
    let (u, screen_h) = (m.u(1.0), screen.height() - drawer - head);
    // The rows by the panel's last height: the right group moves in under a high panel top.
    let top = screen_h - ms.panel.unwrap_or(0.0);
    let bar = match housed {
        true => deck::BAR_U,
        false => bar_height(screen.width(), top, s.hardware_meters, m),
    };
    let c = collapsed(bar, m);
    if ms.bar_u != 0.0 && ms.bar_u != bar {
        let old = collapsed(ms.bar_u, m);
        s.preferred_kbd_size = panel_resize::rows_changed(s.preferred_kbd_size * u, old, c, m) / u;
    }
    ms.bar_u = bar;
    let is_strip = |o: &Overlay| matches!(o, Overlay::KeyboardSettings);
    let mut strip = overlays.iter().any(is_strip);
    let strip_u = strip_height(strip_n, screen.width(), m);
    if strip && !ms.strip_open {
        let (preferred, recent) = (s.preferred_kbd_size * u, s.recent_kbd_size * u);
        let hidden = std::mem::take(&mut ms.panel_hidden);
        let opened =
            panel_resize::strip_opened(preferred, recent, c, m.u(strip_u), screen_h, hidden, m);
        if let Some(h) = opened {
            s.preferred_kbd_size = h / u;
        }
    }
    // A resize let go this frame aims at its settled height at once.
    let preferred = grabbed.map_or(s.preferred_kbd_size, |g| g.preferred / u);
    if strip && (ms.panel_hidden || (preferred * u - c) * m.ppp() <= 0.5) {
        overlays.retain(|o| !is_strip(o));
        strip = false;
    }
    ms.strip_open = strip;
    let open = (preferred * u - c) * m.ppp() > 0.5;
    let shown = match tools && open && bar > TRANSPORT_H {
        true => preferred.max(c / u + TOOLS_H),
        false => preferred,
    };
    // The drum editor in the keys' place has the height that fits it.
    let shown = match keys_h.filter(|_| open) {
        Some(h) => (c + h) / u,
        None => shown,
    };
    let target = match side {
        true => c,
        false => panel_target(shown, screen_h, c, m),
    };
    // A live height from a taller window (a rotation) is capped at once, not eased down over the screen (#57).
    ms.panel = ms.panel.map(|h| h.min(panel_resize::full(screen_h, c, m)));
    let panel_h = ms.panel_h(ctx, target, m);
    let mut regions = Regions::sized(screen, panel_h + drawer, bar + ms.drawer_u(), m);
    if ms.panel_hidden {
        regions = regions.without_panel();
    }
    if housed {
        regions = regions.with_head(head);
        if s.navigator_bar {
            regions = regions.with_map(m);
        }
    }
    (regions, if strip { strip_u } else { 0.0 })
}
