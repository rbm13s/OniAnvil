use crate::canvas::overlays::draw_preview_background;
use crate::canvas::viewport::BackgroundMode;
use crate::i18n::I18n;
use crate::io::settings::AppSettings;
use crate::model::fire_gen::{
    generate_fire_frames, generate_fire_on_frames, FireDitherMode, FireEmitterShape, FireGenConfig,
    FirePreset,
};
use crate::model::proc_anim::quantize_frames_to_palette;
use crate::model::project::Project;
use crate::theme::{FA_CLOSE, FA_FIRE, FA_PAUSE, FA_PLAY};
use crate::ui::color_picker::modern_color_picker_button;
use crate::ui::phase1_modals::{
    draw_fitted_texture, draw_gradient_preset_item, extract_all_frames,
    extract_frame_from_project, fit_texture_rect, palette_fingerprint, update_nearest_texture,
};
use egui::{Color32, Context, Pos2, RichText, Sense, Stroke, TextureHandle, Vec2, Window};
use image::RgbaImage;

pub struct FireApplyAction {
    pub frames: Vec<RgbaImage>,
    pub append_after_current: bool,
    pub bake_to_new_layer: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct FireGenSig {
    origin_x: i32,
    origin_y: i32,
    dir_x10: i32,
    emitter: u8,
    width_x10: u32,
    len_x10: u32,
    taper_x100: u32,
    turb_x100: u32,
    wind_x100: i32,
    cycles: u32,
    flicker_x100: u32,
    ember_x100: u32,
    smoke: bool,
    smoke_col: [u8; 4],
    core_col: [u8; 4],
    mid_col: [u8; 4],
    outer_col: [u8; 4],
    dither: u8,
    outline: Option<[u8; 4]>,
    frame_count: usize,
    seed: u32,
    preview_over_sprite: bool,
    allow_transparency: bool,
    sync_with_frames: bool,
    project_frame_count: usize,
    active_frame: usize,
    follow_ap: Option<usize>,
    use_current_palette: bool,
    palette_hash: u64,
}

pub struct FireGenModalState {
    pub open: bool,
    pub selected_preset: Option<FirePreset>,
    pub config: FireGenConfig,
    pub outline_enabled: bool,
    pub outline_color: [u8; 4],
    pub sync_with_frames: bool,
    pub append_frames: bool,
    pub bake_to_new_layer: bool,
    pub use_current_palette: bool,
    pub follow_action_point: Option<usize>,
    pub is_playing: bool,
    pub preview_idx: usize,
    pub acc_sec: f64,
    dragging_handle: Option<u8>,
    initialized_dims: Option<(u32, u32)>,
    preview_frames: Vec<RgbaImage>,
    last_sig: Option<FireGenSig>,
    texture: Option<TextureHandle>,
    last_tex_idx: Option<usize>,
}

impl Default for FireGenModalState {
    fn default() -> Self {
        Self {
            open: false,
            selected_preset: None,
            config: FireGenConfig::default(),
            outline_enabled: false,
            outline_color: [20, 18, 29, 255],
            sync_with_frames: false,
            append_frames: false,
            bake_to_new_layer: true,
            use_current_palette: false,
            follow_action_point: None,
            is_playing: true,
            preview_idx: 0,
            acc_sec: 0.0,
            dragging_handle: None,
            initialized_dims: None,
            preview_frames: Vec::new(),
            last_sig: None,
            texture: None,
            last_tex_idx: None,
        }
    }
}

impl FireGenModalState {
    pub fn open_fresh(&mut self, project_frame_count: usize, frame_w: u32, frame_h: u32) {
        self.open = true;
        self.sync_with_frames = project_frame_count > 1;
        if self.initialized_dims != Some((frame_w, frame_h)) {
            let max_dim = frame_w.max(frame_h).max(8) as f32;
            self.config.base_width = (frame_w as f32 * 0.28).clamp(3.0, max_dim);
            self.config.flame_length = (frame_h as f32 * 0.55).clamp(4.0, max_dim * 1.4);
            self.initialized_dims = Some((frame_w, frame_h));
        }
        self.last_sig = None;
        self.last_tex_idx = None;
        self.preview_idx = 0;
        self.acc_sec = 0.0;
    }

