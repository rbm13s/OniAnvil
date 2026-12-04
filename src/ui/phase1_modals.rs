use crate::canvas::overlays::draw_preview_background;
use crate::canvas::viewport::BackgroundMode;
use crate::history::command::HistoryStack;
use crate::i18n::I18n;
use crate::io::settings::AppSettings;
use crate::model::palette::GRADIENT_PRESETS;
use crate::model::proc_anim::{
    apply_afterimage_trail, apply_ground_shadow, format_nine_slice_json,
    generate_breathing_frames, generate_color_cycle_frames, generate_hit_effect_frames,
    generate_slash_arc_frames, generate_slash_arc_on_frames, quantize_frames_to_palette,
    render_nine_slice_preview, NineSliceConfig, ProcAnimKind, SlashArcConfig,
};
use crate::model::project::Project;
use crate::theme::{FA_CHECK, FA_CLOSE, FA_COPY, FA_MAGIC_WAND, FA_PAUSE, FA_PLAY};
use crate::ui::color_picker::modern_color_picker_button;
use egui::{
    Color32, ColorImage, Context, Pos2, Rect, RichText, Sense, Stroke, TextureHandle,
    TextureOptions, Vec2, Window,
};
use image::RgbaImage;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandId {
    Undo,
    Redo,
    Copy,
    Cut,
    Paste,
    SelectAll,
    InvertSelection,
    SelectLayerContent,
    SelectPrimaryColor,
    Deselect,
    FlipHorizontal,
    FlipVertical,
    Rotate90Cw,
    AutoOutline,
    ClickOutline,
    CleanupStrayPixels,
    CanvasSize,
    OffsetWithWrap,
    FocusMode,
    FlipViewH,
    ToggleRulers,
    ToggleGuides,
    FullscreenPreview,
    VisualHistory,
    ProceduralAnimations,
    SlashArc,
    FireGenerator,
    NineSlicePreview,
    ExportAseprite,
    ExportGodotTres,
    ExportSpriteJson,
}

impl CommandId {
    pub const ALL: &'static [(CommandId, &'static str, &'static str)] = &[
        (CommandId::Undo, "menu.edit.undo", "Ctrl+Z"),
        (CommandId::Redo, "menu.edit.redo", "Ctrl+Y"),
        (CommandId::Copy, "menu.edit.copy", "Ctrl+C"),
        (CommandId::Cut, "menu.edit.cut", "Ctrl+X"),
        (CommandId::Paste, "menu.edit.paste", "Ctrl+V"),
        (CommandId::SelectAll, "menu.edit.select_all", "Ctrl+A"),
        (CommandId::InvertSelection, "menu.edit.invert_selection", "Ctrl+Shift+I"),
        (CommandId::SelectLayerContent, "menu.select.layer_content", ""),
        (CommandId::SelectPrimaryColor, "menu.select.primary_color", ""),
        (CommandId::Deselect, "menu.select.deselect", "Esc"),
        (CommandId::FlipHorizontal, "menu.edit.flip_h", ""),
        (CommandId::FlipVertical, "menu.edit.flip_v", ""),
        (CommandId::Rotate90Cw, "menu.edit.rotate_90", ""),
        (CommandId::AutoOutline, "menu.edit.auto_outline", ""),
        (CommandId::ClickOutline, "modal.outline_fx.click_object", ""),
        (CommandId::CleanupStrayPixels, "menu.edit.cleanup_stray_pixels", ""),
        (CommandId::CanvasSize, "menu.edit.canvas_size", "Ctrl+Alt+C"),
        (CommandId::OffsetWithWrap, "menu.edit.offset_wrap", ""),
        (CommandId::FocusMode, "menu.view.focus_mode", "Tab"),
        (CommandId::FlipViewH, "menu.view.flip_view_h", "Alt+F"),
        (CommandId::ToggleRulers, "menu.view.rulers", "Ctrl+R"),
        (CommandId::ToggleGuides, "menu.view.guides_show", ""),
        (CommandId::FullscreenPreview, "menu.view.fullscreen_preview", "Ctrl+Alt+F"),
        (CommandId::VisualHistory, "menu.edit.visual_history", "Ctrl+Alt+H"),
        (CommandId::ProceduralAnimations, "menu.project.proc_anim", ""),
        (CommandId::SlashArc, "menu.project.slash_arc", ""),
        (CommandId::FireGenerator, "menu.project.fire_gen", ""),
        (CommandId::NineSlicePreview, "menu.project.nine_slice", ""),
        (CommandId::ExportAseprite, "menu.file.export_aseprite", ""),
        (CommandId::ExportGodotTres, "menu.file.export_godot_tres", ""),
        (CommandId::ExportSpriteJson, "menu.file.export_sprite_json", ""),
    ];
}

#[derive(Default)]
pub struct CommandPaletteState {
    pub open: bool,
    pub query: String,
    pub selected_idx: usize,
    pub just_opened: bool,
}

impl CommandPaletteState {
    pub fn open_palette(&mut self) {
        self.open = true;
        self.query.clear();
        self.selected_idx = 0;
        self.just_opened = true;
    }

    pub fn show(&mut self, ctx: &Context, i18n: &I18n) -> Option<CommandId> {
        if !self.open {
            return None;
        }
        let mut chosen = None;
        let mut close_requested = false;
        let mut window_open = self.open;

        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.open = false;
            return None;
        }

        let q = self.query.trim().to_lowercase();
        let filtered: Vec<(CommandId, String, &'static str)> = CommandId::ALL
            .iter()
            .filter_map(|&(id, key, sc)| {
                let label = i18n.tr(key).to_string();
                if q.is_empty()
                    || label.to_lowercase().contains(&q)
                    || sc.to_lowercase().contains(&q)
                {
                    Some((id, label, sc))
                } else {
                    None
                }
            })
            .collect();

        if !filtered.is_empty() {
            self.selected_idx = self.selected_idx.min(filtered.len() - 1);
            if ctx.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
                self.selected_idx = (self.selected_idx + 1) % filtered.len();
            }
            if ctx.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
                self.selected_idx = if self.selected_idx == 0 {
                    filtered.len() - 1
                } else {
                    self.selected_idx - 1
                };
            }
            if ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
                chosen = Some(filtered[self.selected_idx].0);
                close_requested = true;
            }
        } else {
            self.selected_idx = 0;
        }

        Window::new(i18n.tr("modal.command_palette.title"))
            .open(&mut window_open)
            .collapsible(false)
            .resizable(false)
            .fixed_size(Vec2::new(420.0, 360.0))
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.viewport_rect().center())
            .constrain(true)
            .show(ctx, |ui| {
                let resp = ui.add(
                    egui::TextEdit::singleline(&mut self.query)
                        .desired_width(f32::INFINITY)
                        .hint_text(i18n.tr("modal.command_palette.hint")),
                );
                if self.just_opened {
                    resp.request_focus();
                    self.just_opened = false;
                }
                ui.separator();
                egui::ScrollArea::vertical()
                    .max_height(290.0)
                    .show(ui, |ui| {
                        for (idx, &(id, ref label, sc)) in filtered.iter().enumerate() {
                            let selected = idx == self.selected_idx;
                            let row_resp = ui.horizontal(|ui| {
                                let btn = ui.selectable_label(selected, label);
                                if !sc.is_empty() {
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            ui.weak(sc);
                                        },
                                    );
                                }
                                btn
                            });
                            if row_resp.inner.clicked() {
                                chosen = Some(id);
                                close_requested = true;
                            }
                        }
                    });
            });

        self.open = window_open && !close_requested;
        chosen
    }
}

