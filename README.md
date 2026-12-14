# 💌 Quest Drop

**Send small quests to your partner, pinned on a map.** ✨

Tap a spot on the map 📍, write a small mission — bring flowers 🌸,
grab coffee ☕, pick her up 🚗, plan a date night 🌙 — choose a
reward in hearts ❤️, and send one private link. Your partner opens
the link, sees the quest and the pin, and can add quests of their
own. That's it. No account, no sign-up, no feed, no ads.

## 🎮 How it works

1. 📍 **Tap the map** — the pin drops exactly where your finger
   lands. Drag to move around, pinch or double-tap to zoom.
2. ✍️ **Write the quest** — a title, a few details, a type
   (errands, fitness, driving, shopping, food, dates, gifts, home)
   and a reward of 1, 2, or 3 hearts.
3. 🔗 **Share the link** — send it however you like. Anyone with
   the full link can open the room, and only them: the link is
   end-to-end encrypted 🔐, so the server only ever stores
   scrambled text it cannot read.
4. 🗂️ **Come back any time** — every session is saved in
   `HISTORY` in the three-dots menu, like your chat list. Resume
   one, start a new one, or delete one (its link expires).

## 🌆 The map

A city map in two styles: **day** ☀️ and **night** 🌃. The app
remembers your choice. Street names stay readable while you zoom. Map data: OpenFreeMap © OpenMapTiles,
data © OpenStreetMap contributors.

## 📱 Get it

Download the newest APK from
[Releases](https://github.com/RaggedyBlueBox/quest-drop/releases)
and open it on your Android phone (Android 8 / API 26 or newer).
Android may ask you to allow installing from your browser — that's
normal for apps shared outside the Play Store. These builds are
debug-signed pre-releases.

## 💡 Good to know

- 🔐 **Private by design** — no account, no tracking, no public
  listing of quests. A room exists only inside its link.
- 📍 **Pins stay put** — every quest pin stays on the map, and
  only a clean tap drops one. Dragging, pinching, and zooming
  never drop or move a pin by accident.
- 🧹 **Clean ending** — delete the last pin and the whole room
  and its link are gone, ready for a brand-new one.

---

Copyright (c) 2026 RaggedyBlueBox
Licensed under the MIT License. See [LICENSE](LICENSE).

This is an unofficial, fan-made app. It is not affiliated with,
endorsed by, or sponsored by Rockstar Games or Take-Two Interactive.
It contains no Rockstar / GTA game assets, logos, or artwork. All
code, icons, and artwork in this repo are original.

## Author

RaggedyBlueBox

## What it is

A clean-room rebuild of the behaviour of the "Send Him GTA
Missions" / QUEST DROP web app on
`dangertesting.com/apps/gta-6-missions`, rewritten from scratch in
Rust. That original is a web app, not an APK — there was nothing to
decompile. This repo recreates its observed behaviour only: no
original code, CSS, images, or assets were fetched or copied.

## Features

- **Straight into the map** (v0.3.25) — no start screen. Launch
  lands on the full-screen map with the search pill, a three-dots
  menu beside it (holding `OPEN A LINK`, `HISTORY`,
  `START A NEW SESSION`, the day/night map toggle, the credit,
  and the version), and the collapsed bottom sheet.
- **Quest creator** — your name (avatar = first initial on a pink
  square), partner's name, optional profile photo (picked on-device,
  path stored locally, never uploaded), quest title, quest details,
  type (Errands, Fitness, Driving, Shopping, Food, Dates, Gifts,
  Home), and reward (1, 2, or 3 hearts).
- **Quest ideas** — 8 preset pills (Flowers, Coffee, Dessert,
  Dinner, Date night, Pick her up, Groceries, Walk). Tapping one
  fills the quest, details, type, and reward.
- **Map** — a real vector map (v0.3.29): OpenFreeMap vector tiles
  decoded and drawn on-device in Rust (no Leaflet, no WebView, no
  copied map code) in an original Vice City style, with a day +
  night toggle in the three-dots menu (night first, choice
  remembered). Street names are drawn as glyph outlines at native
  size, so they stay crisp and readable at every zoom. The map is
  the star: it fills the whole
  creator screen, edge-to-edge to the top. **Tap anywhere on it to
  drop a manual pin** at that exact spot, drag to pan, pinch or
  double-tap to zoom (no zoom buttons — the top bar is gone in
  v0.3.8; the centre `DROP PIN HERE` button is gone in v0.3.37 —
  the tap itself is the pin). The pin
  reverse-geocodes to a place label (e.g. "1491 Lincoln Terrace").
  Default view is the Miami Beach / Venetian Islands area.
  Attribution: OpenFreeMap © OpenMapTiles, data © OpenStreetMap
  contributors (shown on the map).
- **Persistent multi-pin room** (v0.3.27) — every quest pin
  stays on the map, all visible at once; add another pin and
  another. The room/link identity persists while at least one
  pin exists; a new link is generated only when the creator
  removes every single pin, then everything resets. A pin
  drops only on a clean tap — pan, pinch, zoom, and fling never
  drop or move one. Inside a share link, a schematic mini-map
  shows all the pins with their descriptions (no tile servers,
  zero external requests).
- **Place search** — an Apple Maps-style search bar floats over
  the top of the map (v0.3.8 — the old in-sheet search field is
  gone, so there is exactly one search field). In v0.3.22 the top
  pill is a real TextInput again (it sits below the Android
  status-bar touch region, so taps at every point of the pill land
  focus — see v0.3.21/v0.3.22), and the sheet shows the pinned
  address as a read-only note instead of a second search. Real
  search via Nominatim (nominatim.openstreetmap.org), with a clear
  User-Agent `QuestDrop/0.3.8 (RaggedyBlueBox)`. As you type, a suggestion
  list drops down under the bar; tapping one pins that place and
  recentres the map on it. If search finds nothing, pan the map
  and drop a pin manually.
- **Sent quests** — title, date/time, "Dropped pin" when pinned,
  `SENT` badge, Copy link, and Delete per quest.
- **Validation** — empty name/title: "Please fill out this field.";
  no pin: "Pick a location first: search for a place or tap the
  map."; on success: "Quest saved and link copied. Send it to your
  partner." After sharing, the quest title clears; names, details,
  type, and reward stay.

## Sharing, sessions, and links

- **Sessions are the way back into a room** (v0.3.28, pairing
  codes removed v0.3.30): the three-dots menu's `HISTORY` lists
  every saved session like AI chat history — tap one to resume
  it with its pins, names, and quests; `START A NEW SESSION`
  begins fresh without destroying the rest. Removing every pin
  deletes that session and expires its link (deleting the last
  pin asks first, v0.3.30).
- **The live link is the invite** (v0.3.28): your partner opens
  the link, sees all the quests and pins, and both of you can
  add pins under the same link; it updates for both people.
  The link carries an unguessable room id plus a 256-bit
  decryption key in its fragment; the sync server stores only
  ciphertext. `OPEN A LINK` in the menu pastes a link that
  would not tap open. Old snapshot links still open too.
- **Pairing codes are gone** (v0.3.30). The old
  `DROP-AAAA-AAAA-AAAA` code never paired anything: entering it
  only reopened a room already saved on the same device. It
  could not join a room from another phone — 12 characters is
  60 bits, and the live link's key cannot fit in a short code
  without weakening the encryption. The code survives only as
  the internal storage key naming a room's local files, so
  existing sessions keep working. Website `QD-` codes remain
  rejected.
- **The link-bug fix:** the original web app's direct link was
  buggy and opened with "Invalid link." Quest Drop fixes this
  deliberately — a share link embeds the whole room payload as
  base64url JSON in the fragment. Since v0.3.26 the copied link is
  `https://raggedybluebox.github.io/quest-drop/#<payload>`: an
  https link messaging apps make tappable, opening a small hosted
  page (the `gh-pages` branch of this repo) that decodes the
  fragment locally, shows the quests, and offers a button that
  opens the room in the app via `questdrop://r#<payload>`. Older
  `questdrop://r#<payload>` (v0.3.25) and
  `https://questdrop.app/r#<payload>` links still decode.
- **Link privacy:** anyone with the full link can open it,
  whenever it was created — and nobody else can find the quest.
  The payload lives only in the URL fragment, which browsers
  never send to the host, so no quest data reaches GitHub or any
  server and nothing is stored server-side. The page is
  `noindex`, makes zero external requests (no analytics, no
  tracking, no external fonts/scripts/images), and there is no
  listing of quests anywhere. It is a private link between two
  people. See `src/share.rs`, `src/deeplink.rs`, and
  `docs/hosted-link/`.

## No server, no account (v0.1.1 — deliberate)

Rooms persist as local JSON on the device, one file per room,
keyed by an internal code (`quest-drop-data/room-DROP-....json`,
or `$QUEST_DROP_DATA_DIR` when set). See `src/storage.rs`.
Sessions history resumes them on this device; a share/live
link carries the room to your partner's device. (Live-link
sync arrived in v0.3.28 — end-to-end encrypted, ciphertext
only on the server.)

## Foldables and tablets

Explicit support, not an afterthought:

- **Adaptive Slint layout** (`ui/app.slint`): single column below
  600px; the big map sits full-width at the top, and below it the
  form + sent/share panes sit side-by-side at 840px and up;
  centred max-width on tablets. The 600–840px range (a folded
  foldable, a small tablet) stays single-column so nothing is
  squeezed.
- **AndroidManifest** (`android/app/src/main/AndroidManifest.xml`):
  `resizeableActivity="true"`, `supports-screens` for large /
  xlarge, and `configChanges` covering `screenSize`,
  `smallestScreenSize`, `screenLayout`, `orientation`,
  `keyboardHidden`, `density`, and `layoutDirection`. Folding,
  unfolding, and rotating do **not** destroy and recreate the
  Activity, so the Slint Rust state (draft quest, pin, room)
  survives the posture change and the layout simply reflows the
  same live state into the new width.
- `Cargo.toml` declares `min_sdk = 26`, `target_sdk = 35`.

## Project layout (v0.2.2)

```text
src/main.rs       Desktop entry — calls bridge::run_ui()
src/lib.rs        Crate root — android_main() on Android (sets the
                  Android data dir, then slint::android::init)
src/bridge.rs     Slint <-> Rust core wiring (all callbacks, tiles)
src/models.rs     Room, Mission, QuestType, Reward, validation
src/presets.rs    The 8 quest-idea presets
src/room.rs       Pairing-code generate / format / validate, room create
src/share.rs      Share-link encode / decode (base64url JSON) — the link fix
src/storage.rs    Local JSON save / load, keyed by pairing code
src/map.rs        Tile math, keyless OSM tile URLs, Nominatim
src/tiles.rs      Tile fetch, vibrant pink-toned grading, row-sized tile grid -> Slint MapTile models
ui/app.slint      The native UI (Start / Rejoin / Creator, map, toasts)
build.rs          slint_build::compile("ui/app.slint")
android/...       AndroidManifest.xml (NativeActivity) + icon resources
docs/dioxus-legacy/  Archived Dioxus UI (NOT in the build)
```

Package id: `com.raggedybluebox.gtamissions`
App name: `Quest Drop` · Version: `0.3.37`
Min SDK 26 · Target SDK 35

## v0.3.37 — tap is the pin + seamless dots (Dec 14, 2026)

Yaro: remove the DROP PIN HERE button dropping a pin in
the middle — just tap where you want the pin, and it
should land right there, dynamic and responsive. The
centre button, its callback, and its Rust handler are
deleted; the space it covered is tappable map again.
A pin now drops at the PRESS point of a clean tap, not
the release point, so finger drift inside the 10px tap
threshold cannot shift it (audit: map rectangle and
MapLibre view are both full-screen, unprojection is
fraction x view size, GeoJSON pins are circle layers
centred on the coordinate at 7-decimal precision — no
offset anywhere in the chain). The pin still shows the
instant the finger lifts; only the toast/label wait out
the double-tap window, trimmed 520ms to 510ms (500ms
window + 10ms). One touch, one tap is unchanged: drag,
pinch, double-tap, zoom-drag, and sheet/search/menu
taps never drop a pin. The three dots lose their
boundaries: no divider, no inset circle, no border, no
shading — just the dots on the search pill's own
material, flowing together with the pill in day and
night, same invisible 52px touch target, search text
still stops clear of them, pressed feedback is the dots
turning pink. Verified: cargo tests 122 passed (2 ignored),
GestureStream JVM sequence tests 42 checks, APK
33,138,490 bytes, versionCode 45, sha256
9c01002dee03e575c2b41e24e5c88f575bae74b2997d757b4224badb53c3be31.
Ramus (720x1616): launch straight to night map, no
centre button, seamless dots; tap at (0.30, 0.45)
dropped the pin centred on that exact spot with a
reverse-geocoded label; drag panned with the pin glued
to its street; dots opened the menu (v0.3.37); MAP
toggle switched night to day with the dots still
seamless; search typed with suggestions and text clear
of the dots; HISTORY clean; day theme persisted across
relaunch; zero FATAL in logcat. Ramus cannot pinch,
and live-link/popup flows were not re-driven this
round (unchanged paths, unit-tested) — pinch feel and
partner live sync still need Yaro's phone.

## v0.3.36 — gesture fixes + session trash (Dec 13, 2026)

Yaro's real phone on 0.3.35: double-tap zoom sometimes
zoomed out briefly then in, pinch felt removed, and a big
dot sat in the middle of the map. Root causes: (1) two
zoom owners — MapLibre's native double-tap/quick-zoom
detectors (fed by forwarded tap pairs) AND Rust's armed
double-tap/zoom-drag, whose 10px activation read thumb
drift landing the second tap as drag-down = zoom out.
Native double-tap/quick-zoom are now disabled; Rust is
the single owner (monotonic 300ms focal animate), and
zoom-drag needs a deliberate 28px drag with
deadzone-compensated scale, settling to the exact whole
zoom on release. (2) Pinch stream was killed by Slint's
single-pointer TouchArea cancel forwarded into it; Rust
now suppresses single-touch forwards while multi-touch
forwards, and the pure-Java `GestureStream` sanitizer
recovers from inconsistent streams (leaked UP mid-pinch,
missing DOWN, stale stream) instead of dropping the
gesture — sequence-tested on the desktop JVM in the build
(42 checks; Ramus cannot pinch). (3) The centre target
ring/dot is removed; pins appear only where dropped.
Plus: HISTORY rows get a trash icon — confirmation popup
("Delete this session? Its link will expire..."), delete
removes the session locally and deletes its live server
room (offline deletes queue/retry), deleting the current
session resets fresh, and staying on HISTORY makes bulk
deleting trash-confirm-repeat. Needs Yaro's phone: pinch
zooms again, double-tap monotonic, photo-smooth feel.

## v0.3.35 — zoom crash fix (Dec 13, 2026)

Yaro's real phone crashed specifically while zooming in
0.3.34 (Ramus passed; it cannot pinch). Root cause,
bytecode-proven in the MapLibre 13.8.0 AAR:
`animateCamera(update, 0)` throws
`IllegalArgumentException: Null duration passed into
animateCamera`, and the v0.3.34 pinch / one-finger
zoom-drag path called exactly that per gesture update,
uncaught on the main thread. Fixes: pinch now forwards
the real two-pointer MotionEvent sequence (vendored
backend change 5) to MapLibre's native pinch detector;
one-finger zoom-drag uses coalesced
`setZoom(getZoom() + delta, focal, 0)` (anchor fixed,
duration 0 legal); a Java gesture state machine drops
inconsistent synthesized event streams; every Java entry
point is try/catch guarded and camera values are
clamped/finite-checked in Rust and Java; MapLibre/Vulkan
init failure reports `mapFailed` and Rust degrades to
the CPU vector renderer (Vulkan uses-feature now
optional). One touch, one tap = pin unchanged.
Needs Yaro's phone: pinch / double-tap-drag zoom no
longer crashes, photo-smooth feel.

## v0.3.34 — MapLibre arc (Dec 13, 2026)

