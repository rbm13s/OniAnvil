use crate::model::palette::nearest_palette_color_rgb;
use image::{Rgba, RgbaImage};
use std::f32::consts::TAU;

/// Paintable brush mode for the 2.5D depth/relief/tilt map.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DepthBrushMode {
    Raised,
    Flat,
    Deep,
    Glow,
    Tilt,
}

impl DepthBrushMode {
    pub const ALL: [Self; 5] = [Self::Raised, Self::Flat, Self::Deep, Self::Glow, Self::Tilt];

    pub fn i18n_key(self) -> &'static str {
        match self {
            Self::Raised => "modal.light25d.brush.raised",
            Self::Flat => "modal.light25d.brush.flat",
            Self::Deep => "modal.light25d.brush.deep",
            Self::Glow => "modal.light25d.brush.glow",
            Self::Tilt => "modal.light25d.brush.tilt",
        }
    }
}

/// Procedural micro-relief texture applied on top of the painted depth map.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ReliefTexture {
    None,
    Stone,
    Metal,
    Wood,
    Brick,
    Scales,
}

impl ReliefTexture {
    pub const ALL: [Self; 6] = [
        Self::None,
        Self::Stone,
        Self::Metal,
        Self::Wood,
        Self::Brick,
        Self::Scales,
    ];

    pub fn i18n_key(self) -> &'static str {
        match self {
            Self::None => "modal.light25d.texture.none",
            Self::Stone => "modal.light25d.texture.stone",
            Self::Metal => "modal.light25d.texture.metal",
            Self::Wood => "modal.light25d.texture.wood",
            Self::Brick => "modal.light25d.texture.brick",
            Self::Scales => "modal.light25d.texture.scales",
        }
    }
}

/// Light animation loop mode for spritesheet baking.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LightAnimMode {
    Static,
    Orbit,
    Sweep,
    Pulse,
}

impl LightAnimMode {
    pub const ALL: [Self; 4] = [Self::Static, Self::Orbit, Self::Sweep, Self::Pulse];

    pub fn i18n_key(self) -> &'static str {
        match self {
            Self::Static => "modal.light25d.anim.static",
            Self::Orbit => "modal.light25d.anim.orbit",
            Self::Sweep => "modal.light25d.anim.sweep",
            Self::Pulse => "modal.light25d.anim.pulse",
        }
    }
}

/// A single 2.5D colored point light in normalized sprite space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightSource {
    pub enabled: bool,
    /// Normalized `[x, y]` in `0.0..=1.0`.
    pub pos: [f32; 2],
    /// Elevation above the sprite plane (`0.1..=2.0`).
    pub height: f32,
    /// Light RGB color.
    pub color: [u8; 3],
    /// Brightness multiplier (`0.0..=2.5`).
    pub intensity: f32,
    /// Falloff radius in normalized canvas units (`0.2..=2.5`).
    pub radius: f32,
}

impl LightSource {
    pub fn default_lights() -> [Self; 4] {
        [
            Self {
                enabled: true,
                pos: [0.22, 0.20],
                height: 0.45,
                color: [255, 232, 184],
                intensity: 1.35,
                radius: 1.35,
            },
            Self {
                enabled: true,
                pos: [0.82, 0.78],
                height: 0.35,
                color: [110, 175, 255],
                intensity: 0.85,
                radius: 1.15,
            },
            Self {
                enabled: false,
                pos: [0.78, 0.22],
                height: 0.40,
                color: [255, 115, 200],
                intensity: 1.0,
                radius: 1.10,
            },
            Self {
                enabled: false,
                pos: [0.22, 0.80],
                height: 0.40,
                color: [115, 255, 165],
                intensity: 1.0,
                radius: 1.10,
            },
        ]
    }
}

/// Configuration for the 2.5D Light & Texture Engine.
#[derive(Clone, Debug, PartialEq)]
pub struct Light25dParams {
    pub lights: [LightSource; 4],
    pub ambient: f32,
    pub bevel_strength: f32,
    pub specular: f32,
    pub relief_texture: ReliefTexture,
    pub relief_strength: f32,
    pub anim_mode: LightAnimMode,
    pub frame_count: usize,
    pub quantize_to_palette: bool,
    pub bake_to_new_layer: bool,
    pub append_frames: bool,
}

