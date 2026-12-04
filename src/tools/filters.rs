use image::{Rgba, RgbaImage};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConvolutionPreset {
    #[default]
    Blur,
    Sharpen,
    EdgeDetect,
    Emboss,
    Custom,
}

impl ConvolutionPreset {
    pub const ALL: [Self; 5] = [
        Self::Blur,
        Self::Sharpen,
        Self::EdgeDetect,
        Self::Emboss,
        Self::Custom,
    ];

    pub fn kernel(&self) -> ([[f32; 3]; 3], f32, f32) {
        match self {
            Self::Blur => (
                [
                    [1.0, 2.0, 1.0],
                    [2.0, 4.0, 2.0],
                    [1.0, 2.0, 1.0],
                ],
                16.0,
                0.0,
            ),
            Self::Sharpen => (
                [
                    [0.0, -1.0, 0.0],
                    [-1.0, 5.0, -1.0],
                    [0.0, -1.0, 0.0],
                ],
                1.0,
                0.0,
            ),
            Self::EdgeDetect => (
                [
                    [-1.0, -1.0, -1.0],
                    [-1.0, 8.0, -1.0],
                    [-1.0, -1.0, -1.0],
                ],
                1.0,
                0.0,
            ),
            Self::Emboss => (
                [
                    [-2.0, -1.0, 0.0],
                    [-1.0, 1.0, 1.0],
                    [0.0, 1.0, 2.0],
                ],
                1.0,
                128.0,
            ),
            Self::Custom => (
                [
                    [0.0, 0.0, 0.0],
                    [0.0, 1.0, 0.0],
                    [0.0, 0.0, 0.0],
                ],
                1.0,
                0.0,
            ),
        }
    }
}

