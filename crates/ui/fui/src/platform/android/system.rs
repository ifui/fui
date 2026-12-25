//! Android 系统界面：窗口内边距（系统栏/刘海/输入法）、系统栏图标外观、深色模式判断与字体缩放，以及 `FuiActivity` 推送的内边距缓存。

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use jni::objects::JClass;
use jni::sys::jint;
use jni::{Env, JValue, NativeMethod, jni_sig, jni_str, native_method};

use super::{call_activity_flag, fui_activity, wake, with_configuration, with_window};

/// Light status and navigation bar flags of `WindowInsetsController` (dark icons).
const LIGHT_BARS: i32 = 0x8 | 0x10;

/// The latest insets that `FuiActivity` pushed, in physical pixels: left, top, right, bottom.
static INSETS: Mutex<Option<[i32; 4]>> = Mutex::new(None);

/// `INSETS` changed since the last `take_insets_changed`.
static INSETS_DIRTY: AtomicBool = AtomicBool::new(false);

/// Implements `FuiActivity.insetsChanged(int, int, int, int)`.
#[allow(deprecated)] // the macro calls the deprecated `fetch_update`
const INSETS_CHANGED: NativeMethod = native_method! {
    static fn insets_changed(left: jint, top: jint, right: jint, bottom: jint) -> (),
};

/// Keeps the insets `FuiActivity` pushed and wakes the event loop if they changed.
fn insets_changed<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    left: jint,
    top: jint,
    right: jint,
    bottom: jint,
) -> jni::errors::Result<()> {
    let sides = Some([left, top, right, bottom]);
    let mut insets = INSETS.lock().unwrap_or_else(|e| e.into_inner());
    if *insets != sides {
        *insets = sides;
        INSETS_DIRTY.store(true, Ordering::Release);
        drop(insets);
        wake();
    }
    Ok(())
}

/// Returns whether the insets changed since the last call.
pub(crate) fn take_insets_changed() -> bool {
    INSETS_DIRTY.swap(false, Ordering::AcqRel)
}

/// Night mode bits of `Configuration.uiMode`.
const UI_MODE_NIGHT_MASK: i32 = 0x30;

const UI_MODE_NIGHT_YES: i32 = 0x20;

pub(crate) fn night_mode() -> bool {
    with_configuration(|env, config| {
        let mode = env.get_field(config, jni_str!("uiMode"), jni_sig!(jint))?.i()?;
        Ok(mode & UI_MODE_NIGHT_MASK == UI_MODE_NIGHT_YES)
    })
    .unwrap_or(false)
}

/// The font size as a scale: `Configuration.fontScale`, 1 when unknown.
pub(crate) fn font_scale() -> f32 {
    with_configuration(|env, config| {
        env.get_field(config, jni_str!("fontScale"), jni_sig!(jfloat))?.f()
    })
    .unwrap_or(1.0)
}

/// Insets covered by system bars, cutouts and keyboard, in physical pixels: left, top, right,
/// bottom. `None` before Android 11 (API 30), which does not force drawing under the bars.
pub(crate) fn insets() -> Option<[i32; 4]> {
    if fui_activity() {
        return *INSETS.lock().unwrap_or_else(|e| e.into_inner());
    }
    with_window(|env, window| {
        let view = env.call_method(
            window,
            jni_str!("getDecorView"),
            jni_sig!("()Landroid/view/View;"),
            &[],
        )?;
        let insets = env
            .call_method(
                &view.l()?,
                jni_str!("getRootWindowInsets"),
                jni_sig!("()Landroid/view/WindowInsets;"),
                &[],
            )?
            .l()?;
        if insets.is_null() {
            return Ok(None);
        }
        let class = jni_str!("android/view/WindowInsets$Type");
        let mut types = 0;
        for name in [
            jni_str!("systemBars"),
            jni_str!("displayCutout"),
            jni_str!("ime"),
        ] {
            types |= env.call_static_method(class, name, jni_sig!("()I"), &[])?.i()?;
        }
        let edges = env
            .call_method(
                &insets,
                jni_str!("getInsets"),
                jni_sig!("(I)Landroid/graphics/Insets;"),
                &[JValue::Int(types)],
            )?
            .l()?;
        let mut sides = [0; 4];
        for (side, name) in sides.iter_mut().zip([
            jni_str!("left"),
            jni_str!("top"),
            jni_str!("right"),
            jni_str!("bottom"),
        ]) {
            *side = env.get_field(&edges, name, jni_sig!(jint))?.i()?;
        }
        Ok(Some(sides))
    })
    .flatten()
}

/// Light themes get dark system bar icons. Requires Android 11 (API 30).
pub(crate) fn set_bar_appearance(dark: bool) {
    // `FuiActivity` runs the call on the UI thread, where Android requires it.
    if fui_activity() {
        call_activity_flag(jni_str!("setBarAppearance"), dark);
        return;
    }
    with_window(|env, window| {
        let controller = env
            .call_method(
                window,
                jni_str!("getInsetsController"),
                jni_sig!("()Landroid/view/WindowInsetsController;"),
                &[],
            )?
            .l()?;
        if controller.is_null() {
            return Ok(());
        }
        let appearance = if dark { 0 } else { LIGHT_BARS };
        env.call_method(
            &controller,
            jni_str!("setSystemBarsAppearance"),
            jni_sig!("(II)V"),
            &[JValue::Int(appearance), JValue::Int(LIGHT_BARS)],
        )?;
        Ok(())
    });
}
