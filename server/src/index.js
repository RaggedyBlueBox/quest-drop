// Quest Drop live-link sync server — Cloudflare Worker + D1.
//
// Stores ONLY ciphertext, keyed by an unguessable room id. The room key
// never reaches this server: it lives in the share link's URL fragment,
// which browsers do not send. See DESIGN.md for the full model.
//
// API:
//   GET    /v1/rooms/:id   -> { version, nonce, ciphertext, updated_at } | 404
//                             ETag: "<version>"; If-None-Match -> 304
//   PUT    /v1/rooms/:id   -> create (base_version 0) or update (CAS)
//                             body { base_version, nonce, ciphertext,
//                                    write_verifier (create only) }
//                             updates require Authorization: Bearer <write token>
//                             -> { version } | 409 { version } on conflict
//   DELETE /v1/rooms/:id   -> Authorization: Bearer <write token> -> 204 | 404
//   GET    /healthz        -> { ok: true }
//
// The write token is derived client-side from the room key (HKDF). Only its
// SHA-256 hash (write_verifier) is stored, so knowing a room id (which the
// server necessarily sees) is not enough to overwrite or delete a room.
//
// No payload logging anywhere in this file. Keep it that way.

export const MAX_CIPHERTEXT_CHARS = 350_000; // ~256 KiB of ciphertext, base64url
export const ROOM_ID_RE = /^[A-Za-z0-9_-]{22}$/; // 128-bit random, base64url
const NONCE_RE = /^[A-Za-z0-9_-]{16}$/; // 96-bit nonce, base64url
const B64URL_RE = /^[A-Za-z0-9_-]+$/;
const ALLOWED_ORIGIN = "https://raggedybluebox.github.io";

function corsHeaders(request) {
  const origin = request.headers.get("Origin");
  const headers = {
    "Access-Control-Allow-Methods": "GET, PUT, DELETE, OPTIONS",
    "Access-Control-Allow-Headers": "Authorization, Content-Type, If-None-Match",
    "Access-Control-Expose-Headers": "ETag",
    "Access-Control-Max-Age": "86400",
    Vary: "Origin",
  };
  if (origin === ALLOWED_ORIGIN) {
    headers["Access-Control-Allow-Origin"] = origin;
  }
  return headers;
}

function json(request, status, body, extra = {}) {
  return new Response(JSON.stringify(body), {
    status,
    headers: {
      "Content-Type": "application/json",
      "Cache-Control": "no-store",
      "X-Content-Type-Options": "nosniff",
      ...corsHeaders(request),
      ...extra,
    },
  });
}

async function sha256Hex(text) {
  const digest = await crypto.subtle.digest(
    "SHA-256",
    new TextEncoder().encode(text),
  );
  return [...new Uint8Array(digest)]
    .map((b) => b.toString(16).padStart(2, "0"))
    .join("");
}

function timingSafeEqual(a, b) {
  if (a.length !== b.length) return false;
  let diff = 0;
  for (let i = 0; i < a.length; i++) diff |= a.charCodeAt(i) ^ b.charCodeAt(i);
  return diff === 0;
}

async function authorized(request, room) {
  const header = request.headers.get("Authorization") || "";
  const token = header.startsWith("Bearer ") ? header.slice(7) : "";
  if (!token || token.length > 200) return false;
  return timingSafeEqual(await sha256Hex(token), room.write_verifier);
}

