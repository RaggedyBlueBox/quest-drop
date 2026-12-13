// Quest Drop — map cell grid + rendered-cell plumbing (v0.3.29)
// Copyright (c) 2026 RaggedyBlueBox
// SPDX-License-Identifier: MIT
//
// v0.3.29: the map is VECTOR (src/vector.rs renders OpenFreeMap
// vector tiles on-device, day + night). The raster pipeline —
// OSM PNG tiles, colour grading, supersampled composites — is
// gone entirely, per Yaro: no easy shortcuts, no deviations
// from the course. What remains here is the grid geometry the
// centred map has used since v0.3.15 (square cells, centre
// lat/lon at screen centre, spare rows/columns so pan/fling
// never expose an edge) plus the shared HTTP client and the
// placeholder upscale. Each grid cell's image is rendered from
// vector geometry at 512px (see vector::RenderSpec), so labels
// are native-size and antialiased on every display.

use crate::map::latlon_to_tile;
use crate::vector::{MapTheme, RenderSpec};

/// One rendered map cell, ready for Slint. (Name kept from the
/// raster era so bridge/cache code did not churn; the pixels
/// are vector-rendered now, never graded photographs.)
#[derive(Clone, Debug)]
pub struct GradedTile {
    pub width: u32,
    pub height: u32,
    /// RGB8 pixels, row-major. Arc so cloning a cached cell
    /// (every pan commit clones the whole grid) is a refcount
    /// bump, not a ~786KB memcpy per cell on the UI thread
    /// (v0.3.32 smoothness: 40 cells x 786KB = 31MB copied per
    /// commit was a visible hitch).
    pub pixels: std::sync::Arc<[u8]>,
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

/// One shared HTTP client for all map fetches, built once
/// (keep-alive + pool: a grid refresh is a handful of warm
/// connections, not a TLS handshake per cell — the v0.3.2
/// lesson, still true for vector tiles).
pub fn tile_client() -> reqwest::blocking::Client {
    static CLIENT: std::sync::OnceLock<reqwest::blocking::Client> =
        std::sync::OnceLock::new();
    CLIENT
        .get_or_init(|| {
            reqwest::blocking::Client::builder()
                .user_agent(crate::map::USER_AGENT)
                .timeout(std::time::Duration::from_secs(6))
                .pool_max_idle_per_host(8)
                .build()
                .expect("tile HTTP client builds")
        })
        .clone()
}

/// Render one display cell from vector data (fetching the
/// source tile if needed). One quick retry covers a transient
/// failure; the bridge retry loop owns the rest.
fn bucket_for(px_per_logical: f32) -> u8 {
    (px_per_logical * 4.0).round().clamp(1.0, 255.0) as u8
}

/// Rendered-cell disk cache lookup (v0.3.33): exact pixels
/// from a previous launch/pan, no CPU render at all.
fn rendered_disk_cell(
    theme: MapTheme,
    zoom: u8,
    x: u32,
    y: u32,
    render_px: u32,
    px_per_logical: f32,
) -> Option<GradedTile> {
    let pixels = crate::cache::load_rendered_cell(
        theme.as_u8(),
        zoom,
        x,
        y,
        bucket_for(px_per_logical),
        render_px,
    )?;
    Some(GradedTile { width: render_px, height: render_px, pixels: pixels.into() })
}

fn store_rendered_disk_cell(
    theme: MapTheme,
    zoom: u8,
    x: u32,
    y: u32,
    render_px: u32,
    px_per_logical: f32,
    tile: &GradedTile,
) {
    crate::cache::save_rendered_cell(
        theme.as_u8(),
        zoom,
        x,
        y,
        bucket_for(px_per_logical),
        render_px,
        &tile.pixels,
    );
}

pub fn fetch_display_tile(
    theme: MapTheme,
    zoom: u8,
    x: u32,
    y: u32,
    render_px: u32,
    px_per_logical: f32,
) -> Option<GradedTile> {
    if let Some(tile) = rendered_disk_cell(theme, zoom, x, y, render_px, px_per_logical) {
        return Some(tile);
    }
    let spec = RenderSpec { theme, zoom, x, y, render_px, px_per_logical };
    let tile = match crate::vector::render_cell(&spec) {
        Some(tile) => Some(tile),
        None => {
            std::thread::sleep(std::time::Duration::from_millis(300));
            crate::vector::render_cell(&spec)
        }
    };
    if let Some(tile) = &tile {
        store_rendered_disk_cell(theme, zoom, x, y, render_px, px_per_logical, tile);
    }
    tile
}

/// Render one display cell purely from the disk cache (no
/// network), for instant first frame / prefetch hits.
pub fn cached_display_tile(
    theme: MapTheme,
    zoom: u8,
    x: u32,
    y: u32,
    render_px: u32,
    px_per_logical: f32,
) -> Option<GradedTile> {
    if let Some(tile) = rendered_disk_cell(theme, zoom, x, y, render_px, px_per_logical) {
        return Some(tile);
    }
    let spec = RenderSpec { theme, zoom, x, y, render_px, px_per_logical };
    let tile = crate::vector::render_cell_cached(&spec);
    if let Some(tile) = &tile {
        store_rendered_disk_cell(theme, zoom, x, y, render_px, px_per_logical, tile);
    }
    tile
}

/// Scale a cached lower-zoom cell up as a temporary placeholder
/// for one of its children: while the real cell renders, the
/// area shows the parent cell's matching quadrant scaled 2x
/// instead of sitting blank — the Google/Apple Maps approach.
/// The placeholder is NEVER cached as the child; the real cell
/// still renders and swaps in. Nearest-neighbour keeps it
/// crisp-edged rather than smeared.
pub fn upscale_parent_tile(parent: &GradedTile, child_x: u32, child_y: u32) -> GradedTile {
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
    GradedTile { width: size as u32, height: size as u32, pixels: pixels.into() }
}

/// The 3x3 grid around a centre point, in reading order.
/// x wraps around the map, y is clamped to the valid range.
/// Kept for the first-open audit tests; the rendered grid is
/// tile_grid_centred_cols.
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

/// How many square cell rows a map rectangle needs: enough to
/// cover the height plus one spare row top and bottom, so a
/// pan never shows a blank strip before the next refresh.
pub fn rows_for_height(map_height_px: f32, tile_px: f32) -> usize {
    if tile_px <= 0.0 || map_height_px <= 0.0 {
        return 3;
    }
    ((map_height_px / tile_px).ceil() as usize + 2).max(3)
}

/// How many cell columns a map rectangle needs: cover the width
/// plus one spare column on EACH side. Minimum 5.
pub fn cols_for_width(map_width_px: f32, tile_px: f32) -> usize {
    if tile_px <= 0.0 || map_width_px <= 0.0 {
        return 5;
    }
    ((map_width_px / tile_px).ceil() as usize + 2).max(5)
}

/// The centred grid: `cols` columns, `rows` rows, reading
/// order. The centre cell sits at (cols/2, rows/2) and its
/// top-left corner is placed so the centre lat/lon is exactly
/// at screen centre, fractional offset included — tiles and
/// pin math agree (the v0.3.14 lesson).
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

/// The 4-column centred grid (legacy shape, audit tests).
pub fn tile_grid_centred(lat: f64, lon: f64, zoom: u8, rows: usize) -> Vec<(u32, u32)> {
    tile_grid_centred_cols(lat, lon, zoom, rows, 4)
}

/// The 3-column sized grid (legacy shape, audit tests).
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

/// First-open grid audit (Miami Beach, zoom 15): indices valid,
/// distinct, right column = centre x + 1. The vector source
/// tile for the centre cell is the z14 parent.
pub fn first_open_grid() -> Vec<(usize, u32, u32)> {
    tile_grid(crate::map::DEFAULT_LAT, crate::map::DEFAULT_LON, crate::map::DEFAULT_ZOOM)
        .into_iter()
        .enumerate()
        .map(|(i, (x, y))| (i, x, y))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tile_grid_is_3x3_and_wraps() {
        let grid = tile_grid(25.7907, -80.1300, 14);
        assert_eq!(grid.len(), 9);
        let (cx, cy) = latlon_to_tile(25.7907, -80.1300, 14);
        assert_eq!(grid[4], (cx, cy));
    }

    #[test]
    fn rows_and_cols_cover_phone_and_tablet() {
        assert_eq!(rows_for_height(900.0, 160.0), 8);
        assert_eq!(rows_for_height(100.0, 160.0), 3);
        assert_eq!(cols_for_width(480.0, 160.0), 5);
        assert_eq!(cols_for_width(1280.0, 176.0), 10);
        let grid = tile_grid_centred_cols(25.7617, -80.1918, 15, 8, 10);
        assert_eq!(grid.len(), 80);
        let (cx, cy) = latlon_to_tile(25.7617, -80.1918, 15);
        assert_eq!(grid[4 * 10 + 5], (cx, cy));
    }

    #[test]
    fn tile_grid_sized_columns_are_same_zoom_same_size_no_upscale() {
        // Every cell in a sized grid is a same-zoom neighbour:
        // columns differ by exactly one tile, rows by exactly
        // one, so no cell is ever an upscaled parent in the grid.
        let grid = tile_grid_sized(25.7617, -80.1918, 15, 8);
        assert_eq!(grid.len(), 24);
        let (cx, cy) = latlon_to_tile(25.7617, -80.1918, 15);
        assert_eq!(grid[4 * 3 + 1], (cx, cy));
        for row in 0..8usize {
            assert_eq!(grid[row * 3].0 + 1, grid[row * 3 + 1].0);
            assert_eq!(grid[row * 3 + 1].0 + 1, grid[row * 3 + 2].0);
            assert_eq!(grid[row * 3].1, grid[row * 3 + 1].1);
        }
    }

    #[test]
    fn tile_grid_centred_has_four_columns_and_centre_at_col_two() {
        let grid = tile_grid_centred(25.7617, -80.1918, 15, 8);
        assert_eq!(grid.len(), 32);
        let (cx, cy) = latlon_to_tile(25.7617, -80.1918, 15);
        assert_eq!(grid[4 * 4 + 2], (cx, cy), "centre cell at row 4, col 2");
    }

    #[test]
    fn first_open_grid_indices_are_valid_distinct_and_right_column_correct() {
        let grid = first_open_grid();
        assert_eq!(grid.len(), 9);
        let mut cells: Vec<(u32, u32)> = grid.iter().map(|(_, x, y)| (*x, *y)).collect();
        cells.sort();
        cells.dedup();
        assert_eq!(cells.len(), 9, "grid cells must all be distinct, got {grid:?}");
        assert_eq!(crate::map::DEFAULT_ZOOM, 15);
        let (cx, cy) = latlon_to_tile(crate::map::DEFAULT_LAT, crate::map::DEFAULT_LON, 15);
        assert_eq!((cx, cy), (9090, 13952), "first-open centre cell (Miami Beach, zoom 15)");
        assert_eq!(grid[4], (4, cx, cy));
        for i in [2usize, 5, 8] {
            assert_eq!(grid[i].1, cx + 1, "right-column index {i} must be centre x + 1");
        }
        // The vector source tile under the first-open centre is
        // its z14 parent (overzoom), never a raster tile.
        assert_eq!(
            crate::vector::source_tile_for(15, cx, cy),
            (14, 4545, 6976, 1)
        );
    }

    #[test]
    fn upscale_parent_tile_crops_the_right_quadrant() {
        let mut pixels = vec![0u8; 256 * 256 * 3];
        let paint = |pixels: &mut Vec<u8>, x0: usize, y0: usize, rgb: [u8; 3]| {
            for y in y0..y0 + 128 {
                for x in x0..x0 + 128 {
                    let i = (y * 256 + x) * 3;
                    pixels[i..i + 3].copy_from_slice(&rgb);
                }
            }
        };
        paint(&mut pixels, 0, 0, [255, 0, 0]);
        paint(&mut pixels, 128, 0, [0, 255, 0]);
        paint(&mut pixels, 0, 128, [0, 0, 255]);
        paint(&mut pixels, 128, 128, [255, 255, 0]);
        let parent = GradedTile { width: 256, height: 256, pixels: pixels.into() };
        assert_eq!(&upscale_parent_tile(&parent, 1, 0).pixels[..3], &[0, 255, 0]);
        assert_eq!(&upscale_parent_tile(&parent, 0, 1).pixels[..3], &[0, 0, 255]);
        assert_eq!(&upscale_parent_tile(&parent, 1, 1).pixels[..3], &[255, 255, 0]);
    }
}
