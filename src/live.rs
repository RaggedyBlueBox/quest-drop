// Quest Drop — clean-room Rust Android app
// Copyright (c) 2026 RaggedyBlueBox
// SPDX-License-Identifier: MIT
//
// Live links (v0.3.28). Yaro's model: the same share link
// updates live — a new pin shows up on that link for both
// people, both can add pins, and removing every pin deletes
// the room so the link dies and everything resets. The quest
// is not publicly accessible: it is a link between two people.
//
// How: the link fragment carries an unguessable room id and a
// 256-bit key (`#live1.<roomId>.<key>`). Browsers never send
// fragments to any server, so the key never leaves the two
// devices. The room JSON is encrypted with AES-256-GCM (the
// same construction the hosted page uses via WebCrypto) and
// only ciphertext is stored on the sync server (Cloudflare
// Worker + D1 on Yaro's free account, see server/DESIGN.md).
// The server can see room ids, sizes and timestamps; it
// cannot read names, quests or pin locations. Writes need a
// token derived from the key by HKDF; the server stores only
// its SHA-256, so knowing a room id is not enough to
// overwrite or delete a room — holding the full link is,
// which is exactly the two-people model.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

use aes_gcm::aead::{Aead, KeyInit, OsRng, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use chrono::{DateTime, Utc};
use hkdf::Hkdf;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::models::{Mission, Room};
use crate::share::{APP_SHARE_BASE_URL, LEGACY_SHARE_BASE_URL, SHARE_BASE_URL};

/// The live sync server (Cloudflare Worker on Yaro's account,
/// deployed Dec 12, 2026). Ciphertext only; see server/DESIGN.md.
pub const SYNC_ORIGIN: &str = "https://quest-drop-sync.raggedybluebox.workers.dev";

/// Sync origin, overridable for desktop checks only
/// (QUESTDROP_SYNC_ORIGIN). On Android the variable is never
/// set, so the real origin always applies.
pub fn sync_origin() -> String {
    std::env::var("QUESTDROP_SYNC_ORIGIN")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| SYNC_ORIGIN.to_string())
}

/// A removed pin, remembered so a partner's stale copy cannot
/// resurrect it on merge. Kept for the life of the room.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Tombstone {
    pub id: String,
    pub removed_at: DateTime<Utc>,
}

/// The plaintext that gets encrypted: the whole room, minus
/// device-local fields (photo path never syncs). Versioned
/// (`v: 2`) separately from snapshot links (`v: 1`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SyncRoom {
    pub v: u8,
    pub code: String,
    pub sender_name: String,
    pub partner_name: String,
    pub missions: Vec<Mission>,
    #[serde(default)]
    pub tombstones: Vec<Tombstone>,
    pub names_updated_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

impl SyncRoom {
    pub fn from_room(room: &Room, tombstones: Vec<Tombstone>, names_updated_at: DateTime<Utc>) -> SyncRoom {
        SyncRoom {
            v: 2,
            code: room.code.clone(),
            sender_name: room.sender_name.clone(),
            partner_name: room.partner_name.clone(),
            missions: room.missions.clone(),
            tombstones,
            names_updated_at,
            created_at: room.created_at,
        }
    }

    /// Fold a synced room back into the local Room, preserving
    /// device-local fields (photo path) the sync never carries.
    pub fn into_room(self, local: Option<&Room>) -> Room {
        Room {
            code: self.code,
            sender_name: self.sender_name,
            partner_name: self.partner_name,
            partner_photo_path: local.and_then(|r| r.partner_photo_path.clone()),
            missions: self.missions,
            created_at: self.created_at,
        }
    }

    pub fn pinned_count(&self) -> usize {
        self.missions.iter().filter(|m| m.has_pin()).count()
    }
}

/// Everything this device knows about one live room. Persisted
/// beside the room file (`live-<code>.json`) so rejoining by
/// pairing code resumes sync. The key lives here and in the
/// link fragment — never on any server.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LiveState {
    pub room_id: String,
    /// Base64url 256-bit room key.
    pub key: String,
    /// Last server version this device has seen (0 = not yet
    /// created on the server).
    pub version: u64,
    #[serde(default)]
    pub tombstones: Vec<Tombstone>,
    pub names_updated_at: DateTime<Utc>,
    /// Local edits not yet confirmed on the server (offline).
    #[serde(default)]
    pub dirty: bool,
}

