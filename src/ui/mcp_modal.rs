use crate::i18n::I18n;
use crate::io::mcp_server::{
    mcp_client_config_json, McpLogEntry, McpServerHandle, DEFAULT_MCP_PORT,
};
use crate::theme::{FA_CLOSE, FA_PLAY};
use egui::{Color32, Context, RichText, Window};

pub enum McpUiAction {
    Start { port: u16, auth_token: String },
    Stop,
}

pub struct McpModalState {
    pub open: bool,
    pub port: u16,
    pub auth_token: String,
    pub status_msg: String,
    pub error_msg: String,
    pub logs: Vec<McpLogEntry>,
}

impl Default for McpModalState {
    fn default() -> Self {
        Self {
            open: false,
            port: DEFAULT_MCP_PORT,
            auth_token: String::new(),
            status_msg: String::new(),
            error_msg: String::new(),
            logs: Vec::new(),
        }
    }
}

impl McpModalState {
    pub fn push_logs(&mut self, incoming: Vec<McpLogEntry>) {
        if incoming.is_empty() {
            return;
        }
        self.logs.extend(incoming);
        const MAX_LOGS: usize = 50;
        if self.logs.len() > MAX_LOGS {
            let drain = self.logs.len() - MAX_LOGS;
            self.logs.drain(0..drain);
        }
    }

    pub fn show(
        &mut self,
        ctx: &Context,
        i18n: &I18n,
        server: Option<&McpServerHandle>,
    ) -> Option<McpUiAction> {
        if !self.open {
            return None;
        }

        let mut action = None;
        let mut window_open = self.open;
        let is_running = server.is_some();
        let active_port = server.map(|s| s.port()).unwrap_or(self.port);

        Window::new(i18n.tr("modal.mcp.title"))
            .open(&mut window_open)
            .collapsible(false)
            .resizable(false)
            .auto_sized()
            .max_width(520.0)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.viewport_rect().center())
            .constrain(true)
            .show(ctx, |ui| {
                ui.set_width(470.0);
                ui.label(RichText::new(i18n.tr("modal.mcp.desc")).weak());
                ui.add_space(6.0);

                if !McpServerHandle::is_supported() {
                    ui.colored_label(
                        Color32::from_rgb(235, 175, 70),
                        i18n.tr("modal.mcp.desktop_only"),
                    );
                    return;
                }

                // Status badge
                ui.horizontal(|ui| {
                    ui.label(i18n.tr("modal.mcp.status"));
                    if is_running {
                        ui.colored_label(
                            Color32::from_rgb(95, 220, 120),
                            format!(
                                "● {} (http://127.0.0.1:{active_port}/mcp)",
                                i18n.tr("modal.mcp.running")
                            ),
                        );
                    } else {
                        ui.label(
                            RichText::new(format!("○ {}", i18n.tr("modal.mcp.stopped"))).weak(),
                        );
                    }
                });
                ui.add_space(4.0);

                // Port & optional Bearer token
                egui::Grid::new("mcp_settings_grid")
                    .num_columns(2)
                    .spacing([8.0, 4.0])
                    .show(ui, |ui| {
                        ui.label(i18n.tr("modal.mcp.port"));
                        ui.add_enabled(
                            !is_running,
                            egui::DragValue::new(&mut self.port).range(1024..=65535),
                        );
                        ui.end_row();

                        ui.label(i18n.tr("modal.mcp.token"));
                        ui.add_enabled(
                            !is_running,
                            egui::TextEdit::singleline(&mut self.auth_token)
                                .desired_width(240.0)
                                .hint_text(i18n.tr("modal.mcp.token_hint")),
                        );
                        ui.end_row();
                    });

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if is_running {
                        if ui
                            .button(format!("{} {}", FA_CLOSE, i18n.tr("modal.mcp.stop")))
                            .clicked()
                        {
                            self.error_msg.clear();
                            self.status_msg.clear();
                            action = Some(McpUiAction::Stop);
                        }
                    } else if ui
                        .button(format!("{} {}", FA_PLAY, i18n.tr("modal.mcp.start")))
                        .clicked()
                    {
                        self.error_msg.clear();
                        self.status_msg.clear();
                        action = Some(McpUiAction::Start {
                            port: self.port,
                            auth_token: self.auth_token.trim().to_string(),
                        });
                    }

                    if ui.button(i18n.tr("modal.mcp.copy_config")).clicked() {
                        ctx.copy_text(mcp_client_config_json(active_port));
                        self.status_msg = i18n.tr("modal.mcp.copied_config").to_string();
                    }
                });

                if !self.error_msg.is_empty() {
                    ui.colored_label(Color32::from_rgb(240, 95, 95), &self.error_msg);
                }
                if !self.status_msg.is_empty() {
                    ui.colored_label(Color32::from_rgb(110, 215, 130), &self.status_msg);
                }

                ui.separator();
                ui.label(RichText::new(i18n.tr("modal.mcp.tools_list")).strong());
                ui.label(
                    RichText::new(
                        "40 tools: new_project · render_frame_png · render_spritesheet_png · draw_pixel_grid · draw_line/rect/ellipse · flood_fill · layers · frames · palettes · filters · proc_anim · inbetween · pivot · undo/redo · export_asset",
                    )
                    .small()
                    .monospace()
                    .weak(),
                );

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(i18n.tr("modal.mcp.log")).strong());
                    if !self.logs.is_empty()
                        && ui.small_button(i18n.tr("modal.mcp.clear_log")).clicked()
                    {
                        self.logs.clear();
                    }
                });

                egui::Frame::group(ui.style()).show(ui, |ui| {
                    egui::ScrollArea::vertical()
                        .max_height(120.0)
                        .stick_to_bottom(true)
                        .show(ui, |ui| {
                            ui.set_min_width(440.0);
                            if self.logs.is_empty() {
                                ui.label(
                                    RichText::new(i18n.tr("modal.mcp.no_logs")).small().weak(),
                                );
                            } else {
                                for entry in &self.logs {
                                    let col = if entry.ok {
                                        Color32::from_rgb(120, 210, 140)
                                    } else {
                                        Color32::from_rgb(240, 110, 110)
                                    };
                                    ui.horizontal(|ui| {
                                        ui.colored_label(col, &entry.method);
                                        ui.label(RichText::new(&entry.detail).small().weak());
                                    });
                                }
                            }
                        });
                });
            });

        if !window_open {
            self.open = false;
        }

        action
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{I18n, Language};

    #[test]
    fn test_mcp_modal_layout_compact_and_vertical() {
        let ctx = Context::default();
        let i18n = I18n::new(Language::En);
        let mut modal = McpModalState {
            open: true,
            ..Default::default()
        };

        let raw_input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::Vec2::new(1280.0, 800.0),
            )),
            ..Default::default()
        };

        let mut win_rect = egui::Rect::NOTHING;
        for _ in 0..2 {
            let mut out = ctx.run_ui(raw_input.clone(), |ui| {
                let _ = modal.show(ui.ctx(), &i18n, None);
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
            win_rect.width() <= 540.0 && win_rect.width() >= 380.0,
            "MCP modal width should be compact (380..=540px), got {}",
            win_rect.width()
        );
        assert!(
            win_rect.height() <= 580.0 && win_rect.height() >= 240.0,
            "MCP modal height should be compact (240..=580px), got {}",
            win_rect.height()
        );
    }
}
