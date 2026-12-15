use image::{Rgba, RgbaImage};

/// Flip and 90-degree rotation flags for a placed tile instance.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct TileTransform {
    pub flip_h: bool,
    pub flip_v: bool,
    /// Clockwise 90-degree rotations (`0..=3`).
    pub rot90: u8,
}

impl TileTransform {
    pub const ALL_SYMMETRIES: [Self; 8] = [
        Self { flip_h: false, flip_v: false, rot90: 0 },
        Self { flip_h: false, flip_v: false, rot90: 1 },
        Self { flip_h: false, flip_v: false, rot90: 2 },
        Self { flip_h: false, flip_v: false, rot90: 3 },
        Self { flip_h: true, flip_v: false, rot90: 0 },
        Self { flip_h: true, flip_v: false, rot90: 1 },
        Self { flip_h: true, flip_v: false, rot90: 2 },
        Self { flip_h: true, flip_v: false, rot90: 3 },
    ];

    pub fn rotate_cw(&mut self) {
        self.rot90 = (self.rot90 + 1) % 4;
    }

    pub fn toggle_flip_h(&mut self) {
        self.flip_h = !self.flip_h;
    }

    pub fn toggle_flip_v(&mut self) {
        self.flip_v = !self.flip_v;
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Maps a destination pixel `(dx, dy)` in a `w × h` tile back to its source pixel `(sx, sy)`
    /// in the canonical tile image.
    pub fn map_dest_to_src(self, dx: u32, dy: u32, w: u32, h: u32) -> (u32, u32) {
        if w == 0 || h == 0 {
            return (0, 0);
        }
        // Reverse rotation first (for square tiles all 4 rotations preserve dims; for non-square,
        // 90/270 fall back gracefully by clamping).
        let (mut x, mut y) = match self.rot90 % 4 {
            0 => (dx, dy),
            1 if w == h => (dy, w - 1 - dx),
            2 => (w - 1 - dx, h - 1 - dy),
            3 if w == h => (h - 1 - dy, dx),
            _ => (dx, dy),
        };
        if self.flip_h {
            x = w - 1 - x;
        }
        if self.flip_v {
            y = h - 1 - y;
        }
        (x.min(w - 1), y.min(h - 1))
    }

    /// Produces a transformed copy of `tile`.
    pub fn apply_to_tile(self, tile: &RgbaImage) -> RgbaImage {
        let (w, h) = tile.dimensions();
        let mut out = RgbaImage::new(w, h);
        for y in 0..h {
            for x in 0..w {
                let (sx, sy) = self.map_dest_to_src(x, y, w, h);
                out.put_pixel(x, y, *tile.get_pixel(sx, sy));
            }
        }
        out
    }
}

/// A single cell in the tilemap grid referencing a tile in `Tileset`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TileCell {
    /// `0` is always the reserved empty transparent tile; `1..` are user tiles.
    pub tile_id: u32,
    pub transform: TileTransform,
}

/// Collection of fixed-size pixel tiles where index `0` is always empty/transparent.
#[derive(Clone, Debug)]
pub struct Tileset {
    pub tile_width: u32,
    pub tile_height: u32,
    pub tiles: Vec<RgbaImage>,
}

impl Tileset {
    pub fn new(tile_width: u32, tile_height: u32) -> Self {
        let tw = tile_width.max(1);
        let th = tile_height.max(1);
        Self {
            tile_width: tw,
            tile_height: th,
            tiles: vec![RgbaImage::new(tw, th)], // tile 0 = empty
        }
    }

    pub fn add_empty_tile(&mut self) -> u32 {
        let id = self.tiles.len() as u32;
        self.tiles
            .push(RgbaImage::new(self.tile_width, self.tile_height));
        id
    }

    pub fn add_tile(&mut self, img: RgbaImage) -> u32 {
        let id = self.tiles.len() as u32;
        self.tiles.push(img);
        id
    }

    /// Packs all tiles (optionally skipping empty tile 0 if there are non-empty tiles) into a
    /// spritesheet image with `cols` columns.
    pub fn render_sheet(&self, cols: u32) -> RgbaImage {
        let count = self.tiles.len().max(1) as u32;
        let cols = cols.max(1).min(count);
        let rows = count.div_ceil(cols);
        let mut sheet = RgbaImage::new(cols * self.tile_width, rows * self.tile_height);
        for (idx, tile) in self.tiles.iter().enumerate() {
            let cx = (idx as u32 % cols) * self.tile_width;
            let cy = (idx as u32 / cols) * self.tile_height;
            for y in 0..self.tile_height.min(tile.height()) {
                for x in 0..self.tile_width.min(tile.width()) {
                    sheet.put_pixel(cx + x, cy + y, *tile.get_pixel(x, y));
                }
            }
        }
        sheet
    }
}

