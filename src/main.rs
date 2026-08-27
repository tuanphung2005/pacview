#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use std::collections::HashSet;
use std::sync::mpsc::{channel, Receiver};
use std::thread;

mod ai_skills;
mod config;
mod managers;
mod mcp;
mod models;
mod ui;

use config::{load_config, save_config, AppConfig};
use models::{AiSkill, AppTab, ConfirmTarget, McpServer, Package, SortColumn};
use ui::modal_confirm::ConfirmModalAction;

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1060.0, 700.0])
            .with_min_inner_size([760.0, 500.0])
            .with_title("PacView - Universal System & AI Environment Manager"),
        ..Default::default()
    };

    eframe::run_native(
        "PacView",
        options,
        Box::new(|cc| {
            let mut app = PacViewApp::default();
            app.start_full_scan(cc.egui_ctx.clone());
            Box::new(app)
        }),
    )
}

struct PacViewApp {
    active_tab: AppTab,
    filter_query: String,
    config: AppConfig,

    // Data lists
    packages: Vec<Package>,
    skills: Vec<AiSkill>,
    mcp_servers: Vec<McpServer>,

    // Loading flags
    is_scanning_packages: bool,
    is_scanning_skills: bool,
    is_scanning_mcp: bool,
    uninstalling_id: Option<String>,
    error_message: Option<String>,

    // Receivers
    rx_packages: Option<Receiver<Vec<Package>>>,
    rx_skills: Option<Receiver<Vec<AiSkill>>>,
    rx_mcp: Option<Receiver<Vec<McpServer>>>,
    rx_uninstall: Option<Receiver<Result<(), String>>>,

    // Filters
    disabled_package_sources: HashSet<String>,
    disabled_skill_providers: HashSet<String>,
    disabled_mcp_clients: HashSet<String>,

    // Sorting (Packages)
    sort_column: SortColumn,
    sort_ascending: bool,

    // Dialogs
    confirm_dialog: Option<ConfirmTarget>,
    show_settings: bool,

    // Settings form inputs
    new_manager_name: String,
    new_manager_list: String,
    new_manager_uninstall: String,
    new_skill_path: String,
    settings_form_error: Option<String>,
}

impl Default for PacViewApp {
    fn default() -> Self {
        let config = load_config();
        Self {
            active_tab: AppTab::Packages,
            filter_query: String::new(),
            config,
            packages: Vec::new(),
            skills: Vec::new(),
            mcp_servers: Vec::new(),
            is_scanning_packages: true,
            is_scanning_skills: true,
            is_scanning_mcp: true,
            uninstalling_id: None,
            error_message: None,
            rx_packages: None,
            rx_skills: None,
            rx_mcp: None,
            rx_uninstall: None,
            disabled_package_sources: HashSet::new(),
            disabled_skill_providers: HashSet::new(),
            disabled_mcp_clients: HashSet::new(),
            sort_column: SortColumn::Size,
            sort_ascending: false,
            confirm_dialog: None,
            show_settings: false,
            new_manager_name: String::new(),
            new_manager_list: String::new(),
            new_manager_uninstall: String::new(),
            new_skill_path: String::new(),
            settings_form_error: None,
        }
    }
}

impl PacViewApp {
    fn start_full_scan(&mut self, ctx: egui::Context) {
        self.start_package_scan(ctx.clone());
        self.start_skills_scan(ctx.clone());
        self.start_mcp_scan(ctx);
    }

    fn start_package_scan(&mut self, ctx: egui::Context) {
        self.is_scanning_packages = true;
        let (tx, rx) = channel();
        self.rx_packages = Some(rx);
        let custom_managers = self.config.custom_managers.clone();

        thread::spawn(move || {
            let pkgs = managers::scan_all_local(&custom_managers);
            let _ = tx.send(pkgs);
            ctx.request_repaint();
        });
    }

    fn start_skills_scan(&mut self, ctx: egui::Context) {
        self.is_scanning_skills = true;
        let (tx, rx) = channel();
        self.rx_skills = Some(rx);
        let custom_paths = self.config.custom_skill_paths.clone();

        thread::spawn(move || {
            let s = ai_skills::scan_all_skills(&custom_paths);
            let _ = tx.send(s);
            ctx.request_repaint();
        });
    }

    fn start_mcp_scan(&mut self, ctx: egui::Context) {
        self.is_scanning_mcp = true;
        let (tx, rx) = channel();
        self.rx_mcp = Some(rx);

        thread::spawn(move || {
            let m = mcp::scan_all_mcp_servers(&[]);
            let _ = tx.send(m);
            ctx.request_repaint();
        });
    }

