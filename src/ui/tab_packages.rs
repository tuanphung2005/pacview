use eframe::egui;
use egui_extras::{Column, TableBuilder};

use crate::managers::format_size;
use crate::models::{Package, PackageTabAction, PackagesViewParams, SortColumn};

pub fn render_packages_tab(
    ui: &mut egui::Ui,
    params: &PackagesViewParams<'_>,
    mut on_action: impl FnMut(PackageTabAction),
) {
    // 1. System Drive Gauge
    if let Some(drive) = params.drive_space {
        let used_gb = (drive.used_bytes() as f64) / (1024.0 * 1024.0 * 1024.0);
        let total_gb = (drive.total_bytes as f64) / (1024.0 * 1024.0 * 1024.0);
        let free_gb = (drive.free_bytes as f64) / (1024.0 * 1024.0 * 1024.0);

        ui.group(|ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("💾 C:\\ Drive:").strong());
                
                let progress = drive.used_ratio();
                let bar = egui::ProgressBar::new(progress)
                    .text(format!("{:.1} GB used / {:.1} GB total ({:.0}%)", used_gb, total_gb, progress * 100.0))
                    .animate(false);
                ui.add_sized([ui.available_width() - 140.0, 18.0], bar);

                ui.colored_label(
                    if free_gb < 20.0 { egui::Color32::from_rgb(255, 100, 100) } else { egui::Color32::from_rgb(100, 220, 140) },
                    format!("{:.1} GB free", free_gb),
                );
            });
        });
        ui.add_space(4.0);
    }

    // 2. Filter & Sort List
    let query = params.filter_query.to_lowercase();
    let mut filtered: Vec<&Package> = params
        .packages
        .iter()
        .filter(|p| {
            let matches_query = p.name.to_lowercase().contains(&query)
                || p.id.to_lowercase().contains(&query)
                || p.source.to_lowercase().contains(&query);
            let matches_source = !params.disabled_sources.contains(&p.source);
            let matches_outdated = !params.show_only_outdated || p.is_outdated();

            matches_query && matches_source && matches_outdated
        })
        .collect();

    filtered.sort_by(|a, b| {
        let ordering = match params.sort_column {
            SortColumn::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
            SortColumn::Version => a.version.cmp(&b.version),
            SortColumn::Manager => a.source.cmp(&b.source),
            SortColumn::Size => {
                let sz_a = a.size_bytes.unwrap_or(0);
                let sz_b = b.size_bytes.unwrap_or(0);
                sz_a.cmp(&sz_b)
            }
        };
        if params.sort_ascending {
            ordering
        } else {
            ordering.reverse()
        }
    });

    let total_bytes: u64 = filtered.iter().map(|p| p.size_bytes.unwrap_or(0)).sum();
    let total_disk_str = format_size(Some(total_bytes));

    let outdated_count = params.packages.iter().filter(|p| p.is_outdated()).count();

    // 3. Action / Selection Banner
    if !params.selected_ids.is_empty() {
        let selected_pkgs: Vec<(String, String, String, Option<u64>)> = params.packages
            .iter()
            .filter(|p| params.selected_ids.contains(&format!("{}::{}", p.source, p.id)))
            .map(|p| (p.name.clone(), p.source.clone(), p.id.clone(), p.size_bytes))
            .collect();

        let sel_bytes: u64 = selected_pkgs.iter().map(|(_, _, _, sz)| sz.unwrap_or(0)).sum();
        let sel_size_str = format_size(Some(sel_bytes));

        ui.group(|ui| {
            ui.horizontal(|ui| {
                ui.colored_label(
                    egui::Color32::from_rgb(255, 200, 100),
                    format!("📦 Selected: {} package(s) • Total Space: {}", selected_pkgs.len(), sel_size_str),
                );

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("✖ Clear Selection").clicked() {
                        on_action(PackageTabAction::ClearSelection);
                    }

                    let btn = egui::Button::new(
                        egui::RichText::new(format!("🗑 Batch Uninstall Selected ({})", selected_pkgs.len()))
                            .color(egui::Color32::RED)
                            .strong()
                    );
                    if ui.add(btn).clicked() {
                        on_action(PackageTabAction::RequestBatchUninstall {
                            pkgs: selected_pkgs,
                            total_size_str: sel_size_str,
                        });
                    }
                });
            });
        });
        ui.add_space(4.0);
    }

    // Header Statistics
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(format!("Showing {} of {} packages", filtered.len(), params.packages.len())).strong());
        ui.separator();
        ui.colored_label(
            egui::Color32::from_rgb(100, 220, 140),
            format!("💾 Total Tracked: {}", total_disk_str),
        );
        if outdated_count > 0 {
            ui.separator();
            ui.colored_label(
                egui::Color32::from_rgb(255, 180, 80),
                format!("⬆ {} Update(s) Available", outdated_count),
            );
        }
    });
    ui.add_space(4.0);

    let header_title = |col: SortColumn, title: &str| -> String {
        if params.sort_column == col {
            if params.sort_ascending {
                format!("{} 🔼", title)
            } else {
                format!("{} 🔽", title)
            }
        } else {
            title.to_string()
        }
    };

    let all_filtered_keys: Vec<String> = filtered.iter().map(|p| format!("{}::{}", p.source, p.id)).collect();
    let all_selected = !all_filtered_keys.is_empty() && all_filtered_keys.iter().all(|k| params.selected_ids.contains(k));

    TableBuilder::new(ui)
        .striped(true)
        .resizable(true)
        .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
        .column(Column::exact(30.0))                     // Select checkbox
        .column(Column::initial(280.0).at_least(140.0)) // Name
        .column(Column::initial(140.0).at_least(80.0))  // Version
        .column(Column::initial(90.0).at_least(60.0))   // Size
        .column(Column::initial(80.0).at_least(60.0))   // Manager
        .column(Column::remainder().at_least(140.0))    // Actions (Update + Uninstall)
        .header(25.0, |mut header| {
            header.col(|ui| {
                let mut sel = all_selected;
                if ui.checkbox(&mut sel, "").changed() {
                    if sel {
                        on_action(PackageTabAction::SelectAll(all_filtered_keys));
                    } else {
                        on_action(PackageTabAction::ClearSelection);
                    }
                }
            });
            header.col(|ui| {
                if ui.button(header_title(SortColumn::Name, "Package Name")).clicked() {
                    on_action(PackageTabAction::Sort(SortColumn::Name));
                }
            });
            header.col(|ui| {
                if ui.button(header_title(SortColumn::Version, "Version")).clicked() {
                    on_action(PackageTabAction::Sort(SortColumn::Version));
                }
            });
            header.col(|ui| {
                if ui.button(header_title(SortColumn::Size, "Disk Size")).clicked() {
                    on_action(PackageTabAction::Sort(SortColumn::Size));
                }
            });
            header.col(|ui| {
                if ui.button(header_title(SortColumn::Manager, "Manager")).clicked() {
                    on_action(PackageTabAction::Sort(SortColumn::Manager));
                }
            });
            header.col(|ui| {
                ui.strong("Actions");
            });
        })
        .body(|mut body| {
            for pkg in filtered {
                let key = format!("{}::{}", pkg.source, pkg.id);
                let is_checked = params.selected_ids.contains(&key);

                body.row(28.0, |mut row| {
                    row.col(|ui| {
                        let mut c = is_checked;
                        if ui.checkbox(&mut c, "").changed() {
                            on_action(PackageTabAction::ToggleSelect(key));
                        }
                    });
                    row.col(|ui| {
                        ui.label(&pkg.name).on_hover_text(format!("Package ID: {}", pkg.id));
                    });
                    row.col(|ui| {
                        if let Some(latest) = &pkg.latest_version {
                            if pkg.is_outdated() {
                                ui.horizontal(|ui| {
                                    ui.label(&pkg.version);
                                    ui.colored_label(egui::Color32::from_rgb(255, 180, 80), format!("➔ ⬆ {}", latest));
                                });
                            } else {
                                ui.label(&pkg.version);
                            }
                        } else {
                            ui.label(&pkg.version);
                        }
                    });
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
                        ui.horizontal(|ui| {
                            if pkg.is_outdated() {
                                let update_btn = egui::Button::new(
                                    egui::RichText::new("⬆ Update").color(egui::Color32::from_rgb(100, 220, 140))
                                );
                                if ui.add(update_btn).clicked() {
                                    on_action(PackageTabAction::RequestUpdate {
                                        source: pkg.source.clone(),
                                        id: pkg.id.clone(),
                                    });
                                }
                            }

                            let del_btn = egui::Button::new(
                                egui::RichText::new("Uninstall").color(egui::Color32::from_rgb(255, 100, 100))
                            );
                            if ui.add(del_btn).clicked() {
                                let sz_str = format_size(pkg.size_bytes);
                                on_action(PackageTabAction::RequestSingleUninstall {
                                    name: pkg.name.clone(),
                                    source: pkg.source.clone(),
                                    id: pkg.id.clone(),
                                    size_str: sz_str,
                                });
                            }
                        });
                    });
                });
            }
        });
}