impl Default for Light25dParams {
    fn default() -> Self {
        Self {
            lights: LightSource::default_lights(),
            ambient: 0.30,
            bevel_strength: 2.0,
            specular: 0.25,
            relief_texture: ReliefTexture::None,
            relief_strength: 0.45,
            anim_mode: LightAnimMode::Orbit,
            frame_count: 8,
            quantize_to_palette: true,
            bake_to_new_layer: false,
            append_frames: true,
        }
    }
}

/// Per-pixel paintable depth, emissive glow, and directional normal tilt map.
#[derive(Clone, Debug)]
pub struct DepthReliefMap {
    pub width: u32,
    pub height: u32,
    pub height_buf: Vec<f32>,
    pub glow_buf: Vec<f32>,
    pub tilt_x: Vec<f32>,
    pub tilt_y: Vec<f32>,
    pub revision: u64,
}

impl DepthReliefMap {
    pub fn empty(width: u32, height: u32) -> Self {
        let len = (width as usize).saturating_mul(height as usize);
        Self {
            width,
            height,
            height_buf: vec![0.5; len],
            glow_buf: vec![0.0; len],
            tilt_x: vec![0.0; len],
            tilt_y: vec![0.0; len],
            revision: 1,
        }
    }

    /// Creates a depth map automatically beveled from the sprite's opaque silhouette.
    /// Pixels near transparent edges slope down; interior pixels rise into a smooth 2.5D dome.
    pub fn from_source_auto_bevel(source: &RgbaImage) -> Self {
        let (w, h) = source.dimensions();
        let len = (w as usize).saturating_mul(h as usize);
        if w == 0 || h == 0 {
            return Self::empty(w, h);
        }

        let max_dist = (w.max(h) as f32 * 0.25).clamp(2.0, 12.0);
        let mut dist = vec![max_dist; len];
        let wi = w as usize;
        let hi = h as usize;

        for y in 0..hi {
            for x in 0..wi {
                let a = source.get_pixel(x as u32, y as u32).0[3];
                if a == 0 {
                    dist[y * wi + x] = 0.0;
                } else if x == 0 || y == 0 || x + 1 == wi || y + 1 == hi {
                    dist[y * wi + x] = 1.0;
                }
            }
        }

        // Two-pass chamfer distance transform (fast O(W*H) inward distance from silhouette edges).
        for y in 0..hi {
            for x in 0..wi {
                let idx = y * wi + x;
                let mut d = dist[idx];
                if d == 0.0 {
                    continue;
                }
                if x > 0 {
                    d = d.min(dist[idx - 1] + 1.0);
                }
                if y > 0 {
                    d = d.min(dist[idx - wi] + 1.0);
                    if x > 0 {
                        d = d.min(dist[idx - wi - 1] + 1.414);
                    }
                    if x + 1 < wi {
                        d = d.min(dist[idx - wi + 1] + 1.414);
                    }
                }
                dist[idx] = d.min(max_dist);
            }
        }

        for y in (0..hi).rev() {
            for x in (0..wi).rev() {
                let idx = y * wi + x;
                let mut d = dist[idx];
                if d == 0.0 {
                    continue;
                }
                if x + 1 < wi {
                    d = d.min(dist[idx + 1] + 1.0);
                }
                if y + 1 < hi {
                    d = d.min(dist[idx + wi] + 1.0);
                    if x > 0 {
                        d = d.min(dist[idx + wi - 1] + 1.414);
                    }
                    if x + 1 < wi {
                        d = d.min(dist[idx + wi + 1] + 1.414);
                    }
                }
                dist[idx] = d.min(max_dist);
            }
        }

        // Smooth dome curve: sqrt(t) gives crisp rounded pixel-art bevels.
        let mut height_buf = vec![0.0; len];
        for i in 0..len {
            let t = (dist[i] / max_dist).clamp(0.0, 1.0);
            height_buf[i] = t.sqrt() * 0.78;
        }

        Self {
            width: w,
            height: h,
            height_buf,
            glow_buf: vec![0.0; len],
            tilt_x: vec![0.0; len],
            tilt_y: vec![0.0; len],
            revision: 1,
        }
    }

