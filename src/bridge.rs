// Quest Drop — native Slint bridge (v0.2.3)
// Copyright (c) 2026 RaggedyBlueBox
// SPDX-License-Identifier: MIT
//
// Wires the Slint UI (ui/app.slint) to the pure-Rust core:
// form state, presets, map tiles, place search, sharing, storage.
// All network runs on background threads; the UI thread is never
// blocked. No WebView, no HTML, no CSS anywhere in this file.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use slint::{ComponentHandle, Model, ModelRc, VecModel, Weak};

use crate::cache::{
    evict_tiles_now, load_last_view, load_map_theme, reverse_geocode_cached,
    save_last_view, save_map_theme, search_places_cached,
};
use crate::deeplink::{current_intent_uri, room_from_intent_uri};
use crate::live::{
    delete_live_state, delete_remote_room, fetch_room, load_live_state, merge_rooms,
    parse_live_link, push_room, save_live_state, FetchOutcome, LiveState, PushOutcome,
    SyncRoom, Tombstone,
};
use crate::clipboard::copy_text;
use crate::map::{
    grid_centre_fraction, latlon_from_map_fraction_centred_sized, lerp_centre,
    map_fraction_from_latlon_centred_sized, next_zoom, pan_centre,
    focal_centre_fraction, is_double_tap_px, one_finger_zoom_scale_deadzone,
    pan_centre_by_fraction_centred_sized, pinch_target_zoom, smoothstep,
    GestureOutcome, MapGesture, Place, CENTRE_ANIM_MS, DEFAULT_LAT, DEFAULT_LON,
    DEFAULT_ZOOM,
};
use crate::models::{missing_field_message, missing_fields, validate_quest, Mission, QuestType, Reward, Room};
use crate::presets::preset_form_values;
use crate::room::create_room;
use crate::share::{decode_share_link, encode_share_link};
use crate::storage::{default_data_dir, delete_room, list_sessions, load_room, save_room};
use crate::tiles::{
    cached_display_tile, cols_for_width, fetch_display_tile, rows_for_height,
    tile_grid_centred_cols, upscale_parent_tile, GradedTile,
};
use crate::vector::{blank_tile, MapTheme};
use crate::{AppWindow, MapPin, MapTile, SentQuest, SessionItem};

/// Identity of one applied map-model cell (v0.3.33):
/// (zoom, x, y, theme, k-bucket, is_placeholder, tile_px_bits,
/// centre_tile_x_bits, centre_tile_y_bits). A row is only
/// re-set when its key changes.
pub type ModelCellKey = (u8, u32, u32, u8, u8, bool, u32, u32, u32);

/// How long after any multi-touch event pin drops stay
/// suppressed (v0.3.33). Covers the staggered lift: fingers
/// leave one at a time, and the last lift must not read as
/// a tap. A deliberate tap after a pinch waits this long.
pub const MULTI_TOUCH_SUPPRESS_MS: u128 = 700;

/// Pure pin-suppression predicate (unit-tested): a pin may
/// only drop/commit when no multi-touch is active and none
/// happened inside the suppression window.
pub fn pin_suppressed_by_multitouch(
    multi_touch_active: bool,
    last_multi_touch_ms_ago: Option<u128>,
) -> bool {
    multi_touch_active
        || last_multi_touch_ms_ago.map(|ms| ms < MULTI_TOUCH_SUPPRESS_MS).unwrap_or(false)
}

/// v0.3.36: forward a single-pointer event to MapLibre
/// ONLY when no multi-touch sequence is forwarding. Slint's
/// TouchArea is single-pointer: when the second finger
/// lands it cancels, and forwarding that CANCEL (or a
/// one-finger UP) into the pinch stream killed MapLibre's
/// pinch detector — Yaro's phone: pinch zoom felt removed.
/// The OS hook forwards the real two-pointer sequence; this
/// gate keeps Slint's single-pointer echoes out of it.
/// Pure predicate + thin wrapper, unit-tested below.
pub fn single_forward_allowed(multi_forwarding: bool) -> bool {
    !multi_forwarding
}

fn forward_single_touch(state: &Arc<Mutex<SharedState>>, action: i32, fx: f32, fy: f32) {
    let allowed = single_forward_allowed(state.lock().unwrap().maplibre_multi_forwarding);
    if allowed {
        crate::maplibre::forward_touch(action, fx, fy);
    }
}

#[derive(Debug, Clone)]
pub struct SharedState {
    pub room: Option<Room>,
    /// v0.3.28 live link state for the open room (None for a
    /// snapshot-only room until its next share creates one).
    pub live: Option<LiveState>,
    /// Last ETag seen from the sync server (polling).
    pub live_etag: Option<String>,
    /// Bumped whenever the open room/session changes, so a
    /// stale async sync result can never apply to a new room.
    pub sync_gen: u64,
    /// A sync push/fetch is in flight (poll skips meanwhile).
    pub sync_busy: bool,
    pub centre_lat: f64,
    pub centre_lon: f64,
    pub zoom: u8,
    pub pin: Option<(f64, f64)>,
    /// Last search results, in the same order as the UI's
    /// suggestion list, so picking one by index is exact.
    pub suggestions: Vec<Place>,
    /// Query the last suggestion fetch was for (keystroke guard).
    pub last_suggestion_query: String,
    /// v0.3.29 vector map theme (day/night, night lead).
    pub theme: MapTheme,
    /// Rendered-cell cache: (zoom, x, y, theme, k-bucket) ->
    /// vector-rendered cell, so panning or zooming back is
    /// instant instead of re-rendering. Theme is in the key —
    /// a night cell must never serve a day view. k-bucket is
    /// px-per-logical x4 rounded, so a rotation/fold that
    /// changes tile_px re-renders labels at the right logical
    /// size instead of reusing a differently-scaled cell.
    /// Bounded by entries AND bytes (see store_tile).
    pub tile_cache: HashMap<(u8, u32, u32, u8, u8), GradedTile>,
    /// Running byte total of tile_cache (v0.3.32: store_tile
    /// used to re-sum every cell's pixels on every store).
    pub tile_cache_bytes: usize,
    /// v0.3.32: a finger/pinch is on the map right now.
    /// Background prefetch waits for idle instead of competing
    /// with the gesture for CPU (the jitter root cause).
    pub map_gesture_active: bool,
    /// v0.3.33: OS-level multi-touch truth from the vendored
    /// backend hook. Slint's TouchArea is single-pointer and
    /// the pinch recogniser only fires after a movement
    /// threshold, so a staggered two-finger zoom could reach
    /// drop-pin-at as a clean tap before any pinch event —
    /// Yaro's phone dropped pins while pinch-zooming. While
    /// `multi_touch_active`, and for MULTI_TOUCH_SUPPRESS_MS
    /// after the last multi-touch event, NO pin may drop,
    /// move, commit, or toast. One touch, one tap, only.
    pub multi_touch_active: bool,
    pub last_multi_touch_at: Option<std::time::Instant>,
    /// v0.3.35: a real multi-touch sequence is being
    /// forwarded to MapLibre's native pinch detector.
    pub maplibre_multi_forwarding: bool,
    /// Last grid keys applied to layer A / B models, so a pan
    /// commit updates only changed rows instead of rebuilding
    /// the whole 40-image model (v0.3.33 jitter: VecModel
    /// replacement recreated every Image item per commit).
    pub model_keys_a: Vec<ModelCellKey>,
    pub model_keys_b: Vec<ModelCellKey>,
    /// View key the last prefetch ran for; identical views
    /// never prefetch twice (centre animation refreshes every
    /// 16ms and used to spawn prefetch threads each step).
    pub last_prefetch_view: Option<(i64, i64, u8, u8)>,
    /// Bumped on every refresh_tiles call. A tile fetch from an
    /// older refresh is stale and is dropped instead of
    /// overwriting newer tiles.
    pub tile_generation: u64,
    /// v0.3.2: the tile load state machine for the current view
    /// (see TileLoadState below). Replaces the old
    /// `tile_retry_attempts` counter, which is what broke the
    /// 0.3.1 first open: it capped auto-retries at 2 per view,
    /// and once spent, refresh_tiles set `map-loading = false`
    /// while tiles were STILL missing — pink third, no overlay,
    /// no further attempt until the user panned.
    pub tile_load: TileLoadState,
    /// Centre/zoom the load state belongs to; moving the map
    /// resets the retry budget to 0.
    pub last_tile_centre: (f64, f64, u8),
    /// Pinch-zoom gesture state (v0.3.4): the zoom the current
    /// pinch started at, and the last zoom applied during it.
    /// The Slint ScaleRotateGestureHandler reports a cumulative
    /// scale (1.0 at gesture start); Rust maps it to whole zoom
    /// steps via map::pinch_target_zoom, so the map only ever
    /// re-fetches when the zoom actually changes.
    pub pinch_start_zoom: Option<u8>,
    pub pinch_last_zoom: u8,
    /// v0.3.6 square-tile grid: how many rows the current map
    /// rectangle needs (rows from tiles::rows_for_height on the
    /// window size), and the tile size in logical pixels
    /// (window width / 3).
    /// v0.3.15 CENTRED grid: 4 columns, not 3 (see map.rs), and
    /// the centre tile's top-left corner in logical px
    /// (tile_centre_x_px / tile_centre_y_px), so the tile model
    /// can place the grid centred on centre_lat/lon instead of
    /// anchored to tile boundaries at (0, 0) — the 0.3.14 pin
    /// mismatch (label ~2 tiles south of the rendered pin,
    /// pin moved ~6 blocks north on rejoin). The pin math uses
    /// map_visible_height_tiles (win_h / tile_px), the VISIBLE
    /// height in tiles, not tile_rows — the grid has spare rows
    /// above and below the visible area, and the old rows math
    /// stretched every tap's lat/lon by rows/visible.
    pub tile_rows: usize,
    /// v0.3.25 dynamic grid: column count for the current window
    /// (5 on phones, more on tablets/foldables), the visible
    /// width in tiles (win_w / tile_px, no longer always 3).
    /// v0.3.29: cells render at render_px (512) with style
    /// sizes scaled by px_per_logical = render_px / tile_px,
    /// so labels keep one readable logical size at any density.
    pub tile_cols: usize,
    pub tile_px: f32,
    pub tile_centre_x_px: f32,
    pub tile_centre_y_px: f32,
    pub map_visible_width_tiles: f32,
    pub map_visible_height_tiles: f32,
    pub render_px: u32,
    pub px_per_logical: f32,
    /// v0.3.25 small tweak: suppress the next map pin-drop until
    /// this instant. OPEN ROOM fires on press; the finger's
    /// release then lands on the creator map and used to drop or
    /// nudge the pin by ~100m. Set on every room load.
    pub suppress_pin_until: Option<std::time::Instant>,
    /// Last share-link URI handled from an incoming intent, so
    /// the 500ms poll does not reload the same room forever.
    pub last_intent_uri: Option<String>,
    /// v0.3.6 animated zoom: true while a zoom transition is
    /// running — the new zoom's tiles load into layer B and
    /// crossfade in, while layer A scales to match. While true,
    /// refresh_tiles targets layer B, so a pan mid-zoom does
    /// not clobber the incoming layer. `zoom_anim_start` is
    /// the zoom the animation started from, so a second zoom
    /// step mid-animation scales 2^(delta) from the start
    /// instead of compounding wrongly.
    pub zoom_animating: bool,
    pub zoom_anim_start: u8,
    /// v0.3.8 double-tap zoom: the last tap that dropped a pin
    /// (when it happened, and where, as map fractions). A second
    /// tap within 400ms at (nearly) the same spot is a
    /// double-tap, not a second pin — see is_double_tap and the
    /// drop-pin-at handler. Cleared when a double-tap zooms, so
    /// the tap after that is a fresh single tap again.
    pub last_pin_drop: Option<(std::time::Instant, f64, f64, f32, f32)>,
    /// v0.3.22 animated recentre: the centre glide in flight
    /// (if any) — from/to lat/lon, when it started, how long
    /// it runs. A drag (pan-map-by) cancels it, so the finger
    /// always wins over a programmatic move. See
    /// start_centre_anim below.
    pub centre_anim: Option<CentreAnim>,
    /// v0.3.23 photo-smooth pan: the fling in flight (if any)
    /// — velocity in logical px/s, when the last step ran, and
    /// the pixel offset accumulated since the last centre
    /// commit. The map layer translates under the finger via
    /// the Slint-owned map-pan-offset (no Rust round trip),
    /// and the centre only commits when the accumulated offset
    /// passes half a tile (~80px) or the fling ends — so the
    /// map never snaps to tile boundaries mid-drag. A new
    /// press, drag, pinch, zoom, or recentre cancels it.
    pub fling: Option<FlingAnim>,
    /// v0.3.23: recent pan-moved samples (time, dx, dy in
    /// logical px) for the fling velocity estimate at release.
    pub pan_samples: std::collections::VecDeque<(std::time::Instant, f32, f32)>,
    /// v0.3.27 pin-drop fix: the gesture classifier. A pin may
    /// drop ONLY when this says CleanTap on release — pinch,
    /// second finger, pan, long-press, and release-without-press
    /// (sheet/header release-through) all end Ignored/Pan. The
    /// Slint side mirrors the thresholds for pan routing; this
    /// is the final gate before any pin moves.
    pub gesture: MapGesture,
    /// When the current map press went down (tap duration gate).
    pub press_at: Option<std::time::Instant>,
    /// v0.3.27 live pinch: cumulative scale of the pinch in
    /// flight (1.0 = none). The tile layer scales live under
    /// the fingers; the zoom step commits on release.
    pub pinch_live_scale: f32,
    /// v0.3.34: last cumulative pinch/zoom-drag scale fed to
    /// MapLibre zoomBy deltas (1.0 = gesture start).
    pub maplibre_last_zoom_scale: f32,
    /// v0.3.31 one-finger double-tap-drag zoom: armed when a
    /// press lands within the double-tap window near the last
    /// pin drop; activates once vertical travel passes the tap
    /// threshold. (start_py, fx, fy, start_zoom, active).
    pub zoom_drag: Option<(f32, f64, f64, u8, bool)>,
    /// Pin state before the most recent tap-drop, so a
    /// double-tap zoom can put the pin back exactly where it
    /// was — zooming must never move a pin (the first tap of
    /// the double-tap already dropped it).
    pub pin_before_drop: Option<Option<(f64, f64)>>,
    pub pin_label_before_drop: String,
    /// Bumped on every pin change; a reverse-geocode thread
    /// only applies its label if the generation still matches
    /// (a double-tap restore must not be overwritten by the
    /// first tap's late label).
    pub pin_label_gen: u64,
    /// v0.3.32 deferred pin commit generation: a clean tap
    /// shows the pin at once but commits (toast + label) only
    /// after the double-tap window, so a double-tap / zoom
    /// gesture can never leave a pin or a "Pin dropped."
    /// toast behind. Bumped to cancel a pending commit.
    pub pending_pin_gen: u64,
    /// A tentative (uncommitted) pin is showing.
    pub pending_pin_active: bool,
    /// Zoom-scale animation generation (timer chain identity).
    pub zoom_scale_gen: u64,
    /// v0.3.23: when the last view (centre/zoom) was last
    /// persisted to the disk cache — throttled to one write
    /// per 2s, so a drag does not fsync on every tile refresh.
    pub last_view_saved_at: std::time::Instant,
}

/// v0.3.23: one inertial fling. `vx`/`vy` are the velocity in
/// logical px/s at the last step; `last` is when that step ran;
/// `ox`/`oy` are the pixel offset accumulated since the last
/// centre commit (the same offset the Slint layer shows). The
/// step chain (step_fling) decays the velocity ~6% per 16ms
/// frame and commits the centre whenever the offset passes
/// half a tile, so a long fling re-tiles smoothly instead of
/// jumping at the end.
#[derive(Debug, Clone, Copy)]
pub struct FlingAnim {
    pub vx: f32,
    pub vy: f32,
    pub last: std::time::Instant,
    pub ox: f32,
    pub oy: f32,
    /// When this fling was created — the step chain's identity.
    /// `last` moves every step, so it cannot identify the chain;
    /// `started` never changes, so a cancel (or a newer fling)
    /// is detected when the live fling's `started` differs.
    pub started: std::time::Instant,
}

/// The tile load state machine (v0.3.2) — the unit-tested source
/// of truth for "is the map still loading, and should it retry".
///
/// Root cause of the 0.3.1 first-open pink third, found by
/// reading refresh_tiles against the Ramus timeline:
/// 1. The first refresh ran at APP STARTUP (run_ui, before
///    ui.run(), while screen == 0), so its retries were spent
///    before the user ever saw the map — by the time NEW QUEST
///    was tapped, the 2-attempt budget was already gone.
/// 2. When the budget was spent, the completion handler set
///    `map-loading = false` EVEN THOUGH tiles were still
///    missing, so the overlay never showed during the stall.
/// 3. Each tile fetch built a fresh reqwest client (a new TLS
///    handshake per attempt), so the 9-tile burst was up to 27
///    handshakes — OSM throttles that, and the last-launched
///    tiles (the right column, centre-first ordering) failed.
/// 4. The completion counter (`done`/`failed` Arcs) was only
///    incremented inside the event-loop closure AFTER a stale
///    generation check — a stale tile's early return skipped
///    the count, so the "all done" branch could never fire
///    for the new generation either.
///
/// The fix, all in this struct + refresh_tiles:
/// - `pending` is the set of grid indices still missing for
///   the CURRENT generation. Loading is true while pending is
///   non-empty OR a retry is scheduled — it can never be
///   cleared while a tile is still blank.
/// - A refresh that ends with failures schedules ONE delayed
///   re-refresh (2s) as long as the budget (12 attempts per
///   view, ~30s of throttle window) is not spent. The budget
///   resets when the centre/zoom changes OR when the creator
///   is (re)opened, so opening the map always starts fresh.
/// - The refresh itself is triggered on creator open
///   (on_new_quest), not only at startup, so the fetch and
///   the overlay start while the map is actually visible.
/// - Fetches run on a 3-worker pool (bounded concurrency,
///   OSM-friendly) over ONE shared client (tiles.rs), not 9
///   parallel threads each with its own client.
/// - Stale generations are dropped by the generation check
///   BEFORE they touch `pending`, and `pending` is replaced
///   wholesale by each new refresh — so a stale completion
///   can never clear the new generation's loading state.
#[derive(Debug, Clone, Default)]
pub struct TileLoadState {
    /// Grid indices (0..grid length) still missing for this
    /// generation. The grid is 4 columns x `tile_rows` rows in
    /// v0.3.15 (3 columns in v0.3.6), not a fixed 3x3 — the
    /// length varies with the window size.
    pub pending: std::collections::HashSet<usize>,
    /// Indices that failed in the current refresh.
    pub failed: std::collections::HashSet<usize>,
    /// Auto-retry re-refreshes spent on the current view.
    pub attempts: u32,
    /// A delayed re-refresh is already scheduled; don't schedule
    /// a second one for the same failure set.
    pub retry_scheduled: bool,
}

/// Auto-retry budget per view: 12 re-refreshes, 2s apart, is
/// ~30s of throttle window — far more than OSM's short burst
/// throttle lasts, and it resets on every pan/zoom/open.
pub const TILE_RETRY_BUDGET: u32 = 12;

impl TileLoadState {
    /// Start tracking a refresh: these indices are missing now.
    pub fn start(&mut self, misses: &[usize]) {
        self.pending = misses.iter().copied().collect();
        self.failed.clear();
        self.retry_scheduled = false;
    }

    /// One tile finished: remove it from pending; record a
    /// failure so the refresh knows a retry is owed.
    pub fn complete(&mut self, i: usize, ok: bool) {
        self.pending.remove(&i);
        if ok {
            self.failed.remove(&i);
        } else {
            self.failed.insert(i);
        }
    }

    /// True while any tile is still missing, or while a retry
    /// is scheduled to fetch one — the loading overlay must
    /// stay up in both cases. This is the ONLY predicate the
    /// overlay may be cleared by: never clear it while a tile
    /// is still blank.
    pub fn is_loading(&self) -> bool {
        !self.pending.is_empty() || self.retry_scheduled
    }

    /// True when the refresh finished but at least one tile
    /// failed — a retry is owed.
    pub fn needs_retry(&self) -> bool {
        self.pending.is_empty() && !self.failed.is_empty()
    }

    /// True when a retry is owed AND the budget is not spent.
    pub fn should_retry(&self) -> bool {
        self.needs_retry() && self.attempts < TILE_RETRY_BUDGET
    }

    /// True when the auto-retry budget is spent AND tiles are
    /// still missing — the load has FAILED, not just stalled.
    /// v0.3.3: "Loading map..." must never spin forever. When
    /// this is true, refresh_tiles clears the loading overlay
    /// and the UI shows the failure state ("Map tiles could
    /// not load — tap to retry") instead. A tap on that state
    /// (retry-tiles) or any pan/zoom/open resets `attempts` and
    /// re-fetches the failed tiles — they are never cached as
    /// blank, so they are never stranded.
    pub fn is_failed(&self) -> bool {
        self.needs_retry() && self.attempts >= TILE_RETRY_BUDGET
    }

    /// Grid indices that failed in the current refresh, for the
    /// failure state / retry path. Empty when nothing failed.
    pub fn failed_indices(&self) -> Vec<usize> {
        let mut v: Vec<usize> = self.failed.iter().copied().collect();
        v.sort_unstable();
        v
    }
}

/// Elide a long string to at most `max` chars, with "...".
/// Used for the collapsed sheet's "Pinned:" line (v0.3.2: it
/// truncated mid-word at the right edge, "Miami Beach,
/// Miami-[" — no wrap, no elision).
pub fn elide_text(text: &str, max: usize) -> String {
    let trimmed = text.trim();
    if trimmed.chars().count() <= max {
        trimmed.to_string()
    } else {
        let head: String = trimmed.chars().take(max.saturating_sub(3)).collect();
        format!("{head}...")
    }
}

/// One animated recentre (v0.3.22): the map glides from one
/// centre to another over CENTRE_ANIM_MS instead of jumping.
/// The animation is a chain of 16ms single-shot timers on the
/// Slint event loop (same pattern as the zoom animation's
/// finish_zoom_swap): each step eases the centre along the
/// from->to line with map::smoothstep, re-pins the UI and
/// refreshes tiles, so the tiles glide with the centre instead
/// of swapping underneath it. Stored in SharedState so a drag
/// can cancel it mid-flight (see on_pan_map_by) and a new
/// recentre replaces the old one instead of stacking.
#[derive(Debug, Clone, Copy)]
pub struct CentreAnim {
    pub from_lat: f64,
    pub from_lon: f64,
    pub to_lat: f64,
    pub to_lon: f64,
    pub started: std::time::Instant,
    pub duration_ms: u64,
}

impl Default for SharedState {
    fn default() -> Self {
        SharedState {
            room: None,
            live: None,
            live_etag: None,
            sync_gen: 0,
            sync_busy: false,
            centre_lat: DEFAULT_LAT,
            centre_lon: DEFAULT_LON,
            zoom: DEFAULT_ZOOM,
            pin: None,
            suggestions: Vec::new(),
            last_suggestion_query: String::new(),
            tile_cache: HashMap::new(),
            tile_cache_bytes: 0,
            map_gesture_active: false,
            multi_touch_active: false,
            last_multi_touch_at: None,
            maplibre_multi_forwarding: false,
            model_keys_a: Vec::new(),
            model_keys_b: Vec::new(),
            last_prefetch_view: None,
            tile_generation: 0,
            tile_load: TileLoadState::default(),
            last_tile_centre: (DEFAULT_LAT, DEFAULT_LON, DEFAULT_ZOOM),
            pinch_start_zoom: None,
            pinch_last_zoom: DEFAULT_ZOOM,
            // v0.3.6: 480x900 phone default — 160px tiles, 8
            // rows. v0.3.15: 4 columns, centred grid — the
            // centre tile's top-left is (win_w/2 - frac_x *
            // tile_px, win_h/2 - frac_y * tile_px), and the
            // visible height is win_h / tile_px tiles.
            // refresh_tiles recomputes all of these from the
            // real window size on every refresh.
            tile_rows: 8,
            tile_cols: 5,
            tile_px: 160.0,
            tile_centre_x_px: 240.0 - grid_centre_fraction(DEFAULT_LAT, DEFAULT_LON, DEFAULT_ZOOM).0 as f32 * 160.0,
            tile_centre_y_px: 450.0 - grid_centre_fraction(DEFAULT_LAT, DEFAULT_LON, DEFAULT_ZOOM).1 as f32 * 160.0,
            map_visible_width_tiles: 480.0 / 160.0,
            map_visible_height_tiles: 900.0 / 160.0,
            theme: MapTheme::Night,
            render_px: 512,
            px_per_logical: 512.0 / 160.0,
            suppress_pin_until: None,
            last_intent_uri: None,
            zoom_animating: false,
            zoom_anim_start: DEFAULT_ZOOM,
            last_pin_drop: None,
            centre_anim: None,
            fling: None,
            pan_samples: std::collections::VecDeque::new(),
            gesture: MapGesture::default(),
            press_at: None,
            pinch_live_scale: 1.0,
            maplibre_last_zoom_scale: 1.0,
            zoom_drag: None,
            pin_before_drop: None,
            pin_label_before_drop: String::new(),
            pin_label_gen: 0,
            pending_pin_gen: 0,
            pending_pin_active: false,
            zoom_scale_gen: 0,
            // Long ago, so the first refresh persists the view.
            last_view_saved_at: std::time::Instant::now()
                - std::time::Duration::from_secs(60),
        }
    }
}

/// Double-tap detection (v0.3.8): the top bar's + / - buttons
/// are gone, so double-tap is one of the two zoom paths (the
/// other is pinch). The Slint TouchArea used to fire
/// `double-clicked => zoom-map(1)` AND drop a pin on the second
/// tap's release, so a double-tap zoomed AND re-dropped the pin.
/// Now the Slint handler is gone and Rust decides: a tap is a
/// double-tap when the previous pin drop was under 400ms ago
/// and within 0.03 of the same map fraction in both axes
/// (about 14px on a 480px phone — a real second tap lands on
/// the same spot, a new tap elsewhere does not). Pure helper,
/// unit-tested; the handler passes the elapsed time so the
/// 400ms window is testable without sleeping.
pub fn is_double_tap(
    last: Option<(std::time::Instant, f64, f64)>,
    elapsed_ms: u128,
    fx: f64,
    fy: f64,
) -> bool {
    let Some((_, last_fx, last_fy)) = last else {
        return false;
    };
    elapsed_ms < 400 && (fx - last_fx).abs() < 0.03 && (fy - last_fy).abs() < 0.03
}

/// The quest description, shortened for a sent-quest card.
/// v0.3.1: the description existed in the form but was invisible
/// after sharing — the card showed only title, type, date, hearts
/// and pin. Cards now show the first 140 chars (full text when
/// shorter), so a quest's "what to do" is actually visible.
pub fn short_details(details: &str) -> String {
    let trimmed = details.trim();
    if trimmed.chars().count() <= 140 {
        trimmed.to_string()
    } else {
        let head: String = trimmed.chars().take(137).collect();
        format!("{head}...")
    }
}

/// Cache-key bucket for px-per-logical (x4, rounded).
pub fn k_bucket(px_per_logical: f32) -> u8 {
    (px_per_logical * 4.0).round().clamp(1.0, 255.0) as u8
}

/// Render resolution for a cell (v0.3.32): the physical pixels
/// the cell actually covers, rounded up to a 32px step,
/// clamped 320..=512. A typical phone cell is ~137 logical px
/// at scale 2.625 = ~360 physical px, so 384 render px is
/// already supersampled; the fixed 512 rendered 78% more
/// pixels than the display can show, every cell, every zoom.
pub fn render_px_for(tile_px: f32, scale_factor: f32) -> u32 {
    let physical = tile_px * scale_factor.max(0.5);
    ((physical / 32.0).ceil() as u32 * 32).clamp(320, 512)
}

/// UI-thread cache of Slint images per rendered cell
/// (v0.3.32). refresh_tiles used to convert every cell to a
/// fresh slint::Image on every pan commit — 40 cells, ~31MB
/// of pixel copies plus 40 GPU texture uploads, on the UI
/// thread, every ~120px of drag. That hitch is the jitter.
/// Images are not Send, so the cache is thread-local; every
/// caller here runs on the UI thread. Cloning a cached Image
/// shares the pixel buffer, so the renderer reuses its
/// texture. Key: (zoom, x, y, theme, bucket, placeholder).
thread_local! {
    static CELL_IMAGES: std::cell::RefCell<
        HashMap<(u8, u32, u32, u8, u8, bool), slint::Image>,
    > = std::cell::RefCell::new(HashMap::new());
}

fn cell_image(
    key: (u8, u32, u32, u8, u8, bool),
    tile: &GradedTile,
) -> slint::Image {
    CELL_IMAGES.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some(img) = cache.get(&key) {
            return img.clone();
        }
        if cache.len() >= 192 {
            cache.clear();
        }
        let img = tile.to_slint_image();
        cache.insert(key, img.clone());
        img
    })
}

fn cell_image_cached(key: (u8, u32, u32, u8, u8, bool)) -> Option<slint::Image> {
    CELL_IMAGES.with(|cache| cache.borrow().get(&key).cloned())
}

fn blank_image(theme: MapTheme) -> slint::Image {
    cell_image((0, 0, 0, theme.as_u8(), 0, true), &blank_tile(theme))
}

/// A cached rendered cell, if one was rendered before at this
/// theme and label scale.
pub fn cached_tile(
    state: &SharedState,
    zoom: u8,
    x: u32,
    y: u32,
    theme: MapTheme,
    bucket: u8,
) -> Option<GradedTile> {
    state.tile_cache.get(&(zoom, x, y, theme.as_u8(), bucket)).cloned()
}

/// In-memory cell cache bounds: at most 80 entries and ~64MB
/// of pixels, whichever bites first. A 512 cell is ~786KB, so
/// entries alone no longer bound memory.
pub const MAX_MEMORY_TILES: usize = 80;
pub const MAX_MEMORY_TILE_BYTES: usize = 64 * 1024 * 1024;

