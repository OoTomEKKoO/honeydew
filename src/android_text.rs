//! Standard Android text editor for NativeActivity, whose winit backend has no composed-text events.

#[cfg(any(target_os = "android", test))]
use eframe::egui::{Context, Id};

#[cfg(any(target_os = "android", test))]
#[derive(Default)]
struct Editor {
    serial: u64,
    active: Option<(u64, Id, Context)>,
    result: Option<Option<String>>,
    /// The text of an inline editor ([`edit_inline`]) as typed, until the field takes it.
    live: Option<String>,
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
    fn live(&mut self, serial: u64, text: String) {
        if let Some((current, _, ctx)) = &self.active
            && *current == serial
        {
            self.live = Some(text);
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

/// Whether the browsers' search lines type inline ([`edit_inline`]); off: the text dialog of [`edit`] (the setting
/// `Classic text input dialog`).
#[cfg(target_os = "android")]
static LIVE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

#[cfg(target_os = "android")]
pub fn set_live(on: bool) {
    LIVE.store(on, std::sync::atomic::Ordering::Relaxed);
}

#[cfg(not(target_os = "android"))]
pub fn set_live(_: bool) {}

/// Call after each text field is drawn, before its changed/Enter handling.
#[cfg(target_os = "android")]
pub fn edit(response: &mut Response, value: &mut String, limit: usize) {
    edit_with(response, value, limit, false);
}

/// [`edit`] for a search line: the keyboard types straight into the line, which follows every letter at once (the
/// activity's invisible editor, `editTextLive`); with `Classic text input dialog` on, as [`edit`].
#[cfg(target_os = "android")]
pub fn edit_inline(response: &mut Response, value: &mut String, limit: usize) {
    let live = LIVE.load(std::sync::atomic::Ordering::Relaxed);
    edit_with(response, value, limit, live);
}

/// The text came from the phone's keyboard: egui's own cursor goes after it, where the typing is (it stayed at the
/// start otherwise).
#[cfg(target_os = "android")]
fn cursor_to_end(ctx: &Context, id: Id, text: &str) {
    use eframe::egui::text::{CCursor, CCursorRange};
    use eframe::egui::text_edit::TextEditState;
    let mut state = TextEditState::load(ctx, id).unwrap_or_default();
    let end = CCursor::new(text.chars().count());
    state.cursor.set_char_range(Some(CCursorRange::one(end)));
    state.store(ctx, id);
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
        if focused && let Some(text) = editor.live.take() {
            *value = text.chars().take(limit).collect();
            cursor_to_end(&response.ctx, response.id, value);
            response.mark_changed();
            response.ctx.request_repaint();
        }
        if focused && let Some(result) = editor.take(response.id) {
            if let Some(text) = result {
                *value = text.chars().take(limit).collect();
                cursor_to_end(&response.ctx, response.id, value);
                response.mark_changed();
                editor.enter = Some(response.id);
                response.ctx.request_repaint();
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
) {
    if let Ok(text) = env.get_string(&text).map(String::from)
        && let Ok(mut editor) = EDITOR.lock()
    {
        editor.live(serial as u64, text);
    }
}

#[cfg(not(target_os = "android"))]
pub fn edit(_: &mut eframe::egui::Response, _: &mut String, _: usize) {}

#[cfg(not(target_os = "android"))]
pub fn edit_inline(_: &mut eframe::egui::Response, _: &mut String, _: usize) {}

/// Whether a dialog's text field takes the focus back whenever nothing has it, so that typing goes there: on the
/// desktop. On a phone a tap elsewhere drops the field and its keyboard (Android's text editor) until the field is
/// tapped again, and the dialog stays: focus put back would bring the keyboard straight back.
pub const REFOCUS: bool = cfg!(not(mobile));

#[cfg(test)]
mod tests {
    use super::*;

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
