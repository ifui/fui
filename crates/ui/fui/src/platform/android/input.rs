//! Android 文本输入与系统返回键：JNI 文本事件回调、按键映射、事件队列与唤醒，输入法开关/重启及返回键处理标记。

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use jni::objects::{JClass, JString};
use jni::sys::jint;
use jni::{Env, NativeMethod, jni_sig, jni_str, native_method};

use super::{APP, call_activity_flag, fui_activity, wake, with_activity};
use crate::input::Key;
use crate::platform::TextEvent;

static TEXT_ACTIVE: AtomicBool = AtomicBool::new(false);

/// Text input not yet delivered.
static TEXT_EVENTS: Mutex<Vec<TextEvent>> = Mutex::new(Vec::new());

/// Implements `FuiInputConnection.textEvent(int, String)`.
#[allow(deprecated)] // the macro calls the deprecated `fetch_update`
const TEXT_EVENT: NativeMethod = native_method! {
    static fn text_event(kind: jint, text: JString) -> (),
};

/// Implements `FuiActivity.backEvent()`.
#[allow(deprecated)] // the macro calls the deprecated `fetch_update`
const BACK_EVENT: NativeMethod = native_method! {
    static fn back_event() -> (),
};

/// Queues text input from the input method.
fn text_event<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    kind: jint,
    text: JString<'local>,
) -> jni::errors::Result<()> {
    let text = if text.is_null() {
        String::new()
    } else {
        text.try_to_string(env)?
    };
    let event = match kind {
        0 => TextEvent::Commit(text),
        1 => TextEvent::Preedit(text, None),
        2 => TextEvent::Key(Key::Backspace),
        3 => TextEvent::Key(Key::Enter),
        4 => match Key::named(&text) {
            Some(key) => TextEvent::Key(key),
            None => return Ok(()),
        },
        _ => return Ok(()),
    };
    if TEXT_ACTIVE.load(Ordering::Relaxed) {
        queue_text_event(event);
    }
    Ok(())
}

/// Queues an event for the next frame and wakes the event loop.
fn queue_text_event(event: TextEvent) {
    TEXT_EVENTS.lock().unwrap_or_else(|e| e.into_inner()).push(event);
    wake();
}

/// Queues Escape for a system back press.
fn back_event<'local>(_env: &mut Env<'local>, _class: JClass<'local>) -> jni::errors::Result<()> {
    queue_text_event(TextEvent::Key(Key::Escape));
    Ok(())
}

pub(crate) fn text_pending() -> bool {
    !TEXT_EVENTS.lock().unwrap_or_else(|e| e.into_inner()).is_empty()
}

pub(crate) fn take_text_events() -> Vec<TextEvent> {
    std::mem::take(&mut *TEXT_EVENTS.lock().unwrap_or_else(|e| e.into_inner()))
}

/// With `FuiActivity`, starts or ends text input by focus (restarting if `switched`) and returns
/// true.
pub(crate) fn sync_text_input(focused: bool, switched: bool) -> bool {
    if !fui_activity() {
        return false;
    }
    if TEXT_ACTIVE.swap(focused, Ordering::Relaxed) != focused {
        if !focused {
            take_text_events();
        }
        set_text_input(focused);
    } else if switched {
        take_text_events();
        with_activity(|env, activity| {
            env.call_method(activity, jni_str!("restartTextInput"), jni_sig!("()V"), &[])?;
            Ok(())
        });
    }
    true
}

/// Starts input and shows the keyboard, or ends and hides it.
fn set_text_input(on: bool) {
    call_activity_flag(jni_str!("setTextInput"), on);
}

pub(crate) fn show_keyboard() {
    if fui_activity() {
        set_text_input(true);
    } else if let Some(app) = APP.get() {
        app.show_soft_input(false);
    }
}

/// Has system back press Escape while FUI has a popup or dialog that Escape closes; otherwise it
/// goes on to the system, which leaves the app.
pub(crate) fn set_back_handled(handled: bool) {
    if fui_activity() {
        call_activity_flag(jni_str!("setBackHandled"), handled);
    }
}
