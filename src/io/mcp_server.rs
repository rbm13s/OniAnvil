use crate::history::command::HistorySnapshot;
use crate::io::mcp_tools_ext::try_execute_extended_mcp_tool;
#[cfg(not(target_arch = "wasm32"))]
use crate::io::mcp_tools_ext::mcp_list_palettes_json;
#[cfg(any(not(target_arch = "wasm32"), test))]
use crate::io::mcp_tools_ext::extended_mcp_tools_manifest;
use crate::model::frame::{FrameTag, TagDirection};
use crate::model::metadata::ProjectMetadata;
use crate::model::project::Project;
use image::Rgba;
use serde_json::{json, Value};

pub const DEFAULT_MCP_PORT: u16 = 7842;

/// Lightweight fingerprint of the active UI document used to avoid redundant snapshot clones.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct McpSyncKey {
    pub doc_id: u64,
    pub undo_len: usize,
    pub redo_len: usize,
    pub active_layer: usize,
    pub active_frame: usize,
    pub layer_count: usize,
    pub frame_count: u32,
    pub has_unsaved_changes: bool,
}

/// Mutation performed on the MCP background bridge while the UI thread was inactive
/// (e.g., window minimized or occluded), ready to be merged into the matching document
/// or opened as a new document tab if created via `new_project`.
pub struct McpBackgroundMutation {
    pub doc_id: u64,
    pub is_new_document: bool,
    pub updated_snapshot: HistorySnapshot,
    pub pre_undo_snapshot: Option<HistorySnapshot>,
}

/// Parsed MCP tool invocation forwarded from the local HTTP thread to the UI thread.
#[derive(Clone, Debug)]
pub struct McpToolCall {
    pub name: String,
    pub arguments: Value,
}

/// Entry recorded in the UI audit log for transparency of AI agent actions.
#[derive(Clone, Debug)]
pub struct McpLogEntry {
    pub method: String,
    pub detail: String,
    pub ok: bool,
}

/// Returns the list of MCP tool definitions exposed by OniAnvil.
#[cfg(any(not(target_arch = "wasm32"), test))]
pub fn mcp_tools_manifest() -> Value {
    let mut base = json!([
        {
            "name": "new_project",
            "description": "Create and open a new blank OniAnvil project tab with the given frame dimensions, frame count, and FPS.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "name": { "type": "string" },
                    "width": { "type": "integer", "minimum": 1, "maximum": 2048 },
                    "height": { "type": "integer", "minimum": 1, "maximum": 2048 },
                    "frame_count": { "type": "integer", "minimum": 1, "maximum": 256 },
                    "fps": { "type": "integer", "minimum": 1, "maximum": 60 },
                    "columns": { "type": "integer", "minimum": 1, "maximum": 256 }
                },
                "required": ["width", "height"]
            }
        },
        {
            "name": "get_project_info",
            "description": "Inspect the active OniAnvil project: dimensions, frame count, fps, active frame/layer, layers, tags, and palette size.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        },
        {
            "name": "get_palette",
            "description": "Return all colors of the active project palette as #RRGGBB hex strings.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        },
        {
            "name": "set_palette",
            "description": "Replace the active palette with an array of #RRGGBB hex colors (undoable).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "colors": { "type": "array", "items": { "type": "string" } }
                },
                "required": ["colors"]
            }
        },
        {
            "name": "get_frame_pixels",
            "description": "Read non-transparent pixels of a frame as [{x, y, color}] (#RRGGBBAA).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "frame": { "type": "integer", "minimum": 0 },
                    "max_pixels": { "type": "integer", "minimum": 1, "maximum": 16384 }
                }
            }
        },
        {
            "name": "set_pixels",
            "description": "Draw an array of pixels [{x, y, color}] (#RRGGBB or #RRGGBBAA) onto the active layer of a frame (undoable).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "frame": { "type": "integer", "minimum": 0 },
                    "pixels": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "x": { "type": "integer" },
                                "y": { "type": "integer" },
                                "color": { "type": "string" }
                            },
                            "required": ["x", "y", "color"]
                        }
                    }
                },
                "required": ["pixels"]
            }
        },
        {
            "name": "draw_rect",
            "description": "Draw a filled or outlined rectangle on the active layer (undoable).",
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
        },
        {
            "name": "clear_frame",
            "description": "Clear the active layer of the specified (or active) frame to transparent (undoable).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "frame": { "type": "integer", "minimum": 0 }
                }
            }
        },
        {
            "name": "add_layer",
            "description": "Add a new layer to the active project (undoable).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "name": { "type": "string" }
                }
            }
        },
        {
            "name": "add_frame",
            "description": "Append a new blank animation frame to the active project (undoable).",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "delete_frame",
            "description": "Delete an animation frame by 0-based index (requires at least 2 frames; undoable).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "frame": { "type": "integer", "minimum": 0 }
                },
                "required": ["frame"]
            }
        },
        {
            "name": "set_fps",
            "description": "Set the playback frames-per-second (1..=60) of the active project (undoable).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "fps": { "type": "integer", "minimum": 1, "maximum": 60 }
                },
                "required": ["fps"]
            }
        },
        {
            "name": "select_layer",
            "description": "Switch the active layer by 0-based index or layer name.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "index": { "type": "integer", "minimum": 0 },
                    "name": { "type": "string" }
                }
            }
        },
        {
            "name": "select_frame",
            "description": "Switch the active animation frame by 0-based index.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "frame": { "type": "integer", "minimum": 0 }
                },
                "required": ["frame"]
            }
        },
        {
            "name": "set_animation_tag",
            "description": "Create or update a named animation frame tag (start_frame..=end_frame, optional direction: forward/reverse/pingpong; undoable).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "name": { "type": "string" },
                    "start_frame": { "type": "integer", "minimum": 0 },
                    "end_frame": { "type": "integer", "minimum": 0 },
                    "direction": { "type": "string", "enum": ["forward", "reverse", "pingpong"] }
                },
                "required": ["name", "start_frame", "end_frame"]
            }
        }
    ]);
    if let Value::Array(ref mut arr) = base {
        arr.extend(extended_mcp_tools_manifest());
    }
    base
}

/// Constructs a brand-new `Project` from `new_project` MCP tool arguments.
pub fn build_project_from_mcp_args(arguments: &Value) -> Result<(Project, Value), String> {
    let width = arguments
        .get("width")
        .and_then(|v| v.as_u64())
        .ok_or_else(|| "Missing required integer 'width'".to_string())? as u32;
    let height = arguments
        .get("height")
        .and_then(|v| v.as_u64())
        .ok_or_else(|| "Missing required integer 'height'".to_string())? as u32;
    if width == 0 || width > 2048 || height == 0 || height > 2048 {
        return Err(format!(
            "Frame dimensions {width}x{height} out of range (1..=2048)"
        ));
    }

    let frame_count = arguments
        .get("frame_count")
        .and_then(|v| v.as_u64())
        .unwrap_or(1) as u32;
    if frame_count == 0 || frame_count > 256 {
        return Err(format!(
            "frame_count {frame_count} out of range (1..=256)"
        ));
    }

    let fps = arguments
        .get("fps")
        .and_then(|v| v.as_u64())
        .unwrap_or(10) as u32;
    if fps == 0 || fps > 60 {
        return Err(format!("fps {fps} out of range (1..=60)"));
    }

    let columns = arguments
        .get("columns")
        .and_then(|v| v.as_u64())
        .map(|c| c as u32)
        .unwrap_or(frame_count)
        .clamp(1, frame_count);

    let name = arguments
        .get("name")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("untitled")
        .to_string();

    let mut meta = ProjectMetadata::new_config(name.clone(), width, height, frame_count, columns, None);
    meta.fps = fps;
    let proj = Project::new(meta);
    let summary = json!({
        "project_name": proj.metadata.project_name,
        "frame_width": proj.metadata.frame_width,
        "frame_height": proj.metadata.frame_height,
        "frame_count": proj.metadata.frame_count,
        "columns": proj.metadata.columns,
        "fps": proj.metadata.fps,
        "active_frame": proj.active_frame,
        "active_layer": proj.metadata.active_layer,
    });
    Ok((proj, summary))
}

/// Rebuilds a `Project` from a `HistorySnapshot` (used when opening a background-created project).
pub fn project_from_mcp_snapshot(snap: HistorySnapshot) -> Project {
    let mut proj = Project::new(snap.metadata);
    proj.atlas_rgba = snap.atlas_rgba;
    proj.sync_active_layer();
    proj.active_frame = snap
        .active_frame
        .min((proj.metadata.frame_count as usize).saturating_sub(1));
    proj.canvas_dirty = true;
    proj.layers_dirty = true;
    proj.has_unsaved_changes = true;
    proj
}

