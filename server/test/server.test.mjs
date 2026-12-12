// Local tests: handler behaviour with an in-memory store, plus an
// end-to-end simulation of the exact crypto the app (RustCrypto AES-256-GCM)
// and hosted page (WebCrypto AES-GCM) will use: encrypt room -> store
// ciphertext -> fetch -> decrypt -> same room; delete -> gone.
import { test } from "node:test";
import assert from "node:assert/strict";
import { createHandler } from "../src/index.js";

function memoryStore() {
  const rooms = new Map();
  return {
    async get(id) {
      const room = rooms.get(id);
      return room ? { ...room } : null;
    },
    async create(room) {
      if (rooms.has(room.id)) return false;
      rooms.set(room.id, { ...room });
      return true;
    },
    async update(id, baseVersion, fields) {
      const room = rooms.get(id);
      if (!room || room.version !== baseVersion) return false;
      rooms.set(id, { ...room, ...fields, version: room.version + 1 });
      return true;
    },
    async remove(id) {
      return rooms.delete(id);
    },
  };
}

const b64url = (bytes) =>
  Buffer.from(bytes).toString("base64url");
const unb64url = (text) => new Uint8Array(Buffer.from(text, "base64url"));

async function sha256Hex(text) {
  const digest = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(text));
  return [...new Uint8Array(digest)].map((b) => b.toString(16).padStart(2, "0")).join("");
}

// Mirrors DESIGN.md: key + room id in the link fragment; write token is
// HKDF(key, "quest-drop-write-v1"); AES-256-GCM, random 96-bit nonce,
// AAD = "quest-drop-live-v1:<roomId>:<version>".
async function makeClient() {
  const roomId = b64url(crypto.getRandomValues(new Uint8Array(16)));
  const keyBytes = crypto.getRandomValues(new Uint8Array(32));
  const key = await crypto.subtle.importKey("raw", keyBytes, "AES-GCM", false, [
    "encrypt",
    "decrypt",
  ]);
  const hkdfKey = await crypto.subtle.importKey("raw", keyBytes, "HKDF", false, [
    "deriveBits",
  ]);
  const writeTokenBytes = await crypto.subtle.deriveBits(
    {
      name: "HKDF",
      hash: "SHA-256",
      salt: new Uint8Array(0),
      info: new TextEncoder().encode("quest-drop-write-v1"),
    },
    hkdfKey,
    256,
  );
  const writeToken = b64url(new Uint8Array(writeTokenBytes));

  async function encryptRoom(room, version) {
    const nonce = crypto.getRandomValues(new Uint8Array(12));
    const ciphertext = await crypto.subtle.encrypt(
      {
        name: "AES-GCM",
        iv: nonce,
        additionalData: new TextEncoder().encode(
          `quest-drop-live-v1:${roomId}:${version}`,
        ),
      },
      key,
      new TextEncoder().encode(JSON.stringify(room)),
    );
    return { nonce: b64url(nonce), ciphertext: b64url(new Uint8Array(ciphertext)) };
  }

  async function decryptRoom(payload) {
    const plaintext = await crypto.subtle.decrypt(
      {
        name: "AES-GCM",
        iv: unb64url(payload.nonce),
        additionalData: new TextEncoder().encode(
          `quest-drop-live-v1:${roomId}:${payload.version}`,
        ),
      },
      key,
      unb64url(payload.ciphertext),
    );
    return JSON.parse(new TextDecoder().decode(plaintext));
  }

  return { roomId, keyBytes, writeToken, encryptRoom, decryptRoom };
}

function req(method, path, body, headers = {}) {
  return new Request(`https://sync.example${path}`, {
    method,
    headers: { "Content-Type": "application/json", ...headers },
    body: body === undefined ? undefined : JSON.stringify(body),
  });
}

