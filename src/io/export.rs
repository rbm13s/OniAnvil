use crate::io::storage::IoManager;
use crate::model::project::Project;
use image::{Rgba, RgbaImage};

const MAX_EXPORT_ATLAS_DIM: u32 = 8192;

fn build_scaled_and_extruded_atlas_checked(
    project: &Project,
    scale_factor: u32,
    extrude_px: u32,
    clamp_oversized: bool,
) -> Result<RgbaImage, String> {
    let mut scale = scale_factor.clamp(1, 16);
    let pad = extrude_px.min(8);

    let frames = project.extract_all_frames();
    let fw = project.metadata.frame_width.max(1);
    let fh = project.metadata.frame_height.max(1);
    let cols = project.metadata.columns.max(1);
    let rows = project.metadata.rows.max(1);

    if clamp_oversized {
        while scale > 1 {
            let cw = (fw as u64) * (scale as u64) + (pad as u64) * 2;
            let ch = (fh as u64) * (scale as u64) + (pad as u64) * 2;
            if cw * (cols as u64) <= MAX_EXPORT_ATLAS_DIM as u64
                && ch * (rows as u64) <= MAX_EXPORT_ATLAS_DIM as u64
            {
                break;
            }
            scale -= 1;
        }
    }

    let sfw = (fw as u64).saturating_mul(scale as u64);
    let sfh = (fh as u64).saturating_mul(scale as u64);
    let cell_w = sfw.saturating_add((pad as u64) * 2);
    let cell_h = sfh.saturating_add((pad as u64) * 2);
    let out_w_u64 = cell_w.saturating_mul(cols as u64).max(1);
    let out_h_u64 = cell_h.saturating_mul(rows as u64).max(1);

    if out_w_u64 > MAX_EXPORT_ATLAS_DIM as u64 || out_h_u64 > MAX_EXPORT_ATLAS_DIM as u64 {
        return Err(format!(
            "Exported atlas dimensions ({}x{}) exceed {}x{} limit",
            out_w_u64, out_h_u64, MAX_EXPORT_ATLAS_DIM, MAX_EXPORT_ATLAS_DIM
        ));
    }

    let sfw = sfw as u32;
    let sfh = sfh as u32;
    let cell_w = cell_w as u32;
    let cell_h = cell_h as u32;
    let out_w = out_w_u64 as u32;
    let out_h = out_h_u64 as u32;

    let mut out_img = RgbaImage::from_pixel(out_w, out_h, Rgba([0, 0, 0, 0]));
    let max_cells = (cols as usize).saturating_mul(rows as usize);

    for (idx, frame_buf) in frames.iter().take(max_cells).enumerate() {
        let col = (idx as u32) % cols;
        let row = (idx as u32) / cols;
        let cell_ox = col * cell_w;
        let cell_oy = row * cell_h;

        for cy in 0..cell_h {
            let ay = cell_oy + cy;
            if ay >= out_h {
                break;
            }
            for cx in 0..cell_w {
                let ax = cell_ox + cx;
                if ax >= out_w {
                    break;
                }
                // Clamp into [0..sfw-1, 0..sfh-1] so padding duplicates edge pixels (extrusion)
                let clamped_sx = (cx as i32 - pad as i32).clamp(0, sfw as i32 - 1) as u32;
                let clamped_sy = (cy as i32 - pad as i32).clamp(0, sfh as i32 - 1) as u32;
                let src_x = (clamped_sx / scale).min(fw - 1);
                let src_y = (clamped_sy / scale).min(fh - 1);
                let pixel = *frame_buf.get_pixel(src_x, src_y);
                out_img.put_pixel(ax, ay, pixel);
            }
        }
    }

    Ok(out_img)
}

/// Builds a Nearest-Neighbor scaled atlas `RgbaImage` with optional edge pixel extrusion (`extrude_px` around each frame).
#[allow(dead_code)]
pub fn build_scaled_and_extruded_atlas(
    project: &Project,
    scale_factor: u32,
    extrude_px: u32,
) -> RgbaImage {
    build_scaled_and_extruded_atlas_checked(project, scale_factor, extrude_px, true)
        .unwrap_or_else(|_| RgbaImage::from_pixel(1, 1, Rgba([0, 0, 0, 0])))
}

pub fn encode_scaled_png_bytes(
    project: &Project,
    scale_factor: u32,
    extrude_px: u32,
) -> Result<Vec<u8>, String> {
    let img = build_scaled_and_extruded_atlas_checked(project, scale_factor, extrude_px, false)?;
    IoManager::encode_png_bytes(&img)
}

/// Encodes an animated `.gif` respecting per-frame hold multipliers and the selected `[start_frame..=end_frame]` range.
#[allow(clippy::needless_range_loop)]
pub fn encode_animated_gif_bytes(
    project: &Project,
    scale_factor: u32,
    start_frame: usize,
    end_frame: usize,
) -> Result<Vec<u8>, String> {
    let scale = scale_factor.clamp(1, 16);
    let frames = project.extract_all_frames();
    if frames.is_empty() {
        return Err("Project has no frames".to_string());
    }

    let fw = project.metadata.frame_width.max(1);
    let fh = project.metadata.frame_height.max(1);
    let max_scale = (4096 / fw).min(4096 / fh).max(1);
    let eff_scale = scale.min(max_scale);
    let sfw = fw.saturating_mul(eff_scale).min(4096) as u16;
    let sfh = fh.saturating_mul(eff_scale).min(4096) as u16;

    let mut gif_bytes = Vec::new();
    {
        // Note: `gif` crate is a transitive dependency of `image` with the "gif" feature,
        // or we can use `image::codecs::gif::GifEncoder` directly!
        use image::codecs::gif::{GifEncoder, Repeat};
        use image::{Delay, Frame};

        let mut encoder = GifEncoder::new_with_speed(&mut gif_bytes, 10);
        encoder
            .set_repeat(Repeat::Infinite)
            .map_err(|e| e.to_string())?;

        let max_idx = frames.len() - 1;
        let s_idx = start_frame.min(max_idx);
        let e_idx = end_frame.min(max_idx).max(s_idx);
        let fps = project.metadata.fps.max(1);

        for idx in s_idx..=e_idx {
            let src = &frames[idx];
            let mut scaled = RgbaImage::new(sfw as u32, sfh as u32);
            let sfw_sz = sfw as usize;
            let sfh_sz = sfh as usize;
            if eff_scale == 1 && fw as usize <= sfw_sz && fh as usize <= sfh_sz {
                scaled = src.clone();
            } else {
                let src_raw = src.as_raw();
                let dst_raw: &mut [u8] = &mut scaled;
                let scale_sz = eff_scale as usize;
                let fw_sz = fw as usize;
                let fh_sz = fh as usize;
                let src_stride = fw_sz * 4;
                let dst_stride = sfw_sz * 4;

                for y in 0..fh_sz {
                    let base_dst_y = y * scale_sz;
                    if base_dst_y >= sfh_sz {
                        break;
                    }
                    let src_row = &src_raw[y * src_stride..(y + 1) * src_stride];
                    let dst_row_start = base_dst_y * dst_stride;
                    for x in 0..fw_sz {
                        let base_dst_x = x * scale_sz;
                        if base_dst_x >= sfw_sz {
                            break;
                        }
                        let px = &src_row[x * 4..(x + 1) * 4];
                        let s_max = scale_sz.min(sfw_sz - base_dst_x);
                        for s in 0..s_max {
                            let dst_idx = dst_row_start + (base_dst_x + s) * 4;
                            dst_raw[dst_idx..dst_idx + 4].copy_from_slice(px);
                        }
                    }
                    let copy_rows = scale_sz.min(sfh_sz - base_dst_y);
                    for s in 1..copy_rows {
                        let next_row_start = (base_dst_y + s) * dst_stride;
                        dst_raw.copy_within(dst_row_start..dst_row_start + dst_stride, next_row_start);
                    }
                }
            }

            let hold = project
                .metadata
                .frames
                .get(idx)
                .map(|f| f.hold_multiplier.max(1))
                .unwrap_or(1);
            let duration_ms = ((hold * 1000) / fps).max(20);
            let delay = Delay::from_numer_denom_ms(duration_ms, 1);
            let gif_frame = Frame::from_parts(scaled, 0, 0, delay);
            encoder.encode_frame(gif_frame).map_err(|e| e.to_string())?;
        }
    }

    patch_gif_disposal_background(&mut gif_bytes);
    Ok(gif_bytes)
}