/// Parses `#RGB`, `#RRGGBB`, or `#RRGGBBAA` hex color strings.
pub fn parse_hex_rgba(s: &str) -> Result<[u8; 4], String> {
    let hex = s.trim().trim_start_matches('#');
    match hex.len() {
        6 => {
            let r = u8::from_str_radix(&hex[0..2], 16).map_err(|_| format!("Invalid color: {s}"))?;
            let g = u8::from_str_radix(&hex[2..4], 16).map_err(|_| format!("Invalid color: {s}"))?;
            let b = u8::from_str_radix(&hex[4..6], 16).map_err(|_| format!("Invalid color: {s}"))?;
            Ok([r, g, b, 255])
        }
        8 => {
            let r = u8::from_str_radix(&hex[0..2], 16).map_err(|_| format!("Invalid color: {s}"))?;
            let g = u8::from_str_radix(&hex[2..4], 16).map_err(|_| format!("Invalid color: {s}"))?;
            let b = u8::from_str_radix(&hex[4..6], 16).map_err(|_| format!("Invalid color: {s}"))?;
            let a = u8::from_str_radix(&hex[6..8], 16).map_err(|_| format!("Invalid color: {s}"))?;
            Ok([r, g, b, a])
        }
        _ => Err(format!("Expected #RRGGBB or #RRGGBBAA color, got '{s}'")),
    }
}

/// Executes an `McpToolCall` directly against a `Project`.
/// Returns `(result_json, mutated)` so the caller knows whether to mark dirty / push undo.
pub fn execute_mcp_tool_on_project(
    project: &mut Project,
    call: &McpToolCall,
) -> Result<(Value, bool), String> {
    match call.name.as_str() {
        "get_project_info" => {
            let m = &project.metadata;
            let layers: Vec<Value> = m
                .layers
                .iter()
                .enumerate()
                .map(|(i, l)| {
                    json!({
                        "index": i,
                        "name": l.name,
                        "visible": l.visible,
                        "opacity": l.opacity,
                        "is_group": l.is_group,
                        "blend_mode": format!("{:?}", l.blend_mode),
                    })
                })
                .collect();
            let tags: Vec<Value> = m
                .tags
                .iter()
                .map(|t| {
                    json!({
                        "name": t.name,
                        "start_frame": t.start_frame,
                        "end_frame": t.end_frame,
                    })
                })
                .collect();
            Ok((
                json!({
                    "project_name": m.project_name,
                    "frame_width": m.frame_width,
                    "frame_height": m.frame_height,
                    "frame_count": m.frame_count,
                    "fps": m.fps,
                    "active_frame": project.active_frame,
                    "active_layer": m.active_layer,
                    "palette_count": m.palette.colors.len(),
                    "layers": layers,
                    "tags": tags,
                }),
                false,
            ))
        }
        "get_palette" => {
            let colors: Vec<String> = project
                .metadata
                .palette
                .colors
                .iter()
                .map(|c| format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2]))
                .collect();
            Ok((json!({ "colors": colors }), false))
        }
        "set_palette" => {
            let arr = call
                .arguments
                .get("colors")
                .and_then(|v| v.as_array())
                .ok_or_else(|| "Missing 'colors' array".to_string())?;
            let mut next = Vec::with_capacity(arr.len());
            for item in arr {
                let s = item
                    .as_str()
                    .ok_or_else(|| "Palette entry must be a hex string".to_string())?;
                next.push(parse_hex_rgba(s)?);
            }
            if next.is_empty() {
                return Err("Palette cannot be empty".to_string());
            }
            let count = next.len();
            project.metadata.palette.colors = next;
            project.has_unsaved_changes = true;
            Ok((json!({ "updated_colors": count }), true))
        }
        "get_frame_pixels" => {
            let frame_idx = call
                .arguments
                .get("frame")
                .and_then(|v| v.as_u64())
                .map(|v| v as usize)
                .unwrap_or(project.active_frame);
            if frame_idx >= project.metadata.frame_count as usize {
                return Err(format!("Frame index {frame_idx} out of range"));
            }
            let max_px = call
                .arguments
                .get("max_pixels")
                .and_then(|v| v.as_u64())
                .unwrap_or(4096)
                .min(16384) as usize;
            let (ox, oy) = project.metadata.frame_origin(frame_idx);
            let fw = project.metadata.frame_width;
            let fh = project.metadata.frame_height;
            let img = &project.atlas_rgba;
            let mut pixels = Vec::new();
            let mut truncated = false;
            'outer: for y in 0..fh {
                for x in 0..fw {
                    let ax = ox + x;
                    let ay = oy + y;
                    if ax < img.width() && ay < img.height() {
                        let c = img.get_pixel(ax, ay).0;
                        if c[3] > 0 {
                            if pixels.len() >= max_px {
                                truncated = true;
                                break 'outer;
                            }
                            pixels.push(json!({
                                "x": x,
                                "y": y,
                                "color": format!("#{:02X}{:02X}{:02X}{:02X}", c[0], c[1], c[2], c[3])
                            }));
                        }
                    }
                }
            }
            Ok((
                json!({
                    "frame": frame_idx,
                    "width": fw,
                    "height": fh,
                    "count": pixels.len(),
                    "truncated": truncated,
                    "pixels": pixels,
                }),
                false,
            ))
        }
        "set_pixels" => {
            let frame_idx = call
                .arguments
                .get("frame")
                .and_then(|v| v.as_u64())
                .map(|v| v as usize)
                .unwrap_or(project.active_frame);
            if frame_idx >= project.metadata.frame_count as usize {
                return Err(format!("Frame index {frame_idx} out of range"));
            }
            let arr = call
                .arguments
                .get("pixels")
                .and_then(|v| v.as_array())
                .ok_or_else(|| "Missing 'pixels' array".to_string())?;
            let (ox, oy) = project.metadata.frame_origin(frame_idx);
            let fw = project.metadata.frame_width as i64;
            let fh = project.metadata.frame_height as i64;
            let mut written = 0usize;
            {
                let img = &mut project.atlas_rgba;
                for item in arr {
                    let x = item.get("x").and_then(|v| v.as_i64()).unwrap_or(-1);
                    let y = item.get("y").and_then(|v| v.as_i64()).unwrap_or(-1);
                    let col_s = item
                        .get("color")
                        .and_then(|v| v.as_str())
                        .ok_or_else(|| "Pixel missing 'color'".to_string())?;
                    let rgba = parse_hex_rgba(col_s)?;
                    if x >= 0 && y >= 0 && x < fw && y < fh {
                        let ax = ox + x as u32;
                        let ay = oy + y as u32;
                        if ax < img.width() && ay < img.height() {
                            img.put_pixel(ax, ay, Rgba(rgba));
                            written += 1;
                        }
                    }
                }
            }
            project.sync_active_layer_frame(frame_idx);
            project.canvas_dirty = true;
            project.has_unsaved_changes = true;
            Ok((json!({ "frame": frame_idx, "written": written }), true))
        }
        "draw_rect" => {
            let frame_idx = call
                .arguments
                .get("frame")
                .and_then(|v| v.as_u64())
                .map(|v| v as usize)
                .unwrap_or(project.active_frame);
            if frame_idx >= project.metadata.frame_count as usize {
                return Err(format!("Frame index {frame_idx} out of range"));
            }
            let rx = call.arguments.get("x").and_then(|v| v.as_i64()).unwrap_or(0);
            let ry = call.arguments.get("y").and_then(|v| v.as_i64()).unwrap_or(0);
            let rw = call.arguments.get("w").and_then(|v| v.as_i64()).unwrap_or(1).max(1);
            let rh = call.arguments.get("h").and_then(|v| v.as_i64()).unwrap_or(1).max(1);
            let filled = call
                .arguments
                .get("filled")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            let col_s = call
                .arguments
                .get("color")
                .and_then(|v| v.as_str())
                .ok_or_else(|| "Missing 'color'".to_string())?;
            let rgba = parse_hex_rgba(col_s)?;
            let (ox, oy) = project.metadata.frame_origin(frame_idx);
            let fw = project.metadata.frame_width as i64;
            let fh = project.metadata.frame_height as i64;
            let mut written = 0usize;
            {
                let img = &mut project.atlas_rgba;
                for dy in 0..rh {
                    for dx in 0..rw {
                        if !filled && dx > 0 && dy > 0 && dx + 1 < rw && dy + 1 < rh {
                            continue;
                        }
                        let px = rx + dx;
                        let py = ry + dy;
                        if px >= 0 && py >= 0 && px < fw && py < fh {
                            let ax = ox + px as u32;
                            let ay = oy + py as u32;
                            if ax < img.width() && ay < img.height() {
                                img.put_pixel(ax, ay, Rgba(rgba));
                                written += 1;
                            }
                        }
                    }
                }
            }
            project.sync_active_layer_frame(frame_idx);
            project.canvas_dirty = true;
            project.has_unsaved_changes = true;
            Ok((json!({ "frame": frame_idx, "written": written }), true))
        }
        "clear_frame" => {
            let frame_idx = call
                .arguments
                .get("frame")
                .and_then(|v| v.as_u64())
                .map(|v| v as usize)
                .unwrap_or(project.active_frame);
            if frame_idx >= project.metadata.frame_count as usize {
                return Err(format!("Frame index {frame_idx} out of range"));
            }
            let (ox, oy) = project.metadata.frame_origin(frame_idx);
            let fw = project.metadata.frame_width;
            let fh = project.metadata.frame_height;
            {
                let img = &mut project.atlas_rgba;
                for y in 0..fh {
                    for x in 0..fw {
                        let ax = ox + x;
                        let ay = oy + y;
                        if ax < img.width() && ay < img.height() {
                            img.put_pixel(ax, ay, Rgba([0, 0, 0, 0]));
                        }
                    }
                }
            }
            project.sync_active_layer_frame(frame_idx);
            project.canvas_dirty = true;
            project.has_unsaved_changes = true;
            Ok((json!({ "cleared_frame": frame_idx }), true))
        }
        "add_layer" => {
            let default_name = format!("Layer {}", project.metadata.layers.len() + 1);
            let name = call
                .arguments
                .get("name")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .unwrap_or(default_name);
            let idx = project.add_layer(name);
            project.layers_dirty = true;
            project.has_unsaved_changes = true;
            Ok((
                json!({
                    "layer_index": idx,
                    "layer_name": project.metadata.layers.get(idx).map(|l| l.name.clone()).unwrap_or_default(),
                }),
                true,
            ))
        }
        "add_frame" => {
            let last_idx = (project.metadata.frame_count as usize).saturating_sub(1);
            project.insert_blank_frame_after(last_idx);
            let new_idx = (project.metadata.frame_count as usize).saturating_sub(1);
            project.canvas_dirty = true;
            project.has_unsaved_changes = true;
            Ok((
                json!({
                    "frame_index": new_idx,
                    "frame_count": project.metadata.frame_count,
                }),
                true,
            ))
        }
        "delete_frame" => {
            let frame = call
                .arguments
                .get("frame")
                .and_then(|v| v.as_u64())
                .ok_or_else(|| "Missing required integer 'frame'".to_string())?
                as usize;
            if project.metadata.frame_count <= 1 {
                return Err("Cannot delete the last remaining frame".to_string());
            }
            if frame >= project.metadata.frame_count as usize {
                return Err(format!(
                    "Frame index {frame} out of range (0..{})",
                    project.metadata.frame_count
                ));
            }
            if !project.delete_frame_at(frame) {
                return Err(format!("Failed to delete frame {frame}"));
            }
            project.active_frame = project
                .active_frame
                .min((project.metadata.frame_count as usize).saturating_sub(1));
            project.canvas_dirty = true;
            project.has_unsaved_changes = true;
            Ok((
                json!({
                    "deleted_frame": frame,
                    "frame_count": project.metadata.frame_count,
                    "active_frame": project.active_frame,
                }),
                true,
            ))
        }
        "set_fps" => {
            let fps = call
                .arguments
                .get("fps")
                .and_then(|v| v.as_u64())
                .ok_or_else(|| "Missing required integer 'fps'".to_string())? as u32;
            if fps == 0 || fps > 60 {
                return Err(format!("fps {fps} out of range (1..=60)"));
            }
            project.metadata.fps = fps;
            project.has_unsaved_changes = true;
            Ok((json!({ "fps": fps }), true))
        }
        "select_layer" => {
            let target_idx = if let Some(idx) = call.arguments.get("index").and_then(|v| v.as_u64())
            {
                let idx = idx as usize;
                if idx >= project.metadata.layers.len() {
                    return Err(format!(
                        "Layer index {idx} out of range (0..{})",
                        project.metadata.layers.len()
                    ));
                }
                idx
            } else if let Some(name) = call.arguments.get("name").and_then(|v| v.as_str()) {
                project
                    .metadata
                    .layers
                    .iter()
                    .position(|l| l.name == name)
                    .ok_or_else(|| format!("Layer '{name}' not found"))?
            } else {
                return Err("Provide either 'index' or 'name' for select_layer".to_string());
            };
            project.metadata.active_layer = target_idx;
            project.sync_active_layer();
            let layer_name = project
                .metadata
                .layers
                .get(target_idx)
                .map(|l| l.name.clone())
                .unwrap_or_default();
            Ok((
                json!({
                    "active_layer": target_idx,
                    "layer_name": layer_name,
                }),
                false,
            ))
        }
        "select_frame" => {
            let frame = call
                .arguments
                .get("frame")
                .and_then(|v| v.as_u64())
                .ok_or_else(|| "Missing required integer 'frame'".to_string())?
                as usize;
            if frame >= project.metadata.frame_count as usize {
                return Err(format!(
                    "Frame index {frame} out of range (0..{})",
                    project.metadata.frame_count
                ));
            }
            project.active_frame = frame;
            Ok((
                json!({
                    "active_frame": project.active_frame,
                    "frame_count": project.metadata.frame_count,
                }),
                false,
            ))
        }
        "set_animation_tag" => {
            let name = call
                .arguments
                .get("name")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| "Missing non-empty string 'name'".to_string())?
                .to_string();
            let start_frame = call
                .arguments
                .get("start_frame")
                .and_then(|v| v.as_u64())
                .ok_or_else(|| "Missing required integer 'start_frame'".to_string())?
                as usize;
            let end_frame = call
                .arguments
                .get("end_frame")
                .and_then(|v| v.as_u64())
                .ok_or_else(|| "Missing required integer 'end_frame'".to_string())?
                as usize;
            let total = project.metadata.frame_count as usize;
            if start_frame >= total || end_frame >= total || start_frame > end_frame {
                return Err(format!(
                    "Invalid tag range {start_frame}..={end_frame} for {total} frames"
                ));
            }
            let direction = match call
                .arguments
                .get("direction")
                .and_then(|v| v.as_str())
                .unwrap_or("forward")
            {
                "forward" => TagDirection::Forward,
                "reverse" => TagDirection::Reverse,
                "pingpong" => TagDirection::PingPong,
                other => {
                    return Err(format!(
                        "Invalid direction '{other}' (expected forward, reverse, or pingpong)"
                    ))
                }
            };
            if let Some(existing) = project.metadata.tags.iter_mut().find(|t| t.name == name) {
                existing.start_frame = start_frame;
                existing.end_frame = end_frame;
                existing.direction = direction;
            } else {
                project.metadata.tags.push(FrameTag {
                    name: name.clone(),
                    start_frame,
                    end_frame,
                    color: [110, 175, 235, 255],
                    direction,
                });
            }
            project.has_unsaved_changes = true;
            Ok((
                json!({
                    "name": name,
                    "start_frame": start_frame,
                    "end_frame": end_frame,
                }),
                true,
            ))
        }
        other => {
            if let Some(ext_res) = try_execute_extended_mcp_tool(project, call) {
                return ext_res;
            }
            Err(format!("Unknown MCP tool '{other}'"))
        }
    }
}

