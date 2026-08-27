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
    mut on_inspect_server: impl FnMut(McpServer),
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

    let ready_count = filtered.iter().filter(|s| s.is_ready).count();

    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(format!("Showing {} of {} configured MCP servers", filtered.len(), servers.len())).strong());
        ui.separator();
        ui.colored_label(
            egui::Color32::from_rgb(100, 220, 140),
            format!("🟢 {} Ready", ready_count),
        );
        if ready_count < filtered.len() {
            ui.separator();
            ui.colored_label(
                egui::Color32::from_rgb(255, 100, 100),
                format!("🔴 {} Missing Executable", filtered.len() - ready_count),
            );
        }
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
        .column(Column::initial(80.0).at_least(60.0))   // Status
        .column(Column::initial(160.0).at_least(100.0)) // Server Name
        .column(Column::initial(140.0).at_least(90.0))  // Client
        .column(Column::initial(180.0).at_least(120.0)) // Command
        .column(Column::remainder().at_least(140.0))    // Args
        .column(Column::initial(120.0).at_least(90.0))  // Actions
        .header(25.0, |mut header| {
            header.col(|ui| { ui.strong("Status"); });
            header.col(|ui| { ui.strong("Server Name"); });
            header.col(|ui| { ui.strong("Host Client"); });
            header.col(|ui| { ui.strong("Command"); });
            header.col(|ui| { ui.strong("Arguments"); });
            header.col(|ui| { ui.strong("Actions"); });
        })
        .body(|mut body| {
            for s in filtered {
                body.row(28.0, |mut row| {
                    row.col(|ui| {
                        if s.is_ready {
                            ui.colored_label(egui::Color32::from_rgb(100, 220, 140), "🟢 Ready")
                                .on_hover_text(&s.health_note);
                        } else {
                            ui.colored_label(egui::Color32::from_rgb(255, 100, 100), "🔴 Missing")
                                .on_hover_text(&s.health_note);
                        }
                    });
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
                        ui.horizontal(|ui| {
                            if ui.button("🔍 Inspect").on_hover_text("View environment variables and test server").clicked() {
                                on_inspect_server((*s).clone());
                            }
                            if ui.button("📄").on_hover_text("Open config directory").clicked() {
                                if let Some(parent) = std::path::Path::new(&s.config_path).parent() {
                                    let _ = Command::new("explorer").arg(parent).spawn();
                                }
                            }
                        });
                    });
                });
            }
        });
}

pub fn render_mcp_inspector_modal(
    ctx: &egui::Context,
    server: &McpServer,
    test_output: &Option<String>,
    is_testing: bool,
    on_test_launch: impl FnOnce(),
    on_close: impl FnOnce(),
) {
    let mut close = false;
    let mut trigger_test = false;

    egui::Window::new(format!("🔌 MCP Server: {}", server.name))
        .collapsible(false)
        .resizable(true)
        .default_size(egui::vec2(540.0, 420.0))
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("Host Client:");
                ui.strong(&server.client);
                ui.separator();
                ui.label("Status:");
                if server.is_ready {
                    ui.colored_label(egui::Color32::from_rgb(100, 220, 140), "🟢 Executable Ready");
                } else {
                    ui.colored_label(egui::Color32::from_rgb(255, 100, 100), "🔴 Missing Executable");
                }
            });

            ui.add_space(6.0);
            ui.label(egui::RichText::new(&server.health_note).weak());

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(4.0);

            ui.label(egui::RichText::new("Command & Arguments:").strong());
            ui.monospace(format!("{} {}", server.command, server.args.join(" ")));

            ui.add_space(8.0);
            ui.label(egui::RichText::new("Config File:").strong());
            ui.monospace(&server.config_path);

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(4.0);

            ui.label(egui::RichText::new("Environment Variables:").strong());
            if let Some(env_map) = &server.env {
                if env_map.is_empty() {
                    ui.label(egui::RichText::new("No custom environment variables defined.").italics());
                } else {
                    egui::Grid::new("mcp_env_grid")
                        .striped(true)
                        .spacing([12.0, 4.0])
                        .show(ui, |ui| {
                            ui.strong("Variable");
                            ui.strong("Value");
                            ui.end_row();

                            for (k, v) in env_map {
                                ui.monospace(k);
                                // Mask secret-like tokens
                                let display_val = if k.to_lowercase().contains("token") || k.to_lowercase().contains("key") || k.to_lowercase().contains("secret") {
                                    if v.len() > 8 {
                                        format!("{}••••••••", &v[..4])
                                    } else {
                                        "••••••••".to_string()
                                    }
                                } else {
                                    v.clone()
                                };
                                ui.monospace(display_val);
                                ui.end_row();
                            }
                        });
                }
            } else {
                ui.label(egui::RichText::new("No custom environment variables defined.").italics());
            }

            ui.add_space(10.0);
            ui.separator();
            ui.add_space(6.0);

            ui.horizontal(|ui| {
                if is_testing {
                    ui.spinner();
                    ui.label("Running test execution...");
                } else if ui.button("⚡ Test Launch / Handshake").clicked() {
                    trigger_test = true;
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Close").clicked() {
                        close = true;
                    }
                });
            });

            if let Some(output) = test_output {
                ui.add_space(8.0);
                ui.label(egui::RichText::new("Test Execution Output:").strong());
                egui::ScrollArea::vertical()
                    .max_height(140.0)
                    .show(ui, |ui| {
                        ui.monospace(output);
                    });
            }
        });

    if trigger_test {
        on_test_launch();
    }
    if close {
        on_close();
    }
}
