use crate::canvas::viewport::{BackgroundMode, CanvasViewMode, ViewportState};
use crate::model::metadata::ProjectMetadata;
use crate::tools::selection::SelectionMask;
use crate::tools::stroke::expand_stamp_points;
use crate::tools::SymmetryMode;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{Arc, Mutex, OnceLock};
use egui::{Color32, ColorImage, FontId, Painter, Pos2, Rect, Stroke, TextureHandle, TextureOptions, Vec2};

fn get_checkerboard_texture(ctx: &egui::Context, dark: bool) -> TextureHandle {
    let id = egui::Id::unique(if dark {
        "onianvil_checker_dark"
    } else {
        "onianvil_checker_light"
    });
    if let Some(tex) = ctx.data_mut(|d| d.get_temp::<TextureHandle>(id)) {
        return tex;
    }
    let (c1, c2) = if dark {
        (Color32::from_rgb(34, 34, 34), Color32::from_rgb(46, 46, 46))
    } else {
        (
            Color32::from_rgb(185, 185, 185),
            Color32::from_rgb(220, 220, 220),
        )
    };
    let img = ColorImage {
        size: [2, 2],
        source_size: Vec2::new(2.0, 2.0),
        pixels: vec![c1, c2, c2, c1],
    };
    let name = if dark {
        "onianvil_checker_dark"
    } else {
        "onianvil_checker_light"
    };
    let tex = ctx.load_texture(name, img, TextureOptions::NEAREST_REPEAT);
    ctx.data_mut(|d| d.insert_temp(id, tex.clone()));
    tex
}

type BrushContourCache = OnceLock<Mutex<HashMap<u32, Arc<[[Pos2; 2]]>>>>;

fn cached_unit_brush_contour(brush_size: u32) -> Arc<[[Pos2; 2]]> {
    static CACHE: BrushContourCache = OnceLock::new();
    let lock = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let mut map = lock.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(segs) = map.get(&brush_size) {
        return Arc::clone(segs);
    }
    let stamp = expand_stamp_points((0, 0), brush_size, SymmetryMode::None, 0.5, 0.5, 1, 1);
    let computed: Arc<[[Pos2; 2]]> =
        compute_pixel_contour_segments(&stamp, Pos2::ZERO, 1.0).into();
    map.insert(brush_size, Arc::clone(&computed));
    computed
}

pub fn draw_canvas_background(
    painter: &Painter,
    viewport_rect: Rect,
    target_rect: Rect,
    viewport: &ViewportState,
) {
    let clipped = target_rect.intersect(viewport_rect);
    if !clipped.is_positive() {
        return;
    }

    match viewport.background_mode {
        BackgroundMode::SolidColor => {
            let [r, g, b, a] = viewport.custom_bg_color;
            painter.rect_filled(clipped, 0.0, Color32::from_rgba_unmultiplied(r, g, b, a));
        }
        BackgroundMode::SolidMagenta => {
            painter.rect_filled(clipped, 0.0, Color32::from_rgb(255, 0, 255));
        }
        BackgroundMode::SolidGreen => {
            painter.rect_filled(clipped, 0.0, Color32::from_rgb(0, 255, 0));
        }
        BackgroundMode::SolidBlue => {
            painter.rect_filled(clipped, 0.0, Color32::from_rgb(0, 0, 255));
        }
        BackgroundMode::DarkCheckerboard | BackgroundMode::LightCheckerboard => {
            let dark = viewport.background_mode == BackgroundMode::DarkCheckerboard;
            let tex = get_checkerboard_texture(painter.ctx(), dark);
            let tile_size = (viewport.zoom * 4.0).clamp(16.0, 48.0);
            let period = (tile_size * 2.0).max(2.0);
            let uv = Rect::from_min_max(
                Pos2::new(
                    (clipped.min.x - target_rect.min.x) / period,
                    (clipped.min.y - target_rect.min.y) / period,
                ),
                Pos2::new(
                    (clipped.max.x - target_rect.min.x) / period,
                    (clipped.max.y - target_rect.min.y) / period,
                ),
            );
            painter.image(tex.id(), clipped, uv, Color32::WHITE);
        }
    }
}

/// Fills a preview box (modals, filmstrips, live animation dock) matching the active canvas `BackgroundMode`.
pub fn draw_preview_background(
    painter: &Painter,
    rect: Rect,
    mode: BackgroundMode,
    custom_bg: [u8; 4],
    tile_size: f32,
) {
    if !rect.is_positive() {
        return;
    }
    match mode {
        BackgroundMode::SolidColor => {
            let [r, g, b, a] = custom_bg;
            painter.rect_filled(rect, 0.0, Color32::from_rgba_unmultiplied(r, g, b, a));
        }
        BackgroundMode::SolidMagenta => {
            painter.rect_filled(rect, 0.0, Color32::from_rgb(255, 0, 255));
        }
        BackgroundMode::SolidGreen => {
            painter.rect_filled(rect, 0.0, Color32::from_rgb(0, 255, 0));
        }
        BackgroundMode::SolidBlue => {
            painter.rect_filled(rect, 0.0, Color32::from_rgb(0, 0, 255));
        }
        BackgroundMode::DarkCheckerboard | BackgroundMode::LightCheckerboard => {
            let dark = mode == BackgroundMode::DarkCheckerboard;
            let tex = get_checkerboard_texture(painter.ctx(), dark);
            let step = tile_size.max(4.0);
            let period = step * 2.0;
            let uv = Rect::from_min_max(
                Pos2::ZERO,
                Pos2::new(rect.width() / period, rect.height() / period),
            );
            painter.image(tex.id(), rect, uv, Color32::WHITE);
        }
    }
}

