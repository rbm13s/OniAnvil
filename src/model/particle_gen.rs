use crate::model::palette::nearest_palette_color_rgb;
use image::{Rgba, RgbaImage};
use std::f32::consts::{PI, TAU};

/// Built-in particle presets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ParticlePreset {
    Sparks,
    Rain,
    Snow,
    Dust,
    Slime,
    Embers,
}

impl ParticlePreset {
    pub const ALL: [Self; 6] = [
        Self::Sparks,
        Self::Rain,
        Self::Snow,
        Self::Dust,
        Self::Slime,
        Self::Embers,
    ];

    pub fn i18n_key(self) -> &'static str {
        match self {
            Self::Sparks => "modal.particle.preset.sparks",
            Self::Rain => "modal.particle.preset.rain",
            Self::Snow => "modal.particle.preset.snow",
            Self::Dust => "modal.particle.preset.dust",
            Self::Slime => "modal.particle.preset.slime",
            Self::Embers => "modal.particle.preset.embers",
        }
    }
}

/// Emitter geometry for spawning physics particles.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ParticleEmitter {
    Point,
    Line,
    Circle,
    SpriteEdge,
}

impl ParticleEmitter {
    pub const ALL: [Self; 4] = [Self::Point, Self::Line, Self::Circle, Self::SpriteEdge];

    pub fn i18n_key(self) -> &'static str {
        match self {
            Self::Point => "modal.particle.emitter.point",
            Self::Line => "modal.particle.emitter.line",
            Self::Circle => "modal.particle.emitter.circle",
            Self::SpriteEdge => "modal.particle.emitter.sprite_edge",
        }
    }
}

/// Configuration for the Sprite-Colliding Physics Particle Generator.
#[derive(Clone, Debug, PartialEq)]
pub struct ParticleGenParams {
    pub preset: ParticlePreset,
    pub emitter: ParticleEmitter,
    /// Normalized `[x, y]` emitter position in `0.0..=1.0`.
    pub emitter_pos: [f32; 2],
    /// Normalized emitter width/diameter in `0.05..=1.0`.
    pub emitter_width: f32,
    pub frame_count: usize,
    pub particle_count: usize,
    pub speed: f32,
    pub angle_deg: f32,
    pub spread_deg: f32,
    pub gravity: f32,
    pub wind: f32,
    pub bounce: f32,
    pub friction: f32,
    pub collide_sprite: bool,
    pub collide_floor: bool,
    pub particle_size: u32,
    pub color_start: [u8; 3],
    pub color_mid: [u8; 3],
    pub color_end: [u8; 3],
    pub seamless_loop: bool,
    pub seed: u32,
    pub use_palette: bool,
    pub bake_to_new_layer: bool,
    pub append_frames: bool,
}

impl Default for ParticleGenParams {
    fn default() -> Self {
        Self::from_preset(ParticlePreset::Sparks)
    }
}

