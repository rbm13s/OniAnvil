use crate::canvas::overlays::draw_preview_background;
use crate::canvas::viewport::BackgroundMode;
use crate::i18n::I18n;
use crate::model::particle_gen::{
    generate_particle_loop_frames, ParticleEmitter, ParticleGenParams, ParticlePreset,
};
use crate::model::project::Project;
use crate::theme::{FA_CHECK, FA_CLOSE, FA_PAUSE, FA_PLAY, FA_RESET};
use crate::ui::phase1_modals::{
    draw_fitted_texture, extract_frame_from_project, fit_texture_rect, palette_fingerprint,
    update_nearest_texture,
};
use egui::{Color32, Context, Pos2, RichText, Sense, Stroke, TextureHandle, Vec2, Window};
use image::RgbaImage;

pub struct ParticleApplyAction {
    pub frames: Vec<RgbaImage>,
    pub append_after_current: bool,
    pub bake_to_new_layer: bool,
}

#[derive(Clone, PartialEq, Eq)]
struct ParticleGenSig {
    emitter: ParticleEmitter,
    pos_q: (i32, i32),
    width_q: i32,
    frame_count: usize,
    particle_count: usize,
    speed_q: i32,
    angle_q: i32,
    spread_q: i32,
    gravity_q: i32,
    wind_q: i32,
    bounce_q: i32,
    friction_q: i32,
    collide_sprite: bool,
    collide_floor: bool,
    particle_size: u32,
    colors: ([u8; 3], [u8; 3], [u8; 3]),
    seamless_loop: bool,
    seed: u32,
    use_palette: bool,
    palette_hash: u64,
    fps: u32,
    active_frame: usize,
    active_layer: usize,
    frame_w: u32,
    frame_h: u32,
}

pub struct ParticleGenModalState {
    pub open: bool,
    pub params: ParticleGenParams,
    pub is_playing: bool,
    pub preview_idx: usize,
    pub acc_sec: f64,
    dragging_emitter: bool,
    preview_frames: Vec<RgbaImage>,
    last_sig: Option<ParticleGenSig>,
    texture: Option<TextureHandle>,
    last_tex_idx: Option<usize>,
}

impl Default for ParticleGenModalState {
    fn default() -> Self {
        Self {
            open: false,
            params: ParticleGenParams::default(),
            is_playing: true,
            preview_idx: 0,
            acc_sec: 0.0,
            dragging_emitter: false,
            preview_frames: Vec::new(),
            last_sig: None,
            texture: None,
            last_tex_idx: None,
        }
    }
}

impl ParticleGenModalState {
    pub fn open_fresh(&mut self) {
        self.open = true;
        self.is_playing = true;
        self.preview_idx = 0;
        self.acc_sec = 0.0;
        self.dragging_emitter = false;
        self.last_sig = None;
        self.last_tex_idx = None;
    }

