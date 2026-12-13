// Quest Drop — on-device vector map renderer (v0.3.29)
// Copyright (c) 2026 RaggedyBlueBox
// SPDX-License-Identifier: MIT
//
// The map is drawn from OpenFreeMap VECTOR tiles on the device,
// in Rust, at the display's exact resolution — no raster tiles,
// no recoloured pictures of a map, no WebView. Yaro's verdict on
// every raster grade (Dec 12, 2026): "blurry and pixelated...
// like a 2000s navigator on your grandma's car", then "Just do
// whatever it takes to reach the goal. No easy shortcuts or
// deviations from the course." So: geometry + labels rendered
// fresh per cell, antialiased (tiny-skia), street names drawn at
// native size in Inter (glyph outlines, rotated along roads,
// halo + collision rejection — names are the deciding factor).
//
// Data: OpenFreeMap vector tiles (free, keyless, commercial use
// allowed; verified Dec 12, 2026). Attribution, shown on the
// map: OpenFreeMap © OpenMapTiles, data © OpenStreetMap
// contributors. Tiles stop at zoom 14; deeper display zooms
// OVERZOOM the z14 geometry (it scales cleanly, labels are
// sized by style, so they stay crisp and full-size — the whole
// point). Style is a clean-room original Vice City palette
// (samples 12/13 in style-samples/), day + night, night lead.
// No Rockstar/GTA logos, artwork, fonts, or assets.
//
// Rendering model: the existing centred tile grid stays (pan
// translation, pinch scale, zoom crossfade, pins, sheet — all
// untouched). Each grid CELL is rendered from vector data into
// a 512px image, with a FULL-cell margin rendered around it
// (v0.3.30: half a cell was not enough — a street name can be
// wider than half a cell, and the Ramus 0.3.29 test saw names
// clipped at cell seams) and cropped away, so labels crossing
// cell edges are placed from the same expanded candidate set
// neighbouring cells see and land at identical global
// positions — no seams, no clipped names. Style sizes are in LOGICAL pixels (what the user
// sees) and scaled by render_px / tile_px, so a street name is
// the same readable size on every phone, tablet, and foldable,
// just sharper where the display is sharper.

use std::io::Read;
use std::sync::{Arc, Condvar, Mutex, OnceLock};

use ab_glyph::{Font, FontRef, GlyphId, OutlineCurve};
use tiny_skia::{
    Color, FillRule, LineCap, LineJoin, Paint, Path, PathBuilder, Pixmap, Stroke, Transform,
};

use crate::tiles::GradedTile;

/// OpenFreeMap TileJSON endpoint. The tile URL template is
/// discovered from here (the planet build path rotates), cached
/// on disk for a day, and only fetched when stale — respectful
/// use of a donation-funded public instance: ambient caching of
/// viewed tiles only, at most 4 parallel tile requests, unique
/// User-Agent (map::USER_AGENT), no bulk prefetch beyond the
/// ring/zoom neighbours the map already prefetched as raster.
pub const TILEJSON_URL: &str = "https://tiles.openfreemap.org/planet";
/// Last-resort template if TileJSON and the disk cache both
/// fail (the build path current on Dec 12, 2026). The app
/// prefers discovery; this only keeps a first launch online if
/// the TileJSON fetch itself is the thing that failed.
pub const FALLBACK_TEMPLATE: &str =
    "https://tiles.openfreemap.org/planet/20261122_124456_pt/{z}/{x}/{y}.pbf";
/// OpenFreeMap vector tiles stop at zoom 14.
pub const SOURCE_MAX_ZOOM: u8 = 14;
/// Attribution shown on the map (OpenFreeMap terms).
pub const ATTRIBUTION: &str = "OpenFreeMap \u{00a9} OpenMapTiles \u{00b7} Data \u{00a9} OpenStreetMap contributors";

/// Day / night map theme. Night is the lead (Yaro, Dec 12,
/// 2026: night preferred, names visible, closer to GTA 6; day
/// kept, both built, toggle in the three-dots menu). First run
/// defaults to night; the choice is remembered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MapTheme {
    Day,
    Night,
}

impl MapTheme {
    pub fn as_u8(self) -> u8 {
        match self {
            MapTheme::Day => 0,
            MapTheme::Night => 1,
        }
    }
    pub fn toggled(self) -> MapTheme {
        match self {
            MapTheme::Day => MapTheme::Night,
            MapTheme::Night => MapTheme::Day,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            MapTheme::Day => "day",
            MapTheme::Night => "night",
        }
    }
    pub fn from_name(name: &str) -> Option<MapTheme> {
        match name.trim() {
            "day" => Some(MapTheme::Day),
            "night" => Some(MapTheme::Night),
            _ => None,
        }
    }
}

type Rgb = [u8; 3];

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub land: Rgb,
    pub park: Rgb,
    pub wood: Rgb,
    pub water: Rgb,
    pub water_edge: Rgb,
    pub sand: Rgb,
    pub building: Rgb,
    pub building_edge: Rgb,
    pub casing: Rgb,
    pub road_major: Rgb,
    pub road_trunk: Rgb,
    pub road_primary: Rgb,
    pub road_secondary: Rgb,
    pub road_minor: Rgb,
    pub road_path: Rgb,
    pub rail: Rgb,
    pub boundary: Rgb,
    pub label: Rgb,
    pub label_halo: Rgb,
    pub place: Rgb,
    pub water_label: Rgb,
    pub poi: Rgb,
}

/// Palettes from the vector samples Yaro judged (style-samples
/// 12 night / 13 day), unchanged — the samples are the spec.
pub fn palette(theme: MapTheme) -> Palette {
    match theme {
        MapTheme::Night => Palette {
            land: [38, 22, 66],
            park: [18, 74, 72],
            wood: [16, 62, 66],
            water: [10, 92, 122],
            water_edge: [46, 224, 238],
            sand: [96, 64, 92],
            building: [58, 38, 94],
            building_edge: [84, 56, 128],
            casing: [16, 8, 36],
            road_major: [255, 46, 136],
            road_trunk: [255, 110, 64],
            road_primary: [255, 170, 60],
            road_secondary: [214, 120, 220],
            road_minor: [168, 150, 214],
            road_path: [110, 96, 160],
            rail: [120, 100, 170],
            boundary: [255, 120, 200],
            label: [255, 255, 255],
            label_halo: [24, 12, 48],
            place: [255, 214, 240],
            water_label: [140, 240, 250],
            poi: [255, 190, 230],
        },
        MapTheme::Day => Palette {
            land: [255, 205, 226],
            park: [150, 240, 200],
            wood: [120, 225, 185],
            water: [64, 205, 224],
            water_edge: [255, 255, 255],
            sand: [255, 236, 190],
            building: [205, 185, 240],
            building_edge: [180, 160, 220],
            casing: [150, 90, 170],
            road_major: [240, 40, 130],
            road_trunk: [255, 110, 50],
            road_primary: [255, 170, 40],
            road_secondary: [255, 255, 255],
            road_minor: [255, 250, 252],
            road_path: [230, 200, 225],
            rail: [170, 140, 200],
            boundary: [200, 40, 130],
            label: [64, 20, 90],
            label_halo: [255, 240, 248],
            place: [150, 20, 100],
            water_label: [10, 110, 140],
            poi: [180, 40, 120],
        },
    }
}

// ------------------------------------------------------------ MVT decode

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    Water,
    Waterway,
    WaterName,
    Landcover,
    Landuse,
    Park,
    Building,
    Aeroway,
    Transportation,
    TransportationName,
    Place,
    Poi,
    Boundary,
}

impl Layer {
    fn from_name(name: &str) -> Option<Layer> {
        Some(match name {
            "water" => Layer::Water,
            "waterway" => Layer::Waterway,
            "water_name" => Layer::WaterName,
            "landcover" => Layer::Landcover,
            "landuse" => Layer::Landuse,
            "park" => Layer::Park,
            "building" => Layer::Building,
            "aeroway" => Layer::Aeroway,
            "transportation" => Layer::Transportation,
            "transportation_name" => Layer::TransportationName,
            "place" => Layer::Place,
            "poi" => Layer::Poi,
            "boundary" => Layer::Boundary,
            // housenumber / aerodrome_label / mountain_peak /
            // anything else: not drawn. House numbers at street
            // zoom would bury the street names Yaro judges by.
            _ => return None,
        })
    }
}

#[derive(Debug, Clone)]
pub struct Ring {
    pub pts: Vec<(f32, f32)>,
    pub closed: bool,
}

#[derive(Debug, Clone)]
pub struct Feature {
    pub layer: Layer,
    pub class: String,
    pub name: Option<String>,
    pub admin_level: Option<i64>,
    pub maritime: bool,
    pub tunnel: bool,
    /// 1 = point, 2 = linestring, 3 = polygon (MVT GeomType).
    pub geom_type: u32,
    pub rings: Vec<Ring>,
    /// (min_x, min_y, max_x, max_y) in extent coordinates.
    pub bbox: (f32, f32, f32, f32),
}

