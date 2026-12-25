//! Native egui interface for Romaslator. Each view lives in its own module and
//! operates on the shared `RomaslatorApp` state.

pub mod advanced_graphics;
pub mod appearance_view;
pub mod benchmark_view;
pub mod game_bar;
pub mod game_artwork_view;
pub mod import_view;
pub mod library_view;
pub mod amiibo_view;
pub mod logs_view;
pub mod menu_bar;
pub mod mod_store_view;
pub mod options_view;
pub mod system_dialogs;
pub mod system_view;

use crate::artwork::ArtworkWorker;
use crate::benchmark::BenchmarkComparison;
use crate::config::AppConfig;
use crate::core_bridge::{BootWatcher, F11Watcher, LAST_CORE_FPS};
use crate::emulation::{CliArgs, CompatibilityStatus, EmulationSession, LogLine, SessionState};
use crate::import::{DetectedProfile, ImportMode, ImportState};
use crate::library::Library;
use crate::mod_store::ModStore;
use crate::theme::{Palette, Rgb, WallpaperChoice};
use crate::wallpaper::WallpaperEngine;
use benchmark_view::BenchmarkJob;
use game_artwork_view::ArtworkDialogState;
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
    Benchmark,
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

pub const OPTION_TABS: [AppTab; 9] = [
    AppTab::Options,
    AppTab::Amiibo,
    AppTab::AdvancedGraphics,
    AppTab::Appearance,
    AppTab::ModStore,
    AppTab::System,
    AppTab::Import,
    AppTab::Logs,
    AppTab::Benchmark,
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
            Self::Benchmark => "Benchmark",
        }
    }

    pub fn option_index(self) -> Option<usize> {
        OPTION_TABS.iter().position(|t| *t == self)
    }
}

pub struct RomaslatorApp {
    pub cfg: AppConfig,
    pub display_palette: Palette,
    pub user_wallpapers: Vec<WallpaperChoice>,
    pub wallpaper_strip_scroll: f32,
    pub preset_thumbnails: HashMap<String, egui::TextureHandle>,
    pub library: Library,
    pub mod_store: ModStore,
    pub wallpaper_engine: WallpaperEngine,
    pub session: Option<EmulationSession>,
    pub tab: AppTab,
    pub search: String,
    pub selected_game: Option<usize>,
    pub selected_banner_for: Option<usize>,
    pub selected_banner_path: Option<std::path::PathBuf>,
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
    pub game_bar_mode: bool,
    pub bar_visible: bool,
    pub f11_watcher: Option<F11Watcher>,
    pub boot_watcher: Option<BootWatcher>,
    pub game_rect: Option<[f32; 4]>,
    pub menu_size: Option<egui::Vec2>,
    pub benchmark_job: Option<BenchmarkJob>,
    pub benchmark_last: Option<BenchmarkComparison>,
    pub benchmark_error: Option<String>,
    pub benchmark_duration: f32,
    pub artwork_worker: ArtworkWorker,
    pub artwork_state: ArtworkDialogState,
    pub audio_devices: Vec<String>,
    pub audio_apply_deadline: Option<std::time::Instant>,
    pub show_keys_dialog: bool,
    pub keys_dialog_status: Option<String>,
    pub show_updater_dialog: bool,
    pub update_status: String,
    pub update_available: Option<crate::updater::UpdateInfo>,
    pub update_busy: bool,
    pub update_rx: Option<std::sync::mpsc::Receiver<crate::updater::UpdateEvent>>,
    pub title_id_rx: Option<std::sync::mpsc::Receiver<(String, String, String)>>,
}

