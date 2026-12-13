// Quest Drop — persistent on-disk cache (v0.3.23)
// Copyright (c) 2026 RaggedyBlueBox
// SPDX-License-Identifier: MIT
//
// Google/Apple Maps style: the app remembers where you left off and
// reuses what it already knows, so repeat actions feel instant and
// the map is loaded the moment the app opens — with NO loading UI
// at all (v0.3.23 removed "Loading map..." entirely; tiles simply
// appear as they arrive, over the map background or a cached
// lower-zoom tile scaled up).
//
// What lives on disk (all under the app-private data dir — Android
// internal storage, or $QUEST_DROP_DATA_DIR / ./quest-drop-data on
// desktop — so it survives the app being closed and reopened):
//   cache/vector/<z>/<x>/<y>.pbf  raw OpenFreeMap vector tile
//                                 bytes, 1600-file / 48MB cap
//                                 (v0.3.29 vector map; ambient
//                                 cache of viewed tiles only)
//   cache/vector-template.json    discovered tile URL template
//   cache/map-theme.txt           day/night choice (v0.3.29)
//   cache/last-view.json          {lat, lon, zoom} of the last view
//   cache/reverse.json            reverse-geocode labels, keyed by
//                                 lat,lon rounded to 5 decimals
//   cache/search.json             Nominatim suggestions for recent
//                                 queries, 7-day TTL
//
// Bounds (v0.3.25 smart cache, Yaro: "cache the places we've
// been to, especially where the person left off"): tiles are
// capped by file count AND bytes, evicting LEAST-RECENTLY-USED
// first — every cache hit refreshes the file's mtime, so places
// actually revisited keep protecting themselves, and the tiles
// around the last-viewed place are PINNED and never evicted.
// Reverse labels (200) and search (50, 7-day TTL) are LRU too:
// a hit moves the entry to the recent end. Room/quest data is already local and is never
// cached here — freshness only matters for map/place data, and a
// stale tile or label is harmless (the real tile/label is still
// fetched in the background and swaps in).

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::map::{latlon_to_tile, reverse_geocode_blocking, search_places_blocking, Place};
use crate::storage::default_data_dir;

/// Max vector tile files kept on disk (v0.3.29). A z14 city
/// tile is ~80-200KB of .pbf, so the byte cap below is the real
/// bound; the file cap keeps directory scans cheap. Ambient
/// cache of viewed tiles only — OpenFreeMap offline guidance
/// (3,000 tiles / 50MB per download) is respected by never
/// bulk-prefetching beyond the visible ring.
pub const MAX_DISK_TILES: usize = 1600;
/// Hard byte cap for the tile cache (~48MB).
pub const MAX_DISK_TILE_BYTES: u64 = 48 * 1024 * 1024;
/// Max reverse-geocode labels kept.
pub const MAX_REVERSE_ENTRIES: usize = 200;
/// Max cached search queries kept.
pub const MAX_SEARCH_ENTRIES: usize = 50;
/// Search cache TTL: 7 days.
pub const SEARCH_TTL_SECS: u64 = 7 * 24 * 60 * 60;

pub fn cache_dir() -> PathBuf {
    default_data_dir().join("cache")
}

fn tiles_dir() -> PathBuf {
    cache_dir().join("vector")
}

fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

// ---------------------------------------------------------------- tiles

fn tile_path(zoom: u8, x: u32, y: u32) -> PathBuf {
    tiles_dir().join(zoom.to_string()).join(x.to_string()).join(format!("{y}.pbf"))
}

/// Load one tile's raw PNG bytes from the disk cache, if present.
/// v0.3.25 smart cache: a hit refreshes the file's mtime (at most
/// hourly, to avoid write churn) so eviction is least-recently-
/// USED, not oldest-written — the old code never touched mtime on
/// a hit, so a place visited every day could still be evicted
/// ahead of a place visited once yesterday.
pub fn load_vector_bytes(zoom: u8, x: u32, y: u32) -> Option<Vec<u8>> {
    let path = tile_path(zoom, x, y);
    let bytes = std::fs::read(&path).ok()?;
    if let Ok(meta) = std::fs::metadata(&path) {
        let stale = meta
            .modified()
            .ok()
            .and_then(|t| t.elapsed().ok())
            .map(|age| age.as_secs() > 3600)
            .unwrap_or(false);
        if stale {
            if let Ok(f) = std::fs::OpenOptions::new().write(true).open(&path) {
                let _ = f.set_modified(SystemTime::now());
            }
        }
    }
    Some(bytes)
}

