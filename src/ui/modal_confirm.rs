use eframe::egui;
use crate::models::ConfirmTarget;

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

    egui::Window::new("⚠️ Confirm Uninstallation")
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .fixed_size(egui::vec2(420.0, 210.0))
        .show(ctx, |ui| {
            ui.add_space(8.0);
            ui.label(egui::RichText::new("Are you sure you want to uninstall this package?").strong());
            ui.add_space(6.0);

            ui.horizontal(|ui| {
                ui.label("Package:");
                ui.colored_label(egui::Color32::YELLOW, &target.name);
            });
            ui.horizontal(|ui| {
                ui.label("ID:");
                ui.monospace(&target.id);
            });
            ui.horizontal(|ui| {
                ui.label("Disk Space Freed:");
                ui.colored_label(egui::Color32::from_rgb(100, 220, 140), &target.size_str);
            });
            ui.horizontal(|ui| {
                ui.label("Source Manager:");
                ui.colored_label(egui::Color32::LIGHT_BLUE, &target.source);
            });

            ui.add_space(10.0);
            ui.checkbox(&mut target.dont_show_again, "Do not show this warning again");

            ui.add_space(12.0);
            ui.separator();
            ui.add_space(8.0);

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
