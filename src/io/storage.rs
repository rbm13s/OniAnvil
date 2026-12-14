use crate::model::metadata::ProjectMetadata;
use crate::model::project::Project;
use base64::Engine as _;
use image::{ImageFormat, RgbaImage};
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

pub enum IoEvent {
    ProjectLoaded(Project),
    ProjectSaved {
        doc_id: u64,
        path: Option<PathBuf>,
    },
    SingleFrameLoaded {
        doc_id: u64,
        frame_index: usize,
        rgba: RgbaImage,
    },
    SingleFrameExported,
    FrameSequenceLoaded(Project),
    FrameSequenceExported,
    SketchLoaded {
        doc_id: u64,
        rgba: RgbaImage,
        path_str: Option<String>,
        base64_png: String,
    },
    SlicerSheetLoaded {
        name: String,
        rgba: RgbaImage,
    },
    ImportPaletteImageLoaded {
        name: String,
        rgba: RgbaImage,
    },
    PaletteLoaded {
        doc_id: u64,
        colors: Vec<[u8; 4]>,
    },
    PaletteSaved,
    ExportedPngSaved,
    ExportedGifSaved,
    ExportedSpriteSheetJsonSaved,
    ExportedAsepriteSaved,
    ExportedGodotTresSaved,
    SaveCancelled,
    Error(String),
}

#[cfg(not(target_arch = "wasm32"))]
fn sanitize_sketch_rel_path(rel: &str) -> Option<&Path> {
    let p = Path::new(rel);
    if rel.is_empty()
        || p.is_absolute()
        || p.components().any(|c| {
            matches!(
                c,
                std::path::Component::ParentDir
                    | std::path::Component::RootDir
                    | std::path::Component::Prefix(_)
            )
        })
    {
        None
    } else {
        Some(p)
    }
}

fn cmp_natural(a: &str, b: &str) -> std::cmp::Ordering {
    let mut ia = a.chars().peekable();
    let mut ib = b.chars().peekable();

    loop {
        match (ia.peek(), ib.peek()) {
            (None, None) => return std::cmp::Ordering::Equal,
            (None, Some(_)) => return std::cmp::Ordering::Less,
            (Some(_), None) => return std::cmp::Ordering::Greater,
            (Some(&ca), Some(&cb)) => {
                if ca.is_ascii_digit() && cb.is_ascii_digit() {
                    let mut sa = String::new();
                    while let Some(&d) = ia.peek() {
                        if d.is_ascii_digit() {
                            sa.push(d);
                            ia.next();
                        } else {
                            break;
                        }
                    }
                    let mut sb = String::new();
                    while let Some(&d) = ib.peek() {
                        if d.is_ascii_digit() {
                            sb.push(d);
                            ib.next();
                        } else {
                            break;
                        }
                    }
                    let na = sa.parse::<u64>().unwrap_or(0);
                    let nb = sb.parse::<u64>().unwrap_or(0);
                    match na.cmp(&nb) {
                        std::cmp::Ordering::Equal => continue,
                        ord => return ord,
                    }
                } else {
                    let la = ca.to_ascii_lowercase();
                    let lb = cb.to_ascii_lowercase();
                    ia.next();
                    ib.next();
                    match la.cmp(&lb) {
                        std::cmp::Ordering::Equal => continue,
                        ord => return ord,
                    }
                }
            }
        }
    }
}

fn derive_sequence_base_name(first_stem: &str) -> String {
    let trimmed = first_stem
        .trim_end_matches(|c: char| c.is_ascii_digit())
        .trim_end_matches(['_', '-', ' ']);
    if trimmed.is_empty() {
        first_stem.to_string()
    } else {
        trimmed.to_string()
    }
}

#[derive(Clone, Default)]
pub struct IoManager {
    events: Arc<Mutex<Vec<IoEvent>>>,
}