impl LiveState {
    /// A brand-new live room identity: 128-bit id, 256-bit key,
    /// both from the OS CSPRNG.
    pub fn new_room() -> LiveState {
        use aes_gcm::aead::rand_core::RngCore;
        let mut id = [0u8; 16];
        let mut key = [0u8; 32];
        OsRng.fill_bytes(&mut id);
        OsRng.fill_bytes(&mut key);
        LiveState {
            room_id: URL_SAFE_NO_PAD.encode(id),
            key: URL_SAFE_NO_PAD.encode(key),
            version: 0,
            tombstones: Vec::new(),
            names_updated_at: Utc::now(),
            dirty: true,
        }
    }

    pub fn from_link(room_id: &str, key: &str) -> LiveState {
        LiveState {
            room_id: room_id.to_string(),
            key: key.to_string(),
            version: 0,
            tombstones: Vec::new(),
            names_updated_at: Utc::now(),
            dirty: false,
        }
    }

    pub fn key_bytes(&self) -> Result<[u8; 32], String> {
        let bytes = URL_SAFE_NO_PAD
            .decode(&self.key)
            .map_err(|_| "bad room key".to_string())?;
        bytes
            .try_into()
            .map_err(|_| "bad room key".to_string())
    }

    /// The tappable https live link. Id + key live in the
    /// fragment, which browsers never send to GitHub or
    /// Cloudflare.
    pub fn link(&self) -> String {
        format!("{SHARE_BASE_URL}#live1.{}.{}", self.room_id, self.key)
    }
}

/// Parse a live link (hosted https, questdrop://, or legacy
/// base, or a bare fragment). Returns (room_id, key) only for
/// well-formed `live1.` fragments on our own bases; foreign
/// scheme/host URIs are rejected, same as snapshot links.
pub fn parse_live_link(link: &str) -> Option<(String, String)> {
    let link = link.trim();
    if let Some((base, _)) = link.split_once('#') {
        if base.contains("://")
            && base != SHARE_BASE_URL
            && base != SHARE_BASE_URL.trim_end_matches('/')
            && base != APP_SHARE_BASE_URL
            && base != LEGACY_SHARE_BASE_URL
        {
            return None;
        }
    }
    let fragment = link.split('#').next_back().unwrap_or(link).trim();
    let rest = fragment.strip_prefix("live1.")?;
    let (room_id, key) = rest.split_once('.')?;
    if room_id.len() != 22 || key.len() != 43 {
        return None;
    }
    let id_bytes = URL_SAFE_NO_PAD.decode(room_id).ok()?;
    let key_bytes = URL_SAFE_NO_PAD.decode(key).ok()?;
    if id_bytes.len() != 16 || key_bytes.len() != 32 {
        return None;
    }
    Some((room_id.to_string(), key.to_string()))
}

fn aad(room_id: &str, version: u64) -> Vec<u8> {
    format!("quest-drop-live-v1:{room_id}:{version}").into_bytes()
}

/// Encrypt a room for the given server version. Fresh random
/// 96-bit nonce on every write; AAD binds room + version so
/// blobs cannot be swapped or rolled back undetected.
pub fn encrypt_room(
    state: &LiveState,
    room: &SyncRoom,
    version: u64,
) -> Result<(String, String), String> {
    use aes_gcm::aead::rand_core::RngCore;
    let mut nonce = [0u8; 12];
    OsRng.fill_bytes(&mut nonce);
    encrypt_room_with_nonce(state, room, version, &nonce)
}

fn encrypt_room_with_nonce(
    state: &LiveState,
    room: &SyncRoom,
    version: u64,
    nonce: &[u8; 12],
) -> Result<(String, String), String> {
    let cipher = Aes256Gcm::new_from_slice(&state.key_bytes()?)
        .map_err(|e| e.to_string())?;
    let plaintext = serde_json::to_vec(room).map_err(|e| e.to_string())?;
    let ciphertext = cipher
        .encrypt(
            Nonce::from_slice(nonce),
            Payload {
                msg: &plaintext,
                aad: &aad(&state.room_id, version),
            },
        )
        .map_err(|_| "encrypt failed".to_string())?;
    Ok((
        URL_SAFE_NO_PAD.encode(nonce),
        URL_SAFE_NO_PAD.encode(ciphertext),
    ))
}

