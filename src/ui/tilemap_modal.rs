use crate::canvas::overlays::draw_preview_background;
use crate::canvas::viewport::BackgroundMode;
use crate::i18n::I18n;
use crate::model::project::Project;
use crate::model::tilemap::{TileCell, TileTransform, Tilemap};
use crate::theme::{FA_CHECK, FA_CLOSE, FA_FLIP_H, FA_FLIP_V, FA_PLUS, FA_RESET, FA_ROTATE_90};
use crate::ui::phase1_modals::{
    draw_fitted_texture, extract_frame_from_project, fit_texture_rect, update_nearest_texture,
};
use egui::{Color32, Context, Pos2, Rect, RichText, Sense, Stroke, TextureHandle, Vec2, Window};
use image::RgbaImage;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileEditMode {
    Tiles,
    Pixels,
}

pub enum TilemapApplyAction {
    BakePixels {
        image: RgbaImage,
        bake_to_new_layer: bool,
    },
    BakeTilesetSheet {
        sheet: RgbaImage,
    },
}

pub struct TilemapModalState {
    pub open: bool,
    pub edit_mode: TileEditMode,
    pub tile_size: u32,
    pub selected_tile: u32,
    pub brush_transform: TileTransform,
    pub paint_color: [u8; 3],
    pub show_grid: bool,
    pub match_symmetries: bool,
    pub bake_to_new_layer: bool,
    pub status_msg: String,
    tilemap: Option<Tilemap>,
    source_key: Option<(usize, usize, u32, u32)>,
    preview_tex: Option<TextureHandle>,
    preview_rev: u64,
    tile_textures: Vec<TextureHandle>,
    tiles_tex_rev: u64,
}

impl Default for TilemapModalState {
    fn default() -> Self {
        Self {
            open: false,
            edit_mode: TileEditMode::Tiles,
            tile_size: 16,
            selected_tile: 1,
            brush_transform: TileTransform::default(),
            paint_color: [255, 255, 255],
            show_grid: true,
            match_symmetries: true,
            bake_to_new_layer: false,
            status_msg: String::new(),
            tilemap: None,
            source_key: None,
            preview_tex: None,
            preview_rev: 0,
            tile_textures: Vec::new(),
            tiles_tex_rev: 0,
        }
    }
}

impl TilemapModalState {
    pub fn open_fresh(&mut self, fg_color: [u8; 4]) {
        self.open = true;
        self.paint_color = [fg_color[0], fg_color[1], fg_color[2]];
        self.status_msg.clear();
        self.tilemap = None;
        self.source_key = None;
        self.preview_rev = 0;
        self.tiles_tex_rev = 0;
    }

    fn rebuild_from_source(&mut self, project: &Project, source: &RgbaImage) {
        let tm = Tilemap::from_image(
            source,
            self.tile_size,
            self.tile_size,
            true,
            self.match_symmetries,
        );
        self.selected_tile = if tm.tileset.tiles.len() > 1 { 1 } else { 0 };
        self.tilemap = Some(tm);
        self.source_key = Some((
            project.active_frame,
            project.metadata.active_layer,
            project.metadata.frame_width,
            project.metadata.frame_height,
        ));
        self.preview_rev = 0;
        self.tiles_tex_rev = 0;
    }

    fn sync_textures(&mut self, ctx: &Context, frame_w: u32, frame_h: u32) {
        let Some(tm) = &self.tilemap else {
            return;
        };
        if self.preview_rev != tm.revision || self.preview_tex.is_none() {
            let img = tm.to_image(frame_w.max(1), frame_h.max(1));
            update_nearest_texture(ctx, &mut self.preview_tex, "tilemap_preview", &img);
            self.preview_rev = tm.revision;
        }
        if self.tiles_tex_rev != tm.revision || self.tile_textures.len() != tm.tileset.tiles.len() {
            self.tile_textures.clear();
            for (idx, tile) in tm.tileset.tiles.iter().enumerate() {
                let mut slot = None;
                update_nearest_texture(ctx, &mut slot, &format!("tilemap_tile_{idx}"), tile);
                if let Some(tex) = slot {
                    self.tile_textures.push(tex);
                }
            }
            self.tiles_tex_rev = tm.revision;
        }
    }