/// Walks GIF blocks structurally and sets Graphic Control Extension disposal method to
/// `2` (Restore to Background Color) so transparent frames do not smear across ticks.
fn patch_gif_disposal_background(bytes: &mut [u8]) {
    if bytes.len() < 13 || (!bytes.starts_with(b"GIF89a") && !bytes.starts_with(b"GIF87a")) {
        return;
    }
    let packed = bytes[10];
    let mut pos = 13usize;
    if (packed & 0x80) != 0 {
        let gct_entries = 1usize << ((packed & 0x07) + 1);
        pos = pos.saturating_add(gct_entries * 3);
    }

    fn skip_sub_blocks(data: &[u8], mut p: usize) -> usize {
        while p < data.len() {
            let block_len = data[p] as usize;
            p += 1;
            if block_len == 0 {
                break;
            }
            p = p.saturating_add(block_len);
        }
        p
    }

    while pos < bytes.len() {
        match bytes[pos] {
            0x3B => break, // GIF Trailer
            0x21 => {
                if pos + 1 >= bytes.len() {
                    break;
                }
                let label = bytes[pos + 1];
                if label == 0xF9 && pos + 7 < bytes.len() && bytes[pos + 2] == 4 {
                    bytes[pos + 3] = (bytes[pos + 3] & !0x1C) | 0x08;
                }
                pos = skip_sub_blocks(bytes, pos + 2);
            }
            0x2C => {
                if pos + 10 > bytes.len() {
                    break;
                }
                let lct_packed = bytes[pos + 9];
                pos += 10;
                if (lct_packed & 0x80) != 0 {
                    let lct_entries = 1usize << ((lct_packed & 0x07) + 1);
                    pos = pos.saturating_add(lct_entries * 3);
                }
                if pos >= bytes.len() {
                    break;
                }
                pos += 1; // LZW minimum code size
                pos = skip_sub_blocks(bytes, pos);
            }
            _ => break,
        }
    }
}

/// Builds the standard Aseprite `meta.layers` and `meta.slices` arrays for `project`.
pub fn build_aseprite_meta_layers_and_slices(
    project: &Project,
    scale: u32,
) -> (Vec<serde_json::Value>, Vec<serde_json::Value>) {
    let s = scale.max(1) as i32;
    let frame_count = project.metadata.frame_count.max(1) as usize;

    let mut layers_arr = Vec::new();
    let tree = crate::model::project::build_layer_tree(&project.metadata.layers);
    fn push_layers_json(
        nodes: &[crate::model::project::LayerTreeNode],
        project: &Project,
        out: &mut Vec<serde_json::Value>,
    ) {
        for node in nodes.iter().rev() {
            let Some(layer) = project.metadata.layers.get(node.idx) else {
                continue;
            };
            let opacity_u8 = (layer.opacity.clamp(0.0, 1.0) * 255.0).round() as u8;
            let group_name = project
                .parent_group_idx(node.idx)
                .and_then(|p| project.metadata.layers.get(p))
                .map(|p| p.name.clone());
            let mut obj = serde_json::json!({
                "name": layer.name,
                "opacity": opacity_u8,
                "blendMode": layer.blend_mode.as_json_str()
            });
            if let Some(g) = group_name {
                if let Some(map) = obj.as_object_mut() {
                    map.insert("group".to_string(), serde_json::Value::String(g));
                }
            }
            out.push(obj);
            if !node.children.is_empty() {
                push_layers_json(&node.children, project, out);
            }
        }
    }
    push_layers_json(&tree, project, &mut layers_arr);

    let mut slices_arr = Vec::new();

    // 1. Main sprite origin slice
    let ox = project.metadata.pivot.origin_x * s;
    let oy = project.metadata.pivot.origin_y * s;
    let mut origin_keys = Vec::with_capacity(frame_count);
    for f_idx in 0..frame_count {
        origin_keys.push(serde_json::json!({
            "frame": f_idx,
            "bounds": { "x": ox, "y": oy, "w": s, "h": s },
            "pivot": { "x": 0, "y": 0 }
        }));
    }
    slices_arr.push(serde_json::json!({
        "name": "origin",
        "color": "#f0be46ff",
        "keys": origin_keys
    }));

    // 2. Per-frame action point slices
    for (ap_idx, ap) in project.metadata.pivot.action_points.iter().enumerate() {
        let [r, g, b, a] = ap.color;
        let hex_color = format!("#{r:02x}{g:02x}{b:02x}{a:02x}");
        let mut keys = Vec::with_capacity(frame_count);
        for f_idx in 0..frame_count {
            let (ax, ay) = project
                .get_frame_action_point(f_idx, ap_idx)
                .unwrap_or((ap.x, ap.y));
            keys.push(serde_json::json!({
                "frame": f_idx,
                "bounds": { "x": ax * s, "y": ay * s, "w": s, "h": s },
                "pivot": { "x": 0, "y": 0 }
            }));
        }
        slices_arr.push(serde_json::json!({
            "name": ap.name,
            "color": hex_color,
            "keys": keys
        }));
    }

    (layers_arr, slices_arr)
}

/// Encodes standard sprite sheet JSON format (Aseprite JSON Array standard) for game engines
/// (Godot, Defold, Raylib, Bevy, Phaser, PixiJS, Unity, etc.).
pub fn encode_sprite_sheet_json(project: &Project, image_filename: &str) -> String {
    let (atlas_w, atlas_h) = project.metadata.atlas_dimensions();
    let fw = project.metadata.frame_width;
    let fh = project.metadata.frame_height;
    let fps = project.metadata.fps.max(1);

    let mut frames_arr = Vec::new();
    for f_idx in 0..project.metadata.frame_count as usize {
        let (ox, oy) = project.metadata.frame_origin(f_idx);
        let hold = project
            .metadata
            .frames
            .get(f_idx)
            .map(|f| f.hold_multiplier.max(1))
            .unwrap_or(1);
        let duration_ms = ((hold * 1000) / fps).max(1);

        let mut action_points_obj = serde_json::Map::new();
        for (ap_idx, ap) in project.metadata.pivot.action_points.iter().enumerate() {
            let (ax, ay) = project
                .get_frame_action_point(f_idx, ap_idx)
                .unwrap_or((ap.x, ap.y));
            action_points_obj.insert(
                ap.name.clone(),
                serde_json::json!({
                    "x": ax,
                    "y": ay
                }),
            );
        }

        let norm_pivot_x = (project.metadata.pivot.origin_x as f64) / (fw.max(1) as f64);
        let norm_pivot_y = (project.metadata.pivot.origin_y as f64) / (fh.max(1) as f64);

        frames_arr.push(serde_json::json!({
            "filename": format!("{}_{}.png", project.metadata.project_name, f_idx),
            "frame": {
                "x": ox,
                "y": oy,
                "w": fw,
                "h": fh
            },
            "rotated": false,
            "trimmed": false,
            "spriteSourceSize": {
                "x": 0,
                "y": 0,
                "w": fw,
                "h": fh
            },
            "sourceSize": {
                "w": fw,
                "h": fh
            },
            "pivot": {
                "x": norm_pivot_x,
                "y": norm_pivot_y
            },
            "origin": {
                "x": project.metadata.pivot.origin_x,
                "y": project.metadata.pivot.origin_y
            },
            "actionPoints": action_points_obj,
            "duration": duration_ms
        }));
    }

    let mut frame_tags = Vec::new();
    for tag in &project.metadata.tags {
        frame_tags.push(serde_json::json!({
            "name": tag.name,
            "from": tag.start_frame,
            "to": tag.end_frame,
            "direction": tag.direction.as_direction_str()
        }));
    }

    let (layers, slices) = build_aseprite_meta_layers_and_slices(project, 1);

    let out = serde_json::json!({
        "frames": frames_arr,
        "meta": {
            "app": "OniAnvil",
            "version": env!("CARGO_PKG_VERSION"),
            "image": image_filename,
            "format": "RGBA8888",
            "size": {
                "w": atlas_w,
                "h": atlas_h
            },
            "scale": "1",
            "frameTags": frame_tags,
            "layers": layers,
            "slices": slices
        }
    });

    serde_json::to_string_pretty(&out).unwrap_or_default()
}

fn escape_godot_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            _ => out.push(ch),
        }
    }
    out
}