#[derive(Default)]
pub struct VisualHistoryModalState {
    pub open: bool,
}

impl VisualHistoryModalState {
    /// Displays undo/redo stack entries and returns `Some(delta)` (`<0` = undo N steps, `>0` = redo N steps).
    pub fn show(&mut self, ctx: &Context, i18n: &I18n, history: &HistoryStack) -> Option<i32> {
        if !self.open {
            return None;
        }
        let mut jump_delta = None;
        let mut close_requested = false;
        let mut window_open = self.open;
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.open = false;
            return None;
        }

        Window::new(i18n.tr("modal.history.title"))
            .open(&mut window_open)
            .collapsible(false)
            .resizable(false)
            .fixed_size(Vec2::new(340.0, 360.0))
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.viewport_rect().center())
            .constrain(true)
            .show(ctx, |ui| {
                let mb = history.total_bytes() as f64 / (1024.0 * 1024.0);
                let undo_n = history.undo_len();
                let redo_n = history.redo_len();
                ui.small(format!(
                    "{}: {} | {}: {} | {:.2} MB",
                    i18n.tr("menu.edit.undo"),
                    undo_n,
                    i18n.tr("menu.edit.redo"),
                    redo_n,
                    mb
                ));
                ui.separator();

                egui::ScrollArea::vertical()
                    .max_height(275.0)
                    .show(ui, |ui| {
                        for step in (1..=redo_n).rev() {
                            if ui
                                .selectable_label(
                                    false,
                                    format!("{} +{}", i18n.tr("menu.edit.redo"), step),
                                )
                                .clicked()
                            {
                                jump_delta = Some(step as i32);
                            }
                        }

                        let _ = ui.selectable_label(
                            true,
                            RichText::new(i18n.tr("modal.history.current")).strong(),
                        );

                        for step in 1..=undo_n {
                            if ui
                                .selectable_label(
                                    false,
                                    format!("{} -{}", i18n.tr("menu.edit.undo"), step),
                                )
                                .clicked()
                            {
                                jump_delta = Some(-(step as i32));
                            }
                        }
                    });

                ui.separator();
                if ui.button(format!("{FA_CLOSE} {}", i18n.tr("modal.modify_sel.cancel"))).clicked() {
                    close_requested = true;
                }
            });

        self.open = window_open && !close_requested;
        jump_delta
    }
}

pub struct OffsetWrapModalState {
    pub open: bool,
    pub dx: i32,
    pub dy: i32,
    pub all_frames: bool,
    pub preview: bool,
}

impl Default for OffsetWrapModalState {
    fn default() -> Self {
        Self {
            open: false,
            dx: 0,
            dy: 0,
            all_frames: false,
            preview: true,
        }
    }
}

impl OffsetWrapModalState {
    pub fn show(
        &mut self,
        ctx: &Context,
        i18n: &I18n,
        frame_w: u32,
        frame_h: u32,
    ) -> Option<(i32, i32, bool)> {
        if !self.open {
            return None;
        }
        let mut apply = None;
        let mut close_requested = false;
        let mut window_open = self.open;
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.open = false;
            return None;
        }

        Window::new(i18n.tr("modal.offset_wrap.title"))
            .open(&mut window_open)
            .collapsible(false)
            .resizable(false)
            .default_width(300.0)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.viewport_rect().center())
            .constrain(true)
            .show(ctx, |ui| {
                ui.set_width(300.0);
                egui::Grid::new("offset_wrap_grid")
                    .num_columns(2)
                    .spacing([12.0, 8.0])
                    .show(ui, |ui| {
                        ui.label("Offset X:");
                        ui.add(egui::DragValue::new(&mut self.dx).range(-(frame_w as i32)..=frame_w as i32).suffix(" px"));
                        ui.end_row();
                        ui.label("Offset Y:");
                        ui.add(egui::DragValue::new(&mut self.dy).range(-(frame_h as i32)..=frame_h as i32).suffix(" px"));
                        ui.end_row();
                    });

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.small_button("+W/2").clicked() {
                        self.dx += (frame_w / 2) as i32;
                    }
                    if ui.small_button("+H/2").clicked() {
                        self.dy += (frame_h / 2) as i32;
                    }
                    if ui.small_button("Reset").clicked() {
                        self.dx = 0;
                        self.dy = 0;
                    }
                });

                ui.add_space(4.0);
                ui.checkbox(&mut self.all_frames, i18n.tr("modal.replace_color.all_frames"));
                ui.checkbox(&mut self.preview, i18n.tr("modal.preview"));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui
                        .button(RichText::new(format!("{FA_CHECK} {}", i18n.tr("modal.offset_wrap.apply"))).strong())
                        .clicked()
                    {
                        apply = Some((self.dx, self.dy, self.all_frames));
                        close_requested = true;
                    }
                    if ui
                        .button(format!("{FA_CLOSE} {}", i18n.tr("modal.modify_sel.cancel")))
                        .clicked()
                    {
                        close_requested = true;
                    }
                });
            });

        self.open = window_open && !close_requested;
        apply
    }
}

pub struct FullscreenPreviewModalState {
    pub open: bool,
    pub is_playing: bool,
    pub current_frame: usize,
    pub zoom_override: Option<f32>,
    pub acc_sec: f64,
    texture: Option<TextureHandle>,
    last_frame_key: Option<(usize, usize, u32, u32)>,
}

impl Default for FullscreenPreviewModalState {
    fn default() -> Self {
        Self {
            open: false,
            is_playing: true,
            current_frame: 0,
            zoom_override: None,
            acc_sec: 0.0,
            texture: None,
            last_frame_key: None,
        }
    }
}

