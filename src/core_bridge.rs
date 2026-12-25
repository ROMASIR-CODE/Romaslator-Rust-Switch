//! Bridge to the native Switch 1 / Switch 2 emulation core.
//!
//! Romaslator owns the library, UI, themes, wallpapers, Mod Store, profile import,
//! full option catalogue, Amiibo vault and adaptive frame-skip telemetry. Guest
//! CPU/GPU execution is delegated to a core process launched with
//! `-c <generated ini> -g <game>`, where the INI merges the imported global
//! profile, Romaslator's settings, the full option catalogue and per-title
//! overrides.

use crate::config::{config_dir, SystemConfig};
use crate::emulation::{CliArgs, CoreSettings};
#[cfg(windows)]
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
#[cfg(windows)]
use std::sync::{mpsc, Mutex, OnceLock};

/// Last FPS value observed in the core's own window caption before retitling.
pub static LAST_CORE_FPS: AtomicU32 = AtomicU32::new(0);

#[cfg(windows)]
static GAME_FULLSCREEN: AtomicBool = AtomicBool::new(false);
static MAXIMIZE_PENDING: AtomicBool = AtomicBool::new(false);

#[cfg(windows)]
static SAVED_WINDOW: Mutex<Option<([i32; 4], i32, i32)>> = Mutex::new(None);

#[cfg(windows)]
static HOOK_TX: OnceLock<Mutex<Option<mpsc::Sender<Hotkey>>>> = OnceLock::new();

/// Global hotkeys captured while a game session owns the keyboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hotkey {
    Fullscreen,
    Bar,
    Mute,
    VolumeUp,
    VolumeDown,
}

/// Locate a usable native core, preferring explicit configuration over discovery.
pub fn find_core(core_executable: Option<&Path>) -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(p) = core_executable {
        candidates.push(p.to_path_buf());
    }
    if let Some(p) = std::env::var_os("ROMASLATOR_CORE") {
        candidates.push(PathBuf::from(p));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            for name in ["romaslator-core.exe", "eden-cli.exe"] {
                candidates.push(dir.join(name));
            }
        }
    }
    if let Some(home) = dirs::home_dir() {
        candidates.push(home.join("Games/Switch/eden-cli.exe"));
    }
    candidates.push(PathBuf::from(r"C:\Games\Switch\eden-cli.exe"));
    if let Some(pf) = std::env::var_os("ProgramFiles") {
        let pf = PathBuf::from(pf);
        candidates.push(pf.join("Lichii/eden-cli.exe"));
        candidates.push(pf.join("Eden/eden-cli.exe"));
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        let local = PathBuf::from(local);
        candidates.push(local.join("Programs/Lichii/eden-cli.exe"));
        candidates.push(local.join("Programs/Eden/eden-cli.exe"));
    }
    candidates.into_iter().find(|p| p.is_file())
}

pub fn lichii_profile_dir() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join("lichii"))
}

fn read_ini_lines(path: &Path) -> Option<Vec<String>> {
    std::fs::read_to_string(path).ok().map(|text| {
        text.lines()
            .map(|l| l.trim_end_matches('\r').to_owned())
            .collect()
    })
}

/// Start from the imported `sdl2-config.ini` and overlay every effective key in
/// `qt-config.ini` so all GUI-configured settings carry into the native core.
pub fn base_config_lines() -> Vec<String> {
    let mut paths: Vec<PathBuf> = Vec::new();
    if let Some(l) = lichii_profile_dir() {
        paths.push(l.join("config/sdl2-config.ini"));
    }
    paths.push(config_dir().join("config/sdl2-config.ini"));
    paths.push(config_dir().join("sdl2-config.ini"));
    let mut lines = paths.iter().find_map(|p| read_ini_lines(p)).unwrap_or_default();

    let mut qt_paths: Vec<PathBuf> = Vec::new();
    if let Some(l) = lichii_profile_dir() {
        qt_paths.push(l.join("config/qt-config.ini"));
    }
    qt_paths.push(config_dir().join("config/qt-config.ini"));
    if let Some(qt) = qt_paths.iter().find_map(|p| read_ini_lines(p)) {
        let mut section = String::new();
        for raw in &qt {
            let line = raw.trim();
            if line.starts_with('[') && line.ends_with(']') {
                section = line[1..line.len() - 1].to_owned();
                continue;
            }
            if section.eq_ignore_ascii_case("UI") || !line.contains('=') {
                continue;
            }
            if line.contains("\\default=") || line.contains("\\use_global=") {
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                let key = k.trim();
                if !key.is_empty() && !key.contains('\\') {
                    set_ini_value(&mut lines, &section, key, v.trim());
                }
            }
        }
    }
    lines
}

/// Set `key=value` inside `section`, forcing `key\default=false` so the core
/// honours the value even when the paired default flag was true.
pub fn set_ini_value(lines: &mut Vec<String>, section: &str, key: &str, value: &str) {
    let header = format!("[{section}]");
    let Some(start) = lines.iter().position(|l| l.trim() == header) else {
        lines.push(String::new());
        lines.push(header);
        lines.push(format!("{key}={value}"));
        return;
    };
    let end = lines[start + 1..]
        .iter()
        .position(|l| l.trim_start().starts_with('['))
        .map(|i| start + 1 + i)
        .unwrap_or(lines.len());
    let prefix = format!("{key}=");
    let default_prefix = format!("{key}\\default=");
    let mut found = false;
    let mut default_pos = None;
    for i in start + 1..end {
        let line = lines[i].trim();
        if line.starts_with(&prefix) {
            lines[i] = format!("{key}={value}");
            found = true;
        } else if line.starts_with(&default_prefix) {
            default_pos = Some(i);
        }
    }
    if found {
        if let Some(i) = default_pos {
            lines[i] = format!("{key}\\default=false");
        }
    } else if let Some(i) = default_pos {
        lines[i] = format!("{key}\\default=false");
        lines.insert(i + 1, format!("{key}={value}"));
    } else {
        lines.insert(end, format!("{key}={value}"));
    }
}

