// Quest Drop — clean-room Rust Android app
// Copyright (c) 2026 RaggedyBlueBox
// SPDX-License-Identifier: MIT
//
// Core data model: a Room holds the sender, the partner and the
// missions ("quests") sent to them. v0.1 has no server and no account:
// rooms persist as local JSON on the device, keyed by pairing code.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// The eight mission types offered by the quest creator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum QuestType {
    Errands,
    Fitness,
    Driving,
    Shopping,
    Food,
    Dates,
    Gifts,
    Home,
}

impl QuestType {
    /// All eight types, in the order shown in the creator.
    pub const ALL: [QuestType; 8] = [
        QuestType::Errands,
        QuestType::Fitness,
        QuestType::Driving,
        QuestType::Shopping,
        QuestType::Food,
        QuestType::Dates,
        QuestType::Gifts,
        QuestType::Home,
    ];

    pub fn label(self) -> &'static str {
        match self {
            QuestType::Errands => "Errands",
            QuestType::Fitness => "Fitness",
            QuestType::Driving => "Driving",
            QuestType::Shopping => "Shopping",
            QuestType::Food => "Food",
            QuestType::Dates => "Dates",
            QuestType::Gifts => "Gifts",
            QuestType::Home => "Home",
        }
    }

    /// Index of this type in ALL — the UI draws its icon as native
    /// Slint shapes keyed by this index (see TypeIcon in ui/app.slint).
    /// v0.2.1: the old unicode glyphs are gone. The Slint font lacks
    /// most of them (they rendered as tofu boxes in the Ramus test),
    /// so no UI string may contain a non-ASCII glyph any more.
    /// ASCII-only is enforced by `icon_labels_are_ascii` below.
    pub fn icon_index(self) -> i32 {
        QuestType::ALL.iter().position(|t| *t == self).unwrap_or(0) as i32
    }
}

/// Reward tier: 1, 2 or 3 hearts. More hearts = bigger reward.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Reward {
    One,
    Two,
    Three,
}

impl Reward {
    pub const ALL: [Reward; 3] = [Reward::One, Reward::Two, Reward::Three];

    pub fn hearts(self) -> u8 {
        match self {
            Reward::One => 1,
            Reward::Two => 2,
            Reward::Three => 3,
        }
    }

    pub fn from_hearts(n: u8) -> Option<Reward> {
        match n {
            1 => Some(Reward::One),
            2 => Some(Reward::Two),
            3 => Some(Reward::Three),
            _ => None,
        }
    }

    /// ASCII only, e.g. "1 heart" / "3 hearts". v0.2.1: the old
    /// "♥" display rendered as tofu boxes in the Slint font, so
    /// hearts are now drawn Slint shapes in the UI and text uses
    /// plain ASCII words everywhere.
    pub fn display(self) -> String {
        let n = self.hearts();
        if n == 1 {
            "1 heart".to_string()
        } else {
            format!("{n} hearts")
        }
    }
}

/// v0.3.31 lightweight: quest ids are opaque strings
/// (tombstone/merge keys), so format 16 OsRng bytes as a
/// version-4 UUID string instead of linking the uuid crate.
/// Same shape as before, existing ids untouched.
fn new_quest_id() -> String {
    use aes_gcm::aead::rand_core::RngCore;
    use aes_gcm::aead::OsRng;
    let mut b = [0u8; 16];
    OsRng.fill_bytes(&mut b);
    b[6] = (b[6] & 0x0f) | 0x40;
    b[8] = (b[8] & 0x3f) | 0x80;
    format!(
        "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7], b[8], b[9], b[10], b[11], b[12],
        b[13], b[14], b[15]
    )
}

/// One mission ("quest") sent to the partner.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Mission {
    pub id: String,
    pub title: String,
    pub details: String,
    pub quest_type: QuestType,
    pub reward_hearts: u8,
    /// Human-readable place label, e.g. "1491 Lincoln Terrace".
    pub location_label: Option<String>,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub created_at: DateTime<Utc>,
    /// Always true once shared in v0.1 (missions are sent on share).
    pub sent: bool,
    /// True once the partner marks the quest done. v0.2.1 feature:
    /// done quests earn their hearts. Serde default keeps old
    /// saved rooms (which have no `done` field) loading as not done.
    #[serde(default)]
    pub done: bool,
    /// Last edit (done toggle) for live-link merge (v0.3.28):
    /// when both people edit the same pin, the newer stamp
    /// wins. Serde default keeps old rooms loading.
    #[serde(default)]
    pub updated_at: Option<DateTime<Utc>>,
}