Yaro approved the MapLibre arc: whatever it takes for
photo-smooth zoom. Android now renders the map with the
MapLibre Native Vulkan SDK (13.8.0) under the translucent
Slint surface — a continuous GPU camera instead of the CPU
cell grid, which remains the desktop/fallback renderer.
Bundled original Vice City day + night styles (OpenFreeMap
source, attribution pill always visible; night lead, toggle
persisted), street-name labels generous at every zoom.
Rust still owns everything else: gesture classification
(one touch, one tap = pin; second finger poisons every pin
path before Slint dispatch), sessions/history, live links,
search, sheet, engraved search pill. Map gestures forward
to MapLibre as synthesized MotionEvents (pan/fling/
double-tap native detectors); pinch and one-finger
double-tap-drag drive continuous fractional zoom anchored
at the fingers/tap. Quest + draft pins are GeoJSON layers
(type colours, numbered, done dimmed) tracking the camera.
Ambient tile cache (MapLibre default; the explicit
OfflineManager cap call was removed during blank-map
bisect and not re-added). First device builds rendered
blank: root cause was the Slint map rectangle's opaque
background (#261642 night / #ffcde2 day) painting over
the MapView — style, engine, and network were fine all
along; the rectangle is transparent when MapLibre is
active. Ramus full retest (70 screenshots): night + day
tiles/street names crisp, pan/fling no pin, clean-tap
GeoJSON pin, double-tap zoom no pin, search recentre,
share/second pin/DONE/history/resume/last-pin popup,
theme persistence, zero FATAL/ANR.
APK both-ABI 32,577,338 bytes deflated (was 20.8MB CPU
renderer), sha256 0e09dd4b; arm64-only would be smaller.
Tests 119 passed.
Unproven until Yaro's phone: pinch feel, photo-smooth
judgement, partner live round trip. Raw multi-pointer
forwarding through the vendored backend (change 5) is
designed + compile-verified as the next step if pinch
feel needs native detectors (docs/vector-map.md).

## v0.3.33 — pinch-pin root fix, loading + jitter (Dec 12, 2026)

Yaro's real phone after 0.3.32: still super jittery, loading
super slow, pinch randomly dropping pins, zoom must feel
like smoothing in/out of a photo. Root causes, measured:
render was ~89-93ms/cell on desktop release with a real
Miami tile (40-cell grid = seconds of CPU on a phone);
relaunch/revisit re-rendered every cell (only source .pbf
was cached); every pan commit replaced the whole tile
model; cell completions applied one by one mid-gesture;
zoom refine crossfaded (ghosted labels); TileJSON discovery
sat on the first-fetch critical path; release profile was
size-optimised. And Slint's TouchArea is single-pointer
while the pinch recogniser fires only after a movement
threshold, so a staggered two-finger zoom could arrive as
a clean tap before any pinch event.

Fixes: OS-level multi-touch hook in the vendored backend —
the second finger poisons every pin path before Slint
dispatch, with 700ms suppression after the staggered lift;
one touch, one tap, only. Rendered-cell disk cache (exact
pixels, deflated, LRU): relaunch/pan revisit/theme toggle
back serve from disk with no re-render. Batched road
strokes (grouped by width/colour; fills stay per-feature
because batched EvenOdd XOR-cancelled merged-neighbour
overlaps into cell-edge bands), opt-level
3, HTTP/2 tile fetches, TileJSON off the critical path +
startup warm-up. Incremental tile-model row updates,
frame-budgeted cell application (max 6/frame), layer B
held until complete then swapped in one aligned frame with
no crossfade, pan commit at 0.95 tile. Render measured
after: 23.3ms/cell at phone size 384px (was 93.4), 27.8ms
at 512px (was 88.6) — about 4x. Tests 118 passed.

Architecture, honestly: the cell grid scales as one layer
under the fingers, but refine is still CPU rasterisation,
not a continuous GPU camera. The MapLibre Native
compositing proof ran on device in parallel: GO — MapView
under translucent Slint, continuous fractional zoom median
16ms frames, no tile holes; pinch forwarding through the
backend fork is the one unproven piece, arm64-only release
~35MB, ~3 builds to integrate (docs/vector-map.md).
Real-phone pinch/pan/zoom feel remains Yaro's judgement.

## v0.3.32 — smoothness + double-tap pin fix (Dec 12, 2026)

Yaro on his real phone: moving/zooming was "really sluggish,
jittery and weird", and the double-tap zoom gesture was
"leaving pins... it's a gesture not a single tap". Both fixed
at the root:

Gesture: a clean tap now shows the pin instantly but commits
(toast + label) only after the double-tap window, so a
double-tap, double-tap-hold-drag, or pinch restores pin,
label and toast exactly — no pin left behind. The double-tap
window is 500ms / 48px measured to the second press (was
400ms / ~14px release-to-release, which a held or
thumb-offset second tap missed). An armed second press zooms
on release whatever its duration.

Smoothness, measured: cell render was ~233ms/cell end-to-end
on desktop release (1536px canvas for a 512px cell, full-cell
margin). Now 46.9ms/cell at 512px and 38.5ms/cell at the new
phone render size (384px = the cell's physical pixels,
rounded up; labels unchanged). Canvas margin is 48px —
label judgement still uses the full-cell expanded view, so
seam agreement is identical (seam test passes). Geometry is
culled to the canvas, road paths build once for
glow/casing/fill. Pan commits reuse cached Slint images (was
~31MB of pixel copies + 40 texture uploads per commit on the
UI thread), cached cells clone by refcount, stale-generation
renders abort, and prefetch is idle-only (900ms quiet, ring +
zoom+1 centre, 2 workers, generation-cancelled — was ~110
cell renders after every refresh, saturating the CPU while
the finger moved). Hot-path logging removed from release.

## v0.3.31 — engraved menu dots, one-finger zoom, lightweight (Dec 12, 2026)

The three dots are engraved into the search pill itself (Yaro:
"I don't like that the three dots are separate from the rounded
search pill"). One rounded pill: search field on the left, a
44px inset circle in a deeper shade of the pill's own material
at the right end, split by a hairline divider, 52px touch
target inside the pill bounds. Search typing, suggestions and
focus are untouched — the button covers only reserved space at
the field's right end. Menu unchanged: OPEN A LINK, HISTORY,
START A NEW SESSION, MAP day/night, credit.

One-finger zoom, Google Maps style: double-tap and hold the
second tap, drag up to zoom in, down to zoom out, back toward
the start to zoom back — continuous, anchored at the tap,
release commits the nearest zoom step. Plain double-tap still
zooms in one step; neither drops or moves a pin. Feel still
needs a real phone to judge.

Dynamic resizing verified on desktop at 360x740, 480x900,
900x480 landscape and 1280x800 tablet/desktop, day and night:
pill, menu, attribution, sheet/side-panel and DROP PIN HERE
reposition cleanly; the existing 250ms geometry watcher
re-tiles at the new size/scale on rotation and fold/unfold.

Lightweight audit, measured: the 0.3.30 APK was 40.4 MB and
99.97% two uncompressed native libraries. The manifest already
extracts native libs at install, so storing them uncompressed
bought nothing — they are now deflated in the APK. The `rand`
and `uuid` crates are gone (OsRng, already linked for live-link
crypto, does both jobs) and `image` is a dev-dependency (only
the ignored PNG-dump test used it). Everything in the app is
Rust + Slint; the only non-Rust pieces are the 29-line Android
activity glue, the hosted link page and the sync Worker, which
are websites/server by necessity and not part of the app.

Suggested next, not done (trade-offs for Yaro): per-ABI APKs
or an AAB so phones download only arm64 (~9.4 MB total);
Slint feature trims in the vendored backend (drop svg /
image-decoders, est. 0.5-1.5 MB per ABI, needs a device smoke
test); panic=abort (est. 0.5-1.5 MB per ABI, panics become
hard crashes with less diagnostics); replace reqwest with ureq
(est. 0.8-2 MB per ABI, live sync retest); render-margin
architecture so vector cells rasterize less area (est. 3-6x
less raster work, touches seam logic, highest runtime payoff);
one shared HTTP client instead of three; Inter font subsetting
(saves ~0.5 MB per ABI but non-Latin place names would tofu).

## v0.3.30 — polish, pairing codes removed, last-pin confirmation (Dec 12, 2026)

Ramus 0.3.29 cosmetics, fixed: (1) day mode's status-bar strip
no longer cuts a dark seam across the map — the scrim follows
the map theme and the window background follows it too, so
Android picks a dark clock in day and a white clock at night;
(2) street names no longer clip at cell seams — the render
margin is a full cell (was half), neighbouring source tiles
are merged so edge labels see the same data on both sides,
label ranking is deterministic by global position, and
same-name dedupe is local instead of consuming the name for a
copy in the margin (regression-tested with a seam-crossing
label); (3) search text and suggestions clear on resume,
start-new, delete-last reset, and leave; (4) the collapsed
sheet refreshes from the resumed session (newest pin's
address, clean draft title/details) and follows live sync;
(5) the toast sits below the sheet header when expanded
instead of covering it and "< Leave room"; (6) tap-after-pan
root-caused — a pan's release never reached the gesture
classifier, so the next tap poisoned itself as a phantom
second finger and only the retry dropped a pin. Every map
release is now reported, with a stale-press guard behind it
(regression-tested).

Pairing codes removed (Yaro, Dec 12, 2026): they only ever
reopened a room saved on the same device and could never join
a live room from another phone without weakening the
encryption, so `COMING BACK` and the code display/copy are
gone. Sessions `HISTORY` resumes rooms, the live link invites
your partner (who sees all quests and can add pins), and
`OPEN A LINK` pastes a link that will not tap open. Old links
still open; the `DROP-` code remains only as the internal
storage key so existing sessions keep working.

Deleting the last pin now asks first — "Delete this last pin?
This session and its link will expire. You'll need to make a
new one." Cancel keeps everything untouched; Delete runs the
existing reset (server room deleted, session leaves history).
Non-last deletes never prompt.

## v0.3.29 — straight vector map, day + night (Dec 12, 2026)

Yaro's call after the style samples: go straight vector, no easy
shortcuts, no raster-remap fallback. Both serious routes were
spiked with proof-of-life — MapLibre Native MapView embedded in
the manual build (packaging proven, +25 MB, compositing under
Slint unproven without a device round) and an on-device Rust
vector renderer in the existing grid. The renderer won for this
build: same verified gestures/pins/sessions/live links, no APK
growth, labels as crisp as the prototype samples. Full evidence
and honest limits: [`docs/vector-map.md`](docs/vector-map.md).

What changed: OpenFreeMap vector tiles (free, keyless) decoded
and drawn on-device in Rust (`src/vector.rs`) — water, land,
parks, buildings, road hierarchy with glow/casing, place/road/
water/POI labels rotated along roads with halos, collision and
same-name dedupe. Day and night styles both built; night is the
first-run default, `MAP: NIGHT` / `MAP: DAY` in the three-dots
menu switches, and the choice is remembered. Attribution is
always visible on the map: OpenFreeMap © OpenMapTiles, data ©
OpenStreetMap. Caching is ambient-only (viewed source tiles,
LRU, 1600 files / 48 MB caps, max 4 parallel fetches, unique
User-Agent, TileJSON template discovery at most daily).

Honest limits: vector source stops at zoom 14, so deeper zooms
overzoom crisply without new street detail; label placement is
simpler than MapLibre's (no curved labels); POI labels limited;
house numbers omitted. Real-phone pinch feel, pan smoothness,
and style judgement still need Yaro's phone.

## v0.3.27 — pin only on a clean tap, live pinch, persistent multi-pin room, Vice City grade, hosted mini-map (Dec 12, 2026)

Yaro installed 0.3.26 on his real phone and reported: the map
still does not zoom or move really fast and freely, the GTA 6
style is close but not really there, dropping a pin responds to
literally every touch including zooming, and the share link
opens but has no pin on it. His room model, in his words:
whenever you leave a pin and share it, it keeps staying on the
map; you can add another pin and another pin; inside the link
people see a little map with all the pins and the descriptions
for every pin; a new link is only generated when the original
person removes every single pin — only then the whole link is
removed, all the pins are removed, and everything resets.

### Pin drops ONLY on a clean tap (headline)

Root causes in the old map TouchArea: no press-active guard (a
release with no press on the map still dropped a pin — the
Leave room release-through stray pin from the 0.3.26 test), no
duration limit, no release-displacement check (a coalesced
flick could drop a pin at its endpoint), a second finger down
reset the drag flag instead of poisoning the gesture, and the
pinch handler was never consulted.

Now a pure, unit-tested classifier (`map::MapGesture`) decides:
single finger, press seen on the map, travel at most 10px
(tightened from 16px), duration at most 500ms, no second
finger, no pinch. Pan, pinch, zoom, fling, long-press, and
sheet/header release-through all end Ignored/Pan and can never
drop or move a pin. The Slint side mirrors the same thresholds
for pan routing; Rust re-checks before any pin drops, so
neither layer alone can drop one. Double-tap zoom restores the
pin (and its label) to exactly where it was before the first
tap, then zooms toward the tap point — zooming never moves a
pin. A generation guard stops the first tap's late
reverse-geocode label overwriting the restored one.

### Faster, freer map

- **Live pinch**: the tile layer scales continuously under the
  fingers (no tile work per event, no animation lag) and the
  nearest whole zoom step commits on release, animating from
  wherever the fingers left it. The old whole-step-per-threshold
  pinch with a 250ms ease-in-out per step is gone.
- **Snappier zoom**: scale animation 250ms ease-in-out ->
  160ms ease-out driven from Rust; layer crossfade 250 -> 140ms;
  swap sleeps 350+350 -> 170+170ms. A pinch released back onto
  the same zoom just glides back with zero tile work.
- **Freer pan/fling**: centre commits at 3/4 tile instead of
  half (fewer tile-model rebuilds mid-drag), fling decay
  0.94 -> 0.965 per 16ms, start threshold 200 -> 160 px/s,
  clamp 4000 -> 6000 px/s, stop below 20 px/s. Centre
  recentre animation 300 -> 220ms.
- Kept: no loading UI ever, cached tiles stay visible, smart
  cache, 1:1 finger tracking, supersampled sharp tiles.

Measured on desktop: zoom step settles in ~160ms of scale
animation (was 250ms + 250ms crossfade + 700ms of swap sleeps);
pinch is continuous by construction. Pinch FEEL still needs
Yaro's real phone — desktop has no multi-touch.

### Vice City style, closer

New tile grade (`tiles::grade_pixel`, original clean-room code):
saturation 1.22x -> 1.45x; OSM's pale-blue water remapped
toward saturated turquoise (46,196,214); park green shifted
teal; split tone — purple shadows, pink highlight lift scaled
by luminance so dark labels stay dark and the old seam fix
holds; contrast 1.22x. Ocean tile pixel (170,211,223) now
grades to about (125,227,249). Honest limit: grading recolours
OpenStreetMap cartography — it cannot redraw label fonts, road
geometry, or building shapes, so it reads as a vibrant Vice
City-styled OSM map, not a game render. No Rockstar/GTA logos,
artwork, fonts, or assets; disclaimer stays.

### Persistent multi-pin room

Every quest pin stays on the map, all visible at once as
type-coloured markers with type icons (done pins dimmed); the
big gift marker is the draft pin for the next quest. Sharing
again shares the SAME room with all current pins — same code,
same link identity, payload updated. Removing pins keeps the
same identity while at least one pin remains; removing the
LAST pin deletes the saved room, clears the link/code/pins/
sent quests, and the next share generates a brand-new
room/link/code. Names stay filled (they are identity, not
pins). Old links and codes still decode; payload format
unchanged (v1, missions already carried every pin).

Honest limit: without a server, an already-sent link copy is a
snapshot — new pins appear in the room and in newly shared
links, but an old copy someone already has cannot update
itself. Live-updating links are in preparation as the next
step (see "Live links — the plan" below); no live sync exists
yet in 0.3.27.

### Hosted page mini-map

Inside the link there is now a little map with ALL the pins
(numbered, type-coloured, positioned by their real coordinates
with a Web-Mercator projection) plus every pin's description
numbered to match. The mini-map is a schematic drawn from the
pins' own coordinates in Vice City pink/purple — NO external
tile servers, because tile requests would leak the area.
Privacy unchanged and absolute: payload only in the fragment,
zero external requests, no analytics/tracking, noindex/
nofollow, textContent only, open-in-app button still targets
`questdrop://r#<payload>`.

### Verification (0.3.27)

- `cargo test --lib`: 110 passed, 0 failed, 1 ignored (was
  104). New: 4 gesture-classifier tests (clean tap drops; pan/
  out-and-back/coalesced flick never drop; pinch + second
  finger never drop, fresh tap after pinch works;
  release-without-press/long-press/cancel never drop), the
  multi-pin lifecycle test (add 3 pins -> all retained + shared
  payload contains all 3 + same code; remove 2 -> same
  identity; remove last -> reset; next share is a new room),
  and the Vice City grade test (turquoise water, park stays
  green, grey keeps pink tint). All prior seam/dark-road/
  pale-grey grade tests still pass.
- Desktop visual check 480x900 (`desktop-0.3.27-*.png`):
  launch with a 3-pin room link — all three quest pins visible
  at once (teal Gifts, orange Food dimmed/done, pink Dates);
  clean click drops exactly one pin at the tap spot; drag pan
  moves the map with the pin staying on its spot and NO pin at
  the drag endpoint; double-click zooms (15 -> 16, then
  16 -> 17) with the pin and label restored, no pin at the
  double-click spot; menu shows v0.3.27 + credit + disclaimer;
  rejoin fields empty; sharing a 4th quest appends to the same
  room (same code, 4 missions retained, whole wrapped link
  visible end to end). Tiles on desktop are partly blank
  (sandbox blocks tile fetches); cached tiles show the new
  turquoise water and neon-pink roads.
- Hosted page tested locally with a 3-pin payload (node DOM
  shim): 3 pins positioned correctly (east pin right, south
  pin lower), 3 numbered description cards, button targets
  `questdrop://r#<payload>`, zero external references.
- APK: `QuestDrop-0.3.27-debug.apk`, versionName 0.3.27,
  versionCode 35, 38,807,159 bytes, sha256
  `2a6c53e4ed69ca93cffced06b927babb2c7bd5cd49a51bb83e63b4a40fe72ed6`,
  apksigner v2+v3 pass, `ANativeActivity_onCreate` present in
  both ABIs, no html/css/js/WebView/Dioxus assets. Debug-signed
  with the throwaway key — do not publish with that key.
- Not verified in this build: pinch feel and map speed/style
  on a real phone (Yaro's phone is the arbiter), hosted page
  rendering in a real browser (verified locally + live HTML
  checks; final hop is his phone).

## v0.3.28 — live links + sessions history (Dec 12, 2026)

**Live links are live.** The same share link updates when a new pin is
added, and the map updates for both people. Pins stay on the map, add
another pin and another, both people can add pins, and inside the link
is a little map with all the pins and every description, polling so a
new pin appears on the already-open page. A new link is generated only
when every single pin is removed; then the server room is deleted, the
whole link dies for everyone, and everything resets.

How it stays private: the link
(`https://raggedybluebox.github.io/quest-drop/#live1.<roomId>.<key>`)
carries a random room id and a secret key in the part after the `#`,
which browsers never send to any server. The app encrypts the room
(AES-256-GCM) with that key before uploading, so the sync server only
ever holds ciphertext it cannot read — no names, no quest text, no pin
locations. The partner's app or the link page decrypts locally.
Anyone with the full link can open it whenever it was created; nobody
else can find or read the room. It stays a link between two people.
Forwarding the link forwards access; removing every pin revokes it.

Sync server: Cloudflare Workers + D1 free plan under RaggedyBlueBox's
account, live at https://quest-drop-sync.raggedybluebox.workers.dev
(see [`server/`](server/), [`server/DESIGN.md`](server/DESIGN.md)).
Both people adding pins merges by pin id with tombstones, so nobody's
pin is lost; offline, the local room keeps working and sync retries —
no fake success. Old snapshot links, `questdrop://` links, legacy
links, and DROP- pairing codes all still decode and open.

**Sessions history.** The three-dots menu now has HISTORY and START A
NEW SESSION, like AI chat history: every session (room, pins, link) is
listed with names, pin count, and last activity; tap to resume it
exactly where it left off. Starting a new session never destroys the
old ones; removing every pin deletes that session only. History starts
clean — no seeded or test sessions ship in the app, and every test
link generated during development was removed server-side.

Not yet verified: real-phone live-update feel and a partner-device
round trip (creator adds a pin, partner sees it appear; partner adds
one back; delete every pin, link ends for both).

## v0.3.26 — hosted https share links, open-source repo (Dec 12, 2026)

The v0.3.25 Ramus test found the one headline that did not pass:
Google Messages does not linkify `questdrop://` links, so a
partner receiving one by text could not tap it. Yaro approved
publishing a hosted link page under his GitHub name and asked for
one repo for the whole app — open source code posted there, link
page inside it too. That repo is
[RaggedyBlueBox/quest-drop](https://github.com/RaggedyBlueBox/quest-drop)
(public, MIT, RaggedyBlueBox).

**Copied link is now https.**
`https://raggedybluebox.github.io/quest-drop/#<base64url room
payload>` — served from the repo's `gh-pages` branch (only
`index.html`, `robots.txt`, `.nojekyll` there; the page source
also lives in `docs/hosted-link/` on `main`). Messaging apps
linkify https, so the link is tappable in Google Messages and
elsewhere. The page decodes the fragment in the browser, renders
sender/partner and each quest (type, hearts, details, location),
and its button opens `questdrop://r#<same payload>` in the app.
Without the app, the page itself shows the whole mission.

**Privacy, as specified:** the link is openable by whoever has
it, whenever it was created, with no expiry — and the quest is
not publicly accessible or discoverable. Payload only in the
fragment, never sent to any server, nothing stored server-side,
no analytics/tracking/external requests, `noindex`/`nofollow`
plus a disallow-all `robots.txt`, no public listing of quests.
Verified live Dec 12, 2026: the page loads at the URL above,
matches the local source byte for byte, and with a real payload
renders the quest and targets the button at
`questdrop://r#<same payload>`.

**Back-compat:** `questdrop://r#...` links copied from 0.3.25 and
`https://questdrop.app/r#...` links from earlier still decode
when pasted or opened; foreign scheme/host URIs are still
rejected. The rejoin SHARE LINK placeholder now shows the hosted
shape. Unit tests cover the new round trip plus both old shapes
(`cargo test` 104 passed, 0 failed, 1 ignored).

The app itself is unchanged otherwise and stays pure native Rust
— no WebView, HTML, CSS, or JS in the APK; the hosted page is a
website, not part of the app. Ramus/device verification of the
tappable link in Messages is still to come; do not claim it
passed until then.

Known gap in this initial repo push: the binary assets
(`ui/Inter.ttf` and the launcher PNGs under
`android/app/src/main/res/mipmap-*/`) are not in the repo yet —
the publishing path used for the first push only carries UTF-8
text files. The Inter OFL notice (`ui/Inter-LICENSE.txt`) is
included; drop the font file back into `ui/` to build.

## v0.3.25 — share links open the app, dynamically sharp map, no start screen, smart cache (Dec 11, 2026)

Built from Yaro's real-phone feedback on 0.3.24: "The map is still
kind of too blurry and also share links just don't work... The map
should be dynamically upscaled to the highest resolution possible
on every phone, tablet, whatever", plus "the starter screen
shouldn't be a screen with two buttons... it should just drop us
into the map straight away and maybe like a three dots button in
the corner", plus a smarter cache ("cache the places we've been
to, especially where the person left off"), plus permission for a
few small tweaks and optimizations.

**Share links actually open the app now.** The copied link is
`questdrop://r#<base64url room payload>`. Why not https:
questdrop.app is not hosted, so an https link cannot be verified
as an Android App Link and a browser may keep it or fail DNS
instead of opening the app — exactly what happened on the real
phone. The custom scheme is routed by Android straight to Quest
Drop's VIEW intent filter. The old
`https://questdrop.app/r#...` shape keeps its own intent filter
and still decodes when pasted, so links copied from older
versions keep working; a URI with any other scheme/host is
rejected instead of blindly decoded. Incoming handling is end to
end: `QuestDropActivity` (a tiny `NativeActivity` subclass, the
only Java in the app) stores the latest intent via `setIntent()`
in `onCreate`/`onNewIntent`, the activity is `singleTop` so a
link tapped while the app runs is delivered instead of spawning
a second copy, and Rust reads `getIntent().getDataString()`
through JNI at launch and on a 500ms poll (android-activity has
no NewIntent event), decodes it, and loads the room through the
same `load_room_into_ui` path as the pairing code and pasted
link. Honest limit: someone WITHOUT Quest Drop installed gets
nothing renderable — there is no hosted page and no server, so a
browser-only open cannot show the quest. The link opens the
installed app; it is not a web viewer.

**Dynamically highest-resolution map.** The blur: a 256px source
tile was stretched over a cell of `window_width/3` logical px,
which on a typical high-DPI phone (411 logical, scale 2.625) is
137 logical = ~360 physical px — a 1.41x upscale. On a tablet it
was far worse (1280 logical -> 427 logical / ~853 physical px
from a 256px tile). OSM has no @2x tiles (re-verified Dec 11,
2026: `...@2x.png` returns HTTP 400), so the fix is
supersampling: when a cell's physical size (`tile_px` x display
scale) exceeds 256px, the cell is drawn from a 512x512 composite
of the four zoom+1 child tiles, so the source is always at
least the cell's physical size and the GPU only scales down.
The logical tile is also capped at 176px, so tablets/foldables
show MORE tiles at phone-like label size instead of stretching
three tiles across the display; the grid column count is dynamic
(5 on phones — the extra spare column also removes the thin
pink strip at the right edge after panning east — 10 on a
1280-wide tablet), and pin/pan math uses the real visible width.
Measured: Ramus-like (142 logical x 1.69 = ~240 physical) keeps
factor 1, no upscale; typical phone (~360 physical) goes 256 ->
512 source; tablet (176 x 2 = 352 physical) goes 256 -> 512 with
7.3 tiles across instead of 3. At zoom 19 there is no zoom+1, so
factor stays 1 there. Pan stays 1:1, fling stays, no loading UI
ever, and the in-memory cache key includes the factor so a 256
tile and its 512 composite never collide.

**No start screen.** Launch drops straight into the map/creator
with the last-viewed cached map restored. A three-dots button in
the corner beside the search pill opens a small menu with
`COMING BACK` (the rejoin flow, unchanged), "Created by
RaggedyBlueBox", the version, the fan-made disclaimer, and map
attribution. Back: menu open closes it; expanded sheet
collapses; collapsed map exits; rejoin returns to the map.

**Smart cache.** Audit findings fixed: a cache hit never
refreshed mtime, so eviction was oldest-written, not
least-recently-used — a place visited daily could be evicted
ahead of a place visited once; a corrupt cached tile file
blocked that tile forever without refetching; the last-viewed
area could be evicted; reverse-label and search caches never
refreshed recency on a hit. Now: hits refresh mtime (hourly at
most), eviction is LRU-first under a 2400-file / 48MB cap (600
files was only ~150 supersampled cells), tiles around the last
view (base zoom, zoom+1 children, zoom-1 parents) are pinned and
never evicted, corrupt files are dropped and refetched, label
and search hits move to the recent end (search TTL unchanged),
and the last view persists every 500ms instead of 2s so pan-then-
close still restores where you left off. Desktop proof: cached
relaunch restored the last view with zero network tile fetches.

**Small tweaks (Yaro's permission).** Empty suggestions dropdown
no longer opens as a blank panel; the pin is cleared when the
last pinned quest is deleted; the finger release after OPEN
ROOM no longer drops/nudges the pin; window resize/rotation/
fold re-tiles at the new geometry and factor; fling commit
threshold is half the current tile instead of a hardcoded 80px.

**Optimizations (measured).** Thin LTO + single codegen unit +
symbol stripping in the release profile; in-memory tile cache
bounded by bytes (~64MB) as well as entries (80), since a 512
composite is ~786KB; preload only the needed factor and visible
grid (preloading both factors plus the ring thrashed the cache
and evicted the visible grid itself — caught on desktop);
refresh workers and prefetch read the disk cache before any
network fetch; eviction scans throttled to once a minute plus
once at launch. Tile PNGs on disk are already compressed, so no
recompression win there. APK size before/after is in the build
report. Candidates not applied: dropping the x86_64 ABI (would
break x86 tablets/emulators), factor-4 supersampling (fetch and
memory cost for screens that would still be covered by 512).

Verified statically + desktop (480x900, 411x800 at simulated
scale 2.625 with factor 2 engaged, 1280x800 tablet): straight-
to-map launch, three-dots menu, COMING BACK rejoin, Back to map,
search typing, pin drop, sheet scroll to true bottom, share
panel with the whole wrapped `questdrop://` link, copy
callbacks, incoming-link launch loading the room, cached
relaunch with no network fetches. Live launch is still to be
re-verified on Ramus, tap-to-open needs a real device, and
pinch/double-tap still need Yaro's real phone.

## v0.3.24 — the sheet scrolls to its true bottom again, and the fling triggers on a fast flick (Dec 11, 2026)

Version 0.3.24, code 32, 39 MB (40,781,431 bytes)
(`QuestDrop-0.3.24-debug.apk`, sha256
`85ee0d377076b87fc0da963c9f7c3e02954d64830d6a06f2fc5a4c907c8696a6`).
Same native Slint stack — no WebView, no HTML, no CSS, no Dioxus,
no Tauri. **Live launch is still to be re-verified on Ramus** — this
version was verified statically (`cargo test` 89 passed, 0 failed, 1
ignored; `apksigner verify` v2+v3; `aapt2` badging 0.3.24 / code 32;
`ANativeActivity_onCreate` present in both ABIs; no html/css/js/WebView
assets) and by a desktop visual check (see below), but no Ramus session
ran in this turn. **Pinch / double-tap zoom still needs the user's
real-phone test**: Ramus CLI cannot pinch or deliver a true double-tap.

**Why this version.** The 0.3.23 Ramus test (session 694e258c) passed
almost everything — no "Loading map" anywhere, instant cached map on
relaunch, pan follows the finger, swipe-down from content collapses,
distinct icons, search/form/SHARE first tap, zero FATAL, zero ANR — but
found a new blocker, a regression vs 0.3.22: after the sheet reached
TYPE fully visible with the REWARD label at the bottom edge, four upward
swipes produced zero movement. The REWARD hearts, LOCATION, SENT QUESTS
and the share panel were below that cap and unreachable, so copy/paste,
DONE/Undo/Delete, OPEN ROOM and the hearts scale were all untested.
0.3.23 was not shipped. The same test also saw no fling glide after a
fast 200ms swipe (0s/1s/2s frames byte-identical).

**Fix 1 — the sheet scrolls to its true bottom from any swipe start,
including on a pill.** Measured on desktop, the content height was
1717 against a 538 viewport (max scroll -1179) — the clamp was never
the problem; gesture ownership was. Two causes, both in the 0.3.23
raw-Flickable (`interactive: false`) + content-drag TouchArea design:
(a) at scroll-top the TouchArea claimed EVERY drag as a sheet drag, and
the sheet-drag path only allows downward movement when expanded, so an
upward drag at scroll-top did nothing at all; (b) a TouchArea grabs the
mouse on press, so any drag starting on a pill, field or button was
owned by that child and never reached the content-drag below — and the
cap position is densely covered by TYPE pills, so nearly every swipe
start landed on one. The scroll is back on an INTERACTIVE Flickable
(the 0.3.22 behaviour: it captures drags from anywhere, pill starts
included, taps all work, and it scrolls to the true bottom). The
collapse swipe is now a `SwipeGestureHandler` that WRAPS the Flickable
as its PARENT, handling only a downward drag at scroll-top
(`handle-swipe-down` bound to `content-y == 0`), driving the same
shared sheet-drag callbacks as the handle. The parent placement is
load-bearing and was proven the hard way on desktop: as a sibling above
the Flickable, the handler's 100ms press delay aborts the press walk
and the delayed-press replay never reaches the Flickable's subtree, so
every tap inside the sheet was eaten and an interactive Flickable under
it could never capture a drag. As the parent, the replay covers the
Flickable and everything works. Known limits, also proven on desktop: a
downward drag from below scroll-top scrolls to the top and clamps there
(the handler cannot take the drag over mid-gesture — after the press
replay it is off the grab stack), so collapsing takes a second swipe;
and a press held still for over 100ms before dragging down does not
collapse (the handle still does). A natural swipe at the top collapses,
including one starting on a field.

**Fix 2 — the fling triggers reliably on a fast flick.** The velocity
samples carry processing timestamps (`Instant::now()` in the moved
callback), not event times. When moved events arrive bunched or
coalesced — as a fast CLI swipe's do — the sample timestamps collapse,
the span falls under the old 20ms minimum (or a single sample remains),
and the old inline span code returned early with no fling at all. The
200 px/s threshold was never the problem (a 382px / 200ms swipe is
~1900 px/s). `start_fling` now uses a pure `fling_velocity` helper:
with at least two samples spanning 50ms or more, velocity is
displacement over span; otherwise (bunched or single sample) it divides
by the fixed 0.15s window the samples were retained from. Threshold
(200 px/s), clamp (4000 px/s), decay (~0.94 per 16ms), the 80px commit
threshold and the 30 px/s stop are unchanged. Unit tests cover the
timely, slow, bunched and single-sample cases.

**Desktop visual check (480x900, fresh launch).** Screenshots
`desktop-0.3.24-01-start.png` through `desktop-0.3.24-23-pin.png`:
start screen (v0.3.24, credit, disclaimer, OSM attribution); rejoin via
`DROP-5HLH-KQ7C-8LA7` with OPEN ROOM first tap, pin and names restored;
top pill types "Miami"; upward drag from a gap scrolls; upward drag
starting ON the Coffee pill scrolls (the exact 0.3.23 failure); past
the old cap — TYPE all eight icons, REWARD hearts scale, PROGRESS;
SENT QUESTS card and the true bottom with the scrollbar thumb at the
end; Done fires ("Quest done - 1 heart earned", DONE badge, Undo
appears) and Undo restores; SHARE saves a second quest; the share panel
shows the whole wrapped link end to end and the pairing code fully
visible; Copy link and Copy code callbacks fire (desktop has no
clipboard tool, so both honestly toast "Could not copy - the whole
link/code is shown above" — the Android JNI clipboard paste still needs
device verification); a fast swipe-down from content at scroll-top
collapses the sheet, including one starting on a field; a fast flick
glides after release (0s frame differs from 1s, settled by 1s; log
`[pan] fling start vx=2355`); pan mid-drag with no dark overlay and no
"Loading map" anywhere in the log; pin drop. **Honest limits:** desktop
cannot prove real-phone frame smoothness or real tile-fetch speed (the
sandbox TLS proxy blocks OSM/Nominatim, so desktop tiles are a blank
pink grid and search has no suggestions — expected, not a bug). The
Ramus round and Yaro's real phone are the arbiters for scroll feel,
collapse feel, fling feel, copy/paste, and pinch/double-tap.

## v0.3.22 — one search at the top, a draggable sheet, and smooth panning (Dec 11, 2026)

Version 0.3.22, code 30, 39 MB (40,527,479 bytes)
(`QuestDrop-0.3.22-debug.apk`, sha256
`218d08662a0fb0b6aade07911430a0312bebba8eb1ae7a24a642e9c1d353cfef`).
Same native Slint stack — no WebView, no HTML, no CSS, no Dioxus,
no Tauri. **Live launch is still to be re-verified on Ramus** — this
version was verified statically (`cargo test` 79 passed, 0 failed, 1
ignored; `apksigner verify` v2+v3; `aapt2` badging 0.3.22 / code 30;
`ANativeActivity_onCreate` present in both ABIs; no html/css/js/WebView
assets) and by a desktop visual check (see below), but no Ramus session
ran in this turn. **Pinch / double-tap zoom still needs the user's
real-phone test**: Ramus CLI cannot pinch or deliver a true double-tap.

**Why this version.** Yaro installed 0.3.21 on his real phone (Dec 10,
2026, 8:30 PM MST) and reported three things, in his words: two
searches ("One up top and one inside the little pop-up thingy. At the
bottom"), the bottom sheet can't be dragged up or down to open and
close it, and moving around the map "teleports you between places
instead of like nicely smoothly moving in between". All three are
fixed here.

**Fix 1 — exactly ONE search, the top pill, and it is a real TextInput
again.** The 0.3.20/0.3.21 pill was a tap target that opened a second
search field inside the sheet — two visible searches. Now the top pill
IS the search: a real `Field` (TextInput) at the new pill-y (12px
below the live safe-area inset, the 0.3.21 position that proved
below the status-bar dead zone), with the focus ring as arbiter
(pink border = focus landed). The sheet search field is gone
entirely, and the sheet's LOCATION section is now the read-only
address note Yaro asked for ("more like just the address and the
thing"): "Pinned: \<address\>" in green, or "Search at the top or tap
the map to drop a pin." when nothing is pinned. The suggestions
dropdown moved back under the top pill (pill-y + 60px, 26px radius),
same Nominatim backend — tap a suggestion pins + recentres + dismisses
the keyboard/suggestions. Key insight: the old top TextInput failures
were very likely the status-bar dead zone all along, not a TextInput
bug — in 0.3.14 the centre tap at physical ~116px worked, right at the
~117px live/dead boundary, while top-edge taps at physical 81px were
dead; every version since tested the TextInput at the OLD y32 position,
inside the dead zone. Now that the pill sits at physical 137+, a real
TextInput there should gain focus. If it still fails on device despite
being below the dead zone, that is a real result to report — the second
search field must NOT silently come back. Focus-scroll renumbered
for the removed field (sender 0 → -132px, partner 1 → -272px, photo
2 → -412px, quest 3 → -552px, details 4 → -692px).

**Fix 2 — the sheet drags.** The handle (28px TouchArea) and the
collapsed summary both feed shared root callbacks
(`sheet-drag-down/move/release/cancel`): drag up to expand, drag down
to collapse, with a flick snapping the same way a slow drag does
(past 25% of the travel in the other direction flips, otherwise it
springs back — same rule as `map::sheet_snap_expanded`). Tapping the
handle still toggles. The sheet's position is base + drag + settle:
`sheet-base-y` / `sheet-base-height` are the animated rest positions,
`sheet-drag-offset` follows the finger unanimated, and
`sheet-settle-offset` carries the release offset home. The drag
callbacks track the finger in SCREEN space (the handle moves with the
sheet, so each move adds exactly the finger's step since the last
move, never a stale total). **Bug found by the first desktop drag
test and fixed in this same build:** the release transferred the drag
offset into the settle, but the settle had an `animate` and nothing
ever set it back to 0 — the animate only smoothed the transfer
itself, so the sheet stuck at y = 162 - 458 = -296, off-screen, handle
unreachable (proven by pixel scan: form content above y0, SHARE footer
at ~772). The fix: the settle has NO animate (the transfer is instant,
so the sheet stays exactly where the finger left it) and a 16ms
`settle-timer` decays it to 0 (keeping 70% per tick, ~250ms, the same
time base takes to animate to the snapped rest position). The build
script now asserts the settle does NOT animate and the timer exists.
Down also stops a decaying settle, so a new drag is never fought by
the old one. On wide screens the sheet is a side panel, so there is
no vertical drag — down still records the gesture (so release reads it
as a tap) and the TouchArea toggles as before.

**Fix 3 — smooth panning.** Root cause, confirmed in code: the map
TouchArea only called `pan-map-by` ONCE, on pointer-up, with the
TOTAL drag delta — during `moved` it only recorded the drag, nothing
panned, so the map sat frozen under the finger and then jumped the
whole delta at release (the teleport Yaro felt). Now `moved` pans by
the INCREMENTAL delta since the last moved event (past the 16px
tap-vs-drag threshold), and release pans only the residual — the tiles
follow the finger 1:1. Programmatic recentres animate instead of
jumping: `smoothstep` + `lerp_centre` + a 300ms (`CENTRE_ANIM_MS`)
16ms-step timer chain (`CentreAnim` in `bridge.rs`) eases the centre
to its target, wired into all four recentre sites (first search
result, suggestion tap, open-by-code, open-by-link — a pin-less rejoin
animates back to the default centre the same way). A drag cancels a
running recentre animation ("the finger always wins").

**Desktop visual check PROVEN this round (fixed 0.3.22 binary, Xvfb
:99 at 480x900, real XTEST input; no openbox).** Start screen clean
v0.3.22 (`desktop-0.3.22-start.png`). Creator with ONE top search
pill, no second search anywhere (`desktop-0.3.22-creator.png`). Pill
TOP-EDGE tap (240,36, 4px inside) — "Miami" types into the TOP pill
with the pink ring, sheet stays collapsed
(`desktop-0.3.22-pill-topedge-typed.png`, log `[focus] search
has-focus=true query_len=0` then `query_len=5 query="Miami"`).
Pill CENTRE tap (240,58) and BOTTOM-EDGE tap (240,80) — same, pink
ring, `[focus] search has-focus=true query_len=5`
(`desktop-0.3.22-pill-centre-typed.png`,
`desktop-0.3.22-pill-bottom.png`). Sheet drag UP from the handle
(240,758 → 240,300): expands and SETTLES at y≈162, map visible
above it, LOCATION shows the green read-only "Pinned: 25.7938,
-80.1300" note, no search field in the sheet
(`desktop-0.3.22-sheet-drag-up2.png`). Sheet drag DOWN from the
handle (240,170 → 240,700): collapses to y≈744, map visible to the
sheet (`desktop-0.3.22-sheet-drag-down.png`). Map pan: pin dropped at
(240,400) ("Pinned: 25.7938, -80.1300"), drag up 150px in three 50px
steps — log shows three incremental `[hit] pan-map-by dfx=0.000
dfy=-0.056` plus a `0.000` residual at release (no double-pan), tile
centre fraction stepping +0.313 per move, and the pin renders ~150px
higher at the end, exactly following the finger
(`desktop-0.3.22-pin.png`, `desktop-0.3.22-pan-end.png`; the mid-drag
frame came back byte-identical to the pin frame — scrot stale
framebuffer, known trap). SHARE succeeds end-to-end: toast "Quest
saved and link copied. Send it to your partner.", footer swaps to
"Quest saved - send the link to your partner.", room
`DROP-EDTC-HKGZ-AAZP` saved on disk with sender "Test Sender",
partner "Test Partner", mission "Buy her flowers", Errands, 1 heart,
location "25.7938, -80.1300", sent true
(`desktop-0.3.22-share.png`). Rejoin via Return restores the room:
banner "Test Sender & Test Partner - Room loaded", pin back at screen
centre, collapsed sheet "Pinned: 25.7938, -80.1300"
(`desktop-0.3.22-rejoined.png`). Rejoin field is EMPTY on entering
COMING BACK (placeholder "DROP-XXXX-XXXX-XXXX", OPEN ROOM dimmed)
and accepts typing ("DROP-AAAA-BBBB-CCCC" enters, OPEN ROOM enables)
(`desktop-0.3.22-rejoin-typed.png`). No suggestions dropdown on
desktop (Nominatim unreachable in the sandbox); map tiles stay in
the loading state for the same reason. Desktop cannot prove the
Android IME handoff, the feel of a real drag, or the animated
recentre as a felt experience — the Ramus round and Yaro's real phone
are the arbiters.

**Desktop-only open issue — ScrollView children do not take taps.**
Found during this round's SHARE check: taps (fast click, 300ms
press-hold, press-only) on the sheet form fields and preset pills do
NOTHING on desktop — no focus, no focus-scroll, no `clicked`, no
text entered (SHARE probe: "Add your name to share."). The ScrollView
itself receives input (drag-scroll works), and everything outside it
works (top pill, map, SHARE button, handle/summary, rejoin fields —
all proven this round). Keyboard Tab DOES move focus through the
fields (focus-scroll fires, typing enters the focused field), which
is how SHARE was completed on desktop. Fields are therefore fine;
only the tap path into ScrollView children is broken on desktop
(winit mouse path). Whether this is a 0.3.22 regression or a
desktop-only Slint Flickable quirk is NOT established — the same
fields typed fine on Android in every Ramus round through 0.3.21, and
the 0.3.22 sheet edits (search field removed, focus-scroll
renumbered, sheet y/height bindings, handle/summary pointer-event
handlers) do not touch the Flickable's event path. **Ramus must
verify on device before this ships to Yaro: tap YOUR NAME and type
(if it fails on device too, SHARE is broken — a ship-blocker), tap a
preset pill, and re-verify DONE/Undo/Delete (not re-verified on
desktop in this round — blocked by this same tap issue; covered by
unit tests and all prior Ramus rounds).** Do NOT claim the desktop
round proves tap-to-focus on the form.

## v0.3.23 — photo-smooth pan, NO loading map ever, faster tiles, persistent cache, swipe-down anywhere, colourful icons, real copy, a proper link field (Dec 11, 2026)

Version 0.3.23, code 31, 39 MB (40,806,007 bytes)
(`QuestDrop-0.3.23-debug.apk`, sha256
`4bfcb9f862ee4848e350f0adc95e2344eb8a3d7312892579cb51e506601e3cc2`).
Same native Slint stack — no WebView, no HTML, no CSS, no Dioxus,
no Tauri. **Live launch is still to be re-verified on Ramus** — this
version was verified statically (`cargo test` 89 passed, 0 failed, 1
ignored; `apksigner verify` v2+v3; `aapt2` badging 0.3.23 / code 31;
`ANativeActivity_onCreate` present in both ABIs; no html/css/js/WebView
assets) and by a desktop visual check (see below), but no Ramus session
ran in this turn. **Pinch / double-tap zoom still needs the user's
real-phone test**: Ramus CLI cannot pinch or deliver a true double-tap.

**Why this version.** Yaro installed 0.3.22 on his real phone (Dec 10,
2026, 9:29–9:34 PM MST) and reported ten things, in his words: moving
is "still not smooth enough. Not like a picture"; "whenever you move
the map even a little bit or zooms in or out it starts showing loading
map like everything goes dark"; "the speed of map loading is like not
as fast as it want it to be"; the sheet should swipe down "whenever
you're at the very top" instead of only from the little pill; the
reward/task icons are "very confusing like they're all just mostly
pink and monotone and weird just kind of like bleak"; "make it not show
at all. No loading map, nothing. We're not in the 2000s"; "leave a
little bit of cash on like where you're left off so that when you open
the app it's just immediately loaded in"; "save some things in cash so
that it's like you don't need to load as many as much stuff"; "quest
link copying is kind of broken to be honest you can't really copy the
whole thing"; "you can't even scroll through the link to see like the
rest of the link"; and the link is "baked into the field weirdly".
All ten are fixed here, in one build.

**Fix 1 — photo-smooth continuous panning with inertia.** Root cause
of the steppiness: every `pan-map-by` per `moved` event re-quantized
the centre to tile boundaries AND rebuilt the whole 32-image tile
model (and set the loading overlay — see Fix 2), so the map snapped
in tile-sized steps and re-rendered per move, with no momentum at all
(the map stopped dead on release). The fix is three parts. (a) The
tile layer + pin now translate in Slint itself: `map-pan-offset-x/y`
(no animate) accumulates the drag 1:1 under the finger with zero Rust
round trip, so the rendered map moves continuously at pixel level.
(b) The centre is only committed (via `pan-map-by`) when the
accumulated offset passes ~80px (half a tile) or on release, so a
small drag never re-quantizes or rebuilds anything. (c) A real fling:
`pan-moved` samples velocity over the last 150ms, `pan-released`
starts a 16ms timer chain decaying velocity by `0.94^(dt/16ms)`,
driving the same offset property and committing at the same 80px
threshold, stopping below 30 px/s (below 200 px/s is not a fling at
all, above 4000 px/s is clamped). The fling is cancelled by a new
press/drag/pinch/zoom/centre-anim. Desktop proof: a mid-drag
screenshot shows tiles already translated with the finger and the pin
moving with the map, no dark overlay; three screenshots over 1.65s
after a fast release all differ — the map keeps gliding. **Honest
limit:** desktop cannot prove real-phone frame smoothness (no touch,
no real tiles — the sandbox TLS MITM blocks OSM/Nominatim); Ramus and
Yaro's real phone are the arbiters of feel.

**Fix 2 — NO "Loading map" at all. Ever.** Root cause of the flash:
`refresh_tiles` set `map-loading = true` whenever ANY tile missed
(`bridge.rs`: `ui.set_map_loading(!misses.is_empty())`), and the
overlay was a full-screen dark Rectangle (opacity 0.6) + "Loading
map..." text — so one tile boundary crossing on a small pan darkened
the whole map. The fix deletes the `map-loading` property, both
overlay blocks, and every `set_map_loading` call (the build script
asserts their absence; the only surviving "Loading map..." /
"map-loading" strings in `ui/app.slint` are comments documenting the
removal). What shows instead while tiles load: the existing tiles stay
visible, a cached lower-zoom parent tile is scaled up as the
placeholder (see Fix 3), and areas with nothing yet show the map
background. The pre-existing `map-load-failed` tap-to-retry card is
kept — it is not a loading state, it only shows when the retry budget
is spent and even cached fallbacks are missing.

**Fix 3 — faster tile loading.** Four changes. (a) Fetch pool 3→6
workers on one shared keep-alive client (idle pool 3→8), plus a
shared keep-alive Nominatim client (was a fresh client per call).
(b) Prefetch: the same-zoom surrounding ring plus zoom±1 centred
grids, fetched by 3 workers from a shared queue (was one sequential
thread, zoom±1 only). (c) Lower-zoom placeholder: `upscale_parent_tile`
crops the correct 128×128 quadrant of the cached z−1 parent and
upscales 2× nearest-neighbour while the real tile loads (never cached
as the child tile). (d) Persistent disk cache (see Fix 6) so revisits
are instant. **Measured timings, honestly desktop-bound:** the sandbox
blocks OSM fetches (the tile server returns 403 "Access blocked" PNGs
to all sandbox traffic — the app only saves tiles to disk after a
successful decode, so the cache is never poisoned), so no real
fetch-speed numbers exist from desktop. What desktop DID measure:
on relaunch, `[tile] preloaded 41 tiles from disk cache` and the
cached area rendered immediately with zero loading UI; a pan to a
fresh area in the sandbox hits the retry budget and shows the
tap-to-retry card (the 403s), which is the sandbox, not the app.
Real fetch speed must be measured on Ramus / Yaro's phone.

**Fix 4 — the sheet swipes down from ANYWHERE at scroll-top.**
Framework finding that decided the design: Slint 1.19.1's Flickable
captures a vertical drag whenever content overflows, and its bounce is
`cfg!(any(target_os = "ios"))` — on Android bounce is OFF, so
content-y can never go positive and no overscroll watcher could ever
fire; the material ScrollView exposes no `bounce` property. So the
sheet's ScrollView is now a raw `Flickable` with `interactive: false`
(it forwards events to elements underneath) plus a `content-drag`
TouchArea declared BEFORE it (lower z-order) at the same geometry,
which owns the scroll and the collapse: at scroll-top a downward drag
anywhere calls the shared `sheet-drag-down/move/release/cancel`
callbacks (same as the handle); below scroll-top it scrolls content
1:1, and a downward drag past the top switches mid-drag to the sheet
drag, folding the overshoot into it. Scroll state lives on root
properties `sheet-content-y` / `sheet-content-height` (an id inside an
`if` cannot be referenced from outside it in Slint). A thin custom
scrollbar thumb replaces the ScrollView's scrollbar; sheet scroll
fling was deliberately not implemented (short scroll range). Desktop
proof: at scroll-top, a downward swipe from the middle of the sheet
content (not the handle) collapsed the sheet; below scroll-top, a
downward drag scrolled content toward the top and did not collapse.
**Desktop-check finding, fixed in this build:** the Flickable's
`VerticalLayout` needed `width: parent.width;` — a raw Flickable sizes
content to preferred width, unlike ScrollView, so without the pin the
form ran off the right edge (first seen as type pills 5-across with
Food off-screen; the same session also exposed that the test window
was 800 wide, not 480 — the pin is still correct hardening, since on
a phone the Flickable viewport equals the screen width).

**Fix 5 — colourful, distinct icons.** Each of the 8 quest types now
has its OWN colour AND its OWN drawn Slint shape (no copied
Rockstar/GTA art, no emoji): Errands #f5a623 amber checklist (board +
two check marks), Fitness #34c759 green dumbbell, Driving #2f9dff
blue car, Shopping #8e6bff violet bag, Food #ff6b2c orange serving
cloche (dome + knob + base), Dates #ff2e7e brand-pink heart, Gifts
#2ee6c8 teal gift box (lid + ribbon + bow), Home #7c8db0 slate house.
Reward hearts are a readable scale: 1 heart #ff8fb8 light pink, 2
hearts #ff2e7e brand pink, 3 hearts #c2185b deep rose — in the type
pills and on sent-quest cards. Desktop proof: all 8 types visible in
3 rows with distinct colours/shapes, reward tiers visibly distinct.

**Fix 6 — persistent on-disk cache, Google/Apple Maps style.** New
`src/cache.rs` under the app data dir (`cache/`): tiles as raw PNG
bytes (`cache/tiles/<z>/<x>/<y>.png`, 600-file cap, oldest evicted
first), last-viewed centre/zoom (`cache/last-view.json`, persisted
throttled to one write per 2s), reverse-geocode labels
(`cache/reverse.json`, key = lat,lon rounded to 5 decimals, cap 200),
and Nominatim search suggestions (`cache/search.json`, cap 50, 7-day
TTL). On launch the last view is restored before the first refresh
and the initial grid + ring + zoom−1 parent tiles are preloaded from
the disk cache into memory, so the map looks loaded the instant the
app opens and refreshes in the background. Repeat actions are now
instant: revisiting an area (cached tiles), tapping the same pin
(cached address label), repeating a recent search (cached
suggestions). Room/quest data was already local and is untouched —
nothing stale is served where freshness matters. Desktop proof:
relaunch rendered the cached area immediately with zero loading UI.

**Fix 7 — real copy: the full link and the full code, every time.**
What was wrong before: `on_copy_link` copied NOTHING — it only
re-set `share_link`/`share_code` and showed the toast "Quest link is
shown above - long-press to copy it.", and long-press selection could
not work anyway (the vendored backend patch disables the Android
cursor handles). New `src/clipboard.rs` uses the real Android
clipboard (ClipboardManager `setPrimaryClip` via JNI through
`ndk-context`, `jni` 0.22) and copies the FULL string from the
underlying room data — `encode_share_link(&loaded)` for the link,
`loaded.code` for the code — never from a truncated display label.
Toasts confirm: "Link copied." / "Pairing code copied." (failure
variants name the field, e.g. "Could not copy - the whole link is
shown above."). Desktop fallback tries `xclip` / `wl-copy` / `pbcopy`;
on the desktop sandbox none is installed, so desktop shows the
failure toast — the unit tests (which assert the recorded string
equals the full link/code byte-for-byte) are the desktop proof, and
the real Android clipboard is a Ramus item. **Ramus must verify: tap
Copy link, paste it somewhere (e.g. into a text field), and confirm
the pasted text is the COMPLETE link; same for the pairing code.**

**Fix 8 — the link lives in a PROPER text field and is fully
viewable.** New `LinkField` component: a real read-only `TextInput`
(selectable, copyable from the field itself), not static text baked
into a box. The share panel ("QUEST SHARED") and the pairing code
both use it, with "Copy link" / "Copy code" buttons and the hint "The
whole link is shown above - tap Copy link, then send it to your
partner." **Desktop-check finding that changed the design twice:**
the first version put the link in a single-line TextInput inside a
horizontal ScrollView — but the ScrollView NEVER scrolls (a drag on
the TextInput only selects text, End / Ctrl+End / Ctrl+A never move
the view), so the user still only ever saw the beginning of the link.
A capped 5-line wrap was tried next and also failed: the capped field
cannot reach the end of the link on desktop either (same three
non-scrolling proofs). So the field is UNCAPPED: the link wraps over
lines (`char-wrap` — the base64 payload has no spaces, so word-wrap
would never break it) at ~42 chars/line (Rust: `share-link-lines =
ceil(chars / 42)`), and the WHOLE link is visible at once — a 700-char
room link is ~18 lines, a tall field, but the Copy link / Copy code
buttons sit below it in the sheet scroll. A tall field is honest; a
capped one that cannot reach the end is the same "frozen" Yaro
reported. Desktop proof: the panel screenshot shows the full link
from `https://questdrop.app/r#eyJ2Ijox...` to its last characters
`...DkvNzl2ODhaIn19`, with the pairing code `DROP-QEVV-46SE-AFR8`
fully visible on one line.

**Desktop visual check (Dec 11, 05:00–05:51 UTC, 480x900, new
binary).** Start screen, creator, top pill types "Miami", slow pan
(tiles translated with the finger, pin 1:1, no dark overlay, no
"Loading map..."), fast flick (map keeps gliding after release),
double-click zoom in/out (no overlay, tiles visibly larger/smaller),
pin drop ("Pin dropped.", pin at centre), sheet expand via summary
tap, sheet swipe-down collapse from content at scroll-top, scroll
toward top below scroll-top, type pills + reward hearts, SHARE
("Quest saved and link copied. Send it to your partner."), rejoin
via `DROP-WVX3-Y6AN-MVVJ` (pin restored at centre 25.7972, -80.1301,
rejoin field cleared), panel Copy link / Copy code buttons fire (the
failure toasts on desktop, as expected without a clipboard tool).
**Known desktop-only flakiness, unchanged from 0.3.22 and NOT
established on device:** tapping a form field does not reliably move
keyboard focus there on desktop (Tab/Shift+Tab navigation is
deterministic and was used to fill the form); the sent-quest card's
Done / Copy link / Delete buttons were not re-verified on desktop in
this round (their tap attempts did not land — likely the same
focus-scroll position trap — while the share panel's Copy link button
in the same Flickable content DID fire). **Ramus must verify on
device before this ships to Yaro: form-field tap focus (tap YOUR NAME
and type), the sent-quest card's Done / Copy link / Delete, the real
Android clipboard copy + paste of the full link and the full code,
sheet swipe-down from the content area at scroll-top, pan feel
(photo-smooth?), no loading UI anywhere, instant cached map on
relaunch, and pinch / double-tap zoom feel.**

## v0.3.21 — the pill sits BELOW the Android status-bar touch region (Dec 10, 2026)

Version 0.3.21, code 29, 39 MB (40,523,383 bytes)
(`QuestDrop-0.3.21-debug.apk`, sha256
`550615b4ae273c459feb988925ae71e0c6bb90903b6f51c9a9ea18f307b00ac8`).
Same native Slint stack — no WebView, no HTML, no CSS, no Dioxus,
no Tauri. **Live launch is still to be re-verified on Ramus** — this
version was verified statically (`cargo test` 75 passed, 0 failed, 1
ignored; `apksigner verify` v2+v3; `aapt2` badging 0.3.21 / code 29;
`ANativeActivity_onCreate` present in both ABIs; no html/css/js/WebView
assets) and by a desktop visual check (see below), but no Ramus session
ran in this turn. **Pinch / double-tap zoom still needs the user's
real-phone test**: Ramus CLI cannot pinch or deliver a true double-tap.

**Root cause — the dead zone is the Android status bar's touchable
region, NOT a Slint geometry/focus bug.** Ramus 0.3.20 (session
06251728) proved hypothesis 2 works (pill tap expands the sheet, the
sheet search field gains focus with a pink ring, "Miami" types in, 4
suggestions, tap pins + recentres) but only the bottom ~15-25px of the
pill responded: taps at logical y48/56/59/67 were no-ops (no sheet
AND no pin — so they never reached Slint dispatch at all), while y72
worked twice. Proven by elimination + source + pixel measurement:
(1) the pill's TouchArea covers the whole pill (`x:0 y:0
width:parent.width height:parent.height`; desktop proves taps at
every y); (2) nothing overlaps the pill — the scrim ends at y32,
the toast sits at y104, the pill is the last child of
`creator-focus`; (3) the vendored backend's touch conversion is clean
(`offset` always (0,0), `pointer_logical_position` = (raw - offset) /
scale, `[touch]` logging eprintln-only, Touch Started synthesises a
Pressed at the same position); (4) Slint's dispatcher visits items
front-to-back with geometry containment, a TouchArea Pressed grabs
and fires pointer-event Down, and a FocusScope only steals focus when
`focus_on_click` is true — none of which can produce a dead strip;
(5) a tap that missed the pill would fall through to the full-screen
map TouchArea and drop a pin, which never happened, and map pins land
exactly at the tap spot at lower y, so there is no global touch
shift either. Therefore taps at physical y<~117 (logical y<~70)
never reach Slint dispatch. Pixel measurement of
`test-0.3.20-collapsed.jpg` names the region: the status-bar
clock/icons sit at physical y46-56, vertically centred in a
~100-117px-tall status bar (~69 logical) — a normal 32px status bar
would centre them at y~27 — and the live/dead boundary (physical
~117, logical ~69-72) matches it. The app draws edge-to-edge under
the status bar, but the status bar window owns touches in its own
region, so no Slint geometry/focus fix can ever reach them. The
backend already reports the OS inset as `safe-area-insets` (max of
systemBars and displayCutout, see the vendored Java helper), so the
fix is to sit the pill BELOW that inset. The 0.3.12 comment
predicted exactly this ("if the top edge is STILL dead after this,
the cause is definitively in Android touch delivery") — and it was.

**The change.** `AppWindow` gains `in-out property <length> pill-y:
max(32px, root.safe-area-insets.top + 12px);` — 12px below the live
inset: 8px of visual breathing room plus 4px of margin for any
inset/boundary mismatch. On the Ramus device (inset ~69) the pill
lands at y~81, fully below the dead zone; on a normal phone (inset
~24-28) it lands at y~36-40, near-identical to the old y32; on
desktop (inset 0) it stays at y32. The pill's `y:` is now
`root.pill-y` (was a hardcoded `32px`); the scrim's height is now
`max(32px, root.safe-area-insets.top)` (was a hardcoded `32px` — a
32px band left the bottom half of the Ramus device's ~69px status
bar unscrimmed); the toast anchors below the pill (`root.pill-y +
72px`, was a hardcoded `104px`), so it can never overlap the pill
on a tall-status-bar device. Rust `map.rs` pins the arithmetic:
`search_pill_y(inset) = max(inset + 12, 32)`,
`status_bar_scrim_height(inset) = max(inset, 32)`,
`top_search_bar_covers_at(y, pill_y)`, plus the test
`search_pill_sits_below_the_status_bar_touch_region` with the Ramus
numbers (inset 69 -> pill 81; whole pill 81..133 below the ~70 dead
zone; scrim covers the inset and never overlaps the pill; desktop
inset 0 -> pill 32, normal phone inset 28 -> pill 40). The old
`TOP_SEARCH_BAR_Y = 32.0` stays as the FLOOR (the desktop /
zero-inset position), and the old fallback-geometry tests still pin
it. Diagnostics: a `.slint changed pill-y` handler logs `[inset]
safe-area-top: <n> pill-y: <n>` (fires when the inset arrives after
first layout; it may not fire if the inset is already set at first
layout), and Rust logs `[inset] pill tap pill-y=<n>` on every pill
tap in `on_focus_sheet_search` (readable in a signed-in logcat
session; the trial Ramus round reads the pill's rendered position
off the screenshot instead, since it cannot see app logs). Build
script: VERSION_NAME 0.3.21, VERSION_CODE 29; the v0.3.21 static
checks assert the pill sits at `root.pill-y` (and NOT a hardcoded
y32), the `pill-y` property formula, the `[inset]` debug handler,
the scrim's dynamic height, and the toast's `pill-y + 72px` anchor;
six older assertions that pinned a hardcoded y32 (v0.3.10/0.3.12/
0.3.14/0.3.15/0.3.19 blocks + the v0.3.9 scrim check) were updated
to `root.pill-y` / the dynamic scrim height with "v0.3.21
supersedes" notes. **Ramus round note: the pill MOVED DOWN on the
Ramus device (to logical y~81..133), so the old tap heights
(y0.05/0.058/0.062/0.07/0.075) are now ABOVE the pill, inside the
status-bar region, and correctly do nothing there — the round must
re-measure the pill from the screenshot and tap ITS top edge
(norm ~0.085), centre (~0.11), and bottom edge (~0.135).** Also
re-test next round: Delete (untested in 0.3.20, trial time ran out)
and Undo effect confirmation.

**Desktop visual check PROVEN this round (0.3.21 binary, Xvfb :99
at 480x900, real XTEST input; no openbox — it vanished in the VM
replacement and apt lists are empty, so `xfocus.py` sets X keyboard
focus explicitly and `LD_LIBRARY_PATH=$HOME/tools` supplies the
extracted libXtst.so.6).** Start screen clean v0.3.21
(`desktop-0.3.21-start.png`). Creator with the top pill: pixel scan
puts the scrim at y0..31 and the pill at y32..84 on desktop (inset
0, pill-y = 32, as designed); map in loading state (sandbox TLS
MITM, expected) (`desktop-0.3.21-creator.png`). Pill TOP-EDGE tap
(240,36, 4px inside the pill) — sheet expands, sheet search field
shows the pink focus ring, log `[inset] pill tap pill-y=32` +
`[focus] search has-focus=true query_len=0`
(`desktop-0.3.21-pill-topedge.png`); typing "Miami" enters the
field (log to `query_len=5 query="Miami"`), top pill mirrors the
query (`desktop-0.3.21-pill-topedge-typed.png`). Pill CENTRE tap
(240,58) — sheet expands, pink ring, `[focus] search
has-focus=true query_len=5` (`desktop-0.3.21-pill-centre.png`).
Pill BOTTOM-EDGE tap (240,80, 4px inside the bottom) — sheet
expands, pink ring, same log lines
(`desktop-0.3.21-pill-bottom.png`). Centre IS the pill's vertical
middle (58 = 32+26), so top/centre/bottom covers the whole pill
height. Pin drop at (240,400): pin renders exactly at the tap spot,
toast "Pin dropped." at y104 (pill-y + 72), collapsed sheet
"Pinned: 25.7938, -80.1300" (`desktop-0.3.21-pin.png`). Dinner
preset fills (quest "Pick up dinner", details "Grab dinner from her
favorite spot.", Dinner pill highlighted, toast "Quest idea: Pick
up dinner") — the click aimed at Flowers landed on Dinner (the
desktop visual-estimate trap again, ~25px low; Dinner is an equally
valid preset for the share test)
(`desktop-0.3.21-flowers.png`). SHARE succeeds first attempt: toast
"Quest saved and link copied. Send it to your partner.", footer
swaps to "Quest saved - send the link to your partner.", room
`DROP-VT2H-DKZE-8JLS` saved (sender "Test Sender", partner "Test
Partner", mission "Pick up dinner", Food, 1 heart, location
"25.7938, -80.1300", sent true) (`desktop-0.3.21-share2.png`).
Leave room returns to start (`desktop-0.3.21-start2.png`). Rejoin
field is EMPTY on entering COMING BACK (placeholder
"DROP-XXXX-XXXX-XXXX", OPEN ROOM dimmed)
(`desktop-0.3.21-rejoin.png`); typing the code enters it and OPEN
ROOM enables (`desktop-0.3.21-rejoin-typed.png`). OPEN ROOM tap does
nothing on desktop — the KNOWN desktop-only harness artefact (same
in 0.3.19/0.3.20; Ramus 0.3.16-0.3.20 proved OPEN ROOM first-tap on
device, so the Ramus round must explicitly re-test it); Return
opens the room instantly: banner "Test Sender & Test Partner -
Room loaded", pin restored at screen centre (measured centre
(247,445) vs screen centre (240,450)), collapsed sheet "Pinned:
25.7938, -80.1300" (`desktop-0.3.21-rejoined2.png`). Harness notes:
the focus-scroll mis-tap trap bit twice in this round (first
"Test Partner" typing landed in the photo-path field, then 12x
BackSpace aimed at the photo field deleted it from the partner
field instead — both times the app faithfully stored text in the
field actually tapped; the photo path still carries the junk
"Test Partner" value from the mis-tap, harmless optional metadata);
the fix, as in 0.3.20, is to pixel-scan the field band before every
click and re-scan after any focus-scroll. No suggestions dropdown on
desktop (Nominatim unreachable in the sandbox); map tiles stay in
the loading state for the same reason. Desktop cannot prove the
Android hit rect — the Ramus round is the arbiter.

## v0.3.20 — hypothesis 2: the top pill is a tap target that opens a working search field inside the sheet (Dec 10, 2026)

Version 0.3.20, code 28, 39 MB (40,511,095 bytes)
(`QuestDrop-0.3.20-debug.apk`, sha256
`c3ee2a0c73675ddc0537ddb16237b3088fd52112f625690ceaadc29155471fc5`).
Same native Slint stack — no WebView, no HTML, no CSS, no Dioxus,
no Tauri. **Live launch is still to be re-verified on Ramus** — this
version was verified statically (`cargo test` 74 passed, 0 failed, 1
ignored; `apksigner verify` v2+v3; `aapt2` badging 0.3.20 / code 28;
`ANativeActivity_onCreate` present in both ABIs; no html/css/js/WebView
assets) and by a desktop visual check (see below), but no Ramus session
ran in this turn. **Pinch / double-tap zoom still needs the user's
real-phone test**: Ramus CLI cannot pinch or deliver a true double-tap.

**Why hypothesis 2.** Ramus 0.3.19 (session b49fc00e) killed the
ancestry hypothesis: the top search bar moved INSIDE `creator-focus`
(0.3.19), sharing the sheet fields' exact focus path, and on the
device it changed nothing — centre tap byte-identical to pre-tap, no
pink ring, no keyboard, no cursor; top edge dead, 10th version. The
failure is specific to the top search TextInput, at tap-to-focus
delivery (not IME commit), and is NOT explained by FocusScope
ancestry, geometry, overlays, or the `[touch]` logging — all now
ruled out. So 0.3.20 stops trying to make the top TextInput itself
gain focus on Android. Instead the top pill becomes a TAP TARGET
that opens/expands the bottom sheet and focuses a DEDICATED search
TextInput placed inside the sheet, built EXACTLY like the working
sheet name fields (same Field component, same ancestry as YOUR NAME
/ PARTNER'S NAME — the fields proven to type on Android). That
working field is the real search input: typing in it runs the same
Nominatim suggestions, tapping a suggestion pins + recentres the map
+ dismisses the keyboard/suggestions, Enter/Done runs the first
result — the same behaviour the top bar was supposed to have. If
hypothesis 2 fails on the device, the next step is hypothesis 3
(on-screen diagnostic visible without adb) or a signed-in Ramus
session with adb logcat / a real-device test. Do NOT ship another
geometry/focus/overlay fix.

**The change.** `top-search` is now a `Rectangle` (not a Field):
x16, y32, 52px tall, 26px radius, `Theme.field` background, 1px
`Theme.border`, with a `Text` showing the placeholder "Search for a
place..." when `location-query` is empty and the query text in white
when set (elided), plus a `pill-tap` TouchArea spanning the pill
that fires `root.focus-sheet-search()` on pointer-down (Slint 1.19
TouchArea has no `pressed` callback; `pointer-event` with
`PointerEventKind.down` is the 0.3.11 press semantics, same as the
header Leave room link and QButton). No TextInput in the pill; the
pill looks exactly like the old bar (same y32, 52px, 26px, same
placeholder text as a label). `AppWindow` gains `in-out property
<bool> search-wants-focus: false;` and `callback
focus-sheet-search();`. Rust `bridge.rs` wires
`on_focus_sheet_search`: sets `sheet-expanded=true`, then a 120ms
`slint::Timer::single_shot` sets `search-wants-focus=true` (the
deferral matters because the sheet ScrollView, and the field inside
it, is created when sheet-expanded becomes true, and the Field's
`changed request-focus` handler only fires on an EXISTING element
whose value changes). `Field` gains `in property <bool>
request-focus: false;` with a `changed request-focus` handler at
Field level (NOT inside the `ti` TextInput block — Slint errors
"Property 'request-focus' does not exist" there). The sheet search
field `sheet-search` sits inside the sheet ScrollView's
VerticalLayout, immediately after the LOCATION status block and
before YOUR NAME, with the same bindings as the working name
fields: `placeholder: "Search for a place..."`, `value <=>
root.location-query`, `edited => { root.location-typed();}`,
`accepted => { root.search-places();}`, `focus-ring: true`,
`request-focus: root.search-wants-focus`, `focus-changed(f) => {
root.search-focus-changed(f); if (!f) { root.search-wants-focus =
false;}}`, `focus-scroll` id 0 = -132px. The suggestions dropdown
moved from the top (y92, creator level) into the sheet ScrollView
directly under the sheet search field (same 26px radius, clip, 56px
rows, 16px row radius, `creator-focus.focus();
root.pick-suggestion(i);` on tap); it hides with the collapsed
sheet now. Focus-scroll values shifted by 98px for the inserted
search section: search 0 = -132px, YOUR NAME 1 = -230px, PARTNER'S
NAME 2 = -370px, photo 3 = -510px, QUEST title 4 = -650px, QUEST
DETAILS 5 = -790px. Sheet collapse hides suggestions too
(`root.show-suggestions = false;` in both the `handle-back`
collapse branch and the sheet-handle toggle collapse branch).
`USER_AGENT` bumped to `QuestDrop/0.3.20 (RaggedyBlueBox)`.
Build script: VERSION_NAME 0.3.20, VERSION_CODE 28; new v0.3.20
static checks assert the pill is a tap target (Rectangle +
TouchArea, no TextInput in its exact slice, fires
`focus-sheet-search()` on pointer-down), the `focus-sheet-search`
callback and the Rust `on_focus_sheet_search` + `Timer::single_shot`
+ `set_sheet_expanded(true)` + `set_search_wants_focus(true)`
wiring, the sheet search Field inside sheet-scroll after LOCATION
and before YOUR NAME with focus-ring + `request-focus:
root.search-wants-focus;` + `changed request-focus` handler +
`search-wants-focus` property, the dropdown inside the sheet
ScrollView, `'top-search:= Field {' not in s`, focus-scroll values
-132/-230/-370/-510/-650/-790, and the false-first sequence
(`set_search_wants_focus(false)` in bridge.rs plus
`root.search-wants-focus = false;` count >= 3 in .slint). Caution
learned while updating the script: fixed 1200/1600-char windows
bleed into trailing comments (which mention "TextInput"), so the
pill slices use an exact slice ending at the pill's closing brace
(`'\n}\n'`); the pill block is ~1525 chars, pointer-event line at
offset ~1434. Build-script comments must not contain the exact
strings `top-search:= Field {`, `placeholder: "Search for a
place...";`, `y: 92px;`, or `focus-field()` or the `not in s`
checks fail on comment text.

**The false-first bug (found and fixed on desktop).** First
attempt: collapse via handle, then top-edge pill tap (260,82, ~2px
inside the pill) — the sheet expanded but NO pink ring, NO new
`[focus]` line (`desktop-0.3.20-pill-topedge.png`). Root cause:
collapsing destroys the whole ScrollView subtree including the
field, so its focus-loss reset never fires and `search-wants-focus`
stays true; the second pill tap's timer set it true again (no
change), so `changed request-focus` never fired. Fix: Rust sets
the flag FALSE immediately in `on_focus_sheet_search` before the
120ms timer sets it TRUE (forcing a false-to-true transition every
pill tap), plus .slint collapse branches (handle toggle +
handle-back) reset the flag. Retest PROVED the fix
(`desktop-0.3.20-pill-topedge2.png`): top-edge tap after collapse
— `[focus] search has-focus=true query_len=5`, pink ring on
"Miami". The pill's top edge itself fired fine all along (sheet
expanded); the failure was the flag lifecycle, not the tap target.

**The sheet-field tap anomaly (resolved: harness mis-aim, NOT an
app bug).** During the desktop check, pointer taps on YOUR NAME
and PARTNER'S NAME repeatedly failed to focus (6+ attempts across
layouts, edges, and fresh states) while the sheet search field and
the photo-path field focused fine — and SHARE / Leave room single
taps also produced no response. The discriminator was hypothesised
to be the `missing` binding (the only property the failing fields
had that the working ones did not), and `missing: root.share-missing
== "sender";` was temporarily removed from YOUR NAME to test it.
The temp edit changed nothing (identical failure, byte-identical
screenshot) and was REVERTED immediately; the shipped APK contains
the full 0.3.20 code INCLUDING `missing` (the APK was built at
13:51 from the pre-temp-edit source; the temp edit never entered
any binary or APK). The real cause: the harness's visual coordinate
estimates run ~25-30px too LOW, and the fields are only 50px tall
with ~50px gaps, so taps landed in the dead-space gaps between
fields (2-9px outside the field rect) — which correctly blur and
focus nothing. Pixel-scanning the screenshots for the field
background colour (#1a2238) gave ground truth: in the 0-layout the
fields are SEARCH 444-494, YOUR NAME 543-593, PARTNER 642-692,
PHOTO 749-799; SHARE is y832-884; the "< Leave room" link text is
y249-259; the rejoin code field is y378-427; the OPEN ROOM button
is y~475-525. Re-aiming at the scanned centres proved every field
works: YOUR NAME tap at (300,436) in the -132 layout — "Test
Sender" entered, avatar "T" (`desktop-0.3.20-names.png`); PARTNER
tap at (300,437) in the -230 layout — "Test Partner" entered
(`desktop-0.3.20-partner3.png`); SHARE tap at (260,858) succeeded
first tap; Leave room tap at (416,254) returned to start. Lesson
for every future desktop round: SCAN the screenshot for the target
element's exact band before every click, and re-scan after ANY
focus-scroll — never trust a visual estimate. The focus-scroll
mis-tap trap bit again in the same way (text landing in the
photo-path / QUEST DETAILS fields when the aim was stale).

**Desktop visual check PROVEN this round (0.3.20 binary, Xvfb :99
at 480x900, real XTEST input).** Start screen clean v0.3.20
(`desktop-0.3.20-start.png`). Creator with the new top pill: single
dark rounded pill "Search for a place...", no inner square, no zoom
buttons; map in loading/failure state (sandbox TLS MITM, expected)
(`desktop-0.3.20-creator.png`). Pill CENTRE tap (260,106) — sheet
expands, search field shows pink focus ring + text cursor, log
`[focus] search has-focus=true query_len=0`
(`desktop-0.3.20-pill-centre.png`). Typing "Miami" enters the
field, pink ring + cursor, log lines to `query_len=5
query="Miami"`; top pill mirrors the query ("Miami" in white)
(`desktop-0.3.20-search-typed.png`). No suggestions dropdown on
desktop — expected (Nominatim unreachable in sandbox). Pin drop:
tap map at (260,180) — `[hit] drop-pin-at fx=0.500 fy=0.147`,
toast "Pin dropped.", pink gift pin renders at tap spot; collapsed
summary later showed "Pinned: 25.8104, -80.1300"
(`desktop-0.3.20-pin.png`). Map failure state visible on desktop
(`desktop-0.3.20-handle2.png`): "Map tiles could not load / Tap to
retry" — sandbox TLS MITM, expected on desktop, not a device issue.
Flowers preset fills (toast "Quest idea: Buy her flowers", QUEST
"Buy her flowers", pill highlighted pink,
`desktop-0.3.20-flowers.png`). SHARE succeeds end-to-end first
attempt — toast "Quest saved and link copied. Send it to your
partner.", footer swaps to "Quest saved - send the link to your
partner.", room saved as `room-DROP-2QRT-GYXU-MN53.json` with
sender "Test Sender", partner "Test Partner", quest "Buy her
flowers", details "Pick up a bouquet on your way over. Bonus points
if they're her favorites.", quest_type "Gifts", reward_hearts 2,
location_label "25.8104, -80.1300", lat 25.8104, lon -80.1300, sent
true (`desktop-0.3.20-share.png`). Leave room in the fixed header
fires first tap (at the scanned centre 416,254), back to start
(`desktop-0.3.20-start3.png`). Rejoin field empty on entering
COMING BACK (placeholder "DROP-XXXX-XXXX-XXXX", OPEN ROOM dimmed,
`desktop-0.3.20-rejoin.png`). Code "DROP-2QRT-GYXU-MN53" types into
the rejoin field at the scanned centre (300,402), OPEN ROOM enables
bright pink (`desktop-0.3.20-code2.png`). **OPEN ROOM tap did NOT
fire on desktop (1 attempt at the scanned centre 260,500)** — the
room stayed on COMING BACK with the code in the field; pressing
Return in the code field opened the room instantly: banner "Test
Sender & Test Partner - Room loaded" (spaces around `&`), rejoined
pin renders at screen centre, collapsed summary "Pinned: 25.8104,
-80.1300" (`desktop-0.3.20-rejoined3.png`). This is the same
desktop-only observation as 0.3.19 (5 taps, Return works, Ramus
0.3.16/0.3.17/0.3.18/0.3.19 proved OPEN ROOM first-tap on the
device), so it is a desktop-harness observation to re-check
explicitly on the Ramus round, not a claimed regression. Desktop
cannot prove the Android IME handoff — the Ramus round is the
arbiter, using the focus-ring contract on the WORKING sheet field
(pink border = focus landed; dark navy + placeholder = never
landed). Known cosmetic, still present: the "SEARCH FOR A PLACE"
SectionLabel is half-clipped under the sheet header at the -132px
focus-scroll position (mid-scroll clipping, pre-existing through
0.3.19). Suggestions dropdown not verifiable on desktop (Nominatim
TLS MITM) — Ramus must confirm it appears from the sheet search
field and that tapping a suggestion pins + recentres.

## v0.3.19 — search bar moves back INSIDE creator-focus: same ancestry as the working sheet fields (Dec 10, 2026)

Version 0.3.19, code 27, 39 MB (40,466,039 bytes)
(`QuestDrop-0.3.19-debug.apk`, sha256
`6d486110044f0b7846d9c749252471db0ac27a24fb457d863305dda76e1fc99f`).
Same native Slint stack — no WebView, no HTML, no CSS, no Dioxus,
no Tauri. **Live launch is still to be re-verified on Ramus** — this
version was verified statically (`cargo test` 74 passed, 0 failed, 1
ignored; `apksigner verify` v2+v3; `aapt2` badging 0.3.19 / code 27;
`ANativeActivity_onCreate` present in both ABIs; no html/css/js/WebView
assets) and by a desktop visual check (see below), but no Ramus session
ran in this turn. **Pinch / double-tap zoom still needs the user's
real-phone test**: Ramus CLI cannot pinch or deliver a true double-tap.

**What differs between the top TextInput and the working ones.**
Ramus 0.3.18 (session af78bbda) proved with the focus ring that the
tap NEVER gives the top search TextInput focus at all — dark navy
border (26,34,55), placeholder visible, byte-identical screenshots,
centre AND top edge — while the sheet fields (YOUR NAME / PARTNER'S
NAME) type perfectly and the rejoin field takes codes fine on the
same device. Comparing the three TextInputs structurally (from
`ui/app.slint`): the sheet fields live inside `creator-focus`
FocusScope → sheet Rectangle → ScrollView → VerticalLayout → Field →
`ti`; the rejoin code/link fields live in a VerticalLayout with NO
FocusScope ancestor at all; the top search `Field` was the odd one
out — a direct child of `creator-root` FocusScope
(`focus-on-click: false`), as a SIBLING of `creator-focus`. Their
properties, parent layout, coverings, and focus-request paths are
otherwise the same: one Field, one transparent `ti` spanning the
pill, `focus-changed` forwarding, `edited`/`accepted` bindings, no
covering TouchArea, no overlay. The one structural difference left
is FocusScope ancestry. Slint 1.19.1 core was re-read for this round
(`items/text.rs`, `items/input_items.rs`, `input.rs`, `window.rs`):
TextInput Pressed (Left) sets cursor/anchor and returns `GrabMouse`;
Released (Left, Android-only) calls `ensure_focus_and_ime`, which
calls `set_focus_item(self_rc, true, FocusReason::PointerClick)` when
unfocused, else sends `InputMethodRequest::Enable`;
`set_focus_item` → `move_focus` → `publish_focus_item` (calls
`focus_event` on the TARGET item only, not ancestors) → FocusIn sets
`has_focus=true` and sends IME Enable. `FocusScope::input_event`
runs AFTER its children and takes focus itself only if `enabled &&
focus_on_click && Pressed && !has_focus`; its
`input_event_filter_before_children` always returns `ForwardEvent`;
its `focus_event` REJECTS FocusIn with `FocusReason::PointerClick`
when `!focus_on_click`. Window dispatch
(`process_mouse_input` → `send_mouse_event_to_item`) visits children
`TraversalOrder::FrontToBack` = reverse declaration order (last
declared = frontmost = visited first); `EventAccepted` or `GrabMouse`
aborts traversal. `Rectangle`'s filter returns `Intercept` only when
the item clips children AND the event is outside its geometry. The
vendored backend diff was re-verified against pristine Slint 1.19.1:
exactly the 3 documented `QUEST-DROP-PATCH.md` changes (`[touch]`
logging is `eprintln!`-only). Mechanistically nothing in Slint can
eat this tap — `publish_focus_item` only touches the target item, so
on paper the ancestry cannot block `set_focus_item(ti)` — yet the
device proves the tap never lands, and desktop XTEST passes on the
same code. The 0.3.13 combination (inside creator-focus + a fallback
TouchArea under the TextInput, whose filter claimed the gesture) was
totally broken; the combination "inside creator-focus + NO fallback
TouchArea" had never been tested on the device. That is what 0.3.19
ships.

**The change.** The `top-search` Field moved INSIDE `creator-focus`,
as its LAST child after the suggestions dropdown (frontmost, so it
gets first shot at taps in its geometry), sharing the sheet fields'
exact focus path. Nothing else about the bar changes: still y32,
one 26px pill, `focus-ring: true` (the ring stays as the arbiter),
`focus-changed` forwarding to Rust for the `[focus]` log, no
TouchArea inside the Field, no overlay, no geometry change. The
0.3.13 `tap-focus-fallback` property stays DELETED. Back with the
search focused now routes through `creator-focus`'s
`capture-key-pressed` (blur + handle-back), same as a sheet field.
The v0.3.14 ancestry comment block is rewritten for the reversal
(0.3.14's move OUT fixed centre search once on Ramus 0.3.14, then it
broke again in 0.3.16 with no `.slint` change). Kept from 0.3.18:
`logical_window_size()` pin fix, single-lock `centre_for_grid()`,
rejoin-field clear, header Leave room, native Back, focus ring.
Build script: VERSION_NAME 0.3.19, VERSION_CODE 27; new v0.3.19
static checks assert the bar is inside creator-focus (after the
dropdown, before the scrim comment), still y32 / 26px / focus-ring
on / `focus-changed` forwarding, no fallback property anywhere, no
TouchArea in any Field, scrim still solid `#000000E6`. Two older
checks were re-anchored because the bar moved before the scrim: the
v0.3.9/v0.3.12 scrim slices now end at the toast comment instead of
the bar header, and the v0.3.12 dropdown slice now ends at the bar
instead of the toast. The v0.3.14 check (2) comment was rewritten
for the reversal (its assertions still pass). `USER_AGENT` bumped to
`QuestDrop/0.3.19 (RaggedyBlueBox)`.

**Ramus contract (unchanged):** pink border after centre AND
top-edge taps = focus landed; dark navy border + placeholder =
focus never landed; pink border but typing still not entering =
past focus at IME commit. If search STILL fails on the device
despite sharing the sheet fields' ancestry, the next step is
hypothesis 2 (top pill as a trigger for a working search field) or
hypothesis 3 (on-screen diagnostic), or a signed-in Ramus session
with adb logcat / a real-device test. Do NOT ship another
geometry/focus/overlay fix.

**Desktop visual check PROVEN this round (0.3.19 binary, Xvfb :99
at 480x900, real XTEST input).** The harness scripts had been lost
with `/tmp` in a VM replacement, so `xtest.py` (ctypes libXtst:
motion/button/key, incl. Shift for capitals) and `xfocus.py`
(`XSetInputFocus` on the "Quest Drop" window) were recreated and
saved durably under `~/workspace/.tmp-build/` this time.
Start screen clean v0.3.19 (`desktop-0.3.19-start.png`). Creator:
single dark rounded search pill, no inner square, "Loading map..."
overlay (tiles fail in the sandbox TLS MITM, as always;
`desktop-0.3.19-creator.png`). Centre tap + "miami" enters the
field, pink focus ring visible around the whole pill
(`desktop-0.3.19-search-centre.png`, `[focus] has-focus=true` +
`edited query_len=1..5 query="miami"`). Top-edge tap (240,60, ~4px
inside the pill) focuses too — `[focus] has-focus=true`, typing
lands (`edited query_len=1..5 query="miami"`, pink ring visible,
`desktop-0.3.19-search-topedge.png`). Map tap drops the pin exactly
at the tap spot, toast "Pin dropped.", collapsed sheet "Pinned:
25.7952, -80.1301" (`desktop-0.3.19-pin.png`, `[hit] drop-pin-at
fx=0.498 fy=0.420`). Sheet expands; YOUR NAME takes "Test Sender"
(avatar "T"), PARTNER'S NAME takes "Test Partner" — both in the
right fields, photo path empty (`desktop-0.3.19-sheet-name.png`,
`desktop-0.3.19-sheet-partner3.png`). Preset fills (Dinner: "Pick
up dinner" + details, pill highlighted pink, toast "Quest idea:
Pick up dinner", `desktop-0.3.19-preset.png`). SHARE succeeds
end-to-end first attempt — toast "Quest saved and link copied.
Send it to your partner.", footer swaps to "Quest saved - send the
link to your partner.", room saved as
`room-DROP-THDH-VN5D-BUXY.json` with sender "Test Sender", partner
"Test Partner", quest "Pick up dinner", lat 25.7952, lon -80.1301,
sent true (`desktop-0.3.19-share.png`). Leave room in the fixed
header fires first tap, back to start. Rejoin field clear proven
twice: COMING BACK shows an empty field, placeholder
"DROP-XXXX-XXXX-XXXX", OPEN ROOM dimmed
(`desktop-0.3.19-rejoin.png`, `/tmp/rejoin2.png`). Rejoin works:
typing "DROP-THDH-VN5D-BUXY" and pressing Return opens the room —
banner "Test Sender & Test Partner - Room loaded", pin restored at
screen centre, "Pinned: 25.7952, -80.1301", names restored in the
expanded sheet (`desktop-0.3.19-rejoined.png`,
`/tmp/leave2.png`). Desktop cannot prove the Android IME handoff —
the Ramus round is the arbiter, using the focus-ring contract.
**Desktop-only observation, NOT a 0.3.19 regression:** the OPEN
ROOM button tap did nothing on desktop (5 taps incl. a 1s slow
press and a tap with the field already blurred), while Return
opens the room instantly and other QButtons (NEW QUEST, COMING
BACK, SHARE QUEST) fire first tap on desktop. The rejoin screen
lives inside a ScrollView (screen 1), like the start screen and
the sheet — but those buttons work, so ScrollView delay alone does
not explain it. 0.3.19 changed nothing in the rejoin/QButton path,
the 0.3.18 desktop check never tested the OPEN ROOM button tap
(only field clear + select-all), and Ramus 0.3.16/0.3.17/0.3.18
proved OPEN ROOM first-tap on the device — so this is a
desktop-harness observation to re-check explicitly on the Ramus
round, not a claimed regression and not something to blind-fix
here. Harness notes: aim must be measured from screenshot pixels
before every click, and re-measured after ANY focus-scroll — the
focus-scroll mis-tap trap bit again (first partner-name attempt
landed nowhere because the sheet had scrolled after the YOUR NAME
focus-scroll; re-aiming at the field's new position worked).
The preset tap aimed at Flowers filled Dinner instead (aiming
artifact, app stored the tapped preset faithfully). The pointer
position rendered in `ffmpeg -f x11grab` screenshots is unreliable
(it lags the real position); `xdotool getmouselocation` is ground
truth and confirmed the pointer exactly at the click point. Escape
is not mapped to Android Back on desktop. Suggestions and tiles
cannot load on desktop (sandbox TLS MITM), as always. Mid-scroll
clipping persists (cosmetic, known): the focused field's label and
the partner field half-clip under the NEW QUEST header at
mid-scroll positions.

## v0.3.18 — search bisect finds no culprit; focus-ring diagnostic, rejoin clear, Leave room in the header (Dec 10, 2026)

Version 0.3.18, code 26, 39 MB
(`QuestDrop-0.3.18-debug.apk`, sha256
`99d7d86e17184886ca2e33d47713d1de52b69e361a2c7c126838cfe7664ebe5f`).
Same native Slint stack — no WebView, no HTML, no CSS, no Dioxus,
no Tauri. **Live launch is still to be re-verified on Ramus** — this
version was verified statically (`cargo test` 74 passed, 0 failed, 1
ignored; `apksigner verify` v2+v3; `aapt2` badging 0.3.18 / code 26;
`ANativeActivity_onCreate` present in both ABIs; no html/css/js/WebView
assets) and by a desktop visual check (see below), but no Ramus session
ran in this turn. **Pinch / double-tap zoom still needs the user's
real-phone test**: Ramus CLI cannot pinch or deliver a true double-tap.

**Bisect 0.3.14→0.3.16 — COMPLETE, no code-level culprit found.**
Every change in that window that touches the Android input/focus path
was read from source and exonerated: (1) the vendored backend `[touch]`
logging (0.3.15) is `eprintln!`-only, placed BEFORE dispatch in the
Down/Up/Cancel branches, and touches neither `position`, the dispatched
events, nor any return value — diffed against pristine Slint 1.19.1,
the only backend changes are the 3 documented in
`QUEST-DROP-PATCH.md`; (2) the Back fallback hook (0.3.12) predates
0.3.14 and is unchanged, Back passes on the device; (3) the centred
tile grid (0.3.15) is tile models + geometry only, no input handling;
(4) the `[hit]` logging (0.3.15) is `eprintln!`-only, map-only;
(5) `centre_for_grid()` (0.3.16) is a pure single-lock read refactor
of the same values; (6) the `.slint` search bar is structurally
unchanged since 0.3.14 — one Field under `creator-root`
(`focus-on-click: false`), no covering TouchArea, no overlay, scrim
ends where the pill starts; (7) `logical_window_size()` (0.3.17)
landed AFTER the regression started, is tile geometry only, and FIXED
the pin. Slint 1.19.1 core was read in full for the focus path:
TextInput Pressed → `GrabMouse`, Released (Android-only) →
`ensure_focus_and_ime` → `set_focus_item(PointerClick)` → `move_focus`
→ `publish_focus_item` → `focus_event(FocusIn)` →
`InputMethodRequest::Enable` → backend shows the keyboard.
`FocusScope::input_event` takes focus only if `enabled &&
focus_on_click && Pressed && !has_focus`; `creator-root` has
`focus-on-click: false`, so it can never steal focus. The
delayed-press mechanism comes only from Flickable, and the search bar
is not inside one. The backend touch conversion (`(raw - offset) /
scale`, offset (0,0)) is upstream except the `[touch]` logs and the
Back fallback. There is NO `handle_focus_change` override in the
vendored backend (default no-op). So the regression has no code-level
cause in the diff — it is a device/runtime-only behaviour (or a
Ramus-device difference). **No further geometry/focus/overlay fix is
shipped** — those are ruled out eight times over — and no covering
TouchArea (the 0.3.13 lesson: a TouchArea inside a Field claims the
gesture the TextInput's own Released handler needs; the build script
now asserts no TouchArea lives inside a Field).

**Diagnostic instead: a visible focus ring on the search bar.**
`Field` gains `focus-ring: bool`; when on and `ti.has-focus`, the
border becomes 2px pink. The top search bar sets `focus-ring: true`.
Ramus contract: after a centre AND a top-edge tap, report the border
colour + whether the placeholder is showing + whether the keyboard
opened. Pink border = focus landed; normal border + placeholder
visible = focus never landed; pink border but typing still does not
enter = the failure is past focus (IME commit), and the next step is a
signed-in Ramus session with adb logcat or a real device, since trial
logcat cannot see app logs. Do NOT ship another geometry/overlay fix
without proving focus lands on the TextInput on a real device.

**Rejoin field append bug — fixed.** `Field` gains
`select-all-on-focus: bool`; `changed has-focus` calls
`ti.select-all()` on focus gain when enabled (Slint
`TextInput::select_all` is public, sets anchor 0 / cursor to text
length). Both rejoin fields (code and link) set it. The code is also
cleared on entering COMING BACK (`on_coming_back`, since v0.3.0) AND
on leaving it — `handle-back` screen-1 branch in `.slint` and
`on_back_to_start` in `src/bridge.rs` both clear `rejoin-code` and
`rejoin-link`. A second tap (field already focused) does NOT
re-select — the handler only fires on focus gain — so editing one
character still works. The 0.3.17 mechanism is confirmed from its
screenshots: the tap placed the cursor mid-text (position 16, before
the QD code's last "A") and typing inserted there; the native
"Select all" then typing replaced only part.

**Leave room in the fixed header.** The sheet header is now a
HorizontalLayout — "NEW QUEST" (stretch) + a "< Leave room" link
Rectangle (128px wide, pink 16px bold, right-aligned) whose TouchArea
fires `root.leave-room()` on pointer-down (`PointerEventKind.down`),
press semantics per v0.3.11 (the header moves when the keyboard hides,
so a release can land outside after the shift — exactly the 0.3.10
failure). The old QButton "< Leave room" (first scroll item) is
removed; the room banner is now the first scroll item. Always visible
when the sheet is expanded, at every scroll position. Mid-scroll row
clipping itself is inherent to scrolling and unchanged.

**Desktop visual check PROVEN this round (0.3.18 binary, Xvfb :99
at 480x900, real XTEST input, `/tmp/xtest.py` + `/tmp/xfocus.py`).**
Start screen clean v0.3.18 (`desktop-0.3.18-start.png`). Creator:
single dark rounded search pill, no inner square
(`desktop-0.3.18-creator2.png`). Centre tap + "miami" enters the
field with the pink focus ring visible around the whole pill
(`desktop-0.3.18-search-centre.png`, `[focus] has-focus=true` +
`edited query_len=1..5 query="miami"`). Top-edge tap (240,36, 4px
inside the pill) focuses too — `[focus] has-focus=true`, typing
appends (`edited query_len=6 query="miamiz"`, pink ring visible,
`desktop-0.3.18-search-topedge.png`). Map tap drops the pin exactly
at the tap spot, toast "Pin dropped.", collapsed sheet "Pinned:
25.7907, -80.1300" (`desktop-0.3.18-pin.png`). Rejoin clear proven:
field held "test", left via "< Back", re-entered COMING BACK — field
empty, placeholder showing, OPEN ROOM dimmed
(`desktop-0.3.18-rejoin-cleared.png`). Select-all-on-focus proven:
typed "drop-aaaa-aaaa-aaaa", moved focus to the link field, re-tapped
the code field, typed "drop-cccc-cccc-cccc" — the old concatenated
text was fully replaced, field reads exactly "drop-cccc-cccc-cccc"
(`desktop-0.3.18-rejoin-selectall2.png`). Leave room link in the
fixed header, fires first tap when aimed at the text and returns to
start (`desktop-0.3.18-leave3.png`). Sheet expands; preset fills
(Groceries: "Do the grocery run" + details, pill highlighted pink,
toast "Quest idea: Do the grocery run",
`desktop-0.3.18-preset.png`). SHARE succeeds end-to-end first
attempt at the measured button centre — toast "Quest saved and link
copied. Send it to your partner.", footer swaps to "Quest saved -
send the link to your partner.", room saved as
`room-DROP-L7DH-YR6P-W6W4.json` with sender "test sender", partner
"test partner", quest "buy her flowers", lat 25.7907, lon -80.1300,
sent true (`desktop-0.3.18-redo-share.png`). Harness notes: aim must
be measured from screenshot pixels before every click — my
y-estimates from scaled views were repeatedly ~60px off (NEW QUEST
is y486-537, the rejoin PAIRING CODE field y328-380, the Leave room
link text y201-211, only ~20px tall). The focus-scroll mis-tap trap
bit the first SHARE attempt again ("Test Partner" landed in the
photo-path field because the sheet had scrolled after the YOUR NAME
focus-scroll; SHARE correctly refused with the named error "Add your
partner's name to share.") — the app stores text faithfully in the
focused field; on a real device the user sees the sheet move and
adjusts. Drag and wheel scrolling did not move the sheet under
synthetic XTEST input (Ramus touch drag scrolls it fine); the
collapse/expand handle tap also did nothing on desktop. Suggestions
cannot load on desktop (Nominatim fails through the sandbox TLS
MITM); tiles fail there as always, "Loading map..." overlay as
expected. Kept from 0.3.17: the `centre_for_grid()` single-lock read
and the build-script lock grep, `logical_window_size()` pin fix,
native Back, share/rejoin, DONE/Undo/Delete, presets, map/seam/clock,
focus-scroll, square pill, rounded dropdown, teardrop fix, fixed
SHARE footer, pinch/double-tap zoom only, credit, Inter font, drawn
icons.

## v0.3.17 — pin bias fixed: the window size was physical, not logical; search exonerated by desktop proof (Dec 10, 2026)

Version 0.3.17, code 25, 39 MB
(`QuestDrop-0.3.17-debug.apk`, sha256
`3d6f16e3954e3a986552d1d8210f93f63c87401a5ac6b649c2bfde6317e020a8`).
Same native Slint stack — no WebView, no HTML, no CSS, no Dioxus,
no Tauri. **Live launch is still to be re-verified on Ramus** — this
version was verified statically (`cargo test` 74 passed, 0 failed, 1
ignored; `apksigner verify` v2+v3; `aapt2` badging 0.3.17 / code 25;
`ANativeActivity_onCreate` present in both ABIs; no html/css/js/WebView
assets) and by a desktop visual check (see below), but no Ramus session
ran in this turn. **Pinch / double-tap zoom still needs the user's
real-phone test**: Ramus CLI cannot pinch or deliver a true double-tap.

**Root cause of the pin bias — PROVEN by measurement, not guessed
(Ramus 0.3.16, session f94b93cb).** A tap on Alton Rd ~26th St stored
a lat/lon whose label read "Esmé Miami Beach, Española Way" (~14th
St, ~12 blocks south), and a rejoined pin sat ~2 blocks south of its
drop spot. The Rust tap→latlon math was checked first and is
self-consistent (new test `pin_sits_inside_its_own_tile_at_ramus_geometry`
passes, and the stored lat/lons reverse-geocode through Nominatim to
exactly the labels the tester saw) — so the bug was in the RENDER,
not the math. Measurement: a least-squares fit of 9 Nominatim street
latitudes against their screen-y in the 0.3.16 `test-0.3.16-map-0s.jpg`
(first creator view, default centre, no pan before it) gives a tile
size of ~396 physical px and a grid centre at physical (609, 1366),
residuals within ±37px. A tile composite built with exactly that
geometry aligns landmark-for-landmark with the screenshot (I-195,
SR 907A, SR 112, golf course, 40th–19th St), while the correct
composite does not. The geometry is `tile_px = 240` with the grid
centre at logical (360, 808): `refresh_tiles` read the window size
from `slint::Window::size()`, which Slint 1.19.1 documents as
**physical screen coordinates** ("Returns the size of the window on
the screen, in physical screen coordinates", `api.rs`), and used it
as if it were logical. On the Ramus device (720x1616 physical at
scale ~1.69) that computed `tile_px = 720/3 = 240` instead of
`426/3 = 142`, so every tile rendered 240 logical = 406 physical px
(1.69x too big) with the grid centre off the window centre — the tile
content at a tap sat ~1.4 tiles north of the lat/lon the (correct,
logical) pin math computed for it. On desktop the scale is 1.0, so
physical == logical and the bug was invisible there, which is why
every desktop check passed while Ramus showed the bias. The rejoin
"shift" is the same bug, not a second one: the rejoined pin was
measured (gift-pixel bounding box) rendering at exactly screen centre
(0.5, 0.5) — the brief's "x≈0.36" was a misread of the pin's left
edge — but the tile content under it was ~1.4 tiles north of the
pin's lat/lon, so it sat over ~25th St instead of its own ~14th St
street. `pin_fraction_for` returns (0.5, 0.5) when centre == pin, as
the code always intended.

**Fix.** `logical_window_size()` in `src/bridge.rs` divides
`Window::size()` by `Window::scale_factor()`; `refresh_tiles` and
`run_ui` both read the window through it, and the build script now
asserts no raw `window().size()` feeds layout geometry anywhere
else. Regression tests: `logical_size_divides_physical_by_scale_factor`,
`ramus_grid_centre_is_the_screen_centre` (tile_px ~142, grid centre
== window centre at Ramus geometry), and
`ramus_pin_round_trips_at_logical_geometry` (tap (0.43, 0.56) stores
(25.7867, -80.1323) — the golf club / Alton Rd ground truth, not
Española Way — draws back at (0.43, 0.56), and draws at (0.5, 0.5)
after a rejoin). 74 tests total, up from 70.

**Search — the 0.3.16 "broken entirely" has no code-level cause in
the 0.3.14→0.3.16 diff, so no blind fix is shipped for it.** The
brief's prime suspect is disproven: the vendored backend was diffed
against pristine Slint 1.19.1 and the 0.3.15 `[touch]` logging is
`eprintln!`-only, inserted before the existing dispatch — it does not
touch `position`, the dispatched events, or the return values, so it
cannot consume a tap. The bar ancestry is unchanged since 0.3.14
(bar under `creator-root`, `focus-on-click: false`; Slint source
confirms such a FocusScope returns `EventIgnored` and can never take
focus), the bridge search handlers are log-only, and the Android
touch conversion (`(raw - offset) / scale`, offset (0,0)) is correct
by code inspection. Decisive empirical check: centre AND top-edge
search were proven to type on desktop with the 0.3.16 code and again
on 0.3.17, using real XTEST input (see below) — tap focuses the field
(`[focus] search has-focus=true`), typing enters it (`edited
query_len=1..5 query="miami"`), top edge (4px inside the pill) focuses
too. The Slint focus path (`ensure_focus_and_ime` on Released →
`set_focus_item` → backend `handle_focus_change` → IME Enable) is
intact in this code. So the 0.3.16 Ramus search failure is not
explained by any app-code change; the Ramus retest of 0.3.17 must
arbitrate it by behaviour (typing actually enters the field), with
the `[touch]` / `[focus]` / `[hit]` instrumentation — which stays in,
eprintln-only and harmless — as the diagnostic if it reproduces.
Desktop cannot prove the Android IME handoff, and this round does not
claim to.

**Desktop visual check PROVEN this round (0.3.17 binary, Xvfb :99
at 480x900, real XTEST input).** The VM lost xdotool/openbox, and
winit ignores `XSendEvent` clicks, so this round extracted
`libXtst.so.6` from the Debian `libxtst6` package
(`deb.debian.org`, the only reachable mirror) and drove the app with
Python ctypes `XTestFakeMotionEvent` / `XTestFakeButtonEvent` /
`XTestFakeKeyEvent` (`/tmp/xtest.py`); bare Xvfb has no window
manager, so keyboard focus had to be set explicitly with
`XSetInputFocus` on the app window before typing worked — the first
type attempt without it produced the exact 0.3.16 symptom (field
focused, no text entered), a harness artefact, not an app bug. Flow
verified: start screen v0.3.17 (`desktop-0.3.17-start.png`); creator
with single dark rounded search pill, no inner square
(`desktop-0.3.17-creator.png`); centre tap + "Miami" enters the field
(`desktop-0.3.17-search-centre.png`, `[focus] has-focus=true` +
`edited query_len=5 query="miami"`); top-edge tap (240,36) focuses
(`has-focus=true`); map tap drops the pin exactly at the tap spot
with label "Pinned: 25.7938, -80.1300", independently recomputed
from the tap fraction as 25.7938 (`desktop-0.3.17-pin.png`); sheet
expands, names type in, photo-path field cleared after the known
focus-scroll mis-tap put "Test Partner" into it (same trap as the
0.3.14 desktop check — the app stores text faithfully in the focused
field; a Ramus-visible UX trap, not a data bug); quest typed;
SHARE succeeds first attempt at the measured button centre —
toast "Quest saved and link copied. Send it to your partner.",
footer swaps to "Quest saved - send the link to your partner.",
room saved as `room-DROP-SMX6-4N7N-RCZP.json` with lat 25.7937912,
lon -80.1300, exactly the tap fraction
(`desktop-0.3.17-share.png`). Two harness notes: my first SHARE
click landed 14px above the button (y770 vs the button's measured
y784-835) and did nothing — aim, not the app; and the Flowers preset
tap did not fill on desktop (two attempts, QUEST stayed empty) while
presets passed on Ramus 0.3.16 — likely the same aiming/scroll
artefact, needs the Ramus round to confirm, so it is reported here
rather than claimed as a regression. Suggestions cannot load on
desktop (Nominatim fails through the sandbox TLS MITM), and the
"Loading map..." overlay stayed up while tiles failed, as always in
the sandbox; tiles did eventually load late in the session. Kept
from 0.3.16: the `centre_for_grid()` single-lock read and the
build-script lock grep, native Back, share/rejoin, DONE/Undo/Delete,
Leave room, map/seam/clock, focus-scroll, square pill, rounded
dropdown, teardrop fix, fixed SHARE footer, pinch/double-tap zoom
only, credit, Inter font, drawn icons.

## v0.3.16 — launch ANR fixed: the app deadlocked on its own Mutex before the first frame (Dec 10, 2026)

Version 0.3.16, code 24, 39 MB
(`QuestDrop-0.3.16-debug.apk`, sha256
`27bbe2b6387432fb509b4ea2726713f3e8c0de5ee8cb54698874e430c3e544de`).
Same native Slint stack — no WebView, no HTML, no CSS, no Dioxus,
no Tauri. **Live launch is still to be re-verified on Ramus** — this
version was verified statically (`cargo test` 70 passed, 0 failed, 1
ignored; `apksigner verify`; `aapt2` badging 0.3.16 / code 24;
`ANativeActivity_onCreate` present in both ABIs; no html/css/js/WebView
assets) and by a desktop cold launch (see below), but no Ramus session
ran in this turn. **Pinch / double-tap zoom still needs the user's
real-phone test**: Ramus CLI cannot pinch or deliver a true double-tap.

**Root cause — a self-deadlock, not the centred grid and not window
creation (Ramus 0.3.15, session c78b1760).** 0.3.15 never got past the
splash on two cold launches: splash only, identical frames at 0s/60s/
120s, BACK produced "Quest Drop isn't responding", `app_exit` reason
`anr`, "Input dispatching timed out (Application does not have a
focused window)", NativeActivity never added a window, zero FATAL —
a hang, not a crash. The 0.3.15 round notes blamed `AppWindow::new()`
and sandbox X/GL flakiness; both were wrong. Proven this round with
`[boot]` markers, strace, and a minimal repro (a 10-line program with
the same pattern deadlocks, exit 124): `refresh_tiles` called
`grid_centre_fraction(state.lock().unwrap().centre_lat,
state.lock().unwrap().centre_lon, state.lock().unwrap().zoom)`.
The three `MutexGuard` temporaries live until the end of the enclosing
call expression, so the first guard was still alive when the second
`lock()` ran — `std::sync::Mutex` is not re-entrant, so the main
thread deadlocked on itself before the first `[tile]` log, before
`ui.run()`, and therefore before the NativeActivity window was ever
added. On desktop the same hang reproduced exactly (main thread
parked on a futex, X connected, zero output); the old release binary
launched fine in the same environment, which ruled out the sandbox.
The centred-grid math was innocent; the lock pattern was the bug.

**Fix.** `centre_for_grid()` in `src/bridge.rs` reads
`(centre_lat, centre_lon, zoom)` under ONE lock acquisition and
returns owned values; `refresh_tiles` calls it instead of the
triple-lock expression. Regression test
`centre_for_grid_reads_under_one_lock` (70 tests total). The build
script now greps for the shape — two `lock().unwrap()` calls with
no `;` between them in `src/` — so it can never come back. Kept
from 0.3.15: the centred tile grid and pin math, the `[touch]` /
`[hit]` logging, centre search + focus log, native Back,
share/rejoin, DONE/Undo/Delete, Leave room, map/seam/clock,
focus-scroll, square pill, rounded dropdown, teardrop fix, fixed
SHARE footer, pinch/double-tap zoom only, credit, Inter font,
drawn icons.

**Desktop cold launch PROVEN this round (the 0.3.15 "environmental"
hang was the app).** Fresh launch under Xvfb :98 at 480x900: the
process stays alive, `[tile] refresh zoom=15 rows=8 cols=4
tile_px=160 win=480x900 cells=32 centre_frac=(0.389,0.929)` is the
first log line, and the start screen renders
(`desktop-0.3.16-start.png`: QUEST DROP v0.3.16, gift hero, NEW QUEST
/ COMING BACK, Created by RaggedyBlueBox). Tile fetches fail in the
sandbox as always (egress proxy MITMs TLS, `status None`), so tile
sharpness still needs Ramus. Note: this VM lost its apt-installed
tools (openbox, xdotool, gdb, libxkbcommon-x11 are all gone after a
VM replacement), so screenshots use `ffmpeg -f x11grab` and clicks
use raw X11 `XSendEvent` via ctypes — the synthetic click did not
reach the app (winit ignores `send_event` clicks), so no creator
screenshot this round; Ramus covers the creator flow. The
libxkbcommon-x11 panic on first launch was fixed by pointing
`LD_LIBRARY_PATH` at the emulator's bundled copy
(`~/Android/sdk/emulator/lib64/qt/lib`).

## v0.3.15 — pin sits on the street its label names; top-edge tap gets a hit log, not another blind fix (Dec 10, 2026)

Version 0.3.15, code 23, 39 MB
(`QuestDrop-0.3.15-debug.apk`, sha256
`a03d6b01c24729bca655e5dc693a10b1b7d61f2bda194b3d3231f62531c17f1a`).
Same native Slint stack — no WebView, no HTML, no CSS, no Dioxus,
no Tauri. **Live launch is still to be re-verified on Ramus** — this
version was verified statically (`cargo test` 69 passed, 0 failed, 1
ignored; `apksigner verify`; `aapt2` badging 0.3.15 / code 23;
`ANativeActivity_onCreate` present in both ABIs; no html/css/js/WebView
assets), but the desktop visual check is BLOCKED this round (see
below) and no Ramus session ran in this turn. **Pinch / double-tap
zoom still needs the user's real-phone test**: Ramus CLI cannot pinch
or deliver a true double-tap.

**1. Pin position — root cause found and fixed (Ramus 0.3.14).**
At drop, the pin rendered next to "Northwest 29th/30th Street"
while its label said "318, Northwest 10th Street, Overtown"
(~20 blocks off); after rejoin it rendered next to Moore Park /
"Northwest 34th Street" (~6 blocks north of the drop spot) while
the label still said NW 10th. The mechanism: the tile grid was
ANCHORED to tile boundaries at the map rectangle's top-left
(`build_tile_model` placed tile (cx-1, cy-rows/2) at x=0, y=0),
while the pin math (`latlon_from_map_fraction_rows` /
`map_fraction_from_latlon_rows`) assumed the rectangle was CENTRED
on centre_lat/lon and spanned exactly `rows` tiles tall. Both
assumptions were wrong. Quantified at the default view (zoom 15,
centre tile float x=9090.389, y=13952.929): the centre sits at
y-fraction 0.929 inside its tile (0.43 tiles south of the tile
centre), and the grid is `rows*tile_px` tall while only `win_h`
is visible (`rows = ceil(win_h/tile_px)+2`, ~2.3 spare tiles below
the screen) — so the screen centre is ~1.1 tiles north of the
centre tile's centre, and a tap's lat/lon (and its reverse-geocode
label) landed ~2 tiles south of the street the pin visibly sat on.
On rejoin the centre becomes the pin's lat/lon, the tile-fractional
offset changes, and the pin re-rendered ~6 blocks north. The old
math round-tripped (drop and draw used the same wrong conversion,
so the pin re-appeared at the tap spot), which is why earlier tests
passed while the LABEL was wrong. The fix is a CENTRED grid
(`src/tiles.rs::tile_grid_centred`, 4 columns — a fractional tile
offset always leaves a gap on one side of a 3-tile-wide window —
centre tile at col 2, row rows/2, positioned so the centre point
sits exactly at the screen centre, fractional offset included),
and pin math that uses the VISIBLE height in tiles
(`win_h / tile_px`, stored as `map_visible_height_tiles`) instead
of `rows` (`src/map.rs::latlon_from_map_fraction_centred`,
`map_fraction_from_latlon_centred`, `pan_centre_by_fraction_centred`,
`grid_centre_fraction`). A pin at the centre now draws at (0.5,
0.5) AND sits on the street its label names, and rejoin restores
the same spot because centre, pin and grid move together. New
tests: `centred_grid_pin_math_matches_the_rendered_map` (map.rs),
`tile_grid_centred_has_four_columns_and_centre_at_col_two`
(tiles.rs), and `pin_latlon_round_trips_through_share_and_rejoin_unchanged`
(bridge.rs — tap -> share -> serialise -> load -> restore: the pin
lat/lon is identical at every step and draws at the same fraction).
The old rows helpers are kept for their existing tests. `prefetch_tiles`
now prefetches the centred grid too.

**2. Search top edge — instrumentation, NOT a seventh blind fix.**
The 0.3.14 ancestry fix did not change the observed behaviour
(Ramus session 51133aab: tap at y=0.05, 26px inside the pill, no
focus, no keyboard, byte-identical screenshot, no `[focus]` line).
Slint-side geometry and ancestry have now been ruled out six times
over, so this version logs WHICH element receives the tap instead
of moving the bar or adding an overlay (the bar stays at y32, one
26px pill, under `creator-root`). Three log legs, all `eprintln!`
on the same channel as `[focus]` / `[tile]`:
- `[touch] down/up/cancel raw=(x,y) logical=(x,y) scale=... offset=...`
  in the vendored backend (`vendor/i-slint-backend-android-activity/androidwindowadapter.rs`,
  documented as change 3 in `QUEST-DROP-PATCH.md`) — the ground
  truth for what Slint receives from the OS, on every MotionEvent
  Down/Up/Cancel (no Moved, so it cannot flood logcat). The
  backend's `pointer_logical_position` subtracts an `offset` that
  is always (0,0) — that theory is dead, the log will prove it.
- `[hit] map-touch down fx=... fy=...` from the new
  `map-pointer-down` callback (fired in the existing map-touch
  pointer-event Down handler, no behaviour change).
- `[hit] drop-pin-at fx=... fy=...` and `[hit] pan-map-by dfx=...
  dfy=...` at the entry of those callbacks in `bridge.rs`.
Ramus proof protocol for the next round: tap the top edge, pull
logcat IMMEDIATELY (500 lines cover only seconds of system
chatter), grep `[touch]`, `[focus]`, `[hit]`. The decision tree:
`[touch] down` at logical y≈46 + `[focus] search has-focus=true`
= the tap reached the search; `[touch] down` at y≈46 +
`[hit] map-touch down` = the tap reached the map, not the bar
(dispatch-level cause); `[touch] down` at a logical y outside the
pill = backend coordinate conversion is the bug (fix in the
vendored backend); NO `[touch]` line at all = the OS swallowed the
tap before Slint ever saw it (system status-bar touch region —
the fix is then to move the bar below that region, not more Slint
geometry). A Cancel after a Down would likewise explain a tap
that produced no focus and no pin.

**3. Mid-scroll clipping (cosmetic).** Unchanged from 0.3.14: the
56px sheet top fade softens the cut but cannot eliminate
mid-element clipping entirely, which is inherent to scrolling.

**Desktop visual check BLOCKED this round (environmental, not the
app).** The desktop binary hangs at startup under Xvfb in this
session: it connects to X (winit helper windows appear) but never
creates its window and prints NOTHING — no `[tile] refresh` line,
which is the first log `run_ui` emits. The hang is inside
`AppWindow::new()` (Slint backend / winit init), before any
0.3.15 code runs: the code between `new()` and the first log line
is pure computation (`SharedState::default`, blank tile models),
and the same hang reproduces with the software renderer
(`SLINT_BACKEND=software`), with and without openbox, and with a
bare Xvfb. The same recipe produced real screenshots in the
0.3.14 round (09:52 UTC, `desktop-0.3.14-*.png`, same Xvfb +
openbox at 520x980, same `QUESTDROP_DESKTOP_SIZE=480x900`), so
this is a sandbox X/GL-stack regression or flakiness, not a
0.3.15 regression — nothing in 0.3.15 touches window creation.
The APK is unaffected (Android uses NativeActivity, not winit
desktop). Desktop screenshots for 0.3.15 therefore do not exist;
the Ramus round is the proof for both the centred pin grid and
the top-edge hit log. Kept from 0.3.14: centre search + focus log,
native Back, share/rejoin, DONE/Undo/Delete, Leave room,
map/seam/clock, focus-scroll, square pill, rounded dropdown,
teardrop fix, fixed SHARE footer, pinch/double-tap zoom only,
credit, Inter font, drawn icons.

## v0.3.14 — search takes NO input at all: ancestry fix + [focus] proof log (Dec 10, 2026)

Version 0.3.14, code 22, 39 MB
(`QuestDrop-0.3.14-debug.apk`, sha256
`05f0541a51bb0dc88513e201ff64547b88f978b3d80c92e206f49600fb78a483`).
Same native Slint stack — no WebView, no HTML, no CSS, no Dioxus,
no Tauri. **Live launch is still to be re-verified on Ramus** — this
version was verified statically (`cargo test` 66 passed, 0 failed, 1
ignored; `apksigner verify`; `aapt2` badging 0.3.14 / code 22;
`ANativeActivity_onCreate` present in both ABIs; no html/css/js/WebView
assets) and visually on a desktop Xvfb run at 480x900 (see below), but
no Ramus session ran in this turn. **Pinch / double-tap zoom still
needs the user's real-phone test**: Ramus CLI cannot pinch or deliver
a true double-tap. Desktop cannot prove the Android IME handoff, so
the search fix still needs the Ramus round to prove live — the desktop
check below only proves the Slint-side delivery, and this time it
carries a log the Ramus round can grep for proof instead of another
geometry guess.

**1. Search BROKEN ENTIRELY in 0.3.13 — the fallback was the
regression.** Ramus 0.3.13 (session 204dcdfc-df78-421e-afe3-5ca2720da468,
Dec 10, 2026): the top search bar took NO typed input at all, centre
taps included, three attempts, all identical. Tap the top edge
(0.5, 0.045) — keyboard opens, type "Miami" — the field stays on
its placeholder, no suggestions. Tap the centre (0.5, 0.065),
type "Miami" again — field still empty; the keyboard composing
strip reads "iMiami". Press BACK (keyboard hides), tap centre
fresh, type "Miami" a third time — field still empty; the
composing strip reads "iMiamiMiami": all three typings accumulated
in the composing buffer, none committed. Typing worked perfectly
in the sheet fields (YOUR NAME took "Test Sender", PARTNER'S NAME
took "Test Partner"), so the IME works globally — the failure is
specific to the top search TextInput. The 0.3.13 fallback TouchArea
(under the TextInput, fires `ti.focus()` on `clicked`) did NOT fix
it, and the mechanism is now read out of Slint 1.19.1 source rather
than guessed from screenshots: on Android, a TextInput opens the
keyboard only in `ensure_focus_and_ime`, which runs ONLY on the
TextInput's own `Released` event (on Pressed it is cfg'd out on
Android/iOS; on desktop/winit it runs on Pressed, which is why
programmatic focus *looks* like it works on desktop). The
`creator-focus` FocusScope's `input_event` runs AFTER its children
and, if `focus_on_click` and a Pressed arrives while it is
unfocused, calls `set_focus_item` on ITSELF and returns
`EventAccepted` — so it swallows the Pressed, takes focus itself,
and the TextInput's Released handler never runs. The fallback
never fired because the TextInput takes the hit (it is declared
after the TouchArea, so it is hit first and returns `GrabMouse`
on Pressed). Net: an IME session exists (keyboard opens) but
Slint focus points at the FocusScope, so keystrokes sit in the
composing buffer forever.

**2. Fix — instrument first, move the ancestry, delete the
fallback, no new overlay.** (a) Proof: `Field` gains a
`focus-changed(bool)` callback, fired in `changed has-focus`
(`root.focus-changed(ti.has-focus); if (ti.has-focus) {
root.focus-scroll(); }`); `AppWindow` gains
`callback search-focus-changed(bool);`; Rust wires it in
`bridge.rs` (`search_focus_log_line` helper, `ui.on_search_focus_changed`)
and logs `[focus] search has-focus=true query_len=0` on focus and
`[focus] search edited query_len=5 query="Miami"` on typing, via
`eprintln!` — the same channel as the `[tile]` logs, greppable in
logcat. The Ramus contract: after a tap on the bar, logcat must
show `[focus] search has-focus=true` BEFORE typing, centre AND top
edge; `has-focus=false` (or no line) after a tap means Slint focus
is elsewhere and typing will strand in the IME composing buffer,
as in 0.3.13 — in that case do NOT ship another geometry or overlay
fix; the ancestry above the bar is the suspect. (b) Ancestry: the
bar moves OUT of the `creator-focus` FocusScope entirely. A new
`creator-root` FocusScope (`focus-on-click: false`,
`focus-on-tab-navigation: false`) wraps the creator screen; the
bar lives directly under it, as a sibling of `creator-focus`, so a
tap on the bar never enters the FocusScope's subtree at all and no
FocusScope `input_event` can swallow an unhandled Pressed. The
suggestions dropdown moves back INSIDE `creator-focus`, after the
sheet (it calls `creator-focus.focus()` to blur the field and hide
the keyboard on suggestion tap, and that id is only visible inside
the FocusScope; declared after the sheet so it paints above it when
the sheet is expanded). The bar does NOT move (y32, 26px pill,
geometry ruled out six times over). (c) The 0.3.13 fallback is
DELETED — `tap-focus-fallback` property, the TouchArea, and
`search_fallback_covers` in `map.rs` are all gone; `map.rs` now
pins the contract with `no_toucharea_may_live_in_the_search_field`
(the pill span: top edge, 46/53/66/83 inside; 31/84 outside).
(d) Square-in-pill re-checked at the component level: the Field's
TextInput is transparent with no background/border of its own, so
there is no inner square to show through inside the pill — Ramus
0.3.13 screenshots already showed a single dark rounded pill.

**3. The restructure tripped a real compile error, and fixing it
exposed a latent layout mistake.** Moving the creator under a new
wrapper first produced a binding loop (a plain Rectangle wrapper
fed its size back into the enclosing VerticalLayout) and then, once
the wrapper was a FocusScope, `The property 'y' cannot be set for
elements placed in this layout` on the toast Rectangle. Both were
real, not compiler noise: the toast and the creator screen were
VerticalLayout children, and a layout child cannot set `y` (the
layout sets it) while a full-screen FocusScope inside the layout
feeds its size back into it. The fix: the root VerticalLayout now
closes after the rejoin screen, and the creator screen and the
toast are direct children of the plain root Rectangle — overlays,
as the toast's own comment always said — with `x: 0px; y: 0px;`
on the layout itself (the compiler's own advice for the width
loop). The build script's static checks were updated to match:
they slice by file offsets that moved with the dropdown (the
dropdown now sits inside `creator-focus`, after the sheet, while
the bar sits under `creator-root` after it), and two checks that
tripped on comment text now strip `//` lines before asserting.

**4. Mid-scroll clipping (cosmetic, cheap).** The sheet top fade
goes 40px -> 56px, so a straddling row fades out instead of
cutting mid-element. It softens the cut; it cannot eliminate
mid-element clipping entirely, which is inherent to scrolling.

Desktop visual check (Xvfb at 520x980 so the 480x900 window plus
its frame fits on screen, openbox, Dec 10, 2026, fresh launch;
scrot does not reliably overwrite an existing file here — `rm`
the target first, and always use absolute paths): start screen
clean, v0.3.14; creator opens on the full-screen map with the one
clean search pill (no inner square). A TOP-EDGE tap (260,68, ~3px
inside the pill) focuses the field — the log reads
`[focus] search has-focus=true query_len=0`, then
`[focus] search edited query_len=5 query="Miami"` — and the field
shows "Miami" (desktop-0.3.14-search-topedge.png). A CENTRE tap
(260,90), select-all, retype "Miami" also lands (desktop-0.3.14-
search-centre.png). Pressing Return runs the search, which fails
on desktop with the honest toast "Search failed. Pan the map and
drop a pin instead." — Nominatim is unreachable here for the same
TLS-MITM reason the tiles are, so NO suggestions dropdown could
be verified on desktop; Ramus must verify it. A map tap drops a
pin ("Pin dropped.", sheet summary "Pinned: 25.7979, -80.1294",
desktop-0.3.14-pin.png). The sheet expands and scrolls cleanly
(desktop-0.3.14-sheet.png, desktop-0.3.14-sheet2.png). SHARE works
end-to-end on desktop: the first attempt refused with the validator
naming the missing field ("Add your partner's name to share.") —
because the focus-scroll mis-tap bit once during the check itself
("Test Partner" landed in the photo-path field, desktop-0.3.14-
sheet3.png, the known trap: the app faithfully stores text in
whichever field holds focus); after re-entering the partner name
in the right field and clearing the photo path, SHARE succeeded
with "Quest saved and link copied. Send it to your partner." and
the footer swapping to "Quest saved - send the link to your
partner." (desktop-0.3.14-share2.png). Everything else that passed
in 0.3.13 is untouched: native Back, rejoin pin restore, rounded
dropdown, DONE/Undo/Delete, Leave room, map/seam/clock, teardrop
fix, fixed SHARE footer, pinch/double-tap zoom only, credit, Inter
font, drawn icons.

## v0.3.13 — search top-edge focus/IME handoff fallback, bar does NOT move (Dec 10, 2026)

Version 0.3.13, code 21. Same native Slint stack — no WebView, no
HTML, no CSS, no Dioxus, no Tauri. **Live launch is still to be
re-verified on Ramus** — this version was verified statically
(`cargo test` 65 passed, 0 failed, 1 ignored; `apksigner verify`;
`aapt2` badging 0.3.13 / code 21; `ANativeActivity_onCreate`
present in both ABIs; no html/css/js/WebView assets) and visually
on a desktop Xvfb run at 480x900 (see below), but no Ramus session
ran in this turn. **Pinch / double-tap zoom still needs the user's
real-phone test**: Ramus CLI cannot pinch or deliver a true
double-tap. Desktop cannot prove the Android IME handoff (the
0.3.9–0.3.12 top-edge lessons were Android-only), so the search
top edge still needs the Ramus round to prove live — the desktop
check below only proves the Slint-side delivery, which was never
the failing layer.

**1. Search top edge STILL dead a fifth time — and the symptom
changed shape, which names the layer.** Ramus 0.3.12 (session
a01e1d64): a tap on the pill's top edge (logical ~46, ~14px
inside the y32 pill) showed no keyboard at 1s; typing "Miami"
afterwards reported 5 bytes typed but the field still showed
the placeholder, and the keyboard (now visible) showed the
typed text stranded in its composing strip ("miMiami"). A
second type also never landed. Press BACK (keyboard hides),
tap the bar's CENTRE — the field focuses immediately, "Miami"
enters, 5 suggestions appear. So the keyboard DOES eventually
appear after a top-edge tap, but typed text never reaches the
field: a FOCUS / IME-HANDOFF failure, not a covered-geometry
failure. The field was unfocused (placeholder visible) with
the keyboard up — the IME session existed but Slint focus
pointed elsewhere. What receives such a tap, read from Slint
1.19.1 source: the only element that can legally swallow an
unhandled Pressed on the creator screen and take focus is the
`creator-focus` FocusScope itself — `FocusScope::input_event`
calls `set_focus_item` on ITSELF on any Pressed and returns
`EventAccepted` (items/input_items.rs). The map's pinch
handler / map-touch would have dropped a pin instead, and the
centre target ring was still in the screenshots, so no pin
was dropped. The TextInput's own Released handler — the one
Android IME path (`ensure_focus_and_ime`, items/text.rs,
which runs ONLY on the TextInput's own Released event on
Android) — never ran for the top strip, while centre taps
reach it directly. Geometry was ruled out five times over
(the tap is deep inside the pill, the TextInput spans the
full pill, the scrim ends where the pill starts, the bar
focuses at every y on desktop), so **the bar does NOT move
in 0.3.13** — no new TouchArea covers it, no hit area is
widened. Fix, a fallback instead of a sixth geometry move: a
TouchArea UNDER the search TextInput (declared BEFORE it in
the Field, so it is the lowest item in the Field's z-order
and is hit LAST — a centre tap still reaches the TextInput
directly and runs the Android Released -> IME path, exactly
as in 0.3.8-0.3.12). It only ever sees a tap the TextInput
did NOT take, and on `clicked` (release inside the pill) it
focuses the TextInput explicitly. It fires on release and
NEVER on press — the 0.3.9 covering area focused on press
and never held, and a press-time focus would steal the
TextInput's Released event again. A release-time focus is
the same timing as a successful centre tap's Released
handler, and TextInput FocusIn requests the IME (text.rs
`focus_event`), so typing lands in the field. It spans
exactly the pill — no wider, no higher — so it can never
swallow a map tap, and only the top search bar enables it
(`tap-focus-fallback: true`, gated by the Field property;
every other Field leaves it false). `map.rs` pins the
contract: `search_fallback_covers(y)` is exactly the pill
span, with a test that the top-edge tap (46) and the centre
tap (66) are both inside it and that y0..32 (scrim) and
y84+ (map) are not. If the top edge is STILL dead after
this, the press is being consumed above the Slint tree
entirely (Android touch delivery / tap injection), and the
next step is backend touch logging, not more UI work.

**2. Mid-scroll clipping (cosmetic, cheap).** The 0.3.12
28px sheet top fade still let the avatar/name row, preset
pills and details text cut mid-element at mid-scroll in the
0.3.12 Ramus test. The fade goes 28px -> 40px, so a
straddling row fades out instead of cutting. It softens the
cut; it cannot eliminate mid-element clipping entirely,
which is inherent to scrolling.

Desktop visual check (bare Xvfb, 480x900, Dec 10, 2026,
fresh launch; openbox's frame offset made the first clicks
miss, so the check ran without a WM — the window sits at
0,0 and `xdotool windowfocus` supplies the keyboard focus
a WM would normally set): start screen clean, v0.3.13;
creator opens on the full-screen map with the one clean
search pill; a top-edge click (240,40, 8px inside the pill)
focuses the field and "Miami" types in (desktop-0.3.13-
search-topedge.png shows "Miami" with the cursor after
it). The desktop check proves Slint-side delivery, which
was never the failing layer — the Android IME handoff
still needs Ramus. Caveat, recorded honestly: the Xvfb
capture path is flaky under this GL stack — `scrot`
sometimes returns a stale framebuffer (the same
byte-identical frame recurred across minutes), and one
"Miami" type only became visible in a later screenshot
("MiamiMiami"), so a single desktop screenshot is not
proof of state; the claim above rests on the screenshots
that DID show the live state (clean1, miami-slow, step2b)
and on three independent typed runs landing. The sheet
expands with NEW QUEST / Leave room / SHARE QUEST fixed
footer, a pin drops with "Pin dropped." and the sheet
reads "Pinned: 25.7907, -80.1300", and tapping CHOOSE
PHOTO shows its honest "gallery picker arrives in the
next update" toast. SHARE with empty names was NOT
visually confirmed on desktop: three taps on SHARE QUEST
produced no visible change in the (possibly stale)
captures, and the validator error line lives in the
footer itself, not a toast — but the SHARE code is
untouched since 0.3.12, where Ramus proved it end to end
(first tap, DROP-PJFX-56Y2-7JPC), so this is a desktop
capture limit, not a suspected regression. Tiles never
load in the sandbox (egress proxy MITMs TLS) and
Nominatim suggestions do not return there either, so the
rounded dropdown and tile sharpness still need Ramus;
the map correctly shows the pink grid plus the designed
"Map tiles could not load - Tap to retry" failure state.
Kept from 0.3.12: native BACK fallback, rejoin pin
restore, rounded dropdown, share/rejoin, map/seam/clock,
tap pin + drag, focus-scroll, square pill, teardrop fix,
fixed SHARE footer, pinch/double-tap zoom only, credit,
Inter font, drawn icons.

## v0.3.12 — native BACK intercept, scrim/pill zero overlap, rounded dropdown, rejoin pin restore (Dec 10, 2026)

Version 0.3.12, code 20. Same native Slint stack — no WebView, no
HTML, no CSS, no Dioxus, no Tauri. **Live launch is still to be
re-verified on Ramus** — this version was verified statically
(`cargo test` 64 passed, 0 failed, 1 ignored; `apksigner verify`;
`aapt2` badging 0.3.12 / code 20; `ANativeActivity_onCreate`
present in both ABIs; no html/css/js/WebView assets) and visually
on a desktop Xvfb run at 480x900 (see below), but no Ramus session
ran in this turn. **Pinch / double-tap zoom still needs the user's
real-phone test**: Ramus CLI cannot pinch or deliver a true
double-tap. Desktop cannot prove Android BACK / IME hit-test
(the 0.3.9–0.3.11 top-edge lessons were Android-only), so the
search top edge and the BACK behaviour still need the Ramus round
to prove live.

**1. Android BACK exits the app (blocking, reproduced twice).**
Ramus 0.3.11 (session 0af71aab): one BACK press put the Android
home launcher in the foreground with the sheet confirmed
expanded (NEW QUEST form, Leave room, names) — same on a clean
relaunch + re-expand. Root cause, found by reading Slint 1.19.1
core source: Slint dispatches Key.Back ONLY to the focused
item's ancestors (`capture_key_event` walks from the focused
item up through its parents), so with nothing focused the event
is Ignored — and the 0.3.11 Ramus screenshot shows the form
EMPTY with the keyboard down, i.e. no field was ever tapped, so
nothing had focus and the FocusScope handler could never fire.
The vendored backend's `callback_on_back_invoked` (Java
OnBackInvokedDispatcher, API 34+) then finished the activity.
Fix, native: a Back fallback hook in the vendored backend
(`lib.rs`: `BACK_FALLBACK` + `set_back_fallback`, documented as
change 2 in `QUEST-DROP-PATCH.md`), consulted from BOTH Back
paths — `callback_on_back_invoked` and the input-queue KeyEvent
path (pre-34 / hardware keys, with a `back_release_consumed`
flag so one press does not step twice) — before finishing the
activity. The app registers it in `bridge.rs` (`run_ui`,
Android-only); it invokes the single Slint `handle-back`
callback, which owns the one BACK decision: expanded sheet
collapses first, collapsed creator returns to start, rejoin
returns to start, start screen returns false so the activity
finishes normally. The FocusScope `capture-key-pressed` handler
stays as the focused path and delegates to the same
`handle-back` (it also does the field blur, which only the
focused path can need — `creator-focus` cannot be referenced
from the root in Slint, and the fallback only runs when nothing
has focus, so there is no keyboard to dismiss there). No
double-handling: the fallback runs only when Slint reports Back
unhandled.

