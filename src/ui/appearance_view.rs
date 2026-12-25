//! Colour palette editor for the game-selection menu and full wallpaper controls.

use crate::icons::{self, Icon};
use super::RomaslatorApp;
use crate::config::UiCustomization;
use crate::theme::{rgb_field, Palette, Rgb, WallpaperChoice};
use crate::wallpaper::{to_color_image, WallpaperAdjust, WallpaperConfig, WallpaperFit, WallpaperKind};
use eframe::egui;
use std::path::PathBuf;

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

        ui.add_space(2.0);
        let chosen = self.draw_wallpaper_gallery(ui, &p);
        ui.add_space(10.0);

        ui.columns(2, |cols| {
            changed |= Self::draw_palette_editor_static(&mut cols[0], &p, &mut pal, &mut preset, &mut radius, &mut header_glow, &mut dim_cards);
            changed |= Self::draw_wallpaper_controls_static(&mut cols[1], &p, &mut wp, &mut pal, &mut preset);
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
        // Apply the selected wallpaper last: the panel snapshots above are
        // older than the click and would otherwise revert the chosen theme.
        if let Some(i) = chosen {
            let choices = WallpaperChoice::all(&self.user_wallpapers);
            if let Some(choice) = choices.get(i) {
                self.apply_wallpaper_choice(choice);
            }
        }
        self.cfg.customization = cust;
        self.wallpaper_engine.banner_config = self.cfg.customization.banners.clone();
        self.mark_dirty();
    }

    fn apply_wallpaper_choice(&mut self, choice: &WallpaperChoice) {
        let path = choice.path.clone();
        if !path.is_file() {
            self.status_message = format!("Fondo no encontrado: {}", path.display());
            return;
        }
        self.cfg.theme.wallpaper.kind = WallpaperKind::Image;
        self.cfg.theme.wallpaper.path = Some(path);
        self.cfg.theme.wallpaper.adjust = WallpaperAdjust {
            opacity: 0.88,
            blur: 1.0,
            brightness: 0.72,
            ..WallpaperAdjust::default()
        };
        self.cfg.theme.palette = choice.palette.clone();
        self.cfg.theme.preset = choice.name.clone();
        self.wallpaper_engine.invalidate();
        self.apply_theme(&self.ctx);
        self.mark_dirty();
        self.status_message = format!("Tema aplicado: {}", choice.name);
    }

    fn import_wallpapers(&mut self, sources: Vec<PathBuf>) {
        let dir = WallpaperChoice::user_dir();
        if std::fs::create_dir_all(&dir).is_err() {
            self.status_message = "No se pudo crear la carpeta de fondos".into();
            return;
        }
        let mut first: Option<PathBuf> = None;
        let mut added = 0usize;
        for src in sources {
            let ext = src.extension().and_then(|s| s.to_str()).unwrap_or("png").to_ascii_lowercase();
            let stem = src.file_stem().and_then(|s| s.to_str()).unwrap_or("fondo");
            let safe: String = stem
                .chars()
                .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
                .collect();
            let safe = if safe.is_empty() { "fondo".to_owned() } else { safe };
            let mut dest = dir.join(format!("{safe}.{ext}"));
            let mut n = 1usize;
            while dest.exists() {
                dest = dir.join(format!("{safe}_{n}.{ext}"));
                n += 1;
            }
            if std::fs::copy(&src, &dest).is_ok() {
                added += 1;
                if first.is_none() {
                    first = Some(dest);
                }
            }
        }
        self.user_wallpapers = WallpaperChoice::load_user();
        if let Some(path) = first {
            if let Some(choice) = self.user_wallpapers.iter().find(|c| c.path == path).cloned() {
                self.apply_wallpaper_choice(&choice);
            }
        }
        self.status_message = format!("{added} fondos añadidos a la galería");
    }

    fn draw_wallpaper_gallery(&mut self, ui: &mut egui::Ui, p: &Palette) -> Option<usize> {
        let ctx = ui.ctx().clone();
        let choices = WallpaperChoice::all(&self.user_wallpapers);
        let mut chosen: Option<usize> = None;
        let mut imported: Vec<PathBuf> = Vec::new();
        let mut step: Option<f32> = None;
        RomaslatorApp::header_card_static(
            ui,
            p,
            "Fondos de pantalla · temas a juego",
            "Desliza para recorrerlos, haz clic para aplicarlos o añade tus propias imágenes.",
        );
        ui.horizontal(|ui| {
            if icons::icon_only_button(ui, Icon::ArrowLeft, "Fondos anteriores", p.menu_accent.color(), 26.0).clicked() {
                step = Some(-320.0);
            }
            if icons::icon_only_button(ui, Icon::ArrowRight, "Fondos siguientes", p.menu_accent.color(), 26.0).clicked() {
                step = Some(320.0);
            }
            if icons::button(ui, Icon::Add, "Añadir fondos…", p.menu_accent.color()).clicked() {
                if let Some(paths) = rfd::FileDialog::new()
                    .add_filter("Imágenes", &["png", "jpg", "jpeg", "webp", "bmp", "gif"])
                    .pick_files()
                {
                    imported = paths;
                }
            }
            if icons::button(ui, Icon::FolderOpen, "Carpeta de fondos", p.menu_accent.color()).clicked() {
                let dir = WallpaperChoice::user_dir();
                let _ = std::fs::create_dir_all(&dir);
                let _ = super::library_view::open_in_explorer(&dir);
            }
        });

        let mut offset = self.wallpaper_strip_scroll;
        if let Some(delta) = step {
            offset = (offset + delta).max(0.0);
            self.wallpaper_strip_scroll = offset;
        }
        let out = egui::ScrollArea::horizontal()
            .id_salt("romaslator_wallpaper_strip")
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
            .horizontal_scroll_offset(offset)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
                ui.horizontal(|ui| {
                    for (i, choice) in choices.iter().enumerate() {
                        let path = &choice.path;
                        let active = self.cfg.theme.wallpaper.path.as_deref() == Some(path.as_path())
                            && self.cfg.theme.preset == choice.name;
                        let key = path.to_string_lossy().to_string();
                        if !self.preset_thumbnails.contains_key(&key) && path.is_file() {
                            if let Ok(img) = image::open(path) {
                                let thumb = image::imageops::resize(
                                    &img.to_rgba8(),
                                    136,
                                    70,
                                    image::imageops::FilterType::Lanczos3,
                                );
                                let handle = ctx.load_texture(
                                    format!("romaslator_wallpaper_{key}"),
                                    to_color_image(&thumb),
                                    egui::TextureOptions::LINEAR,
                                );
                                self.preset_thumbnails.insert(key.clone(), handle);
                            }
                        }
                        let fill = if active { p.selected_bg.color() } else { p.card_bg.color() };
                        let stroke = if active {
                            egui::Stroke::new(2.0, p.glow.color())
                        } else {
                            egui::Stroke::new(1.0, p.border.color())
                        };
                        egui::Frame::default()
                            .fill(fill)
                            .stroke(stroke)
                            .corner_radius(egui::CornerRadius::same(10))
                            .inner_margin(egui::Margin::same(6))
                            .show(ui, |ui| {
                                ui.set_width(136.0);
                                let (rect, thumb_resp) = ui.allocate_exact_size(egui::vec2(136.0, 70.0), egui::Sense::click());
                                if let Some(handle) = self.preset_thumbnails.get(&key) {
                                    ui.painter().image(
                                        handle.id(),
                                        rect,
                                        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                                        egui::Color32::WHITE,
                                    );
                                }
                                ui.add_space(4.0);
                                let name_color = if active { p.glow.color() } else { p.text.color() };
                                let name_resp = ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(&choice.name).size(11.5).strong().color(name_color),
                                    )
                                    .sense(egui::Sense::click())
                                    .truncate(),
                                );
                                ui.add_space(4.0);
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 4.0;
                                    for swatch in [
                                        choice.palette.menu_accent,
                                        choice.palette.button_bg,
                                        choice.palette.selected_bg,
                                        choice.palette.glow,
                                    ] {
                                        let (r, _) = ui.allocate_exact_size(egui::vec2(18.0, 8.0), egui::Sense::hover());
                                        ui.painter().rect_filled(r, egui::CornerRadius::same(2), swatch.color());
                                    }
                                });
                                if thumb_resp.clicked() || name_resp.clicked() {
                                    chosen = Some(i);
                                }
                            });
                    }
                });
            });
        self.wallpaper_strip_scroll = out.state.clamped_offset().x;
        let max_offset = (out.content_size.x - out.inner_rect.width()).max(0.0);
        if max_offset > 1.0 {
            let mut pos = self.wallpaper_strip_scroll;
            if ui.add(egui::Slider::new(&mut pos, 0.0..=max_offset).text("Deslizar fondos").show_value(false)).changed() {
                self.wallpaper_strip_scroll = pos;
            }
        }
        if !imported.is_empty() {
            self.import_wallpapers(imported);
        }
        chosen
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
        b.blur = 0.0;
        icons::checkbox(ui, Icon::Game, &mut b.enabled, "Mostrar banners de juegos instalados", p.menu_accent.color());
        ui.add(egui::Slider::new(&mut b.interval_seconds, 1.5..=30.0).text("Segundos por banner"));
        ui.add(egui::Slider::new(&mut b.crossfade_seconds, 0.2..=5.0).text("Difuminado de transición (s)"));
        icons::checkbox(ui, Icon::Library, &mut b.show_in_library, "Mostrar banner del juego sobre la biblioteca", p.menu_accent.color());
        cust.artwork.show_library_banner = b.show_in_library;
        ui.add(egui::Slider::new(&mut b.banner_height, 140.0..=480.0).text("Altura del hueco (px)"));
        cust.artwork.banner_height = b.banner_height;
        ui.add(egui::Slider::new(&mut b.inset, 0.0..=100.0).text("Margen del hueco en el fondo"));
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

    fn draw_wallpaper_controls_static(
        ui: &mut egui::Ui,
        p: &Palette,
        wp: &mut WallpaperConfig,
        pal: &mut Palette,
        preset: &mut String,
    ) -> bool {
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
                        if wp.kind == WallpaperKind::Image {
                            if let Some(derived) = Palette::from_image(&path) {
                                *preset = derived.name.clone();
                                *pal = derived;
                            }
                        }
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

        if wp.kind == WallpaperKind::Image {
            if let Some(path) = wp.path.as_deref().filter(|p| p.is_file()) {
                if icons::button(ui, Icon::Palette, "Derivar paleta de este fondo", p.menu_accent.color()).clicked() {
                    if let Some(derived) = Palette::from_image(path) {
                        *preset = derived.name.clone();
                        *pal = derived;
                        changed = true;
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
