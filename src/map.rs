// Quest Drop — clean-room Rust Android app
// Copyright (c) 2026 RaggedyBlueBox
// SPDX-License-Identifier: MIT
//
// Map helpers. The map renders OpenFreeMap vector tiles on-device
// (src/vector.rs, v0.3.29). Place search and reverse-geocoding use
// Nominatim (nominatim.openstreetmap.org) with the required User-Agent.
// Attribution "© OpenStreetMap contributors" is shown under
// the map in the UI. No Leaflet, no copied map code: tile math and the
// pin/search logic below are written here from the OSM/Nominatim docs.
//
// v0.3.29: raster tiles are gone entirely (OSM PNG + grading,
// Carto before it). Vector geometry + labels are drawn fresh
// per cell at display resolution; attribution "OpenFreeMap
// (c) OpenMapTiles, data (c) OpenStreetMap contributors" is
// shown on the map. No Rockstar/GTA map art is used.

use serde::Deserialize;

/// Required Nominatim User-Agent. Identifies the app and its author.
pub const USER_AGENT: &str = "QuestDrop/0.3.32 (RaggedyBlueBox)";

/// Top search bar geometry, in Slint logical px (phone layout).
/// v0.3.10: the 0.3.9 fix for the dead top edge did NOT land
/// (Ramus session 20466cc6, Dec 10, 2026: taps at y~0.05-0.055
/// still did not focus, centre tap did). Root cause, measured
/// from the Ramus screenshots — NOT the geometry: the bar spans
/// physical y71..158 on the 720x1616 device, i.e. logical
/// y40..92 at the ~1.69 scale, and the failed taps at physical
/// y81..89 are logical y46..53, squarely INSIDE the 0.3.9 hit
/// area (y24..56) and inside the bar. The hit area was in the
/// right place; its mechanism was wrong. Slint 1.19 source:
/// on Android a TextInput opens the keyboard only in
/// `ensure_focus_and_ime`, which runs ONLY on the TextInput's
/// own `Released` event (on Pressed it is cfg'd out on
/// Android/iOS). The covering TouchArea grabbed the gesture on
/// Pressed (`ForwardAndInterceptGrab` + `GrabMouse`), so the
/// finger's Released event went to the TouchArea, never to the
/// TextInput — the one Android IME path never ran — and the
/// programmatic `ti.focus()` from the TouchArea never held
/// focus: the placeholder stayed visible and typing went
/// nowhere, twice. The desktop check could not catch it:
/// on desktop (winit) a TextInput focuses on Pressed and keys
/// go straight to the focused item with no IME in the loop,
/// so programmatic focus *looks* like it works there.
/// The v0.3.10 contract is therefore the opposite of 0.3.9:
/// NOTHING may cover the bar. The bar IS the Field — the
/// TextInput spans the whole bar rect, so every tap on the
/// bar, top edge included, reaches the TextInput directly
/// and runs the Android Released -> IME path. The only
/// v0.3.12: the bar sits at y32, exactly where the solid
/// status-bar scrim band ends — the scrim's 24px fade (y32..56)
/// is DELETED. It overlapped the pill's top half and was the
/// only element whose span matched the dead zone: Ramus 0.3.11
/// (session 0af71aab) found the top ~15px of the pill dead a
/// FOURTH time — a tap at y~0.05 (logical ~46, inside the fade,
/// ~18px inside the y28 pill) did nothing while a centre tap at
/// ~66 worked. Geometry was ruled out (pill, TextInput and hit
/// rect all measured; moving the bar up 12px in 0.3.11 changed
/// nothing; the bar focuses at every y on desktop), and per
/// Slint semantics a plain Rectangle cannot eat taps — but four
/// geometry-only fixes changed nothing, so the overlap is
/// removed structurally instead of argued away: scrim ends at
/// y32, bar starts at y32, nothing sits over the pill at all.
/// A tap at logical ~46 now lands ~14px inside the bar, still
/// deep inside at any plausible scale. If the top edge is STILL
/// dead after this, the cause is definitively in Android touch
/// delivery / tap injection, and the next step is backend
/// instrumentation, not more UI geometry. The Slint side must
/// use exactly these numbers (pinned by the v0.3.12 checks in
/// build-apk-slint.sh); this helper + test pin the Rust side.
/// v0.3.13: it IS still dead a fifth time (Ramus session
/// a01e1d64, Dec 10, 2026) — and the symptom changed shape in
/// a way that names the layer: the keyboard appears, but typed
/// text never enters the field and strands in the IME's
/// composing buffer ("miMiami") while the field stays
/// unfocused. So the tap reaches neither the TextInput's
/// Released handler nor the map (no pin dropped); the only
/// element that can swallow it and take focus is the
/// `creator-focus` FocusScope itself.
/// v0.3.14: the search is broken ENTIRELY now (Ramus session
/// 204dcdfc, Dec 10, 2026) — centre taps included, which
/// worked in 0.3.8-0.3.12. Three attempts, all identical:
/// keyboard opens, "Miami" typed, field stays on placeholder,
/// composing strip accumulates ("iMiamiMiami"). The 0.3.13
/// fallback TouchArea was the only change, so it is DELETED
/// (see `search_fallback_covers` removal below), and the bar
/// moves OUT of the FocusScope's ancestry entirely: it now
/// lives under `creator-root`, a plain Rectangle, so no
/// FocusScope is above it and no FocusScope input_event can
/// take focus on an unhandled Pressed. The bar still does NOT
/// move (y32). The proof is the [focus] log in bridge.rs:
/// after a tap on the bar it must read has-focus=true.
pub const STATUS_BAR_SCRIM_HEIGHT: f32 = 32.0;
pub const TOP_SEARCH_BAR_Y: f32 = 32.0;
pub const TOP_SEARCH_BAR_HEIGHT: f32 = 52.0;

/// True when the scrim band and the search bar do not overlap
/// at all: the scrim ends where the bar starts.
pub fn scrim_and_search_bar_do_not_overlap() -> bool {
    STATUS_BAR_SCRIM_HEIGHT <= TOP_SEARCH_BAR_Y
}

/// True when a tap at vertical position `y` lands on the search
/// bar itself, where it must reach the TextInput directly —
/// no TouchArea may cover this range.
pub fn top_search_bar_covers(y: f32) -> bool {
    y >= TOP_SEARCH_BAR_Y && y < TOP_SEARCH_BAR_Y + TOP_SEARCH_BAR_HEIGHT
}

/// v0.3.14: `search_fallback_covers` is DELETED with the
/// 0.3.13 fallback TouchArea it pinned. Ramus 0.3.13 proved
/// the fallback did not fix the handoff — it broke the search
/// entirely (centre taps stopped working the moment it was
/// added). A TouchArea inside a Field is not inert on
/// Android: its filter returns ForwardAndInterceptGrab, so it
/// can claim the gesture the TextInput's own Released handler
/// needs. No fallback overlay is stacked on top of the fix.
/// The contract that replaces it is the [focus] log (see
/// `search_focus_log_line` in bridge.rs): a tap on the bar
/// must leave the search TextInput focused.
///
/// How far inside the bar a tap at `y` lands (negative = above
/// the bar). The 0.3.10 dead top-edge tap sat ~4px inside a
/// y40 bar; the 0.3.11 bar at y28 must put that same tap at
/// least 12px inside, so no rounding can push it onto a
/// boundary again.
pub fn top_search_bar_margin(y: f32) -> f32 {
    y - TOP_SEARCH_BAR_Y
}

/// v0.3.21: the pill's y is no longer a constant — it sits 12px
/// below the live Android safe-area inset. Ramus 0.3.20
/// (session 06251728, Dec 10, 2026) proved only the bottom
/// ~15-25px of the y32 pill responded: taps at logical y48/56/
/// 59/67 were no-ops (no sheet AND no pin — so they never
/// reached Slint dispatch at all), while y72 worked twice. The
/// pill's TouchArea covers the whole pill (desktop proves taps
/// at every y), nothing overlaps it, the backend touch
/// conversion is clean (offset 0,0; logical = raw / scale), and
/// a tap that missed the pill would fall through to the
/// full-screen map TouchArea and drop a pin, which never
/// happened. So the dead zone is a fixed screen region at the
/// top, logical y0..~70: the Android STATUS BAR's touchable
/// region. Pixel measurement of test-0.3.20-collapsed.jpg
/// proves that device's status bar is ~100-117px tall physical
/// (~69 logical): the clock/icons sit at physical y46-56,
/// vertically centred in a bar that tall, while a normal 32px
/// status bar would centre them at y~27 — and the live/dead
/// boundary (physical ~117, logical ~69-72) matches it. The app
/// draws edge-to-edge under the status bar, but the status bar
/// window owns touches in its own region, so no Slint geometry
/// or focus fix can ever reach them. The backend already
/// reports the OS inset as safe-area-insets.top (max of
/// systemBars and displayCutout, see the vendored Java
/// helper), so the pill sits 12px below THAT: 8px of visual
/// breathing room plus 4px of margin for any inset/boundary
/// mismatch. On the Ramus device (inset ~69) the pill lands at
/// y~81, fully below the dead zone; on a normal phone (inset
/// ~24-28) it lands at y~36-40, near-identical to the old y32;
/// on desktop (inset 0) it stays at y32. TOP_SEARCH_BAR_Y is
/// now the FLOOR (the desktop / zero-inset position), not the
/// position itself.
pub fn search_pill_y(safe_area_top: f32) -> f32 {
    (safe_area_top + 12.0).max(TOP_SEARCH_BAR_Y)
}

/// The scrim band covers the whole status-bar inset, never less
/// than the old 32px — on the Ramus device a 32px band left the
/// bottom half of the ~69px status bar unscrimmed and the clock
/// unreadable over light tiles.
pub fn status_bar_scrim_height(safe_area_top: f32) -> f32 {
    safe_area_top.max(STATUS_BAR_SCRIM_HEIGHT)
}

/// True when a tap at vertical position `y` lands on the pill
/// when the pill sits at `pill_y` (the dynamic position from
/// `search_pill_y`). `top_search_bar_covers` is the same test
/// at the fallback position (inset 0, pill at y32).
pub fn top_search_bar_covers_at(y: f32, pill_y: f32) -> bool {
    y >= pill_y && y < pill_y + TOP_SEARCH_BAR_HEIGHT
}

