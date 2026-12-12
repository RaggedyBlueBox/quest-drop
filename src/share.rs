// Quest Drop — clean-room Rust Android app
// Copyright (c) 2026 RaggedyBlueBox
// SPDX-License-Identifier: MIT
//
// Share links. Deliberate fix over the original web app, whose direct
// link was buggy and opened with "Invalid link.":
// a Quest Drop share link embeds the whole room payload (base64url
// JSON) in the fragment, so opening the link actually restores the
// room — no server round-trip needed in v0.1.
//
// Link shape (v0.3.26):
// `https://raggedybluebox.github.io/quest-drop/#<base64url JSON>`
//
// Why https now: the v0.3.25 questdrop:// link routed straight to
// the app, but Google Messages does not linkify custom schemes, so
// a partner receiving one by text could not tap it. The copied
// link is therefore an https link to the hosted page in this repo
// (gh-pages branch, published under RaggedyBlueBox with approval).
// Messaging apps linkify it; the page decodes the fragment locally
// (fragments are never sent to the host, so no quest data reaches
// GitHub or any server), renders the quests, and its button opens
// questdrop://r#<same payload> in the app. The page is noindex and
// makes zero external requests: anyone with the full link can open
// it whenever it was created, and there is no listing of quests
// anywhere. Old questdrop://r#... (v0.3.25) and
// https://questdrop.app/r#... (pre-0.3.25) links still decode.

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use serde::{Deserialize, Serialize};

use crate::models::Room;

pub const SHARE_BASE_URL: &str = "https://raggedybluebox.github.io/quest-drop/";
/// The in-app link the hosted page's button opens; also the copied
/// link shape in v0.3.25. Still accepted when pasted/opened.
pub const APP_SHARE_BASE_URL: &str = "questdrop://r";
/// Pre-0.3.25 link base; still accepted when pasted/opened.
pub const LEGACY_SHARE_BASE_URL: &str = "https://questdrop.app/r";

/// The payload carried in a share link: the full room, versioned so
/// future app versions can migrate old links instead of rejecting them.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SharePayload {
    pub v: u8,
    pub room: Room,
}

impl SharePayload {
    pub fn new(room: Room) -> SharePayload {
        SharePayload { v: 1, room }
    }
}

/// Encode a room into a shareable link.
pub fn encode_share_link(room: &Room) -> String {
    let payload = SharePayload::new(room.clone());
    let json = serde_json::to_string(&payload).unwrap_or_default();
    let encoded = URL_SAFE_NO_PAD.encode(json.as_bytes());
    format!("{SHARE_BASE_URL}#{encoded}")
}

/// Decode a share link (or a bare payload) back into a room.
/// Accepts the hosted https link (with or without the trailing
/// slash), questdrop://r#..., legacy https://questdrop.app/r#...,
/// or just the fragment after `#`. A URI with some other
/// scheme/host/path is rejected instead of blindly decoded.
pub fn decode_share_link(link: &str) -> Result<Room, String> {
    let link = link.trim();
    if let Some((base, _)) = link.split_once('#') {
        if base.contains("://")
            && base != SHARE_BASE_URL
            && base != SHARE_BASE_URL.trim_end_matches('/')
            && base != APP_SHARE_BASE_URL
            && base != LEGACY_SHARE_BASE_URL
        {
            return Err("Invalid link.".to_string());
        }
    }
    let fragment = link.split('#').next_back().unwrap_or(link);
    if fragment.is_empty() {
        return Err("Invalid link.".to_string());
    }
    let bytes = URL_SAFE_NO_PAD
        .decode(fragment.trim())
        .map_err(|_| "Invalid link.".to_string())?;
    let payload: SharePayload =
        serde_json::from_slice(&bytes).map_err(|_| "Invalid link.".to_string())?;
    if payload.v != 1 {
        return Err("This link was made by a newer version of Quest Drop.".to_string());
    }
    Ok(payload.room)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Mission, QuestType, Reward};
    use crate::room::create_room;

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
    fn share_link_round_trips() {
        let room = sample_room();
        let link = encode_share_link(&room);
        assert!(link.starts_with("https://raggedybluebox.github.io/quest-drop/#"));
        // Fragment-only chars: no '+' '/' '=' that would break a URL.
        let frag = link.split('#').next_back().unwrap();
        assert!(!frag.contains('+') && !frag.contains('/') && !frag.contains('='));
        let decoded = decode_share_link(&link).expect("link decodes");
        assert_eq!(decoded.code, room.code);
        assert_eq!(decoded.sender_name, "Lucia");
        assert_eq!(decoded.partner_name, "Jay");
        assert_eq!(decoded.missions.len(), 1);
        assert_eq!(decoded.missions[0].title, "Get her coffee");
        assert_eq!(decoded.missions[0].reward_hearts, 1);
    }

    #[test]
    fn app_scheme_link_still_decodes() {
        // Links copied from 0.3.25 (and the hosted page's
        // open-in-app button) must keep working.
        let room = sample_room();
        let link = encode_share_link(&room);
        let app = link.replacen(SHARE_BASE_URL, APP_SHARE_BASE_URL, 1);
        let decoded = decode_share_link(&app).expect("app link decodes");
        assert_eq!(decoded.code, room.code);
        assert_eq!(decoded.missions.len(), 1);
        // Hosted link without the trailing slash also decodes.
        let no_slash = link.replacen("quest-drop/#", "quest-drop#", 1);
        assert_eq!(decode_share_link(&no_slash).expect("no-slash decodes").code, room.code);
    }

    #[test]
    fn legacy_https_link_still_decodes() {
        // Links copied from 0.3.24 and earlier must keep working.
        let room = sample_room();
        let link = encode_share_link(&room);
        let legacy = link.replacen(SHARE_BASE_URL, LEGACY_SHARE_BASE_URL, 1);
        let decoded = decode_share_link(&legacy).expect("legacy link decodes");
        assert_eq!(decoded.code, room.code);
        assert_eq!(decoded.missions.len(), 1);
    }

    #[test]
    fn foreign_uri_with_payload_fragment_is_rejected() {
        let room = sample_room();
        let link = encode_share_link(&room);
        let frag = link.split('#').next_back().unwrap();
        assert_eq!(
            decode_share_link(&format!("https://example.com/r#{frag}")).unwrap_err(),
            "Invalid link."
        );
        assert_eq!(
            decode_share_link(&format!("questdrop://evil#{frag}")).unwrap_err(),
            "Invalid link."
        );
    }

    #[test]
    fn bad_links_fail_with_invalid_link() {
        assert_eq!(decode_share_link("https://questdrop.app/r#").unwrap_err(), "Invalid link.");
        assert_eq!(decode_share_link("not-a-link").unwrap_err(), "Invalid link.");
        assert_eq!(decode_share_link("").unwrap_err(), "Invalid link.");
    }
}
