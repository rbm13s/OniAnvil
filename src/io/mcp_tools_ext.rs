#[cfg(not(target_arch = "wasm32"))]
use crate::io::export::{
    encode_animated_gif_bytes, encode_apng_bytes, encode_aseprite_bytes,
    encode_godot_sprite_frames_tres, encode_scaled_png_bytes, encode_sprite_sheet_json,
};
use crate::io::mcp_server::{parse_hex_rgba, McpToolCall};
use crate::io::storage::IoManager;
use crate::model::frame::{ActionPoint, BlendMode};
use crate::model::inbetween::{generate_inbetween_sequence, FlowDirection, InbetweenAlgorithm};
use crate::model::palette::{remap_pixels_to_palette, PaletteDitherMode, PREDEFINED_PALETTES};
use crate::model::proc_anim::{
    apply_afterimage_trail, apply_ground_shadow, generate_breathing_frames,
    generate_hit_effect_frames,
};
use crate::model::project::Project;
use crate::tools::fill::{
    adjust_hsv_in_region, flood_fill_region, generate_outline_in_region, replace_color_in_region,
    OutlineCornerStyle, OutlinePlacement,
};
use crate::tools::filters::{apply_despeckle_in_region, apply_posterize_in_region};
use crate::tools::shapes::rasterize_ellipse;
use crate::tools::stroke::{bresenham_line, filter_pixel_perfect};
use base64::Engine as _;
use image::{Rgba, RgbaImage};
use serde_json::{json, Value};
use std::collections::HashMap;