#[derive(Debug, Clone)]
pub struct ParsedTile {
    pub extent: f32,
    pub features: Vec<Feature>,
}

/// Minimal protobuf wire reader — enough for MVT, no codegen,
/// no extra dependency. Every read is bounds-checked; malformed
/// input decodes to None, never a panic (tiles are network data).
struct Reader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Reader { buf, pos: 0 }
    }
    fn varint(&mut self) -> Option<u64> {
        let mut result: u64 = 0;
        let mut shift = 0;
        loop {
            let byte = *self.buf.get(self.pos)?;
            self.pos += 1;
            result |= ((byte & 0x7f) as u64) << shift;
            if byte & 0x80 == 0 {
                return Some(result);
            }
            shift += 7;
            if shift >= 64 {
                return None;
            }
        }
    }
    fn tag(&mut self) -> Option<(u32, u32)> {
        let v = self.varint()?;
        Some(((v >> 3) as u32, (v & 7) as u32))
    }
    fn bytes(&mut self) -> Option<&'a [u8]> {
        let len = self.varint()? as usize;
        let end = self.pos.checked_add(len)?;
        let out = self.buf.get(self.pos..end)?;
        self.pos = end;
        Some(out)
    }
    fn skip(&mut self, wire: u32) -> Option<()> {
        match wire {
            0 => {
                self.varint()?;
            }
            1 => {
                self.pos = self.pos.checked_add(8)?;
                if self.pos > self.buf.len() {
                    return None;
                }
            }
            2 => {
                self.bytes()?;
            }
            5 => {
                self.pos = self.pos.checked_add(4)?;
                if self.pos > self.buf.len() {
                    return None;
                }
            }
            _ => return None,
        }
        Some(())
    }
    fn done(&self) -> bool {
        self.pos >= self.buf.len()
    }
}

#[derive(Debug, Clone)]
enum Value {
    Str(String),
    Num(f64),
    Bool(bool),
}

impl Value {
    fn as_str(&self) -> Option<&str> {
        match self {
            Value::Str(s) => Some(s),
            _ => None,
        }
    }
    fn as_i64(&self) -> Option<i64> {
        match self {
            Value::Num(n) => Some(*n as i64),
            Value::Str(s) => s.parse().ok(),
            Value::Bool(b) => Some(*b as i64),
        }
    }
}

fn decode_value(buf: &[u8]) -> Option<Value> {
    let mut r = Reader::new(buf);
    let mut out = Value::Bool(false);
    while !r.done() {
        let (field, wire) = r.tag()?;
        match (field, wire) {
            (1, 2) => out = Value::Str(String::from_utf8_lossy(r.bytes()?).into_owned()),
            (2, 5) => {
                let b = r.buf.get(r.pos..r.pos + 4)?;
                r.pos += 4;
                out = Value::Num(f32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f64);
            }
            (3, 1) => {
                let b = r.buf.get(r.pos..r.pos + 8)?;
                r.pos += 8;
                out = Value::Num(f64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]));
            }
            (4, 0) => out = Value::Num(r.varint()? as i64 as f64),
            (5, 0) => out = Value::Num(r.varint()? as f64),
            (6, 0) => {
                let v = r.varint()?;
                out = Value::Num(((v >> 1) as i64 ^ -((v & 1) as i64)) as f64);
            }
            (7, 0) => out = Value::Bool(r.varint()? != 0),
            _ => r.skip(wire)?,
        }
    }
    Some(out)
}

fn zigzag(v: u64) -> i32 {
    ((v >> 1) as i32) ^ -((v & 1) as i32)
}

/// Decode MVT geometry commands into rings/lines/points in
/// extent coordinates (buffer included, so coordinates may sit
/// outside 0..extent — that is what makes roads continuous
/// across tile edges).
fn decode_geometry(buf: &[u8]) -> Option<Vec<Ring>> {
    let mut r = Reader::new(buf);
    let mut rings: Vec<Ring> = Vec::new();
    let mut current: Vec<(f32, f32)> = Vec::new();
    let (mut x, mut y) = (0i32, 0i32);
    while !r.done() {
        let cmd = r.varint()?;
        let (op, count) = ((cmd & 7) as u32, (cmd >> 3) as usize);
        match op {
            1 => {
                // MoveTo: starts a new ring/line (or points).
                if !current.is_empty() {
                    rings.push(Ring { pts: std::mem::take(&mut current), closed: false });
                }
                for _ in 0..count {
                    x += zigzag(r.varint()?);
                    y += zigzag(r.varint()?);
                    if count > 1 {
                        // MultiPoint: each point its own ring.
                        rings.push(Ring { pts: vec![(x as f32, y as f32)], closed: false });
                    } else {
                        current.push((x as f32, y as f32));
                    }
                }
            }
            2 => {
                for _ in 0..count {
                    x += zigzag(r.varint()?);
                    y += zigzag(r.varint()?);
                    current.push((x as f32, y as f32));
                }
            }
            7 => {
                if !current.is_empty() {
                    rings.push(Ring { pts: std::mem::take(&mut current), closed: true });
                }
            }
            _ => return None,
        }
    }
    if !current.is_empty() {
        rings.push(Ring { pts: current, closed: false });
    }
    Some(rings)
}

fn decode_layer(buf: &[u8], out: &mut Vec<Feature>, extent_out: &mut f32) -> Option<()> {
    let mut r = Reader::new(buf);
    let mut name = String::new();
    let mut keys: Vec<String> = Vec::new();
    let mut values: Vec<Value> = Vec::new();
    let mut feature_bufs: Vec<&[u8]> = Vec::new();
    let mut extent = 4096.0f32;
    while !r.done() {
        let (field, wire) = r.tag()?;
        match (field, wire) {
            (1, 2) => name = String::from_utf8_lossy(r.bytes()?).into_owned(),
            (2, 2) => feature_bufs.push(r.bytes()?),
            (3, 2) => keys.push(String::from_utf8_lossy(r.bytes()?).into_owned()),
            (4, 2) => values.push(decode_value(r.bytes()?)?),
            (5, 0) => extent = r.varint()? as f32,
            _ => r.skip(wire)?,
        }
    }
    let layer = Layer::from_name(&name)?;
    if extent > 0.0 {
        *extent_out = extent;
    }
    for fbuf in feature_bufs {
        if let Some(f) = decode_feature(fbuf, layer, &keys, &values) {
            out.push(f);
        }
    }
    Some(())
}

fn decode_feature(
    buf: &[u8],
    layer: Layer,
    keys: &[String],
    values: &[Value],
) -> Option<Feature> {
    let mut r = Reader::new(buf);
    let mut tags: Vec<u64> = Vec::new();
    let mut geom_type = 0u32;
    let mut geometry: &[u8] = &[];
    while !r.done() {
        let (field, wire) = r.tag()?;
        // MVT Feature: id=1, tags=2 (packed), type=3, geometry=4.
        match (field, wire) {
            (2, 2) => {
                let mut tr = Reader::new(r.bytes()?);
                while !tr.done() {
                    tags.push(tr.varint()?);
                }
            }
            (3, 0) => geom_type = r.varint()? as u32,
            (4, 2) => geometry = r.bytes()?,
            _ => r.skip(wire)?,
        }
    }
    let mut class = String::new();
    let mut name: Option<String> = None;
    let mut name_en: Option<String> = None;
    let mut admin_level = None;
    let mut maritime = false;
    let mut tunnel = false;
    for pair in tags.chunks_exact(2) {
        let (Some(key), Some(val)) = (
            keys.get(pair[0] as usize),
            values.get(pair[1] as usize),
        ) else {
            continue;
        };
        match key.as_str() {
            "class" => {
                if let Some(s) = val.as_str() {
                    class = s.to_string();
                }
            }
            "name" => name = val.as_str().map(|s| s.to_string()),
            "name:en" | "name:latin" => {
                if name_en.is_none() {
                    name_en = val.as_str().map(|s| s.to_string());
                }
            }
            "admin_level" => admin_level = val.as_i64(),
            "maritime" => maritime = val.as_i64().unwrap_or(0) != 0,
            "brunnel" => tunnel = val.as_str() == Some("tunnel"),
            _ => {}
        }
    }
    let rings = decode_geometry(geometry)?;
    if rings.is_empty() {
        return None;
    }
    let mut bbox = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for ring in &rings {
        for &(px, py) in &ring.pts {
            bbox.0 = bbox.0.min(px);
            bbox.1 = bbox.1.min(py);
            bbox.2 = bbox.2.max(px);
            bbox.3 = bbox.3.max(py);
        }
    }
    Some(Feature {
        layer,
        class,
        name: name_en.or(name).filter(|n| !n.trim().is_empty()),
        admin_level,
        maritime,
        tunnel,
        geom_type,
        rings,
        bbox,
    })
}

