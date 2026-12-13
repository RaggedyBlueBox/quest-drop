// Quest Drop — clean-room Rust Android app
// Copyright (c) 2026 RaggedyBlueBox
// SPDX-License-Identifier: MIT
//
// Native map tiles (v0.2.1, vibrant grade in v0.3.0). Tiles are
// fetched over HTTPS in Rust, decoded with the `image` crate,
// colour-graded in Rust, and handed to Slint as images — no
// WebView, no Leaflet, no JavaScript.
//
// Vibrant grading (v0.3.0): the user likes the map's design but
// wants it MORE VIBRANT — more colour, more pink — not the washed
// out pastel of v0.2.x, which cut saturation 65% and lifted every
// pixel 45% toward a pale warm-grey, so the map read beige and
// pale on screen. Now the grade BOOSTS saturation instead (1.25x
// on chroma) and only lifts 12% toward a light pink anchor
// (#ffe4ee), so water stays a real blue-teal, parks stay green,
// roads stay bright, and the whole map carries a warm pink tint.
// Still original grading in Rust, no GTA/Rockstar art.
//
// v0.2.1: the tile source is tile.openstreetmap.org ONLY.
// CartoDB Positron now requires an API key and served only
// "API KEY REQUIRED" placeholder tiles in the Ramus v0.2.0 test.

use image::DynamicImage;

use crate::map::{latlon_to_tile, tile_url};

/// A decoded, pastel-graded tile, ready for Slint.
#[derive(Clone, Debug)]
pub struct GradedTile {
    pub width: u32,
    pub height: u32,
    /// RGB8 pixels, row-major.
    pub pixels: Vec<u8>,
}

impl GradedTile {
    pub fn to_slint_image(&self) -> slint::Image {
        let buffer = slint::SharedPixelBuffer::<slint::Rgb8Pixel>::clone_from_slice(
            &self.pixels,
            self.width,
            self.height,
        );
        slint::Image::from_rgb8(buffer)
    }
}

/// One shared HTTP client for all tile fetches, built once.
/// v0.3.2 root cause (first-open pink third): every tile fetch
/// used to build a FRESH reqwest client — a new TLS handshake
/// per attempt, 9 tiles x up to 3 attempts = up to 27 handshakes
/// in one burst. OSM throttles that burst (429 / slow), and the
/// last-launched tiles — the right column, centre-first ordering
/// puts them last — were the ones that kept failing. A shared
/// client reuses connections (keep-alive + pool), so the burst
/// is 9 requests on a handful of warm connections, not 27
/// handshakes. `Client::clone` is cheap (Arc inside).
pub fn tile_client() -> reqwest::blocking::Client {
    static CLIENT: std::sync::OnceLock<reqwest::blocking::Client> =
        std::sync::OnceLock::new();
    CLIENT
        .get_or_init(|| {
            reqwest::blocking::Client::builder()
                .user_agent(crate::map::USER_AGENT)
                // v0.3.2: 4s — a slow tile must fail fast so the
                // worker pool can move on and the retry loop can
                // replace it, instead of holding its grid cell
                // pink for 10+ seconds.
                .timeout(std::time::Duration::from_secs(4))
                // v0.3.23: 8 idle connections per host for the
                // 6-worker fetch pool — a pan or zoom reuses
                // warm connections instead of re-handshaking
                // TLS for every tile.
                .pool_max_idle_per_host(8)
                .build()
                .expect("tile HTTP client builds")
        })
        .clone()
}

/// Decode raw tile bytes into a graded tile. The ONLY validity
/// checks are: the bytes decode, and the image is a real 256x256
/// tile. There is deliberately NO minimum byte size.
///
/// v0.3.3 root cause of the first-open pink third (found by
/// fetching the actual first-open grid): the right column at
/// Miami Beach (x = centre + 1 = 4546, zoom 14) is Atlantic
/// Ocean. OSM serves those water tiles as a solid-colour PNG —
/// (170, 211, 223) everywhere — which compresses to **103
/// bytes**. The old code rejected any tile under 1000 bytes as
/// a "tiny placeholder", so every ocean tile was discarded as
/// a failure, retried forever, and the overlay never cleared.
/// A 103-byte solid tile IS a real tile; a placeholder is
/// rejected by failing to decode or by not being 256x256, not
/// by being small. (Carto placeholders can never appear here
/// anyway: that host is never fetched — see
/// tile_url_is_keyless_osm.)
pub fn decode_tile_bytes(bytes: &[u8]) -> Option<GradedTile> {
    let img = image::load_from_memory(bytes).ok()?;
    if img.width() != 256 || img.height() != 256 {
        return None;
    }
    Some(grade_tile(&img))
}

/// The result of one tile fetch, for logging / debugging: the
/// URL that was actually requested, the HTTP status, and the
/// byte count. v0.3.3: the first-open stall was diagnosed by
/// logging exactly this per column — the right column returned
/// HTTP 200 with 103 bytes, which the old <1000-byte guard
/// then threw away. Never log a tile as "failed" without its
/// URL, status, and size.
#[derive(Debug, Clone, PartialEq)]
pub struct TileStatus {
    pub zoom: u8,
    pub x: u32,
    pub y: u32,
    pub url: String,
    pub status: Option<u16>,
    pub bytes: usize,
}

impl TileStatus {
    pub fn is_success(&self) -> bool {
        self.status == Some(200)
    }
}

/// Fetch one tile (OpenStreetMap only, keyless), decode it, and
/// pastel-grade it. Returns None on any failure — the caller keeps
/// the previous tile / a blank tile instead. Logs the URL, HTTP
/// status, and byte count of every fetch (eprintln, visible in
/// logcat / desktop stderr), so a stalled column can be traced
/// to a specific tile instead of guessed at.
pub fn fetch_tile(zoom: u8, x: u32, y: u32) -> Option<GradedTile> {
    let (tile, status) = fetch_tile_with_status(zoom, x, y);
    eprintln!(
        "[tile] {} -> status {:?} ({} bytes) {}",
        status.url,
        status.status,
        status.bytes,
        if tile.is_some() { "ok" } else { "FAILED" }
    );
    tile
}