/// Returns JSON schemas for all extended MCP tools.
#[cfg(any(not(target_arch = "wasm32"), test))]
pub fn extended_mcp_tools_manifest() -> Vec<Value> {
    vec![
        json!({
            "name": "render_frame_png",
            "description": "Render a composited animation frame as a PNG image (returned as MCP image content) so multimodal AI agents can visually inspect their sprite.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "frame": { "type": "integer", "minimum": 0 },
                    "scale": { "type": "integer", "minimum": 1, "maximum": 16 },
                    "checkerboard": { "type": "boolean" }
                }
            }
        }),
        json!({
            "name": "render_spritesheet_png",
            "description": "Render all frames side-by-side as a horizontal PNG strip (returned as MCP image content) for visual inspection of the entire animation loop.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "scale": { "type": "integer", "minimum": 1, "maximum": 8 },
                    "checkerboard": { "type": "boolean" }
                }
            }
        }),
        json!({
            "name": "draw_pixel_grid",
            "description": "Draw an entire sprite or region from a compact ASCII row grid and character->#HEX color map ('.' and ' ' are transparent; undoable).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "frame": { "type": "integer", "minimum": 0 },
                    "grid": { "type": "array", "items": { "type": "string" } },
                    "palette": { "type": "object", "additionalProperties": { "type": "string" } },
                    "offset_x": { "type": "integer" },
                    "offset_y": { "type": "integer" },
                    "clear_first": { "type": "boolean" }
                },
                "required": ["grid", "palette"]
            }
        }),
        json!({
            "name": "draw_line",
            "description": "Draw a Bresenham pixel line (optionally pixel-perfect) on the active layer (undoable).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "frame": { "type": "integer", "minimum": 0 },
                    "x0": { "type": "integer" },
                    "y0": { "type": "integer" },
                    "x1": { "type": "integer" },
                    "y1": { "type": "integer" },
                    "color": { "type": "string" },
                    "pixel_perfect": { "type": "boolean" }
                },
                "required": ["x0", "y0", "x1", "y1", "color"]
            }
        }),
        json!({
            "name": "draw_ellipse",
            "description": "Draw a filled or outlined pixel ellipse on the active layer (undoable).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "frame": { "type": "integer", "minimum": 0 },
                    "x": { "type": "integer" },
                    "y": { "type": "integer" },
                    "w": { "type": "integer", "minimum": 1 },
                    "h": { "type": "integer", "minimum": 1 },
                    "color": { "type": "string" },
                    "filled": { "type": "boolean" }
                },
                "required": ["x", "y", "w", "h", "color"]
            }
        }),
        json!({
            "name": "flood_fill",
            "description": "Flood-fill a contiguous region on the active layer starting at (x, y) (undoable).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "frame": { "type": "integer", "minimum": 0 },
                    "x": { "type": "integer" },
                    "y": { "type": "integer" },
                    "color": { "type": "string" },
                    "tolerance": { "type": "integer", "minimum": 0, "maximum": 255 }
                },
                "required": ["x", "y", "color"]
            }
        }),
        json!({
            "name": "duplicate_frame",
            "description": "Duplicate an existing frame (inserting the copy right after it; undoable).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "frame": { "type": "integer", "minimum": 0 }
                }
            }
        }),
        json!({
            "name": "copy_frame",
            "description": "Copy all pixels of the active layer from src_frame into dst_frame (undoable).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "src_frame": { "type": "integer", "minimum": 0 },
                    "dst_frame": { "type": "integer", "minimum": 0 }
                },
                "required": ["src_frame", "dst_frame"]
            }
        }),
        json!({
            "name": "flip_frame",
            "description": "Flip the active layer pixels of a frame horizontally and/or vertically (undoable).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "frame": { "type": "integer", "minimum": 0 },
                    "horizontal": { "type": "boolean" },
                    "vertical": { "type": "boolean" }
                }
            }
        }),
        json!({
            "name": "shift_frame",
            "description": "Shift the active layer pixels of a frame by (dx, dy), optionally wrapping around edges (undoable).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "frame": { "type": "integer", "minimum": 0 },
                    "dx": { "type": "integer" },
                    "dy": { "type": "integer" },
                    "wrap": { "type": "boolean" }
                },
                "required": ["dx", "dy"]
            }
        }),
        json!({
            "name": "delete_layer",
            "description": "Delete a layer by 0-based index (requires at least 2 layers; undoable).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "index": { "type": "integer", "minimum": 0 }
                },
                "required": ["index"]
            }
        }),
        json!({
            "name": "rename_layer",
            "description": "Rename a layer by 0-based index (undoable).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "index": { "type": "integer", "minimum": 0 },
                    "name": { "type": "string" }
                },
                "required": ["index", "name"]
            }
        }),
        json!({
            "name": "set_layer_props",
            "description": "Update layer visibility, opacity (0..1), blend_mode (Normal, Multiply, Screen, Overlay, etc.), or clipping_mask (undoable).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "index": { "type": "integer", "minimum": 0 },
                    "visible": { "type": "boolean" },
                    "opacity": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                    "blend_mode": { "type": "string" },
                    "clipping_mask": { "type": "boolean" }
                },
                "required": ["index"]
            }
        }),
        json!({
            "name": "move_layer",
            "description": "Move a layer up or down in the layer stack (undoable).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "index": { "type": "integer", "minimum": 0 },
                    "direction": { "type": "string", "enum": ["up", "down"] }
                },
                "required": ["index", "direction"]
            }
        }),
        json!({
            "name": "merge_layer_down",
            "description": "Merge a layer into the layer directly below it (undoable).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "index": { "type": "integer", "minimum": 0 }
                },
                "required": ["index"]
            }
        }),
        json!({
            "name": "list_palettes",
            "description": "List all built-in retro pixel art palettes available in OniAnvil (DawnBringer 32, PICO-8, Endesga 32, Game Boy, etc.).",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        }),
        json!({
            "name": "apply_builtin_palette",
            "description": "Load a built-in palette by name (case-insensitive substring match) and optionally remap existing pixels to it (undoable).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "name": { "type": "string" },
                    "remap_pixels": { "type": "boolean" }
                },
                "required": ["name"]
            }
        }),
        json!({
            "name": "apply_filter",
            "description": "Apply a pixel filter to a frame on the active layer: outline, replace_color, adjust_hsv, posterize, or despeckle (undoable).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "filter": { "type": "string", "enum": ["outline", "replace_color", "adjust_hsv", "posterize", "despeckle"] },
                    "frame": { "type": "integer", "minimum": 0 },
                    "color": { "type": "string" },
                    "thickness": { "type": "integer", "minimum": 1, "maximum": 4 },
                    "from_color": { "type": "string" },
                    "to_color": { "type": "string" },
                    "hue": { "type": "number" },
                    "saturation": { "type": "number" },
                    "value": { "type": "number" },
                    "contrast": { "type": "number" },
                    "levels": { "type": "integer", "minimum": 2, "maximum": 32 },
                    "threshold": { "type": "integer", "minimum": 0, "maximum": 255 }
                },
                "required": ["filter"]
            }
        }),
        json!({
            "name": "run_proc_anim",
            "description": "Run a procedural animation generator on the active project: breathing (Auto-Idle), hit (Hit Flash + Shake), afterimage (motion trail), or shadow (ground shadow) (undoable).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "kind": { "type": "string", "enum": ["breathing", "hit", "afterimage", "shadow"] },
                    "frame": { "type": "integer", "minimum": 0 },
                    "frames": { "type": "integer", "minimum": 2, "maximum": 32 },
                    "color": { "type": "string" },
                    "amplitude": { "type": "integer", "minimum": 1, "maximum": 8 },
                    "trail_count": { "type": "integer", "minimum": 1, "maximum": 6 },
                    "y_offset": { "type": "integer" }
                },
                "required": ["kind"]
            }
        }),
        json!({
            "name": "generate_inbetween",
            "description": "Generate smooth interpolated in-between frames between start_frame and end_frame using pixel_flow, coherent, dither, or dissolve (undoable).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "start_frame": { "type": "integer", "minimum": 0 },
                    "end_frame": { "type": "integer", "minimum": 0 },
                    "count": { "type": "integer", "minimum": 1, "maximum": 16 },
                    "method": { "type": "string", "enum": ["pixel_flow", "coherent", "dither", "dissolve"] }
                },
                "required": ["start_frame", "end_frame", "count"]
            }
        }),
        json!({
            "name": "set_pivot",
            "description": "Set the sprite pivot/origin point (origin_x, origin_y) and optional gizmo visibility (undoable).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "origin_x": { "type": "integer" },
                    "origin_y": { "type": "integer" },
                    "show_gizmos": { "type": "boolean" }
                },
                "required": ["origin_x", "origin_y"]
            }
        }),
        json!({
            "name": "set_action_point",
            "description": "Create or update a named gameplay action point (e.g. muzzle, sword_tip, hitbox) (undoable).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "name": { "type": "string" },
                    "x": { "type": "integer" },
                    "y": { "type": "integer" },
                    "color": { "type": "string" }
                },
                "required": ["name", "x", "y"]
            }
        }),
        json!({
            "name": "export_asset",
            "description": "Export the active project to disk in png, gif, apng, aseprite, json, or godot_tres format (desktop only).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "format": { "type": "string", "enum": ["png", "gif", "apng", "aseprite", "json", "godot_tres"] },
                    "path": { "type": "string" },
                    "scale": { "type": "integer", "minimum": 1, "maximum": 16 }
                },
                "required": ["format", "path"]
            }
        }),
        json!({
            "name": "undo",
            "description": "Undo the last project modification in the active OniAnvil document.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        }),
        json!({
            "name": "redo",
            "description": "Redo the last undone modification in the active OniAnvil document.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        }),
    ]
}

fn resolve_frame_idx(project: &Project, args: &Value, key: &str) -> Result<usize, String> {
    let idx = args
        .get(key)
        .and_then(|v| v.as_u64())
        .map(|v| v as usize)
        .unwrap_or(project.active_frame);
    if idx >= project.metadata.frame_count as usize {
        return Err(format!(
            "Frame index {idx} out of range (0..{})",
            project.metadata.frame_count
        ));
    }
    Ok(idx)
}

fn upscale_with_checkerboard(src: &RgbaImage, scale: u32, checkerboard: bool) -> RgbaImage {
    let s = scale.clamp(1, 16);
    let w = src.width();
    let h = src.height();
    let mut out = RgbaImage::new(w * s, h * s);
    for y in 0..h {
        for x in 0..w {
            let px = src.get_pixel(x, y).0;
            let final_px = if checkerboard && px[3] < 255 {
                let bg = if ((x / 4) + (y / 4)).is_multiple_of(2) {
                    [208u8, 208, 214, 255]
                } else {
                    [176u8, 176, 184, 255]
                };
                let a = px[3] as f32 / 255.0;
                [
                    (px[0] as f32 * a + bg[0] as f32 * (1.0 - a)).round() as u8,
                    (px[1] as f32 * a + bg[1] as f32 * (1.0 - a)).round() as u8,
                    (px[2] as f32 * a + bg[2] as f32 * (1.0 - a)).round() as u8,
                    255,
                ]
            } else {
                px
            };
            for dy in 0..s {
                for dx in 0..s {
                    out.put_pixel(x * s + dx, y * s + dy, Rgba(final_px));
                }
            }
        }
    }
    out
}

fn parse_blend_mode(s: &str) -> Result<BlendMode, String> {
    match s.trim().to_ascii_lowercase().as_str() {
        "normal" => Ok(BlendMode::Normal),
        "multiply" => Ok(BlendMode::Multiply),
        "screen" => Ok(BlendMode::Screen),
        "overlay" => Ok(BlendMode::Overlay),
        "darken" => Ok(BlendMode::Darken),
        "lighten" => Ok(BlendMode::Lighten),
        "dodge" => Ok(BlendMode::Dodge),
        "burn" => Ok(BlendMode::Burn),
        "hardlight" | "hard_light" => Ok(BlendMode::HardLight),
        "softlight" | "soft_light" => Ok(BlendMode::SoftLight),
        "difference" => Ok(BlendMode::Difference),
        "exclusion" => Ok(BlendMode::Exclusion),
        "hue" => Ok(BlendMode::Hue),
        "saturation" => Ok(BlendMode::Saturation),
        "color" => Ok(BlendMode::Color),
        "luminosity" => Ok(BlendMode::Luminosity),
        other => Err(format!("Unknown blend_mode '{other}'")),
    }
}

fn blit_frame_into_active_layer(project: &mut Project, frame_idx: usize, src: &RgbaImage) {
    let (ox, oy) = project.metadata.frame_origin(frame_idx);
    let fw = project.metadata.frame_width.min(src.width());
    let fh = project.metadata.frame_height.min(src.height());
    for y in 0..fh {
        for x in 0..fw {
            let ax = ox + x;
            let ay = oy + y;
            if ax < project.atlas_rgba.width() && ay < project.atlas_rgba.height() {
                project.atlas_rgba.put_pixel(ax, ay, *src.get_pixel(x, y));
            }
        }
    }
}

/// Executes extended MCP tools. Returns `Some(Result<(Value, bool), String>)` if handled,
/// or `None` if `call.name` is not an extended tool.
pub fn try_execute_extended_mcp_tool(
    project: &mut Project,
    call: &McpToolCall,
) -> Option<Result<(Value, bool), String>> {
    let res = match call.name.as_str() {
        "render_frame_png" => exec_render_frame_png(project, &call.arguments),
        "render_spritesheet_png" => exec_render_spritesheet_png(project, &call.arguments),
        "draw_pixel_grid" => exec_draw_pixel_grid(project, &call.arguments),
        "draw_line" => exec_draw_line(project, &call.arguments),
        "draw_ellipse" => exec_draw_ellipse(project, &call.arguments),
        "flood_fill" => exec_flood_fill(project, &call.arguments),
        "duplicate_frame" => exec_duplicate_frame(project, &call.arguments),
        "copy_frame" => exec_copy_frame(project, &call.arguments),
        "flip_frame" => exec_flip_frame(project, &call.arguments),
        "shift_frame" => exec_shift_frame(project, &call.arguments),
        "delete_layer" => exec_delete_layer(project, &call.arguments),
        "rename_layer" => exec_rename_layer(project, &call.arguments),
        "set_layer_props" => exec_set_layer_props(project, &call.arguments),
        "move_layer" => exec_move_layer(project, &call.arguments),
        "merge_layer_down" => exec_merge_layer_down(project, &call.arguments),
        "list_palettes" => exec_list_palettes(),
        "apply_builtin_palette" => exec_apply_builtin_palette(project, &call.arguments),
        "apply_filter" => exec_apply_filter(project, &call.arguments),
        "run_proc_anim" => exec_run_proc_anim(project, &call.arguments),
        "generate_inbetween" => exec_generate_inbetween(project, &call.arguments),
        "set_pivot" => exec_set_pivot(project, &call.arguments),
        "set_action_point" => exec_set_action_point(project, &call.arguments),
        "export_asset" => exec_export_asset(project, &call.arguments),
        _ => return None,
    };
    Some(res)
}

fn exec_render_frame_png(project: &Project, args: &Value) -> Result<(Value, bool), String> {
    let frame_idx = resolve_frame_idx(project, args, "frame")?;
    let scale = args
        .get("scale")
        .and_then(|v| v.as_u64())
        .unwrap_or(4)
        .clamp(1, 16) as u32;
    let checkerboard = args
        .get("checkerboard")
        .and_then(|v| v.as_bool())
        .unwrap_or(true);

    let frames = project.extract_all_frames();
    let frame_img = frames
        .get(frame_idx)
        .ok_or_else(|| format!("Frame {frame_idx} unavailable"))?;
    let rendered = upscale_with_checkerboard(frame_img, scale, checkerboard);
    let png_bytes = IoManager::encode_png_bytes(&rendered)?;
    let b64 = base64::engine::general_purpose::STANDARD.encode(&png_bytes);

    Ok((
        json!({
            "frame": frame_idx,
            "width": rendered.width(),
            "height": rendered.height(),
            "scale": scale,
            "__mcp_image_base64": b64,
            "__mcp_image_mime": "image/png"
        }),
        false,
    ))
}

fn exec_render_spritesheet_png(project: &Project, args: &Value) -> Result<(Value, bool), String> {
    let scale = args
        .get("scale")
        .and_then(|v| v.as_u64())
        .unwrap_or(4)
        .clamp(1, 8) as u32;
    let checkerboard = args
        .get("checkerboard")
        .and_then(|v| v.as_bool())
        .unwrap_or(true);

    let frames = project.extract_all_frames();
    if frames.is_empty() {
        return Err("No frames to render".to_string());
    }
    let fw = project.metadata.frame_width.max(1) * scale;
    let fh = project.metadata.frame_height.max(1) * scale;
    let gap = scale.max(1);
    let total_w = fw * (frames.len() as u32) + gap * (frames.len().saturating_sub(1) as u32);
    let mut strip = RgbaImage::from_pixel(total_w, fh, Rgba([48, 48, 58, 255]));

    for (i, frame_img) in frames.iter().enumerate() {
        let up = upscale_with_checkerboard(frame_img, scale, checkerboard);
        let ox = (i as u32) * (fw + gap);
        for y in 0..up.height().min(fh) {
            for x in 0..up.width().min(fw) {
                strip.put_pixel(ox + x, y, *up.get_pixel(x, y));
            }
        }
    }

    let png_bytes = IoManager::encode_png_bytes(&strip)?;
    let b64 = base64::engine::general_purpose::STANDARD.encode(&png_bytes);

    Ok((
        json!({
            "frame_count": frames.len(),
            "width": strip.width(),
            "height": strip.height(),
            "scale": scale,
            "__mcp_image_base64": b64,
            "__mcp_image_mime": "image/png"
        }),
        false,
    ))
}

fn exec_draw_pixel_grid(project: &mut Project, args: &Value) -> Result<(Value, bool), String> {
    let frame_idx = resolve_frame_idx(project, args, "frame")?;
    let grid = args
        .get("grid")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "Missing 'grid' string array".to_string())?;
    let pal_obj = args
        .get("palette")
        .and_then(|v| v.as_object())
        .ok_or_else(|| "Missing 'palette' map".to_string())?;

    let mut color_map: HashMap<char, [u8; 4]> = HashMap::new();
    for (k, v) in pal_obj {
        let ch = k
            .chars()
            .next()
            .ok_or_else(|| "Palette key cannot be empty".to_string())?;
        let hex = v
            .as_str()
            .ok_or_else(|| format!("Palette color for '{k}' must be a hex string"))?;
        color_map.insert(ch, parse_hex_rgba(hex)?);
    }

    let offset_x = args.get("offset_x").and_then(|v| v.as_i64()).unwrap_or(0);
    let offset_y = args.get("offset_y").and_then(|v| v.as_i64()).unwrap_or(0);
    let clear_first = args
        .get("clear_first")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);

    let (ox, oy) = project.metadata.frame_origin(frame_idx);
    let fw = project.metadata.frame_width;
    let fh = project.metadata.frame_height;

    if clear_first {
        for y in 0..fh {
            for x in 0..fw {
                let ax = ox + x;
                let ay = oy + y;
                if ax < project.atlas_rgba.width() && ay < project.atlas_rgba.height() {
                    project.atlas_rgba.put_pixel(ax, ay, Rgba([0, 0, 0, 0]));
                }
            }
        }
    }

    let mut written = 0usize;
    for (row_i, row_val) in grid.iter().enumerate() {
        let row_str = row_val
            .as_str()
            .ok_or_else(|| format!("Grid row {row_i} must be a string"))?;
        let py = offset_y + row_i as i64;
        if py < 0 || py >= fh as i64 {
            continue;
        }
        for (col_i, ch) in row_str.chars().enumerate() {
            if ch == '.' || ch == ' ' {
                continue;
            }
            let px = offset_x + col_i as i64;
            if px < 0 || px >= fw as i64 {
                continue;
            }
            let rgba = *color_map
                .get(&ch)
                .ok_or_else(|| format!("Unknown grid symbol '{ch}' (not in palette)"))?;
            let ax = ox + px as u32;
            let ay = oy + py as u32;
            if ax < project.atlas_rgba.width() && ay < project.atlas_rgba.height() {
                project.atlas_rgba.put_pixel(ax, ay, Rgba(rgba));
                written += 1;
            }
        }
    }

    project.canvas_dirty = true;
    project.has_unsaved_changes = true;
    Ok((
        json!({ "frame": frame_idx, "written": written, "cleared": clear_first }),
        true,
    ))
}

