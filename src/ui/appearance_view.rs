//! Colour palette editor for the game-selection menu and full wallpaper controls.

use crate::icons::{self, Icon};
use super::RomaslatorApp;
use crate::config::UiCustomization;
use crate::theme::{rgb_field, Palette, Rgb};
use crate::wallpaper::{WallpaperAdjust, WallpaperConfig, WallpaperFit, WallpaperKind};
use eframe::egui;

impl RomaslatorApp {
    pub fn draw_appearance(&mut self, ui: &mut egui::Ui) {
        let p = self.active_palette().clone();
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Colores y fondos").size(22.0).color(p.glow.color()).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if icons::button(ui, Icon::Restore, "Restaurar pino mate", p.menu_accent.color()).clicked() {
                    self.cfg.theme.palette = Palette::default_pine();
                    self.cfg.theme.preset = "Pino Mate".into();
                    self.cfg.theme.wallpaper = WallpaperConfig::default();
                    self.wallpaper_engine.invalidate();
                    self.apply_theme(ui.ctx());
                    self.mark_dirty();
                    self.status_message = "Tema pino mate restaurado".into();
                }
                if icons::button(ui, Icon::Save, "Guardar ahora", p.menu_accent.color()).clicked() {
                    self.save_now();
                    self.status_message = "Apariencia guardada".into();
                }
            });
        });

        let mut pal = self.cfg.theme.palette.clone();
        let mut wp = self.cfg.theme.wallpaper.clone();
        let mut preset = self.cfg.theme.preset.clone();
        let mut radius = self.cfg.theme.card_radius;
        let mut header_glow = self.cfg.theme.show_header_glow;
        let mut dim_cards = self.cfg.theme.dim_inactive_cards;
        let mut changed = false;

        ui.columns(2, |cols| {
            changed |= Self::draw_palette_editor_static(&mut cols[0], &p, &mut pal, &mut preset, &mut radius, &mut header_glow, &mut dim_cards);
            changed |= Self::draw_wallpaper_controls_static(&mut cols[1], &p, &mut wp);
        });

        ui.add_space(10.0);
        let mut cust = self.cfg.customization.clone();
        changed |= Self::draw_banner_and_bar_static(ui, &p, &mut cust, &mut wp);

        if changed {
            self.cfg.theme.palette = pal;
            self.cfg.theme.wallpaper = wp;
            self.cfg.theme.preset = preset;
            self.cfg.theme.card_radius = radius;
            self.cfg.theme.show_header_glow = header_glow;
            self.cfg.theme.dim_inactive_cards = dim_cards;
            self.wallpaper_engine.invalidate();
            self.apply_theme(ui.ctx());
            self.mark_dirty();
        }
        self.cfg.customization = cust;
        self.wallpaper_engine.banner_config = self.cfg.customization.banners.clone();
        self.mark_dirty();
    }

    fn draw_banner_and_bar_static(
        ui: &mut egui::Ui,
        p: &Palette,
        cust: &mut UiCustomization,
        wp: &mut WallpaperConfig,
    ) -> bool {
        let mut changed = false;
        RomaslatorApp::header_card_static(ui, p, "Banners de juegos y barra de emulación",
            "Faja negro mate con transición difuminada y barra superior sobre el juego.");
        let b = &mut cust.banners;
        icons::checkbox(ui, Icon::Game, &mut b.enabled, "Mostrar banners de juegos instalados", p.menu_accent.color());
        ui.add(egui::Slider::new(&mut b.interval_seconds, 1.5..=30.0).text("Segundos por banner"));
        ui.add(egui::Slider::new(&mut b.crossfade_seconds, 0.2..=5.0).text("Difuminado de transición (s)"));
        icons::checkbox(ui, Icon::Library, &mut b.show_in_library, "Mostrar banner del juego sobre la biblioteca", p.menu_accent.color());
        cust.artwork.show_library_banner = b.show_in_library;
        ui.add(egui::Slider::new(&mut b.banner_height, 140.0..=480.0).text("Altura del hueco (px)"));
        cust.artwork.banner_height = b.banner_height;
        ui.add(egui::Slider::new(&mut b.inset, 0.0..=100.0).text("Margen del hueco en el fondo"));
        ui.add(egui::Slider::new(&mut b.blur, 0.0..=20.0).text("Desenfoque del banner"));
        ui.add(egui::Slider::new(&mut b.dim, 0.0..=0.7).text("Atenuado del banner"));
        icons::checkbox(ui, Icon::Palette, &mut b.show_in_any_wallpaper, "Abrir el hueco sobre cualquier fondo", p.menu_accent.color());
        ui.horizontal(|ui| {
            if icons::button(ui, Icon::Palette, "Abrir hueco de banners en el fondo", p.menu_accent.color()).clicked() {
                wp.kind = WallpaperKind::Banners;
                changed = true;
            }
            ui.label(egui::RichText::new("El fondo sigue visible alrededor").small().color(p.muted_text.color()));
        });
        ui.separator();
        RomaslatorApp::section_title_static(ui, p, "Barra superior sobre el juego");
        icons::checkbox(ui, Icon::Display, &mut cust.show_game_bar, "Mostrar barra de emulación (F11 / Volver al menú)", p.menu_accent.color());
        ui.add(egui::Slider::new(&mut cust.bar_height, 30.0..=64.0).text("Altura de la barra (px)"));
        ui.label(egui::RichText::new("F11 alterna pantalla completa · Ctrl+F11 oculta la barra · Esc vuelve al menú con la biblioteca cargada.")
            .small().color(p.muted_text.color()));
        changed
    }

    fn draw_palette_editor_static(
        ui: &mut egui::Ui,
        p: &Palette,
        pal: &mut Palette,
        preset: &mut String,
        radius: &mut f32,
        header_glow: &mut bool,
        dim_cards: &mut bool,
    ) -> bool {
        let mut changed = false;
        RomaslatorApp::header_card_static(ui, p, "Paleta del menú de selección", "Tonos verdes boscosos y naturaleza; editable al completo.");
        ui.horizontal_wrapped(|ui| {
            for candidate in Palette::presets() {
                let selected = *preset == candidate.name;
                if icons::selectable_label(ui, Icon::Palette, selected, &candidate.name, p.menu_accent.color(), p.glow.color()).clicked() {
                    *preset = candidate.name.clone();
                    *pal = candidate;
                    changed = true;
                }
            }
        });
        ui.separator();
        RomaslatorApp::section_title_static(ui, p, "Colores individuales del menú");
        changed |= rgb_field(ui, "Fondo de ventana   ", &mut pal.window_bg);
        changed |= rgb_field(ui, "Fondo de paneles   ", &mut pal.panel_bg);
        changed |= rgb_field(ui, "Tarjetas de juego  ", &mut pal.card_bg);
        changed |= rgb_field(ui, "Acento del menú    ", &mut pal.menu_accent);
        changed |= rgb_field(ui, "Botones            ", &mut pal.button_bg);
        changed |= rgb_field(ui, "Selección activa   ", &mut pal.selected_bg);
        changed |= rgb_field(ui, "Texto principal    ", &mut pal.text);
        changed |= rgb_field(ui, "Texto secundario   ", &mut pal.muted_text);
        changed |= rgb_field(ui, "Bordes             ", &mut pal.border);
        changed |= rgb_field(ui, "Resplandor         ", &mut pal.glow);
        ui.separator();
        changed |= ui.add(egui::Slider::new(radius, 0.0..=24.0).text("Redondeo de tarjetas")).changed();
        changed |= icons::checkbox(ui, Icon::Contrast, header_glow, "Resplandor en cabeceras", p.menu_accent.color()).changed();
        changed |= icons::checkbox(ui, Icon::Contrast, dim_cards, "Atenuar tarjetas inactivas", p.menu_accent.color()).changed();
        let mut rgb = [pal.menu_accent.0, pal.menu_accent.1, pal.menu_accent.2];
        if ui.color_edit_button_srgb(&mut rgb).changed() {
            pal.menu_accent = Rgb(rgb[0], rgb[1], rgb[2]);
            changed = true;
        }
        ui.label(egui::RichText::new("Los cambios se aplican al instante").small().color(p.muted_text.color()));
        changed
    }

    fn draw_wallpaper_controls_static(ui: &mut egui::Ui, p: &Palette, wp: &mut WallpaperConfig) -> bool {
        let mut changed = false;
        RomaslatorApp::header_card_static(ui, p, "Fondo de pantalla", "Pino mate uniforme, bosque procedural, imagen, GIF animado o HTML/CSS.");

        changed |= egui::ComboBox::from_label("Tipo de fondo")
            .selected_text(wp.kind.label())
            .show_ui(ui, |ui| {
                let mut c = false;
                for kind in [WallpaperKind::Pine, WallpaperKind::Forest, WallpaperKind::Image, WallpaperKind::Gif, WallpaperKind::Html, WallpaperKind::Banners, WallpaperKind::None] {
                    c |= icons::selectable_value(ui, Icon::Palette, &mut wp.kind, kind, kind.label(), p.menu_accent.color(), p.glow.color()).changed();
                }
                c
            })
            .inner
            .unwrap_or(false);

        if matches!(wp.kind, WallpaperKind::Image | WallpaperKind::Gif | WallpaperKind::Html) {
            ui.horizontal(|ui| {
                let label = wp.path.as_ref()
                    .map(|p| p.file_name().unwrap_or_default().to_string_lossy().to_string())
                    .unwrap_or_else(|| "Ningún archivo seleccionado".into());
                ui.label(egui::RichText::new(label).small().color(p.muted_text.color()));
                if icons::button(ui, Icon::FolderOpen, "Elegir archivo…", p.menu_accent.color()).clicked() {
                    let mut dialog = rfd::FileDialog::new();
                    match wp.kind {
                        WallpaperKind::Image => {
                            dialog = dialog.add_filter("Imágenes", &["png", "jpg", "jpeg", "webp", "bmp"]);
                        }
                        WallpaperKind::Gif => {
                            dialog = dialog.add_filter("GIF animado", &["gif"]);
                        }
                        WallpaperKind::Html => {
                            dialog = dialog.add_filter("HTML / CSS", &["html", "htm"]);
                        }
                        _ => {}
                    }
                    if let Some(path) = dialog.pick_file() {
                        wp.path = Some(path);
                        changed = true;
                    }
                }
            });
            if wp.kind == WallpaperKind::Html {
                let examples = [
                    ("Bosque de día", "wallpaper_forest.html"),
                    ("Noche de pinares", "wallpaper_night.html"),
                    ("Negro mate", "wallpaper_matte.html"),
                    ("Musgo y roble", "wallpaper_moss.html"),
                ];
                let current = wp.path.as_ref().and_then(|p| p.file_name())
                    .and_then(|n| n.to_str()).unwrap_or("");
                let mut chosen = examples.iter().find(|(_, f)| *f == current).map(|(n, _)| *n).unwrap_or("Bosque de día");
                if egui::ComboBox::from_label("Fondo HTML predeterminado")
                    .selected_text(chosen)
                    .show_ui(ui, |ui| {
                        let mut c = false;
                        for &(name, _) in &examples {
                            c |= icons::selectable_value(ui, Icon::Palette, &mut chosen, name, name, p.menu_accent.color(), p.glow.color()).changed();
                        }
                        c
                    })
                    .inner
                    .unwrap_or(false)
                {
                    if let Some((_, file)) = examples.iter().find(|(n, _)| *n == chosen) {
                        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets").join(file);
                        if path.is_file() {
                            wp.path = Some(path);
                            changed = true;
                        }
                    }
                }
            }
        }

        ui.separator();
        RomaslatorApp::section_title_static(ui, p, "Ajustes del fondo");
        let a: &mut WallpaperAdjust = &mut wp.adjust;
        changed |= ui.add(egui::Slider::new(&mut a.opacity, 0.05..=1.0).text("Opacidad")).changed();
        changed |= ui.add(egui::Slider::new(&mut a.blur, 0.0..=16.0).text("Desenfoque (px)")).changed();
        changed |= ui.add(egui::Slider::new(&mut a.brightness, 0.3..=2.0).text("Brillo")).changed();
        changed |= ui.add(egui::Slider::new(&mut a.zoom, 0.5..=3.0).text("Zoom")).changed();
        changed |= ui.add(egui::Slider::new(&mut a.offset_x, -0.5..=0.5).text("Desplazamiento X")).changed();
        changed |= ui.add(egui::Slider::new(&mut a.offset_y, -0.5..=0.5).text("Desplazamiento Y")).changed();
        changed |= ui.add(egui::Slider::new(&mut a.parallax, 0.0..=2.0).text("Paralaje con el ratón")).changed();
        changed |= ui.add(egui::Slider::new(&mut a.animation_speed, 0.1..=4.0).text("Velocidad de animación")).changed();
        changed |= ui.add(egui::Slider::new(&mut a.tint_strength, 0.0..=1.0).text("Intensidad del tinte")).changed();
        let mut tint_rgb = [a.tint.0, a.tint.1, a.tint.2];
        if ui.color_edit_button_srgb(&mut tint_rgb).changed() {
            a.tint = Rgb(tint_rgb[0], tint_rgb[1], tint_rgb[2]);
            changed = true;
        }
        changed |= egui::ComboBox::from_label("Ajuste")
            .selected_text(a.fit.label())
            .show_ui(ui, |ui| {
                let mut c = false;
                for fit in [WallpaperFit::Cover, WallpaperFit::Contain, WallpaperFit::Stretch, WallpaperFit::Tile] {
                    c |= icons::selectable_value(ui, Icon::Palette, &mut a.fit, fit, fit.label(), p.menu_accent.color(), p.glow.color()).changed();
                }
                c
            })
            .inner
            .unwrap_or(false);
        if wp.kind == WallpaperKind::Forest {
            changed |= icons::checkbox(ui, Icon::Palette, &mut a.animate_forest, "Bosque animado (luz y luciérnagas)", p.menu_accent.color()).changed();
        }
        if icons::button(ui, Icon::Palette, "Restablecer ajustes del fondo", p.menu_accent.color()).clicked() {
            wp.adjust = WallpaperAdjust::default();
            changed = true;
        }
        changed
    }
}
