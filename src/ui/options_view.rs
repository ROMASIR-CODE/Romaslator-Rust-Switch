//! Complete option catalogue view: every key exposed by the emulation core,
//! grouped by INI section, searchable, with typed widgets and vector icons.

use super::RomaslatorApp;
use crate::config::SystemConfig;
use crate::icons::{self, Icon};
use crate::options::{self, OptionKind, OptionSpec};
use eframe::egui;
use std::collections::HashMap;

impl RomaslatorApp {
    pub fn draw_options(&mut self, ui: &mut egui::Ui) {
        let p = self.active_palette().clone();
        let accent = p.menu_accent.color();
        let muted = p.muted_text.color();
        let groups = options::catalog();

        ui.horizontal(|ui| {
            icons::icon(ui, Icon::Settings, 22.0, accent);
            ui.add_space(4.0);
            ui.label(egui::RichText::new("Opciones del emulador").size(22.0).color(p.glow.color()).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if icons::icon_button(ui, Icon::Restore, "Restablecer cambios", accent).clicked() {
                    self.cfg.core_options.clear();
                    self.cfg.sync_core_options();
                    self.mark_dirty();
                    self.status_message = "Opciones restauradas al perfil importado".into();
                }
                if icons::icon_button(ui, Icon::Save, "Guardar ahora", accent).clicked() {
                    self.cfg.sync_core_options();
                    self.save_now();
                    self.status_message = "Opciones guardadas".into();
                }
            });
        });
        ui.add_space(6.0);

        let mut effective = options::read_effective(&crate::core_bridge::base_config_lines());
        for (k, v) in &self.cfg.core_options {
            effective.insert(k.clone(), v.clone());
        }
        // SystemConfig is the single source of truth for the core's audio keys.
        let owned: Vec<(String, String)> = effective
            .keys()
            .filter_map(|id| {
                let (section, key) = id.split_once('/')?;
                let value = self.cfg.system.owned_option_value(section, key)?;
                Some((id.clone(), value))
            })
            .collect();
        for (id, value) in owned {
            effective.insert(id, value);
        }

