//! Romaslator persistent configuration, paths and all emulation options.

use crate::amiibo::AmiiboState;
use crate::frameskip::FrameSkipConfig;
use crate::theme::{Palette, Rgb};
use crate::wallpaper::WallpaperConfig;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PathConfig {
    pub roms_dir: PathBuf,
    pub firmware_dir: PathBuf,
    pub keys_dir: PathBuf,
    pub saves_dir: PathBuf,
    pub mods_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub screenshots_dir: PathBuf,
    pub sd_card_dir: PathBuf,
}

impl Default for PathConfig {
    fn default() -> Self {
        let data = config_dir();
        Self {
            roms_dir: dirs::home_dir().unwrap_or_default().join("Romaslator Games"),
            firmware_dir: data.join("firmware"),
            keys_dir: data.join("keys"),
            saves_dir: data.join("saves"),
            mods_dir: data.join("mods"),
            cache_dir: data.join("cache"),
            screenshots_dir: data.join("screenshots"),
            sd_card_dir: data.join("sdmc"),
        }
    }
}

use std::sync::Mutex;

static CONFIG_OVERRIDE: Mutex<Option<PathBuf>> = Mutex::new(None);

/// Set by `--config <path>` before loading settings.
pub fn set_config_override(path: PathBuf) {
    if let Ok(mut guard) = CONFIG_OVERRIDE.lock() {
        *guard = Some(path);
    }
}

pub fn config_dir() -> PathBuf {
    if let Ok(guard) = CONFIG_OVERRIDE.lock() {
        if let Some(path) = guard.as_ref() {
            return path
                .parent()
                .unwrap_or_else(|| Path::new("."))
                .to_path_buf();
        }
    }
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("romaslator")
}

pub fn data_dir() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("romaslator")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Upscaler {
    None,
    DLSS,
    FSR,
    Bilinear,
    Nearest,
}

impl Upscaler {
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "Ninguno",
            Self::DLSS => "DLSS (NVIDIA)",
            Self::FSR => "FSR (AMD / universal)",
            Self::Bilinear => "Bilineal",
            Self::Nearest => "Más cercano (pixel-perfect)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConsoleMode {
    Switch1,
    Switch2,
}

impl ConsoleMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Switch1 => "Nintendo Switch",
            Self::Switch2 => "Nintendo Switch 2",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphicsConfig {
    pub resolution_scale: f32,
    pub upscaler: Upscaler,
    pub frame_generation: u32,
    pub vsync: bool,
    pub fps_limit: u32,
    pub async_shader_compilation: bool,
    pub pipeline_cache: bool,
    pub shader_cache: bool,
    pub texture_filter: String,
    pub anisotropic_filtering: u32,
    pub anti_aliasing: String,
    pub gpu_thread_split: bool,
    pub nx2_boost: bool,
    pub cpu_thread_count: u32,
    pub fast_memcpy: bool,
    pub disable_surface_cache: bool,
    pub renderer_backend: String,
    pub hdr: bool,
    pub dithering: bool,
    pub docked_mode: bool,
    pub show_performance_overlay: bool,
    pub frameskip: FrameSkipConfig,
}