fn find_ini_value(text: &str, section: &str, key: &str) -> Option<String> {
    let header = format!("[{section}]");
    let mut inside = false;
    let prefix = format!("{key}=");
    for raw in text.lines() {
        let line = raw.trim();
        if line.starts_with('[') && line.ends_with(']') {
            inside = line.eq_ignore_ascii_case(&header);
            continue;
        }
        if inside {
            if let Some(rest) = line.strip_prefix(&prefix) {
                return Some(rest.to_owned());
            }
        }
    }
    None
}

/// Merge Lichii's `config\custom\<TITLE_ID>.ini` non-global overrides on top.
fn apply_title_overrides(lines: &mut Vec<String>, title_id: &str) -> usize {
    let Some(profile) = lichii_profile_dir() else { return 0 };
    let custom = profile.join("config/custom").join(format!("{title_id}.ini"));
    let Ok(text) = std::fs::read_to_string(custom) else { return 0 };
    let mut section = String::new();
    let mut overrides: Vec<(String, String)> = Vec::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.starts_with('[') && line.ends_with(']') {
            section = line[1..line.len() - 1].to_owned();
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            if let Some(key) = k.strip_suffix("\\use_global") {
                if v.trim().eq_ignore_ascii_case("false") {
                    overrides.push((section.clone(), key.to_owned()));
                }
            }
        }
    }
    let mut applied = 0;
    for (sec, key) in overrides {
        if sec.eq_ignore_ascii_case("UI") {
            continue;
        }
        if let Some(val) = find_ini_value(&text, &sec, &key) {
            set_ini_value(lines, &sec, &key, &val);
            applied += 1;
        }
    }
    applied
}

fn map_language(lang: &str) -> u32 {
    match lang.to_lowercase().as_str() {
        "español" | "espanol" | "spanish" => 1,
        "français" | "frances" | "french" => 2,
        "deutsch" | "german" => 3,
        "italiano" | "italian" => 4,
        "português" | "portugues" | "portuguese" => 5,
        "日本語" | "japanese" => 0,
        _ => 0,
    }
}

fn map_region(region: &str) -> u32 {
    match region.to_lowercase().as_str() {
        "usa" | "américa" | "america" | "norteamérica" | "north america" => 0,
        "japón" | "japon" | "japan" => 2,
        _ => 1,
    }
}

fn backend_id(name: &str) -> u32 {
    match name.to_lowercase().as_str() {
        "opengl" => 0,
        "d3d12" | "direct3d12" => 2,
        "null" => 3,
        _ => 1, // Vulkan
    }
}

fn aa_id(name: &str) -> Option<u32> {
    match name.to_lowercase().as_str() {
        "auto" => None,
        "no aa" | "off" => Some(0),
        "fxaa" => Some(1),
        "smaa" => Some(2),
        _ => None,
    }
}

fn forward_slashes(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "/")
}

/// Apply Romaslator's owned audio keys after all profile/option/override merges,
/// so nothing can silently force the Null sink or mute the game.
pub fn apply_audio_settings(lines: &mut Vec<String>, audio: &SystemConfig) {
    let volume = (audio.audio_volume * 100.0).round().clamp(0.0, 100.0) as u32;
    let device = if audio.audio_device.trim().is_empty() {
        "auto"
    } else {
        audio.audio_device.trim()
    };
    set_ini_value(lines, "Audio", "output_engine", &audio.audio_engine_id().to_string());
    set_ini_value(lines, "Audio", "output_device", device);
    set_ini_value(lines, "Audio", "input_device", "auto");
    set_ini_value(lines, "Audio", "volume", &volume.to_string());
    set_ini_value(lines, "Audio", "audio_muted", &audio.effective_audio_muted().to_string());
    set_ini_value(lines, "Audio", "muteWhenInBackground", &audio.mute_when_in_background.to_string());
    // No interface sound effects on open or button presses; game audio stays untouched.
    let _ = audio.system_sound_index;
    set_ini_value(lines, "System", "sound_index", "0");
}

