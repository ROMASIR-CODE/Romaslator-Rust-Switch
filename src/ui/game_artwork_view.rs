//! Per-game artwork dialog: local icon / banner editing and online catalog lookup.
//!
//! Mirrors the native Game Artwork workflow: icon preview, custom upload, restore
//! default icon, banner height and visibility, Grid / Hero / Banner / Icon tabs,
//! game-id or title search through a personal key or the shared read-only proxy,
//! thumbnail gallery and one-click apply.

use crate::icons::{self, Icon};
use super::RomaslatorApp;
use crate::artwork::{self, ArtworkCategory, ArtworkItem, ArtworkRequest, ArtworkReply};
use crate::config::{AppConfig, ArtworkConfig};
use crate::library::{find_cover_for_title, Library};
use crate::theme::Palette;
use crate::wallpaper::WallpaperEngine;
use eframe::egui;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum OnlineSource {
    #[default]
    Proxy,
    PersonalKey,
    Iidb,
}

impl OnlineSource {
    fn label(self) -> &'static str {
        match self {
            Self::Proxy => "Catálogo compartido (sin clave)",
            Self::PersonalKey => "Clave personal",
            Self::Iidb => "Galería iiDB",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ArtworkTarget {
    pub title_id: String,
    pub title: String,
}

#[derive(Default)]
pub struct ArtworkDialogState {
    pub open: bool,
    pub target: Option<ArtworkTarget>,
    pub source: OnlineSource,
    pub query: String,
    pub manual_game_id: String,
    pub category: ArtworkCategory,
    pub games: Vec<ArtworkItem>,
    pub items: Vec<ArtworkItem>,
    pub thumbs: HashMap<String, egui::TextureHandle>,
    pub message: String,
    pub last_thumb_request: Option<String>,
}

impl ArtworkDialogState {
    pub fn open_for(&mut self, target: ArtworkTarget) {
        self.open = true;
        self.target = Some(target);
        self.query.clear();
        self.games.clear();
        self.items.clear();
        self.message.clear();
        self.last_thumb_request = None;
    }

    pub fn close(&mut self) {
        self.open = false;
        self.target = None;
    }
}

impl RomaslatorApp {
    pub fn open_game_artwork(&mut self, idx: usize) {
        let Some(game) = self.library.games.get(idx) else { return };
        self.selected_game = Some(idx);
        let target = ArtworkTarget {
            title_id: game.title_id.clone(),
            title: game.title.clone(),
        };
        if let Some(id) = artwork::chosen_game_id(&target.title_id) {
            self.artwork_state.manual_game_id = id.to_string();
        }
        self.artwork_state.open_for(target);
    }

    pub fn poll_artwork_worker(&mut self) {
        let mut replies = Vec::new();
        while let Some(reply) = self.artwork_worker.poll() {
            replies.push(reply);
        }
        for reply in replies {
            self.handle_artwork_reply(reply);
        }
    }

    fn handle_artwork_reply(&mut self, reply: ArtworkReply) {
        let ctx = self.ctx.clone();
        match reply {
            ArtworkReply::Games(games, msg) => {
                self.artwork_state.games = games;
                self.artwork_state.message = msg;
                if let Some(first) = self.artwork_state.games.first() {
                    self.artwork_state.manual_game_id = first.id.to_string();
                }
                ctx.request_repaint();
            }
            ArtworkReply::Items(cat, items, msg) => {
                if cat == self.artwork_state.category {
                    self.artwork_state.items = items;
                    self.artwork_state.last_thumb_request = None;
                }
                self.artwork_state.message = msg;
                ctx.request_repaint();
            }
            ArtworkReply::Thumb(key, bytes) => {
                if let Some(img) = artwork::decode_thumb(&bytes) {
                    self.artwork_state.thumbs.insert(
                        key.clone(),
                        ctx.load_texture(&key, img, egui::TextureOptions::LINEAR),
                    );
                }
                if self.artwork_state.last_thumb_request.as_deref() == Some(key.as_str()) {
                    self.artwork_state.last_thumb_request = None;
                }
                ctx.request_repaint();
            }
            ArtworkReply::Applied { title_id, category, path, message } => {
                if category == ArtworkCategory::Grid || category == ArtworkCategory::Icon {
                    if let Some(g) = self.library.games.iter_mut().find(|g| g.title_id == title_id) {
                        g.cover_path = find_cover_for_title(&title_id, &g.title);
                    }
                } else {
                    let _ = path;
                }
                self.cover_cache.retain(|k, _| !k.starts_with(&format!("{title_id}:")));
                self.wallpaper_engine.banners.rescan();
                self.selected_banner_for = None;
                self.artwork_state.message = message.clone();
                self.status_message = format!("{title_id}: {message}");
                self.mark_dirty();
                let _ = self.library.save();
                self.save_now();
                ctx.request_repaint();
            }
            ArtworkReply::Error(msg) => {
                self.artwork_state.message = msg;
                self.artwork_state.last_thumb_request = None;
                ctx.request_repaint();
            }
        }
    }

    fn request_thumbs(&mut self) {
        if self.artwork_worker.is_busy() || self.artwork_state.last_thumb_request.is_some() {
            return;
        }
        let mut next: Option<String> = None;
        for item in self.artwork_state.items.iter().take(24) {
            let key = if item.thumb.is_empty() { item.url.clone() } else { item.thumb.clone() };
            if key.is_empty() || self.artwork_state.thumbs.contains_key(&key) {
                continue;
            }
            next = Some(key);
            break;
        }
        if next.is_none() {
            for game in self.artwork_state.games.iter().take(24) {
                if !game.thumb.is_empty() && !self.artwork_state.thumbs.contains_key(&game.thumb) {
                    next = Some(game.thumb.clone());
                    break;
                }
            }
        }
        if let Some(key) = next {
            self.artwork_state.last_thumb_request = Some(key.clone());
            let _ = self.artwork_worker.submit(ArtworkRequest::Thumb {
                key: key.clone(),
                url: key,
            });
        }
    }

    pub fn draw_game_artwork_modal(&mut self, ctx: &egui::Context) {
        let Some(target) = self.artwork_state.target.clone() else {
            self.artwork_state.open = false;
            return;
        };
        let p = self.active_palette().clone();
        let mut close = false;
        let mut picked_upload: Option<(bool, PathBuf)> = None;
        let mut submit: Option<ArtworkRequest> = None;

        egui::Window::new(format!("Arte del juego · {}", target.title))
            .order(egui::Order::Foreground)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(980.0, 660.0))
            .min_size(egui::vec2(640.0, 440.0))
            .frame(
                egui::Frame::default()
                    .fill(p.window_bg.alpha(250))
                    .stroke(egui::Stroke::new(1.0, p.border.alpha(230)))
                    .corner_radius(egui::CornerRadius::same(12))
                    .inner_margin(egui::Margin::symmetric(16, 12)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Arte del juego").size(20.0).color(p.glow.color()).strong());
                    ui.label(egui::RichText::new(format!("[{}]", target.title_id)).color(p.muted_text.color()));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if icons::button(ui, Icon::Close, "Cerrar", p.menu_accent.color()).clicked() {
                            close = true;
                        }
                    });
                });
                ui.separator();
                ui.columns(2, |cols| {
                    let (left, right) = cols.split_at_mut(1);
                    let left = &mut left[0];
                    let right = &mut right[0];
                    draw_artwork_local_pane(
                        left,
                        &p,
                        &target,
                        &mut self.cfg,
                        &mut self.library,
                        &mut self.wallpaper_engine,
                        &mut self.cover_cache,
                        &mut self.artwork_state,
                        &mut self.needs_save,
                        &mut close,
                        &mut picked_upload,
                    );
                    draw_artwork_online_pane(
                        right,
                        &p,
                        &mut self.cfg,
                        &mut self.artwork_state,
                        &mut self.needs_save,
                        &mut submit,
                    );
                });
                ui.add_space(6.0);
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(&self.artwork_state.message).small().color(p.menu_accent.color()));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if self.artwork_worker.is_busy() {
                            ui.spinner();
                            ui.label(egui::RichText::new("Cargando").small().color(p.muted_text.color()));
                        }
                    });
                });
            });

        if close {
            self.artwork_state.close();
        }
        if let Some((is_icon, path)) = picked_upload {
            let res = if is_icon {
                artwork::import_local_icon(&target.title_id, &path)
            } else {
                artwork::import_local_banner(&target.title_id, &path)
            };
            match res {
                Ok(dest) => {
                    if is_icon {
                        if let Some(g) = self.library.games.iter_mut().find(|g| g.title_id == target.title_id) {
                            g.cover_path = Some(dest);
                        }
                        self.cover_cache.retain(|k, _| !k.starts_with(&format!("{}:", target.title_id)));
                        self.artwork_state.message = "Icono personalizado aplicado".into();
                    } else {
                        self.wallpaper_engine.banners.rescan();
                self.selected_banner_for = None;
                        self.artwork_state.message = "Banner personalizado aplicado al hueco del fondo".into();
                    }
                    self.status_message = self.artwork_state.message.clone();
                    self.mark_dirty();
                    let _ = self.library.save();
                    self.save_now();
                }
                Err(e) => self.artwork_state.message = e,
            }
        }
        if let Some(req) = submit {
            if self.artwork_worker.is_busy() {
                self.artwork_state.message = "Hay una petición en curso…".into();
            } else {
                self.artwork_state.message = "Consultando…".into();
                if self.artwork_worker.submit(req) {
                    self.ctx.request_repaint_after(std::time::Duration::from_millis(60));
                }
            }
        }
        self.request_thumbs();
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_artwork_local_pane(
    ui: &mut egui::Ui,
    p: &Palette,
    target: &ArtworkTarget,
    cfg: &mut AppConfig,
    library: &mut Library,
    wallpaper: &mut WallpaperEngine,
    cover_cache: &mut HashMap<String, egui::TextureHandle>,
    state: &mut ArtworkDialogState,
    dirty: &mut bool,
    close: &mut bool,
    picked_upload: &mut Option<(bool, PathBuf)>,
) {
    let cid = &target.title_id;
    ui.label(egui::RichText::new("Arte local y hueco del banner").size(15.0).color(p.menu_accent.color()).strong());
    ui.separator();

    let icon = artwork::custom_icon_path(cid).or_else(|| find_cover_for_title(cid, &target.title));
    let banner = artwork::custom_banner_path(cid).or_else(|| {
        library.games.iter().find(|g| g.title_id == *cid).and_then(|g| {
            g.banner_path()
        })
    });

    ui.horizontal(|ui| {
        draw_local_preview(ui, icon.as_deref(), egui::vec2(92.0, 138.0), "Sin icono");
        ui.vertical(|ui| {
            ui.label(egui::RichText::new("Icono vertical del juego").strong());
            ui.label(egui::RichText::new("Se guarda como JPEG 512x512 en artwork/custom/<ID>").small().color(p.muted_text.color()));
            if icons::button(ui, Icon::Palette, "Subir icono…", p.menu_accent.color()).clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Imagen", &["png", "jpg", "jpeg", "webp", "bmp"])
                    .pick_file()
                {
                    *picked_upload = Some((true, path));
                }
            }
            if artwork::custom_icon_path(cid).is_some() && icons::button(ui, Icon::Palette, "Quitar icono personalizado", p.menu_accent.color()).clicked() {
                artwork::remove_local_icon(cid);
                if let Some(g) = library.games.iter_mut().find(|g| g.title_id == *cid) {
                    g.cover_path = find_cover_for_title(cid, &target.title);
                }
                cover_cache.retain(|k, _| !k.starts_with(&format!("{cid}:")));
                state.message = "Icono propio del juego restaurado".into();
                let _ = library.save();
                *dirty = true;
            }
        });
    });
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        draw_local_preview(ui, banner.as_deref(), egui::vec2(210.0, 84.0), "Sin banner");
        ui.vertical(|ui| {
            ui.label(egui::RichText::new("Banner del fondo").strong());
            ui.label(egui::RichText::new("Imagen ancha con transición difuminada").small().color(p.muted_text.color()));
            if icons::button(ui, Icon::Display, "Subir banner…", p.menu_accent.color()).clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Imagen", &["png", "jpg", "jpeg", "webp", "bmp"])
                    .pick_file()
                {
                    *picked_upload = Some((false, path));
                }
            }
            if artwork::custom_banner_path(cid).is_some() && icons::button(ui, Icon::Display, "Quitar banner personalizado", p.menu_accent.color()).clicked() {
                artwork::remove_local_banner(cid);
                wallpaper.banners.rescan();
                state.message = "Banner personalizado eliminado".into();
            }
        });
    });

    ui.separator();
    let b = &mut cfg.customization.banners;
    let art = &mut cfg.customization.artwork;
    if icons::checkbox(ui, Icon::Display, &mut art.show_library_banner, "Mostrar banner del juego", p.menu_accent.color()).changed() {
        b.show_in_library = art.show_library_banner;
        *dirty = true;
    }
    b.show_in_library = art.show_library_banner;
    if ui.add(egui::Slider::new(&mut art.banner_height, 140.0..=480.0).text("Altura del hueco (px)")).changed() {
        b.banner_height = art.banner_height;
        *dirty = true;
    }
    b.banner_height = art.banner_height;
    if ui.add(egui::Slider::new(&mut b.inset, 0.0..=100.0).text("Margen del hueco")).changed() {
        *dirty = true;
    }
    if ui.add(egui::Slider::new(&mut b.crossfade_seconds, 0.2..=5.0).text("Transición difuminada (s)")).changed() {
        *dirty = true;
    }
    if ui.add(egui::Slider::new(&mut b.interval_seconds, 1.5..=30.0).text("Segundos por banner")).changed() {
        *dirty = true;
    }
    if icons::checkbox(ui, Icon::Display, &mut b.enabled, "Rotación de banners activa", p.menu_accent.color()).changed() {
        *dirty = true;
    }
    if icons::checkbox(ui, Icon::Palette, &mut b.show_in_any_wallpaper, "Abrir el hueco sobre cualquier fondo", p.menu_accent.color()).changed() {
        *dirty = true;
    }
    if icons::button(ui, Icon::Palette, "Abrir hueco de banners en el fondo", p.menu_accent.color()).clicked() {
        b.enabled = true;
        b.show_in_library = true;
        art.show_library_banner = true;
        cfg.theme.wallpaper.kind = crate::wallpaper::WallpaperKind::Banners;
        *dirty = true;
        *close = true;
    }
}