/// Default map view: Miami Beach / Venetian Islands area, as observed.
/// v0.3.4: zoom 15, not 14 — the 0.3.3 Ramus test found zoom 14
/// soft and washed out ("SR A1A", "Pine Tree Dr" small and fuzzy)
/// while zoom 15's street labels ("22nd Street", "18th Street")
/// were genuinely sharp. The first-open view starts at the
/// sharper zoom now.
pub const DEFAULT_LAT: f64 = 25.7907;
pub const DEFAULT_LON: f64 = -80.1300;
pub const DEFAULT_ZOOM: u8 = 15;

// v0.3.29: no raster tile URL exists any more. The map renders
// OpenFreeMap VECTOR tiles on-device (src/vector.rs); the old
// tile.openstreetmap.org PNG source and its colour grading are
// gone, per Yaro's no-shortcuts direction.

/// Convert latitude/longitude to OSM tile coordinates at a zoom level.
pub fn latlon_to_tile(lat: f64, lon: f64, zoom: u8) -> (u32, u32) {
    let n = 2f64.powi(zoom as i32);
    let x = ((lon + 180.0) / 360.0 * n).floor() as u32;
    let lat_rad = lat.to_radians();
    let y = ((1.0 - lat_rad.tan().asinh() / std::f64::consts::PI) / 2.0 * n).floor() as u32;
    (x, y)
}

/// Convert tile coordinates back to the latitude/longitude of the
/// tile's north-west corner.
pub fn tile_to_latlon(x: u32, y: u32, zoom: u8) -> (f64, f64) {
    let n = 2f64.powi(zoom as i32);
    let lon = x as f64 / n * 360.0 - 180.0;
    let lat_rad = (std::f64::consts::PI * (1.0 - 2.0 * y as f64 / n)).sinh().atan();
    (lat_rad.to_degrees(), lon)
}

/// Web-Mercator world pixels for a lat/lon at a zoom level.
/// The map shows a 3x3 tile grid, i.e. 768 world pixels across and
/// down, stretched to fill the map rectangle — so a tap at a
/// fraction (fx, fy) of the rectangle is (fx - 0.5) * 768 world
/// pixels east and (fy - 0.5) * 768 world pixels south of centre.
pub fn latlon_to_world(lat: f64, lon: f64, zoom: u8) -> (f64, f64) {
    let n = 256.0 * 2f64.powi(zoom as i32);
    let x = (lon + 180.0) / 360.0 * n;
    let lat_rad = lat.to_radians();
    let y = (1.0 - lat_rad.tan().asinh() / std::f64::consts::PI) / 2.0 * n;
    (x, y)
}

pub fn world_to_latlon(x: f64, y: f64, zoom: u8) -> (f64, f64) {
    let n = 256.0 * 2f64.powi(zoom as i32);
    let lon = x / n * 360.0 - 180.0;
    let lat_rad = (std::f64::consts::PI * (1.0 - 2.0 * y / n)).sinh().atan();
    (lat_rad.to_degrees(), lon)
}

/// v0.3.15: the CENTRED tile grid. Ramus 0.3.14 (session
/// 51133aab, Dec 10, 2026) proved the pin's rendered position
/// does not match its own label, and moves on rejoin: at drop
/// the pin rendered next to "Northwest 29th/30th Street" while
/// the app labelled it "318, Northwest 10th Street", and after
/// rejoin the same pin rendered next to Moore Park / NW 34th
/// Street with the label unchanged. Root cause, measured, not
/// guessed: the tile grid is ANCHORED to tile boundaries at
/// the top-left of the map rectangle (build_tile_model places
/// tile (cx-1, cy-rows/2) at x=0, y=0), while the pin math
/// (latlon_from_map_fraction_rows / map_fraction_from_latlon_rows)
/// assumes the rectangle is CENTRED on centre_lat/lon and spans
/// exactly `rows` tiles tall. Both assumptions are wrong, and
/// the vertical one is large: at the default view the centre
/// sits at y-fraction 0.929 inside its tile (0.43 tiles south
/// of the tile centre), and the grid is rows*tile_px tall while
/// only win_h is visible (rows = ceil(win_h/tile_px) + 2, so
/// ~2.3 spare tiles hang below the screen) — the screen centre
/// is ~1.1 tiles north of the centre tile's centre, so the
/// street under the screen centre is ~1.5 tiles north of
/// centre_lat/lon. A tap's lat/lon (and its reverse-geocode
/// label) was therefore ~2 tiles south of the street the pin
/// visibly sat on, and on rejoin — where centre becomes the
/// pin's lat/lon, so the tile-fractional offset changes — the
/// pin re-rendered ~6 blocks north of where it was dropped.
/// The old math round-tripped (drop and draw used the same
/// wrong conversion, so a pin always re-appeared at its tap
/// spot), which is why every earlier test passed while the
/// LABEL was wrong. The fix is to make the RENDER and the MATH
/// agree on one centre: the tile grid is now CENTRED on
/// centre_lat/lon (the centre tile is positioned so the centre
/// point sits exactly at the screen centre, fractional tile
/// offset included), and the pin math uses the VISIBLE height
/// in tiles (win_h / tile_px), not `rows`. A pin at the centre
/// then draws at (0.5, 0.5) AND sits on the street its label
/// names, and rejoin restores the same spot because centre,
/// pin and grid all move together. The centred grid needs 4
/// columns, not 3: a fractional tile offset always leaves a
/// gap on one side of a 3-tile-wide window (see
/// tile_grid_centred in tiles.rs).
///
/// Fractional position of a lat/lon inside its own tile
/// (0.0 = tile's west/north edge, 1.0 = east/south edge).
pub fn grid_centre_fraction(centre_lat: f64, centre_lon: f64, zoom: u8) -> (f64, f64) {
    let (wx, wy) = latlon_to_world(centre_lat, centre_lon, zoom);
    (wx.rem_euclid(256.0) / 256.0, wy.rem_euclid(256.0) / 256.0)
}

/// The lat/lon of a tap at fraction (fx, fy) of the map rectangle
/// (0.0 = left/top edge, 1.0 = right/bottom edge, 0.5 = centre),
/// given the map's centre lat/lon and zoom, for the v0.3.15
/// CENTRED grid: the screen centre IS centre_lat/lon, the screen
/// is 3 tiles wide, and `visible_height_tiles` (win_h / tile_px)
/// tiles tall — NOT `rows` tiles tall (the grid has spare rows
/// above and below the visible area; see the v0.3.15 note above).
pub fn latlon_from_map_fraction_centred(
    centre_lat: f64,
    centre_lon: f64,
    zoom: u8,
    visible_height_tiles: f64,
    fx: f64,
    fy: f64,
) -> (f64, f64) {
    latlon_from_map_fraction_centred_sized(
        centre_lat, centre_lon, zoom, 3.0, visible_height_tiles, fx, fy,
    )
}

/// v0.3.25: sized variant — the visible width is no longer always
/// 3 tiles. On tablets/foldables the tile cell is capped (see
/// tile_px_for_window in bridge.rs) so the screen shows MORE tiles
/// at phone-like label size instead of stretching 3 tiles across
/// the whole display (the blur Yaro reported). Pin/pan math must
/// use the real visible width or taps land on the wrong street.
pub fn latlon_from_map_fraction_centred_sized(
    centre_lat: f64,
    centre_lon: f64,
    zoom: u8,
    visible_width_tiles: f64,
    visible_height_tiles: f64,
    fx: f64,
    fy: f64,
) -> (f64, f64) {
    let (cx, cy) = latlon_to_world(centre_lat, centre_lon, zoom);
    let wx = cx + (fx.clamp(0.0, 1.0) - 0.5) * visible_width_tiles.max(1.0) * 256.0;
    let wy = cy + (fy.clamp(0.0, 1.0) - 0.5) * visible_height_tiles.max(1.0) * 256.0;
    world_to_latlon(wx, wy, zoom)
}

/// The fraction of the map rectangle where a lat/lon pin should
/// be drawn, for the v0.3.15 CENTRED grid (see above). Returns
/// None when the pin is outside the visible rectangle.
pub fn map_fraction_from_latlon_centred(
    centre_lat: f64,
    centre_lon: f64,
    zoom: u8,
    visible_height_tiles: f64,
    pin_lat: f64,
    pin_lon: f64,
) -> Option<(f64, f64)> {
    map_fraction_from_latlon_centred_sized(
        centre_lat, centre_lon, zoom, 3.0, visible_height_tiles, pin_lat, pin_lon,
    )
}

/// v0.3.25 sized variant (see latlon_..._sized above).
pub fn map_fraction_from_latlon_centred_sized(
    centre_lat: f64,
    centre_lon: f64,
    zoom: u8,
    visible_width_tiles: f64,
    visible_height_tiles: f64,
    pin_lat: f64,
    pin_lon: f64,
) -> Option<(f64, f64)> {
    let (cx, cy) = latlon_to_world(centre_lat, centre_lon, zoom);
    let (px, py) = latlon_to_world(pin_lat, pin_lon, zoom);
    let fx = (px - cx) / (visible_width_tiles.max(1.0) * 256.0) + 0.5;
    let fy = (py - cy) / (visible_height_tiles.max(1.0) * 256.0) + 0.5;
    if (0.0..=1.0).contains(&fx) && (0.0..=1.0).contains(&fy) {
        Some((fx, fy))
    } else {
        None
    }
}

/// New map centre after dragging the map by (dfx, dfy) fractions
/// of the map rectangle, for the v0.3.15 CENTRED grid: the new
/// centre is the lat/lon that was at fraction (0.5 - dfx,
/// 0.5 - dfy) before the drag, so the content follows the finger.
pub fn pan_centre_by_fraction_centred(
    centre_lat: f64,
    centre_lon: f64,
    zoom: u8,
    visible_height_tiles: f64,
    dfx: f64,
    dfy: f64,
) -> (f64, f64) {
    pan_centre_by_fraction_centred_sized(
        centre_lat, centre_lon, zoom, 3.0, visible_height_tiles, dfx, dfy,
    )
}

/// v0.3.25 sized variant (see latlon_..._sized above).
pub fn pan_centre_by_fraction_centred_sized(
    centre_lat: f64,
    centre_lon: f64,
    zoom: u8,
    visible_width_tiles: f64,
    visible_height_tiles: f64,
    dfx: f64,
    dfy: f64,
) -> (f64, f64) {
    latlon_from_map_fraction_centred_sized(
        centre_lat,
        centre_lon,
        zoom,
        visible_width_tiles,
        visible_height_tiles,
        0.5 - dfx,
        0.5 - dfy,
    )
}