**2. Search top edge STILL dead a fourth time.** Ramus 0.3.11:
a tap at y~0.05 (logical ~46, ~18px inside the y28 pill) did
nothing while the centre tap (~66) worked; the following type
raised the keyboard but the text never entered. Measured from
the Ramus screenshots (720x1616, scale ~1.75): the pill spans
logical y28..80, the TextInput spans the full pill height, the
scrim is two plain Rectangles with no TouchArea declared BEFORE
the bar (below it in z-order), and Slint hit-tests front-to-back
— so per Slint semantics the scrim cannot eat the tap, and
geometry was ruled out (bar moved up 12px in 0.3.11 changed
nothing, desktop focuses at every y). But the dead zone
coincides EXACTLY with the scrim fade rect (y32..56): the dead
tap (~46) is inside it, the working tap (~66) is below it, and
four geometry-only fixes changed nothing. Fix, structural
instead of argued: the 24px fade is DELETED and the bar moved
to y32, exactly where the solid 90% black band ends — scrim
ends where the pill starts, zero overlap, nothing sits over the
pill at all. A tap at logical ~46 now lands ~14px inside the
pill, still deep inside at any plausible scale (the 0.3.11
lesson: 4px inside is a boundary graze; 12px+ is safe). If the
top edge is STILL dead after this, the cause is definitively in
Android touch delivery / tap injection, and the next step is
backend instrumentation, not more UI geometry. `map.rs` pins
the contract: `STATUS_BAR_SCRIM_HEIGHT = 32.0`,
`TOP_SEARCH_BAR_Y = 32.0`, `scrim_and_search_bar_do_not_overlap()`.