    pub fn show(
        &mut self,
        ctx: &Context,
        i18n: &I18n,
        project: &Project,
        bg: (BackgroundMode, [u8; 4]),
    ) -> Option<TilemapApplyAction> {
        if !self.open {
            return None;
        }

        let mut action = None;
        let mut window_open = self.open;
        let mut close_requested = false;

        let source = extract_frame_from_project(project, project.active_frame);
        let key = (
            project.active_frame,
            project.metadata.active_layer,
            project.metadata.frame_width,
            project.metadata.frame_height,
        );
        if self.tilemap.is_none() || self.source_key != Some(key) {
            self.rebuild_from_source(project, &source);
        }

        let fw = project.metadata.frame_width.max(1);
        let fh = project.metadata.frame_height.max(1);
        self.sync_textures(ctx, fw, fh);

        Window::new(i18n.tr("modal.tilemap.title"))
            .open(&mut window_open)
            .collapsible(false)
            .resizable(false)
            .auto_sized()
            .max_width(840.0)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.viewport_rect().center())
            .constrain(true)
            .show(ctx, |ui| {
                ui.horizontal_top(|ui| {
                    // Left column: 400x400 interactive tilemap/pixel canvas
                    ui.vertical(|ui| {
                        ui.set_width(400.0);

                        ui.horizontal(|ui| {
                            if ui
                                .selectable_label(
                                    self.edit_mode == TileEditMode::Tiles,
                                    i18n.tr("modal.tilemap.mode.tiles"),
                                )
                                .clicked()
                            {
                                self.edit_mode = TileEditMode::Tiles;
                            }
                            if ui
                                .selectable_label(
                                    self.edit_mode == TileEditMode::Pixels,
                                    i18n.tr("modal.tilemap.mode.pixels"),
                                )
                                .clicked()
                            {
                                self.edit_mode = TileEditMode::Pixels;
                            }
                            ui.add_space(10.0);
                            ui.checkbox(&mut self.show_grid, i18n.tr("modal.tilemap.show_grid"));
                        });
                        ui.add_space(4.0);

                        let preview_size = Vec2::new(400.0, 400.0);
                        let (rect, resp) =
                            ui.allocate_exact_size(preview_size, Sense::click_and_drag());
                        let painter = ui.painter_at(rect);
                        draw_preview_background(&painter, rect, bg.0, bg.1, 10.0);

                        let tex_rect = if let Some(tex) = &self.preview_tex {
                            draw_fitted_texture(&painter, rect, tex);
                            fit_texture_rect(rect, tex)
                        } else {
                            rect
                        };

                        if let Some(tm) = &mut self.tilemap {
                            let tw = tm.tileset.tile_width as f32;
                            let th = tm.tileset.tile_height as f32;
                            let scale_x = tex_rect.width() / fw as f32;
                            let scale_y = tex_rect.height() / fh as f32;

                            // Draw tile grid overlay
                            if self.show_grid {
                                let grid_stroke =
                                    Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 70));
                                for c in 0..=tm.grid_cols {
                                    let x = tex_rect.left() + (c as f32 * tw) * scale_x;
                                    if x <= tex_rect.right() + 0.5 {
                                        painter.line_segment(
                                            [Pos2::new(x, tex_rect.top()), Pos2::new(x, tex_rect.bottom())],
                                            grid_stroke,
                                        );
                                    }
                                }
                                for r in 0..=tm.grid_rows {
                                    let y = tex_rect.top() + (r as f32 * th) * scale_y;
                                    if y <= tex_rect.bottom() + 0.5 {
                                        painter.line_segment(
                                            [Pos2::new(tex_rect.left(), y), Pos2::new(tex_rect.right(), y)],
                                            grid_stroke,
                                        );
                                    }
                                }
                            }

                            // Hover highlight & pointer interaction
                            if let Some(pos) = resp.hover_pos() {
                                if tex_rect.contains(pos) {
                                    let px = ((pos.x - tex_rect.left()) / scale_x).floor().max(0.0) as u32;
                                    let py = ((pos.y - tex_rect.top()) / scale_y).floor().max(0.0) as u32;
                                    let col = px / tm.tileset.tile_width;
                                    let row = py / tm.tileset.tile_height;
                                    if col < tm.grid_cols && row < tm.grid_rows {
                                        let cell_min = Pos2::new(
                                            tex_rect.left() + (col as f32 * tw) * scale_x,
                                            tex_rect.top() + (row as f32 * th) * scale_y,
                                        );
                                        let cell_max = Pos2::new(
                                            (cell_min.x + tw * scale_x).min(tex_rect.right()),
                                            (cell_min.y + th * scale_y).min(tex_rect.bottom()),
                                        );
                                        painter.rect_stroke(
                                            Rect::from_min_max(cell_min, cell_max),
                                            0.0,
                                            Stroke::new(1.5, Color32::from_rgb(255, 225, 70)),
                                            egui::StrokeKind::Inside,
                                        );
                                    }
                                }
                            }

                            if let Some(pos) = resp.interact_pointer_pos() {
                                if tex_rect.contains(pos) {
                                    let px = (((pos.x - tex_rect.left()) / scale_x)
                                        .floor()
                                        .clamp(0.0, (fw - 1) as f32))
                                        as u32;
                                    let py = (((pos.y - tex_rect.top()) / scale_y)
                                        .floor()
                                        .clamp(0.0, (fh - 1) as f32))
                                        as u32;
                                    let col = px / tm.tileset.tile_width;
                                    let row = py / tm.tileset.tile_height;

                                    let primary = resp.clicked_by(egui::PointerButton::Primary)
                                        || resp.dragged_by(egui::PointerButton::Primary);
                                    let secondary = resp.clicked_by(egui::PointerButton::Secondary)
                                        || resp.dragged_by(egui::PointerButton::Secondary);
                                    let middle = resp.clicked_by(egui::PointerButton::Middle);
                                    let shift = ui.input(|i| i.modifiers.shift);

                                    match self.edit_mode {
                                        TileEditMode::Tiles => {
                                            if middle || (primary && shift) {
                                                if let Some(cell) = tm.get_cell(col, row) {
                                                    self.selected_tile = cell.tile_id;
                                                    self.brush_transform = cell.transform;
                                                }
                                            } else if primary {
                                                tm.set_cell(
                                                    col,
                                                    row,
                                                    TileCell {
                                                        tile_id: self.selected_tile,
                                                        transform: self.brush_transform,
                                                    },
                                                );
                                            } else if secondary {
                                                tm.set_cell(col, row, TileCell::default());
                                            }
                                        }
                                        TileEditMode::Pixels => {
                                            if primary {
                                                let c = self.paint_color;
                                                if let Some(tid) =
                                                    tm.paint_pixel_at_canvas(px, py, [c[0], c[1], c[2], 255])
                                                {
                                                    self.selected_tile = tid;
                                                }
                                            } else if secondary {
                                                tm.paint_pixel_at_canvas(px, py, [0, 0, 0, 0]);
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        ui.add_space(4.0);
                        let hint_key = match self.edit_mode {
                            TileEditMode::Tiles => "modal.tilemap.hint_tiles",
                            TileEditMode::Pixels => "modal.tilemap.hint_pixels",
                        };
                        ui.label(RichText::new(i18n.tr(hint_key)).small().weak());
                        if !self.status_msg.is_empty() {
                            ui.label(
                                RichText::new(&self.status_msg)
                                    .small()
                                    .color(Color32::from_rgb(120, 220, 140)),
                            );
                        }
                    });

                    ui.add_space(10.0);

                    // Right column: controls & tileset palette
                    ui.allocate_ui_with_layout(
                        Vec2::new(360.0, 0.0),
                        egui::Layout::top_down(egui::Align::LEFT),
                        |ui| {
                            // Tile size selector + Convert button
                            ui.horizontal(|ui| {
                                ui.label(i18n.tr("modal.tilemap.tile_size"));
                                for &sz in &[8u32, 16, 24, 32] {
                                    if ui
                                        .selectable_label(self.tile_size == sz, format!("{sz}x{sz}"))
                                        .clicked()
                                        && self.tile_size != sz
                                    {
                                        self.tile_size = sz;
                                        self.rebuild_from_source(project, &source);
                                        self.status_msg.clear();
                                    }
                                }
                            });

                            if ui.button(i18n.tr("modal.tilemap.reconvert")).clicked() {
                                self.rebuild_from_source(project, &source);
                                self.status_msg.clear();
                            }

                            ui.separator();

                            // Context brush controls
                            match self.edit_mode {
                                TileEditMode::Tiles => {
                                    ui.horizontal(|ui| {
                                        ui.label(i18n.tr("modal.tilemap.brush"));
                                        if ui
                                            .selectable_label(
                                                self.brush_transform.flip_h,
                                                format!("{FA_FLIP_H} H"),
                                            )
                                            .clicked()
                                        {
                                            self.brush_transform.toggle_flip_h();
                                        }
                                        if ui
                                            .selectable_label(
                                                self.brush_transform.flip_v,
                                                format!("{FA_FLIP_V} V"),
                                            )
                                            .clicked()
                                        {
                                            self.brush_transform.toggle_flip_v();
                                        }
                                        if ui
                                            .button(format!(
                                                "{FA_ROTATE_90} {}°",
                                                self.brush_transform.rot90 * 90
                                            ))
                                            .clicked()
                                        {
                                            self.brush_transform.rotate_cw();
                                        }
                                        if ui.button(FA_RESET).clicked() {
                                            self.brush_transform.reset();
                                        }
                                    });
                                }
                                TileEditMode::Pixels => {
                                    ui.horizontal(|ui| {
                                        ui.label(i18n.tr("modal.light25d.color"));
                                        ui.color_edit_button_srgb(&mut self.paint_color);
                                    });
                                }
                            }

                            ui.add_space(4.0);

                            // Tileset header + New Empty Tile
                            let tile_count = self
                                .tilemap
                                .as_ref()
                                .map(|t| t.tileset.tiles.len())
                                .unwrap_or(0);
                            ui.horizontal(|ui| {
                                ui.label(format!(
                                    "{} ({})",
                                    i18n.tr("modal.tilemap.tileset"),
                                    tile_count
                                ));
                                if ui
                                    .button(format!(
                                        "{FA_PLUS} {}",
                                        i18n.tr("modal.tilemap.new_tile")
                                    ))
                                    .clicked()
                                {
                                    if let Some(tm) = &mut self.tilemap {
                                        let id = tm.tileset.add_empty_tile();
                                        tm.revision = tm.revision.wrapping_add(1);
                                        self.selected_tile = id;
                                    }
                                }
                            });

                            // Tileset Palette Grid
                            egui::Frame::group(ui.style()).show(ui, |ui| {
                                egui::ScrollArea::vertical()
                                    .max_height(150.0)
                                    .show(ui, |ui| {
                                        let cols = 7usize;
                                        egui::Grid::new("tilemap_palette_grid")
                                            .spacing([4.0, 4.0])
                                            .show(ui, |ui| {
                                                for idx in 0..self.tile_textures.len() {
                                                    let is_sel = self.selected_tile == idx as u32;
                                                    let (trect, tresp) = ui.allocate_exact_size(
                                                        Vec2::splat(38.0),
                                                        Sense::click(),
                                                    );
                                                    let tp = ui.painter_at(trect);
                                                    draw_preview_background(&tp, trect, bg.0, bg.1, 6.0);
                                                    draw_fitted_texture(&tp, trect, &self.tile_textures[idx]);
                                                    tp.rect_stroke(
                                                        trect,
                                                        2.0,
                                                        Stroke::new(
                                                            if is_sel { 2.0 } else { 1.0 },
                                                            if is_sel {
                                                                Color32::from_rgb(255, 220, 60)
                                                            } else {
                                                                Color32::from_gray(90)
                                                            },
                                                        ),
                                                        egui::StrokeKind::Inside,
                                                    );
                                                    tp.text(
                                                        Pos2::new(trect.left() + 3.0, trect.top() + 2.0),
                                                        egui::Align2::LEFT_TOP,
                                                        format!("{idx}"),
                                                        egui::FontId::proportional(9.0),
                                                        Color32::WHITE,
                                                    );
                                                    if tresp.clicked() {
                                                        self.selected_tile = idx as u32;
                                                    }
                                                    if (idx + 1) % cols == 0 {
                                                        ui.end_row();
                                                    }
                                                }
                                            });
                                    });
                            });

                            ui.add_space(4.0);
                            // Optimization tools
                            ui.checkbox(
                                &mut self.match_symmetries,
                                i18n.tr("modal.tilemap.match_symmetries"),
                            );
                            ui.horizontal(|ui| {
                                if ui.button(i18n.tr("modal.tilemap.merge_dups")).clicked() {
                                    if let Some(tm) = &mut self.tilemap {
                                        let n = tm.merge_duplicate_tiles(self.match_symmetries);
                                        if self.selected_tile as usize >= tm.tileset.tiles.len() {
                                            self.selected_tile =
                                                (tm.tileset.tiles.len().saturating_sub(1)) as u32;
                                        }
                                        self.status_msg = format!(
                                            "{}: {n}",
                                            i18n.tr("modal.tilemap.merged_count")
                                        );
                                    }
                                }
                                if ui.button(i18n.tr("modal.tilemap.remove_unused")).clicked() {
                                    if let Some(tm) = &mut self.tilemap {
                                        let n = tm.remove_unused_tiles();
                                        if self.selected_tile as usize >= tm.tileset.tiles.len() {
                                            self.selected_tile =
                                                (tm.tileset.tiles.len().saturating_sub(1)) as u32;
                                        }
                                        self.status_msg = format!(
                                            "{}: {n}",
                                            i18n.tr("modal.tilemap.removed_count")
                                        );
                                    }
                                }
                            });

                            ui.separator();
                            ui.checkbox(
                                &mut self.bake_to_new_layer,
                                i18n.tr("modal.fire_gen.new_layer"),
                            );
                            ui.horizontal(|ui| {
                                if ui.button(i18n.tr("modal.tilemap.copy_json")).clicked() {
                                    if let Some(tm) = &self.tilemap {
                                        ctx.copy_text(tm.to_json());
                                        self.status_msg =
                                            i18n.tr("modal.tilemap.copied_json").to_string();
                                    }
                                }
                                if ui.button(i18n.tr("modal.tilemap.bake_sheet")).clicked() {
                                    if let Some(tm) = &self.tilemap {
                                        let sheet = tm.tileset.render_sheet(8);
                                        action = Some(TilemapApplyAction::BakeTilesetSheet { sheet });
                                        close_requested = true;
                                    }
                                }
                            });
                        },
                    );
                });

                ui.add_space(6.0);
                ui.separator();
                ui.horizontal(|ui| {
                    if ui
                        .button(format!("{} {}", FA_CHECK, i18n.tr("modal.tilemap.bake")))
                        .clicked()
                    {
                        if let Some(tm) = &self.tilemap {
                            let image = tm.to_image(fw, fh);
                            action = Some(TilemapApplyAction::BakePixels {
                                image,
                                bake_to_new_layer: self.bake_to_new_layer,
                            });
                            close_requested = true;
                        }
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
                        self.rebuild_from_source(project, &source);
                        self.brush_transform.reset();
                        self.status_msg.clear();
                    }
                });
            });

        if close_requested || !window_open {
            self.open = false;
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
    fn test_tilemap_modal_layout_compact_and_vertical() {
        let ctx = Context::default();
        let i18n = I18n::new(Language::En);
        let project = Project::new(ProjectMetadata::default());
        let mut modal = TilemapModalState::default();
        modal.open_fresh([255, 255, 255, 255]);

        let raw_input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                Pos2::ZERO,
                Vec2::new(1280.0, 800.0),
            )),
            ..Default::default()
        };

        let mut win_rect = Rect::NOTHING;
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
            win_rect.width() <= 860.0 && win_rect.width() >= 640.0,
            "Tilemap modal width should be compact (640..=860px), got {}",
            win_rect.width()
        );
        assert!(
            win_rect.height() <= 720.0 && win_rect.height() >= 420.0,
            "Tilemap modal height should be compact (420..=720px), got {}",
            win_rect.height()
        );
    }
}
