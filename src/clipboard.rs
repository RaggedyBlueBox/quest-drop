// Quest Drop — real clipboard copy (v0.3.23)
// Copyright (c) 2026 RaggedyBlueBox
// SPDX-License-Identifier: MIT
//
// What was wrong before: `on_copy_link` copied NOTHING. It only
// re-set `share_link`/`share_code` and showed the toast "Quest link
// is shown above - long-press to copy it." — and long-press selection
// could not work anyway, because the vendored backend patch disables
// the Android cursor handles (the selection UI). So the link was
// never actually on the clipboard, and Yaro was right that it was
// "not coded right".
//
// Now: copy goes through the REAL Android clipboard —
// ClipboardManager.setPrimaryClip(ClipData.newPlainText(...)) via
// JNI on the native activity — copying the FULL string from the
// underlying room data, never from a truncated display label.
// On desktop the same entry point tries the OS clipboard
// (xclip / wl-copy / pbcopy) and always records the text, so
// tests can assert the full string was handed over.
// Returns true when the OS clipboard accepted the text.

use crate::cache::record_copied;

/// Copy `text` to the system clipboard. Returns true on success.
pub fn copy_text(text: &str) -> bool {
    // Record first: the test hook proves the FULL string was
    // handed over, even where the OS clipboard is unavailable.
    record_copied(text);
    #[cfg(target_os = "android")]
    {
        copy_text_android(text)
    }
    #[cfg(not(target_os = "android"))]
    {
        copy_text_desktop(text)
    }
}

#[cfg(target_os = "android")]
fn copy_text_android(text: &str) -> bool {
    use ndk_context::android_context;

    // Attach the current thread to the JVM. ndk-context is
    // initialized by android-activity at startup (init.rs:285),
    // so android_context() is valid from any thread we spawn.
    // jni 0.22's attach_current_thread is callback-based: the
    // closure runs with &mut Env and its Result is returned.
    let ctx = android_context();
    // jni 0.22's from_raw is unsafe and returns the JavaVM
    // directly (no Result); a null vm pointer means no JVM.
    let vm_ptr: *mut jni::sys::JavaVM = ctx.vm().cast();
    if vm_ptr.is_null() {
        return false;
    }
    let vm = unsafe { jni::JavaVM::from_raw(vm_ptr) };
    // ndk-context 0.1.1 calls it context(), not activity():
    // a handle to android.content.Context (in practice the
    // NativeActivity). getSystemService works on any Context.
    let activity = ctx.context().cast();
    let text = text.to_string();
    vm.attach_current_thread(|env| copy_via_jni(env, activity, &text))
        .unwrap_or(false)
}

#[cfg(target_os = "android")]
fn copy_via_jni(
    env: &mut jni::Env,
    activity: *mut std::ffi::c_void,
    text: &str,
) -> Result<bool, jni::errors::Error> {
    use jni::objects::{JObject, JValue};

    // jni 0.22's JObject::from_raw takes the Env as well.
    let activity = unsafe { JObject::from_raw(env, activity as *mut jni::sys::_jobject) };
    // jni 0.22 wants parsed signatures, not raw strings:
    // RuntimeMethodSignature::from_str + .method_signature().
    let get_service_sig = jni::signature::RuntimeMethodSignature::from_str(
        "(Ljava/lang/String;)Ljava/lang/Object;",
    )?;
    let new_plain_text_sig = jni::signature::RuntimeMethodSignature::from_str(
        "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Landroid/content/ClipData;",
    )?;
    let set_clip_sig =
        jni::signature::RuntimeMethodSignature::from_str("(Landroid/content/ClipData;)V")?;
    // ClipboardManager mgr = activity.getSystemService(CLIPBOARD_SERVICE)
    let service_name = env.new_string("clipboard")?;
    let mgr = env
        .call_method(
            &activity,
            jni::jni_str!("getSystemService"),
            get_service_sig.method_signature(),
            &[JValue::Object(service_name.as_ref())],
        )?
        .l()?;
    // ClipData clip = ClipData.newPlainText("Quest Drop", text)
    let label = env.new_string("Quest Drop")?;
    let jtext = env.new_string(text)?;
    let clip = env
        .call_static_method(
            jni::jni_str!("android/content/ClipData"),
            jni::jni_str!("newPlainText"),
            new_plain_text_sig.method_signature(),
            &[JValue::Object(label.as_ref()), JValue::Object(jtext.as_ref())],
        )?
        .l()?;
    // mgr.setPrimaryClip(clip)
    env.call_method(
        &mgr,
        jni::jni_str!("setPrimaryClip"),
        set_clip_sig.method_signature(),
        &[JValue::Object(&clip)],
    )?;
    Ok(true)
}

#[cfg(not(target_os = "android"))]
fn copy_text_desktop(text: &str) -> bool {
    use std::io::Write;
    use std::process::{Command, Stdio};

    // Try the platform clipboard tools in order; the first that
    // exists and accepts the text wins.
    let attempts: [(&str, &[&str]); 3] = [
        ("xclip", &["-selection", "clipboard"]),
        ("wl-copy", &[]),
        ("pbcopy", &[]),
    ];
    for (prog, args) in attempts {
        if let Ok(mut child) = Command::new(prog)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            if let Some(mut stdin) = child.stdin.take() {
                if stdin.write_all(text.as_bytes()).is_err() {
                    continue;
                }
            }
            if child.wait().map(|s| s.success()).unwrap_or(false) {
                return true;
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cache::last_copied;
    use crate::share::encode_share_link;
    use crate::models::{Mission, QuestType, Reward};
    use crate::room::create_room;

    // Both tests write the shared LAST_COPIED record — run
    // them one at a time or they race each other's assertion.
    static TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[test]
    fn copy_records_the_full_share_link() {
        let _g = TEST_LOCK.lock().unwrap();
        let mut room = create_room("Lucia", "Jay");
        room.missions.push(Mission::new(
            "Get her coffee".into(),
            "Grab her usual coffee and drop it off.".into(),
            QuestType::Food,
            Reward::One,
            Some("Cafe".into()),
            Some(25.79),
            Some(-80.13),
        ));
        let link = encode_share_link(&room);
        // The link is long (base64 payload) — the old code only
        // ever showed its beginning. The clipboard must get ALL
        // of it, byte for byte.
        assert!(link.len() > 100);
        copy_text(&link);
        assert_eq!(last_copied().as_deref(), Some(link.as_str()));
    }

    #[test]
    fn copy_records_the_full_pairing_code() {
        let _g = TEST_LOCK.lock().unwrap();
        let room = create_room("Lucia", "Jay");
        assert!(room.code.starts_with("DROP-"));
        copy_text(&room.code);
        assert_eq!(last_copied().as_deref(), Some(room.code.as_str()));
    }
}
