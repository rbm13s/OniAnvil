use image::{Rgba, RgbaImage};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

pub fn flip_region_horizontal(
    atlas_rgba: &mut RgbaImage,
    origin_x: u32,
    origin_y: u32,
    w: u32,
    h: u32,
) {
    for y in 0..h {
        for x in 0..(w / 2) {
            let ax1 = origin_x + x;
            let ax2 = origin_x + (w - 1 - x);
            let ay = origin_y + y;
            if ax2 < atlas_rgba.width() && ay < atlas_rgba.height() {
                let p1 = *atlas_rgba.get_pixel(ax1, ay);
                let p2 = *atlas_rgba.get_pixel(ax2, ay);
                atlas_rgba.put_pixel(ax1, ay, p2);
                atlas_rgba.put_pixel(ax2, ay, p1);
            }
        }
    }
}

pub fn flip_region_vertical(
    atlas_rgba: &mut RgbaImage,
    origin_x: u32,
    origin_y: u32,
    w: u32,
    h: u32,
) {
    for y in 0..(h / 2) {
        let ay1 = origin_y + y;
        let ay2 = origin_y + (h - 1 - y);
        for x in 0..w {
            let ax = origin_x + x;
            if ax < atlas_rgba.width() && ay2 < atlas_rgba.height() {
                let p1 = *atlas_rgba.get_pixel(ax, ay1);
                let p2 = *atlas_rgba.get_pixel(ax, ay2);
                atlas_rgba.put_pixel(ax, ay1, p2);
                atlas_rgba.put_pixel(ax, ay2, p1);
            }
        }
    }
}

/// Rotates a frame region 90° clockwise around its center.
pub fn rotate_region_90_cw(
    atlas_rgba: &mut RgbaImage,
    origin_x: u32,
    origin_y: u32,
    w: u32,
    h: u32,
) {
    let mut temp = RgbaImage::from_pixel(w, h, Rgba([0, 0, 0, 0]));
    for y in 0..h {
        for x in 0..w {
            let ax = origin_x + x;
            let ay = origin_y + y;
            if ax < atlas_rgba.width() && ay < atlas_rgba.height() {
                temp.put_pixel(x, y, *atlas_rgba.get_pixel(ax, ay));
            }
        }
    }

    for y in 0..h {
        for x in 0..w {
            let ax = origin_x + x;
            let ay = origin_y + y;
            if ax < atlas_rgba.width() && ay < atlas_rgba.height() {
                atlas_rgba.put_pixel(ax, ay, Rgba([0, 0, 0, 0]));
            }
        }
    }

    let iw = w as i32;
    let ih = h as i32;
    let offset_x = (iw - ih) / 2;
    let offset_y = (ih - iw) / 2;
    for y in 0..h {
        for x in 0..w {
            let nx = offset_x + (ih - 1 - y as i32);
            let ny = offset_y + x as i32;
            if nx >= 0 && ny >= 0 && nx < iw && ny < ih {
                let ax = origin_x + nx as u32;
                let ay = origin_y + ny as u32;
                if ax < atlas_rgba.width() && ay < atlas_rgba.height() {
                    atlas_rgba.put_pixel(ax, ay, *temp.get_pixel(x, y));
                }
            }
        }
    }
}

