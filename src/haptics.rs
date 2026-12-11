//! Haptic ticks (Tag 4): short vibration ticks on Android where they mean something. Everywhere else, and with Settings
//! `Haptic feedback` off, nothing happens.
//!
//! Two strengths, as the owner asked (package 9 feedback: a tick on every touch was too much):
//! - [`strong`]: UI navigation: a window or panel opens or closes ([`navigation`]), Play, Stop and Record.
//! - [`fine`]: a knob or slider that moves one step of what it shows (a percent, a semitone: its displayed text changes), a
//!   lighter tick. Ticks are never closer than [`FINE_GAP_S`], so that a quick turn gives separate ticks and not one buzz.
//!
//! The state lives in the egui context (the setting, the time of the last ticks), so that widgets reach it with their `ui`.

use eframe::egui::{Context, Id};

/// The least time between two fine ticks and two strong ones (seconds).
const FINE_GAP_S: f64 = 0.05;
const STRONG_GAP_S: f64 = 0.12;

fn enabled_id() -> Id {
    Id::new("haptics_enabled")
}

/// Sets from Settings `Haptic feedback`, once a frame.
pub fn set_enabled(ctx: &Context, on: bool) {
    ctx.data_mut(|d| d.insert_temp(enabled_id(), on));
}

/// Whether a tick is due at `now`, given the time of the last one and the gap (pure, for the tests).
pub fn due(last: Option<f64>, now: f64, gap: f64) -> bool {
    last.is_none_or(|t| now - t >= gap)
}

/// Ticks of strength `strong` unless off or too soon after the last of that strength.
fn tick(ctx: &Context, strong: bool) {
    if !ctx
        .data(|d| d.get_temp::<bool>(enabled_id()))
        .unwrap_or(false)
    {
        return;
    }
    let (id, gap) = match strong {
        true => (Id::new("haptics_last_strong"), STRONG_GAP_S),
        false => (Id::new("haptics_last_fine"), FINE_GAP_S),
    };
    let now = ctx.input(|i| i.time);
    // A fine tick yields to any tick of the same frame (a tap on a button that also opens a window ticks once); a strong
    // one only to another strong one, so it still wins over the button's own fine tap.
    let any = Id::new("haptics_last_any");
    let (strong_id, _) = (Id::new("haptics_last_strong"), ());
    let same_frame = |id: Id| ctx.data(|d| d.get_temp::<f64>(id)) == Some(now);
    if same_frame(if strong { strong_id } else { any }) {
        return;
    }
    if due(ctx.data(|d| d.get_temp::<f64>(id)), now, gap) {
        ctx.data_mut(|d| {
            d.insert_temp(id, now);
            d.insert_temp(any, now);
        });
        vibrate(strong);
    }
}

/// A strong tick: a window opens or closes, Play, Stop, Record.
pub fn strong(ctx: &Context) {
    tick(ctx, true);
}

/// A fine tick: a control moved one step.
pub fn fine(ctx: &Context) {
    tick(ctx, false);
}

/// The navigation as a frame left it: the view and how many overlays are open. A change between frames is a window opening or
/// closing, or the view changing.
pub fn navigation<T: PartialEq + Clone + Send + Sync + 'static>(ctx: &Context, now: T) {
    let id = Id::new("haptics_navigation");
    let before = ctx.data(|d| d.get_temp::<T>(id));
    if before.is_some_and(|b| b != now) {
        strong(ctx);
    }
    ctx.data_mut(|d| d.insert_temp(id, now));
}

fn vibrate(strong: bool) {
    #[cfg(target_os = "android")]
    crate::android::haptic(strong);
    #[cfg(not(target_os = "android"))]
    let _ = strong;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticks_are_spaced() {
        assert!(due(None, 1.0, FINE_GAP_S));
        assert!(!due(Some(1.0), 1.01, FINE_GAP_S));
        assert!(due(Some(1.0), 1.06, FINE_GAP_S));
    }

    #[test]
    fn a_change_of_navigation_is_a_tick_and_the_first_frame_is_none() {
        let ctx = Context::default();
        set_enabled(&ctx, true);
        // Nothing to compare with on the first frame; a later change would tick (the tick itself is Android's).
        navigation(&ctx, (1_u8, 0_usize));
        assert_eq!(
            ctx.data(|d| d.get_temp::<(u8, usize)>(Id::new("haptics_navigation"))),
            Some((1, 0))
        );
        navigation(&ctx, (1_u8, 1_usize));
        assert_eq!(
            ctx.data(|d| d.get_temp::<(u8, usize)>(Id::new("haptics_navigation"))),
            Some((1, 1))
        );
    }
}
