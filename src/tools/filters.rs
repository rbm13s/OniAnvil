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
}
