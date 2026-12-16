use crate::canvas::overlays::SelectedGuide;
use crate::canvas::viewport::BackgroundMode;
use crate::i18n::I18n;
use crate::io::autosave::AutosaveService;
use crate::io::export::{encode_animated_gif_bytes, encode_scaled_png_bytes};
use crate::io::settings::{AppSettings, HotkeyAction};
use crate::io::storage::{IoEvent, IoManager};
use crate::io::updater::UpdateChecker;
use crate::model::document::ProjectDocument;
use crate::model::palette::{
    remap_pixels_to_palette_with_matcher, remove_duplicate_colors, remove_unused_colors,
    sort_palette_colors, PaletteColorMatcher, PaletteSortCriterion,
};
use crate::model::project::Project;
use crate::model::inbetween::InbetweenMode;
use crate::theme::{setup_custom_fonts, AppTheme, FA_CLOSE, FA_PLUS};
use crate::tools::fill::auto_outline_region;
use crate::tools::filters::{
    apply_curves_in_region, apply_desaturate_in_region, apply_despeckle_in_region,
    apply_posterize_in_region, cleanup_stray_pixels_in_region, CurvesChannel, CurvesFilterConfig,
    DesaturateMode,
};
use crate::tools::transforms::{
    flip_region_horizontal, flip_region_vertical, flip_selection_horizontal,
    flip_selection_vertical, nudge_region, nudge_selection_region, rotate_region_90_cw,
    rotate_region_arbitrary, rotate_selection_90_cw, rotate_selection_arbitrary,
};
use crate::tools::{ToolKind, ToolSettings};
use crate::ui::bottom_dock::show_bottom_dock;
use crate::ui::center_workspace::show_center_workspace;
use crate::ui::left_dock::show_left_dock;
use crate::ui::modals::{
    show_about_modal, show_confirm_close_doc_modal, show_confirm_delete_frame_modal,
    show_confirm_delete_layer_modal,
    show_confirm_delete_palette_slot_modal, show_confirm_delete_pivot_point_modal,
    show_confirm_delete_recent_modal, show_confirm_delete_skin_modal,
    show_confirm_delete_tag_modal, show_confirm_exit_app_modal, show_hotkeys_modal,
    show_recovery_modal, ColorAdjustAction, ColorAdjustModalState, ConfigureHotkeysModalState,
    ConfirmCloseDocAction, ConvolutionAction, ConvolutionModalState, BatchExportModalState,
    ExportGifModalState, ExportPackedAtlasModalState, ExportScaledPngModalState,
    ExportWebmModalState,
    ModifySelectionMode, ModifySelectionModalState, NewProjectWizardState, WizardProjectType,
    OutlineFxAction, OutlineFxModalState, PixelFiltersAction, PixelFiltersModalState,
    PixelFiltersTab, ReGridModalState, RecoveryAction, RemapPaletteAction,
    RemapPaletteModalState, ReplaceColorAction, ReplaceColorModalState, Resize9GridModalState,
    RotateAction, RotateModalState, SheetSlicerModalState, BakeSketchAction, BakeSketchModalState,
    ExtractPaletteAction, ExtractPaletteModalState, InbetweenModalState,
};
use crate::model::sketch::BakePaletteSource;
use crate::tools::selection::SelectionModifyShape;
use crate::ui::cloth_modal::ClothGenModalState;
use crate::ui::light25d_modal::Light25dModalState;
use crate::ui::particle_modal::ParticleGenModalState;
use crate::ui::styled_text_modal::StyledTextModalState;
use crate::ui::tilemap_modal::{TilemapApplyAction, TilemapModalState};
use crate::io::mcp_server::{
    build_project_from_mcp_args, execute_mcp_tool_on_project, project_from_mcp_snapshot,
    McpServerHandle, McpSyncKey,
};
use crate::ui::mcp_modal::{McpModalState, McpUiAction};
use crate::ui::fire_modal::FireGenModalState;
use crate::ui::phase1_modals::{
    CommandId, CommandPaletteState, FullscreenPreviewModalState, NineSliceModalState,
    OffsetWrapModalState, ProcAnimModalState, SlashArcModalState, VisualHistoryModalState,
};
use crate::ui::right_dock::show_right_dock;
use crate::ui::start_screen::{show_start_screen, StartScreenAction};
use crate::ui::top_bar::{show_top_bars, WorkspaceLayoutPreset};
use egui::{Color32, Context, Panel};
use image::Rgba;
use serde::{Deserialize, Serialize};

pub const CLIPBOARD_PREFIX: &str = "ONIANVIL_CLIPBOARD:";

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PixelClipboard {
    pub pixels: Vec<((i32, i32), [u8; 4])>,
}

#[allow(clippy::enum_variant_names)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PendingAfterSave {
    CloseDoc(u64),
    CloseApp,
    CloseDocThenApp(u64),
}

#[derive(Clone, Debug, PartialEq)]
pub struct PixelFiltersPreviewKey {
    pub tab: PixelFiltersTab,
    pub curves_channel: CurvesChannel,
    pub curves_shadow: f32,
    pub curves_midtone: f32,
    pub curves_highlight: f32,
    pub posterize_levels: u8,
    pub desaturate_mode: DesaturateMode,
    pub desaturate_strength: f32,
    pub despeckle_threshold: u8,
    pub despeckle_preserve_alpha: bool,
    pub all_frames: bool,
    pub in_selection_only: bool,
}

impl PixelFiltersPreviewKey {
    fn from_modal(modal: &PixelFiltersModalState, has_selection: bool) -> Self {
        Self {
            tab: modal.tab,
            curves_channel: modal.curves_cfg.channel,
            curves_shadow: modal.curves_cfg.shadow,
            curves_midtone: modal.curves_cfg.midtone,
            curves_highlight: modal.curves_cfg.highlight,
            posterize_levels: modal.posterize_levels,
            desaturate_mode: modal.desaturate_mode,
            desaturate_strength: modal.desaturate_strength,
            despeckle_threshold: modal.despeckle_threshold,
            despeckle_preserve_alpha: modal.despeckle_preserve_alpha,
            all_frames: modal.all_frames,
            in_selection_only: modal.in_selection_only && has_selection,
        }
    }
}

pub struct OniAnvilApp {
    pub i18n: I18n,
    pub clipboard: Option<PixelClipboard>,
    pub documents: Vec<ProjectDocument>,
    pub active_doc_idx: usize,
    pub pending_close_doc_idx: Option<usize>,
    pub settings: AppSettings,
    pub tools: ToolSettings,
    pub io: IoManager,
    pub autosave: AutosaveService,
    pub update_checker: UpdateChecker,
    pub wizard: NewProjectWizardState,
    pub regrid_modal: ReGridModalState,
    pub inbetween_modal: InbetweenModalState,
    pub resize9_modal: Resize9GridModalState,
    pub slicer_modal: SheetSlicerModalState,
    pub export_png_modal: ExportScaledPngModalState,
    pub export_gif_modal: ExportGifModalState,
    pub export_webm_modal: ExportWebmModalState,
    pub replace_color_modal: ReplaceColorModalState,
    pub color_adjust_modal: ColorAdjustModalState,
    pub modify_selection_modal: ModifySelectionModalState,
    pub outline_fx_modal: OutlineFxModalState,
    pub convolution_modal: ConvolutionModalState,
    pub pixel_filters_modal: PixelFiltersModalState,
    pub remap_palette_modal: RemapPaletteModalState,
    pub extract_palette_modal: ExtractPaletteModalState,
    pub bake_sketch_modal: BakeSketchModalState,
    pub last_bake_sketch_preview_settings: Option<crate::model::sketch::BakeSketchSettings>,
    pub last_bake_sketch_preview_frame: Option<usize>,
    pub last_remap_palette_preview_action: Option<RemapPaletteAction>,
    pub last_remap_palette_preview_frame: Option<usize>,
    pub last_remap_palette_preview_enabled: bool,
    pub last_replace_color_preview_action: Option<ReplaceColorAction>,
    pub last_replace_color_preview_frame: Option<usize>,
    pub last_replace_color_preview_enabled: bool,
    pub last_color_adjust_preview_action: Option<ColorAdjustAction>,
    pub last_color_adjust_preview_frame: Option<usize>,
    pub last_color_adjust_preview_enabled: bool,
    pub last_outline_fx_preview_action: Option<OutlineFxAction>,
    pub last_outline_fx_preview_frame: Option<usize>,
    pub last_outline_fx_preview_enabled: bool,
    pub last_convolution_preview_action: Option<ConvolutionAction>,
    pub last_convolution_preview_frame: Option<usize>,
    pub last_convolution_preview_enabled: bool,
    pub last_pixel_filters_preview_key: Option<PixelFiltersPreviewKey>,
    pub last_pixel_filters_preview_frame: Option<usize>,
    pub last_pixel_filters_preview_enabled: bool,
    pub last_rotate_preview_action: Option<RotateAction>,
    pub last_rotate_preview_frame: Option<usize>,
    pub last_rotate_preview_enabled: bool,
    pub last_offset_wrap_preview: Option<(i32, i32, bool)>,
    pub last_offset_wrap_preview_frame: Option<usize>,
    pub last_offset_wrap_preview_enabled: bool,
    pub fx_preview_debounce_until: Option<f64>,
    pub last_modify_selection_preview: Option<(ModifySelectionMode, SelectionModifyShape, i32, bool)>,
    pub rotate_modal: RotateModalState,
    pub pack_atlas_modal: ExportPackedAtlasModalState,
    pub batch_export_modal: BatchExportModalState,
    pub command_palette: CommandPaletteState,
    pub history_modal: VisualHistoryModalState,
    pub offset_wrap_modal: OffsetWrapModalState,
    pub fullscreen_preview_modal: FullscreenPreviewModalState,
    pub proc_anim_modal: ProcAnimModalState,
    pub slash_arc_modal: SlashArcModalState,
    pub fire_gen_modal: FireGenModalState,
    pub cloth_gen_modal: ClothGenModalState,
    pub light25d_modal: Light25dModalState,
    pub particle_gen_modal: ParticleGenModalState,
    pub styled_text_modal: StyledTextModalState,
    pub tilemap_modal: TilemapModalState,
    pub mcp_modal: McpModalState,
    pub mcp_server: Option<McpServerHandle>,
    pub nine_slice_modal: NineSliceModalState,
    pub pending_after_save: Option<PendingAfterSave>,
    pub pending_delete_doc_id: Option<u64>,
    pub pending_delete_frame: Option<usize>,
    pub pending_delete_layer: Option<(usize, String)>,
    pub pending_delete_skin: Option<(usize, String)>,
    pub pending_delete_palette_slot: Option<(usize, [u8; 4])>,
    pub pending_delete_pivot_point: Option<(usize, String)>,
    pub pending_delete_tag: Option<(usize, String)>,
    pub pending_delete_recent: Option<std::path::PathBuf>,
    pub show_left_dock: bool,
    pub show_right_dock: bool,
    pub show_bottom_dock: bool,
    pub focus_saved_docks: Option<(bool, bool, bool)>,
    pub show_about_modal: bool,
    pub show_hotkeys_modal: bool,
    pub configure_hotkeys_modal: ConfigureHotkeysModalState,
    pub show_confirm_exit_modal: bool,
    pub confirmed_exit: bool,
    pub app_theme: AppTheme,
    pub status_key: &'static str,
    pub logo_texture: Option<egui::TextureHandle>,
    pub modal_preview_backup: Option<(usize, usize, image::RgbaImage)>,
    pub modal_selection_preview_backup: Option<(usize, crate::tools::selection::SelectionMask)>,
    pub last_window_title: String,
    #[allow(dead_code)]
    pub enforced_min_window_size: bool,
    pub clear_focus_next_frame: bool,
}