/// Remove one cached tile (corrupt-file cleanup, v0.3.25).
pub fn remove_vector_bytes(zoom: u8, x: u32, y: u32) {
    let _ = std::fs::remove_file(tile_path(zoom, x, y));
}

/// Save one tile's raw PNG bytes to the disk cache (best effort —
/// a full or unwritable disk must never break the map). Eviction
/// is throttled: scanning 2400 files after every one of the four
/// child-tile writes of a supersampled cell would waste the
/// fetch workers' time, so it runs at most once a minute (and
/// once at launch via evict_tiles_now).
pub fn save_vector_bytes(zoom: u8, x: u32, y: u32, bytes: &[u8]) {
    let dir = tiles_dir().join(zoom.to_string()).join(x.to_string());
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let path = dir.join(format!("{y}.pbf"));
    if std::fs::write(&path, bytes).is_err() {
        return;
    }
    static LAST_EVICT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let now = now_secs();
    let last = LAST_EVICT.load(std::sync::atomic::Ordering::Relaxed);
    if now.saturating_sub(last) >= 60 {
        LAST_EVICT.store(now, std::sync::atomic::Ordering::Relaxed);
        evict_tiles_if_needed();
    }
}

/// All tile PNG files under the disk cache, with mtime + size.
/// Iterative (a stack), so no recursive closure is needed.
fn list_disk_tiles() -> Vec<(u64, u64, PathBuf)> {
    let mut files: Vec<(u64, u64, PathBuf)> = Vec::new();
    let mut stack = vec![tiles_dir()];
    while let Some(d) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(d) else { continue };
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().map(|e| e == "pbf").unwrap_or(false) {
                let meta = e.metadata().ok();
                let mtime = meta
                    .as_ref()
                    .and_then(|m| m.modified().ok())
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                let size = meta.map(|m| m.len()).unwrap_or(0);
                files.push((mtime, size, p));
            }
        }
    }
    files
}

/// Tiles that must NEVER be evicted: everything needed to draw
/// the place the person left off instantly on relaunch — the
/// visible grid + ring around the last view at its zoom, the
/// zoom+1 children a supersampled cell needs, and the zoom-1
/// parents used as placeholders.
fn pinned_tile_paths() -> HashSet<PathBuf> {
    let mut pinned = HashSet::new();
    let Some(view) = load_last_view() else { return pinned };
    // v0.3.29: vector source zooms cap at 14 — pin the source
    // tiles the last view renders from, plus one zoom out.
    let source_zoom = view.zoom.min(crate::vector::SOURCE_MAX_ZOOM);
    for zoom in [source_zoom.saturating_sub(1), source_zoom] {
        let (cx, cy) = latlon_to_tile(view.lat, view.lon, zoom);
        let max_tile = 2i64.pow(zoom as u32);
        // +-6 x, +-8 y covers the widest tablet grid + ring at
        // the base zoom and the doubled child grid at zoom+1.
        for dx in -6i64..=6 {
            for dy in -8i64..=8 {
                let x = (cx as i64 + dx).rem_euclid(max_tile) as u32;
                let y = (cy as i64 + dy).clamp(0, max_tile - 1) as u32;
                pinned.insert(tile_path(zoom, x, y));
            }
        }
    }
    pinned
}

/// Run eviction now (launch + tests). LRU-first among unpinned
/// tiles until both caps hold; pinned last-view tiles stay even
/// if that leaves the cache over cap (bounded by the pin set).
pub fn evict_tiles_now() {
    evict_tiles_if_needed();
}

fn evict_tiles_if_needed() {
    let mut files = list_disk_tiles();
    let total_bytes: u64 = files.iter().map(|(_, size, _)| *size).sum();
    if files.len() <= MAX_DISK_TILES && total_bytes <= MAX_DISK_TILE_BYTES {
        return;
    }
    let pinned = pinned_tile_paths();
    // Least-recently-used first (mtime is refreshed on every hit).
    files.sort_by_key(|(mtime, _, _)| *mtime);
    let mut count = files.len();
    let mut bytes = total_bytes;
    for (_, size, path) in &files {
        if count <= MAX_DISK_TILES && bytes <= MAX_DISK_TILE_BYTES {
            break;
        }
        if pinned.contains(path) {
            continue;
        }
        if std::fs::remove_file(path).is_ok() {
            count -= 1;
            bytes = bytes.saturating_sub(*size);
        }
    }
}

