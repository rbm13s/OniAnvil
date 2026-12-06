use crate::model::frame::{ActionPoint, ActionPointCoord, BlendMode, FrameMeta, LayerMeta};
use crate::model::metadata::ProjectMetadata;
use crate::model::palette::{PaletteDitherMode, PREDEFINED_PALETTES};
use crate::model::sketch::{nearest_palette_color, BakePaletteSource, BakeSketchSettings};
use crate::tools::selection::SelectionMask;
use egui::ColorImage;
use image::{Rgba, RgbaImage};
use std::collections::HashSet;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq)]
pub struct SketchSampleCache {
    pub precision: crate::model::sketch::PixelPrecisionMode,
    pub alpha_threshold: u8,
    pub crisp_lines: bool,
    pub frame_w: u32,
    pub frame_h: u32,
    pub sketch_dims: (u32, u32),
    pub transform_key: (u32, u32, i32, i32, i32, bool, bool),
    pub grid: Vec<Option<[u8; 4]>>,
}

pub struct Project {
    pub metadata: ProjectMetadata,
    pub atlas_rgba: RgbaImage,
    pub sketch_rgba: Option<RgbaImage>,
    pub active_frame: usize,
    pub file_path: Option<PathBuf>,
    pub canvas_dirty: bool,
    pub partial_dirty_frame: Option<usize>,
    pub layers_dirty: bool,
    pub sketch_dirty: bool,
    pub has_unsaved_changes: bool,
    pub sketch_sample_cache: Option<SketchSampleCache>,
}

impl Default for Project {
    fn default() -> Self {
        Self::new(ProjectMetadata::default())
    }
}

impl Project {
    pub fn new(metadata: ProjectMetadata) -> Self {
        let (atlas_w, atlas_h) = metadata.atlas_dimensions();
        let atlas_rgba = RgbaImage::from_pixel(atlas_w.max(1), atlas_h.max(1), Rgba([0, 0, 0, 0]));

        let mut proj = Self {
            metadata,
            atlas_rgba,
            sketch_rgba: None,
            active_frame: 0,
            file_path: None,
            canvas_dirty: true,
            partial_dirty_frame: None,
            layers_dirty: true,
            sketch_dirty: true,
            has_unsaved_changes: false,
            sketch_sample_cache: None,
        };
        proj.ensure_layers_initialized();
        proj
    }

    pub fn from_loaded(
        metadata: ProjectMetadata,
        atlas_rgba: RgbaImage,
        file_path: Option<PathBuf>,
    ) -> Self {
        let mut proj = Self {
            metadata,
            atlas_rgba,
            sketch_rgba: None,
            active_frame: 0,
            file_path,
            canvas_dirty: true,
            partial_dirty_frame: None,
            layers_dirty: true,
            sketch_dirty: true,
            has_unsaved_changes: false,
            sketch_sample_cache: None,
        };
        proj.ensure_layers_initialized();
        proj
    }

    /// Creates a deduplicated `HistorySnapshot` without cloning the active layer's `layer_rgba` twice.
    pub fn current_snapshot(&self) -> crate::history::command::HistorySnapshot {
        let active_idx = self
            .metadata
            .active_layer
            .min(self.metadata.layers.len().saturating_sub(1));
        let layers = self
            .metadata
            .layers
            .iter()
            .enumerate()
            .map(|(idx, l)| LayerMeta {
                name: l.name.clone(),
                visible: l.visible,
                locked: l.locked,
                opacity: l.opacity,
                blend_mode: l.blend_mode,
                clip_to_below: l.clip_to_below,
                is_group: l.is_group,
                child_level: l.child_level,
                collapsed: l.collapsed,
                cel_opacities: l.cel_opacities.clone(),
                embedded_base64: None,
                layer_rgba: if idx == active_idx {
                    None
                } else {
                    l.layer_rgba.clone()
                },
            })
            .collect();
        let metadata = ProjectMetadata {
            format_version: self.metadata.format_version.clone(),
            project_name: self.metadata.project_name.clone(),
            frame_width: self.metadata.frame_width,
            frame_height: self.metadata.frame_height,
            columns: self.metadata.columns,
            rows: self.metadata.rows,
            frame_count: self.metadata.frame_count,
            target_color_limit: self.metadata.target_color_limit,
            fps: self.metadata.fps,
            frames: self.metadata.frames.clone(),
            layers,
            active_layer: self.metadata.active_layer,
            tags: self.metadata.tags.clone(),
            palette: self.metadata.palette.clone(),
            pivot: self.metadata.pivot.clone(),
            sketch: self.metadata.sketch.clone(),
            onion_skin: self.metadata.onion_skin.clone(),
        };
        crate::history::command::HistorySnapshot {
            atlas_rgba: self.atlas_rgba.clone(),
            metadata,
            active_frame: self.active_frame,
        }
    }

    /// Ensures at least one layer exists in `metadata.layers` and every layer's `layer_rgba`
    /// matches `atlas_rgba` dimensions.
    pub fn ensure_layers_initialized(&mut self) {
        if self.metadata.layers.is_empty() {
            self.metadata.layers.push(LayerMeta::default());
        }
        self.metadata.active_layer = self
            .metadata
            .active_layer
            .min(self.metadata.layers.len().saturating_sub(1));

        let w = self.atlas_rgba.width().max(1);
        let h = self.atlas_rgba.height().max(1);
        let active_idx = self.metadata.active_layer;

        for (idx, layer) in self.metadata.layers.iter_mut().enumerate() {
            if layer.is_group {
                layer.layer_rgba = None;
                continue;
            }
            let needs_init = match &layer.layer_rgba {
                Some(img) => img.width() != w || img.height() != h,
                None => true,
            };
            if needs_init {
                if idx == active_idx {
                    layer.layer_rgba = Some(self.atlas_rgba.clone());
                } else {
                    let mut resized = RgbaImage::from_pixel(w, h, Rgba([0, 0, 0, 0]));
                    if let Some(old) = &layer.layer_rgba {
                        let cw = w.min(old.width());
                        let ch = h.min(old.height());
                        for y in 0..ch {
                            for x in 0..cw {
                                resized.put_pixel(x, y, *old.get_pixel(x, y));
                            }
                        }
                    }
                    layer.layer_rgba = Some(resized);
                }
            }
        }
    }

    /// Marks `frame_index` dirty for partial GPU texture upload (upgrades to full upload if another frame was already dirty).
    pub fn mark_frame_dirty(&mut self, frame_index: usize) {
        if !self.canvas_dirty {
            self.canvas_dirty = true;
            self.partial_dirty_frame = Some(frame_index);
        } else if self.partial_dirty_frame != Some(frame_index) {
            self.partial_dirty_frame = None;
        }
    }

    /// Returns `true` if `frame_index` links to another frame or has dependent linked frames.
    pub fn has_linked_dependents(&self, frame_index: usize) -> bool {
        self.metadata
            .frames
            .get(frame_index)
            .is_some_and(|f| f.linked_from.is_some())
            || self
                .metadata
                .frames
                .iter()
                .any(|f| f.linked_from == Some(frame_index))
    }

    /// Copies only `frame_index`'s pixels from `self.atlas_rgba` into the active layer buffer when dimensions match.
    pub fn sync_active_layer_frame(&mut self, frame_index: usize) -> bool {
        if self.metadata.layers.is_empty() {
            self.ensure_layers_initialized();
            return false;
        }
        let active_idx = self
            .metadata
            .active_layer
            .min(self.metadata.layers.len().saturating_sub(1));
        self.metadata.active_layer = active_idx;
        let (ox, oy) = self.metadata.frame_origin(frame_index);
        let fw = self.metadata.frame_width.max(1);
        let fh = self.metadata.frame_height.max(1);
        let w = self.atlas_rgba.width();
        let h = self.atlas_rgba.height();
        if let Some(layer) = self.metadata.layers.get_mut(active_idx) {
            if layer.is_group {
                layer.layer_rgba = None;
                return true;
            }
            if let Some(ref mut dst) = layer.layer_rgba {
                if dst.width() == w && dst.height() == h && ox + fw <= w && oy + fh <= h {
                    let src_raw = self.atlas_rgba.as_raw();
                    let dst_raw = dst.as_mut();
                    let stride = (w as usize) * 4;
                    let copy_bytes = (fw as usize) * 4;
                    let x_off = (ox as usize) * 4;
                    for row in 0..fh as usize {
                        let row_start = (oy as usize + row) * stride + x_off;
                        dst_raw[row_start..row_start + copy_bytes]
                            .copy_from_slice(&src_raw[row_start..row_start + copy_bytes]);
                    }
                    return true;
                }
            }
            layer.layer_rgba = Some(self.atlas_rgba.clone());
        }
        false
    }

    /// Synchronizes `self.atlas_rgba` into the active layer's `layer_rgba` buffer.
    pub fn sync_active_layer(&mut self) {
        if self.metadata.layers.is_empty() {
            self.ensure_layers_initialized();
            return;
        }
        let active_idx = self
            .metadata
            .active_layer
            .min(self.metadata.layers.len().saturating_sub(1));
        self.metadata.active_layer = active_idx;
        if let Some(layer) = self.metadata.layers.get_mut(active_idx) {
            if layer.is_group {
                layer.layer_rgba = None;
            } else {
                layer.layer_rgba = Some(self.atlas_rgba.clone());
            }
        }
    }

    /// Returns the enclosing group index for layer `index`, if any.
    pub fn parent_group_idx(&self, index: usize) -> Option<usize> {
        let cur_level = self.metadata.layers.get(index)?.child_level;
        if cur_level == 0 {
            return None;
        }
        let mut target_level = cur_level;
        for i in (0..index).rev() {
            let l = &self.metadata.layers[i];
            if l.child_level < target_level {
                if l.is_group {
                    return Some(i);
                }
                target_level = l.child_level;
                if target_level == 0 {
                    break;
                }
            }
        }
        None
    }

    /// Returns whether layer `index` and all its ancestor groups are visible.
    pub fn effective_layer_visible(&self, index: usize) -> bool {
        let mut cur = Some(index);
        while let Some(idx) = cur {
            let Some(l) = self.metadata.layers.get(idx) else {
                return false;
            };
            if !l.visible {
                return false;
            }
            cur = self.parent_group_idx(idx);
        }
        true
    }

    /// Returns true if layer `index` is inside at least one collapsed ancestor group.
    pub fn is_layer_hidden_by_collapsed_group(&self, index: usize) -> bool {
        let mut cur = self.parent_group_idx(index);
        while let Some(p_idx) = cur {
            if self.metadata.layers.get(p_idx).is_some_and(|l| l.collapsed) {
                return true;
            }
            cur = self.parent_group_idx(p_idx);
        }
        false
    }

    /// Returns whether the currently active layer is locked, hidden, a group, or inside a locked/hidden group.
    pub fn active_layer_locked(&self) -> bool {
        let active_idx = self
            .metadata
            .active_layer
            .min(self.metadata.layers.len().saturating_sub(1));
        if self
            .metadata
            .layers
            .get(active_idx)
            .is_some_and(|l| l.is_group)
        {
            return true;
        }
        let mut cur = Some(active_idx);
        while let Some(idx) = cur {
            if self
                .metadata
                .layers
                .get(idx)
                .is_some_and(|l| l.locked || !l.visible)
            {
                return true;
            }
            cur = self.parent_group_idx(idx);
        }
        false
    }

    /// Switches the active layer to `index`, saving the current `atlas_rgba` into the previous
    fn reload_active_atlas_from_active_layer(&mut self) {
        let w = self.atlas_rgba.width().max(1);
        let h = self.atlas_rgba.height().max(1);
        let active_idx = self
            .metadata
            .active_layer
            .min(self.metadata.layers.len().saturating_sub(1));
        if self
            .metadata
            .layers
            .get(active_idx)
            .is_some_and(|l| l.is_group)
        {
            self.atlas_rgba = RgbaImage::from_pixel(w, h, Rgba([0, 0, 0, 0]));
        } else if let Some(img) = self
            .metadata
            .layers
            .get(active_idx)
            .and_then(|l| l.layer_rgba.clone())
        {
            self.atlas_rgba = img;
        }
    }

    /// Switches `active_layer` to `index`, syncing the outgoing layer's pixels to its backing
    /// layer and loading the target layer's `layer_rgba` into `atlas_rgba`.
    pub fn set_active_layer(&mut self, index: usize) {
        self.ensure_layers_initialized();
        let target = index.min(self.metadata.layers.len().saturating_sub(1));
        if target == self.metadata.active_layer {
            self.sync_active_layer();
            return;
        }
        self.sync_active_layer();
        self.metadata.active_layer = target;
        self.reload_active_atlas_from_active_layer();
        self.canvas_dirty = true;
    }

    /// Normalizes `child_level` across `metadata.layers` so every child sits under a valid group.
    pub fn normalize_layer_levels(&mut self) {
        let mut max_allowed = 0u16;
        for layer in &mut self.metadata.layers {
            layer.child_level = layer.child_level.min(max_allowed);
            max_allowed = if layer.is_group {
                layer.child_level.saturating_add(1)
            } else {
                layer.child_level
            };
        }
    }

    fn layer_subtree_end(&self, index: usize) -> usize {
        let cur_level = match self.metadata.layers.get(index) {
            Some(l) if l.is_group => l.child_level,
            _ => return index + 1,
        };
        let mut end = index + 1;
        while let Some(l) = self.metadata.layers.get(end) {
            if l.child_level > cur_level {
                end += 1;
            } else {
                break;
            }
        }
        end
    }

    /// Returns true if layer `index` can be indented into a group immediately above it.
    pub fn can_indent_layer(&self, index: usize) -> bool {
        if index == 0 || index >= self.metadata.layers.len() {
            return false;
        }
        let cur_level = self.metadata.layers[index].child_level;
        let prev = &self.metadata.layers[index - 1];
        (prev.is_group && prev.child_level >= cur_level)
            || (!prev.is_group && prev.child_level > cur_level)
    }

    /// Indents layer `index` (and its subtree if a group) into the group above it.
    pub fn indent_layer(&mut self, index: usize) -> bool {
        if !self.can_indent_layer(index) {
            return false;
        }
        self.ensure_layers_initialized();
        self.sync_active_layer();
        let end = self.layer_subtree_end(index);
        for l in &mut self.metadata.layers[index..end] {
            l.child_level = l.child_level.saturating_add(1);
        }
        self.normalize_layer_levels();
        self.canvas_dirty = true;
        self.layers_dirty = true;
        self.has_unsaved_changes = true;
        true
    }

    /// Returns true if layer `index` is inside a group and can be moved out.
    pub fn can_outdent_layer(&self, index: usize) -> bool {
        self.metadata
            .layers
            .get(index)
            .is_some_and(|l| l.child_level > 0)
    }

    /// Moves layer `index` (and its subtree if a group) out of its enclosing group.
    pub fn outdent_layer(&mut self, index: usize) -> bool {
        if !self.can_outdent_layer(index) {
            return false;
        }
        self.ensure_layers_initialized();
        self.sync_active_layer();
        let start = index;
        let end = self.layer_subtree_end(start);
        let group_end = self
            .parent_group_idx(start)
            .map(|p| self.layer_subtree_end(p))
            .unwrap_or(end);

        let active_orig = self.metadata.active_layer;
        if end < group_end {
            // Move subtree just past the remaining children of its parent group.
            let moved: Vec<LayerMeta> = self.metadata.layers.drain(start..end).collect();
            let count = moved.len();
            let insert_at = group_end - count;
            for (offset, mut l) in moved.into_iter().enumerate() {
                l.child_level = l.child_level.saturating_sub(1);
                self.metadata.layers.insert(insert_at + offset, l);
            }
            if active_orig >= start && active_orig < end {
                self.metadata.active_layer = insert_at + (active_orig - start);
            } else if active_orig >= end && active_orig < group_end {
                self.metadata.active_layer = active_orig - count;
            }
        } else {
            for l in &mut self.metadata.layers[start..end] {
                l.child_level = l.child_level.saturating_sub(1);
            }
        }

        self.normalize_layer_levels();
        if let Some(img) = self
            .metadata
            .layers
            .get(self.metadata.active_layer)
            .and_then(|l| l.layer_rgba.clone())
        {
            self.atlas_rgba = img;
        }
        self.canvas_dirty = true;
        self.layers_dirty = true;
        self.has_unsaved_changes = true;
        true
    }

    /// Adds a new layer group above the active layer and selects it.
    pub fn add_layer_group(&mut self, name: String) -> usize {
        self.ensure_layers_initialized();
        self.sync_active_layer();
        let w = self.atlas_rgba.width().max(1);
        let h = self.atlas_rgba.height().max(1);
        let blank = RgbaImage::from_pixel(w, h, Rgba([0, 0, 0, 0]));
        let insert_idx = self
            .metadata
            .active_layer
            .min(self.metadata.layers.len());
        let child_level = self
            .metadata
            .layers
            .get(insert_idx)
            .map(|l| l.child_level)
            .unwrap_or(0);
        self.metadata.layers.insert(
            insert_idx,
            LayerMeta {
                name,
                is_group: true,
                child_level,
                layer_rgba: None,
                ..Default::default()
            },
        );
        self.metadata.active_layer = insert_idx;
        self.atlas_rgba = blank;
        self.canvas_dirty = true;
        self.layers_dirty = true;
        self.has_unsaved_changes = true;
        insert_idx
    }

    /// Adds a new blank layer at the bottom of the layer track list and makes it active.
    pub fn add_layer(&mut self, name: String) -> usize {
        self.ensure_layers_initialized();
        self.sync_active_layer();
        let w = self.atlas_rgba.width().max(1);
        let h = self.atlas_rgba.height().max(1);
        let blank = RgbaImage::from_pixel(w, h, Rgba([0, 0, 0, 0]));
        self.metadata.layers.push(LayerMeta {
            name,
            layer_rgba: Some(blank.clone()),
            ..Default::default()
        });
        let new_idx = self.metadata.layers.len() - 1;
        self.metadata.active_layer = new_idx;
        self.atlas_rgba = blank;
        self.canvas_dirty = true;
        self.layers_dirty = true;
        self.has_unsaved_changes = true;
        new_idx
    }

    /// Duplicates the layer (or entire group subtree) at `index` and inserts the copy right after it.
    pub fn duplicate_layer(&mut self, index: usize) -> usize {
        self.ensure_layers_initialized();
        self.sync_active_layer();
        let safe_idx = index.min(self.metadata.layers.len().saturating_sub(1));
        let end = self.layer_subtree_end(safe_idx);
        let mut subtree = self.metadata.layers[safe_idx..end].to_vec();
        if let Some(root) = subtree.first_mut() {
            root.name = format!("{} Copy", root.name);
        }
        self.metadata.layers.splice(end..end, subtree);
        self.metadata.active_layer = end;
        let w = self.atlas_rgba.width().max(1);
        let h = self.atlas_rgba.height().max(1);
        if self.metadata.layers[end].is_group {
            self.atlas_rgba = RgbaImage::from_pixel(w, h, Rgba([0, 0, 0, 0]));
        } else if let Some(img) = self.metadata.layers[end].layer_rgba.clone() {
            self.atlas_rgba = img;
        }
        self.canvas_dirty = true;
        self.layers_dirty = true;
        self.has_unsaved_changes = true;
        end
    }

    /// Deletes the layer at `index` if more than 1 layer exists.
    pub fn delete_layer(&mut self, index: usize) -> bool {
        self.ensure_layers_initialized();
        if self.metadata.layers.len() <= 1 || index >= self.metadata.layers.len() {
            return false;
        }
        self.sync_active_layer();
        let was_group = self.metadata.layers[index].is_group;
        let removed_level = self.metadata.layers[index].child_level;
        self.metadata.layers.remove(index);
        if was_group {
            for l in &mut self.metadata.layers[index..] {
                if l.child_level > removed_level {
                    l.child_level = l.child_level.saturating_sub(1);
                } else {
                    break;
                }
            }
        }
        self.normalize_layer_levels();
        if self.metadata.active_layer >= self.metadata.layers.len() {
            self.metadata.active_layer = self.metadata.layers.len() - 1;
        } else if self.metadata.active_layer > index {
            self.metadata.active_layer -= 1;
        }
        self.reload_active_atlas_from_active_layer();
        self.canvas_dirty = true;
        self.layers_dirty = true;
        self.has_unsaved_changes = true;
        true
    }

    fn prev_sibling_start(&self, index: usize) -> Option<usize> {
        let cur_level = self.metadata.layers.get(index)?.child_level;
        if index == 0 {
            return None;
        }
        let mut k = index;
        while k > 0 && self.metadata.layers[k - 1].child_level > cur_level {
            k -= 1;
        }
        if k > 0 && self.metadata.layers[k - 1].child_level == cur_level {
            Some(k - 1)
        } else {
            None
        }
    }

    pub fn can_move_layer_up(&self, index: usize) -> bool {
        self.prev_sibling_start(index).is_some()
    }

    pub fn can_move_layer_down(&self, index: usize) -> bool {
        let Some(cur) = self.metadata.layers.get(index) else {
            return false;
        };
        let end = self.layer_subtree_end(index);
        end < self.metadata.layers.len()
            && self.metadata.layers[end].child_level == cur.child_level
    }

    fn swap_adjacent_subtrees(&mut self, first_start: usize, second_start: usize, second_end: usize) {
        self.ensure_layers_initialized();
        self.sync_active_layer();
        let first_len = second_start - first_start;
        let second_len = second_end - second_start;
        self.metadata.layers[first_start..second_end].rotate_left(first_len);
        self.normalize_layer_levels();
        let active = self.metadata.active_layer;
        if active >= first_start && active < second_start {
            self.metadata.active_layer = active + second_len;
        } else if active >= second_start && active < second_end {
            self.metadata.active_layer = active - first_len;
        }
        self.reload_active_atlas_from_active_layer();
        self.canvas_dirty = true;
        self.layers_dirty = true;
        self.has_unsaved_changes = true;
    }

    /// Moves layer (or group subtree) `index` up past its preceding sibling block without breaking group hierarchy.
    pub fn move_layer_up(&mut self, index: usize) -> bool {
        let Some(prev_start) = self.prev_sibling_start(index) else {
            return false;
        };
        let end = self.layer_subtree_end(index);
        self.swap_adjacent_subtrees(prev_start, index, end);
        true
    }

    /// Moves layer (or group subtree) `index` down past its following sibling block without breaking group hierarchy.
    pub fn move_layer_down(&mut self, index: usize) -> bool {
        if !self.can_move_layer_down(index) {
            return false;
        }
        let end = self.layer_subtree_end(index);
        let next_end = self.layer_subtree_end(end);
        self.swap_adjacent_subtrees(index, end, next_end);
        true
    }

    /// Swaps two layers `idx_a` and `idx_b` in the layer list.
    #[cfg(test)]
    pub fn swap_layers(&mut self, idx_a: usize, idx_b: usize) -> bool {
        self.ensure_layers_initialized();
        if idx_a >= self.metadata.layers.len()
            || idx_b >= self.metadata.layers.len()
            || idx_a == idx_b
        {
            return false;
        }
        self.sync_active_layer();
        self.metadata.layers.swap(idx_a, idx_b);
        self.normalize_layer_levels();
        if self.metadata.active_layer == idx_a {
            self.metadata.active_layer = idx_b;
        } else if self.metadata.active_layer == idx_b {
            self.metadata.active_layer = idx_a;
        }
        self.reload_active_atlas_from_active_layer();
        self.canvas_dirty = true;
        self.layers_dirty = true;
        self.has_unsaved_changes = true;
        true
    }

