//! Benchmark view: comparative Romaslator vs reference-core runs, live session
//! telemetry, and JSON/CSV export.

use crate::icons::{self, Icon};
use super::RomaslatorApp;
use crate::benchmark::{run_comparison, BenchmarkComparison};
use eframe::egui;
use std::sync::{Arc, Mutex};

pub type BenchmarkJob = Arc<Mutex<Option<Result<BenchmarkComparison, String>>>>;

impl RomaslatorApp {
    pub fn draw_benchmark(&mut self, ui: &mut egui::Ui) {
        let p = self.active_palette().clone();
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Benchmark de rendimiento").size(22.0).color(p.glow.color()).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if icons::button(ui, Icon::Save, "Guardar CSV", p.menu_accent.color()).clicked() {
                    if let Some(cmp) = &self.benchmark_last {
                        if let Some(path) = rfd::FileDialog::new()
                            .set_file_name("romaslator-benchmark.csv")
                            .add_filter("CSV", &["csv"])
                            .save_file()
                        {
                            self.status_message = match std::fs::write(&path, cmp.to_csv()) {
                                Ok(()) => format!("CSV guardado: {}", path.display()),
                                Err(e) => format!("Error al guardar CSV: {e}"),
                            };
                        }
                    }
                }
                if icons::button(ui, Icon::Save, "Guardar JSON", p.menu_accent.color()).clicked() {
                    if let Some(cmp) = &self.benchmark_last {
                        if let Some(path) = rfd::FileDialog::new()
                            .set_file_name("romaslator-benchmark.json")
                            .add_filter("JSON", &["json"])
                            .save_file()
                        {
                            self.status_message = match serde_json::to_string_pretty(cmp)
                                .map_err(|e| e.to_string())
                                .and_then(|text| std::fs::write(&path, text).map_err(|e| e.to_string()))
                            {
                                Ok(()) => format!("JSON guardado: {}", path.display()),
                                Err(e) => format!("Error al guardar JSON: {e}"),
                            };
                        }
                    }
                }
            });
        });

        self.header_card(ui, "Comparativa Romaslator frente al núcleo de referencia",
            "Mismo juego, mismo INI y mismos argumentos · mide arranque y FPS reales del título.");

        ui.horizontal(|ui| {
            ui.add(egui::Slider::new(&mut self.benchmark_duration, 3.0..=30.0).text("Segundos por prueba"));
            let running = self.benchmark_job.is_some();
            if ui.add_enabled(!running && self.selected_game.is_some(), egui::Button::new("Ejecutar benchmark comparativo")).clicked() {
                self.start_benchmark();
            }
            if running {
                ui.spinner();
                ui.label(egui::RichText::new("Midiendo arranque y FPS…").color(p.menu_accent.color()));
            }
        });

        if let Some(err) = &self.benchmark_error {
            ui.label(egui::RichText::new(format!("Error: {err}")).color(egui::Color32::from_rgb(246, 118, 118)));
        }

        if let Some(cmp) = &self.benchmark_last {
            ui.separator();
            self.section_title(ui, "Resultados");
            ui.label(egui::RichText::new(cmp.summary()).color(p.glow.color()).strong());
            ui.label(egui::RichText::new(format!(
                "Ventaja: {} · arranque {:+} ms · p10 referencia {:.1} FPS / Romaslator {:.1} FPS",
                cmp.winner, cmp.startup_delta_ms, cmp.reference.fps_p10, cmp.romaslator.fps_p10
            )).small().color(p.muted_text.color()));
            ui.add_space(6.0);

            egui::Grid::new("romaslator_benchmark_grid")
                .striped(true)
                .spacing([18.0, 6.0])
                .show(ui, |ui| {
                    ui.label(egui::RichText::new("Métrica").strong());
                    ui.label(egui::RichText::new("Núcleo de referencia").strong());
                    ui.label(egui::RichText::new("Romaslator").strong());
                    ui.end_row();
                    for (name, a, b) in [
                        ("Tiempo de arranque", format!("{} ms", cmp.reference.startup_ms), format!("{} ms", cmp.romaslator.startup_ms)),
                        ("FPS medios", format!("{:.1}", cmp.reference.fps_avg), format!("{:.1}", cmp.romaslator.fps_avg)),
                        ("FPS mínimos", format!("{:.1}", cmp.reference.fps_min), format!("{:.1}", cmp.romaslator.fps_min)),
                        ("FPS p10", format!("{:.1}", cmp.reference.fps_p10), format!("{:.1}", cmp.romaslator.fps_p10)),
                        ("Frame time p95", format!("{:.2} ms", cmp.reference.frame_time_p95_ms), format!("{:.2} ms", cmp.romaslator.frame_time_p95_ms)),
                        ("Muestras", cmp.reference.sample_count.to_string(), cmp.romaslator.sample_count.to_string()),
                        ("Configuración", cmp.reference.config_summary.clone(), cmp.romaslator.config_summary.clone()),
                    ] {
                        ui.label(name);
                        ui.label(a);
                        ui.label(b);
                        ui.end_row();
                    }
                });
        } else {
            ui.label(egui::RichText::new("Sin resultados todavía. Selecciona un juego y ejecuta la comparativa.").color(p.muted_text.color()));
        }

        ui.separator();
        self.section_title(ui, "Telemetría de la sesión activa");
        match self.session.as_ref() {
            Some(s) => {
                let (total, presented, skipped) = s.frame_skip.stats();
                ui.label(format!(
                    "{} · {} · backend {} · {:.1} FPS · {:.2} ms/frame · presentados {} / saltados {} de {}",
                    s.game.title,
                    s.state.label(),
                    s.settings.renderer_backend,
                    s.fps_ema,
                    s.frame_ms_ema,
                    presented,
                    skipped,
                    total
                ));
                ui.label(format!(
                    "Frame-skip: {} · objetivo {} FPS · máx. {} saltos · FPS del título: {}",
                    s.settings.frameskip_mode.label(),
                    s.settings.frameskip_target_fps,
                    s.settings.frameskip_max_skip,
                    crate::core_bridge::LAST_CORE_FPS.load(std::sync::atomic::Ordering::Relaxed)
                ));
            }
            None => {
                ui.label(egui::RichText::new("No hay ninguna sesión de juego abierta.").color(p.muted_text.color()));
            }
        }
    }

    fn start_benchmark(&mut self) {
        let Some(idx) = self.selected_game else { return };
        let Some(game) = self.library.games.get(idx).cloned() else { return };
        let Some(core) = crate::core_bridge::find_core(self.cfg.core_executable.as_deref()) else {
            self.benchmark_error = Some("Núcleo de emulación no encontrado".into());
            return;
        };
        let mods = self.mod_store.effective_paths(&game.title_id);
        let settings = crate::emulation::CoreSettings::from_config(&game, &self.cfg, mods);
        let cli = self.cli_args.clone();
        let duration = self.benchmark_duration;
        let job: BenchmarkJob = Arc::new(Mutex::new(None));
        let worker = job.clone();
        let ctx = self.ctx.clone();
        std::thread::spawn(move || {
            let result = run_comparison(&settings, &cli, &core, duration);
            if let Ok(mut guard) = worker.lock() {
                *guard = Some(result);
            }
            ctx.request_repaint();
        });
        self.benchmark_job = Some(job);
        self.benchmark_error = None;
        self.status_message = "Benchmark en curso…".into();
    }

    /// Collect a finished background benchmark and store the result.
    pub fn poll_benchmark(&mut self) {
        let Some(job) = self.benchmark_job.take() else { return };
        let result = match job.lock() {
            Ok(mut guard) => guard.take(),
            Err(_) => Some(Err("El hilo del benchmark se cerró".into())),
        };
        match result {
            Some(Ok(cmp)) => {
                self.benchmark_last = Some(cmp.clone());
                self.benchmark_error = None;
                self.status_message = cmp.summary();
            }
            Some(Err(e)) => {
                self.benchmark_error = Some(e.clone());
                self.status_message = format!("Benchmark fallido: {e}");
            }
            None => self.benchmark_job = Some(job),
        }
    }
}