/// Fetch one tile and report its status alongside the tile.
/// The status is returned even when the tile itself is None,
/// so callers / tests can tell a 404/429/throttle apart from a
/// decode failure — and can see that a 103-byte ocean tile is a
/// success, not a failure.
pub fn fetch_tile_with_status(zoom: u8, x: u32, y: u32) -> (Option<GradedTile>, TileStatus) {
    let url = tile_url(zoom, x, y);
    let mut status = TileStatus { zoom, x, y, url: url.clone(), status: None, bytes: 0 };
    // v0.3.23: the persistent disk cache comes FIRST — a tile
    // fetched once is never fetched again until evicted, so
    // revisiting an area (or reopening the app on it) is instant
    // and costs zero network. A disk hit reports status 200
    // with its byte count, like a network hit.
    if let Some(bytes) = crate::cache::load_tile_bytes(zoom, x, y) {
        if let Some(tile) = decode_tile_bytes(&bytes) {
            status.status = Some(200);
            status.bytes = bytes.len();
            return (Some(tile), status);
        }
        // v0.3.25 cache audit: a corrupt/poisoned cache file used
        // to return None forever without ever refetching — the
        // tile stayed blank for the life of the install. Drop the
        // bad file and fall through to the network.
        crate::cache::remove_tile_bytes(zoom, x, y);
    }
    let client = tile_client();
    let resp = match client.get(&url).send() {
        Ok(r) => r,
        Err(_) => return (None, status),
    };
    status.status = Some(resp.status().as_u16());
    if !resp.status().is_success() {
        return (None, status);
    }
    let bytes = match resp.bytes() {
        Ok(b) => b,
        Err(_) => return (None, status),
    };
    status.bytes = bytes.len();
    // v0.3.23: save the raw PNG bytes to the disk cache before
    // decoding, so the next launch or revisit reads them back
    // without any network. Only real 256x256 tiles are saved —
    // decode first, then persist.
    let tile = decode_tile_bytes(&bytes);
    if tile.is_some() {
        crate::cache::save_tile_bytes(zoom, x, y, &bytes);
    }
    (tile, status)
}

/// Scale a cached lower-zoom tile up as a temporary placeholder
/// for one of its children (v0.3.23): while the real high-zoom
/// tile loads, the area shows the parent tile's matching quadrant
/// scaled 2x instead of sitting blank — the Google/Apple Maps
/// approach. The placeholder is NEVER cached as the child tile;
/// the real tile is still fetched and swaps in when ready.
/// `parent` is the graded z-1 tile; the child is at (child_x,
/// child_y) at zoom z. Nearest-neighbour upscale keeps it crisp.
pub fn upscale_parent_tile(parent: &GradedTile, child_x: u32, child_y: u32) -> GradedTile {
    // v0.3.25: parent may be a 256 tile or a 512 supersampled
    // composite; the child covers one quadrant of it either way
    // and the placeholder comes out at the parent's size, so a
    // supersampled cell never drops to a blurry 256 placeholder.
    let size = (parent.width.max(2)) as usize;
    let half = size / 2;
    let qx = (child_x % 2) as usize;
    let qy = (child_y % 2) as usize;
    let (sx, sy) = (qx * half, qy * half);
    let mut pixels = vec![0u8; size * size * 3];
    for dy in 0..size {
        for dx in 0..size {
            let px = sx + dx / 2;
            let py = sy + dy / 2;
            let src = (py * size + px) * 3;
            let dst = (dy * size + dx) * 3;
            if src + 2 < parent.pixels.len() {
                pixels[dst] = parent.pixels[src];
                pixels[dst + 1] = parent.pixels[src + 1];
                pixels[dst + 2] = parent.pixels[src + 2];
            }
        }
    }
    GradedTile { width: size as u32, height: size as u32, pixels }
}

/// v0.3.25 supersampling: stitch the four zoom+1 child tiles of
/// (x, y) into one 512x512 display tile. Children are graded
/// 256x256 tiles in reading order (NW, NE, SW, SE). This is the
/// sharpness fix for high-DPI screens: OSM has no @2x tiles
/// (verified Dec 11, 2026: ...@2x.png returns HTTP 400), so the
/// only keyless sharper source is the next zoom level scaled
/// down into the same cell — real extra detail, never an upscale.
pub fn composite_children(children: [&GradedTile; 4]) -> Option<GradedTile> {
    if children.iter().any(|c| c.width != 256 || c.height != 256) {
        return None;
    }
    let mut pixels = vec![0u8; 512 * 512 * 3];
    for (i, child) in children.iter().enumerate() {
        let ox = (i % 2) * 256;
        let oy = (i / 2) * 256;
        for row in 0..256 {
            let src = row * 256 * 3;
            let dst = ((oy + row) * 512 + ox) * 3;
            pixels[dst..dst + 256 * 3]
                .copy_from_slice(&child.pixels[src..src + 256 * 3]);
        }
    }
    Some(GradedTile { width: 512, height: 512, pixels })
}

/// Which supersample factor a display cell needs (v0.3.25): the
/// cell's PHYSICAL pixel size is tile_px (logical) x display
/// scale. A 256 source stretched past 256 physical px is the
/// blur Yaro saw (typical phone: 137 logical x 2.625 scale =
/// ~360 physical px from a 256 tile, a 1.41x upscale). Factor 2
/// serves a 512 composite instead, so the source is always at
/// least the cell's physical size and the GPU only ever scales
/// DOWN. At zoom 19 there is no zoom+1, so factor stays 1.
pub fn supersample_factor(tile_px: f32, scale_factor: f32, zoom: u8) -> u32 {
    let physical = tile_px * scale_factor.max(0.5);
    if physical > 256.0 && zoom < 19 {
        2
    } else {
        1
    }
}

/// Fetch one DISPLAY tile at (zoom, x, y) with the given
/// supersample factor. Factor 1 is the plain tile; factor 2
/// fetches the four zoom+1 children (each disk-cache-first under
/// its own real zoom/x/y key, so no cache collision) and
/// composites them. All four children must land — a partial
/// composite would show a hard quadrant seam — with one retry
/// round for the missing ones.
pub fn fetch_display_tile(zoom: u8, x: u32, y: u32, factor: u32) -> Option<GradedTile> {
    if factor < 2 || zoom >= 19 {
        return fetch_tile_retry(zoom, x, y);
    }
    let coords = [
        (2 * x, 2 * y),
        (2 * x + 1, 2 * y),
        (2 * x, 2 * y + 1),
        (2 * x + 1, 2 * y + 1),
    ];
    let mut children: [Option<GradedTile>; 4] = [None, None, None, None];
    for round in 0..2 {
        for (i, (cx, cy)) in coords.iter().enumerate() {
            if children[i].is_none() {
                children[i] = fetch_tile(zoom + 1, *cx, *cy);
            }
        }
        if children.iter().all(|c| c.is_some()) {
            break;
        }
        if round == 0 {
            std::thread::sleep(std::time::Duration::from_millis(300));
        }
    }
    let [a, b, c, d] = children;
    composite_children([&a?, &b?, &c?, &d?])
}