impl ParticleGenParams {
    pub fn from_preset(preset: ParticlePreset) -> Self {
        let base = Self {
            preset,
            emitter: ParticleEmitter::Point,
            emitter_pos: [0.5, 0.2],
            emitter_width: 0.7,
            frame_count: 8,
            particle_count: 48,
            speed: 48.0,
            angle_deg: -90.0,
            spread_deg: 110.0,
            gravity: 130.0,
            wind: 0.0,
            bounce: 0.65,
            friction: 0.20,
            collide_sprite: true,
            collide_floor: true,
            particle_size: 1,
            color_start: [255, 250, 200],
            color_mid: [255, 165, 45],
            color_end: [215, 55, 25],
            seamless_loop: true,
            seed: 1337,
            use_palette: false,
            bake_to_new_layer: true,
            append_frames: true,
        };
        match preset {
            ParticlePreset::Sparks => base,
            ParticlePreset::Rain => Self {
                emitter: ParticleEmitter::Line,
                emitter_pos: [0.5, 0.05],
                emitter_width: 0.92,
                particle_count: 56,
                speed: 75.0,
                angle_deg: 95.0,
                spread_deg: 10.0,
                gravity: 110.0,
                wind: -12.0,
                bounce: 0.35,
                friction: 0.30,
                color_start: [195, 235, 255],
                color_mid: [110, 185, 255],
                color_end: [70, 125, 215],
                ..base
            },
            ParticlePreset::Snow => Self {
                emitter: ParticleEmitter::Line,
                emitter_pos: [0.5, 0.05],
                emitter_width: 0.95,
                particle_count: 52,
                speed: 14.0,
                angle_deg: 90.0,
                spread_deg: 35.0,
                gravity: 18.0,
                wind: 14.0,
                bounce: 0.05,
                friction: 0.85,
                color_start: [255, 255, 255],
                color_mid: [220, 238, 255],
                color_end: [175, 205, 235],
                ..base
            },
            ParticlePreset::Dust => Self {
                emitter: ParticleEmitter::SpriteEdge,
                emitter_pos: [0.5, 0.5],
                emitter_width: 0.6,
                particle_count: 40,
                speed: 18.0,
                angle_deg: -90.0,
                spread_deg: 180.0,
                gravity: -16.0,
                wind: 8.0,
                bounce: 0.20,
                friction: 0.40,
                color_start: [245, 230, 185],
                color_mid: [195, 175, 130],
                color_end: [130, 115, 90],
                ..base
            },
            ParticlePreset::Slime => Self {
                emitter: ParticleEmitter::Point,
                emitter_pos: [0.5, 0.18],
                emitter_width: 0.35,
                particle_count: 42,
                speed: 38.0,
                angle_deg: -75.0,
                spread_deg: 95.0,
                gravity: 120.0,
                wind: 0.0,
                bounce: 0.22,
                friction: 0.65,
                particle_size: 2,
                color_start: [185, 255, 105],
                color_mid: [80, 215, 65],
                color_end: [30, 135, 45],
                ..base
            },
            ParticlePreset::Embers => Self {
                emitter: ParticleEmitter::Line,
                emitter_pos: [0.5, 0.90],
                emitter_width: 0.75,
                particle_count: 44,
                speed: 24.0,
                angle_deg: -90.0,
                spread_deg: 50.0,
                gravity: -35.0,
                wind: 12.0,
                bounce: 0.45,
                friction: 0.25,
                color_start: [255, 240, 160],
                color_mid: [255, 115, 30],
                color_end: [155, 35, 20],
                ..base
            },
        }
    }
}

/// Deterministic xorshift32 PRNG for reproducible particle simulations.
struct Rng(u32);

impl Rng {
    fn new(seed: u32) -> Self {
        Self(if seed == 0 { 0x9E37_79B9 } else { seed })
    }

    fn next_u32(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }

    fn next_f32(&mut self) -> f32 {
        (self.next_u32() & 0x00FF_FFFF) as f32 / 16_777_216.0
    }
}

#[inline]
fn is_solid(source: &RgbaImage, ix: i32, iy: i32) -> bool {
    let (w, h) = source.dimensions();
    if ix < 0 || iy < 0 || ix >= w as i32 || iy >= h as i32 {
        return false;
    }
    source.get_pixel(ix as u32, iy as u32).0[3] >= 128
}

/// Computes an outward-pointing 2D surface normal from the sprite's opaque alpha silhouette.
fn sprite_surface_normal(source: &RgbaImage, ix: i32, iy: i32) -> [f32; 2] {
    let mut gx = 0.0f32;
    let mut gy = 0.0f32;
    for dy in -1..=1 {
        for dx in -1..=1 {
            if dx == 0 && dy == 0 {
                continue;
            }
            if is_solid(source, ix + dx, iy + dy) {
                gx -= dx as f32;
                gy -= dy as f32;
            }
        }
    }
    let len = (gx * gx + gy * gy).sqrt();
    if len > 1e-4 {
        [gx / len, gy / len]
    } else {
        [0.0, -1.0]
    }
}