    fn current_sig(&self, project: &Project) -> ParticleGenSig {
        let p = &self.params;
        ParticleGenSig {
            emitter: p.emitter,
            pos_q: (
                (p.emitter_pos[0] * 1000.0).round() as i32,
                (p.emitter_pos[1] * 1000.0).round() as i32,
            ),
            width_q: (p.emitter_width * 1000.0).round() as i32,
            frame_count: p.frame_count,
            particle_count: p.particle_count,
            speed_q: (p.speed * 10.0).round() as i32,
            angle_q: (p.angle_deg * 10.0).round() as i32,
            spread_q: (p.spread_deg * 10.0).round() as i32,
            gravity_q: (p.gravity * 10.0).round() as i32,
            wind_q: (p.wind * 10.0).round() as i32,
            bounce_q: (p.bounce * 1000.0).round() as i32,
            friction_q: (p.friction * 1000.0).round() as i32,
            collide_sprite: p.collide_sprite,
            collide_floor: p.collide_floor,
            particle_size: p.particle_size,
            colors: (p.color_start, p.color_mid, p.color_end),
            seamless_loop: p.seamless_loop,
            seed: p.seed,
            use_palette: p.use_palette,
            palette_hash: palette_fingerprint(&project.metadata.palette.colors),
            fps: project.metadata.fps.max(1),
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
    ) -> Option<ParticleApplyAction> {
        if !self.open {
            return None;
        }

        let mut action = None;
        let mut window_open = self.open;
        let mut close_requested = false;

        let source = extract_frame_from_project(project, project.active_frame);
        let fps_f = project.metadata.fps.max(1) as f32;

        let sig = self.current_sig(project);
        if self.last_sig.as_ref() != Some(&sig) {
            self.preview_frames = generate_particle_loop_frames(
                &source,
                &self.params,
                &project.metadata.palette.colors,
                fps_f,
                true,
            );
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
                update_nearest_texture(ctx, &mut self.texture, "particle_gen_preview", frame);
                self.last_tex_idx = Some(self.preview_idx);
            }
        }

        Window::new(i18n.tr("modal.particle.title"))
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
                    // Left column: 380x380 interactive preview
                    ui.vertical(|ui| {
                        ui.set_width(380.0);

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

                        // Drag emitter origin directly on preview (for Point/Line/Circle)
                        if self.params.emitter != ParticleEmitter::SpriteEdge {
                            if resp.drag_started_by(egui::PointerButton::Primary)
                                || resp.clicked_by(egui::PointerButton::Primary)
                            {
                                self.dragging_emitter = true;
                            }
                            if self.dragging_emitter
                                && (resp.dragged_by(egui::PointerButton::Primary)
                                    || resp.clicked_by(egui::PointerButton::Primary))
                            {
                                if let Some(pos) = resp.interact_pointer_pos() {
                                    let nx = ((pos.x - tex_rect.left())
                                        / tex_rect.width().max(1.0))
                                    .clamp(0.0, 1.0);
                                    let ny = ((pos.y - tex_rect.top())
                                        / tex_rect.height().max(1.0))
                                    .clamp(0.0, 1.0);
                                    self.params.emitter_pos = [nx, ny];
                                }
                            }
                            if resp.drag_stopped() {
                                self.dragging_emitter = false;
                            }

                            // Draw emitter gizmo
                            let cx = tex_rect.left() + self.params.emitter_pos[0] * tex_rect.width();
                            let cy = tex_rect.top() + self.params.emitter_pos[1] * tex_rect.height();
                            let center = Pos2::new(cx, cy);
                            let gizmo_col = Color32::from_rgb(255, 220, 75);

                            match self.params.emitter {
                                ParticleEmitter::Point => {
                                    painter.circle_filled(center, 5.0, gizmo_col);
                                    painter.circle_stroke(
                                        center,
                                        5.0,
                                        Stroke::new(1.5, Color32::BLACK),
                                    );
                                }
                                ParticleEmitter::Line => {
                                    let half =
                                        self.params.emitter_width.clamp(0.05, 1.0) * tex_rect.width() * 0.5;
                                    painter.line_segment(
                                        [Pos2::new(cx - half, cy), Pos2::new(cx + half, cy)],
                                        Stroke::new(2.0, gizmo_col),
                                    );
                                    painter.circle_filled(center, 4.0, gizmo_col);
                                }
                                ParticleEmitter::Circle => {
                                    let rad = self.params.emitter_width.clamp(0.05, 1.0)
                                        * 0.5
                                        * tex_rect.width().min(tex_rect.height());
                                    painter.circle_stroke(center, rad, Stroke::new(1.5, gizmo_col));
                                    painter.circle_filled(center, 4.0, gizmo_col);
                                }
                                ParticleEmitter::SpriteEdge => {}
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
                            ui.add_space(8.0);
                            if ui.button(i18n.tr("modal.fire_gen.randomize")).clicked() {
                                self.params.seed =
                                    self.params.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                            }
                        });
                        ui.label(
                            RichText::new(i18n.tr("modal.particle.hint"))
                                .small()
                                .weak(),
                        );
                    });

                    ui.add_space(10.0);

                    // Right column: controls
                    ui.allocate_ui_with_layout(
                        Vec2::new(340.0, 0.0),
                        egui::Layout::top_down(egui::Align::LEFT),
                        |ui| {
                            // Preset selector
                            ui.horizontal(|ui| {
                                ui.label(i18n.tr("modal.cloth.preset"));
                                let mut chosen = self.params.preset;
                                egui::ComboBox::from_id_salt("particle_preset_combo")
                                    .selected_text(i18n.tr(chosen.i18n_key()))
                                    .show_ui(ui, |ui| {
                                        for preset in ParticlePreset::ALL {
                                            ui.selectable_value(
                                                &mut chosen,
                                                preset,
                                                i18n.tr(preset.i18n_key()),
                                            );
                                        }
                                    });
                                if chosen != self.params.preset {
                                    let keep_fc = self.params.frame_count;
                                    let keep_pal = self.params.use_palette;
                                    let keep_nl = self.params.bake_to_new_layer;
                                    let keep_app = self.params.append_frames;
                                    let keep_seed = self.params.seed;
                                    self.params = ParticleGenParams::from_preset(chosen);
                                    self.params.frame_count = keep_fc;
                                    self.params.use_palette = keep_pal;
                                    self.params.bake_to_new_layer = keep_nl;
                                    self.params.append_frames = keep_app;
                                    self.params.seed = keep_seed;
                                }
                            });

                            // Emitter selector
                            ui.horizontal(|ui| {
                                ui.label(i18n.tr("modal.particle.emitter"));
                                for em in ParticleEmitter::ALL {
                                    if ui
                                        .selectable_label(
                                            self.params.emitter == em,
                                            i18n.tr(em.i18n_key()),
                                        )
                                        .clicked()
                                    {
                                        self.params.emitter = em;
                                    }
                                }
                            });

                            // Frames selector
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

                            ui.add_space(4.0);

                            // Physics sliders
                            egui::Grid::new("particle_physics_grid")
                                .num_columns(2)
                                .spacing([8.0, 3.0])
                                .show(ui, |ui| {
                                    ui.label(i18n.tr("modal.particle.count"));
                                    ui.add(egui::Slider::new(&mut self.params.particle_count, 4..=200));
                                    ui.end_row();

                                    ui.label(i18n.tr("modal.particle.speed"));
                                    ui.add(
                                        egui::Slider::new(&mut self.params.speed, 2.0..=160.0)
                                            .fixed_decimals(0),
                                    );
                                    ui.end_row();

                                    ui.label(i18n.tr("modal.particle.angle"));
                                    ui.add(
                                        egui::Slider::new(&mut self.params.angle_deg, -180.0..=180.0)
                                            .suffix("°")
                                            .fixed_decimals(0),
                                    );
                                    ui.end_row();

                                    ui.label(i18n.tr("modal.particle.spread"));
                                    ui.add(
                                        egui::Slider::new(&mut self.params.spread_deg, 0.0..=360.0)
                                            .suffix("°")
                                            .fixed_decimals(0),
                                    );
                                    ui.end_row();

                                    ui.label(i18n.tr("modal.particle.gravity"));
                                    ui.add(
                                        egui::Slider::new(&mut self.params.gravity, -150.0..=250.0)
                                            .fixed_decimals(0),
                                    );
                                    ui.end_row();

                                    ui.label(i18n.tr("modal.particle.wind"));
                                    ui.add(
                                        egui::Slider::new(&mut self.params.wind, -150.0..=150.0)
                                            .fixed_decimals(0),
                                    );
                                    ui.end_row();

                                    ui.label(i18n.tr("modal.particle.bounce"));
                                    ui.add(
                                        egui::Slider::new(&mut self.params.bounce, 0.0..=1.0)
                                            .fixed_decimals(2),
                                    );
                                    ui.end_row();

                                    ui.label(i18n.tr("modal.particle.friction"));
                                    ui.add(
                                        egui::Slider::new(&mut self.params.friction, 0.0..=1.0)
                                            .fixed_decimals(2),
                                    );
                                    ui.end_row();

                                    if matches!(
                                        self.params.emitter,
                                        ParticleEmitter::Line | ParticleEmitter::Circle
                                    ) {
                                        ui.label(i18n.tr("modal.particle.emitter_width"));
                                        ui.add(
                                            egui::Slider::new(
                                                &mut self.params.emitter_width,
                                                0.05..=1.0,
                                            )
                                            .fixed_decimals(2),
                                        );
                                        ui.end_row();
                                    }

                                    ui.label(i18n.tr("modal.particle.size"));
                                    ui.add(
                                        egui::Slider::new(&mut self.params.particle_size, 1..=3)
                                            .suffix(" px"),
                                    );
                                    ui.end_row();
                                });

                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.label(i18n.tr("modal.particle.colors"));
                                ui.color_edit_button_srgb(&mut self.params.color_start);
                                ui.color_edit_button_srgb(&mut self.params.color_mid);
                                ui.color_edit_button_srgb(&mut self.params.color_end);
                            });

                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.checkbox(
                                    &mut self.params.collide_sprite,
                                    i18n.tr("modal.particle.collide_sprite"),
                                );
                                ui.checkbox(
                                    &mut self.params.collide_floor,
                                    i18n.tr("modal.particle.collide_floor"),
                                );
                            });
                            ui.checkbox(
                                &mut self.params.seamless_loop,
                                i18n.tr("modal.particle.seamless_loop"),
                            );
                            ui.checkbox(
                                &mut self.params.use_palette,
                                i18n.tr("modal.proc_anim.use_palette"),
                            );
                            ui.checkbox(
                                &mut self.params.bake_to_new_layer,
                                i18n.tr("modal.fire_gen.new_layer"),
                            );
                            ui.add_enabled(
                                !self.params.bake_to_new_layer,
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
                        .button(format!("{} {}", FA_CHECK, i18n.tr("modal.particle.bake")))
                        .clicked()
                    {
                        let frames = generate_particle_loop_frames(
                            &source,
                            &self.params,
                            &project.metadata.palette.colors,
                            fps_f,
                            !self.params.bake_to_new_layer,
                        );
                        action = Some(ParticleApplyAction {
                            frames,
                            append_after_current: self.params.append_frames,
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
                        self.params = ParticleGenParams::default();
                        self.last_sig = None;
                    }
                });
            });

        if close_requested || !window_open {
            self.open = false;
            self.dragging_emitter = false;
        }

        action
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{I18n, Language};
    use crate::model::metadata::ProjectMetadata;
    use crate::model::project::Project;

    #[test]
    fn test_particle_modal_layout_compact_and_vertical() {
        let ctx = Context::default();
        let i18n = I18n::new(Language::En);
        let project = Project::new(ProjectMetadata::default());
        let mut modal = ParticleGenModalState::default();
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
            "Particle modal width should be compact (600..=800px), got {}",
            win_rect.width()
        );
        assert!(
            win_rect.height() <= 720.0 && win_rect.height() >= 400.0,
            "Particle modal height should be compact (400..=720px), got {}",
            win_rect.height()
        );
    }
}
