use crate::canvas::overlays::draw_preview_background;
use crate::canvas::viewport::BackgroundMode;
use crate::i18n::I18n;
use crate::io::export::BatchExportConfig;
use crate::io::packer::{pack_project_atlas, PackerSettings};
use crate::io::settings::{is_modifier_key, AppSettings, HotkeyAction, KeyBinding};
use crate::io::updater::GITHUB_REPO_URL;
use crate::model::metadata::ProjectMetadata;
use crate::model::palette::{
    extract_color_occurrences, extract_palette_from_occurrences, parse_palette_png,
    parse_palette_text, ColorOccurrence,
    PaletteDitherMode, PaletteExtractAlgorithm, PREDEFINED_PALETTES,
};
use crate::model::sketch::{BackgroundRemovalTarget, BakePaletteSource, BakeSketchSettings, PixelPrecisionMode};
use crate::model::project::Project;
use crate::model::inbetween::{generate_inbetween_sequence, FlowDirection, InbetweenAlgorithm, InbetweenConfig, InbetweenMode, InbetweenScope};
use crate::theme::*;
use crate::tools::fill::{OutlineCornerStyle, OutlinePlacement};
use crate::tools::filters::{
    build_curves_lut, ConvolutionPreset, CurvesChannel, CurvesFilterConfig, DesaturateMode,
};
use crate::tools::selection::SelectionModifyShape;
use crate::tools::transforms::RotationAlgorithm;
use egui::{vec2, Color32, Context, RichText, Sense, Stroke, StrokeKind, Ui, Vec2, Window};
use image::RgbaImage;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WizardProjectType {
    StaticSprite,
    AnimationAtlas,
}

#[cfg(target_arch = "wasm32")]
type PendingImportedPalette = std::sync::Arc<std::sync::Mutex<Option<(String, Vec<[u8; 4]>)>>>;

pub struct NewProjectWizardState {
    pub open: bool,
    pub project_name: String,
    pub project_type: WizardProjectType,
    pub frame_width: u32,
    pub frame_height: u32,
    pub frame_count: u32,
    pub columns: u32,
    pub color_limit_index: usize,
    pub selected_palette_preset: usize,
    pub imported_palette: Option<(String, Vec<[u8; 4]>)>,
    pub use_imported_palette: bool,
    #[cfg(target_arch = "wasm32")]
    pub pending_imported_palette: PendingImportedPalette,
}

impl Default for NewProjectWizardState {
    fn default() -> Self {
        Self::from_settings(&crate::io::settings::NewProjectDefaults::default())
    }
}

impl NewProjectWizardState {
    pub const FRAME_PRESETS: [(u32, u32, &'static str); 9] = [
        (8, 8, "8×8"),
        (16, 16, "16×16"),
        (24, 24, "24×24"),
        (32, 32, "32×32"),
        (48, 48, "48×48"),
        (64, 64, "64×64"),
        (128, 128, "128×128"),
        (256, 256, "256×256"),
        (480, 270, "480×270"),
    ];

    pub const COLOR_LIMIT_OPTIONS: [Option<u32>; 7] = [
        Some(4),
        Some(8),
        Some(16),
        Some(32),
        Some(64),
        Some(256),
        None,
    ];

    pub fn from_settings(defaults: &crate::io::settings::NewProjectDefaults) -> Self {
        Self {
            open: false,
            project_name: String::from("sprite"),
            project_type: if defaults.is_animation_atlas {
                WizardProjectType::AnimationAtlas
            } else {
                WizardProjectType::StaticSprite
            },
            frame_width: defaults.frame_width.clamp(1, 2048),
            frame_height: defaults.frame_height.clamp(1, 2048),
            frame_count: defaults.frame_count.clamp(1, 512),
            columns: defaults.columns.clamp(1, defaults.frame_count.max(1)),
            color_limit_index: defaults
                .color_limit_index
                .min(Self::COLOR_LIMIT_OPTIONS.len().saturating_sub(1)),
            selected_palette_preset: defaults
                .selected_palette_preset
                .min(PREDEFINED_PALETTES.len().saturating_sub(1)),
            imported_palette: None,
            use_imported_palette: false,
            #[cfg(target_arch = "wasm32")]
            pending_imported_palette: std::sync::Arc::new(std::sync::Mutex::new(None)),
        }
    }

    pub fn reset_to_defaults(&mut self) {
        let def = crate::io::settings::NewProjectDefaults::default();
        self.project_name = String::from("sprite");
        self.project_type = if def.is_animation_atlas {
            WizardProjectType::AnimationAtlas
        } else {
            WizardProjectType::StaticSprite
        };
        self.frame_width = def.frame_width;
        self.frame_height = def.frame_height;
        self.frame_count = def.frame_count;
        self.columns = def.columns;
        self.selected_palette_preset = def.selected_palette_preset;
        self.color_limit_index = def.color_limit_index;
        self.imported_palette = None;
        self.use_imported_palette = false;
    }

    pub fn trigger_import_palette(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter(
                    "Palette / Image (.png, .hex, .pal, .gpl, .txt)",
                    &["png", "hex", "pal", "txt", "gpl", "jpg", "jpeg", "webp"],
                )
                .pick_file()
            {
                let is_img = path
                    .extension()
                    .and_then(|s| s.to_str())
                    .map(|s| {
                        s.eq_ignore_ascii_case("png")
                            || s.eq_ignore_ascii_case("jpg")
                            || s.eq_ignore_ascii_case("jpeg")
                            || s.eq_ignore_ascii_case("webp")
                    })
                    .unwrap_or(false);

                if let Ok(bytes) = std::fs::read(&path) {
                    let file_stem = path
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("Imported")
                        .to_string();

                    let colors = if is_img || bytes.starts_with(b"\x89PNG") {
                        parse_palette_png(&bytes).unwrap_or_else(|_| {
                            if let Ok(rgba_img) = crate::io::storage::IoManager::decode_image_bytes(&bytes) {
                                let occ = extract_color_occurrences(&rgba_img, true);
                                extract_palette_from_occurrences(
                                    &occ,
                                    256,
                                    PaletteExtractAlgorithm::MostFrequent,
                                )
                            } else {
                                Vec::new()
                            }
                        })
                    } else if let Ok(text) = String::from_utf8(bytes) {
                        parse_palette_text(&text)
                    } else {
                        Vec::new()
                    };

                    if !colors.is_empty() {
                        let display_name = format!("{} ({})", file_stem, colors.len());
                        self.imported_palette = Some((display_name, colors));
                        self.use_imported_palette = true;
                    }
                }
            }
        }

        #[cfg(target_arch = "wasm32")]
        {
            let pending = self.pending_imported_palette.clone();
            wasm_bindgen_futures::spawn_local(async move {
                if let Some(file) = rfd::AsyncFileDialog::new()
                    .add_filter(
                        "Palette / Image (.png, .hex, .pal, .gpl, .txt)",
                        &["png", "hex", "pal", "txt", "gpl", "jpg", "jpeg", "webp"],
                    )
                    .pick_file()
                    .await
                {
                    let name = file.file_name();
                    let bytes = file.read().await;
                    let name_lower = name.to_lowercase();
                    let is_img = name_lower.ends_with(".png")
                        || name_lower.ends_with(".jpg")
                        || name_lower.ends_with(".jpeg")
                        || name_lower.ends_with(".webp")
                        || bytes.starts_with(b"\x89PNG");

                    let colors = if is_img {
                        parse_palette_png(&bytes).unwrap_or_else(|_| {
                            if let Ok(rgba_img) = crate::io::storage::IoManager::decode_image_bytes(&bytes) {
                                let occ = extract_color_occurrences(&rgba_img, true);
                                extract_palette_from_occurrences(
                                    &occ,
                                    256,
                                    PaletteExtractAlgorithm::MostFrequent,
                                )
                            } else {
                                Vec::new()
                            }
                        })
                    } else if let Ok(text) = String::from_utf8(bytes) {
                        parse_palette_text(&text)
                    } else {
                        Vec::new()
                    };

                    if !colors.is_empty() {
                        let display_name = format!("{} ({})", name, colors.len());
                        if let Ok(mut lock) = pending.lock() {
                            *lock = Some((display_name, colors));
                        }
                    }
                }
            });
        }
    }

    pub fn build_metadata(&self) -> ProjectMetadata {
        let (frames, cols) = match self.project_type {
            WizardProjectType::StaticSprite => (1, 1),
            WizardProjectType::AnimationAtlas => (
                self.frame_count.max(1),
                self.columns.max(1).min(self.frame_count.max(1)),
            ),
        };

        let target_limit = Self::COLOR_LIMIT_OPTIONS
            .get(self.color_limit_index)
            .copied()
            .flatten();

        let clean_name = if self.project_name.trim().is_empty() {
            String::from("sprite")
        } else {
            self.project_name.trim().to_string()
        };

        let mut meta = ProjectMetadata::new_config(
            clean_name,
            self.frame_width.max(1),
            self.frame_height.max(1),
            frames,
            cols,
            target_limit,
        );
        let preset_idx = self
            .selected_palette_preset
            .min(PREDEFINED_PALETTES.len().saturating_sub(1));
        if self.use_imported_palette {
            if let Some((ref name, ref colors)) = self.imported_palette {
                meta.palette = crate::model::palette::PaletteData {
                    colors: colors.clone(),
                    swaps: vec![crate::model::palette::PaletteSwap {
                        name: name.clone(),
                        colors: colors.clone(),
                    }],
                    active_swap_index: 0,
                    global_color_replace: true,
                };
            } else {
                meta.palette = PREDEFINED_PALETTES[preset_idx].to_palette_data();
            }
        } else {
            meta.palette = PREDEFINED_PALETTES[preset_idx].to_palette_data();
        }
        meta
    }

    pub fn show(&mut self, ctx: &Context, i18n: &I18n) -> Option<ProjectMetadata> {
        if !self.open {
            return None;
        }

        #[cfg(target_arch = "wasm32")]
        if let Ok(mut lock) = self.pending_imported_palette.lock() {
            if let Some((name, colors)) = lock.take() {
                self.imported_palette = Some((name, colors));
                self.use_imported_palette = true;
            }
        }

        let mut created_meta = None;
        let mut window_open = self.open;
        let mut close_requested = false;

        Window::new(i18n.tr("modal.new_project.title"))
            .open(&mut window_open)
            .collapsible(false)
            .resizable(false)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.viewport_rect().center())
            .constrain(true)
            .show(ctx, |ui: &mut Ui| {
                ui.set_min_width(380.0);

                ui.horizontal(|ui| {
                    ui.label(i18n.tr("modal.new_project.name"));
                    ui.text_edit_singleline(&mut self.project_name);
                });

                ui.separator();

                ui.label(i18n.tr("modal.new_project.type"));
                ui.horizontal(|ui| {
                    ui.selectable_value(
                        &mut self.project_type,
                        WizardProjectType::StaticSprite,
                        i18n.tr("modal.new_project.type_static"),
                    );
                    ui.selectable_value(
                        &mut self.project_type,
                        WizardProjectType::AnimationAtlas,
                        i18n.tr("modal.new_project.type_atlas"),
                    );
                });

                ui.add_space(4.0);
                ui.label(i18n.tr("modal.new_project.presets"));
                ui.horizontal_wrapped(|ui| {
                    for (pw, ph, label) in Self::FRAME_PRESETS {
                        let active = self.frame_width == pw && self.frame_height == ph;
                        if ui.selectable_label(active, label).clicked() {
                            self.frame_width = pw;
                            self.frame_height = ph;
                        }
                    }
                });

                ui.add_space(4.0);
                egui::Grid::new("new_project_dimensions_grid")
                    .num_columns(2)
                    .spacing([12.0, 6.0])
                    .show(ui, |ui| {
                        ui.label(i18n.tr("modal.new_project.width"));
                        ui.add(egui::DragValue::new(&mut self.frame_width).range(1..=2048));
                        ui.end_row();

                        ui.label(i18n.tr("modal.new_project.height"));
                        ui.add(egui::DragValue::new(&mut self.frame_height).range(1..=2048));
                        ui.end_row();

                        if self.project_type == WizardProjectType::AnimationAtlas {
                            ui.label(i18n.tr("modal.new_project.frame_count"));
                            if ui
                                .add(egui::DragValue::new(&mut self.frame_count).range(1..=512))
                                .changed()
                            {
                                self.columns = self.columns.min(self.frame_count.max(1));
                            }
                            ui.end_row();

                            ui.label(i18n.tr("modal.new_project.columns"));
                            ui.add(
                                egui::DragValue::new(&mut self.columns)
                                    .range(1..=self.frame_count.max(1)),
                            );
                            ui.end_row();
                        }

                        ui.label(i18n.tr("modal.new_project.palette_preset"));
                        let preset_idx = self
                            .selected_palette_preset
                            .min(PREDEFINED_PALETTES.len().saturating_sub(1));
                        let display_text = if self.use_imported_palette {
                            if let Some((ref name, _)) = self.imported_palette {
                                name.as_str()
                            } else {
                                PREDEFINED_PALETTES[preset_idx].name
                            }
                        } else {
                            PREDEFINED_PALETTES[preset_idx].name
                        };
                        egui::ComboBox::from_id_salt("wizard_palette_preset_combo")
                            .width(200.0)
                            .height(380.0)
                            .selected_text(display_text)
                            .show_ui(ui, |ui| {
                                if ui
                                    .add(
                                        egui::Button::new(format!(
                                            "{FA_IMPORT} {}",
                                            i18n.tr("modal.new_project.import_palette")
                                        ))
                                        .fill(ui.visuals().faint_bg_color),
                                    )
                                    .clicked()
                                {
                                    self.trigger_import_palette();
                                    ui.close();
                                }
                                ui.separator();

                                if let Some((ref name, _)) = self.imported_palette {
                                    if ui
                                        .selectable_label(
                                            self.use_imported_palette,
                                            format!("{FA_CHECK} {name}"),
                                        )
                                        .clicked()
                                    {
                                        self.use_imported_palette = true;
                                    }
                                }

                                for (idx, p) in PREDEFINED_PALETTES.iter().enumerate() {
                                    let is_sel = !self.use_imported_palette
                                        && self.selected_palette_preset == idx;
                                    if ui.selectable_label(is_sel, p.name).clicked() {
                                        self.selected_palette_preset = idx;
                                        self.use_imported_palette = false;
                                    }
                                }
                            });
                        ui.end_row();

                        ui.label(i18n.tr("modal.new_project.color_limit"));
                        egui::ComboBox::from_id_salt("wizard_color_limit_combo")
                            .selected_text(match Self::COLOR_LIMIT_OPTIONS[self.color_limit_index] {
                                Some(n) => n.to_string(),
                                None => i18n.tr("panel.palette.unlimited").to_string(),
                            })
                            .show_ui(ui, |ui| {
                                for (idx, opt) in Self::COLOR_LIMIT_OPTIONS.iter().enumerate() {
                                    let text = match opt {
                                        Some(n) => n.to_string(),
                                        None => i18n.tr("panel.palette.unlimited").to_string(),
                                    };
                                    ui.selectable_value(&mut self.color_limit_index, idx, text);
                                }
                            });
                        ui.end_row();
                    });

                // Preview strip of the selected predefined or imported palette
                let preset_colors: Vec<[u8; 4]> = if self.use_imported_palette {
                    if let Some((_, ref colors)) = self.imported_palette {
                        colors.clone()
                    } else {
                        PREDEFINED_PALETTES[self
                            .selected_palette_preset
                            .min(PREDEFINED_PALETTES.len().saturating_sub(1))]
                        .to_rgba_vec()
                    }
                } else {
                    PREDEFINED_PALETTES[self
                        .selected_palette_preset
                        .min(PREDEFINED_PALETTES.len().saturating_sub(1))]
                    .to_rgba_vec()
                };
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::splat(2.0);
                    for [r, g, b, a] in preset_colors.iter().copied().take(32) {
                        let (rect, _) =
                            ui.allocate_exact_size(Vec2::splat(12.0), egui::Sense::hover());
                        ui.painter().rect_filled(
                            rect,
                            1.5,
                            Color32::from_rgba_unmultiplied(r, g, b, a),
                        );
                    }
                });

                ui.separator();

                let preview_meta = self.build_metadata();
                let (atlas_w, atlas_h) = preview_meta.atlas_dimensions();
                let atlas_too_large = atlas_w > 8192 || atlas_h > 8192;
                ui.horizontal(|ui| {
                    ui.label(i18n.tr("modal.new_project.atlas_summary"));
                    ui.strong(format!(
                        "{}×{} px ({}×{})",
                        atlas_w, atlas_h, preview_meta.columns, preview_meta.rows
                    ));
                });
                if atlas_too_large {
                    ui.colored_label(
                        Color32::from_rgb(235, 80, 80),
                        format!("⚠ {} (> 8192×8192 px)", i18n.tr("modal.new_project.atlas_summary")),
                    );
                }

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(
                            !atlas_too_large,
                            egui::Button::new(format!("{FA_PLUS} {}", i18n.tr("modal.new_project.create"))),
                        )
                        .clicked()
                    {
                        created_meta = Some(preview_meta);
                        close_requested = true;
                    }
                    if ui.button(format!("{FA_CLOSE} {}", i18n.tr("modal.new_project.cancel"))).clicked() {
                        close_requested = true;
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .button(format!("{FA_RESET} {}", i18n.tr("modal.new_project.reset")))
                            .on_hover_text(i18n.tr("tooltip.new_project.reset"))
                            .clicked()
                        {
                            self.reset_to_defaults();
                        }
                    });
                });
            });

        self.open = window_open && !close_requested;
        created_meta
    }
}

#[derive(Default)]
pub struct ReGridModalState {
    pub open: bool,
    pub new_columns: u32,
}

impl ReGridModalState {
    pub fn open_for(&mut self, project: &Project) {
        self.new_columns = project.metadata.columns.max(1);
        self.open = true;
    }

    pub fn show(&mut self, ctx: &Context, i18n: &I18n, project: &Project) -> Option<u32> {
        if !self.open {
            return None;
        }
        let mut applied_cols = None;
        let mut window_open = self.open;
        let mut close_requested = false;
        let total = project.metadata.frame_count.max(1);
        self.new_columns = self.new_columns.clamp(1, total);

        Window::new(i18n.tr("modal.regrid.title"))
            .open(&mut window_open)
            .collapsible(false)
            .resizable(false)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.viewport_rect().center())
            .constrain(true)
            .show(ctx, |ui| {
                ui.set_min_width(300.0);
                ui.horizontal(|ui| {
                    ui.label(i18n.tr("modal.regrid.current"));
                    ui.strong(format!(
                        "{}×{} ({} {})",
                        project.metadata.columns,
                        project.metadata.rows,
                        total,
                        i18n.tr("inbetween.frames_unit")
                    ));
                });
                ui.horizontal(|ui| {
                    ui.label(i18n.tr("modal.regrid.columns"));
                    ui.add(egui::DragValue::new(&mut self.new_columns).range(1..=total));
                });
                self.new_columns = self.new_columns.clamp(1, total.max(1));
                let new_rows = total.div_ceil(self.new_columns);
                let aw = (self.new_columns as u64).saturating_mul(project.metadata.frame_width as u64);
                let ah = (new_rows as u64).saturating_mul(project.metadata.frame_height as u64);
                let exceeds_limit = aw > 8192 || ah > 8192;
                ui.horizontal(|ui| {
                    ui.label(i18n.tr("modal.regrid.resulting"));
                    ui.strong(format!("{}×{} px ({}×{})", aw, ah, self.new_columns, new_rows));
                });
                if exceeds_limit {
                    ui.colored_label(
                        Color32::from_rgb(255, 95, 95),
                        format!("⚠ {}×{} px > 8192×8192", aw, ah),
                    );
                }

                ui.separator();
                ui.label(i18n.tr("modal.regrid.preview"));

                let preview_w = 260.0;
                let aspect = (self.new_columns as f32 * project.metadata.frame_width as f32)
                    / (new_rows as f32 * project.metadata.frame_height as f32).max(1.0);
                let preview_h = (preview_w / aspect).clamp(40.0, 150.0);
                let (rect, _) = ui.allocate_exact_size(egui::vec2(preview_w, preview_h), egui::Sense::hover());
                let painter = ui.painter_at(rect);
                painter.rect_filled(rect, 4.0, Color32::from_black_alpha(100));
                let cell_w = rect.width() / self.new_columns as f32;
                let cell_h = rect.height() / new_rows as f32;

                painter.rect_stroke(
                    rect,
                    4.0,
                    egui::Stroke::new(1.0, Color32::from_white_alpha(40)),
                    egui::StrokeKind::Inside,
                );

                for i in 0..total {
                    let c = i % self.new_columns;
                    let r = i / self.new_columns;
                    let cell_rect = egui::Rect::from_min_size(
                        egui::pos2(rect.min.x + c as f32 * cell_w, rect.min.y + r as f32 * cell_h),
                        egui::vec2(cell_w, cell_h),
                    );
                    painter.rect_filled(
                        cell_rect.shrink(1.0),
                        2.0,
                        Color32::from_rgba_unmultiplied(46, 120, 200, 150),
                    );
                    painter.rect_stroke(
                        cell_rect.shrink(1.0),
                        2.0,
                        egui::Stroke::new(1.0, Color32::from_white_alpha(70)),
                        egui::StrokeKind::Inside,
                    );
                    if cell_w >= 14.0 && cell_h >= 12.0 {
                        painter.text(
                            cell_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            format!("{}", i + 1),
                            egui::FontId::proportional(10.0),
                            Color32::WHITE,
                        );
                    }
                }

                ui.separator();
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(
                            !exceeds_limit,
                            egui::Button::new(format!("{FA_CHECK} {}", i18n.tr("modal.regrid.apply"))),
                        )
                        .clicked()
                    {
                        applied_cols = Some(self.new_columns);
                        close_requested = true;
                    }
                    if ui.button(format!("{FA_CLOSE} {}", i18n.tr("modal.new_project.cancel"))).clicked() {
                        close_requested = true;
                    }
                });
            });

        self.open = window_open && !close_requested;
        applied_cols
    }
}

pub struct Resize9GridModalState {
    pub open: bool,
    pub current_width: u32,
    pub current_height: u32,
    pub new_width: u32,
    pub new_height: u32,
    pub columns: u32,
    pub rows: u32,
    pub lock_aspect_ratio: bool,
    pub aspect_ratio: f32,
    pub anchor_col: u8,
    pub anchor_row: u8,
}

impl Default for Resize9GridModalState {
    fn default() -> Self {
        Self {
            open: false,
            current_width: 32,
            current_height: 32,
            new_width: 32,
            new_height: 32,
            columns: 1,
            rows: 1,
            lock_aspect_ratio: false,
            aspect_ratio: 1.0,
            anchor_col: 1,
            anchor_row: 1, // Default Center
        }
    }
}

impl Resize9GridModalState {
    pub fn open_for(&mut self, project: &Project) {
        let w = project.metadata.frame_width.max(1);
        let h = project.metadata.frame_height.max(1);
        self.current_width = w;
        self.current_height = h;
        self.new_width = w;
        self.new_height = h;
        self.columns = project.metadata.columns.max(1);
        self.rows = project.metadata.rows.max(1);
        self.aspect_ratio = w as f32 / h.max(1) as f32;
        self.open = true;
    }

    pub fn show(&mut self, ctx: &Context, i18n: &I18n) -> Option<(u32, u32, u8, u8)> {
        if !self.open {
            return None;
        }
        let mut applied = None;
        let mut window_open = self.open;
        let mut close_requested = false;

        Window::new(i18n.tr("modal.resize9.title"))
            .open(&mut window_open)
            .collapsible(false)
            .resizable(false)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.viewport_rect().center())
            .constrain(true)
            .show(ctx, |ui| {
                ui.set_min_width(400.0);

                // Current size header
                ui.horizontal(|ui| {
                    ui.label(i18n.tr("modal.resize9.current_size"));
                    ui.strong(format!("{} × {} px", self.current_width, self.current_height));
                });
                ui.add_space(4.0);
                ui.separator();
                ui.add_space(4.0);

                ui.horizontal(|ui| {
                    // Left Column: Controls & Presets
                    ui.vertical(|ui| {
                        ui.set_width(240.0);

                        // Width input
                        ui.horizontal(|ui| {
                            ui.label(i18n.tr("modal.resize9.new_w"));
                            if ui.add(egui::DragValue::new(&mut self.new_width).range(1..=2048)).changed()
                                && self.lock_aspect_ratio
                                && self.aspect_ratio > 0.0
                            {
                                self.new_height = ((self.new_width as f32 / self.aspect_ratio).round() as u32).clamp(1, 2048);
                            }
                            let dw = self.new_width as i32 - self.current_width as i32;
                            if dw > 0 {
                                ui.colored_label(Color32::from_rgb(80, 200, 120), format!("(+{})", dw));
                            } else if dw < 0 {
                                ui.colored_label(Color32::from_rgb(255, 120, 80), format!("({})", dw));
                            }
                        });

                        // Height input
                        ui.horizontal(|ui| {
                            ui.label(i18n.tr("modal.resize9.new_h"));
                            if ui.add(egui::DragValue::new(&mut self.new_height).range(1..=2048)).changed()
                                && self.lock_aspect_ratio
                                && self.aspect_ratio > 0.0
                            {
                                self.new_width = ((self.new_height as f32 * self.aspect_ratio).round() as u32).clamp(1, 2048);
                            }
                            let dh = self.new_height as i32 - self.current_height as i32;
                            if dh > 0 {
                                ui.colored_label(Color32::from_rgb(80, 200, 120), format!("(+{})", dh));
                            } else if dh < 0 {
                                ui.colored_label(Color32::from_rgb(255, 120, 80), format!("({})", dh));
                            }
                        });

                        ui.add_space(2.0);

                        // Lock aspect ratio
                        let lock_icon = if self.lock_aspect_ratio { FA_LOCK } else { FA_LOCK_OPEN };
                        if ui
                            .selectable_label(
                                self.lock_aspect_ratio,
                                format!("{lock_icon} {}", i18n.tr("modal.resize9.lock_aspect")),
                            )
                            .clicked()
                        {
                            self.lock_aspect_ratio = !self.lock_aspect_ratio;
                            if self.lock_aspect_ratio && self.new_height > 0 {
                                self.aspect_ratio = self.new_width as f32 / self.new_height as f32;
                            }
                        }

                        ui.add_space(4.0);

                        // Presets
                        ui.horizontal(|ui| {
                            if ui.small_button("+8").clicked() {
                                self.new_width = (self.new_width + 8).min(2048);
                                self.new_height = (self.new_height + 8).min(2048);
                                if self.new_height > 0 {
                                    self.aspect_ratio = self.new_width as f32 / self.new_height as f32;
                                }
                            }
                            if ui.small_button("+16").clicked() {
                                self.new_width = (self.new_width + 16).min(2048);
                                self.new_height = (self.new_height + 16).min(2048);
                                if self.new_height > 0 {
                                    self.aspect_ratio = self.new_width as f32 / self.new_height as f32;
                                }
                            }
                            if ui.small_button("×2").clicked() {
                                self.new_width = (self.new_width * 2).min(2048);
                                self.new_height = (self.new_height * 2).min(2048);
                            }
                            if ui.small_button("/2").clicked() {
                                self.new_width = (self.new_width / 2).max(1);
                                self.new_height = (self.new_height / 2).max(1);
                            }
                            if ui.small_button(format!("{FA_RESET} {}", i18n.tr("modal.resize9.preset_reset"))).clicked() {
                                self.new_width = self.current_width;
                                self.new_height = self.current_height;
                                if self.new_height > 0 {
                                    self.aspect_ratio = self.new_width as f32 / self.new_height as f32;
                                }
                            }
                        });

                        // Crop warning if dimensions are reduced
                        let is_cropped = self.new_width < self.current_width || self.new_height < self.current_height;
                        if is_cropped {
                            ui.add_space(4.0);
                            egui::Frame::new()
                                .fill(Color32::from_rgb(55, 25, 25))
                                .stroke(Stroke::new(1.0, Color32::from_rgb(200, 70, 70)))
                                .corner_radius(4.0)
                                .inner_margin(egui::Margin::same(8))
                                .show(ui, |ui| {
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(RichText::new("⚠").color(Color32::from_rgb(255, 120, 80)).strong());
                                        ui.label(
                                            RichText::new(i18n.tr("modal.resize9.crop_warning"))
                                                .color(Color32::from_rgb(255, 190, 180)),
                                        );
                                    });
                                });
                        }
                    });

                    ui.separator();

                    // Right Column: 3x3 Anchor & Diagram Preview
                    ui.vertical(|ui| {
                        ui.label(i18n.tr("modal.resize9.anchor"));
                        egui::Grid::new("resize_9grid_selector")
                            .spacing([4.0, 4.0])
                            .show(ui, |ui| {
                                for r in 0..3_u8 {
                                    for c in 0..3_u8 {
                                        let selected = self.anchor_col == c && self.anchor_row == r;
                                        let resp = ui.add(
                                            egui::Button::new("")
                                                .selected(selected)
                                                .min_size(Vec2::splat(28.0)),
                                        );
                                        let icon_color = if selected {
                                            ui.visuals().selection.stroke.color
                                        } else if resp.hovered() {
                                            ui.visuals().widgets.hovered.fg_stroke.color
                                        } else {
                                            ui.visuals().text_color()
                                        };
                                        let center = resp.rect.center();
                                        let dx = c as i32 - 1;
                                        let dy = r as i32 - 1;
                                        if dx == 0 && dy == 0 {
                                            ui.painter().circle_filled(center, 2.2, icon_color);
                                        } else {
                                            let dir = Vec2::new(dx as f32, dy as f32).normalized();
                                            let perp = Vec2::new(-dir.y, dir.x);
                                            let half = 4.5;
                                            let tail = center - dir * half;
                                            let tip = center + dir * half;
                                            let wing1 = tip - dir * 3.2 + perp * 2.6;
                                            let wing2 = tip - dir * 3.2 - perp * 2.6;
                                            let stroke = Stroke::new(1.5, icon_color);
                                            ui.painter().line_segment([tail, tip], stroke);
                                            ui.painter().line_segment([tip, wing1], stroke);
                                            ui.painter().line_segment([tip, wing2], stroke);
                                        }
                                        if resp.clicked() {
                                            self.anchor_col = c;
                                            self.anchor_row = r;
                                        }
                                    }
                                    ui.end_row();
                                }
                            });

                        ui.add_space(6.0);
                        ui.label(RichText::new(i18n.tr("modal.resize9.preview")).small());
                        draw_canvas_resize_preview(
                            ui,
                            self.current_width,
                            self.current_height,
                            self.new_width,
                            self.new_height,
                            self.anchor_col,
                            self.anchor_row,
                        );
                    });
                });

                let atlas_w = (self.new_width as u64).saturating_mul(self.columns.max(1) as u64);
                let atlas_h = (self.new_height as u64).saturating_mul(self.rows.max(1) as u64);
                let exceeds_limit = atlas_w > 8192 || atlas_h > 8192;
                if exceeds_limit {
                    ui.colored_label(
                        Color32::from_rgb(255, 95, 95),
                        format!("⚠ {}×{} px > 8192×8192", atlas_w, atlas_h),
                    );
                }