/// Applies a 3x3 convolution matrix kernel to the frame region, optionally restricted to a selection.
#[allow(clippy::too_many_arguments)]
pub fn apply_convolution_matrix(
    atlas_rgba: &mut RgbaImage,
    origin_x: u32,
    origin_y: u32,
    region_w: u32,
    region_h: u32,
    kernel: &[[f32; 3]; 3],
    divisor: f32,
    bias: f32,
    preserve_alpha: bool,
    selection: Option<&HashSet<(i32, i32)>>,
) -> bool {
    if region_w == 0 || region_h == 0 {
        return false;
    }
    let div = if divisor.abs() < 0.0001 { 1.0 } else { divisor };

    // Read source frame buffer first so convolutions don't mutate input data in-place
    let mut src = vec![[0u8; 4]; (region_w * region_h) as usize];
    for ly in 0..(region_h as i32) {
        for lx in 0..(region_w as i32) {
            let ax = origin_x + lx as u32;
            let ay = origin_y + ly as u32;
            if ax < atlas_rgba.width() && ay < atlas_rgba.height() {
                src[(ly as u32 * region_w + lx as u32) as usize] = atlas_rgba.get_pixel(ax, ay).0;
            }
        }
    }

    let all_non_negative = kernel.iter().flatten().all(|&w| w >= 0.0);
    let mut changed = false;

    for ly in 0..(region_h as i32) {
        for lx in 0..(region_w as i32) {
            if let Some(sel) = selection {
                if !sel.is_empty() && !sel.contains(&(lx, ly)) {
                    continue;
                }
            }

            let idx = (ly as u32 * region_w + lx as u32) as usize;
            let orig = src[idx];
            if preserve_alpha && orig[3] == 0 {
                continue;
            }

            let mut sum_r = 0.0f32;
            let mut sum_g = 0.0f32;
            let mut sum_b = 0.0f32;
            let mut sum_a = 0.0f32;
            let mut sum_wa = 0.0f32;

            for ky in -1..=1 {
                let sy = (ly + ky).clamp(0, region_h as i32 - 1);
                for kx in -1..=1 {
                    let sx = (lx + kx).clamp(0, region_w as i32 - 1);
                    let s_idx = (sy as u32 * region_w + sx as u32) as usize;
                    let p = src[s_idx];
                    let weight = kernel[(ky + 1) as usize][(kx + 1) as usize];

                    sum_a += p[3] as f32 * weight;
                    if all_non_negative && bias.abs() < 0.001 {
                        let wa = weight * (p[3] as f32 / 255.0);
                        sum_r += p[0] as f32 * wa;
                        sum_g += p[1] as f32 * wa;
                        sum_b += p[2] as f32 * wa;
                        sum_wa += wa;
                    } else {
                        let rgb = if p[3] == 0 {
                            if preserve_alpha {
                                [orig[0] as f32, orig[1] as f32, orig[2] as f32]
                            } else {
                                [0.0, 0.0, 0.0]
                            }
                        } else {
                            [p[0] as f32, p[1] as f32, p[2] as f32]
                        };
                        sum_r += rgb[0] * weight;
                        sum_g += rgb[1] * weight;
                        sum_b += rgb[2] * weight;
                    }
                }
            }

            let a = if preserve_alpha {
                orig[3]
            } else {
                (sum_a / div).clamp(0.0, 255.0).round() as u8
            };

            let new_pixel = if a == 0 {
                [0, 0, 0, 0]
            } else if all_non_negative && bias.abs() < 0.001 {
                if sum_wa > 0.0001 {
                    let kernel_sum: f32 = kernel.iter().flatten().sum();
                    let scale = if kernel_sum > 0.0001 {
                        kernel_sum / div
                    } else {
                        1.0
                    };
                    [
                        ((sum_r / sum_wa) * scale).clamp(0.0, 255.0).round() as u8,
                        ((sum_g / sum_wa) * scale).clamp(0.0, 255.0).round() as u8,
                        ((sum_b / sum_wa) * scale).clamp(0.0, 255.0).round() as u8,
                        a,
                    ]
                } else {
                    [orig[0], orig[1], orig[2], a]
                }
            } else {
                [
                    ((sum_r / div) + bias).clamp(0.0, 255.0).round() as u8,
                    ((sum_g / div) + bias).clamp(0.0, 255.0).round() as u8,
                    ((sum_b / div) + bias).clamp(0.0, 255.0).round() as u8,
                    a,
                ]
            };

            if new_pixel != orig {
                let ax = origin_x + lx as u32;
                let ay = origin_y + ly as u32;
                if ax < atlas_rgba.width() && ay < atlas_rgba.height() {
                    atlas_rgba.put_pixel(ax, ay, Rgba(new_pixel));
                    changed = true;
                }
            }
        }
    }

    changed
}

/// Removes isolated 1px non-transparent pixels that have zero 8-connected opaque neighbors.
pub fn cleanup_stray_pixels_in_region(
    atlas_rgba: &mut RgbaImage,
    origin_x: u32,
    origin_y: u32,
    w: u32,
    h: u32,
    selection: Option<&crate::tools::selection::SelectionMask>,
) -> usize {
    if w == 0 || h == 0 {
        return 0;
    }
    let aw = atlas_rgba.width();
    let ah = atlas_rgba.height();
    let iw = w as i32;
    let ih = h as i32;

    let mut opaque = vec![false; (w * h) as usize];
    for y in 0..h {
        let ay = origin_y + y;
        if ay >= ah {
            break;
        }
        for x in 0..w {
            let ax = origin_x + x;
            if ax >= aw {
                break;
            }
            opaque[(y * w + x) as usize] = atlas_rgba.get_pixel(ax, ay)[3] > 0;
        }
    }

    let mut removed = 0usize;
    for y in 0..ih {
        for x in 0..iw {
            if !opaque[(y as u32 * w + x as u32) as usize] {
                continue;
            }
            if !selection.is_none_or(|s| s.contains(x, y)) {
                continue;
            }
            let mut has_neighbor = false;
            'neighbors: for dy in -1..=1 {
                for dx in -1..=1 {
                    if dx == 0 && dy == 0 {
                        continue;
                    }
                    let nx = x + dx;
                    let ny = y + dy;
                    if nx >= 0
                        && nx < iw
                        && ny >= 0
                        && ny < ih
                        && opaque[(ny as u32 * w + nx as u32) as usize]
                    {
                        has_neighbor = true;
                        break 'neighbors;
                    }
                }
            }
            if !has_neighbor {
                let ax = origin_x + x as u32;
                let ay = origin_y + y as u32;
                if ax < aw && ay < ah {
                    atlas_rgba.put_pixel(ax, ay, Rgba([0, 0, 0, 0]));
                    removed += 1;
                }
            }
        }
    }
    removed
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CurvesChannel {
    #[default]
    Master,
    Red,
    Green,
    Blue,
}