/// Generate the core INI that merges the imported profile, Romaslator's global
/// settings, the full option catalogue and the title's custom overrides.
pub fn write_core_config(settings: &CoreSettings) -> Result<PathBuf, String> {
    let mut lines = base_config_lines();

    // --- Renderer ---
    set_ini_value(&mut lines, "Renderer", "backend", &backend_id(&settings.renderer_backend).to_string());
    set_ini_value(&mut lines, "Renderer", "fps_limit", &settings.fps_limit.to_string());
    set_ini_value(&mut lines, "Renderer", "use_vsync", if settings.vsync { "0" } else { "2" });
    set_ini_value(&mut lines, "Renderer", "frame_gen", &(settings.frame_generation > 1).to_string());
    set_ini_value(&mut lines, "Renderer", "frame_gen_multiplier", &settings.frame_generation.max(1).to_string());
    set_ini_value(&mut lines, "Renderer", "hdr_mode", &u32::from(settings.hdr).to_string());
    set_ini_value(&mut lines, "Renderer", "hdr_swapchain", &u32::from(settings.hdr).to_string());
    set_ini_value(&mut lines, "Renderer", "use_asynchronous_shaders", &settings.async_shader_compilation.to_string());
    set_ini_value(&mut lines, "Renderer", "use_disk_shader_cache", &settings.shader_cache.to_string());
    set_ini_value(&mut lines, "Renderer", "use_vulkan_driver_pipeline_cache", &settings.pipeline_cache.to_string());
    set_ini_value(&mut lines, "Renderer", "pin_gpu_threads", &settings.gpu_thread_split.to_string());
    set_ini_value(&mut lines, "Renderer", "max_anisotropy", &settings.anisotropic_filtering.to_string());
    set_ini_value(&mut lines, "Renderer", "async_presentation", "true");
    set_ini_value(&mut lines, "Renderer", "use_asynchronous_gpu_emulation", "true");
    set_ini_value(&mut lines, "Renderer", "nx2_frame_rate_limit", &settings.fps_limit.clamp(30, 144).to_string());
    if let Some(aa) = aa_id(&settings.anti_aliasing) {
        set_ini_value(&mut lines, "Renderer", "anti_aliasing", &aa.to_string());
    }
    // Texture/upscaling filter: map the UI selection to the core scaling_filter enum.
    let scaling_filter = match settings.texture_filter.trim().to_lowercase().as_str() {
        "nearest" | "mǭs cercano" | "mas cercano" => 0,
        "bilinear" | "bilineal" => 1,
        "bicubic" | "bicǧbico" | "bicubico" => 2,
        "gaussian" | "gaussiano" => 3,
        "lanczos" => 4,
        "scaleforce" => 5,
        "fsr" => 6,
        "area" | "ǭrea" => 7,
        "mmpx" => 12,
        "sgsr" => 13,
        "sgsr edge" => 14,
        "fsr 3" => 15,
        _ => 1, // Bilineal por defecto: estable y sin artefactos de textura
    };
    set_ini_value(&mut lines, "Renderer", "scaling_filter", &scaling_filter.to_string());
    // ASTC texture decode/recompression: valores estables para evitar artefactos.
    set_ini_value(&mut lines, "Renderer", "accelerate_astc", "1");
    set_ini_value(&mut lines, "Renderer", "astc_recompression", "2");
    set_ini_value(&mut lines, "Renderer", "use_reactive_flushing", "true");
    set_ini_value(&mut lines, "Renderer", "use_video_framerate", "false");
    // Internal resolution scale: the core uses an integer preset index.
    // Index matches RESOLUTION: 0=0.25x,1=0.5x,2=0.75x,3=1x,4=1.25x,5=1.5x,6=2x,7=3x,8=4x,9=5x,10=6x,11=7x,12=8x
    let res_idx = match () {
        _ if (settings.resolution_scale - 0.25).abs() < 0.01 => Some("0"),
        _ if (settings.resolution_scale - 0.5).abs() < 0.01 => Some("1"),
        _ if (settings.resolution_scale - 0.75).abs() < 0.01 => Some("2"),
        _ if (settings.resolution_scale - 1.0).abs() < 0.01 => Some("3"),
        _ if (settings.resolution_scale - 1.25).abs() < 0.01 => Some("4"),
        _ if (settings.resolution_scale - 1.5).abs() < 0.01 => Some("5"),
        _ if (settings.resolution_scale - 2.0).abs() < 0.01 => Some("6"),
        _ if (settings.resolution_scale - 3.0).abs() < 0.01 => Some("7"),
        _ if (settings.resolution_scale - 4.0).abs() < 0.01 => Some("8"),
        _ if (settings.resolution_scale - 5.0).abs() < 0.01 => Some("9"),
        _ if (settings.resolution_scale - 6.0).abs() < 0.01 => Some("10"),
        _ if (settings.resolution_scale - 7.0).abs() < 0.01 => Some("11"),
        _ if (settings.resolution_scale - 8.0).abs() < 0.01 => Some("12"),
        _ => None,
    };
    if let Some(idx) = res_idx {
        set_ini_value(&mut lines, "Renderer", "resolution_setup", idx);
    }

    // --- Core / CPU ---
    set_ini_value(&mut lines, "Core", "use_multi_core", &(settings.cpu_thread_count > 1).to_string());
    set_ini_value(&mut lines, "Core", "memory_layout_mode", "0");
    set_ini_value(&mut lines, "Core", "use_speed_limit", "true");
    set_ini_value(&mut lines, "Core", "speed_limit", "100");
    set_ini_value(&mut lines, "Cpu", "cpu_backend", "0");
    set_ini_value(&mut lines, "Cpu", "cpu_accuracy", "0");
    set_ini_value(&mut lines, "Cpu", "cpuopt_fastmem", &settings.fastmem.to_string());
    set_ini_value(&mut lines, "Cpu", "cpuopt_unsafe_host_mmu", &settings.fastmem.to_string());
    set_ini_value(&mut lines, "Cpu", "cpuopt_unsafe_fastmem_check", &settings.fastmem.to_string());
    set_ini_value(&mut lines, "Cpu", "cpuopt_fastmem_exclusives", &settings.fastmem.to_string());
    set_ini_value(&mut lines, "Cpu", "cpuopt_fast_dispatcher", "true");
    set_ini_value(&mut lines, "Core", "sync_core_speed", "false");
    set_ini_value(&mut lines, "Core", "fast_cpu_time", "0");
    set_ini_value(&mut lines, "Core", "fast_gpu_time", "1");
    // Shader preload: when enabled, compile cached shaders before gameplay to
    // reduce stutter; async compilation stays enabled as fallback.
    let preload = settings.preload_shaders;
    set_ini_value(&mut lines, "Renderer", "precache_shaders", if preload { "2" } else { "0" });
    set_ini_value(&mut lines, "Renderer", "build_all_cached_shaders", &preload.to_string());

    // --- System ---
    set_ini_value(&mut lines, "System", "device_name", "Romaslator");
    set_ini_value(&mut lines, "System", "use_docked_mode", &u32::from(settings.docked_mode).to_string());
    set_ini_value(&mut lines, "System", "language_index", &map_language(&settings.language).to_string());
    set_ini_value(&mut lines, "System", "region_index", &map_region(&settings.region).to_string());
    set_ini_value(&mut lines, "System", "current_user", "0");

    // Reuse the imported NAND/load/dump folders when present so saves and
    // installed DLC stay available.
    let profile = lichii_profile_dir();
    let shared = |name: &str, fallback: PathBuf| -> String {
        let path = profile
            .as_ref()
            .map(|p| p.join(name))
            .filter(|p| p.is_dir())
            .unwrap_or(fallback);
        forward_slashes(&path)
    };
    set_ini_value(&mut lines, "Data%20Storage", "nand_directory", &shared("nand", settings.cache_dir.join("nand")));
    set_ini_value(&mut lines, "Data%20Storage", "sdmc_directory", &forward_slashes(&settings.sd_card_dir));
    set_ini_value(&mut lines, "Data%20Storage", "load_directory", &shared("load", settings.cache_dir.join("load")));
    set_ini_value(&mut lines, "Data%20Storage", "dump_directory", &shared("dump", settings.cache_dir.join("dump")));
    set_ini_value(&mut lines, "Data%20Storage", "tas_directory", &shared("tas", settings.cache_dir.join("tas")));
    set_ini_value(&mut lines, "Data%20Storage", "save_directory", &forward_slashes(&settings.saves_dir));
    set_ini_value(&mut lines, "Data%20Storage", "use_virtual_sd", "true");
    set_ini_value(&mut lines, "Data%20Storage", "ext_content_from_game_dirs", "true");

    // Explicitly edited options win over global Romaslator settings.
    crate::options::apply_options(&mut lines, &settings.core_options);

    // Precarga de shaders controlada por Romaslator (si esta habilitada).
    if settings.preload_shaders {
        set_ini_value(&mut lines, "Renderer", "precache_shaders", "2");
        set_ini_value(&mut lines, "Renderer", "build_all_cached_shaders", "true");
    }

    // Direct fullscreen launch: no window chrome, no prompt, no extra frontend.
    set_ini_value(&mut lines, "Renderer", "fullscreen_mode", "1");
    set_ini_value(&mut lines, "UI", "fullscreen", "true");
    set_ini_value(&mut lines, "UI", "showConsole", "false");
    set_ini_value(&mut lines, "UI", "show_fullscreen_hint", "false");
    set_ini_value(&mut lines, "UI", "pauseWhenInBackground", "false");

    // Amiibo: mirror the mounted NTAG215 dump where the core scans for tags and
    // apply the random-ID switch from the Amiibo panel.
    set_ini_value(&mut lines, "Controls", "random_amiibo_id", &settings.random_amiibo_id.to_string());
    if let Some(mounted) = settings.amiibo_mount.as_ref().and_then(|p| std::fs::read(p).ok()) {
        if let Some(profile) = lichii_profile_dir() {
            let target = profile.join("amiibo");
            if std::fs::create_dir_all(&target).is_ok() {
                let _ = std::fs::write(target.join("amiibo.bin"), &mounted);
            }
        }
    } else if let Some(profile) = lichii_profile_dir() {
        let _ = std::fs::remove_file(profile.join("amiibo/amiibo.bin"));
    }

    let overrides = apply_title_overrides(&mut lines, &settings.title_id);
    // Romaslator owns window/fullscreen geometry through Win32 so F11 can leave
    // fullscreen cleanly; the core's SDL3 fullscreen flag reasserts itself on
    // WM_STYLECHANGED and fights external restore attempts.
    set_ini_value(&mut lines, "Renderer", "fullscreen_mode", "0");
    set_ini_value(&mut lines, "UI", "fullscreen", "false");

    // Romaslator owns the final audio state: high-quality WASAPI/Cubeb output
    // and real volume, with interface sound effects disabled.
    apply_audio_settings(&mut lines, &settings.audio);

    if let Some(port) = settings.debug_port {
        set_ini_value(&mut lines, "Debugging", "use_gdbstub", "true");
        set_ini_value(&mut lines, "Debugging", "gdbstub_port", &port.to_string());
    }

    // Metadata echo for diagnostics without affecting core behaviour.
    set_ini_value(&mut lines, "Romaslator", "title_id", &settings.title_id);
    set_ini_value(&mut lines, "Romaslator", "renderer_backend", &settings.renderer_backend);
    set_ini_value(&mut lines, "Romaslator", "console_mode", settings.console_mode.label());
    set_ini_value(&mut lines, "Romaslator", "upscaler", settings.upscaler.label());
    set_ini_value(&mut lines, "Romaslator", "frame_skip", settings.frameskip_mode.label());
    set_ini_value(&mut lines, "Romaslator", "title_overrides", &overrides.to_string());

    std::fs::create_dir_all(&settings.cache_dir).map_err(|e| e.to_string())?;
    let path = settings.cache_dir.join("romaslator-core.ini");
    std::fs::write(&path, lines.join("\r\n") + "\r\n").map_err(|e| e.to_string())?;
    Ok(path)
}

