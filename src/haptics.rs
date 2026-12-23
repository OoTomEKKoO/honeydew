//! Haptics on Android (Tag 4, redone Tag 7): short vibrations where they mean something. Everywhere else, and with
//! Settings `Haptic feedback` off, nothing happens.
//!
//! Like Android itself, the feel follows the *action*, not just a strength ([Haptics design principles]): each [`Kind`]
//! is one gesture of the interface with its own pattern. On phones whose motor supports Android's composition
//! primitives (CLICK, TICK, LOW_TICK, QUICK_RISE, QUICK_FALL, THUD, SLOW_RISE) the patterns are composed from them (a
//! bounce that fades, a rise into a grab, a double thud for "no"); on the others the system's own constants stand in
//! (`HapticFeedbackConstants`, see `HoneydewActivity.haptic`). Rules kept from before: less is more, so quick
//! repeats are spaced ([`Kind::gap`]) and a lighter kind yields to a heavier one in the same frame.
//!
//! [Haptics design principles]: https://developer.android.com/develop/ui/views/haptics/haptics-principles
//!
//! The old two strengths stay as [`fine`] (a control moved one step) and [`strong`] (a window, Play, a confirmed action).
//! The state lives in the egui context (the setting, the time of the last ticks), so that widgets reach it with their `ui`.

use eframe::egui::{Context, Id};

/// One gesture of the interface, with its own feel. The numbers are the ones `HoneydewActivity.haptic` switches on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Kind {
    /// A control moved one step: the lightest tick.
    Tick = 0,
    /// A control reached a stop (minimum, maximum, centre, a snap): a crisper tick.
    Detent = 1,
    /// A piano key or pad struck: short and dry.
    Key = 2,
    /// A switch turned on: two ticks, rising.
    On = 3,
    /// A switch turned off: two ticks, falling.
    Off = 4,
    /// A drag begins (a clip, a note, a swipe): a small rise into the grab.
    DragStart = 5,
    /// A drag lets go: a tick that falls away.
    DragEnd = 6,
    /// An action done: a window opens, a pattern is made. The strongest single click.
    Confirm = 7,
    /// Not possible (a locked slot): two dull thuds.
    Reject = 8,
    /// A long press recognised: a build-up and a thump.
    LongPress = 9,
    /// A card springs open: a click that bounces and fades.
    Expand = 10,
    /// A card folds shut: a click and a soft tick.
    Collapse = 11,
    /// Something rolls (a fill, a ratchet): ticks getting stronger.
    Roll = 12,
    /// Play: a rise into a click.
    Play = 13,
    /// Stop: a click that falls away.
    Stop = 14,
    /// A deep pad (a kick, a low note): a dull thump, as strong as the hit.
    PadLow = 15,
    /// A bright pad (a hi-hat, a high note): a dry tick, as strong as the hit.
    PadHigh = 16,
    /// A step set: a click that lands.
    StepOn = 17,
    /// A step taken away: a tick that falls off.
    StepOff = 18,
}

impl Kind {
    /// The least time before this kind may fire again (seconds): a quick turn gives separate ticks, not one buzz.
    pub fn gap(self) -> f64 {
        match self {
            Kind::Tick | Kind::Detent => 0.05,
            Kind::Key | Kind::PadLow | Kind::PadHigh => 0.035,
            Kind::DragStart | Kind::DragEnd | Kind::On | Kind::Off => 0.08,
            Kind::StepOn | Kind::StepOff => 0.05,
            _ => 0.12,
        }
    }

    /// Light kinds give way to any other haptic of the same frame (a tap on a button that also opens a window feels
    /// once); the others only to each other.
    fn light(self) -> bool {
        matches!(
            self,
            Kind::Tick | Kind::Detent | Kind::Key | Kind::On | Kind::Off
        )
    }
}

fn level_id() -> Id {
    Id::new("haptics_level")
}

/// Sets from Settings `Haptic feedback:`, once a frame: 0 off, 1 Soft, 2 Medium, 3 Hard, 4 Strong.
pub fn set_level(ctx: &Context, level: u8) {
    ctx.data_mut(|d| d.insert_temp(level_id(), level));
}

/// Sets from a switch (the old setting): on is Medium.
pub fn set_enabled(ctx: &Context, on: bool) {
    set_level(ctx, if on { 2 } else { 0 });
}

/// Whether a tick is due at `now`, given the time of the last one and the gap (pure, for the tests).
pub fn due(last: Option<f64>, now: f64, gap: f64) -> bool {
    last.is_none_or(|t| now - t >= gap)
}

/// Plays `kind` unless off, too soon after the last of its kind, or outweighed in this frame.
pub fn play(ctx: &Context, kind: Kind) {
    play_at(ctx, kind, 1.0);
}

/// The part of a pattern's full strength for `amount` (0 to 1: a velocity, a knob's value), in percent. Even the softest hit
/// is felt, and a value that is no number is full.
pub fn strength(amount: f32) -> u8 {
    match amount.is_nan() {
        true => 100,
        false => (30.0 + 70.0 * amount.clamp(0.0, 1.0)).round() as u8,
    }
}