    /// Merges layer `index` onto the layer below it in composite order (`index + 1` if `index + 1 < len`,
    /// otherwise `index - 1` above into `index`). Groups and cross-group pairs cannot be merged.
    pub fn merge_layer_down(&mut self, index: usize) -> bool {
        self.ensure_layers_initialized();
        if self.metadata.layers.len() <= 1 || index >= self.metadata.layers.len() {
            return false;
        }
        self.sync_active_layer();
        // Since layers in self.metadata.layers are ordered top-to-bottom (V1 at 0 is on top),
        // merging "down" combines `index` into `index + 1` (or `index - 1` above into `index` when at bottom).
        let (top_idx, base_idx) = if index + 1 < self.metadata.layers.len() {
            (index, index + 1)
        } else {
            (index - 1, index)
        };
        if self.metadata.layers[top_idx].is_group
            || self.metadata.layers[base_idx].is_group
            || self.parent_group_idx(top_idx) != self.parent_group_idx(base_idx)
        {
            return false;
        }
        let w = self.atlas_rgba.width().max(1);
        let h = self.atlas_rgba.height().max(1);
        let base_img = self.metadata.layers[base_idx]
            .layer_rgba
            .clone()
            .unwrap_or_else(|| RgbaImage::from_pixel(w, h, Rgba([0, 0, 0, 0])));
        let top_img = self.metadata.layers[top_idx]
            .layer_rgba
            .clone()
            .unwrap_or_else(|| RgbaImage::from_pixel(w, h, Rgba([0, 0, 0, 0])));
        let base_meta = self.metadata.layers[base_idx].clone();
        let top_meta = self.metadata.layers[top_idx].clone();

        let mut merged = RgbaImage::from_pixel(w, h, Rgba([0, 0, 0, 0]));
        let frame_count = self.metadata.frame_count.max(1) as usize;
        let fw = self.metadata.frame_width.max(1);
        let fh = self.metadata.frame_height.max(1);
        let mw = w.min(base_img.width()).min(top_img.width());
        let mh = h.min(base_img.height()).min(top_img.height());

        for f_idx in 0..frame_count {
            let (ox, oy) = self.metadata.frame_origin(f_idx);
            let base_eff = if base_meta.visible {
                base_meta.opacity.clamp(0.0, 1.0) * base_meta.cel_opacity(f_idx)
            } else {
                0.0
            };
            let top_eff = if top_meta.visible {
                top_meta.opacity.clamp(0.0, 1.0) * top_meta.cel_opacity(f_idx)
            } else {
                0.0
            };

            let clip_to_base = top_meta.clip_to_below && !base_meta.clip_to_below;
            let y_end = (oy + fh).min(mh);
            let x_end = (ox + fw).min(mw);
            for y in oy..y_end {
                for x in ox..x_end {
                    let bp = base_img.get_pixel(x, y).0;
                    let ba = ((bp[3] as f32) * base_eff).round().clamp(0.0, 255.0) as u8;
                    let dst = [bp[0], bp[1], bp[2], ba];
                    let sp = top_img.get_pixel(x, y).0;
                    let out_px = blend_pixel_rgba(
                        dst,
                        sp,
                        top_eff,
                        top_meta.blend_mode,
                        clip_to_base,
                    );
                    merged.put_pixel(x, y, Rgba(out_px));
                }
            }
        }

        self.metadata.layers[base_idx].layer_rgba = Some(merged.clone());
        self.metadata.layers[base_idx].opacity = 1.0;
        self.metadata.layers[base_idx].visible = true;
        self.metadata.layers[base_idx].cel_opacities.clear();
        self.metadata.layers.remove(top_idx);
        self.normalize_layer_levels();
        let new_active = if top_idx < base_idx {
            base_idx - 1
        } else {
            base_idx
        };
        self.metadata.active_layer = new_active.min(self.metadata.layers.len() - 1);
        self.atlas_rgba = merged;
        self.canvas_dirty = true;
        self.layers_dirty = true;
        self.has_unsaved_changes = true;
        true
    }

    /// Replaces `from_color` with `to_color` across the active atlas and all initialized layers.
    pub fn replace_color_all_layers(&mut self, from_color: [u8; 4], to_color: [u8; 4]) -> bool {
        self.ensure_layers_initialized();
        let active_idx = self
            .metadata
            .active_layer
            .min(self.metadata.layers.len().saturating_sub(1));
        let mut changed =
            crate::model::palette::replace_color_in_atlas(&mut self.atlas_rgba, from_color, to_color);
        for (idx, layer) in self.metadata.layers.iter_mut().enumerate() {
            if idx != active_idx {
                if let Some(ref mut l_img) = layer.layer_rgba {
                    if crate::model::palette::replace_color_in_atlas(l_img, from_color, to_color) {
                        changed = true;
                    }
                }
            }
        }
        if changed {
            self.sync_active_layer();
            self.canvas_dirty = true;
            self.layers_dirty = true;
            self.has_unsaved_changes = true;
        }
        changed
    }

    /// Applies a palette skin swap from `old_colors` to `new_colors` across the active atlas and all layers.
    pub fn apply_palette_swap_all_layers(
        &mut self,
        old_colors: &[[u8; 4]],
        new_colors: &[[u8; 4]],
    ) -> bool {
        self.ensure_layers_initialized();
        let active_idx = self
            .metadata
            .active_layer
            .min(self.metadata.layers.len().saturating_sub(1));
        let mut changed = crate::model::palette::apply_palette_swap_to_atlas(
            &mut self.atlas_rgba,
            old_colors,
            new_colors,
        );
        for (idx, layer) in self.metadata.layers.iter_mut().enumerate() {
            if idx != active_idx {
                if let Some(ref mut l_img) = layer.layer_rgba {
                    if crate::model::palette::apply_palette_swap_to_atlas(
                        l_img,
                        old_colors,
                        new_colors,
                    ) {
                        changed = true;
                    }
                }
            }
        }
        if changed {
            self.sync_active_layer();
            self.canvas_dirty = true;
            self.layers_dirty = true;
            self.has_unsaved_changes = true;
        }
        changed
    }

    /// Alpha-blends all visible layers in `0..metadata.layers.len()` order into a single composited atlas,
    /// respecting 16 W3C blend modes, clipping masks, hierarchical groups, and per-frame cel opacities.
    #[allow(clippy::chunks_exact_to_as_chunks, clippy::manual_checked_ops)]
    pub fn composited_atlas_rgba(&self) -> RgbaImage {
        Self::composite_from_parts(&self.metadata, &self.atlas_rgba)
    }

    /// Composites all visible layers from decoupled metadata and active-layer atlas buffer.
    pub fn composite_from_parts(metadata: &ProjectMetadata, atlas_rgba: &RgbaImage) -> RgbaImage {
        let w = atlas_rgba.width().max(1);
        let h = atlas_rgba.height().max(1);
        if metadata.layers.is_empty() {
            return atlas_rgba.clone();
        }
        if metadata.layers.len() == 1 {
            let layer = &metadata.layers[0];
            if !layer.visible || layer.opacity <= 0.0 || layer.is_group || layer.clip_to_below {
                return RgbaImage::from_pixel(w, h, Rgba([0, 0, 0, 0]));
            }
            if (layer.opacity - 1.0).abs() < 1e-4
                && layer.blend_mode == BlendMode::Normal
                && !layer.has_custom_cel_opacities()
            {
                return atlas_rgba.clone();
            }
        }

        let mut out = RgbaImage::from_pixel(w, h, Rgba([0, 0, 0, 0]));
        let active_idx = metadata
            .active_layer
            .min(metadata.layers.len().saturating_sub(1));
        let tree = build_layer_tree(&metadata.layers);
        Self::composite_siblings_parts(metadata, atlas_rgba, &mut out, &tree, active_idx);
        out
    }

    fn layer_image_ref(&self, idx: usize, active_idx: usize) -> Option<&RgbaImage> {
        Self::layer_image_ref_parts(&self.metadata, &self.atlas_rgba, idx, active_idx)
    }