    /// Paints a circular dab onto the depth/glow/tilt buffers.
    pub fn paint_dab(
        &mut self,
        cx: f32,
        cy: f32,
        radius_px: f32,
        mode: DepthBrushMode,
        strength: f32,
        drag_dir: [f32; 2],
    ) {
        if self.width == 0 || self.height == 0 {
            return;
        }
        let r = radius_px.max(0.5);
        let r2 = r * r;
        let strength = strength.clamp(0.05, 1.0);
        let x0 = (cx - r).floor().max(0.0) as u32;
        let y0 = (cy - r).floor().max(0.0) as u32;
        let x1 = (cx + r).ceil().min((self.width - 1) as f32) as u32;
        let y1 = (cy + r).ceil().min((self.height - 1) as f32) as u32;

        let dir_len = (drag_dir[0] * drag_dir[0] + drag_dir[1] * drag_dir[1]).sqrt();
        let (tx, ty) = if dir_len > 0.01 {
            (drag_dir[0] / dir_len, drag_dir[1] / dir_len)
        } else {
            (0.0, -1.0)
        };

        let wi = self.width as usize;
        let mut touched = false;
        for y in y0..=y1 {
            let dy = (y as f32 + 0.5) - cy;
            for x in x0..=x1 {
                let dx = (x as f32 + 0.5) - cx;
                let d2 = dx * dx + dy * dy;
                if d2 > r2 {
                    continue;
                }
                let falloff = (1.0 - (d2 / r2).sqrt()).clamp(0.15, 1.0) * strength;
                let idx = (y as usize) * wi + (x as usize);
                match mode {
                    DepthBrushMode::Raised => {
                        self.height_buf[idx] = lerp(self.height_buf[idx], 1.0, falloff);
                    }
                    DepthBrushMode::Flat => {
                        self.height_buf[idx] = lerp(self.height_buf[idx], 0.5, falloff);
                        self.glow_buf[idx] = lerp(self.glow_buf[idx], 0.0, falloff);
                        self.tilt_x[idx] = lerp(self.tilt_x[idx], 0.0, falloff);
                        self.tilt_y[idx] = lerp(self.tilt_y[idx], 0.0, falloff);
                    }
                    DepthBrushMode::Deep => {
                        self.height_buf[idx] = lerp(self.height_buf[idx], 0.0, falloff);
                    }
                    DepthBrushMode::Glow => {
                        self.glow_buf[idx] = lerp(self.glow_buf[idx], 1.0, falloff);
                    }
                    DepthBrushMode::Tilt => {
                        self.tilt_x[idx] = lerp(self.tilt_x[idx], tx, falloff).clamp(-1.0, 1.0);
                        self.tilt_y[idx] = lerp(self.tilt_y[idx], ty, falloff).clamp(-1.0, 1.0);
                    }
                }
                touched = true;
            }
        }
        if touched {
            self.revision = self.revision.wrapping_add(1);
        }
    }