test("end to end: encrypt, store, fetch, decrypt, update, delete", async () => {
  const handle = createHandler(memoryStore());
  const client = await makeClient();
  const room = {
    v: 2,
    sender_name: "Test Sender",
    partner_name: "Test Partner",
    missions: [
      { id: "pin-1", title: "Buy her flowers", details: "Bouquet", lat: 25.79, lon: -80.13 },
    ],
  };

  // Create (first pin).
  let enc = await client.encryptRoom(room, 1);
  let res = await handle(
    req("PUT", `/v1/rooms/${client.roomId}`, {
      base_version: 0,
      ...enc,
      write_verifier: await sha256Hex(client.writeToken),
    }),
  );
  assert.equal(res.status, 201);
  assert.equal((await res.json()).version, 1);

  // Fetch + decrypt (partner opens the link).
  res = await handle(req("GET", `/v1/rooms/${client.roomId}`));
  assert.equal(res.status, 200);
  assert.equal(res.headers.get("ETag"), '"1"');
  const fetched = await res.json();
  assert.deepEqual(await client.decryptRoom(fetched), room);
  // Server never saw plaintext.
  assert.ok(!fetched.ciphertext.includes("flowers"));

  // Conditional fetch: unchanged -> 304.
  res = await handle(
    req("GET", `/v1/rooms/${client.roomId}`, undefined, { "If-None-Match": '"1"' }),
  );
  assert.equal(res.status, 304);

  // Add a second pin (update with write token).
  room.missions.push({ id: "pin-2", title: "Get her coffee", lat: 25.8, lon: -80.12 });
  enc = await client.encryptRoom(room, 2);
  res = await handle(
    req("PUT", `/v1/rooms/${client.roomId}`, { base_version: 1, ...enc }, {
      Authorization: `Bearer ${client.writeToken}`,
    }),
  );
  assert.equal(res.status, 200);
  assert.equal((await res.json()).version, 2);

  // Stale writer loses the CAS race and must re-fetch/merge/retry.
  res = await handle(
    req("PUT", `/v1/rooms/${client.roomId}`, { base_version: 1, ...enc }, {
      Authorization: `Bearer ${client.writeToken}`,
    }),
  );
  assert.equal(res.status, 409);
  assert.equal((await res.json()).version, 2);

  // Wrong write token cannot overwrite or delete.
  res = await handle(
    req("PUT", `/v1/rooms/${client.roomId}`, { base_version: 2, ...enc }, {
      Authorization: "Bearer wrong-token",
    }),
  );
  assert.equal(res.status, 403);
  res = await handle(
    req("DELETE", `/v1/rooms/${client.roomId}`, undefined, {
      Authorization: "Bearer wrong-token",
    }),
  );
  assert.equal(res.status, 403);

  // Last pin removed -> delete -> link is dead.
  res = await handle(
    req("DELETE", `/v1/rooms/${client.roomId}`, undefined, {
      Authorization: `Bearer ${client.writeToken}`,
    }),
  );
  assert.equal(res.status, 204);
  res = await handle(req("GET", `/v1/rooms/${client.roomId}`));
  assert.equal(res.status, 404);
});

test("validation and routing", async () => {
  const handle = createHandler(memoryStore());
  assert.equal((await handle(req("GET", "/healthz"))).status, 200);
  assert.equal((await handle(req("GET", "/nope"))).status, 404);
  assert.equal((await handle(req("GET", "/v1/rooms/short"))).status, 400);
  const id = b64url(crypto.getRandomValues(new Uint8Array(16)));
  assert.equal((await handle(req("GET", `/v1/rooms/${id}`))).status, 404);
  // Oversized ciphertext rejected.
  const res = await handle(
    req("PUT", `/v1/rooms/${id}`, {
      base_version: 0,
      nonce: b64url(new Uint8Array(12)),
      ciphertext: "A".repeat(350_001),
      write_verifier: "0".repeat(64),
    }),
  );
  assert.equal(res.status, 400);
  // CORS preflight from the hosted page origin.
  const preflight = await handle(
    new Request(`https://sync.example/v1/rooms/${id}`, {
      method: "OPTIONS",
      headers: { Origin: "https://raggedybluebox.github.io" },
    }),
  );
  assert.equal(preflight.status, 204);
  assert.equal(
    preflight.headers.get("Access-Control-Allow-Origin"),
    "https://raggedybluebox.github.io",
  );
});