/// Encodes a native Godot 4 `SpriteFrames` resource (`.tres`) referencing `texture_res_path`.
/// Includes all animation tags (including Ping-Pong / Reverse expansion) or a fallback `"default"` animation,
/// per-frame hold durations, and per-frame action points metadata.
pub fn encode_godot_sprite_frames_tres(project: &Project, texture_res_path: &str) -> String {
    let fw = project.metadata.frame_width.max(1);
    let fh = project.metadata.frame_height.max(1);
    let fps = project.metadata.fps.max(1) as f32;
    let total_frames = project.metadata.frame_count.max(1) as usize;
    let escaped_tex_path = escape_godot_string(texture_res_path);

    let mut out = String::new();
    let load_steps = total_frames + 2;
    out.push_str(&format!(
        "[gd_resource type=\"SpriteFrames\" load_steps={load_steps} format=3]\n\n"
    ));
    out.push_str(&format!(
        "[ext_resource type=\"Texture2D\" path=\"{escaped_tex_path}\" id=\"1_atlas\"]\n\n"
    ));

    for f_idx in 0..total_frames {
        let (ox, oy) = project.metadata.frame_origin(f_idx);
        out.push_str(&format!(
            "[sub_resource type=\"AtlasTexture\" id=\"AtlasTexture_f{f_idx}\"]\n"
        ));
        out.push_str("atlas = ExtResource(\"1_atlas\")\n");
        out.push_str(&format!("region = Rect2({ox}, {oy}, {fw}, {fh})\n"));
        if !project.metadata.pivot.action_points.is_empty() {
            let mut ap_entries = Vec::new();
            for (ap_idx, ap) in project.metadata.pivot.action_points.iter().enumerate() {
                let (ax, ay) = project
                    .get_frame_action_point(f_idx, ap_idx)
                    .unwrap_or((ap.x, ap.y));
                let escaped_name = escape_godot_string(&ap.name);
                ap_entries.push(format!("\"{escaped_name}\": Vector2i({ax}, {ay})"));
            }
            out.push_str(&format!(
                "metadata/action_points = {{ {} }}\n",
                ap_entries.join(", ")
            ));
        }
        out.push_str(&format!(
            "metadata/origin = Vector2i({}, {})\n\n",
            project.metadata.pivot.origin_x, project.metadata.pivot.origin_y
        ));
    }

    out.push_str("[resource]\n");
    out.push_str("animations = [");

    let build_anim_block = |name: &str, frame_indices: &[usize]| -> String {
        let mut frames_str = Vec::new();
        for &f_idx in frame_indices {
            let clamped = f_idx.min(total_frames.saturating_sub(1));
            let hold = project
                .metadata
                .frames
                .get(clamped)
                .map(|f| f.hold_multiplier.max(1))
                .unwrap_or(1) as f32;
            frames_str.push(format!(
                "{{\n\"duration\": {hold:.1},\n\"texture\": SubResource(\"AtlasTexture_f{clamped}\")\n}}"
            ));
        }
        let escaped = escape_godot_string(name);
        format!(
            "{{\n\"frames\": [{}],\n\"loop\": true,\n\"name\": &\"{escaped}\",\n\"speed\": {fps:.1}\n}}",
            frames_str.join(", ")
        )
    };

    let mut anim_blocks = Vec::new();
    if project.metadata.tags.is_empty() {
        let seq: Vec<usize> = (0..total_frames).collect();
        anim_blocks.push(build_anim_block("default", &seq));
    } else {
        for tag in &project.metadata.tags {
            let start = tag.start_frame.min(total_frames.saturating_sub(1));
            let end = tag.end_frame.min(total_frames.saturating_sub(1)).max(start);
            let mut seq: Vec<usize> = match tag.direction {
                crate::model::frame::TagDirection::Forward => (start..=end).collect(),
                crate::model::frame::TagDirection::Reverse => (start..=end).rev().collect(),
                crate::model::frame::TagDirection::PingPong => {
                    let mut s: Vec<usize> = (start..=end).collect();
                    if end > start + 1 {
                        s.extend(((start + 1)..end).rev());
                    }
                    s
                }
            };
            if seq.is_empty() {
                seq.push(0);
            }
            anim_blocks.push(build_anim_block(&tag.name, &seq));
        }
    }

    out.push_str(&anim_blocks.join(", "));
    out.push_str("]\n");
    out
}

/// Writes an Aseprite String (`WORD` length + UTF-8 bytes) into `buf`.
fn write_ase_string(buf: &mut Vec<u8>, s: &str) {
    let bytes = s.as_bytes();
    let len = bytes.len().min(u16::MAX as usize) as u16;
    buf.extend_from_slice(&len.to_le_bytes());
    buf.extend_from_slice(&bytes[..len as usize]);
}

/// Appends an Aseprite chunk (`DWORD` size + `WORD` type + payload) into `frame_buf`.
fn write_ase_chunk(frame_buf: &mut Vec<u8>, chunk_type: u16, payload: &[u8]) {
    let chunk_size = (6 + payload.len()) as u32;
    frame_buf.extend_from_slice(&chunk_size.to_le_bytes());
    frame_buf.extend_from_slice(&chunk_type.to_le_bytes());
    frame_buf.extend_from_slice(payload);
}

/// Compresses `raw` bytes using standard ZLIB (`flate2`) for binary Aseprite cels (`0x2005`).
fn compress_zlib(raw: &[u8]) -> Vec<u8> {
    use flate2::{write::ZlibEncoder, Compression};
    use std::io::Write;
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::fast());
    if encoder.write_all(raw).is_ok() {
        if let Ok(finished) = encoder.finish() {
            return finished;
        }
    }
    Vec::new()
}

struct AseExportLayer {
    name: String,
    visible: bool,
    locked: bool,
    is_group: bool,
    collapsed: bool,
    child_level: u16,
    blend_mode_id: u16,
    opacity: u8,
    cel_opacities: Vec<u8>,
    frames: Vec<RgbaImage>,
}

