use crate::canvas::viewport::{BackgroundMode, CanvasViewMode, TiledPreviewMode, ViewportState};
use crate::history::command::HistoryStack;
use crate::i18n::{I18n, Language};
use crate::io::updater::UpdateInfo;
use crate::model::palette::{PaletteSortCriterion, GRADIENT_PRESETS};
use crate::model::project::Project;
use crate::model::sketch::QuickPeekMode;
use crate::theme::*;
use crate::tools::{DitherPattern, GradientDither, GradientKind, SelectionMode, SymmetryMode, ToolKind, ToolPreset, ToolSettings};
use crate::ui::phase1_modals::draw_gradient_preset_item;
use egui::{Color32, Panel, Ui};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceLayoutPreset {
    Default,
    Animation,
    Focus,
}

#[derive(Default)]
pub struct TopBarActions {
    pub open_new_project_wizard: bool,
    pub trigger_open_project: bool,
    pub trigger_open_recent: Option<std::path::PathBuf>,
    pub trigger_clear_recent: bool,
    pub trigger_close_project: bool,
    pub trigger_open_slicer: bool,
    pub trigger_import_frame_sequence: bool,
    pub trigger_save_project: bool,
    pub trigger_save_project_as: bool,
    pub open_export_png_modal: bool,
    pub trigger_export_frame_sequence: bool,
    pub open_export_gif_modal: bool,
    pub trigger_export_sprite_json: bool,
    pub trigger_export_aseprite: bool,
    pub trigger_export_godot_tres: bool,
    pub open_export_packed_atlas_modal: bool,
    pub trigger_export_apng: bool,
    pub open_export_webm_modal: bool,
    pub trigger_export_png_zip: bool,
    pub trigger_export_ico: bool,
    pub trigger_export_cur: bool,
    pub open_batch_export_modal: bool,
    pub trigger_undo: bool,
    pub trigger_redo: bool,
    pub trigger_copy: bool,
    pub trigger_cut: bool,
    pub trigger_paste: bool,
    pub trigger_select_all: bool,
    pub trigger_invert_selection: bool,
    pub trigger_select_layer_content: bool,
    pub trigger_select_primary_color: bool,
    pub trigger_deselect: bool,
    pub trigger_expand_selection: bool,
    pub trigger_contract_selection: bool,
    pub trigger_border_selection: bool,
    pub open_modify_selection_modal: bool,
    pub trigger_flip_h: bool,
    pub trigger_flip_v: bool,
    pub trigger_rotate_90: bool,
    pub open_rotate_modal: bool,
    pub trigger_auto_outline: bool,
    pub open_outline_fx_modal: bool,
    pub trigger_cleanup_stray_pixels: bool,
    pub trigger_replace_color: bool,
    pub trigger_color_adjust: bool,
    pub open_convolution_modal: bool,
    pub open_pixel_filters_modal: bool,
    pub open_remap_palette_modal: bool,
    pub open_extract_palette_modal: bool,
    pub trigger_sort_palette: Option<PaletteSortCriterion>,
    pub trigger_custom_brush: bool,
    pub trigger_auto_crop: bool,
    pub open_regrid_modal: bool,
    pub open_inbetween_modal: bool,
    pub open_inbetween_all_modal: bool,
    pub open_resize9_modal: bool,
    pub open_about_modal: bool,
    pub open_hotkeys_modal: bool,
    pub open_configure_hotkeys_modal: bool,
    pub open_demo_project: bool,
    pub trigger_toggle_focus_mode: bool,
    pub open_offset_wrap_modal: bool,
    pub open_history_modal: bool,
    pub open_command_palette: bool,
    pub open_fullscreen_preview: bool,
    pub open_proc_anim_modal: bool,
    pub open_slash_arc_modal: bool,
    pub open_fire_gen_modal: bool,
    pub open_cloth_gen_modal: bool,
    pub open_light25d_modal: bool,
    pub open_particle_gen_modal: bool,
    pub open_styled_text_modal: bool,
    pub open_nine_slice_modal: bool,
    pub open_tilemap_modal: bool,
    pub open_mcp_modal: bool,
    pub save_tool_preset_name: Option<String>,
    pub delete_tool_preset_idx: Option<usize>,
    pub apply_layout_preset: Option<WorkspaceLayoutPreset>,
    pub language_changed: Option<Language>,
    pub theme_changed: Option<AppTheme>,
}

const MENU_ICON_GUTTER_W: f32 = 18.0;
const MENU_TEXT_OFFSET_X: f32 = 22.0;

fn fitted_menu_ids(ui: &Ui) -> (egui::Id, egui::Id) {
    let base = ui.scope_id();
    (base.with("menu_fit_w"), base.with("menu_fit_cur"))
}

fn record_fitted_item_width(ui: &Ui, min_w: f32) -> f32 {
    let (fit_id, cur_id) = fitted_menu_ids(ui);
    let prev_w: f32 = ui.data(|d| d.get_temp(fit_id)).unwrap_or(0.0);
    ui.data_mut(|d| {
        let cur: f32 = d.get_temp(cur_id).unwrap_or(0.0);
        if min_w > cur {
            d.insert_temp(cur_id, min_w);
        }
    });
    prev_w.max(min_w)
}

fn show_fitted_menu(
    ui: &mut Ui,
    title: impl Into<egui::WidgetText>,
    add_contents: impl FnOnce(&mut Ui),
) {
    ui.menu_button(title, |ui| {
        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
        let (fit_id, cur_id) = fitted_menu_ids(ui);
        ui.data_mut(|d| d.insert_temp(cur_id, 0.0f32));
        add_contents(ui);
        let cur_max: f32 = ui.data(|d| d.get_temp(cur_id)).unwrap_or(0.0);
        let prev_w: f32 = ui.data(|d| d.get_temp(fit_id)).unwrap_or(0.0);
        if cur_max > 0.0 && (cur_max - prev_w).abs() > 0.5 {
            ui.data_mut(|d| d.insert_temp(fit_id, cur_max));
            ui.ctx().request_repaint();
        }
    });
}

fn show_fitted_submenu(
    ui: &mut Ui,
    icon: &str,
    label: &str,
    add_contents: impl FnOnce(&mut Ui),
) {
    let font_id = egui::TextStyle::Button.resolve(ui.style());
    let title_galley = ui.painter().layout_no_wrap(label.to_string(), font_id, ui.visuals().text_color());
    let header_w = MENU_TEXT_OFFSET_X + title_galley.size().x + 28.0;
    let _ = record_fitted_item_width(ui, header_w);
    show_fitted_menu(ui, format!(" {icon}   {label}"), add_contents);
}

fn menu_action(
    ui: &mut Ui,
    enabled: bool,
    icon: Option<&str>,
    label: &str,
    shortcut: Option<&str>,
) -> bool {
    let font_id = egui::TextStyle::Button.resolve(ui.style());
    let text_color = if enabled {
        ui.visuals().text_color()
    } else {
        ui.visuals().weak_text_color()
    };
    let sc_color = ui.visuals().weak_text_color();

    let label_galley = ui.painter().layout_no_wrap(label.to_string(), font_id.clone(), text_color);
    let sc_galley = shortcut.map(|s| ui.painter().layout_no_wrap(s.to_string(), font_id.clone(), sc_color));
    let sc_w = sc_galley
        .as_ref()
        .map(|g| g.size().x + 14.0)
        .unwrap_or(0.0);
    let min_w = MENU_TEXT_OFFSET_X + label_galley.size().x + sc_w + 8.0;
    let alloc_w = record_fitted_item_width(ui, min_w);
    let desired = egui::vec2(alloc_w, 22.0);
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(desired, sense);

    if enabled && (resp.hovered() || resp.has_focus()) {
        ui.painter().rect_filled(
            rect,
            ui.visuals().widgets.hovered.corner_radius,
            ui.visuals().widgets.hovered.bg_fill,
        );
    }

    if let Some(ic) = icon {
        let ic_rect = egui::Rect::from_min_size(rect.min, egui::vec2(MENU_ICON_GUTTER_W, rect.height()));
        ui.painter().text(
            ic_rect.center(),
            egui::Align2::CENTER_CENTER,
            ic,
            font_id,
            text_color,
        );
    }

    let label_pos = egui::pos2(
        rect.min.x + MENU_TEXT_OFFSET_X,
        rect.center().y - label_galley.size().y * 0.5,
    );
    ui.painter().galley(label_pos, label_galley, text_color);

    if let Some(scg) = sc_galley {
        let sc_pos = egui::pos2(
            rect.max.x - 6.0 - scg.size().x,
            rect.center().y - scg.size().y * 0.5,
        );
        ui.painter().galley(sc_pos, scg, sc_color);
    }

    if enabled && resp.clicked() {
        ui.close();
        true
    } else {
        false
    }
}