impl RomaslatorApp {
    pub fn new(cc: &eframe::CreationContext<'_>, config_path: Option<std::path::PathBuf>) -> Self {
        if let Some(path) = config_path {
            crate::config::set_config_override(path);
        }
        let cli_args = CliArgs::parse();
        // Direct `-g <game>` launches skip library-wide indexing and profile
        // discovery: they only need the requested title and the active config.
        let direct_launch = cli_args.game_path.is_some();
        let mut cfg = AppConfig::load();
        cfg.sync_core_options();
        cfg.ensure_directories();
        let migrated = crate::import::migrate_legacy_data_once();
        cfg.theme.palette.apply(&cc.egui_ctx);

        let mut library = Library::load();
        let scanned = if direct_launch { 0 } else { library.scan_roots(&cfg.library_roots) };
        if !direct_launch {
            let _ = library.save();
        }
        let mut wallpaper_engine = WallpaperEngine::new();
        wallpaper_engine.banner_config = cfg.customization.banners.clone();
        let mod_store = ModStore::new(cfg.paths.mods_dir.clone());
        let import_state = ImportState::load();
        let detected_profiles = if direct_launch { Vec::new() } else { crate::import::detect_profiles(None) };
        let show_import_wizard = import_state.interrupted.is_some()
            || (detected_profiles.is_empty() == false && cfg.mod_store.installed.is_empty()
                && !crate::config::config_dir().join("import_dismissed").exists());

        let display_palette = cfg.theme.palette.clone();
        let mut app = Self {
            cfg,
            display_palette,
            user_wallpapers: WallpaperChoice::load_user(),
            wallpaper_strip_scroll: 0.0,
            preset_thumbnails: HashMap::new(),
            library,
            mod_store,
            wallpaper_engine,
            session: None,
            tab: AppTab::Library,
            search: String::new(),
            selected_game: None,
            selected_banner_for: None,
            selected_banner_path: None,
            status_message: if migrated > 0 {
                format!("Guardados migrados ({migrated} archivos) · {scanned} juegos indexados")
            } else {
                format!("Romaslator listo · {scanned} juegos indexados")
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
            needs_save: false,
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
            cli_args,
            options_search: String::new(),
            options_section: 0,
            options_player: 0,
            amiibo_selected: None,
            window_hidden_for_game: false,
            ctx: cc.egui_ctx.clone(),
            game_bar_mode: false,
            bar_visible: true,
            f11_watcher: None,
            boot_watcher: None,
            game_rect: None,
            menu_size: None,
            benchmark_job: None,
            benchmark_last: None,
            benchmark_error: None,
            benchmark_duration: 6.0,
            artwork_worker: ArtworkWorker::new(),
            artwork_state: ArtworkDialogState::default(),
            audio_devices: crate::audio::output_devices(),
            audio_apply_deadline: None,
            show_keys_dialog: false,
            keys_dialog_status: None,
            show_updater_dialog: false,
            update_status: format!("Versión instalada: {}", env!("CARGO_PKG_VERSION")),
            update_available: None,
            update_busy: false,
            update_rx: None,
            title_id_rx: None,
        };
        if let Some(requested) = app.cli_args.game_path.as_deref() {
            let wanted = requested.to_string_lossy().replace('\\', "/").to_lowercase();
            if let Some(entry) = app.library.games.iter().find(|g| {
                g.path.to_string_lossy().replace('\\', "/").to_lowercase() == wanted
                    && !crate::artwork::is_title_id(&g.title_id)
            }) {
                app.title_id_rx = Some(crate::core_bridge::watch_logged_title_id(entry.title_id.clone()));
            }
        }
        app.push_log(LogLine::info("Romaslator inicializado"));
        if migrated > 0 {
            app.push_log(LogLine::info(format!("Datos anteriores migrados: {migrated} archivos")));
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

    /// Synchronise the owned audio keys into the live WASAPI session, the
    /// running core's INI and the persistent profile.
    pub fn apply_live_audio(&mut self) {
        self.cfg.sync_core_options();
        let audio = self.cfg.system.clone();
        if let Some(session) = self.session.as_mut() {
            session.settings.audio = audio.clone();
            session.settings.audio_volume = audio.audio_volume;
            if let Some(pid) = session.external_pid {
                if crate::audio::set_process_volume(
                    pid,
                    audio.audio_volume * 100.0,
                    audio.effective_audio_muted(),
                ) {
                    self.audio_apply_deadline = None;
                }
            }
            if let Some(path) = session.core_config_path.clone() {
                if let Ok(text) = std::fs::read_to_string(&path) {
                    let mut lines: Vec<String> = text
                        .lines()
                        .map(|l| l.trim_end_matches('\r').to_owned())
                        .collect();
                    crate::core_bridge::apply_audio_settings(&mut lines, &audio);
                    let _ = std::fs::write(&path, lines.join("\r\n") + "\r\n");
                }
            }
        }
        self.mark_dirty();
    }

    /// Rebuild the core INI for the selected frame-skip mode and restart the
    /// core in place when a session is running, so the setting takes effect
    /// immediately instead of only on the next launch.
    pub fn apply_live_frameskip(&mut self) {
        self.cfg.sync_core_options();
        let Some(session) = self.session.as_mut() else { return };
        session.settings.frameskip_mode = self.cfg.graphics.frameskip.mode;
        session.settings.frameskip_max_skip = self.cfg.graphics.frameskip.effective_max_skip();
        session.settings.frameskip_target_fps = self.cfg.graphics.frameskip.target_fps;
        session.settings.frameskip_delta_compensation = self.cfg.graphics.frameskip.delta_compensation;
        let game = session.game.clone();
        let mods = session.settings.mod_paths.clone();
        let cli = self.cli_args.clone();
        let title = game.title.clone();
        let bar_mode = self.game_bar_mode;
        session.stop();
        crate::core_bridge::reset_embedded_core();
        let replacement = EmulationSession::start(game, &self.cfg, mods, &cli);
        let running = replacement.state == crate::emulation::SessionState::Running;
        self.session = Some(replacement);
        if bar_mode && running {
            self.boot_watcher = None;
            self.sync_bar_viewport();
            if let Some(pid) = self.session.as_ref().and_then(|s| s.external_pid) {
                self.boot_watcher = Some(BootWatcher::install(pid, format!("Romaslator — {title}")));
            }
        }
        self.status_message = format!("Frame-skip: {} (aplicado en el núcleo)", self.cfg.graphics.frameskip.mode.label());
    }

    pub fn toggle_audio_mute(&mut self) {
        self.cfg.system.audio_muted = !self.cfg.system.audio_muted;
        if !self.cfg.system.audio_muted && self.cfg.system.audio_volume <= 0.0 {
            self.cfg.system.audio_volume = 1.0;
        }
        self.apply_live_audio();
        self.status_message = if self.cfg.system.effective_audio_muted() {
            "Audio del juego silenciado".into()
        } else {
            format!("Audio del juego · {:.0}%", self.cfg.system.audio_volume * 100.0)
        };
    }

    pub fn adjust_audio(&mut self, percent: i32) {
        let level = ((self.cfg.system.audio_volume * 100.0).round() as i32 + percent).clamp(0, 100);
        self.cfg.system.audio_volume = level as f32 / 100.0;
        if level > 0 {
            self.cfg.system.audio_muted = false;
        }
        self.apply_live_audio();
        self.status_message = format!("Volumen del juego: {level}%");
    }

    pub fn refresh_audio_devices(&mut self) {
        self.audio_devices = crate::audio::output_devices();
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
        &self.display_palette
    }

    pub fn apply_theme(&self, ctx: &egui::Context) {
        self.display_palette.apply(ctx);
    }

    fn compute_banner_rect(&self, ctx: &egui::Context, avail: egui::Rect) -> egui::Rect {
        let b = &self.cfg.customization.banners;
        let sidebar_w = ctx.data(|d| d.get_temp::<f32>(egui::Id::NULL.with("romaslator_sidebar_width"))).unwrap_or(186.0);
        let main_x = avail.min.x + sidebar_w.min(avail.width() * 0.4);
        let main_w = (avail.max.x - main_x).max(0.0);
        let show_band = self.tab == AppTab::Library
            && self.cfg.customization.artwork.show_library_banner
            && b.enabled
            && b.show_in_library
            && (self.selected_banner_for.is_none() || self.selected_banner_path.is_some());
        let band_h = if show_band {
            let inset = b.inset.clamp(0.0, 120.0);
            let inset_y = (inset * 0.45).clamp(6.0, 40.0);
            (b.banner_height.clamp(120.0, 480.0) + 2.0 * inset_y)
                .min(avail.height() * 0.44)
        } else {
            0.0
        };
        egui::Rect::from_min_size(egui::pos2(main_x, avail.min.y), egui::vec2(main_w, band_h))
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

    /// Re-evaluate the selected game's wide artwork and lock the banner strip to it.
    pub fn refresh_selected_banner(&mut self) {
        self.selected_banner_for = self.selected_game;
        self.selected_banner_path = self.selected_game
            .and_then(|i| self.library.games.get(i))
            .and_then(|g| g.banner_path());
        self.wallpaper_engine.select_banner(self.selected_banner_path.clone());
    }

    pub fn launch_selected(&mut self) {
        let Some(idx) = self.selected_game else {
            self.status_message = "Selecciona un juego de la biblioteca antes de lanzar".into();
            return;
        };
        let Some(game) = self.library.games.get(idx).cloned() else { return };
        let launched_title_id = game.title_id.clone();
        if let Some(diag) = crate::keys::launch_diagnostic(&game.path) {
            self.push_log(LogLine::error(format!("{}: {diag}", game.title)));
            self.status_message = diag.clone();
            self.keys_dialog_status = Some(diag);
            self.show_keys_dialog = true;
            return;
        }
        // Spawn the core first: every non-essential disk write happens after
        // the game process is already booting.
        let mods = self.mod_store.effective_paths(&game.title_id);
        let session = EmulationSession::start(game, &self.cfg, mods, &self.cli_args);
        let title = session.game.title.clone();
        let use_bar = self.cfg.customization.show_game_bar && session.state == SessionState::Running;
        let hide = !use_bar && session.settings.hide_window_on_launch && session.state == SessionState::Running;
        self.session = Some(session);
        if use_bar {
            crate::core_bridge::mark_launched_fullscreen();
            self.game_bar_mode = true;
            self.bar_visible = true;
            self.f11_watcher = crate::core_bridge::F11Watcher::install();
            self.sync_bar_viewport();
        } else if hide {
            self.ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
            self.window_hidden_for_game = true;
        }
        if (use_bar || hide) && self.session.as_ref().is_some_and(EmulationSession::core_running) {
            if let Some(pid) = self.session.as_ref().and_then(|s| s.external_pid) {
                self.boot_watcher = Some(BootWatcher::install(pid, format!("Romaslator — {title}")));
            }
        }
        // The core's WASAPI session appears a few seconds after boot; retry the
        // live volume/mute until the process is registered with the audio engine.
        self.audio_apply_deadline = Some(std::time::Instant::now() + Duration::from_secs(8));
        if self.cfg.system.auto_load_saves {
            if let Some(s) = self.session.as_mut() {
                let _ = s.load_state(0, &self.cfg);
            }
        }
        if !crate::artwork::is_title_id(&launched_title_id) {
            self.title_id_rx = Some(crate::core_bridge::watch_logged_title_id(launched_title_id));
        }
        if let Some(entry) = self.library.games.get_mut(idx) {
            entry.last_played = Some(chrono::Utc::now());
        }
        let _ = self.library.save();
        self.status_message = format!("Lanzado en pantalla completa: {title}");
    }

    /// Promote a synthetic `CUSTOM-...` ID to the real Title ID reported by the
    /// booted core, then trigger automatic online artwork for that ID.
    fn poll_title_id_discovery(&mut self, ctx: &egui::Context) {
        let (old_id, real_id, real_name) = match self.title_id_rx.as_ref().map(|rx| rx.try_recv()) {
            Some(Ok(v)) => v,
            Some(Err(std::sync::mpsc::TryRecvError::Empty)) => return,
            _ => {
                self.title_id_rx = None;
                return;
            }
        };
        self.title_id_rx = None;
        if !crate::artwork::is_title_id(&real_id) || real_id == old_id {
            return;
        }
        let old_dir = crate::artwork::custom_dir(&old_id);
        let new_dir = crate::artwork::custom_dir(&real_id);
        if old_dir.is_dir() {
            let _ = std::fs::create_dir_all(new_dir.parent().unwrap_or(&new_dir));
            let _ = std::fs::rename(&old_dir, &new_dir);
        }
        let mut title = None;
        if let Some(game) = self.library.games.iter_mut().find(|g| g.title_id == old_id) {
            game.title_id = real_id.clone();
            if !real_name.is_empty() {
                game.title = real_name.clone();
            }
            title = Some(game.title.clone());
        }
        self.cover_cache.retain(|k, _| !k.starts_with(&format!("{old_id}:")));
        let _ = self.library.save();
        self.status_message = if real_name.is_empty() {
            format!("ID detectado automáticamente: {real_id}")
        } else {
            format!("ID detectado automáticamente: {real_name} [{real_id}]")
        };
        if let Some(target) = self.artwork_state.target.as_mut() {
            if target.title_id == old_id {
                target.title_id = real_id.clone();
                if let Some(t) = title { target.title = t; }
                self.artwork_state.manual_game_id = real_id.clone();
                self.artwork_state.auto_title_id = Some(real_id.clone());
                self.artwork_state.items.clear();
                self.artwork_state.message = format!("Analizando ID {real_id}…");
                let _ = self.artwork_worker.submit(crate::artwork::ArtworkRequest::AutoById {
                    title_id: real_id,
                    category: self.artwork_state.category,
                    api_key: self.cfg.customization.artwork.sgdb_api_key.clone(),
                });
            }
        }
        ctx.request_repaint();
    }

    /// Restore the Romaslator window as soon as the game process exits.
    fn sync_game_window(&mut self) {
        let running = self.session.as_ref().is_some_and(EmulationSession::core_running);
        if !running {
            self.boot_watcher = None;
        }
        if !running && self.game_bar_mode {
            self.game_bar_mode = false;
            self.f11_watcher = None;
            self.sync_menu_viewport();
        }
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
        crate::core_bridge::reset_embedded_core();
        self.boot_watcher = None;
        self.sync_game_window();
    }

    pub fn header_card(&self, ui: &mut egui::Ui, title: &str, subtitle: &str) {
        Self::header_card_static(ui, &self.active_palette().clone(), title, subtitle);
    }

    pub fn header_card_static(ui: &mut egui::Ui, p: &crate::theme::Palette, title: &str, subtitle: &str) {
        egui::Frame::default()
            .fill(p.panel_bg.color())
            .stroke(egui::Stroke::new(1.0, p.border.color()))
            .corner_radius(egui::CornerRadius::same(8))
            .inner_margin(egui::Margin::symmetric(10, 7))
            .show(ui, |ui| {
                ui.label(egui::RichText::new(title).size(16.0).color(p.glow.color()).strong());
                if !subtitle.is_empty() {
                    ui.label(egui::RichText::new(subtitle).size(11.0).color(p.muted_text.color()));
                }
            });
    }

    pub fn section_title(&self, ui: &mut egui::Ui, title: &str) {
        Self::section_title_static(ui, &self.active_palette().clone(), title);
    }

    pub fn section_title_static(ui: &mut egui::Ui, p: &crate::theme::Palette, title: &str) {
        ui.label(egui::RichText::new(title).size(13.0).color(p.menu_accent.color()).strong());
        ui.separator();
    }

    /// Exit the current modal or options section, one level at a time.
    pub fn go_back(&mut self) {
        if self.artwork_state.open {
            self.artwork_state.close();
            return;
        }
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
            .fill(p.panel_bg.color())
            .stroke(egui::Stroke::new(1.0, p.border.color()))
            .corner_radius(egui::CornerRadius::same(8))
            .inner_margin(egui::Margin::symmetric(10, 2))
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
        ui.add_space(2.0);
    }
}

impl eframe::App for RomaslatorApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        self.display_palette.window_bg.alpha(250).to_normalized_gamma_f32()
    }

    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let dt = self.frame_watch.elapsed().as_secs_f32().clamp(0.001, 0.25);
        self.frame_watch = std::time::Instant::now();
        self.wallpaper_dt = dt;
        self.poll_update_events(ctx);
        if !self.game_bar_mode && self.display_palette != self.cfg.theme.palette {
            let k = 1.0 - (-dt * 11.0).exp();
            let blended = self.display_palette.lerp(&self.cfg.theme.palette, k);
            self.display_palette = if k > 0.96 { self.cfg.theme.palette.clone() } else { blended };
            self.display_palette.apply(ctx);
            ctx.request_repaint_after(Duration::from_millis(16));
        }

        // Tick the session's frame-skip telemetry with real core frame timing.
        // UI repaints run far slower than guest frames during gameplay, so
        // feeding the UI delta here would fake a stall and corrupt the stats.
        let raw_dt_ms = dt * 1000.0;
        if let Some(session) = self.session.as_mut() {
            session.poll_core();
            if session.state == crate::emulation::SessionState::Running {
                let core_fps = LAST_CORE_FPS.load(std::sync::atomic::Ordering::Relaxed);
                let frame_ms = if self.game_bar_mode && core_fps > 0 {
                    1000.0 / core_fps as f32
                } else {
                    raw_dt_ms
                };
                session.tick(frame_ms);
                let cadence = if self.game_bar_mode {
                    if session.started.elapsed() < Duration::from_secs(4) {
                        Duration::from_millis(66)
                    } else if self.bar_visible {
                        Duration::from_millis(100)
                    } else {
                        Duration::from_millis(250)
                    }
                } else {
                    Duration::from_millis(16)
                };
                ctx.request_repaint_after(cadence);
            }
        }
        if self.window_hidden_for_game {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
        self.sync_game_window();
        if self.game_bar_mode {
            let pp = ctx.pixels_per_point().max(0.5);
            let bar_h = self.cfg.customization.bar_height.clamp(30.0, 64.0);
            crate::core_bridge::set_bar_offset_px(if self.bar_visible { ((bar_h + 1.0) * pp).round() as i32 } else { 0 });
            let pid = self.session.as_ref().and_then(|s| s.external_pid);
            let title = format!(
                "Romaslator — {}",
                self.session.as_ref().map(|s| s.game.title.clone()).unwrap_or_default()
            );
            if let Some(rect) = pid.and_then(|p| crate::core_bridge::embed_core_window(p, &title)) {
                self.game_rect = Some(rect);
            }
            if let Some(deadline) = self.audio_apply_deadline {
                if std::time::Instant::now() > deadline {
                    self.audio_apply_deadline = None;
                } else if let Some(pid) = pid {
                    let level = self.cfg.system.audio_volume * 100.0;
                    let muted = self.cfg.system.effective_audio_muted();
                    if crate::audio::set_process_volume(pid, level, muted) {
                        self.audio_apply_deadline = None;
                    }
                }
            }
        }
        self.poll_benchmark();
        self.poll_title_id_discovery(ctx);
        self.poll_artwork_worker();
        if !self.game_bar_mode {
            let b = &self.cfg.customization.banners;
            if self.wallpaper_engine.banner_config.enabled != b.enabled
                || self.wallpaper_engine.banner_config.banner_height != b.banner_height
            {
                self.wallpaper_engine.banner_config = b.clone();
            }
        }

        // Fullscreen and bar hotkeys arrive from the global hook even while the
        // game owns the keyboard, including after the bar loses focus.
        let hotkeys: Vec<_> = self.f11_watcher.as_ref()
            .map(|w| w.events.try_iter().collect())
            .unwrap_or_default();
        for hotkey in hotkeys {
            match hotkey {
                crate::core_bridge::Hotkey::Fullscreen => self.toggle_game_fullscreen(),
                crate::core_bridge::Hotkey::Bar => {
                    self.bar_visible = !self.bar_visible;
                }
                crate::core_bridge::Hotkey::Menu => {
                    self.return_to_menu(None);
                    return;
                }
                crate::core_bridge::Hotkey::Mute => self.toggle_audio_mute(),
                crate::core_bridge::Hotkey::VolumeUp => self.adjust_audio(5),
                crate::core_bridge::Hotkey::VolumeDown => self.adjust_audio(-5),
            }
        }
        let (esc, f11) = ctx.input(|i| {
            (
                i.key_pressed(egui::Key::Escape),
                i.key_pressed(egui::Key::F11),
            )
        });
        if f11 && self.game_bar_mode && self.f11_watcher.is_none() {
            self.toggle_game_fullscreen();
        }
        if esc && self.game_bar_mode {
            self.return_to_menu(None);
            return;
        }
        if !self.game_bar_mode && !self.window_hidden_for_game {
            if self.wallpaper_engine.is_transitioning() {
                ctx.request_repaint_after(Duration::from_millis(16));
            }
            if self.cfg.theme.wallpaper.kind == crate::wallpaper::WallpaperKind::Gif {
                ctx.request_repaint_after(Duration::from_millis(66));
            } else if self.cfg.theme.wallpaper.kind == crate::wallpaper::WallpaperKind::Banners
                || (self.cfg.customization.banners.enabled && self.cfg.customization.artwork.show_library_banner)
            {
                ctx.request_repaint_after(Duration::from_millis(66));
            } else if self.cfg.theme.wallpaper.kind == crate::wallpaper::WallpaperKind::Forest
                && self.cfg.theme.wallpaper.adjust.animate_forest
            {
                ctx.request_repaint_after(Duration::from_millis(250));
            }
        }
        if self.needs_save && self.last_config_save.map(|t| t.elapsed() > Duration::from_secs(2)).unwrap_or(true) {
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
        if self.game_bar_mode {
            self.draw_game_bar(ui);
            return;
        }
        let ctx = ui.ctx().clone();
        let dt = self.wallpaper_dt;
        self.apply_theme(&ctx);
        let size = ctx.content_rect().size();
        if size.x > 100.0 && size.y > 100.0 {
            self.menu_size = Some(size);
        }

        // Keep the wallpaper and banner painted behind every panel, button and
        // selection control. A separate Order::Background layer would be
        // registered later than the root panel layer and egui would draw it on
        // top of the UI; enqueuing on LayerId::background() first avoids that.
        let screen = ctx.content_rect();
        let pointer = ctx.pointer_hover_pos().map(|p| (p - screen.center()) / screen.width().max(1.0));
        self.wallpaper_engine.paint(&ctx, screen, &self.cfg.theme.wallpaper, dt, pointer);
        if self.selected_banner_for != self.selected_game {
            self.refresh_selected_banner();
        }
        self.draw_menu_bar(ui);
        // Bottom panel must claim its strip before the central panel consumes
        // the remaining rect, otherwise the status line overlaps the content.
        self.draw_status_bar(ui);

        // Enqueue the banner on the base background layer after the chrome
        // panels have reserved their strips but before CentralPanel paints any
        // button or card. That keeps every control strictly above the banner.
        let avail = ui.available_rect_before_wrap();
        let band_rect = self.compute_banner_rect(&ctx, avail);
        let wp_cfg = self.cfg.theme.wallpaper.clone();
        if self.tab == AppTab::Library
            && !self.artwork_state.open
            && !self.show_import_wizard
            && !self.show_report_editor
        {
            self.wallpaper_engine.paint_banner_window(&ctx, band_rect, &wp_cfg, dt);
        }

        egui::CentralPanel::no_frame().show(ui, |ui| {
            let avail = ui.available_rect_before_wrap();
            let band_h = band_rect.height();
            if band_h > 0.0 {
                ui.allocate_space(egui::vec2(avail.width(), band_h));
            }
            self.draw_sidebar(ui);
            let sidebar_w = ui.ctx().data(|d| d.get_temp::<f32>(egui::Id::NULL.with("romaslator_sidebar_width"))).unwrap_or(186.0);
            // One vertical scroll for the whole content column keeps every
            // view reachable without clipping the status bar or the banner.
            egui::ScrollArea::vertical()
                .id_salt("romaslator_content_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_width((avail.width() - sidebar_w).max(120.0));
                    // Option views sit on an opaque panel so neither wallpaper
                    // nor banners can bleed through behind selection buttons.
                    let p = self.active_palette().clone();
                    let shell = if self.tab == AppTab::Library {
                        egui::Frame::default()
                    } else {
                        egui::Frame::default()
                            .fill(p.panel_bg.color())
                            .stroke(egui::Stroke::new(1.0, p.border.color()))
                            .corner_radius(egui::CornerRadius::same(8))
                            .inner_margin(egui::Margin::symmetric(12, 8))
                    };
                    shell.show(ui, |ui| {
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
                            AppTab::Benchmark => self.draw_benchmark(ui),
                        }
                    });
                });
        });

        if self.show_import_wizard {
            self.draw_import_wizard(&ctx);
        }
        if self.show_report_editor {
            self.draw_report_editor(&ctx);
        }
        if self.artwork_state.open {
            self.draw_game_artwork_modal(&ctx);
        }
        if self.show_keys_dialog {
            self.draw_keys_dialog(&ctx);
        }
        if self.show_updater_dialog {
            self.draw_updater_dialog(&ctx);
        }
    }
}