/// Shifts pixels in a frame region by `(dx, dy)` with optional `wrap_around`.
#[allow(clippy::too_many_arguments)]
pub fn nudge_region(
    atlas_rgba: &mut RgbaImage,
    origin_x: u32,
    origin_y: u32,
    w: u32,
    h: u32,
    dx: i32,
    dy: i32,
    wrap_around: bool,
) {
    let mut temp = RgbaImage::from_pixel(w, h, Rgba([0, 0, 0, 0]));
    for y in 0..h {
        for x in 0..w {
            let ax = origin_x + x;
            let ay = origin_y + y;
            if ax < atlas_rgba.width() && ay < atlas_rgba.height() {
                temp.put_pixel(x, y, *atlas_rgba.get_pixel(ax, ay));
            }
        }
    }

    let iw = w as i32;
    let ih = h as i32;
    for y in 0..ih {
        for x in 0..iw {
            let src_x = x - dx;
            let src_y = y - dy;
            let pixel = if wrap_around {
                let wx = src_x.rem_euclid(iw) as u32;
                let wy = src_y.rem_euclid(ih) as u32;
                *temp.get_pixel(wx, wy)
            } else if src_x >= 0 && src_x < iw && src_y >= 0 && src_y < ih {
                *temp.get_pixel(src_x as u32, src_y as u32)
            } else {
                Rgba([0, 0, 0, 0])
            };

            let ax = origin_x + x as u32;
            let ay = origin_y + y as u32;
            if ax < atlas_rgba.width() && ay < atlas_rgba.height() {
                atlas_rgba.put_pixel(ax, ay, pixel);
            }
        }
    }
}

/// Shifts only the pixels specified by `selected_pixels` by `(dx, dy)`.
#[allow(clippy::too_many_arguments)]
pub fn nudge_selection_region(
    atlas_rgba: &mut RgbaImage,
    origin_x: u32,
    origin_y: u32,
    w: u32,
    h: u32,
    dx: i32,
    dy: i32,
    wrap_around: bool,
    selected_pixels: &std::collections::HashSet<(i32, i32)>,
) {
    if selected_pixels.is_empty() {
        return;
    }
    let iw = w.max(1) as i32;
    let ih = h.max(1) as i32;

    // 1. Extract values of selected pixels
    let mut extracted = Vec::with_capacity(selected_pixels.len());
    for &(lx, ly) in selected_pixels {
        if lx >= 0 && ly >= 0 && lx < iw && ly < ih {
            let ax = origin_x + lx as u32;
            let ay = origin_y + ly as u32;
            if ax < atlas_rgba.width() && ay < atlas_rgba.height() {
                let p = *atlas_rgba.get_pixel(ax, ay);
                extracted.push(((lx, ly), p));
            }
        }
    }

    // 2. Clear old positions of selected pixels
    for &((lx, ly), _) in &extracted {
        let ax = origin_x + lx as u32;
        let ay = origin_y + ly as u32;
        if ax < atlas_rgba.width() && ay < atlas_rgba.height() {
            atlas_rgba.put_pixel(ax, ay, Rgba([0, 0, 0, 0]));
        }
    }

    // 3. Write them into new translated positions
    for ((lx, ly), p) in extracted {
        let nx = if wrap_around {
            (lx + dx).rem_euclid(iw)
        } else {
            lx + dx
        };
        let ny = if wrap_around {
            (ly + dy).rem_euclid(ih)
        } else {
            ly + dy
        };
        if nx >= 0 && nx < iw && ny >= 0 && ny < ih {
            let ax = origin_x + nx as u32;
            let ay = origin_y + ny as u32;
            if ax < atlas_rgba.width() && ay < atlas_rgba.height() {
                atlas_rgba.put_pixel(ax, ay, p);
            }
        }
    }
}