    fn layer_image_ref_parts<'a>(
        metadata: &'a ProjectMetadata,
        atlas_rgba: &'a RgbaImage,
        idx: usize,
        active_idx: usize,
    ) -> Option<&'a RgbaImage> {
        if idx == active_idx {
            Some(atlas_rgba)
        } else {
            metadata.layers.get(idx).and_then(|l| l.layer_rgba.as_ref())
        }
    }

    fn composite_layer_with_cel_opacity_parts(
        metadata: &ProjectMetadata,
        dst: &mut RgbaImage,
        src: &RgbaImage,
        layer: &LayerMeta,
        mode: BlendMode,
        clip_to_dst_alpha: bool,
        ignore_opacity: bool,
    ) {
        let base_opacity = if ignore_opacity {
            1.0
        } else {
            layer.opacity.clamp(0.0, 1.0)
        };
        if !layer.has_custom_cel_opacities() || ignore_opacity {
            composite_atlas_images(dst, src, base_opacity, mode, clip_to_dst_alpha);
            return;
        }
        let w = dst.width().min(src.width());
        let h = dst.height().min(src.height());
        let fw = metadata.frame_width.max(1);
        let fh = metadata.frame_height.max(1);
        let frame_count = metadata.frame_count.max(1) as usize;
        for f_idx in 0..frame_count {
            let eff = base_opacity * layer.cel_opacity(f_idx);
            if eff <= 0.0 {
                continue;
            }
            let (ox, oy) = metadata.frame_origin(f_idx);
            let x_end = (ox + fw).min(w);
            let y_end = (oy + fh).min(h);
            for y in oy..y_end {
                for x in ox..x_end {
                    let sp = src.get_pixel(x, y).0;
                    if sp[3] == 0 {
                        continue;
                    }
                    let dp = dst.get_pixel(x, y).0;
                    dst.put_pixel(
                        x,
                        y,
                        Rgba(blend_pixel_rgba(dp, sp, eff, mode, clip_to_dst_alpha)),
                    );
                }
            }
        }
    }

    fn composite_node_isolated_parts(
        metadata: &ProjectMetadata,
        atlas_rgba: &RgbaImage,
        dst: &mut RgbaImage,
        node: &LayerTreeNode,
        active_idx: usize,
        ignore_layer_opacity: bool,
    ) {
        let Some(layer) = metadata.layers.get(node.idx) else {
            return;
        };
        if !layer.visible || (!ignore_layer_opacity && layer.opacity <= 0.0) {
            return;
        }
        let w = dst.width();
        let h = dst.height();
        if layer.is_group {
            let mut group_buf = RgbaImage::from_pixel(w, h, Rgba([0, 0, 0, 0]));
            Self::composite_siblings_parts(
                metadata,
                atlas_rgba,
                &mut group_buf,
                &node.children,
                active_idx,
            );
            let eff = if ignore_layer_opacity {
                1.0
            } else {
                layer.opacity.clamp(0.0, 1.0)
            };
            composite_atlas_images(dst, &group_buf, eff, BlendMode::Normal, false);
        } else if let Some(src_img) =
            Self::layer_image_ref_parts(metadata, atlas_rgba, node.idx, active_idx)
        {
            Self::composite_layer_with_cel_opacity_parts(
                metadata,
                dst,
                src_img,
                layer,
                BlendMode::Normal,
                false,
                ignore_layer_opacity,
            );
        }
    }

    fn composite_siblings_parts(
        metadata: &ProjectMetadata,
        atlas_rgba: &RgbaImage,
        out: &mut RgbaImage,
        nodes: &[LayerTreeNode],
        active_idx: usize,
    ) {
        if nodes.is_empty() {
            return;
        }
        let w = out.width();
        let h = out.height();
        // Nodes are ordered top-to-bottom (0 = top). Composite from bottom (len - 1) up to 0.
        let mut i = nodes.len();
        while i > 0 {
            i -= 1;
            let node = &nodes[i];
            let Some(layer) = metadata.layers.get(node.idx) else {
                continue;
            };

            // Scan contiguous clipped layers above BEFORE checking visibility/opacity so a hidden
            // base layer cleanly hides all layers clipped to it instead of leaking onto lower layers.
            let mut top_clip_end = i;
            if !layer.clip_to_below {
                while top_clip_end > 0
                    && metadata
                        .layers
                        .get(nodes[top_clip_end - 1].idx)
                        .is_some_and(|l| l.clip_to_below)
                {
                    top_clip_end -= 1;
                }
            }
            if !layer.visible || layer.opacity <= 0.0 {
                i = top_clip_end;
                continue;
            }

            if top_clip_end < i {
                let mut base_buf = RgbaImage::from_pixel(w, h, Rgba([0, 0, 0, 0]));
                Self::composite_node_isolated_parts(
                    metadata,
                    atlas_rgba,
                    &mut base_buf,
                    node,
                    active_idx,
                    false,
                );
                for c_idx in (top_clip_end..i).rev() {
                    let c_node = &nodes[c_idx];
                    let Some(c_layer) = metadata.layers.get(c_node.idx) else {
                        continue;
                    };
                    if !c_layer.visible || c_layer.opacity <= 0.0 {
                        continue;
                    }
                    if c_layer.is_group {
                        let mut c_buf = RgbaImage::from_pixel(w, h, Rgba([0, 0, 0, 0]));
                        Self::composite_siblings_parts(
                            metadata,
                            atlas_rgba,
                            &mut c_buf,
                            &c_node.children,
                            active_idx,
                        );
                        composite_atlas_images(
                            &mut base_buf,
                            &c_buf,
                            c_layer.opacity.clamp(0.0, 1.0),
                            c_layer.blend_mode,
                            true,
                        );
                    } else if let Some(c_img) =
                        Self::layer_image_ref_parts(metadata, atlas_rgba, c_node.idx, active_idx)
                    {
                        Self::composite_layer_with_cel_opacity_parts(
                            metadata,
                            &mut base_buf,
                            c_img,
                            c_layer,
                            c_layer.blend_mode,
                            true,
                            false,
                        );
                    }
                }
                composite_atlas_images(out, &base_buf, 1.0, layer.blend_mode, false);
                i = top_clip_end;
                continue;
            }

            if layer.is_group {
                let is_passthrough = (layer.opacity - 1.0).abs() < 1e-4
                    && layer.blend_mode == BlendMode::Normal
                    && !layer.clip_to_below;
                if is_passthrough {
                    Self::composite_siblings_parts(
                        metadata,
                        atlas_rgba,
                        out,
                        &node.children,
                        active_idx,
                    );
                } else {
                    let mut group_buf = RgbaImage::from_pixel(w, h, Rgba([0, 0, 0, 0]));
                    Self::composite_siblings_parts(
                        metadata,
                        atlas_rgba,
                        &mut group_buf,
                        &node.children,
                        active_idx,
                    );
                    composite_atlas_images(
                        out,
                        &group_buf,
                        layer.opacity.clamp(0.0, 1.0),
                        layer.blend_mode,
                        layer.clip_to_below,
                    );
                }
            } else if let Some(src_img) =
                Self::layer_image_ref_parts(metadata, atlas_rgba, node.idx, active_idx)
            {
                Self::composite_layer_with_cel_opacity_parts(
                    metadata,
                    out,
                    src_img,
                    layer,
                    layer.blend_mode,
                    layer.clip_to_below,
                    false,
                );
            }
        }
    }

    pub fn set_sketch_image(
        &mut self,
        img: Option<RgbaImage>,
        relative_path: Option<String>,
        embedded_base64: Option<String>,
    ) {
        self.sketch_sample_cache = None;
        self.sketch_rgba = img;
        self.metadata.sketch.relative_path = relative_path;
        self.metadata.sketch.embedded_base64 = embedded_base64;
        self.metadata.sketch.visible = self.sketch_rgba.is_some();
        self.sketch_dirty = true;
    }

    pub fn to_color_image(&self) -> ColorImage {
        let w = self.atlas_rgba.width().max(1);
        let h = self.atlas_rgba.height().max(1);
        let size = [w as usize, h as usize];
        if self.metadata.layers.is_empty()
            || (self.metadata.layers.len() == 1
                && !self.metadata.layers[0].is_group
                && !self.metadata.layers[0].clip_to_below
                && self.metadata.layers[0].visible
                && (self.metadata.layers[0].opacity - 1.0).abs() < 1e-4
                && self.metadata.layers[0].blend_mode == BlendMode::Normal
                && !self.metadata.layers[0].has_custom_cel_opacities())
        {
            return ColorImage::from_rgba_unmultiplied(size, self.atlas_rgba.as_raw());
        }
        let composited = self.composited_atlas_rgba();
        let comp_size = [composited.width() as usize, composited.height() as usize];
        ColorImage::from_rgba_unmultiplied(comp_size, composited.as_raw())
    }

    /// Composites only `frame_index`'s rectangular region for partial GPU texture uploads.
    pub fn composite_frame_color_image(&self, frame_index: usize) -> ColorImage {
        let fw = self.metadata.frame_width.max(1);
        let fh = self.metadata.frame_height.max(1);
        let (ox, oy) = self.metadata.frame_origin(frame_index);
        let w = self.atlas_rgba.width();
        let h = self.atlas_rgba.height();
        let mut buf = vec![0u8; (fw as usize) * (fh as usize) * 4];

        if self.metadata.layers.is_empty()
            || (self.metadata.layers.len() == 1
                && !self.metadata.layers[0].is_group
                && !self.metadata.layers[0].clip_to_below
                && self.metadata.layers[0].visible
                && (self.metadata.layers[0].opacity - 1.0).abs() < 1e-4
                && self.metadata.layers[0].blend_mode == BlendMode::Normal
                && !self.metadata.layers[0].has_custom_cel_opacities())
        {
            if ox + fw <= w && oy + fh <= h {
                let src_raw = self.atlas_rgba.as_raw();
                let src_stride = (w as usize) * 4;
                let dst_stride = (fw as usize) * 4;
                let x_off = (ox as usize) * 4;
                for row in 0..fh as usize {
                    let s0 = (oy as usize + row) * src_stride + x_off;
                    let d0 = row * dst_stride;
                    buf[d0..d0 + dst_stride].copy_from_slice(&src_raw[s0..s0 + dst_stride]);
                }
            } else {
                for ly in 0..fh.min(h.saturating_sub(oy)) {
                    for lx in 0..fw.min(w.saturating_sub(ox)) {
                        let d0 = ((ly * fw + lx) as usize) * 4;
                        buf[d0..d0 + 4]
                            .copy_from_slice(&self.atlas_rgba.get_pixel(ox + lx, oy + ly).0);
                    }
                }
            }
            return ColorImage::from_rgba_unmultiplied([fw as usize, fh as usize], &buf);
        }

        if self.metadata.layers.len() == 1 {
            let layer = &self.metadata.layers[0];
            if !layer.visible || layer.opacity <= 0.0 || layer.is_group || layer.clip_to_below {
                return ColorImage::from_rgba_unmultiplied([fw as usize, fh as usize], &buf);
            }
        }

        let active_idx = self
            .metadata
            .active_layer
            .min(self.metadata.layers.len().saturating_sub(1));
        let tree = build_layer_tree(&self.metadata.layers);
        for ly in 0..fh {
            let ay = oy + ly;
            if ay >= h {
                break;
            }
            for lx in 0..fw {
                let ax = ox + lx;
                if ax >= w {
                    break;
                }
                let px = self.sample_siblings_at(
                    [0, 0, 0, 0],
                    &tree,
                    active_idx,
                    frame_index,
                    ax,
                    ay,
                );
                let d0 = ((ly * fw + lx) as usize) * 4;
                buf[d0..d0 + 4].copy_from_slice(&px);
            }
        }
        ColorImage::from_rgba_unmultiplied([fw as usize, fh as usize], &buf)
    }

    /// Samples the exact composited RGBA pixel at atlas `(ax, ay)` matching `composited_atlas_rgba()`.
    pub fn sample_composited_pixel(&self, ax: u32, ay: u32) -> Option<[u8; 4]> {
        if ax >= self.atlas_rgba.width() || ay >= self.atlas_rgba.height() {
            return None;
        }
        if self.metadata.layers.is_empty() {
            let p = *self.atlas_rgba.get_pixel(ax, ay);
            return (p[3] > 0).then_some(p.0);
        }
        if self.metadata.layers.len() == 1 {
            let layer = &self.metadata.layers[0];
            if !layer.visible || layer.opacity <= 0.0 || layer.is_group || layer.clip_to_below {
                return None;
            }
        }

        let fw = self.metadata.frame_width.max(1);
        let fh = self.metadata.frame_height.max(1);
        let cols = self.metadata.columns.max(1);
        let f_idx = ((ay / fh) * cols + (ax / fw)) as usize;
        let active_idx = self
            .metadata
            .active_layer
            .min(self.metadata.layers.len().saturating_sub(1));
        let tree = build_layer_tree(&self.metadata.layers);
        let px = self.sample_siblings_at([0, 0, 0, 0], &tree, active_idx, f_idx, ax, ay);
        (px[3] > 0).then_some(px)
    }

    fn sample_node_isolated_at(
        &self,
        node: &LayerTreeNode,
        active_idx: usize,
        f_idx: usize,
        ax: u32,
        ay: u32,
        ignore_layer_opacity: bool,
    ) -> [u8; 4] {
        let Some(layer) = self.metadata.layers.get(node.idx) else {
            return [0, 0, 0, 0];
        };
        if !layer.visible || (!ignore_layer_opacity && layer.opacity <= 0.0) {
            return [0, 0, 0, 0];
        }
        if layer.is_group {
            let child_px =
                self.sample_siblings_at([0, 0, 0, 0], &node.children, active_idx, f_idx, ax, ay);
            let eff = if ignore_layer_opacity {
                1.0
            } else {
                layer.opacity.clamp(0.0, 1.0)
            };
            blend_pixel_rgba([0, 0, 0, 0], child_px, eff, BlendMode::Normal, false)
        } else if let Some(src_img) = self.layer_image_ref(node.idx, active_idx) {
            if ax >= src_img.width() || ay >= src_img.height() {
                return [0, 0, 0, 0];
            }
            let sp = src_img.get_pixel(ax, ay).0;
            if sp[3] == 0 {
                return [0, 0, 0, 0];
            }
            let eff = if ignore_layer_opacity {
                1.0
            } else {
                layer.opacity.clamp(0.0, 1.0) * layer.cel_opacity(f_idx)
            };
            blend_pixel_rgba([0, 0, 0, 0], sp, eff, BlendMode::Normal, false)
        } else {
            [0, 0, 0, 0]
        }
    }

    fn sample_siblings_at(
        &self,
        mut out: [u8; 4],
        nodes: &[LayerTreeNode],
        active_idx: usize,
        f_idx: usize,
        ax: u32,
        ay: u32,
    ) -> [u8; 4] {
        let mut i = nodes.len();
        while i > 0 {
            i -= 1;
            let node = &nodes[i];
            let Some(layer) = self.metadata.layers.get(node.idx) else {
                continue;
            };
            let mut top_clip_end = i;
            if !layer.clip_to_below {
                while top_clip_end > 0
                    && self
                        .metadata
                        .layers
                        .get(nodes[top_clip_end - 1].idx)
                        .is_some_and(|l| l.clip_to_below)
                {
                    top_clip_end -= 1;
                }
            }
            if !layer.visible || layer.opacity <= 0.0 {
                i = top_clip_end;
                continue;
            }

            if top_clip_end < i {
                let mut base_px =
                    self.sample_node_isolated_at(node, active_idx, f_idx, ax, ay, false);
                for c_idx in (top_clip_end..i).rev() {
                    let c_node = &nodes[c_idx];
                    let Some(c_layer) = self.metadata.layers.get(c_node.idx) else {
                        continue;
                    };
                    if !c_layer.visible || c_layer.opacity <= 0.0 {
                        continue;
                    }
                    if c_layer.is_group {
                        let c_px = self.sample_siblings_at(
                            [0, 0, 0, 0],
                            &c_node.children,
                            active_idx,
                            f_idx,
                            ax,
                            ay,
                        );
                        base_px = blend_pixel_rgba(
                            base_px,
                            c_px,
                            c_layer.opacity.clamp(0.0, 1.0),
                            c_layer.blend_mode,
                            true,
                        );
                    } else if let Some(c_img) = self.layer_image_ref(c_node.idx, active_idx) {
                        if ax < c_img.width() && ay < c_img.height() {
                            let sp = c_img.get_pixel(ax, ay).0;
                            let eff = c_layer.opacity.clamp(0.0, 1.0) * c_layer.cel_opacity(f_idx);
                            base_px =
                                blend_pixel_rgba(base_px, sp, eff, c_layer.blend_mode, true);
                        }
                    }
                }
                out = blend_pixel_rgba(out, base_px, 1.0, layer.blend_mode, false);
                i = top_clip_end;
                continue;
            }

            if layer.is_group {
                let is_passthrough = (layer.opacity - 1.0).abs() < 1e-4
                    && layer.blend_mode == BlendMode::Normal
                    && !layer.clip_to_below;
                if is_passthrough {
                    out = self.sample_siblings_at(out, &node.children, active_idx, f_idx, ax, ay);
                } else {
                    let grp_px = self.sample_siblings_at(
                        [0, 0, 0, 0],
                        &node.children,
                        active_idx,
                        f_idx,
                        ax,
                        ay,
                    );
                    out = blend_pixel_rgba(
                        out,
                        grp_px,
                        layer.opacity.clamp(0.0, 1.0),
                        layer.blend_mode,
                        layer.clip_to_below,
                    );
                }
            } else if let Some(src_img) = self.layer_image_ref(node.idx, active_idx) {
                if ax < src_img.width() && ay < src_img.height() {
                    let sp = src_img.get_pixel(ax, ay).0;
                    let eff = layer.opacity.clamp(0.0, 1.0) * layer.cel_opacity(f_idx);
                    out = blend_pixel_rgba(out, sp, eff, layer.blend_mode, layer.clip_to_below);
                }
            }
        }
        out
    }

    pub fn sketch_to_color_image(&self) -> Option<ColorImage> {
        let img = self.sketch_rgba.as_ref()?;
        let size = [img.width() as usize, img.height() as usize];
        Some(ColorImage::from_rgba_unmultiplied(size, img.as_raw()))
    }

    /// Rasterizes the positioned high-resolution sketch directly into `frame_index`,
    /// automatically quantized to the active palette colors.
    #[allow(dead_code)]
    pub fn bake_sketch_to_frame(
        &mut self,
        frame_index: usize,
        lock_alpha: bool,
        selection: &SelectionMask,
    ) -> bool {
        let settings = BakeSketchSettings {
            lock_alpha,
            ..Default::default()
        };
        self.bake_sketch_advanced(frame_index, &settings, selection)
    }

    /// Advanced rasterization of the sketch with palette selection, configurable dithering,
    /// background removal, color pre-adjustments, crisp line enhancement, and post-processing outlines.
    pub fn bake_sketch_advanced(
        &mut self,
        frame_index: usize,
        settings: &BakeSketchSettings,
        selection: &SelectionMask,
    ) -> bool {
        let sketch_img = match &self.sketch_rgba {
            Some(img) => img,
            None => return false,
        };

        let fw = self.metadata.frame_width.max(1);
        let fh = self.metadata.frame_height.max(1);
        let (ox, oy) = self.metadata.frame_origin(frame_index);

        let palette_buf: Option<Vec<[u8; 4]>> = match settings.palette_source {
            BakePaletteSource::ActivePalette => Some(self.metadata.palette.colors.clone()),
            BakePaletteSource::Predefined(idx) => {
                let clamped = idx.min(PREDEFINED_PALETTES.len().saturating_sub(1));
                Some(PREDEFINED_PALETTES[clamped].to_rgba_vec())
            }
            BakePaletteSource::OriginalColors => None,
        };

        // Step 1: Sample raw sketch grid (accelerated via sample context and cache)
        let sw = sketch_img.width();
        let sh = sketch_img.height();
        let transform_key = self.metadata.sketch.cache_key();

        let cache_valid = match &self.sketch_sample_cache {
            Some(c) => {
                c.precision == settings.pixel_precision
                    && c.alpha_threshold == settings.alpha_threshold
                    && c.crisp_lines == settings.crisp_pixels_and_lines
                    && c.frame_w == fw
                    && c.frame_h == fh
                    && c.sketch_dims == (sw, sh)
                    && c.transform_key == transform_key
            }
            None => false,
        };

        let needs_grid_mutation = settings.brightness != 0
            || settings.contrast != 0
            || settings.saturation != 0
            || (settings.remove_background
                && settings.bg_target == crate::model::sketch::BackgroundRemovalTarget::Original);

        if !cache_valid {
            let sample_ctx = match self.metadata.sketch.get_sample_context(fw, fh, sw, sh) {
                Some(ctx) => ctx,
                None => return false,
            };
            let mut grid: Vec<Option<[u8; 4]>> = vec![None; (fw * fh) as usize];
            for ly in 0..(fh as i32) {
                for lx in 0..(fw as i32) {
                    let idx = (ly as u32 * fw + lx as u32) as usize;
                    grid[idx] = crate::model::sketch::SketchReferenceState::sample_pixel_area_with_ctx(
                        sketch_img,
                        &sample_ctx,
                        lx,
                        ly,
                        settings.pixel_precision,
                        settings.alpha_threshold,
                        None,
                        settings.crisp_pixels_and_lines,
                    );
                }
            }
            self.sketch_sample_cache = Some(SketchSampleCache {
                precision: settings.pixel_precision,
                alpha_threshold: settings.alpha_threshold,
                crisp_lines: settings.crisp_pixels_and_lines,
                frame_w: fw,
                frame_h: fh,
                sketch_dims: (sw, sh),
                transform_key,
                grid,
            });
        }

        let sampled_grid: std::borrow::Cow<'_, [Option<[u8; 4]>]> = if needs_grid_mutation {
            let mut grid = self.sketch_sample_cache.as_ref().unwrap().grid.clone();

            // Step 2: Pre-Bake Color Adjustments (Brightness, Contrast, Saturation) with 256-LUT
            crate::model::sketch::adjust_color_grid(
                &mut grid,
                settings.brightness,
                settings.contrast,
                settings.saturation,
            );

            // Step 2.5: Background Removal on ORIGINAL sampled sketch (if chosen)
            if settings.remove_background
                && settings.bg_target == crate::model::sketch::BackgroundRemovalTarget::Original
            {
                let bg = settings.bg_color;
                let tol = settings.bg_tolerance as u32;

                if settings.bg_contiguous_only {
                    let mut is_bg = vec![false; (fw * fh) as usize];
                    let mut queue = std::collections::VecDeque::new();

                    for lx in 0..(fw as i32) {
                        for &ly in &[0, fh as i32 - 1] {
                            let idx = (ly as u32 * fw + lx as u32) as usize;
                            let matches = match grid[idx] {
                                None => true,
                                Some(c) => crate::model::sketch::color_distance_rgb([c[0], c[1], c[2]], bg) <= tol,
                            };
                            if matches && !is_bg[idx] {
                                is_bg[idx] = true;
                                queue.push_back((lx, ly));
                            }
                        }
                    }
                    for ly in 0..(fh as i32) {
                        for &lx in &[0, fw as i32 - 1] {
                            let idx = (ly as u32 * fw + lx as u32) as usize;
                            let matches = match grid[idx] {
                                None => true,
                                Some(c) => crate::model::sketch::color_distance_rgb([c[0], c[1], c[2]], bg) <= tol,
                            };
                            if matches && !is_bg[idx] {
                                is_bg[idx] = true;
                                queue.push_back((lx, ly));
                            }
                        }
                    }

                    while let Some((cx, cy)) = queue.pop_front() {
                        for (nx, ny) in [
                            (cx - 1, cy),
                            (cx + 1, cy),
                            (cx, cy - 1),
                            (cx, cy + 1),
                        ] {
                            if nx >= 0 && nx < fw as i32 && ny >= 0 && ny < fh as i32 {
                                let n_idx = (ny as u32 * fw + nx as u32) as usize;
                                if !is_bg[n_idx] {
                                    let matches = match grid[n_idx] {
                                        None => true,
                                        Some(c) => crate::model::sketch::color_distance_rgb([c[0], c[1], c[2]], bg) <= tol,
                                    };
                                    if matches {
                                        is_bg[n_idx] = true;
                                        queue.push_back((nx, ny));
                                    }
                                }
                            }
                        }
                    }

                    for idx in 0..grid.len() {
                        if is_bg[idx] {
                            grid[idx] = None;
                        }
                    }
                } else {
                    for entry in grid.iter_mut() {
                        if let Some(c) = entry {
                            if crate::model::sketch::color_distance_rgb([c[0], c[1], c[2]], bg) <= tol {
                                *entry = None;
                            }
                        }
                    }
                }
            }

            std::borrow::Cow::Owned(grid)
        } else {
            std::borrow::Cow::Borrowed(self.sketch_sample_cache.as_ref().unwrap().grid.as_slice())
        };

        // Step 3: Detect Edges & Outlines for Protection
        let mut is_edge_map = vec![false; (fw * fh) as usize];
        for ly in 0..(fh as i32) {
            for lx in 0..(fw as i32) {
                let idx = (ly as u32 * fw + lx as u32) as usize;
                let Some(base_col) = sampled_grid[idx] else {
                    continue;
                };

                for (nx, ny) in [
                    (lx - 1, ly),
                    (lx + 1, ly),
                    (lx, ly - 1),
                    (lx, ly + 1),
                ] {
                    if nx < 0 || ny < 0 || nx >= fw as i32 || ny >= fh as i32 {
                        is_edge_map[idx] = true;
                        break;
                    }
                    let n_idx = (ny as u32 * fw + nx as u32) as usize;
                    match sampled_grid[n_idx] {
                        None => {
                            is_edge_map[idx] = true;
                            break;
                        }
                        Some(ncol) => {
                            let dr = (base_col[0] as i32 - ncol[0] as i32).abs();
                            let dg = (base_col[1] as i32 - ncol[1] as i32).abs();
                            let db = (base_col[2] as i32 - ncol[2] as i32).abs();
                            if dr + dg + db > 80 {
                                is_edge_map[idx] = true;
                                break;
                            }
                        }
                    }
                }
            }
        }

        // Step 4: Quantize to Palette with Advanced Dithering
        let use_diffusion = settings.dither_mode.is_diffusion();
        let bg_target = if settings.remove_background {
            if let Some(pal) = palette_buf.as_deref() {
                let snapped = nearest_palette_color([settings.bg_color[0], settings.bg_color[1], settings.bg_color[2], 255], pal);
                [snapped[0], snapped[1], snapped[2]]
            } else {
                settings.bg_color
            }
        } else {
            settings.bg_color
        };

        let mut err_buf: Vec<[f32; 3]> = if use_diffusion {
            vec![[0.0, 0.0, 0.0]; (fw * fh) as usize]
        } else {
            Vec::new()
        };

        let mut quantized_grid: Vec<Option<[u8; 4]>> = vec![None; (fw * fh) as usize];

        for ly in 0..(fh as i32) {
            for lx in 0..(fw as i32) {
                let idx = (ly as u32 * fw + lx as u32) as usize;
                let Some(base_col) = sampled_grid[idx] else {
                    continue;
                };

                let is_edge = is_edge_map[idx];

                let final_col = if let Some(pal) = palette_buf.as_deref() {
                    if is_edge && settings.edge_protection {
                        nearest_palette_color(base_col, pal)
                    } else {
                        match settings.dither_mode {
                            PaletteDitherMode::None => nearest_palette_color(base_col, pal),
                            PaletteDitherMode::Bayer2x2 => {
                                let d = (crate::model::palette::BAYER_2X2[(ly as usize) % 2][(lx as usize) % 2] - 0.5)
                                    * settings.dither_strength;
                                let pr = (base_col[0] as f32 + d).clamp(0.0, 255.0) as u8;
                                let pg = (base_col[1] as f32 + d).clamp(0.0, 255.0) as u8;
                                let pb = (base_col[2] as f32 + d).clamp(0.0, 255.0) as u8;
                                nearest_palette_color([pr, pg, pb, base_col[3]], pal)
                            }
                            PaletteDitherMode::Bayer4x4 => {
                                let d = (crate::tools::fill::BAYER_4X4[(ly as usize) % 4][(lx as usize) % 4] - 0.5)
                                    * settings.dither_strength;
                                let pr = (base_col[0] as f32 + d).clamp(0.0, 255.0) as u8;
                                let pg = (base_col[1] as f32 + d).clamp(0.0, 255.0) as u8;
                                let pb = (base_col[2] as f32 + d).clamp(0.0, 255.0) as u8;
                                nearest_palette_color([pr, pg, pb, base_col[3]], pal)
                            }
                            PaletteDitherMode::Bayer8x8 => {
                                let d = (crate::tools::fill::BAYER_8X8[(ly as usize) % 8][(lx as usize) % 8] - 0.5)
                                    * settings.dither_strength;
                                let pr = (base_col[0] as f32 + d).clamp(0.0, 255.0) as u8;
                                let pg = (base_col[1] as f32 + d).clamp(0.0, 255.0) as u8;
                                let pb = (base_col[2] as f32 + d).clamp(0.0, 255.0) as u8;
                                nearest_palette_color([pr, pg, pb, base_col[3]], pal)
                            }
                            PaletteDitherMode::BlueNoise => {
                                let d = (crate::model::palette::BLUE_NOISE_8X8[(ly as usize) % 8][(lx as usize) % 8] - 0.5)
                                    * settings.dither_strength;
                                let pr = (base_col[0] as f32 + d).clamp(0.0, 255.0) as u8;
                                let pg = (base_col[1] as f32 + d).clamp(0.0, 255.0) as u8;
                                let pb = (base_col[2] as f32 + d).clamp(0.0, 255.0) as u8;
                                nearest_palette_color([pr, pg, pb, base_col[3]], pal)
                            }
                            PaletteDitherMode::Scanline => {
                                let d = if (ly % 2) == 0 {
                                    0.25 * settings.dither_strength
                                } else {
                                    -0.25 * settings.dither_strength
                                };
                                let pr = (base_col[0] as f32 + d).clamp(0.0, 255.0) as u8;
                                let pg = (base_col[1] as f32 + d).clamp(0.0, 255.0) as u8;
                                let pb = (base_col[2] as f32 + d).clamp(0.0, 255.0) as u8;
                                nearest_palette_color([pr, pg, pb, base_col[3]], pal)
                            }
                            mode if mode.is_diffusion() => {
                                let err = err_buf[idx];
                                let pr = (base_col[0] as f32 + err[0]).clamp(0.0, 255.0);
                                let pg = (base_col[1] as f32 + err[1]).clamp(0.0, 255.0);
                                let pb = (base_col[2] as f32 + err[2]).clamp(0.0, 255.0);
                                let cand = [pr.round() as u8, pg.round() as u8, pb.round() as u8, base_col[3]];
                                let chosen = nearest_palette_color(cand, pal);

                                let strength_factor = (settings.dither_strength / 32.0).clamp(0.0, 2.0);
                                let diff_r = (pr - chosen[0] as f32) * strength_factor;
                                let diff_g = (pg - chosen[1] as f32) * strength_factor;
                                let diff_b = (pb - chosen[2] as f32) * strength_factor;
                                let diff = [diff_r, diff_g, diff_b];

                                let is_candidate_bg = settings.remove_background
                                    && (crate::model::sketch::color_distance_rgb(
                                        [base_col[0], base_col[1], base_col[2]],
                                        settings.bg_color,
                                    ) <= settings.bg_tolerance as u32
                                    || crate::model::sketch::color_distance_rgb(
                                        [chosen[0], chosen[1], chosen[2]],
                                        bg_target,
                                    ) <= settings.bg_tolerance as u32);

                                if !is_candidate_bg {
                                    for &(dx, dy, w) in mode.diffusion_weights() {
                                        let nx = lx + dx;
                                        let ny = ly + dy;
                                        if nx >= 0 && nx < fw as i32 && ny >= 0 && ny < fh as i32 {
                                            let n_idx = (ny as u32 * fw + nx as u32) as usize;
                                            if !settings.edge_protection || !is_edge_map[n_idx] {
                                                err_buf[n_idx][0] += diff[0] * w;
                                                err_buf[n_idx][1] += diff[1] * w;
                                                err_buf[n_idx][2] += diff[2] * w;
                                            }
                                        }
                                    }
                                }
                                chosen
                            }
                            _ => nearest_palette_color(base_col, pal),
                        }
                    }
                } else {
                    base_col
                };

                quantized_grid[idx] = Some(final_col);
            }
        }

        // Step 5: Background Removal (Chroma Key with edge-flood or global) on PIXELATED grid
        if settings.remove_background && settings.bg_target == crate::model::sketch::BackgroundRemovalTarget::Pixelated {
            let tol = settings.bg_tolerance as u32;
            let matches_bg = |c: [u8; 4]| -> bool {
                crate::model::sketch::color_distance_rgb([c[0], c[1], c[2]], bg_target) <= tol
                    || crate::model::sketch::color_distance_rgb([c[0], c[1], c[2]], settings.bg_color) <= tol
            };

            if settings.bg_contiguous_only {
                let mut is_bg = vec![false; (fw * fh) as usize];
                let mut queue = std::collections::VecDeque::new();

                for lx in 0..(fw as i32) {
                    for &ly in &[0, fh as i32 - 1] {
                        let idx = (ly as u32 * fw + lx as u32) as usize;
                        let matches = match quantized_grid[idx] {
                            None => true,
                            Some(c) => matches_bg(c),
                        };
                        if matches && !is_bg[idx] {
                            is_bg[idx] = true;
                            queue.push_back((lx, ly));
                        }
                    }
                }
                for ly in 0..(fh as i32) {
                    for &lx in &[0, fw as i32 - 1] {
                        let idx = (ly as u32 * fw + lx as u32) as usize;
                        let matches = match quantized_grid[idx] {
                            None => true,
                            Some(c) => matches_bg(c),
                        };
                        if matches && !is_bg[idx] {
                            is_bg[idx] = true;
                            queue.push_back((lx, ly));
                        }
                    }
                }

                while let Some((cx, cy)) = queue.pop_front() {
                    for (nx, ny) in [
                        (cx - 1, cy),
                        (cx + 1, cy),
                        (cx, cy - 1),
                        (cx, cy + 1),
                    ] {
                        if nx >= 0 && nx < fw as i32 && ny >= 0 && ny < fh as i32 {
                            let n_idx = (ny as u32 * fw + nx as u32) as usize;
                            if !is_bg[n_idx] {
                                let matches = match quantized_grid[n_idx] {
                                    None => true,
                                    Some(c) => matches_bg(c),
                                };
                                if matches {
                                    is_bg[n_idx] = true;
                                    queue.push_back((nx, ny));
                                }
                            }
                        }
                    }
                }

                for idx in 0..quantized_grid.len() {
                    if is_bg[idx] {
                        quantized_grid[idx] = None;
                    }
                }
            } else {
                for entry in quantized_grid.iter_mut() {
                    if let Some(c) = entry {
                        if matches_bg(*c) {
                            *entry = None;
                        }
                    }
                }
            }
        }

        // Step 6: Clean Orphan Pixels (Noise reduction on pixelated sprite)
        if settings.clean_orphan_pixels {
            let copy = quantized_grid.clone();
            for ly in 0..(fh as i32) {
                for lx in 0..(fw as i32) {
                    let idx = (ly as u32 * fw + lx as u32) as usize;
                    if copy[idx].is_some() {
                        let mut neighbor_count = 0;
                        for (nx, ny) in [
                            (lx - 1, ly),
                            (lx + 1, ly),
                            (lx, ly - 1),
                            (lx, ly + 1),
                        ] {
                            if nx >= 0 && nx < fw as i32 && ny >= 0 && ny < fh as i32 {
                                let n_idx = (ny as u32 * fw + nx as u32) as usize;
                                if copy[n_idx].is_some() {
                                    neighbor_count += 1;
                                }
                            }
                        }
                        if neighbor_count == 0 {
                            quantized_grid[idx] = None;
                        }
                    }
                }
            }
        }

        // Step 7: Auto 1px Silhouette Outline Generator
        if settings.generate_outline {
            let mut outline_cells = Vec::new();
            for ly in 0..(fh as i32) {
                for lx in 0..(fw as i32) {
                    let idx = (ly as u32 * fw + lx as u32) as usize;
                    if quantized_grid[idx].is_none() {
                        let mut has_neighbor = false;
                        for (nx, ny) in [
                            (lx - 1, ly),
                            (lx + 1, ly),
                            (lx, ly - 1),
                            (lx, ly + 1),
                        ] {
                            if nx >= 0 && nx < fw as i32 && ny >= 0 && ny < fh as i32 {
                                let n_idx = (ny as u32 * fw + nx as u32) as usize;
                                if quantized_grid[n_idx].is_some() {
                                    has_neighbor = true;
                                    break;
                                }
                            }
                        }
                        if has_neighbor {
                            outline_cells.push(idx);
                        }
                    }
                }
            }
            for idx in outline_cells {
                quantized_grid[idx] = Some(settings.outline_color);
            }
        }

        // Step 8: Blit to Canvas Layer
        let mut changed = false;
        for ly in 0..(fh as i32) {
            for lx in 0..(fw as i32) {
                if settings.in_selection_only && !selection.contains(lx, ly) {
                    continue;
                }
                let ax = ox + lx as u32;
                let ay = oy + ly as u32;
                if ax >= self.atlas_rgba.width() || ay >= self.atlas_rgba.height() {
                    continue;
                }
                if settings.lock_alpha && self.atlas_rgba.get_pixel(ax, ay)[3] == 0 {
                    continue;
                }

                let idx = (ly as u32 * fw + lx as u32) as usize;
                let Some(final_col) = quantized_grid[idx] else {
                    continue;
                };

                let cur = self.atlas_rgba.get_pixel(ax, ay);
                if cur.0 != final_col {
                    self.atlas_rgba.put_pixel(ax, ay, Rgba(final_col));
                    changed = true;
                }
            }
        }

        if changed {
            self.sync_linked_frames(frame_index);
            self.canvas_dirty = true;
            self.layers_dirty = true;
        }
        changed
    }

    pub fn extract_unique_colors(&self, max_colors: usize) -> Vec<[u8; 4]> {
        let mut seen = HashSet::new();
        let mut ordered = Vec::new();

        for pixel in self.atlas_rgba.pixels() {
            if pixel[3] > 0 {
                let rgba = [pixel[0], pixel[1], pixel[2], pixel[3]];
                if seen.insert(rgba) {
                    ordered.push(rgba);
                    if ordered.len() >= max_colors {
                        break;
                    }
                }
            }
        }
        ordered
    }

    /// Slices a given `atlas` buffer into individual frame `RgbaImage` buffers.
    pub fn extract_frames_from_atlas(&self, atlas: &RgbaImage) -> Vec<RgbaImage> {
        let fw = self.metadata.frame_width.max(1);
        let fh = self.metadata.frame_height.max(1);
        let total = self.metadata.frame_count.max(1) as usize;
        let mut frames = Vec::with_capacity(total);

        for idx in 0..total {
            let (ox, oy) = self.metadata.frame_origin(idx);
            let mut sub = RgbaImage::from_pixel(fw, fh, Rgba([0, 0, 0, 0]));
            for y in 0..fh {
                for x in 0..fw {
                    let ax = ox + x;
                    let ay = oy + y;
                    if ax < atlas.width() && ay < atlas.height() {
                        sub.put_pixel(x, y, *atlas.get_pixel(ax, ay));
                    }
                }
            }
            frames.push(sub);
        }
        frames
    }

    /// Packs `frames_img` into an atlas `RgbaImage` according to current `self.metadata`.
    pub fn pack_frames_into_atlas(&self, frames_img: &[RgbaImage]) -> RgbaImage {
        let fw = self.metadata.frame_width.max(1);
        let fh = self.metadata.frame_height.max(1);
        let (atlas_w, atlas_h) = self.metadata.atlas_dimensions();
        let mut new_atlas =
            RgbaImage::from_pixel(atlas_w.max(1), atlas_h.max(1), Rgba([0, 0, 0, 0]));

        for (idx, frame_buf) in frames_img.iter().enumerate() {
            let (ox, oy) = self.metadata.frame_origin(idx);
            let copy_w = fw.min(frame_buf.width());
            let copy_h = fh.min(frame_buf.height());
            for y in 0..copy_h {
                for x in 0..copy_w {
                    let ax = ox + x;
                    let ay = oy + y;
                    if ax < new_atlas.width() && ay < new_atlas.height() {
                        new_atlas.put_pixel(ax, ay, *frame_buf.get_pixel(x, y));
                    }
                }
            }
        }
        new_atlas
    }

    /// Slices the composited atlas into individual frame `RgbaImage` buffers.
    pub fn extract_all_frames(&self) -> Vec<RgbaImage> {
        let composited = self.composited_atlas_rgba();
        self.extract_frames_from_atlas(&composited)
    }

    /// Repackages `frames_img` into `self.atlas_rgba` according to `self.metadata.columns`.
    pub fn rebuild_atlas_from_frames(&mut self, frames_img: &[RgbaImage]) {
        let count = frames_img.len().max(1) as u32;
        let cols = self.metadata.columns.max(1);
        let rows = count.div_ceil(cols);

        self.metadata.frame_count = count;
        self.metadata.rows = rows.max(1);

        while self.metadata.frames.len() < count as usize {
            self.metadata.frames.push(FrameMeta::default());
        }
        self.metadata.frames.truncate(count as usize);
        for layer in &mut self.metadata.layers {
            if !layer.cel_opacities.is_empty() {
                layer.cel_opacities.truncate(count as usize);
            }
        }

        self.atlas_rgba = self.pack_frames_into_atlas(frames_img);
        self.ensure_layers_initialized();
        self.sync_active_layer();

        let max_idx = (count as usize).saturating_sub(1);
        self.active_frame = self.active_frame.min(max_idx);
        for tag in &mut self.metadata.tags {
            tag.start_frame = tag.start_frame.min(max_idx);
            tag.end_frame = tag.end_frame.min(max_idx).max(tag.start_frame);
        }
        self.canvas_dirty = true;
        self.layers_dirty = true;
    }

    /// Splices or replaces frames on the active layer while keeping all other layers, tags,
    /// `linked_from` indices, and per-frame `cel_opacities` synchronized.
    pub fn splice_generated_frames(
        &mut self,
        generated: Vec<RgbaImage>,
        append_after_current: bool,
    ) {
        if generated.is_empty() {
            return;
        }
        self.ensure_layers_initialized();
        self.sync_active_layer();

        let fw = self.metadata.frame_width.max(1);
        let fh = self.metadata.frame_height.max(1);
        let prev_count = self.metadata.frame_count.max(1) as usize;
        let ins_count = generated.len();
        let active_idx = self
            .metadata
            .active_layer
            .min(self.metadata.layers.len().saturating_sub(1));

        if append_after_current {
            let safe_cur = self.active_frame.min(prev_count.saturating_sub(1));
            let insert_pos = (self.active_frame + 1).min(prev_count);
            for k in 0..ins_count {
                let pos = (insert_pos + k).min(self.metadata.frames.len());
                self.metadata.frames.insert(pos, FrameMeta::default());
            }
            for (i, meta) in self.metadata.frames.iter_mut().enumerate() {
                if i < insert_pos || i >= insert_pos + ins_count {
                    if let Some(target) = meta.linked_from {
                        if target >= insert_pos {
                            meta.linked_from = Some(target + ins_count);
                        }
                    }
                }
            }
            for tag in &mut self.metadata.tags {
                if tag.start_frame >= insert_pos {
                    tag.start_frame += ins_count;
                }
                if tag.end_frame >= safe_cur {
                    tag.end_frame += ins_count;
                }
            }
            sync_cel_opacities_insert(&mut self.metadata.layers, insert_pos, ins_count, None);

            let new_count = (prev_count + ins_count) as u32;
            let cols = self.metadata.columns.max(1);
            self.metadata.frame_count = new_count;
            self.metadata.rows = new_count.div_ceil(cols).max(1);

            let mut gen_opt = Some(generated);
            let mut packed_layers: Vec<Option<RgbaImage>> =
                Vec::with_capacity(self.metadata.layers.len());
            for (idx, layer) in self.metadata.layers.iter().enumerate() {
                if layer.is_group {
                    packed_layers.push(None);
                    continue;
                }
                let buf = layer.layer_rgba.as_ref().unwrap_or(&self.atlas_rgba);
                let mut frames = self.extract_frames_from_atlas(buf);
                let pos = insert_pos.min(frames.len());
                if idx == active_idx {
                    let g = gen_opt.take().unwrap_or_default();
                    frames.splice(pos..pos, g);
                } else {
                    let blanks = (0..ins_count)
                        .map(|_| RgbaImage::from_pixel(fw, fh, Rgba([0, 0, 0, 0])));
                    frames.splice(pos..pos, blanks);
                }
                packed_layers.push(Some(self.pack_frames_into_atlas(&frames)));
            }
            for (idx, (layer, packed)) in self
                .metadata
                .layers
                .iter_mut()
                .zip(packed_layers)
                .enumerate()
            {
                if idx == active_idx {
                    if let Some(img) = packed {
                        self.atlas_rgba = img;
                    }
                    layer.layer_rgba = None;
                } else {
                    layer.layer_rgba = packed;
                }
            }
            self.active_frame = insert_pos.min(new_count as usize - 1);
        } else {
            let target_count = ins_count.max(1);
            let cols = self.metadata.columns.max(1);
            self.metadata.frame_count = target_count as u32;
            self.metadata.rows = (target_count as u32).div_ceil(cols).max(1);
            while self.metadata.frames.len() < target_count {
                self.metadata.frames.push(FrameMeta::default());
            }
            self.metadata.frames.truncate(target_count);
            for layer in &mut self.metadata.layers {
                if !layer.cel_opacities.is_empty() {
                    layer.cel_opacities.truncate(target_count);
                }
            }
            let max_idx = target_count.saturating_sub(1);
            self.active_frame = self.active_frame.min(max_idx);
            for tag in &mut self.metadata.tags {
                tag.start_frame = tag.start_frame.min(max_idx);
                tag.end_frame = tag.end_frame.min(max_idx).max(tag.start_frame);
            }

            let active_packed = self.pack_frames_into_atlas(&generated);
            let mut packed_layers: Vec<Option<RgbaImage>> =
                Vec::with_capacity(self.metadata.layers.len());
            for (idx, layer) in self.metadata.layers.iter().enumerate() {
                if layer.is_group || idx == active_idx {
                    packed_layers.push(None);
                    continue;
                }
                let src = layer.layer_rgba.as_ref().unwrap_or(&self.atlas_rgba);
                let mut frames = self.extract_frames_from_atlas(src);
                frames.truncate(target_count);
                while frames.len() < target_count {
                    frames.push(RgbaImage::from_pixel(fw, fh, Rgba([0, 0, 0, 0])));
                }
                packed_layers.push(Some(self.pack_frames_into_atlas(&frames)));
            }
            for (idx, (layer, packed)) in self
                .metadata
                .layers
                .iter_mut()
                .zip(packed_layers)
                .enumerate()
            {
                if idx == active_idx {
                    self.atlas_rgba = active_packed.clone();
                    layer.layer_rgba = None;
                } else {
                    layer.layer_rgba = packed;
                }
            }
        }
        self.canvas_dirty = true;
        self.layers_dirty = true;
        self.has_unsaved_changes = true;
    }

    /// Bakes generated frames onto a brand-new top layer (`index = 0`, above existing layers)
    /// while resizing all existing non-group layers to `generated.len()` cleanly.
    pub fn bake_generated_frames_to_top_layer(
        &mut self,
        layer_name: String,
        generated: Vec<RgbaImage>,
    ) {
        if generated.is_empty() {
            return;
        }
        self.ensure_layers_initialized();
        self.sync_active_layer();

        let target_count = generated.len().max(1);
        let fw = self.metadata.frame_width.max(1);
        let fh = self.metadata.frame_height.max(1);
        let prev_count = self.metadata.frame_count.max(1) as usize;
        let cols = self.metadata.columns.max(1);

        let existing_frames: Vec<Option<Vec<RgbaImage>>> = if target_count != prev_count {
            self.metadata
                .layers
                .iter()
                .map(|layer| {
                    if layer.is_group {
                        return None;
                    }
                    let src = layer.layer_rgba.as_ref().unwrap_or(&self.atlas_rgba);
                    let mut frames = self.extract_frames_from_atlas(src);
                    frames.truncate(target_count);
                    while frames.len() < target_count {
                        frames.push(RgbaImage::from_pixel(fw, fh, Rgba([0, 0, 0, 0])));
                    }
                    Some(frames)
                })
                .collect()
        } else {
            Vec::new()
        };

        self.metadata.frame_count = target_count as u32;
        self.metadata.rows = (target_count as u32).div_ceil(cols).max(1);
        while self.metadata.frames.len() < target_count {
            self.metadata.frames.push(FrameMeta::default());
        }
        self.metadata.frames.truncate(target_count);
        for layer in &mut self.metadata.layers {
            if !layer.cel_opacities.is_empty() {
                layer.cel_opacities.truncate(target_count);
            }
        }
        if !existing_frames.is_empty() {
            let packed_layers: Vec<Option<RgbaImage>> = existing_frames
                .iter()
                .map(|opt| opt.as_ref().map(|frames| self.pack_frames_into_atlas(frames)))
                .collect();
            for (layer, packed) in self.metadata.layers.iter_mut().zip(packed_layers) {
                if let Some(atlas) = packed {
                    layer.layer_rgba = Some(atlas);
                }
            }
        }

        let max_idx = target_count.saturating_sub(1);
        self.active_frame = self.active_frame.min(max_idx);
        for tag in &mut self.metadata.tags {
            tag.start_frame = tag.start_frame.min(max_idx);
            tag.end_frame = tag.end_frame.min(max_idx).max(tag.start_frame);
        }

        let new_atlas = self.pack_frames_into_atlas(&generated);
        self.metadata.layers.insert(
            0,
            LayerMeta {
                name: layer_name,
                layer_rgba: None,
                ..Default::default()
            },
        );
        self.metadata.active_layer = 0;
        self.atlas_rgba = new_atlas;
        self.canvas_dirty = true;
        self.layers_dirty = true;
        self.has_unsaved_changes = true;
    }

    /// Helper that transforms the frame list of every layer simultaneously.
    fn transform_all_layers_frames<F>(&mut self, mut transform: F)
    where
        F: FnMut(&mut Vec<RgbaImage>),
    {
        self.ensure_layers_initialized();
        self.sync_active_layer();
        let layer_count = self.metadata.layers.len();
        if layer_count <= 1 {
            let mut frames = self.extract_frames_from_atlas(&self.atlas_rgba);
            transform(&mut frames);
            self.rebuild_atlas_from_frames(&frames);
            if let Some(layer) = self.metadata.layers.first_mut() {
                layer.layer_rgba = None;
            }
            return;
        }

        let mut all_layer_frames: Vec<Vec<RgbaImage>> = Vec::with_capacity(layer_count);
        for layer in &self.metadata.layers {
            let buf = layer.layer_rgba.as_ref().unwrap_or(&self.atlas_rgba);
            let mut frames = self.extract_frames_from_atlas(buf);
            transform(&mut frames);
            all_layer_frames.push(frames);
        }

        let active_idx = self
            .metadata
            .active_layer
            .min(all_layer_frames.len().saturating_sub(1));
        if let Some(active_frames) = all_layer_frames.get(active_idx) {
            self.rebuild_atlas_from_frames(active_frames);
        }
        for (idx, frames) in all_layer_frames.into_iter().enumerate() {
            if idx == active_idx {
                if let Some(layer) = self.metadata.layers.get_mut(idx) {
                    layer.layer_rgba = None;
                }
            } else {
                let packed = self.pack_frames_into_atlas(&frames);
                if let Some(layer) = self.metadata.layers.get_mut(idx) {
                    layer.layer_rgba = Some(packed);
                }
            }
        }
    }

    /// Inserts a blank transparent frame immediately after `index`.
    pub fn insert_blank_frame_after(&mut self, index: usize) {
        let total = self.metadata.frame_count.max(1) as usize;
        let fw = self.metadata.frame_width.max(1);
        let fh = self.metadata.frame_height.max(1);
        let insert_pos = (index + 1).min(total);

        if insert_pos <= self.metadata.frames.len() {
            let mut new_meta = FrameMeta::default();
            for ap_idx in 0..self.metadata.pivot.action_points.len() {
                if let Some((x, y)) = self.get_frame_action_point(index, ap_idx) {
                    new_meta.action_points.push(ActionPointCoord {
                        name: self.metadata.pivot.action_points[ap_idx].name.clone(),
                        x,
                        y,
                    });
                }
            }
            self.metadata.frames.insert(insert_pos, new_meta);
        }

        for (i, meta) in self.metadata.frames.iter_mut().enumerate() {
            if i != insert_pos {
                if let Some(target) = meta.linked_from {
                    if target >= insert_pos {
                        meta.linked_from = Some(target + 1);
                    }
                }
            }
        }

        for tag in &mut self.metadata.tags {
            if tag.start_frame >= insert_pos {
                tag.start_frame += 1;
            }
            if tag.end_frame >= index {
                tag.end_frame += 1;
            }
        }

        self.active_frame = insert_pos;
        sync_cel_opacities_insert(&mut self.metadata.layers, insert_pos, 1, None);
        self.transform_all_layers_frames(|frames_img| {
            let pos = insert_pos.min(frames_img.len());
            frames_img.insert(pos, RgbaImage::from_pixel(fw, fh, Rgba([0, 0, 0, 0])));
        });
    }

    /// Duplicates the frame at `index` and inserts the copy at `index + 1`.
    pub fn duplicate_frame_at(&mut self, index: usize) {
        let total = self.metadata.frame_count.max(1) as usize;
        if total == 0 {
            return;
        }
        let safe_idx = index.min(total - 1);
        let cloned_meta = self
            .metadata
            .frames
            .get(safe_idx)
            .cloned()
            .unwrap_or_default();

        let insert_pos = safe_idx + 1;
        if insert_pos <= self.metadata.frames.len() {
            self.metadata.frames.insert(insert_pos, cloned_meta);
        }

        for meta in &mut self.metadata.frames {
            if let Some(target) = meta.linked_from {
                if target >= insert_pos {
                    meta.linked_from = Some(target + 1);
                }
            }
        }

        for tag in &mut self.metadata.tags {
            if tag.start_frame > safe_idx {
                tag.start_frame += 1;
            }
            if tag.end_frame >= safe_idx {
                tag.end_frame += 1;
            }
        }

        self.active_frame = insert_pos;
        sync_cel_opacities_insert(&mut self.metadata.layers, insert_pos, 1, Some(safe_idx));
        self.transform_all_layers_frames(|frames_img| {
            if !frames_img.is_empty() {
                let s = safe_idx.min(frames_img.len() - 1);
                let cloned_img = frames_img[s].clone();
                frames_img.insert(s + 1, cloned_img);
            }
        });
    }

    /// Generates and inserts inbetween frames immediately after `source_idx`.
    pub fn insert_inbetweens_at(
        &mut self,
        source_idx: usize,
        config: &crate::model::inbetween::InbetweenConfig,
    ) -> usize {
        let total = self.metadata.frame_count.max(1) as usize;
        if total == 0 {
            return source_idx;
        }
        let safe_src = source_idx.min(total - 1);
        let target_idx = if safe_src + 1 < total {
            safe_src + 1
        } else if config.loop_to_first {
            0
        } else {
            return safe_src;
        };

        let n = config.frame_count.clamp(1, 8);
        let palette = self.metadata.palette.colors.clone();
        let insert_pos = safe_src + 1;

        self.ensure_layers_initialized();
        self.sync_active_layer();
        let active_layer_idx = self
            .metadata
            .active_layer
            .min(self.metadata.layers.len().saturating_sub(1));

        let mut all_layer_frames: Vec<Vec<RgbaImage>> = Vec::with_capacity(self.metadata.layers.len());
        for (l_idx, layer) in self.metadata.layers.iter().enumerate() {
            if layer.is_group {
                all_layer_frames.push(Vec::new());
                continue;
            }
            let buf = layer.layer_rgba.as_ref().unwrap_or(&self.atlas_rgba);
            let mut frames = self.extract_frames_from_atlas(buf);
            let src_img = frames.get(safe_src).cloned().unwrap_or_else(|| {
                RgbaImage::new(self.metadata.frame_width, self.metadata.frame_height)
            });
            let tgt_img = frames.get(target_idx).cloned().unwrap_or_else(|| {
                RgbaImage::new(self.metadata.frame_width, self.metadata.frame_height)
            });

            let inbetweens = if config.scope == crate::model::inbetween::InbetweenScope::ActiveLayer
                && l_idx != active_layer_idx
            {
                vec![src_img; n]
            } else {
                crate::model::inbetween::generate_inbetween_sequence(
                    &src_img,
                    &tgt_img,
                    n,
                    config.algorithm,
                    config.flow_direction,
                    config.search_radius,
                    Some(&palette),
                )
            };

            for (k, frame) in inbetweens.into_iter().enumerate() {
                let pos = (insert_pos + k).min(frames.len());
                frames.insert(pos, frame);
            }
            all_layer_frames.push(frames);
        }

        // Subdivide or clone duration/hold
        if config.subdivide_duration {
            let orig_hold = self
                .metadata
                .frames
                .get(safe_src)
                .map(|m| m.hold_multiplier)
                .unwrap_or(1);
            let new_hold = (orig_hold / (n as u32 + 1)).max(1);
            if let Some(m) = self.metadata.frames.get_mut(safe_src) {
                m.hold_multiplier = new_hold;
            }
            for k in 0..n {
                let meta = FrameMeta {
                    hold_multiplier: new_hold,
                    linked_from: None,
                    is_generated: true,
                    ..Default::default()
                };
                let pos = (insert_pos + k).min(self.metadata.frames.len());
                self.metadata.frames.insert(pos, meta);
            }
        } else {
            for k in 0..n {
                let mut meta = self
                    .metadata
                    .frames
                    .get(safe_src)
                    .cloned()
                    .unwrap_or_default();
                meta.linked_from = None;
                meta.is_generated = true;
                let pos = (insert_pos + k).min(self.metadata.frames.len());
                self.metadata.frames.insert(pos, meta);
            }
        }

        // Update tag ranges
        for tag in &mut self.metadata.tags {
            if tag.start_frame > safe_src {
                tag.start_frame += n;
            }
            if tag.end_frame >= safe_src {
                tag.end_frame += n;
            }
        }

        // Update linked frames
        for (i, meta) in self.metadata.frames.iter_mut().enumerate() {
            if i < insert_pos || i >= insert_pos + n {
                if let Some(target) = meta.linked_from {
                    if target >= insert_pos {
                        meta.linked_from = Some(target + n);
                    }
                }
            }
        }

        sync_cel_opacities_insert(&mut self.metadata.layers, insert_pos, n, Some(safe_src));
        let fw = self.metadata.frame_width.max(1);
        let fh = self.metadata.frame_height.max(1);
        let cols = self.metadata.columns.max(1);
        let target_frame_count = all_layer_frames.get(active_layer_idx).map(|v| v.len()).unwrap_or(0) as u32;
        let rows = target_frame_count.div_ceil(cols);
        if rows.saturating_mul(fh) > 8192 {
            let max_rows = (8192 / fh).max(1);
            let min_cols = target_frame_count.div_ceil(max_rows);
            let max_cols = (8192 / fw).max(1);
            self.metadata.columns = min_cols.min(max_cols);
        }

        if let Some(active_frames) = all_layer_frames.get(active_layer_idx) {
            self.rebuild_atlas_from_frames(active_frames);
        }
        for (idx, frames) in all_layer_frames.into_iter().enumerate() {
            if let Some(layer) = self.metadata.layers.get_mut(idx) {
                if layer.is_group {
                    layer.layer_rgba = None;
                    continue;
                }
            }
            let packed = self.pack_frames_into_atlas(&frames);
            if let Some(layer) = self.metadata.layers.get_mut(idx) {
                layer.layer_rgba = Some(packed);
            }
        }

        self.metadata.frame_count = self.metadata.frames.len() as u32;
        self.active_frame = insert_pos;
        self.canvas_dirty = true;
        insert_pos
    }

    /// Generates and inserts inbetween frames between every adjacent frame pair in the animation.
    pub fn insert_inbetweens_all_frames(
        &mut self,
        config: &crate::model::inbetween::InbetweenConfig,
    ) -> usize {
        let total = self.metadata.frame_count as usize;
        if total < 2 {
            return 0;
        }

        let n = config.frame_count.clamp(1, 8);
        let palette = self.metadata.palette.colors.clone();
        let loop_anim = config.loop_to_first;
        let pairs_count = if loop_anim { total } else { total - 1 };

        self.ensure_layers_initialized();
        self.sync_active_layer();
        let active_layer_idx = self
            .metadata
            .active_layer
            .min(self.metadata.layers.len().saturating_sub(1));

        let mut all_layer_frames: Vec<Vec<RgbaImage>> = Vec::with_capacity(self.metadata.layers.len());
        for (l_idx, layer) in self.metadata.layers.iter().enumerate() {
            if layer.is_group {
                all_layer_frames.push(Vec::new());
                continue;
            }
            let buf = layer.layer_rgba.as_ref().unwrap_or(&self.atlas_rgba);
            let frames = self.extract_frames_from_atlas(buf);
            let mut new_frames = Vec::with_capacity(total * (n + 1));

            for i in 0..pairs_count {
                let next_idx = (i + 1) % total;
                let src_img = frames.get(i).cloned().unwrap_or_else(|| {
                    RgbaImage::new(self.metadata.frame_width, self.metadata.frame_height)
                });
                let tgt_img = frames.get(next_idx).cloned().unwrap_or_else(|| {
                    RgbaImage::new(self.metadata.frame_width, self.metadata.frame_height)
                });

                new_frames.push(src_img.clone());

                let inbetweens = if config.scope == crate::model::inbetween::InbetweenScope::ActiveLayer
                    && l_idx != active_layer_idx
                {
                    vec![src_img; n]
                } else {
                    crate::model::inbetween::generate_inbetween_sequence(
                        &src_img,
                        &tgt_img,
                        n,
                        config.algorithm,
                        config.flow_direction,
                        config.search_radius,
                        Some(&palette),
                    )
                };
                new_frames.extend(inbetweens);
            }

            if !loop_anim {
                if let Some(last_frame) = frames.get(total - 1) {
                    new_frames.push(last_frame.clone());
                }
            }

            all_layer_frames.push(new_frames);
        }

        // Reconstruct metadata frames
        let mut new_meta_frames = Vec::with_capacity(total * (n + 1));
        for i in 0..pairs_count {
            let mut orig_meta = self.metadata.frames.get(i).cloned().unwrap_or_default();
            orig_meta.linked_from = None;
            let orig_hold = orig_meta.hold_multiplier;
            let new_hold = if config.subdivide_duration {
                (orig_hold / (n as u32 + 1)).max(1)
            } else {
                orig_hold
            };
            orig_meta.hold_multiplier = new_hold;
            new_meta_frames.push(orig_meta);

            for _ in 0..n {
                new_meta_frames.push(FrameMeta {
                    hold_multiplier: new_hold,
                    linked_from: None,
                    action_points: Vec::new(),
                    is_generated: true,
                });
            }
        }

        if !loop_anim {
            let mut last_meta = self.metadata.frames.get(total - 1).cloned().unwrap_or_default();
            last_meta.linked_from = None;
            new_meta_frames.push(last_meta);
        }

        let total_new_frames = new_meta_frames.len();
        let inserted_count = total_new_frames.saturating_sub(total);

        // Update tag ranges
        let max_new = total_new_frames.saturating_sub(1);
        for tag in &mut self.metadata.tags {
            let old_end = tag.end_frame;
            tag.start_frame = (tag.start_frame * (n + 1)).min(max_new);
            tag.end_frame = if loop_anim && old_end + 1 >= total {
                (old_end * (n + 1) + n).min(max_new)
            } else {
                (old_end * (n + 1)).min(max_new)
            };
            if tag.end_frame < tag.start_frame {
                tag.end_frame = tag.start_frame;
            }
        }

        for layer in &mut self.metadata.layers {
            if !layer.cel_opacities.is_empty() {
                let mut new_cels = Vec::with_capacity(new_meta_frames.len());
                for i in 0..pairs_count {
                    let op = layer.cel_opacity(i);
                    for _ in 0..=n {
                        new_cels.push(op);
                    }
                }
                if !loop_anim {
                    new_cels.push(layer.cel_opacity(total - 1));
                }
                layer.cel_opacities = new_cels;
            }
        }
        let fw = self.metadata.frame_width.max(1);
        let fh = self.metadata.frame_height.max(1);
        let cols = self.metadata.columns.max(1);
        let target_frame_count = all_layer_frames.get(active_layer_idx).map(|v| v.len()).unwrap_or(0) as u32;
        let rows = target_frame_count.div_ceil(cols);
        if rows.saturating_mul(fh) > 8192 {
            let max_rows = (8192 / fh).max(1);
            let min_cols = target_frame_count.div_ceil(max_rows);
            let max_cols = (8192 / fw).max(1);
            self.metadata.columns = min_cols.min(max_cols);
        }

        if let Some(active_frames) = all_layer_frames.get(active_layer_idx) {
            self.rebuild_atlas_from_frames(active_frames);
        }
        for (idx, frames) in all_layer_frames.into_iter().enumerate() {
            if let Some(layer) = self.metadata.layers.get_mut(idx) {
                if layer.is_group {
                    layer.layer_rgba = None;
                    continue;
                }
            }
            let packed = self.pack_frames_into_atlas(&frames);
            if let Some(layer) = self.metadata.layers.get_mut(idx) {
                layer.layer_rgba = Some(packed);
            }
        }

        self.metadata.frames = new_meta_frames;
        self.metadata.frame_count = total_new_frames as u32;
        self.active_frame = 0;
        self.canvas_dirty = true;
        self.layers_dirty = true;
        inserted_count
    }


    pub fn create_linked_frame_after(&mut self, index: usize) {
        let total = self.metadata.frame_count.max(1) as usize;
        if total == 0 {
            return;
        }
        let safe_idx = index.min(total - 1);
        let root = self.get_link_group_root(safe_idx);
        let insert_pos = safe_idx + 1;

        let mut new_meta = FrameMeta {
            hold_multiplier: 1,
            linked_from: Some(root),
            action_points: Vec::new(),
            is_generated: false,
        };
        for ap_idx in 0..self.metadata.pivot.action_points.len() {
            if let Some((x, y)) = self.get_frame_action_point(safe_idx, ap_idx) {
                new_meta.action_points.push(ActionPointCoord {
                    name: self.metadata.pivot.action_points[ap_idx].name.clone(),
                    x,
                    y,
                });
            }
        }
        if insert_pos <= self.metadata.frames.len() {
            self.metadata.frames.insert(insert_pos, new_meta);
        }

        for meta in &mut self.metadata.frames {
            if let Some(target) = meta.linked_from {
                if target >= insert_pos {
                    meta.linked_from = Some(target + 1);
                }
            }
        }

        for tag in &mut self.metadata.tags {
            if tag.start_frame > safe_idx {
                tag.start_frame += 1;
            }
            if tag.end_frame >= safe_idx {
                tag.end_frame += 1;
            }
        }

        self.active_frame = insert_pos;
        sync_cel_opacities_insert(&mut self.metadata.layers, insert_pos, 1, Some(safe_idx));
        self.transform_all_layers_frames(|frames_img| {
            if !frames_img.is_empty() {
                let s = safe_idx.min(frames_img.len() - 1);
                let cloned_img = frames_img[s].clone();
                frames_img.insert(s + 1, cloned_img);
            }
        });
    }

    pub fn unlink_frame(&mut self, index: usize) {
        if index >= self.metadata.frames.len() {
            return;
        }
        // If `index` is the root of a link group, promote its first child to root and reparent siblings.
        if let Some(new_root) = self
            .metadata
            .frames
            .iter()
            .position(|m| m.linked_from == Some(index))
        {
            self.metadata.frames[new_root].linked_from = None;
            for (i, meta) in self.metadata.frames.iter_mut().enumerate() {
                if i != new_root && meta.linked_from == Some(index) {
                    meta.linked_from = Some(new_root);
                }
            }
        }
        self.metadata.frames[index].linked_from = None;
        self.has_unsaved_changes = true;
    }

    /// Links `source_frame` to share pixel content with `target_frame`.
    pub fn link_frame_to(&mut self, source_frame: usize, target_frame: usize) {
        let total_frames = self.metadata.frame_count as usize;
        if source_frame >= total_frames || target_frame >= total_frames || source_frame == target_frame {
            return;
        }
        let root = self.get_link_group_root(target_frame);
        if root == source_frame {
            return;
        }
        for (idx, meta) in self.metadata.frames.iter_mut().enumerate() {
            if idx != root && meta.linked_from == Some(source_frame) {
                meta.linked_from = Some(root);
            }
        }
        if let Some(meta) = self.metadata.frames.get_mut(source_frame) {
            meta.linked_from = Some(root);
        }
        self.sync_linked_frames(root);
        self.canvas_dirty = true;
        self.has_unsaved_changes = true;
    }

    /// Returns true if `frame_idx` is linked to or shares artwork with any other frame.
    pub fn is_frame_linked(&self, frame_idx: usize) -> bool {
        if let Some(meta) = self.metadata.frames.get(frame_idx) {
            if meta.linked_from.is_some() {
                return true;
            }
        }
        self.metadata
            .frames
            .iter()
            .any(|m| m.linked_from == Some(frame_idx))
    }

    /// Returns the root frame index of the link group for `frame_idx`.
    pub fn get_link_group_root(&self, frame_idx: usize) -> usize {
        if let Some(meta) = self.metadata.frames.get(frame_idx) {
            if let Some(target) = meta.linked_from {
                if target < self.metadata.frame_count as usize && target != frame_idx {
                    return target;
                }
            }
        }
        frame_idx
    }

    /// Synchronizes pixel artwork from `source_frame` to all other frames linked in its group.
    pub fn sync_linked_frames(&mut self, source_frame: usize) -> bool {
        let total_frames = self.metadata.frame_count as usize;
        if source_frame >= total_frames || self.metadata.frames.len() < total_frames {
            return false;
        }
        if !self.is_frame_linked(source_frame) {
            return false;
        }
        let root = self.get_link_group_root(source_frame);
        let fw = self.metadata.frame_width.max(1);
        let fh = self.metadata.frame_height.max(1);
        let (src_ox, src_oy) = self.metadata.frame_origin(source_frame);

        let mut src_img = RgbaImage::from_pixel(fw, fh, Rgba([0, 0, 0, 0]));
        for y in 0..fh {
            for x in 0..fw {
                let ax = src_ox + x;
                let ay = src_oy + y;
                if ax < self.atlas_rgba.width() && ay < self.atlas_rgba.height() {
                    src_img.put_pixel(x, y, *self.atlas_rgba.get_pixel(ax, ay));
                }
            }
        }

        let mut target_frames = Vec::new();
        for idx in 0..total_frames {
            if idx == source_frame {
                continue;
            }
            let idx_root = self.get_link_group_root(idx);
            if idx_root == root || (idx == root && self.get_link_group_root(source_frame) == root) {
                target_frames.push((idx, self.metadata.frame_origin(idx)));
            }
        }

        let mut changed = false;
        for &(_idx, (dst_ox, dst_oy)) in &target_frames {
            for y in 0..fh {
                for x in 0..fw {
                    let dax = dst_ox + x;
                    let day = dst_oy + y;
                    if dax < self.atlas_rgba.width() && day < self.atlas_rgba.height() {
                        let sp = *src_img.get_pixel(x, y);
                        if *self.atlas_rgba.get_pixel(dax, day) != sp {
                            self.atlas_rgba.put_pixel(dax, day, sp);
                            changed = true;
                        }
                    }
                }
            }
        }

        // Sync all non-active layers
        let active_idx = self.metadata.active_layer.min(self.metadata.layers.len().saturating_sub(1));
        for (l_idx, layer) in self.metadata.layers.iter_mut().enumerate() {
            if l_idx == active_idx {
                continue;
            }
            if let Some(ref mut l_img) = layer.layer_rgba {
                let mut layer_src = RgbaImage::from_pixel(fw, fh, Rgba([0, 0, 0, 0]));
                for y in 0..fh {
                    for x in 0..fw {
                        let ax = src_ox + x;
                        let ay = src_oy + y;
                        if ax < l_img.width() && ay < l_img.height() {
                            layer_src.put_pixel(x, y, *l_img.get_pixel(ax, ay));
                        }
                    }
                }
                for &(_idx, (dst_ox, dst_oy)) in &target_frames {
                    for y in 0..fh {
                        for x in 0..fw {
                            let dax = dst_ox + x;
                            let day = dst_oy + y;
                            if dax < l_img.width() && day < l_img.height() {
                                let sp = *layer_src.get_pixel(x, y);
                                if *l_img.get_pixel(dax, day) != sp {
                                    l_img.put_pixel(dax, day, sp);
                                    changed = true;
                                    self.layers_dirty = true;
                                }
                            }
                        }
                    }
                }
            }
        }

        changed
    }

    /// Deletes the frame at `index` if there are at least 2 frames.
    pub fn delete_frame_at(&mut self, index: usize) -> bool {
        if self.metadata.frame_count <= 1 {
            return false;
        }
        let total = self.metadata.frame_count as usize;
        if index >= total {
            return false;
        }
        if index < self.metadata.frames.len() {
            self.metadata.frames.remove(index);
        }

        let mut promoted_root: Option<usize> = None;
        for (i, meta) in self.metadata.frames.iter_mut().enumerate() {
            if let Some(target) = meta.linked_from {
                if target == index {
                    if let Some(new_root) = promoted_root {
                        meta.linked_from = Some(new_root);
                    } else {
                        meta.linked_from = None;
                        promoted_root = Some(i);
                    }
                } else if target > index {
                    meta.linked_from = Some(target - 1);
                }
            }
        }

        for tag in &mut self.metadata.tags {
            if tag.start_frame > index {
                tag.start_frame = tag.start_frame.saturating_sub(1);
            }
            if tag.end_frame >= index && tag.end_frame > 0 {
                tag.end_frame = tag.end_frame.saturating_sub(1);
            }
        }

        self.active_frame = index.min(total.saturating_sub(2));
        sync_cel_opacities_remove(&mut self.metadata.layers, index);
        self.transform_all_layers_frames(|frames_img| {
            if index < frames_img.len() && frames_img.len() > 1 {
                frames_img.remove(index);
            }
        });
        true
    }

    /// Swaps two frames `idx_a` and `idx_b` in both the pixel atlas and frame metadata list.
    pub fn swap_frames(&mut self, idx_a: usize, idx_b: usize) -> bool {
        let total = self.metadata.frame_count as usize;
        if idx_a >= total || idx_b >= total || idx_a == idx_b {
            return false;
        }
        if idx_a < self.metadata.frames.len() && idx_b < self.metadata.frames.len() {
            self.metadata.frames.swap(idx_a, idx_b);
            for meta in &mut self.metadata.frames {
                if let Some(target) = meta.linked_from {
                    if target == idx_a {
                        meta.linked_from = Some(idx_b);
                    } else if target == idx_b {
                        meta.linked_from = Some(idx_a);
                    }
                }
            }
        }
        self.active_frame = idx_b;
        sync_cel_opacities_swap(&mut self.metadata.layers, idx_a, idx_b);
        self.transform_all_layers_frames(|frames_img| {
            if idx_a < frames_img.len() && idx_b < frames_img.len() {
                frames_img.swap(idx_a, idx_b);
            }
        });
        true
    }

    /// Dynamically changes the column/row layout of the atlas while preserving frame order.
    pub fn regrid_atlas(&mut self, new_columns: u32) {
        self.ensure_layers_initialized();
        self.sync_active_layer();
        let all_layer_frames: Vec<Vec<RgbaImage>> = self
            .metadata
            .layers
            .iter()
            .map(|l| {
                let buf = l.layer_rgba.as_ref().unwrap_or(&self.atlas_rgba);
                self.extract_frames_from_atlas(buf)
            })
            .collect();

        self.metadata.columns = new_columns.clamp(1, self.metadata.frame_count.max(1));
        let active_idx = self
            .metadata
            .active_layer
            .min(all_layer_frames.len().saturating_sub(1));
        if let Some(active_frames) = all_layer_frames.get(active_idx) {
            self.rebuild_atlas_from_frames(active_frames);
        }
        for (idx, frames) in all_layer_frames.into_iter().enumerate() {
            let packed = self.pack_frames_into_atlas(&frames);
            if let Some(layer) = self.metadata.layers.get_mut(idx) {
                layer.layer_rgba = Some(packed);
            }
        }
        if let Some(active_img) = self
            .metadata
            .layers
            .get(active_idx)
            .and_then(|l| l.layer_rgba.clone())
        {
            self.atlas_rgba = active_img;
        }
        self.canvas_dirty = true;
        self.layers_dirty = true;
        self.has_unsaved_changes = true;
    }

    /// Resizes all frames to `(new_w, new_h)` aligned to a 3×3 anchor `(anchor_col: 0..=2, anchor_row: 0..=2)`.
    pub fn resize_frames_9grid(&mut self, new_w: u32, new_h: u32, anchor_col: u8, anchor_row: u8) {
        let nw = new_w.clamp(1, 2048);
        let nh = new_h.clamp(1, 2048);
        let ow = self.metadata.frame_width.max(1);
        let oh = self.metadata.frame_height.max(1);
        if nw == ow && nh == oh {
            return;
        }

        let offset_x = match anchor_col {
            0 => 0,
            1 => (nw as i32 - ow as i32) / 2,
            _ => nw as i32 - ow as i32,
        };
        let offset_y = match anchor_row {
            0 => 0,
            1 => (nh as i32 - oh as i32) / 2,
            _ => nh as i32 - oh as i32,
        };

        self.ensure_layers_initialized();
        self.sync_active_layer();
        let all_layer_frames: Vec<Vec<RgbaImage>> = self
            .metadata
            .layers
            .iter()
            .map(|l| {
                let buf = l.layer_rgba.as_ref().unwrap_or(&self.atlas_rgba);
                let old_frames = self.extract_frames_from_atlas(buf);
                old_frames
                    .into_iter()
                    .map(|old_buf| {
                        let mut resized = RgbaImage::from_pixel(nw, nh, Rgba([0, 0, 0, 0]));
                        for y in 0..(oh as i32) {
                            for x in 0..(ow as i32) {
                                let dx = x + offset_x;
                                let dy = y + offset_y;
                                if dx >= 0 && dy >= 0 && (dx as u32) < nw && (dy as u32) < nh {
                                    resized.put_pixel(
                                        dx as u32,
                                        dy as u32,
                                        *old_buf.get_pixel(x as u32, y as u32),
                                    );
                                }
                            }
                        }
                        resized
                    })
                    .collect()
            })
            .collect();

        self.metadata.frame_width = nw;
        self.metadata.frame_height = nh;
        self.metadata.pivot.origin_x += offset_x;
        self.metadata.pivot.origin_y += offset_y;
        for pt in &mut self.metadata.pivot.action_points {
            pt.x += offset_x;
            pt.y += offset_y;
        }
        for frame_meta in &mut self.metadata.frames {
            for pt in &mut frame_meta.action_points {
                pt.x += offset_x;
                pt.y += offset_y;
            }
        }

        let active_idx = self
            .metadata
            .active_layer
            .min(all_layer_frames.len().saturating_sub(1));
        if let Some(active_frames) = all_layer_frames.get(active_idx) {
            self.rebuild_atlas_from_frames(active_frames);
        }
        for (idx, frames) in all_layer_frames.into_iter().enumerate() {
            let packed = self.pack_frames_into_atlas(&frames);
            if let Some(layer) = self.metadata.layers.get_mut(idx) {
                layer.layer_rgba = Some(packed);
            }
        }
        if let Some(active_img) = self
            .metadata
            .layers
            .get(active_idx)
            .and_then(|l| l.layer_rgba.clone())
        {
            self.atlas_rgba = active_img;
        }
        self.canvas_dirty = true;
        self.layers_dirty = true;
        self.has_unsaved_changes = true;
    }

    /// Automatically trims transparent borders around all frames, adjusting frame dimensions
    /// and shifting origin / action points accordingly. Returns `true` if any cropping took place.
    pub fn auto_crop_canvas(&mut self) -> bool {
        let frame_count = self.metadata.frame_count as usize;
        if frame_count == 0 {
            return false;
        }

        self.ensure_layers_initialized();
        self.sync_active_layer();

        let ow = self.metadata.frame_width.max(1);
        let oh = self.metadata.frame_height.max(1);
        let active_idx = self
            .metadata
            .active_layer
            .min(self.metadata.layers.len().saturating_sub(1));

        let mut min_x = u32::MAX;
        let mut min_y = u32::MAX;
        let mut max_x = 0u32;
        let mut max_y = 0u32;
        let mut has_any_pixels = false;

        for (l_idx, layer) in self.metadata.layers.iter().enumerate() {
            let buf = if l_idx == active_idx {
                &self.atlas_rgba
            } else if let Some(ref l_rgba) = layer.layer_rgba {
                l_rgba
            } else {
                continue;
            };
            for f_idx in 0..frame_count {
                let (ox, oy) = self.metadata.frame_origin(f_idx);
                for y in 0..oh {
                    for x in 0..ow {
                        let ax = ox + x;
                        let ay = oy + y;
                        if ax < buf.width() && ay < buf.height() && buf.get_pixel(ax, ay)[3] > 0 {
                            has_any_pixels = true;
                            min_x = min_x.min(x);
                            min_y = min_y.min(y);
                            max_x = max_x.max(x);
                            max_y = max_y.max(y);
                        }
                    }
                }
            }
        }

        if !has_any_pixels {
            return false;
        }

        let nw = max_x - min_x + 1;
        let nh = max_y - min_y + 1;

        if min_x == 0 && min_y == 0 && nw == ow && nh == oh {
            return false;
        }

        let all_layer_frames: Vec<Vec<RgbaImage>> = self
            .metadata
            .layers
            .iter()
            .map(|l| {
                let buf = l.layer_rgba.as_ref().unwrap_or(&self.atlas_rgba);
                let l_frames = self.extract_frames_from_atlas(buf);
                l_frames
                    .into_iter()
                    .map(|old_buf| {
                        let mut cropped = RgbaImage::from_pixel(nw, nh, Rgba([0, 0, 0, 0]));
                        for y in 0..nh {
                            for x in 0..nw {
                                let ox = min_x + x;
                                let oy = min_y + y;
                                if ox < old_buf.width() && oy < old_buf.height() {
                                    cropped.put_pixel(x, y, *old_buf.get_pixel(ox, oy));
                                }
                            }
                        }
                        cropped
                    })
                    .collect()
            })
            .collect();

        let offset_x = -(min_x as i32);
        let offset_y = -(min_y as i32);

        self.metadata.frame_width = nw;
        self.metadata.frame_height = nh;
        self.metadata.pivot.origin_x += offset_x;
        self.metadata.pivot.origin_y += offset_y;
        for pt in &mut self.metadata.pivot.action_points {
            pt.x += offset_x;
            pt.y += offset_y;
        }
        for frame_meta in &mut self.metadata.frames {
            for pt in &mut frame_meta.action_points {
                pt.x += offset_x;
                pt.y += offset_y;
            }
        }

        let active_idx = self
            .metadata
            .active_layer
            .min(all_layer_frames.len().saturating_sub(1));
        if let Some(active_frames) = all_layer_frames.get(active_idx) {
            self.rebuild_atlas_from_frames(active_frames);
        }
        for (idx, frames) in all_layer_frames.into_iter().enumerate() {
            let packed = self.pack_frames_into_atlas(&frames);
            if let Some(layer) = self.metadata.layers.get_mut(idx) {
                layer.layer_rgba = Some(packed);
            }
        }
        if let Some(active_img) = self
            .metadata
            .layers
            .get(active_idx)
            .and_then(|l| l.layer_rgba.clone())
        {
            self.atlas_rgba = active_img;
        }
        self.canvas_dirty = true;
        self.layers_dirty = true;
        self.has_unsaved_changes = true;
        true
    }

    /// Slices an external sprite sheet `src` using custom frame dimensions, outer margin, and spacing,
    /// filtering by `selected_indices` if provided, and repackages the extracted frames into a clean `Project`.
    #[allow(clippy::too_many_arguments)]
    pub fn from_sliced_sheet_selected(
        project_name: String,
        src: &RgbaImage,
        frame_w: u32,
        frame_h: u32,
        margin_x: u32,
        margin_y: u32,
        spacing_x: u32,
        spacing_y: u32,
        target_columns: u32,
        selected_indices: Option<&[bool]>,
    ) -> Self {
        let fw = frame_w.max(1);
        let fh = frame_h.max(1);
        let step_x = fw.saturating_add(spacing_x).max(1);
        let step_y = fh.saturating_add(spacing_y).max(1);

        let mut frames = Vec::new();
        let mut y = margin_y;
        let mut idx = 0;
        while y.saturating_add(fh) <= src.height() {
            let mut x = margin_x;
            while x.saturating_add(fw) <= src.width() {
                let keep = match selected_indices {
                    Some(flags) => flags.get(idx).copied().unwrap_or(true),
                    None => true,
                };
                if keep {
                    let mut cell = RgbaImage::from_pixel(fw, fh, Rgba([0, 0, 0, 0]));
                    for ly in 0..fh {
                        for lx in 0..fw {
                            cell.put_pixel(lx, ly, *src.get_pixel(x + lx, y + ly));
                        }
                    }
                    frames.push(cell);
                }
                idx += 1;
                x = x.saturating_add(step_x);
            }
            y = y.saturating_add(step_y);
        }

        if frames.is_empty() {
            let mut fallback = RgbaImage::from_pixel(fw, fh, Rgba([0, 0, 0, 0]));
            let cw = fw.min(src.width());
            let ch = fh.min(src.height());
            for ly in 0..ch {
                for lx in 0..cw {
                    fallback.put_pixel(lx, ly, *src.get_pixel(lx, ly));
                }
            }
            frames.push(fallback);
        }

        let count = frames.len() as u32;
        let cols = target_columns.clamp(1, count.max(1));
        let meta = ProjectMetadata::new_config(project_name, fw, fh, count, cols, None);
        let mut proj = Self::new(meta);
        proj.has_unsaved_changes = true;
        proj.rebuild_atlas_from_frames(&frames);

        let limit = proj
            .metadata
            .target_color_limit
            .map(|l| l as usize)
            .unwrap_or(1024);
        let extracted = proj.extract_unique_colors(limit);
        if !extracted.is_empty() {
            proj.metadata.palette.colors = extracted.clone();
            if let Some(first_swap) = proj.metadata.palette.swaps.first_mut() {
                first_swap.colors = extracted;
            }
        }
        proj
    }

    /// Slices an external sprite sheet `src` using custom frame dimensions, outer margin, and spacing,
    /// and repackages the extracted frames into a clean `Project`.
    #[allow(dead_code, clippy::too_many_arguments)]
    pub fn from_sliced_sheet(
        project_name: String,
        src: &RgbaImage,
        frame_w: u32,
        frame_h: u32,
        margin_x: u32,
        margin_y: u32,
        spacing_x: u32,
        spacing_y: u32,
        target_columns: u32,
    ) -> Self {
        Self::from_sliced_sheet_selected(
            project_name,
            src,
            frame_w,
            frame_h,
            margin_x,
            margin_y,
            spacing_x,
            spacing_y,
            target_columns,
            None,
        )
    }

    /// Extracts a single frame as an isolated `RgbaImage`.
    pub fn export_single_frame_rgba(&self, frame_index: usize) -> RgbaImage {
        let composited = self.composited_atlas_rgba();
        let fw = self.metadata.frame_width.max(1);
        let fh = self.metadata.frame_height.max(1);
        let (ox, oy) = self.metadata.frame_origin(frame_index);
        let mut out = RgbaImage::from_pixel(fw, fh, Rgba([0, 0, 0, 0]));
        for y in 0..fh {
            for x in 0..fw {
                let ax = ox + x;
                let ay = oy + y;
                if ax < composited.width() && ay < composited.height() {
                    out.put_pixel(x, y, *composited.get_pixel(ax, ay));
                }
            }
        }
        out
    }

    /// Completely replaces the pixel buffer of `frame_index` with `incoming` (centered or top-left blitted)
    /// and appends any new opaque colors into the project palette.
    pub fn replace_single_frame_rgba(&mut self, frame_index: usize, incoming: &RgbaImage) -> bool {
        let total = self.metadata.frame_count.max(1) as usize;
        if frame_index >= total {
            return false;
        }
        let fw = self.metadata.frame_width.max(1);
        let fh = self.metadata.frame_height.max(1);
        let (ox, oy) = self.metadata.frame_origin(frame_index);

        for y in 0..fh {
            for x in 0..fw {
                let ax = ox + x;
                let ay = oy + y;
                if ax < self.atlas_rgba.width() && ay < self.atlas_rgba.height() {
                    let px = if x < incoming.width() && y < incoming.height() {
                        *incoming.get_pixel(x, y)
                    } else {
                        Rgba([0, 0, 0, 0])
                    };
                    self.atlas_rgba.put_pixel(ax, ay, px);
                    if px[3] > 0 {
                        let col = [px[0], px[1], px[2], 255];
                        if !self.metadata.palette.colors.contains(&col)
                            && self.metadata.palette.colors.len() < 256
                        {
                            self.metadata.palette.colors.push(col);
                        }
                    }
                }
            }
        }
        self.sync_linked_frames(frame_index);
        self.canvas_dirty = true;
        self.layers_dirty = true;
        self.has_unsaved_changes = true;
        true
    }

    /// Builds a new animation `Project` from an ordered sequence of individual frame images.
    pub fn from_frame_sequence(project_name: String, frames: &[RgbaImage]) -> Option<Self> {
        if frames.is_empty() {
            return None;
        }
        let fw = frames.iter().map(|f| f.width()).max().unwrap_or(32).max(1);
        let fh = frames.iter().map(|f| f.height()).max().unwrap_or(32).max(1);
        let count = frames.len() as u32;
        let cols = count.clamp(1, 8);

        let mut padded_frames = Vec::with_capacity(frames.len());
        for src in frames {
            let mut cell = RgbaImage::from_pixel(fw, fh, Rgba([0, 0, 0, 0]));
            for y in 0..src.height().min(fh) {
                for x in 0..src.width().min(fw) {
                    cell.put_pixel(x, y, *src.get_pixel(x, y));
                }
            }
            padded_frames.push(cell);
        }

        let meta = ProjectMetadata::new_config(project_name, fw, fh, count, cols, None);
        let mut proj = Self::new(meta);
        proj.rebuild_atlas_from_frames(&padded_frames);

        let limit = proj
            .metadata
            .target_color_limit
            .map(|l| l as usize)
            .unwrap_or(1024);
        let extracted = proj.extract_unique_colors(limit);
        if !extracted.is_empty() {
            proj.metadata.palette.colors = extracted.clone();
            if let Some(first_swap) = proj.metadata.palette.swaps.first_mut() {
                first_swap.colors = extracted;
            }
        }
        Some(proj)
    }

    /// Returns the resolved `(x, y)` coordinates of action point `ap_idx` on `frame_idx`.
    pub fn get_frame_action_point(&self, frame_idx: usize, ap_idx: usize) -> Option<(i32, i32)> {
        self.metadata.get_frame_action_point(frame_idx, ap_idx)
    }

    /// Sets the `(x, y)` coordinates of action point `ap_idx` for a specific `frame_idx`.
    /// Materializes any missing per-frame action point entries across all frames so other frames
    /// keep their existing positions undisturbed.
    pub fn set_frame_action_point(&mut self, frame_idx: usize, ap_idx: usize, x: i32, y: i32) -> bool {
        let (ap_name, default_x, default_y) = match self.metadata.pivot.action_points.get(ap_idx) {
            Some(ap) => (ap.name.clone(), ap.x, ap.y),
            None => return false,
        };

        let total_frames = self.metadata.frame_count.max(1) as usize;
        while self.metadata.frames.len() < total_frames {
            self.metadata.frames.push(FrameMeta::default());
        }

        let mut changed = false;
        for (idx, frame_meta) in self.metadata.frames.iter_mut().enumerate() {
            if idx == frame_idx {
                if let Some(coord) = frame_meta
                    .action_points
                    .iter_mut()
                    .find(|c| c.name == ap_name)
                {
                    if coord.x != x || coord.y != y {
                        coord.x = x;
                        coord.y = y;
                        changed = true;
                    }
                } else {
                    if default_x != x || default_y != y {
                        changed = true;
                    }
                    frame_meta.action_points.push(ActionPointCoord {
                        name: ap_name.clone(),
                        x,
                        y,
                    });
                }
            } else if !frame_meta.action_points.iter().any(|c| c.name == ap_name) {
                frame_meta.action_points.push(ActionPointCoord {
                    name: ap_name.clone(),
                    x: default_x,
                    y: default_y,
                });
            }
        }

        if frame_idx == 0 {
            if let Some(ap) = self.metadata.pivot.action_points.get_mut(ap_idx) {
                ap.x = x;
                ap.y = y;
            }
        }

        if changed {
            self.has_unsaved_changes = true;
        }
        changed
    }

    /// Adds a new action point with a unique name and initializes its coordinates across all frames.
    /// Returns the index of the newly added action point.
    pub fn add_action_point(&mut self, base_name: &str, x: i32, y: i32, color: [u8; 4]) -> usize {
        let mut name = base_name.trim().to_string();
        if name.is_empty() {
            name = "action_point".to_string();
        }
        if self.metadata.pivot.action_points.iter().any(|p| p.name == name) {
            let mut suffix = 2;
            loop {
                let candidate = format!("{name}_{suffix}");
                if !self
                    .metadata
                    .pivot
                    .action_points
                    .iter()
                    .any(|p| p.name == candidate)
                {
                    name = candidate;
                    break;
                }
                suffix += 1;
            }
        }

        self.metadata.pivot.action_points.push(ActionPoint {
            name: name.clone(),
            x,
            y,
            color,
        });

        let total_frames = self.metadata.frame_count.max(1) as usize;
        while self.metadata.frames.len() < total_frames {
            self.metadata.frames.push(FrameMeta::default());
        }
        for frame_meta in &mut self.metadata.frames {
            frame_meta.action_points.retain(|c| c.name != name);
            frame_meta.action_points.push(ActionPointCoord {
                name: name.clone(),
                x,
                y,
            });
        }

        self.has_unsaved_changes = true;
        self.metadata.pivot.action_points.len() - 1
    }

    /// Renames action point `ap_idx` both in the global registry and across all per-frame entries.
    pub fn rename_action_point(&mut self, ap_idx: usize, new_name: String) -> bool {
        let trimmed = new_name.trim();
        if trimmed.is_empty() {
            return false;
        }
        let old_name = match self.metadata.pivot.action_points.get(ap_idx) {
            Some(ap) => ap.name.clone(),
            None => return false,
        };
        if old_name == trimmed {
            return false;
        }
        if self
            .metadata
            .pivot
            .action_points
            .iter()
            .enumerate()
            .any(|(i, p)| i != ap_idx && p.name == trimmed)
        {
            return false;
        }

        if let Some(ap) = self.metadata.pivot.action_points.get_mut(ap_idx) {
            ap.name = trimmed.to_string();
        }
        for frame_meta in &mut self.metadata.frames {
            for coord in &mut frame_meta.action_points {
                if coord.name == old_name {
                    coord.name = trimmed.to_string();
                }
            }
        }
        self.has_unsaved_changes = true;
        true
    }

    /// Removes action point `ap_idx` from the global registry and all per-frame entries.
    pub fn remove_action_point(&mut self, ap_idx: usize) -> bool {
        if ap_idx >= self.metadata.pivot.action_points.len() {
            return false;
        }
        let removed = self.metadata.pivot.action_points.remove(ap_idx);
        for frame_meta in &mut self.metadata.frames {
            frame_meta.action_points.retain(|c| c.name != removed.name);
        }
        self.has_unsaved_changes = true;
        true
    }

    /// Copies all action point coordinates from `frame_idx - 1` into `frame_idx`.
    pub fn copy_action_points_from_prev_frame(&mut self, frame_idx: usize) -> bool {
        if frame_idx == 0 || self.metadata.pivot.action_points.is_empty() {
            return false;
        }
        let prev_idx = frame_idx - 1;
        let mut any_changed = false;
        for ap_idx in 0..self.metadata.pivot.action_points.len() {
            if let Some((px, py)) = self.get_frame_action_point(prev_idx, ap_idx) {
                if self.set_frame_action_point(frame_idx, ap_idx, px, py) {
                    any_changed = true;
                }
            }
        }
        any_changed
    }

    /// Applies action point coordinates from `source_frame_idx` to all frames in the project.
    /// If `target_ap_idx` is `Some(idx)`, only that specific action point is propagated;
    /// otherwise all action points are propagated.
    pub fn apply_action_points_to_all_frames(
        &mut self,
        source_frame_idx: usize,
        target_ap_idx: Option<usize>,
    ) -> bool {
        if self.metadata.pivot.action_points.is_empty() {
            return false;
        }
        let total_frames = self.metadata.frame_count.max(1) as usize;
        while self.metadata.frames.len() < total_frames {
            self.metadata.frames.push(FrameMeta::default());
        }

        let indices: Vec<usize> = match target_ap_idx {
            Some(idx) if idx < self.metadata.pivot.action_points.len() => vec![idx],
            Some(_) => return false,
            None => (0..self.metadata.pivot.action_points.len()).collect(),
        };

        let mut any_changed = false;
        for ap_idx in indices {
            if let Some((sx, sy)) = self.get_frame_action_point(source_frame_idx, ap_idx) {
                if let Some(ap) = self.metadata.pivot.action_points.get_mut(ap_idx) {
                    if ap.x != sx || ap.y != sy {
                        ap.x = sx;
                        ap.y = sy;
                        any_changed = true;
                    }
                }
                for f_idx in 0..total_frames {
                    if self.set_frame_action_point(f_idx, ap_idx, sx, sy) {
                        any_changed = true;
                    }
                }
            }
        }
        if any_changed {
            self.has_unsaved_changes = true;
        }
        any_changed
    }
}

