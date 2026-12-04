use crate::canvas::renderer::CanvasRenderer;
use crate::history::command::HistoryStack;
use crate::i18n::I18n;
use crate::model::frame::{BlendMode, FrameTag, TagDirection};
use crate::model::project::Project;
use crate::theme::*;
use crate::ui::color_picker::modern_color_picker_button;
use crate::ui::right_dock::PreviewState;
use egui::{Color32, Panel, ScrollArea, Stroke, Ui, Vec2};

#[derive(Default)]
pub struct BottomDockActions {
    pub trigger_import_single_frame: Option<usize>,
    pub trigger_export_single_frame: Option<usize>,
    pub trigger_inbetween_modal: Option<usize>,
    pub trigger_inbetween_all_modal: bool,
    pub request_delete_frame: Option<usize>,
    pub request_delete_tag: Option<(usize, String)>,
    pub request_delete_layer: Option<(usize, String)>,
}

pub fn show_bottom_dock(
    ui: &mut Ui,
    i18n: &I18n,
    project: &mut Project,
    history: &mut HistoryStack,
    preview: &mut PreviewState,
    renderer: &CanvasRenderer,
    theme: AppTheme,
) -> BottomDockActions {
    let mut actions = BottomDockActions::default();
    project.ensure_layers_initialized();
    let colors = theme.timeline_colors_for_visuals(ui.visuals().dark_mode);

    Panel::bottom("onianvil_bottom_timeline_dock")
        .resizable(true)
        .default_size(235.0)
        .size_range(135.0..=720.0)
        .show(ui, |ui: &mut Ui| {
            let mut deferred_add_layer = false;

            // Row 1: Playback transport, FPS, Frame & Layer operations, and Hold multiplier
            ScrollArea::horizontal()
                .id_salt("bottom_timeline_transport_scroll")
                .auto_shrink([false, true])
                .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(i18n.tr("timeline.title"))
                        .strong()
                        .color(ui.visuals().text_color()),
                );
                ui.separator();

                if ui
                    .small_button(FA_STEP_PREV)
                    .on_hover_text(i18n.tr("tooltip.preview_prev"))
                    .clicked()
                {
                    preview.step_prev(project);
                }
                let play_label = if preview.is_playing {
                    FA_PAUSE
                } else {
                    FA_PLAY
                };
                if ui
                    .small_button(play_label)
                    .on_hover_text(i18n.tr("tooltip.preview_play"))
                    .clicked()
                {
                    preview.toggle_play(project);
                }
                if ui
                    .small_button(FA_STEP_NEXT)
                    .on_hover_text(i18n.tr("tooltip.preview_next"))
                    .clicked()
                {
                    preview.step_next(project);
                }

                ui.separator();
                ui.label(i18n.tr("timeline.fps"));
                if ui
                    .add(egui::DragValue::new(&mut project.metadata.fps).range(1..=120))
                    .changed()
                {
                    project.has_unsaved_changes = true;
                }

                ui.separator();
                let fps = project.metadata.fps.max(1) as f64;
                let (start_f, end_f) = preview.playback_range(project);
                let mut total_duration = 0.0;
                let mut current_time = 0.0;
                for f_idx in start_f..=end_f {
                    let hold = project
                        .metadata
                        .frames
                        .get(f_idx)
                        .map(|f| f.hold_multiplier.max(1))
                        .unwrap_or(1) as f64;
                    let dur = hold / fps;
                    if f_idx < project.active_frame {
                        current_time += dur;
                    }
                    total_duration += dur;
                }
                ui.label(
                    egui::RichText::new(format!(
                        "{}: {:.2}s / {:.2}s",
                        i18n.tr("timeline.current_time"),
                        current_time,
                        total_duration
                    ))
                    .color(colors.ruler_text),
                );

                if !project.metadata.tags.is_empty() {
                    ui.separator();
                    let tag_loop = preview.active_tag_index.is_some();
                    if ui
                        .selectable_label(tag_loop, format!("{FA_TAG} {}", i18n.tr("timeline.loop_tag")))
                        .on_hover_text(i18n.tr("timeline.loop_tag"))
                        .clicked()
                    {
                        if tag_loop {
                            preview.active_tag_index = None;
                        } else {
                            preview.active_tag_index = Some(0);
                        }
                    }
                }

                ui.separator();

                if ui
                    .button(format!("{FA_PLUS} {}", i18n.tr("timeline.add_frame")))
                    .on_hover_text(i18n.tr("tooltip.timeline_add"))
                    .clicked()
                {
                    history.push(project.current_snapshot());
                    let cur = project.active_frame;
                    project.insert_blank_frame_after(cur);
                }

                if ui
                    .button(format!("{FA_COPY} {}", i18n.tr("timeline.dup_frame")))
                    .on_hover_text(i18n.tr("tooltip.timeline_dup"))
                    .clicked()
                {
                    history.push(project.current_snapshot());
                    let cur = project.active_frame;
                    project.duplicate_frame_at(cur);
                }

                if ui
                    .button(format!("{FA_MAGIC_WAND} {}", i18n.tr("timeline.inbetween_frame")))
                    .on_hover_text(i18n.tr("tooltip.timeline_inbetween"))
                    .clicked()
                {
                    actions.trigger_inbetween_modal = Some(project.active_frame);
                }

                let can_inbetween_all = project.metadata.frame_count > 1;
                if ui
                    .add_enabled(
                        can_inbetween_all,
                        egui::Button::new(format!("{FA_GLOBE} {}", i18n.tr("timeline.inbetween_all"))),
                    )
                    .on_hover_text(i18n.tr("tooltip.timeline_inbetween_all"))
                    .clicked()
                {
                    actions.trigger_inbetween_all_modal = true;
                }

                let can_delete = project.metadata.frame_count > 1;
                if ui
                    .add_enabled(
                        can_delete,
                        egui::Button::new(format!("{FA_TRASH} {}", i18n.tr("timeline.del_frame"))),
                    )
                    .on_hover_text(i18n.tr("tooltip.timeline_del"))
                    .clicked()
                {
                    actions.request_delete_frame = Some(project.active_frame);
                }

                let can_move_left = project.active_frame > 0;
                if ui
                    .add_enabled(
                        can_move_left,
                        egui::Button::new(format!("{FA_STEP_PREV} {}", i18n.tr("timeline.move_left"))),
                    )
                    .on_hover_text(i18n.tr("tooltip.timeline_move_left"))
                    .clicked()
                {
                    let snap = project.current_snapshot();
                    let cur = project.active_frame;
                    if project.swap_frames(cur, cur - 1) {
                        history.push(snap);
                    }
                }

                let max_idx = (project.metadata.frame_count as usize).saturating_sub(1);
                let can_move_right = project.active_frame < max_idx;
                if ui
                    .add_enabled(
                        can_move_right,
                        egui::Button::new(format!("{FA_STEP_NEXT} {}", i18n.tr("timeline.move_right"))),
                    )
                    .on_hover_text(i18n.tr("tooltip.timeline_move_right"))
                    .clicked()
                {
                    let snap = project.current_snapshot();
                    let cur = project.active_frame;
                    if project.swap_frames(cur, cur + 1) {
                        history.push(snap);
                    }
                }

                ui.separator();

                if ui
                    .button(format!("{FA_LAYER_GROUP} {}", i18n.tr("timeline.add_layer")))
                    .on_hover_text(i18n.tr("tooltip.timeline_add_layer"))
                    .clicked()
                {
                    deferred_add_layer = true;
                }

                ui.separator();

                let active = project
                    .active_frame
                    .min(project.metadata.frames.len().saturating_sub(1));
                if let Some(frame_meta) = project.metadata.frames.get_mut(active) {
                    ui.label(i18n.tr("timeline.hold"));
                    if ui
                        .add(
                            egui::DragValue::new(&mut frame_meta.hold_multiplier)
                                .range(1..=32)
                                .suffix("x"),
                        )
                        .changed()
                    {
                        project.has_unsaved_changes = true;
                    }
                }
            });
            });

            // Row 2: Frame Tags bar (inline editing + active tag filter selection)
            // IMPORTANT: auto_shrink([false, true]) prevents the horizontal tags scroll area from
            // consuming all vertical height in the resizable bottom dock.
            ScrollArea::horizontal()
                .id_salt("bottom_timeline_tags_scroll")
                .auto_shrink([false, true])
                .max_height(28.0)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.small(format!("{FA_TAG} {}", i18n.tr("timeline.tags")));
                        if ui
                            .selectable_label(
                                preview.active_tag_index.is_none(),
                                i18n.tr("panel.preview.all_frames"),
                            )
                            .clicked()
                        {
                            preview.active_tag_index = None;
                        }

                        let max_frame_1based = project.metadata.frame_count.max(1) as usize;
                        let mut tags_dirty = false;

                        for (t_idx, tag) in project.metadata.tags.iter_mut().enumerate() {
                            ui.separator();
                            let is_active_tag = preview.active_tag_index == Some(t_idx);
                            if ui.selectable_label(is_active_tag, FA_PLAY).clicked() {
                                if is_active_tag {
                                    preview.active_tag_index = None;
                                } else {
                                    preview.active_tag_index = Some(t_idx);
                                }
                            }
                            let prev_color = tag.color;
                            modern_color_picker_button(
                                ui,
                                ("tag_col", t_idx),
                                &mut tag.color,
                                i18n,
                                None,
                            );
                            if tag.color != prev_color {
                                tags_dirty = true;
                            }
                            if ui
                                .add(egui::TextEdit::singleline(&mut tag.name).desired_width(64.0))
                                .changed()
                            {
                                tags_dirty = true;
                            }

                            let mut start_1 = (tag.start_frame + 1).min(max_frame_1based);
                            let mut end_1 = (tag.end_frame + 1).min(max_frame_1based).max(start_1);

                            if ui
                                .add(egui::DragValue::new(&mut start_1).range(1..=max_frame_1based))
                                .changed()
                            {
                                tag.start_frame = start_1.saturating_sub(1);
                                if tag.end_frame < tag.start_frame {
                                    tag.end_frame = tag.start_frame;
                                }
                                tags_dirty = true;
                            }
                            ui.small("..");
                            if ui
                                .add(egui::DragValue::new(&mut end_1).range(start_1..=max_frame_1based))
                                .changed()
                            {
                                tag.end_frame = end_1.saturating_sub(1).max(tag.start_frame);
                                tags_dirty = true;
                            }

                            let prev_dir = tag.direction;
                            egui::ComboBox::from_id_salt(("tag_dir", t_idx))
                                .selected_text(match tag.direction {
                                    TagDirection::Forward => i18n.tr("tag.direction.forward"),
                                    TagDirection::Reverse => i18n.tr("tag.direction.reverse"),
                                    TagDirection::PingPong => i18n.tr("tag.direction.pingpong"),
                                })
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(
                                        &mut tag.direction,
                                        TagDirection::Forward,
                                        i18n.tr("tag.direction.forward"),
                                    );
                                    ui.selectable_value(
                                        &mut tag.direction,
                                        TagDirection::Reverse,
                                        i18n.tr("tag.direction.reverse"),
                                    );
                                    ui.selectable_value(
                                        &mut tag.direction,
                                        TagDirection::PingPong,
                                        i18n.tr("tag.direction.pingpong"),
                                    );
                                });
                            if tag.direction != prev_dir {
                                tags_dirty = true;
                            }

                            if ui
                                .small_button(FA_TRASH)
                                .on_hover_text(i18n.tr("timeline.confirm_del_tag.title"))
                                .clicked()
                            {
                                actions.request_delete_tag = Some((t_idx, tag.name.clone()));
                            }
                        }

                        if tags_dirty {
                            project.has_unsaved_changes = true;
                        }

                        if ui
                            .small_button(format!("{FA_PLUS} {}", i18n.tr("timeline.add_tag")))
                            .on_hover_text(i18n.tr("tooltip.timeline_add_tag"))
                            .clicked()
                        {
                            let last = (project.metadata.frame_count as usize).saturating_sub(1);
                            let palette_cols: [[u8; 4]; 4] = [
                                [110, 175, 235, 255],
                                [130, 200, 140, 255],
                                [230, 165, 95, 255],
                                [205, 120, 195, 255],
                            ];
                            let color =
                                palette_cols[project.metadata.tags.len() % palette_cols.len()];
                            project.metadata.tags.push(FrameTag {
                                name: format!(
                                    "{}_{}",
                                    i18n.tr("timeline.default_tag"),
                                    project.metadata.tags.len() + 1
                                ),
                                start_frame: project.active_frame.min(last),
                                end_frame: last,
                                color,
                                direction: TagDirection::Forward,
                            });
                            project.has_unsaved_changes = true;
                        }
                    });
                });

            ui.separator();

            // Row 3: Multi-Layer Timeline (vertical & horizontal scrolling)
            let mut deferred_dup: Option<usize> = None;
            let mut deferred_create_linked: Option<usize> = None;
            let mut deferred_unlink: Option<usize> = None;
            let mut deferred_link_to: Option<(usize, usize)> = None;
            let mut deferred_insert: Option<usize> = None;
            let mut deferred_swap: Option<(usize, usize)> = None;
            let mut deferred_select_layer: Option<usize> = None;
            let mut deferred_add_group: bool = false;
            let mut deferred_dup_layer: Option<usize> = None;
            let mut deferred_merge_layer: Option<usize> = None;
            let mut deferred_swap_layers: Option<(usize, usize)> = None;
            let mut deferred_indent_layer: Option<usize> = None;
            let mut deferred_outdent_layer: Option<usize> = None;

            let active_track_id = ui.make_persistent_id("timeline_active_frame_track");
            let prev_active: Option<usize> = ui.ctx().data(|d| d.get_temp(active_track_id));
            let should_scroll_to_active = prev_active != Some(project.active_frame);
            if should_scroll_to_active {
                ui.ctx().data_mut(|d| d.insert_temp(active_track_id, project.active_frame));
            }

            const TRACK_HEADER_W: f32 = 304.0;
            const CLIP_W: f32 = 64.0;
            const RULER_H: f32 = 24.0;
            const TRACK_H: f32 = 62.0;

            ScrollArea::both()
                .id_salt("bottom_timeline_frames_scroll")
                .auto_shrink([false, false])
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded)
                .show(ui, |ui| {
                    let total_frames = project.metadata.frame_count.max(1) as usize;
                    let layer_count = project.metadata.layers.len().max(1);
                    let playhead_frame = if preview.is_playing {
                        preview.current_frame
                    } else {
                        project.active_frame
                    };

                    ui.spacing_mut().item_spacing = Vec2::new(3.0, 3.0);

                    // 1. Timecode Ruler Row
                    ui.horizontal(|ui| {
                        let (hdr_rect, _) = ui.allocate_exact_size(
                            Vec2::new(TRACK_HEADER_W, RULER_H),
                            egui::Sense::hover(),
                        );
                        let (ruler_hdr_bg, ruler_hdr_stroke) = (colors.ruler_hdr_bg, colors.ruler_hdr_stroke);
                        ui.painter().rect_filled(hdr_rect, 2.0, ruler_hdr_bg);
                        ui.painter().rect_stroke(
                            hdr_rect,
                            2.0,
                            Stroke::new(1.0, ruler_hdr_stroke),
                            egui::StrokeKind::Inside,
                        );
                        let mut hdr_child = ui.new_child(
                            egui::UiBuilder::new()
                                .max_rect(hdr_rect.shrink2(Vec2::new(6.0, 2.0)))
                                .layout(egui::Layout::left_to_right(egui::Align::Center)),
                        );
                        let layers_text_col = crate::theme::contrast_fg(colors.ruler_hdr_bg, colors.ruler_text_active);
                        hdr_child.label(
                            egui::RichText::new(format!(
                                "{FA_LAYER_GROUP} {} ({})",
                                i18n.tr("timeline.layers"),
                                layer_count
                            ))
                            .small()
                            .color(layers_text_col),
                        );
                        hdr_child.with_layout(
                            egui::Layout::right_to_left(egui::Align::Center),
                            |ui| {
                                if ui
                                    .small_button(format!("{FA_PLUS} {}", i18n.tr("timeline.add_layer_short")))
                                    .on_hover_text(i18n.tr("tooltip.timeline_add_layer"))
                                    .clicked()
                                {
                                    deferred_add_layer = true;
                                }
                                if ui
                                    .small_button(format!("{FA_FOLDER} {}", i18n.tr("timeline.add_group_short")))
                                    .on_hover_text(i18n.tr("tooltip.timeline_add_group"))
                                    .clicked()
                                {
                                    deferred_add_group = true;
                                }
                            },
                        );

                        for idx in 0..total_frames {
                            let is_active = project.active_frame == idx;
                            let is_playhead = playhead_frame == idx;
                            let hold = project
                                .metadata
                                .frames
                                .get(idx)
                                .map(|f| f.hold_multiplier)
                                .unwrap_or(1);
                            let is_linked = project.is_frame_linked(idx);

                            let tag_color = project
                                .metadata
                                .tags
                                .iter()
                                .find(|t| idx >= t.start_frame && idx <= t.end_frame)
                                .map(|t| {
                                    let [r, g, b, _] = t.color;
                                    Color32::from_rgb(r, g, b)
                                });

                            let (r_rect, r_resp) = ui.allocate_exact_size(
                                Vec2::new(CLIP_W, RULER_H),
                                egui::Sense::click(),
                            );
                            let r_bg = if is_playhead {
                                colors.ruler_playhead_bg
                            } else if is_active {
                                colors.ruler_cell_active_bg
                            } else {
                                colors.ruler_cell_bg
                            };
                            ui.painter().rect_filled(r_rect, 2.0, r_bg);

                            // Tag bar at top of ruler cell
                            let tag_bar = egui::Rect::from_min_max(
                                r_rect.min,
                                egui::pos2(r_rect.max.x, r_rect.min.y + 4.0),
                            );
                            if let Some(tc) = tag_color {
                                ui.painter().rect_filled(tag_bar, 1.0, tc);
                            }

                            // Playhead marker cap
                            if is_playhead {
                                let cap_w = 12.0;
                                let cx = r_rect.center().x;
                                let cap_rect = egui::Rect::from_min_max(
                                    egui::pos2(cx - cap_w * 0.5, r_rect.max.y - 5.0),
                                    egui::pos2(cx + cap_w * 0.5, r_rect.max.y),
                                );
                                ui.painter()
                                    .rect_filled(cap_rect, 1.5, Color32::from_rgb(235, 65, 55));
                            }

                            // Ruler tick lines
                            let tick_stroke = colors.ruler_tick_stroke;
                            ui.painter().line_segment(
                                [r_rect.left_bottom(), r_rect.left_top()],
                                Stroke::new(1.0, tick_stroke),
                            );

                            let is_gen = project.metadata.frames.get(idx).map(|m| m.is_generated).unwrap_or(false);
                            let gen_tag = if is_gen { "(g)" } else { "" };
                            let label_str = match (hold > 1, is_linked) {
                                (true, true) => format!("#{}{} {}x🔗", idx + 1, gen_tag, hold),
                                (true, false) => format!("#{}{} ({}x)", idx + 1, gen_tag, hold),
                                (false, true) => format!("#{}{} 🔗", idx + 1, gen_tag),
                                (false, false) => format!("#{}{}", idx + 1, gen_tag),
                            };
                            let ruler_text_col = if is_playhead || is_active {
                                crate::theme::contrast_fg(r_bg, colors.ruler_text_active)
                            } else {
                                crate::theme::contrast_fg(r_bg, colors.ruler_text)
                            };
                            ui.painter().text(
                                r_rect.center(),
                                egui::Align2::CENTER_CENTER,
                                label_str,
                                egui::FontId::proportional(11.0),
                                ruler_text_col,
                            );

                            if r_resp.clicked() {
                                project.active_frame = idx;
                                preview.current_frame = idx;
                            } else if r_resp.secondary_clicked() {
                                project.active_frame = idx;
                                preview.current_frame = idx;
                                let popup_id = ui.make_persistent_id((
                                    "frame_popup_menu",
                                    project.metadata.active_layer,
                                    idx,
                                ));
                                egui::Popup::toggle_id(ui.ctx(), popup_id);
                            }
                        }
                    });

                    // 2. Layer Track Rows (V1, V2, ... going downwards and scrolling vertically)
                    for layer_idx in 0..layer_count {
                        if project.is_layer_hidden_by_collapsed_group(layer_idx) {
                            continue;
                        }
                        let is_active_layer = project.metadata.active_layer == layer_idx;
                        let effective_visible = project.effective_layer_visible(layer_idx);
                        let (layer_visible, layer_locked, is_group, child_level, clip_to_below) =
                            project
                                .metadata
                                .layers
                                .get(layer_idx)
                                .map(|l| (l.visible, l.locked, l.is_group, l.child_level, l.clip_to_below))
                                .unwrap_or((true, false, false, 0, false));
                        let can_indent = project.can_indent_layer(layer_idx);
                        let can_outdent = project.can_outdent_layer(layer_idx);
                        let can_clip_below = !is_group
                            && layer_idx + 1 < layer_count
                            && project.parent_group_idx(layer_idx)
                                == project.parent_group_idx(layer_idx + 1);
                        let (layer_opacity, layer_blend_mode) = project
                            .metadata
                            .layers
                            .get(layer_idx)
                            .map(|l| (l.opacity, l.blend_mode))
                            .unwrap_or((1.0, BlendMode::Normal));
                        let merge_enabled = !is_group
                            && layer_count > 1
                            && ((layer_idx + 1 < layer_count
                                && !project.metadata.layers[layer_idx + 1].is_group)
                                || (layer_idx + 1 >= layer_count
                                    && layer_idx > 0
                                    && !project.metadata.layers[layer_idx - 1].is_group));

                        ui.horizontal(|ui| {
                            // Left Track Header
                            let (track_hdr_rect, track_hdr_resp) = ui.allocate_exact_size(
                                Vec2::new(TRACK_HEADER_W, TRACK_H),
                                egui::Sense::click(),
                            );
                            if track_hdr_resp.clicked() {
                                deferred_select_layer = Some(layer_idx);
                            }

                            let hdr_bg = if is_active_layer {
                                colors.track_hdr_active_bg
                            } else {
                                colors.track_hdr_bg
                            };
                            ui.painter().rect_filled(track_hdr_rect, 3.0, hdr_bg);

                            // Left active track indicator stripe
                            let stripe_rect = egui::Rect::from_min_max(
                                track_hdr_rect.min,
                                egui::pos2(track_hdr_rect.min.x + 4.0, track_hdr_rect.max.y),
                            );
                            let stripe_col = if is_active_layer {
                                colors.track_active_stripe
                            } else {
                                colors.track_border
                            };
                            ui.painter().rect_filled(
                                stripe_rect,
                                2.0,
                                stripe_col,
                            );
                            let track_border_col = if is_active_layer {
                                colors.track_border_active
                            } else {
                                colors.track_border
                            };
                            ui.painter().rect_stroke(
                                track_hdr_rect,
                                3.0,
                                Stroke::new(
                                    1.0,
                                    track_border_col,
                                ),
                                egui::StrokeKind::Inside,
                            );

                            let indent_px = (child_level as f32 * 10.0).min(30.0);
                            let inner_hdr = egui::Rect::from_min_max(
                                egui::pos2(track_hdr_rect.min.x + 8.0 + indent_px, track_hdr_rect.min.y + 3.0),
                                egui::pos2(track_hdr_rect.max.x - 4.0, track_hdr_rect.max.y - 3.0),
                            );
                            let mut hdr_ui = ui.new_child(
                                egui::UiBuilder::new()
                                    .max_rect(inner_hdr)
                                    .layout(egui::Layout::top_down(egui::Align::Min)),
                            );
                            hdr_ui.spacing_mut().item_spacing = Vec2::new(2.0, 2.0);
                            hdr_ui.spacing_mut().button_padding = Vec2::new(3.0, 1.5);

                            // Track header top row: Collapse/Clip/Badge, layer name, Eye, Lock
                            hdr_ui.horizontal(|ui| {
                                let badge_text_col = if is_active_layer {
                                    crate::theme::contrast_fg(
                                        ui.visuals().selection.bg_fill,
                                        colors.clip_hdr_active_text,
                                    )
                                } else {
                                    crate::theme::contrast_fg(colors.track_hdr_bg, colors.clip_hdr_text)
                                };
                                if is_group {
                                    if let Some(layer_meta) = project.metadata.layers.get_mut(layer_idx) {
                                        let arrow = if layer_meta.collapsed { "▸" } else { "▾" };
                                        if ui.small_button(arrow).clicked() {
                                            layer_meta.collapsed = !layer_meta.collapsed;
                                            project.has_unsaved_changes = true;
                                        }
                                    }
                                    if ui
                                        .selectable_label(
                                            is_active_layer,
                                            egui::RichText::new(FA_FOLDER).small().color(badge_text_col),
                                        )
                                        .clicked()
                                    {
                                        deferred_select_layer = Some(layer_idx);
                                    }
                                } else {
                                    if clip_to_below {
                                        ui.label(
                                            egui::RichText::new("↳")
                                                .small()
                                                .strong()
                                                .color(ui.visuals().selection.bg_fill),
                                        );
                                    }
                                    let v_badge = format!("V{}", layer_idx + 1);
                                    if ui
                                        .selectable_label(
                                            is_active_layer,
                                            egui::RichText::new(v_badge).small().color(badge_text_col),
                                        )
                                        .clicked()
                                    {
                                        deferred_select_layer = Some(layer_idx);
                                    }
                                }

                                let name_w = (158.0 - indent_px).max(80.0);
                                if let Some(layer_meta) = project.metadata.layers.get_mut(layer_idx)
                                {
                                    let name_resp = ui.add(
                                        egui::TextEdit::singleline(&mut layer_meta.name)
                                            .desired_width(name_w)
                                            .font(egui::TextStyle::Small),
                                    );
                                    if name_resp.changed() {
                                        project.has_unsaved_changes = true;
                                    }
                                    if name_resp.clicked() {
                                        deferred_select_layer = Some(layer_idx);
                                    }

                                    let eye_icon = if layer_visible {
                                        FA_EYE
                                    } else {
                                        FA_EYE_SLASH
                                    };
                                    let eye_clicked = ui
                                        .small_button(eye_icon)
                                        .on_hover_text(i18n.tr("tooltip.layer_visibility"))
                                        .clicked();

                                    let lock_icon = if layer_locked {
                                        FA_LOCK
                                    } else {
                                        FA_LOCK_OPEN
                                    };
                                    if ui
                                        .small_button(lock_icon)
                                        .on_hover_text(i18n.tr("tooltip.layer_lock"))
                                        .clicked()
                                    {
                                        layer_meta.locked = !layer_meta.locked;
                                        project.has_unsaved_changes = true;
                                    }
                                    if eye_clicked {
                                        let snap = project.current_snapshot();
                                        history.push(snap);
                                        if let Some(lm) = project.metadata.layers.get_mut(layer_idx) {
                                            lm.visible = !lm.visible;
                                        }
                                        project.canvas_dirty = true;
                                        project.has_unsaved_changes = true;
                                    }
                                }
                            });

                            // Track header bottom row: Opacity %, Blend Mode, Clip, Indent/Outdent, Up/Down/Dup/Merge/Del
                            hdr_ui.horizontal(|ui| {
                                let mut pct = (layer_opacity * 100.0).round() as i32;
                                let op_resp = ui
                                    .add(
                                        egui::DragValue::new(&mut pct)
                                            .range(0..=100)
                                            .suffix("%"),
                                    )
                                    .on_hover_text(i18n.tr("tooltip.layer_opacity"));
                                if op_resp.drag_started() || (op_resp.changed() && !op_resp.dragged()) {
                                    history.push(project.current_snapshot());
                                }
                                if op_resp.changed() {
                                    if let Some(layer_meta) = project.metadata.layers.get_mut(layer_idx) {
                                        layer_meta.opacity = (pct as f32 / 100.0).clamp(0.0, 1.0);
                                        project.canvas_dirty = true;
                                        project.has_unsaved_changes = true;
                                    }
                                }

                                let mut next_blend = layer_blend_mode;
                                let combo_resp = egui::ComboBox::from_id_salt(("layer_blend_mode", layer_idx))
                                    .width(72.0)
                                    .selected_text(egui::RichText::new(i18n.tr(layer_blend_mode.i18n_key())).small())
                                    .show_ui(ui, |ui| {
                                        for &mode in BlendMode::ALL {
                                            ui.selectable_value(
                                                &mut next_blend,
                                                mode,
                                                i18n.tr(mode.i18n_key()),
                                            );
                                        }
                                    });
                                combo_resp.response.on_hover_text(i18n.tr("tooltip.layer_blend_mode"));
                                if next_blend != layer_blend_mode {
                                    history.push(project.current_snapshot());
                                    if let Some(layer_meta) = project.metadata.layers.get_mut(layer_idx) {
                                        layer_meta.blend_mode = next_blend;
                                        project.canvas_dirty = true;
                                        project.has_unsaved_changes = true;
                                    }
                                }

                                if can_clip_below
                                    && ui
                                        .selectable_label(
                                            clip_to_below,
                                            egui::RichText::new("↳").small(),
                                        )
                                        .on_hover_text(i18n.tr("tooltip.layer_clip_mask"))
                                        .clicked()
                                {
                                    history.push(project.current_snapshot());
                                    if let Some(layer_meta) = project.metadata.layers.get_mut(layer_idx) {
                                        layer_meta.clip_to_below = !layer_meta.clip_to_below;
                                        project.canvas_dirty = true;
                                        project.has_unsaved_changes = true;
                                    }
                                }

                                if can_outdent
                                    && ui
                                        .small_button("←")
                                        .on_hover_text(i18n.tr("tooltip.layer_outdent"))
                                        .clicked()
                                {
                                    deferred_outdent_layer = Some(layer_idx);
                                }
                                if can_indent
                                    && ui
                                        .small_button("→")
                                        .on_hover_text(i18n.tr("tooltip.layer_indent"))
                                        .clicked()
                                {
                                    deferred_indent_layer = Some(layer_idx);
                                }

                                if ui
                                    .add_enabled(
                                        project.can_move_layer_up(layer_idx),
                                        egui::Button::new(egui::RichText::new(FA_ARROW_UP).small()),
                                    )
                                    .on_hover_text(i18n.tr("tooltip.layer_move_up"))
                                    .clicked()
                                {
                                    deferred_swap_layers = Some((layer_idx, layer_idx - 1));
                                }
                                if ui
                                    .add_enabled(
                                        project.can_move_layer_down(layer_idx),
                                        egui::Button::new(
                                            egui::RichText::new(FA_ARROW_DOWN).small(),
                                        ),
                                    )
                                    .on_hover_text(i18n.tr("tooltip.layer_move_down"))
                                    .clicked()
                                {
                                    deferred_swap_layers = Some((layer_idx, layer_idx + 1));
                                }
                                if ui
                                    .small_button(FA_COPY)
                                    .on_hover_text(i18n.tr("tooltip.layer_duplicate"))
                                    .clicked()
                                {
                                    deferred_dup_layer = Some(layer_idx);
                                }
                                if ui
                                    .add_enabled(
                                        merge_enabled,
                                        egui::Button::new(
                                            egui::RichText::new(FA_LAYER_GROUP).small(),
                                        ),
                                    )
                                    .on_hover_text(i18n.tr("tooltip.layer_merge_down"))
                                    .clicked()
                                {
                                    deferred_merge_layer = Some(layer_idx);
                                }
                                if ui
                                    .add_enabled(
                                        layer_count > 1,
                                        egui::Button::new(egui::RichText::new(FA_TRASH).small()),
                                    )
                                    .on_hover_text(i18n.tr("tooltip.layer_delete"))
                                    .clicked()
                                {
                                    let name = project
                                        .metadata
                                        .layers
                                        .get(layer_idx)
                                        .map(|l| l.name.clone())
                                        .unwrap_or_else(|| {
                                            format!(
                                                "{} {}",
                                                i18n.tr("timeline.layer_default"),
                                                layer_idx + 1
                                            )
                                        });
                                    actions.request_delete_layer = Some((layer_idx, name));
                                }
                            });

                            // Right Frame Clip Strip for this layer track
                            for idx in 0..total_frames {
                                let is_active_frame = project.active_frame == idx;
                                let is_active_cell = is_active_layer && is_active_frame;
                                let is_playhead = playhead_frame == idx;
                                let is_linked = project.is_frame_linked(idx);
                                let hold = project
                                    .metadata
                                    .frames
                                    .get(idx)
                                    .map(|f| f.hold_multiplier)
                                    .unwrap_or(1);
                                let cel_opacity = project
                                    .metadata
                                    .layers
                                    .get(layer_idx)
                                    .map(|l| l.cel_opacity(idx))
                                    .unwrap_or(1.0);

                                let (rect, resp) = ui.allocate_exact_size(
                                    Vec2::new(CLIP_W, TRACK_H),
                                    egui::Sense::click(),
                                );

                                // Track clip body & header bar
                                let clip_bg = if !effective_visible {
                                    colors.clip_bg_hidden
                                } else if is_active_cell {
                                    colors.clip_active_cell_bg
                                } else if is_active_frame {
                                    colors.clip_active_frame_bg
                                } else {
                                    colors.clip_bg
                                };
                                ui.painter().rect_filled(rect, 3.0, clip_bg);

                                let clip_hdr_rect = egui::Rect::from_min_max(
                                    rect.min,
                                    egui::pos2(rect.max.x, rect.min.y + 11.0),
                                );
                                let clip_hdr_col = if !effective_visible {
                                    colors.clip_hdr_bg
                                } else if is_active_cell {
                                    colors.clip_hdr_active_cell_bg
                                } else if is_active_layer {
                                    colors.clip_hdr_active_layer_bg
                                } else {
                                    colors.clip_hdr_bg
                                };
                                ui.painter().rect_filled(clip_hdr_rect, 2.0, clip_hdr_col);

                                let is_gen = project.metadata.frames.get(idx).map(|m| m.is_generated).unwrap_or(false);
                                let gen_tag = if is_gen { "(g)" } else { "" };
                                let hdr_label = if is_group {
                                    format!("G{}:#{}", layer_idx + 1, idx + 1)
                                } else if is_linked {
                                    format!("V{}:#{}{} 🔗", layer_idx + 1, idx + 1, gen_tag)
                                } else if hold > 1 {
                                    format!("V{}:#{}{} {}x", layer_idx + 1, idx + 1, gen_tag, hold)
                                } else {
                                    format!("V{}:#{}{}", layer_idx + 1, idx + 1, gen_tag)
                                };
                                let clip_text_col = if is_active_cell {
                                    crate::theme::contrast_fg(clip_hdr_col, colors.clip_hdr_active_text)
                                } else {
                                    crate::theme::contrast_fg(clip_hdr_col, colors.clip_hdr_text)
                                };
                                ui.painter().text(
                                    clip_hdr_rect.center(),
                                    egui::Align2::CENTER_CENTER,
                                    hdr_label,
                                    egui::FontId::proportional(9.5),
                                    clip_text_col,
                                );

                                // Thumbnail area inside the clip
                                let thumb_area = egui::Rect::from_min_max(
                                    egui::pos2(rect.min.x + 3.0, rect.min.y + 13.0),
                                    egui::pos2(rect.max.x - 3.0, rect.max.y - 3.0),
                                );
                                let thumb_bg = colors.thumb_bg;
                                ui.painter().rect_filled(
                                    thumb_area,
                                    2.0,
                                    thumb_bg,
                                );
                                if let Some(border_col) = colors.thumb_border {
                                    ui.painter().rect_stroke(
                                        thumb_area,
                                        2.0,
                                        Stroke::new(1.0, border_col),
                                        egui::StrokeKind::Inside,
                                    );
                                }

                                if is_group {
                                    ui.painter().text(
                                        thumb_area.center(),
                                        egui::Align2::CENTER_CENTER,
                                        FA_FOLDER,
                                        egui::FontId::proportional(14.0),
                                        colors.clip_hdr_text,
                                    );
                                } else {
                                    let tex_opt = renderer
                                        .layer_texture(layer_idx)
                                        .or_else(|| renderer.atlas_texture());
                                    if let Some(tex) = tex_opt {
                                        let uv = CanvasRenderer::frame_uv(project, idx);
                                        let fw = project.metadata.frame_width.max(1) as f32;
                                        let fh = project.metadata.frame_height.max(1) as f32;
                                        let scale = (thumb_area.width() / fw)
                                            .min(thumb_area.height() / fh)
                                            .max(0.01);
                                        let img_size = Vec2::new(fw * scale, fh * scale);
                                        let img_rect =
                                            egui::Rect::from_center_size(thumb_area.center(), img_size);
                                        let base_a = if effective_visible { 255.0 } else { 90.0 };
                                        let tint_a = (base_a * cel_opacity).round().clamp(16.0, 255.0) as u8;
                                        let tint = if layer_visible && tint_a == 255 {
                                            Color32::WHITE
                                        } else {
                                            Color32::from_rgba_unmultiplied(255, 255, 255, tint_a)
                                        };
                                        ui.painter().image(tex.id(), img_rect, uv, tint);
                                    }
                                    if cel_opacity < 0.999 {
                                        let pct_text = format!("{}%", (cel_opacity * 100.0).round() as u32);
                                        ui.painter().text(
                                            egui::pos2(thumb_area.min.x + 2.0, thumb_area.max.y - 1.0),
                                            egui::Align2::LEFT_BOTTOM,
                                            pct_text,
                                            egui::FontId::proportional(8.5),
                                            Color32::from_rgb(245, 200, 90),
                                        );
                                    }
                                }

                                // Playhead vertical line across all tracks
                                if is_playhead {
                                    let px = rect.center().x;
                                    ui.painter().line_segment(
                                        [
                                            egui::pos2(px, rect.min.y),
                                            egui::pos2(px, rect.max.y),
                                        ],
                                        Stroke::new(
                                            1.5,
                                            Color32::from_rgba_unmultiplied(235, 65, 55, 190),
                                        ),
                                    );
                                }

                                // Clip border stroke
                                let border_color = if is_active_cell {
                                    colors.clip_border_active_cell
                                } else if is_active_frame {
                                    colors.clip_border_active_frame
                                } else {
                                    colors.clip_border
                                };
                                ui.painter().rect_stroke(
                                    rect,
                                    3.0,
                                    Stroke::new(
                                        if is_active_cell { 2.0 } else { 1.0 },
                                        border_color,
                                    ),
                                    egui::StrokeKind::Inside,
                                );

                                if layer_locked {
                                    ui.painter().text(
                                        egui::pos2(rect.max.x - 4.0, rect.max.y - 3.0),
                                        egui::Align2::RIGHT_BOTTOM,
                                        FA_LOCK,
                                        egui::FontId::proportional(9.0),
                                        Color32::from_rgba_unmultiplied(240, 180, 90, 180),
                                    );
                                }

                                let popup_id =
                                    ui.make_persistent_id(("frame_popup_menu", layer_idx, idx));
                                if is_active_cell && should_scroll_to_active {
                                    resp.scroll_to_me(Some(egui::Align::Center));
                                }
                                let resp =
                                    resp.on_hover_text(i18n.tr("tooltip.timeline_frame_menu"));
                                if resp.clicked() {
                                    deferred_select_layer = Some(layer_idx);
                                    project.active_frame = idx;
                                    preview.current_frame = idx;
                                } else if resp.secondary_clicked() {
                                    deferred_select_layer = Some(layer_idx);
                                    project.active_frame = idx;
                                    preview.current_frame = idx;
                                    egui::Popup::toggle_id(ui.ctx(), popup_id);
                                }

                                egui::Popup::new(popup_id, ui.ctx().clone(), &resp, ui.layer_id())
                                    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                                    .open_memory(None)
                                    .show(|ui| {
                                        ui.style_mut().wrap_mode =
                                            Some(egui::TextWrapMode::Extend);
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "V{} — {} #{}",
                                                layer_idx + 1,
                                                i18n.tr("timeline.frame"),
                                                idx + 1
                                            ))
                                            .strong()
                                            .color(ui.visuals().text_color()),
                                        );
                                        ui.separator();
                                        if !is_group && layer_idx < project.metadata.layers.len() {
                                            let cur_op = project.metadata.layers[layer_idx].cel_opacity(idx);
                                            let mut cel_pct = (cur_op * 100.0).round() as i32;
                                            let mut reset_cel_op = false;
                                            let mut changed_cel_op = false;
                                            ui.horizontal(|ui| {
                                                ui.label(i18n.tr("timeline.cel_opacity"));
                                                let cel_resp = ui
                                                    .add(
                                                        egui::DragValue::new(&mut cel_pct)
                                                            .range(0..=100)
                                                            .suffix("%"),
                                                    )
                                                    .on_hover_text(i18n.tr("tooltip.cel_opacity"));
                                                if cel_resp.drag_started()
                                                    || (cel_resp.changed() && !cel_resp.dragged())
                                                {
                                                    history.push(project.current_snapshot());
                                                }
                                                if cel_resp.changed() {
                                                    changed_cel_op = true;
                                                }
                                                if cur_op < 0.999 && ui.small_button("100%").clicked() {
                                                    history.push(project.current_snapshot());
                                                    reset_cel_op = true;
                                                }
                                            });
                                            if reset_cel_op {
                                                if let Some(layer_meta) =
                                                    project.metadata.layers.get_mut(layer_idx)
                                                {
                                                    layer_meta.set_cel_opacity(idx, 1.0);
                                                    project.canvas_dirty = true;
                                                    project.has_unsaved_changes = true;
                                                }
                                            } else if changed_cel_op {
                                                if let Some(layer_meta) =
                                                    project.metadata.layers.get_mut(layer_idx)
                                                {
                                                    layer_meta.set_cel_opacity(
                                                        idx,
                                                        (cel_pct as f32 / 100.0).clamp(0.0, 1.0),
                                                    );
                                                    project.canvas_dirty = true;
                                                    project.has_unsaved_changes = true;
                                                }
                                            }
                                            ui.separator();
                                        }
                                        if ui
                                            .button(format!(
                                                "{FA_IMPORT} {}",
                                                i18n.tr("timeline.import_frame")
                                            ))
                                            .clicked()
                                        {
                                            actions.trigger_import_single_frame = Some(idx);
                                            ui.close();
                                        }
                                        if ui
                                            .button(format!(
                                                "{FA_EXPORT} {}",
                                                i18n.tr("timeline.export_frame")
                                            ))
                                            .clicked()
                                        {
                                            actions.trigger_export_single_frame = Some(idx);
                                            ui.close();
                                        }
                                        ui.separator();
                                        if ui
                                            .button(format!(
                                                "{FA_COPY} {}",
                                                i18n.tr("timeline.dup_frame")
                                            ))
                                            .clicked()
                                        {
                                            deferred_dup = Some(idx);
                                            ui.close();
                                        }
                                        if ui
                                            .button(format!(
                                                "{FA_MAGIC_WAND} {}",
                                                i18n.tr("timeline.inbetween_frame")
                                            ))
                                            .clicked()
                                        {
                                            actions.trigger_inbetween_modal = Some(idx);
                                            ui.close();
                                        }
                                        if total_frames > 1
                                            && ui
                                                .button(format!(
                                                    "{FA_GLOBE} {}",
                                                    i18n.tr("timeline.inbetween_all")
                                                ))
                                                .clicked()
                                        {
                                            actions.trigger_inbetween_all_modal = true;
                                            ui.close();
                                        }
                                        if ui
                                            .button(format!(
                                                "{FA_PLUS} {}",
                                                i18n.tr("timeline.add_frame")
                                            ))
                                            .clicked()
                                        {
                                            deferred_insert = Some(idx);
                                            ui.close();
                                        }
                                        if ui
                                            .button(format!(
                                                "{FA_COPY} {}",
                                                i18n.tr("timeline.create_linked_frame")
                                            ))
                                            .clicked()
                                        {
                                            deferred_create_linked = Some(idx);
                                            ui.close();
                                        }
                                        if is_linked {
                                            if ui
                                                .button(format!(
                                                    "{FA_CLOSE} {}",
                                                    i18n.tr("timeline.unlink_frame")
                                                ))
                                                .clicked()
                                            {
                                                deferred_unlink = Some(idx);
                                                ui.close();
                                            }
                                        } else if total_frames > 1 {
                                            ui.menu_button(
                                                format!(
                                                    "{FA_TAG} {}",
                                                    i18n.tr("timeline.link_to_frame")
                                                ),
                                                |ui| {
                                                    for o in 0..total_frames {
                                                        if o != idx
                                                            && ui
                                                                .button(format!(
                                                                    "{} #{}",
                                                                    i18n.tr("timeline.frame"),
                                                                    o + 1
                                                                ))
                                                                .clicked()
                                                        {
                                                            deferred_link_to = Some((idx, o));
                                                            ui.close();
                                                        }
                                                    }
                                                },
                                            );
                                        }
                                        if idx > 0
                                            && ui
                                                .button(format!(
                                                    "{FA_STEP_PREV} {}",
                                                    i18n.tr("timeline.move_earlier")
                                                ))
                                                .on_hover_text(
                                                    i18n.tr("tooltip.timeline_move_left"),
                                                )
                                                .clicked()
                                        {
                                            deferred_swap = Some((idx, idx - 1));
                                            ui.close();
                                        }
                                        if idx + 1 < total_frames
                                            && ui
                                                .button(format!(
                                                    "{FA_STEP_NEXT} {}",
                                                    i18n.tr("timeline.move_later")
                                                ))
                                                .on_hover_text(
                                                    i18n.tr("tooltip.timeline_move_right"),
                                                )
                                                .clicked()
                                        {
                                            deferred_swap = Some((idx, idx + 1));
                                            ui.close();
                                        }
                                        if total_frames > 1 {
                                            ui.separator();
                                            if ui
                                                .button(
                                                    egui::RichText::new(format!(
                                                        "{FA_TRASH} {}",
                                                        i18n.tr("timeline.del_frame")
                                                    ))
                                                    .color(Color32::from_rgb(235, 110, 110)),
                                                )
                                                .clicked()
                                            {
                                                actions.request_delete_frame = Some(idx);
                                                ui.close();
                                            }
                                        }
                                    },
                                );
                            }
                        });
                    }
                    // Smart mouse-wheel scrolling inside the timeline ScrollArea:
                    // if vertical tracks fit (or Shift is held), vertical wheel scrolls horizontally across frames.
                    if let Some(hover_pos) = ui.input(|i| i.pointer.hover_pos()) {
                        let view_rect = ui.clip_rect();
                        if view_rect.contains(hover_pos) {
                            let wheel_delta = ui.input(|i| i.smooth_scroll_delta);
                            let shift_held = ui.input(|i| i.modifiers.shift);
                            let can_scroll_v =
                                ui.min_rect().height() > view_rect.height() + 2.0;
                            if wheel_delta.y != 0.0 && (!can_scroll_v || shift_held) {
                                ui.scroll_with_delta(Vec2::new(wheel_delta.y, 0.0));
                            }
                        }
                    }
                });

            if let Some(target_layer) = deferred_select_layer {
                project.set_active_layer(target_layer);
            }
            if deferred_add_layer {
                history.push(project.current_snapshot());
                let new_num = project.metadata.layers.len() + 1;
                project.add_layer(format!("{} {}", i18n.tr("timeline.layer_default"), new_num));
            }
            if deferred_add_group {
                history.push(project.current_snapshot());
                let grp_num = project.metadata.layers.iter().filter(|l| l.is_group).count() + 1;
                project.add_layer_group(format!("{} {}", i18n.tr("timeline.group_default"), grp_num));
            }
            if let Some(l_idx) = deferred_indent_layer {
                let snap = project.current_snapshot();
                if project.indent_layer(l_idx) {
                    history.push(snap);
                }
            }
            if let Some(l_idx) = deferred_outdent_layer {
                let snap = project.current_snapshot();
                if project.outdent_layer(l_idx) {
                    history.push(snap);
                }
            }
            if let Some(l_idx) = deferred_dup_layer {
                history.push(project.current_snapshot());
                project.duplicate_layer(l_idx);
            }
            if let Some(l_idx) = deferred_merge_layer {
                let snap = project.current_snapshot();
                if project.merge_layer_down(l_idx) {
                    history.push(snap);
                }
            }
            if let Some((la, lb)) = deferred_swap_layers {
                let snap = project.current_snapshot();
                let moved = if lb < la {
                    project.move_layer_up(la)
                } else {
                    project.move_layer_down(la)
                };
                if moved {
                    history.push(snap);
                }
            }

            if let Some(idx) = deferred_dup {
                history.push(project.current_snapshot());
                project.duplicate_frame_at(idx);
            }
            if let Some(idx) = deferred_insert {
                history.push(project.current_snapshot());
                project.insert_blank_frame_after(idx);
            }
            if let Some(idx) = deferred_create_linked {
                history.push(project.current_snapshot());
                project.create_linked_frame_after(idx);
            }
            if let Some(idx) = deferred_unlink {
                history.push(project.current_snapshot());
                project.unlink_frame(idx);
            }
            if let Some((src, tgt)) = deferred_link_to {
                history.push(project.current_snapshot());
                project.link_frame_to(src, tgt);
            }
            if let Some((a, b)) = deferred_swap {
                let snap = project.current_snapshot();
                if project.swap_frames(a, b) {
                    history.push(snap);
                }
            }
        });

    actions
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canvas::renderer::CanvasRenderer;
    use crate::history::command::HistoryStack;
    use crate::model::metadata::ProjectMetadata;
    use crate::model::project::Project;

    #[test]
    fn test_bottom_dock_horizontal_scroll_render() {
        let ctx = egui::Context::default();
        let i18n = I18n::new(crate::i18n::Language::Russian);
        let meta = ProjectMetadata::new_config("scroll_test".to_string(), 16, 16, 20, 1, None);
        let mut proj = Project::new(meta);
        let mut history = HistoryStack::default();
        let mut preview = PreviewState::default();
        let renderer = CanvasRenderer::default();

        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let actions = show_bottom_dock(
                ui,
                &i18n,
                &mut proj,
                &mut history,
                &mut preview,
                &renderer,
                AppTheme::StudioDark,
            );
            assert!(actions.request_delete_frame.is_none());
        });
        output.textures_delta.clear();
    }

    #[test]
    fn test_bottom_dock_light_theme_render() {
        let ctx = egui::Context::default();
        ctx.set_visuals(egui::Visuals::light());
        let i18n = I18n::new(crate::i18n::Language::English);
        let meta = ProjectMetadata::new_config("light_test".to_string(), 16, 16, 5, 2, None);
        let mut proj = Project::new(meta);
        let mut history = HistoryStack::default();
        let mut preview = PreviewState::default();
        let renderer = CanvasRenderer::default();

        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let actions = show_bottom_dock(
                ui,
                &i18n,
                &mut proj,
                &mut history,
                &mut preview,
                &renderer,
                AppTheme::StudioLight,
            );
            assert!(actions.request_delete_frame.is_none());
        });
        output.textures_delta.clear();
    }

    #[test]
    fn test_bottom_dock_all_themes_render() {
        let ctx = egui::Context::default();
        let i18n = I18n::new(crate::i18n::Language::English);
        let meta = ProjectMetadata::new_config("all_themes_test".to_string(), 16, 16, 4, 2, None);
        let mut proj = Project::new(meta);
        let mut history = HistoryStack::default();
        let mut preview = PreviewState::default();
        let renderer = CanvasRenderer::default();

        for theme in AppTheme::ALL {
            theme.apply(&ctx);
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                let actions = show_bottom_dock(
                    ui,
                    &i18n,
                    &mut proj,
                    &mut history,
                    &mut preview,
                    &renderer,
                    theme,
                );
                assert!(actions.request_delete_frame.is_none());
            });
            output.textures_delta.clear();
        }
    }
}
