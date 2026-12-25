//! Top navigation bar, status line and quick actions.

use super::{AppTab, RomaslatorApp};
use crate::emulation::SessionState;
use eframe::egui;

impl RomaslatorApp {
    pub fn draw_menu_bar(&mut self, root: &mut egui::Ui) {
        let p = self.active_palette().clone();
        egui::Panel::top("romaslator_top")
            .frame(
                egui::Frame::default()
                    .fill(p.panel_bg.alpha(238))
                    .stroke(egui::Stroke::new(1.0, p.border.alpha(210)))
                    .inner_margin(egui::Margin::symmetric(12, 6)),
            )
            .show(root, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new("ROMASLATOR").size(19.0).color(p.glow.color()).strong());
                    ui.label(egui::RichText::new("· bosque / switch 1+2").size(11.0).color(p.muted_text.color()));
                    ui.separator();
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
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        match self.session.as_ref().map(|s| s.state) {
                            Some(SessionState::Running) => {
                                if ui.button("■ Detener").clicked() {
                                    self.stop_session();
                                }
                                if ui.button("⏸ Pausa").clicked() {
                                    if let Some(s) = self.session.as_mut() { s.pause(); }
                                }
                                let fps = self.session.as_ref().map(|s| s.fps_ema).unwrap_or(0.0);
                                ui.label(egui::RichText::new(format!("{fps:.0} FPS")).color(p.glow.color()).strong());
                            }
                            Some(SessionState::Paused) => {
                                if ui.button("▶ Reanudar").clicked() {
                                    if let Some(s) = self.session.as_mut() { s.resume(); }
                                }
                            }
                            _ => {
                                if ui.button("▶ Lanzar juego").clicked() {
                                    self.launch_selected();
                                }
                            }
                        }
                    });
                });
            });

        egui::Panel::bottom("romaslator_status")
            .frame(
                egui::Frame::default()
                    .fill(p.window_bg.alpha(232))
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
                                "Frame-skip global: {} · {}/{} FPS · mods: {} · juegos: {}",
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
}