/// Store a rendered cell in the cache, keeping it bounded.
/// Eviction prefers cells from OTHER zoom levels / themes first
/// (the previous view's cells are the right ones to drop, not
/// the current view's), then anything else.
pub fn store_tile(
    state: &mut SharedState,
    zoom: u8,
    x: u32,
    y: u32,
    theme: MapTheme,
    bucket: u8,
    tile: GradedTile,
) {
    let key = (zoom, x, y, theme.as_u8(), bucket);
    if let Some(old) = state.tile_cache.insert(key, tile) {
        state.tile_cache_bytes = state.tile_cache_bytes.saturating_sub(old.pixels.len());
    }
    state.tile_cache_bytes += state.tile_cache[&key].pixels.len();
    loop {
        if state.tile_cache.len() <= MAX_MEMORY_TILES
            && state.tile_cache_bytes <= MAX_MEMORY_TILE_BYTES
        {
            break;
        }
        let victim = state
            .tile_cache
            .keys()
            .find(|(z, _, _, t, _)| *z != zoom || *t != theme.as_u8())
            .cloned()
            .or_else(|| {
                state
                    .tile_cache
                    .keys()
                    .find(|k| **k != key)
                    .cloned()
            });
        match victim {
            Some(k) => {
                if let Some(old) = state.tile_cache.remove(&k) {
                    state.tile_cache_bytes =
                        state.tile_cache_bytes.saturating_sub(old.pixels.len());
                }
            }
            None => break,
        }
    }
}

/// Build a tile model for the map: one MapTile per grid cell,
/// each drawn SQUARE at `tile_px` with `image-fit: fill` (see
/// ui/app.slint) — no cropping, no upscale, no seam. `images`
/// is one slint::Image per cell, in reading order, for the
/// v0.3.15 CENTRED grid: 4 columns, centre tile at (col 2,
/// row rows/2), whose top-left corner is
/// (centre_tile_x, centre_tile_y) in logical px — so the
/// centre lat/lon sits exactly at the screen centre and the
/// tiles agree with the pin math (see map.rs v0.3.15 note).
/// The old anchored model (tile (cx-1, cy-rows/2) at x=0, y=0)
/// is what made every pin's label ~2 tiles off its rendered
/// street in 0.3.14.
fn build_tile_model(
    images: Vec<slint::Image>,
    tile_px: f32,
    rows: usize,
    cols: usize,
    centre_tile_x: f32,
    centre_tile_y: f32,
) -> ModelRc<MapTile> {
    let centre_row = (rows.max(3) / 2) as f32;
    let centre_col = (cols.max(4) / 2) as f32;
    let tiles: Vec<MapTile> = images
        .into_iter()
        .enumerate()
        .map(|(i, image)| MapTile {
            image,
            x: centre_tile_x + ((i % cols) as f32 - centre_col) * tile_px,
            y: centre_tile_y + ((i / cols) as f32 - centre_row) * tile_px,
        })
        .collect();
    ModelRc::new(VecModel::from(tiles))
}

/// A model of blank tiles for a grid of `cells` cells.
fn blank_tile_model(
    cells: usize,
    tile_px: f32,
    rows: usize,
    cols: usize,
    centre_tile_x: f32,
    centre_tile_y: f32,
    theme: MapTheme,
) -> ModelRc<MapTile> {
    let blank = blank_image(theme);
    build_tile_model(vec![blank; cells], tile_px, rows, cols, centre_tile_x, centre_tile_y)
}

/// v0.3.33 frame-budgeted cell application. Worker
/// completions used to set_row_data one by one as they
/// landed: up to 40 model notifications + texture uploads
/// staggered across the gesture, each forcing layout/render
/// work on the UI thread — visible pop/jitter, worst during
/// zoom refine. Now completions queue here (UI thread only,
/// hence thread-local) and flush at most
/// CELL_FLUSH_PER_FRAME per 16ms tick. Layer B (zoom refine,
/// invisible until complete) is held entirely and applied
/// in one batch by finish_zoom_swap, so the scaled layer A
/// stays photo-smooth under the fingers and B swaps in once,
/// geographically aligned, with no per-cell pop.
pub const CELL_FLUSH_PER_FRAME: usize = 6;

struct PendingCell {
    layer_b: bool,
    generation: u64,
    index: usize,
    tile: MapTile,
    key: ModelCellKey,
}

thread_local! {
    static PENDING_CELLS: std::cell::RefCell<Vec<PendingCell>> =
        const { std::cell::RefCell::new(Vec::new()) };
    static CELL_FLUSH_SCHEDULED: std::cell::Cell<bool> =
        const { std::cell::Cell::new(false) };
}

fn queue_cell_update(
    weak: Weak<AppWindow>,
    state: Arc<Mutex<SharedState>>,
    pending: PendingCell,
) {
    let is_b = pending.layer_b;
    PENDING_CELLS.with(|q| q.borrow_mut().push(pending));
    if is_b {
        return; // held until finish_zoom_swap
    }
    let scheduled = CELL_FLUSH_SCHEDULED.with(|f| f.replace(true));
    if !scheduled {
        slint::Timer::single_shot(std::time::Duration::from_millis(16), move || {
            CELL_FLUSH_SCHEDULED.with(|f| f.set(false));
            flush_cell_updates(weak, state, false);
        });
    }
}

fn flush_cell_updates(
    weak: Weak<AppWindow>,
    state: Arc<Mutex<SharedState>>,
    include_b: bool,
) {
    let Some(ui) = weak.upgrade() else { return };
    let generation = state.lock().unwrap().tile_generation;
    let mut batch: Vec<PendingCell> = Vec::new();
    PENDING_CELLS.with(|q| {
        let mut q = q.borrow_mut();
        // Drop stale generations outright.
        q.retain(|p| p.generation == generation);
        let mut i = 0;
        while i < q.len() && batch.len() < CELL_FLUSH_PER_FRAME {
            if q[i].layer_b && !include_b {
                i += 1;
                continue;
            }
            batch.push(q.remove(i));
        }
        // Layer B flush (zoom swap) takes ALL B cells at
        // once: one model batch, one render.
        if include_b {
            let mut i = 0;
            while i < q.len() {
                if q[i].layer_b {
                    batch.push(q.remove(i));
                } else {
                    i += 1;
                }
            }
        }
    });
    for p in batch {
        let model = if p.layer_b { ui.get_map_tiles_b() } else { ui.get_map_tiles_a() };
        model.set_row_data(p.index, p.tile);
        let mut st = state.lock().unwrap();
        let keys = if p.layer_b { &mut st.model_keys_b } else { &mut st.model_keys_a };
        if p.index < keys.len() {
            keys[p.index] = p.key;
        }
    }
    // More layer-A cells waiting: keep flushing per frame.
    let more_a = PENDING_CELLS.with(|q| {
        q.borrow().iter().any(|p| !p.layer_b && p.generation == generation)
    });
    if more_a && !CELL_FLUSH_SCHEDULED.with(|f| f.replace(true)) {
        slint::Timer::single_shot(std::time::Duration::from_millis(16), move || {
            CELL_FLUSH_SCHEDULED.with(|f| f.set(false));
            flush_cell_updates(weak, state, false);
        });
    }
}

/// First letter of a name, uppercased, or "?" when empty.
/// Used for the avatar on typing AND on rejoin (v0.2.1 bug: the
/// rejoin path never set it, so it stayed "?" after COMING BACK).
pub fn avatar_initial_for(name: &str) -> String {
    name.chars()
        .next()
        .map(|c| c.to_ascii_uppercase().to_string())
        .unwrap_or_else(|| "?".to_string())
}

/// Apply a searched place to the map state: centre on it AND set
/// the pin to it. v0.2.1 bug: search only set the label, not the
/// pin, so SHARE still failed with "Pick a location first".
/// Returns the pin lat/lon, or None when the place has none.
pub fn apply_place_to_state(state: &mut SharedState, place: &Place) -> Option<(f64, f64)> {
    let (lat, lon) = (place.lat_f64()?, place.lon_f64()?);
    state.centre_lat = lat;
    state.centre_lon = lon;
    state.pin = Some((lat, lon));
    Some((lat, lon))
}

/// Where the pin should be drawn on the map rectangle, as a
/// fraction (0.0..1.0) of its width/height, or None when the pin
/// is off the visible tiles. v0.3.15: uses the CENTRED math
/// (map_fraction_from_latlon_centred) with the VISIBLE height
/// in tiles — the old row-aware math assumed the rectangle was
/// centred on the centre AND `tile_rows` tiles tall, while the
/// rendered grid was anchored to tile boundaries; that mismatch
/// is the 0.3.14 pin/label bug (pin rendered ~2 tiles north of
/// its label's street, and moved on rejoin). A pin at the
/// centre now draws at (0.5, 0.5) and sits on its own street.
pub fn pin_fraction_for(state: &SharedState) -> Option<(f64, f64)> {
    let (lat, lon) = state.pin?;
    map_fraction_from_latlon_centred_sized(
        state.centre_lat,
        state.centre_lon,
        state.zoom,
        state.map_visible_width_tiles as f64,
        state.map_visible_height_tiles as f64,
        lat,
        lon,
    )
}

