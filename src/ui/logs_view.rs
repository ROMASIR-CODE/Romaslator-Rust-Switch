//! Session log viewer, live emulation telemetry and compatibility report editor.

use crate::icons::{self, Icon};
use super::RomaslatorApp;
use crate::emulation::{CompatibilityStatus, host_gpu_name};
use eframe::egui;

impl RomaslatorApp {
    pub fn draw_logs(&mut self, ui: &mut egui::Ui) {
        let p = self.active_palette().clone();
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Registros y sesión").size(22.0).color(p.glow.color()).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if icons::button(ui, Icon::Shield, "Enviar informe de compatibilidad", p.menu_accent.color()).clicked() {
                    self.show_report_editor = true;
                }
                if icons::button(ui, Icon::Clear, "Limpiar filtro", p.menu_accent.color()).clicked() {
                    self.log_filter.clear();
                }
                ui.text_edit_singleline(&mut self.log_filter);
                ui.label("Filtro:");
            });
        });
        ui.separator();

        if let Some(session) = self.session.as_ref() {
            let d = session.last_decision;
            let state = session.state;
            self.header_card(
                ui,
                &format!("{} · {}", session.game.title, state.label()),
                &format!(
                    "FPS {:.1} · EMA {:.2} ms · p95 {:.2} ms · saltos {} · presentados {} / total {} · GPU {} · {}",
                    session.fps_ema,
                    d.map(|x| x.frame_time_ema_ms).unwrap_or(0.0),
                    d.map(|x| x.p95_ms).unwrap_or(0.0),
                    d.map(|x| x.skip_count).unwrap_or(0),
                    session.frame_skip.stats().1,
                    session.frame_skip.stats().0,
                    host_gpu_name(),
                    if let Some(pid) = session.external_pid { format!("núcleo PID {pid}") } else { "sin núcleo".into() }
                ),
            );
            if let Some(core) = session.core_path.as_ref() {
                ui.label(egui::RichText::new(format!("Núcleo: {}", core.display())).small());
            }
            if let Some(ini) = session.core_config_path.as_ref() {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(format!("Config: {}", ini.display())).small());
                    if icons::small_button(ui, Icon::FolderOpen, "Abrir INI", p.menu_accent.color()).clicked() {
                        let _ = super::library_view::open_in_explorer(ini);
                    }
                });
            }
            let p = self.active_palette().clone();
            let accent = p.menu_accent.color();
            ui.horizontal_wrapped(|ui| {
                if state == crate::emulation::SessionState::Running {
                    if crate::icons::icon_button(ui, crate::icons::Icon::Pause, "Pausar", accent).clicked() { self.session.as_mut().unwrap().pause(); }
                    if crate::icons::icon_button(ui, crate::icons::Icon::Stop, "Detener", accent).clicked() { self.stop_session(); }
                } else if state == crate::emulation::SessionState::Paused {
                    if crate::icons::icon_button(ui, crate::icons::Icon::Resume, "Reanudar", accent).clicked() { self.session.as_mut().unwrap().resume(); }
                }
                if crate::icons::icon_button(ui, crate::icons::Icon::Refresh, "Reiniciar sesión", accent).clicked() { self.launch_selected(); }
                if crate::icons::icon_button(ui, crate::icons::Icon::Save, "Guardar estado 01", accent).clicked() {
                    if let Some(s) = self.session.as_mut() {
                        if let Err(e) = s.save_state(1, &self.cfg) { self.status_message = e; }
                    }
                }
                if crate::icons::icon_button(ui, crate::icons::Icon::Restore, "Cargar estado 01", accent).clicked() {
                    if let Some(s) = self.session.as_mut() {
                        if let Err(e) = s.load_state(1, &self.cfg) { self.status_message = e; }
                    }
                }
            });
        } else {
            self.header_card(ui, "Sin sesión activa", "Selecciona un juego en Biblioteca y pulsa Lanzar para iniciar el arnés de emulación.");
        }

        ui.separator();
        self.section_title(ui, "Registro de eventos");
        let q = self.log_filter.trim().to_lowercase();
        let lines: Vec<String> = self
            .session
            .as_ref()
            .map(|s| s.logs.iter().map(|l| l.format()).filter(|l| q.is_empty() || l.to_lowercase().contains(&q)).collect())
            .unwrap_or_default();
        let mut log_text = lines.join("\n");
        egui::ScrollArea::vertical()
            .id_salt("romaslator_logs")
            .stick_to_bottom(true)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.add(
                    egui::TextEdit::multiline(&mut log_text)
                        .font(egui::TextStyle::Monospace)
                        .desired_rows(22)
                        .interactive(false)
                        .frame(egui::Frame::NONE),
                );
            });

        ui.separator();
        self.section_title(ui, "Descriptor de lanzamiento activo");
        let tid = self.session.as_ref().map(|s| s.game.title_id.clone()).unwrap_or_default();
        if !tid.is_empty() {
            let path = self.cfg.paths.cache_dir.join(format!("launch_{tid}.json"));
            ui.label(format!("{} · {}", path.display(), if path.is_file() { "generado" } else { "pendiente" }));
            if icons::button(ui, Icon::FolderOpen, "Abrir carpeta de caché", p.menu_accent.color()).clicked() {
                let _ = super::library_view::open_in_explorer(&self.cfg.paths.cache_dir);
            }
        }
    }

    pub fn draw_report_editor(&mut self, ctx: &egui::Context) {
        let p = self.active_palette().clone();
        egui::Window::new("Informe de compatibilidad")
            .order(egui::Order::Foreground)
            .collapsible(false)
            .resizable(false)
            .default_width(520.0)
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
                        if crate::icons::icon_button(ui, crate::icons::Icon::Back, "Cerrar", p.menu_accent.color()).on_hover_text("Salir del informe (Esc)").clicked() {
                            self.show_report_editor = false;
                        }
                    });
                });
                if let Some(session) = self.session.as_ref() {
                    let report = session.compatibility_report();
                    ui.label(format!("{} [{}] · {}", report.title, report.title_id, report.status.label()));
                    ui.label(format!(
                        "FPS {:.1} · p95 {:.2} ms · salto medio {:.2} · GPU {} · {} {}",
                        report.fps_average, report.frame_time_p95_ms, report.avg_skip,
                        report.gpu, report.os, report.arch
                    ));
                } else {
                    ui.label("Informe basado en la configuración actual (sin sesión activa).");
                }
                ui.horizontal_wrapped(|ui| {
                    for status in [
                        CompatibilityStatus::Perfect,
                        CompatibilityStatus::Great,
                        CompatibilityStatus::Playable,
                        CompatibilityStatus::Intro,
                        CompatibilityStatus::Menus,
                        CompatibilityStatus::Boots,
                        CompatibilityStatus::Crashes,
                    ] {
                        if icons::selectable_label(ui, Icon::Logs, self.report_status == status, status.label(), p.menu_accent.color(), p.glow.color()).clicked() {
                            self.report_status = status;
                        }
                    }
                });
                ui.add(egui::TextEdit::multiline(&mut self.report_notes).desired_rows(4).hint_text("Notas: parches usados, zonas problemáticas, rendimiento…"));
                ui.horizontal(|ui| {
                    if icons::button(ui, Icon::Save, "Guardar informe local", p.menu_accent.color()).clicked() {
                        let report = match self.session.as_ref() {
                            Some(s) => {
                                let mut r = s.compatibility_report();
                                r.status = self.report_status;
                                r.notes = self.report_notes.clone();
                                r
                            }
                            None => {
                                let mut r = crate::emulation::CompatibilityReport {
                                    schema: 1,
                                    created_at: chrono::Utc::now(),
                                    title_id: self.selected_game.and_then(|i| self.library.games.get(i)).map(|g| g.title_id.clone()).unwrap_or_default(),
                                    title: self.selected_game.and_then(|i| self.library.games.get(i)).map(|g| g.title.clone()).unwrap_or_default(),
                                    game_version: String::new(),
                                    status: self.report_status,
                                    fps_average: 0.0,
                                    fps_min: 0.0,
                                    frame_time_p95_ms: 0.0,
                                    avg_skip: 0.0,
                                    session_minutes: 0.0,
                                    console_mode: self.cfg.system.console_mode,
                                    resolution_scale: self.cfg.graphics.resolution_scale,
                                    upscaler: self.cfg.graphics.upscaler,
                                    gpu_thread_split: self.cfg.graphics.gpu_thread_split,
                                    frameskip_mode: self.cfg.graphics.frameskip.mode,
                                    enabled_addons: Vec::new(),
                                    os: std::env::consts::OS.to_owned(),
                                    arch: std::env::consts::ARCH.to_owned(),
                                    gpu: host_gpu_name(),
                                    cpu_threads: std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1),
                                    notes: self.report_notes.clone(),
                                };
                                let _ = &mut r;
                                r
                            }
                        };
                        let dir = self.cfg.paths.cache_dir.join("reports");
                        let _ = std::fs::create_dir_all(&dir);
                        let path = dir.join(format!("{}_{}.json", report.title_id, chrono::Utc::now().format("%Y%m%d_%H%M%S")));
                        match std::fs::write(&path, serde_json::to_string_pretty(&report).unwrap_or_default()) {
                            Ok(()) => self.status_message = format!("Informe guardado: {}", path.display()),
                            Err(e) => self.status_message = format!("Error al guardar informe: {e}"),
                        }
                        self.show_report_editor = false;
                    }
                    if icons::button(ui, Icon::Close, "Cancelar", p.menu_accent.color()).clicked() {
                        self.show_report_editor = false;
                    }
                });
            });
    }
}
