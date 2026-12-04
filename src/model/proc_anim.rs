use crate::model::palette::PaletteColorMatcher;
use crate::tools::fill::BAYER_4X4;
use image::{Rgba, RgbaImage};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ProcAnimKind {
    #[default]
    ColorCycle,
    Breathing,
    HitEffect,
    AfterimageTrail,
    GroundShadow,
}

/// Cyclically shifts palette slots `start_slot..=end_slot` across `frame_count` generated frames.
pub fn generate_color_cycle_frames(
    src: &RgbaImage,
    palette: &[[u8; 4]],
    start_slot: usize,
    end_slot: usize,
    frame_count: usize,
) -> Vec<RgbaImage> {
    let count = frame_count.max(1);
    if palette.len() < 2 {
        return vec![src.clone(); count];
    }
    let s = start_slot.min(palette.len() - 1);
    let e = end_slot.min(palette.len() - 1).max(s);
    let range_len = e - s + 1;
    if range_len < 2 {
        return vec![src.clone(); count];
    }

    let mut out = Vec::with_capacity(count);
    for k in 0..count {
        let mut frame = src.clone();
        for px in frame.pixels_mut() {
            if px[3] == 0 {
                continue;
            }
            for idx in 0..range_len {
                let target = palette[s + idx];
                if px[0] == target[0] && px[1] == target[1] && px[2] == target[2] {
                    let next = palette[s + (idx + k) % range_len];
                    px[0] = next[0];
                    px[1] = next[1];
                    px[2] = next[2];
                    break;
                }
            }
        }
        out.push(frame);
    }
    out
}

/// Generates a subtle Auto-Idle breathing loop, shifting upper pixels above `split_ratio` vertically.
pub fn generate_breathing_frames(
    src: &RgbaImage,
    frame_count: usize,
    split_ratio: f32,
    amplitude_px: i32,
) -> Vec<RgbaImage> {
    let count = frame_count.max(1);
    let w = src.width();
    let h = src.height();
    if w == 0 || h <= 1 {
        return vec![src.clone(); count];
    }
    let split_y = ((h as f32 * split_ratio.clamp(0.1, 0.9)).round() as u32).clamp(1, h - 1);

    let mut out = Vec::with_capacity(count);
    for k in 0..count {
        let phase = (k as f32 / count as f32) * std::f32::consts::TAU;
        let dy = (phase.sin() * amplitude_px as f32).round() as i32;
        let mut frame = RgbaImage::from_pixel(w, h, Rgba([0, 0, 0, 0]));

        // Keep lower body / grounded feet anchored
        for y in split_y..h {
            for x in 0..w {
                frame.put_pixel(x, y, *src.get_pixel(x, y));
            }
        }

        // Shift upper body vertically
        for y in 0..split_y {
            let dst_y = y as i32 + dy;
            if dst_y >= 0 && (dst_y as u32) < h {
                for x in 0..w {
                    let p = *src.get_pixel(x, y);
                    if p[3] > 0 {
                        frame.put_pixel(x, dst_y as u32, p);
                    }
                }
            }
        }

        // Bridge any upward seam gap between upper and lower halves
        if dy < 0 && split_y > 0 {
            let seam_start = (split_y as i32 + dy).max(0) as u32;
            for gap_y in seam_start..split_y {
                for x in 0..w {
                    if frame.get_pixel(x, gap_y)[3] == 0 && src.get_pixel(x, split_y - 1)[3] > 0 {
                        let p = *src.get_pixel(x, split_y);
                        if p[3] > 0 {
                            frame.put_pixel(x, gap_y, p);
                        }
                    }
                }
            }
        }
        out.push(frame);
    }
    out
}