fn exec_draw_line(project: &mut Project, args: &Value) -> Result<(Value, bool), String> {
    let frame_idx = resolve_frame_idx(project, args, "frame")?;
    let x0 = args
        .get("x0")
        .and_then(|v| v.as_i64())
        .ok_or_else(|| "Missing 'x0'".to_string())? as i32;
    let y0 = args
        .get("y0")
        .and_then(|v| v.as_i64())
        .ok_or_else(|| "Missing 'y0'".to_string())? as i32;
    let x1 = args
        .get("x1")
        .and_then(|v| v.as_i64())
        .ok_or_else(|| "Missing 'x1'".to_string())? as i32;
    let y1 = args
        .get("y1")
        .and_then(|v| v.as_i64())
        .ok_or_else(|| "Missing 'y1'".to_string())? as i32;
    let color_s = args
        .get("color")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "Missing 'color'".to_string())?;
    let rgba = parse_hex_rgba(color_s)?;
    let pixel_perfect = args
        .get("pixel_perfect")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);

    let mut pts = bresenham_line((x0, y0), (x1, y1));
    if pixel_perfect {
        pts = filter_pixel_perfect(&pts);
    }

    let (ox, oy) = project.metadata.frame_origin(frame_idx);
    let fw = project.metadata.frame_width as i32;
    let fh = project.metadata.frame_height as i32;
    let mut written = 0usize;
    for (x, y) in pts {
        if x >= 0 && y >= 0 && x < fw && y < fh {
            let ax = ox + x as u32;
            let ay = oy + y as u32;
            if ax < project.atlas_rgba.width() && ay < project.atlas_rgba.height() {
                project.atlas_rgba.put_pixel(ax, ay, Rgba(rgba));
                written += 1;
            }
        }
    }
    project.canvas_dirty = true;
    project.has_unsaved_changes = true;
    Ok((json!({ "frame": frame_idx, "written": written }), true))
}

