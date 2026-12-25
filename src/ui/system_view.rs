//! System, firmware/keys, controls, library roots and save slots.

use crate::icons::{self, Icon};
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
                if icons::button(ui, Icon::Save, "Guardar ajustes", p.menu_accent.color()).clicked() {
                    self.save_now();
                    self.status_message = "Ajustes de sistema guardados".into();
                }
                if icons::button(ui, Icon::Chip, "Restablecer sistema", p.menu_accent.color()).clicked() {
                    self.cfg.system = SystemConfig::default();
                    self.mark_dirty();
                }
            });
        });

        let mut s = self.cfg.system.clone();
        let mut dirty = false;
        let mut audio_dirty = false;

        egui::ScrollArea::vertical()
            .id_salt("romaslator_system_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                self.section_title(ui, "Consola y región");
                ui.horizontal_wrapped(|ui| {
                    for mode in [ConsoleMode::Switch1, ConsoleMode::Switch2] {
                        if icons::selectable_label(ui, Icon::Chip, s.console_mode == mode, mode.label(), p.menu_accent.color(), p.glow.color()).changed() {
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
                                if icons::selectable_value(ui, Icon::Chip, &mut s.region, r.to_owned(), r, p.menu_accent.color(), p.glow.color()).changed() {
                                    dirty = true;
                                }
                            }
                        });
                    egui::ComboBox::from_label("Idioma")
                        .selected_text(&s.language)
                        .show_ui(ui, |ui| {
                            for l in ["Español", "English", "日本語", "Français", "Deutsch", "Italiano", "Português"] {
                                if icons::selectable_value(ui, Icon::Chip, &mut s.language, l.to_owned(), l, p.menu_accent.color(), p.glow.color()).changed() {
                                    dirty = true;
                                }
                            }
                        });
                    ui.label(format!("Zona horaria: {}", s.timezone));
                });
                ui.separator();

                self.section_title(ui, "Audio del juego");
                let accent = p.menu_accent.color();
                ui.horizontal_wrapped(|ui| {
                    egui::ComboBox::from_label("Motor de audio")
                        .selected_text(s.audio_engine_label())
                        .show_ui(ui, |ui| {
                            for (id, label) in [(0, "Auto"), (1, "Cubeb"), (2, "SDL3"), (3, "Null")] {
                                let _ = id;
                                if icons::selectable_value(ui, Icon::Audio, &mut s.audio_backend, label.to_owned(), label, accent, p.glow.color()).changed() {
                                    audio_dirty = true;
                                }
                            }
                        });
                    egui::ComboBox::from_label("Dispositivo de salida")
                        .selected_text(&s.audio_device)
                        .width(220.0)
                        .show_ui(ui, |ui| {
                            if icons::selectable_value(ui, Icon::Audio, &mut s.audio_device, "auto".into(), "Automático (WASAPI)", accent, p.glow.color()).changed() {
                                audio_dirty = true;
                            }
                            for dev in &self.audio_devices {
                                if icons::selectable_value(ui, Icon::Audio, &mut s.audio_device, dev.clone(), dev, accent, p.glow.color()).changed() {
                                    audio_dirty = true;
                                }
                            }
                        });
                    if icons::small_button(ui, Icon::Refresh, "Detectar dispositivos", accent).clicked() {
                        self.refresh_audio_devices();
                    }
                });
                let mute_icon = if s.effective_audio_muted() { Icon::Muted } else { Icon::Audio };
                ui.horizontal(|ui| {
                    icons::icon(ui, mute_icon, 16.0, accent);
                    let mut vol = (s.audio_volume * 100.0).round() as u32;
                    if ui.add(egui::Slider::new(&mut vol, 0..=100).text("Volumen del juego (%)")).changed() {
                        s.audio_volume = vol as f32 / 100.0;
                        if vol > 0 {
                            s.audio_muted = false;
                        }
                        audio_dirty = true;
                    }
                });
                audio_dirty |= icons::checkbox(ui, mute_icon, &mut s.audio_muted, "Silenciar audio del juego", accent).changed();
                audio_dirty |= icons::checkbox(ui, Icon::Audio, &mut s.mute_when_in_background, "Silenciar al pasar a segundo plano", accent).changed();
                ui.horizontal(|ui| {
                    if ui.add(egui::Slider::new(&mut s.system_sound_index, 0..=10).text("Tono del sistema")).changed() {
                        audio_dirty = true;
                    }
                    ui.label(egui::RichText::new("Atajos en juego: Ctrl+M silenciar · Ctrl+− / Ctrl++ volumen").small().color(p.muted_text.color()));
                });
                ui.label(egui::RichText::new("El motor y el dispositivo se aplican al relanzar; el volumen y el silencio se aplican en vivo.").small().color(p.muted_text.color()));
                ui.separator();

                self.section_title(ui, "Controles y guardado automático");
                dirty |= icons::checkbox(ui, Icon::Keyboard, &mut s.use_keyboard_controller, "Emular mando con teclado", p.menu_accent.color()).changed();
                dirty |= icons::checkbox(ui, Icon::Controller, &mut s.motion_from_mouse, "Movimiento / giro con ratón", p.menu_accent.color()).changed();
                dirty |= icons::checkbox(ui, Icon::Controller, &mut s.controller_vibration, "Vibración del mando", p.menu_accent.color()).changed();
                dirty |= icons::checkbox(ui, Icon::Restore, &mut s.auto_load_saves, "Cargar guardados automáticamente", p.menu_accent.color()).changed();
                dirty |= ui.add(egui::Slider::new(&mut s.save_every_minutes, 0..=30).text("Autoguardado cada (min, 0 = off)")).changed();
                dirty |= icons::checkbox(ui, Icon::Play, &mut s.check_updates_on_start, "Comprobar actualizaciones del catálogo al iniciar", p.menu_accent.color()).changed();
                dirty |= icons::checkbox(ui, Icon::Shield, &mut s.telemetry_reports, "Enviar informes de compatibilidad", p.menu_accent.color()).changed();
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
                        if icons::small_button(ui, Icon::FolderOpen, "Elegir…", p.menu_accent.color()).clicked() {
                            if let Some(chosen) = rfd::FileDialog::new().pick_folder() {
                                *dir = chosen;
                                dirty = true;
                            }
                        }
                        if icons::small_button(ui, Icon::FolderOpen, "Abrir", p.menu_accent.color()).clicked() {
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
                        if icons::small_button(ui, Icon::Close, "Quitar", p.menu_accent.color()).clicked() { remove_root = Some(i); }
                    });
                }
                if let Some(i) = remove_root {
                    self.cfg.library_roots.remove(i);
                    dirty = true;
                }
                if icons::button(ui, Icon::Folder, "Añadir carpeta de juegos", p.menu_accent.color()).clicked() {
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
                    "Romaslator lanza el núcleo real con -c <ini> -g <juego> y controla la pantalla completa; el núcleo se detecta automáticamente o mediante ROMASLATOR_CORE."
                ).small().color(p.muted_text.color()));
                ui.horizontal_wrapped(|ui| {
                    ui.label(format!("Ruta configurada: {}", self.cfg.core_executable.as_ref().map(|p| p.display().to_string()).unwrap_or_else(|| "automática".into())));
                    if icons::small_button(ui, Icon::Chip, "Elegir núcleo…", p.menu_accent.color()).clicked() {
                        if let Some(file) = rfd::FileDialog::new()
                            .add_filter("Núcleo", &["exe"])
                            .pick_file()
                        {
                            self.cfg.core_executable = Some(file);
                            dirty = true;
                        }
                    }
                    if self.cfg.core_executable.is_some() && icons::small_button(ui, Icon::Refresh, "Automática", p.menu_accent.color()).clicked() {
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
                            if icons::button(ui, Icon::Save, format!("Guardar {slot}"), p.menu_accent.color()).clicked() {
                                match session.save_state(slot, &self.cfg) {
                                    Ok(_) => self.status_message = format!("Estado guardado en ranura {slot}"),
                                    Err(e) => self.status_message = e,
                                }
                            }
                            if icons::small_button(ui, Icon::Restore, format!("Cargar {slot}"), p.menu_accent.color()).clicked() {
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
        if dirty || audio_dirty {
            self.mark_dirty();
        }
        if audio_dirty {
            self.apply_live_audio();
        }
    }
}