/// Collects border pixels of the sprite's opaque silhouette for `SpriteEdge` emission.
fn collect_sprite_edge_pixels(source: &RgbaImage) -> Vec<[f32; 2]> {
    let (w, h) = source.dimensions();
    let mut edges = Vec::new();
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            if !is_solid(source, x, y) {
                continue;
            }
            if !is_solid(source, x - 1, y)
                || !is_solid(source, x + 1, y)
                || !is_solid(source, x, y - 1)
                || !is_solid(source, x, y + 1)
            {
                edges.push([x as f32 + 0.5, y as f32 + 0.5]);
            }
        }
    }
    edges
}

#[inline]
fn lerp_u8(a: u8, b: u8, t: f32) -> u8 {
    let v = a as f32 + (b as f32 - a as f32) * t;
    v.round().clamp(0.0, 255.0) as u8
}

fn sample_life_color(params: &ParticleGenParams, t: f32) -> [u8; 3] {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 {
        let k = t * 2.0;
        [
            lerp_u8(params.color_start[0], params.color_mid[0], k),
            lerp_u8(params.color_start[1], params.color_mid[1], k),
            lerp_u8(params.color_start[2], params.color_mid[2], k),
        ]
    } else {
        let k = (t - 0.5) * 2.0;
        [
            lerp_u8(params.color_mid[0], params.color_end[0], k),
            lerp_u8(params.color_mid[1], params.color_end[1], k),
            lerp_u8(params.color_mid[2], params.color_end[2], k),
        ]
    }
}

fn stamp_particle(img: &mut RgbaImage, px: f32, py: f32, size: u32, rgba: [u8; 4]) {
    let (w, h) = img.dimensions();
    let cx = px.floor() as i32;
    let cy = py.floor() as i32;
    let half = (size as i32 - 1) / 2;
    for dy in 0..size as i32 {
        for dx in 0..size as i32 {
            let x = cx + dx - half;
            let y = cy + dy - half;
            if x >= 0 && y >= 0 && x < w as i32 && y < h as i32 {
                img.put_pixel(x as u32, y as u32, Rgba(rgba));
            }
        }
    }
}