fn exec_draw_ellipse(project: &mut Project, args: &Value) -> Result<(Value, bool), String> {
    let frame_idx = resolve_frame_idx(project, args, "frame")?;
    let x = args
        .get("x")
        .and_then(|v| v.as_i64())
        .ok_or_else(|| "Missing 'x'".to_string())? as i32;
    let y = args
        .get("y")
        .and_then(|v| v.as_i64())
        .ok_or_else(|| "Missing 'y'".to_string())? as i32;
    let w = args
        .get("w")
        .and_then(|v| v.as_i64())
        .ok_or_else(|| "Missing 'w'".to_string())? as i32;
    let h = args
        .get("h")
        .and_then(|v| v.as_i64())
        .ok_or_else(|| "Missing 'h'".to_string())? as i32;
    if w <= 0 || h <= 0 {
        return Err("Ellipse w and h must be >= 1".to_string());
    }
    let color_s = args
        .get("color")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "Missing 'color'".to_string())?;
    let rgba = parse_hex_rgba(color_s)?;
    let filled = args.get("filled").and_then(|v| v.as_bool()).unwrap_or(true);

    let pts = rasterize_ellipse((x, y), (x + w - 1, y + h - 1), filled, false);
    let (ox, oy) = project.metadata.frame_origin(frame_idx);
    let fw = project.metadata.frame_width as i32;
    let fh = project.metadata.frame_height as i32;
    let mut written = 0usize;
    for (px, py) in pts {
        if px >= 0 && py >= 0 && px < fw && py < fh {
            let ax = ox + px as u32;
            let ay = oy + py as u32;
            if ax < project.atlas_rgba.width() && ay < project.atlas_rgba.height() {
                project.atlas_rgba.put_pixel(ax, ay, Rgba(rgba));
                written += 1;
            }
        }
    }
    project.canvas_dirty = true;
    project.has_unsaved_changes = true;
    Ok((json!({ "frame": frame_idx, "written": written }), true))
}

fn exec_flood_fill(project: &mut Project, args: &Value) -> Result<(Value, bool), String> {
    let frame_idx = resolve_frame_idx(project, args, "frame")?;
    let x = args
        .get("x")
        .and_then(|v| v.as_i64())
        .ok_or_else(|| "Missing 'x'".to_string())? as i32;
    let y = args
        .get("y")
        .and_then(|v| v.as_i64())
        .ok_or_else(|| "Missing 'y'".to_string())? as i32;
    let color_s = args
        .get("color")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "Missing 'color'".to_string())?;
    let rgba = parse_hex_rgba(color_s)?;
    let tolerance = args
        .get("tolerance")
        .and_then(|v| v.as_u64())
        .unwrap_or(0)
        .min(255) as u8;

    let (ox, oy) = project.metadata.frame_origin(frame_idx);
    let fw = project.metadata.frame_width;
    let fh = project.metadata.frame_height;
    let changed = flood_fill_region(
        &mut project.atlas_rgba,
        ox,
        oy,
        fw,
        fh,
        x,
        y,
        rgba,
        false,
        tolerance,
        None,
    );
    if changed {
        project.canvas_dirty = true;
        project.has_unsaved_changes = true;
    }
    Ok((json!({ "frame": frame_idx, "changed": changed }), changed))
}

fn exec_duplicate_frame(project: &mut Project, args: &Value) -> Result<(Value, bool), String> {
    let frame_idx = resolve_frame_idx(project, args, "frame")?;
    project.duplicate_frame_at(frame_idx);
    project.canvas_dirty = true;
    project.has_unsaved_changes = true;
    Ok((
        json!({
            "source_frame": frame_idx,
            "new_frame": frame_idx + 1,
            "frame_count": project.metadata.frame_count,
        }),
        true,
    ))
}

fn exec_copy_frame(project: &mut Project, args: &Value) -> Result<(Value, bool), String> {
    let src_idx = resolve_frame_idx(project, args, "src_frame")?;
    let dst_idx = resolve_frame_idx(project, args, "dst_frame")?;
    let (sox, soy) = project.metadata.frame_origin(src_idx);
    let (dox, doy) = project.metadata.frame_origin(dst_idx);
    let fw = project.metadata.frame_width;
    let fh = project.metadata.frame_height;

    let mut buf = RgbaImage::new(fw, fh);
    for y in 0..fh {
        for x in 0..fw {
            let sx = sox + x;
            let sy = soy + y;
            if sx < project.atlas_rgba.width() && sy < project.atlas_rgba.height() {
                buf.put_pixel(x, y, *project.atlas_rgba.get_pixel(sx, sy));
            }
        }
    }
    for y in 0..fh {
        for x in 0..fw {
            let dx = dox + x;
            let dy = doy + y;
            if dx < project.atlas_rgba.width() && dy < project.atlas_rgba.height() {
                project.atlas_rgba.put_pixel(dx, dy, *buf.get_pixel(x, y));
            }
        }
    }
    project.canvas_dirty = true;
    project.has_unsaved_changes = true;
    Ok((
        json!({ "src_frame": src_idx, "dst_frame": dst_idx }),
        true,
    ))
}

fn exec_flip_frame(project: &mut Project, args: &Value) -> Result<(Value, bool), String> {
    let frame_idx = resolve_frame_idx(project, args, "frame")?;
    let horizontal = args
        .get("horizontal")
        .and_then(|v| v.as_bool())
        .unwrap_or(true);
    let vertical = args
        .get("vertical")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    if !horizontal && !vertical {
        return Ok((
            json!({ "frame": frame_idx, "horizontal": false, "vertical": false }),
            false,
        ));
    }

    let (ox, oy) = project.metadata.frame_origin(frame_idx);
    let fw = project.metadata.frame_width;
    let fh = project.metadata.frame_height;
    let mut copy = RgbaImage::new(fw, fh);
    for y in 0..fh {
        for x in 0..fw {
            let ax = ox + x;
            let ay = oy + y;
            if ax < project.atlas_rgba.width() && ay < project.atlas_rgba.height() {
                copy.put_pixel(x, y, *project.atlas_rgba.get_pixel(ax, ay));
            }
        }
    }
    for y in 0..fh {
        let sy = if vertical { fh - 1 - y } else { y };
        for x in 0..fw {
            let sx = if horizontal { fw - 1 - x } else { x };
            let ax = ox + x;
            let ay = oy + y;
            if ax < project.atlas_rgba.width() && ay < project.atlas_rgba.height() {
                project
                    .atlas_rgba
                    .put_pixel(ax, ay, *copy.get_pixel(sx, sy));
            }
        }
    }
    project.canvas_dirty = true;
    project.has_unsaved_changes = true;
    Ok((
        json!({ "frame": frame_idx, "horizontal": horizontal, "vertical": vertical }),
        true,
    ))
}