/// Full tilemap grid backed by a `Tileset`.
#[derive(Clone, Debug)]
pub struct Tilemap {
    pub grid_cols: u32,
    pub grid_rows: u32,
    pub cells: Vec<TileCell>,
    pub tileset: Tileset,
    pub revision: u64,
}

fn is_tile_transparent(img: &RgbaImage) -> bool {
    img.pixels().all(|p| p.0[3] == 0)
}

fn find_matching_tile(
    tiles: &[RgbaImage],
    candidate: &RgbaImage,
    check_symmetries: bool,
) -> Option<(u32, TileTransform)> {
    let symmetries: &[TileTransform] = if check_symmetries {
        &TileTransform::ALL_SYMMETRIES
    } else {
        &TileTransform::ALL_SYMMETRIES[..1]
    };

    for (idx, existing) in tiles.iter().enumerate().skip(1) {
        for &sym in symmetries {
            if tile_matches_under_transform(existing, candidate, sym) {
                return Some((idx as u32, sym));
            }
        }
    }
    None
}

fn tile_matches_under_transform(
    base: &RgbaImage,
    candidate: &RgbaImage,
    transform: TileTransform,
) -> bool {
    let (w, h) = base.dimensions();
    if candidate.dimensions() != (w, h) {
        return false;
    }
    for y in 0..h {
        for x in 0..w {
            let (sx, sy) = transform.map_dest_to_src(x, y, w, h);
            if base.get_pixel(sx, sy) != candidate.get_pixel(x, y) {
                return false;
            }
        }
    }
    true
}

impl Tilemap {
    /// Converts a pixel image into a `Tilemap` sliced into `tile_w × tile_h` cells.
    pub fn from_image(
        source: &RgbaImage,
        tile_w: u32,
        tile_h: u32,
        dedup_on_import: bool,
        match_symmetries: bool,
    ) -> Self {
        let tw = tile_w.max(1);
        let th = tile_h.max(1);
        let (w, h) = source.dimensions();
        let cols = w.div_ceil(tw).max(1);
        let rows = h.div_ceil(th).max(1);

        let mut tileset = Tileset::new(tw, th);
        let mut cells = vec![TileCell::default(); (cols * rows) as usize];

        for gy in 0..rows {
            for gx in 0..cols {
                let mut patch = RgbaImage::new(tw, th);
                let ox = gx * tw;
                let oy = gy * th;
                for y in 0..th {
                    let sy = oy + y;
                    if sy >= h {
                        break;
                    }
                    for x in 0..tw {
                        let sx = ox + x;
                        if sx >= w {
                            break;
                        }
                        patch.put_pixel(x, y, *source.get_pixel(sx, sy));
                    }
                }

                let cell_idx = (gy * cols + gx) as usize;
                if is_tile_transparent(&patch) {
                    cells[cell_idx] = TileCell::default();
                    continue;
                }

                if dedup_on_import {
                    if let Some((tile_id, transform)) =
                        find_matching_tile(&tileset.tiles, &patch, match_symmetries)
                    {
                        cells[cell_idx] = TileCell { tile_id, transform };
                        continue;
                    }
                }

                let tile_id = tileset.add_tile(patch);
                cells[cell_idx] = TileCell {
                    tile_id,
                    transform: TileTransform::default(),
                };
            }
        }

        Self {
            grid_cols: cols,
            grid_rows: rows,
            cells,
            tileset,
            revision: 1,
        }
    }