    /// Interpolates dabs along a stroke segment so fast drags don't leave gaps.
    pub fn paint_stroke(
        &mut self,
        from: [f32; 2],
        to: [f32; 2],
        radius_px: f32,
        mode: DepthBrushMode,
        strength: f32,
    ) {
        let dx = to[0] - from[0];
        let dy = to[1] - from[1];
        let dist = (dx * dx + dy * dy).sqrt();
        let step = (radius_px * 0.4).max(0.75);
        let steps = (dist / step).ceil().max(1.0) as usize;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            self.paint_dab(
                from[0] + dx * t,
                from[1] + dy * t,
                radius_px,
                mode,
                strength,
                [dx, dy],
            );
        }
    }

    /// Renders a visual diagnostic view of the depth, glow, and tilt buffers over the sprite silhouette.
    pub fn render_overlay_preview(&self, source: &RgbaImage) -> RgbaImage {
        let (w, h) = source.dimensions();
        let mut out = RgbaImage::new(w, h);
        if w != self.width || h != self.height {
            return out;
        }
        let wi = w as usize;
        for y in 0..h {
            for x in 0..w {
                let src = source.get_pixel(x, y).0;
                if src[3] == 0 {
                    continue;
                }
                let idx = (y as usize) * wi + (x as usize);
                let hv = (self.height_buf[idx].clamp(0.0, 1.0) * 255.0).round() as u8;
                let glow = self.glow_buf[idx].clamp(0.0, 1.0);
                let tx = self.tilt_x[idx].clamp(-1.0, 1.0);
                let ty = self.tilt_y[idx].clamp(-1.0, 1.0);
                let tilt_mag = (tx * tx + ty * ty).sqrt().min(1.0);

                // Base grayscale height, tinted cyan/magenta for tilt, warm yellow for glow.
                let mut r = hv as f32;
                let mut g = hv as f32;
                let mut b = hv as f32;
                if tilt_mag > 0.05 {
                    let tr = (tx * 0.5 + 0.5) * 255.0;
                    let tg = (ty * 0.5 + 0.5) * 255.0;
                    let tb = 220.0;
                    let m = tilt_mag * 0.65;
                    r = lerp(r, tr, m);
                    g = lerp(g, tg, m);
                    b = lerp(b, tb, m);
                }
                if glow > 0.02 {
                    r = lerp(r, 255.0, glow * 0.85);
                    g = lerp(g, 235.0, glow * 0.85);
                    b = lerp(b, 80.0, glow * 0.85);
                }
                out.put_pixel(
                    x,
                    y,
                    Rgba([
                        r.clamp(0.0, 255.0) as u8,
                        g.clamp(0.0, 255.0) as u8,
                        b.clamp(0.0, 255.0) as u8,
                        src[3],
                    ]),
                );
            }
        }
        out
    }
}

#[inline]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[inline]
fn hash2d(x: i32, y: i32) -> f32 {
    let mut n = (x.wrapping_mul(374_761_393))
        .wrapping_add(y.wrapping_mul(668_265_263)) as u32;
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    n ^= n >> 16;
    (n & 0xFFFF) as f32 / 65535.0
}

/// Deterministic procedural micro-relief height value in `0.0..=1.0`.
pub fn sample_relief_texture(tex: ReliefTexture, x: u32, y: u32) -> f32 {
    let xi = x as i32;
    let yi = y as i32;
    match tex {
        ReliefTexture::None => 0.0,
        ReliefTexture::Stone => {
            let coarse = hash2d(xi / 2, yi / 2);
            let fine = hash2d(xi, yi);
            coarse * 0.65 + fine * 0.35
        }
        ReliefTexture::Metal => {
            // Brushed horizontal grain with subtle sheen variation.
            let streak = hash2d(xi / 6, yi);
            let micro = hash2d(xi, yi) * 0.2;
            (streak * 0.8 + micro).clamp(0.0, 1.0)
        }
        ReliefTexture::Wood => {
            let xf = x as f32 * 0.18;
            let yf = y as f32 * 0.72;
            let wave = (yf + (xf * 0.9).sin() * 1.4).sin() * 0.5 + 0.5;
            let grain = hash2d(xi / 4, yi) * 0.25;
            (wave * 0.75 + grain).clamp(0.0, 1.0)
        }
        ReliefTexture::Brick => {
            let row = y / 4;
            let x_off = if row % 2 == 1 { 4 } else { 0 };
            let bx = (x + x_off) % 8;
            let by = y % 4;
            if bx == 0 || by == 0 {
                0.08
            } else {
                0.78 + hash2d(xi, yi) * 0.18
            }
        }
        ReliefTexture::Scales => {
            let row = y / 4;
            let x_off = if row % 2 == 1 { 3 } else { 0 };
            let sx = ((x + x_off) % 6) as f32 - 2.5;
            let sy = (y % 4) as f32 - 1.5;
            let d = (sx * sx + sy * sy).sqrt() / 3.2;
            (1.0 - d).clamp(0.0, 1.0)
        }
    }
}