/// Extract the live FPS number from a core caption such as `... | 58.4 FPS`.
pub fn parse_caption_fps(caption: &str) -> Option<u32> {
    let upper = caption.to_ascii_uppercase();
    let idx = upper.find("FPS")?;
    let prefix = caption[..idx].trim_end();
    let mut digits = String::new();
    let mut seen_sep = false;
    for ch in prefix.chars().rev() {
        if ch.is_ascii_digit() {
            digits.push(ch);
        } else if (ch == '.' || ch == ',') && !seen_sep {
            seen_sep = true;
            digits.push('.');
        } else if digits.is_empty() {
            continue;
        } else {
            break;
        }
    }
    let text: String = digits.chars().rev().collect();
    let text = text.trim_end_matches('.');
    if text.is_empty() {
        return None;
    }
    let fps = text.parse::<f32>().ok()?;
    (fps.is_finite() && fps >= 0.0).then_some(fps as u32)
}

#[cfg(windows)]
fn apply_romaslator_icon(hwnd: *mut std::ffi::c_void) {
    use std::os::windows::ffi::OsStrExt;
    use std::sync::OnceLock;
    type Hicon = *mut std::ffi::c_void;
    type Hwnd = *mut std::ffi::c_void;
    #[link(name = "shell32")]
    extern "system" {
        fn ExtractIconExW(lpszFile: *const u16, nIconIndex: i32, phiconLarge: *mut Hicon, phiconSmall: *mut Hicon, nIcons: u32) -> u32;
    }
    #[link(name = "user32")]
    extern "system" {
        fn SendMessageW(hWnd: Hwnd, Msg: u32, wParam: usize, lParam: isize) -> isize;
    }
    const WM_SETICON: u32 = 0x0080;
    const ICON_SMALL: usize = 0;
    const ICON_BIG: usize = 1;
    static ICONS: OnceLock<(usize, usize)> = OnceLock::new();
    let (large, small) = *ICONS.get_or_init(|| {
        let exe = match std::env::current_exe() { Ok(p) => p, Err(_) => return (0usize, 0usize) };
        let wide: Vec<u16> = exe.as_os_str().encode_wide().chain(Some(0)).collect();
        let mut large: Hicon = std::ptr::null_mut();
        let mut small: Hicon = std::ptr::null_mut();
        let n = unsafe { ExtractIconExW(wide.as_ptr(), 0, &mut large, &mut small, 1) };
        if n == 0 { return (0usize, 0usize); }
        (large as usize, small as usize)
    });
    if large == 0 && small == 0 { return; }
    unsafe {
        if large != 0 { SendMessageW(hwnd, WM_SETICON, ICON_BIG, large as isize); }
        if small != 0 { SendMessageW(hwnd, WM_SETICON, ICON_SMALL, small as isize); }
    }
}

#[cfg(not(windows))]
fn apply_romaslator_icon(_hwnd: *mut std::ffi::c_void) {}

