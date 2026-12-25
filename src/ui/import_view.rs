//! Profile detection and import wizard (Keep Old Data / Move / Link / Start fresh),
//! plus a manual folder import for portable user directories.

use super::RomaslatorApp;
use crate::icons::{self, Icon};
use crate::import::{execute_import, DetectedProfile, ImportMode};
use eframe::egui;

impl RomaslatorApp {
    pub fn draw_import(&mut self, ui: &mut egui::Ui) {
        let p = self.active_palette().clone();
        let accent = p.menu_accent.color();
        ui.horizontal(|ui| {
            icons::icon(ui, Icon::Import, 20.0, p.glow.color());
            ui.label(egui::RichText::new("Importar perfil").size(22.0).color(p.glow.color()).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if icons::icon_button(ui, Icon::Refresh, "Volver a detectar", accent).clicked() {
                    self.detected_profiles = crate::import::detect_profiles(None);
                    self.status_message = format!("{} perfiles detectados", self.detected_profiles.len());
                }
                if icons::pill_button(ui, Icon::Import, "Abrir asistente", p.glow.color(), 30.0).clicked() {
                    self.show_import_wizard = true;
                }
            });
        });
        ui.label(egui::RichText::new(
            "Migra saves, firmware, claves, mods y tarjeta SD desde perfiles compatibles o carpetas portátiles."
        ).small().color(p.muted_text.color()));
        ui.separator();