    /// Renders the tilemap back to a flat pixel image of size `out_w × out_h`.
    pub fn to_image(&self, out_w: u32, out_h: u32) -> RgbaImage {
        let mut out = RgbaImage::new(out_w, out_h);
        if out_w == 0 || out_h == 0 {
            return out;
        }
        let tw = self.tileset.tile_width;
        let th = self.tileset.tile_height;

        for gy in 0..self.grid_rows {
            let oy = gy * th;
            if oy >= out_h {
                break;
            }
            for gx in 0..self.grid_cols {
                let ox = gx * tw;
                if ox >= out_w {
                    break;
                }
                let cell = self.cells[(gy * self.grid_cols + gx) as usize];
                if cell.tile_id == 0 {
                    continue;
                }
                let Some(tile) = self.tileset.tiles.get(cell.tile_id as usize) else {
                    continue;
                };
                for y in 0..th {
                    let dy = oy + y;
                    if dy >= out_h {
                        break;
                    }
                    for x in 0..tw {
                        let dx = ox + x;
                        if dx >= out_w {
                            break;
                        }
                        let (sx, sy) = cell.transform.map_dest_to_src(x, y, tw, th);
                        out.put_pixel(dx, dy, *tile.get_pixel(sx, sy));
                    }
                }
            }
        }
        out
    }

    pub fn get_cell(&self, col: u32, row: u32) -> Option<TileCell> {
        if col < self.grid_cols && row < self.grid_rows {
            Some(self.cells[(row * self.grid_cols + col) as usize])
        } else {
            None
        }
    }

    pub fn set_cell(&mut self, col: u32, row: u32, cell: TileCell) {
        if col < self.grid_cols && row < self.grid_rows {
            let idx = (row * self.grid_cols + col) as usize;
            let valid_id = if (cell.tile_id as usize) < self.tileset.tiles.len() {
                cell.tile_id
            } else {
                0
            };
            let next = TileCell {
                tile_id: valid_id,
                transform: if valid_id == 0 {
                    TileTransform::default()
                } else {
                    cell.transform
                },
            };
            if self.cells[idx] != next {
                self.cells[idx] = next;
                self.revision = self.revision.wrapping_add(1);
            }
        }
    }

    /// Paints a single pixel into the tile referenced at `(px, py)` in canvas space, accounting for
    /// that cell's flip/rotation transform so the edit propagates cleanly to every instance of that tile.
    /// If the cell is empty (`tile_id == 0`), it allocates a new tile automatically when painting non-transparent.
    pub fn paint_pixel_at_canvas(
        &mut self,
        px: u32,
        py: u32,
        rgba: [u8; 4],
    ) -> Option<u32> {
        let tw = self.tileset.tile_width;
        let th = self.tileset.tile_height;
        let col = px / tw;
        let row = py / th;
        if col >= self.grid_cols || row >= self.grid_rows {
            return None;
        }
        let idx = (row * self.grid_cols + col) as usize;
        let mut cell = self.cells[idx];
        if cell.tile_id == 0 {
            if rgba[3] == 0 {
                return None;
            }
            let new_id = self.tileset.add_empty_tile();
            cell = TileCell {
                tile_id: new_id,
                transform: TileTransform::default(),
            };
            self.cells[idx] = cell;
        }
        let local_x = px % tw;
        let local_y = py % th;
        let (sx, sy) = cell.transform.map_dest_to_src(local_x, local_y, tw, th);
        if let Some(tile) = self.tileset.tiles.get_mut(cell.tile_id as usize) {
            let current = tile.get_pixel(sx, sy).0;
            if current != rgba {
                tile.put_pixel(sx, sy, Rgba(rgba));
                self.revision = self.revision.wrapping_add(1);
            }
            return Some(cell.tile_id);
        }
        None
    }

