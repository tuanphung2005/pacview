use eframe::egui;
use crate::config::{save_config, AppConfig, CustomManager};

pub struct SettingsActionResult {
    pub rescan_needed: bool,
}

pub fn render_settings_modal(
    ctx: &egui::Context,
    show_settings: &mut bool,
    config: &mut AppConfig,
    new_manager_name: &mut String,
    new_manager_list: &mut String,
    new_manager_uninstall: &mut String,
    new_skill_path: &mut String,
    form_error: &mut Option<String>,
) -> SettingsActionResult {
    let mut save_needed = false;
    let mut trigger_rescan = false;

    egui::Window::new("⚙ Settings & Integrations")
        .open(show_settings)
        .resizable(true)
        .default_size(egui::vec2(580.0, 480.0))
        .show(ctx, |ui| {
            ui.heading("General Preferences");
            if ui.checkbox(&mut config.confirm_uninstall, "Prompt warning before uninstalling packages").changed() {
                save_needed = true;
            }

            ui.add_space(10.0);
            ui.separator();
            ui.add_space(6.0);

            ui.heading("Custom Package Managers");
            ui.label(egui::RichText::new("Define your own CLI toolchains (e.g. Cargo, Scoop, Go, Ruby Gem).").weak());
            ui.add_space(6.0);

            let mut to_remove_mgr = None;

            if config.custom_managers.is_empty() {
                ui.label(egui::RichText::new("No custom package managers configured.").italics());
            } else {
                for (idx, manager) in config.custom_managers.iter_mut().enumerate() {
                    ui.group(|ui| {
                        ui.horizontal(|ui| {
                            if ui.checkbox(&mut manager.enabled, "").changed() {
                                save_needed = true;
                                trigger_rescan = true;
                            }
                            ui.strong(&manager.name);
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.button("🗑 Delete").clicked() {
                                    to_remove_mgr = Some(idx);
                                }
                            });
                        });
                        ui.horizontal(|ui| {
                            ui.label("List Command:");
                            ui.monospace(&manager.list_cmd);
                        });
                        ui.horizontal(|ui| {
                            ui.label("Uninstall Command:");
                            ui.monospace(&manager.uninstall_cmd);
                        });
                    });
                    ui.add_space(4.0);
                }
            }

            if let Some(idx) = to_remove_mgr {
                config.custom_managers.remove(idx);
                save_needed = true;
                trigger_rescan = true;
            }

            ui.add_space(6.0);
            ui.collapsing("➕ Add New Package Manager", |ui| {
                ui.horizontal(|ui| {
                    ui.label("Name:");
                    ui.text_edit_singleline(new_manager_name);
                });
                ui.horizontal(|ui| {
                    ui.label("List Command:");
                    ui.text_edit_singleline(new_manager_list);
                });
                ui.horizontal(|ui| {
                    ui.label("Uninstall Command:");
                    ui.text_edit_singleline(new_manager_uninstall);
                });
                ui.label(egui::RichText::new("Tip: Use {id} as a placeholder for package name/id.").weak());

                if let Some(err) = form_error {
                    ui.colored_label(egui::Color32::RED, &*err);
                }

                if ui.button("Add Toolchain").clicked() {
                    let name = new_manager_name.trim().to_string();
                    let list_cmd = new_manager_list.trim().to_string();
                    let uninstall_cmd = new_manager_uninstall.trim().to_string();

                    if name.is_empty() || list_cmd.is_empty() || uninstall_cmd.is_empty() {
                        *form_error = Some("Please fill in all fields.".into());
                    } else {
                        config.custom_managers.push(CustomManager {
                            name,
                            list_cmd,
                            uninstall_cmd,
                            enabled: true,
                        });
                        new_manager_name.clear();
                        new_manager_list.clear();
                        new_manager_uninstall.clear();
                        *form_error = None;
                        save_needed = true;
                        trigger_rescan = true;
                    }
                }
            });

            ui.add_space(10.0);
            ui.separator();
            ui.add_space(6.0);

            ui.heading("Custom AI Skills Directories");
            ui.label(egui::RichText::new("Add custom project or global folders to scan for SKILL.md files.").weak());
            ui.add_space(6.0);

            let mut to_remove_path = None;
            for (idx, p) in config.custom_skill_paths.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.monospace(p);
                    if ui.button("🗑").clicked() {
                        to_remove_path = Some(idx);
                    }
                });
            }

            if let Some(idx) = to_remove_path {
                config.custom_skill_paths.remove(idx);
                save_needed = true;
                trigger_rescan = true;
            }

            ui.horizontal(|ui| {
                ui.text_edit_singleline(new_skill_path);
                if ui.button("➕ Add Folder").clicked() {
                    let path_str = new_skill_path.trim().to_string();
                    if !path_str.is_empty() && !config.custom_skill_paths.contains(&path_str) {
                        config.custom_skill_paths.push(path_str);
                        new_skill_path.clear();
                        save_needed = true;
                        trigger_rescan = true;
                    }
                }
            });
        });

    if save_needed {
        save_config(config);
    }

    SettingsActionResult {
        rescan_needed: trigger_rescan,
    }
}