/// Evaluates the 4 light sources at normalized animation `phase` in `0.0..1.0`.
pub fn effective_lights_at_phase(params: &Light25dParams, phase: f32) -> [LightSource; 4] {
    let mut out = params.lights;
    let angle = phase * TAU;
    for (idx, light) in out.iter_mut().enumerate() {
        if !light.enabled {
            continue;
        }
        match params.anim_mode {
            LightAnimMode::Static => {}
            LightAnimMode::Orbit => {
                let dx = light.pos[0] - 0.5;
                let dy = light.pos[1] - 0.5;
                let c = angle.cos();
                let s = angle.sin();
                light.pos[0] = (0.5 + dx * c - dy * s).clamp(-0.35, 1.35);
                light.pos[1] = (0.5 + dx * s + dy * c).clamp(-0.35, 1.35);
            }
            LightAnimMode::Sweep => {
                let dir = if idx % 2 == 0 { 1.0 } else { -1.0 };
                light.pos[0] = (light.pos[0] + dir * 0.35 * angle.sin()).clamp(-0.25, 1.25);
            }
            LightAnimMode::Pulse => {
                let offset = idx as f32 * (TAU * 0.25);
                let pulse = 0.55 + 0.45 * (angle + offset).sin();
                light.intensity = (light.intensity * pulse).max(0.0);
            }
        }
    }
    out
}