    /// Merges duplicate tiles in the tileset (optionally matching flipped/rotated variants),
    /// remapping all grid cells and returning the number of duplicate tiles removed.
    pub fn merge_duplicate_tiles(&mut self, check_symmetries: bool) -> usize {
        let old_len = self.tileset.tiles.len();
        if old_len <= 1 {
            return 0;
        }

        let mut new_tiles = vec![RgbaImage::new(
            self.tileset.tile_width,
            self.tileset.tile_height,
        )];
        // Maps old_id -> (new_id, extra_transform_from_canonical_to_old)
        let mut remap: Vec<(u32, TileTransform)> = vec![(0, TileTransform::default()); old_len];

        for old_id in 1..old_len {
            let tile = &self.tileset.tiles[old_id];
            if is_tile_transparent(tile) {
                remap[old_id] = (0, TileTransform::default());
                continue;
            }
            if let Some((canon_id, sym)) = find_matching_tile(&new_tiles, tile, check_symmetries) {
                remap[old_id] = (canon_id, sym);
            } else {
                let new_id = new_tiles.len() as u32;
                new_tiles.push(tile.clone());
                remap[old_id] = (new_id, TileTransform::default());
            }
        }

        let removed = old_len.saturating_sub(new_tiles.len());
        if removed == 0 {
            return 0;
        }

        // Remap cells, composing transforms if a duplicate was matched via flip/rotation.
        let tw = self.tileset.tile_width;
        let th = self.tileset.tile_height;
        for cell in &mut self.cells {
            if cell.tile_id == 0 || (cell.tile_id as usize) >= remap.len() {
                continue;
            }
            let (new_id, sym) = remap[cell.tile_id as usize];
            if new_id == 0 {
                *cell = TileCell::default();
            } else if sym == TileTransform::default() {
                cell.tile_id = new_id;
            } else {
                // Compose: render old transformed tile, match against canonical new tile.
                let old_rendered = cell
                    .transform
                    .apply_to_tile(&self.tileset.tiles[cell.tile_id as usize]);
                let composed = TileTransform::ALL_SYMMETRIES
                    .iter()
                    .copied()
                    .find(|&t| {
                        tile_matches_under_transform(&new_tiles[new_id as usize], &old_rendered, t)
                    })
                    .unwrap_or(cell.transform);
                let _ = (tw, th);
                cell.tile_id = new_id;
                cell.transform = composed;
            }
        }

        self.tileset.tiles = new_tiles;
        self.revision = self.revision.wrapping_add(1);
        removed
    }

    /// Removes tiles that are not referenced by any cell in the tilemap grid, returning the count removed.
    pub fn remove_unused_tiles(&mut self) -> usize {
        let old_len = self.tileset.tiles.len();
        if old_len <= 1 {
            return 0;
        }

        let mut used = vec![false; old_len];
        used[0] = true; // tile 0 is always reserved empty
        for cell in &self.cells {
            if (cell.tile_id as usize) < old_len {
                used[cell.tile_id as usize] = true;
            }
        }

        let mut new_tiles = Vec::with_capacity(old_len);
        let mut remap = vec![0u32; old_len];
        for (old_id, tile) in self.tileset.tiles.iter().enumerate() {
            if used[old_id] {
                remap[old_id] = new_tiles.len() as u32;
                new_tiles.push(tile.clone());
            }
        }

        let removed = old_len.saturating_sub(new_tiles.len());
        if removed == 0 {
            return 0;
        }

        for cell in &mut self.cells {
            if (cell.tile_id as usize) < remap.len() {
                cell.tile_id = remap[cell.tile_id as usize];
            } else {
                *cell = TileCell::default();
            }
        }

        self.tileset.tiles = new_tiles;
        self.revision = self.revision.wrapping_add(1);
        removed
    }