impl Mission {
    pub fn new(
        title: String,
        details: String,
        quest_type: QuestType,
        reward: Reward,
        location_label: Option<String>,
        lat: Option<f64>,
        lon: Option<f64>,
    ) -> Mission {
        Mission {
            id: new_quest_id(),
            title,
            details,
            quest_type,
            reward_hearts: reward.hearts(),
            location_label,
            lat,
            lon,
            created_at: Utc::now(),
            sent: true,
            done: false,
            updated_at: None,
        }
    }

    /// Toggle completion. Returns the new state.
    pub fn toggle_done(&mut self) -> bool {
        self.done = !self.done;
        self.updated_at = Some(Utc::now());
        self.done
    }

    pub fn has_pin(&self) -> bool {
        self.lat.is_some() && self.lon.is_some()
    }
}

/// A quest room: one sender, one partner, and their missions.
/// Identified by its pairing code, e.g. `DROP-AAAA-AAAA-AAAA`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Room {
    pub code: String,
    pub sender_name: String,
    pub partner_name: String,
    /// Local file path of the sender's profile photo, if one was picked.
    /// v0.1 stores the path only; nothing is uploaded anywhere.
    pub partner_photo_path: Option<String>,
    pub missions: Vec<Mission>,
    pub created_at: DateTime<Utc>,
}

impl Room {
    pub fn new(code: String, sender_name: String, partner_name: String) -> Room {
        Room {
            code,
            sender_name,
            partner_name,
            partner_photo_path: None,
            missions: Vec::new(),
            created_at: Utc::now(),
        }
    }

    /// "Sender & Partner - Room loaded" banner line used on rejoin.
    /// ASCII hyphen, not a middle dot (v0.2.1 tofu sweep).
    /// v0.3.11: spaces around the & — the 0.3.10 Ramus test caught
    /// "Test Sender&Test Partner" reading as one run-on name.
    pub fn banner(&self) -> String {
        format!("{} & {} - Room loaded", self.sender_name, self.partner_name)
    }

    /// How many missions are marked done (v0.2.1 progress view).
    pub fn done_count(&self) -> usize {
        self.missions.iter().filter(|m| m.done).count()
    }

    /// Hearts earned: the reward hearts of every done mission.
    pub fn hearts_earned(&self) -> u32 {
        self.missions
            .iter()
            .filter(|m| m.done)
            .map(|m| m.reward_hearts as u32)
            .sum()
    }

    /// "2 of 5 done - 4 hearts earned" (or the empty-room line).
    pub fn progress_text(&self) -> String {
        if self.missions.is_empty() {
            return "No quests sent yet".to_string();
        }
        format!(
            "{} of {} done - {} hearts earned",
            self.done_count(),
            self.missions.len(),
            self.hearts_earned()
        )
    }

    /// Toggle a mission's done flag by id. Returns the new state,
    /// or None when no mission with that id exists.
    pub fn toggle_done(&mut self, id: &str) -> Option<bool> {
        self.missions.iter_mut().find(|m| m.id == id).map(|m| m.toggle_done())
    }

    /// Delete a mission by id. Returns true when one was removed.
    /// v0.2.2: extracted so the delete path is unit-tested, not
    /// only wired in the UI callback.
    pub fn delete_mission(&mut self, id: &str) -> bool {
        let before = self.missions.len();
        self.missions.retain(|m| m.id != id);
        self.missions.len() < before
    }
}

