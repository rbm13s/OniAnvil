use crate::io::storage::IoManager;
use crate::model::project::Project;
use base64::Engine as _;

pub const AUTOSAVE_INTERVAL_SEC: f32 = 45.0;

#[cfg(not(target_arch = "wasm32"))]
static AUTOSAVE_GENERATION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
#[cfg(not(target_arch = "wasm32"))]
static AUTOSAVE_CLEAR_GEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
#[cfg(not(target_arch = "wasm32"))]
static AUTOSAVE_IO_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[cfg(target_arch = "wasm32")]
const WEB_KEY_PNG_B64: &str = "onianvil_autosave_png_b64";
#[cfg(target_arch = "wasm32")]
const WEB_KEY_JSON: &str = "onianvil_autosave_json";

pub struct AutosaveService {
    elapsed_sec: f32,
    pub recovery_candidate: Option<Project>,
}

impl Default for AutosaveService {
    fn default() -> Self {
        Self {
            elapsed_sec: 0.0,
            recovery_candidate: None,
        }
    }
}

impl AutosaveService {
    pub fn new(storage: Option<&(dyn eframe::Storage + '_)>) -> Self {
        let candidate = Self::load_recovery(storage);
        Self {
            elapsed_sec: 0.0,
            recovery_candidate: candidate,
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn native_recovery_paths() -> Option<(std::path::PathBuf, std::path::PathBuf)> {
        let proj_dirs = directories::ProjectDirs::from("", "", "OniAnvil")?;
        let dir = proj_dirs.data_local_dir();
        let _ = std::fs::create_dir_all(dir);
        Some((
            dir.join("autosave_recovery.png"),
            dir.join("autosave_recovery.onianvil.json"),
        ))
    }

    fn project_has_any_pixels(project: &Project) -> bool {
        if project
            .atlas_rgba
            .as_raw()
            .as_chunks::<4>()
            .0
            .iter()
            .any(|p| p[3] > 0)
        {
            return true;
        }
        project.metadata.layers.iter().any(|layer| {
            layer
                .layer_rgba
                .as_ref()
                .is_some_and(|img| img.as_raw().as_chunks::<4>().0.iter().any(|p| p[3] > 0))
        })
    }

    pub fn load_recovery(storage: Option<&(dyn eframe::Storage + '_)>) -> Option<Project> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = storage;
            let (png_path, json_path) = Self::native_recovery_paths()?;
            if !png_path.exists() || !json_path.exists() {
                return None;
            }
            let png_bytes = std::fs::read(&png_path).ok()?;
            let json_bytes = std::fs::read(&json_path).ok()?;
            let proj =
                IoManager::build_project_from_bytes(&png_bytes, Some(&json_bytes), None).ok()?;
            if Self::project_has_any_pixels(&proj) {
                return Some(proj);
            }
            None
        }

        #[cfg(target_arch = "wasm32")]
        {
            let store = storage?;
            let b64 = store.get_string(WEB_KEY_PNG_B64)?;
            let json_str = store.get_string(WEB_KEY_JSON)?;
            let png_bytes = base64::engine::general_purpose::STANDARD
                .decode(b64.trim())
                .ok()?;
            let proj = IoManager::build_project_from_bytes(
                &png_bytes,
                Some(json_str.as_bytes()),
                None,
            )
            .ok()?;
            if Self::project_has_any_pixels(&proj) {
                return Some(proj);
            }
            None
        }
    }

    fn embed_layer_pngs(
        meta: &mut crate::model::metadata::ProjectMetadata,
        active_atlas: &image::RgbaImage,
    ) {
        if IoManager::metadata_needs_raw_layer_embed(meta) {
            let active_idx = meta
                .active_layer
                .min(meta.layers.len().saturating_sub(1));
            for (idx, layer) in meta.layers.iter_mut().enumerate() {
                if layer.is_group {
                    layer.embedded_base64 = None;
                    continue;
                }
                let src_opt = if idx == active_idx {
                    Some(active_atlas)
                } else {
                    layer.layer_rgba.as_ref()
                };
                if let Some(img) = src_opt {
                    if let Ok(l_png) = IoManager::encode_png_bytes(img) {
                        layer.embedded_base64 =
                            Some(base64::engine::general_purpose::STANDARD.encode(l_png));
                    }
                }
            }
        } else {
            for layer in &mut meta.layers {
                layer.embedded_base64 = None;
            }
        }
    }

    pub fn save_recovery_snapshot(
        project: &Project,
        storage: Option<&mut (dyn eframe::Storage + '_)>,
    ) -> bool {
        // Skip snapshot if project is already saved to disk and has no unsaved modifications
        if !project.has_unsaved_changes && project.file_path.is_some() {
            return false;
        }

        // Fast chunk-based alpha check across all layers without per-pixel point allocations
        if !Self::project_has_any_pixels(project) {
            return false;
        }

        let active_idx = project
            .metadata
            .active_layer
            .min(project.metadata.layers.len().saturating_sub(1));
        let mut meta_copy = crate::model::metadata::ProjectMetadata {
            format_version: project.metadata.format_version.clone(),
            project_name: project.metadata.project_name.clone(),
            frame_width: project.metadata.frame_width,
            frame_height: project.metadata.frame_height,
            columns: project.metadata.columns,
            rows: project.metadata.rows,
            frame_count: project.metadata.frame_count,
            target_color_limit: project.metadata.target_color_limit,
            fps: project.metadata.fps,
            frames: project.metadata.frames.clone(),
            layers: project
                .metadata
                .layers
                .iter()
                .enumerate()
                .map(|(idx, l)| crate::model::frame::LayerMeta {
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
                    layer_rgba: if idx == active_idx || l.is_group {
                        None
                    } else {
                        l.layer_rgba.clone()
                    },
                })
                .collect(),
            active_layer: project.metadata.active_layer,
            tags: project.metadata.tags.clone(),
            palette: project.metadata.palette.clone(),
            pivot: project.metadata.pivot.clone(),
            sketch: project.metadata.sketch.clone(),
            onion_skin: project.metadata.onion_skin.clone(),
        };

        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = storage;
            let active_atlas = project.atlas_rgba.clone();
            let generation =
                AUTOSAVE_GENERATION.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
            let clear_gen = AUTOSAVE_CLEAR_GEN.load(std::sync::atomic::Ordering::SeqCst);
            if let Some((png_path, json_path)) = Self::native_recovery_paths() {
                let _ = std::thread::Builder::new()
                    .name("onianvil_autosave".into())
                    .spawn(move || {
                        use std::sync::atomic::Ordering;
                        if AUTOSAVE_GENERATION.load(Ordering::SeqCst) != generation
                            || AUTOSAVE_CLEAR_GEN.load(Ordering::SeqCst) != clear_gen
                        {
                            return;
                        }
                        let composited = Project::composite_from_parts(&meta_copy, &active_atlas);
                        Self::embed_layer_pngs(&mut meta_copy, &active_atlas);
                        let tmp_png = png_path.with_file_name(format!(
                            "autosave_recovery.{generation}.png.tmp"
                        ));
                        let tmp_json = json_path.with_file_name(format!(
                            "autosave_recovery.{generation}.json.tmp"
                        ));
                        let wrote_png = IoManager::encode_png_bytes(&composited)
                            .is_ok_and(|bytes| std::fs::write(&tmp_png, bytes).is_ok());
                        let wrote_json = serde_json::to_string(&meta_copy)
                            .is_ok_and(|s| std::fs::write(&tmp_json, s).is_ok());

                        let _io_guard = AUTOSAVE_IO_LOCK.lock().unwrap_or_else(|e| e.into_inner());
                        if AUTOSAVE_GENERATION.load(Ordering::SeqCst) != generation
                            || AUTOSAVE_CLEAR_GEN.load(Ordering::SeqCst) != clear_gen
                            || !wrote_png
                            || !wrote_json
                        {
                            let _ = std::fs::remove_file(&tmp_png);
                            let _ = std::fs::remove_file(&tmp_json);
                            return;
                        }

                        let _ = Self::commit_recovery_pair(&tmp_png, &png_path, &tmp_json, &json_path);
                    });
                return true;
            }
            false
        }

        #[cfg(target_arch = "wasm32")]
        {
            let composited = Project::composite_from_parts(&meta_copy, &project.atlas_rgba);
            Self::embed_layer_pngs(&mut meta_copy, &project.atlas_rgba);
            if let Some(store) = storage {
                if let (Ok(png_bytes), Ok(json_str)) = (
                    IoManager::encode_png_bytes(&composited),
                    serde_json::to_string(&meta_copy),
                ) {
                    // Guard against localStorage quota overflow (Base64 expands PNG by ~4/3; keep total <= 3.5 MB)
                    let b64_len = png_bytes.len().div_ceil(3) * 4;
                    if b64_len + json_str.len() < 3_500_000 {
                        let b64 = base64::engine::general_purpose::STANDARD.encode(png_bytes);
                        store.set_string(WEB_KEY_PNG_B64, b64);
                        store.set_string(WEB_KEY_JSON, json_str);
                        return true;
                    } else {
                        // Clear stale smaller recovery snapshot so recovery does not resurrect outdated edits.
                        Self::clear_recovery(Some(store));
                    }
                }
            }
            false
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn commit_recovery_pair(
        tmp_png: &std::path::Path,
        png_path: &std::path::Path,
        tmp_json: &std::path::Path,
        json_path: &std::path::Path,
    ) -> bool {
        let bak_png = png_path.with_extension("png.bak");
        let bak_json = json_path.with_extension("json.bak");
        let png_existed = png_path.exists();
        let json_existed = json_path.exists();

        if png_existed {
            let _ = std::fs::remove_file(&bak_png);
            if std::fs::rename(png_path, &bak_png).is_err() {
                let _ = std::fs::remove_file(tmp_png);
                let _ = std::fs::remove_file(tmp_json);
                return false;
            }
        }
        if json_existed {
            let _ = std::fs::remove_file(&bak_json);
            if std::fs::rename(json_path, &bak_json).is_err() {
                if png_existed {
                    let _ = std::fs::rename(&bak_png, png_path);
                }
                let _ = std::fs::remove_file(tmp_png);
                let _ = std::fs::remove_file(tmp_json);
                return false;
            }
        }

        if std::fs::rename(tmp_png, png_path).is_err() {
            if png_existed {
                let _ = std::fs::rename(&bak_png, png_path);
            }
            if json_existed {
                let _ = std::fs::rename(&bak_json, json_path);
            }
            let _ = std::fs::remove_file(tmp_json);
            return false;
        }
        if std::fs::rename(tmp_json, json_path).is_err() {
            // Roll back first rename so the recovery pair cannot become mismatched.
            let _ = std::fs::remove_file(png_path);
            if png_existed {
                let _ = std::fs::rename(&bak_png, png_path);
            }
            if json_existed {
                let _ = std::fs::rename(&bak_json, json_path);
            }
            let _ = std::fs::remove_file(tmp_json);
            return false;
        }
        let _ = std::fs::remove_file(bak_png);
        let _ = std::fs::remove_file(bak_json);
        true
    }

    pub fn clear_recovery(storage: Option<&mut (dyn eframe::Storage + '_)>) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = storage;
            let _io_guard = AUTOSAVE_IO_LOCK.lock().unwrap_or_else(|e| e.into_inner());
            AUTOSAVE_GENERATION.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            AUTOSAVE_CLEAR_GEN.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            if let Some((png_path, json_path)) = Self::native_recovery_paths() {
                if let Some(dir) = png_path.parent() {
                    if let Ok(entries) = std::fs::read_dir(dir) {
                        for entry in entries.flatten() {
                            let name = entry.file_name();
                            let s = name.to_string_lossy();
                            if s.starts_with("autosave_recovery") && s.ends_with(".tmp") {
                                let _ = std::fs::remove_file(entry.path());
                            }
                        }
                    }
                }
                let _ = std::fs::remove_file(png_path);
                let _ = std::fs::remove_file(json_path);
            }
        }

        #[cfg(target_arch = "wasm32")]
        {
            if let Some(store) = storage {
                store.set_string(WEB_KEY_PNG_B64, String::new());
                store.set_string(WEB_KEY_JSON, String::new());
            }
        }
    }

    pub fn tick(
        &mut self,
        dt_sec: f32,
        project: &Project,
        storage: Option<&mut (dyn eframe::Storage + '_)>,
    ) -> bool {
        self.elapsed_sec += dt_sec.clamp(0.0, 0.5);
        if self.elapsed_sec >= AUTOSAVE_INTERVAL_SEC {
            self.elapsed_sec = 0.0;
            return Self::save_recovery_snapshot(project, storage);
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::metadata::ProjectMetadata;

    #[test]
    fn test_project_has_any_pixels_checks_inactive_layers() {
        let meta = ProjectMetadata::new_config("Multi".to_string(), 8, 8, 1, 1, None);
        let mut proj = Project::new(meta);
        proj.atlas_rgba.put_pixel(0, 0, image::Rgba([255, 0, 0, 255]));
        proj.sync_active_layer();
        // Adding a new blank layer makes the active layer empty while Layer 1 still has art
        proj.add_layer("Blank Top".to_string());
        assert!(!proj.atlas_rgba.as_raw().as_chunks::<4>().0.iter().any(|p| p[3] > 0));
        assert!(AutosaveService::project_has_any_pixels(&proj));
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn test_commit_recovery_pair_replaces_existing_files() {
        let dir = std::env::temp_dir().join(format!(
            "onianvil_recovery_pair_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let png = dir.join("recovery.png");
        let json = dir.join("recovery.json");

        for (png_data, json_data) in [(b"old png".as_slice(), b"old json".as_slice()), (b"new png".as_slice(), b"new json".as_slice())] {
            let tmp_png = dir.join("recovery.png.tmp");
            let tmp_json = dir.join("recovery.json.tmp");
            std::fs::write(&tmp_png, png_data).unwrap();
            std::fs::write(&tmp_json, json_data).unwrap();
            assert!(AutosaveService::commit_recovery_pair(&tmp_png, &png, &tmp_json, &json));
        }

        assert_eq!(std::fs::read(&png).unwrap(), b"new png");
        assert_eq!(std::fs::read(&json).unwrap(), b"new json");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