/// Encodes `project` directly into a binary Aseprite (`.aseprite` / `.ase`) file.
/// Includes hierarchical layer groups, all 16 blend modes, per-frame cel opacity,
/// frames, hold durations, palette (`0x2019`), tags (`0x2018`), and slices (`0x2022`).
pub fn encode_aseprite_bytes(project: &Project) -> Vec<u8> {
    let fw = project.metadata.frame_width.clamp(1, 65535) as u16;
    let fh = project.metadata.frame_height.clamp(1, 65535) as u16;
    let frame_count = project.metadata.frame_count.clamp(1, 65535) as u16;
    let fps = project.metadata.fps.max(1);

    let layer_count = project.metadata.layers.len().max(1);
    let active_layer_idx = project
        .metadata
        .active_layer
        .min(layer_count.saturating_sub(1));

    let mut ase_layers: Vec<AseExportLayer> = Vec::with_capacity(layer_count);
    if project.metadata.layers.is_empty() {
        ase_layers.push(AseExportLayer {
            name: "Layer 1".to_string(),
            visible: true,
            locked: false,
            is_group: false,
            collapsed: false,
            child_level: 0,
            blend_mode_id: 0,
            opacity: 255,
            cel_opacities: Vec::new(),
            frames: project.extract_frames_from_atlas(&project.atlas_rgba),
        });
    } else {
        let needs_blank = project
            .metadata
            .layers
            .iter()
            .enumerate()
            .any(|(i, l)| !l.is_group && i != active_layer_idx && l.layer_rgba.is_none());
        let blank_atlas = if needs_blank {
            Some(RgbaImage::from_pixel(
                project.atlas_rgba.width(),
                project.atlas_rgba.height(),
                Rgba([0, 0, 0, 0]),
            ))
        } else {
            None
        };

        // Reorder OniAnvil top-to-bottom tree into Aseprite bottom-to-top stream (parent group emitted before children).
        fn flatten_for_aseprite(
            nodes: &[crate::model::project::LayerTreeNode],
            out: &mut Vec<usize>,
        ) {
            for node in nodes.iter().rev() {
                out.push(node.idx);
                if !node.children.is_empty() {
                    flatten_for_aseprite(&node.children, out);
                }
            }
        }
        let tree = crate::model::project::build_layer_tree(&project.metadata.layers);
        let mut ordered_indices = Vec::with_capacity(project.metadata.layers.len());
        flatten_for_aseprite(&tree, &mut ordered_indices);

        for idx in ordered_indices {
            let layer = &project.metadata.layers[idx];
            let frames = if layer.is_group {
                Vec::new()
            } else {
                let src_atlas = if idx == active_layer_idx {
                    &project.atlas_rgba
                } else {
                    layer
                        .layer_rgba
                        .as_ref()
                        .unwrap_or_else(|| blank_atlas.as_ref().expect("blank atlas initialized"))
                };
                project.extract_frames_from_atlas(src_atlas)
            };
            let opacity_u8 = (layer.opacity.clamp(0.0, 1.0) * 255.0).round() as u8;
            let cel_opacities = (0..frame_count as usize)
                .map(|f| (layer.cel_opacity(f) * 255.0).round().clamp(0.0, 255.0) as u8)
                .collect();
            ase_layers.push(AseExportLayer {
                name: layer.name.clone(),
                visible: layer.visible,
                locked: layer.locked,
                is_group: layer.is_group,
                collapsed: layer.collapsed,
                child_level: layer.child_level,
                blend_mode_id: layer.blend_mode.as_aseprite_id(),
                opacity: opacity_u8,
                cel_opacities,
                frames,
            });
        }
    }

    let mut all_frames_bytes = Vec::new();

    for f_idx in 0..(frame_count as usize) {
        let hold = project
            .metadata
            .frames
            .get(f_idx)
            .map(|f| f.hold_multiplier.max(1))
            .unwrap_or(1);
        let duration_ms = ((hold * 1000) / fps).clamp(1, 65535) as u16;

        let mut chunks_buf = Vec::new();
        let mut chunk_count: u32 = 0;

        if f_idx == 0 {
            // 1. Color Profile Chunk (0x2007) -> sRGB
            let mut cp = Vec::with_capacity(8);
            cp.extend_from_slice(&1u16.to_le_bytes()); // Type 1 = sRGB
            cp.extend_from_slice(&0u16.to_le_bytes()); // Flags = 0
            cp.extend_from_slice(&0u32.to_le_bytes()); // Fixed gamma = 0
            cp.extend_from_slice(&[0u8; 8]); // Reserved
            write_ase_chunk(&mut chunks_buf, 0x2007, &cp);
            chunk_count += 1;

            // 2. Palette Chunk (0x2019)
            let colors = &project.metadata.palette.colors;
            if !colors.is_empty() {
                let pal_len = colors.len().min(256);
                let mut pal = Vec::new();
                pal.extend_from_slice(&(pal_len as u32).to_le_bytes());
                pal.extend_from_slice(&0u32.to_le_bytes()); // first index
                pal.extend_from_slice(&((pal_len - 1) as u32).to_le_bytes()); // last index
                pal.extend_from_slice(&[0u8; 8]); // reserved
                for &[r, g, b, a] in &colors[..pal_len] {
                    pal.extend_from_slice(&0u16.to_le_bytes()); // flags = 0 (no name)
                    pal.push(r);
                    pal.push(g);
                    pal.push(b);
                    pal.push(a);
                }
                write_ase_chunk(&mut chunks_buf, 0x2019, &pal);
                chunk_count += 1;
            }

            // 3. Layer Chunks (0x2004)
            for l in &ase_layers {
                let mut l_chunk = Vec::new();
                let mut flags: u16 = 0;
                if l.visible {
                    flags |= 1; // Visible
                }
                if !l.locked {
                    flags |= 2; // Editable
                } else {
                    flags |= 4; // Lock movement
                }
                if l.collapsed {
                    flags |= 32; // Collapsed
                }
                let layer_type: u16 = if l.is_group { 1 } else { 0 };
                l_chunk.extend_from_slice(&flags.to_le_bytes());
                l_chunk.extend_from_slice(&layer_type.to_le_bytes());
                l_chunk.extend_from_slice(&l.child_level.to_le_bytes());
                l_chunk.extend_from_slice(&0u16.to_le_bytes()); // Default width (ignored)
                l_chunk.extend_from_slice(&0u16.to_le_bytes()); // Default height (ignored)
                l_chunk.extend_from_slice(&l.blend_mode_id.to_le_bytes());
                l_chunk.push(l.opacity);
                l_chunk.extend_from_slice(&[0u8; 3]); // Reserved
                write_ase_string(&mut l_chunk, &l.name);
                write_ase_chunk(&mut chunks_buf, 0x2004, &l_chunk);
                chunk_count += 1;
            }

            // 4. Frame Tags Chunk (0x2018)
            if !project.metadata.tags.is_empty() {
                let mut tags_chunk = Vec::new();
                let num_tags = project.metadata.tags.len().min(u16::MAX as usize) as u16;
                tags_chunk.extend_from_slice(&num_tags.to_le_bytes());
                tags_chunk.extend_from_slice(&[0u8; 8]); // Reserved
                for tag in project.metadata.tags.iter().take(num_tags as usize) {
                    let max_f = (frame_count as usize).saturating_sub(1).min(u16::MAX as usize);
                    let from = tag.start_frame.min(max_f) as u16;
                    let to = tag.end_frame.min(max_f).max(from as usize) as u16;
                    let dir_byte: u8 = match tag.direction {
                        crate::model::frame::TagDirection::Forward => 0,
                        crate::model::frame::TagDirection::Reverse => 1,
                        crate::model::frame::TagDirection::PingPong => 2,
                    };
                    tags_chunk.extend_from_slice(&from.to_le_bytes());
                    tags_chunk.extend_from_slice(&to.to_le_bytes());
                    tags_chunk.push(dir_byte);
                    tags_chunk.extend_from_slice(&0u16.to_le_bytes()); // Repeat = 0 (infinite)
                    tags_chunk.extend_from_slice(&[0u8; 6]); // Reserved
                    tags_chunk.push(tag.color[0]);
                    tags_chunk.push(tag.color[1]);
                    tags_chunk.push(tag.color[2]);
                    tags_chunk.push(0); // Extra byte
                    write_ase_string(&mut tags_chunk, &tag.name);
                }
                write_ase_chunk(&mut chunks_buf, 0x2018, &tags_chunk);
                chunk_count += 1;
            }

            // 5. Slice Chunks (0x2022): Origin + Per-Frame Action Points
            {
                let mut origin_slice = Vec::new();
                origin_slice.extend_from_slice(&1u32.to_le_bytes()); // 1 key starting at frame 0
                origin_slice.extend_from_slice(&2u32.to_le_bytes()); // Flags = 2 (has pivot information)
                origin_slice.extend_from_slice(&0u32.to_le_bytes()); // Reserved
                write_ase_string(&mut origin_slice, "origin");
                // Key 0
                origin_slice.extend_from_slice(&0u32.to_le_bytes()); // Frame 0
                origin_slice.extend_from_slice(&project.metadata.pivot.origin_x.to_le_bytes());
                origin_slice.extend_from_slice(&project.metadata.pivot.origin_y.to_le_bytes());
                origin_slice.extend_from_slice(&1u32.to_le_bytes()); // Width = 1
                origin_slice.extend_from_slice(&1u32.to_le_bytes()); // Height = 1
                origin_slice.extend_from_slice(&0i32.to_le_bytes()); // Pivot X relative to slice
                origin_slice.extend_from_slice(&0i32.to_le_bytes()); // Pivot Y relative to slice
                write_ase_chunk(&mut chunks_buf, 0x2022, &origin_slice);
                chunk_count += 1;
            }

            for (ap_idx, ap) in project.metadata.pivot.action_points.iter().enumerate() {
                let mut slice_chunk = Vec::new();
                slice_chunk.extend_from_slice(&(frame_count as u32).to_le_bytes()); // Keys for every frame
                slice_chunk.extend_from_slice(&2u32.to_le_bytes()); // Flags = 2 (has pivot information)
                slice_chunk.extend_from_slice(&0u32.to_le_bytes()); // Reserved
                write_ase_string(&mut slice_chunk, &ap.name);

                for k_frame in 0..(frame_count as usize) {
                    let (ax, ay) = project
                        .get_frame_action_point(k_frame, ap_idx)
                        .unwrap_or((ap.x, ap.y));
                    slice_chunk.extend_from_slice(&(k_frame as u32).to_le_bytes());
                    slice_chunk.extend_from_slice(&ax.to_le_bytes());
                    slice_chunk.extend_from_slice(&ay.to_le_bytes());
                    slice_chunk.extend_from_slice(&1u32.to_le_bytes()); // Width = 1
                    slice_chunk.extend_from_slice(&1u32.to_le_bytes()); // Height = 1
                    slice_chunk.extend_from_slice(&0i32.to_le_bytes()); // Pivot X = 0
                    slice_chunk.extend_from_slice(&0i32.to_le_bytes()); // Pivot Y = 0
                }
                write_ase_chunk(&mut chunks_buf, 0x2022, &slice_chunk);
                chunk_count += 1;
            }
        }

        // 6. Cel Chunks (0x2005) for each non-group layer on this frame
        for (l_idx, layer) in ase_layers.iter().enumerate() {
            if layer.is_group {
                continue;
            }
            if let Some(frame_img) = layer.frames.get(f_idx) {
                let cel_opacity = layer.cel_opacities.get(f_idx).copied().unwrap_or(255);
                let mut cel = Vec::new();
                cel.extend_from_slice(&(l_idx as u16).to_le_bytes()); // Layer index
                cel.extend_from_slice(&0i16.to_le_bytes()); // X position = 0
                cel.extend_from_slice(&0i16.to_le_bytes()); // Y position = 0
                cel.push(cel_opacity);
                cel.extend_from_slice(&2u16.to_le_bytes()); // Cel type = 2 (Compressed Image)
                cel.extend_from_slice(&0i16.to_le_bytes()); // Z-index = 0
                cel.extend_from_slice(&[0u8; 5]); // Reserved
                cel.extend_from_slice(&fw.to_le_bytes()); // Width in pixels
                cel.extend_from_slice(&fh.to_le_bytes()); // Height in pixels
                let z_data = compress_zlib(frame_img.as_raw());
                cel.extend_from_slice(&z_data);
                write_ase_chunk(&mut chunks_buf, 0x2005, &cel);
                chunk_count += 1;
            }
        }

        // Write 16-byte Frame Header + Chunks
        let frame_bytes_len = (16 + chunks_buf.len()) as u32;
        all_frames_bytes.extend_from_slice(&frame_bytes_len.to_le_bytes());
        all_frames_bytes.extend_from_slice(&0xF1FAu16.to_le_bytes()); // Magic number
        let old_chunks = chunk_count.min(0xFFFF) as u16;
        all_frames_bytes.extend_from_slice(&old_chunks.to_le_bytes());
        all_frames_bytes.extend_from_slice(&duration_ms.to_le_bytes());
        all_frames_bytes.extend_from_slice(&[0u8; 2]); // Reserved
        all_frames_bytes.extend_from_slice(&chunk_count.to_le_bytes());
        all_frames_bytes.extend_from_slice(&chunks_buf);
    }

    // Write 128-byte Aseprite File Header + All Frames
    let total_file_size = (128 + all_frames_bytes.len()) as u32;
    let mut file_bytes = Vec::with_capacity(total_file_size as usize);
    file_bytes.extend_from_slice(&total_file_size.to_le_bytes()); // 0..4: File size
    file_bytes.extend_from_slice(&0xA5E0u16.to_le_bytes()); // 4..6: Magic number (0xA5E0)
    file_bytes.extend_from_slice(&frame_count.to_le_bytes()); // 6..8: Number of frames
    file_bytes.extend_from_slice(&fw.to_le_bytes()); // 8..10: Width in pixels
    file_bytes.extend_from_slice(&fh.to_le_bytes()); // 10..12: Height in pixels
    file_bytes.extend_from_slice(&32u16.to_le_bytes()); // 12..14: Color depth = 32 bpp (RGBA)
    file_bytes.extend_from_slice(&3u32.to_le_bytes()); // 14..18: Flags = 3 (Layer + Group opacity/blend valid)
    let default_speed = (1000 / fps).clamp(1, 65535) as u16;
    file_bytes.extend_from_slice(&default_speed.to_le_bytes()); // 18..20: Speed (deprecated, ms)
    file_bytes.extend_from_slice(&0u32.to_le_bytes()); // 20..24: Set be 0
    file_bytes.extend_from_slice(&0u32.to_le_bytes()); // 24..28: Set be 0
    file_bytes.push(0); // 28: Transparent palette index
    file_bytes.extend_from_slice(&[0u8; 3]); // 29..32: Ignore
    let num_colors = project.metadata.palette.colors.len().clamp(1, 256) as u16;
    file_bytes.extend_from_slice(&num_colors.to_le_bytes()); // 32..34: Number of colors
    file_bytes.push(1); // 34: Pixel width = 1
    file_bytes.push(1); // 35: Pixel height = 1
    file_bytes.extend_from_slice(&0i16.to_le_bytes()); // 36..38: Grid X
    file_bytes.extend_from_slice(&0i16.to_le_bytes()); // 38..40: Grid Y
    file_bytes.extend_from_slice(&fw.to_le_bytes()); // 40..42: Grid width
    file_bytes.extend_from_slice(&fh.to_le_bytes()); // 42..44: Grid height
    file_bytes.extend_from_slice(&[0u8; 84]); // 44..128: For future (zeroes)
    debug_assert_eq!(file_bytes.len(), 128);

    file_bytes.extend_from_slice(&all_frames_bytes);
    file_bytes
}

