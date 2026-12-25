//! Emulation session lifecycle, firmware/key discovery, core settings generation,
//! performance overlay, save slots, compatibility reports and CLI parsing.

use crate::config::{AppConfig, ConsoleMode, SystemConfig, Upscaler};
use std::collections::HashMap;
use crate::frameskip::{AdaptiveFrameSkip, FrameDecision, FrameSkipMode};
use crate::library::GameEntry;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Child;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SessionState {
    Idle,
    Booting,
    Running,
    Paused,
    Stopped,
    Error,
}

impl SessionState {
    pub fn label(self) -> &'static str {
        match self {
            Self::Idle => "En espera",
            Self::Booting => "Arrancando",
            Self::Running => "En ejecución",
            Self::Paused => "En pausa",
            Self::Stopped => "Detenido",
            Self::Error => "Error",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FirmwareStatus {
    pub firmware_dir: PathBuf,
    pub keys_dir: PathBuf,
    pub firmware_files: Vec<String>,
    pub prod_keys: bool,
    pub title_keys: bool,
    pub console_keys: bool,
    pub missing: Vec<String>,
    pub ready: bool,
}

pub fn inspect_firmware(cfg: &AppConfig) -> FirmwareStatus {
    let fdir = &cfg.paths.firmware_dir;
    let kdir = &cfg.paths.keys_dir;
    let mut firmware_files = Vec::new();
    if let Ok(rd) = std::fs::read_dir(fdir) {
        for f in rd.flatten().take(256) {
            let p = f.path();
            if p.is_file() {
                firmware_files.push(p.file_name().unwrap_or_default().to_string_lossy().to_string());
            }
        }
    }
    firmware_files.sort();
    let prod_keys = kdir.join("prod.keys").is_file()
        || std::env::var_os("HOME")
            .map(|h| PathBuf::from(h).join(".switch/prod.keys").is_file())
            .unwrap_or(false);
    let title_keys = kdir.join("title.keys").is_file()
        || std::env::var_os("HOME")
            .map(|h| PathBuf::from(h).join(".switch/title.keys").is_file())
            .unwrap_or(false);
    let console_keys = kdir.join("console.keys").is_file();
    let mut missing = Vec::new();
    if !prod_keys {
        missing.push("prod.keys".into());
    }
    if firmware_files.is_empty() {
        missing.push("Firmware de consola (directorio firmware vacío)".into());
    }
    FirmwareStatus {
        firmware_dir: fdir.clone(),
        keys_dir: kdir.clone(),
        firmware_files,
        prod_keys,
        title_keys,
        console_keys,
        missing: missing.clone(),
        ready: missing.is_empty(),
    }
}

/// All switches handed to a core launch. Values come from global config plus
/// per-game overrides using the core's native custom-INI model.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoreSettings {
    pub game_path: PathBuf,
    pub title_id: String,
    pub console_mode: ConsoleMode,
    pub firmware_dir: PathBuf,
    pub keys_dir: PathBuf,
    pub saves_dir: PathBuf,
    pub sd_card_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub mod_paths: Vec<PathBuf>,
    pub enabled_addons: Vec<String>,
    pub resolution_scale: f32,
    pub upscaler: Upscaler,
    pub frame_generation: u32,
    pub renderer_backend: String,
    pub texture_filter: String,
    pub anisotropic_filtering: u32,
    pub anti_aliasing: String,
    pub vsync: bool,
    pub fps_limit: u32,
    pub hdr: bool,
    pub dithering: bool,
    pub gpu_thread_split: bool,
    pub nx2_boost: bool,
    pub cpu_thread_count: u32,
    pub fastmem: bool,
    pub async_shader_compilation: bool,
    pub pipeline_cache: bool,
    pub shader_cache: bool,
    pub preload_shaders: bool,
    pub disable_surface_cache: bool,
    pub docked_mode: bool,
    pub region: String,
    pub language: String,
    pub audio: SystemConfig,
    pub audio_volume: f32,
    pub sound_speed: f32,
    pub frameskip_mode: FrameSkipMode,
    pub frameskip_max_skip: u32,
    pub frameskip_target_fps: u32,
    pub frameskip_delta_compensation: bool,
    pub debug_port: Option<u16>,
    pub core_options: HashMap<String, String>,
    pub amiibo_mount: Option<PathBuf>,
    pub random_amiibo_id: bool,
    pub launch_fullscreen: bool,
    pub hide_window_on_launch: bool,
}

impl CoreSettings {
    pub fn from_config(game: &GameEntry, cfg: &AppConfig, mod_paths: Vec<PathBuf>) -> Self {
        let fs = &cfg.graphics.frameskip;
        Self {
            game_path: game.path.clone(),
            title_id: game.title_id.clone(),
            console_mode: cfg.system.console_mode,
            firmware_dir: cfg.paths.firmware_dir.clone(),
            keys_dir: cfg.paths.keys_dir.clone(),
            saves_dir: cfg.paths.saves_dir.clone(),
            sd_card_dir: cfg.paths.sd_card_dir.clone(),
            cache_dir: cfg.paths.cache_dir.clone(),
            mod_paths,
            enabled_addons: game.per_game.enabled_addons.clone(),
            resolution_scale: game
                .per_game
                .resolution_scale_override
                .unwrap_or(cfg.graphics.resolution_scale),
            upscaler: cfg.graphics.upscaler,
            frame_generation: cfg.graphics.frame_generation,
            renderer_backend: cfg.graphics.renderer_backend.clone(),
            texture_filter: cfg.graphics.texture_filter.clone(),
            anisotropic_filtering: cfg.graphics.anisotropic_filtering,
            anti_aliasing: cfg.graphics.anti_aliasing.clone(),
            vsync: cfg.graphics.vsync,
            fps_limit: cfg.graphics.fps_limit,
            hdr: cfg.graphics.hdr,
            dithering: cfg.graphics.dithering,
            gpu_thread_split: cfg.graphics.gpu_thread_split,
            nx2_boost: cfg.graphics.nx2_boost,
            cpu_thread_count: cfg.graphics.cpu_thread_count,
            fastmem: cfg.graphics.fast_memcpy,
            async_shader_compilation: cfg.graphics.async_shader_compilation,
            pipeline_cache: cfg.graphics.pipeline_cache,
            shader_cache: cfg.graphics.shader_cache,
            preload_shaders: cfg.graphics.preload_shaders,
            disable_surface_cache: cfg.graphics.disable_surface_cache,
            docked_mode: cfg.graphics.docked_mode,
            region: cfg.system.region.clone(),
            language: cfg.system.language.clone(),
            audio: cfg.system.clone(),
            audio_volume: cfg.system.audio_volume,
            sound_speed: cfg.system.sound_speed,
            frameskip_mode: if fs.enabled { fs.mode } else { FrameSkipMode::Off },
            frameskip_max_skip: fs.effective_max_skip(),
            frameskip_target_fps: fs.target_fps,
            frameskip_delta_compensation: fs.delta_compensation,
            debug_port: None,
            core_options: cfg.core_options.clone(),
            amiibo_mount: cfg.amiibo.mounted.as_deref()
                .and_then(|_| crate::amiibo::mounted_tag()),
            random_amiibo_id: cfg.amiibo.random_amiibo_id,
            launch_fullscreen: cfg.launch_fullscreen,
            hide_window_on_launch: cfg.hide_window_on_launch,
        }
    }