#[derive(Debug, Clone)]
pub(crate) struct LayerTreeNode {
    pub idx: usize,
    pub children: Vec<LayerTreeNode>,
}

pub(crate) fn build_layer_tree(layers: &[LayerMeta]) -> Vec<LayerTreeNode> {
    const MAX_LAYER_GROUP_DEPTH: usize = 32;
    fn parse_slice(
        layers: &[LayerMeta],
        pos: &mut usize,
        min_level: u16,
        depth: usize,
    ) -> Vec<LayerTreeNode> {
        let mut nodes = Vec::new();
        while *pos < layers.len() {
            let level = layers[*pos].child_level;
            if level < min_level {
                break;
            }
            let idx = *pos;
            let is_group = layers[idx].is_group;
            *pos += 1;
            let children = if is_group && depth < MAX_LAYER_GROUP_DEPTH && level < u16::MAX {
                parse_slice(layers, pos, level.saturating_add(1), depth + 1)
            } else {
                Vec::new()
            };
            nodes.push(LayerTreeNode { idx, children });
        }
        nodes
    }
    let mut pos = 0;
    parse_slice(layers, &mut pos, 0, 0)
}

fn sync_cel_opacities_insert(
    layers: &mut [LayerMeta],
    insert_pos: usize,
    count: usize,
    copy_from: Option<usize>,
) {
    for layer in layers {
        if layer.cel_opacities.is_empty() {
            continue;
        }
        let val = copy_from
            .and_then(|src| layer.cel_opacities.get(src).copied())
            .unwrap_or(1.0);
        if insert_pos >= layer.cel_opacities.len() {
            if (val - 1.0).abs() < 1e-4 {
                continue;
            }
            layer.cel_opacities.resize(insert_pos, 1.0);
        }
        for k in 0..count {
            layer.cel_opacities.insert(insert_pos + k, val);
        }
    }
}

