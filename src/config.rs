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

/// A junction at `%APPDATA%\romaslator` is used by save redirection and cannot
/// be traversed (WinError 448), so the profile must live in a real directory.
#[cfg(windows)]
fn is_reparse_point(path: &Path) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
    std::fs::symlink_metadata(path)
        .map(|m| m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0)
        .unwrap_or(false)
}

#[cfg(not(windows))]
fn is_reparse_point(path: &Path) -> bool {
    std::fs::symlink_metadata(path)
        .map(|m| m.file_type().is_symlink())
        .unwrap_or(false)
}

fn blocked_by_reparse(path: &Path) -> bool {
    let mut cur = Some(path);
    while let Some(p) = cur {
        if is_reparse_point(p) {
            return true;
        }
        cur = p.parent();
    }
    false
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
    let roaming = dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("romaslator");
    if !is_reparse_point(&roaming) {
        return roaming;
    }
    let local = dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("romaslator");
    if !is_reparse_point(&local) {
        return local;
    }
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("romaslator_profile")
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
    #[serde(default = "default_true")]
    pub preload_shaders: bool,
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
            preload_shaders: true,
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
    #[serde(default = "default_audio_backend")]
    pub audio_backend: String,
    #[serde(default = "default_audio_device")]
    pub audio_device: String,
    #[serde(default = "default_audio_volume")]
    pub audio_volume: f32,
    #[serde(default)]
    pub audio_muted: bool,
    #[serde(default)]
    pub mute_when_in_background: bool,
    #[serde(default = "default_sound_index")]
    pub system_sound_index: u32,
    /// False only in legacy profiles saved before real audio was enabled.
    #[serde(default)]
    pub audio_configured: bool,
    pub sound_speed: f32,
    pub use_keyboard_controller: bool,
    pub motion_from_mouse: bool,
    pub controller_vibration: bool,
    pub auto_load_saves: bool,
    pub save_every_minutes: u32,
    pub check_updates_on_start: bool,
    pub telemetry_reports: bool,
}

fn default_audio_backend() -> String {
    "Auto".into()
}

fn default_audio_device() -> String {
    "auto".into()
}

fn default_audio_volume() -> f32 {
    1.0
}

fn default_sound_index() -> u32 {
    0
}

fn default_true() -> bool {
    true
}

impl SystemConfig {
    /// Numeric `output_engine` expected by the core: 0 Auto, 1 Cubeb, 2 SDL3, 3 Null.
    pub fn audio_engine_id(&self) -> u32 {
        match self.audio_backend.trim().to_lowercase().as_str() {
            "cubeb" | "1" => 1,
            "sdl3" | "sdl" | "2" => 2,
            "null" | "3" => 3,
            _ => 0,
        }
    }