impl CurvesChannel {
    pub const ALL: [Self; 4] = [Self::Master, Self::Red, Self::Green, Self::Blue];
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CurvesFilterConfig {
    pub channel: CurvesChannel,
    pub shadow: f32,
    pub midtone: f32,
    pub highlight: f32,
}

pub fn build_curves_lut(cfg: &CurvesFilterConfig) -> [u8; 256] {
    let mut lut = [0u8; 256];
    let shadow = cfg.shadow.clamp(-1.0, 1.0);
    let mid = cfg.midtone.clamp(-1.0, 1.0);
    let high = cfg.highlight.clamp(-1.0, 1.0);
    let gamma = 2.0_f32.powf(-mid);

    let black_crush = (-shadow).max(0.0) * 0.25;
    let white_boost = high.max(0.0) * 0.25;
    let shadow_lift = shadow.max(0.0) * 0.35;
    let high_dim = 1.0 - (-high).max(0.0) * 0.35;

    for (i, slot) in lut.iter_mut().enumerate() {
        let x = i as f32 / 255.0;
        let denom = (1.0 - white_boost - black_crush).max(0.05);
        let mapped_in = ((x - black_crush) / denom).clamp(0.0, 1.0);
        let curved = mapped_in.powf(gamma);
        let y = (shadow_lift + curved * (high_dim - shadow_lift)).clamp(0.0, 1.0);
        *slot = (y * 255.0).round().clamp(0.0, 255.0) as u8;
    }
    lut
}

pub fn apply_curves_in_region(
    atlas_rgba: &mut RgbaImage,
    origin_x: u32,
    origin_y: u32,
    region_w: u32,
    region_h: u32,
    cfg: &CurvesFilterConfig,
    selection: Option<&HashSet<(i32, i32)>>,
) -> bool {
    let lut = build_curves_lut(cfg);
    let aw = atlas_rgba.width();
    let ah = atlas_rgba.height();
    let mut changed = false;
    for ly in 0..region_h as i32 {
        for lx in 0..region_w as i32 {
            if let Some(sel) = selection {
                if !sel.is_empty() && !sel.contains(&(lx, ly)) {
                    continue;
                }
            }
            let ax = origin_x + lx as u32;
            let ay = origin_y + ly as u32;
            if ax >= aw || ay >= ah {
                continue;
            }
            let p = *atlas_rgba.get_pixel(ax, ay);
            if p[3] == 0 {
                continue;
            }
            let next = match cfg.channel {
                CurvesChannel::Master => [lut[p[0] as usize], lut[p[1] as usize], lut[p[2] as usize], p[3]],
                CurvesChannel::Red => [lut[p[0] as usize], p[1], p[2], p[3]],
                CurvesChannel::Green => [p[0], lut[p[1] as usize], p[2], p[3]],
                CurvesChannel::Blue => [p[0], p[1], lut[p[2] as usize], p[3]],
            };
            if next != p.0 {
                atlas_rgba.put_pixel(ax, ay, Rgba(next));
                changed = true;
            }
        }
    }
    changed
}

pub fn apply_posterize_in_region(
    atlas_rgba: &mut RgbaImage,
    origin_x: u32,
    origin_y: u32,
    region_w: u32,
    region_h: u32,
    levels: u8,
    selection: Option<&HashSet<(i32, i32)>>,
) -> bool {
    let lv = levels.clamp(2, 32) as f32;
    let steps = lv - 1.0;
    let aw = atlas_rgba.width();
    let ah = atlas_rgba.height();
    let mut changed = false;
    for ly in 0..region_h as i32 {
        for lx in 0..region_w as i32 {
            if let Some(sel) = selection {
                if !sel.is_empty() && !sel.contains(&(lx, ly)) {
                    continue;
                }
            }
            let ax = origin_x + lx as u32;
            let ay = origin_y + ly as u32;
            if ax >= aw || ay >= ah {
                continue;
            }
            let p = *atlas_rgba.get_pixel(ax, ay);
            if p[3] == 0 {
                continue;
            }
            let q = |c: u8| -> u8 { (((c as f32 / 255.0 * steps).round() / steps) * 255.0).round() as u8 };
            let next = [q(p[0]), q(p[1]), q(p[2]), p[3]];
            if next != p.0 {
                atlas_rgba.put_pixel(ax, ay, Rgba(next));
                changed = true;
            }
        }
    }
    changed
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DesaturateMode {
    #[default]
    Luminance,
    Average,
    Lightness,
}

impl DesaturateMode {
    pub const ALL: [Self; 3] = [Self::Luminance, Self::Average, Self::Lightness];
}

#[allow(clippy::too_many_arguments)]
pub fn apply_desaturate_in_region(
    atlas_rgba: &mut RgbaImage,
    origin_x: u32,
    origin_y: u32,
    region_w: u32,
    region_h: u32,
    mode: DesaturateMode,
    strength: f32,
    selection: Option<&HashSet<(i32, i32)>>,
) -> bool {
    let t = strength.clamp(0.0, 1.0);
    let aw = atlas_rgba.width();
    let ah = atlas_rgba.height();
    let mut changed = false;
    for ly in 0..region_h as i32 {
        for lx in 0..region_w as i32 {
            if let Some(sel) = selection {
                if !sel.is_empty() && !sel.contains(&(lx, ly)) {
                    continue;
                }
            }
            let ax = origin_x + lx as u32;
            let ay = origin_y + ly as u32;
            if ax >= aw || ay >= ah {
                continue;
            }
            let p = *atlas_rgba.get_pixel(ax, ay);
            if p[3] == 0 {
                continue;
            }
            let r = p[0] as f32;
            let g = p[1] as f32;
            let b = p[2] as f32;
            let gray = match mode {
                DesaturateMode::Luminance => 0.2126 * r + 0.7152 * g + 0.0722 * b,
                DesaturateMode::Average => (r + g + b) / 3.0,
                DesaturateMode::Lightness => (r.max(g).max(b) + r.min(g).min(b)) * 0.5,
            };
            let lerp = |c: f32| -> u8 { (c + (gray - c) * t).round().clamp(0.0, 255.0) as u8 };
            let next = [lerp(r), lerp(g), lerp(b), p[3]];
            if next != p.0 {
                atlas_rgba.put_pixel(ax, ay, Rgba(next));
                changed = true;
            }
        }
    }
    changed
}

#[allow(clippy::too_many_arguments)]
pub fn apply_despeckle_in_region(
    atlas_rgba: &mut RgbaImage,
    origin_x: u32,
    origin_y: u32,
    region_w: u32,
    region_h: u32,
    threshold: u8,
    preserve_alpha: bool,
    selection: Option<&HashSet<(i32, i32)>>,
) -> bool {
    if region_w == 0 || region_h == 0 {
        return false;
    }
    let aw = atlas_rgba.width();
    let ah = atlas_rgba.height();
    let mut src = vec![[0u8; 4]; (region_w * region_h) as usize];
    for ly in 0..region_h {
        for lx in 0..region_w {
            let ax = origin_x + lx;
            let ay = origin_y + ly;
            if ax < aw && ay < ah {
                src[(ly * region_w + lx) as usize] = atlas_rgba.get_pixel(ax, ay).0;
            }
        }
    }

    let mut changed = false;
    for ly in 0..region_h as i32 {
        for lx in 0..region_w as i32 {
            if let Some(sel) = selection {
                if !sel.is_empty() && !sel.contains(&(lx, ly)) {
                    continue;
                }
            }
            let cur = src[(ly as u32 * region_w + lx as u32) as usize];
            if preserve_alpha && cur[3] == 0 {
                continue;
            }
            let mut rs = [0u8; 9];
            let mut gs = [0u8; 9];
            let mut bs = [0u8; 9];
            let mut rgb_len = 0usize;
            let mut alphas = [0u8; 9];
            let mut a_len = 0usize;
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let nx = lx + dx;
                    let ny = ly + dy;
                    if nx >= 0 && nx < region_w as i32 && ny >= 0 && ny < region_h as i32 {
                        let np = src[(ny as u32 * region_w + nx as u32) as usize];
                        if np[3] > 0 {
                            rs[rgb_len] = np[0];
                            gs[rgb_len] = np[1];
                            bs[rgb_len] = np[2];
                            rgb_len += 1;
                        }
                        if !preserve_alpha || np[3] > 0 {
                            alphas[a_len] = np[3];
                            a_len += 1;
                        }
                    }
                }
            }
            if a_len == 0 || (preserve_alpha && rgb_len == 0) {
                continue;
            }
            alphas[..a_len].sort_unstable();
            let ma = alphas[a_len / 2];
            let (mr, mg, mb) = if rgb_len > 0 {
                rs[..rgb_len].sort_unstable();
                gs[..rgb_len].sort_unstable();
                bs[..rgb_len].sort_unstable();
                let mid = rgb_len / 2;
                (rs[mid], gs[mid], bs[mid])
            } else {
                (cur[0], cur[1], cur[2])
            };
            let mut diff = if preserve_alpha || ma > 0 {
                cur[0].abs_diff(mr).max(cur[1].abs_diff(mg)).max(cur[2].abs_diff(mb))
            } else {
                0
            };
            if !preserve_alpha {
                diff = diff.max(cur[3].abs_diff(ma));
            }
            if diff >= threshold {
                let next = if preserve_alpha {
                    [mr, mg, mb, cur[3]]
                } else if ma == 0 {
                    [0, 0, 0, 0]
                } else {
                    [mr, mg, mb, ma]
                };
                if next != cur {
                    let ax = origin_x + lx as u32;
                    let ay = origin_y + ly as u32;
                    if ax < aw && ay < ah {
                        atlas_rgba.put_pixel(ax, ay, Rgba(next));
                        changed = true;
                    }
                }
            }
        }
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_convolution_blur_and_edge_detect() {
        let mut img = RgbaImage::from_pixel(4, 4, Rgba([0, 0, 0, 255]));
        // Put white pixel in center at (1, 1)
        img.put_pixel(1, 1, Rgba([255, 255, 255, 255]));

        let (blur_k, blur_div, blur_bias) = ConvolutionPreset::Blur.kernel();
        let mut blurred = img.clone();
        assert!(apply_convolution_matrix(
            &mut blurred,
            0,
            0,
            4,
            4,
            &blur_k,
            blur_div,
            blur_bias,
            true,
            None,
        ));
        // Center pixel diffused from 255 down to ~64 (4/16 * 255)
        let c = blurred.get_pixel(1, 1);
        assert!(c[0] < 200 && c[0] > 40);
        // Orthogonal neighbor received energy
        let neighbor = blurred.get_pixel(1, 0);
        assert!(neighbor[0] > 0);

        // Edge detect on solid image produces 0
        let mut solid = RgbaImage::from_pixel(4, 4, Rgba([128, 128, 128, 255]));
        let (edge_k, edge_div, edge_bias) = ConvolutionPreset::EdgeDetect.kernel();
        let _ = apply_convolution_matrix(
            &mut solid,
            0,
            0,
            4,
            4,
            &edge_k,
            edge_div,
            edge_bias,
            true,
            None,
        );
        assert_eq!(*solid.get_pixel(1, 1), Rgba([0, 0, 0, 255]));
    }

    #[test]
    fn test_convolution_emboss_keeps_transparent_background() {
        let mut img = RgbaImage::from_pixel(5, 5, Rgba([0, 0, 0, 0]));
        img.put_pixel(2, 2, Rgba([200, 100, 50, 255]));
        let (k, div, bias) = ConvolutionPreset::Emboss.kernel();
        let _ = apply_convolution_matrix(&mut img, 0, 0, 5, 5, &k, div, bias, false, None);
        assert_eq!(*img.get_pixel(0, 0), Rgba([0, 0, 0, 0]));
    }

    #[test]
    fn test_convolution_blur_no_black_halo_on_transparent_edge() {
        let mut img = RgbaImage::from_pixel(5, 5, Rgba([0, 0, 0, 0]));
        img.put_pixel(2, 2, Rgba([255, 0, 0, 255]));
        let (k, div, bias) = ConvolutionPreset::Blur.kernel();
        assert!(apply_convolution_matrix(&mut img, 0, 0, 5, 5, &k, div, bias, false, None));
        let edge = *img.get_pixel(2, 1);
        assert!(edge[3] > 0);
        assert_eq!(edge[0], 255);
        assert_eq!(edge[1], 0);
        assert_eq!(edge[2], 0);
    }

    #[test]
    fn test_convolution_custom_divisor_scales_non_negative_kernel() {
        let mut img = RgbaImage::from_pixel(3, 3, Rgba([100, 100, 100, 255]));
        let kernel = [[0.0, 0.0, 0.0], [0.0, 2.0, 0.0], [0.0, 0.0, 0.0]];
        assert!(apply_convolution_matrix(&mut img, 0, 0, 3, 3, &kernel, 1.0, 0.0, true, None));
        assert_eq!(img.get_pixel(1, 1).0, [200, 200, 200, 255]);
    }

    #[test]
    fn test_cleanup_stray_pixels_removes_isolated_preserves_clusters() {
        let mut img = RgbaImage::from_pixel(5, 5, Rgba([0, 0, 0, 0]));
        // Isolated stray pixel at (0, 0)
        img.put_pixel(0, 0, Rgba([255, 0, 0, 255]));
        // Diagonally connected pair at (2, 2) and (3, 3) must be preserved
        img.put_pixel(2, 2, Rgba([0, 255, 0, 255]));
        img.put_pixel(3, 3, Rgba([0, 255, 0, 255]));

        let removed = cleanup_stray_pixels_in_region(&mut img, 0, 0, 5, 5, None);
        assert_eq!(removed, 1);
        assert_eq!(img.get_pixel(0, 0)[3], 0);
        assert_eq!(img.get_pixel(2, 2)[3], 255);
        assert_eq!(img.get_pixel(3, 3)[3], 255);
    }

    #[test]
    fn test_curves_posterize_desaturate_despeckle_filters() {
        let lut_id = build_curves_lut(&CurvesFilterConfig::default());
        for i in 0..=255u8 {
            assert_eq!(lut_id[i as usize], i);
        }

        let mut img = RgbaImage::from_pixel(3, 3, Rgba([200, 100, 40, 255]));
        let mut poster = img.clone();
        assert!(apply_posterize_in_region(&mut poster, 0, 0, 3, 3, 2, None));
        assert_eq!(poster.get_pixel(1, 1).0, [255, 0, 0, 255]);

        let mut gray = img.clone();
        assert!(apply_desaturate_in_region(
            &mut gray,
            0,
            0,
            3,
            3,
            DesaturateMode::Average,
            1.0,
            None
        ));
        let gp = gray.get_pixel(1, 1).0;
        assert_eq!(gp[0], gp[1]);
        assert_eq!(gp[1], gp[2]);

        // Salt noise in center removed by Despeckle median
        img.put_pixel(1, 1, Rgba([0, 0, 0, 255]));
        assert!(apply_despeckle_in_region(&mut img, 0, 0, 3, 3, 32, true, None));
        assert_eq!(img.get_pixel(1, 1).0, [200, 100, 40, 255]);

        // Isolated opaque speck removed when preserve_alpha = false
        let mut speck = RgbaImage::from_pixel(3, 3, Rgba([0, 0, 0, 0]));
        speck.put_pixel(1, 1, Rgba([255, 0, 0, 255]));
        assert!(apply_despeckle_in_region(&mut speck, 0, 0, 3, 3, 32, false, None));
        assert_eq!(speck.get_pixel(1, 1).0, [0, 0, 0, 0]);
    }
}
