//! Android features through JNI: insets, system bar icons, dark mode, clipboard and input method
//! support through the input view of `FuiActivity`; and frame callbacks through the NDK.
//!
//! 模块装配与 JNI 基础设施：持有 `AndroidApp`、`FuiActivity` 标记与唤醒回调，注册原生方法，并提供附着线程/访问配置与窗口的辅助；文本输入在 `input`，系统栏/外观/内边距在 `system`，剪贴板在 `clipboard`。

#![allow(unsafe_code)] // VM and activity from raw pointers

mod clipboard;
mod frame_clock;
mod input;
mod system;

pub(crate) use clipboard::{clipboard_text, set_clipboard_text};
pub(crate) use frame_clock::FrameClock;
pub(crate) use input::{
    set_back_handled, show_keyboard, sync_text_input, take_text_events, text_pending,
};
pub(crate) use system::{font_scale, insets, night_mode, set_bar_appearance, take_insets_changed};

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

use jni::objects::{JClass, JObject};
use jni::refs::Reference;
use jni::strings::JNIStr;
use jni::{Env, JValue, JavaVM, jni_sig, jni_str};

use winit::platform::android::activity::AndroidApp;

static APP: OnceLock<AndroidApp> = OnceLock::new();

/// The activity is `FuiActivity`: its input view hosts the input method, and it runs calls that
/// need the UI thread.
static FUI_ACTIVITY: AtomicBool = AtomicBool::new(false);

/// Wakes the event loop and draws the windows, for what the UI thread hands over. The loop ignores
/// the plain wake that `AndroidApp` offers while nothing else is pending.
static WAKE: Mutex<Option<Box<dyn Fn() + Send>>> = Mutex::new(None);

/// Returns whether the activity is `FuiActivity`.
pub(crate) fn fui_activity() -> bool {
    FUI_ACTIVITY.load(Ordering::Relaxed)
}

/// Stores the activity and registers the native methods of `FuiActivity`.
pub(crate) fn set_app(app: &AndroidApp) {
    let _ = APP.set(app.clone());
    FUI_ACTIVITY.store(register_natives(), Ordering::Relaxed);
}

/// Registers the native methods of the Java classes and returns whether the activity is
/// `FuiActivity`, not the plain `NativeActivity` even if its classes are in the app.
fn register_natives() -> bool {
    with_activity(|env, activity| {
        let loader = env
            .call_method(
                activity,
                jni_str!("getClassLoader"),
                jni_sig!("()Ljava/lang/ClassLoader;"),
                &[],
            )?
            .l()?;
        let activity_class = load_class(env, &loader, "dev.fui.FuiActivity")?;
        if !env.is_instance_of(activity, &activity_class)? {
            return Ok(false);
        }
        let class = load_class(env, &loader, "dev.fui.FuiInputConnection")?;
        // SAFETY: `native_method!` matches the signature; Java declares it static.
        unsafe { env.register_native_methods(&class, &[TEXT_EVENT]) }?;
        // SAFETY: `native_method!` matches `FuiActivity.backEvent()` and `insetsChanged`, which are static.
        unsafe { env.register_native_methods(&activity_class, &[BACK_EVENT, INSETS_CHANGED]) }?;
        // Pushes the insets from now on, starting with the current ones.
        env.call_method(activity, jni_str!("watchInsets"), jni_sig!("()V"), &[])?;
        Ok(true)
    })
    .unwrap_or(false)
}

/// Finds a class of the app through the activity's class loader.
fn load_class<'local>(
    env: &mut Env<'local>,
    loader: &JObject<'_>,
    name: &str,
) -> jni::errors::Result<JClass<'local>> {
    let name = JObject::from(env.new_string(name)?);
    let class = env.call_method(
        loader,
        jni_str!("loadClass"),
        jni_sig!("(Ljava/lang/String;)Ljava/lang/Class;"),
        &[JValue::Object(&name)],
    )?;
    env.cast_local::<JClass>(class.l()?)
}

/// Sets how the UI thread wakes the event loop; the latest event loop's.
pub(crate) fn set_wake(wake: impl Fn() + Send + 'static) {
    *WAKE.lock().unwrap_or_else(|e| e.into_inner()) = Some(Box::new(wake));
}

fn wake() {
    if let Some(wake) = &*WAKE.lock().unwrap_or_else(|e| e.into_inner()) {
        wake();
    }
}

/// Calls a `FuiActivity` method that takes a boolean.
pub(super) fn call_activity_flag(method: &JNIStr, on: bool) {
    with_activity(|env, activity| {
        env.call_method(activity, method, jni_sig!("(Z)V"), &[JValue::Bool(on)])?;
        Ok(())
    });
}

/// Calls `f` with the activity; `jni` clears Java exceptions and `None` is returned.
fn with_activity<T>(
    f: impl FnOnce(&mut Env<'_>, &JObject<'_>) -> jni::errors::Result<T>,
) -> Option<T> {
    let app = APP.get()?;
    // SAFETY: the VM pointer is valid for the life of the process.
    let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) };
    let result = vm.attach_current_thread(|env| {
        env.with_local_frame(8, |env| {
            // SAFETY: a global reference held by android-activity; `JObject` keeps it.
            let activity = unsafe { JObject::from_raw(env, app.activity_as_ptr().cast()) };
            f(env, &activity)
        })
    });
    result.ok()
}

/// Calls `f` with the activity's current `Configuration`.
fn with_configuration<T>(
    f: impl FnOnce(&mut Env<'_>, &JObject<'_>) -> jni::errors::Result<T>,
) -> Option<T> {
    with_activity(|env, activity| {
        let resources = env.call_method(
            activity,
            jni_str!("getResources"),
            jni_sig!("()Landroid/content/res/Resources;"),
            &[],
        )?;
        let config = env.call_method(
            &resources.l()?,
            jni_str!("getConfiguration"),
            jni_sig!("()Landroid/content/res/Configuration;"),
            &[],
        )?;
        f(env, &config.l()?)
    })
}

fn with_window<T>(
    f: impl FnOnce(&mut Env<'_>, &JObject<'_>) -> jni::errors::Result<T>,
) -> Option<T> {
    with_activity(|env, activity| {
        let window = env.call_method(
            activity,
            jni_str!("getWindow"),
            jni_sig!("()Landroid/view/Window;"),
            &[],
        )?;
        f(env, &window.l()?)
    })
}