/// Composite a display tile purely from the disk cache (no
/// network), for instant first frame / prefetch hits. Factor 1
/// reads the tile itself; factor 2 needs all four children.
pub fn cached_display_tile(zoom: u8, x: u32, y: u32, factor: u32) -> Option<GradedTile> {
    if factor < 2 || zoom >= 19 {
        let bytes = crate::cache::load_tile_bytes(zoom, x, y)?;
        return decode_tile_bytes(&bytes);
    }
    let coords = [
        (2 * x, 2 * y),
        (2 * x + 1, 2 * y),
        (2 * x, 2 * y + 1),
        (2 * x + 1, 2 * y + 1),
    ];
    let mut children = Vec::with_capacity(4);
    for (cx, cy) in coords {
        let bytes = crate::cache::load_tile_bytes(zoom + 1, cx, cy)?;
        children.push(decode_tile_bytes(&bytes)?);
    }
    composite_children([&children[0], &children[1], &children[2], &children[3]])
}

/// The 3x3 grid for the first-open view (Miami Beach, zoom 15
/// since v0.3.4), as (grid index, x, y) in reading order.
/// v0.3.3: the audit path for the first-open stall — tests
/// assert every index here is valid, in-range, and distinct,
/// and that the rightmost column (indices 2, 5, 8) is
/// x = centre + 1. v0.3.4: the same audit also proves every
/// cell shares ONE zoom — a column at a different zoom (e.g.
/// a stale tile from a zoom change) would render softer and
/// paler than its neighbours, which is exactly the hard
/// vertical seam the 0.3.3 Ramus test saw at x≈0.31.
pub fn first_open_grid() -> Vec<(usize, u32, u32)> {
    tile_grid(crate::map::DEFAULT_LAT, crate::map::DEFAULT_LON, crate::map::DEFAULT_ZOOM)
        .into_iter()
        .enumerate()
        .map(|(i, (x, y))| (i, x, y))
        .collect()
}

/// The tile URLs for the first-open view, in grid order.
pub fn first_open_tile_urls() -> Vec<String> {
    first_open_grid()
        .iter()
        .map(|(_, x, y)| tile_url(crate::map::DEFAULT_ZOOM, *x, *y))
        .collect()
}

/// Fetch one tile, with one quick retry after a short pause.
/// v0.2.3: the 0.2.2 Ramus test saw the right third of the map
/// blank for 6+ seconds on first open — a single slow/failed
/// fetch must not leave a hole in the map while the other tiles
/// are already up. v0.3.2: TWO attempts total, not three — the
/// 0.3.1 three-attempt version (3 x 5s timeout = up to 16s per
/// tile) is what let a throttled column sit pink for 7+ seconds
/// while the refresh's retry budget was already spent. The
/// real retry loop now lives in bridge.rs (TileLoadState):
/// a failed tile is re-fetched by a fresh refresh every 2s
/// until it lands, and the loading overlay stays up the whole
/// time — so a per-tile retry here only needs to cover a
/// single transient failure, not a throttle window.
pub fn fetch_tile_retry(zoom: u8, x: u32, y: u32) -> Option<GradedTile> {
    if let Some(tile) = fetch_tile(zoom, x, y) {
        return Some(tile);
    }
    std::thread::sleep(std::time::Duration::from_millis(300));
    fetch_tile(zoom, x, y)
}

/// Vibrant-grade a decoded image: boost saturation, lift a
/// little toward a light pink anchor, then stretch contrast,
/// so the map reads colourful and pink-toned instead of washed
/// out. v0.3.0 replaces the v0.2.x pastel grade (65%
/// desaturation + 45% lift toward pale warm-grey), which the
/// user called too pale and empty-looking. v0.3.4 tightens it
/// further: the 0.3.3 Ramus test found the map soft and washed
/// out at zoom 14, with a hard vertical seam — the left column
/// (grey mainland, dense streets) read noticeably paler and
/// softer than the centre column (saturated beach/water).
/// That seam is the grading, not a stale tile: the grade is
/// deterministic per pixel, so every column is graded
/// identically — but the old 12% pink lift washed GREY pixels
/// (roads, buildings, labels) toward pale pink-white while
/// leaving saturated blue/green almost untouched, so grey
/// content looked pale and its labels went faint. The fix:
/// pink lift 12% -> 5%, saturation 1.25x -> 1.18x, and a
/// 1.15x contrast stretch around mid-grey, so dark roads and
/// labels stay dark, light areas stay light, and grey no
/// longer washes out. Hue is preserved and chroma is boosted,
/// so water stays blue, parks stay green, and roads stay
/// bright — the map is still readable as a map, just sharper
/// and more vibrant, with the pink tint kept.
///
/// v0.3.5: one more grading pass on the seam — the 0.3.4
/// Ramus test still saw it faintly (left column slightly
/// paler/softer than centre, "SR 907" fuzzier than centre
/// labels). The remaining wash is the same mechanism: the
/// pink lift brightens near-grey pixels, and 1.15x contrast
/// is not enough to pull dark labels back down. So contrast
/// 1.15x -> 1.25x and saturation 1.18x -> 1.22x, while the
/// pink lift stays at 5%: a 3% lift was tried first and had
/// to be reverted — at 3% the pink tint on neutral grey is
/// sub-pixel (grey 128 graded to [132, 131, 132], red no
/// longer measurably above blue), so the tint the user asked
/// for would vanish. Pale grey still keeps its tone (max
/// channel under 225), dark labels get darker, and the pink
/// tint survives. The grade is still deterministic per pixel,
/// so no column can come out different from another.
pub fn grade_tile(img: &DynamicImage) -> GradedTile {
    let rgb = img.to_rgb8();
    let (width, height) = rgb.dimensions();
    let mut pixels = Vec::with_capacity((width * height * 3) as usize);
    for px in rgb.pixels() {
        pixels.extend_from_slice(&grade_pixel(px[0], px[1], px[2]));
    }
    GradedTile { width, height, pixels }
}

