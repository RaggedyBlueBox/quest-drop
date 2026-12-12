// Quest Drop — clean-room Rust Android app
// Copyright (c) 2026 RaggedyBlueBox
// SPDX-License-Identifier: MIT
//
// Local persistence (v0.2): rooms are saved as JSON on the device,
// one file per room, keyed by pairing code. No account, no server.
// Server sync is a future option, not a v0.2 dependency.
//
// v0.2.0 fix (Ramus, Dec 9, 2026): v0.1.2 saved to the relative path
// `quest-drop-data`, and on Android the process working directory is
// the read-only root, so saving failed with
// "Read-only file system (os error 30)" and sharing was unusable.
// On Android the data directory is now the app's private internal
// storage (AndroidApp.internal_data_path(), set by android_main in
// lib.rs), which is always writable and needs no permission.
// On desktop / in tests the directory is $QUEST_DROP_DATA_DIR when
// set, otherwise a `quest-drop-data` folder in the current directory.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::models::Room;

/// Set by android_main() on Android, from
/// `AndroidApp.internal_data_path()`. Never set on desktop.
static ANDROID_DATA_DIR: OnceLock<PathBuf> = OnceLock::new();

/// Called once at startup on Android. Later calls are ignored.
pub fn set_android_data_dir(path: PathBuf) {
    let _ = ANDROID_DATA_DIR.set(path);
}

/// The directory rooms are saved in. Absolute on Android.
pub fn default_data_dir() -> PathBuf {
    if let Some(dir) = ANDROID_DATA_DIR.get() {
        return dir.join("quest-drop-data");
    }
    if let Ok(dir) = std::env::var("QUEST_DROP_DATA_DIR") {
        if !dir.is_empty() {
            return PathBuf::from(dir);
        }
    }
    PathBuf::from("quest-drop-data")
}

/// Serialise a room to its JSON form.
pub fn room_to_json(room: &Room) -> Result<String, String> {
    serde_json::to_string_pretty(room).map_err(|e| e.to_string())
}

/// Parse a room back from JSON.
pub fn room_from_json(json: &str) -> Result<Room, String> {
    serde_json::from_str(json).map_err(|e| e.to_string())
}

/// File name for a room, e.g. `room-DROP-AAAA-AAAA-AAAA.json`.
pub fn room_file_name(code: &str) -> String {
    format!("room-{}.json", code.replace(' ', "-"))
}

pub fn room_file_path(dir: &Path, code: &str) -> PathBuf {
    dir.join(room_file_name(code))
}

/// Save a room to `dir`. Creates the directory if needed.
pub fn save_room(dir: &Path, room: &Room) -> Result<PathBuf, String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let path = room_file_path(dir, &room.code);
    std::fs::write(&path, room_to_json(room)?).map_err(|e| e.to_string())?;
    Ok(path)
}

/// Load a room by pairing code. `Ok(None)` = well-formed code, no
/// saved room yet (e.g. a code from another device in v0.2).
pub fn load_room(dir: &Path, code: &str) -> Result<Option<Room>, String> {
    let path = room_file_path(dir, code);
    if !path.exists() {
        return Ok(None);
    }
    let json = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
    Ok(Some(room_from_json(&json)?))
}

/// Delete a saved room.
pub fn delete_room(dir: &Path, code: &str) -> Result<(), String> {
    let path = room_file_path(dir, code);
    if path.exists() {
        std::fs::remove_file(&path).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Mission, QuestType, Reward};
    use crate::room::create_room;

    #[test]
    fn json_round_trip() {
        let mut room = create_room("Lucia", "Jay");
        room.missions.push(Mission::new(
            "Buy her flowers".into(),
            "Pick up a bouquet.".into(),
            QuestType::Gifts,
            Reward::Two,
            None,
            None,
            None,
        ));
        let json = room_to_json(&room).unwrap();
        let back = room_from_json(&json).unwrap();
        assert_eq!(back.code, room.code);
        assert_eq!(back.missions.len(), 1);
        assert_eq!(back.missions[0].title, "Buy her flowers");
    }

    #[test]
    fn file_save_load_round_trip() {
        let dir = std::env::temp_dir().join("quest-drop-test-storage");
        let _ = std::fs::remove_dir_all(&dir);
        let room = create_room("Lucia", "Jay");
        let path = save_room(&dir, &room).unwrap();
        assert!(path.exists());
        let loaded = load_room(&dir, &room.code).unwrap().expect("room loads");
        assert_eq!(loaded.code, room.code);
        assert_eq!(loaded.sender_name, "Lucia");
        assert!(load_room(&dir, "DROP-AAAA-AAAA-AAAA").unwrap().is_none());
        delete_room(&dir, &room.code).unwrap();
        assert!(load_room(&dir, &room.code).unwrap().is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn android_data_dir_is_absolute_and_wins() {
        // Simulate what android_main() does: point storage at an
        // absolute app-private directory, then save/load through it.
        // (OnceLock is process-wide, so this test uses its own dir
        // and only asserts the shape, not a second set.)
        let dir = std::env::temp_dir().join("quest-drop-test-android-dir");
        let _ = std::fs::remove_dir_all(&dir);
        set_android_data_dir(dir.clone());
        let resolved = default_data_dir();
        assert!(resolved.is_absolute(), "Android data dir must be absolute, got {resolved:?}");
        assert!(resolved.starts_with(&dir), "resolved {resolved:?} should be under {dir:?}");
        let room = create_room("Lucia", "Jay");
        let path = save_room(&resolved, &room).expect("save under Android data dir");
        assert!(path.exists());
        let loaded = load_room(&resolved, &room.code).unwrap().expect("room loads");
        assert_eq!(loaded.sender_name, "Lucia");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
