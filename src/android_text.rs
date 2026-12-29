//! Standard Android text editor for NativeActivity, whose winit backend has no composed-text events.

#[cfg(any(target_os = "android", test))]
use eframe::egui::{Context, Id};

#[cfg(any(target_os = "android", test))]
#[derive(Default)]
struct Editor {
    serial: u64,
    active: Option<(u64, Id, Context)>,
    result: Option<Option<String>>,
    /// The text of an inline editor ([`edit`]) as typed and the letter its cursor is before, until the
    /// field takes them.
    live: Option<(String, usize)>,
    /// The field the inline editor types into, in points, and since when.
    #[cfg(target_os = "android")]
    field: Option<(eframe::egui::Rect, std::time::Instant)>,
    #[cfg(target_os = "android")]
    last_focus: Option<Id>,
    #[cfg(target_os = "android")]
    enter: Option<Id>,
    #[cfg(target_os = "android")]
    seen: bool,
}

#[cfg(any(target_os = "android", test))]
impl Editor {
    fn start(&mut self, field: Id, ctx: &Context) -> u64 {
        self.serial += 1;
        self.active = Some((self.serial, field, ctx.clone()));
        self.result = None;
        self.live = None;
        #[cfg(target_os = "android")]
        {
            self.seen = true;
        }
        self.serial
    }

    fn complete(&mut self, serial: u64, text: Option<String>) {
        if let Some((current, _, ctx)) = &self.active
            && *current == serial
        {
            self.result = Some(text);
            ctx.request_repaint();
        }
    }

    /// The inline editor of request `serial` reports its text.
    #[cfg(target_os = "android")]
    fn live(&mut self, serial: u64, text: String, cursor: usize) {
        if let Some((current, _, ctx)) = &self.active
            && *current == serial
        {
            self.live = Some((text, cursor));
            ctx.request_repaint();
        }
    }

    fn take(&mut self, field: Id) -> Option<Option<String>> {
        if self.active.as_ref().is_some_and(|(_, id, _)| *id == field) {
            let result = self.result.take()?;
            self.active = None;
            Some(result)
        } else {
            None
        }
    }

    fn cancel(&mut self) -> Option<u64> {
        self.result = None;
        #[cfg(target_os = "android")]
        {
            self.enter = None;
        }
        self.active.take().map(|(serial, _, _)| serial)
    }
}

#[cfg(target_os = "android")]
use eframe::egui::{Event, Key, Modifiers, Response};
#[cfg(target_os = "android")]
use std::sync::Mutex;
#[cfg(target_os = "android")]
static EDITOR: Mutex<Editor> = Mutex::new(Editor {
    serial: 0,
    active: None,
    result: None,
    live: None,
    field: None,
    last_focus: None,
    enter: None,
    seen: false,
});

#[cfg(target_os = "android")]
fn cancel_dialog(serial: u64) {
    let _ = crate::android::with_activity(|env, activity| {
        env.call_method(
            activity,
            "cancelTextEdit",
            "(J)V",
            &[jni::objects::JValue::Long(serial as i64)],
        )?;
        Ok(())
    });
}

#[cfg(target_os = "android")]
pub fn reset() {
    let serial = {
        let mut editor = EDITOR.lock().unwrap();
        editor.last_focus = None;
        editor.cancel()
    };
    if let Some(serial) = serial {
        cancel_dialog(serial);
    }
}

#[cfg(target_os = "android")]
pub fn begin_frame(ctx: &Context) {
    let mut editor = EDITOR.lock().unwrap();
    editor.seen = false;
    if ctx.input(|i| i.focused)
        && let Some(field) = editor.enter.take()
        && ctx.memory(|m| m.has_focus(field))
    {
        ctx.input_mut(|i| {
            i.events.push(Event::Key {
                key: Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            })
        });
    }
}

/// How much of the screen the keyboard takes, in pixels, as the activity's editor window sees it; 0: it is not there, or
/// the phone does not say.
#[cfg(target_os = "android")]
static KEYBOARD: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);

/// Whether the text fields type inline ([`edit`]); off: in a dialog of Android's (the setting `Classic text input
/// dialog`).
#[cfg(target_os = "android")]
static LIVE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

#[cfg(target_os = "android")]
pub fn set_live(on: bool) {
    LIVE.store(on, std::sync::atomic::Ordering::Relaxed);
}

#[cfg(not(target_os = "android"))]
pub fn set_live(_: bool) {}

