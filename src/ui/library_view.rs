//! Game library grid, details panel, per-game add-ons and quick actions.

use super::RomaslatorApp;
use eframe::egui;

impl RomaslatorApp {
    pub fn draw_library(&mut self, ui: &mut egui::Ui) {
        let p = self.active_palette().clone();
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Biblioteca").size(22.0).color(p.glow.color()).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Añadir juego…").clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("Juegos Switch", &["nsp", "xci", "nro", "nca"])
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
                if ui.button("Escanear carpetas").clicked() {
                    let n = self.library.scan_roots(&self.cfg.library_roots);
                    let _ = self.library.save();
                    self.status_message = format!("Escaneo completado · {n} archivos de juego");
                }
                ui.label(format!("{} juegos", self.library.games.len()));
            });
        });
        ui.horizontal(|ui| {
            ui.label("Buscar:");
            ui.text_edit_singleline(&mut self.search);
            if ui.button("Limpiar").clicked() {
                self.search.clear();
            }
        });
        ui.separator();

        let ids = self.filtered_games();
        let selected = self.selected_game;
        let cols = ((ui.available_width() / 190.0).floor().clamp(2.0, 7.0)) as usize;

        egui::ScrollArea::vertical()
            .id_salt("romaslator_game_grid")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let mut row = 0usize;
                for (slot, &idx) in ids.iter().enumerate() {
                    if slot % cols == 0 {
                        ui.end_row();
                        row += 1;
                    }
                    let _ = row;
                    let game = &self.library.games[idx];
                    let is_sel = selected == Some(idx);
                    let fill = if is_sel { p.selected_bg.alpha(240) } else { p.card_bg.alpha(205) };
                    let stroke = if is_sel {
                        egui::Stroke::new(2.0, p.glow.color())
                    } else {
                        egui::Stroke::new(1.0, p.border.alpha(160))
                    };
                    let (rect, resp) = ui.allocate_exact_size(egui::vec2(176.0, 152.0), egui::Sense::click());
                    let radius = egui::CornerRadius::same(self.cfg.theme.card_radius.round().clamp(0.0, 255.0) as u8);
                    ui.painter().rect_filled(rect, radius, fill);
                    ui.painter().rect_stroke(rect, radius, stroke, egui::StrokeKind::Inside);

                    // Cover or procedural forest placeholder tile.
                    let cover_rect = egui::Rect::from_min_size(
                        rect.min + egui::vec2(8.0, 8.0),
                        egui::vec2(160.0, 90.0),
                    );
                    if let Some(cover) = game.cover_path.as_ref().and_then(|c| std::fs::read(c).ok()) {
                        if let Ok(img) = image::load_from_memory(&cover) {
                            let rgba = img.to_rgba8();
                            let (w, h) = rgba.dimensions();
                            let tex = ctx_texture(ui.ctx(), &game.title_id, rgba);
                            let _ = (w, h);
                            ui.painter().image(
                                tex.id(),
                                cover_rect,
                                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                                egui::Color32::WHITE,
                            );
                        }
                    } else {
                        ui.painter().rect_filled(cover_rect, egui::CornerRadius::same(6), p.button_bg.alpha(230));
                        ui.painter().text(
                            cover_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            format!("{}\n{}", game.format.label(), game.detected_container),
                            egui::FontId::proportional(11.0),
                            p.menu_accent.color(),
                        );
                    }

                    ui.painter().text(
                        egui::pos2(rect.min.x + 8.0, rect.min.y + 104.0),
                        egui::Align2::LEFT_TOP,
                        truncate(&game.title, 24),
                        egui::FontId::proportional(12.0),
                        p.text.color(),
                    );
                    ui.painter().text(
                        egui::pos2(rect.min.x + 8.0, rect.min.y + 124.0),
                        egui::Align2::LEFT_TOP,
                        format!("{} · {}", game.title_id, game.size_label()),
                        egui::FontId::proportional(10.0),
                        p.muted_text.color(),
                    );
                    ui.painter().text(
                        egui::pos2(rect.max.x - 20.0, rect.min.y + 8.0),
                        egui::Align2::CENTER_CENTER,
                        if game.favorite { "★" } else { "☆" },
                        egui::FontId::proportional(14.0),
                        p.glow.color(),
                    );

                    if resp.clicked() {
                        self.selected_game = Some(idx);
                    }
                    if resp.double_clicked() {
                        self.selected_game = Some(idx);
                        self.launch_selected();
                    }
                }
                ui.end_row();
            });

        ui.separator();
        self.draw_game_details(ui);
    }

    fn draw_game_details(&mut self, ui: &mut egui::Ui) {
        let Some(idx) = self.selected_game else {
            self.header_card(ui, "Sin juego seleccionado", "Haz clic en una carátula para ver ajustes por juego, add-ons y mods.");
            return;
        };
        let p = self.active_palette().clone();
        let mut game = self.library.games[idx].clone();
        let mut do_launch = false;
        ui.horizontal(|ui| {
            ui.heading(egui::RichText::new(&game.title).color(p.glow.color()));
            ui.label(egui::RichText::new(format!("[{}]", game.title_id)).color(p.muted_text.color()));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("★/☆ Favorito").clicked() {
                    game.favorite = !game.favorite;
                    self.library.games[idx].favorite = game.favorite;
                    let _ = self.library.save();
                }
                if ui.button("Enviar informe de compatibilidad").clicked() {
                    self.show_report_editor = true;
                    self.report_notes.clear();
                }
                if ui.button("▶ Lanzar").clicked() {
                    do_launch = true;
                }
            });
        });
        ui.label(format!(
            "Ruta: {} · Formato: {} · Cabecera: {} · Tamaño: {} · Versión: {}",
            game.path.display(),
            game.format.label(),
            game.detected_container,
            game.size_label(),
            if game.version.is_empty() { "desconocida" } else { &game.version }
        ));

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
            if right.add(egui::TextEdit::multiline(&mut notes).desired_rows(3).hint_text("Notas del juego")).changed() {
                game.per_game.notes = notes;
                self.mark_dirty();
            }
            if right.button("Abrir carpeta de mods del título").clicked() {
                let dir = self.cfg.paths.mods_dir.join("load").join(&game.title_id);
                let _ = std::fs::create_dir_all(&dir);
                let _ = open_in_explorer(&dir);
            }
            if right.button("Abrir carpeta de guardados").clicked() {
                let dir = self.cfg.paths.saves_dir.join(&game.title_id);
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

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_owned()
    } else {
        format!("{}…", s.chars().take(max.saturating_sub(1)).collect::<String>())
    }
}

fn ctx_texture(ctx: &egui::Context, id: &str, rgba: image::RgbaImage) -> egui::TextureHandle {
    let (w, h) = rgba.dimensions();
    ctx.load_texture(
        format!("cover_{id}"),
        egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], rgba.as_raw()),
        egui::TextureOptions::LINEAR,
    )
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