/// Which required fields are missing, in form order. v0.3.6:
/// the 0.3.5 Ramus test showed SHARE failing with the generic
/// "Please fill out this field." while the screenshots proved a
/// focus-scroll mis-tap had left PARTNER'S NAME empty — the
/// validator was CORRECT, but the error never said WHICH field,
/// and it stayed on screen after the field was filled, so the
/// tester could not tell whether the next tap had even run.
/// The validator reads the live values at tap time (see
/// bridge.rs build_shared_room); this helper names the missing
/// ones so the UI can say exactly what is missing and highlight
/// the field. `pin` is Some((lat, lon)) when a pin is on the map.
pub fn missing_fields(
    sender_name: &str,
    partner_name: &str,
    title: &str,
    pin: Option<(f64, f64)>,
) -> Vec<&'static str> {
    let mut missing = Vec::new();
    if sender_name.trim().is_empty() {
        missing.push("sender");
    }
    if partner_name.trim().is_empty() {
        missing.push("partner");
    }
    if title.trim().is_empty() {
        missing.push("title");
    }
    if pin.is_none() {
        missing.push("pin");
    }
    missing
}

/// The specific share error for one missing field (the first
/// missing field, in form order, is what the UI shows).
pub fn missing_field_message(field: &str) -> &'static str {
    match field {
        "sender" => "Add your name to share.",
        "partner" => "Add your partner's name to share.",
        "title" => "Add a quest to share.",
        "pin" => "Drop a pin on the map to share.",
        _ => "Please fill out this field.",
    }
}