fn exec_shift_frame(project: &mut Project, args: &Value) -> Result<(Value, bool), String> {
    let frame_idx = resolve_frame_idx(project, args, "frame")?;
    let dx = args
        .get("dx")
        .and_then(|v| v.as_i64())
        .ok_or_else(|| "Missing 'dx'".to_string())? as i32;
    let dy = args
        .get("dy")
        .and_then(|v| v.as_i64())
        .ok_or_else(|| "Missing 'dy'".to_string())? as i32;
    let wrap = args.get("wrap").and_then(|v| v.as_bool()).unwrap_or(false);

    let (ox, oy) = project.metadata.frame_origin(frame_idx);
    let fw = project.metadata.frame_width;
    let fh = project.metadata.frame_height;
    let mut copy = RgbaImage::new(fw, fh);
    for y in 0..fh {
        for x in 0..fw {
            let ax = ox + x;
            let ay = oy + y;
            if ax < project.atlas_rgba.width() && ay < project.atlas_rgba.height() {
                copy.put_pixel(x, y, *project.atlas_rgba.get_pixel(ax, ay));
            }
        }
    }
    for y in 0..fh {
        for x in 0..fw {
            let src_x = x as i32 - dx;
            let src_y = y as i32 - dy;
            let px = if wrap {
                let wx = src_x.rem_euclid(fw as i32) as u32;
                let wy = src_y.rem_euclid(fh as i32) as u32;
                *copy.get_pixel(wx, wy)
            } else if src_x >= 0 && src_y >= 0 && src_x < fw as i32 && src_y < fh as i32 {
                *copy.get_pixel(src_x as u32, src_y as u32)
            } else {
                Rgba([0, 0, 0, 0])
            };
            let ax = ox + x;
            let ay = oy + y;
            if ax < project.atlas_rgba.width() && ay < project.atlas_rgba.height() {
                project.atlas_rgba.put_pixel(ax, ay, px);
            }
        }
    }
    project.canvas_dirty = true;
    project.has_unsaved_changes = true;
    Ok((
        json!({ "frame": frame_idx, "dx": dx, "dy": dy, "wrap": wrap }),
        true,
    ))
}

fn exec_delete_layer(project: &mut Project, args: &Value) -> Result<(Value, bool), String> {
    let idx = args
        .get("index")
        .and_then(|v| v.as_u64())
        .ok_or_else(|| "Missing 'index'".to_string())? as usize;
    if project.metadata.layers.len() <= 1 {
        return Err("Cannot delete the last remaining layer".to_string());
    }
    if idx >= project.metadata.layers.len() {
        return Err(format!("Layer index {idx} out of range"));
    }
    if !project.delete_layer(idx) {
        return Err(format!("Failed to delete layer {idx}"));
    }
    project.layers_dirty = true;
    project.canvas_dirty = true;
    project.has_unsaved_changes = true;
    Ok((
        json!({
            "deleted_index": idx,
            "layer_count": project.metadata.layers.len(),
            "active_layer": project.metadata.active_layer,
        }),
        true,
    ))
}

fn exec_rename_layer(project: &mut Project, args: &Value) -> Result<(Value, bool), String> {
    let idx = args
        .get("index")
        .and_then(|v| v.as_u64())
        .ok_or_else(|| "Missing 'index'".to_string())? as usize;
    let name = args
        .get("name")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "Missing non-empty 'name'".to_string())?
        .to_string();
    let total_layers = project.metadata.layers.len();
    if let Some(true) = args.get("clipping_mask").and_then(|v| v.as_bool()) {
        if idx + 1 >= total_layers {
            return Err(
                "Cannot enable clipping_mask on the bottom-most layer (no base layer below)"
                    .to_string(),
            );
        }
    }

    let layer = project
        .metadata
        .layers
        .get_mut(idx)
        .ok_or_else(|| format!("Layer index {idx} out of range"))?;
    layer.name = name.clone();
    project.layers_dirty = true;
    project.has_unsaved_changes = true;
    Ok((json!({ "index": idx, "name": name }), true))
}

fn exec_set_layer_props(project: &mut Project, args: &Value) -> Result<(Value, bool), String> {
    let idx = args
        .get("index")
        .and_then(|v| v.as_u64())
        .ok_or_else(|| "Missing 'index'".to_string())? as usize;
    let blend_mode = if let Some(bm_s) = args.get("blend_mode").and_then(|v| v.as_str()) {
        Some(parse_blend_mode(bm_s)?)
    } else {
        None
    };

    let total_layers = project.metadata.layers.len();
    if let Some(true) = args.get("clipping_mask").and_then(|v| v.as_bool()) {
        if idx + 1 >= total_layers {
            return Err(
                "Cannot enable clipping_mask on the bottom-most layer (no base layer below)"
                    .to_string(),
            );
        }
    }

    let layer = project
        .metadata
        .layers
        .get_mut(idx)
        .ok_or_else(|| format!("Layer index {idx} out of range"))?;
    if let Some(v) = args.get("visible").and_then(|v| v.as_bool()) {
        layer.visible = v;
    }
    if let Some(op) = args.get("opacity").and_then(|v| v.as_f64()) {
        layer.opacity = (op as f32).clamp(0.0, 1.0);
    }
    if let Some(bm) = blend_mode {
        layer.blend_mode = bm;
    }
    if let Some(cm) = args.get("clipping_mask").and_then(|v| v.as_bool()) {
        layer.clip_to_below = cm;
    }

    let summary = json!({
        "index": idx,
        "name": layer.name,
        "visible": layer.visible,
        "opacity": layer.opacity,
        "blend_mode": format!("{:?}", layer.blend_mode),
        "clipping_mask": layer.clip_to_below,
    });
    project.layers_dirty = true;
    project.canvas_dirty = true;
    project.has_unsaved_changes = true;
    Ok((summary, true))
}

fn exec_move_layer(project: &mut Project, args: &Value) -> Result<(Value, bool), String> {
    let idx = args
        .get("index")
        .and_then(|v| v.as_u64())
        .ok_or_else(|| "Missing 'index'".to_string())? as usize;
    let dir = args
        .get("direction")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "Missing 'direction' ('up' or 'down')".to_string())?;
    let moved = match dir {
        "up" => project.move_layer_up(idx),
        "down" => project.move_layer_down(idx),
        other => return Err(format!("Invalid direction '{other}' (expected up or down)")),
    };
    if moved {
        project.layers_dirty = true;
        project.canvas_dirty = true;
        project.has_unsaved_changes = true;
    }
    Ok((
        json!({ "moved": moved, "active_layer": project.metadata.active_layer }),
        moved,
    ))
}

fn exec_merge_layer_down(project: &mut Project, args: &Value) -> Result<(Value, bool), String> {
    let idx = args
        .get("index")
        .and_then(|v| v.as_u64())
        .ok_or_else(|| "Missing 'index'".to_string())? as usize;
    if !project.merge_layer_down(idx) {
        return Err(format!("Cannot merge layer {idx} down"));
    }
    project.layers_dirty = true;
    project.canvas_dirty = true;
    project.has_unsaved_changes = true;
    Ok((
        json!({
            "layer_count": project.metadata.layers.len(),
            "active_layer": project.metadata.active_layer,
        }),
        true,
    ))
}

/// Executes `list_palettes` without requiring an open project.
pub fn mcp_list_palettes_json() -> Value {
    let list: Vec<Value> = PREDEFINED_PALETTES
        .iter()
        .map(|p| {
            json!({
                "name": p.name,
                "count": p.hex_colors.len(),
            })
        })
        .collect();
    json!({ "count": list.len(), "palettes": list })
}

fn exec_list_palettes() -> Result<(Value, bool), String> {
    Ok((mcp_list_palettes_json(), false))
}