fn draw_artwork_online_pane(
    ui: &mut egui::Ui,
    p: &Palette,
    cfg: &mut AppConfig,
    state: &mut ArtworkDialogState,
    dirty: &mut bool,
    submit: &mut Option<ArtworkRequest>,
) {
    ui.label(egui::RichText::new("Buscar arte en línea").size(15.0).color(p.menu_accent.color()).strong());
    ui.separator();
    egui::ComboBox::from_label("Origen")
        .selected_text(state.source.label())
        .show_ui(ui, |ui| {
            for s in [OnlineSource::Proxy, OnlineSource::PersonalKey, OnlineSource::Iidb] {
                icons::selectable_value(ui, Icon::Palette, &mut state.source, s, s.label(), p.menu_accent.color(), p.glow.color());
            }
        });

    let art: &mut ArtworkConfig = &mut cfg.customization.artwork;
    match state.source {
        OnlineSource::PersonalKey => {
            ui.label(egui::RichText::new("Clave de catálogo personal").small().color(p.muted_text.color()));
            if ui.text_edit_singleline(&mut art.sgdb_api_key).changed() {
                *dirty = true;
            }
        }
        OnlineSource::Iidb => {
            ui.label(egui::RichText::new("Clave de galería iiDB").small().color(p.muted_text.color()));
            if ui.text_edit_singleline(&mut art.iidb_api_key).changed() {
                *dirty = true;
            }
        }
        OnlineSource::Proxy => {
            ui.label(egui::RichText::new("Proxy de solo lectura sin clave personal").small().color(p.muted_text.color()));
            if ui.text_edit_singleline(&mut art.sgdb_proxy).changed() {
                *dirty = true;
            }
        }
    }

    ui.horizontal(|ui| {
        let response = ui.text_edit_singleline(&mut state.query);
        if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            if let Some(req) = search_request(state, art) {
                *submit = Some(req);
            }
        }
        if icons::button(ui, Icon::Search, "Buscar", p.menu_accent.color()).clicked() {
            if let Some(req) = search_request(state, art) {
                *submit = Some(req);
            }
        }
    });

    ui.horizontal(|ui| {
        ui.label("ID de juego:");
        ui.text_edit_singleline(&mut state.manual_game_id);
        if icons::button(ui, Icon::Restore, "Cargar galería", p.menu_accent.color()).clicked() {
            if let Some(req) = category_request(state, art) {
                *submit = Some(req);
            }
        }
    });

    ui.horizontal_wrapped(|ui| {
        for cat in [
            ArtworkCategory::Grid,
            ArtworkCategory::Hero,
            ArtworkCategory::Banner,
            ArtworkCategory::Icon,
        ] {
            if icons::selectable_label(ui, Icon::Palette, state.category == cat, cat.label(), p.menu_accent.color(), p.glow.color()).clicked() {
                state.category = cat;
                state.items.clear();
                if let Some(req) = category_request(state, art) {
                    *submit = Some(req);
                }
            }
        }
    });

    ui.separator();
    if !state.games.is_empty() {
        ui.label(egui::RichText::new("Juegos encontrados").small().color(p.muted_text.color()));
        let mut picked_game: Option<u64> = None;
        egui::ScrollArea::vertical().max_height(110.0).show(ui, |ui| {
            for game in state.games.iter().take(40) {
                ui.horizontal(|ui| {
                    draw_thumb(ui, &state.thumbs, &game.thumb, egui::vec2(34.0, 34.0));
                    if icons::button(ui, Icon::Palette, format!("{} · #{}", game.name, game.id), p.menu_accent.color()).clicked() {
                        picked_game = Some(game.id);
                    }
                });
            }
        });
        if let Some(id) = picked_game {
            state.manual_game_id = id.to_string();
            if let Some(req) = category_request(state, art) {
                *submit = Some(req);
            }
        }
        ui.separator();
    }

    let target_id = state.target.as_ref().map(|t| t.title_id.clone()).unwrap_or_default();
    let cat = state.category;
    let thumbs = &state.thumbs;
    let items = &state.items;
    egui::ScrollArea::vertical().max_height(ui.available_height().max(140.0)).show(ui, |ui| {
        if items.is_empty() {
            ui.label(egui::RichText::new("Busca un juego o introduce su ID para ver la galería de arte.").small().color(p.muted_text.color()));
            return;
        }
        let cell = 128.0;
        let cols = ((ui.available_width() / cell).floor().max(1.0)) as usize;
        for chunk in items.iter().take(48).collect::<Vec<_>>().chunks(cols) {
            ui.horizontal(|ui| {
                for item in chunk {
                    ui.vertical(|ui| {
                        let key = if item.thumb.is_empty() { &item.url } else { &item.thumb };
                        draw_thumb(ui, thumbs, key, egui::vec2(cell - 12.0, 82.0));
                        ui.label(egui::RichText::new(truncate_art(&item.name, 18)).small());
                        if icons::small_button(ui, Icon::Palette, "Usar", p.menu_accent.color()).clicked() {
                            *submit = Some(ArtworkRequest::Download {
                                title_id: target_id.clone(),
                                category: cat,
                                url: item.url.clone(),
                            });
                        }
                    });
                }
            });
        }
    });
}