/// Decode one MVT tile (gzip-wrapped or raw). None on any
/// malformed input — a bad tile is a failed tile, never a crash.
pub fn decode_tile(bytes: &[u8]) -> Option<ParsedTile> {
    let raw;
    let buf: &[u8] = if bytes.starts_with(&[0x1f, 0x8b]) {
        let mut dec = flate2::read::GzDecoder::new(bytes);
        let mut v = Vec::new();
        dec.read_to_end(&mut v).ok()?;
        raw = v;
        &raw
    } else {
        bytes
    };
    let mut r = Reader::new(buf);
    let mut features = Vec::new();
    let mut extent = 4096.0f32;
    let mut saw_layer = false;
    while !r.done() {
        let (field, wire) = r.tag()?;
        if field == 3 && wire == 2 {
            saw_layer = true;
            // A layer we do not draw decodes to None here; that
            // is fine, other layers still count.
            let _ = decode_layer(r.bytes()?, &mut features, &mut extent);
        } else {
            r.skip(wire)?;
        }
    }
    if !saw_layer {
        return None;
    }
    Some(ParsedTile { extent, features })
}

// ------------------------------------------------------------ fetch/cache

/// At most 4 parallel vector-tile requests (OpenFreeMap
/// offline guidance), however many grid workers ask at once.
struct Semaphore {
    state: Mutex<usize>,
    cond: Condvar,
    max: usize,
}

impl Semaphore {
    fn acquire(&self) -> SemaphoreGuard<'_> {
        let mut n = self.state.lock().unwrap();
        while *n >= self.max {
            n = self.cond.wait(n).unwrap();
        }
        *n += 1;
        SemaphoreGuard(self)
    }
}

struct SemaphoreGuard<'a>(&'a Semaphore);

impl Drop for SemaphoreGuard<'_> {
    fn drop(&mut self) {
        let mut n = self.0.state.lock().unwrap();
        *n = n.saturating_sub(1);
        self.0.cond.notify_one();
    }
}

fn fetch_semaphore() -> &'static Semaphore {
    static SEM: OnceLock<Semaphore> = OnceLock::new();
    SEM.get_or_init(|| Semaphore { state: Mutex::new(0), cond: Condvar::new(), max: 4 })
}

/// Parsed-tile memory cache: neighbouring cells and zoom steps
/// share source tiles (at z15 four cells share one z14 tile; at
/// z17, sixty-four do), so parsing once matters. Bounded LRU.
const MAX_PARSED_TILES: usize = 32;

fn parsed_cache() -> &'static Mutex<Vec<((u8, u32, u32), Arc<ParsedTile>)>> {
    static CACHE: OnceLock<Mutex<Vec<((u8, u32, u32), Arc<ParsedTile>)>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(Vec::new()))
}

fn parsed_cache_get(key: (u8, u32, u32)) -> Option<Arc<ParsedTile>> {
    let mut cache = parsed_cache().lock().unwrap();
    let pos = cache.iter().position(|(k, _)| *k == key)?;
    let entry = cache.remove(pos);
    let tile = entry.1.clone();
    cache.push(entry);
    Some(tile)
}

fn parsed_cache_put(key: (u8, u32, u32), tile: Arc<ParsedTile>) {
    let mut cache = parsed_cache().lock().unwrap();
    cache.retain(|(k, _)| *k != key);
    cache.push((key, tile));
    while cache.len() > MAX_PARSED_TILES {
        cache.remove(0);
    }
}

/// The tile URL template (v0.3.33: never on the critical
/// path). Before, a cold/stale template made the first tile
/// fetch wait on a TileJSON round trip — and every worker
/// raced to discover it at once. Now: memory, then disk
/// (any age), then the dated fallback, returned IMMEDIATELY;
/// discovery refreshes in the background at most daily and
/// updates memory + disk for subsequent fetches.
pub fn tile_template() -> String {
    static MEMO: OnceLock<Mutex<Option<(String, std::time::Instant)>>> = OnceLock::new();
    static REFRESHING: std::sync::atomic::AtomicBool =
        std::sync::atomic::AtomicBool::new(false);
    let memo = MEMO.get_or_init(|| Mutex::new(None));
    {
        let guard = memo.lock().unwrap();
        if let Some((template, at)) = &*guard {
            if at.elapsed() < std::time::Duration::from_secs(24 * 3600) {
                return template.clone();
            }
        }
    }
    let (template, stale) = match crate::cache::load_vector_template() {
        Some((template, age_secs)) => (template, age_secs >= 24 * 3600),
        None => (FALLBACK_TEMPLATE.to_string(), true),
    };
    *memo.lock().unwrap() = Some((template.clone(), std::time::Instant::now()));
    if stale
        && !REFRESHING.swap(true, std::sync::atomic::Ordering::Relaxed)
    {
        std::thread::spawn(move || {
            let discovered = crate::tiles::tile_client()
                .get(TILEJSON_URL)
                .send()
                .ok()
                .and_then(|resp| resp.text().ok())
                .and_then(|text| {
                    let json: serde_json::Value = serde_json::from_str(&text).ok()?;
                    json.get("tiles")?.get(0)?.as_str().map(|s| s.to_string())
                })
                .filter(|t| t.contains("{z}") && t.contains("{x}") && t.contains("{y}"));
            if let Some(t) = discovered {
                crate::cache::save_vector_template(&t);
                *memo.lock().unwrap() = Some((t, std::time::Instant::now()));
            }
            REFRESHING.store(false, std::sync::atomic::Ordering::Relaxed);
        });
    }
    template
}

/// Warm the tile template + HTTP client at startup so the
/// first map fetch starts on a warm connection (v0.3.33).
pub fn warm_tile_pipeline() {
    std::thread::spawn(|| {
        let _ = tile_template();
        let _ = crate::tiles::tile_client();
    });
}

pub fn vector_tile_url(template: &str, zoom: u8, x: u32, y: u32) -> String {
    template
        .replace("{z}", &zoom.to_string())
        .replace("{x}", &x.to_string())
        .replace("{y}", &y.to_string())
}

/// Source tile for a display cell: zoom capped at 14, cell
/// coordinates shifted down. Returns (source_zoom, sx, sy,
/// overzoom_shift).
pub fn source_tile_for(zoom: u8, x: u32, y: u32) -> (u8, u32, u32, u32) {
    if zoom <= SOURCE_MAX_ZOOM {
        (zoom, x, y, 0)
    } else {
        let shift = (zoom - SOURCE_MAX_ZOOM) as u32;
        (SOURCE_MAX_ZOOM, x >> shift, y >> shift, shift)
    }
}

/// Fetch (memory -> disk -> network) and parse one source tile.
/// Disk bytes are the raw .pbf, ambient cache of viewed tiles.
pub fn fetch_parsed_tile(zoom: u8, x: u32, y: u32) -> Option<Arc<ParsedTile>> {
    if let Some(tile) = parsed_cache_get((zoom, x, y)) {
        return Some(tile);
    }
    if let Some(bytes) = crate::cache::load_vector_bytes(zoom, x, y) {
        if let Some(tile) = decode_tile(&bytes) {
            let tile = Arc::new(tile);
            parsed_cache_put((zoom, x, y), tile.clone());
            return Some(tile);
        }
        crate::cache::remove_vector_bytes(zoom, x, y);
    }
    let _permit = fetch_semaphore().acquire();
    // Another worker may have landed it while we waited.
    if let Some(tile) = parsed_cache_get((zoom, x, y)) {
        return Some(tile);
    }
    let url = vector_tile_url(&tile_template(), zoom, x, y);
    let resp = crate::tiles::tile_client().get(&url).send().ok()?;
    if !resp.status().is_success() {
        eprintln!("[vector] {url} -> status {}", resp.status().as_u16());
        return None;
    }
    let bytes = resp.bytes().ok()?;
    let tile = decode_tile(&bytes)?;
    crate::cache::save_vector_bytes(zoom, x, y, &bytes);
    let tile = Arc::new(tile);
    parsed_cache_put((zoom, x, y), tile.clone());
    Some(tile)
}

/// Disk-only parsed tile (no network), for instant/prefetch
/// paths that must not fetch.
pub fn cached_parsed_tile(zoom: u8, x: u32, y: u32) -> Option<Arc<ParsedTile>> {
    if let Some(tile) = parsed_cache_get((zoom, x, y)) {
        return Some(tile);
    }
    let bytes = crate::cache::load_vector_bytes(zoom, x, y)?;
    let tile = Arc::new(decode_tile(&bytes)?);
    parsed_cache_put((zoom, x, y), tile.clone());
    Some(tile)
}

// ------------------------------------------------------------ style