impl FullscreenPreviewModalState {
    pub fn open_fresh(&mut self, active_frame: usize) {
        self.open = true;
        self.current_frame = active_frame;
        self.acc_sec = 0.0;
        self.last_frame_key = None;
    }

    pub fn show(
        &mut self,
        ctx: &Context,
        i18n: &I18n,
        project: &Project,
        bg: (BackgroundMode, [u8; 4]),
    ) {
        if !self.open {
            return;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.open = false;
            self.texture = None;
            self.last_frame_key = None;
            return;
        }

        let total = project.metadata.frame_count.max(1) as usize;
        if self.current_frame >= total {
            self.current_frame = 0;
        }

        if self.is_playing && total > 1 {
            let dt = ctx.input(|i| i.unstable_dt as f64).min(0.1);
            let fps = project.metadata.fps.max(1) as f64;
            let dur_sec = project
                .metadata
                .frames
                .get(self.current_frame)
                .map(|f| (f.hold_multiplier.max(1) as f64) / fps)
                .unwrap_or(1.0 / fps);
            self.acc_sec += dt;
            if self.acc_sec >= dur_sec {
                self.acc_sec -= dur_sec;
                self.current_frame = (self.current_frame + 1) % total;
            }
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
        }

        let fw = project.metadata.frame_width.max(1);
        let fh = project.metadata.frame_height.max(1);
        let frame_key = (self.current_frame, project.metadata.layers.len(), fw, fh);
        if self.texture.is_none() || self.last_frame_key != Some(frame_key) {
            let img = extract_frame_from_project(project, self.current_frame);
            update_nearest_texture(ctx, &mut self.texture, "fullscreen_preview_tex", &img);
            self.last_frame_key = Some(frame_key);
        }

        let mut window_open = self.open;
        let mut close_requested = false;
        let vp = ctx.viewport_rect().shrink(20.0);

        Window::new(i18n.tr("modal.fullscreen.title"))
            .open(&mut window_open)
            .collapsible(false)
            .resizable(false)
            .fixed_size(vp.size())
            .fixed_pos(vp.min)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let play_label = if self.is_playing { FA_PAUSE } else { FA_PLAY };
                    if ui.button(play_label).clicked() {
                        self.is_playing = !self.is_playing;
                    }
                    ui.label(format!("{}/{}", self.current_frame + 1, total));
                    ui.separator();
                    ui.selectable_value(&mut self.zoom_override, None, i18n.tr("modal.fullscreen.fit"));
                    for z in [1.0, 2.0, 4.0, 8.0] {
                        ui.selectable_value(&mut self.zoom_override, Some(z), format!("{}×", z as u32));
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button(format!("{FA_CLOSE} Esc")).clicked() {
                            close_requested = true;
                        }
                    });
                });
                ui.separator();

                let area = ui.available_rect_before_wrap();
                draw_preview_background(ui.painter(), area, bg.0, bg.1, 16.0);

                if let Some(tex) = &self.texture {
                    let zoom = self.zoom_override.unwrap_or_else(|| {
                        ((area.width() - 24.0) / fw as f32)
                            .min((area.height() - 24.0) / fh as f32)
                            .max(1.0)
                    });
                    let dst = Rect::from_center_size(
                        area.center(),
                        Vec2::new(fw as f32 * zoom, fh as f32 * zoom),
                    );
                    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
                    ui.painter()
                        .with_clip_rect(area)
                        .image(tex.id(), dst, uv, Color32::WHITE);
                }
            });

        self.open = window_open && !close_requested;
        if !self.open {
            self.texture = None;
            self.last_frame_key = None;
        }
    }
}

pub struct ProcAnimApplyAction {
    pub frames: Vec<RgbaImage>,
    pub append_after_current: bool,
}

pub(crate) fn palette_fingerprint(palette: &[[u8; 4]]) -> u64 {
    let mut hash = palette.len() as u64;
    for &c in palette {
        let v = u32::from_le_bytes(c) as u64;
        hash = hash.wrapping_mul(1_099_511_628_211) ^ v;
    }
    hash
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct ProcAnimSig(u8, usize, usize, usize, i32, i32, [u8; 4], bool, usize, bool, u64);

#[derive(Clone, Copy, PartialEq, Eq)]
struct SlashArcSig {
    p0: [i32; 2],
    p1: [i32; 2],
    p2: [i32; 2],
    frame_count: usize,
    width_x10: u32,
    trail_pct: u32,
    c0: [u8; 4],
    c1: [u8; 4],
    dither: bool,
    outline: Option<[u8; 4]>,
    composite: bool,
    sync_with_frames: bool,
    project_frame_count: usize,
    active_frame: usize,
    use_current_palette: bool,
    palette_hash: u64,
}

/// Renders a full-width gradient color bar swatch alongside a preset label for dropdown menus.
pub fn draw_gradient_preset_item(
    ui: &mut egui::Ui,
    name: &str,
    c0: [u8; 4],
    c1: [u8; 4],
    selected: bool,
) -> bool {
    let row_w = ui.available_width().max(132.0);
    let (row_rect, resp) = ui.allocate_exact_size(Vec2::new(row_w, 20.0), Sense::click());

    if selected {
        ui.painter()
            .rect_filled(row_rect, 2.0, ui.visuals().selection.bg_fill);
    } else if resp.hovered() {
        ui.painter()
            .rect_filled(row_rect, 2.0, ui.visuals().widgets.hovered.weak_bg_fill);
    }

    let swatch_rect = Rect::from_center_size(
        Pos2::new(row_rect.min.x + 22.0, row_rect.center().y),
        Vec2::new(36.0, 12.0),
    );
    let strips = 8usize;
    let step_w = swatch_rect.width() / strips as f32;
    for s in 0..strips {
        let t = (s as f32 + 0.5) / strips as f32;
        let inv = 1.0 - t;
        let r = (c0[0] as f32 * inv + c1[0] as f32 * t).round() as u8;
        let g = (c0[1] as f32 * inv + c1[1] as f32 * t).round() as u8;
        let b = (c0[2] as f32 * inv + c1[2] as f32 * t).round() as u8;
        let a = (c0[3] as f32 * inv + c1[3] as f32 * t).round() as u8;
        let cell = Rect::from_min_max(
            Pos2::new(swatch_rect.min.x + s as f32 * step_w, swatch_rect.min.y),
            Pos2::new(swatch_rect.min.x + (s + 1) as f32 * step_w, swatch_rect.max.y),
        );
        ui.painter()
            .rect_filled(cell, 0.0, Color32::from_rgba_unmultiplied(r, g, b, a));
    }
    ui.painter().rect_stroke(
        swatch_rect,
        1.0,
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 70)),
        egui::StrokeKind::Inside,
    );

    let text_col = if selected {
        ui.visuals().selection.stroke.color
    } else if resp.hovered() {
        ui.visuals().widgets.hovered.text_color()
    } else {
        ui.visuals().text_color()
    };
    ui.painter().text(
        Pos2::new(swatch_rect.max.x + 8.0, row_rect.center().y),
        egui::Align2::LEFT_CENTER,
        name,
        egui::FontId::proportional(13.0),
        text_col,
    );

    if resp.clicked() {
        ui.close();
        true
    } else {
        false
    }
}

