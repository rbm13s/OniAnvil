use crate::model::frame::{
    ActionPoint, ActionPointCoord, BlendMode, FrameMeta, FrameTag, LayerMeta, PivotConfig,
    TagDirection,
};
use crate::model::metadata::ProjectMetadata;
use crate::model::project::{build_layer_tree, LayerTreeNode, Project};
use flate2::read::ZlibDecoder;
use image::{Rgba, RgbaImage};
use std::collections::HashMap;
use std::io::Read;

struct Cursor<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    fn remaining(&self) -> usize {
        self.data.len().saturating_sub(self.pos)
    }

    fn skip(&mut self, n: usize) -> Result<(), String> {
        if self.remaining() < n {
            return Err("Unexpected EOF in .aseprite stream".to_string());
        }
        self.pos += n;
        Ok(())
    }

    fn read_u8(&mut self) -> Result<u8, String> {
        if self.remaining() < 1 {
            return Err("Unexpected EOF reading u8".to_string());
        }
        let v = self.data[self.pos];
        self.pos += 1;
        Ok(v)
    }

    fn read_u16(&mut self) -> Result<u16, String> {
        if self.remaining() < 2 {
            return Err("Unexpected EOF reading u16".to_string());
        }
        let v = u16::from_le_bytes([self.data[self.pos], self.data[self.pos + 1]]);
        self.pos += 2;
        Ok(v)
    }

    fn read_i16(&mut self) -> Result<i16, String> {
        Ok(self.read_u16()? as i16)
    }

    fn read_u32(&mut self) -> Result<u32, String> {
        if self.remaining() < 4 {
            return Err("Unexpected EOF reading u32".to_string());
        }
        let v = u32::from_le_bytes([
            self.data[self.pos],
            self.data[self.pos + 1],
            self.data[self.pos + 2],
            self.data[self.pos + 3],
        ]);
        self.pos += 4;
        Ok(v)
    }

    fn read_i32(&mut self) -> Result<i32, String> {
        Ok(self.read_u32()? as i32)
    }

    fn read_bytes(&mut self, len: usize) -> Result<&'a [u8], String> {
        if self.remaining() < len {
            return Err("Unexpected EOF reading byte slice".to_string());
        }
        let slice = &self.data[self.pos..self.pos + len];
        self.pos += len;
        Ok(slice)
    }

    fn read_string(&mut self) -> Result<String, String> {
        let len = self.read_u16()? as usize;
        let bytes = self.read_bytes(len)?;
        Ok(String::from_utf8_lossy(bytes).to_string())
    }
}

#[derive(Clone)]
struct ParsedAseLayer {
    name: String,
    visible: bool,
    locked: bool,
    is_group: bool,
    is_tilemap: bool,
    is_background: bool,
    collapsed: bool,
    child_level: u16,
    blend_mode: BlendMode,
    opacity: f32,
}

const MAX_ASE_LAYERS: usize = 256;
const MAX_ASE_ATLAS_DIM: u32 = 8192;

#[derive(Clone)]
enum CelPayload {
    Image {
        x: i32,
        y: i32,
        w: u32,
        h: u32,
        raw: Vec<u8>,
    },
    Linked {
        src_frame: usize,
    },
}

#[derive(Clone)]
struct ParsedCel {
    layer_idx: usize,
    opacity: u8,
    payload: CelPayload,
}

