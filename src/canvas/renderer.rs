use crate::canvas::overlays::{
    draw_canvas_background, draw_frame_boundary_grid, draw_guides, draw_pivot_gizmos,
    draw_pixel_grid, draw_preview_pixels_and_cursor, draw_rulers, draw_selection_overlay,
    draw_symmetry_axes, map_pixel_x, SelectedGuide,
};
use crate::canvas::viewport::{CanvasViewMode, ViewportState};
use crate::history::command::HistoryStack;
use crate::model::frame::BlendMode;
use crate::model::project::Project;
use crate::model::sketch::{nearest_palette_color, QuickPeekMode, SketchLayerMode};
use crate::tools::fill::{
    flood_fill_region, outline_connected_component_at, OutlineCornerStyle, OutlinePlacement,
};
use crate::tools::selection::SelectionMask;
use crate::tools::shapes::{
    rasterize_ellipse, rasterize_line, rasterize_quadratic_bezier, rasterize_rectangle,
};
use crate::tools::stroke::{
    bresenham_line, dither_passes, expand_stamp_points, filter_pixel_perfect,
};
use crate::tools::{SelectionMode, ToolKind, ToolSettings};
use egui::epaint::{Mesh, Vertex};
use egui::{
    Color32, Context, Painter, PointerButton, Pos2, Rect, Sense, TextureHandle, TextureOptions, Ui,
    Vec2,
};
use image::{Rgba, RgbaImage};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AxisLock {
    Horizontal,
    Vertical,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AxisConstraint {
    pub anchor: (i32, i32),
    pub axis: Option<AxisLock>,
}

/// Constrains movement along the primary axis (horizontal or vertical) when Shift is held.
///
/// If `shift_down` is false, constraint is cleared.
/// If `shift_down` is true, an anchor is established at the start of the constraint.
/// As soon as movement away from the anchor occurs, the dominant axis is locked
/// until Shift is released, preventing deviations perpendicular to that axis.
pub fn apply_axis_constraint(
    raw_point: (i32, i32),
    current_last: (i32, i32),
    shift_down: bool,
    constraint_state: &mut Option<AxisConstraint>,
) -> (i32, i32) {
    if !shift_down {
        *constraint_state = None;
        return raw_point;
    }

    let constraint = constraint_state.get_or_insert_with(|| AxisConstraint {
        anchor: current_last,
        axis: None,
    });

    if constraint.axis.is_none() {
        let dx = raw_point.0 - constraint.anchor.0;
        let dy = raw_point.1 - constraint.anchor.1;
        if dx != 0 || dy != 0 {
            constraint.axis = Some(if dx.abs() >= dy.abs() {
                AxisLock::Horizontal
            } else {
                AxisLock::Vertical
            });
        }
    }

    match constraint.axis {
        Some(AxisLock::Horizontal) => (raw_point.0, constraint.anchor.1),
        Some(AxisLock::Vertical) => (constraint.anchor.0, raw_point.1),
        None => constraint.anchor,
    }
}

fn tool_uses_brush_stroke(tool: ToolKind) -> bool {
    matches!(
        tool,
        ToolKind::Pencil
            | ToolKind::Eraser
            | ToolKind::DitherBrush
            | ToolKind::Shading
            | ToolKind::Spray
            | ToolKind::Smudge
            | ToolKind::Scatter
    )
}

#[inline]
fn wrapped_delta(from: i32, to: i32, span: i32, wrap: bool) -> i32 {
    if wrap && span > 1 {
        let mut d = (to - from).rem_euclid(span);
        if d > span / 2 {
            d -= span;
        }
        d
    } else {
        to - from
    }
}

fn wrapped_bresenham_segment(
    from: (i32, i32),
    to: (i32, i32),
    fw: i32,
    fh: i32,
    wrap_x: bool,
    wrap_y: bool,
) -> Vec<(i32, i32)> {
    let dx = wrapped_delta(from.0, to.0, fw, wrap_x);
    let dy = wrapped_delta(from.1, to.1, fh, wrap_y);
    bresenham_line((0, 0), (dx, dy))
        .into_iter()
        .map(|(sx, sy)| {
            let nx = if wrap_x && fw > 0 {
                (from.0 + sx).rem_euclid(fw)
            } else {
                from.0 + sx
            };
            let ny = if wrap_y && fh > 0 {
                (from.1 + sy).rem_euclid(fh)
            } else {
                from.1 + sy
            };
            (nx, ny)
        })
        .collect()
}

#[inline]
fn hash_step_u32(mut x: u64) -> u32 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((x ^ (x >> 31)) >> 16) as u32
}

#[inline]
fn hash_unit_f32(seed: u64) -> f32 {
    (hash_step_u32(seed) & 0xFFFF) as f32 / 65536.0
}

fn rotate_pixel_offset(rx: i32, ry: i32, cx: f32, cy: f32, angle_rad: f32) -> (i32, i32) {
    let dx = rx as f32 - cx;
    let dy = ry as f32 - cy;
    let (s, c) = angle_rad.sin_cos();
    let nx = dx * c - dy * s + cx;
    let ny = dx * s + dy * c + cy;
    (nx.round() as i32, ny.round() as i32)
}

fn lerp_rgba(a: [u8; 4], b: [u8; 4], t: f32) -> [u8; 4] {
    let t = t.clamp(0.0, 1.0);
    let inv = 1.0 - t;
    let aa = a[3] as f32 / 255.0;
    let ba = b[3] as f32 / 255.0;
    let out_a = aa * inv + ba * t;
    if out_a <= 1e-5 {
        return [0, 0, 0, 0];
    }
    [
        ((a[0] as f32 * aa * inv + b[0] as f32 * ba * t) / out_a)
            .round()
            .clamp(0.0, 255.0) as u8,
        ((a[1] as f32 * aa * inv + b[1] as f32 * ba * t) / out_a)
            .round()
            .clamp(0.0, 255.0) as u8,
        ((a[2] as f32 * aa * inv + b[2] as f32 * ba * t) / out_a)
            .round()
            .clamp(0.0, 255.0) as u8,
        (out_a * 255.0).round().clamp(0.0, 255.0) as u8,
    ]
}

#[derive(Clone, Copy, Debug)]
struct StampDynamics {
    stroke_angle: f32,
    eff_brush_size: Option<u32>,
    alpha_scale: f32,
    step_seed: u64,
}

impl Default for StampDynamics {
    fn default() -> Self {
        Self {
            stroke_angle: 0.0,
            eff_brush_size: None,
            alpha_scale: 1.0,
            step_seed: 0,
        }
    }
}

struct ActiveStroke {
    tool: ToolKind,
    button: PointerButton,
    frame_index: usize,
    start_local: (i32, i32),
    last_local: (i32, i32),
    raw_points: Vec<(i32, i32)>,
    base_atlas: RgbaImage,
    moving_selection: bool,
    base_selection: SelectionMask,
    floating_pixels: Vec<((i32, i32), Rgba<u8>)>,
    axis_constraint: Option<AxisConstraint>,
    stroke_angle: f32,
    smudge_carry: Option<[u8; 4]>,
    shaded_pixels: HashSet<(u32, u32)>,
    step_count: u64,
    pp_active: bool,
    pp_filtered: Vec<(i32, i32)>,
    pp_saved_pixels: HashMap<(u32, u32), [u8; 4]>,
    pp_paint_counts: HashMap<(u32, u32), u32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CurveState {
    /// After 1st click: start point `p0` is placed; moving mouse previews straight line to cursor; 2nd click sets `p2`.
    WaitingForEnd {
        p0: (i32, i32),
        frame_index: usize,
        button: PointerButton,
    },
    /// After 2nd click: start `p0` and end `p2` are fixed; moving mouse adjusts control point `p1`; 3rd click commits curve.
    WaitingForControl {
        p0: (i32, i32),
        p2: (i32, i32),
        frame_index: usize,
        button: PointerButton,
    },
}

#[derive(Default)]
pub struct CanvasRenderer {
    atlas_texture: Option<TextureHandle>,
    layer_textures: Vec<Option<TextureHandle>>,
    sketch_texture: Option<TextureHandle>,
    sketch_bilinear: bool,
    active_stroke: Option<ActiveStroke>,
    pub curve_state: Option<CurveState>,
    dragging_sym_x: bool,
    dragging_sym_y: bool,
    dragging_guide_x: Option<usize>,
    dragging_guide_y: Option<usize>,
    pub selected_guide: Option<SelectedGuide>,
    pub selection: SelectionMask,
    pub intersect_candidate: Option<SelectionMask>,
    pub active_pivot_target: Option<usize>,
    stabilized_pos: Option<Pos2>,
    last_touch_force: Option<f32>,
    stroke_step_counter: u64,
}

impl CanvasRenderer {
    pub fn cancel_transient_state(&mut self) {
        self.selection.clear();
        self.active_stroke = None;
        self.curve_state = None;
        self.intersect_candidate = None;
        self.dragging_guide_x = None;
        self.dragging_guide_y = None;
        self.selected_guide = None;
        self.stabilized_pos = None;
        self.last_touch_force = None;
    }

    fn sample_composited_pixel(project: &Project, ax: u32, ay: u32) -> Option<[u8; 4]> {
        project.sample_composited_pixel(ax, ay)
    }

    fn sample_eyedropper(
        project: &mut Project,
        tools: &mut ToolSettings,
        f_idx: usize,
        lx: i32,
        ly: i32,
        btn: PointerButton,
    ) {
        let (ox, oy) = project.metadata.frame_origin(f_idx);
        let ax = ox + lx as u32;
        let ay = oy + ly as u32;
        let mut picked_color: Option<[u8; 4]> = None;

        let sketch_on_top = project.metadata.sketch.visible
            && project.metadata.sketch.layer_mode == SketchLayerMode::Overlay;

        if !sketch_on_top {
            picked_color = Self::sample_composited_pixel(project, ax, ay);
        }

        // Smart Sketch Sampling if canvas pixel is transparent or sketch is on top
        if picked_color.is_none() && project.metadata.sketch.visible {
            if let Some(sketch_img) = &project.sketch_rgba {
                if let Some(sampled) = project.metadata.sketch.sample_rgba_at_frame_pos(
                    sketch_img,
                    project.metadata.frame_width,
                    project.metadata.frame_height,
                    lx as f32 + 0.5,
                    ly as f32 + 0.5,
                ) {
                    let final_col = if project.metadata.sketch.snap_sample_to_palette {
                        nearest_palette_color(sampled, &project.metadata.palette.colors)
                    } else {
                        let exact = [sampled[0], sampled[1], sampled[2], 255];
                        if !project.metadata.palette.colors.contains(&exact) {
                            project.metadata.palette.colors.push(exact);
                        }
                        exact
                    };
                    picked_color = Some(final_col);
                }
            }
        }

        if picked_color.is_none() {
            picked_color = Self::sample_composited_pixel(project, ax, ay);
        }

        if let Some(col) = picked_color {
            if btn == PointerButton::Secondary {
                tools.bg_color = col;
            } else {
                tools.fg_color = col;
            }
        }
    }

    pub fn invalidate_textures(&mut self) {
        self.atlas_texture = None;
        self.layer_textures.clear();
    }

    pub fn ensure_texture(&mut self, ctx: &Context, project: &mut Project) -> &TextureHandle {
        if self.atlas_texture.is_none()
            || project.canvas_dirty
            || project.layers_dirty
            || self.layer_textures.len() != project.metadata.layers.len()
        {
            project.ensure_layers_initialized();
            let w = project.atlas_rgba.width().max(1) as usize;
            let h = project.atlas_rgba.height().max(1) as usize;
            let layer_count = project.metadata.layers.len();
            let active_idx = project
                .metadata
                .active_layer
                .min(layer_count.saturating_sub(1));

            let partial_frame = project.partial_dirty_frame.filter(|&f| {
                project.canvas_dirty
                    && !project.layers_dirty
                    && self.atlas_texture.as_ref().is_some_and(|tex| tex.size() == [w, h])
                    && self.layer_textures.len() == layer_count
                    && !project.has_linked_dependents(f)
            });

            if let Some(f_idx) = partial_frame {
                let (ox, oy) = project.metadata.frame_origin(f_idx);
                let fw = project.metadata.frame_width.max(1);
                let fh = project.metadata.frame_height.max(1);
                if ox + fw <= w as u32
                    && oy + fh <= h as u32
                    && project.sync_active_layer_frame(f_idx)
                {
                    let sub_color = project.composite_frame_color_image(f_idx);
                    if let Some(handle) = &mut self.atlas_texture {
                        handle.set_partial(
                            [ox as usize, oy as usize],
                            sub_color,
                            TextureOptions::NEAREST,
                        );
                    }
                    if let Some(Some(l_tex)) = self.layer_textures.get_mut(active_idx) {
                        if l_tex.size() == [w, h] {
                            let src_raw = project.atlas_rgba.as_raw();
                            let src_stride = w * 4;
                            let dst_stride = (fw as usize) * 4;
                            let x_off = (ox as usize) * 4;
                            let mut l_buf = vec![0u8; (fw as usize) * (fh as usize) * 4];
                            for row in 0..fh as usize {
                                let s0 = (oy as usize + row) * src_stride + x_off;
                                let d0 = row * dst_stride;
                                l_buf[d0..d0 + dst_stride]
                                    .copy_from_slice(&src_raw[s0..s0 + dst_stride]);
                            }
                            let l_sub = egui::ColorImage::from_rgba_unmultiplied(
                                [fw as usize, fh as usize],
                                &l_buf,
                            );
                            l_tex.set_partial(
                                [ox as usize, oy as usize],
                                l_sub,
                                TextureOptions::NEAREST,
                            );
                        }
                    }
                    project.canvas_dirty = false;
                    project.partial_dirty_frame = None;
                }
            }

            if project.canvas_dirty
                || project.layers_dirty
                || self.atlas_texture.is_none()
                || self.layer_textures.len() != layer_count
            {
                project.sync_linked_frames(project.active_frame);
                project.sync_active_layer();
                let color_image = project.to_color_image();
                match &mut self.atlas_texture {
                    Some(handle) => {
                        if handle.size() == color_image.size {
                            handle.set(color_image, TextureOptions::NEAREST);
                        } else {
                            *handle = ctx.load_texture(
                                "onianvil_atlas_texture",
                                color_image,
                                TextureOptions::NEAREST,
                            );
                        }
                    }
                    None => {
                        self.atlas_texture = Some(ctx.load_texture(
                            "onianvil_atlas_texture",
                            color_image,
                            TextureOptions::NEAREST,
                        ));
                    }
                }

                if self.layer_textures.len() > layer_count {
                    self.layer_textures.truncate(layer_count);
                }

                for (idx, layer) in project.metadata.layers.iter().enumerate() {
                    let single_fast = layer_count == 1
                        && !layer.is_group
                        && !layer.clip_to_below
                        && layer.visible
                        && (layer.opacity - 1.0).abs() < 1e-4
                        && layer.blend_mode == BlendMode::Normal
                        && !layer.has_custom_cel_opacities();
                    if layer.is_group || single_fast {
                        if idx < self.layer_textures.len() {
                            self.layer_textures[idx] = None;
                        } else {
                            self.layer_textures.push(None);
                        }
                        continue;
                    }

                    let l_img = if idx == active_idx {
                        &project.atlas_rgba
                    } else {
                        layer.layer_rgba.as_ref().unwrap_or(&project.atlas_rgba)
                    };
                    let l_size = [l_img.width() as usize, l_img.height() as usize];
                    if idx < self.layer_textures.len() {
                        let needs_upload = idx == active_idx
                            || project.layers_dirty
                            || self.layer_textures[idx]
                                .as_ref()
                                .is_none_or(|t| t.size() != l_size);
                        if needs_upload {
                            let l_color =
                                egui::ColorImage::from_rgba_unmultiplied(l_size, l_img.as_raw());
                            match &mut self.layer_textures[idx] {
                                Some(handle) if handle.size() == l_size => {
                                    handle.set(l_color, TextureOptions::NEAREST);
                                }
                                slot => {
                                    *slot = Some(ctx.load_texture(
                                        format!("onianvil_layer_texture_{}", idx),
                                        l_color,
                                        TextureOptions::NEAREST,
                                    ));
                                }
                            }
                        }
                    } else {
                        let l_color =
                            egui::ColorImage::from_rgba_unmultiplied(l_size, l_img.as_raw());
                        let handle = ctx.load_texture(
                            format!("onianvil_layer_texture_{}", idx),
                            l_color,
                            TextureOptions::NEAREST,
                        );
                        self.layer_textures.push(Some(handle));
                    }
                }

                project.canvas_dirty = false;
                project.partial_dirty_frame = None;
                project.layers_dirty = false;
            }
        }

        let want_bilinear = project.metadata.sketch.bilinear_filter;
        if project.sketch_dirty || (self.sketch_texture.is_some() && self.sketch_bilinear != want_bilinear) {
            let tex_opts = if want_bilinear {
                TextureOptions::LINEAR
            } else {
                TextureOptions::NEAREST
            };
            if let Some(sketch_color_img) = project.sketch_to_color_image() {
                match &mut self.sketch_texture {
                    Some(handle) => handle.set(sketch_color_img, tex_opts),
                    None => {
                        self.sketch_texture = Some(ctx.load_texture(
                            "onianvil_sketch_reference_texture",
                            sketch_color_img,
                            tex_opts,
                        ));
                    }
                }
            } else {
                self.sketch_texture = None;
            }
            self.sketch_bilinear = want_bilinear;
            project.sketch_dirty = false;
        }

        self.atlas_texture.as_ref().unwrap()
    }

