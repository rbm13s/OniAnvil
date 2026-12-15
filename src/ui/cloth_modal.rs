use crate::canvas::overlays::draw_preview_background;
use crate::canvas::viewport::BackgroundMode;
use crate::i18n::I18n;
use crate::model::cloth_gen::{generate_cloth_loop_frames, ClothGenParams, ClothPreset};
use crate::model::project::Project;
use crate::theme::{FA_CHECK, FA_CLOSE, FA_PAUSE, FA_PLAY, FA_RESET};
use crate::ui::phase1_modals::{
    draw_fitted_texture, extract_frame_from_project, fit_texture_rect, palette_fingerprint,
    update_nearest_texture,
};
use egui::{Color32, Context, Pos2, RichText, Sense, Stroke, TextureHandle, Vec2, Window};
use image::RgbaImage;

pub struct ClothApplyAction {
    pub frames: Vec<RgbaImage>,
    pub append_after_current: bool,
    pub bake_to_new_layer: bool,
}

#[derive(Clone, PartialEq, Eq)]
struct ClothGenSig {
    pins_q: Vec<(i32, i32)>,
    pin_radius_x1000: i32,
    frame_count: usize,
    wind_angle_x10: i32,
    wind_strength_x1000: i32,
    wave_amp_x100: i32,
    wave_freq_x100: i32,
    gust_x1000: i32,
    fold_x1000: i32,
    use_palette: bool,
    palette_hash: u64,
    active_frame: usize,
    active_layer: usize,
    frame_w: u32,
    frame_h: u32,
}

pub struct ClothGenModalState {
    pub open: bool,
    pub params: ClothGenParams,
    pub is_playing: bool,
    pub preview_idx: usize,
    pub acc_sec: f64,
    dragging_pin: Option<usize>,
    preview_frames: Vec<RgbaImage>,
    last_sig: Option<ClothGenSig>,
    texture: Option<TextureHandle>,
    last_tex_idx: Option<usize>,
}

impl Default for ClothGenModalState {
    fn default() -> Self {
        Self {
            open: false,
            params: ClothGenParams::default(),
            is_playing: true,
            preview_idx: 0,
            acc_sec: 0.0,
            dragging_pin: None,
            preview_frames: Vec::new(),
            last_sig: None,
            texture: None,
            last_tex_idx: None,
        }
    }
}

impl ClothGenModalState {
    pub fn open_fresh(&mut self) {
        self.open = true;
        self.is_playing = true;
        self.preview_idx = 0;
        self.acc_sec = 0.0;
        self.dragging_pin = None;
        self.last_sig = None;
        self.last_tex_idx = None;
    }