/// Validate a quest before sharing. Returns the list of problems;
/// empty means the quest can be shared.
///
/// v0.3.6: one specific message per missing field, in form order
/// (the old version collapsed sender/partner/title into one
/// generic "Please fill out this field." and gave the pin a
/// separate message — neither said which field was missing).
pub fn validate_quest(
    sender_name: &str,
    partner_name: &str,
    title: &str,
    pin: Option<(f64, f64)>,
) -> Vec<String> {
    missing_fields(sender_name, partner_name, title, pin)
        .into_iter()
        .map(|f| missing_field_message(f).to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validation_requires_names_title_and_pin() {
        assert!(!validate_quest("", "Jay", "Coffee", Some((25.0, -80.0))).is_empty());
        assert!(!validate_quest("Lucia", "", "Coffee", Some((25.0, -80.0))).is_empty());
        assert!(!validate_quest("Lucia", "Jay", "", Some((25.0, -80.0))).is_empty());
        // Missing pin is its own problem, even when everything else is filled.
        let problems = validate_quest("Lucia", "Jay", "Coffee", None);
        assert_eq!(problems.len(), 1);
        assert!(problems[0].contains("Drop a pin on the map"));
    }

    #[test]
    fn validation_names_the_missing_field() {
        // v0.3.6: the error must say WHICH field is missing, so a
        // tester (or the user) is never left guessing — the 0.3.5
        // generic error hid an empty partner field.
        assert_eq!(missing_fields("", "Jay", "Coffee", Some((25.0, -80.0))), vec!["sender"]);
        assert_eq!(missing_fields("Lucia", "", "Coffee", Some((25.0, -80.0))), vec!["partner"]);
        assert_eq!(missing_fields("Lucia", "Jay", "", Some((25.0, -80.0))), vec!["title"]);
        assert_eq!(missing_fields("Lucia", "Jay", "Coffee", None), vec!["pin"]);
        assert!(missing_fields("Lucia", "Jay", "Coffee", Some((25.79, -80.13))).is_empty());
        assert_eq!(missing_field_message("partner"), "Add your partner's name to share.");
        assert_eq!(missing_field_message("pin"), "Drop a pin on the map to share.");
        // Whitespace-only counts as empty.
        assert_eq!(missing_fields("   ", "Jay", "Coffee", Some((25.0, -80.0))), vec!["sender"]);
    }

    #[test]
    fn validation_passes_when_complete() {
        assert!(validate_quest("Lucia", "Jay", "Coffee", Some((25.79, -80.13))).is_empty());
    }

    #[test]
    fn reward_display_is_hearts() {
        assert_eq!(Reward::One.display(), "1 heart");
        assert_eq!(Reward::Three.display(), "3 hearts");
        assert_eq!(Reward::from_hearts(2), Some(Reward::Two));
        assert_eq!(Reward::from_hearts(9), None);
    }

    #[test]
    fn room_banner_format() {
        let room = Room::new("DROP-AAAA-AAAA-AAAA".into(), "Lucia".into(), "Jay".into());
        assert_eq!(room.banner(), "Lucia & Jay - Room loaded");
    }

    #[test]
    fn icon_labels_are_ascii() {
        // v0.2.1 tofu sweep: every user-facing label / icon key
        // must be plain ASCII, so the Slint font can render it.
        for t in QuestType::ALL {
            assert!(t.label().is_ascii(), "type label must be ASCII: {}", t.label());
            assert_eq!(t.icon_index(), QuestType::ALL.iter().position(|x| *x == t).unwrap() as i32);
        }
        for r in Reward::ALL {
            assert!(r.display().is_ascii(), "reward display must be ASCII: {}", r.display());
        }
        let room = Room::new("DROP-AAAA-AAAA-AAAA".into(), "Lucia".into(), "Jay".into());
        assert!(room.banner().is_ascii());
    }

    #[test]
    fn done_toggle_and_progress() {
        // v0.2.1: mark a quest done, earn its hearts, track progress.
        let mut room = Room::new("DROP-AAAA-AAAA-AAAA".into(), "Lucia".into(), "Jay".into());
        assert_eq!(room.progress_text(), "No quests sent yet");
        let mut m1 = Mission::new("Coffee".into(), "".into(), QuestType::Food, Reward::One, None, None, None);
        let mut m2 = Mission::new("Date night".into(), "".into(), QuestType::Dates, Reward::Three, None, None, None);
        assert!(!m1.done && !m2.done);
        room.missions.push(m1.clone());
        room.missions.push(m2.clone());
        assert_eq!(room.done_count(), 0);
        assert_eq!(room.hearts_earned(), 0);
        assert_eq!(room.progress_text(), "0 of 2 done - 0 hearts earned");
        // Toggle the first mission done by id.
        let id = room.missions[0].id.clone();
        assert_eq!(room.toggle_done(&id), Some(true));
        assert_eq!(room.done_count(), 1);
        assert_eq!(room.hearts_earned(), 1);
        assert_eq!(room.progress_text(), "1 of 2 done - 1 hearts earned");
        // Toggle again undoes it; unknown id returns None.
        assert_eq!(room.toggle_done(&id), Some(false));
        assert_eq!(room.hearts_earned(), 0);
        assert_eq!(room.toggle_done("no-such-id"), None);
        // Old saved rooms without a `done` field load as not done.
        let old_json = r#"{"id":"x","title":"Coffee","details":"","quest_type":"Food","reward_hearts":1,"location_label":null,"lat":null,"lon":null,"created_at":"2026-12-09T00:00:00Z","sent":true}"#;
        let old: Mission = serde_json::from_str(old_json).unwrap();
        assert!(!old.done);
        // And the new field round-trips.
        m1.done = true;
        m2.done = true;
        let json = serde_json::to_string(&m1).unwrap();
        assert!(json.contains("\"done\":true"));
        let back: Mission = serde_json::from_str(&json).unwrap();
        assert!(back.done);
    }

    #[test]
    fn delete_mission_removes_only_that_id() {
        // v0.2.2: delete was only wired in the UI callback in
        // 0.2.1 — now the path itself is tested.
        let mut room = Room::new("DROP-AAAA-AAAA-AAAA".into(), "Lucia".into(), "Jay".into());
        let m1 = Mission::new("Coffee".into(), "".into(), QuestType::Food, Reward::One, None, None, None);
        let m2 = Mission::new("Date night".into(), "".into(), QuestType::Dates, Reward::Three, None, None, None);
        let id1 = m1.id.clone();
        room.missions.push(m1);
        room.missions.push(m2);
        assert!(!room.delete_mission("no-such-id"));
        assert_eq!(room.missions.len(), 2);
        assert!(room.delete_mission(&id1));
        assert_eq!(room.missions.len(), 1);
        assert_eq!(room.missions[0].title, "Date night");
        assert!(!room.delete_mission(&id1));
    }

    #[test]
    fn mission_has_pin_only_with_coordinates() {
        let m = Mission::new("Coffee".into(), "".into(), QuestType::Food, Reward::One, None, None, None);
        assert!(!m.has_pin());
        let m2 = Mission::new(
            "Coffee".into(),
            "".into(),
            QuestType::Food,
            Reward::One,
            Some("Cafe".into()),
            Some(25.79),
            Some(-80.13),
        );
        assert!(m2.has_pin());
    }
}