fn sync_cel_opacities_remove(layers: &mut [LayerMeta], index: usize) {
    for layer in layers {
        if index < layer.cel_opacities.len() {
            layer.cel_opacities.remove(index);
            if layer.cel_opacities.iter().all(|&o| (o - 1.0).abs() < 1e-4) {
                layer.cel_opacities.clear();
            }
        }
    }
}

fn sync_cel_opacities_swap(layers: &mut [LayerMeta], idx_a: usize, idx_b: usize) {
    for layer in layers {
        if layer.cel_opacities.is_empty() {
            continue;
        }
        let max_idx = idx_a.max(idx_b);
        if max_idx >= layer.cel_opacities.len() {
            layer.cel_opacities.resize(max_idx + 1, 1.0);
        }
        layer.cel_opacities.swap(idx_a, idx_b);
    }
}

#[inline]
fn lum(c: [f32; 3]) -> f32 {
    0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2]
}

#[inline]
fn sat(c: [f32; 3]) -> f32 {
    c[0].max(c[1]).max(c[2]) - c[0].min(c[1]).min(c[2])
}

#[inline]
fn clip_color(mut c: [f32; 3]) -> [f32; 3] {
    let l = lum(c);
    let n = c[0].min(c[1]).min(c[2]);
    let x = c[0].max(c[1]).max(c[2]);
    if n < 0.0 && (l - n) > 1e-6 {
        let denom = l - n;
        for ch in &mut c {
            *ch = l + ((*ch - l) * l) / denom;
        }
    }
    if x > 1.0 && (x - l) > 1e-6 {
        let denom = x - l;
        for ch in &mut c {
            *ch = l + ((*ch - l) * (1.0 - l)) / denom;
        }
    }
    c
}

