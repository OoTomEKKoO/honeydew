//! Haptic ticks (Tag 4): a short vibration tick on Android whenever a finger presses a control. Everywhere else, and with
//! Settings `Haptic feedback` off, nothing happens.
//!
//! The tick is global instead of one call per button: egui reports a press on any widget that senses clicks or drags
//! (`Context::is_using_pointer` turns true), so [`frame`] ticks once on that rising edge. A
//! press on empty ground (no widget senses it) stays silent, and two ticks never come closer than [`MIN_GAP_S`].

use eframe::egui::{Context, Id};

/// The least time between two ticks (seconds): a finger that presses twice at once must not buzz twice.
const MIN_GAP_S: f64 = 0.04;

/// Whether a tick is due at `now`, given the time of the last one (pure, for the tests).
pub fn due(last: Option<f64>, now: f64) -> bool {
    last.is_none_or(|t| now - t >= MIN_GAP_S)
}

/// One frame: ticks when a finger just pressed a control (egui started using the pointer for a widget) and `enabled`.
pub fn frame(ctx: &Context, enabled: bool) {
    let using = ctx.is_using_pointer();
    let (using_id, last_id) = (Id::new("haptics_using"), Id::new("haptics_last"));
    let was = ctx.data(|d| d.get_temp::<bool>(using_id)).unwrap_or(false);
    ctx.data_mut(|d| d.insert_temp(using_id, using));
    if !enabled || was || !using {
        return;
    }
    let now = ctx.input(|i| i.time);
    let last = ctx.data(|d| d.get_temp::<f64>(last_id));
    if due(last, now) {
        ctx.data_mut(|d| d.insert_temp(last_id, now));
        tick();
    }
}

/// One tick, on Android only.
pub fn tick() {
    #[cfg(target_os = "android")]
    crate::android::haptic();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticks_are_spaced() {
        assert!(due(None, 1.0));
        assert!(!due(Some(1.0), 1.01));
        assert!(due(Some(1.0), 1.05));
    }
}
