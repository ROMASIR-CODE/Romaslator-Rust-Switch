//! Menu bar, toolbar, left sidebar and status line, all with contextual
//! vector icons and Romaslator-only labels.

use super::library_view::open_in_explorer;
use super::{AppTab, LibraryFilter, LibraryView, OPTION_TABS, RomaslatorApp};
use crate::emulation::{legacy_save_dir, SessionState};
use crate::icons::{self, Icon};
use eframe::egui;

impl RomaslatorApp {
    pub fn draw_menu_bar(&mut self, root: &mut egui::Ui) {
        let p = self.active_palette().clone();
        let accent = p.menu_accent.color();
        egui::Panel::top("romaslator_top")
            .frame(
                egui::Frame::default()
                    .fill(p.panel_bg.color())
                    .stroke(egui::Stroke::new(1.0, p.border.color()))
                    .inner_margin(egui::Margin::symmetric(10, 4)),
            )
            .show(root, |ui| {
                egui::MenuBar::new().ui(ui, |ui| {
                    icons::icon(ui, Icon::Game, 17.0, p.glow.color());
                    ui.add_space(3.0);
                    ui.label(egui::RichText::new("ROMASLATOR").size(15.0).color(p.glow.color()).strong());
                    ui.separator();

                    icons::menu_button(ui, Icon::Folder, "Archivo", p.menu_accent.color(), |ui| {
                        if icons::icon_button(ui, Icon::Add, "Añadir juegos", accent).clicked() {
                            self.add_games_dialog();
                            ui.close();
                        }
                        if icons::icon_button(ui, Icon::Scan, "Escanear carpetas", accent).clicked() {
                            self.rescan_library();
                            ui.close();
                        }
                        ui.separator();
                        if icons::icon_button(ui, Icon::FolderOpen, "Carpeta de juegos", accent).clicked() {
                            if let Some(root) = self.cfg.library_roots.first() {
                                let _ = std::fs::create_dir_all(root);
                                let _ = open_in_explorer(root);
                            }
                            ui.close();
                        }
                        if icons::icon_button(ui, Icon::Save, "Carpeta de guardados", accent).clicked() {
                            let dir = legacy_save_dir("").unwrap_or_else(|| self.cfg.paths.saves_dir.clone());
                            let _ = std::fs::create_dir_all(&dir);
                            let _ = open_in_explorer(&dir);
                            ui.close();
                        }
                        ui.separator();
                        if icons::icon_button(ui, Icon::Import, "Importar perfil", accent).clicked() {
                            self.tab = AppTab::Import;
                            ui.close();
                        }
                    });

                    icons::menu_button(ui, Icon::Play, "Emulación", p.menu_accent.color(), |ui| {
                        if ui.add_enabled(self.selected_game.is_some(), |ui: &mut egui::Ui| {
                            icons::pill_button(ui, Icon::Play, "Iniciar en pantalla completa", p.glow.color(), 30.0)
                        }).clicked() {
                            self.launch_selected();
                            ui.close();
                        }
                        if ui.add_enabled(self.session.is_some(), |ui: &mut egui::Ui| {
                            icons::pill_button(ui, Icon::Stop, "Detener sesión", accent, 30.0)
                        }).clicked() {
                            self.stop_session();
                            ui.close();
                        }
                        if let Some(s) = self.session.as_mut() {
                            if s.state == SessionState::Running {
                                if icons::icon_button(ui, Icon::Pause, "Pausar", accent).clicked() {
                                    s.pause();
                                    ui.close();
                                }
                            } else if s.state == SessionState::Paused
                                && icons::icon_button(ui, Icon::Resume, "Reanudar", accent).clicked()
                            {
                                s.resume();
                                ui.close();
                            }
                        }
                        ui.separator();
                        if icons::icon_button(ui, Icon::Expand, "Pantalla completa al lanzar", accent).clicked() {
                            self.cfg.launch_fullscreen = !self.cfg.launch_fullscreen;
                            self.mark_dirty();
                            ui.close();
                        }
                        if icons::icon_button(ui, Icon::Eye, "Ocultar ventana al jugar", accent).clicked() {
                            self.cfg.hide_window_on_launch = !self.cfg.hide_window_on_launch;
                            self.mark_dirty();
                            ui.close();
                        }
                        ui.separator();
                        if icons::icon_button(ui, Icon::Settings, "Opciones del emulador", accent).clicked() {
                            self.tab = AppTab::Options;
                            ui.close();
                        }
                        if icons::icon_button(ui, Icon::Controller, "Sistema y controles", accent).clicked() {
                            self.tab = AppTab::System;
                            ui.close();
                        }
                        if icons::icon_button(ui, Icon::Display, "Gráficos avanzados", accent).clicked() {
                            self.tab = AppTab::AdvancedGraphics;
                            ui.close();
                        }
                    });

                    icons::menu_button(ui, Icon::Display, "Ver", p.menu_accent.color(), |ui| {
                        for tab in [
                            AppTab::Library,
                            AppTab::Options,
                            AppTab::Amiibo,
                            AppTab::AdvancedGraphics,
                            AppTab::Appearance,
                            AppTab::ModStore,
                            AppTab::System,
                            AppTab::Import,
                            AppTab::Logs,
                            AppTab::Benchmark,
                        ] {
                            if icons::selectable_label(ui, Icon::Settings, self.tab == tab, tab.label(), accent, p.glow.color()).clicked() {
                                self.tab = tab;
                                ui.close();
                            }
                        }
                        ui.separator();
                        if icons::checkbox(ui, Icon::Display, &mut self.show_toolbar, "Barra de herramientas", accent).changed() {
                            self.mark_dirty();
                        }
                        if icons::checkbox(ui, Icon::Display, &mut self.show_statusbar, "Barra de estado", accent).changed() {
                            self.mark_dirty();
                        }
                    });

                    icons::menu_button(ui, Icon::Amiibo, "Herramientas", p.menu_accent.color(), |ui| {
                        if icons::icon_button(ui, Icon::Amiibo, "Amiibo", accent).clicked() {
                            self.tab = AppTab::Amiibo;
                            ui.close();
                        }
                        if icons::icon_button(ui, Icon::Store, "Mod Store", accent).clicked() {
                            self.tab = AppTab::ModStore;
                            ui.close();
                        }
                        if icons::icon_button(ui, Icon::Palette, "Arte del juego…", accent).clicked() {
                            let idx = self.selected_game.unwrap_or(0);
                            if !self.library.games.is_empty() {
                                self.open_game_artwork(idx.min(self.library.games.len() - 1));
                            }
                            ui.close();
                        }
                        if icons::icon_button(ui, Icon::Palette, "Colores y fondos", accent).clicked() {
                            self.tab = AppTab::Appearance;
                            ui.close();
                        }
                        if icons::icon_button(ui, Icon::Logs, "Registros y sesión", accent).clicked() {
                            self.tab = AppTab::Logs;
                            ui.close();
                        }
                        if icons::icon_button(ui, Icon::Bolt, "Benchmark comparativo", accent).clicked() {
                            self.tab = AppTab::Benchmark;
                            ui.close();
                        }
                        ui.separator();
                        if icons::icon_button(ui, Icon::Shield, "Claves del sistema…", accent).clicked() {
                            self.keys_dialog_status = None;
                            self.show_keys_dialog = true;
                            ui.close();
                        }
                        if icons::icon_button(ui, Icon::Download, "Buscar actualizaciones…", accent).clicked() {
                            self.start_update_check();
                            ui.close();
                        }
                        ui.separator();
                        if icons::icon_button(ui, Icon::Restore, "Restaurar tema pino mate", accent).clicked() {
                            self.restore_pine_theme();
                            ui.close();
                        }
                    });

                    icons::menu_button(ui, Icon::Play, "Ayuda", p.menu_accent.color(), |ui| {
                        ui.label(egui::RichText::new(format!("Romaslator {}", env!("CARGO_PKG_VERSION"))).strong());
                        ui.label("Frontend Switch 1 / Switch 2");
                        ui.label("Atajos: doble clic = iniciar · clic derecho = menú del juego");
                        ui.separator();
                        if icons::icon_button(ui, Icon::Download, "Buscar actualizaciones…", accent).clicked() {
                            self.start_update_check();
                            ui.close();
                        }
                        if icons::icon_button(ui, Icon::FolderOpen, "Documentación", accent).clicked() {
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
                    egui::ScrollArea::horizontal().id_salt("romaslator_toolbar").show(ui, |ui| {
                    ui.horizontal(|ui| {
                        if icons::icon_button(ui, Icon::Add, "Añadir juegos", accent).clicked() {
                            self.add_games_dialog();
                        }
                        if icons::icon_button(ui, Icon::Refresh, "Escanear", accent).clicked() {
                            self.rescan_library();
                        }
                        ui.separator();

                        match self.session.as_ref().map(|s| s.state) {
                            Some(SessionState::Running) => {
                                if icons::icon_button(ui, Icon::Stop, "Detener", accent).clicked() {
                                    self.stop_session();
                                }
                                if icons::icon_button(ui, Icon::Pause, "Pausa", accent).clicked() {
                                    if let Some(s) = self.session.as_mut() { s.pause(); }
                                }
                            }
                            Some(SessionState::Paused) => {
                                if icons::icon_button(ui, Icon::Resume, "Reanudar", accent).clicked() {
                                    if let Some(s) = self.session.as_mut() { s.resume(); }
                                }
                            }
                            _ => {
                                if ui.add_enabled(self.selected_game.is_some(), |ui: &mut egui::Ui| {
                                    icons::pill_button(ui, Icon::Play, "Iniciar", p.glow.color(), 32.0)
                                }).clicked() {
                                    self.launch_selected();
                                }
                            }
                        }
                        ui.separator();

                        let fav = self.library_filter == LibraryFilter::Favorites;
                        if icons::icon_button(ui, Icon::Star, if fav { "Favoritos (activo)" } else { "Favoritos" }, if fav { p.glow.color() } else { accent }).clicked() {
                            self.library_filter = if fav { LibraryFilter::All } else { LibraryFilter::Favorites };
                            self.active_root = None;
                        }
                        let grid = self.library_view == LibraryView::Grid;
                        if icons::icon_button(ui, Icon::Grid, "Cuadrícula", if grid { p.glow.color() } else { accent }).clicked() {
                            self.library_view = LibraryView::Grid;
                        }
                        if icons::icon_button(ui, Icon::List, "Lista", if !grid { p.glow.color() } else { accent }).clicked() {
                            self.library_view = LibraryView::List;
                        }
                        ui.label("Tamaño");
                        ui.add_sized([90.0, 20.0], egui::Slider::new(&mut self.cover_scale, 0.6..=1.8).show_value(false));

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if !self.search.is_empty()
                                && icons::icon_only_button(ui, Icon::Close, "Limpiar búsqueda", accent, 24.0).clicked()
                            {
                                self.search.clear();
                            }
                            let response = ui.add(
                                egui::TextEdit::singleline(&mut self.search)
                                    .hint_text("Buscar juegos por nombre…")
                                    .desired_width(230.0)
                                    .frame(
                                        egui::Frame::default()
                                            .fill(p.panel_bg.alpha(225))
                                            .stroke(egui::Stroke::new(1.0, p.menu_accent.alpha(180)))
                                            .corner_radius(egui::CornerRadius::same(8))
                                            .inner_margin(egui::Margin::symmetric(8, 3)),
                                    ),
                            );
                            icons::icon(ui, Icon::Search, 15.0, p.glow.color());
                            if response.changed() && self.tab != AppTab::Library {
                                self.tab = AppTab::Library;
                            }
                        });
                    });
                    });
                }
            });
    }

    pub fn draw_sidebar(&mut self, ui: &mut egui::Ui) {
        let p = self.active_palette().clone();
        let accent = p.menu_accent.color();
        let sidebar = egui::Panel::left("romaslator_sidebar")
            .resizable(true)
            .default_size(186.0)
            .min_size(150.0)
            .max_size(300.0)
            .frame(
                egui::Frame::default()
                    .fill(p.window_bg.color())
                    .stroke(egui::Stroke::new(1.0, p.border.color()))
                    .inner_margin(egui::Margin::symmetric(8, 6)),
            )
            .show(ui, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    self.section_title(ui, "Biblioteca");

                    let total = self.library.games.len();
                    let favs = self.library.games.iter().filter(|g| g.favorite).count();
                    let recent = self.library.games.iter().filter(|g| g.last_played.is_some()).count();

                    for (filter, icon, count) in [
                        (LibraryFilter::All, Icon::Library, total),
                        (LibraryFilter::Favorites, Icon::Star, favs),
                        (LibraryFilter::Recent, Icon::Clock, recent),
                    ] {
                        let active = self.library_filter == filter && self.active_root.is_none();
                        if icons::pill_button(ui, icon, &format!("{} ({count})", filter.label()),
                            if active { p.glow.color() } else { accent }, 30.0).clicked() {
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
                            if icons::icon_button(ui, Icon::Folder, &name, if active { p.glow.color() } else { accent }).clicked() {
                                self.active_root = Some(root.clone());
                                self.library_filter = LibraryFilter::All;
                                self.tab = AppTab::Library;
                            }
                            if icons::icon_only_button(ui, Icon::FolderOpen, "Abrir carpeta", accent, 24.0).clicked() {
                                let _ = open_in_explorer(root);
                            }
                        });
                    }
                    if icons::icon_button(ui, Icon::Add, "Añadir carpeta", accent).clicked() {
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
                    ui.label(egui::RichText::new(format!("Modo: {mode}")).color(accent));
                    if icons::icon_button(ui, Icon::Settings, "Configurar sistema", accent).clicked() {
                        self.tab = AppTab::System;
                    }

                    ui.add_space(8.0);
                    self.section_title(ui, "Opciones y herramientas");
                    for (tab, icon) in [
                        (AppTab::Options, Icon::Settings),
                        (AppTab::Amiibo, Icon::Amiibo),
                        (AppTab::AdvancedGraphics, Icon::Display),
                        (AppTab::Appearance, Icon::Palette),
                        (AppTab::ModStore, Icon::Store),
                        (AppTab::Import, Icon::Import),
                        (AppTab::Logs, Icon::Logs),
                        (AppTab::Benchmark, Icon::Bolt),
                    ] {
                        if icons::pill_button(ui, icon, tab.label(), if self.tab == tab { p.glow.color() } else { accent }, 30.0).clicked() {
                            self.tab = tab;
                        }
                    }
                    ui.add_space(6.0);
                    icons::card_header(ui, Icon::Expand, "Lanzamiento", "", accent, p.muted_text.color());
                    let mut fs = self.cfg.launch_fullscreen;
                    let mut hide = self.cfg.hide_window_on_launch;
                    if icons::checkbox(ui, Icon::Expand, &mut fs, "Pantalla completa", p.menu_accent.color()).changed() {
                        self.cfg.launch_fullscreen = fs;
                        self.mark_dirty();
                    }
                    if icons::checkbox(ui, Icon::Eye, &mut hide, "Ocultar ventana al jugar", p.menu_accent.color()).changed() {
                        self.cfg.hide_window_on_launch = hide;
                        self.mark_dirty();
                    }

                    ui.add_space(8.0);
                    self.section_title(ui, "Guardados");
                    if icons::icon_button(ui, Icon::Save, "Carpeta de guardados", accent).clicked() {
                        let dir = legacy_save_dir("").unwrap_or_else(|| self.cfg.paths.saves_dir.clone());
                        let _ = std::fs::create_dir_all(&dir);
                        let _ = open_in_explorer(&dir);
                    }
                    let mut auto = self.cfg.system.auto_load_saves;
                    if icons::checkbox(ui, Icon::Restore, &mut auto, "Cargar guardados al lanzar", p.menu_accent.color()).changed() {
                        self.cfg.system.auto_load_saves = auto;
                        self.mark_dirty();
                    }
                    let _ = OPTION_TABS.len();
                });
            });
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::NULL.with("romaslator_sidebar_width"), sidebar.response.rect.width()));
    }

    pub fn draw_status_bar(&mut self, root: &mut egui::Ui) {
        if !self.show_statusbar {
            return;
        }
        let p = self.active_palette().clone();
        egui::Panel::bottom("romaslator_status")
            .frame(
                egui::Frame::default()
                    .fill(p.window_bg.color())
                    .stroke(egui::Stroke::new(1.0, p.border.color()))
                    .inner_margin(egui::Margin::symmetric(12, 4)),
            )
            .show(root, |ui| {
                ui.horizontal(|ui| {
                    icons::icon(ui, Icon::Info, 13.0, p.menu_accent.color());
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