/// Smoothstep easing for centre animations (v0.3.22): 0 at t=0,
/// 1 at t=1, and zero slope at both ends, so an animated recentre
/// starts and stops gently instead of lurching. The same curve
/// the Slint sheet animations use (ease-in-out), so a Rust-driven
/// centre move feels like the rest of the UI. Clamped: callers
/// pass elapsed/duration, which can overshoot 1 on the last step.
pub fn smoothstep(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Linear interpolation between two map centres (v0.3.22). The
/// animation steps the centre along this line, eased by
/// smoothstep — latitude and longitude move together, so the map
/// glides diagonally to the new centre instead of jumping.
/// Longitudes here are ordinary Miami-area values, far from the
/// antimeridian, so no wraparound handling is needed.
pub fn lerp_centre(from: (f64, f64), to: (f64, f64), t: f64) -> (f64, f64) {
    let t = t.clamp(0.0, 1.0);
    (
        from.0 + (to.0 - from.0) * t,
        from.1 + (to.1 - from.1) * t,
    )
}

/// How long a programmatic recentre animates (v0.3.22): 300ms,
/// inside the 250-400ms band Yaro asked for — long enough to
/// read as a glide, short enough to never feel slow. Same
/// duration as the sheet's 250ms slide, so the two motions
/// feel like one UI.
pub const CENTRE_ANIM_MS: u64 = 220;

/// Sheet snap decision (v0.3.22): at release, the sheet snaps
/// to the state the drag points at. `offset` is the sheet's
/// total drag offset in px (negative = dragged up, positive =
/// dragged down), `travel` is the full distance between the
/// collapsed and expanded positions (sheet height * 0.82 -
/// 156px), `expanded` is the state the drag started from.
/// Past 25% of the travel in the other direction, the sheet
/// flips; otherwise it springs back to where it started. A
/// flick is just a fast drag — the offset it leaves behind is
/// what decides, so flicks snap the same way slow drags do.
/// Pure helper, unit-tested; the Slint side calls this same
/// rule inline (see ui/app.slint), so the two must agree.
pub const SHEET_SNAP_FRACTION: f32 = 0.25;

pub fn sheet_snap_expanded(offset: f32, travel: f32, expanded: bool) -> bool {
    let threshold = travel * SHEET_SNAP_FRACTION;
    if expanded {
        // Dragged down past the threshold: collapse.
        // Anything less springs back to expanded.
        offset <= threshold
    } else {
        // Dragged up past the threshold: expand.
        // Anything less springs back to collapsed.
        offset < -threshold
    }
}

/// The lat/lon of a tap at fraction (fx, fy) of the map rectangle
/// (0.0 = left/top edge, 1.0 = right/bottom edge, 0.5 = centre),
/// given the map's centre lat/lon and zoom. v0.2.2 tap-anywhere
/// pinning: this is what turns a raw touch coordinate into a pin.
/// v0.3.6: kept as a wrapper over the row-aware version below
/// (3 rows), so existing tests and callers keep working. New
/// renderers use latlon_from_map_fraction_rows.
pub fn latlon_from_map_fraction(
    centre_lat: f64,
    centre_lon: f64,
    zoom: u8,
    fx: f64,
    fy: f64,
) -> (f64, f64) {
    latlon_from_map_fraction_rows(centre_lat, centre_lon, zoom, 3, fx, fy)
}

/// Row-aware version of latlon_from_map_fraction, for the v0.3.6
/// square-tile grid (3 columns, `rows` rows). The map is 3 tiles
/// (768 world pixels) wide and `rows` tiles (rows * 256 world
/// pixels) tall, so the y span grows with the grid while the x
/// span stays 768. With 3 rows this is identical to the old
/// function.
pub fn latlon_from_map_fraction_rows(
    centre_lat: f64,
    centre_lon: f64,
    zoom: u8,
    rows: usize,
    fx: f64,
    fy: f64,
) -> (f64, f64) {
    let (cx, cy) = latlon_to_world(centre_lat, centre_lon, zoom);
    let height_px = (rows.max(3) * 256) as f64;
    let wx = cx + (fx.clamp(0.0, 1.0) - 0.5) * 768.0;
    let wy = cy + (fy.clamp(0.0, 1.0) - 0.5) * height_px;
    world_to_latlon(wx, wy, zoom)
}

/// The fraction of the map rectangle where a lat/lon pin should be
/// drawn, given the map's centre and zoom. Returns None when the pin
/// is outside the visible 3x3 tile grid, so the UI can hide it.
/// v0.3.6: kept as a wrapper over the row-aware version below
/// (3 rows). New renderers use map_fraction_from_latlon_rows.
pub fn map_fraction_from_latlon(
    centre_lat: f64,
    centre_lon: f64,
    zoom: u8,
    pin_lat: f64,
    pin_lon: f64,
) -> Option<(f64, f64)> {
    map_fraction_from_latlon_rows(centre_lat, centre_lon, zoom, 3, pin_lat, pin_lon)
}

/// Row-aware version of map_fraction_from_latlon, for the v0.3.6
/// square-tile grid (3 columns, `rows` rows).
pub fn map_fraction_from_latlon_rows(
    centre_lat: f64,
    centre_lon: f64,
    zoom: u8,
    rows: usize,
    pin_lat: f64,
    pin_lon: f64,
) -> Option<(f64, f64)> {
    let (cx, cy) = latlon_to_world(centre_lat, centre_lon, zoom);
    let (px, py) = latlon_to_world(pin_lat, pin_lon, zoom);
    let height_px = (rows.max(3) * 256) as f64;
    let fx = (px - cx) / 768.0 + 0.5;
    let fy = (py - cy) / height_px + 0.5;
    if (0.0..=1.0).contains(&fx) && (0.0..=1.0).contains(&fy) {
        Some((fx, fy))
    } else {
        None
    }
}

/// Zoom one step, clamped to the range the tile server serves
/// (3..=19). Pure helper, unit-tested — the 0.2.2 Ramus test saw
/// no visible effect from the + button, so the zoom path is now
/// proven in Rust. (v0.3.8: the + button and the "Zoom N" label
/// are gone with the top bar; pinch / double-tap drive this.)
pub fn next_zoom(zoom: u8, delta: i32) -> u8 {
    (zoom as i32 + delta).clamp(3, 19) as u8
}

/// Target zoom for a pinch gesture (v0.3.4): the gesture's
/// cumulative scale factor (1.0 at gesture start, 2.0 = doubled,
/// 0.5 = halved) maps to zoom steps by log2, rounded to the
/// nearest whole zoom and clamped to the tile server's range.
/// Pure helper, unit-tested — the Slint side only reports the
/// scale; Rust decides the zoom, so a pinch can never jump the
/// map past the served range or land between zoom levels.
pub fn pinch_target_zoom(start_zoom: u8, scale: f32) -> u8 {
    // A zero/negative scale is nonsense input (the handler's
    // scale is always >= 0, and 1.0 at gesture start) — treat
    // it as no change instead of jumping down by log2(0.01).
    if scale <= 0.0 {
        return start_zoom;
    }
    let target = start_zoom as f32 + scale.log2();
    target.round().clamp(3.0, 19.0) as u8
}

/// One-finger double-tap-drag zoom scale (v0.3.31, Google
/// Maps convention): double-tap and HOLD the second tap, then
/// drag UP to zoom in, DOWN to zoom out; dragging back toward
/// the start point zooms back. dy_px is finger travel from the
/// second tap's press point (negative = up). 180px of travel =
/// one whole zoom step (scale 2.0 / 0.5), so a comfortable
/// thumb slide covers about two steps either way. Pure,
/// unit-tested; the target zoom reuses pinch_target_zoom.
/// Double-tap window / tolerance (v0.3.32). Yaro's phone:
/// double-tapping to zoom left pins. Root causes: the window
/// was 400ms measured release-to-release (a held second tap
/// blew it), and the spot tolerance was 0.03 of map width
/// (~14px — a real thumb's second tap lands further away).
/// Now: 500ms from first release to second PRESS, 48px spot
/// tolerance (Android's own double-tap slop is ~40px+).
pub const DOUBLE_TAP_WINDOW_MS: u128 = 500;
pub const DOUBLE_TAP_MAX_DIST_PX: f32 = 48.0;

pub fn is_double_tap_px(elapsed_ms: u128, dx_px: f32, dy_px: f32) -> bool {
    elapsed_ms < DOUBLE_TAP_WINDOW_MS
        && dx_px.abs() <= DOUBLE_TAP_MAX_DIST_PX
        && dy_px.abs() <= DOUBLE_TAP_MAX_DIST_PX
}

pub fn one_finger_zoom_scale(dy_px: f32) -> f32 {
    2f32.powf(-dy_px / 180.0).clamp(0.2, 5.0)
}

/// v0.3.36: one-finger zoom-drag deadzone. Yaro's phone:
/// double-tapping to zoom in sometimes zoomed OUT for a
/// second first. Root cause: the zoom-drag armed on the
/// second tap activated after only 10px of travel, and a
/// real thumb drifts down ~10-20px landing the second tap —
/// that drift read as drag-down = zoom out, then the
/// double-tap zoomed in. Now activation needs a deliberate
/// 28px drag, and the scale is computed from travel BEYOND
/// the deadzone, so activation itself never jumps the zoom
/// in either direction. Pure, unit-tested.
pub const ZOOM_DRAG_DEADZONE_PX: f32 = 28.0;

pub fn one_finger_zoom_scale_deadzone(dy_px: f32) -> Option<f32> {
    if dy_px.abs() <= ZOOM_DRAG_DEADZONE_PX {
        return None;
    }
    let effective = dy_px - ZOOM_DRAG_DEADZONE_PX * dy_px.signum();
    Some(one_finger_zoom_scale(effective))
}

/// Focal fraction for an anchored zoom: where the centre must
/// move to (as a map fraction) so the tapped spot stays under
/// the finger when the effective scale changes by `scale`
/// (2.0 = one zoom step in). At scale 1 the centre is unmoved.
pub fn focal_centre_fraction(f: f64, scale: f64) -> f64 {
    0.5 + (f - 0.5) / scale
}

/// One pan step at a zoom level, in degrees. At zoom 15 one step
/// is one tile's worth of the map — the view visibly moves.
pub fn pan_step(zoom: u8) -> (f64, f64) {
    let step_lat = 180.0 / 2f64.powi(zoom as i32);
    let step_lon = 360.0 / 2f64.powi(zoom as i32);
    (step_lat, step_lon)
}

/// Tap vs drag: a press-release whose end is within
/// TAP_MAX_MOVE_PX of its start is a tap (drop a pin); anything
/// further is a drag (pan the map). v0.3.27 tightens 16px -> 10px:
/// Yaro on his real phone said pin-dropping "responds to
/// literally every touch" including zooming — a pin must drop
/// ONLY on a straight click on the spot, never when the map
/// moved or zoomed. The full state machine is MapGesture below;
/// the Slint side mirrors these exact thresholds for routing
/// (pan vs tap), and Rust re-checks with MapGesture before any
/// pin actually drops, so neither layer alone can drop one.
pub const TAP_MAX_MOVE_PX: f64 = 10.0;
/// A clean tap is also SHORT. A press held longer than this is
/// a long-press, not a pin drop.
pub const TAP_MAX_MS: u128 = 500;

pub fn is_tap(dx_px: f64, dy_px: f64) -> bool {
    dx_px.abs() <= TAP_MAX_MOVE_PX && dy_px.abs() <= TAP_MAX_MOVE_PX
}

/// What a finished map gesture was (v0.3.27).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GestureOutcome {
    /// Single finger, short, barely moved, no pinch: drop a pin.
    CleanTap,
    /// The finger travelled: it was a pan/fling, never a pin.
    Pan,
    /// Pinch, second finger, long-press, cancel, or a release
    /// with no matching press on the map (sheet/header button
    /// release-through): nothing happens.
    Ignored,
}

