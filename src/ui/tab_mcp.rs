use eframe::egui;
use egui_extras::{Column, TableBuilder};
use std::collections::HashSet;
use std::process::Command;

use crate::models::McpServer;

pub fn render_mcp_tab(
    ui: &mut egui::Ui,
    servers: &[McpServer],
    filter_query: &str,
    disabled_clients: &mut HashSet<String>,
) {
    let query = filter_query.to_lowercase();

    let mut all_clients: Vec<String> = servers.iter().map(|s| s.client.clone()).collect();
    all_clients.sort();
    all_clients.dedup();

    ui.horizontal_wrapped(|ui| {
        ui.label("AI Clients:");
        for client in all_clients {
            let mut is_enabled = !disabled_clients.contains(&client);
            if ui.checkbox(&mut is_enabled, &client).changed() {
                if is_enabled {
                    disabled_clients.remove(&client);
                } else {
                    disabled_clients.insert(client);
                }
            }
        }
    });

    ui.add_space(4.0);

    let filtered: Vec<&McpServer> = servers
        .iter()
        .filter(|s| {
            let matches_query = s.name.to_lowercase().contains(&query)
                || s.client.to_lowercase().contains(&query)
                || s.command.to_lowercase().contains(&query)
                || s.args.join(" ").to_lowercase().contains(&query);
            let matches_client = !disabled_clients.contains(&s.client);
            matches_query && matches_client
        })
        .collect();

    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(format!("Showing {} of {} configured MCP servers", filtered.len(), servers.len())).strong());
        ui.separator();
        ui.colored_label(
            egui::Color32::from_rgb(100, 200, 255),
            "🔌 Model Context Protocol Integrations",
        );
    });
    ui.add_space(4.0);

    if filtered.is_empty() {
        ui.vertical_centered(|ui| {
            ui.add_space(30.0);
            ui.label(egui::RichText::new("No MCP servers found for selected filters.").italics());
            ui.label(egui::RichText::new("MCP servers can be configured in Gemini/Antigravity, Claude Desktop, Cursor, Windsurf, or Cline.").weak());
        });
        return;
    }

    TableBuilder::new(ui)
        .striped(true)
        .resizable(true)
        .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
        .column(Column::initial(180.0).at_least(120.0)) // Server Name
        .column(Column::initial(160.0).at_least(100.0)) // Client
        .column(Column::initial(220.0).at_least(140.0)) // Command
        .column(Column::remainder().at_least(160.0))    // Args
        .column(Column::initial(100.0).at_least(80.0))  // Action
        .header(25.0, |mut header| {
            header.col(|ui| { ui.strong("Server Name"); });
            header.col(|ui| { ui.strong("AI Client / Host"); });
            header.col(|ui| { ui.strong("Command"); });
            header.col(|ui| { ui.strong("Arguments"); });
            header.col(|ui| { ui.strong("Config"); });
        })
        .body(|mut body| {
            for s in filtered {
                body.row(28.0, |mut row| {
                    row.col(|ui| {
                        ui.label(egui::RichText::new(&s.name).strong())
                            .on_hover_text(&s.config_path);
                    });
                    row.col(|ui| {
                        let color = match s.client.as_str() {
                            "Gemini / Antigravity" => egui::Color32::from_rgb(66, 133, 244),
                            "Claude Desktop" | "Claude Code" => egui::Color32::from_rgb(217, 119, 87),
                            "Cursor" => egui::Color32::from_rgb(59, 130, 246),
                            "Windsurf" => egui::Color32::from_rgb(16, 185, 129),
                            "VSCode (Cline)" | "VSCode (Roo Code)" => egui::Color32::from_rgb(249, 115, 22),
                            _ => egui::Color32::from_rgb(147, 51, 234),
                        };
                        ui.colored_label(color, &s.client);
                    });
                    row.col(|ui| {
                        ui.monospace(&s.command).on_hover_text(&s.command);
                    });
                    row.col(|ui| {
                        let args_str = if s.args.is_empty() {
                            "—".to_string()
                        } else {
                            s.args.join(" ")
                        };
                        ui.monospace(&args_str).on_hover_text(&args_str);
                    });
                    row.col(|ui| {
                        if ui.button("📄 Config").on_hover_text("Open config directory").clicked() {
                            if let Some(parent) = std::path::Path::new(&s.config_path).parent() {
                                let _ = Command::new("explorer").arg(parent).spawn();
                            }
                        }
                    });
                });
            }
        });
}