/// Call after each text field is drawn, before its changed/Enter handling: the keyboard types straight into the field,
/// which follows every letter at once (the activity's invisible editor, `editTextLive`); with `Classic text input dialog`
/// on, in a dialog over the app.
#[cfg(target_os = "android")]
pub fn edit(response: &mut Response, value: &mut String, limit: usize) {
    let live = LIVE.load(std::sync::atomic::Ordering::Relaxed);
    edit_with(response, value, limit, live);
}

/// The text came from the phone's keyboard: egui's own cursor goes where the typing is, before letter `at` (it stayed at
/// the start otherwise).
#[cfg(target_os = "android")]
fn put_cursor(ctx: &Context, id: Id, text: &str, at: usize) {
    use eframe::egui::text::{CCursor, CCursorRange};
    use eframe::egui::text_edit::TextEditState;
    let mut state = TextEditState::load(ctx, id).unwrap_or_default();
    let at = CCursor::new(at.min(text.chars().count()));
    state.cursor.set_char_range(Some(CCursorRange::one(at)));
    state.store(ctx, id);
}

/// The inline editor of request `serial` types where the field `id` has its cursor, over what is selected there.
#[cfg(target_os = "android")]
fn follow_cursor(ctx: &Context, id: Id, serial: u64) {
    use eframe::egui::text_edit::TextEditState;
    let Some(range) = TextEditState::load(ctx, id).and_then(|s| s.cursor.char_range()) else {
        return;
    };
    let [from, to] = range.sorted_cursors().map(|c| c.index as i32);
    let _ = crate::android::with_activity(|env, activity| {
        use jni::objects::JValue;
        env.call_method(
            activity,
            "selectText",
            "(JII)V",
            &[
                JValue::Long(serial as i64),
                JValue::Int(from),
                JValue::Int(to),
            ],
        )?;
        Ok(())
    });
}

#[cfg(target_os = "android")]
fn edit_with(response: &mut Response, value: &mut String, limit: usize, live: bool) {
    let ctx = response.ctx.clone();
    let focused = ctx.memory(|m| m.has_focus(response.id));
    let mut editor = EDITOR.lock().unwrap();
    if editor
        .active
        .as_ref()
        .is_some_and(|(_, id, _)| *id == response.id)
    {
        editor.seen = focused;
        if live {
            let since = editor.field.map_or_else(std::time::Instant::now, |f| f.1);
            editor.field = Some((response.rect, since));
        }
        let typed = editor.live.take().filter(|_| focused);
        if let Some((text, cursor)) = typed {
            *value = text.chars().take(limit).collect();
            put_cursor(&response.ctx, response.id, value, cursor);
            response.mark_changed();
            response.ctx.request_repaint();
        } else if live && focused && (response.clicked() || response.dragged()) {
            // A tap into the text: the typing goes on there.
            let serial = editor.active.as_ref().map(|a| a.0);
            serial.inspect(|serial| follow_cursor(&ctx, response.id, *serial));
        }
        if focused && let Some(result) = editor.take(response.id) {
            if let Some(text) = result {
                *value = text.chars().take(limit).collect();
                response.mark_changed();
                editor.enter = Some(response.id);
                response.ctx.request_repaint();
            } else if live {
                // The keyboard was put away: what was typed stays, and the field is left.
                response.ctx.memory_mut(|m| m.surrender_focus(response.id));
            }
            return;
        }
    }
    if !response.enabled()
        || !focused
        || editor.active.is_some()
        || !(response.clicked() || editor.last_focus != Some(response.id))
    {
        return;
    }
    editor.last_focus = Some(response.id);
    let serial = editor.start(response.id, &ctx);
    drop(editor);
    let result = crate::android::with_activity(|env, activity| {
        // The app thread stays attached to the VM, so release this local reference after every dialog call.
        let text = env.auto_local(env.new_string(value.as_str())?);
        env.call_method(
            activity,
            if live { "editTextLive" } else { "editText" },
            "(JLjava/lang/String;Z)V",
            &[
                jni::objects::JValue::Long(serial as i64),
                jni::objects::JValue::Object(text.as_ref()),
                jni::objects::JValue::Bool(0),
            ],
        )?;
        Ok(())
    });
    if let Err(err) = result {
        eprintln!("Could not open text editor: {err}");
        EDITOR.lock().unwrap().complete(serial, None);
    } else if live {
        follow_cursor(&ctx, response.id, serial);
    }
}