fn exec_apply_builtin_palette(
    project: &mut Project,
    args: &Value,
) -> Result<(Value, bool), String> {
    let query = args
        .get("name")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "Missing palette 'name'".to_string())?;
    let q_lower = query.to_ascii_lowercase();
    let normalize = |s: &str| -> String {
        s.chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .map(|c| c.to_ascii_lowercase())
            .collect()
    };
    let q_norm = normalize(query);
    let preset = PREDEFINED_PALETTES
        .iter()
        .find(|p| p.name.eq_ignore_ascii_case(query))
        .or_else(|| {
            PREDEFINED_PALETTES
                .iter()
                .find(|p| p.name.to_ascii_lowercase().contains(&q_lower))
        })
        .or_else(|| {
            PREDEFINED_PALETTES
                .iter()
                .find(|p| normalize(p.name).contains(&q_norm))
        })
        .ok_or_else(|| format!("Built-in palette '{query}' not found"))?;

    let colors = preset.to_rgba_vec();
    let remap = args
        .get("remap_pixels")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);

    project.metadata.palette = preset.to_palette_data();
    if remap {
        let aw = project.atlas_rgba.width();
        let ah = project.atlas_rgba.height();
        remap_pixels_to_palette(
            &mut project.atlas_rgba,
            0,
            0,
            aw,
            ah,
            &colors,
            PaletteDitherMode::None,
            0.0,
            None,
        );
        project.canvas_dirty = true;
    }
    project.has_unsaved_changes = true;
    Ok((
        json!({
            "name": preset.name,
            "color_count": colors.len(),
            "remapped": remap,
        }),
        true,
    ))
}

fn exec_apply_filter(project: &mut Project, args: &Value) -> Result<(Value, bool), String> {
    let filter = args
        .get("filter")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "Missing 'filter'".to_string())?;
    let frame_idx = resolve_frame_idx(project, args, "frame")?;
    let (ox, oy) = project.metadata.frame_origin(frame_idx);
    let fw = project.metadata.frame_width;
    let fh = project.metadata.frame_height;

    let changed = match filter {
        "outline" => {
            let color_s = args
                .get("color")
                .and_then(|v| v.as_str())
                .unwrap_or("#000000");
            let rgba = parse_hex_rgba(color_s)?;
            let thickness = args
                .get("thickness")
                .and_then(|v| v.as_i64())
                .unwrap_or(1)
                .clamp(1, 4) as i32;
            generate_outline_in_region(
                &mut project.atlas_rgba,
                ox,
                oy,
                fw,
                fh,
                rgba,
                thickness,
                OutlineCornerStyle::Diamond,
                OutlinePlacement::Outside,
                None,
            )
        }
        "replace_color" => {
            let from_s = args
                .get("from_color")
                .and_then(|v| v.as_str())
                .ok_or_else(|| "Missing 'from_color'".to_string())?;
            let to_s = args
                .get("to_color")
                .and_then(|v| v.as_str())
                .ok_or_else(|| "Missing 'to_color'".to_string())?;
            let from_rgba = parse_hex_rgba(from_s)?;
            let to_rgba = parse_hex_rgba(to_s)?;
            let tolerance = args
                .get("threshold")
                .and_then(|v| v.as_u64())
                .unwrap_or(0)
                .min(255) as u8;
            replace_color_in_region(
                &mut project.atlas_rgba,
                ox,
                oy,
                fw,
                fh,
                from_rgba,
                to_rgba,
                None,
                tolerance,
            )
        }
        "adjust_hsv" => {
            let hue = args.get("hue").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
            let sat = args
                .get("saturation")
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0) as f32;
            let val = args.get("value").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
            let contrast = args.get("contrast").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
            adjust_hsv_in_region(
                &mut project.atlas_rgba,
                ox,
                oy,
                fw,
                fh,
                hue,
                sat,
                val,
                contrast,
                None,
            )
        }
        "posterize" => {
            let levels = args
                .get("levels")
                .and_then(|v| v.as_u64())
                .unwrap_or(4)
                .clamp(2, 32) as u8;
            apply_posterize_in_region(&mut project.atlas_rgba, ox, oy, fw, fh, levels, None)
        }
        "despeckle" => {
            let threshold = args
                .get("threshold")
                .and_then(|v| v.as_u64())
                .unwrap_or(1)
                .min(255) as u8;
            apply_despeckle_in_region(
                &mut project.atlas_rgba,
                ox,
                oy,
                fw,
                fh,
                threshold,
                true,
                None,
            )
        }
        other => return Err(format!("Unknown filter '{other}'")),
    };

    if changed {
        project.canvas_dirty = true;
        project.has_unsaved_changes = true;
    }
    Ok((
        json!({ "filter": filter, "frame": frame_idx, "changed": changed }),
        changed,
    ))
}

fn exec_run_proc_anim(project: &mut Project, args: &Value) -> Result<(Value, bool), String> {
    let kind = args
        .get("kind")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "Missing 'kind'".to_string())?;
    let all_frames = project.extract_all_frames();
    if all_frames.is_empty() {
        return Err("No frames in project".to_string());
    }

    let generated: Vec<RgbaImage> = match kind {
        "breathing" => {
            let frame_idx = resolve_frame_idx(project, args, "frame")?;
            let count = args
                .get("frames")
                .and_then(|v| v.as_u64())
                .unwrap_or(4)
                .clamp(2, 32) as usize;
            let amp = args
                .get("amplitude")
                .and_then(|v| v.as_i64())
                .unwrap_or(1)
                .clamp(1, 8) as i32;
            generate_breathing_frames(&all_frames[frame_idx], count, 0.5, amp)
        }
        "hit" => {
            let frame_idx = resolve_frame_idx(project, args, "frame")?;
            let count = args
                .get("frames")
                .and_then(|v| v.as_u64())
                .unwrap_or(4)
                .clamp(2, 32) as usize;
            let color_s = args
                .get("color")
                .and_then(|v| v.as_str())
                .unwrap_or("#FFFFFF");
            let flash_col = parse_hex_rgba(color_s)?;
            let amp = args
                .get("amplitude")
                .and_then(|v| v.as_i64())
                .unwrap_or(2)
                .clamp(1, 8) as i32;
            generate_hit_effect_frames(&all_frames[frame_idx], count, flash_col, 0.85, amp)
        }
        "afterimage" => {
            let trail = args
                .get("trail_count")
                .and_then(|v| v.as_u64())
                .unwrap_or(2)
                .clamp(1, 6) as usize;
            let color_s = args
                .get("color")
                .and_then(|v| v.as_str())
                .unwrap_or("#5FCDE4");
            let tint = parse_hex_rgba(color_s)?;
            apply_afterimage_trail(&all_frames, trail, tint, false)
        }
        "shadow" => {
            let color_s = args
                .get("color")
                .and_then(|v| v.as_str())
                .unwrap_or("#00000080");
            let shadow_col = parse_hex_rgba(color_s)?;
            let y_off = args.get("y_offset").and_then(|v| v.as_i64()).unwrap_or(1) as i32;
            apply_ground_shadow(&all_frames, shadow_col, 0.3, y_off, false)
        }
        other => return Err(format!("Unknown proc_anim kind '{other}'")),
    };

    // Ensure enough frames exist for the generated sequence
    while (project.metadata.frame_count as usize) < generated.len() {
        let last = (project.metadata.frame_count as usize).saturating_sub(1);
        project.insert_blank_frame_after(last);
    }
    for (i, img) in generated.iter().enumerate() {
        blit_frame_into_active_layer(project, i, img);
    }
    project.canvas_dirty = true;
    project.has_unsaved_changes = true;
    Ok((
        json!({
            "kind": kind,
            "frames_written": generated.len(),
            "frame_count": project.metadata.frame_count,
        }),
        true,
    ))
}

