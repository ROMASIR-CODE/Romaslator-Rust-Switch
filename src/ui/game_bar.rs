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
    [
        (monitor.0 * 0.74).clamp(760.0, 1440.0) / scale,
        (monitor.1 * 0.76).clamp(520.0, 880.0) / scale,
    ]
}

impl RomaslatorApp {
    /// Configure the root viewport as a thin always-on-top transparent strip
    /// aligned with the top edge of the game window.
    pub fn sync_bar_viewport(&mut self) {
        let pp = self.ctx.pixels_per_point().max(0.5);
        let pid = self.session.as_ref().and_then(|s| s.external_pid);
        let rect = pid
            .and_then(crate::core_bridge::game_window_rect)
            .unwrap_or([0.0, 0.0, 1920.0, 1080.0]);
        let height = self.cfg.customization.bar_height.clamp(30.0, 64.0);
        self.game_rect = Some(rect);
        self.ctx.send_viewport_cmd(egui::ViewportCommand::Transparent(true));
        self.ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(false));
        self.ctx.send_viewport_cmd(egui::ViewportCommand::Resizable(false));
        self.ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(WindowLevel::AlwaysOnTop));
        self.ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(egui::vec2(1.0, 1.0)));
        self.ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(rect[2] / pp, height)));
        self.ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(egui::pos2(rect[0] / pp, rect[1] / pp)));
        crate::core_bridge::make_self_topmost();
    }

    /// Restore the normal opaque Romaslator menu window with the full library,
    /// sized to the viewport the menu was last drawn in (or the monitor fit).
    pub fn sync_menu_viewport(&mut self) {
        let default_size = menu_viewport_size();
        let size = self.menu_size.map(|s| {
            egui::vec2(
                s.x.clamp(720.0, default_size[0].max(720.0)),
                s.y.clamp(480.0, default_size[1].max(480.0)),
            )
        }).unwrap_or_else(|| egui::vec2(default_size[0], default_size[1]));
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
        let Some(pid) = self.session.as_ref().and_then(|s| s.external_pid) else { return };
        if let Some(rect) = crate::core_bridge::toggle_game_fullscreen(pid) {
            self.game_rect = Some(rect);
            self.sync_bar_viewport();
            self.status_message = "Pantalla completa alternada (F11)".into();
        }
    }

    /// Leave the game and return to the menu with the loaded library intact.
    pub fn return_to_menu(&mut self, tab: Option<AppTab>) {
        self.stop_session();
        self.game_bar_mode = false;
        self.bar_visible = true;
        self.f11_watcher = None;
        if let Some(t) = tab {
            self.tab = t;
        }
        self.sync_menu_viewport();
        ctx_repaint(&self.ctx);
    }

    /// Draw the floating emulation bar while a game is running.
    pub fn draw_game_bar(&mut self, ui: &mut egui::Ui) {
        if !self.bar_visible {
            return;
        }
        let p = self.active_palette().clone();
        let accent = p.menu_accent.color();
        egui::Panel::top("romaslator_game_bar")
            .frame(
                egui::Frame::default()
                    .fill(p.panel_bg.color())
                    .stroke(egui::Stroke::new(1.0, p.border.color()))
                    .inner_margin(egui::Margin::symmetric(8, 3)),
            )
            .show(ui, |ui| {
                egui::MenuBar::new().ui(ui, |ui| {
                    icons::icon(ui, Icon::Game, 15.0, p.glow.color());
                    ui.add_space(2.0);
                    ui.label(egui::RichText::new("ROMASLATOR").size(13.0).color(p.glow.color()).strong());
                    ui.separator();

                    icons::menu_button(ui, Icon::Save, "Emulación", p.menu_accent.color(), |ui| {
                        if icons::icon_button(ui, Icon::Back, "Volver al menú (juegos cargados)", accent).clicked() {
                            self.return_to_menu(None);
                            ui.close();
                            return;
                        }
                        if icons::icon_button(ui, Icon::Stop, "Detener sesión", accent).clicked() {
                            self.return_to_menu(None);
                            ui.close();
                            return;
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
                        if icons::icon_button(ui, Icon::Expand, "Alternar pantalla completa (F11)", accent).clicked() {
                            self.toggle_game_fullscreen();
                            ui.close();
                        }
                        if icons::icon_button(ui, Icon::Save, "Guardar estado (ranura 1)", accent).clicked() {
                            if let Some(s) = self.session.as_mut() {
                                let res = s.save_state(1, &self.cfg);
                                self.status_message = match res {
                                    Ok(_) => "Estado guardado en ranura 01".into(),
                                    Err(e) => format!("Error al guardar: {e}"),
                                };
                            }
                            ui.close();
                        }
                        if icons::icon_button(ui, Icon::Restore, "Cargar estado (ranura 1)", accent).clicked() {
                            if let Some(s) = self.session.as_mut() {
                                let res = s.load_state(1, &self.cfg);
                                self.status_message = match res {
                                    Ok(()) => "Estado cargado desde ranura 01".into(),
                                    Err(e) => format!("Sin estado: {e}"),
                                };
                            }
                            ui.close();
                        }
                    });

                    icons::menu_button(ui, Icon::Expand, "Ver", p.menu_accent.color(), |ui| {
                        if icons::icon_button(ui, Icon::Expand, "Pantalla completa (F11)", accent).clicked() {
                            self.toggle_game_fullscreen();
                            ui.close();
                        }
                        if icons::icon_button(
                            ui,
                            Icon::Eye,
                            if self.bar_visible { "Ocultar barra (Ctrl+F11)" } else { "Mostrar barra (Ctrl+F11)" },
                            accent,
                        ).clicked() {
                            self.bar_visible = !self.bar_visible;
                            ui.close();
                        }
                        ui.separator();
                        if icons::icon_button(ui, Icon::Palette, "Personalización (abre menú)", accent).clicked() {
                            self.return_to_menu(Some(AppTab::Appearance));
                            ui.close();
                        }
                        if icons::icon_button(ui, Icon::Display, "Gráficos y frame-skip (abre menú)", accent).clicked() {
                            self.return_to_menu(Some(AppTab::AdvancedGraphics));
                            ui.close();
                        }
                        if icons::icon_button(ui, Icon::Bolt, "Benchmark (abre menú)", accent).clicked() {
                            self.return_to_menu(Some(AppTab::Benchmark));
                            ui.close();
                        }
                    });

                    icons::menu_button(ui, Icon::Amiibo, "Herramientas", p.menu_accent.color(), |ui| {
                        if icons::icon_button(ui, Icon::Amiibo, "Amiibo (abre menú)", accent).clicked() {
                            self.return_to_menu(Some(AppTab::Amiibo));
                            ui.close();
                        }
                        if icons::icon_button(ui, Icon::Store, "Mod Store (abre menú)", accent).clicked() {
                            self.return_to_menu(Some(AppTab::ModStore));
                            ui.close();
                        }
                        if icons::icon_button(ui, Icon::Logs, "Registros y sesión (abre menú)", accent).clicked() {
                            self.return_to_menu(Some(AppTab::Logs));
                            ui.close();
                        }
                        ui.separator();
                        ui.label(egui::RichText::new(format!(
                            "Núcleo activo · {} · {}",
                            self.session.as_ref().map(|s| s.game.title.clone()).unwrap_or_default(),
                            self.session.as_ref().map(|s| s.settings.renderer_backend.clone()).unwrap_or_default()
                        )).small().color(p.muted_text.color()));
                    });

                    icons::menu_button(ui, Icon::Expand, "Controles", p.menu_accent.color(), |ui| {
                        let mut kb = self.cfg.system.use_keyboard_controller;
                        if icons::checkbox(ui, Icon::Keyboard, &mut kb, "Teclado como mando", accent).changed() {
                            self.cfg.system.use_keyboard_controller = kb;
                            self.mark_dirty();
                        }
                        let mut vib = self.cfg.system.controller_vibration;
                        if icons::checkbox(ui, Icon::Controller, &mut vib, "Vibración del mando", accent).changed() {
                            self.cfg.system.controller_vibration = vib;
                            self.mark_dirty();
                        }
                        ui.separator();
                        ui.label("F11 = pantalla completa · Ctrl+F11 = ocultar barra");
                        ui.label("Esc = volver al menú de inicio");
                        if icons::icon_button(ui, Icon::Settings, "Sistema y controles (abre menú)", accent).clicked() {
                            self.return_to_menu(Some(AppTab::System));
                            ui.close();
                        }
                    });

                    icons::menu_button(ui, Icon::Display, "Opciones", p.menu_accent.color(), |ui| {
                        ui.label(egui::RichText::new("Frame-skip global").color(accent).strong());
                        for mode in [
                            FrameSkipMode::Off,
                            FrameSkipMode::Manual,
                            FrameSkipMode::Auto,
                            FrameSkipMode::AutoAggressive,
                            FrameSkipMode::Eco,
                        ] {
                            if icons::selectable_label(ui, Icon::Game, self.cfg.graphics.frameskip.mode == mode && self.cfg.graphics.frameskip.enabled == (mode != FrameSkipMode::Off), mode.label(), accent, p.glow.color()).clicked() {
                                self.cfg.graphics.frameskip.mode = mode;
                                self.cfg.graphics.frameskip.enabled = mode != FrameSkipMode::Off;
                                self.mark_dirty();
                                ui.close();
                            }
                        }
                        ui.separator();
                        if icons::icon_button(ui, Icon::Display, "Gráficos avanzados (abre menú)", accent).clicked() {
                            self.return_to_menu(Some(AppTab::AdvancedGraphics));
                            ui.close();
                        }
                    });

                    icons::menu_button(ui, Icon::Audio, "Audio", p.menu_accent.color(), |ui| {
                        let mut vol = (self.cfg.system.audio_volume * 100.0).round() as u32;
                        let mute_icon = if self.cfg.system.effective_audio_muted() { Icon::Muted } else { Icon::Audio };
                        ui.horizontal(|ui| {
                            icons::icon(ui, mute_icon, 16.0, accent);
                            if ui.add(egui::Slider::new(&mut vol, 0..=100).text("Volumen del juego (%)")).changed() {
                                self.cfg.system.audio_volume = vol as f32 / 100.0;
                                if vol > 0 {
                                    self.cfg.system.audio_muted = false;
                                }
                                self.apply_live_audio();
                            }
                        });
                        if icons::icon_button(ui, mute_icon, if self.cfg.system.audio_muted { "Activar audio (Ctrl+M)" } else { "Silenciar audio (Ctrl+M)" }, accent).clicked() {
                            self.toggle_audio_mute();
                            ui.close();
                        }
                        let mut bg = self.cfg.system.mute_when_in_background;
                        if icons::checkbox(ui, Icon::Audio, &mut bg, "Silenciar en segundo plano", accent).changed() {
                            self.cfg.system.mute_when_in_background = bg;
                            self.apply_live_audio();
                        }
                        ui.separator();
                        for (id, label) in [(0, "Auto"), (1, "Cubeb"), (2, "SDL3"), (3, "Null")] {
                            let _ = id;
                            if icons::selectable_label(ui, Icon::Audio, self.cfg.system.audio_backend.eq_ignore_ascii_case(label), label, accent, p.glow.color()).clicked() {
                                self.cfg.system.audio_backend = label.into();
                                self.apply_live_audio();
                                self.status_message = format!("Motor de audio: {label} (se aplica al relanzar)");
                                ui.close();
                            }
                        }
                        ui.separator();
                        egui::ComboBox::from_label("Dispositivo")
                            .selected_text(&self.cfg.system.audio_device)
                            .width(210.0)
                            .show_ui(ui, |ui| {
                                let mut dev = self.cfg.system.audio_device.clone();
                                let changed = icons::selectable_value(ui, Icon::Audio, &mut dev, "auto".into(), "Automático (WASAPI)", accent, p.glow.color()).changed()
                                    || self.audio_devices.iter().any(|name| {
                                        icons::selectable_value(ui, Icon::Audio, &mut dev, name.clone(), name, accent, p.glow.color()).changed()
                                    });
                                if changed {
                                    self.cfg.system.audio_device = dev;
                                    self.apply_live_audio();
                                    self.status_message = "Dispositivo de salida actualizado (se aplica al relanzar)".into();
                                }
                            });
                        if icons::small_button(ui, Icon::Refresh, "Detectar dispositivos", accent).clicked() {
                            self.refresh_audio_devices();
                        }
                        ui.separator();
                        ui.label("Ctrl+M = silenciar · Ctrl+− / Ctrl++ = volumen");
                        if icons::icon_button(ui, Icon::Settings, "Ajustes completos de audio (abre menú)", accent).clicked() {
                            self.return_to_menu(Some(AppTab::System));
                            ui.close();
                        }
                    });

                    icons::menu_button(ui, Icon::Library, "Ayuda", p.menu_accent.color(), |ui| {
                        ui.label("Romaslator 1.0.0 · barra de emulación");
                        ui.label("F11: pantalla completa · Ctrl+F11: ocultar barra");
                        ui.label("Botón «Volver al menú»: conserva tu biblioteca cargada");
                    });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if icons::pill_button(ui, Icon::Back, "Volver al menú", p.glow.color(), 26.0).clicked() {
                            self.return_to_menu(None);
                        }
                        ui.add_space(4.0);
                        let mute_icon = if self.cfg.system.effective_audio_muted() { Icon::Muted } else { Icon::Audio };
                        if icons::icon_button(ui, mute_icon, if self.cfg.system.effective_audio_muted() { "Activar audio (Ctrl+M)" } else { "Silenciar audio (Ctrl+M)" }, accent).clicked() {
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
                                format!("{core_fps} FPS · F11")
                            } else {
                                format!("{:.0} FPS · F11", s.fps_ema)
                            };
                            ui.label(egui::RichText::new(text).size(11.0).color(p.glow.color()).strong());
                        }
                    });
                });
            });
    }
}

fn ctx_repaint(ctx: &egui::Context) {
    ctx.request_repaint();
}