    fn trigger_uninstall(&mut self, ctx: egui::Context, source: String, id: String) {
        self.uninstalling_id = Some(id.clone());
        let (tx, rx) = channel();
        self.rx_uninstall = Some(rx);
        let custom_managers = self.config.custom_managers.clone();

        thread::spawn(move || {
            let res = managers::uninstall(&source, &id, &custom_managers);
            let _ = tx.send(res);
            ctx.request_repaint();
        });
    }
}

impl eframe::App for PacViewApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Poll Package scan
        if let Some(rx) = &self.rx_packages {
            if let Ok(pkgs) = rx.try_recv() {
                self.packages = pkgs;
                self.is_scanning_packages = false;
                self.rx_packages = None;
            }
        }

        // Poll Skills scan
        if let Some(rx) = &self.rx_skills {
            if let Ok(skills) = rx.try_recv() {
                self.skills = skills;
                self.is_scanning_skills = false;
                self.rx_skills = None;
            }
        }

        // Poll MCP scan
        if let Some(rx) = &self.rx_mcp {
            if let Ok(servers) = rx.try_recv() {
                self.mcp_servers = servers;
                self.is_scanning_mcp = false;
                self.rx_mcp = None;
            }
        }

        // Poll Uninstall
        if let Some(rx) = &self.rx_uninstall {
            if let Ok(result) = rx.try_recv() {
                self.uninstalling_id = None;
                self.rx_uninstall = None;
                match result {
                    Ok(_) => {
                        self.start_package_scan(ctx.clone());
                    }
                    Err(e) => {
                        self.error_message = Some(e);
                    }
                }
            }
        }

        let mut request_uninstall_target = None;
        let mut request_rescan = false;
        let mut dismiss_err = false;

        egui::CentralPanel::default().show(ctx, |ui| {
            // Top Navigation & Title Bar
            ui.horizontal(|ui| {
                ui.heading("PacView");
                ui.add_space(8.0);

                // Tab Switcher
                let pkg_label = format!("📦 Packages ({})", if self.is_scanning_packages { "…".to_string() } else { self.packages.len().to_string() });
                let skills_label = format!("🧠 AI Skills ({})", if self.is_scanning_skills { "…".to_string() } else { self.skills.len().to_string() });
                let mcp_label = format!("🔌 MCP Servers ({})", if self.is_scanning_mcp { "…".to_string() } else { self.mcp_servers.len().to_string() });

                if ui.selectable_label(self.active_tab == AppTab::Packages, pkg_label).clicked() {
                    self.active_tab = AppTab::Packages;
                }
                if ui.selectable_label(self.active_tab == AppTab::AiSkills, skills_label).clicked() {
                    self.active_tab = AppTab::AiSkills;
                }
                if ui.selectable_label(self.active_tab == AppTab::McpServers, mcp_label).clicked() {
                    self.active_tab = AppTab::McpServers;
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("⚙ Settings").clicked() {
                        self.show_settings = !self.show_settings;
                    }
                    if ui.button("🔄 Refresh All").clicked() {
                        request_rescan = true;
                    }
                });
            });

            ui.add_space(6.0);

            // Search Bar
            ui.horizontal(|ui| {
                ui.label("🔍 Search:");
                ui.text_edit_singleline(&mut self.filter_query);
                if !self.filter_query.is_empty() && ui.button("✖").clicked() {
                    self.filter_query.clear();
                }
            });

            ui.add_space(4.0);

            // Manager / Filter Row (for Packages Tab)
            if self.active_tab == AppTab::Packages {
                let mut all_sources = vec![
                    "Winget".to_string(),
                    "NPM".to_string(),
                    "Pip".to_string(),
                    "Choco".to_string(),
                    "Bun".to_string(),
                ];
                for custom in &self.config.custom_managers {
                    if !all_sources.contains(&custom.name) {
                        all_sources.push(custom.name.clone());
                    }
                }

                ui.horizontal_wrapped(|ui| {
                    ui.label("Managers:");
                    for source in all_sources {
                        let mut is_enabled = !self.disabled_package_sources.contains(&source);
                        if ui.checkbox(&mut is_enabled, &source).changed() {
                            if is_enabled {
                                self.disabled_package_sources.remove(&source);
                            } else {
                                self.disabled_package_sources.insert(source);
                            }
                        }
                    }
                });
            }

            ui.separator();

            // Progress / Status overlays
            if let Some(id) = &self.uninstalling_id {
                ui.vertical_centered(|ui| {
                    ui.add_space(30.0);
                    ui.spinner();
                    ui.add_space(8.0);
                    ui.label(format!("Uninstalling package: {}", id));
                    ui.label(egui::RichText::new("Freeing disk space and removing files...").weak());
                });
            } else if let Some(err) = &self.error_message {
                ui.vertical_centered(|ui| {
                    ui.add_space(20.0);
                    ui.colored_label(egui::Color32::RED, format!("⚠️ Error: {}", err));
                    ui.add_space(8.0);
                    if ui.button("Dismiss").clicked() {
                        dismiss_err = true;
                    }
                });
            } else {
                match self.active_tab {
                    AppTab::Packages => {
                        if self.is_scanning_packages {
                            ui.vertical_centered(|ui| {
                                ui.add_space(40.0);
                                ui.spinner();
                                ui.add_space(10.0);
                                ui.label("Scanning system & calculating disk space...");
                                ui.label(egui::RichText::new("Checking Winget registry, NPM, Pip, Choco, Bun and custom tools").weak());
                            });
                        } else {
                            let mut sort_toggle = None;
                            ui::tab_packages::render_packages_tab(
                                ui,
                                &self.packages,
                                &self.filter_query,
                                &self.disabled_package_sources,
                                self.sort_column,
                                self.sort_ascending,
                                &self.config.custom_managers,
                                |col| sort_toggle = Some(col),
                                |name, source, id, size_str| {
                                    request_uninstall_target = Some((name, source, id, size_str));
                                },
                            );
                            if let Some(col) = sort_toggle {
                                if self.sort_column == col {
                                    self.sort_ascending = !self.sort_ascending;
                                } else {
                                    self.sort_column = col;
                                    self.sort_ascending = col != SortColumn::Size;
                                }
                            }
                        }
                    }
                    AppTab::AiSkills => {
                        if self.is_scanning_skills {
                            ui.vertical_centered(|ui| {
                                ui.add_space(40.0);
                                ui.spinner();
                                ui.add_space(10.0);
                                ui.label("Discovering installed AI skills...");
                                ui.label(egui::RichText::new("Scanning Gemini, Claude, OpenAI Codex, Kimi, Grok, Agents & custom folders").weak());
                            });
                        } else {
                            ui::tab_skills::render_skills_tab(
                                ui,
                                &self.skills,
                                &self.filter_query,
                                &mut self.disabled_skill_providers,
                            );
                        }
                    }
                    AppTab::McpServers => {
                        if self.is_scanning_mcp {
                            ui.vertical_centered(|ui| {
                                ui.add_space(40.0);
                                ui.spinner();
                                ui.add_space(10.0);
                                ui.label("Scanning active MCP server configurations...");
                                ui.label(egui::RichText::new("Checking Gemini/Antigravity, Claude Desktop, Cursor, Windsurf, Cline/Roo").weak());
                            });
                        } else {
                            ui::tab_mcp::render_mcp_tab(
                                ui,
                                &self.mcp_servers,
                                &self.filter_query,
                                &mut self.disabled_mcp_clients,
                            );
                        }
                    }
                }
            }
        });

        if dismiss_err {
            self.error_message = None;
        }

        // Trigger Rescan
        if request_rescan {
            self.start_full_scan(ctx.clone());
        }

        // Handle Uninstall Request
        if let Some((name, source, id, size_str)) = request_uninstall_target {
            if self.config.confirm_uninstall {
                self.confirm_dialog = Some(ConfirmTarget {
                    name,
                    source,
                    id,
                    size_str,
                    dont_show_again: false,
                });
            } else {
                self.trigger_uninstall(ctx.clone(), source, id);
            }
        }

        // Render Confirmation Dialog
        if let Some(mut target) = self.confirm_dialog.clone() {
            let action = ui::modal_confirm::render_confirm_modal(ctx, &mut target);
            match action {
                ConfirmModalAction::KeepOpen => {
                    self.confirm_dialog = Some(target);
                }
                ConfirmModalAction::Cancel => {
                    self.confirm_dialog = None;
                }
                ConfirmModalAction::Confirm { dont_show_again } => {
                    if dont_show_again {
                        self.config.confirm_uninstall = false;
                        save_config(&self.config);
                    }
                    self.trigger_uninstall(ctx.clone(), target.source, target.id);
                    self.confirm_dialog = None;
                }
            }
        }

        // Render Settings Dialog
        if self.show_settings {
            let res = ui::modal_settings::render_settings_modal(
                ctx,
                &mut self.show_settings,
                &mut self.config,
                &mut self.new_manager_name,
                &mut self.new_manager_list,
                &mut self.new_manager_uninstall,
                &mut self.new_skill_path,
                &mut self.settings_form_error,
            );
            if res.rescan_needed {
                self.start_full_scan(ctx.clone());
            }
        }
    }
}