fn road_color(pal: &Palette, class: &str) -> Option<Rgb> {
    Some(match class {
        "motorway" => pal.road_major,
        "trunk" => pal.road_trunk,
        "primary" | "raceway" => pal.road_primary,
        "secondary" | "tertiary" | "busway" => pal.road_secondary,
        "minor" | "service" => pal.road_minor,
        "path" | "track" => pal.road_path,
        "rail" | "transit" => pal.rail,
        _ => return None,
    })
}

fn road_base_width(class: &str) -> f32 {
    // Logical px at zoom 15 (samples 12/13 proportions).
    match class {
        "motorway" => 6.2,
        "trunk" => 5.4,
        "primary" | "raceway" => 4.6,
        "secondary" => 3.8,
        "tertiary" | "busway" => 3.4,
        "minor" => 2.7,
        "service" => 1.9,
        "path" | "track" => 1.3,
        "rail" | "transit" => 1.2,
        _ => 2.0,
    }
}

fn road_visible(class: &str, zoom: u8) -> bool {
    match class {
        "motorway" | "trunk" | "primary" | "secondary" => zoom >= 5,
        "tertiary" => zoom >= 9,
        "minor" => zoom >= 11,
        "service" | "path" | "track" => zoom >= 13,
        "rail" | "transit" => zoom >= 10,
        "ferry" => false,
        _ => zoom >= 12,
    }
}

fn road_width(class: &str, zoom: u8) -> f32 {
    let scale = 2f32.powf((zoom as f32 - 15.0) * 0.45);
    (road_base_width(class) * scale).max(0.7)
}

fn road_label_min_zoom(class: &str) -> u8 {
    match class {
        "motorway" | "trunk" => 9,
        "primary" => 11,
        "secondary" => 12,
        "tertiary" => 13,
        "minor" => 14,
        _ => 99,
    }
}

fn road_label_priority(class: &str) -> u32 {
    match class {
        "motorway" => 10,
        "trunk" => 11,
        "primary" => 12,
        "secondary" => 13,
        "tertiary" => 14,
        "minor" => 15,
        _ => 16,
    }
}

fn place_label(class: &str, zoom: u8) -> Option<f32> {
    // Logical px size, gated by zoom so low zooms stay clean.
    let (size, min_zoom) = match class {
        "city" => (17.0, 4),
        "town" => (14.0, 8),
        "village" => (12.0, 10),
        "suburb" => (12.0, 11),
        "neighbourhood" | "quarter" => (10.5, 13),
        "island" => (11.0, 9),
        "state" | "province" => (13.0, 4),
        "country" => (15.0, 3),
        _ => (10.5, 12),
    };
    if zoom >= min_zoom {
        Some(size)
    } else {
        None
    }
}

fn landcover_color(pal: &Palette, class: &str) -> Option<Rgb> {
    match class {
        "wood" | "forest" => Some(pal.wood),
        "grass" | "park" | "meadow" => Some(pal.park),
        "sand" | "beach" => Some(pal.sand),
        _ => None,
    }
}

fn landuse_color(pal: &Palette, class: &str) -> Option<Rgb> {
    match class {
        "park" | "cemetery" | "pitch" | "playground" | "golf_course" => Some(pal.park),
        "sand" => Some(pal.sand),
        _ => None,
    }
}

// ------------------------------------------------------------ text

fn font() -> &'static FontRef<'static> {
    static FONT: OnceLock<FontRef<'static>> = OnceLock::new();
    FONT.get_or_init(|| {
        FontRef::try_from_slice(include_bytes!("../ui/Inter.ttf"))
            .expect("bundled Inter.ttf parses")
    })
}

/// Width of `text` at `size_px` (render px), kerning included.
fn text_width(text: &str, size_px: f32) -> f32 {
    let font = font();
    let scale = size_px / font.units_per_em().unwrap_or(2048.0);
    let mut width = 0.0f32;
    let mut prev: Option<GlyphId> = None;
    for ch in text.chars() {
        let id = font.glyph_id(ch);
        if let Some(p) = prev {
            width += font.kern_unscaled(p, id) * scale;
        }
        width += font.h_advance_unscaled(id) * scale;
        prev = Some(id);
    }
    width
}

/// Build one path for a whole label: glyph outlines transformed
/// so the text is centred on (cx, cy), rotated by `angle`
/// (radians, already normalised to readable orientation).
/// Antialiasing is tiny-skia's fill/stroke AA at render size —
/// glyphs are never bitmap-scaled.
fn text_path(text: &str, size_px: f32, cx: f32, cy: f32, angle: f32) -> Option<Path> {
    let font = font();
    let scale = size_px / font.units_per_em().unwrap_or(2048.0);
    let width = text_width(text, size_px);
    let (cos, sin) = (angle.cos(), angle.sin());
    // Local text space: x along baseline from -width/2, y up
    // from baseline; baseline sits 0.35em below centre so the
    // optical centre of the glyphs is on (cx, cy).
    let place = |lx: f32, ly: f32| -> (f32, f32) {
        let x = lx - width / 2.0;
        let y = -(ly - size_px * 0.35);
        (cx + x * cos - y * sin, cy + x * sin + y * cos)
    };
    let mut builder = PathBuilder::new();
    let mut pen = 0.0f32;
    let mut prev: Option<GlyphId> = None;
    let mut any = false;
    for ch in text.chars() {
        let id = font.glyph_id(ch);
        if let Some(p) = prev {
            pen += font.kern_unscaled(p, id) * scale;
        }
        if let Some(outline) = font.outline(id) {
            // Curves arrive contour by contour, each starting
            // where the last ended. Only move_to on a jump, or
            // every segment becomes its own filled sliver.
            let mut last: Option<(f32, f32)> = None;
            for curve in &outline.curves {
                let (p0, end) = match *curve {
                    OutlineCurve::Line(p0, p1) => (p0, p1),
                    OutlineCurve::Quad(p0, _, p2) => (p0, p2),
                    OutlineCurve::Cubic(p0, _, _, p3) => (p0, p3),
                };
                let a = place(pen + p0.x * scale, p0.y * scale);
                let jump = match last {
                    Some((lx, ly)) => (lx - a.0).abs() > 0.01 || (ly - a.1).abs() > 0.01,
                    None => true,
                };
                if jump {
                    builder.move_to(a.0, a.1);
                }
                match *curve {
                    OutlineCurve::Line(_, p1) => {
                        let b = place(pen + p1.x * scale, p1.y * scale);
                        builder.line_to(b.0, b.1);
                    }
                    OutlineCurve::Quad(_, p1, p2) => {
                        let b = place(pen + p1.x * scale, p1.y * scale);
                        let c = place(pen + p2.x * scale, p2.y * scale);
                        builder.quad_to(b.0, b.1, c.0, c.1);
                    }
                    OutlineCurve::Cubic(_, p1, p2, p3) => {
                        let b = place(pen + p1.x * scale, p1.y * scale);
                        let c = place(pen + p2.x * scale, p2.y * scale);
                        let d = place(pen + p3.x * scale, p3.y * scale);
                        builder.cubic_to(b.0, b.1, c.0, c.1, d.0, d.1);
                    }
                }
                last = Some(place(pen + end.x * scale, end.y * scale));
                any = true;
            }
        }
        pen += font.h_advance_unscaled(id) * scale;
        prev = Some(id);
    }
    if any {
        builder.finish()
    } else {
        None
    }
}

struct Label {
    text: String,
    cx: f32,
    cy: f32,
    angle: f32,
    size_px: f32,
    fill: Rgb,
    halo: Rgb,
    priority: u32,
    width_px: f32,
    dedupe: String,
}

impl Label {
    fn aabb(&self) -> (f32, f32, f32, f32) {
        let (cos, sin) = (self.angle.cos().abs(), self.angle.sin().abs());
        let h = self.size_px * 1.15;
        let hw = (self.width_px * cos + h * sin) / 2.0 + 2.0;
        let hh = (self.width_px * sin + h * cos) / 2.0 + 2.0;
        (self.cx - hw, self.cy - hh, self.cx + hw, self.cy + hh)
    }
}

// ------------------------------------------------------------ render

/// What to render: one display cell.
#[derive(Debug, Clone, Copy)]
pub struct RenderSpec {
    pub theme: MapTheme,
    pub zoom: u8,
    pub x: u32,
    pub y: u32,
    /// Output image size (square). 512 in the app: at least the
    /// physical cell size on high-DPI phones, so the GPU only
    /// ever scales down.
    pub render_px: u32,
    /// Render px per logical px (render_px / tile_px). Style
    /// sizes are logical; this converts them. Labels therefore
    /// keep one readable logical size at every density.
    pub px_per_logical: f32,
}

fn paint(rgb: Rgb, alpha: u8) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color_rgba8(rgb[0], rgb[1], rgb[2], alpha);
    p.anti_alias = true;
    p
}

fn stroke(width: f32) -> Stroke {
    Stroke {
        width: width.max(0.5),
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Stroke::default()
    }
}

