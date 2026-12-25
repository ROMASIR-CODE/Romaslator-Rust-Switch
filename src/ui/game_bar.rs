//! Floating emulation bar drawn over the running game, with F11 fullscreen
//! toggle and an immediate "Volver al menú" button carrying the loaded library.

use super::{AppTab, RomaslatorApp};
use crate::emulation::SessionState;
use crate::frameskip::FrameSkipMode;
use crate::icons::{self, Icon};
use eframe::egui;
use eframe::egui::viewport::WindowLevel;

/// Menu size derived from the primary monitor, so the interface fits the
/// tab/window it opens in instead of covering the whole desktop.
pub fn menu_viewport_size() -> [f32; 2] {
    #[cfg(windows)]
    let (monitor, scale) = unsafe {
        #[link(name = "user32")]
        extern "system" {
            fn GetSystemMetrics(nIndex: i32) -> i32;
            fn GetDpiForSystem() -> u32;
        }
        (
            (GetSystemMetrics(0).max(800) as f32, GetSystemMetrics(1).max(600) as f32),
            (GetDpiForSystem() as f32 / 96.0).max(1.0),
        )
    };
    #[cfg(not(windows))]
    let (monitor, scale) = ((1280.0_f32, 800.0_f32), 1.0_f32);
    // Viewport sizes are egui logical points; GetSystemMetrics is physical pixels.
    let mut size = [
        (monitor.0 * 0.74).clamp(760.0, 1440.0) / scale,
        (monitor.1 * 0.76).clamp(520.0, 880.0) / scale,
    ];
    if let Some([_, _, w, h]) = crate::core_bridge::work_area_px() {
        // Never let the menu grow over the taskbar, even on small displays.
        size[0] = size[0].min((w as f32 - 32.0).max(720.0) / scale);
        size[1] = size[1].min((h as f32 - 32.0).max(480.0) / scale);
    }
    size
}