                ui.add_space(8.0);
                ui.separator();
                ui.horizontal(|ui| {
                    let apply_btn = egui::Button::new(
                        RichText::new(format!("{FA_CHECK} {}", i18n.tr("modal.resize9.apply")))
                            .color(Color32::WHITE),
                    )
                    .fill(Color32::from_rgb(38, 120, 70));
                    if ui.add_enabled(!exceeds_limit, apply_btn).clicked() {
                        applied = Some((
                            self.new_width,
                            self.new_height,
                            self.anchor_col,
                            self.anchor_row,
                        ));
                        close_requested = true;
                    }
                    if ui.button(format!("{FA_CLOSE} {}", i18n.tr("modal.new_project.cancel"))).clicked() {
                        close_requested = true;
                    }
                });

                if !exceeds_limit
                    && !ui.ctx().egui_wants_keyboard_input()
                    && ui.input(|i| i.key_pressed(egui::Key::Enter))
                {
                    applied = Some((
                        self.new_width,
                        self.new_height,
                        self.anchor_col,
                        self.anchor_row,
                    ));
                    close_requested = true;
                }
                if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    close_requested = true;
                }
            });

        self.open = window_open && !close_requested;
        applied
    }
}

fn draw_canvas_resize_preview(
    ui: &mut Ui,
    cur_w: u32,
    cur_h: u32,
    new_w: u32,
    new_h: u32,
    anchor_col: u8,
    anchor_row: u8,
) {
    let ow = cur_w.max(1) as f32;
    let oh = cur_h.max(1) as f32;
    let nw = new_w.max(1) as f32;
    let nh = new_h.max(1) as f32;

    let offset_x = match anchor_col {
        0 => 0.0,
        1 => (nw - ow) / 2.0,
        _ => nw - ow,
    };
    let offset_y = match anchor_row {
        0 => 0.0,
        1 => (nh - oh) / 2.0,
        _ => nh - oh,
    };

    let min_x = 0.0_f32.min(offset_x);
    let min_y = 0.0_f32.min(offset_y);
    let max_x = nw.max(offset_x + ow);
    let max_y = nh.max(offset_y + oh);
    let span_w = (max_x - min_x).max(1.0);
    let span_h = (max_y - min_y).max(1.0);

    let (box_rect, _) = ui.allocate_exact_size(Vec2::new(100.0, 85.0), Sense::hover());
    let painter = ui.painter_at(box_rect);
    painter.rect_filled(box_rect, 4.0, Color32::from_black_alpha(100));
    painter.rect_stroke(
        box_rect,
        4.0,
        Stroke::new(1.0, Color32::from_white_alpha(30)),
        StrokeKind::Inside,
    );

    let inner = box_rect.shrink(8.0);
    let scale = (inner.width() / span_w).min(inner.height() / span_h).min(10.0);
    let draw_w = span_w * scale;
    let draw_h = span_h * scale;
    let base_x = inner.center().x - (draw_w / 2.0) - (min_x * scale);
    let base_y = inner.center().y - (draw_h / 2.0) - (min_y * scale);

    let map_rect = |x0: f32, y0: f32, w: f32, h: f32| -> egui::Rect {
        egui::Rect::from_min_size(
            egui::pos2(base_x + x0 * scale, base_y + y0 * scale),
            egui::vec2(w * scale, h * scale),
        )
    };

    let r_new = map_rect(0.0, 0.0, nw, nh);
    let r_old = map_rect(offset_x, offset_y, ow, oh);

    // 1. If expanding, fill new canvas area with green tint
    if nw > ow || nh > oh {
        painter.rect_filled(r_new, 2.0, Color32::from_rgba_unmultiplied(35, 100, 55, 100));
        painter.rect_stroke(
            r_new,
            2.0,
            Stroke::new(1.0, Color32::from_rgb(60, 190, 100)),
            StrokeKind::Inside,
        );
    }

    // 2. If cropping, fill old rect areas outside new rect with red tint
    if nw < ow || nh < oh {
        painter.rect_filled(r_old, 2.0, Color32::from_rgba_unmultiplied(190, 45, 45, 100));
        painter.rect_stroke(
            r_old,
            2.0,
            Stroke::new(1.0, Color32::from_rgb(220, 60, 60)),
            StrokeKind::Inside,
        );
    }

    // 3. Overlap area (retained content)
    let overlap = r_new.intersect(r_old);
    if overlap.is_positive() {
        painter.rect_filled(overlap, 2.0, Color32::from_rgba_unmultiplied(45, 120, 205, 180));
        painter.rect_stroke(
            overlap,
            2.0,
            Stroke::new(1.0, Color32::from_white_alpha(140)),
            StrokeKind::Inside,
        );
    }

    // 4. Bounding outline for new canvas
    painter.rect_stroke(
        r_new,
        2.0,
        Stroke::new(1.5, Color32::from_rgb(255, 255, 255)),
        StrokeKind::Outside,
    );

    // 5. Anchor dot
    let ax = match anchor_col {
        0 => offset_x,
        1 => offset_x + ow / 2.0,
        _ => offset_x + ow,
    };
    let ay = match anchor_row {
        0 => offset_y,
        1 => offset_y + oh / 2.0,
        _ => offset_y + oh,
    };
    let pt = egui::pos2(base_x + ax * scale, base_y + ay * scale);
    painter.circle_filled(pt, 3.5, Color32::from_rgb(255, 220, 40));
    painter.circle_stroke(pt, 3.5, Stroke::new(1.0, Color32::BLACK));
}

pub struct SheetSlicerModalState {
    pub open: bool,
    pub sheet_name: String,
    pub source_rgba: Option<RgbaImage>,
    pub frame_w: u32,
    pub frame_h: u32,
    pub margin_x: u32,
    pub margin_y: u32,
    pub spacing_x: u32,
    pub spacing_y: u32,
    pub target_columns: u32,
    pub selected_frames: Vec<bool>,
    pub preview_texture: Option<egui::TextureHandle>,
    pub preview_zoom: f32,
}

impl Default for SheetSlicerModalState {
    fn default() -> Self {
        Self {
            open: false,
            sheet_name: String::from("sliced_sprite"),
            source_rgba: None,
            frame_w: 32,
            frame_h: 32,
            margin_x: 0,
            margin_y: 0,
            spacing_x: 0,
            spacing_y: 0,
            target_columns: 4,
            selected_frames: Vec::new(),
            preview_texture: None,
            preview_zoom: 0.0,
        }
    }
}

impl SheetSlicerModalState {
    pub fn open_with_sheet(&mut self, name: String, rgba: RgbaImage) {
        self.sheet_name = name;
        self.source_rgba = Some(rgba);
        self.selected_frames.clear();
        self.preview_texture = None;
        self.preview_zoom = 0.0;
        self.auto_detect_grid();
        self.open = true;
    }

    pub fn count_detected_frames(&self) -> (u32, u32) {
        let src = match &self.source_rgba {
            Some(img) => img,
            None => return (0, 0),
        };
        let fw = self.frame_w.max(1);
        let fh = self.frame_h.max(1);
        let step_x = fw.saturating_add(self.spacing_x).max(1);
        let step_y = fh.saturating_add(self.spacing_y).max(1);

        let mut cols = 0;
        let mut x = self.margin_x;
        while x.saturating_add(fw) <= src.width() {
            cols += 1;
            x = x.saturating_add(step_x);
        }

        let mut rows = 0;
        let mut y = self.margin_y;
        while y.saturating_add(fh) <= src.height() {
            rows += 1;
            y = y.saturating_add(step_y);
        }
        (cols, rows)
    }

    pub fn sync_selected_frames(&mut self) {
        const MAX_SLICER_CELLS: usize = 4096;
        let (cols, rows) = self.count_detected_frames();
        let total = (cols as usize).saturating_mul(rows as usize);
        if total > MAX_SLICER_CELLS {
            self.selected_frames.clear();
            return;
        }
        if self.selected_frames.len() != total {
            self.selected_frames = vec![true; total];
            if let Some(src) = &self.source_rgba {
                let fw = self.frame_w.max(1);
                let fh = self.frame_h.max(1);
                let step_x = fw.saturating_add(self.spacing_x).max(1);
                let step_y = fh.saturating_add(self.spacing_y).max(1);
                for idx in 0..total {
                    let r = (idx as u32) / cols.max(1);
                    let c = (idx as u32) % cols.max(1);
                    let ox = self.margin_x + c * step_x;
                    let oy = self.margin_y + r * step_y;
                    let mut has_pixel = false;
                    for ly in 0..fh {
                        for lx in 0..fw {
                            let px = ox + lx;
                            let py = oy + ly;
                            if px < src.width() && py < src.height() && src.get_pixel(px, py)[3] > 0 {
                                has_pixel = true;
                                break;
                            }
                        }
                        if has_pixel {
                            break;
                        }
                    }
                    if !has_pixel {
                        self.selected_frames[idx] = false;
                    }
                }
            }
        }
    }

    pub fn auto_detect_grid(&mut self) {
        let src = match &self.source_rgba {
            Some(s) => s,
            None => return,
        };
        let w = src.width();
        let h = src.height();
        if w == 0 || h == 0 {
            return;
        }

        let mut col_has = vec![false; w as usize];
        let mut row_has = vec![false; h as usize];
        for y in 0..h {
            for x in 0..w {
                if src.get_pixel(x, y)[3] > 10 {
                    col_has[x as usize] = true;
                    row_has[y as usize] = true;
                }
            }
        }

        let extract_spans = |has: &[bool]| {
            let mut spans = Vec::new();
            let mut in_span = false;
            let mut start = 0;
            for (i, &v) in has.iter().enumerate() {
                if v && !in_span {
                    in_span = true;
                    start = i;
                } else if !v && in_span {
                    in_span = false;
                    spans.push((start as u32, (i - 1) as u32));
                }
            }
            if in_span {
                spans.push((start as u32, (has.len() - 1) as u32));
            }
            spans
        };

        let x_spans = extract_spans(&col_has);
        let y_spans = extract_spans(&row_has);

        let solve_axis = |spans: &[(u32, u32)], dim: u32| -> (u32, u32, u32) {
            if spans.is_empty() {
                return (dim.clamp(1, 32), 0, 0);
            }
            let max_span_len = spans.iter().map(|&(s, e)| e - s + 1).max().unwrap_or(1);

            if spans.len() == 1 {
                for sz in [dim, 128, 96, 80, 64, 48, 32, 24, 16] {
                    if sz >= max_span_len && sz <= dim && dim.is_multiple_of(sz) {
                        return (sz, 0, 0);
                    }
                }
                return (dim, 0, 0);
            }

            let centers: Vec<f64> = spans.iter().map(|&(s, e)| (s + e) as f64 / 2.0).collect();
            let mut deltas: Vec<f64> = centers.windows(2).map(|w| (w[1] - w[0]).abs()).collect();
            deltas.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            let median_delta = (deltas[deltas.len() / 2].round() as u32).max(1);

            if median_delta >= max_span_len && median_delta > 0 {
                if dim.is_multiple_of(median_delta) {
                    let fits = spans.iter().all(|&(s, e)| {
                        let k = s / median_delta;
                        e < (k + 1) * median_delta
                    });
                    if fits {
                        return (median_delta, 0, 0);
                    }
                }

                let first_s = spans.first().map(|&(s, _)| s).unwrap_or(0);
                for m in (0..=first_s).rev() {
                    if (dim.saturating_sub(m)) % median_delta == 0 || (dim.saturating_sub(2 * m)).is_multiple_of(median_delta) {
                        let fits = spans.iter().all(|&(s, e)| {
                            if s < m { return false; }
                            let k = (s - m) / median_delta;
                            e < m + (k + 1) * median_delta
                        });
                        if fits {
                            return (median_delta, m, 0);
                        }
                    }
                }

                for candidate_cell in [median_delta, median_delta.next_power_of_two()] {
                    if candidate_cell > 0 && candidate_cell >= max_span_len && candidate_cell <= dim && dim.is_multiple_of(candidate_cell) {
                        return (candidate_cell, 0, 0);
                    }
                }
            }

            for sz in [128, 96, 80, 64, 48, 32, 24, 16] {
                if sz >= max_span_len && dim.is_multiple_of(sz) {
                    return (sz, 0, 0);
                }
            }
            (dim, 0, 0)
        };

        let (fw, mx, sx) = solve_axis(&x_spans, w);
        let (fh, my, sy) = solve_axis(&y_spans, h);

        self.margin_x = mx;
        self.margin_y = my;
        self.spacing_x = sx;
        self.spacing_y = sy;
        self.frame_w = fw.min(w).max(1);
        self.frame_h = fh.min(h).max(1);
        let step_x = self.frame_w.saturating_add(self.spacing_x).max(1);
        self.target_columns = (w.saturating_sub(self.margin_x) / step_x).max(1);

        self.selected_frames.clear();
        self.sync_selected_frames();
    }

    pub fn show(
        &mut self,
        ctx: &Context,
        i18n: &I18n,
        bg: (BackgroundMode, [u8; 4]),
    ) -> Option<Project> {
        if !self.open || self.source_rgba.is_none() {
            return None;
        }
        let mut imported_project = None;
        let mut window_open = self.open;
        let mut close_requested = false;

        let (src_w, src_h) = self
            .source_rgba
            .as_ref()
            .map(|i| i.dimensions())
            .unwrap_or((0, 0));

        self.sync_selected_frames();

        Window::new(i18n.tr("modal.slicer.title"))
            .open(&mut window_open)
            .collapsible(false)
            .resizable(false)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.viewport_rect().center())
            .constrain(true)
            .show(ctx, |ui| {
                ui.set_min_width(520.0);
                ui.horizontal(|ui| {
                    ui.label(i18n.tr("modal.slicer.source_size"));
                    ui.strong(format!("{}×{} px", src_w, src_h));
                });

                egui::Grid::new("sheet_slicer_grid")
                    .num_columns(2)
                    .spacing([12.0, 6.0])
                    .show(ui, |ui| {
                        ui.label(i18n.tr("modal.slicer.frame_w"));
                        ui.add(egui::DragValue::new(&mut self.frame_w).range(1..=src_w.max(1)));
                        ui.end_row();

                        ui.label(i18n.tr("modal.slicer.frame_h"));
                        ui.add(egui::DragValue::new(&mut self.frame_h).range(1..=src_h.max(1)));
                        ui.end_row();

                        ui.label(i18n.tr("modal.slicer.margin_x"));
                        ui.add(egui::DragValue::new(&mut self.margin_x).range(0..=512));
                        ui.end_row();

                        ui.label(i18n.tr("modal.slicer.margin_y"));
                        ui.add(egui::DragValue::new(&mut self.margin_y).range(0..=512));
                        ui.end_row();

                        ui.label(i18n.tr("modal.slicer.spacing_x"));
                        ui.add(egui::DragValue::new(&mut self.spacing_x).range(0..=512));
                        ui.end_row();

                        ui.label(i18n.tr("modal.slicer.spacing_y"));
                        ui.add(egui::DragValue::new(&mut self.spacing_y).range(0..=512));
                        ui.end_row();

                        ui.label(i18n.tr("modal.slicer.out_cols"));
                        ui.add(egui::DragValue::new(&mut self.target_columns).range(1..=128));
                        ui.end_row();
                    });

                const MAX_SLICER_CELLS: usize = 4096;
                let (det_cols, det_rows) = self.count_detected_frames();
                let total_det = det_cols.saturating_mul(det_rows);
                let too_many_cells = (total_det as usize) > MAX_SLICER_CELLS;
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label(i18n.tr("modal.slicer.detected"));
                    ui.strong(format!("{} ({}×{})", total_det, det_cols, det_rows));
                });
                if too_many_cells {
                    ui.colored_label(
                        Color32::from_rgb(255, 95, 95),
                        format!("⚠ {} > {}", total_det, MAX_SLICER_CELLS),
                    );
                }

                ui.horizontal(|ui| {
                    if ui.button(format!("{FA_SLIDERS} {}", i18n.tr("modal.slicer.auto_detect"))).clicked() {
                        self.auto_detect_grid();
                    }
                    if ui.button(format!("{FA_CHECK} {}", i18n.tr("modal.slicer.select_all"))).clicked() {
                        self.selected_frames.fill(true);
                    }
                    if ui.button(format!("{FA_CLOSE} {}", i18n.tr("modal.slicer.deselect_all"))).clicked() {
                        self.selected_frames.fill(false);
                    }
                });

                let selected_count = if too_many_cells {
                    0
                } else {
                    self.selected_frames.iter().filter(|&&v| v).count()
                };
                ui.horizontal(|ui| {
                    ui.label(i18n.tr("modal.slicer.selected_count"));
                    ui.strong(format!("{} / {}", selected_count, total_det));
                });

                // Preview with interactive selection & zoom
                if let Some(src) = &self.source_rgba {
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(i18n.tr("modal.slicer.preview")).strong());
                        ui.add_space(8.0);
                        if ui.selectable_label(self.preview_zoom <= 0.0, i18n.tr("viewport.zoom.fit")).clicked() {
                            self.preview_zoom = 0.0;
                        }
                        if ui.selectable_label(self.preview_zoom == 1.0, "100%").clicked() {
                            self.preview_zoom = 1.0;
                        }
                        if ui.selectable_label(self.preview_zoom == 2.0, "200%").clicked() {
                            self.preview_zoom = 2.0;
                        }
                        if ui.selectable_label(self.preview_zoom == 3.0, "300%").clicked() {
                            self.preview_zoom = 3.0;
                        }
                        if ui.selectable_label(self.preview_zoom == 4.0, "400%").clicked() {
                            self.preview_zoom = 4.0;
                        }
                        if ui.small_button(FA_MINUS).on_hover_text(i18n.tr("menu.view.zoom_out")).clicked() {
                            if self.preview_zoom <= 1.0 {
                                self.preview_zoom = 0.0;
                            } else {
                                self.preview_zoom = (self.preview_zoom - 1.0).max(1.0);
                            }
                        }
                        if ui.small_button(FA_PLUS).on_hover_text(i18n.tr("menu.view.zoom_in")).clicked() {
                            if self.preview_zoom <= 0.0 {
                                self.preview_zoom = 2.0;
                            } else {
                                self.preview_zoom = (self.preview_zoom + 1.0).min(8.0);
                            }
                        }
                    });

                    let tex = self.preview_texture.get_or_insert_with(|| {
                        ctx.load_texture(
                            "slicer_preview_sheet",
                            egui::ColorImage::from_rgba_unmultiplied(
                                [src.width() as usize, src.height() as usize],
                                src.as_raw(),
                            ),
                            egui::TextureOptions::NEAREST,
                        )
                    });

                    let view_w = 500.0;
                    let view_h = 240.0;

                    egui::ScrollArea::both()
                        .id_salt("slicer_preview_scroll_area")
                        .max_width(view_w)
                        .max_height(view_h)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            let (pw, ph) = if self.preview_zoom <= 0.0 {
                                let max_w = view_w - 14.0;
                                let max_h = view_h - 14.0;
                                let sheet_aspect = src.width() as f32 / (src.height() as f32).max(1.0);
                                if sheet_aspect > (max_w / max_h) {
                                    (max_w, max_w / sheet_aspect)
                                } else {
                                    (max_h * sheet_aspect, max_h)
                                }
                            } else {
                                (src.width() as f32 * self.preview_zoom, src.height() as f32 * self.preview_zoom)
                            };

                            let (rect, response) = ui.allocate_exact_size(egui::vec2(pw, ph), egui::Sense::click());
                            let painter = ui.painter_at(rect);

                            // Background matching active viewport mode
                            draw_preview_background(&painter, rect, bg.0, bg.1, 10.0);

                            // Sheet texture
                            painter.image(
                                tex.id(),
                                rect,
                                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                                Color32::WHITE,
                            );

                            let scale_x = rect.width() / src.width() as f32;
                            let scale_y = rect.height() / src.height() as f32;

                            let fw = self.frame_w.max(1);
                            let fh = self.frame_h.max(1);
                            let step_x = fw.saturating_add(self.spacing_x).max(1);
                            let step_y = fh.saturating_add(self.spacing_y).max(1);

                            let mut clicked_idx = None;
                            let click_pos = if response.clicked() {
                                response.interact_pointer_pos()
                            } else {
                                None
                            };

                            if !too_many_cells && total_det > 0 {
                                for idx in 0..(total_det as usize) {
                                    let r = (idx as u32) / det_cols.max(1);
                                    let c = (idx as u32) % det_cols.max(1);
                                    let ox = self.margin_x + c * step_x;
                                    let oy = self.margin_y + r * step_y;

                                    let cell_rect = egui::Rect::from_min_size(
                                        egui::pos2(rect.min.x + ox as f32 * scale_x, rect.min.y + oy as f32 * scale_y),
                                        egui::vec2(fw as f32 * scale_x, fh as f32 * scale_y),
                                    );

                                    if let Some(cp) = click_pos {
                                        if cell_rect.contains(cp) {
                                            clicked_idx = Some(idx);
                                        }
                                    }

                                    let is_selected = self.selected_frames.get(idx).copied().unwrap_or(true);
                                    if is_selected {
                                        painter.rect_stroke(
                                            cell_rect,
                                            0.0,
                                            egui::Stroke::new(1.5, Color32::from_rgb(0, 230, 120)),
                                            egui::StrokeKind::Inside,
                                        );
                                        painter.rect_filled(
                                            cell_rect,
                                            0.0,
                                            Color32::from_rgba_unmultiplied(0, 230, 120, 25),
                                        );
                                    } else {
                                        painter.rect_filled(cell_rect, 0.0, Color32::from_black_alpha(170));
                                        painter.rect_stroke(
                                            cell_rect,
                                            0.0,
                                            egui::Stroke::new(1.0, Color32::from_rgba_unmultiplied(220, 60, 60, 140)),
                                            egui::StrokeKind::Inside,
                                        );
                                    }
                                }
                            }

                            if let Some(idx) = clicked_idx {
                                if let Some(val) = self.selected_frames.get_mut(idx) {
                                    *val = !*val;
                                }
                            }
                        });
                }

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let can_import = selected_count > 0 && total_det > 0 && !too_many_cells;
                    if ui
                        .add_enabled(
                            can_import,
                            egui::Button::new(format!("{FA_IMPORT} {}", i18n.tr("modal.slicer.import"))),
                        )
                        .clicked()
                    {
                        if let Some(src) = &self.source_rgba {
                            imported_project = Some(Project::from_sliced_sheet_selected(
                                self.sheet_name.clone(),
                                src,
                                self.frame_w,
                                self.frame_h,
                                self.margin_x,
                                self.margin_y,
                                self.spacing_x,
                                self.spacing_y,
                                self.target_columns,
                                Some(&self.selected_frames),
                            ));
                        }
                        close_requested = true;
                    }
                    if ui.button(format!("{FA_CLOSE} {}", i18n.tr("modal.new_project.cancel"))).clicked() {
                        close_requested = true;
                    }
                });
            });

        self.open = window_open && !close_requested;
        if !self.open {
            self.source_rgba = None;
            self.preview_texture = None;
        }
        imported_project
    }
}

pub struct ExportScaledPngModalState {
    pub open: bool,
    pub scale_factor: u32,
    pub extrude_px: u32,
}

impl Default for ExportScaledPngModalState {
    fn default() -> Self {
        Self {
            open: false,
            scale_factor: 2,
            extrude_px: 0,
        }
    }
}

impl ExportScaledPngModalState {
    pub fn show(
        &mut self,
        ctx: &Context,
        i18n: &I18n,
        project: &Project,
    ) -> Option<(u32, u32)> {
        if !self.open {
            return None;
        }
        let mut triggered = None;
        let mut window_open = self.open;
        let mut close_requested = false;

        Window::new(i18n.tr("modal.export_png.title"))
            .open(&mut window_open)
            .collapsible(false)
            .resizable(false)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.viewport_rect().center())
            .constrain(true)
            .show(ctx, |ui| {
                ui.set_min_width(320.0);
                ui.horizontal(|ui| {
                    ui.label(i18n.tr("modal.export_png.scale"));
                    for s in [1_u32, 2, 4, 8] {
                        if ui
                            .selectable_label(self.scale_factor == s, format!("{}x", s))
                            .clicked()
                        {
                            self.scale_factor = s;
                        }
                    }
                });

                ui.horizontal(|ui| {
                    ui.label(i18n.tr("modal.export_png.extrude"));
                    for p in [0_u32, 1, 2] {
                        if ui
                            .selectable_label(self.extrude_px == p, format!("{}px", p))
                            .clicked()
                        {
                            self.extrude_px = p;
                        }
                    }
                });

                let cell_w =
                    project.metadata.frame_width * self.scale_factor + self.extrude_px * 2;
                let cell_h =
                    project.metadata.frame_height * self.scale_factor + self.extrude_px * 2;
                let out_w = cell_w * project.metadata.columns.max(1);
                let out_h = cell_h * project.metadata.rows.max(1);

                ui.separator();
                ui.horizontal(|ui| {
                    ui.label(i18n.tr("modal.export_png.output_size"));
                    ui.strong(format!("{}×{} px", out_w, out_h));
                });

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(6.0);
                ui.vertical_centered(|ui| {
                    ui.horizontal(|ui| {
                        let btn_w = 120.0;
                        let gap = 12.0;
                        let total_w = btn_w * 2.0 + gap;
                        let pad = ((ui.available_width() - total_w) * 0.5).max(0.0);
                        ui.add_space(pad);
                        if ui
                            .add_sized(
                                [btn_w, 28.0],
                                egui::Button::new(
                                    RichText::new(format!("{FA_EXPORT} {}", i18n.tr("modal.export_png.export")))
                                        .strong(),
                                ),
                            )
                            .clicked()
                        {
                            triggered = Some((self.scale_factor, self.extrude_px));
                            close_requested = true;
                        }
                        ui.add_space(gap);
                        if ui
                            .add_sized(
                                [btn_w, 28.0],
                                egui::Button::new(
                                    RichText::new(format!("{FA_CLOSE} {}", i18n.tr("modal.new_project.cancel")))
                                        .strong(),
                                ),
                            )
                            .clicked()
                        {
                            close_requested = true;
                        }
                    });
                });
            });

        self.open = window_open && !close_requested;
        triggered
    }
}

pub struct ExportGifModalState {
    pub open: bool,
    pub scale_factor: u32,
    pub tag_index: Option<usize>,
}

impl Default for ExportGifModalState {
    fn default() -> Self {
        Self {
            open: false,
            scale_factor: 2,
            tag_index: None,
        }
    }
}

impl ExportGifModalState {
    pub fn show(
        &mut self,
        ctx: &Context,
        i18n: &I18n,
        project: &Project,
    ) -> Option<(u32, usize, usize)> {
        if !self.open {
            return None;
        }
        let mut triggered = None;
        let mut window_open = self.open;
        let mut close_requested = false;

        if let Some(idx) = self.tag_index {
            if idx >= project.metadata.tags.len() {
                self.tag_index = None;
            }
        }

        Window::new(i18n.tr("modal.export_gif.title"))
            .open(&mut window_open)
            .collapsible(false)
            .resizable(false)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.viewport_rect().center())
            .constrain(true)
            .show(ctx, |ui| {
                ui.set_min_width(320.0);
                ui.horizontal(|ui| {
                    ui.label(i18n.tr("modal.export_gif.scale"));
                    for s in [1_u32, 2, 4, 8] {
                        if ui
                            .selectable_label(self.scale_factor == s, format!("{}x", s))
                            .clicked()
                        {
                            self.scale_factor = s;
                        }
                    }
                });

                ui.horizontal(|ui| {
                    ui.label(i18n.tr("modal.export_gif.range"));
                    let selected_label = match self.tag_index {
                        Some(idx) => project
                            .metadata
                            .tags
                            .get(idx)
                            .map(|t| format!("{} ({}-{})", t.name, t.start_frame + 1, t.end_frame + 1))
                            .unwrap_or_else(|| i18n.tr("panel.preview.all_frames").to_string()),
                        None => i18n.tr("panel.preview.all_frames").to_string(),
                    };
                    egui::ComboBox::from_id_salt("gif_export_tag_combo")
                        .selected_text(selected_label)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut self.tag_index,
                                None,
                                i18n.tr("panel.preview.all_frames"),
                            );
                            for (idx, tag) in project.metadata.tags.iter().enumerate() {
                                ui.selectable_value(
                                    &mut self.tag_index,
                                    Some(idx),
                                    format!("{} ({}-{})", tag.name, tag.start_frame + 1, tag.end_frame + 1),
                                );
                            }
                        });
                });

                ui.horizontal(|ui| {
                    ui.label(i18n.tr("modal.export_gif.fps"));
                    ui.strong(format!("{} FPS", project.metadata.fps));
                });

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(6.0);
                ui.vertical_centered(|ui| {
                    ui.horizontal(|ui| {
                        let btn_w = 120.0;
                        let gap = 12.0;
                        let total_w = btn_w * 2.0 + gap;
                        let pad = ((ui.available_width() - total_w) * 0.5).max(0.0);
                        ui.add_space(pad);
                        if ui
                            .add_sized(
                                [btn_w, 28.0],
                                egui::Button::new(
                                    RichText::new(format!("{FA_PLAY} {}", i18n.tr("modal.export_gif.export")))
                                        .strong(),
                                ),
                            )
                            .clicked()
                        {
                            let max_idx =
                                (project.metadata.frame_count.max(1) as usize).saturating_sub(1);
                            let (start_f, end_f) = match self
                                .tag_index
                                .and_then(|idx| project.metadata.tags.get(idx))
                            {
                                Some(t) => (
                                    t.start_frame.min(max_idx),
                                    t.end_frame.min(max_idx).max(t.start_frame.min(max_idx)),
                                ),
                                None => (0, max_idx),
                            };
                            triggered = Some((self.scale_factor, start_f, end_f));
                            close_requested = true;
                        }
                        ui.add_space(gap);
                        if ui
                            .add_sized(
                                [btn_w, 28.0],
                                egui::Button::new(
                                    RichText::new(format!("{FA_CLOSE} {}", i18n.tr("modal.new_project.cancel")))
                                        .strong(),
                                ),
                            )
                            .clicked()
                        {
                            close_requested = true;
                        }
                    });
                });
            });

        self.open = window_open && !close_requested;
        triggered
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExportWebmAction {
    pub scale: u32,
    pub start_frame: usize,
    pub end_frame: usize,
    pub bg_rgb: [u8; 3],
    pub quality: crate::io::webm::WebmQuality,
    pub loops: u32,
}

pub struct ExportWebmModalState {
    pub open: bool,
    pub scale_factor: u32,
    pub tag_index: Option<usize>,
    pub quality: crate::io::webm::WebmQuality,
    pub loops: u32,
    pub bg_rgb: [u8; 3],
}

