# Quest Drop live-link sync server

End-to-end encrypted room sync for Quest Drop live links: the same share
link updates when a new pin is added, for both people. This server stores
only ciphertext keyed by an unguessable room id; the room key lives in the
link fragment and never reaches any server.

- `DESIGN.md` — host choice with verified free-tier facts, encryption,
  link format, room lifecycle, conflict merge, threat model.
- `RUNBOOK.md` — exact deployment steps; Yaro's part is a free Cloudflare
  account + API token via Secure Vault, about 5 minutes, no payment method.
- `src/index.js` — Cloudflare Worker API (GET/PUT/DELETE room ciphertext,
  compare-and-swap versions, write-token auth, CORS for the hosted page).
- `schema.sql` — D1 table (one row per room, ciphertext only).
- `test/` — local handler tests + encrypt/store/fetch/decrypt/delete
  simulation. Run `npm test`.

Status: LIVE since Dec 12, 2026 at
https://quest-drop-sync.raggedybluebox.workers.dev (Worker `quest-drop-sync`,
D1 `quest-drop-rooms`, free plan). App integration shipped in Quest Drop
0.3.28: live links, sessions history, hosted page live rendering + polling.
Verified live end to end with throwaway encrypted test rooms, deleted
after verification. MIT, RaggedyBlueBox. Unofficial fan-made project; not affiliated
with, endorsed by, or sponsored by Rockstar Games or Take-Two Interactive.
