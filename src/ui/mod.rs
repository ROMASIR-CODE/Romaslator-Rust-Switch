//! Native egui interface for Romaslator. Each view lives in its own module and
//! operates on the shared `RomaslatorApp` state.

pub mod advanced_graphics;
pub mod appearance_view;
pub mod import_view;
pub mod library_view;
pub mod amiibo_view;
pub mod logs_view;
pub mod menu_bar;
pub mod mod_store_view;
pub mod options_view;
pub mod system_view;

use crate::config::AppConfig;
use crate::emulation::{CliArgs, CompatibilityStatus, EmulationSession, LogLine, SessionState};
use crate::import::{DetectedProfile, ImportMode, ImportState};
use crate::library::Library;
use crate::mod_store::ModStore;
use crate::theme::{Palette, Rgb};
use crate::wallpaper::WallpaperEngine;
use eframe::egui;
use std::collections::HashMap;
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppTab {
    Library,
    Options,
    Amiibo,
    AdvancedGraphics,
    Appearance,
    ModStore,
    System,
    Import,
    Logs,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LibraryFilter {
    All,
    Favorites,
    Recent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LibraryView {
    Grid,
    List,
}

impl LibraryFilter {
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "Todos los juegos",
            Self::Favorites => "Favoritos",
            Self::Recent => "Recientes",
        }
    }
}

pub const OPTION_TABS: [AppTab; 8] = [
    AppTab::Options,
    AppTab::Amiibo,
    AppTab::AdvancedGraphics,
    AppTab::Appearance,
    AppTab::ModStore,
    AppTab::System,
    AppTab::Import,
    AppTab::Logs,
];

impl AppTab {
    pub fn label(self) -> &'static str {
        match self {
            Self::Library => "Biblioteca",
            Self::Options => "Opciones del emulador",
            Self::Amiibo => "Amiibo",
            Self::AdvancedGraphics => "Gráficos avanzados",
            Self::Appearance => "Colores y fondos",
            Self::ModStore => "Mod Store",
            Self::System => "Sistema y controles",
            Self::Import => "Importar perfil",
            Self::Logs => "Registros y sesión",
        }
    }

    pub fn option_index(self) -> Option<usize> {
        OPTION_TABS.iter().position(|t| *t == self)
    }
}

pub struct RomaslatorApp {
    pub cfg: AppConfig,
    pub library: Library,
    pub mod_store: ModStore,
    pub wallpaper_engine: WallpaperEngine,
    pub session: Option<EmulationSession>,
    pub tab: AppTab,
    pub search: String,
    pub selected_game: Option<usize>,
    pub status_message: String,
    pub show_import_wizard: bool,
    pub detected_profiles: Vec<DetectedProfile>,
    pub selected_profile: Option<usize>,
    pub import_mode: ImportMode,
    pub import_state: ImportState,
    pub mod_filter: String,
    pub mod_category_all: bool,
    pub log_filter: String,
    pub show_report_editor: bool,
    pub report_status: CompatibilityStatus,
    pub report_notes: String,
    pub last_config_save: Option<std::time::Instant>,
    pub needs_save: bool,
    pub frame_watch: std::time::Instant,
    pub wallpaper_dt: f32,
    pub library_filter: LibraryFilter,
    pub library_view: LibraryView,
    pub cover_scale: f32,
    pub last_autosave: Option<std::time::Instant>,
    pub show_toolbar: bool,
    pub show_statusbar: bool,
    pub active_root: Option<std::path::PathBuf>,
    pub cover_cache: HashMap<String, egui::TextureHandle>,
    pub cli_args: CliArgs,
    pub options_search: String,
    pub options_section: usize,
    pub options_player: usize,
    pub amiibo_selected: Option<String>,
    pub window_hidden_for_game: bool,
    pub ctx: egui::Context,
}