fn exec_generate_inbetween(project: &mut Project, args: &Value) -> Result<(Value, bool), String> {
    let start_idx = resolve_frame_idx(project, args, "start_frame")?;
    let end_idx = resolve_frame_idx(project, args, "end_frame")?;
    let count = args
        .get("count")
        .and_then(|v| v.as_u64())
        .ok_or_else(|| "Missing 'count'".to_string())?
        .clamp(1, 16) as usize;
    let method = match args
        .get("method")
        .and_then(|v| v.as_str())
        .unwrap_or("pixel_flow")
    {
        "pixel_flow" => InbetweenAlgorithm::PixelFlow,
        "coherent" => InbetweenAlgorithm::CoherentMotion,
        "dither" => InbetweenAlgorithm::DitherMorph,
        "dissolve" => InbetweenAlgorithm::CrossDissolve,
        other => return Err(format!("Unknown inbetween method '{other}'")),
    };

    let all_frames = project.extract_all_frames();
    let generated = generate_inbetween_sequence(
        &all_frames[start_idx],
        &all_frames[end_idx],
        count,
        method,
        FlowDirection::Bidirectional,
        8,
        None,
    );

    for (offset, img) in generated.iter().enumerate() {
        project.insert_blank_frame_after(start_idx + offset);
        blit_frame_into_active_layer(project, start_idx + 1 + offset, img);
    }
    project.canvas_dirty = true;
    project.has_unsaved_changes = true;
    Ok((
        json!({
            "inserted_count": generated.len(),
            "inserted_at": start_idx + 1,
            "frame_count": project.metadata.frame_count,
        }),
        true,
    ))
}

fn exec_set_pivot(project: &mut Project, args: &Value) -> Result<(Value, bool), String> {
    let ox = args
        .get("origin_x")
        .and_then(|v| v.as_i64())
        .ok_or_else(|| "Missing 'origin_x'".to_string())? as i32;
    let oy = args
        .get("origin_y")
        .and_then(|v| v.as_i64())
        .ok_or_else(|| "Missing 'origin_y'".to_string())? as i32;
    project.metadata.pivot.origin_x = ox;
    project.metadata.pivot.origin_y = oy;
    if let Some(show) = args.get("show_gizmos").and_then(|v| v.as_bool()) {
        project.metadata.pivot.show_gizmos = show;
    }
    project.has_unsaved_changes = true;
    Ok((
        json!({
            "origin_x": ox,
            "origin_y": oy,
            "show_gizmos": project.metadata.pivot.show_gizmos,
        }),
        true,
    ))
}

fn exec_set_action_point(project: &mut Project, args: &Value) -> Result<(Value, bool), String> {
    let name = args
        .get("name")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "Missing non-empty 'name'".to_string())?
        .to_string();
    let x = args
        .get("x")
        .and_then(|v| v.as_i64())
        .ok_or_else(|| "Missing 'x'".to_string())? as i32;
    let y = args
        .get("y")
        .and_then(|v| v.as_i64())
        .ok_or_else(|| "Missing 'y'".to_string())? as i32;
    let color = if let Some(cs) = args.get("color").and_then(|v| v.as_str()) {
        parse_hex_rgba(cs)?
    } else {
        [0, 220, 255, 255]
    };

    if let Some(existing) = project
        .metadata
        .pivot
        .action_points
        .iter_mut()
        .find(|ap| ap.name == name)
    {
        existing.x = x;
        existing.y = y;
        existing.color = color;
    } else {
        project.metadata.pivot.action_points.push(ActionPoint {
            name: name.clone(),
            x,
            y,
            color,
        });
    }
    project.has_unsaved_changes = true;
    Ok((json!({ "name": name, "x": x, "y": y }), true))
}

#[cfg(not(target_arch = "wasm32"))]
fn exec_export_asset(project: &Project, args: &Value) -> Result<(Value, bool), String> {
    let format = args
        .get("format")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "Missing 'format'".to_string())?;
    let path_str = args
        .get("path")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "Missing non-empty 'path'".to_string())?;
    let scale = args
        .get("scale")
        .and_then(|v| v.as_u64())
        .unwrap_or(1)
        .clamp(1, 16) as u32;
    let last_frame = (project.metadata.frame_count as usize).saturating_sub(1);

    let bytes: Vec<u8> = match format {
        "png" => encode_scaled_png_bytes(project, scale, 0)?,
        "gif" => encode_animated_gif_bytes(project, scale, 0, last_frame)?,
        "apng" => encode_apng_bytes(project, scale, 0, last_frame)?,
        "aseprite" => encode_aseprite_bytes(project),
        "json" => {
            let img_name = format!("{}.png", project.metadata.project_name);
            encode_sprite_sheet_json(project, &img_name).into_bytes()
        }
        "godot_tres" => {
            let res_path = format!("res://{}.png", project.metadata.project_name);
            encode_godot_sprite_frames_tres(project, &res_path).into_bytes()
        }
        other => return Err(format!("Unsupported export format '{other}'")),
    };

    let out_path = std::path::Path::new(path_str);
    if let Some(parent) = out_path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Failed creating export directory: {e}"))?;
        }
    }
    std::fs::write(out_path, &bytes).map_err(|e| format!("Failed writing export file: {e}"))?;
    Ok((
        json!({
            "format": format,
            "path": path_str,
            "bytes": bytes.len(),
        }),
        false,
    ))
}

