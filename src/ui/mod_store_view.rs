//! Mod Store view: bundled/imported catalog browsing, ZIP installation,
//! SHA256 verification, enable/disable per title and uninstall.

use crate::icons::{self, Icon};
use super::{library_view::open_in_explorer, RomaslatorApp};
use crate::mod_store::{CatalogEntry, ModCatalog, ModCategory};
use eframe::egui;

impl RomaslatorApp {
    pub fn draw_mod_store(&mut self, ui: &mut egui::Ui) {
        let p = self.active_palette().clone();
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Mod Store").size(22.0).color(p.glow.color()).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if icons::button(ui, Icon::Restore, "Cargar catálogo JSON…", p.menu_accent.color()).clicked() {
                    if let Some(path) = rfd::FileDialog::new().add_filter("JSON", &["json"]).pick_file() {
                        match ModCatalog::from_file(&path) {
                            Ok(cat) => {
                                let count = cat.entries.len();
                                self.mod_store.replace_catalog(cat);
                                self.status_message = format!("Catálogo cargado · {count} entradas");
                            }
                            Err(e) => self.status_message = e,
                        }
                    }
                }
                if icons::button(ui, Icon::Download, "Instalar ZIP…", p.menu_accent.color()).clicked() {
                    if let Some(path) = rfd::FileDialog::new().add_filter("Mod ZIP", &["zip"]).pick_file() {
                        let matched = path.file_name().unwrap_or_default().to_string_lossy().to_string();
                        let entry = self
                            .mod_store
                            .catalog
                            .entries
                            .iter()
                            .find(|e| e.file_name.eq_ignore_ascii_case(&matched))
                            .cloned();
                        match self.mod_store.install_zip(&path, entry.as_ref()) {
                            Ok(m) => self.status_message = format!("Instalado: {} v{}", m.name, m.version),
                            Err(e) => self.status_message = format!("Error al instalar: {e}"),
                        }
                    }
                }
                if icons::button(ui, Icon::FolderOpen, "Abrir carpeta de mods", p.menu_accent.color()).clicked() {
                    let _ = open_in_explorer(&self.mod_store.mods_dir);
                }
            });
        });

        ui.horizontal(|ui| {
            ui.label("Buscar en catálogo:");
            ui.text_edit_singleline(&mut self.mod_filter);
            if icons::checkbox(ui, Icon::Filter, &mut self.mod_category_all, "Todas las categorías", p.menu_accent.color()).changed() {
                self.mark_dirty();
            }
        });
        ui.horizontal_wrapped(|ui| {
            for cat in [
                ModCategory::Graphics,
                ModCategory::Performance,
                ModCategory::Gameplay,
                ModCategory::Translation,
                ModCategory::Cheats,
                ModCategory::Framework,
                ModCategory::Audio,
            ] {
                if icons::button(ui, Icon::Store, cat.label(), p.menu_accent.color()).clicked() {
                    self.mod_filter = cat.label().to_owned();
                    self.mod_category_all = false;
                }
            }
        });
        if let Some(err) = self.mod_store.error().map(str::to_owned) {
            ui.label(egui::RichText::new(err).color(egui::Color32::from_rgb(246, 118, 118)));
        }
        ui.separator();

        let q = self.mod_filter.trim().to_lowercase();
        let all = self.mod_category_all;
        let entries: Vec<CatalogEntry> = self
            .mod_store
            .catalog
            .entries
            .iter()
            .filter(|e| {
                all
                    || q.is_empty()
                    || e.name.to_lowercase().contains(&q)
                    || e.description.to_lowercase().contains(&q)
                    || e.category.label().to_lowercase().contains(&q)
                    || e.author.to_lowercase().contains(&q)
                    || e.title_ids.iter().any(|t| t.to_lowercase().contains(&q))
            })
            .cloned()
            .collect();
        let mut pending_install: Option<(std::path::PathBuf, CatalogEntry)> = None;
        let mut pending_uninstall: Option<usize> = None;
        let mut dirty = false;
        let installed_len = self.mod_store.state.installed.len();

        egui::ScrollArea::vertical()
            .id_salt("romaslator_mod_store")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                self.section_title(ui, "Catálogo disponible");
                for entry in &entries {
                    egui::Frame::default()
                        .fill(p.card_bg.alpha(205))
                        .stroke(egui::Stroke::new(1.0, p.border.alpha(160)))
                        .corner_radius(egui::CornerRadius::same(8))
                        .inner_margin(egui::Margin::symmetric(10, 8))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(&entry.name).color(p.glow.color()).strong());
                                ui.label(egui::RichText::new(format!("v{} · {}", entry.version, entry.author)).small().color(p.muted_text.color()));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.label(egui::RichText::new(entry.category.label()).color(p.menu_accent.color()));
                                });
                            });
                            ui.label(egui::RichText::new(&entry.description).small().color(p.text.color()));
                            ui.label(egui::RichText::new(format!("Títulos: {}", entry.title_ids.join(", "))).small().color(p.muted_text.color()));
                            ui.label(egui::RichText::new(&entry.notes).small().italics().color(p.muted_text.color()));
                            ui.horizontal(|ui| {
                                if !entry.source_url.is_empty() && icons::button(ui, Icon::Cloud, "Abrir fuente", p.menu_accent.color()).clicked() {
                                    let _ = open_url(&entry.source_url);
                                }
                                if icons::button(ui, Icon::Download, "Instalar desde ZIP…", p.menu_accent.color()).clicked() {
                                    let mut dialog = rfd::FileDialog::new().add_filter("ZIP", &["zip"]);
                                    if !entry.file_name.is_empty() {
                                        dialog = dialog.set_file_name(&entry.file_name);
                                    }
                                    if let Some(path) = dialog.pick_file() {
                                        pending_install = Some((path, entry.clone()));
                                    }
                                }
                            });
                        });
                    ui.add_space(6.0);
                }

                ui.separator();
                self.section_title(ui, "Mods instalados");
                if installed_len == 0 {
                    ui.label(egui::RichText::new("Aún no hay mods instalados.").color(p.muted_text.color()));
                }
                for i in 0..installed_len {
                    let m = self.mod_store.state.installed[i].clone();
                    egui::Frame::default()
                        .fill(p.panel_bg.alpha(210))
                        .stroke(egui::Stroke::new(1.0, p.border.alpha(140)))
                        .corner_radius(egui::CornerRadius::same(6))
                        .inner_margin(egui::Margin::symmetric(10, 6))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let mut enabled = self.mod_store.state.installed[i].enabled;
                                if icons::checkbox(ui, Icon::Store, &mut enabled, "", p.menu_accent.color()).changed() {
                                    self.mod_store.state.installed[i].enabled = enabled;
                                    dirty = true;
                                }
                                ui.label(egui::RichText::new(format!("{} · v{} ({})", m.name, m.version, m.category.label())).color(p.text.color()).strong());
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if icons::small_button(ui, Icon::Download, "Desinstalar", p.menu_accent.color()).clicked() {
                                        pending_uninstall = Some(i);
                                    }
                                    if icons::small_button(ui, Icon::FolderOpen, "Carpeta", p.menu_accent.color()).clicked() {
                                        let _ = open_in_explorer(&self.mod_store.mods_dir.join(&m.folder));
                                    }
                                    ui.label(format!("{:.1} MB", m.size_bytes as f32 / 1_048_576.0));
                                });
                            });
                            ui.label(egui::RichText::new(format!("SHA256 {} · {}", &m.sha256[..8.min(m.sha256.len())], m.folder)).small().color(p.muted_text.color()));
                            ui.horizontal_wrapped(|ui| {
                                ui.label("Activo para:");
                                for tid in &m.title_ids {
                                    if tid == "*" { continue; }
                                    let on = m.enabled_for.iter().any(|t| t == tid);
                                    let accent = if on { p.glow.color() } else { p.muted_text.color() };
                                    if crate::icons::icon_button(ui, if on { crate::icons::Icon::Check } else { crate::icons::Icon::Close }, tid, accent).clicked() {
                                        self.mod_store.state.toggle_for_title(i, tid);
                                        dirty = true;
                                    }
                                }
                            });
                        });
                    ui.add_space(4.0);
                }
            });

        if dirty {
            let _ = self.mod_store.state.save(&self.mod_store.mods_dir);
            self.mark_dirty();
        }
        if let Some((path, entry)) = pending_install {
            match self.mod_store.install_zip(&path, Some(&entry)) {
                Ok(m) => self.status_message = format!("Instalado: {} v{}", m.name, m.version),
                Err(e) => self.status_message = format!("Error al instalar: {e}"),
            }
        }
        if let Some(i) = pending_uninstall {
            match self.mod_store.uninstall(i) {
                Ok(()) => self.status_message = "Mod desinstalado".into(),
                Err(e) => self.status_message = format!("Error al desinstalar: {e}"),
            }
        }
    }
}

fn open_url(url: &str) -> Result<(), String> {
    #[cfg(windows)]
    {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", url])
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
    #[cfg(not(windows))]
    {
        std::process::Command::new("xdg-open")
            .arg(url)
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
}