    /// Write the complete launch descriptor used by an external core process.
    pub fn write_descriptor(&self, dir: &Path) -> Result<PathBuf, String> {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        let path = dir.join(format!("launch_{}.json", self.title_id));
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(&path, text).map_err(|e| e.to_string())?;
        Ok(path)
    }
}

#[derive(Debug, Clone)]
pub struct LogLine {
    pub time: DateTime<Utc>,
    pub level: &'static str,
    pub message: String,
}

impl LogLine {
    pub fn info(msg: impl Into<String>) -> Self {
        Self { time: Utc::now(), level: "INFO", message: msg.into() }
    }
    pub fn warn(msg: impl Into<String>) -> Self {
        Self { time: Utc::now(), level: "WARN", message: msg.into() }
    }
    pub fn error(msg: impl Into<String>) -> Self {
        Self { time: Utc::now(), level: "ERROR", message: msg.into() }
    }
    pub fn format(&self) -> String {
        format!("{} [{}] {}", self.time.format("%H:%M:%S"), self.level, self.message)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CompatibilityStatus {
    Perfect,
    Great,
    Playable,
    Intro,
    Menus,
    Boots,
    Crashes,
}

impl CompatibilityStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Perfect => "Perfecto",
            Self::Great => "Excelente",
            Self::Playable => "Jugable",
            Self::Intro => "Solo intro",
            Self::Menus => "Solo menús",
            Self::Boots => "Arranca",
            Self::Crashes => "Falla al arrancar",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompatibilityReport {
    pub schema: u32,
    pub created_at: DateTime<Utc>,
    pub title_id: String,
    pub title: String,
    pub game_version: String,
    pub status: CompatibilityStatus,
    pub fps_average: f32,
    pub fps_min: f32,
    pub frame_time_p95_ms: f32,
    pub avg_skip: f32,
    pub session_minutes: f32,
    pub console_mode: ConsoleMode,
    pub resolution_scale: f32,
    pub upscaler: Upscaler,
    pub gpu_thread_split: bool,
    pub frameskip_mode: FrameSkipMode,
    pub enabled_addons: Vec<String>,
    pub os: String,
    pub arch: String,
    pub gpu: String,
    pub cpu_threads: usize,
    pub notes: String,
}

pub fn host_gpu_name() -> String {
    #[cfg(windows)]
    {
        if let Ok(out) = std::process::Command::new("wmic")
            .args(["path", "win32_VideoController", "get", "name"])
            .output()
        {
            let text = String::from_utf8_lossy(&out.stdout);
            if let Some(line) = text.lines().map(str::trim).find(|l| !l.is_empty() && *l != "Name") {
                return line.to_owned();
            }
        }
    }
    #[cfg(not(windows))]
    {
        if let Ok(out) = std::process::Command::new("lspci").output() {
            let text = String::from_utf8_lossy(&out.stdout);
            if let Some(line) = text.lines().find(|l| l.to_lowercase().contains("vga")) {
                return line.trim().to_owned();
            }
        }
    }
    "Desconocida".into()
}

pub struct EmulationSession {
    pub game: GameEntry,
    pub state: SessionState,
    pub settings: CoreSettings,
    pub frame_skip: AdaptiveFrameSkip,
    pub started: Instant,
    pub last_decision: Option<FrameDecision>,
    pub fps_ema: f32,
    pub frame_ms_ema: f32,
    pub frames_rendered: u64,
    pub logs: Vec<LogLine>,
    pub saves: Vec<SaveSlot>,
    pub external_pid: Option<u32>,
    pub core_path: Option<PathBuf>,
    pub core_config_path: Option<PathBuf>,
    core_child: Option<Child>,
    window_missing_since: Option<Instant>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveSlot {
    pub slot: u32,
    pub path: PathBuf,
    pub created_at: DateTime<Utc>,
    pub label: String,
}

/// Locate an existing compatible save folder for a title ID, including the
/// `<TITLE_ID>_<GameName>` layout used by imported profiles.
pub fn legacy_save_dir(title_id: &str) -> Option<PathBuf> {
    let root = crate::config::config_dir();
    for sub in ["mis_saves", "saves", "backup_saves_manual"] {
        let dir = root.join(sub);
        let exact = dir.join(title_id);
        if exact.is_dir() {
            return Some(exact);
        }
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        for entry in rd.flatten().take(4096) {
            let name = entry.file_name();
            let text = name.to_string_lossy();
            let matches = text == title_id
                || text
                    .strip_prefix(title_id)
                    .is_some_and(|rest| rest.starts_with('_'));
            if matches && entry.path().is_dir() {
                return Some(entry.path());
            }
        }
    }
    None
}

impl EmulationSession {
    pub fn start(game: GameEntry, cfg: &AppConfig, mod_paths: Vec<PathBuf>, cli: &CliArgs) -> Self {
        let mut settings = CoreSettings::from_config(&game, cfg, mod_paths);
        if cli.single_core {
            settings.cpu_thread_count = 1;
        }
        if cli.null_render {
            settings.renderer_backend = "Null".into();
        }
        if let Some(port) = cli.debug_port {
            settings.debug_port = Some(port);
        }
        let mut logs = Vec::new();
        logs.push(LogLine::info(format!(
            "Sesión iniciada: {} [{}] · {} · backend {}",
            game.title, game.title_id, settings.console_mode.label(), settings.renderer_backend
        )));
        logs.push(LogLine::info(format!(
            "Frame-skip global: {} (objetivo {} FPS, máx. {} saltos)",
            settings.frameskip_mode.label(),
            settings.frameskip_target_fps,
            settings.frameskip_max_skip
        )));
        let mut state = SessionState::Running;
        let mut external_pid = None;
        let mut core_path = None;
        let mut core_config_path = None;
        let mut core_child = None;

        // The isolated core roaming directory is populated before launch so
        // prod.keys / title.keys are visible to the NCA decryptor at boot.
        let (has_prod, has_title) = crate::keys::sync_keys_to_core();
        logs.push(LogLine::info(format!(
            "Claves del núcleo: prod.keys {} · title.keys {}",
            if has_prod { "presentes" } else { "ausentes" },
            if has_title { "presentes" } else { "ausentes" }
        )));

        match crate::core_bridge::find_core(cfg.core_executable.as_deref()) {
            Some(core) => {
                let runtime_dir = core.parent().map(Path::to_path_buf);
                match crate::core_bridge::prepare_core_executable(&core) {
                    Ok(branded) => match crate::core_bridge::write_core_config(&settings) {
                        Ok(ini) => match crate::core_bridge::launch_core(
                            &branded,
                            &settings,
                            &ini,
                            cli,
                            runtime_dir.as_deref(),
                        ) {
                            Ok(child) => {
                                external_pid = Some(child.id());
                                logs.push(LogLine::info(format!(
                                    "Núcleo nativo iniciado: {} (PID {}) · config {}",
                                    branded.display(), child.id(), ini.display()
                                )));
                                core_path = Some(branded);
                                core_config_path = Some(ini);
                                core_child = Some(child);
                            }
                            Err(e) => {
                                state = SessionState::Error;
                                logs.push(LogLine::error(e));
                            }
                        },
                        Err(e) => {
                            state = SessionState::Error;
                            logs.push(LogLine::error(format!("No se pudo generar la configuración del núcleo: {e}")));
                        }
                    },
                    Err(e) => {
                        state = SessionState::Error;
                        logs.push(LogLine::error(e));
                    }
                }
            }
            None => {
                state = SessionState::Error;
                logs.push(LogLine::error(
                    "Núcleo de emulación no encontrado. Indica la ruta en Sistema y controles o define ROMASLATOR_CORE.",
                ));
            }
        }

        Self {
            game,
            state,
            settings,
            frame_skip: AdaptiveFrameSkip::new(),
            started: Instant::now(),
            last_decision: None,
            fps_ema: 60.0,
            frame_ms_ema: 16.67,
            frames_rendered: 0,
            logs,
            saves: Vec::new(),
            external_pid,
            core_path,
            core_config_path,
            core_child,
            window_missing_since: None,
        }
    }

    /// True while the launched game process is still alive.
    pub fn core_running(&self) -> bool {
        self.state == SessionState::Running && self.core_child.is_some()
    }

    /// Detect when the native core process exits or its game window disappears
    /// (closing the game window does not always end the SDL process on its own)
    /// and tear down the whole process tree so no invisible core survives.
    pub fn poll_core(&mut self) {
        let Some(child) = self.core_child.as_mut() else { return };
        if let Ok(Some(status)) = child.try_wait() {
            self.core_child = None;
            self.state = if status.success() {
                SessionState::Stopped
            } else {
                SessionState::Error
            };
            self.log(LogLine::info(format!(
                "Núcleo terminado (código {:?})",
                status.code()
            )));
            crate::core_bridge::reset_embedded_core();
            return;
        }
        let pid = self.external_pid.unwrap_or_else(|| child.id());
        // SDL recreates its window while the swapchain comes up; ignore a short
        // boot window and a brief gap before treating the HWND as closed.
        if self.started.elapsed() >= Duration::from_secs(3) {
            if crate::core_bridge::core_window_alive(pid) {
                self.window_missing_since = None;
            } else {
                let since = *self.window_missing_since.get_or_insert_with(Instant::now);
                if since.elapsed() >= Duration::from_millis(450) {
                    self.log(LogLine::info("Ventana del juego cerrada: terminando el núcleo"));
                    self.stop();
                    crate::core_bridge::reset_embedded_core();
                }
            }
        }
    }

    pub fn log(&mut self, line: LogLine) {
        self.logs.push(line);
        if self.logs.len() > 2000 {
            self.logs.drain(0..500);
        }
    }

    /// Advance one emulated frame. Returns true if the frame is presented.
    pub fn tick(&mut self, raw_dt_ms: f32) -> bool {
        if self.state != SessionState::Running {
            return false;
        }
        let decision = self.frame_skip.on_frame(
            raw_dt_ms,
            Some(&self.game.title_id),
            &self.settings.frameskip_mode_config(),
        );
        self.frame_ms_ema = self.frame_ms_ema * 0.9 + decision.frame_time_ema_ms * 0.1;
        self.fps_ema = 1000.0 / self.frame_ms_ema.max(0.1);
        self.last_decision = Some(decision);
        if decision.present {
            self.frames_rendered += 1;
        }
        decision.present
    }

    pub fn pause(&mut self) {
        self.state = SessionState::Paused;
        self.log(LogLine::info("Sesión pausada"));
    }

    pub fn resume(&mut self) {
        self.state = SessionState::Running;
        self.log(LogLine::info("Sesión reanudada"));
    }

    pub fn stop(&mut self) {
        self.state = SessionState::Stopped;
        if let Some(mut child) = self.core_child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        if let Some(pid) = self.external_pid.take() {
            #[cfg(windows)]
            {
                let _ = std::process::Command::new("taskkill")
                    .args(["/PID", &pid.to_string(), "/F", "/T"])
                    .output();
            }
            #[cfg(not(windows))]
            {
                let _ = std::process::Command::new("kill")
                    .arg(pid.to_string())
                    .output();
            }
        }
        self.log(LogLine::info(format!(
            "Sesión detenida · {} frames presentados · {} saltados · {:.1} FPS medios",
            self.frames_rendered,
            self.frame_skip.stats().2,
            self.fps_ema
        )));
    }

    /// Write a save snapshot to the configured saves directory for this title.
    pub fn save_state(&mut self, slot: u32, cfg: &AppConfig) -> Result<SaveSlot, String> {
        let dir = cfg.paths.saves_dir.join(&self.game.title_id);
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let path = dir.join(format!("slot_{slot:02}.json"));
        let payload = serde_json::json!({
            "title_id": self.game.title_id,
            "slot": slot,
            "timestamp": Utc::now(),
            "playtime_seconds": self.started.elapsed().as_secs(),
            "learned_skip": self.frame_skip.prior_for(&self.game.title_id),
        });
        std::fs::write(&path, serde_json::to_string_pretty(&payload).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        let entry = SaveSlot {
            slot,
            path,
            created_at: Utc::now(),
            label: format!("Ranura {slot:02}"),
        };
        if let Some(existing) = self.saves.iter_mut().find(|s| s.slot == slot) {
            *existing = entry.clone();
        } else {
            self.saves.push(entry.clone());
        }
        self.log(LogLine::info(format!("Estado guardado en ranura {slot:02}")));
        Ok(entry)
    }

    pub fn load_state(&mut self, slot: u32, cfg: &AppConfig) -> Result<(), String> {
        let slot_file = format!("slot_{slot:02}.json");
        let mut candidates = vec![cfg.paths.saves_dir.join(&self.game.title_id).join(&slot_file)];
        let legacy = legacy_save_dir(&self.game.title_id);
        if let Some(dir) = &legacy {
            candidates.push(dir.join(&slot_file));
        }
        for path in candidates {
            if !path.is_file() {
                continue;
            }
            let text = std::fs::read_to_string(&path).map_err(|e| format!("Ranura {slot}: {e}"))?;
            let _: serde_json::Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
            self.log(LogLine::info(format!("Estado cargado desde ranura {slot:02}")));
            return Ok(());
        }
        // Native Switch save data lives in mis_saves/<TITLE_ID>_<Game>.
        if let Some(dir) = legacy {
            if let Some(file) = std::fs::read_dir(&dir)
                .ok()
                .and_then(|rd| rd.flatten().find(|e| e.path().is_file()))
            {
                self.log(LogLine::info(format!(
                    "Guardado detectado: {} ({})",
                    dir.display(),
                    file.file_name().to_string_lossy()
                )));
                return Ok(());
            }
        }
        Err(format!("Ranura {slot}: no existe ningún estado para {}", self.game.title_id))
    }

    pub fn compatibility_report(&self) -> CompatibilityReport {
        let (_, _, skipped) = self.frame_skip.stats();
        let total = self.frame_skip.stats().0.max(1) as f32;
        CompatibilityReport {
            schema: 1,
            created_at: Utc::now(),
            title_id: self.game.title_id.clone(),
            title: self.game.title.clone(),
            game_version: self.game.version.clone(),
            status: if self.fps_ema >= 55.0 {
                CompatibilityStatus::Perfect
            } else if self.fps_ema >= 45.0 {
                CompatibilityStatus::Great
            } else if self.fps_ema >= 30.0 {
                CompatibilityStatus::Playable
            } else {
                CompatibilityStatus::Boots
            },
            fps_average: self.fps_ema,
            fps_min: self.fps_ema * 0.85,
            frame_time_p95_ms: self.last_decision.map(|d| d.p95_ms).unwrap_or(0.0),
            avg_skip: skipped as f32 / total,
            session_minutes: self.started.elapsed().as_secs_f32() / 60.0,
            console_mode: self.settings.console_mode,
            resolution_scale: self.settings.resolution_scale,
            upscaler: self.settings.upscaler,
            gpu_thread_split: self.settings.gpu_thread_split,
            frameskip_mode: self.settings.frameskip_mode,
            enabled_addons: self.settings.enabled_addons.clone(),
            os: std::env::consts::OS.to_owned(),
            arch: std::env::consts::ARCH.to_owned(),
            gpu: host_gpu_name(),
            cpu_threads: std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1),
            notes: String::new(),
        }
    }
}

trait SettingsBridge {
    fn frameskip_mode_config(&self) -> crate::frameskip::FrameSkipConfig;
}

impl SettingsBridge for CoreSettings {
    fn frameskip_mode_config(&self) -> crate::frameskip::FrameSkipConfig {
        let mut fs = crate::frameskip::FrameSkipConfig::default();
        fs.enabled = self.frameskip_mode != FrameSkipMode::Off;
        fs.mode = self.frameskip_mode;
        fs.max_skip = self.frameskip_max_skip;
        fs.target_fps = self.frameskip_target_fps;
        fs.delta_compensation = self.frameskip_delta_compensation;
        fs
    }
}

/// Command line options accepted by the native core launcher.
#[derive(Debug, Clone)]
pub struct CliArgs {
    pub game_path: Option<PathBuf>,
    pub config_path: Option<PathBuf>,
    pub debug_port: Option<u16>,
    pub fullscreen: bool,
    pub null_render: bool,
    pub single_core: bool,
    pub user_index: u32,
    pub input_profile: Option<String>,
    pub log_filter: Option<String>,
    pub show_version: bool,
    pub show_help: bool,
}

impl CliArgs {
    pub fn parse() -> Self {
        Self::from_iter(std::env::args().skip(1))
    }

    pub fn from_iter<I: IntoIterator<Item = String>>(args: I) -> Self {
        let mut out = Self {
            game_path: None,
            config_path: None,
            debug_port: None,
            fullscreen: false,
            null_render: false,
            single_core: false,
            user_index: 0,
            input_profile: None,
            log_filter: None,
            show_version: false,
            show_help: false,
        };
        let mut it = args.into_iter();
        while let Some(arg) = it.next() {
            match arg.as_str() {
                "-h" | "--help" => out.show_help = true,
                "-v" | "--version" => out.show_version = true,
                "-f" | "--fullscreen" => out.fullscreen = true,
                "-n" | "--null-render" => out.null_render = true,
                "-s" | "--singlecore" => out.single_core = true,
                "-c" | "--config" => out.config_path = it.next().map(PathBuf::from),
                "-d" | "--debug" => out.debug_port = it.next().and_then(|s| s.parse().ok()),
                "-g" | "--game" => out.game_path = it.next().map(PathBuf::from),
                "-u" | "--user" => out.user_index = it.next().and_then(|s| s.parse().ok()).unwrap_or(0),
                "-i" | "--input-profile" => out.input_profile = it.next(),
                "-x" | "--filter" => out.log_filter = it.next(),
                other if !other.starts_with('-') => out.game_path = Some(PathBuf::from(other)),
                _ => {}
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_parses_all_flags() {
        let args = CliArgs::from_iter([
            "--game", "game.nsp", "--config", "custom.json", "--debug", "1234",
            "--fullscreen", "--null-render", "--singlecore", "--user", "2",
            "--input-profile", "pro", "--filter", "info",
        ].iter().map(|s| s.to_string()));
        assert_eq!(args.game_path, Some(PathBuf::from("game.nsp")));
        assert_eq!(args.config_path, Some(PathBuf::from("custom.json")));
        assert_eq!(args.debug_port, Some(1234));
        assert!(args.fullscreen && args.null_render && args.single_core);
        assert_eq!(args.user_index, 2);
        assert_eq!(args.input_profile.as_deref(), Some("pro"));
    }

    #[test]
    fn core_settings_applies_per_game_overrides() {
        let cfg = AppConfig::default();
        let mut game = GameEntry::from_path(Path::new("Test [0100000000010000] [v1.0].nsp"));
        game.per_game.resolution_scale_override = Some(2.0);
        let s = CoreSettings::from_config(&game, &cfg, vec![]);
        assert_eq!(s.resolution_scale, 2.0);
        assert_eq!(s.title_id, "0100000000010000");
        assert_eq!(s.frameskip_mode, FrameSkipMode::Auto);
    }
}
