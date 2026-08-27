use eframe::egui;
use egui_extras::{Column, TableBuilder};
use std::collections::HashSet;
use std::process::Command;

use crate::managers::format_size;
use crate::models::AiSkill;

pub fn render_skills_tab(
    ui: &mut egui::Ui,
    skills: &[AiSkill],
    filter_query: &str,
    disabled_providers: &mut HashSet<String>,
) {
    let query = filter_query.to_lowercase();

    // Collect all available providers
    let mut all_providers: Vec<String> = skills.iter().map(|s| s.provider.clone()).collect();
    all_providers.sort();
    all_providers.dedup();

    ui.horizontal_wrapped(|ui| {
        ui.label("Providers:");
        for prov in all_providers {
            let mut is_enabled = !disabled_providers.contains(&prov);
            if ui.checkbox(&mut is_enabled, &prov).changed() {
                if is_enabled {
                    disabled_providers.remove(&prov);
                } else {
                    disabled_providers.insert(prov);
                }
            }
        }
    });

    ui.add_space(4.0);

    let filtered: Vec<&AiSkill> = skills
        .iter()
        .filter(|s| {
            let matches_query = s.name.to_lowercase().contains(&query)
                || s.description.to_lowercase().contains(&query)
                || s.provider.to_lowercase().contains(&query);
            let matches_provider = !disabled_providers.contains(&s.provider);
            matches_query && matches_provider
        })
        .collect();

    let total_bytes: u64 = filtered.iter().map(|s| s.size_bytes).sum();
    let total_disk_str = format_size(Some(total_bytes));

    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(format!("Showing {} of {} AI skills", filtered.len(), skills.len())).strong());
        ui.separator();
        ui.colored_label(
            egui::Color32::from_rgb(180, 140, 255),
            format!("🧠 Skills Disk Footprint: {}", total_disk_str),
        );
    });
    ui.add_space(4.0);

    TableBuilder::new(ui)
        .striped(true)
        .resizable(true)
        .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
        .column(Column::initial(180.0).at_least(120.0)) // Skill Name
        .column(Column::initial(160.0).at_least(100.0)) // Provider
        .column(Column::initial(80.0).at_least(60.0))   // Size
        .column(Column::remainder().at_least(220.0))    // Description
        .column(Column::initial(100.0).at_least(80.0))  // Actions
        .header(25.0, |mut header| {
            header.col(|ui| { ui.strong("Skill Name"); });
            header.col(|ui| { ui.strong("AI Provider / Agent"); });
            header.col(|ui| { ui.strong("Disk Size"); });
            header.col(|ui| { ui.strong("Description"); });
            header.col(|ui| { ui.strong("Location"); });
        })
        .body(|mut body| {
            for skill in filtered {
                body.row(28.0, |mut row| {
                    row.col(|ui| {
                        ui.label(egui::RichText::new(&skill.name).strong())
                            .on_hover_text(&skill.path);
                    });
                    row.col(|ui| {
                        let color = match skill.provider.as_str() {
                            "Gemini / Antigravity" => egui::Color32::from_rgb(66, 133, 244),
                            "Claude" => egui::Color32::from_rgb(217, 119, 87),
                            "OpenAI Codex" => egui::Color32::from_rgb(16, 163, 127),
                            "Agents Ecosystem" => egui::Color32::from_rgb(147, 51, 234),
                            "Kimi" => egui::Color32::from_rgb(234, 179, 8),
                            "Grok" => egui::Color32::from_rgb(239, 68, 68),
                            _ => egui::Color32::from_rgb(150, 150, 150),
                        };
                        ui.colored_label(color, &skill.provider);
                    });
                    row.col(|ui| {
                        ui.label(format_size(Some(skill.size_bytes)));
                    });
                    row.col(|ui| {
                        ui.label(&skill.description).on_hover_text(&skill.description);
                    });
                    row.col(|ui| {
                        if ui.button("📂 Open").on_hover_text("Open folder in File Explorer").clicked() {
                            let _ = Command::new("explorer").arg(&skill.path).spawn();
                        }
                    });
                });
            }
        });
}