/// Generates physics particle animation frames colliding with `source`'s opaque pixels.
///
/// When `composite_on_source` is `true`, particles are composited over `source` (used for preview
/// and baking directly onto the active layer). When `false`, frames contain only particles on a
/// transparent background (used when baking to a new layer).
pub fn generate_particle_loop_frames(
    source: &RgbaImage,
    params: &ParticleGenParams,
    palette: &[[u8; 4]],
    fps: f32,
    composite_on_source: bool,
) -> Vec<RgbaImage> {
    let (w, h) = source.dimensions();
    let frame_count = params.frame_count.clamp(1, 32);
    let mut frames: Vec<RgbaImage> = (0..frame_count)
        .map(|_| {
            if composite_on_source {
                source.clone()
            } else {
                RgbaImage::new(w, h)
            }
        })
        .collect();

    if w == 0 || h == 0 || params.particle_count == 0 {
        return frames;
    }

    let wf = w as f32;
    let hf = h as f32;
    let dt_frame = 1.0 / fps.clamp(1.0, 60.0);
    let substeps = 4usize;
    let dt = dt_frame / substeps as f32;

    let edge_pixels = if params.emitter == ParticleEmitter::SpriteEdge {
        collect_sprite_edge_pixels(source)
    } else {
        Vec::new()
    };

    let mut rng = Rng::new(params.seed);
    let base_angle = params.angle_deg * PI / 180.0;
    let spread_rad = params.spread_deg * PI / 180.0;
    let bounce = params.bounce.clamp(0.0, 1.0);
    let friction = params.friction.clamp(0.0, 1.0);
    let size = params.particle_size.clamp(1, 3);
    let count = params.particle_count.clamp(1, 250);

    for p_idx in 0..count {
        // Spawn position
        let (mut x, mut y) = match params.emitter {
            ParticleEmitter::Point => (params.emitter_pos[0] * wf, params.emitter_pos[1] * hf),
            ParticleEmitter::Line => {
                let span = params.emitter_width.clamp(0.05, 1.0) * wf;
                let offset = (rng.next_f32() - 0.5) * span;
                (
                    (params.emitter_pos[0] * wf + offset).clamp(0.5, wf - 0.5),
                    params.emitter_pos[1] * hf,
                )
            }
            ParticleEmitter::Circle => {
                let rad = params.emitter_width.clamp(0.05, 1.0) * 0.5 * wf.min(hf);
                let a = rng.next_f32() * TAU;
                let r = rad * rng.next_f32().sqrt();
                (
                    params.emitter_pos[0] * wf + a.cos() * r,
                    params.emitter_pos[1] * hf + a.sin() * r,
                )
            }
            ParticleEmitter::SpriteEdge => {
                if edge_pixels.is_empty() {
                    (params.emitter_pos[0] * wf, params.emitter_pos[1] * hf)
                } else {
                    let pick = (rng.next_u32() as usize) % edge_pixels.len();
                    let ep = edge_pixels[pick];
                    // Nudge slightly outside the silhouette so it starts in free space.
                    let n = sprite_surface_normal(source, ep[0] as i32, ep[1] as i32);
                    (ep[0] + n[0] * 1.1, ep[1] + n[1] * 1.1)
                }
            }
        };

        let ang = base_angle + (rng.next_f32() - 0.5) * spread_rad;
        let spd = params.speed * (0.65 + 0.70 * rng.next_f32());
        let mut vx = ang.cos() * spd;
        let mut vy = ang.sin() * spd;

        let spawn_frame = if params.seamless_loop {
            (p_idx * frame_count) / count
        } else {
            (rng.next_u32() as usize) % ((frame_count / 2).max(1))
        };

        let min_life = (frame_count / 2).max(2);
        let life_frames = if params.seamless_loop {
            min_life + ((rng.next_u32() as usize) % (frame_count.saturating_sub(min_life) + 1))
        } else {
            frame_count.saturating_sub(spawn_frame).max(1)
        };

        for step in 0..life_frames {
            let target_frame = if params.seamless_loop {
                (spawn_frame + step) % frame_count
            } else {
                let f = spawn_frame + step;
                if f >= frame_count {
                    break;
                }
                f
            };

            let life_t = if life_frames > 1 {
                step as f32 / (life_frames - 1) as f32
            } else {
                0.0
            };
            let rgb = sample_life_color(params, life_t);
            let mut rgba = [rgb[0], rgb[1], rgb[2], 255];
            if params.use_palette && !palette.is_empty() {
                let snapped = nearest_palette_color_rgb(rgba, palette);
                rgba = [snapped[0], snapped[1], snapped[2], 255];
            }
            stamp_particle(&mut frames[target_frame], x, y, size, rgba);

            // Advance physics with substeps to prevent tunneling through thin pixel walls.
            for _ in 0..substeps {
                vx += params.wind * dt;
                vy += params.gravity * dt;

                let nx = x + vx * dt;
                let ny = y + vy * dt;

                // Sprite pixel collision
                if params.collide_sprite
                    && !is_solid(source, x.floor() as i32, y.floor() as i32)
                    && is_solid(source, nx.floor() as i32, ny.floor() as i32)
                {
                    let n = sprite_surface_normal(source, nx.floor() as i32, ny.floor() as i32);
                    let vdotn = vx * n[0] + vy * n[1];
                    if vdotn < 0.0 {
                        let vn_x = vdotn * n[0];
                        let vn_y = vdotn * n[1];
                        let vt_x = vx - vn_x;
                        let vt_y = vy - vn_y;
                        let tang_keep = 1.0 - friction;
                        vx = vt_x * tang_keep - vn_x * bounce;
                        vy = vt_y * tang_keep - vn_y * bounce;
                    }
                    // Keep particle just outside the collided pixel
                    continue;
                }

                x = nx;
                y = ny;

                // Optional floor collision
                if params.collide_floor && y >= hf - 1.0 {
                    y = hf - 1.0;
                    if vy > 0.0 {
                        vy = -vy * bounce;
                        vx *= 1.0 - friction;
                    }
                }
            }
        }
    }

    frames
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_particle_gen_zero_dims_safe() {
        let empty = RgbaImage::new(0, 0);
        let params = ParticleGenParams::default();
        let frames = generate_particle_loop_frames(&empty, &params, &[], 12.0, false);
        assert_eq!(frames.len(), params.frame_count);
        assert_eq!(frames[0].dimensions(), (0, 0));
    }

    #[test]
    fn test_particle_collides_and_bounces_off_sprite() {
        // Horizontal opaque floor bar across the middle of a 32x32 sprite (y = 16..20)
        let mut src = RgbaImage::new(32, 32);
        for y in 16..20 {
            for x in 0..32 {
                src.put_pixel(x, y, Rgba([100, 100, 100, 255]));
            }
        }

        let params = ParticleGenParams {
            emitter: ParticleEmitter::Point,
            emitter_pos: [0.5, 0.2], // y = 6.4 (above the bar)
            frame_count: 10,
            particle_count: 12,
            speed: 55.0,
            angle_deg: 90.0, // straight down
            spread_deg: 0.0,
            gravity: 80.0,
            wind: 0.0,
            bounce: 0.85,
            friction: 0.0,
            collide_sprite: true,
            collide_floor: false,
            seamless_loop: false,
            ..ParticleGenParams::default()
        };

        let frames = generate_particle_loop_frames(&src, &params, &[], 12.0, false);
        // No particle should ever pass below the solid bar (y >= 20)
        for (fi, frame) in frames.iter().enumerate() {
            for y in 20..32 {
                for x in 0..32 {
                    assert_eq!(
                        frame.get_pixel(x, y).0[3],
                        0,
                        "Particle tunneled through sprite bar on frame {fi} at ({x}, {y})"
                    );
                }
            }
        }
    }

    #[test]
    fn test_particle_gen_strict_palette_quantization() {
        let src = RgbaImage::new(24, 24);
        let palette = [
            [20, 20, 40, 255],
            [240, 200, 50, 255],
            [220, 60, 30, 255],
        ];
        let params = ParticleGenParams {
            use_palette: true,
            particle_count: 30,
            ..ParticleGenParams::default()
        };

        let frames = generate_particle_loop_frames(&src, &params, &palette, 12.0, false);
        let mut opaque_count = 0usize;
        for frame in &frames {
            for p in frame.pixels() {
                if p.0[3] > 0 {
                    opaque_count += 1;
                    assert!(
                        palette.contains(&p.0),
                        "Particle pixel {:?} must belong strictly to active palette",
                        p.0
                    );
                }
            }
        }
        assert!(opaque_count > 0, "Expected at least one rendered particle pixel");
    }

    #[test]
    fn test_particle_gen_deterministic_seed_and_randomize_differs() {
        let src = RgbaImage::new(24, 24);
        let p1 = ParticleGenParams {
            seed: 42,
            ..ParticleGenParams::default()
        };
        let p2 = ParticleGenParams {
            seed: 999,
            ..ParticleGenParams::default()
        };

        let f1a = generate_particle_loop_frames(&src, &p1, &[], 12.0, false);
        let f1b = generate_particle_loop_frames(&src, &p1, &[], 12.0, false);
        let f2 = generate_particle_loop_frames(&src, &p2, &[], 12.0, false);

        assert_eq!(f1a[0].as_raw(), f1b[0].as_raw(), "Same seed must be deterministic");
        assert_ne!(f1a[0].as_raw(), f2[0].as_raw(), "Different seeds must produce different particles");
    }
}