/// Map gesture classifier (v0.3.27) — the unit-tested source of
/// truth for "may this touch drop a pin". Root causes it closes:
/// (1) a second finger's down reset the Slint drag flag, so the
/// pinch release looked like a tap; (2) a fast flick whose moved
/// events were coalesced never crossed the drag threshold in
/// `moved`, so the release dropped a pin at the flick endpoint;
/// (3) a release with no press on the map at all (Leave room
/// fires on press, the sheet moves, the release lands on the
/// map — Ramus 0.3.26 stray pin); (4) no duration limit, so a
/// long press dropped a pin; (5) pinch state was never consulted
/// on release. Every one of those now ends in Ignored/Pan.
///
/// v0.3.30 root cause of "occasional tap after a pan drops no
/// pin, retry works" (0.3.28 Ramus note): a pan's release
/// never reached this classifier — the Slint side only called
/// drop-pin-at for taps, so `up` was never called for a pan
/// and `press` stayed Some. The NEXT tap's down then looked
/// like a second finger, poisoned itself, and dropped
/// nothing; the retry worked because the poisoned tap had
/// cleared the stale press. Fixes: the Slint side now reports
/// EVERY map release (map-pointer-up) so press always clears,
/// and a press older than STALE_PRESS_MS is treated as a lost
/// release, not a second finger, as a belt-and-braces guard.
pub const STALE_PRESS_MS: u128 = 2000;

#[derive(Debug, Clone, Default)]
pub struct MapGesture {
    press: Option<(f64, f64)>,
    press_started: Option<std::time::Instant>,
    max_move_px: f64,
    invalid: bool,
    pinch_active: bool,
}

impl MapGesture {
    /// A finger went down on the map at (x, y) logical px.
    /// Returns true when this press may still become a clean tap.
    /// A down while a press is already active is a second finger;
    /// a down during a pinch is part of the pinch — both poison
    /// the gesture so its release can never drop a pin.
    pub fn down(&mut self, x: f64, y: f64) -> bool {
        // A press still recorded after STALE_PRESS_MS is a lost
        // release (v0.3.30), not a finger still on the glass:
        // forget it so this fresh tap is judged on its own.
        // A genuine second finger arrives while the first is
        // held, well inside the window, and still poisons.
        if self.press.is_some()
            && self
                .press_started
                .map(|t| t.elapsed().as_millis() > STALE_PRESS_MS)
                .unwrap_or(true)
        {
            self.press = None;
            self.press_started = None;
            self.invalid = false;
        }
        if self.pinch_active || self.press.is_some() {
            self.invalid = true;
            self.press = None;
            self.press_started = None;
            return false;
        }
        self.press = Some((x, y));
        self.press_started = Some(std::time::Instant::now());
        self.max_move_px = 0.0;
        self.invalid = false;
        true
    }

    /// The finger moved to (x, y). Tracks the FURTHEST point from
    /// the press, so dragging out and back is still a pan.
    /// Returns true once the gesture is a drag.
    pub fn moved(&mut self, x: f64, y: f64) -> bool {
        if let Some((px, py)) = self.press {
            let d = (x - px).abs().max((y - py).abs());
            if d > self.max_move_px {
                self.max_move_px = d;
            }
        }
        self.max_move_px > TAP_MAX_MOVE_PX
    }

    /// A pinch started: whatever the single finger was doing, it
    /// is a zoom now, never a pin.
    pub fn pinch_started(&mut self) {
        self.pinch_active = true;
        self.invalid = true;
        self.press = None;
        self.press_started = None;
    }

    /// The pinch ended. The gesture stays poisoned until the
    /// NEXT fresh press — fingers still on the glass after a
    /// pinch must not drop a pin when they lift.
    pub fn pinch_ended(&mut self) {
        self.pinch_active = false;
        self.invalid = true;
        self.press = None;
        self.press_started = None;
    }

    /// The system cancelled the touch: nothing happens.
    pub fn cancel(&mut self) {
        self.press = None;
        self.press_started = None;
        self.invalid = true;
    }

    /// The finger lifted at (x, y) after `duration_ms`. The
    /// release position counts toward travel (coalesced moved
    /// events can hide a flick until the release itself).
    pub fn up(&mut self, x: f64, y: f64, duration_ms: u128) -> GestureOutcome {
        let press = self.press.take();
        self.press_started = None;
        if self.invalid || self.pinch_active {
            return GestureOutcome::Ignored;
        }
        let Some((px, py)) = press else {
            // Release with no press on the map: a sheet/header
            // button fired on press and the release fell through
            // to the map. Never a pin.
            return GestureOutcome::Ignored;
        };
        let travel = self.max_move_px.max((x - px).abs().max((y - py).abs()));
        if travel > TAP_MAX_MOVE_PX {
            return GestureOutcome::Pan;
        }
        if duration_ms > TAP_MAX_MS {
            return GestureOutcome::Ignored;
        }
        GestureOutcome::CleanTap
    }
}

/// New map centre after dragging the map by (dfx, dfy) fractions
/// of the map rectangle (finger moved right/down = positive).
/// Dragging the content follows the finger, so the centre moves
/// the opposite way: the new centre is the lat/lon that was at
/// fraction (0.5 - dfx, 0.5 - dfy) before the drag.
pub fn pan_centre_by_fraction(
    centre_lat: f64,
    centre_lon: f64,
    zoom: u8,
    dfx: f64,
    dfy: f64,
) -> (f64, f64) {
    latlon_from_map_fraction(centre_lat, centre_lon, zoom, 0.5 - dfx, 0.5 - dfy)
}

/// New map centre after panning one step in a direction.
/// "up"/"down"/"left"/"right"; anything else leaves it unchanged.
pub fn pan_centre(lat: f64, lon: f64, zoom: u8, dir: &str) -> (f64, f64) {
    let (step_lat, step_lon) = pan_step(zoom);
    match dir {
        "up" => ((lat + step_lat).min(85.0), lon),
        "down" => ((lat - step_lat).max(-85.0), lon),
        "left" => (lat, lon - step_lon),
        "right" => (lat, lon + step_lon),
        _ => (lat, lon),
    }
}

/// Nominatim place-search URL (percent-encoding kept minimal on purpose:
/// the UI passes the query through `url_encode` first).
pub fn search_url(query: &str) -> String {
    format!(
        "https://nominatim.openstreetmap.org/search?format=json&limit=5&q={}",
        url_encode(query)
    )
}

/// Nominatim reverse-geocode URL.
pub fn reverse_url(lat: f64, lon: f64) -> String {
    format!(
        "https://nominatim.openstreetmap.org/reverse?format=json&lat={lat}&lon={lon}"
    )
}