// Store interface (D1 in production, in-memory map in tests):
//   get(id)                    -> room | null
//   create(room)               -> bool (false if id already exists)
//   update(id, baseVersion, fields) -> bool (false on version conflict)
//   remove(id)                 -> bool
export function createHandler(store) {
  return async function handle(request) {
    const url = new URL(request.url);
    const parts = url.pathname.split("/").filter(Boolean);

    if (request.method === "OPTIONS") {
      return new Response(null, { status: 204, headers: corsHeaders(request) });
    }
    if (url.pathname === "/healthz" && request.method === "GET") {
      return json(request, 200, { ok: true });
    }
    if (parts.length !== 3 || parts[0] !== "v1" || parts[1] !== "rooms") {
      return json(request, 404, { error: "not_found" });
    }
    const id = parts[2];
    if (!ROOM_ID_RE.test(id)) {
      return json(request, 400, { error: "bad_room_id" });
    }

    if (request.method === "GET") {
      const room = await store.get(id);
      if (!room) return json(request, 404, { error: "room_not_found" });
      const etag = `"${room.version}"`;
      if (request.headers.get("If-None-Match") === etag) {
        return new Response(null, {
          status: 304,
          headers: { ETag: etag, ...corsHeaders(request) },
        });
      }
      return json(
        request,
        200,
        {
          version: room.version,
          nonce: room.nonce,
          ciphertext: room.ciphertext,
          updated_at: room.updated_at,
        },
        { ETag: etag },
      );
    }

    if (request.method === "PUT") {
      let body;
      try {
        body = await request.json();
      } catch {
        return json(request, 400, { error: "bad_json" });
      }
      const { base_version, nonce, ciphertext, write_verifier } = body ?? {};
      if (
        !Number.isInteger(base_version) ||
        base_version < 0 ||
        typeof nonce !== "string" ||
        !NONCE_RE.test(nonce) ||
        typeof ciphertext !== "string" ||
        ciphertext.length === 0 ||
        ciphertext.length > MAX_CIPHERTEXT_CHARS ||
        !B64URL_RE.test(ciphertext)
      ) {
        return json(request, 400, { error: "bad_room_payload" });
      }
      const now = new Date().toISOString();

      if (base_version === 0) {
        if (
          typeof write_verifier !== "string" ||
          !/^[0-9a-f]{64}$/.test(write_verifier)
        ) {
          return json(request, 400, { error: "bad_write_verifier" });
        }
        const created = await store.create({
          id,
          version: 1,
          nonce,
          ciphertext,
          write_verifier,
          updated_at: now,
        });
        if (!created) {
          const room = await store.get(id);
          return json(request, 409, { error: "version_conflict", version: room?.version ?? 0 });
        }
        return json(request, 201, { version: 1 });
      }

      const room = await store.get(id);
      if (!room) return json(request, 404, { error: "room_not_found" });
      if (!(await authorized(request, room))) {
        return json(request, 403, { error: "bad_write_token" });
      }
      const updated = await store.update(id, base_version, {
        nonce,
        ciphertext,
        updated_at: now,
      });
      if (!updated) {
        const current = await store.get(id);
        return json(request, 409, {
          error: "version_conflict",
          version: current?.version ?? 0,
        });
      }
      return json(request, 200, { version: base_version + 1 });
    }

    if (request.method === "DELETE") {
      const room = await store.get(id);
      if (!room) return json(request, 404, { error: "room_not_found" });
      if (!(await authorized(request, room))) {
        return json(request, 403, { error: "bad_write_token" });
      }
      await store.remove(id);
      return new Response(null, { status: 204, headers: corsHeaders(request) });
    }

    return json(request, 405, { error: "method_not_allowed" });
  };
}

// D1-backed store. Compare-and-swap is a single conditional UPDATE, so two
// people adding pins at the same moment cannot silently overwrite each
// other: the loser gets 409, re-fetches, merges, and retries (DESIGN.md).
export function d1Store(db) {
  return {
    async get(id) {
      return db
        .prepare(
          "SELECT id, version, nonce, ciphertext, write_verifier, updated_at FROM rooms WHERE id = ?",
        )
        .bind(id)
        .first();
    },
    async create(room) {
      const result = await db
        .prepare(
          "INSERT OR IGNORE INTO rooms (id, version, nonce, ciphertext, write_verifier, updated_at) VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(room.id, room.version, room.nonce, room.ciphertext, room.write_verifier, room.updated_at)
        .run();
      return result.meta.changes === 1;
    },
    async update(id, baseVersion, fields) {
      const result = await db
        .prepare(
          "UPDATE rooms SET version = version + 1, nonce = ?, ciphertext = ?, updated_at = ? WHERE id = ? AND version = ?",
        )
        .bind(fields.nonce, fields.ciphertext, fields.updated_at, id, baseVersion)
        .run();
      return result.meta.changes === 1;
    },
    async remove(id) {
      const result = await db.prepare("DELETE FROM rooms WHERE id = ?").bind(id).run();
      return result.meta.changes === 1;
    },
  };
}

export default {
  async fetch(request, env) {
    return createHandler(d1Store(env.DB))(request);
  },
};