#[inline]
fn set_lum(c: [f32; 3], l: f32) -> [f32; 3] {
    let d = l - lum(c);
    clip_color([c[0] + d, c[1] + d, c[2] + d])
}

#[inline]
fn set_sat(c: [f32; 3], s: f32) -> [f32; 3] {
    let mut order = [0usize, 1, 2];
    order.sort_by(|&a, &b| c[a].total_cmp(&c[b]));
    let (i_min, i_mid, i_max) = (order[0], order[1], order[2]);
    let mut out = [0.0f32; 3];
    if c[i_max] > c[i_min] {
        out[i_mid] = ((c[i_mid] - c[i_min]) * s) / (c[i_max] - c[i_min]);
        out[i_max] = s;
    }
    out[i_min] = 0.0;
    out
}

#[inline]
fn blend_channel(b: f32, s: f32, mode: BlendMode) -> f32 {
    match mode {
        BlendMode::Normal => s,
        BlendMode::Multiply => b * s,
        BlendMode::Screen => b + s - b * s,
        BlendMode::Overlay => blend_channel(s, b, BlendMode::HardLight),
        BlendMode::Darken => b.min(s),
        BlendMode::Lighten => b.max(s),
        BlendMode::Dodge => {
            if b <= 0.0 {
                0.0
            } else if s >= 1.0 {
                1.0
            } else {
                1.0_f32.min(b / (1.0 - s))
            }
        }
        BlendMode::Burn => {
            if b >= 1.0 {
                1.0
            } else if s <= 0.0 {
                0.0
            } else {
                1.0 - 1.0_f32.min((1.0 - b) / s)
            }
        }
        BlendMode::HardLight => {
            if s <= 0.5 {
                b * (2.0 * s)
            } else {
                let ss = 2.0 * s - 1.0;
                b + ss - b * ss
            }
        }
        BlendMode::SoftLight => {
            if s <= 0.5 {
                b - (1.0 - 2.0 * s) * b * (1.0 - b)
            } else {
                let d = if b <= 0.25 {
                    ((16.0 * b - 12.0) * b + 4.0) * b
                } else {
                    b.sqrt()
                };
                b + (2.0 * s - 1.0) * (d - b)
            }
        }
        BlendMode::Difference => (b - s).abs(),
        BlendMode::Exclusion => b + s - 2.0 * b * s,
        BlendMode::Hue | BlendMode::Saturation | BlendMode::Color | BlendMode::Luminosity => s,
    }
}

#[inline]
fn blend_rgb(cb: [f32; 3], cs: [f32; 3], mode: BlendMode) -> [f32; 3] {
    match mode {
        BlendMode::Hue => set_lum(set_sat(cs, sat(cb)), lum(cb)),
        BlendMode::Saturation => set_lum(set_sat(cb, sat(cs)), lum(cb)),
        BlendMode::Color => set_lum(cs, lum(cb)),
        BlendMode::Luminosity => set_lum(cb, lum(cs)),
        _ => [
            blend_channel(cb[0], cs[0], mode),
            blend_channel(cb[1], cs[1], mode),
            blend_channel(cb[2], cs[2], mode),
        ],
    }
}

/// Blends one straight-RGBA pixel `src` with `eff_opacity` over `dst` using W3C `mode`.
/// When `clip_to_dst_alpha` is true, destination alpha is preserved and transparent base pixels
/// remain unmodified (Source-Atop / clipping mask semantics).
#[inline]
pub fn blend_pixel_rgba(
    dst: [u8; 4],
    src: [u8; 4],
    eff_opacity: f32,
    mode: BlendMode,
    clip_to_dst_alpha: bool,
) -> [u8; 4] {
    let sa = (src[3] as f32 / 255.0) * eff_opacity.clamp(0.0, 1.0);
    if sa <= 0.0 {
        return dst;
    }
    let da = dst[3] as f32 / 255.0;
    if clip_to_dst_alpha {
        if da <= 0.0 {
            return dst;
        }
        let cb = [
            dst[0] as f32 / 255.0,
            dst[1] as f32 / 255.0,
            dst[2] as f32 / 255.0,
        ];
        let cs = [
            src[0] as f32 / 255.0,
            src[1] as f32 / 255.0,
            src[2] as f32 / 255.0,
        ];
        let b = blend_rgb(cb, cs, mode);
        return [
            ((cb[0] * (1.0 - sa) + b[0] * sa) * 255.0)
                .round()
                .clamp(0.0, 255.0) as u8,
            ((cb[1] * (1.0 - sa) + b[1] * sa) * 255.0)
                .round()
                .clamp(0.0, 255.0) as u8,
            ((cb[2] * (1.0 - sa) + b[2] * sa) * 255.0)
                .round()
                .clamp(0.0, 255.0) as u8,
            dst[3],
        ];
    }

    if da <= 0.0 {
        return [
            src[0],
            src[1],
            src[2],
            (sa * 255.0).round().clamp(0.0, 255.0) as u8,
        ];
    }
    let out_a = sa + da * (1.0 - sa);
    if out_a <= 0.0 {
        return [0, 0, 0, 0];
    }
    if mode == BlendMode::Normal {
        if sa >= 1.0 {
            return [src[0], src[1], src[2], 255];
        }
        let w_s = sa;
        let w_d = da * (1.0 - sa);
        return [
            (((src[0] as f32 * w_s) + (dst[0] as f32 * w_d)) / out_a)
                .round()
                .clamp(0.0, 255.0) as u8,
            (((src[1] as f32 * w_s) + (dst[1] as f32 * w_d)) / out_a)
                .round()
                .clamp(0.0, 255.0) as u8,
            (((src[2] as f32 * w_s) + (dst[2] as f32 * w_d)) / out_a)
                .round()
                .clamp(0.0, 255.0) as u8,
            (out_a * 255.0).round().clamp(0.0, 255.0) as u8,
        ];
    }
    let cb = [
        dst[0] as f32 / 255.0,
        dst[1] as f32 / 255.0,
        dst[2] as f32 / 255.0,
    ];
    let cs = [
        src[0] as f32 / 255.0,
        src[1] as f32 / 255.0,
        src[2] as f32 / 255.0,
    ];
    let b = blend_rgb(cb, cs, mode);
    let w_src = sa * (1.0 - da);
    let w_both = sa * da;
    let w_dst = da * (1.0 - sa);
    [
        (((w_src * cs[0] + w_both * b[0] + w_dst * cb[0]) / out_a) * 255.0)
            .round()
            .clamp(0.0, 255.0) as u8,
        (((w_src * cs[1] + w_both * b[1] + w_dst * cb[1]) / out_a) * 255.0)
            .round()
            .clamp(0.0, 255.0) as u8,
        (((w_src * cs[2] + w_both * b[2] + w_dst * cb[2]) / out_a) * 255.0)
            .round()
            .clamp(0.0, 255.0) as u8,
        (out_a * 255.0).round().clamp(0.0, 255.0) as u8,
    ]
}