pub struct ProcAnimModalState {
    pub open: bool,
    pub kind: ProcAnimKind,
    pub frame_count: usize,
    pub cycle_start: usize,
    pub cycle_end: usize,
    pub breathe_split: f32,
    pub breathe_amp: i32,
    pub hit_color: [u8; 4],
    pub hit_strength: f32,
    pub hit_shake: i32,
    pub trail_count: usize,
    pub trail_tint: [u8; 4],
    pub trail_dither: bool,
    pub shadow_color: [u8; 4],
    pub shadow_ratio: f32,
    pub shadow_offset: i32,
    pub shadow_dither: bool,
    pub use_current_palette: bool,
    pub append_after_current: bool,
    pub is_playing: bool,
    pub preview_idx: usize,
    pub acc_sec: f64,
    preview_frames: Vec<RgbaImage>,
    last_sig: Option<ProcAnimSig>,
    texture: Option<TextureHandle>,
    last_tex_idx: Option<usize>,
}

impl Default for ProcAnimModalState {
    fn default() -> Self {
        Self {
            open: false,
            kind: ProcAnimKind::ColorCycle,
            frame_count: 6,
            cycle_start: 0,
            cycle_end: 3,
            breathe_split: 0.48,
            breathe_amp: 1,
            hit_color: [255, 255, 255, 255],
            hit_strength: 0.85,
            hit_shake: 2,
            trail_count: 2,
            trail_tint: [90, 180, 255, 255],
            trail_dither: true,
            shadow_color: [16, 14, 24, 170],
            shadow_ratio: 0.35,
            shadow_offset: 0,
            shadow_dither: false,
            use_current_palette: false,
            append_after_current: false,
            is_playing: true,
            preview_idx: 0,
            acc_sec: 0.0,
            preview_frames: Vec::new(),
            last_sig: None,
            texture: None,
            last_tex_idx: None,
        }
    }
}

impl ProcAnimModalState {
    pub fn open_fresh(&mut self, palette_len: usize) {
        self.open = true;
        if palette_len > 1 {
            self.cycle_end = self.cycle_end.min(palette_len - 1).max(1);
            self.cycle_start = self.cycle_start.min(self.cycle_end - 1);
        }
        self.last_sig = None;
        self.last_tex_idx = None;
        self.preview_idx = 0;
        self.acc_sec = 0.0;
    }