/// Decodes a binary Aseprite (`.ase` / `.aseprite`) byte stream into an OniAnvil `Project`.
/// Supports 32bpp RGBA, 16bpp Grayscale, and 8bpp Indexed files, nested layer groups, all 16 blend modes,
/// per-frame cel opacities, linked cels, animation tags, palettes, and slices (`origin` / action points).
pub fn decode_aseprite_bytes(data: &[u8], name_hint: Option<&str>) -> Result<Project, String> {
    if data.len() < 128 {
        return Err("File is too small to be a valid .aseprite binary".to_string());
    }
    let mut cur = Cursor::new(data);
    let _file_size = cur.read_u32()?;
    let magic = cur.read_u16()?;
    if magic != 0xA5E0 {
        return Err(format!("Invalid Aseprite magic header: 0x{magic:04X}"));
    }

    let frame_count = cur.read_u16()? as usize;
    let width = cur.read_u16()? as u32;
    let height = cur.read_u16()? as u32;
    let color_depth = cur.read_u16()?;
    let flags = cur.read_u32()?;
    let default_speed = cur.read_u16()?.max(1);
    cur.skip(8)?; // ignored DWORDs
    let transparent_index = cur.read_u8()?;
    cur.skip(3)?;
    let _num_colors = cur.read_u16()?;
    cur.skip(128 - 34)?; // rest of 128-byte header

    if frame_count == 0 || frame_count > 4096 {
        return Err(format!("Unsupported frame count in .aseprite: {frame_count}"));
    }
    if width == 0 || height == 0 || width > 4096 || height > 4096 {
        return Err(format!("Unsupported frame dimensions in .aseprite: {width}x{height}"));
    }
    if !matches!(color_depth, 8 | 16 | 32) {
        return Err(format!("Unsupported Aseprite color depth: {color_depth} bpp"));
    }
    let bpp: usize = (color_depth / 8) as usize;
    let opacity_valid = (flags & 1) != 0;
    let group_opacity_valid = (flags & 2) != 0;

    let mut palette_entries: Vec<[u8; 4]> = vec![[0, 0, 0, 255]; 256];
    let mut palette_count: usize = 0;
    let mut has_new_palette = false;

    let mut ase_layers: Vec<ParsedAseLayer> = Vec::new();
    let mut frame_durations_ms: Vec<u16> = Vec::with_capacity(frame_count);
    let mut frame_cels: Vec<Vec<ParsedCel>> = Vec::with_capacity(frame_count);
    let mut tags: Vec<FrameTag> = Vec::new();
    let mut pivot = PivotConfig {
        origin_x: (width / 2) as i32,
        origin_y: height as i32,
        ..PivotConfig::default()
    };
    let mut action_point_frames: Vec<(usize, ActionPointCoord)> = Vec::new();

    for f_idx in 0..frame_count {
        if cur.remaining() < 16 {
            return Err(format!("Truncated .aseprite file before frame {f_idx}"));
        }
        let frame_start = cur.pos;
        let frame_bytes = cur.read_u32()? as usize;
        if frame_bytes < 16 {
            return Err(format!("Invalid frame size {frame_bytes} at frame {f_idx}"));
        }
        let frame_magic = cur.read_u16()?;
        if frame_magic != 0xF1FA {
            return Err(format!(
                "Invalid frame magic 0x{frame_magic:04X} at frame {f_idx}"
            ));
        }
        let old_chunks = cur.read_u16()? as u32;
        let duration = cur.read_u16()?;
        cur.skip(2)?;
        let new_chunks = cur.read_u32()?;
        let num_chunks = if new_chunks != 0 {
            new_chunks
        } else {
            old_chunks
        };
        let frame_end = frame_start
            .checked_add(frame_bytes)
            .filter(|&end| end <= data.len())
            .ok_or_else(|| format!("Truncated frame {f_idx} in .aseprite file"))?;
        frame_durations_ms.push(if duration == 0 { default_speed } else { duration });

        let mut cels_this_frame = Vec::new();
        for _ in 0..num_chunks {
            if cur.pos + 6 > frame_end {
                return Err(format!("Truncated chunk list in .aseprite frame {f_idx}"));
            }
            let chunk_start = cur.pos;
            let chunk_size = cur.read_u32()? as usize;
            let chunk_type = cur.read_u16()?;
            let chunk_end = chunk_start
                .checked_add(chunk_size)
                .filter(|&end| chunk_size >= 6 && end <= frame_end)
                .ok_or_else(|| format!("Invalid chunk size in .aseprite frame {f_idx}"))?;
            let chunk_data = &data[cur.pos..chunk_end];
            cur.pos = chunk_end;

            match chunk_type {
                // Layer Chunk
                0x2004 => {
                    if ase_layers.len() >= MAX_ASE_LAYERS {
                        return Err(format!(
                            "Too many layers in .aseprite file (max {MAX_ASE_LAYERS})"
                        ));
                    }
                    let mut c = Cursor::new(chunk_data);
                    let l_flags = c.read_u16()?;
                    let layer_type = c.read_u16()?;
                    let child_level = c.read_u16()?;
                    let _def_w = c.read_u16()?;
                    let _def_h = c.read_u16()?;
                    let blend_id = c.read_u16()?;
                    let raw_opacity = c.read_u8()?;
                    c.skip(3)?;
                    let name = c.read_string().unwrap_or_else(|_| format!("Layer {}", ase_layers.len() + 1));
                    let visible = (l_flags & 1) != 0;
                    let editable = (l_flags & 2) != 0;
                    let locked = !editable || (l_flags & 4) != 0;
                    let is_background = (l_flags & 8) != 0;
                    let collapsed = (l_flags & 32) != 0;
                    let is_group = layer_type == 1;
                    let (opacity, blend_mode) = if is_group {
                        if group_opacity_valid {
                            (raw_opacity as f32 / 255.0, BlendMode::from_aseprite_id(blend_id))
                        } else {
                            (1.0, BlendMode::Normal)
                        }
                    } else if opacity_valid || raw_opacity > 0 {
                        (raw_opacity as f32 / 255.0, BlendMode::from_aseprite_id(blend_id))
                    } else {
                        (1.0, BlendMode::from_aseprite_id(blend_id))
                    };
                    ase_layers.push(ParsedAseLayer {
                        name,
                        visible,
                        locked,
                        is_group,
                        is_tilemap: layer_type == 2,
                        is_background,
                        collapsed,
                        child_level,
                        blend_mode,
                        opacity: opacity.clamp(0.0, 1.0),
                    });
                }
                // Cel Chunk
                0x2005 => {
                    let mut c = Cursor::new(chunk_data);
                    let layer_idx = c.read_u16()? as usize;
                    let x = c.read_i16()? as i32;
                    let y = c.read_i16()? as i32;
                    let opacity = c.read_u8()?;
                    let cel_type = c.read_u16()?;
                    let _z_index = c.read_i16()?;
                    let _ = c.skip(5);

                    match cel_type {
                        0 => {
                            let cw = c.read_u16()? as u32;
                            let ch = c.read_u16()? as u32;
                            let expected = (cw as usize)
                                .saturating_mul(ch as usize)
                                .saturating_mul(bpp);
                            if cw > 0 && ch > 0 && expected <= 64 * 1024 * 1024 && c.remaining() >= expected {
                                let raw = c.read_bytes(expected)?.to_vec();
                                cels_this_frame.push(ParsedCel {
                                    layer_idx,
                                    opacity,
                                    payload: CelPayload::Image { x, y, w: cw, h: ch, raw },
                                });
                            }
                        }
                        1 => {
                            let src_frame = c.read_u16()? as usize;
                            cels_this_frame.push(ParsedCel {
                                layer_idx,
                                opacity,
                                payload: CelPayload::Linked { src_frame },
                            });
                        }
                        2 => {
                            let cw = c.read_u16()? as u32;
                            let ch = c.read_u16()? as u32;
                            let expected = (cw as usize)
                                .saturating_mul(ch as usize)
                                .saturating_mul(bpp);
                            if cw > 0 && ch > 0 && expected <= 64 * 1024 * 1024 {
                                let compressed = &chunk_data[c.pos..];
                                let mut decoder = ZlibDecoder::new(compressed)
                                    .take((expected as u64).saturating_add(1));
                                let mut raw = Vec::with_capacity(expected.min(1024 * 1024));
                                if decoder.read_to_end(&mut raw).is_ok() && raw.len() >= expected {
                                    raw.truncate(expected);
                                    cels_this_frame.push(ParsedCel {
                                        layer_idx,
                                        opacity,
                                        payload: CelPayload::Image { x, y, w: cw, h: ch, raw },
                                    });
                                }
                            }
                        }
                        _ => {}
                    }
                }
                // New Palette Chunk
                0x2019 => {
                    let mut c = Cursor::new(chunk_data);
                    let new_size = c.read_u32()? as usize;
                    let from_idx = c.read_u32()? as usize;
                    let to_idx = c.read_u32()? as usize;
                    let _ = c.skip(8);
                    let end_idx = to_idx.saturating_add(1).min(4096);
                    let needed = new_size.max(end_idx).min(4096);
                    if palette_entries.len() < needed {
                        palette_entries.resize(needed, [0, 0, 0, 255]);
                    }
                    let mut decoded_max = 0usize;
                    if needed > 0 && from_idx < end_idx {
                        for idx in from_idx..end_idx {
                            if c.remaining() < 6 {
                                break;
                            }
                            let entry_flags = c.read_u16()?;
                            let r = c.read_u8()?;
                            let g = c.read_u8()?;
                            let b = c.read_u8()?;
                            let a = c.read_u8()?;
                            if idx < palette_entries.len() {
                                palette_entries[idx] = [r, g, b, a];
                                decoded_max = decoded_max.max(idx + 1);
                            }
                            if (entry_flags & 1) != 0 {
                                let _ = c.read_string();
                            }
                        }
                    }
                    if decoded_max > 0 {
                        palette_count = palette_count.max(decoded_max).min(256);
                        has_new_palette = true;
                    }
                }
                // Old Palette Chunks (0..255 or 0..63)
                0x0004 | 0x0011 if !has_new_palette => {
                    let mut c = Cursor::new(chunk_data);
                    if let Ok(packets) = c.read_u16() {
                        let scale63 = chunk_type == 0x0011;
                        let mut p_idx = 0usize;
                        for _ in 0..packets {
                            if c.remaining() < 2 {
                                break;
                            }
                            let skip = c.read_u8()? as usize;
                            let count_raw = c.read_u8()? as usize;
                            let count = if count_raw == 0 { 256 } else { count_raw };
                            p_idx += skip;
                            for _ in 0..count {
                                if c.remaining() < 3 {
                                    break;
                                }
                                let mut r = c.read_u8()?;
                                let mut g = c.read_u8()?;
                                let mut b = c.read_u8()?;
                                if scale63 {
                                    r = (r << 2) | (r >> 4);
                                    g = (g << 2) | (g >> 4);
                                    b = (b << 2) | (b >> 4);
                                }
                                if p_idx < 256 {
                                    palette_entries[p_idx] = [r, g, b, 255];
                                    palette_count = palette_count.max(p_idx + 1);
                                }
                                p_idx += 1;
                            }
                        }
                    }
                }
                // Tags Chunk
                0x2018 => {
                    let mut c = Cursor::new(chunk_data);
                    if let Ok(num_tags) = c.read_u16() {
                        let _ = c.skip(8);
                        for _ in 0..num_tags {
                            if c.remaining() < 19 {
                                break;
                            }
                            let from = (c.read_u16()? as usize).min(frame_count - 1);
                            let to = (c.read_u16()? as usize).min(frame_count - 1).max(from);
                            let dir_byte = c.read_u8()?;
                            let _repeat = c.read_u16()?;
                            c.skip(6)?;
                            let r = c.read_u8()?;
                            let g = c.read_u8()?;
                            let b = c.read_u8()?;
                            let _extra = c.read_u8()?;
                            let name = c.read_string().unwrap_or_else(|_| "tag".to_string());
                            let direction = match dir_byte {
                                1 => TagDirection::Reverse,
                                2 | 3 => TagDirection::PingPong,
                                _ => TagDirection::Forward,
                            };
                            tags.push(FrameTag {
                                name,
                                start_frame: from,
                                end_frame: to,
                                color: [r, g, b, 255],
                                direction,
                            });
                        }
                    }
                }
                // Slice Chunk
                0x2022 => {
                    let mut c = Cursor::new(chunk_data);
                    let num_keys = c.read_u32()? as usize;
                    let s_flags = c.read_u32()?;
                    let _ = c.skip(4);
                    let slice_name = c.read_string().unwrap_or_default();
                    let mut first_coord: Option<(i32, i32)> = None;
                    for _ in 0..num_keys {
                        if c.remaining() < 20 {
                            break;
                        }
                        let k_frame = (c.read_u32()? as usize).min(frame_count - 1);
                        let sx = c.read_i32()?;
                        let sy = c.read_i32()?;
                        let _sw = c.read_u32()?;
                        let _sh = c.read_u32()?;
                        if (s_flags & 1) != 0 && c.skip(16).is_err() {
                            break;
                        }
                        let (px, py) = if (s_flags & 2) != 0 && c.remaining() >= 8 {
                            (c.read_i32()?, c.read_i32()?)
                        } else {
                            (0, 0)
                        };
                        let pt_x = sx.saturating_add(px);
                        let pt_y = sy.saturating_add(py);
                        if first_coord.is_none() {
                            first_coord = Some((pt_x, pt_y));
                        }
                        if slice_name == "origin" && k_frame == 0 {
                            pivot.origin_x = pt_x;
                            pivot.origin_y = pt_y;
                        } else if slice_name != "origin" {
                            action_point_frames.push((
                                k_frame,
                                ActionPointCoord {
                                    name: slice_name.clone(),
                                    x: pt_x,
                                    y: pt_y,
                                },
                            ));
                        }
                    }
                    if slice_name != "origin" && !slice_name.is_empty() {
                        if let Some((fx, fy)) = first_coord {
                            if !pivot.action_points.iter().any(|ap| ap.name == slice_name) {
                                pivot.action_points.push(ActionPoint {
                                    name: slice_name,
                                    x: fx,
                                    y: fy,
                                    color: [0, 220, 255, 255],
                                });
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        frame_cels.push(cels_this_frame);
        cur.pos = frame_end;
    }

    if frame_durations_ms.is_empty() {
        return Err("No valid animation frames found in .aseprite file".to_string());
    }
    if ase_layers.is_empty() {
        ase_layers.push(ParsedAseLayer {
            name: "Layer 1".to_string(),
            visible: true,
            locked: false,
            is_group: false,
            is_tilemap: false,
            is_background: false,
            collapsed: false,
            child_level: 0,
            blend_mode: BlendMode::Normal,
            opacity: 1.0,
        });
    }

    // Build grid dimensions respecting 8192x8192 atlas safety (both width AND height).
    let actual_frames = frame_cels.len().max(1);
    let max_f = actual_frames - 1;
    for tag in &mut tags {
        tag.start_frame = tag.start_frame.min(max_f);
        tag.end_frame = tag.end_frame.min(max_f).max(tag.start_frame);
    }
    for (kf, _) in &mut action_point_frames {
        *kf = (*kf).min(max_f);
    }

    let max_cols = (MAX_ASE_ATLAS_DIM / width.max(1)).max(1);
    let max_rows = (MAX_ASE_ATLAS_DIM / height.max(1)).max(1);
    let mut cols = ((actual_frames as f32).sqrt().ceil().max(1.0) as u32).min(max_cols);
    let mut rows = (actual_frames as u32).div_ceil(cols.max(1)).max(1);
    if rows > max_rows {
        cols = ((actual_frames as u32).div_ceil(max_rows.max(1))).clamp(1, max_cols);
        rows = (actual_frames as u32).div_ceil(cols.max(1)).max(1);
    }
    let atlas_w_u64 = (cols as u64).saturating_mul(width as u64);
    let atlas_h_u64 = (rows as u64).saturating_mul(height as u64);
    if atlas_w_u64 > MAX_ASE_ATLAS_DIM as u64 || atlas_h_u64 > MAX_ASE_ATLAS_DIM as u64 {
        return Err(format!(
            "Aseprite atlas dimensions ({atlas_w_u64}x{atlas_h_u64}) exceed 8192x8192 limit"
        ));
    }

    // Compute FPS & per-frame hold multipliers
    let base_ms = frame_durations_ms
        .iter()
        .copied()
        .filter(|&d| d > 0)
        .min()
        .unwrap_or(100)
        .max(1);
    let fps = ((1000.0 / base_ms as f32).round() as u32).clamp(1, 120);
    let mut frames_meta = Vec::with_capacity(actual_frames);
    for (f_idx, &dur) in frame_durations_ms.iter().enumerate() {
        let hold = ((dur as f32 / base_ms as f32).round() as u32).clamp(1, 60);
        let aps = action_point_frames
            .iter()
            .filter(|(kf, _)| *kf == f_idx)
            .map(|(_, coord)| coord.clone())
            .collect();
        frames_meta.push(FrameMeta {
            hold_multiplier: hold,
            linked_from: None,
            action_points: aps,
            is_generated: false,
        });
    }

    // Decode cels into per-layer frame RGBA images (keyed by original ase_layer index).
    // Group and tilemap layers do not store pixel frames.
    let mut layer_frames: Vec<Vec<RgbaImage>> = ase_layers
        .iter()
        .map(|l| {
            if l.is_group || l.is_tilemap {
                Vec::new()
            } else {
                vec![RgbaImage::from_pixel(width, height, Rgba([0, 0, 0, 0])); actual_frames]
            }
        })
        .collect();
    let mut layer_cel_opacities: Vec<Vec<f32>> = ase_layers
        .iter()
        .map(|l| {
            if l.is_group || l.is_tilemap {
                Vec::new()
            } else {
                vec![1.0; actual_frames]
            }
        })
        .collect();
    let mut decoded_cel_cache: HashMap<(usize, usize), (i32, i32, RgbaImage, u8)> = HashMap::new();

    for (f_idx, cels) in frame_cels.iter().enumerate() {
        for cel in cels {
            if cel.layer_idx >= ase_layers.len()
                || ase_layers[cel.layer_idx].is_tilemap
                || ase_layers[cel.layer_idx].is_group
            {
                continue;
            }
            let is_bg = ase_layers[cel.layer_idx].is_background;
            let resolved = match &cel.payload {
                CelPayload::Image { x, y, w, h, raw } => {
                    let img = decode_raw_cel_image(
                        *w,
                        *h,
                        raw,
                        color_depth,
                        transparent_index,
                        is_bg,
                        &palette_entries,
                    );
                    decoded_cel_cache.insert((cel.layer_idx, f_idx), (*x, *y, img.clone(), cel.opacity));
                    Some((*x, *y, img, cel.opacity))
                }
                CelPayload::Linked { src_frame } => {
                    if let Some((x, y, img, _)) =
                        decoded_cel_cache.get(&(cel.layer_idx, *src_frame)).cloned()
                    {
                        decoded_cel_cache
                            .insert((cel.layer_idx, f_idx), (x, y, img.clone(), cel.opacity));
                        Some((x, y, img, cel.opacity))
                    } else {
                        None
                    }
                }
            };

            if let Some((cx, cy, cel_img, cel_op)) = resolved {
                let dst_frame = &mut layer_frames[cel.layer_idx][f_idx];
                blit_cel_into_frame(dst_frame, &cel_img, cx, cy);
                layer_cel_opacities[cel.layer_idx][f_idx] = (cel_op as f32 / 255.0).clamp(0.0, 1.0);
            }
        }
    }

    // Reorder Aseprite layer stream (bottom-to-top, groups before children) to OniAnvil top-to-bottom order.
    let temp_layers: Vec<LayerMeta> = ase_layers
        .iter()
        .map(|l| LayerMeta {
            name: l.name.clone(),
            is_group: l.is_group,
            child_level: l.child_level,
            ..Default::default()
        })
        .collect();
    let ase_tree = build_layer_tree(&temp_layers);
    fn flatten_ase_to_onianvil(nodes: &[LayerTreeNode], out: &mut Vec<usize>) {
        for node in nodes.iter().rev() {
            out.push(node.idx);
            if !node.children.is_empty() {
                flatten_ase_to_onianvil(&node.children, out);
            }
        }
    }
    let mut top_down_order = Vec::with_capacity(ase_layers.len());
    flatten_ase_to_onianvil(&ase_tree, &mut top_down_order);

    let proj_name = name_hint
        .map(|s| s.to_string())
        .unwrap_or_else(|| "aseprite_import".to_string());
    let mut meta = ProjectMetadata::new_config(
        proj_name,
        width,
        height,
        actual_frames as u32,
        cols.max(1),
        None,
    );
    meta.rows = rows;
    meta.fps = fps;
    meta.frames = frames_meta;
    meta.tags = tags;
    meta.pivot = pivot;
    if palette_count > 0 {
        meta.palette.colors = palette_entries[..palette_count].to_vec();
    }

    let atlas_w = width * cols.max(1);
    let atlas_h = height * rows.max(1);
    let mut built_layers = Vec::new();
    let mut active_layer_idx: Option<usize> = None;

    for orig_idx in top_down_order {
        let src = &ase_layers[orig_idx];
        if src.is_tilemap {
            continue;
        }
        let mut layer_meta = LayerMeta {
            name: src.name.clone(),
            visible: src.visible,
            locked: src.locked,
            opacity: src.opacity,
            blend_mode: src.blend_mode,
            clip_to_below: false,
            is_group: src.is_group,
            child_level: src.child_level,
            collapsed: src.collapsed,
            cel_opacities: Vec::new(),
            embedded_base64: None,
            layer_rgba: None,
        };
        if !src.is_group {
            for (f_idx, &op) in layer_cel_opacities[orig_idx].iter().enumerate() {
                layer_meta.set_cel_opacity(f_idx, op);
            }
            let mut atlas = RgbaImage::from_pixel(atlas_w.max(1), atlas_h.max(1), Rgba([0, 0, 0, 0]));
            for (f_idx, frame_img) in layer_frames[orig_idx].iter().enumerate() {
                let (ox, oy) = meta.frame_origin(f_idx);
                blit_cel_into_frame(&mut atlas, frame_img, ox as i32, oy as i32);
            }
            layer_meta.layer_rgba = Some(atlas);
            if active_layer_idx.is_none() {
                active_layer_idx = Some(built_layers.len());
            }
        } else {
            layer_meta.layer_rgba = None;
        }
        built_layers.push(layer_meta);
    }

    if built_layers.is_empty() {
        built_layers.push(LayerMeta {
            layer_rgba: Some(RgbaImage::from_pixel(atlas_w.max(1), atlas_h.max(1), Rgba([0, 0, 0, 0]))),
            ..Default::default()
        });
        active_layer_idx = Some(0);
    }

    let chosen_active = active_layer_idx.unwrap_or(0);
    meta.layers = built_layers;
    meta.active_layer = chosen_active;
    let initial_atlas = meta.layers[chosen_active]
        .layer_rgba
        .clone()
        .unwrap_or_else(|| RgbaImage::from_pixel(atlas_w.max(1), atlas_h.max(1), Rgba([0, 0, 0, 0])));

    let mut project = Project::from_loaded(meta, initial_atlas, None);
    project.normalize_layer_levels();
    project.canvas_dirty = true;
    project.layers_dirty = true;
    Ok(project)
}

fn decode_raw_cel_image(
    w: u32,
    h: u32,
    raw: &[u8],
    color_depth: u16,
    transparent_index: u8,
    is_background: bool,
    palette: &[[u8; 4]],
) -> RgbaImage {
    let mut img = RgbaImage::from_pixel(w, h, Rgba([0, 0, 0, 0]));
    match color_depth {
        32 => {
            for (i, chunk) in raw.as_chunks::<4>().0.iter().take((w * h) as usize).enumerate() {
                let x = (i as u32) % w;
                let y = (i as u32) / w;
                img.put_pixel(x, y, Rgba(*chunk));
            }
        }
        16 => {
            for (i, chunk) in raw.as_chunks::<2>().0.iter().take((w * h) as usize).enumerate() {
                let x = (i as u32) % w;
                let y = (i as u32) / w;
                img.put_pixel(x, y, Rgba([chunk[0], chunk[0], chunk[0], chunk[1]]));
            }
        }
        8 => {
            for (i, &idx) in raw.iter().take((w * h) as usize).enumerate() {
                if !is_background && idx == transparent_index {
                    continue;
                }
                let rgba = palette.get(idx as usize).copied().unwrap_or([0, 0, 0, 255]);
                let x = (i as u32) % w;
                let y = (i as u32) / w;
                img.put_pixel(x, y, Rgba(rgba));
            }
        }
        _ => {}
    }
    img
}

fn blit_cel_into_frame(dst: &mut RgbaImage, src: &RgbaImage, dst_x: i32, dst_y: i32) {
    let dw = dst.width() as i32;
    let dh = dst.height() as i32;
    for sy in 0..src.height() {
        let dy = dst_y + sy as i32;
        if dy < 0 || dy >= dh {
            continue;
        }
        for sx in 0..src.width() {
            let dx = dst_x + sx as i32;
            if dx < 0 || dx >= dw {
                continue;
            }
            dst.put_pixel(dx as u32, dy as u32, *src.get_pixel(sx, sy));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::io::export::encode_aseprite_bytes;
    use crate::model::frame::FrameTag;

    #[test]
    fn test_aseprite_export_import_roundtrip_layers_groups_blends_cel_opacity_tags_slices() {
        let mut meta = ProjectMetadata::new_config("hero".to_string(), 8, 8, 2, 2, None);
        meta.fps = 12;
        meta.pivot.origin_x = 4;
        meta.pivot.origin_y = 7;
        meta.pivot.action_points.push(ActionPoint {
            name: "hand".to_string(),
            x: 2,
            y: 3,
            color: [255, 0, 0, 255],
        });
        meta.tags = vec![FrameTag {
            name: "walk".to_string(),
            start_frame: 0,
            end_frame: 1,
            color: [10, 200, 120, 255],
            direction: TagDirection::PingPong,
        }];
        let mut proj = Project::new(meta);
        proj.atlas_rgba.put_pixel(1, 1, Rgba([200, 10, 10, 255]));
        proj.atlas_rgba.put_pixel(9, 1, Rgba([10, 200, 10, 255]));
        proj.sync_active_layer();

        let grp_idx = proj.add_layer_group("FX Group".to_string());
        proj.metadata.layers[grp_idx].blend_mode = BlendMode::Screen;
        proj.metadata.layers[grp_idx].opacity = 0.8;
        proj.metadata.layers[grp_idx].collapsed = true;

        let sub_idx = proj.add_layer("Glow".to_string());
        proj.atlas_rgba.put_pixel(2, 2, Rgba([50, 100, 255, 255]));
        proj.sync_active_layer();
        proj.metadata.layers[sub_idx].blend_mode = BlendMode::Multiply;
        proj.metadata.layers[sub_idx].set_cel_opacity(1, 0.5);
        // Move Glow right under FX Group (idx 0) and indent it inside
        proj.swap_layers(1, 2);
        proj.indent_layer(1);

        let bytes = encode_aseprite_bytes(&proj);
        let decoded = decode_aseprite_bytes(&bytes, Some("hero")).expect("decode aseprite");

        assert_eq!(decoded.metadata.frame_width, 8);
        assert_eq!(decoded.metadata.frame_height, 8);
        assert_eq!(decoded.metadata.frame_count, 2);
        assert_eq!(decoded.metadata.pivot.origin_x, 4);
        assert_eq!(decoded.metadata.pivot.origin_y, 7);
        assert_eq!(decoded.metadata.tags.len(), 1);
        assert_eq!(decoded.metadata.tags[0].name, "walk");
        assert_eq!(decoded.metadata.tags[0].direction, TagDirection::PingPong);
        assert_eq!(decoded.metadata.pivot.action_points.len(), 1);
        assert_eq!(decoded.metadata.pivot.action_points[0].name, "hand");

        assert_eq!(decoded.metadata.layers.len(), 3);
        assert_eq!(decoded.metadata.layers[0].name, "FX Group");
        assert!(decoded.metadata.layers[0].is_group);
        assert!(decoded.metadata.layers[0].collapsed);
        assert_eq!(decoded.metadata.layers[0].blend_mode, BlendMode::Screen);

        assert_eq!(decoded.metadata.layers[1].name, "Glow");
        assert_eq!(decoded.metadata.layers[1].child_level, 1);
        assert_eq!(decoded.metadata.layers[1].blend_mode, BlendMode::Multiply);
        assert!((decoded.metadata.layers[1].cel_opacity(1) - 0.5).abs() < 0.02);

        let glow_atlas = decoded.metadata.layers[1].layer_rgba.as_ref().unwrap();
        assert_eq!(glow_atlas.get_pixel(2, 2).0, [50, 100, 255, 255]);

        let base_atlas = decoded.metadata.layers[2].layer_rgba.as_ref().unwrap();
        assert_eq!(base_atlas.get_pixel(1, 1).0, [200, 10, 10, 255]);
    }

    #[test]
    fn test_aseprite_import_indexed_8bpp_and_linked_cel() {
        // Minimal hand-crafted 8bpp 2x2x2-frame Aseprite binary with linked cel on frame 1
        let mut buf = Vec::new();
        buf.extend_from_slice(&0u32.to_le_bytes()); // file size placeholder
        buf.extend_from_slice(&0xA5E0u16.to_le_bytes()); // magic
        buf.extend_from_slice(&2u16.to_le_bytes()); // 2 frames
        buf.extend_from_slice(&2u16.to_le_bytes()); // width
        buf.extend_from_slice(&2u16.to_le_bytes()); // height
        buf.extend_from_slice(&8u16.to_le_bytes()); // 8bpp
        buf.extend_from_slice(&1u32.to_le_bytes()); // opacity valid flag
        buf.extend_from_slice(&100u16.to_le_bytes()); // speed
        buf.extend_from_slice(&0u64.to_le_bytes()); // reserved
        buf.push(0); // transparent index = 0
        buf.resize(128, 0);

        let make_frame = |chunks: &[Vec<u8>]| -> Vec<u8> {
            let mut f = Vec::new();
            let mut body = Vec::new();
            for ch in chunks {
                body.extend_from_slice(ch);
            }
            let total = (16 + body.len()) as u32;
            f.extend_from_slice(&total.to_le_bytes());
            f.extend_from_slice(&0xF1FAu16.to_le_bytes());
            f.extend_from_slice(&(chunks.len() as u16).to_le_bytes());
            f.extend_from_slice(&100u16.to_le_bytes());
            f.extend_from_slice(&0u16.to_le_bytes());
            f.extend_from_slice(&(chunks.len() as u32).to_le_bytes());
            f.extend_from_slice(&body);
            f
        };
        let make_chunk = |ctype: u16, payload: &[u8]| -> Vec<u8> {
            let mut ch = Vec::new();
            ch.extend_from_slice(&((6 + payload.len()) as u32).to_le_bytes());
            ch.extend_from_slice(&ctype.to_le_bytes());
            ch.extend_from_slice(payload);
            ch
        };

        // Frame 0: Palette + Layer + Raw 8bpp Cel
        let mut pal = Vec::new();
        pal.extend_from_slice(&2u32.to_le_bytes());
        pal.extend_from_slice(&0u32.to_le_bytes());
        pal.extend_from_slice(&1u32.to_le_bytes());
        pal.extend_from_slice(&[0u8; 8]);
        pal.extend_from_slice(&[0, 0, 0, 0, 0, 0]);
        pal.extend_from_slice(&[0, 0, 12, 34, 56, 255]);

        let mut layer = Vec::new();
        layer.extend_from_slice(&3u16.to_le_bytes()); // visible + editable
        layer.extend_from_slice(&0u16.to_le_bytes()); // normal
        layer.extend_from_slice(&0u16.to_le_bytes()); // level 0
        layer.extend_from_slice(&0u32.to_le_bytes()); // w/h
        layer.extend_from_slice(&3u16.to_le_bytes()); // Overlay
        layer.push(200);
        layer.extend_from_slice(&[0u8; 3]);
        layer.extend_from_slice(&4u16.to_le_bytes());
        layer.extend_from_slice(b"Base");

        let mut cel0 = Vec::new();
        cel0.extend_from_slice(&0u16.to_le_bytes()); // layer 0
        cel0.extend_from_slice(&0i32.to_le_bytes()); // x, y
        cel0.push(255);
        cel0.extend_from_slice(&0u16.to_le_bytes()); // raw cel
        cel0.extend_from_slice(&[0u8; 7]);
        cel0.extend_from_slice(&2u16.to_le_bytes());
        cel0.extend_from_slice(&2u16.to_le_bytes());
        cel0.extend_from_slice(&[1, 0, 0, 1]);

        let mut cel1 = Vec::new();
        cel1.extend_from_slice(&0u16.to_le_bytes());
        cel1.extend_from_slice(&0i32.to_le_bytes());
        cel1.push(128);
        cel1.extend_from_slice(&1u16.to_le_bytes()); // linked cel
        cel1.extend_from_slice(&[0u8; 7]);
        cel1.extend_from_slice(&0u16.to_le_bytes()); // link to frame 0

        buf.extend_from_slice(&make_frame(&[
            make_chunk(0x2019, &pal),
            make_chunk(0x2004, &layer),
            make_chunk(0x2005, &cel0),
        ]));
        buf.extend_from_slice(&make_frame(&[make_chunk(0x2005, &cel1)]));
        let len = buf.len() as u32;
        buf[0..4].copy_from_slice(&len.to_le_bytes());

        let proj = decode_aseprite_bytes(&buf, Some("indexed")).expect("decode 8bpp");
        assert_eq!(proj.metadata.layers[0].blend_mode, BlendMode::Overlay);
        assert_eq!(proj.atlas_rgba.get_pixel(0, 0).0, [12, 34, 56, 255]);
        assert_eq!(proj.atlas_rgba.get_pixel(1, 0).0, [0, 0, 0, 0]);
        let (f1_ox, f1_oy) = proj.metadata.frame_origin(1);
        assert_eq!(proj.atlas_rgba.get_pixel(f1_ox, f1_oy).0, [12, 34, 56, 255]);
        assert!((proj.metadata.layers[0].cel_opacity(1) - 0.5).abs() < 0.02);
    }

    #[test]
    fn test_aseprite_import_group_flags_zlib_bounds_atlas_height_and_linked_chain() {
        use flate2::write::ZlibEncoder;
        use flate2::Compression;
        use std::io::Write;

        let make_header = |frames: u16, w: u16, h: u16, bpp: u16, flags: u32| -> Vec<u8> {
            let mut hdr = vec![0u8; 128];
            hdr[4..6].copy_from_slice(&0xA5E0u16.to_le_bytes());
            hdr[6..8].copy_from_slice(&frames.to_le_bytes());
            hdr[8..10].copy_from_slice(&w.to_le_bytes());
            hdr[10..12].copy_from_slice(&h.to_le_bytes());
            hdr[12..14].copy_from_slice(&bpp.to_le_bytes());
            hdr[14..18].copy_from_slice(&flags.to_le_bytes());
            hdr[18..20].copy_from_slice(&100u16.to_le_bytes());
            hdr
        };
        let make_frame = |chunks: &[Vec<u8>]| -> Vec<u8> {
            let mut body = Vec::new();
            for ch in chunks {
                body.extend_from_slice(ch);
            }
            let mut f = Vec::new();
            f.extend_from_slice(&((16 + body.len()) as u32).to_le_bytes());
            f.extend_from_slice(&0xF1FAu16.to_le_bytes());
            f.extend_from_slice(&(chunks.len() as u16).to_le_bytes());
            f.extend_from_slice(&100u16.to_le_bytes());
            f.extend_from_slice(&0u16.to_le_bytes());
            f.extend_from_slice(&(chunks.len() as u32).to_le_bytes());
            f.extend_from_slice(&body);
            f
        };
        let make_chunk = |ctype: u16, payload: &[u8]| -> Vec<u8> {
            let mut ch = Vec::new();
            ch.extend_from_slice(&((6 + payload.len()) as u32).to_le_bytes());
            ch.extend_from_slice(&ctype.to_le_bytes());
            ch.extend_from_slice(payload);
            ch
        };

        // 1. Oversized atlas height (4096x4096 x 6 frames => cols=2, rows=3 => 12288 > 8192) returns Err
        let mut oversized = make_header(6, 4096, 4096, 32, 1);
        for _ in 0..6 {
            oversized.extend_from_slice(&make_frame(&[]));
        }
        assert!(decode_aseprite_bytes(&oversized, None).is_err());

        // 2. frame_bytes == 0 returns Err instead of rewinding cursor
        let mut bad_frame = make_header(1, 4, 4, 32, 1);
        bad_frame.extend_from_slice(&[0u8; 16]);
        assert!(decode_aseprite_bytes(&bad_frame, None).is_err());

        // 3. Group with flags=1 & raw_opacity=0 imports at opacity=1.0; chained linked cel (2->1->0) resolves;
        //    oversized zlib payload on 1x1 cel does not OOM and stays truncated safely;
        //    8bpp background layer keeps transparent_index=0 opaque.
        let mut buf = make_header(3, 2, 2, 8, 1);
        let mut pal = Vec::new();
        pal.extend_from_slice(&2u32.to_le_bytes());
        pal.extend_from_slice(&0u32.to_le_bytes());
        pal.extend_from_slice(&1u32.to_le_bytes());
        pal.extend_from_slice(&[0u8; 8]);
        pal.extend_from_slice(&[0, 0, 77, 88, 99, 255]);
        pal.extend_from_slice(&[0, 0, 10, 20, 30, 255]);

        let make_layer = |l_flags: u16, l_type: u16, lvl: u16, raw_op: u8, name: &str| -> Vec<u8> {
            let mut l = Vec::new();
            l.extend_from_slice(&l_flags.to_le_bytes());
            l.extend_from_slice(&l_type.to_le_bytes());
            l.extend_from_slice(&lvl.to_le_bytes());
            l.extend_from_slice(&0u32.to_le_bytes());
            l.extend_from_slice(&0u16.to_le_bytes());
            l.push(raw_op);
            l.extend_from_slice(&[0u8; 3]);
            l.extend_from_slice(&(name.len() as u16).to_le_bytes());
            l.extend_from_slice(name.as_bytes());
            l
        };
        let grp_chunk = make_chunk(0x2004, &make_layer(3, 1, 0, 0, "Grp"));
        let bg_chunk = make_chunk(0x2004, &make_layer(1 | 2 | 8, 0, 1, 255, "BG"));

        let mut enc = ZlibEncoder::new(Vec::new(), Compression::fast());
        enc.write_all(&vec![0u8; 64 * 1024]).unwrap();
        let compressed_big = enc.finish().unwrap();
        let mut cel0 = Vec::new();
        cel0.extend_from_slice(&1u16.to_le_bytes());
        cel0.extend_from_slice(&0i32.to_le_bytes());
        cel0.push(255);
        cel0.extend_from_slice(&2u16.to_le_bytes());
        cel0.extend_from_slice(&[0u8; 7]);
        cel0.extend_from_slice(&1u16.to_le_bytes());
        cel0.extend_from_slice(&1u16.to_le_bytes());
        cel0.extend_from_slice(&compressed_big);

        let mut cel1 = Vec::new();
        cel1.extend_from_slice(&1u16.to_le_bytes());
        cel1.extend_from_slice(&0i32.to_le_bytes());
        cel1.push(255);
        cel1.extend_from_slice(&1u16.to_le_bytes());
        cel1.extend_from_slice(&[0u8; 7]);
        cel1.extend_from_slice(&0u16.to_le_bytes());

        let mut cel2 = Vec::new();
        cel2.extend_from_slice(&1u16.to_le_bytes());
        cel2.extend_from_slice(&0i32.to_le_bytes());
        cel2.push(255);
        cel2.extend_from_slice(&1u16.to_le_bytes());
        cel2.extend_from_slice(&[0u8; 7]);
        cel2.extend_from_slice(&1u16.to_le_bytes()); // chained link: 2 -> 1 -> 0

        buf.extend_from_slice(&make_frame(&[
            make_chunk(0x2019, &pal),
            grp_chunk,
            bg_chunk,
            make_chunk(0x2005, &cel0),
        ]));
        buf.extend_from_slice(&make_frame(&[make_chunk(0x2005, &cel1)]));
        buf.extend_from_slice(&make_frame(&[make_chunk(0x2005, &cel2)]));
        let len = buf.len() as u32;
        buf[0..4].copy_from_slice(&len.to_le_bytes());

        let proj = decode_aseprite_bytes(&buf, Some("test")).expect("decode valid");
        assert!((proj.metadata.layers[0].opacity - 1.0).abs() < 1e-4);
        assert_eq!(proj.atlas_rgba.get_pixel(0, 0).0, [77, 88, 99, 255]);
        let (f2x, f2y) = proj.metadata.frame_origin(2);
        assert_eq!(proj.atlas_rgba.get_pixel(f2x, f2y).0, [77, 88, 99, 255]);
    }

    #[test]
    fn test_aseprite_import_rejects_truncated_declared_frames() {
        let mut bytes = vec![0u8; 128];
        bytes[4..6].copy_from_slice(&0xA5E0u16.to_le_bytes());
        bytes[6..8].copy_from_slice(&2u16.to_le_bytes());
        bytes[8..10].copy_from_slice(&2u16.to_le_bytes());
        bytes[10..12].copy_from_slice(&2u16.to_le_bytes());
        bytes[12..14].copy_from_slice(&32u16.to_le_bytes());

        // One valid empty frame is present, but the header declares two frames.
        bytes.extend_from_slice(&16u32.to_le_bytes());
        bytes.extend_from_slice(&0xF1FAu16.to_le_bytes());
        bytes.extend_from_slice(&0u16.to_le_bytes());
        bytes.extend_from_slice(&100u16.to_le_bytes());
        bytes.extend_from_slice(&0u16.to_le_bytes());
        bytes.extend_from_slice(&0u32.to_le_bytes());

        assert!(decode_aseprite_bytes(&bytes, None).is_err());
    }
}