fn sanitize_filename(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = cleaned.trim_matches('_');
    if trimmed.is_empty() {
        "sprite".to_string()
    } else {
        trimmed.to_string()
    }
}

fn scale_nearest_rgba(src: &RgbaImage, scale: u32, max_dim: u32) -> RgbaImage {
    let fw = src.width().max(1);
    let fh = src.height().max(1);
    let mut s = scale.clamp(1, 8);
    while s > 1 && (fw * s > max_dim || fh * s > max_dim) {
        s -= 1;
    }
    if s <= 1 && fw <= max_dim && fh <= max_dim {
        return src.clone();
    }
    let out_w = (fw * s).min(max_dim);
    let out_h = (fh * s).min(max_dim);
    let mut dst = RgbaImage::new(out_w, out_h);
    for y in 0..out_h {
        let sy = (y / s).min(fh - 1);
        for x in 0..out_w {
            let sx = (x / s).min(fw - 1);
            dst.put_pixel(x, y, *src.get_pixel(sx, sy));
        }
    }
    dst
}

/// Encodes composited animation frames `[start_frame..=end_frame]` into an Animated PNG (`APNG`).
pub fn encode_apng_bytes(
    project: &Project,
    scale: u32,
    start_frame: usize,
    end_frame: usize,
) -> Result<Vec<u8>, String> {
    let frames = project.extract_all_frames();
    if frames.is_empty() {
        return Err("No frames to export".to_string());
    }
    let max_idx = frames.len() - 1;
    let s_idx = start_frame.min(max_idx);
    let e_idx = end_frame.min(max_idx).max(s_idx);
    let count = (e_idx - s_idx + 1) as u32;
    let fps = project.metadata.fps.max(1);

    let first = scale_nearest_rgba(&frames[s_idx], scale, 4096);
    let (w, h) = first.dimensions();
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, w, h);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        if count > 1 {
            encoder.set_animated(count, 0).map_err(|e| e.to_string())?;
            encoder
                .set_dispose_op(png::DisposeOp::Background)
                .map_err(|e| e.to_string())?;
            encoder
                .set_blend_op(png::BlendOp::Source)
                .map_err(|e| e.to_string())?;
        }
        let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
        for (idx, frame) in frames.iter().enumerate().take(e_idx + 1).skip(s_idx) {
            let scaled = if idx == s_idx {
                first.clone()
            } else {
                let mut img = scale_nearest_rgba(frame, scale, 4096);
                if img.dimensions() != (w, h) {
                    img = image::imageops::resize(
                        &img,
                        w,
                        h,
                        image::imageops::FilterType::Nearest,
                    );
                }
                img
            };
            if count > 1 {
                let hold = project
                    .metadata
                    .frames
                    .get(idx)
                    .map(|f| f.hold_multiplier.max(1))
                    .unwrap_or(1);
                let delay_ms = ((hold * 1000) / fps).clamp(10, 65535) as u16;
                writer
                    .set_frame_delay(delay_ms, 1000)
                    .map_err(|e| e.to_string())?;
            }
            writer
                .write_image_data(scaled.as_raw())
                .map_err(|e| e.to_string())?;
        }
        writer.finish().map_err(|e| e.to_string())?;
    }
    Ok(out)
}

/// Encodes `img` into a PNG-compressed Windows Icon (`.ico`) or Cursor (`.cur`) container (up to 256×256).
pub fn encode_ico_or_cur_bytes(
    img: &RgbaImage,
    is_cursor: bool,
    hotspot_x: u16,
    hotspot_y: u16,
) -> Result<Vec<u8>, String> {
    let (sw, sh) = img.dimensions();
    if sw == 0 || sh == 0 {
        return Err("Cannot encode empty image as ICO/CUR".to_string());
    }
    let (fit_img, hx, hy) = if sw > 256 || sh > 256 {
        let ratio = (256.0 / sw as f32).min(256.0 / sh as f32);
        let nw = ((sw as f32 * ratio).round() as u32).clamp(1, 256);
        let nh = ((sh as f32 * ratio).round() as u32).clamp(1, 256);
        let resized = image::imageops::resize(img, nw, nh, image::imageops::FilterType::Nearest);
        let nx = ((hotspot_x as f32 * ratio).round() as u32).min(nw - 1) as u16;
        let ny = ((hotspot_y as f32 * ratio).round() as u32).min(nh - 1) as u16;
        (resized, nx, ny)
    } else {
        (
            img.clone(),
            hotspot_x.min((sw - 1) as u16),
            hotspot_y.min((sh - 1) as u16),
        )
    };

    let (fw, fh) = fit_img.dimensions();
    let png_bytes = IoManager::encode_png_bytes(&fit_img)?;
    let w_byte = if fw >= 256 { 0u8 } else { fw as u8 };
    let h_byte = if fh >= 256 { 0u8 } else { fh as u8 };
    let res_type: u16 = if is_cursor { 2 } else { 1 };
    let field_a: u16 = if is_cursor { hx } else { 1 };
    let field_b: u16 = if is_cursor { hy } else { 32 };
    let image_size = png_bytes.len() as u32;
    let image_offset: u32 = 22;

    let mut out = Vec::with_capacity(22 + png_bytes.len());
    // ICONDIR (6 bytes)
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&res_type.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    // ICONDIRENTRY (16 bytes)
    out.push(w_byte);
    out.push(h_byte);
    out.push(0); // color count
    out.push(0); // reserved
    out.extend_from_slice(&field_a.to_le_bytes());
    out.extend_from_slice(&field_b.to_le_bytes());
    out.extend_from_slice(&image_size.to_le_bytes());
    out.extend_from_slice(&image_offset.to_le_bytes());
    out.extend_from_slice(&png_bytes);
    Ok(out)
}

