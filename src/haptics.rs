//! Haptics on Android (Tag 4, redone Tag 7): short vibrations where they mean something. Everywhere else, and with
//! Settings `Haptic feedback` off, nothing happens.
//!
//! Like Android itself, the feel follows the *action*, not just a strength ([Haptics design principles]): each [`Kind`]
//! is one gesture of the interface with its own pattern. Most are patterns the owner picked by feel (1.1.,
//! `HoneydewActivity.chosenHaptic`); the rest are composed. On phones whose motor supports Android's composition
//! primitives (CLICK, TICK, LOW_TICK, QUICK_RISE, QUICK_FALL, THUD, SLOW_RISE) the patterns are composed from them (a
//! bounce that fades, a double thud for "no"); on the others the system's own constants stand in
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
    /// A drag begins (a clip, a note, a swipe): a firm click into the grab.
    DragStart = 5,
    /// A drag lets go: a tick that falls away.
    DragEnd = 6,
    /// An action done: a window opens, a pattern is made. The strongest single click.
    Confirm = 7,
    /// Not possible (a locked slot): two dull thuds.
    Reject = 8,
    /// A long press recognised: a click and a thump.
    LongPress = 9,
    /// A card springs open: a click that bounces and fades.
    Expand = 10,
    /// A card folds shut: a click and a soft tick.
    Collapse = 11,
    /// Something rolls (a fill, a ratchet): ticks getting stronger.
    Roll = 12,
    /// Play: the full click, and a tick behind it.
    Play = 13,
    /// Stop: a click that falls away.
    Stop = 14,
    /// A window falls into its place while a finger pulls it: a firm click with a body, unlike the ticks around it.
    Snap = 15,
    /// A row of a scrolled list went by.
    Row = 16,
    /// A button went down: fuller than a key that is played.
    Button = 17,
}

impl Kind {
    /// The least time before this kind may fire again (seconds): a quick turn gives separate ticks, not one buzz.
    pub fn gap(self) -> f64 {
        match self {
            Kind::Tick | Kind::Detent => 0.05,
            Kind::Key => 0.035,
            Kind::Row => ROW_GAP,
            Kind::Button => 0.05,
            Kind::DragStart | Kind::DragEnd | Kind::On | Kind::Off => 0.08,
            _ => 0.12,
        }
    }

    /// Light kinds give way to any other haptic of the same frame (a tap on a button that also opens a window feels
    /// once); the others only to each other.
    fn light(self) -> bool {
        matches!(
            self,
            Kind::Tick | Kind::Detent | Kind::Key | Kind::Button | Kind::Row | Kind::On | Kind::Off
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
    let level = ctx.data(|d| d.get_temp::<u8>(level_id())).unwrap_or(0);
    if level == 0 {
        return;
    }
    let now = ctx.input(|i| i.time);
    let released = ctx.input(|i| i.pointer.any_released());
    if (ctx.data(|d| d.get_temp::<Pressed>(pressed_id())))
        .is_some_and(|p| p.covers(kind, now, released))
    {
        return;
    }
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
        vibrate(kind, level);
    }
}

fn pressed_id() -> Id {
    Id::new("haptics_pressed")
}

/// The button that was felt as it went down, and since when it is up again.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pressed {
    button: Id,
    down: f64,
    up: Option<f64>,
}

/// How long after its release a pressed button's effects are not felt: the frames in which a window opens for it.
const PRESSED_KEEP: f64 = 0.12;
/// The same for a tick, which a knob under another finger may well give by then.
const TICK_KEEP: f64 = 0.02;

impl Pressed {
    /// A key that was felt as it went down is not felt again for what it did as it came up. While it is held, what is felt
    /// is another finger's. `released`: the pointer goes up in this frame.
    fn covers(self, kind: Kind, now: f64, released: bool) -> bool {
        let keep = match kind {
            Kind::Tick | Kind::Row => TICK_KEEP,
            Kind::On | Kind::Off | Kind::Confirm | Kind::Play | Kind::Stop => PRESSED_KEEP,
            _ => return false,
        };
        now == self.down || self.up.map_or(released, |up| now - up <= keep)
    }
}

/// A button went down (call it each frame with its `response`): it is felt at once as `kind`, and what its release does
/// is not felt again ([`play`]).
pub fn pressed(ctx: &Context, response: &eframe::egui::Response, kind: Kind) {
    let first = response.is_pointer_button_down_on() && ctx.input(|i| i.pointer.primary_pressed());
    let now = ctx.input(|i| i.time);
    if first || crate::ui::hands::pressed(ctx, response.id) {
        ctx.data_mut(|d| d.remove::<Pressed>(pressed_id()));
        play(ctx, kind);
        let new = Pressed {
            button: response.id,
            down: now,
            up: None,
        };
        ctx.data_mut(|d| d.insert_temp(pressed_id(), new));
    } else if !response.is_pointer_button_down_on() {
        let_go(ctx, now, |p| p.button == response.id);
    }
}