/// How many tiles are on disk (diagnostic / tests).
pub fn disk_vector_count() -> usize {
    list_disk_tiles().len()
}

// ------------------------------------------------------- rendered cells
//
// v0.3.33: rendered-cell disk cache. Before this, only the
// source .pbf was cached — every relaunch, theme toggle back,
// and pan revisit re-rendered all ~40 cells on CPU (the
// "loads in super slowly" half of Yaro's report), even though
// the exact pixels were already known. Now the rendered RGB
// cell is stored deflated and served straight from disk.
// Key includes theme, zoom, label-scale bucket and render
// size, plus a style version so a style change never serves
// stale pixels. Caps: 900 files / 64MB, LRU by mtime.

pub const RENDER_CACHE_VERSION: u32 = 2;
pub const MAX_RENDERED_CELLS: usize = 900;
pub const MAX_RENDERED_BYTES: u64 = 64 * 1024 * 1024;

fn rendered_path(theme: u8, zoom: u8, x: u32, y: u32, bucket: u8, render_px: u32) -> PathBuf {
    cache_dir()
        .join("rendered")
        .join(format!("v{RENDER_CACHE_VERSION}"))
        .join(theme.to_string())
        .join(zoom.to_string())
        .join(format!("{bucket}_{render_px}"))
        .join(x.to_string())
        .join(format!("{y}.rgbz"))
}

/// Load a rendered cell's RGB pixels from disk, if present
/// and exactly the expected size. Corrupt entries are removed.
pub fn load_rendered_cell(
    theme: u8,
    zoom: u8,
    x: u32,
    y: u32,
    bucket: u8,
    render_px: u32,
) -> Option<Vec<u8>> {
    use std::io::Read;
    let path = rendered_path(theme, zoom, x, y, bucket, render_px);
    let compressed = std::fs::read(&path).ok()?;
    let expected = (render_px as usize) * (render_px as usize) * 3;
    let mut pixels = Vec::with_capacity(expected);
    let mut decoder = flate2::read::DeflateDecoder::new(&compressed[..]);
    if decoder.read_to_end(&mut pixels).is_err() || pixels.len() != expected {
        let _ = std::fs::remove_file(&path);
        return None;
    }
    Some(pixels)
}

/// Store a rendered cell (best effort). Eviction throttled
/// like the vector cache.
pub fn save_rendered_cell(
    theme: u8,
    zoom: u8,
    x: u32,
    y: u32,
    bucket: u8,
    render_px: u32,
    pixels: &[u8],
) {
    use std::io::Write;
    let path = rendered_path(theme, zoom, x, y, bucket, render_px);
    let Some(dir) = path.parent() else { return };
    if std::fs::create_dir_all(dir).is_err() {
        return;
    }
    let mut encoder =
        flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::fast());
    if encoder.write_all(pixels).is_err() {
        return;
    }
    let Ok(compressed) = encoder.finish() else { return };
    if std::fs::write(&path, compressed).is_err() {
        return;
    }
    static LAST_EVICT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let now = now_secs();
    let last = LAST_EVICT.load(std::sync::atomic::Ordering::Relaxed);
    if now.saturating_sub(last) >= 60 {
        LAST_EVICT.store(now, std::sync::atomic::Ordering::Relaxed);
        evict_rendered_if_needed();
    }
}

fn evict_rendered_if_needed() {
    let root = cache_dir().join("rendered");
    let mut files: Vec<(u64, u64, PathBuf)> = Vec::new();
    let mut stack = vec![root];
    while let Some(d) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(d) else { continue };
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().map(|e| e == "rgbz").unwrap_or(false) {
                let meta = e.metadata().ok();
                let mtime = meta
                    .as_ref()
                    .and_then(|m| m.modified().ok())
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                let size = meta.map(|m| m.len()).unwrap_or(0);
                files.push((mtime, size, p));
            }
        }
    }
    let total: u64 = files.iter().map(|(_, s, _)| *s).sum();
    if files.len() <= MAX_RENDERED_CELLS && total <= MAX_RENDERED_BYTES {
        return;
    }
    files.sort_by_key(|(mtime, _, _)| *mtime);
    let mut count = files.len();
    let mut bytes = total;
    for (_, size, path) in &files {
        if count <= MAX_RENDERED_CELLS && bytes <= MAX_RENDERED_BYTES {
            break;
        }
        if std::fs::remove_file(path).is_ok() {
            count -= 1;
            bytes = bytes.saturating_sub(*size);
        }
    }
}