    pub fn atlas_texture(&self) -> Option<&TextureHandle> {
        self.atlas_texture.as_ref()
    }

    pub fn layer_texture(&self, layer_index: usize) -> Option<&TextureHandle> {
        self.layer_textures.get(layer_index).and_then(|o| o.as_ref())
    }

    pub fn frame_uv(project: &Project, frame_index: usize) -> Rect {
        let (atlas_w, atlas_h) = project.metadata.atlas_dimensions();
        let aw = (atlas_w.max(1)) as f32;
        let ah = (atlas_h.max(1)) as f32;
        let (ox, oy) = project.metadata.frame_origin(frame_index);
        let fw = project.metadata.frame_width as f32;
        let fh = project.metadata.frame_height as f32;

        Rect::from_min_max(
            Pos2::new(ox as f32 / aw, oy as f32 / ah),
            Pos2::new((ox as f32 + fw) / aw, (oy as f32 + fh) / ah),
        )
    }

    #[inline]
    fn flip_uv_x(uv: Rect, flip_h: bool) -> Rect {
        if flip_h {
            Rect::from_min_max(Pos2::new(uv.max.x, uv.min.y), Pos2::new(uv.min.x, uv.max.y))
        } else {
            uv
        }
    }

    fn draw_sketch_mesh(
        &self,
        painter: &Painter,
        active_frame_rect: Rect,
        project: &Project,
        zoom: f32,
        flip_view_h: bool,
        opacity_override: Option<f32>,
    ) {
        let (sketch_tex, sketch_img) = match (&self.sketch_texture, &project.sketch_rgba) {
            (Some(tex), Some(img)) => (tex, img),
            _ => return,
        };

        let alpha = opacity_override
            .unwrap_or(project.metadata.sketch.opacity)
            .clamp(0.0, 1.0);
        if alpha <= 0.01 {
            return;
        }

        let quad_f = project.metadata.sketch.transformed_frame_quad(
            project.metadata.frame_width,
            project.metadata.frame_height,
            sketch_img.width(),
            sketch_img.height(),
        );

        let fw_f = project.metadata.frame_width as f32;
        let mut screen_pts = [Pos2::ZERO; 4];
        for (i, (fx, fy)) in quad_f.iter().copied().enumerate() {
            let draw_x = if flip_view_h { fw_f - fx } else { fx };
            screen_pts[i] = Pos2::new(
                active_frame_rect.min.x + draw_x * zoom,
                active_frame_rect.min.y + fy * zoom,
            );
        }

        let (u0, u1) = if project.metadata.sketch.flip_h {
            (1.0, 0.0)
        } else {
            (0.0, 1.0)
        };
        let (v0, v1) = if project.metadata.sketch.flip_v {
            (1.0, 0.0)
        } else {
            (0.0, 1.0)
        };

        let uvs = [
            Pos2::new(u0, v0),
            Pos2::new(u1, v0),
            Pos2::new(u1, v1),
            Pos2::new(u0, v1),
        ];

        let col = Color32::from_rgba_unmultiplied(255, 255, 255, (alpha * 255.0) as u8);
        let mut mesh = Mesh::with_texture(sketch_tex.id());
        for i in 0..4 {
            mesh.vertices.push(Vertex {
                pos: screen_pts[i],
                uv: uvs[i],
                color: col,
            });
        }
        mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
        painter.add(egui::Shape::mesh(mesh));
    }

    fn draw_onion_skin_layers(
        &self,
        painter: &Painter,
        active_frame_rect: Rect,
        project: &Project,
        flip_h: bool,
    ) {
        let onion = &project.metadata.onion_skin;
        if !onion.enabled || project.metadata.frame_count <= 1 {
            return;
        }
        let tex = match &self.atlas_texture {
            Some(t) => t,
            None => return,
        };

        let cur = project.active_frame;
        let total = project.metadata.frame_count as usize;
        let base_opacity = onion.opacity.clamp(0.05, 0.95);

        // Draw previous frames (furthest first)
        for step in (1..=onion.prev_frames as usize).rev() {
            if let Some(prev_idx) = cur.checked_sub(step) {
                let falloff = base_opacity / (step as f32);
                let a = (falloff * 255.0).clamp(10.0, 240.0) as u8;
                let tint = if onion.color_tint {
                    Color32::from_rgba_unmultiplied(255, 95, 95, a)
                } else {
                    Color32::from_rgba_unmultiplied(255, 255, 255, a)
                };
                let uv = Self::flip_uv_x(Self::frame_uv(project, prev_idx), flip_h);
                painter.image(tex.id(), active_frame_rect, uv, tint);
            }
        }

        // Draw next frames (furthest first)
        for step in (1..=onion.next_frames as usize).rev() {
            let next_idx = cur + step;
            if next_idx < total {
                let falloff = base_opacity / (step as f32);
                let a = (falloff * 255.0).clamp(10.0, 240.0) as u8;
                let tint = if onion.color_tint {
                    Color32::from_rgba_unmultiplied(95, 240, 145, a)
                } else {
                    Color32::from_rgba_unmultiplied(255, 255, 255, a)
                };
                let uv = Self::flip_uv_x(Self::frame_uv(project, next_idx), flip_h);
                painter.image(tex.id(), active_frame_rect, uv, tint);
            }
        }
    }