/// Merge the 3x3 source tiles around (sx, sy) into one feature
/// set in the centre tile's extent coordinates (v0.3.30).
/// A cell near a source-tile edge needs the neighbouring
/// tile's geometry and name features, or labels crossing that
/// edge are placed from different data on each side and clip
/// at the seam (Ramus 0.3.29: "Jefferson/West Ave" cut, stray
/// "Dr" / "n Street" fragments). The centre tile is required;
/// neighbours are best-effort (a missing neighbour only means
/// that edge renders from the centre tile's buffer geometry
/// until the neighbour lands in cache). x wraps at the
/// antimeridian, y clamps at the poles. Tiles whose extent
/// differs from the centre's are skipped (OpenFreeMap uses
/// 4096 everywhere; a mismatch would misplace geometry).
fn merged_source_tile(
    spec: &RenderSpec,
    zoom: u8,
    sx: u32,
    sy: u32,
    fetch: bool,
) -> Option<ParsedTile> {
    let get = |x: u32, y: u32| {
        if fetch {
            fetch_parsed_tile(zoom, x, y)
        } else {
            cached_parsed_tile(zoom, x, y)
        }
    };
    let centre = get(sx, sy)?;
    let extent = centre.extent;
    // Only features intersecting the expanded view (cell plus
    // full-cell margin) are cloned in — the rest of the 3x3
    // neighbourhood can never be drawn or judged for labels,
    // and cloning it per cell was the render hot spot.
    let (_, _, _, shift) = source_tile_for(spec.zoom, spec.x, spec.y);
    let cell_extent = extent / (1u32 << shift) as f32;
    let origin_x = (spec.x % (1u32 << shift)) as f32 * cell_extent;
    let origin_y = (spec.y % (1u32 << shift)) as f32 * cell_extent;
    let view = (
        origin_x - cell_extent,
        origin_y - cell_extent,
        origin_x + cell_extent * 2.0,
        origin_y + cell_extent * 2.0,
    );
    let max_tile = 1i64 << zoom;
    let mut features: Vec<Feature> = Vec::new();
    for dy in -1i64..=1 {
        for dx in -1i64..=1 {
            let nx = (sx as i64 + dx).rem_euclid(max_tile) as u32;
            let ny = (sy as i64 + dy).clamp(0, max_tile - 1) as u32;
            // Clamped pole rows would duplicate the centre row
            // at a wrong offset; skip repeats of the centre.
            if (dx, dy) != (0, 0) && nx == sx && ny == sy {
                continue;
            }
            let tile = if (dx, dy) == (0, 0) {
                Some(centre.clone())
            } else {
                get(nx, ny)
            };
            let Some(tile) = tile else { continue };
            if (tile.extent - extent).abs() > 0.5 {
                continue;
            }
            let (ox, oy) = (dx as f32 * extent, dy as f32 * extent);
            for f in &tile.features {
                if f.bbox.2 + ox < view.0
                    || f.bbox.0 + ox > view.2
                    || f.bbox.3 + oy < view.1
                    || f.bbox.1 + oy > view.3
                {
                    continue;
                }
                let mut f = f.clone();
                for ring in &mut f.rings {
                    for pt in &mut ring.pts {
                        pt.0 += ox;
                        pt.1 += oy;
                    }
                }
                f.bbox.0 += ox;
                f.bbox.1 += oy;
                f.bbox.2 += ox;
                f.bbox.3 += oy;
                features.push(f);
            }
        }
    }
    Some(ParsedTile { extent, features })
}

/// Render one display cell from its source tile and neighbours
/// (fetching what is missing).
pub fn render_cell(spec: &RenderSpec) -> Option<GradedTile> {
    let (sz, sx, sy, _) = source_tile_for(spec.zoom, spec.x, spec.y);
    let tile = merged_source_tile(spec, sz, sx, sy, true)?;
    Some(render_from_parsed(spec, &tile))
}

/// Disk-only render (no network) for instant/prefetch paths.
pub fn render_cell_cached(spec: &RenderSpec) -> Option<GradedTile> {
    let (sz, sx, sy, _) = source_tile_for(spec.zoom, spec.x, spec.y);
    let tile = merged_source_tile(spec, sz, sx, sy, false)?;
    Some(render_from_parsed(spec, &tile))
}

/// Canvas margin in render px (v0.3.32). The margin exists
/// only so strokes/halos at the cell edge antialias exactly
/// as the neighbour draws them; the cropped core pixels are
/// identical for any margin past the widest stroke. Label
/// JUDGEMENT (candidate set, collision, dedupe) still uses
/// the full-cell expanded view below, so seam agreement is
/// unchanged. v0.3.30 rendered a FULL-cell margin: a 1536px
/// canvas for a 512px cell, 9x the pixels, ~233ms/cell
/// measured on desktop release — the pan/zoom sluggishness
/// Yaro reported on his phone. 48px covers every stroke and
/// halo radius in the style with room to spare.
pub const CANVAS_MARGIN_PX: f32 = 48.0;