impl IoManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push_event(&self, event: IoEvent) {
        if let Ok(mut guard) = self.events.lock() {
            guard.push(event);
        }
    }

    pub fn drain_events(&self) -> Vec<IoEvent> {
        if let Ok(mut guard) = self.events.lock() {
            std::mem::take(&mut *guard)
        } else {
            Vec::new()
        }
    }

    #[allow(dead_code)]
    pub fn companion_json_path(png_path: &Path) -> PathBuf {
        let stem = png_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("sprite");
        let clean_stem = stem.strip_suffix(".onianvil").unwrap_or(stem);
        let file_name = format!("{}.onianvil.json", clean_stem);
        match png_path.parent() {
            Some(parent) => parent.join(file_name),
            None => PathBuf::from(file_name),
        }
    }

    #[allow(dead_code)]
    pub fn companion_png_path(json_path: &Path) -> PathBuf {
        let name = json_path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("sprite.onianvil.json");
        let stem = name
            .strip_suffix(".onianvil.json")
            .or_else(|| name.strip_suffix(".json"))
            .unwrap_or("sprite");
        let file_name = format!("{}.png", stem);
        match json_path.parent() {
            Some(parent) => parent.join(file_name),
            None => PathBuf::from(file_name),
        }
    }

    pub fn encode_png_bytes(img: &RgbaImage) -> Result<Vec<u8>, String> {
        let mut buf = Vec::new();
        let mut cursor = Cursor::new(&mut buf);
        img.write_to(&mut cursor, ImageFormat::Png)
            .map_err(|e| e.to_string())?;
        Ok(buf)
    }

    pub const MAX_IMAGE_DIMENSION: u32 = 8192;

    pub fn decode_image_bytes(bytes: &[u8]) -> Result<RgbaImage, String> {
        let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes))
            .with_guessed_format()
            .map_err(|e| e.to_string())?;
        let mut limits = image::Limits::default();
        limits.max_image_width = Some(Self::MAX_IMAGE_DIMENSION);
        limits.max_image_height = Some(Self::MAX_IMAGE_DIMENSION);
        limits.max_alloc = Some(256 * 1024 * 1024);
        reader.limits(limits);
        let img = reader.decode().map_err(|e| e.to_string())?;
        Ok(img.to_rgba8())
    }

    pub fn decode_png_bytes(bytes: &[u8]) -> Result<RgbaImage, String> {
        let mut reader = image::ImageReader::with_format(std::io::Cursor::new(bytes), ImageFormat::Png);
        let mut limits = image::Limits::default();
        limits.max_image_width = Some(Self::MAX_IMAGE_DIMENSION);
        limits.max_image_height = Some(Self::MAX_IMAGE_DIMENSION);
        limits.max_alloc = Some(256 * 1024 * 1024);
        reader.limits(limits);
        let img = match reader.decode() {
            Ok(im) => im,
            Err(_) => {
                let mut fallback_reader = image::ImageReader::new(std::io::Cursor::new(bytes))
                    .with_guessed_format()
                    .map_err(|e| e.to_string())?;
                let mut fallback_limits = image::Limits::default();
                fallback_limits.max_image_width = Some(Self::MAX_IMAGE_DIMENSION);
                fallback_limits.max_image_height = Some(Self::MAX_IMAGE_DIMENSION);
                fallback_limits.max_alloc = Some(256 * 1024 * 1024);
                fallback_reader.limits(fallback_limits);
                fallback_reader.decode().map_err(|e| e.to_string())?
            }
        };
        Ok(img.to_rgba8())
    }

    /// Derives a clean project name from a file path (stripping `.png` and `.onianvil`).
    pub fn project_name_from_path(path: &Path) -> String {
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("sprite");
        let clean = stem.strip_suffix(".onianvil").unwrap_or(stem);
        if clean.trim().is_empty() {
            "sprite".to_string()
        } else {
            clean.to_string()
        }
    }

    pub fn build_project_from_bytes(
        png_bytes: &[u8],
        json_bytes: Option<&[u8]>,
        file_path: Option<PathBuf>,
    ) -> Result<Project, String> {
        let rgba = Self::decode_png_bytes(png_bytes)?;
        let width = rgba.width().max(1);
        let height = rgba.height().max(1);

        let default_name = file_path
            .as_ref()
            .map(|p| Self::project_name_from_path(p))
            .unwrap_or_else(|| "sprite".to_string());

        let mut metadata = if let Some(raw_json) = json_bytes {
            serde_json::from_slice::<ProjectMetadata>(raw_json)
                .map_err(|e| format!("Corrupted companion metadata JSON: {}", e))?
        } else {
            ProjectMetadata::new_config(default_name, width, height, 1, 1, None)
        };

        if metadata.frame_width == 0
            || metadata.frame_width > 8192
            || metadata.frame_height == 0
            || metadata.frame_height > 8192
        {
            return Err("Invalid frame dimensions in metadata".to_string());
        }
        if metadata.frame_count == 0 || metadata.frame_count > 4096 {
            return Err("Invalid frame_count in metadata".to_string());
        }
        metadata.columns = metadata.columns.max(1);
        let min_rows = metadata.frame_count.div_ceil(metadata.columns).max(1);
        if metadata.rows < min_rows {
            metadata.rows = min_rows;
        }
        let atlas_w = (metadata.columns as u64).saturating_mul(metadata.frame_width as u64);
        let atlas_h = (metadata.rows as u64).saturating_mul(metadata.frame_height as u64);
        if atlas_w > 8192 || atlas_h > 8192 {
            return Err("Atlas dimensions in metadata exceed 8192x8192 limit".to_string());
        }
        if (atlas_w as u32, atlas_h as u32) != (width, height) {
            return Err(format!(
                "Companion metadata atlas dimensions ({}x{}) do not match PNG ({}x{})",
                atlas_w, atlas_h, width, height
            ));
        }
        metadata.fps = metadata.fps.clamp(1, 120);
        while metadata.frames.len() < metadata.frame_count as usize {
            metadata.frames.push(crate::model::frame::FrameMeta::default());
        }
        metadata.frames.truncate(metadata.frame_count as usize);
        for f in &mut metadata.frames {
            f.hold_multiplier = f.hold_multiplier.clamp(1, 1000);
        }
        let max_f = (metadata.frame_count as usize).saturating_sub(1);
        for tag in &mut metadata.tags {
            tag.start_frame = tag.start_frame.min(max_f);
            tag.end_frame = tag.end_frame.min(max_f).max(tag.start_frame);
        }

        if metadata.layers.len() > 256 {
            return Err("Too many layers in metadata (max 256)".to_string());
        }

        let mut active_rgba = rgba;
        let has_embedded_layers =
            metadata.layers.len() > 1 || metadata.layers.iter().any(|l| l.embedded_base64.is_some());
        if has_embedded_layers {
            let expected_dims = active_rgba.dimensions();
            for layer in &mut metadata.layers {
                if let Some(b64) = layer.embedded_base64.take() {
                    let decoded_bytes = base64::engine::general_purpose::STANDARD
                        .decode(b64.trim())
                        .map_err(|e| format!("Corrupted base64 in layer '{}': {}", layer.name, e))?;
                    let layer_img = Self::decode_png_bytes(&decoded_bytes)
                        .map_err(|e| format!("Corrupted PNG in layer '{}': {}", layer.name, e))?;
                    if layer_img.dimensions() != expected_dims {
                        return Err(format!(
                            "Layer '{}' dimensions ({}x{}) do not match atlas ({}x{})",
                            layer.name,
                            layer_img.width(),
                            layer_img.height(),
                            expected_dims.0,
                            expected_dims.1
                        ));
                    }
                    layer.layer_rgba = Some(layer_img);
                }
            }
            let active_idx = metadata
                .active_layer
                .min(metadata.layers.len().saturating_sub(1));
            metadata.active_layer = active_idx;
            if let Some(img) = metadata.layers[active_idx].layer_rgba.clone() {
                active_rgba = img;
            } else if metadata.layers[active_idx].is_group {
                active_rgba =
                    image::RgbaImage::from_pixel(expected_dims.0, expected_dims.1, image::Rgba([0, 0, 0, 0]));
            } else {
                return Err(format!(
                    "Active layer '{}' missing embedded pixel buffer",
                    metadata.layers[active_idx].name
                ));
            }
        } else {
            for layer in &mut metadata.layers {
                layer.embedded_base64 = None;
            }
        }

        let mut project = Project::from_loaded(metadata, active_rgba, file_path.clone());
        project.normalize_layer_levels();
        if json_bytes.is_none() {
            let limit = project
                .metadata
                .target_color_limit
                .map(|l| l as usize)
                .unwrap_or(1024);
            let extracted = project.extract_unique_colors(limit);
            if !extracted.is_empty() {
                project.metadata.palette.colors = extracted;
            }
        }

        // Restore embedded or relative-path sketch reference if present
        if let Some(b64) = &project.metadata.sketch.embedded_base64 {
            if let Ok(decoded_bytes) = base64::engine::general_purpose::STANDARD.decode(b64.trim())
            {
                if let Ok(sketch_img) = Self::decode_image_bytes(&decoded_bytes) {
                    project.sketch_rgba = Some(sketch_img);
                    project.sketch_dirty = true;
                }
            }
        }

        #[cfg(not(target_arch = "wasm32"))]
        if project.sketch_rgba.is_none() {
            if let Some(rel) = &project.metadata.sketch.relative_path {
                if let (Some(parent), Some(safe_rel)) = (
                    file_path.as_ref().and_then(|p| p.parent()),
                    sanitize_sketch_rel_path(rel),
                ) {
                    let project_rel = parent.join(safe_rel);
                    if project_rel.exists() {
                        if let Ok(bytes) = std::fs::read(&project_rel) {
                            if let Ok(sketch_img) = Self::decode_image_bytes(&bytes) {
                                project.sketch_rgba = Some(sketch_img);
                                project.sketch_dirty = true;
                            }
                        }
                    }
                }
            }
        }

        Ok(project)
    }

    pub fn trigger_load_sketch_dialog(&self, doc_id: u64, ctx: egui::Context) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("Reference Images", &["png", "jpg", "jpeg", "webp", "gif"])
                .pick_file()
            {
                match std::fs::read(&path).map_err(|e| e.to_string()).and_then(|b| {
                    let rgba = Self::decode_image_bytes(&b)?;
                    let png_bytes = Self::encode_png_bytes(&rgba)?;
                    let b64 = base64::engine::general_purpose::STANDARD.encode(png_bytes);
                    Ok((rgba, b64))
                }) {
                    Ok((rgba, base64_png)) => {
                        self.push_event(IoEvent::SketchLoaded {
                            doc_id,
                            rgba,
                            path_str: Some(path.to_string_lossy().to_string()),
                            base64_png,
                        });
                    }
                    Err(err) => self.push_event(IoEvent::Error(err)),
                }
                ctx.request_repaint();
            }
        }

        #[cfg(target_arch = "wasm32")]
        {
            let io_clone = self.clone();
            wasm_bindgen_futures::spawn_local(async move {
                if let Some(file) = rfd::AsyncFileDialog::new()
                    .add_filter("Reference Images", &["png", "jpg", "jpeg", "webp", "gif"])
                    .pick_file()
                    .await
                {
                    let name = file.file_name();
                    let data = file.read().await;
                    match Self::decode_image_bytes(&data).and_then(|rgba| {
                        let png_bytes = Self::encode_png_bytes(&rgba)?;
                        let b64 = base64::engine::general_purpose::STANDARD.encode(png_bytes);
                        Ok((rgba, b64))
                    }) {
                        Ok((rgba, base64_png)) => {
                            io_clone.push_event(IoEvent::SketchLoaded {
                                doc_id,
                                rgba,
                                path_str: Some(name),
                                base64_png,
                            });
                        }
                        Err(err) => io_clone.push_event(IoEvent::Error(err)),
                    }
                    ctx.request_repaint();
                }
            });
        }
    }

    pub fn trigger_open_dialog(&self, ctx: egui::Context) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("OniAnvil / Aseprite", &["png", "json", "ase", "aseprite"])
                .pick_file()
            {
                match Self::load_from_native_path(&path) {
                    Ok(project) => self.push_event(IoEvent::ProjectLoaded(project)),
                    Err(err) => self.push_event(IoEvent::Error(err)),
                }
                ctx.request_repaint();
            }
        }

        #[cfg(target_arch = "wasm32")]
        {
            let io_clone = self.clone();
            wasm_bindgen_futures::spawn_local(async move {
                if let Some(files) = rfd::AsyncFileDialog::new()
                    .add_filter("OniAnvil / Aseprite", &["png", "json", "ase", "aseprite"])
                    .pick_files()
                    .await
                {
                    let mut png_bytes: Option<(String, Vec<u8>)> = None;
                    let mut json_bytes: Option<Vec<u8>> = None;
                    let mut ase_bytes: Option<(String, Vec<u8>)> = None;

                    for f in files {
                        let name = f.file_name();
                        let data = f.read().await;
                        let lower = name.to_lowercase();
                        if lower.ends_with(".aseprite") || lower.ends_with(".ase") {
                            ase_bytes = Some((name, data));
                        } else if lower.ends_with(".png") {
                            png_bytes = Some((name, data));
                        } else if lower.ends_with(".json") {
                            json_bytes = Some(data);
                        }
                    }

                    if let Some((name, a_bytes)) = ase_bytes {
                        let stem = Path::new(&name).file_stem().and_then(|s| s.to_str());
                        match crate::io::aseprite_import::decode_aseprite_bytes(&a_bytes, stem) {
                            Ok(project) => io_clone.push_event(IoEvent::ProjectLoaded(project)),
                            Err(err) => io_clone.push_event(IoEvent::Error(err)),
                        }
                        ctx.request_repaint();
                        return;
                    }

                    if let Some((name, p_bytes)) = png_bytes {
                        match Self::build_project_from_bytes(
                            &p_bytes,
                            json_bytes.as_deref(),
                            Some(PathBuf::from(name)),
                        ) {
                            Ok(project) => io_clone.push_event(IoEvent::ProjectLoaded(project)),
                            Err(err) => io_clone.push_event(IoEvent::Error(err)),
                        }
                        ctx.request_repaint();
                    }
                }
            });
        }
    }

    pub(crate) fn metadata_needs_raw_layer_embed(meta: &ProjectMetadata) -> bool {
        if meta.layers.len() > 1 {
            return true;
        }
        meta.layers.first().is_some_and(|l| {
            !l.visible
                || (l.opacity - 1.0).abs() > 1e-4
                || l.has_custom_cel_opacities()
                || l.clip_to_below
                || l.is_group
        })
    }

    fn populate_embedded_media(
        meta: &mut ProjectMetadata,
        project: &Project,
    ) -> Result<(), String> {
        if Self::metadata_needs_raw_layer_embed(meta) {
            let active_idx = project
                .metadata
                .active_layer
                .min(meta.layers.len().saturating_sub(1));
            for (idx, layer) in meta.layers.iter_mut().enumerate() {
                if layer.is_group {
                    layer.embedded_base64 = None;
                    continue;
                }
                let src_opt = if idx == active_idx {
                    Some(&project.atlas_rgba)
                } else {
                    layer.layer_rgba.as_ref()
                };
                if let Some(img) = src_opt {
                    let l_png = Self::encode_png_bytes(img).map_err(|e| {
                        format!("Failed to encode layer '{}': {}", layer.name, e)
                    })?;
                    layer.embedded_base64 =
                        Some(base64::engine::general_purpose::STANDARD.encode(l_png));
                }
            }
        } else {
            for layer in &mut meta.layers {
                layer.embedded_base64 = None;
            }
        }
        if meta.sketch.embed_in_json {
            if meta.sketch.embedded_base64.is_none() {
                if let Some(sketch_img) = &project.sketch_rgba {
                    let s_png = Self::encode_png_bytes(sketch_img)
                        .map_err(|e| format!("Failed to encode sketch: {}", e))?;
                    meta.sketch.embedded_base64 =
                        Some(base64::engine::general_purpose::STANDARD.encode(s_png));
                }
            }
        } else {
            meta.sketch.embedded_base64 = None;
        }
        Ok(())
    }

    pub fn trigger_save(
        &self,
        doc_id: u64,
        project: &Project,
        force_dialog: bool,
        ctx: egui::Context,
    ) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let should_show_dialog = force_dialog || project.file_path.is_none();
            let target_path = if !should_show_dialog {
                project.file_path.clone()
            } else {
                None
            };

            let resolved_path = target_path.or_else(|| {
                let default_file = format!("{}.png", project.metadata.project_name);
                let mut dialog = rfd::FileDialog::new()
                    .set_file_name(&default_file)
                    .add_filter("PNG Sprite Sheet", &["png"]);
                if let Some(parent) = project.file_path.as_ref().and_then(|p| p.parent()) {
                    dialog = dialog.set_directory(parent);
                }
                dialog.save_file()
            });

            if let Some(png_path) = resolved_path {
                match Self::save_to_native_path(project, &png_path) {
                    Ok(()) => self.push_event(IoEvent::ProjectSaved {
                        doc_id,
                        path: Some(png_path),
                    }),
                    Err(err) => self.push_event(IoEvent::Error(err)),
                }
                ctx.request_repaint();
            } else {
                self.push_event(IoEvent::SaveCancelled);
                ctx.request_repaint();
            }
        }

        #[cfg(target_arch = "wasm32")]
        {
            let _ = force_dialog;
            let io_clone = self.clone();
            let composited = project.composited_atlas_rgba();
            let png_res = Self::encode_png_bytes(&composited);
            let mut meta_clone = project.metadata.clone();
            let json_res = Self::populate_embedded_media(&mut meta_clone, project)
                .and_then(|()| serde_json::to_vec_pretty(&meta_clone).map_err(|e| e.to_string()));
            let base_name = project.metadata.project_name.clone();

            wasm_bindgen_futures::spawn_local(async move {
                match (png_res, json_res) {
                    (Ok(png_bytes), Ok(json_bytes)) => {
                        let mut saved_png = false;
                        let mut saved_json = false;
                        let mut write_err: Option<String> = None;
                        if let Some(handle) = rfd::AsyncFileDialog::new()
                            .set_file_name(format!("{}.png", base_name))
                            .save_file()
                            .await
                        {
                            match handle.write(&png_bytes).await {
                                Ok(()) => saved_png = true,
                                Err(e) => write_err = Some(e.to_string()),
                            }
                        }
                        if saved_png && write_err.is_none() {
                            if let Some(handle) = rfd::AsyncFileDialog::new()
                                .set_file_name(format!("{}.onianvil.json", base_name))
                                .save_file()
                                .await
                            {
                                match handle.write(&json_bytes).await {
                                    Ok(()) => saved_json = true,
                                    Err(e) => write_err = Some(e.to_string()),
                                }
                            }
                        }
                        if let Some(err) = write_err {
                            io_clone.push_event(IoEvent::Error(err));
                        } else if saved_png && saved_json {
                            io_clone.push_event(IoEvent::ProjectSaved {
                                doc_id,
                                path: None,
                            });
                        } else {
                            io_clone.push_event(IoEvent::SaveCancelled);
                        }
                        ctx.request_repaint();
                    }
                    (Err(e), _) | (_, Err(e)) => {
                        io_clone.push_event(IoEvent::Error(e));
                        ctx.request_repaint();
                    }
                }
            });
        }
    }

    pub fn handle_dropped_files(&self, dropped: &[egui::DroppedFileHandle], ctx: egui::Context) {
        if dropped.is_empty() {
            return;
        }

        #[cfg(not(target_arch = "wasm32"))]
        {
            let mut png_paths: Vec<PathBuf> = dropped
                .iter()
                .map(|f| f.path().to_path_buf())
                .filter(|p| {
                    p.extension()
                        .and_then(|e| e.to_str())
                        .map(|e| e.eq_ignore_ascii_case("png"))
                        .unwrap_or(false)
                })
                .collect();

            if png_paths.len() > 1 {
                png_paths.sort_by(|a, b| {
                    let na = a.file_name().and_then(|s| s.to_str()).unwrap_or("");
                    let nb = b.file_name().and_then(|s| s.to_str()).unwrap_or("");
                    cmp_natural(na, nb)
                });
                let first_stem = png_paths[0]
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("anim");
                let base_name = derive_sequence_base_name(first_stem);
                let mut frames = Vec::new();
                for p in png_paths {
                    if let Ok(bytes) = std::fs::read(&p) {
                        if let Ok(rgba) = Self::decode_png_bytes(&bytes) {
                            frames.push(rgba);
                        }
                    }
                }
                if let Some(proj) = Project::from_frame_sequence(base_name, &frames) {
                    self.push_event(IoEvent::FrameSequenceLoaded(proj));
                    ctx.request_repaint();
                    return;
                }
            }

            for file in dropped {
                let path = file.path();
                if path.is_file() {
                    if let Ok(project) = Self::load_from_native_path(path) {
                        self.push_event(IoEvent::ProjectLoaded(project));
                        ctx.request_repaint();
                        return;
                    }
                } else if let Ok(bytes) = file.bytes() {
                    let name = file.path().file_name().and_then(|s| s.to_str()).unwrap_or("image.png");
                    let lower = name.to_lowercase();
                    if lower.ends_with(".aseprite") || lower.ends_with(".ase") {
                        let stem = file.path().file_stem().and_then(|s| s.to_str());
                        match crate::io::aseprite_import::decode_aseprite_bytes(&bytes, stem) {
                            Ok(project) => self.push_event(IoEvent::ProjectLoaded(project)),
                            Err(e) => self.push_event(IoEvent::Error(e)),
                        }
                        ctx.request_repaint();
                        return;
                    }
                    if let Ok(project) = Self::build_project_from_bytes(&bytes, None, Some(PathBuf::from(name))) {
                        self.push_event(IoEvent::ProjectLoaded(project));
                        ctx.request_repaint();
                        return;
                    }
                }
            }
        }

        #[cfg(target_arch = "wasm32")]
        {
            let files: Vec<egui::DroppedFileHandle> = dropped.to_vec();
            let io_clone = self.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let mut pngs: Vec<(String, Vec<u8>)> = Vec::new();
                let mut jsons: Vec<(String, Vec<u8>)> = Vec::new();
                let mut ases: Vec<(String, Vec<u8>)> = Vec::new();
                for f in files {
                    let name = f.path().to_string_lossy().to_string();
                    if let Ok(bytes) = f.bytes_async().await {
                        let lower = name.to_lowercase();
                        if lower.ends_with(".aseprite") || lower.ends_with(".ase") {
                            ases.push((name, bytes));
                        } else if lower.ends_with(".png") {
                            pngs.push((name, bytes));
                        } else if lower.ends_with(".json") {
                            jsons.push((name, bytes));
                        }
                    }
                }

                if let Some((ase_name, ase_bytes)) = ases.into_iter().next() {
                    let stem = Path::new(&ase_name).file_stem().and_then(|s| s.to_str());
                    match crate::io::aseprite_import::decode_aseprite_bytes(&ase_bytes, stem) {
                        Ok(project) => io_clone.push_event(IoEvent::ProjectLoaded(project)),
                        Err(e) => io_clone.push_event(IoEvent::Error(e)),
                    }
                    ctx.request_repaint();
                    return;
                }

                if pngs.len() > 1 {
                    pngs.sort_by(|a, b| cmp_natural(&a.0, &b.0));
                    let first_stem = Path::new(&pngs[0].0)
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("anim");
                    let base_name = derive_sequence_base_name(first_stem);
                    let mut frames = Vec::with_capacity(pngs.len());
                    for (_, bytes) in &pngs {
                        match Self::decode_png_bytes(bytes) {
                            Ok(rgba) => frames.push(rgba),
                            Err(e) => {
                                io_clone.push_event(IoEvent::Error(e));
                                ctx.request_repaint();
                                return;
                            }
                        }
                    }
                    if let Some(proj) = Project::from_frame_sequence(base_name, &frames) {
                        io_clone.push_event(IoEvent::FrameSequenceLoaded(proj));
                    } else {
                        io_clone.push_event(IoEvent::Error(
                            "No valid PNG frames dropped".to_string(),
                        ));
                    }
                    ctx.request_repaint();
                    return;
                }

                if let Some((png_name, png_bytes)) = pngs.into_iter().next() {
                    let expected_companion = Self::companion_json_path(Path::new(&png_name))
                        .to_string_lossy()
                        .to_lowercase();
                    let png_stem = Path::new(&png_name)
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .map(|s| s.to_lowercase())
                        .unwrap_or_default();
                    let json_bytes = jsons
                        .iter()
                        .find(|(jn, _)| jn.to_lowercase() == expected_companion)
                        .or_else(|| {
                            jsons.iter().find(|(jn, _)| {
                                Path::new(jn)
                                    .file_stem()
                                    .and_then(|s| s.to_str())
                                    .is_some_and(|s| s.to_lowercase() == png_stem)
                            })
                        })
                        .or_else(|| (jsons.len() == 1).then(|| &jsons[0]))
                        .map(|(_, b)| b.as_slice());

                    match Self::build_project_from_bytes(
                        &png_bytes,
                        json_bytes,
                        Some(PathBuf::from(png_name)),
                    ) {
                        Ok(project) => io_clone.push_event(IoEvent::ProjectLoaded(project)),
                        Err(e) => io_clone.push_event(IoEvent::Error(e)),
                    }
                    ctx.request_repaint();
                }
            });
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn load_from_native_path(path: &Path) -> Result<Project, String> {
        let is_ase = path
            .extension()
            .and_then(|s| s.to_str())
            .map(|s| s.eq_ignore_ascii_case("ase") || s.eq_ignore_ascii_case("aseprite"))
            .unwrap_or(false);
        if is_ase {
            let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
            let stem = path.file_stem().and_then(|s| s.to_str());
            return crate::io::aseprite_import::decode_aseprite_bytes(&bytes, stem);
        }

        let is_json = path
            .extension()
            .and_then(|s| s.to_str())
            .map(|s| s.eq_ignore_ascii_case("json"))
            .unwrap_or(false);

        let (png_path, json_path) = if is_json {
            (Self::companion_png_path(path), path.to_path_buf())
        } else {
            (path.to_path_buf(), Self::companion_json_path(path))
        };

        let png_bytes = std::fs::read(&png_path).map_err(|e| e.to_string())?;
        let json_bytes = match std::fs::read(&json_path) {
            Ok(bytes) => Some(bytes),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => {
                return Err(format!(
                    "Failed to read companion metadata '{}': {}",
                    json_path.display(),
                    e
                ));
            }
        };

        Self::build_project_from_bytes(&png_bytes, json_bytes.as_deref(), Some(png_path))
    }

    /// Loads the embedded demo project (Walking Cat, 12 frames, 80x64).
    pub fn load_demo_cat_project() -> Result<Project, String> {
        let png_bytes = include_bytes!("../../assets/samples/cat_walk.png");
        let json_bytes = include_bytes!("../../assets/samples/cat_walk.onianvil.json");
        Self::build_project_from_bytes(png_bytes, Some(json_bytes), None)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn save_to_native_path(project: &Project, png_path: &Path) -> Result<(), String> {
        let json_path = Self::companion_json_path(png_path);
        let composited = project.composited_atlas_rgba();
        let png_bytes = Self::encode_png_bytes(&composited)?;

        let mut meta_to_save = project.metadata.clone();
        meta_to_save.project_name = Self::project_name_from_path(png_path);
        Self::populate_embedded_media(&mut meta_to_save, project)?;

        // Convert absolute sketch path to relative path if in the same folder; clear unsafe paths.
        if let (Some(parent), Some(rel_str)) = (
            png_path.parent(),
            meta_to_save.sketch.relative_path.clone(),
        ) {
            let sp = Path::new(&rel_str);
            if sp.is_absolute() {
                meta_to_save.sketch.relative_path = sp
                    .strip_prefix(parent)
                    .ok()
                    .map(|stripped| stripped.to_string_lossy().to_string());
            } else if sanitize_sketch_rel_path(&rel_str).is_none() {
                meta_to_save.sketch.relative_path = None;
            }
        }

        let json_string =
            serde_json::to_string_pretty(&meta_to_save).map_err(|e| e.to_string())?;

        let tmp_png = png_path.with_extension("png.tmp");
        let tmp_json = json_path.with_extension("json.tmp");

        let write_and_sync = |p: &Path, bytes: &[u8]| -> Result<(), std::io::Error> {
            use std::io::Write;
            let mut file = std::fs::File::create(p)?;
            file.write_all(bytes)?;
            file.sync_all()
        };

        if let Err(e) = write_and_sync(&tmp_png, &png_bytes) {
            let _ = std::fs::remove_file(&tmp_png);
            return Err(format!("Failed to write temporary PNG: {}", e));
        }
        if let Err(e) = write_and_sync(&tmp_json, json_string.as_bytes()) {
            let _ = std::fs::remove_file(&tmp_png);
            let _ = std::fs::remove_file(&tmp_json);
            return Err(format!("Failed to write temporary metadata JSON: {}", e));
        }

        let bak_png = png_path.with_extension("png.bak");
        let bak_json = json_path.with_extension("json.bak");
        let png_existed = png_path.exists();
        let json_existed = json_path.exists();

        // 1. Create rollback backups without deleting canonical files first
        if png_existed {
            let _ = std::fs::remove_file(&bak_png);
            if let Err(e) = std::fs::rename(png_path, &bak_png) {
                let _ = std::fs::remove_file(&tmp_png);
                let _ = std::fs::remove_file(&tmp_json);
                return Err(format!("Failed to backup original PNG: {}", e));
            }
        }
        if json_existed {
            let _ = std::fs::remove_file(&bak_json);
            if let Err(e) = std::fs::rename(&json_path, &bak_json) {
                if png_existed {
                    let _ = std::fs::rename(&bak_png, png_path);
                }
                let _ = std::fs::remove_file(&tmp_png);
                let _ = std::fs::remove_file(&tmp_json);
                return Err(format!("Failed to backup original JSON: {}", e));
            }
        }

        // 2. Replace canonical targets in-place with flushed temp files
        if let Err(e) = std::fs::rename(&tmp_png, png_path) {
            if png_existed {
                let _ = std::fs::rename(&bak_png, png_path);
            }
            if json_existed {
                let _ = std::fs::rename(&bak_json, &json_path);
            }
            let _ = std::fs::remove_file(&tmp_png);
            let _ = std::fs::remove_file(&tmp_json);
            return Err(format!("Failed to finalize PNG save: {}", e));
        }

        if let Err(e) = std::fs::rename(&tmp_json, &json_path) {
            if png_existed {
                let _ = std::fs::remove_file(png_path);
                let _ = std::fs::rename(&bak_png, png_path);
            } else {
                let _ = std::fs::remove_file(png_path);
            }
            if json_existed {
                let _ = std::fs::rename(&bak_json, &json_path);
            }
            let _ = std::fs::remove_file(&tmp_json);
            return Err(format!("Failed to finalize JSON save: {}", e));
        }

        // 3. Both succeeded! Clean up backups.
        if png_existed {
            let _ = std::fs::remove_file(&bak_png);
        }
        if json_existed {
            let _ = std::fs::remove_file(&bak_json);
        }
        Ok(())
    }

    pub fn trigger_load_slicer_sheet_dialog(&self, ctx: egui::Context) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("Sprite Sheet PNG", &["png"])
                .pick_file()
            {
                let name = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("sliced_sprite")
                    .to_string();
                match std::fs::read(&path)
                    .map_err(|e| e.to_string())
                    .and_then(|b| Self::decode_png_bytes(&b))
                {
                    Ok(rgba) => self.push_event(IoEvent::SlicerSheetLoaded { name, rgba }),
                    Err(err) => self.push_event(IoEvent::Error(err)),
                }
                ctx.request_repaint();
            }
        }

        #[cfg(target_arch = "wasm32")]
        {
            let io_clone = self.clone();
            wasm_bindgen_futures::spawn_local(async move {
                if let Some(file) = rfd::AsyncFileDialog::new()
                    .add_filter("Sprite Sheet PNG", &["png"])
                    .pick_file()
                    .await
                {
                    let raw_name = file.file_name();
                    let name = raw_name
                        .strip_suffix(".png")
                        .unwrap_or(&raw_name)
                        .to_string();
                    let data = file.read().await;
                    match Self::decode_png_bytes(&data) {
                        Ok(rgba) => io_clone.push_event(IoEvent::SlicerSheetLoaded { name, rgba }),
                        Err(err) => io_clone.push_event(IoEvent::Error(err)),
                    }
                    ctx.request_repaint();
                }
            });
        }
    }

    pub fn trigger_import_single_frame_dialog(
        &self,
        doc_id: u64,
        frame_index: usize,
        ctx: egui::Context,
    ) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("Frame PNG", &["png"])
                .pick_file()
            {
                match std::fs::read(&path)
                    .map_err(|e| e.to_string())
                    .and_then(|b| Self::decode_png_bytes(&b))
                {
                    Ok(rgba) => self.push_event(IoEvent::SingleFrameLoaded {
                        doc_id,
                        frame_index,
                        rgba,
                    }),
                    Err(err) => self.push_event(IoEvent::Error(err)),
                }
                ctx.request_repaint();
            }
        }

        #[cfg(target_arch = "wasm32")]
        {
            let io_clone = self.clone();
            wasm_bindgen_futures::spawn_local(async move {
                if let Some(file) = rfd::AsyncFileDialog::new()
                    .add_filter("Frame PNG", &["png"])
                    .pick_file()
                    .await
                {
                    let data = file.read().await;
                    match Self::decode_png_bytes(&data) {
                        Ok(rgba) => io_clone.push_event(IoEvent::SingleFrameLoaded {
                            doc_id,
                            frame_index,
                            rgba,
                        }),
                        Err(err) => io_clone.push_event(IoEvent::Error(err)),
                    }
                    ctx.request_repaint();
                }
            });
        }
    }

    pub fn trigger_export_single_frame_dialog(
        &self,
        default_name: &str,
        frame_rgba: RgbaImage,
        ctx: egui::Context,
    ) {
        let png_res = Self::encode_png_bytes(&frame_rgba);

        #[cfg(not(target_arch = "wasm32"))]
        {
            match png_res {
                Ok(png_bytes) => {
                    if let Some(path) = rfd::FileDialog::new()
                        .set_file_name(default_name)
                        .add_filter("Frame PNG", &["png"])
                        .save_file()
                    {
                        match std::fs::write(path, png_bytes) {
                            Ok(()) => self.push_event(IoEvent::SingleFrameExported),
                            Err(e) => self.push_event(IoEvent::Error(e.to_string())),
                        }
                        ctx.request_repaint();
                    }
                }
                Err(e) => {
                    self.push_event(IoEvent::Error(e));
                    ctx.request_repaint();
                }
            }
        }

        #[cfg(target_arch = "wasm32")]
        {
            let io_clone = self.clone();
            let file_name = default_name.to_string();
            wasm_bindgen_futures::spawn_local(async move {
                match png_res {
                    Ok(png_bytes) => {
                        if let Some(handle) = rfd::AsyncFileDialog::new()
                            .set_file_name(&file_name)
                            .save_file()
                            .await
                        {
                            match handle.write(&png_bytes).await {
                                Ok(()) => io_clone.push_event(IoEvent::SingleFrameExported),
                                Err(e) => io_clone.push_event(IoEvent::Error(e.to_string())),
                            }
                            ctx.request_repaint();
                        }
                    }
                    Err(e) => {
                        io_clone.push_event(IoEvent::Error(e));
                        ctx.request_repaint();
                    }
                }
            });
        }
    }

    pub fn trigger_import_frame_sequence_dialog(&self, ctx: egui::Context) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(mut paths) = rfd::FileDialog::new()
                .add_filter("Frame Sequence PNGs", &["png"])
                .pick_files()
            {
                if paths.is_empty() {
                    return;
                }
                paths.sort_by(|a, b| {
                    let na = a.file_name().and_then(|s| s.to_str()).unwrap_or("");
                    let nb = b.file_name().and_then(|s| s.to_str()).unwrap_or("");
                    cmp_natural(na, nb)
                });
                let first_stem = paths[0]
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("anim");
                let base_name = derive_sequence_base_name(first_stem);

                let mut frames = Vec::with_capacity(paths.len());
                for p in paths {
                    if let Ok(bytes) = std::fs::read(&p) {
                        if let Ok(rgba) = Self::decode_png_bytes(&bytes) {
                            frames.push(rgba);
                        }
                    }
                }

                if let Some(proj) = Project::from_frame_sequence(base_name, &frames) {
                    self.push_event(IoEvent::FrameSequenceLoaded(proj));
                } else {
                    self.push_event(IoEvent::Error("No valid PNG frames selected".to_string()));
                }
                ctx.request_repaint();
            }
        }

        #[cfg(target_arch = "wasm32")]
        {
            let io_clone = self.clone();
            wasm_bindgen_futures::spawn_local(async move {
                if let Some(files) = rfd::AsyncFileDialog::new()
                    .add_filter("Frame Sequence PNGs", &["png"])
                    .pick_files()
                    .await
                {
                    if files.is_empty() {
                        return;
                    }
                    let mut named_data = Vec::with_capacity(files.len());
                    for f in files {
                        named_data.push((f.file_name(), f.read().await));
                    }
                    named_data.sort_by(|a, b| cmp_natural(&a.0, &b.0));

                    let first_stem = named_data[0]
                        .0
                        .strip_suffix(".png")
                        .or_else(|| named_data[0].0.strip_suffix(".PNG"))
                        .unwrap_or(&named_data[0].0);
                    let base_name = derive_sequence_base_name(first_stem);

                    let mut frames = Vec::with_capacity(named_data.len());
                    for (_, bytes) in named_data {
                        if let Ok(rgba) = Self::decode_png_bytes(&bytes) {
                            frames.push(rgba);
                        }
                    }

                    if let Some(proj) = Project::from_frame_sequence(base_name, &frames) {
                        io_clone.push_event(IoEvent::FrameSequenceLoaded(proj));
                    } else {
                        io_clone.push_event(IoEvent::Error(
                            "No valid PNG frames selected".to_string(),
                        ));
                    }
                    ctx.request_repaint();
                }
            });
        }
    }

    pub fn trigger_export_frame_sequence_dialog(&self, project: &Project, ctx: egui::Context) {
        let frames = project.extract_all_frames();
        if frames.is_empty() {
            return;
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let default_file = format!("{}.png", project.metadata.project_name);
            if let Some(chosen_path) = rfd::FileDialog::new()
                .set_file_name(&default_file)
                .add_filter("Frame Sequence Base PNG (e.g. walk.png)", &["png"])
                .save_file()
            {
                let parent = chosen_path
                    .parent()
                    .map(|p| p.to_path_buf())
                    .unwrap_or_else(|| PathBuf::from("."));
                let stem = chosen_path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or(&project.metadata.project_name);

                let mut all_ok = true;
                for (i, frame_img) in frames.iter().enumerate() {
                    let file_name = format!("{}{}.png", stem, i + 1);
                    let target = parent.join(file_name);
                    match Self::encode_png_bytes(frame_img)
                        .and_then(|bytes| std::fs::write(&target, bytes).map_err(|e| e.to_string()))
                    {
                        Ok(()) => {}
                        Err(e) => {
                            self.push_event(IoEvent::Error(e));
                            all_ok = false;
                            break;
                        }
                    }
                }
                if all_ok {
                    self.push_event(IoEvent::FrameSequenceExported);
                }
                ctx.request_repaint();
            }
        }

        #[cfg(target_arch = "wasm32")]
        {
            let io_clone = self.clone();
            let base_stem = project.metadata.project_name.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let mut all_ok = true;
                for (i, frame_img) in frames.iter().enumerate() {
                    match Self::encode_png_bytes(frame_img) {
                        Ok(png_bytes) => {
                            let fname = format!("{}{}.png", base_stem, i + 1);
                            if let Some(handle) = rfd::AsyncFileDialog::new()
                                .set_file_name(&fname)
                                .save_file()
                                .await
                            {
                                if let Err(e) = handle.write(&png_bytes).await {
                                    io_clone.push_event(IoEvent::Error(e.to_string()));
                                    all_ok = false;
                                    break;
                                }
                            } else {
                                all_ok = false;
                                break;
                            }
                        }
                        Err(e) => {
                            io_clone.push_event(IoEvent::Error(e));
                            all_ok = false;
                            break;
                        }
                    }
                }
                if all_ok {
                    io_clone.push_event(IoEvent::FrameSequenceExported);
                }
                ctx.request_repaint();
            });
        }
    }

    pub fn trigger_import_palette_dialog(&self, doc_id: u64, ctx: egui::Context) {
        use crate::model::palette::parse_palette_text;

        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter(
                    "Palette / Image (.png, .hex, .pal, .jpg, .webp)",
                    &["png", "hex", "pal", "txt", "gpl", "jpg", "jpeg", "webp"],
                )
                .pick_file()
            {
                let is_img_ext = path
                    .extension()
                    .and_then(|s| s.to_str())
                    .map(|s| {
                        s.eq_ignore_ascii_case("png")
                            || s.eq_ignore_ascii_case("jpg")
                            || s.eq_ignore_ascii_case("jpeg")
                            || s.eq_ignore_ascii_case("webp")
                    })
                    .unwrap_or(false);

                match std::fs::read(&path) {
                    Ok(bytes) => {
                        let file_name = path
                            .file_name()
                            .and_then(|s| s.to_str())
                            .unwrap_or("palette.png")
                            .to_string();

                        if is_img_ext || bytes.starts_with(b"\x89PNG") {
                            match Self::decode_image_bytes(&bytes) {
                                Ok(rgba) => {
                                    self.push_event(IoEvent::ImportPaletteImageLoaded {
                                        name: file_name,
                                        rgba,
                                    });
                                }
                                Err(e) => {
                                    self.push_event(IoEvent::Error(format!(
                                        "Failed to decode palette image: {}",
                                        e
                                    )));
                                }
                            }
                        } else {
                            match String::from_utf8(bytes) {
                                Ok(text) => {
                                    let cols = parse_palette_text(&text);
                                    if cols.is_empty() {
                                        self.push_event(IoEvent::Error(
                                            "Palette file contains no recognizable colors"
                                                .to_string(),
                                        ));
                                    } else {
                                        self.push_event(IoEvent::PaletteLoaded {
                                            doc_id,
                                            colors: cols,
                                        });
                                    }
                                }
                                Err(e) => {
                                    self.push_event(IoEvent::Error(format!(
                                        "Failed to read palette text as UTF-8: {}",
                                        e
                                    )));
                                }
                            }
                        }
                    }
                    Err(e) => {
                        self.push_event(IoEvent::Error(e.to_string()));
                    }
                }
                ctx.request_repaint();
            }
        }

        #[cfg(target_arch = "wasm32")]
        {
            let io_clone = self.clone();
            wasm_bindgen_futures::spawn_local(async move {
                if let Some(file) = rfd::AsyncFileDialog::new()
                    .add_filter(
                        "Palette / Image (.png, .hex, .pal, .jpg, .webp)",
                        &["png", "hex", "pal", "txt", "gpl", "jpg", "jpeg", "webp"],
                    )
                    .pick_file()
                    .await
                {
                    let name = file.file_name();
                    let name_lower = name.to_lowercase();
                    let bytes = file.read().await;
                    let is_img = name_lower.ends_with(".png")
                        || name_lower.ends_with(".jpg")
                        || name_lower.ends_with(".jpeg")
                        || name_lower.ends_with(".webp")
                        || bytes.starts_with(b"\x89PNG");
                    if is_img {
                        match Self::decode_image_bytes(&bytes) {
                            Ok(rgba) => {
                                io_clone.push_event(IoEvent::ImportPaletteImageLoaded {
                                    name,
                                    rgba,
                                });
                            }
                            Err(e) => {
                                io_clone.push_event(IoEvent::Error(format!(
                                    "Failed to decode palette image: {}",
                                    e
                                )));
                            }
                        }
                    } else {
                        match String::from_utf8(bytes) {
                            Ok(text) => {
                                let cols = parse_palette_text(&text);
                                if cols.is_empty() {
                                    io_clone.push_event(IoEvent::Error(
                                        "Palette file contains no recognizable colors".to_string(),
                                    ));
                                } else {
                                    io_clone.push_event(IoEvent::PaletteLoaded {
                                        doc_id,
                                        colors: cols,
                                    });
                                }
                            }
                            Err(e) => {
                                io_clone.push_event(IoEvent::Error(format!(
                                    "Failed to read palette text as UTF-8: {}",
                                    e
                                )));
                            }
                        }
                    }
                    ctx.request_repaint();
                }
            });
        }
    }

    pub fn trigger_export_palette_dialog(&self, colors: &[[u8; 4]], ctx: egui::Context) {
        use crate::model::palette::{encode_palette_png, format_palette_hex};
        let hex_text = format_palette_hex(colors);
        let png_res = encode_palette_png(colors);

        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(path) = rfd::FileDialog::new()
                .set_file_name("palette.png")
                .add_filter("PNG Palette (.png)", &["png"])
                .add_filter("Hex Palette (.hex)", &["hex"])
                .save_file()
            {
                let is_png = path
                    .extension()
                    .and_then(|s| s.to_str())
                    .map(|s| s.eq_ignore_ascii_case("png"))
                    .unwrap_or(false);

                let res: Result<(), String> = if is_png {
                    png_res.and_then(|png_bytes| {
                        std::fs::write(path, png_bytes).map_err(|e| e.to_string())
                    })
                } else {
                    std::fs::write(path, hex_text).map_err(|e| e.to_string())
                };

                match res {
                    Ok(()) => self.push_event(IoEvent::PaletteSaved),
                    Err(e) => self.push_event(IoEvent::Error(e)),
                }
                ctx.request_repaint();
            }
        }

        #[cfg(target_arch = "wasm32")]
        {
            let io_clone = self.clone();
            wasm_bindgen_futures::spawn_local(async move {
                if let Some(handle) = rfd::AsyncFileDialog::new()
                    .set_file_name("palette.png")
                    .save_file()
                    .await
                {
                    let is_png = handle.file_name().to_lowercase().ends_with(".png");
                    let res: Result<(), String> = if is_png {
                        match png_res {
                            Ok(png_bytes) => handle.write(&png_bytes).await.map_err(|e| e.to_string()),
                            Err(e) => Err(e),
                        }
                    } else {
                        handle.write(hex_text.as_bytes()).await.map_err(|e| e.to_string())
                    };
                    match res {
                        Ok(()) => io_clone.push_event(IoEvent::PaletteSaved),
                        Err(e) => io_clone.push_event(IoEvent::Error(e)),
                    }
                    ctx.request_repaint();
                }
            });
        }
    }

    pub fn trigger_export_palette_hex_dialog(&self, colors: &[[u8; 4]], ctx: egui::Context) {
        use crate::model::palette::format_palette_hex;
        let hex_text = format_palette_hex(colors);

        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(path) = rfd::FileDialog::new()
                .set_file_name("palette.hex")
                .add_filter("Hex Palette (.hex)", &["hex"])
                .save_file()
            {
                match std::fs::write(path, hex_text) {
                    Ok(()) => self.push_event(IoEvent::PaletteSaved),
                    Err(e) => self.push_event(IoEvent::Error(e.to_string())),
                }
                ctx.request_repaint();
            }
        }

        #[cfg(target_arch = "wasm32")]
        {
            let io_clone = self.clone();
            wasm_bindgen_futures::spawn_local(async move {
                if let Some(handle) = rfd::AsyncFileDialog::new()
                    .set_file_name("palette.hex")
                    .save_file()
                    .await
                {
                    match handle.write(hex_text.as_bytes()).await {
                        Ok(()) => io_clone.push_event(IoEvent::PaletteSaved),
                        Err(e) => io_clone.push_event(IoEvent::Error(e.to_string())),
                    }
                    ctx.request_repaint();
                }
            });
        }
    }

    pub fn trigger_export_palette_gpl_dialog(&self, name: &str, colors: &[[u8; 4]], ctx: egui::Context) {
        use crate::model::palette::format_palette_gpl;
        let gpl_text = format_palette_gpl(name, colors);

        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(path) = rfd::FileDialog::new()
                .set_file_name(format!("{}.gpl", name))
                .add_filter("GIMP Palette (.gpl)", &["gpl"])
                .save_file()
            {
                match std::fs::write(path, gpl_text) {
                    Ok(()) => self.push_event(IoEvent::PaletteSaved),
                    Err(e) => self.push_event(IoEvent::Error(e.to_string())),
                }
                ctx.request_repaint();
            }
        }

        #[cfg(target_arch = "wasm32")]
        {
            let io_clone = self.clone();
            let default_filename = format!("{}.gpl", name);
            wasm_bindgen_futures::spawn_local(async move {
                if let Some(handle) = rfd::AsyncFileDialog::new()
                    .set_file_name(&default_filename)
                    .save_file()
                    .await
                {
                    match handle.write(gpl_text.as_bytes()).await {
                        Ok(()) => io_clone.push_event(IoEvent::PaletteSaved),
                        Err(e) => io_clone.push_event(IoEvent::Error(e.to_string())),
                    }
                    ctx.request_repaint();
                }
            });
        }
    }

    pub fn trigger_export_palette_act_dialog(&self, name: &str, colors: &[[u8; 4]], ctx: egui::Context) {
        use crate::model::palette::format_palette_act;
        let act_bytes = format_palette_act(colors);

        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(path) = rfd::FileDialog::new()
                .set_file_name(format!("{}.act", name))
                .add_filter("Adobe Color Table (.act)", &["act"])
                .save_file()
            {
                match std::fs::write(path, &act_bytes) {
                    Ok(()) => self.push_event(IoEvent::PaletteSaved),
                    Err(e) => self.push_event(IoEvent::Error(e.to_string())),
                }
                ctx.request_repaint();
            }
        }

        #[cfg(target_arch = "wasm32")]
        {
            let io_clone = self.clone();
            let default_filename = format!("{}.act", name);
            wasm_bindgen_futures::spawn_local(async move {
                if let Some(handle) = rfd::AsyncFileDialog::new()
                    .set_file_name(&default_filename)
                    .save_file()
                    .await
                {
                    match handle.write(&act_bytes).await {
                        Ok(()) => io_clone.push_event(IoEvent::PaletteSaved),
                        Err(e) => io_clone.push_event(IoEvent::Error(e.to_string())),
                    }
                    ctx.request_repaint();
                }
            });
        }
    }

    pub fn trigger_export_sprite_sheet_json_dialog(&self, project: &Project, ctx: egui::Context) {
        use crate::io::export::encode_sprite_sheet_json;
        let image_filename = format!("{}.png", project.metadata.project_name);
        let json_text = encode_sprite_sheet_json(project, &image_filename);
        let default_name = format!("{}_spritesheet.json", project.metadata.project_name);

        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(path) = rfd::FileDialog::new()
                .set_file_name(&default_name)
                .add_filter("Sprite Sheet JSON (.json)", &["json"])
                .save_file()
            {
                match std::fs::write(path, json_text) {
                    Ok(()) => self.push_event(IoEvent::ExportedSpriteSheetJsonSaved),
                    Err(e) => self.push_event(IoEvent::Error(e.to_string())),
                }
                ctx.request_repaint();
            }
        }

        #[cfg(target_arch = "wasm32")]
        {
            let io_clone = self.clone();
            wasm_bindgen_futures::spawn_local(async move {
                if let Some(handle) = rfd::AsyncFileDialog::new()
                    .set_file_name(&default_name)
                    .save_file()
                    .await
                {
                    match handle.write(json_text.as_bytes()).await {
                        Ok(()) => io_clone.push_event(IoEvent::ExportedSpriteSheetJsonSaved),
                        Err(e) => io_clone.push_event(IoEvent::Error(e.to_string())),
                    }
                    ctx.request_repaint();
                }
            });
        }
    }

    pub fn trigger_export_aseprite_dialog(&self, project: &Project, ctx: egui::Context) {
        use crate::io::export::encode_aseprite_bytes;
        let ase_bytes = encode_aseprite_bytes(project);
        let default_name = format!("{}.aseprite", project.metadata.project_name);

        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(path) = rfd::FileDialog::new()
                .set_file_name(&default_name)
                .add_filter("Aseprite File (.aseprite, .ase)", &["aseprite", "ase"])
                .save_file()
            {
                match std::fs::write(path, ase_bytes) {
                    Ok(()) => self.push_event(IoEvent::ExportedAsepriteSaved),
                    Err(e) => self.push_event(IoEvent::Error(e.to_string())),
                }
                ctx.request_repaint();
            }
        }

        #[cfg(target_arch = "wasm32")]
        {
            let io_clone = self.clone();
            wasm_bindgen_futures::spawn_local(async move {
                if let Some(handle) = rfd::AsyncFileDialog::new()
                    .set_file_name(&default_name)
                    .save_file()
                    .await
                {
                    match handle.write(&ase_bytes).await {
                        Ok(()) => io_clone.push_event(IoEvent::ExportedAsepriteSaved),
                        Err(e) => io_clone.push_event(IoEvent::Error(e.to_string())),
                    }
                    ctx.request_repaint();
                }
            });
        }
    }

    pub fn trigger_export_godot_tres_dialog(&self, project: &Project, ctx: egui::Context) {
        use crate::io::export::encode_godot_sprite_frames_tres;
        let default_name = format!("{}.tres", project.metadata.project_name);
        let composited = project.composited_atlas_rgba();
        let png_res = Self::encode_png_bytes(&composited);

        #[cfg(not(target_arch = "wasm32"))]
        {
            let png_bytes = match png_res {
                Ok(b) => b,
                Err(e) => {
                    self.push_event(IoEvent::Error(e));
                    ctx.request_repaint();
                    return;
                }
            };
            if let Some(path) = rfd::FileDialog::new()
                .set_file_name(&default_name)
                .add_filter("Godot SpriteFrames (.tres)", &["tres"])
                .save_file()
            {
                let stem = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or(&project.metadata.project_name);
                let tex_res = format!("res://{stem}.png");
                let tres_text = encode_godot_sprite_frames_tres(project, &tex_res);
                match std::fs::write(&path, tres_text) {
                    Ok(()) => {
                        let png_path = path.with_extension("png");
                        if let Err(e) = std::fs::write(png_path, png_bytes) {
                            self.push_event(IoEvent::Error(e.to_string()));
                            ctx.request_repaint();
                            return;
                        }
                        self.push_event(IoEvent::ExportedGodotTresSaved);
                    }
                    Err(e) => self.push_event(IoEvent::Error(e.to_string())),
                }
                ctx.request_repaint();
            }
        }

        #[cfg(target_arch = "wasm32")]
        {
            let png_name = format!("{}.png", project.metadata.project_name);
            let default_tex = format!("res://{png_name}");
            let tres_text = encode_godot_sprite_frames_tres(project, &default_tex);
            let io_clone = self.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let png_bytes = match png_res {
                    Ok(b) => b,
                    Err(e) => {
                        io_clone.push_event(IoEvent::Error(e));
                        ctx.request_repaint();
                        return;
                    }
                };
                if let Some(handle) = rfd::AsyncFileDialog::new()
                    .set_file_name(&default_name)
                    .save_file()
                    .await
                {
                    if let Err(e) = handle.write(tres_text.as_bytes()).await {
                        io_clone.push_event(IoEvent::Error(e.to_string()));
                        ctx.request_repaint();
                        return;
                    }
                    if let Some(png_handle) = rfd::AsyncFileDialog::new()
                        .set_file_name(&png_name)
                        .save_file()
                        .await
                    {
                        match png_handle.write(&png_bytes).await {
                            Ok(()) => io_clone.push_event(IoEvent::ExportedGodotTresSaved),
                            Err(e) => io_clone.push_event(IoEvent::Error(e.to_string())),
                        }
                    } else {
                        io_clone.push_event(IoEvent::SaveCancelled);
                    }
                    ctx.request_repaint();
                }
            });
        }
    }

    pub fn trigger_export_packed_atlas_dialog(
        &self,
        default_name: &str,
        png_bytes: Vec<u8>,
        json_text: String,
        ctx: egui::Context,
    ) {
        let file_name = format!("{}_packed.png", default_name);
        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(path) = rfd::FileDialog::new()
                .set_file_name(&file_name)
                .add_filter("PNG Image (.png)", &["png"])
                .save_file()
            {
                let mut final_json = json_text;
                if let Some(actual_png_name) = path.file_name().and_then(|s| s.to_str()) {
                    if let Ok(mut val) = serde_json::from_str::<serde_json::Value>(&final_json) {
                        if let Some(meta_obj) = val.get_mut("meta").and_then(|m| m.as_object_mut()) {
                            meta_obj.insert(
                                "image".to_string(),
                                serde_json::Value::String(actual_png_name.to_string()),
                            );
                            if let Ok(updated) = serde_json::to_string_pretty(&val) {
                                final_json = updated;
                            }
                        }
                    }
                }
                match std::fs::write(&path, png_bytes) {
                    Ok(()) => {
                        let json_path = path.with_extension("json");
                        match std::fs::write(json_path, final_json) {
                            Ok(()) => self.push_event(IoEvent::ExportedPngSaved),
                            Err(e) => self.push_event(IoEvent::Error(e.to_string())),
                        }
                    }
                    Err(e) => self.push_event(IoEvent::Error(e.to_string())),
                }
                ctx.request_repaint();
            }
        }

        #[cfg(target_arch = "wasm32")]
        {
            let json_file_name = format!("{}_packed.json", default_name);
            let io_clone = self.clone();
            wasm_bindgen_futures::spawn_local(async move {
                if let Some(handle) = rfd::AsyncFileDialog::new()
                    .set_file_name(&file_name)
                    .save_file()
                    .await
                {
                    if let Err(e) = handle.write(&png_bytes).await {
                        io_clone.push_event(IoEvent::Error(e.to_string()));
                        ctx.request_repaint();
                        return;
                    }
                    if let Some(json_handle) = rfd::AsyncFileDialog::new()
                        .set_file_name(&json_file_name)
                        .save_file()
                        .await
                    {
                        match json_handle.write(json_text.as_bytes()).await {
                            Ok(()) => io_clone.push_event(IoEvent::ExportedPngSaved),
                            Err(e) => io_clone.push_event(IoEvent::Error(e.to_string())),
                        }
                    } else {
                        io_clone.push_event(IoEvent::SaveCancelled);
                    }
                    ctx.request_repaint();
                }
            });
        }
    }

    fn save_bytes_dialog(
        &self,
        bytes: Vec<u8>,
        default_name: String,
        filter_name: &str,
        exts: &[&str],
        event: IoEvent,
        ctx: egui::Context,
    ) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(path) = rfd::FileDialog::new()
                .set_file_name(&default_name)
                .add_filter(filter_name, exts)
                .save_file()
            {
                match std::fs::write(path, bytes) {
                    Ok(()) => self.push_event(event),
                    Err(e) => self.push_event(IoEvent::Error(e.to_string())),
                }
                ctx.request_repaint();
            }
        }

        #[cfg(target_arch = "wasm32")]
        {
            let _ = (filter_name, exts);
            let io_clone = self.clone();
            wasm_bindgen_futures::spawn_local(async move {
                if let Some(handle) = rfd::AsyncFileDialog::new()
                    .set_file_name(&default_name)
                    .save_file()
                    .await
                {
                    match handle.write(&bytes).await {
                        Ok(()) => io_clone.push_event(event),
                        Err(e) => io_clone.push_event(IoEvent::Error(e.to_string())),
                    }
                    ctx.request_repaint();
                }
            });
        }
    }

    pub fn trigger_export_apng_dialog(&self, project: &Project, scale: u32, ctx: egui::Context) {
        let total = project.metadata.frame_count.max(1) as usize;
        match crate::io::export::encode_apng_bytes(project, scale, 0, total - 1) {
            Ok(bytes) => {
                let name = format!("{}.apng.png", project.metadata.project_name);
                self.save_bytes_dialog(
                    bytes,
                    name,
                    "Animated PNG (.png, .apng)",
                    &["png", "apng"],
                    IoEvent::ExportedPngSaved,
                    ctx,
                );
            }
            Err(e) => self.push_event(IoEvent::Error(e)),
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn trigger_export_webm_dialog(
        &self,
        project: &Project,
        scale: u32,
        start_frame: usize,
        end_frame: usize,
        bg_rgb: [u8; 3],
        quality: crate::io::webm::WebmQuality,
        loops: u32,
        ctx: egui::Context,
    ) {
        match crate::io::webm::encode_webm_bytes(
            project,
            scale,
            start_frame,
            end_frame,
            bg_rgb,
            quality,
            loops,
        ) {
            Ok(bytes) => {
                let name = format!("{}.webm", project.metadata.project_name);
                self.save_bytes_dialog(
                    bytes,
                    name,
                    "WebM Video (.webm)",
                    &["webm"],
                    IoEvent::ExportedPngSaved,
                    ctx,
                );
            }
            Err(e) => self.push_event(IoEvent::Error(e)),
        }
    }

    pub fn trigger_export_ico_dialog(
        &self,
        project: &Project,
        is_cursor: bool,
        ctx: egui::Context,
    ) {
        let total_frames = project.metadata.frame_count.max(1) as usize;
        let frame_idx = project.active_frame.min(total_frames - 1);
        let (ox, oy) = project.metadata.frame_origin(frame_idx);
        let fw = project.metadata.frame_width.max(1);
        let fh = project.metadata.frame_height.max(1);
        let composited = project.composited_atlas_rgba();
        let active_img = if ox + fw <= composited.width() && oy + fh <= composited.height() {
            image::imageops::crop_imm(&composited, ox, oy, fw, fh).to_image()
        } else {
            image::RgbaImage::new(fw, fh)
        };
        let hx = project.metadata.pivot.origin_x.clamp(0, u16::MAX as i32) as u16;
        let hy = project.metadata.pivot.origin_y.clamp(0, u16::MAX as i32) as u16;
        match crate::io::export::encode_ico_or_cur_bytes(&active_img, is_cursor, hx, hy) {
            Ok(bytes) => {
                let (ext, filter_name) = if is_cursor {
                    ("cur", "Windows Cursor (.cur)")
                } else {
                    ("ico", "Windows Icon (.ico)")
                };
                let name = format!("{}.{ext}", project.metadata.project_name);
                self.save_bytes_dialog(
                    bytes,
                    name,
                    filter_name,
                    &[ext],
                    IoEvent::ExportedPngSaved,
                    ctx,
                );
            }
            Err(e) => self.push_event(IoEvent::Error(e)),
        }
    }

    pub fn trigger_export_png_zip_dialog(&self, project: &Project, scale: u32, ctx: egui::Context) {
        match crate::io::export::encode_png_sequence_zip_bytes(project, scale) {
            Ok(bytes) => {
                let name = format!("{}_frames.zip", project.metadata.project_name);
                self.save_bytes_dialog(
                    bytes,
                    name,
                    "ZIP Archive (.zip)",
                    &["zip"],
                    IoEvent::FrameSequenceExported,
                    ctx,
                );
            }
            Err(e) => self.push_event(IoEvent::Error(e)),
        }
    }

    pub fn trigger_batch_export_zip_dialog(
        &self,
        project: &Project,
        config: &crate::io::export::BatchExportConfig,
        nine_slice: Option<(u32, u32, u32, u32)>,
        ctx: egui::Context,
    ) {
        match crate::io::export::encode_batch_export_zip_bytes(project, config, nine_slice) {
            Ok(bytes) => {
                let name = format!("{}_batch.zip", project.metadata.project_name);
                self.save_bytes_dialog(
                    bytes,
                    name,
                    "ZIP Archive (.zip)",
                    &["zip"],
                    IoEvent::FrameSequenceExported,
                    ctx,
                );
            }
            Err(e) => self.push_event(IoEvent::Error(e)),
        }
    }

    pub fn trigger_save_exported_png(
        &self,
        default_name: &str,
        png_bytes: Vec<u8>,
        ctx: egui::Context,
    ) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(path) = rfd::FileDialog::new()
                .set_file_name(default_name)
                .add_filter("PNG Image", &["png"])
                .save_file()
            {
                match std::fs::write(path, png_bytes) {
                    Ok(()) => self.push_event(IoEvent::ExportedPngSaved),
                    Err(e) => self.push_event(IoEvent::Error(e.to_string())),
                }
                ctx.request_repaint();
            }
        }

        #[cfg(target_arch = "wasm32")]
        {
            let io_clone = self.clone();
            let file_name = default_name.to_string();
            wasm_bindgen_futures::spawn_local(async move {
                if let Some(handle) = rfd::AsyncFileDialog::new()
                    .set_file_name(&file_name)
                    .save_file()
                    .await
                {
                    match handle.write(&png_bytes).await {
                        Ok(()) => io_clone.push_event(IoEvent::ExportedPngSaved),
                        Err(e) => io_clone.push_event(IoEvent::Error(e.to_string())),
                    }
                    ctx.request_repaint();
                }
            });
        }
    }

    pub fn trigger_save_exported_gif(
        &self,
        default_name: &str,
        gif_bytes: Vec<u8>,
        ctx: egui::Context,
    ) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(path) = rfd::FileDialog::new()
                .set_file_name(default_name)
                .add_filter("Animated GIF", &["gif"])
                .save_file()
            {
                match std::fs::write(path, gif_bytes) {
                    Ok(()) => self.push_event(IoEvent::ExportedGifSaved),
                    Err(e) => self.push_event(IoEvent::Error(e.to_string())),
                }
                ctx.request_repaint();
            }
        }

        #[cfg(target_arch = "wasm32")]
        {
            let io_clone = self.clone();
            let file_name = default_name.to_string();
            wasm_bindgen_futures::spawn_local(async move {
                if let Some(handle) = rfd::AsyncFileDialog::new()
                    .set_file_name(&file_name)
                    .save_file()
                    .await
                {
                    match handle.write(&gif_bytes).await {
                        Ok(()) => io_clone.push_event(IoEvent::ExportedGifSaved),
                        Err(e) => io_clone.push_event(IoEvent::Error(e.to_string())),
                    }
                    ctx.request_repaint();
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_companion_paths() {
        let p = Path::new("characters/knight.png");
        let j = IoManager::companion_json_path(p);
        assert_eq!(j, PathBuf::from("characters/knight.onianvil.json"));

        let p2 = IoManager::companion_png_path(&j);
        assert_eq!(p2, PathBuf::from("characters/knight.png"));
    }

    #[test]
    fn test_png_and_metadata_roundtrip() {
        let meta = ProjectMetadata::new_config("hero".to_string(), 16, 16, 4, 2, Some(16));
        let proj = Project::new(meta.clone());
        let png_bytes = IoManager::encode_png_bytes(&proj.atlas_rgba).expect("encode png");
        let json_bytes = serde_json::to_vec_pretty(&proj.metadata).expect("encode json");

        let loaded = IoManager::build_project_from_bytes(&png_bytes, Some(&json_bytes), None)
            .expect("load project from bytes");

        assert_eq!(loaded.metadata, meta);
        assert_eq!(loaded.atlas_rgba.dimensions(), (32, 32));
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn test_atomic_save_to_native_path() {
        let temp_dir = std::env::temp_dir().join(format!(
            "onianvil_test_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&temp_dir).unwrap();
        let png_path = temp_dir.join("test_save.png");
        let meta = ProjectMetadata::new_config("hero".to_string(), 16, 16, 2, 2, Some(16));
        let proj = Project::new(meta);
        let res = IoManager::save_to_native_path(&proj, &png_path);
        assert!(res.is_ok());
        assert!(png_path.exists());
        assert!(IoManager::companion_json_path(&png_path).exists());
        let mut edited = proj;
        edited.atlas_rgba.put_pixel(0, 0, image::Rgba([12, 34, 56, 255]));
        edited.sync_active_layer();
        assert!(IoManager::save_to_native_path(&edited, &png_path).is_ok());
        let loaded = IoManager::load_from_native_path(&png_path).expect("reload overwritten project");
        assert_eq!(loaded.atlas_rgba.get_pixel(0, 0).0, [12, 34, 56, 255]);
        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_corrupted_companion_json_returns_error() {
        let meta = ProjectMetadata::new_config("hero".to_string(), 16, 16, 1, 1, None);
        let proj = Project::new(meta);
        let png_bytes = IoManager::encode_png_bytes(&proj.atlas_rgba).expect("encode png");
        let broken_json = b"{\"project_name\": \"broken\", non_json_token";

        let res = IoManager::build_project_from_bytes(&png_bytes, Some(broken_json), None);
        assert!(res.is_err(), "Corrupted JSON must return Err instead of silently replacing with default config");
    }

    #[test]
    fn test_corrupted_layer_base64_returns_error() {
        let mut meta = ProjectMetadata::new_config("multi".to_string(), 16, 16, 1, 1, None);
        meta.layers.push(crate::model::frame::LayerMeta {
            name: "Layer 2".to_string(),
            visible: true,
            opacity: 1.0,
            locked: false,
            layer_rgba: None,
            embedded_base64: Some("not_valid_base64_!@#$%^&*()".to_string()),
            ..Default::default()
        });
        let proj = Project::new(meta.clone());
        let png_bytes = IoManager::encode_png_bytes(&proj.atlas_rgba).expect("encode png");
        let json_bytes = serde_json::to_vec(&meta).expect("encode json");

        let res = IoManager::build_project_from_bytes(&png_bytes, Some(&json_bytes), None);
        assert!(res.is_err(), "Corrupted layer base64 must return Err instead of silently duplicating composite");
    }

    #[test]
    fn test_project_name_from_path() {
        assert_eq!(IoManager::project_name_from_path(Path::new("hero.png")), "hero");
        assert_eq!(IoManager::project_name_from_path(Path::new("hero.onianvil.json")), "hero");
        assert_eq!(IoManager::project_name_from_path(Path::new("/some/dir/wizard_v2.png")), "wizard_v2");
        assert_eq!(IoManager::project_name_from_path(Path::new("")), "sprite");
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn test_save_to_native_path_updates_project_name() {
        let temp_dir = std::env::temp_dir().join(format!(
            "onianvil_rename_test_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&temp_dir).unwrap();
        let png_path = temp_dir.join("saved_character.png");

        // Initial project has name "sprite"
        let meta = ProjectMetadata::new_config("sprite".to_string(), 16, 16, 1, 1, None);
        let proj = Project::new(meta);

        // Save under "saved_character.png"
        let res = IoManager::save_to_native_path(&proj, &png_path);
        assert!(res.is_ok());

        // Verify that the companion json has "project_name": "saved_character"
        let json_path = IoManager::companion_json_path(&png_path);
        let json_content = std::fs::read_to_string(&json_path).expect("read companion json");
        let parsed_meta: ProjectMetadata = serde_json::from_str(&json_content).expect("parse json");
        assert_eq!(parsed_meta.project_name, "saved_character");

        // Loading from disk must also yield "saved_character"
        let loaded = IoManager::load_from_native_path(&png_path).expect("load project");
        assert_eq!(loaded.metadata.project_name, "saved_character");

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_build_project_from_bytes_rejects_oversized_metadata_and_clamps_holds() {
        let meta_base = ProjectMetadata::new_config("val".to_string(), 8, 8, 1, 1, None);
        let proj = Project::new(meta_base);
        let png_bytes = IoManager::encode_png_bytes(&proj.atlas_rgba).expect("encode png");

        // 1. Oversized atlas (> 8192) must be rejected
        let oversized = serde_json::json!({
            "format_version": "1.0",
            "project_name": "huge",
            "frame_width": 2048,
            "frame_height": 2048,
            "frame_count": 25,
            "columns": 5,
            "rows": 5,
            "fps": 12
        })
        .to_string();
        assert!(IoManager::build_project_from_bytes(&png_bytes, Some(oversized.as_bytes()), None).is_err());

        // 2. Undersized rows and extreme hold_multiplier are sanitized safely
        let fixable = serde_json::json!({
            "format_version": "1.0",
            "project_name": "fix",
            "frame_width": 8,
            "frame_height": 8,
            "frame_count": 3,
            "columns": 2,
            "rows": 1,
            "fps": 0,
            "frames": [{"hold_multiplier": 5_000_000, "action_points": [], "is_generated": false}]
        })
        .to_string();
        let matching_png = IoManager::encode_png_bytes(&image::RgbaImage::new(16, 16)).expect("encode matching atlas");
        let loaded = IoManager::build_project_from_bytes(&matching_png, Some(fixable.as_bytes()), None)
            .expect("fixable metadata should load");
        assert_eq!(loaded.metadata.rows, 2);
        assert_eq!(loaded.metadata.frames.len(), 3);
        assert_eq!(loaded.metadata.frames[0].hold_multiplier, 1000);
        assert_eq!(loaded.metadata.fps, 1);
    }

    #[test]
    fn test_build_project_rejects_png_metadata_atlas_mismatch() {
        let meta = ProjectMetadata::new_config("mismatch".to_string(), 8, 8, 1, 1, None);
        let png_bytes = IoManager::encode_png_bytes(&image::RgbaImage::new(9, 8)).expect("encode png");
        let json_bytes = serde_json::to_vec(&meta).expect("encode metadata");
        assert!(IoManager::build_project_from_bytes(&png_bytes, Some(&json_bytes), None).is_err());
    }

    #[test]
    fn test_single_layer_hidden_and_partial_opacity_roundtrip_preserves_raw_pixels() {
        let save_and_reload = |proj: &Project| -> Project {
            let composited = proj.composited_atlas_rgba();
            let png_bytes = IoManager::encode_png_bytes(&composited).expect("encode composited");
            let mut meta = proj.metadata.clone();
            IoManager::populate_embedded_media(&mut meta, proj).expect("embed media");
            let json_bytes = serde_json::to_vec(&meta).expect("serialize metadata");
            IoManager::build_project_from_bytes(&png_bytes, Some(&json_bytes), None)
                .expect("reload project")
        };

        // Case A: hidden single layer must not lose raw pixel data
        let meta_hidden = ProjectMetadata::new_config("hidden".to_string(), 4, 4, 1, 1, None);
        let mut proj_hidden = Project::new(meta_hidden);
        proj_hidden.atlas_rgba.put_pixel(1, 2, image::Rgba([200, 120, 40, 255]));
        proj_hidden.sync_active_layer();
        proj_hidden.metadata.layers[0].visible = false;
        let reloaded_hidden = save_and_reload(&proj_hidden);
        assert!(!reloaded_hidden.metadata.layers[0].visible);
        assert_eq!(reloaded_hidden.atlas_rgba.get_pixel(1, 2).0, [200, 120, 40, 255]);

        // Case B: single layer with partial opacity & cel opacity must not double-apply opacity
        let meta_op = ProjectMetadata::new_config("op".to_string(), 4, 4, 2, 2, None);
        let mut proj_op = Project::new(meta_op);
        proj_op.atlas_rgba.put_pixel(0, 0, image::Rgba([100, 180, 220, 255]));
        proj_op.sync_active_layer();
        proj_op.metadata.layers[0].opacity = 0.5;
        proj_op.metadata.layers[0].set_cel_opacity(0, 0.4);
        let reloaded_op = save_and_reload(&proj_op);
        assert_eq!(reloaded_op.atlas_rgba.get_pixel(0, 0).0, [100, 180, 220, 255]);
        assert!((reloaded_op.metadata.layers[0].opacity - 0.5).abs() < 1e-4);
        assert!((reloaded_op.metadata.layers[0].cel_opacity(0) - 0.4).abs() < 1e-4);
    }
}
