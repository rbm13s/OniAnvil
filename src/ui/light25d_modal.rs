use crate::canvas::overlays::draw_preview_background;
use crate::canvas::viewport::BackgroundMode;
use crate::i18n::I18n;
use crate::model::light25d::{
    effective_lights_at_phase, generate_light_loop_frames, DepthBrushMode, DepthReliefMap,
    Light25dParams, LightAnimMode, ReliefTexture,
};
use crate::model::project::Project;
use crate::theme::{FA_CHECK, FA_CLOSE, FA_PAUSE, FA_PLAY, FA_RESET};
use crate::ui::phase1_modals::{
    draw_fitted_texture, extract_frame_from_project, fit_texture_rect, palette_fingerprint,
    update_nearest_texture,
};
use egui::{Color32, Context, Pos2, RichText, Sense, Stroke, TextureHandle, Vec2, Window};
use image::RgbaImage;

pub struct Light25dApplyAction {
    pub frames: Vec<RgbaImage>,
    pub append_after_current: bool,
    pub bake_to_new_layer: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Light25dToolMode {
    DragLights,
    PaintDepth,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct LightSig {
    enabled: bool,
    x_q: i32,
    y_q: i32,
    h_q: i32,
    color: [u8; 3],
    intensity_q: i32,
    radius_q: i32,
}

#[derive(Clone, PartialEq, Eq)]
struct Light25dSig {
    lights_q: [LightSig; 4],
    ambient_x1000: i32,
    bevel_x100: i32,
    specular_x1000: i32,
    relief_texture: ReliefTexture,
    relief_strength_x1000: i32,
    anim_mode: LightAnimMode,
    frame_count: usize,
    quantize_to_palette: bool,
    palette_hash: u64,
    depth_rev: u64,
    show_depth_map: bool,
    active_frame: usize,
    active_layer: usize,
    frame_w: u32,
    frame_h: u32,
}

pub struct Light25dModalState {
    pub open: bool,
    pub params: Light25dParams,
    pub tool_mode: Light25dToolMode,
    pub brush_mode: DepthBrushMode,
    pub brush_radius: f32,
    pub brush_strength: f32,
    pub selected_light: usize,
    pub show_depth_map: bool,
    pub is_playing: bool,
    pub preview_idx: usize,
    pub acc_sec: f64,
    dragging_light: Option<usize>,
    last_paint_px: Option<[f32; 2]>,
    depth_map: DepthReliefMap,
    depth_source_key: Option<(usize, usize, u32, u32)>,
    preview_frames: Vec<RgbaImage>,
    last_sig: Option<Light25dSig>,
    texture: Option<TextureHandle>,
    last_tex_idx: Option<usize>,
}

impl Default for Light25dModalState {
    fn default() -> Self {
        Self {
            open: false,
            params: Light25dParams::default(),
            tool_mode: Light25dToolMode::DragLights,
            brush_mode: DepthBrushMode::Raised,
            brush_radius: 3.0,
            brush_strength: 0.75,
            selected_light: 0,
            show_depth_map: false,
            is_playing: true,
            preview_idx: 0,
            acc_sec: 0.0,
            dragging_light: None,
            last_paint_px: None,
            depth_map: DepthReliefMap::empty(0, 0),
            depth_source_key: None,
            preview_frames: Vec::new(),
            last_sig: None,
            texture: None,
            last_tex_idx: None,
        }
    }
}

impl Light25dModalState {
    pub fn open_fresh(&mut self) {
        self.open = true;
        self.is_playing = true;
        self.preview_idx = 0;
        self.acc_sec = 0.0;
        self.dragging_light = None;
        self.last_paint_px = None;
        self.depth_source_key = None;
        self.last_sig = None;
        self.last_tex_idx = None;
    }

    fn ensure_depth_map(&mut self, project: &Project, source: &RgbaImage) {
        let key = (
            project.active_frame,
            project.metadata.active_layer,
            project.metadata.frame_width,
            project.metadata.frame_height,
        );
        if self.depth_source_key != Some(key)
            || self.depth_map.width != source.width()
            || self.depth_map.height != source.height()
        {
            self.depth_map = DepthReliefMap::from_source_auto_bevel(source);
            self.depth_source_key = Some(key);
        }
    }

    fn current_sig(&self, project: &Project) -> Light25dSig {
        let p = &self.params;
        let mut lights_q = [LightSig::default(); 4];
        for (i, l) in p.lights.iter().enumerate() {
            lights_q[i] = LightSig {
                enabled: l.enabled,
                x_q: (l.pos[0] * 1000.0).round() as i32,
                y_q: (l.pos[1] * 1000.0).round() as i32,
                h_q: (l.height * 1000.0).round() as i32,
                color: l.color,
                intensity_q: (l.intensity * 1000.0).round() as i32,
                radius_q: (l.radius * 1000.0).round() as i32,
            };
        }
        Light25dSig {
            lights_q,
            ambient_x1000: (p.ambient * 1000.0).round() as i32,
            bevel_x100: (p.bevel_strength * 100.0).round() as i32,
            specular_x1000: (p.specular * 1000.0).round() as i32,
            relief_texture: p.relief_texture,
            relief_strength_x1000: (p.relief_strength * 1000.0).round() as i32,
            anim_mode: p.anim_mode,
            frame_count: p.frame_count,
            quantize_to_palette: p.quantize_to_palette,
            palette_hash: palette_fingerprint(&project.metadata.palette.colors),
            depth_rev: self.depth_map.revision,
            show_depth_map: self.show_depth_map,
            active_frame: project.active_frame,
            active_layer: project.metadata.active_layer,
            frame_w: project.metadata.frame_width,
            frame_h: project.metadata.frame_height,
        }
    }

    pub fn show(
        &mut self,
        ctx: &Context,
        i18n: &I18n,
        project: &Project,
        bg: (BackgroundMode, [u8; 4]),
    ) -> Option<Light25dApplyAction> {
        if !self.open {
            return None;
        }

        let mut action = None;
        let mut window_open = self.open;
        let mut close_requested = false;

        let source = extract_frame_from_project(project, project.active_frame);
        self.ensure_depth_map(project, &source);

        let sig = self.current_sig(project);
        if self.last_sig.as_ref() != Some(&sig) {
            if self.show_depth_map {
                self.preview_frames = vec![self.depth_map.render_overlay_preview(&source)];
            } else {
                self.preview_frames = generate_light_loop_frames(
                    &source,
                    &self.depth_map,
                    &self.params,
                    &project.metadata.palette.colors,
                );
            }
            self.last_sig = Some(sig);
            self.last_tex_idx = None;
            if self.preview_idx >= self.preview_frames.len() {
                self.preview_idx = 0;
            }
        }

        if self.is_playing && !self.show_depth_map && self.preview_frames.len() > 1 {
            let dt = ctx.input(|i| i.unstable_dt).min(0.1) as f64;
            let fps = project.metadata.fps.max(1) as f64;
            self.acc_sec += dt;
            let step = 1.0 / fps;
            if self.acc_sec >= step {
                self.acc_sec %= step;
                self.preview_idx = (self.preview_idx + 1) % self.preview_frames.len();
            }
            ctx.request_repaint_after(std::time::Duration::from_millis((1000.0 / fps) as u64));
        }

        if let Some(frame) = self.preview_frames.get(self.preview_idx) {
            if self.last_tex_idx != Some(self.preview_idx) || self.texture.is_none() {
                update_nearest_texture(ctx, &mut self.texture, "light25d_preview", frame);
                self.last_tex_idx = Some(self.preview_idx);
            }
        }

        Window::new(i18n.tr("modal.light25d.title"))
            .open(&mut window_open)
            .collapsible(false)
            .resizable(false)
            .auto_sized()
            .max_width(780.0)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.viewport_rect().center())
            .constrain(true)
            .show(ctx, |ui| {
                ui.horizontal_top(|ui| {
                    // Left column: interactive 380x380 preview + mode switch + playback
                    ui.vertical(|ui| {
                        ui.set_width(380.0);

                        ui.horizontal(|ui| {
                            if ui
                                .selectable_label(
                                    self.tool_mode == Light25dToolMode::DragLights,
                                    i18n.tr("modal.light25d.mode.lights"),
                                )
                                .clicked()
                            {
                                self.tool_mode = Light25dToolMode::DragLights;
                            }
                            if ui
                                .selectable_label(
                                    self.tool_mode == Light25dToolMode::PaintDepth,
                                    i18n.tr("modal.light25d.mode.depth"),
                                )
                                .clicked()
                            {
                                self.tool_mode = Light25dToolMode::PaintDepth;
                            }
                            ui.add_space(6.0);
                            ui.checkbox(
                                &mut self.show_depth_map,
                                i18n.tr("modal.light25d.show_depth"),
                            );
                        });
                        ui.add_space(4.0);

                        let preview_size = Vec2::new(380.0, 380.0);
                        let (rect, resp) =
                            ui.allocate_exact_size(preview_size, Sense::click_and_drag());
                        let painter = ui.painter_at(rect);
                        draw_preview_background(&painter, rect, bg.0, bg.1, 10.0);

                        let tex_rect = if let Some(tex) = &self.texture {
                            draw_fitted_texture(&painter, rect, tex);
                            fit_texture_rect(rect, tex)
                        } else {
                            rect
                        };

                        // Handle preview interaction
                        match self.tool_mode {
                            Light25dToolMode::DragLights => {
                                self.handle_light_drag(&resp, tex_rect);
                            }
                            Light25dToolMode::PaintDepth => {
                                self.handle_depth_paint(&resp, tex_rect, source.dimensions());
                            }
                        }

                        // Draw light orbs overlay
                        let phase = if self.preview_frames.len() > 1 && !self.show_depth_map {
                            self.preview_idx as f32 / self.preview_frames.len() as f32
                        } else {
                            0.0
                        };
                        let disp_lights = if self.is_playing && self.dragging_light.is_none() {
                            effective_lights_at_phase(&self.params, phase)
                        } else {
                            self.params.lights
                        };

                        for (idx, light) in disp_lights.iter().enumerate() {
                            if !light.enabled {
                                continue;
                            }
                            let sx = tex_rect.left() + light.pos[0] * tex_rect.width();
                            let sy = tex_rect.top() + light.pos[1] * tex_rect.height();
                            let center = Pos2::new(sx, sy);
                            let col = Color32::from_rgb(
                                light.color[0],
                                light.color[1],
                                light.color[2],
                            );
                            let is_sel = idx == self.selected_light;
                            let radius = if is_sel { 9.0 } else { 7.0 };
                            painter.circle_filled(center, radius, col);
                            painter.circle_stroke(
                                center,
                                radius,
                                Stroke::new(
                                    if is_sel { 2.5 } else { 1.5 },
                                    if is_sel {
                                        Color32::WHITE
                                    } else {
                                        Color32::BLACK
                                    },
                                ),
                            );
                            painter.text(
                                center,
                                egui::Align2::CENTER_CENTER,
                                format!("{}", idx + 1),
                                egui::FontId::proportional(10.0),
                                Color32::BLACK,
                            );
                        }

                        // Draw brush cursor when painting depth
                        if self.tool_mode == Light25dToolMode::PaintDepth {
                            if let Some(pos) = resp.hover_pos() {
                                if tex_rect.contains(pos) && source.width() > 0 {
                                    let scale = tex_rect.width() / (source.width() as f32);
                                    painter.circle_stroke(
                                        pos,
                                        (self.brush_radius * scale).max(3.0),
                                        Stroke::new(1.2, Color32::from_rgb(255, 230, 80)),
                                    );
                                }
                            }
                        }

                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            let play_icon = if self.is_playing { FA_PAUSE } else { FA_PLAY };
                            if ui.button(play_icon).clicked() {
                                self.is_playing = !self.is_playing;
                            }
                            let total = self.preview_frames.len().max(1);
                            ui.label(format!("{}/{}", self.preview_idx + 1, total));
                        });
                        let hint_key = match self.tool_mode {
                            Light25dToolMode::DragLights => "modal.light25d.hint_lights",
                            Light25dToolMode::PaintDepth => "modal.light25d.hint_depth",
                        };
                        ui.label(RichText::new(i18n.tr(hint_key)).small().weak());
                    });

                    ui.add_space(10.0);

                    // Right column: controls
                    ui.allocate_ui_with_layout(
                        Vec2::new(340.0, 0.0),
                        egui::Layout::top_down(egui::Align::LEFT),
                        |ui| {
                            // Depth brush controls (shown when painting depth)
                            if self.tool_mode == Light25dToolMode::PaintDepth {
                                ui.horizontal_wrapped(|ui| {
                                    for mode in DepthBrushMode::ALL {
                                        if ui
                                            .selectable_label(
                                                self.brush_mode == mode,
                                                i18n.tr(mode.i18n_key()),
                                            )
                                            .clicked()
                                        {
                                            self.brush_mode = mode;
                                        }
                                    }
                                });
                                egui::Grid::new("light25d_brush_grid")
                                    .num_columns(2)
                                    .spacing([8.0, 4.0])
                                    .show(ui, |ui| {
                                        ui.label(i18n.tr("modal.light25d.brush_size"));
                                        ui.add(
                                            egui::Slider::new(&mut self.brush_radius, 1.0..=16.0)
                                                .suffix(" px")
                                                .fixed_decimals(1),
                                        );
                                        ui.end_row();

                                        ui.label(i18n.tr("modal.light25d.brush_strength"));
                                        ui.add(
                                            egui::Slider::new(&mut self.brush_strength, 0.1..=1.0)
                                                .fixed_decimals(2),
                                        );
                                        ui.end_row();
                                    });
                                if ui.button(i18n.tr("modal.light25d.reset_bevel")).clicked() {
                                    self.depth_map = DepthReliefMap::from_source_auto_bevel(&source);
                                }
                                ui.separator();
                            }

                            // 4 Colored Lights selector
                            ui.horizontal(|ui| {
                                ui.label(i18n.tr("modal.light25d.lights"));
                                for idx in 0..4 {
                                    let on = self.params.lights[idx].enabled;
                                    let label = if on {
                                        format!("● {}", idx + 1)
                                    } else {
                                        format!("○ {}", idx + 1)
                                    };
                                    if ui
                                        .selectable_label(self.selected_light == idx, label)
                                        .clicked()
                                    {
                                        self.selected_light = idx;
                                    }
                                }
                            });

                            let sel = self.selected_light.min(3);
                            let light = &mut self.params.lights[sel];
                            ui.horizontal(|ui| {
                                ui.checkbox(&mut light.enabled, i18n.tr("modal.light25d.enabled"));
                                ui.add_space(8.0);
                                ui.label(i18n.tr("modal.light25d.color"));
                                ui.color_edit_button_srgb(&mut light.color);
                            });

                            egui::Grid::new("light25d_light_grid")
                                .num_columns(2)
                                .spacing([8.0, 4.0])
                                .show(ui, |ui| {
                                    ui.label(i18n.tr("modal.light25d.intensity"));
                                    ui.add(
                                        egui::Slider::new(&mut light.intensity, 0.0..=2.5)
                                            .fixed_decimals(2),
                                    );
                                    ui.end_row();

                                    ui.label(i18n.tr("modal.light25d.height"));
                                    ui.add(
                                        egui::Slider::new(&mut light.height, 0.1..=1.8)
                                            .fixed_decimals(2),
                                    );
                                    ui.end_row();

                                    ui.label(i18n.tr("modal.light25d.radius"));
                                    ui.add(
                                        egui::Slider::new(&mut light.radius, 0.25..=2.5)
                                            .fixed_decimals(2),
                                    );
                                    ui.end_row();
                                });

                            ui.separator();

                            // Global lighting & procedural relief texture
                            egui::Grid::new("light25d_surface_grid")
                                .num_columns(2)
                                .spacing([8.0, 4.0])
                                .show(ui, |ui| {
                                    ui.label(i18n.tr("modal.light25d.ambient"));
                                    ui.add(
                                        egui::Slider::new(&mut self.params.ambient, 0.0..=1.0)
                                            .fixed_decimals(2),
                                    );
                                    ui.end_row();

                                    ui.label(i18n.tr("modal.light25d.bevel"));
                                    ui.add(
                                        egui::Slider::new(
                                            &mut self.params.bevel_strength,
                                            0.5..=4.5,
                                        )
                                        .fixed_decimals(2),
                                    );
                                    ui.end_row();

                                    ui.label(i18n.tr("modal.light25d.specular"));
                                    ui.add(
                                        egui::Slider::new(&mut self.params.specular, 0.0..=1.0)
                                            .fixed_decimals(2),
                                    );
                                    ui.end_row();

                                    ui.label(i18n.tr("modal.light25d.texture"));
                                    egui::ComboBox::from_id_salt("light25d_relief_combo")
                                        .selected_text(i18n.tr(self.params.relief_texture.i18n_key()))
                                        .show_ui(ui, |ui| {
                                            for tex in ReliefTexture::ALL {
                                                ui.selectable_value(
                                                    &mut self.params.relief_texture,
                                                    tex,
                                                    i18n.tr(tex.i18n_key()),
                                                );
                                            }
                                        });
                                    ui.end_row();

                                    ui.label(i18n.tr("modal.light25d.texture_strength"));
                                    ui.add_enabled(
                                        self.params.relief_texture != ReliefTexture::None,
                                        egui::Slider::new(
                                            &mut self.params.relief_strength,
                                            0.0..=1.0,
                                        )
                                        .fixed_decimals(2),
                                    );
                                    ui.end_row();

                                    ui.label(i18n.tr("modal.light25d.anim"));
                                    egui::ComboBox::from_id_salt("light25d_anim_combo")
                                        .selected_text(i18n.tr(self.params.anim_mode.i18n_key()))
                                        .show_ui(ui, |ui| {
                                            for mode in LightAnimMode::ALL {
                                                ui.selectable_value(
                                                    &mut self.params.anim_mode,
                                                    mode,
                                                    i18n.tr(mode.i18n_key()),
                                                );
                                            }
                                        });
                                    ui.end_row();
                                });

                            if self.params.anim_mode != LightAnimMode::Static {
                                ui.horizontal(|ui| {
                                    ui.label(i18n.tr("modal.cloth.frames"));
                                    for &cnt in &[4usize, 6, 8, 12, 16] {
                                        if ui
                                            .selectable_label(
                                                self.params.frame_count == cnt,
                                                cnt.to_string(),
                                            )
                                            .clicked()
                                        {
                                            self.params.frame_count = cnt;
                                        }
                                    }
                                });
                            }

                            ui.add_space(4.0);
                            ui.checkbox(
                                &mut self.params.quantize_to_palette,
                                i18n.tr("modal.proc_anim.use_palette"),
                            );
                            ui.checkbox(
                                &mut self.params.bake_to_new_layer,
                                i18n.tr("modal.fire_gen.new_layer"),
                            );
                            ui.add_enabled(
                                !self.params.bake_to_new_layer
                                    && self.params.anim_mode != LightAnimMode::Static,
                                egui::Checkbox::new(
                                    &mut self.params.append_frames,
                                    i18n.tr("modal.proc_anim.append_frames"),
                                ),
                            );
                        },
                    );
                });

                ui.add_space(6.0);
                ui.separator();
                ui.horizontal(|ui| {
                    if ui
                        .button(format!("{} {}", FA_CHECK, i18n.tr("modal.light25d.bake")))
                        .clicked()
                    {
                        let frames = generate_light_loop_frames(
                            &source,
                            &self.depth_map,
                            &self.params,
                            &project.metadata.palette.colors,
                        );
                        action = Some(Light25dApplyAction {
                            frames,
                            append_after_current: self.params.append_frames
                                && self.params.anim_mode != LightAnimMode::Static,
                            bake_to_new_layer: self.params.bake_to_new_layer,
                        });
                        close_requested = true;
                    }
                    if ui
                        .button(format!("{} {}", FA_CLOSE, i18n.tr("modal.new_project.cancel")))
                        .clicked()
                    {
                        close_requested = true;
                    }
                    if ui
                        .button(format!(
                            "{} {}",
                            FA_RESET,
                            i18n.tr("modal.configure_hotkeys.reset")
                        ))
                        .clicked()
                    {
                        self.params = Light25dParams::default();
                        self.depth_map = DepthReliefMap::from_source_auto_bevel(&source);
                        self.last_sig = None;
                    }
                });
            });