/// Render a cell from an already-parsed (merged) source tile.
/// Geometry is culled to the canvas (cell + CANVAS_MARGIN_PX);
/// labels are judged over the full-cell expanded view (see
/// the seam-agreement note at the collision pass), then drawn
/// clipped to the canvas and cropped to the cell.
pub fn render_from_parsed(spec: &RenderSpec, tile: &ParsedTile) -> GradedTile {
    let pal = palette(spec.theme);
    let render = spec.render_px.max(64) as f32;
    let margin = CANVAS_MARGIN_PX.min(render);
    let canvas = (render + 2.0 * margin) as u32;
    let k = spec.px_per_logical.max(0.5); // render px per logical px
    let zoom = spec.zoom;

    // Cell rectangle in source-tile extent coordinates.
    let (_, _, _, shift) = source_tile_for(zoom, spec.x, spec.y);
    let cells_per_source = (1u32 << shift) as f32;
    let cell_extent = tile.extent / cells_per_source;
    let origin_x = (spec.x % (1u32 << shift)) as f32 * cell_extent;
    let origin_y = (spec.y % (1u32 << shift)) as f32 * cell_extent;
    // Extent -> canvas px.
    let scale = render / cell_extent;
    let proj = |ex: f32, ey: f32| -> (f32, f32) {
        ((ex - origin_x) * scale + margin, (ey - origin_y) * scale + margin)
    };
    // Expanded view in extent coordinates: the LABEL
    // judgement box (full cell each side, v0.3.30 seam fix).
    let view = (
        origin_x - cell_extent,
        origin_y - cell_extent,
        origin_x + cell_extent * 2.0,
        origin_y + cell_extent * 2.0,
    );
    let in_view = |f: &Feature| {
        f.bbox.2 >= view.0 && f.bbox.0 <= view.2 && f.bbox.3 >= view.1 && f.bbox.1 <= view.3
    };
    // Geometry drawing box: canvas only (cell + margin).
    // Drawing geometry a full cell beyond the crop was pure
    // waste — those pixels were thrown away (v0.3.32).
    let geo_pad = margin / scale;
    let geo_view = (
        origin_x - geo_pad,
        origin_y - geo_pad,
        origin_x + cell_extent + geo_pad,
        origin_y + cell_extent + geo_pad,
    );
    let in_geo = |f: &Feature| {
        f.bbox.2 >= geo_view.0 && f.bbox.0 <= geo_view.2
            && f.bbox.3 >= geo_view.1 && f.bbox.1 <= geo_view.3
    };

    let mut pixmap = Pixmap::new(canvas, canvas).expect("canvas allocates");
    pixmap.fill(Color::from_rgba8(pal.land[0], pal.land[1], pal.land[2], 255));

    let path_of = |f: &Feature, close: bool| -> Option<Path> {
        let mut b = PathBuilder::new();
        let mut any = false;
        for ring in &f.rings {
            if ring.pts.len() < 2 {
                continue;
            }
            let mut last: Option<(f32, f32)> = None;
            for &(ex, ey) in &ring.pts {
                let p = proj(ex, ey);
                match last {
                    None => b.move_to(p.0, p.1),
                    Some(l) => {
                        // Drop sub-pixel steps: same picture,
                        // far fewer segments on dense geometry.
                        if (p.0 - l.0).abs() + (p.1 - l.1).abs() < 0.75 {
                            continue;
                        }
                        b.line_to(p.0, p.1);
                    }
                }
                last = Some(p);
                any = true;
            }
            if close || ring.closed {
                b.close();
            }
        }
        if any {
            b.finish()
        } else {
            None
        }
    };

    // NOTE: fills stay per-feature. Batching them into one
    // EvenOdd path XOR-cancelled the overlapping duplicate
    // polygons from merged neighbour tiles, painting stark
    // bands along cell edges (Ramus 0.3.33 first build).
    // Road strokes below batch safely (strokes don't XOR).
    let fill_layer = |pixmap: &mut Pixmap, layer: Layer, color_of: &dyn Fn(&Feature) -> Option<Rgb>| {
        for f in tile.features.iter().filter(|f| f.layer == layer && in_geo(f)) {
            if let Some(rgb) = color_of(f) {
                if let Some(path) = path_of(f, true) {
                    pixmap.fill_path(&path, &paint(rgb, 255), FillRule::EvenOdd, Transform::identity(), None);
                }
            }
        }
    };

    // Land cover / use / parks under everything.
    fill_layer(&mut pixmap, Layer::Landcover, &|f| landcover_color(&pal, &f.class));
    fill_layer(&mut pixmap, Layer::Landuse, &|f| landuse_color(&pal, &f.class));
    fill_layer(&mut pixmap, Layer::Park, &|_| Some(pal.park));
    // Water over land, with a bright coastline edge. Even-odd
    // fill keeps islands as holes.
    for f in tile.features.iter().filter(|f| f.layer == Layer::Water && in_geo(f)) {
        if let Some(path) = path_of(f, true) {
            pixmap.fill_path(&path, &paint(pal.water, 255), FillRule::EvenOdd, Transform::identity(), None);
            pixmap.stroke_path(&path, &paint(pal.water_edge, 160), &stroke(1.1 * k), Transform::identity(), None);
        }
    }
    // Waterways (canals/rivers as lines).
    for f in tile.features.iter().filter(|f| f.layer == Layer::Waterway && in_geo(f)) {
        if let Some(path) = path_of(f, false) {
            pixmap.stroke_path(&path, &paint(pal.water, 255), &stroke(2.2 * k), Transform::identity(), None);
        }
    }
    // Aeroway + buildings.
    fill_layer(&mut pixmap, Layer::Aeroway, &|_| Some(pal.road_path));
    if zoom >= 13 {
        for f in tile.features.iter().filter(|f| f.layer == Layer::Building && in_geo(f)) {
            if let Some(path) = path_of(f, true) {
                pixmap.fill_path(&path, &paint(pal.building, 255), FillRule::EvenOdd, Transform::identity(), None);
                pixmap.stroke_path(&path, &paint(pal.building_edge, 200), &stroke(0.7 * k), Transform::identity(), None);
            }
        }
    }
    // Boundaries (country/state lines, low zooms only).
    if zoom <= 12 {
        for f in tile.features.iter().filter(|f| {
            f.layer == Layer::Boundary && in_geo(f) && !f.maritime
                && f.admin_level.map(|l| l <= 4).unwrap_or(false)
        }) {
            if let Some(path) = path_of(f, false) {
                let mut s = stroke(1.2 * k);
                s.dash = tiny_skia::StrokeDash::new(vec![6.0 * k, 4.0 * k], 0.0);
                pixmap.stroke_path(&path, &paint(pal.boundary, 190), &s, Transform::identity(), None);
            }
        }
    }

    // Roads: glow (major classes) -> casing -> fill, minor
    // first so majors sit on top. Bridges naturally land over
    // water/buildings because roads draw last.
    // Each road path is built ONCE and stroked three times
    // (glow/casing/fill). Rebuilding it per pass tripled the
    // path cost of the densest layer (v0.3.32).
    let mut roads: Vec<(&Feature, f32, Rgb, Path)> = tile
        .features
        .iter()
        .filter(|f| f.layer == Layer::Transportation && in_geo(f) && road_visible(&f.class, zoom))
        .filter_map(|f| {
            let c = road_color(&pal, &f.class)?;
            let path = path_of(f, false)?;
            Some((f, road_width(&f.class, zoom), c, path))
        })
        .collect();
    roads.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
    // v0.3.33 batched road strokes: group by (width, colour,
    // alpha) into combined paths per pass, width ascending
    // so majors still sit on top. Thousands of individual
    // stroke_path calls per cell became a handful.
    let stroke_grouped = |pixmap: &mut Pixmap,
                          groups: Vec<(f32, Rgb, u8, PathBuilder)>| {
        for (w, color, alpha, b) in groups {
            if let Some(path) = b.finish() {
                pixmap.stroke_path(&path, &paint(color, alpha), &stroke(w), Transform::identity(), None);
            }
        }
    };
    let mut glow: Vec<(f32, Rgb, u8, PathBuilder)> = Vec::new();
    let mut casing: Vec<(f32, Rgb, u8, PathBuilder)> = Vec::new();
    let mut fill: Vec<(f32, Rgb, u8, PathBuilder)> = Vec::new();
    let push_group = |groups: &mut Vec<(f32, Rgb, u8, PathBuilder)>,
                          w: f32,
                          color: Rgb,
                          alpha: u8,
                          path: &Path| {
        match groups.iter_mut().find(|(gw, gc, ga, _)| *gw == w && *gc == color && *ga == alpha) {
            Some((_, _, _, b)) => b.push_path(path),
            None => {
                let mut b = PathBuilder::new();
                b.push_path(path);
                groups.push((w, color, alpha, b));
            }
        }
    };
    for (f, w, color, path) in &roads {
        if matches!(f.class.as_str(), "motorway" | "trunk" | "primary") {
            push_group(&mut glow, (w + 3.4) * k, *color, 70, path);
        }
        push_group(&mut casing, (w + 1.3) * k, pal.casing, 255, path);
        let alpha = if f.tunnel { 120 } else { 255 };
        push_group(&mut fill, w * k, *color, alpha, path);
    }
    stroke_grouped(&mut pixmap, glow);
    stroke_grouped(&mut pixmap, casing);
    stroke_grouped(&mut pixmap, fill);

    // ------------------------------------------------ labels
    let mut labels: Vec<Label> = Vec::new();
    let label_scale = (2f32.powf((zoom as f32 - 15.0) * 0.10)).clamp(0.85, 1.3);

    // Place labels first (highest priority).
    for f in tile.features.iter().filter(|f| f.layer == Layer::Place && in_view(f)) {
        let (Some(name), Some(size)) = (&f.name, place_label(&f.class, zoom)) else {
            continue;
        };
        let Some(ring) = f.rings.first() else { continue };
        let Some(&(ex, ey)) = ring.pts.first() else { continue };
        let (cx, cy) = proj(ex, ey);
        let size_px = size * label_scale * k;
        labels.push(Label {
            width_px: text_width(name, size_px),
            text: name.clone(),
            cx,
            cy,
            angle: 0.0,
            size_px,
            fill: pal.place,
            halo: pal.label_halo,
            priority: 0,
            dedupe: format!("place:{}", name.to_lowercase()),
        });
    }

    // Water names.
    if zoom >= 11 {
        for f in tile.features.iter().filter(|f| f.layer == Layer::WaterName && in_view(f)) {
            let Some(name) = &f.name else { continue };
            let Some(ring) = f.rings.first() else { continue };
            let Some(&(ex, ey)) = ring.pts.first() else { continue };
            let (cx, cy) = proj(ex, ey);
            let size_px = 11.0 * label_scale * k;
            labels.push(Label {
                width_px: text_width(name, size_px),
                text: name.clone(),
                cx,
                cy,
                angle: 0.0,
                size_px,
                fill: pal.water_label,
                halo: pal.label_halo,
                priority: 5,
                dedupe: format!("water:{}", name.to_lowercase()),
            });
        }
    }

    // Road name labels along the longest segment inside the
    // expanded view, rotated to the road, readable orientation.
    for f in tile.features.iter().filter(|f| f.layer == Layer::TransportationName && in_view(f)) {
        let Some(name) = &f.name else { continue };
        if zoom < road_label_min_zoom(&f.class) {
            continue;
        }
        let size_logical = if road_label_priority(&f.class) <= 12 { 11.5 } else { 10.5 };
        let size_px = size_logical * label_scale * k;
        let width_px = text_width(name, size_px);
        // Longest segment (canvas px) with midpoint in view.
        let mut best: Option<(f32, (f32, f32), (f32, f32))> = None;
        for ring in &f.rings {
            for pair in ring.pts.windows(2) {
                let a = proj(pair[0].0, pair[0].1);
                let b = proj(pair[1].0, pair[1].1);
                let len = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
                if best.map(|(l, _, _)| len > l).unwrap_or(true) {
                    best = Some((len, a, b));
                }
            }
        }
        let Some((seg_len, a, b)) = best else { continue };
        // The name must fit the road it labels (sample rule:
        // text no wider than 1.6x the segment), and the segment
        // must be long enough to read as a street, not a stub.
        if seg_len < width_px * 0.62 || seg_len < 26.0 * k {
            continue;
        }
        let (cx, cy) = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
        let mut angle = (b.1 - a.1).atan2(b.0 - a.0);
        if angle > std::f32::consts::FRAC_PI_2 {
            angle -= std::f32::consts::PI;
        } else if angle < -std::f32::consts::FRAC_PI_2 {
            angle += std::f32::consts::PI;
        }
        labels.push(Label {
            text: name.clone(),
            cx,
            cy,
            angle,
            size_px,
            fill: pal.label,
            halo: pal.label_halo,
            priority: road_label_priority(&f.class),
            width_px,
            dedupe: format!("road:{}", name.to_lowercase()),
        });
    }

    // POI labels at street zoom, named places only, lowest
    // priority so street names always win the space.
    if zoom >= 16 {
        for f in tile.features.iter().filter(|f| f.layer == Layer::Poi && in_view(f)) {
            let Some(name) = &f.name else { continue };
            if !matches!(
                f.class.as_str(),
                "park" | "attraction" | "school" | "college" | "library" | "town_hall"
                    | "grocery" | "hospital" | "museum" | "theatre" | "cinema"
            ) {
                continue;
            }
            let Some(ring) = f.rings.first() else { continue };
            let Some(&(ex, ey)) = ring.pts.first() else { continue };
            let (cx, cy) = proj(ex, ey);
            let size_px = 9.0 * label_scale * k;
            labels.push(Label {
                width_px: text_width(name, size_px),
                text: name.clone(),
                cx,
                cy: cy - 8.0 * k,
                angle: 0.0,
                size_px,
                fill: pal.poi,
                halo: pal.label_halo,
                priority: 30,
                dedupe: format!("poi:{}", name.to_lowercase()),
            });
            // Dot at the place itself.
            let mut b = PathBuilder::new();
            b.push_circle(cx, cy, 2.2 * k);
            if let Some(path) = b.finish() {
                pixmap.fill_path(&path, &paint(pal.poi, 255), FillRule::Winding, Transform::identity(), None);
            }
        }
    }

    // Collision rejection in priority order (v0.3.30 seam fix).
    // Three things make neighbouring cells agree on every
    // label that touches their shared seam, so a name is drawn
    // whole across both crops or not at all — never clipped:
    // (1) a DETERMINISTIC total rank: priority, then width,
    // then the label's GLOBAL centre (cell origin + canvas
    // offset), then text. The old sort stopped at width, so
    // same-name copies (identical width) kept feature-iteration
    // order, which differs per cell — each side picked a
    // different winner at a different spot.
    // (2) same-name dedupe is LOCAL and only against PLACED
    // labels within one cell width. The old dedupe consumed
    // the name for the first candidate anywhere in the
    // expanded view, even one lying wholly in the margin that
    // this cell never draws — so the copy crossing the seam
    // was suppressed here but drawn by the neighbour, leaving
    // a clipped fragment ("Dr", "n Street" on Ramus 0.3.29).
    // (3) the full-cell margin + merged neighbour source
    // tiles above, so both cells judge a seam label against
    // the same nearby candidates.
    let global = |l: &Label| {
        (
            spec.x as f32 * render + (l.cx - margin),
            spec.y as f32 * render + (l.cy - margin),
        )
    };
    labels.sort_by(|a, b| {
        let (ax, ay) = global(a);
        let (bx, by) = global(b);
        a.priority
            .cmp(&b.priority)
            .then_with(|| b.width_px.partial_cmp(&a.width_px).unwrap_or(std::cmp::Ordering::Equal))
            .then_with(|| ax.partial_cmp(&bx).unwrap_or(std::cmp::Ordering::Equal))
            .then_with(|| ay.partial_cmp(&by).unwrap_or(std::cmp::Ordering::Equal))
            .then_with(|| a.text.cmp(&b.text))
    });
    // Same-name suppression, decided by RANK alone (not by
    // placement): a label is suppressed when a higher-ranked
    // copy of the same name sits within 0.6 cell widths. Both
    // neighbours see that copy (full-cell margin), so both
    // suppress or both draw — the seam cannot clip. A copy
    // further away may repeat, like a real map repeating a
    // street name along its length.
    let dedupe_radius = render * 0.6;
    let mut suppressed = vec![false; labels.len()];
    {
        // Group by dedupe key first: only same-name copies can
        // suppress, so the check is per-name, not O(n^2).
        let mut by_key: std::collections::HashMap<&str, Vec<usize>> =
            std::collections::HashMap::new();
        for (i, l) in labels.iter().enumerate() {
            by_key.entry(l.dedupe.as_str()).or_default().push(i);
        }
        for idxs in by_key.values() {
            for (pos, &i) in idxs.iter().enumerate() {
                let l = &labels[i];
                suppressed[i] = idxs[..pos].iter().any(|&j| {
                    let h = &labels[j];
                    (h.cx - l.cx).abs() < dedupe_radius
                        && (h.cy - l.cy).abs() < dedupe_radius
                });
            }
        }
    }
    let mut placed: Vec<(f32, f32, f32, f32)> = Vec::new();
    for (label, &is_suppressed) in labels.iter().zip(&suppressed) {
        if is_suppressed {
            continue;
        }
        let box_ = label.aabb();
        // Keep labels whose box touches the cropped cell (plus a
        // small bleed) — margin-only labels belong to the
        // neighbouring cell's crop, identically placed there.
        // They still take part in collision/dedupe below when
        // they touch THIS core; margin-only ones never consume
        // a name (that was the clipping bug).
        let (core_min, core_max) = (margin - 4.0 * k, margin + render + 4.0 * k);
        if box_.2 < core_min || box_.0 > core_max || box_.3 < core_min || box_.1 > core_max {
            continue;
        }
        if placed.iter().any(|p| !(box_.2 < p.0 || box_.0 > p.2 || box_.3 < p.1 || box_.1 > p.3)) {
            continue;
        }
        placed.push(box_);
        if let Some(path) = text_path(&label.text, label.size_px, label.cx, label.cy, label.angle) {
            // Halo first (stroke), then the glyph fill — names
            // read on neon roads and dark land alike.
            pixmap.stroke_path(
                &path,
                &paint(label.halo, 235),
                &stroke(label.size_px * 0.24),
                Transform::identity(),
                None,
            );
            pixmap.fill_path(&path, &paint(label.fill, 255), FillRule::EvenOdd, Transform::identity(), None);
        }
    }

    // Crop the margin away: RGB out, render_px square.
    let out = spec.render_px.max(64);
    let mut pixels = vec![0u8; (out * out * 3) as usize];
    let data = pixmap.data();
    let m = margin as usize;
    for row in 0..out as usize {
        let src_row = ((row + m) * canvas as usize + m) * 4;
        let dst_row = row * out as usize * 3;
        for col in 0..out as usize {
            let src = src_row + col * 4;
            let dst = dst_row + col * 3;
            pixels[dst] = data[src];
            pixels[dst + 1] = data[src + 1];
            pixels[dst + 2] = data[src + 2];
        }
    }
    GradedTile { width: out, height: out, pixels: pixels.into() }
}