/// Rewrite the visible game window title so no third-party brand appears on screen.
/// The core refreshes its caption with live FPS, so callers re-apply while running.
#[cfg(windows)]
pub fn retitle_core_window(pid: u32, title: &str) -> bool {
    use std::ffi::{c_int, c_void};
    use std::os::windows::ffi::OsStrExt;

    type Hwnd = *mut c_void;
    type EnumProc = unsafe extern "system" fn(Hwnd, isize) -> i32;

    #[link(name = "user32")]
    extern "system" {
        fn EnumWindows(lpEnumFunc: Option<EnumProc>, lParam: isize) -> i32;
        fn GetWindowThreadProcessId(hWnd: Hwnd, lpdwProcessId: *mut u32) -> u32;
        fn IsWindowVisible(hWnd: Hwnd) -> i32;
        fn GetWindowTextW(hWnd: Hwnd, lpString: *mut u16, nMaxCount: c_int) -> c_int;
        fn SetWindowTextW(hWnd: Hwnd, lpString: *const u16) -> i32;
    }

    struct State {
        pid: u32,
        wide: Vec<u16>,
        expected: String,
        done: bool,
    }

    unsafe extern "system" fn callback(hwnd: Hwnd, lparam: isize) -> i32 {
        let state = &mut *(lparam as *mut State);
        let mut owner = 0u32;
        GetWindowThreadProcessId(hwnd, &mut owner);
        if owner != state.pid || IsWindowVisible(hwnd) == 0 {
            return 1;
        }
        let mut buf = [0u16; 512];
        let len = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as c_int);
        if len == 0 {
            return 1;
        }
        let existing = String::from_utf16_lossy(&buf[..len as usize]);
        if let Some(fps) = parse_caption_fps(&existing) {
            if fps > 0 && fps < 1000 {
                LAST_CORE_FPS.store(fps, Ordering::Relaxed);
            }
        }
        apply_romaslator_icon(hwnd);
        if existing == state.expected {
            state.done = true;
            return 0;
        }
        if SetWindowTextW(hwnd, state.wide.as_ptr()) != 0 {
            state.done = true;
            return 0;
        }
        1
    }

    let mut state = State {
        pid,
        expected: title.to_owned(),
        wide: std::ffi::OsStr::new(title)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect(),
        done: false,
    };
    unsafe {
        EnumWindows(Some(callback), &mut state as *mut State as isize);
    }
    state.done
}

#[cfg(not(windows))]
pub fn retitle_core_window(_pid: u32, _title: &str) -> bool {
    false
}

#[cfg(windows)]
mod win {
    use std::ffi::{c_int, c_void, c_uint};

