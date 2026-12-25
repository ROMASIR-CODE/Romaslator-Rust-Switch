//! Advanced Graphics: renderer enhancements plus the
//! generic global adaptive frame-skip engine, tunable and live-monitored.

use crate::icons::{self, Icon};
use super::RomaslatorApp;
use crate::config::Upscaler;
use crate::frameskip::FrameSkipMode;
use eframe::egui;

impl RomaslatorApp {
    pub fn draw_advanced_graphics(&mut self, ui: &mut egui::Ui) {
        let p = self.active_palette().clone();
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Gráficos avanzados").size(22.0).color(p.glow.color()).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if icons::button(ui, Icon::Display, "Restablecer gráficos", p.menu_accent.color()).clicked() {
                    self.cfg.graphics = Default::default();
                    self.mark_dirty();
                    self.status_message = "Gráficos restaurados a valores recomendados".into();
                }
                if icons::button(ui, Icon::Check, "Aplicar recomendados", p.menu_accent.color()).clicked() {
                    self.apply_recommended_graphics();
                }
            });
        });

        egui::ScrollArea::vertical()
            .id_salt("romaslator_graphics_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                self.draw_frameskip_section(ui);
                ui.separator();
                self.draw_renderer_section(ui);
                ui.separator();
                self.draw_enhancements_section(ui);
            });
    }

    fn apply_recommended_graphics(&mut self) {
        let g = &mut self.cfg.graphics;
        g.resolution_scale = 1.0;
        g.upscaler = Upscaler::FSR;
        g.frame_generation = 1;
        g.vsync = false;
        g.fps_limit = 60;
        g.async_shader_compilation = true;
        g.pipeline_cache = true;
        g.shader_cache = true;
        g.preload_shaders = true;
        g.gpu_thread_split = true;
        g.nx2_boost = true;
        g.cpu_thread_count = 4;
        g.fast_memcpy = true;
        g.frameskip = Default::default();
        self.mark_dirty();
        self.status_message = "Perfil recomendado aplicado (incluye Frame-skip Auto global)".into();
    }

    /// Generic global frame-skip — works for any Switch / Switch 2 title without
    /// per-game tables: EMA + p95 timing, hysteresis, spike boost, delta-time
    /// compensation, input-latency guard and learned per-title warm starts.
    fn draw_frameskip_section(&mut self, ui: &mut egui::Ui) {
        let p = self.active_palette().clone();
        egui::Frame::default()
            .fill(p.panel_bg.alpha(225))
            .stroke(egui::Stroke::new(1.5, p.menu_accent.alpha(220)))
            .corner_radius(egui::CornerRadius::same(10))
            .inner_margin(egui::Margin::same(12))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    crate::icons::icon(ui, crate::icons::Icon::Bolt, 17.0, p.glow.color());
                    ui.label(egui::RichText::new("Frame-skip genérico global (adaptativo)").size(17.0).color(p.glow.color()).strong());
                    ui.label(egui::RichText::new("sin listas por juego · se adapta a cualquier título").small().color(p.muted_text.color()));
                });
                ui.label(egui::RichText::new(
                    "Mide el tiempo real de entrega de cada frame, estima la media móvil y el p95, y salta solo los frames necesarios compensando el delta-time para no frenar la simulación."
                ).small().color(p.muted_text.color()));
                ui.separator();

                let fs = &mut self.cfg.graphics.frameskip;
                let mut dirty = false;
                dirty |= icons::checkbox(ui, Icon::Bolt, &mut fs.enabled, "Activar frame-skip global", p.menu_accent.color()).changed();
                ui.horizontal_wrapped(|ui| {
                    ui.label("Modo:");
                    for mode in [
                        FrameSkipMode::Off,
                        FrameSkipMode::Manual,
                        FrameSkipMode::Auto,
                        FrameSkipMode::AutoAggressive,
                        FrameSkipMode::Eco,
                    ] {
                        if icons::selectable_label(ui, Icon::Display, fs.mode == mode, mode.label(), p.menu_accent.color(), p.glow.color()).changed() {
                            fs.mode = mode;
                            fs.enabled = mode != FrameSkipMode::Off;
                            dirty = true;
                        }
                    }
                });
                ui.separator();
                ui.columns(2, |cols| {
                    let l = &mut cols[0];
                    l.label(egui::RichText::new("Presupuesto y límites").color(p.menu_accent.color()).strong());
                    dirty |= l.add(egui::Slider::new(&mut fs.target_fps, 20..=120).text("FPS objetivo")).changed();
                    dirty |= l.add(egui::Slider::new(&mut fs.min_fps_floor, 10..=60).text("Suelo mínimo de FPS")).changed();
                    dirty |= l.add(egui::Slider::new(&mut fs.max_skip, 1..=12).text("Máximo de saltos")).changed();
                    dirty |= l.add(egui::Slider::new(&mut fs.manual_skip, 0..=12).text("Saltos manuales")).changed();
                    dirty |= l.add(egui::Slider::new(&mut fs.hysteresis_ms, 0.0..=6.0).text("Histeresis (ms)")).changed();

                    let r = &mut cols[1];
                    r.label(egui::RichText::new("Adaptación y suavizado").color(p.menu_accent.color()).strong());
                    dirty |= r.add(egui::Slider::new(&mut fs.sample_window, 16..=256).text("Ventana de muestras")).changed();
                    dirty |= r.add(egui::Slider::new(&mut fs.consecutive_slow, 1..=20).text("Frames lentos para subir")).changed();
                    dirty |= r.add(egui::Slider::new(&mut fs.consecutive_fast, 1..=40).text("Frames rápidos para bajar")).changed();
                    dirty |= r.add(egui::Slider::new(&mut fs.spike_percentile, 0.5..=0.99).text("Percentil de picos")).changed();
                    dirty |= icons::checkbox(r, Icon::Bolt, &mut fs.spike_boost, "Refuerzo ante picos (p95)", p.menu_accent.color()).changed();
                    dirty |= icons::checkbox(r, Icon::Clock, &mut fs.delta_compensation, "Compensar delta-time (evita cámara lenta)", p.menu_accent.color()).changed();
                    dirty |= icons::checkbox(r, Icon::Clock, &mut fs.input_latency_guard, "Protección de latencia de entrada", p.menu_accent.color()).changed();
                    dirty |= icons::checkbox(r, Icon::Import, &mut fs.learn_per_game, "Aprender perfil por título (arranque en caliente)", p.menu_accent.color()).changed();
                });
                ui.label(egui::RichText::new(format!(
                    "Límite efectivo: {} saltos por frame · suelo {} FPS · modo {}",
                    fs.effective_max_skip(),
                    fs.min_fps_floor,
                    fs.mode.label()
                )).small().color(p.muted_text.color()));

                if dirty {
                    self.mark_dirty();
                    self.apply_live_frameskip();
                }

                // Live telemetry from the active session's AdaptiveFrameSkip.
                if let Some(session) = self.session.as_ref() {
                    ui.separator();
                    ui.label(egui::RichText::new("Telemetría en vivo").color(p.menu_accent.color()).strong());
                    let (total, presented, skipped) = session.frame_skip.stats();
                    let d = session.last_decision;
                    ui.label(format!(
                        "FPS {:.1} · EMA {:.2} ms · p95 {:.2} ms · saltos actuales {} · presentados {} / saltados {} (motivo: {})",
                        session.fps_ema,
                        d.map(|x| x.frame_time_ema_ms).unwrap_or(0.0),
                        d.map(|x| x.p95_ms).unwrap_or(0.0),
                        d.map(|x| x.skip_count).unwrap_or(0),
                        presented,
                        skipped,
                        d.map(|x| x.reason).unwrap_or("—")
                    ));
                    ui.label(format!(
                        "Perfiles aprendidos: {} · total frames: {}",
                        session.frame_skip.learned.len(),
                        total
                    ));
                }
            });
    }

    fn draw_renderer_section(&mut self, ui: &mut egui::Ui) {
        let p = self.active_palette().clone();
        self.section_title(ui, "Renderizado y escalado");
        let g = &mut self.cfg.graphics;
        ui.horizontal(|ui| {
            egui::ComboBox::from_label("Backend")
                .selected_text(&g.renderer_backend)
                .show_ui(ui, |ui| {
                    for b in ["Vulkan", "OpenGL", "D3D12", "Null"] {
                        icons::selectable_value(ui, Icon::Display, &mut g.renderer_backend, b.to_owned(), b, p.menu_accent.color(), p.glow.color());
                    }
                });
            egui::ComboBox::from_label("Escalado / upscaler")
                .selected_text(g.upscaler.label())
                .show_ui(ui, |ui| {
                    for u in [Upscaler::None, Upscaler::DLSS, Upscaler::FSR, Upscaler::Bilinear, Upscaler::Nearest] {
                        icons::selectable_value(ui, Icon::Display, &mut g.upscaler, u, u.label(), p.menu_accent.color(), p.glow.color());
                    }
                });
        });
        let mut dirty = false;
        dirty |= ui.add(egui::Slider::new(&mut g.resolution_scale, 0.5..=4.0).text("Escala interna de resolución")).changed();
        dirty |= ui.add(egui::Slider::new(&mut g.frame_generation, 1..=4).text("Generación de frames (x)")).changed();
        dirty |= ui.add(egui::Slider::new(&mut g.fps_limit, 30..=144).text("Límite de FPS")).changed();
        dirty |= ui.add(egui::Slider::new(&mut g.cpu_thread_count, 1..=16).text("Hilos de CPU")).changed();
        dirty |= ui.add(egui::Slider::new(&mut g.anisotropic_filtering, 0..=16).text("Filtrado anisótropo")).changed();
        dirty |= icons::checkbox(ui, Icon::Display, &mut g.vsync, "VSync", p.menu_accent.color()).changed();
        dirty |= icons::checkbox(ui, Icon::Display, &mut g.hdr, "Salida HDR nativa (Switch 2)", p.menu_accent.color()).changed();
        dirty |= icons::checkbox(ui, Icon::Display, &mut g.dithering, "Dithering", p.menu_accent.color()).changed();
        ui.horizontal(|ui| {
            ui.label("Modo de consola:");
            if icons::selectable_label(ui, Icon::Display, !g.docked_mode, "Handheld (720p)", p.menu_accent.color(), p.glow.color()).clicked() {
                g.docked_mode = false;
                dirty = true;
            }
            if icons::selectable_label(ui, Icon::Display, g.docked_mode, "Docked (1080p)", p.menu_accent.color(), p.glow.color()).clicked() {
                g.docked_mode = true;
                dirty = true;
            }
        });
        dirty |= icons::checkbox(ui, Icon::Eye, &mut g.show_performance_overlay, "Superposición de rendimiento", p.menu_accent.color()).changed();
        ui.horizontal(|ui| {
            egui::ComboBox::from_label("Filtro de texturas")
                .selected_text(&g.texture_filter)
                .show_ui(ui, |ui| {
                    for f in ["Auto", "Nearest", "Bilinear", "Bicubic", "Spline-1", "Gaussian", "Lanczos", "ScaleForce", "FSR", "Area", "MMPX", "SGSR", "SGSR Edge"] {
                        icons::selectable_value(ui, Icon::Display, &mut g.texture_filter, f.to_owned(), f, p.menu_accent.color(), p.glow.color());
                    }
                });
            egui::ComboBox::from_label("Antialiasing")
                .selected_text(&g.anti_aliasing)
                .show_ui(ui, |ui| {
                    for a in ["Auto", "No AA", "FXAA", "SMAA"] {
                        icons::selectable_value(ui, Icon::Display, &mut g.anti_aliasing, a.to_owned(), a, p.menu_accent.color(), p.glow.color());
                    }
                });
        });
        if dirty { self.mark_dirty(); }
        let _ = p;
    }

    fn draw_enhancements_section(&mut self, ui: &mut egui::Ui) {
        let p = self.active_palette().clone();
        self.section_title(ui, "Rendimiento, cachés y compatibilidad");
        let g = &mut self.cfg.graphics;
        let mut dirty = false;
        dirty |= icons::checkbox(ui, Icon::Chip, &mut g.gpu_thread_split, "Dividir hilo GPU (front / back · NX2_GPU_THREAD_SPLIT)", p.menu_accent.color()).changed();
        dirty |= icons::checkbox(ui, Icon::Bolt, &mut g.nx2_boost, "NX2 boost (optimizaciones Switch 2)", p.menu_accent.color()).changed();
        dirty |= icons::checkbox(ui, Icon::Bolt, &mut g.fast_memcpy, "Fastmem / MMU de host (CPU)", p.menu_accent.color()).changed();
        dirty |= icons::checkbox(ui, Icon::Chip, &mut g.async_shader_compilation, "Compilación asíncrona de shaders", p.menu_accent.color()).changed();
        dirty |= icons::checkbox(ui, Icon::Bolt, &mut g.preload_shaders, "Precargar shaders al iniciar el juego", p.menu_accent.color()).changed();
        dirty |= icons::checkbox(ui, Icon::Chip, &mut g.pipeline_cache, "Caché persistente de pipelines", p.menu_accent.color()).changed();
        dirty |= icons::checkbox(ui, Icon::Chip, &mut g.shader_cache, "Caché persistente de shaders", p.menu_accent.color()).changed();
        dirty |= icons::checkbox(ui, Icon::Chip, &mut g.disable_surface_cache, "Desactivar caché de superficies", p.menu_accent.color()).changed();
        ui.label(egui::RichText::new(
            "Equivalentes CPU adicionales: Unsafe FMA, Faster FRSQRTE/FRECPE, Faster ASIMD, ignorar monitor global, auto-stub de servicios y HLE de macros (se exportan en launch_<TITLE_ID>.json)."
        ).small().color(p.muted_text.color()));
        if dirty { self.mark_dirty(); }
    }
}
