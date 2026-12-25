//! Bridge to the native Switch 1 / Switch 2 emulation core.
//!
//! Romaslator owns the library, UI, themes, wallpapers, Mod Store, profile import,
//! full option catalogue, Amiibo vault and adaptive frame-skip telemetry. Guest
//! CPU/GPU execution is delegated to a core process launched with
//! `-c <generated ini> -g <game> -f`, where the INI merges the imported global
//! profile, Romaslator's settings, the full option catalogue and per-title
//! overrides.

use crate::config::config_dir;
use crate::emulation::{CliArgs, CoreSettings};
use std::path::{Path, PathBuf};
use std::process::{Child, Command};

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
    // Internal resolution scale: the core uses an integer preset index. Keep the
    // profile's `resolution_setup` for 1x/Auto and map the common ratios.
    match settings.resolution_scale {
        x if (x - 0.5).abs() < 0.01 => set_ini_value(&mut lines, "Renderer", "resolution_setup", "0"),
        x if (x - 0.75).abs() < 0.01 => set_ini_value(&mut lines, "Renderer", "resolution_setup", "1"),
        x if (x - 1.0).abs() < 0.01 => {}
        x if (x - 1.5).abs() < 0.01 => set_ini_value(&mut lines, "Renderer", "resolution_setup", "4"),
        x if (x - 2.0).abs() < 0.01 => set_ini_value(&mut lines, "Renderer", "resolution_setup", "5"),
        x if (x - 3.0).abs() < 0.01 => set_ini_value(&mut lines, "Renderer", "resolution_setup", "6"),
        x if (x - 4.0).abs() < 0.01 => set_ini_value(&mut lines, "Renderer", "resolution_setup", "7"),
        _ => {}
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

    // --- Audio ---
    let volume = (settings.audio_volume * 100.0).clamp(0.0, 100.0) as u32;
    set_ini_value(&mut lines, "Audio", "volume", &volume.to_string());
    set_ini_value(&mut lines, "Audio", "audio_muted", &(volume == 0).to_string());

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
    if settings.launch_fullscreen {
        set_ini_value(&mut lines, "Renderer", "fullscreen_mode", "1");
        set_ini_value(&mut lines, "UI", "fullscreen", "true");
    }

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
        if existing == String::from_utf16_lossy(&state.wide) {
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

/// Spawn the native core with the game and the generated configuration.
pub fn launch_core(
    core: &Path,
    settings: &CoreSettings,
    ini: &Path,
    cli: &CliArgs,
) -> Result<Child, String> {
    let mut cmd = Command::new(core);
    cmd.arg("-c").arg(ini).arg("-g").arg(&settings.game_path);
    if cli.fullscreen || settings.launch_fullscreen {
        cmd.arg("-f");
    }
    if cli.user_index > 0 {
        cmd.arg("-u").arg(cli.user_index.to_string());
    }
    if let Some(port) = cli.debug_port {
        cmd.arg("-d").arg(port.to_string());
    }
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
}
