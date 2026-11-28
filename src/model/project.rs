use crate::model::frame::{ActionPoint, ActionPointCoord, FrameMeta, LayerMeta};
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
            layer.layer_rgba = Some(self.atlas_rgba.clone());
        }
    }

    /// Returns whether the currently active layer is locked or hidden.
    pub fn active_layer_locked(&self) -> bool {
        let active_idx = self
            .metadata
            .active_layer
            .min(self.metadata.layers.len().saturating_sub(1));
        self.metadata
            .layers
            .get(active_idx)
            .map(|l| l.locked || !l.visible)
            .unwrap_or(false)
    }

    /// Switches the active layer to `index`, saving the current `atlas_rgba` into the previous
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
        if let Some(img) = self
            .metadata
            .layers
            .get(target)
            .and_then(|l| l.layer_rgba.clone())
        {
            self.atlas_rgba = img;
        }
        self.canvas_dirty = true;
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
            visible: true,
            locked: false,
            opacity: 1.0,
            embedded_base64: None,
            layer_rgba: Some(blank.clone()),
        });
        let new_idx = self.metadata.layers.len() - 1;
        self.metadata.active_layer = new_idx;
        self.atlas_rgba = blank;
        self.canvas_dirty = true;
        self.layers_dirty = true;
        self.has_unsaved_changes = true;
        new_idx
    }

    /// Duplicates the layer at `index` and inserts the copy right after it.
    pub fn duplicate_layer(&mut self, index: usize) -> usize {
        self.ensure_layers_initialized();
        self.sync_active_layer();
        let safe_idx = index.min(self.metadata.layers.len().saturating_sub(1));
        let mut cloned = self.metadata.layers[safe_idx].clone();
        cloned.name = format!("{} Copy", cloned.name);
        let insert_idx = safe_idx + 1;
        self.metadata.layers.insert(insert_idx, cloned);
        self.metadata.active_layer = insert_idx;
        if let Some(img) = self.metadata.layers[insert_idx].layer_rgba.clone() {
            self.atlas_rgba = img;
        }
        self.canvas_dirty = true;
        self.layers_dirty = true;
        self.has_unsaved_changes = true;
        insert_idx
    }

    /// Deletes the layer at `index` if more than 1 layer exists.
    pub fn delete_layer(&mut self, index: usize) -> bool {
        self.ensure_layers_initialized();
        if self.metadata.layers.len() <= 1 || index >= self.metadata.layers.len() {
            return false;
        }
        self.sync_active_layer();
        self.metadata.layers.remove(index);
        if self.metadata.active_layer >= self.metadata.layers.len() {
            self.metadata.active_layer = self.metadata.layers.len() - 1;
        } else if self.metadata.active_layer > index {
            self.metadata.active_layer -= 1;
        }
        if let Some(img) = self.metadata.layers[self.metadata.active_layer]
            .layer_rgba
            .clone()
        {
            self.atlas_rgba = img;
        }
        self.canvas_dirty = true;
        self.layers_dirty = true;
        self.has_unsaved_changes = true;
        true
    }

    /// Swaps two layers `idx_a` and `idx_b` in the layer list.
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
        if self.metadata.active_layer == idx_a {
            self.metadata.active_layer = idx_b;
        } else if self.metadata.active_layer == idx_b {
            self.metadata.active_layer = idx_a;
        }
        if let Some(img) = self.metadata.layers[self.metadata.active_layer]
            .layer_rgba
            .clone()
        {
            self.atlas_rgba = img;
        }
        self.canvas_dirty = true;
        self.layers_dirty = true;
        self.has_unsaved_changes = true;
        true
    }

    /// Merges layer `index` onto the layer below it in composite order (`index - 1` if `index > 0`,
    /// otherwise `index + 1` onto `index`).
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
        let base_opacity = if self.metadata.layers[base_idx].visible {
            self.metadata.layers[base_idx].opacity.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let top_opacity = if self.metadata.layers[top_idx].visible {
            self.metadata.layers[top_idx].opacity.clamp(0.0, 1.0)
        } else {
            0.0
        };

        let mut merged = RgbaImage::from_pixel(w, h, Rgba([0, 0, 0, 0]));
        for y in 0..h.min(base_img.height()).min(top_img.height()) {
            for x in 0..w.min(base_img.width()).min(top_img.width()) {
                let bp = base_img.get_pixel(x, y);
                let sp = top_img.get_pixel(x, y);
                let da = (bp[3] as f32 / 255.0) * base_opacity;
                let sa = (sp[3] as f32 / 255.0) * top_opacity;
                let out_a = sa + da * (1.0 - sa);
                if out_a <= 0.0 {
                    continue;
                }
                let (r, g, b) = if sa <= 0.0 {
                    (bp[0], bp[1], bp[2])
                } else {
                    (
                        ((sp[0] as f32 * sa + bp[0] as f32 * da * (1.0 - sa)) / out_a)
                            .round()
                            .clamp(0.0, 255.0) as u8,
                        ((sp[1] as f32 * sa + bp[1] as f32 * da * (1.0 - sa)) / out_a)
                            .round()
                            .clamp(0.0, 255.0) as u8,
                        ((sp[2] as f32 * sa + bp[2] as f32 * da * (1.0 - sa)) / out_a)
                            .round()
                            .clamp(0.0, 255.0) as u8,
                    )
                };
                let a = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
                merged.put_pixel(x, y, Rgba([r, g, b, a]));
            }
        }

        self.metadata.layers[base_idx].layer_rgba = Some(merged.clone());
        self.metadata.layers[base_idx].opacity = 1.0;
        self.metadata.layers[base_idx].visible = true;
        self.metadata.layers.remove(top_idx);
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

    /// Alpha-blends all visible layers in `0..metadata.layers.len()` order into a single composited atlas.
    #[allow(clippy::chunks_exact_to_as_chunks, clippy::manual_checked_ops)]
    pub fn composited_atlas_rgba(&self) -> RgbaImage {
        let w = self.atlas_rgba.width().max(1);
        let h = self.atlas_rgba.height().max(1);
        if self.metadata.layers.is_empty() {
            return self.atlas_rgba.clone();
        }
        if self.metadata.layers.len() == 1 {
            let layer = &self.metadata.layers[0];
            if !layer.visible || layer.opacity <= 0.0 {
                return RgbaImage::from_pixel(w, h, Rgba([0, 0, 0, 0]));
            }
            if (layer.opacity - 1.0).abs() < 1e-4 {
                return self.atlas_rgba.clone();
            }
        }

        let mut out = RgbaImage::from_pixel(w, h, Rgba([0, 0, 0, 0]));
        let active_idx = self
            .metadata
            .active_layer
            .min(self.metadata.layers.len().saturating_sub(1));

        for (idx, layer) in self.metadata.layers.iter().enumerate().rev() {
            if !layer.visible || layer.opacity <= 0.0 {
                continue;
            }
            let src_img: &RgbaImage = if idx == active_idx {
                &self.atlas_rgba
            } else if let Some(ref img) = layer.layer_rgba {
                img
            } else {
                continue;
            };
            let opacity = layer.opacity.clamp(0.0, 1.0);
            let opacity_u32 = (opacity * 255.0).round() as u32;
            let is_full_opacity = opacity_u32 >= 255;

            if src_img.width() == w && src_img.height() == h {
                let src_bytes = src_img.as_raw();
                let dst_bytes: &mut [u8] = &mut out;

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
            } else {
                let cw = w.min(src_img.width());
                let ch = h.min(src_img.height());
                for y in 0..ch {
                    for x in 0..cw {
                        let sp = src_img.get_pixel(x, y);
                        let sa = if is_full_opacity {
                            sp[3] as u32
                        } else {
                            ((sp[3] as u32) * opacity_u32 + 127) / 255
                        };
                        if sa == 0 {
                            continue;
                        }
                        let dp = out.get_pixel_mut(x, y);
                        let da = dp[3] as u32;
                        if da == 0 && is_full_opacity {
                            *dp = *sp;
                            continue;
                        }
                        if sa >= 255 {
                            *dp = Rgba([sp[0], sp[1], sp[2], 255]);
                            continue;
                        }
                        let inv_sa = 255 - sa;
                        let out_a = sa + (da * inv_sa + 127) / 255;
                        if out_a > 0 {
                            let num_r = (sp[0] as u32) * sa + ((dp[0] as u32) * da * inv_sa + 127) / 255;
                            let num_g = (sp[1] as u32) * sa + ((dp[1] as u32) * da * inv_sa + 127) / 255;
                            let num_b = (sp[2] as u32) * sa + ((dp[2] as u32) * da * inv_sa + 127) / 255;
                            let r = ((num_r + out_a / 2) / out_a).min(255) as u8;
                            let g = ((num_g + out_a / 2) / out_a).min(255) as u8;
                            let b = ((num_b + out_a / 2) / out_a).min(255) as u8;
                            let a = out_a.min(255) as u8;
                            *dp = Rgba([r, g, b, a]);
                        }
                    }
                }
            }
        }
        out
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
                && self.metadata.layers[0].visible
                && (self.metadata.layers[0].opacity - 1.0).abs() < 1e-4)
        {
            return ColorImage::from_rgba_unmultiplied(size, self.atlas_rgba.as_raw());
        }
        let composited = self.composited_atlas_rgba();
        let comp_size = [composited.width() as usize, composited.height() as usize];
        ColorImage::from_rgba_unmultiplied(comp_size, composited.as_raw())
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

        if let Some(active_frames) = all_layer_frames.get(active_layer_idx) {
            self.rebuild_atlas_from_frames(active_frames);
        }
        for (idx, frames) in all_layer_frames.into_iter().enumerate() {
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

        if let Some(active_frames) = all_layer_frames.get(active_layer_idx) {
            self.rebuild_atlas_from_frames(active_frames);
        }
        for (idx, frames) in all_layer_frames.into_iter().enumerate() {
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
}