    pub fn audio_engine_label(&self) -> &'static str {
        match self.audio_engine_id() {
            1 => "Cubeb",
            2 => "SDL3",
            3 => "Null",
            _ => "Auto",
        }
    }

    pub fn effective_audio_muted(&self) -> bool {
        self.audio_muted || self.audio_volume <= 0.0
    }

    /// Keys owned exclusively by `SystemConfig` in the generated core INI.
    pub fn owns_core_key(section: &str, key: &str) -> bool {
        matches!(
            (section.to_lowercase().as_str(), key.to_lowercase().as_str()),
            ("audio", "output_engine")
                | ("audio", "output_device")
                | ("audio", "input_device")
                | ("audio", "volume")
                | ("audio", "audio_muted")
                | ("audio", "mutewheninbackground")
                | ("system", "sound_index")
        )
    }

    /// Mirror an INI key edited in the option catalogue back into the shared
    /// audio settings. Returns true when the key was owned and parsed.
    pub fn apply_owned_option(&mut self, section: &str, key: &str, value: &str) -> bool {
        if !Self::owns_core_key(section, key) {
            return false;
        }
        let value = value.trim();
        match (section.to_lowercase().as_str(), key.to_lowercase().as_str()) {
            ("audio", "output_engine") => {
                let id = match value.to_lowercase().as_str() {
                    "cubeb" | "1" => 1,
                    "sdl3" | "sdl" | "2" => 2,
                    "null" | "3" => 3,
                    _ => 0,
                };
                self.audio_backend = ["Auto", "Cubeb", "SDL3", "Null"][id as usize].into();
            }
            ("audio", "output_device") => {
                self.audio_device = if value.is_empty() { "auto".into() } else { value.to_owned() };
            }
            ("audio", "volume") => {
                if let Ok(v) = value.parse::<u32>() {
                    self.audio_volume = (v as f32 / 100.0).clamp(0.0, 1.0);
                }
            }
            ("audio", "audio_muted") => {
                if let Ok(v) = value.parse::<bool>() {
                    self.audio_muted = v;
                }
            }
            ("audio", "mutewheninbackground") => {
                if let Ok(v) = value.parse::<bool>() {
                    self.mute_when_in_background = v;
                }
            }
            ("system", "sound_index") => {
                if let Ok(v) = value.parse::<u32>() {
                    self.system_sound_index = v.min(10);
                }
            }
            _ => {}
        }
        self.audio_configured = true;
        true
    }

    /// Effective value shown by the option catalogue for an owned audio key.
    pub fn owned_option_value(&self, section: &str, key: &str) -> Option<String> {
        match (section.to_lowercase().as_str(), key.to_lowercase().as_str()) {
            ("audio", "output_engine") => Some(self.audio_engine_id().to_string()),
            ("audio", "output_device") => Some(self.audio_device.clone()),
            ("audio", "input_device") => Some("auto".into()),
            ("audio", "volume") => Some(((self.audio_volume * 100.0).round() as u32).to_string()),
            ("audio", "audio_muted") => Some(self.audio_muted.to_string()),
            ("audio", "mutewheninbackground") => Some(self.mute_when_in_background.to_string()),
            ("system", "sound_index") => Some(self.system_sound_index.to_string()),
            _ => None,
        }
    }
}

