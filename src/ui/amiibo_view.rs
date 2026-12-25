//! Amiibo panel: NTAG215 vault, import, info, format with backup, restore,
//! mount/unmount and random-ID switch. Every control carries a vector icon.

use super::RomaslatorApp;
use crate::amiibo;
use crate::icons::{self, Icon};
use eframe::egui;

impl RomaslatorApp {
    pub fn draw_amiibo(&mut self, ui: &mut egui::Ui) {
        let p = self.active_palette().clone();
        let accent = p.menu_accent.color();
        let muted = p.muted_text.color();
        let _ = amiibo::ensure_dirs();
        let tags = amiibo::list_tags();
        let backups = amiibo::list_backups();
        let mounted = amiibo::mounted_tag();

        ui.horizontal(|ui| {
            icons::icon(ui, Icon::Amiibo, 22.0, accent);
            ui.add_space(4.0);
            ui.label(egui::RichText::new("Amiibo").size(22.0).color(p.glow.color()).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if icons::icon_button(ui, Icon::Upload, "Importar volcado .bin / .nfc", accent).clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("Amiibo NTAG215", &["bin", "nfc"])
                        .pick_file()
                    {
                        match amiibo::import_file(&path) {
                            Ok(info) => {
                                self.cfg.amiibo.tags.push(info.name.clone());
                                self.cfg.amiibo.mounted = Some(info.name.clone());
                                self.mark_dirty();
                                self.status_message = format!("Amiibo importado: {} · ID {}", info.name, info.amiibo_id.hex());
                            }
                            Err(e) => self.status_message = format!("Importación fallida: {e}"),
                        }
                    }
                }
            });
        });
        ui.add_space(6.0);

        icons::card_frame(p.panel_bg.color(), p.border.color(), 225).show(ui, |ui| {
            icons::card_header(
                ui,
                Icon::Info,
                "Estado del lector virtual",
                "NTAG215 · 540 bytes",
                accent,
                muted,
            );
            let mut random = self.cfg.amiibo.random_amiibo_id;
            if icons::option_row(ui, Icon::Shield, "Usar ID de Amiibo aleatorio", accent, |ui| {
                let mut on = random;
                let clicked = icons::icon_button(
                    ui,
                    if on { Icon::Check } else { Icon::Close },
                    if on { "Activado" } else { "Desactivado" },
                    if on { accent } else { muted },
                ).clicked();
                if clicked { on = !on; }
                random = on;
                clicked
            }) {
                self.cfg.amiibo.random_amiibo_id = random;
                self.cfg.core_options.insert(
                    options_key("Controls", "random_amiibo_id"),
                    random.to_string(),
                );
                self.mark_dirty();
            }
            ui.horizontal(|ui| {
                match mounted.as_ref().and_then(|p| amiibo::describe(p.clone()).ok()) {
                    Some(info) => {
                        icons::icon(ui, Icon::Mount, 16.0, accent);
                        ui.label(egui::RichText::new(format!(
                            "Montado: {} · UID {} · ID {}",
                            info.name,
                            hex::encode_upper(info.uid),
                            info.amiibo_id.hex()
                        )).color(p.glow.color()));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if icons::icon_button(ui, Icon::Unmount, "Desmontar", accent).clicked() {
                                amiibo::unmount();
                                self.cfg.amiibo.mounted = None;
                                self.mark_dirty();
                                self.status_message = "Amiibo desmontado".into();
                            }
                        });
                    }
                    None => {
                        icons::icon(ui, Icon::Unmount, 16.0, muted);
                        ui.label(egui::RichText::new("Sin Amiibo montado").color(muted));
                    }
                }
            });
        });
        ui.add_space(8.0);

        ui.horizontal(|ui| {
            ui.set_min_width(ui.available_width());
            let left_w = (ui.available_width() * 0.60).max(380.0);
            ui.allocate_ui_with_layout(
                egui::Vec2::new(left_w, 460.0),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    ui.set_width(left_w);
                    icons::card_frame(p.panel_bg.color(), p.border.color(), 225).show(ui, |ui| {
                        icons::card_header(ui, Icon::Library, "Bóveda de Amiibos", &format!("{} etiquetas", tags.len()), accent, muted);
                        egui::ScrollArea::vertical().id_salt("romaslator_amiibo_list").auto_shrink([false, false]).show(ui, |ui| {
                            if tags.is_empty() {
                                ui.label(egui::RichText::new(
                                    "Importa un volcado NTAG215 (.bin o .nfc) para añadir tu primer Amiibo."
                                ).small().color(muted));
                            }
                            for info in &tags {
                                let selected = self.cfg.amiibo.mounted.as_deref() == Some(info.name.as_str());
                                let fill = if selected { p.selected_bg.alpha(190) } else { p.card_bg.alpha(120) };
                                let (rect, resp) = ui.allocate_exact_size(
                                    egui::Vec2::new(ui.available_width(), 52.0),
                                    egui::Sense::click(),
                                );
                                ui.painter().rect(rect, egui::CornerRadius::same(12), fill,
                                    egui::Stroke::new(1.0, p.border.alpha(180)), egui::StrokeKind::Inside);
                                icons::icon(ui, Icon::Amiibo, 18.0, if selected { p.glow.color() } else { accent });
                                ui.vertical(|ui| {
                                    ui.label(egui::RichText::new(&info.name).size(13.0).strong());
                                    ui.label(egui::RichText::new(format!(
                                        "ID {} · UID {} · {}",
                                        info.amiibo_id.hex(),
                                        hex::encode_upper(info.uid),
                                        if info.formatted { "en blanco" } else { "con datos" }
                                    )).small().color(muted));
                                });
                                if resp.clicked() {
                                    self.amiibo_selected = Some(info.name.clone());
                                }
                                if resp.double_clicked() {
                                    match amiibo::mount(&info.name) {
                                        Ok(_) => {
                                            self.cfg.amiibo.mounted = Some(info.name.clone());
                                            self.mark_dirty();
                                            self.status_message = format!("Amiibo montado: {}", info.name);
                                        }
                                        Err(e) => self.status_message = format!("No se pudo montar: {e}"),
                                    }
                                }
                            }
                        });
                    });
                },
            );
            ui.add_space(8.0);
            ui.vertical(|ui| {
                ui.set_min_width(ui.available_width());
                icons::card_frame(p.panel_bg.color(), p.border.color(), 225).show(ui, |ui| {
                    icons::card_header(ui, Icon::Wrench, "Acciones", "sobre la etiqueta seleccionada", accent, muted);
                    let name = self.amiibo_selected.as_deref()
                        .or(self.cfg.amiibo.mounted.as_deref())
                        .unwrap_or("")
                        .to_owned();
                    if name.is_empty() {
                        ui.label(egui::RichText::new("Selecciona una etiqueta de la bóveda.").small().color(muted));
                    } else {
                        ui.label(egui::RichText::new(&name).color(p.glow.color()).strong());
                        ui.add_space(4.0);
                        if icons::icon_button(ui, Icon::Mount, "Montar para el juego", accent).clicked() {
                            match amiibo::mount(&name) {
                                Ok(_) => {
                                    self.cfg.amiibo.mounted = Some(name.clone());
                                    self.mark_dirty();
                                    self.status_message = format!("Amiibo montado: {name}");
                                }
                                Err(e) => self.status_message = format!("No se pudo montar: {e}"),
                            }
                        }
                        if icons::icon_button(ui, Icon::Info, "Info detallada", accent).clicked() {
                            if let Some(info) = tags.iter().find(|t| t.name == name) {
                                self.status_message = format!(
                                    "{} · {} bytes · serie {} · versión {} · tipo {} · numeración {:02X}{:02X}",
                                    info.name, info.bytes, info.amiibo_id.series,
                                    info.amiibo_id.version, info.amiibo_id.figure_type,
                                    info.amiibo_id.numbering[0], info.amiibo_id.numbering[1]
                                );
                            }
                        }
                        if icons::icon_button(ui, Icon::Format, "Formatear (con copia)", accent).clicked() {
                            match amiibo::format_tag(&amiibo::vault_dir().join(&name)) {
                                Ok(backup) => self.status_message = format!("Formateado · copia: {}", backup.file_name().unwrap_or_default().to_string_lossy()),
                                Err(e) => self.status_message = format!("Formateo fallido: {e}"),
                            }
                        }
                        if icons::icon_button(ui, Icon::Restore, "Restaurar copia", accent).clicked() {
                            match amiibo::restore_latest(&name) {
                                Ok(backup) => self.status_message = format!("Restaurado desde {}", backup.file_name().unwrap_or_default().to_string_lossy()),
                                Err(e) => self.status_message = format!("Restauración fallida: {e}"),
                            }
                        }
                        ui.separator();
                        ui.label(egui::RichText::new(format!("Copias de seguridad ({})", backups.len())).small().color(muted));
                        egui::ScrollArea::vertical().id_salt("romaslator_amiibo_bak").max_height(200.0).show(ui, |ui| {
                            for b in &backups {
                                ui.label(egui::RichText::new(b).small().color(muted));
                            }
                        });
                    }
                });
            });
        });
    }
}

fn options_key(section: &str, key: &str) -> String {
    crate::options::opt_key(section, key)
}