/// Renders a single 2.5D lit frame at normalized `phase` in `0.0..1.0`.
pub fn render_lit_frame(
    source: &RgbaImage,
    depth_map: &DepthReliefMap,
    params: &Light25dParams,
    palette: &[[u8; 4]],
    phase: f32,
) -> RgbaImage {
    let (w, h) = source.dimensions();
    let mut out = RgbaImage::new(w, h);
    if w == 0 || h == 0 {
        return out;
    }

    let wi = w as usize;
    let hi = h as usize;
    let map_matches = depth_map.width == w && depth_map.height == h;

    // Precompute combined height (painted depth + procedural relief texture).
    let tex_strength = if params.relief_texture == ReliefTexture::None {
        0.0
    } else {
        params.relief_strength.clamp(0.0, 1.0) * 0.45
    };

    let mut combined_h = vec![0.0f32; wi * hi];
    for y in 0..hi {
        for x in 0..wi {
            let idx = y * wi + x;
            let base_h = if map_matches {
                depth_map.height_buf[idx]
            } else {
                0.5
            };
            let tex_h = if tex_strength > 0.0 {
                (sample_relief_texture(params.relief_texture, x as u32, y as u32) - 0.5)
                    * tex_strength
            } else {
                0.0
            };
            combined_h[idx] = base_h + tex_h;
        }
    }

    let lights = effective_lights_at_phase(params, phase);
    let bevel = params.bevel_strength.clamp(0.1, 6.0);
    let ambient = params.ambient.clamp(0.0, 1.0);
    let specular_k = params.specular.clamp(0.0, 1.0);
    let inv_w = 1.0 / (w as f32);
    let inv_h = 1.0 / (h as f32);

    let sample_h = |ix: i32, iy: i32| -> f32 {
        let cx = ix.clamp(0, (w as i32) - 1) as usize;
        let cy = iy.clamp(0, (h as i32) - 1) as usize;
        combined_h[cy * wi + cx]
    };

    for y in 0..h {
        let yi = y as i32;
        let ny_uv = (y as f32 + 0.5) * inv_h;
        for x in 0..w {
            let src = source.get_pixel(x, y).0;
            if src[3] == 0 {
                continue;
            }
            let xi = x as i32;
            let idx = (y as usize) * wi + (x as usize);

            // Sobel gradient for smooth 2.5D surface normal.
            let gx = (sample_h(xi + 1, yi - 1) + 2.0 * sample_h(xi + 1, yi) + sample_h(xi + 1, yi + 1))
                - (sample_h(xi - 1, yi - 1) + 2.0 * sample_h(xi - 1, yi) + sample_h(xi - 1, yi + 1));
            let gy = (sample_h(xi - 1, yi + 1) + 2.0 * sample_h(xi, yi + 1) + sample_h(xi + 1, yi + 1))
                - (sample_h(xi - 1, yi - 1) + 2.0 * sample_h(xi, yi - 1) + sample_h(xi + 1, yi - 1));

            let (tx, ty, glow) = if map_matches {
                (
                    depth_map.tilt_x[idx],
                    depth_map.tilt_y[idx],
                    depth_map.glow_buf[idx].clamp(0.0, 1.0),
                )
            } else {
                (0.0, 0.0, 0.0)
            };

            let mut nx = -gx * bevel + tx * 1.35;
            let mut ny = -gy * bevel + ty * 1.35;
            let mut nz = 1.0f32;
            let n_len = (nx * nx + ny * ny + nz * nz).sqrt().max(1e-5);
            nx /= n_len;
            ny /= n_len;
            nz /= n_len;

            let nx_uv = (x as f32 + 0.5) * inv_w;

            let mut lit_r = ambient;
            let mut lit_g = ambient;
            let mut lit_b = ambient;
            let mut spec_r = 0.0f32;
            let mut spec_g = 0.0f32;
            let mut spec_b = 0.0f32;

            for light in &lights {
                if !light.enabled || light.intensity <= 0.001 {
                    continue;
                }
                let lx = light.pos[0] - nx_uv;
                let ly = light.pos[1] - ny_uv;
                let lz = light.height.max(0.05);
                let dist_xy = (lx * lx + ly * ly).sqrt();
                let dist_3d = (lx * lx + ly * ly + lz * lz).sqrt().max(1e-5);
                let lnx = lx / dist_3d;
                let lny = ly / dist_3d;
                let lnz = lz / dist_3d;

                let ndotl = (nx * lnx + ny * lny + nz * lnz).max(0.0);
                let rad = light.radius.max(0.1);
                let atten = (1.0 - (dist_xy / rad)).clamp(0.0, 1.0);
                let atten = atten * atten;
                let contrib = ndotl * atten * light.intensity;

                let lr = light.color[0] as f32 / 255.0;
                let lg = light.color[1] as f32 / 255.0;
                let lb = light.color[2] as f32 / 255.0;

                lit_r += contrib * lr;
                lit_g += contrib * lg;
                lit_b += contrib * lb;

                if specular_k > 0.001 && ndotl > 0.0 {
                    // Blinn-Phong half-vector with viewer at (0, 0, 1).
                    let hx = lnx;
                    let hy = lny;
                    let hz = lnz + 1.0;
                    let h_len = (hx * hx + hy * hy + hz * hz).sqrt().max(1e-5);
                    let ndoth = ((nx * hx + ny * hy + nz * hz) / h_len).max(0.0);
                    let spec = ndoth.powi(12) * specular_k * atten * light.intensity;
                    spec_r += spec * lr;
                    spec_g += spec * lg;
                    spec_b += spec * lb;
                }
            }

            let base_r = src[0] as f32 / 255.0;
            let base_g = src[1] as f32 / 255.0;
            let base_b = src[2] as f32 / 255.0;

            let shaded_r = (base_r * lit_r + spec_r * 0.65).clamp(0.0, 1.0);
            let shaded_g = (base_g * lit_g + spec_g * 0.65).clamp(0.0, 1.0);
            let shaded_b = (base_b * lit_b + spec_b * 0.65).clamp(0.0, 1.0);

            // Emissive Glow pixels resist darkness and stay luminous.
            let final_r = lerp(shaded_r, (base_r * 1.18).min(1.0), glow);
            let final_g = lerp(shaded_g, (base_g * 1.18).min(1.0), glow);
            let final_b = lerp(shaded_b, (base_b * 1.18).min(1.0), glow);

            let mut px = [
                (final_r * 255.0).round().clamp(0.0, 255.0) as u8,
                (final_g * 255.0).round().clamp(0.0, 255.0) as u8,
                (final_b * 255.0).round().clamp(0.0, 255.0) as u8,
                src[3],
            ];

            if params.quantize_to_palette && !palette.is_empty() {
                let snapped = nearest_palette_color_rgb(px, palette);
                px = [snapped[0], snapped[1], snapped[2], src[3]];
            }

            out.put_pixel(x, y, Rgba(px));
        }
    }

    out
}