/// [`play`], as strong as `amount` (0 to 1): the finger feels how hard a pad was hit or how far a knob is up.
pub fn play_at(ctx: &Context, kind: Kind, amount: f32) {
    let level = ctx.data(|d| d.get_temp::<u8>(level_id())).unwrap_or(0);
    if level == 0 {
        return;
    }
    let now = ctx.input(|i| i.time);
    let (id, any, heavy) = (
        Id::new(("haptics_last", kind as u8)),
        Id::new("haptics_last_any"),
        Id::new("haptics_last_heavy"),
    );
    let same_frame = |id: Id| ctx.data(|d| d.get_temp::<f64>(id)) == Some(now);
    if same_frame(if kind.light() { any } else { heavy }) {
        return;
    }
    if due(ctx.data(|d| d.get_temp::<f64>(id)), now, kind.gap()) {
        ctx.data_mut(|d| {
            d.insert_temp(id, now);
            d.insert_temp(any, now);
            if !kind.light() {
                d.insert_temp(heavy, now);
            }
        });
        vibrate(kind, level, strength(amount));
    }
}

/// A strong click: a window opens or closes, an action is done.
pub fn strong(ctx: &Context) {
    play(ctx, Kind::Confirm);
}

/// A fine tick: a control moved one step.
pub fn fine(ctx: &Context) {
    play(ctx, Kind::Tick);
}

/// A step of a control, a crisper one when it lands on `stop` (an end, the centre or a snap).
pub fn step(ctx: &Context, stop: bool) {
    play(ctx, if stop { Kind::Detent } else { Kind::Tick });
}

/// [`step`] of a knob or slider now at `value`: the ticks grow with it, and a stop is always crisp.
pub fn turn(ctx: &Context, stop: bool, value: f32) {
    match stop {
        true => play(ctx, Kind::Detent),
        false => play_at(ctx, Kind::Tick, value),
    }
}

/// A pad that plays MIDI `key` at `velocity` (0 to 1): deep ones thump, bright ones tick.
pub fn pad(ctx: &Context, key: u8, velocity: f32) {
    let kind = match key {
        0..=47 => Kind::PadLow,
        48..=76 => Kind::Key,
        _ => Kind::PadHigh,
    };
    play_at(ctx, kind, velocity);
}

/// A drum pad called `name`, hit at `velocity` (0 to 1): a kick thumps, a hi-hat ticks, everything else clicks.
pub fn drum(ctx: &Context, name: &str, velocity: f32) {
    let name = name.to_lowercase();
    let is = |words: &[&str]| words.iter().any(|w| name.contains(w));
    let kind = if is(&["kick", "bass", "tom", "808", "bd"]) {
        Kind::PadLow
    } else if is(&["hat", "hh", "cymbal", "ride", "crash", "shaker", "tamb"]) {
        Kind::PadHigh
    } else {
        Kind::Key
    };
    play_at(ctx, kind, velocity);
}

/// A switch turned to `on`.
pub fn toggle(ctx: &Context, on: bool) {
    play(ctx, if on { Kind::On } else { Kind::Off });
}

/// A card opens (`open`) or folds shut.
pub fn expand(ctx: &Context, open: bool) {
    play(ctx, if open { Kind::Expand } else { Kind::Collapse });
}

/// The transport starts (`playing`) or stops.
pub fn transport(ctx: &Context, playing: bool) {
    play(ctx, if playing { Kind::Play } else { Kind::Stop });
}

/// What an edit of the song feels like, once a frame it was reported in: the first frame of a gesture (a note or a clip
/// grabbed, a point dragged) is a rise, its end a falling tick, and a completed edit with no gesture before it (a tap that
/// placed a note) a struck key. Each editor only has to report its edits ([`crate::ui::views::SongEdit`]).
pub fn edit_feel(ctx: &Context, ongoing: bool, done: bool) {
    let id = Id::new("haptics_gesture");
    let was = ctx.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
    if ongoing && !was {
        play(ctx, Kind::DragStart);
    } else if done && was {
        play(ctx, Kind::DragEnd);
    } else if done {
        play(ctx, Kind::Key);
    }
    if ongoing || done {
        ctx.data_mut(|d| d.insert_temp(id, ongoing && !done));
    }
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

fn vibrate(kind: Kind, level: u8, strength: u8) {
    #[cfg(target_os = "android")]
    crate::android::haptic(kind as u8, level, strength);
    #[cfg(not(target_os = "android"))]
    let _ = (kind, level, strength);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticks_are_spaced() {
        let gap = Kind::Tick.gap();
        assert!(due(None, 1.0, gap));
        assert!(!due(Some(1.0), 1.01, gap));
        assert!(due(Some(1.0), 1.06, gap));
        // A key may repeat faster than a tick; a heavy kind waits longest.
        assert!(Kind::Key.gap() < Kind::Tick.gap() && Kind::Tick.gap() < Kind::Confirm.gap());
    }

    #[test]
    fn a_harder_hit_is_felt_harder_and_the_softest_is_still_felt() {
        assert_eq!((strength(0.0), strength(1.0)), (30, 100));
        assert!(strength(0.3) < strength(0.6));
        assert_eq!(strength(f32::NAN), 100);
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
