# Live-link sync — deployment runbook

DONE Dec 12, 2026: Yaro created the account + `quest-drop-deploy` token
(Secure Vault), and deployment ran through the Cloudflare REST API:
workers.dev subdomain `raggedybluebox`, D1 `quest-drop-rooms`, schema
applied, Worker `quest-drop-sync` uploaded with D1 binding, workers.dev
enabled. Live origin: https://quest-drop-sync.raggedybluebox.workers.dev.
The steps below remain as the record / redeploy guide. No payment method
was required: Workers Free + D1 free tier need no credit card.

## Yaro's steps (only he can do these)

1. Create a free Cloudflare account: https://dash.cloudflare.com/sign-up
   Email + password, verify the email. Skip every paid-plan prompt; the
   Workers Free plan is automatic. Do not add a payment method.
   Note: if signing up with Google/GitHub/Apple, set a password afterwards
   (dash.cloudflare.com/forgot-password) — API token creation requires one.
2. Create an API token: https://dash.cloudflare.com/profile/api-tokens
   → Create Token → Custom Token, named `quest-drop-deploy`, with exactly
   these Account permissions (least privilege; the "Edit Cloudflare Workers"
   template omits D1, so add it explicitly):
   - Account → Workers Scripts → Edit
   - Account → D1 → Edit
   - Account → Account Settings → Read (lets Wrangler find the account id)
   Account Resources: include his account. No zone permissions needed
   (the Worker lives on workers.dev; no domain required).
3. Hand the token to Muse through the Secure Vault capture page when
   prompted. Never paste it in chat, never commit it anywhere.
4. Say done. Everything after this is Muse's job.

Alternative to steps 2–3, if Yaro prefers clicking to tokens: in the
Cloudflare dashboard, Workers & Pages → Create application → Import a
repository → authorize the Cloudflare GitHub App → select
RaggedyBlueBox/quest-drop → set root directory `server`, deploy command
`npx wrangler deploy` → Save and Deploy. Muse still needs the account id
+ D1 database id from the dashboard (or a token) to create the database
and apply the schema, so the token route is fewer total steps.

## Muse's steps (after token handoff)

1. `cd server && npm install` (Wrangler 4).
2. With `CLOUDFLARE_API_TOKEN` from Secure Vault (transient env only,
   never written to disk or repo):
   - `npx wrangler whoami` — confirm the account is Yaro's.
   - `npm run db:create` — creates D1 `quest-drop-rooms`; put the returned
     `database_id` and the `account_id` into `wrangler.toml` placeholders.
   - `npm run db:schema` — applies `schema.sql` remotely.
   - `npm test` — local handler + crypto simulation must pass.
   - `npm run deploy` — publishes `quest-drop-sync.<subdomain>.workers.dev`.
3. Verify live with a throwaway test room (script, not Yaro's data):
   create → fetch → decrypt matches → update → stale write 409 →
   wrong-token delete 403 → delete → fetch 404. Confirm `/healthz`.
4. Record the real sync origin in DESIGN.md + repo README; push the
   filled-in `wrangler.toml` (account/database ids are identifiers, not
   secrets; the API token never enters the repo).
5. Next app build integrates sync (see DESIGN.md checklist), updates the
   hosted page for `live1.` links, and re-verifies end to end on device
   before claiming live links work.

## Rollback / kill switch

- `npx wrangler delete quest-drop-sync` stops the API instantly; snapshot
  links and pairing codes keep working (they never depended on it).
- Deleting the D1 database destroys all room ciphertext permanently.
- Revoking the API token in the dashboard cuts off deploy access; the
  running Worker is unaffected.
