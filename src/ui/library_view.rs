//! Romaslator game library: portrait cover grid, compact list, context menu,
//! details panel, per-game add-ons, mods and quick actions.

use super::{LibraryView, RomaslatorApp};
use crate::emulation::legacy_save_dir;
use eframe::egui;
use std::collections::HashMap;

impl RomaslatorApp {
    pub fn draw_library(&mut self, ui: &mut egui::Ui) {
        let p = self.active_palette().clone();
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Biblioteca").size(20.0).color(p.glow.color()).strong());
            let filter = self.library_filter.label();
            if let Some(root) = &self.active_root {
                let name = root
                    .file_name()
                    .and_then(|s| s.to_str())
                    .map(|s| s.to_owned())
                    .unwrap_or_else(|| root.to_string_lossy().into_owned());
                ui.label(egui::RichText::new(format!("· {name}")).size(12.0).color(p.muted_text.color()));
            } else {
                ui.label(egui::RichText::new(format!("· {filter}")).size(12.0).color(p.muted_text.color()));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(format!("{} juegos", self.library.games.len()));
            });
        });
        ui.separator();

        let ids = self.filtered_games();
        if ids.is_empty() {
            self.header_card(
                ui,
                "No hay juegos que coincidan",
                "Añade archivos NSP / XCI / NRO / NCA / NUP o escanea las carpetas de juegos en la barra lateral.",
            );
            ui.add_space(8.0);
            self.draw_game_details(ui);
            return;
        }

        let grid_height = (ui.available_height() - 220.0).max(220.0);
        egui::ScrollArea::vertical()
            .id_salt("romaslator_game_grid")
            .max_height(grid_height)
            .auto_shrink([false, false])
            .show(ui, |ui| match self.library_view {
                LibraryView::Grid => self.draw_library_grid(ui, &ids),
                LibraryView::List => self.draw_library_list(ui, &ids),
            });

        ui.separator();
        self.draw_game_details(ui);
    }

    fn draw_library_grid(&mut self, ui: &mut egui::Ui, ids: &[usize]) {
        let p = self.active_palette().clone();
        let card_w = (150.0 * self.cover_scale).clamp(96.0, 280.0);
        let cover_h = card_w * 1.5;
        let label_h = 52.0;
        let cell_w = card_w + 14.0;
        let cell_h = cover_h + label_h + 14.0;
        let cols = ((ui.available_width() / cell_w).floor().max(1.0)) as usize;

        for chunk in ids.chunks(cols) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                for &idx in chunk {
                    let game = &self.library.games[idx];
                    let is_sel = self.selected_game == Some(idx);
                    let (rect, resp) = ui.allocate_exact_size(egui::vec2(cell_w, cell_h), egui::Sense::click());
                    let inner = egui::Rect::from_min_size(rect.min + egui::vec2(2.0, 2.0), egui::vec2(card_w, cover_h + label_h));
                    let radius = egui::CornerRadius::same(self.cfg.theme.card_radius.round().clamp(0.0, 255.0) as u8);
                    let fill = if is_sel {
                        p.selected_bg.alpha(245)
                    } else if self.cfg.theme.dim_inactive_cards && self.selected_game.is_some() {
                        p.card_bg.alpha(190)
                    } else {
                        p.card_bg.alpha(215)
                    };
                    let stroke = if is_sel || resp.hovered() {
                        egui::Stroke::new(2.0, p.glow.color())
                    } else {
                        egui::Stroke::new(1.0, p.border.alpha(165))
                    };
                    ui.painter().rect_filled(inner, radius, fill);
                    ui.painter().rect_stroke(inner, radius, stroke, egui::StrokeKind::Inside);

                    let cover_rect = egui::Rect::from_min_size(rect.min + egui::vec2(2.0, 2.0), egui::vec2(card_w, cover_h));
                    let tex = cover_texture(ui.ctx(), &mut self.cover_cache, game);
                    if let Some(tex) = tex {
                        ui.painter().image(
                            tex.id(),
                            cover_rect,
                            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                            egui::Color32::WHITE,
                        );
                    } else {
                        ui.painter().rect_filled(cover_rect, radius, p.button_bg.alpha(230));
                        ui.painter().text(
                            cover_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            format!("{}\n{}", game.format.label(), game.detected_container),
                            egui::FontId::proportional(11.0),
                            p.menu_accent.color(),
                        );
                    }

                    if game.favorite {
                        crate::icons::Icon::Star.paint(
                            ui,
                            egui::Rect::from_center_size(
                                egui::pos2(cover_rect.max.x - 14.0, cover_rect.min.y + 14.0),
                                egui::Vec2::splat(16.0),
                            ),
                            p.glow.color(),
                        );
                    }

                    ui.painter().text(
                        egui::pos2(inner.min.x + 8.0, cover_rect.max.y + 7.0),
                        egui::Align2::LEFT_TOP,
                        truncate(&game.title, 22),
                        egui::FontId::proportional(12.0),
                        p.text.color(),
                    );
                    ui.painter().text(
                        egui::pos2(inner.min.x + 8.0, cover_rect.max.y + 26.0),
                        egui::Align2::LEFT_TOP,
                        format!("{} · {}", game.format.label(), game.size_label()),
                        egui::FontId::proportional(10.0),
                        p.muted_text.color(),
                    );

                    if resp.clicked() {
                        self.selected_game = Some(idx);
                    }
                    if resp.double_clicked() {
                        self.selected_game = Some(idx);
                        self.launch_selected();
                    }
                    self.game_context_menu(&resp, idx);
                }
            });
            ui.add_space(8.0);
        }
    }

    fn draw_library_list(&mut self, ui: &mut egui::Ui, ids: &[usize]) {
        let p = self.active_palette().clone();
        let row_h = 64.0;
        let thumb_w = 38.0;
        for &idx in ids {
            let game = &self.library.games[idx];
            let is_sel = self.selected_game == Some(idx);
            let (rect, resp) = ui.allocate_exact_size(
                egui::vec2(ui.available_width().max(320.0), row_h),
                egui::Sense::click(),
            );
            let fill = if is_sel { p.selected_bg.alpha(240) } else { p.card_bg.alpha(180) };
            let stroke = if is_sel { egui::Stroke::new(1.5, p.glow.color()) } else { egui::Stroke::new(1.0, p.border.alpha(120)) };
            ui.painter().rect_filled(rect, egui::CornerRadius::same(6), fill);
            ui.painter().rect_stroke(rect, egui::CornerRadius::same(6), stroke, egui::StrokeKind::Inside);

            let thumb = egui::Rect::from_min_size(rect.min + egui::vec2(8.0, 6.0), egui::vec2(thumb_w, row_h - 12.0));
            if let Some(tex) = cover_texture(ui.ctx(), &mut self.cover_cache, game) {
                ui.painter().image(
                    tex.id(),
                    thumb,
                    egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                    egui::Color32::WHITE,
                );
            } else {
                ui.painter().rect_filled(thumb, egui::CornerRadius::same(4), p.button_bg.alpha(230));
                ui.painter().text(
                    thumb.center(),
                    egui::Align2::CENTER_CENTER,
                    game.format.label(),
                    egui::FontId::proportional(9.0),
                    p.menu_accent.color(),
                );
            }

            let mut tx = thumb.max.x + 12.0;
            if game.favorite {
                crate::icons::Icon::Star.paint(
                    ui,
                    egui::Rect::from_min_size(egui::pos2(tx, rect.min.y + 10.0), egui::Vec2::splat(14.0)),
                    p.glow.color(),
                );
                tx += 18.0;
            }
            ui.painter().text(
                egui::pos2(tx, rect.min.y + 10.0),
                egui::Align2::LEFT_TOP,
                truncate(&game.title, 60),
                egui::FontId::proportional(13.0),
                p.text.color(),
            );
            ui.painter().text(
                egui::pos2(tx, rect.min.y + 31.0),
                egui::Align2::LEFT_TOP,
                format!("{} · {} · {} · {}", game.title_id, game.format.label(), game.size_label(), game.detected_container),
                egui::FontId::proportional(10.0),
                p.muted_text.color(),
            );
            let play = if game.playtime_minutes > 0 {
                format!("{} min", game.playtime_minutes)
            } else {
                "sin sesión".into()
            };
            ui.painter().text(
                egui::pos2(rect.max.x - 12.0, rect.min.y + 10.0),
                egui::Align2::RIGHT_TOP,
                play,
                egui::FontId::proportional(10.0),
                p.muted_text.color(),
            );

            if resp.clicked() {
                self.selected_game = Some(idx);
            }
            if resp.double_clicked() {
                self.selected_game = Some(idx);
                self.launch_selected();
            }
            self.game_context_menu(&resp, idx);
            ui.add_space(3.0);
        }
    }

    fn game_context_menu(&mut self, resp: &egui::Response, idx: usize) {
        resp.context_menu(|ui| {
            use crate::icons::{self, Icon};
            let p = self.active_palette().clone();
            let accent = p.menu_accent.color();
            let game = self.library.games[idx].clone();
            if icons::icon_button(ui, Icon::Play, "Iniciar en pantalla completa", p.glow.color()).clicked() {
                self.selected_game = Some(idx);
                self.launch_selected();
                ui.close();
            }
            if icons::icon_button(ui, Icon::Star, if game.favorite { "Quitar de favoritos" } else { "Añadir a favoritos" }, accent).clicked() {
                self.library.games[idx].favorite = !game.favorite;
                let _ = self.library.save();
                ui.close();
            }
            ui.separator();
            if icons::icon_button(ui, Icon::Save, "Abrir carpeta de guardados", accent).clicked() {
                let dir = legacy_save_dir(&game.title_id)
                    .unwrap_or_else(|| self.cfg.paths.saves_dir.join(&game.title_id));
                let _ = std::fs::create_dir_all(&dir);
                let _ = open_in_explorer(&dir);
                ui.close();
            }
            if icons::icon_button(ui, Icon::Store, "Abrir carpeta de mods", accent).clicked() {
                let dir = self.cfg.paths.mods_dir.join("load").join(&game.title_id);
                let _ = std::fs::create_dir_all(&dir);
                let _ = open_in_explorer(&dir);
                ui.close();
            }
            if icons::icon_button(ui, Icon::FolderOpen, "Abrir carpeta del juego", accent).clicked() {
                if let Some(parent) = game.path.parent() {
                    let _ = open_in_explorer(parent);
                }
                ui.close();
            }
            ui.separator();
            if icons::icon_button(ui, Icon::Upload, "Enviar informe de compatibilidad", accent).clicked() {
                self.selected_game = Some(idx);
                self.show_report_editor = true;
                self.report_notes.clear();
                ui.close();
            }
        });
    }

    fn draw_game_details(&mut self, ui: &mut egui::Ui) {
        let Some(idx) = self.selected_game else {
            self.header_card(ui, "Sin juego seleccionado", "Haz clic en una carátula para ver ajustes por juego, add-ons y mods.");
            return;
        };
        if idx >= self.library.games.len() {
            self.selected_game = None;
            return;
        }
        let p = self.active_palette().clone();
        let mut game = self.library.games[idx].clone();
        let mut do_launch = false;
        ui.horizontal(|ui| {
            ui.heading(egui::RichText::new(&game.title).color(p.glow.color()));
            ui.label(egui::RichText::new(format!("[{}]", game.title_id)).color(p.muted_text.color()));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if crate::icons::pill_button(ui, crate::icons::Icon::Play, "Lanzar en pantalla completa", p.glow.color(), 30.0).clicked() {
                    do_launch = true;
                }
                if crate::icons::icon_button(ui, crate::icons::Icon::Upload, "Enviar informe de compatibilidad", p.menu_accent.color()).clicked() {
                    self.show_report_editor = true;
                    self.report_notes.clear();
                }
                if crate::icons::icon_button(ui, crate::icons::Icon::Star, if game.favorite { "Quitar favorito" } else { "Añadir a favoritos" }, p.menu_accent.color()).clicked() {
                    game.favorite = !game.favorite;
                    self.library.games[idx].favorite = game.favorite;
                    let _ = self.library.save();
                }
            });
        });
        ui.label(format!(
            "Ruta: {} · Formato: {} · Cabecera: {} · Tamaño: {} · Versión: {} · Tiempo jugado: {} min",
            game.path.display(),
            game.format.label(),
            game.detected_container,
            game.size_label(),
            if game.version.is_empty() { "desconocida" } else { &game.version },
            game.playtime_minutes
        ));

        if let Some(banner) = banner_texture(ui.ctx(), &mut self.cover_cache, &game.title_id) {
            let size = banner.resolution_vec2();
            let max_h = 150.0;
            let scale = (ui.available_width() / size.x).min(max_h / size.y);
            let target = egui::vec2(size.x * scale, size.y * scale);
            let (rect, _) = ui.allocate_exact_size(target, egui::Sense::hover());
            ui.painter().image(
                banner.id(),
                rect,
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                egui::Color32::WHITE,
            );
            ui.add_space(4.0);
        }

        ui.columns(2, |cols| {
            let left = &mut cols[0];
            self.section_title(left, "Add-ons del juego (actualizaciones / DLC / parches)");
            let addons = self.library.addons.get(&game.title_id).cloned().unwrap_or_default();
            if addons.is_empty() {
                left.label(egui::RichText::new("No se detectaron add-ons junto al juego.").color(p.muted_text.color()));
            } else {
                for addon in &addons {
                    let enabled = game.per_game.enabled_addons.iter().any(|a| a == addon);
                    let mut checked = enabled;
                    if left.checkbox(&mut checked, addon).changed() {
                        if checked {
                            game.per_game.enabled_addons.push(addon.clone());
                        } else {
                            game.per_game.enabled_addons.retain(|a| a != addon);
                        }
                        self.mark_dirty();
                    }
                }
            }
            let active_mods = self.mod_store.effective_paths(&game.title_id);
            left.label(format!("Mods activos para este título: {}", active_mods.len()));
            for m in active_mods.iter().take(12) {
                left.label(egui::RichText::new(format!("  · {}", m.display())).small().color(p.menu_accent.color()));
            }

            let right = &mut cols[1];
            self.section_title(right, "Ajustes por juego");
            let mut scale = game.per_game.resolution_scale_override.unwrap_or(self.cfg.graphics.resolution_scale);
            if right.add(egui::Slider::new(&mut scale, 0.5..=4.0).text("Escala de resolución")).changed() {
                game.per_game.resolution_scale_override = Some(scale);
                self.mark_dirty();
            }
            if right.button("Restablecer escala global").clicked() {
                game.per_game.resolution_scale_override = None;
                self.mark_dirty();
            }
            let mut fs_override = game.per_game.frameskip_override.unwrap_or(0);
            if right.add(egui::Slider::new(&mut fs_override, 0..=12).text("Salto de frame manual (0 = global)")).changed() {
                game.per_game.frameskip_override = if fs_override == 0 { None } else { Some(fs_override) };
                self.mark_dirty();
            }
            let mut notes = game.per_game.notes.clone();
            if right.add(egui::TextEdit::multiline(&mut notes).desired_rows(2).hint_text("Notas del juego")).changed() {
                game.per_game.notes = notes;
                self.mark_dirty();
            }
            if right.button("Abrir carpeta de mods del título").clicked() {
                let dir = self.cfg.paths.mods_dir.join("load").join(&game.title_id);
                let _ = std::fs::create_dir_all(&dir);
                let _ = open_in_explorer(&dir);
            }
            if right.button("Abrir carpeta de guardados").clicked() {
                let dir = legacy_save_dir(&game.title_id)
                    .unwrap_or_else(|| self.cfg.paths.saves_dir.join(&game.title_id));
                let _ = std::fs::create_dir_all(&dir);
                let _ = open_in_explorer(&dir);
            }
        });
        self.library.games[idx].per_game = game.per_game;
        let _ = self.library.save();
        if do_launch {
            self.launch_selected();
        }
    }
}