    pub type Hwnd = *mut c_void;
    pub type HInstance = *mut c_void;
    pub type HHook = *mut c_void;
    pub type Wparam = usize;
    pub type Lparam = isize;
    pub type Lresult = isize;
    pub type EnumProc = unsafe extern "system" fn(Hwnd, Lparam) -> c_int;
    pub type HookProc = unsafe extern "system" fn(c_int, Wparam, Lparam) -> Lresult;

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct Rect {
        pub left: i32,
        pub top: i32,
        pub right: i32,
        pub bottom: i32,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct MonitorInfoW {
        pub cb_size: c_uint,
        pub rc_monitor: Rect,
        pub rc_work: Rect,
        pub flags: c_uint,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct Point {
        pub x: i32,
        pub y: i32,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct Msg {
        pub hwnd: Hwnd,
        pub message: c_uint,
        pub w_param: Wparam,
        pub l_param: Lparam,
        pub time: c_uint,
        pub pt: Point,
        pub l_private: usize,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct KbdLlHookStruct {
        pub vk_code: c_uint,
        pub scan_code: c_uint,
        pub flags: c_uint,
        pub time: c_uint,
        pub dw_extra_info: usize,
    }

    #[link(name = "user32")]
    extern "system" {
        pub fn EnumWindows(lpEnumFunc: Option<EnumProc>, lParam: Lparam) -> c_int;
        pub fn GetWindowThreadProcessId(hWnd: Hwnd, lpdwProcessId: *mut u32) -> u32;
        pub fn IsWindowVisible(hWnd: Hwnd) -> c_int;
        pub fn IsZoomed(hWnd: Hwnd) -> c_int;
        pub fn GetWindowTextW(hWnd: Hwnd, lpString: *mut u16, nMaxCount: c_int) -> c_int;
        pub fn GetWindowRect(hWnd: Hwnd, lpRect: *mut Rect) -> c_int;
        pub fn SetWindowPos(
            hWnd: Hwnd,
            hWndInsertAfter: Hwnd,
            x: c_int,
            y: c_int,
            cx: c_int,
            cy: c_int,
            uFlags: c_uint,
        ) -> c_int;
        pub fn SetForegroundWindow(hWnd: Hwnd) -> c_int;
        pub fn MonitorFromWindow(hWnd: Hwnd, dwFlags: c_uint) -> Hwnd;
        pub fn GetMonitorInfoW(hMonitor: Hwnd, lpMonitorInfo: *mut MonitorInfoW) -> c_int;
        pub fn GetSystemMetrics(nIndex: c_int) -> c_int;
        pub fn SetWindowsHookExW(
            idHook: c_int,
            lpfn: Option<HookProc>,
            hmod: HInstance,
            dwThreadId: u32,
        ) -> HHook;
        pub fn CallNextHookEx(hhk: HHook, nCode: c_int, wParam: Wparam, lParam: Lparam) -> Lresult;
        pub fn UnhookWindowsHookEx(hhk: HHook) -> c_int;
        pub fn GetModuleHandleW(lpModuleName: *const u16) -> HInstance;
        pub fn GetCurrentThreadId() -> u32;
        pub fn GetMessageW(
            lpMsg: *mut Msg,
            hWnd: Hwnd,
            wMsgFilterMin: c_uint,
            wMsgFilterMax: c_uint,
        ) -> c_int;
        pub fn PostThreadMessageW(
            idThread: u32,
            msg: c_uint,
            wParam: Wparam,
            lParam: Lparam,
        ) -> c_int;
        pub fn GetAsyncKeyState(vKey: c_int) -> u16;
        pub fn ShowWindow(hWnd: Hwnd, nCmdShow: c_int) -> c_int;
    }
}

#[cfg(windows)]
fn find_game_hwnd(pid: u32) -> Option<win::Hwnd> {
    struct State {
        pid: u32,
        hwnd: Option<win::Hwnd>,
    }
    unsafe extern "system" fn callback(hwnd: win::Hwnd, lparam: win::Lparam) -> i32 {
        let state = &mut *(lparam as *mut State);
        let mut owner = 0u32;
        win::GetWindowThreadProcessId(hwnd, &mut owner);
        if owner != state.pid || win::IsWindowVisible(hwnd) == 0 {
            return 1;
        }
        // GetWindowTextW with a zero-length buffer returns 0 for foreign windows.
        let mut buf = [0u16; 512];
        if win::GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32) > 0 {
            state.hwnd = Some(hwnd);
            return 0;
        }
        1
    }
    let mut state = State { pid, hwnd: None };
    unsafe {
        win::EnumWindows(Some(callback), &mut state as *mut State as win::Lparam);
    }
    state.hwnd
}

/// Caption currently displayed by the core's visible window (contains live FPS).
#[cfg(windows)]
pub fn core_window_caption(pid: u32) -> Option<String> {
    let hwnd = find_game_hwnd(pid)?;
    let mut buf = [0u16; 512];
    let len = unsafe { win::GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
    if len == 0 { None } else { Some(String::from_utf16_lossy(&buf[..len as usize])) }
}

#[cfg(not(windows))]
pub fn core_window_caption(_pid: u32) -> Option<String> {
    None
}

/// Physical-pixel rectangle `[x, y, width, height]` of the game window.
#[cfg(windows)]
pub fn game_window_rect(pid: u32) -> Option<[f32; 4]> {
    let hwnd = find_game_hwnd(pid)?;
    let mut r = win::Rect::default();
    if unsafe { win::GetWindowRect(hwnd, &mut r) } == 0 {
        return None;
    }
    Some([
        r.left as f32,
        r.top as f32,
        (r.right - r.left).max(1) as f32,
        (r.bottom - r.top).max(1) as f32,
    ])
}

#[cfg(not(windows))]
pub fn game_window_rect(_pid: u32) -> Option<[f32; 4]> {
    None
}

/// Record that the core was launched directly into fullscreen so the first F11
/// drops it back to a normal window instead of re-applying the same fullscreen rect.
#[cfg(windows)]
pub fn mark_launched_fullscreen() {
    GAME_FULLSCREEN.store(true, Ordering::Relaxed);
    MAXIMIZE_PENDING.store(true, Ordering::Relaxed);
    if let Ok(mut guard) = SAVED_WINDOW.lock() {
        *guard = None;
    }
}

#[cfg(not(windows))]
pub fn mark_launched_fullscreen() {}

/// Maximise the freshly spawned core window once it becomes visible.
/// SDL3 can re-centre its window while the GPU swapchain comes up, so keep
/// re-applying SW_MAXIMIZE until Windows reports the window as zoomed.
#[cfg(windows)]
pub fn ensure_game_maximized(pid: u32) -> Option<[f32; 4]> {
    if !MAXIMIZE_PENDING.load(Ordering::Relaxed) {
        return None;
    }
    let hwnd = find_game_hwnd(pid)?;
    if unsafe { win::IsZoomed(hwnd) } != 0 {
        MAXIMIZE_PENDING.store(false, Ordering::Relaxed);
        return game_window_rect(pid);
    }
    unsafe {
        win::ShowWindow(hwnd, 3); // SW_MAXIMIZE
        win::SetForegroundWindow(hwnd);
    }
    game_window_rect(pid)
}

#[cfg(not(windows))]
pub fn ensure_game_maximized(_pid: u32) -> Option<[f32; 4]> {
    None
}

/// Switch the game window between monitor-filling maximise and a centred
/// restored window, without altering its Win32 styles.
/// Returns the new `[x, y, width, height]` in physical pixels for overlay sync.
#[cfg(windows)]
pub fn toggle_game_fullscreen(pid: u32) -> Option<[f32; 4]> {
    const HWND_NOTOPMOST: win::Hwnd = (-2isize) as win::Hwnd;
    const SWP_NOZORDER: u32 = 0x0004;
    const SWP_SHOWWINDOW: u32 = 0x0040;
    // Suppress WM_WINDOWPOSCHANGING: SDL3 otherwise snaps the window back to
    // its configured client size on the next frame.
    const SWP_NOSENDCHANGING: u32 = 0x0400;
    const MONITOR_DEFAULTTONEAREST: u32 = 2;

    let hwnd = find_game_hwnd(pid)?;
    let mut rect = win::Rect::default();
    unsafe { win::GetWindowRect(hwnd, &mut rect) };

    if GAME_FULLSCREEN.load(Ordering::Relaxed) {
        GAME_FULLSCREEN.store(false, Ordering::Relaxed);
        MAXIMIZE_PENDING.store(false, Ordering::Relaxed);
        let saved = SAVED_WINDOW.lock().ok().and_then(|mut g| g.take())
            .filter(|([x, y, w, h], _, _)| *w > 200 && *h > 200 && *x > -10_000 && *y > -10_000);
        let (x, y, w, h) = saved.map(|([x, y, w, h], _, _)| (x, y, w, h)).unwrap_or_else(|| {
            let monitor = unsafe { win::MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
            let mut info = win::MonitorInfoW {
                cb_size: std::mem::size_of::<win::MonitorInfoW>() as u32,
                ..unsafe { std::mem::zeroed() }
            };
            let (mx, my, mw, mh) = if unsafe { win::GetMonitorInfoW(monitor, &mut info) } != 0 {
                let m = info.rc_monitor;
                (m.left, m.top, m.right - m.left, m.bottom - m.top)
            } else {
                (0, 0, unsafe { win::GetSystemMetrics(0) }, unsafe { win::GetSystemMetrics(1) })
            };
            let w = ((mw * 76) / 100).min(1600).max(640);
            let h = ((mh * 76) / 100).min(900).max(360);
            (mx + (mw - w) / 2, my + (mh - h) / 2, w, h)
        });
        unsafe {
            win::ShowWindow(hwnd, 9); // SW_RESTORE
            win::SetWindowPos(
                hwnd,
                HWND_NOTOPMOST,
                x,
                y,
                w,
                h,
                SWP_NOZORDER | SWP_SHOWWINDOW | SWP_NOSENDCHANGING,
            );
            win::SetForegroundWindow(hwnd);
        }
        Some([x as f32, y as f32, w.max(1) as f32, h.max(1) as f32])
    } else {
        if let Ok(mut guard) = SAVED_WINDOW.lock() {
            *guard = Some(([rect.left, rect.top, rect.right - rect.left, rect.bottom - rect.top], 0, 0));
        }
        unsafe {
            win::ShowWindow(hwnd, 3); // SW_MAXIMIZE
            win::SetForegroundWindow(hwnd);
        }
        GAME_FULLSCREEN.store(true, Ordering::Relaxed);
        MAXIMIZE_PENDING.store(true, Ordering::Relaxed);
        game_window_rect(pid)
    }
}

#[cfg(not(windows))]
pub fn toggle_game_fullscreen(_pid: u32) -> Option<[f32; 4]> {
    None
}

/// Keep the Romaslator window above the game window while the emulation bar is active.
#[cfg(windows)]
pub fn make_self_topmost() {
    type Hwnd = *mut std::ffi::c_void;
    type EnumProc = unsafe extern "system" fn(Hwnd, isize) -> i32;
    #[link(name = "user32")]
    extern "system" {
        fn EnumWindows(lpEnumFunc: Option<EnumProc>, lParam: isize) -> i32;
        fn GetWindowThreadProcessId(hWnd: Hwnd, lpdwProcessId: *mut u32) -> u32;
        fn IsWindowVisible(hWnd: Hwnd) -> i32;
        fn SetWindowPos(hWnd: Hwnd, hWndInsertAfter: Hwnd, X: i32, Y: i32, cx: i32, cy: i32, uFlags: u32) -> i32;
    }
    const HWND_TOPMOST: Hwnd = (-1isize) as Hwnd;
    const SWP_NOMOVE: u32 = 0x0002;
    const SWP_NOSIZE: u32 = 0x0001;
    const SWP_NOACTIVATE: u32 = 0x0010;
    struct State { pid: u32 }
    unsafe extern "system" fn cb(hwnd: Hwnd, lparam: isize) -> i32 {
        let state = &mut *(lparam as *mut State);
        let mut owner = 0u32;
        GetWindowThreadProcessId(hwnd, &mut owner);
        if owner == state.pid && IsWindowVisible(hwnd) != 0 {
            SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
        }
        1
    }
    let mut state = State { pid: std::process::id() };
    unsafe { EnumWindows(Some(cb), &mut state as *mut State as isize); }
}

#[cfg(not(windows))]
pub fn make_self_topmost() {}

#[cfg(windows)]
pub fn reset_fullscreen_state() {
    GAME_FULLSCREEN.store(false, Ordering::Relaxed);
    MAXIMIZE_PENDING.store(false, Ordering::Relaxed);
    if let Ok(mut guard) = SAVED_WINDOW.lock() {
        *guard = None;
    }
}

#[cfg(not(windows))]
pub fn reset_fullscreen_state() {}

/// Keeps the freshly launched core window maximised and free of third-party
/// branding from a dedicated thread. eframe can sit between repaints for over a
/// second during boot, so Win32 window work cannot wait on the UI event loop.
#[cfg(windows)]
pub struct BootWatcher {
    wake: mpsc::Sender<()>,
    thread: Option<std::thread::JoinHandle<()>>,
}

#[cfg(windows)]
impl BootWatcher {
    pub fn install(pid: u32, title: String) -> Self {
        let (wake, rx) = mpsc::channel::<()>();
        let thread = std::thread::spawn(move || {
            let boot_end = std::time::Instant::now() + std::time::Duration::from_millis(2500);
            loop {
                // Retitle first: SW_MAXIMIZE can block until the core pumps
                // messages, which is exactly when branding must already be gone.
                let _ = retitle_core_window(pid, &title);
                let _ = ensure_game_maximized(pid);
                let interval = if std::time::Instant::now() < boot_end {
                    std::time::Duration::from_millis(20)
                } else {
                    std::time::Duration::from_millis(80)
                };
                match rx.recv_timeout(interval) {
                    Ok(()) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                }
            }
        });
        Self { wake, thread: Some(thread) }
    }
}

#[cfg(windows)]
impl Drop for BootWatcher {
    fn drop(&mut self) {
        let _ = self.wake.send(());
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

#[cfg(not(windows))]
pub struct BootWatcher;

#[cfg(not(windows))]
impl BootWatcher {
    pub fn install(_pid: u32, _title: String) -> Self {
        Self
    }
}

/// Global low-level keyboard watcher delivering a signal on every F11 press,
/// even when the game window holds keyboard focus.
#[cfg(windows)]
pub struct F11Watcher {
    stop: std::sync::Arc<AtomicBool>,
    thread_id: std::sync::Arc<AtomicU32>,
    pub events: mpsc::Receiver<Hotkey>,
    thread: Option<std::thread::JoinHandle<()>>,
}

#[cfg(windows)]
impl F11Watcher {
    pub fn install() -> Option<Self> {
        const WH_KEYBOARD_LL: i32 = 13;
        const HC_ACTION: i32 = 0;
        const WM_KEYDOWN: usize = 0x0100;
        const WM_SYSKEYDOWN: usize = 0x0104;
        const VK_F11: u32 = 0x7A;
        const VK_CONTROL: i32 = 0x11;
        const VK_M: u32 = 0x4D;
        const VK_OEM_MINUS: u32 = 0xBD;
        const VK_OEM_PLUS: u32 = 0xBB;
        const VK_SUBTRACT: u32 = 0x6D;
        const VK_ADD: u32 = 0x6B;

        let (tx, rx) = mpsc::channel();
        let slot = HOOK_TX.get_or_init(|| Mutex::new(None));
        *slot.lock().ok()? = Some(tx);
        let stop = std::sync::Arc::new(AtomicBool::new(false));
        let thread_id = std::sync::Arc::new(AtomicU32::new(0));
        let stop_t = stop.clone();
        let tid_t = thread_id.clone();

        unsafe extern "system" fn proc(code: i32, wparam: usize, lparam: isize) -> isize {
            if code == HC_ACTION && (wparam == WM_KEYDOWN || wparam == WM_SYSKEYDOWN) {
                let info = &*(lparam as *const win::KbdLlHookStruct);
                if info.vk_code == VK_F11 {
                    let hotkey = if win::GetAsyncKeyState(VK_CONTROL) & 0x8000 != 0 {
                        Hotkey::Bar
                    } else {
                        Hotkey::Fullscreen
                    };
                    if let Some(slot) = HOOK_TX.get() {
                        if let Ok(guard) = slot.lock() {
                            if let Some(tx) = guard.as_ref() {
                                let _ = tx.send(hotkey);
                            }
                        }
                    }
                    return 1;
                }
                if win::GetAsyncKeyState(VK_CONTROL) & 0x8000 != 0 {
                    let hotkey = match info.vk_code {
                        VK_M => Some(Hotkey::Mute),
                        VK_OEM_MINUS | VK_SUBTRACT => Some(Hotkey::VolumeDown),
                        VK_OEM_PLUS | VK_ADD => Some(Hotkey::VolumeUp),
                        _ => None,
                    };
                    if let Some(hotkey) = hotkey {
                        if let Some(slot) = HOOK_TX.get() {
                            if let Ok(guard) = slot.lock() {
                                if let Some(tx) = guard.as_ref() {
                                    let _ = tx.send(hotkey);
                                }
                            }
                        }
                        return 1;
                    }
                }
            }
            win::CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam)
        }

        let thread = std::thread::spawn(move || {
            tid_t.store(unsafe { win::GetCurrentThreadId() }, Ordering::Release);
            let hook = unsafe {
                win::SetWindowsHookExW(
                    WH_KEYBOARD_LL,
                    Some(proc),
                    win::GetModuleHandleW(std::ptr::null()),
                    0,
                )
            };
            if hook.is_null() {
                return;
            }
            let mut msg = win::Msg::default();
            while !stop_t.load(Ordering::Acquire) {
                let ret = unsafe {
                    win::GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0)
                };
                if ret <= 0 {
                    break;
                }
            }
            unsafe { win::UnhookWindowsHookEx(hook) };
            if let Some(slot) = HOOK_TX.get() {
                if let Ok(mut guard) = slot.lock() {
                    *guard = None;
                }
            }
        });
        while thread_id.load(Ordering::Acquire) == 0 {
            std::thread::yield_now();
        }
        Some(Self { stop, thread_id, events: rx, thread: Some(thread) })
    }
}

#[cfg(windows)]
impl Drop for F11Watcher {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        const WM_QUIT: u32 = 0x0012;
        let tid = self.thread_id.load(Ordering::Acquire);
        if tid != 0 {
            unsafe { win::PostThreadMessageW(tid, WM_QUIT, 0, 0) };
        }
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
        crate::core_bridge::reset_fullscreen_state();
    }
}

/// Spawn the native core with the game and the generated configuration,
/// detached from any console so no terminal window ever appears.
pub fn launch_core(
    core: &Path,
    settings: &CoreSettings,
    ini: &Path,
    cli: &CliArgs,
) -> Result<Child, String> {
    let mut cmd = Command::new(core);
    cmd.arg("-c").arg(ini).arg("-g").arg(&settings.game_path);
    if cli.user_index > 0 {
        cmd.arg("-u").arg(cli.user_index.to_string());
    }
    if let Some(port) = cli.debug_port {
        cmd.arg("-d").arg(port.to_string());
    }
    #[cfg(windows)]
    {
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd.stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    cmd.spawn()
        .map_err(|e| format!("No se pudo lanzar {}: {e}", core.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ini_value_replaces_and_clears_default() {
        let mut lines = vec![
            "[Renderer]".into(),
            "backend\\default=true".into(),
            "backend=0".into(),
            "[Core]".into(),
            "use_multi_core=true".into(),
        ];
        set_ini_value(&mut lines, "Renderer", "backend", "1");
        assert_eq!(lines[1], "backend\\default=false");
        assert_eq!(lines[2], "backend=1");
        set_ini_value(&mut lines, "Core", "use_multi_core", "false");
        assert!(lines.contains(&"use_multi_core=false".to_owned()));
    }

    #[test]
    fn ini_value_inserts_missing_section() {
        let mut lines = vec!["[Renderer]".into(), "backend=1".into()];
        set_ini_value(&mut lines, "Romaslator", "title_id", "0400A3A01EE4C000");
        assert!(lines.contains(&"[Romaslator]".to_owned()));
        assert!(lines.contains(&"title_id=0400A3A01EE4C000".to_owned()));
    }

    #[test]
    fn backend_and_locale_mapping() {
        assert_eq!(backend_id("Vulkan"), 1);
        assert_eq!(backend_id("OpenGL"), 0);
        assert_eq!(map_language("Español"), 1);
        assert_eq!(map_region("Europe"), 1);
    }

    #[test]
    fn audio_settings_replace_forced_mute_with_real_output() {
        let mut lines = vec![
            "[System]".into(),
            "sound_index=0".into(),
            "[Audio]".into(),
            "output_engine=3".into(),
            "output_device=auto".into(),
            "input_device=auto".into(),
            "volume=0".into(),
            "audio_muted=true".into(),
            "muteWhenInBackground=true".into(),
        ];
        let mut audio = SystemConfig::default();
        audio.audio_backend = "Cubeb".into();
        audio.audio_volume = 0.85;
        apply_audio_settings(&mut lines, &audio);
        assert_eq!(lines.iter().find(|l| l.starts_with("output_engine=")), Some(&"output_engine=1".to_owned()));
        assert_eq!(lines.iter().find(|l| l.starts_with("output_device=")), Some(&"output_device=auto".to_owned()));
        assert_eq!(lines.iter().find(|l| l.starts_with("input_device=")), Some(&"input_device=auto".to_owned()));
        assert_eq!(lines.iter().find(|l| l.starts_with("volume=")), Some(&"volume=85".to_owned()));
        assert_eq!(lines.iter().find(|l| l.starts_with("audio_muted=")), Some(&"audio_muted=false".to_owned()));
        assert_eq!(lines.iter().find(|l| l.starts_with("muteWhenInBackground=")), Some(&"muteWhenInBackground=false".to_owned()));
        assert_eq!(lines.iter().find(|l| l.starts_with("sound_index=")), Some(&"sound_index=0".to_owned()));
    }
}
