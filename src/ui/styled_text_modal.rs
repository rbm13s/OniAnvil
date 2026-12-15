use crate::canvas::overlays::draw_preview_background;
use crate::canvas::viewport::BackgroundMode;
use crate::i18n::I18n;
use crate::model::project::Project;
use crate::model::styled_text::{
    generate_styled_text_frames, PixelFontStyle, PixelTextPreset, StyledTextParams, TextAlign,
};
use crate::theme::{FA_CHECK, FA_CLOSE, FA_PAUSE, FA_PLAY, FA_RESET};
use crate::ui::phase1_modals::{
    draw_fitted_texture, extract_frame_from_project, fit_texture_rect, palette_fingerprint,
    update_nearest_texture,
};
use egui::{Context, RichText, Sense, TextureHandle, Vec2, Window};
use image::RgbaImage;

pub struct StyledTextApplyAction {
    pub frames: Vec<RgbaImage>,
    pub append_after_current: bool,
    pub bake_to_new_layer: bool,
}

#[derive(Clone, PartialEq, Eq)]
struct StyledTextSig {
    text: String,
    font: PixelFontStyle,
    align: TextAlign,
    scale: u32,
    letter_spacing: i32,
    line_spacing: i32,
    pos_q: (i32, i32),
    use_gradient: bool,
    dither_gradient: bool,
    color_top: [u8; 3],
    color_bottom: [u8; 3],
    outline_size: u32,
    outline_color: [u8; 3],
    shadow_offset: [i32; 2],
    shadow_color: [u8; 3],
    wave_q: i32,
    frame_count: usize,
    use_palette: bool,
    palette_hash: u64,
    active_frame: usize,
    active_layer: usize,
    frame_w: u32,
    frame_h: u32,
}

pub struct StyledTextModalState {
    pub open: bool,
    pub params: StyledTextParams,
    pub is_playing: bool,
    pub preview_idx: usize,
    pub acc_sec: f64,
    dragging_pos: bool,
    preview_frames: Vec<RgbaImage>,
    last_sig: Option<StyledTextSig>,
    texture: Option<TextureHandle>,
    last_tex_idx: Option<usize>,
}

impl Default for StyledTextModalState {
    fn default() -> Self {
        Self {
            open: false,
            params: StyledTextParams::default(),
            is_playing: true,
            preview_idx: 0,
            acc_sec: 0.0,
            dragging_pos: false,
            preview_frames: Vec::new(),
            last_sig: None,
            texture: None,
            last_tex_idx: None,
        }
    }
}

impl StyledTextModalState {
    pub fn open_fresh(&mut self) {
        self.open = true;
        self.is_playing = true;
        self.preview_idx = 0;
        self.acc_sec = 0.0;
        self.dragging_pos = false;
        self.last_sig = None;
        self.last_tex_idx = None;
    }