    pub fn show(
        &mut self,
        ctx: &Context,
        i18n: &I18n,
        project: &Project,
        bg: (BackgroundMode, [u8; 4]),
        settings: Option<&mut AppSettings>,
    ) -> Option<ProcAnimApplyAction> {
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
        let pal_len = project.metadata.palette.colors.len();

        Window::new(i18n.tr("modal.proc_anim.title"))
            .open(&mut window_open)
            .collapsible(false)
            .resizable(false)
            .default_width(560.0)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.viewport_rect().center())
            .constrain(true)
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.selectable_value(&mut self.kind, ProcAnimKind::ColorCycle, i18n.tr("modal.proc_anim.tab_cycle"));
                    ui.selectable_value(&mut self.kind, ProcAnimKind::Breathing, i18n.tr("modal.proc_anim.tab_breathe"));
                    ui.selectable_value(&mut self.kind, ProcAnimKind::HitEffect, i18n.tr("modal.proc_anim.tab_hit"));
                    ui.selectable_value(&mut self.kind, ProcAnimKind::AfterimageTrail, i18n.tr("modal.proc_anim.tab_trail"));
                    ui.selectable_value(&mut self.kind, ProcAnimKind::GroundShadow, i18n.tr("modal.proc_anim.tab_shadow"));
                });
                ui.separator();

                ui.columns(2, |cols| {
                    cols[0].group(|ui| {
                        match self.kind {
                            ProcAnimKind::ColorCycle => {
                                let max_slot = pal_len.saturating_sub(1);
                                ui.add(egui::Slider::new(&mut self.frame_count, 2..=16).text("Frames"));
                                ui.add(egui::Slider::new(&mut self.cycle_start, 0..=max_slot).text("Start Slot"));
                                ui.add(egui::Slider::new(&mut self.cycle_end, 0..=max_slot).text("End Slot"));
                            }
                            ProcAnimKind::Breathing => {
                                ui.add(egui::Slider::new(&mut self.frame_count, 2..=16).text("Frames"));
                                ui.add(egui::Slider::new(&mut self.breathe_split, 0.2..=0.8).text("Chest Split"));
                                ui.add(egui::Slider::new(&mut self.breathe_amp, 1..=4).text("Amplitude (px)"));
                            }
                            ProcAnimKind::HitEffect => {
                                ui.add(egui::Slider::new(&mut self.frame_count, 2..=12).text("Frames"));
                                ui.add(egui::Slider::new(&mut self.hit_strength, 0.1..=1.0).text("Flash"));
                                ui.add(egui::Slider::new(&mut self.hit_shake, 0..=6).text("Shake (px)"));
                                ui.horizontal(|ui| {
                                    ui.label("Flash Color:");
                                    modern_color_picker_button(
                                        ui,
                                        "proc_hit_col",
                                        &mut self.hit_color,
                                        i18n,
                                        settings,
                                    );
                                });
                            }
                            ProcAnimKind::AfterimageTrail => {
                                ui.add(egui::Slider::new(&mut self.trail_count, 1..=6).text("Ghosts"));
                                ui.checkbox(&mut self.trail_dither, "Bayer Dither");
                                ui.horizontal(|ui| {
                                    ui.label("Tint:");
                                    modern_color_picker_button(
                                        ui,
                                        "proc_trail_col",
                                        &mut self.trail_tint,
                                        i18n,
                                        settings,
                                    );
                                });
                            }
                            ProcAnimKind::GroundShadow => {
                                ui.add(egui::Slider::new(&mut self.shadow_ratio, 0.15..=0.8).text("Height Ratio"));
                                ui.add(egui::Slider::new(&mut self.shadow_offset, -4..=6).text("Y Offset"));
                                ui.checkbox(&mut self.shadow_dither, "Checker Dither");
                                ui.horizontal(|ui| {
                                    ui.label("Shadow:");
                                    modern_color_picker_button(
                                        ui,
                                        "proc_shadow_col",
                                        &mut self.shadow_color,
                                        i18n,
                                        settings,
                                    );
                                });
                            }
                        }

                        ui.add_space(6.0);
                        ui.checkbox(
                            &mut self.use_current_palette,
                            i18n.tr("modal.proc_anim.use_palette"),
                        );
                        if matches!(
                            self.kind,
                            ProcAnimKind::ColorCycle | ProcAnimKind::Breathing | ProcAnimKind::HitEffect
                        ) {
                            ui.checkbox(
                                &mut self.append_after_current,
                                i18n.tr("modal.proc_anim.append_frames"),
                            );
                        }
                    });

                    let sig = self.compute_sig(
                        project.active_frame,
                        palette_fingerprint(&project.metadata.palette.colors),
                    );
                    if self.last_sig != Some(sig) {
                        self.rebuild_preview(project);
                        self.last_sig = Some(sig);
                        self.last_tex_idx = None;
                    }

                    let preview_len = self.preview_frames.len().max(1);
                    if self.preview_idx >= preview_len {
                        self.preview_idx = 0;
                    }
                    if self.is_playing && preview_len > 1 {
                        let dt = ctx.input(|i| i.unstable_dt as f64).min(0.1);
                        self.acc_sec += dt;
                        if self.acc_sec >= 0.14 {
                            self.acc_sec -= 0.14;
                            self.preview_idx = (self.preview_idx + 1) % preview_len;
                        }
                        ctx.request_repaint_after(std::time::Duration::from_millis(20));
                    }

                    if self.texture.is_none() || self.last_tex_idx != Some(self.preview_idx) {
                        if let Some(frame_img) = self.preview_frames.get(self.preview_idx) {
                            update_nearest_texture(ctx, &mut self.texture, "proc_anim_prev", frame_img);
                            self.last_tex_idx = Some(self.preview_idx);
                        }
                    }

                    cols[1].vertical(|ui| {
                        let box_size = Vec2::splat(200.0);
                        let (rect, _) = ui.allocate_exact_size(box_size, Sense::hover());
                        if let Some(tex) = &self.texture {
                            let img_rect = fit_texture_rect(rect, tex);
                            draw_preview_background(ui.painter(), img_rect, bg.0, bg.1, 10.0);
                            draw_fitted_texture(ui.painter(), img_rect, tex);
                        } else {
                            draw_preview_background(ui.painter(), rect, bg.0, bg.1, 10.0);
                        }
                        ui.horizontal(|ui| {
                            if ui.button(if self.is_playing { FA_PAUSE } else { FA_PLAY }).clicked() {
                                self.is_playing = !self.is_playing;
                            }
                            ui.label(format!("{}/{}", self.preview_idx + 1, preview_len));
                        });
                    });
                });

                ui.separator();
                ui.horizontal(|ui| {
                    if ui
                        .button(RichText::new(format!("{FA_MAGIC_WAND} {}", i18n.tr("modal.proc_anim.bake"))).strong())
                        .clicked()
                    {
                        let append = matches!(
                            self.kind,
                            ProcAnimKind::ColorCycle | ProcAnimKind::Breathing | ProcAnimKind::HitEffect
                        ) && self.append_after_current;
                        action = Some(ProcAnimApplyAction {
                            frames: self.preview_frames.clone(),
                            append_after_current: append,
                        });
                        close_requested = true;
                    }
                    if ui
                        .button(format!("{FA_CLOSE} {}", i18n.tr("modal.modify_sel.cancel")))
                        .clicked()
                    {
                        close_requested = true;
                    }
                });
            });

        self.open = window_open && !close_requested;
        action
    }

    fn compute_sig(&self, active_frame: usize, palette_hash: u64) -> ProcAnimSig {
        let up = self.use_current_palette;
        let ph = if up { palette_hash } else { 0 };
        match self.kind {
            ProcAnimKind::ColorCycle => ProcAnimSig(0, self.frame_count, self.cycle_start, self.cycle_end, 0, 0, [0; 4], false, active_frame, up, ph),
            ProcAnimKind::Breathing => ProcAnimSig(1, self.frame_count, (self.breathe_split * 100.0) as usize, 0, self.breathe_amp, 0, [0; 4], false, active_frame, up, ph),
            ProcAnimKind::HitEffect => ProcAnimSig(2, self.frame_count, (self.hit_strength * 100.0) as usize, 0, self.hit_shake, 0, self.hit_color, false, active_frame, up, ph),
            ProcAnimKind::AfterimageTrail => ProcAnimSig(3, self.trail_count, 0, 0, 0, 0, self.trail_tint, self.trail_dither, active_frame, up, ph),
            ProcAnimKind::GroundShadow => ProcAnimSig(4, (self.shadow_ratio * 100.0) as usize, 0, 0, self.shadow_offset, 0, self.shadow_color, self.shadow_dither, active_frame, up, ph),
        }
    }

    fn rebuild_preview(&mut self, project: &Project) {
        let all = extract_all_frames(project);
        let src = all.get(project.active_frame).or_else(|| all.first()).cloned().unwrap_or_else(|| RgbaImage::new(16, 16));
        self.preview_frames = match self.kind {
            ProcAnimKind::ColorCycle => generate_color_cycle_frames(
                &src,
                &project.metadata.palette.colors,
                self.cycle_start,
                self.cycle_end,
                self.frame_count,
            ),
            ProcAnimKind::Breathing => {
                generate_breathing_frames(&src, self.frame_count, self.breathe_split, self.breathe_amp)
            }
            ProcAnimKind::HitEffect => generate_hit_effect_frames(
                &src,
                self.frame_count,
                self.hit_color,
                self.hit_strength,
                self.hit_shake,
            ),
            ProcAnimKind::AfterimageTrail => {
                apply_afterimage_trail(&all, self.trail_count, self.trail_tint, self.trail_dither)
            }
            ProcAnimKind::GroundShadow => apply_ground_shadow(
                &all,
                self.shadow_color,
                self.shadow_ratio,
                self.shadow_offset,
                self.shadow_dither,
            ),
        };
        if self.use_current_palette {
            quantize_frames_to_palette(&mut self.preview_frames, &project.metadata.palette.colors);
        }
    }
}

pub struct SlashArcModalState {
    pub open: bool,
    pub config: SlashArcConfig,
    pub outline_enabled: bool,
    pub outline_color: [u8; 4],
    pub append_frames: bool,
    pub sync_with_frames: bool,
    pub use_current_palette: bool,
    pub is_playing: bool,
    pub preview_idx: usize,
    pub acc_sec: f64,
    dragging_pt: Option<u8>,
    preview_frames: Vec<RgbaImage>,
    last_sig: Option<SlashArcSig>,
    texture: Option<TextureHandle>,
    last_tex_idx: Option<usize>,
}