/// One pixel of the Vice City grade (v0.3.27). Yaro: the map
/// "still doesn't have the GTA 6 style exactly — close but not
/// really". The v0.3.5 grade (1.22x saturation, 5% pink lift,
/// 1.25x contrast) read as plain OSM with a pink wash. This
/// pass is a stylized game-map grade, original code only (no
/// Rockstar/GTA art, logos, or fonts — clean-room):
/// - saturation 1.22x -> 1.45x, so colours go neon-vivid;
/// - water (blue-dominant pixels, OSM ocean is a flat
///   170/211/223) is remapped toward saturated turquoise,
///   the Vice City sea, instead of pale grey-blue;
/// - green-dominant park pixels shift teal;
/// - split tone: purple shadows, pink highlights (the pink
///   lift now scales with luminance, so dark labels stay dark
///   and the grey-seam fix from v0.3.4/v0.3.5 still holds);
/// - contrast 1.22x keeps roads/labels crisp under the colour.
/// Deterministic per pixel, as always: no column can grade
/// differently from another. Honest limit: grading recolours
/// OSM's cartography, it cannot redraw it — label fonts and
/// road geometry stay OSM's.
pub fn grade_pixel(r: u8, g: u8, b: u8) -> [u8; 3] {
    let (r, g, b) = (r as f32, g as f32, b as f32);
    let lum = 0.299 * r + 0.587 * g + 0.114 * b;
    // Neon saturation around luminance.
    let mut out = [
        lum + (r - lum) * 1.45,
        lum + (g - lum) * 1.45,
        lum + (b - lum) * 1.45,
    ];
    // Water -> turquoise. Blueness: blue clearly above red and
    // at least level with green (OSM water, rivers, pools).
    let blueness = ((b - r) / 60.0).clamp(0.0, 1.0) * ((b - g + 30.0) / 60.0).clamp(0.0, 1.0);
    if blueness > 0.0 {
        let target = [46.0, 196.0, 214.0];
        let k = 0.55 * blueness;
        for i in 0..3 {
            out[i] = out[i] * (1.0 - k) + target[i] * k;
        }
    }
    // Parks -> teal-green.
    if g > r && g > b {
        out[2] += (g - b) * 0.18;
    }
    // Split tone: purple shadows, pink highlights. The pink
    // anchor lift scales with luminance so dark pixels are
    // barely lifted (labels stay dark — the seam fix).
    let shadow = (1.0 - lum / 255.0).clamp(0.0, 1.0);
    out[0] += 12.0 * shadow * shadow;
    out[2] += 8.0 * shadow * shadow;
    const ANCHOR: [f32; 3] = [255.0, 214.0, 236.0];
    let lift = 0.06 * (lum / 255.0).clamp(0.0, 1.0);
    for i in 0..3 {
        out[i] = out[i] * (1.0 - lift) + ANCHOR[i] * lift;
    }
    // Contrast around mid-grey, clamp.
    [
        (128.0 + (out[0] - 128.0) * 1.22).clamp(0.0, 255.0) as u8,
        (128.0 + (out[1] - 128.0) * 1.22).clamp(0.0, 255.0) as u8,
        (128.0 + (out[2] - 128.0) * 1.22).clamp(0.0, 255.0) as u8,
    ]
}

/// The 3x3 tile grid around a centre point, in reading order.
/// x wraps around the map, y is clamped to the valid tile range.
///
/// v0.3.6: this 3x3 grid is only correct when the rendered cells
/// are SQUARE (see tile_grid_sized). The old UI rendered the 9
/// tiles into 3 non-square cells (160x300px on a 480x900 phone)
/// with `image-fit: cover`, so each tile was scaled to cover the
/// cell and cropped horizontally — each column showed only the
/// centre slice of its tile at ~2.5x upscale, geographically
/// discontinuous between columns, blurry, and with a hard
/// tone/sharpness step at every column boundary (the 0.3.5 seam
/// at x~0.31: pale Soundscape Park left, crisp street grid
/// right). New renderers use tile_grid_sized, which returns a
/// grid sized to the actual map rectangle.
pub fn tile_grid(lat: f64, lon: f64, zoom: u8) -> Vec<(u32, u32)> {
    let (cx, cy) = latlon_to_tile(lat, lon, zoom);
    let max_tile = 2u32.pow(zoom as u32);
    (-1..=1)
        .flat_map(|dy| {
            (-1..=1).map(move |dx| {
                let x = (cx as i64 + dx).rem_euclid(max_tile as i64) as u32;
                let y = (cy as i64 + dy).clamp(0, max_tile as i64 - 1) as u32;
                (x, y)
            })
        })
        .collect()
}

/// How many square tile rows a map rectangle needs. Each tile is
/// `tile_px` wide; 3 columns are always rendered (the map is at
/// least one tile wide on any phone), and rows are chosen so the
/// tiles cover the full height, plus one spare row top and bottom
/// so a small pan never shows a blank strip before the next
/// refresh lands. The centre tile sits at row `rows / 2`.
pub fn rows_for_height(map_height_px: f32, tile_px: f32) -> usize {
    if tile_px <= 0.0 || map_height_px <= 0.0 {
        return 3;
    }
    ((map_height_px / tile_px).ceil() as usize + 2).max(3)
}

/// The tile grid for a map rectangle of square cells: 3 columns,
/// `rows` rows (from rows_for_height), in reading order. Every
/// tile is the SAME zoom, the SAME 256x256 size, from the SAME
/// source — no column is ever upscaled from a lower zoom or
/// rendered at a different scale. The centre tile is at
/// (col 1, row rows/2).
pub fn tile_grid_sized(lat: f64, lon: f64, zoom: u8, rows: usize) -> Vec<(u32, u32)> {
    let rows = rows.max(3);
    let (cx, cy) = latlon_to_tile(lat, lon, zoom);
    let max_tile = 2u32.pow(zoom as u32);
    let centre_row = (rows / 2) as i64;
    (0..rows as i64)
        .flat_map(|row| {
            (0..3i64).map(move |col| {
                let x = (cx as i64 + col - 1).rem_euclid(max_tile as i64) as u32;
                let y = (cy as i64 + row - centre_row).clamp(0, max_tile as i64 - 1) as u32;
                (x, y)
            })
        })
        .collect()
}

/// The tile grid for the v0.3.15 CENTRED map: 4 columns, `rows`
/// rows, in reading order. The centre tile is at (col 2, row
/// rows/2) — its top-left corner sits at
/// (win_w/2 - frac_x * tile_px, win_h/2 - frac_y * tile_px) in
/// the UI (see bridge.rs refresh_tiles), so the centre lat/lon
/// sits exactly at the screen centre, fractional tile offset
/// included. Four columns, not three: a fractional offset
/// always leaves a gap on one side of a 3-tile-wide window
/// (the centre tile covers [win_w/2 - frac*tile_px,
/// win_w/2 + (1-frac)*tile_px], so the neighbour on the far
/// side ends short of the screen edge by frac*tile_px), while
/// 4 columns always cover it with up to one spare tile. Every
/// tile is the SAME zoom, the SAME 256x256 size, from the SAME
/// source — the seam guarantees of tile_grid_sized still hold.
/// v0.3.15: this replaces tile_grid_sized as the rendered
/// grid; tile_grid_sized stays for the first-open audit tests.
pub fn tile_grid_centred(lat: f64, lon: f64, zoom: u8, rows: usize) -> Vec<(u32, u32)> {
    tile_grid_centred_cols(lat, lon, zoom, rows, 4)
}