impl Default for ExportWebmModalState {
    fn default() -> Self {
        Self {
            open: false,
            scale_factor: 4,
            tag_index: None,
            quality: crate::io::webm::WebmQuality::High,
            loops: 1,
            bg_rgb: [32, 32, 38],
        }
    }
}

impl ExportWebmModalState {
    pub fn show(
        &mut self,
        ctx: &Context,
        i18n: &I18n,
        project: &Project,
    ) -> Option<ExportWebmAction> {
        if !self.open {
            return None;
        }
        let mut triggered = None;
        let mut window_open = self.open;
        let mut close_requested = false;

        if let Some(idx) = self.tag_index {
            if idx >= project.metadata.tags.len() {
                self.tag_index = None;
            }
        }

        let max_idx = (project.metadata.frame_count.max(1) as usize).saturating_sub(1);
        let (start_f, end_f) = match self
            .tag_index
            .and_then(|idx| project.metadata.tags.get(idx))
        {
            Some(t) => (
                t.start_frame.min(max_idx),
                t.end_frame.min(max_idx).max(t.start_frame.min(max_idx)),
            ),
            None => (0, max_idx),
        };

        Window::new(i18n.tr("modal.export_webm.title"))
            .open(&mut window_open)
            .collapsible(false)
            .resizable(false)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.viewport_rect().center())
            .constrain(true)
            .show(ctx, |ui| {
                ui.set_min_width(340.0);
                egui::Grid::new("export_webm_grid")
                    .num_columns(2)
                    .min_col_width(0.0)
                    .spacing([10.0, 6.0])
                    .show(ui, |ui| {
                        ui.label(i18n.tr("modal.export_gif.scale"));
                        ui.horizontal(|ui| {
                            for s in [1_u32, 2, 4, 8] {
                                if ui
                                    .selectable_label(self.scale_factor == s, format!("{s}x"))
                                    .clicked()
                                {
                                    self.scale_factor = s;
                                }
                            }
                        });
                        ui.end_row();

                        ui.label(i18n.tr("modal.export_gif.range"));
                        let selected_label = match self.tag_index {
                            Some(idx) => project
                                .metadata
                                .tags
                                .get(idx)
                                .map(|t| {
                                    format!("{} ({}-{})", t.name, t.start_frame + 1, t.end_frame + 1)
                                })
                                .unwrap_or_else(|| i18n.tr("panel.preview.all_frames").to_string()),
                            None => i18n.tr("panel.preview.all_frames").to_string(),
                        };
                        egui::ComboBox::from_id_salt("webm_export_tag_combo")
                            .selected_text(selected_label)
                            .show_ui(ui, |ui| {
                                ui.selectable_value(
                                    &mut self.tag_index,
                                    None,
                                    i18n.tr("panel.preview.all_frames"),
                                );
                                for (idx, tag) in project.metadata.tags.iter().enumerate() {
                                    ui.selectable_value(
                                        &mut self.tag_index,
                                        Some(idx),
                                        format!(
                                            "{} ({}-{})",
                                            tag.name,
                                            tag.start_frame + 1,
                                            tag.end_frame + 1
                                        ),
                                    );
                                }
                            });
                        ui.end_row();

                        ui.label(i18n.tr("modal.export_webm.quality"));
                        ui.horizontal(|ui| {
                            for (q, key) in [
                                (crate::io::webm::WebmQuality::High, "modal.export_webm.quality_high"),
                                (crate::io::webm::WebmQuality::Medium, "modal.export_webm.quality_medium"),
                                (crate::io::webm::WebmQuality::Small, "modal.export_webm.quality_small"),
                            ] {
                                if ui.selectable_label(self.quality == q, i18n.tr(key)).clicked() {
                                    self.quality = q;
                                }
                            }
                        });
                        ui.end_row();

                        ui.label(i18n.tr("modal.export_webm.loops"));
                        ui.add(egui::DragValue::new(&mut self.loops).range(1..=10));
                        ui.end_row();

                        ui.label(i18n.tr("modal.export_webm.background"));
                        ui.color_edit_button_srgb(&mut self.bg_rgb);
                        ui.end_row();
                    });

                ui.add_space(4.0);
                let out_w = project.metadata.frame_width.max(1) * self.scale_factor;
                let out_h = project.metadata.frame_height.max(1) * self.scale_factor;
                let fps = project.metadata.fps.max(1) as f32;
                let total_holds: u32 = (start_f..=end_f)
                    .map(|idx| {
                        project
                            .metadata
                            .frames
                            .get(idx)
                            .map(|f| f.hold_multiplier.max(1))
                            .unwrap_or(1)
                    })
                    .sum();
                let dur_sec = (total_holds as f32 * self.loops.max(1) as f32) / fps;
                ui.horizontal(|ui| {
                    ui.small(format!("{out_w}×{out_h} px  •  {} FPS", project.metadata.fps));
                    ui.separator();
                    ui.small(format!("{}: {dur_sec:.2}s", i18n.tr("modal.export_webm.duration")));
                });

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(6.0);
                ui.vertical_centered(|ui| {
                    ui.horizontal(|ui| {
                        let btn_w = 120.0;
                        let gap = 12.0;
                        let total_w = btn_w * 2.0 + gap;
                        let pad = ((ui.available_width() - total_w) * 0.5).max(0.0);
                        ui.add_space(pad);
                        if ui
                            .add_sized(
                                [btn_w, 28.0],
                                egui::Button::new(
                                    RichText::new(format!(
                                        "{FA_PLAY} {}",
                                        i18n.tr("modal.export_webm.export_btn")
                                    ))
                                    .strong(),
                                ),
                            )
                            .clicked()
                        {
                            triggered = Some(ExportWebmAction {
                                scale: self.scale_factor,
                                start_frame: start_f,
                                end_frame: end_f,
                                bg_rgb: self.bg_rgb,
                                quality: self.quality,
                                loops: self.loops,
                            });
                            close_requested = true;
                        }
                        ui.add_space(gap);
                        if ui
                            .add_sized(
                                [btn_w, 28.0],
                                egui::Button::new(
                                    RichText::new(format!(
                                        "{FA_CLOSE} {}",
                                        i18n.tr("modal.new_project.cancel")
                                    ))
                                    .strong(),
                                ),
                            )
                            .clicked()
                        {
                            close_requested = true;
                        }
                    });
                });
            });

        self.open = window_open && !close_requested;
        triggered
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExportPackedAtlasAction {
    pub settings: PackerSettings,
}

pub struct ExportPackedAtlasModalState {
    pub open: bool,
    pub settings: PackerSettings,
    pub estimated_dims: (u32, u32),
    pub estimated_efficiency: f32,
    pub estimated_dedup: usize,
    pub estimated_skipped: usize,
}

impl Default for ExportPackedAtlasModalState {
    fn default() -> Self {
        Self {
            open: false,
            settings: PackerSettings::default(),
            estimated_dims: (0, 0),
            estimated_efficiency: 0.0,
            estimated_dedup: 0,
            estimated_skipped: 0,
        }
    }
}

impl ExportPackedAtlasModalState {
    pub fn open_for(&mut self, project: &Project) {
        self.open = true;
        if let Ok(res) = pack_project_atlas(project, &self.settings) {
            self.estimated_dims = (res.width, res.height);
            self.estimated_efficiency = res.efficiency;
            self.estimated_dedup = res.deduplicated_count;
            self.estimated_skipped = res.skipped_empty_count;
        }
    }

    pub fn show(
        &mut self,
        ctx: &Context,
        i18n: &I18n,
        project: Option<&Project>,
    ) -> Option<ExportPackedAtlasAction> {
        if !self.open {
            return None;
        }
        let mut triggered = None;
        let mut window_open = self.open;
        let mut close_requested = false;

        Window::new(i18n.tr("modal.pack_atlas.title"))
            .open(&mut window_open)
            .collapsible(false)
            .resizable(false)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.viewport_rect().center())
            .constrain(true)
            .show(ctx, |ui| {
                ui.set_min_width(340.0);
                ui.label(i18n.tr("modal.pack_atlas.prompt"));
                ui.add_space(8.0);

                let mut settings_changed = false;

                ui.horizontal(|ui| {
                    ui.label(i18n.tr("modal.pack_atlas.padding"));
                    if ui.add(egui::Slider::new(&mut self.settings.padding, 0..=8).suffix(" px")).changed() {
                        settings_changed = true;
                    }
                });

                if ui.checkbox(&mut self.settings.trim, i18n.tr("modal.pack_atlas.trim")).changed() {
                    settings_changed = true;
                }

                if ui.checkbox(&mut self.settings.power_of_two, i18n.tr("modal.pack_atlas.power_of_two")).changed() {
                    settings_changed = true;
                }

                if ui.checkbox(&mut self.settings.deduplicate_frames, i18n.tr("modal.pack_atlas.deduplicate")).changed() {
                    settings_changed = true;
                }

                if ui.checkbox(&mut self.settings.skip_empty_frames, i18n.tr("modal.pack_atlas.skip_empty")).changed() {
                    settings_changed = true;
                }

                ui.horizontal(|ui| {
                    ui.label(i18n.tr("modal.pack_atlas.scale"));
                    for &s in &[1, 2, 4] {
                        if ui.selectable_value(&mut self.settings.scale, s, format!("{}x", s)).changed() {
                            settings_changed = true;
                        }
                    }
                });

                if settings_changed {
                    if let Some(p) = project {
                        if let Ok(res) = pack_project_atlas(p, &self.settings) {
                            self.estimated_dims = (res.width, res.height);
                            self.estimated_efficiency = res.efficiency;
                            self.estimated_dedup = res.deduplicated_count;
                            self.estimated_skipped = res.skipped_empty_count;
                        }
                    }
                }

                ui.add_space(6.0);
                egui::Frame::canvas(ui.style())
                    .fill(ui.visuals().extreme_bg_color)
                    .corner_radius(4.0)
                    .inner_margin(egui::Margin::same(6))
                    .show(ui, |ui| {
                        ui.small(format!(
                            "{} {}×{} px  •  {} {:.1}%  (-{} dup / -{} empty)",
                            i18n.tr("modal.pack_atlas.sheet_size"),
                            self.estimated_dims.0,
                            self.estimated_dims.1,
                            i18n.tr("modal.pack_atlas.efficiency"),
                            self.estimated_efficiency,
                            self.estimated_dedup,
                            self.estimated_skipped
                        ));
                    });

                ui.add_space(10.0);
                let btn_w = (ui.available_width() - 8.0) * 0.5;
                ui.horizontal(|ui| {
                    if ui
                        .add_sized(
                            [btn_w, 28.0],
                            egui::Button::new(
                                RichText::new(format!("{FA_EXPORT} {}", i18n.tr("modal.pack_atlas.export_btn"))).strong(),
                            ),
                        )
                        .clicked()
                    {
                        triggered = Some(ExportPackedAtlasAction {
                            settings: self.settings,
                        });
                        close_requested = true;
                    }

                    if ui
                        .add_sized(
                            [btn_w, 28.0],
                            egui::Button::new(
                                RichText::new(format!("{FA_CLOSE} {}", i18n.tr("modal.modify_sel.cancel"))).strong(),
                            ),
                        )
                        .clicked()
                    {
                        close_requested = true;
                    }
                });
            });

        self.open = window_open && !close_requested;
        triggered
    }
}

pub struct BatchExportModalState {
    pub open: bool,
    pub config: BatchExportConfig,
    pub include_nine_slice: bool,
    pub nine_slice_margins: (u32, u32, u32, u32),
}

impl Default for BatchExportModalState {
    fn default() -> Self {
        Self {
            open: false,
            config: BatchExportConfig::default(),
            include_nine_slice: false,
            nine_slice_margins: (4, 4, 4, 4),
        }
    }
}

impl BatchExportModalState {
    pub fn open_for(&mut self, ns: &crate::model::proc_anim::NineSliceConfig) {
        self.open = true;
        self.nine_slice_margins = (ns.left, ns.right, ns.top, ns.bottom);
    }

    pub fn show(&mut self, ctx: &Context, i18n: &I18n) -> Option<BatchExportConfig> {
        if !self.open {
            return None;
        }
        let mut triggered = None;
        let mut window_open = self.open;
        let mut close_requested = false;
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.open = false;
            return None;
        }

        Window::new(i18n.tr("modal.batch_export.title"))
            .open(&mut window_open)
            .collapsible(false)
            .resizable(false)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.viewport_rect().center())
            .constrain(true)
            .show(ctx, |ui| {
                ui.set_min_width(330.0);
                ui.checkbox(
                    &mut self.config.export_per_tag,
                    i18n.tr("modal.batch_export.per_tag"),
                );
                ui.checkbox(
                    &mut self.config.export_per_layer,
                    i18n.tr("modal.batch_export.per_layer"),
                );
                ui.add_enabled(
                    self.config.export_per_layer,
                    egui::Checkbox::new(
                        &mut self.config.include_hidden_layers,
                        i18n.tr("modal.batch_export.include_hidden"),
                    ),
                );
                ui.checkbox(
                    &mut self.config.export_per_slice,
                    i18n.tr("modal.batch_export.per_slice"),
                );
                if self.config.export_per_slice {
                    ui.indent("batch_export_nine_slice_indent", |ui| {
                        ui.checkbox(
                            &mut self.include_nine_slice,
                            i18n.tr("modal.batch_export.include_nine_slice"),
                        );
                        if self.include_nine_slice {
                            ui.horizontal(|ui| {
                                ui.label("L:");
                                ui.add(egui::DragValue::new(&mut self.nine_slice_margins.0).range(0..=512));
                                ui.label("R:");
                                ui.add(egui::DragValue::new(&mut self.nine_slice_margins.1).range(0..=512));
                                ui.label("T:");
                                ui.add(egui::DragValue::new(&mut self.nine_slice_margins.2).range(0..=512));
                                ui.label("B:");
                                ui.add(egui::DragValue::new(&mut self.nine_slice_margins.3).range(0..=512));
                            });
                        }
                    });
                }
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(i18n.tr("modal.pack_atlas.scale"));
                    for &s in &[1u32, 2, 4] {
                        ui.selectable_value(&mut self.config.scale, s, format!("{s}x"));
                    }
                });
                ui.add_space(10.0);
                let btn_w = (ui.available_width() - 8.0) * 0.5;
                let any_enabled = self.config.export_per_tag
                    || self.config.export_per_layer
                    || self.config.export_per_slice;
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled_ui(any_enabled, |ui| {
                            ui.add_sized(
                                [btn_w, 28.0],
                                egui::Button::new(
                                    RichText::new(format!(
                                        "{FA_EXPORT} {}",
                                        i18n.tr("modal.batch_export.export_btn")
                                    ))
                                    .strong(),
                                ),
                            )
                        })
                        .inner
                        .clicked()
                    {
                        triggered = Some(self.config.clone());
                        close_requested = true;
                    }
                    if ui
                        .add_sized(
                            [btn_w, 28.0],
                            egui::Button::new(
                                RichText::new(format!("{FA_CLOSE} {}", i18n.tr("modal.modify_sel.cancel")))
                                    .strong(),
                            ),
                        )
                        .clicked()
                    {
                        close_requested = true;
                    }
                });
            });

        self.open = window_open && !close_requested;
        triggered
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplaceColorAction {
    pub from_color: [u8; 4],
    pub to_color: [u8; 4],
    pub all_frames: bool,
    pub in_selection_only: bool,
    pub tolerance: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReplaceColorPickTarget {
    From,
    To,
}

pub struct ReplaceColorModalState {
    pub open: bool,
    pub from_color: [u8; 4],
    pub to_color: [u8; 4],
    pub all_frames: bool,
    pub in_selection_only: bool,
    pub has_selection: bool,
    pub tolerance: u8,
    pub preview: bool,
    pub picking: Option<ReplaceColorPickTarget>,
}

impl Default for ReplaceColorModalState {
    fn default() -> Self {
        Self {
            open: false,
            from_color: [0, 0, 0, 255],
            to_color: [255, 255, 255, 255],
            all_frames: false,
            in_selection_only: false,
            has_selection: false,
            tolerance: 0,
            preview: true,
            picking: None,
        }
    }
}

impl ReplaceColorModalState {
    pub fn open_with(&mut self, primary: [u8; 4], secondary: [u8; 4], has_selection: bool) {
        self.open = true;
        self.from_color = primary;
        self.to_color = secondary;
        self.has_selection = has_selection;
        self.in_selection_only = has_selection;
        self.tolerance = 0;
        self.preview = true;
        self.picking = None;
    }

    pub fn show(
        &mut self,
        ctx: &Context,
        i18n: &I18n,
        current_primary: [u8; 4],
        current_secondary: [u8; 4],
        mut settings: Option<&mut AppSettings>,
        palette: Option<&[[u8; 4]]>,
    ) -> Option<ReplaceColorAction> {
        if !self.open {
            return None;
        }

        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.picking = None;
        }

        let mut triggered = None;
        let mut window_open = self.open;
        let mut close_requested = false;

        Window::new(i18n.tr("modal.replace_color.title"))
            .open(&mut window_open)
            .collapsible(false)
            .resizable(false)
            .default_width(340.0)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.viewport_rect().center())
            .constrain(true)
            .show(ctx, |ui| {
                ui.set_width(340.0);
                ui.label(i18n.tr("modal.replace_color.prompt"));
                ui.add_space(8.0);

                // Row: From color & quick buttons
                ui.horizontal(|ui| {
                    ui.label(i18n.tr("modal.replace_color.from"));
                    let s_opt = settings.as_deref_mut();
                    crate::ui::color_picker::modern_color_picker_button(
                        ui,
                        "replace_color_from",
                        &mut self.from_color,
                        i18n,
                        s_opt,
                    );
                    ui.monospace(crate::ui::color_picker::format_hex(self.from_color));

                    let is_picking_from = self.picking == Some(ReplaceColorPickTarget::From);
                    let eyedropper_btn = egui::Button::new(RichText::new(FA_EYEDROPPER).size(13.0))
                        .selected(is_picking_from);
                    if ui
                        .add(eyedropper_btn)
                        .on_hover_text(i18n.tr("modal.replace_color.pick_from_hint"))
                        .clicked()
                    {
                        if is_picking_from {
                            self.picking = None;
                        } else {
                            self.picking = Some(ReplaceColorPickTarget::From);
                        }
                    }

                    if ui.small_button(i18n.tr("modal.replace_color.use_fg")).clicked() {
                        self.from_color = current_primary;
                    }
                    if ui.small_button(i18n.tr("modal.replace_color.use_bg")).clicked() {
                        self.from_color = current_secondary;
                    }
                });

                // Row: Swap button
                ui.horizontal(|ui| {
                    ui.add_space(60.0);
                    if ui.small_button(format!("{FA_SWAP} {}", i18n.tr("modal.replace_color.swap"))).clicked() {
                        std::mem::swap(&mut self.from_color, &mut self.to_color);
                    }
                });

                // Row: To color & quick buttons
                ui.horizontal(|ui| {
                    ui.label(i18n.tr("modal.replace_color.to"));
                    crate::ui::color_picker::modern_color_picker_button(
                        ui,
                        "replace_color_to",
                        &mut self.to_color,
                        i18n,
                        settings,
                    );
                    ui.monospace(crate::ui::color_picker::format_hex(self.to_color));

                    let is_picking_to = self.picking == Some(ReplaceColorPickTarget::To);
                    let eyedropper_btn = egui::Button::new(RichText::new(FA_EYEDROPPER).size(13.0))
                        .selected(is_picking_to);
                    if ui
                        .add(eyedropper_btn)
                        .on_hover_text(i18n.tr("modal.replace_color.pick_to_hint"))
                        .clicked()
                    {
                        if is_picking_to {
                            self.picking = None;
                        } else {
                            self.picking = Some(ReplaceColorPickTarget::To);
                        }
                    }

                    if ui.small_button(i18n.tr("modal.replace_color.use_fg")).clicked() {
                        self.to_color = current_primary;
                    }
                    if ui.small_button(i18n.tr("modal.replace_color.use_bg")).clicked() {
                        self.to_color = current_secondary;
                    }
                });

                // Active pipette indicator banner
                if let Some(target) = self.picking {
                    ctx.set_cursor_icon(egui::CursorIcon::Crosshair);
                    ui.add_space(4.0);
                    let target_label = match target {
                        ReplaceColorPickTarget::From => i18n.tr("modal.replace_color.picking_from_active"),
                        ReplaceColorPickTarget::To => i18n.tr("modal.replace_color.picking_to_active"),
                    };
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("{FA_EYEDROPPER} {target_label}"))
                                .color(ui.visuals().warn_fg_color)
                                .small(),
                        );
                        if ui.small_button(i18n.tr("modal.replace_color.cancel_pick")).clicked() {
                            self.picking = None;
                        }
                    });
                }

                // Quick Palette Swatches strip
                if let Some(pal) = palette {
                    if !pal.is_empty() {
                        ui.add_space(6.0);
                        ui.label(RichText::new(i18n.tr("modal.replace_color.palette_quick_pick")).small().strong());
                        egui::ScrollArea::horizontal()
                            .id_salt("replace_color_pal_scroll")
                            .max_height(28.0)
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 3.0;
                                    for col in pal {
                                        let [r, g, b, a] = *col;
                                        let c32 = Color32::from_rgba_unmultiplied(r, g, b, a);
                                        let (rect, resp) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::click());
                                        ui.painter().rect_filled(rect, 2.0, c32);
                                        let is_from = *col == self.from_color;
                                        let is_to = *col == self.to_color;
                                        let border_color = if is_from || is_to {
                                            Color32::WHITE
                                        } else if resp.hovered() {
                                            ui.visuals().widgets.hovered.bg_stroke.color
                                        } else {
                                            Color32::from_black_alpha(100)
                                        };
                                        ui.painter().rect_stroke(rect, 2.0, Stroke::new(1.0, border_color), StrokeKind::Inside);

                                        let resp = resp.on_hover_text(format!(
                                            "#{:02X}{:02X}{:02X}\n{}",
                                            r, g, b, i18n.tr("modal.replace_color.palette_swatch_hint")
                                        ));
                                        if resp.clicked() {
                                            match self.picking {
                                                Some(ReplaceColorPickTarget::To) => {
                                                    self.to_color = *col;
                                                    self.picking = None;
                                                }
                                                _ => {
                                                    self.from_color = *col;
                                                    if self.picking == Some(ReplaceColorPickTarget::From) {
                                                        self.picking = None;
                                                    }
                                                }
                                            }
                                        } else if resp.secondary_clicked() {
                                            self.to_color = *col;
                                            if self.picking == Some(ReplaceColorPickTarget::To) {
                                                self.picking = None;
                                            }
                                        }
                                    }
                                });
                            });
                    }
                }

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(4.0);

                ui.checkbox(&mut self.all_frames, i18n.tr("modal.replace_color.all_frames"));
                if self.has_selection {
                    ui.checkbox(&mut self.in_selection_only, i18n.tr("modal.replace_color.in_selection"));
                }
                ui.checkbox(&mut self.preview, i18n.tr("modal.preview"));

                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(i18n.tr("modal.replace_color.tolerance"));
                    ui.add(egui::DragValue::new(&mut self.tolerance).range(0..=255));
                });

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(6.0);

                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let btn_w = 166.0;

                    if ui
                        .add_sized(
                            [btn_w, 28.0],
                            egui::Button::new(
                                RichText::new(format!("{FA_FLOOD_FILL} {}", i18n.tr("modal.replace_color.apply"))).strong(),
                            ),
                        )
                        .clicked()
                    {
                        triggered = Some(ReplaceColorAction {
                            from_color: self.from_color,
                            to_color: self.to_color,
                            all_frames: self.all_frames,
                            in_selection_only: self.in_selection_only && self.has_selection,
                            tolerance: self.tolerance,
                        });
                        close_requested = true;
                    }

                    if ui
                        .add_sized(
                            [btn_w, 28.0],
                            egui::Button::new(
                                RichText::new(format!("{FA_CLOSE} {}", i18n.tr("modal.new_project.cancel")))
                                    .strong(),
                            ),
                        )
                        .clicked()
                    {
                        close_requested = true;
                    }
                });
            });

        self.open = window_open && !close_requested;
        triggered
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ColorAdjustAction {
    pub hue_shift: f32,
    pub sat_shift: f32,
    pub val_shift: f32,
    pub contrast: f32,
    pub all_frames: bool,
    pub in_selection_only: bool,
}

pub struct ColorAdjustModalState {
    pub open: bool,
    pub hue_shift: f32,
    pub sat_shift: f32,
    pub val_shift: f32,
    pub contrast: f32,
    pub all_frames: bool,
    pub in_selection_only: bool,
    pub has_selection: bool,
    pub preview: bool,
}

impl Default for ColorAdjustModalState {
    fn default() -> Self {
        Self {
            open: false,
            hue_shift: 0.0,
            sat_shift: 0.0,
            val_shift: 0.0,
            contrast: 0.0,
            all_frames: false,
            in_selection_only: false,
            has_selection: false,
            preview: true,
        }
    }
}

impl ColorAdjustModalState {
    pub fn open_with(&mut self, has_selection: bool) {
        self.open = true;
        self.hue_shift = 0.0;
        self.sat_shift = 0.0;
        self.val_shift = 0.0;
        self.contrast = 0.0;
        self.has_selection = has_selection;
        self.in_selection_only = has_selection;
        self.preview = true;
    }

    pub fn show(&mut self, ctx: &Context, i18n: &I18n) -> Option<ColorAdjustAction> {
        if !self.open {
            return None;
        }
        let mut triggered = None;
        let mut window_open = self.open;
        let mut close_requested = false;

        Window::new(i18n.tr("modal.color_adjust.title"))
            .open(&mut window_open)
            .collapsible(false)
            .resizable(false)
            .default_width(360.0)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.viewport_rect().center())
            .constrain(true)
            .show(ctx, |ui| {
                ui.set_width(360.0);
                ui.label(i18n.tr("modal.color_adjust.prompt"));
                ui.add_space(8.0);

                egui::Grid::new("color_adjust_grid")
                    .num_columns(2)
                    .spacing([12.0, 8.0])
                    .show(ui, |ui| {
                        ui.label(i18n.tr("modal.color_adjust.hue"));
                        ui.add(egui::Slider::new(&mut self.hue_shift, -180.0..=180.0).suffix("°"));
                        ui.end_row();

                        ui.label(i18n.tr("modal.color_adjust.sat"));
                        ui.add(egui::Slider::new(&mut self.sat_shift, -100.0..=100.0).suffix("%"));
                        ui.end_row();

                        ui.label(i18n.tr("modal.color_adjust.val"));
                        ui.add(egui::Slider::new(&mut self.val_shift, -100.0..=100.0).suffix("%"));
                        ui.end_row();

                        ui.label(i18n.tr("modal.color_adjust.contrast"));
                        ui.add(egui::Slider::new(&mut self.contrast, -100.0..=100.0).suffix("%"));
                        ui.end_row();
                    });

                ui.add_space(6.0);
                if ui
                    .small_button(format!("{FA_RESET} {}", i18n.tr("modal.color_adjust.reset")))
                    .clicked()
                {
                    self.hue_shift = 0.0;
                    self.sat_shift = 0.0;
                    self.val_shift = 0.0;
                    self.contrast = 0.0;
                }

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(4.0);

                ui.checkbox(&mut self.all_frames, i18n.tr("modal.replace_color.all_frames"));
                if self.has_selection {
                    ui.checkbox(&mut self.in_selection_only, i18n.tr("modal.replace_color.in_selection"));
                }
                ui.checkbox(&mut self.preview, i18n.tr("modal.preview"));

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(6.0);

                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let btn_w = 176.0;

                    if ui
                        .add_sized(
                            [btn_w, 28.0],
                            egui::Button::new(
                                RichText::new(format!("{FA_SLIDERS} {}", i18n.tr("modal.color_adjust.apply"))).strong(),
                            ),
                        )
                        .clicked()
                    {
                        triggered = Some(ColorAdjustAction {
                            hue_shift: self.hue_shift,
                            sat_shift: self.sat_shift,
                            val_shift: self.val_shift,
                            contrast: self.contrast,
                            all_frames: self.all_frames,
                            in_selection_only: self.in_selection_only && self.has_selection,
                        });
                        close_requested = true;
                    }

                    if ui
                        .add_sized(
                            [btn_w, 28.0],
                            egui::Button::new(
                                RichText::new(format!("{FA_CLOSE} {}", i18n.tr("modal.new_project.cancel")))
                                    .strong(),
                            ),
                        )
                        .clicked()
                    {
                        close_requested = true;
                    }
                });
            });

        self.open = window_open && !close_requested;
        triggered
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ModifySelectionMode {
    #[default]
    Expand,
    Contract,
    Border,
}

pub struct ModifySelectionModalState {
    pub open: bool,
    pub mode: ModifySelectionMode,
    pub shape: SelectionModifyShape,
    pub amount: i32,
    pub preview: bool,
}

impl Default for ModifySelectionModalState {
    fn default() -> Self {
        Self {
            open: false,
            mode: ModifySelectionMode::Expand,
            shape: SelectionModifyShape::Circle,
            amount: 1,
            preview: true,
        }
    }
}

impl ModifySelectionModalState {
    pub fn show(
        &mut self,
        ctx: &Context,
        i18n: &I18n,
    ) -> Option<(ModifySelectionMode, SelectionModifyShape, i32)> {
        if !self.open {
            return None;
        }
        let mut triggered = None;
        let mut window_open = self.open;
        let mut close_requested = false;

        Window::new(i18n.tr("modal.modify_sel.title"))
            .open(&mut window_open)
            .collapsible(false)
            .resizable(false)
            .default_width(340.0)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.viewport_rect().center())
            .constrain(true)
            .show(ctx, |ui| {
                ui.set_width(340.0);
                ui.label(i18n.tr("modal.modify_sel.prompt"));
                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    ui.selectable_value(
                        &mut self.mode,
                        ModifySelectionMode::Expand,
                        i18n.tr("modal.modify_sel.expand"),
                    );
                    ui.selectable_value(
                        &mut self.mode,
                        ModifySelectionMode::Contract,
                        i18n.tr("modal.modify_sel.contract"),
                    );
                    ui.selectable_value(
                        &mut self.mode,
                        ModifySelectionMode::Border,
                        i18n.tr("modal.modify_sel.border"),
                    );
                });
                ui.add_space(6.0);