impl Default for SlashArcModalState {
    fn default() -> Self {
        Self {
            open: false,
            config: SlashArcConfig::default(),
            outline_enabled: false,
            outline_color: [20, 18, 29, 255],
            append_frames: true,
            sync_with_frames: false,
            use_current_palette: false,
            is_playing: true,
            preview_idx: 0,
            acc_sec: 0.0,
            dragging_pt: None,
            preview_frames: Vec::new(),
            last_sig: None,
            texture: None,
            last_tex_idx: None,
        }
    }
}

impl SlashArcModalState {
    pub fn open_fresh(&mut self, project_frame_count: usize) {
        self.open = true;
        self.sync_with_frames = project_frame_count > 1;
        self.last_sig = None;
        self.last_tex_idx = None;
        self.preview_idx = 0;
        self.acc_sec = 0.0;
    }

    pub fn show(
        &mut self,
        ctx: &Context,
        i18n: &I18n,
        project: &Project,
        bg: (BackgroundMode, [u8; 4]),
        mut settings: Option<&mut AppSettings>,
    ) -> Option<(Vec<RgbaImage>, bool)> {
        if !self.open {
            return None;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.open = false;
            return None;
        }

        let mut bake_result = None;
        let mut close_requested = false;
        let mut window_open = self.open;

        Window::new(i18n.tr("modal.slash_arc.title"))
            .open(&mut window_open)
            .collapsible(false)
            .resizable(false)
            .default_width(580.0)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.viewport_rect().center())
            .constrain(true)
            .show(ctx, |ui| {
                self.config.outline_color = if self.outline_enabled {
                    Some(self.outline_color)
                } else {
                    None
                };
                let project_frame_count = project.metadata.frame_count.max(1) as usize;
                let effective_sync = self.sync_with_frames && project_frame_count > 1;

                let sig = SlashArcSig {
                    p0: [(self.config.p0[0] * 100.0) as i32, (self.config.p0[1] * 100.0) as i32],
                    p1: [(self.config.p1[0] * 100.0) as i32, (self.config.p1[1] * 100.0) as i32],
                    p2: [(self.config.p2[0] * 100.0) as i32, (self.config.p2[1] * 100.0) as i32],
                    frame_count: self.config.frame_count,
                    width_x10: (self.config.width * 10.0) as u32,
                    trail_pct: (self.config.trail_len_pct * 100.0) as u32,
                    c0: self.config.c0,
                    c1: self.config.c1,
                    dither: self.config.dither_alpha,
                    outline: self.config.outline_color,
                    composite: self.config.composite_over_sprite,
                    sync_with_frames: effective_sync,
                    project_frame_count,
                    active_frame: project.active_frame,
                    use_current_palette: self.use_current_palette,
                    palette_hash: if self.use_current_palette {
                        palette_fingerprint(&project.metadata.palette.colors)
                    } else {
                        0
                    },
                };
                if self.last_sig != Some(sig) {
                    if effective_sync {
                        let base_frames = extract_all_frames(project);
                        self.preview_frames = generate_slash_arc_on_frames(&base_frames, &self.config);
                    } else {
                        let src = extract_frame_from_project(project, project.active_frame);
                        self.preview_frames = generate_slash_arc_frames(&src, &self.config);
                    }
                    if self.use_current_palette {
                        quantize_frames_to_palette(
                            &mut self.preview_frames,
                            &project.metadata.palette.colors,
                        );
                    }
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
                        update_nearest_texture(ctx, &mut self.texture, "slash_arc_prev", img);
                        self.last_tex_idx = Some(self.preview_idx);
                    }
                }

                ui.columns(2, |cols| {
                    cols[0].vertical(|ui| {
                        let canvas_sz = Vec2::splat(220.0);
                        let (rect, resp) = ui.allocate_exact_size(canvas_sz, Sense::click_and_drag());
                        let draw_rect = if let Some(tex) = &self.texture {
                            let img_rect = fit_texture_rect(rect, tex);
                            draw_preview_background(ui.painter(), img_rect, bg.0, bg.1, 10.0);
                            draw_fitted_texture(ui.painter(), img_rect, tex)
                        } else {
                            draw_preview_background(ui.painter(), rect, bg.0, bg.1, 10.0);
                            rect
                        };

                        // Interactive Bezier handles
                        let to_screen = |p: [f32; 2]| {
                            Pos2::new(
                                draw_rect.min.x + p[0] * draw_rect.width(),
                                draw_rect.min.y + p[1] * draw_rect.height(),
                            )
                        };
                        let h0 = to_screen(self.config.p0);
                        let h1 = to_screen(self.config.p1);
                        let h2 = to_screen(self.config.p2);
                        let guide_stroke = Stroke::new(1.0, Color32::from_rgba_unmultiplied(200, 220, 255, 110));
                        ui.painter().line_segment([h0, h1], guide_stroke);
                        ui.painter().line_segment([h1, h2], guide_stroke);

                        let pts = [(h0, Color32::from_rgb(90, 175, 255)), (h1, Color32::WHITE), (h2, Color32::from_rgb(255, 205, 80))];
                        for &(pt, col) in &pts {
                            ui.painter().circle_filled(pt, 5.0, col);
                            ui.painter().circle_stroke(pt, 5.0, Stroke::new(1.5, Color32::BLACK));
                        }

                        if !ui.input(|i| i.pointer.button_down(egui::PointerButton::Primary)) {
                            self.dragging_pt = None;
                        } else if let Some(pos) = resp.interact_pointer_pos() {
                            if self.dragging_pt.is_none() && ui.input(|i| i.pointer.button_pressed(egui::PointerButton::Primary)) {
                                for (idx, &(pt, _)) in pts.iter().enumerate() {
                                    if pos.distance(pt) <= 12.0 {
                                        self.dragging_pt = Some(idx as u8);
                                        break;
                                    }
                                }
                            }
                            if let Some(idx) = self.dragging_pt {
                                let nx = ((pos.x - draw_rect.min.x) / draw_rect.width().max(1.0)).clamp(0.0, 1.0);
                                let ny = ((pos.y - draw_rect.min.y) / draw_rect.height().max(1.0)).clamp(0.0, 1.0);
                                match idx {
                                    0 => self.config.p0 = [nx, ny],
                                    1 => self.config.p1 = [nx, ny],
                                    _ => self.config.p2 = [nx, ny],
                                }
                            }
                        }

                        ui.horizontal(|ui| {
                            if ui.button(if self.is_playing { FA_PAUSE } else { FA_PLAY }).clicked() {
                                self.is_playing = !self.is_playing;
                            }
                            ui.label(format!("{}/{}", self.preview_idx + 1, len));
                        });
                    });

                    cols[1].vertical(|ui| {
                        ui.add(egui::Slider::new(&mut self.config.width, 1.0..=20.0).text("Width"));
                        ui.add_enabled(
                            !effective_sync,
                            egui::Slider::new(&mut self.config.frame_count, 2..=16).text("Frames"),
                        );
                        ui.add(egui::Slider::new(&mut self.config.trail_len_pct, 0.2..=1.0).text("Trail Length"));

                        ui.horizontal(|ui| {
                            ui.label("Preset:");
                            let active_preset = GRADIENT_PRESETS
                                .iter()
                                .find(|&&(_, c0, c1)| c0 == self.config.c0 && c1 == self.config.c1)
                                .map(|&(name_key, _, _)| name_key);
                            egui::ComboBox::from_id_salt("slash_grad_preset")
                                .selected_text(active_preset.map(|k| i18n.tr(k)).unwrap_or("..."))
                                .width(155.0)
                                .show_ui(ui, |ui| {
                                    for &(name_key, c0, c1) in GRADIENT_PRESETS {
                                        if draw_gradient_preset_item(
                                            ui,
                                            i18n.tr(name_key),
                                            c0,
                                            c1,
                                            active_preset == Some(name_key),
                                        ) {
                                            self.config.c0 = c0;
                                            self.config.c1 = c1;
                                        }
                                    }
                                });
                        });
                        ui.horizontal(|ui| {
                            ui.label("Head / Tail:");
                            modern_color_picker_button(ui, "slash_c0", &mut self.config.c0, i18n, settings.as_deref_mut());
                            modern_color_picker_button(ui, "slash_c1", &mut self.config.c1, i18n, settings.as_deref_mut());
                        });
                        ui.checkbox(&mut self.config.dither_alpha, "Bayer Dither");
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut self.outline_enabled, "Outline");
                            if self.outline_enabled {
                                modern_color_picker_button(ui, "slash_ol", &mut self.outline_color, i18n, settings);
                            }
                        });
                        ui.checkbox(&mut self.config.composite_over_sprite, "Keep Sprite Under");
                        ui.checkbox(
                            &mut self.use_current_palette,
                            i18n.tr("modal.proc_anim.use_palette"),
                        );
                        ui.add_enabled(
                            project_frame_count > 1,
                            egui::Checkbox::new(
                                &mut self.sync_with_frames,
                                format!("{} ({})", i18n.tr("modal.slash_arc.sync_frames"), project_frame_count),
                            ),
                        );
                        ui.add_enabled(
                            !effective_sync,
                            egui::Checkbox::new(
                                &mut self.append_frames,
                                i18n.tr("modal.proc_anim.append_frames"),
                            ),
                        );
                    });
                });

                ui.separator();
                ui.horizontal(|ui| {
                    if ui
                        .button(RichText::new(format!("{FA_MAGIC_WAND} {}", i18n.tr("modal.slash_arc.bake"))).strong())
                        .clicked()
                    {
                        let append = if effective_sync { false } else { self.append_frames };
                        bake_result = Some((self.preview_frames.clone(), append));
                        close_requested = true;
                    }
                    if ui
                        .button(format!("{FA_CLOSE} {}", i18n.tr("modal.modify_sel.cancel")))
                        .clicked()
                    {
                        close_requested = true;
                    }
                });
            });

        self.open = window_open && !close_requested;
        bake_result
    }
}