// -------------------------------------------------------------- last view

#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct LastView {
    pub lat: f64,
    pub lon: f64,
    pub zoom: u8,
}

pub fn save_last_view(lat: f64, lon: f64, zoom: u8) {
    let dir = cache_dir();
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let view = LastView { lat, lon, zoom };
    if let Ok(json) = serde_json::to_string(&view) {
        let _ = std::fs::write(dir.join("last-view.json"), json);
    }
}

pub fn load_last_view() -> Option<LastView> {
    let json = std::fs::read_to_string(cache_dir().join("last-view.json")).ok()?;
    serde_json::from_str(&json).ok()
}

// ------------------------------------------------------- reverse-geocode

/// Cache key: lat,lon rounded to 5 decimals (~1m — two pins on the
/// same block share a label, which is what we want).
fn reverse_key(lat: f64, lon: f64) -> String {
    format!("{:.5},{:.5}", lat, lon)
}

fn reverse_path() -> PathBuf {
    cache_dir().join("reverse.json")
}

fn load_reverse_map() -> Vec<(String, String)> {
    let Ok(json) = std::fs::read_to_string(reverse_path()) else {
        return Vec::new();
    };
    serde_json::from_str::<Vec<(String, String)>>(&json).unwrap_or_default()
}

fn save_reverse_map(entries: &[(String, String)]) {
    let dir = cache_dir();
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    if let Ok(json) = serde_json::to_string(entries) {
        let _ = std::fs::write(reverse_path(), json);
    }
}

/// Reverse-geocode with the disk cache in front: a label looked up
/// once comes back instantly the next time (same pin, same block).
/// A cache miss still fetches from the network and stores the
/// result, so the cache only ever grows from real lookups.
pub fn reverse_geocode_cached(lat: f64, lon: f64) -> Option<String> {
    let key = reverse_key(lat, lon);
    {
        // v0.3.25 LRU: a hit moves the label to the recent end,
        // so eviction drops labels nobody asks for any more.
        let mut entries = load_reverse_map();
        if let Some(pos) = entries.iter().position(|(k, _)| *k == key) {
            let entry = entries.remove(pos);
            let label = entry.1.clone();
            entries.push(entry);
            save_reverse_map(&entries);
            return Some(label);
        }
    }
    let label = reverse_geocode_blocking(lat, lon)?;
    let mut entries = load_reverse_map();
    entries.retain(|(k, _)| *k != key);
    entries.push((key, label.clone()));
    while entries.len() > MAX_REVERSE_ENTRIES {
        entries.remove(0);
    }
    save_reverse_map(&entries);
    Some(label)
}

// ---------------------------------------------------------------- search

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct SearchEntry {
    q: String,
    ts: u64,
    results: Vec<Place>,
}

fn search_path() -> PathBuf {
    cache_dir().join("search.json")
}

fn load_search_entries() -> Vec<SearchEntry> {
    let Ok(json) = std::fs::read_to_string(search_path()) else {
        return Vec::new();
    };
    serde_json::from_str::<Vec<SearchEntry>>(&json).unwrap_or_default()
}

fn save_search_entries(entries: &[SearchEntry]) {
    let dir = cache_dir();
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    if let Ok(json) = serde_json::to_string(entries) {
        let _ = std::fs::write(search_path(), json);
    }
}

fn normalize_query(q: &str) -> String {
    q.trim().to_lowercase()
}

/// Search with the disk cache in front: a recent query's
/// suggestions come back instantly (no network round trip).
/// Entries older than 7 days are treated as stale and refetched.
/// The cache key is the normalized (trimmed, lowercased) query.
pub fn search_places_cached(query: &str) -> Result<Vec<Place>, String> {
    let key = normalize_query(query);
    let now = now_secs();
    {
        // v0.3.25 LRU: a hit moves the query to the recent end.
        // The timestamp is NOT refreshed — the 7-day TTL still
        // expires stale suggestions on schedule.
        let mut entries = load_search_entries();
        if let Some(pos) = entries.iter().position(|e| e.q == key) {
            if now.saturating_sub(entries[pos].ts) <= SEARCH_TTL_SECS {
                let entry = entries.remove(pos);
                let results = entry.results.clone();
                entries.push(entry);
                save_search_entries(&entries);
                return Ok(results);
            }
        }
    }
    let results = search_places_blocking(query)?;
    let mut entries = load_search_entries();
    entries.retain(|e| e.q != key);
    entries.push(SearchEntry { q: key, ts: now, results: results.clone() });
    while entries.len() > MAX_SEARCH_ENTRIES {
        entries.remove(0);
    }
    save_search_entries(&entries);
    Ok(results)
}