impl Default for GraphicsConfig {
    fn default() -> Self {
        Self {
            resolution_scale: 1.0,
            upscaler: Upscaler::FSR,
            frame_generation: 1,
            vsync: false,
            fps_limit: 60,
            async_shader_compilation: true,
            pipeline_cache: true,
            shader_cache: true,
            texture_filter: "Auto".into(),
            anisotropic_filtering: 4,
            anti_aliasing: "Auto".into(),
            gpu_thread_split: true,
            nx2_boost: true,
            cpu_thread_count: 4,
            fast_memcpy: true,
            disable_surface_cache: false,
            renderer_backend: "Vulkan".into(),
            hdr: false,
            dithering: true,
            docked_mode: true,
            show_performance_overlay: true,
            frameskip: FrameSkipConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemConfig {
    pub console_mode: ConsoleMode,
    pub region: String,
    pub language: String,
    pub timezone: String,
    pub audio_backend: String,
    pub audio_volume: f32,
    pub sound_speed: f32,
    pub use_keyboard_controller: bool,
    pub motion_from_mouse: bool,
    pub controller_vibration: bool,
    pub auto_load_saves: bool,
    pub save_every_minutes: u32,
    pub check_updates_on_start: bool,
    pub telemetry_reports: bool,
}

impl Default for SystemConfig {
    fn default() -> Self {
        Self {
            console_mode: ConsoleMode::Switch2,
            region: "Europe".into(),
            language: "Español".into(),
            timezone: "Europe/Madrid".into(),
            audio_backend: "Cubeb".into(),
            audio_volume: 0.85,
            sound_speed: 1.0,
            use_keyboard_controller: true,
            motion_from_mouse: true,
            controller_vibration: true,
            auto_load_saves: true,
            save_every_minutes: 5,
            check_updates_on_start: true,
            telemetry_reports: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeConfig {
    pub preset: String,
    pub palette: Palette,
    pub wallpaper: WallpaperConfig,
    pub card_radius: f32,
    pub show_header_glow: bool,
    pub dim_inactive_cards: bool,
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            preset: "Pino Mate".into(),
            palette: Palette::default_pine(),
            wallpaper: WallpaperConfig::default(),
            card_radius: 10.0,
            show_header_glow: true,
            dim_inactive_cards: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModStoreConfig {
    pub catalog_url: String,
    pub auto_check_updates: bool,
    pub installed: Vec<String>,
    pub enabled: Vec<String>,
}

impl Default for ModStoreConfig {
    fn default() -> Self {
        Self {
            catalog_url: String::new(),
            auto_check_updates: true,
            installed: Vec::new(),
            enabled: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub paths: PathConfig,
    pub graphics: GraphicsConfig,
    pub system: SystemConfig,
    pub theme: ThemeConfig,
    pub mod_store: ModStoreConfig,
    pub library_roots: Vec<PathBuf>,
    pub favorite_titles: Vec<String>,
    pub accent_override: Option<Rgb>,
    pub log_level: String,
    #[serde(default)]
    pub core_executable: Option<PathBuf>,
    #[serde(default = "default_true")]
    pub launch_fullscreen: bool,
    #[serde(default = "default_true")]
    pub hide_window_on_launch: bool,
    #[serde(default)]
    pub core_options: std::collections::HashMap<String, String>,
    #[serde(default)]
    pub amiibo: AmiiboState,
}

fn default_true() -> bool {
    true
}

impl Default for AppConfig {
    fn default() -> Self {
        let paths = PathConfig::default();
        Self {
            library_roots: vec![paths.roms_dir.clone()],
            paths,
            graphics: GraphicsConfig::default(),
            system: SystemConfig::default(),
            theme: ThemeConfig::default(),
            mod_store: ModStoreConfig::default(),
            favorite_titles: Vec::new(),
            accent_override: None,
            log_level: "info".into(),
            core_executable: None,
            launch_fullscreen: true,
            hide_window_on_launch: true,
            core_options: std::collections::HashMap::new(),
            amiibo: AmiiboState::default(),
        }
    }
}

impl AppConfig {
    pub fn config_file() -> PathBuf {
        if let Ok(guard) = CONFIG_OVERRIDE.lock() {
            if let Some(path) = guard.as_ref() {
                return path.clone();
            }
        }
        config_dir().join("romaslator.json")
    }

    pub fn load() -> Self {
        let file = Self::config_file();
        match std::fs::read_to_string(&file) {
            Ok(text) => match serde_json::from_str::<Self>(&text) {
                Ok(cfg) => cfg,
                Err(e) => {
                    tracing::warn!("Config corrupta ({e}), restaurando valores por defecto");
                    let backup = file.with_extension("json.bak");
                    let _ = std::fs::copy(&file, backup);
                    Self::default()
                }
            },
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self) -> Result<(), String> {
        let file = Self::config_file();
        let parent = file.parent().ok_or_else(|| "Ruta de configuración inválida".to_owned())?;
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        let tmp = file.with_extension("json.tmp");
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &file).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn ensure_directories(&self) {
        for dir in [
            &self.paths.firmware_dir,
            &self.paths.keys_dir,
            &self.paths.saves_dir,
            &self.paths.mods_dir,
            &self.paths.cache_dir,
            &self.paths.screenshots_dir,
            &self.paths.sd_card_dir,
            &self.paths.roms_dir,
        ] {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::create_dir_all(config_dir());
        let _ = crate::amiibo::ensure_dirs();
    }

    /// Normalise stored core options, drop `[UI]` keys owned by Romaslator and
    /// mirror the Amiibo random-ID switch into the core configuration.
    pub fn sync_core_options(&mut self) {
        let catalog = crate::options::catalog();
        let mut normalised = std::collections::HashMap::new();
        for (id, value) in self.core_options.drain() {
            if value.is_empty() { continue; }
            let Some((section, key)) = id.split_once('/') else { continue };
            if section.eq_ignore_ascii_case("UI") { continue; }
            let spec = catalog.iter()
                .filter(|g| g.section.eq_ignore_ascii_case(section))
                .flat_map(|g| g.options.iter())
                .find(|o| o.key.eq_ignore_ascii_case(key));
            let value = match spec.map(|o| o.kind) {
                Some(crate::options::OptionKind::Enum { canonical, .. }) => {
                    crate::options::normalise_enum(canonical, &value)
                }
                _ => value,
            };
            normalised.insert(crate::options::opt_key(section, key), value);
        }
        if self.amiibo.random_amiibo_id {
            normalised.insert(crate::options::opt_key("Controls", "random_amiibo_id"), "true".into());
        } else if normalised.get(&crate::options::opt_key("Controls", "random_amiibo_id"))
            .is_some_and(|v| v == "true") && self.amiibo.mounted.is_none()
        {
            self.amiibo.random_amiibo_id = true;
        }
        self.core_options = normalised;
    }
}