/// Flips selected pixels horizontally within their bounding box.
/// Returns the updated set of selected pixel coordinates.
#[allow(clippy::too_many_arguments)]
pub fn flip_selection_horizontal(
    atlas_rgba: &mut RgbaImage,
    origin_x: u32,
    origin_y: u32,
    w: u32,
    h: u32,
    selected_pixels: &std::collections::HashSet<(i32, i32)>,
) -> std::collections::HashSet<(i32, i32)> {
    if selected_pixels.is_empty() {
        return std::collections::HashSet::new();
    }
    let iw = w.max(1) as i32;
    let ih = h.max(1) as i32;

    let min_x = selected_pixels.iter().map(|p| p.0).min().unwrap_or(0);
    let max_x = selected_pixels.iter().map(|p| p.0).max().unwrap_or(0);

    let mut extracted = Vec::with_capacity(selected_pixels.len());
    for &(lx, ly) in selected_pixels {
        if lx >= 0 && ly >= 0 && lx < iw && ly < ih {
            let ax = origin_x + lx as u32;
            let ay = origin_y + ly as u32;
            if ax < atlas_rgba.width() && ay < atlas_rgba.height() {
                let p = *atlas_rgba.get_pixel(ax, ay);
                extracted.push(((lx, ly), p));
            }
        }
    }

    for &((lx, ly), _) in &extracted {
        let ax = origin_x + lx as u32;
        let ay = origin_y + ly as u32;
        if ax < atlas_rgba.width() && ay < atlas_rgba.height() {
            atlas_rgba.put_pixel(ax, ay, Rgba([0, 0, 0, 0]));
        }
    }

    let mut new_pixels = std::collections::HashSet::with_capacity(extracted.len());
    for ((lx, ly), p) in extracted {
        let nx = min_x + (max_x - lx);
        let ny = ly;
        if nx >= 0 && nx < iw && ny >= 0 && ny < ih {
            let ax = origin_x + nx as u32;
            let ay = origin_y + ny as u32;
            if ax < atlas_rgba.width() && ay < atlas_rgba.height() {
                atlas_rgba.put_pixel(ax, ay, p);
                new_pixels.insert((nx, ny));
            }
        }
    }

    new_pixels
}

/// Flips selected pixels vertically within their bounding box.
/// Returns the updated set of selected pixel coordinates.
#[allow(clippy::too_many_arguments)]
pub fn flip_selection_vertical(
    atlas_rgba: &mut RgbaImage,
    origin_x: u32,
    origin_y: u32,
    w: u32,
    h: u32,
    selected_pixels: &std::collections::HashSet<(i32, i32)>,
) -> std::collections::HashSet<(i32, i32)> {
    if selected_pixels.is_empty() {
        return std::collections::HashSet::new();
    }
    let iw = w.max(1) as i32;
    let ih = h.max(1) as i32;

    let min_y = selected_pixels.iter().map(|p| p.1).min().unwrap_or(0);
    let max_y = selected_pixels.iter().map(|p| p.1).max().unwrap_or(0);

    let mut extracted = Vec::with_capacity(selected_pixels.len());
    for &(lx, ly) in selected_pixels {
        if lx >= 0 && ly >= 0 && lx < iw && ly < ih {
            let ax = origin_x + lx as u32;
            let ay = origin_y + ly as u32;
            if ax < atlas_rgba.width() && ay < atlas_rgba.height() {
                let p = *atlas_rgba.get_pixel(ax, ay);
                extracted.push(((lx, ly), p));
            }
        }
    }

    for &((lx, ly), _) in &extracted {
        let ax = origin_x + lx as u32;
        let ay = origin_y + ly as u32;
        if ax < atlas_rgba.width() && ay < atlas_rgba.height() {
            atlas_rgba.put_pixel(ax, ay, Rgba([0, 0, 0, 0]));
        }
    }

    let mut new_pixels = std::collections::HashSet::with_capacity(extracted.len());
    for ((lx, ly), p) in extracted {
        let nx = lx;
        let ny = min_y + (max_y - ly);
        if nx >= 0 && nx < iw && ny >= 0 && ny < ih {
            let ax = origin_x + nx as u32;
            let ay = origin_y + ny as u32;
            if ax < atlas_rgba.width() && ay < atlas_rgba.height() {
                atlas_rgba.put_pixel(ax, ay, p);
                new_pixels.insert((nx, ny));
            }
        }
    }

    new_pixels
}