                egui::Grid::new("modify_sel_grid")
                    .num_columns(2)
                    .spacing([12.0, 8.0])
                    .show(ui, |ui| {
                        ui.label(i18n.tr("modal.modify_sel.pixels"));
                        ui.add(egui::DragValue::new(&mut self.amount).range(1..=32).suffix("px"));
                        ui.end_row();

                        ui.label(i18n.tr("modal.modify_sel.shape"));
                        egui::ComboBox::from_id_salt("modify_sel_shape_combo")
                            .selected_text(match self.shape {
                                SelectionModifyShape::Circle => {
                                    i18n.tr("modal.modify_sel.shape_circle")
                                }
                                SelectionModifyShape::Square => {
                                    i18n.tr("modal.modify_sel.shape_square")
                                }
                                SelectionModifyShape::Diamond => {
                                    i18n.tr("modal.modify_sel.shape_diamond")
                                }
                            })
                            .show_ui(ui, |ui| {
                                ui.selectable_value(
                                    &mut self.shape,
                                    SelectionModifyShape::Circle,
                                    i18n.tr("modal.modify_sel.shape_circle"),
                                );
                                ui.selectable_value(
                                    &mut self.shape,
                                    SelectionModifyShape::Square,
                                    i18n.tr("modal.modify_sel.shape_square"),
                                );
                                ui.selectable_value(
                                    &mut self.shape,
                                    SelectionModifyShape::Diamond,
                                    i18n.tr("modal.modify_sel.shape_diamond"),
                                );
                            });
                        ui.end_row();
                    });

                ui.add_space(8.0);
                ui.checkbox(&mut self.preview, i18n.tr("modal.preview"));
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let btn_w = 166.0;

                    if ui
                        .add_sized(
                            [btn_w, 28.0],
                            egui::Button::new(
                                RichText::new(format!("{FA_CHECK} {}", i18n.tr("modal.modify_sel.apply"))).strong(),
                            ),
                        )
                        .clicked()
                    {
                        triggered = Some((self.mode, self.shape, self.amount.clamp(1, 32)));
                        close_requested = true;
                    }

                    if ui
                        .add_sized(
                            [btn_w, 28.0],
                            egui::Button::new(
                                RichText::new(format!("{FA_CLOSE} {}", i18n.tr("modal.modify_sel.cancel"))).strong(),
                            ),
                        )
                        .clicked()
                    {
                        close_requested = true;
                    }
                });
            });

        self.open = window_open && !close_requested;
        triggered
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutlineFxAction {
    pub color: [u8; 4],
    pub thickness: i32,
    pub corner_style: OutlineCornerStyle,
    pub placement: OutlinePlacement,
    pub all_frames: bool,
    pub target_tag: Option<usize>,
    pub in_selection_only: bool,
}

pub struct OutlineFxModalState {
    pub open: bool,
    pub color: [u8; 4],
    pub thickness: i32,
    pub corner_style: OutlineCornerStyle,
    pub placement: OutlinePlacement,
    pub all_frames: bool,
    pub target_tag: Option<usize>,
    pub in_selection_only: bool,
    pub has_selection: bool,
    pub preview: bool,
    pub request_click_outline: bool,
}

impl Default for OutlineFxModalState {
    fn default() -> Self {
        Self {
            open: false,
            color: [0, 0, 0, 255],
            thickness: 1,
            corner_style: OutlineCornerStyle::Circle,
            placement: OutlinePlacement::Outside,
            all_frames: false,
            target_tag: None,
            in_selection_only: false,
            has_selection: false,
            preview: true,
            request_click_outline: false,
        }
    }
}

impl OutlineFxModalState {
    pub fn open_with(&mut self, default_color: [u8; 4], has_selection: bool) {
        self.open = true;
        self.color = default_color;
        self.has_selection = has_selection;
        self.in_selection_only = has_selection;
        self.preview = true;
        self.request_click_outline = false;
    }

    pub fn show(
        &mut self,
        ctx: &Context,
        i18n: &I18n,
        current_fg: [u8; 4],
        current_bg: [u8; 4],
        tags: &[crate::model::frame::FrameTag],
        settings: Option<&mut AppSettings>,
    ) -> Option<OutlineFxAction> {
        if !self.open {
            return None;
        }
        let mut triggered = None;
        let mut window_open = self.open;
        let mut close_requested = false;

        Window::new(i18n.tr("modal.outline_fx.title"))
            .open(&mut window_open)
            .collapsible(false)
            .resizable(false)
            .default_width(340.0)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.viewport_rect().center())
            .constrain(true)
            .show(ctx, |ui| {
                ui.set_width(340.0);
                ui.label(i18n.tr("modal.outline_fx.prompt"));
                ui.add_space(8.0);

                // Color swatch & picker
                ui.horizontal(|ui| {
                    ui.label(i18n.tr("modal.outline_fx.color"));
                    crate::ui::color_picker::modern_color_picker_button(
                        ui,
                        "outline_fx_color",
                        &mut self.color,
                        i18n,
                        settings,
                    );
                    ui.monospace(crate::ui::color_picker::format_hex(self.color));
                    if ui.small_button(i18n.tr("modal.replace_color.use_fg")).clicked() {
                        self.color = current_fg;
                    }
                    if ui.small_button(i18n.tr("modal.replace_color.use_bg")).clicked() {
                        self.color = current_bg;
                    }
                });

                ui.add_space(6.0);

                egui::Grid::new("outline_fx_grid")
                    .num_columns(2)
                    .spacing([12.0, 8.0])
                    .show(ui, |ui| {
                        ui.label(i18n.tr("modal.outline_fx.thickness"));
                        ui.add(egui::DragValue::new(&mut self.thickness).range(1..=8).suffix("px"));
                        ui.end_row();

                        ui.label(i18n.tr("modal.outline_fx.placement"));
                        ui.horizontal(|ui| {
                            ui.selectable_value(
                                &mut self.placement,
                                OutlinePlacement::Outside,
                                i18n.tr("modal.outline_fx.outside"),
                            );
                            ui.selectable_value(
                                &mut self.placement,
                                OutlinePlacement::Inside,
                                i18n.tr("modal.outline_fx.inside"),
                            );
                        });
                        ui.end_row();

                        ui.label(i18n.tr("modal.outline_fx.corners"));
                        egui::ComboBox::from_id_salt("outline_fx_corners_combo")
                            .selected_text(match self.corner_style {
                                OutlineCornerStyle::Circle => i18n.tr("modal.modify_sel.shape_circle"),
                                OutlineCornerStyle::Square => i18n.tr("modal.modify_sel.shape_square"),
                                OutlineCornerStyle::Diamond => i18n.tr("modal.modify_sel.shape_diamond"),
                            })
                            .show_ui(ui, |ui| {
                                ui.selectable_value(
                                    &mut self.corner_style,
                                    OutlineCornerStyle::Circle,
                                    i18n.tr("modal.modify_sel.shape_circle"),
                                );
                                ui.selectable_value(
                                    &mut self.corner_style,
                                    OutlineCornerStyle::Square,
                                    i18n.tr("modal.modify_sel.shape_square"),
                                );
                                ui.selectable_value(
                                    &mut self.corner_style,
                                    OutlineCornerStyle::Diamond,
                                    i18n.tr("modal.modify_sel.shape_diamond"),
                                );
                            });
                        ui.end_row();
                    });

                ui.add_space(6.0);
                ui.checkbox(&mut self.all_frames, i18n.tr("modal.replace_color.all_frames"));
                if !tags.is_empty() && !self.all_frames {
                    ui.horizontal(|ui| {
                        ui.label(i18n.tr("modal.outline_fx.tag_scope"));
                        let selected_name = self
                            .target_tag
                            .and_then(|idx| tags.get(idx))
                            .map(|t| t.name.as_str())
                            .unwrap_or("—");
                        egui::ComboBox::from_id_salt("outline_fx_tag_combo")
                            .selected_text(selected_name)
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.target_tag, None, "—");
                                for (idx, tag) in tags.iter().enumerate() {
                                    ui.selectable_value(&mut self.target_tag, Some(idx), &tag.name);
                                }
                            });
                    });
                } else if tags.is_empty() {
                    self.target_tag = None;
                }
                if self.has_selection {
                    ui.checkbox(&mut self.in_selection_only, i18n.tr("modal.replace_color.in_selection"));
                }
                ui.horizontal(|ui| {
                    ui.checkbox(&mut self.preview, i18n.tr("modal.preview"));
                    if ui
                        .button(i18n.tr("modal.outline_fx.click_object"))
                        .clicked()
                    {
                        self.request_click_outline = true;
                        close_requested = true;
                    }
                });

                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let btn_w = 166.0;

                    if ui
                        .add_sized(
                            [btn_w, 28.0],
                            egui::Button::new(
                                RichText::new(format!("{FA_OUTLINE} {}", i18n.tr("modal.outline_fx.apply"))).strong(),
                            ),
                        )
                        .clicked()
                    {
                        triggered = Some(OutlineFxAction {
                            color: self.color,
                            thickness: self.thickness.clamp(1, 8),
                            corner_style: self.corner_style,
                            placement: self.placement,
                            all_frames: self.all_frames,
                            target_tag: if self.all_frames { None } else { self.target_tag },
                            in_selection_only: self.in_selection_only && self.has_selection,
                        });
                        close_requested = true;
                    }

                    if ui
                        .add_sized(
                            [btn_w, 28.0],
                            egui::Button::new(
                                RichText::new(format!("{FA_CLOSE} {}", i18n.tr("modal.modify_sel.cancel"))).strong(),
                            ),
                        )
                        .clicked()
                    {
                        close_requested = true;
                    }
                });
            });

        self.open = window_open && !close_requested;
        triggered
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ConvolutionAction {
    pub kernel: [[f32; 3]; 3],
    pub divisor: f32,
    pub bias: f32,
    pub preserve_alpha: bool,
    pub all_frames: bool,
    pub in_selection_only: bool,
}

pub struct ConvolutionModalState {
    pub open: bool,
    pub preset: ConvolutionPreset,
    pub kernel: [[f32; 3]; 3],
    pub divisor: f32,
    pub bias: f32,
    pub preserve_alpha: bool,
    pub all_frames: bool,
    pub in_selection_only: bool,
    pub has_selection: bool,
    pub preview: bool,
}

impl Default for ConvolutionModalState {
    fn default() -> Self {
        let (k, div, bias) = ConvolutionPreset::Blur.kernel();
        Self {
            open: false,
            preset: ConvolutionPreset::Blur,
            kernel: k,
            divisor: div,
            bias,
            preserve_alpha: true,
            all_frames: false,
            in_selection_only: false,
            has_selection: false,
            preview: true,
        }
    }
}

impl ConvolutionModalState {
    pub fn open_with(&mut self, has_selection: bool) {
        self.open = true;
        self.has_selection = has_selection;
        self.in_selection_only = has_selection;
        self.preview = true;
    }

    pub fn show(&mut self, ctx: &Context, i18n: &I18n) -> Option<ConvolutionAction> {
        if !self.open {
            return None;
        }
        let mut triggered = None;
        let mut window_open = self.open;
        let mut close_requested = false;

        Window::new(i18n.tr("modal.convolution.title"))
            .open(&mut window_open)
            .collapsible(false)
            .resizable(false)
            .default_width(340.0)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.viewport_rect().center())
            .constrain(true)
            .show(ctx, |ui| {
                ui.set_width(340.0);
                ui.label(i18n.tr("modal.convolution.prompt"));
                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    ui.label(i18n.tr("modal.convolution.preset"));
                    let mut changed_preset = false;
                    egui::ComboBox::from_id_salt("convolution_preset_combo")
                        .selected_text(match self.preset {
                            ConvolutionPreset::Blur => i18n.tr("modal.convolution.blur"),
                            ConvolutionPreset::Sharpen => i18n.tr("modal.convolution.sharpen"),
                            ConvolutionPreset::EdgeDetect => i18n.tr("modal.convolution.edge_detect"),
                            ConvolutionPreset::Emboss => i18n.tr("modal.convolution.emboss"),
                            ConvolutionPreset::Custom => i18n.tr("modal.convolution.custom"),
                        })
                        .show_ui(ui, |ui| {
                            for p in ConvolutionPreset::ALL {
                                let label = match p {
                                    ConvolutionPreset::Blur => i18n.tr("modal.convolution.blur"),
                                    ConvolutionPreset::Sharpen => i18n.tr("modal.convolution.sharpen"),
                                    ConvolutionPreset::EdgeDetect => i18n.tr("modal.convolution.edge_detect"),
                                    ConvolutionPreset::Emboss => i18n.tr("modal.convolution.emboss"),
                                    ConvolutionPreset::Custom => i18n.tr("modal.convolution.custom"),
                                };
                                if ui.selectable_value(&mut self.preset, p, label).clicked() {
                                    changed_preset = true;
                                }
                            }
                        });
                    if changed_preset && self.preset != ConvolutionPreset::Custom {
                        let (k, div, bias) = self.preset.kernel();
                        self.kernel = k;
                        self.divisor = div;
                        self.bias = bias;
                    }
                });

                ui.add_space(8.0);

                // 3x3 Matrix grid
                ui.label(RichText::new(i18n.tr("modal.convolution.matrix")).strong());
                egui::Grid::new("convolution_3x3_grid")
                    .num_columns(3)
                    .spacing([8.0, 6.0])
                    .show(ui, |ui| {
                        for r in 0..3 {
                            for c in 0..3 {
                                if ui.add(egui::DragValue::new(&mut self.kernel[r][c]).speed(0.1)).changed() {
                                    self.preset = ConvolutionPreset::Custom;
                                }
                            }
                            ui.end_row();
                        }
                    });

                ui.add_space(6.0);
                egui::Grid::new("convolution_div_bias_grid")
                    .num_columns(2)
                    .spacing([12.0, 6.0])
                    .show(ui, |ui| {
                        ui.label(i18n.tr("modal.convolution.divisor"));
                        if ui.add(egui::DragValue::new(&mut self.divisor).speed(0.1).range(0.01..=1000.0)).changed() {
                            self.preset = ConvolutionPreset::Custom;
                        }
                        ui.end_row();

                        ui.label(i18n.tr("modal.convolution.bias"));
                        if ui.add(egui::DragValue::new(&mut self.bias).speed(1.0).range(-255.0..=255.0)).changed() {
                            self.preset = ConvolutionPreset::Custom;
                        }
                        ui.end_row();
                    });

                ui.add_space(8.0);
                ui.checkbox(&mut self.preserve_alpha, i18n.tr("modal.convolution.preserve_alpha"));
                ui.checkbox(&mut self.all_frames, i18n.tr("modal.replace_color.all_frames"));
                if self.has_selection {
                    ui.checkbox(&mut self.in_selection_only, i18n.tr("modal.replace_color.in_selection"));
                }
                ui.checkbox(&mut self.preview, i18n.tr("modal.preview"));

                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let btn_w = 166.0;

                    if ui
                        .add_sized(
                            [btn_w, 28.0],
                            egui::Button::new(
                                RichText::new(format!("{FA_CHECK} {}", i18n.tr("modal.convolution.apply"))).strong(),
                            ),
                        )
                        .clicked()
                    {
                        triggered = Some(ConvolutionAction {
                            kernel: self.kernel,
                            divisor: self.divisor,
                            bias: self.bias,
                            preserve_alpha: self.preserve_alpha,
                            all_frames: self.all_frames,
                            in_selection_only: self.in_selection_only && self.has_selection,
                        });
                        close_requested = true;
                    }

                    if ui
                        .add_sized(
                            [btn_w, 28.0],
                            egui::Button::new(
                                RichText::new(format!("{FA_CLOSE} {}", i18n.tr("modal.modify_sel.cancel"))).strong(),
                            ),
                        )
                        .clicked()
                    {
                        close_requested = true;
                    }
                });
            });

        self.open = window_open && !close_requested;
        triggered
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PixelFiltersTab {
    Curves,
    Posterize,
    Desaturate,
    Despeckle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PixelFiltersAction {
    Apply,
    Cancel,
}

pub struct PixelFiltersModalState {
    pub open: bool,
    pub tab: PixelFiltersTab,
    pub curves_cfg: CurvesFilterConfig,
    pub posterize_levels: u8,
    pub desaturate_mode: DesaturateMode,
    pub desaturate_strength: f32,
    pub despeckle_threshold: u8,
    pub despeckle_preserve_alpha: bool,
    pub all_frames: bool,
    pub in_selection_only: bool,
    pub has_selection: bool,
    pub preview: bool,
}

impl Default for PixelFiltersModalState {
    fn default() -> Self {
        Self {
            open: false,
            tab: PixelFiltersTab::Curves,
            curves_cfg: CurvesFilterConfig::default(),
            posterize_levels: 4,
            desaturate_mode: DesaturateMode::Luminance,
            desaturate_strength: 1.0,
            despeckle_threshold: 32,
            despeckle_preserve_alpha: true,
            all_frames: false,
            in_selection_only: false,
            has_selection: false,
            preview: true,
        }
    }
}

fn draw_curves_lut_preview(ui: &mut Ui, cfg: &CurvesFilterConfig) {
    let plot_size = vec2(ui.available_width().max(220.0), 110.0);
    let (response, painter) = ui.allocate_painter(plot_size, Sense::hover());
    let rect = response.rect;

    painter.rect_filled(rect, 4.0, Color32::from_gray(24));
    painter.rect_stroke(rect, 4.0, Stroke::new(1.0, Color32::from_gray(70)), StrokeKind::Inside);

    for step in 1..4 {
        let t = step as f32 / 4.0;
        let gx = rect.min.x + rect.width() * t;
        let gy = rect.min.y + rect.height() * t;
        painter.line_segment(
            [egui::pos2(gx, rect.min.y), egui::pos2(gx, rect.max.y)],
            Stroke::new(0.5, Color32::from_gray(45)),
        );
        painter.line_segment(
            [egui::pos2(rect.min.x, gy), egui::pos2(rect.max.x, gy)],
            Stroke::new(0.5, Color32::from_gray(45)),
        );
    }
    painter.line_segment(
        [egui::pos2(rect.min.x, rect.max.y), egui::pos2(rect.max.x, rect.min.y)],
        Stroke::new(1.0, Color32::from_gray(85)),
    );

    let lut = build_curves_lut(cfg);
    let curve_col = match cfg.channel {
        CurvesChannel::Master => Color32::from_rgb(230, 230, 235),
        CurvesChannel::Red => Color32::from_rgb(245, 95, 95),
        CurvesChannel::Green => Color32::from_rgb(95, 225, 115),
        CurvesChannel::Blue => Color32::from_rgb(100, 165, 250),
    };
    let mut points = Vec::with_capacity(65);
    for idx in (0..=255).step_by(4) {
        let x_norm = idx as f32 / 255.0;
        let y_norm = lut[idx] as f32 / 255.0;
        points.push(egui::pos2(
            rect.min.x + x_norm * rect.width(),
            rect.max.y - y_norm * rect.height(),
        ));
    }
    points.push(egui::pos2(
        rect.max.x,
        rect.max.y - (lut[255] as f32 / 255.0) * rect.height(),
    ));
    painter.add(egui::Shape::line(points, Stroke::new(2.0, curve_col)));
}

impl PixelFiltersModalState {
    pub fn open_with(&mut self, has_selection: bool) {
        self.open = true;
        self.has_selection = has_selection;
        self.in_selection_only = has_selection;
        self.preview = true;
    }

    pub fn show(&mut self, ctx: &Context, i18n: &I18n) -> Option<PixelFiltersAction> {
        if !self.open {
            return None;
        }
        let mut triggered = None;
        let mut window_open = self.open;

        Window::new(i18n.tr("modal.pixel_filters.title"))
            .open(&mut window_open)
            .collapsible(false)
            .resizable(false)
            .default_width(360.0)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.viewport_rect().center())
            .constrain(true)
            .show(ctx, |ui| {
                ui.set_width(360.0);

                ui.horizontal(|ui| {
                    ui.selectable_value(
                        &mut self.tab,
                        PixelFiltersTab::Curves,
                        i18n.tr("modal.pixel_filters.tab_curves"),
                    );
                    ui.selectable_value(
                        &mut self.tab,
                        PixelFiltersTab::Posterize,
                        i18n.tr("modal.pixel_filters.tab_posterize"),
                    );
                    ui.selectable_value(
                        &mut self.tab,
                        PixelFiltersTab::Desaturate,
                        i18n.tr("modal.pixel_filters.tab_desaturate"),
                    );
                    ui.selectable_value(
                        &mut self.tab,
                        PixelFiltersTab::Despeckle,
                        i18n.tr("modal.pixel_filters.tab_despeckle"),
                    );
                });
                ui.separator();

                match self.tab {
                    PixelFiltersTab::Curves => {
                        ui.horizontal(|ui| {
                            ui.label(i18n.tr("modal.pixel_filters.channel"));
                            for ch in CurvesChannel::ALL {
                                let ch_label = match ch {
                                    CurvesChannel::Master => i18n.tr("modal.pixel_filters.channel_master"),
                                    CurvesChannel::Red => i18n.tr("modal.pixel_filters.channel_red"),
                                    CurvesChannel::Green => i18n.tr("modal.pixel_filters.channel_green"),
                                    CurvesChannel::Blue => i18n.tr("modal.pixel_filters.channel_blue"),
                                };
                                ui.selectable_value(&mut self.curves_cfg.channel, ch, ch_label);
                            }
                        });
                        ui.add_space(4.0);
                        draw_curves_lut_preview(ui, &self.curves_cfg);
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.label(i18n.tr("modal.pixel_filters.shadow"));
                            ui.add(egui::Slider::new(&mut self.curves_cfg.shadow, -1.0..=1.0).fixed_decimals(2));
                        });
                        ui.horizontal(|ui| {
                            ui.label(i18n.tr("modal.pixel_filters.midtone"));
                            ui.add(egui::Slider::new(&mut self.curves_cfg.midtone, -1.0..=1.0).fixed_decimals(2));
                        });
                        ui.horizontal(|ui| {
                            ui.label(i18n.tr("modal.pixel_filters.highlight"));
                            ui.add(egui::Slider::new(&mut self.curves_cfg.highlight, -1.0..=1.0).fixed_decimals(2));
                        });
                        if ui.button(i18n.tr("modal.pixel_filters.reset_curve")).clicked() {
                            let ch = self.curves_cfg.channel;
                            self.curves_cfg = CurvesFilterConfig {
                                channel: ch,
                                ..Default::default()
                            };
                        }
                    }
                    PixelFiltersTab::Posterize => {
                        ui.horizontal(|ui| {
                            ui.label(i18n.tr("modal.pixel_filters.levels"));
                            ui.add(egui::Slider::new(&mut self.posterize_levels, 2..=16));
                        });
                    }
                    PixelFiltersTab::Desaturate => {
                        ui.horizontal(|ui| {
                            ui.label(i18n.tr("modal.pixel_filters.desat_mode"));
                            let mode_text = match self.desaturate_mode {
                                DesaturateMode::Luminance => i18n.tr("modal.pixel_filters.desat_luminance"),
                                DesaturateMode::Average => i18n.tr("modal.pixel_filters.desat_average"),
                                DesaturateMode::Lightness => i18n.tr("modal.pixel_filters.desat_lightness"),
                            };
                            egui::ComboBox::from_id_salt("pixel_filters_desat_mode")
                                .selected_text(mode_text)
                                .show_ui(ui, |ui| {
                                    for mode in DesaturateMode::ALL {
                                        let lbl = match mode {
                                            DesaturateMode::Luminance => i18n.tr("modal.pixel_filters.desat_luminance"),
                                            DesaturateMode::Average => i18n.tr("modal.pixel_filters.desat_average"),
                                            DesaturateMode::Lightness => i18n.tr("modal.pixel_filters.desat_lightness"),
                                        };
                                        ui.selectable_value(&mut self.desaturate_mode, mode, lbl);
                                    }
                                });
                        });
                        ui.horizontal(|ui| {
                            ui.label(i18n.tr("modal.pixel_filters.strength"));
                            let mut pct = self.desaturate_strength * 100.0;
                            if ui.add(egui::Slider::new(&mut pct, 0.0..=100.0).suffix("%").fixed_decimals(0)).changed() {
                                self.desaturate_strength = (pct / 100.0).clamp(0.0, 1.0);
                            }
                        });
                    }
                    PixelFiltersTab::Despeckle => {
                        ui.horizontal(|ui| {
                            ui.label(i18n.tr("modal.pixel_filters.threshold"));
                            ui.add(egui::Slider::new(&mut self.despeckle_threshold, 1..=128));
                        });
                        ui.checkbox(
                            &mut self.despeckle_preserve_alpha,
                            i18n.tr("modal.pixel_filters.preserve_alpha"),
                        );
                    }
                }

                ui.separator();
                ui.checkbox(&mut self.all_frames, i18n.tr("modal.replace_color.all_frames"));
                ui.add_enabled(
                    self.has_selection,
                    egui::Checkbox::new(
                        &mut self.in_selection_only,
                        i18n.tr("modal.replace_color.in_selection"),
                    ),
                );
                ui.checkbox(&mut self.preview, i18n.tr("modal.preview"));
                ui.add_space(6.0);

                ui.horizontal(|ui| {
                    if ui
                        .button(RichText::new(i18n.tr("modal.replace_color.apply")).strong())
                        .clicked()
                        || (!ui.ctx().egui_wants_keyboard_input()
                            && ui.input(|inp| inp.key_pressed(egui::Key::Enter)))
                    {
                        triggered = Some(PixelFiltersAction::Apply);
                    }
                    if ui.button(i18n.tr("modal.modify_sel.cancel")).clicked()
                        || ui.input(|inp| inp.key_pressed(egui::Key::Escape))
                    {
                        triggered = Some(PixelFiltersAction::Cancel);
                    }
                });
            });

        if !window_open && triggered.is_none() {
            triggered = Some(PixelFiltersAction::Cancel);
        }
        self.open = window_open && triggered.is_none();
        triggered
    }
}

#[derive(Default)]
pub struct ConfigureHotkeysModalState {
    pub open: bool,
    pub search: String,
    pub listening_action: Option<HotkeyAction>,
    pub conflict_notice: Option<String>,
}

impl ConfigureHotkeysModalState {
    pub fn show(&mut self, ctx: &Context, i18n: &I18n, settings: &mut AppSettings) -> bool {
        if !self.open {
            return false;
        }
        let mut settings_changed = false;
        let mut window_open = self.open;
        let mut close_clicked = false;
        let mut cancelled_listening_this_frame = false;

        if let Some(target_action) = self.listening_action {
            let captured = ctx.input(|i| {
                i.events.iter().find_map(|ev| match ev {
                    egui::Event::Key {
                        key,
                        pressed: true,
                        repeat: false,
                        modifiers,
                        ..
                    } if !is_modifier_key(*key) => Some((*key, *modifiers)),
                    _ => None,
                })
            });
            if let Some((key, mods)) = captured {
                if key == egui::Key::Escape && !mods.any() {
                    self.listening_action = None;
                    cancelled_listening_this_frame = true;
                } else {
                    let binding = KeyBinding::from_egui(key, mods);
                    let conflicts = settings.set_hotkey_unique(target_action, binding);
                    if conflicts.is_empty() {
                        self.conflict_notice = None;
                    } else {
                        let names: Vec<String> = conflicts
                            .iter()
                            .map(|a| i18n.tr(a.label_key()).to_string())
                            .collect();
                        self.conflict_notice = Some(format!(
                            "{}: {}",
                            i18n.tr("modal.configure_hotkeys.reassigned_from"),
                            names.join(", ")
                        ));
                    }
                    self.listening_action = None;
                    settings_changed = true;
                }
            }
        }

        Window::new(i18n.tr("modal.configure_hotkeys.title"))
            .open(&mut window_open)
            .collapsible(false)
            .resizable(false)
            .default_width(540.0)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.viewport_rect().center())
            .constrain(true)
            .show(ctx, |ui| {
                ui.set_width(540.0);
                ui.horizontal(|ui| {
                    ui.label(i18n.tr("modal.configure_hotkeys.search"));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.search)
                            .desired_width(260.0),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button(i18n.tr("modal.configure_hotkeys.reset_all")).clicked() {
                            settings.reset_all_hotkeys();
                            self.listening_action = None;
                            self.conflict_notice = None;
                            settings_changed = true;
                        }
                    });
                });
                if let Some(notice) = &self.conflict_notice {
                    ui.label(
                        RichText::new(notice)
                            .small()
                            .color(Color32::from_rgb(235, 165, 55)),
                    );
                }
                ui.separator();

                let row_key_w = 165.0;
                let row_reset_w = 64.0;
                let row_gap = 8.0;
                let content_w = ui.available_width();
                let header_action_w = (content_w - row_key_w - row_reset_w - row_gap * 2.0 - 16.0).max(160.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = row_gap;
                    ui.add_sized([header_action_w, 18.0], egui::Label::new(RichText::new(i18n.tr("modal.configure_hotkeys.action_col")).strong()));
                    ui.add_sized([row_key_w, 18.0], egui::Label::new(RichText::new(i18n.tr("modal.configure_hotkeys.key_col")).strong()));
                    ui.add_sized([row_reset_w, 18.0], egui::Label::new(""));
                });
                ui.add_space(2.0);

                let filter = self.search.trim().to_lowercase();
                let is_light = !ui.visuals().dark_mode;
                let custom_accent = if is_light {
                    Color32::from_rgb(185, 95, 0)
                } else {
                    Color32::from_rgb(245, 195, 65)
                };

                egui::ScrollArea::vertical()
                    .id_salt("configure_hotkeys_scroll")
                    .auto_shrink([false, false])
                    .max_height((ctx.viewport_rect().height() - 210.0).clamp(240.0, 440.0))
                    .show(ui, |ui| {
                        let inner_w = ui.available_width();
                        let action_w = (inner_w - row_key_w - row_reset_w - row_gap * 2.0).max(160.0);
                        for (row_idx, &action) in HotkeyAction::ALL.iter().enumerate() {
                            let action_label = i18n.tr(action.label_key());
                            let binding = settings.binding_for(action);
                            let key_label = crate::i18n::adapt_shortcuts(&binding.display_label());
                            if !filter.is_empty()
                                && !action_label.to_lowercase().contains(&filter)
                                && !key_label.to_lowercase().contains(&filter)
                            {
                                continue;
                            }

                            let is_listening = self.listening_action == Some(action);
                            let is_custom = settings.is_customized(action);
                            let frame = if row_idx % 2 == 1 {
                                egui::Frame::NONE.fill(ui.visuals().faint_bg_color)
                            } else {
                                egui::Frame::NONE
                            };
                            frame.inner_margin(egui::Margin::symmetric(4, 2)).show(ui, |ui| {
                                ui.set_width((inner_w - 8.0).max(200.0));
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = row_gap;
                                    ui.add_sized(
                                        [(action_w - 8.0).max(140.0), 22.0],
                                        egui::Label::new(action_label).truncate(),
                                    );
                                    let btn_text = if is_listening {
                                        RichText::new(i18n.tr("modal.configure_hotkeys.press_key"))
                                            .strong()
                                            .color(custom_accent)
                                    } else if binding.is_unbound() {
                                        RichText::new("—")
                                            .monospace()
                                            .color(Color32::from_rgb(220, 100, 95))
                                    } else if is_custom {
                                        RichText::new(key_label)
                                            .monospace()
                                            .strong()
                                            .color(custom_accent)
                                    } else {
                                        RichText::new(key_label).monospace()
                                    };
                                    if ui
                                        .add_sized([row_key_w, 22.0], egui::Button::new(btn_text))
                                        .clicked()
                                    {
                                        self.listening_action = if is_listening {
                                            None
                                        } else {
                                            Some(action)
                                        };
                                    }
                                    if ui
                                        .add_enabled(
                                            is_custom,
                                            egui::Button::new(i18n.tr("modal.configure_hotkeys.reset"))
                                                .min_size(vec2(row_reset_w, 22.0)),
                                        )
                                        .clicked()
                                    {
                                        let conflicts = settings.reset_hotkey(action);
                                        if conflicts.is_empty() {
                                            self.conflict_notice = None;
                                        } else {
                                            let names: Vec<String> = conflicts
                                                .iter()
                                                .map(|a| i18n.tr(a.label_key()).to_string())
                                                .collect();
                                            self.conflict_notice = Some(format!(
                                                "{}: {}",
                                                i18n.tr("modal.configure_hotkeys.reassigned_from"),
                                                names.join(", ")
                                            ));
                                        }
                                        if is_listening {
                                            self.listening_action = None;
                                        }
                                        settings_changed = true;
                                    }
                                });
                            });
                        }
                    });

                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button(i18n.tr("modal.hotkeys.close")).clicked() {
                        close_clicked = true;
                    }
                    if self.listening_action.is_none()
                        && !cancelled_listening_this_frame
                        && ui.input(|inp| inp.key_pressed(egui::Key::Escape))
                    {
                        close_clicked = true;
                    }
                });
            });

        self.open = window_open && !close_clicked;
        if !self.open {
            self.listening_action = None;
        }
        settings_changed
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RemapPaletteAction {
    pub dither: PaletteDitherMode,
    pub dither_strength: f32,
    pub all_frames: bool,
    pub in_selection_only: bool,
}

