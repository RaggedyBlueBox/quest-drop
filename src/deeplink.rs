// Quest Drop — clean-room Rust Android app
// Copyright (c) 2026 RaggedyBlueBox
// SPDX-License-Identifier: MIT
//
// Incoming share-link handling (v0.3.25). Yaro opened a share link
// on his real phone and it went nowhere: the manifest had a VIEW
// filter but nothing ever read the intent. Now QuestDropActivity
// (a NativeActivity subclass) stores the latest intent via
// setIntent() in onCreate/onNewIntent, and Rust reads
// activity.getIntent().getDataString() through JNI — once at
// launch and then polled by the bridge, because android-activity
// 0.6 has no NewIntent event. The URI is decoded with the normal
// share decoder and the room loads exactly like OPEN LINK.

use crate::models::Room;
use crate::share::decode_share_link;

/// Turn an incoming intent URI into a room, if it is a share link.
/// Returns None for a normal launcher start (no data URI) and for
/// anything that is not a valid Quest Drop share link.
pub fn room_from_intent_uri(uri: Option<&str>) -> Option<Room> {
    let uri = uri?.trim();
    if uri.is_empty() {
        return None;
    }
    decode_share_link(uri).ok()
}

/// The data URI of the activity's current intent, if any.
/// Android: JNI getIntent().getDataString() on the NativeActivity.
/// Desktop: QUESTDROP_OPEN_LINK env var, so the launch-time
/// link-loading path can be exercised in desktop checks.
pub fn current_intent_uri() -> Option<String> {
    #[cfg(target_os = "android")]
    {
        android_intent_uri()
    }
    #[cfg(not(target_os = "android"))]
    {
        std::env::var("QUESTDROP_OPEN_LINK").ok().filter(|v| !v.trim().is_empty())
    }
}

#[cfg(target_os = "android")]
fn android_intent_uri() -> Option<String> {
    // Same jni 0.22 pattern as clipboard.rs: callback-based attach,
    // parsed RuntimeMethodSignature, jni_str! names.
    let ctx = ndk_context::android_context();
    let vm_ptr: *mut jni::sys::JavaVM = ctx.vm().cast();
    if vm_ptr.is_null() {
        return None;
    }
    let vm = unsafe { jni::JavaVM::from_raw(vm_ptr) };
    let activity = ctx.context().cast();
    vm.attach_current_thread(|env| intent_uri_via_jni(env, activity))
        .ok()
        .flatten()
}

#[cfg(target_os = "android")]
fn intent_uri_via_jni(
    env: &mut jni::Env,
    activity: *mut std::ffi::c_void,
) -> Result<Option<String>, jni::errors::Error> {
    use jni::objects::JObject;
    let activity = unsafe { JObject::from_raw(env, activity as *mut jni::sys::_jobject) };
    let get_intent_sig =
        jni::signature::RuntimeMethodSignature::from_str("()Landroid/content/Intent;")?;
    let get_data_sig =
        jni::signature::RuntimeMethodSignature::from_str("()Ljava/lang/String;")?;
    // Intent intent = activity.getIntent() — kept current by
    // QuestDropActivity.setIntent() on create and on new intent.
    let intent = env
        .call_method(
            &activity,
            jni::jni_str!("getIntent"),
            get_intent_sig.method_signature(),
            &[],
        )?
        .l()?;
    if intent.is_null() {
        return Ok(None);
    }
    let data = env
        .call_method(
            &intent,
            jni::jni_str!("getDataString"),
            get_data_sig.method_signature(),
            &[],
        )?
        .l()?;
    if data.is_null() {
        return Ok(None);
    }
    let jstr = env.cast_local::<jni::objects::JString>(data)?;
    let s = jstr.try_to_string(env)?;
    if s.trim().is_empty() {
        Ok(None)
    } else {
        Ok(Some(s))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Mission, QuestType, Reward};
    use crate::room::create_room;
    use crate::share::{encode_share_link, APP_SHARE_BASE_URL, LEGACY_SHARE_BASE_URL, SHARE_BASE_URL};

    fn sample_room() -> Room {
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
        room
    }

    #[test]
    fn intent_uri_round_trips_to_room() {
        // The exact URI Android delivers when the hosted page's
        // button (or a v0.3.25 copied link) opens the app.
        let room = sample_room();
        let uri = encode_share_link(&room)
            .replacen(SHARE_BASE_URL, APP_SHARE_BASE_URL, 1);
        assert!(uri.starts_with("questdrop://r#"));
        let loaded = room_from_intent_uri(Some(&uri)).expect("room loads");
        assert_eq!(loaded.code, room.code);
        assert_eq!(loaded.sender_name, "Lucia");
        assert_eq!(loaded.missions.len(), 1);
        assert_eq!(loaded.missions[0].lat, Some(25.79));
    }

    #[test]
    fn legacy_https_intent_uri_round_trips_to_room() {
        let room = sample_room();
        let uri = encode_share_link(&room)
            .replacen(SHARE_BASE_URL, LEGACY_SHARE_BASE_URL, 1);
        let loaded = room_from_intent_uri(Some(&uri)).expect("room loads");
        assert_eq!(loaded.code, room.code);
    }

    #[test]
    fn launcher_start_and_garbage_load_nothing() {
        assert!(room_from_intent_uri(None).is_none());
        assert!(room_from_intent_uri(Some("")).is_none());
        assert!(room_from_intent_uri(Some("questdrop://r#nope")).is_none());
        assert!(room_from_intent_uri(Some("https://example.com/")).is_none());
    }
}
