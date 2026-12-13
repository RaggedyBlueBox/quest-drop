# Quest Drop live links — design

Status: LIVE since Dec 12, 2026. Sync origin:
https://quest-drop-sync.raggedybluebox.workers.dev (Worker `quest-drop-sync`
+ D1 `quest-drop-rooms` on Yaro's free Cloudflare account, deployed via the
Cloudflare REST API with his Secure Vault token). App + hosted page
integration shipped in Quest Drop 0.3.28, with sessions history. Verified
live end to end with throwaway encrypted test rooms (deleted after).
Implementation note: Cloudflare weakens response ETags to `W/"<version>"`;
app and page normalize by stripping `W/` when comparing.

## What Yaro asked for

- The same share link updates live: a new pin shows up on that link, the map
  updates for both people.
- Pins are retained; add another pin and another. Both people can add pins.
- Inside the link: a little map with all the pins and every description.
- A new link is generated only when the creator removes every single pin.
  Then the whole link and all pins are removed and everything resets.
- Privacy, his words: a public link people can open whenever a link gets
  created, but not publicly accessible — a link between two people, a
  girlfriend and a boyfriend.

## Host choice: Cloudflare Workers + D1 (free plan, Yaro's account)

Verified Dec 12, 2026 against current sources:

- Workers Free: 100,000 requests/day, 10 ms CPU per invocation, no credit
  card required to sign up. (Cloudflare Workers pricing docs, updated days
  before this check; free-tier trackers verified Oct–Nov 2026.)
- D1 (SQLite) on Workers Free: 5 million rows read/day, 100,000 rows
  written/day, 5 GB total storage (500 MB per database), 2 MB max row size,
  10 databases. Daily limits reset 00:00 UTC; exceeding them fails queries
  until reset, stored data unaffected.
- Workers KV was the presumptive choice and is rejected for this job: free
  writes are only 1,000/day, and KV is eventually consistent — changes may
  take 60 seconds or more to be visible in other locations, with a minimum
  30-second read cache that cannot be turned off. A partner could add a pin
  and the other phone would keep seeing the old room. D1 gives one
  authoritative row per room and single-statement compare-and-swap updates.
- Deno Deploy is rejected: Deno announced Oct 9, 2026 that it is joining
  Cloudflare and Deno Deploy will be sunset in April 2027. Building live
  links on a host with a published shutdown date would kill them.
- Vercel/Netlify free tiers run functions but include no managed database,
  so they would still need a second storage account. More moving parts, no
  benefit for one ciphertext blob per room.
- GitHub-only is impossible without leaking a credential. GitHub Pages is a
  static site hosting service with no server-side code. Reading public repo
  files anonymously works, but every write path — repository contents, gists
  ("you must be signed into GitHub to create gists"; write needs a token
  with gist scope), repository_dispatch / workflow_dispatch (token with
  Contents/Actions write) — requires authentication. The app and page cannot
  hold Yaro's GitHub token: anything embedded in a public repo, APK, or web
  page is extractable by anyone, and would hand strangers write access to
  his account. Rejected.
- No-signup ciphertext stores are rejected on longevity, not privacy
  (ciphertext-only storage is safe anywhere): KVdb's free offer is a 14-day
  trial after which buckets become read-only, keys expire after 3 months,
  values cap at 16 KB; Pantry baskets auto-delete after 30 days without
  access; n:point editing needs login; the no-signup JSON-bin clones are
  small, new, and unproven. A vanishing or expiring store silently kills
  every live link. That breaks "open it whenever a link gets created".

Cloudflare Workers Builds can also deploy this Worker from the GitHub repo
on every push (Import a repository in the dashboard, authorize the
Cloudflare GitHub App once). Either that or `wrangler deploy` with an API
token works; RUNBOOK.md covers both. The one step only Yaro can do is
creating the Cloudflare account (email verification) — Muse cannot create
an account in his name or accept terms as him.

Workload sanity: a room ciphertext is a few KB. Polling every 15 seconds
while the app or page is open is 240 requests/hour per person; even 100
couples with the app open an hour a day is ~48,000 requests/day, inside
the 100,000/day free limit, and writes are human-paced pin edits. In
practice a handful of people: requests, reads, writes, and storage are
orders of magnitude inside the free limits. The binding
constraint is abuse (anyone can create rooms), addressed below.

## Encryption

- Algorithm: AES-256-GCM. Rust app: RustCrypto `aes-gcm` crate
  (`Aes256Gcm`, 96-bit nonce, tag appended to ciphertext). Hosted page:
  WebCrypto `crypto.subtle` AES-GCM. Both are standard, audited
  implementations of the same construction; the local end-to-end test in
  `test/server.test.mjs` exercises the WebCrypto side against this server.
  ChaCha20-Poly1305 was rejected because WebCrypto does not offer it.
- Room id: 128 bits from the OS CSPRNG, base64url (22 chars). Unguessable;
  the server sees it (it is the storage key) but it reveals nothing.
- Room key: 256 bits from the OS CSPRNG, generated on the creator's phone
  with the first pin. Never sent to any server.
- Nonce: fresh random 96-bit nonce on every write, stored beside the
  ciphertext. Room writes are human-paced, so random-nonce collision risk
  is negligible; a nonce must never be reused with the same key.