#[derive(Default)]
pub struct NineSliceModalState {
    pub open: bool,
    pub config: NineSliceConfig,
    pub copied_feedback: bool,
    src_tex: Option<TextureHandle>,
    dst_tex: Option<TextureHandle>,
    cached_src_img: Option<RgbaImage>,
    last_src_frame: Option<(usize, u32, u32)>,
    last_cfg: Option<NineSliceConfig>,
}

impl NineSliceModalState {
    fn clear_cache(&mut self) {
        self.cached_src_img = None;
        self.src_tex = None;
        self.dst_tex = None;
        self.last_src_frame = None;
        self.last_cfg = None;
    }

    pub fn open_fresh(&mut self, frame_w: u32, frame_h: u32) {
        self.open = true;
        self.copied_feedback = false;
        self.config.left = (frame_w / 4).max(1);
        self.config.right = (frame_w / 4).max(1);
        self.config.top = (frame_h / 4).max(1);
        self.config.bottom = (frame_h / 4).max(1);
        self.config.target_w = (frame_w * 2).clamp(16, 256);
        self.config.target_h = (frame_h + 16).clamp(16, 256);
        self.clear_cache();
    }

    pub fn show(
        &mut self,
        ctx: &Context,
        i18n: &I18n,
        project: &Project,
        bg: (BackgroundMode, [u8; 4]),
    ) {
        if !self.open {
            return;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.open = false;
            self.clear_cache();
            return;
        }

        let fw = project.metadata.frame_width.max(1);
        let fh = project.metadata.frame_height.max(1);
        let src_key = (project.active_frame, fw, fh);
        if self.src_tex.is_none()
            || self.cached_src_img.is_none()
            || self.last_src_frame != Some(src_key)
        {
            let src_img = extract_frame_from_project(project, project.active_frame);
            update_nearest_texture(ctx, &mut self.src_tex, "nine_slice_src", &src_img);
            self.cached_src_img = Some(src_img);
            self.last_src_frame = Some(src_key);
            self.last_cfg = None;
        }
        if self.dst_tex.is_none() || self.last_cfg != Some(self.config) {
            if let Some(ref src_img) = self.cached_src_img {
                let stretched = render_nine_slice_preview(src_img, &self.config);
                update_nearest_texture(ctx, &mut self.dst_tex, "nine_slice_dst", &stretched);
                self.last_cfg = Some(self.config);
            }
        }

        let mut window_open = self.open;
        let mut close_requested = false;

        Window::new(i18n.tr("modal.nine_slice.title"))
            .open(&mut window_open)
            .collapsible(false)
            .resizable(false)
            .default_width(580.0)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.viewport_rect().center())
            .constrain(true)
            .show(ctx, |ui| {
                ui.columns(2, |cols| {
                    cols[0].vertical(|ui| {
                        let box_sz = Vec2::splat(200.0);
                        let (rect, _) = ui.allocate_exact_size(box_sz, Sense::hover());
                        if let Some(tex) = &self.src_tex {
                            let img_rect = fit_texture_rect(rect, tex);
                            draw_preview_background(ui.painter(), img_rect, bg.0, bg.1, 10.0);
                            draw_fitted_texture(ui.painter(), img_rect, tex);
                            let line_col = Stroke::new(1.5, Color32::from_rgb(80, 235, 130));
                            let lx = img_rect.min.x + (self.config.left as f32 / fw as f32) * img_rect.width();
                            let rx = img_rect.max.x - (self.config.right as f32 / fw as f32) * img_rect.width();
                            let ty = img_rect.min.y + (self.config.top as f32 / fh as f32) * img_rect.height();
                            let by = img_rect.max.y - (self.config.bottom as f32 / fh as f32) * img_rect.height();
                            ui.painter().line_segment([Pos2::new(lx, img_rect.min.y), Pos2::new(lx, img_rect.max.y)], line_col);
                            ui.painter().line_segment([Pos2::new(rx, img_rect.min.y), Pos2::new(rx, img_rect.max.y)], line_col);
                            ui.painter().line_segment([Pos2::new(img_rect.min.x, ty), Pos2::new(img_rect.max.x, ty)], line_col);
                            ui.painter().line_segment([Pos2::new(img_rect.min.x, by), Pos2::new(img_rect.max.x, by)], line_col);
                        } else {
                            draw_preview_background(ui.painter(), rect, bg.0, bg.1, 10.0);
                        }
                        ui.add_space(4.0);
                        egui::Grid::new("nine_slice_margins")
                            .num_columns(4)
                            .spacing([6.0, 4.0])
                            .show(ui, |ui| {
                                ui.label("L:");
                                ui.add(egui::DragValue::new(&mut self.config.left).range(0..=fw));
                                ui.label("R:");
                                ui.add(egui::DragValue::new(&mut self.config.right).range(0..=fw));
                                ui.end_row();
                                ui.label("T:");
                                ui.add(egui::DragValue::new(&mut self.config.top).range(0..=fh));
                                ui.label("B:");
                                ui.add(egui::DragValue::new(&mut self.config.bottom).range(0..=fh));
                                ui.end_row();
                            });
                    });

                    cols[1].vertical(|ui| {
                        let box_sz = Vec2::splat(200.0);
                        let (rect, _) = ui.allocate_exact_size(box_sz, Sense::hover());
                        if let Some(tex) = &self.dst_tex {
                            let img_rect = fit_texture_rect(rect, tex);
                            draw_preview_background(ui.painter(), img_rect, bg.0, bg.1, 10.0);
                            draw_fitted_texture(ui.painter(), img_rect, tex);
                        } else {
                            draw_preview_background(ui.painter(), rect, bg.0, bg.1, 10.0);
                        }
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.label("W:");
                            ui.add(egui::DragValue::new(&mut self.config.target_w).range(8..=256));
                            ui.label("H:");
                            ui.add(egui::DragValue::new(&mut self.config.target_h).range(8..=256));
                        });
                        ui.horizontal(|ui| {
                            for (w, h) in [(48, 24), (96, 48), (128, 64)] {
                                if ui.small_button(format!("{}×{}", w, h)).clicked() {
                                    self.config.target_w = w;
                                    self.config.target_h = h;
                                }
                            }
                        });
                    });
                });

