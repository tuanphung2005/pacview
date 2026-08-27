use eframe::egui;
use egui_extras::{Column, TableBuilder};
use std::collections::HashSet;

use crate::config::CustomManager;
use crate::managers::format_size;
use crate::models::{Package, SortColumn};

pub fn render_packages_tab(
    ui: &mut egui::Ui,
    packages: &[Package],
    filter_query: &str,
    disabled_sources: &HashSet<String>,
    sort_column: SortColumn,
    sort_ascending: bool,
    _custom_managers: &[CustomManager],
    mut on_sort_toggle: impl FnMut(SortColumn),
    mut on_request_uninstall: impl FnMut(String, String, String, String),
) {
    let query = filter_query.to_lowercase();
    let mut filtered: Vec<&Package> = packages
        .iter()
        .filter(|p| {
            let matches_query = p.name.to_lowercase().contains(&query)
                || p.id.to_lowercase().contains(&query)
                || p.source.to_lowercase().contains(&query);
            let matches_source = !disabled_sources.contains(&p.source);
            matches_query && matches_source
        })
        .collect();

    filtered.sort_by(|a, b| {
        let ordering = match sort_column {
            SortColumn::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
            SortColumn::Version => a.version.cmp(&b.version),
            SortColumn::Manager => a.source.cmp(&b.source),
            SortColumn::Size => {
                let sz_a = a.size_bytes.unwrap_or(0);
                let sz_b = b.size_bytes.unwrap_or(0);
                sz_a.cmp(&sz_b)
            }
        };
        if sort_ascending {
            ordering
        } else {
            ordering.reverse()
        }
    });

    let total_bytes: u64 = filtered.iter().map(|p| p.size_bytes.unwrap_or(0)).sum();
    let total_disk_str = format_size(Some(total_bytes));

    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(format!("Showing {} of {} packages", filtered.len(), packages.len())).strong());
        ui.separator();
        ui.colored_label(
            egui::Color32::from_rgb(100, 220, 140),
            format!("💾 Total Tracked Disk Space: {}", total_disk_str),
        );
    });
    ui.add_space(4.0);

    let header_title = |col: SortColumn, title: &str| -> String {
        if sort_column == col {
            if sort_ascending {
                format!("{} 🔼", title)
            } else {
                format!("{} 🔽", title)
            }
        } else {
            title.to_string()
        }
    };

    TableBuilder::new(ui)
        .striped(true)
        .resizable(true)
        .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
        .column(Column::initial(300.0).at_least(140.0)) // Name
        .column(Column::initial(100.0).at_least(60.0))  // Version
        .column(Column::initial(100.0).at_least(60.0))  // Size
        .column(Column::initial(90.0).at_least(60.0))   // Manager
        .column(Column::remainder().at_least(90.0))     // Action
        .header(25.0, |mut header| {
            header.col(|ui| {
                if ui.button(header_title(SortColumn::Name, "Package Name")).clicked() {
                    on_sort_toggle(SortColumn::Name);
                }
            });
            header.col(|ui| {
                if ui.button(header_title(SortColumn::Version, "Version")).clicked() {
                    on_sort_toggle(SortColumn::Version);
                }
            });
            header.col(|ui| {
                if ui.button(header_title(SortColumn::Size, "Disk Size")).clicked() {
                    on_sort_toggle(SortColumn::Size);
                }
            });
            header.col(|ui| {
                if ui.button(header_title(SortColumn::Manager, "Manager")).clicked() {
                    on_sort_toggle(SortColumn::Manager);
                }
            });
            header.col(|ui| {
                ui.strong("Action");
            });
        })
        .body(|mut body| {
            for pkg in filtered {
                body.row(28.0, |mut row| {
                    row.col(|ui| {
                        ui.label(&pkg.name).on_hover_text(format!("Package ID: {}", pkg.id));
                    });
                    row.col(|ui| { ui.label(&pkg.version); });
                    row.col(|ui| {
                        let sz_str = format_size(pkg.size_bytes);
                        if let Some(bytes) = pkg.size_bytes {
                            if bytes > 500 * 1024 * 1024 {
                                ui.colored_label(egui::Color32::from_rgb(255, 140, 100), sz_str);
                            } else {
                                ui.label(sz_str);
                            }
                        } else {
                            ui.weak(sz_str);
                        }
                    });
                    row.col(|ui| {
                        ui.colored_label(egui::Color32::from_rgb(130, 180, 240), &pkg.source);
                    });
                    row.col(|ui| {
                        let btn = egui::Button::new(
                            egui::RichText::new("Uninstall").color(egui::Color32::from_rgb(255, 100, 100))
                        );
                        if ui.add(btn).clicked() {
                            let sz_str = format_size(pkg.size_bytes);
                            on_request_uninstall(pkg.name.clone(), pkg.source.clone(), pkg.id.clone(), sz_str);
                        }
                    });
                });
            }
        });
}