/// Pure JSON-RPC 2.0 MCP request dispatcher (platform-independent & unit-testable).
#[cfg(any(not(target_arch = "wasm32"), test))]
pub fn handle_mcp_jsonrpc<F>(req_body: &str, mut exec_tool: F) -> String
where
    F: FnMut(McpToolCall) -> Result<Value, String>,
{
    let parsed: Value = match serde_json::from_str(req_body) {
        Ok(v) => v,
        Err(e) => {
            return json!({
                "jsonrpc": "2.0",
                "id": Value::Null,
                "error": { "code": -32700, "message": format!("Parse error: {e}") }
            })
            .to_string();
        }
    };

    let id = parsed.get("id").cloned().unwrap_or(Value::Null);
    let method = parsed
        .get("method")
        .and_then(|v| v.as_str())
        .unwrap_or_default();

    if method.starts_with("notifications/") {
        return String::new();
    }

    let response = match method {
        "initialize" => {
            let requested_version = parsed
                .get("params")
                .and_then(|p| p.get("protocolVersion"))
                .and_then(|v| v.as_str())
                .unwrap_or("2025-03-26");
            let protocol_version = match requested_version {
                "2024-11-05" => "2024-11-05",
                _ => "2025-03-26",
            };
            json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "protocolVersion": protocol_version,
                    "capabilities": { "tools": {} },
                    "serverInfo": {
                        "name": "onianvil-mcp",
                        "version": env!("CARGO_PKG_VERSION")
                    }
                }
            })
        }
        "ping" => json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": {}
        }),
        "tools/list" => json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": { "tools": mcp_tools_manifest() }
        }),
        "tools/call" => {
            let params = parsed.get("params").cloned().unwrap_or(Value::Null);
            let name = params
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or_default()
                .to_string();
            let arguments = params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            match exec_tool(McpToolCall { name, arguments }) {
                Ok(mut val) => {
                    let mut content = Vec::new();
                    if let Some(obj) = val.as_object_mut() {
                        if let Some(b64) = obj
                            .remove("__mcp_image_base64")
                            .and_then(|v| v.as_str().map(str::to_string))
                        {
                            let mime = obj
                                .remove("__mcp_image_mime")
                                .and_then(|v| v.as_str().map(str::to_string))
                                .unwrap_or_else(|| "image/png".to_string());
                            content.push(json!({
                                "type": "image",
                                "data": b64,
                                "mimeType": mime
                            }));
                        }
                    }
                    content.push(json!({ "type": "text", "text": val.to_string() }));
                    json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": {
                            "content": content,
                            "isError": false
                        }
                    })
                }
                Err(err) => json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": {
                        "content": [{ "type": "text", "text": err }],
                        "isError": true
                    }
                }),
            }
        }
        _ => json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": { "code": -32601, "message": format!("Method not found: {method}") }
        }),
    };

    response.to_string()
}

