//! Android 剪贴板文本：通过 `ClipboardManager` 读取主剪贴内容，或写入纯文本 `ClipData`。

use jni::objects::{JObject, JString};
use jni::refs::Reference;
use jni::{Env, JValue, jni_sig, jni_str};

use super::with_activity;

pub(crate) fn clipboard_text() -> Option<String> {
    with_activity(|env, activity| {
        let Some(manager) = clipboard(env, activity)? else {
            return Ok(None);
        };
        let clip = env
            .call_method(
                &manager,
                jni_str!("getPrimaryClip"),
                jni_sig!("()Landroid/content/ClipData;"),
                &[],
            )?
            .l()?;
        if clip.is_null()
            || env.call_method(&clip, jni_str!("getItemCount"), jni_sig!("()I"), &[])?.i()? == 0
        {
            return Ok(None);
        }
        let item = env.call_method(
            &clip,
            jni_str!("getItemAt"),
            jni_sig!("(I)Landroid/content/ClipData$Item;"),
            &[JValue::Int(0)],
        )?;
        let text = env
            .call_method(
                &item.l()?,
                jni_str!("coerceToText"),
                jni_sig!("(Landroid/content/Context;)Ljava/lang/CharSequence;"),
                &[JValue::Object(activity)],
            )?
            .l()?;
        if text.is_null() {
            return Ok(None);
        }
        let text = env.call_method(
            &text,
            jni_str!("toString"),
            jni_sig!("()Ljava/lang/String;"),
            &[],
        )?;
        let text = env.cast_local::<JString>(text.l()?)?;
        Ok(Some(text.try_to_string(env)?))
    })
    .flatten()
}

pub(crate) fn set_clipboard_text(text: &str) {
    with_activity(|env, activity| {
        let Some(manager) = clipboard(env, activity)? else {
            return Ok(());
        };
        let label = JObject::from(env.new_string("")?);
        let text = JObject::from(env.new_string(text)?);
        let clip = env.call_static_method(
            jni_str!("android/content/ClipData"),
            jni_str!("newPlainText"),
            jni_sig!(
                "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Landroid/content/ClipData;"
            ),
            &[JValue::Object(&label), JValue::Object(&text)],
        )?;
        env.call_method(
            &manager,
            jni_str!("setPrimaryClip"),
            jni_sig!("(Landroid/content/ClipData;)V"),
            &[JValue::Object(&clip.l()?)],
        )?;
        Ok(())
    });
}

fn clipboard<'local>(
    env: &mut Env<'local>,
    activity: &JObject<'_>,
) -> jni::errors::Result<Option<JObject<'local>>> {
    let name = JObject::from(env.new_string("clipboard")?);
    let manager = env
        .call_method(
            activity,
            jni_str!("getSystemService"),
            jni_sig!("(Ljava/lang/String;)Ljava/lang/Object;"),
            &[JValue::Object(&name)],
        )?
        .l()?;
    Ok((!manager.is_null()).then_some(manager))
}