/// Blank cell in theme land colour with a faint grid — shown
/// only while a cell's vector tile is still on its way (the
/// placeholder parent / previous image covers most cases; this
/// is the first-open floor). No loading UI, ever.
pub fn blank_tile(theme: MapTheme) -> GradedTile {
    let pal = palette(theme);
    let size = 256usize;
    let mut pixels = vec![0u8; size * size * 3];
    for y in 0..size {
        for x in 0..size {
            let grid = x % 32 == 0 || y % 32 == 0;
            let rgb = if grid {
                [
                    ((pal.land[0] as u16 + pal.road_minor[0] as u16) / 2) as u8,
                    ((pal.land[1] as u16 + pal.road_minor[1] as u16) / 2) as u8,
                    ((pal.land[2] as u16 + pal.road_minor[2] as u16) / 2) as u8,
                ]
            } else {
                pal.land
            };
            let i = (y * size + x) * 3;
            pixels[i..i + 3].copy_from_slice(&rgb);
        }
    }
    GradedTile { width: size as u32, height: size as u32, pixels: pixels.into() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn varint(mut v: u64) -> Vec<u8> {
        let mut out = Vec::new();
        loop {
            let mut b = (v & 0x7f) as u8;
            v >>= 7;
            if v > 0 {
                b |= 0x80;
            }
            out.push(b);
            if v == 0 {
                break;
            }
        }
        out
    }

    fn field_bytes(field: u32, payload: &[u8]) -> Vec<u8> {
        let mut out = varint(((field as u64) << 3) | 2);
        out.extend(varint(payload.len() as u64));
        out.extend_from_slice(payload);
        out
    }

    fn zz(v: i32) -> u64 {
        ((v << 1) ^ (v >> 31)) as u32 as u64
    }

    /// Synthetic MVT: one water polygon + one named road.
    fn synthetic_tile() -> Vec<u8> {
        // Layer "water": keys [class], values [ocean], one
        // polygon feature covering the tile.
        let mut geom: Vec<u8> = Vec::new();
        let cmd = |op: u64, count: u64| varint((count << 3) | op);
        geom.extend(cmd(1, 1));
        geom.extend(varint(zz(0)));
        geom.extend(varint(zz(0)));
        geom.extend(cmd(2, 3));
        geom.extend(varint(zz(4096)));
        geom.extend(varint(zz(0)));
        geom.extend(varint(zz(0)));
        geom.extend(varint(zz(4096)));
        geom.extend(varint(zz(-4096)));
        geom.extend(varint(zz(0)));
        geom.extend(cmd(7, 1));
        let mut feature: Vec<u8> = Vec::new();
        let mut tags: Vec<u8> = Vec::new();
        tags.extend(varint(0));
        tags.extend(varint(0));
        feature.extend(field_bytes(2, &tags));
        feature.extend(varint((3 << 3) | 0));
        feature.extend(varint(3));
        feature.extend(field_bytes(4, &geom));
        let mut value: Vec<u8> = Vec::new();
        value.extend(field_bytes(1, b"ocean"));
        let mut layer: Vec<u8> = Vec::new();
        layer.extend(field_bytes(1, b"water"));
        layer.extend(field_bytes(2, &feature));
        layer.extend(field_bytes(3, b"class"));
        layer.extend(field_bytes(4, &value));
        layer.extend(varint((5 << 3) | 0));
        layer.extend(varint(4096));
        let mut tile: Vec<u8> = Vec::new();
        tile.extend(field_bytes(3, &layer));
        tile
    }

    #[test]
    fn mvt_decode_synthetic_water_tile() {
        let tile = decode_tile(&synthetic_tile()).expect("synthetic tile decodes");
        assert_eq!(tile.extent, 4096.0);
        assert_eq!(tile.features.len(), 1);
        let f = &tile.features[0];
        assert_eq!(f.layer, Layer::Water);
        assert_eq!(f.class, "ocean");
        assert_eq!(f.geom_type, 3);
        assert!(f.rings[0].closed);
        // Garbage never decodes, never panics.
        assert!(decode_tile(b"not a tile").is_none());
        assert!(decode_tile(&[]).is_none());
        assert!(decode_tile(&synthetic_tile()[..5]).is_none());
    }

    #[test]
    fn source_tile_overzoom_math() {
        assert_eq!(source_tile_for(14, 4545, 6976), (14, 4545, 6976, 0));
        assert_eq!(source_tile_for(15, 9090, 13952), (14, 4545, 6976, 1));
        assert_eq!(source_tile_for(17, 36361, 55809), (14, 4545, 6976, 3));
        assert_eq!(source_tile_for(10, 100, 200), (10, 100, 200, 0));
    }

    #[test]
    fn render_synthetic_ocean_is_water_colour() {
        let tile = decode_tile(&synthetic_tile()).unwrap();
        let spec = RenderSpec {
            theme: MapTheme::Night,
            zoom: 14,
            x: 4545,
            y: 6976,
            render_px: 256,
            px_per_logical: 2.0,
        };
        let img = render_from_parsed(&spec, &tile);
        assert_eq!((img.width, img.height), (256, 256));
        let centre = (128 * 256 + 128) * 3;
        assert_eq!(&img.pixels[centre..centre + 3], &palette(MapTheme::Night).water);
    }

    #[test]
    fn theme_toggle_and_names() {
        assert_eq!(MapTheme::Night.toggled(), MapTheme::Day);
        assert_eq!(MapTheme::from_name("night"), Some(MapTheme::Night));
        assert_eq!(MapTheme::from_name("bogus"), None);
    }

    #[test]
    fn label_crossing_cell_seam_draws_in_both_cells() {
        // v0.3.30 regression (Ramus 0.3.29 clipped names):
        // "Jefferson Avenue" centred on the seam between two
        // z15 cells, plus a same-name decoy that lies wholly
        // in the left cell's margin (right cell's core) and
        // comes FIRST in feature order. The old global dedupe
        // let the decoy consume the name in the left cell, so
        // the seam label was suppressed there and drawn only
        // by the right cell — a clipped fragment. Now both
        // cells must draw their half.
        let road_name = |x0: f32, x1: f32, y: f32| Feature {
            layer: Layer::TransportationName,
            class: "minor".to_string(),
            name: Some("Jefferson Avenue".to_string()),
            admin_level: None,
            maritime: false,
            tunnel: false,
            geom_type: 2,
            rings: vec![Ring { pts: vec![(x0, y), (x1, y)], closed: false }],
            bbox: (x0, y, x1, y),
        };
        let tile = ParsedTile {
            extent: 4096.0,
            features: vec![
                road_name(2900.0, 3500.0, 300.0), // decoy, first
                road_name(1500.0, 2600.0, 1024.0), // crosses seam x=2048
            ],
        };
        let spec = |x: u32| RenderSpec {
            theme: MapTheme::Night,
            zoom: 15,
            x,
            y: 13952,
            render_px: 512,
            px_per_logical: 512.0 / 160.0,
        };
        let left = render_from_parsed(&spec(9090), &tile);
        let right = render_from_parsed(&spec(9091), &tile);
        // Label fill is white at night; land is dark purple.
        // Count white ink near the seam row (crop row ~256)
        // on each side of the seam.
        let ink = |img: &GradedTile, cols: std::ops::Range<usize>| {
            let mut n = 0usize;
            for row in 225..290usize {
                for col in cols.clone() {
                    let i = (row * 512 + col) * 3;
                    if img.pixels[i] > 200 && img.pixels[i + 1] > 200 && img.pixels[i + 2] > 200 {
                        n += 1;
                    }
                }
            }
            n
        };
        let left_ink = ink(&left, 380..512);
        let right_ink = ink(&right, 0..132);
        assert!(left_ink > 50, "left half of seam label missing: {left_ink} ink px");
        assert!(right_ink > 50, "right half of seam label missing: {right_ink} ink px");
    }


    #[test]
    #[ignore]
    fn bench_render_miami_cells() {
        // v0.3.32 smoothness measurement: ms per rendered cell
        // from the seeded real Miami pbf (see render_real test).
        // Run: cargo test --release --lib bench_render -- --ignored --nocapture
        let bytes = std::fs::read("/tmp/qdvec/14_4545_6976.pbf").expect("seeded pbf");
        let tile = decode_tile(&bytes).expect("real tile decodes");
        for render_px in [512u32, 384] {
            let started = std::time::Instant::now();
            let mut cells = 0;
            for row in 0..5u32 {
                for col in 0..3u32 {
                    let spec = RenderSpec {
                        theme: MapTheme::Night,
                        zoom: 15,
                        x: 9089 + col,
                        y: 13950 + row,
                        render_px,
                        px_per_logical: render_px as f32 / 137.0,
                    };
                    let img = render_from_parsed(&spec, &tile);
                    assert_eq!(img.pixels.len(), (render_px * render_px * 3) as usize);
                    cells += 1;
                }
            }
            let ms = started.elapsed().as_secs_f64() * 1000.0;
            eprintln!(
                "BENCH render_px={render_px} cells={cells} total={ms:.1}ms per_cell={:.1}ms cells_per_sec={:.1}",
                ms / cells as f64,
                cells as f64 / (ms / 1000.0)
            );
        }
    }

    #[test]
    #[ignore]
    fn render_real_miami_tiles_to_png() {
        // Spike proof: render the z15 Miami Beach grid from real
        // OpenFreeMap pbf files fetched with curl into
        // /tmp/qdvec (sandbox rustls cannot fetch; curl can),
        // stitch, and write PNGs to eyeball against samples
        // 12/13. Run: cargo test -- --ignored render_real
        let bytes = std::fs::read("/tmp/qdvec/14_4545_6976.pbf").expect("seeded pbf");
        let tile = decode_tile(&bytes).expect("real tile decodes");
        eprintln!("features: {}", tile.features.len());
        for theme in [MapTheme::Night, MapTheme::Day] {
            let (cols, rows) = (3usize, 5usize);
            let cell = 512u32;
            let mut img = image::RgbImage::new(cols as u32 * cell, rows as u32 * cell);
            for row in 0..rows {
                for col in 0..cols {
                    let spec = RenderSpec {
                        theme,
                        zoom: 15,
                        x: 9089 + col as u32,
                        y: 13950 + row as u32,
                        render_px: cell,
                        px_per_logical: cell as f32 / 137.0,
                    };
                    // Cells outside the seeded source tile still
                    // render from it (edge geometry only) — the
                    // centre 2x2 is the honest proof.
                    let rendered = render_from_parsed(&spec, &tile);
                    for y in 0..cell {
                        for x in 0..cell {
                            let i = ((y * cell + x) * 3) as usize;
                            img.put_pixel(
                                col as u32 * cell + x,
                                row as u32 * cell + y,
                                image::Rgb([
                                    rendered.pixels[i],
                                    rendered.pixels[i + 1],
                                    rendered.pixels[i + 2],
                                ]),
                            );
                        }
                    }
                }
            }
            let path = format!("/tmp/qdvec/render-{}.png", theme.name());
            img.save(&path).expect("png writes");
            eprintln!("wrote {path}");
        }
    }
}