/// Packages `(relative_path, data)` pairs into a standard PKZIP archive.
pub fn encode_zip_archive(entries: &[(String, Vec<u8>)]) -> Result<Vec<u8>, String> {
    use flate2::{write::DeflateEncoder, Compression};
    use std::io::Write;

    if entries.len() > u16::MAX as usize {
        return Err("ZIP archive exceeds 65535 entries".to_string());
    }

    let mut out = Vec::new();
    struct CentralDirEntry {
        name_bytes: Vec<u8>,
        method: u16,
        crc: u32,
        comp_size: u32,
        uncomp_size: u32,
        local_offset: u32,
    }
    let mut cd_entries = Vec::with_capacity(entries.len());

    for (name, data) in entries {
        let norm_name = name.replace('\\', "/");
        let name_bytes = norm_name.into_bytes();
        if name_bytes.len() > u16::MAX as usize {
            return Err("ZIP entry filename exceeds 65535 bytes".to_string());
        }
        let uncomp_size = u32::try_from(data.len())
            .map_err(|_| "ZIP entry exceeds 4 GiB limit".to_string())?;
        let crc = crc32fast::hash(data);

        let lower = name.to_ascii_lowercase();
        let already_compressed = lower.ends_with(".png")
            || lower.ends_with(".apng")
            || lower.ends_with(".gif")
            || lower.ends_with(".ico")
            || lower.ends_with(".cur")
            || lower.ends_with(".zip");

        let (method, payload): (u16, std::borrow::Cow<'_, [u8]>) =
            if already_compressed || data.is_empty() {
                (0, std::borrow::Cow::Borrowed(data.as_slice()))
            } else {
                let mut enc = DeflateEncoder::new(Vec::new(), Compression::fast());
                if enc.write_all(data).is_ok() {
                    if let Ok(compressed) = enc.finish() {
                        if compressed.len() < data.len() {
                            (8, std::borrow::Cow::Owned(compressed))
                        } else {
                            (0, std::borrow::Cow::Borrowed(data.as_slice()))
                        }
                    } else {
                        (0, std::borrow::Cow::Borrowed(data.as_slice()))
                    }
                } else {
                    (0, std::borrow::Cow::Borrowed(data.as_slice()))
                }
            };

        let comp_size = u32::try_from(payload.len())
            .map_err(|_| "Compressed ZIP entry exceeds 4 GiB limit".to_string())?;
        let local_offset = u32::try_from(out.len())
            .map_err(|_| "ZIP archive exceeds 4 GiB offset limit".to_string())?;
        if (out.len() as u64)
            .saturating_add(30)
            .saturating_add(name_bytes.len() as u64)
            .saturating_add(payload.len() as u64)
            > u32::MAX as u64
        {
            return Err("ZIP archive exceeds 4 GiB ZIP32 limit".to_string());
        }

        // Local File Header (30 bytes + name)
        out.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes()); // version needed
        out.extend_from_slice(&0x0800u16.to_le_bytes()); // UTF-8 filename flag
        out.extend_from_slice(&method.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // mod time
        out.extend_from_slice(&0x5421u16.to_le_bytes()); // mod date
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&comp_size.to_le_bytes());
        out.extend_from_slice(&uncomp_size.to_le_bytes());
        out.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // extra len
        out.extend_from_slice(&name_bytes);
        out.extend_from_slice(&payload);

        cd_entries.push(CentralDirEntry {
            name_bytes,
            method,
            crc,
            comp_size,
            uncomp_size,
            local_offset,
        });
    }

    let cd_offset = u32::try_from(out.len())
        .map_err(|_| "ZIP central directory exceeds 4 GiB limit".to_string())?;
    for cd in &cd_entries {
        out.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes()); // version made by
        out.extend_from_slice(&20u16.to_le_bytes()); // version needed
        out.extend_from_slice(&0x0800u16.to_le_bytes()); // UTF-8
        out.extend_from_slice(&cd.method.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0x5421u16.to_le_bytes());
        out.extend_from_slice(&cd.crc.to_le_bytes());
        out.extend_from_slice(&cd.comp_size.to_le_bytes());
        out.extend_from_slice(&cd.uncomp_size.to_le_bytes());
        out.extend_from_slice(&(cd.name_bytes.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // extra
        out.extend_from_slice(&0u16.to_le_bytes()); // comment
        out.extend_from_slice(&0u16.to_le_bytes()); // disk start
        out.extend_from_slice(&0u16.to_le_bytes()); // internal attrs
        out.extend_from_slice(&0u32.to_le_bytes()); // external attrs
        out.extend_from_slice(&cd.local_offset.to_le_bytes());
        out.extend_from_slice(&cd.name_bytes);
    }
    let cd_size = u32::try_from(out.len().saturating_sub(cd_offset as usize))
        .map_err(|_| "ZIP central directory exceeds 4 GiB limit".to_string())?;
    let count = cd_entries.len() as u16;

    // End of Central Directory (22 bytes)
    out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&cd_size.to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes()); // comment len

    Ok(out)
}