**3. Suggestions dropdown corners — square box under a rounded
pill.** Measured on the 0.3.8/0.3.11 Ramus screenshots: the
dropdown's corners were rounded ~12px while the pill is rounded
26px, so next to the pill the panel read as a square box under a
rounded pill — the "weird square boundary inside a rounded
boundary" the user flagged. (The pill itself is one clean pill
since 0.3.10; the square-in-pill fix held.) Fix: the dropdown
is now 26px radius to match the pill, with `clip: true` so the
inner rows cannot poke square corners out of the rounded panel,
and the rows' own radius goes 8px -> 16px so they follow the
panel curve. The bar ends at y84 now, so the dropdown sits at
y92 (8px gap kept). The whole search + suggestions unit reads
as one rounded piece.

**4. Rejoin pin restore — verified, and a stale-pin hole
closed.** The 0.3.11 Ramus test saw LOCATION "Search at the top
or tap the map to drop a pin." and the default Miami Beach
centre after a rejoin — but the tester had deleted the only
quest before leaving, so that room legitimately had no pin to
restore. The restore path itself existed (first pinned mission
-> pin + centre + label). The hole: when a room had NO pinned
quest, the old code left pin/centre/label untouched, so a stale
pin from a previous room would have survived the rejoin. Fix:
`restore_room_pin_state` in `bridge.rs` (pure, unit-tested),
used by BOTH rejoin paths (code and link): restores the first
pinned quest's pin + centre + label, and EXPLICITLY clears the
pin, recentres on default, and clears the label when the room
has no pinned quest. Tests: live-quest restore, later-quest
restore when the first has no pin, stale-pin clear, pinned
quest with no label restores the pin but clears the label.