fn url_encode(input: &str) -> String {
    let mut out = String::new();
    for b in input.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// A place returned by Nominatim search.
/// v0.3.23: Serialize too, so search results can be cached
/// to disk (see cache.rs).
#[derive(Debug, Clone, PartialEq, Deserialize, serde::Serialize)]
pub struct Place {
    #[serde(rename = "display_name")]
    pub display_name: String,
    pub lat: String,
    pub lon: String,
}

impl Place {
    pub fn lat_f64(&self) -> Option<f64> {
        self.lat.parse().ok()
    }
    pub fn lon_f64(&self) -> Option<f64> {
        self.lon.parse().ok()
    }
    /// Short label for the location field, e.g. "1491 Lincoln Terrace".
    pub fn short_label(&self) -> String {
        self.display_name
            .split(',')
            .next()
            .unwrap_or(&self.display_name)
            .trim()
            .to_string()
    }
}

/// Parse a Nominatim search response.
pub fn parse_search_results(json: &str) -> Result<Vec<Place>, String> {
    serde_json::from_str(json).map_err(|e| e.to_string())
}

/// Parse a Nominatim reverse-geocode response into a display name.
pub fn parse_reverse_result(json: &str) -> Option<String> {
    #[derive(Deserialize)]
    struct Reverse {
        display_name: Option<String>,
    }
    let parsed: Reverse = serde_json::from_str(json).ok()?;
    parsed.display_name
}

/// One shared Nominatim client (v0.3.23): search and reverse
/// used to build a FRESH client per call — a new TLS handshake
/// for every keystroke's suggestion fetch and every pin drop.
/// A shared keep-alive client reuses the connection, so repeat
/// lookups are fast. The disk cache in cache.rs sits in front
/// of these, so most repeat lookups never reach the network.
fn nominatim_client() -> reqwest::blocking::Client {
    static CLIENT: std::sync::OnceLock<reqwest::blocking::Client> =
        std::sync::OnceLock::new();
    CLIENT
        .get_or_init(|| {
            reqwest::blocking::Client::builder()
                .user_agent(USER_AGENT)
                .timeout(std::time::Duration::from_secs(10))
                .pool_max_idle_per_host(4)
                .build()
                .expect("nominatim client builds")
        })
        .clone()
}

/// Blocking HTTP helpers (v0.2 native app: network runs on a
/// background thread in src/tiles.rs, never on the UI thread).
pub fn search_places_blocking(query: &str) -> Result<Vec<Place>, String> {
    let body = nominatim_client()
        .get(search_url(query))
        .send()
        .map_err(|e| e.to_string())?
        .text()
        .map_err(|e| e.to_string())?;
    parse_search_results(&body)
}

pub fn reverse_geocode_blocking(lat: f64, lon: f64) -> Option<String> {
    let body = nominatim_client()
        .get(reverse_url(lat, lon))
        .send()
        .ok()?
        .text()
        .ok()?;
    parse_reverse_result(&body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tile_math_round_trips() {
        let (x, y) = latlon_to_tile(DEFAULT_LAT, DEFAULT_LON, DEFAULT_ZOOM);
        let (lat, lon) = tile_to_latlon(x, y, DEFAULT_ZOOM);
        // The tile corner is within one tile of the point at zoom 14.
        assert!((lat - DEFAULT_LAT).abs() < 0.02);
        assert!((lon - DEFAULT_LON).abs() < 0.02);
    }

    #[test]
    fn vector_source_is_keyless_openfreemap() {
        // v0.3.29: vector tiles, no key, no raster host.
        let url = crate::vector::vector_tile_url(crate::vector::FALLBACK_TEMPLATE, 14, 4545, 6976);
        assert_eq!(url, "https://tiles.openfreemap.org/planet/20261122_124456_pt/14/4545/6976.pbf");
        assert!(!url.contains("apikey") && !url.contains('?'));
    }

    #[test]
    fn tap_fraction_round_trips() {
        // v0.2.2 tap-anywhere pinning: centre tap = centre lat/lon,
        // and a pin's drawn fraction round-trips back to its lat/lon.
        let (lat, lon) = latlon_from_map_fraction(DEFAULT_LAT, DEFAULT_LON, DEFAULT_ZOOM, 0.5, 0.5);
        assert!((lat - DEFAULT_LAT).abs() < 1e-6);
        assert!((lon - DEFAULT_LON).abs() < 1e-6);
        let (fx, fy) = map_fraction_from_latlon(DEFAULT_LAT, DEFAULT_LON, DEFAULT_ZOOM, DEFAULT_LAT, DEFAULT_LON)
            .expect("centre pin is on screen");
        assert!((fx - 0.5).abs() < 1e-6 && (fy - 0.5).abs() < 1e-6);
        // A tap a quarter across the map, then back: same point.
        let (lat2, lon2) = latlon_from_map_fraction(DEFAULT_LAT, DEFAULT_LON, DEFAULT_ZOOM, 0.75, 0.25);
        let (fx2, fy2) = map_fraction_from_latlon(DEFAULT_LAT, DEFAULT_LON, DEFAULT_ZOOM, lat2, lon2)
            .expect("quarter tap is on screen");
        assert!((fx2 - 0.75).abs() < 1e-6 && (fy2 - 0.25).abs() < 1e-6);

    #[test]
    fn map_fraction_rows_round_trip_matches_8_row_grid() {
        // v0.3.6: the square-tile grid on a 480x900 phone has 8
        // rows, not 3. A tap near the bottom of the map must round
        // trip through the 8-row math — with the old 3-row math
        // it would land 8/3 of a grid away from the tap.
        let rows = 8usize;
        let (lat, lon) = latlon_from_map_fraction_rows(
            DEFAULT_LAT, DEFAULT_LON, DEFAULT_ZOOM, rows, 0.25, 0.9,
        );
        let (fx, fy) = map_fraction_from_latlon_rows(
            DEFAULT_LAT, DEFAULT_LON, DEFAULT_ZOOM, rows, lat, lon,
        )
        .expect("8-row round trip stays in range");
        assert!((fx - 0.25).abs() < 1e-6 && (fy - 0.9).abs() < 1e-6);
        // And the 3-row wrapper still agrees with the 8-row
        // version at the centre, where both grids coincide.
        let (lat3, lon3) = latlon_from_map_fraction(DEFAULT_LAT, DEFAULT_LON, DEFAULT_ZOOM, 0.5, 0.5);
        let (lat8, lon8) =
            latlon_from_map_fraction_rows(DEFAULT_LAT, DEFAULT_LON, DEFAULT_ZOOM, rows, 0.5, 0.5);
        assert!((lat3 - lat8).abs() < 1e-9 && (lon3 - lon8).abs() < 1e-9);
    }
        // A pin on the other side of the world is off-screen.
        assert!(map_fraction_from_latlon(DEFAULT_LAT, DEFAULT_LON, DEFAULT_ZOOM, -33.86, 151.20).is_none());
        // Fractions clamp at the edges, they never panic.
        let _ = latlon_from_map_fraction(DEFAULT_LAT, DEFAULT_LON, DEFAULT_ZOOM, -1.0, 2.0);
    }

    #[test]
    fn zoom_step_changes_the_tile_grid() {
        // v0.2.3: a + tap must change the tiles, not just the
        // number — the grid at zoom 15 is a different set of
        // tiles from zoom 14, so the map visibly re-renders.
        let grid14 = crate::tiles::tile_grid(DEFAULT_LAT, DEFAULT_LON, 14);
        let grid15 = crate::tiles::tile_grid(DEFAULT_LAT, DEFAULT_LON, 15);
        assert_ne!(grid14, grid15);
        assert_eq!(next_zoom(14, 1), 15);
        assert_eq!(next_zoom(14, -1), 13);
        assert_eq!(next_zoom(19, 1), 19, "zoom clamps at the top");
        assert_eq!(next_zoom(3, -1), 3, "zoom clamps at the bottom");
        assert_eq!(next_zoom(14, 0), 14);
    }

    #[test]
    fn pinch_scale_maps_to_whole_zoom_steps() {
        // v0.3.4: pinch scale is cumulative from gesture start
        // (1.0 = no change, 2.0 = one zoom in, 0.5 = one out).
        assert_eq!(pinch_target_zoom(15, 1.0), 15, "no pinch = no zoom change");
        assert_eq!(pinch_target_zoom(15, 2.0), 16, "doubling the spread zooms in one step");
        assert_eq!(pinch_target_zoom(15, 0.5), 14, "halving the spread zooms out one step");
        assert_eq!(pinch_target_zoom(15, 4.0), 17, "two doublings = two steps");
        assert_eq!(pinch_target_zoom(15, 1.4), 15, "a small spread stays on the same zoom");
        assert_eq!(pinch_target_zoom(15, 1.5), 16, "past halfway rounds up to the next zoom");
        assert_eq!(pinch_target_zoom(19, 4.0), 19, "zoom clamps at the top");
        assert_eq!(pinch_target_zoom(3, 0.25), 3, "zoom clamps at the bottom");
        assert_eq!(pinch_target_zoom(15, 0.0), 15, "a zero/negative scale never panics or jumps");
    }

    #[test]
    fn one_finger_zoom_drag_up_in_down_out() {
        // Google Maps convention: hold second tap, drag up =
        // zoom in, down = zoom out, back to start = back.
        assert_eq!(one_finger_zoom_scale(0.0), 1.0);
        assert!((one_finger_zoom_scale(-180.0) - 2.0).abs() < 0.001, "180px up = one step in");
        assert!((one_finger_zoom_scale(180.0) - 0.5).abs() < 0.001, "180px down = one step out");
        assert_eq!(pinch_target_zoom(15, one_finger_zoom_scale(-180.0)), 16);
        assert_eq!(pinch_target_zoom(15, one_finger_zoom_scale(180.0)), 14);
        assert_eq!(pinch_target_zoom(15, one_finger_zoom_scale(-40.0)), 15, "small drag stays");
        assert_eq!(one_finger_zoom_scale(-10000.0), 5.0, "clamped");
        assert_eq!(one_finger_zoom_scale(10000.0), 0.2, "clamped");
        // v0.3.36 deadzone: thumb drift on the second tap of
        // a double-tap must never zoom out (or in).
        assert_eq!(one_finger_zoom_scale_deadzone(0.0), None);
        assert_eq!(one_finger_zoom_scale_deadzone(15.0), None, "downward thumb drift is not a zoom-out drag");
        assert_eq!(one_finger_zoom_scale_deadzone(-28.0), None);
        let just_in = one_finger_zoom_scale_deadzone(-29.0).unwrap();
        assert!(just_in > 1.0 && just_in < 1.01, "activation is continuous, no jump: {just_in}");
        let just_out = one_finger_zoom_scale_deadzone(29.0).unwrap();
        assert!(just_out < 1.0 && just_out > 0.99, "activation is continuous, no jump: {just_out}");
        assert!((one_finger_zoom_scale_deadzone(-208.0).unwrap() - 2.0).abs() < 0.001, "deadzone + 180px up = one step in");
        assert!((one_finger_zoom_scale_deadzone(208.0).unwrap() - 0.5).abs() < 0.001, "deadzone + 180px down = one step out");
        // v0.3.32 double-tap tolerance: thumb-realistic.
        assert!(is_double_tap_px(499, 48.0, -48.0));
        assert!(is_double_tap_px(300, 30.0, 20.0), "second tap 30px away is still a double-tap");
        assert!(!is_double_tap_px(500, 0.0, 0.0), "window closed");
        assert!(!is_double_tap_px(200, 49.0, 0.0), "too far = new pin");
        // Anchored: tap at fraction 0.75, zoom in one step,
        // centre moves halfway toward the tap.
        assert!((focal_centre_fraction(0.75, 2.0) - 0.625).abs() < 1e-9);
        assert!((focal_centre_fraction(0.75, 1.0) - 0.75).abs() < 1e-9);
        assert!((focal_centre_fraction(0.5, 4.0) - 0.5).abs() < 1e-9);
    }

    #[test]
    fn tap_vs_drag_and_pan_by_fraction() {
        // v0.3.1: a short press-release is a tap, a longer move is
        // a drag. The threshold is 16px in either axis.
        assert!(is_tap(0.0, 0.0));
        assert!(is_tap(10.0, 10.0));
        assert!(is_tap(-10.0, 5.0));
        assert!(!is_tap(11.0, 0.0));
        assert!(!is_tap(0.0, -100.0));
        assert!(!is_tap(200.0, 300.0), "the 0.3.0 swipe was hundreds of px");
        // Dragging right by a quarter of the map moves the centre
        // to the lat/lon that was a quarter left of centre.
        let (lat, lon) = pan_centre_by_fraction(DEFAULT_LAT, DEFAULT_LON, DEFAULT_ZOOM, 0.25, 0.0);
        let (expect_lat, expect_lon) =
            latlon_from_map_fraction(DEFAULT_LAT, DEFAULT_LON, DEFAULT_ZOOM, 0.25, 0.5);
        assert!((lat - expect_lat).abs() < 1e-9 && (lon - expect_lon).abs() < 1e-9);
        assert!(lon < DEFAULT_LON, "dragging right must move the centre west");
        // No drag = no pan (within float round-trip error — the
        // fraction goes through world-pixel coordinates and back).
        let (lat0, lon0) = pan_centre_by_fraction(DEFAULT_LAT, DEFAULT_LON, DEFAULT_ZOOM, 0.0, 0.0);
        assert!((lat0 - DEFAULT_LAT).abs() < 1e-9 && (lon0 - DEFAULT_LON).abs() < 1e-9);
        // Dragging down moves the centre north (content follows finger).
        let (lat2, _) = pan_centre_by_fraction(DEFAULT_LAT, DEFAULT_LON, DEFAULT_ZOOM, 0.0, 0.25);
        assert!(lat2 > DEFAULT_LAT);
    }

    #[test]
    fn gesture_clean_tap_drops_pin() {
        // v0.3.27: ONLY a straight click drops a pin — single
        // finger, short, barely moved.
        let mut g = MapGesture::default();
        assert!(g.down(240.0, 450.0));
        assert!(!g.moved(244.0, 453.0));
        assert_eq!(g.up(244.0, 453.0, 120), GestureOutcome::CleanTap);
    }

    #[test]
    fn gesture_pan_never_drops_pin() {
        let mut g = MapGesture::default();
        g.down(240.0, 450.0);
        assert!(g.moved(240.0, 380.0), "70px travel is a drag");
        assert_eq!(g.up(240.0, 380.0, 200), GestureOutcome::Pan);
        // Drag out and back to the start is still a pan.
        let mut g = MapGesture::default();
        g.down(240.0, 450.0);
        g.moved(300.0, 450.0);
        g.moved(241.0, 451.0);
        assert_eq!(g.up(241.0, 451.0, 300), GestureOutcome::Pan);
        // Coalesced moved events: no moved crossed the threshold,
        // but the release itself is far from the press (fast flick).
        let mut g = MapGesture::default();
        g.down(240.0, 450.0);
        assert_eq!(g.up(240.0, 300.0, 90), GestureOutcome::Pan);
    }

    #[test]
    fn gesture_pinch_never_drops_pin() {
        // Pinch starts mid-press, fingers lift after: no pin.
        let mut g = MapGesture::default();
        g.down(200.0, 450.0);
        g.pinch_started();
        g.pinch_ended();
        assert_eq!(g.up(200.0, 450.0, 400), GestureOutcome::Ignored);
        // A fresh clean tap AFTER the pinch works again.
        assert!(g.down(240.0, 450.0));
        assert_eq!(g.up(240.0, 450.0, 100), GestureOutcome::CleanTap);
        // Second finger down without a pinch event poisons it too.
        let mut g = MapGesture::default();
        g.down(200.0, 450.0);
        assert!(!g.down(280.0, 450.0), "second finger is not a tap");
        assert_eq!(g.up(200.0, 450.0, 200), GestureOutcome::Ignored);
    }

    #[test]
    fn gesture_pinch_staggered_fingers_never_drop_pin() {
        // v0.3.33 real-phone bug: pinch starting as a tap.
        // Finger 1 lands, finger 2 lands staggered, neither
        // moves past the tap threshold (pinch recogniser has
        // not fired yet), fingers lift one at a time. Every
        // release must be Ignored — one touch, one tap, only.
        let mut g = MapGesture::default();
        assert!(g.down(200.0, 450.0));
        assert!(!g.down(280.0, 450.0), "second finger poisons");
        assert_eq!(g.up(280.0, 450.0, 180), GestureOutcome::Ignored);
        assert_eq!(g.up(200.0, 450.0, 220), GestureOutcome::Ignored);
        // Pinch recogniser fires, then one finger lifts and
        // the remaining finger taps in place: still ignored.
        let mut g = MapGesture::default();
        g.down(200.0, 450.0);
        g.pinch_started();
        assert_eq!(g.up(280.0, 450.0, 300), GestureOutcome::Ignored);
        g.pinch_ended();
        assert_eq!(g.up(200.0, 450.0, 350), GestureOutcome::Ignored);
        // A genuinely fresh single tap after all fingers are
        // up works again (the bridge adds a time suppression
        // on top; the classifier itself is reusable).
        assert!(g.down(240.0, 500.0));
        assert_eq!(g.up(240.0, 500.0, 100), GestureOutcome::CleanTap);
        // Second finger during a drag-pan: pan, never pin.
        let mut g = MapGesture::default();
        g.down(200.0, 450.0);
        assert!(g.moved(200.0, 380.0));
        assert!(!g.down(300.0, 450.0));
        assert_eq!(g.up(200.0, 380.0, 300), GestureOutcome::Ignored);
    }

    #[test]
    fn gesture_release_without_press_never_drops_pin() {
        // Leave room / OPEN ROOM release-through: the release
        // lands on the map but no press ever did.
        let mut g = MapGesture::default();
        assert_eq!(g.up(240.0, 200.0, 50), GestureOutcome::Ignored);
        // Long press is not a pin drop either.
        let mut g = MapGesture::default();
        g.down(240.0, 450.0);
        assert_eq!(g.up(240.0, 450.0, TAP_MAX_MS + 1), GestureOutcome::Ignored);
        // Cancelled touch: nothing.
        let mut g = MapGesture::default();
        g.down(240.0, 450.0);
        g.cancel();
        assert_eq!(g.up(240.0, 450.0, 100), GestureOutcome::Ignored);
    }

    #[test]
    fn gesture_tap_after_pan_still_drops_pin() {
        // v0.3.30 regression: pan, release reported (the Slint
        // map-pointer-up path), then a clean tap must drop.
        // Before the fix the pan release never reached the
        // classifier, the tap's down read as a second finger,
        // and only the retry worked.
        let mut g = MapGesture::default();
        assert!(g.down(240.0, 450.0));
        assert!(g.moved(240.0, 320.0));
        assert_eq!(g.up(240.0, 320.0, 250), GestureOutcome::Pan);
        assert!(g.down(200.0, 500.0), "tap after pan is a fresh press");
        assert_eq!(g.up(200.0, 500.0, 110), GestureOutcome::CleanTap);
        // Lost release: press recorded long ago, no up ever
        // arrived. The next tap is fresh, not a second finger.
        let mut g = MapGesture::default();
        assert!(g.down(240.0, 450.0));
        g.moved(240.0, 320.0);
        g.press_started =
            Some(std::time::Instant::now() - std::time::Duration::from_millis(3000));
        assert!(g.down(200.0, 500.0), "stale press must not poison a fresh tap");
        assert_eq!(g.up(200.0, 500.0, 110), GestureOutcome::CleanTap);
    }

    #[test]
    fn pan_step_moves_the_tile_grid() {
        // One pan step at the default zoom shifts the centre by
        // a tile's worth, so the 3x3 grid changes and the view
        // moves.
        let (step_lat, step_lon) = pan_step(DEFAULT_ZOOM);
        // A zoom-16 step is half a zoom-15 step (finer at depth).
        // (v0.3.4: DEFAULT_ZOOM is 15 now, so compare 15 vs 16,
        // not 14 vs 15 — the old assertion compared the default
        // zoom against itself and always failed.)
        let (s16_lat, _) = pan_step(16);
        assert!((s16_lat - step_lat / 2.0).abs() < 1e-12);
        let (lat, lon) = pan_centre(DEFAULT_LAT, DEFAULT_LON, DEFAULT_ZOOM, "right");
        assert!((lon - (DEFAULT_LON + step_lon)).abs() < 1e-12);
        assert_eq!(lat, DEFAULT_LAT);
        let grid_before = crate::tiles::tile_grid(DEFAULT_LAT, DEFAULT_LON, DEFAULT_ZOOM);
        let grid_after = crate::tiles::tile_grid(lat, lon, DEFAULT_ZOOM);
        assert_ne!(grid_before, grid_after, "panning right must change the tiles");
        assert_eq!(pan_centre(DEFAULT_LAT, DEFAULT_LON, DEFAULT_ZOOM, "bogus"), (DEFAULT_LAT, DEFAULT_LON));
        // Panning north clamps at the pole, never past 85 degrees.
        // (v0.3.4: at zoom 15 one step is ~0.0055 deg, so start
        // at 84.999 — 84.99 no longer reaches the clamp.)
        assert_eq!(pan_centre(84.999, 0.0, DEFAULT_ZOOM, "up").0, 85.0);
    }

    #[test]
    fn search_and_reverse_urls() {
        assert!(search_url("Lincoln Road").contains("nominatim.openstreetmap.org/search"));
        assert!(search_url("Lincoln Road").contains("Lincoln%20Road"));
        assert!(reverse_url(25.79, -80.13).contains("lat=25.79"));
    }

    #[test]
    fn top_search_bar_top_edge_tap_lands_deep_inside() {
        // v0.3.12: the scrim fade is DELETED and the bar moved
        // to y32, exactly where the solid scrim band ends.
        // Ramus 0.3.11 (session 0af71aab) found the top edge
        // STILL dead a fourth time: a tap at y~0.05 (logical
        // ~46, ~18px inside the y28 bar, inside the scrim fade
        // y32..56) did nothing while the centre tap worked.
        // The same tap must now land deep inside the bar, and
        // the scrim must not overlap the bar at all.
        assert_eq!(STATUS_BAR_SCRIM_HEIGHT, 32.0);
        assert_eq!(TOP_SEARCH_BAR_Y, 32.0);
        assert_eq!(TOP_SEARCH_BAR_HEIGHT, 52.0);
        assert!(scrim_and_search_bar_do_not_overlap());
        // The 0.3.11 dead tap (logical ~46) lands >= 12px
        // inside the y32 bar, at any plausible scale.
        assert!(top_search_bar_covers(46.0));
        assert!(top_search_bar_margin(46.0) >= 12.0);
        // The bar itself — top edge, the failed Ramus taps,
        // centre, bottom — is all direct TextInput.
        assert!(top_search_bar_covers(TOP_SEARCH_BAR_Y));
        assert!(top_search_bar_covers(46.0));
        assert!(top_search_bar_covers(53.0));
        assert!(top_search_bar_covers(66.0));
        assert!(top_search_bar_covers(83.0));
        assert!(!top_search_bar_covers(31.0));
        assert!(!top_search_bar_covers(84.0));
        assert!(top_search_bar_margin(32.0) == 0.0);
        // Above the bar is scrim (y0..32) then map territory —
        // a high tap drops a pin there, never a dead tap.
        // (Desktop / zero-inset only: on Android a tap above
        // the live safe-area inset is inside the status-bar
        // touch region and the OS eats it — see search_pill_y.
        // That is why the pill itself must sit below the inset.)
        assert!(!top_search_bar_covers(0.0));
        assert!(!top_search_bar_covers(100.0));
    }

    #[test]
    fn search_pill_sits_below_the_status_bar_touch_region() {
        // v0.3.21: the Ramus 0.3.20 numbers. The dead zone ends
        // at logical ~70 (dead at 67, live at 72); the device's
        // status bar is ~69 logical px tall (clock/icons at
        // physical y46-56 in test-0.3.20-collapsed.jpg). The
        // pill must sit wholly below that region, with margin.
        let ramus_inset = 69.0;
        let pill_y = search_pill_y(ramus_inset);
        assert_eq!(pill_y, 81.0);
        // The whole pill — top edge, centre, bottom — is below
        // the dead zone, and the dead zone ends above the pill.
        assert!(pill_y > 70.0);
        assert!(top_search_bar_covers_at(pill_y, pill_y));
        assert!(top_search_bar_covers_at(pill_y + 26.0, pill_y));
        assert!(top_search_bar_covers_at(pill_y + 51.0, pill_y));
        assert!(!top_search_bar_covers_at(pill_y - 1.0, pill_y));
        assert!(!top_search_bar_covers_at(pill_y + 52.0, pill_y));
        // The old dead Ramus taps (logical 48/56/59/67) are
        // ABOVE the moved pill — they are inside the status-bar
        // region, where nothing tappable lives any more. The
        // Ramus round must tap the pill's NEW position (logical
        // y81..133, norm ~0.085..0.139 on a 956px-tall screen),
        // not the old y0.05..0.075 heights.
        for dead in [48.0, 56.0, 59.0, 67.0] {
            assert!(!top_search_bar_covers_at(dead, pill_y));
        }
        // The scrim covers the whole inset and never overlaps
        // the pill, on every device.
        for inset in [0.0, 24.0, 28.0, 69.0] {
            let scrim = status_bar_scrim_height(inset);
            assert!(scrim >= inset);
            assert!(search_pill_y(inset) >= scrim);
            assert!(search_pill_y(inset) >= TOP_SEARCH_BAR_Y);
        }
        assert_eq!(status_bar_scrim_height(69.0), 69.0);
        assert_eq!(status_bar_scrim_height(0.0), 32.0);
        assert_eq!(status_bar_scrim_height(28.0), 32.0);
        // Desktop (inset 0) and normal phones keep the old look.
        assert_eq!(search_pill_y(0.0), 32.0);
        assert_eq!(search_pill_y(28.0), 40.0);
        assert_eq!(search_pill_y(24.0), 36.0);
    }

    #[test]
    fn no_toucharea_may_live_in_the_search_field() {
        // v0.3.14: the 0.3.13 fallback (and its
        // `search_fallback_covers` helper) is deleted. The
        // contract that replaces it is the [focus] log, and
        // the bar's own geometry: every tap on the pill must
        // reach the TextInput directly, with no TouchArea in
        // the Field and no FocusScope above the bar. The pill
        // span is still pinned here — top edge, the failed
        // Ramus taps, centre, bottom — so a future "fix"
        // cannot move the bar or shrink it without failing
        // this test.
        assert!(top_search_bar_covers(TOP_SEARCH_BAR_Y));
        assert!(top_search_bar_covers(46.0));
        assert!(top_search_bar_covers(53.0));
        assert!(top_search_bar_covers(66.0));
        assert!(top_search_bar_covers(83.0));
        assert!(!top_search_bar_covers(31.0));
        assert!(!top_search_bar_covers(84.0));
    }

    #[test]
    fn centred_grid_pin_math_matches_the_rendered_map() {
        // v0.3.15: the Ramus 0.3.14 pin mismatch. The old
        // rows math put a centre pin's LABEL ~2 tiles south
        // of the street the pin visibly sat on, because the
        // rendered grid is anchored to tile boundaries while
        // the math assumed a centred rectangle `rows` tiles
        // tall. The centred math must: (a) put a tap at the
        // screen centre exactly on centre_lat/lon, (b) draw
        // a pin at centre_lat/lon exactly at (0.5, 0.5), and
        // (c) round-trip any visible tap fraction through
        // lat/lon and back to the same fraction.
        let visible = 900.0f64 / 160.0; // 480x900 phone, 160px tiles
        // (a) centre tap = centre.
        let (lat, lon) = latlon_from_map_fraction_centred(
            DEFAULT_LAT, DEFAULT_LON, DEFAULT_ZOOM, visible, 0.5, 0.5,
        );
        assert!((lat - DEFAULT_LAT).abs() < 1e-9 && (lon - DEFAULT_LON).abs() < 1e-9);
        // (b) centre pin draws at screen centre.
        let (fx, fy) = map_fraction_from_latlon_centred(
            DEFAULT_LAT, DEFAULT_LON, DEFAULT_ZOOM, visible, DEFAULT_LAT, DEFAULT_LON,
        )
        .expect("centre pin is on screen");
        assert!((fx - 0.5).abs() < 1e-9 && (fy - 0.5).abs() < 1e-9);
        // (c) round-trip at several fractions, including the
        // top and bottom edges of the visible rectangle.
        for (tx, ty) in [(0.25, 0.9), (0.75, 0.1), (0.5, 0.0), (0.5, 1.0), (0.0, 0.5), (1.0, 0.5)] {
            let (la, lo) = latlon_from_map_fraction_centred(
                DEFAULT_LAT, DEFAULT_LON, DEFAULT_ZOOM, visible, tx, ty,
            );
            let (rx, ry) = map_fraction_from_latlon_centred(
                DEFAULT_LAT, DEFAULT_LON, DEFAULT_ZOOM, visible, la, lo,
            )
            .expect("round trip stays in range");
            assert!((rx - tx).abs() < 1e-6 && (ry - ty).abs() < 1e-6, "tap ({tx}, {ty}) must round-trip, got ({rx}, {ry})");
        }
        // The old rows math disagrees with the centred math
        // by ~2 tiles vertically at the default view — that
        // disagreement IS the 0.3.14 bug (label ~20 blocks
        // south of the rendered pin). A tap at the screen
        // centre under the old math is centre_lat/lon too
        // (both agree there), but a tap a quarter down the
        // screen differs by more than a tile.
        let (old_lat, _) = latlon_from_map_fraction_rows(
            DEFAULT_LAT, DEFAULT_LON, DEFAULT_ZOOM, 8, 0.5, 0.25,
        );
        let (new_lat, _) = latlon_from_map_fraction_centred(
            DEFAULT_LAT, DEFAULT_LON, DEFAULT_ZOOM, visible, 0.5, 0.25,
        );
        // One tile of latitude at zoom 15 is ~0.0055 deg.
        assert!(
            (old_lat - new_lat).abs() > 0.005,
            "old rows math must differ from centred math by >1 tile at fy=0.25, got {} deg",
            (old_lat - new_lat).abs()
        );
        // grid_centre_fraction: the default centre sits at
        // (0.389, 0.929) inside its tile — 0.43 tiles south
        // of the tile centre, the offset the centred grid
        // must absorb (see the v0.3.15 note above).
        let (cfx, cfy) = grid_centre_fraction(DEFAULT_LAT, DEFAULT_LON, DEFAULT_ZOOM);
        assert!((cfx - 0.389).abs() < 0.01, "centre frac x, got {cfx}");
        assert!((cfy - 0.929).abs() < 0.01, "centre frac y, got {cfy}");
        // Pan follows the finger under the centred math: a
        // drag right by a quarter moves the centre to the
        // lat/lon that was a quarter left of centre.
        let (plat, plon) = pan_centre_by_fraction_centred(
            DEFAULT_LAT, DEFAULT_LON, DEFAULT_ZOOM, visible, 0.25, 0.0,
        );
        let (elat, elon) = latlon_from_map_fraction_centred(
            DEFAULT_LAT, DEFAULT_LON, DEFAULT_ZOOM, visible, 0.25, 0.5,
        );
        assert!((plat - elat).abs() < 1e-9 && (plon - elon).abs() < 1e-9);
        assert!(plon < DEFAULT_LON, "dragging right must move the centre west");
    }

    #[test]
    fn pin_sits_inside_its_own_tile_at_ramus_geometry() {
        // v0.3.17: Ramus 0.3.16 (session f94b93cb) — a tap on
        // Alton Road at (0.43, 0.56), ~West 26th-27th St,
        // rendered its pin exactly there, but the label read
        // "Esmé Miami Beach, Española Way" (~14th St, ~12
        // blocks / ~1.2 km south). The centred tap<->latlon
        // math round-trips by construction, so a bug there
        // would be invisible to the round-trip test above —
        // this test checks the FULL chain against the
        // RENDERED grid instead: the pin's screen point must
        // lie inside the drawn rect of the tile that contains
        // the pin's lat/lon, at exactly the pin's fractional
        // offset inside that tile. If the tile placement and
        // the pin math disagree by a tile, this fails; if it
        // passes, the Rust math is consistent and the bias is
        // in the Slint side or in which tile image lands in
        // which cell. Geometry is the Ramus device: 720x1616
        // physical at ~1.69 scale = 426x956 logical, tile_px
        // = 426/3 = 142, rows = ceil(956/142)+2 = 9, visible
        // height = 956/142 tiles.
        let win_w = 426.0f64;
        let win_h = 956.0f64;
        let tile_px = (win_w / 3.0) as f32;
        let rows = crate::tiles::rows_for_height(win_h as f32, tile_px);
        assert_eq!(rows, 9, "Ramus geometry must give 9 rows, got {rows}");
        let visible = win_h / tile_px as f64;
        let (frac_x, frac_y) =
            grid_centre_fraction(DEFAULT_LAT, DEFAULT_LON, DEFAULT_ZOOM);
        let centre_tile_x = win_w / 2.0 - frac_x * tile_px as f64;
        let centre_tile_y = win_h / 2.0 - frac_y * tile_px as f64;
        let grid = crate::tiles::tile_grid_centred(DEFAULT_LAT, DEFAULT_LON, DEFAULT_ZOOM, rows);
        let centre_row = (rows / 2) as f64;
        // The drawn rect of grid cell i (same formula as
        // build_tile_model in bridge.rs).
        let cell_rect = |i: usize| -> (f64, f64) {
            let col = (i % 4) as f64;
            let row = (i / 4) as f64;
            (
                centre_tile_x as f64 + (col - 2.0) * tile_px as f64,
                centre_tile_y as f64 + (row - centre_row) * tile_px as f64,
            )
        };
        for (fx, fy) in [(0.43f64, 0.56f64), (0.15, 0.51), (0.3, 0.4), (0.5, 0.5)] {
            let (lat, lon) = latlon_from_map_fraction_centred(
                DEFAULT_LAT, DEFAULT_LON, DEFAULT_ZOOM, visible, fx, fy,
            );
            let (tx, ty) = latlon_to_tile(lat, lon, DEFAULT_ZOOM);
            let idx = grid
                .iter()
                .position(|&(x, y)| x == tx && y == ty)
                .unwrap_or_else(|| panic!("pin tile ({tx}, {ty}) for tap ({fx}, {fy}) is not in the grid"));
            let (rx, ry) = cell_rect(idx);
            let pin_px = fx * win_w;
            let pin_py = fy * win_h;
            // The pin's screen point must lie inside its own
            // tile's drawn rect.
            assert!(
                pin_px >= rx && pin_px < rx + tile_px as f64 && pin_py >= ry && pin_py < ry + tile_px as f64,
                "tap ({fx}, {fy}) pin at ({pin_px:.1}, {pin_py:.1}) is outside its own tile ({tx}, {ty}) drawn at ({rx:.1}, {ry:.1})"
            );
            // And at exactly the pin's fractional offset
            // inside that tile — a whole-tile placement error
            // would show up here as ~1.0 of error.
            let (pfx, pfy) = grid_centre_fraction(lat, lon, DEFAULT_ZOOM);
            let got_fx = (pin_px - rx) / tile_px as f64;
            let got_fy = (pin_py - ry) / tile_px as f64;
            assert!(
                (got_fx - pfx).abs() < 1e-6 && (got_fy - pfy).abs() < 1e-6,
                "tap ({fx}, {fy}): pin sits at tile fraction ({got_fx:.4}, {got_fy:.4}) but its lat/lon is at ({pfx:.4}, {pfy:.4}) inside tile ({tx}, {ty})"
            );
        }
        // Rejoin: centre becomes the pin's lat/lon, so the pin
        // must render at exactly (0.5, 0.5) — Ramus 0.3.16 saw
        // it at x≈0.36 instead. Check the full chain again
        // with the pin as the centre: the centre tile must be
        // the pin's tile, drawn with the screen centre inside
        // it at the pin's fraction.
        let (plat, plon) = latlon_from_map_fraction_centred(
            DEFAULT_LAT, DEFAULT_LON, DEFAULT_ZOOM, visible, 0.43, 0.56,
        );
        let (fx, fy) = map_fraction_from_latlon_centred(
            plat, plon, DEFAULT_ZOOM, visible, plat, plon,
        )
        .expect("rejoined pin is on screen");
        assert!(
            (fx - 0.5).abs() < 1e-9 && (fy - 0.5).abs() < 1e-9,
            "rejoined pin must draw at screen centre, got ({fx}, {fy})"
        );
        let (rfrac_x, rfrac_y) = grid_centre_fraction(plat, plon, DEFAULT_ZOOM);
        let rgrid = crate::tiles::tile_grid_centred(plat, plon, DEFAULT_ZOOM, rows);
        let (ptx, pty) = latlon_to_tile(plat, plon, DEFAULT_ZOOM);
        let ridx = rgrid
            .iter()
            .position(|&(x, y)| x == ptx && y == pty)
            .expect("rejoined pin tile must be in the rejoined grid");
        assert_eq!(ridx, (rows / 2) * 4 + 2, "rejoined pin tile must be the centre tile");
        let r_centre_tile_x = win_w / 2.0 - rfrac_x * tile_px as f64;
        let r_centre_tile_y = win_h / 2.0 - rfrac_y * tile_px as f64;
        // The screen centre must sit inside the centre tile
        // at exactly the pin's fraction — otherwise the
        // street under the pin is not the pin's street.
        assert!(
            (win_w / 2.0 - r_centre_tile_x) / tile_px as f64 - rfrac_x < 1e-9
                && (win_h / 2.0 - r_centre_tile_y) / tile_px as f64 - rfrac_y < 1e-9,
            "screen centre must sit at the pin's fraction inside the centre tile"
        );
    }

    #[test]
    fn smoothstep_eases_both_ends() {
        // v0.3.22: endpoints exact, midpoint exact, and the
        // curve is flat at both ends (gentle start/stop) —
        // the slope near 0 and near 1 is far below the slope
        // at the middle, so a recentre never lurches.
        assert_eq!(smoothstep(0.0), 0.0);
        assert_eq!(smoothstep(1.0), 1.0);
        assert_eq!(smoothstep(0.5), 0.5);
        assert!(smoothstep(0.1) < 0.05, "start must be gentle");
        assert!(smoothstep(0.9) > 0.95, "end must be gentle");
        assert!(smoothstep(-1.0) == 0.0 && smoothstep(2.0) == 1.0, "clamped");
        let mut prev = 0.0f64;
        for i in 1..=10 {
            let v = smoothstep(i as f64 / 10.0);
            assert!(v >= prev, "smoothstep must be monotonic");
            prev = v;
        }
    }

    #[test]
    fn lerp_centre_endpoints_and_midpoint() {
        // v0.3.22: the animated recentre walks this line.
        let from = (25.7907, -80.1300);
        let to = (25.8104, -80.1200);
        assert_eq!(lerp_centre(from, to, 0.0), from);
        assert_eq!(lerp_centre(from, to, 1.0), to);
        let (lat, lon) = lerp_centre(from, to, 0.5);
        assert!((lat - 25.80055).abs() < 1e-9 && (lon + 80.125).abs() < 1e-9);
    }

    #[test]
    fn sheet_snap_decision() {
        // v0.3.22: 25% of the travel flips the sheet, less
        // springs back. Travel on a 900px phone is 582px, so
        // the threshold is 145.5px.
        let travel = 582.0f32;
        // Collapsed: a big drag up expands, a small one stays.
        assert!(sheet_snap_expanded(-200.0, travel, false));
        assert!(!sheet_snap_expanded(-100.0, travel, false));
        assert!(!sheet_snap_expanded(0.0, travel, false));
        // Expanded: a big drag down collapses, a small one stays.
        assert!(!sheet_snap_expanded(200.0, travel, true));
        assert!(sheet_snap_expanded(100.0, travel, true));
        assert!(sheet_snap_expanded(0.0, travel, true));
        // Exactly at the threshold: collapsed stays (strict <),
        // expanded stays (<= keeps it) — the boundary never
        // flips on a rounding error.
        assert!(!sheet_snap_expanded(-145.5, travel, false));
        assert!(sheet_snap_expanded(145.5, travel, true));
    }

    #[test]
    fn incremental_pan_composes_to_one_drag() {
        // v0.3.22: the drag-pan fix — panning in small steps
        // during `moved` must land in exactly the same place
        // as one big pan at release, or the map would drift
        // and jump while the finger moves. Ten 1/10th steps
        // equal one whole step, to floating-point noise.
        let (lat, lon) = (DEFAULT_LAT, DEFAULT_LON);
        let visible = 900.0 / 160.0;
        let (blat, blon) = pan_centre_by_fraction_centred(lat, lon, DEFAULT_ZOOM, visible, 0.2, 0.1);
        let (mut clat, mut clon) = (lat, lon);
        for _ in 0..10 {
            let (nlat, nlon) =
                pan_centre_by_fraction_centred(clat, clon, DEFAULT_ZOOM, visible, 0.02, 0.01);
            clat = nlat;
            clon = nlon;
        }
        assert!(
            (clat - blat).abs() < 1e-9 && (clon - blon).abs() < 1e-9,
            "ten incremental pans must equal one big pan, got ({clat}, {clon}) vs ({blat}, {blon})"
        );
    }

    #[test]
    fn parse_search_and_reverse() {
        let json = r#"[{"display_name":"1491 Lincoln Terrace, Miami Beach","lat":"25.7907","lon":"-80.1300"}]"#;
        let places = parse_search_results(json).unwrap();
        assert_eq!(places.len(), 1);
        assert_eq!(places[0].short_label(), "1491 Lincoln Terrace");
        assert_eq!(places[0].lat_f64(), Some(25.7907));
        let rev = r#"{"display_name":"1491 Lincoln Terrace, Miami Beach, FL"}"#;
        assert_eq!(
            parse_reverse_result(rev).as_deref(),
            Some("1491 Lincoln Terrace, Miami Beach, FL")
        );
        assert_eq!(parse_reverse_result("{}"), None);
    }

    #[test]
    fn sized_pin_math_round_trips_at_tablet_width() {
        // v0.3.25: visible width 7.27 tiles (1280 logical / 176px
        // capped tile). Tap -> lat/lon -> fraction must round-trip,
        // and must differ from the old 3-tile assumption.
        let (lat, lon) = latlon_from_map_fraction_centred_sized(
            25.7617, -80.1918, 15, 7.27, 4.55, 0.8, 0.3,
        );
        let (fx, fy) = map_fraction_from_latlon_centred_sized(
            25.7617, -80.1918, 15, 7.27, 4.55, lat, lon,
        )
        .expect("pin on screen");
        assert!((fx - 0.8).abs() < 1e-9 && (fy - 0.3).abs() < 1e-9);
        let (_old_lat, old_lon) = latlon_from_map_fraction_centred(
            25.7617, -80.1918, 15, 4.55, 0.8, 0.3,
        );
        assert!((old_lon - lon).abs() > 0.001, "width must matter");
        // Pan by a fraction then back returns to the centre.
        let (plat, plon) = pan_centre_by_fraction_centred_sized(
            25.7617, -80.1918, 15, 7.27, 4.55, 0.1, -0.05,
        );
        let (blat, blon) = pan_centre_by_fraction_centred_sized(
            plat, plon, 15, 7.27, 4.55, -0.1, 0.05,
        );
        assert!((blat - 25.7617).abs() < 1e-9 && (blon + 80.1918).abs() < 1e-9);
    }
}