/// The button pressed last is up since `now`, when it is the one meant.
fn let_go(ctx: &Context, now: f64, meant: impl Fn(&Pressed) -> bool) {
    ctx.data_mut(|d| {
        if let Some(p) = d.get_temp::<Pressed>(pressed_id())
            && p.up.is_none()
            && meant(&p)
        {
            d.insert_temp(pressed_id(), Pressed { up: Some(now), ..p });
        }
    });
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

/// What [`notch`] knows of a list: the row it is at, how far it is and when a finger, or the way it went on by itself
/// after one, last moved it.
#[derive(Clone, Copy)]
struct Wheel {
    at: i32,
    pos: f32,
    alive: f64,
}

/// A list that stands still for so long (s) after a finger has come to rest; and more rows than these in one frame are
/// a jump, not a scroll.
const REST_S: f64 = 0.2;
const JUMP: i32 = 24;
/// The least time between two rows (s): a flick is felt as rows, not as every other one.
const ROW_GAP: f64 = 0.03;

/// A tick for every `every` points that what `id` scrolls moves, `pos` being how far it is: the rows going by are felt as
/// on a geared wheel, under the finger and as the list runs on after a flick, until it rests (owner, 27.12.). A list that
/// moves without a finger having moved it is silent. Call it every frame.
pub fn notch(ctx: &Context, id: Id, pos: f32, every: f32) {
    if every <= 0.0 {
        return;
    }
    let id = id.with("haptics notch");
    let at = (pos / every).round() as i32;
    let (now, down) = ctx.input(|i| (i.time, i.pointer.any_down()));
    let was = ctx.data(|d| d.get_temp::<Wheel>(id));
    let (row, ticks) = rolled(was, (at, pos), now, down);
    ctx.data_mut(|d| d.insert_temp(id, row));
    if ticks {
        play(ctx, Kind::Row);
    }
}

/// [`notch`]'s step: the list now, and whether a row went by that is felt.
fn rolled(was: Option<Wheel>, (at, pos): (i32, f32), now: f64, down: bool) -> (Wheel, bool) {
    let Some(was) = was else {
        let alive = if down { now } else { f64::NEG_INFINITY };
        return (Wheel { at, pos, alive }, false);
    };
    let rows = (at - was.at).abs();
    let live = down || (now - was.alive <= REST_S && rows <= JUMP);
    let alive = match down || (live && pos != was.pos) {
        true => now,
        false => was.alive,
    };
    (Wheel { at, pos, alive }, live && rows > 0)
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
    let (now_s, down) = ctx.input(|i| (i.time, i.pointer.any_down()));
    // A button that is drawn no more when its finger goes up (its window closed) is up with the last finger.
    if !down {
        let_go(ctx, now_s, |_| true);
    }
    let id = Id::new("haptics_navigation");
    let before = ctx.data(|d| d.get_temp::<T>(id));
    if before.is_some_and(|b| b != now) {
        strong(ctx);
    }
    ctx.data_mut(|d| d.insert_temp(id, now));
}

fn vibrate(kind: Kind, level: u8) {
    #[cfg(target_os = "android")]
    crate::android::haptic(kind as u8, level);
    #[cfg(not(target_os = "android"))]
    let _ = (kind, level);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rows are felt under the finger and on after a flick, not once the list rests or when it jumps by itself.
    #[test]
    fn a_flicked_list_ticks_row_by_row_until_it_rests() {
        let row = |pos: f32| ((pos / 10.0).round() as i32, pos);
        let (mut wheel, felt) = rolled(None, row(0.0), 0.0, false);
        assert!(!felt);
        // Moved by nobody: silent.
        (wheel, _) = rolled(Some(wheel), row(30.0), 1.0, false);
        assert!(!rolled(Some(wheel), row(40.0), 1.01, false).1);
        // A finger, then the way it runs on, slower and slower.
        (wheel, _) = rolled(Some(wheel), row(30.0), 2.0, true);
        let (mut pos, mut speed, mut now, mut ticks) = (30.0, 9.0, 2.0, 0);
        while speed > 0.05 {
            (pos, speed, now) = (pos + speed, speed * 0.95, now + 1.0 / 60.0);
            let (next, felt) = rolled(Some(wheel), row(pos), now, false);
            (wheel, ticks) = (next, ticks + i32::from(felt));
        }
        assert_eq!(ticks, row(pos).0 - 3, "every row");
        // It rests; what moves it then is no finger. A jump to the top right after a touch is none either.
        assert!(!rolled(Some(wheel), row(0.0), now + 1.0, false).1);
        let far = rolled(Some(wheel), row(9000.0), now + 0.01, false);
        assert!(!far.1);
    }

    /// A knob under one finger is felt while another holds a button; what the button does as it comes up is not.
    #[test]
    fn a_held_button_mutes_nobody_else() {
        let button = Id::new("button");
        let held = Pressed {
            button,
            down: 1.0,
            up: None,
        };
        assert!(held.covers(Kind::Tick, 1.0, false), "the press itself");
        assert!(!held.covers(Kind::Tick, 1.5, false) && !held.covers(Kind::On, 1.5, false));
        assert!(held.covers(Kind::Confirm, 2.0, true));
        let up = Pressed {
            up: Some(2.0),
            ..held
        };
        assert!(up.covers(Kind::Confirm, 2.1, false) && up.covers(Kind::Tick, 2.0, false));
        assert!(!up.covers(Kind::Tick, 2.1, false) && !up.covers(Kind::Confirm, 2.2, false));
        assert!(!up.covers(Kind::Key, 2.0, true), "a key is always felt");
    }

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