/// Generates a hit-flash and decaying horizontal pixel shake sequence.
pub fn generate_hit_effect_frames(
    src: &RgbaImage,
    frame_count: usize,
    flash_color: [u8; 4],
    flash_strength: f32,
    shake_px: i32,
) -> Vec<RgbaImage> {
    let count = frame_count.max(1);
    let w = src.width();
    let h = src.height();
    let strength_base = flash_strength.clamp(0.0, 1.0);
    let mut out = Vec::with_capacity(count);

    for k in 0..count {
        let progress = k as f32 / count as f32;
        let decay = (1.0 - progress).clamp(0.0, 1.0);
        let mag = ((shake_px.abs() as f32) * decay).round() as i32;
        let dx = if mag == 0 {
            0
        } else if k % 2 == 0 {
            mag
        } else {
            -mag
        };
        let flash = strength_base * decay;
        let inv = 1.0 - flash;

        let mut frame = RgbaImage::from_pixel(w, h, Rgba([0, 0, 0, 0]));
        for y in 0..h {
            for x in 0..w {
                let src_x = x as i32 - dx;
                if src_x >= 0 && (src_x as u32) < w {
                    let p = *src.get_pixel(src_x as u32, y);
                    if p[3] > 0 {
                        let r = (p[0] as f32 * inv + flash_color[0] as f32 * flash)
                            .round()
                            .clamp(0.0, 255.0) as u8;
                        let g = (p[1] as f32 * inv + flash_color[1] as f32 * flash)
                            .round()
                            .clamp(0.0, 255.0) as u8;
                        let b = (p[2] as f32 * inv + flash_color[2] as f32 * flash)
                            .round()
                            .clamp(0.0, 255.0) as u8;
                        frame.put_pixel(x, y, Rgba([r, g, b, p[3]]));
                    }
                }
            }
        }
        out.push(frame);
    }
    out
}

/// Composites `1..=trail_count` tinted ghosts from preceding frames onto transparent background pixels.
pub fn apply_afterimage_trail(
    frames: &[RgbaImage],
    trail_count: usize,
    tint: [u8; 4],
    dither: bool,
) -> Vec<RgbaImage> {
    if frames.is_empty() || trail_count == 0 {
        return frames.to_vec();
    }
    let n = frames.len();
    let mut out = Vec::with_capacity(n);

    for (i, cur) in frames.iter().enumerate() {
        let w = cur.width();
        let h = cur.height();
        let mut dst = cur.clone();

        for step in 1..=trail_count.min(n.saturating_sub(1).max(1)) {
            let prev_idx = (i + n - (step % n)) % n;
            let prev = &frames[prev_idx];
            if prev.width() != w || prev.height() != h {
                continue;
            }
            let falloff = (1.0 - step as f32 / (trail_count + 1) as f32) * 0.75;
            for y in 0..h {
                for x in 0..w {
                    if dst.get_pixel(x, y)[3] > 0 {
                        continue;
                    }
                    let gp = *prev.get_pixel(x, y);
                    if gp[3] == 0 {
                        continue;
                    }
                    if dither {
                        let threshold = BAYER_4X4[(y as usize) & 3][(x as usize) & 3];
                        if falloff < threshold {
                            continue;
                        }
                    }
                    let r = ((gp[0] as f32 * 0.35) + (tint[0] as f32 * 0.65))
                        .round()
                        .clamp(0.0, 255.0) as u8;
                    let g = ((gp[1] as f32 * 0.35) + (tint[1] as f32 * 0.65))
                        .round()
                        .clamp(0.0, 255.0) as u8;
                    let b = ((gp[2] as f32 * 0.35) + (tint[2] as f32 * 0.65))
                        .round()
                        .clamp(0.0, 255.0) as u8;
                    let a = if dither {
                        gp[3]
                    } else {
                        (gp[3] as f32 * falloff).round().clamp(1.0, 255.0) as u8
                    };
                    dst.put_pixel(x, y, Rgba([r, g, b, a]));
                }
            }
        }
        out.push(dst);
    }
    out
}