#[cfg(target_arch = "wasm32")]
fn exec_export_asset(_project: &Project, _args: &Value) -> Result<(Value, bool), String> {
    Err("export_asset to filesystem is only available in desktop builds".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::io::mcp_server::{
        execute_mcp_tool_on_project, handle_mcp_jsonrpc, mcp_tools_manifest,
    };
    use crate::model::metadata::ProjectMetadata;

    #[test]
    fn test_mcp_manifest_has_all_40_tools() {
        let manifest = mcp_tools_manifest();
        let arr = manifest.as_array().unwrap();
        assert_eq!(arr.len(), 40, "Expected 40 MCP tools, got {}", arr.len());
    }

    #[test]
    fn test_mcp_vision_render_frame_and_spritesheet_returns_image_content() {
        let mut proj = Project::new(ProjectMetadata::new_config(
            "vis".to_string(),
            8,
            8,
            2,
            2,
            None,
        ));
        proj.atlas_rgba.put_pixel(1, 1, Rgba([255, 80, 40, 255]));

        let req = r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"render_frame_png","arguments":{"frame":0,"scale":2,"checkerboard":true}}}"#;
        let resp_str = handle_mcp_jsonrpc(req, |call| {
            execute_mcp_tool_on_project(&mut proj, &call).map(|(v, _)| v)
        });
        let resp: Value = serde_json::from_str(&resp_str).unwrap();
        assert_eq!(resp["result"]["isError"], false);
        let content = resp["result"]["content"].as_array().unwrap();
        assert_eq!(content.len(), 2);
        assert_eq!(content[0]["type"], "image");
        assert_eq!(content[0]["mimeType"], "image/png");
        let png_bytes = base64::engine::general_purpose::STANDARD
            .decode(content[0]["data"].as_str().unwrap())
            .unwrap();
        assert_eq!(&png_bytes[0..4], b"\x89PNG");

        let strip_req = r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"render_spritesheet_png","arguments":{"scale":2}}}"#;
        let strip_str = handle_mcp_jsonrpc(strip_req, |call| {
            execute_mcp_tool_on_project(&mut proj, &call).map(|(v, _)| v)
        });
        let strip_resp: Value = serde_json::from_str(&strip_str).unwrap();
        assert_eq!(strip_resp["result"]["content"][0]["type"], "image");
    }

    #[test]
    fn test_mcp_drawing_primitives_grid_line_ellipse_fill_and_frame_ops() {
        let mut proj = Project::new(ProjectMetadata::new_config(
            "draw".to_string(),
            16,
            16,
            2,
            2,
            None,
        ));

        // draw_pixel_grid
        let (v, m) = execute_mcp_tool_on_project(
            &mut proj,
            &McpToolCall {
                name: "draw_pixel_grid".to_string(),
                arguments: json!({
                    "frame": 0,
                    "grid": ["KK", "KO"],
                    "palette": { "K": "#000000", "O": "#DF7126" },
                    "offset_x": 2,
                    "offset_y": 2
                }),
            },
        )
        .unwrap();
        assert!(m);
        assert_eq!(v["written"], 4);
        assert_eq!(proj.atlas_rgba.get_pixel(3, 3).0, [0xDF, 0x71, 0x26, 255]);

        // draw_line + draw_ellipse + flood_fill
        execute_mcp_tool_on_project(
            &mut proj,
            &McpToolCall {
                name: "draw_line".to_string(),
                arguments: json!({ "frame": 0, "x0": 0, "y0": 0, "x1": 5, "y1": 0, "color": "#FFFFFF" }),
            },
        )
        .unwrap();
        execute_mcp_tool_on_project(
            &mut proj,
            &McpToolCall {
                name: "draw_ellipse".to_string(),
                arguments: json!({ "frame": 0, "x": 8, "y": 8, "w": 6, "h": 6, "color": "#00FF00", "filled": false }),
            },
        )
        .unwrap();
        let (ff, _) = execute_mcp_tool_on_project(
            &mut proj,
            &McpToolCall {
                name: "flood_fill".to_string(),
                arguments: json!({ "frame": 0, "x": 11, "y": 11, "color": "#0000FF" }),
            },
        )
        .unwrap();
        assert_eq!(ff["changed"], true);

        // copy_frame + flip_frame + shift_frame + duplicate_frame
        execute_mcp_tool_on_project(
            &mut proj,
            &McpToolCall {
                name: "copy_frame".to_string(),
                arguments: json!({ "src_frame": 0, "dst_frame": 1 }),
            },
        )
        .unwrap();
        execute_mcp_tool_on_project(
            &mut proj,
            &McpToolCall {
                name: "flip_frame".to_string(),
                arguments: json!({ "frame": 1, "horizontal": true }),
            },
        )
        .unwrap();
        execute_mcp_tool_on_project(
            &mut proj,
            &McpToolCall {
                name: "shift_frame".to_string(),
                arguments: json!({ "frame": 1, "dx": 1, "dy": 0, "wrap": true }),
            },
        )
        .unwrap();
        let (dup, _) = execute_mcp_tool_on_project(
            &mut proj,
            &McpToolCall {
                name: "duplicate_frame".to_string(),
                arguments: json!({ "frame": 1 }),
            },
        )
        .unwrap();
        assert_eq!(dup["frame_count"], 3);
    }

    #[test]
    fn test_mcp_layer_management_and_palettes() {
        let mut proj = Project::new(ProjectMetadata::default());
        execute_mcp_tool_on_project(
            &mut proj,
            &McpToolCall {
                name: "add_layer".to_string(),
                arguments: json!({ "name": "Temp" }),
            },
        )
        .unwrap();
        execute_mcp_tool_on_project(
            &mut proj,
            &McpToolCall {
                name: "rename_layer".to_string(),
                arguments: json!({ "index": 1, "name": "Shading" }),
            },
        )
        .unwrap();
        assert_eq!(proj.metadata.layers[1].name, "Shading");

        let (props, _) = execute_mcp_tool_on_project(
            &mut proj,
            &McpToolCall {
                name: "set_layer_props".to_string(),
                arguments: json!({
                    "index": 0,
                    "opacity": 0.5,
                    "blend_mode": "multiply",
                    "clipping_mask": true
                }),
            },
        )
        .unwrap();
        assert_eq!(props["blend_mode"], "Multiply");
        assert_eq!(props["clipping_mask"], true);

        // Bottom-most layer must reject clipping_mask=true (no base layer below)
        let err = execute_mcp_tool_on_project(
            &mut proj,
            &McpToolCall {
                name: "set_layer_props".to_string(),
                arguments: json!({ "index": 1, "clipping_mask": true }),
            },
        );
        assert!(err.is_err());

        execute_mcp_tool_on_project(
            &mut proj,
            &McpToolCall {
                name: "merge_layer_down".to_string(),
                arguments: json!({ "index": 1 }),
            },
        )
        .unwrap();
        assert_eq!(proj.metadata.layers.len(), 1);

        let (pals, _) = execute_mcp_tool_on_project(
            &mut proj,
            &McpToolCall {
                name: "list_palettes".to_string(),
                arguments: json!({}),
            },
        )
        .unwrap();
        assert!(pals["count"].as_u64().unwrap() >= 10);

        let (applied, _) = execute_mcp_tool_on_project(
            &mut proj,
            &McpToolCall {
                name: "apply_builtin_palette".to_string(),
                arguments: json!({ "name": "DawnBringer 32", "remap_pixels": false }),
            },
        )
        .unwrap();
        assert_eq!(applied["color_count"], 32);
    }

    #[test]
    fn test_mcp_filters_proc_anim_inbetween_pivot_and_export() {
        let mut proj = Project::new(ProjectMetadata::new_config(
            "fx".to_string(),
            16,
            16,
            2,
            2,
            None,
        ));
        proj.atlas_rgba.put_pixel(8, 8, Rgba([220, 100, 40, 255]));
        proj.atlas_rgba.put_pixel(24, 8, Rgba([220, 100, 40, 255]));

        // apply_filter: outline + replace_color
        let (out_res, _) = execute_mcp_tool_on_project(
            &mut proj,
            &McpToolCall {
                name: "apply_filter".to_string(),
                arguments: json!({ "filter": "outline", "frame": 0, "color": "#000000" }),
            },
        )
        .unwrap();
        assert_eq!(out_res["changed"], true);

        // generate_inbetween
        let (ib_res, _) = execute_mcp_tool_on_project(
            &mut proj,
            &McpToolCall {
                name: "generate_inbetween".to_string(),
                arguments: json!({ "start_frame": 0, "end_frame": 1, "count": 2, "method": "dissolve" }),
            },
        )
        .unwrap();
        assert_eq!(ib_res["inserted_count"], 2);
        assert_eq!(proj.metadata.frame_count, 4);

        // run_proc_anim: breathing
        let (pa_res, _) = execute_mcp_tool_on_project(
            &mut proj,
            &McpToolCall {
                name: "run_proc_anim".to_string(),
                arguments: json!({ "kind": "breathing", "frame": 0, "frames": 4 }),
            },
        )
        .unwrap();
        assert_eq!(pa_res["frames_written"], 4);

        // set_pivot + set_action_point
        execute_mcp_tool_on_project(
            &mut proj,
            &McpToolCall {
                name: "set_pivot".to_string(),
                arguments: json!({ "origin_x": 8, "origin_y": 15, "show_gizmos": true }),
            },
        )
        .unwrap();
        assert_eq!(proj.metadata.pivot.origin_x, 8);
        assert_eq!(proj.metadata.pivot.origin_y, 15);

        execute_mcp_tool_on_project(
            &mut proj,
            &McpToolCall {
                name: "set_action_point".to_string(),
                arguments: json!({ "name": "muzzle", "x": 14, "y": 7 }),
            },
        )
        .unwrap();
        assert_eq!(proj.metadata.pivot.action_points.len(), 1);

        #[cfg(not(target_arch = "wasm32"))]
        {
            let tmp_path = std::env::temp_dir().join("onianvil_mcp_export_test.gif");
            let (exp, _) = execute_mcp_tool_on_project(
                &mut proj,
                &McpToolCall {
                    name: "export_asset".to_string(),
                    arguments: json!({
                        "format": "gif",
                        "path": tmp_path.to_string_lossy().to_string(),
                        "scale": 2
                    }),
                },
            )
            .unwrap();
            assert!(exp["bytes"].as_u64().unwrap() > 0);
            let _ = std::fs::remove_file(tmp_path);
        }
    }
}
