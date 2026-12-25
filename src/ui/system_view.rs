//! System, firmware/keys, audio, controls, library roots and save slots.

use super::{library_view::open_in_explorer, RomaslatorApp};
use crate::config::{ConsoleMode, SystemConfig};
use crate::emulation::inspect_firmware;
use eframe::egui;

impl RomaslatorApp {
    pub fn draw_system(&mut self, ui: &mut egui::Ui) {
        let p = self.active_palette().clone();
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Sistema y controles").size(22.0).color(p.glow.color()).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Guardar ajustes").clicked() {
                    self.save_now();
                    self.status_message = "Ajustes de sistema guardados".into();
                }
                if ui.button("Restablecer sistema").clicked() {
                    self.cfg.system = SystemConfig::default();
                    self.mark_dirty();
                }
            });
        });

        let mut s = self.cfg.system.clone();
        let mut dirty = false;

        egui::ScrollArea::vertical()
            .id_salt("romaslator_system_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                self.section_title(ui, "Consola y región");
                ui.horizontal_wrapped(|ui| {
                    for mode in [ConsoleMode::Switch1, ConsoleMode::Switch2] {
                        if ui.selectable_label(s.console_mode == mode, mode.label()).changed() {
                            s.console_mode = mode;
                            dirty = true;
                        }
                    }
                });
                ui.horizontal(|ui| {
                    egui::ComboBox::from_label("Región")
                        .selected_text(&s.region)
                        .show_ui(ui, |ui| {
                            for r in ["Europe", "USA", "Japan", "Hong Kong", "Korea", "Australia"] {
                                if ui.selectable_value(&mut s.region, r.to_owned(), r).changed() {
                                    dirty = true;
                                }
                            }
                        });
                    egui::ComboBox::from_label("Idioma")
                        .selected_text(&s.language)
                        .show_ui(ui, |ui| {
                            for l in ["Español", "English", "日本語", "Français", "Deutsch", "Italiano", "Português"] {
                                if ui.selectable_value(&mut s.language, l.to_owned(), l).changed() {
                                    dirty = true;
                                }
                            }
                        });
                    ui.label(format!("Zona horaria: {}", s.timezone));
                });
                ui.separator();

                self.section_title(ui, "Audio");
                dirty |= ui.add(egui::Slider::new(&mut s.audio_volume, 0.0..=1.0).text("Volumen")).changed();
                dirty |= ui.add(egui::Slider::new(&mut s.sound_speed, 0.5..=2.0).text("Velocidad de sonido")).changed();
                ui.horizontal(|ui| {
                    egui::ComboBox::from_label("Backend de audio")
                        .selected_text(&s.audio_backend)
                        .show_ui(ui, |ui| {
                            for b in ["Cubeb", "SDL2", "OpenAL", "Null"] {
                                if ui.selectable_value(&mut s.audio_backend, b.to_owned(), b).changed() {
                                    dirty = true;
                                }
                            }
                        });
                });
                ui.separator();

                self.section_title(ui, "Controles y guardado automático");
                dirty |= ui.checkbox(&mut s.use_keyboard_controller, "Emular mando con teclado").changed();
                dirty |= ui.checkbox(&mut s.motion_from_mouse, "Movimiento / giro con ratón").changed();
                dirty |= ui.checkbox(&mut s.controller_vibration, "Vibración del mando").changed();
                dirty |= ui.checkbox(&mut s.auto_load_saves, "Cargar guardados automáticamente").changed();
                dirty |= ui.add(egui::Slider::new(&mut s.save_every_minutes, 0..=30).text("Autoguardado cada (min, 0 = off)")).changed();
                dirty |= ui.checkbox(&mut s.check_updates_on_start, "Comprobar actualizaciones del catálogo al iniciar").changed();
                dirty |= ui.checkbox(&mut s.telemetry_reports, "Enviar informes de compatibilidad").changed();
                ui.separator();

                self.section_title(ui, "Rutas del emulador");
                let paths = [
                    ("ROMs / juegos", &mut self.cfg.paths.roms_dir),
                    ("Firmware", &mut self.cfg.paths.firmware_dir),
                    ("Claves (prod.keys / title.keys)", &mut self.cfg.paths.keys_dir),
                    ("Guardados", &mut self.cfg.paths.saves_dir),
                    ("Mods", &mut self.cfg.paths.mods_dir),
                    ("Caché / descriptores de lanzamiento", &mut self.cfg.paths.cache_dir),
                    ("Capturas", &mut self.cfg.paths.screenshots_dir),
                    ("Tarjeta SD (sdmc)", &mut self.cfg.paths.sd_card_dir),
                ];
                for (label, dir) in paths {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(label).strong());
                        ui.label(egui::RichText::new(dir.display().to_string()).small().color(p.muted_text.color()));
                        if ui.small_button("Elegir…").clicked() {
                            if let Some(chosen) = rfd::FileDialog::new().pick_folder() {
                                *dir = chosen;
                                dirty = true;
                            }
                        }
                        if ui.small_button("Abrir").clicked() {
                            let _ = open_in_explorer(dir);
                        }
                    });
                }
                ui.separator();

                self.section_title(ui, "Raíces de biblioteca");
                let mut remove_root = None;
                for (i, root) in self.cfg.library_roots.iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.label(root.display().to_string());
                        if ui.small_button("Quitar").clicked() { remove_root = Some(i); }
                    });
                }
                if let Some(i) = remove_root {
                    self.cfg.library_roots.remove(i);
                    dirty = true;
                }
                if ui.button("Añadir carpeta de juegos").clicked() {
                    if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                        self.cfg.library_roots.push(dir);
                        dirty = true;
                    }
                }

                ui.separator();
                self.section_title(ui, "Núcleo de emulación nativo");
                let detected = crate::core_bridge::find_core(self.cfg.core_executable.as_deref());
                ui.label(egui::RichText::new(format!(
                    "Núcleo detectado: {}",
                    detected.as_ref().map(|p| p.display().to_string()).unwrap_or_else(|| "ninguno".into())
                )).small());
                ui.label(egui::RichText::new(
                    "Romaslator lanza el núcleo real en pantalla completa con -c <ini> -g <juego> -f; el núcleo se detecta automáticamente o mediante ROMASLATOR_CORE."
                ).small().color(p.muted_text.color()));
                ui.horizontal_wrapped(|ui| {
                    ui.label(format!("Ruta configurada: {}", self.cfg.core_executable.as_ref().map(|p| p.display().to_string()).unwrap_or_else(|| "automática".into())));
                    if ui.small_button("Elegir núcleo…").clicked() {
                        if let Some(file) = rfd::FileDialog::new()
                            .add_filter("Núcleo", &["exe"])
                            .pick_file()
                        {
                            self.cfg.core_executable = Some(file);
                            dirty = true;
                        }
                    }
                    if self.cfg.core_executable.is_some() && ui.small_button("Automática").clicked() {
                        self.cfg.core_executable = None;
                        dirty = true;
                    }
                });
                ui.separator();

                self.section_title(ui, "Firmware y claves");
                let fw = inspect_firmware(&self.cfg);
                let p = self.active_palette().clone();
                let ok = p.glow.color();
                let bad = p.muted_text.color();
                ui.horizontal_wrapped(|ui| {
                    ui.label(format!("Firmware: {} ({})", if fw.ready { "listo" } else { "incompleto" }, fw.firmware_files.len()));
                    crate::icons::icon(ui, if fw.ready { crate::icons::Icon::Check } else { crate::icons::Icon::Close }, 12.0, if fw.ready { ok } else { bad });
                    ui.label("prod.keys");
                    crate::icons::icon(ui, if fw.prod_keys { crate::icons::Icon::Check } else { crate::icons::Icon::Close }, 12.0, if fw.prod_keys { ok } else { bad });
                    ui.label("title.keys");
                    crate::icons::icon(ui, if fw.title_keys { crate::icons::Icon::Check } else { crate::icons::Icon::Close }, 12.0, if fw.title_keys { ok } else { bad });
                    ui.label("console.keys");
                    crate::icons::icon(ui, if fw.console_keys { crate::icons::Icon::Check } else { crate::icons::Icon::Close }, 12.0, if fw.console_keys { ok } else { bad });
                });
                for m in &fw.missing {
                    ui.label(egui::RichText::new(format!("Falta: {m}")).small().color(egui::Color32::from_rgb(246, 178, 118)));
                }
                ui.separator();

                self.section_title(ui, "Ranuras de estado (sesión activa)");
                if let Some(session) = self.session.as_mut() {
                    ui.horizontal_wrapped(|ui| {
                        for slot in 1..=8u32 {
                            if ui.button(format!("Guardar {slot}")).clicked() {
                                match session.save_state(slot, &self.cfg) {
                                    Ok(_) => self.status_message = format!("Estado guardado en ranura {slot}"),
                                    Err(e) => self.status_message = e,
                                }
                            }
                            if ui.small_button(format!("Cargar {slot}")).clicked() {
                                match session.load_state(slot, &self.cfg) {
                                    Ok(()) => self.status_message = format!("Estado cargado desde ranura {slot}"),
                                    Err(e) => self.status_message = e,
                                }
                            }
                        }
                    });
                    for st in &session.saves {
                        ui.label(format!("Ranura {:02} · {} · {}", st.slot, st.path.display(), st.created_at.format("%H:%M:%S")));
                    }
                } else {
                    ui.label(egui::RichText::new("Lanza un juego para usar ranuras de estado.").color(p.muted_text.color()));
                }
            });

        self.cfg.system = s;
        if dirty {
            self.mark_dirty();
        }
    }
}