/// Renders an elliptical contact shadow beneath each frame's opaque silhouette on transparent pixels only.
pub fn apply_ground_shadow(
    frames: &[RgbaImage],
    shadow_color: [u8; 4],
    height_ratio: f32,
    y_offset: i32,
    dither: bool,
) -> Vec<RgbaImage> {
    let mut out = Vec::with_capacity(frames.len());
    let ratio = height_ratio.clamp(0.1, 1.0);

    for src in frames {
        let w = src.width();
        let h = src.height();
        let mut dst = src.clone();

        let mut min_x = w as i32;
        let mut max_x = -1i32;
        let mut max_y = -1i32;
        for y in 0..h {
            for x in 0..w {
                if src.get_pixel(x, y)[3] > 0 {
                    min_x = min_x.min(x as i32);
                    max_x = max_x.max(x as i32);
                    max_y = max_y.max(y as i32);
                }
            }
        }

        if max_x >= min_x && max_y >= 0 {
            let cx = (min_x + max_x) as f32 * 0.5;
            let cy = max_y as f32 + y_offset as f32;
            let rx = ((max_x - min_x + 1) as f32 * 0.5).max(1.0);
            let ry = (rx * ratio).max(1.0);

            for y in 0..h as i32 {
                for x in 0..w as i32 {
                    if dst.get_pixel(x as u32, y as u32)[3] > 0 {
                        continue;
                    }
                    let nx = (x as f32 - cx) / rx;
                    let ny = (y as f32 - cy) / ry;
                    if nx * nx + ny * ny <= 1.0 {
                        if dither && (x + y).rem_euclid(2) == 1 {
                            continue;
                        }
                        dst.put_pixel(x as u32, y as u32, Rgba(shadow_color));
                    }
                }
            }
        }

        out.push(dst);
    }
    out
}

#[derive(Debug, Clone)]
pub struct SlashArcConfig {
    /// Normalized `(0.0..=1.0)` quadratic Bézier control points `[start, bend, tip]`.
    pub p0: [f32; 2],
    pub p1: [f32; 2],
    pub p2: [f32; 2],
    pub width: f32,
    pub frame_count: usize,
    pub trail_len_pct: f32,
    pub c0: [u8; 4],
    pub c1: [u8; 4],
    pub dither_alpha: bool,
    pub outline_color: Option<[u8; 4]>,
    pub composite_over_sprite: bool,
}

impl Default for SlashArcConfig {
    fn default() -> Self {
        Self {
            p0: [0.18, 0.78],
            p1: [0.55, 0.12],
            p2: [0.85, 0.52],
            width: 4.0,
            frame_count: 6,
            trail_len_pct: 0.55,
            c0: [255, 250, 200, 255],
            c1: [95, 195, 255, 255],
            dither_alpha: false,
            outline_color: None,
            composite_over_sprite: true,
        }
    }
}