// ------------------------------------------------- vector template/theme

fn vector_template_path() -> PathBuf {
    cache_dir().join("vector-template.json")
}

/// Discovered OpenFreeMap tile URL template + its age in
/// seconds, if one was saved. Discovery is at most daily
/// (vector::tile_template), so the public instance is not
/// hammered for a string that changes weekly at most.
pub fn load_vector_template() -> Option<(String, u64)> {
    let json = std::fs::read_to_string(vector_template_path()).ok()?;
    let value: serde_json::Value = serde_json::from_str(&json).ok()?;
    let template = value.get("template")?.as_str()?.to_string();
    let saved_at = value.get("saved_at")?.as_u64()?;
    Some((template, now_secs().saturating_sub(saved_at)))
}

pub fn save_vector_template(template: &str) {
    let dir = cache_dir();
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let json = serde_json::json!({ "template": template, "saved_at": now_secs() });
    let _ = std::fs::write(vector_template_path(), json.to_string());
}

/// The remembered day/night map choice (v0.3.29). None on
/// first run — the caller defaults to night, Yaro's lead.
pub fn load_map_theme() -> Option<crate::vector::MapTheme> {
    let text = std::fs::read_to_string(cache_dir().join("map-theme.txt")).ok()?;
    crate::vector::MapTheme::from_name(&text)
}

pub fn save_map_theme(theme: crate::vector::MapTheme) {
    let dir = cache_dir();
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let _ = std::fs::write(dir.join("map-theme.txt"), theme.name());
}

// ------------------------------------------------- in-memory test hooks

/// Last text handed to the OS clipboard (desktop fallback records
/// it here too, so tests can assert the FULL string was copied
/// without needing a real clipboard — see clipboard.rs).
pub static LAST_COPIED: Mutex<Option<String>> = Mutex::new(None);

pub fn last_copied() -> Option<String> {
    LAST_COPIED.lock().ok().and_then(|g| g.clone())
}

pub fn record_copied(text: &str) {
    if let Ok(mut g) = LAST_COPIED.lock() {
        *g = Some(text.to_string());
    }
}