/// v0.3.25: centred grid with a dynamic column count. Phones use
/// 5 columns now (one more spare than 0.3.24's 4 — that missing
/// spare was the thin pink strip at the right edge after panning
/// east); tablets/foldables use more, because the tile cell is
/// capped instead of stretching 3 tiles across the display. The
/// centre tile sits at (cols/2, rows/2) and its top-left corner
/// is placed so the centre lat/lon is exactly at screen centre.
pub fn tile_grid_centred_cols(
    lat: f64,
    lon: f64,
    zoom: u8,
    rows: usize,
    cols: usize,
) -> Vec<(u32, u32)> {
    let rows = rows.max(3);
    let cols = cols.max(4);
    let (cx, cy) = latlon_to_tile(lat, lon, zoom);
    let max_tile = 2u32.pow(zoom as u32);
    let centre_row = (rows / 2) as i64;
    let centre_col = (cols / 2) as i64;
    (0..rows as i64)
        .flat_map(|row| {
            (0..cols as i64).map(move |col| {
                let x = (cx as i64 + col - centre_col).rem_euclid(max_tile as i64) as u32;
                let y = (cy as i64 + row - centre_row).clamp(0, max_tile as i64 - 1) as u32;
                (x, y)
            })
        })
        .collect()
}

/// How many tile columns a map rectangle needs (v0.3.25): enough
/// to cover the width plus one spare column on EACH side, so a
/// fractional centre offset and a pan/fling never expose the
/// grid edge. Minimum 5.
pub fn cols_for_width(map_width_px: f32, tile_px: f32) -> usize {
    if tile_px <= 0.0 || map_width_px <= 0.0 {
        return 5;
    }
    ((map_width_px / tile_px).ceil() as usize + 2).max(5)
}