pub struct RemapPaletteModalState {
    pub open: bool,
    pub dither: PaletteDitherMode,
    pub dither_strength: f32,
    pub all_frames: bool,
    pub in_selection_only: bool,
    pub has_selection: bool,
    pub palette_count: usize,
    pub preview: bool,
}

impl Default for RemapPaletteModalState {
    fn default() -> Self {
        Self {
            open: false,
            dither: PaletteDitherMode::None,
            dither_strength: 16.0,
            all_frames: false,
            in_selection_only: false,
            has_selection: false,
            palette_count: 0,
            preview: true,
        }
    }
}

impl RemapPaletteModalState {
    pub fn open_with(&mut self, has_selection: bool, palette_count: usize) {
        self.open = true;
        self.has_selection = has_selection;
        self.in_selection_only = has_selection;
        self.palette_count = palette_count;
        self.preview = true;
    }

    pub fn show(&mut self, ctx: &Context, i18n: &I18n) -> Option<RemapPaletteAction> {
        if !self.open {
            return None;
        }
        let mut triggered = None;
        let mut window_open = self.open;
        let mut close_requested = false;

        Window::new(i18n.tr("modal.remap_palette.title"))
            .open(&mut window_open)
            .collapsible(false)
            .resizable(false)
            .default_width(340.0)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.viewport_rect().center())
            .constrain(true)
            .show(ctx, |ui| {
                ui.set_width(340.0);
                ui.label(i18n.tr("modal.remap_palette.prompt"));
                ui.add_space(4.0);

                ui.small(format!(
                    "{} {}",
                    i18n.tr("modal.remap_palette.palette_colors"),
                    self.palette_count
                ));
                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    ui.label(i18n.tr("modal.remap_palette.dither"));
                    egui::ComboBox::from_id_salt("remap_palette_dither_combo")
                        .selected_text(match self.dither {
                            PaletteDitherMode::None => i18n.tr("context.gradient_dither_none"),
                            PaletteDitherMode::Bayer2x2 => i18n.tr("context.gradient_dither_bayer2"),
                            PaletteDitherMode::Bayer4x4 => i18n.tr("context.gradient_dither_bayer4"),
                            PaletteDitherMode::Bayer8x8 => i18n.tr("context.gradient_dither_bayer8"),
                            PaletteDitherMode::FloydSteinberg => i18n.tr("context.gradient_dither_fs"),
                            PaletteDitherMode::Atkinson => i18n.tr("context.gradient_dither_atkinson"),
                            PaletteDitherMode::Burkes => i18n.tr("context.gradient_dither_burkes"),
                            PaletteDitherMode::SierraLite => i18n.tr("context.gradient_dither_sierra_lite"),
                            PaletteDitherMode::Stucki => i18n.tr("context.gradient_dither_stucki"),
                            PaletteDitherMode::BlueNoise => i18n.tr("context.gradient_dither_blue_noise"),
                            PaletteDitherMode::Scanline => i18n.tr("context.gradient_dither_scanline"),
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut self.dither,
                                PaletteDitherMode::None,
                                i18n.tr("context.gradient_dither_none"),
                            );
                            ui.selectable_value(
                                &mut self.dither,
                                PaletteDitherMode::Bayer2x2,
                                i18n.tr("context.gradient_dither_bayer2"),
                            );
                            ui.selectable_value(
                                &mut self.dither,
                                PaletteDitherMode::Bayer4x4,
                                i18n.tr("context.gradient_dither_bayer4"),
                            );
                            ui.selectable_value(
                                &mut self.dither,
                                PaletteDitherMode::Bayer8x8,
                                i18n.tr("context.gradient_dither_bayer8"),
                            );
                            ui.selectable_value(
                                &mut self.dither,
                                PaletteDitherMode::FloydSteinberg,
                                i18n.tr("context.gradient_dither_fs"),
                            );
                            ui.selectable_value(
                                &mut self.dither,
                                PaletteDitherMode::Atkinson,
                                i18n.tr("context.gradient_dither_atkinson"),
                            );
                            ui.selectable_value(
                                &mut self.dither,
                                PaletteDitherMode::Burkes,
                                i18n.tr("context.gradient_dither_burkes"),
                            );
                            ui.selectable_value(
                                &mut self.dither,
                                PaletteDitherMode::SierraLite,
                                i18n.tr("context.gradient_dither_sierra_lite"),
                            );
                            ui.selectable_value(
                                &mut self.dither,
                                PaletteDitherMode::Stucki,
                                i18n.tr("context.gradient_dither_stucki"),
                            );
                            ui.selectable_value(
                                &mut self.dither,
                                PaletteDitherMode::BlueNoise,
                                i18n.tr("context.gradient_dither_blue_noise"),
                            );
                            ui.selectable_value(
                                &mut self.dither,
                                PaletteDitherMode::Scanline,
                                i18n.tr("context.gradient_dither_scanline"),
                            );
                        });
                });

                if self.dither != PaletteDitherMode::None {
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label(i18n.tr("modal.remap_palette.dither_strength"));
                        ui.add(egui::Slider::new(&mut self.dither_strength, 1.0..=64.0).suffix(" px"));
                    });
                }

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(4.0);

                // Scope checkboxes
                ui.checkbox(&mut self.all_frames, i18n.tr("modal.remap_palette.all_frames"));

                if self.has_selection {
                    ui.checkbox(
                        &mut self.in_selection_only,
                        i18n.tr("modal.remap_palette.selection_only"),
                    );
                }
                ui.checkbox(&mut self.preview, i18n.tr("modal.preview"));

                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let btn_w = 166.0;
                    if ui
                        .add_sized(
                            [btn_w, 28.0],
                            egui::Button::new(
                                RichText::new(format!("{FA_CHECK} {}", i18n.tr("modal.remap_palette.apply"))).strong(),
                            ),
                        )
                        .clicked()
                    {
                        triggered = Some(RemapPaletteAction {
                            dither: self.dither,
                            dither_strength: self.dither_strength,
                            all_frames: self.all_frames,
                            in_selection_only: self.in_selection_only && self.has_selection,
                        });
                        close_requested = true;
                    }

                    if ui
                        .add_sized(
                            [btn_w, 28.0],
                            egui::Button::new(
                                RichText::new(format!("{FA_CLOSE} {}", i18n.tr("modal.modify_sel.cancel"))).strong(),
                            ),
                        )
                        .clicked()
                    {
                        close_requested = true;
                    }
                });
            });

        self.open = window_open && !close_requested;
        triggered
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct BakeSketchAction {
    pub settings: BakeSketchSettings,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExtractPaletteAction {
    Apply {
        colors: Vec<[u8; 4]>,
        append: bool,
    },
    Cancel,
}

pub struct ExtractPaletteModalState {
    pub open: bool,
    pub source_name: String,
    pub image_dims: (u32, u32),
    pub color_limit: usize,
    pub algorithm: PaletteExtractAlgorithm,
    pub append_mode: bool,
    pub ignore_transparent: bool,

    occurrences: Vec<ColorOccurrence>,
    occurrence_map: std::collections::HashMap<[u8; 4], u32>,
    total_pixels: usize,
    source_image: Option<RgbaImage>,

    pub cached_palette: Vec<[u8; 4]>,
    is_dirty: bool,
}

impl Default for ExtractPaletteModalState {
    fn default() -> Self {
        Self {
            open: false,
            source_name: String::new(),
            image_dims: (0, 0),
            color_limit: 64,
            algorithm: PaletteExtractAlgorithm::MostFrequent,
            append_mode: false,
            ignore_transparent: true,
            occurrences: Vec::new(),
            occurrence_map: std::collections::HashMap::new(),
            total_pixels: 0,
            source_image: None,
            cached_palette: Vec::new(),
            is_dirty: false,
        }
    }
}

impl ExtractPaletteModalState {
    pub fn open_with(&mut self, source_name: String, image: &RgbaImage, preferred_limit: usize) {
        self.open = true;
        self.source_name = source_name;
        self.image_dims = (image.width(), image.height());
        self.total_pixels = (image.width() as usize) * (image.height() as usize);
        self.color_limit = preferred_limit.clamp(2, 1024);
        self.algorithm = PaletteExtractAlgorithm::MostFrequent;
        self.append_mode = false;
        self.ignore_transparent = true;
        self.source_image = Some(image.clone());

        self.rebuild_occurrences();
    }

    pub fn rebuild_occurrences(&mut self) {
        if let Some(img) = &self.source_image {
            self.occurrences = extract_color_occurrences(img, self.ignore_transparent);
            self.occurrence_map = self.occurrences.iter().map(|o| (o.color, o.count)).collect();
        } else {
            self.occurrences.clear();
            self.occurrence_map.clear();
        }
        self.recompute();
    }

    pub fn recompute(&mut self) {
        self.cached_palette = extract_palette_from_occurrences(
            &self.occurrences,
            self.color_limit,
            self.algorithm,
        );
        self.is_dirty = false;
    }

    pub fn show(&mut self, ctx: &Context, i18n: &I18n) -> Option<ExtractPaletteAction> {
        if !self.open {
            return None;
        }

        let mut triggered = None;
        let mut window_open = self.open;
        let mut close_requested = false;

        Window::new(format!("{FA_MAGIC_WAND} {}", i18n.tr("modal.extract_palette.title")))
            .open(&mut window_open)
            .collapsible(false)
            .resizable(false)
            .default_width(430.0)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.viewport_rect().center())
            .constrain(true)
            .show(ctx, |ui| {
                ui.set_width(430.0);

                // Source summary line
                ui.horizontal(|ui| {
                    ui.label(RichText::new(i18n.tr("modal.extract_palette.source")).strong());
                    ui.label(&self.source_name);
                    ui.small(format!("({}×{} px)", self.image_dims.0, self.image_dims.1));
                });

                let total_px = self.total_pixels.max(1);
                let pixels_label = i18n.tr("modal.extract_palette.total_pixels")
                    .replace("{count}", &self.total_pixels.to_string());
                ui.small(format!(
                    "{} {} ({})",
                    i18n.tr("modal.extract_palette.unique_found"),
                    self.occurrences.len(),
                    pixels_label,
                ));

                ui.add_space(6.0);

                // Algorithm ComboBox
                ui.horizontal(|ui| {
                    ui.label(i18n.tr("modal.extract_palette.algorithm"));
                    let current_text = match self.algorithm {
                        PaletteExtractAlgorithm::MostFrequent => i18n.tr("modal.extract_palette.algo_frequent"),
                        PaletteExtractAlgorithm::MedianCut => i18n.tr("modal.extract_palette.algo_median_cut"),
                        PaletteExtractAlgorithm::PerceptualDiversity => i18n.tr("modal.extract_palette.algo_diversity"),
                        PaletteExtractAlgorithm::FirstAppearance => i18n.tr("modal.extract_palette.algo_appearance"),
                    };
                    egui::ComboBox::from_id_salt("extract_palette_algo_combo")
                        .selected_text(current_text)
                        .width(230.0)
                        .show_ui(ui, |ui| {
                            if ui.selectable_value(
                                &mut self.algorithm,
                                PaletteExtractAlgorithm::MostFrequent,
                                i18n.tr("modal.extract_palette.algo_frequent"),
                            ).clicked() {
                                self.is_dirty = true;
                            }
                            if ui.selectable_value(
                                &mut self.algorithm,
                                PaletteExtractAlgorithm::MedianCut,
                                i18n.tr("modal.extract_palette.algo_median_cut"),
                            ).clicked() {
                                self.is_dirty = true;
                            }
                            if ui.selectable_value(
                                &mut self.algorithm,
                                PaletteExtractAlgorithm::PerceptualDiversity,
                                i18n.tr("modal.extract_palette.algo_diversity"),
                            ).clicked() {
                                self.is_dirty = true;
                            }
                            if ui.selectable_value(
                                &mut self.algorithm,
                                PaletteExtractAlgorithm::FirstAppearance,
                                i18n.tr("modal.extract_palette.algo_appearance"),
                            ).clicked() {
                                self.is_dirty = true;
                            }
                        });
                });

                ui.add_space(4.0);

                // Color Limit Slider & Presets
                ui.horizontal(|ui| {
                    ui.label(i18n.tr("modal.extract_palette.limit"));
                    let slider = egui::Slider::new(&mut self.color_limit, 2..=1024)
                        .logarithmic(true);
                    if ui.add(slider).changed() {
                        self.is_dirty = true;
                    }
                });

                ui.horizontal(|ui| {
                    ui.small(i18n.tr("modal.extract_palette.quick_limits"));
                    for &preset in &[16, 32, 64, 128, 256, 512, 1024] {
                        let is_active = self.color_limit == preset;
                        let btn_text = preset.to_string();
                        let btn = egui::Button::new(btn_text).small();
                        let btn = if is_active {
                            btn.fill(ui.visuals().widgets.active.bg_fill)
                        } else {
                            btn
                        };
                        if ui.add(btn).clicked() {
                            self.color_limit = preset;
                            self.is_dirty = true;
                        }
                    }
                });

                ui.add_space(4.0);

                // Checkboxes & Modes
                ui.horizontal(|ui| {
                    if ui.checkbox(&mut self.ignore_transparent, i18n.tr("modal.extract_palette.ignore_transparent")).changed() {
                        self.rebuild_occurrences();
                    }
                });

                ui.horizontal(|ui| {
                    ui.radio_value(&mut self.append_mode, false, i18n.tr("modal.extract_palette.mode_replace"));
                    ui.radio_value(&mut self.append_mode, true, i18n.tr("modal.extract_palette.mode_append"));
                });

                // Recompute if dirty
                if self.is_dirty {
                    self.recompute();
                }

                ui.add_space(6.0);

                // Preview section
                ui.label(
                    RichText::new(format!(
                        "{} ({} / {})",
                        i18n.tr("modal.extract_palette.preview"),
                        self.cached_palette.len(),
                        self.color_limit
                    ))
                    .strong(),
                );

                egui::Frame::canvas(ui.style())
                    .fill(ui.visuals().extreme_bg_color)
                    .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
                    .corner_radius(4.0)
                    .inner_margin(egui::Margin::same(6))
                    .show(ui, |ui| {
                        let occ_map = &self.occurrence_map;
                        egui::ScrollArea::vertical()
                            .max_height(140.0)
                            .auto_shrink([false, true])
                            .show(ui, |ui| {
                                ui.horizontal_wrapped(|ui| {
                                    ui.spacing_mut().item_spacing = Vec2::splat(3.0);
                                    for (idx, color) in self.cached_palette.iter().enumerate() {
                                        let [r, g, b, a] = *color;
                                        let c32 = Color32::from_rgba_unmultiplied(r, g, b, a);
                                        let (rect, resp) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
                                        ui.painter().rect_filled(rect, 2.0, c32);
                                        ui.painter().rect_stroke(
                                            rect,
                                            2.0,
                                            Stroke::new(1.0, ui.visuals().widgets.noninteractive.bg_stroke.color),
                                            StrokeKind::Inside,
                                        );

                                        let occ_count = occ_map.get(color).copied().unwrap_or(0);
                                        let pct = (occ_count as f64 / total_px as f64) * 100.0;
                                        resp.on_hover_text(format!(
                                            "#{:02X}{:02X}{:02X}\n#{} — {} px ({:.1}%)",
                                            r, g, b, idx + 1, occ_count, pct
                                        ));
                                    }
                                });
                            });
                    });

                ui.add_space(10.0);

                // Action buttons
                ui.horizontal(|ui| {
                    let count_word = i18n
                        .tr("panel.palette.colors_count")
                        .trim_end_matches(':')
                        .trim()
                        .to_lowercase();
                    let sel_bg = ui.visuals().selection.bg_fill;
                    let apply_btn = egui::Button::new(
                        RichText::new(format!(
                            "{FA_CHECK} {} ({} {})",
                            i18n.tr("modal.extract_palette.apply"),
                            self.cached_palette.len(),
                            count_word
                        ))
                        .strong()
                        .color(crate::theme::contrast_fg(sel_bg, Color32::WHITE)),
                    )
                    .fill(sel_bg);

                    ui.add_enabled_ui(!self.cached_palette.is_empty(), |ui| {
                        if ui.add_sized([200.0, 26.0], apply_btn).clicked() {
                            triggered = Some(ExtractPaletteAction::Apply {
                                colors: self.cached_palette.clone(),
                                append: self.append_mode,
                            });
                            close_requested = true;
                        }
                    });

                    if ui.add_sized([100.0, 26.0], egui::Button::new(format!("{FA_CLOSE} {}", i18n.tr("modal.extract_palette.cancel")))).clicked() {
                        triggered = Some(ExtractPaletteAction::Cancel);
                        close_requested = true;
                    }
                });

                if !self.cached_palette.is_empty()
                    && !ui.ctx().egui_wants_keyboard_input()
                    && ui.input(|i| i.key_pressed(egui::Key::Enter))
                {
                    triggered = Some(ExtractPaletteAction::Apply {
                        colors: self.cached_palette.clone(),
                        append: self.append_mode,
                    });
                    close_requested = true;
                }
                if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    triggered = Some(ExtractPaletteAction::Cancel);
                    close_requested = true;
                }
            });

        if !window_open || close_requested {
            self.close();
        }

        triggered
    }

    pub fn close(&mut self) {
        self.open = false;
        self.source_image = None;
        self.occurrences.clear();
        self.occurrence_map.clear();
    }
}

pub struct BakeSketchModalState {
    pub open: bool,
    pub settings: BakeSketchSettings,
    pub selected_preset_index: usize,
    pub has_selection: bool,
    pub active_palette_colors: Vec<[u8; 4]>,
    pub preview: bool,
    pub detected_bg_pixelated: Option<[u8; 3]>,
    pub detected_bg_original: Option<[u8; 3]>,
    pub active_layer_has_pixels: bool,
}

impl Default for BakeSketchModalState {
    fn default() -> Self {
        Self {
            open: false,
            settings: BakeSketchSettings::default(),
            selected_preset_index: 0,
            has_selection: false,
            active_palette_colors: Vec::new(),
            preview: true,
            detected_bg_pixelated: None,
            detected_bg_original: None,
            active_layer_has_pixels: false,
        }
    }
}

impl BakeSketchModalState {
    #[allow(clippy::too_many_arguments)]
    pub fn open_with(
        &mut self,
        has_selection: bool,
        active_palette: &[[u8; 4]],
        _lock_alpha: bool,
        batch_mode: bool,
        detected_bg_pixelated: Option<[u8; 3]>,
        detected_bg_original: Option<[u8; 3]>,
        active_layer_has_pixels: bool,
    ) {
        self.open = true;
        self.has_selection = has_selection;
        self.settings.in_selection_only = has_selection;
        self.settings.lock_alpha = false;
        self.settings.all_frames = batch_mode;
        self.active_palette_colors = active_palette.to_vec();
        self.preview = true;
        self.detected_bg_pixelated = detected_bg_pixelated;
        self.detected_bg_original = detected_bg_original;
        self.active_layer_has_pixels = active_layer_has_pixels;
        let chosen_bg = match self.settings.bg_target {
            BackgroundRemovalTarget::Pixelated => detected_bg_pixelated,
            BackgroundRemovalTarget::Original => detected_bg_original,
        };
        if let Some(bg) = chosen_bg {
            self.settings.bg_color = bg;
        }
    }

    pub fn show(&mut self, ctx: &Context, i18n: &I18n) -> Option<BakeSketchAction> {
        if !self.open {
            return None;
        }
        let mut triggered = None;
        let mut window_open = self.open;
        let mut close_requested = false;

        Window::new(i18n.tr("modal.bake_sketch.title"))
            .open(&mut window_open)
            .collapsible(false)
            .resizable(false)
            .movable(true)
            .default_width(430.0)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.viewport_rect().center())
            .constrain(true)
            .show(ctx, |ui| {
                ui.set_width(430.0);
                ui.label(i18n.tr("modal.bake_sketch.prompt"));
                ui.add_space(4.0);

                egui::ScrollArea::vertical().max_height(480.0).show(ui, |ui| {
                    // 1. Palette Section
                    ui.group(|ui| {
                        ui.set_width(ui.available_width());
                        ui.label(RichText::new(i18n.tr("modal.bake_sketch.palette_section")).strong());
                        ui.add_space(2.0);

                        ui.horizontal(|ui| {
                            ui.label(i18n.tr("panel.palette.title"));
                            egui::ComboBox::from_id_salt("bake_sketch_palette_source_combo")
                                .selected_text(match self.settings.palette_source {
                                    BakePaletteSource::ActivePalette => i18n.tr("modal.bake_sketch.palette_active"),
                                    BakePaletteSource::Predefined(_) => i18n.tr("modal.bake_sketch.palette_preset"),
                                    BakePaletteSource::OriginalColors => i18n.tr("modal.bake_sketch.palette_original"),
                                })
                                .show_ui(ui, |ui| {
                                    if ui.selectable_label(
                                        matches!(self.settings.palette_source, BakePaletteSource::ActivePalette),
                                        i18n.tr("modal.bake_sketch.palette_active"),
                                    ).clicked() {
                                        self.settings.palette_source = BakePaletteSource::ActivePalette;
                                    }
                                    if ui.selectable_label(
                                        matches!(self.settings.palette_source, BakePaletteSource::Predefined(_)),
                                        i18n.tr("modal.bake_sketch.palette_preset"),
                                    ).clicked() {
                                        self.settings.palette_source = BakePaletteSource::Predefined(self.selected_preset_index);
                                    }
                                    if ui.selectable_label(
                                        matches!(self.settings.palette_source, BakePaletteSource::OriginalColors),
                                        i18n.tr("modal.bake_sketch.palette_original"),
                                    ).clicked() {
                                        self.settings.palette_source = BakePaletteSource::OriginalColors;
                                    }
                                });
                        });

                        if let BakePaletteSource::Predefined(_) = self.settings.palette_source {
                            ui.add_space(2.0);
                            ui.horizontal(|ui| {
                                ui.label(i18n.tr("modal.new_project.palette_preset"));
                                let preset_idx = self.selected_preset_index.min(PREDEFINED_PALETTES.len().saturating_sub(1));
                                egui::ComboBox::from_id_salt("bake_sketch_preset_combo")
                                    .selected_text(PREDEFINED_PALETTES[preset_idx].name)
                                    .show_ui(ui, |ui| {
                                        for (idx, p) in PREDEFINED_PALETTES.iter().enumerate() {
                                            if ui.selectable_value(&mut self.selected_preset_index, idx, p.name).clicked() {
                                                self.settings.palette_source = BakePaletteSource::Predefined(idx);
                                            }
                                        }
                                    });
                            });
                            ui.checkbox(&mut self.settings.set_as_active_palette, i18n.tr("modal.bake_sketch.set_as_active"));
                        }

                        // Render swatches strip cleanly aligned with parent width
                        let colors_to_show: Vec<[u8; 4]> = match self.settings.palette_source {
                            BakePaletteSource::ActivePalette => self.active_palette_colors.clone(),
                            BakePaletteSource::Predefined(_) => {
                                let idx = self.selected_preset_index.min(PREDEFINED_PALETTES.len().saturating_sub(1));
                                PREDEFINED_PALETTES[idx].to_rgba_vec()
                            }
                            BakePaletteSource::OriginalColors => Vec::new(),
                        };

                        if !colors_to_show.is_empty() {
                            ui.add_space(4.0);
                            let avail_w = ui.available_width().max(100.0);
                            let swatch_size = 14.0;
                            let spacing = 2.0;
                            let max_fit = ((avail_w + spacing) / (swatch_size + spacing)).floor().max(1.0) as usize;
                            let per_row = max_fit.min(16);
                            for chunk in colors_to_show.iter().take(64).collect::<Vec<_>>().chunks(per_row) {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing = vec2(spacing, spacing);
                                    for &&[r, g, b, a] in chunk {
                                        let (rect, _) = ui.allocate_exact_size(vec2(swatch_size, swatch_size), Sense::hover());
                                        ui.painter().rect_filled(rect, 2.0, Color32::from_rgba_unmultiplied(r, g, b, a));
                                        ui.painter().rect_stroke(rect, 2.0, Stroke::new(1.0, Color32::from_black_alpha(80)), StrokeKind::Inside);
                                    }
                                });
                            }
                        }
                    });

                    ui.add_space(6.0);

                    // 2. Dithering Section (including Protect Outlines)
                    ui.group(|ui| {
                        ui.set_width(ui.available_width());
                        ui.label(RichText::new(i18n.tr("modal.bake_sketch.dither_section")).strong());
                        ui.add_space(2.0);

                        ui.horizontal(|ui| {
                            ui.label(i18n.tr("modal.remap_palette.dither"));
                            egui::ComboBox::from_id_salt("bake_sketch_dither_combo")
                                .selected_text(match self.settings.dither_mode {
                                    PaletteDitherMode::None => i18n.tr("context.gradient_dither_none"),
                                    PaletteDitherMode::Bayer2x2 => i18n.tr("context.gradient_dither_bayer2"),
                                    PaletteDitherMode::Bayer4x4 => i18n.tr("context.gradient_dither_bayer4"),
                                    PaletteDitherMode::Bayer8x8 => i18n.tr("context.gradient_dither_bayer8"),
                                    PaletteDitherMode::FloydSteinberg => i18n.tr("context.gradient_dither_fs"),
                                    PaletteDitherMode::Atkinson => i18n.tr("context.gradient_dither_atkinson"),
                                    PaletteDitherMode::Burkes => i18n.tr("context.gradient_dither_burkes"),
                                    PaletteDitherMode::SierraLite => i18n.tr("context.gradient_dither_sierra_lite"),
                                    PaletteDitherMode::Stucki => i18n.tr("context.gradient_dither_stucki"),
                                    PaletteDitherMode::BlueNoise => i18n.tr("context.gradient_dither_blue_noise"),
                                    PaletteDitherMode::Scanline => i18n.tr("context.gradient_dither_scanline"),
                                })
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(
                                        &mut self.settings.dither_mode,
                                        PaletteDitherMode::None,
                                        i18n.tr("context.gradient_dither_none"),
                                    );
                                    ui.selectable_value(
                                        &mut self.settings.dither_mode,
                                        PaletteDitherMode::Bayer2x2,
                                        i18n.tr("context.gradient_dither_bayer2"),
                                    );
                                    ui.selectable_value(
                                        &mut self.settings.dither_mode,
                                        PaletteDitherMode::Bayer4x4,
                                        i18n.tr("context.gradient_dither_bayer4"),
                                    );
                                    ui.selectable_value(
                                        &mut self.settings.dither_mode,
                                        PaletteDitherMode::Bayer8x8,
                                        i18n.tr("context.gradient_dither_bayer8"),
                                    );
                                    ui.selectable_value(
                                        &mut self.settings.dither_mode,
                                        PaletteDitherMode::FloydSteinberg,
                                        i18n.tr("context.gradient_dither_fs"),
                                    );
                                    ui.selectable_value(
                                        &mut self.settings.dither_mode,
                                        PaletteDitherMode::Atkinson,
                                        i18n.tr("context.gradient_dither_atkinson"),
                                    );
                                    ui.selectable_value(
                                        &mut self.settings.dither_mode,
                                        PaletteDitherMode::Burkes,
                                        i18n.tr("context.gradient_dither_burkes"),
                                    );
                                    ui.selectable_value(
                                        &mut self.settings.dither_mode,
                                        PaletteDitherMode::SierraLite,
                                        i18n.tr("context.gradient_dither_sierra_lite"),
                                    );
                                    ui.selectable_value(
                                        &mut self.settings.dither_mode,
                                        PaletteDitherMode::Stucki,
                                        i18n.tr("context.gradient_dither_stucki"),
                                    );
                                    ui.selectable_value(
                                        &mut self.settings.dither_mode,
                                        PaletteDitherMode::BlueNoise,
                                        i18n.tr("context.gradient_dither_blue_noise"),
                                    );
                                    ui.selectable_value(
                                        &mut self.settings.dither_mode,
                                        PaletteDitherMode::Scanline,
                                        i18n.tr("context.gradient_dither_scanline"),
                                    );
                                });
                        });

                        if self.settings.dither_mode != PaletteDitherMode::None {
                            ui.add_space(2.0);
                            ui.horizontal(|ui| {
                                ui.label(i18n.tr("modal.bake_sketch.dither_strength"));
                                ui.add(egui::Slider::new(&mut self.settings.dither_strength, 1.0..=100.0).suffix(" %"));
                            });

                            ui.checkbox(
                                &mut self.settings.edge_protection,
                                i18n.tr("modal.bake_sketch.edge_protection"),
                            )
                            .on_hover_text(i18n.tr("modal.bake_sketch.edge_protection_tooltip"));
                        }
                    });

                    ui.add_space(6.0);