/// Generates a full light animation loop (or 1 static frame) ready for preview or spritesheet bake.
pub fn generate_light_loop_frames(
    source: &RgbaImage,
    depth_map: &DepthReliefMap,
    params: &Light25dParams,
    palette: &[[u8; 4]],
) -> Vec<RgbaImage> {
    let count = if params.anim_mode == LightAnimMode::Static {
        1
    } else {
        params.frame_count.clamp(1, 32)
    };
    let mut frames = Vec::with_capacity(count);
    for i in 0..count {
        let phase = i as f32 / count as f32;
        frames.push(render_lit_frame(source, depth_map, params, palette, phase));
    }
    frames
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_solid_disc(size: u32) -> RgbaImage {
        let mut img = RgbaImage::new(size, size);
        let c = size as f32 * 0.5;
        let r = size as f32 * 0.38;
        for y in 0..size {
            for x in 0..size {
                let dx = x as f32 + 0.5 - c;
                let dy = y as f32 + 0.5 - c;
                if dx * dx + dy * dy <= r * r {
                    img.put_pixel(x, y, Rgba([160, 160, 160, 255]));
                }
            }
        }
        img
    }

    #[test]
    fn test_light25d_zero_dimensions_safe() {
        let empty = RgbaImage::new(0, 0);
        let depth = DepthReliefMap::from_source_auto_bevel(&empty);
        let params = Light25dParams::default();
        let frames = generate_light_loop_frames(&empty, &depth, &params, &[]);
        assert_eq!(frames.len(), params.frame_count);
        assert_eq!(frames[0].dimensions(), (0, 0));
    }

    #[test]
    fn test_light25d_auto_bevel_responds_to_light_side() {
        let src = make_solid_disc(32);
        let depth = DepthReliefMap::from_source_auto_bevel(&src);
        let mut params = Light25dParams {
            quantize_to_palette: false,
            ambient: 0.05,
            ..Default::default()
        };
        params.lights[0].enabled = true;
        params.lights[0].pos = [0.05, 0.50]; // Strong light on the left
        params.lights[0].intensity = 1.8;
        params.lights[1].enabled = false;
        params.lights[2].enabled = false;
        params.lights[3].enabled = false;

        let lit = render_lit_frame(&src, &depth, &params, &[], 0.0);
        let left_px = lit.get_pixel(6, 16).0[0];
        let right_px = lit.get_pixel(25, 16).0[0];
        assert!(
            left_px > right_px + 25,
            "Left bevel ({left_px}) should be noticeably brighter than right bevel ({right_px})"
        );
    }

    #[test]
    fn test_light25d_glow_resists_darkness() {
        let src = make_solid_disc(24);
        let mut depth = DepthReliefMap::from_source_auto_bevel(&src);
        depth.paint_dab(12.0, 12.0, 3.0, DepthBrushMode::Glow, 1.0, [0.0, 0.0]);

        let mut params = Light25dParams {
            quantize_to_palette: false,
            ambient: 0.0,
            ..Default::default()
        };
        for l in &mut params.lights {
            l.enabled = false;
        }

        let lit = render_lit_frame(&src, &depth, &params, &[], 0.0);
        let center_glow = lit.get_pixel(12, 12).0[0];
        let unlit_edge = lit.get_pixel(5, 12).0[0];
        assert!(center_glow > 120, "Glowing pixel should stay bright in darkness, got {center_glow}");
        assert_eq!(unlit_edge, 0, "Non-glow pixel with zero ambient/lights should be dark");
    }

    #[test]
    fn test_light25d_strict_palette_quantization() {
        let src = make_solid_disc(24);
        let depth = DepthReliefMap::from_source_auto_bevel(&src);
        let palette = [
            [20, 20, 40, 255],
            [80, 90, 130, 255],
            [180, 190, 210, 255],
            [250, 245, 220, 255],
        ];
        let params = Light25dParams {
            quantize_to_palette: true,
            relief_texture: ReliefTexture::Stone,
            ..Default::default()
        };

        let lit = render_lit_frame(&src, &depth, &params, &palette, 0.0);
        for p in lit.pixels() {
            if p.0[3] > 0 {
                assert!(
                    palette.contains(&p.0),
                    "Opaque pixel {:?} must belong strictly to the active palette",
                    p.0
                );
            }
        }
    }

    #[test]
    fn test_light25d_loop_seamless_periodicity() {
        let src = make_solid_disc(16);
        let depth = DepthReliefMap::from_source_auto_bevel(&src);
        let params = Light25dParams {
            quantize_to_palette: false,
            anim_mode: LightAnimMode::Orbit,
            ..Default::default()
        };

        let f0 = render_lit_frame(&src, &depth, &params, &[], 0.0);
        let f1 = render_lit_frame(&src, &depth, &params, &[], 1.0);
        assert_eq!(f0.as_raw(), f1.as_raw(), "Orbit light loop must be seamless at phase 0 == 1");
    }
}