impl RomaslatorApp {
    pub fn new(cc: &eframe::CreationContext<'_>, config_path: Option<std::path::PathBuf>) -> Self {
        if let Some(path) = config_path {
            crate::config::set_config_override(path);
        }
        let mut cfg = AppConfig::load();
        cfg.sync_core_options();
        cfg.ensure_directories();
        let adopted = crate::import::auto_adopt_lichii(&mut cfg);
        cfg.theme.palette.apply(&cc.egui_ctx);

        let mut library = Library::load();
        let scanned = library.scan_roots(&cfg.library_roots);
        let _ = library.save();
        let mod_store = ModStore::new(cfg.paths.mods_dir.clone());
        let import_state = ImportState::load();
        let detected_profiles = crate::import::detect_profiles(None);
        let show_import_wizard = import_state.interrupted.is_some()
            || (detected_profiles.is_empty() == false && cfg.mod_store.installed.is_empty()
                && !crate::config::config_dir().join("import_dismissed").exists());

        let mut app = Self {
            cfg,
            library,
            mod_store,
            wallpaper_engine: WallpaperEngine::new(),
            session: None,
            tab: AppTab::Library,
            search: String::new(),
            selected_game: None,
            status_message: match adopted {
                Some(ref rec) => format!(
                    "Perfil importado · {} archivos · {} juegos indexados",
                    rec.copied_files, scanned
                ),
                None => format!("Romaslator listo · {scanned} juegos indexados"),
            },
            show_import_wizard,
            detected_profiles,
            selected_profile: None,
            import_mode: ImportMode::KeepOldData,
            import_state,
            mod_filter: String::new(),
            mod_category_all: true,
            log_filter: String::new(),
            show_report_editor: false,
            report_status: CompatibilityStatus::Playable,
            report_notes: String::new(),
            last_config_save: None,
            needs_save: adopted.is_some(),
            frame_watch: std::time::Instant::now(),
            wallpaper_dt: 0.0,
            library_filter: LibraryFilter::All,
            library_view: LibraryView::Grid,
            cover_scale: 1.0,
            last_autosave: None,
            show_toolbar: true,
            show_statusbar: true,
            active_root: None,
            cover_cache: HashMap::new(),
            cli_args: CliArgs::parse(),
            options_search: String::new(),
            options_section: 0,
            options_player: 0,
            amiibo_selected: None,
            window_hidden_for_game: false,
            ctx: cc.egui_ctx.clone(),
        };
        app.push_log(LogLine::info("Romaslator inicializado"));
        if let Some(rec) = adopted {
            app.push_log(LogLine::info(format!(
                "Perfil {} adoptado desde {} ({} archivos)",
                rec.profile_name, rec.source.display(), rec.copied_files
            )));
        }
        app
    }

    pub fn push_log(&mut self, line: LogLine) {
        if let Some(session) = self.session.as_mut() {
            session.log(line);
        } else {
            // Bootstrap log stored in the status line until a session exists.
            self.status_message = line.format();
        }
    }

    pub fn mark_dirty(&mut self) {
        self.needs_save = true;
    }

    pub fn save_now(&mut self) {
        if let Err(e) = self.cfg.save() {
            self.status_message = format!("Error al guardar configuración: {e}");
        } else {
            self.last_config_save = Some(std::time::Instant::now());
            self.needs_save = false;
        }
        let _ = self.library.save();
        let _ = self.mod_store.save();
    }

    pub fn active_palette(&self) -> &Palette {
        &self.cfg.theme.palette
    }

    pub fn apply_theme(&self, ctx: &egui::Context) {
        self.cfg.theme.palette.apply(ctx);
    }

    pub fn tint_color(&self, c: egui::Color32, alpha: u8) -> egui::Color32 {
        let p = self.active_palette();
        let _ = c;
        p.menu_accent.alpha(alpha)
    }

    pub fn rgb_from_color(c: egui::Color32) -> Rgb {
        Rgb(c.r(), c.g(), c.b())
    }

    pub fn filtered_games(&self) -> Vec<usize> {
        let q = self.search.trim().to_lowercase();
        let mut ids: Vec<usize> = self
            .library
            .games
            .iter()
            .enumerate()
            .filter(|(_, g)| {
                let matches_query = q.is_empty()
                    || g.title.to_lowercase().contains(&q)
                    || g.title_id.to_lowercase().contains(&q);
                let matches_root = self.active_root.as_ref().is_none_or(|root| g.path.starts_with(root));
                let matches_filter = match self.library_filter {
                    LibraryFilter::All => true,
                    LibraryFilter::Favorites => g.favorite,
                    LibraryFilter::Recent => g.last_played.is_some(),
                };
                matches_query && matches_root && matches_filter
            })
            .map(|(i, _)| i)
            .collect();
        if self.library_filter == LibraryFilter::Recent {
            ids.sort_by(|a, b| {
                self.library.games[*b]
                    .last_played
                    .cmp(&self.library.games[*a].last_played)
            });
        }
        ids
    }

