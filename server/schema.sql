-- Quest Drop live-link sync: one row per room, ciphertext only.
-- The server never sees the room key or any plaintext quest data.
CREATE TABLE IF NOT EXISTS rooms (
  id             TEXT PRIMARY KEY,  -- 128-bit random, base64url (22 chars)
  version        INTEGER NOT NULL,  -- compare-and-swap counter, starts at 1
  nonce          TEXT NOT NULL,     -- 96-bit AES-GCM nonce, base64url
  ciphertext     TEXT NOT NULL,     -- AES-256-GCM ciphertext+tag, base64url
  write_verifier TEXT NOT NULL,     -- SHA-256 hex of the client write token
  updated_at     TEXT NOT NULL      -- ISO-8601 UTC, metadata only
);