    /// Exports a compact JSON representation of the tilemap grid and tileset dimensions.
    pub fn to_json(&self) -> String {
        let mut cells_json = String::new();
        for (i, c) in self.cells.iter().enumerate() {
            if i > 0 {
                cells_json.push(',');
            }
            if c.transform == TileTransform::default() {
                cells_json.push_str(&format!("{}", c.tile_id));
            } else {
                cells_json.push_str(&format!(
                    "{{\"id\":{},\"fh\":{},\"fv\":{},\"r\":{}}}",
                    c.tile_id, c.transform.flip_h, c.transform.flip_v, c.transform.rot90
                ));
            }
        }
        format!(
            "{{\n  \"tile_width\": {},\n  \"tile_height\": {},\n  \"cols\": {},\n  \"rows\": {},\n  \"tile_count\": {},\n  \"cells\": [{}]\n}}",
            self.tileset.tile_width,
            self.tileset.tile_height,
            self.grid_cols,
            self.grid_rows,
            self.tileset.tiles.len(),
            cells_json
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_pattern_tile(w: u32, h: u32, color: [u8; 4]) -> RgbaImage {
        let mut img = RgbaImage::new(w, h);
        // Asymmetric L-shape so flips and rotations are distinguishable
        for y in 0..h {
            img.put_pixel(1, y, Rgba(color));
        }
        for x in 1..w.saturating_sub(1) {
            img.put_pixel(x, h - 2, Rgba(color));
        }
        img.put_pixel(w - 2, 1, Rgba([255, 255, 255, 255]));
        img
    }

    #[test]
    fn test_tilemap_convert_from_and_to_image_roundtrip() {
        let mut src = RgbaImage::new(32, 32);
        let t1 = make_pattern_tile(16, 16, [220, 80, 40, 255]);
        let t2 = make_pattern_tile(16, 16, [40, 180, 220, 255]);
        for y in 0..16 {
            for x in 0..16 {
                src.put_pixel(x, y, *t1.get_pixel(x, y));
                src.put_pixel(16 + x, 16 + y, *t2.get_pixel(x, y));
            }
        }

        let tm = Tilemap::from_image(&src, 16, 16, true, true);
        assert_eq!(tm.grid_cols, 2);
        assert_eq!(tm.grid_rows, 2);
        assert_eq!(tm.tileset.tiles.len(), 3); // empty + t1 + t2
        let rebuilt = tm.to_image(32, 32);
        assert_eq!(src.as_raw(), rebuilt.as_raw());
    }

    #[test]
    fn test_tilemap_merge_duplicates_including_flips_and_rotations() {
        let base = make_pattern_tile(8, 8, [200, 120, 40, 255]);
        let flipped = TileTransform {
            flip_h: true,
            flip_v: false,
            rot90: 0,
        }
        .apply_to_tile(&base);
        let rotated = TileTransform {
            flip_h: false,
            flip_v: false,
            rot90: 1,
        }
        .apply_to_tile(&base);

        // 24x8 image containing base, flipped, rotated side by side
        let mut src = RgbaImage::new(24, 8);
        for y in 0..8 {
            for x in 0..8 {
                src.put_pixel(x, y, *base.get_pixel(x, y));
                src.put_pixel(8 + x, y, *flipped.get_pixel(x, y));
                src.put_pixel(16 + x, y, *rotated.get_pixel(x, y));
            }
        }

        let mut tm = Tilemap::from_image(&src, 8, 8, false, false);
        assert_eq!(tm.tileset.tiles.len(), 4); // empty + 3 separate tiles

        let merged = tm.merge_duplicate_tiles(true);
        assert_eq!(merged, 2, "Flipped and rotated copies should merge into canonical tile");
        assert_eq!(tm.tileset.tiles.len(), 2); // empty + 1 canonical tile

        let rebuilt = tm.to_image(24, 8);
        assert_eq!(
            src.as_raw(),
            rebuilt.as_raw(),
            "Merged tilemap must render pixel-identically to source"
        );
    }

    #[test]
    fn test_tilemap_remove_unused_tiles_reindexes_cells() {
        let mut tm = Tilemap {
            grid_cols: 2,
            grid_rows: 1,
            cells: vec![TileCell::default(); 2],
            tileset: Tileset::new(8, 8),
            revision: 1,
        };
        let t1 = tm.tileset.add_tile(make_pattern_tile(8, 8, [255, 0, 0, 255]));
        let _unused = tm.tileset.add_tile(make_pattern_tile(8, 8, [0, 255, 0, 255]));
        let t3 = tm.tileset.add_tile(make_pattern_tile(8, 8, [0, 0, 255, 255]));

        tm.set_cell(0, 0, TileCell { tile_id: t1, transform: TileTransform::default() });
        tm.set_cell(1, 0, TileCell { tile_id: t3, transform: TileTransform::default() });

        let before = tm.to_image(16, 8);
        let removed = tm.remove_unused_tiles();
        assert_eq!(removed, 1);
        assert_eq!(tm.tileset.tiles.len(), 3); // empty + t1 + t3
        let after = tm.to_image(16, 8);
        assert_eq!(before.as_raw(), after.as_raw());
    }

    #[test]
    fn test_tilemap_pixel_edit_updates_all_tile_instances() {
        let mut tm = Tilemap {
            grid_cols: 2,
            grid_rows: 1,
            cells: vec![TileCell::default(); 2],
            tileset: Tileset::new(8, 8),
            revision: 1,
        };
        let t1 = tm.tileset.add_tile(make_pattern_tile(8, 8, [100, 100, 100, 255]));
        tm.set_cell(0, 0, TileCell { tile_id: t1, transform: TileTransform::default() });
        tm.set_cell(1, 0, TileCell { tile_id: t1, transform: TileTransform::default() });

        // Paint a bright green pixel in cell (0, 0) at (3, 3)
        tm.paint_pixel_at_canvas(3, 3, [0, 255, 0, 255]);
        let img = tm.to_image(16, 8);
        assert_eq!(img.get_pixel(3, 3).0, [0, 255, 0, 255]);
        assert_eq!(
            img.get_pixel(11, 3).0,
            [0, 255, 0, 255],
            "Editing pixels of a tile must immediately update all instances of that tile"
        );
    }
}