#[allow(clippy::chunks_exact_to_as_chunks, clippy::manual_checked_ops)]
fn composite_atlas_images(
    dst: &mut RgbaImage,
    src: &RgbaImage,
    opacity: f32,
    mode: BlendMode,
    clip_to_dst_alpha: bool,
) {
    let opacity = opacity.clamp(0.0, 1.0);
    if opacity <= 0.0 {
        return;
    }
    let w = dst.width();
    let h = dst.height();
    let opacity_u32 = (opacity * 255.0).round() as u32;
    let is_full_opacity = opacity_u32 >= 255;

    if mode == BlendMode::Normal && !clip_to_dst_alpha && src.width() == w && src.height() == h {
        let src_bytes = src.as_raw();
        let dst_bytes: &mut [u8] = dst;
        for (dp, sp) in dst_bytes.chunks_exact_mut(4).zip(src_bytes.chunks_exact(4)) {
            let sa = if is_full_opacity {
                sp[3] as u32
            } else {
                ((sp[3] as u32) * opacity_u32 + 127) / 255
            };
            if sa == 0 {
                continue;
            }
            let da = dp[3] as u32;
            if da == 0 && is_full_opacity {
                dp.copy_from_slice(sp);
                continue;
            }
            if sa >= 255 {
                dp[0] = sp[0];
                dp[1] = sp[1];
                dp[2] = sp[2];
                dp[3] = 255;
                continue;
            }
            let inv_sa = 255 - sa;
            let out_a = sa + (da * inv_sa + 127) / 255;
            if out_a > 0 {
                let num_r = (sp[0] as u32) * sa + ((dp[0] as u32) * da * inv_sa + 127) / 255;
                let num_g = (sp[1] as u32) * sa + ((dp[1] as u32) * da * inv_sa + 127) / 255;
                let num_b = (sp[2] as u32) * sa + ((dp[2] as u32) * da * inv_sa + 127) / 255;
                dp[0] = ((num_r + out_a / 2) / out_a).min(255) as u8;
                dp[1] = ((num_g + out_a / 2) / out_a).min(255) as u8;
                dp[2] = ((num_b + out_a / 2) / out_a).min(255) as u8;
                dp[3] = out_a.min(255) as u8;
            }
        }
        return;
    }

    let cw = w.min(src.width());
    let ch = h.min(src.height());
    for y in 0..ch {
        for x in 0..cw {
            let sp = src.get_pixel(x, y).0;
            if sp[3] == 0 {
                continue;
            }
            let dp = dst.get_pixel(x, y).0;
            dst.put_pixel(
                x,
                y,
                Rgba(blend_pixel_rgba(dp, sp, opacity, mode, clip_to_dst_alpha)),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_frame_duplicate_and_reorder() {
        let meta = ProjectMetadata::new_config("anim".to_string(), 8, 8, 2, 2, None);
        let mut proj = Project::new(meta);
        proj.atlas_rgba.put_pixel(0, 0, Rgba([255, 0, 0, 255]));

        proj.duplicate_frame_at(0);
        assert_eq!(proj.metadata.frame_count, 3);
        assert_eq!(proj.active_frame, 1);

        let frames = proj.extract_all_frames();
        assert_eq!(*frames[1].get_pixel(0, 0), Rgba([255, 0, 0, 255]));

        assert!(proj.swap_frames(1, 2));
        let frames_after = proj.extract_all_frames();
        assert_eq!(*frames_after[2].get_pixel(0, 0), Rgba([255, 0, 0, 255]));

        assert!(proj.delete_frame_at(0));
        assert_eq!(proj.metadata.frame_count, 2);
    }

    #[test]
    fn test_bake_sketch_to_frame() {
        let meta = ProjectMetadata::new_config("bake_test".to_string(), 8, 8, 1, 1, None);
        let mut proj = Project::new(meta);
        let sketch = RgbaImage::from_pixel(32, 32, Rgba([189, 55, 68, 255]));
        proj.set_sketch_image(Some(sketch), None, None);

        let sel = SelectionMask::default();
        assert!(proj.bake_sketch_to_frame(0, false, &sel));
        assert_eq!(*proj.atlas_rgba.get_pixel(4, 4), Rgba([189, 55, 68, 255]));
    }

    #[test]
    fn test_bake_sketch_advanced_with_preset_palette_and_dither() {
        let meta = ProjectMetadata::new_config("bake_adv_test".to_string(), 8, 8, 1, 1, None);
        let mut proj = Project::new(meta);
        let sketch = RgbaImage::from_pixel(32, 32, Rgba([255, 255, 255, 255]));
        proj.set_sketch_image(Some(sketch), None, None);

        let sel = SelectionMask::default();
        let settings = BakeSketchSettings {
            palette_source: BakePaletteSource::Predefined(0), // e.g. Pico-8 or DB16
            dither_mode: PaletteDitherMode::Bayer4x4,
            dither_strength: 8.0,
            crisp_pixels_and_lines: true,
            ..Default::default()
        };
        assert!(proj.bake_sketch_advanced(0, &settings, &sel));
        assert_ne!(*proj.atlas_rgba.get_pixel(4, 4), Rgba([0, 0, 0, 0]));
    }

    #[test]
    fn test_bake_sketch_background_removal_and_atkinson() {
        let meta = ProjectMetadata::new_config("bake_bg_test".to_string(), 8, 8, 1, 1, None);
        let mut proj = Project::new(meta);
        let mut sketch = RgbaImage::from_pixel(32, 32, Rgba([0, 0, 0, 255])); // black bg
        for y in 10..22 {
            for x in 10..22 {
                sketch.put_pixel(x, y, Rgba([255, 0, 0, 255]));
            }
        }
        proj.set_sketch_image(Some(sketch), None, None);

        let sel = SelectionMask::default();
        let settings = BakeSketchSettings {
            remove_background: true,
            bg_color: [0, 0, 0],
            bg_tolerance: 10,
            bg_contiguous_only: true,
            dither_mode: PaletteDitherMode::Atkinson,
            ..Default::default()
        };
        assert!(proj.bake_sketch_advanced(0, &settings, &sel));
        assert_eq!(*proj.atlas_rgba.get_pixel(0, 0), Rgba([0, 0, 0, 0]));
        assert_ne!(*proj.atlas_rgba.get_pixel(4, 4), Rgba([0, 0, 0, 0]));
    }

    #[test]
    fn test_bake_sketch_background_removal_on_pixelated_quantized_grid() {
        let meta = ProjectMetadata::new_config("bake_quant_bg_test".to_string(), 4, 4, 1, 1, None);
        let mut proj = Project::new(meta);
        // Palette with pure black and pure red
        proj.metadata.palette.colors = vec![[0, 0, 0, 255], [255, 0, 0, 255]];

        // Sketch has noisy dark grey background [12, 10, 14] and red center [250, 5, 5]
        let mut sketch = RgbaImage::from_pixel(16, 16, Rgba([12, 10, 14, 255]));
        for y in 4..12 {
            for x in 4..12 {
                sketch.put_pixel(x, y, Rgba([250, 5, 5, 255]));
            }
        }
        proj.set_sketch_image(Some(sketch), None, None);

        let sel = SelectionMask::default();
        let settings = BakeSketchSettings {
            palette_source: BakePaletteSource::ActivePalette,
            remove_background: true,
            bg_color: [0, 0, 0], // exact black
            bg_tolerance: 0,     // 0 tolerance! on original sketch [12, 10, 14] wouldn't match, but on quantized grid it's [0, 0, 0]!
            bg_contiguous_only: true,
            dither_mode: PaletteDitherMode::None,
            ..Default::default()
        };
        assert!(proj.bake_sketch_advanced(0, &settings, &sel));
        // Outer pixel was quantized to [0, 0, 0, 255] then removed by background removal
        assert_eq!(*proj.atlas_rgba.get_pixel(0, 0), Rgba([0, 0, 0, 0]));
        // Inner pixel was quantized to red and preserved
        assert_eq!(*proj.atlas_rgba.get_pixel(2, 2), Rgba([255, 0, 0, 255]));
    }

    #[test]
    fn test_bake_sketch_cache_hit_and_invalidation() {
        let meta = ProjectMetadata::new_config("bake_cache_test".to_string(), 8, 8, 1, 1, None);
        let mut proj = Project::new(meta);
        let mut sketch = RgbaImage::from_pixel(16, 16, Rgba([100, 150, 200, 255]));
        sketch.put_pixel(4, 4, Rgba([255, 50, 50, 255]));
        proj.set_sketch_image(Some(sketch), None, None);

        assert!(proj.sketch_sample_cache.is_none());

        let sel = SelectionMask::default();
        let settings = BakeSketchSettings::default();

        // First bake: populates cache
        assert!(proj.bake_sketch_advanced(0, &settings, &sel));
        assert!(proj.sketch_sample_cache.is_some());
        let cached_grid = proj.sketch_sample_cache.as_ref().unwrap().grid.clone();

        // Second bake with different brightness: should reuse cached sample grid!
        let mut settings_bright = settings.clone();
        settings_bright.brightness = 25;
        assert!(proj.bake_sketch_advanced(0, &settings_bright, &sel));
        assert!(proj.sketch_sample_cache.is_some());
        assert_eq!(proj.sketch_sample_cache.as_ref().unwrap().grid, cached_grid);

        // Modifying transform (e.g. rotation): should recompute cache
        let old_transform_key = proj.sketch_sample_cache.as_ref().unwrap().transform_key;
        proj.metadata.sketch.rotation_deg = 45.0;
        assert!(proj.bake_sketch_advanced(0, &settings, &sel));
        assert!(proj.sketch_sample_cache.is_some());
        assert_ne!(proj.sketch_sample_cache.as_ref().unwrap().transform_key, old_transform_key);
    }

    #[test]
    fn test_from_sliced_sheet_selected_subset() {
        let mut sheet = RgbaImage::from_pixel(32, 16, Rgba([0, 0, 0, 0]));
        // Paint pixel in left frame (frame 0)
        sheet.put_pixel(0, 0, Rgba([255, 0, 0, 255]));
        // Paint pixel in right frame (frame 1)
        sheet.put_pixel(16, 0, Rgba([0, 255, 0, 255]));

        let flags = vec![false, true]; // keep only frame 1
        let proj = Project::from_sliced_sheet_selected(
            "slice_test".to_string(),
            &sheet,
            16,
            16,
            0,
            0,
            0,
            0,
            1,
            Some(&flags),
        );

        assert_eq!(proj.metadata.frame_count, 1);
        assert_eq!(*proj.atlas_rgba.get_pixel(0, 0), Rgba([0, 255, 0, 255]));
        assert!(proj.has_unsaved_changes);
    }

    #[test]
    fn test_auto_crop_canvas() {
        let meta = ProjectMetadata::new_config("crop_test".to_string(), 16, 16, 1, 1, None);
        let mut proj = Project::new(meta);
        // Canvas is completely blank: auto_crop should return false
        assert!(!proj.auto_crop_canvas());

        // Paint a 4x4 block from (4, 4) to (7, 7)
        for y in 4..8 {
            for x in 4..8 {
                proj.atlas_rgba.put_pixel(x, y, Rgba([255, 128, 0, 255]));
            }
        }

        proj.metadata.pivot.origin_x = 8;
        proj.metadata.pivot.origin_y = 8;

        assert!(proj.auto_crop_canvas());
        // New frame size should be 4x4
        assert_eq!(proj.metadata.frame_width, 4);
        assert_eq!(proj.metadata.frame_height, 4);
        assert_eq!(proj.atlas_rgba.width(), 4);
        assert_eq!(proj.atlas_rgba.height(), 4);
        // Pixel at (0, 0) of new atlas should be the orange pixel
        assert_eq!(*proj.atlas_rgba.get_pixel(0, 0), Rgba([255, 128, 0, 255]));
        // Pivot was at 8, 8; offset was -4, so pivot should now be 4, 4
        assert_eq!(proj.metadata.pivot.origin_x, 4);
        assert_eq!(proj.metadata.pivot.origin_y, 4);

        // Cropping again should return false (already trimmed)
        assert!(!proj.auto_crop_canvas());
    }

    #[test]
    fn test_linked_frames_synchronization() {
        let meta = ProjectMetadata::new_config("test_links".to_string(), 8, 8, 2, 2, None);
        let mut proj = Project::new(meta);

        // Frame 0 has pixel (0, 0) red
        let (ox0, oy0) = proj.metadata.frame_origin(0);
        proj.atlas_rgba.put_pixel(ox0, oy0, Rgba([255, 0, 0, 255]));

        // Create linked frame after 0
        proj.create_linked_frame_after(0);
        assert_eq!(proj.metadata.frame_count, 3);
        assert!(proj.is_frame_linked(0));
        assert!(proj.is_frame_linked(1));

        // Frame 1 should have pixel (0, 0) red
        let (ox1, oy1) = proj.metadata.frame_origin(1);
        assert_eq!(*proj.atlas_rgba.get_pixel(ox1, oy1), Rgba([255, 0, 0, 255]));

        // Now draw on frame 1 (blue pixel at 1, 1) and sync
        proj.atlas_rgba.put_pixel(ox1 + 1, oy1 + 1, Rgba([0, 0, 255, 255]));
        proj.sync_linked_frames(1);

        // Frame 0 should now also have the blue pixel!
        assert_eq!(*proj.atlas_rgba.get_pixel(ox0 + 1, oy0 + 1), Rgba([0, 0, 255, 255]));

        // Unlink frame 1
        proj.unlink_frame(1);
        assert!(!proj.is_frame_linked(1));
    }

    #[test]
    fn test_multi_layer_compositing_and_merge() {
        let meta = ProjectMetadata::new_config("test_layers".to_string(), 8, 8, 1, 1, None);
        let mut proj = Project::new(meta);

        // Layer 0 (top track in timeline): paint blue at (0, 0)
        proj.atlas_rgba.put_pixel(0, 0, Rgba([0, 0, 255, 255]));
        proj.sync_active_layer();

        // Add Layer 1 (track below Layer 0 in timeline)
        let l1 = proj.add_layer("Layer 2".to_string());
        assert_eq!(l1, 1);
        assert_eq!(proj.metadata.layers.len(), 2);
        assert_eq!(proj.metadata.active_layer, 1);

        // Layer 1 (below Layer 0): paint red at (0, 0) and (1, 0)
        proj.atlas_rgba.put_pixel(0, 0, Rgba([255, 0, 0, 255]));
        proj.atlas_rgba.put_pixel(1, 0, Rgba([255, 0, 0, 255]));
        proj.sync_active_layer();

        // Since Layer 0 is higher in the timeline, it is composited on top of Layer 1.
        // Composited atlas should have blue at (0, 0) and red at (1, 0).
        let comp = proj.composited_atlas_rgba();
        assert_eq!(*comp.get_pixel(0, 0), Rgba([0, 0, 255, 255]));
        assert_eq!(*comp.get_pixel(1, 0), Rgba([255, 0, 0, 255]));

        // Hide Layer 0 -> composited should have red at both (0, 0) and (1, 0)
        proj.metadata.layers[0].visible = false;
        let comp_hidden = proj.composited_atlas_rgba();
        assert_eq!(*comp_hidden.get_pixel(0, 0), Rgba([255, 0, 0, 255]));

        // Restore visibility and merge Layer 0 down into Layer 1
        proj.metadata.layers[0].visible = true;
        assert!(proj.merge_layer_down(0));
        assert_eq!(proj.metadata.layers.len(), 1);
        assert_eq!(proj.metadata.active_layer, 0);
        assert_eq!(*proj.atlas_rgba.get_pixel(0, 0), Rgba([0, 0, 255, 255]));
        assert_eq!(*proj.atlas_rgba.get_pixel(1, 0), Rgba([255, 0, 0, 255]));
    }

    #[test]
    fn test_per_frame_action_points_lifecycle() {
        let meta = ProjectMetadata::new_config("ap_test".to_string(), 16, 16, 3, 3, None);
        let mut proj = Project::new(meta);

        // Add an action point with initial coordinates (8, 8)
        let ap_idx = proj.add_action_point("hand_r", 8, 8, [0, 220, 255, 255]);
        assert_eq!(ap_idx, 0);
        assert_eq!(proj.get_frame_action_point(0, 0), Some((8, 8)));
        assert_eq!(proj.get_frame_action_point(1, 0), Some((8, 8)));
        assert_eq!(proj.get_frame_action_point(2, 0), Some((8, 8)));

        // Change coordinate on frame 1 only
        assert!(proj.set_frame_action_point(1, 0, 12, 5));
        assert_eq!(proj.get_frame_action_point(0, 0), Some((8, 8)));
        assert_eq!(proj.get_frame_action_point(1, 0), Some((12, 5)));
        assert_eq!(proj.get_frame_action_point(2, 0), Some((8, 8)));

        // Copy from previous frame (frame 1 -> frame 2)
        assert!(proj.copy_action_points_from_prev_frame(2));
        assert_eq!(proj.get_frame_action_point(2, 0), Some((12, 5)));

        // Rename action point and verify per-frame coordinates remain mapped
        assert!(proj.rename_action_point(0, "weapon_grip".to_string()));
        assert_eq!(proj.metadata.pivot.action_points[0].name, "weapon_grip");
        assert_eq!(proj.get_frame_action_point(1, 0), Some((12, 5)));

        // Apply frame 1 coordinates to all frames
        assert!(proj.apply_action_points_to_all_frames(1, Some(0)));
        assert_eq!(proj.get_frame_action_point(0, 0), Some((12, 5)));
        assert_eq!(proj.get_frame_action_point(1, 0), Some((12, 5)));
        assert_eq!(proj.get_frame_action_point(2, 0), Some((12, 5)));

        // Remove action point
        assert!(proj.remove_action_point(0));
        assert!(proj.metadata.pivot.action_points.is_empty());
        assert!(proj.metadata.frames.iter().all(|f| f.action_points.is_empty()));
    }

    #[test]
    fn test_insert_inbetweens_at() {
        use crate::model::inbetween::{FlowDirection, InbetweenAlgorithm, InbetweenConfig, InbetweenMode, InbetweenScope};
        let meta = ProjectMetadata::new_config("anim".to_string(), 8, 8, 2, 2, None);
        let mut proj = Project::new(meta);
        assert_eq!(proj.metadata.frame_count, 2);

        let config = InbetweenConfig {
            frame_count: 2,
            algorithm: InbetweenAlgorithm::PixelFlow,
            flow_direction: FlowDirection::Bidirectional,
            search_radius: 16,
            scope: InbetweenScope::AllLayers,
            loop_to_first: false,
            subdivide_duration: true,
            mode: InbetweenMode::SinglePair,
        };

        let inserted_pos = proj.insert_inbetweens_at(0, &config);
        assert_eq!(inserted_pos, 1);
        assert_eq!(proj.metadata.frame_count, 4);
        assert_eq!(proj.active_frame, 1);
        assert!(proj.metadata.frames[1].is_generated);
        assert!(proj.metadata.frames[2].is_generated);
    }

    #[test]
    fn test_insert_inbetweens_all_frames() {
        use crate::model::inbetween::{FlowDirection, InbetweenAlgorithm, InbetweenConfig, InbetweenMode, InbetweenScope};
        let meta = ProjectMetadata::new_config("anim_all".to_string(), 8, 8, 3, 3, None);
        let mut proj = Project::new(meta);
        assert_eq!(proj.metadata.frame_count, 3);

        let config = InbetweenConfig {
            frame_count: 1,
            algorithm: InbetweenAlgorithm::PixelFlow,
            flow_direction: FlowDirection::Bidirectional,
            search_radius: 16,
            scope: InbetweenScope::AllLayers,
            loop_to_first: true,
            subdivide_duration: true,
            mode: InbetweenMode::AllFrames,
        };

        // 3 frames with loop_to_first and 1 inbetween each -> 3 + 3 = 6 frames
        let inserted = proj.insert_inbetweens_all_frames(&config);
        assert_eq!(inserted, 3);
        assert_eq!(proj.metadata.frame_count, 6);
        assert!(!proj.metadata.frames[0].is_generated);
        assert!(proj.metadata.frames[1].is_generated);
        assert!(!proj.metadata.frames[2].is_generated);
        assert!(proj.metadata.frames[3].is_generated);
    }

    #[test]
    fn test_multi_layer_color_replace_and_snapshot_dedup() {
        let meta = ProjectMetadata::new_config("layers_color".to_string(), 4, 4, 1, 1, None);
        let mut proj = Project::new(meta);
        proj.atlas_rgba.put_pixel(0, 0, Rgba([255, 0, 0, 255]));
        proj.add_layer("Layer 2".to_string());
        // Layer 1 is now active (index 1), Layer 0 is inactive
        proj.atlas_rgba.put_pixel(1, 1, Rgba([255, 0, 0, 255]));
        proj.layers_dirty = false;

        let snap = proj.current_snapshot();
        assert!(
            snap.metadata.layers[proj.metadata.active_layer].layer_rgba.is_none(),
            "Active layer in snapshot must not duplicate atlas_rgba"
        );
        assert!(
            snap.metadata.layers[0].layer_rgba.is_some(),
            "Inactive layer in snapshot must preserve its layer_rgba"
        );

        let changed = proj.replace_color_all_layers([255, 0, 0, 255], [0, 255, 0, 255]);
        assert!(changed);
        assert!(proj.layers_dirty);
        assert_eq!(proj.atlas_rgba.get_pixel(1, 1).0, [0, 255, 0, 255]);
        let l0 = proj.metadata.layers[0].layer_rgba.as_ref().unwrap();
        assert_eq!(l0.get_pixel(0, 0).0, [0, 255, 0, 255]);
    }

    #[test]
    fn test_sync_linked_frames_multi_layer() {
        let meta = ProjectMetadata::new_config("multi_link".to_string(), 4, 4, 2, 2, None);
        let mut proj = Project::new(meta);
        proj.add_layer("Layer 2".to_string());
        // Layer 1 is active (Layer 0 is inactive)

        // Link frame 1 to frame 0
        proj.link_frame_to(1, 0);
        assert!(proj.is_frame_linked(1));
        assert!(proj.is_frame_linked(0));

        // Paint yellow on frame 0 of Layer 1 (active)
        proj.atlas_rgba.put_pixel(0, 0, Rgba([255, 255, 0, 255]));

        // Paint green on frame 0 of Layer 0 (inactive)
        let l0 = proj.metadata.layers[0].layer_rgba.as_mut().unwrap();
        l0.put_pixel(1, 1, Rgba([0, 255, 0, 255]));

        // Sync linked frames from frame 0
        let synced = proj.sync_linked_frames(0);
        assert!(synced);

        // Frame 1 in Layer 1 (active) must receive yellow at (0, 0)
        let (f1_ox, f1_oy) = proj.metadata.frame_origin(1);
        assert_eq!(
            *proj.atlas_rgba.get_pixel(f1_ox, f1_oy),
            Rgba([255, 255, 0, 255])
        );

        // Frame 1 in Layer 0 (inactive) must receive green at (1, 1)
        let l0 = proj.metadata.layers[0].layer_rgba.as_ref().unwrap();
        assert_eq!(
            *l0.get_pixel(f1_ox + 1, f1_oy + 1),
            Rgba([0, 255, 0, 255])
        );
    }

    #[test]
    fn test_resize_frames_9grid_expand_center() {
        let meta = ProjectMetadata::new_config("Test".to_string(), 4, 4, 1, 1, None);
        let mut proj = Project::new(meta);
        proj.atlas_rgba.put_pixel(1, 1, Rgba([255, 0, 0, 255]));

        // Expand from 4x4 to 8x8 with center anchor (1, 1)
        proj.resize_frames_9grid(8, 8, 1, 1);

        assert_eq!(proj.metadata.frame_width, 8);
        assert_eq!(proj.metadata.frame_height, 8);
        assert!(proj.canvas_dirty);
        assert!(proj.layers_dirty);

        // Center offset = (8 - 4) / 2 = 2.
        // Old (1, 1) -> New (1 + 2, 1 + 2) = (3, 3)
        assert_eq!(*proj.atlas_rgba.get_pixel(3, 3), Rgba([255, 0, 0, 255]));
        // Old location (1, 1) should now be blank padding
        assert_eq!(*proj.atlas_rgba.get_pixel(1, 1), Rgba([0, 0, 0, 0]));
    }

    #[test]
    fn test_resize_frames_9grid_crop_top_left() {
        let meta = ProjectMetadata::new_config("Test".to_string(), 8, 8, 1, 1, None);
        let mut proj = Project::new(meta);
        proj.atlas_rgba.put_pixel(0, 0, Rgba([10, 20, 30, 255]));
        proj.atlas_rgba.put_pixel(6, 6, Rgba([40, 50, 60, 255]));

        // Crop from 8x8 to 4x4 with top-left anchor (0, 0)
        proj.resize_frames_9grid(4, 4, 0, 0);

        assert_eq!(proj.metadata.frame_width, 4);
        assert_eq!(proj.metadata.frame_height, 4);

        // (0, 0) preserved
        assert_eq!(*proj.atlas_rgba.get_pixel(0, 0), Rgba([10, 20, 30, 255]));
        // Atlas dimensions are now 4x4, so (6, 6) is cropped away
        assert_eq!(proj.atlas_rgba.width(), 4);
        assert_eq!(proj.atlas_rgba.height(), 4);
    }

    #[test]
    fn test_resize_frames_9grid_bottom_right() {
        let meta = ProjectMetadata::new_config("Test".to_string(), 4, 4, 1, 1, None);
        let mut proj = Project::new(meta);
        proj.atlas_rgba.put_pixel(3, 3, Rgba([100, 200, 50, 255]));

        // Expand from 4x4 to 6x6 with bottom-right anchor (2, 2)
        // Offset = (6 - 4, 6 - 4) = (2, 2)
        proj.resize_frames_9grid(6, 6, 2, 2);

        assert_eq!(proj.metadata.frame_width, 6);
        assert_eq!(proj.metadata.frame_height, 6);
        // (3 + 2, 3 + 2) = (5, 5)
        assert_eq!(*proj.atlas_rgba.get_pixel(5, 5), Rgba([100, 200, 50, 255]));
    }

    #[test]
    fn test_composited_atlas_rgba_semi_transparent_and_layer_opacity() {
        let meta = ProjectMetadata::new_config("CompTest".to_string(), 4, 4, 1, 1, None);
        let mut proj = Project::new(meta);
        // Single layer at 50% opacity should preserve straight RGB while scaling alpha
        proj.atlas_rgba.put_pixel(0, 0, Rgba([100, 50, 20, 255]));
        proj.metadata.layers[0].opacity = 0.5;
        proj.ensure_layers_initialized();

        let comp = proj.composited_atlas_rgba();
        let p0 = *comp.get_pixel(0, 0);
        assert!(p0[0].abs_diff(100) <= 1, "r={}", p0[0]);
        assert!(p0[1].abs_diff(50) <= 1, "g={}", p0[1]);
        assert!(p0[2].abs_diff(20) <= 1, "b={}", p0[2]);
        assert!(p0[3].abs_diff(128) <= 1, "a={}", p0[3]);

        // Two layers: Layer 0 (top) semi-transparent red [128, 0, 0, 128] over Layer 1 (bottom) opaque green [0, 128, 0, 255]
        proj.metadata.layers[0].opacity = 1.0;
        proj.atlas_rgba.put_pixel(1, 1, Rgba([128, 0, 0, 128]));
        proj.sync_active_layer();
        proj.add_layer("Bottom".to_string());
        proj.atlas_rgba.put_pixel(1, 1, Rgba([0, 128, 0, 255]));
        proj.sync_active_layer();

        let comp2 = proj.composited_atlas_rgba();
        let p1 = *comp2.get_pixel(1, 1);
        assert!(p1[0].abs_diff(64) <= 2, "r={}", p1[0]);
        assert!(p1[1].abs_diff(64) <= 2, "g={}", p1[1]);
        assert_eq!(p1[2], 0);
        assert_eq!(p1[3], 255);
    }

    #[test]
    fn test_merge_layer_down_z_order_and_base_opacity() {
        let meta = ProjectMetadata::new_config("MergeTest".to_string(), 4, 4, 1, 1, None);
        let mut proj = Project::new(meta);
        // Layer 0 (top): semi-transparent red at (0, 0), opaque blue at (1, 0)
        proj.atlas_rgba.put_pixel(0, 0, Rgba([255, 0, 0, 128]));
        proj.atlas_rgba.put_pixel(1, 0, Rgba([0, 0, 255, 255]));
        proj.sync_active_layer();

        // Layer 1 (bottom): opaque green at (0, 0) and (2, 0), opacity = 0.5
        proj.add_layer("Bottom".to_string());
        proj.atlas_rgba.put_pixel(0, 0, Rgba([0, 255, 0, 255]));
        proj.atlas_rgba.put_pixel(2, 0, Rgba([0, 200, 0, 255]));
        proj.metadata.layers[1].opacity = 0.5;
        proj.sync_active_layer();

        // Merging bottom layer (1) must still composite Layer 0 (top) OVER Layer 1 (bottom)
        assert!(proj.merge_layer_down(1));
        assert_eq!(proj.metadata.layers.len(), 1);
        assert_eq!(proj.metadata.active_layer, 0);
        assert!((proj.metadata.layers[0].opacity - 1.0).abs() < 1e-6);
        assert!(proj.metadata.layers[0].visible);
        // Layer 0 opaque blue stays pure blue (was not covered by Layer 1)
        assert_eq!(*proj.atlas_rgba.get_pixel(1, 0), Rgba([0, 0, 255, 255]));
        // Layer 1 green at (2, 0) had 0.5 opacity baked into alpha (~128)
        let p2 = *proj.atlas_rgba.get_pixel(2, 0);
        assert!(p2[1] >= 198 && p2[3].abs_diff(128) <= 1, "p2={:?}", p2);
    }

    #[test]
    fn test_linked_frames_integrity_on_swap_delete_duplicate_create() {
        let meta = ProjectMetadata::new_config("LinkInt".to_string(), 4, 4, 3, 3, None);
        let mut proj = Project::new(meta);
        // Link frame 1 and frame 2 to root 0
        proj.link_frame_to(1, 0);
        proj.link_frame_to(2, 0);

        // Swap root (0) with child (1): root becomes 1, children 0 and 2 point to 1 (no self-links!)
        assert!(proj.swap_frames(0, 1));
        assert_eq!(proj.metadata.frames[1].linked_from, None);
        assert_eq!(proj.metadata.frames[0].linked_from, Some(1));
        assert_eq!(proj.metadata.frames[2].linked_from, Some(1));

        // Duplicate frame 0 (which links to frame 1 >= insert_pos 1): new frame 1 must point to shifted root 2
        proj.duplicate_frame_at(0);
        assert_eq!(proj.metadata.frames[2].linked_from, None);
        assert_eq!(proj.metadata.frames[0].linked_from, Some(2));
        assert_eq!(proj.metadata.frames[1].linked_from, Some(2));
        assert_eq!(proj.metadata.frames[3].linked_from, Some(2));

        // Delete root (frame 2): remaining linked frames stay grouped with frame 0 promoted to root
        assert!(proj.delete_frame_at(2));
        assert_eq!(proj.metadata.frames[0].linked_from, None);
        assert_eq!(proj.metadata.frames[1].linked_from, Some(0));
        assert_eq!(proj.metadata.frames[2].linked_from, Some(0));
    }

    #[test]
    fn test_auto_crop_preserves_hidden_layer_bounds_and_inbetween_non_loop_tags() {
        let meta = ProjectMetadata::new_config("HiddenCrop".to_string(), 8, 8, 1, 1, None);
        let mut proj = Project::new(meta);
        // Active Layer 0: pixel at (2, 2)
        proj.atlas_rgba.put_pixel(2, 2, Rgba([255, 0, 0, 255]));
        proj.sync_active_layer();
        // Bottom hidden Layer 1: pixel at (6, 6)
        proj.add_layer("HiddenRef".to_string());
        proj.atlas_rgba.put_pixel(6, 6, Rgba([0, 255, 0, 255]));
        proj.metadata.layers[1].visible = false;
        proj.sync_active_layer();
        proj.set_active_layer(0);

        assert!(proj.auto_crop_canvas());
        assert_eq!(proj.metadata.frame_width, 5);
        assert_eq!(proj.metadata.frame_height, 5);

        // Non-looping tag insert_inbetweens must not swallow transition into next tag
        let mut tmeta = ProjectMetadata::new_config("TagSplit".to_string(), 4, 4, 3, 3, None);
        tmeta.tags = vec![
            crate::model::frame::FrameTag {
                name: "A".to_string(),
                start_frame: 0,
                end_frame: 1,
                color: [255, 0, 0, 255],
                direction: crate::model::frame::TagDirection::Forward,
            },
            crate::model::frame::FrameTag {
                name: "B".to_string(),
                start_frame: 2,
                end_frame: 2,
                color: [0, 255, 0, 255],
                direction: crate::model::frame::TagDirection::Forward,
            },
        ];
        let mut tproj = Project::new(tmeta);
        let cfg = crate::model::inbetween::InbetweenConfig {
            frame_count: 1,
            loop_to_first: false,
            ..Default::default()
        };
        tproj.insert_inbetweens_all_frames(&cfg);
        assert_eq!(tproj.metadata.tags[0].start_frame, 0);
        assert_eq!(tproj.metadata.tags[0].end_frame, 2);
        assert_eq!(tproj.metadata.tags[1].start_frame, 4);
        assert_eq!(tproj.metadata.tags[1].end_frame, 4);
    }

    #[test]
    fn test_link_frame_to_prevents_self_link_and_reparents_children() {
        let meta = ProjectMetadata::new_config("LinkEdge".to_string(), 4, 4, 3, 3, None);
        let mut proj = Project::new(meta);
        proj.link_frame_to(2, 0);
        // Relinking target to already-linked frame 2 must not create self-link on frame 0
        proj.link_frame_to(0, 2);
        assert_eq!(proj.metadata.frames[0].linked_from, None);
        // Linking root 0 to independent frame 1 must reparent child 2 onto 1
        proj.link_frame_to(0, 1);
        assert_eq!(proj.metadata.frames[0].linked_from, Some(1));
        assert_eq!(proj.metadata.frames[2].linked_from, Some(1));
        // Unlinking root 1 must promote first remaining child and keep sibling linked
        proj.unlink_frame(1);
        assert!(!proj.is_frame_linked(1));
        assert_eq!(proj.metadata.frames[0].linked_from, None);
        assert_eq!(proj.metadata.frames[2].linked_from, Some(0));
    }

    #[test]
    fn test_all_16_blend_modes_and_aseprite_id_roundtrip() {
        assert_eq!(BlendMode::ALL.len(), 16);
        for (i, &mode) in BlendMode::ALL.iter().enumerate() {
            assert_eq!(mode.as_aseprite_id(), i as u16);
            assert_eq!(BlendMode::from_aseprite_id(i as u16), mode);
            let out = blend_pixel_rgba([180, 120, 60, 255], [90, 200, 150, 255], 1.0, mode, false);
            assert_eq!(out[3], 255);
        }
        // Multiply darkens midtones: 0.5 * 0.5 ~ 0.25 -> ~64
        let mul = blend_pixel_rgba([128, 128, 128, 255], [128, 128, 128, 255], 1.0, BlendMode::Multiply, false);
        assert!((mul[0] as i32 - 64).abs() <= 2);
        // Screen brightens: 1 - (1-0.5)*(1-0.5) = 0.75 -> ~192
        let scr = blend_pixel_rgba([128, 128, 128, 255], [128, 128, 128, 255], 1.0, BlendMode::Screen, false);
        assert!((scr[0] as i32 - 192).abs() <= 2);
    }

    #[test]
    fn test_clipping_mask_restricts_to_base_alpha_and_chains() {
        let meta = ProjectMetadata::new_config("clip".to_string(), 4, 4, 1, 1, None);
        let mut proj = Project::new(meta);
        // Base layer (becomes idx 1 after adding Paint layer)
        proj.atlas_rgba.put_pixel(1, 1, Rgba([200, 50, 50, 255]));
        proj.sync_active_layer();

        // Add Layer 2 and move it above Layer 1 so idx 0 clips to idx 1 below
        proj.add_layer("Shade".to_string());
        proj.atlas_rgba.put_pixel(0, 0, Rgba([0, 255, 0, 255])); // outside base -> clipped out!
        proj.atlas_rgba.put_pixel(1, 1, Rgba([255, 255, 0, 255])); // inside base -> blended!
        proj.sync_active_layer();
        proj.swap_layers(0, 1);
        proj.metadata.layers[0].clip_to_below = true;
        proj.metadata.layers[0].blend_mode = BlendMode::Multiply;

        let comp = proj.composited_atlas_rgba();
        assert_eq!(comp.get_pixel(0, 0).0, [0, 0, 0, 0]);
        let inside = comp.get_pixel(1, 1).0;
        assert_eq!(inside[3], 255);
        assert_eq!(inside[0], 200);
        assert_eq!(inside[1], 50);
        assert_eq!(inside[2], 0);
    }

    #[test]
    fn test_layer_group_visibility_opacity_and_blend_mode() {
        let meta = ProjectMetadata::new_config("grp".to_string(), 4, 4, 1, 1, None);
        let mut proj = Project::new(meta);
        proj.atlas_rgba.put_pixel(0, 0, Rgba([200, 100, 50, 255]));
        proj.sync_active_layer();

        let grp = proj.add_layer_group("FX".to_string());
        let child = proj.add_layer("Bright".to_string());
        proj.atlas_rgba.put_pixel(0, 0, Rgba([100, 100, 100, 255]));
        proj.sync_active_layer();
        // Order right now: [FX(0), Base(1), Bright(2)] -> swap Bright to idx 1 and indent under FX
        proj.swap_layers(1, 2);
        assert!(proj.indent_layer(1));
        assert_eq!(proj.metadata.layers[1].child_level, 1);
        assert_eq!(proj.parent_group_idx(1), Some(grp));
        let _ = child;

        // Group hidden hides child contribution
        proj.metadata.layers[0].visible = false;
        let hidden_comp = proj.composited_atlas_rgba();
        assert_eq!(hidden_comp.get_pixel(0, 0).0, [200, 100, 50, 255]);

        // Group visible with Screen blend mode adds brightness
        proj.metadata.layers[0].visible = true;
        proj.metadata.layers[0].blend_mode = BlendMode::Screen;
        let screen_comp = proj.composited_atlas_rgba();
        assert!(screen_comp.get_pixel(0, 0).0[0] > 210);
    }

    #[test]
    fn test_cel_opacity_compositing_and_frame_sync() {
        let meta = ProjectMetadata::new_config("cel".to_string(), 4, 4, 2, 2, None);
        let mut proj = Project::new(meta);
        proj.atlas_rgba.put_pixel(0, 0, Rgba([200, 0, 0, 255])); // frame 0
        proj.atlas_rgba.put_pixel(4, 0, Rgba([0, 200, 0, 255])); // frame 1
        proj.sync_active_layer();
        proj.metadata.layers[0].set_cel_opacity(1, 0.5);

        let comp = proj.composited_atlas_rgba();
        assert_eq!(comp.get_pixel(0, 0).0[3], 255);
        assert!((comp.get_pixel(4, 0).0[3] as i32 - 128).abs() <= 2);

        // Duplicating frame 1 keeps cel opacity aligned at new frame 2
        proj.duplicate_frame_at(1);
        assert!((proj.metadata.layers[0].cel_opacity(2) - 0.5).abs() < 0.01);
        // Deleting frame 0 shifts frame 1 -> 0
        assert!(proj.delete_frame_at(0));
        assert!((proj.metadata.layers[0].cel_opacity(0) - 0.5).abs() < 0.01);
    }

    #[test]
    fn test_build_layer_tree_caps_depth_and_handles_u16_max() {
        let mut layers: Vec<LayerMeta> = (0..64)
            .map(|i| LayerMeta {
                name: format!("G{i}"),
                is_group: true,
                child_level: if i == 63 { u16::MAX } else { i as u16 },
                ..Default::default()
            })
            .collect();
        layers.push(LayerMeta {
            name: "Leaf".to_string(),
            is_group: false,
            child_level: u16::MAX,
            ..Default::default()
        });
        let tree = build_layer_tree(&layers);
        assert!(!tree.is_empty());
    }

    #[test]
    fn test_hidden_base_hides_clipped_layer_and_sample_composited_pixel_matches() {
        let meta = ProjectMetadata::new_config("clip".to_string(), 4, 4, 2, 2, None);
        let mut proj = Project::new(meta);
        // Bottom background layer (index 2 after adding base + clipped)
        proj.atlas_rgba.put_pixel(0, 0, Rgba([20, 40, 200, 255]));
        proj.sync_active_layer();

        // Add Base & Clipped above via bake_generated_frames_to_top_layer-like order:
        // Move Base to index 1, Clipped to index 0
        proj.add_layer("Base".to_string()); // index 1
        proj.atlas_rgba.put_pixel(0, 0, Rgba([100, 100, 100, 255]));
        proj.atlas_rgba.put_pixel(4, 0, Rgba([120, 80, 60, 255])); // frame 1
        proj.sync_active_layer();
        proj.swap_layers(0, 1);

        proj.add_layer("Clip".to_string()); // index 2 -> move to 0
        proj.atlas_rgba.put_pixel(0, 0, Rgba([200, 50, 50, 255]));
        proj.atlas_rgba.put_pixel(4, 0, Rgba([200, 50, 50, 255]));
        proj.sync_active_layer();
        proj.swap_layers(1, 2);
        proj.swap_layers(0, 1);
        proj.metadata.layers[0].clip_to_below = true;
        proj.metadata.layers[0].blend_mode = BlendMode::Multiply;
        proj.metadata.layers[0].set_cel_opacity(1, 0.5);

        // Order: [0] Clip (Multiply, cel1=0.5), [1] Base, [2] BG
        let comp = proj.composited_atlas_rgba();
        assert_eq!(
            proj.sample_composited_pixel(0, 0),
            Some(comp.get_pixel(0, 0).0)
        );
        assert_eq!(
            proj.sample_composited_pixel(4, 0),
            Some(comp.get_pixel(4, 0).0)
        );

        // Hiding Base must also hide Clip instead of leaking Clip onto BG
        proj.metadata.layers[1].visible = false;
        let hidden_comp = proj.composited_atlas_rgba();
        assert_eq!(hidden_comp.get_pixel(0, 0).0, [20, 40, 200, 255]);
        assert_eq!(proj.sample_composited_pixel(0, 0), Some([20, 40, 200, 255]));
    }

    #[test]
    fn test_layer_group_move_duplicate_and_merge_rules() {
        let meta = ProjectMetadata::new_config("grp_ops".to_string(), 4, 4, 1, 1, None);
        let mut proj = Project::new(meta);
        proj.atlas_rgba.put_pixel(0, 0, Rgba([10, 20, 30, 255]));
        proj.sync_active_layer();

        proj.add_layer_group("FX".to_string()); // [0] FX, [1] Layer 1
        proj.add_layer("Glow".to_string()); // [0] FX, [1] Layer 1, [2] Glow
        proj.atlas_rgba.put_pixel(0, 0, Rgba([200, 200, 0, 255]));
        proj.sync_active_layer();
        proj.swap_layers(1, 2);
        assert!(proj.indent_layer(1));
        proj.metadata.layers[0].collapsed = true;
        // Order: [0] FX (lvl 0), [1] Glow (lvl 1), [2] Layer 1 (lvl 0)

        // Move Layer 1 up crosses entire collapsed group FX cleanly without evicting Glow
        assert!(proj.can_move_layer_up(2));
        assert!(proj.move_layer_up(2));
        assert_eq!(proj.metadata.layers[0].name, "Layer 1");
        assert_eq!(proj.metadata.layers[1].name, "FX");
        assert_eq!(proj.metadata.layers[2].name, "Glow");
        assert_eq!(proj.metadata.layers[2].child_level, 1);

        // Duplicating group FX copies the entire subtree after Glow instead of hijacking Glow
        let dup_idx = proj.duplicate_layer(1);
        assert_eq!(dup_idx, 3);
        assert_eq!(proj.metadata.layers[1].name, "FX");
        assert_eq!(proj.metadata.layers[2].name, "Glow");
        assert_eq!(proj.metadata.layers[2].child_level, 1);
        assert_eq!(proj.metadata.layers[3].name, "FX Copy");
        assert_eq!(proj.metadata.layers[4].name, "Glow");
        assert_eq!(proj.metadata.layers[4].child_level, 1);

        // Cross-group merge between Glow (lvl 1) and Layer 1 (lvl 0) is rejected
        assert!(!proj.merge_layer_down(2));
    }

    #[test]
    fn test_bake_generated_frames_to_top_layer_and_merge_clipped_siblings() {
        let meta = ProjectMetadata::new_config("gen".to_string(), 4, 4, 1, 1, None);
        let mut proj = Project::new(meta);
        proj.atlas_rgba.put_pixel(1, 1, Rgba([100, 100, 100, 255]));
        proj.sync_active_layer();

        // Bake 2 fire frames onto a new top layer
        let f0 = RgbaImage::from_pixel(4, 4, Rgba([255, 80, 0, 255]));
        let f1 = RgbaImage::from_pixel(4, 4, Rgba([255, 160, 0, 255]));
        proj.bake_generated_frames_to_top_layer("Fire VFX".to_string(), vec![f0, f1]);

        assert_eq!(proj.metadata.frame_count, 2);
        assert_eq!(proj.metadata.layers.len(), 2);
        assert_eq!(proj.metadata.layers[0].name, "Fire VFX");
        assert_eq!(proj.metadata.active_layer, 0);
        // Fire VFX is on top (index 0), Base sprite is at index 1
        assert_eq!(proj.composited_atlas_rgba().get_pixel(1, 1).0, [255, 80, 0, 255]);
        let base_buf = proj.metadata.layers[1].layer_rgba.as_ref().unwrap();
        assert_eq!(base_buf.get_pixel(1, 1).0, [100, 100, 100, 255]);

        // Merging two clipped siblings preserves upper clipped pixels where middle sibling is transparent
        let meta2 = ProjectMetadata::new_config("mclip".to_string(), 4, 4, 1, 1, None);
        let mut p2 = Project::new(meta2);
        p2.atlas_rgba.put_pixel(0, 0, Rgba([50, 50, 50, 255]));
        p2.atlas_rgba.put_pixel(1, 0, Rgba([50, 50, 50, 255]));
        p2.sync_active_layer();
        p2.add_layer("Mid".to_string());
        p2.atlas_rgba.put_pixel(0, 0, Rgba([0, 200, 0, 255]));
        p2.sync_active_layer();
        p2.swap_layers(0, 1);
        p2.add_layer("Top".to_string());
        p2.atlas_rgba.put_pixel(1, 0, Rgba([200, 0, 0, 255]));
        p2.sync_active_layer();
        p2.swap_layers(1, 2);
        p2.swap_layers(0, 1);
        p2.metadata.layers[0].clip_to_below = true;
        p2.metadata.layers[1].clip_to_below = true;
        assert!(p2.merge_layer_down(0));
        // Pixel (1,0) on Top must survive even though Mid was transparent at (1,0)
        assert_eq!(p2.atlas_rgba.get_pixel(1, 0).0, [200, 0, 0, 255]);
        assert_eq!(p2.atlas_rgba.get_pixel(0, 0).0, [0, 200, 0, 255]);
    }

    #[test]
    fn test_composite_frame_color_image_matches_full_atlas_and_group_has_no_buffer() {
        let meta = ProjectMetadata::new_config("partial".to_string(), 4, 4, 2, 2, None);
        let mut proj = Project::new(meta);
        proj.add_layer_group("FX Group".to_string());
        // Group layer itself should not allocate an atlas-sized layer_rgba buffer
        assert!(proj.metadata.layers[0].layer_rgba.is_none());

        proj.add_layer("Inside".to_string());
        assert!(proj.move_layer_up(2));
        assert!(proj.indent_layer(1));
        assert!(proj.metadata.layers[0].layer_rgba.is_none());
        // Put pixels on frame 1 at (4..8, 0..4)
        proj.atlas_rgba.put_pixel(5, 1, Rgba([220, 40, 80, 180]));
        proj.metadata.layers[1].blend_mode = BlendMode::Multiply;
        proj.metadata.layers[1].set_cel_opacity(1, 0.5);
        proj.metadata.layers[0].clip_to_below = true;
        proj.sync_active_layer();

        // Bottom base layer pixels on frame 1
        proj.set_active_layer(2);
        proj.atlas_rgba.put_pixel(5, 1, Rgba([100, 180, 240, 255]));
        proj.atlas_rgba.put_pixel(6, 2, Rgba([40, 90, 120, 160]));
        proj.sync_active_layer();

        let full = proj.to_color_image();
        let full_w = full.size[0];
        let sub = proj.composite_frame_color_image(1);
        assert_eq!(sub.size, [4, 4]);
        let (ox, oy) = proj.metadata.frame_origin(1);
        for ly in 0..4usize {
            for lx in 0..4usize {
                let full_px = full.pixels[(oy as usize + ly) * full_w + (ox as usize + lx)];
                let sub_px = sub.pixels[ly * 4 + lx];
                assert_eq!(sub_px, full_px, "mismatch at ({lx},{ly})");
            }
        }
    }
}