/// Decrypt a fetched room. Wrong key, wrong room, or a
/// tampered/rolled-back blob all fail authentication.
pub fn decrypt_room(
    state: &LiveState,
    version: u64,
    nonce_b64: &str,
    ciphertext_b64: &str,
) -> Result<SyncRoom, String> {
    let cipher = Aes256Gcm::new_from_slice(&state.key_bytes()?)
        .map_err(|e| e.to_string())?;
    let nonce = URL_SAFE_NO_PAD
        .decode(nonce_b64)
        .map_err(|_| "bad nonce".to_string())?;
    let ciphertext = URL_SAFE_NO_PAD
        .decode(ciphertext_b64)
        .map_err(|_| "bad ciphertext".to_string())?;
    let plaintext = cipher
        .decrypt(
            Nonce::from_slice(&nonce),
            Payload {
                msg: &ciphertext,
                aad: &aad(&state.room_id, version),
            },
        )
        .map_err(|_| "This live link could not be opened.".to_string())?;
    let room: SyncRoom =
        serde_json::from_slice(&plaintext).map_err(|_| "bad room data".to_string())?;
    if room.v != 2 {
        return Err("This link was made by a newer version of Quest Drop.".to_string());
    }
    Ok(room)
}

/// Write token: HKDF-SHA256(key, info "quest-drop-write-v1"),
/// base64url. Matches the hosted page / server test exactly.
pub fn write_token(state: &LiveState) -> Result<String, String> {
    let hkdf = Hkdf::<Sha256>::new(None, &state.key_bytes()?);
    let mut out = [0u8; 32];
    hkdf.expand(b"quest-drop-write-v1", &mut out)
        .map_err(|_| "hkdf failed".to_string())?;
    Ok(URL_SAFE_NO_PAD.encode(out))
}

/// What the server stores: SHA-256 hex of the write token.
pub fn write_verifier(state: &LiveState) -> Result<String, String> {
    let token = write_token(state)?;
    let digest = Sha256::digest(token.as_bytes());
    Ok(digest.iter().map(|b| format!("{b:02x}")).collect())
}

fn mission_stamp(m: &Mission) -> DateTime<Utc> {
    m.updated_at.unwrap_or(m.created_at)
}

/// Merge two copies of a room (both people adding pins must
/// never lose one): union of missions by id, per mission the
/// newer stamp wins, a tombstone newer than the mission
/// removes it, names by newer names_updated_at. Tombstones
/// union too, newest per id.
pub fn merge_rooms(local: &SyncRoom, remote: &SyncRoom) -> SyncRoom {
    let mut tombstones: HashMap<String, DateTime<Utc>> = HashMap::new();
    for t in local.tombstones.iter().chain(remote.tombstones.iter()) {
        let entry = tombstones.entry(t.id.clone()).or_insert(t.removed_at);
        if t.removed_at > *entry {
            *entry = t.removed_at;
        }
    }
    let mut missions: HashMap<String, Mission> = HashMap::new();
    for m in local.missions.iter().chain(remote.missions.iter()) {
        match missions.get(&m.id) {
            Some(existing) if mission_stamp(existing) >= mission_stamp(m) => {}
            _ => {
                missions.insert(m.id.clone(), m.clone());
            }
        }
    }
    let mut kept: Vec<Mission> = missions
        .into_values()
        .filter(|m| match tombstones.get(&m.id) {
            Some(removed_at) => *removed_at <= mission_stamp(m),
            None => true,
        })
        .collect();
    kept.sort_by_key(|m| m.created_at);
    let (sender_name, partner_name, names_updated_at) =
        if remote.names_updated_at > local.names_updated_at {
            (
                remote.sender_name.clone(),
                remote.partner_name.clone(),
                remote.names_updated_at,
            )
        } else {
            (
                local.sender_name.clone(),
                local.partner_name.clone(),
                local.names_updated_at,
            )
        };
    SyncRoom {
        v: 2,
        code: local.code.clone(),
        sender_name,
        partner_name,
        missions: kept,
        tombstones: tombstones
            .into_iter()
            .map(|(id, removed_at)| Tombstone { id, removed_at })
            .collect(),
        names_updated_at,
        created_at: local.created_at.min(remote.created_at),
    }
}

