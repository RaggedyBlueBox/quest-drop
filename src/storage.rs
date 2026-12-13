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

/// One saved session for the history list (v0.3.28): a room
/// the user can resume, like an AI chat in the history. The
/// room file is the session; removing every pin deletes the
/// file, so a reset session leaves history on its own.
#[derive(Debug, Clone, PartialEq)]
pub struct SessionSummary {
    pub code: String,
    pub sender_name: String,
    pub partner_name: String,
    pub pin_count: usize,
    pub quest_count: usize,
    pub last_activity: chrono::DateTime<chrono::Utc>,
}

impl SessionSummary {
    pub fn title(&self) -> String {
        format!("{} & {}", self.sender_name, self.partner_name)
    }
    pub fn meta(&self) -> String {
        let pins = if self.pin_count == 1 { "1 pin".to_string() } else { format!("{} pins", self.pin_count) };
        format!(
            "{pins} - {}",
            self.last_activity.format("%b %d, %Y %I:%M %p")
        )
    }
}

/// Every saved session in `dir`, most recent activity first.
/// Corrupt or partial files are skipped, never fatal. Starts
/// clean for a real user: no seeded or test sessions ship in
/// the app, history is only rooms this device saved.
pub fn list_sessions(dir: &Path) -> Vec<SessionSummary> {
    let mut sessions = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return sessions;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.starts_with("room-") || !name.ends_with(".json") {
            continue;
        }
        let Ok(json) = std::fs::read_to_string(entry.path()) else {
            continue;
        };
        let Ok(room) = room_from_json(&json) else {
            continue;
        };
        let last_activity = room
            .missions
            .iter()
            .map(|m| m.updated_at.unwrap_or(m.created_at))
            .max()
            .unwrap_or(room.created_at);
        sessions.push(SessionSummary {
            code: room.code.clone(),
            sender_name: room.sender_name.clone(),
            partner_name: room.partner_name.clone(),
            pin_count: room.missions.iter().filter(|m| m.has_pin()).count(),
            quest_count: room.missions.len(),
            last_activity,
        });
    }
    sessions.sort_by(|a, b| b.last_activity.cmp(&a.last_activity));
    sessions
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
    fn sessions_history_resume_and_reset() {
        // v0.3.28: two sessions saved, both listed; resuming
        // the first keeps its pins; starting a new session
        // leaves the old one resumable; deleting every pin
        // (room file removed) removes only that session.
        use crate::models::{QuestType, Reward};
        let dir = std::env::temp_dir().join("quest-drop-test-sessions");
        let _ = std::fs::remove_dir_all(&dir);
        assert!(list_sessions(&dir).is_empty(), "history starts clean");
        let mut first = create_room("Lucia", "Jay");
        first.missions.push(Mission::new(
            "Flowers".into(), "".into(), QuestType::Gifts, Reward::Two,
            None, Some(25.79), Some(-80.13),
        ));
        save_room(&dir, &first).unwrap();
        let mut second = create_room("Lucia", "Sam");
        second.missions.push(Mission::new(
            "Coffee".into(), "".into(), QuestType::Food, Reward::One,
            None, Some(25.8), Some(-80.12),
        ));
        second.missions.push(Mission::new(
            "Walk".into(), "".into(), QuestType::Fitness, Reward::One,
            None, Some(25.81), Some(-80.11),
        ));
        save_room(&dir, &second).unwrap();
        let sessions = list_sessions(&dir);
        assert_eq!(sessions.len(), 2);
        // Resume the first: pins intact.
        let resumed = load_room(&dir, &first.code).unwrap().expect("first resumes");
        assert_eq!(resumed.missions.len(), 1);
        assert!(resumed.missions[0].has_pin());
        // Reset of the second session removes only it.
        delete_room(&dir, &second.code).unwrap();
        let sessions = list_sessions(&dir);
        assert_eq!(sessions.len(), 1);
        assert_eq!(sessions[0].code, first.code);
        assert_eq!(sessions[0].pin_count, 1);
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