**5. Cosmetics.** A preset tap now blurs the field first
(`creator-focus.focus()` + `last-focus-field` reset, like a map
tap), so the keyboard dismisses instead of staying up after the
tap — presets stay on `clicked`, only the blur is added. The
sheet top fade goes 20px -> 28px, so a row straddling the
ScrollView's top edge at mid-scroll fades instead of cutting
mid-glyph (the 0.3.11 Ramus test still caught the clip at
20px). The keyboard not dismissing on IME_HIDE is unchanged —
not actionable cheaply from Slint.

Desktop visual check (Xvfb + openbox, 480x900, Dec 10, 2026,
fresh launch): start screen clean, v0.3.12; creator opens on
the full-screen map with the one clean search pill (typed
"Miami" in, top-edge click worked on desktop); map tap drops a
pin (toast "Pin dropped.", LOCATION "Pinned: 25.7970,
-80.1301"); sheet expands with NEW QUEST / Leave room / SHARE
QUEST fixed footer, and SHARE with empty names correctly
refuses with "Add your name to share."; a preset tap selects
Dinner ("Pick up dinner", details filled, toast "Quest idea:
Pick up dinner"). Tiles never load in the sandbox (egress proxy
MITMs TLS) and Nominatim suggestions do not return there either,
so the rounded dropdown and tile sharpness still need Ramus.
Sheet fields did not take synthetic xdotool typing on desktop
(known winit/Xvfb flakiness — the top bar did take typing, and
Ramus 0.3.11 proved sheet fields work on device), so the
desktop SHARE flow stops at the validator. Kept from 0.3.11:
Done/Leave room pressed firing, share/rejoin, map/seam/clock,
tap pin + drag, focus-scroll, square pill, teardrop fix, fixed
SHARE footer, pinch/double-tap zoom only, credit, Inter font,
drawn icons.

## v0.3.11 — Done / Leave room fire on press, search bar up, BACK returns home (Dec 10, 2026)

Version 0.3.11, code 19. Same native Slint stack — no WebView, no
HTML, no CSS, no Dioxus, no Tauri. **Live launch is still to be
re-verified on Ramus** — this version was verified statically
(`cargo test` 60+ passed, 0 failed, 1 ignored; `apksigner verify`;
`aapt2` badging 0.3.11 / code 19; `ANativeActivity_onCreate`
present; no html/css/js/WebView assets) and visually on a desktop
Xvfb run at 480x900 (see below), but no Ramus session ran in this
turn. **Pinch / double-tap zoom still needs the user's
real-phone test**: Ramus CLI cannot pinch or deliver a true
double-tap. Desktop cannot prove Android IME/release behaviour
(the 0.3.9/0.3.10 top-edge lessons were Android-only), so the
search top edge and the press-fired buttons still need the
Ramus round to prove live.

**1. Done / Leave room did NOTHING in 0.3.10 (blocking
regression).** Ramus 0.3.10 (session 4c25fc5e): Done did nothing
on 4 taps, Leave room nothing on 2 dead-centre taps, while
presets (also `clicked`) worked and SHARE (fixed footer) worked.
Both dead buttons bound `clicked` (press + release inside the
area) inside the sheet ScrollView, so the release was landing
outside the button after the 0.3.10 sheet changes (sheet starts
y72, focus-scroll rework) moved things between press and
release — the SAME failure mode the 0.3.7 OPEN ROOM fix solved.
Fix: Done/Undo, Copy link, Delete (ActionButton) and Leave room
(QButton) now fire on pointer DOWN via `pressed`, exactly like
OPEN ROOM. The Rust handlers were never broken (toggle-done /
leave-room / delete / copy-link all read live state and are
unit-tested) — the taps never reached them. Preset / type /
reward pills deliberately stay on `clicked`: they worked, and
press-firing them would select a preset on any scroll-drag
starting on a pill. Trade-off, noted: a scroll-drag that starts
exactly on Done/Delete fires it at once — all four actions are
undoable or harmless (Done has Undo, Delete can be re-shared,
Copy link only shows the link).

**2. Search top edge STILL dead a third time.** Ramus 0.3.10:
a tap at y~0.05 (logical ~44, ~4px inside the bar's y40 top
edge) did nothing while the centre tap worked. Measured from
the Ramus screenshot, the pill spans physical y~65-165 on
720x1616 (scale ~1.8), so the tap was a boundary graze: 4px
inside is inside only if the scale is exactly as measured, and
any rounding puts it on the boundary instead. The 0.3.10 catch
strip above the bar could not have caused it (it ends at y40,
the tap was below it). Fix: the catch strip is DELETED outright
— its programmatic `ti.focus()` never opens the Android IME
(Slint 1.19: `ensure_focus_and_ime` runs only on the TextInput's
own Released on Android), so any tap it caught was dead by
construction — and the bar moved UP 12px (y 40 -> 28, same
52px height, suggestions follow to y88), so that same tap now
lands ~16px inside the TextInput, deep inside at any plausible
scale. Nothing covers the bar now, above or on it. The
`Field.focus-field()` helper is gone with the strip.

**3. Android BACK exits the app.** Ramus 0.3.10: BACK left the
app entirely (relaunch returned to start). The vendored backend
forwards Back as a Key.Back KeyPressed + KeyReleased pair and
finishes the activity when Slint reports it unhandled. Fix:
`capture-key-pressed` on the creator FocusScope (runs BEFORE
the focused child, so it catches BACK whether a field has focus
or not) — expanded sheet: collapse it first (and blur the
field, like a handle tap); collapsed: back to the start screen.
Other keys are rejected so typing still reaches the fields.
Not verified on desktop (no Back key there) — Ramus must prove
it live.

**4. Cosmetics.** The QD-rejection toast at y104 overlapped the
start-screen tagline under the 120px header, so the toast now
sits at y140 off the creator screen (y104 on the creator, below
the search bar). A TYPE pill row half-clipped under the NEW
QUEST header at a mid-scroll position: a 20px fade from the
sheet background to transparent at the ScrollView viewport top
makes a straddling row read as fading out (the usual Apple Maps
pattern) instead of a hard cut — a plain Rectangle with no
TouchArea, so it cannot eat taps. The rejoin banner now reads
"Test Sender & Test Partner" with spaces around the `&`.

Desktop visual check (Xvfb + openbox, 480x900, Dec 10, 2026,
fresh launch): start screen clean, v0.3.11; creator opens on
the full-screen map with the top search bar at y28; Done tapped
on a sent quest toggles it to DONE (desktop proof of the
pressed wiring); Leave room returns to the start screen;
SHARE QUEST fixed footer visible. Tiles never load in the
sandbox (egress proxy MITMs TLS), so tile sharpness, the seam,
and zoom smoothness on a real device still need Ramus. Kept
from 0.3.10: square search pill, focus-scroll on focus gain,
clock scrim, top search + suggestions, no zoom buttons,
square-tile map, seam fix, share end-to-end, rejoin first-tap,
DONE/Undo/Delete, fixed SHARE footer, animated zoom, teardrop
fix, credit, Inter font, drawn icons.

## v0.3.10 — one clean search pill, dead top edge really fixed, no more typing mis-taps (Dec 10, 2026)

Version 0.3.10, code 18. Same native Slint stack — no WebView, no
HTML, no CSS, no Dioxus, no Tauri. **Live launch is still to be
re-verified on Ramus** — this version was verified statically
(`cargo test` 60 passed, 0 failed, 1 ignored; `apksigner verify`;
`aapt2` badging 0.3.10 / code 18; `ANativeActivity_onCreate`
present; no html/css/js/WebView assets) and visually on a desktop
Xvfb run at 480x900 (see below), but no Ramus session ran in this
turn. **Pinch / double-tap zoom still needs the user's
real-phone test**: Ramus CLI cannot pinch or deliver a true
double-tap.

**1. Search top edge — the 0.3.9 fix did NOT land, and now we
know why (root cause, not a guess).** Ramus 0.3.9 (session
20466cc6) found taps at y~0.05-0.055 still dead while the centre
tap worked. Measured from the Ramus screenshots, the geometry
was right: the bar spans physical y71..158 on the 720x1616
device (logical y40..92 at the ~1.69 scale) and the failed taps
at physical y81..89 are logical y46..53, squarely inside the
0.3.9 hit area (y24..56) and inside the bar. The mechanism was
wrong, proven from Slint 1.19's own source: on Android a
TextInput opens the keyboard only in `ensure_focus_and_ime`,
which runs ONLY on the TextInput's own `Released` event (on
Pressed it is cfg'd out on Android/iOS). The covering TouchArea
grabbed the gesture on Pressed, so the finger's Released event
went to the TouchArea, never to the TextInput — the one Android
IME path never ran — and the programmatic `ti.focus()` never
held focus (the placeholder stayed visible, typing went
nowhere, twice). The desktop check could not catch it: on
desktop a TextInput focuses on Pressed and keys go straight to
the focused item with no IME in the loop. The fix is the
opposite of 0.3.9: NOTHING covers the bar any more. The bar IS
the Field — the TextInput spans the whole bar rect, so every
tap on it reaches the TextInput directly and runs the Android
Released → IME path. The only TouchArea near the bar is a catch
strip STRICTLY ABOVE it (y16..40, ending exactly at the bar's
top edge, pinned by `top_search_catch_strip_*` in src/map.rs),
for taps that land just above the bar. The 0.3.9
`search-top-hit` TouchArea is deleted.

**2. Square box inside the rounded pill (user report, Dec 10,
2026: "a weird square boundary inside a rounded boundary
wtf").** The bar was two nested boxes: an outer Rectangle
(26px radius, Theme.surface, 1px border) with an inner Field
inside it (its own Theme.field background, its own 1px border,
12px radius) — visible in the Ramus screenshots as a second,
squarer box inside the pill. Now the Field IS the bar: one
background, one border, 26px radius (new `Field.corner-radius`
property, default 12px for the form fields), and the TextInput
inside it is transparent with no border and no background of
its own, clipped to the pill by the Field's `clip: true` — so
nothing square can poke out at the corners, focused or not
(Slint draws no focus ring; the border stays the same 1px
border in every state). One clean pill.

**3. Focus-scroll mis-tap is back in the typing flow — fixed
at the trigger.** Ramus 0.3.9: tapping YOUR NAME then typing
scrolled the sheet, PARTNER'S NAME moved up, and the next tap
at its old coordinates landed in YOUR NAME ("Test Senders Test
Partner"). Root cause: `cursor-position-changed` fires on
every keystroke and NOT on focus gain when the field is empty
(tapping an empty field puts the cursor at 0, where it already
was, so no event fires) — so the FIRST keystroke moved the
cursor, fired the scroll, and the sheet jumped WHILE TYPING.
The `last-focus-field` guard only prevented a *second* scroll
for the same field. Fix: focus-scroll now fires on `changed
has-focus` only (Field's TextInput and QUEST DETAILS alike) —
exactly once, at the tap that focuses the field, before any
typing — and keystrokes can never move the sheet again.

**4. Half-clipped lines under the sheet header.** The fixed
"NEW QUEST" header ends at y 60 and the ScrollView started at
y 64, so the scroll content's top line sat half-clipped under
the header at the focus-scroll positions. The ScrollView now
starts at y 72 (12px gap), and the five focus-scroll
content-y values are the old y64 values + 8px
(-132/-272/-412/-552/-692), so the same line boundary lands
at the viewport top.

**Desktop visual check (Xvfb + openbox, 480x900, Dec 10, 2026,
fresh launch on :99):** start screen clean, v0.3.10
(`desktop-0.3.10-start.png`); search bar close-up shows ONE
clean rounded pill, empty and with text — a horizontal pixel
scan at the bar's top edge (y 46) shows a single surface band
x27..453, no inner border band (`desktop-0.3.10-search-closeup-empty.png`,
`desktop-0.3.10-search-closeup-miami.png`); taps at y 30
(catch strip), y 45 (top edge) and y 66 (centre) ALL focus the
search field (placeholder hides), a tap at y 100 (map below the
bar) does NOT focus it; typing "Miami" into the search field
after a centre tap enters text with the caret visible
(`desktop-0.3.10-search-closeup-miami.png`) — but only after
`xdotool windowfocus`: the first attempt showed only focus
(placeholder hiding), not text entry, because without
windowfocus the X focus sits on the root window and synthetic
keys go nowhere, which is also why the 0.3.9 desktop "typing
works" claim was only placeholder hiding, not text entry;
search typing after a TOP-EDGE focus specifically still needs
the Ramus round to prove on Android; expanded sheet shows LOCATION fully
visible with the -132 resting position, YOUR NAME "Test Sender"
with avatar "T", and PARTNER'S NAME "Test Partner" typed at
its current position after sender typing — the mis-tap is
gone (`desktop-0.3.10-final-sender-typed.png`,
`desktop-0.3.10-final-partner-typed.png`); the avatar row did
not move while typing in either field (avatar top 331 after
the sender tap, still 331 after typing "Test Sender"; 234
after the partner tap, still 234 after typing "Test
Partner"). In the sandbox the "Loading map..." overlay shows
while tiles fail (egress proxy MITMs TLS), which is the retry
loop, not a rendering bug. Kept from 0.3.9: clock scrim, top
search + suggestions, no zoom buttons, square-tile map, seam
fix, share end-to-end, rejoin first-tap, DONE/Undo/Delete,
fixed SHARE footer, animated zoom, teardrop fix, credit, Inter
font, drawn icons.

## v0.3.9 — clock readable over light tiles, search bar top edge focuses (Dec 10, 2026)

Version 0.3.9, code 17. Same native Slint stack — no WebView, no
HTML, no CSS, no Dioxus, no Tauri. **Live launch is still to be
re-verified on Ramus** — this version was verified statically
(`cargo test` 60 passed, 0 failed, 1 ignored; `apksigner verify`;
`aapt2` badging 0.3.9 / code 17; `ANativeActivity_onCreate`
present; no html/css/js/WebView assets) and visually on a desktop
Xvfb run at 480x900 (see below), but no Ramus session ran in this
turn. **Pinch / double-tap zoom still needs the user's
real-phone test**: Ramus CLI cannot pinch or deliver a true
double-tap. The two fixes below are the two minor issues from
the 0.3.8 Ramus test (session `db52933e`, Dec 10, 2026), which
otherwise PASSED (top search end-to-end, no zoom buttons, map
tiled no seam, share first tap `DROP-362R-DYFT-XYE8`, rejoin
first tap, DONE/Undo, teardrop none, zero FATAL).

**1. Status-bar clock — the scrim never rendered at all
(root cause, not just weak opacity).** The 0.3.8 scrim was a
56px gradient written Android-style `#AARRGGBB`, but Slint hex
colours are `#RRGGBBAA` (alpha LAST), so it parsed as fully
TRANSPARENT dark red — the scrim was invisible in every version,
which is why the white clock was unreadable over light map tiles.
The fix is a solid 90% black band (`#000000E6`, alpha last) over
the status bar's own 32px, fading out over the next 24px (same
56px footprint, no taller): ~8:1 contrast for the clock, and the
fade means no hard bar edge. Still NOT a bar: no border, no
radius, no text, no buttons, and no TouchArea, so map taps at
the top still reach the map. The build script now asserts no
Android-style `#AARRGGBB` hex remains anywhere in the UI, so
this byte-order gotcha cannot come back.

**2. Search bar top edge dead — hit area widened.** The 0.3.8
Ramus test found a first tap at y~0.055 (the bar's top edge)
did not focus the field while a centre tap did. On desktop
every y in the bar focuses (verified: y 43..88 all focus), so
this is an Android hit-test edge — most likely the tap lands a
few px above the bar's visual top. The fix is an explicit
`search-top-hit` TouchArea covering the bar's top strip PLUS
16px above it (y 24..56), which focuses the field on pointer
DOWN via a new `Field.focus-field()` function. Below y 56 the
TextInput itself takes taps, so tap-to-place-the-caret still
works, and the hit area ends well above the suggestions
dropdown (y 100) and the map below the bar, so it never
swallows a suggestion tap or a map tap. The geometry is pinned
twice: a Rust helper + unit test
(`top_search_hit_area_covers_bar_top_edge_and_strip_above`,
60 passed total) and a build-script check on the Slint side.

**Desktop visual check (Xvfb + openbox, 480x900, Dec 10, 2026):**
start screen clean, v0.3.9 (`desktop-0.3.9-start.png`); creator
opens with the scrim visibly rendering — top band brightness 9
vs 104 for the map below it, fade zone 38, measured from
creator-open at 2s, 10s and 30s (`desktop-0.3.9-creator.png`);
taps at y 30 (above the bar, in the overshoot), y 45 (top edge)
and y 66 (centre) ALL focus the search field (placeholder
hides), typing "Miami" after a top-edge focus enters text, and
a tap at y 100 (map below the bar) does NOT focus it — a pin
drops instead (`desktop-0.3.9-search.png`); expanded sheet shows
the form with the SHARE QUEST fixed footer
(`desktop-0.3.9-sheet.png`). One desktop-run note, worth
recording so the next run does not re-learn it: a second
`run039.sh` run without killing the first app/Xvfb reuses the
stale display and the stale app window, so its screenshots show
the OLD binary — always `pkill -x gta-missions/openbox/Xvfb`
before relaunching. Also: in the sandbox the "Loading map..."
overlay flickers as the tile retry loop runs (map brightness
alternates 48/104 between shots), which is the retry loop, not
a rendering bug. Kept from 0.3.8: top search bar + suggestions,
no zoom buttons, square-tile map, seam fix, share end-to-end,
rejoin first-tap, DONE/Undo/Delete, fixed SHARE footer, animated
zoom, teardrop fix, credit, Inter font, drawn icons.

## v0.3.8 — top bar removed, Apple Maps-style top search bar (Dec 10, 2026)

Version 0.3.8, code 16. Same native Slint stack — no WebView, no
HTML, no CSS, no Dioxus, no Tauri. **Live launch is still to be
re-verified on Ramus** — this version was verified statically
(`cargo test` 59 passed, 0 failed, 1 ignored; `apksigner verify`;
`aapt2` badging 0.3.8 / code 16; `ANativeActivity_onCreate`
present; no html/css/js/WebView assets) and visually on a desktop
Xvfb run at 480x900 (see below), but no Ramus session ran in this
turn. **Pinch / double-tap zoom still needs the user's
real-phone test**: Ramus CLI cannot pinch or deliver a true
double-tap, and the top bar's + / - buttons — the only other zoom
path — are gone now, so pinch + double-tap are the ONLY zoom
paths. The suggestions dropdown likewise needs a live device:
in the sandbox the Nominatim fetch fails (egress proxy MITMs TLS,
same as tiles), so typing in the top bar shows no suggestions
there — Ramus must confirm them.

**1. The top bar is gone entirely (user, Dec 9, 2026 23:46 MST:
"remove the top thingy entirely, it's useless").** No + / -
buttons, no "Zoom N" label, no "Drag to move, pinch to zoom"
hint, no opaque dark navy bar (was 84px at y 56px). The map goes
edge-to-edge to the top of the screen. Removed with it: the
`map-zoom-label` property + Rust setter, the `SmallButton`
component (it existed only for + / -), and the `double-clicked`
Slint handler. The toast moves from y 168px (below the old bar)
to y 104px — below the new top search bar. The sheet footer
text drops "or use + / -".

**2. Apple Maps-style search bar at the top (user, Dec 9, 2026
23:48 MST: "make a search on the top actually so people can just
look up a place with suggestions just like apple maps").** A
single clean search field floats over the map at y 40px (below
the status bar), placeholder "Search for a place...", 52px tall
with a 26px radius. It reuses the existing Nominatim backend —
same `location-query` property, same `location-typed` /
`search-places` / `pick-suggestion` callbacks — so there is no
new provider and no second search to disagree with the first.
Typing shows the suggestions dropdown under the bar (y 100px,
above the keyboard); tapping one pins that place, recentres the
map on it (`apply_place_to_state` sets centre + pin), shows the
"Pinned: ..." label, and dismisses the keyboard + suggestions
(`creator-focus.focus()` on the suggestion tap). Enter / Done
runs `search-places` (first result), like the old SEARCH button.
Tapping the map hides the suggestions. The in-sheet LOCATION
search field + SEARCH button + sheet suggestions are REMOVED —
the sheet keeps only the LOCATION status line ("Pinned: ..." or
"Search at the top or tap the map to drop a pin."). No magnifier
icon: a drawn one needs a rotated handle and Slint 1.19 has no
`rotation-angle` on Rectangle (compile error, reverted), and a
text glyph would risk tofu — the placeholder says what it is.

**3. Double-tap zoom, fixed properly.** The old Slint
`double-clicked => zoom-map(1)` fired the zoom AND dropped a
pin on the second tap's release, so a double-tap zoomed and
re-dropped the pin. Now the handler is gone and Rust decides in
`drop-pin-at`: `is_double_tap` — second tap within 400ms and
within 0.03 of the same map fraction — zooms in one step via
`animate_zoom_to` instead of dropping a second pin (the first
tap's pin is already exactly where the finger was). The guard
(`last_pin_drop` on `SharedState`) clears after a double-tap,
so the next tap is a fresh single tap. Covered by the new unit
tests `double_tap_second_tap_zooms_instead_of_dropping_a_second_pin`
and `top_search_suggestion_pins_and_recentres_the_map`
(59 passed total, was 57). Pinch still maps to whole zoom steps
via `map::pinch_target_zoom` and animates exactly like a
double-tap zoom (~250ms scale + crossfade, prefetch zoom±1).

**4. Status-bar clock.** The opaque bar used to give the white
clock a dark background. In its place is a 56px gradient scrim
ONLY behind the status bar (`@linear-gradient(180deg,
#73000000, #00000000)`) — no border, no radius, no text, no
buttons, and no TouchArea, so map taps at the top of the screen
still reach the map. It is a scrim, not a bar.

Also fixed in passing: the in-app version label
(`app-version` in `ui/app.slint`) still said 0.3.7 — now 0.3.8,
and the build script asserts it matches `VERSION_NAME` so it
cannot drift again. The `USER_AGENT` is now
`QuestDrop/0.3.8 (RaggedyBlueBox)`.

**Desktop visual check (Xvfb + openbox, 480x900, Dec 10, 2026):**
start screen clean, v0.3.8 (`desktop-0.3.8-start.png`); creator
opens on the full-screen map with the top search bar floating
over it — no bar, no zoom buttons, no hint
(`desktop-0.3.8-creator.png`); clicking the search bar focuses
it and "Miami" types in with the placeholder hidden
(`desktop-0.3.8-search.png`) — no suggestions appear in the
sandbox (Nominatim fails on the MITM'd TLS, as tiles do; Ramus
must confirm the dropdown live); the expanded sheet shows the
LOCATION status line only, no search field, and the footer text
"Drag to move, pinch or double-tap to zoom."
(`desktop-0.3.8-sheet.png`); SHARE QUEST fixed footer still
visible. Two desktop-input notes: clicks only land when sent
window-relative (`xdotool mousemove --window <id>`) — root
coordinates miss by the ~24px title-bar offset, which is how
two early clicks missed NEW QUEST and the search bar (one
mis-aimed tap dropped a pin at the top of the map instead, and
is visible as a stray pin in the search screenshots — a tester
artefact, not an app bug); and the "Loading map..." overlay
stays up in the sandbox because tiles never load there, as in
every version. Kept from 0.3.7: square-tile map, seam fix,
share end-to-end, rejoin first-tap, DONE/Undo/Delete, search
backend, preset no-jump, tap pin + drag, teardrop fix, fixed
SHARE footer, animated zoom, credit, Inter font, drawn icons.

## v0.3.7 — tiles actually render (1px map-tile-px regression), OPEN ROOM fires first tap, post-share hint (Dec 10, 2026)

Version 0.3.7, code 15. Same native Slint stack — no WebView, no
HTML, no CSS, no Dioxus, no Tauri. **Live launch is still to be
re-verified on Ramus** — this version was verified statically
(`cargo test` 57 passed, 0 failed, 1 ignored; `apksigner verify`;
`aapt2` badging 0.3.7 / code 15; `ANativeActivity_onCreate`
present; no html/css/js/WebView assets) and visually on a desktop
Xvfb run at 480x900 (see below), but no Ramus session ran in this
turn. **Pinch / double-tap zoom still needs the user's
real-phone test**: Ramus CLI cannot pinch or deliver a true
double-tap, so those two gestures are implemented and unit-tested
but not proven on a device.

**1. BLOCKING — the map showed zero tiles in 0.3.6 (regression).**
The 0.3.6 Ramus test (session `5cea2c19`, Dec 9, 2026) saw a solid
pink blank map at every zoom for the whole session — no loading
overlay, no failure state — while 0.3.5 was fully tiled at 0s.
Root cause, found by reading `refresh_tiles` against the
screenshots: the Slint tile `Image`s bind width/height to the
`map-tile-px` property, but Rust wrote that property EXACTLY ONCE
— in `run_ui`, before `ui.run()`, from `ui.window().size()`. On
Android the window/surface does not exist yet when
`android_main` runs, so that size is 0x0 and `map-tile-px` was
set to `(0/3).max(1.0)` = **1px** — and `refresh_tiles` never
rewrote it, even though it recomputed the correct `tile_px` from
the live window size on every refresh and used it for the tiles'
x/y positions. Every tile rendered as a 1x1px image at the right
grid position: invisible, leaving only `Theme.map-bg` solid pink.
The fetches SUCCEEDED (network was fine — reverse-geocode
worked), so loading cleared and no failure state ever showed,
which is exactly the Ramus timeline (solid pink at 0s/7s/17s,
byte-identical, no overlay, no failure, zoom labels changing).
On desktop the bug was invisible: `QUESTDROP_DESKTOP_SIZE` sets
the window to 480x900 BEFORE `run_ui` reads it, so the one-time
write was the correct 160px. Fix: `refresh_tiles` now writes
`map-tile-px` from the LIVE window size on EVERY refresh (the
property must always equal the `tile_px` used for the model x/y),
and new `tile_px_for_window()` falls back to the 480px-phone
default (160px, the Slint property default) when the window is
not yet sized, instead of 1px. New tests pin both halves
(`tile_px_for_window_falls_back_when_window_not_yet_sized`,
`tile_model_geometry_uses_the_same_tile_px_as_the_property`),
and the build script asserts `set_map_tile_px(tile_px)` lives
inside `refresh_tiles`. A `[tile] refresh zoom=… tile_px=…`
log line is emitted per refresh so a future blank map can be
told apart from a fetch failure at a glance. The loading
overlay / failure-state render path was already wired — in
0.3.6 neither showed because the fetches "succeeded" into 1px
tiles, not because the path was dead — and it stays asserted by
the build script. The seam fix and zoom smoothness are still
UNVERIFIED visually until tiles render on a device again.

**2. OPEN ROOM needed 3 taps in 0.3.6.** First tap moves focus
off the code field, the keyboard hides, the window grows, the
ScrollView re-layouts, and the button has moved by the time the
finger lifts — so `clicked` (press + release inside the area)
never fires. Fix: `QButton` gains a `pressed` callback fired on
pointer DOWN (`PointerEventKind.down`), and OPEN ROOM / OPEN LINK
bind ONLY `pressed`, never `clicked`, so one tap opens exactly
once. The code/link fields also open on Enter / Done
(`Field.accepted` wired to `TextInput.accepted`), a path that
never depends on a button tap landing after the keyboard hides.

**3. Post-share footer hint.** The static hint ("Sharing needs a
name, a partner, a quest, and a pin on the map.") stayed visible
after a successful share and read like a persistent warning. Now
a successful share swaps it for "Quest saved - send the link to
your partner." (`share-just-succeeded`), and any edit, preset,
pin, leave-room, or new-quest resets it back to the hint.

Kept from 0.3.6 (all passed Ramus): share end-to-end, rejoin
with DONE state, QD- rejection, DONE/Undo/Delete, search,
preset no-jump, tap pin + drag pan, teardrop fix, fixed SHARE
footer, animated zoom, square-tile geometry, named
missing-field errors, focus-scroll fix.

## v0.3.6 — share reads live state, square-tile pipeline kills the seam, animated zoom, fixed SHARE footer (Dec 10, 2026)

Version 0.3.6, code 14. Same native Slint stack — no WebView, no
HTML, no CSS, no Dioxus, no Tauri. **Live launch is still to be
re-verified on Ramus** — this version was verified statically
(`cargo test` 55 passed, 0 failed, 1 ignored; `apksigner verify`;
`aapt2` badging 0.3.6 / code 14; `ANativeActivity_onCreate`
present; no html/css/js/WebView assets) and visually on a desktop
Xvfb run at 480x900 (see below), but no Ramus session ran in this
turn. **Pinch / double-tap zoom still needs the user's
real-phone test**: Ramus CLI cannot pinch or deliver a true
double-tap, so those two gestures are implemented and unit-tested
but not proven on a device.

**1. Share "regression" — the validator was never stale.**
The 0.3.5 Ramus test (session `00c86c8d`, Dec 9, 2026) filled
both names, tapped Flowers, dropped a pin, and got "Please fill
out this field." on SHARE. What actually happened: a
focus-scroll mis-tap put the partner's text into the sender
field, so PARTNER'S NAME was empty at tap time (visible in
`test-0.3.5-names-check.jpg`) and validation correctly refused —
but the generic error never said WHICH field was missing, and it
stayed on screen after the field was filled, so the next tap
looked like it had failed too. Fix: new `build_shared_room()`
reads the live UI values plus `state.pin` at tap time, and
`missing_fields()` / `missing_field_message()` name the missing
field ("Add your partner's name to share.", "Drop a pin on the
map to share.", …). The error clears on any field edit, preset
tap, pin drop, search/suggestion pin, or leave-room, and the
missing field gets a pink border. New tests include the exact
0.3.5 repro (names + Flowers preset + tap pin at zoom 18 ->
share must succeed) and the actual 0.3.5 state (sender
"Test SendergTest Partner", partner "" -> Err(["partner"])).

**2. Seam — the RENDER, not the grade.** The 0.3.5 seam
(contrast 1.25x / saturation 1.22x did not remove it) came from
`ui/app.slint` drawing the 9 tiles as `Image { width:
parent.width/3; height: parent.height/3; image-fit: cover; }`
into non-square 160x300px cells. `cover` scaled each 256x256
tile to cover the cell and cropped it horizontally, so each
column showed only the centre slice of its tile at ~2.5x
upscale, geographically discontinuous between columns, with
the seam at the column boundary. Grading is deterministic per
pixel and could never explain it. Fix: tiles now live in two
models (`map-tiles-a` current view, `map-tiles-b` next zoom)
rendered by repeaters, each drawn SQUARE at `map-tile-px`
(window width / 3) with `image-fit: fill` — no cropping, no
upscale. `tile_grid_sized()` / `rows_for_height()` build a
3-column grid with rows covering the full height + 2 spare
(480x900 phone -> 8 rows), pin math is row-aware, and
tile-cache eviction prefers other-zoom tiles first (the old
code evicted arbitrary keys and could drop the on-screen view).
New tests assert column tiles are all same-zoom, same-size, and
not upscaled, and that the 8-row pin round trip is exact.

**3. Animated zoom.** `animate_zoom_to()`: layer A scales about
the map centre (2x per zoom step, measured from the zoom the
animation started at so mid-animation steps compound
correctly) while the new zoom's tiles load into layer B and
crossfade in (~250ms); `finish_zoom_swap()` then hands B's
tiles to A and resets the scale. `prefetch_tiles()` fetches the
same grid at zoom-1 and zoom+1. Both +/− and pinch route
through it. Live continuous pinch scaling is NOT implemented —
pinch still maps to whole zoom steps; that needs a real-phone
test. Note: on the desktop sandbox run the zoom-16 tiles never
loaded (TLS MITM), so the animation stayed at 2x scale until
the retry budget exhausted and the failure state reset it —
that is the designed behaviour, not a pin bug (see below).

**4. Focus-scroll mis-taps.** New `last-focus-field`: each
field's focus-scroll fires only when the focused field changed;
reset to -1 on map pointer-down, sheet dead-space tap, handle
tap, and leave-room. The 0.3.3 fix stopped sheet jumping on
preset taps; the same hazard in the typing flow is now closed.

**5. SHARE fixed footer.** SHARE QUEST + share-error + hint
moved out of the sheet ScrollView into a fixed 128px footer at
the bottom of the expanded sheet, visible at every scroll
position, above the nav-bar safe area. ScrollView height
reduced by 128px; bottom spacer 260px -> 24px. Credit remains
the last scroll item, before the footer.

**Desktop visual check (Dec 10, 2026) — the bare-Xvfb click
wall is broken.** Synthetic clicks never reach the winit window
under bare Xvfb (no window manager). Install openbox (`apt-get
install -y openbox`) and run the app under it (`Xvfb :98` +
`openbox`, app at 480x900); clicks, scroll wheel, and
press-and-hold then all reach the window. Verified:
start screen clean (v0.3.6, dark theme, pink gift mark, NEW
QUEST / COMING BACK, credit, disclaimers); creator opens; map
blank-tile grid is square cells (160px both ways, grid lines
run straight across the x=160/320 column boundaries — no seam
geometry); top bar clean, hint fits; zoom + works (15 -> 16,
label updates, no crash); sheet expands, scrolls, and collapses
via the handle; SHARE QUEST footer stays fixed at every scroll
position and the credit is reachable at max scroll; tap-anywhere
pin works — "Pin dropped." toast, gift pin + heart badge at the
tap, sheet shows "Pinned: 25.7917, -80.1300" (tap at screen y
450) and "Pinned: 25.7983, -80.1300" (tap at y 300), both
exactly matching the tapped fractions (reverse-geocode falls
back to coordinates in the sandbox, as designed); the "Map tiles
could not load / Tap to retry" failure state appears after the
retry budget exhausts. One note: a pin dropped while a zoom
animation is still in flight renders scaled with the map (by
design — the pin scales with the layer), so on the sandbox run
the first pin looked ~22px above its tap until the animation
reset; the stored coordinates were exact in both cases. Tiles
never load in the sandbox (egress proxy MITMs TLS), so tile
sharpness on a real device still needs Ramus. Screenshots:
`desktop-0.3.6-start.png`, `desktop-0.3.6-creator.png`,
`desktop-0.3.6-sheet.png`, `desktop-0.3.6-bottom.png`,
`desktop-0.3.6-zoom16.png`, `desktop-0.3.6-collapsed.png`,
`desktop-0.3.6-pin.png`.

Everything that passed in 0.3.5 is kept: hint fits, clock clear,
full-screen map, bottom sheet, vibrant map, tap-vs-drag,
description on cards, search, DROP- codes, teardrop fix, credit,
Inter font, drawn icons.

## v0.3.5 — hint fits, seam grading pass, status-bar inset (Dec 10, 2026)

Version 0.3.5, code 13. Same native Slint stack — no WebView, no
HTML, no CSS, no Dioxus, no Tauri. **Live launch is still to be
re-verified on Ramus** — this version was verified statically
(`cargo test` 49 passed, `apksigner`, `aapt2`, symbol checks) and
visually on a desktop Xvfb run at 480x900 (see below), but no Ramus
session ran in this turn. **Pinch / double-tap zoom still needs
the user's real-phone test**: Ramus CLI cannot pinch or deliver a
true double-tap, so those two gestures are implemented and
unit-tested but not proven on a device.

**1. Top-bar hint clipped — fixed.** The 0.3.4 Ramus test
(session `a82afd85`, Dec 9, 2026: best build yet, map sharp at
zoom 15, full flow passes, zero crash) found the hint "Drag to
move - pinch or double-tap to zoom" (42 chars) did not fit the
bar at 480px wide and was clipped mid-word at the right edge
("...double-tap to", no ellipsis). It is now "Drag to move,
pinch to zoom" (27 chars, fits with room to spare), at 11px,
with `overflow: elide` as belt-and-braces so it can never be cut
mid-word again. (The "·" separator was considered and rejected:
it trips the tofu-glyph static check.)

**2. Left-column seam — one more grading pass.** The seam was
much reduced in 0.3.4 but still faintly visible (left column
slightly paler/softer than centre, "SR 907" fuzzier than centre
labels). The grade is deterministic per pixel, so every column
is graded identically — the step comes from grey content
washing toward pink-white while saturated content stays vivid.
This pass raises contrast 1.15x -> 1.25x and saturation 1.18x
-> 1.22x, so dark roads and labels stay dark and pale grey
keeps its tone (new test: pale grey max channel under 225,
dark label pixels under 60, same input grades identically in
any column). The pink lift stays at 5%: a 3% lift was tried
first and reverted, because at 3% the pink tint on neutral grey
is sub-pixel (grey 128 graded to [132, 131, 132]) and the tint
the user asked for would vanish.

**3. Status-bar clock clipped — proper inset.** In several
0.3.4 creator screenshots the clock was slightly clipped by the
bar's top-left corner (fully clear on the first shot —
inconsistent), so the status bar on that device is taller than
48px. The creator top bar now sits at y 56px, and the start
header's top padding is 56px too (header 120px tall, was 104px,
so the title + tagline still fit). The toast (y 168px) still
sits below the bar.

Everything that passed in 0.3.4 is kept: zoom 15 default,
contrast grading, opaque top bar with only +/−/Zoom, pinch zoom
+ double-tap wiring, full-screen map, bottom sheet, tap-vs-drag,
description on cards, search, DROP- codes, rejoin, DONE,
teardrop fix, credit, Inter font, drawn icons.

## v0.3.4 — sharp map, clean top bar, pinch zoom (Dec 10, 2026)

Version 0.3.4, code 12. Same native Slint stack — no WebView, no
HTML, no CSS, no Dioxus, no Tauri. **Live launch is still to be
re-verified on Ramus** — this version was verified statically
(`cargo test`, `apksigner`, `aapt2`, symbol checks) and visually
on a desktop Xvfb run at 480x900 (see below), but no Ramus
session ran in this turn.

**1. Map sharpness — the user called the map blurry, and the
0.3.3 Ramus test (sessions `987339df` + `2cca3da3`, Dec 9, 2026:
ocean fix works, map fully tiled at 0s, full flow passes, zero
crash) partly confirmed it.** Zoom 14 was soft and washed out
("SR A1A", "Pine Tree Dr" small and fuzzy) while zoom 15's
street labels ("22nd Street", "18th Street") were genuinely
sharp — so the first-open view now defaults to **zoom 15**
(`DEFAULT_ZOOM` in `src/map.rs`). The hard vertical seam — the
left ~31% column noticeably paler and softer than the centre,
in every screenshot at zoom 13, 14, and 15 — is the grading,
not a stale tile: the grade is deterministic per pixel, so
every column is graded identically, but the old 12% pink lift
washed GREY pixels (roads, buildings, labels — the mainland
in the left column) toward pale pink-white while leaving
saturated blue/green almost untouched. Fixed in
`src/tiles.rs`: pink lift 12% -> 5%, saturation 1.25x ->
1.18x, and a 1.15x contrast stretch around mid-grey, so dark
roads and labels stay dark and grey no longer washes out
(tests: dark road pixels stay under 80, mid-grey never washes
past 170, grading is column-independent). **512px (@2x) tiles
were checked and are NOT available**: OSM returns HTTP 400
for `tile.openstreetmap.org/14/4458/6715@2x.png` (verified
Dec 10, 2026), so the sharpness comes from zoom 15 + the
contrast grade, not from @2x tiles.

**2. Top bar — the four bare pan carets are gone.** The old
bar (left to right: title, `+`, `-`, `^`, `v`, `<`, `>`,
"Zoom N") had no labels on the carets, so nothing said they
move the map, and it was semi-transparent (opacity 0.82), so
map labels ghosted through it ("West 30th Street" visible
through the bar) while it covered ~17% of the screen. Now
the bar is **opaque** solid dark navy, shorter (84px, one row
of controls), and carries only **"+" / "-" / "Zoom N"** plus
a "Drag to move - pinch or double-tap to zoom" hint. Dragging
the map already pans (proven in every Ramus test); the
`pan-map` callback stays declared in Slint/Rust but has no
buttons any more.

**3. Pinch zoom — now supported, via Slint's own gesture
element.** Slint 1.19 ships a `ScaleRotateGestureHandler`
("supports touchscreens on all platforms"), and the Android
backend forwards per-pointer MotionEvents, so two-finger
touch reaches the core's pinch recogniser. The handler wraps
the map TouchArea in `ui/app.slint`; Rust maps its cumulative
scale to whole zoom steps via `map::pinch_target_zoom`
(log2, rounded, clamped 3..=19) and re-fetches only when the
step changes. While a pinch is active the handler intercepts
other events, so a pinch never also drops a pin or pans.
Fallbacks if a device never delivers a pinch: the big 44px
**+ / -** buttons in the top bar, and **double-tap to zoom
in** (`TouchArea.double-clicked` on the map — the tap itself
also drops a pin at that spot, which is the same pin a
single tap would have dropped).

Everything that passed in 0.3.3 is kept: ocean-tile fix,
full-screen map, bottom sheet, vibrant pink map, tap-vs-drag,
description on cards, search suggestions, DROP- codes,
rejoin, DONE/Undo/Delete, teardrop fix, credit, Inter font,
drawn icons.

## v0.3.3 — the first-open pink third, root-caused at last, plus the sheet-jump mis-tap (Dec 10, 2026)

Version 0.3.3, code 11. Same native Slint stack — no WebView, no
HTML, no CSS, no Dioxus, no Tauri. **Live launch is still to be
re-verified on Ramus** — this version was verified statically
(`cargo test` 46 passed, `apksigner`, `aapt2`, symbol checks)
and visually on a desktop Xvfb run at 480x900 (see below), but
no Ramus session ran in this turn.

**1. First-open right column — the real root cause was NOT
throttling or a wrong tile index.** The Ramus test of v0.3.2
(session `ff106896`, Dec 9, 2026: teardrop fixed, full flow
passes, zero crash) still showed the right ~40% of the map as
a pink blank grid at 0s, 2s, and 7s, byte-identical, with the
"Loading map..." overlay up but never clearing, and a drag
exposing more blank pink — while after rejoining the map was
fully tiled. The 0.3.2 fixes (shared client, 3-worker pool,
retry budget) assumed a throttle. Fetching the actual
first-open grid proved otherwise: the centre tile at Miami
Beach, zoom 14, is (4545, 6976), so the right column is
x = 4546 — and those tiles are Atlantic Ocean. OSM serves
them as a solid-colour PNG, (170, 211, 223) everywhere,
**103 bytes**. The old `fetch_tile` rejected any tile under
1000 bytes as a "tiny placeholder", so every ocean tile was
discarded as a failure, retried until the budget was spent,
and the overlay never cleared. Fixed in `src/tiles.rs`:
`decode_tile_bytes()` now accepts any bytes that decode to
a real 256x256 tile, with no byte-size guard at all (a
placeholder is rejected by failing to decode or by not
being 256x256, not by being small); `fetch_tile` logs the
URL, HTTP status, and byte count of every fetch
(`[tile] ... -> status 200 (103 bytes) ok`), so a stalled
column can be traced to a specific tile; and
`first_open_grid()` / `first_open_tile_urls()` are the audit
path for the grid. Covered by the new unit tests
`first_open_grid_indices_are_valid_distinct_and_right_column_correct`
(9 distinct in-range cells, centre at index 4, right column
x = centre + 1, URLs exact) and
`decode_accepts_tiny_solid_ocean_tile` (the exact 103-byte
wire PNG for 14/4546/6976, embedded in the test, decodes
and grades to water blue; garbage, truncated, and 128x128
images are still rejected). The tile-index audit itself
passed — there was no off-by-one; the indices were always
right, the size guard was the bug.

**2. "Loading map..." can no longer spin forever.** When
the auto-retry budget is spent with tiles still missing,
`TileLoadState::is_failed()` is now true, the loading
overlay clears, and the map shows a failure state instead:
"Map tiles could not load — Tap to retry". Tapping it calls
the new `retry-tiles` callback (Rust resets the budget and
re-fetches; failed tiles were never cached, so they are
never stranded), and any pan/zoom/open does the same.
Covered by the new unit test
`tile_load_state_reports_failure_after_budget_not_before`.

**3. Sheet jump after a preset tap — fixed.** Tapping a
preset filled QUEST and QUEST DETAILS, which moved the
text cursors, which fired `cursor-position-changed`, which
scrolled the sheet (to -560px / -700px) — the view jumped
from QUEST IDEAS up to the photo/QUEST area, so the next
tap hit Groceries instead of QUEST DETAILS and the typed
description went into the partner name field. Both
`cursor-position-changed` handlers (the `Field` component
and the QUEST DETAILS input) now only scroll when the
field actually has focus (`if (ti.has-focus)` /
`if (details-input.has-focus)`), so a programmatic fill
never moves the sheet. A preset tap must never move the
sheet under the user's finger.

**Kept from 0.3.2:** teardrop disabled (vendored Slint
patch), full-screen map, bottom sheet, vibrant pink map,
tap-vs-drag (16px threshold), description on sent cards,
search suggestions, DROP- codes, rejoin, DONE/Undo/Delete,
SHARE above the nav bar, Pinned elision, credit, Inter font,
drawn icons. The build script
(`~/workspace/.tmp-build/build-apk-slint.sh`) gained static
checks for: `decode_tile_bytes` with no `< 1000` guard /
`first_open_grid` / `first_open_tile_urls` / the two new
tile tests / `map-load-failed` + "Map tiles could not load"
+ `retry-tiles` / both `has-focus` guards /
`TileLoadState::is_failed` / `on_retry_tiles` / the
failure-state test. `USER_AGENT` is now
`"QuestDrop/0.3.3 (RaggedyBlueBox)"` in `src/map.rs`.

**Tests:** `cargo test` — **46 passed, 0 failed, 1 ignored**
(the ignored one is the live OSM tile fetch).

**Desktop visual check (Xvfb, 480x900):** start screen clean,
v0.3.3 (`desktop-0.3.3-start.png`). The interactive part of
the desktop check did NOT run in this turn: synthetic clicks
(xdotool, Xlib XTest `fake_input`, and direct `send_event`
to the window, with and without explicitly focusing the
window) never reached the winit window under bare Xvfb
(no window manager), so NEW QUEST never opened on desktop
and no creator/preset/share screenshots could be taken —
the files for those were deleted rather than left as
mislabeled start-screen shots. The preset-no-jump fix is
therefore proven by code inspection + the build script's
static checks (`if (ti.has-focus)` /
`if (details-input.has-focus)` in both handlers) and by
`cargo test` (46 passed), not by a desktop screenshot, and
SHARE reachability is unchanged from 0.3.2 (proven on
Ramus there). Note: map tiles stay pink blank on desktop
(the sandbox egress proxy MITMs TLS, which rustls
rejects) — the ocean-tile fix is proven by the unit test
with the real 103-byte wire tile and by `fetch_tile`'s
per-tile logging, and Ramus must confirm the right column
loads on a real device.

## v0.3.2 — the two 0.3.1 headline fixes that did not land, plus the minor notes (Dec 10, 2026)

Version 0.3.2, code 10. Same native Slint stack — no WebView, no
HTML, no CSS, no Dioxus, no Tauri — and it fixes the two bugs the
Ramus test of v0.3.1 found still broken (session
`7a8303a5-f018-4744-b536-41f101b340b3`, Dec 9, 2026: full flow
PASSES end-to-end — tap-vs-drag, description on cards, search
above keyboard, share, `DROP-MSBP-6Y9P-XWTG` rejoin, QD-
rejection, DONE/Undo/Delete, zero FATAL — but the two headline
fixes below did NOT land, plus the three minor notes). **Live
launch is still to be re-verified on Ramus** — this version was
verified statically (`cargo test` 43 passed, `apksigner`,
`aapt2`, symbol checks, vendored-backend Android compile) and
visually on a desktop Xvfb run at 480x900 (see below), but no
Ramus session ran in this turn.

**1. Map first-open pink third — root-caused, not re-tuned.**
The 0.3.1 changes (5s timeout, 3 retries, centre-first,
auto-retry after 2s) could not fix it, and the desktop + code
read showed why, four causes at once: (a) the first refresh
ran at app startup in `run_ui()`, before `ui.run()`, while
`screen == 0`, so its retries were spent before the user ever
saw the map; (b) when the retry budget was spent, the
completion handler set `map-loading = false` even with tiles
still missing, so the overlay never showed during the stall;
(c) every tile fetch built a fresh reqwest client — a new TLS
handshake per attempt, up to 27 handshakes in one burst, which
OSM throttles, and the last-launched tiles (the right column,
centre-first ordering) failed; (d) the done/failed counters
were only incremented inside the event-loop closure AFTER a
stale-generation early return, so a stale tile could strand
the "all done" branch. Fixed in `src/bridge.rs` /
`src/tiles.rs`: one shared reqwest client via `OnceLock`
(`tile_client()`, 4s timeout, `pool_max_idle_per_host(3)`);
a `TileLoadState` (`pending` / `failed` sets, `attempts`,
`retry_scheduled`, `TILE_RETRY_BUDGET = 12`) whose
`is_loading()` is true while tiles are pending OR a retry is
owed, so the overlay only clears when nothing is missing;
`refresh_tiles` rewritten as a 3-worker pool pulling misses
from a shared queue (bounded concurrency, centre-first);
loading is set BEFORE any fetch; stale generations are
dropped before touching load state; exactly one delayed
re-refresh is scheduled after 2s when pending empties with
failures; and `refresh_tiles` is now also called in
`on_new_quest` (attempts reset to 0), so the fetch and the
overlay start while the map is visible. Covered by the new
unit tests
`tile_load_state_never_clears_loading_while_tiles_missing`
and `tile_load_state_stops_retrying_after_budget`. Verified
on desktop: on first open the "Loading map..." overlay is
visible over the pink loading grid from the first frame
(`desktop-0.3.2-creator-first-open.png`), and it stays
visible at 7s while tiles are outstanding — in 0.3.1 it never
showed at all during the stall.

**2. Stray teardrop — the native Android cursor handle is now
disabled entirely, not recoloured.** The 0.3.1 fixes (pink
selection colour, `clip: true`, FocusScope blur) could not
fix it, because the handle is a Java `PopupWindow`
(`SlintAndroidJavaHelper` `InputHandle`) that lives outside
Slint's render tree, so no Slint clip can ever hide it — and
Slint sets `show_cursor_handles` true on EVERY touch-down
and only re-positions/re-hides the handle on the next
`set_imm_data` Update, so scrolling the sheet, collapsing
it, or dismissing the keyboard with BACK sends no Update
and the handle stays frozen at stale coordinates (the white
top-left teardrop, created before any Enable tinted it pink,
and the pink handle at wrong positions after BACK + swipe).
The fix is a vendored patch of Slint's Android backend:
`vendor/i-slint-backend-android-activity/` (a copy of the
crates.io crate `i-slint-backend-android-activity` 1.19.1,
wired in with `[patch.crates-io]` in `Cargo.toml`, change
documented in `vendor/i-slint-backend-android-activity/
QUEST-DROP-PATCH.md` with the original Slint licences
preserved) forces `false` at BOTH `set_imm_data` call sites
(Enable and Update) in `androidwindowadapter.rs`, so the
Java side uses `numHandles = 0` and hides all three handles
(cursor + selection start/end). The keyboard still shows,
text input still works, and Slint still draws its own
in-field caret — only the floating native teardrop is gone.
`selection-background-color: Theme.pink` now only tints the
in-field selection highlight. The patched backend compiles
for `aarch64-linux-android` (verified in the release build)
and the build script checks both call sites pass `false`
and no code path passes the old flag. Desktop cannot prove
the handle's absence (it is Android-only, and no teardrop
renders on desktop either way) — the proof here is the
vendored patch plus code inspection, and the Ramus run must
confirm no teardrop after focus → BACK → scroll → collapse.

**3. SHARE QUEST above the nav bar at max scroll.** The
expanded sheet's bottom spacer is 260px now (was 144px), so
at maximum scroll SHARE QUEST sits ~260px above the sheet
bottom, fully above the Android nav bar — in 0.3.1 the first
tap at y 0.95 hit the nav bar and did nothing. Verified on
desktop: at max scroll SHARE QUEST is mid-screen with the
credit below it and empty space beneath
(`desktop-0.3.2-sheet-share.png`).

**4. Collapsed sheet "Pinned:" line elides.** Both collapsed
summary lines gained `overflow: elide;`, and `sheet_summary`
in `src/bridge.rs` now elides lines 1 and 2 to 56 characters
with "..." via the new `elide_text()` helper — in 0.3.1 a
long reverse-geocoded address truncated mid-word at the
right edge ("Pinned: 1026, 18th Street, Miami Beach,
Miami-["). Covered by the new unit test
`sheet_summary_elides_long_pinned_line`. Verified on
desktop: the collapsed sheet shows "Pinned: 25.7940,
-80.1300" with room to spare
(`desktop-0.3.2-collapsed.png`); a long address is covered
by the unit test, since the sandbox reverse-geocode falls
back to coordinates.

**5. COMING BACK first tap.** Every button TouchArea now has
explicit geometry (`x: 0px; y: 0px; width: parent.width;
height: parent.height;` in `QButton`, `ActionButton`,
`SmallButton`, and `Pill`) instead of leaving the hit area
to Slint's default sizing. Verified on desktop: NEW QUEST
and COMING BACK both open on the first tap, and "< Back"
navigates back to start — an earlier desktop "Back does
nothing" reading was a mis-aimed click (the tester clicked
~50px below the button, on the hint text; the true button
centre works), not an app bug, so the root cause here stays
flagged inconclusive rather than claimed fixed.

**6. Sheet dead-space taps dropped a pin (found in this
turn's desktop check, fixed in this build).** Tapping empty
space inside the expanded sheet — the gaps between rows,
labels, and padding — fell through to the full-screen map
TouchArea underneath and dropped a pin at that spot: the pin
moved from "25.7973" to "25.7960" when the gap between the
LOCATION label and the search field was tapped, and again to
"25.8045" when the gap above "< Leave room" was tapped, each
time with a "Pin dropped." toast
(`desktop-0.3.2-deadarea-bug.png`). The sheet now has a
background TouchArea covering the whole sheet, below the
handle TouchArea, the collapsed summary TouchArea, and the
ScrollView, so it only catches what falls through them —
tapping dead space blurs the focused field (like a map tap)
and drops no pin. Verified on desktop after the fix: the
same gap tap leaves the pin at "25.7940, -80.1300" with no
toast (`desktop-0.3.2-deadarea-fixed.png`), the sheet still
scrolls to SHARE and back, and the search field still takes
focus with its caret (`desktop-0.3.2-field-focus.png`).

**Kept from 0.3.1:** full-screen map, bottom sheet
expand/collapse, vibrant pink map, tap-anywhere pin,
tap-vs-drag (16px threshold), description on sent cards,
search suggestions, DROP- codes, rejoin (field starts
empty), DONE/Undo/Delete, credit, Inter font, drawn icons.
The build script (`~/workspace/.tmp-build/build-apk-slint.sh`)
gained static checks for: `TileLoadState` /
`TILE_RETRY_BUDGET` / `tile_client()` / the three new tests /
`elide_text` / `on_new_quest` calling `refresh_tiles` /
the vendored patch file + marker + both `set_imm_data(...
false)` call sites + `[patch.crates-io]` / the 260px spacer
/ the sheet dead-space TouchArea. `USER_AGENT` is now
`"QuestDrop/0.3.2 (RaggedyBlueBox)"` in `src/map.rs`.

**Tests:** `cargo test` — **43 passed, 0 failed, 1 ignored**
(the ignored one is the live OSM tile fetch).

**Desktop visual check (Xvfb, 480x900):** start screen clean,
v0.3.2 (`desktop-0.3.2-start.png`); creator first open shows
the "Loading map..." overlay over the pink loading grid from
the first frame (`desktop-0.3.2-creator-first-open.png`);
tapping the map drops the gift pin at the tap spot with a
"Pin dropped." toast and "Pinned: 25.7940, -80.1300" in the
collapsed sheet (`desktop-0.3.2-tap-pin.png`,
`desktop-0.3.2-collapsed.png`); expanding the sheet shows
the fixed "NEW QUEST" header and the full form
(`desktop-0.3.2-sheet-expanded.png`); at max scroll SHARE
QUEST sits well above the bottom with the credit below it
(`desktop-0.3.2-sheet-share.png`); tapping the dead gap in
the expanded sheet no longer moves the pin
(`desktop-0.3.2-deadarea-fixed.png` vs
`desktop-0.3.2-deadarea-bug.png`); the search field still
focuses with its caret and the pin stays put
(`desktop-0.3.2-field-focus.png`). Honest limits, same as
0.3.1: map tiles stay on the loading grid *in the sandbox
only* — the sandbox egress proxy MITMs TLS with its own CA,
which rustls-webpki does not trust, so the app's reqwest
fetches fail there (Ramus screenshots show real tiles on a
device); in the sandbox the overlay therefore stays visible
until the 12-attempt retry budget is spent and then clears,
which is the intended loading-indicator behaviour, not a
stall. Synthetic key events are ignored by the winit backend
with no window manager running, so typing could not be
exercised on desktop. The teardrop fix cannot be proven on
desktop (the handle is Android-only) and needs the Ramus
run: focus a field → BACK → scroll → collapse, and confirm
no teardrop anywhere. The build still prints harmless Slint
binding-loop warnings for the `height: parent.height`
layout pattern (pre-existing in 0.3.0, non-fatal).

## v0.3.1 — fixes for the 0.3.0 Ramus bugs (Dec 10, 2026)

Version 0.3.1, code 9. Same native Slint stack — no WebView, no
HTML, no CSS, no Dioxus, no Tauri — and it fixes the six bugs
the Ramus test of v0.3.0 found (session
`1e207e12-b0d5-4c28-935c-c55450b1bee7`, Dec 9, 2026: full flow
PASSES end-to-end — full-screen map, bottom sheet, tap pin,
search, presets, share, `DROP-MFY4-Z2WJ-VW8Z` rejoin,
DONE/Delete, zero crash observed — but the six bugs below are
real). **Live launch is still to be re-verified on Ramus** —
this version was verified statically (`cargo test` 40 passed,
`apksigner`, `aapt2`, symbol checks) and visually on a desktop
Xvfb run at 480x900 (see below), but no Ramus session ran in
this turn.

**1. Map first-open pink third — faster load + a real loading
state.** On first open the right third of the map stayed solid
light pink for 7+ seconds with no loading indicator at all.
The tile fetch now times out in 5s instead of 10s and retries
failed tiles up to 3 times (`fetch_tile_retry` in `src/tiles.rs`),
missing tiles are fetched centre-first and staggered 60ms
apart, and a view that still has failures auto-retries them
after 2s, up to 2 extra attempts (`tile_retry_attempts` /
`last_tile_centre` in `src/bridge.rs`). The "Loading map..."
overlay is now actually visible (opacity 0.6 over a dimmed
map) while tiles are outstanding, and the blank tile is no
longer a solid pink slab: it is a faint 32px grid in deeper
pink (#f2c6d8) on soft pink (#ffe4ee), so a still-loading map
reads as a loading grid, not a blank screen. Verified in the
desktop check: after a drag-pan the overlay shows while tiles
re-fetch (`desktop-0.3.1-drag-pan.png`).

**2. Stray teal teardrop — found, it was the Android text-cursor
handle.** The floating teal pin-shaped thing was Slint's native
Android cursor handle: a Java overlay drawn by Slint's Android
Java helper, coloured by the TextInput's
`selection-background-color` (teal by default) and positioned
from the cursor rect Slint sends to the IME, outside Slint so
no Slint clipping could ever hide it — and it stayed at its last
position when its field scrolled. Fixed three ways: every
TextInput now has `selection-background-color: Theme.pink` and
`selection-foreground-color: #ffffff`, so the handle is pink and
matches the app; every field clips (`clip: true` on `Field` and
the details container); and the creator screen is a `FocusScope`
(`creator-focus`), so tapping the map or collapsing the sheet
takes focus off the text fields, dismissing the keyboard and
hiding the native handle. The centre target ring (pink circle)
is unchanged. Also fixed in the same pass: the top controls bar
now starts at y 48px, a status-bar inset, so the Android clock
no longer draws over "MAP - TAP TO DROP A PIN" (it read
"M2:56 TAP TO DROP A PIN" in every 0.3.0 screenshot).

**3. Quest description now shows on the sent quest card.**
QUEST DETAILS existed in the expanded sheet, presets filled it,
it saved — but sent quest rows showed only title, type, date,
hearts and pin, and the collapsed sheet showed no hint either.
Sent quest cards now show the details text between the title
and the meta line (`SentQuest.details` in `ui/app.slint`,
filled by `set_sent_quests` in `src/bridge.rs`), capped by
`short_details()` at 140 characters (137 + "..." when longer),
and the collapsed sheet's third line shows the details elided
when a quest is set, else "Tap to create your quest ^". Covered
by the new unit test
`short_details_shows_the_description_on_the_card`.

**4. Map drag pans, a short tap drops a pin.** In 0.3.0 a swipe
on the map dropped a pin at the swipe endpoint instead of
panning, because the map used `TouchArea.clicked`, which fires
on any release. The map now decides tap-vs-drag from pointer
events (`PointerEventKind.down` records the press, `Move` past
16px sets `map-dragging`, `Up` drops a pin only if it was not a
drag, otherwise it pans): `is_tap(dx, dy)` and
`pan_centre_by_fraction()` in `src/map.rs`, a new
`pan-map-by` callback wired in `src/bridge.rs`. Covered by the
new unit test `tap_vs_drag_and_pan_by_fraction`, and verified
live on desktop: a 150px drag moved the map and the pin stayed
at its original coordinates ("Pinned: 25.8006, -80.1424"), with
no new pin at the drag endpoint
(`desktop-0.3.1-drag-pan.png`).

**5. Sheet bottom / nav-bar safe area + title clipping.** The
collapsed sheet is 156px tall now (132px + a 24px nav-bar safe
area, with `padding-bottom: 24px`), so "Tap to create your
quest ^" no longer sits under the Android nav back button;
DROP PIN HERE moved up to match (`parent.height - 220px`);
the expanded sheet's bottom spacer is 144px; start and rejoin
screens gained 48px bottom spacers. "NEW QUEST" moved out of
the ScrollView into a fixed header above it, so it can never
clip mid-scroll ("NEW QUES I").

**6. Keyboard field scroll.** When the keyboard opened, lower
fields sat behind it and the sheet did not reliably scroll the
tapped field into view. Every sheet field now fires
`focus-scroll` from its TextInput's `cursor-position-changed`
and sets the named expanded-sheet ScrollView's `content-y`
(location 0px, sender -140px, partner -280px, photo -420px,
quest -560px, details -700px), scrolling the focused field
above the keyboard. The toast moved to y 168px (below the
controls bar) so it never covers the controls or sits under
the clock.

**Kept from 0.3.0:** full-screen map, bottom sheet
expand/collapse, vibrant pink map, tap-anywhere pin, search
suggestions above keyboard, DROP- codes, rejoin (field starts
empty), DONE/Delete, credit, Inter font, drawn icons. The build
script (`~/workspace/.tmp-build/build-apk-slint.sh`) gained
static checks for all six fixes (pan-map-by callback,
pointer-event tap-vs-drag, pink selection colour, `q.details`
on the card, 48px status-bar inset, 156px collapsed sheet,
144px bottom spacer, toast at 168px, named sheet ScrollView
with `content-y` focus scroll) plus the `short_details`,
`pan_centre_by_fraction`, `is_tap`, `on_pan_map_by`,
`tile_retry_attempts` and `fetch_tile_retry` Rust checks.

**Desktop visual check (Xvfb, 480x900):** start screen clean,
v0.3.1 (`desktop-0.3.1-start.png`); creator opens on the
full-screen map with the loading grid, the controls bar inset
from the top, DROP PIN HERE above the 156px collapsed sheet
(`desktop-0.3.1-creator.png`); tapping the map drops the gift
pin at the tap spot with a "Pin dropped." toast below the
controls bar (`desktop-0.3.1-tap-pin.png`); a 150px drag pans
the map, the pin keeps its coordinates, and the "Loading
map..." overlay is visible while tiles re-fetch
(`desktop-0.3.1-drag-pan.png`); expanding the sheet shows the
fixed "NEW QUEST" header and the full form over the map
(`desktop-0.3.1-sheet.png`). Two honest limits of the desktop
check, same as 0.3.0: map tiles stay on the loading grid *in
the sandbox only* — the sandbox egress proxy MITMs TLS with
its own CA, which rustls-webpki does not trust, so the app's
reqwest fetches fail there (the Ramus 0.2.2/0.2.3/0.3.0
screenshots show real tiles on a device); and synthetic key
events are ignored by the winit backend with no window manager
running, so typing could not be exercised on desktop — the
sent-quest card's description is therefore verified statically
here (Slint compile + `short_details` unit test + the
`set_sent_quests` wiring) and the live share-to-card flow
needs the Ramus run. The 0.3.1 build also prints harmless
Slint binding-loop warnings for the `height: parent.height`
layout pattern (pre-existing in 0.3.0, non-fatal).

## v0.3.0 — full-screen map + Apple Maps-style bottom sheet (Dec 10, 2026)

Version 0.3.0, code 8. A major UX change, not a patch, built on
Yaro's direction (Dec 9, 2026): the map was "inside the
interface" before, but it is supposed to *be* the interface —
like Apple Maps, where the map fills the screen, you drop a pin,
and the little menu pops out from the bottom. **Live launch is
still to be re-verified on Ramus** — this version was verified
statically (`cargo test` 38 passed, `apksigner`, `aapt2`, symbol
checks) and visually on a desktop Xvfb run at 480x900 (see
below), but no Ramus session ran in this turn.

**1. The map IS the app now.** Opening the Creator shows the
full-screen map — no header, no card, no form above it. It fills
the whole screen the moment the screen opens, you can pan/zoom
it, tap anywhere to drop a pin, and the pin stays. The floating
controls bar sits over the top of the map (zoom + / -, pan
arrows, "Zoom N" label, "MAP - TAP TO DROP A PIN"), and DROP PIN
HERE is a floating pink pill just above the sheet. All the
0.2.3 map behaviour is kept: tap-anywhere pinning with
reverse-geocode, parallel tile loading with the "Loading map..."
overlay and the 128-entry tile cache, keyless OSM tiles only.

**2. The form lives in a bottom sheet.** The creator form pops
out from the bottom over the map, Apple Maps style. Collapsed
it is a handle bar + a one-line summary (pin state on line 1,
quest title on line 2 — e.g. "Pinned: Miami Beach" / "Buy her
flowers", or "Tap the map to drop a pin" when there is no pin
yet) + "Tap to create your quest". Tap the handle or the sheet
to expand it (it animates, 250ms ease-in-out) and the full form
slides up over the map: YOUR NAME, PARTNER'S NAME, avatar,
photo, QUEST, the 8 preset pills, QUEST DETAILS, TYPE (8),
REWARD (1-3 hearts), LOCATION search with suggestions, SENT
QUESTS, PROGRESS, SHARE QUEST (full-width pink), the share
panel, and "Created by RaggedyBlueBox" at the sheet's bottom.
Tap the handle again to collapse it back to the map. On wide
screens (>=840px) the sheet becomes a 440px side panel on the
right instead (collapsed: a 64px rail with an expand chevron).

**3. The map is more vibrant and more pink.** Yaro likes the
map's design but wants it more vibrant — more colour, more pink.
The v0.2.x pastel grade cut saturation 65% and lifted every
pixel 45% toward a pale warm-grey, so the map read beige and
pale. The v0.3.0 grade in `src/tiles.rs` does the opposite:
saturation is *boosted* 1.25x and pixels lift only 12% toward a
light pink anchor (#ffe4ee), so water stays a real blue-teal,
parks stay green, roads stay bright, and the whole map carries
a warm pink tint. The blank tile while loading is soft pink
(#ffe4ee) too, not beige, and the map background behind the
tiles is soft pink (#f7d9e6). Same keyless OSM tiles, same
original Rust grading — no GTA/Rockstar art. Verified by unit
tests (`vibrant_grade_keeps_colour_vivid_and_tints_grey_pink`,
`blank_tile_is_soft_pink`) and by grading a real OSM tile on
desktop (see below).

**4. Toasts never cover the credit.** In 0.2.3 toasts sat at
the bottom and covered "Created by RaggedyBlueBox" while
visible. The toast is now a top overlay (below the status bar),
floating above the map and the sheet.

**5. Rejoin field starts empty.** In 0.2.3 the COMING BACK
field retained the last code and typing appended to it, so a
QD- code typed after a DROP- code became one long garbage
string. COMING BACK now clears the code and link fields every
time it opens, so typing replaces instead of appending.

**6. Suggestions cannot hide behind the keyboard.** The
search suggestions live inside the expanded sheet's ScrollView,
so they scroll into view with the form instead of sitting under
the keyboard the way they did in 0.2.3.

**Kept from 0.2.3:** tap-anywhere pinning / DROP PIN HERE /
pan/zoom with "Zoom N" label / parallel tile loading + cache /
search suggestions that set the pin / hint hides on typing /
presets (all 8) / DONE/Undo/Delete + progress / share end-to-end
with DROP-AAAA-AAAA-AAAA codes (QD- rejected) / rejoin by DROP-
code with avatar "T" / storage fix / Inter font / drawn
icons/hearts / in-app credit. No new features beyond the sheet
redesign and the vibrant map — Yaro said 0.2.3 already has all
the essentials.

**Desktop visual check (Xvfb, 480x900):** start screen clean
with the credit visible (`desktop-0.3.0-start.png`); creator
opens on the full-screen map with the collapsed sheet at the
bottom (`desktop-0.3.0-creator-collapsed.png`); tapping the map
drops the gift pin at the tap spot with a "Pin dropped." toast
at the top (`desktop-0.3.0-tap-pin.png`); tapping the sheet
handle expands the full form over the map
(`desktop-0.3.0-sheet-expanded.png`); scrolling the expanded
sheet reaches SHARE QUEST (`desktop-0.3.0-share.png`). The
vibrant grade was also checked by grading a real OSM tile
downloaded with curl and comparing it with the old pastel
grade (`desktop-0.3.0-grade-comparison.png` — the new grade
keeps the water blue and the roads bright, with a pink tint,
where the old grade washed everything beige). Two honest
limits of the desktop check, same as 0.2.3: map tiles stay pink
*in the sandbox only* — the sandbox egress proxy MITMs TLS
with its own CA, which curl trusts but rustls-webpki does not,
so the app's reqwest fetches fail there (the Ramus 0.2.2/0.2.3
screenshots show real tiles on a device); and synthetic key
events are ignored by the winit backend with no window manager
running, so typing could not be exercised on desktop — live
typing + suggestions need the Ramus run.

## v0.2.3 — sticky map + scroll that reaches SHARE (Dec 10, 2026)

Version 0.2.3, code 7. Same native Slint stack — no WebView, no
HTML, no CSS, no Dioxus, no Tauri — and it fixes the blocking bug
the Ramus test of v0.2.2 found (session
`f0ccea76-3335-48c4-9272-4f118e0cb75f`, Dec 9, 2026: launch PASS,
map tiles DO load on device, tap-anywhere pin PASS with a real
reverse-geocode, search suggestions PASS and set the pin, hint
overlap FIXED, presets PASS, credit visible, zero FATAL) **plus**
Yaro's note that on the website the map is always there at the
very top from the moment the screen opens. **Live launch is still
to be re-verified on Ramus** — this version was verified
statically (`cargo test` 37 passed, `apksigner`, `aapt2`, symbol
checks) and visually on a desktop Xvfb run at 480x900 (see
below), but no Ramus session ran in this turn.

**1. SHARE QUEST was unreachable (blocking) — fixed.** In 0.2.2
the creator ScrollView ended at the SENT QUESTS header: swipes
from every starting point could not move further, and no SHARE
button was visible at any scroll position. Root cause: the form
and the sent/share panes sat in a `FlexboxLayout` inside the
ScrollView, and the ScrollView under-reported its content height
(children placed after that FlexboxLayout overlapped it — that
is also why the credit footer overlapped the PROGRESS card).
Fix: the creator is now a plain single-column `VerticalLayout`
inside the ScrollView — no FlexboxLayout wrapping the panes at
all (the only FlexboxLayouts left are the three pill rows). The
build script asserts this, and the desktop check proves it:
scrolling reaches SHARE QUEST in full, then the share panel,
then "Created by RaggedyBlueBox" at the true bottom, with a
120px bottom spacer so the page always scrolls to its true end
(`desktop-0.2.3-share.png`, `desktop-0.2.3-bottom.png`).

**2. The map stays at the top — always.** In 0.2.2 the map
scrolled away while the form was being filled. Now the map lives
in a fixed section above the ScrollView: label, zoom/pan
controls, DROP PIN HERE, and the map itself (420px on wide
screens, 280px sticky on phones so the form still has room
below). It is visible the moment the creator opens and never
scrolls away — you can drop a pin first, then fill the form
underneath. The desktop check proves it: after scrolling the
form, the map is still fully visible at the top
(`desktop-0.2.3-scrolled.png`). One layout gotcha found and
fixed on the way: without an explicit height the outer layout
stretched the sticky section and the extra space landed as a
~160px gap between the MAP label and the controls row, so the
sticky section now has an explicit height (444px phone /
584px wide).

**3. Zoom actually shows an effect.** In 0.2.2 a `+` tap showed
no visible change. The zoom step itself was always correct
(`next_zoom()` clamps 3..=19, `pan_centre()` moves one tile's
worth — both unit-tested in `src/map.rs`, with tests proving a
zoom step and a pan step both change the tile grid), but the new
tiles took seconds to arrive and nothing on screen changed in
the meantime. Now a "Zoom N" label sits next to the controls
and updates immediately on every zoom tap
(`desktop-0.2.3-zoom.png` shows "Zoom 15" right after tapping
`+`), and the tile refresh is faster (see 4).

**4. Tiles load fast and never look half-empty.** The 0.2.2
refresh fetched all nine tiles one after another on a single
thread and only swapped them in once ALL nine had arrived, so
the right third of the map sat blank for 6+ seconds. Now cached
tiles go up immediately, the rest fetch **in parallel** (one
thread per tile, one retry each via `fetch_tile_retry()` in
`src/tiles.rs`), each tile swaps in the moment it arrives, and
fetched tiles are cached (bounded to 128 entries in
`SharedState`, `tile_cache`, with stale generations dropped so
an old refresh can never overwrite a newer one). While any tile
is still missing the map shows a dimmed "Loading map..." overlay
instead of blank beige. Failed tiles are shown blank but never
cached, so the next refresh retries them.

**5. Credit footer no longer overlaps.** "Created by
RaggedyBlueBox" was a child placed after the FlexboxLayout, so
it rendered on top of the PROGRESS card while scrolling. It is
now the last item of the single-column scroll content, after
SHARE QUEST — the desktop bottom screenshot shows it sitting
cleanly under SHARE with nothing overlapping it.

**6. Search suggestions wrap.** The second suggestion was
truncated at the right edge with no wrap. Suggestion rows are
now 56px tall with `wrap: word-wrap` text (build script
asserts this).

**Kept from 0.2.2:** map-first 420px (wide) / tap-anywhere
pinning / search suggestions that set the pin / hint hides on
typing / DROP-AAAA-AAAA-AAAA codes (QD- rejected) / Inter font /
drawn icons / DONE + progress / storage fix / in-app credit.
The two-pane flex layout is gone on purpose (see 1) — wide
screens use the same single column.

**Desktop visual check (Xvfb, 480x900):** start screen clean
with the credit visible and no title overlap
(`desktop-0.2.3-start.png`); creator opens with the map at the
top, controls, "Zoom 14" label and centre target ring
(`desktop-0.2.3-creator-top.png`); tapping `+` shows "Zoom 15"
and the "Loading map..." overlay (`desktop-0.2.3-zoom.png`);
tapping the map drops the gift pin at the tap spot with a "Pin
dropped." toast (`desktop-0.2.3-tap-pin.png`); scrolling the form
leaves the map fully visible (`desktop-0.2.3-scrolled.png`);
scrolling further reaches SHARE QUEST and the credit at the true
bottom (`desktop-0.2.3-share.png`, `desktop-0.2.3-bottom.png`).
Two honest limits of the desktop check, same as 0.2.2: map tiles
stay beige *in the sandbox only* — the sandbox egress proxy
MITMs TLS with its own CA, which curl trusts but rustls-webpki
does not, so the app's reqwest fetches fail there (the Ramus
0.2.2 screenshots show real tiles on a device); and xdotool's
synthetic key events are ignored by the winit backend with no
window manager running, so typing could not be exercised on
desktop — live typing + suggestions need the Ramus run. A new
desktop-only helper exists for the visual check:
`QUESTDROP_DESKTOP_SIZE=480x900` opens the window at phone
size (never set on Android).

## v0.2.2 — map-first redesign, own codes, search fixes (Dec 10, 2026)

Version 0.2.2, code 6. Same native Slint stack — no WebView, no
HTML, no CSS, no Dioxus, no Tauri — and it fixes everything the
thorough Ramus test of v0.2.1 found (session
`49f844c6-6d44-4089-beb8-1f2f0a42dc2c`, Dec 9, 2026: launch,
theme, presets, typing, share, pairing and DONE all PASS, zero
FATAL, storage fix proven live) **plus** the two bugs Yaro
verified on his real phone. **Live launch is still to be
re-verified on Ramus** — this version was verified statically
(`cargo test` 34 passed, `apksigner`, `aapt2`, symbol checks)
and visually on a desktop Xvfb run (see below), but no Ramus
session ran in this turn.

**Priority 1 — the map is the star (was the blocking fail):**
in 0.2.1 the map was buried below SHARE QUEST, scrolling
stopped, and only ~20px of tiles were visible. In 0.2.2 the map
is the first thing in the creator: full-width, **420px tall**,
visible without scrolling, with its controls and DROP PIN HERE
above it and the location search right under it. The layout
order follows the website's spirit (map prominent, form below
it) with our own original code and design — no site code, CSS
or assets were copied.
**Tap-anywhere pinning:** tapping anywhere on the map drops a
manual pin at that exact spot — the tap fraction becomes a real
lat/lon in Rust (`latlon_from_map_fraction()` in `src/map.rs`,
Web-Mercator world pixels over the 3x3 tile grid), the pin is
drawn at the tap spot, and the label reverse-geocodes (falling
back to coordinates when geocoding fails). DROP PIN HERE still
works as the centre-pin secondary. Pan/zoom move the pin's
drawn position with the map (`map_fraction_from_latlon()`), so
it stays on the right place. The map grading is stronger now
(65% desaturation, 45% lift toward pale warm-grey in
`src/tiles.rs`) so it reads as a stylised Vice City-style
street map, not a generic normal map. Tiles are still keyless
`tile.openstreetmap.org` only — no Carto, no API key. A pink
target ring marks the centre while no pin is set yet.

**Priority 2 — search (user-verified on his real phone):**
typing in "Search for a place..." drew over the hint ("Seag"
over "Search for a place...") and no place list appeared at
all. Two fixes: the hint is now drawn *under* the TextInput in
the tree and hides on focus as well as when the field has text
(`visible: value == "" && !ti.has-focus` in `Field`, and the
same for the details field), so typed text can never overlap
it. And as you type (3+ characters) a live suggestion list
appears under the field (Nominatim results, keystroke-guarded
and stale-result-checked in `src/bridge.rs`); tapping one pins
that exact place. **Search now sets the pin, not just the
label** — in 0.2.1 searching "Miami Beach" showed "Pinned:
Miami Beach" and SHARE still failed with "Pick a location
first". The search-to-pin path is now one tested helper,
`apply_place_to_state()` (`bridge::tests::
search_result_sets_the_pin_not_just_the_label`), used by both
SEARCH and suggestion taps.

**Priority 3 — our own pairing codes:** Yaro clarified Quest
Drop is his own app, completely different, NOT cross-compatible
with the website — so the codes are now **`DROP-AAAA-AAAA-
AAAA`** (3 groups of 4, 12 characters), not the website's
`QD-` shape. `src/room.rs` generates, formats and validates
only the DROP- format, COMING BACK accepts only it, and the
tests prove website-style `QD-` codes are rejected
(`website_style_codes_are_rejected`). The end-to-end flow that
passed in 0.2.1 (share → code → leave → COMING BACK → room,
names, quests and DONE state restored) is unchanged, and
rejoining now also centres the map on the room's first pinned
quest.

**Priority 4 — creator credit + small bugs:**
"Created by RaggedyBlueBox" is now visible in the app itself —
start-screen footer and creator footer (it was only in the
code, LICENSE, Cargo.toml and README before). **Avatar on
rejoin** is fixed: after COMING BACK it shows the restored
sender's initial ("T"), not "?", via `avatar_initial_for()`
(used on typing and on rejoin, tested). **The white mark on
the "Q" of QUEST DROP** was the Android status-bar clock
drawing over the header — the header now has a 34px top inset
(104px tall) so the title sits below the status bar.
**Untested 0.2.1 items, now covered:** Date night preset is
covered by the all-presets wiring test, Undo by the done-toggle
tests, and Delete by a new tested helper
(`Room::delete_mission()` in `src/models.rs`, used by the
bridge delete handler). Rotation / foldable two-pane layout is
unchanged (Flexbox wrap + `configChanges`, draft survives
folding) and still needs a live Ramus check.

**Desktop visual check (Xvfb, 480x900):** start screen is
clean with the credit visible and no title overlap
(`desktop-0.2.2-start.png`); the creator shows the big map at
the top with controls, DROP PIN HERE and the centre target ring
(`desktop-0.2.2-creator-top.png`); tapping the map drops the
gift pin at the tap spot with a "Pin dropped." toast
(`desktop-0.2.2-tap-pin.png`); scrolling reaches the search,
form and presets, and tapping Coffee fills "Get her coffee"
with a toast (`desktop-0.2.2-scrolled.png`,
`desktop-0.2.2-preset2.png`). Two honest limits of the desktop
check: map tiles stay beige *in the sandbox only* — the
sandbox egress proxy MITMs TLS with its own CA, which
curl trusts but rustls-webpki does not
(`InvalidCertificate(UnknownIssuer)`), so the app's reqwest
fetches fail there; on a real device tiles render (the Ramus
0.2.1 screenshots show real tiles), and the tile fetch + grading
are unit-tested. And xdotool's synthetic key events are ignored
by the winit backend with no window manager running, so typing
could not be exercised on desktop at all — the hint-hide binding
is compile-verified, and live typing + suggestions need the
Ramus run.

## v0.2.1 — bug fixes + polish + fonts + done/progress (Dec 10, 2026)

Version 0.2.1, code 5. Built with the same native Slint stack as
0.2.0 — no WebView, no HTML, no CSS, no Dioxus, no Tauri — and
fixes **all 8 bugs the Ramus online test found in v0.2.0**
(session `4dfbf1ca-1d69-49b6-bd03-b773d1cd3932`, Dec 9, 2026),
plus a full bug sweep, a fonts pass, and two new features.
**Live launch is still to be re-verified on Ramus** — this
version was verified statically (`cargo test`, `apksigner`,
`aapt2`, symbol checks) and visually on a desktop Xvfb run
(see below), but no Ramus session ran in this turn.

**The 8 Ramus bugs, and the fixes:**

1. **Preset pills did not work** — tapping Flowers / Coffee left
   Quest + Details empty. Root cause was in the UI: the pill
   label overflowed its rectangle (FlexboxLayout shrank pills
   to fit a row), so the visible label sat outside the
   TouchArea and taps on the label missed. Fix: every pill now
   has an explicit width (`preset-widths` / `type-widths` /
   `reward-widths` in `ui/app.slint`), the TouchArea fills the
   whole pill, and the Rust side routes taps through
   `preset_form_values()` (`src/presets.rs`) so the callback
   sets quest title, details, type and reward together. A test
   (`preset_form_values_wiring`) covers the wiring, not just
   the preset data.
2. **Map tiles needed an API key** — every CartoDB Positron tile
   read "API KEY REQUIRED". Fix: the tile source is now
   `tile.openstreetmap.org` only (`src/map.rs`), still colour-
   graded in Rust to muted pastel, with no key anywhere. A live
   tile fetch was verified by curl (HTTP 200, real 10,245-byte
   PNG) and a test (`tile_url_is_keyless_osm`) asserts the URL
   has no Carto host, no `apikey`, and no query string.
   Attribution is now "(c) OpenStreetMap contributors" only.
3. **Map controls unreachable** — scrolling stopped before
   DROP PIN / zoom / pan, and tapping the map-centre gift did
   nothing. Fix: zoom (+/-), pan (^ v < >) and DROP PIN HERE
   now sit **above** the map in a fixed bar, the map is 320px
   tall, a TouchArea covers the whole map so tapping it drops
   the pin at the centre, and a bottom spacer lets the creator
   ScrollView reach the end of the page on phones.
4. **Share did nothing visible** — tapping SHARE QUEST with no
   pin showed no toast, no error, no share panel. Fix: the
   share handler now sets a toast on **every** attempt
   (`share_toast_for()` in `src/bridge.rs`: the exact validation
   message, e.g. "Pick a location first: search for a place or
   tap the map.", or "Quest saved and link copied. Send it to
   your partner." on success) **and** a persistent `share-error`
   line under the SHARE QUEST button, so a failure stays visible
   after the toast expires. The toast itself now lasts 6 seconds
   (was 3.5s) and is taller and wrapped so long messages are
   not clipped.
5. **Glyphs were tofu boxes** — most Type icons and all Reward
   hearts rendered as empty boxes. Fix: **every** icon and heart
   is now a drawn Slint shape — `TypeIcon` (bill with "$",
   triangle, car, bag, plate, heart, diamond, house) and
   `HeartIcon` (a Slint `Path`), both in `ui/app.slint` — and
   all remaining unicode glyphs were removed from UI strings
   ("←" to "<", arrows to "^" / "v" / "<" / ">", "−" to "-",
   "…" to "...", "—" to "-"). The build script fails if a tofu
   glyph appears in a visible UI string. Two Rust toasts were
   also de-dashed for the same reason.
6. **"0.2.0" overlapped the "QUEST DROP" title** — the version
   text was part of the same layout column as the title. Fix:
   the header is now a HorizontalLayout with title + tagline
   on the left and the version ("v0.2.1") in its own
   right-aligned, vertically centred column, plus a pink accent
   bar under the header.
7. **Preset pills cramped** — label text touched / overflowed
   pill edges. Fix: explicit per-label pill widths with
   generous padding and `flex-wrap: wrap`, `alignment: start`
   on the pill rows (same fix as Bug 1).
8. **SEARCH button text overflowed** — Fix: the SEARCH button
   is a fixed 112px-wide `ActionButton`, centred vertically
   against the 52px field.

**Fonts (the "broken fonts" pass):** Inter is now **bundled in
the APK** — `ui/Inter.ttf` (variable font, SIL OFL 1.1, source
google/fonts, notice in `ui/Inter-LICENSE.txt`), imported in
`ui/app.slint` and set as `default-font-family: "Inter"` on the
window, with weights 400 / 600 / 700 / 800 for body, labels,
buttons and headings. The generated Slint code registers the
font from the embedded resource at startup
(`register_font_from_memory`), so headings and body text render
the same on every device instead of relying on the device
default font. No emoji anywhere in the UI.

**Beauty:** premium game-menu polish throughout — pink
gradient primary buttons with pressed states, a cinematic start
hero (gift mark + heart badge + tagline "Drop a pin. Send a
quest. Earn the hearts."), pink accent bar under the header,
mission cards with a pink (or teal, when done) accent bar on
the left edge, rounded cards, generous 16px section spacing,
and a clean integrated photo card. Verified visually on a
desktop Xvfb run at 480x900 (start + creator screens): the
header, hero, pills, drawn icons and hearts all render as
intended. One layout defect was caught and fixed by that
visual check — a HorizontalLayout inside the pills was
stacking the type icon above its label and clipping the label,
so pills now place icon / label / hearts with explicit
absolute positioning.

**New features:**

- **Mark a quest DONE** — every sent-quest card has a Done /
  Undo button (`toggle-done` callback, `Room::toggle_done` in
  `src/models.rs`). A done quest earns its reward hearts and
  shows a teal DONE badge instead of the pink SENT badge.
- **Progress view** — a progress card above SENT QUESTS shows
  "X of Y done - Z hearts earned" with a pink progress bar
  (`progress-text` / `progress-fraction`, set from Rust).
- **Empty states** — the sent-quests empty state is now a card
  with the gift mark, "No quests sent yet.", and a pointer to
  the quest ideas; the progress card shows "No quests sent
  yet" when the room is empty.
- **Photo** — the path field is now inside a clean photo card
  with the honest copy kept: "Native gallery picking arrives
  in the next update." The photo stays on this device.

**Bug sweep (beyond the 8):** leaving a room no longer leaks
the old draft into the next room (bridge clears room, pin,
banner, share link/code/error, sender, partner, photo, quest
fields, type, reward, location, preset and avatar); a failed
reverse-geocode now falls back to coordinates instead of a
blank location label; opening a share link whose save fails
now toasts the failure but still opens the room in memory.
Rejoin-by-code, share-link encode/decode, delete quest,
location search, rotation/foldable two-pane behaviour were
reviewed in code with no other definite bug found — their live
behaviour is **unverified, needs Ramus**.

**Tests:** `cargo test` — **29 passed, 0 failed, 1 ignored**
(the ignored one is the live OSM tile fetch, run with
`cargo test -- --ignored`). Coverage now includes preset
wiring, keyless tile URL, share validation toast logic
(validation message on every attempt, success message when
complete), done toggle + hearts earned + progress text, old
saved rooms loading as not done, and rejoin round-trip
keeping done state. The build script
(`~/workspace/.tmp-build/build-apk-slint.sh`) gained static
checks for: no WebView/HTML/CSS/JS, bundled Inter import +
default font, no tofu glyphs in visible UI strings, keyless
OSM tile URL only, preset callback present, toast on share,
toggle-done wired, progress view present.

**Kept from 0.2.0:** native Slint, no WebView/HTML/CSS, the
EmojiCompat removal, Rust binary / NativeActivity, the real
pink gift/heart icon, MIT / RaggedyBlueBox, dark navy + pink
theme, storage in the Android app-private data dir, and the
foldable/tablet two-pane layout.

## v0.2.0 — native Slint rewrite (Dec 9, 2026)

**Why Dioxus was dropped:** Dioxus mobile renders the UI in a
WebView, so the app *was* a website in a wrapper — that is exactly
why the CSS failed to load on a real device in the 0.1.2 Ramus
test and the whole UI rendered plain white with default browser
form styling, "nothing like Vice City". The user was right: it is
not supposed to be a website at all. **v0.2.0 is a full native
rewrite — no WebView, no HTML, no CSS, no Dioxus, no Tauri.**
The UI is [Slint](https://slint.dev/) 1.19.1 (Rust + declarative
`.slint`, native rendering via FemtoVG/Skia + OpenGL ES through
`android.app.NativeActivity`), the old Dioxus UI is archived under
`docs/dioxus-legacy/` and is not in the build, and the APK contains
no `.html` / `.css` / `.js` / WebView assets at all (the build
script fails if any appear).

**What changed:**

- **Native UI** (`ui/app.slint`): Start / Rejoin / Creator screens
  with the same content and toasts as before, styled entirely with
  Slint native properties — dark navy `#0b0f1a` background, white
  text, pink `#ff2e7e` accent, small uppercase grey labels, large
  bold headings, rounded cards/buttons, dark navy fields, pink
  filled primary button. `src/bridge.rs` wires every Slint
  callback to the pure Rust core.
- **Native map** (`src/tiles.rs`): a 3×3 tile grid of real map
  tiles fetched in Rust (`reqwest` + `image`), drawn as Slint
  images. Tiles are CartoDB Positron (`light_all`) with an OSM
  fallback, then **colour-graded in Rust to muted pastel**
  (desaturated 55% toward luminance, mixed 35% toward pale warm
  grey) so the map feels Vice City-like instead of a generic
  normal map — no copied Rockstar/GTA map art. Pan/zoom buttons,
  `DROP PIN HERE` at centre, pink gift + heart pin drawn natively,
  reverse-geocode fills the location label. Attribution:
  © OpenStreetMap contributors © CARTO.
- **Storage fixed** (`src/storage.rs`): rooms are now saved under
  the app's Android internal data directory
  (`AndroidApp::internal_data_path()` in `android_main`), which
  fixes the 0.1.2 save failure "Could not save the quest:
  Read-only file system (os error 30)". Desktop fallback is
  `$QUEST_DROP_DATA_DIR` or relative `quest-drop-data` for
  `cargo test`; a unit test covers the Android path.
- **Foldables / tablets:** Slint adaptive layout — single column
  below 600px, two-pane form + map at 840px and up, centred
  max-width on tablets. The manifest keeps
  `resizeableActivity="true"` and the full `configChanges` list,
  so folding does not lose the draft.
- **Site-fidelity pass (Dec 9, 2026):** the creator now follows
  the original site's order exactly — form fields, then SENT
  QUESTS, then SHARE QUEST (full-width pink), then the map below
  it — on phones and, left-to-right, on wide two-pane screens.
  The pin is the original gift mark drawn natively from
  rectangles (pink rounded square, white ribbon cross and bow —
  no emoji, no copied art), primary buttons use a pink gradient
  with a pressed state, and the start screen has a cinematic
  hero card with the same gift emblem on a dark gradient. Field
  hints are drawn as overlay text, because Slint 1.19's base
  `TextInput` has no placeholder property.
- **Photo picker (known limit):** Slint Android has no file
  picker, so v0.2.0 takes the photo as a path field plus a CHOOSE
  PHOTO button that says the native gallery picker arrives in the
  next update. The photo is never uploaded anywhere.

**Kept from 0.1.2:** the pure Rust core unchanged
(`models.rs`, `presets.rs`, `room.rs`, `share.rs`, `map.rs`), the
real pink gift/heart icon (adaptive icon + mipmap PNGs) and dark
splash, MIT / RaggedyBlueBox unchanged. Version 0.2.0, code 4.

**Slint Android proof:** a minimal probe crate with
`slint = "1.19", features = ["backend-android-activity-06"]`
passed `cargo check --target aarch64-linux-android --lib` on
Dec 9, 2026 (5m33s, NDK 27.2; NDK r30 also installed at
`~/Android/sdk/ndk/android-ndk-r30`). Build: the manual script
`~/workspace/.tmp-build/build-apk-slint.sh` (no Gradle — its
client↔daemon TCP loopback IPC is blocked in this sandbox),
cargo builds the Rust cdylib for `arm64-v8a` + `x86_64` and
`ANativeActivity_onCreate` is verified exported on both ABIs.

**Build fixes found on the way:** the manual script
(`~/workspace/.tmp-build/build-apk-slint.sh`) sets `CC_*` /
`CXX_*` / `AR_*` per Android target, because cc-rs (ring via
rustls) ignores the cargo linker env and the NDK only ships
API-suffixed clang names; d8 needs the classes as a jar, not a
bare directory; two SIGPIPE gotchas were fixed the same way
(`llvm-nm | grep -q` and `aapt2 | head` both die under
`set -o pipefail` — dump to a file first, then grep/read the
file); and `styles.xml` now uses the platform Material theme,
because the old AppCompat parent came from the dx-bundled
AndroidX libraries this build no longer has.

**Verification status (superseded by v0.2.1 above):** `cargo
test` passed (**22 tests**) for 0.2.0.
`QuestDrop-0.2.0-debug.apk` (**36 MB**) built Dec 10, 2026:
`apksigner verify` passes (v2 + v3 schemes, 1 signer), `aapt2
dump badging` shows package `com.raggedybluebox.gtamissions`,
version 0.2.0 code 4, minSdk 26, targetSdk 35, label "Quest
Drop"; both `arm64-v8a` and `x86_64` `libgta_missions.so`
export `ANativeActivity_onCreate`; the manifest is a real
`NativeActivity` with `resizeableActivity=true` and the full
`configChanges` list; the APK contains no `.html` / `.css` /
`.js` / WebView / Dioxus assets and no `assets/` directory at
all. The Ramus test of 0.2.0 (session
`4dfbf1ca-1d69-49b6-bd03-b773d1cd3932`) found the 8 bugs that
v0.2.1 fixes — see the v0.2.1 section above.

## v0.1.1 — crash-on-launch fix (Dec 9, 2026)

**What broke in v0.1.0:** the APK shipped the Rust *cdylib*
(`libgta_missions.so`) as `libmain.so`. The cdylib has the JNI
`WryActivity_create` symbols but **no `main` symbol**, and Dioxus
0.7.10's mobile startup (`dioxus-desktop/src/mobile.rs`,
`start_app()` → `tao::android_binding!` → `root()`) does
`dlsym(RTLD_DEFAULT, "main")` and **panics "Failed to find main
symbol"** when it is missing — so the app died the instant it
opened, on any device. Verified with `llvm-nm -D` on both `.so`
files; the dx-built binary *does* export `main`.

**Fix:** v0.1.1 ships the Rust **binary** (`src/main.rs`,
`dioxus::launch(App)`) as `libmain.so` for `arm64-v8a` and
`x86_64`, built with `-C link-arg=-Wl,--export-dynamic` (plus
`-landroid -lOpenSLES -lc++abi`) in `.cargo/config.toml`, because a
plain release binary keeps `main` only in the *static* symbol
table — `dlsym("main")` still fails without `--export-dynamic`.
The manual build script (`~/workspace/.tmp-build/build-apk-manual.sh`)
now fails the build unless `llvm-nm -D` shows both `T main` and
`Java_dev_dioxus_main_WryActivity_create` for each ABI. (One
gotcha fixed in the script: with `set -o pipefail`, `grep -q`
closes the pipe early and `llvm-nm` dies with SIGPIPE, failing the
check even when the symbol exists — use plain `grep` there.)

**Icon:** v0.1.0 showed the stock Android robot because the
dx-generated resources were used. v0.1.1 has a real Quest Drop
icon — original art only, pink `#FF2E7E` background, white gift
box with pink ribbon/bow/heart — as an adaptive icon (vector
foreground + background) and legacy mipmap PNGs at
mdpi/hdpi/xhdpi/xxhdpi/xxxhdpi, plus a matching dark splash
background (`#0B0F1A`). No Rockstar/GTA asset is used anywhere.

**Polish (v0.1.1):** premium game-menu feel with original design
only — dark navy/black + pink gradient, splash-hero start screen
with sublabelled NEW QUEST / COMING BACK actions, mission cards
with pink left border and SENT badge, empty states, toasts, and
pressed-state buttons. No Rockstar/GTA logos, trademarks, artwork,
fonts, or game assets; the unofficial fan-made disclaimer is kept.

**Build notes:** the APK is built by the manual script (no Gradle —
Gradle's client↔daemon TCP loopback IPC is blocked in this
sandbox). Java 17 is Temurin under `~/tools/jdk-17.0.21.1+2`
(the old apt JDK in `/usr/lib/jvm` was lost on a VM restart; the
script now points at the Temurin copy). Release `libmain.so` is
~27 MB (arm64) / ~29 MB (x86_64) stripped — `--export-dynamic`
keeps a large dynamic symbol table, so the APK is 57 MB total.
Size is secondary to launching. Debug-signed (throwaway key in
`~/workspace/.tmp-build/debug.keystore`) — do not publish with it.

**Verification status:** `cargo test` passes (18 tests). Static
checks pass (`apksigner verify`, `aapt2 dump badging`: package
`com.raggedybluebox.gtamissions`, version 0.1.1 code 2, label
"Quest Drop"). **Live launch is NOT yet verified:** the local
emulator cannot run in this VM (no `/dev/kvm`, no vmx/svm; the
Android emulator refuses x86_64 without hardware acceleration),
and the Ramus cloud-emulator trial (`npx ramus-cli trial`, no
account needed) hit a timed-out approval on Dec 9, 2026 — retrying
it needs the user's go-ahead. Do not hand v0.1.1 to the user as
fixed until a live launch (Ramus or a real device) shows the
QUEST DROP start screen.

## v0.1.2 — EmojiCompat startup crash fix (Dec 9, 2026)

**What broke in 0.1.0 AND 0.1.1:** the Ramus cloud-emulator test
(session `fe57dd28-22f9-49a8-ac8f-87a5a01c4ee2`, Dec 9, 2026) showed
both versions crashing identically on launch, *before any Rust code
ran*, with "Quest Drop keeps stopping". Logcat:

> `FATAL EXCEPTION main, java.lang.RuntimeException: Unable to get
> provider androidx.startup.InitializationProvider`, caused by
> `StartupException: java.lang.NoClassDefFoundError: Failed
> resolution of: Landroidx/emoji2/text/EmojiCompatInitializer$1`,
> caused by `ClassNotFoundException:
> androidx.emoji2.text.EmojiCompatInitializer$1`.

Root cause: `EmojiCompatInitializer$1` implements
`androidx/lifecycle/DefaultLifecycleObserver`, and that interface
is missing from the APK dex — it lives in
`lifecycle-common-java8`, which the manual Maven resolver's
42-artifact closure never downloaded (`lifecycle-common-2.3.1.jar`
is present but does not contain it). So the 0.1.1 `main`-symbol
fix was real but never got reached: the app died in the Android
startup provider, one step earlier.

**Fix:** `EmojiCompatInitializer` is removed from the
`androidx.startup.InitializationProvider` in the manual manifest
(`~/workspace/.tmp-build/build-apk-manual.sh`, section 2).
Quest Drop / Dioxus / Wry does not use EmojiCompat at all, so
nothing is lost. A full missing-type scan of the 0.1.1 dex proved
removal is sufficient: only 3 non-framework types were missing,
and `DefaultLifecycleObserver` is referenced by exactly one class
(`EmojiCompatInitializer$1`), emoji flatbuffer `MetadataList` is
only reachable through EmojiCompat metadata loading, and
`sun/misc/SignalHandler` belongs to a kotlinx-coroutines debug
agent that never loads at startup. The other startup initializers
(`ProcessLifecycleInitializer`, `ProfileInstallerInitializer`) and
`FileProvider` reference no missing classes. The build script
(section 10) now re-runs this check on every build — manifest
must not mention `EmojiCompatInitializer`, the startup-chain
classes must be in the dex, and `libmain.so` must export `T main`
and `WryActivity_create` — and fails the build if it regresses.
(The alternative, adding the `lifecycle-common-java8` jar to the
d8 inputs, was not needed and was not done.)

**Kept from 0.1.1:** the Rust binary as `libmain.so` with
`--export-dynamic` (`T main` present), the real pink gift/heart
icon, and the premium game-menu polish. MIT / RaggedyBlueBox
unchanged. Version 0.1.2, code 3.

**Verification status:** `cargo test` passes (18 tests). Static
checks pass (`apksigner verify`, `aapt2 dump badging`: package
`com.raggedybluebox.gtamissions`, version 0.1.2 code 3, plus the
new startup-chain check in the build script). **Live launch is
still to be verified:** no Ramus test was run for 0.1.2 in this
turn, by instruction — a fresh Ramus test is the next step, once
the user approves it.

## Stack (v0.2.2)

- **Slint 1.19.1** (`slint = "1.19"`, feature
  `backend-android-activity-06`) — native Rust UI, declarative
  `.slint`, no WebView, no HTML, no CSS. The UI compiles through
  `slint-build` in `build.rs`. Pinned in `Cargo.toml` (resolved to
  1.19.1 in `Cargo.lock`).
- **serde / serde_json, uuid, chrono, base64, rand** — models,
  storage, share links, pairing codes.
- **reqwest 0.12** (`blocking`, `json`, `rustls-tls`) — Nominatim
  search / reverse-geocode and map-tile fetching.
- **image 0.25** (`png`, `jpeg`) — tile decode + pastel grading.
- Rust 1.100.1, Android targets `aarch64-linux-android` and
  `x86_64-linux-android` (arm64-v8a + x86_64 in the APK).

The Dioxus 0.7 stack (WebView) from v0.1.x is gone — see the
v0.2.0 section above and `docs/dioxus-legacy/` for the archive.

## Build the APK (v0.2.2)

Prerequisites: Rust (rustup), Android targets
`aarch64-linux-android` and `x86_64-linux-android`, Android SDK +
NDK (r30 at `~/Android/sdk/ndk/android-ndk-r30`, r27.2 fallback),
Java 17 (Temurin at `~/tools/jdk-17.0.21.1+2`), and the manual
build script — **no Gradle** (its client↔daemon TCP loopback IPC
is blocked in this sandbox) and no `dx` / Dioxus CLI:

```sh
~/workspace/.tmp-build/build-apk-slint.sh
# output: ~/workspace/gta-missions-app/QuestDrop-0.2.2-debug.apk
```

The script builds the Rust cdylib for both ABIs, verifies
`ANativeActivity_onCreate` is exported on each, links the
NativeActivity manifest + icon resources with `aapt2`, adds a
minimal empty `classes.dex`, aligns and signs with the throwaway
debug keystore, then runs static verification (`apksigner
verify`, `aapt2 dump badging`, and a check that the APK contains
no `.html` / `.css` / `.js` / WebView / Dioxus assets).

Core logic only (no Android toolchain needed):

```sh
cargo test
cargo check --target aarch64-linux-android --lib   # Android check
```

## Current limitations

- v0.2.2 has no server: rooms are local JSON; codes only reopen a
  room on the device that saved it (share links work anywhere).
- Photo is stored as a local path only; there is no upload, sync,
  or cloud backup. Slint Android has no native gallery picker yet,
  so v0.2.2 takes the photo path as a field (see the v0.2.1
  section above).
- The map is tap-anywhere since v0.2.2: tap anywhere to drop a
  pin, or pan/zoom and use `DROP PIN HERE` for the centre. Drag-
  to-pan is not in yet — panning is via the arrow buttons.
- Copying a link uses the on-screen link field (long-press to copy)
  in v0.2.2; there is no native clipboard call yet.
- Nominatim / OSM tile use follows their usage policies; heavy or
  bulk use needs a self-hosted tile / geocoding service.

## License

MIT — see [LICENSE](LICENSE).