#[cfg(target_os = "android")]
pub fn end_frame(ctx: &Context) {
    // The native dialog owns the IME; eframe must not open a second keyboard on NativeActivity's surface.
    ctx.output_mut(|o| o.ime = None);
    let serial = {
        let mut editor = EDITOR.lock().unwrap();
        if editor.last_focus != ctx.memory(|m| m.focused()) {
            editor.last_focus = None;
        }
        if editor.active.is_some() && !editor.seen {
            editor.cancel()
        } else {
            None
        }
    };
    if let Some(serial) = serial {
        cancel_dialog(serial);
    }
    lift(ctx);
}

/// A phone that does not say how tall its keyboard is gets this long to, then it is taken for this share of the screen,
/// upright and lying.
#[cfg(target_os = "android")]
const UNSAID: (std::time::Duration, [f32; 2]) =
    (std::time::Duration::from_millis(500), [0.44, 0.58]);

/// Moves the app up while the keyboard would cover the field it types into, and back down after.
#[cfg(target_os = "android")]
fn lift(ctx: &Context) {
    let field = {
        let mut editor = EDITOR.lock().unwrap();
        if editor.active.is_none() {
            editor.field = None;
        }
        editor.field
    };
    let screen = ctx.content_rect();
    let up = field.map_or(0.0, |(field, since)| {
        let said = KEYBOARD.load(std::sync::atomic::Ordering::Relaxed);
        let keyboard = match said {
            0 if since.elapsed() < UNSAID.0 => {
                ctx.request_repaint_after(UNSAID.0);
                0.0
            }
            0 => screen.height() * UNSAID.1[usize::from(screen.width() > screen.height())],
            px => px as f32 / ctx.pixels_per_point(),
        };
        lift_for(field, screen, keyboard)
    });
    let now = ctx.animate_value_with_time(Id::new("keyboard lift"), up, 0.15);
    raise(ctx, now);
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_daijro_honeydew_HoneydewActivity_onKeyboard(
    _: jni::JNIEnv<'_>,
    _: jni::objects::JClass<'_>,
    height: jni::sys::jint,
) {
    KEYBOARD.store(height.max(0), std::sync::atomic::Ordering::Relaxed);
    if let Ok(editor) = EDITOR.lock()
        && let Some((_, _, ctx)) = &editor.active
    {
        ctx.request_repaint();
    }
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_daijro_honeydew_HoneydewActivity_onTextResult(
    mut env: jni::JNIEnv<'_>,
    _: jni::objects::JClass<'_>,
    serial: jni::sys::jlong,
    text: jni::objects::JString<'_>,
    accepted: jni::sys::jboolean,
) {
    let text = (accepted != 0)
        .then(|| env.get_string(&text).ok().map(String::from))
        .flatten();
    if let Ok(mut editor) = EDITOR.lock() {
        editor.complete(serial as u64, text);
    }
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_daijro_honeydew_HoneydewActivity_onTextLive(
    mut env: jni::JNIEnv<'_>,
    _: jni::objects::JClass<'_>,
    serial: jni::sys::jlong,
    text: jni::objects::JString<'_>,
    cursor: jni::sys::jint,
) {
    if let Ok(text) = env.get_string(&text).map(String::from)
        && let Ok(mut editor) = EDITOR.lock()
    {
        editor.live(serial as u64, text, cursor.max(0) as usize);
    }
}

#[cfg(not(target_os = "android"))]
pub fn edit(_: &mut eframe::egui::Response, _: &mut String, _: usize) {}

/// How far a `screen` goes up so that `field` stands clear of a keyboard `keyboard` tall at its foot; never so far that
/// the field leaves at the top.
#[cfg(any(target_os = "android", test))]
fn lift_for(field: eframe::egui::Rect, screen: eframe::egui::Rect, keyboard: f32) -> f32 {
    /// The room left between the two.
    const CLEAR: f32 = 16.0;
    let covered = field.bottom() + CLEAR - (screen.bottom() - keyboard);
    let room = (field.top() - CLEAR - screen.top()).max(0.0);
    covered.clamp(0.0, room)
}

#[cfg(any(target_os = "android", test))]
fn raised_id() -> Id {
    Id::new("raised by the keyboard")
}

/// Everything this frame drew stands `up` points higher. Call it last in the frame.
#[cfg(any(target_os = "android", test))]
fn raise(ctx: &Context, up: f32) {
    use eframe::egui::{LayerId, emath::TSTransform, vec2};
    let before = ctx.data_mut(|d| std::mem::replace(d.get_temp_mut_or_default(raised_id()), up));
    if up != before {
        ctx.request_repaint();
    }
    if up == 0.0 {
        return;
    }
    let mut layers: Vec<LayerId> = ctx.memory(|m| m.layer_ids().collect());
    if !layers.contains(&LayerId::background()) {
        layers.push(LayerId::background());
    }
    for layer in layers {
        ctx.transform_layer_shapes(layer, TSTransform::from_translation(vec2(0.0, -up)));
    }
}

/// The fingers of `raw` where the app has what they touch: it was drawn higher ([`raise`]). Before egui reads its input.
#[cfg(any(target_os = "android", test))]
pub fn lower_input(ctx: &Context, raw: &mut eframe::egui::RawInput) {
    use eframe::egui::Event;
    let up: f32 = ctx.data(|d| d.get_temp(raised_id())).unwrap_or(0.0);
    if up == 0.0 {
        return;
    }
    for event in &mut raw.events {
        match event {
            Event::PointerMoved(pos)
            | Event::PointerButton { pos, .. }
            | Event::Touch { pos, .. } => pos.y += up,
            _ => {}
        }
    }
}

/// Whether a dialog's text field takes the focus back whenever nothing has it, so that typing goes there: on the
/// desktop. On a phone a tap elsewhere drops the field and its keyboard (Android's text editor) until the field is
/// tapped again, and the dialog stays: focus put back would bring the keyboard straight back.
pub const REFOCUS: bool = cfg!(not(mobile));

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{self, Rect, pos2, vec2};

    /// A field at the foot of the screen goes up over the keyboard, one at the top stays; and none leaves the screen.
    #[test]
    fn a_field_stands_clear_of_the_keyboard() {
        let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(400.0, 900.0));
        let field = |y| Rect::from_min_size(pos2(20.0, y), vec2(300.0, 40.0));
        assert_eq!(lift_for(field(100.0), screen, 380.0), 0.0);
        assert_eq!(lift_for(field(700.0), screen, 0.0), 0.0);
        assert_eq!(lift_for(field(700.0), screen, 380.0), 236.0);
        // A keyboard that takes nearly all: the field at the top edge.
        assert_eq!(lift_for(field(300.0), screen, 850.0), 284.0);
    }

    /// What was drawn higher is hit where it is seen.
    #[test]
    fn a_tap_reaches_what_the_keyboard_raised() {
        let ctx = Context::default();
        let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(400.0, 900.0));
        let key = Rect::from_min_size(pos2(20.0, 700.0), vec2(100.0, 40.0));
        let frame = |events: Vec<egui::Event>| {
            let mut raw = egui::RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            };
            lower_input(&ctx, &mut raw);
            let mut clicked = false;
            let out = ctx.run(raw, |ctx| {
                egui::Area::new(Id::new("a sheet"))
                    .fixed_pos(pos2(0.0, 0.0))
                    .constrain(false)
                    .fade_in(false)
                    .show(ctx, |ui| {
                        let r = ui.interact(key, Id::new("key"), egui::Sense::click());
                        clicked = r.clicked();
                        ui.painter().rect_filled(key, 0.0, egui::Color32::RED);
                    });
                raise(ctx, 236.0);
            });
            let drawn = (out.shapes.iter()).find_map(|s| match &s.shape {
                egui::Shape::Rect(r) if r.fill == egui::Color32::RED => Some(r.rect),
                _ => None,
            });
            (clicked, drawn)
        };
        for _ in 0..3 {
            frame(vec![]);
        }
        let seen = frame(vec![]).1.expect("drawn");
        assert_eq!(seen, key.translate(vec2(0.0, -236.0)));
        let button = |pressed| egui::Event::PointerButton {
            pos: seen.center(),
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        frame(vec![egui::Event::PointerMoved(seen.center()), button(true)]);
        assert!(frame(vec![button(false)]).0);
    }

    #[test]
    fn unicode_results_only_reach_their_request_and_cancel_never_changes_a_field() {
        let mut editor = Editor::default();
        let ctx = Context::default();
        let a = Id::new("song");
        let b = Id::new("channel");
        let old = editor.start(a, &ctx);
        editor.cancel();
        let current = editor.start(b, &ctx);
        editor.complete(old, Some("stale".into()));
        assert!(editor.take(b).is_none());
        editor.complete(current, Some("鍵盤 🎹 café".into()));
        assert!(editor.take(a).is_none());
        assert_eq!(editor.take(b), Some(Some("鍵盤 🎹 café".into())));
        let cancelled = editor.start(a, &ctx);
        editor.complete(cancelled, None);
        assert_eq!(editor.take(a), Some(None));
        assert!(editor.take(a).is_none());
    }
}