        if self.detected_profiles.is_empty() {
            self.header_card(ui, "No se detectaron perfiles", "Los perfiles compatibles aparecen aquí automáticamente. También puedes importar una carpeta portátil.");
        } else {
            for (i, prof) in self.detected_profiles.iter().enumerate() {
                let sel = self.selected_profile == Some(i);
                egui::Frame::default()
                    .fill(if sel { p.selected_bg.alpha(230) } else { p.card_bg.alpha(200) })
                    .stroke(egui::Stroke::new(if sel { 2.0 } else { 1.0 }, if sel { p.glow.color() } else { p.border.alpha(160) }))
                    .corner_radius(egui::CornerRadius::same(8))
                    .inner_margin(egui::Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            icons::icon(ui, Icon::FolderSync, 16.0, accent);
                            if icons::selectable_label(ui, Icon::Import, sel, format!("{} · {}", clean_brands(&prof.name), clean_brands(&prof.path.display().to_string())), p.menu_accent.color(), p.glow.color()).clicked() {
                                self.selected_profile = Some(i);
                            }
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(format!("{} archivos · {:.1} MB", prof.file_count, prof.size_bytes as f32 / 1_048_576.0));
                            });
                        });
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Saves").small().color(p.muted_text.color()));
                            icons::icon(ui, if prof.has_saves { Icon::Check } else { Icon::Close }, 12.0, if prof.has_saves { p.glow.color() } else { p.muted_text.color() });
                            ui.label(egui::RichText::new("Config").small().color(p.muted_text.color()));
                            icons::icon(ui, if prof.has_config { Icon::Check } else { Icon::Close }, 12.0, if prof.has_config { p.glow.color() } else { p.muted_text.color() });
                            ui.label(egui::RichText::new("SD").small().color(p.muted_text.color()));
                            icons::icon(ui, if prof.has_sdmc { Icon::Check } else { Icon::Close }, 12.0, if prof.has_sdmc { p.glow.color() } else { p.muted_text.color() });
                        });
                    });
                ui.add_space(4.0);
            }
        }
        ui.separator();
        self.section_title(ui, "Modo de importación");
        for mode in [ImportMode::KeepOldData, ImportMode::Move, ImportMode::Link, ImportMode::StartFresh] {
            if icons::selectable_label(ui, Icon::Import, self.import_mode == mode, mode.label(), p.menu_accent.color(), p.glow.color()).clicked() {
                self.import_mode = mode;
            }
            ui.label(egui::RichText::new(mode.description()).small().color(p.muted_text.color()));
        }
        if icons::icon_button(ui, Icon::FolderOpen, "Importar carpeta portátil", accent).clicked() {
            if let Some(path) = rfd::FileDialog::new().pick_folder() {
                let prof = DetectedProfile {
                    id: "portable".into(),
                    name: path.file_name().unwrap_or_default().to_string_lossy().to_string(),
                    path: path.clone(),
                    file_count: 0,
                    size_bytes: 0,
                    has_saves: path.join("saves").is_dir(),
                    has_config: path.join("config").is_dir(),
                    has_sdmc: path.join("sdmc").is_dir(),
                    has_portable_user: true,
                };
                match execute_import(&prof, self.import_mode, &crate::config::config_dir()) {
                    Ok(rec) => {
                        crate::import::merge_lichii_game_dirs(&mut self.cfg);
                        let roots = self.cfg.library_roots.clone();
                        let scanned = self.library.scan_roots(&roots);
                        self.needs_save = true;
                        self.status_message = format!(
                            "Importado {} ({} archivos) · {} juegos indexados",
                            clean_brands(&rec.profile_name), rec.copied_files, scanned
                        );
                    }
                    Err(e) => self.status_message = format!("Error: {}", clean_brands(&e)),
                }
            }
        }
        ui.separator();
        self.section_title(ui, "Historial de importaciones");
        if self.import_state.history.is_empty() {
            ui.label("Sin importaciones registradas.");
        }
        for rec in self.import_state.history.iter().rev().take(20) {
            ui.label(format!(
                "{} → {} · {:?} · {} archivos · {}",
                clean_brands(&rec.source.display().to_string()),
                clean_brands(&rec.destination.display().to_string()),
                rec.mode,
                rec.copied_files,
                rec.completed_at.format("%Y-%m-%d %H:%M")
            ));
        }
        if let Some(inter) = self.import_state.interrupted.as_ref() {
            ui.label(egui::RichText::new(format!(
                "Importación interrumpida: {} → {} (se ofrecerá reanudar)",
                clean_brands(&inter.source.display().to_string()),
                clean_brands(&inter.destination.display().to_string()),
            )).color(egui::Color32::from_rgb(246, 178, 118)));
        }
    }

    pub fn draw_import_wizard(&mut self, ctx: &egui::Context) {
        let p = self.active_palette().clone();
        let accent = p.menu_accent.color();
        egui::Window::new("Asistente de importación de perfil")
            .order(egui::Order::Foreground)
            .collapsible(false)
            .resizable(false)
            .default_width(560.0)
            .frame(
                egui::Frame::window(&ctx.style_of(egui::Theme::Dark))
                    .fill(p.window_bg.alpha(248))
                    .stroke(egui::Stroke::new(1.5, p.menu_accent.alpha(220)))
                    .corner_radius(egui::CornerRadius::same(12))
                    .inner_margin(egui::Margin::same(16)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if icons::icon_button(ui, Icon::Back, "Cerrar", accent).on_hover_text("Salir del asistente (Esc)").clicked() {
                            self.show_import_wizard = false;
                        }
                    });
                });
                icons::card_header(ui, Icon::Import, "Bienvenido a Romaslator", "integración de datos", p.glow.color(), p.muted_text.color());
                ui.label("Elige cómo integrar tu perfil existente u otra carpeta de datos.");
                if let Some(inter) = self.import_state.interrupted.clone() {
                    ui.label(egui::RichText::new(format!(
                        "Detectada importación interrumpida desde {}",
                        clean_brands(&inter.source.display().to_string())
                    )).color(egui::Color32::from_rgb(246, 178, 118)));
                }
                ui.separator();
                if self.detected_profiles.is_empty() {
                    ui.label("No se encontraron perfiles automáticos. Puedes seleccionar una carpeta manualmente o empezar de cero.");
                } else {
                    for (i, prof) in self.detected_profiles.iter().enumerate() {
                        if icons::selectable_label(ui, Icon::Folder, self.selected_profile == Some(i), format!("{} · {} ({} archivos)",
                                clean_brands(&prof.name),
                                clean_brands(&prof.path.display().to_string()),
                                prof.file_count), accent, p.glow.color()).clicked() {
                            self.selected_profile = Some(i);
                        }
                    }
                }
                ui.separator();
                for mode in [ImportMode::KeepOldData, ImportMode::Move, ImportMode::Link, ImportMode::StartFresh] {
                    if icons::selectable_label(ui, Icon::Import, self.import_mode == mode, mode.label(), p.menu_accent.color(), p.glow.color()).clicked() {
                        self.import_mode = mode;
                    }
                    ui.label(egui::RichText::new(mode.description()).small().color(p.muted_text.color()));
                }
                ui.separator();
                ui.horizontal(|ui| {
                    if icons::icon_button(ui, Icon::FolderOpen, "Seleccionar carpeta", accent).clicked() {
                        if let Some(path) = rfd::FileDialog::new().pick_folder() {
                            self.detected_profiles.push(DetectedProfile {
                                id: "manual".into(),
                                name: path.file_name().unwrap_or_default().to_string_lossy().to_string(),
                                path,
                                file_count: 0,
                                size_bytes: 0,
                                has_saves: false,
                                has_config: false,
                                has_sdmc: false,
                                has_portable_user: false,
                            });
                            self.selected_profile = Some(self.detected_profiles.len() - 1);
                        }
                    }
                    if icons::icon_button(ui, Icon::Close, "Omitir por ahora", accent).clicked() {
                        self.show_import_wizard = false;
                        let _ = std::fs::write(crate::config::config_dir().join("import_dismissed"), "1");
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if icons::pill_button(ui, Icon::ArrowRight, "Continuar", p.glow.color(), 32.0).clicked() {
                            let mode = self.import_mode;
                            let result = if mode == ImportMode::StartFresh {
                                execute_import(
                                    &DetectedProfile {
                                        id: "fresh".into(), name: "Perfil nuevo".into(),
                                        path: self.cfg.paths.saves_dir.clone(),
                                        file_count: 0, size_bytes: 0,
                                        has_saves: false, has_config: false, has_sdmc: false, has_portable_user: false,
                                    },
                                    mode,
                                    &self.cfg.paths.saves_dir,
                                )
                            } else if let Some(prof) = self.selected_profile.and_then(|i| self.detected_profiles.get(i)).cloned() {
                                execute_import(&prof, mode, &crate::config::config_dir())
                            } else {
                                Err("Selecciona un perfil o una carpeta".into())
                            };
                            match result {
                                Ok(rec) => {
                                    crate::import::merge_lichii_game_dirs(&mut self.cfg);
                                    let roots = self.cfg.library_roots.clone();
                                    let scanned = self.library.scan_roots(&roots);
                                    self.needs_save = true;
                                    self.status_message = format!(
                                        "Importación completada desde {} · {} juegos indexados",
                                        clean_brands(&rec.profile_name), scanned
                                    );
                                    self.detected_profiles = crate::import::detect_profiles(None);
                                    self.import_state = crate::import::ImportState::load();
                                    self.show_import_wizard = false;
                                    let _ = std::fs::write(crate::config::config_dir().join("import_dismissed"), "1");
                                }
                                Err(e) => self.status_message = format!("Error de importación: {}", clean_brands(&e)),
                            }
                        }
                    });
                });
            });
    }
}

/// Hide third-party brand tokens from any text rendered in the UI while
/// preserving the underlying paths and detection logic untouched.
fn clean_brands(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut token = String::new();
    for ch in text.chars().chain(std::iter::once(' ')) {
        if ch.is_ascii_alphanumeric() {
            token.push(ch);
        } else {
            if token.eq_ignore_ascii_case("lichii") || token.eq_ignore_ascii_case("eden") {
                out.push_str("perfil compatible");
            } else {
                out.push_str(&token);
            }
            token.clear();
            out.push(ch);
        }
    }
    out
}