        ui.horizontal(|ui| {
            icons::icon(ui, Icon::Search, 15.0, accent);
            let resp = ui.add(
                egui::TextEdit::singleline(&mut self.options_search)
                    .hint_text("Buscar opción, clave o sección…")
                    .desired_width(320.0),
            );
            if resp.changed() {
                self.options_section = 0;
                self.options_player = 0;
            }
            if icons::icon_only_button(ui, Icon::Clear, "Limpiar búsqueda", accent, 24.0).clicked() {
                self.options_search.clear();
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(egui::RichText::new("Los cambios se aplican al lanzar el juego").small().color(muted));
            });
        });
        ui.add_space(6.0);

        let query = self.options_search.trim().to_lowercase();
        if !query.is_empty() {
            let mut matches: Vec<OptionSpec> = Vec::new();
            for g in &groups {
                for o in &g.options {
                    if o.label.to_lowercase().contains(&query)
                        || o.key.to_lowercase().contains(&query)
                        || o.desc.to_lowercase().contains(&query)
                        || g.name.to_lowercase().contains(&query)
                    {
                        matches.push(o.clone());
                    }
                }
            }
            for player in 0..10 {
                for o in options::player_options(player) {
                    if o.label.to_lowercase().contains(&query) || o.key.to_lowercase().contains(&query) {
                        matches.push(o);
                    }
                }
            }
            let p = self.active_palette().clone();
            icons::card_frame(p.panel_bg.color(), p.border.color(), 225).show(ui, |ui| {
                icons::card_header(ui, Icon::Search, &format!("Resultados ({})", matches.len()), "", accent, muted);
                egui::ScrollArea::vertical().id_salt("romaslator_opt_search").max_height(620.0).show(ui, |ui| {
                    for spec in &matches {
                        self.draw_option_row(ui, spec, &effective, &p);
                        ui.separator();
                    }
                });
            });
            return;
        }

        // Section rail + option list.
        ui.horizontal(|ui| {
            let rail_w = 175.0;
            ui.allocate_ui_with_layout(
                egui::Vec2::new(rail_w, 560.0),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    icons::card_frame(p.panel_bg.color(), p.border.color(), 220).show(ui, |ui| {
                        egui::ScrollArea::vertical().id_salt("romaslator_opt_rail").auto_shrink([false, false]).show(ui, |ui| {
                            for (i, g) in groups.iter().enumerate() {
                                let sel = self.options_section == i;
                                let label = format!("{}  {}", g.name, if g.applies_to_core { "" } else { "·" });
                                let avail = ui.available_width();
                                if icons::pill_button(ui, g.icon, &label, if sel { p.glow.color() } else { p.menu_accent.color() }, 30.0)
                                    .on_hover_text(if g.applies_to_core { "Sección del núcleo" } else { "Interfaz (gestionada por Romaslator)" })
                                    .clicked()
                                {
                                    self.options_section = i;
                                }
                                let _ = avail;
                            }
                            ui.add_space(6.0);
                            let sel_players = self.options_section == groups.len();
                            if icons::pill_button(ui, Icon::Controller, "Jugadores (0..9)", if sel_players { p.glow.color() } else { p.menu_accent.color() }, 30.0).clicked() {
                                self.options_section = groups.len();
                            }
                        });
                    });
                },
            );
            ui.add_space(8.0);
            ui.vertical(|ui| {
                ui.set_min_width(ui.available_width());
                icons::card_frame(p.panel_bg.color(), p.border.color(), 225).show(ui, |ui| {
                    if self.options_section < groups.len() {
                        let g = &groups[self.options_section];
                        icons::card_header(
                            ui,
                            g.icon,
                            g.name,
                            &format!("[{}] · {} opciones{}", g.section, g.options.len(), if g.applies_to_core { "" } else { " · solo vista" }),
                            accent,
                            muted,
                        );
                        if !g.applies_to_core {
                            ui.label(egui::RichText::new(
                                "Estas claves pertenecen a la interfaz y no se envían al núcleo. Romaslator controla la pantalla completa y la ventana directamente."
                            ).small().color(muted));
                            ui.separator();
                        }
                        egui::ScrollArea::vertical()
                            .id_salt(format!("romaslator_opt_sec_{}", self.options_section))
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                let opts: Vec<OptionSpec> = g.options.clone();
                                for spec in &opts {
                                    self.draw_option_row(ui, spec, &effective, &p);
                                    ui.separator();
                                }
                            });
                    } else {
                        icons::card_header(ui, Icon::Controller, "Perfiles de jugadores", "10 jugadores · controles y asignaciones", accent, muted);
                        ui.horizontal_wrapped(|ui| {
                            for player in 0..10 {
                                let sel = self.options_player == player;
                                if icons::icon_button(ui, Icon::Controller, &format!("P{}", player + 1), if sel { p.glow.color() } else { p.menu_accent.color() }).clicked() {
                                    self.options_player = player;
                                }
                            }
                        });
                        ui.separator();
                        egui::ScrollArea::vertical()
                            .id_salt(format!("romaslator_opt_player_{}", self.options_player))
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                for spec in options::player_options(self.options_player) {
                                    self.draw_option_row(ui, &spec, &effective, &p);
                                    ui.separator();
                                }
                            });
                    }
                });
            });
        });
    }

    fn draw_option_row(
        &mut self,
        ui: &mut egui::Ui,
        spec: &OptionSpec,
        effective: &HashMap<String, String>,
        p: &crate::theme::Palette,
    ) {
        let id = options::opt_key(spec.section, &spec.key);
        let raw = effective.get(&id).cloned().unwrap_or_default();
        let is_override = self.cfg.core_options.contains_key(&id);
        let accent = p.menu_accent.color();
        let muted = p.muted_text.color();

        ui.vertical(|ui| {
            icons::option_row(ui, spec.icon, &spec.label, accent, |ui| {
                let changed = self.draw_option_widget(ui, spec, &id, &raw, p);
                if changed {
                    self.mark_dirty();
                }
                if is_override {
                    ui.add_space(4.0);
                    if icons::icon_only_button(ui, Icon::Restore, "Restablecer valor importado", muted, 20.0).clicked() {
                        self.cfg.core_options.remove(&id);
                        self.mark_dirty();
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.add_space(20.0);
                ui.label(egui::RichText::new(spec.desc).small().color(muted));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new(format!("{} / {}", spec.section, spec.key)).small().color(muted));
                });
            });
        });
    }

    /// Returns true when the user modified the stored value.
    fn draw_option_widget(
        &mut self,
        ui: &mut egui::Ui,
        spec: &OptionSpec,
        id: &str,
        raw: &str,
        p: &crate::theme::Palette,
    ) -> bool {
        let accent = p.menu_accent.color();
        let salt = egui::IdSalt::new(("opt", id));
        let mut next: Option<String> = None;

        match spec.kind {
            OptionKind::Bool => {
                let mut on = raw.eq_ignore_ascii_case("true") || raw == "1";
                let label = if on { "Activado" } else { "Desactivado" };
                if icons::icon_button(ui, if on { Icon::Check } else { Icon::Close }, label, if on { accent } else { p.muted_text.color() }).clicked() {
                    on = !on;
                    next = Some(on.to_string());
                }
            }
            OptionKind::Enum { labels, canonical } => {
                let current = options::display_value(spec.kind, raw);
                egui::ComboBox::from_id_salt(salt)
                    .selected_text(current)
                    .width(190.0)
                    .show_ui(ui, |ui| {
                        for (i, label) in labels.iter().enumerate() {
                            let value = canonical.get(i).copied().unwrap_or_else(|| label.to_owned());
                            let selected = options::normalise_enum(canonical, raw)
                                == options::normalise_enum(canonical, &i.to_string());
                            if icons::selectable_label(ui, Icon::Settings, selected, *label, p.menu_accent.color(), p.glow.color()).clicked() {
                                next = Some(if canonical.is_empty() { i.to_string() } else { value.to_owned() });
                            }
                        }
                    });
            }
            OptionKind::Int { min, max, step } => {
                let mut v = raw.parse::<i64>().unwrap_or(min);
                let resp = ui.add_sized([150.0, 24.0], egui::DragValue::new(&mut v).range(min..=max).speed(step as f64));
                if resp.changed() {
                    next = Some(v.to_string());
                }
            }
            OptionKind::Float { min, max, step } => {
                let mut v = raw.parse::<f32>().unwrap_or(min);
                let resp = ui.add_sized([150.0, 24.0], egui::DragValue::new(&mut v).range(min..=max).speed(step));
                if resp.changed() {
                    next = Some(format!("{v:.3}").trim_end_matches('0').trim_end_matches('.').to_owned());
                }
            }
            OptionKind::Text => {
                let mut v = raw.to_owned();
                let resp = ui.add_sized([230.0, 24.0], egui::TextEdit::singleline(&mut v));
                if resp.changed() {
                    next = Some(v);
                }
            }
        }

        if let Some(value) = next {
            if SystemConfig::owns_core_key(spec.section, &spec.key) {
                self.cfg.system.apply_owned_option(spec.section, &spec.key, &value);
                self.apply_live_audio();
            } else {
                self.cfg.core_options.insert(id.to_owned(), value);
            }
            true
        } else {
            false
        }
    }
}