/// Encodes all composited frames as numbered PNG files inside a `.zip` archive (`{name}_001.png`, ...).
pub fn encode_png_sequence_zip_bytes(project: &Project, scale: u32) -> Result<Vec<u8>, String> {
    let base = sanitize_filename(&project.metadata.project_name);
    let frames = project.extract_all_frames();
    let mut entries = Vec::with_capacity(frames.len());
    for (idx, f_img) in frames.iter().enumerate() {
        let scaled = scale_nearest_rgba(f_img, scale, MAX_EXPORT_ATLAS_DIM);
        let png = IoManager::encode_png_bytes(&scaled)?;
        entries.push((format!("{base}_{:03}.png", idx + 1), png));
    }
    encode_zip_archive(&entries)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BatchExportConfig {
    pub export_per_tag: bool,
    pub export_per_layer: bool,
    pub export_per_slice: bool,
    pub include_hidden_layers: bool,
    pub scale: u32,
}

impl Default for BatchExportConfig {
    fn default() -> Self {
        Self {
            export_per_tag: true,
            export_per_layer: true,
            export_per_slice: true,
            include_hidden_layers: false,
            scale: 1,
        }
    }
}

/// Encodes per-tag strips/frames, per-layer sprite sheets, and slice metadata/9-slice parts into a `.zip`.
pub fn encode_batch_export_zip_bytes(
    project: &Project,
    config: &BatchExportConfig,
    nine_slice: Option<(u32, u32, u32, u32)>,
) -> Result<Vec<u8>, String> {
    let scale = config.scale.clamp(1, 8);
    let total_frames = project.metadata.frame_count.max(1) as usize;
    let composited_frames = project.extract_all_frames();
    let mut entries: Vec<(String, Vec<u8>)> = Vec::new();

    if config.export_per_tag {
        let raw_ranges: Vec<(String, usize, usize)> = if project.metadata.tags.is_empty() {
            vec![("all".to_string(), 0, total_frames - 1)]
        } else {
            project
                .metadata
                .tags
                .iter()
                .map(|t| {
                    let s = t.start_frame.min(total_frames - 1);
                    let e = t.end_frame.min(total_frames - 1).max(s);
                    (sanitize_filename(&t.name), s, e)
                })
                .collect()
        };

        let mut used_tag_names = std::collections::HashSet::new();
        for (base_name, s_idx, e_idx) in raw_ranges {
            let mut tag_name = base_name.clone();
            let mut suffix = 2usize;
            while !used_tag_names.insert(tag_name.to_lowercase()) {
                tag_name = format!("{base_name}_{suffix}");
                suffix += 1;
            }

            let count = (e_idx - s_idx + 1) as u32;
            let first = scale_nearest_rgba(&composited_frames[s_idx], scale, MAX_EXPORT_ATLAS_DIM);
            let (cw, ch) = first.dimensions();
            let cols = (MAX_EXPORT_ATLAS_DIM / cw.max(1)).max(1).min(count.max(1));
            let rows = count.div_ceil(cols).max(1);
            let strip_w = cw.saturating_mul(cols).clamp(1, MAX_EXPORT_ATLAS_DIM);
            let strip_h = ch.saturating_mul(rows).clamp(1, MAX_EXPORT_ATLAS_DIM);
            let mut strip = RgbaImage::from_pixel(strip_w, strip_h, Rgba([0, 0, 0, 0]));
            for (offset, idx) in (s_idx..=e_idx).enumerate() {
                let scaled = scale_nearest_rgba(&composited_frames[idx], scale, MAX_EXPORT_ATLAS_DIM);
                let col = (offset as u32) % cols;
                let row = (offset as u32) / cols;
                let ox = col.saturating_mul(cw);
                let oy = row.saturating_mul(ch);
                if ox + scaled.width() <= strip.width() && oy + scaled.height() <= strip.height() {
                    image::imageops::replace(&mut strip, &scaled, ox as i64, oy as i64);
                }
                let frame_png = IoManager::encode_png_bytes(&scaled)?;
                entries.push((format!("tags/{tag_name}/{tag_name}_{:03}.png", offset + 1), frame_png));
            }
            let strip_png = IoManager::encode_png_bytes(&strip)?;
            entries.push((format!("tags/{tag_name}.png"), strip_png));
        }
    }

    if config.export_per_layer {
        let active_idx = project
            .metadata
            .active_layer
            .min(project.metadata.layers.len().saturating_sub(1));
        for (idx, layer) in project.metadata.layers.iter().enumerate() {
            if layer.is_group {
                continue;
            }
            if !config.include_hidden_layers && !project.effective_layer_visible(idx) {
                continue;
            }
            let src = if idx == active_idx {
                &project.atlas_rgba
            } else if let Some(ref img) = layer.layer_rgba {
                img
            } else {
                continue;
            };
            let scaled = scale_nearest_rgba(src, scale, MAX_EXPORT_ATLAS_DIM);
            let png = IoManager::encode_png_bytes(&scaled)?;
            let lname = sanitize_filename(&layer.name);
            entries.push((format!("layers/{:02}_{lname}.png", idx + 1), png));
        }
    }

    if config.export_per_slice {
        let (layers_json, slices_json) = build_aseprite_meta_layers_and_slices(project, scale);
        let slice_doc = serde_json::json!({
            "app": "OniAnvil",
            "version": env!("CARGO_PKG_VERSION"),
            "layers": layers_json,
            "slices": slices_json
        });
        let slice_bytes = serde_json::to_string_pretty(&slice_doc)
            .unwrap_or_default()
            .into_bytes();
        entries.push(("slices/slices.json".to_string(), slice_bytes));

        if let Some((left, right, top, bottom)) = nine_slice {
            let fw = project.metadata.frame_width.max(1);
            let fh = project.metadata.frame_height.max(1);
            if (left > 0 || right > 0 || top > 0 || bottom > 0) && left + right < fw && top + bottom < fh {
                let active_img = composited_frames
                    .get(project.active_frame.min(composited_frames.len() - 1))
                    .unwrap_or(&composited_frames[0]);
                let xs = [0, left, fw - right, fw];
                let ys = [0, top, fh - bottom, fh];
                let names = [
                    ["tl", "t", "tr"],
                    ["l", "c", "r"],
                    ["bl", "b", "br"],
                ];
                for ry in 0..3 {
                    let y0 = ys[ry];
                    let y1 = ys[ry + 1];
                    if y1 <= y0 {
                        continue;
                    }
                    for rx in 0..3 {
                        let x0 = xs[rx];
                        let x1 = xs[rx + 1];
                        if x1 <= x0 {
                            continue;
                        }
                        let pw = x1 - x0;
                        let ph = y1 - y0;
                        let mut part = RgbaImage::new(pw, ph);
                        for py in 0..ph {
                            for px in 0..pw {
                                part.put_pixel(px, py, *active_img.get_pixel(x0 + px, y0 + py));
                            }
                        }
                        let scaled_part = scale_nearest_rgba(&part, scale, MAX_EXPORT_ATLAS_DIM);
                        let png = IoManager::encode_png_bytes(&scaled_part)?;
                        entries.push((format!("slices/9slice_{}.png", names[ry][rx]), png));
                    }
                }
            }
        }
    }

    if entries.is_empty() {
        return Err("Nothing selected for batch export".to_string());
    }
    encode_zip_archive(&entries)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::metadata::ProjectMetadata;

    #[test]
    fn test_scaled_and_extruded_png_and_gif_export() {
        let meta = ProjectMetadata::new_config("exp".to_string(), 8, 8, 2, 2, None);
        let mut proj = Project::new(meta);
        proj.atlas_rgba.put_pixel(0, 0, Rgba([255, 100, 50, 255]));

        let scaled = build_scaled_and_extruded_atlas(&proj, 2, 1);
        // Each 8x8 frame scaled 2x is 16x16, plus 1px extrusion on each side = 18x18 per cell; 2x1 cells = 36x18
        assert_eq!(scaled.dimensions(), (36, 18));
        // Extruded top-left corner (0,0) must duplicate frame pixel (0,0)
        assert_eq!(*scaled.get_pixel(0, 0), Rgba([255, 100, 50, 255]));

        let gif_bytes = encode_animated_gif_bytes(&proj, 2, 0, 1).expect("encode gif");
        assert!(gif_bytes.starts_with(b"GIF"));
    }

    #[test]
    fn test_encode_sprite_sheet_json() {
        let mut meta = ProjectMetadata::new_config("hero".to_string(), 16, 16, 2, 2, None);
        meta.tags.push(crate::model::frame::FrameTag {
            name: "Walk".to_string(),
            start_frame: 0,
            end_frame: 1,
            color: [255, 0, 0, 255],
            direction: crate::model::frame::TagDirection::PingPong,
        });
        let mut proj = Project::new(meta);
        let ap_idx = proj.add_action_point("muzzle", 4, 6, [0, 255, 255, 255]);
        proj.set_frame_action_point(1, ap_idx, 10, 7);

        let json_str = encode_sprite_sheet_json(&proj, "hero.png");
        assert!(json_str.contains("\"image\": \"hero.png\""));
        assert!(json_str.contains("\"name\": \"Walk\""));
        assert!(json_str.contains("\"direction\": \"pingpong\""));
        assert!(json_str.contains("\"duration\":"));
        assert!(json_str.contains("\"frames\":"));
        assert!(json_str.contains("\"actionPoints\":"));
        assert!(json_str.contains("\"muzzle\":"));

        let parsed: serde_json::Value = serde_json::from_str(&json_str).expect("valid json");
        // Verify normalized pivot (0.0 .. 1.0) and pixel origin
        assert_eq!(parsed["frames"][0]["pivot"]["x"], 0.5);
        assert_eq!(parsed["frames"][0]["pivot"]["y"], 1.0);
        assert_eq!(parsed["frames"][0]["origin"]["x"], 8);
        assert_eq!(parsed["frames"][0]["origin"]["y"], 16);

        let f0_muzzle = &parsed["frames"][0]["actionPoints"]["muzzle"];
        let f1_muzzle = &parsed["frames"][1]["actionPoints"]["muzzle"];
        assert_eq!(f0_muzzle["x"], 4);
        assert_eq!(f0_muzzle["y"], 6);
        assert_eq!(f1_muzzle["x"], 10);
        assert_eq!(f1_muzzle["y"], 7);

        // Verify Aseprite-standard meta.layers and meta.slices
        assert_eq!(parsed["meta"]["layers"][0]["name"], "Layer 1");
        assert_eq!(parsed["meta"]["layers"][0]["opacity"], 255);
        assert_eq!(parsed["meta"]["layers"][0]["blendMode"], "normal");

        let slices = parsed["meta"]["slices"].as_array().expect("slices array");
        assert_eq!(slices.len(), 2); // "origin" + "muzzle"
        assert_eq!(slices[0]["name"], "origin");
        assert_eq!(slices[1]["name"], "muzzle");
        assert_eq!(slices[1]["color"], "#00ffffff");
        assert_eq!(slices[1]["keys"][0]["frame"], 0);
        assert_eq!(slices[1]["keys"][0]["bounds"]["x"], 4);
        assert_eq!(slices[1]["keys"][0]["bounds"]["y"], 6);
        assert_eq!(slices[1]["keys"][1]["frame"], 1);
        assert_eq!(slices[1]["keys"][1]["bounds"]["x"], 10);
        assert_eq!(slices[1]["keys"][1]["bounds"]["y"], 7);
    }

    #[test]
    fn test_encode_godot_sprite_frames_tres() {
        let mut meta = ProjectMetadata::new_config("hero".to_string(), 16, 16, 3, 3, None);
        meta.tags = vec![crate::model::frame::FrameTag {
            name: "Run".to_string(),
            start_frame: 0,
            end_frame: 2,
            color: [255, 0, 0, 255],
            direction: crate::model::frame::TagDirection::PingPong,
        }];
        let mut proj = Project::new(meta);
        let ap_idx = proj.add_action_point("hand", 5, 6, [0, 220, 255, 255]);
        proj.set_frame_action_point(1, ap_idx, 9, 8);

        let tres = encode_godot_sprite_frames_tres(&proj, "res://hero.png");
        assert!(tres.starts_with("[gd_resource type=\"SpriteFrames\" load_steps=5 format=3]"));
        assert!(tres.contains("[ext_resource type=\"Texture2D\" path=\"res://hero.png\" id=\"1_atlas\"]"));
        assert!(tres.contains("region = Rect2(16, 0, 16, 16)"));
        assert!(tres.contains("\"hand\": Vector2i(9, 8)"));
        assert!(tres.contains("\"name\": &\"Run\""));
        // Ping-pong of 0..=2 expands to 0, 1, 2, 1 (4 frame references)
        assert_eq!(tres.matches("SubResource(\"AtlasTexture_f1\")").count(), 2);
    }

    #[test]
    fn test_encode_aseprite_binary_format() {
        let meta = ProjectMetadata::new_config("knight".to_string(), 8, 8, 2, 2, None);
        let mut proj = Project::new(meta);
        proj.atlas_rgba.put_pixel(0, 0, Rgba([255, 64, 32, 255]));
        let ap_idx = proj.add_action_point("sword_tip", 7, 3, [255, 255, 0, 255]);
        proj.set_frame_action_point(1, ap_idx, 6, 2);

        let bytes = encode_aseprite_bytes(&proj);
        assert!(bytes.len() > 128);

        // Verify 128-byte header
        let total_size = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        assert_eq!(total_size as usize, bytes.len());
        let magic = u16::from_le_bytes([bytes[4], bytes[5]]);
        assert_eq!(magic, 0xA5E0);
        let frames = u16::from_le_bytes([bytes[6], bytes[7]]);
        assert_eq!(frames, 2);
        let width = u16::from_le_bytes([bytes[8], bytes[9]]);
        let height = u16::from_le_bytes([bytes[10], bytes[11]]);
        assert_eq!((width, height), (8, 8));
        let depth = u16::from_le_bytes([bytes[12], bytes[13]]);
        assert_eq!(depth, 32);

        // Verify Frame 0 header magic (0xF1FA) at offset 128
        let frame0_magic = u16::from_le_bytes([bytes[132], bytes[133]]);
        assert_eq!(frame0_magic, 0xF1FA);
    }

    #[test]
    fn test_encode_godot_tres_escapes_strings_and_formats_floats() {
        let mut meta = ProjectMetadata::new_config("hero".to_string(), 16, 16, 1, 1, None);
        meta.fps = 12;
        meta.tags = vec![crate::model::frame::FrameTag {
            name: "Run\\Fast\n\"Tag\"".to_string(),
            start_frame: 0,
            end_frame: 0,
            color: [255, 0, 0, 255],
            direction: crate::model::frame::TagDirection::Forward,
        }];
        let mut proj = Project::new(meta);
        proj.add_action_point("tip\\a\"b", 4, 5, [255, 0, 0, 255]);

        let tres = encode_godot_sprite_frames_tres(&proj, "res://dir\\hero\"1.png");
        assert!(tres.contains("path=\"res://dir\\\\hero\\\"1.png\""));
        assert!(tres.contains("\"tip\\\\a\\\"b\": Vector2i(4, 5)"));
        assert!(tres.contains("\"name\": &\"Run\\\\Fast\\n\\\"Tag\\\"\""));
        assert!(tres.contains("\"duration\": 1.0,"));
        assert!(tres.contains("\"speed\": 12.0"));
    }

    #[test]
    fn test_encode_animated_gif_clamps_scaled_width_without_panic() {
        let meta = ProjectMetadata::new_config("wide".to_string(), 512, 4, 1, 1, None);
        let mut proj = Project::new(meta);
        proj.atlas_rgba.put_pixel(0, 0, Rgba([255, 0, 0, 255]));
        proj.atlas_rgba.put_pixel(511, 3, Rgba([0, 255, 0, 255]));

        // 512 * 10 = 5120 > 4096 max GIF dimension: must clamp cleanly without scanline wrap
        let gif_bytes = encode_animated_gif_bytes(&proj, 10, 0, 0).expect("clamped gif encode");
        assert!(gif_bytes.starts_with(b"GIF"));
    }

    #[test]
    fn test_encode_apng_valid_chunks_and_delays() {
        let meta = ProjectMetadata::new_config("apng".to_string(), 4, 4, 2, 2, None);
        let mut proj = Project::new(meta);
        proj.atlas_rgba.put_pixel(0, 0, Rgba([255, 0, 0, 255]));
        proj.atlas_rgba.put_pixel(4, 0, Rgba([0, 255, 0, 255]));
        let bytes = encode_apng_bytes(&proj, 2, 0, 1).expect("apng encode");
        assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"));
        assert!(bytes.windows(4).any(|w| w == b"acTL"));
        assert!(bytes.windows(4).any(|w| w == b"fcTL"));
        assert!(bytes.windows(4).any(|w| w == b"fdAT"));
    }

    #[test]
    fn test_encode_ico_and_cur_headers_and_hotspot() {
        let img = RgbaImage::from_pixel(16, 16, Rgba([10, 200, 100, 255]));
        let ico = encode_ico_or_cur_bytes(&img, false, 0, 0).expect("ico");
        assert_eq!(u16::from_le_bytes([ico[2], ico[3]]), 1);
        assert_eq!(ico[6], 16);
        assert_eq!(ico[7], 16);

        let cur = encode_ico_or_cur_bytes(&img, true, 5, 9).expect("cur");
        assert_eq!(u16::from_le_bytes([cur[2], cur[3]]), 2);
        assert_eq!(u16::from_le_bytes([cur[10], cur[11]]), 5);
        assert_eq!(u16::from_le_bytes([cur[12], cur[13]]), 9);
    }

    #[test]
    fn test_encode_zip_png_sequence_and_batch_export() {
        let mut meta = ProjectMetadata::new_config("hero".to_string(), 8, 8, 2, 2, None);
        meta.tags = vec![crate::model::frame::FrameTag {
            name: "idle".to_string(),
            start_frame: 0,
            end_frame: 1,
            color: [255, 0, 0, 255],
            direction: crate::model::frame::TagDirection::Forward,
        }];
        let mut proj = Project::new(meta);
        proj.atlas_rgba.put_pixel(3, 3, Rgba([255, 255, 0, 255]));

        let seq_zip = encode_png_sequence_zip_bytes(&proj, 1).expect("png seq zip");
        assert!(seq_zip.starts_with(b"PK\x03\x04"));
        assert!(seq_zip.windows(b"hero_001.png".len()).any(|w| w == b"hero_001.png"));
        assert!(seq_zip.windows(b"hero_002.png".len()).any(|w| w == b"hero_002.png"));

        let batch_zip = encode_batch_export_zip_bytes(
            &proj,
            &BatchExportConfig::default(),
            Some((2, 2, 2, 2)),
        )
        .expect("batch zip");
        assert!(batch_zip.starts_with(b"PK\x03\x04"));
        assert!(batch_zip.windows(b"tags/idle.png".len()).any(|w| w == b"tags/idle.png"));
        assert!(batch_zip.windows(b"slices/slices.json".len()).any(|w| w == b"slices/slices.json"));
        assert!(batch_zip.windows(b"slices/9slice_c.png".len()).any(|w| w == b"slices/9slice_c.png"));
    }

    #[test]
    fn test_gif_disposal_and_unicode_duplicate_batch_tags() {
        let mut meta = ProjectMetadata::new_config("Персонаж".to_string(), 8, 8, 2, 2, None);
        meta.tags = vec![
            crate::model::frame::FrameTag {
                name: "Idle".to_string(),
                start_frame: 0,
                end_frame: 0,
                color: [255, 0, 0, 255],
                direction: crate::model::frame::TagDirection::Forward,
            },
            crate::model::frame::FrameTag {
                name: "idle".to_string(),
                start_frame: 1,
                end_frame: 1,
                color: [0, 255, 0, 255],
                direction: crate::model::frame::TagDirection::Forward,
            },
            crate::model::frame::FrameTag {
                name: "Бег".to_string(),
                start_frame: 0,
                end_frame: 1,
                color: [0, 0, 255, 255],
                direction: crate::model::frame::TagDirection::Forward,
            },
        ];
        let mut proj = Project::new(meta);
        proj.atlas_rgba.put_pixel(1, 1, Rgba([255, 0, 0, 255]));
        proj.atlas_rgba.put_pixel(9, 1, Rgba([0, 255, 0, 255]));

        let gif = encode_animated_gif_bytes(&proj, 0, 1, 1024).expect("gif");
        // Packed byte at GCE must have disposal method 2 ((packed & 0x1C) == 0x08).
        let gce_pos = gif
            .windows(3)
            .position(|w| w == [0x21, 0xF9, 0x04])
            .expect("GCE block");
        assert_eq!(gif[gce_pos + 3] & 0x1C, 0x08);

        let batch_zip = encode_batch_export_zip_bytes(
            &proj,
            &BatchExportConfig::default(),
            None,
        )
        .expect("batch zip");
        assert!(batch_zip.windows(b"tags/Idle.png".len()).any(|w| w == b"tags/Idle.png"));
        assert!(batch_zip.windows(b"tags/idle_2.png".len()).any(|w| w == b"tags/idle_2.png"));
        let non_ascii_tag = "tags/Бег.png".as_bytes();
        assert!(batch_zip.windows(non_ascii_tag.len()).any(|w| w == non_ascii_tag));
    }
}