    fn current_sig(&self, project: &Project) -> StyledTextSig {
        let p = &self.params;
        StyledTextSig {
            text: p.text.clone(),
            font: p.font,
            align: p.align,
            scale: p.scale,
            letter_spacing: p.letter_spacing,
            line_spacing: p.line_spacing,
            pos_q: (
                (p.pos[0] * 1000.0).round() as i32,
                (p.pos[1] * 1000.0).round() as i32,
            ),
            use_gradient: p.use_gradient,
            dither_gradient: p.dither_gradient,
            color_top: p.color_top,
            color_bottom: p.color_bottom,
            outline_size: p.outline_size,
            outline_color: p.outline_color,
            shadow_offset: p.shadow_offset,
            shadow_color: p.shadow_color,
            wave_q: (p.wave_amplitude * 100.0).round() as i32,
            frame_count: p.frame_count,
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
    ) -> Option<StyledTextApplyAction> {
        if !self.open {
            return None;
        }

        let mut action = None;
        let mut window_open = self.open;
        let mut close_requested = false;

        let source = extract_frame_from_project(project, project.active_frame);
        let sig = self.current_sig(project);
        if self.last_sig.as_ref() != Some(&sig) {
            self.preview_frames = generate_styled_text_frames(
                &source,
                &self.params,
                &project.metadata.palette.colors,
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
                update_nearest_texture(ctx, &mut self.texture, "styled_text_preview", frame);
                self.last_tex_idx = Some(self.preview_idx);
            }
        }

        Window::new(i18n.tr("modal.styled_text.title"))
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

                        if resp.drag_started_by(egui::PointerButton::Primary)
                            || resp.clicked_by(egui::PointerButton::Primary)
                        {
                            self.dragging_pos = true;
                        }
                        if self.dragging_pos
                            && (resp.dragged_by(egui::PointerButton::Primary)
                                || resp.clicked_by(egui::PointerButton::Primary))
                        {
                            if let Some(pos) = resp.interact_pointer_pos() {
                                let nx = ((pos.x - tex_rect.left()) / tex_rect.width().max(1.0))
                                    .clamp(0.0, 1.0);
                                let ny = ((pos.y - tex_rect.top()) / tex_rect.height().max(1.0))
                                    .clamp(0.0, 1.0);
                                self.params.pos = [nx, ny];
                            }
                        }
                        if resp.drag_stopped() {
                            self.dragging_pos = false;
                        }

                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            if self.preview_frames.len() > 1 {
                                let play_icon = if self.is_playing { FA_PAUSE } else { FA_PLAY };
                                if ui.button(play_icon).clicked() {
                                    self.is_playing = !self.is_playing;
                                }
                                ui.label(format!(
                                    "{}/{}",
                                    self.preview_idx + 1,
                                    self.preview_frames.len()
                                ));
                                ui.add_space(6.0);
                            }
                            if ui.button(i18n.tr("modal.styled_text.center")).clicked() {
                                self.params.pos = [0.5, 0.5];
                            }
                        });
                        ui.label(
                            RichText::new(i18n.tr("modal.styled_text.hint"))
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
                            ui.label(i18n.tr("modal.styled_text.text"));
                            ui.add(
                                egui::TextEdit::multiline(&mut self.params.text)
                                    .desired_rows(2)
                                    .desired_width(332.0),
                            );
                            ui.add_space(4.0);

                            // Preset selector
                            ui.horizontal(|ui| {
                                ui.label(i18n.tr("modal.cloth.preset"));
                                let mut chosen = self.params.preset;
                                egui::ComboBox::from_id_salt("styled_text_preset_combo")
                                    .selected_text(i18n.tr(chosen.i18n_key()))
                                    .show_ui(ui, |ui| {
                                        for preset in PixelTextPreset::ALL {
                                            ui.selectable_value(
                                                &mut chosen,
                                                preset,
                                                i18n.tr(preset.i18n_key()),
                                            );
                                        }
                                    });
                                if chosen != self.params.preset {
                                    let keep_text = self.params.text.clone();
                                    let keep_pos = self.params.pos;
                                    let keep_pal = self.params.use_palette;
                                    let keep_nl = self.params.bake_to_new_layer;
                                    let keep_app = self.params.append_frames;
                                    let keep_wave = self.params.wave_amplitude;
                                    let keep_fc = self.params.frame_count;
                                    self.params = StyledTextParams::from_preset(chosen);
                                    self.params.text = keep_text;
                                    self.params.pos = keep_pos;
                                    self.params.use_palette = keep_pal;
                                    self.params.bake_to_new_layer = keep_nl;
                                    self.params.append_frames = keep_app;
                                    self.params.wave_amplitude = keep_wave;
                                    self.params.frame_count = keep_fc;
                                }
                            });

                            // Font & Align
                            ui.horizontal(|ui| {
                                ui.label(i18n.tr("modal.styled_text.font"));
                                for f in PixelFontStyle::ALL {
                                    if ui
                                        .selectable_label(
                                            self.params.font == f,
                                            i18n.tr(f.i18n_key()),
                                        )
                                        .clicked()
                                    {
                                        self.params.font = f;
                                    }
                                }
                            });

                            ui.horizontal(|ui| {
                                ui.label(i18n.tr("modal.styled_text.align"));
                                for a in TextAlign::ALL {
                                    if ui
                                        .selectable_label(
                                            self.params.align == a,
                                            i18n.tr(a.i18n_key()),
                                        )
                                        .clicked()
                                    {
                                        self.params.align = a;
                                    }
                                }
                            });

                            ui.add_space(4.0);

                            egui::Grid::new("styled_text_grid")
                                .num_columns(2)
                                .spacing([8.0, 3.0])
                                .show(ui, |ui| {
                                    ui.label(i18n.tr("modal.styled_text.scale"));
                                    ui.add(
                                        egui::Slider::new(&mut self.params.scale, 1..=4)
                                            .suffix("x"),
                                    );
                                    ui.end_row();

                                    ui.label(i18n.tr("modal.styled_text.letter_spacing"));
                                    ui.add(
                                        egui::Slider::new(&mut self.params.letter_spacing, 0..=6)
                                            .suffix(" px"),
                                    );
                                    ui.end_row();

                                    ui.label(i18n.tr("modal.styled_text.line_spacing"));
                                    ui.add(
                                        egui::Slider::new(&mut self.params.line_spacing, 0..=8)
                                            .suffix(" px"),
                                    );
                                    ui.end_row();

                                    ui.label(i18n.tr("modal.styled_text.outline"));
                                    ui.add(
                                        egui::Slider::new(&mut self.params.outline_size, 0..=2)
                                            .suffix(" px"),
                                    );
                                    ui.end_row();

                                    ui.label(i18n.tr("modal.styled_text.shadow_x"));
                                    ui.add(
                                        egui::Slider::new(&mut self.params.shadow_offset[0], -4..=4)
                                            .suffix(" px"),
                                    );
                                    ui.end_row();

                                    ui.label(i18n.tr("modal.styled_text.shadow_y"));
                                    ui.add(
                                        egui::Slider::new(&mut self.params.shadow_offset[1], -4..=4)
                                            .suffix(" px"),
                                    );
                                    ui.end_row();

                                    ui.label(i18n.tr("modal.styled_text.wave"));
                                    ui.add(
                                        egui::Slider::new(
                                            &mut self.params.wave_amplitude,
                                            0.0..=5.0,
                                        )
                                        .suffix(" px")
                                        .fixed_decimals(1),
                                    );
                                    ui.end_row();
                                });

                            if self.params.wave_amplitude > 0.01 {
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
                            // Fill colors & gradient
                            ui.horizontal(|ui| {
                                ui.checkbox(
                                    &mut self.params.use_gradient,
                                    i18n.tr("modal.styled_text.gradient"),
                                );
                                ui.color_edit_button_srgb(&mut self.params.color_top);
                                if self.params.use_gradient {
                                    ui.color_edit_button_srgb(&mut self.params.color_bottom);
                                    ui.checkbox(
                                        &mut self.params.dither_gradient,
                                        i18n.tr("modal.styled_text.dither"),
                                    );
                                }
                            });

                            ui.horizontal(|ui| {
                                ui.label(i18n.tr("modal.styled_text.outline_color"));
                                ui.color_edit_button_srgb(&mut self.params.outline_color);
                                ui.add_space(8.0);
                                ui.label(i18n.tr("modal.styled_text.shadow_color"));
                                ui.color_edit_button_srgb(&mut self.params.shadow_color);
                            });

                            ui.add_space(4.0);
                            ui.checkbox(
                                &mut self.params.use_palette,
                                i18n.tr("modal.proc_anim.use_palette"),
                            );
                            ui.checkbox(
                                &mut self.params.bake_to_new_layer,
                                i18n.tr("modal.fire_gen.new_layer"),
                            );
                            ui.add_enabled(
                                !self.params.bake_to_new_layer && self.params.wave_amplitude > 0.01,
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
                    let can_bake = !self.params.text.trim().is_empty();
                    if ui
                        .add_enabled(
                            can_bake,
                            egui::Button::new(format!(
                                "{} {}",
                                FA_CHECK,
                                i18n.tr("modal.styled_text.bake")
                            )),
                        )
                        .clicked()
                    {
                        let frames = generate_styled_text_frames(
                            &source,
                            &self.params,
                            &project.metadata.palette.colors,
                            !self.params.bake_to_new_layer,
                        );
                        action = Some(StyledTextApplyAction {
                            frames,
                            append_after_current: self.params.append_frames
                                && self.params.wave_amplitude > 0.01,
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
                        self.params = StyledTextParams::default();
                        self.last_sig = None;
                    }
                });
            });

        if close_requested || !window_open {
            self.open = false;
            self.dragging_pos = false;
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
    fn test_styled_text_modal_layout_compact_and_vertical() {
        let ctx = Context::default();
        let i18n = I18n::new(Language::En);
        let project = Project::new(ProjectMetadata::default());
        let mut modal = StyledTextModalState::default();
        modal.open_fresh();

        let raw_input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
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
            "Styled Text modal width should be compact (600..=800px), got {}",
            win_rect.width()
        );
        assert!(
            win_rect.height() <= 720.0 && win_rect.height() >= 400.0,
            "Styled Text modal height should be compact (400..=720px), got {}",
            win_rect.height()
        );
    }
}