    fn tracked_origins(&self, project: &Project) -> Option<Vec<[f32; 2]>> {
        let ap_idx = self.follow_action_point?;
        if ap_idx >= project.metadata.pivot.action_points.len() {
            return None;
        }
        let count = project.metadata.frame_count.max(1) as usize;
        let fw = (project.metadata.frame_width.max(1) as f32 - 1.0).max(1.0);
        let fh = (project.metadata.frame_height.max(1) as f32 - 1.0).max(1.0);
        let fallback = &project.metadata.pivot.action_points[ap_idx];
        let mut out = Vec::with_capacity(count);
        for f_idx in 0..count {
            let (ax, ay) = project
                .metadata
                .get_frame_action_point(f_idx, ap_idx)
                .unwrap_or((fallback.x, fallback.y));
            out.push([
                (ax as f32 / fw).clamp(0.0, 1.0),
                (ay as f32 / fh).clamp(0.0, 1.0),
            ]);
        }
        Some(out)
    }

    fn compute_sig(&self, project: &Project, effective_sync: bool) -> FireGenSig {
        let project_frame_count = project.metadata.frame_count.max(1) as usize;
        let preview_over_sprite = self.config.composite_over_sprite || self.bake_to_new_layer;
        FireGenSig {
            origin_x: (self.config.origin[0] * 100.0) as i32,
            origin_y: (self.config.origin[1] * 100.0) as i32,
            dir_x10: (self.config.direction_deg * 10.0) as i32,
            emitter: match self.config.emitter {
                FireEmitterShape::Point => 0,
                FireEmitterShape::Line => 1,
                FireEmitterShape::Circle => 2,
            },
            width_x10: (self.config.base_width * 10.0) as u32,
            len_x10: (self.config.flame_length * 10.0) as u32,
            taper_x100: (self.config.taper * 100.0) as u32,
            turb_x100: (self.config.turbulence * 100.0) as u32,
            wind_x100: (self.config.wind * 100.0) as i32,
            cycles: self.config.speed_cycles,
            flicker_x100: (self.config.flicker * 100.0) as u32,
            ember_x100: (self.config.ember_density * 100.0) as u32,
            smoke: self.config.smoke_enabled,
            smoke_col: self.config.smoke_color,
            core_col: self.config.core_color,
            mid_col: self.config.mid_color,
            outer_col: self.config.outer_color,
            dither: match self.config.dither {
                FireDitherMode::None => 0,
                FireDitherMode::Bayer4x4 => 1,
                FireDitherMode::Checker => 2,
            },
            outline: self.config.outline_color,
            frame_count: self.config.frame_count,
            seed: self.config.seed,
            preview_over_sprite,
            allow_transparency: self.config.allow_transparency,
            sync_with_frames: effective_sync,
            project_frame_count,
            active_frame: project.active_frame,
            follow_ap: self.follow_action_point,
            use_current_palette: self.use_current_palette,
            palette_hash: if self.use_current_palette {
                palette_fingerprint(&project.metadata.palette.colors)
            } else {
                0
            },
        }
    }

    fn build_frames(
        &self,
        project: &Project,
        effective_sync: bool,
        composite_over_sprite: bool,
    ) -> Vec<RgbaImage> {
        let mut cfg = self.config.clone();
        cfg.composite_over_sprite = composite_over_sprite;
        let origins = self.tracked_origins(project);
        let mut frames = if effective_sync {
            let base_frames = extract_all_frames(project);
            generate_fire_on_frames(&base_frames, origins.as_deref(), &cfg)
        } else {
            let src = extract_frame_from_project(project, project.active_frame);
            if let Some(list) = origins {
                if let Some(orig) = list.get(project.active_frame).copied() {
                    cfg.origin = orig;
                }
            }
            generate_fire_frames(&src, &cfg)
        };
        if self.use_current_palette {
            quantize_frames_to_palette(&mut frames, &project.metadata.palette.colors);
        }
        frames
    }

