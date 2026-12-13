// Quest Drop — clean-room Rust Android app
// Copyright (c) 2026 RaggedyBlueBox
// SPDX-License-Identifier: MIT
//
// Rooms and their internal codes. Format (v0.2.2):
// `DROP-AAAA-AAAA-AAAA` ("DROP-" + 3 groups of 4 uppercase
// letters/digits, dash-separated), deliberately different from
// the website that inspired the app and NOT cross-compatible
// with it (QD- codes are rejected, see tests).
//
// v0.3.30: the code is an INTERNAL storage key only — it names
// the room's local files (`room-DROP-....json`,
// `live-DROP-....json`) and nothing else. It used to be shown
// as a "pairing code", but it never paired anything: entering
// it only reopened a room already saved on the same device.
// It cannot join a live room from another phone — 12 chars
// from a 32-char alphabet is 60 bits, and the live link's
// room id + 256-bit decryption key cannot be squeezed into
// that without weakening the end-to-end encryption, which we
// will not do for a short code. Yaro agreed Dec 12, 2026:
// pairing-code UI removed; sessions history resumes rooms,
// the live link invites the partner, old links still open.
// The generate/validate helpers stay so existing stored rooms
// and old snapshot links keep working untouched.


use crate::models::Room;

/// Characters used in codes. I, O, 0 and 1 are left out so a code
/// read aloud or retyped by hand is unambiguous.
const CODE_ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

/// The prefix of every Quest Drop pairing code.
pub const CODE_PREFIX: &str = "DROP";

/// Generate a fresh internal room code, e.g. `DROP-7K2Q-9XM4-3AB8`.
pub fn generate_pairing_code() -> String {
    // v0.3.31 lightweight: OsRng (already linked via aes-gcm
    // for live links) instead of the rand crate — one less
    // dependency tree for twelve characters. Alphabet is 32
    // chars, so byte & 31 is uniform, no modulo bias.
    use aes_gcm::aead::rand_core::RngCore;
    use aes_gcm::aead::OsRng;
    let mut bytes = [0u8; 12];
    OsRng.fill_bytes(&mut bytes);
    let body: String = bytes
        .iter()
        .map(|b| CODE_ALPHABET[(b & 31) as usize] as char)
        .collect();
    format!(
        "{CODE_PREFIX}-{}-{}-{}",
        &body[0..4],
        &body[4..8],
        &body[8..12]
    )
}

/// Normalise user input: uppercase, trim, collapse spaces to dashes.
pub fn normalize_pairing_code(input: &str) -> String {
    input.trim().to_uppercase().replace(' ', "-")
}

/// Format a raw 12-character body as `DROP-AAAA-AAAA-AAAA`.
/// Returns None if the body is not exactly 12 code characters.
pub fn format_pairing_code(body: &str) -> Option<String> {
    let body: String = body
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_uppercase())
        .collect();
    if body.len() != 12 || !body.bytes().all(|b| CODE_ALPHABET.contains(&b)) {
        return None;
    }
    let groups: Vec<&str> = (0..3).map(|i| &body[i * 4..i * 4 + 4]).collect();
    Some(format!("{CODE_PREFIX}-{}", groups.join("-")))
}

/// True when `input` is a well-formed Quest Drop pairing code.
/// Website-style codes (e.g. `QD-...`) are NOT valid here — this
/// app is its own thing, not cross-compatible with the website.
pub fn is_valid_pairing_code(input: &str) -> bool {
    let code = normalize_pairing_code(input);
    let parts: Vec<&str> = code.split('-').collect();
    parts.len() == 4
        && parts[0] == CODE_PREFIX
        && parts[1..].iter().all(|g| {
            g.len() == 4 && g.bytes().all(|b| CODE_ALPHABET.contains(&b))
        })
}

/// Create a new room for a sender + partner pair.
pub fn create_room(sender_name: &str, partner_name: &str) -> Room {
    Room::new(
        generate_pairing_code(),
        sender_name.trim().to_string(),
        partner_name.trim().to_string(),
    )
}

/// Back-compat validation for stored codes (no UI enters a
/// code any more — v0.3.30). Well-formed DROP- codes pass;
/// QD- website codes and garbage are rejected.
pub fn rejoin_code(code: &str) -> Result<String, &'static str> {
    let code = normalize_pairing_code(code);
    if is_valid_pairing_code(&code) {
        Ok(code)
    } else {
        Err("That code does not look right. It should look like DROP-AAAA-AAAA-AAAA.")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_code_has_the_right_shape() {
        for _ in 0..50 {
            let code = generate_pairing_code();
            assert!(is_valid_pairing_code(&code), "bad code: {code}");
            assert_eq!(code.len(), 19); // DROP- + 12 chars + 2 dashes
            assert!(code.starts_with("DROP-"));
        }
    }

    #[test]
    fn generated_codes_are_not_all_the_same() {
        let codes: Vec<String> = (0..10).map(|_| generate_pairing_code()).collect();
        let unique: std::collections::HashSet<&String> = codes.iter().collect();
        assert!(unique.len() > 1);
    }

    #[test]
    fn format_and_validate_round_trip() {
        assert_eq!(
            format_pairing_code("abcd2345efgh"),
            Some("DROP-ABCD-2345-EFGH".to_string())
        );
        assert_eq!(format_pairing_code("short"), None);
        assert_eq!(format_pairing_code("abcd2345efgh6789"), None); // 16 chars, too long
        assert_eq!(format_pairing_code("abcd2345efgI"), None); // I is excluded
        assert!(is_valid_pairing_code("drop-abcd-2345-efgh"));
        assert!(is_valid_pairing_code("DROP-ABCD-2345-EFGH"));
        assert!(!is_valid_pairing_code("DROP-ABCD-2345"));
        assert!(!is_valid_pairing_code("XX-ABCD-2345-EFGH"));
        assert!(!is_valid_pairing_code("DROP-ABCD-2345-EFGI")); // I excluded
    }

    #[test]
    fn website_style_codes_are_rejected() {
        // v0.2.2: this app is its own thing, not cross-compatible
        // with the website — its QD- codes must not open here.
        assert!(!is_valid_pairing_code("QD-ABCD-2345-EFGH-6789"));
        assert!(!is_valid_pairing_code("QD-ABCD-2345-EFGH"));
        assert!(rejoin_code("QD-ABCD-2345-EFGH-6789").is_err());
    }

    #[test]
    fn rejoin_accepts_valid_rejects_garbage() {
        assert!(rejoin_code("DROP-ABCD-2345-EFGH").is_ok());
        assert!(rejoin_code("hello").is_err());
        assert!(rejoin_code("").is_err());
    }
}