        if close_requested || !window_open {
            self.open = false;
            self.dragging_light = None;
            self.last_paint_px = None;
        }

        action
    }

    fn handle_light_drag(&mut self, resp: &egui::Response, tex_rect: egui::Rect) {
        let to_norm = |pos: Pos2| -> [f32; 2] {
            let nx = ((pos.x - tex_rect.left()) / tex_rect.width().max(1.0)).clamp(-0.2, 1.2);
            let ny = ((pos.y - tex_rect.top()) / tex_rect.height().max(1.0)).clamp(-0.2, 1.2);
            [nx, ny]
        };

        if resp.drag_started_by(egui::PointerButton::Primary)
            || resp.clicked_by(egui::PointerButton::Primary)
        {
            if let Some(pos) = resp.interact_pointer_pos() {
                let mut hit = None;
                let mut best_d2 = 22.0f32 * 22.0;
                for (i, l) in self.params.lights.iter().enumerate() {
                    if !l.enabled {
                        continue;
                    }
                    let lx = tex_rect.left() + l.pos[0] * tex_rect.width();
                    let ly = tex_rect.top() + l.pos[1] * tex_rect.height();
                    let d2 = (pos.x - lx).powi(2) + (pos.y - ly).powi(2);
                    if d2 < best_d2 {
                        best_d2 = d2;
                        hit = Some(i);
                    }
                }
                if let Some(i) = hit {
                    self.selected_light = i;
                    self.dragging_light = Some(i);
                } else {
                    let sel = self.selected_light.min(3);
                    self.params.lights[sel].enabled = true;
                    self.params.lights[sel].pos = to_norm(pos);
                    self.dragging_light = Some(sel);
                }
            }
        }

        if resp.dragged_by(egui::PointerButton::Primary) {
            if let (Some(idx), Some(pos)) = (self.dragging_light, resp.interact_pointer_pos()) {
                self.params.lights[idx].pos = to_norm(pos);
            }
        }

        if resp.drag_stopped() {
            self.dragging_light = None;
        }
    }

    fn handle_depth_paint(
        &mut self,
        resp: &egui::Response,
        tex_rect: egui::Rect,
        dims: (u32, u32),
    ) {
        if dims.0 == 0 || dims.1 == 0 {
            return;
        }
        let to_px = |pos: Pos2| -> [f32; 2] {
            let nx = ((pos.x - tex_rect.left()) / tex_rect.width().max(1.0)).clamp(0.0, 1.0);
            let ny = ((pos.y - tex_rect.top()) / tex_rect.height().max(1.0)).clamp(0.0, 1.0);
            [nx * dims.0 as f32, ny * dims.1 as f32]
        };

        if resp.drag_started_by(egui::PointerButton::Primary)
            || resp.clicked_by(egui::PointerButton::Primary)
        {
            if let Some(pos) = resp.interact_pointer_pos() {
                let p = to_px(pos);
                self.depth_map.paint_dab(
                    p[0],
                    p[1],
                    self.brush_radius,
                    self.brush_mode,
                    self.brush_strength,
                    [0.0, -1.0],
                );
                self.last_paint_px = Some(p);
            }
        } else if resp.dragged_by(egui::PointerButton::Primary) {
            if let Some(pos) = resp.interact_pointer_pos() {
                let p = to_px(pos);
                let prev = self.last_paint_px.unwrap_or(p);
                self.depth_map.paint_stroke(
                    prev,
                    p,
                    self.brush_radius,
                    self.brush_mode,
                    self.brush_strength,
                );
                self.last_paint_px = Some(p);
            }
        }

        if resp.drag_stopped() {
            self.last_paint_px = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{I18n, Language};
    use crate::model::metadata::ProjectMetadata;
    use crate::model::project::Project;

    #[test]
    fn test_light25d_modal_layout_compact_and_vertical() {
        let ctx = Context::default();
        let i18n = I18n::new(Language::En);
        let project = Project::new(ProjectMetadata::default());
        let mut modal = Light25dModalState::default();
        modal.open_fresh();

        let raw_input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                Pos2::ZERO,
                Vec2::new(1280.0, 800.0),
            )),
            ..Default::default()
        };

        let mut win_rect = egui::Rect::NOTHING;
        for _ in 0..2 {
            let mut out = ctx.run_ui(raw_input.clone(), |ui| {
                let _ = modal.show(
                    ui.ctx(),
                    &i18n,
                    &project,
                    (BackgroundMode::DarkCheckerboard, [40, 40, 48, 255]),
                );
            });
            if let Some(rect) = out
                .shapes
                .iter()
                .map(|s| s.shape.visual_bounding_rect())
                .reduce(|a, b| a.union(b))
            {
                win_rect = rect;
            }
            out.textures_delta.clear();
        }

        assert!(
            win_rect.width() <= 800.0 && win_rect.width() >= 600.0,
            "2.5D Light modal width should be compact (600..=800px), got {}",
            win_rect.width()
        );
        assert!(
            win_rect.height() <= 720.0 && win_rect.height() >= 400.0,
            "2.5D Light modal height should be compact (400..=720px), got {}",
            win_rect.height()
        );
    }
}