impl OniAnvilApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        setup_custom_fonts(&cc.egui_ctx);
        let logo_texture = crate::theme::load_app_logo_texture(&cc.egui_ctx);
        let settings = AppSettings::load(cc.storage);
        settings.theme.apply(&cc.egui_ctx);
        let update_checker = UpdateChecker::start(cc.egui_ctx.clone());
        let autosave = AutosaveService::new(cc.storage);
        let tools = ToolSettings {
            two_columns: settings.tools_two_columns,
            ..Default::default()
        };

        Self {
            i18n: I18n::new(settings.language),
            clipboard: None,
            documents: Vec::new(),
            active_doc_idx: 0,
            pending_close_doc_idx: None,
            settings: settings.clone(),
            tools,
            io: IoManager::new(),
            autosave,
            update_checker,
            wizard: NewProjectWizardState::from_settings(&settings.new_project),
            regrid_modal: ReGridModalState::default(),
            inbetween_modal: InbetweenModalState::default(),
            resize9_modal: Resize9GridModalState::default(),
            slicer_modal: SheetSlicerModalState::default(),
            export_png_modal: ExportScaledPngModalState::default(),
            export_gif_modal: ExportGifModalState::default(),
            export_webm_modal: ExportWebmModalState::default(),
            replace_color_modal: ReplaceColorModalState::default(),
            color_adjust_modal: ColorAdjustModalState::default(),
            modify_selection_modal: ModifySelectionModalState::default(),
            outline_fx_modal: OutlineFxModalState::default(),
            convolution_modal: ConvolutionModalState::default(),
            pixel_filters_modal: PixelFiltersModalState::default(),
            remap_palette_modal: RemapPaletteModalState::default(),
            extract_palette_modal: ExtractPaletteModalState::default(),
            bake_sketch_modal: BakeSketchModalState::default(),
            last_bake_sketch_preview_settings: None,
            last_bake_sketch_preview_frame: None,
            last_remap_palette_preview_action: None,
            last_remap_palette_preview_frame: None,
            last_remap_palette_preview_enabled: false,
            last_replace_color_preview_action: None,
            last_replace_color_preview_frame: None,
            last_replace_color_preview_enabled: false,
            last_color_adjust_preview_action: None,
            last_color_adjust_preview_frame: None,
            last_color_adjust_preview_enabled: false,
            last_outline_fx_preview_action: None,
            last_outline_fx_preview_frame: None,
            last_outline_fx_preview_enabled: false,
            last_convolution_preview_action: None,
            last_convolution_preview_frame: None,
            last_convolution_preview_enabled: false,
            last_pixel_filters_preview_key: None,
            last_pixel_filters_preview_frame: None,
            last_pixel_filters_preview_enabled: false,
            last_rotate_preview_action: None,
            last_rotate_preview_frame: None,
            last_rotate_preview_enabled: false,
            last_offset_wrap_preview: None,
            last_offset_wrap_preview_frame: None,
            last_offset_wrap_preview_enabled: false,
            fx_preview_debounce_until: None,
            last_modify_selection_preview: None,
            rotate_modal: RotateModalState::default(),
            pack_atlas_modal: ExportPackedAtlasModalState::default(),
            batch_export_modal: BatchExportModalState::default(),
            command_palette: CommandPaletteState::default(),
            history_modal: VisualHistoryModalState::default(),
            offset_wrap_modal: OffsetWrapModalState::default(),
            fullscreen_preview_modal: FullscreenPreviewModalState::default(),
            proc_anim_modal: ProcAnimModalState::default(),
            slash_arc_modal: SlashArcModalState::default(),
            fire_gen_modal: FireGenModalState::default(),
            cloth_gen_modal: ClothGenModalState::default(),
            light25d_modal: Light25dModalState::default(),
            particle_gen_modal: ParticleGenModalState::default(),
            styled_text_modal: StyledTextModalState::default(),
            tilemap_modal: TilemapModalState::default(),
            mcp_modal: McpModalState::default(),
            mcp_server: None,
            nine_slice_modal: NineSliceModalState::default(),
            modal_preview_backup: None,
            modal_selection_preview_backup: None,
            pending_after_save: None,
            pending_delete_doc_id: None,
            pending_delete_frame: None,
            pending_delete_layer: None,
            pending_delete_skin: None,
            pending_delete_palette_slot: None,
            pending_delete_pivot_point: None,
            pending_delete_tag: None,
            pending_delete_recent: None,
            show_left_dock: true,
            show_right_dock: true,
            show_bottom_dock: true,
            focus_saved_docks: None,
            show_about_modal: false,
            show_hotkeys_modal: false,
            configure_hotkeys_modal: ConfigureHotkeysModalState::default(),
            show_confirm_exit_modal: false,
            confirmed_exit: false,
            app_theme: settings.theme,
            status_key: "app.status.ready",
            logo_texture,
            last_window_title: String::new(),
            enforced_min_window_size: false,
            clear_focus_next_frame: false,
        }
    }

    fn sync_global_background_if_changed(
        &mut self,
        prev_bg: Option<(BackgroundMode, [u8; 4])>,
    ) {
        let cur_bg = self
            .documents
            .get(self.active_doc_idx)
            .map(|d| (d.viewport.background_mode, d.viewport.custom_bg_color));
        if let (Some(prev), Some((mode, color))) = (prev_bg, cur_bg) {
            if prev != (mode, color) {
                self.settings.background_mode = mode;
                self.settings.custom_bg_color = color;
                for doc in &mut self.documents {
                    doc.viewport.background_mode = mode;
                    doc.viewport.custom_bg_color = color;
                }
                let _ = self.settings.save();
            }
        }
    }

    pub fn open_project_doc(&mut self, proj: Project) {
        if let Some(path) = &proj.file_path {
            self.settings.add_recent(path.clone());
        }
        let mut doc = ProjectDocument::new(proj);
        doc.viewport.background_mode = self.settings.background_mode;
        doc.viewport.custom_bg_color = self.settings.custom_bg_color;
        doc.viewport.needs_fit_to_view = true;
        self.documents.push(doc);
        self.active_doc_idx = self.documents.len() - 1;
    }

    pub fn open_recent_project(&mut self, path: std::path::PathBuf) {
        if let Some(existing_idx) = self.documents.iter().position(|d| d.project.file_path.as_ref() == Some(&path)) {
            self.active_doc_idx = existing_idx;
            self.status_key = "app.status.project_loaded";
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            if self.documents.get(self.active_doc_idx).and_then(|d| d.project.file_path.as_ref()) == Some(&path) {
                return;
            }
            match IoManager::load_from_native_path(&path) {
                Ok(loaded) => {
                    self.open_project_doc(loaded);
                    self.status_key = "app.status.project_loaded";
                }
                Err(e) => {
                    log::warn!("Failed to load recent project {:?}: {}", path, e);
                    self.settings.remove_recent(&path);
                    self.status_key = "app.status.load_error";
                }
            }
        }
    }

    pub fn request_close_doc(&mut self, idx: usize) {
        if idx >= self.documents.len() {
            return;
        }
        if self.documents[idx].project.has_unsaved_changes {
            self.pending_close_doc_idx = Some(idx);
        } else {
            self.close_doc_now(idx);
        }
    }

    fn doc_index_by_id(&self, doc_id: u64) -> Option<usize> {
        self.documents.iter().position(|d| d.id == doc_id)
    }

    fn clear_pending_document_deletes(&mut self) {
        self.pending_delete_doc_id = None;
        self.pending_delete_frame = None;
        self.pending_delete_layer = None;
        self.pending_delete_skin = None;
        self.pending_delete_palette_slot = None;
        self.pending_delete_pivot_point = None;
        self.pending_delete_tag = None;
    }

    pub fn close_doc_now(&mut self, idx: usize) {
        if idx < self.documents.len() {
            let closed_id = self.documents[idx].id;
            if self.pending_delete_doc_id == Some(closed_id) {
                self.clear_pending_document_deletes();
            }
            if let Some((b_idx, _, _)) = &mut self.modal_preview_backup {
                if *b_idx == idx {
                    self.modal_preview_backup = None;
                    self.reset_modal_preview_cache();
                } else if *b_idx > idx {
                    *b_idx -= 1;
                }
            }
            if let Some((b_idx, _)) = &mut self.modal_selection_preview_backup {
                if *b_idx == idx {
                    self.modal_selection_preview_backup = None;
                    self.last_modify_selection_preview = None;
                } else if *b_idx > idx {
                    *b_idx -= 1;
                }
            }
            if let Some(p) = &mut self.pending_close_doc_idx {
                if *p == idx {
                    self.pending_close_doc_idx = None;
                } else if *p > idx {
                    *p -= 1;
                }
            }
            match &self.pending_after_save {
                Some(PendingAfterSave::CloseDoc(id)) if *id == closed_id => {
                    self.pending_after_save = None;
                }
                Some(PendingAfterSave::CloseDocThenApp(id)) if *id == closed_id => {
                    self.pending_after_save = Some(PendingAfterSave::CloseApp);
                }
                _ => {}
            }

            self.documents.remove(idx);
            if self.documents.is_empty() {
                self.active_doc_idx = 0;
                self.regrid_modal.open = false;
                self.inbetween_modal.open = false;
                self.resize9_modal.open = false;
                self.export_png_modal.open = false;
                self.export_gif_modal.open = false;
                self.export_webm_modal.open = false;
                self.replace_color_modal.open = false;
                self.replace_color_modal.picking = None;
                self.color_adjust_modal.open = false;
                self.modify_selection_modal.open = false;
                self.outline_fx_modal.open = false;
                self.convolution_modal.open = false;
                self.pixel_filters_modal.open = false;
                self.remap_palette_modal.open = false;
                self.extract_palette_modal.close();
                self.bake_sketch_modal.open = false;
                self.rotate_modal.open = false;
                self.pack_atlas_modal.open = false;
                self.batch_export_modal.open = false;
                self.command_palette.open = false;
                self.history_modal.open = false;
                self.offset_wrap_modal.open = false;
                self.fullscreen_preview_modal.open = false;
                self.proc_anim_modal.open = false;
                self.slash_arc_modal.open = false;
                self.fire_gen_modal.open = false;
                self.cloth_gen_modal.open = false;
                self.light25d_modal.open = false;
                self.particle_gen_modal.open = false;
                self.styled_text_modal.open = false;
                self.tilemap_modal.open = false;
                self.nine_slice_modal.open = false;
                self.pending_delete_frame = None;
                self.pending_delete_layer = None;
                self.pending_delete_skin = None;
                self.pending_delete_pivot_point = None;
                self.pending_delete_tag = None;
            } else if self.active_doc_idx >= self.documents.len() {
                self.active_doc_idx = self.documents.len() - 1;
            } else if self.active_doc_idx > idx {
                self.active_doc_idx -= 1;
            }
        }
    }

    pub fn perform_undo(&mut self) {
        if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
            doc.perform_undo();
        }
    }

    pub fn perform_redo(&mut self) {
        if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
            doc.perform_redo();
        }
    }

    pub fn apply_flip_horizontal(&mut self) {
        let batch = self.tools.batch_mode;
        if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
            if doc.project.active_layer_locked() {
                return;
            }
            doc.record_history();
            let fw = doc.project.metadata.frame_width;
            let fh = doc.project.metadata.frame_height;
            let frames: Vec<usize> = if batch {
                (0..doc.project.metadata.frame_count as usize).collect()
            } else {
                vec![doc.project.active_frame]
            };
            if !doc.renderer.selection.is_empty() {
                let mut last_new = None;
                for f_idx in frames {
                    let (ox, oy) = doc.project.metadata.frame_origin(f_idx);
                    let np = flip_selection_horizontal(
                        &mut doc.project.atlas_rgba,
                        ox,
                        oy,
                        fw,
                        fh,
                        &doc.renderer.selection.pixels,
                    );
                    last_new = Some(np);
                }
                if let Some(np) = last_new {
                    doc.renderer.selection.set_pixels(np);
                }
            } else {
                for f_idx in frames {
                    let (ox, oy) = doc.project.metadata.frame_origin(f_idx);
                    flip_region_horizontal(&mut doc.project.atlas_rgba, ox, oy, fw, fh);
                }
            }
            doc.project.canvas_dirty = true;
        }
    }

    pub fn apply_flip_vertical(&mut self) {
        let batch = self.tools.batch_mode;
        if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
            if doc.project.active_layer_locked() {
                return;
            }
            doc.record_history();
            let fw = doc.project.metadata.frame_width;
            let fh = doc.project.metadata.frame_height;
            let frames: Vec<usize> = if batch {
                (0..doc.project.metadata.frame_count as usize).collect()
            } else {
                vec![doc.project.active_frame]
            };
            if !doc.renderer.selection.is_empty() {
                let mut last_new = None;
                for f_idx in frames {
                    let (ox, oy) = doc.project.metadata.frame_origin(f_idx);
                    let np = flip_selection_vertical(
                        &mut doc.project.atlas_rgba,
                        ox,
                        oy,
                        fw,
                        fh,
                        &doc.renderer.selection.pixels,
                    );
                    last_new = Some(np);
                }
                if let Some(np) = last_new {
                    doc.renderer.selection.set_pixels(np);
                }
            } else {
                for f_idx in frames {
                    let (ox, oy) = doc.project.metadata.frame_origin(f_idx);
                    flip_region_vertical(&mut doc.project.atlas_rgba, ox, oy, fw, fh);
                }
            }
            doc.project.canvas_dirty = true;
        }
    }

    pub fn apply_rotate_90_cw(&mut self) {
        let batch = self.tools.batch_mode;
        if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
            if doc.project.active_layer_locked() {
                return;
            }
            doc.record_history();
            let fw = doc.project.metadata.frame_width;
            let fh = doc.project.metadata.frame_height;
            let frames: Vec<usize> = if batch {
                (0..doc.project.metadata.frame_count as usize).collect()
            } else {
                vec![doc.project.active_frame]
            };
            if !doc.renderer.selection.is_empty() {
                let mut last_new = None;
                for f_idx in frames {
                    let (ox, oy) = doc.project.metadata.frame_origin(f_idx);
                    let np = rotate_selection_90_cw(
                        &mut doc.project.atlas_rgba,
                        ox,
                        oy,
                        fw,
                        fh,
                        &doc.renderer.selection.pixels,
                    );
                    last_new = Some(np);
                }
                if let Some(np) = last_new {
                    doc.renderer.selection.set_pixels(np);
                }
            } else {
                for f_idx in frames {
                    let (ox, oy) = doc.project.metadata.frame_origin(f_idx);
                    rotate_region_90_cw(&mut doc.project.atlas_rgba, ox, oy, fw, fh);
                }
            }
            doc.project.canvas_dirty = true;
        }
    }

    pub fn apply_rotate_arbitrary(&mut self, action: RotateAction) {
        self.reset_modal_preview_cache();
        let batch = action.all_frames;
        if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
            if doc.project.active_layer_locked() {
                return;
            }
            doc.record_history();
            let fw = doc.project.metadata.frame_width;
            let fh = doc.project.metadata.frame_height;
            let frames: Vec<usize> = if batch {
                (0..doc.project.metadata.frame_count as usize).collect()
            } else {
                vec![doc.project.active_frame]
            };
            if !doc.renderer.selection.is_empty() && action.in_selection_only {
                let mut last_new = None;
                for f_idx in frames {
                    let (ox, oy) = doc.project.metadata.frame_origin(f_idx);
                    let np = rotate_selection_arbitrary(
                        &mut doc.project.atlas_rgba,
                        ox,
                        oy,
                        fw,
                        fh,
                        action.angle_deg,
                        action.algorithm,
                        &doc.renderer.selection.pixels,
                    );
                    last_new = Some(np);
                }
                if let Some(np) = last_new {
                    doc.renderer.selection.set_pixels(np);
                }
            } else {
                for f_idx in frames {
                    let (ox, oy) = doc.project.metadata.frame_origin(f_idx);
                    rotate_region_arbitrary(
                        &mut doc.project.atlas_rgba,
                        ox,
                        oy,
                        fw,
                        fh,
                        action.angle_deg,
                        action.algorithm,
                    );
                }
            }
            doc.project.has_unsaved_changes = true;
            doc.project.canvas_dirty = true;
            self.status_key = "app.status.rotated";
        }
    }

    pub fn apply_auto_outline(&mut self) {
        let batch = self.tools.batch_mode;
        let outline_col = self.tools.fg_color;
        if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
            if doc.project.active_layer_locked() {
                return;
            }
            let snap = doc.current_snapshot();
            let fw = doc.project.metadata.frame_width;
            let fh = doc.project.metadata.frame_height;
            let frames: Vec<usize> = if batch {
                (0..doc.project.metadata.frame_count as usize).collect()
            } else {
                vec![doc.project.active_frame]
            };
            let mut changed = false;
            for f_idx in frames {
                let (ox, oy) = doc.project.metadata.frame_origin(f_idx);
                if auto_outline_region(&mut doc.project.atlas_rgba, ox, oy, fw, fh, outline_col) {
                    changed = true;
                }
            }
            if changed {
                doc.history.push(snap);
                doc.project.has_unsaved_changes = true;
                doc.project.canvas_dirty = true;
            }
        }
    }

    pub fn apply_cleanup_stray_pixels(&mut self) {
        let batch = self.tools.batch_mode;
        if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
            if doc.project.active_layer_locked() {
                return;
            }
            let snap = doc.current_snapshot();
            let fw = doc.project.metadata.frame_width;
            let fh = doc.project.metadata.frame_height;
            let frames: Vec<usize> = if batch {
                (0..doc.project.metadata.frame_count as usize).collect()
            } else {
                vec![doc.project.active_frame]
            };
            let sel = if doc.renderer.selection.is_empty() {
                None
            } else {
                Some(&doc.renderer.selection)
            };
            let mut total_removed = 0usize;
            for f_idx in frames {
                let (ox, oy) = doc.project.metadata.frame_origin(f_idx);
                total_removed += cleanup_stray_pixels_in_region(
                    &mut doc.project.atlas_rgba,
                    ox,
                    oy,
                    fw,
                    fh,
                    sel,
                );
            }
            if total_removed > 0 {
                doc.history.push(snap);
                doc.project.has_unsaved_changes = true;
                doc.project.canvas_dirty = true;
                self.status_key = "app.status.filter_applied";
            } else {
                self.status_key = "app.status.ready";
            }
        }
    }

    pub fn apply_outline_fx(&mut self, action: OutlineFxAction) {
        self.reset_modal_preview_cache();
        if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
            if doc.project.active_layer_locked() {
                return;
            }
            let snap = doc.current_snapshot();
            let fw = doc.project.metadata.frame_width;
            let fh = doc.project.metadata.frame_height;
            let sel_pixels = if action.in_selection_only && !doc.renderer.selection.is_empty() {
                Some(&doc.renderer.selection.pixels)
            } else {
                None
            };
            let frames = Self::resolve_outline_target_frames(
                &doc.project.metadata,
                doc.project.active_frame,
                &action,
            );
            let mut changed = false;
            for f_idx in frames {
                let (ox, oy) = doc.project.metadata.frame_origin(f_idx);
                if crate::tools::fill::generate_outline_in_region(
                    &mut doc.project.atlas_rgba,
                    ox,
                    oy,
                    fw,
                    fh,
                    action.color,
                    action.thickness,
                    action.corner_style,
                    action.placement,
                    sel_pixels,
                ) {
                    changed = true;
                }
            }
            doc.project.canvas_dirty = true;
            if changed {
                doc.history.push(snap);
                doc.project.has_unsaved_changes = true;
                self.status_key = "app.status.outline_generated";
            }
        }
    }

    fn resolve_outline_target_frames(
        meta: &crate::model::metadata::ProjectMetadata,
        active_frame: usize,
        action: &OutlineFxAction,
    ) -> Vec<usize> {
        let max_f = meta.frame_count as usize;
        if action.all_frames {
            (0..max_f).collect()
        } else if let Some(tag_idx) = action.target_tag {
            if let Some(tag) = meta.tags.get(tag_idx) {
                let s = tag.start_frame.min(max_f.saturating_sub(1));
                let e = tag.end_frame.min(max_f.saturating_sub(1)).max(s);
                return (s..=e).collect();
            }
            vec![active_frame]
        } else {
            vec![active_frame]
        }
    }

    fn apply_generated_frames_to_doc(
        &mut self,
        generated: Vec<image::RgbaImage>,
        append_after_current: bool,
    ) {
        if generated.is_empty() {
            return;
        }
        if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
            if doc.project.active_layer_locked() {
                return;
            }
            let snap = doc.current_snapshot();
            doc.project.splice_generated_frames(generated, append_after_current);
            doc.history.push(snap);
            self.status_key = "app.status.filter_applied";
        }
    }

    fn apply_generated_frames_to_new_layer(
        &mut self,
        layer_name: &str,
        generated: Vec<image::RgbaImage>,
    ) {
        if generated.is_empty() {
            return;
        }
        if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
            let snap = doc.current_snapshot();
            doc.project
                .bake_generated_frames_to_top_layer(layer_name.to_string(), generated);
            doc.history.push(snap);
            self.status_key = "app.status.filter_applied";
        }
    }

    fn open_fire_gen_for_active_doc(&mut self) {
        if let Some(doc) = self.documents.get(self.active_doc_idx) {
            self.fire_gen_modal.open_fresh(
                doc.project.metadata.frame_count.max(1) as usize,
                doc.project.metadata.frame_width,
                doc.project.metadata.frame_height,
            );
        }
    }

    fn apply_layout_preset(&mut self, preset: WorkspaceLayoutPreset) {
        match preset {
            WorkspaceLayoutPreset::Default => {
                self.show_left_dock = true;
                self.show_right_dock = true;
                self.show_bottom_dock = true;
                self.focus_saved_docks = None;
            }
            WorkspaceLayoutPreset::Animation => {
                self.show_left_dock = false;
                self.show_right_dock = true;
                self.show_bottom_dock = true;
                self.focus_saved_docks = None;
            }
            WorkspaceLayoutPreset::Focus => {
                if self.show_left_dock || self.show_right_dock || self.show_bottom_dock {
                    self.toggle_focus_mode();
                }
            }
        }
    }

    fn execute_command(&mut self, cmd: CommandId, ctx: &Context) {
        match cmd {
            CommandId::Undo => self.perform_undo(),
            CommandId::Redo => self.perform_redo(),
            CommandId::Copy => self.copy_selection(Some(ctx)),
            CommandId::Cut => self.cut_selection(Some(ctx)),
            CommandId::Paste => self.paste_clipboard(Some(ctx)),
            CommandId::SelectAll => self.select_all(),
            CommandId::InvertSelection => self.invert_selection(),
            CommandId::SelectLayerContent => self.select_layer_content(),
            CommandId::SelectPrimaryColor => self.select_primary_color(),
            CommandId::Deselect => self.deselect(),
            CommandId::FlipHorizontal => self.apply_flip_horizontal(),
            CommandId::FlipVertical => self.apply_flip_vertical(),
            CommandId::Rotate90Cw => self.apply_rotate_90_cw(),
            CommandId::AutoOutline => self.apply_auto_outline(),
            CommandId::ClickOutline => {
                self.tools.click_outline_mode = true;
                self.tools.custom_brush = None;
            }
            CommandId::CleanupStrayPixels => self.apply_cleanup_stray_pixels(),
            CommandId::CanvasSize => {
                if let Some(doc) = self.documents.get(self.active_doc_idx) {
                    self.resize9_modal.open_for(&doc.project);
                }
            }
            CommandId::OffsetWithWrap => self.offset_wrap_modal.open = true,
            CommandId::FocusMode => self.toggle_focus_mode(),
            CommandId::FlipViewH => {
                if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
                    doc.viewport.flip_view_h = !doc.viewport.flip_view_h;
                }
            }
            CommandId::ToggleRulers => {
                if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
                    doc.viewport.show_rulers = !doc.viewport.show_rulers;
                }
            }
            CommandId::ToggleGuides => {
                if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
                    doc.viewport.show_guides = !doc.viewport.show_guides;
                }
            }
            CommandId::FullscreenPreview => {
                if let Some(doc) = self.documents.get(self.active_doc_idx) {
                    self.fullscreen_preview_modal.open_fresh(doc.project.active_frame);
                }
            }
            CommandId::VisualHistory => self.history_modal.open = true,
            CommandId::ProceduralAnimations => {
                if let Some(doc) = self.documents.get(self.active_doc_idx) {
                    self.proc_anim_modal.open_fresh(doc.project.metadata.palette.colors.len());
                }
            }
            CommandId::SlashArc => {
                let fc = self
                    .documents
                    .get(self.active_doc_idx)
                    .map(|d| d.project.metadata.frame_count.max(1) as usize)
                    .unwrap_or(1);
                self.slash_arc_modal.open_fresh(fc);
            }
            CommandId::FireGenerator => self.open_fire_gen_for_active_doc(),
            CommandId::NineSlicePreview => {
                if let Some(doc) = self.documents.get(self.active_doc_idx) {
                    self.nine_slice_modal
                        .open_fresh(doc.project.metadata.frame_width, doc.project.metadata.frame_height);
                }
            }
            CommandId::ExportAseprite => {
                if let Some(doc) = self.documents.get(self.active_doc_idx) {
                    self.io.trigger_export_aseprite_dialog(&doc.project, ctx.clone());
                }
            }
            CommandId::ExportGodotTres => {
                if let Some(doc) = self.documents.get(self.active_doc_idx) {
                    self.io.trigger_export_godot_tres_dialog(&doc.project, ctx.clone());
                }
            }
            CommandId::ExportSpriteJson => {
                if let Some(doc) = self.documents.get(self.active_doc_idx) {
                    self.io.trigger_export_sprite_sheet_json_dialog(&doc.project, ctx.clone());
                }
            }
        }
    }

    fn run_pixel_filter_on_project(
        project: &mut Project,
        selection: &crate::tools::selection::SelectionMask,
        key: &PixelFiltersPreviewKey,
    ) -> bool {
        let fw = project.metadata.frame_width;
        let fh = project.metadata.frame_height;
        let sel_pixels = if key.in_selection_only && !selection.is_empty() {
            Some(&selection.pixels)
        } else {
            None
        };
        let frames: Vec<usize> = if key.all_frames {
            (0..project.metadata.frame_count as usize).collect()
        } else {
            vec![project.active_frame]
        };
        let mut any_changed = false;
        for f_idx in frames {
            let (ox, oy) = project.metadata.frame_origin(f_idx);
            let step_changed = match key.tab {
                PixelFiltersTab::Curves => {
                    let cfg = CurvesFilterConfig {
                        channel: key.curves_channel,
                        shadow: key.curves_shadow,
                        midtone: key.curves_midtone,
                        highlight: key.curves_highlight,
                    };
                    apply_curves_in_region(&mut project.atlas_rgba, ox, oy, fw, fh, &cfg, sel_pixels)
                }
                PixelFiltersTab::Posterize => apply_posterize_in_region(
                    &mut project.atlas_rgba,
                    ox,
                    oy,
                    fw,
                    fh,
                    key.posterize_levels,
                    sel_pixels,
                ),
                PixelFiltersTab::Desaturate => apply_desaturate_in_region(
                    &mut project.atlas_rgba,
                    ox,
                    oy,
                    fw,
                    fh,
                    key.desaturate_mode,
                    key.desaturate_strength,
                    sel_pixels,
                ),
                PixelFiltersTab::Despeckle => apply_despeckle_in_region(
                    &mut project.atlas_rgba,
                    ox,
                    oy,
                    fw,
                    fh,
                    key.despeckle_threshold,
                    key.despeckle_preserve_alpha,
                    sel_pixels,
                ),
            };
            any_changed |= step_changed;
        }
        any_changed
    }

    pub fn apply_pixel_filters(&mut self, action: PixelFiltersAction) {
        self.reset_modal_preview_cache();
        if action != PixelFiltersAction::Apply {
            return;
        }
        if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
            if doc.project.active_layer_locked() {
                return;
            }
            let key = PixelFiltersPreviewKey::from_modal(
                &self.pixel_filters_modal,
                !doc.renderer.selection.is_empty(),
            );
            let snap = doc.current_snapshot();
            let changed = Self::run_pixel_filter_on_project(
                &mut doc.project,
                &doc.renderer.selection,
                &key,
            );
            doc.project.canvas_dirty = true;
            if changed {
                doc.history.push(snap);
                doc.project.has_unsaved_changes = true;
                self.status_key = "app.status.filter_applied";
            }
        }
    }

    pub fn apply_convolution(&mut self, action: ConvolutionAction) {
        self.reset_modal_preview_cache();
        let batch = action.all_frames;
        if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
            if doc.project.active_layer_locked() {
                return;
            }
            let snap = doc.current_snapshot();
            let fw = doc.project.metadata.frame_width;
            let fh = doc.project.metadata.frame_height;
            let sel_pixels = if action.in_selection_only && !doc.renderer.selection.is_empty() {
                Some(&doc.renderer.selection.pixels)
            } else {
                None
            };
            let frames: Vec<usize> = if batch {
                (0..doc.project.metadata.frame_count as usize).collect()
            } else {
                vec![doc.project.active_frame]
            };
            let mut changed = false;
            for f_idx in frames {
                let (ox, oy) = doc.project.metadata.frame_origin(f_idx);
                if crate::tools::filters::apply_convolution_matrix(
                    &mut doc.project.atlas_rgba,
                    ox,
                    oy,
                    fw,
                    fh,
                    &action.kernel,
                    action.divisor,
                    action.bias,
                    action.preserve_alpha,
                    sel_pixels,
                ) {
                    changed = true;
                }
            }
            doc.project.canvas_dirty = true;
            if changed {
                doc.history.push(snap);
                doc.project.has_unsaved_changes = true;
                self.status_key = "app.status.filter_applied";
            }
        }
    }

    pub fn apply_palette_remap(&mut self, action: RemapPaletteAction) {
        self.reset_modal_preview_cache();
        let batch = action.all_frames;
        if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
            if doc.project.active_layer_locked() {
                return;
            }
            let snap = doc.current_snapshot();
            let fw = doc.project.metadata.frame_width;
            let fh = doc.project.metadata.frame_height;
            let sel_pixels = if action.in_selection_only && !doc.renderer.selection.is_empty() {
                Some(&doc.renderer.selection.pixels)
            } else {
                None
            };
            let frames: Vec<usize> = if batch {
                (0..doc.project.metadata.frame_count as usize).collect()
            } else {
                vec![doc.project.active_frame]
            };
            let palette = doc.project.metadata.palette.colors.clone();
            if palette.is_empty() {
                return;
            }
            let mut matcher = PaletteColorMatcher::new(&palette);
            let mut changed = false;
            for f_idx in frames {
                let (ox, oy) = doc.project.metadata.frame_origin(f_idx);
                if remap_pixels_to_palette_with_matcher(
                    &mut doc.project.atlas_rgba,
                    ox,
                    oy,
                    fw,
                    fh,
                    &mut matcher,
                    action.dither,
                    action.dither_strength,
                    sel_pixels,
                ) {
                    changed = true;
                }
            }
            if changed {
                doc.history.push(snap);
                doc.project.has_unsaved_changes = true;
                doc.project.canvas_dirty = true;
                self.status_key = "app.status.palette_remapped";
            }
        }
    }

    pub fn apply_bake_sketch(&mut self, action: BakeSketchAction) {
        self.reset_modal_preview_cache();
        if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
            if doc.project.active_layer_locked() {
                return;
            }
            let snap = doc.current_snapshot();
            let sel = doc.renderer.selection.clone();
            let frames: Vec<usize> = if action.settings.all_frames {
                (0..doc.project.metadata.frame_count as usize).collect()
            } else {
                vec![doc.project.active_frame]
            };
            let mut any_baked = false;
            for f_idx in frames {
                if doc.project.bake_sketch_advanced(f_idx, &action.settings, &sel) {
                    any_baked = true;
                }
            }
            if any_baked {
                if action.settings.set_as_active_palette {
                    if let BakePaletteSource::Predefined(idx) = action.settings.palette_source {
                        let clamped = idx.min(crate::model::palette::PREDEFINED_PALETTES.len().saturating_sub(1));
                        doc.project.metadata.palette = crate::model::palette::PREDEFINED_PALETTES[clamped].to_palette_data();
                    }
                }
                doc.project.sync_active_layer();
                doc.project.has_unsaved_changes = true;
                doc.history.push(snap);
                self.status_key = "app.status.sketch_baked";
            }
        }
    }

    pub fn apply_palette_sort(&mut self, criterion: PaletteSortCriterion) {
        if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
            doc.record_history();
            sort_palette_colors(&mut doc.project.metadata.palette.colors, criterion);
            let active_s = doc.project.metadata.palette.active_swap_index;
            if let Some(swap) = doc.project.metadata.palette.swaps.get_mut(active_s) {
                swap.colors = doc.project.metadata.palette.colors.clone();
            }
            doc.project.has_unsaved_changes = true;
            self.status_key = "app.status.palette_sorted";
        }
    }

    pub fn apply_nudge(&mut self, dx: i32, dy: i32) {
        let batch = self.tools.batch_mode;
        let wrap = self.tools.wrap_around;
        if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
            if doc.project.active_layer_locked() {
                return;
            }
            doc.record_history();
            let fw = doc.project.metadata.frame_width;
            let fh = doc.project.metadata.frame_height;

            if !doc.renderer.selection.is_empty() {
                let (ox, oy) = doc.project.metadata.frame_origin(doc.project.active_frame);
                nudge_selection_region(
                    &mut doc.project.atlas_rgba,
                    ox,
                    oy,
                    fw,
                    fh,
                    dx,
                    dy,
                    wrap,
                    &doc.renderer.selection.pixels,
                );
                doc.renderer.selection.translate(dx, dy, fw, fh, wrap);
            } else {
                let frames: Vec<usize> = if batch {
                    (0..doc.project.metadata.frame_count as usize).collect()
                } else {
                    vec![doc.project.active_frame]
                };
                for f_idx in frames {
                    let (ox, oy) = doc.project.metadata.frame_origin(f_idx);
                    nudge_region(&mut doc.project.atlas_rgba, ox, oy, fw, fh, dx, dy, wrap);
                }
            }
            doc.project.canvas_dirty = true;
        }
    }

    pub fn copy_selection(&mut self, ctx: Option<&Context>) {
        if let Some(doc) = self.documents.get(self.active_doc_idx) {
            let fw = doc.project.metadata.frame_width;
            let fh = doc.project.metadata.frame_height;
            let (ox, oy) = doc.project.metadata.frame_origin(doc.project.active_frame);

            let mut pixels = Vec::new();
            if !doc.renderer.selection.is_empty() {
                for &(lx, ly) in &doc.renderer.selection.pixels {
                    if lx >= 0 && ly >= 0 && (lx as u32) < fw && (ly as u32) < fh {
                        let ax = ox + lx as u32;
                        let ay = oy + ly as u32;
                        if ax < doc.project.atlas_rgba.width() && ay < doc.project.atlas_rgba.height() {
                            let p = *doc.project.atlas_rgba.get_pixel(ax, ay);
                            if p[3] > 0 {
                                pixels.push(((lx, ly), [p[0], p[1], p[2], p[3]]));
                            }
                        }
                    }
                }
            } else {
                for ly in 0..(fh as i32) {
                    for lx in 0..(fw as i32) {
                        let ax = ox + lx as u32;
                        let ay = oy + ly as u32;
                        if ax < doc.project.atlas_rgba.width() && ay < doc.project.atlas_rgba.height() {
                            let p = *doc.project.atlas_rgba.get_pixel(ax, ay);
                            if p[3] > 0 {
                                pixels.push(((lx, ly), [p[0], p[1], p[2], p[3]]));
                            }
                        }
                    }
                }
            }

            if !pixels.is_empty() {
                self.clipboard = Some(PixelClipboard { pixels: pixels.clone() });
                if let Some(c) = ctx {
                    if let Ok(json) = serde_json::to_string(&pixels) {
                        c.copy_text(format!("{}{}", CLIPBOARD_PREFIX, json));
                    }
                }
                self.status_key = "app.status.copied";
            }
        }
    }

    pub fn cut_selection(&mut self, ctx: Option<&Context>) {
        self.copy_selection(ctx);
        if let Some(doc) = self.documents.get(self.active_doc_idx) {
            if !doc.renderer.selection.is_empty() {
                self.delete_selected_pixels();
                return;
            }
        }
        let batch = self.tools.batch_mode;
        if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
            if doc.project.active_layer_locked() {
                return;
            }
            let fw = doc.project.metadata.frame_width;
            let fh = doc.project.metadata.frame_height;
            let frames: Vec<usize> = if batch {
                (0..doc.project.metadata.frame_count as usize).collect()
            } else {
                vec![doc.project.active_frame]
            };
            let aw = doc.project.atlas_rgba.width();
            let ah = doc.project.atlas_rgba.height();
            let has_opaque = frames.iter().any(|&f_idx| {
                let (ox, oy) = doc.project.metadata.frame_origin(f_idx);
                (0..fh).any(|ly| {
                    let ay = oy + ly;
                    ay < ah
                        && (0..fw).any(|lx| {
                            let ax = ox + lx;
                            ax < aw && doc.project.atlas_rgba.get_pixel(ax, ay).0[3] > 0
                        })
                })
            });
            if !has_opaque {
                return;
            }
            doc.record_history();
            for f_idx in frames {
                let (ox, oy) = doc.project.metadata.frame_origin(f_idx);
                for ly in 0..fh {
                    for lx in 0..fw {
                        let ax = ox + lx;
                        let ay = oy + ly;
                        if ax < aw && ay < ah {
                            doc.project
                                .atlas_rgba
                                .put_pixel(ax, ay, Rgba([0, 0, 0, 0]));
                        }
                    }
                }
                doc.project.sync_linked_frames(f_idx);
            }
            doc.project.sync_active_layer();
            doc.project.canvas_dirty = true;
            doc.project.layers_dirty = true;
            doc.project.has_unsaved_changes = true;
        }
    }

    pub fn reset_modal_preview_cache(&mut self) {
        self.last_bake_sketch_preview_settings = None;
        self.last_bake_sketch_preview_frame = None;
        self.last_remap_palette_preview_action = None;
        self.last_remap_palette_preview_frame = None;
        self.last_remap_palette_preview_enabled = false;
        self.last_replace_color_preview_action = None;
        self.last_replace_color_preview_frame = None;
        self.last_replace_color_preview_enabled = false;
        self.last_color_adjust_preview_action = None;
        self.last_color_adjust_preview_frame = None;
        self.last_color_adjust_preview_enabled = false;
        self.last_outline_fx_preview_action = None;
        self.last_outline_fx_preview_frame = None;
        self.last_outline_fx_preview_enabled = false;
        self.last_convolution_preview_action = None;
        self.last_convolution_preview_frame = None;
        self.last_convolution_preview_enabled = false;
        self.last_pixel_filters_preview_key = None;
        self.last_pixel_filters_preview_frame = None;
        self.last_pixel_filters_preview_enabled = false;
        self.last_rotate_preview_action = None;
        self.last_rotate_preview_frame = None;
        self.last_rotate_preview_enabled = false;
        self.last_offset_wrap_preview = None;
        self.last_offset_wrap_preview_frame = None;
        self.last_offset_wrap_preview_enabled = false;
        self.fx_preview_debounce_until = None;
    }

    fn should_run_fx_preview(
        ctx: &Context,
        debounce_until: &mut Option<f64>,
        all_frames: bool,
        frame_count: u32,
    ) -> bool {
        if !all_frames || frame_count <= 1 {
            *debounce_until = None;
            return true;
        }
        let now = ctx.input(|i| i.time);
        match *debounce_until {
            Some(deadline) if now >= deadline => {
                *debounce_until = None;
                true
            }
            Some(deadline) => {
                let rem = (deadline - now).max(0.01);
                ctx.request_repaint_after(std::time::Duration::from_secs_f64(rem));
                false
            }
            None => {
                *debounce_until = Some(now + 0.06);
                ctx.request_repaint_after(std::time::Duration::from_millis(60));
                false
            }
        }
    }

    pub fn restore_modal_preview_backup(&mut self, ctx: Option<&Context>) {
        self.reset_modal_preview_cache();
        if let Some((b_idx, b_layer, orig_rgba)) = self.modal_preview_backup.take() {
            if let Some(doc) = self.documents.get_mut(b_idx) {
                doc.project.ensure_layers_initialized();
                if orig_rgba.dimensions() != doc.project.atlas_rgba.dimensions() {
                    return;
                }
                if b_layer == doc.project.metadata.active_layer {
                    doc.project.atlas_rgba = orig_rgba;
                    doc.project.sync_active_layer();
                } else if let Some(layer) = doc.project.metadata.layers.get_mut(b_layer) {
                    layer.layer_rgba = Some(orig_rgba);
                }
                doc.project.canvas_dirty = true;
                doc.project.layers_dirty = true;
                if let Some(c) = ctx {
                    let _ = doc.renderer.ensure_texture(c, &mut doc.project);
                }
            }
        }
    }

    pub fn restore_modal_selection_preview_backup(&mut self) {
        self.last_modify_selection_preview = None;
        if let Some((b_idx, orig_sel)) = self.modal_selection_preview_backup.take() {
            if let Some(doc) = self.documents.get_mut(b_idx) {
                doc.renderer.selection = orig_sel;
            }
        }
    }

    pub fn paste_clipboard(&mut self, ctx: Option<&Context>) {
        if let Some(clip) = &self.clipboard {
            if clip.pixels.is_empty() {
                return;
            }
            if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
                if doc.project.active_layer_locked() {
                    return;
                }
                doc.record_history();
                let fw = doc.project.metadata.frame_width;
                let fh = doc.project.metadata.frame_height;
                let (ox, oy) = doc.project.metadata.frame_origin(doc.project.active_frame);

                let min_x = clip.pixels.iter().map(|&((x, _), _)| x).min().unwrap_or(0);
                let max_x = clip.pixels.iter().map(|&((x, _), _)| x).max().unwrap_or(0);
                let min_y = clip.pixels.iter().map(|&((_, y), _)| y).min().unwrap_or(0);
                let max_y = clip.pixels.iter().map(|&((_, y), _)| y).max().unwrap_or(0);

                let outside = min_x < 0 || max_x >= fw as i32 || min_y < 0 || max_y >= fh as i32;
                let (shift_x, shift_y) = if outside {
                    let clip_cx = (min_x + max_x) / 2;
                    let clip_cy = (min_y + max_y) / 2;
                    let target_cx = fw as i32 / 2;
                    let target_cy = fh as i32 / 2;
                    (target_cx - clip_cx, target_cy - clip_cy)
                } else {
                    (0, 0)
                };

                doc.renderer.selection.clear();
                for &((lx, ly), [r, g, b, a]) in &clip.pixels {
                    let px = lx + shift_x;
                    let py = ly + shift_y;
                    if px >= 0 && py >= 0 && (px as u32) < fw && (py as u32) < fh {
                        let ax = ox + px as u32;
                        let ay = oy + py as u32;
                        if ax < doc.project.atlas_rgba.width() && ay < doc.project.atlas_rgba.height() {
                            doc.project.atlas_rgba.put_pixel(ax, ay, Rgba([r, g, b, a]));
                            doc.renderer.selection.pixels.insert((px, py));
                        }
                    }
                }
                doc.renderer.selection.update_rect_bounds_from_pixels();
                doc.project.sync_active_layer();
                doc.project.canvas_dirty = true;
                doc.project.has_unsaved_changes = true;
                if let Some(c) = ctx {
                    c.request_repaint();
                }
                self.status_key = "app.status.pasted";
            }
        }
    }

    pub fn toggle_focus_mode(&mut self) {
        if self.show_left_dock || self.show_right_dock || self.show_bottom_dock {
            self.focus_saved_docks = Some((
                self.show_left_dock,
                self.show_right_dock,
                self.show_bottom_dock,
            ));
            self.show_left_dock = false;
            self.show_right_dock = false;
            self.show_bottom_dock = false;
        } else {
            let (l, r, b) = self.focus_saved_docks.take().unwrap_or((true, true, true));
            self.show_left_dock = l;
            self.show_right_dock = r;
            self.show_bottom_dock = b;
        }
    }

    pub fn select_all(&mut self) {
        if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
            let fw = doc.project.metadata.frame_width;
            let fh = doc.project.metadata.frame_height;
            doc.renderer.selection.select_all(fw, fh);
        }
    }

    pub fn invert_selection(&mut self) {
        if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
            let fw = doc.project.metadata.frame_width;
            let fh = doc.project.metadata.frame_height;
            doc.renderer.selection.invert(fw, fh);
        }
    }

    pub fn select_layer_content(&mut self) {
        if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
            let fw = doc.project.metadata.frame_width;
            let fh = doc.project.metadata.frame_height;
            let (ox, oy) = doc.project.metadata.frame_origin(doc.project.active_frame);
            doc.renderer
                .selection
                .select_opaque_pixels(&doc.project.atlas_rgba, ox, oy, fw, fh);
        }
    }

    pub fn select_primary_color(&mut self) {
        let target = self.tools.fg_color;
        let tolerance = self.tools.tolerance;
        if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
            let fw = doc.project.metadata.frame_width;
            let fh = doc.project.metadata.frame_height;
            let (ox, oy) = doc.project.metadata.frame_origin(doc.project.active_frame);
            doc.renderer.selection.select_by_color(
                &doc.project.atlas_rgba,
                ox,
                oy,
                fw,
                fh,
                target,
                tolerance,
            );
        }
    }

    pub fn deselect(&mut self) {
        if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
            doc.renderer.selection.clear();
            self.status_key = "app.status.selection_cleared";
        }
    }

    pub fn expand_selection(&mut self, n: i32, shape: SelectionModifyShape) {
        if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
            if !doc.renderer.selection.is_empty() {
                let fw = doc.project.metadata.frame_width;
                let fh = doc.project.metadata.frame_height;
                doc.renderer.selection.expand(n, shape, fw, fh);
                self.status_key = "app.status.selection_expanded";
            }
        }
    }

    pub fn contract_selection(&mut self, n: i32, shape: SelectionModifyShape) {
        if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
            if !doc.renderer.selection.is_empty() {
                doc.renderer.selection.contract(n, shape);
                self.status_key = "app.status.selection_contracted";
            }
        }
    }

    pub fn border_selection(&mut self, n: i32, shape: SelectionModifyShape) {
        if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
            if !doc.renderer.selection.is_empty() {
                doc.renderer.selection.border(n, shape);
                self.status_key = "app.status.selection_bordered";
            }
        }
    }

    fn delete_selected_pixels(&mut self) {
        let batch = self.tools.batch_mode;
        if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
            if doc.project.active_layer_locked() || doc.renderer.selection.is_empty() {
                return;
            }
            let fw = doc.project.metadata.frame_width;
            let fh = doc.project.metadata.frame_height;
            let frames: Vec<usize> = if batch {
                (0..doc.project.metadata.frame_count as usize).collect()
            } else {
                vec![doc.project.active_frame]
            };
            let aw = doc.project.atlas_rgba.width();
            let ah = doc.project.atlas_rgba.height();
            let has_opaque = frames.iter().any(|&f_idx| {
                let (ox, oy) = doc.project.metadata.frame_origin(f_idx);
                doc.renderer.selection.pixels.iter().any(|&(lx, ly)| {
                    if lx >= 0 && ly >= 0 && (lx as u32) < fw && (ly as u32) < fh {
                        let ax = ox + lx as u32;
                        let ay = oy + ly as u32;
                        ax < aw && ay < ah && doc.project.atlas_rgba.get_pixel(ax, ay).0[3] > 0
                    } else {
                        false
                    }
                })
            });
            if !has_opaque {
                return;
            }
            doc.record_history();
            for f_idx in frames {
                let (ox, oy) = doc.project.metadata.frame_origin(f_idx);
                for &(lx, ly) in &doc.renderer.selection.pixels {
                    if lx >= 0 && ly >= 0 && (lx as u32) < fw && (ly as u32) < fh {
                        let ax = ox + lx as u32;
                        let ay = oy + ly as u32;
                        if ax < aw && ay < ah {
                            doc.project
                                .atlas_rgba
                                .put_pixel(ax, ay, Rgba([0, 0, 0, 0]));
                        }
                    }
                }
            }
            doc.project.canvas_dirty = true;
            doc.project.has_unsaved_changes = true;
        }
    }

    pub fn auto_crop_canvas(&mut self) {
        if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
            let snap = doc.current_snapshot();
            if doc.project.auto_crop_canvas() {
                doc.history.push(snap);
                doc.renderer.selection.clear();
                doc.viewport.needs_fit_to_view = true;
                self.status_key = "app.status.canvas_cropped";
            } else {
                self.status_key = "app.status.canvas_already_trimmed";
            }
        }
    }

    pub fn create_custom_brush_from_selection(&mut self) {
        if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
            if doc.renderer.selection.is_empty() {
                return;
            }
            let (min_x, min_y, max_x, max_y) = doc.renderer.selection.bounding_box();
            let w = (max_x - min_x + 1) as u32;
            let h = (max_y - min_y + 1) as u32;
            let (ox, oy) = doc.project.metadata.frame_origin(doc.project.active_frame);
            let mut pixels = Vec::with_capacity(doc.renderer.selection.pixels.len());

            for &(sx, sy) in &doc.renderer.selection.pixels {
                let ax = ox + sx as u32;
                let ay = oy + sy as u32;
                if ax < doc.project.atlas_rgba.width() && ay < doc.project.atlas_rgba.height() {
                    let p = *doc.project.atlas_rgba.get_pixel(ax, ay);
                    pixels.push(((sx - min_x, sy - min_y), p.0));
                }
            }

            if !pixels.is_empty() {
                self.tools.custom_brush = Some(crate::tools::CustomBrush {
                    pixels,
                    width: w,
                    height: h,
                });
                self.tools.active_tool = ToolKind::Pencil;
                doc.renderer.selection.clear();
                self.status_key = "app.status.brush_created";
            }
        }
    }

    fn any_modal_open(&self) -> bool {
        self.wizard.open
            || self.regrid_modal.open
            || self.inbetween_modal.open
            || self.resize9_modal.open
            || self.slicer_modal.open
            || self.export_png_modal.open
            || self.export_gif_modal.open
            || self.export_webm_modal.open
            || self.replace_color_modal.open
            || self.color_adjust_modal.open
            || self.modify_selection_modal.open
            || self.outline_fx_modal.open
            || self.convolution_modal.open
            || self.pixel_filters_modal.open
            || self.remap_palette_modal.open
            || self.extract_palette_modal.open
            || self.bake_sketch_modal.open
            || self.rotate_modal.open
            || self.pack_atlas_modal.open
            || self.batch_export_modal.open
            || self.command_palette.open
            || self.history_modal.open
            || self.offset_wrap_modal.open
            || self.fullscreen_preview_modal.open
            || self.proc_anim_modal.open
            || self.slash_arc_modal.open
            || self.fire_gen_modal.open
            || self.cloth_gen_modal.open
            || self.light25d_modal.open
            || self.particle_gen_modal.open
            || self.styled_text_modal.open
            || self.tilemap_modal.open
            || self.mcp_modal.open
            || self.nine_slice_modal.open
            || self.show_about_modal
            || self.show_hotkeys_modal
            || self.configure_hotkeys_modal.open
            || self.show_confirm_exit_modal
            || self.pending_close_doc_idx.is_some()
            || self.pending_delete_frame.is_some()
            || self.pending_delete_layer.is_some()
            || self.pending_delete_skin.is_some()
            || self.pending_delete_palette_slot.is_some()
            || self.pending_delete_pivot_point.is_some()
            || self.pending_delete_tag.is_some()
            || self.pending_delete_recent.is_some()
            || self.autosave.recovery_candidate.is_some()
    }

    fn handle_shortcuts(&mut self, ctx: &Context) {
        if self.clear_focus_next_frame {
            self.clear_focus_next_frame = false;
            if let Some(focused_id) = ctx.memory(|m| m.focused()) {
                if egui::text_edit::TextEditState::load(ctx, focused_id).is_none() {
                    ctx.memory_mut(|m| m.surrender_focus(focused_id));
                }
            }
        }

        let text_edit_focused = ctx
            .memory(|m| m.focused())
            .is_some_and(|id| egui::text_edit::TextEditState::load(ctx, id).is_some());
        if !self.any_modal_open() && !self.documents.is_empty() && !text_edit_focused {
            let focus_bind = self.settings.binding_for(HotkeyAction::FocusMode);
            let focus_pressed = ctx.input_mut(|i| {
                if focus_bind.matches_input_with_physical(i) {
                    if let Some(k) = focus_bind.to_egui_key() {
                        i.consume_key(focus_bind.to_egui_modifiers(), k);
                    }
                    true
                } else {
                    false
                }
            });
            if focus_pressed {
                self.toggle_focus_mode();
                if let Some(focused_id) = ctx.memory(|m| m.focused()) {
                    ctx.memory_mut(|m| m.surrender_focus(focused_id));
                }
                self.clear_focus_next_frame = true;
                ctx.request_repaint();
            }
        }

        if ctx.egui_wants_keyboard_input() || self.any_modal_open() {
            return;
        }

        let mut request_repaint = false;
        let mut trigger_new = false;
        let mut trigger_open = false;
        let mut trigger_close = false;
        let mut trigger_save: Option<bool> = None;
        let mut trigger_undo = false;
        let mut trigger_redo = false;
        let mut nudge_delta: Option<(i32, i32)> = None;
        let mut clear_selection = false;
        let mut delete_selection = false;
        let mut trigger_copy = false;
        let mut trigger_cut = false;
        let mut trigger_paste = false;
        let mut trigger_select_all = false;
        let mut trigger_invert_selection = false;
        let mut trigger_dup_frame = false;
        let mut trigger_zoom_in = false;
        let mut trigger_zoom_out = false;
        let mut trigger_zoom_reset = false;
        let mut trigger_fit_canvas = false;
        let mut trigger_view_frame = false;
        let mut trigger_view_atlas = false;
        let mut trigger_toggle_playback = false;
        let mut trigger_replace_color = false;
        let mut trigger_color_adjust = false;
        let mut trigger_custom_brush = false;
        let mut trigger_outline_fx = false;
        let mut trigger_rotate_modal = false;
        let mut trigger_resize9 = false;
        let mut trigger_command_palette = false;
        let mut trigger_history_modal = false;
        let mut trigger_fullscreen_preview = false;
        let mut trigger_flip_view_h = false;
        let mut trigger_toggle_rulers = false;
        let mut trigger_flip_h = false;
        let mut trigger_flip_v = false;
        let mut trigger_toggle_grid = false;
        let mut trigger_prev_frame = false;
        let mut trigger_next_frame = false;

        ctx.input(|i| {
            let mut hotkey_matched = false;
            let mut hk = |action: HotkeyAction| -> bool {
                let matched = self
                    .settings
                    .binding_for(action)
                    .matches_input_with_physical(i);
                if matched {
                    hotkey_matched = true;
                }
                matched
            };

            if i.key_pressed(egui::Key::F1) {
                self.show_hotkeys_modal = true;
            }
            if i.key_pressed(egui::Key::Space) || i.key_released(egui::Key::Space) {
                request_repaint = true;
            }

            if hk(HotkeyAction::NewProject) {
                trigger_new = true;
            }
            if hk(HotkeyAction::OpenProject) {
                trigger_open = true;
            }
            if hk(HotkeyAction::SaveProjectAs) {
                trigger_save = Some(true);
            } else if hk(HotkeyAction::SaveProject) {
                trigger_save = Some(false);
            }
            if hk(HotkeyAction::Undo) {
                trigger_undo = true;
            }
            if hk(HotkeyAction::Redo) {
                trigger_redo = true;
            }
            if hk(HotkeyAction::SelectAll) {
                trigger_select_all = true;
            }
            if hk(HotkeyAction::Deselect) {
                clear_selection = true;
            }
            if hk(HotkeyAction::Copy) {
                trigger_copy = true;
            }
            if hk(HotkeyAction::Cut) {
                trigger_cut = true;
            }
            if hk(HotkeyAction::Paste) {
                trigger_paste = true;
            }
            if hk(HotkeyAction::FlipHorizontal) {
                trigger_flip_h = true;
            }
            if hk(HotkeyAction::FlipVertical) {
                trigger_flip_v = true;
            }
            if hk(HotkeyAction::ToggleGrid) {
                trigger_toggle_grid = true;
            }
            if hk(HotkeyAction::ZoomIn) {
                trigger_zoom_in = true;
            }
            if hk(HotkeyAction::ZoomOut) {
                trigger_zoom_out = true;
            }
            if hk(HotkeyAction::ResetZoom) {
                trigger_zoom_reset = true;
            }
            if hk(HotkeyAction::ToggleAnimation) {
                trigger_toggle_playback = true;
            }
            if hk(HotkeyAction::PrevFrame) {
                trigger_prev_frame = true;
            }
            if hk(HotkeyAction::NextFrame) {
                trigger_next_frame = true;
            }
            if hk(HotkeyAction::SwapColors) {
                self.tools.swap_fg_bg();
                request_repaint = true;
            }
            if hk(HotkeyAction::BrushSmaller) {
                self.tools.brush_size = self.tools.brush_size.saturating_sub(1).max(1);
                self.tools.custom_brush = None;
                request_repaint = true;
            }
            if hk(HotkeyAction::BrushLarger) {
                self.tools.brush_size = (self.tools.brush_size + 1).min(32);
                self.tools.custom_brush = None;
                request_repaint = true;
            }
            if hk(HotkeyAction::ToolPencil) {
                self.tools.active_tool = ToolKind::Pencil;
            } else if hk(HotkeyAction::ToolEraser) {
                self.tools.active_tool = ToolKind::Eraser;
            } else if hk(HotkeyAction::ToolFloodFill) {
                self.tools.active_tool = if self.tools.active_tool == ToolKind::FloodFill {
                    ToolKind::Gradient
                } else {
                    ToolKind::FloodFill
                };
            } else if hk(HotkeyAction::ToolEyedropper) {
                self.tools.active_tool = ToolKind::Eyedropper;
            } else if hk(HotkeyAction::ToolLine) {
                self.tools.active_tool = ToolKind::Line;
            } else if hk(HotkeyAction::ToolRectangle) {
                self.tools.active_tool = ToolKind::Rectangle;
            } else if hk(HotkeyAction::ToolEllipse) {
                self.tools.active_tool = ToolKind::Ellipse;
            } else if hk(HotkeyAction::ToolRectSelect) {
                self.tools.active_tool = ToolKind::RectSelect;
            } else if hk(HotkeyAction::ToolSpray) {
                self.tools.active_tool = ToolKind::Spray;
            } else if hk(HotkeyAction::ToolSmudge) {
                self.tools.active_tool = ToolKind::Smudge;
            } else if hk(HotkeyAction::ToolScatter) {
                self.tools.active_tool = ToolKind::Scatter;
            }

            if !hotkey_matched {
                for ev in &i.events {
                    match ev {
                        egui::Event::Copy if !self.settings.is_customized(HotkeyAction::Copy) => {
                            trigger_copy = true;
                        }
                        egui::Event::Cut if !self.settings.is_customized(HotkeyAction::Cut) => {
                            trigger_cut = true;
                        }
                        egui::Event::Paste(text)
                            if !self.settings.is_customized(HotkeyAction::Paste) =>
                        {
                            if let Some(rest) = text.strip_prefix(CLIPBOARD_PREFIX) {
                                if let Ok(pixels) =
                                    serde_json::from_str::<Vec<((i32, i32), [u8; 4])>>(rest)
                                {
                                    self.clipboard = Some(PixelClipboard { pixels });
                                    trigger_paste = true;
                                }
                            } else if text.is_empty() && self.clipboard.is_some() {
                                trigger_paste = true;
                            }
                        }
                        egui::Event::Key {
                            key,
                            physical_key,
                            pressed: true,
                            modifiers,
                            ..
                        } => {
                            let is = |target: egui::Key| *key == target || *physical_key == Some(target);
                            if modifiers.command && modifiers.alt && !modifiers.shift && is(egui::Key::C) {
                                trigger_resize9 = true;
                            }
                            if modifiers.command && !modifiers.alt && modifiers.shift && is(egui::Key::Z) {
                                trigger_redo = true;
                            }
                            if modifiers.command && !modifiers.alt && modifiers.shift && is(egui::Key::D) {
                                trigger_dup_frame = true;
                            }
                            if modifiers.command && !modifiers.alt && modifiers.shift && is(egui::Key::I) {
                                trigger_invert_selection = true;
                            }
                            if modifiers.command && !modifiers.alt && !modifiers.shift && is(egui::Key::W) {
                                trigger_close = true;
                            }
                            if modifiers.command && !modifiers.alt && !modifiers.shift && is(egui::Key::Plus) {
                                trigger_zoom_in = true;
                            }
                            if modifiers.command && !modifiers.alt && !modifiers.shift && is(egui::Key::Space) {
                                trigger_toggle_playback = true;
                            }
                            if !modifiers.command && !modifiers.alt && modifiers.shift && is(egui::Key::R) {
                                trigger_replace_color = true;
                            }
                            if modifiers.command && !modifiers.alt && modifiers.shift && is(egui::Key::R) {
                                trigger_rotate_modal = true;
                            }
                            if !modifiers.command && !modifiers.alt && modifiers.shift && is(egui::Key::O) {
                                trigger_outline_fx = true;
                            }
                            if modifiers.command && !modifiers.shift && !modifiers.alt && is(egui::Key::U) {
                                trigger_color_adjust = true;
                            }
                            if modifiers.command && !modifiers.shift && !modifiers.alt && is(egui::Key::B) {
                                trigger_custom_brush = true;
                            }
                            if modifiers.command && !modifiers.shift && !modifiers.alt && is(egui::Key::K) {
                                trigger_command_palette = true;
                            }
                            if modifiers.command && modifiers.alt && !modifiers.shift && is(egui::Key::H) {
                                trigger_history_modal = true;
                            }
                            if modifiers.command && modifiers.alt && !modifiers.shift && is(egui::Key::F) {
                                trigger_fullscreen_preview = true;
                            }
                            if !modifiers.command && !modifiers.shift && modifiers.alt && is(egui::Key::F) {
                                trigger_flip_view_h = true;
                            }
                            if modifiers.command && !modifiers.shift && !modifiers.alt && is(egui::Key::R) {
                                trigger_toggle_rulers = true;
                            }
                        }
                        _ => {}
                    }
                }

                if i.modifiers.command && !i.modifiers.alt && !i.modifiers.shift && i.key_pressed(egui::Key::W) {
                    trigger_close = true;
                }
                if i.modifiers.command && !i.modifiers.alt && i.modifiers.shift && i.key_pressed(egui::Key::Z) {
                    trigger_redo = true;
                }
                if i.modifiers.command && !i.modifiers.alt && i.modifiers.shift && i.key_pressed(egui::Key::D) {
                    trigger_dup_frame = true;
                }
                if i.modifiers.command && !i.modifiers.alt && i.modifiers.shift && i.key_pressed(egui::Key::I) {
                    trigger_invert_selection = true;
                }
                if i.modifiers.command && i.modifiers.alt && !i.modifiers.shift && i.key_pressed(egui::Key::C) {
                    trigger_resize9 = true;
                }
                if i.modifiers.command && !i.modifiers.alt && !i.modifiers.shift && i.key_pressed(egui::Key::Plus) {
                    trigger_zoom_in = true;
                }
                if i.modifiers.command && !i.modifiers.alt && !i.modifiers.shift && i.key_pressed(egui::Key::Space) {
                    trigger_toggle_playback = true;
                }
                if !i.modifiers.command && !i.modifiers.alt && i.modifiers.shift && i.key_pressed(egui::Key::R) {
                    trigger_replace_color = true;
                }
                if i.modifiers.command && !i.modifiers.alt && i.modifiers.shift && i.key_pressed(egui::Key::R) {
                    trigger_rotate_modal = true;
                }
                if !i.modifiers.command && !i.modifiers.alt && i.modifiers.shift && i.key_pressed(egui::Key::O) {
                    trigger_outline_fx = true;
                }
                if i.modifiers.command && !i.modifiers.shift && !i.modifiers.alt && i.key_pressed(egui::Key::U) {
                    trigger_color_adjust = true;
                }
                if i.modifiers.command && !i.modifiers.shift && !i.modifiers.alt && i.key_pressed(egui::Key::B) {
                    trigger_custom_brush = true;
                }
                if i.modifiers.command && !i.modifiers.shift && !i.modifiers.alt && i.key_pressed(egui::Key::K) {
                    trigger_command_palette = true;
                }
                if i.modifiers.command && i.modifiers.alt && !i.modifiers.shift && i.key_pressed(egui::Key::H) {
                    trigger_history_modal = true;
                }
                if i.modifiers.command && i.modifiers.alt && !i.modifiers.shift && i.key_pressed(egui::Key::F) {
                    trigger_fullscreen_preview = true;
                }
                if !i.modifiers.command && !i.modifiers.shift && i.modifiers.alt && i.key_pressed(egui::Key::F) {
                    trigger_flip_view_h = true;
                }
                if i.modifiers.command && !i.modifiers.shift && !i.modifiers.alt && i.key_pressed(egui::Key::R) {
                    trigger_toggle_rulers = true;
                }

                let is_single = |target: egui::Key| -> bool {
                    i.key_pressed(target)
                        || i.events.iter().any(|e| match e {
                            egui::Event::Key {
                                key: k,
                                physical_key,
                                pressed: true,
                                modifiers,
                                ..
                            } => !modifiers.any() && (*k == target || *physical_key == Some(target)),
                            _ => false,
                        })
                };

                if !i.modifiers.any() {
                    if is_single(egui::Key::Escape) {
                        clear_selection = true;
                    } else if is_single(egui::Key::Delete) || is_single(egui::Key::Backspace) {
                        delete_selection = true;
                    } else if is_single(egui::Key::F) {
                        trigger_fit_canvas = true;
                    } else if is_single(egui::Key::Num1) {
                        trigger_view_frame = true;
                    } else if is_single(egui::Key::Num2) {
                        trigger_view_atlas = true;
                    } else if is_single(egui::Key::ArrowLeft) {
                        nudge_delta = Some((-1, 0));
                    } else if is_single(egui::Key::ArrowRight) {
                        nudge_delta = Some((1, 0));
                    } else if is_single(egui::Key::ArrowUp) {
                        nudge_delta = Some((0, -1));
                    } else if is_single(egui::Key::ArrowDown) {
                        nudge_delta = Some((0, 1));
                    } else if is_single(egui::Key::C) {
                        self.tools.active_tool = ToolKind::Curve;
                    } else if is_single(egui::Key::D) {
                        self.tools.active_tool = ToolKind::DitherBrush;
                    } else if is_single(egui::Key::S) {
                        self.tools.active_tool = ToolKind::Shading;
                    } else if is_single(egui::Key::Q) {
                        self.tools.active_tool = ToolKind::Lasso;
                    } else if is_single(egui::Key::W) {
                        self.tools.active_tool = ToolKind::MagicWand;
                    } else if is_single(egui::Key::P) {
                        self.tools.active_tool = ToolKind::PivotPoint;
                    }
                }
            }
        });

        if request_repaint {
            ctx.request_repaint();
        }
        if trigger_new {
            self.wizard.open = true;
        }
        if trigger_open {
            self.io.trigger_open_dialog(ctx.clone());
        }
        if trigger_close && !self.documents.is_empty() {
            self.request_close_doc(self.active_doc_idx);
        }
        if let Some(force_as) = trigger_save {
            self.restore_modal_preview_backup(Some(ctx));
            self.restore_modal_selection_preview_backup();
            if let Some(doc) = self.documents.get(self.active_doc_idx) {
                let should_force_dialog = force_as || doc.project.file_path.is_none();
                self.io
                    .trigger_save(doc.id, &doc.project, should_force_dialog, ctx.clone());
            }
        }
        if trigger_undo {
            self.perform_undo();
        }
        if trigger_redo {
            self.perform_redo();
        }
        if trigger_resize9 {
            if let Some(doc) = self.documents.get(self.active_doc_idx) {
                self.resize9_modal.open_for(&doc.project);
            }
        }
        if trigger_copy {
            self.copy_selection(Some(ctx));
        }
        if trigger_cut {
            self.cut_selection(Some(ctx));
        }
        if trigger_paste {
            self.paste_clipboard(Some(ctx));
        }
        if trigger_select_all {
            self.select_all();
        }
        if trigger_invert_selection {
            self.invert_selection();
        }
        if trigger_dup_frame {
            if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
                doc.record_history();
                doc.project.duplicate_frame_at(doc.project.active_frame);
            }
        }
        if trigger_zoom_in {
            if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
                doc.viewport.zoom_in();
            }
        }
        if trigger_zoom_out {
            if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
                doc.viewport.zoom_out();
            }
        }
        if trigger_zoom_reset {
            if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
                doc.viewport.set_zoom(1.0);
                doc.viewport.pan_offset = egui::Vec2::ZERO;
            }
        }
        if trigger_fit_canvas {
            if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
                doc.viewport.needs_fit_to_view = true;
            }
        }
        if trigger_view_frame {
            if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
                doc.viewport.view_mode = crate::canvas::viewport::CanvasViewMode::Frame;
            }
        }
        if trigger_view_atlas {
            if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
                doc.viewport.view_mode = crate::canvas::viewport::CanvasViewMode::Atlas;
            }
        }
        if trigger_toggle_playback {
            if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
                doc.preview.toggle_play(&mut doc.project);
            }
        }
        if trigger_command_palette {
            self.command_palette.open_palette();
        }
        if trigger_history_modal && !self.documents.is_empty() {
            self.history_modal.open = true;
        }
        if trigger_fullscreen_preview {
            if let Some(doc) = self.documents.get(self.active_doc_idx) {
                self.fullscreen_preview_modal.open_fresh(doc.project.active_frame);
            }
        }
        if trigger_flip_view_h {
            if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
                doc.viewport.flip_view_h = !doc.viewport.flip_view_h;
            }
        }
        if trigger_toggle_rulers {
            if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
                doc.viewport.show_rulers = !doc.viewport.show_rulers;
                ctx.request_repaint();
            }
        }
        if trigger_flip_h {
            self.apply_flip_horizontal();
        }
        if trigger_flip_v {
            self.apply_flip_vertical();
        }
        if trigger_toggle_grid {
            if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
                doc.viewport.show_pixel_grid = !doc.viewport.show_pixel_grid;
                ctx.request_repaint();
            }
        }
        if trigger_prev_frame {
            if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
                let total = doc.project.metadata.frame_count.max(1) as usize;
                doc.project.active_frame = if doc.project.active_frame == 0 {
                    total - 1
                } else {
                    doc.project.active_frame - 1
                };
            }
        }
        if trigger_next_frame {
            if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
                let total = doc.project.metadata.frame_count.max(1) as usize;
                doc.project.active_frame = (doc.project.active_frame + 1) % total;
            }
        }
        if clear_selection {
            self.tools.click_outline_mode = false;
            if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
                doc.renderer.selected_guide = None;
                if !doc.renderer.selection.is_empty() {
                    doc.renderer.selection.clear();
                } else if self.tools.custom_brush.is_some() {
                    self.tools.custom_brush = None;
                }
                doc.renderer.curve_state = None;
            }
        }
        if delete_selection {
            let mut deleted_guide = false;
            if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
                if let Some(sel) = doc.renderer.selected_guide.take() {
                    match sel {
                        SelectedGuide::X(idx) if idx < doc.viewport.guides_x.len() => {
                            doc.viewport.guides_x.remove(idx);
                            deleted_guide = true;
                        }
                        SelectedGuide::Y(idx) if idx < doc.viewport.guides_y.len() => {
                            doc.viewport.guides_y.remove(idx);
                            deleted_guide = true;
                        }
                        _ => {}
                    }
                    if deleted_guide {
                        ctx.request_repaint();
                    }
                }
            }
            if !deleted_guide {
                self.delete_selected_pixels();
            }
        }
        if let Some((dx, dy)) = nudge_delta {
            self.apply_nudge(dx, dy);
        }
        if trigger_replace_color {
            if let Some(doc) = self.documents.get(self.active_doc_idx) {
                self.replace_color_modal.open_with(
                    self.tools.fg_color,
                    self.tools.bg_color,
                    !doc.renderer.selection.is_empty(),
                );
            }
        }
        if trigger_outline_fx {
            if let Some(doc) = self.documents.get(self.active_doc_idx) {
                self.outline_fx_modal.open_with(
                    self.tools.fg_color,
                    !doc.renderer.selection.is_empty(),
                );
            }
        }
        if trigger_rotate_modal {
            if let Some(doc) = self.documents.get(self.active_doc_idx) {
                self.rotate_modal
                    .open_with(!doc.renderer.selection.is_empty());
            }
        }
        if trigger_color_adjust {
            if let Some(doc) = self.documents.get(self.active_doc_idx) {
                self.color_adjust_modal
                    .open_with(!doc.renderer.selection.is_empty());
            }
        }
        if trigger_custom_brush {
            self.create_custom_brush_from_selection();
        }
    }

    fn apply_io_event(
        &mut self,
        event: IoEvent,
        ctx: Option<&Context>,
        storage: Option<&mut (dyn eframe::Storage + '_)>,
    ) {
        match event {
            IoEvent::ProjectLoaded(loaded) => {
                self.open_project_doc(loaded);
                self.status_key = "app.status.project_loaded";
            }
            IoEvent::ProjectSaved {
                doc_id,
                path: maybe_path,
            } => {
                if let Some(target_doc_idx) = self.doc_index_by_id(doc_id) {
                    if let Some(doc) = self.documents.get_mut(target_doc_idx) {
                        if let Some(p) = maybe_path.clone() {
                            doc.project.file_path = Some(p.clone());
                            doc.project.metadata.project_name =
                                IoManager::project_name_from_path(&p);
                            self.settings.add_recent(p);
                        }
                        doc.project.has_unsaved_changes = false;
                    }
                }
                if self.documents.iter().all(|d| !d.project.has_unsaved_changes) {
                    AutosaveService::clear_recovery(storage);
                }
                self.status_key = "app.status.project_saved";
                if let Some(pending) = self.pending_after_save.take() {
                    match pending {
                        PendingAfterSave::CloseDoc(pending_doc_id) => {
                            if pending_doc_id == doc_id {
                                if let Some(idx) = self.doc_index_by_id(pending_doc_id) {
                                    self.close_doc_now(idx);
                                }
                            } else {
                                self.pending_after_save = Some(PendingAfterSave::CloseDoc(pending_doc_id));
                            }
                        }
                        PendingAfterSave::CloseDocThenApp(pending_doc_id) => {
                            if pending_doc_id == doc_id {
                                if let Some(idx) = self.doc_index_by_id(pending_doc_id) {
                                    self.close_doc_now(idx);
                                }
                                if let Some(next_dirty) = self
                                    .documents
                                    .iter()
                                    .position(|d| d.project.has_unsaved_changes)
                                {
                                    self.active_doc_idx = next_dirty;
                                    self.pending_close_doc_idx = Some(next_dirty);
                                    self.pending_after_save = Some(PendingAfterSave::CloseApp);
                                } else {
                                    self.confirmed_exit = true;
                                    if let Some(c) = ctx {
                                        c.send_viewport_cmd(egui::ViewportCommand::Close);
                                    }
                                }
                            } else {
                                self.pending_after_save =
                                    Some(PendingAfterSave::CloseDocThenApp(pending_doc_id));
                            }
                        }
                        PendingAfterSave::CloseApp => {
                            if let Some(next_dirty) = self
                                .documents
                                .iter()
                                .position(|d| d.project.has_unsaved_changes)
                            {
                                self.active_doc_idx = next_dirty;
                                self.pending_close_doc_idx = Some(next_dirty);
                                self.pending_after_save = Some(PendingAfterSave::CloseApp);
                            } else {
                                self.confirmed_exit = true;
                                if let Some(c) = ctx {
                                    c.send_viewport_cmd(egui::ViewportCommand::Close);
                                }
                            }
                        }
                    }
                }
            }
            IoEvent::SingleFrameLoaded {
                doc_id,
                frame_index,
                rgba,
            } => {
                if let Some(doc_idx) = self.doc_index_by_id(doc_id) {
                    if let Some(doc) = self.documents.get_mut(doc_idx) {
                        if !doc.project.active_layer_locked() {
                            let snap = doc.current_snapshot();
                            if doc.project.replace_single_frame_rgba(frame_index, &rgba) {
                                doc.history.push(snap);
                                self.status_key = "app.status.frame_imported";
                            }
                        }
                    }
                }
            }
            IoEvent::SingleFrameExported => {
                self.status_key = "app.status.frame_exported";
            }
            IoEvent::FrameSequenceLoaded(loaded) => {
                self.open_project_doc(loaded);
                self.status_key = "app.status.seq_imported";
            }
            IoEvent::FrameSequenceExported => {
                self.status_key = "app.status.seq_exported";
            }
            IoEvent::SketchLoaded {
                doc_id,
                rgba,
                path_str,
                base64_png,
            } => {
                if let Some(doc_idx) = self.doc_index_by_id(doc_id) {
                    if let Some(doc) = self.documents.get_mut(doc_idx) {
                        let b64_opt = if doc.project.metadata.sketch.embed_in_json {
                            Some(base64_png)
                        } else {
                            None
                        };
                        doc.project
                            .set_sketch_image(Some(rgba), path_str, b64_opt);
                        self.status_key = "app.status.sketch_loaded";
                    }
                }
            }
            IoEvent::SlicerSheetLoaded { name, rgba } => {
                self.slicer_modal.open_with_sheet(name, rgba);
            }
            IoEvent::ImportPaletteImageLoaded { name, rgba } => {
                let limit = self
                    .documents
                    .get(self.active_doc_idx)
                    .and_then(|d| d.project.metadata.target_color_limit)
                    .unwrap_or(64) as usize;
                self.extract_palette_modal.open_with(name, &rgba, limit);
            }
            IoEvent::PaletteLoaded { doc_id, colors } => {
                if let Some(doc_idx) = self.doc_index_by_id(doc_id) {
                    if let Some(doc) = self.documents.get_mut(doc_idx) {
                        doc.record_history();
                        doc.project.metadata.palette.colors = colors.clone();
                        for swap in &mut doc.project.metadata.palette.swaps {
                            swap.colors = colors.clone();
                        }
                        self.status_key = "app.status.palette_loaded";
                    }
                }
            }
            IoEvent::PaletteSaved => {
                self.status_key = "app.status.palette_saved";
            }
            IoEvent::ExportedPngSaved => {
                self.status_key = "app.status.exported_png";
            }
            IoEvent::ExportedGifSaved => {
                self.status_key = "app.status.exported_gif";
            }
            IoEvent::ExportedSpriteSheetJsonSaved => {
                self.status_key = "app.status.exported_png";
            }
            IoEvent::ExportedAsepriteSaved => {
                self.status_key = "app.status.exported_aseprite";
            }
            IoEvent::ExportedGodotTresSaved => {
                self.status_key = "app.status.exported_godot_tres";
            }
            IoEvent::SaveCancelled => {
                self.pending_after_save = None;
                self.confirmed_exit = false;
            }
            IoEvent::Error(_err) => {
                self.pending_after_save = None;
                self.confirmed_exit = false;
                self.status_key = "app.status.load_error";
            }
        }
    }

    fn process_io_events(&mut self, ctx: &Context, frame: &mut eframe::Frame) {
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        if !dropped.is_empty() {
            self.io.handle_dropped_files(&dropped, ctx.clone());
        }

        for event in self.io.drain_events() {
            self.apply_io_event(event, Some(ctx), frame.storage_mut());
        }
    }

    /// Drains pending local MCP server calls on the UI thread with full Undo support,
    /// merges any mutations executed on the background bridge while minimized/occluded,
    /// and keeps the bridge synchronized with the active document.
    fn process_mcp_server_calls(&mut self, ctx: &Context) {
        let (logs, bg_mutation, pending_calls) = {
            let Some(server) = &self.mcp_server else {
                return;
            };
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
            (
                server.drain_logs(),
                server.take_background_mutation(),
                server.drain_calls(),
            )
        };

        self.mcp_modal.push_logs(logs);

        let mut any_mutated = false;

        // First, merge any mutations completed on the background bridge while the UI was inactive.
        if let Some(bg) = bg_mutation {
            if bg.is_new_document {
                self.open_project_doc(project_from_mcp_snapshot(bg.updated_snapshot));
                any_mutated = true;
            } else if let Some(doc) = self.documents.iter_mut().find(|d| d.id == bg.doc_id) {
                if let Some(pre_undo) = bg.pre_undo_snapshot {
                    doc.history.push(pre_undo);
                }
                doc.restore_snapshot(bg.updated_snapshot);
                any_mutated = true;
            }
        }

        for pending in pending_calls {
            if !pending.try_claim() {
                continue;
            }
            let res = if pending.call.name == "list_palettes" {
                Ok(crate::io::mcp_tools_ext::mcp_list_palettes_json())
            } else if pending.call.name == "new_project" {
                match build_project_from_mcp_args(&pending.call.arguments) {
                    Ok((proj, summary)) => {
                        self.open_project_doc(proj);
                        any_mutated = true;
                        Ok(summary)
                    }
                    Err(e) => Err(e),
                }
            } else if pending.call.name == "undo" {
                if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
                    let did_undo = doc.history.can_undo();
                    if did_undo {
                        doc.perform_undo();
                        any_mutated = true;
                    }
                    Ok(serde_json::json!({
                        "undone": did_undo,
                        "can_undo": doc.history.can_undo(),
                        "can_redo": doc.history.can_redo(),
                    }))
                } else {
                    Err("No active project open in OniAnvil".to_string())
                }
            } else if pending.call.name == "redo" {
                if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
                    let did_redo = doc.history.can_redo();
                    if did_redo {
                        doc.perform_redo();
                        any_mutated = true;
                    }
                    Ok(serde_json::json!({
                        "redone": did_redo,
                        "can_undo": doc.history.can_undo(),
                        "can_redo": doc.history.can_redo(),
                    }))
                } else {
                    Err("No active project open in OniAnvil".to_string())
                }
            } else if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
                let pre_snap = doc.project.current_snapshot();
                match execute_mcp_tool_on_project(&mut doc.project, &pending.call) {
                    Ok((val, mutated)) => {
                        if mutated {
                            doc.history.push(pre_snap);
                            any_mutated = true;
                        }
                        Ok(val)
                    }
                    Err(e) => Err(e),
                }
            } else {
                Err("No active project open in OniAnvil".to_string())
            };
            pending.respond(res);
        }

        if let Some(server) = &self.mcp_server {
            if let Some(doc) = self.documents.get(self.active_doc_idx) {
                let sync_key = McpSyncKey {
                    doc_id: doc.id,
                    undo_len: doc.history.undo_len(),
                    redo_len: doc.history.redo_len(),
                    active_layer: doc.project.metadata.active_layer,
                    active_frame: doc.project.active_frame,
                    layer_count: doc.project.metadata.layers.len(),
                    frame_count: doc.project.metadata.frame_count,
                    has_unsaved_changes: doc.project.has_unsaved_changes,
                };
                server.sync_from_ui_if_changed(sync_key, any_mutated, || {
                    doc.project.current_snapshot()
                });
            } else {
                server.clear_ui_project();
            }
        }

        if any_mutated {
            ctx.request_repaint();
        }
    }
}