                    // 3. Background Removal Section (Chroma Key)
                    ui.group(|ui| {
                        ui.set_width(ui.available_width());
                        ui.label(RichText::new(i18n.tr("modal.bake_sketch.bg_removal_section")).strong());
                        ui.add_space(2.0);

                        ui.checkbox(
                            &mut self.settings.remove_background,
                            i18n.tr("modal.bake_sketch.remove_bg"),
                        );

                        if self.settings.remove_background {
                            ui.add_space(3.0);
                            ui.horizontal(|ui| {
                                ui.label(i18n.tr("modal.bake_sketch.bg_source"));
                                if ui.selectable_label(
                                    matches!(self.settings.bg_target, BackgroundRemovalTarget::Pixelated),
                                    i18n.tr("modal.bake_sketch.bg_source_pixelated"),
                                ).clicked() {
                                    self.settings.bg_target = BackgroundRemovalTarget::Pixelated;
                                    if let Some(bg) = self.detected_bg_pixelated {
                                        self.settings.bg_color = bg;
                                    }
                                }
                                if ui.selectable_label(
                                    matches!(self.settings.bg_target, BackgroundRemovalTarget::Original),
                                    i18n.tr("modal.bake_sketch.bg_source_original"),
                                ).clicked() {
                                    self.settings.bg_target = BackgroundRemovalTarget::Original;
                                    if let Some(bg) = self.detected_bg_original {
                                        self.settings.bg_color = bg;
                                    }
                                }
                            });

                            ui.add_space(2.0);
                            ui.horizontal(|ui| {
                                ui.label(i18n.tr("modal.bake_sketch.bg_color"));
                                let (rect, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
                                ui.painter().rect_filled(
                                    rect,
                                    2.0,
                                    Color32::from_rgb(self.settings.bg_color[0], self.settings.bg_color[1], self.settings.bg_color[2]),
                                );
                                ui.painter().rect_stroke(rect, 2.0, Stroke::new(1.0, Color32::from_black_alpha(120)), StrokeKind::Inside);

                                if ui.button(i18n.tr("modal.bake_sketch.bg_auto_detect")).clicked() {
                                    match self.settings.bg_target {
                                        BackgroundRemovalTarget::Pixelated => {
                                            if let Some(bg) = self.detected_bg_pixelated {
                                                let active_pal = match self.settings.palette_source {
                                                    BakePaletteSource::ActivePalette => self.active_palette_colors.clone(),
                                                    BakePaletteSource::Predefined(_) => {
                                                        let idx = self.selected_preset_index.min(PREDEFINED_PALETTES.len().saturating_sub(1));
                                                        PREDEFINED_PALETTES[idx].to_rgba_vec()
                                                    }
                                                    BakePaletteSource::OriginalColors => Vec::new(),
                                                };
                                                let final_bg = if !active_pal.is_empty() {
                                                    let snapped = crate::model::palette::nearest_palette_color_rgb([bg[0], bg[1], bg[2], 255], &active_pal);
                                                    [snapped[0], snapped[1], snapped[2]]
                                                } else {
                                                    bg
                                                };
                                                self.settings.bg_color = final_bg;
                                            }
                                        }
                                        BackgroundRemovalTarget::Original => {
                                            if let Some(bg) = self.detected_bg_original {
                                                self.settings.bg_color = bg;
                                            }
                                        }
                                    }
                                }

                                ui.label(i18n.tr("modal.convolution.preset"));
                                for (col, label) in [
                                    ([0, 0, 0], "#000000".to_string()),
                                    ([255, 255, 255], "#FFFFFF".to_string()),
                                    ([0, 255, 0], i18n.tr("menu.view.bg_green").to_string()),
                                    ([255, 0, 255], i18n.tr("menu.view.bg_magenta").to_string()),
                                ] {
                                    let (r_box, resp) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::click());
                                    ui.painter().rect_filled(r_box, 2.0, Color32::from_rgb(col[0], col[1], col[2]));
                                    ui.painter().rect_stroke(r_box, 2.0, Stroke::new(1.0, Color32::from_black_alpha(100)), StrokeKind::Inside);
                                    if resp.on_hover_text(label).clicked() {
                                        self.settings.bg_color = col;
                                    }
                                }
                            });

                            ui.horizontal(|ui| {
                                ui.label(i18n.tr("modal.bake_sketch.bg_tolerance"));
                                ui.add(egui::Slider::new(&mut self.settings.bg_tolerance, 0..=128));
                            });

                            ui.horizontal(|ui| {
                                ui.label(i18n.tr("modal.bake_sketch.bg_mode"));
                                ui.selectable_value(
                                    &mut self.settings.bg_contiguous_only,
                                    true,
                                    i18n.tr("modal.bake_sketch.bg_mode_contiguous"),
                                );
                                ui.selectable_value(
                                    &mut self.settings.bg_contiguous_only,
                                    false,
                                    i18n.tr("modal.bake_sketch.bg_mode_everywhere"),
                                );
                            });
                        }
                    });

                    ui.add_space(6.0);

                    // 4. Color & Contrast Tuning Section
                    ui.group(|ui| {
                        ui.set_width(ui.available_width());
                        ui.label(RichText::new(i18n.tr("modal.bake_sketch.color_adj_section")).strong());
                        ui.add_space(2.0);

                        egui::Grid::new("bake_sketch_color_adj_grid")
                            .num_columns(2)
                            .min_col_width(0.0)
                            .spacing([8.0, 4.0])
                            .show(ui, |ui| {
                                for (label_key, val) in [
                                    ("modal.bake_sketch.brightness", &mut self.settings.brightness),
                                    ("modal.bake_sketch.contrast", &mut self.settings.contrast),
                                    ("modal.bake_sketch.saturation", &mut self.settings.saturation),
                                ] {
                                    ui.label(i18n.tr(label_key));
                                    ui.add(egui::Slider::new(val, -100..=100));
                                    ui.end_row();
                                }
                            });

                        if (self.settings.brightness != 0 || self.settings.contrast != 0 || self.settings.saturation != 0)
                            && ui.button(i18n.tr("modal.bake_sketch.reset_adjustments")).clicked()
                        {
                            self.settings.brightness = 0;
                            self.settings.contrast = 0;
                            self.settings.saturation = 0;
                        }
                    });

                    ui.add_space(6.0);

                    // 5. Precision & Sharp Lines Section
                    ui.group(|ui| {
                        ui.set_width(ui.available_width());
                        ui.label(RichText::new(i18n.tr("modal.bake_sketch.precision_section")).strong());
                        ui.add_space(2.0);

                        ui.checkbox(
                            &mut self.settings.crisp_pixels_and_lines,
                            i18n.tr("modal.bake_sketch.crisp_pixels"),
                        )
                        .on_hover_text(i18n.tr("modal.bake_sketch.crisp_pixels_tooltip"));

                        ui.horizontal(|ui| {
                            ui.label(i18n.tr("modal.bake_sketch.mode"));
                            egui::ComboBox::from_id_salt("bake_sketch_precision_mode_combo")
                                .selected_text(match self.settings.pixel_precision {
                                    PixelPrecisionMode::Dominant => i18n.tr("modal.bake_sketch.mode_dominant"),
                                    PixelPrecisionMode::Center => i18n.tr("modal.bake_sketch.mode_center"),
                                    PixelPrecisionMode::Average => i18n.tr("modal.bake_sketch.mode_average"),
                                    PixelPrecisionMode::Median => i18n.tr("modal.bake_sketch.mode_median"),
                                    PixelPrecisionMode::Contrast => i18n.tr("modal.bake_sketch.mode_contrast"),
                                    PixelPrecisionMode::MaxChroma => i18n.tr("modal.bake_sketch.mode_chroma"),
                                    PixelPrecisionMode::Gaussian => i18n.tr("modal.bake_sketch.mode_gaussian"),
                                })
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(
                                        &mut self.settings.pixel_precision,
                                        PixelPrecisionMode::Dominant,
                                        i18n.tr("modal.bake_sketch.mode_dominant"),
                                    );
                                    ui.selectable_value(
                                        &mut self.settings.pixel_precision,
                                        PixelPrecisionMode::Center,
                                        i18n.tr("modal.bake_sketch.mode_center"),
                                    );
                                    ui.selectable_value(
                                        &mut self.settings.pixel_precision,
                                        PixelPrecisionMode::Average,
                                        i18n.tr("modal.bake_sketch.mode_average"),
                                    );
                                    ui.selectable_value(
                                        &mut self.settings.pixel_precision,
                                        PixelPrecisionMode::Median,
                                        i18n.tr("modal.bake_sketch.mode_median"),
                                    );
                                    ui.selectable_value(
                                        &mut self.settings.pixel_precision,
                                        PixelPrecisionMode::Contrast,
                                        i18n.tr("modal.bake_sketch.mode_contrast"),
                                    );
                                    ui.selectable_value(
                                        &mut self.settings.pixel_precision,
                                        PixelPrecisionMode::MaxChroma,
                                        i18n.tr("modal.bake_sketch.mode_chroma"),
                                    );
                                    ui.selectable_value(
                                        &mut self.settings.pixel_precision,
                                        PixelPrecisionMode::Gaussian,
                                        i18n.tr("modal.bake_sketch.mode_gaussian"),
                                    );
                                });
                        });

                        ui.horizontal(|ui| {
                            ui.label(i18n.tr("modal.bake_sketch.alpha_threshold"));
                            ui.add(egui::Slider::new(&mut self.settings.alpha_threshold, 1..=255));
                        });
                    });

                    ui.add_space(6.0);

                    // 6. Post-Processing & Outlines Section
                    ui.group(|ui| {
                        ui.set_width(ui.available_width());
                        ui.label(RichText::new(i18n.tr("modal.bake_sketch.post_process_section")).strong());
                        ui.add_space(2.0);

                        ui.checkbox(
                            &mut self.settings.clean_orphan_pixels,
                            i18n.tr("modal.bake_sketch.clean_orphans"),
                        )
                        .on_hover_text(i18n.tr("modal.bake_sketch.clean_orphans_tooltip"));

                        ui.checkbox(
                            &mut self.settings.generate_outline,
                            i18n.tr("modal.bake_sketch.generate_outline"),
                        );
                    });

                    ui.add_space(6.0);

                    // 7. Destination & Scope Section
                    ui.group(|ui| {
                        ui.set_width(ui.available_width());
                        ui.label(RichText::new(i18n.tr("modal.bake_sketch.scope_section")).strong());
                        ui.add_space(2.0);

                        ui.checkbox(
                            &mut self.settings.lock_alpha,
                            i18n.tr("modal.bake_sketch.lock_alpha"),
                        );
                        if self.settings.lock_alpha && !self.active_layer_has_pixels {
                            ui.label(
                                RichText::new(format!("⚠️ {}", i18n.tr("modal.bake_sketch.lock_alpha_empty_tip")))
                                    .color(Color32::from_rgb(220, 140, 50))
                                    .small(),
                            );
                        }

                        ui.checkbox(&mut self.settings.all_frames, i18n.tr("modal.bake_sketch.all_frames"));
                        if self.has_selection {
                            ui.checkbox(&mut self.settings.in_selection_only, i18n.tr("modal.bake_sketch.selection_only"));
                        }
                        ui.checkbox(&mut self.preview, i18n.tr("modal.preview"));
                    });
                });

                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let btn_w = 202.0;
                    if ui
                        .add_sized(
                            [btn_w, 28.0],
                            egui::Button::new(
                                RichText::new(format!("{FA_CHECK} {}", i18n.tr("modal.bake_sketch.apply"))).strong(),
                            ),
                        )
                        .clicked()
                    {
                        triggered = Some(BakeSketchAction {
                            settings: self.settings.clone(),
                        });
                        close_requested = true;
                    }

                    if ui
                        .add_sized(
                            [btn_w, 28.0],
                            egui::Button::new(
                                RichText::new(format!("{FA_CLOSE} {}", i18n.tr("modal.modify_sel.cancel"))).strong(),
                            ),
                        )
                        .clicked()
                    {
                        close_requested = true;
                    }
                });

                if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    close_requested = true;
                }
            });

        self.open = window_open && !close_requested;
        triggered
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RotateAction {
    pub angle_deg: f32,
    pub algorithm: RotationAlgorithm,
    pub all_frames: bool,
    pub in_selection_only: bool,
}

pub struct RotateModalState {
    pub open: bool,
    pub angle_deg: f32,
    pub algorithm: RotationAlgorithm,
    pub all_frames: bool,
    pub in_selection_only: bool,
    pub has_selection: bool,
    pub preview: bool,
}

impl Default for RotateModalState {
    fn default() -> Self {
        Self {
            open: false,
            angle_deg: 45.0,
            algorithm: RotationAlgorithm::RotSprite,
            all_frames: false,
            in_selection_only: false,
            has_selection: false,
            preview: true,
        }
    }
}

impl RotateModalState {
    pub fn open_with(&mut self, has_selection: bool) {
        self.open = true;
        self.has_selection = has_selection;
        self.in_selection_only = has_selection;
        self.preview = true;
    }

    pub fn show(&mut self, ctx: &Context, i18n: &I18n) -> Option<RotateAction> {
        if !self.open {
            return None;
        }
        let mut triggered = None;
        let mut window_open = self.open;
        let mut close_requested = false;

        Window::new(i18n.tr("modal.rotate.title"))
            .open(&mut window_open)
            .collapsible(false)
            .resizable(false)
            .default_width(340.0)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.viewport_rect().center())
            .constrain(true)
            .show(ctx, |ui| {
                ui.set_width(340.0);
                ui.label(i18n.tr("modal.rotate.prompt"));
                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    ui.label(i18n.tr("modal.rotate.angle"));
                    ui.add(egui::DragValue::new(&mut self.angle_deg).range(-180.0..=180.0).suffix("°"));
                    ui.add(egui::Slider::new(&mut self.angle_deg, -180.0..=180.0).show_value(false));
                });

                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.small(i18n.tr("modal.rotate.quick"));
                    for &preset in &[-90.0, -45.0, -15.0, 15.0, 45.0, 90.0, 180.0] {
                        let text = format!("{:+0.0}°", preset);
                        if ui.small_button(text).clicked() {
                            self.angle_deg = preset;
                        }
                    }
                });

                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    ui.label(i18n.tr("modal.rotate.algorithm"));
                    egui::ComboBox::from_id_salt("rotate_algorithm_combo")
                        .selected_text(match self.algorithm {
                            RotationAlgorithm::RotSprite => i18n.tr("modal.rotate.rotsprite"),
                            RotationAlgorithm::NearestNeighbor => i18n.tr("modal.rotate.nearest"),
                        })
                        .show_ui(ui, |ui| {
                            for alg in RotationAlgorithm::ALL {
                                let label = match alg {
                                    RotationAlgorithm::RotSprite => i18n.tr("modal.rotate.rotsprite"),
                                    RotationAlgorithm::NearestNeighbor => i18n.tr("modal.rotate.nearest"),
                                };
                                ui.selectable_value(&mut self.algorithm, alg, label);
                            }
                        });
                });

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(4.0);

                // Scope checkboxes
                ui.checkbox(&mut self.all_frames, i18n.tr("modal.rotate.all_frames"));

                if self.has_selection {
                    ui.checkbox(
                        &mut self.in_selection_only,
                        i18n.tr("modal.rotate.selection_only"),
                    );
                }

                ui.checkbox(&mut self.preview, i18n.tr("modal.preview"));

                ui.add_space(12.0);
                let btn_w = (ui.available_width() - 8.0) * 0.5;
                ui.horizontal(|ui| {
                    if ui
                        .add_sized(
                            [btn_w, 28.0],
                            egui::Button::new(
                                RichText::new(format!("{FA_CHECK} {}", i18n.tr("modal.rotate.apply"))).strong(),
                            ),
                        )
                        .clicked()
                    {
                        triggered = Some(RotateAction {
                            angle_deg: self.angle_deg,
                            algorithm: self.algorithm,
                            all_frames: self.all_frames,
                            in_selection_only: self.in_selection_only && self.has_selection,
                        });
                        close_requested = true;
                    }

                    if ui
                        .add_sized(
                            [btn_w, 28.0],
                            egui::Button::new(
                                RichText::new(format!("{FA_CLOSE} {}", i18n.tr("modal.modify_sel.cancel"))).strong(),
                            ),
                        )
                        .clicked()
                    {
                        close_requested = true;
                    }
                });
            });

        self.open = window_open && !close_requested;
        triggered
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecoveryAction {
    Restore,
    Discard,
}

pub fn show_recovery_modal(
    ctx: &Context,
    i18n: &I18n,
    has_candidate: bool,
) -> Option<RecoveryAction> {
    if !has_candidate {
        return None;
    }
    let mut action = None;
    Window::new(i18n.tr("modal.recovery.title"))
        .collapsible(false)
        .resizable(false)
        .pivot(egui::Align2::CENTER_CENTER)
        .default_pos(ctx.viewport_rect().center())
        .constrain(true)
        .show(ctx, |ui| {
            ui.set_min_width(340.0);
            ui.vertical_centered(|ui| {
                ui.add_space(4.0);
                ui.label(i18n.tr("modal.recovery.prompt"));
                ui.add_space(14.0);
            });

            let btn_size = egui::vec2(130.0, 26.0);
            let spacing = 12.0;
            let total_btn_width = btn_size.x * 2.0 + spacing;
            let offset = ((ui.available_width() - total_btn_width) / 2.0).max(0.0);

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = spacing;
                ui.add_space(offset);
                if ui
                    .add_sized(
                        btn_size,
                        egui::Button::new(format!("{FA_RESET} {}", i18n.tr("modal.recovery.restore"))),
                    )
                    .clicked()
                {
                    action = Some(RecoveryAction::Restore);
                }
                if ui
                    .add_sized(
                        btn_size,
                        egui::Button::new(
                            egui::RichText::new(format!("{FA_TRASH} {}", i18n.tr("modal.recovery.discard")))
                                .color(Color32::from_rgb(240, 110, 110)),
                        ),
                    )
                    .clicked()
                {
                    action = Some(RecoveryAction::Discard);
                }
            });
            ui.add_space(4.0);
        });
    action
}

pub fn show_confirm_delete_frame_modal(
    ctx: &Context,
    i18n: &I18n,
    pending_frame: &mut Option<usize>,
) -> Option<usize> {
    let target_idx = (*pending_frame)?;
    let mut confirmed = None;
    let mut close = false;

    Window::new(i18n.tr("timeline.confirm_delete.title"))
        .collapsible(false)
        .resizable(false)
        .pivot(egui::Align2::CENTER_CENTER)
        .default_pos(ctx.viewport_rect().center())
        .constrain(true)
        .show(ctx, |ui| {
            ui.set_min_width(340.0);
            ui.vertical_centered(|ui| {
                ui.add_space(4.0);
                ui.label(format!(
                    "{} (#{})",
                    i18n.tr("timeline.confirm_delete.prompt"),
                    target_idx + 1
                ));
                ui.add_space(14.0);
            });

            let btn_size = egui::vec2(130.0, 26.0);
            let spacing = 12.0;
            let total_btn_width = btn_size.x * 2.0 + spacing;
            let offset = ((ui.available_width() - total_btn_width) / 2.0).max(0.0);

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = spacing;
                ui.add_space(offset);
                if ui
                    .add_sized(
                        btn_size,
                        egui::Button::new(
                            egui::RichText::new(format!("{FA_TRASH} {}", i18n.tr("timeline.confirm_delete.yes")))
                                .color(Color32::from_rgb(240, 110, 110)),
                        ),
                    )
                    .clicked()
                {
                    confirmed = Some(target_idx);
                    close = true;
                }
                if ui
                    .add_sized(
                        btn_size,
                        egui::Button::new(format!("{FA_CLOSE} {}", i18n.tr("timeline.confirm_delete.no"))),
                    )
                    .clicked()
                {
                    close = true;
                }
            });
            ui.add_space(4.0);

            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                close = true;
            }
        });

    if close {
        *pending_frame = None;
    }
    confirmed
}

pub fn show_confirm_delete_layer_modal(
    ctx: &Context,
    i18n: &I18n,
    pending_layer: &mut Option<(usize, String)>,
) -> Option<usize> {
    let (target_idx, layer_name) = pending_layer.as_ref()?.clone();
    let mut confirmed = None;
    let mut close = false;

    Window::new(i18n.tr("timeline.confirm_delete_layer.title"))
        .collapsible(false)
        .resizable(false)
        .pivot(egui::Align2::CENTER_CENTER)
        .default_pos(ctx.viewport_rect().center())
        .constrain(true)
        .show(ctx, |ui| {
            ui.set_min_width(340.0);
            ui.vertical_centered(|ui| {
                ui.add_space(4.0);
                ui.label(format!(
                    "{} «{}»?",
                    i18n.tr("timeline.confirm_delete_layer.prompt"),
                    layer_name
                ));
                ui.add_space(14.0);
            });

            let btn_size = egui::vec2(130.0, 26.0);
            let spacing = 12.0;
            let total_btn_width = btn_size.x * 2.0 + spacing;
            let offset = ((ui.available_width() - total_btn_width) / 2.0).max(0.0);

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = spacing;
                ui.add_space(offset);
                if ui
                    .add_sized(
                        btn_size,
                        egui::Button::new(
                            egui::RichText::new(format!(
                                "{FA_TRASH} {}",
                                i18n.tr("timeline.confirm_delete_layer.yes")
                            ))
                            .color(Color32::from_rgb(240, 110, 110)),
                        ),
                    )
                    .clicked()
                {
                    confirmed = Some(target_idx);
                    close = true;
                }
                if ui
                    .add_sized(
                        btn_size,
                        egui::Button::new(format!(
                            "{FA_CLOSE} {}",
                            i18n.tr("timeline.confirm_delete_layer.no")
                        )),
                    )
                    .clicked()
                {
                    close = true;
                }
            });
            ui.add_space(4.0);

            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                close = true;
            }
        });

    if close {
        *pending_layer = None;
    }
    confirmed
}

pub fn show_confirm_delete_skin_modal(
    ctx: &Context,
    i18n: &I18n,
    pending_skin: &mut Option<(usize, String)>,
) -> Option<usize> {
    let (target_idx, skin_name) = pending_skin.as_ref()?.clone();
    let mut confirmed = None;
    let mut close = false;

    Window::new(i18n.tr("panel.palette.confirm_del_skin.title"))
        .collapsible(false)
        .resizable(false)
        .pivot(egui::Align2::CENTER_CENTER)
        .default_pos(ctx.viewport_rect().center())
        .constrain(true)
        .show(ctx, |ui| {
            ui.set_min_width(340.0);
            ui.vertical_centered(|ui| {
                ui.add_space(4.0);
                ui.label(format!(
                    "{} \"{}\"?",
                    i18n.tr("panel.palette.confirm_del_skin.prompt"),
                    skin_name
                ));
                ui.add_space(14.0);
            });

            let btn_size = egui::vec2(130.0, 26.0);
            let spacing = 12.0;
            let total_btn_width = btn_size.x * 2.0 + spacing;
            let offset = ((ui.available_width() - total_btn_width) / 2.0).max(0.0);

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = spacing;
                ui.add_space(offset);
                if ui
                    .add_sized(
                        btn_size,
                        egui::Button::new(
                            egui::RichText::new(format!(
                                "{FA_TRASH} {}",
                                i18n.tr("panel.palette.confirm_del_skin.yes")
                            ))
                            .color(Color32::from_rgb(240, 110, 110)),
                        ),
                    )
                    .clicked()
                {
                    confirmed = Some(target_idx);
                    close = true;
                }
                if ui
                    .add_sized(
                        btn_size,
                        egui::Button::new(format!("{FA_CLOSE} {}", i18n.tr("timeline.confirm_delete.no"))),
                    )
                    .clicked()
                {
                    close = true;
                }
            });
            ui.add_space(4.0);

            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                close = true;
            }
        });

    if close {
        *pending_skin = None;
    }
    confirmed
}

pub fn show_confirm_delete_recent_modal(
    ctx: &Context,
    i18n: &I18n,
    pending_path: &mut Option<PathBuf>,
) -> Option<PathBuf> {
    let path = pending_path.as_ref()?.clone();
    let mut confirmed = None;
    let mut close = false;

    let filename = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("project");

    Window::new(i18n.tr("start.confirm_delete.title"))
        .collapsible(false)
        .resizable(false)
        .pivot(egui::Align2::CENTER_CENTER)
        .default_pos(ctx.viewport_rect().center())
        .constrain(true)
        .show(ctx, |ui| {
            ui.set_min_width(340.0);
            ui.vertical_centered(|ui| {
                ui.add_space(4.0);
                ui.label(format!(
                    "{} «{}»?",
                    i18n.tr("start.confirm_delete.prompt"),
                    filename
                ));
                ui.add_space(14.0);
            });

            let btn_size = egui::vec2(130.0, 26.0);
            let spacing = 12.0;
            let total_btn_width = btn_size.x * 2.0 + spacing;
            let offset = ((ui.available_width() - total_btn_width) / 2.0).max(0.0);

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = spacing;
                ui.add_space(offset);
                if ui
                    .add_sized(
                        btn_size,
                        egui::Button::new(
                            egui::RichText::new(format!("{FA_TRASH} {}", i18n.tr("start.confirm_delete.yes")))
                                .color(Color32::from_rgb(240, 110, 110)),
                        ),
                    )
                    .clicked()
                {
                    confirmed = Some(path.clone());
                    close = true;
                }
                if ui
                    .add_sized(
                        btn_size,
                        egui::Button::new(format!("{FA_CLOSE} {}", i18n.tr("timeline.confirm_delete.no"))),
                    )
                    .clicked()
                {
                    close = true;
                }
            });
            ui.add_space(4.0);

            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                close = true;
            }
        });

    if close {
        *pending_path = None;
    }
    confirmed
}

pub fn show_confirm_delete_palette_slot_modal(
    ctx: &Context,
    i18n: &I18n,
    pending_slot: &mut Option<(usize, [u8; 4])>,
) -> Option<usize> {
    let (slot_idx, color) = (*pending_slot)?;
    let mut confirmed = None;
    let mut close = false;

    let hex = crate::ui::color_picker::format_hex(color);

    Window::new(i18n.tr("panel.palette.confirm_del_slot.title"))
        .collapsible(false)
        .resizable(false)
        .pivot(egui::Align2::CENTER_CENTER)
        .default_pos(ctx.viewport_rect().center())
        .constrain(true)
        .show(ctx, |ui| {
            ui.set_min_width(340.0);
            ui.vertical_centered(|ui| {
                ui.add_space(4.0);
                ui.label(format!(
                    "{} #{} ({})?",
                    i18n.tr("panel.palette.confirm_del_slot.prompt"),
                    slot_idx + 1,
                    hex
                ));
                ui.add_space(14.0);
            });

            let btn_size = egui::vec2(130.0, 26.0);
            let spacing = 12.0;
            let total_btn_width = btn_size.x * 2.0 + spacing;
            let offset = ((ui.available_width() - total_btn_width) / 2.0).max(0.0);

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = spacing;
                ui.add_space(offset);
                if ui
                    .add_sized(
                        btn_size,
                        egui::Button::new(
                            egui::RichText::new(format!(
                                "{FA_TRASH} {}",
                                i18n.tr("panel.palette.confirm_del_slot.yes")
                            ))
                            .color(Color32::from_rgb(240, 110, 110)),
                        ),
                    )
                    .clicked()
                {
                    confirmed = Some(slot_idx);
                    close = true;
                }
                if ui
                    .add_sized(
                        btn_size,
                        egui::Button::new(format!("{FA_CLOSE} {}", i18n.tr("timeline.confirm_delete.no"))),
                    )
                    .clicked()
                {
                    close = true;
                }
            });
            ui.add_space(4.0);

            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                close = true;
            }
        });

    if close {
        *pending_slot = None;
    }
    confirmed
}

pub fn show_confirm_delete_pivot_point_modal(
    ctx: &Context,
    i18n: &I18n,
    pending_pt: &mut Option<(usize, String)>,
) -> Option<usize> {
    let (target_idx, pt_name) = pending_pt.as_ref()?.clone();
    let mut confirmed = None;
    let mut close = false;

    Window::new(i18n.tr("panel.pivot.confirm_del.title"))
        .collapsible(false)
        .resizable(false)
        .pivot(egui::Align2::CENTER_CENTER)
        .default_pos(ctx.viewport_rect().center())
        .constrain(true)
        .show(ctx, |ui| {
            ui.set_min_width(340.0);
            ui.vertical_centered(|ui| {
                ui.add_space(4.0);
                ui.label(format!(
                    "{} «{}»?",
                    i18n.tr("panel.pivot.confirm_del.prompt"),
                    pt_name
                ));
                ui.add_space(14.0);
            });

            let btn_size = egui::vec2(130.0, 26.0);
            let spacing = 12.0;
            let total_btn_width = btn_size.x * 2.0 + spacing;
            let offset = ((ui.available_width() - total_btn_width) / 2.0).max(0.0);

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = spacing;
                ui.add_space(offset);
                if ui
                    .add_sized(
                        btn_size,
                        egui::Button::new(
                            egui::RichText::new(format!(
                                "{FA_TRASH} {}",
                                i18n.tr("panel.pivot.confirm_del.yes")
                            ))
                            .color(Color32::from_rgb(240, 110, 110)),
                        ),
                    )
                    .clicked()
                {
                    confirmed = Some(target_idx);
                    close = true;
                }
                if ui
                    .add_sized(
                        btn_size,
                        egui::Button::new(format!("{FA_CLOSE} {}", i18n.tr("timeline.confirm_delete.no"))),
                    )
                    .clicked()
                {
                    close = true;
                }
            });
            ui.add_space(4.0);

            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                close = true;
            }
        });

    if close {
        *pending_pt = None;
    }
    confirmed
}

pub fn show_confirm_delete_tag_modal(
    ctx: &Context,
    i18n: &I18n,
    pending_tag: &mut Option<(usize, String)>,
) -> Option<usize> {
    let (target_idx, tag_name) = pending_tag.as_ref()?.clone();
    let mut confirmed = None;
    let mut close = false;

    Window::new(i18n.tr("timeline.confirm_del_tag.title"))
        .collapsible(false)
        .resizable(false)
        .pivot(egui::Align2::CENTER_CENTER)
        .default_pos(ctx.viewport_rect().center())
        .constrain(true)
        .show(ctx, |ui| {
            ui.set_min_width(340.0);
            ui.vertical_centered(|ui| {
                ui.add_space(4.0);
                ui.label(format!(
                    "{} «{}»?",
                    i18n.tr("timeline.confirm_del_tag.prompt"),
                    tag_name
                ));
                ui.add_space(14.0);
            });

            let btn_size = egui::vec2(130.0, 26.0);
            let spacing = 12.0;
            let total_btn_width = btn_size.x * 2.0 + spacing;
            let offset = ((ui.available_width() - total_btn_width) / 2.0).max(0.0);

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = spacing;
                ui.add_space(offset);
                if ui
                    .add_sized(
                        btn_size,
                        egui::Button::new(
                            egui::RichText::new(format!(
                                "{FA_TRASH} {}",
                                i18n.tr("timeline.confirm_del_tag.yes")
                            ))
                            .color(Color32::from_rgb(240, 110, 110)),
                        ),
                    )
                    .clicked()
                {
                    confirmed = Some(target_idx);
                    close = true;
                }
                if ui
                    .add_sized(
                        btn_size,
                        egui::Button::new(format!("{FA_CLOSE} {}", i18n.tr("timeline.confirm_delete.no"))),
                    )
                    .clicked()
                {
                    close = true;
                }
            });
            ui.add_space(4.0);

            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                close = true;
            }
        });

    if close {
        *pending_tag = None;
    }
    confirmed
}