impl RomaslatorApp {
    /// Configure the single Romaslator root window: borderless inside the
    /// monitor work area (never over the taskbar), with the emulation bar at
    /// the top and the core embedded directly underneath.
    pub fn sync_bar_viewport(&mut self) {
        let pp = self.ctx.pixels_per_point().max(0.5);
        let height = self.cfg.customization.bar_height.clamp(30.0, 64.0);
        // Panel frame adds 2 px vertical margin + 1 px stroke on each side.
        crate::core_bridge::set_bar_offset_px(((height + 1.0) * pp).round() as i32);
        let full = crate::core_bridge::game_fullscreen();
        self.ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
        self.ctx.send_viewport_cmd(egui::ViewportCommand::Transparent(false));
        self.ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(WindowLevel::Normal));
        self.ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(!full));
        self.ctx.send_viewport_cmd(egui::ViewportCommand::Resizable(!full));
        self.ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(egui::vec2(1.0, 1.0)));
        if let Some([wx, wy, ww, wh]) = crate::core_bridge::work_area_px() {
            if full {
                self.ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(egui::pos2(wx as f32 / pp, wy as f32 / pp)));
                self.ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(ww as f32 / pp, wh as f32 / pp)));
            } else {
                let cw = (ww - 80).max(640) as f32 / pp;
                let ch = (wh - 100).max(480) as f32 / pp;
                self.ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(egui::pos2(
                    (wx + 40) as f32 / pp,
                    (wy + 36) as f32 / pp,
                )));
                self.ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(cw, ch)));
            }
        }
        if let Some(pid) = self.session.as_ref().and_then(|s| s.external_pid) {
            self.game_rect = crate::core_bridge::game_window_rect(pid);
        }
    }

    /// Restore the normal opaque Romaslator menu window with the full library,
    /// always contained inside the monitor work area.
    pub fn sync_menu_viewport(&mut self) {
        let default_size = menu_viewport_size();
        let mut size = self.menu_size.map(|s| {
            egui::vec2(
                s.x.clamp(720.0, default_size[0].max(720.0)),
                s.y.clamp(480.0, default_size[1].max(480.0)),
            )
        }).unwrap_or_else(|| egui::vec2(default_size[0], default_size[1]));
        if let Some([_, _, w, h]) = crate::core_bridge::work_area_px() {
            let pp = self.ctx.pixels_per_point().max(0.5);
            size.x = size.x.min((w as f32 - 48.0).max(720.0) / pp);
            size.y = size.y.min((h as f32 - 72.0).max(480.0) / pp);
        }
        self.ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
        self.ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(WindowLevel::Normal));
        self.ctx.send_viewport_cmd(egui::ViewportCommand::Transparent(false));
        self.ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(true));
        self.ctx.send_viewport_cmd(egui::ViewportCommand::Resizable(true));
        self.ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(egui::vec2(720.0, 480.0)));
        self.ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
        self.ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        self.ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
    }

    pub fn toggle_game_fullscreen(&mut self) {
        let next = !crate::core_bridge::game_fullscreen();
        crate::core_bridge::set_game_fullscreen(next);
        self.sync_bar_viewport();
        self.status_message = if next { "Ventana ampliada (F11)" } else { "Ventana restaurada (F11)" }.into();
    }

    /// Leave the game and return to the menu with the loaded library intact.
    pub fn return_to_menu(&mut self, tab: Option<AppTab>) {
        self.stop_session();
        self.game_bar_mode = false;
        self.bar_visible = true;
        self.f11_watcher = None;
        crate::core_bridge::LAST_CORE_FPS.store(0, std::sync::atomic::Ordering::Relaxed);
        if let Some(t) = tab {
            self.tab = t;
        }
        self.sync_menu_viewport();
        ctx_repaint(&self.ctx);
    }

    /// Draw a single fixed-height row of inline icon controls above the game.
    /// Popup menus are intentionally avoided here: the core runs in a native
    /// child HWND below the bar and would paint over any dropdown extending
    /// into the game area.
    pub fn draw_game_bar(&mut self, ui: &mut egui::Ui) {
        if !self.bar_visible {
            return;
        }
        let p = self.active_palette().clone();
        let accent = p.menu_accent.color();
        let bar_height = self.cfg.customization.bar_height.clamp(30.0, 64.0);
        let row = (bar_height - 6.0).max(24.0);
        let btn = row.min(28.0);
        egui::Panel::top("romaslator_game_bar")
            .frame(
                egui::Frame::default()
                    .fill(p.panel_bg.color())
                    .stroke(egui::Stroke::new(1.0, p.border.color()))
                    .inner_margin(egui::Margin::symmetric(8, 2)),
            )
            .show(ui, |ui| {
                ui.set_height(row);
                let right_width = 290.0_f32.min(ui.available_width() * 0.45);
                let left_width = (ui.available_width() - right_width).max(60.0);
                ui.allocate_ui_with_layout(
                    egui::vec2(left_width, row),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        egui::ScrollArea::horizontal()
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                ui.set_height(row);
                                self.draw_game_bar_left(ui, accent, p.glow.color(), p.muted_text.color(), btn);
                            });
                    },
                );
                let rest = ui.available_width();
                ui.allocate_ui_with_layout(
                    egui::vec2(rest, row),
                    egui::Layout::right_to_left(egui::Align::Center),
                    |ui| {
                        self.draw_game_bar_right(ui, accent, p.glow.color(), btn);
                    },
                );
            });
    }

    fn draw_game_bar_left(
        &mut self,
        ui: &mut egui::Ui,
        accent: egui::Color32,
        glow: egui::Color32,
        muted: egui::Color32,
        btn: f32,
    ) {
        icons::icon(ui, Icon::Game, 15.0, glow);
        ui.add_space(2.0);
        ui.label(egui::RichText::new("ROMASLATOR").size(12.0).color(glow).strong());
        ui.separator();
        if let Some(s) = self.session.as_mut() {
            match s.state {
                SessionState::Running => {
                    if icons::icon_only_button(ui, Icon::Pause, "Pausar", accent, btn).clicked() {
                        s.pause();
                    }
                }
                SessionState::Paused => {
                    if icons::icon_only_button(ui, Icon::Resume, "Reanudar", accent, btn).clicked() {
                        s.resume();
                    }
                }
                _ => {}
            }
        }
        if icons::icon_only_button(ui, Icon::Save, "Guardar estado (ranura 1)", accent, btn).clicked() {
            if let Some(s) = self.session.as_mut() {
                let res = s.save_state(1, &self.cfg);
                self.status_message = match res {
                    Ok(_) => "Estado guardado en ranura 01".into(),
                    Err(e) => format!("Error al guardar: {e}"),
                };
            }
        }
        if icons::icon_only_button(ui, Icon::Restore, "Cargar estado (ranura 1)", accent, btn).clicked() {
            if let Some(s) = self.session.as_mut() {
                let res = s.load_state(1, &self.cfg);
                self.status_message = match res {
                    Ok(()) => "Estado cargado desde ranura 01".into(),
                    Err(e) => format!("Sin estado: {e}"),
                };
            }
        }
        ui.separator();
        if icons::icon_only_button(ui, Icon::Expand, "Ampliar / restaurar ventana (F11)", accent, btn).clicked() {
            self.toggle_game_fullscreen();
        }
        if icons::icon_only_button(ui, Icon::Eye, "Ocultar barra (Ctrl+F11)", accent, btn).clicked() {
            self.bar_visible = false;
        }
        let order = [
            FrameSkipMode::Off,
            FrameSkipMode::Manual,
            FrameSkipMode::Auto,
            FrameSkipMode::AutoAggressive,
            FrameSkipMode::Eco,
        ];
        let next_mode = order.iter().copied()
            .find(|m| *m == self.cfg.graphics.frameskip.mode)
            .and_then(|m| order.iter().position(|x| *x == m))
            .map(|i| order[(i + 1) % order.len()])
            .unwrap_or(FrameSkipMode::Off);
        if icons::small_button(
            ui,
            Icon::Bolt,
            format!("Frame-skip: {} (clic para cambiar)", self.cfg.graphics.frameskip.mode.label()),
            accent,
        ).clicked() {
            self.cfg.graphics.frameskip.mode = next_mode;
            self.cfg.graphics.frameskip.enabled = next_mode != FrameSkipMode::Off;
            self.mark_dirty();
            self.apply_live_frameskip();
        }
        ui.separator();
        if icons::icon_only_button(ui, Icon::Palette, "Personalización (abre menú, Esc)", accent, btn).clicked() {
            self.return_to_menu(Some(AppTab::Appearance));
        }
        if icons::icon_only_button(ui, Icon::Display, "Gráficos avanzados (abre menú, Esc)", accent, btn).clicked() {
            self.return_to_menu(Some(AppTab::AdvancedGraphics));
        }
        if icons::icon_only_button(ui, Icon::Amiibo, "Amiibo y Mod Store (abre menú, Esc)", accent, btn).clicked() {
            self.return_to_menu(Some(AppTab::Amiibo));
        }
        if icons::icon_only_button(ui, Icon::Audio, "Audio (abre menú, Esc)", accent, btn).clicked() {
            self.return_to_menu(Some(AppTab::System));
        }
        if icons::icon_only_button(ui, Icon::Settings, "Opciones y ayuda (abre menú, Esc)", accent, btn).clicked() {
            self.return_to_menu(Some(AppTab::Options));
        }
        ui.separator();
        ui.label(egui::RichText::new("F11 ampliar · Ctrl+F11 ocultar · Esc menú").size(11.0).color(muted));
    }

    fn draw_game_bar_right(
        &mut self,
        ui: &mut egui::Ui,
        accent: egui::Color32,
        glow: egui::Color32,
        btn: f32,
    ) {
        if icons::pill_button(ui, Icon::Back, "Volver al menú", glow, 26.0).clicked() {
            self.return_to_menu(None);
        }
        ui.add_space(4.0);
        let mute_icon = if self.cfg.system.effective_audio_muted() { Icon::Muted } else { Icon::Audio };
        if icons::icon_only_button(
            ui,
            mute_icon,
            if self.cfg.system.effective_audio_muted() { "Activar audio (Ctrl+M)" } else { "Silenciar audio (Ctrl+M)" },
            accent,
            btn,
        ).clicked() {
            self.toggle_audio_mute();
        }
        let mut vol = (self.cfg.system.audio_volume * 100.0).round() as u32;
        if ui.add_sized([62.0, 18.0], egui::Slider::new(&mut vol, 0..=100).show_value(false)).changed() {
            self.cfg.system.audio_volume = vol as f32 / 100.0;
            if vol > 0 {
                self.cfg.system.audio_muted = false;
            }
            self.apply_live_audio();
        }
        ui.add_space(4.0);
        if let Some(s) = self.session.as_ref() {
            let core_fps = crate::core_bridge::LAST_CORE_FPS.load(std::sync::atomic::Ordering::Relaxed);
            let text = if core_fps > 0 {
                format!("{core_fps} FPS")
            } else {
                format!("{:.0} FPS", s.fps_ema)
            };
            ui.label(egui::RichText::new(text).size(11.0).color(glow).strong());
        }
    }
}
fn ctx_repaint(ctx: &egui::Context) {
    ctx.request_repaint();
}