pub fn draw_pixel_grid(
    painter: &Painter,
    viewport_rect: Rect,
    canvas_rect: Rect,
    content_w: u32,
    content_h: u32,
    zoom: f32,
) {
    if zoom < 6.0 {
        return;
    }

    // Pale, non-intrusive pixel grid that fades in smoothly
    let alpha = ((zoom - 6.0) / 14.0).clamp(0.05, 0.18);
    let stroke = Stroke::new(
        1.0,
        Color32::from_rgba_unmultiplied(130, 130, 130, (alpha * 255.0) as u8),
    );

    let clipped = canvas_rect.intersect(viewport_rect);
    if !clipped.is_positive() {
        return;
    }

    let min_px_x = ((clipped.min.x - canvas_rect.min.x) / zoom).floor().max(0.0) as u32;
    let max_px_x = ((clipped.max.x - canvas_rect.min.x) / zoom).ceil().min(content_w as f32) as u32;
    let min_px_y = ((clipped.min.y - canvas_rect.min.y) / zoom).floor().max(0.0) as u32;
    let max_px_y = ((clipped.max.y - canvas_rect.min.y) / zoom).ceil().min(content_h as f32) as u32;

    for x in min_px_x..=max_px_x {
        let sx = canvas_rect.min.x + x as f32 * zoom;
        painter.line_segment(
            [Pos2::new(sx, clipped.min.y), Pos2::new(sx, clipped.max.y)],
            stroke,
        );
    }

    for y in min_px_y..=max_px_y {
        let sy = canvas_rect.min.y + y as f32 * zoom;
        painter.line_segment(
            [Pos2::new(clipped.min.x, sy), Pos2::new(clipped.max.x, sy)],
            stroke,
        );
    }
}