fn menu_checkbox_row(ui: &mut Ui, checked: &mut bool, label: &str) {
    let font_id = egui::TextStyle::Button.resolve(ui.style());
    let text_color = ui.visuals().text_color();
    let label_galley = ui.painter().layout_no_wrap(label.to_string(), font_id, text_color);
    let min_w = MENU_TEXT_OFFSET_X + label_galley.size().x + 8.0;
    let alloc_w = record_fitted_item_width(ui, min_w);
    let desired = egui::vec2(alloc_w, 22.0);
    let (rect, resp) = ui.allocate_exact_size(desired, egui::Sense::click());

    if resp.hovered() || resp.has_focus() {
        ui.painter().rect_filled(
            rect,
            ui.visuals().widgets.hovered.corner_radius,
            ui.visuals().widgets.hovered.bg_fill,
        );
    }

    let box_center = egui::pos2(rect.min.x + MENU_ICON_GUTTER_W * 0.5, rect.center().y);
    let box_rect = egui::Rect::from_center_size(box_center, egui::vec2(13.0, 13.0));
    let checked_fill = ui.visuals().selection.bg_fill;
    ui.painter().rect(
        box_rect,
        2.0,
        if *checked {
            checked_fill
        } else {
            ui.visuals().widgets.inactive.bg_fill
        },
        ui.visuals().widgets.inactive.bg_stroke,
        egui::StrokeKind::Inside,
    );
    if *checked {
        let luma = 0.299 * checked_fill.r() as f32
            + 0.587 * checked_fill.g() as f32
            + 0.114 * checked_fill.b() as f32;
        let check_col = if luma > 130.0 {
            Color32::from_rgb(16, 16, 16)
        } else {
            Color32::from_rgb(248, 248, 248)
        };
        ui.painter().text(
            box_center,
            egui::Align2::CENTER_CENTER,
            FA_CHECK,
            egui::FontId::proportional(10.5),
            check_col,
        );
    }

    let label_pos = egui::pos2(
        rect.min.x + MENU_TEXT_OFFSET_X,
        rect.center().y - label_galley.size().y * 0.5,
    );
    ui.painter().galley(label_pos, label_galley, text_color);

    if resp.clicked() {
        *checked = !*checked;
    }
}

fn menu_radio_row<T: PartialEq>(ui: &mut Ui, current: &mut T, value: T, label: &str) {
    let selected = *current == value;
    let font_id = egui::TextStyle::Button.resolve(ui.style());
    let text_color = ui.visuals().text_color();
    let label_galley = ui.painter().layout_no_wrap(label.to_string(), font_id, text_color);
    let min_w = MENU_TEXT_OFFSET_X + label_galley.size().x + 8.0;
    let alloc_w = record_fitted_item_width(ui, min_w);
    let desired = egui::vec2(alloc_w, 22.0);
    let (rect, resp) = ui.allocate_exact_size(desired, egui::Sense::click());

    if resp.hovered() || resp.has_focus() {
        ui.painter().rect_filled(
            rect,
            ui.visuals().widgets.hovered.corner_radius,
            ui.visuals().widgets.hovered.bg_fill,
        );
    }

    let center = egui::pos2(rect.min.x + MENU_ICON_GUTTER_W * 0.5, rect.center().y);
    ui.painter().circle(
        center,
        6.0,
        ui.visuals().widgets.inactive.bg_fill,
        ui.visuals().widgets.inactive.bg_stroke,
    );
    if selected {
        ui.painter()
            .circle_filled(center, 3.2, ui.visuals().selection.bg_fill);
    }

    let label_pos = egui::pos2(
        rect.min.x + MENU_TEXT_OFFSET_X,
        rect.center().y - label_galley.size().y * 0.5,
    );
    ui.painter().galley(label_pos, label_galley, text_color);

    if resp.clicked() {
        *current = value;
    }
}