impl Default for SystemConfig {
    fn default() -> Self {
        Self {
            console_mode: ConsoleMode::Switch2,
            region: "Europe".into(),
            language: "Español".into(),
            timezone: "Europe/Madrid".into(),
            audio_backend: default_audio_backend(),
            audio_device: default_audio_device(),
            audio_volume: default_audio_volume(),
            audio_muted: false,
            mute_when_in_background: false,
            system_sound_index: default_sound_index(),
            audio_configured: true,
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
pub struct BannerConfig {
    pub enabled: bool,
    pub interval_seconds: f32,
    pub crossfade_seconds: f32,
    #[serde(default = "default_banner_height")]
    pub banner_height: f32,
    #[serde(default = "default_banner_inset")]
    pub inset: f32,
    pub blur: f32,
    pub dim: f32,
    #[serde(default = "default_true")]
    pub show_in_library: bool,
    #[serde(default)]
    pub show_in_any_wallpaper: bool,
    #[serde(default)]
    pub section_height: f32,
}

fn default_banner_height() -> f32 {
    380.0
}

fn default_banner_inset() -> f32 {
    24.0
}

impl Default for BannerConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            interval_seconds: 6.0,
            crossfade_seconds: 1.6,
            banner_height: default_banner_height(),
            inset: default_banner_inset(),
            blur: 0.0,
            dim: 0.18,
            show_in_library: true,
            show_in_any_wallpaper: true,
            section_height: 0.34,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtworkConfig {
    #[serde(default)]
    pub sgdb_api_key: String,
    #[serde(default)]
    pub iidb_api_key: String,
    #[serde(default)]
    pub sgdb_proxy: String,
    #[serde(default = "default_true")]
    pub show_library_banner: bool,
    #[serde(default = "default_banner_height")]
    pub banner_height: f32,
    #[serde(default = "default_true")]
    pub allow_online_lookup: bool,
}

impl Default for ArtworkConfig {
    fn default() -> Self {
        Self {
            sgdb_api_key: String::new(),
            iidb_api_key: String::new(),
            sgdb_proxy: String::new(),
            show_library_banner: true,
            banner_height: default_banner_height(),
            allow_online_lookup: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiCustomization {
    pub banners: BannerConfig,
    #[serde(default)]
    pub artwork: ArtworkConfig,
    pub show_game_bar: bool,
    pub bar_height: f32,
}

impl Default for UiCustomization {
    fn default() -> Self {
        Self {
            banners: BannerConfig::default(),
            artwork: ArtworkConfig::default(),
            show_game_bar: true,
            bar_height: 38.0,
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
    #[serde(default)]
    pub customization: UiCustomization,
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
            customization: UiCustomization::default(),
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
        let mut cfg = match std::fs::read_to_string(&file) {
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
        };
        cfg.sanitize_paths();
        cfg.migrate_audio();
        // Game banners are always crisp; legacy profiles had a blur value and
        // a shorter slot that cropped wide artwork on fullscreen displays.
        if cfg.customization.banners.blur > 0.0 && cfg.customization.banners.banner_height < 340.0 {
            cfg.customization.banners.banner_height = default_banner_height();
        }
        cfg.customization.banners.blur = 0.0;
        // Silence core UI tones (open/click sounds) without touching game audio.
        cfg.system.system_sound_index = 0;
        cfg
    }

    /// Legacy profiles shipped with a forced Null sink and zero volume.
    fn migrate_audio(&mut self) {
        let s = &mut self.system;
        if !s.audio_configured
            && (s.audio_backend.eq_ignore_ascii_case("Null") || s.audio_volume <= 0.0)
        {
            s.audio_backend = default_audio_backend();
            s.audio_device = default_audio_device();
            s.audio_volume = default_audio_volume();
            s.audio_muted = false;
            s.mute_when_in_background = false;
            s.system_sound_index = default_sound_index();
        }
        s.audio_volume = s.audio_volume.clamp(0.0, 1.0);
        if s.audio_device.trim().is_empty() {
            s.audio_device = default_audio_device();
        }
        s.audio_configured = true;
    }

    /// Redirect stored directories that point through a save-redirection
    /// junction to the real profile root so artwork, INI and caches stay readable.
    fn sanitize_paths(&mut self) {
        let def = PathConfig::default();
        let fields: [(&mut PathBuf, PathBuf); 8] = [
            (&mut self.paths.firmware_dir, def.firmware_dir),
            (&mut self.paths.keys_dir, def.keys_dir),
            (&mut self.paths.saves_dir, def.saves_dir),
            (&mut self.paths.mods_dir, def.mods_dir),
            (&mut self.paths.cache_dir, def.cache_dir),
            (&mut self.paths.screenshots_dir, def.screenshots_dir),
            (&mut self.paths.sd_card_dir, def.sd_card_dir),
            (&mut self.paths.roms_dir, def.roms_dir),
        ];
        for (stored, fallback) in fields {
            if blocked_by_reparse(stored) {
                *stored = fallback;
            }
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
            // Audio keys are owned by SystemConfig so catalogue edits, imported
            // profiles and per-title overrides can never mute the game.
            if SystemConfig::owns_core_key(section, key) {
                self.system.apply_owned_option(section, key, &value);
                continue;
            }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_muted_profile_is_migrated_to_real_audio() {
        let mut cfg = AppConfig::default();
        cfg.system.audio_configured = false;
        cfg.system.audio_backend = "Null".into();
        cfg.system.audio_volume = 0.0;
        cfg.system.audio_muted = true;
        cfg.system.mute_when_in_background = true;
        cfg.system.system_sound_index = 0;
        cfg.migrate_audio();
        assert_eq!(cfg.system.audio_engine_label(), "Auto");
        assert!((cfg.system.audio_volume - 1.0).abs() < f32::EPSILON);
        assert!(!cfg.system.audio_muted);
        assert!(!cfg.system.mute_when_in_background);
        assert_eq!(cfg.system.system_sound_index, 0);
    }

    #[test]
    fn owned_audio_options_fold_into_system_config() {
        let mut cfg = AppConfig::default();
        cfg.core_options.insert("Audio/output_engine".into(), "1".into());
        cfg.core_options.insert("Audio/volume".into(), "70".into());
        cfg.core_options.insert("Audio/audio_muted".into(), "true".into());
        cfg.core_options.insert("System/sound_index".into(), "2".into());
        cfg.core_options.insert("Renderer/backend".into(), "1".into());
        cfg.sync_core_options();
        assert_eq!(cfg.system.audio_engine_label(), "Cubeb");
        assert!((cfg.system.audio_volume - 0.7).abs() < 0.001);
        assert!(cfg.system.audio_muted);
        assert_eq!(cfg.system.system_sound_index, 2);
        assert_eq!(cfg.core_options.get("Renderer/backend"), Some(&"1".to_owned()));
        assert_eq!(cfg.core_options.get("Audio/volume"), None);
        assert_eq!(cfg.system.owned_option_value("Audio", "volume"), Some("70".into()));
    }
}