pub fn show_about_modal(ctx: &Context, i18n: &I18n, open: &mut bool) {
    if !*open {
        return;
    }

    let mut window_open = *open;
    let mut close_requested = false;
    Window::new(i18n.tr("modal.about.title"))
        .open(&mut window_open)
        .collapsible(false)
        .resizable(false)
        .pivot(egui::Align2::CENTER_CENTER)
        .default_pos(ctx.viewport_rect().center())
        .constrain(true)
        .show(ctx, |ui| {
            ui.set_min_width(320.0);
            ui.label(i18n.tr("modal.about.description"));
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(i18n.tr("modal.about.version"));
                ui.strong(env!("CARGO_PKG_VERSION"));
            });
            ui.horizontal(|ui| {
                ui.label(i18n.tr("modal.about.repo"));
                ui.hyperlink_to(GITHUB_REPO_URL, GITHUB_REPO_URL);
            });
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(6.0);
            ui.label(RichText::new(i18n.tr("modal.about.credits")).strong());
            ui.horizontal_wrapped(|ui| {
                ui.label(i18n.tr("modal.about.credits_cat"));
                ui.hyperlink_to("xzany (itch.io)", "https://xzany.itch.io/cat-2d-pixel-art");
            });
            ui.horizontal_wrapped(|ui| {
                ui.label("DB8 / DB16 / DB32: ");
                ui.hyperlink_to("DawnBringer / Richard Fhager", "https://github.com/geoffb/dawnbringer-palettes");
            });
            ui.add_space(8.0);
            ui.label(
                RichText::new(i18n.tr("modal.about.disclaimer"))
                    .size(11.0)
                    .color(ui.visuals().weak_text_color()),
            );
            ui.add_space(10.0);
            ui.vertical_centered(|ui| {
                if ui.button(format!("{FA_CLOSE} {}", i18n.tr("modal.about.close"))).clicked() {
                    close_requested = true;
                }
            });
        });
    *open = window_open && !close_requested;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfirmCloseDocAction {
    SaveAndClose,
    DiscardAndClose,
    Cancel,
}

pub fn show_confirm_close_doc_modal(
    ctx: &Context,
    i18n: &I18n,
    doc_name: &str,
    pending_close: &mut Option<usize>,
) -> Option<ConfirmCloseDocAction> {
    let _ = (*pending_close)?;
    let mut chosen_action = None;
    let mut close_modal = false;

    Window::new(i18n.tr("modal.close_doc.title"))
        .collapsible(false)
        .resizable(false)
        .pivot(egui::Align2::CENTER_CENTER)
        .default_pos(ctx.viewport_rect().center())
        .constrain(true)
        .show(ctx, |ui| {
            ui.set_min_width(360.0);
            ui.vertical_centered(|ui| {
                ui.add_space(4.0);
                ui.label(format!(
                    "{} «{}»?",
                    i18n.tr("modal.close_doc.prompt"),
                    doc_name
                ));
                ui.add_space(14.0);
            });

            let btn_size = egui::vec2(104.0, 26.0);
            let spacing = 8.0;
            let total_btn_width = btn_size.x * 3.0 + spacing * 2.0;
            let offset = ((ui.available_width() - total_btn_width) / 2.0).max(0.0);

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = spacing;
                ui.add_space(offset);
                if ui
                    .add_sized(
                        btn_size,
                        egui::Button::new(format!("{FA_SAVE} {}", i18n.tr("modal.close_doc.save"))),
                    )
                    .clicked()
                {
                    chosen_action = Some(ConfirmCloseDocAction::SaveAndClose);
                    close_modal = true;
                }
                if ui
                    .add_sized(
                        btn_size,
                        egui::Button::new(
                            egui::RichText::new(format!(
                                "{FA_TRASH} {}",
                                i18n.tr("modal.close_doc.discard")
                            ))
                            .color(Color32::from_rgb(240, 110, 110)),
                        ),
                    )
                    .clicked()
                {
                    chosen_action = Some(ConfirmCloseDocAction::DiscardAndClose);
                    close_modal = true;
                }
                if ui
                    .add_sized(
                        btn_size,
                        egui::Button::new(format!("{FA_CLOSE} {}", i18n.tr("modal.close_doc.cancel"))),
                    )
                    .clicked()
                {
                    chosen_action = Some(ConfirmCloseDocAction::Cancel);
                    close_modal = true;
                }
            });
            ui.add_space(4.0);

            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                chosen_action = Some(ConfirmCloseDocAction::Cancel);
                close_modal = true;
            }
        });

    if close_modal {
        *pending_close = None;
    }
    chosen_action
}

pub fn show_confirm_exit_app_modal(
    ctx: &Context,
    i18n: &I18n,
    open: &mut bool,
) -> bool {
    if !*open {
        return false;
    }
    let mut confirmed = false;
    let mut close_modal = false;

    Window::new(i18n.tr("modal.confirm_exit.title"))
        .collapsible(false)
        .resizable(false)
        .pivot(egui::Align2::CENTER_CENTER)
        .default_pos(ctx.viewport_rect().center())
        .constrain(true)
        .show(ctx, |ui| {
            ui.set_min_width(320.0);
            ui.vertical_centered(|ui| {
                ui.add_space(4.0);
                ui.label(i18n.tr("modal.confirm_exit.prompt"));
                ui.add_space(14.0);
            });

            let btn_size = egui::vec2(100.0, 26.0);
            let spacing = 12.0;
            let total_btn_width = btn_size.x * 2.0 + spacing;
            let offset = ((ui.available_width() - total_btn_width) / 2.0).max(0.0);

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = spacing;
                ui.add_space(offset);
                if ui
                    .add_sized(
                        btn_size,
                        egui::Button::new(
                            egui::RichText::new(format!("{FA_CLOSE} {}", i18n.tr("modal.confirm_exit.yes")))
                                .color(Color32::from_rgb(240, 110, 110)),
                        ),
                    )
                    .clicked()
                {
                    confirmed = true;
                    close_modal = true;
                }
                if ui
                    .add_sized(btn_size, egui::Button::new(i18n.tr("modal.confirm_exit.no")))
                    .clicked()
                {
                    close_modal = true;
                }
            });
            ui.add_space(4.0);

            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                close_modal = true;
            }
        });

    if close_modal {
        *open = false;
    }
    confirmed
}

fn render_keycap_pill(ui: &mut Ui, token: &str, is_custom: bool) {
    let is_light = !ui.visuals().dark_mode;
    let (fill, stroke, text_col) = if is_custom {
        if is_light {
            (
                Color32::from_rgb(255, 234, 185),
                Stroke::new(1.0, Color32::from_rgb(195, 115, 10)),
                Color32::from_rgb(120, 60, 0),
            )
        } else {
            (
                Color32::from_rgb(90, 66, 18),
                Stroke::new(1.0, Color32::from_rgb(245, 195, 65)),
                Color32::from_rgb(255, 224, 125),
            )
        }
    } else {
        (
            ui.visuals().widgets.inactive.bg_fill,
            ui.visuals().widgets.inactive.bg_stroke,
            ui.visuals().text_color(),
        )
    };
    egui::Frame::NONE
        .fill(fill)
        .stroke(stroke)
        .corner_radius(3.0)
        .inner_margin(egui::Margin::symmetric(5, 1))
        .show(ui, |ui| {
            ui.label(
                RichText::new(token)
                    .size(10.0)
                    .strong()
                    .monospace()
                    .color(text_col),
            );
        });
}

fn render_key_combo(ui: &mut Ui, combo: &str, is_custom: bool) {
    let adapted = crate::i18n::adapt_shortcuts(combo);
    let slash_parts: Vec<&str> = if adapted.contains(" / ") {
        adapted.split(" / ").collect()
    } else if adapted.contains('/')
        && adapted.split('/').all(|s| !s.trim().is_empty())
    {
        adapted.split('/').collect()
    } else {
        vec![adapted.as_str()]
    };

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        for (si, spart) in slash_parts.iter().enumerate() {
            let mut rest = spart.trim();
            let mut mods_and_key: Vec<&str> = Vec::new();
            const MOD_PREFIXES: &[&str] = &[
                "Ctrl+", "Cmd+", "Opt+", "Alt+", "Shift+", "Super+", "Meta+", "Win+",
                "⌘+", "⌥+", "⌃+", "⇧+",
            ];
            loop {
                let mut matched = false;
                for &pref in MOD_PREFIXES {
                    if let Some(after) = rest.strip_prefix(pref) {
                        mods_and_key.push(&pref[..pref.len() - 1]);
                        rest = after;
                        matched = true;
                        break;
                    }
                }
                if !matched {
                    break;
                }
            }
            if !rest.is_empty() {
                mods_and_key.push(rest);
            }
            for (pi, part) in mods_and_key.iter().enumerate() {
                render_keycap_pill(ui, part, is_custom);
                if pi + 1 < mods_and_key.len() {
                    ui.label(
                        RichText::new("+")
                            .size(9.5)
                            .color(ui.visuals().weak_text_color()),
                    );
                }
            }
            if si + 1 < slash_parts.len() {
                ui.label(
                    RichText::new("/")
                        .size(9.5)
                        .color(ui.visuals().weak_text_color()),
                );
            }
        }
    });
}

fn render_hotkey_section(
    ui: &mut Ui,
    icon: &str,
    title: &str,
    accent_color: Color32,
    grid_id: &str,
    items: &[(String, String, bool)],
) {
    egui::Frame::NONE
        .fill(ui.visuals().faint_bg_color)
        .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
        .corner_radius(6.0)
        .inner_margin(egui::Margin::symmetric(8, 6))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                ui.label(RichText::new(icon).size(12.0).color(accent_color));
                ui.label(
                    RichText::new(title)
                        .strong()
                        .size(11.5)
                        .color(ui.visuals().text_color()),
                );
            });
            ui.add_space(3.0);
            ui.separator();
            ui.add_space(3.0);

            egui::Grid::new(grid_id)
                .num_columns(2)
                .spacing([8.0, 3.0])
                .show(ui, |ui| {
                    for (key_combo, label, is_custom) in items {
                        render_key_combo(ui, key_combo, *is_custom);
                        ui.add(
                            egui::Label::new(
                                RichText::new(label.as_str())
                                    .size(11.0)
                                    .color(ui.visuals().text_color()),
                            )
                            .wrap(),
                        );
                        ui.end_row();
                    }
                });
        });
}

pub fn show_hotkeys_modal(ctx: &Context, open: &mut bool, i18n: &I18n, settings: &AppSettings) {
    if !*open {
        return;
    }
    let mut window_open = *open;
    let mut close_clicked = false;
    let mod_key = crate::i18n::cmd_or_ctrl_name();

    let hk_row = |action: HotkeyAction, label_key: &str| {
        (
            settings.binding_for(action).display_label(),
            i18n.tr(label_key).to_string(),
            settings.is_customized(action),
        )
    };
    let hk_pair = |a: HotkeyAction, b: HotkeyAction, label_key: &str| {
        (
            format!(
                "{} / {}",
                settings.binding_for(a).display_label(),
                settings.binding_for(b).display_label()
            ),
            i18n.tr(label_key).to_string(),
            settings.is_customized(a) || settings.is_customized(b),
        )
    };
    let lit_row = |combo: String, label_key: &str| (combo, i18n.tr(label_key).to_string(), false);

    let tools_items: Vec<(String, String, bool)> = vec![
        hk_row(HotkeyAction::ToolPencil, "tools.pencil.title"),
        hk_row(HotkeyAction::ToolEraser, "tools.eraser.title"),
        hk_row(HotkeyAction::ToolEyedropper, "tools.eyedropper.title"),
        hk_row(HotkeyAction::ToolFloodFill, "modal.hotkeys.fill_or_gradient"),
        hk_row(HotkeyAction::ToolLine, "tools.line.title"),
        lit_row("C".into(), "tools.curve.title"),
        hk_row(HotkeyAction::ToolRectangle, "tools.rect.title"),
        hk_row(HotkeyAction::ToolEllipse, "tools.ellipse.title"),
        lit_row("D".into(), "tools.dither.title"),
        lit_row("S".into(), "tools.shading.title"),
        hk_row(HotkeyAction::ToolSpray, "tools.spray.title"),
        hk_row(HotkeyAction::ToolSmudge, "tools.smudge.title"),
        hk_row(HotkeyAction::ToolScatter, "tools.scatter.title"),
        hk_row(HotkeyAction::ToolRectSelect, "tools.select_rect.title"),
        lit_row("Q".into(), "tools.lasso.title"),
        lit_row("W".into(), "tools.magic_wand.title"),
        lit_row("P".into(), "tools.pivot.title"),
        lit_row("LMB ×3 / Esc".into(), "modal.hotkeys.curve_3click"),
        hk_row(HotkeyAction::SwapColors, "modal.hotkeys.swap_colors"),
        hk_pair(
            HotkeyAction::BrushSmaller,
            HotkeyAction::BrushLarger,
            "modal.hotkeys.brush_size",
        ),
    ];

    let file_items: Vec<(String, String, bool)> = vec![
        hk_row(HotkeyAction::NewProject, "menu.file.new"),
        hk_row(HotkeyAction::OpenProject, "menu.file.open"),
        hk_row(HotkeyAction::SaveProject, "menu.file.save"),
        hk_row(HotkeyAction::SaveProjectAs, "menu.file.save_as"),
        lit_row(format!("{mod_key}+W"), "menu.file.close"),
        hk_row(HotkeyAction::Undo, "menu.edit.undo"),
        (
            format!("{} / {mod_key}+Shift+Z", settings.binding_for(HotkeyAction::Redo).display_label()),
            i18n.tr("menu.edit.redo").to_string(),
            settings.is_customized(HotkeyAction::Redo),
        ),
        lit_row(format!("{mod_key}+Alt+H"), "modal.hotkeys.visual_history"),
        lit_row(format!("{mod_key}+K"), "modal.hotkeys.command_palette"),
    ];

    let edit_items: Vec<(String, String, bool)> = vec![
        (
            format!(
                "{} / {} / {}",
                settings.binding_for(HotkeyAction::Copy).display_label(),
                settings.binding_for(HotkeyAction::Cut).display_label(),
                settings.binding_for(HotkeyAction::Paste).display_label()
            ),
            i18n.tr("modal.hotkeys.copy_paste").to_string(),
            settings.is_customized(HotkeyAction::Copy)
                || settings.is_customized(HotkeyAction::Cut)
                || settings.is_customized(HotkeyAction::Paste),
        ),
        (
            format!(
                "{} / {mod_key}+Shift+I",
                settings.binding_for(HotkeyAction::SelectAll).display_label()
            ),
            i18n.tr("modal.hotkeys.select_all").to_string(),
            settings.is_customized(HotkeyAction::SelectAll),
        ),
        (
            format!("Esc / {}", settings.binding_for(HotkeyAction::Deselect).display_label()),
            i18n.tr("modal.hotkeys.deselect").to_string(),
            settings.is_customized(HotkeyAction::Deselect),
        ),
        lit_row("Del / Backspace".into(), "modal.hotkeys.delete_selection"),
        lit_row("← ↑ → ↓".into(), "modal.hotkeys.nudge"),
        (
            format!(
                "{} / {}",
                settings.binding_for(HotkeyAction::FlipHorizontal).display_label(),
                settings.binding_for(HotkeyAction::FlipVertical).display_label()
            ),
            format!("{} / {}", i18n.tr("menu.edit.flip_h"), i18n.tr("menu.edit.flip_v")),
            settings.is_customized(HotkeyAction::FlipHorizontal)
                || settings.is_customized(HotkeyAction::FlipVertical),
        ),
        lit_row(format!("{mod_key}+B"), "modal.hotkeys.custom_brush"),
        lit_row(format!("{mod_key}+Alt+C"), "modal.hotkeys.canvas_size"),
        lit_row("Shift+R".into(), "modal.hotkeys.replace_color"),
        lit_row("Shift+O".into(), "modal.hotkeys.outline_fx"),
        lit_row(format!("{mod_key}+U"), "modal.hotkeys.color_adjust"),
        lit_row(format!("{mod_key}+Shift+R"), "modal.hotkeys.rotate_arbitrary"),
    ];

    let canvas_items: Vec<(String, String, bool)> = vec![
        lit_row("Space+Drag".into(), "modal.hotkeys.pan_canvas"),
        lit_row("Wheel".into(), "modal.hotkeys.zoom_canvas"),
        (
            format!(
                "{} / {} / {}",
                settings.binding_for(HotkeyAction::ZoomIn).display_label(),
                settings.binding_for(HotkeyAction::ZoomOut).display_label(),
                settings.binding_for(HotkeyAction::ResetZoom).display_label()
            ),
            i18n.tr("modal.hotkeys.zoom_keys").to_string(),
            settings.is_customized(HotkeyAction::ZoomIn)
                || settings.is_customized(HotkeyAction::ZoomOut)
                || settings.is_customized(HotkeyAction::ResetZoom),
        ),
        lit_row("F".into(), "modal.hotkeys.fit_canvas"),
        lit_row("1 / 2".into(), "modal.hotkeys.switch_view_mode"),
        hk_row(HotkeyAction::ToggleGrid, "modal.hotkeys.toggle_grid"),
        lit_row(format!("{mod_key}+R"), "modal.hotkeys.rulers"),
        lit_row("Alt+F".into(), "modal.hotkeys.flip_view_h"),
        hk_row(HotkeyAction::FocusMode, "modal.hotkeys.toggle_docks"),
        lit_row(format!("{mod_key}+Alt+F"), "modal.hotkeys.fullscreen_preview"),
        lit_row("Alt (Hold)".into(), "modal.hotkeys.quick_eyedropper"),
        lit_row("Shift+Drag".into(), "modal.hotkeys.axis_lock"),
        lit_row("RMB Drag (Eraser)".into(), "modal.hotkeys.eraser_replace"),
        lit_row("Shift+Drag (Sel)".into(), "modal.hotkeys.sel_add"),
        lit_row("Alt+Shift / RMB".into(), "modal.hotkeys.sel_subtract"),
        lit_row(format!("{mod_key}+Shift+Drag"), "modal.hotkeys.sel_intersect"),
    ];

    let timeline_items: Vec<(String, String, bool)> = vec![
        (
            format!(
                "{} / {mod_key}+Space",
                settings.binding_for(HotkeyAction::ToggleAnimation).display_label()
            ),
            i18n.tr("modal.hotkeys.play_pause").to_string(),
            settings.is_customized(HotkeyAction::ToggleAnimation),
        ),
        hk_pair(
            HotkeyAction::PrevFrame,
            HotkeyAction::NextFrame,
            "modal.hotkeys.step_frame",
        ),
        lit_row(format!("{mod_key}+Shift+D"), "timeline.dup_frame"),
        lit_row("Wheel / Shift+Wheel".into(), "modal.hotkeys.timeline_scroll"),
        lit_row("F1".into(), "modal.hotkeys.title"),
    ];

    let is_light = !ctx.global_style().visuals.dark_mode;
    let col_tools = if is_light { Color32::from_rgb(180, 110, 0) } else { Color32::from_rgb(240, 185, 75) };
    let col_file = if is_light { Color32::from_rgb(125, 65, 195) } else { Color32::from_rgb(205, 165, 250) };
    let col_edit = if is_light { Color32::from_rgb(180, 55, 85) } else { Color32::from_rgb(245, 140, 165) };
    let col_canvas = if is_light { Color32::from_rgb(20, 105, 185) } else { Color32::from_rgb(105, 190, 245) };
    let col_timeline = if is_light { Color32::from_rgb(35, 130, 45) } else { Color32::from_rgb(130, 215, 125) };

    egui::Window::new(i18n.tr("modal.hotkeys.title"))
        .open(&mut window_open)
        .collapsible(false)
        .resizable(false)
        .pivot(egui::Align2::CENTER_CENTER)
        .default_pos(ctx.viewport_rect().center())
        .constrain(true)
        .show(ctx, |ui| {
            let modal_w = (ctx.viewport_rect().width() - 32.0).clamp(880.0, 1140.0);
            ui.set_width(modal_w);

            egui::ScrollArea::vertical()
                .id_salt("hotkeys_modal_scroll")
                .max_height((ctx.viewport_rect().height() - 110.0).max(240.0))
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.horizontal_top(|ui| {
                        let card_w = ((ui.available_width() - 16.0) / 3.0).max(240.0);

                        // Col 1: Drawing & Selection Tools
                        ui.allocate_ui_with_layout(
                            egui::vec2(card_w, 0.0),
                            egui::Layout::top_down(egui::Align::LEFT),
                            |ui| {
                                render_hotkey_section(
                                    ui,
                                    FA_PENCIL,
                                    i18n.tr("modal.hotkeys.sec_tools"),
                                    col_tools,
                                    "hotkeys_tools_grid",
                                    &tools_items,
                                );
                            },
                        );

                        ui.add_space(8.0);

                        // Col 2: File & History + Edit, Selection & FX
                        ui.allocate_ui_with_layout(
                            egui::vec2(card_w, 0.0),
                            egui::Layout::top_down(egui::Align::LEFT),
                            |ui| {
                                render_hotkey_section(
                                    ui,
                                    FA_FOLDER,
                                    i18n.tr("modal.hotkeys.sec_file"),
                                    col_file,
                                    "hotkeys_file_grid",
                                    &file_items,
                                );
                                ui.add_space(6.0);
                                render_hotkey_section(
                                    ui,
                                    FA_SLIDERS,
                                    i18n.tr("modal.hotkeys.sec_edit"),
                                    col_edit,
                                    "hotkeys_edit_grid",
                                    &edit_items,
                                );
                            },
                        );

                        ui.add_space(8.0);

                        // Col 3: Canvas & Viewport + Animation & Timeline
                        ui.allocate_ui_with_layout(
                            egui::vec2(card_w, 0.0),
                            egui::Layout::top_down(egui::Align::LEFT),
                            |ui| {
                                render_hotkey_section(
                                    ui,
                                    FA_VIEW_FRAME,
                                    i18n.tr("modal.hotkeys.sec_canvas"),
                                    col_canvas,
                                    "hotkeys_canvas_grid",
                                    &canvas_items,
                                );
                                ui.add_space(6.0);
                                render_hotkey_section(
                                    ui,
                                    FA_PLAY,
                                    i18n.tr("modal.hotkeys.sec_timeline"),
                                    col_timeline,
                                    "hotkeys_timeline_grid",
                                    &timeline_items,
                                );
                            },
                        );
                    });
                });

            ui.add_space(6.0);
            ui.separator();
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                render_keycap_pill(ui, "★", true);
                ui.label(
                    RichText::new(i18n.tr("modal.hotkeys.custom_legend"))
                        .small()
                        .color(ui.visuals().weak_text_color()),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add_sized(
                            [130.0, 26.0],
                            egui::Button::new(
                                RichText::new(format!("{FA_CHECK} {}", i18n.tr("modal.hotkeys.close")))
                                    .strong(),
                            ),
                        )
                        .clicked()
                    {
                        close_clicked = true;
                    }
                });
            });
        });

    if close_clicked {
        window_open = false;
    }
    *open = window_open;
}


// ----------------------------------------------------------------------------
// Inbetween / Frame Interpolation Modal
// ----------------------------------------------------------------------------

pub struct InbetweenModalState {
    pub open: bool,
    pub source_frame: usize,
    pub config: InbetweenConfig,
    pub cached_frames: Vec<(RgbaImage, bool, usize)>,
    pub cached_textures: Vec<egui::TextureHandle>,
    pub cache_dirty: bool,
    pub dirty_since: Option<f64>,
    pub gen_in_progress: bool,
    pub gen_pair_index: usize,
    pub gen_total_pairs: usize,
    pub gen_source_frames: Vec<RgbaImage>,
    pub gen_pending_seq: Vec<(RgbaImage, bool, usize)>,
    pub playback_playing: bool,
    pub playback_fps: f32,
    pub playback_last_tick: Option<f64>,
    pub current_preview_index: usize,
}

impl Default for InbetweenModalState {
    fn default() -> Self {
        Self {
            open: false,
            source_frame: 0,
            config: InbetweenConfig::default(),
            cached_frames: Vec::new(),
            cached_textures: Vec::new(),
            cache_dirty: true,
            dirty_since: None,
            gen_in_progress: false,
            gen_pair_index: 0,
            gen_total_pairs: 0,
            gen_source_frames: Vec::new(),
            gen_pending_seq: Vec::new(),
            playback_playing: true,
            playback_fps: 6.0,
            playback_last_tick: None,
            current_preview_index: 0,
        }
    }
}

impl InbetweenModalState {
    pub fn open_for(&mut self, source_frame: usize, _project: &Project) {
        self.open = true;
        self.source_frame = source_frame;
        self.config.mode = InbetweenMode::SinglePair;
        self.cache_dirty = true;
        self.dirty_since = Some(-1.0);
        self.gen_in_progress = false;
        self.current_preview_index = 0;
        self.playback_playing = true;
        self.playback_last_tick = None;
    }

    pub fn open_for_all(&mut self, _project: &Project) {
        self.open = true;
        self.config.mode = InbetweenMode::AllFrames;
        self.cache_dirty = true;
        self.dirty_since = Some(-1.0);
        self.gen_in_progress = false;
        self.current_preview_index = 0;
        self.playback_playing = true;
        self.playback_last_tick = None;
    }

    pub fn show(
        &mut self,
        ctx: &Context,
        i18n: &I18n,
        project: &Project,
        bg: (BackgroundMode, [u8; 4]),
    ) -> Option<InbetweenConfig> {
        if !self.open {
            return None;
        }

        let total = project.metadata.frame_count.max(1) as usize;
        let safe_src = self.source_frame.min(total.saturating_sub(1));
        let is_last_frame = safe_src + 1 >= total;
        let target_idx = if safe_src + 1 < total {
            safe_src + 1
        } else if self.config.loop_to_first {
            0
        } else {
            safe_src
        };

        // Regenerate cached frames incrementally when parameters changed (debounced 0.7s on open, 0.15s on slider drag)
        if self.cache_dirty && self.dirty_since == Some(-1.0) {
            self.dirty_since = Some(ctx.input(|i| i.time) + 0.55);
            ctx.request_repaint_after(std::time::Duration::from_millis(710));
        }
        let is_pointer_down = ctx.input(|i| i.pointer.any_down());
        let debounce_elapsed = self
            .dirty_since
            .map(|t| ctx.input(|i| i.time) - t >= 0.15)
            .unwrap_or(true);
        let should_regenerate = self.cache_dirty && (!is_pointer_down || debounce_elapsed);

        if self.cache_dirty && is_pointer_down && !debounce_elapsed {
            ctx.request_repaint_after(std::time::Duration::from_millis(50));
        }

        if should_regenerate {
            self.dirty_since = None;

            if !self.gen_in_progress {
                // Step 0: Prepare source frames and immediately render 1 UI frame with the progress
                // indicator visible before computing the first pair.
                let frames = if self.config.scope == InbetweenScope::ActiveLayer {
                    let buf = project
                        .metadata
                        .layers
                        .get(project.metadata.active_layer)
                        .and_then(|l| l.layer_rgba.as_ref())
                        .unwrap_or(&project.atlas_rgba);
                    project.extract_frames_from_atlas(buf)
                } else {
                    let comp = project.composited_atlas_rgba();
                    project.extract_frames_from_atlas(&comp)
                };

                self.gen_source_frames = frames;
                self.gen_pending_seq.clear();
                self.gen_pair_index = 0;
                self.gen_total_pairs = match self.config.mode {
                    InbetweenMode::SinglePair => 1,
                    InbetweenMode::AllFrames => {
                        if self.config.loop_to_first {
                            total
                        } else {
                            total.saturating_sub(1).max(1)
                        }
                    }
                };
                self.gen_in_progress = true;
                ctx.request_repaint();
            } else {
                // Process 1 frame pair per UI tick so the window stays responsive and progress updates live
                match self.config.mode {
                    InbetweenMode::SinglePair => {
                        let src_img = self
                            .gen_source_frames
                            .get(safe_src)
                            .cloned()
                            .unwrap_or_else(|| {
                                RgbaImage::new(
                                    project.metadata.frame_width,
                                    project.metadata.frame_height,
                                )
                            });
                        let tgt_img = self
                            .gen_source_frames
                            .get(target_idx)
                            .cloned()
                            .unwrap_or_else(|| {
                                RgbaImage::new(
                                    project.metadata.frame_width,
                                    project.metadata.frame_height,
                                )
                            });

                        let inbetweens = generate_inbetween_sequence(
                            &src_img,
                            &tgt_img,
                            self.config.frame_count,
                            self.config.algorithm,
                            self.config.flow_direction,
                            self.config.search_radius,
                            Some(&project.metadata.palette.colors),
                        );

                        self.gen_pending_seq.push((src_img, false, safe_src + 1));
                        for inbetween in inbetweens {
                            self.gen_pending_seq.push((inbetween, true, safe_src + 1));
                        }
                        self.gen_pending_seq.push((tgt_img, false, target_idx + 1));
                        self.gen_pair_index = 1;
                    }
                    InbetweenMode::AllFrames => {
                        let loop_anim = self.config.loop_to_first;
                        let pairs_count = if loop_anim {
                            total
                        } else {
                            total.saturating_sub(1)
                        };
                        let i = self.gen_pair_index;
                        if i < pairs_count {
                            let next_i = (i + 1) % total;
                            let src = self
                                .gen_source_frames
                                .get(i)
                                .cloned()
                                .unwrap_or_else(|| {
                                    RgbaImage::new(
                                        project.metadata.frame_width,
                                        project.metadata.frame_height,
                                    )
                                });
                            let tgt = self
                                .gen_source_frames
                                .get(next_i)
                                .cloned()
                                .unwrap_or_else(|| {
                                    RgbaImage::new(
                                        project.metadata.frame_width,
                                        project.metadata.frame_height,
                                    )
                                });

                            self.gen_pending_seq.push((src.clone(), false, i + 1));
                            let inbetweens = generate_inbetween_sequence(
                                &src,
                                &tgt,
                                self.config.frame_count,
                                self.config.algorithm,
                                self.config.flow_direction,
                                self.config.search_radius,
                                Some(&project.metadata.palette.colors),
                            );
                            for inbetween in inbetweens {
                                self.gen_pending_seq.push((inbetween, true, i + 1));
                            }
                        }
                        self.gen_pair_index += 1;

                        if self.gen_pair_index >= self.gen_total_pairs && !loop_anim {
                            if let Some(last) = self.gen_source_frames.get(total.saturating_sub(1))
                            {
                                self.gen_pending_seq.push((last.clone(), false, total));
                            }
                        }
                    }
                }

                if self.gen_pair_index >= self.gen_total_pairs {
                    let seq = std::mem::take(&mut self.gen_pending_seq);
                    self.gen_source_frames.clear();
                    self.cached_textures.clear();
                    for (i, (frame, _, _)) in seq.iter().enumerate() {
                        let tex = ctx.load_texture(
                            format!("inbetween_preview_frame_{}", i),
                            egui::ColorImage::from_rgba_unmultiplied(
                                [frame.width() as usize, frame.height() as usize],
                                frame.as_raw(),
                            ),
                            egui::TextureOptions::NEAREST,
                        );
                        self.cached_textures.push(tex);
                    }
                    self.cached_frames = seq;
                    self.gen_in_progress = false;
                    self.cache_dirty = false;
                }
                ctx.request_repaint();
            }
        }

        // Animation playback advancement
        let seq_len = self.cached_textures.len();
        if self.playback_playing && seq_len > 1 {
            let now = ctx.input(|i| i.time);
            let interval = 1.0 / self.playback_fps.clamp(1.0, 30.0) as f64;
            if let Some(last) = self.playback_last_tick {
                if now - last >= interval {
                    let steps = ((now - last) / interval) as usize;
                    self.current_preview_index = (self.current_preview_index + steps) % seq_len;
                    self.playback_last_tick = Some(now);
                }
            } else {
                self.playback_last_tick = Some(now);
            }
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(interval));
        } else {
            self.playback_last_tick = None;
        }