#[allow(clippy::too_many_arguments)]
pub fn show_top_bars(
    ui: &mut Ui,
    i18n: &mut I18n,
    mut active_doc: Option<(&mut Project, &mut ViewportState, &HistoryStack)>,
    tools: &mut ToolSettings,
    show_right_dock: &mut bool,
    show_bottom_dock: &mut bool,
    update_info: Option<&UpdateInfo>,
    current_theme: &mut AppTheme,
    recent_projects: &[std::path::PathBuf],
    tool_presets: &[ToolPreset],
) -> TopBarActions {
    let mut actions = TopBarActions::default();
    let has_doc = active_doc.is_some();
    let mod_name = crate::i18n::cmd_or_ctrl_name();

    Panel::top("onianvil_main_menu_bar").show(ui, |ui: &mut Ui| {
        egui::MenuBar::new()
            .config(
                egui::containers::menu::MenuConfig::new()
                    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside),
            )
            .ui(ui, |ui| {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);

            // File Menu
            show_fitted_menu(ui, i18n.tr("menu.file"), |ui| {
                if menu_action(ui, true, Some(FA_PLUS), i18n.tr("menu.file.new"), Some(&format!("{mod_name}+N"))) {
                    actions.open_new_project_wizard = true;
                }
                if menu_action(ui, true, Some(FA_FOLDER), i18n.tr("menu.file.open"), Some(&format!("{mod_name}+O"))) {
                    actions.trigger_open_project = true;
                }
                show_fitted_submenu(ui, FA_FOLDER, i18n.tr("menu.file.open_recent"), |ui| {
                    if recent_projects.is_empty() {
                        menu_action(ui, false, None, i18n.tr("menu.file.no_recent"), None);
                    } else {
                        for (idx, rpath) in recent_projects.iter().take(10).enumerate() {
                            let file_name = rpath
                                .file_name()
                                .and_then(|n| n.to_str())
                                .unwrap_or("project");
                            let path_str = rpath.display().to_string();
                            let label = format!("{}. {file_name}", idx + 1);
                            if ui.button(label).on_hover_text(&path_str).clicked() {
                                actions.trigger_open_recent = Some(rpath.clone());
                                ui.close();
                            }
                        }
                        ui.separator();
                        if menu_action(ui, true, Some(FA_TRASH), i18n.tr("menu.file.clear_recent"), None) {
                            actions.trigger_clear_recent = true;
                        }
                    }
                });
                if menu_action(ui, true, Some(FA_PLAY), i18n.tr("menu.file.open_demo"), None) {
                    actions.open_demo_project = true;
                }
                if menu_action(ui, has_doc, Some(FA_CLOSE), i18n.tr("menu.file.close"), Some(&format!("{mod_name}+W"))) {
                    actions.trigger_close_project = true;
                }
                ui.separator();
                if menu_action(ui, has_doc, Some(FA_SAVE), i18n.tr("menu.file.save"), Some(&format!("{mod_name}+S"))) {
                    actions.trigger_save_project = true;
                }
                if menu_action(ui, has_doc, Some(FA_SAVE), i18n.tr("menu.file.save_as"), Some(&format!("{mod_name}+Shift+S"))) {
                    actions.trigger_save_project_as = true;
                }
                ui.separator();
                if menu_action(ui, true, Some(FA_VIEW_ATLAS), i18n.tr("menu.file.slicer"), None) {
                    actions.trigger_open_slicer = true;
                }
                if menu_action(ui, true, Some(FA_IMPORT), i18n.tr("menu.file.import_seq"), None) {
                    actions.trigger_import_frame_sequence = true;
                }
                ui.separator();
                show_fitted_submenu(ui, FA_EXPORT, i18n.tr("menu.file.export"), |ui| {
                    if menu_action(ui, has_doc, Some(FA_VIEW_FRAME), i18n.tr("menu.file.export_scaled"), None) {
                        actions.open_export_png_modal = true;
                    }
                    if menu_action(ui, has_doc, Some(FA_EXPORT), i18n.tr("menu.file.export_seq"), None) {
                        actions.trigger_export_frame_sequence = true;
                    }
                    if menu_action(ui, has_doc, Some(FA_EXPORT), i18n.tr("menu.file.export_png_zip"), None) {
                        actions.trigger_export_png_zip = true;
                    }
                    ui.separator();
                    if menu_action(ui, has_doc, Some(FA_PLAY), i18n.tr("menu.file.export_gif"), None) {
                        actions.open_export_gif_modal = true;
                    }
                    if menu_action(ui, has_doc, Some(FA_PLAY), i18n.tr("menu.file.export_apng"), None) {
                        actions.trigger_export_apng = true;
                    }
                    if menu_action(ui, has_doc, Some(FA_PLAY), i18n.tr("menu.file.export_webm"), None) {
                        actions.open_export_webm_modal = true;
                    }
                    ui.separator();
                    if menu_action(ui, has_doc, Some(FA_VIEW_ATLAS), i18n.tr("menu.file.export_packed_atlas"), None) {
                        actions.open_export_packed_atlas_modal = true;
                    }
                    if menu_action(ui, has_doc, Some(FA_EXPORT), i18n.tr("menu.file.export_sprite_json"), None) {
                        actions.trigger_export_sprite_json = true;
                    }
                    if menu_action(ui, has_doc, Some(FA_EXPORT), i18n.tr("menu.file.export_aseprite"), None) {
                        actions.trigger_export_aseprite = true;
                    }
                    if menu_action(ui, has_doc, Some(FA_EXPORT), i18n.tr("menu.file.export_godot_tres"), None) {
                        actions.trigger_export_godot_tres = true;
                    }
                    ui.separator();
                    if menu_action(ui, has_doc, Some(FA_EXPORT), i18n.tr("menu.file.export_ico"), None) {
                        actions.trigger_export_ico = true;
                    }
                    if menu_action(ui, has_doc, Some(FA_EXPORT), i18n.tr("menu.file.export_cur"), None) {
                        actions.trigger_export_cur = true;
                    }
                    ui.separator();
                    if menu_action(ui, has_doc, Some(FA_EXPORT), i18n.tr("menu.file.batch_export"), None) {
                        actions.open_batch_export_modal = true;
                    }
                });
            });

            // Edit Menu (includes Canvas & Atlas geometry from Project)
            show_fitted_menu(ui, i18n.tr("menu.edit"), |ui| {
                let can_undo = active_doc.as_ref().map(|(_, _, h)| h.can_undo()).unwrap_or(false);
                let can_redo = active_doc.as_ref().map(|(_, _, h)| h.can_redo()).unwrap_or(false);
                if menu_action(ui, can_undo, Some(FA_UNDO), i18n.tr("menu.edit.undo"), Some(&format!("{mod_name}+Z"))) {
                    actions.trigger_undo = true;
                }
                if menu_action(ui, can_redo, Some(FA_REDO), i18n.tr("menu.edit.redo"), Some(&format!("{mod_name}+Y"))) {
                    actions.trigger_redo = true;
                }
                if menu_action(ui, has_doc, Some(FA_RESET), i18n.tr("menu.edit.visual_history"), Some(&format!("{mod_name}+Alt+H"))) {
                    actions.open_history_modal = true;
                }
                ui.separator();
                if menu_action(ui, has_doc, Some(FA_COPY), i18n.tr("menu.edit.copy"), Some(&format!("{mod_name}+C"))) {
                    actions.trigger_copy = true;
                }
                if menu_action(ui, has_doc, Some(FA_SCISSORS), i18n.tr("menu.edit.cut"), Some(&format!("{mod_name}+X"))) {
                    actions.trigger_cut = true;
                }
                if menu_action(ui, has_doc, Some(FA_CLIPBOARD), i18n.tr("menu.edit.paste"), Some(&format!("{mod_name}+V"))) {
                    actions.trigger_paste = true;
                }
                ui.separator();
                if menu_action(ui, has_doc, Some(FA_FLIP_H), i18n.tr("menu.edit.flip_h"), Some("Shift+H")) {
                    actions.trigger_flip_h = true;
                }
                if menu_action(ui, has_doc, Some(FA_FLIP_V), i18n.tr("menu.edit.flip_v"), Some("Shift+V")) {
                    actions.trigger_flip_v = true;
                }
                if menu_action(ui, has_doc, Some(FA_ROTATE_90), i18n.tr("menu.edit.rotate_90"), None) {
                    actions.trigger_rotate_90 = true;
                }
                if menu_action(ui, has_doc, Some(FA_ROTATE_90), i18n.tr("menu.edit.rotate_arbitrary"), None) {
                    actions.open_rotate_modal = true;
                }
                if menu_action(ui, has_doc, Some(FA_GRID_TILED), i18n.tr("menu.edit.offset_wrap"), None) {
                    actions.open_offset_wrap_modal = true;
                }
                ui.separator();
                if menu_action(ui, has_doc, Some(FA_FIT), i18n.tr("menu.project.resize_9grid"), Some(&format!("{mod_name}+Alt+C"))) {
                    actions.open_resize9_modal = true;
                }
                if menu_action(ui, has_doc, Some(FA_VIEW_ATLAS), i18n.tr("menu.project.regrid"), None) {
                    actions.open_regrid_modal = true;
                }
                if menu_action(ui, has_doc, Some(FA_OUTLINE), i18n.tr("menu.project.auto_crop"), None) {
                    actions.trigger_auto_crop = true;
                }
                ui.separator();
                menu_checkbox_row(ui, &mut tools.batch_mode, i18n.tr("menu.edit.batch_mode"));
                ui.separator();
                if menu_action(ui, true, Some(FA_SLIDERS), i18n.tr("menu.edit.command_palette"), Some(&format!("{mod_name}+K"))) {
                    actions.open_command_palette = true;
                }
            });

            // Select Menu
            show_fitted_menu(ui, i18n.tr("menu.select"), |ui| {
                if menu_action(ui, has_doc, Some(FA_RECT_SELECT), i18n.tr("menu.edit.select_all"), Some(&format!("{mod_name}+A"))) {
                    actions.trigger_select_all = true;
                }
                if menu_action(ui, has_doc, Some(FA_SWAP), i18n.tr("menu.edit.invert_selection"), Some(&format!("{mod_name}+Shift+I"))) {
                    actions.trigger_invert_selection = true;
                }
                if menu_action(ui, has_doc, Some(FA_LAYER_GROUP), i18n.tr("menu.select.layer_content"), None) {
                    actions.trigger_select_layer_content = true;
                }
                if menu_action(ui, has_doc, Some(FA_EYEDROPPER), i18n.tr("menu.select.primary_color"), None) {
                    actions.trigger_select_primary_color = true;
                }
                if menu_action(ui, has_doc, Some(FA_CLOSE), i18n.tr("menu.select.deselect"), Some(&format!("Esc / {mod_name}+D"))) {
                    actions.trigger_deselect = true;
                }
                ui.separator();
                if menu_action(ui, has_doc, Some(FA_RECT_SELECT), i18n.tr("menu.select.modify"), None) {
                    actions.open_modify_selection_modal = true;
                }
                if menu_action(ui, has_doc, Some(FA_PLUS), i18n.tr("menu.select.expand_1px"), None) {
                    actions.trigger_expand_selection = true;
                }
                if menu_action(ui, has_doc, Some(FA_MINUS), i18n.tr("menu.select.contract_1px"), None) {
                    actions.trigger_contract_selection = true;
                }
                if menu_action(ui, has_doc, Some(FA_OUTLINE), i18n.tr("menu.select.border_1px"), None) {
                    actions.trigger_border_selection = true;
                }
            });

            // Filters & Color FX Menu
            show_fitted_menu(ui, i18n.tr("menu.filters"), |ui| {
                if menu_action(ui, has_doc, Some(FA_SLIDERS), i18n.tr("menu.edit.pixel_filters"), None) {
                    actions.open_pixel_filters_modal = true;
                }
                if menu_action(ui, has_doc, Some(FA_SLIDERS), i18n.tr("menu.edit.color_adjust"), None) {
                    actions.trigger_color_adjust = true;
                }
                if menu_action(ui, has_doc, Some(FA_GRID_PIXEL), i18n.tr("menu.edit.convolution"), None) {
                    actions.open_convolution_modal = true;
                }
                ui.separator();
                if menu_action(ui, has_doc, Some(FA_OUTLINE), i18n.tr("menu.edit.outline_fx"), None) {
                    actions.open_outline_fx_modal = true;
                }
                if menu_action(ui, has_doc, Some(FA_OUTLINE), i18n.tr("menu.edit.auto_outline"), None) {
                    actions.trigger_auto_outline = true;
                }
                if menu_action(ui, has_doc, Some(FA_FLOOD_FILL), i18n.tr("menu.edit.replace_color"), None) {
                    actions.trigger_replace_color = true;
                }
                if menu_action(ui, has_doc, Some(FA_ERASER), i18n.tr("menu.edit.cleanup_stray_pixels"), None) {
                    actions.trigger_cleanup_stray_pixels = true;
                }
                ui.separator();
                if menu_action(ui, has_doc, Some(FA_PALETTE), i18n.tr("menu.edit.remap_palette"), None) {
                    actions.open_remap_palette_modal = true;
                }
                if menu_action(ui, has_doc, Some(FA_MAGIC_WAND), i18n.tr("menu.edit.extract_palette"), None) {
                    actions.open_extract_palette_modal = true;
                }
                show_fitted_submenu(ui, FA_SORT, i18n.tr("menu.edit.sort_palette"), |ui| {
                    if menu_action(ui, has_doc, None, i18n.tr("panel.palette.sort_hue"), None) {
                        actions.trigger_sort_palette = Some(PaletteSortCriterion::Hue);
                    }
                    if menu_action(ui, has_doc, None, i18n.tr("panel.palette.sort_luminance"), None) {
                        actions.trigger_sort_palette = Some(PaletteSortCriterion::Luminance);
                    }
                    if menu_action(ui, has_doc, None, i18n.tr("panel.palette.sort_saturation"), None) {
                        actions.trigger_sort_palette = Some(PaletteSortCriterion::Saturation);
                    }
                    ui.separator();
                    if menu_action(ui, has_doc, Some(FA_SWAP), i18n.tr("panel.palette.sort_reverse"), None) {
                        actions.trigger_sort_palette = Some(PaletteSortCriterion::Reverse);
                    }
                });
            });

            // Pen (Experimental) Menu (placed next to Generate)
            show_fitted_menu(ui, i18n.tr("menu.brush"), |ui| {
                let exp_text = i18n.tr("menu.brush.experimental");
                let exp_font = egui::TextStyle::Small.resolve(ui.style());
                let exp_galley = ui.painter().layout_no_wrap(
                    exp_text.to_string(),
                    exp_font,
                    ui.visuals().warn_fg_color,
                );
                let _ = record_fitted_item_width(ui, MENU_TEXT_OFFSET_X + exp_galley.size().x + 8.0);
                ui.horizontal(|ui| {
                    ui.add_space(MENU_TEXT_OFFSET_X);
                    ui.label(
                        egui::RichText::new(exp_text)
                            .small()
                            .italics()
                            .color(ui.visuals().warn_fg_color),
                    );
                });
                ui.separator();
                let stab_label = i18n.tr("options.stabilizer");
                let stab_font = egui::TextStyle::Body.resolve(ui.style());
                let stab_galley = ui.painter().layout_no_wrap(
                    stab_label.to_string(),
                    stab_font,
                    ui.visuals().text_color(),
                );
                let slider_w = 110.0;
                let _ = record_fitted_item_width(
                    ui,
                    MENU_TEXT_OFFSET_X + stab_galley.size().x + 8.0 + slider_w + 56.0 + 12.0,
                );
                ui.horizontal(|ui| {
                    ui.add_space(MENU_TEXT_OFFSET_X);
                    ui.label(stab_label);
                    ui.spacing_mut().slider_width = slider_w;
                    let mut stab_pct: u32 = (tools.stabilizer * 100.0).round().clamp(0.0, 92.0) as u32;
                    if ui
                        .add(
                            egui::Slider::new(&mut stab_pct, 0..=92)
                                .show_value(true)
                                .suffix("%"),
                        )
                        .changed()
                    {
                        tools.stabilizer = (stab_pct as f32 / 100.0).clamp(0.0, 0.92);
                    }
                });
                menu_checkbox_row(ui, &mut tools.pressure_size, i18n.tr("options.pressure_size"));
                menu_checkbox_row(ui, &mut tools.pressure_opacity, i18n.tr("options.pressure_opacity"));
                menu_checkbox_row(ui, &mut tools.rotate_stamp_to_stroke, i18n.tr("options.rotate_stamp"));
                ui.separator();
                if menu_action(ui, has_doc, Some(FA_PENCIL), i18n.tr("menu.edit.custom_brush"), None) {
                    actions.trigger_custom_brush = true;
                }
                if menu_action(ui, tools.custom_brush.is_some(), Some(FA_CLOSE), i18n.tr("tooltip.reset_custom_brush"), None) {
                    tools.custom_brush = None;
                }
                ui.separator();
                show_fitted_submenu(ui, FA_SCATTER, i18n.tr("options.presets"), |ui| {
                    let button_font = egui::TextStyle::Button.resolve(ui.style());
                    for (idx, preset) in tool_presets.iter().enumerate() {
                        let display = preset.display_name(i18n);
                        if idx < 5 {
                            if menu_action(ui, true, Some(preset.tool.icon()), display, None) {
                                tools.apply_preset(preset);
                            }
                        } else {
                            let label_galley = ui.painter().layout_no_wrap(
                                display.to_string(),
                                button_font.clone(),
                                ui.visuals().text_color(),
                            );
                            let _ = record_fitted_item_width(
                                ui,
                                MENU_TEXT_OFFSET_X + label_galley.size().x + 36.0,
                            );
                            ui.horizontal(|ui| {
                                ui.add_space(MENU_TEXT_OFFSET_X);
                                if ui.selectable_label(false, display).clicked() {
                                    tools.apply_preset(preset);
                                    ui.close();
                                }
                                if ui
                                    .small_button(FA_TRASH)
                                    .on_hover_text(i18n.tr("options.delete_preset"))
                                    .clicked()
                                {
                                    actions.delete_tool_preset_idx = Some(idx);
                                    ui.close();
                                }
                            });
                        }
                    }
                    ui.separator();
                    if menu_action(ui, true, Some(FA_PLUS), i18n.tr("options.save_preset"), None) {
                        let preset_idx = tool_presets.len().saturating_sub(4);
                        actions.save_tool_preset_name = Some(format!(
                            "{} #{}",
                            i18n.tr(tools.active_tool.i18n_short_key()),
                            preset_idx
                        ));
                    }
                });
            });

            // Procedural Generators Menu
            show_fitted_menu(ui, i18n.tr("menu.generate"), |ui| {
                if menu_action(ui, has_doc, Some(FA_MAGIC_WAND), i18n.tr("menu.project.inbetween"), None) {
                    actions.open_inbetween_modal = true;
                }
                if menu_action(ui, has_doc, Some(FA_GLOBE), i18n.tr("menu.project.inbetween_all"), None) {
                    actions.open_inbetween_all_modal = true;
                }
                ui.separator();
                if menu_action(ui, has_doc, Some(FA_PLAY), i18n.tr("menu.project.proc_anim"), None) {
                    actions.open_proc_anim_modal = true;
                }
                if menu_action(ui, has_doc, Some(FA_CURVE), i18n.tr("menu.project.slash_arc"), None) {
                    actions.open_slash_arc_modal = true;
                }
                if menu_action(ui, has_doc, Some(FA_FIRE), i18n.tr("menu.project.fire_gen"), None) {
                    actions.open_fire_gen_modal = true;
                }
                if menu_action(ui, has_doc, Some(FA_PLAY), i18n.tr("menu.project.cloth_gen"), None) {
                    actions.open_cloth_gen_modal = true;
                }
                if menu_action(ui, has_doc, Some(FA_SHADING), i18n.tr("menu.project.light25d"), None) {
                    actions.open_light25d_modal = true;
                }
                if menu_action(ui, has_doc, Some(FA_SCATTER), i18n.tr("menu.project.particle_gen"), None) {
                    actions.open_particle_gen_modal = true;
                }
                if menu_action(ui, has_doc, Some(FA_PENCIL), i18n.tr("menu.project.styled_text"), None) {
                    actions.open_styled_text_modal = true;
                }
                ui.separator();
                if menu_action(ui, has_doc, Some(FA_GRID_TILED), i18n.tr("menu.project.nine_slice"), None) {
                    actions.open_nine_slice_modal = true;
                }
                if menu_action(ui, has_doc, Some(FA_VIEW_ATLAS), i18n.tr("menu.project.tilemap"), None) {
                    actions.open_tilemap_modal = true;
                }
            });

            // View Menu
            show_fitted_menu(ui, i18n.tr("menu.view"), |ui| {
                if let Some((project, viewport, _)) = active_doc.as_mut() {
                    let center_x = (project.metadata.frame_width / 2) as i32;
                    let center_y = (project.metadata.frame_height / 2) as i32;
                    menu_radio_row(ui, &mut viewport.view_mode, CanvasViewMode::Frame, i18n.tr("menu.view.frame_mode"));
                    menu_radio_row(ui, &mut viewport.view_mode, CanvasViewMode::Atlas, i18n.tr("menu.view.atlas_mode"));
                    ui.separator();
                    menu_checkbox_row(ui, &mut viewport.show_pixel_grid, i18n.tr("menu.view.pixel_grid"));
                    menu_checkbox_row(ui, &mut viewport.show_frame_grid, i18n.tr("menu.view.frame_grid"));
                    menu_checkbox_row(ui, &mut viewport.flip_view_h, &format!("{} (Alt+F)", i18n.tr("menu.view.flip_view_h")));
                    menu_checkbox_row(ui, &mut viewport.show_rulers, &format!("{} ({}+R)", i18n.tr("menu.view.rulers"), mod_name));
                    show_fitted_submenu(ui, FA_GRID_TILED, i18n.tr("menu.view.tiled_preview"), |ui| {
                        menu_radio_row(ui, &mut viewport.tiled_preview, TiledPreviewMode::None, i18n.tr("context.sym_none"));
                        menu_radio_row(ui, &mut viewport.tiled_preview, TiledPreviewMode::Grid3x3, i18n.tr("menu.view.tiled_3x3"));
                        menu_radio_row(ui, &mut viewport.tiled_preview, TiledPreviewMode::Horizontal, i18n.tr("menu.view.tiled_h"));
                        menu_radio_row(ui, &mut viewport.tiled_preview, TiledPreviewMode::Vertical, i18n.tr("menu.view.tiled_v"));
                    });
                    show_fitted_submenu(ui, FA_GRID_PIXEL, i18n.tr("menu.view.guides"), |ui| {
                        menu_checkbox_row(ui, &mut viewport.show_guides, i18n.tr("menu.view.guides_show"));
                        menu_checkbox_row(ui, &mut viewport.snap_to_guides, i18n.tr("menu.view.guides_snap"));
                        ui.separator();
                        if menu_action(ui, true, Some(FA_PLUS), i18n.tr("menu.view.guides_add_cx"), None) {
                            if !viewport.guides_x.contains(&center_x) {
                                viewport.guides_x.push(center_x);
                            }
                            viewport.show_guides = true;
                        }
                        if menu_action(ui, true, Some(FA_PLUS), i18n.tr("menu.view.guides_add_cy"), None) {
                            if !viewport.guides_y.contains(&center_y) {
                                viewport.guides_y.push(center_y);
                            }
                            viewport.show_guides = true;
                        }
                        if menu_action(ui, true, Some(FA_TRASH), i18n.tr("menu.view.guides_clear"), None) {
                            viewport.guides_x.clear();
                            viewport.guides_y.clear();
                        }
                    });
                    show_fitted_submenu(ui, FA_PALETTE, i18n.tr("menu.view.background"), |ui| {
                        menu_radio_row(ui, &mut viewport.background_mode, BackgroundMode::DarkCheckerboard, i18n.tr("menu.view.bg_dark"));
                        menu_radio_row(ui, &mut viewport.background_mode, BackgroundMode::LightCheckerboard, i18n.tr("menu.view.bg_light"));
                        menu_radio_row(ui, &mut viewport.background_mode, BackgroundMode::SolidColor, i18n.tr("menu.view.bg_solid"));
                        menu_radio_row(ui, &mut viewport.background_mode, BackgroundMode::SolidMagenta, i18n.tr("menu.view.bg_magenta"));
                        menu_radio_row(ui, &mut viewport.background_mode, BackgroundMode::SolidGreen, i18n.tr("menu.view.bg_green"));
                        menu_radio_row(ui, &mut viewport.background_mode, BackgroundMode::SolidBlue, i18n.tr("menu.view.bg_blue"));
                    });
                    ui.separator();
                    if menu_action(ui, true, Some(FA_ZOOM_IN), i18n.tr("menu.view.zoom_in"), Some(&format!("{mod_name}+="))) {
                        viewport.zoom_in();
                    }
                    if menu_action(ui, true, Some(FA_ZOOM_OUT), i18n.tr("menu.view.zoom_out"), Some(&format!("{mod_name}+-"))) {
                        viewport.zoom_out();
                    }
                    if menu_action(ui, true, None, i18n.tr("menu.view.zoom_100"), Some(&format!("{mod_name}+0"))) {
                        viewport.set_zoom(1.0);
                    }
                    if menu_action(ui, true, Some(FA_FIT), i18n.tr("menu.view.zoom_fit"), Some("F")) {
                        viewport.needs_fit_to_view = true;
                    }
                    ui.separator();
                    show_fitted_submenu(ui, FA_VIEW_ATLAS, i18n.tr("menu.view.layouts"), |ui| {
                        if menu_action(ui, true, None, i18n.tr("menu.view.layout_default"), None) {
                            actions.apply_layout_preset = Some(WorkspaceLayoutPreset::Default);
                        }
                        if menu_action(ui, true, None, i18n.tr("menu.view.layout_animation"), None) {
                            actions.apply_layout_preset = Some(WorkspaceLayoutPreset::Animation);
                        }
                        if menu_action(ui, true, None, i18n.tr("menu.view.layout_focus"), None) {
                            actions.apply_layout_preset = Some(WorkspaceLayoutPreset::Focus);
                        }
                    });
                    if menu_action(ui, true, None, i18n.tr("menu.view.focus_mode"), Some("Tab")) {
                        actions.trigger_toggle_focus_mode = true;
                    }
                    if menu_action(ui, true, Some(FA_FIT), i18n.tr("menu.view.fullscreen_preview"), Some(&format!("{mod_name}+Alt+F"))) {
                        actions.open_fullscreen_preview = true;
                    }
                    ui.separator();
                    menu_checkbox_row(ui, show_right_dock, i18n.tr("menu.view.right_dock"));
                    menu_checkbox_row(ui, show_bottom_dock, i18n.tr("menu.view.bottom_dock"));
                } else {
                    menu_checkbox_row(ui, show_right_dock, i18n.tr("menu.view.right_dock"));
                    menu_checkbox_row(ui, show_bottom_dock, i18n.tr("menu.view.bottom_dock"));
                }
            });

            // Language Menu (2 columns, 37 languages)
            let mut new_lang = None;
            ui.menu_button(i18n.tr("menu.language"), |ui| {
                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                ui.set_min_width(370.0);
                ui.set_min_height(460.0);
                ui.spacing_mut().item_spacing = egui::vec2(16.0, 2.0);
                ui.spacing_mut().button_padding = egui::vec2(6.0, 2.0);
                egui::Grid::new("language_grid_selector")
                    .num_columns(2)
                    .spacing([16.0, 2.0])
                    .show(ui, |ui| {
                        let all = Language::ALL;
                        let total = all.len();
                        let rows = total.div_ceil(2);
                        for r in 0..rows {
                            for c in 0..2 {
                                let idx = r + c * rows;
                                if idx < total {
                                    let candidate = all[idx];
                                    let is_selected = i18n.language() == candidate;
                                    if ui.selectable_label(is_selected, candidate.label()).clicked() {
                                        new_lang = Some(candidate);
                                        ui.close();
                                    }
                                } else {
                                    ui.label("");
                                }
                            }
                            ui.end_row();
                        }
                    });
            });
            if let Some(lang) = new_lang {
                i18n.set_language(lang);
                actions.language_changed = Some(lang);
            }

            // Help Menu
            show_fitted_menu(ui, i18n.tr("menu.help"), |ui| {
                if menu_action(ui, true, Some(FA_QUESTION), i18n.tr("menu.help.hotkeys"), Some("F1")) {
                    actions.open_hotkeys_modal = true;
                }
                if menu_action(ui, true, Some(FA_SLIDERS), i18n.tr("menu.help.configure_hotkeys"), None) {
                    actions.open_configure_hotkeys_modal = true;
                }
                if menu_action(ui, true, Some(FA_PLAY), i18n.tr("menu.file.open_demo"), None) {
                    actions.open_demo_project = true;
                }
                if menu_action(ui, true, Some(FA_SLIDERS), i18n.tr("menu.help.mcp_server"), None) {
                    actions.open_mcp_modal = true;
                }
                ui.separator();
                if menu_action(ui, true, Some(FA_QUESTION), i18n.tr("menu.help.about"), None) {
                    actions.open_about_modal = true;
                }
            });

            // Right-side update notification badge & theme selector
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // Theme selector menu button with 35 retro, console, classic computer, modern and studio themes
                ui.menu_button(format!("{FA_PALETTE} {}", i18n.tr("menu.theme")), |ui| {
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);

                    let screen_h = ui.ctx().viewport_rect().height();
                    let max_h = (screen_h - 64.0).clamp(480.0, 960.0);
                    let menu_width = 278.0;

                    egui::ScrollArea::vertical()
                        .min_scrolled_height(max_h)
                        .max_height(max_h)
                        .auto_shrink([true, false])
                        .show(ui, |ui| {
                            ui.set_width(menu_width);

                            let mut prev_category = 0;
                            for th in AppTheme::ALL {
                                let category = match th {
                                    AppTheme::StudioDark | AppTheme::StudioLight | AppTheme::System => 1,
                                    AppTheme::CrtAmber | AppTheme::CrtGreen | AppTheme::CrtCyan => 2,
                                    AppTheme::Famicom
                                    | AppTheme::MegaDrive
                                    | AppTheme::Snes
                                    | AppTheme::GameBoy
                                    | AppTheme::GameBoyLight
                                    | AppTheme::SuperGameBoy
                                    | AppTheme::Ps1
                                    | AppTheme::Dreamcast
                                    | AppTheme::Ps2 => 3,
                                    AppTheme::ZxSpectrum
                                    | AppTheme::Commodore64
                                    | AppTheme::AmigaWorkbench
                                    | AppTheme::AtariSt
                                    | AppTheme::Msx
                                    | AppTheme::Apple2
                                    | AppTheme::DosCga
                                    | AppTheme::MacClassic
                                    | AppTheme::Windows98
                                    | AppTheme::Pico8 => 4,
                                    _ => 5,
                                };
                                if prev_category != 0 && category != prev_category {
                                    ui.separator();
                                }
                                prev_category = category;

                                let is_selected = *current_theme == th;
                                let (bg_color, dots) = th.swatch_colors();

                                let row_height = 24.0;
                                let (rect, resp) = ui.allocate_exact_size(
                                    egui::vec2(menu_width, row_height),
                                    egui::Sense::click(),
                                );

                                if resp.hovered() || is_selected {
                                    let fill = if is_selected {
                                        ui.visuals().selection.bg_fill
                                    } else {
                                        ui.visuals().widgets.hovered.bg_fill
                                    };
                                    ui.painter().rect_filled(rect, 4.0, fill);
                                }

                                // DaisyUI-style swatch icon
                                let swatch_size = 18.0;
                                let swatch_rect = egui::Rect::from_min_size(
                                    egui::pos2(rect.left() + 4.0, rect.center().y - swatch_size / 2.0),
                                    egui::Vec2::splat(swatch_size),
                                );
                                draw_theme_swatch_icon(ui.painter(), swatch_rect, bg_color, dots);

                                // Theme name
                                let text_pos = egui::pos2(rect.left() + 28.0, rect.center().y);
                                let text_color = if is_selected {
                                    ui.visuals().selection.stroke.color
                                } else if resp.hovered() {
                                    ui.visuals().widgets.hovered.fg_stroke.color
                                } else {
                                    ui.visuals().text_color()
                                };
                                ui.painter().text(
                                    text_pos,
                                    egui::Align2::LEFT_CENTER,
                                    i18n.tr(th.i18n_key()),
                                    egui::FontId::proportional(13.0),
                                    text_color,
                                );

                                // Right checkmark if active
                                if is_selected {
                                    let check_pos = egui::pos2(rect.right() - 8.0, rect.center().y);
                                    ui.painter().text(
                                        check_pos,
                                        egui::Align2::RIGHT_CENTER,
                                        "✓",
                                        egui::FontId::proportional(14.0),
                                        ui.visuals().selection.stroke.color,
                                    );
                                }

                                if resp.clicked() {
                                    *current_theme = th;
                                    th.apply(ui.ctx());
                                    actions.theme_changed = Some(th);
                                    ui.close();
                                }
                            }
                        });
                });

                ui.separator();

                if let Some(info) = update_info {
                    let badge_label = format!("{FA_ARROW_UP} {} ({})", i18n.tr("app.update.available"), info.tag_name);
                    let resp = ui
                        .add(
                            egui::Button::new(
                                egui::RichText::new(badge_label)
                                    .color(Color32::from_rgb(230, 200, 110))
                                    .small(),
                            )
                            .fill(Color32::from_rgb(48, 44, 32)),
                        )
                        .on_hover_text(i18n.tr("app.update.tooltip"));
                    if resp.clicked() {
                        ui.ctx().open_url(egui::OpenUrl::new_tab(&info.release_url));
                    }
                    ui.separator();
                }
            });
        });
    });

    // Row 2: Contextual Tool Options Bar immediately below the main menu bar (when a document is open)
    if let Some((project, viewport, history)) = active_doc {
        Panel::top("onianvil_contextual_options_bar").show(ui, |ui: &mut Ui| {
        egui::ScrollArea::horizontal()
            .id_salt("top_context_options_scroll")
            .auto_shrink([false, true])
            .show(ui, |ui| {
        ui.horizontal_centered(|ui| {
            if ui
                .add_enabled(history.can_undo(), egui::Button::new(FA_UNDO))
                .on_hover_text(i18n.tr("tooltip.undo"))
                .clicked()
            {
                actions.trigger_undo = true;
            }
            if ui
                .add_enabled(history.can_redo(), egui::Button::new(FA_REDO))
                .on_hover_text(i18n.tr("tooltip.redo"))
                .clicked()
            {
                actions.trigger_redo = true;
            }
            ui.separator();

            ui.label(
                egui::RichText::new(i18n.tr("context.active_tool"))
                    .color(ui.visuals().text_color())
                    .small(),
            );
            ui.label(
                egui::RichText::new(format!(
                    "{} {}",
                    tools.active_tool.icon(),
                    i18n.tr(tools.active_tool.i18n_title_key())
                ))
                .strong()
                .color(ui.visuals().text_color()),
            )
            .on_hover_text(i18n.tr(tools.active_tool.i18n_name_key()));
            ui.separator();

            match tools.active_tool {
                ToolKind::Pencil
                | ToolKind::Eraser
                | ToolKind::DitherBrush
                | ToolKind::Shading
                | ToolKind::Spray
                | ToolKind::Smudge
                | ToolKind::Scatter => {
                    if matches!(tools.active_tool, ToolKind::Pencil | ToolKind::Scatter)
                        && tools.custom_brush.is_some()
                    {
                        let (w, h) = if let Some(cb) = &tools.custom_brush {
                            (cb.width, cb.height)
                        } else {
                            (0, 0)
                        };
                        ui.label(
                            egui::RichText::new(format!(
                                "{}: {}×{}",
                                i18n.tr("context.custom_brush"),
                                w,
                                h
                            ))
                            .strong()
                            .color(crate::theme::contrast_fg(
                                ui.visuals().panel_fill,
                                ui.visuals().selection.bg_fill,
                            )),
                        );
                        if ui
                            .small_button(crate::theme::FA_CLOSE)
                            .on_hover_text(i18n.tr("tooltip.reset_custom_brush"))
                            .clicked()
                        {
                            tools.custom_brush = None;
                        }
                        ui.separator();
                    } else {
                        ui.label(i18n.tr("context.brush_size"));
                        ui.add(egui::DragValue::new(&mut tools.brush_size).range(1..=32).suffix("px"));
                        ui.separator();
                    }

                    if tools.active_tool == ToolKind::Pencil {
                        ui.checkbox(&mut tools.pixel_perfect, i18n.tr("context.pixel_perfect"))
                            .on_hover_text(i18n.tr("tooltip.pixel_perfect"));
                    } else if tools.active_tool == ToolKind::Eraser {
                        ui.checkbox(&mut tools.eraser_pixel_perfect, i18n.tr("context.pixel_perfect"))
                            .on_hover_text(i18n.tr("tooltip.pixel_perfect"));
                    }

                    if tools.active_tool == ToolKind::Spray {
                        ui.label(i18n.tr("options.spray_density"));
                        let mut pct = (tools.spray_density * 100.0).round();
                        if ui
                            .add(egui::DragValue::new(&mut pct).range(5.0..=100.0).suffix("%"))
                            .changed()
                        {
                            tools.spray_density = (pct / 100.0).clamp(0.05, 1.0);
                        }
                        ui.separator();
                    } else if tools.active_tool == ToolKind::Smudge {
                        ui.label(i18n.tr("options.smudge_strength"));
                        let mut pct = (tools.smudge_strength * 100.0).round();
                        if ui
                            .add(egui::DragValue::new(&mut pct).range(5.0..=95.0).suffix("%"))
                            .changed()
                        {
                            tools.smudge_strength = (pct / 100.0).clamp(0.05, 0.95);
                        }
                        ui.separator();
                    }
                    if matches!(tools.active_tool, ToolKind::Scatter | ToolKind::Spray) {
                        ui.label(i18n.tr("options.scatter_radius"));
                        ui.add(
                            egui::DragValue::new(&mut tools.scatter_radius)
                                .range(1..=32)
                                .suffix("px"),
                        );
                        ui.separator();
                    }

                    if tools.active_tool == ToolKind::DitherBrush {
                        ui.label(i18n.tr("context.dither"));
                        egui::ComboBox::from_id_salt("context_dither_combo")
                            .selected_text(match tools.dither_pattern {
                                DitherPattern::Checker50 => i18n.tr("context.dither_50"),
                                DitherPattern::Sparse25 => i18n.tr("context.dither_25"),
                                DitherPattern::HorizontalLines => i18n.tr("context.dither_h"),
                                DitherPattern::VerticalLines => i18n.tr("context.dither_v"),
                            })
                            .show_ui(ui, |ui| {
                                ui.selectable_value(
                                    &mut tools.dither_pattern,
                                    DitherPattern::Checker50,
                                    i18n.tr("context.dither_50"),
                                );
                                ui.selectable_value(
                                    &mut tools.dither_pattern,
                                    DitherPattern::Sparse25,
                                    i18n.tr("context.dither_25"),
                                );
                                ui.selectable_value(
                                    &mut tools.dither_pattern,
                                    DitherPattern::HorizontalLines,
                                    i18n.tr("context.dither_h"),
                                );
                                ui.selectable_value(
                                    &mut tools.dither_pattern,
                                    DitherPattern::VerticalLines,
                                    i18n.tr("context.dither_v"),
                                );
                            });
                    }

                    ui.checkbox(&mut tools.lock_alpha, i18n.tr("context.lock_alpha"))
                        .on_hover_text(i18n.tr("tooltip.lock_alpha"));
                }
                ToolKind::Line | ToolKind::Curve | ToolKind::Rectangle | ToolKind::Ellipse => {
                    ui.label(i18n.tr("context.brush_size"));
                    ui.add(egui::DragValue::new(&mut tools.brush_size).range(1..=16).suffix("px"));
                    if tools.active_tool == ToolKind::Curve {
                        ui.checkbox(&mut tools.pixel_perfect, i18n.tr("context.pixel_perfect"))
                            .on_hover_text(i18n.tr("tooltip.pixel_perfect"));
                    }
                    if matches!(tools.active_tool, ToolKind::Rectangle | ToolKind::Ellipse) {
                        ui.checkbox(&mut tools.filled_shape, i18n.tr("context.filled_shape"))
                            .on_hover_text(i18n.tr("tooltip.filled_shape"));
                    }
                    ui.checkbox(&mut tools.lock_alpha, i18n.tr("context.lock_alpha"))
                        .on_hover_text(i18n.tr("tooltip.lock_alpha"));
                }
                ToolKind::FloodFill => {
                    ui.label(i18n.tr("context.tolerance"));
                    ui.add(egui::DragValue::new(&mut tools.tolerance).range(0..=255));
                    ui.checkbox(&mut tools.lock_alpha, i18n.tr("context.lock_alpha"))
                        .on_hover_text(i18n.tr("tooltip.lock_alpha"));
                }
                ToolKind::Gradient => {
                    ui.label(i18n.tr("context.gradient_kind"));
                    egui::ComboBox::from_id_salt("context_gradient_kind_combo")
                        .selected_text(match tools.gradient_kind {
                            GradientKind::Linear => i18n.tr("context.gradient_linear"),
                            GradientKind::Radial => i18n.tr("context.gradient_radial"),
                            GradientKind::Angular => i18n.tr("context.gradient_angular"),
                            GradientKind::Diamond => i18n.tr("context.gradient_diamond"),
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut tools.gradient_kind,
                                GradientKind::Linear,
                                i18n.tr("context.gradient_linear"),
                            );
                            ui.selectable_value(
                                &mut tools.gradient_kind,
                                GradientKind::Radial,
                                i18n.tr("context.gradient_radial"),
                            );
                            ui.selectable_value(
                                &mut tools.gradient_kind,
                                GradientKind::Angular,
                                i18n.tr("context.gradient_angular"),
                            );
                            ui.selectable_value(
                                &mut tools.gradient_kind,
                                GradientKind::Diamond,
                                i18n.tr("context.gradient_diamond"),
                            );
                        });

                    let active_grad_preset = GRADIENT_PRESETS
                        .iter()
                        .find(|&&(_, c0, c1)| c0 == tools.fg_color && c1 == tools.bg_color)
                        .map(|&(name_key, _, _)| name_key);
                    egui::ComboBox::from_id_salt("context_gradient_preset_combo")
                        .selected_text(
                            active_grad_preset
                                .map(|k| i18n.tr(k))
                                .unwrap_or_else(|| i18n.tr("panel.palette.preset")),
                        )
                        .width(150.0)
                        .show_ui(ui, |ui| {
                            for &(name_key, c0, c1) in GRADIENT_PRESETS {
                                if draw_gradient_preset_item(
                                    ui,
                                    i18n.tr(name_key),
                                    c0,
                                    c1,
                                    active_grad_preset == Some(name_key),
                                ) {
                                    tools.fg_color = c0;
                                    tools.bg_color = c1;
                                }
                            }
                        });

                    ui.separator();

                    ui.label(i18n.tr("context.gradient_dither"));
                    egui::ComboBox::from_id_salt("context_gradient_dither_combo")
                        .selected_text(match tools.gradient_dither {
                            GradientDither::None => i18n.tr("context.gradient_dither_none"),
                            GradientDither::Bayer4x4 => i18n.tr("context.gradient_dither_bayer4"),
                            GradientDither::Bayer8x8 => i18n.tr("context.gradient_dither_bayer8"),
                            GradientDither::Dither50 => i18n.tr("context.gradient_dither_50"),
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut tools.gradient_dither,
                                GradientDither::None,
                                i18n.tr("context.gradient_dither_none"),
                            );
                            ui.selectable_value(
                                &mut tools.gradient_dither,
                                GradientDither::Bayer4x4,
                                i18n.tr("context.gradient_dither_bayer4"),
                            );
                            ui.selectable_value(
                                &mut tools.gradient_dither,
                                GradientDither::Bayer8x8,
                                i18n.tr("context.gradient_dither_bayer8"),
                            );
                            ui.selectable_value(
                                &mut tools.gradient_dither,
                                GradientDither::Dither50,
                                i18n.tr("context.gradient_dither_50"),
                            );
                        });

                    ui.checkbox(&mut tools.lock_alpha, i18n.tr("context.lock_alpha"))
                        .on_hover_text(i18n.tr("tooltip.lock_alpha"));
                }
                ToolKind::MagicWand => {
                    ui.label(i18n.tr("context.tolerance"));
                    ui.add(egui::DragValue::new(&mut tools.tolerance).range(0..=255));
                    ui.checkbox(&mut tools.wand_global, i18n.tr("context.wand_global"))
                        .on_hover_text(i18n.tr("tooltip.wand_global"));
                }
                ToolKind::RectSelect | ToolKind::Lasso => {
                    ui.label(i18n.tr("context.selection_mode"));
                    ui.selectable_value(
                        &mut tools.selection_mode,
                        SelectionMode::Replace,
                        i18n.tr("context.sel_mode_replace"),
                    )
                    .on_hover_text(i18n.tr("tooltip.sel_mode_replace"));

                    ui.selectable_value(
                        &mut tools.selection_mode,
                        SelectionMode::Add,
                        i18n.tr("context.sel_mode_add"),
                    )
                    .on_hover_text(i18n.tr("tooltip.sel_mode_add"));

                    ui.selectable_value(
                        &mut tools.selection_mode,
                        SelectionMode::Subtract,
                        i18n.tr("context.sel_mode_subtract"),
                    )
                    .on_hover_text(i18n.tr("tooltip.sel_mode_subtract"));

                    ui.selectable_value(
                        &mut tools.selection_mode,
                        SelectionMode::Intersect,
                        i18n.tr("context.sel_mode_intersect"),
                    )
                    .on_hover_text(i18n.tr("tooltip.sel_mode_intersect"));

                    ui.checkbox(&mut tools.wrap_around, i18n.tr("context.wrap_around"))
                        .on_hover_text(i18n.tr("tooltip.wrap_around"));
                }
                ToolKind::Eyedropper | ToolKind::PivotPoint => {
                    ui.checkbox(&mut tools.wrap_around, i18n.tr("context.wrap_around"))
                        .on_hover_text(i18n.tr("tooltip.wrap_around"));
                }
            }

            ui.separator();
            ui.label(i18n.tr("context.symmetry"))
                .on_hover_text(i18n.tr("tooltip.symmetry"));
            ui.selectable_value(
                &mut tools.symmetry,
                SymmetryMode::None,
                i18n.tr("context.sym_none"),
            )
            .on_hover_text(i18n.tr("tooltip.symmetry"));
            ui.selectable_value(
                &mut tools.symmetry,
                SymmetryMode::Horizontal,
                i18n.tr("context.sym_h"),
            )
            .on_hover_text(i18n.tr("tooltip.symmetry"));
            ui.selectable_value(
                &mut tools.symmetry,
                SymmetryMode::Vertical,
                i18n.tr("context.sym_v"),
            )
            .on_hover_text(i18n.tr("tooltip.symmetry"));
            ui.selectable_value(
                &mut tools.symmetry,
                SymmetryMode::Quad,
                i18n.tr("context.sym_quad"),
            )
            .on_hover_text(i18n.tr("tooltip.symmetry"));
            ui.selectable_value(
                &mut tools.symmetry,
                SymmetryMode::DiagonalMain,
                i18n.tr("context.sym_diag_main"),
            )
            .on_hover_text(i18n.tr("tooltip.symmetry"));
            ui.selectable_value(
                &mut tools.symmetry,
                SymmetryMode::DiagonalAnti,
                i18n.tr("context.sym_diag_anti"),
            )
            .on_hover_text(i18n.tr("tooltip.symmetry"));
            ui.selectable_value(
                &mut tools.symmetry,
                SymmetryMode::Octal,
                i18n.tr("context.sym_octal"),
            )
            .on_hover_text(i18n.tr("tooltip.symmetry"));
            if tools.symmetry != SymmetryMode::None
                && ((viewport.symmetry_norm_x - 0.5).abs() > 0.005
                    || (viewport.symmetry_norm_y - 0.5).abs() > 0.005)
                && ui
                    .small_button(format!("{FA_RESET} {}", i18n.tr("context.sym_reset")))
                    .on_hover_text(i18n.tr("tooltip.sym_reset"))
                    .clicked()
                {
                    viewport.symmetry_norm_x = 0.5;
                    viewport.symmetry_norm_y = 0.5;
                }

            ui.separator();
            if ui
                .small_button(FA_FLIP_H)
                .on_hover_text(i18n.tr("tooltip.flip_h"))
                .clicked()
            {
                actions.trigger_flip_h = true;
            }
            if ui
                .small_button(FA_FLIP_V)
                .on_hover_text(i18n.tr("tooltip.flip_v"))
                .clicked()
            {
                actions.trigger_flip_v = true;
            }
            if ui
                .small_button(FA_ROTATE_90)
                .on_hover_text(i18n.tr("tooltip.rotate_90"))
                .clicked()
            {
                actions.trigger_rotate_90 = true;
            }
            if ui
                .small_button(FA_OUTLINE)
                .on_hover_text(i18n.tr("tooltip.auto_outline"))
                .clicked()
            {
                actions.trigger_auto_outline = true;
            }

            ui.separator();
            ui.checkbox(&mut tools.batch_mode, i18n.tr("context.batch_mode"))
                .on_hover_text(i18n.tr("tooltip.batch_mode"));
            ui.separator();
            ui.label(i18n.tr("context.quick_peek"))
                .on_hover_text(i18n.tr("tooltip.quick_peek"));
            egui::ComboBox::from_id_salt("context_quick_peek_combo")
                .selected_text(match project.metadata.onion_skin.quick_peek_mode {
                    QuickPeekMode::PreviousFrame => i18n.tr("context.peek_prev_frame"),
                    QuickPeekMode::SketchOverlay => i18n.tr("context.peek_sketch"),
                    QuickPeekMode::Both => i18n.tr("context.peek_both"),
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut project.metadata.onion_skin.quick_peek_mode,
                        QuickPeekMode::PreviousFrame,
                        i18n.tr("context.peek_prev_frame"),
                    );
                    ui.selectable_value(
                        &mut project.metadata.onion_skin.quick_peek_mode,
                        QuickPeekMode::SketchOverlay,
                        i18n.tr("context.peek_sketch"),
                    );
                    ui.selectable_value(
                        &mut project.metadata.onion_skin.quick_peek_mode,
                        QuickPeekMode::Both,
                        i18n.tr("context.peek_both"),
                    );
                })
                .response
                .on_hover_text(i18n.tr("tooltip.quick_peek"));
        });
        });
        });
    }

    actions
}

