use crate::model::project::Project;
use image::{Rgba, RgbaImage};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackerSettings {
    pub padding: u32,
    pub trim: bool,
    pub power_of_two: bool,
    pub scale: u32,
    #[serde(default)]
    pub deduplicate_frames: bool,
    #[serde(default)]
    pub skip_empty_frames: bool,
}

impl Default for PackerSettings {
    fn default() -> Self {
        Self {
            padding: 1,
            trim: true,
            power_of_two: true,
            scale: 1,
            deduplicate_frames: false,
            skip_empty_frames: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackedRect {
    pub frame_index: usize,
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    pub source_w: u32,
    pub source_h: u32,
    pub trim_offset_x: u32,
    pub trim_offset_y: u32,
}

#[derive(Debug, Clone)]
pub struct PackedAtlasResult {
    pub atlas_image: RgbaImage,
    pub width: u32,
    pub height: u32,
    pub rects: Vec<PackedRect>,
    pub efficiency: f32,
    pub scale: u32,
    #[allow(dead_code)]
    pub unique_packed_count: usize,
    pub skipped_empty_count: usize,
    pub deduplicated_count: usize,
}

struct ItemToPack {
    item_id: usize,
    frame_index: usize,
    image: RgbaImage,
    source_w: u32,
    source_h: u32,
    trim_x: u32,
    trim_y: u32,
    trimmed_w: u32,
    trimmed_h: u32,
    pack_w: u32,
    pack_h: u32,
}

struct DedupAlias {
    frame_index: usize,
    canonical_item_id: usize,
    source_w: u32,
    source_h: u32,
    trim_x: u32,
    trim_y: u32,
}

struct BinPlacement {
    sheet_w: u32,
    sheet_h: u32,
    positions: Vec<(u32, u32)>,
}

#[derive(Clone, Copy)]
struct Shelf {
    y: u32,
    height: u32,
    current_x: u32,
}

/// Packs all frames of `project` into a compact texture atlas using 2D shelf bin packing.
pub fn pack_project_atlas(
    project: &Project,
    settings: &PackerSettings,
) -> Result<PackedAtlasResult, String> {
    let frame_count = project.metadata.frame_count.max(1) as usize;
    let fw = project.metadata.frame_width.max(1);
    let fh = project.metadata.frame_height.max(1);
    let pad = settings.padding.min(64);

    // 1. Extract and optionally trim, skip empty, and deduplicate frames from composited atlas
    let composited = project.composited_atlas_rgba();
    let mut items: Vec<ItemToPack> = Vec::with_capacity(frame_count);
    let mut dedup_aliases: Vec<DedupAlias> = Vec::new();
    let mut seen_tiles: HashMap<u64, Vec<usize>> = HashMap::new();
    let mut skipped_empty_count = 0usize;
    let mut deduplicated_count = 0usize;

    for idx in 0..frame_count {
        let (ox, oy) = project.metadata.frame_origin(idx);
        let mut min_x = fw;
        let mut min_y = fh;
        let mut max_x = 0;
        let mut max_y = 0;
        let mut has_pixel = false;

        for y in 0..fh {
            for x in 0..fw {
                let ax = ox + x;
                let ay = oy + y;
                if ax < composited.width() && ay < composited.height() {
                    let p = composited.get_pixel(ax, ay);
                    if p[3] > 0 {
                        has_pixel = true;
                        min_x = min_x.min(x);
                        min_y = min_y.min(y);
                        max_x = max_x.max(x);
                        max_y = max_y.max(y);
                    }
                }
            }
        }

        if !has_pixel && settings.skip_empty_frames {
            skipped_empty_count += 1;
            continue;
        }

        let (trim_x, trim_y, trim_w, trim_h) = if settings.trim && has_pixel {
            let tw = max_x - min_x + 1;
            let th = max_y - min_y + 1;
            (min_x, min_y, tw, th)
        } else if !has_pixel && settings.trim {
            (0, 0, 1, 1)
        } else {
            (0, 0, fw, fh)
        };

        let mut sub_img = RgbaImage::from_pixel(trim_w, trim_h, Rgba([0, 0, 0, 0]));
        for y in 0..trim_h {
            for x in 0..trim_w {
                let ax = ox + trim_x + x;
                let ay = oy + trim_y + y;
                if ax < composited.width() && ay < composited.height() {
                    sub_img.put_pixel(x, y, *composited.get_pixel(ax, ay));
                }
            }
        }

        if settings.deduplicate_frames {
            use std::hash::{Hash as _, Hasher as _};
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            trim_w.hash(&mut hasher);
            trim_h.hash(&mut hasher);
            sub_img.as_raw().hash(&mut hasher);
            let hash = hasher.finish();
            let canonical_hit = seen_tiles.get(&hash).and_then(|bucket| {
                bucket.iter().copied().find(|&id| {
                    items[id].trimmed_w == trim_w
                        && items[id].trimmed_h == trim_h
                        && items[id].image.as_raw() == sub_img.as_raw()
                })
            });
            if let Some(canonical_id) = canonical_hit {
                dedup_aliases.push(DedupAlias {
                    frame_index: idx,
                    canonical_item_id: canonical_id,
                    source_w: fw,
                    source_h: fh,
                    trim_x,
                    trim_y,
                });
                deduplicated_count += 1;
                continue;
            }
            let item_id = items.len();
            seen_tiles.entry(hash).or_default().push(item_id);
            items.push(ItemToPack {
                item_id,
                frame_index: idx,
                image: sub_img,
                source_w: fw,
                source_h: fh,
                trim_x,
                trim_y,
                trimmed_w: trim_w,
                trimmed_h: trim_h,
                pack_w: trim_w.saturating_add(pad.saturating_mul(2)),
                pack_h: trim_h.saturating_add(pad.saturating_mul(2)),
            });
        } else {
            let item_id = items.len();
            items.push(ItemToPack {
                item_id,
                frame_index: idx,
                image: sub_img,
                source_w: fw,
                source_h: fh,
                trim_x,
                trim_y,
                trimmed_w: trim_w,
                trimmed_h: trim_h,
                pack_w: trim_w.saturating_add(pad.saturating_mul(2)),
                pack_h: trim_h.saturating_add(pad.saturating_mul(2)),
            });
        }
    }

    if items.is_empty() {
        items.push(ItemToPack {
            item_id: 0,
            frame_index: 0,
            image: RgbaImage::from_pixel(1, 1, Rgba([0, 0, 0, 0])),
            source_w: fw,
            source_h: fh,
            trim_x: 0,
            trim_y: 0,
            trimmed_w: 1,
            trimmed_h: 1,
            pack_w: 1u32.saturating_add(pad.saturating_mul(2)),
            pack_h: 1u32.saturating_add(pad.saturating_mul(2)),
        });
    }
    let unique_packed_count = items.len();

    // Sort items by packed height descending (shelf packing heuristic)
    items.sort_by(|a, b| b.pack_h.cmp(&a.pack_h).then_with(|| b.pack_w.cmp(&a.pack_w)));

    // 2. Candidate bin dimensions search
    let total_area: u64 = items
        .iter()
        .map(|i| (i.pack_w as u64).saturating_mul(i.pack_h as u64))
        .fold(0u64, u64::saturating_add);
    let min_dim = (total_area as f64).sqrt().ceil().min(8192.0) as u32;
    let max_item_w = items.iter().map(|i| i.pack_w).max().unwrap_or(1);
    let max_item_h = items.iter().map(|i| i.pack_h).max().unwrap_or(1);
    if max_item_w > 8192 || max_item_h > 8192 {
        return Err(format!(
            "Packed frame dimensions ({}x{}) exceed 8192x8192 limit",
            max_item_w, max_item_h
        ));
    }

    let candidate_sizes: Vec<(u32, u32)> = if settings.power_of_two {
        vec![
            (32, 32), (64, 64), (128, 64), (128, 128),
            (256, 128), (256, 256), (512, 256), (512, 512),
            (1024, 512), (1024, 1024), (2048, 1024), (2048, 2048),
            (4096, 2048), (4096, 4096), (8192, 4096), (8192, 8192),
        ]
    } else {
        let base = min_dim.max(max_item_w).max(max_item_h).clamp(32, 8192);
        let w_steps = [
            max_item_w.max(32),
            min_dim.max(max_item_w).max(32),
            base,
            base.saturating_mul(2).min(8192),
            base.saturating_mul(4).min(8192),
            4096,
            8192,
        ];
        let mut cands = Vec::new();
        for &cw in &w_steps {
            let cw = cw.clamp(max_item_w, 8192);
            for &ch in &[
                max_item_h.max(32),
                min_dim.max(max_item_h).max(32),
                cw,
                cw.saturating_mul(2).min(8192),
                4096,
                8192,
            ] {
                let ch = ch.clamp(max_item_h, 8192);
                if cw <= 8192 && ch <= 8192 {
                    cands.push((cw, ch));
                }
            }
        }
        cands.sort_by_key(|&(w, h)| (w as u64) * (h as u64));
        cands.dedup();
        cands
    };

    let mut placement: Option<BinPlacement> = None;

    for &(cand_w, cand_h) in &candidate_sizes {
        if (cand_w as u64) * (cand_h as u64) < total_area {
            continue;
        }

        let mut shelves: Vec<Shelf> = Vec::new();
        let mut item_positions: Vec<(u32, u32)> = Vec::with_capacity(items.len());
        let mut all_fit = true;
        let mut total_shelf_height = 0u32;

        for item in &items {
            if item.pack_w > cand_w || item.pack_h > cand_h {
                all_fit = false;
                break;
            }

            // Find best fitting existing shelf
            let mut best_shelf_idx = None;
            let mut min_height_waste = u32::MAX;

            for (s_idx, s) in shelves.iter().enumerate() {
                if s.current_x + item.pack_w <= cand_w && s.height >= item.pack_h {
                    let waste = s.height - item.pack_h;
                    if waste < min_height_waste {
                        min_height_waste = waste;
                        best_shelf_idx = Some(s_idx);
                    }
                }
            }

            if let Some(s_idx) = best_shelf_idx {
                let s = &mut shelves[s_idx];
                item_positions.push((s.current_x, s.y));
                s.current_x += item.pack_w;
            } else {
                // Create new shelf
                let new_y = total_shelf_height;
                if new_y + item.pack_h > cand_h {
                    all_fit = false;
                    break;
                }
                item_positions.push((0, new_y));
                shelves.push(Shelf {
                    y: new_y,
                    height: item.pack_h,
                    current_x: item.pack_w,
                });
                total_shelf_height += item.pack_h;
            }
        }

        if all_fit {
            placement = Some(BinPlacement {
                sheet_w: cand_w,
                sheet_h: cand_h,
                positions: item_positions,
            });
            break;
        }
    }

    let placed = placement
        .ok_or_else(|| String::from("Sprite sheet is too large to pack within max texture dimensions"))?;

    // 3. Render packed atlas image
    // Compute tight packed extent before scaling so `power_of_two` rounds once on the scaled dimensions.
    let max_used_x = items
        .iter()
        .zip(&placed.positions)
        .map(|(i, &(px, _))| px + i.pack_w)
        .max()
        .unwrap_or(placed.sheet_w);
    let max_used_y = items
        .iter()
        .zip(&placed.positions)
        .map(|(i, &(_, py))| py + i.pack_h)
        .max()
        .unwrap_or(placed.sheet_h);
    let (final_w, final_h) = (max_used_x.max(1), max_used_y.max(1));

    let scale = settings.scale.clamp(1, 8);
    let raw_sw = (final_w as u64).saturating_mul(scale as u64);
    let raw_sh = (final_h as u64).saturating_mul(scale as u64);
    let (out_w, out_h) = if settings.power_of_two {
        let pot_w = (raw_sw.min(u32::MAX as u64) as u32)
            .checked_next_power_of_two()
            .unwrap_or(u32::MAX) as u64;
        let pot_h = (raw_sh.min(u32::MAX as u64) as u32)
            .checked_next_power_of_two()
            .unwrap_or(u32::MAX) as u64;
        (pot_w, pot_h)
    } else {
        (raw_sw, raw_sh)
    };
    if out_w > 8192 || out_h > 8192 {
        return Err(format!(
            "Scaled atlas dimensions ({}x{}) exceed 8192x8192 limit",
            out_w, out_h
        ));
    }
    let out_w = out_w as u32;
    let out_h = out_h as u32;

    let mut packed_img = RgbaImage::from_pixel(final_w, final_h, Rgba([0, 0, 0, 0]));
    let mut rects = Vec::with_capacity(items.len() + dedup_aliases.len());
    let mut placed_by_id: HashMap<usize, (u32, u32, u32, u32)> = HashMap::with_capacity(items.len());
    let mut used_pixel_area = 0u64;

    for (item, &(px, py)) in items.iter().zip(&placed.positions) {
        let dest_x = px + pad;
        let dest_y = py + pad;

        for y in 0..item.trimmed_h {
            for x in 0..item.trimmed_w {
                let p = *item.image.get_pixel(x, y);
                if p[3] > 0 {
                    let dpx = dest_x + x;
                    let dpy = dest_y + y;
                    if dpx < final_w && dpy < final_h {
                        packed_img.put_pixel(dpx, dpy, p);
                    }
                }
            }
        }

        used_pixel_area += (item.trimmed_w as u64) * (item.trimmed_h as u64);
        let sx = dest_x * scale;
        let sy = dest_y * scale;
        let sw = item.trimmed_w * scale;
        let sh = item.trimmed_h * scale;
        placed_by_id.insert(item.item_id, (sx, sy, sw, sh));
        rects.push(PackedRect {
            frame_index: item.frame_index,
            x: sx,
            y: sy,
            width: sw,
            height: sh,
            source_w: item.source_w * scale,
            source_h: item.source_h * scale,
            trim_offset_x: item.trim_x * scale,
            trim_offset_y: item.trim_y * scale,
        });
    }

    for alias in dedup_aliases {
        if let Some(&(sx, sy, sw, sh)) = placed_by_id.get(&alias.canonical_item_id) {
            rects.push(PackedRect {
                frame_index: alias.frame_index,
                x: sx,
                y: sy,
                width: sw,
                height: sh,
                source_w: alias.source_w * scale,
                source_h: alias.source_h * scale,
                trim_offset_x: alias.trim_x * scale,
                trim_offset_y: alias.trim_y * scale,
            });
        }
    }

    // Sort rects back to frame_index order for predictable output
    rects.sort_by_key(|r| r.frame_index);

    let efficiency = ((used_pixel_area as f64) * ((scale as f64) * (scale as f64))
        / ((out_w as f64) * (out_h as f64))
        * 100.0) as f32;

    // Apply scale (and POT sheet rounding if requested)
    let output_img = if scale > 1 || out_w != final_w || out_h != final_h {
        let sw = final_w * scale;
        let sh = final_h * scale;
        let mut scaled_img = RgbaImage::from_pixel(out_w, out_h, Rgba([0, 0, 0, 0]));
        for y in 0..sh {
            let sy = y / scale;
            for x in 0..sw {
                let sx = x / scale;
                scaled_img.put_pixel(x, y, *packed_img.get_pixel(sx, sy));
            }
        }
        scaled_img
    } else {
        packed_img
    };

    Ok(PackedAtlasResult {
        atlas_image: output_img,
        width: out_w,
        height: out_h,
        rects,
        efficiency,
        scale,
        unique_packed_count,
        skipped_empty_count,
        deduplicated_count,
    })
}

/// Serializes packed atlas layout into standard sprite sheet JSON format.
pub fn encode_packed_atlas_json(
    result: &PackedAtlasResult,
    project: &Project,
    image_filename: &str,
) -> String {
    let fps = project.metadata.fps.max(1);
    let base_duration_ms = (1000.0 / fps as f64).round() as u64;
    let scale = result.scale.max(1);
    let s_i32 = scale as i32;

    let mut frames_arr = Vec::new();
    for r in &result.rects {
        let hold = project
            .metadata
            .frames
            .get(r.frame_index)
            .map(|m| m.hold_multiplier.max(1) as u64)
            .unwrap_or(1);
        let duration_ms = base_duration_ms * hold;

        let mut action_points_obj = serde_json::Map::new();
        for (ap_idx, ap) in project.metadata.pivot.action_points.iter().enumerate() {
            let (ax, ay) = project
                .get_frame_action_point(r.frame_index, ap_idx)
                .unwrap_or((ap.x, ap.y));
            action_points_obj.insert(
                ap.name.clone(),
                serde_json::json!({
                    "x": ax * s_i32,
                    "y": ay * s_i32
                }),
            );
        }

        let fw = project.metadata.frame_width.max(1) as f64;
        let fh = project.metadata.frame_height.max(1) as f64;
        let norm_pivot_x = (project.metadata.pivot.origin_x as f64) / fw;
        let norm_pivot_y = (project.metadata.pivot.origin_y as f64) / fh;

        frames_arr.push(serde_json::json!({
            "filename": format!("{}_{}.png", project.metadata.project_name, r.frame_index),
            "frame": { "x": r.x, "y": r.y, "w": r.width, "h": r.height },
            "rotated": false,
            "trimmed": r.width != r.source_w || r.height != r.source_h,
            "spriteSourceSize": { "x": r.trim_offset_x, "y": r.trim_offset_y, "w": r.width, "h": r.height },
            "sourceSize": { "w": r.source_w, "h": r.source_h },
            "pivot": {
                "x": norm_pivot_x,
                "y": norm_pivot_y
            },
            "origin": {
                "x": project.metadata.pivot.origin_x * s_i32,
                "y": project.metadata.pivot.origin_y * s_i32
            },
            "actionPoints": action_points_obj,
            "duration": duration_ms
        }));
    }

    let frame_to_out: std::collections::HashMap<usize, usize> = result
        .rects
        .iter()
        .enumerate()
        .map(|(out_idx, r)| (r.frame_index, out_idx))
        .collect();

    let mut frame_tags = Vec::new();
    for tag in &project.metadata.tags {
        let mut min_out: Option<usize> = None;
        let mut max_out: Option<usize> = None;
        for (out_idx, r) in result.rects.iter().enumerate() {
            if r.frame_index >= tag.start_frame && r.frame_index <= tag.end_frame {
                min_out = Some(min_out.map_or(out_idx, |m| m.min(out_idx)));
                max_out = Some(max_out.map_or(out_idx, |m| m.max(out_idx)));
            }
        }
        if let (Some(from_out), Some(to_out)) = (min_out, max_out) {
            frame_tags.push(serde_json::json!({
                "name": tag.name,
                "from": from_out,
                "to": to_out,
                "direction": tag.direction.as_direction_str()
            }));
        }
    }

    let (layers, mut slices) = crate::io::export::build_aseprite_meta_layers_and_slices(project, scale);
    for slice in &mut slices {
        if let Some(keys) = slice.get_mut("keys").and_then(|v| v.as_array_mut()) {
            let mut remapped = Vec::with_capacity(keys.len());
            for mut k in keys.drain(..) {
                if let Some(orig_f) = k.get("frame").and_then(|v| v.as_u64()).map(|v| v as usize) {
                    if let Some(&out_idx) = frame_to_out.get(&orig_f) {
                        if let Some(obj) = k.as_object_mut() {
                            obj.insert("frame".to_string(), serde_json::json!(out_idx));
                        }
                        remapped.push(k);
                    }
                }
            }
            *keys = remapped;
        }
    }

    let out = serde_json::json!({
        "frames": frames_arr,
        "meta": {
            "app": "OniAnvil",
            "version": env!("CARGO_PKG_VERSION"),
            "image": image_filename,
            "format": "RGBA8888",
            "size": { "w": result.width, "h": result.height },
            "scale": scale.to_string(),
            "frameTags": frame_tags,
            "layers": layers,
            "slices": slices
        }
    });

    serde_json::to_string_pretty(&out).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::metadata::ProjectMetadata;

    #[test]
    fn test_pack_project_atlas_trim_and_pot() {
        let meta = ProjectMetadata::new_config("hero".to_string(), 16, 16, 2, 2, None);
        let mut proj = Project::new(meta);

        // Frame 0 has a 4x4 box
        let (ox0, oy0) = proj.metadata.frame_origin(0);
        for y in 0..4 {
            for x in 0..4 {
                proj.atlas_rgba.put_pixel(ox0 + x, oy0 + y, Rgba([255, 0, 0, 255]));
            }
        }

        // Frame 1 has an 8x8 box
        let (ox1, oy1) = proj.metadata.frame_origin(1);
        for y in 0..8 {
            for x in 0..8 {
                proj.atlas_rgba.put_pixel(ox1 + x, oy1 + y, Rgba([0, 255, 0, 255]));
            }
        }

        let settings = PackerSettings {
            padding: 1,
            trim: true,
            power_of_two: true,
            scale: 1,
            ..Default::default()
        };

        let result = pack_project_atlas(&proj, &settings).expect("Packing failed");
        assert!(result.width.is_power_of_two());
        assert!(result.height.is_power_of_two());
        assert_eq!(result.rects.len(), 2);
        assert_eq!(result.rects[0].width, 4);
        assert_eq!(result.rects[1].width, 8);

        let json = encode_packed_atlas_json(&result, &proj, "hero_sheet.png");
        assert!(json.contains("hero_0.png"));
        assert!(json.contains("hero_1.png"));
        assert!(json.contains("\"image\": \"hero_sheet.png\""));
    }

    #[test]
    fn test_pack_project_atlas_includes_inactive_layers() {
        let meta = ProjectMetadata::new_config("multi".to_string(), 16, 16, 1, 1, None);
        let mut proj = Project::new(meta);
        for y in 2..8 {
            for x in 2..8 {
                proj.atlas_rgba.put_pixel(x, y, Rgba([255, 0, 0, 255]));
            }
        }
        proj.sync_active_layer();
        // Active layer becomes blank; bottom layer holds the 6x6 box
        proj.add_layer("Top".to_string());

        let result = pack_project_atlas(&proj, &PackerSettings::default()).expect("Packing failed");
        assert_eq!(result.rects[0].width, 6);
        assert_eq!(result.rects[0].height, 6);
    }

    #[test]
    fn test_pack_project_atlas_non_pot_elongated_and_scaled_json() {
        let mut meta = ProjectMetadata::new_config("wide".to_string(), 512, 8, 1, 1, None);
        meta.pivot.origin_x = 256;
        meta.pivot.origin_y = 8;
        let mut proj = Project::new(meta);
        proj.atlas_rgba.put_pixel(0, 0, Rgba([255, 0, 0, 255]));
        proj.atlas_rgba.put_pixel(511, 7, Rgba([0, 255, 0, 255]));
        let ap_idx = proj.add_action_point("tip", 10, 4, [255, 255, 0, 255]);
        proj.set_frame_action_point(0, ap_idx, 10, 4);

        let settings = PackerSettings {
            padding: 0,
            trim: true,
            power_of_two: false,
            scale: 2,
            ..Default::default()
        };
        let result = pack_project_atlas(&proj, &settings).expect("Elongated sprite must pack");
        assert_eq!(result.scale, 2);
        assert_eq!(result.width, 1024);
        assert_eq!(result.height, 16);

        let json_str = encode_packed_atlas_json(&result, &proj, "wide_2x.png");
        let parsed: serde_json::Value = serde_json::from_str(&json_str).expect("valid json");
        assert_eq!(parsed["meta"]["scale"], "2");
        assert_eq!(parsed["frames"][0]["origin"]["x"], 512);
        assert_eq!(parsed["frames"][0]["origin"]["y"], 16);
        assert_eq!(parsed["frames"][0]["actionPoints"]["tip"]["x"], 20);
        assert_eq!(parsed["frames"][0]["actionPoints"]["tip"]["y"], 8);
    }

    #[test]
    fn test_pack_project_atlas_rejects_oversized_padded_frame_without_panic() {
        let meta = ProjectMetadata::new_config("maxw".to_string(), 8192, 1, 1, 1, None);
        let mut proj = Project::new(meta);
        proj.atlas_rgba.put_pixel(0, 0, Rgba([255, 0, 0, 255]));
        proj.atlas_rgba.put_pixel(8191, 0, Rgba([0, 255, 0, 255]));

        let settings = PackerSettings {
            padding: 1,
            trim: true,
            power_of_two: false,
            scale: 1,
            ..Default::default()
        };
        let res = pack_project_atlas(&proj, &settings);
        assert!(res.is_err());
    }

    #[test]
    fn test_pack_project_atlas_deduplicate_and_skip_empty() {
        let meta = ProjectMetadata::new_config("dedup".to_string(), 8, 8, 4, 2, None);
        let mut proj = Project::new(meta);
        for f in [0usize, 1usize] {
            let (ox, oy) = proj.metadata.frame_origin(f);
            for y in 1..3 {
                for x in 1..3 {
                    proj.atlas_rgba.put_pixel(ox + x, oy + y, Rgba([255, 0, 0, 255]));
                }
            }
        }
        let (ox3, oy3) = proj.metadata.frame_origin(3);
        for y in 0..3 {
            for x in 0..3 {
                proj.atlas_rgba.put_pixel(ox3 + x, oy3 + y, Rgba([0, 0, 255, 255]));
            }
        }

        let settings = PackerSettings {
            padding: 1,
            trim: true,
            power_of_two: false,
            scale: 1,
            deduplicate_frames: true,
            skip_empty_frames: true,
        };
        let res = pack_project_atlas(&proj, &settings).expect("dedup pack");
        assert_eq!(res.unique_packed_count, 2);
        assert_eq!(res.deduplicated_count, 1);
        assert_eq!(res.skipped_empty_count, 1);
        assert_eq!(res.rects.len(), 3);
        assert_eq!(res.rects[0].frame_index, 0);
        assert_eq!(res.rects[1].frame_index, 1);
        assert_eq!(res.rects[2].frame_index, 3);
        assert_eq!(
            (res.rects[0].x, res.rects[0].y, res.rects[0].width, res.rects[0].height),
            (res.rects[1].x, res.rects[1].y, res.rects[1].width, res.rects[1].height)
        );
    }

    #[test]
    fn test_pack_pot_scale_single_rounding_and_json_tag_slice_remap() {
        use crate::model::frame::{ActionPoint, FrameTag, TagDirection};
        // Two frames, each 10x10 opaque pixels -> tight packed 20x10 with padding=0.
        // At scale=3: 20*3 = 60 -> single POT rounds to 64 (not 32*3 = 96 -> 128).
        let meta = ProjectMetadata::new_config("remap".to_string(), 10, 10, 4, 4, None);
        let mut proj = Project::new(meta);
        // Make frame 0 empty, frame 1 opaque, frame 2 empty, frame 3 opaque.
        for f in [1usize, 3usize] {
            let (ox, oy) = proj.metadata.frame_origin(f);
            for y in 0..10 {
                for x in 0..10 {
                    proj.atlas_rgba.put_pixel(ox + x, oy + y, Rgba([200, 100, 50, 255]));
                }
            }
        }
        proj.metadata.tags = vec![
            FrameTag {
                name: "walk".to_string(),
                start_frame: 1,
                end_frame: 3,
                color: [255, 0, 0, 255],
                direction: TagDirection::Forward,
            },
            FrameTag {
                name: "empty_only".to_string(),
                start_frame: 0,
                end_frame: 0,
                color: [0, 255, 0, 255],
                direction: TagDirection::Forward,
            },
        ];
        proj.metadata.pivot.action_points.push(ActionPoint {
            name: "hand".to_string(),
            color: [0, 255, 255, 255],
            x: 4,
            y: 5,
        });

        let settings = PackerSettings {
            padding: 0,
            trim: false,
            power_of_two: true,
            scale: 3,
            deduplicate_frames: false,
            skip_empty_frames: true,
        };
        let res = pack_project_atlas(&proj, &settings).expect("pack");
        assert_eq!(res.rects.len(), 2);
        // Tight extent 20x10 * 3 = 60x30 -> next_power_of_two = 64x32 (single rounding)
        assert_eq!(res.width, 64);
        assert_eq!(res.height, 32);

        let json_str = encode_packed_atlas_json(&res, &proj, "remap.png");
        let parsed: serde_json::Value = serde_json::from_str(&json_str).expect("valid json");
        let tags = parsed["meta"]["frameTags"].as_array().expect("frameTags");
        assert_eq!(tags.len(), 1);
        assert_eq!(tags[0]["name"], "walk");
        assert_eq!(tags[0]["from"], 0);
        assert_eq!(tags[0]["to"], 1);

        let slices = parsed["meta"]["slices"].as_array().expect("slices");
        for s in slices {
            let keys = s["keys"].as_array().expect("keys");
            assert_eq!(keys.len(), 2);
            assert_eq!(keys[0]["frame"], 0);
            assert_eq!(keys[1]["frame"], 1);
        }
    }
}
