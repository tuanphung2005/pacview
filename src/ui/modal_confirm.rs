use eframe::egui;
use crate::models::{ConfirmActionType, ConfirmTarget};

pub enum ConfirmModalAction {
    KeepOpen,
    Cancel,
    Confirm { dont_show_again: bool },
}

pub fn render_confirm_modal(
    ctx: &egui::Context,
    target: &mut ConfirmTarget,
) -> ConfirmModalAction {
    let mut action = ConfirmModalAction::KeepOpen;

    let window_title = match &target.action {
        ConfirmActionType::SingleUninstall { .. } => "⚠️ Confirm Uninstallation",
        ConfirmActionType::BatchUninstall { .. } => "⚠️ Confirm Batch Uninstallation",
    };

    egui::Window::new(window_title)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .fixed_size(egui::vec2(460.0, 240.0))
        .show(ctx, |ui| {
            ui.add_space(6.0);

            match &target.action {
                ConfirmActionType::SingleUninstall { name, source, id, size_str } => {
                    ui.label(egui::RichText::new("Are you sure you want to uninstall this package?").strong());
                    ui.add_space(6.0);

                    ui.horizontal(|ui| {
                        ui.label("Package:");
                        ui.colored_label(egui::Color32::YELLOW, name);
                    });
                    ui.horizontal(|ui| {
                        ui.label("ID:");
                        ui.monospace(id);
                    });
                    ui.horizontal(|ui| {
                        ui.label("Disk Space Freed:");
                        ui.colored_label(egui::Color32::from_rgb(100, 220, 140), size_str);
                    });
                    ui.horizontal(|ui| {
                        ui.label("Source Manager:");
                        ui.colored_label(egui::Color32::LIGHT_BLUE, source);
                    });
                }
                ConfirmActionType::BatchUninstall { packages, total_size_str } => {
                    ui.label(egui::RichText::new(format!("Are you sure you want to uninstall these {} packages?", packages.len())).strong());
                    ui.add_space(4.0);

                    ui.horizontal(|ui| {
                        ui.label("Total Storage Reclaimed:");
                        ui.colored_label(egui::Color32::from_rgb(100, 220, 140), total_size_str);
                    });

                    ui.add_space(4.0);
                    ui.label(egui::RichText::new("Packages to be uninstalled:").weak());
                    egui::ScrollArea::vertical()
                        .max_height(90.0)
                        .show(ui, |ui| {
                            for (name, source, id, _) in packages {
                                ui.horizontal(|ui| {
                                    ui.colored_label(egui::Color32::LIGHT_BLUE, format!("[{}]", source));
                                    ui.strong(name);
                                    ui.weak(format!("({})", id));
                                });
                            }
                        });
                }
            }

            ui.add_space(10.0);
            ui.checkbox(&mut target.dont_show_again, "Do not show this warning again");

            ui.add_space(10.0);
            ui.separator();
            ui.add_space(6.0);

            ui.horizontal(|ui| {
                if ui.button("Cancel").clicked() {
                    action = ConfirmModalAction::Cancel;
                }

                let uninstall_btn = egui::Button::new(
                    egui::RichText::new("Yes, Uninstall").color(egui::Color32::RED).strong(),
                );
                if ui.add(uninstall_btn).clicked() {
                    action = ConfirmModalAction::Confirm {
                        dont_show_again: target.dont_show_again,
                    };
                }
            });
        });

    action
}