/// Rotates selected pixels 90° clockwise within their bounding box.
/// Returns the updated set of selected pixel coordinates.
#[allow(clippy::too_many_arguments)]
pub fn rotate_selection_90_cw(
    atlas_rgba: &mut RgbaImage,
    origin_x: u32,
    origin_y: u32,
    w: u32,
    h: u32,
    selected_pixels: &std::collections::HashSet<(i32, i32)>,
) -> std::collections::HashSet<(i32, i32)> {
    if selected_pixels.is_empty() {
        return std::collections::HashSet::new();
    }
    let iw = w.max(1) as i32;
    let ih = h.max(1) as i32;

    let Some((min_x, max_x, min_y, max_y)) = selection_in_bounds_bbox(selected_pixels, iw, ih)
    else {
        return HashSet::new();
    };

    let sel_w = max_x - min_x + 1;
    let sel_h = max_y - min_y + 1;
    let dst_min_x = min_x + (sel_w - sel_h) / 2;
    let dst_min_y = min_y + (sel_h - sel_w) / 2;

    let mut extracted = Vec::with_capacity(selected_pixels.len());
    for &(lx, ly) in selected_pixels {
        if lx >= 0 && ly >= 0 && lx < iw && ly < ih {
            let ax = origin_x + lx as u32;
            let ay = origin_y + ly as u32;
            if ax < atlas_rgba.width() && ay < atlas_rgba.height() {
                let p = *atlas_rgba.get_pixel(ax, ay);
                extracted.push(((lx, ly), p));
            }
        }
    }

    for &((lx, ly), _) in &extracted {
        let ax = origin_x + lx as u32;
        let ay = origin_y + ly as u32;
        if ax < atlas_rgba.width() && ay < atlas_rgba.height() {
            atlas_rgba.put_pixel(ax, ay, Rgba([0, 0, 0, 0]));
        }
    }

    let mut new_pixels = std::collections::HashSet::with_capacity(extracted.len());
    for ((lx, ly), p) in extracted {
        let rx = lx - min_x;
        let ry = ly - min_y;
        let nx = dst_min_x + (sel_h - 1 - ry);
        let ny = dst_min_y + rx;
        if nx >= 0 && nx < iw && ny >= 0 && ny < ih {
            let ax = origin_x + nx as u32;
            let ay = origin_y + ny as u32;
            if ax < atlas_rgba.width() && ay < atlas_rgba.height() {
                atlas_rgba.put_pixel(ax, ay, p);
                new_pixels.insert((nx, ny));
            }
        }
    }

    new_pixels
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum RotationAlgorithm {
    #[default]
    RotSprite,
    NearestNeighbor,
}

impl RotationAlgorithm {
    pub const ALL: [Self; 2] = [Self::RotSprite, Self::NearestNeighbor];
}

/// Scale2x pixel art upscaling algorithm (AdvMame2x).
/// Smooths diagonal edges without introducing new colors or blur.
pub fn scale2x(src: &RgbaImage) -> RgbaImage {
    let w = src.width();
    let h = src.height();
    let mut dst = RgbaImage::new(w * 2, h * 2);

    for y in 0..h {
        for x in 0..w {
            let p = *src.get_pixel(x, y);
            let a = if y > 0 { *src.get_pixel(x, y - 1) } else { p };
            let c = if y + 1 < h { *src.get_pixel(x, y + 1) } else { p };
            let d = if x > 0 { *src.get_pixel(x - 1, y) } else { p };
            let b = if x + 1 < w { *src.get_pixel(x + 1, y) } else { p };

            let mut e1 = p;
            let mut e2 = p;
            let mut e3 = p;
            let mut e4 = p;

            if c != a && d != b {
                if d == a { e1 = d; }
                if a == b { e2 = b; }
                if d == c { e3 = d; }
                if c == b { e4 = b; }
            }

            dst.put_pixel(2 * x,     2 * y,     e1);
            dst.put_pixel(2 * x + 1, 2 * y,     e2);
            dst.put_pixel(2 * x,     2 * y + 1, e3);
            dst.put_pixel(2 * x + 1, 2 * y + 1, e4);
        }
    }
    dst
}

/// Applies 3 passes of Scale2x to scale an image 8x.
pub fn scale8x(src: &RgbaImage) -> RgbaImage {
    let s2 = scale2x(src);
    let s4 = scale2x(&s2);
    scale2x(&s4)
}

/// Rotates an image using standard nearest-neighbor backward mapping.
pub fn rotate_image_nearest(src: &RgbaImage, angle_deg: f32) -> RgbaImage {
    let w = src.width();
    let h = src.height();
    if w == 0 || h == 0 || !angle_deg.is_finite() {
        return src.clone();
    }
    let mut dst = RgbaImage::from_pixel(w, h, Rgba([0, 0, 0, 0]));
    let rad = -angle_deg.to_radians();
    let cos_a = rad.cos();
    let sin_a = rad.sin();
    let cx = (w as f32 - 1.0) * 0.5;
    let cy = (h as f32 - 1.0) * 0.5;

    for y in 0..h {
        for x in 0..w {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let sx = (cx + dx * cos_a - dy * sin_a).round() as i32;
            let sy = (cy + dx * sin_a + dy * cos_a).round() as i32;
            if sx >= 0 && sx < w as i32 && sy >= 0 && sy < h as i32 {
                dst.put_pixel(x, y, *src.get_pixel(sx as u32, sy as u32));
            }
        }
    }
    dst
}

fn rotate_upscaled_voting(
    upscaled: &RgbaImage,
    w: u32,
    h: u32,
    factor: u32,
    angle_deg: f32,
) -> RgbaImage {
    let uw = upscaled.width() as i32;
    let uh = upscaled.height() as i32;
    let rad = -angle_deg.to_radians();
    let cos_a = rad.cos();
    let sin_a = rad.sin();
    let ucx = (uw as f32 - 1.0) * 0.5;
    let ucy = (uh as f32 - 1.0) * 0.5;

    let mut dst = RgbaImage::from_pixel(w, h, Rgba([0, 0, 0, 0]));
    let mut counts = [([0u8; 4], 0u8); 64];
    let total_samples = factor * factor;

    for y in 0..h {
        let start_y = y * factor;
        for x in 0..w {
            let start_x = x * factor;
            let mut unique_len = 0usize;
            let mut transparent_count = 0u32;

            for by in 0..factor {
                let dy = (start_y + by) as f32 - ucy;
                let dy_sin = dy * sin_a;
                let dy_cos = dy * cos_a;
                for bx in 0..factor {
                    let dx = (start_x + bx) as f32 - ucx;
                    let sx = (ucx + dx * cos_a - dy_sin).round() as i32;
                    let sy = (ucy + dx * sin_a + dy_cos).round() as i32;
                    if sx >= 0 && sx < uw && sy >= 0 && sy < uh {
                        let p = upscaled.get_pixel(sx as u32, sy as u32).0;
                        if p[3] == 0 {
                            transparent_count += 1;
                        } else {
                            let mut found = false;
                            for entry in &mut counts[..unique_len] {
                                if entry.0 == p {
                                    entry.1 += 1;
                                    found = true;
                                    break;
                                }
                            }
                            if !found && unique_len < counts.len() {
                                counts[unique_len] = (p, 1);
                                unique_len += 1;
                            }
                        }
                    } else {
                        transparent_count += 1;
                    }
                }
            }

            if transparent_count * 2 >= total_samples || unique_len == 0 {
                dst.put_pixel(x, y, Rgba([0, 0, 0, 0]));
            } else {
                let mut best_col = counts[0].0;
                let mut best_cnt = counts[0].1;
                for &(col, cnt) in &counts[1..unique_len] {
                    if cnt > best_cnt {
                        best_cnt = cnt;
                        best_col = col;
                    }
                }
                dst.put_pixel(x, y, Rgba(best_col));
            }
        }
    }

    dst
}

/// Rotates an image using the RotSprite algorithm (adaptive Scale2x upscaling capped to prevent OOM on large frames).
pub fn rotate_image_rotsprite(src: &RgbaImage, angle_deg: f32) -> RgbaImage {
    let w = src.width();
    let h = src.height();
    if w == 0 || h == 0 || !angle_deg.is_finite() {
        return src.clone();
    }
    let pixels = (w as u64) * (h as u64);
    if pixels <= 128 * 128 {
        let upscaled = scale8x(src);
        rotate_upscaled_voting(&upscaled, w, h, 8, angle_deg)
    } else if pixels <= 256 * 256 {
        let s2 = scale2x(src);
        let upscaled = scale2x(&s2);
        rotate_upscaled_voting(&upscaled, w, h, 4, angle_deg)
    } else if pixels <= 512 * 512 {
        let upscaled = scale2x(src);
        rotate_upscaled_voting(&upscaled, w, h, 2, angle_deg)
    } else {
        rotate_image_nearest(src, angle_deg)
    }
}

/// Rotates an image using either RotSprite or Nearest-Neighbor algorithm.
pub fn rotate_image(src: &RgbaImage, angle_deg: f32, algorithm: RotationAlgorithm) -> RgbaImage {
    match algorithm {
        RotationAlgorithm::RotSprite => rotate_image_rotsprite(src, angle_deg),
        RotationAlgorithm::NearestNeighbor => rotate_image_nearest(src, angle_deg),
    }
}

/// Rotates an entire frame region by an arbitrary angle.
pub fn rotate_region_arbitrary(
    atlas_rgba: &mut RgbaImage,
    origin_x: u32,
    origin_y: u32,
    w: u32,
    h: u32,
    angle_deg: f32,
    algorithm: RotationAlgorithm,
) {
    if w == 0 || h == 0 {
        return;
    }
    let mut temp = RgbaImage::from_pixel(w, h, Rgba([0, 0, 0, 0]));
    for y in 0..h {
        for x in 0..w {
            let ax = origin_x + x;
            let ay = origin_y + y;
            if ax < atlas_rgba.width() && ay < atlas_rgba.height() {
                temp.put_pixel(x, y, *atlas_rgba.get_pixel(ax, ay));
            }
        }
    }

    let rotated = rotate_image(&temp, angle_deg, algorithm);

    for y in 0..h {
        for x in 0..w {
            let ax = origin_x + x;
            let ay = origin_y + y;
            if ax < atlas_rgba.width() && ay < atlas_rgba.height() {
                atlas_rgba.put_pixel(ax, ay, *rotated.get_pixel(x, y));
            }
        }
    }
}

fn selection_in_bounds_bbox(
    selected_pixels: &HashSet<(i32, i32)>,
    iw: i32,
    ih: i32,
) -> Option<(i32, i32, i32, i32)> {
    let mut in_bounds = selected_pixels
        .iter()
        .copied()
        .filter(|&(lx, ly)| lx >= 0 && ly >= 0 && lx < iw && ly < ih);
    let first = in_bounds.next()?;
    let (mut min_x, mut max_x, mut min_y, mut max_y) = (first.0, first.0, first.1, first.1);
    for (lx, ly) in in_bounds {
        min_x = min_x.min(lx);
        max_x = max_x.max(lx);
        min_y = min_y.min(ly);
        max_y = max_y.max(ly);
    }
    Some((min_x, max_x, min_y, max_y))
}

/// Rotates selected pixels by an arbitrary angle within their bounding box.
/// Returns the updated set of selected pixel coordinates.
#[allow(clippy::too_many_arguments)]
pub fn rotate_selection_arbitrary(
    atlas_rgba: &mut RgbaImage,
    origin_x: u32,
    origin_y: u32,
    w: u32,
    h: u32,
    angle_deg: f32,
    algorithm: RotationAlgorithm,
    selected_pixels: &HashSet<(i32, i32)>,
) -> HashSet<(i32, i32)> {
    if selected_pixels.is_empty() || w == 0 || h == 0 {
        return HashSet::new();
    }
    let iw = w as i32;
    let ih = h as i32;

    let Some((min_x, max_x, min_y, max_y)) = selection_in_bounds_bbox(selected_pixels, iw, ih)
    else {
        return HashSet::new();
    };

    let sel_w = (max_x - min_x + 1) as u32;
    let sel_h = (max_y - min_y + 1) as u32;
    let diag = (sel_w as f32).hypot(sel_h as f32).ceil() as u32 + 2;
    // Match patch parity to selection parity so even-sized selections do not drift (+1, +1)
    let patch_w = diag + ((diag ^ sel_w) & 1);
    let patch_h = diag + ((diag ^ sel_h) & 1);
    let base_x = min_x - ((patch_w - sel_w) / 2) as i32;
    let base_y = min_y - ((patch_h - sel_h) / 2) as i32;

    let mut patch = RgbaImage::from_pixel(patch_w, patch_h, Rgba([0, 0, 0, 0]));
    let mut mask_patch = RgbaImage::from_pixel(patch_w, patch_h, Rgba([0, 0, 0, 0]));

    // 1. Copy selected pixels and mask to patches
    for &(lx, ly) in selected_pixels {
        if lx >= 0 && ly >= 0 && lx < iw && ly < ih {
            let px = lx - base_x;
            let py = ly - base_y;
            if px >= 0 && px < patch_w as i32 && py >= 0 && py < patch_h as i32 {
                mask_patch.put_pixel(px as u32, py as u32, Rgba([255, 255, 255, 255]));
                let ax = origin_x + lx as u32;
                let ay = origin_y + ly as u32;
                if ax < atlas_rgba.width() && ay < atlas_rgba.height() {
                    let p = *atlas_rgba.get_pixel(ax, ay);
                    patch.put_pixel(px as u32, py as u32, p);
                }
            }
        }
    }

    // 2. Clear old positions in atlas
    for &(lx, ly) in selected_pixels {
        if lx >= 0 && ly >= 0 && lx < iw && ly < ih {
            let ax = origin_x + lx as u32;
            let ay = origin_y + ly as u32;
            if ax < atlas_rgba.width() && ay < atlas_rgba.height() {
                atlas_rgba.put_pixel(ax, ay, Rgba([0, 0, 0, 0]));
            }
        }
    }

    // 3. Rotate the pixel patch and the selection mask
    let rotated = rotate_image(&patch, angle_deg, algorithm);
    let rotated_mask = rotate_image_nearest(&mask_patch, angle_deg);

    // 4. Write back rotated pixels and preserve rotated mask (including transparent pixels)
    let mut new_pixels = HashSet::with_capacity(selected_pixels.len());

    for py in 0..patch_h {
        for px in 0..patch_w {
            let p = *rotated.get_pixel(px, py);
            let in_mask = rotated_mask.get_pixel(px, py)[3] > 0 || p[3] > 0;
            if in_mask {
                let nx = base_x + px as i32;
                let ny = base_y + py as i32;
                if nx >= 0 && nx < iw && ny >= 0 && ny < ih {
                    if p[3] > 0 {
                        let ax = origin_x + nx as u32;
                        let ay = origin_y + ny as u32;
                        if ax < atlas_rgba.width() && ay < atlas_rgba.height() {
                            atlas_rgba.put_pixel(ax, ay, p);
                        }
                    }
                    new_pixels.insert((nx, ny));
                }
            }
        }
    }

    new_pixels
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn test_flip_and_rotate_selection() {
        let mut img = RgbaImage::from_pixel(8, 8, Rgba([0, 0, 0, 0]));
        img.put_pixel(1, 1, Rgba([255, 0, 0, 255]));
        img.put_pixel(2, 1, Rgba([0, 255, 0, 255]));

        let mut sel = HashSet::new();
        sel.insert((1, 1));
        sel.insert((2, 1));

        // Flip horizontal inside [1..2, 1..1]
        let flipped = flip_selection_horizontal(&mut img, 0, 0, 8, 8, &sel);
        assert!(flipped.contains(&(1, 1)));
        assert!(flipped.contains(&(2, 1)));
        assert_eq!(*img.get_pixel(1, 1), Rgba([0, 255, 0, 255]));
        assert_eq!(*img.get_pixel(2, 1), Rgba([255, 0, 0, 255]));
    }

    #[test]
    fn test_rotate_selection_90_cw_mixed_parity_no_gap() {
        let mut img = RgbaImage::from_pixel(16, 16, Rgba([0, 0, 0, 0]));
        let mut sel = HashSet::new();
        // 4x3 solid block (even width = 4, odd height = 3) at [2..=5, 2..=4]
        for y in 2..=4 {
            for x in 2..=5 {
                img.put_pixel(x as u32, y as u32, Rgba([255, 128, 0, 255]));
                sel.insert((x, y));
            }
        }
        assert_eq!(sel.len(), 12);

        let rotated_sel = rotate_selection_90_cw(&mut img, 0, 0, 16, 16, &sel);
        // Must preserve all 12 pixels contiguously with no 1px gap!
        assert_eq!(rotated_sel.len(), 12);
        let min_x = rotated_sel.iter().map(|p| p.0).min().unwrap();
        let max_x = rotated_sel.iter().map(|p| p.0).max().unwrap();
        let min_y = rotated_sel.iter().map(|p| p.1).min().unwrap();
        let max_y = rotated_sel.iter().map(|p| p.1).max().unwrap();
        assert_eq!(max_x - min_x + 1, 3);
        assert_eq!(max_y - min_y + 1, 4);
    }

    #[test]
    fn test_scale2x_and_rotsprite() {
        let mut img = RgbaImage::from_pixel(2, 2, Rgba([0, 0, 0, 0]));
        img.put_pixel(0, 0, Rgba([255, 0, 0, 255]));
        img.put_pixel(1, 1, Rgba([255, 0, 0, 255]));

        let scaled = scale2x(&img);
        assert_eq!(scaled.width(), 4);
        assert_eq!(scaled.height(), 4);

        let rotated = rotate_image(&img, 90.0, RotationAlgorithm::RotSprite);
        assert_eq!(rotated.width(), 2);
        assert_eq!(rotated.height(), 2);
    }

    #[test]
    fn test_rotate_selection_arbitrary() {
        let mut img = RgbaImage::from_pixel(8, 8, Rgba([0, 0, 0, 0]));
        img.put_pixel(3, 3, Rgba([255, 0, 0, 255]));
        img.put_pixel(4, 3, Rgba([255, 0, 0, 255]));

        let mut sel = HashSet::new();
        sel.insert((3, 3));
        sel.insert((4, 3));

        let res = rotate_selection_arbitrary(&mut img, 0, 0, 8, 8, 90.0, RotationAlgorithm::NearestNeighbor, &sel);
        assert!(!res.is_empty());
    }

    #[test]
    fn test_rotate_selection_arbitrary_even_size_no_drift() {
        for alg in [RotationAlgorithm::NearestNeighbor, RotationAlgorithm::RotSprite] {
            let mut img = RgbaImage::from_pixel(8, 8, Rgba([0, 0, 0, 0]));
            let mut sel = HashSet::new();
            for y in 2..=3 {
                for x in 2..=3 {
                    img.put_pixel(x as u32, y as u32, Rgba([255, 100, 0, 255]));
                    sel.insert((x, y));
                }
            }
            let res = rotate_selection_arbitrary(&mut img, 0, 0, 8, 8, 180.0, alg, &sel);
            assert_eq!(res, sel, "Even 2x2 selection drifted with {:?}", alg);
        }
    }

    #[test]
    fn test_rotate_image_non_finite_angle_returns_clone() {
        let mut img = RgbaImage::from_pixel(4, 4, Rgba([0, 0, 0, 0]));
        img.put_pixel(1, 2, Rgba([10, 20, 30, 255]));
        assert_eq!(rotate_image(&img, f32::NAN, RotationAlgorithm::NearestNeighbor), img);
        assert_eq!(rotate_image(&img, f32::INFINITY, RotationAlgorithm::RotSprite), img);
    }
}
