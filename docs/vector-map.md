# Vector map — route decision and design (v0.3.29, Dec 12, 2026)

Yaro's call, Dec 12, 2026, 6:01 PM MST: "Just do whatever it
takes to reach the goal. No easy shortcuts or deviations. From
the course" — go straight vector, no raster-remap fallback.
Goal: crisp Vice City map, day + night toggle (night lead),
street names readable (the deciding factor), highest resolution
possible, smooth, antialiased.

## Both serious routes were spiked

### (a) MapLibre Native Android MapView embedded

Proof-of-life spike (manual aapt2/d8 pipeline, no Gradle):

- `org.maplibre.gl:android-sdk-opengl:13.8.0` (OpenGL variant:
  matches Slint's Skia/GL, no Vulkan device filter). AAR
  15.9 MB, `libmaplibre.so` arm64 11.07 MB, classes.jar 814 KB,
  74 res files, minSdk 23. No AppCompat needed; MapView works
  in a plain/NativeActivity.
- Closure: 44 artifacts (geojson, gestures, kotlin-stdlib,
  fragment, okhttp, coroutines, gson, okio...). The existing
  Maven resolver is first-wins on versions and would need
  newest-wins before shipping.
- Manual packaging proven: aapt2 compile/link with `-R`
  overlays + `--extra-packages` (24 library R.java), javac of a
  NativeActivity stub creating a texture-mode MapView under a
  translucent surface, d8 after pruning 6 duplicate Kotlin
  multiplatform root jars → single dex 7.96 MB. Signed spike
  APK 25.7 MB.
- APK growth: about +25.5 MB → ~65 MB total.
- The one unproven piece: compositing a MapView under a
  translucent Slint surface (holder TRANSLUCENT +
  setZOrderOnTop, transparent AppWindow background on the map
  screen). Evidence says it should work (Skia clears with the
  window background including alpha and requests a
  transparency-capable GL config), but only a device test can
  prove it — the sandbox emulator cannot boot (no KVM).
  Gestures would route raw MotionEvents via JNI to
  `mapView.dispatchTouchEvent`; pins as GeoJSON layers;
  day/night via bundled style JSON.
- Effort: 3–5 builds, build 1 is the compositing go/no-go.

Verdict: feasible and the best end state for label placement
and continuous camera, but the highest integration risk and
+25 MB, with the core question unanswerable without a device
round first.

### (b) On-device vector-to-raster renderer in Rust (chosen)

- Hand-rolled, bounds-checked MVT (protobuf) decoder in
  `src/vector.rs`: water, landcover/landuse, park, building,
  aeroway, transportation + names, place, poi, water names,
  boundaries. No new heavy dependency: tiny-skia (AA fills/
  strokes), ab_glyph (Inter glyph outlines), flate2 — all
  already in the tree as Slint transitives.
- Source: OpenFreeMap vector tiles (free, keyless, commercial
  use OK). TileJSON at `https://tiles.openfreemap.org/planet`
  discovers the dated tile template; discovery is cached on
  disk and refreshed at most daily, with a built-in fallback
  template. Unique User-Agent `QuestDrop/0.3.29
  (RaggedyBlueBox)`. Attribution on the map, always visible:
  OpenFreeMap © OpenMapTiles, data © OpenStreetMap.
- Respectful caching: ambient cache of viewed source tiles
  only (`cache/vector/<z>/<x>/<y>.pbf`), LRU by mtime, caps
  1600 files / 48 MB (inside OpenFreeMap's offline guidance),
  last-view tiles pinned, max 4 parallel fetches, parsed-tile
  LRU in memory. No bulk download, no prefetch of unviewed
  areas beyond the existing one-ring/zoom±1 warm-up.
- Rendering: each display cell renders at 512 px with a
  full-cell margin canvas (v0.3.30; half a cell clipped
  names at seams on the Ramus 0.3.29 test), cropped, from
  the merged 3x3 source tiles around the cell so edge
  labels see identical data on both sides. Label ranking is
  deterministic by global position and same-name dedupe is
  local (0.6 cell widths), so neighbours agree on every
  seam-crossing name. Style sizes are in logical px scaled by
  px-per-logical, so labels are native size at every density,
  never bitmap-scaled. Road hierarchy with glow/casing/fill,
  minor roads first; water with coastline edge; buildings from
  zoom 13; dashed boundaries at low zoom.
- Labels: place names first, then water, then road names
  rotated along their longest segment (fit rule: segment at
  least 0.62× text width), POI labels from zoom 16 for a
  limited class set. Collision by priority AABB, same-name
  dedupe across the expanded view, halo stroke + glyph-outline
  fill in Inter. Street-name readability is the deciding
  factor and drove the sizes/halos.
- Day + night: both styles built from the approved samples;
  night is the first-run default (Yaro's lead favourite), the
  three-dots menu row `MAP: NIGHT` / `MAP: DAY` switches, and
  the choice is remembered (`cache/map-theme.txt`).
- Everything else preserved: existing grid/pan/pinch/double-
  tap/clean-tap pins, multi-pin sessions, live links, search,
  bottom sheet. Tile failure shows the themed land-colour
  blank + the existing honest failure state; no loading UI,
  no blank holes (parent-cell placeholder while rendering).

Why this route now: it ships in one build on the proven grid,
keeps the APK size, keeps gestures/pins exactly as verified,
and the label crispness matches the vector prototype samples.
MapLibre remains the documented next step if label placement
or camera smoothness on a real phone is not good enough —
its spike evidence above is the starting point, not a redo.

## v0.3.33 — real-phone smoothness verdict round

Yaro's phone after 0.3.32: still super jittery, loading
super slow, pinch randomly dropping pins, zoom must feel
like smoothing in/out of a photo. Measured on desktop
release with a real Miami z14 tile: ~89-93ms per rendered
cell on this VM — a 40-cell grid is seconds of CPU on a
phone, so cold load and zoom refine were render-bound, not
network-bound. 0.3.33 attacks every layer: OS-level
multi-touch hook in the vendored backend (second finger
poisons all pin paths before Slint dispatch, 700ms
suppression after staggered lift); rendered-cell disk
cache (relaunch/revisit serves exact pixels, no re-render);
batched renderer draw calls (fills/buildings/water/roads
grouped into combined paths); opt-level 3 (was size-
optimised "s"); HTTP/2 tile fetches; TileJSON discovery off
the critical path; incremental tile-model row updates (was
full VecModel replacement per pan commit); frame-budgeted
cell application (max 6/frame) with layer B held until
complete and swapped in one aligned frame, no crossfade
ghosting; pan commit threshold 0.95 tile.

Architecture judgement against the photo-zoom standard:
the cell grid can scale as one layer under the fingers, but
refine is still CPU rasterisation of ~40 cells, so it will
never be a true continuous GPU camera. The MapLibre
compositing proof ran on device in parallel and the verdict
is GO: MapLibre MapView under a real translucent Slint
surface on Ramus, Vice City night style, Slint pill/sheet
above, tap-to-pin, pan, scripted continuous fractional
zoom median 16ms frames p95 33ms (OpenGL, emulator), no
tile holes. Remaining unproven piece: pinch forwarding
through the vendored backend fork (Ramus is single-finger;
design contained). Vulkan variant recommended (OpenGL
labels broken on emulator, maplibre-native#3648). Size:
both-ABI ~49MB, arm64-only release ~35MB. Estimated 3
builds to integrate. Embedding MapLibre is the end-state
route for photo-smooth zoom; this renderer is the fallback
until then. Full proof report in the spike workspace.

## Honest limits

- OpenFreeMap vector tiles stop at zoom 14. Above that we
  overzoom: geometry and labels stay crisp, but no new street
  detail appears beyond the z14 data. Building detail is
  sparse at z14; house numbers are omitted deliberately.
- Label placement is simpler than MapLibre's: no curved road
  labels, collision is AABB-based, a same-name repeat can
  still appear at cell seams in dense areas.
- POI labels are limited (zoom ≥ 16, small class set, dot +
  name, no icons).
- Cell rendering is CPU work on worker threads; pan/pinch
  reuse rendered cells, but a cold area fills in cell by cell
  over the placeholder. Real-phone smoothness, pinch feel,
  and style judgement are Yaro's call on his phone.
- No SLA on the public OpenFreeMap instance; the ambient
  cache covers viewed areas offline, unviewed areas need
  network.

Unofficial fan-made app. Not affiliated with, endorsed by, or
sponsored by Rockstar Games or Take-Two Interactive. Map data:
OpenFreeMap © OpenMapTiles, data © OpenStreetMap contributors.

## v0.3.34 — MapLibre arc integrated (Dec 13, 2026)

Yaro approved: "Yes, MapLibre arc, whatever it takes."
Android ships MapLibre Native Vulkan 13.8.0 MapView under
the translucent Slint NativeActivity surface (proof GO:
median 16ms continuous-zoom frames on Ramus). Bundled
vice-night.json / vice-day.json (original recolor of the
OpenFreeMap liberty structure, same source/glyphs/sprite,
attribution pill in Slint always visible). Rust/Slint owns
UI, sessions, live links, search, sheet, and gesture
classification: one touch, one tap = pin; the vendored
backend multi-touch hook poisons pin paths on second
finger before dispatch. Single-pointer gestures forward
as synthesized MotionEvents (native pan/fling/double-tap);
pinch (Slint scale + centre) and one-finger double-tap-
drag drive MapLibre zoomBy continuously, anchored.
Pins are GeoJSON circle+label layers (type colours,
numbered, done dimmed, draft pink). Camera polls back
into Rust state for search/share/last-view. Ambient cache
50MB cap, viewed tiles only. CPU cell renderer remains
desktop/fallback; refresh_tiles is a no-op on Android.
APK both-ABI ~32.5MB deflated, dex ~7.9MB.
Next step if pinch feel demands native detectors: raw
multi-pointer forwarding in the vendored backend
(change 5, designed + compile-verified in the spike
workspace PLAN.md) with band/exclusion claim geometry.