/// Renders one step `k` (out of `count` total steps) of a weapon/magic slash arc onto `base`.
fn render_slash_arc_step(base: &RgbaImage, k: usize, count: usize, cfg: &SlashArcConfig) -> RgbaImage {
    if base.width() == 0 || base.height() == 0 {
        return RgbaImage::new(0, 0);
    }
    let w = base.width();
    let h = base.height();
    let count = count.max(1);
    let trail_len = cfg.trail_len_pct.clamp(0.15, 1.0);
    let max_width = cfg.width.clamp(1.0, 24.0);

    let p0 = [cfg.p0[0] * (w as f32 - 1.0), cfg.p0[1] * (h as f32 - 1.0)];
    let p1 = [cfg.p1[0] * (w as f32 - 1.0), cfg.p1[1] * (h as f32 - 1.0)];
    let p2 = [cfg.p2[0] * (w as f32 - 1.0), cfg.p2[1] * (h as f32 - 1.0)];

    let head = (k as f32 + 1.0) / count as f32;
    let tail = (head - trail_len).max(0.0);

    let mut arc_mask = HashSet::new();
    let mut arc_buf = RgbaImage::from_pixel(w, h, Rgba([0, 0, 0, 0]));

    let samples = ((w.max(h) as usize) * 3).max(48);
    for s in 0..=samples {
        let local = s as f32 / samples as f32;
        let t = tail + (head - tail) * local;
        let inv = 1.0 - t;
        let bx = inv * inv * p0[0] + 2.0 * inv * t * p1[0] + t * t * p2[0];
        let by = inv * inv * p0[1] + 2.0 * inv * t * p1[1] + t * t * p2[1];

        let radius = (0.5 + local * (max_width * 0.5 - 0.5)).max(0.5);
        let r_ceil = radius.ceil() as i32;
        let col = lerp_rgba(cfg.c1, cfg.c0, local);

        for dy in -r_ceil..=r_ceil {
            for dx in -r_ceil..=r_ceil {
                let px = bx.round() as i32 + dx;
                let py = by.round() as i32 + dy;
                if px < 0 || py < 0 || px >= w as i32 || py >= h as i32 {
                    continue;
                }
                if (dx as f32) * (dx as f32) + (dy as f32) * (dy as f32) <= radius * radius {
                    if cfg.dither_alpha {
                        let thresh = BAYER_4X4[(py as usize) & 3][(px as usize) & 3];
                        if local * 1.15 < thresh {
                            continue;
                        }
                    }
                    arc_buf.put_pixel(px as u32, py as u32, Rgba(col));
                    arc_mask.insert((px, py));
                }
            }
        }
    }

    if let Some(ol_col) = cfg.outline_color {
        let ol_rgba = Rgba(ol_col);
        for &(px, py) in &arc_mask {
            for (ox, oy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let nx = px + ox;
                let ny = py + oy;
                if nx >= 0
                    && ny >= 0
                    && nx < w as i32
                    && ny < h as i32
                    && !arc_mask.contains(&(nx, ny))
                {
                    arc_buf.put_pixel(nx as u32, ny as u32, ol_rgba);
                }
            }
        }
    }

    let mut frame = if cfg.composite_over_sprite {
        base.clone()
    } else {
        RgbaImage::from_pixel(w, h, Rgba([0, 0, 0, 0]))
    };
    for y in 0..h {
        for x in 0..w {
            let ap = *arc_buf.get_pixel(x, y);
            if ap[3] > 0 {
                if ap[3] == 255 || !cfg.composite_over_sprite {
                    frame.put_pixel(x, y, ap);
                } else {
                    let bp = *frame.get_pixel(x, y);
                    if bp[3] == 0 {
                        frame.put_pixel(x, y, ap);
                    } else {
                        let sa = ap[3] as f32 / 255.0;
                        let da = bp[3] as f32 / 255.0;
                        let out_a = sa + da * (1.0 - sa);
                        if out_a <= 1e-5 {
                            continue;
                        }
                        let inv = 1.0 - sa;
                        frame.put_pixel(
                            x,
                            y,
                            Rgba([
                                ((ap[0] as f32 * sa + bp[0] as f32 * da * inv) / out_a)
                                    .round()
                                    .clamp(0.0, 255.0) as u8,
                                ((ap[1] as f32 * sa + bp[1] as f32 * da * inv) / out_a)
                                    .round()
                                    .clamp(0.0, 255.0) as u8,
                                ((ap[2] as f32 * sa + bp[2] as f32 * da * inv) / out_a)
                                    .round()
                                    .clamp(0.0, 255.0) as u8,
                                (out_a * 255.0).round().clamp(1.0, 255.0) as u8,
                            ]),
                        );
                    }
                }
            }
        }
    }
    frame
}

/// Generates an animated weapon/magic slash arc along a quadratic Bézier curve from a single base image.
pub fn generate_slash_arc_frames(src: &RgbaImage, cfg: &SlashArcConfig) -> Vec<RgbaImage> {
    let count = cfg.frame_count.clamp(2, 24);
    (0..count)
        .map(|k| render_slash_arc_step(src, k, count, cfg))
        .collect()
}