fn search_request(state: &ArtworkDialogState, art: &ArtworkConfig) -> Option<ArtworkRequest> {
    let q = state.query.trim();
    if q.is_empty() {
        return None;
    }
    Some(match state.source {
        OnlineSource::Proxy | OnlineSource::PersonalKey => ArtworkRequest::SearchGames {
            query: q.to_owned(),
            api_key: art.sgdb_api_key.clone(),
            proxy: art.sgdb_proxy.clone(),
        },
        OnlineSource::Iidb => ArtworkRequest::IidbSearch {
            query: q.to_owned(),
            api_key: art.iidb_api_key.clone(),
        },
    })
}

fn category_request(state: &ArtworkDialogState, art: &ArtworkConfig) -> Option<ArtworkRequest> {
    let id = state.manual_game_id.trim();
    if id.is_empty() {
        return None;
    }
    match state.source {
        OnlineSource::Iidb => Some(ArtworkRequest::IidbGallery {
            parent_id: id.to_owned(),
            category: state.category,
            api_key: art.iidb_api_key.clone(),
        }),
        OnlineSource::Proxy | OnlineSource::PersonalKey => {
            let num = id.parse::<u64>().ok()?;
            Some(ArtworkRequest::FetchCategory {
                game_id: num,
                category: state.category,
                api_key: art.sgdb_api_key.clone(),
                proxy: art.sgdb_proxy.clone(),
            })
        }
    }
}