                ui.separator();
                ui.horizontal(|ui| {
                    if ui
                        .button(RichText::new(format!("{FA_COPY} {}", i18n.tr("modal.nine_slice.copy_json"))).strong())
                        .clicked()
                    {
                        ctx.copy_text(format_nine_slice_json(&self.config));
                        self.copied_feedback = true;
                    }
                    if self.copied_feedback {
                        ui.weak(FA_CHECK);
                    }
                    if ui
                        .button(format!("{FA_CLOSE} {}", i18n.tr("modal.modify_sel.cancel")))
                        .clicked()
                    {
                        close_requested = true;
                    }
                });
            });

        self.open = window_open && !close_requested;
        if !self.open {
            self.clear_cache();
        }
    }
}

pub fn extract_frame_from_project(project: &Project, frame_idx: usize) -> RgbaImage {
    let fw = project.metadata.frame_width.max(1);
    let fh = project.metadata.frame_height.max(1);
    let (ox, oy) = project.metadata.frame_origin(frame_idx);
    let comp = project.composited_atlas_rgba();
    let mut frame = RgbaImage::new(fw, fh);
    for y in 0..fh {
        for x in 0..fw {
            let ax = ox + x;
            let ay = oy + y;
            if ax < comp.width() && ay < comp.height() {
                frame.put_pixel(x, y, *comp.get_pixel(ax, ay));
            }
        }
    }
    frame
}

pub(crate) fn extract_all_frames(project: &Project) -> Vec<RgbaImage> {
    let count = project.metadata.frame_count.max(1) as usize;
    let comp = project.composited_atlas_rgba();
    let fw = project.metadata.frame_width.max(1);
    let fh = project.metadata.frame_height.max(1);
    let mut out = Vec::with_capacity(count);
    for f_idx in 0..count {
        let (ox, oy) = project.metadata.frame_origin(f_idx);
        let mut frame = RgbaImage::new(fw, fh);
        for y in 0..fh {
            for x in 0..fw {
                let ax = ox + x;
                let ay = oy + y;
                if ax < comp.width() && ay < comp.height() {
                    frame.put_pixel(x, y, *comp.get_pixel(ax, ay));
                }
            }
        }
        out.push(frame);
    }
    out
}

pub(crate) fn update_nearest_texture(
    ctx: &Context,
    handle: &mut Option<TextureHandle>,
    name: &str,
    img: &RgbaImage,
) {
    let size = [img.width().max(1) as usize, img.height().max(1) as usize];
    let cimg = ColorImage::from_rgba_unmultiplied(size, img.as_raw());
    match handle {
        Some(tex) if tex.size() == size => tex.set(cimg, TextureOptions::NEAREST),
        _ => *handle = Some(ctx.load_texture(name, cimg, TextureOptions::NEAREST)),
    }
}

pub(crate) fn fit_texture_rect(bounds: Rect, tex: &TextureHandle) -> Rect {
    let sz = tex.size_vec2();
    let scale = (bounds.width() / sz.x.max(1.0))
        .min(bounds.height() / sz.y.max(1.0))
        .max(0.1);
    Rect::from_center_size(bounds.center(), sz * scale)
}

pub(crate) fn draw_fitted_texture(painter: &egui::Painter, bounds: Rect, tex: &TextureHandle) -> Rect {
    let dst = fit_texture_rect(bounds, tex);
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    painter.image(tex.id(), dst, uv, Color32::WHITE);
    dst
}