#[inline]
pub fn map_pixel_x(frame_rect: Rect, x: f32, zoom: f32, flip_h: bool) -> f32 {
    if flip_h {
        frame_rect.max.x - x * zoom
    } else {
        frame_rect.min.x + x * zoom
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectedGuide {
    X(usize),
    Y(usize),
}

pub fn draw_rulers(
    painter: &Painter,
    viewport_rect: Rect,
    active_frame_rect: Rect,
    frame_size: (u32, u32),
    guides: (&[i32], &[i32], Option<SelectedGuide>),
    zoom: f32,
    flip_h: bool,
) {
    let (frame_w, frame_h) = frame_size;
    let (guides_x, guides_y, selected_guide) = guides;
    let strip = 18.0_f32;
    let style = painter.ctx().global_style();
    let visuals = &style.visuals;
    let bg = visuals.panel_fill;
    let corner_bg = visuals.faint_bg_color;
    let fg = visuals.text_color();
    let tick_stroke = Stroke::new(1.0, visuals.weak_text_color());
    let border_stroke = visuals.widgets.noninteractive.bg_stroke;
    let font = FontId::monospace(9.5);

    let top_rect = Rect::from_min_max(
        Pos2::new(viewport_rect.min.x + strip, viewport_rect.min.y),
        Pos2::new(viewport_rect.max.x, viewport_rect.min.y + strip),
    );
    let left_rect = Rect::from_min_max(
        Pos2::new(viewport_rect.min.x, viewport_rect.min.y + strip),
        Pos2::new(viewport_rect.min.x + strip, viewport_rect.max.y),
    );
    let corner_rect = Rect::from_min_size(viewport_rect.min, Vec2::splat(strip));

    painter.rect_filled(top_rect, 0.0, bg);
    painter.rect_filled(left_rect, 0.0, bg);
    painter.rect_filled(corner_rect, 0.0, corner_bg);
    painter.line_segment([top_rect.left_bottom(), top_rect.right_bottom()], border_stroke);
    painter.line_segment([left_rect.right_top(), left_rect.right_bottom()], border_stroke);

    let step = if zoom >= 20.0 {
        1
    } else if zoom >= 10.0 {
        4
    } else if zoom >= 4.0 {
        8
    } else {
        16
    };

    for x in (0..=frame_w).step_by(step) {
        let sx = map_pixel_x(active_frame_rect, x as f32, zoom, flip_h);
        if sx >= top_rect.min.x && sx <= top_rect.max.x {
            painter.line_segment(
                [Pos2::new(sx, top_rect.max.y - 5.0), Pos2::new(sx, top_rect.max.y)],
                tick_stroke,
            );
            painter.text(
                Pos2::new(sx + 2.0, top_rect.min.y + 2.0),
                egui::Align2::LEFT_TOP,
                x.to_string(),
                font.clone(),
                fg,
            );
        }
    }

    for y in (0..=frame_h).step_by(step) {
        let sy = active_frame_rect.min.y + y as f32 * zoom;
        if sy >= left_rect.min.y && sy <= left_rect.max.y {
            painter.line_segment(
                [Pos2::new(left_rect.max.x - 5.0, sy), Pos2::new(left_rect.max.x, sy)],
                tick_stroke,
            );
            painter.text(
                Pos2::new(left_rect.min.x + 2.0, sy + 1.0),
                egui::Align2::LEFT_TOP,
                y.to_string(),
                font.clone(),
                fg,
            );
        }
    }

    let handle_col = if visuals.dark_mode {
        Color32::from_rgb(65, 220, 255)
    } else {
        Color32::from_rgb(0, 145, 205)
    };
    let selected_col = if visuals.dark_mode {
        Color32::from_rgb(255, 190, 60)
    } else {
        Color32::from_rgb(225, 135, 15)
    };
    let selected_stroke = Stroke::new(
        1.0,
        if visuals.dark_mode {
            Color32::WHITE
        } else {
            Color32::from_rgb(40, 30, 15)
        },
    );
    for (idx, &gx) in guides_x.iter().enumerate() {
        let sx = map_pixel_x(active_frame_rect, gx as f32, zoom, flip_h);
        if sx >= top_rect.min.x && sx <= top_rect.max.x {
            let is_sel = selected_guide == Some(SelectedGuide::X(idx));
            painter.add(egui::Shape::convex_polygon(
                vec![
                    Pos2::new(sx, top_rect.max.y),
                    Pos2::new(sx - 4.0, top_rect.max.y - 6.0),
                    Pos2::new(sx + 4.0, top_rect.max.y - 6.0),
                ],
                if is_sel { selected_col } else { handle_col },
                if is_sel { selected_stroke } else { Stroke::NONE },
            ));
        }
    }
    for (idx, &gy) in guides_y.iter().enumerate() {
        let sy = active_frame_rect.min.y + gy as f32 * zoom;
        if sy >= left_rect.min.y && sy <= left_rect.max.y {
            let is_sel = selected_guide == Some(SelectedGuide::Y(idx));
            painter.add(egui::Shape::convex_polygon(
                vec![
                    Pos2::new(left_rect.max.x, sy),
                    Pos2::new(left_rect.max.x - 6.0, sy - 4.0),
                    Pos2::new(left_rect.max.x - 6.0, sy + 4.0),
                ],
                if is_sel { selected_col } else { handle_col },
                if is_sel { selected_stroke } else { Stroke::NONE },
            ));
        }
    }
}

pub fn draw_guides(
    painter: &Painter,
    viewport_rect: Rect,
    active_frame_rect: Rect,
    guides: (&[i32], &[i32], Option<SelectedGuide>),
    zoom: f32,
    flip_h: bool,
) {
    let (guides_x, guides_y, selected_guide) = guides;
    let stroke = Stroke::new(1.0, Color32::from_rgba_unmultiplied(65, 220, 255, 210));
    let selected_stroke = Stroke::new(1.5, Color32::from_rgba_unmultiplied(255, 190, 60, 240));
    for (idx, &gx) in guides_x.iter().enumerate() {
        let sx = map_pixel_x(active_frame_rect, gx as f32, zoom, flip_h);
        if sx >= viewport_rect.min.x && sx <= viewport_rect.max.x {
            let s = if selected_guide == Some(SelectedGuide::X(idx)) {
                selected_stroke
            } else {
                stroke
            };
            painter.line_segment(
                [Pos2::new(sx, viewport_rect.min.y), Pos2::new(sx, viewport_rect.max.y)],
                s,
            );
        }
    }
    for (idx, &gy) in guides_y.iter().enumerate() {
        let sy = active_frame_rect.min.y + gy as f32 * zoom;
        if sy >= viewport_rect.min.y && sy <= viewport_rect.max.y {
            let s = if selected_guide == Some(SelectedGuide::Y(idx)) {
                selected_stroke
            } else {
                stroke
            };
            painter.line_segment(
                [Pos2::new(viewport_rect.min.x, sy), Pos2::new(viewport_rect.max.x, sy)],
                s,
            );
        }
    }
}

pub fn draw_frame_boundary_grid(
    painter: &Painter,
    canvas_rect: Rect,
    metadata: &ProjectMetadata,
    active_frame: usize,
    view_mode: CanvasViewMode,
    zoom: f32,
    flip_h: bool,
) {
    if view_mode != CanvasViewMode::Atlas {
        painter.rect_stroke(
            canvas_rect,
            0.0,
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(130, 130, 130, 100)),
            egui::StrokeKind::Outside,
        );
        return;
    }

    let fw = metadata.frame_width as f32 * zoom;
    let fh = metadata.frame_height as f32 * zoom;
    let cell_stroke = Stroke::new(1.0, Color32::from_rgba_unmultiplied(140, 140, 140, 60));

    for idx in 0..(metadata.frame_count as usize) {
        let (ox, oy) = metadata.frame_origin(idx);
        let min_x = if flip_h {
            canvas_rect.max.x - ox as f32 * zoom - fw
        } else {
            canvas_rect.min.x + ox as f32 * zoom
        };
        let min = Pos2::new(min_x, canvas_rect.min.y + oy as f32 * zoom);
        let rect = Rect::from_min_size(min, Vec2::new(fw, fh));
        painter.rect_stroke(rect, 0.0, cell_stroke, egui::StrokeKind::Inside);
    }

    // Highlight active frame in Atlas Mode
    let (ax, ay) = metadata.frame_origin(active_frame);
    let active_min_x = if flip_h {
        canvas_rect.max.x - ax as f32 * zoom - fw
    } else {
        canvas_rect.min.x + ax as f32 * zoom
    };
    let active_min = Pos2::new(active_min_x, canvas_rect.min.y + ay as f32 * zoom);
    let active_rect = Rect::from_min_size(active_min, Vec2::new(fw, fh));
    painter.rect_stroke(
        active_rect,
        0.0,
        Stroke::new(1.5, Color32::from_rgba_unmultiplied(225, 225, 225, 200)),
        egui::StrokeKind::Outside,
    );
}

fn clip_diagonal_to_rect(rect: Rect, cx: f32, cy: f32, slope: f32) -> Option<[Pos2; 2]> {
    let eps = 0.01;
    let mut hits: Vec<Pos2> = Vec::with_capacity(4);
    let mut push_hit = |p: Pos2| {
        if hits.iter().all(|h| h.distance(p) > 0.5) {
            hits.push(p);
        }
    };

    let y_left = cy + slope * (rect.min.x - cx);
    if (rect.min.y - eps..=rect.max.y + eps).contains(&y_left) {
        push_hit(Pos2::new(rect.min.x, y_left.clamp(rect.min.y, rect.max.y)));
    }
    let y_right = cy + slope * (rect.max.x - cx);
    if (rect.min.y - eps..=rect.max.y + eps).contains(&y_right) {
        push_hit(Pos2::new(rect.max.x, y_right.clamp(rect.min.y, rect.max.y)));
    }
    let x_top = cx + (rect.min.y - cy) / slope;
    if (rect.min.x - eps..=rect.max.x + eps).contains(&x_top) {
        push_hit(Pos2::new(x_top.clamp(rect.min.x, rect.max.x), rect.min.y));
    }
    let x_bottom = cx + (rect.max.y - cy) / slope;
    if (rect.min.x - eps..=rect.max.x + eps).contains(&x_bottom) {
        push_hit(Pos2::new(x_bottom.clamp(rect.min.x, rect.max.x), rect.max.y));
    }

    if hits.len() >= 2 {
        Some([hits[0], hits[hits.len() - 1]])
    } else {
        None
    }
}

pub fn draw_symmetry_axes(
    painter: &Painter,
    active_frame_rect: Rect,
    symmetry: SymmetryMode,
    norm_x: f32,
    norm_y: f32,
    flip_h: bool,
) {
    let stroke = Stroke::new(1.5, Color32::from_rgba_unmultiplied(210, 180, 90, 210));
    let handle_col = Color32::from_rgb(235, 200, 95);
    let cx = if flip_h {
        active_frame_rect.max.x - active_frame_rect.width() * norm_x
    } else {
        active_frame_rect.min.x + active_frame_rect.width() * norm_x
    };
    let cy = active_frame_rect.min.y + active_frame_rect.height() * norm_y;
    let main_slope = if flip_h { -1.0 } else { 1.0 };
    let anti_slope = -main_slope;

    match symmetry {
        SymmetryMode::None => {}
        SymmetryMode::Horizontal => {
            painter.line_segment(
                [
                    Pos2::new(cx, active_frame_rect.min.y),
                    Pos2::new(cx, active_frame_rect.max.y),
                ],
                stroke,
            );
            painter.circle_filled(Pos2::new(cx, active_frame_rect.min.y), 4.5, handle_col);
        }
        SymmetryMode::Vertical => {
            painter.line_segment(
                [
                    Pos2::new(active_frame_rect.min.x, cy),
                    Pos2::new(active_frame_rect.max.x, cy),
                ],
                stroke,
            );
            painter.circle_filled(Pos2::new(active_frame_rect.min.x, cy), 4.5, handle_col);
        }
        SymmetryMode::Quad => {
            painter.line_segment(
                [
                    Pos2::new(cx, active_frame_rect.min.y),
                    Pos2::new(cx, active_frame_rect.max.y),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(active_frame_rect.min.x, cy),
                    Pos2::new(active_frame_rect.max.x, cy),
                ],
                stroke,
            );
            painter.circle_filled(Pos2::new(cx, active_frame_rect.min.y), 4.5, handle_col);
            painter.circle_filled(Pos2::new(active_frame_rect.min.x, cy), 4.5, handle_col);
        }
        SymmetryMode::DiagonalMain => {
            if let Some(seg) = clip_diagonal_to_rect(active_frame_rect, cx, cy, main_slope) {
                painter.line_segment(seg, stroke);
            }
            painter.circle_filled(Pos2::new(cx, active_frame_rect.min.y), 4.5, handle_col);
            painter.circle_filled(Pos2::new(active_frame_rect.min.x, cy), 4.5, handle_col);
        }
        SymmetryMode::DiagonalAnti => {
            if let Some(seg) = clip_diagonal_to_rect(active_frame_rect, cx, cy, anti_slope) {
                painter.line_segment(seg, stroke);
            }
            painter.circle_filled(Pos2::new(cx, active_frame_rect.min.y), 4.5, handle_col);
            painter.circle_filled(Pos2::new(active_frame_rect.min.x, cy), 4.5, handle_col);
        }
        SymmetryMode::Octal => {
            painter.line_segment(
                [
                    Pos2::new(cx, active_frame_rect.min.y),
                    Pos2::new(cx, active_frame_rect.max.y),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(active_frame_rect.min.x, cy),
                    Pos2::new(active_frame_rect.max.x, cy),
                ],
                stroke,
            );
            for slope in [1.0, -1.0] {
                if let Some(seg) = clip_diagonal_to_rect(active_frame_rect, cx, cy, slope) {
                    painter.line_segment(seg, stroke);
                }
            }
            painter.circle_filled(Pos2::new(cx, active_frame_rect.min.y), 4.5, handle_col);
            painter.circle_filled(Pos2::new(active_frame_rect.min.x, cy), 4.5, handle_col);
        }
    }
}

pub fn draw_marching_ants_segment_colored(
    painter: &Painter,
    p_start: Pos2,
    p_end: Pos2,
    phase: f32,
    stroke_dark: Stroke,
    stroke_light: Stroke,
) {
    let (a, b) = if p_start.x + p_start.y <= p_end.x + p_end.y {
        (p_start, p_end)
    } else {
        (p_end, p_start)
    };
    let dir = b - a;
    let len = dir.length();
    if len < 0.25 {
        return;
    }
    painter.line_segment([a, b], stroke_dark);

    let unit = dir / len;
    let period = 8.0_f32;
    let dash = 4.0_f32;
    let u0 = a.x + a.y - phase;
    let k_start = (u0 / period).floor() as i32;
    let k_end = ((u0 + len) / period).ceil() as i32;

    for k in k_start..=k_end {
        let t0 = (k as f32 * period - u0).clamp(0.0, len);
        let t1 = (k as f32 * period + dash - u0).clamp(0.0, len);
        if t1 > t0 + 0.15 {
            painter.line_segment([a + unit * t0, a + unit * t1], stroke_light);
        }
    }
}

#[allow(dead_code)]
pub fn draw_marching_ants_segment(painter: &Painter, p_start: Pos2, p_end: Pos2, phase: f32) {
    let stroke_dark = Stroke::new(1.5, Color32::from_rgb(15, 15, 15));
    let stroke_light = Stroke::new(1.5, Color32::from_rgb(250, 250, 250));
    draw_marching_ants_segment_colored(painter, p_start, p_end, phase, stroke_dark, stroke_light);
}

fn draw_mask_marching_ants(
    painter: &Painter,
    active_frame_rect: Rect,
    selection: &SelectionMask,
    zoom: f32,
    phase: f32,
    strokes: [Stroke; 2],
    flip_h: bool,
) {
    let [stroke_dark, stroke_light] = strokes;
    if selection.is_empty() {
        return;
    }

    let clip = painter.clip_rect().expand(4.0);
    let origin = active_frame_rect.min;
    for &[x0, y0, x1, y1] in &selection.contour_segments {
        let mut p0 = Pos2::new(
            map_pixel_x(active_frame_rect, x0 as f32, zoom, flip_h),
            origin.y + y0 as f32 * zoom,
        );
        let mut p1 = Pos2::new(
            map_pixel_x(active_frame_rect, x1 as f32, zoom, flip_h),
            origin.y + y1 as f32 * zoom,
        );
        if p0.x.max(p1.x) < clip.min.x
            || p0.x.min(p1.x) > clip.max.x
            || p0.y.max(p1.y) < clip.min.y
            || p0.y.min(p1.y) > clip.max.y
        {
            continue;
        }
        if (p0.x - p1.x).abs() < 0.01 {
            p0.y = p0.y.clamp(clip.min.y, clip.max.y);
            p1.y = p1.y.clamp(clip.min.y, clip.max.y);
        } else if (p0.y - p1.y).abs() < 0.01 {
            p0.x = p0.x.clamp(clip.min.x, clip.max.x);
            p1.x = p1.x.clamp(clip.min.x, clip.max.x);
        }
        draw_marching_ants_segment_colored(painter, p0, p1, phase, stroke_dark, stroke_light);
    }
}

pub fn draw_selection_overlay(
    painter: &Painter,
    active_frame_rect: Rect,
    selection: &SelectionMask,
    intersect_candidate: Option<&SelectionMask>,
    zoom: f32,
    flip_h: bool,
) {
    let has_main = !selection.is_empty();
    let has_cand = intersect_candidate.map(|c| !c.is_empty()).unwrap_or(false);
    if !has_main && !has_cand {
        return;
    }

    let ctx = painter.ctx();
    ctx.request_repaint_after(std::time::Duration::from_millis(50));
    let phase = (ctx.input(|i| i.time) * 18.0).rem_euclid(8.0) as f32;

    if has_main {
        let stroke_dark = Stroke::new(1.5, Color32::from_rgb(15, 15, 15));
        let stroke_light = Stroke::new(1.5, Color32::from_rgb(250, 250, 250));
        draw_mask_marching_ants(
            painter,
            active_frame_rect,
            selection,
            zoom,
            phase,
            [stroke_dark, stroke_light],
            flip_h,
        );
    }

    if let Some(cand) = intersect_candidate {
        if !cand.is_empty() {
            let stroke_dark = Stroke::new(1.5, Color32::from_rgb(10, 35, 60));
            let stroke_light = Stroke::new(1.5, Color32::from_rgb(0, 230, 255));
            draw_mask_marching_ants(
                painter,
                active_frame_rect,
                cand,
                zoom,
                phase,
                [stroke_dark, stroke_light],
                flip_h,
            );
        }
    }
}
#[allow(dead_code)]
pub fn brush_cursor_geometry(
    origin: Pos2,
    hover_px: (i32, i32),
    brush_size: u32,
    zoom: f32,
) -> (Rect, Pos2, f32) {
    let size = brush_size.clamp(1, 64) as i32;
    let half_low = (size - 1) / 2;
    let min = Pos2::new(
        origin.x + (hover_px.0 - half_low) as f32 * zoom,
        origin.y + (hover_px.1 - half_low) as f32 * zoom,
    );
    let rect = Rect::from_min_size(min, Vec2::splat(size as f32 * zoom));
    let center = rect.center();
    let radius = (size as f32 * 0.5) * zoom;
    (rect, center, radius)
}

/// Computes merged boundary line segments along pixel borders for a set of pixel coordinates.
///
/// Each segment aligns strictly with pixel boundaries:
/// horizontal edges lie on integer `y` lines between `[x_start, x_end]`,
/// and vertical edges lie on integer `x` lines between `[y_start, y_end]`.
pub fn compute_pixel_contour_segments(
    pixels: &[(i32, i32)],
    origin: Pos2,
    zoom: f32,
) -> Vec<[Pos2; 2]> {
    if pixels.is_empty() {
        return Vec::new();
    }
    let pixel_set: HashSet<(i32, i32)> = pixels.iter().copied().collect();

    let mut h_edges: BTreeMap<i32, Vec<i32>> = BTreeMap::new();
    let mut v_edges: BTreeMap<i32, Vec<i32>> = BTreeMap::new();

    for &(x, y) in pixels {
        if !pixel_set.contains(&(x, y - 1)) {
            h_edges.entry(y).or_default().push(x);
        }
        if !pixel_set.contains(&(x, y + 1)) {
            h_edges.entry(y + 1).or_default().push(x);
        }
        if !pixel_set.contains(&(x - 1, y)) {
            v_edges.entry(x).or_default().push(y);
        }
        if !pixel_set.contains(&(x + 1, y)) {
            v_edges.entry(x + 1).or_default().push(y);
        }
    }

    let mut segments = Vec::new();

    for (y, mut xs) in h_edges {
        xs.sort_unstable();
        let mut i = 0;
        while i < xs.len() {
            let start_x = xs[i];
            let mut end_x = start_x + 1;
            while i + 1 < xs.len() && xs[i + 1] == end_x {
                end_x += 1;
                i += 1;
            }
            let p0 = Pos2::new(origin.x + start_x as f32 * zoom, origin.y + y as f32 * zoom);
            let p1 = Pos2::new(origin.x + end_x as f32 * zoom, origin.y + y as f32 * zoom);
            segments.push([p0, p1]);
            i += 1;
        }
    }

    for (x, mut ys) in v_edges {
        ys.sort_unstable();
        let mut i = 0;
        while i < ys.len() {
            let start_y = ys[i];
            let mut end_y = start_y + 1;
            while i + 1 < ys.len() && ys[i + 1] == end_y {
                end_y += 1;
                i += 1;
            }
            let p0 = Pos2::new(origin.x + x as f32 * zoom, origin.y + start_y as f32 * zoom);
            let p1 = Pos2::new(origin.x + x as f32 * zoom, origin.y + end_y as f32 * zoom);
            segments.push([p0, p1]);
            i += 1;
        }
    }

    segments
}

#[allow(clippy::too_many_arguments)]
pub fn draw_preview_pixels_and_cursor(
    painter: &Painter,
    active_frame_rect: Rect,
    preview_pixels: &[(i32, i32)],
    preview_color: [u8; 4],
    hover_local_px: Option<(i32, i32)>,
    brush_size: u32,
    zoom: f32,
    flip_h: bool,
) {
    if !preview_pixels.is_empty() {
        let [r, g, b, a] = preview_color;
        let fill_col = if a == 0 {
            Color32::from_rgba_unmultiplied(240, 90, 90, 120)
        } else {
            Color32::from_rgba_unmultiplied(r, g, b, a)
        };
        for &(px, py) in preview_pixels {
            let min_x = if flip_h {
                active_frame_rect.max.x - (px + 1) as f32 * zoom
            } else {
                active_frame_rect.min.x + px as f32 * zoom
            };
            let min = Pos2::new(min_x, active_frame_rect.min.y + py as f32 * zoom);
            let cell = Rect::from_min_size(min, Vec2::splat(zoom));
            painter.rect_filled(cell, 0.0, fill_col);
        }
    }

    if let Some(hover_px) = hover_local_px {
        if brush_size > 1 {
            let unit_segments = cached_unit_brush_contour(brush_size);
            let stroke_dark = Stroke::new(2.0, Color32::from_rgba_unmultiplied(15, 15, 15, 180));
            let stroke_light = Stroke::new(1.0, Color32::from_rgba_unmultiplied(245, 245, 245, 230));
            let hx = hover_px.0 as f32;
            let hy = hover_px.1 as f32;
            for &[a, b] in unit_segments.iter() {
                let p0 = Pos2::new(
                    map_pixel_x(active_frame_rect, hx + a.x, zoom, flip_h),
                    active_frame_rect.min.y + (hy + a.y) * zoom,
                );
                let p1 = Pos2::new(
                    map_pixel_x(active_frame_rect, hx + b.x, zoom, flip_h),
                    active_frame_rect.min.y + (hy + b.y) * zoom,
                );
                painter.line_segment([p0, p1], stroke_dark);
            }
            for &[a, b] in unit_segments.iter() {
                let p0 = Pos2::new(
                    map_pixel_x(active_frame_rect, hx + a.x, zoom, flip_h),
                    active_frame_rect.min.y + (hy + a.y) * zoom,
                );
                let p1 = Pos2::new(
                    map_pixel_x(active_frame_rect, hx + b.x, zoom, flip_h),
                    active_frame_rect.min.y + (hy + b.y) * zoom,
                );
                painter.line_segment([p0, p1], stroke_light);
            }
        } else {
            let size = brush_size.clamp(1, 64) as i32;
            let half_low = (size - 1) / 2;
            let min_x = if flip_h {
                active_frame_rect.max.x - (hover_px.0 - half_low + size) as f32 * zoom
            } else {
                active_frame_rect.min.x + (hover_px.0 - half_low) as f32 * zoom
            };
            let min = Pos2::new(
                min_x,
                active_frame_rect.min.y + (hover_px.1 - half_low) as f32 * zoom,
            );
            let cursor_rect = Rect::from_min_size(min, Vec2::splat(size as f32 * zoom));
            painter.rect_stroke(
                cursor_rect,
                0.0,
                Stroke::new(1.0, Color32::from_rgba_unmultiplied(235, 235, 235, 190)),
                egui::StrokeKind::Outside,
            );
        }
    }
}

pub fn draw_pivot_gizmos(
    painter: &Painter,
    active_frame_rect: Rect,
    metadata: &ProjectMetadata,
    active_frame: usize,
    zoom: f32,
    flip_h: bool,
) {
    if !metadata.pivot.show_gizmos {
        return;
    }

    let origin_pos = Pos2::new(
        map_pixel_x(active_frame_rect, metadata.pivot.origin_x as f32, zoom, flip_h),
        active_frame_rect.min.y + metadata.pivot.origin_y as f32 * zoom,
    );
    let arm = 6.0;
    let origin_stroke = Stroke::new(1.5, Color32::from_rgb(240, 190, 70));
    painter.line_segment(
        [
            Pos2::new(origin_pos.x - arm, origin_pos.y),
            Pos2::new(origin_pos.x + arm, origin_pos.y),
        ],
        origin_stroke,
    );
    painter.line_segment(
        [
            Pos2::new(origin_pos.x, origin_pos.y - arm),
            Pos2::new(origin_pos.x, origin_pos.y + arm),
        ],
        origin_stroke,
    );
    painter.circle_stroke(origin_pos, 3.5, origin_stroke);

    let onion = &metadata.onion_skin;
    let total_frames = metadata.frame_count as usize;

    for (ap_idx, pt) in metadata.pivot.action_points.iter().enumerate() {
        let (cur_x, cur_y) = metadata
            .get_frame_action_point(active_frame, ap_idx)
            .unwrap_or((pt.x, pt.y));
        let cur_pos = Pos2::new(
            map_pixel_x(active_frame_rect, cur_x as f32, zoom, flip_h),
            active_frame_rect.min.y + cur_y as f32 * zoom,
        );
        let [r, g, b, a] = pt.color;

        // Draw onion skin ghost action points and trajectory lines if Onion Skin is enabled
        if onion.enabled && total_frames > 1 {
            let base_opacity = onion.opacity.clamp(0.15, 0.95);

            // Previous frames (red tint if color_tint is enabled, otherwise point's own color)
            let mut prev_chain_pos = cur_pos;
            for step in 1..=(onion.prev_frames as usize) {
                if let Some(prev_f) = active_frame.checked_sub(step) {
                    let (px, py) = metadata
                        .get_frame_action_point(prev_f, ap_idx)
                        .unwrap_or((pt.x, pt.y));
                    let ghost_pos = Pos2::new(
                        map_pixel_x(active_frame_rect, px as f32, zoom, flip_h),
                        active_frame_rect.min.y + py as f32 * zoom,
                    );
                    let falloff = (base_opacity / (step as f32)).clamp(0.12, 0.85);
                    let alpha = (falloff * 255.0) as u8;
                    let (base_r, base_g, base_b) = if onion.color_tint {
                        (255, 95, 95)
                    } else {
                        (r, g, b)
                    };
                    let ghost_col = Color32::from_rgba_unmultiplied(base_r, base_g, base_b, alpha);
                    let line_col = Color32::from_rgba_unmultiplied(
                        base_r,
                        base_g,
                        base_b,
                        alpha / 2,
                    );
                    if (ghost_pos - prev_chain_pos).length_sq() > 1.0 {
                        painter.line_segment([prev_chain_pos, ghost_pos], Stroke::new(1.0, line_col));
                    }
                    let g_stroke = Stroke::new(1.2, ghost_col);
                    painter.line_segment(
                        [
                            Pos2::new(ghost_pos.x - 3.0, ghost_pos.y),
                            Pos2::new(ghost_pos.x + 3.0, ghost_pos.y),
                        ],
                        g_stroke,
                    );
                    painter.line_segment(
                        [
                            Pos2::new(ghost_pos.x, ghost_pos.y - 3.0),
                            Pos2::new(ghost_pos.x, ghost_pos.y + 3.0),
                        ],
                        g_stroke,
                    );
                    prev_chain_pos = ghost_pos;
                }
            }

            // Next frames (green tint if color_tint is enabled, otherwise point's own color)
            let mut next_chain_pos = cur_pos;
            for step in 1..=(onion.next_frames as usize) {
                let next_f = active_frame + step;
                if next_f < total_frames {
                    let (nx, ny) = metadata
                        .get_frame_action_point(next_f, ap_idx)
                        .unwrap_or((pt.x, pt.y));
                    let ghost_pos = Pos2::new(
                        map_pixel_x(active_frame_rect, nx as f32, zoom, flip_h),
                        active_frame_rect.min.y + ny as f32 * zoom,
                    );
                    let falloff = (base_opacity / (step as f32)).clamp(0.12, 0.85);
                    let alpha = (falloff * 255.0) as u8;
                    let (base_r, base_g, base_b) = if onion.color_tint {
                        (95, 240, 145)
                    } else {
                        (r, g, b)
                    };
                    let ghost_col = Color32::from_rgba_unmultiplied(base_r, base_g, base_b, alpha);
                    let line_col = Color32::from_rgba_unmultiplied(
                        base_r,
                        base_g,
                        base_b,
                        alpha / 2,
                    );
                    if (ghost_pos - next_chain_pos).length_sq() > 1.0 {
                        painter.line_segment([next_chain_pos, ghost_pos], Stroke::new(1.0, line_col));
                    }
                    let g_stroke = Stroke::new(1.2, ghost_col);
                    painter.line_segment(
                        [
                            Pos2::new(ghost_pos.x - 3.0, ghost_pos.y),
                            Pos2::new(ghost_pos.x + 3.0, ghost_pos.y),
                        ],
                        g_stroke,
                    );
                    painter.line_segment(
                        [
                            Pos2::new(ghost_pos.x, ghost_pos.y - 3.0),
                            Pos2::new(ghost_pos.x, ghost_pos.y + 3.0),
                        ],
                        g_stroke,
                    );
                    next_chain_pos = ghost_pos;
                }
            }
        }

        let color = Color32::from_rgba_unmultiplied(r, g, b, a);
        let stroke = Stroke::new(1.5, color);
        painter.line_segment(
            [
                Pos2::new(cur_pos.x - 4.0, cur_pos.y),
                Pos2::new(cur_pos.x + 4.0, cur_pos.y),
            ],
            stroke,
        );
        painter.line_segment(
            [
                Pos2::new(cur_pos.x, cur_pos.y - 4.0),
                Pos2::new(cur_pos.x, cur_pos.y + 4.0),
            ],
            stroke,
        );
        painter.text(
            Pos2::new(cur_pos.x + 5.0, cur_pos.y - 5.0),
            egui::Align2::LEFT_BOTTOM,
            &pt.name,
            FontId::proportional(11.0),
            color,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_brush_cursor_geometry_size_1() {
        let (rect, center, radius) = brush_cursor_geometry(Pos2::new(10.0, 20.0), (3, 5), 1, 16.0);
        // Size 1: pixel rect is 16x16
        assert_eq!(rect.min, Pos2::new(10.0 + 3.0 * 16.0, 20.0 + 5.0 * 16.0));
        assert_eq!(rect.width(), 16.0);
        assert_eq!(rect.height(), 16.0);
        assert_eq!(center, Pos2::new(rect.min.x + 8.0, rect.min.y + 8.0));
        assert_eq!(radius, 8.0);
    }

    #[test]
    fn test_brush_cursor_geometry_size_even() {
        // Size 4: half_low = 1, half_high = 2. Min pixel is (3 - 1, 5 - 1) = (2, 4)
        let (rect, center, radius) = brush_cursor_geometry(Pos2::ZERO, (3, 5), 4, 10.0);
        assert_eq!(rect.min, Pos2::new(20.0, 40.0));
        assert_eq!(rect.width(), 40.0);
        assert_eq!(rect.height(), 40.0);
        assert_eq!(center, Pos2::new(40.0, 60.0));
        assert_eq!(radius, 20.0);
    }

    #[test]
    fn test_brush_cursor_geometry_size_odd() {
        // Size 5: half_low = 2, half_high = 2. Min pixel is (3 - 2, 5 - 2) = (1, 3)
        let (rect, center, radius) = brush_cursor_geometry(Pos2::ZERO, (3, 5), 5, 10.0);
        assert_eq!(rect.min, Pos2::new(10.0, 30.0));
        assert_eq!(rect.width(), 50.0);
        assert_eq!(rect.height(), 50.0);
        assert_eq!(center, Pos2::new(35.0, 55.0));
        assert_eq!(radius, 25.0);
    }

    #[test]
    fn test_compute_pixel_contour_segments_single_pixel() {
        let segs = compute_pixel_contour_segments(&[(2, 3)], Pos2::ZERO, 10.0);
        // 1 pixel has 4 boundary edges of length 10.0
        assert_eq!(segs.len(), 4);
        assert!(segs.contains(&[Pos2::new(20.0, 30.0), Pos2::new(30.0, 30.0)])); // top
        assert!(segs.contains(&[Pos2::new(20.0, 40.0), Pos2::new(30.0, 40.0)])); // bottom
        assert!(segs.contains(&[Pos2::new(20.0, 30.0), Pos2::new(20.0, 40.0)])); // left
        assert!(segs.contains(&[Pos2::new(30.0, 30.0), Pos2::new(30.0, 40.0)])); // right
    }

    #[test]
    fn test_compute_pixel_contour_segments_round_stamp_merges_collinear() {
        let stamp = expand_stamp_points((5, 5), 4, SymmetryMode::None, 0.5, 0.5, 32, 32);
        let segs = compute_pixel_contour_segments(&stamp, Pos2::ZERO, 1.0);
        // Octagonal 12-pixel stamp boundary:
        // 4 merged flat segments of length 2 + 8 corner step segments of length 1 = 12 segments
        assert_eq!(segs.len(), 12);
        // Verify top merged flat segment [5..7, 4]
        assert!(segs.contains(&[Pos2::new(5.0, 4.0), Pos2::new(7.0, 4.0)]));
        // Verify bottom merged flat segment [5..7, 8]
        assert!(segs.contains(&[Pos2::new(5.0, 8.0), Pos2::new(7.0, 8.0)]));
        // Verify left merged flat segment [4, 5..7]
        assert!(segs.contains(&[Pos2::new(4.0, 5.0), Pos2::new(4.0, 7.0)]));
        // Verify right merged flat segment [8, 5..7]
        assert!(segs.contains(&[Pos2::new(8.0, 5.0), Pos2::new(8.0, 7.0)]));
    }
}
