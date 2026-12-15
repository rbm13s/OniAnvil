//! Seamless periodic Cloth Physics FX generator (`Cloth -> Loop Frames`).
//!
//! Deforms a source pixel-art frame (cape, flag, banner, hair, skirt) using
//! pin-anchored traveling wind/gust waves with crisp nearest-neighbor inverse
//! sampling, dynamic fold shading, and optional active-palette quantization.

use crate::model::sketch::nearest_palette_color;
use image::{Rgba, RgbaImage};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClothPreset {
    Cape,
    Flag,
    Banner,
    Hair,
    Skirt,
}

impl ClothPreset {
    pub const ALL: [ClothPreset; 5] = [
        ClothPreset::Cape,
        ClothPreset::Flag,
        ClothPreset::Banner,
        ClothPreset::Hair,
        ClothPreset::Skirt,
    ];

    pub fn i18n_key(self) -> &'static str {
        match self {
            ClothPreset::Cape => "modal.cloth.preset_cape",
            ClothPreset::Flag => "modal.cloth.preset_flag",
            ClothPreset::Banner => "modal.cloth.preset_banner",
            ClothPreset::Hair => "modal.cloth.preset_hair",
            ClothPreset::Skirt => "modal.cloth.preset_skirt",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ClothGenParams {
    pub preset: ClothPreset,
    /// Normalized anchor pin positions `(0.0..=1.0, 0.0..=1.0)` where displacement is zero.
    pub pins: Vec<[f32; 2]>,
    /// Normalized radius around pins that stays rigidly locked (`0.02..=0.35`).
    pub pin_radius: f32,
    /// Number of loop frames (`4`, `6`, `8`, `12`, `16`).
    pub frame_count: usize,
    /// Wind direction angle in degrees (`0°` = right, `90°` = down, `180°` = left, `-90°` = up).
    pub wind_angle_deg: f32,
    /// Constant + surging wind lean strength (`0.0..=1.0`).
    pub wind_strength: f32,
    /// Traveling wave amplitude in pixels (`0.0..=16.0`).
    pub wave_amplitude: f32,
    /// Spatial wave frequency across the sprite (`0.5..=4.0`).
    pub wave_frequency: f32,
    /// Secondary harmonic gust/flutter intensity (`0.0..=1.0`).
    pub gust_intensity: f32,
    /// Dynamic ridge/trough fold shading intensity (`0.0..=1.0`).
    pub fold_shading: f32,
    /// Quantize shaded output pixels to the active project palette.
    pub use_palette: bool,
    /// Bake generated frames onto a dedicated new layer instead of replacing current layer.
    pub bake_to_new_layer: bool,
    /// Append frames after the current frame when baking to current layer.
    pub append_after_current: bool,
}

impl Default for ClothGenParams {
    fn default() -> Self {
        Self::from_preset(ClothPreset::Cape)
    }
}

impl ClothGenParams {
    pub fn from_preset(preset: ClothPreset) -> Self {
        match preset {
            ClothPreset::Cape => Self {
                preset,
                pins: vec![[0.35, 0.16], [0.65, 0.16]],
                pin_radius: 0.10,
                frame_count: 8,
                wind_angle_deg: 20.0,
                wind_strength: 0.45,
                wave_amplitude: 3.0,
                wave_frequency: 1.4,
                gust_intensity: 0.35,
                fold_shading: 0.40,
                use_palette: false,
                bake_to_new_layer: false,
                append_after_current: false,
            },
            ClothPreset::Flag => Self {
                preset,
                pins: vec![[0.12, 0.25], [0.12, 0.75]],
                pin_radius: 0.08,
                frame_count: 8,
                wind_angle_deg: 0.0,
                wind_strength: 0.65,
                wave_amplitude: 3.5,
                wave_frequency: 2.0,
                gust_intensity: 0.50,
                fold_shading: 0.55,
                use_palette: false,
                bake_to_new_layer: false,
                append_after_current: false,
            },
            ClothPreset::Banner => Self {
                preset,
                pins: vec![[0.25, 0.10], [0.75, 0.10]],
                pin_radius: 0.09,
                frame_count: 8,
                wind_angle_deg: 90.0,
                wind_strength: 0.25,
                wave_amplitude: 2.5,
                wave_frequency: 1.2,
                gust_intensity: 0.25,
                fold_shading: 0.45,
                use_palette: false,
                bake_to_new_layer: false,
                append_after_current: false,
            },
            ClothPreset::Hair => Self {
                preset,
                pins: vec![[0.30, 0.22]],
                pin_radius: 0.12,
                frame_count: 8,
                wind_angle_deg: 12.0,
                wind_strength: 0.40,
                wave_amplitude: 2.5,
                wave_frequency: 1.8,
                gust_intensity: 0.45,
                fold_shading: 0.25,
                use_palette: false,
                bake_to_new_layer: false,
                append_after_current: false,
            },
            ClothPreset::Skirt => Self {
                preset,
                pins: vec![[0.38, 0.28], [0.62, 0.28]],
                pin_radius: 0.11,
                frame_count: 8,
                wind_angle_deg: 75.0,
                wind_strength: 0.30,
                wave_amplitude: 2.2,
                wave_frequency: 1.6,
                gust_intensity: 0.30,
                fold_shading: 0.35,
                use_palette: false,
                bake_to_new_layer: false,
                append_after_current: false,
            },
        }
    }
}

/// Computes normalized cloth mobility `0.0..=1.0` at normalized coordinate `(nx, ny)`.
/// Points within `pin_radius` of any pin stay rigidly anchored (`0.0`).
fn cloth_mobility(nx: f32, ny: f32, pins: &[[f32; 2]], pin_radius: f32) -> (f32, f32) {
    if pins.is_empty() {
        return (1.0, (nx * nx + ny * ny).sqrt());
    }
    let mut min_dist = f32::MAX;
    for &[px, py] in pins {
        let dx = nx - px;
        let dy = ny - py;
        let d = (dx * dx + dy * dy).sqrt();
        if d < min_dist {
            min_dist = d;
        }
    }
    let r = pin_radius.clamp(0.01, 0.5);
    if min_dist <= r {
        return (0.0, min_dist);
    }
    let t = ((min_dist - r) / (0.65 - r).max(0.15)).clamp(0.0, 1.0);
    // Smooth quadratic ramp so cloth bends naturally out from pinned anchors
    let mobility = t * t * (3.0 - 2.0 * t);
    (mobility, min_dist)
}

#[inline]
fn shade_pixel_rgb(rgba: [u8; 4], delta: f32) -> [u8; 4] {
    if delta.abs() < 1e-4 {
        return rgba;
    }
    let factor = (1.0 + delta).clamp(0.45, 1.45);
    [
        (rgba[0] as f32 * factor).round().clamp(0.0, 255.0) as u8,
        (rgba[1] as f32 * factor).round().clamp(0.0, 255.0) as u8,
        (rgba[2] as f32 * factor).round().clamp(0.0, 255.0) as u8,
        rgba[3],
    ]
}

/// Generates a single frame at periodic loop phase `t_norm` in `[0.0, 1.0)`.
pub fn generate_cloth_frame(
    source: &RgbaImage,
    params: &ClothGenParams,
    t_norm: f32,
    palette: &[[u8; 4]],
) -> RgbaImage {
    let w = source.width();
    let h = source.height();
    let mut out = RgbaImage::new(w, h);
    if w == 0 || h == 0 {
        return out;
    }

    let fw = w as f32;
    let fh = h as f32;
    let phase = t_norm.rem_euclid(1.0) * TAU;
    let angle = params.wind_angle_deg.to_radians();
    let (sin_a, cos_a) = angle.sin_cos();
    let (wind_x, wind_y) = (cos_a, sin_a);
    let (perp_x, perp_y) = (-sin_a, cos_a);

    let max_dim = fw.max(fh);
    let wind_lean_px = params.wind_strength.clamp(0.0, 1.0) * max_dim * 0.14;
    let gust_surge = params.gust_intensity.clamp(0.0, 1.0)
        * (0.35 * (phase).sin() + 0.25 * (2.0 * phase + 0.9).sin());
    let amp = params.wave_amplitude.clamp(0.0, 16.0);
    let freq = params.wave_frequency.clamp(0.2, 5.0);
    let fold = params.fold_shading.clamp(0.0, 1.0);
    let use_pal = params.use_palette && !palette.is_empty();

    for y in 0..h {
        let ny = (y as f32 + 0.5) / fh;
        for x in 0..w {
            let nx = (x as f32 + 0.5) / fw;
            let (mobility, dist_pin) = cloth_mobility(nx, ny, &params.pins, params.pin_radius);

            if mobility <= 1e-5 {
                out.put_pixel(x, y, *source.get_pixel(x, y));
                continue;
            }

            let along = nx * wind_x + ny * wind_y;
            let across = nx * perp_x + ny * perp_y;
            let wave_arg = (dist_pin * 0.7 + along * 0.3) * freq * TAU - phase + across * 0.85;
            let w1 = wave_arg.sin();
            let w2 = params.gust_intensity.clamp(0.0, 1.0)
                * 0.45
                * (2.0 * wave_arg + 1.1).sin();
            let wave_val = w1 + w2;

            // Periodic derivative of wave for crisp fold highlight/shadow shading
            let slope = wave_arg.cos()
                + params.gust_intensity.clamp(0.0, 1.0) * 0.45 * (2.0 * wave_arg + 1.1).cos();

            let lean = wind_lean_px * (0.55 + gust_surge) * mobility;
            let lateral = amp * wave_val * mobility;

            let dx = wind_x * lean + perp_x * lateral;
            let dy = wind_y * lean + perp_y * lateral;

            // Inverse nearest-neighbor sampling preserves razor-sharp pixel art without holes
            let sx = (x as f32 - dx).round() as i32;
            let sy = (y as f32 - dy).round() as i32;
            if sx < 0 || sy < 0 || sx >= w as i32 || sy >= h as i32 {
                continue;
            }
            let src_px = source.get_pixel(sx as u32, sy as u32).0;
            if src_px[3] == 0 {
                continue;
            }

            let mut final_px = if fold > 1e-3 {
                let shade_delta = (slope * 0.38 * fold * mobility).clamp(-0.45, 0.45);
                shade_pixel_rgb(src_px, shade_delta)
            } else {
                src_px
            };

            if use_pal {
                let snapped = nearest_palette_color(final_px, palette);
                final_px = [snapped[0], snapped[1], snapped[2], final_px[3]];
            }
            out.put_pixel(x, y, Rgba(final_px));
        }
    }

    out
}

/// Generates `params.frame_count` seamlessly looping cloth animation frames.
pub fn generate_cloth_loop_frames(
    source: &RgbaImage,
    params: &ClothGenParams,
    palette: &[[u8; 4]],
) -> Vec<RgbaImage> {
    let count = params.frame_count.clamp(2, 32);
    (0..count)
        .map(|i| {
            let t_norm = i as f32 / count as f32;
            generate_cloth_frame(source, params, t_norm, palette)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cloth_gen_zero_dims_does_not_panic() {
        let empty = RgbaImage::new(0, 0);
        let params = ClothGenParams::default();
        let frames = generate_cloth_loop_frames(&empty, &params, &[]);
        assert_eq!(frames.len(), params.frame_count);
        assert_eq!(frames[0].width(), 0);
    }

    #[test]
    fn test_cloth_gen_pins_stay_anchored_and_free_end_animates() {
        let mut src = RgbaImage::new(32, 32);
        // Paint a vertical banner from y=4..28, x=10..22
        let base_col = [180, 40, 40, 255];
        for y in 4..28 {
            for x in 10..22 {
                src.put_pixel(x, y, Rgba(base_col));
            }
        }
        let mut params = ClothGenParams::from_preset(ClothPreset::Flag);
        params.pins = vec![[0.34, 0.20], [0.34, 0.80]];
        params.pin_radius = 0.12;
        params.frame_count = 8;
        params.wave_amplitude = 4.0;
        params.fold_shading = 0.0;

        let frames = generate_cloth_loop_frames(&src, &params, &[]);
        assert_eq!(frames.len(), 8);

        // Pinned pixel (11, 6) -> nx=0.359, ny=0.203 (inside pin_radius of [0.34, 0.20])
        // must remain identical across every frame.
        for f in &frames {
            assert_eq!(f.get_pixel(11, 6).0, base_col);
        }

        // Loop periodicity: t=0.0 and t=1.0 produce bit-identical frames
        let f0 = generate_cloth_frame(&src, &params, 0.0, &[]);
        let f1 = generate_cloth_frame(&src, &params, 1.0, &[]);
        assert_eq!(f0.as_raw(), f1.as_raw());

        // Free end should differ between frame 0 and frame 4 (half cycle apart)
        assert_ne!(frames[0].as_raw(), frames[4].as_raw());
    }

    #[test]
    fn test_cloth_gen_fold_shading_and_palette_snap() {
        let mut src = RgbaImage::from_pixel(24, 24, Rgba([120, 120, 120, 255]));
        src.put_pixel(0, 0, Rgba([0, 0, 0, 0]));
        let palette = [
            [60, 60, 60, 255],
            [120, 120, 120, 255],
            [200, 200, 200, 255],
        ];
        let mut params = ClothGenParams::from_preset(ClothPreset::Cape);
        params.fold_shading = 0.85;
        params.use_palette = true;

        let frame = generate_cloth_frame(&src, &params, 0.25, &palette);
        let mut saw_shaded_change = false;
        for px in frame.pixels() {
            if px.0[3] > 0 {
                assert!(
                    palette.contains(&px.0),
                    "Opaque pixel {:?} must snap to active palette",
                    px.0
                );
                if px.0 != [120, 120, 120, 255] {
                    saw_shaded_change = true;
                }
            }
        }
        assert!(saw_shaded_change, "Expected fold shading to produce highlights/shadows");
    }
}