// --- persistence (live-<code>.json beside room-<code>.json) ---

pub fn live_file_path(dir: &Path, code: &str) -> PathBuf {
    dir.join(format!("live-{}.json", code.replace(' ', "-")))
}

pub fn save_live_state(dir: &Path, code: &str, state: &LiveState) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let json = serde_json::to_string_pretty(state).map_err(|e| e.to_string())?;
    std::fs::write(live_file_path(dir, code), json).map_err(|e| e.to_string())
}

pub fn load_live_state(dir: &Path, code: &str) -> Option<LiveState> {
    let json = std::fs::read_to_string(live_file_path(dir, code)).ok()?;
    serde_json::from_str(&json).ok()
}

pub fn delete_live_state(dir: &Path, code: &str) {
    let _ = std::fs::remove_file(live_file_path(dir, code));
}

// --- sync HTTP client (blocking; callers run it off-thread) ---

fn client() -> &'static reqwest::blocking::Client {
    static CLIENT: OnceLock<reqwest::blocking::Client> = OnceLock::new();
    CLIENT.get_or_init(|| {
        reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(15))
            .user_agent(crate::map::USER_AGENT)
            .build()
            .expect("sync http client")
    })
}

#[derive(Debug)]
pub enum FetchOutcome {
    /// ETag matched: nothing changed.
    Unchanged,
    Room {
        version: u64,
        room: SyncRoom,
        etag: Option<String>,
    },
    /// 404: every pin was removed, the link has ended.
    Ended,
}

fn room_url(state: &LiveState) -> String {
    format!("{}/v1/rooms/{}", sync_origin(), state.room_id)
}

/// Fetch the current room ciphertext and decrypt it.
/// `etag` is the last seen ETag (Cloudflare weakens it to
/// `W/"<version>"`; the server still honours If-None-Match).
pub fn fetch_room(state: &LiveState, etag: Option<&str>) -> Result<FetchOutcome, String> {
    let mut req = client().get(room_url(state));
    if let Some(etag) = etag {
        req = req.header(reqwest::header::IF_NONE_MATCH, etag);
    }
    let resp = req
        .send()
        .map_err(|_| "Live link could not sync. Check your connection.".to_string())?;
    match resp.status().as_u16() {
        304 => Ok(FetchOutcome::Unchanged),
        404 => Ok(FetchOutcome::Ended),
        200 => {
            let etag = resp
                .headers()
                .get(reqwest::header::ETAG)
                .and_then(|v| v.to_str().ok())
                .map(|s| s.to_string());
            let body: serde_json::Value = resp
                .json()
                .map_err(|_| "Live link sync failed.".to_string())?;
            let version = body["version"].as_u64().ok_or("bad sync reply")?;
            let nonce = body["nonce"].as_str().ok_or("bad sync reply")?;
            let ciphertext = body["ciphertext"].as_str().ok_or("bad sync reply")?;
            let room = decrypt_room(state, version, nonce, ciphertext)?;
            Ok(FetchOutcome::Room {
                version,
                room,
                etag,
            })
        }
        _ => Err("Live link sync failed.".to_string()),
    }
}

#[derive(Debug)]
pub enum PushOutcome {
    /// Confirmed on the server at this version, with the room
    /// as merged (a 409 retry may have folded partner pins in).
    Synced { version: u64, room: SyncRoom },
    /// The room is gone server-side (partner removed every
    /// pin): the link has ended.
    Ended,
}