/// Unused for now — kept so the HashMap import stays meaningful if
/// a caller wants a whole reverse map at once.
#[allow(dead_code)]
fn reverse_map_as_hashmap() -> HashMap<String, String> {
    load_reverse_map().into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex as StdMutex;

    // Tests share one data dir, so serialize the disk-cache tests.
    static TEST_LOCK: StdMutex<()> = StdMutex::new(());

    #[test]
    fn vector_disk_cache_round_trips() {
        let _g = TEST_LOCK.lock().unwrap();
        let bytes = vec![0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 1, 2, 3];
        save_vector_bytes(15, 12345, 6789, &bytes);
        assert_eq!(load_vector_bytes(15, 12345, 6789), Some(bytes));
        assert_eq!(load_vector_bytes(15, 12345, 6790), None);
        assert_eq!(load_vector_bytes(14, 12345, 6789), None);
    }

    #[test]
    fn last_view_round_trips() {
        let _g = TEST_LOCK.lock().unwrap();
        save_last_view(25.7617, -80.1918, 15);
        assert_eq!(load_last_view(), Some(LastView { lat: 25.7617, lon: -80.1918, zoom: 15 }));
    }

    #[test]
    fn reverse_cache_key_rounds_to_five_decimals() {
        assert_eq!(reverse_key(25.76168, -80.19179), reverse_key(25.761684, -80.191791));
        assert_ne!(reverse_key(25.76168, -80.19179), reverse_key(25.76170, -80.19179));
    }

    #[test]
    fn reverse_cache_stores_and_returns_label_without_network() {
        let _g = TEST_LOCK.lock().unwrap();
        // Seed the file directly, then the cached wrapper must
        // return it without touching the network.
        let key = reverse_key(12.34567, 76.54321);
        save_reverse_map(&[(key.clone(), "Seeded Street, Testville".to_string())]);
        assert_eq!(
            reverse_geocode_cached(12.34567, 76.54321).as_deref(),
            Some("Seeded Street, Testville")
        );
    }

    #[test]
    fn search_cache_returns_seeded_results_without_network() {
        let _g = TEST_LOCK.lock().unwrap();
        let place = Place {
            display_name: "Seeded Place, Testville".to_string(),
            lat: "1.0".to_string(),
            lon: "2.0".to_string(),
        };
        save_search_entries(&[SearchEntry {
            q: "seeded query".to_string(),
            ts: now_secs(),
            results: vec![place],
        }]);
        let results = search_places_cached("  Seeded Query ").expect("cache hit");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].display_name, "Seeded Place, Testville");
    }

    #[test]
    fn search_cache_ignores_stale_entries() {
        let _g = TEST_LOCK.lock().unwrap();
        // An entry older than the TTL must NOT be returned — the
        // wrapper falls through to the network (which fails on
        // this sandbox, so we assert the error path, not a hit).
        save_search_entries(&[SearchEntry {
            q: "stale query".to_string(),
            ts: now_secs().saturating_sub(SEARCH_TTL_SECS + 60),
            results: vec![],
        }]);
        // Network is blocked in the sandbox, so this errors
        // instead of returning the stale empty list.
        assert!(search_places_cached("stale query").is_err());
    }

    #[test]
    fn cache_hit_refreshes_mtime_for_lru() {
        let _g = TEST_LOCK.lock().unwrap();
        save_vector_bytes(15, 22222, 33333, &[1, 2, 3]);
        let path = tile_path(15, 22222, 33333);
        // Age the file by 2 hours, then a hit must refresh it.
        let old = SystemTime::now() - std::time::Duration::from_secs(7200);
        std::fs::OpenOptions::new().write(true).open(&path).unwrap()
            .set_modified(old).unwrap();
        assert_eq!(load_vector_bytes(15, 22222, 33333), Some(vec![1, 2, 3]));
        let age = std::fs::metadata(&path).unwrap().modified().unwrap()
            .elapsed().unwrap().as_secs();
        assert!(age < 60, "hit should refresh mtime, age={age}s");
    }

    #[test]
    fn last_view_tiles_are_pinned_against_eviction() {
        let _g = TEST_LOCK.lock().unwrap();
        // Last view at Miami zoom 15; seed its centre tile OLD
        // and enough newer junk tiles to force eviction by
        // shrinking the caps via direct file writes is not
        // possible (consts), so assert the pin set itself: the
        // Vector source tiles cap at zoom 14: the pinned set
        // holds the z14 source tile under the view and its z13
        // parent, never display-zoom cells or far tiles.
        save_last_view(25.7617, -80.1918, 15);
        let pinned = pinned_tile_paths();
        let (cx, cy) = latlon_to_tile(25.7617, -80.1918, 15);
        assert!(pinned.contains(&tile_path(14, cx / 2, cy / 2)));
        assert!(pinned.contains(&tile_path(13, cx / 4, cy / 4)));
        assert!(!pinned.contains(&tile_path(15, cx, cy)));
        assert!(!pinned.contains(&tile_path(14, cx / 2 + 100, cy / 2)));
        assert!(pinned.len() <= 2 * 13 * 17, "pin set stays bounded");
    }

    #[test]
    fn reverse_and_search_hits_move_to_recent_end() {
        let _g = TEST_LOCK.lock().unwrap();
        let k1 = reverse_key(1.0, 2.0);
        let k2 = reverse_key(3.0, 4.0);
        save_reverse_map(&[(k1.clone(), "One".into()), (k2.clone(), "Two".into())]);
        assert_eq!(reverse_geocode_cached(1.0, 2.0).as_deref(), Some("One"));
        let entries = load_reverse_map();
        assert_eq!(entries.last().map(|(k, _)| k), Some(&k1));
        let mk = |q: &str| SearchEntry { q: q.into(), ts: now_secs(), results: vec![] };
        save_search_entries(&[mk("alpha"), mk("beta")]);
        assert!(search_places_cached("alpha").is_ok());
        let entries = load_search_entries();
        assert_eq!(entries.last().map(|e| e.q.as_str()), Some("alpha"));
    }
}

