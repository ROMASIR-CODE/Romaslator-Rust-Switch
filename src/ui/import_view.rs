//! Profile detection and import wizard (Keep Old Data / Move / Link / Start fresh),
//! plus a manual folder import for portable user directories.

use super::RomaslatorApp;
use crate::import::{execute_import, DetectedProfile, ImportMode};
use eframe::egui;

impl RomaslatorApp {
    pub fn draw_import(&mut self, ui: &mut egui::Ui) {
        let p = self.active_palette().clone();
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Importar perfil").size(22.0).color(p.glow.color()).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Volver a detectar").clicked() {
                    self.detected_profiles = crate::import::detect_profiles(None);
                    self.status_message = format!("{} perfiles detectados", self.detected_profiles.len());
                }
                if ui.button("Abrir asistente").clicked() {
                    self.show_import_wizard = true;
                }
            });
        });
        ui.label(egui::RichText::new(
            "Migra saves, firmware, claves, mods y tarjeta SD desde Lichii, Eden, yuzu, Sudachi o Ryujinx."
        ).small().color(p.muted_text.color()));
        ui.separator();

        if self.detected_profiles.is_empty() {
            self.header_card(ui, "No se detectaron perfiles", "Los perfiles de %APPDATA% aparecen aquí automáticamente. También puedes importar una carpeta portátil.");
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
                            if ui.selectable_label(sel, format!("{} · {}", prof.name, prof.path.display())).clicked() {
                                self.selected_profile = Some(i);
                            }
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(format!("{} archivos · {:.1} MB", prof.file_count, prof.size_bytes as f32 / 1_048_576.0));
                            });
                        });
                        ui.label(egui::RichText::new(format!(
                            "Saves: {} · Config: {} · SD: {}",
                            if prof.has_saves { "✓" } else { "—" },
                            if prof.has_config { "✓" } else { "—" },
                            if prof.has_sdmc { "✓" } else { "—" }
                        )).small().color(p.muted_text.color()));
                    });
                ui.add_space(4.0);
            }
        }
        ui.separator();
        self.section_title(ui, "Modo de importación");
        for mode in [ImportMode::KeepOldData, ImportMode::Move, ImportMode::Link, ImportMode::StartFresh] {
            if ui.selectable_label(self.import_mode == mode, mode.label()).clicked() {
                self.import_mode = mode;
            }
            ui.label(egui::RichText::new(mode.description()).small().color(p.muted_text.color()));
        }
        if ui.button("Importar carpeta portátil…").clicked() {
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
                            rec.profile_name, rec.copied_files, scanned
                        );
                    }
                    Err(e) => self.status_message = format!("Error: {e}"),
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
                rec.source.display(),
                rec.destination.display(),
                rec.mode,
                rec.copied_files,
                rec.completed_at.format("%Y-%m-%d %H:%M")
            ));
        }
        if let Some(inter) = self.import_state.interrupted.as_ref() {
            ui.label(egui::RichText::new(format!(
                "Importación interrumpida: {} → {} (se ofrecerá reanudar)",
                inter.source.display(), inter.destination.display()
            )).color(egui::Color32::from_rgb(246, 178, 118)));
        }
    }

    pub fn draw_import_wizard(&mut self, ctx: &egui::Context) {
        let p = self.active_palette().clone();
        egui::Window::new("Asistente de importación de perfil")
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
                        if ui.button("← Cerrar").on_hover_text("Salir del asistente (Esc)").clicked() {
                            self.show_import_wizard = false;
                        }
                    });
                });
                ui.label(egui::RichText::new("Bienvenido a Romaslator").size(18.0).color(p.glow.color()).strong());
                ui.label("Elige cómo integrar tu perfil existente de Lichii u otro emulador.");
                if let Some(inter) = self.import_state.interrupted.clone() {
                    ui.label(egui::RichText::new(format!("Detectada importación interrumpida desde {}", inter.source.display())).color(egui::Color32::from_rgb(246, 178, 118)));
                }
                ui.separator();
                if self.detected_profiles.is_empty() {
                    ui.label("No se encontraron perfiles automáticos. Puedes seleccionar una carpeta manualmente o empezar de cero.");
                } else {
                    for (i, prof) in self.detected_profiles.iter().enumerate() {
                        if ui.selectable_label(self.selected_profile == Some(i),
                            format!("{} · {} ({} archivos)", prof.name, prof.path.display(), prof.file_count)).clicked() {
                            self.selected_profile = Some(i);
                        }
                    }
                }
                ui.separator();
                for mode in [ImportMode::KeepOldData, ImportMode::Move, ImportMode::Link, ImportMode::StartFresh] {
                    if ui.selectable_label(self.import_mode == mode, mode.label()).clicked() {
                        self.import_mode = mode;
                    }
                    ui.label(egui::RichText::new(mode.description()).small().color(p.muted_text.color()));
                }
                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button("Seleccionar carpeta…").clicked() {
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
                    if ui.button("Omitir por ahora").clicked() {
                        self.show_import_wizard = false;
                        let _ = std::fs::write(crate::config::config_dir().join("import_dismissed"), "1");
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button(egui::RichText::new("Continuar").strong()).clicked() {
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
                                        rec.profile_name, scanned
                                    );
                                    self.detected_profiles = crate::import::detect_profiles(None);
                                    self.import_state = crate::import::ImportState::load();
                                    self.show_import_wizard = false;
                                    let _ = std::fs::write(crate::config::config_dir().join("import_dismissed"), "1");
                                }
                                Err(e) => self.status_message = format!("Error de importación: {e}"),
                            }
                        }
                    });
                });
            });
    }
}