/// Generates a ready-to-paste MCP client configuration snippet for the given port.
pub fn mcp_client_config_json(port: u16) -> String {
    format!(
        "{{\n  \"mcpServers\": {{\n    \"onianvil\": {{\n      \"url\": \"http://127.0.0.1:{port}/mcp\"\n    }}\n  }}\n}}"
    )
}

// ---------------------------------------------------------------------------
// Desktop local HTTP server (non-WASM)
// ---------------------------------------------------------------------------

#[cfg(not(target_arch = "wasm32"))]
mod desktop {
    use super::*;
    use std::io::{Read, Write};
    use std::net::{Shutdown, TcpListener, TcpStream};
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::{mpsc, Arc, Mutex};
    use std::thread::{self, JoinHandle};
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    const MAX_HEADER_BYTES: usize = 65536;
    const MAX_BODY_BYTES: usize = 2 * 1024 * 1024;
    const MAX_CONCURRENT_CLIENTS: usize = 16;

    pub struct PendingMcpCall {
        pub call: McpToolCall,
        pub reply_tx: mpsc::Sender<Result<Value, String>>,
        claimed: Arc<AtomicBool>,
    }

    impl PendingMcpCall {
        /// Atomically claims this call for UI-thread execution.
        /// Returns `false` if the HTTP worker already fell back to the background bridge.
        pub fn try_claim(&self) -> bool {
            !self.claimed.swap(true, Ordering::AcqRel)
        }

        pub fn respond(self, res: Result<Value, String>) {
            let _ = self.reply_tx.send(res);
        }
    }

    #[derive(Default)]
    struct McpBridgeState {
        doc_id: u64,
        is_new_document: bool,
        last_sync_key: Option<McpSyncKey>,
        project: Option<Project>,
        pending_undo_snap: Option<HistorySnapshot>,
        bg_undo_stack: Vec<HistorySnapshot>,
        bg_redo_stack: Vec<HistorySnapshot>,
        dirty_for_ui: bool,
    }

    fn project_from_snapshot(snap: HistorySnapshot) -> Project {
        let mut proj = Project::new(snap.metadata);
        proj.atlas_rgba = snap.atlas_rgba;
        proj.sync_active_layer();
        proj.active_frame = snap
            .active_frame
            .min((proj.metadata.frame_count as usize).saturating_sub(1));
        proj
    }

    struct ActiveClientGuard(Arc<AtomicUsize>);

    impl Drop for ActiveClientGuard {
        fn drop(&mut self) {
            self.0.fetch_sub(1, Ordering::Relaxed);
        }
    }

    pub struct McpServerHandle {
        port: u16,
        stop_flag: Arc<AtomicBool>,
        join: Option<JoinHandle<()>>,
        rx: mpsc::Receiver<PendingMcpCall>,
        log_rx: mpsc::Receiver<McpLogEntry>,
        bridge: Arc<Mutex<McpBridgeState>>,
    }

    impl McpServerHandle {
        pub fn is_supported() -> bool {
            true
        }