#[cfg(test)]
mod tests {
    use super::*;

    fn find_text_rect_in_shape(shape: &egui::Shape, needle: &str) -> Option<egui::Rect> {
        match shape {
            egui::Shape::Text(text) => {
                if text.galley.text() == needle {
                    Some(text.visual_bounding_rect())
                } else {
                    None
                }
            }
            egui::Shape::Vec(shapes) => shapes
                .iter()
                .find_map(|s| find_text_rect_in_shape(s, needle)),
            _ => None,
        }
    }

    fn find_text_rect(output: &egui::FullOutput, needle: &str) -> Option<egui::Rect> {
        output
            .shapes
            .iter()
            .rev()
            .find_map(|cs| find_text_rect_in_shape(&cs.shape, needle))
    }

    #[test]
    fn test_pen_menu_stabilizer_click_keeps_menu_open() {
        let ctx = egui::Context::default();
        let mut i18n = I18n::default();
        let mut tools = ToolSettings::default();
        let mut show_right_dock = true;
        let mut show_bottom_dock = true;
        let mut current_theme = AppTheme::StudioDark;

        let mut run_frame = |events: Vec<egui::Event>| {
            let raw_input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1280.0, 720.0),
                )),
                events,
                ..Default::default()
            };
            let mut out = ctx.run_ui(raw_input, |ui| {
                show_top_bars(
                    ui,
                    &mut i18n,
                    None,
                    &mut tools,
                    &mut show_right_dock,
                    &mut show_bottom_dock,
                    None,
                    &mut current_theme,
                    &[],
                    &[],
                );
            });
            out.textures_delta.clear();
            out
        };

        let click_at = |run: &mut dyn FnMut(Vec<egui::Event>) -> egui::FullOutput, pos: egui::Pos2| {
            run(vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::NONE,
                },
            ]);
            let _ = run(vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: egui::Modifiers::NONE,
                },
            ]);
            run(vec![])
        };

        let mut output = run_frame(vec![]);
        for _ in 0..2 {
            output = run_frame(vec![]);
        }

        let pen_rect = find_text_rect(&output, "Pen").expect("Pen menu button should be rendered");
        output = click_at(&mut run_frame, pen_rect.center());
        for _ in 0..2 {
            output = run_frame(vec![]);
        }
        assert!(
            egui::Popup::is_any_open(&ctx),
            "Clicking Pen should open the Pen dropdown menu"
        );

        // DragValue with suffix("%") renders "0" and "%" as separate text galleys.
        let pct_rect = find_text_rect(&output, "0")
            .expect("Stabilizer value field should be visible in Pen menu");
        let _ = click_at(&mut run_frame, pct_rect.center());
        assert!(
            egui::Popup::is_any_open(&ctx),
            "Clicking Stabilizer percentage field should keep the Pen menu open"
        );

        let _ = run_frame(vec![
            egui::Event::Text("45".to_string()),
            egui::Event::Key {
                key: egui::Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            },
        ]);
        let _ = run_frame(vec![]);
        assert!(
            egui::Popup::is_any_open(&ctx),
            "Pressing Enter in Stabilizer input should keep the Pen menu open"
        );

        let _ = click_at(&mut run_frame, egui::pos2(20.0, 500.0));
        assert!(
            !egui::Popup::is_any_open(&ctx),
            "Clicking outside the menu should close it"
        );
        assert!(
            (tools.stabilizer - 0.45).abs() < 0.01,
            "Expected stabilizer to update to 0.45 after typing 45, got {}",
            tools.stabilizer
        );
    }
}