    fn current_sig(&self, project: &Project) -> ClothGenSig {
        let p = &self.params;
        ClothGenSig {
            pins_q: p
                .pins
                .iter()
                .map(|&[x, y]| ((x * 1000.0).round() as i32, (y * 1000.0).round() as i32))
                .collect(),
            pin_radius_x1000: (p.pin_radius * 1000.0).round() as i32,
            frame_count: p.frame_count,
            wind_angle_x10: (p.wind_angle_deg * 10.0).round() as i32,
            wind_strength_x1000: (p.wind_strength * 1000.0).round() as i32,
            wave_amp_x100: (p.wave_amplitude * 100.0).round() as i32,
            wave_freq_x100: (p.wave_frequency * 100.0).round() as i32,
            gust_x1000: (p.gust_intensity * 1000.0).round() as i32,
            fold_x1000: (p.fold_shading * 1000.0).round() as i32,
            use_palette: p.use_palette,
            palette_hash: palette_fingerprint(&project.metadata.palette.colors),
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
    ) -> Option<ClothApplyAction> {
        if !self.open {
            return None;
        }

        let mut action = None;
        let mut window_open = self.open;
        let mut close_requested = false;

        let sig = self.current_sig(project);
        if self.last_sig.as_ref() != Some(&sig) {
            let source = extract_frame_from_project(project, project.active_frame);
            self.preview_frames =
                generate_cloth_loop_frames(&source, &self.params, &project.metadata.palette.colors);
            self.last_sig = Some(sig);
            self.last_tex_idx = None;
            if self.preview_idx >= self.preview_frames.len() {
                self.preview_idx = 0;
            }
        }

        if self.is_playing && self.preview_frames.len() > 1 {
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
                update_nearest_texture(ctx, &mut self.texture, "cloth_gen_preview", frame);
                self.last_tex_idx = Some(self.preview_idx);
            }
        }

        Window::new(i18n.tr("modal.cloth.title"))
            .open(&mut window_open)
            .collapsible(false)
            .resizable(false)
            .auto_sized()
            .max_width(740.0)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.viewport_rect().center())
            .constrain(true)
            .show(ctx, |ui| {
                ui.horizontal_top(|ui| {
                    // Left column: interactive 380x380 preview + pin handles
                    ui.vertical(|ui| {
                        let preview_size = Vec2::splat(380.0);
                        let (rect, resp) = ui.allocate_exact_size(
                            preview_size,
                            Sense::click_and_drag(),
                        );
                        draw_preview_background(ui.painter(), rect, bg.0, bg.1, 12.0);

                        let fitted = if let Some(tex) = &self.texture {
                            draw_fitted_texture(ui.painter(), rect, tex);
                            fit_texture_rect(rect, tex)
                        } else {
                            rect
                        };

                        // Pin drag / add / remove interaction
                        let to_screen = |nx: f32, ny: f32| -> Pos2 {
                            Pos2::new(
                                fitted.min.x + nx * fitted.width(),
                                fitted.min.y + ny * fitted.height(),
                            )
                        };
                        let to_norm = |pos: Pos2| -> [f32; 2] {
                            let nx = ((pos.x - fitted.min.x) / fitted.width().max(1.0))
                                .clamp(0.0, 1.0);
                            let ny = ((pos.y - fitted.min.y) / fitted.height().max(1.0))
                                .clamp(0.0, 1.0);
                            [nx, ny]
                        };

                        if resp.drag_started_by(egui::PointerButton::Primary) {
                            if let Some(pos) = resp.interact_pointer_pos() {
                                self.dragging_pin = self
                                    .params
                                    .pins
                                    .iter()
                                    .enumerate()
                                    .filter_map(|(i, &[px, py])| {
                                        let d = to_screen(px, py).distance(pos);
                                        (d <= 14.0).then_some((i, d))
                                    })
                                    .min_by(|a, b| a.1.total_cmp(&b.1))
                                    .map(|(i, _)| i);
                            }
                        }
                        if resp.dragged_by(egui::PointerButton::Primary) {
                            if let (Some(idx), Some(pos)) =
                                (self.dragging_pin, resp.interact_pointer_pos())
                            {
                                if let Some(pin) = self.params.pins.get_mut(idx) {
                                    *pin = to_norm(pos);
                                }
                            }
                        }
                        if resp.drag_stopped() {
                            self.dragging_pin = None;
                        }
                        if resp.clicked_by(egui::PointerButton::Primary) {
                            if let Some(pos) = resp.interact_pointer_pos() {
                                let near_existing = self
                                    .params
                                    .pins
                                    .iter()
                                    .any(|&[px, py]| to_screen(px, py).distance(pos) <= 14.0);
                                if !near_existing && self.params.pins.len() < 8 {
                                    self.params.pins.push(to_norm(pos));
                                }
                            }
                        }
                        if resp.clicked_by(egui::PointerButton::Secondary) && self.params.pins.len() > 1 {
                            if let Some(pos) = resp.interact_pointer_pos() {
                                if let Some((idx, _)) = self
                                    .params
                                    .pins
                                    .iter()
                                    .enumerate()
                                    .filter_map(|(i, &[px, py])| {
                                        let d = to_screen(px, py).distance(pos);
                                        (d <= 14.0).then_some((i, d))
                                    })
                                    .min_by(|a, b| a.1.total_cmp(&b.1))
                                {
                                    self.params.pins.remove(idx);
                                }
                            }
                        }

                        // Paint pins & radius indicators
                        let painter = ui.painter().with_clip_rect(rect);
                        let radius_px =
                            self.params.pin_radius * fitted.width().min(fitted.height());
                        for &[px, py] in &self.params.pins {
                            let center = to_screen(px, py);
                            painter.circle_stroke(
                                center,
                                radius_px.max(6.0),
                                Stroke::new(1.0, Color32::from_rgba_unmultiplied(80, 210, 255, 130)),
                            );
                            painter.circle_filled(center, 5.0, Color32::from_rgb(255, 200, 50));
                            painter.circle_stroke(center, 5.0, Stroke::new(1.5, Color32::BLACK));
                        }

                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            let icon = if self.is_playing { FA_PAUSE } else { FA_PLAY };
                            if ui.button(icon).clicked() {
                                self.is_playing = !self.is_playing;
                            }
                            ui.label(format!(
                                "{}/{}",
                                self.preview_idx + 1,
                                self.preview_frames.len().max(1)
                            ));
                        });
                        ui.label(
                            RichText::new(i18n.tr("modal.cloth.pin_hint"))
                                .small()
                                .weak(),
                        );
                    });

                    ui.add_space(10.0);

                    // Right column: vertical controls (310px)
                    ui.allocate_ui_with_layout(
                        Vec2::new(310.0, 0.0),
                        egui::Layout::top_down(egui::Align::LEFT),
                        |ui| {
                            ui.horizontal(|ui| {
                                ui.label(i18n.tr("modal.cloth.preset"));
                                egui::ComboBox::from_id_salt("cloth_preset_combo")
                                    .selected_text(i18n.tr(self.params.preset.i18n_key()))
                                    .show_ui(ui, |ui| {
                                        for preset in ClothPreset::ALL {
                                            if ui
                                                .selectable_label(
                                                    self.params.preset == preset,
                                                    i18n.tr(preset.i18n_key()),
                                                )
                                                .clicked()
                                            {
                                                let keep_pal = self.params.use_palette;
                                                let keep_layer = self.params.bake_to_new_layer;
                                                let keep_append = self.params.append_after_current;
                                                let keep_frames = self.params.frame_count;
                                                self.params = ClothGenParams::from_preset(preset);
                                                self.params.use_palette = keep_pal;
                                                self.params.bake_to_new_layer = keep_layer;
                                                self.params.append_after_current = keep_append;
                                                self.params.frame_count = keep_frames;
                                            }
                                        }
                                    });
                            });

                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.label(i18n.tr("modal.cloth.frames"));
                                for n in [4usize, 6, 8, 12, 16] {
                                    if ui
                                        .selectable_label(
                                            self.params.frame_count == n,
                                            format!("{n}"),
                                        )
                                        .clicked()
                                    {
                                        self.params.frame_count = n;
                                    }
                                }
                            });

                            ui.add_space(6.0);
                            egui::Grid::new("cloth_params_grid")
                                .num_columns(2)
                                .min_col_width(0.0)
                                .spacing([8.0, 4.0])
                                .show(ui, |ui| {
                                    ui.label(i18n.tr("modal.cloth.wind_strength"));
                                    ui.add(egui::Slider::new(
                                        &mut self.params.wind_strength,
                                        0.0..=1.0,
                                    ));
                                    ui.end_row();

                                    ui.label(i18n.tr("modal.cloth.wind_angle"));
                                    ui.add(
                                        egui::Slider::new(
                                            &mut self.params.wind_angle_deg,
                                            -180.0..=180.0,
                                        )
                                        .suffix("°"),
                                    );
                                    ui.end_row();

                                    ui.label(i18n.tr("modal.cloth.wave_amp"));
                                    ui.add(
                                        egui::Slider::new(
                                            &mut self.params.wave_amplitude,
                                            0.0..=12.0,
                                        )
                                        .suffix(" px"),
                                    );
                                    ui.end_row();

                                    ui.label(i18n.tr("modal.cloth.wave_freq"));
                                    ui.add(egui::Slider::new(
                                        &mut self.params.wave_frequency,
                                        0.4..=4.0,
                                    ));
                                    ui.end_row();

                                    ui.label(i18n.tr("modal.cloth.gust"));
                                    ui.add(egui::Slider::new(
                                        &mut self.params.gust_intensity,
                                        0.0..=1.0,
                                    ));
                                    ui.end_row();

                                    ui.label(i18n.tr("modal.cloth.fold_shading"));
                                    ui.add(egui::Slider::new(
                                        &mut self.params.fold_shading,
                                        0.0..=1.0,
                                    ));
                                    ui.end_row();

                                    ui.label(i18n.tr("modal.cloth.pin_radius"));
                                    ui.add(egui::Slider::new(
                                        &mut self.params.pin_radius,
                                        0.02..=0.35,
                                    ));
                                    ui.end_row();
                                });

                            ui.add_space(6.0);
                            ui.checkbox(
                                &mut self.params.use_palette,
                                i18n.tr("modal.proc_anim.use_palette"),
                            );
                            ui.checkbox(
                                &mut self.params.bake_to_new_layer,
                                i18n.tr("modal.fire_gen.new_layer"),
                            );
                            ui.add_enabled_ui(!self.params.bake_to_new_layer, |ui| {
                                ui.checkbox(
                                    &mut self.params.append_after_current,
                                    i18n.tr("modal.proc_anim.append_frames"),
                                );
                            });
                        },
                    );
                });

                ui.add_space(6.0);
                ui.separator();
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if ui
                        .button(format!("{FA_CHECK} {}", i18n.tr("modal.cloth.bake")))
                        .clicked()
                    {
                        action = Some(ClothApplyAction {
                            frames: self.preview_frames.clone(),
                            append_after_current: self.params.append_after_current,
                            bake_to_new_layer: self.params.bake_to_new_layer,
                        });
                        close_requested = true;
                    }
                    if ui
                        .button(format!("{FA_CLOSE} {}", i18n.tr("modal.new_project.cancel")))
                        .clicked()
                    {
                        close_requested = true;
                    }
                    if ui
                        .button(format!("{FA_RESET} {}", i18n.tr("modal.configure_hotkeys.reset")))
                        .clicked()
                    {
                        let preset = self.params.preset;
                        self.params = ClothGenParams::from_preset(preset);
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
    fn test_cloth_modal_layout_compact_and_vertical() {
        let ctx = egui::Context::default();
        let i18n = I18n::default();
        let meta = ProjectMetadata::new_config("cloth_test".to_string(), 48, 48, 4, 2, None);
        let project = Project::new(meta);
        let mut modal = ClothGenModalState::default();
        modal.open_fresh();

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
                let _ = modal.show(
                    ui.ctx(),
                    &i18n,
                    &project,
                    (BackgroundMode::DarkCheckerboard, [40, 40, 48, 255]),
                );
            });
            win_rect = egui::Rect::NOTHING;
            let mut best_area = 0.0_f32;
            for s in &output.shapes {
                let r = s.shape.visual_bounding_rect();
                let area = if r.is_positive() {
                    r.width() * r.height()
                } else {
                    0.0
                };
                if area > best_area {
                    best_area = area;
                    win_rect = r;
                }
            }
            output.textures_delta.clear();
        }

        assert!(
            win_rect.width() >= 600.0 && win_rect.width() <= 765.0,
            "Expected compact Cloth modal width in 600..=765, got {}",
            win_rect.width()
        );
        assert!(
            win_rect.height() >= 420.0 && win_rect.height() <= 700.0,
            "Expected vertical Cloth modal height in 420..=700, got {}",
            win_rect.height()
        );
    }
}