        pub fn start(
            port: u16,
            auth_token: String,
            egui_ctx: egui::Context,
        ) -> Result<Self, String> {
            let listener = TcpListener::bind(("127.0.0.1", port))
                .map_err(|e| format!("Failed to bind 127.0.0.1:{port}: {e}"))?;
            let bound_port = listener
                .local_addr()
                .map(|addr| addr.port())
                .unwrap_or(port);
            listener
                .set_nonblocking(true)
                .map_err(|e| format!("Failed to configure listener: {e}"))?;

            let stop_flag = Arc::new(AtomicBool::new(false));
            let stop_clone = Arc::clone(&stop_flag);
            let (tx, rx) = mpsc::channel::<PendingMcpCall>();
            let (log_tx, log_rx) = mpsc::channel::<McpLogEntry>();
            let bridge = Arc::new(Mutex::new(McpBridgeState::default()));
            let bridge_for_thread = Arc::clone(&bridge);
            let active_clients = Arc::new(AtomicUsize::new(0));
            let session_nonce = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            let session_id = Arc::new(format!("onianvil-{bound_port}-{session_nonce:x}"));
            let auth_token = Arc::new(auth_token);

            let join = thread::spawn(move || {
                while !stop_clone.load(Ordering::Relaxed) {
                    match listener.accept() {
                        Ok((mut stream, _)) => {
                            // Accepted sockets on Windows inherit non-blocking mode from the listener.
                            let _ = stream.set_nonblocking(false);
                            let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                            let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));
                            let prev = active_clients.fetch_add(1, Ordering::Relaxed);
                            if prev >= MAX_CONCURRENT_CLIENTS {
                                active_clients.fetch_sub(1, Ordering::Relaxed);
                                write_http_response(
                                    &mut stream,
                                    "503 Service Unavailable",
                                    "application/json",
                                    "{\"error\":\"Too many concurrent MCP connections\"}",
                                    &[],
                                );
                                continue;
                            }
                            let guard = ActiveClientGuard(Arc::clone(&active_clients));
                            let auth = Arc::clone(&auth_token);
                            let session = Arc::clone(&session_id);
                            let tx_clone = tx.clone();
                            let log_tx_clone = log_tx.clone();
                            let ctx_clone = egui_ctx.clone();
                            let bridge_clone = Arc::clone(&bridge_for_thread);
                            let _ = thread::Builder::new()
                                .name("onianvil-mcp-client".to_string())
                                .spawn(move || {
                                    let _guard = guard;
                                    handle_http_client(
                                        &mut stream,
                                        &auth,
                                        &session,
                                        &tx_clone,
                                        &log_tx_clone,
                                        &ctx_clone,
                                        &bridge_clone,
                                    );
                                });
                        }
                        Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                            thread::sleep(Duration::from_millis(15));
                        }
                        Err(_) => {
                            thread::sleep(Duration::from_millis(50));
                        }
                    }
                }
            });

            Ok(Self {
                port: bound_port,
                stop_flag,
                join: Some(join),
                rx,
                log_rx,
                bridge,
            })
        }

        pub fn port(&self) -> u16 {
            self.port
        }

        pub fn sync_from_ui_if_changed<F>(
            &self,
            key: McpSyncKey,
            force: bool,
            make_snap: F,
        ) where
            F: FnOnce() -> HistorySnapshot,
        {
            if let Ok(mut guard) = self.bridge.lock() {
                if guard.dirty_for_ui {
                    return;
                }
                if !force && guard.last_sync_key == Some(key) && guard.project.is_some() {
                    return;
                }
                guard.doc_id = key.doc_id;
                guard.last_sync_key = Some(key);
                guard.project = Some(project_from_snapshot(make_snap()));
            }
        }

        pub fn clear_ui_project(&self) {
            if let Ok(mut guard) = self.bridge.lock() {
                if !guard.dirty_for_ui {
                    guard.last_sync_key = None;
                    guard.project = None;
                }
            }
        }

        pub fn take_background_mutation(&self) -> Option<McpBackgroundMutation> {
            let mut guard = self.bridge.lock().ok()?;
            if !guard.dirty_for_ui {
                return None;
            }
            guard.dirty_for_ui = false;
            let is_new_document = guard.is_new_document;
            guard.is_new_document = false;
            guard.last_sync_key = None;
            guard.bg_undo_stack.clear();
            guard.bg_redo_stack.clear();
            let pre_undo_snapshot = guard.pending_undo_snap.take();
            let proj = guard.project.as_ref()?;
            Some(McpBackgroundMutation {
                doc_id: guard.doc_id,
                is_new_document,
                updated_snapshot: proj.current_snapshot(),
                pre_undo_snapshot,
            })
        }

        pub fn drain_calls(&self) -> Vec<PendingMcpCall> {
            let mut out = Vec::new();
            while let Ok(item) = self.rx.try_recv() {
                out.push(item);
            }
            out
        }

        pub fn drain_logs(&self) -> Vec<McpLogEntry> {
            let mut out = Vec::new();
            while let Ok(item) = self.log_rx.try_recv() {
                out.push(item);
            }
            out
        }

        pub fn stop(&mut self) {
            self.stop_flag.store(true, Ordering::Relaxed);
            if let Some(j) = self.join.take() {
                let _ = j.join();
            }
        }
    }

    impl Drop for McpServerHandle {
        fn drop(&mut self) {
            self.stop();
        }
    }

    fn write_http_response(
        stream: &mut TcpStream,
        status: &str,
        content_type: &str,
        body: &str,
        extra_headers: &[(&str, &str)],
    ) {
        let mut extra = String::new();
        for (k, v) in extra_headers {
            extra.push_str(k);
            extra.push_str(": ");
            extra.push_str(v);
            extra.push_str("\r\n");
        }
        let resp = format!(
            "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\nAccess-Control-Allow-Headers: Content-Type, Authorization, Accept, Mcp-Session-Id\r\nAccess-Control-Expose-Headers: Mcp-Session-Id\r\nAccess-Control-Allow-Methods: POST, GET, DELETE, OPTIONS\r\n{extra}Connection: close\r\n\r\n{body}",
            body.len()
        );
        let _ = stream.write_all(resp.as_bytes());
        let _ = stream.flush();
        let _ = stream.shutdown(Shutdown::Write);
    }

    /// Reads an HTTP/1.1 `Transfer-Encoding: chunked` body from `reader`, starting with
    /// any already-buffered bytes `initial` that arrived after the header terminator.
    pub(super) fn read_chunked_body<R: Read>(
        reader: &mut R,
        initial: &[u8],
        max_bytes: usize,
    ) -> Result<Vec<u8>, String> {
        let mut buf = initial.to_vec();
        let mut cursor = 0usize;
        let mut out = Vec::new();
        let mut tmp = [0u8; 2048];

        let ensure_crlf = |buf: &mut Vec<u8>,
                           cursor: usize,
                           reader: &mut R,
                           tmp: &mut [u8; 2048]|
         -> Result<usize, String> {
            loop {
                if let Some(rel) = buf[cursor..].windows(2).position(|w| w == b"\r\n") {
                    return Ok(cursor + rel);
                }
                if buf.len().saturating_sub(cursor) > 16384 {
                    return Err("Chunk header line too long".to_string());
                }
                match reader.read(tmp) {
                    Ok(0) => return Err("Unexpected EOF in chunked body".to_string()),
                    Ok(n) => buf.extend_from_slice(&tmp[..n]),
                    Err(e) => return Err(format!("Failed reading chunked body: {e}")),
                }
            }
        };

        loop {
            let line_end = ensure_crlf(&mut buf, cursor, reader, &mut tmp)?;
            let size_line = std::str::from_utf8(&buf[cursor..line_end])
                .map_err(|_| "Invalid UTF-8 in chunk size".to_string())?;
            let size_hex = size_line.split(';').next().unwrap_or("").trim();
            let chunk_size = usize::from_str_radix(size_hex, 16)
                .map_err(|_| format!("Invalid chunk size '{size_hex}'"))?;
            cursor = line_end + 2;

            if chunk_size == 0 {
                // Consume optional trailer headers until terminating CRLF (or clean EOF).
                loop {
                    match ensure_crlf(&mut buf, cursor, reader, &mut tmp) {
                        Ok(trailer_end) if trailer_end == cursor => break,
                        Ok(trailer_end) => cursor = trailer_end + 2,
                        Err(_) => break,
                    }
                }
                return Ok(out);
            }

            if out.len().saturating_add(chunk_size) > max_bytes {
                return Err("Body too large".to_string());
            }

            let needed_end = cursor
                .checked_add(chunk_size)
                .and_then(|v| v.checked_add(2))
                .ok_or_else(|| "Body too large".to_string())?;
            while buf.len() < needed_end {
                match reader.read(&mut tmp) {
                    Ok(0) => return Err("Unexpected EOF in chunk data".to_string()),
                    Ok(n) => buf.extend_from_slice(&tmp[..n]),
                    Err(e) => return Err(format!("Failed reading chunk data: {e}")),
                }
            }

            out.extend_from_slice(&buf[cursor..cursor + chunk_size]);
            cursor = needed_end;

            // Compact consumed prefix periodically to keep memory bounded.
            if cursor > 8192 {
                buf.drain(0..cursor);
                cursor = 0;
            }
        }
    }

    fn handle_http_client(
        stream: &mut TcpStream,
        auth_token: &str,
        session_id: &str,
        tx: &mpsc::Sender<PendingMcpCall>,
        log_tx: &mpsc::Sender<McpLogEntry>,
        egui_ctx: &egui::Context,
        bridge: &Arc<Mutex<McpBridgeState>>,
    ) {
        let mut buf = Vec::with_capacity(4096);
        let mut tmp = [0u8; 2048];
        let header_end = loop {
            match stream.read(&mut tmp) {
                Ok(0) => return,
                Ok(n) => {
                    buf.extend_from_slice(&tmp[..n]);
                    if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                        break pos + 4;
                    }
                    if buf.len() > MAX_HEADER_BYTES {
                        write_http_response(
                            stream,
                            "413 Payload Too Large",
                            "text/plain",
                            "Headers too large",
                            &[],
                        );
                        return;
                    }
                }
                Err(_) => return,
            }
        };

        let header_str = String::from_utf8_lossy(&buf[..header_end]).to_string();
        let mut lines = header_str.lines();
        let req_line = lines.next().unwrap_or_default();
        let mut parts = req_line.split_whitespace();
        let http_method = parts.next().unwrap_or_default();
        let path = parts.next().unwrap_or("/");

        if http_method == "OPTIONS" {
            write_http_response(stream, "204 No Content", "text/plain", "", &[]);
            return;
        }

        if http_method == "GET" && path == "/health" {
            write_http_response(
                stream,
                "200 OK",
                "application/json",
                "{\"status\":\"ok\",\"server\":\"onianvil-mcp\"}",
                &[],
            );
            return;
        }

        let mut content_len = 0usize;
        let mut is_chunked = false;
        let mut expect_100_continue = false;
        let mut auth_header = String::new();
        for line in lines {
            if let Some((k, v)) = line.split_once(':') {
                let val = v.trim();
                if k.eq_ignore_ascii_case("content-length") {
                    content_len = val.parse().unwrap_or(0);
                } else if k.eq_ignore_ascii_case("transfer-encoding") {
                    is_chunked = val
                        .split(',')
                        .any(|part| part.trim().eq_ignore_ascii_case("chunked"));
                } else if k.eq_ignore_ascii_case("expect") {
                    expect_100_continue = val.eq_ignore_ascii_case("100-continue");
                } else if k.eq_ignore_ascii_case("authorization") {
                    auth_header = val.to_string();
                }
            }
        }

        if !auth_token.is_empty() {
            let expected = format!("Bearer {auth_token}");
            if auth_header != expected {
                let _ = log_tx.send(McpLogEntry {
                    method: "AUTH".to_string(),
                    detail: "Rejected unauthorized request".to_string(),
                    ok: false,
                });
                write_http_response(
                    stream,
                    "401 Unauthorized",
                    "application/json",
                    "{\"error\":\"Unauthorized\"}",
                    &[],
                );
                return;
            }
        }

        if http_method == "DELETE" {
            write_http_response(
                stream,
                "204 No Content",
                "text/plain",
                "",
                &[("Mcp-Session-Id", session_id)],
            );
            return;
        }

        if http_method != "POST" {
            write_http_response(
                stream,
                "405 Method Not Allowed",
                "application/json",
                "{\"error\":\"Use POST /mcp for JSON-RPC requests\"}",
                &[("Allow", "POST, DELETE, OPTIONS")],
            );
            return;
        }

        if !is_chunked && content_len > MAX_BODY_BYTES {
            write_http_response(
                stream,
                "413 Payload Too Large",
                "text/plain",
                "Body too large",
                &[],
            );
            return;
        }

        // Honor HTTP/1.1 Expect: 100-continue so clients like PowerShell Invoke-WebRequest
        // or curl (>1KB payloads) proceed to send the request body immediately.
        if expect_100_continue && buf.len() <= header_end {
            let _ = stream.write_all(b"HTTP/1.1 100 Continue\r\n\r\n");
            let _ = stream.flush();
        }

        let body_bytes: Vec<u8> = if is_chunked {
            match read_chunked_body(stream, &buf[header_end..], MAX_BODY_BYTES) {
                Ok(bytes) => bytes,
                Err(err) if err == "Body too large" => {
                    write_http_response(
                        stream,
                        "413 Payload Too Large",
                        "text/plain",
                        "Body too large",
                        &[],
                    );
                    return;
                }
                Err(err) => {
                    write_http_response(
                        stream,
                        "400 Bad Request",
                        "application/json",
                        &json!({ "error": err }).to_string(),
                        &[],
                    );
                    return;
                }
            }
        } else {
            while buf.len() < header_end + content_len {
                match stream.read(&mut tmp) {
                    Ok(0) => break,
                    Ok(n) => buf.extend_from_slice(&tmp[..n]),
                    Err(_) => break,
                }
            }
            buf[header_end..(header_end + content_len).min(buf.len())].to_vec()
        };

        let body_str = String::from_utf8_lossy(&body_bytes);

        let rpc_resp = handle_mcp_jsonrpc(&body_str, |call| {
            let tool_name = call.name.clone();
            let (reply_tx, reply_rx) = mpsc::channel();
            let claimed = Arc::new(AtomicBool::new(false));
            let sent_to_ui = tx
                .send(PendingMcpCall {
                    call: call.clone(),
                    reply_tx,
                    claimed: Arc::clone(&claimed),
                })
                .is_ok();

            let mut res: Option<Result<Value, String>> = None;
            if sent_to_ui {
                let ui_deadline = Instant::now() + Duration::from_millis(300);
                loop {
                    egui_ctx.request_repaint_of(egui::ViewportId::ROOT);
                    egui_ctx.request_repaint();
                    let remaining = ui_deadline.saturating_duration_since(Instant::now());
                    if remaining.is_zero() {
                        break;
                    }
                    match reply_rx.recv_timeout(remaining.min(Duration::from_millis(50))) {
                        Ok(r) => {
                            res = Some(r);
                            break;
                        }
                        Err(mpsc::RecvTimeoutError::Timeout) => continue,
                        Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    }
                }
            }

            let res = if let Some(r) = res {
                r
            } else if !claimed.swap(true, Ordering::AcqRel) {
                // UI thread did not tick within 300ms (window minimized/occluded):
                // execute directly on the synced background bridge so AI agents never time out.
                match bridge.lock() {
                    Ok(mut guard) => {
                        if call.name == "list_palettes" {
                            Ok(mcp_list_palettes_json())
                        } else if call.name == "new_project" {
                            match build_project_from_mcp_args(&call.arguments) {
                                Ok((proj, summary)) => {
                                    guard.project = Some(proj);
                                    guard.is_new_document = true;
                                    guard.pending_undo_snap = None;
                                    guard.bg_undo_stack.clear();
                                    guard.bg_redo_stack.clear();
                                    guard.last_sync_key = None;
                                    guard.dirty_for_ui = true;
                                    egui_ctx.request_repaint_of(egui::ViewportId::ROOT);
                                    Ok(summary)
                                }
                                Err(err) => Err(err),
                            }
                        } else if call.name == "undo" {
                            if let Some(prev) = guard.bg_undo_stack.pop() {
                                if let Some(cur_snap) =
                                    guard.project.as_ref().map(|c| c.current_snapshot())
                                {
                                    guard.bg_redo_stack.push(cur_snap);
                                }
                                guard.project = Some(project_from_mcp_snapshot(prev));
                                guard.dirty_for_ui = true;
                                egui_ctx.request_repaint_of(egui::ViewportId::ROOT);
                                Ok(json!({
                                    "undone": true,
                                    "can_undo": !guard.bg_undo_stack.is_empty(),
                                    "can_redo": !guard.bg_redo_stack.is_empty(),
                                }))
                            } else if guard.project.is_some() {
                                Ok(json!({
                                    "undone": false,
                                    "can_undo": false,
                                    "can_redo": !guard.bg_redo_stack.is_empty(),
                                }))
                            } else {
                                Err("No active project open in OniAnvil".to_string())
                            }
                        } else if call.name == "redo" {
                            if let Some(next) = guard.bg_redo_stack.pop() {
                                if let Some(cur_snap) =
                                    guard.project.as_ref().map(|c| c.current_snapshot())
                                {
                                    guard.bg_undo_stack.push(cur_snap);
                                }
                                guard.project = Some(project_from_mcp_snapshot(next));
                                guard.dirty_for_ui = true;
                                egui_ctx.request_repaint_of(egui::ViewportId::ROOT);
                                Ok(json!({
                                    "redone": true,
                                    "can_undo": !guard.bg_undo_stack.is_empty(),
                                    "can_redo": !guard.bg_redo_stack.is_empty(),
                                }))
                            } else if guard.project.is_some() {
                                Ok(json!({
                                    "redone": false,
                                    "can_undo": !guard.bg_undo_stack.is_empty(),
                                    "can_redo": false,
                                }))
                            } else {
                                Err("No active project open in OniAnvil".to_string())
                            }
                        } else {
                            let exec_res = if let Some(proj) = guard.project.as_mut() {
                                let pre_snap = proj.current_snapshot();
                                Some((pre_snap, execute_mcp_tool_on_project(proj, &call)))
                            } else {
                                None
                            };
                            match exec_res {
                                Some((pre_snap, Ok((val, mutated)))) => {
                                    if mutated {
                                        if !guard.is_new_document
                                            && guard.pending_undo_snap.is_none()
                                        {
                                            guard.pending_undo_snap = Some(pre_snap.clone());
                                        }
                                        guard.bg_undo_stack.push(pre_snap);
                                        if guard.bg_undo_stack.len() > 32 {
                                            guard.bg_undo_stack.remove(0);
                                        }
                                        guard.bg_redo_stack.clear();
                                        guard.dirty_for_ui = true;
                                        egui_ctx.request_repaint_of(egui::ViewportId::ROOT);
                                    }
                                    Ok(val)
                                }
                                Some((_, Err(err))) => Err(err),
                                None => Err("No active project open in OniAnvil".to_string()),
                            }
                        }
                    }
                    Err(_) => Err("Failed to lock MCP project bridge".to_string()),
                }
            } else {
                // UI thread just claimed the call — wait for its reply.
                reply_rx
                    .recv_timeout(Duration::from_secs(3))
                    .unwrap_or_else(|_| Err("Timed out waiting for OniAnvil UI thread".to_string()))
            };

            let _ = log_tx.send(McpLogEntry {
                method: format!("tools/call:{tool_name}"),
                detail: if res.is_ok() {
                    "OK".to_string()
                } else {
                    res.as_ref().err().cloned().unwrap_or_default()
                },
                ok: res.is_ok(),
            });
            res
        });

        let session_headers = [("Mcp-Session-Id", session_id)];
        if rpc_resp.is_empty() {
            write_http_response(
                stream,
                "202 Accepted",
                "application/json",
                "",
                &session_headers,
            );
        } else {
            write_http_response(
                stream,
                "200 OK",
                "application/json",
                &rpc_resp,
                &session_headers,
            );
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod wasm_stub {
    use super::*;

    pub struct PendingMcpCall {
        pub call: McpToolCall,
    }

    impl PendingMcpCall {
        pub fn try_claim(&self) -> bool {
            false
        }

        pub fn respond(self, _res: Result<Value, String>) {}
    }

    pub struct McpServerHandle;

    impl McpServerHandle {
        pub fn is_supported() -> bool {
            false
        }

        pub fn start(
            _port: u16,
            _auth_token: String,
            _egui_ctx: egui::Context,
        ) -> Result<Self, String> {
            Err("Built-in MCP server is only available in desktop builds.".to_string())
        }

        pub fn port(&self) -> u16 {
            DEFAULT_MCP_PORT
        }

        pub fn sync_from_ui_if_changed<F>(
            &self,
            _key: McpSyncKey,
            _force: bool,
            _make_snap: F,
        ) where
            F: FnOnce() -> HistorySnapshot,
        {
        }

        pub fn clear_ui_project(&self) {}

        pub fn take_background_mutation(&self) -> Option<McpBackgroundMutation> {
            None
        }

        pub fn drain_calls(&self) -> Vec<PendingMcpCall> {
            Vec::new()
        }

        pub fn drain_logs(&self) -> Vec<McpLogEntry> {
            Vec::new()
        }

        pub fn stop(&mut self) {}
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub use desktop::McpServerHandle;
#[cfg(target_arch = "wasm32")]
pub use wasm_stub::McpServerHandle;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::metadata::ProjectMetadata;

    #[test]
    fn test_mcp_jsonrpc_initialize_and_tools_list() {
        let init_req = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#;
        let init_resp: Value =
            serde_json::from_str(&handle_mcp_jsonrpc(init_req, |_| unreachable!())).unwrap();
        assert_eq!(init_resp["id"], 1);
        assert_eq!(init_resp["result"]["serverInfo"]["name"], "onianvil-mcp");

        let list_req = r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#;
        let list_resp: Value =
            serde_json::from_str(&handle_mcp_jsonrpc(list_req, |_| unreachable!())).unwrap();
        let tools = list_resp["result"]["tools"].as_array().unwrap();
        assert!(tools.len() >= 8);
    }

    #[test]
    fn test_mcp_tools_call_set_pixels_and_get_project_info_roundtrip() {
        let mut proj = Project::new(ProjectMetadata::default());
        let call_req = r##"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"set_pixels","arguments":{"frame":0,"pixels":[{"x":4,"y":5,"color":"#FF8800"}]}}}"##;
        let resp_str = handle_mcp_jsonrpc(call_req, |call| {
            execute_mcp_tool_on_project(&mut proj, &call).map(|(v, _)| v)
        });
        let resp: Value = serde_json::from_str(&resp_str).unwrap();
        assert_eq!(resp["result"]["isError"], false);

        // Verify pixel actually landed in frame 0
        let get_req = r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"get_frame_pixels","arguments":{"frame":0}}}"#;
        let get_str = handle_mcp_jsonrpc(get_req, |call| {
            execute_mcp_tool_on_project(&mut proj, &call).map(|(v, _)| v)
        });
        let get_val: Value = serde_json::from_str(&get_str).unwrap();
        let text = get_val["result"]["content"][0]["text"].as_str().unwrap();
        let inner: Value = serde_json::from_str(text).unwrap();
        assert_eq!(inner["count"], 1);
        assert_eq!(inner["pixels"][0]["x"], 4);
        assert_eq!(inner["pixels"][0]["y"], 5);
        assert_eq!(inner["pixels"][0]["color"], "#FF8800FF");
    }

    #[test]
    fn test_mcp_invalid_json_returns_parse_error() {
        let resp: Value =
            serde_json::from_str(&handle_mcp_jsonrpc("{bad json", |_| unreachable!())).unwrap();
        assert_eq!(resp["error"]["code"], -32700);
    }

    #[test]
    fn test_mcp_protocol_version_negotiation_and_notifications() {
        let init_2025 = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26"}}"#;
        let resp_2025: Value =
            serde_json::from_str(&handle_mcp_jsonrpc(init_2025, |_| unreachable!())).unwrap();
        assert_eq!(resp_2025["result"]["protocolVersion"], "2025-03-26");

        let init_2024 = r#"{"jsonrpc":"2.0","id":2,"method":"initialize","params":{"protocolVersion":"2024-11-05"}}"#;
        let resp_2024: Value =
            serde_json::from_str(&handle_mcp_jsonrpc(init_2024, |_| unreachable!())).unwrap();
        assert_eq!(resp_2024["result"]["protocolVersion"], "2024-11-05");

        let notif = r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#;
        assert!(handle_mcp_jsonrpc(notif, |_| unreachable!()).is_empty());

        let cancel = r#"{"jsonrpc":"2.0","method":"notifications/cancelled","params":{"requestId":1}}"#;
        assert!(handle_mcp_jsonrpc(cancel, |_| unreachable!()).is_empty());
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn test_mcp_http_expect_100_continue_roundtrip() {
        use std::io::{Read, Write};
        use std::net::TcpStream;
        use std::time::Duration;

        let mut server =
            McpServerHandle::start(0, String::new(), egui::Context::default()).unwrap();
        let port = server.port();

        let body = r#"{"jsonrpc":"2.0","id":10,"method":"initialize","params":{"protocolVersion":"2025-03-26"}}"#;
        let headers = format!(
            "POST /mcp HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\nExpect: 100-continue\r\nContent-Length: {}\r\n\r\n",
            body.len()
        );

        let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        stream.write_all(headers.as_bytes()).unwrap();
        stream.flush().unwrap();

        // Server must reply with 100 Continue before we send the body.
        let mut interim = [0u8; 64];
        let n = stream.read(&mut interim).unwrap();
        let interim_str = String::from_utf8_lossy(&interim[..n]);
        assert!(
            interim_str.starts_with("HTTP/1.1 100 Continue"),
            "Expected 100 Continue, got: {interim_str}"
        );

        stream.write_all(body.as_bytes()).unwrap();
        stream.flush().unwrap();

        let mut resp = String::new();
        stream.read_to_string(&mut resp).unwrap();
        assert!(resp.starts_with("HTTP/1.1 200 OK"), "Got: {resp}");
        assert!(resp.contains("Mcp-Session-Id: "), "Missing session header: {resp}");
        assert!(resp.contains("\"onianvil-mcp\""), "Got: {resp}");

        server.stop();
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn test_mcp_http_chunked_transfer_encoding_roundtrip() {
        use std::io::{Read, Write};
        use std::net::TcpStream;
        use std::time::Duration;

        let mut server =
            McpServerHandle::start(0, String::new(), egui::Context::default()).unwrap();
        let port = server.port();

        let part1 = r#"{"jsonrpc":"2.0","id":11,"#;
        let part2 = r#""method":"tools/list","params":{}}"#;
        let req = format!(
            "POST /mcp HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\nTransfer-Encoding: chunked\r\n\r\n{:x}\r\n{part1}\r\n{:x}\r\n{part2}\r\n0\r\n\r\n",
            part1.len(),
            part2.len()
        );

        let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        stream.write_all(req.as_bytes()).unwrap();
        stream.flush().unwrap();

        let mut resp = String::new();
        stream.read_to_string(&mut resp).unwrap();
        assert!(resp.starts_with("HTTP/1.1 200 OK"), "Got: {resp}");
        assert!(resp.contains("\"get_project_info\""), "Got: {resp}");

        server.stop();
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn test_mcp_http_methods_health_delete_and_405() {
        use std::io::{Read, Write};
        use std::net::TcpStream;
        use std::time::Duration;

        let mut server =
            McpServerHandle::start(0, String::new(), egui::Context::default()).unwrap();
        let port = server.port();

        let send = |raw: &str| -> String {
            let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
            s.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
            s.write_all(raw.as_bytes()).unwrap();
            s.flush().unwrap();
            let mut out = String::new();
            s.read_to_string(&mut out).unwrap();
            out
        };

        let health = send(&format!(
            "GET /health HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n"
        ));
        assert!(health.starts_with("HTTP/1.1 200 OK"), "Got: {health}");

        let get_mcp = send(&format!(
            "GET /mcp HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n"
        ));
        assert!(
            get_mcp.starts_with("HTTP/1.1 405 Method Not Allowed"),
            "Got: {get_mcp}"
        );

        let del_mcp = send(&format!(
            "DELETE /mcp HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n"
        ));
        assert!(
            del_mcp.starts_with("HTTP/1.1 204 No Content"),
            "Got: {del_mcp}"
        );

        server.stop();
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn test_mcp_http_concurrent_tools_call_does_not_block_health() {
        use std::io::{Read, Write};
        use std::net::TcpStream;
        use std::time::{Duration, Instant};

        let mut server =
            McpServerHandle::start(0, String::new(), egui::Context::default()).unwrap();
        let port = server.port();

        let client_handle = std::thread::spawn(move || {
            let body = r#"{"jsonrpc":"2.0","id":12,"method":"tools/call","params":{"name":"get_project_info","arguments":{}}}"#;
            let req = format!(
                "POST /mcp HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            );
            let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
            s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            s.write_all(req.as_bytes()).unwrap();
            s.flush().unwrap();
            let mut out = String::new();
            s.read_to_string(&mut out).unwrap();
            out
        });

        // Wait until the tools/call arrives in the UI queue.
        let start = Instant::now();
        let pending = loop {
            let calls = server.drain_calls();
            if !calls.is_empty() {
                break calls;
            }
            assert!(
                start.elapsed() < Duration::from_secs(2),
                "Timed out waiting for pending MCP call"
            );
            std::thread::sleep(Duration::from_millis(10));
        };

        // While tools/call is still waiting for the UI thread, /health must respond immediately.
        let mut health_stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
        health_stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        health_stream
            .write_all(format!("GET /health HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n").as_bytes())
            .unwrap();
        health_stream.flush().unwrap();
        let mut health_resp = String::new();
        health_stream.read_to_string(&mut health_resp).unwrap();
        assert!(
            health_resp.starts_with("HTTP/1.1 200 OK"),
            "Health blocked by tools/call: {health_resp}"
        );

        // Now complete the pending call on a test Project.
        let mut proj = Project::new(ProjectMetadata::default());
        for p in pending {
            let res = execute_mcp_tool_on_project(&mut proj, &p.call).map(|(v, _)| v);
            p.respond(res);
        }

        let tool_resp = client_handle.join().unwrap();
        assert!(tool_resp.starts_with("HTTP/1.1 200 OK"), "Got: {tool_resp}");
        assert!(tool_resp.contains("frame_count"), "Got: {tool_resp}");

        server.stop();
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn test_mcp_http_background_bridge_executes_when_ui_thread_idle() {
        use std::io::{Read, Write};
        use std::net::TcpStream;
        use std::time::Duration;

        let mut server =
            McpServerHandle::start(0, String::new(), egui::Context::default()).unwrap();
        let port = server.port();

        let proj = Project::new(ProjectMetadata::default());
        let key = McpSyncKey {
            doc_id: 42,
            undo_len: 0,
            redo_len: 0,
            active_layer: 0,
            active_frame: 0,
            layer_count: 1,
            frame_count: 4,
            has_unsaved_changes: false,
        };
        server.sync_from_ui_if_changed(key, true, || proj.current_snapshot());

        let post_rpc = |body: &str| -> String {
            let req = format!(
                "POST /mcp HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            );
            let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
            s.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
            s.write_all(req.as_bytes()).unwrap();
            s.flush().unwrap();
            let mut out = String::new();
            s.read_to_string(&mut out).unwrap();
            out
        };

        // UI thread never calls drain_calls() — calls must succeed via background bridge!
        let add_layer_resp = post_rpc(
            r#"{"jsonrpc":"2.0","id":20,"method":"tools/call","params":{"name":"add_layer","arguments":{"name":"MCP BG"}}}"#,
        );
        assert!(add_layer_resp.starts_with("HTTP/1.1 200 OK"), "Got: {add_layer_resp}");
        assert!(add_layer_resp.contains("MCP BG"), "Got: {add_layer_resp}");

        let set_px_resp = post_rpc(
            r##"{"jsonrpc":"2.0","id":21,"method":"tools/call","params":{"name":"set_pixels","arguments":{"frame":0,"pixels":[{"x":2,"y":3,"color":"#00FF88"}]}}}"##,
        );
        assert!(set_px_resp.starts_with("HTTP/1.1 200 OK"), "Got: {set_px_resp}");
        assert!(set_px_resp.contains("\"isError\":false"), "Got: {set_px_resp}");

        let get_px_resp = post_rpc(
            r#"{"jsonrpc":"2.0","id":22,"method":"tools/call","params":{"name":"get_frame_pixels","arguments":{"frame":0}}}"#,
        );
        assert!(get_px_resp.starts_with("HTTP/1.1 200 OK"), "Got: {get_px_resp}");
        assert!(get_px_resp.contains("#00FF88FF"), "Got: {get_px_resp}");

        // Simulate UI waking up: queued calls must already be claimed, and background mutation ready.
        for stale in server.drain_calls() {
            assert!(!stale.try_claim(), "Fallback-executed call must not be re-claimed");
        }
        let bg = server
            .take_background_mutation()
            .expect("Expected pending background mutation");
        assert_eq!(bg.doc_id, 42);
        assert!(!bg.is_new_document);
        assert!(bg.pre_undo_snapshot.is_some());
        assert_eq!(bg.updated_snapshot.metadata.layers.len(), 2);
        assert_eq!(bg.updated_snapshot.metadata.layers[1].name, "MCP BG");

        server.stop();
    }

    #[test]
    fn test_mcp_new_project_and_animation_management_tools() {
        let (mut proj, summary) = build_project_from_mcp_args(&json!({
            "name": "calico_walk",
            "width": 32,
            "height": 32,
            "frame_count": 8,
            "fps": 12
        }))
        .unwrap();
        assert_eq!(summary["project_name"], "calico_walk");
        assert_eq!(proj.metadata.frame_width, 32);
        assert_eq!(proj.metadata.frame_height, 32);
        assert_eq!(proj.metadata.frame_count, 8);
        assert_eq!(proj.metadata.fps, 12);

        // set_fps
        let (fps_val, mutated) = execute_mcp_tool_on_project(
            &mut proj,
            &McpToolCall {
                name: "set_fps".to_string(),
                arguments: json!({ "fps": 10 }),
            },
        )
        .unwrap();
        assert!(mutated);
        assert_eq!(fps_val["fps"], 10);
        assert_eq!(proj.metadata.fps, 10);

        // select_frame
        let (sf_val, mutated) = execute_mcp_tool_on_project(
            &mut proj,
            &McpToolCall {
                name: "select_frame".to_string(),
                arguments: json!({ "frame": 3 }),
            },
        )
        .unwrap();
        assert!(!mutated);
        assert_eq!(sf_val["active_frame"], 3);
        assert_eq!(proj.active_frame, 3);

        // add_layer + select_layer by index and by name
        execute_mcp_tool_on_project(
            &mut proj,
            &McpToolCall {
                name: "add_layer".to_string(),
                arguments: json!({ "name": "Shadows" }),
            },
        )
        .unwrap();
        let (sl_idx, _) = execute_mcp_tool_on_project(
            &mut proj,
            &McpToolCall {
                name: "select_layer".to_string(),
                arguments: json!({ "index": 0 }),
            },
        )
        .unwrap();
        assert_eq!(sl_idx["active_layer"], 0);
        let (sl_name, _) = execute_mcp_tool_on_project(
            &mut proj,
            &McpToolCall {
                name: "select_layer".to_string(),
                arguments: json!({ "name": "Shadows" }),
            },
        )
        .unwrap();
        assert_eq!(sl_name["active_layer"], 1);

        // set_animation_tag
        let (_, mutated) = execute_mcp_tool_on_project(
            &mut proj,
            &McpToolCall {
                name: "set_animation_tag".to_string(),
                arguments: json!({
                    "name": "walk",
                    "start_frame": 0,
                    "end_frame": 7,
                    "direction": "pingpong"
                }),
            },
        )
        .unwrap();
        assert!(mutated);
        let walk_tag = proj
            .metadata
            .tags
            .iter()
            .find(|t| t.name == "walk")
            .unwrap();
        assert_eq!(walk_tag.start_frame, 0);
        assert_eq!(walk_tag.end_frame, 7);
        assert_eq!(walk_tag.direction, TagDirection::PingPong);

        // delete_frame
        let (del_val, mutated) = execute_mcp_tool_on_project(
            &mut proj,
            &McpToolCall {
                name: "delete_frame".to_string(),
                arguments: json!({ "frame": 7 }),
            },
        )
        .unwrap();
        assert!(mutated);
        assert_eq!(del_val["frame_count"], 7);
        assert_eq!(proj.metadata.frame_count, 7);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn test_mcp_http_new_project_works_with_no_open_document_on_background_bridge() {
        use std::io::{Read, Write};
        use std::net::TcpStream;
        use std::time::Duration;

        let mut server =
            McpServerHandle::start(0, String::new(), egui::Context::default()).unwrap();
        let port = server.port();

        let post_rpc = |body: &str| -> String {
            let req = format!(
                "POST /mcp HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            );
            let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
            s.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
            s.write_all(req.as_bytes()).unwrap();
            s.flush().unwrap();
            let mut out = String::new();
            s.read_to_string(&mut out).unwrap();
            out
        };

        // Start with NO open project at all: new_project must create one on the background bridge.
        let create_resp = post_rpc(
            r#"{"jsonrpc":"2.0","id":30,"method":"tools/call","params":{"name":"new_project","arguments":{"name":"calico","width":32,"height":32,"frame_count":8,"fps":10}}}"#,
        );
        assert!(create_resp.starts_with("HTTP/1.1 200 OK"), "Got: {create_resp}");
        assert!(create_resp.contains("\"isError\":false"), "Got: {create_resp}");
        assert!(create_resp.contains("calico"), "Got: {create_resp}");

        // Follow-up draw call immediately works on the newly created background project.
        let px_resp = post_rpc(
            r##"{"jsonrpc":"2.0","id":31,"method":"tools/call","params":{"name":"set_pixels","arguments":{"frame":0,"pixels":[{"x":1,"y":1,"color":"#DF7126"}]}}}"##,
        );
        assert!(px_resp.starts_with("HTTP/1.1 200 OK"), "Got: {px_resp}");
        assert!(px_resp.contains("\"isError\":false"), "Got: {px_resp}");

        let bg = server
            .take_background_mutation()
            .expect("Expected pending new_project background mutation");
        assert!(bg.is_new_document);
        assert_eq!(bg.updated_snapshot.metadata.project_name, "calico");
        assert_eq!(bg.updated_snapshot.metadata.frame_width, 32);
        assert_eq!(bg.updated_snapshot.metadata.frame_height, 32);
        assert_eq!(bg.updated_snapshot.metadata.frame_count, 8);
        assert_eq!(bg.updated_snapshot.metadata.fps, 10);

        server.stop();
    }
}