        let mut triggered = None;
        let mut window_open = self.open;
        let mut close_requested = false;

        Window::new(RichText::new(format!("{FA_MAGIC_WAND} {}", i18n.tr("inbetween.title"))).strong())
            .open(&mut window_open)
            .collapsible(false)
            .resizable(false)
            .default_width(760.0)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.viewport_rect().center())
            .constrain(true)
            .show(ctx, |ui| {
                ui.set_width(760.0);

                let mut params_changed = false;

                // Mode Selector Tabs (Single Frame vs Entire Animation)
                ui.horizontal(|ui| {
                    if ui.selectable_label(
                        self.config.mode == InbetweenMode::SinglePair,
                        format!("{FA_MAGIC_WAND} {}", i18n.tr("inbetween.tab_single")),
                    ).clicked() {
                        self.config.mode = InbetweenMode::SinglePair;
                        params_changed = true;
                        self.current_preview_index = 0;
                    }
                    if ui.selectable_label(
                        self.config.mode == InbetweenMode::AllFrames,
                        format!("{FA_GLOBE} {}", i18n.tr("inbetween.tab_all")),
                    ).clicked() {
                        self.config.mode = InbetweenMode::AllFrames;
                        params_changed = true;
                        self.current_preview_index = 0;
                    }
                });

                ui.add_space(6.0);
                ui.separator();
                ui.add_space(4.0);

                ui.columns(2, |cols| {
                    // Left Column: Parameters
                    let ui = &mut cols[0];
                    ui.set_min_height(410.0);

                    match self.config.mode {
                        InbetweenMode::SinglePair => {
                            ui.group(|ui| {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(format!("{}:", i18n.tr("inbetween.source_frame"))).strong());
                                    ui.label(format!("#{}", safe_src + 1));
                                });
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(format!("{}:", i18n.tr("inbetween.target_frame"))).strong());
                                    if is_last_frame && self.config.loop_to_first {
                                        ui.label(format!("#{} ({})", target_idx + 1, i18n.tr("inbetween.loop_to_first")));
                                    } else {
                                        ui.label(format!("#{}", target_idx + 1));
                                    }
                                });
                            });
                        }
                        InbetweenMode::AllFrames => {
                            let added = if self.config.loop_to_first {
                                total * self.config.frame_count
                            } else {
                                total.saturating_sub(1) * self.config.frame_count
                            };
                            let new_total = total + added;
                            ui.group(|ui| {
                                ui.label(
                                    RichText::new(
                                        i18n.tr("inbetween.all_summary")
                                            .replace("{orig}", &total.to_string())
                                            .replace("{total}", &new_total.to_string())
                                            .replace("{added}", &added.to_string()),
                                    )
                                    .strong(),
                                );
                            });
                        }
                    }

                    ui.add_space(4.0);

                    // Count slider
                    ui.horizontal(|ui| {
                        ui.label(i18n.tr("inbetween.count"));
                        let max_count = if self.config.mode == InbetweenMode::AllFrames { 4 } else { 8 };
                        if self.config.frame_count > max_count {
                            self.config.frame_count = max_count;
                            params_changed = true;
                        }
                        let mut count = self.config.frame_count;
                        if ui.add(egui::Slider::new(&mut count, 1..=max_count).suffix(format!(" {}", i18n.tr("inbetween.frames_unit")))).changed() {
                            self.config.frame_count = count;
                            params_changed = true;
                        }
                    });

                    ui.add_space(4.0);

                    // Algorithm selector
                    ui.label(RichText::new(i18n.tr("inbetween.algorithm")).strong());
                    ui.horizontal_wrapped(|ui| {
                        if ui.selectable_label(self.config.algorithm == InbetweenAlgorithm::PixelFlow, i18n.tr("inbetween.pixel_flow")).clicked() {
                            self.config.algorithm = InbetweenAlgorithm::PixelFlow;
                            params_changed = true;
                        }
                        if ui.selectable_label(self.config.algorithm == InbetweenAlgorithm::CoherentMotion, i18n.tr("inbetween.coherent_motion")).clicked() {
                            self.config.algorithm = InbetweenAlgorithm::CoherentMotion;
                            params_changed = true;
                        }
                        if ui.selectable_label(self.config.algorithm == InbetweenAlgorithm::DitherMorph, i18n.tr("inbetween.dither_morph")).clicked() {
                            self.config.algorithm = InbetweenAlgorithm::DitherMorph;
                            params_changed = true;
                        }
                        if ui.selectable_label(self.config.algorithm == InbetweenAlgorithm::CrossDissolve, i18n.tr("inbetween.cross_dissolve")).clicked() {
                            self.config.algorithm = InbetweenAlgorithm::CrossDissolve;
                            params_changed = true;
                        }
                    });

                    // Flow Direction & Radius (if PixelFlow or CoherentMotion)
                    if self.config.algorithm == InbetweenAlgorithm::PixelFlow {
                        ui.add_space(3.0);
                        ui.label(RichText::new(i18n.tr("inbetween.flow_direction")).small());
                        ui.horizontal_wrapped(|ui| {
                            if ui.selectable_label(self.config.flow_direction == FlowDirection::Bidirectional, i18n.tr("inbetween.direction_bidi")).clicked() {
                                self.config.flow_direction = FlowDirection::Bidirectional;
                                params_changed = true;
                            }
                            if ui.selectable_label(self.config.flow_direction == FlowDirection::Forward, i18n.tr("inbetween.direction_fwd")).clicked() {
                                self.config.flow_direction = FlowDirection::Forward;
                                params_changed = true;
                            }
                            if ui.selectable_label(self.config.flow_direction == FlowDirection::Reverse, i18n.tr("inbetween.direction_rev")).clicked() {
                                self.config.flow_direction = FlowDirection::Reverse;
                                params_changed = true;
                            }
                        });

                        ui.horizontal(|ui| {
                            ui.label(i18n.tr("inbetween.search_radius"));
                            let mut radius = self.config.search_radius;
                            if ui.add(egui::Slider::new(&mut radius, 4..=64).suffix(" px")).changed() {
                                self.config.search_radius = radius;
                                params_changed = true;
                            }
                        });
                    } else if self.config.algorithm == InbetweenAlgorithm::CoherentMotion {
                        ui.add_space(3.0);
                        ui.horizontal(|ui| {
                            ui.label(i18n.tr("inbetween.search_radius"));
                            let mut radius = self.config.search_radius;
                            if ui.add(egui::Slider::new(&mut radius, 2..=32).suffix(" px")).changed() {
                                self.config.search_radius = radius;
                                params_changed = true;
                            }
                        });
                    }

                    ui.add_space(4.0);

                    // Layer Scope selector
                    ui.label(RichText::new(i18n.tr("inbetween.scope")).strong());
                    ui.horizontal(|ui| {
                        if ui.selectable_label(self.config.scope == InbetweenScope::AllLayers, i18n.tr("inbetween.all_layers")).clicked() {
                            self.config.scope = InbetweenScope::AllLayers;
                            params_changed = true;
                        }
                        if ui.selectable_label(self.config.scope == InbetweenScope::ActiveLayer, i18n.tr("inbetween.active_layer")).clicked() {
                            self.config.scope = InbetweenScope::ActiveLayer;
                            params_changed = true;
                        }
                    });

                    ui.add_space(4.0);

                    // Options checkboxes
                    if (self.config.mode == InbetweenMode::AllFrames || is_last_frame)
                        && ui.checkbox(&mut self.config.loop_to_first, i18n.tr("inbetween.loop_to_first")).changed()
                    {
                        params_changed = true;
                    }

                    ui.checkbox(&mut self.config.subdivide_duration, i18n.tr("inbetween.subdivide_duration"));

                    let est_frames = match self.config.mode {
                        InbetweenMode::SinglePair => total + self.config.frame_count,
                        InbetweenMode::AllFrames => {
                            let pairs = if self.config.loop_to_first { total } else { total.saturating_sub(1) };
                            total + pairs * self.config.frame_count
                        }
                    };
                    let est_pixels = (project.metadata.frame_width as usize)
                        .saturating_mul(project.metadata.frame_height as usize)
                        .saturating_mul(est_frames);
                    if est_pixels >= 1_000_000 {
                        ui.add_space(4.0);
                        ui.colored_label(
                            ui.visuals().warn_fg_color,
                            RichText::new(format!("⚠ {}", i18n.tr("inbetween.large_batch_warning"))).small(),
                        );
                    }

                    // Right Column: Live Animated Preview
                    let ui = &mut cols[1];
                    ui.set_min_height(410.0);
                    ui.vertical_centered(|ui| {
                        ui.label(RichText::new(i18n.tr("inbetween.preview_title")).strong());
                        ui.add_space(2.0);

                        // Viewport box
                        let preview_size = vec2(260.0, 260.0);
                        let (rect, _response) = ui.allocate_exact_size(preview_size, Sense::hover());

                        // Background matching active viewport mode
                        draw_preview_background(ui.painter(), rect, bg.0, bg.1, 8.0);
                        ui.painter().rect_stroke(rect, 0.0, Stroke::new(1.0, Color32::from_gray(80)), StrokeKind::Outside);

                        // Render current frame
                        let cur_idx = self.current_preview_index.min(self.cached_textures.len().saturating_sub(1));
                        if let Some(tex) = self.cached_textures.get(cur_idx) {
                            let fw = (tex.size()[0] as f32).max(1.0);
                            let fh = (tex.size()[1] as f32).max(1.0);
                            let scale = (preview_size.x / fw).min(preview_size.y / fh).clamp(0.1, 16.0);
                            let draw_w = (fw * scale).round();
                            let draw_h = (fh * scale).round();
                            let draw_rect = egui::Rect::from_center_size(rect.center(), vec2(draw_w, draw_h));

                            ui.painter_at(rect).image(
                                tex.id(),
                                draw_rect,
                                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                                Color32::WHITE,
                            );
                        }

                        // Progress overlay on preview box while regenerating
                        if self.cache_dirty || self.gen_in_progress {
                            ui.painter().rect_filled(
                                rect,
                                0.0,
                                Color32::from_rgba_unmultiplied(15, 15, 20, 175),
                            );
                            let total_p = self.gen_total_pairs.max(1);
                            let done_p = self.gen_pair_index.min(total_p);
                            let frac = if self.gen_in_progress {
                                (done_p as f32) / (total_p as f32)
                            } else {
                                0.0
                            };
                            let bar_w = rect.width() - 28.0;
                            let bar_rect = egui::Rect::from_center_size(
                                rect.center() + vec2(0.0, 12.0),
                                vec2(bar_w, 8.0),
                            );
                            ui.painter().rect_filled(
                                bar_rect,
                                4.0,
                                Color32::from_rgb(40, 42, 50),
                            );
                            let fill_w = (bar_w * frac.clamp(0.08, 1.0)).round();
                            let fill_rect = egui::Rect::from_min_size(
                                bar_rect.min,
                                vec2(fill_w, bar_rect.height()),
                            );
                            ui.painter().rect_filled(
                                fill_rect,
                                4.0,
                                Color32::from_rgb(0, 180, 255),
                            );
                            let status_label = if self.gen_in_progress && total_p > 1 {
                                format!(
                                    "{} ({}/{})",
                                    i18n.tr("inbetween.new_frame"),
                                    done_p,
                                    total_p
                                )
                            } else {
                                format!("{}...", i18n.tr("inbetween.new_frame"))
                            };
                            ui.painter().text(
                                rect.center() - vec2(0.0, 8.0),
                                egui::Align2::CENTER_CENTER,
                                status_label,
                                egui::FontId::proportional(13.0),
                                Color32::WHITE,
                            );
                        }

                        // Badge label / spinner row (fixed 20px height so filmstrip never shifts)
                        ui.add_space(2.0);
                        ui.allocate_ui_with_layout(
                            vec2(260.0, 20.0),
                            egui::Layout::centered_and_justified(egui::Direction::LeftToRight),
                            |ui| {
                                if self.cache_dirty || self.gen_in_progress {
                                    let total_p = self.gen_total_pairs.max(1);
                                    let done_p = self.gen_pair_index.min(total_p);
                                    ui.horizontal(|ui| {
                                        ui.add(egui::Spinner::new().size(12.0));
                                        ui.label(
                                            RichText::new(format!(
                                                "{} ({}/{})",
                                                i18n.tr("inbetween.new_frame"),
                                                done_p,
                                                total_p
                                            ))
                                            .small()
                                            .color(if ui.visuals().dark_mode {
                                                Color32::from_rgb(0, 200, 255)
                                            } else {
                                                Color32::from_rgb(0, 110, 175)
                                            }),
                                        );
                                    });
                                } else {
                                    let badge_text =
                                        if let Some((_, is_gen, orig_idx)) = self.cached_frames.get(cur_idx)
                                        {
                                            if *is_gen {
                                                format!(
                                                    "{} #{} (g)",
                                                    i18n.tr("inbetween.new_frame"),
                                                    cur_idx + 1
                                                )
                                            } else {
                                                format!(
                                                    "{} #{}",
                                                    i18n.tr("inbetween.frame_source"),
                                                    orig_idx
                                                )
                                            }
                                        } else {
                                            String::new()
                                        };
                                    ui.label(
                                        RichText::new(badge_text)
                                            .small()
                                            .color(ui.visuals().weak_text_color()),
                                    );
                                }
                            },
                        );

                        // Transport controls
                        ui.horizontal(|ui| {
                            let play_icon = if self.playback_playing { FA_PAUSE } else { FA_PLAY };
                            let play_tooltip = if self.playback_playing { i18n.tr("inbetween.pause") } else { i18n.tr("inbetween.play") };
                            if ui.button(play_icon).on_hover_text(play_tooltip).clicked() {
                                self.playback_playing = !self.playback_playing;
                            }

                            if ui.small_button(FA_STEP_PREV).clicked() {
                                self.playback_playing = false;
                                let len = self.cached_textures.len().max(1);
                                self.current_preview_index = (self.current_preview_index + len - 1) % len;
                            }
                            if ui.small_button(FA_STEP_NEXT).clicked() {
                                self.playback_playing = false;
                                let len = self.cached_textures.len().max(1);
                                self.current_preview_index = (self.current_preview_index + 1) % len;
                            }

                            ui.add(egui::Slider::new(&mut self.playback_fps, 1.0..=24.0).suffix(" fps"));
                        });

                        ui.add_space(4.0);

                        // Mini filmstrip thumbnails (multi-row with vertical scroll)
                        egui::ScrollArea::vertical()
                            .id_salt("inbetween_filmstrip_scroll")
                            .min_scrolled_height(96.0)
                            .max_height(96.0)
                            .show(ui, |ui| {
                                ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                                ui.horizontal_wrapped(|ui| {
                                    for (i, (tex, (_, is_gen, _))) in self.cached_textures.iter().zip(&self.cached_frames).enumerate() {
                                        let is_active = i == self.current_preview_index;
                                        let thumb_size = vec2(26.0, 26.0);
                                        let (th_rect, th_resp) = ui.allocate_exact_size(thumb_size, Sense::click());
                                        draw_preview_background(ui.painter(), th_rect, bg.0, bg.1, 4.0);
                                        ui.painter().image(
                                            tex.id(),
                                            th_rect,
                                            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                                            Color32::WHITE,
                                        );
                                        let stroke_color = if is_active {
                                            Color32::from_rgb(0, 180, 255)
                                        } else if *is_gen {
                                            Color32::from_rgb(255, 170, 0)
                                        } else {
                                            Color32::from_gray(70)
                                        };
                                        ui.painter().rect_stroke(th_rect, 0.0, Stroke::new(if is_active { 2.0 } else { 1.0 }, stroke_color), StrokeKind::Outside);

                                        if th_resp.clicked() {
                                            self.current_preview_index = i;
                                            self.playback_playing = false;
                                        }
                                    }
                                });
                            });
                    });
                });

                if params_changed {
                    self.cache_dirty = true;
                    self.gen_in_progress = false;
                    self.gen_pair_index = 0;
                    if is_pointer_down {
                        self.dirty_since = Some(ctx.input(|i| i.time));
                    } else {
                        self.dirty_since = None;
                    }
                    ctx.request_repaint();
                }

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(6.0);

                // Action buttons
                let btn_w = (ui.available_width() - 8.0) * 0.5;
                let btn_label = if self.config.mode == InbetweenMode::AllFrames {
                    format!("{FA_CHECK} {}", i18n.tr("inbetween.btn_generate_all"))
                } else {
                    format!("{FA_CHECK} {}", i18n.tr("inbetween.btn_generate"))
                };

                ui.horizontal(|ui| {
                    if ui
                        .add_sized(
                            [btn_w, 30.0],
                            egui::Button::new(RichText::new(btn_label).strong()),
                        )
                        .clicked()
                    {
                        triggered = Some(self.config.clone());
                        close_requested = true;
                    }

                    if ui
                        .add_sized(
                            [btn_w, 30.0],
                            egui::Button::new(format!("{FA_CLOSE} {}", i18n.tr("modal.new_project.cancel"))),
                        )
                        .clicked()
                    {
                        close_requested = true;
                    }
                });
            });

        if close_requested {
            window_open = false;
        }
        self.open = window_open;
        if !self.open {
            self.cached_textures.clear();
            self.cached_frames.clear();
            self.gen_in_progress = false;
            self.gen_pair_index = 0;
        }

        triggered
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sheet_slicer_auto_detect_cat_walk() {
        let bytes = include_bytes!("../../assets/samples/cat_walk.png");
        let img = image::load_from_memory(bytes)
            .expect("load cat_walk.png")
            .to_rgba8();

        let mut slicer = SheetSlicerModalState::default();
        slicer.open_with_sheet("cat_walk.png".to_string(), img);

        assert_eq!(slicer.frame_w, 80);
        assert_eq!(slicer.frame_h, 64);
        assert_eq!(slicer.margin_x, 0);
        assert_eq!(slicer.margin_y, 0);
        assert_eq!(slicer.spacing_x, 0);
        assert_eq!(slicer.spacing_y, 0);
        assert_eq!(slicer.target_columns, 12);

        let (cols, rows) = slicer.count_detected_frames();
        assert_eq!(cols, 12);
        assert_eq!(rows, 1);
        assert_eq!(slicer.selected_frames.len(), 12);
        assert!(slicer.selected_frames.iter().all(|&selected| selected));
    }

    fn run_test_pass<R>(ctx: &egui::Context, run: impl FnOnce(&egui::Context) -> R) -> R {
        let mut res = None;
        let mut run_opt = Some(run);
        let mut output = ctx.run_pass(egui::RawInput::default(), |ctx| {
            if let Some(f) = run_opt.take() {
                res = Some(f(ctx));
            }
        });
        output.textures_delta.clear();
        res.expect("test pass executed")
    }

    #[test]
    fn test_hotkeys_modal_render() {
        let ctx = egui::Context::default();
        for lang in [crate::i18n::Language::Russian, crate::i18n::Language::English] {
            let i18n = I18n::new(lang);
            let mut open = true;
            let settings = AppSettings::default();
            run_test_pass(&ctx, |ctx| {
                show_hotkeys_modal(ctx, &mut open, &i18n, &settings);
            });
            assert!(open);
        }
    }

    #[test]
    fn test_confirm_exit_modal_render() {
        let ctx = egui::Context::default();
        for lang in [crate::i18n::Language::Russian, crate::i18n::Language::English] {
            let i18n = I18n::new(lang);
            let mut open = true;
            run_test_pass(&ctx, |ctx| {
                let confirmed = show_confirm_exit_app_modal(ctx, &i18n, &mut open);
                assert!(!confirmed);
            });
            assert!(open);
        }
    }

    #[test]
    fn test_all_confirmation_modals_render() {
        let ctx = egui::Context::default();
        for lang in [crate::i18n::Language::Russian, crate::i18n::Language::English] {
            let i18n = I18n::new(lang);

            // 1. Delete skin modal
            let mut pending_skin = Some((1, "Skin 2".to_string()));
            run_test_pass(&ctx, |ctx| {
                let res = show_confirm_delete_skin_modal(ctx, &i18n, &mut pending_skin);
                assert_eq!(res, None);
            });
            assert!(pending_skin.is_some());

            // 2. Delete frame modal
            let mut pending_frame = Some(2);
            run_test_pass(&ctx, |ctx| {
                let res = show_confirm_delete_frame_modal(ctx, &i18n, &mut pending_frame);
                assert_eq!(res, None);
            });
            assert!(pending_frame.is_some());

            // 2b. Delete layer modal
            let mut pending_layer = Some((1, "Layer 2".to_string()));
            run_test_pass(&ctx, |ctx| {
                let res = show_confirm_delete_layer_modal(ctx, &i18n, &mut pending_layer);
                assert_eq!(res, None);
            });
            assert!(pending_layer.is_some());

            // 3. Close doc modal
            let mut pending_close = Some(0);
            run_test_pass(&ctx, |ctx| {
                let res = show_confirm_close_doc_modal(ctx, &i18n, "cat_walk", &mut pending_close);
                assert_eq!(res, None);
            });
            assert!(pending_close.is_some());

            // 4. Recovery modal
            run_test_pass(&ctx, |ctx| {
                let res = show_recovery_modal(ctx, &i18n, true);
                assert_eq!(res, None);
            });

            // 6. Delete recent project modal
            let mut pending_recent = Some(PathBuf::from("hero.png"));
            run_test_pass(&ctx, |ctx| {
                let res = show_confirm_delete_recent_modal(ctx, &i18n, &mut pending_recent);
                assert_eq!(res, None);
            });
            assert!(pending_recent.is_some());

            // 7. Delete palette slot modal
            let mut pending_slot = Some((0, [255, 0, 0, 255]));
            run_test_pass(&ctx, |ctx| {
                let res = show_confirm_delete_palette_slot_modal(ctx, &i18n, &mut pending_slot);
                assert_eq!(res, None);
            });
            assert!(pending_slot.is_some());

            // 8. Delete pivot point modal
            let mut pending_pt = Some((0, "Head".to_string()));
            run_test_pass(&ctx, |ctx| {
                let res = show_confirm_delete_pivot_point_modal(ctx, &i18n, &mut pending_pt);
                assert_eq!(res, None);
            });
            assert!(pending_pt.is_some());

            // 9. Delete tag modal
            let mut pending_tag = Some((0, "Run".to_string()));
            run_test_pass(&ctx, |ctx| {
                let res = show_confirm_delete_tag_modal(ctx, &i18n, &mut pending_tag);
                assert_eq!(res, None);
            });
            assert!(pending_tag.is_some());

            // 10. Replace color modal
            let mut replace_color = ReplaceColorModalState::default();
            replace_color.open_with([255, 0, 0, 255], [0, 255, 0, 255], true);
            run_test_pass(&ctx, |ctx| {
                let res = replace_color.show(
                    ctx,
                    &i18n,
                    [255, 0, 0, 255],
                    [0, 255, 0, 255],
                    None,
                    None,
                );
                assert_eq!(res, None);
            });
            assert!(replace_color.open);

            // 11. Modify selection modal
            let mut modify_sel = ModifySelectionModalState {
                open: true,
                ..Default::default()
            };
            run_test_pass(&ctx, |ctx| {
                let res = modify_sel.show(ctx, &i18n);
                assert_eq!(res, None);
            });
            assert!(modify_sel.open);

            // 12. Outline FX modal
            let mut outline_fx = OutlineFxModalState {
                open: true,
                ..Default::default()
            };
            run_test_pass(&ctx, |ctx| {
                let res = outline_fx.show(
                    ctx,
                    &i18n,
                    [255, 255, 255, 255],
                    [0, 0, 0, 255],
                    &[],
                    None,
                );
                assert_eq!(res, None);
            });
            assert!(outline_fx.open);

            // 13. Convolution matrix modal
            let mut convolution = ConvolutionModalState {
                open: true,
                ..Default::default()
            };
            run_test_pass(&ctx, |ctx| {
                let res = convolution.show(ctx, &i18n);
                assert_eq!(res, None);
            });
            assert!(convolution.open);

            // 14. Remap palette modal
            let mut remap_palette = RemapPaletteModalState {
                open: true,
                ..Default::default()
            };
            run_test_pass(&ctx, |ctx| {
                let res = remap_palette.show(ctx, &i18n);
                assert_eq!(res, None);
            });
            assert!(remap_palette.open);

            // 15. Free rotate modal
            let mut rotate_modal = RotateModalState {
                open: true,
                ..Default::default()
            };
            run_test_pass(&ctx, |ctx| {
                let res = rotate_modal.show(ctx, &i18n);
                assert_eq!(res, None);
            });
            assert!(rotate_modal.open);

            // 16. Export packed atlas modal
            let mut pack_modal = ExportPackedAtlasModalState {
                open: true,
                ..Default::default()
            };
            run_test_pass(&ctx, |ctx| {
                let res = pack_modal.show(ctx, &i18n, None);
                assert_eq!(res, None);
            });
            assert!(pack_modal.open);

            // 17. Bake sketch modal
            let mut bake_sketch = BakeSketchModalState {
                open: true,
                ..Default::default()
            };
            bake_sketch.open_with(true, &[[255, 0, 0, 255], [0, 255, 0, 255]], false, false, Some([0, 0, 0]), Some([0, 0, 0]), true);
            run_test_pass(&ctx, |ctx| {
                let res = bake_sketch.show(ctx, &i18n);
                assert_eq!(res, None);
            });
            assert!(bake_sketch.open);

            // 18. Extract palette modal
            let mut extract_palette = ExtractPaletteModalState::default();
            let test_img = image::RgbaImage::from_pixel(4, 4, image::Rgba([255, 0, 0, 255]));
            extract_palette.open_with("test_sheet".to_string(), &test_img, 64);
            run_test_pass(&ctx, |ctx| {
                let res = extract_palette.show(ctx, &i18n);
                assert_eq!(res, None);
            });
            assert!(extract_palette.open);

            // 19. Pixel filters modal
            let mut pixel_filters = PixelFiltersModalState::default();
            pixel_filters.open_with(true);
            run_test_pass(&ctx, |ctx| {
                let res = pixel_filters.show(ctx, &i18n);
                assert_eq!(res, None);
            });
            assert!(pixel_filters.open);

            // 20. Configure hotkeys modal
            let mut cfg_hotkeys = ConfigureHotkeysModalState {
                open: true,
                ..Default::default()
            };
            let mut test_settings = AppSettings::default();
            run_test_pass(&ctx, |ctx| {
                let changed = cfg_hotkeys.show(ctx, &i18n, &mut test_settings);
                assert!(!changed);
            });
            assert!(cfg_hotkeys.open);

            // 21. Export WebM modal
            let webm_proj = Project::new(ProjectMetadata::default());
            let mut export_webm = ExportWebmModalState {
                open: true,
                ..Default::default()
            };
            run_test_pass(&ctx, |ctx| {
                let res = export_webm.show(ctx, &i18n, &webm_proj);
                assert_eq!(res, None);
            });
            assert!(export_webm.open);
        }
    }

    #[test]
    fn test_new_project_wizard_presets_and_defaults() {
        assert!(NewProjectWizardState::FRAME_PRESETS.iter().any(|&(w, h, label)| w == 256 && h == 256 && label == "256×256"));
        assert!(NewProjectWizardState::FRAME_PRESETS.iter().any(|&(w, h, label)| w == 480 && h == 270 && label == "480×270"));

        let mut wizard = NewProjectWizardState::from_settings(&crate::io::settings::NewProjectDefaults {
            is_animation_atlas: false,
            frame_width: 256,
            frame_height: 256,
            frame_count: 8,
            columns: 8,
            selected_palette_preset: 2,
            color_limit_index: 3,
        });

        assert_eq!(wizard.project_type, WizardProjectType::StaticSprite);
        assert_eq!(wizard.frame_width, 256);
        assert_eq!(wizard.frame_height, 256);

        wizard.reset_to_defaults();
        assert_eq!(wizard.project_type, WizardProjectType::AnimationAtlas);
        assert_eq!(wizard.frame_width, 48);
        assert_eq!(wizard.frame_height, 48);
        assert_eq!(wizard.frame_count, 4);
    }

    fn collect_text_rects_by_value(shape: &egui::Shape, needle: &str, out: &mut Vec<egui::Rect>) {
        match shape {
            egui::Shape::Text(text) => {
                if text.galley.text() == needle {
                    out.push(text.visual_bounding_rect());
                }
            }
            egui::Shape::Vec(shapes) => {
                for s in shapes {
                    collect_text_rects_by_value(s, needle, out);
                }
            }
            _ => {}
        }
    }

    #[test]
    fn test_bake_sketch_color_tuning_sliders_aligned() {
        let ctx = egui::Context::default();
        let i18n = I18n::new(crate::i18n::Language::En);
        let mut bake_sketch = BakeSketchModalState::default();
        bake_sketch.open_with(
            true,
            &[[255, 0, 0, 255], [0, 255, 0, 255]],
            false,
            false,
            Some([0, 0, 0]),
            Some([0, 0, 0]),
            true,
        );
        bake_sketch.settings.brightness = 11;
        bake_sketch.settings.contrast = 22;
        bake_sketch.settings.saturation = 33;

        let mut output = egui::FullOutput::default();
        for _ in 0..3 {
            let raw_input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1280.0, 900.0),
                )),
                ..Default::default()
            };
            output = ctx.run_ui(raw_input, |ui| {
                let _ = bake_sketch.show(ui.ctx(), &i18n);
            });
            output.textures_delta.clear();
        }

        let find_first = |needle: &str| {
            let mut rects = Vec::new();
            for cs in &output.shapes {
                collect_text_rects_by_value(&cs.shape, needle, &mut rects);
            }
            *rects
                .first()
                .unwrap_or_else(|| panic!("Expected '{needle}' to be rendered in Bake Sketch modal"))
        };

        let r11 = find_first("11");
        let r22 = find_first("22");
        let r33 = find_first("33");

        assert!(
            (r11.center().x - r22.center().x).abs() <= 1.0
                && (r11.center().x - r33.center().x).abs() <= 1.0,
            "Expected Brightness ('11' at x={}), Contrast ('22' at x={}), and Saturation ('33' at x={}) value fields to be vertically aligned",
            r11.center().x,
            r22.center().x,
            r33.center().x
        );
    }
}