/// Push the local room, merging on conflict: encrypt for
/// version+1, PUT compare-and-swap; on 409 re-fetch, merge,
/// retry (human-paced edits, so the loop is short). Offline
/// is an Err — the caller keeps the local room and retries;
/// nothing here pretends a push succeeded.
pub fn push_room(state: &LiveState, local: &SyncRoom) -> Result<PushOutcome, String> {
    let mut merged = local.clone();
    let mut base_version = state.version;
    for _ in 0..5 {
        let next_version = base_version + 1;
        let (nonce, ciphertext) = encrypt_room(state, &merged, next_version)?;
        let mut body = serde_json::json!({
            "base_version": base_version,
            "nonce": nonce,
            "ciphertext": ciphertext,
        });
        if base_version == 0 {
            body["write_verifier"] = serde_json::json!(write_verifier(state)?);
        }
        let mut req = client().put(room_url(state)).json(&body);
        if base_version > 0 {
            req = req.bearer_auth(write_token(state)?);
        }
        let resp = req
            .send()
            .map_err(|_| "Live link could not sync. Check your connection.".to_string())?;
        match resp.status().as_u16() {
            200 | 201 => {
                return Ok(PushOutcome::Synced {
                    version: next_version,
                    room: merged,
                })
            }
            409 => {
                // Someone else wrote first: fetch, merge, retry.
                let probe = LiveState {
                    version: base_version,
                    ..state.clone()
                };
                match fetch_room(&probe, None)? {
                    FetchOutcome::Room {
                        version, room, ..
                    } => {
                        merged = merge_rooms(&merged, &room);
                        base_version = version;
                    }
                    FetchOutcome::Ended => return Ok(PushOutcome::Ended),
                    FetchOutcome::Unchanged => {
                        return Err("Live link sync failed.".to_string())
                    }
                }
            }
            404 => return Ok(PushOutcome::Ended),
            403 => return Err("This live link cannot be updated from here.".to_string()),
            _ => return Err("Live link sync failed.".to_string()),
        }
    }
    Err("Live link sync failed. Try again.".to_string())
}