fn cover_texture(
    ctx: &egui::Context,
    cache: &mut HashMap<String, egui::TextureHandle>,
    game: &crate::library::GameEntry,
) -> Option<egui::TextureHandle> {
    let path = game.cover_path.as_ref()?;
    let key = format!("{}:{}", game.title_id, path.display());
    if let Some(tex) = cache.get(&key) {
        return Some(tex.clone());
    }
    let bytes = std::fs::read(path).ok()?;
    let img = image::load_from_memory(&bytes).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    let tex = ctx.load_texture(
        format!("cover_{}", game.title_id),
        egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], img.as_raw()),
        egui::TextureOptions::LINEAR,
    );
    cache.insert(key, tex.clone());
    Some(tex)
}

/// Load the wide banner cached by the core for a title that is loaded there.
fn banner_texture(
    ctx: &egui::Context,
    cache: &mut HashMap<String, egui::TextureHandle>,
    title_id: &str,
) -> Option<egui::TextureHandle> {
    let key = format!("banner:{title_id}");
    if let Some(tex) = cache.get(&key) {
        return Some(tex.clone());
    }
    let mut paths = Vec::new();
    if let Some(lichii) = crate::core_bridge::lichii_profile_dir() {
        let art = lichii.join("artwork");
        for ext in ["jpg", "png"] {
            paths.push(art.join("banner").join(format!("{title_id}.{ext}")));
            paths.push(art.join("hero").join(format!("{title_id}.{ext}")));
        }
    }
    let local = crate::config::config_dir().join("artwork");
    for ext in ["jpg", "png"] {
        paths.push(local.join("banner").join(format!("{title_id}.{ext}")));
        paths.push(local.join("hero").join(format!("{title_id}.{ext}")));
    }
    let path = paths.into_iter().find(|p| p.is_file())?;
    let bytes = std::fs::read(path).ok()?;
    let img = image::load_from_memory(&bytes).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    let tex = ctx.load_texture(
        format!("banner_{title_id}"),
        egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], img.as_raw()),
        egui::TextureOptions::LINEAR,
    );
    cache.insert(key, tex.clone());
    Some(tex)
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_owned()
    } else {
        format!("{}…", s.chars().take(max.saturating_sub(1)).collect::<String>())
    }
}

pub fn open_in_explorer(path: &std::path::Path) -> Result<(), String> {
    #[cfg(windows)]
    {
        std::process::Command::new("explorer")
            .arg(path)
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
    #[cfg(not(windows))]
    {
        std::process::Command::new("xdg-open")
            .arg(path)
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
}
