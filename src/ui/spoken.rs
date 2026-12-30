//! What a screen reader is told, for the tests: keys drawn as symbols have no word on the screen, but they all have a
//! name, and whether they can be tapped.

use eframe::egui::accesskit::{NodeId, TreeUpdate};
use eframe::egui::{Id, Rect, pos2};

/// A named control of the last frame.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Spoken {
    pub name: String,
    pub rect: Rect,
    pub enabled: bool,
}

/// Every named control, from the top, each line from the left. The context needs `enable_accesskit()`.
pub(crate) fn controls(update: &TreeUpdate) -> Vec<Spoken> {
    let named = update.nodes.iter().filter_map(|(_, node)| {
        let at = node.bounds()?;
        Some(Spoken {
            name: node.label()?.to_owned(),
            rect: Rect::from_min_max(
                pos2(at.x0 as f32, at.y0 as f32),
                pos2(at.x1 as f32, at.y1 as f32),
            ),
            enabled: !node.is_disabled(),
        })
    });
    let mut named: Vec<Spoken> = named.collect();
    named.sort_by(|a, b| {
        let of = |k: &Spoken| (k.rect.top().round() as i32, k.rect.left().round() as i32);
        of(a).cmp(&of(b))
    });
    named
}

/// Whether the control `id` can be tapped; `None` when it is not there.
pub(crate) fn enabled(update: &TreeUpdate, id: Id) -> Option<bool> {
    let node = update.nodes.iter().find(|(n, _)| *n == NodeId(id.value()));
    node.map(|(_, node)| !node.is_disabled())
}