fn draw_local_preview(ui: &mut egui::Ui, path: Option<&std::path::Path>, size: egui::Vec2, empty: &str) {
    let rect = ui.allocate_space(size).1;
    let p = ui.style().visuals.clone();
    ui.painter().rect_filled(rect, egui::CornerRadius::same(6), p.faint_bg_color);
    if let Some(path) = path {
        if let Ok(bytes) = std::fs::read(path) {
            if let Ok(img) = image::load_from_memory(&bytes) {
                let img = img.to_rgba8();
                let (w, h) = img.dimensions();
                let tex = ui.ctx().load_texture(
                    format!("artpreview:{}", path.display()),
                    egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], img.as_raw()),
                    egui::TextureOptions::LINEAR,
                );
                let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
                ui.painter().image(tex.id(), rect, uv, egui::Color32::WHITE);
                return;
            }
        }
    }
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        empty,
        egui::FontId::proportional(10.0),
        p.weak_text_color(),
    );
}

fn draw_thumb(
    ui: &mut egui::Ui,
    thumbs: &HashMap<String, egui::TextureHandle>,
    key: &str,
    size: egui::Vec2,
) {
    let rect = ui.allocate_space(size).1;
    let p = ui.style().visuals.clone();
    ui.painter().rect_filled(rect, egui::CornerRadius::same(4), p.faint_bg_color);
    if let Some(tex) = thumbs.get(key) {
        let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
        ui.painter().image(tex.id(), rect, uv, egui::Color32::WHITE);
    }
}

fn truncate_art(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_owned()
    } else {
        format!("{}…", s.chars().take(max.saturating_sub(1)).collect::<String>())
    }
}