    pub fn launch_selected(&mut self) {
        let Some(idx) = self.selected_game else {
            self.status_message = "Selecciona un juego de la biblioteca antes de lanzar".into();
            return;
        };
        let Some(game) = self.library.games.get(idx).cloned() else { return };
        let mods = self.mod_store.effective_paths(&game.title_id);
        let mut session = EmulationSession::start(game, &self.cfg, mods, &self.cli_args);
        if self.cfg.system.auto_load_saves {
            let _ = session.load_state(0, &self.cfg);
        }
        let title = session.game.title.clone();
        if let Some(entry) = self.library.games.get_mut(idx) {
            entry.last_played = Some(chrono::Utc::now());
        }
        let _ = self.library.save();
        self.status_message = format!("Lanzado en pantalla completa: {title}");
        let hide = session.settings.hide_window_on_launch && session.state == SessionState::Running;
        self.session = Some(session);
        if hide {
            self.ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
            self.window_hidden_for_game = true;
        }
    }

    /// Restore the Romaslator window as soon as the game process exits.
    fn sync_game_window(&mut self) {
        let running = self.session.as_ref().is_some_and(EmulationSession::core_running);
        if !running && self.window_hidden_for_game {
            self.ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
            self.ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            self.window_hidden_for_game = false;
        }
    }

    pub fn stop_session(&mut self) {
        if let Some(s) = self.session.as_mut() {
            s.stop();
            self.status_message = "Sesión detenida".into();
        }
        self.sync_game_window();
    }

    pub fn header_card(&self, ui: &mut egui::Ui, title: &str, subtitle: &str) {
        Self::header_card_static(ui, &self.active_palette().clone(), title, subtitle);
    }

    pub fn header_card_static(ui: &mut egui::Ui, p: &crate::theme::Palette, title: &str, subtitle: &str) {
        egui::Frame::default()
            .fill(p.panel_bg.alpha(215))
            .stroke(egui::Stroke::new(1.0, p.border.alpha(180)))
            .corner_radius(egui::CornerRadius::same(10))
            .inner_margin(egui::Margin::symmetric(14, 10))
            .show(ui, |ui| {
                ui.label(egui::RichText::new(title).size(18.0).color(p.glow.color()).strong());
                if !subtitle.is_empty() {
                    ui.label(egui::RichText::new(subtitle).size(12.0).color(p.muted_text.color()));
                }
            });
    }

    pub fn section_title(&self, ui: &mut egui::Ui, title: &str) {
        Self::section_title_static(ui, &self.active_palette().clone(), title);
    }

    pub fn section_title_static(ui: &mut egui::Ui, p: &crate::theme::Palette, title: &str) {
        ui.label(egui::RichText::new(title).size(15.0).color(p.menu_accent.color()).strong());
        ui.separator();
    }

    /// Exit the current modal or options section, one level at a time.
    pub fn go_back(&mut self) {
        if self.show_report_editor {
            self.show_report_editor = false;
            return;
        }
        if self.show_import_wizard {
            self.show_import_wizard = false;
            return;
        }
        if self.tab != AppTab::Library {
            self.tab = AppTab::Library;
        }
    }

    /// Cycle the available options sections with wrapping arrows.
    pub fn cycle_option(&mut self, delta: isize) {
        let Some(idx) = self.tab.option_index() else { return };
        let n = OPTION_TABS.len() as isize;
        let next = (idx as isize + delta).rem_euclid(n) as usize;
        self.tab = OPTION_TABS[next];
        self.status_message = format!("Sección: {}", self.tab.label());
    }

    /// Shared arrow strip shown above every options view.
    pub fn draw_options_nav(&mut self, ui: &mut egui::Ui) {
        if self.tab == AppTab::Library {
            return;
        }
        let p = self.active_palette().clone();
        let idx = self.tab.option_index().unwrap_or(0);
        egui::Frame::default()
            .fill(p.panel_bg.alpha(232))
            .stroke(egui::Stroke::new(1.0, p.border.alpha(190)))
            .corner_radius(egui::CornerRadius::same(8))
            .inner_margin(egui::Margin::symmetric(10, 6))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if crate::icons::icon_only_button(ui, crate::icons::Icon::ArrowLeft, "Sección anterior (Alt+Izquierda)", p.menu_accent.color(), 26.0).clicked() {
                        self.cycle_option(-1);
                    }
                    if crate::icons::icon_only_button(ui, crate::icons::Icon::ArrowRight, "Sección siguiente (Alt+Derecha)", p.menu_accent.color(), 26.0).clicked() {
                        self.cycle_option(1);
                    }
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new(format!(
                            "{}  ·  {}/{}",
                            self.tab.label(),
                            idx + 1,
                            OPTION_TABS.len()
                        ))
                        .color(p.menu_accent.color())
                        .strong(),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if crate::icons::icon_button(ui, crate::icons::Icon::Back, "Salir a la biblioteca", p.menu_accent.color()).on_hover_text("Salir de opciones (Esc)").clicked() {
                            self.go_back();
                        }
                        ui.label(egui::RichText::new("Esc = volver · Alt+Izq/Der = cambiar sección").small().color(p.muted_text.color()));
                    });
                });
            });
        ui.add_space(8.0);
    }
}