    pub fn show(
        &mut self,
        ctx: &Context,
        i18n: &I18n,
        project: &Project,
        bg: (BackgroundMode, [u8; 4]),
        mut settings: Option<&mut AppSettings>,
    ) -> Option<FireApplyAction> {
        if !self.open {
            return None;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.open = false;
            return None;
        }

        let mut action = None;
        let mut close_requested = false;
        let mut window_open = self.open;
        let fw = project.metadata.frame_width.max(1);
        let fh = project.metadata.frame_height.max(1);
        let max_size_slider = (fw.max(fh) as f32 * 1.5).clamp(16.0, 96.0);

        Window::new(i18n.tr("modal.fire_gen.title"))
            .open(&mut window_open)
            .collapsible(false)
            .auto_sized()
            .max_width(740.0)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.viewport_rect().center())
            .constrain(true)
            .show(ctx, |ui| {
                self.config.outline_color = if self.outline_enabled {
                    Some(self.outline_color)
                } else {
                    None
                };

                if let Some(ap_idx) = self.follow_action_point {
                    if ap_idx >= project.metadata.pivot.action_points.len() {
                        self.follow_action_point = None;
                    }
                }

                let project_frame_count = project.metadata.frame_count.max(1) as usize;
                let effective_sync = self.sync_with_frames && project_frame_count > 1;
                let sig = self.compute_sig(project, effective_sync);
                if self.last_sig != Some(sig) {
                    let show_sprite = self.config.composite_over_sprite || self.bake_to_new_layer;
                    self.preview_frames = self.build_frames(project, effective_sync, show_sprite);
                    self.last_sig = Some(sig);
                    self.last_tex_idx = None;
                }

                let len = self.preview_frames.len().max(1);
                if self.preview_idx >= len {
                    self.preview_idx = 0;
                }
                if self.is_playing && len > 1 {
                    let dt = ctx.input(|i| i.unstable_dt as f64).min(0.1);
                    self.acc_sec += dt;
                    if self.acc_sec >= 0.1 {
                        self.acc_sec -= 0.1;
                        self.preview_idx = (self.preview_idx + 1) % len;
                    }
                    ctx.request_repaint_after(std::time::Duration::from_millis(20));
                }

                if self.texture.is_none() || self.last_tex_idx != Some(self.preview_idx) {
                    if let Some(img) = self.preview_frames.get(self.preview_idx) {
                        update_nearest_texture(ctx, &mut self.texture, "fire_gen_prev", img);
                        self.last_tex_idx = Some(self.preview_idx);
                    }
                }

                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        let canvas_sz = Vec2::splat(380.0);
                        let (rect, resp) = ui.allocate_exact_size(canvas_sz, Sense::click_and_drag());
                        let img_rect = if let Some(tex) = &self.texture {
                            let r = fit_texture_rect(rect, tex);
                            draw_preview_background(ui.painter(), r, bg.0, bg.1, 10.0);
                            draw_fitted_texture(ui.painter(), r, tex)
                        } else {
                            draw_preview_background(ui.painter(), rect, bg.0, bg.1, 10.0);
                            rect
                        };

                        let manual_orig = self.follow_action_point.is_none();
                        if manual_orig {
                            let orig_pos = Pos2::new(
                                img_rect.min.x + self.config.origin[0] * img_rect.width(),
                                img_rect.min.y + self.config.origin[1] * img_rect.height(),
                            );
                            let rad = (self.config.direction_deg - 90.0).to_radians();
                            let scale_x = img_rect.width() / fw as f32;
                            let scale_y = img_rect.height() / fh as f32;
                            let tip_pos = Pos2::new(
                                orig_pos.x + rad.cos() * self.config.flame_length * scale_x,
                                orig_pos.y + rad.sin() * self.config.flame_length * scale_y,
                            );

                            let ov = ui.painter().with_clip_rect(img_rect);
                            ov.line_segment(
                                [orig_pos, tip_pos],
                                Stroke::new(1.5, Color32::from_rgba_unmultiplied(120, 220, 255, 160)),
                            );
                            ov.circle_filled(orig_pos, 5.5, Color32::from_rgb(255, 185, 65));
                            ov.circle_stroke(orig_pos, 5.5, Stroke::new(1.5, Color32::BLACK));
                            ov.circle_filled(tip_pos, 5.0, Color32::from_rgb(85, 220, 255));
                            ov.circle_stroke(tip_pos, 5.0, Stroke::new(1.5, Color32::BLACK));

                            if !ui.input(|i| i.pointer.button_down(egui::PointerButton::Primary)) {
                                self.dragging_handle = None;
                            } else if let Some(pos) = resp.interact_pointer_pos() {
                                if self.dragging_handle.is_none()
                                    && ui.input(|i| i.pointer.button_pressed(egui::PointerButton::Primary))
                                {
                                    if pos.distance(tip_pos) <= 12.0 {
                                        self.dragging_handle = Some(1);
                                    } else if pos.distance(orig_pos) <= 14.0 || resp.hovered() {
                                        self.dragging_handle = Some(0);
                                    }
                                }
                                match self.dragging_handle {
                                    Some(0) => {
                                        let nx = ((pos.x - img_rect.min.x) / img_rect.width().max(1.0))
                                            .clamp(0.0, 1.0);
                                        let ny = ((pos.y - img_rect.min.y) / img_rect.height().max(1.0))
                                            .clamp(0.0, 1.0);
                                        self.config.origin = [nx, ny];
                                    }
                                    Some(1) => {
                                        let dx = (pos.x - orig_pos.x) / scale_x.max(0.1);
                                        let dy = (pos.y - orig_pos.y) / scale_y.max(0.1);
                                        let deg = (dy.atan2(dx).to_degrees() + 90.0).rem_euclid(360.0);
                                        self.config.direction_deg = deg;
                                        self.config.flame_length =
                                            (dx * dx + dy * dy).sqrt().clamp(2.0, max_size_slider);
                                    }
                                    _ => {}
                                }
                            }
                        }

                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            if ui.button(if self.is_playing { FA_PAUSE } else { FA_PLAY }).clicked() {
                                self.is_playing = !self.is_playing;
                            }
                            ui.label(format!("{}/{}", self.preview_idx + 1, len));
                            ui.separator();
                            if ui.button(i18n.tr("modal.fire_gen.randomize")).clicked() {
                                let mut rng = self.config.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                                fn next_u32(s: &mut u32) -> u32 {
                                    *s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                                    *s
                                }
                                fn next_f32(s: &mut u32, lo: f32, hi: f32) -> f32 {
                                    let t = (next_u32(s) >> 8) as f32 / ((1u32 << 24) as f32);
                                    lo + (hi - lo) * t
                                }

                                let keep_origin = self.config.origin;
                                let keep_width = self.config.base_width;
                                let keep_len = self.config.flame_length;
                                let keep_dir = self.config.direction_deg;

                                let preset = FirePreset::ALL[(next_u32(&mut rng) as usize) % FirePreset::ALL.len()];
                                preset.apply_to(&mut self.config);
                                self.selected_preset = Some(preset);

                                self.config.origin = keep_origin;
                                self.config.base_width = keep_width;
                                self.config.flame_length = keep_len;
                                self.config.direction_deg = keep_dir;
                                self.config.seed = next_u32(&mut rng);
                                self.config.emitter = match next_u32(&mut rng) % 3 {
                                    0 => FireEmitterShape::Point,
                                    1 => FireEmitterShape::Line,
                                    _ => FireEmitterShape::Circle,
                                };
                                self.config.taper = (next_f32(&mut rng, 0.40, 1.15) * 20.0).round() / 20.0;
                                self.config.turbulence = (next_f32(&mut rng, 0.15, 0.95) * 20.0).round() / 20.0;
                                self.config.wind = (next_f32(&mut rng, -0.65, 0.65) * 20.0).round() / 20.0;
                                self.config.flicker = (next_f32(&mut rng, 0.10, 0.75) * 20.0).round() / 20.0;
                                self.config.ember_density = (next_f32(&mut rng, 0.0, 0.85) * 20.0).round() / 20.0;
                                self.config.smoke_enabled = (next_u32(&mut rng) & 1) == 0;
                                self.config.dither = match next_u32(&mut rng) % 3 {
                                    0 => FireDitherMode::None,
                                    1 => FireDitherMode::Bayer4x4,
                                    _ => FireDitherMode::Checker,
                                };
                            }
                        });
                        ui.small(i18n.tr("modal.fire_gen.hint"));
                    });

                    ui.add_space(10.0);

                    let max_scroll_h = (ctx.viewport_rect().height() - 140.0).clamp(540.0, 660.0);
                    ui.allocate_ui_with_layout(
                        egui::vec2(310.0, max_scroll_h),
                        egui::Layout::top_down(egui::Align::LEFT),
                        |ui| {
                            egui::ScrollArea::vertical()
                                .auto_shrink([true, true])
                                .max_height(max_scroll_h)
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(i18n.tr("panel.palette.preset"));
                                    let preset_text = self
                                        .selected_preset
                                        .map(|p| i18n.tr(p.label_key()))
                                        .unwrap_or_else(|| i18n.tr("modal.fire_gen.choose_preset"));
                                    egui::ComboBox::from_id_salt("fire_gen_preset")
                                        .selected_text(preset_text)
                                        .width(175.0)
                                        .show_ui(ui, |ui| {
                                            for &preset in FirePreset::ALL {
                                                let (c0, c1) = preset.preview_colors();
                                                if draw_gradient_preset_item(
                                                    ui,
                                                    i18n.tr(preset.label_key()),
                                                    c0,
                                                    c1,
                                                    self.selected_preset == Some(preset),
                                                ) {
                                                    preset.apply_to(&mut self.config);
                                                    self.selected_preset = Some(preset);
                                                }
                                            }
                                        });
                                });

                                ui.horizontal(|ui| {
                                    ui.label(i18n.tr("modal.fire_gen.emitter"));
                                    ui.selectable_value(
                                        &mut self.config.emitter,
                                        FireEmitterShape::Point,
                                        i18n.tr("modal.fire_gen.emitter_point"),
                                    );
                                    ui.selectable_value(
                                        &mut self.config.emitter,
                                        FireEmitterShape::Line,
                                        i18n.tr("modal.fire_gen.emitter_line"),
                                    );
                                    ui.selectable_value(
                                        &mut self.config.emitter,
                                        FireEmitterShape::Circle,
                                        i18n.tr("modal.fire_gen.emitter_circle"),
                                    );
                                });

                                ui.horizontal(|ui| {
                                    ui.label(i18n.tr("modal.fire_gen.direction"));
                                    for (lbl, deg) in [("↑", 0.0), ("→", 90.0), ("↓", 180.0), ("←", 270.0)] {
                                        if ui.small_button(lbl).clicked() {
                                            self.config.direction_deg = deg;
                                        }
                                    }
                                    ui.add(egui::DragValue::new(&mut self.config.direction_deg).range(0.0..=360.0).suffix("°"));
                                });

                                ui.add(egui::Slider::new(&mut self.config.base_width, 1.0..=max_size_slider).text(i18n.tr("modal.fire_gen.width")));
                                ui.add(egui::Slider::new(&mut self.config.flame_length, 2.0..=max_size_slider).text(i18n.tr("modal.fire_gen.length")));
                                ui.add(egui::Slider::new(&mut self.config.taper, 0.0..=1.4).text(i18n.tr("modal.fire_gen.taper")));
                                ui.add_enabled(
                                    !effective_sync,
                                    egui::Slider::new(&mut self.config.frame_count, 2..=16).text("Frames"),
                                );
                                ui.add(egui::Slider::new(&mut self.config.turbulence, 0.0..=1.0).text(i18n.tr("modal.fire_gen.turbulence")));
                                ui.add(egui::Slider::new(&mut self.config.wind, -1.0..=1.0).text(i18n.tr("modal.fire_gen.wind")));
                                ui.add(egui::Slider::new(&mut self.config.flicker, 0.0..=1.0).text(i18n.tr("modal.fire_gen.flicker")));
                                ui.add(egui::Slider::new(&mut self.config.ember_density, 0.0..=1.0).text(i18n.tr("modal.fire_gen.embers")));
                                ui.add(egui::Slider::new(&mut self.config.speed_cycles, 1..=4).text(i18n.tr("modal.fire_gen.speed")));

                                ui.horizontal(|ui| {
                                    ui.label(i18n.tr("modal.fire_gen.dither"));
                                    ui.selectable_value(&mut self.config.dither, FireDitherMode::None, i18n.tr("context.gradient_dither_none"));
                                    ui.selectable_value(&mut self.config.dither, FireDitherMode::Bayer4x4, "Bayer 4×4");
                                    ui.selectable_value(&mut self.config.dither, FireDitherMode::Checker, "Checker");
                                });

                                ui.horizontal(|ui| {
                                    ui.label(i18n.tr("modal.fire_gen.colors"));
                                    modern_color_picker_button(ui, "fire_core", &mut self.config.core_color, i18n, settings.as_deref_mut());
                                    modern_color_picker_button(ui, "fire_mid", &mut self.config.mid_color, i18n, settings.as_deref_mut());
                                    modern_color_picker_button(ui, "fire_outer", &mut self.config.outer_color, i18n, settings.as_deref_mut());
                                });

                                ui.horizontal(|ui| {
                                    ui.checkbox(&mut self.config.smoke_enabled, i18n.tr("modal.fire_gen.smoke"));
                                    if self.config.smoke_enabled {
                                        modern_color_picker_button(ui, "fire_smoke", &mut self.config.smoke_color, i18n, settings.as_deref_mut());
                                    }
                                    ui.checkbox(&mut self.outline_enabled, "Outline");
                                    if self.outline_enabled {
                                        modern_color_picker_button(ui, "fire_ol", &mut self.outline_color, i18n, settings);
                                    }
                                });

                                if !project.metadata.pivot.action_points.is_empty() {
                                    ui.horizontal(|ui| {
                                        ui.label(i18n.tr("modal.fire_gen.follow_ap"));
                                        let cur_label = self
                                            .follow_action_point
                                            .and_then(|idx| project.metadata.pivot.action_points.get(idx))
                                            .map(|pt| pt.name.as_str())
                                            .unwrap_or("-");
                                        egui::ComboBox::from_id_salt("fire_follow_ap")
                                            .selected_text(cur_label)
                                            .width(130.0)
                                            .show_ui(ui, |ui| {
                                                ui.selectable_value(&mut self.follow_action_point, None, "-");
                                                for (idx, pt) in project.metadata.pivot.action_points.iter().enumerate() {
                                                    ui.selectable_value(&mut self.follow_action_point, Some(idx), &pt.name);
                                                }
                                            });
                                    });
                                }

                                ui.checkbox(&mut self.config.allow_transparency, i18n.tr("modal.fire_gen.transparency"));
                                ui.checkbox(&mut self.bake_to_new_layer, i18n.tr("modal.fire_gen.new_layer"));
                                ui.add_enabled(
                                    !self.bake_to_new_layer,
                                    egui::Checkbox::new(
                                        &mut self.config.composite_over_sprite,
                                        i18n.tr("modal.fire_gen.keep_sprite"),
                                    ),
                                );
                                ui.checkbox(&mut self.use_current_palette, i18n.tr("modal.proc_anim.use_palette"));
                                ui.add_enabled(
                                    project_frame_count > 1,
                                    egui::Checkbox::new(
                                        &mut self.sync_with_frames,
                                        format!("{} ({})", i18n.tr("modal.slash_arc.sync_frames"), project_frame_count),
                                    ),
                                );
                                ui.add_enabled(
                                    !effective_sync && !self.bake_to_new_layer,
                                    egui::Checkbox::new(
                                        &mut self.append_frames,
                                        i18n.tr("modal.proc_anim.append_frames"),
                                    ),
                                );
                            });
                    });
                });

                ui.separator();
                ui.horizontal(|ui| {
                    if ui
                        .button(RichText::new(format!("{FA_FIRE} {}", i18n.tr("modal.fire_gen.bake"))).strong())
                        .clicked()
                    {
                        let frames = if self.bake_to_new_layer {
                            self.build_frames(project, effective_sync, false)
                        } else {
                            self.build_frames(project, effective_sync, self.config.composite_over_sprite)
                        };
                        let append = if effective_sync || self.bake_to_new_layer {
                            false
                        } else {
                            self.append_frames
                        };
                        action = Some(FireApplyAction {
                            frames,
                            append_after_current: append,
                            bake_to_new_layer: self.bake_to_new_layer,
                        });
                        close_requested = true;
                    }
                    if ui
                        .button(format!("{FA_CLOSE} {}", i18n.tr("modal.modify_sel.cancel")))
                        .clicked()
                    {
                        close_requested = true;
                    }
                    if ui.button(i18n.tr("modal.configure_hotkeys.reset")).clicked() {
                        self.config = FireGenConfig::default();
                        self.initialized_dims = None;
                        self.selected_preset = None;
                        self.bake_to_new_layer = true;
                        self.append_frames = false;
                        self.sync_with_frames = false;
                    }
                });
            });

        self.open = window_open && !close_requested;
        action
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::metadata::ProjectMetadata;

    #[test]
    fn test_fire_modal_layout_compact_and_vertical() {
        let ctx = egui::Context::default();
        let i18n = I18n::new(crate::i18n::Language::En);
        let meta = ProjectMetadata::new_config("fire_test".to_string(), 64, 64, 4, 2, None);
        let project = Project::new(meta);
        let mut modal = FireGenModalState::default();
        modal.open_fresh(4, 64, 64);

        let raw_input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1280.0, 720.0),
            )),
            ..Default::default()
        };

        let mut win_rect = egui::Rect::NOTHING;
        for _ in 0..2 {
            let mut output = ctx.run_ui(raw_input.clone(), |ui| {
                modal.show(
                    ui.ctx(),
                    &i18n,
                    &project,
                    (BackgroundMode::DarkCheckerboard, [40, 40, 48, 255]),
                    None,
                );
            });
            win_rect = egui::Rect::NOTHING;
            let mut best_area = 0.0_f32;
            for s in &output.shapes {
                let r = s.shape.visual_bounding_rect();
                let area = if r.is_positive() { r.width() * r.height() } else { 0.0 };
                if area > best_area {
                    best_area = area;
                    win_rect = r;
                }
            }
            output.textures_delta.clear();
        }

        assert!(
            win_rect.width() >= 600.0 && win_rect.width() <= 765.0,
            "Expected compact Fire modal width in 600..=765, got {}",
            win_rect.width()
        );
        assert!(
            win_rect.height() >= 450.0 && win_rect.height() <= 700.0,
            "Expected vertical Fire modal height in 450..=700, got {}",
            win_rect.height()
        );
    }
}