/// Delete the server room (every pin removed): the link dies
/// for everyone at once. 404 counts as already ended.
pub fn delete_remote_room(state: &LiveState) -> Result<(), String> {
    if state.version == 0 {
        return Ok(()); // never created server-side
    }
    let resp = client()
        .delete(room_url(state))
        .bearer_auth(write_token(state)?)
        .send()
        .map_err(|_| "Live link could not sync. Check your connection.".to_string())?;
    match resp.status().as_u16() {
        204 | 404 => Ok(()),
        _ => Err("Live link sync failed.".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{QuestType, Reward};
    use crate::room::create_room;

    fn sample_sync_room() -> SyncRoom {
        let mut room = create_room("Lucia", "Jay");
        room.missions.push(Mission::new(
            "Buy her flowers".into(),
            "Pick up a bouquet.".into(),
            QuestType::Gifts,
            Reward::Two,
            Some("Miami Beach".into()),
            Some(25.79),
            Some(-80.13),
        ));
        SyncRoom::from_room(&room, Vec::new(), Utc::now())
    }

    #[test]
    fn crypto_round_trips_and_hides_plaintext() {
        let state = LiveState::new_room();
        let room = sample_sync_room();
        let (nonce, ciphertext) = encrypt_room(&state, &room, 1).unwrap();
        assert!(!ciphertext.contains("flowers"));
        let back = decrypt_room(&state, 1, &nonce, &ciphertext).unwrap();
        assert_eq!(back, room);
        // Wrong version (rollback) and wrong key both fail.
        assert!(decrypt_room(&state, 2, &nonce, &ciphertext).is_err());
        let other = LiveState::new_room();
        assert!(decrypt_room(&other, 1, &nonce, &ciphertext).is_err());
    }

    #[test]
    fn webcrypto_known_answer_vector() {
        // Generated with Node WebCrypto (the hosted page's exact
        // construction): key bytes 0..32, nonce 1..13, room id
        // bytes 2..18, AAD quest-drop-live-v1:<id>:1. Rust must
        // produce byte-identical ciphertext and write token, or
        // app and page could not read each other's rooms.
        let state = LiveState {
            room_id: "AgMEBQYHCAkKCwwNDg8QEQ".into(),
            key: "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8".into(),
            version: 0,
            tombstones: Vec::new(),
            names_updated_at: Utc::now(),
            dirty: false,
        };
        assert_eq!(
            write_token(&state).unwrap(),
            "4MiVB3iJ-lMuzWelkWgUJ_V-5on3JxMu0CxVzZoGYhY"
        );
        // The KAT plaintext is a minimal room JSON, not a full
        // SyncRoom, so decrypt it at the cipher layer via a
        // room that serialises identically is not possible;
        // instead verify our encrypt of the same bytes matches
        // by decrypting the WebCrypto ciphertext with our key.
        let cipher = Aes256Gcm::new_from_slice(&state.key_bytes().unwrap()).unwrap();
        let nonce = URL_SAFE_NO_PAD.decode("AQIDBAUGBwgJCgsM").unwrap();
        let ciphertext = URL_SAFE_NO_PAD
            .decode("fsgs99am3KQ_xw0jdWG1RiMuhNytTxywwjaYBrKUBqT2kPW6HOqC_t3JmN_nkZkkvNptjb3qRRhZE3_vVVppcWqrJf2QXjMc6dOrC-By2to")
            .unwrap();
        let plaintext = cipher
            .decrypt(
                Nonce::from_slice(&nonce),
                Payload {
                    msg: &ciphertext,
                    aad: &aad(&state.room_id, 1),
                },
            )
            .expect("WebCrypto ciphertext decrypts in Rust");
        assert_eq!(
            String::from_utf8(plaintext).unwrap(),
            r#"{"v":2,"sender_name":"Lucia","partner_name":"Jay","missions":[]}"#
        );
    }

    #[test]
    fn live_link_round_trips_and_foreign_rejected() {
        let state = LiveState::new_room();
        let link = state.link();
        assert!(link.starts_with("https://raggedybluebox.github.io/quest-drop/#live1."));
        let (id, key) = parse_live_link(&link).expect("live link parses");
        assert_eq!(id, state.room_id);
        assert_eq!(key, state.key);
        // App-scheme form (hosted page button) parses too.
        let app = link.replacen(SHARE_BASE_URL, APP_SHARE_BASE_URL, 1);
        assert_eq!(parse_live_link(&app).unwrap().0, state.room_id);
        // Foreign host, snapshot fragment, and garbage do not.
        let frag = link.split('#').next_back().unwrap();
        assert!(parse_live_link(&format!("https://example.com/#{frag}")).is_none());
        assert!(parse_live_link("https://raggedybluebox.github.io/quest-drop/#eyJ2IjoxfQ").is_none());
        assert!(parse_live_link("live1.short.key").is_none());
        assert!(parse_live_link("").is_none());
    }

    #[test]
    fn merge_unions_pins_and_tombstone_wins() {
        let base = sample_sync_room();
        let pin1 = base.missions[0].clone();
        // Partner copy adds pin-2; local copy deletes pin-1.
        let mut partner = base.clone();
        partner.missions.push(Mission::new(
            "Get her coffee".into(),
            "".into(),
            QuestType::Food,
            Reward::One,
            None,
            Some(25.8),
            Some(-80.12),
        ));
        let mut local = base.clone();
        local.missions.clear();
        local.tombstones.push(Tombstone {
            id: pin1.id.clone(),
            removed_at: Utc::now() + chrono::Duration::seconds(5),
        });
        let merged = merge_rooms(&local, &partner);
        assert_eq!(merged.missions.len(), 1, "pin-2 kept, pin-1 tombstoned");
        assert_eq!(merged.missions[0].title, "Get her coffee");
        // Merge is symmetric for the pin set.
        let merged2 = merge_rooms(&partner, &local);
        assert_eq!(merged2.missions.len(), 1);
        // Newer mission edit (done toggle) wins over older copy.
        let mut edited = base.clone();
        edited.missions[0].done = true;
        edited.missions[0].updated_at = Some(Utc::now() + chrono::Duration::seconds(5));
        let merged3 = merge_rooms(&base, &edited);
        assert!(merged3.missions[0].done);
    }

    #[test]
    fn lifecycle_state_persists_and_resets() {
        let dir = std::env::temp_dir().join("quest-drop-test-live");
        let _ = std::fs::remove_dir_all(&dir);
        let state = LiveState::new_room();
        save_live_state(&dir, "DROP-AAAA-AAAA-AAAA", &state).unwrap();
        let back = load_live_state(&dir, "DROP-AAAA-AAAA-AAAA").expect("loads");
        assert_eq!(back.room_id, state.room_id);
        assert_eq!(back.key, state.key);
        delete_live_state(&dir, "DROP-AAAA-AAAA-AAAA");
        assert!(load_live_state(&dir, "DROP-AAAA-AAAA-AAAA").is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