impl eframe::App for RomaslatorApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let dt = self.frame_watch.elapsed().as_secs_f32().clamp(0.001, 0.25);
        self.frame_watch = std::time::Instant::now();
        self.wallpaper_dt = dt;

        // Tick the session's generic frame-skip engine with real frame timing.
        let raw_dt_ms = dt * 1000.0;
        if let Some(session) = self.session.as_mut() {
            session.poll_core();
            if session.state == crate::emulation::SessionState::Running {
                session.tick(raw_dt_ms);
                ctx.request_repaint_after(Duration::from_millis(16));
            }
        }
        if self.window_hidden_for_game {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
        self.sync_game_window();
        if self.cfg.theme.wallpaper.kind == crate::wallpaper::WallpaperKind::Gif {
            ctx.request_repaint_after(Duration::from_millis(66));
        } else if self.cfg.theme.wallpaper.kind == crate::wallpaper::WallpaperKind::Forest
            && self.cfg.theme.wallpaper.adjust.animate_forest
        {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
        if self.needs_save && self.last_config_save.map(|t| t.elapsed() > Duration::from_secs(2)).unwrap_or(false) {
            self.save_now();
        }
        if self.last_autosave.map(|t| t.elapsed() > Duration::from_secs(30)).unwrap_or(true) {
            self.last_autosave = Some(std::time::Instant::now());
            if let Some(session) = self.session.as_ref() {
                if session.state == SessionState::Running {
                    let mins = (session.started.elapsed().as_secs() / 60).max(1);
                    if let Some(entry) = self.library.games.iter_mut().find(|g| g.title_id == session.game.title_id) {
                        entry.playtime_minutes = entry.playtime_minutes.saturating_add(mins);
                        entry.last_played = Some(chrono::Utc::now());
                        let _ = self.library.save();
                    }
                }
            }
        }

        let (esc, prev, next) = ctx.input(|i| {
            (
                i.key_pressed(egui::Key::Escape),
                i.modifiers.alt && i.key_pressed(egui::Key::ArrowLeft),
                i.modifiers.alt && i.key_pressed(egui::Key::ArrowRight),
            )
        });
        if esc {
            self.go_back();
        }
        if prev {
            self.cycle_option(-1);
        }
        if next {
            self.cycle_option(1);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let dt = self.wallpaper_dt;
        self.apply_theme(&ctx);

        // Keep the wallpaper painted behind every panel.
        let screen = ctx.content_rect();
        let pointer = ctx.pointer_hover_pos().map(|p| (p - screen.center()) / screen.width().max(1.0));
        self.wallpaper_engine.paint(&ctx, screen, &self.cfg.theme.wallpaper, dt, pointer);

        self.draw_menu_bar(ui);

        egui::CentralPanel::no_frame().show(ui, |ui| {
            self.draw_sidebar(ui);
            self.draw_options_nav(ui);
            match self.tab {
                AppTab::Library => self.draw_library(ui),
                AppTab::Options => self.draw_options(ui),
                AppTab::Amiibo => self.draw_amiibo(ui),
                AppTab::AdvancedGraphics => self.draw_advanced_graphics(ui),
                AppTab::Appearance => self.draw_appearance(ui),
                AppTab::ModStore => self.draw_mod_store(ui),
                AppTab::System => self.draw_system(ui),
                AppTab::Import => self.draw_import(ui),
                AppTab::Logs => self.draw_logs(ui),
            }
        });

        self.draw_status_bar(ui);

        if self.show_import_wizard {
            self.draw_import_wizard(&ctx);
        }
        if self.show_report_editor {
            self.draw_report_editor(&ctx);
        }
    }
}