    /// Maps a raw content pixel `(cx, cy)` to `(frame_index, local_x, local_y)` if valid.
    fn resolve_target_frame_and_local(
        project: &Project,
        viewport: &ViewportState,
        cx: i32,
        cy: i32,
        allow_outer_edge: bool,
    ) -> Option<(usize, i32, i32)> {
        let fw = project.metadata.frame_width.max(1) as i32;
        let fh = project.metadata.frame_height.max(1) as i32;

        match viewport.view_mode {
            CanvasViewMode::Frame => {
                if allow_outer_edge {
                    if cx >= 0 && cx <= fw && cy >= 0 && cy <= fh {
                        return Some((project.active_frame, cx, cy));
                    }
                } else if viewport.tiled_preview.is_any() {
                    let min_x = if viewport.tiled_preview.is_tiled_x() { -fw } else { 0 };
                    let max_x = if viewport.tiled_preview.is_tiled_x() { fw * 2 } else { fw };
                    let min_y = if viewport.tiled_preview.is_tiled_y() { -fh } else { 0 };
                    let max_y = if viewport.tiled_preview.is_tiled_y() { fh * 2 } else { fh };
                    if cx >= min_x && cx < max_x && cy >= min_y && cy < max_y {
                        return Some((
                            project.active_frame,
                            cx.rem_euclid(fw),
                            cy.rem_euclid(fh),
                        ));
                    }
                } else if cx >= 0 && cx < fw && cy >= 0 && cy < fh {
                    return Some((project.active_frame, cx, cy));
                }
                None
            }
            CanvasViewMode::Atlas => {
                let (aw, ah) = project.metadata.atlas_dimensions();
                let cols = project.metadata.columns.max(1);
                if allow_outer_edge {
                    if cx < 0 || cy < 0 || cx > aw as i32 || cy > ah as i32 {
                        return None;
                    }
                    let col = if cx == aw as i32 {
                        cols - 1
                    } else {
                        (cx / fw) as u32
                    };
                    let rows = project.metadata.frame_count.div_ceil(cols).max(1);
                    let row = if cy == ah as i32 {
                        rows - 1
                    } else {
                        (cy / fh) as u32
                    };
                    let idx = (row * cols + col) as usize;
                    if idx < project.metadata.frame_count as usize {
                        let (ox, oy) = project.metadata.frame_origin(idx);
                        Some((idx, (cx - ox as i32).clamp(0, fw), (cy - oy as i32).clamp(0, fh)))
                    } else {
                        None
                    }
                } else {
                    if cx < 0 || cy < 0 || cx >= aw as i32 || cy >= ah as i32 {
                        return None;
                    }
                    let col = (cx / fw) as u32;
                    let row = (cy / fh) as u32;
                    let idx = (row * cols + col) as usize;
                    if idx < project.metadata.frame_count as usize {
                        let lx = cx % fw;
                        let ly = cy % fh;
                        Some((idx, lx, ly))
                    } else {
                        None
                    }
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn pp_update_point_tracking(
        atlas_rgba: &mut RgbaImage,
        project_meta: &crate::model::metadata::ProjectMetadata,
        viewport: &ViewportState,
        tools: &ToolSettings,
        target_frame: usize,
        pt: (i32, i32),
        saved_pixels: &mut HashMap<(u32, u32), [u8; 4]>,
        paint_counts: &mut HashMap<(u32, u32), u32>,
        revert: bool,
    ) {
        let fw = project_meta.frame_width.max(1);
        let fh = project_meta.frame_height.max(1);
        let aw = atlas_rgba.width();
        let ah = atlas_rgba.height();
        let stamped = expand_stamp_points(
            pt,
            1,
            tools.symmetry,
            viewport.symmetry_norm_x,
            viewport.symmetry_norm_y,
            fw,
            fh,
        );
        let frame_end = if tools.batch_mode {
            project_meta.frame_count.max(1) as usize
        } else {
            target_frame + 1
        };
        let frame_start = if tools.batch_mode { 0 } else { target_frame };
        for f_idx in frame_start..frame_end {
            let (ox, oy) = project_meta.frame_origin(f_idx);
            for &(sx, sy) in &stamped {
                if sx >= 0 && sy >= 0 && (sx as u32) < fw && (sy as u32) < fh {
                    let ax = ox + sx as u32;
                    let ay = oy + sy as u32;
                    if ax < aw && ay < ah {
                        if revert {
                            if let Some(cnt) = paint_counts.get_mut(&(ax, ay)) {
                                *cnt = cnt.saturating_sub(1);
                                if *cnt == 0 {
                                    paint_counts.remove(&(ax, ay));
                                    if let Some(&orig) = saved_pixels.get(&(ax, ay)) {
                                        atlas_rgba.put_pixel(ax, ay, Rgba(orig));
                                    }
                                }
                            }
                        } else {
                            saved_pixels
                                .entry((ax, ay))
                                .or_insert_with(|| atlas_rgba.get_pixel(ax, ay).0);
                            *paint_counts.entry((ax, ay)).or_insert(0) += 1;
                        }
                    }
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn apply_pixel_perfect_step(
        atlas_rgba: &mut RgbaImage,
        project_meta: &crate::model::metadata::ProjectMetadata,
        selection: &SelectionMask,
        viewport: &ViewportState,
        tools: &ToolSettings,
        tool: ToolKind,
        button: PointerButton,
        target_frame: usize,
        pt: (i32, i32),
        pp_filtered: &mut Vec<(i32, i32)>,
        saved_pixels: &mut HashMap<(u32, u32), [u8; 4]>,
        paint_counts: &mut HashMap<(u32, u32), u32>,
    ) {
        if pp_filtered.last().copied() == Some(pt) {
            return;
        }
        if pp_filtered.len() >= 2 {
            let len = pp_filtered.len();
            let prev = pp_filtered[len - 2];
            let curr = pp_filtered[len - 1];
            let d_prev = (curr.0 - prev.0).abs() + (curr.1 - prev.1).abs();
            let d_next = (pt.0 - curr.0).abs() + (pt.1 - curr.1).abs();
            let diag_x = (pt.0 - prev.0).abs();
            let diag_y = (pt.1 - prev.1).abs();
            if d_prev == 1 && d_next == 1 && diag_x == 1 && diag_y == 1 {
                pp_filtered.pop();
                Self::pp_update_point_tracking(
                    atlas_rgba,
                    project_meta,
                    viewport,
                    tools,
                    target_frame,
                    curr,
                    saved_pixels,
                    paint_counts,
                    true,
                );
            }
        }
        pp_filtered.push(pt);
        Self::pp_update_point_tracking(
            atlas_rgba,
            project_meta,
            viewport,
            tools,
            target_frame,
            pt,
            saved_pixels,
            paint_counts,
            false,
        );
        Self::apply_point_stamp(
            atlas_rgba,
            project_meta,
            selection,
            viewport,
            tools,
            tool,
            button,
            target_frame,
            pt,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn apply_point_stamp(
        atlas_rgba: &mut RgbaImage,
        project_meta: &crate::model::metadata::ProjectMetadata,
        selection: &SelectionMask,
        viewport: &ViewportState,
        tools: &ToolSettings,
        tool: ToolKind,
        button: PointerButton,
        target_frame: usize,
        center_local: (i32, i32),
    ) {
        Self::apply_point_stamp_dynamic(
            atlas_rgba,
            project_meta,
            selection,
            viewport,
            tools,
            tool,
            button,
            target_frame,
            center_local,
            StampDynamics::default(),
            None,
            None,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn apply_point_stamp_dynamic(
        atlas_rgba: &mut RgbaImage,
        project_meta: &crate::model::metadata::ProjectMetadata,
        selection: &SelectionMask,
        viewport: &ViewportState,
        tools: &ToolSettings,
        tool: ToolKind,
        button: PointerButton,
        target_frame: usize,
        center_local: (i32, i32),
        dynamics: StampDynamics,
        smudge_carry: Option<&mut Option<[u8; 4]>>,
        mut shaded_pixels: Option<&mut HashSet<(u32, u32)>>,
    ) {
        let fw = project_meta.frame_width.max(1);
        let fh = project_meta.frame_height.max(1);

        let frames_to_edit: Vec<usize> = if tools.batch_mode {
            (0..project_meta.frame_count as usize).collect()
        } else {
            vec![target_frame]
        };

        let wrap_x = viewport.view_mode == CanvasViewMode::Frame && viewport.tiled_preview.is_tiled_x();
        let wrap_y = viewport.view_mode == CanvasViewMode::Frame && viewport.tiled_preview.is_tiled_y();

        let map_wrap_and_bounds = |raw_lx: i32, raw_ly: i32| -> Option<(i32, i32)> {
            let lx = if wrap_x {
                raw_lx.rem_euclid(fw as i32)
            } else if raw_lx < 0 || (raw_lx as u32) >= fw {
                return None;
            } else {
                raw_lx
            };
            let ly = if wrap_y {
                raw_ly.rem_euclid(fh as i32)
            } else if raw_ly < 0 || (raw_ly as u32) >= fh {
                return None;
            } else {
                raw_ly
            };
            if !selection.contains(lx, ly) {
                return None;
            }
            Some((lx, ly))
        };

        if matches!(tool, ToolKind::Pencil | ToolKind::Scatter) {
            if let Some(custom) = &tools.custom_brush {
                let (jitter_x, jitter_y) = if tool == ToolKind::Scatter {
                    let r = tools.scatter_radius.max(1) as f32;
                    let ang = hash_unit_f32(dynamics.step_seed ^ 0xA11CE) * std::f32::consts::TAU;
                    let dist = hash_unit_f32(dynamics.step_seed ^ 0xB22DF).sqrt() * r;
                    ((ang.cos() * dist).round() as i32, (ang.sin() * dist).round() as i32)
                } else {
                    (0, 0)
                };
                let cx = (custom.width.saturating_sub(1)) as f32 * 0.5;
                let cy = (custom.height.saturating_sub(1)) as f32 * 0.5;
                let off_x = center_local.0 + jitter_x - (custom.width as i32 / 2);
                let off_y = center_local.1 + jitter_y - (custom.height as i32 / 2);
                for f_idx in frames_to_edit {
                    let (ox, oy) = project_meta.frame_origin(f_idx);
                    for &((rx, ry), mut color) in &custom.pixels {
                        if color[3] == 0 {
                            continue;
                        }
                        let (rot_x, rot_y) = if tools.rotate_stamp_to_stroke {
                            rotate_pixel_offset(rx, ry, cx, cy, dynamics.stroke_angle)
                        } else {
                            (rx, ry)
                        };
                        let Some((lx, ly)) = map_wrap_and_bounds(off_x + rot_x, off_y + rot_y) else {
                            continue;
                        };
                        let ax = ox + lx as u32;
                        let ay = oy + ly as u32;
                        if ax >= atlas_rgba.width() || ay >= atlas_rgba.height() {
                            continue;
                        }
                        let existing = *atlas_rgba.get_pixel(ax, ay);
                        if tools.lock_alpha && existing[3] == 0 {
                            continue;
                        }
                        if button == PointerButton::Secondary {
                            atlas_rgba.put_pixel(ax, ay, Rgba([0, 0, 0, 0]));
                        } else if dynamics.alpha_scale < 0.999 {
                            color[3] = ((color[3] as f32) * dynamics.alpha_scale)
                                .round()
                                .clamp(1.0, 255.0) as u8;
                            let blended = crate::model::project::blend_pixel_rgba(
                                existing.0,
                                color,
                                1.0,
                                crate::model::frame::BlendMode::Normal,
                                false,
                            );
                            atlas_rgba.put_pixel(ax, ay, Rgba(blended));
                        } else {
                            atlas_rgba.put_pixel(ax, ay, Rgba(color));
                        }
                    }
                }
                return;
            }
        }

        let brush_size = dynamics
            .eff_brush_size
            .unwrap_or_else(|| tool.effective_brush_size(tools.brush_size));

        let stamped = match tool {
            ToolKind::Spray => {
                let radius = ((brush_size.max(1) as f32) * 1.5
                    + (tools.scatter_radius as f32) * 0.4)
                    .max(2.0);
                let count = ((brush_size.max(1) as f32 * 2.5 + 2.0)
                    * tools.spray_density.clamp(0.05, 1.0))
                .ceil() as usize;
                let mut pts = Vec::with_capacity(count);
                for k in 0..count {
                    let seed_base = dynamics
                        .step_seed
                        .wrapping_mul(0x9E37_79B9)
                        ^ ((k as u64 + 1) << 17)
                        ^ ((center_local.0 as i64 as u64) << 7)
                        ^ (center_local.1 as i64 as u64);
                    let ang = hash_unit_f32(seed_base) * std::f32::consts::TAU;
                    let dist = hash_unit_f32(seed_base ^ 0x5555_5555).sqrt() * radius;
                    let px = center_local.0 + (ang.cos() * dist).round() as i32;
                    let py = center_local.1 + (ang.sin() * dist).round() as i32;
                    pts.extend(expand_stamp_points(
                        (px, py),
                        1,
                        tools.symmetry,
                        viewport.symmetry_norm_x,
                        viewport.symmetry_norm_y,
                        fw,
                        fh,
                    ));
                }
                pts
            }
            ToolKind::Scatter => {
                let r = tools.scatter_radius.max(1) as f32;
                let seed_base = dynamics.step_seed.wrapping_mul(0x517C_C1B7)
                    ^ ((center_local.0 as i64 as u64) << 9)
                    ^ (center_local.1 as i64 as u64);
                let ang = hash_unit_f32(seed_base) * std::f32::consts::TAU;
                let dist = hash_unit_f32(seed_base ^ 0x1337_BEEF).sqrt() * r;
                let sc_center = (
                    center_local.0 + (ang.cos() * dist).round() as i32,
                    center_local.1 + (ang.sin() * dist).round() as i32,
                );
                expand_stamp_points(
                    sc_center,
                    brush_size,
                    tools.symmetry,
                    viewport.symmetry_norm_x,
                    viewport.symmetry_norm_y,
                    fw,
                    fh,
                )
            }
            _ => expand_stamp_points(
                center_local,
                brush_size,
                tools.symmetry,
                viewport.symmetry_norm_x,
                viewport.symmetry_norm_y,
                fw,
                fh,
            ),
        };

        let mut base_draw_color = match (tool, button) {
            (ToolKind::Eraser, PointerButton::Secondary) => tools.bg_color,
            (ToolKind::Eraser, _) => [0, 0, 0, 0],
            (_, PointerButton::Secondary) => tools.bg_color,
            _ => tools.fg_color,
        };
        if dynamics.alpha_scale < 0.999
            && !matches!(
                tool,
                ToolKind::Eraser | ToolKind::Shading | ToolKind::Smudge
            )
        {
            base_draw_color[3] = ((base_draw_color[3] as f32) * dynamics.alpha_scale)
                .round()
                .clamp(1.0, 255.0) as u8;
        }

        let smudge_prev_carry = smudge_carry.as_deref().copied().flatten();
        let smudge_center_before = if tool == ToolKind::Smudge {
            map_wrap_and_bounds(center_local.0, center_local.1).and_then(|(clx, cly)| {
                let (cox, coy) = project_meta.frame_origin(target_frame);
                let cax = cox + clx as u32;
                let cay = coy + cly as u32;
                (cax < atlas_rgba.width() && cay < atlas_rgba.height())
                    .then(|| atlas_rgba.get_pixel(cax, cay).0)
            })
        } else {
            None
        };

        for f_idx in frames_to_edit {
            let (ox, oy) = project_meta.frame_origin(f_idx);
            for &(raw_lx, raw_ly) in &stamped {
                let Some((lx, ly)) = map_wrap_and_bounds(raw_lx, raw_ly) else {
                    continue;
                };
                if tool == ToolKind::DitherBrush && !dither_passes(tools.dither_pattern, lx, ly) {
                    continue;
                }

                let ax = ox + lx as u32;
                let ay = oy + ly as u32;
                if ax >= atlas_rgba.width() || ay >= atlas_rgba.height() {
                    continue;
                }

                let existing = *atlas_rgba.get_pixel(ax, ay);
                if tool == ToolKind::Eraser && button == PointerButton::Secondary {
                    if existing.0 != tools.fg_color {
                        continue;
                    }
                    atlas_rgba.put_pixel(ax, ay, Rgba(tools.bg_color));
                    continue;
                }
                if tools.lock_alpha && existing[3] == 0 {
                    continue;
                }

                if tool == ToolKind::Smudge {
                    let strength =
                        (tools.smudge_strength.clamp(0.05, 0.95) * dynamics.alpha_scale)
                            .clamp(0.02, 0.98);
                    if let Some(carry) = smudge_prev_carry {
                        let blended = lerp_rgba(existing.0, carry, strength);
                        atlas_rgba.put_pixel(ax, ay, Rgba(blended));
                    }
                } else if tool == ToolKind::Shading {
                    if existing[3] == 0 {
                        continue;
                    }
                    if let Some(visited) = shaded_pixels.as_deref_mut() {
                        if !visited.insert((ax, ay)) {
                            continue;
                        }
                    }
                    let cur_rgba = [existing[0], existing[1], existing[2], existing[3]];
                    if let Some(pos) = project_meta
                        .palette
                        .colors
                        .iter()
                        .position(|c| *c == cur_rgba)
                    {
                        let new_pos = if button == PointerButton::Secondary {
                            (pos + 1).min(project_meta.palette.colors.len().saturating_sub(1))
                        } else {
                            pos.saturating_sub(1)
                        };
                        let shaded = project_meta.palette.colors[new_pos];
                        atlas_rgba.put_pixel(ax, ay, Rgba(shaded));
                    }
                } else if dynamics.alpha_scale < 0.999 && tool != ToolKind::Eraser {
                    let blended = crate::model::project::blend_pixel_rgba(
                        existing.0,
                        base_draw_color,
                        1.0,
                        crate::model::frame::BlendMode::Normal,
                        false,
                    );
                    atlas_rgba.put_pixel(ax, ay, Rgba(blended));
                } else {
                    atlas_rgba.put_pixel(ax, ay, Rgba(base_draw_color));
                }
            }
        }
        if tool == ToolKind::Smudge {
            if let (Some(carry_opt), Some(center_px)) = (smudge_carry, smudge_center_before) {
                *carry_opt = Some(match *carry_opt {
                    Some(carry) => lerp_rgba(carry, center_px, 0.25),
                    None => center_px,
                });
            }
        }
    }

    fn compute_shape_preview_points(
        project_meta: &crate::model::metadata::ProjectMetadata,
        viewport: &ViewportState,
        tools: &ToolSettings,
        tool: ToolKind,
        start_local: (i32, i32),
        end_local: (i32, i32),
        shift_down: bool,
    ) -> Vec<(i32, i32)> {
        let base_pts = match tool {
            ToolKind::Line | ToolKind::Curve => rasterize_line(start_local, end_local, shift_down),
            ToolKind::Rectangle => {
                rasterize_rectangle(start_local, end_local, tools.filled_shape, shift_down)
            }
            ToolKind::Ellipse => {
                rasterize_ellipse(start_local, end_local, tools.filled_shape, shift_down)
            }
            _ => Vec::new(),
        };

        let fw = project_meta.frame_width.max(1);
        let fh = project_meta.frame_height.max(1);
        let mut expanded = Vec::new();

        let brush_size = tool.effective_brush_size(tools.brush_size);

        for pt in base_pts {
            let stamp = expand_stamp_points(
                pt,
                brush_size,
                tools.symmetry,
                viewport.symmetry_norm_x,
                viewport.symmetry_norm_y,
                fw,
                fh,
            );
            for (lx, ly) in stamp {
                if lx >= 0 && ly >= 0 && (lx as u32) < fw && (ly as u32) < fh {
                    expanded.push((lx, ly));
                }
            }
        }
        expanded
    }

    pub fn show(
        &mut self,
        ui: &mut Ui,
        project: &mut Project,
        viewport: &mut ViewportState,
        tools: &mut ToolSettings,
        history: &mut HistoryStack,
    ) {
        let ctx = ui.ctx().clone();
        let avail_rect = ui.available_rect_before_wrap();
        let response = ui.allocate_rect(avail_rect, Sense::click_and_drag());

        let (content_w, content_h) = match viewport.view_mode {
            CanvasViewMode::Frame => (project.metadata.frame_width, project.metadata.frame_height),
            CanvasViewMode::Atlas => project.metadata.atlas_dimensions(),
        };

        if viewport.needs_fit_to_view && avail_rect.width() > 32.0 && avail_rect.height() > 32.0 {
            viewport.fit_to_rect(avail_rect, content_w, content_h);
        }

        // Smooth cursor-centered Mouse Wheel Zoom
        if response.hovered() {
            let scroll_y = ui.input(|i| i.smooth_scroll_delta.y);
            if scroll_y.abs() > 0.05 {
                let anchor_pos = response.hover_pos().unwrap_or_else(|| avail_rect.center());
                viewport.zoom_by_wheel_at_cursor(avail_rect, anchor_pos, scroll_y);
            }
        }

        let wants_kb = ui.ctx().egui_wants_keyboard_input();
        let (space_down, alt_down, shift_down, ctrl_down) = ui.input(|i| {
            (
                !wants_kb && i.key_down(egui::Key::Space),
                i.modifiers.alt,
                i.modifiers.shift,
                i.modifiers.ctrl || i.modifiers.command,
            )
        });

        let effective_tool = if let Some(stroke) = &self.active_stroke {
            stroke.tool
        } else if alt_down
            && !(matches!(
                tools.active_tool,
                ToolKind::RectSelect | ToolKind::Lasso | ToolKind::MagicWand
            ) && shift_down)
        {
            ToolKind::Eyedropper
        } else {
            tools.active_tool
        };

        let middle_drag = response.dragged_by(PointerButton::Middle);
        let space_left_drag = space_down && response.dragged_by(PointerButton::Primary);
        let quick_peek_active =
            space_down && !ctrl_down && !space_left_drag && !middle_drag && self.active_stroke.is_none();

        if middle_drag || space_left_drag {
            viewport.pan_offset += response.drag_delta();
        }

        let canvas_rect = viewport.canvas_screen_rect(avail_rect, content_w, content_h);
        let active_frame_rect_for_input = match viewport.view_mode {
            CanvasViewMode::Frame => canvas_rect,
            CanvasViewMode::Atlas => {
                let (ox, oy) = project.metadata.frame_origin(project.active_frame);
                let fw_px = project.metadata.frame_width as f32 * viewport.zoom;
                let min_x = if viewport.flip_view_h {
                    canvas_rect.max.x - ox as f32 * viewport.zoom - fw_px
                } else {
                    canvas_rect.min.x + ox as f32 * viewport.zoom
                };
                let min = Pos2::new(min_x, canvas_rect.min.y + oy as f32 * viewport.zoom);
                let size = Vec2::new(
                    fw_px,
                    project.metadata.frame_height as f32 * viewport.zoom,
                );
                Rect::from_min_size(min, size)
            }
        };

        // Check draggable Symmetry Axis handles
        if tools.symmetry != crate::tools::SymmetryMode::None {
            let primary_down = ui.input(|i| i.pointer.button_down(PointerButton::Primary));
            if !primary_down {
                self.dragging_sym_x = false;
                self.dragging_sym_y = false;
            } else if let Some(pos) = response.interact_pointer_pos().or_else(|| response.hover_pos()) {
                if !self.dragging_sym_x
                    && !self.dragging_sym_y
                    && self.active_stroke.is_none()
                    && ui.input(|i| i.pointer.button_pressed(PointerButton::Primary))
                {
                    let sym_cx = if viewport.flip_view_h {
                        active_frame_rect_for_input.max.x
                            - active_frame_rect_for_input.width() * viewport.symmetry_norm_x
                    } else {
                        active_frame_rect_for_input.min.x
                            + active_frame_rect_for_input.width() * viewport.symmetry_norm_x
                    };
                    let sym_cy = active_frame_rect_for_input.min.y
                        + active_frame_rect_for_input.height() * viewport.symmetry_norm_y;
                    let top_handle = Pos2::new(sym_cx, active_frame_rect_for_input.min.y);
                    let left_handle = Pos2::new(active_frame_rect_for_input.min.x, sym_cy);

                    if matches!(
                        tools.symmetry,
                        crate::tools::SymmetryMode::Horizontal
                            | crate::tools::SymmetryMode::Quad
                            | crate::tools::SymmetryMode::DiagonalMain
                            | crate::tools::SymmetryMode::DiagonalAnti
                            | crate::tools::SymmetryMode::Octal
                    ) && pos.distance(top_handle) <= 9.0
                    {
                        self.dragging_sym_x = true;
                    } else if matches!(
                        tools.symmetry,
                        crate::tools::SymmetryMode::Vertical
                            | crate::tools::SymmetryMode::Quad
                            | crate::tools::SymmetryMode::DiagonalMain
                            | crate::tools::SymmetryMode::DiagonalAnti
                            | crate::tools::SymmetryMode::Octal
                    ) && pos.distance(left_handle) <= 9.0
                    {
                        self.dragging_sym_y = true;
                    }
                }

                if self.dragging_sym_x {
                    let norm = if viewport.flip_view_h {
                        (active_frame_rect_for_input.max.x - pos.x)
                            / active_frame_rect_for_input.width().max(1.0)
                    } else {
                        (pos.x - active_frame_rect_for_input.min.x)
                            / active_frame_rect_for_input.width().max(1.0)
                    };
                    let raw_nx = norm.clamp(0.05, 0.95);
                    let steps = (project.metadata.frame_width.max(1) * 2) as f32;
                    viewport.symmetry_norm_x = (raw_nx * steps).round() / steps;
                }
                if self.dragging_sym_y {
                    let raw_ny = ((pos.y - active_frame_rect_for_input.min.y)
                        / active_frame_rect_for_input.height().max(1.0))
                    .clamp(0.05, 0.95);
                    let steps = (project.metadata.frame_height.max(1) * 2) as f32;
                    viewport.symmetry_norm_y = (raw_ny * steps).round() / steps;
                }
            }
        } else {
            self.dragging_sym_x = false;
            self.dragging_sym_y = false;
        }

        // Check draggable, selectable & clickable Guides on Rulers
        let mut consumed_by_ruler = false;
        let primary_down_now = ui.input(|i| i.pointer.button_down(PointerButton::Primary));
        if !primary_down_now
            && (self.dragging_guide_x.is_some() || self.dragging_guide_y.is_some())
        {
            let dragged_x = self
                .dragging_guide_x
                .and_then(|i| viewport.guides_x.get(i).copied());
            let dragged_y = self
                .dragging_guide_y
                .and_then(|i| viewport.guides_y.get(i).copied());
            self.dragging_guide_x = None;
            self.dragging_guide_y = None;
            viewport.guides_x.sort_unstable();
            viewport.guides_x.dedup();
            viewport.guides_y.sort_unstable();
            viewport.guides_y.dedup();
            if let Some(vx) = dragged_x {
                self.selected_guide = viewport
                    .guides_x
                    .iter()
                    .position(|&v| v == vx)
                    .map(SelectedGuide::X);
            } else if let Some(vy) = dragged_y {
                self.selected_guide = viewport
                    .guides_y
                    .iter()
                    .position(|&v| v == vy)
                    .map(SelectedGuide::Y);
            }
        }
        if viewport.show_rulers {
            const RULER_STRIP: f32 = 18.0;
            const GUIDE_HIT_PX: f32 = 6.0;
            let guide_x_screen = |gx: i32| -> f32 {
                if viewport.flip_view_h {
                    active_frame_rect_for_input.max.x - gx as f32 * viewport.zoom
                } else {
                    active_frame_rect_for_input.min.x + gx as f32 * viewport.zoom
                }
            };
            let guide_y_screen = |gy: i32| -> f32 {
                active_frame_rect_for_input.min.y + gy as f32 * viewport.zoom
            };
            let screen_x_to_guide = |px: f32| -> i32 {
                let rel = if viewport.flip_view_h {
                    active_frame_rect_for_input.max.x - px
                } else {
                    px - active_frame_rect_for_input.min.x
                };
                (rel / viewport.zoom.max(0.1))
                    .round()
                    .clamp(0.0, project.metadata.frame_width as f32) as i32
            };
            let screen_y_to_guide = |py: f32| -> i32 {
                let rel = py - active_frame_rect_for_input.min.y;
                (rel / viewport.zoom.max(0.1))
                    .round()
                    .clamp(0.0, project.metadata.frame_height as f32) as i32
            };

            if let Some(pos) = response.interact_pointer_pos().or_else(|| response.hover_pos()) {
                let can_interact = self.active_stroke.is_none()
                    && !self.dragging_sym_x
                    && !self.dragging_sym_y
                    && !space_down
                    && !middle_drag;
                let on_top_ruler = pos.y >= avail_rect.min.y
                    && pos.y <= avail_rect.min.y + RULER_STRIP
                    && pos.x > avail_rect.min.x + RULER_STRIP;
                let on_left_ruler = pos.x >= avail_rect.min.x
                    && pos.x <= avail_rect.min.x + RULER_STRIP
                    && pos.y > avail_rect.min.y + RULER_STRIP;
                let on_ruler_corner = pos.x >= avail_rect.min.x
                    && pos.x <= avail_rect.min.x + RULER_STRIP
                    && pos.y >= avail_rect.min.y
                    && pos.y <= avail_rect.min.y + RULER_STRIP;
                if on_ruler_corner
                    && (ui.input(|i| {
                        i.pointer.button_pressed(PointerButton::Primary)
                            || i.pointer.button_pressed(PointerButton::Secondary)
                            || i.pointer.button_down(PointerButton::Primary)
                    }))
                {
                    consumed_by_ruler = true;
                }

                let hit_x = if on_top_ruler {
                    viewport
                        .guides_x
                        .iter()
                        .enumerate()
                        .filter_map(|(idx, &gx)| {
                            let d = (guide_x_screen(gx) - pos.x).abs();
                            (d <= GUIDE_HIT_PX).then_some((idx, d))
                        })
                        .min_by(|a, b| a.1.total_cmp(&b.1))
                        .map(|(idx, _)| idx)
                } else {
                    None
                };
                let hit_y = if on_left_ruler {
                    viewport
                        .guides_y
                        .iter()
                        .enumerate()
                        .filter_map(|(idx, &gy)| {
                            let d = (guide_y_screen(gy) - pos.y).abs();
                            (d <= GUIDE_HIT_PX).then_some((idx, d))
                        })
                        .min_by(|a, b| a.1.total_cmp(&b.1))
                        .map(|(idx, _)| idx)
                } else {
                    None
                };

                if can_interact {
                    if self.dragging_guide_x.is_some() || hit_x.is_some() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                    } else if self.dragging_guide_y.is_some() || hit_y.is_some() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
                    }

                    if ui.input(|i| i.pointer.button_pressed(PointerButton::Secondary)) {
                        if let Some(idx) = hit_x {
                            viewport.guides_x.remove(idx);
                            self.selected_guide = None;
                            consumed_by_ruler = true;
                        } else if let Some(idx) = hit_y {
                            viewport.guides_y.remove(idx);
                            self.selected_guide = None;
                            consumed_by_ruler = true;
                        }
                    }

                    if ui.input(|i| i.pointer.button_pressed(PointerButton::Primary))
                        && self.dragging_guide_x.is_none()
                        && self.dragging_guide_y.is_none()
                    {
                        if let Some(idx) = hit_x {
                            self.dragging_guide_x = Some(idx);
                            self.selected_guide = Some(SelectedGuide::X(idx));
                            viewport.show_guides = true;
                            consumed_by_ruler = true;
                        } else if let Some(idx) = hit_y {
                            self.dragging_guide_y = Some(idx);
                            self.selected_guide = Some(SelectedGuide::Y(idx));
                            viewport.show_guides = true;
                            consumed_by_ruler = true;
                        } else if on_top_ruler {
                            let gx = screen_x_to_guide(pos.x);
                            let idx = if let Some(existing) =
                                viewport.guides_x.iter().position(|&v| v == gx)
                            {
                                existing
                            } else {
                                viewport.guides_x.push(gx);
                                viewport.guides_x.len() - 1
                            };
                            self.dragging_guide_x = Some(idx);
                            self.selected_guide = Some(SelectedGuide::X(idx));
                            viewport.show_guides = true;
                            consumed_by_ruler = true;
                        } else if on_left_ruler {
                            let gy = screen_y_to_guide(pos.y);
                            let idx = if let Some(existing) =
                                viewport.guides_y.iter().position(|&v| v == gy)
                            {
                                existing
                            } else {
                                viewport.guides_y.push(gy);
                                viewport.guides_y.len() - 1
                            };
                            self.dragging_guide_y = Some(idx);
                            self.selected_guide = Some(SelectedGuide::Y(idx));
                            viewport.show_guides = true;
                            consumed_by_ruler = true;
                        } else {
                            self.selected_guide = None;
                        }
                    }

                    if primary_down_now {
                        if let Some(idx) = self.dragging_guide_x {
                            if let Some(slot) = viewport.guides_x.get_mut(idx) {
                                *slot = screen_x_to_guide(pos.x);
                            }
                            consumed_by_ruler = true;
                        } else if let Some(idx) = self.dragging_guide_y {
                            if let Some(slot) = viewport.guides_y.get_mut(idx) {
                                *slot = screen_y_to_guide(pos.y);
                            }
                            consumed_by_ruler = true;
                        }
                    }
                }
            }
        } else {
            self.dragging_guide_x = None;
            self.dragging_guide_y = None;
            self.selected_guide = None;
        }

        match self.selected_guide {
            Some(SelectedGuide::X(i)) if i >= viewport.guides_x.len() => self.selected_guide = None,
            Some(SelectedGuide::Y(i)) if i >= viewport.guides_y.len() => self.selected_guide = None,
            _ => {}
        }

        let mut hover_resolved: Option<(usize, i32, i32)> = None;
        if let Some(hover_pos) = response.hover_pos() {
            let (cx, cy) = viewport.screen_to_pixel(canvas_rect, hover_pos);
            if let Some((f_idx, lx, ly)) = Self::resolve_target_frame_and_local(
                project,
                viewport,
                cx,
                cy,
                effective_tool == ToolKind::PivotPoint,
            ) {
                viewport.hover_pixel = Some((lx, ly));
                hover_resolved = Some((f_idx, lx, ly));
            } else {
                viewport.hover_pixel = None;
            }
        } else {
            viewport.hover_pixel = None;
        }

        // Handle drawing / tool interactions when not panning with Space
        let layer_locked = project.active_layer_locked();
        if !space_down
            && !middle_drag
            && !self.dragging_sym_x
            && !self.dragging_sym_y
            && self.dragging_guide_x.is_none()
            && self.dragging_guide_y.is_none()
            && !consumed_by_ruler
        {
            if effective_tool != ToolKind::Curve
                || ui.input(|i| i.key_pressed(egui::Key::Escape))
            {
                self.curve_state = None;
            }
            if let Some(force) = ui.input(|i| {
                i.events.iter().rev().find_map(|ev| match ev {
                    egui::Event::Touch { force: Some(f), .. } => Some(*f),
                    _ => None,
                })
            }) {
                self.last_touch_force = Some(force.clamp(0.1, 1.0));
            }
            let primary_pressed = ui.input(|i| i.pointer.button_pressed(PointerButton::Primary));
            let secondary_pressed =
                ui.input(|i| i.pointer.button_pressed(PointerButton::Secondary));
            let pressed_btn = if primary_pressed {
                Some(PointerButton::Primary)
            } else if secondary_pressed {
                Some(PointerButton::Secondary)
            } else {
                None
            };

            let mut consumed_by_outline = false;
            if tools.click_outline_mode {
                if let (Some(PointerButton::Primary), Some((f_idx, lx, ly))) = (pressed_btn, hover_resolved) {
                    if !layer_locked {
                        let snap = project.current_snapshot();
                        let (ox, oy) = project.metadata.frame_origin(f_idx);
                        let fw = project.metadata.frame_width;
                        let fh = project.metadata.frame_height;
                        if outline_connected_component_at(
                            &mut project.atlas_rgba,
                            ox,
                            oy,
                            fw,
                            fh,
                            lx,
                            ly,
                            tools.fg_color,
                            1,
                            OutlineCornerStyle::Diamond,
                            OutlinePlacement::Outside,
                        ) {
                            history.push(snap);
                            project.canvas_dirty = true;
                            project.has_unsaved_changes = true;
                        }
                        if !shift_down {
                            tools.click_outline_mode = false;
                        }
                    }
                    consumed_by_outline = true;
                }
            }

            if !consumed_by_outline && response.hovered() && effective_tool == ToolKind::Curve {
                if let (Some(btn), Some((f_idx, lx, ly))) = (pressed_btn, hover_resolved) {
                    if !layer_locked {
                        match self.curve_state.take() {
                            None => {
                                project.active_frame = f_idx;
                                self.curve_state = Some(CurveState::WaitingForEnd {
                                    p0: (lx, ly),
                                    frame_index: f_idx,
                                    button: btn,
                                });
                            }
                            Some(CurveState::WaitingForEnd {
                                p0,
                                frame_index,
                                button,
                            }) => {
                                let p2 = crate::tools::shapes::snap_line_endpoint(
                                    p0,
                                    (lx, ly),
                                    shift_down,
                                );
                                self.curve_state = Some(CurveState::WaitingForControl {
                                    p0,
                                    p2,
                                    frame_index,
                                    button,
                                });
                            }
                            Some(CurveState::WaitingForControl {
                                p0,
                                p2,
                                frame_index,
                                button,
                            }) => {
                                history.push(project.current_snapshot());
                                let raw_pts = rasterize_quadratic_bezier(p0, (lx, ly), p2);
                                let base_pts = if tools.pixel_perfect
                                    && ToolKind::Curve.effective_brush_size(tools.brush_size) == 1
                                {
                                    filter_pixel_perfect(&raw_pts)
                                } else {
                                    raw_pts
                                };
                                for pt in base_pts {
                                    Self::apply_point_stamp(
                                        &mut project.atlas_rgba,
                                        &project.metadata,
                                        &self.selection,
                                        viewport,
                                        tools,
                                        ToolKind::Curve,
                                        button,
                                        frame_index,
                                        pt,
                                    );
                                }
                                project.canvas_dirty = true;
                                project.has_unsaved_changes = true;
                                self.curve_state = None;
                            }
                        }
                    }
                }
            } else if !consumed_by_outline && response.hovered() {
                if let (Some(btn), Some((f_idx, lx, ly))) = (pressed_btn, hover_resolved) {
                    if self.active_stroke.is_none() {
                        project.active_frame = f_idx;
                        match effective_tool {
                            ToolKind::Eyedropper => {
                                Self::sample_eyedropper(project, tools, f_idx, lx, ly, btn);
                                self.active_stroke = Some(ActiveStroke {
                                    tool: ToolKind::Eyedropper,
                                    button: btn,
                                    frame_index: f_idx,
                                    start_local: (lx, ly),
                                    last_local: (lx, ly),
                                    raw_points: vec![(lx, ly)],
                                    base_atlas: RgbaImage::new(1, 1),
                                    moving_selection: false,
                                    base_selection: SelectionMask::default(),
                                    floating_pixels: Vec::new(),
                                    axis_constraint: None,
                                    stroke_angle: 0.0,
                                    smudge_carry: None,
                                    shaded_pixels: HashSet::new(),
                                    step_count: 0,
                                    pp_active: false,
                                    pp_filtered: Vec::new(),
                                    pp_saved_pixels: HashMap::new(),
                                    pp_paint_counts: HashMap::new(),
                                });
                            }
                            ToolKind::FloodFill => {
                                if !layer_locked {
                                    let snap = project.current_snapshot();
                                    let fill_col = if btn == PointerButton::Secondary {
                                        tools.bg_color
                                    } else {
                                        tools.fg_color
                                    };
                                    let fw = project.metadata.frame_width;
                                    let fh = project.metadata.frame_height;
                                    let frames: Vec<usize> = if tools.batch_mode {
                                        (0..project.metadata.frame_count as usize).collect()
                                    } else {
                                        vec![f_idx]
                                    };
                                    let mut any_changed = false;
                                    let sel_ref = if self.selection.is_empty() {
                                        None
                                    } else {
                                        Some(&self.selection.pixels)
                                    };
                                    for target_f in frames {
                                        let (ox, oy) = project.metadata.frame_origin(target_f);
                                        if flood_fill_region(
                                            &mut project.atlas_rgba,
                                            ox,
                                            oy,
                                            fw,
                                            fh,
                                            lx,
                                            ly,
                                            fill_col,
                                            tools.lock_alpha,
                                            tools.tolerance,
                                            sel_ref,
                                        ) {
                                            any_changed = true;
                                        }
                                    }
                                    if any_changed {
                                        history.push(snap);
                                        project.canvas_dirty = true;
                                        project.has_unsaved_changes = true;
                                    }
                                }
                            }
                            ToolKind::MagicWand => {
                                let (ox, oy) = project.metadata.frame_origin(f_idx);
                                let wand_mode = if btn == PointerButton::Secondary {
                                    SelectionMode::Subtract
                                } else if ctrl_down && shift_down {
                                    SelectionMode::Intersect
                                } else if alt_down && shift_down {
                                    SelectionMode::Subtract
                                } else if shift_down {
                                    SelectionMode::Add
                                } else {
                                    tools.selection_mode
                                };
                                self.selection.select_magic_wand(
                                    &project.atlas_rgba,
                                    ox,
                                    oy,
                                    project.metadata.frame_width,
                                    project.metadata.frame_height,
                                    lx,
                                    ly,
                                    tools.wand_global,
                                    tools.tolerance,
                                    wand_mode,
                                );
                            }
                            ToolKind::PivotPoint => {
                                history.push(project.current_snapshot());
                                project.metadata.pivot.show_gizmos = true;
                                if let Some(ap_idx) = self.active_pivot_target {
                                    if ap_idx < project.metadata.pivot.action_points.len() {
                                        project.set_frame_action_point(f_idx, ap_idx, lx, ly);
                                    } else {
                                        project.metadata.pivot.origin_x = lx;
                                        project.metadata.pivot.origin_y = ly;
                                        project.has_unsaved_changes = true;
                                    }
                                } else {
                                    project.metadata.pivot.origin_x = lx;
                                    project.metadata.pivot.origin_y = ly;
                                    project.has_unsaved_changes = true;
                                }
                                self.active_stroke = Some(ActiveStroke {
                                    tool: ToolKind::PivotPoint,
                                    button: btn,
                                    frame_index: f_idx,
                                    start_local: (lx, ly),
                                    last_local: (lx, ly),
                                    raw_points: vec![(lx, ly)],
                                    base_atlas: RgbaImage::new(1, 1),
                                    moving_selection: false,
                                    base_selection: SelectionMask::default(),
                                    floating_pixels: Vec::new(),
                                    axis_constraint: None,
                                    stroke_angle: 0.0,
                                    smudge_carry: None,
                                    shaded_pixels: HashSet::new(),
                                    step_count: 0,
                                    pp_active: false,
                                    pp_filtered: Vec::new(),
                                    pp_saved_pixels: HashMap::new(),
                                    pp_paint_counts: HashMap::new(),
                                });
                            }
                            ToolKind::Curve => {}
                            ToolKind::Pencil
                            | ToolKind::Eraser
                            | ToolKind::DitherBrush
                            | ToolKind::Shading
                            | ToolKind::Spray
                            | ToolKind::Smudge
                            | ToolKind::Scatter
                            | ToolKind::Line
                            | ToolKind::Rectangle
                            | ToolKind::Ellipse
                            | ToolKind::RectSelect
                            | ToolKind::Lasso
                            | ToolKind::Gradient => {
                                let is_sel_tool = matches!(
                                    effective_tool,
                                    ToolKind::RectSelect | ToolKind::Lasso
                                );
                                if !layer_locked || is_sel_tool {
                                    let has_sel_mod = shift_down || alt_down || ctrl_down;
                                    let is_non_replace_mode =
                                        tools.selection_mode != SelectionMode::Replace;
                                    let is_secondary = btn == PointerButton::Secondary;

                                    let moving_sel = is_sel_tool
                                        && !has_sel_mod
                                        && !is_non_replace_mode
                                        && !is_secondary
                                        && !layer_locked
                                        && !self.selection.is_empty()
                                        && self.selection.contains(lx, ly);

                                    let mut floating_pixels = Vec::new();
                                    let mut lifted_bg = None;
                                    let mut pp_active = false;
                                    let mut pp_filtered = Vec::new();
                                    let mut pp_saved_pixels: HashMap<(u32, u32), [u8; 4]> =
                                        HashMap::new();
                                    let mut pp_paint_counts: HashMap<(u32, u32), u32> =
                                        HashMap::new();
                                    let mut initial_shaded_pixels = HashSet::new();
                                    let initial_smudge_carry = if moving_sel {
                                        history.push(project.current_snapshot());
                                        let (ox, oy) = project.metadata.frame_origin(f_idx);
                                        let iw = project.metadata.frame_width.max(1) as i32;
                                        let ih = project.metadata.frame_height.max(1) as i32;
                                        let mut bg = project.atlas_rgba.clone();
                                        for &(sx, sy) in &self.selection.pixels {
                                            if sx >= 0 && sy >= 0 && sx < iw && sy < ih {
                                                let ax = ox + sx as u32;
                                                let ay = oy + sy as u32;
                                                if ax < bg.width() && ay < bg.height() {
                                                    let px = *bg.get_pixel(ax, ay);
                                                    floating_pixels.push(((sx, sy), px));
                                                    bg.put_pixel(ax, ay, Rgba([0, 0, 0, 0]));
                                                }
                                            }
                                        }
                                        lifted_bg = Some(bg);
                                        None
                                    } else if tool_uses_brush_stroke(effective_tool) {
                                        history.push(project.current_snapshot());
                                        self.stabilized_pos = response.hover_pos();
                                        self.stroke_step_counter =
                                            self.stroke_step_counter.wrapping_add(1);
                                        let pressure = self.last_touch_force.unwrap_or(1.0);
                                        let eff_size = if tools.pressure_size {
                                            Some(
                                                ((effective_tool
                                                    .effective_brush_size(tools.brush_size)
                                                    as f32)
                                                    * pressure)
                                                    .round()
                                                    .max(1.0)
                                                    as u32,
                                            )
                                        } else {
                                            None
                                        };
                                        let eff_alpha = if tools.pressure_opacity {
                                            pressure.clamp(0.1, 1.0)
                                        } else {
                                            1.0
                                        };
                                        let mut initial_smudge_carry = if effective_tool == ToolKind::Smudge {
                                            let (ox, oy) = project.metadata.frame_origin(f_idx);
                                            let fw = project.metadata.frame_width;
                                            let fh = project.metadata.frame_height;
                                            if lx >= 0 && ly >= 0 && (lx as u32) < fw && (ly as u32) < fh {
                                                let ax = ox + lx as u32;
                                                let ay = oy + ly as u32;
                                                if ax < project.atlas_rgba.width() && ay < project.atlas_rgba.height() {
                                                    Some(project.atlas_rgba.get_pixel(ax, ay).0)
                                                } else {
                                                    None
                                                }
                                            } else {
                                                None
                                            }
                                        } else {
                                            None
                                        };
                                        let wrap_x_press = viewport.view_mode == CanvasViewMode::Frame
                                            && viewport.tiled_preview.is_tiled_x();
                                        let wrap_y_press = viewport.view_mode == CanvasViewMode::Frame
                                            && viewport.tiled_preview.is_tiled_y();
                                        let eff_size_press = eff_size
                                            .unwrap_or_else(|| effective_tool.effective_brush_size(tools.brush_size));
                                        pp_active = matches!(
                                            effective_tool,
                                            ToolKind::Pencil | ToolKind::Eraser
                                        ) && !wrap_x_press
                                            && !wrap_y_press
                                            && !tools.pressure_opacity
                                            && tools.is_pixel_perfect_for(effective_tool)
                                            && eff_size_press == 1
                                            && !(effective_tool == ToolKind::Pencil
                                                && tools.custom_brush.is_some());
                                        if pp_active {
                                            Self::pp_update_point_tracking(
                                                &mut project.atlas_rgba,
                                                &project.metadata,
                                                viewport,
                                                tools,
                                                f_idx,
                                                (lx, ly),
                                                &mut pp_saved_pixels,
                                                &mut pp_paint_counts,
                                                false,
                                            );
                                            pp_filtered.push((lx, ly));
                                        }
                                        let dyn_params = StampDynamics {
                                            stroke_angle: 0.0,
                                            eff_brush_size: eff_size,
                                            alpha_scale: eff_alpha,
                                            step_seed: self.stroke_step_counter,
                                        };
                                        Self::apply_point_stamp_dynamic(
                                            &mut project.atlas_rgba,
                                            &project.metadata,
                                            &self.selection,
                                            viewport,
                                            tools,
                                            effective_tool,
                                            btn,
                                            f_idx,
                                            (lx, ly),
                                            dyn_params,
                                            Some(&mut initial_smudge_carry),
                                            Some(&mut initial_shaded_pixels),
                                        );
                                        if tools.batch_mode {
                                            project.canvas_dirty = true;
                                            project.partial_dirty_frame = None;
                                        } else {
                                            project.mark_frame_dirty(f_idx);
                                        }
                                        project.has_unsaved_changes = true;
                                        initial_smudge_carry
                                    } else {
                                        None
                                    };
                                    let needs_base_selection = is_sel_tool;
                                    let stroke_carry = initial_smudge_carry;
                                    self.active_stroke = Some(ActiveStroke {
                                        tool: effective_tool,
                                        button: btn,
                                        frame_index: f_idx,
                                        start_local: (lx, ly),
                                        last_local: (lx, ly),
                                        raw_points: vec![(lx, ly)],
                                        base_atlas: lifted_bg.unwrap_or_else(|| RgbaImage::new(1, 1)),
                                        moving_selection: moving_sel,
                                        base_selection: if needs_base_selection {
                                            self.selection.clone()
                                        } else {
                                            SelectionMask::default()
                                        },
                                        floating_pixels,
                                        axis_constraint: if shift_down {
                                            Some(AxisConstraint {
                                                anchor: (lx, ly),
                                                axis: None,
                                            })
                                        } else {
                                            None
                                        },
                                        stroke_angle: 0.0,
                                        smudge_carry: stroke_carry,
                                        shaded_pixels: initial_shaded_pixels,
                                        step_count: 1,
                                        pp_active,
                                        pp_filtered,
                                        pp_saved_pixels,
                                        pp_paint_counts,
                                    });
                                }
                            }
                        }
                    }
                }
            }

            // Update active stroke if its initiating mouse button is still held
            let stroke_still_held = self
                .active_stroke
                .as_ref()
                .is_some_and(|s| ui.input(|i| i.pointer.button_down(s.button)));
            if stroke_still_held {
                if let Some(pointer_pos) = response
                    .interact_pointer_pos()
                    .or_else(|| response.hover_pos())
                {
                    let active_tool_is_brush = self
                        .active_stroke
                        .as_ref()
                        .is_some_and(|s| !s.moving_selection && tool_uses_brush_stroke(s.tool));
                    let smoothed_pos = if active_tool_is_brush && tools.stabilizer > 0.001 {
                        let alpha = (1.0 - tools.stabilizer.clamp(0.0, 0.92)).max(0.08);
                        let next_pos = match self.stabilized_pos {
                            Some(prev) => prev.lerp(pointer_pos, alpha),
                            None => pointer_pos,
                        };
                        self.stabilized_pos = Some(next_pos);
                        next_pos
                    } else {
                        pointer_pos
                    };
                    let (cx, cy) = viewport.screen_to_pixel(canvas_rect, smoothed_pos);
                    let pressure = self.last_touch_force.unwrap_or(1.0);
                    let step_base = self.stroke_step_counter;
                    if let Some(stroke) = &mut self.active_stroke {
                        let btn = stroke.button;
                        let fw = project.metadata.frame_width.max(1) as i32;
                        let fh = project.metadata.frame_height.max(1) as i32;
                        let (max_lx, max_ly) = if stroke.tool == ToolKind::PivotPoint {
                            (fw, fh)
                        } else {
                            (fw - 1, fh - 1)
                        };
                        let (mut raw_lx, mut raw_ly) = match viewport.view_mode {
                            CanvasViewMode::Frame => {
                                if viewport.tiled_preview.is_any()
                                    && !stroke.moving_selection
                                    && matches!(
                                        stroke.tool,
                                        ToolKind::Pencil
                                            | ToolKind::Eraser
                                            | ToolKind::DitherBrush
                                            | ToolKind::Shading
                                            | ToolKind::Spray
                                            | ToolKind::Smudge
                                            | ToolKind::Scatter
                                    )
                                {
                                    let nx = if viewport.tiled_preview.is_tiled_x() {
                                        cx.rem_euclid(fw)
                                    } else {
                                        cx.clamp(0, max_lx)
                                    };
                                    let ny = if viewport.tiled_preview.is_tiled_y() {
                                        cy.rem_euclid(fh)
                                    } else {
                                        cy.clamp(0, max_ly)
                                    };
                                    (nx, ny)
                                } else {
                                    (cx.clamp(0, max_lx), cy.clamp(0, max_ly))
                                }
                            }
                            CanvasViewMode::Atlas => {
                                let (ox, oy) = project.metadata.frame_origin(stroke.frame_index);
                                (
                                    (cx - ox as i32).clamp(0, max_lx),
                                    (cy - oy as i32).clamp(0, max_ly),
                                )
                            }
                        };
                        if viewport.show_guides
                            && viewport.snap_to_guides
                            && matches!(
                                stroke.tool,
                                ToolKind::RectSelect
                                    | ToolKind::Rectangle
                                    | ToolKind::Ellipse
                                    | ToolKind::Line
                                    | ToolKind::PivotPoint
                            )
                        {
                            if let Some(&gx) = viewport.guides_x.iter().find(|&&g| (g - raw_lx).abs() <= 1) {
                                raw_lx = gx.clamp(0, max_lx);
                            }
                            if let Some(&gy) = viewport.guides_y.iter().find(|&&g| (g - raw_ly).abs() <= 1) {
                                raw_ly = gy.clamp(0, max_ly);
                            }
                        }

                        let wrap_x = viewport.view_mode == CanvasViewMode::Frame
                            && viewport.tiled_preview.is_tiled_x();
                        let wrap_y = viewport.view_mode == CanvasViewMode::Frame
                            && viewport.tiled_preview.is_tiled_y();

                        let (lx, ly) = if tool_uses_brush_stroke(stroke.tool)
                            && !stroke.moving_selection
                        {
                            let unwrapped_raw = (
                                stroke.last_local.0 + wrapped_delta(stroke.last_local.0, raw_lx, fw, wrap_x),
                                stroke.last_local.1 + wrapped_delta(stroke.last_local.1, raw_ly, fh, wrap_y),
                            );
                            let (cx_local, cy_local) = apply_axis_constraint(
                                unwrapped_raw,
                                stroke.last_local,
                                shift_down,
                                &mut stroke.axis_constraint,
                            );
                            (
                                if wrap_x { cx_local.rem_euclid(fw) } else { cx_local.clamp(0, max_lx) },
                                if wrap_y { cy_local.rem_euclid(fh) } else { cy_local.clamp(0, max_ly) },
                            )
                        } else {
                            (raw_lx, raw_ly)
                        };

                        if (lx, ly) != stroke.last_local {
                            let dx = wrapped_delta(stroke.last_local.0, lx, fw, wrap_x) as f32;
                            let dy = wrapped_delta(stroke.last_local.1, ly, fh, wrap_y) as f32;
                            if dx != 0.0 || dy != 0.0 {
                                stroke.stroke_angle = dy.atan2(dx);
                            }
                            if stroke.moving_selection {
                                let total_dx = lx - stroke.start_local.0;
                                let total_dy = ly - stroke.start_local.1;
                                let (ox, oy) = project.metadata.frame_origin(stroke.frame_index);
                                let fw = project.metadata.frame_width.max(1);
                                let fh = project.metadata.frame_height.max(1);
                                let iw = fw as i32;
                                let ih = fh as i32;

                                // Restore frame background from lifted base_atlas
                                let max_x = fw
                                    .min(project.atlas_rgba.width().saturating_sub(ox))
                                    .min(stroke.base_atlas.width().saturating_sub(ox));
                                let max_y = fh
                                    .min(project.atlas_rgba.height().saturating_sub(oy))
                                    .min(stroke.base_atlas.height().saturating_sub(oy));
                                for y in 0..max_y {
                                    for x in 0..max_x {
                                        let ax = ox + x;
                                        let ay = oy + y;
                                        project
                                            .atlas_rgba
                                            .put_pixel(ax, ay, *stroke.base_atlas.get_pixel(ax, ay));
                                    }
                                }

                                // Stamp floating pixels at translated offset
                                for &((px, py), p) in &stroke.floating_pixels {
                                    if p[3] == 0 {
                                        continue;
                                    }
                                    let nx = if tools.wrap_around {
                                        (px + total_dx).rem_euclid(iw)
                                    } else {
                                        px + total_dx
                                    };
                                    let ny = if tools.wrap_around {
                                        (py + total_dy).rem_euclid(ih)
                                    } else {
                                        py + total_dy
                                    };
                                    if nx >= 0 && nx < iw && ny >= 0 && ny < ih {
                                        let ax = ox + nx as u32;
                                        let ay = oy + ny as u32;
                                        if ax < project.atlas_rgba.width()
                                            && ay < project.atlas_rgba.height()
                                        {
                                            project.atlas_rgba.put_pixel(ax, ay, p);
                                        }
                                    }
                                }

                                let mut new_sel = stroke.base_selection.clone();
                                new_sel.translate(total_dx, total_dy, fw, fh, tools.wrap_around);
                                self.selection = new_sel;
                                project.canvas_dirty = true;
                                project.has_unsaved_changes = true;
                                stroke.last_local = (lx, ly);
                            } else {
                                match stroke.tool {
                                    ToolKind::Pencil
                                    | ToolKind::Eraser
                                    | ToolKind::DitherBrush
                                    | ToolKind::Shading
                                    | ToolKind::Spray
                                    | ToolKind::Smudge
                                    | ToolKind::Scatter => {
                                        let seg = wrapped_bresenham_segment(
                                            stroke.last_local,
                                            (lx, ly),
                                            fw,
                                            fh,
                                            wrap_x,
                                            wrap_y,
                                        );
                                        let base_brush_size =
                                            stroke.tool.effective_brush_size(tools.brush_size);
                                        let eff_size_val = if tools.pressure_size {
                                            ((base_brush_size as f32) * pressure)
                                                .round()
                                                .max(1.0)
                                                as u32
                                        } else {
                                            base_brush_size
                                        };
                                        let eff_alpha = if tools.pressure_opacity {
                                            pressure.clamp(0.1, 1.0)
                                        } else {
                                            1.0
                                        };
                                        let use_pixel_perfect = stroke.pp_active
                                            && !wrap_x
                                            && !wrap_y
                                            && tools.is_pixel_perfect_for(stroke.tool)
                                            && eff_size_val == 1
                                            && !(stroke.tool == ToolKind::Pencil
                                                && tools.custom_brush.is_some())
                                            && !tools.pressure_opacity
                                            && matches!(
                                                stroke.tool,
                                                ToolKind::Pencil | ToolKind::Eraser
                                            );

                                        if use_pixel_perfect {
                                            for pt in seg.into_iter().skip(1) {
                                                Self::apply_pixel_perfect_step(
                                                    &mut project.atlas_rgba,
                                                    &project.metadata,
                                                    &self.selection,
                                                    viewport,
                                                    tools,
                                                    stroke.tool,
                                                    btn,
                                                    stroke.frame_index,
                                                    pt,
                                                    &mut stroke.pp_filtered,
                                                    &mut stroke.pp_saved_pixels,
                                                    &mut stroke.pp_paint_counts,
                                                );
                                            }
                                        } else {
                                            stroke.pp_active = false;
                                            for pt in seg.into_iter().skip(1) {
                                                stroke.step_count = stroke.step_count.wrapping_add(1);
                                                let dyn_params = StampDynamics {
                                                    stroke_angle: stroke.stroke_angle,
                                                    eff_brush_size: Some(eff_size_val),
                                                    alpha_scale: eff_alpha,
                                                    step_seed: step_base.wrapping_add(stroke.step_count),
                                                };
                                                Self::apply_point_stamp_dynamic(
                                                    &mut project.atlas_rgba,
                                                    &project.metadata,
                                                    &self.selection,
                                                    viewport,
                                                    tools,
                                                    stroke.tool,
                                                    btn,
                                                    stroke.frame_index,
                                                    pt,
                                                    dyn_params,
                                                    Some(&mut stroke.smudge_carry),
                                                    Some(&mut stroke.shaded_pixels),
                                                );
                                            }
                                        }
                                        if tools.batch_mode {
                                            project.canvas_dirty = true;
                                            project.partial_dirty_frame = None;
                                        } else {
                                            project.mark_frame_dirty(stroke.frame_index);
                                        }
                                        project.has_unsaved_changes = true;
                                    }
                                    ToolKind::RectSelect => {
                                        let current_mode =
                                            if stroke.button == PointerButton::Secondary {
                                                SelectionMode::Subtract
                                            } else if ctrl_down && shift_down {
                                                SelectionMode::Intersect
                                            } else if alt_down && shift_down {
                                                SelectionMode::Subtract
                                            } else if shift_down {
                                                SelectionMode::Add
                                            } else {
                                                tools.selection_mode
                                            };
                                        if current_mode == SelectionMode::Intersect {
                                            self.selection = stroke.base_selection.clone();
                                            let mut cand = SelectionMask::default();
                                            cand.set_rect(
                                                stroke.start_local,
                                                (lx, ly),
                                                project.metadata.frame_width,
                                                project.metadata.frame_height,
                                            );
                                            self.intersect_candidate = Some(cand);
                                        } else if current_mode == SelectionMode::Replace {
                                            self.intersect_candidate = None;
                                            self.selection.set_rect(
                                                stroke.start_local,
                                                (lx, ly),
                                                project.metadata.frame_width,
                                                project.metadata.frame_height,
                                            );
                                        } else {
                                            self.intersect_candidate = None;
                                            let mut updated = stroke.base_selection.clone();
                                            updated.modify_rect(
                                                stroke.start_local,
                                                (lx, ly),
                                                project.metadata.frame_width,
                                                project.metadata.frame_height,
                                                current_mode,
                                            );
                                            self.selection = updated;
                                        }
                                    }
                                    ToolKind::Lasso => {
                                        if stroke.raw_points.last() != Some(&(lx, ly)) {
                                            stroke.raw_points.push((lx, ly));
                                            if stroke.raw_points.len() >= 3 {
                                                let current_mode =
                                                    if stroke.button == PointerButton::Secondary {
                                                        SelectionMode::Subtract
                                                    } else if ctrl_down && shift_down {
                                                        SelectionMode::Intersect
                                                    } else if alt_down && shift_down {
                                                        SelectionMode::Subtract
                                                    } else if shift_down {
                                                        SelectionMode::Add
                                                    } else {
                                                        tools.selection_mode
                                                    };
                                                if current_mode == SelectionMode::Intersect {
                                                    self.selection = stroke.base_selection.clone();
                                                    let mut cand = SelectionMask::default();
                                                    cand.set_polygon(
                                                        &stroke.raw_points,
                                                        project.metadata.frame_width,
                                                        project.metadata.frame_height,
                                                    );
                                                    self.intersect_candidate = Some(cand);
                                                } else if current_mode == SelectionMode::Replace {
                                                    self.intersect_candidate = None;
                                                    self.selection.set_polygon(
                                                        &stroke.raw_points,
                                                        project.metadata.frame_width,
                                                        project.metadata.frame_height,
                                                    );
                                                } else {
                                                    self.intersect_candidate = None;
                                                    let mut updated = stroke.base_selection.clone();
                                                    updated.modify_polygon(
                                                        &stroke.raw_points,
                                                        project.metadata.frame_width,
                                                        project.metadata.frame_height,
                                                        current_mode,
                                                    );
                                                    self.selection = updated;
                                                }
                                            }
                                        }
                                    }
                                    ToolKind::PivotPoint => {
                                        if let Some(ap_idx) = self.active_pivot_target {
                                            if ap_idx < project.metadata.pivot.action_points.len() {
                                                project.set_frame_action_point(
                                                    stroke.frame_index,
                                                    ap_idx,
                                                    lx,
                                                    ly,
                                                );
                                            } else {
                                                project.metadata.pivot.origin_x = lx;
                                                project.metadata.pivot.origin_y = ly;
                                                project.has_unsaved_changes = true;
                                            }
                                        } else {
                                            project.metadata.pivot.origin_x = lx;
                                            project.metadata.pivot.origin_y = ly;
                                            project.has_unsaved_changes = true;
                                        }
                                    }
                                    ToolKind::Eyedropper => {
                                        Self::sample_eyedropper(
                                            project,
                                            tools,
                                            stroke.frame_index,
                                            lx,
                                            ly,
                                            stroke.button,
                                        );
                                    }
                                    _ => {}
                                }
                                stroke.last_local = (lx, ly);
                            }
                        }
                    }
                }
            } else if let Some(finished) = self.active_stroke.take() {
                self.stabilized_pos = None;
                self.last_touch_force = None;
                self.intersect_candidate = None;
                if finished.moving_selection {
                    // Selection movement finished
                } else if finished.tool == ToolKind::RectSelect {
                    let finished_mode = if finished.button == PointerButton::Secondary {
                        SelectionMode::Subtract
                    } else if ctrl_down && shift_down {
                        SelectionMode::Intersect
                    } else if alt_down && shift_down {
                        SelectionMode::Subtract
                    } else if shift_down {
                        SelectionMode::Add
                    } else {
                        tools.selection_mode
                    };

                    if finished.start_local == finished.last_local {
                        if finished_mode == SelectionMode::Replace {
                            self.selection.clear();
                        } else {
                            self.selection = finished.base_selection;
                        }
                    } else {
                        let mut final_sel = finished.base_selection;
                        final_sel.modify_rect(
                            finished.start_local,
                            finished.last_local,
                            project.metadata.frame_width,
                            project.metadata.frame_height,
                            finished_mode,
                        );
                        self.selection = final_sel;
                    }
                } else if finished.tool == ToolKind::Lasso {
                    let finished_mode = if finished.button == PointerButton::Secondary {
                        SelectionMode::Subtract
                    } else if ctrl_down && shift_down {
                        SelectionMode::Intersect
                    } else if alt_down && shift_down {
                        SelectionMode::Subtract
                    } else if shift_down {
                        SelectionMode::Add
                    } else {
                        tools.selection_mode
                    };

                    if finished.raw_points.len() <= 2 {
                        if finished_mode == SelectionMode::Replace {
                            self.selection.clear();
                        } else {
                            self.selection = finished.base_selection;
                        }
                    } else {
                        let mut final_sel = finished.base_selection;
                        final_sel.modify_polygon(
                            &finished.raw_points,
                            project.metadata.frame_width,
                            project.metadata.frame_height,
                            finished_mode,
                        );
                        self.selection = final_sel;
                    }
                } else if matches!(
                    finished.tool,
                    ToolKind::Line | ToolKind::Rectangle | ToolKind::Ellipse
                ) {
                    history.push(project.current_snapshot());
                    let base_pts = match finished.tool {
                        ToolKind::Line => {
                            rasterize_line(finished.start_local, finished.last_local, shift_down)
                        }
                        ToolKind::Rectangle => rasterize_rectangle(
                            finished.start_local,
                            finished.last_local,
                            tools.filled_shape,
                            shift_down,
                        ),
                        ToolKind::Ellipse => rasterize_ellipse(
                            finished.start_local,
                            finished.last_local,
                            tools.filled_shape,
                            shift_down,
                        ),
                        _ => Vec::new(),
                    };
                    for pt in base_pts {
                        Self::apply_point_stamp(
                            &mut project.atlas_rgba,
                            &project.metadata,
                            &self.selection,
                            viewport,
                            tools,
                            finished.tool,
                            finished.button,
                            finished.frame_index,
                            pt,
                        );
                    }
                    project.canvas_dirty = true;
                    project.has_unsaved_changes = true;
                } else if finished.tool == ToolKind::Gradient {
                    history.push(project.current_snapshot());
                    let (c1, c2) = if finished.button == PointerButton::Secondary {
                        (tools.bg_color, tools.fg_color)
                    } else {
                        (tools.fg_color, tools.bg_color)
                    };
                    let (fw, fh) = (project.metadata.frame_width, project.metadata.frame_height);
                    let (ox, oy) = project.metadata.frame_origin(finished.frame_index);
                    let end_pt = crate::tools::shapes::snap_line_endpoint(
                        finished.start_local,
                        finished.last_local,
                        shift_down,
                    );
                    crate::tools::fill::apply_gradient_in_region(
                        &mut project.atlas_rgba,
                        ox,
                        oy,
                        fw,
                        fh,
                        finished.start_local,
                        end_pt,
                        c1,
                        c2,
                        tools.gradient_kind,
                        tools.gradient_dither,
                        if self.selection.is_empty() {
                            None
                        } else {
                            Some(&self.selection.pixels)
                        },
                        tools.lock_alpha,
                    );
                    project.canvas_dirty = true;
                    project.has_unsaved_changes = true;
                }
            }
        }

        // Upload textures if modified
        let _ = self.ensure_texture(&ctx, project);

        let painter = ui.painter().with_clip_rect(avail_rect);
        painter.rect_filled(avail_rect, 0.0, ui.visuals().extreme_bg_color);

        let background_target =
            if viewport.view_mode == CanvasViewMode::Frame && viewport.tiled_preview.is_any() {
                let mult_x = if viewport.tiled_preview.is_tiled_x() { 3.0 } else { 1.0 };
                let mult_y = if viewport.tiled_preview.is_tiled_y() { 3.0 } else { 1.0 };
                Rect::from_center_size(
                    canvas_rect.center(),
                    Vec2::new(canvas_rect.width() * mult_x, canvas_rect.height() * mult_y),
                )
            } else {
                canvas_rect
            };

        // Layer 1: Checkerboard / Solid Background
        draw_canvas_background(&painter, avail_rect, background_target, viewport);

        let active_frame_rect = match viewport.view_mode {
            CanvasViewMode::Frame => canvas_rect,
            CanvasViewMode::Atlas => {
                let (ox, oy) = project.metadata.frame_origin(project.active_frame);
                let fw_px = project.metadata.frame_width as f32 * viewport.zoom;
                let min_x = if viewport.flip_view_h {
                    canvas_rect.max.x - ox as f32 * viewport.zoom - fw_px
                } else {
                    canvas_rect.min.x + ox as f32 * viewport.zoom
                };
                let min = Pos2::new(min_x, canvas_rect.min.y + oy as f32 * viewport.zoom);
                let size = Vec2::new(
                    fw_px,
                    project.metadata.frame_height as f32 * viewport.zoom,
                );
                Rect::from_min_size(min, size)
            }
        };

        // Layer 2: High-Res Sketch Underlay (if visible and set to Underlay)
        if project.metadata.sketch.visible
            && project.metadata.sketch.layer_mode == SketchLayerMode::Underlay
        {
            self.draw_sketch_mesh(
                &painter,
                active_frame_rect,
                project,
                viewport.zoom,
                viewport.flip_view_h,
                None,
            );
        }

        // Layer 3: Multi-Frame Onion Skinning
        self.draw_onion_skin_layers(&painter, active_frame_rect, project, viewport.flip_view_h);

        // Layer 4 & 5: Tiled Preview + Active Frame / Full Atlas Pixel Layer
        if let Some(tex) = &self.atlas_texture {
            match viewport.view_mode {
                CanvasViewMode::Frame => {
                    let uv = Self::flip_uv_x(
                        Self::frame_uv(project, project.active_frame),
                        viewport.flip_view_h,
                    );

                    if viewport.tiled_preview.is_any() {
                        let size = canvas_rect.size();
                        let rx = if viewport.tiled_preview.is_tiled_x() { -1..=1 } else { 0..=0 };
                        let ry = if viewport.tiled_preview.is_tiled_y() { -1..=1 } else { 0..=0 };
                        for dy in ry {
                            for dx in rx.clone() {
                                if dx == 0 && dy == 0 {
                                    continue;
                                }
                                let offset = Vec2::new(dx as f32 * size.x, dy as f32 * size.y);
                                let tile_rect = canvas_rect.translate(offset);
                                painter.image(
                                    tex.id(),
                                    tile_rect,
                                    uv,
                                    Color32::from_rgba_unmultiplied(255, 255, 255, 190),
                                );
                            }
                        }
                    }

                    painter.image(tex.id(), canvas_rect, uv, Color32::WHITE);
                }
                CanvasViewMode::Atlas => {
                    let full_uv = Self::flip_uv_x(
                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                        viewport.flip_view_h,
                    );
                    painter.image(tex.id(), canvas_rect, full_uv, Color32::WHITE);
                }
            }
        }

        // Layer 6: High-Res Sketch Overlay (if visible and set to Overlay)
        if project.metadata.sketch.visible
            && project.metadata.sketch.layer_mode == SketchLayerMode::Overlay
        {
            self.draw_sketch_mesh(
                &painter,
                active_frame_rect,
                project,
                viewport.zoom,
                viewport.flip_view_h,
                None,
            );
        }

        // Layer 6b: Spacebar Quick Peek (PreviousFrame / SketchOverlay / Both)
        if quick_peek_active {
            let mode = project.metadata.onion_skin.quick_peek_mode;
            if matches!(mode, QuickPeekMode::PreviousFrame | QuickPeekMode::Both)
                && project.metadata.frame_count > 1
            {
                if let Some(tex) = &self.atlas_texture {
                    let prev_idx = if project.active_frame > 0 {
                        project.active_frame - 1
                    } else {
                        (project.metadata.frame_count as usize).saturating_sub(1)
                    };
                    let uv = Self::flip_uv_x(Self::frame_uv(project, prev_idx), viewport.flip_view_h);
                    let peek_alpha = if mode == QuickPeekMode::Both {
                        170
                    } else {
                        215
                    };
                    painter.image(
                        tex.id(),
                        active_frame_rect,
                        uv,
                        Color32::from_rgba_unmultiplied(255, 255, 255, peek_alpha),
                    );
                }
            }

            if matches!(mode, QuickPeekMode::SketchOverlay | QuickPeekMode::Both) {
                let peek_opacity = if mode == QuickPeekMode::Both {
                    0.70
                } else {
                    0.85
                };
                self.draw_sketch_mesh(
                    &painter,
                    active_frame_rect,
                    project,
                    viewport.zoom,
                    viewport.flip_view_h,
                    Some(peek_opacity),
                );
            }
        }

        // Compute shape preview pixels if dragging a Line / Curve / Rectangle / Ellipse
        let (preview_pixels, preview_color) = if let Some(stroke) = &self.active_stroke {
            if matches!(
                stroke.tool,
                ToolKind::Line | ToolKind::Rectangle | ToolKind::Ellipse
            ) {
                let pts = Self::compute_shape_preview_points(
                    &project.metadata,
                    viewport,
                    tools,
                    stroke.tool,
                    stroke.start_local,
                    stroke.last_local,
                    shift_down,
                );
                let col = if stroke.button == PointerButton::Secondary {
                    tools.bg_color
                } else {
                    tools.fg_color
                };
                (pts, col)
            } else {
                (Vec::new(), tools.fg_color)
            }
        } else if let Some(curve) = &self.curve_state {
            let (raw_pts, btn) = match curve {
                CurveState::WaitingForEnd { p0, button, .. } => {
                    let p2 = viewport.hover_pixel.unwrap_or(*p0);
                    (rasterize_line(*p0, p2, shift_down), *button)
                }
                CurveState::WaitingForControl { p0, p2, button, .. } => {
                    let p1 = viewport.hover_pixel.unwrap_or(*p2);
                    (rasterize_quadratic_bezier(*p0, p1, *p2), *button)
                }
            };
            let brush_size = ToolKind::Curve.effective_brush_size(tools.brush_size);
            let base_pts = if tools.pixel_perfect && brush_size == 1 {
                filter_pixel_perfect(&raw_pts)
            } else {
                raw_pts
            };
            let fw = project.metadata.frame_width.max(1);
            let fh = project.metadata.frame_height.max(1);
            let mut expanded = Vec::new();
            for pt in base_pts {
                let stamp = expand_stamp_points(
                    pt,
                    brush_size,
                    tools.symmetry,
                    viewport.symmetry_norm_x,
                    viewport.symmetry_norm_y,
                    fw,
                    fh,
                );
                for (lx, ly) in stamp {
                    if lx >= 0 && ly >= 0 && (lx as u32) < fw && (ly as u32) < fh {
                        expanded.push((lx, ly));
                    }
                }
            }
            let col = if btn == PointerButton::Secondary {
                tools.bg_color
            } else {
                tools.fg_color
            };
            (expanded, col)
        } else {
            (Vec::new(), tools.fg_color)
        };

        let cursor_frame_rect = if viewport.view_mode == CanvasViewMode::Atlas
            && self.active_stroke.is_none()
            && self.curve_state.is_none()
        {
            if let Some((f_idx, _, _)) = hover_resolved {
                let (ox, oy) = project.metadata.frame_origin(f_idx);
                let fw_px = project.metadata.frame_width as f32 * viewport.zoom;
                let min_x = if viewport.flip_view_h {
                    canvas_rect.max.x - ox as f32 * viewport.zoom - fw_px
                } else {
                    canvas_rect.min.x + ox as f32 * viewport.zoom
                };
                let min = Pos2::new(min_x, canvas_rect.min.y + oy as f32 * viewport.zoom);
                let size = Vec2::new(
                    fw_px,
                    project.metadata.frame_height as f32 * viewport.zoom,
                );
                Rect::from_min_size(min, size)
            } else {
                active_frame_rect
            }
        } else {
            active_frame_rect
        };

        let (hover_for_cursor, cursor_brush_size) = if alt_down {
            (viewport.hover_pixel, 1)
        } else if tools.active_tool == ToolKind::Pencil && tools.custom_brush.is_some() {
            if let Some(custom) = &tools.custom_brush {
                if let Some((hx, hy)) = viewport.hover_pixel {
                    let off_x = hx - (custom.width as i32 / 2);
                    let off_y = hy - (custom.height as i32 / 2);
                    for &((rx, ry), color) in &custom.pixels {
                        if color[3] == 0 {
                            continue;
                        }
                        let px = off_x + rx;
                        let py = off_y + ry;
                        let min_x = if viewport.flip_view_h {
                            cursor_frame_rect.max.x - (px + 1) as f32 * viewport.zoom
                        } else {
                            cursor_frame_rect.min.x + px as f32 * viewport.zoom
                        };
                        let min = egui::Pos2::new(
                            min_x,
                            cursor_frame_rect.min.y + py as f32 * viewport.zoom,
                        );
                        let cell = egui::Rect::from_min_size(min, egui::Vec2::splat(viewport.zoom));
                        let alpha = (color[3] as f32 * 0.7) as u8;
                        painter.rect_filled(
                            cell,
                            0.0,
                            egui::Color32::from_rgba_unmultiplied(color[0], color[1], color[2], alpha),
                        );
                    }
                    let box_x = if viewport.flip_view_h {
                        cursor_frame_rect.max.x - (off_x as f32 + custom.width as f32) * viewport.zoom
                    } else {
                        cursor_frame_rect.min.x + off_x as f32 * viewport.zoom
                    };
                    let min_box = egui::Pos2::new(
                        box_x,
                        cursor_frame_rect.min.y + off_y as f32 * viewport.zoom,
                    );
                    let brush_box = egui::Rect::from_min_size(
                        min_box,
                        egui::vec2(
                            custom.width as f32 * viewport.zoom,
                            custom.height as f32 * viewport.zoom,
                        ),
                    );
                    painter.rect_stroke(
                        brush_box,
                        0.0,
                        egui::Stroke::new(
                            1.0,
                            egui::Color32::from_rgba_unmultiplied(200, 220, 255, 180),
                        ),
                        egui::StrokeKind::Outside,
                    );
                }
            }
            (None, 1)
        } else {
            let hover_pos = if let Some(stroke) = &self.active_stroke {
                if stroke.axis_constraint.is_some() {
                    Some(stroke.last_local)
                } else {
                    viewport.hover_pixel
                }
            } else {
                viewport.hover_pixel
            };
            (hover_pos, tools.effective_brush_size())
        };

        draw_preview_pixels_and_cursor(
            &painter,
            cursor_frame_rect,
            &preview_pixels,
            preview_color,
            hover_for_cursor,
            cursor_brush_size,
            viewport.zoom,
            viewport.flip_view_h,
        );

        if viewport.show_pixel_grid {
            draw_pixel_grid(
                &painter,
                avail_rect,
                canvas_rect,
                content_w,
                content_h,
                viewport.zoom,
            );
        }

        if viewport.show_frame_grid {
            draw_frame_boundary_grid(
                &painter,
                canvas_rect,
                &project.metadata,
                project.active_frame,
                viewport.view_mode,
                viewport.zoom,
                viewport.flip_view_h,
            );
        }

        draw_selection_overlay(
            &painter,
            active_frame_rect,
            &self.selection,
            self.intersect_candidate.as_ref(),
            viewport.zoom,
            viewport.flip_view_h,
        );

        // Curve 3-click handle markers
        if let Some(curve) = &self.curve_state {
            match curve {
                CurveState::WaitingForEnd { p0, .. } => {
                    let s0 = Pos2::new(
                        map_pixel_x(active_frame_rect, p0.0 as f32 + 0.5, viewport.zoom, viewport.flip_view_h),
                        active_frame_rect.min.y + (p0.1 as f32 + 0.5) * viewport.zoom,
                    );
                    painter.circle_filled(s0, 4.0, Color32::WHITE);
                    painter.circle_stroke(
                        s0,
                        4.0,
                        egui::Stroke::new(1.5, Color32::from_rgb(60, 170, 255)),
                    );
                }
                CurveState::WaitingForControl { p0, p2, .. } => {
                    let p1 = viewport.hover_pixel.unwrap_or(*p2);
                    let s0 = Pos2::new(
                        map_pixel_x(active_frame_rect, p0.0 as f32 + 0.5, viewport.zoom, viewport.flip_view_h),
                        active_frame_rect.min.y + (p0.1 as f32 + 0.5) * viewport.zoom,
                    );
                    let s1 = Pos2::new(
                        map_pixel_x(active_frame_rect, p1.0 as f32 + 0.5, viewport.zoom, viewport.flip_view_h),
                        active_frame_rect.min.y + (p1.1 as f32 + 0.5) * viewport.zoom,
                    );
                    let s2 = Pos2::new(
                        map_pixel_x(active_frame_rect, p2.0 as f32 + 0.5, viewport.zoom, viewport.flip_view_h),
                        active_frame_rect.min.y + (p2.1 as f32 + 0.5) * viewport.zoom,
                    );
                    painter.line_segment(
                        [s0, s1],
                        egui::Stroke::new(
                            1.0,
                            Color32::from_rgba_unmultiplied(120, 200, 255, 130),
                        ),
                    );
                    painter.line_segment(
                        [s2, s1],
                        egui::Stroke::new(
                            1.0,
                            Color32::from_rgba_unmultiplied(120, 200, 255, 130),
                        ),
                    );
                    painter.circle_filled(s0, 4.0, Color32::WHITE);
                    painter.circle_stroke(
                        s0,
                        4.0,
                        egui::Stroke::new(1.5, Color32::from_rgb(60, 170, 255)),
                    );
                    painter.circle_filled(s2, 4.0, Color32::WHITE);
                    painter.circle_stroke(
                        s2,
                        4.0,
                        egui::Stroke::new(1.5, Color32::from_rgb(60, 170, 255)),
                    );
                    painter.circle_filled(s1, 3.5, Color32::from_rgb(255, 190, 60));
                }
            }
        }

        // Gradient vector live preview guide
        if let Some(stroke) = &self.active_stroke {
            if stroke.tool == ToolKind::Gradient {
                let end_pt = crate::tools::shapes::snap_line_endpoint(
                    stroke.start_local,
                    stroke.last_local,
                    shift_down,
                );
                let p0 = Pos2::new(
                    map_pixel_x(active_frame_rect, stroke.start_local.0 as f32 + 0.5, viewport.zoom, viewport.flip_view_h),
                    active_frame_rect.min.y + (stroke.start_local.1 as f32 + 0.5) * viewport.zoom,
                );
                let p1 = Pos2::new(
                    map_pixel_x(active_frame_rect, end_pt.0 as f32 + 0.5, viewport.zoom, viewport.flip_view_h),
                    active_frame_rect.min.y + (end_pt.1 as f32 + 0.5) * viewport.zoom,
                );
                painter.line_segment([p0, p1], egui::Stroke::new(2.5, egui::Color32::from_black_alpha(180)));
                painter.line_segment([p0, p1], egui::Stroke::new(1.5, egui::Color32::from_rgb(60, 170, 255)));

                painter.circle_filled(p0, 4.5, egui::Color32::WHITE);
                painter.circle_stroke(p0, 4.5, egui::Stroke::new(1.5, egui::Color32::from_rgb(60, 170, 255)));

                painter.circle_filled(p1, 4.5, egui::Color32::from_rgb(255, 90, 90));
                painter.circle_stroke(p1, 4.5, egui::Stroke::new(1.5, egui::Color32::WHITE));
            }
        }
        draw_symmetry_axes(
            &painter,
            active_frame_rect,
            tools.symmetry,
            viewport.symmetry_norm_x,
            viewport.symmetry_norm_y,
            viewport.flip_view_h,
        );
        draw_pivot_gizmos(
            &painter,
            active_frame_rect,
            &project.metadata,
            project.active_frame,
            viewport.zoom,
            viewport.flip_view_h,
        );
        if viewport.show_guides {
            draw_guides(
                &painter,
                avail_rect,
                active_frame_rect,
                (&viewport.guides_x, &viewport.guides_y, self.selected_guide),
                viewport.zoom,
                viewport.flip_view_h,
            );
        }
        if viewport.show_rulers {
            draw_rulers(
                &painter,
                avail_rect,
                active_frame_rect,
                (project.metadata.frame_width, project.metadata.frame_height),
                (&viewport.guides_x, &viewport.guides_y, self.selected_guide),
                viewport.zoom,
                viewport.flip_view_h,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::metadata::ProjectMetadata;
    use crate::tools::selection::SelectionMask;
    use image::RgbaImage;

    #[test]
    fn test_eraser_right_click_color_replace() {
        let mut atlas = RgbaImage::new(4, 4);
        let red = [255, 0, 0, 255];
        let blue = [0, 0, 255, 255];
        let green = [0, 255, 0, 255];

        // Fill (0, 0) with red, (1, 0) with blue
        atlas.put_pixel(0, 0, image::Rgba(red));
        atlas.put_pixel(1, 0, image::Rgba(blue));

        let meta = ProjectMetadata::default();
        let selection = SelectionMask::default();
        let viewport = ViewportState::default();
        let tools = ToolSettings {
            fg_color: red,
            bg_color: green,
            ..Default::default()
        };

        // Apply Eraser with Secondary button at (0, 0) -> should change red to green
        CanvasRenderer::apply_point_stamp(
            &mut atlas,
            &meta,
            &selection,
            &viewport,
            &tools,
            ToolKind::Eraser,
            PointerButton::Secondary,
            0,
            (0, 0),
        );
        assert_eq!(atlas.get_pixel(0, 0).0, green);

        // Apply Eraser with Secondary button at (1, 0) (blue) -> should NOT change because it does not match fg_color
        CanvasRenderer::apply_point_stamp(
            &mut atlas,
            &meta,
            &selection,
            &viewport,
            &tools,
            ToolKind::Eraser,
            PointerButton::Secondary,
            0,
            (1, 0),
        );
        assert_eq!(atlas.get_pixel(1, 0).0, blue);

        // Apply Eraser with Primary button at (1, 0) -> should clear to transparent
        CanvasRenderer::apply_point_stamp(
            &mut atlas,
            &meta,
            &selection,
            &viewport,
            &tools,
            ToolKind::Eraser,
            PointerButton::Primary,
            0,
            (1, 0),
        );
        assert_eq!(atlas.get_pixel(1, 0).0, [0, 0, 0, 0]);
    }

    #[test]
    fn test_axis_constraint_unconstrained_when_shift_not_held() {
        let mut constraint = None;
        let pt = apply_axis_constraint((15, 25), (10, 10), false, &mut constraint);
        assert_eq!(pt, (15, 25));
        assert!(constraint.is_none());
    }

    #[test]
    fn test_axis_constraint_locks_horizontal_and_blocks_vertical_deviation() {
        let mut constraint = None;
        // Shift held, mouse moves horizontally (dx=5, dy=1)
        let pt1 = apply_axis_constraint((15, 11), (10, 10), true, &mut constraint);
        assert_eq!(pt1, (15, 10)); // y locked to anchor 10
        assert_eq!(constraint.unwrap().axis, Some(AxisLock::Horizontal));

        // Further movement with large vertical offset remains strictly locked to y=10
        let pt2 = apply_axis_constraint((25, 45), (15, 10), true, &mut constraint);
        assert_eq!(pt2, (25, 10));

        // Backwards movement along x still stays on y=10
        let pt3 = apply_axis_constraint((5, 99), (25, 10), true, &mut constraint);
        assert_eq!(pt3, (5, 10));
    }

    #[test]
    fn test_axis_constraint_locks_vertical_and_blocks_horizontal_deviation() {
        let mut constraint = None;
        // Shift held, mouse moves vertically (dx=1, dy=12)
        let pt1 = apply_axis_constraint((11, 22), (10, 10), true, &mut constraint);
        assert_eq!(pt1, (10, 22)); // x locked to anchor 10
        assert_eq!(constraint.unwrap().axis, Some(AxisLock::Vertical));

        // Further movement with large horizontal deviation remains locked to x=10
        let pt2 = apply_axis_constraint((80, 40), (10, 22), true, &mut constraint);
        assert_eq!(pt2, (10, 40));
    }

    #[test]
    fn test_axis_constraint_release_and_reanchor() {
        let mut constraint = None;
        // 1. Lock horizontal from (10, 10)
        let _ = apply_axis_constraint((18, 12), (10, 10), true, &mut constraint);
        assert_eq!(constraint.unwrap().axis, Some(AxisLock::Horizontal));

        // 2. Release Shift -> state cleared
        let pt_free = apply_axis_constraint((30, 40), (18, 10), false, &mut constraint);
        assert_eq!(pt_free, (30, 40));
        assert!(constraint.is_none());

        // 3. Re-engage Shift at new location (30, 40)
        let pt_reanchor = apply_axis_constraint((31, 55), (30, 40), true, &mut constraint);
        assert_eq!(pt_reanchor, (30, 55)); // Locks vertically from new anchor
        assert_eq!(constraint.unwrap().axis, Some(AxisLock::Vertical));
    }

    #[test]
    fn test_spray_smudge_scatter_and_stamp_rotation() {
        let meta = ProjectMetadata::default();
        let selection = SelectionMask::default();
        let viewport = ViewportState::default();

        // 1. Spray paints scattered droplets inside frame without panicking
        let mut spray_atlas = RgbaImage::new(meta.frame_width, meta.frame_height);
        let tools_spray = ToolSettings {
            fg_color: [255, 0, 0, 255],
            brush_size: 4,
            spray_density: 0.75,
            ..Default::default()
        };
        CanvasRenderer::apply_point_stamp_dynamic(
            &mut spray_atlas,
            &meta,
            &selection,
            &viewport,
            &tools_spray,
            ToolKind::Spray,
            PointerButton::Primary,
            0,
            (16, 16),
            StampDynamics {
                step_seed: 42,
                ..Default::default()
            },
            None,
            None,
        );
        let spray_painted = spray_atlas.pixels().filter(|p| p.0[3] > 0).count();
        assert!(spray_painted > 0);

        // 2. Scatter stamps a dab near center
        let mut scatter_atlas = RgbaImage::new(meta.frame_width, meta.frame_height);
        let tools_scatter = ToolSettings {
            fg_color: [0, 255, 0, 255],
            brush_size: 2,
            scatter_radius: 4,
            ..Default::default()
        };
        CanvasRenderer::apply_point_stamp_dynamic(
            &mut scatter_atlas,
            &meta,
            &selection,
            &viewport,
            &tools_scatter,
            ToolKind::Scatter,
            PointerButton::Primary,
            0,
            (16, 16),
            StampDynamics {
                step_seed: 99,
                ..Default::default()
            },
            None,
            None,
        );
        assert!(scatter_atlas.pixels().any(|p| p.0 == [0, 255, 0, 255]));

        // 3. Smudge pulls carry pixel color into neighboring pixel
        let mut smudge_atlas = RgbaImage::new(meta.frame_width, meta.frame_height);
        smudge_atlas.put_pixel(10, 10, Rgba([200, 100, 50, 255]));
        let tools_smudge = ToolSettings {
            brush_size: 1,
            smudge_strength: 0.8,
            ..Default::default()
        };
        let mut carry = Some([200, 100, 50, 255]);
        CanvasRenderer::apply_point_stamp_dynamic(
            &mut smudge_atlas,
            &meta,
            &selection,
            &viewport,
            &tools_smudge,
            ToolKind::Smudge,
            PointerButton::Primary,
            0,
            (11, 10),
            StampDynamics::default(),
            Some(&mut carry),
            None,
        );
        assert!(smudge_atlas.get_pixel(11, 10).0[0] > 100);

        // 4. Custom brush stamp rotation rotates (2, 1) around center (1, 1) by 90 deg -> (1, 2)
        let rotated = rotate_pixel_offset(2, 1, 1.0, 1.0, std::f32::consts::FRAC_PI_2);
        assert_eq!(rotated, (1, 2));
    }

    #[test]
    fn test_wrapped_bresenham_segment_crosses_seam_without_spanning_sprite() {
        let seg_h = wrapped_bresenham_segment((79, 10), (0, 10), 80, 64, true, false);
        assert_eq!(seg_h, vec![(79, 10), (0, 10)]);

        let seg_v = wrapped_bresenham_segment((10, 63), (10, 0), 80, 64, false, true);
        assert_eq!(seg_v, vec![(10, 63), (10, 0)]);
    }

    #[test]
    fn test_spray_does_not_wrap_when_tiled_preview_is_none() {
        let meta = ProjectMetadata {
            frame_width: 32,
            frame_height: 32,
            ..Default::default()
        };
        let selection = SelectionMask::default();
        let viewport = ViewportState::default(); // tiled_preview == TiledPreviewMode::None
        let mut atlas = RgbaImage::new(32, 32);
        let tools = ToolSettings {
            fg_color: [255, 0, 0, 255],
            brush_size: 4,
            spray_density: 1.0,
            scatter_radius: 4,
            wrap_around: true,
            ..Default::default()
        };
        CanvasRenderer::apply_point_stamp_dynamic(
            &mut atlas,
            &meta,
            &selection,
            &viewport,
            &tools,
            ToolKind::Spray,
            PointerButton::Primary,
            0,
            (0, 16),
            StampDynamics {
                step_seed: 7,
                ..Default::default()
            },
            None,
            None,
        );
        for x in 20..32 {
            for y in 0..32 {
                assert_eq!(atlas.get_pixel(x, y).0[3], 0);
            }
        }
    }

    #[test]
    fn test_smudge_premultiplied_lerp_no_dark_halo_and_uniform_dab() {
        let blended = lerp_rgba([255, 100, 0, 255], [0, 0, 0, 0], 0.5);
        assert_eq!(blended[0], 255);
        assert_eq!(blended[1], 100);
        assert_eq!(blended[2], 0);
        assert!((blended[3] as i32 - 128).abs() <= 1);

        let meta = ProjectMetadata::new_config("smudge".to_string(), 16, 16, 1, 1, None);
        let selection = SelectionMask::default();
        let viewport = ViewportState::default();
        let mut atlas = RgbaImage::new(16, 16);
        let tools = ToolSettings {
            brush_size: 4,
            smudge_strength: 0.8,
            ..Default::default()
        };
        let mut carry = Some([200, 100, 50, 255]);
        CanvasRenderer::apply_point_stamp_dynamic(
            &mut atlas,
            &meta,
            &selection,
            &viewport,
            &tools,
            ToolKind::Smudge,
            PointerButton::Primary,
            0,
            (8, 8),
            StampDynamics::default(),
            Some(&mut carry),
            None,
        );
        // Every pixel inside the 4px dab receives uniform carry blend instead of decaying to 0 across scanlines
        assert_eq!(atlas.get_pixel(8, 8).0, atlas.get_pixel(7, 8).0);
        assert!(atlas.get_pixel(7, 8).0[3] > 180);
    }

    #[test]
    fn test_incremental_pixel_perfect_matches_batch_and_self_crossing() {
        use crate::tools::stroke::filter_pixel_perfect;

        let meta = ProjectMetadata::new_config("pp".to_string(), 8, 8, 1, 1, None);
        let selection = SelectionMask::default();
        let viewport = ViewportState::default();
        let tools = ToolSettings {
            brush_size: 1,
            pixel_perfect: true,
            fg_color: [255, 40, 20, 255],
            ..Default::default()
        };
        let pts = vec![
            (1, 1),
            (2, 1), // L-corner with (2, 2)
            (2, 2),
            (3, 2), // L-corner with (3, 3)
            (3, 3),
            (2, 2), // Crosses back over (2, 2)
            (2, 1), // Crosses over reverted (2, 1)
            (1, 1), // Crosses back over (1, 1)
            (1, 2), // L-corner with (2, 2)? (2,1)->(1,1)->(1,2): yes!
            (2, 2),
        ];

        // Incremental stroke
        let mut inc_atlas = RgbaImage::from_pixel(8, 8, Rgba([10, 20, 30, 255]));
        let mut pp_filtered = Vec::new();
        let mut saved = HashMap::new();
        let mut counts = HashMap::new();
        for &pt in &pts {
            CanvasRenderer::apply_pixel_perfect_step(
                &mut inc_atlas,
                &meta,
                &selection,
                &viewport,
                &tools,
                ToolKind::Pencil,
                PointerButton::Primary,
                0,
                pt,
                &mut pp_filtered,
                &mut saved,
                &mut counts,
            );
        }

        // Batch stroke
        let batch_filtered = filter_pixel_perfect(&pts);
        assert_eq!(pp_filtered, batch_filtered);
        let mut batch_atlas = RgbaImage::from_pixel(8, 8, Rgba([10, 20, 30, 255]));
        for &pt in &batch_filtered {
            CanvasRenderer::apply_point_stamp(
                &mut batch_atlas,
                &meta,
                &selection,
                &viewport,
                &tools,
                ToolKind::Pencil,
                PointerButton::Primary,
                0,
                pt,
            );
        }
        assert_eq!(inc_atlas.as_raw(), batch_atlas.as_raw());
    }

    #[test]
    fn test_shading_tool_shifts_pixel_once_per_stroke() {
        let mut meta = ProjectMetadata::new_config("shading".to_string(), 8, 8, 1, 1, None);
        let c0 = [20, 20, 20, 255];
        let c1 = [80, 80, 80, 255];
        let c2 = [160, 160, 160, 255];
        let c3 = [240, 240, 240, 255];
        meta.palette.colors = vec![c0, c1, c2, c3];

        let selection = SelectionMask::default();
        let viewport = ViewportState::default();
        let tools = ToolSettings {
            brush_size: 2,
            ..Default::default()
        };
        let mut atlas = RgbaImage::from_pixel(8, 8, Rgba(c3));

        // 1. Single Primary stroke crossing back and forth multiple times over (1, 1):
        // must shift (1, 1) by exactly one palette step (c3 -> c2), never all the way to c0.
        let mut stroke1_visited = HashSet::new();
        for &pt in &[(1, 1), (2, 1), (1, 1), (1, 2), (1, 1)] {
            CanvasRenderer::apply_point_stamp_dynamic(
                &mut atlas,
                &meta,
                &selection,
                &viewport,
                &tools,
                ToolKind::Shading,
                PointerButton::Primary,
                0,
                pt,
                StampDynamics::default(),
                None,
                Some(&mut stroke1_visited),
            );
        }
        assert_eq!(atlas.get_pixel(1, 1).0, c2);

        // 2. Starting a second Primary stroke shifts (1, 1) one more step (c2 -> c1).
        let mut stroke2_visited = HashSet::new();
        CanvasRenderer::apply_point_stamp_dynamic(
            &mut atlas,
            &meta,
            &selection,
            &viewport,
            &tools,
            ToolKind::Shading,
            PointerButton::Primary,
            0,
            (1, 1),
            StampDynamics::default(),
            None,
            Some(&mut stroke2_visited),
        );
        assert_eq!(atlas.get_pixel(1, 1).0, c1);

        // 3. A Secondary (right-click) stroke moving back and forth lightens by one step (c1 -> c2).
        let mut stroke3_visited = HashSet::new();
        for &pt in &[(1, 1), (2, 1), (1, 1)] {
            CanvasRenderer::apply_point_stamp_dynamic(
                &mut atlas,
                &meta,
                &selection,
                &viewport,
                &tools,
                ToolKind::Shading,
                PointerButton::Secondary,
                0,
                pt,
                StampDynamics::default(),
                None,
                Some(&mut stroke3_visited),
            );
        }
        assert_eq!(atlas.get_pixel(1, 1).0, c2);
    }
}