impl eframe::App for OniAnvilApp {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        if let Ok(json) = serde_json::to_string(&self.settings) {
            storage.set_string("onianvil_settings", json);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = &ui.ctx().clone();
        self.process_mcp_server_calls(ctx);
        #[cfg(not(target_arch = "wasm32"))]
        if !self.enforced_min_window_size {
            let is_minimized = ctx.input(|i| i.viewport().minimized.unwrap_or(false));
            if !is_minimized {
                let current_size = ctx
                    .input(|i| i.viewport().inner_rect)
                    .map(|r| r.size())
                    .unwrap_or_else(|| ctx.viewport_rect().size());

                if current_size.x > 0.0 && current_size.y > 0.0 {
                    if current_size.x < 900.0 || current_size.y < 560.0 {
                        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(1360.0, 820.0)));
                    }
                    ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(egui::vec2(900.0, 560.0)));
                    self.enforced_min_window_size = true;
                }
            }
        }

        if ctx.input(|i| i.viewport().close_requested()) && !self.confirmed_exit {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            let dirty_opt = self
                .documents
                .iter()
                .position(|d| d.project.has_unsaved_changes);
            if let Some(dirty_idx) = dirty_opt {
                self.active_doc_idx = dirty_idx;
                self.pending_close_doc_idx = Some(dirty_idx);
                self.pending_after_save = Some(PendingAfterSave::CloseApp);
            } else {
                self.show_confirm_exit_modal = true;
            }
        }

        if !self.documents.is_empty() && self.active_doc_idx >= self.documents.len() {
            self.active_doc_idx = self.documents.len() - 1;
        }

        let pending_fonts = crate::web::take_pending_fonts();
        if !pending_fonts.is_empty() {
            for (name, font_bytes) in pending_fonts {
                crate::web::set_installed_font(name, font_bytes);
            }
            crate::theme::setup_custom_fonts(ctx);
            ctx.request_repaint();
        }

        if crate::web::check_and_fetch_web_fonts(self.i18n.language()) {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }

        let doc_suffix = if let Some(doc) = self.documents.get(self.active_doc_idx) {
            let dirty = if doc.project.has_unsaved_changes {
                " *"
            } else {
                ""
            };
            format!(" - {}{}", doc.project.metadata.project_name, dirty)
        } else {
            String::new()
        };
        let window_title = format!("OniAnvil v{}{}", env!("CARGO_PKG_VERSION"), doc_suffix);
        if self.last_window_title != window_title {
            self.last_window_title = window_title.clone();
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(window_title));
        }

        self.process_io_events(ctx, frame);
        self.handle_shortcuts(ctx);

        let dt = ctx.input(|i| i.stable_dt);
        let doc_to_autosave = if self.modal_preview_backup.is_none() {
            self.documents
                .get(self.active_doc_idx)
                .filter(|d| d.project.has_unsaved_changes)
                .or_else(|| self.documents.iter().find(|d| d.project.has_unsaved_changes))
        } else {
            None
        };

        if let Some(doc) = doc_to_autosave {
            if self.autosave.tick(dt, &doc.project, frame.storage_mut()) {
                self.status_key = "app.status.autosaved";
            }
        }

        if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
            doc.preview.tick(ctx, &mut doc.project);
            doc.renderer.active_pivot_target = doc.preview.active_pivot_target;
            let _ = doc.renderer.ensure_texture(ctx, &mut doc.project);
        }

        let update_info = self.update_checker.available_update();
        let status_text = self.i18n.tr(self.status_key).to_string();

        let bg_before_top = self
            .documents
            .get(self.active_doc_idx)
            .map(|d| (d.viewport.background_mode, d.viewport.custom_bg_color));
        let active_doc_tuple = self.documents.get_mut(self.active_doc_idx).map(|doc| {
            (&mut doc.project, &mut doc.viewport, &doc.history)
        });

        let top_actions = show_top_bars(
            ui,
            &mut self.i18n,
            active_doc_tuple,
            &mut self.tools,
            &mut self.show_right_dock,
            &mut self.show_bottom_dock,
            update_info.as_ref(),
            &mut self.app_theme,
            &self.settings.recent_projects,
            &self.settings.tool_presets,
        );
        self.sync_global_background_if_changed(bg_before_top);

        // Row 3: Project Tabs Bar immediately below contextual options bar (when documents are open)
        if !self.documents.is_empty() {
            Panel::top("onianvil_project_tabs_bar")
                .exact_size(28.0)
                .frame(
                    egui::Frame::NONE
                        .fill(ui.style().visuals.panel_fill)
                        .stroke(ui.style().visuals.widgets.noninteractive.bg_stroke),
                )
                .show(ui, |ui| {
                    ui.horizontal_centered(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        let mut switch_to: Option<usize> = None;
                        let mut close_idx: Option<usize> = None;

                        egui::ScrollArea::horizontal()
                            .id_salt("onianvil_tabs_scroll")
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                ui.horizontal_centered(|ui| {
                                    for idx in 0..self.documents.len() {
                                        let is_active = idx == self.active_doc_idx;
                                        let doc = &mut self.documents[idx];
                                        let is_dirty = doc.project.has_unsaved_changes;

                                        let bg_color = if is_active {
                                            ui.visuals().widgets.active.bg_fill
                                        } else {
                                            ui.visuals().widgets.inactive.bg_fill
                                        };

                                        let border_color = if is_active {
                                            ui.visuals().widgets.active.bg_stroke.color
                                        } else {
                                            ui.visuals().widgets.inactive.bg_stroke.color
                                        };

                                        egui::Frame::NONE
                                            .fill(bg_color)
                                            .stroke(egui::Stroke::new(1.0, border_color))
                                            .corner_radius(4)
                                            .inner_margin(egui::Margin::symmetric(8, 2))
                                            .show(ui, |ui| {
                                                ui.horizontal_centered(|ui| {
                                                    ui.spacing_mut().item_spacing.x = 4.0;

                                                    if is_dirty {
                                                        ui.label(
                                                            egui::RichText::new("●")
                                                                .size(10.0)
                                                                .color(Color32::from_rgb(230, 160, 80)),
                                                        )
                                                        .on_hover_text(self.i18n.tr("status.unsaved"));
                                                    }

                                                    let rename_id = ui.make_persistent_id(("tab_rename", idx));
                                                    if doc.renaming_tab {
                                                        let resp = ui.add(
                                                            egui::TextEdit::singleline(
                                                                &mut doc.project.metadata.project_name,
                                                            )
                                                            .id(rename_id)
                                                            .desired_width(120.0),
                                                        );
                                                        if resp.lost_focus()
                                                            || ui.input(|i| i.key_pressed(egui::Key::Enter))
                                                        {
                                                            doc.renaming_tab = false;
                                                        }
                                                    } else {
                                                        let metrics = format!(
                                                            "{}×{} ({}f)",
                                                            doc.project.metadata.frame_width,
                                                            doc.project.metadata.frame_height,
                                                            doc.project.metadata.frame_count
                                                        );
                                                        let tab_label = format!(
                                                            "{}  {}",
                                                            doc.project.metadata.project_name, metrics
                                                        );
                                                        let text_color = if is_active {
                                                            ui.visuals().selection.stroke.color
                                                        } else {
                                                            ui.visuals().text_color()
                                                        };
                                                        let resp = ui.selectable_label(
                                                            is_active,
                                                            if is_active {
                                                                egui::RichText::new(tab_label).strong().color(text_color)
                                                            } else {
                                                                egui::RichText::new(tab_label).color(text_color)
                                                            },
                                                        );
                                                        if resp.clicked() {
                                                            switch_to = Some(idx);
                                                        }
                                                        if resp
                                                            .on_hover_text(self.i18n.tr("tabs.rename_hint"))
                                                            .double_clicked()
                                                        {
                                                            doc.renaming_tab = true;
                                                            ui.ctx().memory_mut(|m| m.request_focus(rename_id));
                                                        }
                                                    }

                                                    let close_color = if is_active {
                                                        ui.visuals().widgets.active.fg_stroke.color
                                                    } else {
                                                        ui.visuals().text_color()
                                                    };
                                                    let close_resp = ui
                                                        .add(
                                                            egui::Button::new(
                                                                egui::RichText::new(FA_CLOSE)
                                                                    .size(10.0)
                                                                    .color(close_color),
                                                            )
                                                            .frame(false),
                                                        )
                                                        .on_hover_text(self.i18n.tr("tabs.close"));
                                                    if close_resp.clicked() {
                                                        close_idx = Some(idx);
                                                    }
                                                });
                                            });
                                    }

                                    if ui
                                        .button(egui::RichText::new(FA_PLUS).strong())
                                        .on_hover_text(self.i18n.tr("tabs.new"))
                                        .clicked()
                                    {
                                        self.wizard.open = true;
                                    }
                                });
                            });

                        if let Some(target) = switch_to {
                            self.active_doc_idx = target;
                        }
                        if let Some(target) = close_idx {
                            self.request_close_doc(target);
                        }
                    });
                });
        }

        Panel::bottom("onianvil_status_bar")
            .exact_size(22.0)
            .show(ui, |ui| {
                egui::ScrollArea::horizontal()
                    .id_salt("status_bar_scroll")
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.horizontal_centered(|ui| {
                            ui.label(egui::RichText::new(&status_text).small());

                            if let Some(doc) = self.documents.get(self.active_doc_idx) {
                                let spacer = (ui.available_width() - 420.0).max(0.0);
                                if spacer > 0.0 {
                                    ui.add_space(spacer);
                                }
                                ui.separator();

                                let is_light = !ui.visuals().dark_mode;
                                if !doc.renderer.selection.is_empty() {
                                    let sel_col = if is_light {
                                        Color32::from_rgb(25, 105, 205)
                                    } else {
                                        Color32::from_rgb(100, 180, 240)
                                    };
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{}: {} px",
                                            self.i18n.tr("status.selection"),
                                            doc.renderer.selection.pixels.len()
                                        ))
                                        .color(sel_col)
                                        .small(),
                                    );
                                    ui.separator();
                                }

                                let cursor_str = if let Some((hx, hy)) = doc.viewport.hover_pixel {
                                    format!("X: {}, Y: {}", hx, hy)
                                } else {
                                    String::from("X: —, Y: —")
                                };
                                ui.label(
                                    egui::RichText::new(cursor_str)
                                        .color(ui.visuals().text_color())
                                        .small(),
                                );
                                ui.separator();

                                ui.label(
                                    egui::RichText::new(format!("{:.0}%", doc.viewport.zoom * 100.0))
                                        .color(ui.visuals().text_color())
                                        .small(),
                                );
                                ui.separator();

                                let fw = doc.project.metadata.frame_width;
                                let fh = doc.project.metadata.frame_height;
                                let f_idx = doc.project.active_frame + 1;
                                let f_total = doc.project.metadata.frame_count;
                                ui.label(
                                    egui::RichText::new(format!(
                                        "{}: {}/{} ({}×{})",
                                        self.i18n.tr("status.frame"), f_idx, f_total, fw, fh
                                    ))
                                    .color(ui.visuals().text_color())
                                    .small(),
                                );
                                ui.separator();

                                let (aw, ah) = doc.project.metadata.atlas_dimensions();
                                ui.label(
                                    egui::RichText::new(format!("{}: {}×{} px", self.i18n.tr("status.atlas"), aw, ah))
                                        .color(ui.visuals().text_color())
                                        .small(),
                                );
                                ui.separator();

                                if doc.project.has_unsaved_changes {
                                    let unsaved_col = if is_light {
                                        Color32::from_rgb(195, 95, 20)
                                    } else {
                                        Color32::from_rgb(235, 160, 75)
                                    };
                                    ui.label(
                                        egui::RichText::new(self.i18n.tr("status.unsaved"))
                                            .color(unsaved_col)
                                            .small(),
                                    );
                                } else {
                                    let saved_col = if is_light {
                                        Color32::from_rgb(25, 130, 45)
                                    } else {
                                        Color32::from_rgb(110, 200, 110)
                                    };
                                    ui.label(
                                        egui::RichText::new(self.i18n.tr("status.saved"))
                                            .color(saved_col)
                                            .small(),
                                    );
                                }
                            }
                        });
                    });
            });

        if top_actions.open_new_project_wizard {
            self.wizard.open = true;
        }
        if top_actions.trigger_open_project {
            self.io.trigger_open_dialog(ctx.clone());
        }
        if let Some(path) = top_actions.trigger_open_recent {
            self.open_recent_project(path);
        }
        if top_actions.trigger_clear_recent {
            self.settings.clear_recents();
        }
        if top_actions.trigger_close_project && !self.documents.is_empty() {
            self.request_close_doc(self.active_doc_idx);
        }
        if top_actions.trigger_open_slicer {
            self.io.trigger_load_slicer_sheet_dialog(ctx.clone());
        }
        if top_actions.trigger_import_frame_sequence {
            self.io.trigger_import_frame_sequence_dialog(ctx.clone());
        }
        if top_actions.trigger_save_project {
            self.restore_modal_preview_backup(Some(ctx));
            self.restore_modal_selection_preview_backup();
            if let Some(doc) = self.documents.get(self.active_doc_idx) {
                let should_force_dialog = doc.project.file_path.is_none();
                self.io
                    .trigger_save(doc.id, &doc.project, should_force_dialog, ctx.clone());
            }
        }
        if top_actions.trigger_save_project_as {
            self.restore_modal_preview_backup(Some(ctx));
            self.restore_modal_selection_preview_backup();
            if let Some(doc) = self.documents.get(self.active_doc_idx) {
                self.io
                    .trigger_save(doc.id, &doc.project, true, ctx.clone());
            }
        }
        if top_actions.open_export_png_modal {
            self.export_png_modal.open = true;
        }
        if top_actions.trigger_export_frame_sequence {
            if let Some(doc) = self.documents.get(self.active_doc_idx) {
                self.io
                    .trigger_export_frame_sequence_dialog(&doc.project, ctx.clone());
            }
        }
        if top_actions.open_export_gif_modal {
            self.export_gif_modal.open = true;
        }
        if top_actions.open_export_webm_modal {
            if let Some(doc) = self.documents.get(self.active_doc_idx) {
                self.export_webm_modal.bg_rgb = match doc.viewport.background_mode {
                    BackgroundMode::SolidMagenta => [255, 0, 255],
                    BackgroundMode::SolidGreen => [0, 255, 0],
                    BackgroundMode::SolidBlue => [0, 0, 255],
                    BackgroundMode::SolidColor => {
                        let c = doc.viewport.custom_bg_color;
                        [c[0], c[1], c[2]]
                    }
                    BackgroundMode::LightCheckerboard => [220, 220, 224],
                    BackgroundMode::DarkCheckerboard => [32, 32, 38],
                };
            }
            self.export_webm_modal.open = true;
        }
        if top_actions.trigger_undo {
            self.perform_undo();
        }
        if top_actions.trigger_redo {
            self.perform_redo();
        }
        if top_actions.trigger_copy {
            self.copy_selection(Some(ctx));
        }
        if top_actions.trigger_cut {
            self.cut_selection(Some(ctx));
        }
        if top_actions.trigger_paste {
            self.paste_clipboard(Some(ctx));
        }
        if top_actions.trigger_select_all {
            self.select_all();
        }
        if top_actions.trigger_invert_selection {
            self.invert_selection();
        }
        if top_actions.trigger_select_layer_content {
            self.select_layer_content();
        }
        if top_actions.trigger_select_primary_color {
            self.select_primary_color();
        }
        if top_actions.trigger_deselect {
            self.deselect();
        }
        if top_actions.trigger_expand_selection {
            self.expand_selection(1, SelectionModifyShape::Circle);
        }
        if top_actions.trigger_contract_selection {
            self.contract_selection(1, SelectionModifyShape::Circle);
        }
        if top_actions.trigger_border_selection {
            self.border_selection(1, SelectionModifyShape::Circle);
        }
        if top_actions.open_modify_selection_modal {
            self.last_modify_selection_preview = None;
            self.modify_selection_modal.open = true;
        }
        if top_actions.trigger_export_sprite_json {
            if let Some(doc) = self.documents.get(self.active_doc_idx) {
                self.io
                    .trigger_export_sprite_sheet_json_dialog(&doc.project, ctx.clone());
            }
        }
        if top_actions.trigger_export_aseprite {
            if let Some(doc) = self.documents.get(self.active_doc_idx) {
                self.io
                    .trigger_export_aseprite_dialog(&doc.project, ctx.clone());
            }
        }
        if top_actions.trigger_export_godot_tres {
            if let Some(doc) = self.documents.get(self.active_doc_idx) {
                self.io
                    .trigger_export_godot_tres_dialog(&doc.project, ctx.clone());
            }
        }
        if top_actions.open_export_packed_atlas_modal {
            if let Some(doc) = self.documents.get(self.active_doc_idx) {
                self.pack_atlas_modal.open_for(&doc.project);
            }
        }
        if top_actions.trigger_export_apng {
            if let Some(doc) = self.documents.get(self.active_doc_idx) {
                self.io
                    .trigger_export_apng_dialog(&doc.project, 1, ctx.clone());
            }
        }
        if top_actions.trigger_export_png_zip {
            if let Some(doc) = self.documents.get(self.active_doc_idx) {
                self.io
                    .trigger_export_png_zip_dialog(&doc.project, 1, ctx.clone());
            }
        }
        if top_actions.trigger_export_ico {
            if let Some(doc) = self.documents.get(self.active_doc_idx) {
                self.io
                    .trigger_export_ico_dialog(&doc.project, false, ctx.clone());
            }
        }
        if top_actions.trigger_export_cur {
            if let Some(doc) = self.documents.get(self.active_doc_idx) {
                self.io
                    .trigger_export_ico_dialog(&doc.project, true, ctx.clone());
            }
        }
        if top_actions.open_batch_export_modal {
            self.batch_export_modal
                .open_for(&self.nine_slice_modal.config);
        }
        if top_actions.trigger_flip_h {
            self.apply_flip_horizontal();
        }
        if top_actions.trigger_flip_v {
            self.apply_flip_vertical();
        }
        if top_actions.trigger_rotate_90 {
            self.apply_rotate_90_cw();
        }
        if top_actions.open_rotate_modal {
            if let Some(doc) = self.documents.get(self.active_doc_idx) {
                self.rotate_modal
                    .open_with(!doc.renderer.selection.is_empty());
            }
        }
        if top_actions.trigger_auto_outline {
            self.apply_auto_outline();
        }
        if top_actions.trigger_cleanup_stray_pixels {
            self.apply_cleanup_stray_pixels();
        }
        if top_actions.open_outline_fx_modal {
            if let Some(doc) = self.documents.get(self.active_doc_idx) {
                self.outline_fx_modal.open_with(
                    self.tools.fg_color,
                    !doc.renderer.selection.is_empty(),
                );
            }
        }
        if top_actions.trigger_replace_color {
            if let Some(doc) = self.documents.get(self.active_doc_idx) {
                self.replace_color_modal.open_with(
                    self.tools.fg_color,
                    self.tools.bg_color,
                    !doc.renderer.selection.is_empty(),
                );
            }
        }
        if top_actions.trigger_color_adjust {
            if let Some(doc) = self.documents.get(self.active_doc_idx) {
                self.color_adjust_modal
                    .open_with(!doc.renderer.selection.is_empty());
            }
        }
        if top_actions.open_convolution_modal {
            if let Some(doc) = self.documents.get(self.active_doc_idx) {
                self.convolution_modal
                    .open_with(!doc.renderer.selection.is_empty());
            }
        }
        if top_actions.open_pixel_filters_modal {
            if let Some(doc) = self.documents.get(self.active_doc_idx) {
                self.pixel_filters_modal
                    .open_with(!doc.renderer.selection.is_empty());
            }
        }
        if top_actions.open_remap_palette_modal {
            self.last_remap_palette_preview_action = None;
            self.last_remap_palette_preview_frame = None;
            self.last_remap_palette_preview_enabled = false;
            if let Some(doc) = self.documents.get(self.active_doc_idx) {
                self.remap_palette_modal
                    .open_with(!doc.renderer.selection.is_empty(), doc.project.metadata.palette.colors.len());
            }
        }
        if top_actions.open_extract_palette_modal {
            if let Some(doc) = self.documents.get(self.active_doc_idx) {
                let comp = doc.project.composited_atlas_rgba();
                let limit = doc.project.metadata.target_color_limit.unwrap_or(64) as usize;
                self.extract_palette_modal.open_with(
                    self.i18n.tr("panel.palette.extract_sheet_title").to_string(),
                    &comp,
                    limit,
                );
            }
        }
        if let Some(criterion) = top_actions.trigger_sort_palette {
            self.apply_palette_sort(criterion);
        }
        if top_actions.trigger_custom_brush {
            self.create_custom_brush_from_selection();
        }
        if top_actions.trigger_auto_crop {
            self.auto_crop_canvas();
        }
        if top_actions.open_regrid_modal {
            if let Some(doc) = self.documents.get(self.active_doc_idx) {
                self.regrid_modal.open_for(&doc.project);
            }
        }
        if top_actions.open_resize9_modal {
            if let Some(doc) = self.documents.get(self.active_doc_idx) {
                self.resize9_modal.open_for(&doc.project);
            }
        }
        if top_actions.open_inbetween_modal {
            if let Some(doc) = self.documents.get(self.active_doc_idx) {
                self.inbetween_modal.open_for(doc.project.active_frame, &doc.project);
            }
        }
        if top_actions.open_inbetween_all_modal {
            if let Some(doc) = self.documents.get(self.active_doc_idx) {
                self.inbetween_modal.open_for_all(&doc.project);
            }
        }
        if top_actions.open_about_modal {
            self.show_about_modal = true;
        }
        if top_actions.open_hotkeys_modal {
            self.show_hotkeys_modal = true;
        }
        if top_actions.open_configure_hotkeys_modal {
            self.configure_hotkeys_modal.open = true;
            self.configure_hotkeys_modal.listening_action = None;
        }
        if let Some(preset_name) = top_actions.save_tool_preset_name {
            self.settings
                .tool_presets
                .push(self.tools.to_preset(preset_name));
            let _ = self.settings.save();
        }
        if let Some(idx) = top_actions.delete_tool_preset_idx {
            if idx < self.settings.tool_presets.len() {
                self.settings.tool_presets.remove(idx);
                let _ = self.settings.save();
            }
        }
        if top_actions.open_demo_project {
            match IoManager::load_demo_cat_project() {
                Ok(demo) => {
                    self.open_project_doc(demo);
                    self.status_key = "app.status.demo_loaded";
                }
                Err(e) => {
                    log::error!("Failed to load demo project: {}", e);
                }
            }
        }
        if top_actions.trigger_toggle_focus_mode {
            self.toggle_focus_mode();
        }
        if top_actions.open_offset_wrap_modal {
            self.offset_wrap_modal.open = true;
        }
        if top_actions.open_history_modal {
            self.history_modal.open = true;
        }
        if top_actions.open_command_palette {
            self.command_palette.open_palette();
        }
        if top_actions.open_fullscreen_preview {
            if let Some(doc) = self.documents.get(self.active_doc_idx) {
                self.fullscreen_preview_modal.open_fresh(doc.project.active_frame);
            }
        }
        if top_actions.open_proc_anim_modal {
            if let Some(doc) = self.documents.get(self.active_doc_idx) {
                self.proc_anim_modal.open_fresh(doc.project.metadata.palette.colors.len());
            }
        }
        if top_actions.open_slash_arc_modal {
            let fc = self
                .documents
                .get(self.active_doc_idx)
                .map(|d| d.project.metadata.frame_count.max(1) as usize)
                .unwrap_or(1);
            self.slash_arc_modal.open_fresh(fc);
        }
        if top_actions.open_fire_gen_modal {
            self.open_fire_gen_for_active_doc();
        }
        if top_actions.open_cloth_gen_modal {
            self.cloth_gen_modal.open_fresh();
        }
        if top_actions.open_light25d_modal {
            self.light25d_modal.open_fresh();
        }
        if top_actions.open_particle_gen_modal {
            self.particle_gen_modal.open_fresh();
        }
        if top_actions.open_styled_text_modal {
            self.styled_text_modal.open_fresh();
        }
        if top_actions.open_tilemap_modal {
            self.tilemap_modal.open_fresh(self.tools.fg_color);
        }
        if top_actions.open_mcp_modal {
            self.mcp_modal.open = true;
        }
        if top_actions.open_nine_slice_modal {
            if let Some(doc) = self.documents.get(self.active_doc_idx) {
                self.nine_slice_modal
                    .open_fresh(doc.project.metadata.frame_width, doc.project.metadata.frame_height);
            }
        }
        if let Some(preset) = top_actions.apply_layout_preset {
            self.apply_layout_preset(preset);
        }

        if let Some(lang) = top_actions.language_changed {
            self.settings.language = lang;
            let _ = self.settings.save();
            crate::web::check_and_fetch_web_fonts(lang);
            ctx.request_repaint();
        }
        if let Some(th) = top_actions.theme_changed {
            self.settings.theme = th;
            self.app_theme = th;
            let _ = self.settings.save();
        }

        if self.documents.is_empty() {
            if self.logo_texture.is_none() {
                self.logo_texture = crate::theme::load_app_logo_texture(ctx);
            }
            egui::CentralPanel::default().show(ui, |ui| {
                let start_action = show_start_screen(
                    ui,
                    &self.i18n,
                    &self.settings.recent_projects,
                    &AppSettings::settings_file_path(),
                    self.logo_texture.as_ref(),
                );
                match start_action {
                    StartScreenAction::None => {}
                    StartScreenAction::NewProject => {
                        self.wizard.open = true;
                    }
                    StartScreenAction::OpenProject => {
                        self.io.trigger_open_dialog(ctx.clone());
                    }
                    StartScreenAction::OpenSlicer => {
                        self.io.trigger_load_slicer_sheet_dialog(ctx.clone());
                    }
                    StartScreenAction::OpenDemo => {
                        match IoManager::load_demo_cat_project() {
                            Ok(demo) => {
                                self.open_project_doc(demo);
                                self.status_key = "app.status.demo_loaded";
                            }
                            Err(e) => {
                                log::error!("Failed to load demo project: {}", e);
                            }
                        }
                    }
                    StartScreenAction::OpenRecent(path) => {
                        self.open_recent_project(path);
                    }
                    StartScreenAction::RemoveRecent(path) => {
                        self.pending_delete_recent = Some(path);
                    }
                }
            });
        } else {
            if self.show_left_dock {
                let old_cols = self.tools.two_columns;
                show_left_dock(ui, &self.i18n, &mut self.tools, Some(&mut self.settings));
                if self.tools.two_columns != old_cols {
                    self.settings.tools_two_columns = self.tools.two_columns;
                    let _ = self.settings.save();
                }
            }

            let replace_color_pick_target = if self.replace_color_modal.open {
                self.replace_color_modal.picking
            } else {
                None
            };
            let prev_fg_for_picking = self.tools.fg_color;
            let prev_bg_for_picking = self.tools.bg_color;
            let saved_tool_for_picking = self.tools.active_tool;
            if replace_color_pick_target.is_some() {
                self.tools.active_tool = crate::tools::ToolKind::Eyedropper;
            }

            if self.show_right_dock {
                if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
                    let bg = (doc.viewport.background_mode, doc.viewport.custom_bg_color);
                    let right_actions = show_right_dock(
                        ui,
                        &self.i18n,
                        &mut doc.project,
                        &mut self.tools,
                        &mut doc.preview,
                        &doc.renderer,
                        bg,
                        Some(&mut self.settings),
                    );
                    if let Some(snap) = right_actions.snapshot_to_record {
                        doc.history.push(snap);
                    }
                    if right_actions.trigger_load_sketch {
                        self.io.trigger_load_sketch_dialog(doc.id, ctx.clone());
                    }
                    if right_actions.trigger_clear_sketch {
                        doc.project.set_sketch_image(None, None, None);
                    }
                    if right_actions.trigger_bake_sketch {
                        let has_sel = !doc.renderer.selection.is_empty();
                        let pal = doc.project.metadata.palette.colors.clone();
                        let lock_alpha = self.tools.lock_alpha;
                        let batch = self.tools.batch_mode;
                        let (ox, oy) = doc.project.metadata.frame_origin(doc.project.active_frame);
                        let fw = doc.project.metadata.frame_width;
                        let fh = doc.project.metadata.frame_height;
                        let (detected_bg_pixelated, detected_bg_original) = if let Some(sketch_img) = &doc.project.sketch_rgba {
                            let corner_sample = doc.project.metadata.sketch.sample_pixel_area(
                                sketch_img,
                                fw,
                                fh,
                                0,
                                0,
                                crate::model::sketch::PixelPrecisionMode::Dominant,
                                0,
                                None,
                                false,
                            );
                            let pix_bg = corner_sample.map(|c| {
                                if !pal.is_empty() {
                                    let snapped = crate::model::palette::nearest_palette_color_rgb(c, &pal);
                                    [snapped[0], snapped[1], snapped[2]]
                                } else {
                                    [c[0], c[1], c[2]]
                                }
                            });
                            let orig_p = sketch_img.get_pixel(0, 0);
                            let orig_bg = Some([orig_p[0], orig_p[1], orig_p[2]]);
                            (pix_bg, orig_bg)
                        } else {
                            (None, None)
                        };
                        let mut has_pixels = false;
                        for y in 0..fh {
                            for x in 0..fw {
                                let ax = ox + x;
                                let ay = oy + y;
                                if ax < doc.project.atlas_rgba.width()
                                    && ay < doc.project.atlas_rgba.height()
                                    && doc.project.atlas_rgba.get_pixel(ax, ay)[3] > 0
                                {
                                    has_pixels = true;
                                    break;
                                }
                            }
                            if has_pixels {
                                break;
                            }
                        }
                        self.last_bake_sketch_preview_settings = None;
                        self.last_bake_sketch_preview_frame = None;
                        self.bake_sketch_modal.open_with(
                            has_sel,
                            &pal,
                            lock_alpha,
                            batch,
                            detected_bg_pixelated,
                            detected_bg_original,
                            has_pixels,
                        );
                    }
                    if right_actions.trigger_import_palette {
                        self.io.trigger_import_palette_dialog(doc.id, ctx.clone());
                    }
                    if right_actions.trigger_export_palette_png {
                        self.io.trigger_export_palette_dialog(
                            &doc.project.metadata.palette.colors,
                            ctx.clone(),
                        );
                    }
                    if right_actions.trigger_export_palette_hex {
                        self.io.trigger_export_palette_hex_dialog(
                            &doc.project.metadata.palette.colors,
                            ctx.clone(),
                        );
                    }
                    if right_actions.trigger_export_palette_gpl {
                        self.io.trigger_export_palette_gpl_dialog(
                            &doc.project.metadata.project_name,
                            &doc.project.metadata.palette.colors,
                            ctx.clone(),
                        );
                    }
                    if right_actions.trigger_export_palette_act {
                        self.io.trigger_export_palette_act_dialog(
                            &doc.project.metadata.project_name,
                            &doc.project.metadata.palette.colors,
                            ctx.clone(),
                        );
                    }
                    if let Some(criterion) = right_actions.trigger_sort_palette {
                        doc.record_history();
                        sort_palette_colors(&mut doc.project.metadata.palette.colors, criterion);
                        let active_s = doc.project.metadata.palette.active_swap_index;
                        if let Some(swap) = doc.project.metadata.palette.swaps.get_mut(active_s) {
                            swap.colors = doc.project.metadata.palette.colors.clone();
                        }
                        doc.project.has_unsaved_changes = true;
                        self.status_key = "app.status.palette_sorted";
                    }
                    if right_actions.trigger_remove_duplicate_colors
                        || right_actions.trigger_remove_unused_colors
                    {
                        let snap = doc.current_snapshot();
                        let removed = if right_actions.trigger_remove_duplicate_colors {
                            remove_duplicate_colors(&mut doc.project.metadata.palette.colors)
                        } else {
                            let comp = doc.project.composited_atlas_rgba();
                            remove_unused_colors(&mut doc.project.metadata.palette.colors, &comp)
                        };
                        if removed > 0 {
                            let active_s = doc.project.metadata.palette.active_swap_index;
                            if let Some(swap) = doc.project.metadata.palette.swaps.get_mut(active_s) {
                                swap.colors = doc.project.metadata.palette.colors.clone();
                            }
                            doc.history.push(snap);
                            doc.project.has_unsaved_changes = true;
                            self.status_key = "app.status.palette_sorted";
                        }
                    }
                    if right_actions.trigger_remap_palette_modal {
                        self.last_remap_palette_preview_action = None;
                        self.last_remap_palette_preview_frame = None;
                        self.last_remap_palette_preview_enabled = false;
                        self.remap_palette_modal
                            .open_with(!doc.renderer.selection.is_empty(), doc.project.metadata.palette.colors.len());
                    }
                    if right_actions.trigger_extract_palette_modal {
                        let comp = doc.project.composited_atlas_rgba();
                        let limit = doc.project.metadata.target_color_limit.unwrap_or(64) as usize;
                        self.extract_palette_modal.open_with(
                            self.i18n.tr("panel.palette.extract_sheet_title").to_string(),
                            &comp,
                            limit,
                        );
                    }
                    if let Some(del_skin) = right_actions.request_delete_skin {
                        self.pending_delete_doc_id = Some(doc.id);
                        self.pending_delete_skin = Some(del_skin);
                    }
                    if let Some(slot_info) = right_actions.request_delete_palette_slot {
                        self.pending_delete_doc_id = Some(doc.id);
                        self.pending_delete_palette_slot = Some(slot_info);
                    }
                    if let Some(pt_info) = right_actions.request_delete_pivot_point {
                        self.pending_delete_doc_id = Some(doc.id);
                        self.pending_delete_pivot_point = Some(pt_info);
                    }
                    if right_actions.trigger_copy_prev_action_points {
                        let snap = doc.current_snapshot();
                        let cur_f = doc.project.active_frame;
                        if doc.project.copy_action_points_from_prev_frame(cur_f) {
                            doc.history.push(snap);
                        }
                    }
                    if let Some(target_ap) = right_actions.trigger_apply_action_points_all_frames {
                        let snap = doc.current_snapshot();
                        let cur_f = doc.project.active_frame;
                        if doc.project.apply_action_points_to_all_frames(cur_f, target_ap) {
                            doc.history.push(snap);
                        }
                    }
                }
            }

            if self.show_bottom_dock {
                if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
                    let bottom_actions = show_bottom_dock(
                        ui,
                        &self.i18n,
                        &mut doc.project,
                        &mut doc.history,
                        &mut doc.preview,
                        &doc.renderer,
                        self.app_theme,
                    );
                    if let Some(f_idx) = bottom_actions.trigger_import_single_frame {
                        self.io
                            .trigger_import_single_frame_dialog(doc.id, f_idx, ctx.clone());
                    }
                    if let Some(f_idx) = bottom_actions.trigger_export_single_frame {
                        let frame_img = doc.project.export_single_frame_rgba(f_idx);
                        let default_name = format!(
                            "{}{}.png",
                            doc.project.metadata.project_name,
                            f_idx + 1
                        );
                        self.io.trigger_export_single_frame_dialog(
                            &default_name,
                            frame_img,
                            ctx.clone(),
                        );
                    }
                    if let Some(f_idx) = bottom_actions.trigger_inbetween_modal {
                        self.inbetween_modal.open_for(f_idx, &doc.project);
                    }
                    if bottom_actions.trigger_inbetween_all_modal {
                        self.inbetween_modal.open_for_all(&doc.project);
                    }
                    if let Some(del_idx) = bottom_actions.request_delete_frame {
                        self.pending_delete_doc_id = Some(doc.id);
                        self.pending_delete_frame = Some(del_idx);
                    }
                    if let Some(tag_info) = bottom_actions.request_delete_tag {
                        self.pending_delete_doc_id = Some(doc.id);
                        self.pending_delete_tag = Some(tag_info);
                    }
                    if let Some(layer_info) = bottom_actions.request_delete_layer {
                        self.pending_delete_doc_id = Some(doc.id);
                        self.pending_delete_layer = Some(layer_info);
                    }
                }
            }

            let bg_before_center = self
                .documents
                .get(self.active_doc_idx)
                .map(|d| (d.viewport.background_mode, d.viewport.custom_bg_color));
            if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
                show_center_workspace(
                    ui,
                    &self.i18n,
                    &mut doc.project,
                    &mut doc.viewport,
                    &mut self.tools,
                    &mut doc.history,
                    &mut doc.renderer,
                );
            }
            self.sync_global_background_if_changed(bg_before_center);

            if let Some(target) = replace_color_pick_target {
                self.tools.active_tool = saved_tool_for_picking;
                let mut picked_color = None;

                if let Some(doc) = self.documents.get(self.active_doc_idx) {
                    if let Some((lx, ly)) = doc.viewport.hover_pixel {
                        if ctx.input(|i| i.pointer.primary_pressed() || i.pointer.primary_clicked()) {
                            let (ox, oy) = doc.project.metadata.frame_origin(doc.project.active_frame);
                            let ax = ox + lx as u32;
                            let ay = oy + ly as u32;
                            let src_rgba = if let Some((b_idx, b_layer, ref orig_rgba)) = self.modal_preview_backup {
                                if b_idx == self.active_doc_idx
                                    && b_layer == doc.project.metadata.active_layer
                                {
                                    orig_rgba
                                } else {
                                    &doc.project.atlas_rgba
                                }
                            } else {
                                &doc.project.atlas_rgba
                            };
                            if ax < src_rgba.width() && ay < src_rgba.height() {
                                let p = *src_rgba.get_pixel(ax, ay);
                                picked_color = Some([p[0], p[1], p[2], p[3]]);
                            }
                        }
                    }
                }

                if picked_color.is_none() {
                    if self.tools.fg_color != prev_fg_for_picking {
                        picked_color = Some(self.tools.fg_color);
                    } else if self.tools.bg_color != prev_bg_for_picking {
                        picked_color = Some(self.tools.bg_color);
                    }
                }

                if let Some(col) = picked_color {
                    match target {
                        crate::ui::modals::ReplaceColorPickTarget::From => {
                            self.replace_color_modal.from_color = col;
                        }
                        crate::ui::modals::ReplaceColorPickTarget::To => {
                            self.replace_color_modal.to_color = col;
                        }
                    }
                    self.replace_color_modal.picking = None;
                }
                self.tools.fg_color = prev_fg_for_picking;
                self.tools.bg_color = prev_bg_for_picking;
            }
        }

        // Modals
        if let Some(new_meta) = self.wizard.show(ctx, &self.i18n) {
            self.settings.new_project.is_animation_atlas =
                self.wizard.project_type == WizardProjectType::AnimationAtlas;
            self.settings.new_project.frame_width = self.wizard.frame_width;
            self.settings.new_project.frame_height = self.wizard.frame_height;
            self.settings.new_project.frame_count = self.wizard.frame_count;
            self.settings.new_project.columns = self.wizard.columns;
            self.settings.new_project.selected_palette_preset = self.wizard.selected_palette_preset;
            self.settings.new_project.color_limit_index = self.wizard.color_limit_index;
            let _ = self.settings.save();

            self.open_project_doc(Project::new(new_meta));
            self.status_key = "app.status.project_created";
        }

        let regrid_res = if let Some(doc) = self.documents.get(self.active_doc_idx) {
            self.regrid_modal.show(ctx, &self.i18n, &doc.project)
        } else {
            None
        };
        if let Some(new_cols) = regrid_res {
            if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
                doc.record_history();
                doc.project.regrid_atlas(new_cols);
                doc.viewport.needs_fit_to_view = true;
            }
        }

        if let Some((nw, nh, acol, arow)) = self.resize9_modal.show(ctx, &self.i18n) {
            if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
                let ow = doc.project.metadata.frame_width;
                let oh = doc.project.metadata.frame_height;
                if nw != ow || nh != oh {
                    doc.record_history();
                    doc.project.resize_frames_9grid(nw, nh, acol, arow);
                    doc.renderer.selection.clear();
                    doc.renderer.invalidate_textures();
                    doc.viewport.needs_fit_to_view = true;
                    self.status_key = "app.status.canvas_resized";
                }
            }
        }

        let inbetween_res = if let Some(doc) = self.documents.get(self.active_doc_idx) {
            let bg = (doc.viewport.background_mode, doc.viewport.custom_bg_color);
            self.inbetween_modal.show(ctx, &self.i18n, &doc.project, bg)
        } else {
            None
        };
        if let Some(config) = inbetween_res {
            if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
                doc.record_history();
                match config.mode {
                    InbetweenMode::SinglePair => {
                        let src_idx = self.inbetween_modal.source_frame;
                        doc.project.insert_inbetweens_at(src_idx, &config);
                        self.status_key = "app.status.inbetweens_generated";
                    }
                    InbetweenMode::AllFrames => {
                        doc.project.insert_inbetweens_all_frames(&config);
                        self.status_key = "app.status.inbetweens_all_generated";
                    }
                }
                doc.renderer.ensure_texture(ctx, &mut doc.project);
            }
        }

        let export_png_res = if let Some(doc) = self.documents.get(self.active_doc_idx) {
            self.export_png_modal.show(ctx, &self.i18n, &doc.project)
        } else {
            None
        };
        if let Some((scale, extrude)) = export_png_res {
            if let Some(doc) = self.documents.get(self.active_doc_idx) {
                match encode_scaled_png_bytes(&doc.project, scale, extrude) {
                    Ok(png_bytes) => {
                        let default_name =
                            format!("{}_{}x.png", doc.project.metadata.project_name, scale);
                        self.io
                            .trigger_save_exported_png(&default_name, png_bytes, ctx.clone());
                    }
                    Err(e) => self.io.push_event(IoEvent::Error(e)),
                }
            }
        }

        let export_gif_res = if let Some(doc) = self.documents.get(self.active_doc_idx) {
            self.export_gif_modal.show(ctx, &self.i18n, &doc.project)
        } else {
            None
        };
        if let Some((scale, start_f, end_f)) = export_gif_res {
            if let Some(doc) = self.documents.get(self.active_doc_idx) {
                match encode_animated_gif_bytes(&doc.project, scale, start_f, end_f) {
                    Ok(gif_bytes) => {
                        let default_name = format!("{}.gif", doc.project.metadata.project_name);
                        self.io
                            .trigger_save_exported_gif(&default_name, gif_bytes, ctx.clone());
                    }
                    Err(e) => self.io.push_event(IoEvent::Error(e)),
                }
            }
        }

        let export_webm_res = if let Some(doc) = self.documents.get(self.active_doc_idx) {
            self.export_webm_modal.show(ctx, &self.i18n, &doc.project)
        } else {
            None
        };
        if let Some(action) = export_webm_res {
            if let Some(doc) = self.documents.get(self.active_doc_idx) {
                self.io.trigger_export_webm_dialog(
                    &doc.project,
                    action.scale,
                    action.start_frame,
                    action.end_frame,
                    action.bg_rgb,
                    action.quality,
                    action.loops,
                    ctx.clone(),
                );
            }
        }

        let active_proj = self.documents.get(self.active_doc_idx).map(|d| &d.project);
        let export_packed_res = self.pack_atlas_modal.show(ctx, &self.i18n, active_proj);
        if let Some(action) = export_packed_res {
            if let Some(doc) = self.documents.get(self.active_doc_idx) {
                match crate::io::packer::pack_project_atlas(&doc.project, &action.settings) {
                    Ok(result) => {
                        let default_name = doc.project.metadata.project_name.clone();
                        let json_text = crate::io::packer::encode_packed_atlas_json(
                            &result,
                            &doc.project,
                            &format!("{}_packed.png", default_name),
                        );
                        match IoManager::encode_png_bytes(&result.atlas_image) {
                            Ok(png_bytes) => {
                                self.io.trigger_export_packed_atlas_dialog(
                                    &default_name,
                                    png_bytes,
                                    json_text,
                                    ctx.clone(),
                                );
                                self.status_key = "app.status.atlas_packed";
                            }
                            Err(e) => self.io.push_event(IoEvent::Error(e)),
                        }
                    }
                    Err(e) => self.io.push_event(IoEvent::Error(e)),
                }
            }
        }

        if let Some(batch_cfg) = self.batch_export_modal.show(ctx, &self.i18n) {
            if let Some(doc) = self.documents.get(self.active_doc_idx) {
                let nine_slice = if self.batch_export_modal.include_nine_slice {
                    Some(self.batch_export_modal.nine_slice_margins)
                } else {
                    None
                };
                self.io.trigger_batch_export_zip_dialog(
                    &doc.project,
                    &batch_cfg,
                    nine_slice,
                    ctx.clone(),
                );
            }
        }

        let any_fx_modal_open_before = self.replace_color_modal.open
            || self.color_adjust_modal.open
            || self.outline_fx_modal.open
            || self.convolution_modal.open
            || self.pixel_filters_modal.open
            || self.remap_palette_modal.open
            || self.rotate_modal.open
            || self.bake_sketch_modal.open
            || self.offset_wrap_modal.open;
        if any_fx_modal_open_before {
            let target_key = self
                .documents
                .get(self.active_doc_idx)
                .map(|doc| (self.active_doc_idx, doc.project.metadata.active_layer));
            if let Some((doc_idx, layer_idx)) = target_key {
                let needs_restore_and_backup = match &self.modal_preview_backup {
                    Some((b_idx, b_layer, _)) => *b_idx != doc_idx || *b_layer != layer_idx,
                    None => false,
                };
                if needs_restore_and_backup {
                    self.restore_modal_preview_backup(Some(ctx));
                }
                if self.modal_preview_backup.is_none() {
                    if let Some(doc) = self.documents.get(doc_idx) {
                        self.modal_preview_backup =
                            Some((doc_idx, layer_idx, doc.project.atlas_rgba.clone()));
                    }
                }
            }
        }

        if self.rotate_modal.open || self.modify_selection_modal.open {
            let needs_restore = match &self.modal_selection_preview_backup {
                Some((b_idx, _)) => *b_idx != self.active_doc_idx,
                None => false,
            };
            if needs_restore {
                self.restore_modal_selection_preview_backup();
            }
            if self.modal_selection_preview_backup.is_none() {
                if let Some(doc) = self.documents.get(self.active_doc_idx) {
                    self.last_modify_selection_preview = None;
                    self.modal_selection_preview_backup =
                        Some((self.active_doc_idx, doc.renderer.selection.clone()));
                }
            }
        }

        let pal_slice = self
            .documents
            .get(self.active_doc_idx)
            .map(|d| d.project.metadata.palette.colors.as_slice());

        if let Some(action) = self.replace_color_modal.show(
            ctx,
            &self.i18n,
            self.tools.fg_color,
            self.tools.bg_color,
            Some(&mut self.settings),
            pal_slice,
        ) {
            self.restore_modal_preview_backup(None);
            if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
                if !doc.project.active_layer_locked() {
                    let snap = doc.current_snapshot();
                let fw = doc.project.metadata.frame_width;
                let fh = doc.project.metadata.frame_height;
                let cols = doc.project.metadata.columns.max(1);
                let sel_pixels = if action.in_selection_only && !doc.renderer.selection.is_empty() {
                    Some(&doc.renderer.selection.pixels)
                } else {
                    None
                };
                let mut changed = false;
                if action.all_frames {
                    let total = doc.project.metadata.frame_count;
                    for f in 0..total {
                        let col = f % cols;
                        let row = f / cols;
                        let ox = col * fw;
                        let oy = row * fh;
                        if crate::tools::fill::replace_color_in_region(
                            &mut doc.project.atlas_rgba,
                            ox,
                            oy,
                            fw,
                            fh,
                            action.from_color,
                            action.to_color,
                            sel_pixels,
                            action.tolerance,
                        ) {
                            changed = true;
                        }
                    }
                } else {
                    let f = doc.project.active_frame as u32;
                    let col = f % cols;
                    let row = f / cols;
                    let ox = col * fw;
                    let oy = row * fh;
                    if crate::tools::fill::replace_color_in_region(
                        &mut doc.project.atlas_rgba,
                        ox,
                        oy,
                        fw,
                        fh,
                        action.from_color,
                        action.to_color,
                        sel_pixels,
                        action.tolerance,
                    ) {
                        changed = true;
                    }
                }
                doc.project.canvas_dirty = true;
                    if changed {
                        doc.history.push(snap);
                        doc.project.has_unsaved_changes = true;
                        self.status_key = "app.status.color_replaced";
                    }
                }
            }
        }

        if let Some(action) = self.color_adjust_modal.show(ctx, &self.i18n) {
            self.restore_modal_preview_backup(None);
            if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
                if !doc.project.active_layer_locked() {
                    let snap = doc.current_snapshot();
                let fw = doc.project.metadata.frame_width;
                let fh = doc.project.metadata.frame_height;
                let cols = doc.project.metadata.columns.max(1);
                let sel_pixels = if action.in_selection_only && !doc.renderer.selection.is_empty() {
                    Some(&doc.renderer.selection.pixels)
                } else {
                    None
                };
                let mut changed = false;
                if action.all_frames {
                    let total = doc.project.metadata.frame_count;
                    for f in 0..total {
                        let col = f % cols;
                        let row = f / cols;
                        let ox = col * fw;
                        let oy = row * fh;
                        if crate::tools::fill::adjust_hsv_in_region(
                            &mut doc.project.atlas_rgba,
                            ox,
                            oy,
                            fw,
                            fh,
                            action.hue_shift,
                            action.sat_shift,
                            action.val_shift,
                            action.contrast,
                            sel_pixels,
                        ) {
                            changed = true;
                        }
                    }
                } else {
                    let f = doc.project.active_frame as u32;
                    let col = f % cols;
                    let row = f / cols;
                    let ox = col * fw;
                    let oy = row * fh;
                    if crate::tools::fill::adjust_hsv_in_region(
                        &mut doc.project.atlas_rgba,
                        ox,
                        oy,
                        fw,
                        fh,
                        action.hue_shift,
                        action.sat_shift,
                        action.val_shift,
                        action.contrast,
                        sel_pixels,
                    ) {
                        changed = true;
                    }
                }
                doc.project.canvas_dirty = true;
                if changed {
                    doc.history.push(snap);
                    doc.project.has_unsaved_changes = true;
                    self.status_key = "app.status.colors_adjusted";
                }
                }
            }
        }

        if let Some((mode, shape, amount)) = self.modify_selection_modal.show(ctx, &self.i18n) {
            self.last_modify_selection_preview = None;
            if let Some((b_idx, orig_sel)) = self.modal_selection_preview_backup.take() {
                if let Some(doc) = self.documents.get_mut(b_idx) {
                    doc.renderer.selection = orig_sel;
                }
            }
            match mode {
                ModifySelectionMode::Expand => self.expand_selection(amount, shape),
                ModifySelectionMode::Contract => self.contract_selection(amount, shape),
                ModifySelectionMode::Border => self.border_selection(amount, shape),
            }
        } else if self.modify_selection_modal.open {
            if let Some((b_idx, ref orig_sel)) = self.modal_selection_preview_backup {
                let amount = self.modify_selection_modal.amount.clamp(1, 32);
                let shape = self.modify_selection_modal.shape;
                let mode = self.modify_selection_modal.mode;
                let preview = self.modify_selection_modal.preview;
                let cur_params = (mode, shape, amount, preview);
                if self.last_modify_selection_preview != Some(cur_params) {
                    self.last_modify_selection_preview = Some(cur_params);
                    if let Some(doc) = self.documents.get_mut(b_idx) {
                        doc.renderer.selection = orig_sel.clone();
                        if preview && !doc.renderer.selection.is_empty() {
                            let fw = doc.project.metadata.frame_width;
                            let fh = doc.project.metadata.frame_height;
                            match mode {
                                ModifySelectionMode::Expand => {
                                    doc.renderer.selection.expand(amount, shape, fw, fh);
                                }
                                ModifySelectionMode::Contract => {
                                    doc.renderer.selection.contract(amount, shape);
                                }
                                ModifySelectionMode::Border => {
                                    doc.renderer.selection.border(amount, shape);
                                }
                            }
                        }
                    }
                }
            }
        } else if !self.rotate_modal.open {
            self.last_modify_selection_preview = None;
            if let Some((b_idx, orig_sel)) = self.modal_selection_preview_backup.take() {
                if let Some(doc) = self.documents.get_mut(b_idx) {
                    doc.renderer.selection = orig_sel;
                }
            }
        }

        if self.outline_fx_modal.open {
            let outline_tags = self
                .documents
                .get(self.active_doc_idx)
                .map(|d| d.project.metadata.tags.clone())
                .unwrap_or_default();
            if let Some(action) = self.outline_fx_modal.show(
                ctx,
                &self.i18n,
                self.tools.fg_color,
                self.tools.bg_color,
                &outline_tags,
                Some(&mut self.settings),
            ) {
                self.restore_modal_preview_backup(None);
                self.apply_outline_fx(action);
            }
        }
        if self.outline_fx_modal.request_click_outline {
            self.outline_fx_modal.request_click_outline = false;
            self.restore_modal_preview_backup(None);
            self.tools.click_outline_mode = true;
            self.tools.custom_brush = None;
        }

        if let Some(action) = self.convolution_modal.show(ctx, &self.i18n) {
            self.restore_modal_preview_backup(None);
            self.apply_convolution(action);
        }

        if let Some(action) = self.pixel_filters_modal.show(ctx, &self.i18n) {
            match action {
                PixelFiltersAction::Apply => {
                    self.restore_modal_preview_backup(None);
                    self.apply_pixel_filters(action);
                }
                PixelFiltersAction::Cancel => {
                    self.restore_modal_preview_backup(Some(ctx));
                }
            }
        }

        if let Some(action) = self.remap_palette_modal.show(ctx, &self.i18n) {
            self.restore_modal_preview_backup(None);
            self.apply_palette_remap(action);
        }

        if let Some(action) = self.extract_palette_modal.show(ctx, &self.i18n) {
            match action {
                ExtractPaletteAction::Apply { colors, append } => {
                    if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
                        doc.record_history();
                        if append {
                            for col in colors {
                                if !doc.project.metadata.palette.colors.contains(&col) {
                                    doc.project.metadata.palette.colors.push(col);
                                    for swap in &mut doc.project.metadata.palette.swaps {
                                        swap.colors.push(col);
                                    }
                                }
                            }
                        } else {
                            doc.project.metadata.palette.colors = colors.clone();
                            for swap in &mut doc.project.metadata.palette.swaps {
                                swap.colors = colors.clone();
                            }
                        }
                        if !doc.project.metadata.palette.colors.is_empty() {
                            self.tools.fg_color = doc.project.metadata.palette.colors[0];
                        }
                        doc.project.has_unsaved_changes = true;
                        self.status_key = "app.status.palette_extracted";
                    }
                }
                ExtractPaletteAction::Cancel => {}
            }
        }

        if let Some(action) = self.rotate_modal.show(ctx, &self.i18n) {
            self.restore_modal_preview_backup(None);
            self.restore_modal_selection_preview_backup();
            self.apply_rotate_arbitrary(action);
        }

        if let Some(action) = self.bake_sketch_modal.show(ctx, &self.i18n) {
            self.restore_modal_preview_backup(None);
            self.apply_bake_sketch(action);
        }

        if let Some(cmd) = self.command_palette.show(ctx, &self.i18n) {
            self.execute_command(cmd, ctx);
        }

        let history_jump = if let Some(doc) = self.documents.get(self.active_doc_idx) {
            self.history_modal.show(ctx, &self.i18n, &doc.history)
        } else {
            None
        };
        if let Some(delta) = history_jump {
            if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
                if delta < 0 {
                    for _ in 0..delta.unsigned_abs() {
                        doc.perform_undo();
                    }
                } else {
                    for _ in 0..delta as usize {
                        doc.perform_redo();
                    }
                }
            }
        }

        let (fw_wrap, fh_wrap) = self
            .documents
            .get(self.active_doc_idx)
            .map(|d| (d.project.metadata.frame_width, d.project.metadata.frame_height))
            .unwrap_or((32, 32));
        if let Some((dx, dy, all_frames)) = self.offset_wrap_modal.show(ctx, &self.i18n, fw_wrap, fh_wrap) {
            self.restore_modal_preview_backup(None);
            if let Some(doc) = self.documents.get_mut(self.active_doc_idx) {
                if !doc.project.active_layer_locked() {
                    let snap = doc.current_snapshot();
                    let frames: Vec<usize> = if all_frames {
                        (0..doc.project.metadata.frame_count as usize).collect()
                    } else {
                        vec![doc.project.active_frame]
                    };
                    for f_idx in frames {
                        let (ox, oy) = doc.project.metadata.frame_origin(f_idx);
                        nudge_region(&mut doc.project.atlas_rgba, ox, oy, fw_wrap, fh_wrap, dx, dy, true);
                    }
                    doc.history.push(snap);
                    doc.project.has_unsaved_changes = true;
                    doc.project.canvas_dirty = true;
                    self.status_key = "app.status.filter_applied";
                }
            }
        }

        if let Some(doc) = self.documents.get(self.active_doc_idx) {
            let bg = (doc.viewport.background_mode, doc.viewport.custom_bg_color);
            self.fullscreen_preview_modal.show(ctx, &self.i18n, &doc.project, bg);
            self.nine_slice_modal.show(ctx, &self.i18n, &doc.project, bg);
        }

        let proc_action = if let Some(doc) = self.documents.get(self.active_doc_idx) {
            let bg = (doc.viewport.background_mode, doc.viewport.custom_bg_color);
            self.proc_anim_modal.show(ctx, &self.i18n, &doc.project, bg, Some(&mut self.settings))
        } else {
            None
        };
        if let Some(action) = proc_action {
            self.apply_generated_frames_to_doc(action.frames, action.append_after_current);
        }

        let slash_action = if let Some(doc) = self.documents.get(self.active_doc_idx) {
            let bg = (doc.viewport.background_mode, doc.viewport.custom_bg_color);
            self.slash_arc_modal.show(ctx, &self.i18n, &doc.project, bg, Some(&mut self.settings))
        } else {
            None
        };
        if let Some((frames, append)) = slash_action {
            self.apply_generated_frames_to_doc(frames, append);
        }

        let fire_action = if let Some(doc) = self.documents.get(self.active_doc_idx) {
            let bg = (doc.viewport.background_mode, doc.viewport.custom_bg_color);
            self.fire_gen_modal.show(ctx, &self.i18n, &doc.project, bg, Some(&mut self.settings))
        } else {
            None
        };
        if let Some(action) = fire_action {
            if action.bake_to_new_layer {
                let fire_layer_name = self.i18n.tr("modal.fire_gen.layer_name").to_string();
                self.apply_generated_frames_to_new_layer(&fire_layer_name, action.frames);
            } else {
                self.apply_generated_frames_to_doc(action.frames, action.append_after_current);
            }
        }

        let cloth_action = if let Some(doc) = self.documents.get(self.active_doc_idx) {
            let bg = (doc.viewport.background_mode, doc.viewport.custom_bg_color);
            self.cloth_gen_modal.show(ctx, &self.i18n, &doc.project, bg)
        } else {
            None
        };
        if let Some(action) = cloth_action {
            if action.bake_to_new_layer {
                let cloth_layer_name = self.i18n.tr("modal.cloth.layer_name").to_string();
                self.apply_generated_frames_to_new_layer(&cloth_layer_name, action.frames);
            } else {
                self.apply_generated_frames_to_doc(action.frames, action.append_after_current);
            }
        }

        let light25d_action = if let Some(doc) = self.documents.get(self.active_doc_idx) {
            let bg = (doc.viewport.background_mode, doc.viewport.custom_bg_color);
            self.light25d_modal.show(ctx, &self.i18n, &doc.project, bg)
        } else {
            None
        };
        if let Some(action) = light25d_action {
            if action.bake_to_new_layer {
                let layer_name = self.i18n.tr("modal.light25d.layer_name").to_string();
                self.apply_generated_frames_to_new_layer(&layer_name, action.frames);
            } else {
                self.apply_generated_frames_to_doc(action.frames, action.append_after_current);
            }
        }

        let particle_action = if let Some(doc) = self.documents.get(self.active_doc_idx) {
            let bg = (doc.viewport.background_mode, doc.viewport.custom_bg_color);
            self.particle_gen_modal.show(ctx, &self.i18n, &doc.project, bg)
        } else {
            None
        };
        if let Some(action) = particle_action {
            if action.bake_to_new_layer {
                let layer_name = self.i18n.tr("modal.particle.layer_name").to_string();
                self.apply_generated_frames_to_new_layer(&layer_name, action.frames);
            } else {
                self.apply_generated_frames_to_doc(action.frames, action.append_after_current);
            }
        }

        let styled_text_action = if let Some(doc) = self.documents.get(self.active_doc_idx) {
            let bg = (doc.viewport.background_mode, doc.viewport.custom_bg_color);
            self.styled_text_modal.show(ctx, &self.i18n, &doc.project, bg)
        } else {
            None
        };
        if let Some(action) = styled_text_action {
            if action.bake_to_new_layer {
                let layer_name = self.i18n.tr("modal.styled_text.layer_name").to_string();
                self.apply_generated_frames_to_new_layer(&layer_name, action.frames);
            } else {
                self.apply_generated_frames_to_doc(action.frames, action.append_after_current);
            }
        }

        let tilemap_action = if let Some(doc) = self.documents.get(self.active_doc_idx) {
            let bg = (doc.viewport.background_mode, doc.viewport.custom_bg_color);
            self.tilemap_modal.show(ctx, &self.i18n, &doc.project, bg)
        } else {
            None
        };
        if let Some(action) = tilemap_action {
            match action {
                TilemapApplyAction::BakePixels {
                    image,
                    bake_to_new_layer,
                } => {
                    if bake_to_new_layer {
                        let layer_name = self.i18n.tr("modal.tilemap.layer_name").to_string();
                        self.apply_generated_frames_to_new_layer(&layer_name, vec![image]);
                    } else {
                        self.apply_generated_frames_to_doc(vec![image], false);
                    }
                }
                TilemapApplyAction::BakeTilesetSheet { sheet } => {
                    if let Some(doc) = self.documents.get(self.active_doc_idx) {
                        let fw = doc.project.metadata.frame_width.max(1);
                        let fh = doc.project.metadata.frame_height.max(1);
                        let mut frame_img = image::RgbaImage::new(fw, fh);
                        for y in 0..fh.min(sheet.height()) {
                            for x in 0..fw.min(sheet.width()) {
                                frame_img.put_pixel(x, y, *sheet.get_pixel(x, y));
                            }
                        }
                        let layer_name = self.i18n.tr("modal.tilemap.sheet_layer_name").to_string();
                        self.apply_generated_frames_to_new_layer(&layer_name, vec![frame_img]);
                    }
                }
            }
        }

        if let Some(mcp_action) = self.mcp_modal.show(ctx, &self.i18n, self.mcp_server.as_ref()) {
            match mcp_action {
                McpUiAction::Start { port, auth_token } => {
                    if let Some(mut existing) = self.mcp_server.take() {
                        existing.stop();
                    }
                    match McpServerHandle::start(port, auth_token, ctx.clone()) {
                        Ok(handle) => {
                            if let Some(doc) = self.documents.get(self.active_doc_idx) {
                                let sync_key = McpSyncKey {
                                    doc_id: doc.id,
                                    undo_len: doc.history.undo_len(),
                                    redo_len: doc.history.redo_len(),
                                    active_layer: doc.project.metadata.active_layer,
                                    active_frame: doc.project.active_frame,
                                    layer_count: doc.project.metadata.layers.len(),
                                    frame_count: doc.project.metadata.frame_count,
                                    has_unsaved_changes: doc.project.has_unsaved_changes,
                                };
                                handle.sync_from_ui_if_changed(sync_key, true, || {
                                    doc.project.current_snapshot()
                                });
                            }
                            self.mcp_server = Some(handle);
                            self.mcp_modal.error_msg.clear();
                        }
                        Err(err) => {
                            self.mcp_modal.error_msg = err;
                        }
                    }
                }
                McpUiAction::Stop => {
                    if let Some(mut existing) = self.mcp_server.take() {
                        existing.stop();
                    }
                }
            }
        }

        // Handle live preview or cancel restoration for FX modals
        let any_fx_modal_open_after = self.replace_color_modal.open
            || self.color_adjust_modal.open
            || self.outline_fx_modal.open
            || self.convolution_modal.open
            || self.pixel_filters_modal.open
            || self.remap_palette_modal.open
            || self.rotate_modal.open
            || self.bake_sketch_modal.open
            || self.offset_wrap_modal.open;

        if any_fx_modal_open_after {
            if let Some((b_idx, _b_layer, ref orig_rgba)) = self.modal_preview_backup {
                if let Some(doc) = self.documents.get_mut(b_idx) {
                    if doc.project.active_layer_locked() {
                        // Locked layers must never be mutated by FX live preview.
                    } else {
                    let fw = doc.project.metadata.frame_width;
                    let fh = doc.project.metadata.frame_height;

                    if self.replace_color_modal.open {
                        let current_action = ReplaceColorAction {
                            from_color: self.replace_color_modal.from_color,
                            to_color: self.replace_color_modal.to_color,
                            all_frames: self.replace_color_modal.all_frames,
                            in_selection_only: self.replace_color_modal.in_selection_only
                                && !doc.renderer.selection.is_empty(),
                            tolerance: self.replace_color_modal.tolerance,
                        };
                        let preview_active = self.replace_color_modal.preview && self.replace_color_modal.picking.is_none();
                        if !preview_active {
                            if self.last_replace_color_preview_enabled {
                                doc.project.atlas_rgba = orig_rgba.clone();
                                self.last_replace_color_preview_action = None;
                                self.last_replace_color_preview_frame = None;
                                self.last_replace_color_preview_enabled = false;
                                doc.project.canvas_dirty = true;
                                let _ = doc.renderer.ensure_texture(ctx, &mut doc.project);
                            }
                        } else {
                            let action_changed = self.last_replace_color_preview_action.as_ref() != Some(&current_action);
                            let frame_changed = self.last_replace_color_preview_frame != Some(doc.project.active_frame);
                            let preview_toggled = !self.last_replace_color_preview_enabled;

                            if preview_toggled
                                || frame_changed
                                || (action_changed
                                    && Self::should_run_fx_preview(
                                        ctx,
                                        &mut self.fx_preview_debounce_until,
                                        current_action.all_frames,
                                        doc.project.metadata.frame_count,
                                    ))
                            {
                                doc.project.atlas_rgba = orig_rgba.clone();
                                let sel_pixels = if current_action.in_selection_only {
                                    Some(&doc.renderer.selection.pixels)
                                } else {
                                    None
                                };
                                let frames: Vec<usize> = if current_action.all_frames {
                                    (0..doc.project.metadata.frame_count as usize).collect()
                                } else {
                                    vec![doc.project.active_frame]
                                };
                                for f_idx in frames {
                                    let (ox, oy) = doc.project.metadata.frame_origin(f_idx);
                                    let _ = crate::tools::fill::replace_color_in_region(
                                        &mut doc.project.atlas_rgba,
                                        ox,
                                        oy,
                                        fw,
                                        fh,
                                        current_action.from_color,
                                        current_action.to_color,
                                        sel_pixels,
                                        current_action.tolerance,
                                    );
                                }
                                self.last_replace_color_preview_action = Some(current_action);
                                self.last_replace_color_preview_frame = Some(doc.project.active_frame);
                                self.last_replace_color_preview_enabled = true;
                                doc.project.canvas_dirty = true;
                                let _ = doc.renderer.ensure_texture(ctx, &mut doc.project);
                            }
                        }
                    } else if self.color_adjust_modal.open {
                        let current_action = ColorAdjustAction {
                            hue_shift: self.color_adjust_modal.hue_shift,
                            sat_shift: self.color_adjust_modal.sat_shift,
                            val_shift: self.color_adjust_modal.val_shift,
                            contrast: self.color_adjust_modal.contrast,
                            all_frames: self.color_adjust_modal.all_frames,
                            in_selection_only: self.color_adjust_modal.in_selection_only
                                && !doc.renderer.selection.is_empty(),
                        };
                        let preview_active = self.color_adjust_modal.preview;
                        if !preview_active {
                            if self.last_color_adjust_preview_enabled {
                                doc.project.atlas_rgba = orig_rgba.clone();
                                self.last_color_adjust_preview_action = None;
                                self.last_color_adjust_preview_frame = None;
                                self.last_color_adjust_preview_enabled = false;
                                doc.project.canvas_dirty = true;
                                let _ = doc.renderer.ensure_texture(ctx, &mut doc.project);
                            }
                        } else {
                            let action_changed = self.last_color_adjust_preview_action.as_ref() != Some(&current_action);
                            let frame_changed = self.last_color_adjust_preview_frame != Some(doc.project.active_frame);
                            let preview_toggled = !self.last_color_adjust_preview_enabled;

                            if preview_toggled
                                || frame_changed
                                || (action_changed
                                    && Self::should_run_fx_preview(
                                        ctx,
                                        &mut self.fx_preview_debounce_until,
                                        current_action.all_frames,
                                        doc.project.metadata.frame_count,
                                    ))
                            {
                                doc.project.atlas_rgba = orig_rgba.clone();
                                let sel_pixels = if current_action.in_selection_only {
                                    Some(&doc.renderer.selection.pixels)
                                } else {
                                    None
                                };
                                let frames: Vec<usize> = if current_action.all_frames {
                                    (0..doc.project.metadata.frame_count as usize).collect()
                                } else {
                                    vec![doc.project.active_frame]
                                };
                                for f_idx in frames {
                                    let (ox, oy) = doc.project.metadata.frame_origin(f_idx);
                                    let _ = crate::tools::fill::adjust_hsv_in_region(
                                        &mut doc.project.atlas_rgba,
                                        ox,
                                        oy,
                                        fw,
                                        fh,
                                        current_action.hue_shift,
                                        current_action.sat_shift,
                                        current_action.val_shift,
                                        current_action.contrast,
                                        sel_pixels,
                                    );
                                }
                                self.last_color_adjust_preview_action = Some(current_action);
                                self.last_color_adjust_preview_frame = Some(doc.project.active_frame);
                                self.last_color_adjust_preview_enabled = true;
                                doc.project.canvas_dirty = true;
                                let _ = doc.renderer.ensure_texture(ctx, &mut doc.project);
                            }
                        }
                    } else if self.outline_fx_modal.open {
                        let current_action = OutlineFxAction {
                            color: self.outline_fx_modal.color,
                            thickness: self.outline_fx_modal.thickness,
                            corner_style: self.outline_fx_modal.corner_style,
                            placement: self.outline_fx_modal.placement,
                            all_frames: self.outline_fx_modal.all_frames,
                            target_tag: if self.outline_fx_modal.all_frames {
                                None
                            } else {
                                self.outline_fx_modal.target_tag
                            },
                            in_selection_only: self.outline_fx_modal.in_selection_only
                                && !doc.renderer.selection.is_empty(),
                        };
                        let preview_active = self.outline_fx_modal.preview;
                        if !preview_active {
                            if self.last_outline_fx_preview_enabled {
                                doc.project.atlas_rgba = orig_rgba.clone();
                                self.last_outline_fx_preview_action = None;
                                self.last_outline_fx_preview_frame = None;
                                self.last_outline_fx_preview_enabled = false;
                                doc.project.canvas_dirty = true;
                                let _ = doc.renderer.ensure_texture(ctx, &mut doc.project);
                            }
                        } else {
                            let action_changed = self.last_outline_fx_preview_action.as_ref() != Some(&current_action);
                            let frame_changed = self.last_outline_fx_preview_frame != Some(doc.project.active_frame);
                            let preview_toggled = !self.last_outline_fx_preview_enabled;

                            if preview_toggled
                                || frame_changed
                                || (action_changed
                                    && Self::should_run_fx_preview(
                                        ctx,
                                        &mut self.fx_preview_debounce_until,
                                        current_action.all_frames,
                                        doc.project.metadata.frame_count,
                                    ))
                            {
                                doc.project.atlas_rgba = orig_rgba.clone();
                                let sel_pixels = if current_action.in_selection_only {
                                    Some(&doc.renderer.selection.pixels)
                                } else {
                                    None
                                };
                                let frames = Self::resolve_outline_target_frames(
                                    &doc.project.metadata,
                                    doc.project.active_frame,
                                    &current_action,
                                );
                                for f_idx in frames {
                                    let (ox, oy) = doc.project.metadata.frame_origin(f_idx);
                                    let _ = crate::tools::fill::generate_outline_in_region(
                                        &mut doc.project.atlas_rgba,
                                        ox,
                                        oy,
                                        fw,
                                        fh,
                                        current_action.color,
                                        current_action.thickness.clamp(1, 8),
                                        current_action.corner_style,
                                        current_action.placement,
                                        sel_pixels,
                                    );
                                }
                                self.last_outline_fx_preview_action = Some(current_action);
                                self.last_outline_fx_preview_frame = Some(doc.project.active_frame);
                                self.last_outline_fx_preview_enabled = true;
                                doc.project.canvas_dirty = true;
                                let _ = doc.renderer.ensure_texture(ctx, &mut doc.project);
                            }
                        }
                    } else if self.convolution_modal.open {
                        let current_action = ConvolutionAction {
                            kernel: self.convolution_modal.kernel,
                            divisor: self.convolution_modal.divisor,
                            bias: self.convolution_modal.bias,
                            preserve_alpha: self.convolution_modal.preserve_alpha,
                            all_frames: self.convolution_modal.all_frames,
                            in_selection_only: self.convolution_modal.in_selection_only
                                && !doc.renderer.selection.is_empty(),
                        };
                        let preview_active = self.convolution_modal.preview;
                        if !preview_active {
                            if self.last_convolution_preview_enabled {
                                doc.project.atlas_rgba = orig_rgba.clone();
                                self.last_convolution_preview_action = None;
                                self.last_convolution_preview_frame = None;
                                self.last_convolution_preview_enabled = false;
                                doc.project.canvas_dirty = true;
                                let _ = doc.renderer.ensure_texture(ctx, &mut doc.project);
                            }
                        } else {
                            let action_changed = self.last_convolution_preview_action.as_ref() != Some(&current_action);
                            let frame_changed = self.last_convolution_preview_frame != Some(doc.project.active_frame);
                            let preview_toggled = !self.last_convolution_preview_enabled;

                            if preview_toggled
                                || frame_changed
                                || (action_changed
                                    && Self::should_run_fx_preview(
                                        ctx,
                                        &mut self.fx_preview_debounce_until,
                                        current_action.all_frames,
                                        doc.project.metadata.frame_count,
                                    ))
                            {
                                doc.project.atlas_rgba = orig_rgba.clone();
                                let sel_pixels = if current_action.in_selection_only {
                                    Some(&doc.renderer.selection.pixels)
                                } else {
                                    None
                                };
                                let frames: Vec<usize> = if current_action.all_frames {
                                    (0..doc.project.metadata.frame_count as usize).collect()
                                } else {
                                    vec![doc.project.active_frame]
                                };
                                for f_idx in frames {
                                    let (ox, oy) = doc.project.metadata.frame_origin(f_idx);
                                    let _ = crate::tools::filters::apply_convolution_matrix(
                                        &mut doc.project.atlas_rgba,
                                        ox,
                                        oy,
                                        fw,
                                        fh,
                                        &current_action.kernel,
                                        current_action.divisor,
                                        current_action.bias,
                                        current_action.preserve_alpha,
                                        sel_pixels,
                                    );
                                }
                                self.last_convolution_preview_action = Some(current_action);
                                self.last_convolution_preview_frame = Some(doc.project.active_frame);
                                self.last_convolution_preview_enabled = true;
                                doc.project.canvas_dirty = true;
                                let _ = doc.renderer.ensure_texture(ctx, &mut doc.project);
                            }
                        }
                    } else if self.pixel_filters_modal.open {
                        let current_key = PixelFiltersPreviewKey::from_modal(
                            &self.pixel_filters_modal,
                            !doc.renderer.selection.is_empty(),
                        );
                        if !self.pixel_filters_modal.preview {
                            if self.last_pixel_filters_preview_enabled {
                                doc.project.atlas_rgba = orig_rgba.clone();
                                self.last_pixel_filters_preview_key = None;
                                self.last_pixel_filters_preview_frame = None;
                                self.last_pixel_filters_preview_enabled = false;
                                doc.project.canvas_dirty = true;
                                let _ = doc.renderer.ensure_texture(ctx, &mut doc.project);
                            }
                        } else {
                            let key_changed =
                                self.last_pixel_filters_preview_key.as_ref() != Some(&current_key);
                            let frame_changed =
                                self.last_pixel_filters_preview_frame != Some(doc.project.active_frame);
                            let preview_toggled = !self.last_pixel_filters_preview_enabled;

                            if preview_toggled
                                || frame_changed
                                || (key_changed
                                    && Self::should_run_fx_preview(
                                        ctx,
                                        &mut self.fx_preview_debounce_until,
                                        current_key.all_frames,
                                        doc.project.metadata.frame_count,
                                    ))
                            {
                                doc.project.atlas_rgba = orig_rgba.clone();
                                let _ = Self::run_pixel_filter_on_project(
                                    &mut doc.project,
                                    &doc.renderer.selection,
                                    &current_key,
                                );
                                self.last_pixel_filters_preview_key = Some(current_key);
                                self.last_pixel_filters_preview_frame =
                                    Some(doc.project.active_frame);
                                self.last_pixel_filters_preview_enabled = true;
                                doc.project.canvas_dirty = true;
                                let _ = doc.renderer.ensure_texture(ctx, &mut doc.project);
                            }
                        }
                    } else if self.remap_palette_modal.open {
                        let current_action = RemapPaletteAction {
                            dither: self.remap_palette_modal.dither,
                            dither_strength: self.remap_palette_modal.dither_strength,
                            all_frames: self.remap_palette_modal.all_frames,
                            in_selection_only: self.remap_palette_modal.in_selection_only
                                && !doc.renderer.selection.is_empty(),
                        };
                        if !self.remap_palette_modal.preview {
                            if self.last_remap_palette_preview_enabled {
                                doc.project.atlas_rgba = orig_rgba.clone();
                                self.last_remap_palette_preview_action = None;
                                self.last_remap_palette_preview_frame = None;
                                self.last_remap_palette_preview_enabled = false;
                                doc.project.canvas_dirty = true;
                                let _ = doc.renderer.ensure_texture(ctx, &mut doc.project);
                            }
                        } else {
                            let action_changed = self.last_remap_palette_preview_action != Some(current_action);
                            let frame_changed = self.last_remap_palette_preview_frame != Some(doc.project.active_frame);
                            let preview_toggled = !self.last_remap_palette_preview_enabled;

                            if preview_toggled
                                || frame_changed
                                || (action_changed
                                    && Self::should_run_fx_preview(
                                        ctx,
                                        &mut self.fx_preview_debounce_until,
                                        current_action.all_frames,
                                        doc.project.metadata.frame_count,
                                    ))
                            {
                                doc.project.atlas_rgba = orig_rgba.clone();
                                let sel_pixels = if current_action.in_selection_only {
                                    Some(&doc.renderer.selection.pixels)
                                } else {
                                    None
                                };
                                let frames: Vec<usize> = if current_action.all_frames {
                                    (0..doc.project.metadata.frame_count as usize).collect()
                                } else {
                                    vec![doc.project.active_frame]
                                };
                                let palette = doc.project.metadata.palette.colors.clone();
                                if !palette.is_empty() {
                                    let mut matcher = PaletteColorMatcher::new(&palette);
                                    for f_idx in frames {
                                        let (ox, oy) = doc.project.metadata.frame_origin(f_idx);
                                        let _ = remap_pixels_to_palette_with_matcher(
                                            &mut doc.project.atlas_rgba,
                                            ox,
                                            oy,
                                            fw,
                                            fh,
                                            &mut matcher,
                                            current_action.dither,
                                            current_action.dither_strength,
                                            sel_pixels,
                                        );
                                    }
                                }
                                self.last_remap_palette_preview_action = Some(current_action);
                                self.last_remap_palette_preview_frame = Some(doc.project.active_frame);
                                self.last_remap_palette_preview_enabled = true;
                                doc.project.canvas_dirty = true;
                                let _ = doc.renderer.ensure_texture(ctx, &mut doc.project);
                            }
                        }
                    } else if self.rotate_modal.open {
                        let current_action = RotateAction {
                            angle_deg: self.rotate_modal.angle_deg,
                            algorithm: self.rotate_modal.algorithm,
                            all_frames: self.rotate_modal.all_frames,
                            in_selection_only: self.rotate_modal.in_selection_only
                                && !doc.renderer.selection.is_empty(),
                        };
                        let preview_active = self.rotate_modal.preview && self.rotate_modal.angle_deg.abs() > 0.001;
                        if !preview_active {
                            if self.last_rotate_preview_enabled {
                                doc.project.atlas_rgba = orig_rgba.clone();
                                if let Some((_, ref orig_sel)) = self.modal_selection_preview_backup {
                                    doc.renderer.selection = orig_sel.clone();
                                }
                                self.last_rotate_preview_action = None;
                                self.last_rotate_preview_frame = None;
                                self.last_rotate_preview_enabled = false;
                                doc.project.canvas_dirty = true;
                                let _ = doc.renderer.ensure_texture(ctx, &mut doc.project);
                            }
                        } else {
                            let action_changed = self.last_rotate_preview_action != Some(current_action);
                            let frame_changed = self.last_rotate_preview_frame != Some(doc.project.active_frame);
                            let preview_toggled = !self.last_rotate_preview_enabled;

                            if preview_toggled
                                || frame_changed
                                || (action_changed
                                    && Self::should_run_fx_preview(
                                        ctx,
                                        &mut self.fx_preview_debounce_until,
                                        current_action.all_frames,
                                        doc.project.metadata.frame_count,
                                    ))
                            {
                                doc.project.atlas_rgba = orig_rgba.clone();
                                if let Some((_, ref orig_sel)) = self.modal_selection_preview_backup {
                                    doc.renderer.selection = orig_sel.clone();
                                }
                                let frames: Vec<usize> = if current_action.all_frames {
                                    (0..doc.project.metadata.frame_count as usize).collect()
                                } else {
                                    vec![doc.project.active_frame]
                                };
                                if !doc.renderer.selection.is_empty() && current_action.in_selection_only {
                                    let mut last_new = None;
                                    for f_idx in frames {
                                        let (ox, oy) = doc.project.metadata.frame_origin(f_idx);
                                        let np = crate::tools::transforms::rotate_selection_arbitrary(
                                            &mut doc.project.atlas_rgba,
                                            ox,
                                            oy,
                                            fw,
                                            fh,
                                            current_action.angle_deg,
                                            current_action.algorithm,
                                            &doc.renderer.selection.pixels,
                                        );
                                        last_new = Some(np);
                                    }
                                    if let Some(np) = last_new {
                                        doc.renderer.selection.set_pixels(np);
                                    }
                                } else {
                                    for f_idx in frames {
                                        let (ox, oy) = doc.project.metadata.frame_origin(f_idx);
                                        crate::tools::transforms::rotate_region_arbitrary(
                                            &mut doc.project.atlas_rgba,
                                            ox,
                                            oy,
                                            fw,
                                            fh,
                                            current_action.angle_deg,
                                            current_action.algorithm,
                                        );
                                    }
                                }
                                self.last_rotate_preview_action = Some(current_action);
                                self.last_rotate_preview_frame = Some(doc.project.active_frame);
                                self.last_rotate_preview_enabled = true;
                                doc.project.canvas_dirty = true;
                                let _ = doc.renderer.ensure_texture(ctx, &mut doc.project);
                            }
                        }
                    } else if self.bake_sketch_modal.open {
                        if !self.bake_sketch_modal.preview {
                            if self.last_bake_sketch_preview_settings.is_some() {
                                doc.project.atlas_rgba = orig_rgba.clone();
                                self.last_bake_sketch_preview_settings = None;
                                self.last_bake_sketch_preview_frame = None;
                                doc.project.canvas_dirty = true;
                                let _ = doc.renderer.ensure_texture(ctx, &mut doc.project);
                            }
                        } else {
                            let settings_changed = self.last_bake_sketch_preview_settings.as_ref()
                                != Some(&self.bake_sketch_modal.settings);
                            let frame_changed = self.last_bake_sketch_preview_frame != Some(doc.project.active_frame);

                            if settings_changed || frame_changed {
                                doc.project.atlas_rgba = orig_rgba.clone();
                                let sel = doc.renderer.selection.clone();
                                doc.project.bake_sketch_advanced(
                                    doc.project.active_frame,
                                    &self.bake_sketch_modal.settings,
                                    &sel,
                                );
                                self.last_bake_sketch_preview_settings = Some(self.bake_sketch_modal.settings.clone());
                                self.last_bake_sketch_preview_frame = Some(doc.project.active_frame);
                                doc.project.canvas_dirty = true;
                                let _ = doc.renderer.ensure_texture(ctx, &mut doc.project);
                            }
                        }
                    } else if self.offset_wrap_modal.open {
                        let current_action = (
                            self.offset_wrap_modal.dx,
                            self.offset_wrap_modal.dy,
                            self.offset_wrap_modal.all_frames,
                        );
                        let preview_active = self.offset_wrap_modal.preview
                            && (self.offset_wrap_modal.dx != 0 || self.offset_wrap_modal.dy != 0);
                        if !preview_active {
                            if self.last_offset_wrap_preview_enabled {
                                doc.project.atlas_rgba = orig_rgba.clone();
                                self.last_offset_wrap_preview = None;
                                self.last_offset_wrap_preview_frame = None;
                                self.last_offset_wrap_preview_enabled = false;
                                doc.project.canvas_dirty = true;
                                let _ = doc.renderer.ensure_texture(ctx, &mut doc.project);
                            }
                        } else {
                            let action_changed = self.last_offset_wrap_preview != Some(current_action);
                            let frame_changed = self.last_offset_wrap_preview_frame != Some(doc.project.active_frame);
                            let preview_toggled = !self.last_offset_wrap_preview_enabled;

                            if preview_toggled
                                || frame_changed
                                || (action_changed
                                    && Self::should_run_fx_preview(
                                        ctx,
                                        &mut self.fx_preview_debounce_until,
                                        current_action.2,
                                        doc.project.metadata.frame_count,
                                    ))
                            {
                                doc.project.atlas_rgba = orig_rgba.clone();
                                let frames: Vec<usize> = if current_action.2 {
                                    (0..doc.project.metadata.frame_count as usize).collect()
                                } else {
                                    vec![doc.project.active_frame]
                                };
                                for f_idx in frames {
                                    let (ox, oy) = doc.project.metadata.frame_origin(f_idx);
                                    nudge_region(
                                        &mut doc.project.atlas_rgba,
                                        ox,
                                        oy,
                                        fw,
                                        fh,
                                        current_action.0,
                                        current_action.1,
                                        true,
                                    );
                                }
                                self.last_offset_wrap_preview = Some(current_action);
                                self.last_offset_wrap_preview_frame = Some(doc.project.active_frame);
                                self.last_offset_wrap_preview_enabled = true;
                                doc.project.canvas_dirty = true;
                                let _ = doc.renderer.ensure_texture(ctx, &mut doc.project);
                            }
                        }
                    }
                    }
                }
            }
        } else if self.modal_preview_backup.is_some() {
            self.restore_modal_preview_backup(Some(ctx));
            if !self.modify_selection_modal.open {
                self.restore_modal_selection_preview_backup();
            }
        }

        let active_bg = self
            .documents
            .get(self.active_doc_idx)
            .map(|d| (d.viewport.background_mode, d.viewport.custom_bg_color))
            .unwrap_or((BackgroundMode::DarkCheckerboard, [40, 40, 48, 255]));
        if let Some(sliced_proj) = self.slicer_modal.show(ctx, &self.i18n, active_bg) {
            self.open_project_doc(sliced_proj);
            self.status_key = "app.status.project_loaded";
        }

        if let Some(recovery_action) =
            show_recovery_modal(ctx, &self.i18n, self.autosave.recovery_candidate.is_some())
        {
            match recovery_action {
                RecoveryAction::Restore => {
                    if let Some(mut recovered) = self.autosave.recovery_candidate.take() {
                        recovered.file_path = None;
                        recovered.has_unsaved_changes = true;
                        self.open_project_doc(recovered);
                        self.status_key = "app.status.autosave_restored";
                    }
                }
                RecoveryAction::Discard => {
                    self.autosave.recovery_candidate = None;
                    if self.documents.iter().all(|d| !d.project.has_unsaved_changes) {
                        AutosaveService::clear_recovery(frame.storage_mut());
                    }
                }
            }
        }

        if let Some(confirmed_del_idx) =
            show_confirm_delete_frame_modal(ctx, &self.i18n, &mut self.pending_delete_frame)
        {
            if let Some(doc_idx) = self.pending_delete_doc_id.and_then(|id| self.doc_index_by_id(id)) {
                if let Some(doc) = self.documents.get_mut(doc_idx) {
                    let snap = doc.current_snapshot();
                    if doc.project.delete_frame_at(confirmed_del_idx) {
                        doc.project.has_unsaved_changes = true;
                        doc.history.push(snap);
                    }
                }
            }
        }

        if let Some(confirmed_del_idx) =
            show_confirm_delete_layer_modal(ctx, &self.i18n, &mut self.pending_delete_layer)
        {
            if let Some(doc_idx) = self.pending_delete_doc_id.and_then(|id| self.doc_index_by_id(id)) {
                if let Some(doc) = self.documents.get_mut(doc_idx) {
                    doc.project.sync_active_layer();
                    let snap = doc.current_snapshot();
                    if doc.project.delete_layer(confirmed_del_idx) {
                        doc.history.push(snap);
                        doc.project.has_unsaved_changes = true;
                        doc.project.canvas_dirty = true;
                    }
                }
            }
        }

        if let Some(confirmed_del_idx) =
            show_confirm_delete_skin_modal(ctx, &self.i18n, &mut self.pending_delete_skin)
        {
            if let Some(doc_idx) = self.pending_delete_doc_id.and_then(|id| self.doc_index_by_id(id)) {
                if let Some(doc) = self.documents.get_mut(doc_idx) {
                    if doc.project.metadata.palette.swaps.len() > 1
                        && confirmed_del_idx < doc.project.metadata.palette.swaps.len()
                    {
                        let snap = doc.current_snapshot();
                        let old_colors = doc.project.metadata.palette.colors.clone();
                        doc.project.metadata.palette.swaps.remove(confirmed_del_idx);
                        let next_active = doc
                            .project
                            .metadata
                            .palette
                            .active_swap_index
                            .min(doc.project.metadata.palette.swaps.len() - 1);
                        doc.project.metadata.palette.active_swap_index = next_active;
                        if let Some(target_swap) =
                            doc.project.metadata.palette.swaps.get(next_active)
                        {
                            let new_colors = target_swap.colors.clone();
                            doc.project
                                .apply_palette_swap_all_layers(&old_colors, &new_colors);
                            doc.project.metadata.palette.colors = new_colors;
                        }
                        doc.history.push(snap);
                        doc.project.has_unsaved_changes = true;
                        self.status_key = "app.status.skin_deleted";
                    }
                }
            }
        }

        if let Some(slot_idx) = show_confirm_delete_palette_slot_modal(
            ctx,
            &self.i18n,
            &mut self.pending_delete_palette_slot,
        ) {
            if let Some(doc_idx) = self.pending_delete_doc_id.and_then(|id| self.doc_index_by_id(id)) {
                if let Some(doc) = self.documents.get_mut(doc_idx) {
                    if doc.project.metadata.palette.colors.len() > 1
                        && slot_idx < doc.project.metadata.palette.colors.len()
                    {
                        let snap = doc.current_snapshot();
                        doc.project.metadata.palette.colors.remove(slot_idx);
                        for swap in &mut doc.project.metadata.palette.swaps {
                            if slot_idx < swap.colors.len() {
                                swap.colors.remove(slot_idx);
                            }
                        }
                        doc.project.has_unsaved_changes = true;
                        doc.history.push(snap);
                    }
                }
            }
        }

        if let Some(pt_idx) = show_confirm_delete_pivot_point_modal(
            ctx,
            &self.i18n,
            &mut self.pending_delete_pivot_point,
        ) {
            if let Some(doc_idx) = self.pending_delete_doc_id.and_then(|id| self.doc_index_by_id(id)) {
                if let Some(doc) = self.documents.get_mut(doc_idx) {
                    if pt_idx < doc.project.metadata.pivot.action_points.len() {
                        let snap = doc.current_snapshot();
                        doc.project.remove_action_point(pt_idx);
                        if doc.preview.active_pivot_target == Some(pt_idx) {
                            doc.preview.active_pivot_target = None;
                        } else if let Some(cur) = doc.preview.active_pivot_target {
                            if cur > pt_idx {
                                doc.preview.active_pivot_target = Some(cur - 1);
                            }
                        }
                        doc.project.has_unsaved_changes = true;
                        doc.history.push(snap);
                    }
                }
            }
        }

        if let Some(t_idx) = show_confirm_delete_tag_modal(
            ctx,
            &self.i18n,
            &mut self.pending_delete_tag,
        ) {
            if let Some(doc_idx) = self.pending_delete_doc_id.and_then(|id| self.doc_index_by_id(id)) {
                if let Some(doc) = self.documents.get_mut(doc_idx) {
                    if t_idx < doc.project.metadata.tags.len() {
                        let snap = doc.current_snapshot();
                        doc.project.metadata.tags.remove(t_idx);
                        if doc.preview.active_tag_index == Some(t_idx) {
                            doc.preview.active_tag_index = None;
                        } else if let Some(cur) = doc.preview.active_tag_index {
                            if cur > t_idx {
                                doc.preview.active_tag_index = Some(cur - 1);
                            }
                        }
                        doc.project.has_unsaved_changes = true;
                        doc.history.push(snap);
                    }
                }
            }
        }

        if self.pending_delete_frame.is_none()
            && self.pending_delete_layer.is_none()
            && self.pending_delete_skin.is_none()
            && self.pending_delete_palette_slot.is_none()
            && self.pending_delete_pivot_point.is_none()
            && self.pending_delete_tag.is_none()
        {
            self.pending_delete_doc_id = None;
        }

        if let Some(path) = show_confirm_delete_recent_modal(
            ctx,
            &self.i18n,
            &mut self.pending_delete_recent,
        ) {
            self.settings.remove_recent(&path);
        }

        let pending_idx = self.pending_close_doc_idx;
        if let Some(idx) = pending_idx {
            let doc_name = self
                .documents
                .get(idx)
                .map(|d| d.project.metadata.project_name.clone())
                .unwrap_or_else(|| "project".to_string());

            if let Some(action) = show_confirm_close_doc_modal(
                ctx,
                &self.i18n,
                &doc_name,
                &mut self.pending_close_doc_idx,
            ) {
                match action {
                    ConfirmCloseDocAction::SaveAndClose => {
                        if let Some(doc) = self.documents.get(idx) {
                            let was_closing_app = matches!(
                                self.pending_after_save,
                                Some(PendingAfterSave::CloseApp | PendingAfterSave::CloseDocThenApp(_))
                            );
                            self.pending_after_save = Some(if was_closing_app {
                                PendingAfterSave::CloseDocThenApp(doc.id)
                            } else {
                                PendingAfterSave::CloseDoc(doc.id)
                            });
                            let should_force_dialog = doc.project.file_path.is_none();
                            self.io.trigger_save(
                                doc.id,
                                &doc.project,
                                should_force_dialog,
                                ctx.clone(),
                            );
                        }
                    }
                    ConfirmCloseDocAction::DiscardAndClose => {
                        self.close_doc_now(idx);
                        if self.pending_after_save == Some(PendingAfterSave::CloseApp) {
                            if let Some(next_dirty) = self
                                .documents
                                .iter()
                                .position(|d| d.project.has_unsaved_changes)
                            {
                                self.active_doc_idx = next_dirty;
                                self.pending_close_doc_idx = Some(next_dirty);
                            } else {
                                self.confirmed_exit = true;
                                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                            }
                        }
                    }
                    ConfirmCloseDocAction::Cancel => {
                        self.pending_after_save = None;
                        self.confirmed_exit = false;
                    }
                }
            }
        }

        if show_confirm_exit_app_modal(ctx, &self.i18n, &mut self.show_confirm_exit_modal) {
            self.confirmed_exit = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }

        show_about_modal(ctx, &self.i18n, &mut self.show_about_modal);
        show_hotkeys_modal(ctx, &mut self.show_hotkeys_modal, &self.i18n, &self.settings);
        if self
            .configure_hotkeys_modal
            .show(ctx, &self.i18n, &mut self.settings)
        {
            let _ = self.settings.save();
        }

        let recent_id = egui::Id::unique("onianvil_recent_colors");
        let ctx_recents: Option<Vec<[u8; 4]>> = ctx.data(|d| d.get_temp(recent_id));
        if let Some(recents) = ctx_recents {
            if recents != self.settings.recent_colors {
                self.settings.recent_colors = recents;
                let _ = self.settings.save();
            }
        } else {
            ctx.data_mut(|d| d.insert_temp(recent_id, self.settings.recent_colors.clone()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::metadata::ProjectMetadata;
    use crate::model::project::Project;

    #[test]
    fn test_pixel_clipboard_copy_and_paste() {
        let meta = ProjectMetadata::new_config("test_clip".to_string(), 8, 8, 1, 1, None);
        let mut proj = Project::new(meta);
        proj.atlas_rgba.put_pixel(0, 0, Rgba([255, 0, 0, 255]));
        proj.atlas_rgba.put_pixel(1, 0, Rgba([0, 255, 0, 255]));

        let mut app = OniAnvilApp {
            i18n: I18n::new(crate::i18n::Language::English),
            clipboard: None,
            documents: vec![crate::model::document::ProjectDocument::new(proj)],
            active_doc_idx: 0,
            pending_close_doc_idx: None,
            settings: AppSettings::default(),
            tools: ToolSettings::default(),
            io: IoManager::new(),
            autosave: AutosaveService::default(),
            update_checker: crate::io::updater::UpdateChecker::default(),
            wizard: NewProjectWizardState::default(),
            regrid_modal: ReGridModalState::default(),
            inbetween_modal: InbetweenModalState::default(),
            resize9_modal: Resize9GridModalState::default(),
            slicer_modal: SheetSlicerModalState::default(),
            export_png_modal: ExportScaledPngModalState::default(),
            export_gif_modal: ExportGifModalState::default(),
            export_webm_modal: ExportWebmModalState::default(),
            replace_color_modal: ReplaceColorModalState::default(),
            color_adjust_modal: ColorAdjustModalState::default(),
            modify_selection_modal: ModifySelectionModalState::default(),
            outline_fx_modal: OutlineFxModalState::default(),
            convolution_modal: ConvolutionModalState::default(),
            pixel_filters_modal: PixelFiltersModalState::default(),
            remap_palette_modal: RemapPaletteModalState::default(),
            extract_palette_modal: ExtractPaletteModalState::default(),
            bake_sketch_modal: BakeSketchModalState::default(),
            last_bake_sketch_preview_settings: None,
            last_bake_sketch_preview_frame: None,
            last_remap_palette_preview_action: None,
            last_remap_palette_preview_frame: None,
            last_remap_palette_preview_enabled: false,
            last_replace_color_preview_action: None,
            last_replace_color_preview_frame: None,
            last_replace_color_preview_enabled: false,
            last_color_adjust_preview_action: None,
            last_color_adjust_preview_frame: None,
            last_color_adjust_preview_enabled: false,
            last_outline_fx_preview_action: None,
            last_outline_fx_preview_frame: None,
            last_outline_fx_preview_enabled: false,
            last_convolution_preview_action: None,
            last_convolution_preview_frame: None,
            last_convolution_preview_enabled: false,
            last_pixel_filters_preview_key: None,
            last_pixel_filters_preview_frame: None,
            last_pixel_filters_preview_enabled: false,
            last_rotate_preview_action: None,
            last_rotate_preview_frame: None,
            last_rotate_preview_enabled: false,
            last_offset_wrap_preview: None,
            last_offset_wrap_preview_frame: None,
            last_offset_wrap_preview_enabled: false,
            fx_preview_debounce_until: None,
            last_modify_selection_preview: None,
            rotate_modal: RotateModalState::default(),
            pack_atlas_modal: ExportPackedAtlasModalState::default(),
            batch_export_modal: BatchExportModalState::default(),
            command_palette: CommandPaletteState::default(),
            history_modal: VisualHistoryModalState::default(),
            offset_wrap_modal: OffsetWrapModalState::default(),
            fullscreen_preview_modal: FullscreenPreviewModalState::default(),
            proc_anim_modal: ProcAnimModalState::default(),
            slash_arc_modal: SlashArcModalState::default(),
            fire_gen_modal: FireGenModalState::default(),
            cloth_gen_modal: ClothGenModalState::default(),
            light25d_modal: Light25dModalState::default(),
            particle_gen_modal: ParticleGenModalState::default(),
            styled_text_modal: StyledTextModalState::default(),
            tilemap_modal: TilemapModalState::default(),
            mcp_modal: McpModalState::default(),
            mcp_server: None,
            nine_slice_modal: NineSliceModalState::default(),
            modal_preview_backup: None,
            modal_selection_preview_backup: None,
            pending_after_save: None,
            pending_delete_doc_id: None,
            pending_delete_frame: None,
            pending_delete_layer: None,
            pending_delete_skin: None,
            pending_delete_palette_slot: None,
            pending_delete_pivot_point: None,
            pending_delete_tag: None,
            pending_delete_recent: None,
            show_left_dock: true,
            show_right_dock: true,
            show_bottom_dock: true,
            focus_saved_docks: None,
            show_about_modal: false,
            show_hotkeys_modal: false,
            configure_hotkeys_modal: ConfigureHotkeysModalState::default(),
            show_confirm_exit_modal: false,
            confirmed_exit: false,
            app_theme: crate::theme::AppTheme::StudioDark,
            status_key: "app.status.ready",
            logo_texture: None,
            last_window_title: String::new(),
            enforced_min_window_size: false,
            clear_focus_next_frame: false,
        };

        // Copy entire frame (since no selection)
        app.copy_selection(None);
        assert!(app.clipboard.is_some());
        let clip = app.clipboard.as_ref().unwrap();
        assert_eq!(clip.pixels.len(), 2);

        // Clear atlas
        let doc = &mut app.documents[0];
        doc.project.atlas_rgba.put_pixel(0, 0, Rgba([0, 0, 0, 0]));
        doc.project.atlas_rgba.put_pixel(1, 0, Rgba([0, 0, 0, 0]));

        // Paste clipboard back
        app.paste_clipboard(None);
        let doc = &app.documents[0];
        assert_eq!(*doc.project.atlas_rgba.get_pixel(0, 0), Rgba([255, 0, 0, 255]));
        assert_eq!(*doc.project.atlas_rgba.get_pixel(1, 0), Rgba([0, 255, 0, 255]));
        assert!(doc.renderer.selection.contains(0, 0));
        assert!(doc.renderer.selection.contains(1, 0));
    }

    #[test]
    fn test_cross_frame_copy_and_paste() {
        let meta = ProjectMetadata::new_config("test_cross_frame".to_string(), 16, 16, 2, 2, None);
        let mut proj = Project::new(meta);
        let (ox0, oy0) = proj.metadata.frame_origin(0);
        let (ox1, oy1) = proj.metadata.frame_origin(1);
        proj.atlas_rgba.put_pixel(ox0 + 3, oy0 + 4, Rgba([120, 200, 50, 255]));
        proj.atlas_rgba.put_pixel(ox0 + 7, oy0 + 8, Rgba([200, 50, 120, 255]));

        let mut app = OniAnvilApp {
            i18n: I18n::new(crate::i18n::Language::English),
            clipboard: None,
            documents: vec![crate::model::document::ProjectDocument::new(proj)],
            active_doc_idx: 0,
            pending_close_doc_idx: None,
            settings: AppSettings::default(),
            tools: ToolSettings::default(),
            io: IoManager::new(),
            autosave: AutosaveService::default(),
            update_checker: crate::io::updater::UpdateChecker::default(),
            wizard: NewProjectWizardState::default(),
            regrid_modal: ReGridModalState::default(),
            inbetween_modal: InbetweenModalState::default(),
            resize9_modal: Resize9GridModalState::default(),
            slicer_modal: SheetSlicerModalState::default(),
            export_png_modal: ExportScaledPngModalState::default(),
            export_gif_modal: ExportGifModalState::default(),
            export_webm_modal: ExportWebmModalState::default(),
            replace_color_modal: ReplaceColorModalState::default(),
            color_adjust_modal: ColorAdjustModalState::default(),
            modify_selection_modal: ModifySelectionModalState::default(),
            outline_fx_modal: OutlineFxModalState::default(),
            convolution_modal: ConvolutionModalState::default(),
            pixel_filters_modal: PixelFiltersModalState::default(),
            remap_palette_modal: RemapPaletteModalState::default(),
            extract_palette_modal: ExtractPaletteModalState::default(),
            bake_sketch_modal: BakeSketchModalState::default(),
            last_bake_sketch_preview_settings: None,
            last_bake_sketch_preview_frame: None,
            last_remap_palette_preview_action: None,
            last_remap_palette_preview_frame: None,
            last_remap_palette_preview_enabled: false,
            last_replace_color_preview_action: None,
            last_replace_color_preview_frame: None,
            last_replace_color_preview_enabled: false,
            last_color_adjust_preview_action: None,
            last_color_adjust_preview_frame: None,
            last_color_adjust_preview_enabled: false,
            last_outline_fx_preview_action: None,
            last_outline_fx_preview_frame: None,
            last_outline_fx_preview_enabled: false,
            last_convolution_preview_action: None,
            last_convolution_preview_frame: None,
            last_convolution_preview_enabled: false,
            last_pixel_filters_preview_key: None,
            last_pixel_filters_preview_frame: None,
            last_pixel_filters_preview_enabled: false,
            last_rotate_preview_action: None,
            last_rotate_preview_frame: None,
            last_rotate_preview_enabled: false,
            last_offset_wrap_preview: None,
            last_offset_wrap_preview_frame: None,
            last_offset_wrap_preview_enabled: false,
            fx_preview_debounce_until: None,
            last_modify_selection_preview: None,
            rotate_modal: RotateModalState::default(),
            pack_atlas_modal: ExportPackedAtlasModalState::default(),
            batch_export_modal: BatchExportModalState::default(),
            command_palette: CommandPaletteState::default(),
            history_modal: VisualHistoryModalState::default(),
            offset_wrap_modal: OffsetWrapModalState::default(),
            fullscreen_preview_modal: FullscreenPreviewModalState::default(),
            proc_anim_modal: ProcAnimModalState::default(),
            slash_arc_modal: SlashArcModalState::default(),
            fire_gen_modal: FireGenModalState::default(),
            cloth_gen_modal: ClothGenModalState::default(),
            light25d_modal: Light25dModalState::default(),
            particle_gen_modal: ParticleGenModalState::default(),
            styled_text_modal: StyledTextModalState::default(),
            tilemap_modal: TilemapModalState::default(),
            mcp_modal: McpModalState::default(),
            mcp_server: None,
            nine_slice_modal: NineSliceModalState::default(),
            modal_preview_backup: None,
            modal_selection_preview_backup: None,
            pending_after_save: None,
            pending_delete_doc_id: None,
            pending_delete_frame: None,
            pending_delete_layer: None,
            pending_delete_skin: None,
            pending_delete_palette_slot: None,
            pending_delete_pivot_point: None,
            pending_delete_tag: None,
            pending_delete_recent: None,
            show_left_dock: true,
            show_right_dock: true,
            show_bottom_dock: true,
            focus_saved_docks: None,
            show_about_modal: false,
            show_hotkeys_modal: false,
            configure_hotkeys_modal: ConfigureHotkeysModalState::default(),
            show_confirm_exit_modal: false,
            confirmed_exit: false,
            app_theme: crate::theme::AppTheme::StudioDark,
            status_key: "app.status.ready",
            logo_texture: None,
            last_window_title: String::new(),
            enforced_min_window_size: false,
            clear_focus_next_frame: false,
        };

        // Frame 0 is active
        assert_eq!(app.documents[0].project.active_frame, 0);

        // 1. Copy entire frame 0 (no selection active)
        app.copy_selection(None);
        assert!(app.clipboard.is_some());
        assert_eq!(app.clipboard.as_ref().unwrap().pixels.len(), 2);

        // 2. Switch to Frame 1
        app.documents[0].project.active_frame = 1;
        assert_eq!(*app.documents[0].project.atlas_rgba.get_pixel(ox1 + 3, oy1 + 4), Rgba([0, 0, 0, 0]));
        assert_eq!(*app.documents[0].project.atlas_rgba.get_pixel(ox1 + 7, oy1 + 8), Rgba([0, 0, 0, 0]));

        // 3. Paste onto Frame 1
        app.paste_clipboard(None);
        let doc = &app.documents[0];
        assert_eq!(*doc.project.atlas_rgba.get_pixel(ox1 + 3, oy1 + 4), Rgba([120, 200, 50, 255]));
        assert_eq!(*doc.project.atlas_rgba.get_pixel(ox1 + 7, oy1 + 8), Rgba([200, 50, 120, 255]));
        assert!(doc.renderer.selection.contains(3, 4));
        assert!(doc.renderer.selection.contains(7, 8));
        assert_eq!(doc.project.metadata.layers[0].layer_rgba.as_ref().unwrap().get_pixel(ox1 + 3, oy1 + 4), &Rgba([120, 200, 50, 255]));

        // 4. Test serialization round-trip via CLIPBOARD_PREFIX
        let payload = format!("{}{}", CLIPBOARD_PREFIX, serde_json::to_string(&app.clipboard.as_ref().unwrap().pixels).unwrap());
        let rest = payload.strip_prefix(CLIPBOARD_PREFIX).unwrap();
        let deserialized: Vec<((i32, i32), [u8; 4])> = serde_json::from_str(rest).unwrap();
        assert_eq!(deserialized.len(), 2);
    }

    #[test]
    fn test_create_custom_brush_from_selection_and_stamp() {
        let meta = ProjectMetadata::new_config("test_brush".to_string(), 16, 16, 1, 1, None);
        let mut proj = Project::new(meta);
        proj.atlas_rgba.put_pixel(2, 2, Rgba([100, 150, 200, 255]));
        proj.atlas_rgba.put_pixel(3, 2, Rgba([110, 160, 210, 255]));

        let mut app = OniAnvilApp {
            i18n: I18n::new(crate::i18n::Language::English),
            clipboard: None,
            documents: vec![crate::model::document::ProjectDocument::new(proj)],
            active_doc_idx: 0,
            pending_close_doc_idx: None,
            settings: AppSettings::default(),
            tools: ToolSettings::default(),
            io: IoManager::new(),
            autosave: AutosaveService::default(),
            update_checker: crate::io::updater::UpdateChecker::default(),
            wizard: NewProjectWizardState::default(),
            regrid_modal: ReGridModalState::default(),
            inbetween_modal: InbetweenModalState::default(),
            resize9_modal: Resize9GridModalState::default(),
            slicer_modal: SheetSlicerModalState::default(),
            export_png_modal: ExportScaledPngModalState::default(),
            export_gif_modal: ExportGifModalState::default(),
            export_webm_modal: ExportWebmModalState::default(),
            replace_color_modal: ReplaceColorModalState::default(),
            color_adjust_modal: ColorAdjustModalState::default(),
            modify_selection_modal: ModifySelectionModalState::default(),
            outline_fx_modal: OutlineFxModalState::default(),
            convolution_modal: ConvolutionModalState::default(),
            pixel_filters_modal: PixelFiltersModalState::default(),
            remap_palette_modal: RemapPaletteModalState::default(),
            extract_palette_modal: ExtractPaletteModalState::default(),
            bake_sketch_modal: BakeSketchModalState::default(),
            last_bake_sketch_preview_settings: None,
            last_bake_sketch_preview_frame: None,
            last_remap_palette_preview_action: None,
            last_remap_palette_preview_frame: None,
            last_remap_palette_preview_enabled: false,
            last_replace_color_preview_action: None,
            last_replace_color_preview_frame: None,
            last_replace_color_preview_enabled: false,
            last_color_adjust_preview_action: None,
            last_color_adjust_preview_frame: None,
            last_color_adjust_preview_enabled: false,
            last_outline_fx_preview_action: None,
            last_outline_fx_preview_frame: None,
            last_outline_fx_preview_enabled: false,
            last_convolution_preview_action: None,
            last_convolution_preview_frame: None,
            last_convolution_preview_enabled: false,
            last_pixel_filters_preview_key: None,
            last_pixel_filters_preview_frame: None,
            last_pixel_filters_preview_enabled: false,
            last_rotate_preview_action: None,
            last_rotate_preview_frame: None,
            last_rotate_preview_enabled: false,
            last_offset_wrap_preview: None,
            last_offset_wrap_preview_frame: None,
            last_offset_wrap_preview_enabled: false,
            fx_preview_debounce_until: None,
            last_modify_selection_preview: None,
            rotate_modal: RotateModalState::default(),
            pack_atlas_modal: ExportPackedAtlasModalState::default(),
            batch_export_modal: BatchExportModalState::default(),
            command_palette: CommandPaletteState::default(),
            history_modal: VisualHistoryModalState::default(),
            offset_wrap_modal: OffsetWrapModalState::default(),
            fullscreen_preview_modal: FullscreenPreviewModalState::default(),
            proc_anim_modal: ProcAnimModalState::default(),
            slash_arc_modal: SlashArcModalState::default(),
            fire_gen_modal: FireGenModalState::default(),
            cloth_gen_modal: ClothGenModalState::default(),
            light25d_modal: Light25dModalState::default(),
            particle_gen_modal: ParticleGenModalState::default(),
            styled_text_modal: StyledTextModalState::default(),
            tilemap_modal: TilemapModalState::default(),
            mcp_modal: McpModalState::default(),
            mcp_server: None,
            nine_slice_modal: NineSliceModalState::default(),
            modal_preview_backup: None,
            modal_selection_preview_backup: None,
            pending_after_save: None,
            pending_delete_doc_id: None,
            pending_delete_frame: None,
            pending_delete_layer: None,
            pending_delete_skin: None,
            pending_delete_palette_slot: None,
            pending_delete_pivot_point: None,
            pending_delete_tag: None,
            pending_delete_recent: None,
            show_left_dock: true,
            show_right_dock: true,
            show_bottom_dock: true,
            focus_saved_docks: None,
            show_about_modal: false,
            show_hotkeys_modal: false,
            configure_hotkeys_modal: ConfigureHotkeysModalState::default(),
            show_confirm_exit_modal: false,
            confirmed_exit: false,
            app_theme: crate::theme::AppTheme::StudioDark,
            status_key: "app.status.ready",
            logo_texture: None,
            last_window_title: String::new(),
            enforced_min_window_size: false,
            clear_focus_next_frame: false,
        };

        // Select the two pixels at (2, 2) and (3, 2)
        {
            let doc = &mut app.documents[0];
            doc.renderer.selection.pixels.insert((2, 2));
            doc.renderer.selection.pixels.insert((3, 2));
        }

        app.create_custom_brush_from_selection();

        assert!(app.tools.custom_brush.is_some());
        let cb = app.tools.custom_brush.as_ref().unwrap();
        assert_eq!(cb.width, 2);
        assert_eq!(cb.height, 1);
        assert_eq!(cb.pixels.len(), 2);
        assert_eq!(app.tools.active_tool, ToolKind::Pencil);
        assert!(app.documents[0].renderer.selection.is_empty());
    }

    #[test]
    fn test_io_events_route_by_doc_id_even_after_tab_switch() {
        let proj0 = Project::new(ProjectMetadata::new_config("doc0".to_string(), 8, 8, 1, 1, None));
        let proj1 = Project::new(ProjectMetadata::new_config("doc1".to_string(), 8, 8, 1, 1, None));
        let doc0 = crate::model::document::ProjectDocument::new(proj0);
        let doc1 = crate::model::document::ProjectDocument::new(proj1);
        let doc1_id = doc1.id;

        let mut app = OniAnvilApp {
            i18n: I18n::new(crate::i18n::Language::English),
            clipboard: None,
            documents: vec![doc0, doc1],
            active_doc_idx: 0, // Active tab switched away from doc1
            pending_close_doc_idx: None,
            settings: AppSettings::default(),
            tools: ToolSettings::default(),
            io: IoManager::new(),
            autosave: AutosaveService::default(),
            update_checker: crate::io::updater::UpdateChecker::default(),
            wizard: NewProjectWizardState::default(),
            regrid_modal: ReGridModalState::default(),
            inbetween_modal: InbetweenModalState::default(),
            resize9_modal: Resize9GridModalState::default(),
            slicer_modal: SheetSlicerModalState::default(),
            export_png_modal: ExportScaledPngModalState::default(),
            export_gif_modal: ExportGifModalState::default(),
            export_webm_modal: ExportWebmModalState::default(),
            replace_color_modal: ReplaceColorModalState::default(),
            color_adjust_modal: ColorAdjustModalState::default(),
            modify_selection_modal: ModifySelectionModalState::default(),
            outline_fx_modal: OutlineFxModalState::default(),
            convolution_modal: ConvolutionModalState::default(),
            pixel_filters_modal: PixelFiltersModalState::default(),
            remap_palette_modal: RemapPaletteModalState::default(),
            extract_palette_modal: ExtractPaletteModalState::default(),
            bake_sketch_modal: BakeSketchModalState::default(),
            last_bake_sketch_preview_settings: None,
            last_bake_sketch_preview_frame: None,
            last_remap_palette_preview_action: None,
            last_remap_palette_preview_frame: None,
            last_remap_palette_preview_enabled: false,
            last_replace_color_preview_action: None,
            last_replace_color_preview_frame: None,
            last_replace_color_preview_enabled: false,
            last_color_adjust_preview_action: None,
            last_color_adjust_preview_frame: None,
            last_color_adjust_preview_enabled: false,
            last_outline_fx_preview_action: None,
            last_outline_fx_preview_frame: None,
            last_outline_fx_preview_enabled: false,
            last_convolution_preview_action: None,
            last_convolution_preview_frame: None,
            last_convolution_preview_enabled: false,
            last_pixel_filters_preview_key: None,
            last_pixel_filters_preview_frame: None,
            last_pixel_filters_preview_enabled: false,
            last_rotate_preview_action: None,
            last_rotate_preview_frame: None,
            last_rotate_preview_enabled: false,
            last_offset_wrap_preview: None,
            last_offset_wrap_preview_frame: None,
            last_offset_wrap_preview_enabled: false,
            fx_preview_debounce_until: None,
            last_modify_selection_preview: None,
            rotate_modal: RotateModalState::default(),
            pack_atlas_modal: ExportPackedAtlasModalState::default(),
            batch_export_modal: BatchExportModalState::default(),
            command_palette: CommandPaletteState::default(),
            history_modal: VisualHistoryModalState::default(),
            offset_wrap_modal: OffsetWrapModalState::default(),
            fullscreen_preview_modal: FullscreenPreviewModalState::default(),
            proc_anim_modal: ProcAnimModalState::default(),
            slash_arc_modal: SlashArcModalState::default(),
            fire_gen_modal: FireGenModalState::default(),
            cloth_gen_modal: ClothGenModalState::default(),
            light25d_modal: Light25dModalState::default(),
            particle_gen_modal: ParticleGenModalState::default(),
            styled_text_modal: StyledTextModalState::default(),
            tilemap_modal: TilemapModalState::default(),
            mcp_modal: McpModalState::default(),
            mcp_server: None,
            nine_slice_modal: NineSliceModalState::default(),
            modal_preview_backup: None,
            modal_selection_preview_backup: None,
            pending_after_save: None,
            pending_delete_doc_id: None,
            pending_delete_frame: None,
            pending_delete_layer: None,
            pending_delete_skin: None,
            pending_delete_palette_slot: None,
            pending_delete_pivot_point: None,
            pending_delete_tag: None,
            pending_delete_recent: None,
            show_left_dock: true,
            show_right_dock: true,
            show_bottom_dock: true,
            focus_saved_docks: None,
            show_about_modal: false,
            show_hotkeys_modal: false,
            configure_hotkeys_modal: ConfigureHotkeysModalState::default(),
            show_confirm_exit_modal: false,
            confirmed_exit: false,
            app_theme: crate::theme::AppTheme::StudioDark,
            status_key: "app.status.ready",
            logo_texture: None,
            last_window_title: String::new(),
            enforced_min_window_size: false,
            clear_focus_next_frame: false,
        };

        // Route palette update to inactive doc1 by doc_id
        app.apply_io_event(
            IoEvent::PaletteLoaded {
                doc_id: doc1_id,
                colors: vec![[11, 22, 33, 255]],
            },
            None,
            None,
        );
        // Stale doc_id must be ignored harmlessly
        app.apply_io_event(
            IoEvent::PaletteLoaded {
                doc_id: 9_999_999,
                colors: vec![[99, 99, 99, 255]],
            },
            None,
            None,
        );

        assert_eq!(app.documents[1].project.metadata.palette.colors, vec![[11, 22, 33, 255]]);
        assert_ne!(app.documents[0].project.metadata.palette.colors, vec![[11, 22, 33, 255]]);

        // Focus mode toggles and remembers custom dock visibility
        app.show_bottom_dock = false;
        app.toggle_focus_mode();
        assert!(!app.show_left_dock && !app.show_right_dock && !app.show_bottom_dock);
        app.toggle_focus_mode();
        assert!(app.show_left_dock && app.show_right_dock && !app.show_bottom_dock);
    }

    #[test]
    fn test_tab_focus_mode_toggles_repeatedly_without_menu_focus_trap() {
        let proj = Project::new(ProjectMetadata::new_config("tab_test".to_string(), 16, 16, 1, 1, None));
        let mut app = OniAnvilApp {
            i18n: I18n::new(crate::i18n::Language::English),
            clipboard: None,
            documents: vec![crate::model::document::ProjectDocument::new(proj)],
            active_doc_idx: 0,
            pending_close_doc_idx: None,
            settings: AppSettings::default(),
            tools: ToolSettings::default(),
            io: IoManager::new(),
            autosave: AutosaveService::default(),
            update_checker: crate::io::updater::UpdateChecker::default(),
            wizard: NewProjectWizardState::default(),
            regrid_modal: ReGridModalState::default(),
            inbetween_modal: InbetweenModalState::default(),
            resize9_modal: Resize9GridModalState::default(),
            slicer_modal: SheetSlicerModalState::default(),
            export_png_modal: ExportScaledPngModalState::default(),
            export_gif_modal: ExportGifModalState::default(),
            export_webm_modal: ExportWebmModalState::default(),
            replace_color_modal: ReplaceColorModalState::default(),
            color_adjust_modal: ColorAdjustModalState::default(),
            modify_selection_modal: ModifySelectionModalState::default(),
            outline_fx_modal: OutlineFxModalState::default(),
            convolution_modal: ConvolutionModalState::default(),
            pixel_filters_modal: PixelFiltersModalState::default(),
            remap_palette_modal: RemapPaletteModalState::default(),
            extract_palette_modal: ExtractPaletteModalState::default(),
            bake_sketch_modal: BakeSketchModalState::default(),
            last_bake_sketch_preview_settings: None,
            last_bake_sketch_preview_frame: None,
            last_remap_palette_preview_action: None,
            last_remap_palette_preview_frame: None,
            last_remap_palette_preview_enabled: false,
            last_replace_color_preview_action: None,
            last_replace_color_preview_frame: None,
            last_replace_color_preview_enabled: false,
            last_color_adjust_preview_action: None,
            last_color_adjust_preview_frame: None,
            last_color_adjust_preview_enabled: false,
            last_outline_fx_preview_action: None,
            last_outline_fx_preview_frame: None,
            last_outline_fx_preview_enabled: false,
            last_convolution_preview_action: None,
            last_convolution_preview_frame: None,
            last_convolution_preview_enabled: false,
            last_pixel_filters_preview_key: None,
            last_pixel_filters_preview_frame: None,
            last_pixel_filters_preview_enabled: false,
            last_rotate_preview_action: None,
            last_rotate_preview_frame: None,
            last_rotate_preview_enabled: false,
            last_offset_wrap_preview: None,
            last_offset_wrap_preview_frame: None,
            last_offset_wrap_preview_enabled: false,
            fx_preview_debounce_until: None,
            last_modify_selection_preview: None,
            rotate_modal: RotateModalState::default(),
            pack_atlas_modal: ExportPackedAtlasModalState::default(),
            batch_export_modal: BatchExportModalState::default(),
            command_palette: CommandPaletteState::default(),
            history_modal: VisualHistoryModalState::default(),
            offset_wrap_modal: OffsetWrapModalState::default(),
            fullscreen_preview_modal: FullscreenPreviewModalState::default(),
            proc_anim_modal: ProcAnimModalState::default(),
            slash_arc_modal: SlashArcModalState::default(),
            fire_gen_modal: FireGenModalState::default(),
            cloth_gen_modal: ClothGenModalState::default(),
            light25d_modal: Light25dModalState::default(),
            particle_gen_modal: ParticleGenModalState::default(),
            styled_text_modal: StyledTextModalState::default(),
            tilemap_modal: TilemapModalState::default(),
            mcp_modal: McpModalState::default(),
            mcp_server: None,
            nine_slice_modal: NineSliceModalState::default(),
            modal_preview_backup: None,
            modal_selection_preview_backup: None,
            pending_after_save: None,
            pending_delete_doc_id: None,
            pending_delete_frame: None,
            pending_delete_layer: None,
            pending_delete_skin: None,
            pending_delete_palette_slot: None,
            pending_delete_pivot_point: None,
            pending_delete_tag: None,
            pending_delete_recent: None,
            show_left_dock: true,
            show_right_dock: true,
            show_bottom_dock: true,
            focus_saved_docks: None,
            show_about_modal: false,
            show_hotkeys_modal: false,
            configure_hotkeys_modal: ConfigureHotkeysModalState::default(),
            show_confirm_exit_modal: false,
            confirmed_exit: false,
            app_theme: crate::theme::AppTheme::StudioDark,
            status_key: "app.status.ready",
            logo_texture: None,
            last_window_title: String::new(),
            enforced_min_window_size: false,
            clear_focus_next_frame: false,
        };

        let ctx = egui::Context::default();
        let run_frame = |app: &mut OniAnvilApp, send_tab: bool| {
            let mut raw_input = egui::RawInput::default();
            if send_tab {
                raw_input.events.push(egui::Event::Key {
                    key: egui::Key::Tab,
                    physical_key: Some(egui::Key::Tab),
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                });
            }
            let mut output = ctx.run_ui(raw_input, |ui| {
                app.handle_shortcuts(ui.ctx());
                egui::Panel::top("test_menu").show(ui, |ui| {
                    egui::MenuBar::new().ui(ui, |ui| {
                        ui.menu_button("File", |_| {});
                        ui.menu_button("Edit", |_| {});
                    });
                });
            });
            output.textures_delta.clear();
        };

        run_frame(&mut app, false);
        assert!(app.show_left_dock && app.show_right_dock && app.show_bottom_dock);

        run_frame(&mut app, true);
        assert!(!app.show_left_dock && !app.show_right_dock && !app.show_bottom_dock);

        run_frame(&mut app, false);
        assert!(ctx.memory(|m| m.focused()).is_none());

        run_frame(&mut app, true);
        assert!(app.show_left_dock && app.show_right_dock && app.show_bottom_dock);

        run_frame(&mut app, true);
        assert!(!app.show_left_dock && !app.show_right_dock && !app.show_bottom_dock);
    }
}
