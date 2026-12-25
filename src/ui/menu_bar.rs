//! Lichii-style menu bar, toolbar, left sidebar and status line.

use super::library_view::open_in_explorer;
use super::{AppTab, LibraryFilter, LibraryView, RomaslatorApp};
use crate::emulation::{lichii_save_dir, SessionState};
use eframe::egui;

impl RomaslatorApp {
    pub fn draw_menu_bar(&mut self, root: &mut egui::Ui) {
        let p = self.active_palette().clone();
        egui::Panel::top("romaslator_top")
            .frame(
                egui::Frame::default()
                    .fill(p.panel_bg.alpha(242))
                    .stroke(egui::Stroke::new(1.0, p.border.alpha(210)))
                    .inner_margin(egui::Margin::symmetric(10, 4)),
            )
            .show(root, |ui| {
                egui::MenuBar::new().ui(ui, |ui| {
                    ui.label(egui::RichText::new("ROMASLATOR").size(15.0).color(p.glow.color()).strong());
                    ui.separator();

                    ui.menu_button("Archivo", |ui| {
                        if ui.button("Añadir juegos…").clicked() {
                            self.add_games_dialog();
                            ui.close();
                        }
                        if ui.button("Escanear carpetas de juegos").clicked() {
                            self.rescan_library();
                            ui.close();
                        }
                        ui.separator();
                        if ui.button("Abrir carpeta de juegos").clicked() {
                            if let Some(root) = self.cfg.library_roots.first() {
                                let _ = std::fs::create_dir_all(root);
                                let _ = open_in_explorer(std::path::Path::new(root));
                            }
                            ui.close();
                        }
                        if ui.button("Abrir carpeta de guardados de Lichii").clicked() {
                            let dir = lichii_save_dir("").unwrap_or_else(|| self.cfg.paths.saves_dir.clone());
                            let _ = std::fs::create_dir_all(&dir);
                            let _ = open_in_explorer(&dir);
                            ui.close();
                        }
                        ui.separator();
                        if ui.button("Importar perfil de emulador…").clicked() {
                            self.tab = AppTab::Import;
                            ui.close();
                        }
                    });

                    ui.menu_button("Emulación", |ui| {
                        if ui.add_enabled(self.selected_game.is_some(), egui::Button::new("▶ Iniciar juego")).clicked() {
                            self.launch_selected();
                            ui.close();
                        }
                        if ui.add_enabled(self.session.is_some(), egui::Button::new("■ Detener sesión")).clicked() {
                            self.stop_session();
                            ui.close();
                        }
                        if let Some(s) = self.session.as_mut() {
                            if s.state == SessionState::Running {
                                if ui.button("⏸ Pausar").clicked() {
                                    s.pause();
                                    ui.close();
                                }
                            } else if s.state == SessionState::Paused && ui.button("▶ Reanudar").clicked() {
                                s.resume();
                                ui.close();
                            }
                        }
                        ui.separator();
                        if ui.button("Ajustes del sistema y controles").clicked() {
                            self.tab = AppTab::System;
                            ui.close();
                        }
                        if ui.button("Gráficos avanzados y frame-skip").clicked() {
                            self.tab = AppTab::AdvancedGraphics;
                            ui.close();
                        }
                    });

                    ui.menu_button("Ver", |ui| {
                        for tab in [
                            AppTab::Library,
                            AppTab::AdvancedGraphics,
                            AppTab::Appearance,
                            AppTab::ModStore,
                            AppTab::System,
                            AppTab::Import,
                            AppTab::Logs,
                        ] {
                            if ui.selectable_label(self.tab == tab, tab.label()).clicked() {
                                self.tab = tab;
                                ui.close();
                            }
                        }
                        ui.separator();
                        if ui.checkbox(&mut self.show_toolbar, "Barra de herramientas").changed() {
                            self.mark_dirty();
                        }
                        if ui.checkbox(&mut self.show_statusbar, "Barra de estado").changed() {
                            self.mark_dirty();
                        }
                    });

                    ui.menu_button("Herramientas", |ui| {
                        if ui.button("Mod Store").clicked() {
                            self.tab = AppTab::ModStore;
                            ui.close();
                        }
                        if ui.button("Colores y fondos").clicked() {
                            self.tab = AppTab::Appearance;
                            ui.close();
                        }
                        if ui.button("Registros y sesión").clicked() {
                            self.tab = AppTab::Logs;
                            ui.close();
                        }
                        ui.separator();
                        if ui.button("Restaurar tema pino mate").clicked() {
                            self.restore_pine_theme();
                            ui.close();
                        }
                    });

                    ui.menu_button("Ayuda", |ui| {
                        ui.label(egui::RichText::new("Romaslator 1.0.0").strong());
                        ui.label("Frontend Switch 1 / Switch 2");
                        ui.label("Atajos: doble clic = iniciar · clic derecho = menú del juego");
                        ui.separator();
                        if ui.button("Abrir carpeta de documentación").clicked() {
                            let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs");
                            let _ = open_in_explorer(&dir);
                            ui.close();
                        }
                    });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if let Some(s) = self.session.as_ref() {
                            if s.state == SessionState::Running {
                                ui.label(egui::RichText::new(format!("{:.0} FPS", s.fps_ema)).color(p.glow.color()).strong());
                            }
                        }
                        ui.label(egui::RichText::new("switch 1 + 2").size(11.0).color(p.muted_text.color()));
                    });
                });

                if self.show_toolbar {
                    ui.separator();
                    ui.horizontal(|ui| {
                        if ui.button("＋ Añadir juegos").clicked() {
                            self.add_games_dialog();
                        }
                        if ui.button("↻ Escanear").clicked() {
                            self.rescan_library();
                        }
                        ui.separator();

                        match self.session.as_ref().map(|s| s.state) {
                            Some(SessionState::Running) => {
                                if ui.button("■ Detener").clicked() {
                                    self.stop_session();
                                }
                                if ui.button("⏸ Pausa").clicked() {
                                    if let Some(s) = self.session.as_mut() { s.pause(); }
                                }
                            }
                            Some(SessionState::Paused) => {
                                if ui.button("▶ Reanudar").clicked() {
                                    if let Some(s) = self.session.as_mut() { s.resume(); }
                                }
                            }
                            _ => {
                                if ui.add_enabled(self.selected_game.is_some(), egui::Button::new("▶ Iniciar")).clicked() {
                                    self.launch_selected();
                                }
                            }
                        }
                        ui.separator();

                        let fav = self.library_filter == LibraryFilter::Favorites;
                        if ui.selectable_label(fav, "★ Favoritos").clicked() {
                            self.library_filter = if fav { LibraryFilter::All } else { LibraryFilter::Favorites };
                            self.active_root = None;
                        }
                        let grid = self.library_view == LibraryView::Grid;
                        if ui.selectable_label(grid, "▦ Cuadrícula").clicked() {
                            self.library_view = LibraryView::Grid;
                        }
                        if ui.selectable_label(!grid, "☰ Lista").clicked() {
                            self.library_view = LibraryView::List;
                        }
                        ui.label("Tamaño");
                        ui.add_sized([90.0, 20.0], egui::Slider::new(&mut self.cover_scale, 0.6..=1.8).show_value(false));

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let response = ui.add(
                                egui::TextEdit::singleline(&mut self.search)
                                    .hint_text("Buscar juegos…")
                                    .desired_width(200.0),
                            );
                            if ui.button("✕").clicked() {
                                self.search.clear();
                            }
                            if response.changed() && self.tab != AppTab::Library {
                                self.tab = AppTab::Library;
                            }
                        });
                    });
                }
            });
    }

    pub fn draw_sidebar(&mut self, ui: &mut egui::Ui) {
        let p = self.active_palette().clone();
        egui::Panel::left("romaslator_sidebar")
            .resizable(true)
            .default_size(205.0)
            .min_size(155.0)
            .max_size(360.0)
            .frame(
                egui::Frame::default()
                    .fill(p.window_bg.alpha(226))
                    .stroke(egui::Stroke::new(1.0, p.border.alpha(170)))
                    .inner_margin(egui::Margin::symmetric(10, 8)),
            )
            .show(ui, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    self.section_title(ui, "Biblioteca");

                    let total = self.library.games.len();
                    let favs = self.library.games.iter().filter(|g| g.favorite).count();
                    let recent = self.library.games.iter().filter(|g| g.last_played.is_some()).count();

                    for (filter, count) in [
                        (LibraryFilter::All, total),
                        (LibraryFilter::Favorites, favs),
                        (LibraryFilter::Recent, recent),
                    ] {
                        let active = self.library_filter == filter && self.active_root.is_none();
                        if ui.selectable_label(active, format!("{}  ({count})", filter.label())).clicked() {
                            self.library_filter = filter;
                            self.active_root = None;
                        }
                    }

                    ui.add_space(8.0);
                    self.section_title(ui, "Carpetas de juegos");
                    let roots = self.cfg.library_roots.clone();
                    for root in &roots {
                        let active = self.active_root.as_deref() == Some(root.as_path());
                        ui.horizontal(|ui| {
                            let raw = root
                                .file_name()
                                .and_then(|s| s.to_str())
                                .map(|s| s.to_owned())
                                .unwrap_or_else(|| root.to_string_lossy().into_owned());
                            let name = truncate(&raw, 18);
                            if ui.selectable_label(active, name).clicked() {
                                self.active_root = Some(root.clone());
                                self.library_filter = LibraryFilter::All;
                                self.tab = AppTab::Library;
                            }
                            if ui.small_button("📂").on_hover_text("Abrir carpeta").clicked() {
                                let _ = open_in_explorer(root);
                            }
                        });
                    }
                    if ui.small_button("＋ Añadir carpeta…").clicked() {
                        if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                            if !self.cfg.library_roots.contains(&dir) {
                                self.cfg.library_roots.push(dir);
                                self.mark_dirty();
                                self.rescan_library();
                            }
                        }
                    }

                    ui.add_space(8.0);
                    self.section_title(ui, "Consola");
                    let mode = self.cfg.system.console_mode.label();
                    ui.label(egui::RichText::new(format!("Modo: {mode}")).color(p.menu_accent.color()));
                    if ui.small_button("Configurar sistema…").clicked() {
                        self.tab = AppTab::System;
                    }

                    ui.add_space(8.0);
                    self.section_title(ui, "Herramientas");
                    for (tab, icon) in [
                        (AppTab::AdvancedGraphics, "⚙"),
                        (AppTab::Appearance, "◐"),
                        (AppTab::ModStore, "✦"),
                        (AppTab::Import, "⇄"),
                        (AppTab::Logs, "≡"),
                    ] {
                        if ui.selectable_label(self.tab == tab, format!("{icon} {}", tab.label())).clicked() {
                            self.tab = tab;
                        }
                    }

                    ui.add_space(8.0);
                    self.section_title(ui, "Lichii");
                    if ui.small_button("Carpeta de guardados").clicked() {
                        let dir = lichii_save_dir("").unwrap_or_else(|| self.cfg.paths.saves_dir.clone());
                        let _ = std::fs::create_dir_all(&dir);
                        let _ = open_in_explorer(&dir);
                    }
                    let mut auto = self.cfg.system.auto_load_saves;
                    if ui.checkbox(&mut auto, "Cargar guardados al lanzar").changed() {
                        self.cfg.system.auto_load_saves = auto;
                        self.mark_dirty();
                    }
                });
            });
    }

    pub fn draw_status_bar(&mut self, root: &mut egui::Ui) {
        if !self.show_statusbar {
            return;
        }
        let p = self.active_palette().clone();
        egui::Panel::bottom("romaslator_status")
            .frame(
                egui::Frame::default()
                    .fill(p.window_bg.alpha(238))
                    .stroke(egui::Stroke::new(1.0, p.border.alpha(150)))
                    .inner_margin(egui::Margin::symmetric(12, 4)),
            )
            .show(root, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(&self.status_message).size(11.0).color(p.muted_text.color()));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let fs = &self.cfg.graphics.frameskip;
                        ui.label(
                            egui::RichText::new(format!(
                                "Frame-skip: {} · {}/{} FPS · mods: {} · juegos: {}",
                                fs.mode.label(),
                                fs.target_fps,
                                self.cfg.graphics.fps_limit,
                                self.mod_store.state.installed.len(),
                                self.library.games.len()
                            ))
                            .size(11.0)
                            .color(p.menu_accent.color()),
                        );
                    });
                });
            });
    }

    pub fn add_games_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Juegos Switch", &["nsp", "xci", "nro", "nca", "nup"])
            .pick_file()
        {
            if self.library.add_file(path.clone()) {
                self.status_message = format!("Añadido: {}", path.display());
                let _ = self.library.save();
            } else {
                self.status_message = "Archivo no válido o ya en la biblioteca".into();
            }
        }
    }

    pub fn rescan_library(&mut self) {
        let n = self.library.scan_roots(&self.cfg.library_roots);
        let _ = self.library.save();
        self.status_message = format!("Escaneo completado · {n} archivos de juego");
    }

    pub fn restore_pine_theme(&mut self) {
        use crate::theme::Palette;
        use crate::wallpaper::WallpaperConfig;
        self.cfg.theme.palette = Palette::default_pine();
        self.cfg.theme.preset = "Pino Mate".into();
        self.cfg.theme.wallpaper = WallpaperConfig::default();
        self.wallpaper_engine.invalidate();
        self.mark_dirty();
        self.status_message = "Tema pino mate restaurado".into();
    }
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_owned()
    } else {
        format!("{}…", s.chars().take(max.saturating_sub(1)).collect::<String>())
    }
}
