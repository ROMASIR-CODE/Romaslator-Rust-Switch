//! Key management and direct GitHub update dialogs.

use super::RomaslatorApp;
use crate::icons::{self, Icon};
use crate::keys;
use crate::updater::{self, UpdateEvent, UpdateInfo};
use eframe::egui;
use std::sync::mpsc;

impl RomaslatorApp {
    pub fn start_update_check(&mut self) {
        self.show_updater_dialog = true;
        if self.update_busy || self.update_rx.is_some() {
            return;
        }
        self.update_busy = true;
        self.update_status = "Comprobando GitHub Releases…".into();
        let (tx, rx) = mpsc::channel();
        self.update_rx = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(UpdateEvent::Check(updater::check_latest()));
        });
    }

    pub fn start_update_install(&mut self, info: UpdateInfo) {
        if self.update_busy || self.update_rx.is_some() {
            return;
        }
        self.update_busy = true;
        self.update_status = format!("Descargando {}…", info.tag);
        let (tx, rx) = mpsc::channel();
        self.update_rx = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(UpdateEvent::Install(updater::apply_update(&info)));
        });
    }

    pub fn poll_update_events(&mut self, ctx: &egui::Context) {
        let Some(rx) = self.update_rx.take() else { return };
        let mut events = Vec::new();
        while let Ok(ev) = rx.try_recv() {
            events.push(ev);
        }
        if events.is_empty() {
            self.update_rx = Some(rx);
            return;
        }
        self.update_busy = false;
        for ev in events {
            match ev {
                UpdateEvent::Check(Ok(updater::UpdateCheck::UpToDate(tag))) => {
                    self.update_available = None;
                    self.update_status = format!("Al día · {tag} (instalada {})", env!("CARGO_PKG_VERSION"));
                }
                UpdateEvent::Check(Ok(updater::UpdateCheck::Available(info))) => {
                    self.update_status = format!("Disponible: {} · {}", info.tag, info.asset_name);
                    self.update_available = Some(info);
                }
                UpdateEvent::Check(Err(e)) => {
                    self.update_available = None;
                    self.update_status = format!("No se pudo comprobar: {e}");
                }
                UpdateEvent::Install(Ok(msg)) => {
                    self.update_status = msg.clone();
                    self.push_log(crate::emulation::LogLine::info(msg));
                }
                UpdateEvent::Install(Err(e)) => {
                    self.update_status = format!("Actualización fallida: {e}");
                    self.push_log(crate::emulation::LogLine::error(format!("Actualización: {e}")));
                }
            }
        }
        ctx.request_repaint();
    }

    pub fn draw_keys_dialog(&mut self, ctx: &egui::Context) {
        let p = self.active_palette().clone();
        let accent = p.menu_accent.color();
        let (prod, title) = keys::key_status();
        let mut status = self.keys_dialog_status.clone().unwrap_or_default();
        let detected = keys::discover_key_dirs();

        egui::Window::new("Claves del sistema")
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
                    ui.heading("Claves de cifrado de Switch");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if icons::icon_button(ui, Icon::Close, "Cerrar", accent).clicked() {
                            self.show_keys_dialog = false;
                        }
                    });
                });
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(format!("prod.keys: {}", if prod { "presentes" } else { "FALTAN" }))
                        .color(if prod { p.glow.color() } else { p.muted_text.color() }).strong());
                    ui.add_space(12.0);
                    ui.label(egui::RichText::new(format!("title.keys: {}", if title { "presentes" } else { "ausentes" }))
                        .color(if title { p.glow.color() } else { p.muted_text.color() }).strong());
                });
                ui.add_space(6.0);
                ui.label(egui::RichText::new("Los juegos con NCA cifrado necesitan prod.keys (y title.keys si el título usa rights ID). Romaslator guarda las claves en su propio perfil y las sincroniza con el núcleo aislado.").small());
                ui.add_space(6.0);
                if !status.is_empty() {
                    ui.label(egui::RichText::new(status.clone()).color(p.glow.color()));
                }
                ui.separator();
                ui.label(egui::RichText::new("Carpetas detectadas").strong());
                if detected.is_empty() {
                    ui.label("No se han encontrado claves en ubicaciones habituales.");
                } else {
                    for dir in &detected {
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(dir.display().to_string()).small().monospace());
                            if icons::icon_button(ui, Icon::Import, "Importar", accent).clicked() {
                                match keys::import_keys_from(dir) {
                                    Ok(n) => {
                                        status = format!("{n} archivo(s) de claves importados desde {}", dir.display());
                                        self.keys_dialog_status = Some(status.clone());
                                        self.status_message = status.clone();
                                        self.push_log(crate::emulation::LogLine::info(status.clone()));
                                    }
                                    Err(e) => {
                                        self.keys_dialog_status = Some(e.clone());
                                    }
                                }
                            }
                        });
                    }
                }
                ui.add_space(6.0);
                if icons::button(ui, Icon::FolderOpen, "Seleccionar carpeta de claves…", accent).clicked() {
                    if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                        match keys::import_keys_from(&dir) {
                            Ok(n) => {
                                let msg = format!("{n} archivo(s) de claves importados desde {}", dir.display());
                                self.keys_dialog_status = Some(msg.clone());
                                self.status_message = msg.clone();
                                self.push_log(crate::emulation::LogLine::info(msg));
                            }
                            Err(e) => {
                                self.keys_dialog_status = Some(e);
                            }
                        }
                    }
                }
                ui.label(egui::RichText::new(format!("Perfil propio: {}", keys::owned_keys_dir().display())).small().color(p.muted_text.color()));
                ui.label(egui::RichText::new(format!("Núcleo aislado: {}", crate::core_bridge::core_keys_dir().display())).small().color(p.muted_text.color()));
            });
    }

    pub fn draw_updater_dialog(&mut self, ctx: &egui::Context) {
        let p = self.active_palette().clone();
        let accent = p.menu_accent.color();
        let status = self.update_status.clone();
        let available = self.update_available.clone();

        egui::Window::new("Actualizaciones")
            .order(egui::Order::Foreground)
            .collapsible(false)
            .resizable(false)
            .default_width(540.0)
            .frame(
                egui::Frame::window(&ctx.style_of(egui::Theme::Dark))
                    .fill(p.window_bg.alpha(248))
                    .stroke(egui::Stroke::new(1.5, p.menu_accent.alpha(220)))
                    .corner_radius(egui::CornerRadius::same(12))
                    .inner_margin(egui::Margin::same(16)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.heading("Actualizar Romaslator");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if icons::icon_button(ui, Icon::Close, "Cerrar", accent).clicked() {
                            self.show_updater_dialog = false;
                        }
                    });
                });
                ui.separator();
                ui.label(egui::RichText::new(status.clone()).strong());
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if icons::button(ui, Icon::Refresh, "Comprobar ahora", accent).clicked() && !self.update_busy {
                        self.start_update_check();
                    }
                    if let Some(ref info) = available {
                        if icons::button(ui, Icon::Download, format!("Instalar {}", info.tag), p.glow.color()).clicked() {
                            self.start_update_install(info.clone());
                        }
                    }
                });
                if let Some(info) = &available {
                    ui.separator();
                    ui.label(egui::RichText::new(info.name.clone()).strong());
                    ui.label(egui::RichText::new(format!("Paquete: {} · {:.1} MB", info.asset_name, info.size as f64 / 1_048_576.0)).small());
                    ui.label(egui::RichText::new(info.html_url.clone()).small().color(p.muted_text.color()));
                }
                ui.add_space(4.0);
                ui.label(egui::RichText::new("Las actualizaciones se descargan directamente desde ROMASIR-CODE/Romaslator-Rust-Switch y se aplican al reiniciar.").small().color(p.muted_text.color()));
            });
    }
}