/// A blank tile, used while a real tile is loading. v0.3.0: soft
/// pink (#ffe4ee, the grading anchor), not the old pale beige.
/// v0.3.1: it is a faint GRID, not a solid pink slab — the 0.3.0
/// first open left a solid pink third of the map, which read as
/// "empty pink screen". A grid reads as "map still loading",
/// and the loading overlay (bridge.rs) now stays up while any
/// tile is still missing or being retried.
pub fn blank_tile() -> GradedTile {
    let mut pixels = Vec::with_capacity(256 * 256 * 3);
    for y in 0..256 {
        for x in 0..256 {
            // Faint 32px grid lines in a slightly deeper pink.
            let grid = x % 32 == 0 || y % 32 == 0;
            if grid {
                pixels.extend_from_slice(&[242, 198, 216]);
            } else {
                pixels.extend_from_slice(&[255, 228, 238]);
            }
        }
    }
    GradedTile { width: 256, height: 256, pixels }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tile_grid_is_3x3_and_wraps() {
        let grid = tile_grid(25.7907, -80.1300, 14);
        assert_eq!(grid.len(), 9);
        // Centre tile is the 5th entry.
        let (cx, cy) = latlon_to_tile(25.7907, -80.1300, 14);
        assert_eq!(grid[4], (cx, cy));
    }

    #[test]
    fn rows_for_height_covers_tall_phone_with_spare_rows() {
        // 480x900 phone, tile_px = 480/3 = 160: 900/160 = 5.625,
        // ceil 6 + 2 spare = 8 rows. Centre tile at row 4.
        assert_eq!(rows_for_height(900.0, 160.0), 8);
        // A short map still gets at least 3 rows.
        assert_eq!(rows_for_height(100.0, 160.0), 3);
        assert_eq!(rows_for_height(0.0, 160.0), 3);
    }

    #[test]
    fn tile_grid_sized_columns_are_same_zoom_same_size_no_upscale() {
        // v0.3.6 seam test: every column of the rendered grid
        // must use the SAME zoom and the SAME tile size — no
        // column may be served from a lower zoom or upscaled.
        // tile_grid_sized takes ONE zoom for the whole grid and
        // returns tiles of one size by construction; this test
        // pins that contract at the exact 0.3.5 seam geometry
        // (Miami Beach, zoom 15, 480x900 phone).
        let rows = rows_for_height(900.0, 160.0);
        let grid = tile_grid_sized(25.7907, -80.1300, 15, rows);
        assert_eq!(grid.len(), 3 * rows);
        let (cx, cy) = latlon_to_tile(25.7907, -80.1300, 15);
        // Centre tile at (col 1, row rows/2).
        assert_eq!(grid[(rows / 2) * 3 + 1], (cx, cy));
        // Left column is centre x - 1, right column centre x + 1,
        // at every row — the same zoom, adjacent tiles, no gaps.
        for row in 0..rows {
            let left = grid[row * 3];
            let centre = grid[row * 3 + 1];
            let right = grid[row * 3 + 2];
            assert_eq!(centre.0, left.0.wrapping_add(1), "row {row}: centre x must be left x + 1");
            assert_eq!(right.0, centre.0.wrapping_add(1), "row {row}: right x must be centre x + 1");
            assert_eq!(left.1, centre.1, "row {row}: left y must equal centre y");
            assert_eq!(right.1, centre.1, "row {row}: right y must equal centre y");
        }
        // Rows step by exactly 1 in y — no row is a repeat or a
        // skip (a repeated row would be an upscaled lower zoom).
        for row in 1..rows {
            assert_eq!(grid[row * 3 + 1].1, grid[(row - 1) * 3 + 1].1 + 1, "row {row} y must step by 1");
        }
    }

    #[test]
    fn tile_grid_centred_has_four_columns_and_centre_at_col_two() {
        // v0.3.15: the centred grid is 4 columns x rows, centre
        // tile at (col 2, row rows/2) — the tile the centre
        // lat/lon sits in. Columns step by exactly 1 in x, rows
        // by exactly 1 in y, all one zoom, no gaps or repeats.
        let rows = rows_for_height(900.0, 160.0);
        let grid = tile_grid_centred(25.7907, -80.1300, 15, rows);
        assert_eq!(grid.len(), 4 * rows, "centred grid must be 4 columns x rows");
        let (cx, cy) = latlon_to_tile(25.7907, -80.1300, 15);
        assert_eq!(grid[(rows / 2) * 4 + 2], (cx, cy), "centre tile must be col 2, row rows/2");
        for row in 0..rows {
            for col in 0..4 {
                let (x, y) = grid[row * 4 + col];
                assert_eq!(x, (cx as i64 + col as i64 - 2).rem_euclid(1 << 15) as u32, "row {row} col {col} x");
                assert_eq!(y, cy + row as u32 - (rows / 2) as u32, "row {row} col {col} y");
            }
        }
        // The 3-column grid and the centred grid agree on the
        // centre tile — only the column count and the anchor
        // changed, not the tiles themselves.
        let sized = tile_grid_sized(25.7907, -80.1300, 15, rows);
        assert_eq!(sized[(rows / 2) * 3 + 1], (cx, cy));
    }

    #[test]
    fn vibrant_grade_keeps_colour_vivid_and_tints_grey_pink() {
        // v0.3.0: the grade must BOOST colour, not wash it out.
        // Pure red stays vivid red (not desaturated toward grey).
        let mut red = image::RgbImage::new(1, 1);
        red.put_pixel(0, 0, image::Rgb([255, 0, 0]));
        let graded = grade_tile(&DynamicImage::ImageRgb8(red));
        assert_eq!(graded.width, 1);
        assert_eq!(graded.height, 1);
        assert!(graded.pixels[0] > 200, "red must stay vivid, got {:?}", graded.pixels);
        assert!(graded.pixels[1] < 60, "red's green channel must stay low, got {:?}", graded.pixels);
        assert!(graded.pixels[2] < 60, "red's blue channel must stay low, got {:?}", graded.pixels);
        // Water blue stays blue (blue channel still the largest).
        let mut water = image::RgbImage::new(1, 1);
        water.put_pixel(0, 0, image::Rgb([170, 211, 223]));
        let graded = grade_tile(&DynamicImage::ImageRgb8(water));
        assert!(graded.pixels[2] > graded.pixels[0], "water must stay blue, got {:?}", graded.pixels);
        assert!(graded.pixels[2] > 170, "water must not wash out, got {:?}", graded.pixels);
        // A neutral mid-grey picks up the pink tint (red first).
        let mut grey = image::RgbImage::new(1, 1);
        grey.put_pixel(0, 0, image::Rgb([128, 128, 128]));
        let graded = grade_tile(&DynamicImage::ImageRgb8(grey));
        assert!(graded.pixels[0] > graded.pixels[1], "grey must tint pink (r > g), got {:?}", graded.pixels);
        assert!(graded.pixels[0] > graded.pixels[2], "grey must tint pink (r > b), got {:?}", graded.pixels);
        // Black stays black (v0.3.4, still true in v0.3.5):
        // the 5% pink lift would raise it to ~13, but the
        // 1.25x contrast stretch around mid-grey pushes it
        // back to 0 — dark stays dark, which is exactly the
        // contrast fix.
        let black = DynamicImage::new_rgb8(1, 1);
        let graded = grade_tile(&black);
        assert!(graded.pixels[0] < 60, "black must stay dark, got {:?}", graded.pixels);
    }

    #[test]
    fn grade_keeps_dark_roads_dark_and_grey_unwashed() {
        // v0.3.4 seam/blur fix (tightened in v0.3.5): the old
        // 12% pink lift washed grey content (roads, buildings,
        // labels — the whole left column at first open) toward
        // pale pink-white, while saturated water/parks stayed
        // vivid, so the left column read paler and softer with
        // a hard seam at the column boundary. Dark pixels must
        // stay dark and mid-grey must not wash toward white.
        let mut road = image::RgbImage::new(1, 1);
        road.put_pixel(0, 0, image::Rgb([60, 60, 60]));
        let graded = grade_tile(&DynamicImage::ImageRgb8(road));
        for (i, v) in graded.pixels.iter().enumerate() {
            assert!(*v < 80, "dark road pixel channel {i} must stay dark, got {:?}", graded.pixels);
        }
        let mut grey = image::RgbImage::new(1, 1);
        grey.put_pixel(0, 0, image::Rgb([128, 128, 128]));
        let graded = grade_tile(&DynamicImage::ImageRgb8(grey));
        let max = *graded.pixels.iter().max().unwrap();
        assert!(max < 170, "mid-grey must not wash toward white, got {:?}", graded.pixels);
        // The grade is column-independent: the same input
        // grades identically no matter which grid column the
        // tile belongs to, so no column can come out paler
        // than another from the grading itself.
        let a = grade_tile(&DynamicImage::ImageRgb8({
            let mut img = image::RgbImage::new(1, 1);
            img.put_pixel(0, 0, image::Rgb([100, 120, 140]));
            img
        }));
        let b = grade_tile(&DynamicImage::ImageRgb8({
            let mut img = image::RgbImage::new(1, 1);
            img.put_pixel(0, 0, image::Rgb([100, 120, 140]));
            img
        }));
        assert_eq!(a.pixels, b.pixels, "grading must be deterministic per pixel");
    }

    #[test]
    fn grade_keeps_pale_grey_tone_without_washing_white() {
        // v0.3.5 seam pass: the 0.3.4 Ramus test still saw the
        // left column faintly paler than the centre — pale grey
        // (light roads, buildings, the mainland background)
        // drifting toward pink-white at the column boundary.
        // A pale grey pixel must keep its tone (not wash past
        // 225), keep the pink tint (red the largest channel),
        // and a dark label pixel must get darker, not lighter,
        // so the seam has nothing to step across.
        let mut pale = image::RgbImage::new(1, 1);
        pale.put_pixel(0, 0, image::Rgb([200, 200, 200]));
        let graded = grade_tile(&DynamicImage::ImageRgb8(pale));
        let max = *graded.pixels.iter().max().unwrap();
        assert!(max < 225, "pale grey must not wash toward white, got {:?}", graded.pixels);
        assert!(graded.pixels[0] >= graded.pixels[1] && graded.pixels[0] >= graded.pixels[2],
            "pale grey must keep the pink tint (r largest), got {:?}", graded.pixels);
        let mut label = image::RgbImage::new(1, 1);
        label.put_pixel(0, 0, image::Rgb([40, 40, 40]));
        let graded = grade_tile(&DynamicImage::ImageRgb8(label));
        assert!(graded.pixels.iter().all(|v| *v < 60),
            "dark label pixels must stay dark, got {:?}", graded.pixels);
        // And the same pale-grey input grades identically
        // wherever it sits in the grid — left, centre, or
        // right column — so no tone step can appear at a
        // column boundary from the grading itself.
        let mk = |v: u8| {
            let mut img = image::RgbImage::new(1, 1);
            img.put_pixel(0, 0, image::Rgb([v, v, v]));
            grade_tile(&DynamicImage::ImageRgb8(img))
        };
        assert_eq!(mk(200).pixels, mk(200).pixels, "same input must grade the same in any column");
    }

    #[test]
    fn vice_city_grade_turquoise_water_and_neon_colour() {
        // v0.3.27: OSM ocean (170,211,223) must come out
        // saturated turquoise, not pale grey-blue: green and
        // blue both high, red clearly dropped.
        let ocean = grade_pixel(170, 211, 223);
        assert!(ocean[1] > 200 && ocean[2] > 220, "water must be turquoise, got {ocean:?}");
        assert!(ocean[0] < 150, "water red must drop, got {ocean:?}");
        // Park green stays green-dominant and vivid.
        let park = grade_pixel(205, 235, 176);
        assert!(park[1] > park[0] && park[1] > park[2], "park must stay green, got {park:?}");
        // Mid-grey keeps the pink tint (red largest) — the
        // split tone must not flip it purple-grey.
        let grey = grade_pixel(128, 128, 128);
        assert!(grey[0] > grey[1] && grey[0] > grey[2], "grey must tint pink, got {grey:?}");
    }

    #[test]
    fn blank_tile_is_soft_pink() {
        let t = blank_tile();
        assert_eq!((t.width, t.height), (256, 256));
        assert_eq!(t.pixels.len(), 256 * 256 * 3);
        // Soft pink anchor #ffe4ee, not the old pale beige.
        // (0,0) is a grid intersection, so check a cell interior.
        let mid = (16 * 256 + 16) * 3;
        assert_eq!(&t.pixels[mid..mid + 3], &[255, 228, 238]);
        assert!(t.pixels[mid] > t.pixels[mid + 1] && t.pixels[mid] > t.pixels[mid + 2], "blank tile must read pink");
        // v0.3.1: the grid lines must be visibly different from
        // the fill, so a missing tile reads as a loading grid,
        // not a solid pink slab.
        let line = (0 * 256 + 32) * 3;
        assert_ne!(&t.pixels[line..line + 3], &[255, 228, 238], "grid line must differ from fill");
    }

    #[test]
    fn first_open_grid_indices_are_valid_distinct_and_right_column_correct() {
        // v0.3.3 audit for the first-open pink third: compute
        // the actual 3x3 grid for the first-open view and prove
        // the indices are right — no off-by-one, no wrong x.
        let grid = first_open_grid();
        assert_eq!(grid.len(), 9, "first-open grid must be 3x3");
        // All (x, y) distinct, all in range for zoom 15.
        let mut cells: Vec<(u32, u32)> = grid.iter().map(|(_, x, y)| (*x, *y)).collect();
        cells.sort();
        cells.dedup();
        assert_eq!(cells.len(), 9, "grid cells must all be distinct, got {grid:?}");
        let max_tile = 2u32.pow(crate::map::DEFAULT_ZOOM as u32);
        for (_, x, y) in &grid {
            assert!(*x < max_tile && *y < max_tile, "tile ({x}, {y}) out of range for zoom 15");
        }
        // v0.3.4: every cell shares the ONE default zoom — a
        // column at a different zoom would render at a
        // different resolution and read softer/paler, i.e. the
        // hard seam at x≈0.31 in the 0.3.3 Ramus screenshots.
        assert_eq!(crate::map::DEFAULT_ZOOM, 15, "first-open zoom must be 15 (sharp), not 14");
        // Centre tile is index 4, and the rightmost column
        // (indices 2, 5, 8) is exactly centre x + 1.
        let (cx, cy) = latlon_to_tile(crate::map::DEFAULT_LAT, crate::map::DEFAULT_LON, crate::map::DEFAULT_ZOOM);
        assert_eq!(grid[4], (4, cx, cy), "centre tile must be index 4, got {:?}", grid[4]);
        for i in [2usize, 5, 8] {
            assert_eq!(grid[i].1, cx + 1, "right-column index {i} must be centre x + 1, got {:?}", grid[i]);
            assert_eq!(grid[i].2, cy + (i / 3) as u32 - 1, "right-column index {i} row must match, got {:?}", grid[i]);
        }
        // The URLs for that column are the real OSM URLs for
        // those exact tiles — no wrong host, no query string.
        let urls = first_open_tile_urls();
        assert_eq!(urls.len(), 9);
        for i in [2usize, 5, 8] {
            assert_eq!(
                urls[i],
                format!("https://tile.openstreetmap.org/15/{}/{}.png", cx + 1, grid[i].2),
                "right-column URL for index {i} is wrong"
            );
        }
        // And the right column at first open is ocean: its tiles
        // are legitimately tiny, so the grid must not depend on
        // any minimum byte size to be valid.
        assert_eq!(cx, 9090, "first-open centre x (Miami Beach, zoom 15)");
        assert_eq!(cy, 13952, "first-open centre y (Miami Beach, zoom 15)");
    }

    #[test]
    fn decode_accepts_tiny_solid_ocean_tile() {
        // v0.3.3 root cause, proven in a unit test: OSM serves
        // the Atlantic Ocean tiles east of Miami Beach as a
        // solid-colour PNG (170, 211, 223) — 103 bytes on the
        // wire. The old <1000-byte guard threw those away as
        // "placeholders", so the right column could never load.
        // Encode the same solid tile here and prove it decodes.
        // The exact bytes OSM serves for 14/4546/6976 (fetched
        // Dec 10, 2026): a 103-byte palette PNG, 256x256, one
        // colour (170, 211, 223) — solid Atlantic water. Embed
        // those bytes here, so the test proves the real wire
        // tile decodes instead of relying on the `image`
        // crate's own (unoptimised, 1593-byte) PNG encoder.
        let buf: &[u8] = &[
            137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 1, 0, 0, 0, 1, 0, 1, 3, 0, 0, 0, 102, 188, 58, 37, 0, 0, 0, 3, 80, 76, 84, 69, 170, 211, 223, 207, 236, 188, 245, 0, 0, 0, 31, 73, 68, 65, 84, 104, 67, 237, 193, 1, 13, 0, 0, 0, 194, 160, 247, 79, 109, 14, 55, 160, 0, 0, 0, 0, 0, 0, 0, 0, 190, 13, 33, 0, 0, 1, 203, 227, 61, 30, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
        ];
        assert_eq!(buf.len(), 103, "the real ocean tile is 103 bytes");
        let graded = decode_tile_bytes(buf).expect("a tiny solid 256x256 tile must decode");
        assert_eq!((graded.width, graded.height), (256, 256));
        // It grades to water blue, not to the pink blank tile.
        assert!(graded.pixels[2] > graded.pixels[0], "ocean tile must stay blue, got {:?}", &graded.pixels[..3]);
        // Garbage and wrong-size images are still rejected.
        assert!(decode_tile_bytes(b"not a png at all").is_none());
        assert!(decode_tile_bytes(&buf[..buf.len() / 2]).is_none(), "truncated PNG must not decode");
        use std::io::Cursor;
        let mut small = image::RgbImage::new(128, 128);
        for px in small.pixels_mut() {
            *px = image::Rgb([170, 211, 223]);
        }
        let mut small_buf: Vec<u8> = Vec::new();
        DynamicImage::ImageRgb8(small).write_to(&mut Cursor::new(&mut small_buf), image::ImageFormat::Png).unwrap();
        assert!(decode_tile_bytes(&small_buf).is_none(), "a 128x128 image is not a tile");
    }

    #[test]
    fn upscale_parent_tile_crops_the_right_quadrant_and_doubles_it() {
        // A synthetic parent: each quadrant a distinct colour.
        let mut pixels = vec![0u8; 256 * 256 * 3];
        let paint = |pixels: &mut Vec<u8>, x0: usize, y0: usize, rgb: [u8; 3]| {
            for y in y0..y0 + 128 {
                for x in x0..x0 + 128 {
                    let i = (y * 256 + x) * 3;
                    pixels[i] = rgb[0];
                    pixels[i + 1] = rgb[1];
                    pixels[i + 2] = rgb[2];
                }
            }
        };
        paint(&mut pixels, 0, 0, [255, 0, 0]);
        paint(&mut pixels, 128, 0, [0, 255, 0]);
        paint(&mut pixels, 0, 128, [0, 0, 255]);
        paint(&mut pixels, 128, 128, [255, 255, 0]);
        let parent = GradedTile { width: 256, height: 256, pixels };
        // Child (1, 0) is the top-right quadrant -> green.
        let up = upscale_parent_tile(&parent, 1, 0);
        assert_eq!((up.width, up.height), (256, 256));
        assert_eq!(&up.pixels[..3], &[0, 255, 0]);
        assert_eq!(&up.pixels[(255 * 256 + 255) * 3..][..3], &[0, 255, 0]);
        // Child (0, 1) is the bottom-left quadrant -> blue.
        let up2 = upscale_parent_tile(&parent, 0, 1);
        assert_eq!(&up2.pixels[..3], &[0, 0, 255]);
        // Child (1, 1) is the bottom-right quadrant -> yellow.
        let up3 = upscale_parent_tile(&parent, 1, 1);
        assert_eq!(&up3.pixels[..3], &[255, 255, 0]);
    }

    #[test]
    #[ignore]
    fn live_osm_tile_fetches_and_grades() {
        // Live network test — run explicitly with
        // `cargo test -- --ignored`. Verifies the OSM tile URL
        // actually serves a real 256x256 tile, not a placeholder.
        let tile = fetch_tile(14, 4458, 6715).expect("OSM tile should fetch");
        assert_eq!((tile.width, tile.height), (256, 256));
    }

    #[test]
    fn supersample_factor_matches_physical_cell_size() {
        // Ramus-like device: 142 logical x 1.69 = ~240 physical,
        // 256 source already covers it -> factor 1.
        assert_eq!(supersample_factor(142.0, 1.69, 15), 1);
        // Typical high-DPI phone: 137 x 2.625 = ~360 physical,
        // 256 source was a 1.41x upscale (the blur) -> factor 2.
        assert_eq!(supersample_factor(137.0, 2.625, 15), 2);
        // Tablet capped tile: 176 x 2 = 352 physical -> factor 2.
        assert_eq!(supersample_factor(176.0, 2.0, 15), 2);
        // Desktop 480x900 at scale 1: 160 physical -> factor 1.
        assert_eq!(supersample_factor(160.0, 1.0, 15), 1);
        // Zoom 19 has no zoom+1 children.
        assert_eq!(supersample_factor(176.0, 3.0, 19), 1);
    }

    #[test]
    fn composite_children_places_quadrants() {
        let solid = |v: u8| GradedTile {
            width: 256,
            height: 256,
            pixels: vec![v; 256 * 256 * 3],
        };
        let (a, b, c, d) = (solid(10), solid(20), solid(30), solid(40));
        let comp = composite_children([&a, &b, &c, &d]).expect("composite");
        assert_eq!((comp.width, comp.height), (512, 512));
        let px = |x: usize, y: usize| comp.pixels[(y * 512 + x) * 3];
        assert_eq!(px(0, 0), 10);
        assert_eq!(px(511, 0), 20);
        assert_eq!(px(0, 511), 30);
        assert_eq!(px(511, 511), 40);
        assert_eq!(px(255, 255), 10);
        assert_eq!(px(256, 256), 40);
    }

    #[test]
    fn dynamic_cols_cover_phone_and_tablet() {
        // Phone 480/160 = 3 visible + 2 spare = 5 (was 4: the
        // right-edge pink strip).
        assert_eq!(cols_for_width(480.0, 160.0), 5);
        // Tablet 1280/176 = 7.27 visible -> ceil 8 + 2 = 10.
        assert_eq!(cols_for_width(1280.0, 176.0), 10);
        let grid = tile_grid_centred_cols(25.7617, -80.1918, 15, 8, 10);
        assert_eq!(grid.len(), 80);
        let (cx, cy) = latlon_to_tile(25.7617, -80.1918, 15);
        // Centre tile at (col 5, row 4).
        assert_eq!(grid[4 * 10 + 5], (cx, cy));
        // Legacy 4-col grid unchanged.
        assert_eq!(tile_grid_centred(25.7617, -80.1918, 15, 8).len(), 32);
    }

    #[test]
    fn upscale_parent_handles_512_composite() {
        let parent = GradedTile {
            width: 512,
            height: 512,
            pixels: vec![7u8; 512 * 512 * 3],
        };
        let child = upscale_parent_tile(&parent, 3, 5);
        assert_eq!((child.width, child.height), (512, 512));
        assert!(child.pixels.iter().all(|&v| v == 7));
    }
}