- Associated data: `quest-drop-live-v1:<roomId>:<version>`, binding each
  ciphertext to its room and version so blobs cannot be swapped between
  rooms or rolled back undetected.
- Write token: HKDF-SHA256(key, info `quest-drop-write-v1`), sent as a
  Bearer token on update/delete. The server stores only SHA-256(write
  token). Knowing a room id alone (e.g. from server logs) is not enough to
  overwrite or delete a room; holding the full link is, which is exactly
  the two-people model. Reads need no token: ciphertext without the key is
  useless.
- Plaintext: the room JSON (names, pins/quests with stable per-pin ids,
  tombstones for removed pins, per-pin updated-at). Versioned (`v: 2`).

## Link format

Live link (tappable https, same hosted page as today):

    https://raggedybluebox.github.io/quest-drop/#live1.<roomId>.<key>

`roomId` and `key` are base64url; both live in the fragment, which browsers
never send to GitHub or Cloudflare. The page parses the fragment, fetches
ciphertext from the sync server, decrypts locally, renders the mini-map
with all pins and descriptions, and polls (ETag / If-None-Match) so new
pins appear on the already-open link. Its open-in-app button targets
`questdrop://r#live1.<roomId>.<key>`; the app handles the same fragment.

Back-compatibility: snapshot links already sent keep working exactly as
today — `#<base64url room JSON>` on the hosted page, `questdrop://r#...`,
and legacy `https://questdrop.app/r#...` all still decode offline. The
`live1.` prefix is how new code tells a live link from a snapshot. DROP-
pairing codes are unchanged for local rooms.

## Room lifecycle (Yaro's model)

1. First pin dropped and shared: app generates room id + key, encrypts,
   `PUT base_version 0` creates the room, link is born.
2. Add/remove/edit pins (either person, from the app): re-encrypt whole
   room, `PUT` with compare-and-swap on version. Same link, updated map.
3. Partner opens link: page/app fetches + decrypts; polls for updates
   while open. New pin shows up on that link.
4. Creator removes every pin: app `DELETE`s the room. The link dies
   (404; page shows "this link has ended"), pins are gone, everything
   resets. The next first pin generates a brand-new room id, key, and link.
   Deleting the server row is the reset — there is no archive.
5. Offline: app keeps the last decrypted room locally and queues writes;
   on reconnect it re-fetches, merges, and retries.

## Conflicts: merge, don't last-write-wins

Both people adding pins at the same moment must not lose a pin. Whole-room
last-write-wins would lose one, so:

- Every pin has a stable UUID and `updated_at`; removal writes a tombstone
  (pin id + removed-at) instead of vanishing silently.
- Writes are compare-and-swap on the server version. On 409 the client
  re-fetches, merges (union of pins by id; per pin, the newer `updated_at`
  wins; a tombstone newer than the pin removes it; names by newer
  timestamp), re-encrypts, and retries. Human-paced edits make retry loops
  rare and short.
- Tombstones are pruned once every known version is past them; simplest
  safe rule: keep tombstones for the life of the room (they are tiny).

## What the server can and cannot see

Can see: room ids, ciphertext sizes, version counts, update timestamps,
client IP addresses (Cloudflare edge), that a room exists.
Cannot see: names, quest titles/descriptions, pin locations, the key, or
who the people are. There are no accounts, no analytics, no payload logs
(observability disabled in wrangler.toml), no listing endpoint, and room
ids are 128-bit random, so rooms cannot be enumerated or discovered.
Anyone with the full link can read and write the room — that is the
intended two-people capability model, same as today's snapshot links.
Forwarding the link forwards access; deleting every pin revokes it for
everyone at once.

Abuse: anyone can create rooms, so storage could be filled by a script.
Mitigations in v1: 256 KiB ciphertext cap, strict id/nonce/format
validation, no list endpoint. If abuse ever materializes, add Cloudflare
rate-limiting rules or a proof-of-work on create; the free quotas failing
closed (queries error until midnight UTC) is the backstop, and existing
rooms' data is not deleted by quota exhaustion. No auto-expiry: Yaro's
model says the link stays active while pins exist, so rooms are only
deleted by the creator removing every pin.

## API summary

    GET    /v1/rooms/:id   ciphertext + version, ETag polling, 404 if ended
    PUT    /v1/rooms/:id   create (base_version 0) / CAS update, write token
    DELETE /v1/rooms/:id   write token required; kills the link
    GET    /healthz

CORS allows only https://raggedybluebox.github.io (the hosted page). The
Android app is not subject to CORS. Responses are `no-store`.

## Integration checklist (next build, after 0.3.27)

- App: `aes-gcm`, `hkdf`, `sha2` crates; room id/key generation + storage;
  sync client (fetch/poll/PUT/DELETE, merge, offline queue); live-link
  encode/decode beside snapshot decode; delete-on-last-pin-removed.
- Page: parse `live1.` fragments, fetch + WebCrypto decrypt, poll with
  ETag, render mini-map + descriptions, ended-link state.
- Server: deploy per RUNBOOK.md, set the real sync origin in app + page.
- Verify live end to end with a test room before telling Yaro it works:
  create, partner fetch, add pin appears, remove all pins, link dead.