/// Push the pin's drawn position into the UI (and has-pin).
/// Call after any centre / zoom / pin change.
/// v0.3.27 persistent multi-pin room: ALSO pushes every quest
/// pin in the room (map-pins model), so all pins stay visible
/// on the map at once — drop a pin, share it, it stays; add
/// another and another. The big gift marker is the draft pin
/// for the next quest; quest pins are smaller type-coloured
/// markers under it.
pub fn set_pin_ui(ui: &AppWindow, state: &SharedState) {
    match pin_fraction_for(state) {
        Some((fx, fy)) => {
            ui.set_pin_x(fx as f32);
            ui.set_pin_y(fy as f32);
            ui.set_pin_visible(true);
        }
        None => ui.set_pin_visible(false),
    }
    ui.set_has_pin(state.pin.is_some());
    let pins: Vec<MapPin> = state
        .room
        .as_ref()
        .map(|room| {
            room.missions
                .iter()
                .filter_map(|m| {
                    let (lat, lon) = (m.lat?, m.lon?);
                    let (fx, fy) = map_fraction_from_latlon_centred_sized(
                        state.centre_lat,
                        state.centre_lon,
                        state.zoom,
                        state.map_visible_width_tiles as f64,
                        state.map_visible_height_tiles as f64,
                        lat,
                        lon,
                    )?;
                    Some(MapPin {
                        x: fx as f32,
                        y: fy as f32,
                        visible: (-0.15..=1.15).contains(&fx) && (-0.15..=1.15).contains(&fy),
                        kind: m.quest_type.icon_index(),
                        done: m.done,
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    ui.set_map_pins(ModelRc::new(VecModel::from(pins)));
    // v0.3.34: MapLibre GeoJSON pins track the camera on the
    // GPU; type colours, done dimmed, numbered labels, plus
    // the draft gift pin.
    if crate::maplibre::active() {
        const TYPE_HEX: [&str; 8] = [
            "#F5A623", "#34C759", "#2F9DFF", "#8E6BFF",
            "#FF6B2C", "#FF2E7E", "#2EE6C8", "#7C8DB0",
        ];
        let mut geo: Vec<(f64, f64, &str, f64, String)> = Vec::new();
        if let Some(room) = &state.room {
            for (i, m) in room.missions.iter().enumerate() {
                if let (Some(lat), Some(lon)) = (m.lat, m.lon) {
                    geo.push((
                        lat,
                        lon,
                        TYPE_HEX[m.quest_type.icon_index() as usize % 8],
                        if m.done { 0.45 } else { 1.0 },
                        format!("{}", i + 1),
                    ));
                }
            }
        }
        if let Some((lat, lon)) = state.pin {
            geo.push((lat, lon, "#FF2E7E", 1.0, String::new()));
        }
        let refs: Vec<(f64, f64, &str, f64, &str)> = geo
            .iter()
            .map(|(a, b, c, d, e)| (*a, *b, *c, *d, e.as_str()))
            .collect();
        crate::maplibre::set_pins_geojson(&crate::maplibre::pins_geojson(&refs));
    }
}

/// What deleting a quest did to the room (v0.3.27 lifecycle).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeleteOutcome {
    /// Quest removed, pins remain: SAME room, same code/link.
    Removed { remaining: usize },
    /// The LAST pin was removed: the whole link is removed
    /// from existence and everything resets — the next share
    /// generates a brand-new room/link/code. This is the only
    /// way a new link is ever generated.
    Reset,
    NotFound,
}

/// True when deleting quest `id` would remove the room's
/// LAST pin (v0.3.30): that delete expires the session and
/// its live link, so the UI asks first. Non-last deletes and
/// pin-less quests never prompt. Pure, unit-tested.
pub fn is_last_pin_delete(room: &Room, id: &str) -> bool {
    let pinned: Vec<&Mission> = room.missions.iter().filter(|m| m.has_pin()).collect();
    pinned.len() == 1 && pinned[0].id == id
}

/// Delete a quest from the room in state, applying Yaro's
/// lifecycle: the room/link identity persists while at least
/// one pin exists; removing every single pin resets it.
/// Pure state transition (file/UI handling is the caller's),
/// unit-tested below.
pub fn delete_quest_from_state(state: &mut SharedState, id: &str) -> DeleteOutcome {
    let Some(room) = state.room.as_mut() else {
        return DeleteOutcome::NotFound;
    };
    if !room.delete_mission(id) {
        return DeleteOutcome::NotFound;
    }
    let remaining = room.missions.iter().filter(|m| m.has_pin()).count();
    if remaining == 0 {
        state.room = None;
        state.pin = None;
        state.pin_before_drop = None;
        DeleteOutcome::Reset
    } else {
        // Draft pin follows the most recent remaining quest pin,
        // so it never points at a deleted quest's spot.
        if let Some(m) = room.missions.iter().rev().find(|m| m.has_pin()) {
            state.pin = Some((m.lat.unwrap(), m.lon.unwrap()));
        }
        DeleteOutcome::Removed { remaining }
    }
}

/// v0.3.12: restore a room's pin from its first pinned quest,
/// or clear the pin when the room has none. Pure + unit-tested
/// (see the tests below); both rejoin paths (code and link) use
/// it, so a rejoin can never leave a STALE pin from a previous
/// room behind, and a pin-less room never inherits one.
///
/// The 0.3.11 Ramus test saw LOCATION "Search at the top or
/// tap the map to drop a pin." and the default Miami Beach
/// centre after a rejoin — but the tester had deleted the only
/// quest before leaving, so that room legitimately had no pin
/// to restore. The pre-0.3.12 code only restored when a pinned
/// mission existed and otherwise left pin/centre/label
/// untouched, so the same symptom would ALSO appear if a room
/// were rejoined while a stale pin was still in state (the old
/// pin would survive, pointing at the wrong place). Now the
/// else-branch explicitly clears: centre back to default, pin
/// None, label None (the caller sets location_label to "").
/// Returns the location label to show, or None when there is
/// no pinned quest (whether or not the pinned quest has a
/// label — a pinned quest with no label still clears a stale
/// label, it just shows nothing).
pub fn restore_room_pin_state(state: &mut SharedState, room: &Room) -> Option<String> {
    // v0.3.30: the MOST RECENT pinned quest, matching delete
    // and live-sync ("draft pin follows the newest pin"). The
    // first-quest restore left the collapsed sheet showing an
    // old address after resuming a multi-pin session.
    if let Some(m) = room
        .missions
        .iter()
        .rev()
        .find(|m| m.lat.is_some() && m.lon.is_some())
    {
        let (lat, lon) = (m.lat.unwrap(), m.lon.unwrap());
        state.centre_lat = lat;
        state.centre_lon = lon;
        state.pin = Some((lat, lon));
        m.location_label.clone()
    } else {
        state.centre_lat = DEFAULT_LAT;
        state.centre_lon = DEFAULT_LON;
        state.pin = None;
        None
    }
}

fn sent_meta(mission: &Mission) -> String {
    let date = mission.created_at.format("%b %d, %Y %I:%M %p").to_string();
    let pin = if mission.has_pin() { " - Dropped pin" } else { "" };
    let hearts = if mission.reward_hearts == 1 { "1 heart".to_string() } else { format!("{} hearts", mission.reward_hearts) };
    format!("{date} - {hearts}{pin}")
}

/// Build the room for a SHARE QUEST tap, from the LIVE values
/// read at tap time — the UI's sender/partner/title right now,
/// and the pin lat/lon from state right now. Returns the room
/// with the new mission pushed, or the missing fields (in form
/// order) when validation fails.
///
/// v0.3.6: this is the fix for the 0.3.5 share "regression".
/// The validator itself was never stale — it reads live state.
/// What actually happened in the 0.3.5 Ramus test: a
/// focus-scroll mis-tap put the partner's text into the sender
/// field, so PARTNER'S NAME was empty at tap time and the
/// validator correctly refused — but the generic error never
/// said which field was missing, and it stayed on screen after
/// the field was filled, so the next tap looked like it had
/// also failed. Extracting the build here makes the exact flow
/// unit-testable: fill names + preset + tap pin at zoom 18 ->
/// share must succeed (see the test below). The handler still
/// owns saving and the UI updates.
pub fn build_shared_room(
    sender: &str,
    partner: &str,
    title: &str,
    details: &str,
    quest_type: QuestType,
    reward: Reward,
    location_label: Option<String>,
    pin: Option<(f64, f64)>,
    photo_path: &str,
    existing: Option<Room>,
) -> Result<Room, Vec<&'static str>> {
    let missing = missing_fields(sender, partner, title, pin);
    if !missing.is_empty() {
        return Err(missing);
    }
    let (lat, lon) = pin.unwrap();
    let mission = Mission::new(
        title.trim().to_string(),
        details.trim().to_string(),
        quest_type,
        reward,
        location_label,
        Some(lat),
        Some(lon),
    );
    let mut room = existing.unwrap_or_else(|| create_room(sender, partner));
    room.sender_name = sender.trim().to_string();
    room.partner_name = partner.trim().to_string();
    room.partner_photo_path = if photo_path.trim().is_empty() { None } else { Some(photo_path.trim().to_string()) };
    room.missions.push(mission);
    Ok(room)
}

/// The toast shown for a SHARE QUEST attempt, before any save.
/// Validation failures return the exact user-facing message;
/// a complete quest returns the success message. v0.2.1: the
/// share handler MUST call this on every attempt and set the
/// toast (plus the persistent share-error line) — in 0.2.0 a
/// tap with no pin showed nothing at all, so the storage fix
/// could not even be tested.
pub fn share_toast_for(
    sender: &str,
    partner: &str,
    title: &str,
    pin: Option<(f64, f64)>,
) -> String {
    let problems = validate_quest(sender, partner, title, pin);
    if let Some(first) = problems.into_iter().next() {
        first
    } else {
        "Quest saved and link copied. Send it to your partner.".to_string()
    }
}

fn set_sent_quests(ui: &AppWindow, room: &Option<Room>) {
    let quests: Vec<SentQuest> = room
        .as_ref()
        .map(|r| {
            r.missions
                .iter()
                .rev()
                .map(|m| SentQuest {
                    // ASCII only: "Buy her flowers - Gifts", no glyph.
                    title: format!("{} - {}", m.title, m.quest_type.label()).into(),
                    meta: sent_meta(m).into(),
                    // v0.3.1: the description is on the card now —
                    // before this it was saved but never displayed.
                    details: short_details(&m.details).into(),
                    id: m.id.clone().into(),
                    done: m.done,
                    hearts: m.reward_hearts as i32,
                })
                .collect()
        })
        .unwrap_or_default();
    let count = quests.len() as i32;
    ui.set_sent_quests(ModelRc::new(VecModel::from(quests)));
    ui.set_sent_count(count);
    // v0.2.1 progress view: sent vs done + hearts earned.
    let (done, total, hearts, text, fraction) = room
        .as_ref()
        .map(|r| {
            let done = r.done_count() as i32;
            let total = r.missions.len() as i32;
            (
                done,
                total,
                r.hearts_earned() as i32,
                r.progress_text(),
                if total > 0 { done as f32 / total as f32 } else { 0.0 },
            )
        })
        .unwrap_or((0, 0, 0, "No quests sent yet".to_string(), 0.0));
    ui.set_progress_done(done);
    ui.set_progress_total(total);
    ui.set_progress_hearts(hearts);
    ui.set_progress_text(text.into());
    ui.set_progress_fraction(fraction);
}

/// The collapsed bottom sheet's two summary lines (v0.3.0):
/// line 1 is the pin state, line 2 is the quest (or the hint that
/// the form lives in the sheet). The Slint sheet shows exactly
/// these strings; this helper is the unit-tested source of truth
/// for the wording, so the sheet summary cannot drift from it.
pub fn sheet_summary(has_pin: bool, location_label: &str, quest_title: &str) -> (String, String) {
    // v0.3.2: both lines are elided (56 chars) — the collapsed
    // sheet's "Pinned:" line used to truncate mid-word at the
    // right edge with no "...", because the Slint text had no
    // wrap/elision and the label can be a full reverse-geocoded
    // address. The Slint collapsed lines also carry
    // `overflow: elide;` as a second layer.
    let line1 = if has_pin {
        if location_label.is_empty() {
            "Pinned location".to_string()
        } else {
            elide_text(&format!("Pinned: {location_label}"), 56)
        }
    } else {
        "Tap the map to drop a pin".to_string()
    };
    let line2 = if quest_title.is_empty() {
        "New Quest - names, quest, and sharing live here".to_string()
    } else {
        elide_text(quest_title, 56)
    };
    (line1, line2)
}

/// Toggle a sent quest's done flag, persist the room, and refresh
/// the sent list + progress. Returns the toast to show, or None
/// when no room is open or the id is unknown.
pub fn toggle_done_toast(room: &mut Option<Room>, id: &str) -> Option<String> {
    let room = room.as_mut()?;
    let done = room.toggle_done(id)?;
    let hearts = room
        .missions
        .iter()
        .find(|m| m.id == id)
        .map(|m| m.reward_hearts)
        .unwrap_or(0);
    Some(if done {
        format!("Quest done - {} heart{} earned.", hearts, if hearts == 1 { "" } else { "s" })
    } else {
        "Quest marked not done.".to_string()
    })
}

/// Tile size in logical pixels for a window width (v0.3.7).
/// Logical size from a physical size and a scale factor: divide
/// both axes by the scale. Pure, so it is unit-testable without a
/// window.
///
/// v0.3.17 root cause of the 0.3.16 pin/label bias (PROVEN by
/// measurement, not guessed): `slint::Window::size()` returns the
/// size **in physical screen coordinates** (Slint 1.19.1 api.rs:
/// "Returns the size of the window on the screen, in physical
/// screen coordinates"), but the Slint layout — map-rect, the pin
/// fractions, map-tile-px — is in LOGICAL pixels. refresh_tiles
/// used the physical size as if it were logical, so on the Ramus
/// device (720x1616 physical at scale ~1.69) it computed
/// tile_px = 720/3 = 240 instead of 426/3 = 142, and put the
/// grid centre at logical (360, 808) instead of the window
/// centre (213, 478). Every tile then rendered 1.69x too big
/// (240 logical = 406 physical px) with the whole grid shifted
/// down-right, so the tile content at a tap sat ~1.4 tiles NORTH
/// of the lat/lon the (correct, logical) pin math computed for
/// that tap: a tap on Alton Rd ~26th St reverse-geocoded to
/// Española Way ~14th St, ~12 blocks south, and a rejoined pin
/// rendered at screen centre over ~25th St instead of its own
/// ~14th St street. Proof: a least-squares fit of 9 Nominatim
/// street latitudes against their screen-y in the 0.3.16
/// map-0s screenshot gives tile size ~396 physical px and a
/// grid centre at physical (609, 1366) — exactly the
/// physical-as-logical geometry (240 logical tiles, centre tile
/// top-left physical (451, 989)) — and a tile composite built
/// with that geometry aligns landmark-for-landmark with the
/// screenshot, while the correct-logical composite does not.
/// On desktop the scale is 1.0, so physical == logical and the
/// bug was invisible there — which is why every desktop check
/// passed while Ramus showed the bias. The fix: divide by
/// `Window::scale_factor()` here, and use this helper for EVERY
/// window-size read (refresh_tiles and run_ui). A zero or
/// negative scale (window not yet created) falls back to 1.0.
pub fn logical_size_from_physical(width: f32, height: f32, scale: f32) -> (f32, f32) {
    let scale = if scale > 0.0 { scale } else { 1.0 };
    (width / scale, height / scale)
}

/// The window's size in LOGICAL pixels — the units the Slint
/// layout uses. Never use `ui.window().size()` directly for
/// layout geometry: it is physical (see above).
pub fn logical_window_size(ui: &AppWindow) -> (f32, f32) {
    let size = ui.window().size();
    logical_size_from_physical(size.width as f32, size.height as f32, ui.window().scale_factor())
}

/// The map is 3 columns wide, so a tile is window-width / 3.
///
/// v0.3.7 root cause of the 0.3.6 blank map (found by reading
/// refresh_tiles against the Ramus 0.3.6 screenshots): the
/// Slint tile Images bind their width/height to the
/// `map-tile-px` property, but Rust wrote that property EXACTLY
/// ONCE — in run_ui, before ui.run(), from ui.window().size().
/// On Android the window/surface does not exist yet when
/// android_main runs, so that size is 0x0 and map-tile-px was
/// set to (0/3).max(1.0) = **1px** — and refresh_tiles NEVER
/// wrote it again, even though it recomputed the correct
/// tile_px from the live window size on every refresh and used
/// it for the tiles' x/y positions. So every tile rendered as
/// a 1x1px image at the right grid position: invisible, and the
/// map showed only Theme.map-bg solid pink. The fetches
/// SUCCEEDED (network was fine — reverse-geocode worked), so
/// loading cleared and no failure state ever showed, which is
/// exactly the Ramus 0.3.6 timeline: solid pink at 0s/7s/17s,
/// byte-identical, no overlay, no failure, zoom labels changing.
/// On desktop the bug was invisible: QUESTDROP_DESKTOP_SIZE
/// sets the window to 480x900 BEFORE run_ui reads it, so the
/// one-time write was the correct 160px. The fix: refresh_tiles
/// writes map-tile-px from the LIVE window size on EVERY
/// refresh (see below), and this helper falls back to the
/// 480px-phone default (160px, the Slint property default)
/// when the window is not yet sized, instead of 1px — so even
/// the pre-run startup refresh builds a visible-sized grid.
pub fn tile_px_for_window(win_w: f32) -> f32 {
    if win_w < 100.0 {
        160.0
    } else {
        // v0.3.25 dynamic highest resolution: cap the logical
        // tile at 176px. The old win_w/3 stretched three 256px
        // tiles across ANY screen — on a 1280-logical tablet
        // that is a 427-logical / ~853-physical cell from a
        // 256px source, hopelessly blurry. Capped, the tablet
        // shows ~7.3 tiles across at phone-like label size and
        // the supersample factor (tiles.rs) covers the physical
        // pixels. Phones (win_w <= 528) are unchanged.
        (win_w / 3.0).clamp(112.0, 176.0)
    }
}

/// The centre (lat, lon, zoom) a tile-grid refresh is for,
/// read under ONE lock acquisition.
///
/// v0.3.16 root cause of the 0.3.15 launch ANR (proven with a
/// minimal repro + [boot] markers + strace): refresh_tiles
/// called `grid_centre_fraction(state.lock().unwrap().centre_lat,
/// state.lock().unwrap().centre_lon, state.lock().unwrap().zoom)`.
/// The three `MutexGuard` temporaries live until the end of the
/// enclosing call expression, so the first guard was still
/// alive when the second `lock()` ran — `std::sync::Mutex` is
/// not re-entrant, so the main thread deadlocked on itself
/// before the first [tile] log, before `ui.run()`, and therefore
/// before the NativeActivity window was ever added: on Android
/// that is exactly "Input dispatching timed out (Application
/// does not have a focused window)", and on desktop the same
/// hang (main thread parked on a futex, X connected, zero
/// output). The centred-grid math was innocent; the lock
/// pattern was the bug. NEVER lock the same Mutex twice in one
/// expression — read everything under one lock into locals
/// first. The build script greps for the shape (two adjacent
/// lines both containing `.lock().unwrap()` in src/).
pub fn centre_for_grid(state: &Mutex<SharedState>) -> (f64, f64, u8) {
    let s = state.lock().unwrap();
    (s.centre_lat, s.centre_lon, s.zoom)
}

/// Refresh the map tile grid for the current centre/zoom.
/// v0.3.6 rewrite of the v0.3.2 version. The v0.3.2 version
/// rendered 9 tiles into 3 NON-SQUARE cells (160x300px on a
/// 480x900 phone) with `image-fit: cover`, so each tile was
/// scaled to cover the cell and cropped horizontally — each
/// column showed only the centre slice of its tile at ~2.5x
/// upscale, geographically discontinuous between columns,
/// blurry, with a hard tone/sharpness step at every column
/// boundary (the 0.3.5 seam at x~0.31). Grading is deterministic
/// per pixel and could never explain it; the RENDER was the
/// cause. Now the grid is sized to the real map rectangle —
/// v0.3.15: 4 columns, `rows` rows of SQUARE tiles
/// (`tile_grid_centred`), CENTRED on centre_lat/lon (the centre
/// tile's top-left is win_w/2 - frac_x*tile_px, win_h/2 -
/// frac_y*tile_px), drawn with `image-fit: fill` at exactly
/// tile_px — so every column is the same zoom, the same size,
/// the same source, AND the tiles agree with the pin math (the
/// anchored 3-column grid is what made every pin's label ~2
/// tiles off its rendered street in 0.3.14).
/// The tiles live in a Slint `MapTile` model (layer A, and layer
/// B during a zoom animation), not in nine fixed properties.
///
/// The v0.3.2 guarantees are kept:
/// - cached tiles go up immediately, on the UI thread;
/// - the rest fetch from a 3-WORKER POOL (bounded concurrency,
///   OSM-friendly) over ONE shared client (tiles.rs), centre
///   tile first, each tile swapping in the moment it arrives;
/// - completion is tracked by TileLoadState.pending: the
///   loading overlay is set BEFORE any fetch starts and is
///   cleared ONLY when pending is empty AND no retry is owed
///   (TileLoadState::is_loading) — it can never be cleared
///   while a tile is still blank;
/// - a refresh that ends with failures schedules ONE delayed
///   re-refresh after 2s (budget 12 per view, ~30s of throttle
///   window), so a throttled column is re-fetched until it
///   lands, with the overlay up the whole time;
/// - a fetch from an older refresh (stale generation) is
///   dropped BEFORE it touches the load state, so it can
///   never clear the new generation's loading flag;
/// - the zoom animation scales the current tiles immediately,
///   so a pinch / double-tap has an instant visible effect
///   even before the new tiles arrive (v0.3.8: the old "Zoom N"
///   label is gone with the top bar).
/// slint::Image is not Send, so the GradedTiles (plain owned
/// pixel data) cross the thread boundary and are converted to
/// Slint images on the UI thread, inside the closures.
/// Unused-import note: AtomicUsize/Ordering are kept for the
/// worker-pool queue length bookkeeping below.
fn refresh_tiles(weak: Weak<AppWindow>, state: Arc<Mutex<SharedState>>) {
    // v0.3.34 MapLibre arc: on Android the GPU map engine
    // renders under Slint; the CPU cell grid is desktop/
    // fallback only. Camera state syncs via the poll timer.
    if crate::maplibre::active() {
        return;
    }
    let Some(ui) = weak.upgrade() else { return };
    // v0.3.6: the grid is sized to the REAL map rectangle.
    // tile_px = window width / 3, rows cover the full height.
    // v0.3.17: the size MUST be logical (see
    // logical_window_size) — Window::size() is physical, and
    // using it raw made every tile 1.69x too big on Android
    // with the grid centre off-screen-centre, which is the
    // 0.3.16 pin/label bias (label ~12 blocks south of tap).
    let (win_w, win_h) = logical_window_size(&ui);
    // v0.3.7: tile_px_for_window (160px fallback when the
    // window is not yet sized), and — the actual regression
    // fix — WRITE it to map-tile-px on EVERY refresh. The
    // Slint tile Images bind width/height to that property;
    // in 0.3.6 it was written once at startup from a 0-size
    // Android window (1px), so all tiles rendered 1x1px and
    // invisible while the fetches "succeeded". The property
    // MUST always equal the tile_px used for the model x/y
    // below, or the grid geometry and the rendered size drift
    // apart again.
    let tile_px = tile_px_for_window(win_w);
    ui.set_map_tile_px(tile_px);
    let rows = rows_for_height(win_h, tile_px);
    // v0.3.25: dynamic columns (spare each side — fixes the
    // right-edge pink strip) and the supersample factor this
    // display's physical pixels need. The scale factor is the
    // missing half of the blur: logical tile_px alone says
    // nothing about how many physical pixels the cell covers.
    let cols = cols_for_width(win_w, tile_px);
    let scale = ui.window().scale_factor();
    // v0.3.32: render at the cell's physical size (rounded
    // up, capped 512) instead of a fixed 512 — see
    // render_px_for. Labels stay native-size: style sizes
    // scale by px_per_logical either way.
    let render_px = render_px_for(tile_px, scale);
    let px_per_logical = render_px as f32 / tile_px;
    let bucket = k_bucket(px_per_logical);
    let theme = state.lock().unwrap().theme;
    // v0.3.15 CENTRED grid: the centre tile's top-left corner
    // in logical px, so the centre lat/lon sits exactly at the
    // screen centre (fractional tile offset included) and the
    // tiles agree with the pin math. The visible height in
    // tiles (win_h / tile_px) is what the pin math uses — NOT
    // `rows` (spare rows hang above/below the visible area).
    // v0.3.16: read the centre under ONE lock (centre_for_grid).
    // The 0.3.15 code passed three separate `state.lock()` calls
    // as arguments to grid_centre_fraction and deadlocked the
    // main thread on itself (see centre_for_grid) — the app
    // never reached ui.run() and ANR'd on the splash.
    let (centre_lat, centre_lon, centre_zoom) = centre_for_grid(&state);
    let (frac_x, frac_y) = grid_centre_fraction(centre_lat, centre_lon, centre_zoom);
    let centre_tile_x = win_w / 2.0 - frac_x as f32 * tile_px;
    let centre_tile_y = win_h / 2.0 - frac_y as f32 * tile_px;
    let visible_height_tiles = if tile_px > 0.0 { win_h / tile_px } else { 5.625 };
    let visible_width_tiles = if tile_px > 0.0 { win_w / tile_px } else { 3.0 };
    let (lat, lon, zoom, generation, target_b) = {
        let mut s = state.lock().unwrap();
        s.tile_generation += 1;
        // Moving the map resets the auto-retry budget for the new view.
        if s.last_tile_centre != (s.centre_lat, s.centre_lon, s.zoom) {
            s.last_tile_centre = (s.centre_lat, s.centre_lon, s.zoom);
            s.tile_load.attempts = 0;
        }
        s.tile_rows = rows;
        s.tile_cols = cols;
        s.tile_px = tile_px;
        s.tile_centre_x_px = centre_tile_x;
        s.tile_centre_y_px = centre_tile_y;
        s.map_visible_width_tiles = visible_width_tiles;
        s.map_visible_height_tiles = visible_height_tiles;
        s.render_px = render_px;
        s.px_per_logical = px_per_logical;
        (s.centre_lat, s.centre_lon, s.zoom, s.tile_generation, s.zoom_animating)
    };
    let grid = tile_grid_centred_cols(lat, lon, zoom, rows, cols);
    let cells = grid.len();
    // v0.3.7: log the refresh geometry (visible in logcat /
    // desktop stderr) so a future blank map can be told apart
    // from a fetch failure at a glance: if tile_px is 1px the
    // property write above is broken again; if misses is 0 the
    // grid came from cache. v0.3.15: the centred-grid geometry
    // is logged too, so a future pin/label mismatch can be
    // told apart from a fetch failure at a glance.
    #[cfg(debug_assertions)]
    eprintln!(
        "[tile] refresh zoom={zoom} rows={rows} cols={cols} tile_px={tile_px} scale={scale} theme={} render={render_px} k={px_per_logical:.2} win={win_w}x{win_h} cells={cells} centre_frac=({frac_x:.3},{frac_y:.3}) centre_tile=({centre_tile_x:.1},{centre_tile_y:.1}) visible={visible_width_tiles:.2}x{visible_height_tiles:.2}", theme.name()
    );
    // Build the target layer's model: cached tiles go up
    // immediately; misses keep the previous image at that cell
    // (or blank when the grid size changed), so a pan never
    // flashes the whole map pink.
    let blank = blank_image(theme);
    let old_model = if target_b { ui.get_map_tiles_b() } else { ui.get_map_tiles_a() };
    let old_len = old_model.row_count();
    let mut images: Vec<slint::Image> = Vec::with_capacity(cells);
    let mut misses: Vec<(usize, u32, u32)> = Vec::new();
    // One lock for the whole grid (v0.3.32: this loop used to
    // lock per cell, twice on a miss, and clone every cached
    // cell's pixels). Cached cells become cached Images —
    // no pixel copy, no texture re-upload on a pan commit.
    let cell_tiles: Vec<Option<GradedTile>> = {
        let s = state.lock().unwrap();
        grid.iter()
            .map(|(x, y)| cached_tile(&s, zoom, *x, *y, theme, bucket))
            .collect()
    };
    let mut model_keys: Vec<ModelCellKey> = Vec::with_capacity(cells);
    for (i, (x, y)) in grid.iter().enumerate() {
        match &cell_tiles[i] {
            Some(tile) => {
                model_keys.push((
                    zoom, *x, *y, theme.as_u8(), bucket, false,
                    tile_px.to_bits(), centre_tile_x.to_bits(), centre_tile_y.to_bits(),
                ));
                images.push(cell_image(
                    (zoom, *x, *y, theme.as_u8(), bucket, false),
                    tile,
                ))
            }
            None => {
                model_keys.push((
                    zoom, *x, *y, theme.as_u8(), bucket, true,
                    tile_px.to_bits(), centre_tile_x.to_bits(), centre_tile_y.to_bits(),
                ));
                misses.push((i, *x, *y));
                // Placeholder: scaled-up parent quadrant, image-
                // cached so the upscale runs once per child.
                let ph_key = (zoom, *x, *y, theme.as_u8(), bucket, true);
                let placeholder = cell_image_cached(ph_key).or_else(|| {
                    if zoom == 0 {
                        return None;
                    }
                    let parent = {
                        let s = state.lock().unwrap();
                        cached_tile(&s, zoom - 1, x / 2, y / 2, theme, bucket)
                    }?;
                    Some(cell_image(ph_key, &upscale_parent_tile(&parent, *x, *y)))
                });
                let prev = if old_len == cells {
                    old_model.row_data(i).map(|t| t.image)
                } else {
                    None
                };
                images.push(placeholder.or(prev).unwrap_or_else(|| blank.clone()));
            }
        }
    }
    // v0.3.33 incremental model apply: replacing the whole
    // VecModel on every pan commit recreated all ~40 Image
    // items (layout + texture rebind) mid-gesture — a core
    // jitter source. When the grid shape is unchanged, keep
    // the existing model and set_row_data only changed rows.
    {
        let old_keys = {
            let st = state.lock().unwrap();
            if target_b { st.model_keys_b.clone() } else { st.model_keys_a.clone() }
        };
        if old_len == cells && old_keys.len() == cells {
            let model = if target_b { ui.get_map_tiles_b() } else { ui.get_map_tiles_a() };
            let centre_row = (rows.max(3) / 2) as f32;
            let centre_col = (cols.max(4) / 2) as f32;
            for (i, image) in images.into_iter().enumerate() {
                if old_keys[i] != model_keys[i] {
                    model.set_row_data(i, MapTile {
                        image,
                        x: centre_tile_x + ((i % cols) as f32 - centre_col) * tile_px,
                        y: centre_tile_y + ((i / cols) as f32 - centre_row) * tile_px,
                    });
                }
            }
        } else {
            let model = build_tile_model(images, tile_px, rows, cols, centre_tile_x, centre_tile_y);
            if target_b {
                ui.set_map_tiles_b(model);
            } else {
                ui.set_map_tiles_a(model);
            }
        }
        let mut st = state.lock().unwrap();
        if target_b {
            st.model_keys_b = model_keys;
        } else {
            st.model_keys_a = model_keys;
        }
    }
    // v0.3.2: the load state is started from the pending set —
    // it drives retries and the failure card only. v0.3.23:
    // there is NO loading UI any more — "Loading map..." was
    // removed entirely, so no flag is set here at all. Tiles
    // simply appear as they arrive; misses show a scaled-up
    // parent tile (above) until the real one lands.
    {
        let mut s = state.lock().unwrap();
        let miss_idx: Vec<usize> = misses.iter().map(|(i, _, _)| *i).collect();
        s.tile_load.start(&miss_idx);
    }
    // v0.3.8: no zoom label any more — the top bar (and its
    // "Zoom N" label) is gone; zoom is pinch / double-tap only.
    // v0.3.3: a new refresh clears the failure state — the
    // failed tiles are being fetched again, so "tap to
    // retry" must not sit over a live load.
    ui.set_map_load_failed(false);
    // v0.3.23: persist the last view (throttled to one write
    // per 2s) so reopening the app restores this exact centre
    // and zoom from the disk cache — Google/Apple Maps style.
    {
        let mut s = state.lock().unwrap();
        // v0.3.25: 500ms, not 2s — pan then immediately close
        // must still restore where the person actually left off.
        if s.last_view_saved_at.elapsed() >= std::time::Duration::from_millis(500) {
            s.last_view_saved_at = std::time::Instant::now();
            let (la, lo, z) = (s.centre_lat, s.centre_lon, s.zoom);
            std::thread::spawn(move || save_last_view(la, lo, z));
        }
    }
    if misses.is_empty() {
        // Nothing to fetch: a layer-B refresh completes at
        // once (crossfade the zoom in), a layer-A refresh is
        // done (prefetch the neighbouring zooms).
        if target_b {
            finish_zoom_swap(weak.clone(), state.clone(), generation);
        } else {
            prefetch_tiles(weak.clone(), state.clone());
        }
        return;
    }
    // Centre tile first, then its neighbours — the middle of the
    // map must never wait behind an edge tile. v0.3.15: 4
    // columns, centre tile at col 2.
    misses.sort_by_key(|(i, _, _)| {
        let (r, c) = (i / cols, i % cols);
        ((r as i32 - rows as i32 / 2).abs() + (c as i32 - cols as i32 / 2).abs(), *i)
    });
    // v0.3.2: a worker pool pulls misses from a shared queue.
    // Three concurrent fetches on one shared client is what OSM
    // tolerated; nine parallel threads with nine fresh clients
    // is what got the right column throttled in 0.3.0/0.3.1.
    // v0.3.23: 6 workers on one shared client (8 idle
    // connections) — the pool is bigger, but there is still
    // exactly ONE client and one connection pool, so the burst
    // is 6 requests on warm connections, not 6 handshakes.
    // Combined with the disk cache (most revisits fetch
    // nothing) and the parallel prefetch, a pan or zoom fills
    // in noticeably faster than the 3-worker version.
    let queue = Arc::new(Mutex::new(std::collections::VecDeque::from(misses)));
    let workers = 4.min(queue.lock().unwrap().len());
    for _ in 0..workers {
        let w2 = weak.clone();
        let s2 = state.clone();
        let q2 = queue.clone();
        std::thread::spawn(move || loop {
            let next = {
                let mut q = q2.lock().unwrap();
                q.pop_front()
            };
            let Some((i, x, y)) = next else { break };
            // Stale generation: the view moved on — do not burn
            // CPU rendering cells nobody will see (v0.3.32:
            // during a pan/zoom every commit spawned renders
            // for the previous view too, saturating the CPU
            // exactly while the finger was moving).
            if s2.lock().unwrap().tile_generation != generation {
                break;
            }
            // Disk cache first (smart cache): a revisit or
            // relaunch composites from disk with no network.
            let fetched = cached_display_tile(theme, zoom, x, y, render_px, px_per_logical)
                .or_else(|| fetch_display_tile(theme, zoom, x, y, render_px, px_per_logical));
            let ok = fetched.is_some();
            // Clone per tile: the worker loop runs many times,
            // and the event-loop closure moves its captures.
            let w3 = w2.clone();
            let s3 = s2.clone();
            let _ = slint::invoke_from_event_loop(move || {
                let Some(ui) = w3.upgrade() else { return };
                // Stale generation? Drop it BEFORE touching the
                // load state — a stale completion must never
                // clear the new generation's pending set.
                {
                    let st = s3.lock().unwrap();
                    if st.tile_generation != generation {
                        return;
                    }
                }
                let tile = match fetched {
                    Some(t) => {
                        let mut st = s3.lock().unwrap();
                        store_tile(&mut st, zoom, x, y, theme, bucket, t.clone());
                        t
                    }
                    // A tile that still fails after retries is
                    // shown blank — but NOT cached, so the next
                    // refresh tries the network again.
                    None => blank_tile(theme),
                };
                // v0.3.15: the swapped-in tile keeps the
                // centred-grid geometry from state (same
                // centre-tile origin as build_tile_model), or
                // it would jump a tile sideways from its
                // neighbours.
                let (rows_g, cols_g, cx_g, cy_g) = {
                    let st = s3.lock().unwrap();
                    (st.tile_rows, st.tile_cols, st.tile_centre_x_px, st.tile_centre_y_px)
                };
                let img = cell_image((zoom, x, y, theme.as_u8(), bucket, false), &tile);
                // v0.3.33: queue, don't apply inline (see
                // queue_cell_update: frame-budgeted A,
                // held-until-complete B).
                let centre_row = (rows_g.max(3) / 2) as f32;
                let centre_col = (cols_g.max(4) / 2) as f32;
                queue_cell_update(
                    w3.clone(),
                    s3.clone(),
                    PendingCell {
                        layer_b: target_b,
                        generation,
                        index: i,
                        tile: MapTile {
                            image: img,
                            x: cx_g + ((i % cols_g) as f32 - centre_col) * tile_px,
                            y: cy_g + ((i / cols_g) as f32 - centre_row) * tile_px,
                        },
                        key: (
                            zoom, x, y, theme.as_u8(), bucket, false,
                            tile_px.to_bits(), cx_g.to_bits(), cy_g.to_bits(),
                        ),
                    },
                );
                // Record the completion and decide, under one
                // lock, whether this refresh is done and whether
                // a retry is owed. Only the worker that empties
                // `pending` can schedule the delayed retry, so
                // exactly one is ever scheduled per refresh.
                let schedule_retry = {
                    let mut st = s3.lock().unwrap();
                    st.tile_load.complete(i, ok);
                    if st.tile_load.should_retry() {
                        st.tile_load.attempts += 1;
                        st.tile_load.retry_scheduled = true;
                        true
                    } else {
                        false
                    }
                };
                if schedule_retry {
                    ui.set_map_load_failed(false);
                    let w4 = w3.clone();
                    let s4 = s3.clone();
                    std::thread::spawn(move || {
                        std::thread::sleep(std::time::Duration::from_millis(2000));
                        let _ = slint::invoke_from_event_loop(move || {
                            refresh_tiles(w4, s4);
                        });
                    });
                } else {
                    // v0.3.3: when the budget is spent with
                    // tiles still missing, show the FAILURE
                    // state (tap to retry) — v0.3.23 removed
                    // the loading overlay entirely, so there is
                    // no loading flag to clear any more; the
                    // load state now only drives the failure
                    // card and the retry. The failed tiles are
                    // NOT cached, so that retry (or any
                    // pan/zoom/open) fetches them again.
                    let (loading, failed) = {
                        let st = s3.lock().unwrap();
                        (st.tile_load.is_loading(), st.tile_load.is_failed())
                    };
                    ui.set_map_load_failed(failed);
                    if failed {
                        eprintln!(
                            "[tile] load FAILED after {} attempts; failed grid indices {:?} — tap to retry",
                            TILE_RETRY_BUDGET,
                            {
                                let st = s3.lock().unwrap();
                                st.tile_load.failed_indices()
                            }
                        );
                        // v0.3.6: a failed layer-B refresh must
                        // not strand the zoom animation — scale
                        // back to 1.0 and let the failure state
                        // (tap to retry) own the map.
                        if target_b {
                            reset_zoom_animation(&ui, &s3);
                        }
                    } else if !loading {
                        // Refresh fully done (pending empty, no
                        // retry owed): layer B crossfades the
                        // zoom in; layer A prefetches the
                        // neighbouring zooms for the next tap.
                        if target_b {
                            finish_zoom_swap(w3.clone(), s3.clone(), generation);
                        } else {
                            prefetch_tiles(w3.clone(), s3.clone());
                        }
                    }
                }
            });
        });
    }
}

/// The scale factor for an animated zoom (v0.3.6): 2x per zoom
/// step, measured from the zoom the animation STARTED at. Pure
/// helper, unit-tested — a second step mid-animation must
/// compound from the start (15 -> 17 = 4.0), never from the
/// already-scaled layer.
pub fn zoom_transition_scale(start_zoom: u8, new_zoom: u8) -> f32 {
    2f32.powi(new_zoom as i32 - start_zoom as i32)
}

/// Start an animated zoom to `new_zoom` (v0.3.6). The 0.3.5
/// zoom was a discrete jump — label flips, tiles swap in one
/// step, and every step landed on a partly-blurry map, which is
/// what read as "a navigator from early 2000x". Now the current
/// tiles SCALE (2x per zoom step, measured from the zoom the
/// animation started at) while the new zoom's tiles load into
/// layer B and crossfade in — the view never jumps. A second
/// zoom step mid-animation compounds from the animation start,
/// never from the already-scaled layer. Pinch steps route
/// through here too, so a pinch animates exactly like a
/// double-tap zoom (v0.3.8: the + / - buttons are gone).
/// Live continuous pinch scaling is NOT implemented — pinch
/// still maps to whole zoom steps (map::pinch_target_zoom), and
/// Ramus has no pinch command, so pinch still needs a real-phone
/// test (see README v0.3.6).
/// v0.3.23: stop any inertial fling and clear the pan offset.
/// A new press, drag, pinch, zoom, or recentre cancels the
/// fling — the finger (or the programmatic move) always wins
/// over the glide, and the map must never keep sliding after
/// the user grabbed it again.
fn cancel_fling(ui: &AppWindow, state: &Arc<Mutex<SharedState>>) {
    let mut st = state.lock().unwrap();
    if st.fling.is_some() {
        st.fling = None;
        ui.set_map_pan_offset_x(0.0);
        ui.set_map_pan_offset_y(0.0);
    }
}

/// v0.3.23: commit the accumulated pixel offset into the centre.
/// The Slint layer shows the offset; this moves the real centre
/// by the same fraction of the map, re-pins, refreshes tiles, and
/// zeroes the offset — so the map never visibly jumps when the
/// commit happens. Called when the offset passes half a tile
/// (~80px) or when a drag/fling ends.
fn commit_pan_offset(weak: Weak<AppWindow>, state: Arc<Mutex<SharedState>>) {
    let Some(ui) = weak.upgrade() else { return };
    let (ox, oy) = {
        let st = state.lock().unwrap();
        match st.fling {
            Some(f) => (f.ox, f.oy),
            None => (0.0, 0.0),
        }
    };
    if ox == 0.0 && oy == 0.0 {
        return;
    }
    let (win_w, win_h) = logical_window_size(&ui);
    {
        let mut st = state.lock().unwrap();
        if let Some(f) = st.fling.as_mut() {
            f.ox = 0.0;
            f.oy = 0.0;
        }
        // Same centred pan as on_pan_map_by: the fractions are
        // of the visible rectangle (map_visible_height_tiles
        // tall), so the commit lands exactly where the layer
        // already shows.
        let visible_w = st.map_visible_width_tiles as f64;
        let visible = st.map_visible_height_tiles as f64;
        let (lat, lon) = pan_centre_by_fraction_centred_sized(
            st.centre_lat,
            st.centre_lon,
            st.zoom,
            visible_w,
            visible,
            ox as f64 / win_w as f64,
            oy as f64 / win_h as f64,
        );
        st.centre_lat = lat;
        st.centre_lon = lon;
    }
    ui.set_map_pan_offset_x(0.0);
    ui.set_map_pan_offset_y(0.0);
    set_pin_ui(&ui, &state.lock().unwrap());
    refresh_tiles(weak, state);
}

/// v0.3.23: start a fling from the recent pan-moved samples.
/// Velocity is the displacement over the last ~120ms of samples;
/// below 200 px/s it is not a fling (the map just stops). Above
/// 4000 px/s it is clamped (a violent flick must not fling the
/// map across the continent). The step chain decays the velocity
/// ~6% per 16ms frame and commits the centre at the half-tile
/// threshold, exactly like a drag commit.
/// v0.3.24: the velocity comes from the pure fling_velocity
/// helper, which divides by a fixed 0.15s window when the sample
/// timestamps are bunched (see its note) — the Ramus 0.3.23
/// no-glide was a fast 200ms CLI swipe whose moved events
/// arrived coalesced, so the span was near zero and the old
/// inline code returned early with no fling at all.
fn start_fling(weak: Weak<AppWindow>, state: Arc<Mutex<SharedState>>) {
    let Some(ui) = weak.upgrade() else { return };
    let (vx, vy) = {
        let mut st = state.lock().unwrap();
        let now = std::time::Instant::now();
        st.pan_samples.retain(|(t, _, _)| now.duration_since(*t).as_millis() < 150);
        let samples: Vec<(std::time::Instant, f32, f32)> = st.pan_samples.iter().copied().collect();
        st.pan_samples.clear();
        let Some(v) = fling_velocity(&samples) else { return };
        v
    };
    let speed = (vx * vx + vy * vy).sqrt();
    if speed < 160.0 {
        return;
    }
    let clamp = 6000.0 / speed.max(1.0);
    let (vx, vy) = if speed > 6000.0 { (vx * clamp, vy * clamp) } else { (vx, vy) };
    {
        let mut st = state.lock().unwrap();
        let now = std::time::Instant::now();
        st.fling = Some(FlingAnim { vx, vy, last: now, ox: 0.0, oy: 0.0, started: now });
    }
    eprintln!("[pan] fling start vx={vx:.0} vy={vy:.0} speed={speed:.0} px/s");
    ui.set_map_pan_offset_x(0.0);
    ui.set_map_pan_offset_y(0.0);
    step_fling(weak, state);
}

/// v0.3.23: one fling step. Decays the velocity ~6% per 16ms
/// frame (frame-rate independent: 0.94^(dt/16ms)), advances the
/// offset, and commits the centre at the half-tile threshold
/// (~80px). Stops when the speed drops under 30 px/s or after
/// 1.5s, committing any remainder — the map glides and settles,
/// never jumps. The chain reads the live fling from state, so a
/// cancel (or a newer fling) stops it on the next step.
fn step_fling(weak: Weak<AppWindow>, state: Arc<Mutex<SharedState>>) {
    let Some(ui) = weak.upgrade() else { return };
    // `started` is the chain identity: the timer below only
    // continues while the live fling still carries this instant.
    // A cancel (or a newer fling) replaces it, and the old chain
    // stops on its next step instead of fighting the new one.
    let (done, started) = {
        let mut st = state.lock().unwrap();
        let Some(f) = st.fling.as_mut() else { return };
        let now = std::time::Instant::now();
        let dt_ms = now.duration_since(f.last).as_millis() as f32;
        let dt = (dt_ms / 1000.0).max(0.001);
        let started = f.started;
        f.last = now;
        // Frame-rate independent decay: 0.94 per 16ms frame.
        // v0.3.27 freer glide: 0.965/16ms decay (was 0.94) —
        // the map travels further and settles later, photo-
        // viewer style, instead of stopping short.
        let decay = 0.965f32.powf(dt_ms / 16.0);
        f.vx *= decay;
        f.vy *= decay;
        f.ox += f.vx * dt;
        f.oy += f.vy * dt;
        let speed = (f.vx * f.vx + f.vy * f.vy).sqrt();
        // Done when the glide has decayed below 30 px/s. The
        // decay guarantees this within ~1.5s even for a clamped
        // 4000 px/s start (0.94^n < 30/4000 at n ~= 78 frames).
        (speed < 20.0, started)
    };
    // Commit at the half-tile threshold so a long fling re-tiles
    // smoothly instead of jumping at the end.
    {
        let (ox, oy) = {
            let st = state.lock().unwrap();
            match st.fling {
                Some(f) => (f.ox, f.oy),
                None => (0.0, 0.0),
            }
        };
        // v0.3.27: commit at 3/4 tile, not half — fewer centre
        // commits (each rebuilds the tile model) during a fast
        // glide, so movement stays free. Spare grid columns/rows
        // cover the larger offset.
        let half_tile = state.lock().unwrap().tile_px * 0.95;
        if ox.abs() > half_tile || oy.abs() > half_tile {
            commit_pan_offset(weak.clone(), state.clone());
        } else {
            ui.set_map_pan_offset_x(ox);
            ui.set_map_pan_offset_y(oy);
        }
    }
    if done {
        // Settle: commit the remainder and clear the fling.
        commit_pan_offset(weak.clone(), state.clone());
        let mut st = state.lock().unwrap();
        st.fling = None;
        ui.set_map_pan_offset_x(0.0);
        ui.set_map_pan_offset_y(0.0);
        return;
    }
    let w2 = weak.clone();
    let s2 = state.clone();
    slint::Timer::single_shot(std::time::Duration::from_millis(16), move || {
        let current = s2.lock().unwrap().fling.map(|f| f.started);
        if current == Some(started) {
            step_fling(w2, s2);
        }
    });
}

/// Pure fling-velocity helper (unit-tested): from a list of
/// (time, dx, dy) samples, the velocity in px/s. When the samples
/// span a trustworthy window (>= 2 samples over >= 50ms) the
/// velocity is displacement / span. When they do not — the moved
/// events arrived bunched or coalesced into one, which is what
/// Android MotionEvent batching and the Ramus CLI swipe do — the
/// velocity is displacement / a fixed 0.15s window instead: the
/// samples were all retained from the last 150ms, so that is the
/// window they came from. A genuinely fast flick still qualifies
/// (382px in a burst is ~2546 px/s); a genuinely slow drag does
/// not (its last-150ms displacement stays small). Returns None
/// only when there are no samples at all.
pub fn fling_velocity(samples: &[(std::time::Instant, f32, f32)]) -> Option<(f32, f32)> {
    if samples.is_empty() {
        return None;
    }
    let dx: f32 = samples.iter().map(|(_, x, _)| x).sum();
    let dy: f32 = samples.iter().map(|(_, _, y)| y).sum();
    let dt = if samples.len() >= 2 {
        let (t0, _, _) = samples[0];
        let (t1, _, _) = samples[samples.len() - 1];
        let span = t1.duration_since(t0).as_secs_f32();
        if span >= 0.05 { span } else { 0.15 }
    } else {
        0.15
    };
    Some((dx / dt, dy / dt))
}

/// Undo a tentative pin drop exactly (v0.3.32): pin, label
/// generation, pending commit. Returns the label to restore,
/// or None when no tentative pin was showing. Zoom gestures
/// (double-tap, zoom-drag, pinch) call this so they can
/// never leave a pin behind — Yaro: "it's a gesture not a
/// single tap".
/// True when multi-touch currently forbids any pin action
/// (v0.3.33, see SharedState::multi_touch_active).
fn multitouch_suppresses_pin(st: &SharedState) -> bool {
    pin_suppressed_by_multitouch(
        st.multi_touch_active,
        st.last_multi_touch_at.map(|t| t.elapsed().as_millis()),
    )
}

/// Poison every pin path because a second finger exists
/// (v0.3.33): classifier invalid, tentative pin restored,
/// pending commit cancelled, zoom-drag disarmed. Returns
/// the label to restore in the UI, if a tentative pin was
/// showing. Called from the OS multi-touch hook BEFORE
/// Slint dispatch, and from pinch-started as belt-and-braces.
fn poison_pin_for_multitouch(st: &mut SharedState) -> Option<String> {
    st.multi_touch_active = true;
    st.last_multi_touch_at = Some(std::time::Instant::now());
    st.gesture.pinch_started();
    st.press_at = None;
    st.zoom_drag = None;
    st.suppress_pin_until =
        Some(std::time::Instant::now() + std::time::Duration::from_millis(900));
    restore_tentative_pin(st)
}

fn restore_tentative_pin(st: &mut SharedState) -> Option<String> {
    if !st.pending_pin_active {
        return None;
    }
    st.pending_pin_active = false;
    st.pending_pin_gen += 1;
    st.last_pin_drop = None;
    if let Some(prev) = st.pin_before_drop.take() {
        st.pin = prev;
    }
    st.pin_label_gen += 1;
    Some(st.pin_label_before_drop.clone())
}

/// Commit a tentative pin after the double-tap window
/// (v0.3.32): toast + reverse-geocode label only happen
/// here, so a gesture that cancels the commit leaves no
/// "Pin dropped." toast and no stray label either. The pin
/// itself was visible from the tap, so single-tap feedback
/// is still instant; only the announcement waits 520ms.
fn commit_pending_pin(
    weak: Weak<AppWindow>,
    state: Arc<Mutex<SharedState>>,
    gen: u64,
    lat: f64,
    lon: f64,
) {
    let Some(ui) = weak.upgrade() else { return };
    {
        let mut st = state.lock().unwrap();
        if st.pending_pin_gen != gen || !st.pending_pin_active {
            return;
        }
        // v0.3.33: a second finger arrived inside the commit
        // window (pinch starting as a tap): restore exactly,
        // no toast, no label.
        if multitouch_suppresses_pin(&st) {
            let label = restore_tentative_pin(&mut st);
            drop(st);
            if let Some(label) = label {
                ui.set_location_label(label.into());
            }
            if ui.get_toast() == "Pin dropped." {
                ui.set_toast("".into());
            }
            set_pin_ui(&ui, &state.lock().unwrap());
            return;
        }
        st.pending_pin_active = false;
        st.last_pin_drop = None;
        st.pin_before_drop = None;
    }
    ui.set_share_just_succeeded(false);
    ui.set_toast("Pin dropped.".into());
    let label_gen = {
        let mut st = state.lock().unwrap();
        st.pin_label_gen += 1;
        st.pin_label_gen
    };
    std::thread::spawn(move || {
        let label = reverse_geocode_cached(lat, lon)
            .unwrap_or_else(|| format!("{lat:.4}, {lon:.4}"));
        let _ = slint::invoke_from_event_loop(move || {
            if state.lock().unwrap().pin_label_gen != label_gen {
                return;
            }
            if let Some(ui) = weak.upgrade() {
                ui.set_location_label(label.into());
            }
        });
    });
}

fn animate_zoom_to(weak: Weak<AppWindow>, state: Arc<Mutex<SharedState>>, new_zoom: u8) {
    if crate::maplibre::active() {
        let (lat, lon) = {
            let mut st = state.lock().unwrap();
            st.zoom = new_zoom;
            (st.centre_lat, st.centre_lon)
        };
        crate::maplibre::fly_to(lat, lon, new_zoom as f64);
        return;
    }
    animate_zoom_to_from(weak, state, new_zoom, None);
}

/// Animated zoom (v0.3.6, reworked v0.3.27 for speed): Yaro —
/// "the map still doesn't zoom in and zoom out really fast or
/// move really fast and freely". The old path animated
/// zoom-scale-a over 250ms ease-in-out in Slint, crossfaded B
/// over another 250ms, then slept 350+350ms in the swap — a
/// pinch step took the better part of a second to settle, and
/// pinch only moved in whole steps. Now: the scale is driven
/// from Rust over 160ms ease-out (fast start, gentle land),
/// pinch scales the layer LIVE under the fingers and commits
/// the nearest step on release from wherever the fingers left
/// it (`from_scale`), and the crossfade/swap are 140/170ms.
/// Layer A tiles belong to `zoom_anim_start`; the scale ends
/// at 2^(new-base) so A matches B geographically at the swap.
fn animate_zoom_to_from(
    weak: Weak<AppWindow>,
    state: Arc<Mutex<SharedState>>,
    new_zoom: u8,
    from_scale: Option<f32>,
) {
    let Some(ui) = weak.upgrade() else { return };
    cancel_fling(&ui, &state);
    let from = from_scale.unwrap_or_else(|| ui.get_zoom_scale_a() * ui.get_pinch_scale());
    let (scale_to, gen, needs_refresh) = {
        let mut st = state.lock().unwrap();
        if new_zoom == st.zoom && !st.zoom_animating {
            // Pinch released back onto the same zoom: just glide
            // the live scale back to 1, no tile work at all.
            st.zoom_scale_gen += 1;
            (1.0, st.zoom_scale_gen, false)
        } else {
            let base = if st.zoom_animating { st.zoom_anim_start } else { st.zoom };
            if !st.zoom_animating {
                st.zoom_anim_start = base;
                st.zoom_animating = true;
            }
            st.zoom = new_zoom;
            st.zoom_scale_gen += 1;
            (zoom_transition_scale(base, new_zoom), st.zoom_scale_gen, true)
        }
    };
    ui.set_pinch_scale(1.0);
    ui.set_zoom_scale_a(from);
    if needs_refresh {
        ui.set_tiles_b_opacity(0.0);
        set_pin_ui(&ui, &state.lock().unwrap());
        refresh_tiles(weak.clone(), state.clone());
    }
    step_zoom_scale(weak, state, gen, from, scale_to, std::time::Instant::now());
}

/// One step of the 160ms ease-out zoom scale. Generation-checked
/// like the fling/centre chains: a newer zoom replaces it.
fn step_zoom_scale(
    weak: Weak<AppWindow>,
    state: Arc<Mutex<SharedState>>,
    gen: u64,
    from: f32,
    to: f32,
    started: std::time::Instant,
) {
    let Some(ui) = weak.upgrade() else { return };
    if state.lock().unwrap().zoom_scale_gen != gen {
        return;
    }
    let t = (started.elapsed().as_millis() as f32 / 160.0).min(1.0);
    let e = 1.0 - (1.0 - t).powi(3);
    ui.set_zoom_scale_a(from + (to - from) * e);
    if t < 1.0 {
        slint::Timer::single_shot(std::time::Duration::from_millis(16), move || {
            step_zoom_scale(weak, state, gen, from, to, started);
        });
    }
}

/// Start an animated recentre to (to_lat, to_lon) (v0.3.22).
/// The centre glides there over CENTRE_ANIM_MS (300ms) on a
/// smoothstep curve instead of jumping — Yaro's real-phone
/// complaint was that the map "teleports between places
/// instead of nicely smoothly moving in between". Callers
/// capture the old centre, apply the new centre to state, then
/// put the old centre back and call this: the animation walks
/// the state from old to new, so the pin (already at the new
/// lat/lon) slides into view with the map instead of appearing
/// at the centre of a jumped frame. A no-op when the target
/// equals the current centre (a pin-less rejoin, which resets
/// to the default centre the map may already sit on). A new
/// call replaces an in-flight animation — the step function
/// reads the CURRENT animation from state, so the old chain
/// stops on its next step when it finds it has been replaced.
/// A drag cancels it outright (see on_pan_map_by): the finger
/// always wins over a programmatic move.
fn start_centre_anim(weak: Weak<AppWindow>, state: Arc<Mutex<SharedState>>, to_lat: f64, to_lon: f64) {
    if crate::maplibre::active() {
        let zoom = {
            let mut st = state.lock().unwrap();
            st.centre_lat = to_lat;
            st.centre_lon = to_lon;
            st.zoom
        };
        crate::maplibre::fly_to(to_lat, to_lon, zoom as f64);
        if let Some(ui) = weak.upgrade() {
            set_pin_ui(&ui, &state.lock().unwrap());
        }
        return;
    }
    if let Some(ui) = weak.upgrade() {
        cancel_fling(&ui, &state);
    }
    {
        let mut st = state.lock().unwrap();
        if (st.centre_lat - to_lat).abs() < 1e-12 && (st.centre_lon - to_lon).abs() < 1e-12 {
            st.centre_anim = None;
            return;
        }
        let from = (st.centre_lat, st.centre_lon);
        st.centre_anim = Some(CentreAnim {
            from_lat: from.0,
            from_lon: from.1,
            to_lat,
            to_lon,
            started: std::time::Instant::now(),
            duration_ms: CENTRE_ANIM_MS,
        });
    }
    step_centre_anim(weak, state);
}

/// One step of an animated recentre (v0.3.22). Reads the live
/// animation from state, eases the centre along its line, and
/// — unless this is the last step — schedules the next one
/// 16ms out on the event loop. The chain stops by itself when
/// the animation is gone (finished, cancelled by a drag, or
/// replaced by a newer one: the `started` instant no longer
/// matches). Each step re-pins and refreshes tiles, so the
/// tiles glide with the centre — the same refresh a drag does
/// per moved event, so the cost is the cost of panning.
fn step_centre_anim(weak: Weak<AppWindow>, state: Arc<Mutex<SharedState>>) {
    let Some(ui) = weak.upgrade() else { return };
    let (done, started) = {
        let mut st = state.lock().unwrap();
        let Some(anim) = st.centre_anim else { return };
        let elapsed = anim.started.elapsed().as_millis() as f64;
        let t = (elapsed / anim.duration_ms as f64).min(1.0);
        let e = smoothstep(t);
        let (lat, lon) = lerp_centre((anim.from_lat, anim.from_lon), (anim.to_lat, anim.to_lon), e);
        st.centre_lat = lat;
        st.centre_lon = lon;
        let done = t >= 1.0;
        if done {
            st.centre_anim = None;
        }
        (done, anim.started)
    };
    set_pin_ui(&ui, &state.lock().unwrap());
    refresh_tiles(weak.clone(), state.clone());
    if !done {
        let w2 = weak.clone();
        let s2 = state.clone();
        slint::Timer::single_shot(std::time::Duration::from_millis(16), move || {
            // A newer animation (or a drag cancel) replaced
            // this one: its `started` no longer matches, so
            // this chain stops instead of fighting it.
            let current = s2.lock().unwrap().centre_anim.map(|a| a.started);
            if current == Some(started) {
                step_centre_anim(w2, s2);
            }
        });
    }
}

/// Undo an in-flight zoom animation without swapping layers
/// (v0.3.6): the new zoom's tiles failed to load, so the old
/// layer scales back to 1.0 and the failure state owns the map.
fn reset_zoom_animation(ui: &AppWindow, state: &Arc<Mutex<SharedState>>) {
    let mut st = state.lock().unwrap();
    if st.zoom_animating {
        st.zoom_animating = false;
        st.zoom_anim_start = st.zoom;
        st.zoom_scale_gen += 1;
        ui.set_zoom_scale_a(1.0);
        ui.set_pinch_scale(1.0);
        ui.set_tiles_b_opacity(0.0);
    }
}

/// Crossfade a finished layer-B refresh into view (v0.3.6):
/// B's opacity animates 0 -> 1 over the scaled A layer (the
/// Slint `tiles-b-opacity` property animates ~250ms), then A
/// takes B's tiles under the opaque B layer and the scale
/// resets to 1.0 — B and A hold identical tiles at that point,
/// so neither step is visible — then B fades out. Generation
/// is re-checked at every step: a newer refresh (a pan during
/// the zoom) cancels the swap, so a stale layer can never
/// overwrite the current view.
fn finish_zoom_swap(weak: Weak<AppWindow>, state: Arc<Mutex<SharedState>>, generation: u64) {
    let Some(ui) = weak.upgrade() else { return };
    {
        let st = state.lock().unwrap();
        if st.tile_generation != generation || !st.zoom_animating {
            return;
        }
    }
    // v0.3.33 photo-smooth refine: layer B cells were held
    // in the pending queue while A scaled under the fingers;
    // apply them ALL in one batch now, then swap A/B and
    // reset scale in the same frame. No crossfade ghosting,
    // no per-cell pop, no 170ms sleep — B is geographically
    // aligned with scaled A, only crisper.
    flush_cell_updates(weak.clone(), state.clone(), true);
    {
        let mut st = state.lock().unwrap();
        if st.tile_generation != generation || !st.zoom_animating {
            return;
        }
        st.zoom_animating = false;
        st.zoom_anim_start = st.zoom;
        st.model_keys_a = st.model_keys_b.clone();
    }
    let b_tiles: Vec<MapTile> = ui.get_map_tiles_b().iter().collect();
    ui.set_map_tiles_a(ModelRc::new(VecModel::from(b_tiles)));
    ui.set_zoom_scale_a(1.0);
    ui.set_tiles_b_opacity(0.0);
    prefetch_tiles(weak, state);
}

/// Prefetch the tiles the next move is likely to need (v0.3.6,
/// extended in v0.3.23): after a view loads, fetch on background
/// threads — the same-zoom RING around the current grid (one tile
/// out on every side, so a pan already has its tiles) plus the
/// same grid at zoom-1 and zoom+1 (so the next pinch/double-tap
/// swaps to cached tiles instead of fetching). One attempt per
/// tile, never retried, never touches the UI — prefetch must
/// never steal the retry budget (and there is no loading overlay
/// to set any more). v0.3.23: 3 workers pull from a shared
/// queue in parallel instead of one sequential thread, and the
/// ring is new — the old version only prefetched zoom+-1, so a
/// pan to fresh ground always fetched cold. Skipped when the
/// in-memory cache is already nearly full.
fn prefetch_tiles(weak: Weak<AppWindow>, state: Arc<Mutex<SharedState>>) {
    // v0.3.32 idle-only prefetch. The old version ran after
    // EVERY refresh (centre animation: every 16ms), queued the
    // ring PLUS both neighbouring zooms' full grids (~110 cell
    // renders at ~47ms each = ~5s of CPU per view), and never
    // cancelled when the view moved — background rendering
    // saturated the phone exactly while Yaro was panning and
    // zooming. That is the sluggish/jittery root cause.
    // Now: wait for 900ms of quiet, skip if a gesture is
    // active or the view changed or this view already
    // prefetched, render only the same-zoom ring (pan headroom)
    // plus the zoom+1 centre 3x3 (double-tap headroom), two
    // workers, aborting the moment the generation moves.
    let (generation, view_key) = {
        let s = state.lock().unwrap();
        (
            s.tile_generation,
            (
                (s.centre_lat * 1000.0) as i64,
                (s.centre_lon * 1000.0) as i64,
                s.zoom,
                s.theme.as_u8(),
            ),
        )
    };
    {
        let mut s = state.lock().unwrap();
        if s.last_prefetch_view == Some(view_key) || s.tile_cache.len() > 56 {
            return;
        }
        s.last_prefetch_view = Some(view_key);
    }
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(900));
        let (lat, lon, zoom, rows, cols, theme, render_px, px_per_logical) = {
            let s = state.lock().unwrap();
            if s.tile_generation != generation || s.map_gesture_active {
                return;
            }
            (
                s.centre_lat, s.centre_lon, s.zoom, s.tile_rows, s.tile_cols, s.theme,
                s.render_px, s.px_per_logical,
            )
        };
        let bucket = k_bucket(px_per_logical);
        let mut targets: Vec<(u8, u32, u32)> = Vec::new();
        let mut add = |targets: &mut Vec<(u8, u32, u32)>, z: u8, x: u32, y: u32| {
            if cached_tile(&state.lock().unwrap(), z, x, y, theme, bucket).is_none()
                && !targets.contains(&(z, x, y))
            {
                targets.push((z, x, y));
            }
        };
        for (x, y) in tile_grid_centred_cols(lat, lon, zoom, rows + 2, cols + 2) {
            add(&mut targets, zoom, x, y);
        }
        if zoom < 19 {
            for (x, y) in tile_grid_centred_cols(lat, lon, zoom + 1, 3, 5) {
                add(&mut targets, zoom + 1, x, y);
            }
        }
        targets.truncate(40);
        if targets.is_empty() {
            return;
        }
        let queue = Arc::new(Mutex::new(std::collections::VecDeque::from(targets)));
        for _ in 0..2 {
            let s2 = state.clone();
            let q2 = queue.clone();
            std::thread::spawn(move || loop {
                let next = { q2.lock().unwrap().pop_front() };
                let Some((z, x, y)) = next else { break };
                {
                    let s = s2.lock().unwrap();
                    if s.tile_generation != generation
                        || s.map_gesture_active
                        || s.tile_cache.len() >= MAX_MEMORY_TILES
                    {
                        break;
                    }
                }
                if cached_tile(&s2.lock().unwrap(), z, x, y, theme, bucket).is_some() {
                    continue;
                }
                let tile = cached_display_tile(theme, z, x, y, render_px, px_per_logical)
                    .or_else(|| fetch_display_tile(theme, z, x, y, render_px, px_per_logical));
                if let Some(tile) = tile {
                    store_tile(&mut s2.lock().unwrap(), z, x, y, theme, bucket, tile);
                }
            });
        }
        let _ = weak;
    });
}

/// Create the window, wire every callback, load the first tiles,
/// and run the native event loop. Called from main() on desktop
/// and from android_main() on Android.
/// v0.3.14: the exact log line the search focus proof
/// writes (logcat on Android, stderr on desktop). Kept as a
/// pure function so the format is pinned by a test and the
/// Ramus tester can grep for one stable string:
/// `[focus] search has-focus=true query_len=5` means the tap
/// landed focus on the search TextInput; `has-focus=false`
/// (or no line at all) after a tap on the bar means Slint
/// focus is elsewhere and typing will strand in the IME
/// composing buffer, as in Ramus 0.3.13.
pub fn search_focus_log_line(focused: bool, query_len: usize) -> String {
    format!("[focus] search has-focus={focused} query_len={query_len}")
}

/// The link to show/copy for a room: the live link when the
/// room has one (v0.3.28 — same link updates for both
/// people), otherwise the snapshot link (old rooms until
/// their next share creates a live identity).
fn current_link(room: &Room, live: &Option<LiveState>) -> String {
    match live {
        Some(live) => live.link(),
        None => encode_share_link(room),
    }
}

/// Share panel: the whole link, measured for the wrapped
/// LinkFields (~9.5px per char, ~42 chars per line).
fn set_share_panel(ui: &AppWindow, room: &Room, live: &Option<LiveState>) {
    let link = current_link(room, live);
    ui.set_share_link(link.clone().into());
    ui.set_share_link_width((link.chars().count() as f32 * 9.5).max(200.0));
    ui.set_share_link_lines(((link.chars().count() + 41) / 42) as i32);
    // v0.3.30: no pairing-code display — the DROP- code is an
    // internal storage key only (see room.rs); sessions resume
    // rooms and the live link invites the partner.
}

/// Clear the top search pill and its suggestions (v0.3.30).
/// Ramus 0.3.29: search text persisted into a new session and
/// after delete-reset, and stale suggestions could pin a
/// place from the previous session. Every session switch
/// (resume, start-new, delete-last reset, leave) clears it;
/// the suggestion cache key goes too, so retyping the same
/// query fetches fresh instead of matching the stale guard.
fn clear_search(ui: &AppWindow, state: &Arc<Mutex<SharedState>>) {
    ui.set_location_query("".into());
    ui.set_show_suggestions(false);
    ui.set_search_suggestions(ModelRc::new(VecModel::from(
        Vec::<slint::SharedString>::new(),
    )));
    let mut st = state.lock().unwrap();
    st.suggestions.clear();
    st.last_suggestion_query.clear();
}

/// Load a room into the UI and land on the map (v0.3.25: the
/// ONE room-loading path — pairing code, pasted link, tapped
/// share link, and resumed history session all end here, so
/// they can never drift apart). Restores or explicitly clears
/// the pin, animates the recentre, collapses the sheet.
/// v0.3.28: also installs the room's live state (if any) and
/// kicks a fetch/merge so partner pins appear.
/// v0.3.36: refresh the HISTORY session list from disk.
fn refresh_sessions(ui: &AppWindow) {
    let dir = default_data_dir();
    let items: Vec<SessionItem> = list_sessions(&dir)
        .into_iter()
        .map(|s| SessionItem {
            title: s.title().into(),
            meta: s.meta().into(),
            code: s.code.into(),
        })
        .collect();
    ui.set_sessions(ModelRc::new(VecModel::from(items)));
}

/// v0.3.36: delete one saved session entirely — room file
/// and live state file — returning its live state so the
/// caller can delete the server room (link expiry). Other
/// sessions' files are untouched. Pure file logic,
/// unit-tested with a temp dir.
pub fn delete_session_files(dir: &std::path::Path, code: &str) -> Option<LiveState> {
    let live = load_live_state(dir, code);
    let _ = delete_room(dir, code);
    delete_live_state(dir, code);
    live
}

fn load_room_into_ui(
    weak: Weak<AppWindow>,
    state: Arc<Mutex<SharedState>>,
    loaded: Room,
    live: Option<LiveState>,
) {
    let Some(ui) = weak.upgrade() else { return };
    ui.set_sender(loaded.sender_name.clone().into());
    ui.set_partner(loaded.partner_name.clone().into());
    ui.set_avatar_initial(avatar_initial_for(&loaded.sender_name).into());
    if let Some(p) = &loaded.partner_photo_path {
        ui.set_photo_path(p.clone().into());
    }
    ui.set_room_banner(loaded.banner().into());
    set_sent_quests(&ui, &Some(loaded.clone()));
    set_share_panel(&ui, &loaded, &live);
    // v0.3.30: a resumed session starts with a clean draft —
    // the collapsed sheet showed the PREVIOUS session's quest
    // title/details and the search pill kept its old text
    // (Ramus 0.3.29). Names, pins, label and sent quests come
    // from the resumed room; the unsent draft does not carry.
    ui.set_quest_title("".into());
    ui.set_quest_details("".into());
    ui.set_selected_preset(-1);
    ui.set_share_error("".into());
    ui.set_share_missing("".into());
    ui.set_share_just_succeeded(false);
    clear_search(&ui, &state);
    let new_centre = {
        let mut st = state.lock().unwrap();
        let old = (st.centre_lat, st.centre_lon);
        match restore_room_pin_state(&mut st, &loaded) {
            Some(l) => ui.set_location_label(l.into()),
            None => ui.set_location_label("".into()),
        }
        let new = (st.centre_lat, st.centre_lon);
        st.centre_lat = old.0;
        st.centre_lon = old.1;
        st.room = Some(loaded.clone());
        st.live = live;
        st.live_etag = None;
        st.sync_gen += 1;
        // v0.3.27: every pin in the room renders, not just one.
        set_pin_ui(&ui, &st);
        // The press that opened the room releases onto the map;
        // swallow that one pin-drop (see suppress_pin_until).
        st.suppress_pin_until =
            Some(std::time::Instant::now() + std::time::Duration::from_millis(600));
        new
    };
    refresh_tiles(weak.clone(), state.clone());
    start_centre_anim(weak.clone(), state.clone(), new_centre.0, new_centre.1);
    ui.set_toast(loaded.banner().into());
    ui.set_sheet_expanded(false);
    ui.set_screen(2);
    // v0.3.28: pull partner changes for a live room.
    spawn_sync_fetch(weak, state);
}

/// Apply a merged synced room to state + UI without clobbering
/// the draft form (names being typed, quest being written).
/// Sent quests, pins, banner and share panel refresh; the
/// map recentres only when the pin set first appears.
fn apply_synced_room(
    weak: &Weak<AppWindow>,
    state: &Arc<Mutex<SharedState>>,
    sync: SyncRoom,
    version: u64,
    etag: Option<String>,
) {
    let Some(ui) = weak.upgrade() else { return };
    let (room, live) = {
        let mut st = state.lock().unwrap();
        let Some(current) = st.room.clone() else { return };
        if current.code != sync.code {
            return;
        }
        let room = sync.clone().into_room(Some(&current));
        st.room = Some(room.clone());
        if let Some(live) = st.live.as_mut() {
            live.version = version;
            live.tombstones = sync.tombstones.clone();
            live.names_updated_at = sync.names_updated_at;
            live.dirty = false;
        }
        if etag.is_some() {
            st.live_etag = etag;
        }
        // Draft pin follows the newest remaining quest pin.
        if let Some(m) = room.missions.iter().rev().find(|m| m.has_pin()) {
            st.pin = Some((m.lat.unwrap(), m.lon.unwrap()));
        }
        set_pin_ui(&ui, &st);
        (room, st.live.clone())
    };
    let dir = default_data_dir();
    let _ = save_room(&dir, &room);
    if let Some(live) = &live {
        let _ = save_live_state(&dir, &room.code, live);
    }
    ui.set_room_banner(room.banner().into());
    set_sent_quests(&ui, &Some(room.clone()));
    set_share_panel(&ui, &room, &live);
    // v0.3.30: the collapsed sheet's pinned address follows
    // the synced pin set — partner adds/removes must not leave
    // a stale address (or a stale blank) behind.
    match room.missions.iter().rev().find(|m| m.has_pin()) {
        Some(m) => ui.set_location_label(m.location_label.clone().unwrap_or_default().into()),
        None => ui.set_location_label("".into()),
    }
}

/// Push the open room to the sync server off-thread. Offline
/// is honest: the local room stays, dirty stays set, the poll
/// retries, and a toast says so — never a fake success.
fn spawn_sync_push(weak: Weak<AppWindow>, state: Arc<Mutex<SharedState>>) {
    let (room, live, gen) = {
        let mut st = state.lock().unwrap();
        if st.sync_busy {
            return;
        }
        let (Some(room), Some(live)) = (st.room.clone(), st.live.clone()) else {
            return;
        };
        st.sync_busy = true;
        (room, live, st.sync_gen)
    };
    std::thread::spawn(move || {
        let sync = SyncRoom::from_room(&room, live.tombstones.clone(), live.names_updated_at);
        let result = push_room(&live, &sync);
        let _ = slint::invoke_from_event_loop(move || {
            {
                let mut st = state.lock().unwrap();
                st.sync_busy = false;
                if st.sync_gen != gen {
                    return;
                }
            }
            match result {
                Ok(PushOutcome::Synced { version, room: merged }) => {
                    eprintln!("[live] pushed version {version}");
                    apply_synced_room(&weak, &state, merged, version, None);
                }
                Ok(PushOutcome::Ended) => {
                    if let Some(ui) = weak.upgrade() {
                        ui.set_toast("This live link has ended. Every pin was removed.".into());
                    }
                }
                Err(e) => {
                    eprintln!("[live] push failed: {e}");
                    if let Some(ui) = weak.upgrade() {
                        ui.set_toast("Saved here. Live link will sync when you are back online.".into());
                    }
                }
            }
        });
    });
}

/// Fetch + merge partner changes off-thread (open, resume,
/// 15s poll). Unchanged (304) is silent. A dirty local room
/// pushes after merging.
fn spawn_sync_fetch(weak: Weak<AppWindow>, state: Arc<Mutex<SharedState>>) {
    let (room, live, etag, gen) = {
        let mut st = state.lock().unwrap();
        if st.sync_busy {
            return;
        }
        let (Some(room), Some(live)) = (st.room.clone(), st.live.clone()) else {
            return;
        };
        st.sync_busy = true;
        (room, live, st.live_etag.clone(), st.sync_gen)
    };
    std::thread::spawn(move || {
        let result = fetch_room(&live, etag.as_deref());
        let _ = slint::invoke_from_event_loop(move || {
            let dirty = {
                let mut st = state.lock().unwrap();
                st.sync_busy = false;
                if st.sync_gen != gen {
                    return;
                }
                st.live.as_ref().map(|l| l.dirty).unwrap_or(false)
            };
            match result {
                Ok(FetchOutcome::Unchanged) => {
                    if dirty {
                        spawn_sync_push(weak, state);
                    }
                }
                Ok(FetchOutcome::Room { version, room: remote, etag }) => {
                    let local = SyncRoom::from_room(
                        &room,
                        live.tombstones.clone(),
                        live.names_updated_at,
                    );
                    let merged = merge_rooms(&local, &remote);
                    let changed = merged != remote;
                    apply_synced_room(&weak, &state, merged, version, etag);
                    if changed || dirty {
                        // Local pins the server has not seen yet.
                        state.lock().unwrap().live.as_mut().map(|l| l.dirty = true);
                        spawn_sync_push(weak, state);
                    }
                }
                Ok(FetchOutcome::Ended) => {
                    // Partner removed every pin: link ended.
                    // Keep the local copy visible; say so plainly.
                    if let Some(ui) = weak.upgrade() {
                        ui.set_toast("This live link has ended. Every pin was removed.".into());
                    }
                }
                Err(e) => {
                    eprintln!("[live] fetch failed: {e}");
                    if dirty {
                        spawn_sync_push(weak, state);
                    }
                }
            }
        });
    });
}

/// Open a live link: fetch + decrypt off-thread, then load
/// through the one room path. Ended links say so plainly.
fn open_live_link(
    weak: Weak<AppWindow>,
    state: Arc<Mutex<SharedState>>,
    room_id: String,
    key: String,
) {
    std::thread::spawn(move || {
        let live = LiveState::from_link(&room_id, &key);
        let result = fetch_room(&live, None);
        let _ = slint::invoke_from_event_loop(move || {
            let Some(ui) = weak.upgrade() else { return };
            match result {
                Ok(FetchOutcome::Room { version, room: sync, etag }) => {
                    let dir = default_data_dir();
                    // Resume local copy (photo path, unsynced
                    // pins) when this device already has it.
                    let local = load_room(&dir, &sync.code).ok().flatten();
                    let merged = match &local {
                        Some(local_room) => {
                            let local_live = load_live_state(&dir, &sync.code);
                            let local_sync = SyncRoom::from_room(
                                local_room,
                                local_live
                                    .as_ref()
                                    .map(|l| l.tombstones.clone())
                                    .unwrap_or_default(),
                                local_live
                                    .as_ref()
                                    .map(|l| l.names_updated_at)
                                    .unwrap_or(sync.names_updated_at),
                            );
                            merge_rooms(&local_sync, &sync)
                        }
                        None => sync,
                    };
                    let room = merged.clone().into_room(local.as_ref());
                    let mut live = live;
                    live.version = version;
                    live.tombstones = merged.tombstones.clone();
                    live.names_updated_at = merged.names_updated_at;
                    let _ = save_room(&dir, &room);
                    let _ = save_live_state(&dir, &room.code, &live);
                    load_room_into_ui(weak.clone(), state.clone(), room, Some(live));
                    state.lock().unwrap().live_etag = etag;
                }
                Ok(FetchOutcome::Ended) => {
                    ui.set_toast("This live link has ended. Every pin was removed.".into());
                }
                Ok(FetchOutcome::Unchanged) => {}
                Err(e) => ui.set_toast(e.into()),
            }
        });
    });
}

/// Pending server deletes (offline remove-every-pin): live
/// states whose room must still be deleted server-side so
/// the link truly dies. Retried by the poll timer.
fn pending_deletes_path() -> std::path::PathBuf {
    default_data_dir().join("pending-deletes.json")
}

fn queue_pending_delete(live: &LiveState) {
    let path = pending_deletes_path();
    let mut list: Vec<LiveState> = std::fs::read_to_string(&path)
        .ok()
        .and_then(|j| serde_json::from_str(&j).ok())
        .unwrap_or_default();
    if !list.iter().any(|l| l.room_id == live.room_id) {
        list.push(live.clone());
    }
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string(&list) {
        let _ = std::fs::write(&path, json);
    }
}

fn retry_pending_deletes() {
    let path = pending_deletes_path();
    let Ok(json) = std::fs::read_to_string(&path) else { return };
    let Ok(list) = serde_json::from_str::<Vec<LiveState>>(&json) else { return };
    if list.is_empty() {
        return;
    }
    std::thread::spawn(move || {
        let remaining: Vec<LiveState> = list
            .into_iter()
            .filter(|live| delete_remote_room(live).is_err())
            .collect();
        if remaining.is_empty() {
            let _ = std::fs::remove_file(&path);
        } else if let Ok(json) = serde_json::to_string(&remaining) {
            let _ = std::fs::write(&path, json);
        }
    });
}

/// Check for an incoming share-link intent and load its room
/// (v0.3.25). Called once at launch and polled every 500ms,
/// because android-activity has no NewIntent event — a link
/// tapped while the app runs arrives via QuestDropActivity's
/// setIntent and shows up here as a changed data URI. The same
/// URI is never loaded twice. v0.3.28: live links fetch +
/// decrypt; snapshot links decode locally as before.
fn check_incoming_link(weak: Weak<AppWindow>, state: Arc<Mutex<SharedState>>) {
    let Some(uri) = current_intent_uri() else { return };
    {
        let mut st = state.lock().unwrap();
        if st.last_intent_uri.as_deref() == Some(uri.as_str()) {
            return;
        }
        st.last_intent_uri = Some(uri.clone());
    }
    if let Some((room_id, key)) = parse_live_link(&uri) {
        eprintln!("[live] incoming live link");
        open_live_link(weak, state, room_id, key);
        return;
    }
    if let Some(room) = room_from_intent_uri(Some(&uri)) {
        eprintln!("[link] incoming share link -> room {}", room.code);
        let dir = default_data_dir();
        let _ = save_room(&dir, &room);
        let live = load_live_state(&dir, &room.code);
        load_room_into_ui(weak, state, room, live);
    }
}

pub fn run_ui() {
    // v0.3.33: warm tile template + HTTP client in parallel
    // with window creation; first fetch must not wait on it.
    crate::vector::warm_tile_pipeline();
    let ui = AppWindow::new().expect("create AppWindow");
    // Desktop visual checks only: open the window at a phone
    // size (e.g. QUESTDROP_DESKTOP_SIZE=480x900). On Android the
    // variable is never set, so the system window size applies.
    if let Ok(size) = std::env::var("QUESTDROP_DESKTOP_SIZE") {
        if let Some((w, h)) = size.split_once('x') {
            if let (Ok(w), Ok(h)) = (w.parse::<f32>(), h.parse::<f32>()) {
                ui.window().set_size(slint::LogicalSize::new(w, h));
            }
        }
    }
    let state = Arc::new(Mutex::new(SharedState::default()));
    let weak = ui.as_weak();
    ui.set_maplibre_active(crate::maplibre::active());

    // v0.3.29 vector map theme: remembered choice, night on
    // first run (Yaro's lead favourite).
    {
        let theme = load_map_theme().unwrap_or(MapTheme::Night);
        state.lock().unwrap().theme = theme;
        ui.set_map_night(theme == MapTheme::Night);
        crate::maplibre::set_theme(theme == MapTheme::Night);
        eprintln!("[tile] map theme {}", theme.name());
    }

    // v0.3.23: restore the last view from the disk cache —
    // Google/Apple Maps style: reopening the app returns to
    // exactly where you left off, and the cached tiles for
    // that area (preloaded below) render immediately, before
    // any network fetch. No loading UI at any point.
    if let Some(view) = load_last_view() {
        let mut st = state.lock().unwrap();
        st.centre_lat = view.lat;
        st.centre_lon = view.lon;
        st.zoom = view.zoom;
        st.pinch_last_zoom = view.zoom;
        st.last_tile_centre = (view.lat, view.lon, view.zoom);
        eprintln!("[tile] restored last view lat={} lon={} zoom={}", view.lat, view.lon, view.zoom);
    }

    // v0.3.29: no synchronous preload — rendering a grid of
    // vector cells on the UI thread would stall first frame.
    // The first refresh's workers render disk-cached source
    // tiles first (no network on a revisit), cells swap in as
    // they land, and there is no loading UI at any point.
    std::thread::spawn(evict_tiles_now);

    // Initial tiles (blank pastel until the real ones arrive).
    // v0.3.6: the map is a tile MODEL now, not nine properties —
    // both layers start as blank models sized to the window
    // (480x900 default on desktop: 8 rows, 160px tiles).
    {
        // v0.3.17: logical size (see logical_window_size) —
        // Window::size() is physical; using it raw is the
        // 0.3.16 pin/label bias. At startup on Android the
        // window is 0x0 either way, so the fallback 160px
        // below still applies.
        let (win_w, win_h) = logical_window_size(&ui);
        // v0.3.7: tile_px_for_window — on Android the window is
        // 0x0 here (before ui.run()), so the fallback 160px
        // applies instead of 1px; refresh_tiles (called just
        // below, and again on creator open) rewrites the
        // property from the live size anyway.
        let tile_px = tile_px_for_window(win_w);
        let rows = rows_for_height(win_h, tile_px);
        let cols = cols_for_width(win_w, tile_px);
        let cells = cols * rows;
        ui.set_map_tile_px(tile_px);
        let (cx0, cy0) = {
            let st = state.lock().unwrap();
            (st.tile_centre_x_px, st.tile_centre_y_px)
        };
        let theme = state.lock().unwrap().theme;
        ui.set_map_tiles_a(blank_tile_model(cells, tile_px, rows, cols, cx0, cy0, theme));
        ui.set_map_tiles_b(blank_tile_model(cells, tile_px, rows, cols, cx0, cy0, theme));
    }
    refresh_tiles(weak.clone(), state.clone());

    // --- navigation ---
    {
        let w = weak.clone();
        let s = state.clone();
        ui.on_new_quest(move || {
            if let Some(ui) = w.upgrade() {
                // v0.3.0: the creator opens on the full-screen map
                // with the bottom sheet COLLAPSED, so the map is
                // what you see first — never the expanded form.
                ui.set_sheet_expanded(false);
                ui.set_screen(2);
                // v0.3.7: a fresh creator is a fresh quest — the
                // post-share success line goes back to the hint.
                ui.set_share_just_succeeded(false);
                // v0.3.2: refresh the tiles ON CREATOR OPEN, with
                // a fresh retry budget. The 0.3.1 first open only
                // refreshed at app startup (before ui.run(), while
                // screen == 0), so its fetches and retries were
                // spent before the user ever saw the map — by the
                // time NEW QUEST was tapped, the budget was gone.
                // v0.3.23: there is no loading overlay any more,
                // so this refresh is only about the tiles and
                // the retry budget, not about any visible state.
                {
                    let mut st = s.lock().unwrap();
                    st.tile_load.attempts = 0;
                }
                refresh_tiles(w.clone(), s.clone());
            }
        });
    }
    {
        let w = weak.clone();
        ui.on_coming_back(move || {
            if let Some(ui) = w.upgrade() {
                // v0.3.30: OPEN A LINK (was COMING BACK with a
                // pairing-code field — codes only ever reopened
                // a room saved on THIS device, so sessions
                // history replaced them; the link field stays
                // as the invite fallback). It starts EMPTY
                // every time it opens.
                ui.set_rejoin_link("".into());
                ui.set_screen(1);
            }
        });
    }
    {
        let w = weak.clone();
        ui.on_back_to_start(move || {
            if let Some(ui) = w.upgrade() {
                // Clear the link field on LEAVING too (the
                // < Back button path; Android BACK clears it in
                // .slint handle-back), so no stale link survives
                // a round trip.
                ui.set_rejoin_link("".into());
                // v0.3.25: no start screen — Back from rejoin
                // returns to the map.
                ui.set_screen(2);
            }
        });
    }
    {
        let w = weak.clone();
        let s = state.clone();
        ui.on_leave_room(move || {
            if let Some(ui) = w.upgrade() {
                // Bug sweep (v0.2.1): leaving a room must not leak
                // the old room's draft into the next one — clear
                // every form field, the pin, and the share panel.
                {
                    let mut st = s.lock().unwrap();
                    st.room = None;
                    st.live = None;
                    st.live_etag = None;
                    st.sync_gen += 1;
                    st.pin = None;
                    st.centre_lat = DEFAULT_LAT;
                    st.centre_lon = DEFAULT_LON;
                    st.zoom = DEFAULT_ZOOM;
                }
                ui.set_room_banner("".into());
                ui.set_share_link("".into());
                ui.set_share_error("".into());
                ui.set_share_missing("".into());
                // v0.3.7: leaving the room resets the
                // post-share success line with everything else.
                ui.set_share_just_succeeded(false);
                ui.set_last_focus_field(-1);
                ui.set_sender("".into());
                ui.set_partner("".into());
                ui.set_photo_path("".into());
                ui.set_quest_title("".into());
                ui.set_quest_details("".into());
                ui.set_quest_type(0);
                ui.set_reward(0);
                clear_search(&ui, &s);
                ui.set_location_label("".into());
                ui.set_has_pin(false);
                ui.set_pin_x(0.5);
                ui.set_pin_y(0.5);
                ui.set_pin_visible(false);
                ui.set_selected_preset(-1);
                ui.set_avatar_initial("?".into());
                set_sent_quests(&ui, &None);
                set_pin_ui(&ui, &s.lock().unwrap());
                // v0.3.25: no start screen — leaving a room
                // lands back on the map, sheet collapsed, tiles
                // refreshed for the reset centre.
                ui.set_sheet_expanded(false);
                ui.set_screen(2);
                refresh_tiles(w.clone(), s.clone());
            }
        });
    }

    // --- avatar initial ---
    {
        let w = weak.clone();
        ui.on_sender_edited(move || {
            if let Some(ui) = w.upgrade() {
                let initial = avatar_initial_for(&ui.get_sender());
                ui.set_avatar_initial(initial.into());
                // v0.3.6: editing clears a stale share error —
                // the 0.3.5 error stayed up after the field was
                // filled, so the next tap looked like it failed.
                ui.set_share_error("".into());
                ui.set_share_missing("".into());
                // v0.3.7: editing starts the next quest — the
                // post-share success line goes back to the hint.
                ui.set_share_just_succeeded(false);
            }
        });
    }

    // --- presets ---
    // v0.2.1: the callback goes through preset_form_values()
    // (unit-tested in presets.rs), so the wiring is proven in
    // Rust as well as in Slint. The 0.2.0 failure was in the UI:
    // the pill's tap target was smaller than its overflowing
    // label, so taps on the visible text missed the TouchArea.
    // Pill sizing is fixed in ui/app.slint (explicit widths).
    {
        let w = weak.clone();
        ui.on_apply_preset(move |i| {
            if let Some(ui) = w.upgrade() {
                if i < 0 {
                    return;
                }
                if let Some(v) = preset_form_values(i as usize) {
                    ui.set_quest_title(v.title.into());
                    ui.set_quest_details(v.details.into());
                    ui.set_quest_type(v.quest_type.icon_index());
                    ui.set_reward(match v.reward {
                        Reward::One => 0,
                        Reward::Two => 1,
                        Reward::Three => 2,
                    });
                    ui.set_selected_preset(i);
                    // v0.3.6: a preset fills the quest, so it
                    // clears a stale share error (the quest was
                    // the missing field).
                    ui.set_share_error("".into());
                    ui.set_share_missing("".into());
                    // v0.3.7: a preset starts the next quest —
                    // the post-share success line goes back to
                    // the hint.
                    ui.set_share_just_succeeded(false);
                    ui.set_toast(format!("Quest idea: {}", v.title).into());
                }
            }
        });
    }

    // --- place search: SEARCH button picks the first result ---
    // v0.2.2: the result sets the PIN (via apply_place_to_state),
    // not just the label — in 0.2.1 search showed "Pinned: Miami
    // Beach" and SHARE still failed with "Pick a location first".
    {
        let w = weak.clone();
        let s = state.clone();
        ui.on_search_places(move || {
            if let Some(ui) = w.upgrade() {
                let query = ui.get_location_query().to_string();
                if query.trim().is_empty() {
                    return;
                }
                let w2 = w.clone();
                let s2 = s.clone();
                std::thread::spawn(move || {
                    // v0.3.23: cached search — a recent query's
                    // suggestions come back from disk instantly.
                    match search_places_cached(&query) {
                        Ok(results) => {
                            let first = results.into_iter().next();
                            let _ = slint::invoke_from_event_loop(move || {
                                if let Some(ui) = w2.upgrade() {
                                    if let Some(place) = first {
                                        let label = place.short_label();
                                        let (pinned, new_centre) = {
                                            let mut st = s2.lock().unwrap();
                                            let old = (st.centre_lat, st.centre_lon);
                                            let p = apply_place_to_state(&mut st, &place);
                                            // v0.3.22: animate the recentre —
                                            // put the old centre back, then
                                            // glide to the new one (see
                                            // start_centre_anim). The pin
                                            // is already at the new
                                            // lat/lon, so it slides into
                                            // view with the map.
                                            let new_centre = p;
                                            if p.is_some() {
                                                st.centre_lat = old.0;
                                                st.centre_lon = old.1;
                                            }
                                            set_pin_ui(&ui, &st);
                                            (p.is_some(), new_centre)
                                        };
                                        if pinned {
                                            ui.set_location_label(label.clone().into());
                                            ui.set_share_error("".into());
                                            ui.set_share_missing("".into());
                                            ui.set_toast(format!("Pinned: {label}").into());
                                            refresh_tiles(w2.clone(), s2.clone());
                                            if let Some((nlat, nlon)) = new_centre {
                                                start_centre_anim(w2.clone(), s2.clone(), nlat, nlon);
                                            }
                                        } else {
                                            ui.set_toast("That place has no coordinates.".into());
                                        }
                                    } else {
                                        ui.set_toast("No places found.".into());
                                    }
                                }
                            });
                        }
                        Err(_) => {
                            let _ = slint::invoke_from_event_loop(move || {
                                if let Some(ui) = w2.upgrade() {
                                    ui.set_toast("Search failed. Pan the map and drop a pin instead.".into());
                                }
                            });
                        }
                    }
                });
            }
        });
    }

    // v0.3.14: the search focus proof. The top search bar
    // reports its TextInput's focus state (Field.focus-changed
    // -> AppWindow.search-focus-changed) and Rust logs it as
    // "[focus] search has-focus=... query_len=..." — visible
    // in logcat (eprintln, same channel as the [tile] logs)
    // and in desktop stderr. Ramus 0.3.13 proved the search
    // can be broken with the keyboard up and the field empty,
    // so the ONLY proof that a tap lands focus on the
    // TextInput is this line reading has-focus=true right
    // after the tap, before any typing. If it reads false
    // (or never appears) after a tap on the bar, Slint focus
    // is pointing elsewhere and the Android IME path
    // (ensure_focus_and_ime, which runs only on the
    // TextInput's own Released event) cannot run — do NOT
    // ship another geometry or overlay fix; the ancestry
    // above the bar is the suspect. The edited line below
    // is the second half of the proof: it must follow a
    // has-focus=true line with the same query the tester
    // typed, or the keystrokes are landing in the IME
    // composing buffer instead of the field.
    {
        let w = weak.clone();
        ui.on_search_focus_changed(move |focused| {
            if let Some(ui) = w.upgrade() {
                let query_len = ui.get_location_query().len();
                eprintln!("{}", search_focus_log_line(focused, query_len));
            }
        });
    }

    // --- v0.3.15 [hit] log: every map-touch pointer-down, with
    // the tap as a fraction of the map rectangle. See the
    // callback declaration in ui/app.slint: with the backend
    // [touch] log (vendored android-activity adapter) and the
    // [focus] log above, this names the recipient of any tap —
    // a top-edge search tap that reaches the map logs here, one
    // that reaches the search logs [focus], one that logs
    // neither never reached Slint dispatch.
    {
        let w = weak.clone();
        let s = state.clone();
        ui.on_map_pointer_down(move |fx, fy, px, py| {
            #[cfg(debug_assertions)]
            eprintln!("[hit] map-touch down fx={fx:.3} fy={fy:.3}");
            forward_single_touch(&s, 0, fx, fy);
            // v0.3.27: feed the gesture classifier — this press
            // may become a pin ONLY if it stays a clean tap.
            let armed = {
                let mut st = s.lock().unwrap();
                st.map_gesture_active = true;
                if st.gesture.down(px as f64, py as f64) {
                    st.press_at = Some(std::time::Instant::now());
                } else {
                    st.press_at = None;
                }
                // v0.3.32: 500ms / 48px, measured to this PRESS
                // (was 400ms / ~14px release-to-release — a held
                // or thumb-offset second tap missed the window
                // and dropped a pin instead of zooming).
                let armed = match st.last_pin_drop {
                    Some((when, _, _, lpx, lpy)) => is_double_tap_px(
                        when.elapsed().as_millis(),
                        px - lpx,
                        py - lpy,
                    ),
                    None => false,
                };
                if armed {
                    // Hold the tentative pin uncommitted until
                    // this gesture resolves as zoom or release.
                    st.pending_pin_gen += 1;
                }
                if armed {
                    st.maplibre_last_zoom_scale = 1.0;
                }
                st.zoom_drag = if armed {
                    Some((py, fx as f64, fy as f64, st.zoom, false))
                } else {
                    None
                };
                armed
            };
            if let Some(ui) = w.upgrade() {
                ui.set_map_zoom_drag_armed(armed);
                ui.set_map_zoom_drag_active(false);
            }
            // v0.3.23: a new press grabs the map — any fling in
            // flight stops at once, and the pan offset clears.
            if let Some(ui) = w.upgrade() {
                cancel_fling(&ui, &s);
            }
        });
    }

    // --- v0.3.27 gesture classifier feeds: moved tracks travel
    // (dragging out and back is still a pan), cancel poisons.
    {
        let s = state.clone();
        let w = weak.clone();
        ui.on_map_gesture_moved(move |px, py| {
            // v0.3.34: forward pan moves to MapLibre; one-finger
            // zoom-drag instead drives continuous zoomBy.
            if crate::maplibre::active() {
                if let Some(ui) = w.upgrade() {
                    let (win_w, win_h) = logical_window_size(&ui);
                    let zooming = s.lock().unwrap().zoom_drag
                        .map(|(_, _, _, _, a)| a).unwrap_or(false);
                    if !zooming && win_w > 0.0 && win_h > 0.0 {
                        forward_single_touch(&s, 2, px / win_w, py / win_h);
                    }
                }
            }
            let mut restored_label: Option<String> = None;
            let (scale, activated) = {
                let mut st = s.lock().unwrap();
                st.gesture.moved(px as f64, py as f64);
                match st.zoom_drag {
                    Some((start_py, fx, fy, start_zoom, was_active)) => {
                        let dy = py - start_py;
                        // v0.3.36 deadzone: thumb drift landing
                        // the second tap (down ~10-20px) used
                        // to activate zoom-drag as zoom OUT,
                        // then double-tap zoomed in — the
                        // reverse blip. Deliberate drag only.
                        match one_finger_zoom_scale_deadzone(dy) {
                            None if !was_active => (None, false),
                            scale_opt => {
                                let first = !was_active;
                                st.zoom_drag = Some((start_py, fx, fy, start_zoom, true));
                                if first {
                                    // Zooming never leaves a pin.
                                    restored_label = restore_tentative_pin(&mut st);
                                }
                                let lo = 2f32.powi(3 - start_zoom as i32).max(0.2);
                                let hi = 2f32.powi(19 - start_zoom as i32).min(5.0);
                                let scale = scale_opt.unwrap_or(1.0).clamp(lo, hi);
                                st.pinch_live_scale = scale;
                                (Some(scale), first)
                            }
                        }
                    }
                    None => (None, false),
                }
            };
            if let Some(scale) = scale {
                if let Some(ui) = w.upgrade() {
                    if activated {
                        ui.set_map_zoom_drag_active(true);
                        if let Some(label) = restored_label {
                            ui.set_location_label(label.into());
                        }
                        if ui.get_toast() == "Pin dropped." {
                            ui.set_toast("".into());
                        }
                        set_pin_ui(&ui, &s.lock().unwrap());
                    }
                    ui.set_pinch_scale(scale);
                    if crate::maplibre::active() {
                        // Continuous fractional zoom anchored at
                        // the tap: delta from previous live scale.
                        let prev = s.lock().unwrap().pinch_live_scale;
                        let _ = prev;
                    }
                }
            }
            if let Some(scale) = scale {
                if crate::maplibre::active() {
                    let (fx, fy, last) = {
                        let mut st = s.lock().unwrap();
                        let last = st.maplibre_last_zoom_scale;
                        st.maplibre_last_zoom_scale = scale;
                        let (_, fx, fy, _, _) = st.zoom_drag.unwrap_or((0.0, 0.5, 0.5, st.zoom, true));
                        (fx, fy, last)
                    };
                    if last > 0.0 && scale > 0.0 {
                        crate::maplibre::zoom_by(
                            (scale / last).log2() as f64, fx as f32, fy as f32);
                    }
                }
            }
        });
    }
    {
        let s = state.clone();
        let w = weak.clone();
        ui.on_map_gesture_cancel(move || {
            // v0.3.36: never forward Slint's single-pointer
            // cancel into a forwarding pinch stream.
            forward_single_touch(&s, 3, 0.5, 0.5);
            let label = {
                let mut st = s.lock().unwrap();
                st.gesture.cancel();
                st.press_at = None;
                st.map_gesture_active = false;
                st.zoom_drag = None;
                restore_tentative_pin(&mut st)
            };
            if let (Some(ui), Some(label)) = (w.upgrade(), label) {
                ui.set_location_label(label.into());
                set_pin_ui(&ui, &s.lock().unwrap());
            }
        });
    }
    // v0.3.30: EVERY map release that is not a tap reports here
    // (pan, fling, long-press, invalid). Before this, a pan's
    // release never reached the classifier, its press stayed
    // recorded, and the next tap poisoned itself as a phantom
    // second finger — "tap after pan drops no pin, retry
    // works". The outcome is discarded: only drop-pin-at may
    // drop a pin, and it judges its own release.
    {
        let s = state.clone();
        let w = weak.clone();
        ui.on_map_pointer_up(move |px, py| {
            if crate::maplibre::active() {
                if let Some(ui) = w.upgrade() {
                    let (win_w, win_h) = logical_window_size(&ui);
                    if win_w > 0.0 && win_h > 0.0 {
                        forward_single_touch(&s, 1, px / win_w, py / win_h);
                    }
                }
            }
            let mut st = s.lock().unwrap();
            let duration_ms = st
                .press_at
                .take()
                .map(|t| t.elapsed().as_millis())
                .unwrap_or(u128::MAX);
            let outcome = st.gesture.up(px as f64, py as f64, duration_ms);
            st.zoom_drag = None;
            st.map_gesture_active = false;
        });
    }

    // --- live suggestions: as you type (3+ chars), fetch matches
    // and show them under the search field. Tapping one pins it.
    // Keystroke guard: no fetch under 3 chars, and no repeat fetch
    // for a query already fetched; stale results (query changed
    // while fetching) are dropped on arrival.
    {
        let w = weak.clone();
        let s = state.clone();
        ui.on_location_typed(move || {
            if let Some(ui) = w.upgrade() {
                let query = ui.get_location_query().to_string();
                eprintln!("[focus] search edited query_len={} query={:?}", query.len(), query);
                let trimmed = query.trim().to_string();
                if trimmed.len() < 3 {
                    s.lock().unwrap().suggestions.clear();
                    ui.set_search_suggestions(ModelRc::new(VecModel::from(Vec::<slint::SharedString>::new())));
                    ui.set_show_suggestions(false);
                    return;
                }
                if trimmed == s.lock().unwrap().last_suggestion_query {
                    return;
                }
                s.lock().unwrap().last_suggestion_query = trimmed.clone();
                let w2 = w.clone();
                let s2 = s.clone();
                std::thread::spawn(move || {
                    if let Ok(results) = search_places_cached(&trimmed) {
                        let labels: Vec<slint::SharedString> =
                            results.iter().map(|p| p.display_name.clone().into()).collect();
                        let _ = slint::invoke_from_event_loop(move || {
                            if let Some(ui) = w2.upgrade() {
                                // Drop stale results: the user may
                                // have typed more since the fetch.
                                if ui.get_location_query().trim() != trimmed {
                                    return;
                                }
                                {
                                    let mut st = s2.lock().unwrap();
                                    st.suggestions = results;
                                }
                                // v0.3.25 small tweak: no empty
                                // dropdown panel for a nonsense
                                // query (was a blank white box
                                // until BACK or a map tap).
                                let has_any = !labels.is_empty();
                                ui.set_search_suggestions(ModelRc::new(VecModel::from(labels)));
                                ui.set_show_suggestions(has_any);
                            }
                        });
                    }
                });
            }
        });
    }

    // --- pick a suggestion: pin that exact place ---
    {
        let w = weak.clone();
        let s = state.clone();
        ui.on_pick_suggestion(move |i| {
            if let Some(ui) = w.upgrade() {
                let place = {
                    let mut st = s.lock().unwrap();
                    let place = st.suggestions.get(i as usize).cloned();
                    st.suggestions.clear();
                    place
                };
                if let Some(place) = place {
                    let label = place.short_label();
                    let (pinned, new_centre) = {
                        let mut st = s.lock().unwrap();
                        let old = (st.centre_lat, st.centre_lon);
                        let p = apply_place_to_state(&mut st, &place);
                        // v0.3.22: animate the recentre (see
                        // on_search_places above) — old centre
                        // back, then glide to the picked place.
                        let new_centre = p;
                        if p.is_some() {
                            st.centre_lat = old.0;
                            st.centre_lon = old.1;
                        }
                        set_pin_ui(&ui, &st);
                        (p.is_some(), new_centre)
                    };
                    ui.set_show_suggestions(false);
                    ui.set_search_suggestions(ModelRc::new(VecModel::from(Vec::<slint::SharedString>::new())));
                    ui.set_location_query(label.clone().into());
                    if pinned {
                        ui.set_location_label(label.clone().into());
                        // v0.3.6: pinning clears a stale share
                        // error (the pin was the missing field).
                        ui.set_share_error("".into());
                        ui.set_share_missing("".into());
                        ui.set_toast(format!("Pinned: {label}").into());
                        refresh_tiles(w.clone(), s.clone());
                        if let Some((nlat, nlon)) = new_centre {
                            start_centre_anim(w.clone(), s.clone(), nlat, nlon);
                        }
                    } else {
                        ui.set_toast("That place has no coordinates.".into());
                    }
                }
            }
        });
    }

    // --- drop pin at centre ---
    {
        let w = weak.clone();
        let s = state.clone();
        ui.on_drop_pin(move || {
            if let Some(ui) = w.upgrade() {
                let (lat, lon) = {
                    let mut st = s.lock().unwrap();
                    st.pin = Some((st.centre_lat, st.centre_lon));
                    (st.centre_lat, st.centre_lon)
                };
                set_pin_ui(&ui, &s.lock().unwrap());
                ui.set_share_error("".into());
                ui.set_share_missing("".into());
                // v0.3.7: a new pin starts the next quest —
                // the post-share success line goes back to
                // the hint.
                ui.set_share_just_succeeded(false);
                ui.set_toast("Pin dropped.".into());
                let gen = {
                    let mut st = s.lock().unwrap();
                    st.pin_label_gen += 1;
                    st.pin_label_gen
                };
                let w2 = w.clone();
                let s2 = s.clone();
                std::thread::spawn(move || {
                    let label = reverse_geocode_cached(lat, lon);
                    // Bug sweep: if reverse-geocoding fails, the
                    // pin still counts and the label falls back
                    // to coordinates instead of staying blank.
                    let label = label.unwrap_or_else(|| format!("{lat:.4}, {lon:.4}"));
                    let _ = slint::invoke_from_event_loop(move || {
                        if s2.lock().unwrap().pin_label_gen != gen {
                            return;
                        }
                        if let Some(ui) = w2.upgrade() {
                            ui.set_location_label(label.into());
                        }
                    });
                });
            }
        });
    }

    // --- drop pin ANYWHERE on the map (v0.2.2, tap-anywhere) ---
    // fx/fy are fractions of the map rectangle (0.0..1.0); the tap
    // becomes a real lat/lon via latlon_from_map_fraction, the pin
    // is drawn at the tap spot, and the label reverse-geocodes.
    {
        let w = weak.clone();
        let s = state.clone();
        ui.on_drop_pin_at(move |fx, fy, px, py| {
            #[cfg(debug_assertions)]
            eprintln!("[hit] drop-pin-at fx={fx:.3} fy={fy:.3}");
            forward_single_touch(&s, 1, fx, fy);
            // v0.3.32: an ARMED press (second press inside the
            // double-tap window, near the tentative pin) is a
            // zoom gesture on release — whatever its duration
            // or small travel. Before, a held second tap failed
            // the clean-tap duration gate and the first tap's
            // pin simply stayed: "leaving pins... it's a
            // gesture not a single tap".
            let armed = {
                let mut st = s.lock().unwrap();
                st.map_gesture_active = false;
                let duration_ms = st
                    .press_at
                    .take()
                    .map(|t| t.elapsed().as_millis())
                    .unwrap_or(u128::MAX);
                let outcome = st.gesture.up(px as f64, py as f64, duration_ms);
                let armed = matches!(st.zoom_drag, Some((_, _, _, _, false)));
                if armed {
                    st.zoom_drag = None;
                    true
                } else if outcome != GestureOutcome::CleanTap {
                    eprintln!("[hit] drop-pin-at rejected: {outcome:?}");
                    return;
                } else {
                    false
                }
            };
            {
                let mut st = s.lock().unwrap();
                // v0.3.33: multi-touch truth beats every other
                // signal. A release that arrives while two
                // fingers exist (or just lifted) is part of a
                // pinch, never a tap — no pin, no zoom, no
                // toast. One touch, one tap, only.
                if multitouch_suppresses_pin(&st) {
                    return;
                }
                if let Some(until) = st.suppress_pin_until {
                    if std::time::Instant::now() < until && !armed {
                        // Do NOT clear while active: a pinch
                        // lifts fingers one at a time and the
                        // first release must not consume the
                        // suppression for the second.
                        return;
                    }
                    st.suppress_pin_until = None;
                }
            }
            if let Some(ui) = w.upgrade() {
                if armed {
                    // Double-tap: restore the tentative pin
                    // exactly, clear any pin toast, zoom toward
                    // the tap. No pin, no toast, no label change.
                    let (target, label) = {
                        let mut st = s.lock().unwrap();
                        let label = restore_tentative_pin(&mut st)
                            .unwrap_or_else(|| st.pin_label_before_drop.clone());
                        let (lat, lon) = latlon_from_map_fraction_centred_sized(
                            st.centre_lat,
                            st.centre_lon,
                            st.zoom,
                            st.map_visible_width_tiles as f64,
                            st.map_visible_height_tiles as f64,
                            0.5 + (fx as f64 - 0.5) / 2.0,
                            0.5 + (fy as f64 - 0.5) / 2.0,
                        );
                        st.centre_lat = lat;
                        st.centre_lon = lon;
                        (next_zoom(st.zoom, 1), label)
                    };
                    ui.set_location_label(label.into());
                    if ui.get_toast() == "Pin dropped." {
                        ui.set_toast("".into());
                    }
                    set_pin_ui(&ui, &s.lock().unwrap());
                    if crate::maplibre::active() {
                        // v0.3.36 single owner: Rust animates
                        // the double-tap zoom monotonically to
                        // the focal target. MapLibre's native
                        // double-tap/quick-zoom detectors are
                        // disabled in Java — both zooming at
                        // once was the out-then-in blip.
                        let (clat, clon) = {
                            let mut st = s.lock().unwrap();
                            st.zoom = target;
                            st.maplibre_last_zoom_scale = 1.0;
                            (st.centre_lat, st.centre_lon)
                        };
                        crate::maplibre::zoom_animate(clat, clon, target as f64, 300);
                    } else {
                        animate_zoom_to(w.clone(), s.clone(), target);
                    }
                    return;
                }
                // Single clean tap: pin shows NOW (tentative),
                // commit (toast + label) after the double-tap
                // window — see commit_pending_pin.
                let (lat, lon, gen) = {
                    let mut st = s.lock().unwrap();
                    st.pin_before_drop = Some(st.pin);
                    st.pin_label_before_drop = ui.get_location_label().to_string();
                    st.last_pin_drop =
                        Some((std::time::Instant::now(), fx as f64, fy as f64, px, py));
                    let (lat, lon) = crate::maplibre::unproject(fx, fy)
                        .unwrap_or_else(|| latlon_from_map_fraction_centred_sized(
                        st.centre_lat,
                        st.centre_lon,
                        st.zoom,
                        st.map_visible_width_tiles as f64,
                        st.map_visible_height_tiles as f64,
                        fx as f64,
                        fy as f64,
                    ));
                    st.pin = Some((lat, lon));
                    st.pending_pin_active = true;
                    st.pending_pin_gen += 1;
                    (lat, lon, st.pending_pin_gen)
                };
                set_pin_ui(&ui, &s.lock().unwrap());
                ui.set_share_error("".into());
                ui.set_share_missing("".into());
                let w2 = w.clone();
                let s2 = s.clone();
                slint::Timer::single_shot(
                    std::time::Duration::from_millis(520),
                    move || commit_pending_pin(w2, s2, gen, lat, lon),
                );
            }
        });
    }

    // --- map pan / zoom ---
    {
        let w = weak.clone();
        let s = state.clone();
        ui.on_pan_map(move |dir| {
            {
                let mut st = s.lock().unwrap();
                // v0.3.22: a drag cancels an in-flight centre
                // animation — the finger always wins over a
                // programmatic recentre, or the animation
                // would overwrite the drag's centre on its
                // next 16ms step and the map would fight the
                // finger.
                st.centre_anim = None;
                // v0.2.3: the step math lives in map::pan_centre
                // (unit-tested in map.rs) instead of inline here.
                let (lat, lon) = pan_centre(st.centre_lat, st.centre_lon, st.zoom, dir.as_str());
                st.centre_lat = lat;
                st.centre_lon = lon;
            }
            if let Some(ui) = w.upgrade() {
                set_pin_ui(&ui, &s.lock().unwrap());
            }
            refresh_tiles(w.clone(), s.clone());
        });
    }
    // --- map drag-pan (v0.3.1): a swipe on the map pans it, a short
    // tap drops a pin. The Slint side decides tap-vs-drag with the
    // 16px threshold (map::is_tap) and only calls this for a drag,
    // passing the drag as fractions of the map rectangle.
    {
        let w = weak.clone();
        let s = state.clone();
        ui.on_pan_map_by(move |dfx, dfy| {
            #[cfg(debug_assertions)]
            eprintln!("[hit] pan-map-by dfx={dfx:.3} dfy={dfy:.3}");
            if crate::maplibre::active() {
                // Forwarded MotionEvents already pan MapLibre
                // 1:1 with native fling; centre syncs by poll.
                if let Some(ui) = w.upgrade() {
                    ui.set_map_pan_offset_x(0.0);
                    ui.set_map_pan_offset_y(0.0);
                }
                return;
            }
            {
                let mut st = s.lock().unwrap();
                // v0.3.22: a drag cancels an in-flight centre
                // animation (see on_pan_map above). v0.3.23:
                // it also cancels any fling — and this is the
                // commit path for the Slint-owned pan offset:
                // the Slint side only calls this when the
                // accumulated offset passes half a tile, so
                // the centre moves in tile-sized steps while
                // the rendered layer translates continuously
                // under the finger (see map-pan-offset).
                st.fling = None;
                st.centre_anim = None;
                // v0.3.15: CENTRED pan — the drag fraction is of
                // the VISIBLE rectangle (map_visible_height_tiles
                // tall, not tile_rows). The new centre is the
                // lat/lon that was at fraction (0.5 - dfx,
                // 0.5 - dfy) before the drag, so the content
                // follows the finger and the pin stays on its
                // street while panning.
                let visible_w = st.map_visible_width_tiles as f64;
                let visible = st.map_visible_height_tiles as f64;
                let (lat, lon) = pan_centre_by_fraction_centred_sized(
                    st.centre_lat,
                    st.centre_lon,
                    st.zoom,
                    visible_w,
                    visible,
                    dfx as f64,
                    dfy as f64,
                );
                st.centre_lat = lat;
                st.centre_lon = lon;
            }
            if let Some(ui) = w.upgrade() {
                set_pin_ui(&ui, &s.lock().unwrap());
            }
            refresh_tiles(w.clone(), s.clone());
        });
    }
    // --- v0.3.23 photo-smooth pan: velocity sampling + fling ---
    // The Slint side translates the map layer continuously via
    // map-pan-offset and calls pan-moved with each incremental
    // pixel delta; Rust only records the samples (for the
    // release velocity) and commits the centre at the half-tile
    // threshold via pan-map-by. On release, pan-released starts
    // the inertial fling from the recent samples.
    {
        let s = state.clone();
        ui.on_pan_moved(move |dx, dy| {
            let mut st = s.lock().unwrap();
            let now = std::time::Instant::now();
            st.pan_samples.retain(|(t, _, _)| now.duration_since(*t).as_millis() < 150);
            st.pan_samples.push_back((now, dx, dy));
        });
    }
    {
        let w = weak.clone();
        let s = state.clone();
        ui.on_pan_released(move || {
            if !crate::maplibre::active() {
                start_fling(w.clone(), s.clone());
            }
        });
    }
    {
        let w = weak.clone();
        let s = state.clone();
        ui.on_zoom_map(move |d| {
            // v0.2.3: clamping lives in map::next_zoom
            // (unit-tested in map.rs). v0.3.6: the tap animates
            // (scale the current tiles, crossfade the new ones
            // in) instead of a hard swap — see animate_zoom_to.
            let target = {
                let st = s.lock().unwrap();
                next_zoom(st.zoom, d)
            };
            animate_zoom_to(w.clone(), s.clone(), target);
        });
    }
    // --- pinch zoom (v0.3.4, live in v0.3.27) ---
    // The Slint ScaleRotateGestureHandler reports the gesture's
    // cumulative scale (1.0 at start). v0.3.27: the tile layer
    // scales LIVE under the fingers (pinch-scale, no animate,
    // no tile work per event) and the nearest whole zoom step
    // commits on release, animating from wherever the fingers
    // left it. The old whole-step-per-threshold mapping with a
    // 250ms ease-in-out per step is what felt slow and unfree.
    // Pinch also poisons the tap classifier: zooming can never
    // drop a pin, including the release after the pinch.
    {
        let w = weak.clone();
        let s = state.clone();
        ui.on_pinch_started(move || {
            let label = {
                let mut st = s.lock().unwrap();
                st.pinch_start_zoom = Some(st.zoom);
                st.pinch_last_zoom = st.zoom;
                st.pinch_live_scale = 1.0;
                st.maplibre_last_zoom_scale = 1.0;
                // v0.3.35: do NOT forward CANCEL here — the
                // real multi-touch sequence is forwarding to
                // MapLibre's native pinch detector (change 5)
                // and a cancel would kill it mid-gesture.
                st.map_gesture_active = true;
                // A pinch right after a tap is a zoom, not a
                // pin: poison + undo the tentative drop.
                poison_pin_for_multitouch(&mut st)
            };
            if let Some(ui) = w.upgrade() {
                if let Some(label) = label {
                    ui.set_location_label(label.into());
                    if ui.get_toast() == "Pin dropped." {
                        ui.set_toast("".into());
                    }
                    set_pin_ui(&ui, &s.lock().unwrap());
                }
                cancel_fling(&ui, &s);
            }
        });
    }
    {
        let w = weak.clone();
        let s = state.clone();
        ui.on_pinch_updated(move |scale, cfx, cfy| {
            if crate::maplibre::active() {
                // v0.3.35: native multi-touch forwarding
                // drives the camera; Slint scale is tracked
                // only. The old per-update animateCamera
                // zoomBy flood crashed on a real phone.
                let mut st = s.lock().unwrap();
                if scale.is_finite() && scale > 0.0 {
                    st.maplibre_last_zoom_scale = scale;
                    st.pinch_live_scale = scale;
                }
                let _ = (cfx, cfy);
                return;
            }
            let clamped = {
                let mut st = s.lock().unwrap();
                let start = st.pinch_start_zoom.unwrap_or(st.zoom);
                // Clamp so the effective zoom stays in the served
                // range, with a little visual over/undershoot.
                let lo = 2f32.powi(3 - start as i32).max(0.2);
                let hi = 2f32.powi(19 - start as i32).min(5.0);
                let clamped = scale.clamp(lo, hi);
                st.pinch_live_scale = clamped;
                clamped
            };
            if let Some(ui) = w.upgrade() {
                ui.set_pinch_scale(clamped);
            }
        });
    }
    {
        let w = weak.clone();
        let s = state.clone();
        ui.on_pinch_ended(move || {
            let (target, live) = {
                let mut st = s.lock().unwrap();
                let start = st.pinch_start_zoom.take().unwrap_or(st.zoom);
                let live = st.pinch_live_scale;
                st.pinch_live_scale = 1.0;
                st.gesture.pinch_ended();
                st.map_gesture_active = false;
                st.multi_touch_active = false;
                st.last_multi_touch_at = Some(std::time::Instant::now());
                (pinch_target_zoom(start, live), live)
            };
            if crate::maplibre::active() {
                // Native pinch already drove the camera
                // continuously; state syncs by poll.
                let mut st = s.lock().unwrap();
                st.zoom = target;
                st.maplibre_last_zoom_scale = 1.0;
            } else {
                animate_zoom_to_from(w.clone(), s.clone(), target, Some(live));
            }
        });
    }
    // --- v0.3.31 one-finger zoom-drag release: commit the
    // nearest whole zoom, anchored at the tap point, animating
    // from the live scale like pinch release. No pin drops.
    {
        let w = weak.clone();
        let s = state.clone();
        ui.on_map_zoom_drag_ended(move || {
            let (target, live, fx, fy, start_zoom) = {
                let mut st = s.lock().unwrap();
                let (_, fx, fy, start_zoom, _) = st.zoom_drag.take().unwrap_or((0.0, 0.5, 0.5, st.zoom, true));
                let live = st.pinch_live_scale;
                st.pinch_live_scale = 1.0;
                st.map_gesture_active = false;
                (pinch_target_zoom(start_zoom, live), live, fx, fy, start_zoom)
            };
            if let Some(ui) = w.upgrade() {
                ui.set_map_zoom_drag_armed(false);
                ui.set_map_zoom_drag_active(false);
            }
            if target != start_zoom {
                let eff = 2f64.powi(target as i32 - start_zoom as i32);
                let mut st = s.lock().unwrap();
                let (lat, lon) = latlon_from_map_fraction_centred_sized(
                    st.centre_lat,
                    st.centre_lon,
                    st.zoom,
                    st.map_visible_width_tiles as f64,
                    st.map_visible_height_tiles as f64,
                    focal_centre_fraction(fx, eff),
                    focal_centre_fraction(fy, eff),
                );
                st.centre_lat = lat;
                st.centre_lon = lon;
            }
            if crate::maplibre::active() {
                {
                    let mut st = s.lock().unwrap();
                    st.zoom = target;
                    st.maplibre_last_zoom_scale = 1.0;
                }
                // v0.3.36: settle to the exact whole zoom
                // anchored at the tap — sub-step drift
                // returns smoothly, never leaves a blip.
                crate::maplibre::zoom_settle(target as f64, fx as f32, fy as f32);
            } else {
                animate_zoom_to_from(w.clone(), s.clone(), target, Some(live));
            }
        });
    }
    // --- retry tiles after a load failure (v0.3.3) ---
    // The failure state ("Map tiles could not load — tap to
    // retry") calls this: reset the auto-retry budget for the
    // current view and re-refresh. Failed tiles were never
    // cached, so this fetches them from the network again.
    {
        let w = weak.clone();
        let s = state.clone();
        ui.on_retry_tiles(move || {
            {
                let mut st = s.lock().unwrap();
                st.tile_load.attempts = 0;
                st.tile_load.retry_scheduled = false;
            }
            if let Some(ui) = w.upgrade() {
                ui.set_map_load_failed(false);
            }
            refresh_tiles(w.clone(), s.clone());
        });
    }

    // --- share ---
    {
        let w = weak.clone();
        let s = state.clone();
        ui.on_share_quest(move || {
            if let Some(ui) = w.upgrade() {
                // v0.3.6: read the LIVE values at tap time — the
                // UI's sender/partner/title right now, and the
                // pin from state right now — and build through
                // build_shared_room (unit-tested). On failure the
                // error names the FIRST missing field and the UI
                // highlights it (share-missing); the error clears
                // the moment the user edits a field, picks a
                // preset, or drops a pin, so a stale error can
                // never make a later tap look like it failed.
                let sender = ui.get_sender().to_string();
                let partner = ui.get_partner().to_string();
                let title = ui.get_quest_title().to_string();
                let pin = s.lock().unwrap().pin;
                let details = ui.get_quest_details().to_string();
                let quest_type = QuestType::ALL
                    .get(ui.get_quest_type() as usize)
                    .copied()
                    .unwrap_or(QuestType::Errands);
                let reward = match ui.get_reward() {
                    1 => Reward::Two,
                    2 => Reward::Three,
                    _ => Reward::One,
                };
                let location_label = {
                    let l = ui.get_location_label().to_string();
                    if l.is_empty() { None } else { Some(l) }
                };
                let photo = ui.get_photo_path().to_string();
                let existing = s.lock().unwrap().room.clone();
                let room = match build_shared_room(
                    &sender,
                    &partner,
                    &title,
                    &details,
                    quest_type,
                    reward,
                    location_label,
                    pin,
                    &photo,
                    existing,
                ) {
                    Ok(room) => {
                        ui.set_share_error("".into());
                        ui.set_share_missing("".into());
                        room
                    }
                    Err(missing) => {
                        // v0.2.1: a toast AND a persistent error
                        // line on EVERY share attempt — never
                        // silently do nothing.
                        let first = missing.into_iter().next().unwrap_or("sender");
                        let message = missing_field_message(first);
                        ui.set_toast(message.into());
                        ui.set_share_error(message.into());
                        ui.set_share_missing(first.into());
                        // v0.3.7: a failed share is not a
                        // success — the footer hint comes back.
                        ui.set_share_just_succeeded(false);
                        return;
                    }
                };
                let dir = default_data_dir();
                match save_room(&dir, &room) {
                    Ok(_) => {
                        // v0.3.28 live link: first share creates
                        // the live identity; later shares reuse
                        // it, so the SAME link updates for both
                        // people. Names edited since last sync
                        // bump names_updated_at for merge.
                        let live = {
                            let mut st = s.lock().unwrap();
                            let mut live = st
                                .live
                                .clone()
                                .or_else(|| load_live_state(&dir, &room.code))
                                .unwrap_or_else(LiveState::new_room);
                            live.dirty = true;
                            live.names_updated_at = chrono::Utc::now();
                            st.live = Some(live.clone());
                            live
                        };
                        let _ = save_live_state(&dir, &room.code, &live);
                        set_share_panel(&ui, &room, &Some(live));
                        ui.set_quest_title("".into());
                        ui.set_selected_preset(-1);
                        ui.set_share_error("".into());
                        ui.set_share_missing("".into());
                        // v0.3.7: the footer hint ("Sharing
                        // needs a name, a partner, ...") reads
                        // like a persistent warning after a
                        // successful share, so it swaps to a
                        // success line until the user starts the
                        // next quest (any edit / preset / pin /
                        // leave-room resets it — see those
                        // handlers).
                        ui.set_share_just_succeeded(true);
                        set_sent_quests(&ui, &Some(room.clone()));
                        s.lock().unwrap().room = Some(room);
                        // v0.3.27: the shared pin stays on the map
                        // with every earlier pin.
                        set_pin_ui(&ui, &s.lock().unwrap());
                        ui.set_toast(share_toast_for(&sender, &partner, &title, pin).into());
                        // v0.3.28: sync the new pin live.
                        spawn_sync_push(w.clone(), s.clone());
                    }
                    Err(e) => {
                        let msg = format!("Could not save the quest: {e}");
                        ui.set_toast(msg.clone().into());
                        ui.set_share_error(msg.into());
                        ui.set_share_just_succeeded(false);
                    }
                }
            }
        });
    }

    // --- sent quests: delete / copy ---
    // v0.3.30: deleting the LAST pin expires the session and
    // its link, so it asks first (Yaro, Dec 12, 2026). The
    // Delete button calls request-delete-quest; Rust decides
    // authoritatively whether it is the last pin. Cancel in
    // the popup touches nothing; Delete calls delete-quest
    // with the pending id and the existing reset runs.
    {
        let w = weak.clone();
        let s = state.clone();
        ui.on_request_delete_quest(move |id| {
            if let Some(ui) = w.upgrade() {
                let last = {
                    let st = s.lock().unwrap();
                    st.room
                        .as_ref()
                        .map(|room| is_last_pin_delete(room, id.as_str()))
                        .unwrap_or(false)
                };
                if last {
                    ui.set_pending_delete_id(id);
                    ui.set_confirm_delete_last(true);
                } else {
                    ui.invoke_delete_quest(id);
                }
            }
        });
    }
    {
        let w = weak.clone();
        let s = state.clone();
        ui.on_delete_quest(move |id| {
            if let Some(ui) = w.upgrade() {
                let (outcome, room_code, live_before) = {
                    let mut st = s.lock().unwrap();
                    let code = st.room.as_ref().map(|r| r.code.clone());
                    let live_before = st.live.clone();
                    let outcome = delete_quest_from_state(&mut st, id.as_str());
                    // v0.3.28: tombstone the removed pin so a
                    // partner's stale copy cannot resurrect it.
                    if outcome != DeleteOutcome::NotFound {
                        if let Some(live) = st.live.as_mut() {
                            live.tombstones.push(Tombstone {
                                id: id.to_string(),
                                removed_at: chrono::Utc::now(),
                            });
                            live.dirty = true;
                        }
                    }
                    (outcome, code, live_before)
                };
                match outcome {
                    DeleteOutcome::NotFound => {}
                    DeleteOutcome::Removed { .. } => {
                        // Same room, same code/link — updated
                        // payload with the remaining pins.
                        let loaded = s.lock().unwrap().room.clone();
                        if let Some(loaded) = loaded {
                            let dir = default_data_dir();
                            let _ = save_room(&dir, &loaded);
                            let live = s.lock().unwrap().live.clone();
                            if let Some(live) = &live {
                                let _ = save_live_state(&dir, &loaded.code, live);
                            }
                            set_share_panel(&ui, &loaded, &live);
                            set_sent_quests(&ui, &Some(loaded.clone()));
                            match loaded.missions.iter().rev().find(|m| m.has_pin()) {
                                Some(m) => ui.set_location_label(
                                    m.location_label.clone().unwrap_or_default().into(),
                                ),
                                // v0.3.30: no pin left, no stale address.
                                None => ui.set_location_label("".into()),
                            }
                        }
                        set_pin_ui(&ui, &s.lock().unwrap());
                        ui.set_toast("Quest deleted.".into());
                        spawn_sync_push(w.clone(), s.clone());
                    }
                    DeleteOutcome::Reset => {
                        // Every pin removed: the whole link is
                        // removed from existence, everything
                        // resets. The saved room file goes too,
                        // so the old code no longer rejoins. The
                        // next share generates a new link/code.
                        if let Some(code) = room_code {
                            let dir = default_data_dir();
                            let _ = delete_room(&dir, &code);
                            delete_live_state(&dir, &code);
                        }
                        // v0.3.28: every pin removed deletes the
                        // server room too, so the link dies for
                        // everyone. Offline deletes queue and
                        // retry; the session leaves history now.
                        {
                            let mut st = s.lock().unwrap();
                            st.live = None;
                            st.live_etag = None;
                            st.sync_gen += 1;
                        }
                        if let Some(live) = live_before {
                            if live.version > 0 {
                                queue_pending_delete(&live);
                                retry_pending_deletes();
                            }
                        }
                        ui.set_share_link("".into());
                        ui.set_room_banner("".into());
                        ui.set_location_label("".into());
                        ui.set_quest_title("".into());
                        ui.set_quest_details("".into());
                        ui.set_share_just_succeeded(false);
                        // v0.3.30: search text/suggestions reset
                        // with everything else (Ramus 0.3.29).
                        ui.set_selected_preset(-1);
                        ui.set_share_error("".into());
                        ui.set_share_missing("".into());
                        clear_search(&ui, &s);
                        set_sent_quests(&ui, &None);
                        set_pin_ui(&ui, &s.lock().unwrap());
                        ui.set_toast("All pins removed. Link reset.".into());
                    }
                }
            }
        });
    }
    // v0.2.1: mark a sent quest done / not done, earn its hearts.
    {
        let w = weak.clone();
        let s = state.clone();
        ui.on_toggle_done(move |id| {
            if let Some(ui) = w.upgrade() {
                let mut st = s.lock().unwrap();
                if let Some(mut loaded) = st.room.clone() {
                    // Toggle exactly once, on the room that gets saved.
                    let toast = match loaded.toggle_done(id.as_str()) {
                        Some(done) => {
                            let hearts = loaded
                                .missions
                                .iter()
                                .find(|m| m.id == id.as_str())
                                .map(|m| m.reward_hearts)
                                .unwrap_or(0);
                            if done {
                                format!(
                                    "Quest done - {} heart{} earned.",
                                    hearts,
                                    if hearts == 1 { "" } else { "s" }
                                )
                            } else {
                                "Quest marked not done.".to_string()
                            }
                        }
                        None => "Quest not found.".to_string(),
                    };
                    let dir = default_data_dir();
                    let _ = save_room(&dir, &loaded);
                    set_sent_quests(&ui, &Some(loaded.clone()));
                    st.room = Some(loaded);
                    if let Some(live) = st.live.as_mut() {
                        live.dirty = true;
                    }
                    set_pin_ui(&ui, &st);
                    drop(st);
                    ui.set_toast(toast.into());
                    spawn_sync_push(w.clone(), s.clone());
                }
            }
        });
    }
    // --- v0.3.23: REAL clipboard copy ---
    // What was wrong before: on_copy_link copied NOTHING — it
    // only re-set share_link/share_code and showed the toast
    // "Quest link is shown above - long-press to copy it.",
    // and long-press selection could not work anyway (the
    // vendored backend patch disables the Android cursor
    // handles). Now both copy actions put the FULL string from
    // the underlying room data onto the real Android clipboard
    // (ClipboardManager via JNI — see clipboard.rs), never from
    // a truncated display label, and confirm with a toast.
    {
        let w = weak.clone();
        let s = state.clone();
        ui.on_copy_link(move |_id| {
            if let Some(ui) = w.upgrade() {
                let (loaded, live) = {
                    let st = s.lock().unwrap();
                    (st.room.clone(), st.live.clone())
                };
                if let Some(loaded) = loaded {
                    let link = current_link(&loaded, &live);
                    set_share_panel(&ui, &loaded, &live);
                    if copy_text(&link) {
                        ui.set_toast("Link copied.".into());
                    } else {
                        ui.set_toast("Could not copy - the whole link is shown above.".into());
                    }
                }
            }
        });
    }
    // --- open a pasted link (v0.3.30: pairing-code entry is
    // gone — codes only reopened rooms saved on this device,
    // which sessions history does better; old links, live and
    // snapshot, still open here and by tapping them) ---
    {
        let w = weak.clone();
        let s = state.clone();
        ui.on_open_link(move |link| {
            if let Some(ui) = w.upgrade() {
                if let Some((room_id, key)) = parse_live_link(&link) {
                    open_live_link(w.clone(), s.clone(), room_id, key);
                    return;
                }
                match decode_share_link(&link) {
                    Ok(loaded) => {
                        let dir = default_data_dir();
                        if let Err(e) = save_room(&dir, &loaded) {
                            ui.set_toast(format!("Link opened, but the room could not be saved: {e}").into());
                        }
                        let live = load_live_state(&dir, &loaded.code);
                        load_room_into_ui(w.clone(), s.clone(), loaded, live);
                    }
                    Err(e) => ui.set_toast(e.into()),
                }
            }
        });
    }


    // --- v0.3.28 sessions history + start new session ---
    // Like AI chat history: sessions are saved rooms; resume
    // any of them, start a new one without destroying the
    // rest. Removing every pin deletes that session only.
    {
        let w = weak.clone();
        ui.on_open_history(move || {
            if let Some(ui) = w.upgrade() {
                refresh_sessions(&ui);
                ui.set_screen(3);
            }
        });
    }
    {
        let w = weak.clone();
        let s = state.clone();
        ui.on_resume_session(move |code| {
            if let Some(ui) = w.upgrade() {
                let dir = default_data_dir();
                match load_room(&dir, code.as_str()) {
                    Ok(Some(loaded)) => {
                        let live = load_live_state(&dir, &loaded.code);
                        load_room_into_ui(w.clone(), s.clone(), loaded, live);
                    }
                    _ => ui.set_toast("That session could not be opened.".into()),
                }
            }
        });
    }
    {
        let w = weak.clone();
        let s = state.clone();
        ui.on_start_new_session(move || {
            if let Some(ui) = w.upgrade() {
                // Fresh session: current room stays saved and
                // resumable in history; names stay filled (they
                // are the people, not the pins); next share
                // generates a brand-new room and live link.
                {
                    let mut st = s.lock().unwrap();
                    st.room = None;
                    st.live = None;
                    st.live_etag = None;
                    st.sync_gen += 1;
                    st.pin = None;
                }
                ui.set_room_banner("".into());
                ui.set_share_link("".into());
                ui.set_share_error("".into());
                ui.set_share_missing("".into());
                ui.set_share_just_succeeded(false);
                ui.set_quest_title("".into());
                ui.set_quest_details("".into());
                ui.set_location_label("".into());
                ui.set_has_pin(false);
                ui.set_pin_visible(false);
                ui.set_selected_preset(-1);
                // v0.3.30: a new session starts with an empty
                // search pill (Ramus 0.3.29: text persisted).
                clear_search(&ui, &s);
                set_sent_quests(&ui, &None);
                set_pin_ui(&ui, &s.lock().unwrap());
                ui.set_sheet_expanded(false);
                ui.set_screen(2);
                ui.set_toast("New session. Drop a pin to begin.".into());
            }
        });
    }

    // --- v0.3.36 delete a session from HISTORY (trash) ---
    // Confirmation popup in the UI asks first (link expiry
    // warning, same as last-pin delete). Delete removes the
    // session locally AND deletes its live server room so
    // the link expires for everyone; offline deletes queue
    // and retry. Deleting the CURRENT session resets to a
    // fresh state; other sessions are untouched. Stays on
    // HISTORY so bulk-deleting is trash, confirm, trash,
    // confirm — no navigation friction.
    {
        let w = weak.clone();
        let s = state.clone();
        ui.on_delete_session(move |code| {
            if let Some(ui) = w.upgrade() {
                let dir = default_data_dir();
                let (is_current, current_live) = {
                    let st = s.lock().unwrap();
                    (
                        st.room.as_ref().map(|r| r.code.as_str()) == Some(code.as_str()),
                        st.live.clone(),
                    )
                };
                let file_live = delete_session_files(&dir, code.as_str());
                let live = if is_current { current_live.or(file_live) } else { file_live };
                if let Some(live) = live {
                    if live.version > 0 {
                        queue_pending_delete(&live);
                        retry_pending_deletes();
                    }
                }
                if is_current {
                    {
                        let mut st = s.lock().unwrap();
                        st.room = None;
                        st.live = None;
                        st.live_etag = None;
                        st.sync_gen += 1;
                        st.pin = None;
                        st.pending_pin_active = false;
                        st.pending_pin_gen += 1;
                    }
                    ui.set_room_banner("".into());
                    ui.set_share_link("".into());
                    ui.set_share_error("".into());
                    ui.set_share_missing("".into());
                    ui.set_share_just_succeeded(false);
                    ui.set_quest_title("".into());
                    ui.set_quest_details("".into());
                    ui.set_location_label("".into());
                    ui.set_has_pin(false);
                    ui.set_pin_visible(false);
                    ui.set_selected_preset(-1);
                    clear_search(&ui, &s);
                    set_sent_quests(&ui, &None);
                    set_pin_ui(&ui, &s.lock().unwrap());
                }
                refresh_sessions(&ui);
                ui.set_toast("Session deleted. Its link has expired.".into());
            }
        });
    }

    // --- v0.3.29 day/night map toggle (three-dots menu) ---
    {
        let w = weak.clone();
        let s = state.clone();
        ui.on_toggle_map_theme(move || {
            if let Some(ui) = w.upgrade() {
                let theme = {
                    let mut st = s.lock().unwrap();
                    st.theme = st.theme.toggled();
                    st.theme
                };
                save_map_theme(theme);
                ui.set_map_night(theme == MapTheme::Night);
                crate::maplibre::set_theme(theme == MapTheme::Night);
                ui.set_menu_open(false);
                eprintln!("[tile] map theme -> {}", theme.name());
                refresh_tiles(w.clone(), s.clone());
            }
        });
    }

    // --- photo ---
    {
        let w = weak.clone();
        ui.on_pick_photo(move || {
            if let Some(ui) = w.upgrade() {
                ui.set_toast("Photo picker: enter a photo path below - the gallery picker arrives in the next update.".into());
            }
        });
    }

    // v0.3.12: register the native BACK fallback (vendored
    // backend, see vendor/i-slint-backend-android-activity/
    // QUEST-DROP-PATCH.md change 2). The backend calls it when
    // Slint reports Back unhandled — which is every Back press
    // made while NOTHING has focus, because Slint routes Key.Back
    // only to a focused item's ancestors (Ramus 0.3.11, session
    // 0af71aab: BACK exited the app twice with the sheet expanded
    // and no field ever tapped). The fallback just invokes the
    // Slint handle-back callback, which owns the one BACK
    // decision (collapse sheet -> go home -> false on the start
    // screen, so the activity finishes normally). Android-only:
    // the vendored crate does not exist on desktop.
    #[cfg(target_os = "android")]
    {
        let w = weak.clone();
        i_slint_backend_android_activity::set_back_fallback(Box::new(move || {
            w.upgrade().map(|ui| ui.invoke_handle_back()).unwrap_or(false)
        }));
    }

    // v0.3.33: OS-level multi-touch hook (vendored backend
    // change 4). The backend calls this BEFORE dispatching
    // each touch to Slint, with the MotionEvent pointer
    // count. The moment a second finger exists, every pin
    // path is poisoned synchronously under the state lock —
    // so no later release, however Slint routes it, can drop
    // or commit a pin. UI restoration (label/pin/toast) is
    // queued to the event loop; the state gate is already
    // in force before that runs.
    #[cfg(target_os = "android")]
    {
        let w = weak.clone();
        let s = state.clone();
        i_slint_backend_android_activity::set_multitouch_hook(Box::new(
            move |action: u8,
                  pointers: usize,
                  action_index: usize,
                  coords: [(i32, f32, f32); 2],
                  surface_w: f32,
                  surface_h: f32| {
                // v0.3.35: forward the REAL multi-touch
                // sequence to MapLibre's native pinch
                // detector (change 5). The v0.3.34 pinch
                // path flooded animateCamera(zoomBy, 0) per
                // Slint scale update and crashed on Yaro's
                // phone while zooming. Only sequences whose
                // first finger landed on the map forward;
                // Java sanitizes the event stream further.
                let frac = |v: f32, total: f32| -> f32 {
                    if v.is_finite() && total.is_finite() && total > 0.0 {
                        (v / total).clamp(0.0, 1.0)
                    } else {
                        0.5
                    }
                };
                let (fx0, fy0) = (frac(coords[0].1, surface_w), frac(coords[0].2, surface_h));
                let (fx1, fy1) = (frac(coords[1].1, surface_w), frac(coords[1].2, surface_h));
                let idx = action_index.min(1) as i32;
                let (restored_label, forward) = {
                    let mut st = s.lock().unwrap();
                    let mut forward: Option<(i32, i32, i32)> = None;
                    let label = match action {
                        // Additional finger down: pinch truth.
                        1 => {
                            if crate::maplibre::active()
                                && (st.map_gesture_active || st.maplibre_multi_forwarding)
                            {
                                st.maplibre_multi_forwarding = true;
                                forward = Some((5, idx, pointers.min(2) as i32));
                            }
                            poison_pin_for_multitouch(&mut st)
                        }
                        // Move with 2+ pointers.
                        5 => {
                            if st.maplibre_multi_forwarding {
                                forward = Some((2, 0, pointers.min(2) as i32));
                            }
                            if pointers >= 2 {
                                poison_pin_for_multitouch(&mut st)
                            } else {
                                None
                            }
                        }
                        // One of several lifts.
                        2 => {
                            if st.maplibre_multi_forwarding {
                                forward = Some((6, idx, pointers.min(2) as i32));
                            }
                            st.last_multi_touch_at =
                                Some(std::time::Instant::now());
                            None
                        }
                        // Last finger up / cancel.
                        3 | 4 => {
                            if st.maplibre_multi_forwarding {
                                forward = Some((
                                    if action == 3 { 1 } else { 3 },
                                    0,
                                    1,
                                ));
                                st.maplibre_multi_forwarding = false;
                            }
                            if st.multi_touch_active {
                                st.last_multi_touch_at =
                                    Some(std::time::Instant::now());
                            }
                            st.multi_touch_active = false;
                            None
                        }
                        // Fresh first finger: single touch.
                        _ => {
                            st.multi_touch_active = false;
                            st.maplibre_multi_forwarding = false;
                            None
                        }
                    };
                    (label, forward)
                };
                if let Some((masked, aidx, count)) = forward {
                    crate::maplibre::forward_multi_touch(
                        masked, aidx, fx0, fy0, fx1, fy1, count,
                    );
                }
                if let Some(label) = restored_label {
                    let w2 = w.clone();
                    let s2 = s.clone();
                    let _ = slint::invoke_from_event_loop(move || {
                        if let Some(ui) = w2.upgrade() {
                            ui.set_location_label(label.into());
                            if ui.get_toast() == "Pin dropped." {
                                ui.set_toast("".into());
                            }
                            ui.set_map_zoom_drag_armed(false);
                            ui.set_map_zoom_drag_active(false);
                            set_pin_ui(&ui, &s2.lock().unwrap());
                        }
                    });
                }
            },
        ));
    }

    // v0.3.25: a share link that launched the app loads its
    // room now; the poll catches links tapped while running
    // (singleTop onNewIntent -> setIntent -> changed data URI).
    check_incoming_link(weak.clone(), state.clone());
    {
        let w = weak.clone();
        let s = state.clone();
        let timer = slint::Timer::default();
        timer.start(
            slint::TimerMode::Repeated,
            std::time::Duration::from_millis(500),
            move || check_incoming_link(w.clone(), s.clone()),
        );
        // Leak: the timer must live as long as the event loop.
        std::mem::forget(timer);
    }
    // v0.3.28: live poll every 15s while a live room is open
    // (ETag, so unchanged is a cheap 304), plus retry of any
    // queued offline server deletes. No loading UI, ever.
    retry_pending_deletes();
    {
        let w = weak.clone();
        let s = state.clone();
        let timer = slint::Timer::default();
        timer.start(
            slint::TimerMode::Repeated,
            std::time::Duration::from_secs(15),
            move || {
                retry_pending_deletes();
                spawn_sync_fetch(w.clone(), s.clone());
            },
        );
        std::mem::forget(timer);
    }
    // v0.3.25: watch for window size / scale changes (first
    // sizing on Android, rotation, fold/unfold, desktop resize)
    // and re-tile at the new geometry + label scale.
    // Before this, geometry was only recomputed when something
    // else happened to refresh.
    {
        let w = weak.clone();
        let s = state.clone();
        let last = std::rc::Rc::new(std::cell::RefCell::new((0.0f32, 0.0f32, 0.0f32)));
        let timer = slint::Timer::default();
        timer.start(
            slint::TimerMode::Repeated,
            std::time::Duration::from_millis(250),
            move || {
                let Some(ui) = w.upgrade() else { return };
                let (win_w, win_h) = logical_window_size(&ui);
                let scale = ui.window().scale_factor();
                let mut last = last.borrow_mut();
                if win_w >= 100.0
                    && ((win_w - last.0).abs() > 1.0
                        || (win_h - last.1).abs() > 1.0
                        || (scale - last.2).abs() > 0.01)
                {
                    *last = (win_w, win_h, scale);
                    drop(last);
                    refresh_tiles(w.clone(), s.clone());
                    if let Some(ui) = w.upgrade() {
                        set_pin_ui(&ui, &s.lock().unwrap());
                    }
                }
            },
        );
        std::mem::forget(timer);
    }

    // v0.3.34: MapLibre camera poll — sync centre/zoom into
    // state (search, share, last-view persistence) and push
    // the restored last view + theme into the engine once
    // it reports ready.
    if crate::maplibre::active() {
        let w = weak.clone();
        let s = state.clone();
        let pushed = std::rc::Rc::new(std::cell::Cell::new(false));
        let timer = slint::Timer::default();
        timer.start(
            slint::TimerMode::Repeated,
            std::time::Duration::from_millis(250),
            move || {
                // v0.3.35: MapLibre init/style failure on a
                // real device degrades to the CPU vector
                // renderer instead of a blank/crash loop.
                if crate::maplibre::active() && crate::maplibre::check_failed() {
                    crate::maplibre::disable();
                    if let Some(ui) = w.upgrade() {
                        ui.set_maplibre_active(false);
                        ui.set_toast("Map engine unavailable. Using the built-in map.".into());
                    }
                    refresh_tiles(w.clone(), s.clone());
                    return;
                }
                let Some((lat, lon, zoom)) = crate::maplibre::camera() else {
                    return;
                };
                if !pushed.get() {
                    pushed.set(true);
                    let (clat, clon, cz, night) = {
                        let st = s.lock().unwrap();
                        (st.centre_lat, st.centre_lon, st.zoom,
                         st.theme == MapTheme::Night)
                    };
                    crate::maplibre::set_theme(night);
                    crate::maplibre::move_to(clat, clon, cz as f64);
                    if let Some(ui) = w.upgrade() {
                        set_pin_ui(&ui, &s.lock().unwrap());
                    }
                    return;
                }
                let mut st = s.lock().unwrap();
                let moved = (st.centre_lat - lat).abs() > 1e-7
                    || (st.centre_lon - lon).abs() > 1e-7
                    || (st.zoom as f64 - zoom).abs() > 0.01;
                if moved && !st.map_gesture_active {
                    st.centre_lat = lat;
                    st.centre_lon = lon;
                    st.zoom = zoom.round().clamp(3.0, 19.0) as u8;
                    st.pinch_last_zoom = st.zoom;
                    if st.last_view_saved_at.elapsed().as_secs() >= 2 {
                        st.last_view_saved_at = std::time::Instant::now();
                        let (la, lo, z) = (lat, lon, st.zoom);
                        std::thread::spawn(move || save_last_view(la, lo, z));
                    }
                }
            },
        );
        std::mem::forget(timer);
    }

    ui.run().expect("run AppWindow");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::latlon_from_map_fraction_rows;
    use crate::tiles::tile_grid_sized;
    use crate::models::{Mission, QuestType, Reward, Room};

    fn room_with_two() -> Room {
        let mut room = Room::new("DROP-AAAA-AAAA-AAAA".into(), "Lucia".into(), "Jay".into());
        room.missions.push(Mission::new(
            "Coffee".into(),
            "".into(),
            QuestType::Food,
            Reward::One,
            None,
            None,
            None,
        ));
        room.missions.push(Mission::new(
            "Date night".into(),
            "".into(),
            QuestType::Dates,
            Reward::Three,
            None,
            None,
            None,
        ));
        room
    }

    #[test]
    fn last_pin_delete_prompts_only_for_the_final_pin() {
        // v0.3.30: only deleting the final pinned quest asks
        // for confirmation; non-last and pin-less never do.
        let share = |existing: Option<Room>, title: &str| {
            build_shared_room(
                "Lucia", "Jay", title, "details", QuestType::Gifts, Reward::Two,
                Some("Miami Beach".into()), Some((25.79, -80.13)), "", existing,
            )
            .expect("share builds")
        };
        let room = share(None, "Flowers");
        let only = room.missions[0].id.clone();
        assert!(is_last_pin_delete(&room, &only));
        assert!(!is_last_pin_delete(&room, "no-such-id"));
        let room = share(Some(room), "Coffee");
        for m in &room.missions {
            assert!(!is_last_pin_delete(&room, &m.id), "two pins: no prompt");
        }
    }

    #[test]
    fn multi_pin_room_lifecycle_reset_only_when_every_pin_removed() {
        // v0.3.27 Yaro's model: pins are retained, add another
        // and another, the link stays the SAME room while pins
        // exist, and a new link is generated ONLY when the
        // creator removes every single pin.
        let share = |existing: Option<Room>, title: &str, lat: f64, lon: f64| {
            build_shared_room(
                "Lucia", "Jay", title, "details", QuestType::Gifts, Reward::Two,
                Some("Miami Beach".into()), Some((lat, lon)), "", existing,
            )
            .expect("share builds")
        };
        // Add 3 pins one at a time: all retained, one identity.
        let room = share(None, "Flowers", 25.79, -80.13);
        let code = room.code.clone();
        let room = share(Some(room), "Coffee", 25.80, -80.12);
        let room = share(Some(room), "Dinner", 25.81, -80.11);
        assert_eq!(room.code, code, "same room while pins are added");
        assert_eq!(room.missions.len(), 3);
        // The shared payload carries ALL pins.
        let decoded = decode_share_link(&encode_share_link(&room)).expect("link decodes");
        assert_eq!(decoded.code, code);
        assert_eq!(decoded.missions.len(), 3);
        assert!(decoded.missions.iter().all(|m| m.has_pin()));
        // Remove 2: still the same room/link identity.
        let mut state = SharedState::default();
        state.room = Some(room);
        let ids: Vec<String> = state.room.as_ref().unwrap().missions.iter().map(|m| m.id.clone()).collect();
        assert_eq!(delete_quest_from_state(&mut state, &ids[0]), DeleteOutcome::Removed { remaining: 2 });
        assert_eq!(state.room.as_ref().unwrap().code, code);
        assert_eq!(delete_quest_from_state(&mut state, &ids[1]), DeleteOutcome::Removed { remaining: 1 });
        assert_eq!(state.room.as_ref().unwrap().code, code);
        // Remove the last pin: full reset, room gone.
        assert_eq!(delete_quest_from_state(&mut state, &ids[2]), DeleteOutcome::Reset);
        assert!(state.room.is_none());
        assert!(state.pin.is_none());
        // The NEXT share is a brand-new room/link.
        let fresh = share(state.room.clone(), "Walk", 25.82, -80.10);
        assert_ne!(fresh.code, code, "new link only after every pin removed");
        assert_eq!(fresh.missions.len(), 1);
    }

    #[test]
    fn collapsed_sheet_summary_lines() {
        // v0.3.0 bottom sheet: the collapsed summary shows the pin
        // state on line 1 and the quest (or the form hint) on line 2.
        assert_eq!(
            sheet_summary(false, "", ""),
            (
                "Tap the map to drop a pin".to_string(),
                "New Quest - names, quest, and sharing live here".to_string()
            )
        );
        assert_eq!(
            sheet_summary(true, "", ""),
            (
                "Pinned location".to_string(),
                "New Quest - names, quest, and sharing live here".to_string()
            )
        );
        assert_eq!(
            sheet_summary(true, "Miami Beach", "Buy her flowers"),
            (
                "Pinned: Miami Beach".to_string(),
                "Buy her flowers".to_string()
            )
        );
        // A quest title with no pin yet still shows the title.
        assert_eq!(
            sheet_summary(false, "", "Get her coffee").0,
            "Tap the map to drop a pin".to_string()
        );
        assert_eq!(
            sheet_summary(false, "", "Get her coffee").1,
            "Get her coffee".to_string()
        );
    }

    #[test]
    fn short_details_shows_the_description_on_the_card() {
        // v0.3.1: the description was saved but never displayed.
        // Short text passes through whole; long text is capped at
        // 140 chars with an ellipsis, never silently dropped.
        assert_eq!(short_details(""), "");
        assert_eq!(short_details("Pick up a bouquet."), "Pick up a bouquet.");
        assert_eq!(short_details("  padded  "), "padded");
        let long = "x".repeat(200);
        let short = short_details(&long);
        assert_eq!(short.chars().count(), 140);
        assert!(short.ends_with("..."));
        let exact = "y".repeat(140);
        assert_eq!(short_details(&exact), exact, "140 chars is shown whole");
    }

    #[test]
    fn share_toast_shows_validation_on_every_attempt() {
        // Bug 4: a share tap with no pin must say so, not stay silent.
        // v0.3.6: the messages are specific per missing field.
        assert_eq!(
            share_toast_for("Lucia", "Jay", "Coffee", None),
            "Drop a pin on the map to share."
        );
        assert_eq!(
            share_toast_for("Lucia", "Jay", "", Some((25.79, -80.13))),
            "Add a quest to share."
        );
        assert_eq!(
            share_toast_for("Lucia", "Jay", "Coffee", Some((25.79, -80.13))),
            "Quest saved and link copied. Send it to your partner."
        );
    }

    #[test]
    fn share_succeeds_with_all_fields_filled_at_zoom_18() {
        // v0.3.6 regression test for the 0.3.5 Ramus failure:
        // fill YOUR NAME and PARTNER'S NAME, tap the Flowers
        // preset ("Buy her flowers"), drop a pin by tapping the
        // map at zoom 18, tap SHARE QUEST — it MUST succeed.
        // The pin comes from a real tap fraction through the
        // row-aware math, exactly as the UI computes it.
        let rows = rows_for_height(900.0, 160.0);
        let (pin_lat, pin_lon) = latlon_from_map_fraction_rows(
            DEFAULT_LAT, DEFAULT_LON, 18, rows, 0.5, 0.4,
        );
        let room = build_shared_room(
            "Test Sender",
            "Test Partner",
            "Buy her flowers",
            "A bouquet of roses",
            QuestType::Gifts,
            Reward::Two,
            Some("Simon's Sportswear, 225, Lincoln Road".to_string()),
            Some((pin_lat, pin_lon)),
            "",
            None,
        );
        let room = room.expect("share with all fields filled at zoom 18 must succeed");
        assert_eq!(room.missions.len(), 1);
        assert_eq!(room.missions[0].title, "Buy her flowers");
        assert!(room.missions[0].lat.is_some() && room.missions[0].lon.is_some());
        assert!(room.code.starts_with("DROP-"), "pairing code must be DROP- format");
    }

    #[test]
    fn share_names_the_missing_partner_field() {
        // v0.3.6: the ACTUAL 0.3.5 state — a focus-scroll
        // mis-tap put the partner's text into the sender field,
        // so PARTNER'S NAME was empty at tap time. The validator
        // must name "partner", not a generic error.
        let rows = rows_for_height(900.0, 160.0);
        let (pin_lat, pin_lon) = latlon_from_map_fraction_rows(
            DEFAULT_LAT, DEFAULT_LON, 15, rows, 0.5, 0.5,
        );
        let err = build_shared_room(
            "Test SendergTest Partner",
            "",
            "Buy her flowers",
            "",
            QuestType::Gifts,
            Reward::Two,
            None,
            Some((pin_lat, pin_lon)),
            "",
            None,
        )
        .expect_err("share with an empty partner name must fail");
        assert_eq!(err, vec!["partner"]);
        assert_eq!(missing_field_message(err[0]), "Add your partner's name to share.");
    }

    #[test]
    fn zoom_transition_scale_is_two_per_step_from_start() {
        // v0.3.6: the animated zoom scales the current tiles by
        // 2x per zoom step, measured from the zoom the animation
        // STARTED at — a second step mid-animation compounds
        // from the start, never from the scaled layer.
        assert_eq!(zoom_transition_scale(15, 16), 2.0);
        assert_eq!(zoom_transition_scale(15, 17), 4.0);
        assert_eq!(zoom_transition_scale(16, 15), 0.5);
        assert_eq!(zoom_transition_scale(15, 15), 1.0);
        assert_eq!(zoom_transition_scale(14, 18), 16.0);
    }

    #[test]
    fn double_tap_second_tap_zooms_instead_of_dropping_a_second_pin() {
        // v0.3.8: the top bar's + / - buttons are gone, so
        // double-tap is a zoom path. A second tap within 400ms
        // at (nearly) the same spot is a double-tap — the pin
        // from the first tap is already there, so the second
        // tap must zoom, not re-drop. A tap elsewhere, or a
        // late tap, is a fresh single tap (new pin).
        let now = std::time::Instant::now();
        let last = Some((now, 0.5, 0.4));
        assert!(is_double_tap(last, 150, 0.5, 0.4), "same spot, 150ms");
        assert!(is_double_tap(last, 399, 0.51, 0.41), "nearby, just inside the window");
        assert!(!is_double_tap(last, 400, 0.5, 0.4), "400ms is not a double-tap");
        assert!(!is_double_tap(last, 150, 0.7, 0.4), "same time, different spot = new pin");
        assert!(!is_double_tap(last, 150, 0.5, 0.6), "same time, different row = new pin");
        assert!(!is_double_tap(None, 150, 0.5, 0.4), "no previous drop = first tap");
    }

    #[test]
    fn top_search_suggestion_pins_and_recentres_the_map() {
        // v0.3.8: the top search bar replaces the in-sheet
        // search — same backend (apply_place_to_state), so a
        // suggestion tap must pin that place AND move the map
        // centre onto it, exactly as the old sheet search did.
        // (The UI wiring — one Field bound to location-query,
        // one suggestion list under the top bar — is asserted
        // by the build script's static checks.)
        let mut state = SharedState::default();
        let place = crate::map::Place {
            display_name: "Miami, Miami-Dade County, Florida, United States".into(),
            lat: "25.7617".into(),
            lon: "-80.1918".into(),
        };
        assert_eq!(apply_place_to_state(&mut state, &place), Some((25.7617, -80.1918)));
        assert_eq!(state.pin, Some((25.7617, -80.1918)));
        assert_eq!((state.centre_lat, state.centre_lon), (25.7617, -80.1918));
        assert!(pin_fraction_for(&state).is_some(), "pin draws at the new centre");
    }

    #[test]
    fn toggle_done_toast_earns_hearts_and_undoes() {
        let mut room = Some(room_with_two());
        let id = room.as_ref().unwrap().missions[1].id.clone();
        let toast = toggle_done_toast(&mut room, &id).unwrap();
        assert_eq!(toast, "Quest done - 3 hearts earned.");
        assert_eq!(room.as_ref().unwrap().hearts_earned(), 3);
        let toast = toggle_done_toast(&mut room, &id).unwrap();
        assert_eq!(toast, "Quest marked not done.");
        assert_eq!(room.as_ref().unwrap().hearts_earned(), 0);
        assert_eq!(toggle_done_toast(&mut room, "no-such-id"), None);
        let mut none: Option<Room> = None;
        assert_eq!(toggle_done_toast(&mut none, &id), None);
    }

    #[test]
    fn search_result_sets_the_pin_not_just_the_label() {
        // v0.2.1 regression: search showed "Pinned: Miami Beach"
        // but the pin was never set, so SHARE failed with
        // "Pick a location first". apply_place_to_state must set
        // centre AND pin, and a place with no coordinates sets none.
        let mut state = SharedState::default();
        assert!(state.pin.is_none());
        let place = crate::map::Place {
            display_name: "Miami Beach, Florida, United States".into(),
            lat: "25.7907".into(),
            lon: "-80.1300".into(),
        };
        assert_eq!(apply_place_to_state(&mut state, &place), Some((25.7907, -80.13)));
        assert_eq!(state.pin, Some((25.7907, -80.13)));
        assert_eq!(state.centre_lat, 25.7907);
        assert!(pin_fraction_for(&state).is_some());
        let bad = crate::map::Place {
            display_name: "Nowhere".into(),
            lat: "not-a-number".into(),
            lon: "also-not".into(),
        };
        let mut state2 = SharedState::default();
        assert_eq!(apply_place_to_state(&mut state2, &bad), None);
        assert!(state2.pin.is_none());
    }

    #[test]
    fn avatar_initial_and_pin_fraction_move_with_pan() {
        // v0.2.2: avatar initial is the sender's first letter,
        // uppercased, on typing and on rejoin; "?" only when empty.
        assert_eq!(avatar_initial_for("Test Sender"), "T");
        assert_eq!(avatar_initial_for("lucia"), "L");
        assert_eq!(avatar_initial_for(""), "?");
        // A pin at the centre draws at (0.5, 0.5); after panning
        // the centre away, the same pin draws off-centre (and the
        // fraction helper, not a fixed centre, is what the UI uses).
        let mut state = SharedState::default();
        state.pin = Some((DEFAULT_LAT, DEFAULT_LON));
        let (fx, fy) = pin_fraction_for(&state).expect("centre pin on screen");
        assert!((fx - 0.5).abs() < 1e-6 && (fy - 0.5).abs() < 1e-6);
        state.centre_lat = DEFAULT_LAT + 0.01;
        let (fx2, fy2) = pin_fraction_for(&state).expect("pin still on screen after a small pan");
        assert!(fy2 > 0.5, "pin should draw below centre after panning north, got {fy2}");
        assert!((fx2 - 0.5).abs() < 1e-6);
    }

    #[test]
    fn tile_cache_stores_returns_and_stays_bounded() {
        // v0.2.3: panning/zooming back must hit the cache instead
        // of re-fetching, and the cache must never grow without
        // bound (a failed tile is never cached — see refresh_tiles).
        let mut state = SharedState::default();
        assert!(cached_tile(&state, 14, 4458, 6715, MapTheme::Night, 15).is_none());
        let tile = blank_tile(MapTheme::Night);
        store_tile(&mut state, 14, 4458, 6715, MapTheme::Night, 15, tile);
        assert!(cached_tile(&state, 14, 4458, 6715, MapTheme::Night, 15).is_some());
        assert!(cached_tile(&state, 15, 4458, 6715, MapTheme::Night, 15).is_none(), "a different zoom is a different tile");
        assert!(cached_tile(&state, 14, 4459, 6715, MapTheme::Night, 15).is_none(), "a different cell is a different tile");
        for x in 0..200u32 {
            store_tile(&mut state, 14, x, 6715, MapTheme::Night, 15, blank_tile(MapTheme::Night));
        }
        assert!(state.tile_cache.len() <= 128, "cache must stay bounded, got {}", state.tile_cache.len());
    }

    #[test]
    fn tile_load_state_never_clears_loading_while_tiles_missing() {
        // v0.3.2 root cause: the 0.3.1 first open cleared
        // map-loading once its 2-attempt retry budget was spent,
        // while the right column was STILL pink — no overlay, no
        // further attempt. The new state machine must keep
        // loading true until every tile lands, and owe a retry
        // whenever a refresh ends with failures.
        let mut load = TileLoadState::default();
        // Simulate the first open: 9 misses, 6 land, 3 fail
        // (the right column, indices 2, 5, 8).
        load.start(&[0, 1, 2, 3, 4, 5, 6, 7, 8]);
        assert!(load.is_loading(), "loading while 9 tiles are missing");
        for i in [0, 1, 3, 4, 6, 7] {
            load.complete(i, true);
        }
        assert!(load.is_loading(), "loading while 3 tiles are still missing");
        for i in [2, 5, 8] {
            load.complete(i, false);
        }
        // All 9 finished, 3 failed: a retry is owed, and
        // refresh_tiles schedules it (setting retry_scheduled,
        // as the real code does) — loading must stay up while
        // that retry is pending.
        assert!(load.needs_retry(), "3 failed tiles owe a retry");
        assert!(load.should_retry(), "budget (12) is not spent yet");
        load.retry_scheduled = true;
        assert!(load.is_loading(), "loading must stay up while a retry is scheduled");
        // The retry refresh starts: the 3 failed tiles are
        // missing again, loading stays true.
        load.start(&[2, 5, 8]);
        assert!(load.is_loading());
        assert!(!load.needs_retry(), "a refresh in flight owes no retry yet");
        for i in [2, 5, 8] {
            load.complete(i, true);
        }
        assert!(!load.is_loading(), "loading clears only once every tile has landed");
        assert!(!load.needs_retry());
    }

    #[test]
    fn tile_load_state_stops_retrying_after_budget() {
        // A permanently failing tile must not retry forever:
        // after 12 attempts the budget is spent and loading
        // clears (the blank grid remains, and a pan/zoom/open
        // re-refreshes). The budget resets on a new start only
        // when the caller resets `attempts` (pan/zoom/open).
        let mut load = TileLoadState::default();
        load.start(&[2]);
        load.complete(2, false);
        assert!(load.should_retry());
        load.attempts = TILE_RETRY_BUDGET;
        assert!(!load.should_retry(), "budget spent: no more auto-retries");
        assert!(load.needs_retry(), "a retry is still owed, just not automatic");
        // A fresh refresh replaces the pending set wholesale,
        // so a stale completion can never clear the new one.
        load.start(&[0, 1, 2]);
        assert_eq!(load.pending.len(), 3);
        assert!(load.failed.is_empty(), "a new start clears the old failures");
        assert!(!load.retry_scheduled);
    }

    #[test]
    fn tile_load_state_reports_failure_after_budget_not_before() {
        // v0.3.3: after the budget is spent with tiles still
        // missing, the UI must show the failure state ("tap to
        // retry") instead of spinning "Loading map..." forever.
        // Before the budget is spent it must NOT report failed.
        let mut load = TileLoadState::default();
        load.start(&[2, 5, 8]);
        for i in [2, 5, 8] {
            load.complete(i, false);
        }
        assert!(load.needs_retry());
        assert!(!load.is_failed(), "budget not spent yet: still loading/retrying, not failed");
        assert_eq!(load.failed_indices(), vec![2, 5, 8]);
        load.attempts = TILE_RETRY_BUDGET;
        assert!(load.is_failed(), "budget spent with failures: load has failed");
        assert!(!load.is_loading(), "a failed load no longer shows the loading overlay");
        // All tiles landing clears the failure.
        load.start(&[2, 5, 8]);
        assert!(!load.is_failed(), "a fresh refresh clears the failure state");
        for i in [2, 5, 8] {
            load.complete(i, true);
        }
        assert!(!load.is_failed());
        assert!(!load.needs_retry());
    }

    #[test]
    fn sheet_summary_elides_long_pinned_line() {
        // v0.3.2: the collapsed "Pinned:" line truncated mid-word
        // at the right edge ("Pinned: 1026, 18th Street, Miami
        // Beach, Miami-[") with no "...". A full reverse-geocoded
        // address must elide cleanly.
        let long = "1026, 18th Street, Miami Beach, Miami-Dade County, Florida, 33139, United States";
        let (line1, _) = sheet_summary(true, long, "");
        assert!(line1.ends_with("..."), "long pinned line must end with ..., got {line1}");
        assert!(line1.chars().count() <= 56, "pinned line must fit, got {}", line1.chars().count());
        assert!(line1.starts_with("Pinned: 1026"), "elision keeps the start, got {line1}");
        // Short labels pass through whole, no spurious "...".
        let (short, _) = sheet_summary(true, "Miami Beach", "");
        assert_eq!(short, "Pinned: Miami Beach");
        assert_eq!(elide_text("", 56), "");
        assert_eq!(elide_text("abc", 56), "abc");
    }

    #[test]
    fn tile_px_for_window_falls_back_when_window_not_yet_sized() {
        // v0.3.7 root cause of the 0.3.6 blank map: on Android
        // the window is 0x0 when android_main runs (before
        // ui.run()), so a naive window-width/3 is 0 -> clamped
        // to 1px, and refresh_tiles never rewrote map-tile-px
        // — every tile rendered 1x1px, invisible, while the
        // fetches "succeeded". An unsized window must fall back
        // to the 480px-phone default (160px), never 1px.
        assert_eq!(tile_px_for_window(0.0), 160.0, "0-width window must fall back to 160px, not 1px");
        assert_eq!(tile_px_for_window(50.0), 160.0, "a 50px window is not sized yet either");
        assert_eq!(tile_px_for_window(99.0), 160.0);
        assert_eq!(tile_px_for_window(480.0), 160.0, "480px phone -> 160px tiles");
        // v0.3.25: capped at 176 — wide screens show MORE tiles
        // instead of stretching three across the display.
        assert_eq!(tile_px_for_window(1080.0), 176.0, "wide window -> capped 176px tiles");
        assert_eq!(tile_px_for_window(720.0), 176.0);
        assert_eq!(tile_px_for_window(411.0), 137.0, "typical phone unchanged");
        assert_eq!(tile_px_for_window(320.0), 112.0, "small phone floor");
    }

    #[test]
    fn tile_model_geometry_uses_the_same_tile_px_as_the_property() {
        // v0.3.7: the second half of the 0.3.6 regression — the
        // model x/y positions were built from the live tile_px
        // while the Slint Image width/height bound to the stale
        // map-tile-px property (1px on Android). The model
        // geometry MUST use one tile_px, and refresh_tiles must
        // write that same value to map-tile-px (asserted by the
        // build script: `set_map_tile_px(tile_px)` inside
        // refresh_tiles). v0.3.15: the model is now the CENTRED
        // grid — 4 columns, centre tile at (col 2, row rows/2),
        // whose top-left is (centre_tile_x, centre_tile_y).
        // This test pins the model side: 8 cells (4 cols x 2
        // rows) at 160px with the centre tile at (320, 160)
        // sit square, adjacent, no gaps, no overlap.
        let blank = blank_tile(MapTheme::Night).to_slint_image();
        let model = build_tile_model(vec![blank; 8], 160.0, 2, 4, 320.0, 160.0);
        assert_eq!(model.row_count(), 8);
        let expected = [
            (0.0, 0.0), (160.0, 0.0), (320.0, 0.0), (480.0, 0.0),
            (0.0, 160.0), (160.0, 160.0), (320.0, 160.0), (480.0, 160.0),
        ];
        for (i, (x, y)) in expected.iter().enumerate() {
            let tile = model.row_data(i).expect("model must have a row per cell");
            assert_eq!((tile.x, tile.y), (*x, *y), "cell {i} must sit at ({x}, {y})");
        }
        // The centred grid and the 3-column grid agree on the
        // centre tile, so the seam guarantees still hold.
        let centred = crate::tiles::tile_grid_centred(DEFAULT_LAT, DEFAULT_LON, DEFAULT_ZOOM, 8);
        let sized = tile_grid_sized(DEFAULT_LAT, DEFAULT_LON, DEFAULT_ZOOM, 8);
        assert_eq!(centred[(8 / 2) * 4 + 2], sized[(8 / 2) * 3 + 1]);
    }

    #[test]
    fn pin_latlon_round_trips_through_share_and_rejoin_unchanged() {
        // v0.3.15: the Ramus 0.3.14 pin mismatch — at drop the
        // pin rendered next to NW 29th/30th Street while its
        // label said "318, Northwest 10th Street", and after
        // rejoin it rendered next to Moore Park / NW 34th
        // Street. The tap's lat/lon must be the lat/lon of the
        // street the pin visibly sits on, and rejoin must
        // restore the SAME spot: drop a pin by tapping the map
        // (centred math), share it, serialise the room, load
        // it back, restore — the pin lat/lon must be identical
        // at every step, and after restore it must draw at the
        // same fraction it was dropped at.
        let mut st = SharedState::default();
        // Tap at (0.3, 0.4) of the map rectangle.
        let (lat, lon) = latlon_from_map_fraction_centred_sized(
            st.centre_lat, st.centre_lon, st.zoom,
            st.map_visible_width_tiles as f64,
            st.map_visible_height_tiles as f64, 0.3, 0.4,
        );
        st.pin = Some((lat, lon));
        let (fx0, fy0) = pin_fraction_for(&st).expect("dropped pin is on screen");
        assert!((fx0 - 0.3).abs() < 1e-6 && (fy0 - 0.4).abs() < 1e-6, "pin must draw at its tap spot, got ({fx0}, {fy0})");
        // Share it: the room stores exactly this lat/lon.
        let room = build_shared_room(
            "Test Sender", "Test Partner", "Buy her flowers", "",
            QuestType::Gifts, Reward::Two,
            Some("318, Northwest 10th Street".to_string()),
            st.pin, "", None,
        )
        .expect("share with a pin must succeed");
        let m = &room.missions[0];
        assert_eq!((m.lat, m.lon), (Some(lat), Some(lon)));
        // Serialise + load back (what storage does), restore.
        let json = serde_json::to_string(&room).unwrap();
        let back: Room = serde_json::from_str(&json).unwrap();
        let mut st2 = SharedState::default();
        let label = restore_room_pin_state(&mut st2, &back);
        assert_eq!(label.as_deref(), Some("318, Northwest 10th Street"));
        assert_eq!(st2.pin, Some((lat, lon)), "rejoin must restore the exact pin lat/lon");
        assert_eq!((st2.centre_lat, st2.centre_lon), (lat, lon), "rejoin recentres on the pin");
        let (fx1, fy1) = pin_fraction_for(&st2).expect("restored pin is on screen");
        assert!((fx1 - 0.5).abs() < 1e-6 && (fy1 - 0.5).abs() < 1e-6, "restored pin draws at the screen centre it was recentred on, got ({fx1}, {fy1})");
        // And the rendered position matches the label coords:
        // the pin's lat/lon, converted back through the tile
        // grid, sits in the same tile the label names — the
        // fraction round-trips through the centred grid.
        let (fx2, fy2) = map_fraction_from_latlon_centred_sized(
            st2.centre_lat, st2.centre_lon, st2.zoom,
            st2.map_visible_width_tiles as f64,
            st2.map_visible_height_tiles as f64, lat, lon,
        )
        .expect("pin at centre is on screen");
        assert!((fx2 - 0.5).abs() < 1e-6 && (fy2 - 0.5).abs() < 1e-6);
    }

    #[test]
    fn centre_for_grid_reads_under_one_lock() {
        // v0.3.16 regression test for the 0.3.15 launch ANR:
        // refresh_tiles used to pass three separate
        // `state.lock().unwrap()` calls as arguments to
        // grid_centre_fraction; the MutexGuard temporaries live
        // until the end of the call expression, so the main
        // thread deadlocked on itself before the first [tile]
        // log and the app never reached ui.run() (Android ANR
        // "no focused window", desktop hang with zero output).
        // centre_for_grid must read the centre under ONE lock
        // and return the live values — calling it must return,
        // never block. (A test written with the old triple-lock
        // pattern would hang the test runner the same way.)
        let state = Mutex::new(SharedState::default());
        let (lat, lon, zoom) = centre_for_grid(&state);
        assert_eq!((lat, lon, zoom), (DEFAULT_LAT, DEFAULT_LON, DEFAULT_ZOOM));
        {
            let mut s = state.lock().unwrap();
            s.centre_lat = 25.8050;
            s.centre_lon = -80.1800;
            s.zoom = 17;
        }
        assert_eq!(centre_for_grid(&state), (25.8050, -80.1800, 17));
    }

    #[test]
    fn logical_size_divides_physical_by_scale_factor() {
        // v0.3.17: Window::size() is physical; the layout is
        // logical. The Ramus device is 720x1616 physical at
        // scale ~1.69, so its logical size is ~426x956.
        let (w, h) = logical_size_from_physical(720.0, 1616.0, 1.69);
        assert!((w - 426.0).abs() < 1.0, "logical width, got {w}");
        assert!((h - 956.0).abs() < 1.0, "logical height, got {h}");
        // Desktop (scale 1.0): physical == logical, unchanged.
        assert_eq!(logical_size_from_physical(480.0, 900.0, 1.0), (480.0, 900.0));
        // Degenerate scale (window not yet created): fall back
        // to 1.0 instead of dividing by zero.
        assert_eq!(logical_size_from_physical(720.0, 1616.0, 0.0), (720.0, 1616.0));
        assert_eq!(logical_size_from_physical(720.0, 1616.0, -1.0), (720.0, 1616.0));
    }

    #[test]
    fn ramus_grid_centre_is_the_screen_centre() {
        // v0.3.17 regression test for the 0.3.16 pin/label bias:
        // with the PHYSICAL size (720x1616) refresh_tiles
        // computed tile_px = 240 and put the grid centre at
        // logical (360, 808) — off the window centre — so every
        // tile rendered 1.69x too big and the content at a tap
        // sat ~1.4 tiles north of the pin math's lat/lon
        // (label ~12 blocks south of the tapped street). With
        // the LOGICAL size the grid must be centred on the
        // window centre, at the tile size the layout uses.
        let (win_w, win_h) = logical_size_from_physical(720.0, 1616.0, 1.69);
        let tile_px = tile_px_for_window(win_w);
        assert!((tile_px - 142.0).abs() < 1.0, "tile_px must be ~142 logical, got {tile_px}");
        assert!(tile_px < 200.0, "tile_px 240 is the physical-size bug, got {tile_px}");
        let rows = rows_for_height(win_h, tile_px);
        assert_eq!(rows, 9);
        let (frac_x, frac_y) = grid_centre_fraction(DEFAULT_LAT, DEFAULT_LON, DEFAULT_ZOOM);
        let centre_tile_x = win_w / 2.0 - frac_x as f32 * tile_px;
        let centre_tile_y = win_h / 2.0 - frac_y as f32 * tile_px;
        // The centre lat/lon renders at the centre tile's
        // fractional offset: exactly the window centre.
        let centre_x = centre_tile_x + frac_x as f32 * tile_px;
        let centre_y = centre_tile_y + frac_y as f32 * tile_px;
        assert!((centre_x - win_w / 2.0).abs() < 0.5, "grid centre x, got {centre_x} for win_w {win_w}");
        assert!((centre_y - win_h / 2.0).abs() < 0.5, "grid centre y, got {centre_y} for win_h {win_h}");
        // And the visible height the pin math uses is the
        // logical height in tiles (same ratio as before — the
        // bug was the RENDER size, not this ratio).
        let visible = win_h / tile_px;
        assert!((visible - 6.73).abs() < 0.05, "visible height tiles, got {visible}");
    }

    #[test]
    fn ramus_pin_round_trips_at_logical_geometry() {
        // v0.3.17: the full chain at the Ramus geometry, with
        // every size derived from the LOGICAL window size (the
        // fix) — a tap at (0.43, 0.56) must store the lat/lon
        // of the street rendered there AND draw back at the
        // same fractions, so the pin sits on its label's
        // street; and after a rejoin (centre = pin) it must
        // draw at exactly (0.5, 0.5). With the physical-size
        // geometry this round-trip still held in Rust (the pin
        // math was self-consistent) while the RENDERED tiles
        // were 1.69x too big — so this test pins the geometry
        // the render uses, not just the math.
        let (win_w, win_h) = logical_size_from_physical(720.0, 1616.0, 1.69);
        let tile_px = tile_px_for_window(win_w);
        let visible = win_h / tile_px;
        let mut st = SharedState::default();
        st.map_visible_height_tiles = visible;
        let (lat, lon) = latlon_from_map_fraction_centred_sized(
            DEFAULT_LAT, DEFAULT_LON, DEFAULT_ZOOM, 3.0, visible as f64, 0.43, 0.56,
        );
        // The stored lat/lon is the Ramus 0.3.16 ground truth:
        // it reverse-geocodes to the golf club / Alton Rd area
        // (~26th St), NOT Española Way (~14th St) — the label
        // the buggy render produced for this tap.
        assert!((lat - 25.7867).abs() < 0.001, "tap lat, got {lat}");
        assert!((lon - (-80.1323)).abs() < 0.001, "tap lon, got {lon}");
        st.pin = Some((lat, lon));
        let (fx, fy) = pin_fraction_for(&st).expect("pin is on screen");
        assert!((fx - 0.43).abs() < 1e-6 && (fy - 0.56).abs() < 1e-6, "pin must draw at its tap spot, got ({fx}, {fy})");
        // Rejoin: centre = pin, pin draws at the centre.
        st.centre_lat = lat;
        st.centre_lon = lon;
        let (fx2, fy2) = pin_fraction_for(&st).expect("restored pin is on screen");
        assert!((fx2 - 0.5).abs() < 1e-6 && (fy2 - 0.5).abs() < 1e-6, "restored pin draws at screen centre, got ({fx2}, {fy2})");
    }

    #[test]
    fn rejoin_round_trip_keeps_done_state() {
        // A room saved with a done quest loads back done, so the
        // progress view survives rejoin-by-code.
        let mut room = room_with_two();
        let id = room.missions[0].id.clone();
        room.toggle_done(&id);
        let json = serde_json::to_string(&room).unwrap();
        let back: Room = serde_json::from_str(&json).unwrap();
        assert_eq!(back.done_count(), 1);
        assert_eq!(back.hearts_earned(), 1);
        assert_eq!(back.progress_text(), "1 of 2 done - 1 hearts earned");
    }

    #[test]
    fn rejoin_restores_pin_from_live_quest() {
        // v0.3.12: rejoining a room with a live pinned quest
        // restores the pin AND recentres the map on it, and the
        // location label comes back too. The 0.3.11 Ramus test
        // could not tell whether rejoin restored pins at all
        // (the only quest had been deleted first), so this pins
        // the behaviour in a unit test.
        let mut room = Room::new("DROP-AAAA-AAAA-AAAA".into(), "Lucia".into(), "Jay".into());
        room.missions.push(Mission::new(
            "Flowers".into(),
            "".into(),
            QuestType::Gifts,
            Reward::Two,
            Some("Northwest 3rd Court".into()),
            Some(25.8050),
            Some(-80.1800),
        ));
        let mut st = SharedState::default();
        let label = restore_room_pin_state(&mut st, &room);
        assert_eq!(label.as_deref(), Some("Northwest 3rd Court"));
        assert_eq!(st.pin, Some((25.8050, -80.1800)));
        assert_eq!(st.centre_lat, 25.8050);
        assert_eq!(st.centre_lon, -80.1800);
    }

    #[test]
    fn rejoin_restores_pin_from_later_quest_when_first_has_none() {
        // The restore takes the FIRST pinned mission, not
        // necessarily the first mission: an unpinned quest
        // first must not stop the pinned second one.
        let mut room = Room::new("DROP-AAAA-AAAA-AAAA".into(), "Lucia".into(), "Jay".into());
        room.missions.push(Mission::new(
            "Coffee".into(),
            "".into(),
            QuestType::Food,
            Reward::One,
            None,
            None,
            None,
        ));
        room.missions.push(Mission::new(
            "Flowers".into(),
            "".into(),
            QuestType::Gifts,
            Reward::Two,
            Some("Northwest 3rd Court".into()),
            Some(25.8050),
            Some(-80.1800),
        ));
        let mut st = SharedState::default();
        let label = restore_room_pin_state(&mut st, &room);
        assert_eq!(label.as_deref(), Some("Northwest 3rd Court"));
        assert_eq!(st.pin, Some((25.8050, -80.1800)));
    }

    #[test]
    fn rejoin_clears_stale_pin_when_room_has_no_pinned_quest() {
        // v0.3.12: the 0.3.11 symptom (default centre, no pin
        // after rejoin) was legitimate there — the room's only
        // quest had been deleted — but the old code left
        // pin/centre/label untouched when no pinned mission
        // existed, so a stale pin from a previous room would
        // have survived the rejoin. A pin-less room now clears
        // the pin and recentres on the default, and reports no
        // label (the caller sets location_label to "").
        let room = room_with_two();
        let mut st = SharedState::default();
        st.pin = Some((25.8050, -80.1800));
        st.centre_lat = 25.8050;
        st.centre_lon = -80.1800;
        let label = restore_room_pin_state(&mut st, &room);
        assert_eq!(label, None);
        assert_eq!(st.pin, None);
        assert_eq!(st.centre_lat, DEFAULT_LAT);
        assert_eq!(st.centre_lon, DEFAULT_LON);
    }

    #[test]
    fn search_focus_log_line_is_stable_and_greppable() {
        // v0.3.14: the Ramus proof string. After a tap on the
        // top search bar, logcat must show exactly this line
        // with has-focus=true BEFORE any typing — it is the
        // only proof the tap landed Slint focus on the search
        // TextInput (Ramus 0.3.13: keyboard up, field empty,
        // "iMiamiMiami" stranded in the composing buffer).
        // has-focus=false after a tap means focus is
        // elsewhere and the Android IME path cannot run.
        assert_eq!(
            search_focus_log_line(true, 5),
            "[focus] search has-focus=true query_len=5"
        );
        assert_eq!(
            search_focus_log_line(false, 0),
            "[focus] search has-focus=false query_len=0"
        );
        // The tag must stay "[focus] search" so one grep
        // finds both the focus line and the edited line.
        assert!(search_focus_log_line(true, 0).starts_with("[focus] search "));
    }

    #[test]
    fn rejoin_restores_pin_but_no_label_when_quest_has_none() {
        // A pinned quest with no location label still restores
        // the pin and centre — it just reports no label, so the
        // caller clears any stale label instead of keeping it.
        let mut room = Room::new("DROP-AAAA-AAAA-AAAA".into(), "Lucia".into(), "Jay".into());
        room.missions.push(Mission::new(
            "Flowers".into(),
            "".into(),
            QuestType::Gifts,
            Reward::Two,
            None,
            Some(25.8050),
            Some(-80.1800),
        ));
        let mut st = SharedState::default();
        let label = restore_room_pin_state(&mut st, &room);
        assert_eq!(label, None);
        assert_eq!(st.pin, Some((25.8050, -80.1800)));
        assert_eq!(st.centre_lat, 25.8050);
    }

    #[test]
    fn fling_velocity_from_samples() {
        // v0.3.23: a fast drag (600px over 100ms) is a fling
        // (~6000 px/s, clamped to 4000 by the caller); a slow
        // drag (10px over 100ms) is 100 px/s — below the 200
        // px/s fling threshold, so the map just stops.
        let t0 = std::time::Instant::now();
        let samples = vec![
            (t0, 0.0, 0.0),
            (t0 + std::time::Duration::from_millis(50), 300.0, 0.0),
            (t0 + std::time::Duration::from_millis(100), 300.0, 0.0),
        ];
        let (vx, vy) = fling_velocity(&samples).expect("enough samples");
        assert!((vx - 6000.0).abs() < 1.0, "vx={vx}");
        assert_eq!(vy, 0.0);
        let slow = vec![
            (t0, 0.0, 0.0),
            (t0 + std::time::Duration::from_millis(100), 10.0, 0.0),
        ];
        let (vx, _) = fling_velocity(&slow).expect("enough samples");
        assert!((vx - 100.0).abs() < 1.0, "vx={vx}");
        // v0.3.24: bunched samples — the Ramus 0.3.23 no-glide.
        // A fast flick whose moved events arrive coalesced (2
        // samples 5ms apart, 100px) must still be a fling:
        // 100px over the fixed 0.15s window is ~667 px/s.
        // A single coalesced sample with a real displacement
        // (300px) is 2000 px/s. No samples at all is None.
        let bunched = vec![
            (t0, 0.0, 0.0),
            (t0 + std::time::Duration::from_millis(5), 100.0, 0.0),
        ];
        let (vx, _) = fling_velocity(&bunched).expect("bunched samples");
        assert!((vx - 666.7).abs() < 1.0, "vx={vx}");
        let single = vec![(t0, 300.0, 0.0)];
        let (vx, _) = fling_velocity(&single).expect("single sample");
        assert!((vx - 2000.0).abs() < 1.0, "vx={vx}");
        assert!(fling_velocity(&[]).is_none());
    }

    #[test]
    fn tile_cache_keys_separate_themes() {
        // v0.3.29: a night cell and a day cell are different
        // cache entries — serving one where the other belongs
        // would flash the wrong theme after a toggle.
        let mut state = SharedState::default();
        store_tile(&mut state, 15, 100, 200, MapTheme::Night, 15, blank_tile(MapTheme::Night));
        assert!(cached_tile(&state, 15, 100, 200, MapTheme::Night, 15).is_some());
        assert!(cached_tile(&state, 15, 100, 200, MapTheme::Day, 15).is_none());
        store_tile(&mut state, 15, 100, 200, MapTheme::Day, 15, blank_tile(MapTheme::Day));
        assert!(cached_tile(&state, 15, 100, 200, MapTheme::Day, 15).is_some());
        assert!(cached_tile(&state, 15, 100, 200, MapTheme::Night, 15).is_some());
        // Label-scale bucket separates too (rotation/fold).
        assert!(cached_tile(&state, 15, 100, 200, MapTheme::Night, 12).is_none());
    }

    #[test]
    fn render_px_matches_physical_cell() {
        // Typical phone: 137 logical px at scale 2.625.
        assert_eq!(render_px_for(137.0, 2.625), 384);
        assert_eq!(render_px_for(160.0, 1.0), 320, "desktop floor");
        assert_eq!(render_px_for(176.0, 3.0), 512, "cap");
        assert_eq!(render_px_for(137.0, 2.0), 320);
    }

    #[test]
    fn tentative_pin_restore_is_exact() {
        // v0.3.32: double-tap / zoom-drag / pinch after a tap
        // must leave pin, label and commit state exactly as
        // before the tap — no pin, no toast, no label change.
        let mut st = SharedState::default();
        st.pin = Some((25.79, -80.13));
        st.pin_before_drop = Some(st.pin);
        st.pin_label_before_drop = "Old label".to_string();
        st.pin = Some((25.80, -80.12));
        st.pending_pin_active = true;
        st.last_pin_drop = Some((std::time::Instant::now(), 0.5, 0.5, 240.0, 450.0));
        let gen = st.pending_pin_gen;
        let label = restore_tentative_pin(&mut st);
        assert_eq!(label.as_deref(), Some("Old label"));
        assert_eq!(st.pin, Some((25.79, -80.13)), "pin back exactly");
        assert!(!st.pending_pin_active);
        assert!(st.last_pin_drop.is_none());
        assert!(st.pending_pin_gen > gen, "pending commit cancelled");
        // Second restore is a no-op (committed pin untouched).
        assert!(restore_tentative_pin(&mut st).is_none());
        assert_eq!(st.pin, Some((25.79, -80.13)));
        // No previous pin: restore removes the tentative one.
        let mut st = SharedState::default();
        st.pin_before_drop = Some(None);
        st.pin = Some((25.80, -80.12));
        st.pending_pin_active = true;
        restore_tentative_pin(&mut st);
        assert_eq!(st.pin, None);
    }

    #[test]
    fn multitouch_poisons_every_pin_path() {
        // v0.3.33: second finger = no pin drop, move, commit,
        // or toast, during the pinch and for the suppression
        // window after the staggered lift.
        assert!(pin_suppressed_by_multitouch(true, None));
        assert!(pin_suppressed_by_multitouch(false, Some(0)));
        assert!(pin_suppressed_by_multitouch(false, Some(699)));
        assert!(!pin_suppressed_by_multitouch(false, Some(700)));
        assert!(!pin_suppressed_by_multitouch(false, None));
        // Poison restores a tentative pin exactly and arms
        // every gate at once.
        let mut st = SharedState::default();
        st.pin = Some((25.79, -80.13));
        st.pin_before_drop = Some(st.pin);
        st.pin_label_before_drop = "Old label".to_string();
        st.pin = Some((25.80, -80.12));
        st.pending_pin_active = true;
        st.zoom_drag = Some((450.0, 0.5, 0.5, 15, false));
        let label = poison_pin_for_multitouch(&mut st);
        assert_eq!(label.as_deref(), Some("Old label"));
        assert_eq!(st.pin, Some((25.79, -80.13)));
        assert!(!st.pending_pin_active);
        assert!(st.zoom_drag.is_none());
        assert!(multitouch_suppresses_pin(&st));
        // Even after the fingers lift, the window suppresses.
        st.multi_touch_active = false;
        assert!(multitouch_suppresses_pin(&st));
        st.last_multi_touch_at =
            Some(std::time::Instant::now() - std::time::Duration::from_millis(701));
        assert!(!multitouch_suppresses_pin(&st));
    }

    #[test]
    fn single_forwards_never_enter_a_pinch_stream() {
        // v0.3.36: Slint's single-pointer echoes (cancel on
        // second finger, one-finger up) must not reach
        // MapLibre while the real multi-touch sequence
        // forwards — that CANCEL killed pinch in v0.3.35.
        assert!(single_forward_allowed(false));
        assert!(!single_forward_allowed(true));
    }

    #[test]
    fn delete_session_files_removes_only_that_session() {
        // v0.3.36 trash delete: room + live files for the
        // deleted session go, its live state returns for the
        // server-room delete, other sessions untouched.
        let dir = std::env::temp_dir().join(format!(
            "qd-delete-session-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let room_a = Room::new("DROP-AAAA-AAAA-AAAA".into(), "Lucia".into(), "Jay".into());
        let room_b = Room::new("DROP-BBBB-BBBB-BBBB".into(), "Lucia".into(), "Jay".into());
        save_room(&dir, &room_a).unwrap();
        save_room(&dir, &room_b).unwrap();
        let mut live = LiveState::new_room();
        live.version = 3;
        save_live_state(&dir, &room_a.code, &live).unwrap();
        assert_eq!(list_sessions(&dir).len(), 2);
        let returned = delete_session_files(&dir, &room_a.code)
            .expect("live state returned for server delete");
        assert_eq!(returned.room_id, live.room_id);
        assert_eq!(returned.version, 3);
        let remaining = list_sessions(&dir);
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].code, room_b.code);
        assert!(load_live_state(&dir, &room_a.code).is_none());
        // Deleting again is a harmless no-op.
        assert!(delete_session_files(&dir, &room_a.code).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
