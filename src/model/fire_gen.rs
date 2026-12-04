use crate::tools::fill::BAYER_4X4;
use image::{Rgba, RgbaImage};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FireEmitterShape {
    #[default]
    Point,
    Line,
    Circle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FireDitherMode {
    None,
    #[default]
    Bayer4x4,
    Checker,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FirePreset {
    Campfire,
    Torch,
    Candle,
    JetThruster,
    ArcaneBlue,
    PoisonGreen,
    PlasmaNeon,
    SmokePlume,
}

impl FirePreset {
    pub const ALL: &'static [FirePreset] = &[
        FirePreset::Campfire,
        FirePreset::Torch,
        FirePreset::Candle,
        FirePreset::JetThruster,
        FirePreset::ArcaneBlue,
        FirePreset::PoisonGreen,
        FirePreset::PlasmaNeon,
        FirePreset::SmokePlume,
    ];

    pub fn label_key(self) -> &'static str {
        match self {
            FirePreset::Campfire => "modal.fire_gen.preset_campfire",
            FirePreset::Torch => "modal.fire_gen.preset_torch",
            FirePreset::Candle => "modal.fire_gen.preset_candle",
            FirePreset::JetThruster => "modal.fire_gen.preset_jet",
            FirePreset::ArcaneBlue => "modal.fire_gen.preset_arcane",
            FirePreset::PoisonGreen => "modal.fire_gen.preset_poison",
            FirePreset::PlasmaNeon => "modal.fire_gen.preset_plasma",
            FirePreset::SmokePlume => "modal.fire_gen.preset_smoke",
        }
    }

    pub fn preview_colors(self) -> ([u8; 4], [u8; 4]) {
        match self {
            FirePreset::Campfire => ([255, 250, 200, 255], [205, 42, 24, 255]),
            FirePreset::Torch => ([255, 245, 175, 255], [220, 65, 20, 255]),
            FirePreset::Candle => ([255, 255, 230, 255], [245, 130, 35, 255]),
            FirePreset::JetThruster => ([240, 255, 255, 255], [40, 135, 255, 255]),
            FirePreset::ArcaneBlue => ([230, 250, 255, 255], [80, 70, 235, 255]),
            FirePreset::PoisonGreen => ([235, 255, 180, 255], [35, 155, 65, 255]),
            FirePreset::PlasmaNeon => ([255, 225, 255, 255], [165, 35, 220, 255]),
            FirePreset::SmokePlume => ([165, 168, 178, 220], [52, 54, 62, 180]),
        }
    }

    pub fn apply_to(self, cfg: &mut FireGenConfig) {
        match self {
            FirePreset::Campfire => {
                cfg.direction_deg = 0.0;
                cfg.emitter = FireEmitterShape::Line;
                cfg.base_width = 12.0;
                cfg.flame_length = 16.0;
                cfg.taper = 0.85;
                cfg.turbulence = 0.6;
                cfg.flicker = 0.35;
                cfg.ember_density = 0.55;
                cfg.speed_cycles = 1;
                cfg.smoke_enabled = true;
                cfg.smoke_color = [68, 66, 78, 165];
                cfg.core_color = [255, 250, 200, 255];
                cfg.mid_color = [255, 145, 35, 255];
                cfg.outer_color = [205, 42, 24, 255];
                cfg.dither = FireDitherMode::Bayer4x4;
            }
            FirePreset::Torch => {
                cfg.direction_deg = 0.0;
                cfg.emitter = FireEmitterShape::Point;
                cfg.base_width = 7.0;
                cfg.flame_length = 15.0;
                cfg.taper = 0.9;
                cfg.turbulence = 0.65;
                cfg.flicker = 0.45;
                cfg.ember_density = 0.45;
                cfg.speed_cycles = 1;
                cfg.smoke_enabled = false;
                cfg.core_color = [255, 245, 175, 255];
                cfg.mid_color = [255, 155, 40, 255];
                cfg.outer_color = [220, 65, 20, 255];
                cfg.dither = FireDitherMode::Bayer4x4;
            }
            FirePreset::Candle => {
                cfg.direction_deg = 0.0;
                cfg.emitter = FireEmitterShape::Point;
                cfg.base_width = 4.0;
                cfg.flame_length = 10.0;
                cfg.taper = 1.05;
                cfg.turbulence = 0.25;
                cfg.flicker = 0.22;
                cfg.ember_density = 0.0;
                cfg.speed_cycles = 1;
                cfg.smoke_enabled = false;
                cfg.core_color = [255, 255, 230, 255];
                cfg.mid_color = [255, 195, 75, 255];
                cfg.outer_color = [245, 130, 35, 255];
                cfg.dither = FireDitherMode::None;
            }
            FirePreset::JetThruster => {
                cfg.direction_deg = 180.0;
                cfg.emitter = FireEmitterShape::Point;
                cfg.base_width = 6.0;
                cfg.flame_length = 16.0;
                cfg.taper = 1.15;
                cfg.turbulence = 0.38;
                cfg.flicker = 0.55;
                cfg.ember_density = 0.35;
                cfg.speed_cycles = 2;
                cfg.smoke_enabled = false;
                cfg.core_color = [240, 255, 255, 255];
                cfg.mid_color = [110, 210, 255, 255];
                cfg.outer_color = [40, 135, 255, 255];
                cfg.dither = FireDitherMode::Checker;
            }
            FirePreset::ArcaneBlue => {
                cfg.direction_deg = 0.0;
                cfg.emitter = FireEmitterShape::Point;
                cfg.base_width = 8.0;
                cfg.flame_length = 17.0;
                cfg.taper = 0.85;
                cfg.turbulence = 0.6;
                cfg.flicker = 0.35;
                cfg.ember_density = 0.6;
                cfg.speed_cycles = 1;
                cfg.smoke_enabled = false;
                cfg.core_color = [230, 250, 255, 255];
                cfg.mid_color = [100, 175, 255, 255];
                cfg.outer_color = [80, 70, 235, 255];
                cfg.dither = FireDitherMode::Bayer4x4;
            }
            FirePreset::PoisonGreen => {
                cfg.direction_deg = 0.0;
                cfg.emitter = FireEmitterShape::Line;
                cfg.base_width = 10.0;
                cfg.flame_length = 14.0;
                cfg.taper = 0.8;
                cfg.turbulence = 0.55;
                cfg.flicker = 0.3;
                cfg.ember_density = 0.4;
                cfg.speed_cycles = 1;
                cfg.smoke_enabled = true;
                cfg.smoke_color = [45, 78, 56, 170];
                cfg.core_color = [235, 255, 180, 255];
                cfg.mid_color = [120, 225, 85, 255];
                cfg.outer_color = [35, 155, 65, 255];
                cfg.dither = FireDitherMode::Bayer4x4;
            }
            FirePreset::PlasmaNeon => {
                cfg.direction_deg = 0.0;
                cfg.emitter = FireEmitterShape::Circle;
                cfg.base_width = 9.0;
                cfg.flame_length = 14.0;
                cfg.taper = 0.75;
                cfg.turbulence = 0.65;
                cfg.flicker = 0.45;
                cfg.ember_density = 0.55;
                cfg.speed_cycles = 2;
                cfg.smoke_enabled = false;
                cfg.core_color = [255, 235, 255, 255];
                cfg.mid_color = [255, 95, 220, 255];
                cfg.outer_color = [165, 35, 220, 255];
                cfg.dither = FireDitherMode::Bayer4x4;
            }
            FirePreset::SmokePlume => {
                cfg.direction_deg = 0.0;
                cfg.emitter = FireEmitterShape::Point;
                cfg.base_width = 8.0;
                cfg.flame_length = 20.0;
                cfg.taper = 0.35;
                cfg.turbulence = 0.7;
                cfg.flicker = 0.2;
                cfg.ember_density = 0.0;
                cfg.speed_cycles = 1;
                cfg.smoke_enabled = true;
                cfg.smoke_color = [52, 54, 62, 165];
                cfg.core_color = [165, 168, 178, 220];
                cfg.mid_color = [115, 118, 128, 210];
                cfg.outer_color = [74, 76, 86, 195];
                cfg.dither = FireDitherMode::Bayer4x4;
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct FireGenConfig {
    pub origin: [f32; 2],
    pub direction_deg: f32,
    pub emitter: FireEmitterShape,
    pub base_width: f32,
    pub flame_length: f32,
    pub taper: f32,
    pub turbulence: f32,
    pub wind: f32,
    pub speed_cycles: u32,
    pub flicker: f32,
    pub ember_density: f32,
    pub smoke_enabled: bool,
    pub smoke_color: [u8; 4],
    pub core_color: [u8; 4],
    pub mid_color: [u8; 4],
    pub outer_color: [u8; 4],
    pub dither: FireDitherMode,
    pub outline_color: Option<[u8; 4]>,
    pub frame_count: usize,
    pub seed: u32,
    pub composite_over_sprite: bool,
    pub allow_transparency: bool,
}

impl Default for FireGenConfig {
    fn default() -> Self {
        Self {
            origin: [0.5, 0.82],
            direction_deg: 0.0,
            emitter: FireEmitterShape::Point,
            base_width: 8.0,
            flame_length: 16.0,
            taper: 0.85,
            turbulence: 0.55,
            wind: 0.0,
            speed_cycles: 1,
            flicker: 0.35,
            ember_density: 0.45,
            smoke_enabled: false,
            smoke_color: [72, 70, 82, 175],
            core_color: [255, 250, 200, 255],
            mid_color: [255, 145, 35, 255],
            outer_color: [205, 42, 24, 255],
            dither: FireDitherMode::Bayer4x4,
            outline_color: None,
            frame_count: 8,
            seed: 42,
            composite_over_sprite: true,
            allow_transparency: true,
        }
    }
}

fn hash_u32(x: i32, y: i32, seed: u32) -> f32 {
    let mut h = seed
        ^ (x as u32).wrapping_mul(374_761_393)
        ^ (y as u32).wrapping_mul(668_265_263);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^= h >> 16;
    (h & 0x00FF_FFFF) as f32 / 16_777_215.0
}

fn tileable_noise_2d(u: f32, v: f32, period_u: i32, period_v: i32, seed: u32) -> f32 {
    let pu = period_u.max(1);
    let pv = period_v.max(1);
    let fu = u.floor();
    let fv = v.floor();
    let tx = u - fu;
    let ty = v - fv;
    let sx = tx * tx * (3.0 - 2.0 * tx);
    let sy = ty * ty * (3.0 - 2.0 * ty);

    let x0 = (fu as i32).rem_euclid(pu);
    let y0 = (fv as i32).rem_euclid(pv);
    let x1 = (x0 + 1).rem_euclid(pu);
    let y1 = (y0 + 1).rem_euclid(pv);

    let v00 = hash_u32(x0, y0, seed);
    let v10 = hash_u32(x1, y0, seed);
    let v01 = hash_u32(x0, y1, seed);
    let v11 = hash_u32(x1, y1, seed);

    let ix0 = v00 + (v10 - v00) * sx;
    let ix1 = v01 + (v11 - v01) * sx;
    ix0 + (ix1 - ix0) * sy
}

fn dither_threshold(x: u32, y: u32, mode: FireDitherMode) -> f32 {
    match mode {
        FireDitherMode::None => 0.5,
        FireDitherMode::Bayer4x4 => BAYER_4X4[(y as usize) & 3][(x as usize) & 3],
        FireDitherMode::Checker => {
            if ((x + y) & 1) == 0 {
                0.28
            } else {
                0.72
            }
        }
    }
}

/// Renders one seamless-loop step `k` (out of `count` total steps) of a pixel-art fire/VFX plume.
pub fn render_fire_step(
    base: &RgbaImage,
    k: usize,
    count: usize,
    origin_override: Option<[f32; 2]>,
    cfg: &FireGenConfig,
) -> RgbaImage {
    if base.width() == 0 || base.height() == 0 {
        return RgbaImage::new(0, 0);
    }
    let w = base.width();
    let h = base.height();
    let count = count.max(1);
    let t_loop = (k % count) as f32 / count as f32;

    let orig = origin_override.unwrap_or(cfg.origin);
    let ox = orig[0].clamp(0.0, 1.0) * (w as f32 - 1.0);
    let oy = orig[1].clamp(0.0, 1.0) * (h as f32 - 1.0);

    let rad = (cfg.direction_deg - 90.0).to_radians();
    let dir = [rad.cos(), rad.sin()];
    let perp = [-dir[1], dir[0]];

    let half_w = (cfg.base_width * 0.5).clamp(0.5, 64.0);
    let len = cfg.flame_length.clamp(2.0, 128.0);
    let cycles = cfg.speed_cycles.clamp(1, 4) as f32;
    let smoke_extra = if cfg.smoke_enabled { 1.45 } else { 1.08 };

    let mut fx_buf = RgbaImage::from_pixel(w, h, Rgba([0, 0, 0, 0]));
    let mut fx_mask = HashSet::new();

    for py in 0..h {
        for px in 0..w {
            let rx = px as f32 - ox;
            let ry = py as f32 - oy;
            let along = rx * dir[0] + ry * dir[1];
            let across = rx * perp[0] + ry * perp[1];

            let u = along / len;
            if u < -0.65 || u > smoke_extra {
                continue;
            }

            let u_clamped = u.max(0.0);
            let effective_across = across - cfg.wind * len * 0.45 * u_clamped * u_clamped;

            let shape_heat = match cfg.emitter {
                FireEmitterShape::Point => {
                    if along < 0.0 {
                        let d = (across * across + along * along).sqrt() / half_w;
                        (1.0 - d).max(0.0) * 1.05
                    } else {
                        let w_u = (half_w * (1.0 - u_clamped * cfg.taper * 0.68)).max(0.55);
                        let lat = (effective_across.abs() / w_u).powf(1.55);
                        let cap = (u_clamped * 0.92).min(1.0);
                        ((1.0 - lat * 0.85).max(0.0) * (1.0 - cap).max(0.0)) * 1.15
                    }
                }
                FireEmitterShape::Line => {
                    if along < -1.5 {
                        0.0
                    } else {
                        let w_u = (half_w * (1.0 - u_clamped * cfg.taper * 0.52)).max(0.75);
                        let lat = (effective_across.abs() / w_u).powf(2.0);
                        let base_fade = if along < 0.0 {
                            (1.0 + along / 2.0).max(0.0)
                        } else {
                            1.0
                        };
                        ((1.0 - lat * 0.85).max(0.0)
                            * (1.0 - (u_clamped * 0.88).min(1.0)).max(0.0)
                            * base_fade)
                            * 1.15
                    }
                }
                FireEmitterShape::Circle => {
                    let r_base = half_w;
                    if along < 0.0 {
                        let d = (across * across + along * along).sqrt() / r_base;
                        (1.0 - d).max(0.0) * 1.12
                    } else {
                        let w_u = (r_base * (1.0 - u_clamped * cfg.taper * 0.6)).max(0.7);
                        let dx = effective_across / w_u;
                        let dy = along / len;
                        let d = (dx * dx + dy * dy).sqrt();
                        (1.0 - d).max(0.0) * 1.2
                    }
                }
            };

            let smoke_shape = if cfg.smoke_enabled && u > 0.45 && u <= 1.42 {
                let lat = effective_across.abs() / (half_w * 1.15);
                if lat < 1.0 {
                    (1.0 - lat) * (1.0 - ((u - 0.45) / 0.98).clamp(0.0, 1.0))
                } else {
                    0.0
                }
            } else {
                0.0
            };

            if shape_heat <= 0.01 && smoke_shape <= 0.01 {
                continue;
            }

            let pu = 8;
            let pv = 8;
            let nu = (along / (len * 0.22)) - (t_loop * cycles * pu as f32);
            let nv = effective_across / (half_w * 0.55).max(1.5);
            let n1 = tileable_noise_2d(nu, nv, pu, pv, cfg.seed);
            let n2 = tileable_noise_2d(
                nu * 2.0 - t_loop * cycles * pu as f32,
                nv * 2.0,
                pu * 2,
                pv * 2,
                cfg.seed.wrapping_add(1337),
            );
            let noise = n1 * 0.68 + n2 * 0.32;

            let flicker_wave = 1.0
                + cfg.flicker * 0.22 * (t_loop * std::f32::consts::TAU).sin()
                + cfg.flicker * 0.12 * (t_loop * 2.0 * std::f32::consts::TAU + across * 0.35).cos();

            let edge_erosion = (noise - 0.48) * cfg.turbulence * (0.42 + 0.78 * u_clamped.min(1.0));
            let heat = if shape_heat > 0.01 {
                shape_heat * flicker_wave + edge_erosion
            } else {
                0.0
            };

            let thresh = dither_threshold(px, py, cfg.dither);
            let dither_amp = match cfg.dither {
                FireDitherMode::None => 0.0,
                FireDitherMode::Bayer4x4 => 0.26,
                FireDitherMode::Checker => 0.22,
            };
            let bias = (thresh - 0.5) * dither_amp;

            let pixel_col = if heat >= 0.72 + bias {
                Some(cfg.core_color)
            } else if heat >= 0.44 + bias {
                Some(cfg.mid_color)
            } else if heat >= 0.20 + bias && u <= 1.08 {
                Some(cfg.outer_color)
            } else if smoke_shape > 0.01 && smoke_shape + (noise - 0.5) * 0.45 >= 0.28 + bias {
                Some(cfg.smoke_color)
            } else {
                None
            };

            if let Some(mut col) = pixel_col {
                if col[3] > 0 {
                    if !cfg.allow_transparency {
                        col[3] = 255;
                    }
                    fx_buf.put_pixel(px, py, Rgba(col));
                    fx_mask.insert((px as i32, py as i32));
                }
            }
        }
    }

    // Deterministic seamless-looping embers
    let ember_count = (cfg.ember_density.clamp(0.0, 1.0) * 10.0).round() as i32;
    for idx in 0..ember_count {
        let phase = hash_u32(idx, 11, cfg.seed);
        let lat_seed = hash_u32(idx, 29, cfg.seed.wrapping_add(99));
        let cycle_mult = if hash_u32(idx, 47, cfg.seed) > 0.65 { 2.0 } else { 1.0 };
        let prog = (phase + t_loop * cycle_mult * cycles).fract();
        if prog > 0.88 {
            continue;
        }
        let e_along = len * (0.15 + prog * 1.15);
        let u_e = e_along / len;
        let wobble = (prog * std::f32::consts::TAU + idx as f32).sin() * (0.8 + half_w * 0.2);
        let e_across = (lat_seed - 0.5) * half_w * 1.5
            + wobble
            + cfg.wind * len * 0.45 * u_e * u_e;
        let ex = (ox + dir[0] * e_along + perp[0] * e_across).round() as i32;
        let ey = (oy + dir[1] * e_along + perp[1] * e_across).round() as i32;
        if ex >= 0 && ey >= 0 && ex < w as i32 && ey < h as i32 && !fx_mask.contains(&(ex, ey)) {
            let mut col = if prog < 0.42 {
                cfg.core_color
            } else if prog < 0.72 {
                cfg.mid_color
            } else {
                cfg.outer_color
            };
            if col[3] > 0 {
                if !cfg.allow_transparency {
                    col[3] = 255;
                }
                fx_buf.put_pixel(ex as u32, ey as u32, Rgba(col));
                fx_mask.insert((ex, ey));
            }
        }
    }

    // Optional 1px crisp pixel outline
    if let Some(mut ol_col) = cfg.outline_color {
        if ol_col[3] > 0 {
            if !cfg.allow_transparency {
                ol_col[3] = 255;
            }
            let ol_rgba = Rgba(ol_col);
            for &(px, py) in &fx_mask {
                for (ox_i, oy_i) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                    let nx = px + ox_i;
                    let ny = py + oy_i;
                    if nx >= 0
                        && ny >= 0
                        && nx < w as i32
                        && ny < h as i32
                        && !fx_mask.contains(&(nx, ny))
                    {
                        fx_buf.put_pixel(nx as u32, ny as u32, ol_rgba);
                    }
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
            let fp = *fx_buf.get_pixel(x, y);
            if fp[3] > 0 {
                if fp[3] == 255 || !cfg.composite_over_sprite {
                    frame.put_pixel(x, y, fp);
                } else {
                    let bp = *frame.get_pixel(x, y);
                    if bp[3] == 0 {
                        frame.put_pixel(x, y, fp);
                    } else {
                        let sa = fp[3] as f32 / 255.0;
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
                                ((fp[0] as f32 * sa + bp[0] as f32 * da * inv) / out_a)
                                    .round()
                                    .clamp(0.0, 255.0) as u8,
                                ((fp[1] as f32 * sa + bp[1] as f32 * da * inv) / out_a)
                                    .round()
                                    .clamp(0.0, 255.0) as u8,
                                ((fp[2] as f32 * sa + bp[2] as f32 * da * inv) / out_a)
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

/// Generates a seamless-loop animated fire/VFX sequence from a single base frame.
pub fn generate_fire_frames(src: &RgbaImage, cfg: &FireGenConfig) -> Vec<RgbaImage> {
    let count = cfg.frame_count.clamp(2, 24);
    (0..count)
        .map(|k| render_fire_step(src, k, count, None, cfg))
        .collect()
}

/// Synchronizes animated fire/VFX across an existing frame sequence, optionally following per-frame emitter origins.
pub fn generate_fire_on_frames(
    base_frames: &[RgbaImage],
    per_frame_origins: Option<&[[f32; 2]]>,
    cfg: &FireGenConfig,
) -> Vec<RgbaImage> {
    if base_frames.is_empty() {
        return Vec::new();
    }
    let count = base_frames.len().max(1);
    base_frames
        .iter()
        .enumerate()
        .map(|(k, base)| {
            let orig = per_frame_origins.and_then(|list| list.get(k).copied());
            render_fire_step(base, k, count, orig, cfg)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fire_gen_seamless_loop_and_non_empty() {
        let src = RgbaImage::from_pixel(32, 32, Rgba([0, 0, 0, 0]));
        let cfg = FireGenConfig {
            frame_count: 8,
            ..Default::default()
        };
        let frames = generate_fire_frames(&src, &cfg);
        assert_eq!(frames.len(), 8);
        assert!(frames.iter().all(|f| f.pixels().any(|p| p[3] > 0)));
        let wrap = render_fire_step(&src, 8, 8, None, &cfg);
        assert_eq!(frames[0], wrap);
    }

    #[test]
    fn test_fire_gen_direction_down_burns_downward() {
        let src = RgbaImage::from_pixel(32, 32, Rgba([0, 0, 0, 0]));
        let cfg = FireGenConfig {
            origin: [0.5, 0.2],
            direction_deg: 180.0,
            flame_length: 18.0,
            ember_density: 0.0,
            composite_over_sprite: false,
            ..Default::default()
        };
        let frame = render_fire_step(&src, 0, 6, None, &cfg);
        let below_mid = (16..32)
            .flat_map(|y| (0..32).map(move |x| (x, y)))
            .filter(|&(x, y)| frame.get_pixel(x, y)[3] > 0)
            .count();
        let top_edge = (0..32).filter(|&x| frame.get_pixel(x, 0)[3] > 0).count();
        assert!(below_mid > 0);
        assert_eq!(top_edge, 0);
    }

    #[test]
    fn test_fire_gen_sync_and_action_point_tracking() {
        let base_frames: Vec<RgbaImage> = (0..4u8)
            .map(|k| {
                let mut img = RgbaImage::from_pixel(32, 32, Rgba([0, 0, 0, 0]));
                img.put_pixel(0, 31, Rgba([10 + k * 30, 80, 120, 255]));
                img
            })
            .collect();
        let origins = [[0.2, 0.7], [0.4, 0.7], [0.6, 0.7], [0.8, 0.7]];
        let cfg = FireGenConfig {
            base_width: 6.0,
            flame_length: 10.0,
            ember_density: 0.0,
            composite_over_sprite: true,
            ..Default::default()
        };
        let out = generate_fire_on_frames(&base_frames, Some(&origins), &cfg);
        assert_eq!(out.len(), 4);
        for (k, frame) in out.iter().enumerate() {
            assert_eq!(
                *frame.get_pixel(0, 31),
                Rgba([10 + (k as u8) * 30, 80, 120, 255])
            );
        }
        let centroid_x = |img: &RgbaImage| -> f32 {
            let mut sum_x = 0.0f32;
            let mut cnt = 0.0f32;
            for y in 0..30 {
                for x in 1..32 {
                    if img.get_pixel(x, y)[3] > 0 {
                        sum_x += x as f32;
                        cnt += 1.0;
                    }
                }
            }
            sum_x / cnt.max(1.0)
        };
        assert!(centroid_x(&out[3]) > centroid_x(&out[0]) + 10.0);
    }

    #[test]
    fn test_fire_gen_dither_outline_and_smoke() {
        let tiny = RgbaImage::from_pixel(8, 8, Rgba([0, 0, 0, 0]));
        let src = RgbaImage::from_pixel(24, 24, Rgba([0, 0, 0, 0]));
        let mut cfg = FireGenConfig {
            frame_count: 4,
            ..Default::default()
        };
        FirePreset::Campfire.apply_to(&mut cfg);
        cfg.base_width = 6.0;
        cfg.flame_length = 10.0;
        cfg.outline_color = Some([12, 10, 16, 255]);
        cfg.dither = FireDitherMode::Checker;
        assert_eq!(generate_fire_frames(&tiny, &cfg).len(), 4);
        let frames = generate_fire_frames(&src, &cfg);
        assert_eq!(frames.len(), 4);
        assert!(frames[0]
            .pixels()
            .any(|p| p.0 == [12, 10, 16, 255]));
    }

    #[test]
    fn test_fire_gen_smoke_no_stray_pixels_outside_plume() {
        let src = RgbaImage::from_pixel(64, 64, Rgba([0, 0, 0, 0]));
        let cfg = FireGenConfig {
            origin: [0.5, 0.7],
            base_width: 8.0,
            flame_length: 14.0,
            turbulence: 1.0,
            ember_density: 0.0,
            smoke_enabled: true,
            composite_over_sprite: false,
            frame_count: 6,
            ..Default::default()
        };
        let frames = generate_fire_frames(&src, &cfg);
        assert_eq!(frames.len(), 6);
        for frame in &frames {
            for y in 0..64 {
                for x in (0..12).chain(52..64) {
                    assert_eq!(
                        frame.get_pixel(x, y)[3],
                        0,
                        "Stray pixel at ({x}, {y}) when smoke is enabled"
                    );
                }
            }
        }
    }

    #[test]
    fn test_fire_gen_opaque_mode_has_no_semitransparent_pixels() {
        let src = RgbaImage::from_pixel(32, 32, Rgba([0, 0, 0, 0]));
        let mut cfg = FireGenConfig::default();
        FirePreset::SmokePlume.apply_to(&mut cfg);
        cfg.composite_over_sprite = false;
        cfg.allow_transparency = false;
        let frames = generate_fire_frames(&src, &cfg);
        assert!(!frames.is_empty());
        let mut opaque_count = 0usize;
        for frame in &frames {
            for px in frame.pixels() {
                if px[3] > 0 {
                    assert_eq!(px[3], 255);
                    opaque_count += 1;
                }
            }
        }
        assert!(opaque_count > 0);
    }

    #[test]
    fn test_fire_gen_zero_dims_does_not_panic() {
        let empty = RgbaImage::new(0, 0);
        let out = render_fire_step(&empty, 0, 4, None, &FireGenConfig::default());
        assert_eq!(out.dimensions(), (0, 0));
    }
}