/// Synchronizes a sweeping slash arc across an existing animation frame sequence, compositing step `k` onto `base_frames[k]`.
pub fn generate_slash_arc_on_frames(base_frames: &[RgbaImage], cfg: &SlashArcConfig) -> Vec<RgbaImage> {
    if base_frames.is_empty() {
        return Vec::new();
    }
    let count = base_frames.len().max(1);
    base_frames
        .iter()
        .enumerate()
        .map(|(k, base)| render_slash_arc_step(base, k, count, cfg))
        .collect()
}

/// Quantizes all non-transparent pixels in `frames` to the nearest colors in `palette`, preserving alpha.
pub fn quantize_frames_to_palette(frames: &mut [RgbaImage], palette: &[[u8; 4]]) {
    if palette.is_empty() {
        return;
    }
    let mut matcher = PaletteColorMatcher::new(palette);
    for img in frames.iter_mut() {
        for px in img.pixels_mut() {
            if px[3] > 0 {
                px.0 = matcher.match_color(px.0);
            }
        }
    }
}

fn lerp_rgba(a: [u8; 4], b: [u8; 4], t: f32) -> [u8; 4] {
    let t = t.clamp(0.0, 1.0);
    let inv = 1.0 - t;
    [
        (a[0] as f32 * inv + b[0] as f32 * t).round().clamp(0.0, 255.0) as u8,
        (a[1] as f32 * inv + b[1] as f32 * t).round().clamp(0.0, 255.0) as u8,
        (a[2] as f32 * inv + b[2] as f32 * t).round().clamp(0.0, 255.0) as u8,
        (a[3] as f32 * inv + b[3] as f32 * t).round().clamp(0.0, 255.0) as u8,
    ]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NineSliceConfig {
    pub left: u32,
    pub right: u32,
    pub top: u32,
    pub bottom: u32,
    pub target_w: u32,
    pub target_h: u32,
}

impl Default for NineSliceConfig {
    fn default() -> Self {
        Self {
            left: 4,
            right: 4,
            top: 4,
            bottom: 4,
            target_w: 64,
            target_h: 40,
        }
    }
}

/// Stretches `src` to `cfg.target_w × cfg.target_h` preserving the 4 corner margins.
pub fn render_nine_slice_preview(src: &RgbaImage, cfg: &NineSliceConfig) -> RgbaImage {
    let dw = cfg.target_w.clamp(1, 512);
    let dh = cfg.target_h.clamp(1, 512);
    let mut dst = RgbaImage::from_pixel(dw, dh, Rgba([0, 0, 0, 0]));
    if src.width() == 0 || src.height() == 0 {
        return dst;
    }
    let sw = src.width();
    let sh = src.height();

    let left = cfg.left.min(sw);
    let right = cfg.right.min(sw.saturating_sub(left));
    let top = cfg.top.min(sh);
    let bottom = cfg.bottom.min(sh.saturating_sub(top));

    let map_axis = |d_coord: u32, d_len: u32, m_start: u32, m_end: u32, s_len: u32| -> u32 {
        if d_coord < m_start.min(d_len) {
            d_coord.min(s_len - 1)
        } else if d_coord >= d_len.saturating_sub(m_end) {
            let offset_from_end = d_len - 1 - d_coord;
            s_len.saturating_sub(1 + offset_from_end)
        } else {
            let dst_mid = d_len.saturating_sub(m_start + m_end).max(1);
            let src_mid = s_len.saturating_sub(m_start + m_end).max(1);
            let rel = d_coord.saturating_sub(m_start);
            (m_start + (rel * src_mid) / dst_mid).min(s_len - 1)
        }
    };

    for dy in 0..dh {
        let sy = map_axis(dy, dh, top, bottom, sh);
        for dx in 0..dw {
            let sx = map_axis(dx, dw, left, right, sw);
            dst.put_pixel(dx, dy, *src.get_pixel(sx, sy));
        }
    }
    dst
}

/// Serializes 9-slice margin metrics into a compact JSON snippet for game engines.
pub fn format_nine_slice_json(cfg: &NineSliceConfig) -> String {
    format!(
        "{{\n  \"left\": {},\n  \"right\": {},\n  \"top\": {},\n  \"bottom\": {},\n  \"targetWidth\": {},\n  \"targetHeight\": {}\n}}",
        cfg.left, cfg.right, cfg.top, cfg.bottom, cfg.target_w, cfg.target_h
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_color_cycle_shifts_range_and_preserves_alpha() {
        let palette = [
            [10, 0, 0, 255],
            [20, 0, 0, 255],
            [30, 0, 0, 255],
            [200, 200, 200, 255],
        ];
        let mut src = RgbaImage::from_pixel(2, 2, Rgba([0, 0, 0, 0]));
        src.put_pixel(0, 0, Rgba([10, 0, 0, 255]));
        src.put_pixel(1, 0, Rgba([200, 200, 200, 255]));
        let frames = generate_color_cycle_frames(&src, &palette, 0, 2, 3);
        assert_eq!(frames.len(), 3);
        assert_eq!(*frames[1].get_pixel(0, 0), Rgba([20, 0, 0, 255]));
        assert_eq!(*frames[2].get_pixel(0, 0), Rgba([30, 0, 0, 255]));
        assert_eq!(*frames[1].get_pixel(1, 0), Rgba([200, 200, 200, 255]));
        assert_eq!(frames[1].get_pixel(0, 1)[3], 0);
    }

    #[test]
    fn test_breathing_keeps_feet_anchored() {
        let mut src = RgbaImage::from_pixel(4, 8, Rgba([0, 0, 0, 0]));
        src.put_pixel(1, 2, Rgba([255, 0, 0, 255]));
        src.put_pixel(1, 7, Rgba([0, 255, 0, 255]));
        let frames = generate_breathing_frames(&src, 4, 0.5, 1);
        assert_eq!(frames.len(), 4);
        assert_eq!(*frames[1].get_pixel(1, 7), Rgba([0, 255, 0, 255]));
        assert_eq!(*frames[1].get_pixel(1, 3), Rgba([255, 0, 0, 255]));
    }

    #[test]
    fn test_hit_effect_flashes_and_shakes() {
        let mut src = RgbaImage::from_pixel(6, 6, Rgba([0, 0, 0, 0]));
        src.put_pixel(3, 3, Rgba([20, 40, 60, 255]));
        let frames = generate_hit_effect_frames(&src, 4, [255, 255, 255, 255], 1.0, 1);
        assert_eq!(frames.len(), 4);
        assert_eq!(*frames[0].get_pixel(4, 3), Rgba([255, 255, 255, 255]));
    }

    #[test]
    fn test_afterimage_trail_adds_ghost_behind_moving_pixel() {
        let mut f0 = RgbaImage::from_pixel(4, 4, Rgba([0, 0, 0, 0]));
        f0.put_pixel(0, 1, Rgba([255, 255, 255, 255]));
        let mut f1 = RgbaImage::from_pixel(4, 4, Rgba([0, 0, 0, 0]));
        f1.put_pixel(2, 1, Rgba([255, 255, 255, 255]));
        let out = apply_afterimage_trail(&[f0, f1], 1, [80, 160, 255, 255], false);
        assert!(out[1].get_pixel(0, 1)[3] > 0);
        assert_eq!(*out[1].get_pixel(2, 1), Rgba([255, 255, 255, 255]));
    }

    #[test]
    fn test_ground_shadow_adds_shadow_below_silhouette() {
        let mut src = RgbaImage::from_pixel(8, 8, Rgba([0, 0, 0, 0]));
        for x in 2..=5 {
            src.put_pixel(x, 4, Rgba([200, 100, 50, 255]));
        }
        let out = apply_ground_shadow(&[src], [10, 10, 20, 180], 0.4, 1, false);
        assert!(out[0].get_pixel(3, 5)[3] > 0);
        assert_eq!(*out[0].get_pixel(3, 4), Rgba([200, 100, 50, 255]));
    }

    #[test]
    fn test_slash_arc_draws_sweeping_frames_with_outline() {
        let src = RgbaImage::from_pixel(16, 16, Rgba([0, 0, 0, 0]));
        let cfg = SlashArcConfig {
            outline_color: Some([10, 10, 10, 255]),
            frame_count: 4,
            ..Default::default()
        };
        let frames = generate_slash_arc_frames(&src, &cfg);
        assert_eq!(frames.len(), 4);
        assert!(frames.iter().all(|f| f.pixels().any(|p| p[3] > 0)));
    }

    #[test]
    fn test_slash_arc_sync_with_existing_frames() {
        let base_frames: Vec<RgbaImage> = (0..5u8)
            .map(|k| {
                let mut img = RgbaImage::from_pixel(16, 16, Rgba([0, 0, 0, 0]));
                // Put unique marker pixel away from the top-right slash sweep
                img.put_pixel(0, 15, Rgba([10 + k * 20, 50, 100, 255]));
                img
            })
            .collect();
        let cfg = SlashArcConfig {
            frame_count: 99,
            width: 2.0,
            composite_over_sprite: true,
            ..Default::default()
        };
        let synced = generate_slash_arc_on_frames(&base_frames, &cfg);
        assert_eq!(synced.len(), 5);
        for (k, frame) in synced.iter().enumerate() {
            assert_eq!(
                *frame.get_pixel(0, 15),
                Rgba([10 + (k as u8) * 20, 50, 100, 255])
            );
            assert!(frame.pixels().filter(|p| p[3] > 0).count() > 1);
        }
    }

    #[test]
    fn test_nine_slice_preserves_corners_and_resizes() {
        let mut src = RgbaImage::from_pixel(8, 8, Rgba([100, 100, 100, 255]));
        src.put_pixel(0, 0, Rgba([255, 0, 0, 255]));
        src.put_pixel(7, 7, Rgba([0, 255, 0, 255]));
        let cfg = NineSliceConfig {
            left: 2,
            right: 2,
            top: 2,
            bottom: 2,
            target_w: 20,
            target_h: 12,
        };
        let dst = render_nine_slice_preview(&src, &cfg);
        assert_eq!((dst.width(), dst.height()), (20, 12));
        assert_eq!(*dst.get_pixel(0, 0), Rgba([255, 0, 0, 255]));
        assert_eq!(*dst.get_pixel(19, 11), Rgba([0, 255, 0, 255]));
    }

    #[test]
    fn test_quantize_frames_to_palette() {
        let palette = [[255, 0, 0, 255], [0, 0, 255, 255]];
        let mut img = RgbaImage::from_pixel(3, 1, Rgba([0, 0, 0, 0]));
        img.put_pixel(0, 0, Rgba([210, 20, 15, 180]));
        img.put_pixel(1, 0, Rgba([20, 30, 230, 255]));
        let mut frames = vec![img];
        quantize_frames_to_palette(&mut frames, &palette);
        assert_eq!(*frames[0].get_pixel(0, 0), Rgba([255, 0, 0, 180]));
        assert_eq!(*frames[0].get_pixel(1, 0), Rgba([0, 0, 255, 255]));
        assert_eq!(*frames[0].get_pixel(2, 0), Rgba([0, 0, 0, 0]));
    }

    #[test]
    fn test_slash_arc_and_nine_slice_handle_zero_dims_without_panic() {
        let empty = RgbaImage::new(0, 0);
        let slash = generate_slash_arc_frames(&empty, &SlashArcConfig::default());
        assert!(!slash.is_empty());
        assert_eq!(slash[0].dimensions(), (0, 0));

        let nine = render_nine_slice_preview(&empty, &NineSliceConfig::default());
        assert_eq!(nine.dimensions(), (64, 40));
    }
}
