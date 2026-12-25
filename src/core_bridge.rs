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
#[cfg(windows)]
static EMBEDDED_CORE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static BAR_OFFSET_PX: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(38);

#[cfg(windows)]
static HOOK_TX: OnceLock<Mutex<Option<mpsc::Sender<Hotkey>>>> = OnceLock::new();

/// Global hotkeys captured while a game session owns the keyboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hotkey {
    Fullscreen,
    Bar,
    Menu,
    Mute,
    VolumeUp,
    VolumeDown,
}

/// Root given to the native core through `EDEN_APPDATA_ROAMING`, so its logs,
/// shader cache, keys and NAND never touch any directory outside Romaslator.
pub fn core_data_root() -> PathBuf {
    config_dir().join("core")
}

/// Absolute path where the core looks for `prod.keys` / `title.keys` when
/// `EDEN_APPDATA_ROAMING` is set to `core_data_root()`.
pub fn core_keys_dir() -> PathBuf {
    core_data_root().join("lichii").join("keys")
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
    candidates.into_iter().find(|p| p.is_file())
}

/// Copy the native core into Romaslator's own profile as `romaslator-core.exe`
/// and rewrite its `VS_VERSION_INFO` strings so Task Manager, Explorer and the
/// process command line report Romaslator instead of the upstream brand.
/// The copy is refreshed only when the source binary changes.
#[cfg(windows)]
pub fn prepare_core_executable(source: &Path) -> Result<PathBuf, String> {
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStrExt;

    type Hmodule = *mut c_void;
    type Hglobal = *mut c_void;
    type Hresource = *mut c_void;

    #[link(name = "kernel32")]
    extern "system" {
        fn BeginUpdateResourceW(pFileName: *const u16, bDeleteExistingResources: i32) -> Hmodule;
        fn UpdateResourceW(
            hUpdate: Hmodule,
            pType: *const u16,
            pName: *const u16,
            wLanguage: u16,
            lpData: *const c_void,
            cbData: u32,
        ) -> i32;
        fn EndUpdateResourceW(hUpdate: Hmodule, fDiscard: i32) -> i32;
        fn LoadLibraryExW(lpLibFileName: *const u16, hFile: Hmodule, dwFlags: u32) -> Hmodule;
        fn FreeLibrary(hLibModule: Hmodule) -> i32;
        fn FindResourceW(hModule: Hmodule, lpName: *const u16, lpType: *const u16) -> Hresource;
        fn LoadResource(hModule: Hmodule, hResInfo: Hresource) -> Hglobal;
        fn LockResource(hResData: Hglobal) -> *const c_void;
        fn SizeofResource(hModule: Hmodule, hResInfo: Hresource) -> u32;
    }

    const RT_VERSION: *const u16 = 16usize as *const u16;
    const VERSION_RESOURCE_ID: *const u16 = 1usize as *const u16;
    const LANG_EN_US: u16 = 1033;
    const LOAD_LIBRARY_AS_DATAFILE: u32 = 0x0000_0002;
    const FIXED_INFO_OFFSET: usize = 40; // 6-byte header + 16 WCHAR key, DWORD-aligned
    const FIXED_INFO_LEN: usize = 52;

    fn align4(n: usize) -> usize {
        (n + 3) & !3
    }

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn version_block(key: &str, wtype: u16, value_len: u16, value: &[u8], children: &[u8]) -> Vec<u8> {
        let key = wide(key);
        let header_len = 6 + key.len() * 2;
        let mut block = Vec::with_capacity(header_len + value.len() + children.len());
        block.extend_from_slice(&0u16.to_le_bytes()); // patched with total length at the end
        block.extend_from_slice(&value_len.to_le_bytes());
        block.extend_from_slice(&wtype.to_le_bytes());
        for unit in key {
            block.extend_from_slice(&unit.to_le_bytes());
        }
        block.resize(align4(header_len), 0);
        block.extend_from_slice(value);
        block.resize(align4(block.len()), 0);
        block.extend_from_slice(children);
        let total = block.len() as u16;
        block[..2].copy_from_slice(&total.to_le_bytes());
        block
    }

    fn string_entry(key: &str, val: &str) -> Vec<u8> {
        let units = wide(val);
        let mut value = Vec::with_capacity(units.len() * 2);
        for unit in units {
            value.extend_from_slice(&unit.to_le_bytes());
        }
        version_block(key, 1, (value.len() / 2) as u16, &value, &[])
    }

    fn build_version_info(fixed: &[u8; FIXED_INFO_LEN]) -> Vec<u8> {
        let version = env!("CARGO_PKG_VERSION");
        let mut strings = Vec::new();
        for (key, val) in [
            ("CompanyName", "Romaslator"),
            ("FileDescription", "Romaslator"),
            ("FileVersion", version),
            ("InternalName", "romaslator-core.exe"),
            ("LegalCopyright", "Romaslator, GPL-3.0-only"),
            ("OriginalFilename", "romaslator-core.exe"),
            ("ProductName", "Romaslator"),
            ("ProductVersion", version),
        ] {
            strings.extend_from_slice(&string_entry(key, val));
        }
        let table = version_block("040904b0", 1, 0, &[], &strings);
        let sfi = version_block("StringFileInfo", 1, 0, &[], &table);
        let translation = version_block("Translation", 0, 4, &[0x09, 0x04, 0xb0, 0x04], &[]);
        let vfi = version_block("VarFileInfo", 1, 0, &[], &translation);
        let mut children = sfi;
        children.extend_from_slice(&vfi);
        version_block("VS_VERSION_INFO", 0, FIXED_INFO_LEN as u16, fixed, &children)
    }

    fn source_fixed_info(source: &Path) -> Result<[u8; FIXED_INFO_LEN], String> {
        let wpath: Vec<u16> = source.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
        unsafe {
            let module = LoadLibraryExW(wpath.as_ptr(), std::ptr::null_mut(), LOAD_LIBRARY_AS_DATAFILE);
            if module.is_null() {
                return Err(format!("No se pudo leer la versión de {}", source.display()));
            }
            let res = FindResourceW(module, VERSION_RESOURCE_ID, RT_VERSION);
            let mut fixed = [0u8; FIXED_INFO_LEN];
            if !res.is_null() {
                let data = LoadResource(module, res);
                let ptr = LockResource(data);
                let size = SizeofResource(module, res) as usize;
                if !ptr.is_null() && size >= FIXED_INFO_OFFSET + FIXED_INFO_LEN {
                    let bytes = std::slice::from_raw_parts(ptr as *const u8, size);
                    fixed.copy_from_slice(&bytes[FIXED_INFO_OFFSET..FIXED_INFO_OFFSET + FIXED_INFO_LEN]);
                }
            }
            FreeLibrary(module);
            Ok(fixed)
        }
    }

    fn patch_version(target: &Path, blob: &[u8]) -> Result<(), String> {
        let wpath: Vec<u16> = target.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
        unsafe {
            let handle = BeginUpdateResourceW(wpath.as_ptr(), 0);
            if handle.is_null() {
                return Err("BeginUpdateResourceW falló".into());
            }
            let ok = UpdateResourceW(
                handle,
                RT_VERSION,
                VERSION_RESOURCE_ID,
                LANG_EN_US,
                blob.as_ptr() as *const c_void,
                blob.len() as u32,
            );
            let committed = EndUpdateResourceW(handle, 0);
            if ok == 0 || committed == 0 {
                return Err("No se pudo reescribir VS_VERSION_INFO".into());
            }
        }
        Ok(())
    }

    fn sync_runtime_assets(source_dir: &Path, target_dir: &Path) -> Result<(), String> {
        let src_conf = source_dir.join("qt.conf");
        if src_conf.is_file() {
            std::fs::copy(&src_conf, target_dir.join("qt.conf")).map_err(|e| e.to_string())?;
        }
        let src_plugins = source_dir.join("plugins");
        let dst_plugins = target_dir.join("plugins");
        fn copy_tree(src: &Path, dst: &Path, depth: usize) -> Result<(), String> {
            if depth > 4 {
                return Err("Árbol de plugins demasiado profundo".into());
            }
            std::fs::create_dir_all(dst).map_err(|e| e.to_string())?;
            for entry in std::fs::read_dir(src).map_err(|e| e.to_string())? {
                let entry = entry.map_err(|e| e.to_string())?;
                let from = entry.path();
                let to = dst.join(entry.file_name());
                if entry.file_type().map_err(|e| e.to_string())?.is_dir() {
                    copy_tree(&from, &to, depth + 1)?;
                } else {
                    std::fs::copy(&from, &to).map_err(|e| e.to_string())?;
                }
            }
            Ok(())
        }
        if src_plugins.is_dir() {
            if dst_plugins.is_dir() {
                let _ = std::fs::remove_dir_all(&dst_plugins);
            }
            copy_tree(&src_plugins, &dst_plugins, 0)?;
        }
        Ok(())
    }

    let target_dir = core_data_root().join("bin");
    std::fs::create_dir_all(&target_dir).map_err(|e| e.to_string())?;
    let target = target_dir.join("romaslator-core.exe");
    let stamp_path = target_dir.join("romaslator-core.stamp");
    let src_meta = std::fs::metadata(source).map_err(|e| e.to_string())?;
    let mtime = src_meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let stamp = format!("{}:{}", src_meta.len(), mtime);
    if target.is_file() && std::fs::read_to_string(&stamp_path).ok().as_deref() == Some(stamp.as_str()) {
        return Ok(target);
    }

    let temp = target_dir.join("romaslator-core.exe.new");
    let _ = std::fs::remove_file(&temp);
    std::fs::copy(source, &temp).map_err(|e| format!("No se pudo copiar el núcleo: {e}"))?;
    if let Some(source_dir) = source.parent() {
        let _ = sync_runtime_assets(source_dir, &target_dir);
    }
    let fixed = source_fixed_info(source)?;
    let blob = build_version_info(&fixed);
    if let Err(e) = patch_version(&temp, &blob) {
        let _ = std::fs::remove_file(&temp);
        return Err(e);
    }
    // A previous core may still hold the target open; in that case keep the
    // existing executable and defer the refresh to the next launch.
    if target.is_file() && std::fs::remove_file(&target).is_err() {
        let _ = std::fs::remove_file(&temp);
        return Ok(target);
    }
    if let Err(e) = std::fs::rename(&temp, &target) {
        let _ = std::fs::remove_file(&temp);
        return Err(format!("No se pudo instalar el núcleo propio: {e}"));
    }
    let _ = std::fs::write(&stamp_path, stamp);
    Ok(target)
}

#[cfg(not(windows))]
pub fn prepare_core_executable(source: &Path) -> Result<PathBuf, String> {
    Ok(source.to_path_buf())
}

fn read_ini_lines(path: &Path) -> Option<Vec<String>> {
    std::fs::read_to_string(path).ok().map(|text| {
        text.lines()
            .map(|l| l.trim_end_matches('\r').to_owned())
            .collect()
    })
}

/// Replace any inherited third-party data path with the equivalent directory in
/// Romaslator's own profile. Keeps old saves reachable without depending on the
/// foreign profile at runtime.
fn sanitize_legacy_paths(lines: &mut [String]) -> usize {
    let root = config_dir();
    let mut replaced = 0;
    for line in lines.iter_mut() {
        let Some((key, value)) = line.split_once('=') else { continue };
        if key.contains('\\') || !value.contains('/') && !value.contains('\\') {
            continue;
        }
        let norm = value.replace('\\', "/");
        let lower = norm.to_ascii_lowercase();
        let Some((pos, sep_len)) = lower.find("/lichii/").map(|p| (p, 8))
            .or_else(|| lower.find("/eden/").map(|p| (p, 6)))
        else {
            continue;
        };
        let sub = &norm[pos + sep_len..];
        let sub = sub.split('/').next().unwrap_or("");
        if sub.is_empty() || sub.eq_ignore_ascii_case("config") {
            continue;
        }
        let target = root.join(sub);
        *line = format!("{key}={}", forward_slashes(&target));
        replaced += 1;
    }
    replaced
}

/// Start from Romaslator's own core-written INI (or imported `sdl2-config.ini`)
/// and overlay every effective key from its own `qt-config.ini`.
pub fn base_config_lines() -> Vec<String> {
    let root = config_dir();
    let mut paths: Vec<PathBuf> = Vec::new();
    paths.push(root.join("cache/romaslator-core.ini"));
    paths.push(root.join("config/sdl2-config.ini"));
    paths.push(root.join("sdl2-config.ini"));
    let mut lines = paths.iter().find_map(|p| read_ini_lines(p)).unwrap_or_default();
    sanitize_legacy_paths(&mut lines);

    if let Some(qt) = read_ini_lines(&root.join("config/qt-config.ini")) {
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
    sanitize_legacy_paths(&mut lines);
    apply_brand_settings(&mut lines);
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

/// Merge Romaslator's `config\custom\<TITLE_ID>.ini` non-global overrides on top.
fn apply_title_overrides(lines: &mut Vec<String>, title_id: &str) -> usize {
    let custom = config_dir().join("config/custom").join(format!("{title_id}.ini"));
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

/// Translate Romaslator's frame-skip selection into real core behaviour.
/// The core has no `frame_skip` INI key: it skips presentation work through
/// real-time core stepping (`sync_core_speed=false`) plus an explicit frame
/// ceiling and mesh/invalidation draw skips. Applied last so neither the
/// imported profile, the option catalogue nor title overrides can undo it.
pub fn apply_frameskip_settings(lines: &mut Vec<String>, settings: &CoreSettings) {
    let mode = settings.frameskip_mode;
    let active = mode != crate::frameskip::FrameSkipMode::Off;
    let limit = if !active {
        settings.fps_limit
    } else {
        let target = settings.frameskip_target_fps.clamp(20, 120);
        let mode_cap = match mode {
            crate::frameskip::FrameSkipMode::Manual => target,
            crate::frameskip::FrameSkipMode::Auto => target.max(30),
            crate::frameskip::FrameSkipMode::AutoAggressive => (target * 3 / 4).clamp(30, 90),
            crate::frameskip::FrameSkipMode::Eco => 30,
            crate::frameskip::FrameSkipMode::Off => settings.fps_limit,
        };
        if settings.fps_limit > 0 {
            settings.fps_limit.min(mode_cap)
        } else {
            mode_cap
        }
    };
    set_ini_value(lines, "Renderer", "fps_limit", &limit.to_string());
    set_ini_value(lines, "Renderer", "nx2_frame_rate_limit", &limit.clamp(30, 144).to_string());
    set_ini_value(lines, "Renderer", "use_vsync", if active { "0" } else if settings.vsync { "2" } else { "0" });
    set_ini_value(lines, "Renderer", "skip_unbuilt_mesh_draws", &active.to_string());
    set_ini_value(lines, "Renderer", "skip_cpu_inner_invalidation", &active.to_string());
    set_ini_value(lines, "Core", "sync_core_speed", "false");
    set_ini_value(lines, "Core", "use_speed_limit", "true");
    set_ini_value(lines, "Core", "speed_limit", "100");
    set_ini_value(lines, "Romaslator", "frame_skip_active", &active.to_string());
    set_ini_value(lines, "Romaslator", "frame_skip_fps_limit", &limit.to_string());
}

/// Override every identity string inherited from an imported profile so no
/// third-party brand leaks into the core window, title captions or guest device
/// name. Data paths (NAND / SD / load) are intentionally left untouched.
pub fn apply_brand_settings(lines: &mut Vec<String>) {
    for key in [
        "device_name",
        "eden_username",
        "username",
        "window_title",
        "title_format",
        "app_name",
        "brand",
        "theme",
    ] {
        let prefix = format!("{key}=");
        for line in lines.iter_mut() {
            let trimmed = line.trim();
            if trimmed.starts_with(&prefix) || trimmed.starts_with(&format!("{key}\\default=")) {
                *line = format!("{key}=Romaslator");
            }
        }
    }
    for line in lines.iter_mut() {
        let trimmed = line.trim();
        if let Some((k, v)) = trimmed.split_once('=') {
            if !k.contains('\\') && (v.eq_ignore_ascii_case("lichii") || v.eq_ignore_ascii_case("eden")) {
                *line = format!("{}=Romaslator", k.trim());
            }
        }
    }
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

    // All guest storage lives in Romaslator's own profile.
    let owned = |name: &str, fallback: PathBuf| -> String {
        let path = config_dir().join(name);
        let path = if path.is_dir() { path } else { fallback };
        forward_slashes(&path)
    };
    set_ini_value(&mut lines, "Data%20Storage", "nand_directory", &owned("nand", settings.cache_dir.join("nand")));
    set_ini_value(&mut lines, "Data%20Storage", "sdmc_directory", &forward_slashes(&settings.sd_card_dir));
    set_ini_value(&mut lines, "Data%20Storage", "load_directory", &owned("load", settings.cache_dir.join("load")));
    set_ini_value(&mut lines, "Data%20Storage", "dump_directory", &owned("dump", settings.cache_dir.join("dump")));
    set_ini_value(&mut lines, "Data%20Storage", "tas_directory", &owned("tas", settings.cache_dir.join("tas")));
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
    let amiibo_dir = core_data_root().join("lichii").join("amiibo");
    if let Some(mounted) = settings.amiibo_mount.as_ref().and_then(|p| std::fs::read(p).ok()) {
        if std::fs::create_dir_all(&amiibo_dir).is_ok() {
            let _ = std::fs::write(amiibo_dir.join("amiibo.bin"), &mounted);
        }
    } else {
        let _ = std::fs::remove_file(amiibo_dir.join("amiibo.bin"));
    }

    let overrides = apply_title_overrides(&mut lines, &settings.title_id);
    // Romaslator owns window/fullscreen geometry through Win32 so F11 can leave
    // fullscreen cleanly; the core's SDL3 fullscreen flag reasserts itself on
    // WM_STYLECHANGED and fights external restore attempts.
    set_ini_value(&mut lines, "Renderer", "fullscreen_mode", "0");
    set_ini_value(&mut lines, "UI", "fullscreen", "false");

    // Romaslator owns the final audio, frame-skip and identity state.
    apply_audio_settings(&mut lines, &settings.audio);
    apply_frameskip_settings(&mut lines, settings);
    apply_brand_settings(&mut lines);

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
        fn EnumChildWindows(hWndParent: Hwnd, lpEnumFunc: Option<EnumProc>, lParam: isize) -> i32;
        fn GetWindowThreadProcessId(hWnd: Hwnd, lpdwProcessId: *mut u32) -> u32;
        fn GetWindowTextW(hWnd: Hwnd, lpString: *mut u16, nMaxCount: c_int) -> c_int;
        fn SetWindowTextW(hWnd: Hwnd, lpString: *const u16) -> i32;
    }

    struct State {
        pid: u32,
        base: String,
        done: bool,
    }

    unsafe extern "system" fn callback(hwnd: Hwnd, lparam: isize) -> i32 {
        let state = &mut *(lparam as *mut State);
        let mut owner = 0u32;
        GetWindowThreadProcessId(hwnd, &mut owner);
        if owner != state.pid {
            return 1;
        }
        let mut buf = [0u16; 512];
        let len = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as c_int);
        let existing = String::from_utf16_lossy(&buf[..len.max(0) as usize]);
        let mut fps = LAST_CORE_FPS.load(Ordering::Relaxed);
        if let Some(live) = parse_caption_fps(&existing) {
            if live > 0 && live < 1000 {
                fps = live;
                LAST_CORE_FPS.store(live, Ordering::Relaxed);
            }
        }
        // Keep the live FPS in the rewritten caption: the core updates its own
        // title every frame, so preserving the number lets the next watcher tick
        // continue reading real FPS instead of freezing on a fixed title.
        let wanted = if fps > 0 {
            format!("{} · {fps} FPS", state.base)
        } else {
            state.base.clone()
        };
        let wide: Vec<u16> = std::ffi::OsStr::new(&wanted)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        apply_romaslator_icon(hwnd);
        if existing != wanted {
            let _ = SetWindowTextW(hwnd, wide.as_ptr());
        }
        state.done = true;
        1
    }

    let mut state = State {
        pid,
        base: title.to_owned(),
        done: false,
    };
    unsafe {
        EnumWindows(Some(callback), &mut state as *mut State as isize);
        // Once the core is embedded as a child, EnumWindows cannot see it.
        if let Some(root) = find_root_hwnd() {
            EnumChildWindows(root, Some(callback), &mut state as *mut State as isize);
        }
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
        pub fn EnumChildWindows(hWndParent: Hwnd, lpEnumFunc: Option<EnumProc>, lParam: Lparam) -> c_int;
        pub fn GetWindowThreadProcessId(hWnd: Hwnd, lpdwProcessId: *mut u32) -> u32;
        pub fn IsWindowVisible(hWnd: Hwnd) -> c_int;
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
        pub fn GetClientRect(hWnd: Hwnd, lpRect: *mut Rect) -> c_int;
        pub fn GetParent(hWnd: Hwnd) -> Hwnd;
        pub fn SetParent(hWnd: Hwnd, hWndParent: Hwnd) -> Hwnd;
        pub fn GetWindowLongPtrW(hWnd: Hwnd, nIndex: c_int) -> isize;
        pub fn SetWindowLongPtrW(hWnd: Hwnd, nIndex: c_int, dwNewLong: isize) -> isize;
        pub fn MonitorFromWindow(hWnd: Hwnd, dwFlags: c_uint) -> Hwnd;
        pub fn GetMonitorInfoW(hMonitor: Hwnd, lpMonitorInfo: *mut MonitorInfoW) -> c_int;
        pub fn GetSystemMetrics(nIndex: c_int) -> c_int;
    }
}

/// Physical-pixel work area `[x, y, width, height]` of the monitor that owns
/// the Romaslator root window, excluding the taskbar and any docked bars.
#[cfg(windows)]
pub fn work_area_px() -> Option<[i32; 4]> {
    const MONITOR_DEFAULTTONEAREST: u32 = 2;
    let root = find_root_hwnd();
    if let Some(root) = root {
        unsafe {
            let monitor = win::MonitorFromWindow(root, MONITOR_DEFAULTTONEAREST);
            let mut info = win::MonitorInfoW {
                cb_size: std::mem::size_of::<win::MonitorInfoW>() as u32,
                rc_monitor: win::Rect::default(),
                rc_work: win::Rect::default(),
                flags: 0,
            };
            if win::GetMonitorInfoW(monitor, &mut info) != 0 {
                let w = info.rc_work.right - info.rc_work.left;
                let h = info.rc_work.bottom - info.rc_work.top;
                if w >= 320 && h >= 240 {
                    return Some([info.rc_work.left, info.rc_work.top, w, h]);
                }
            }
        }
    }
    unsafe {
        let w = win::GetSystemMetrics(16); // SM_CXWORKAREA
        let h = win::GetSystemMetrics(17); // SM_CYWORKAREA
        let x = win::GetSystemMetrics(19); // SM_XVIRTUALSCREEN
        let y = win::GetSystemMetrics(20); // SM_YVIRTUALSCREEN
        if w >= 320 && h >= 240 {
            Some([x, y, w, h])
        } else {
            None
        }
    }
}

#[cfg(not(windows))]
pub fn work_area_px() -> Option<[i32; 4]> {
    None
}

/// Top-level HWND owned by Romaslator (the eframe / winit root window).
#[cfg(windows)]
fn find_root_hwnd() -> Option<win::Hwnd> {
    struct State { pid: u32, hwnd: Option<win::Hwnd>, area: i64 }
    unsafe extern "system" fn cb(hwnd: win::Hwnd, lparam: win::Lparam) -> i32 {
        let state = &mut *(lparam as *mut State);
        let mut owner = 0u32;
        win::GetWindowThreadProcessId(hwnd, &mut owner);
        if owner != state.pid || win::IsWindowVisible(hwnd) == 0 || win::GetParent(hwnd) != std::ptr::null_mut() {
            return 1;
        }
        let mut r = win::Rect::default();
        if win::GetWindowRect(hwnd, &mut r) == 0 {
            return 1;
        }
        let area = (r.right - r.left) as i64 * (r.bottom - r.top) as i64;
        if area > state.area {
            state.area = area;
            state.hwnd = Some(hwnd);
        }
        1
    }
    let mut state = State { pid: std::process::id(), hwnd: None, area: 0 };
    unsafe { win::EnumWindows(Some(cb), &mut state as *mut State as win::Lparam); }
    state.hwnd
}

/// Game window owned by the core process. Once embedded as a Win32 child of
/// Romaslator's root window, `EnumWindows` no longer sees it, so the handle is
/// cached and child enumeration is used as fallback.
#[cfg(windows)]
fn find_game_hwnd(pid: u32) -> Option<win::Hwnd> {
    let cached = EMBEDDED_CORE.load(Ordering::Relaxed) as win::Hwnd;
    if !cached.is_null() {
        let mut owner = 0u32;
        let mut r = win::Rect::default();
        unsafe {
            win::GetWindowThreadProcessId(cached, &mut owner);
            if owner == pid
                && win::IsWindowVisible(cached) != 0
                && win::GetWindowRect(cached, &mut r) != 0
            {
                return Some(cached);
            }
        }
        EMBEDDED_CORE.store(0, Ordering::Relaxed);
    }
    struct State { pid: u32, hwnd: Option<win::Hwnd>, area: i64 }
    unsafe extern "system" fn cb(hwnd: win::Hwnd, lparam: win::Lparam) -> i32 {
        let state = &mut *(lparam as *mut State);
        let mut owner = 0u32;
        win::GetWindowThreadProcessId(hwnd, &mut owner);
        if owner != state.pid || win::IsWindowVisible(hwnd) == 0 {
            return 1;
        }
        let mut r = win::Rect::default();
        if win::GetWindowRect(hwnd, &mut r) == 0 {
            return 1;
        }
        let area = (r.right - r.left) as i64 * (r.bottom - r.top) as i64;
        if area > state.area {
            state.area = area;
            state.hwnd = Some(hwnd);
        }
        1
    }
    let mut state = State { pid, hwnd: None, area: 0 };
    unsafe { win::EnumWindows(Some(cb), &mut state as *mut State as win::Lparam); }
    if state.hwnd.is_none() {
        if let Some(root) = find_root_hwnd() {
            unsafe { win::EnumChildWindows(root, Some(cb), &mut state as *mut State as win::Lparam); }
        }
    }
    state.hwnd
}

/// Drop the cached child HWND when a session ends or the core is relaunched.
#[cfg(windows)]
pub fn reset_embedded_core() {
    EMBEDDED_CORE.store(0, Ordering::Relaxed);
}

#[cfg(not(windows))]
pub fn reset_embedded_core() {}

/// True while the core still owns a visible game window. Closing the game
/// window destroys its HWND without necessarily ending the core process, which
/// would otherwise leave an invisible emulator running after the session ends.
#[cfg(windows)]
pub fn core_window_alive(pid: u32) -> bool {
    find_game_hwnd(pid).is_some()
}

#[cfg(not(windows))]
pub fn core_window_alive(_pid: u32) -> bool {
    true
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

/// Physical-pixel rectangle `[x, y, width, height]` of the embedded game area.
#[cfg(windows)]
pub fn game_window_rect(_pid: u32) -> Option<[f32; 4]> {
    let root = find_root_hwnd()?;
    let mut r = win::Rect::default();
    if unsafe { win::GetClientRect(root, &mut r) } == 0 {
        return None;
    }
    let bar = BAR_OFFSET_PX.load(Ordering::Relaxed).max(0);
    let h = (r.bottom - r.top - bar).max(1);
    Some([r.left as f32, (r.top + bar) as f32, (r.right - r.left).max(1) as f32, h as f32])
}

#[cfg(not(windows))]
pub fn game_window_rect(_pid: u32) -> Option<[f32; 4]> {
    None
}

/// Set the bar height in physical pixels used to place the embedded core child.
pub fn set_bar_offset_px(px: i32) {
    BAR_OFFSET_PX.store(px.max(0), Ordering::Relaxed);
}

/// Record that the game starts in fullscreen so the first F11 leaves it.
#[cfg(windows)]
pub fn mark_launched_fullscreen() {
    GAME_FULLSCREEN.store(true, Ordering::Relaxed);
}

#[cfg(not(windows))]
pub fn mark_launched_fullscreen() {}

#[cfg(windows)]
pub fn game_fullscreen() -> bool {
    GAME_FULLSCREEN.load(Ordering::Relaxed)
}

#[cfg(not(windows))]
pub fn game_fullscreen() -> bool {
    false
}

#[cfg(windows)]
pub fn set_game_fullscreen(on: bool) {
    GAME_FULLSCREEN.store(on, Ordering::Relaxed);
}

#[cfg(not(windows))]
pub fn set_game_fullscreen(_on: bool) {}

/// Embed the core's window as a child of Romaslator's root window, below the
/// emulation bar, and strip every third-party caption from all core windows.
/// SDL3 reasserts its own geometry while the swapchain comes up, so the watcher
/// re-applies parent/style/bounds until the process exits.
#[cfg(windows)]
pub fn embed_core_window(pid: u32, title: &str) -> Option<[f32; 4]> {
    use std::ffi::c_int;
    const GWL_STYLE: c_int = -16;
    const GWL_EXSTYLE: c_int = -20;
    const WS_CHILD: isize = 0x4000_0000;
    const WS_VISIBLE: isize = 0x1000_0000;
    const WS_OVERLAPPED: isize = 0x0000_0000;
    const WS_POPUP: isize = 0x8000_0000;
    const WS_CAPTION: isize = 0x00C0_0000;
    const WS_THICKFRAME: isize = 0x0004_0000;
    const WS_SYSMENU: isize = 0x0008_0000;
    const WS_MINIMIZEBOX: isize = 0x0002_0000;
    const WS_MAXIMIZEBOX: isize = 0x0001_0000;
    const WS_EX_TOPMOST: isize = 0x0000_0008;
    const HWND_TOP: win::Hwnd = std::ptr::null_mut();
    const SWP_NOACTIVATE: u32 = 0x0010;
    const SWP_FRAMECHANGED: u32 = 0x0020;
    const SWP_SHOWWINDOW: u32 = 0x0040;
    const SWP_NOZORDER: u32 = 0x0004;
    const SWP_NOSENDCHANGING: u32 = 0x0400;

    let root = find_root_hwnd()?;
    let core = find_game_hwnd(pid)?;
    EMBEDDED_CORE.store(core as usize, Ordering::Relaxed);
    // Strip third-party captions from every window owned by the core PID.
    let _ = retitle_core_window(pid, title);
    if root == core {
        return game_window_rect(pid);
    }
    unsafe {
        let style = win::GetWindowLongPtrW(core, GWL_STYLE);
        let wanted = (style & !(WS_POPUP | WS_CAPTION | WS_THICKFRAME | WS_SYSMENU | WS_MINIMIZEBOX | WS_MAXIMIZEBOX))
            | WS_CHILD | WS_VISIBLE | WS_OVERLAPPED;
        if win::GetParent(core) != root {
            win::SetParent(core, root);
            win::SetWindowLongPtrW(core, GWL_STYLE, wanted);
            let ex = win::GetWindowLongPtrW(core, GWL_EXSTYLE) & !WS_EX_TOPMOST;
            win::SetWindowLongPtrW(core, GWL_EXSTYLE, ex);
        } else if style != wanted {
            win::SetWindowLongPtrW(core, GWL_STYLE, wanted);
        }
        let mut r = win::Rect::default();
        if win::GetClientRect(root, &mut r) == 0 {
            return None;
        }
        let cw = (r.right - r.left).max(1);
        let ch = (r.bottom - r.top).max(1);
        let bar = BAR_OFFSET_PX.load(Ordering::Relaxed).clamp(0, ch - 1);
        win::SetWindowPos(
            core,
            HWND_TOP,
            0,
            bar,
            cw,
            ch - bar,
            SWP_NOACTIVATE | SWP_NOZORDER | SWP_FRAMECHANGED | SWP_SHOWWINDOW | SWP_NOSENDCHANGING,
        );
    }
    game_window_rect(pid)
}

#[cfg(not(windows))]
pub fn embed_core_window(_pid: u32, _title: &str) -> Option<[f32; 4]> {
    None
}

#[cfg(windows)]
pub fn reset_fullscreen_state() {
    GAME_FULLSCREEN.store(false, Ordering::Relaxed);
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
                let _ = embed_core_window(pid, &title);
                let interval = if std::time::Instant::now() < boot_end {
                    std::time::Duration::from_millis(20)
                } else {
                    // SDL refreshes its own caption with live FPS; re-apply the
                    // Romaslator title fast enough that no third-party caption
                    // stays visible between frames.
                    std::time::Duration::from_millis(25)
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
        const VK_ESCAPE: u32 = 0x1B;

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
                if info.vk_code == VK_F11 || info.vk_code == VK_ESCAPE {
                    let hotkey = if info.vk_code == VK_ESCAPE {
                        Hotkey::Menu
                    } else if win::GetAsyncKeyState(VK_CONTROL) & 0x8000 != 0 {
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
    runtime_dir: Option<&Path>,
) -> Result<Child, String> {
    let mut cmd = Command::new(core);
    // Redirect the core's roaming directory into Romaslator's profile: keys,
    // logs, NAND and shader caches never touch the external emulator profile.
    let core_root = core_data_root();
    let _ = std::fs::create_dir_all(&core_root);
    cmd.env("EDEN_APPDATA_ROAMING", &core_root);
    // The branded copy lives in Romaslator's profile; its runtime DLLs stay in
    // the upstream install directory and resolve through PATH.
    #[cfg(windows)]
    if let Some(dir) = runtime_dir.or_else(|| core.parent()) {
        let paths = std::env::var_os("PATH").unwrap_or_default();
        let mut combined = std::ffi::OsString::from(dir);
        combined.push(";");
        combined.push(paths);
        cmd.env("PATH", combined);
    }
    #[cfg(not(windows))]
    let _ = runtime_dir;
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

/// Watch the isolated core log until it reports the real Switch Title ID and
/// control-data name for the booted game. Encrypted NSPs without a numeric
/// filename are imported with a synthetic `CUSTOM-...` ID; this recovers the
/// official ID so online artwork lookup works automatically.
pub fn watch_logged_title_id(old_title_id: String) -> std::sync::mpsc::Receiver<(String, String, String)> {
    let (tx, rx) = mpsc::channel();
    let log_path = core_data_root().join("lichii").join("log").join("eden_log.txt");
    std::thread::spawn(move || {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(25);
        // Start past any log left by a previous boot; the core truncates its log
        // at launch, which resets the offset back to zero on the first poll.
        let mut offset = std::fs::metadata(&log_path).map(|m| m.len()).unwrap_or(0);
        while std::time::Instant::now() < deadline {
            if let Ok(mut file) = std::fs::File::open(&log_path) {
                use std::io::{Read, Seek, SeekFrom};
                if let Ok(meta) = file.metadata() {
                    if meta.len() < offset {
                        offset = 0;
                    }
                }
                if file.seek(SeekFrom::Start(offset)).is_ok() {
                    let mut buf = Vec::new();
                    if file.read_to_end(&mut buf).is_ok() && !buf.is_empty() {
                        offset += buf.len() as u64;
                        if let Some((tid, name)) = parse_logged_title(&String::from_utf8_lossy(&buf)) {
                            let _ = tx.send((old_title_id, tid, name));
                            return;
                        }
                    }
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(250));
        }
    });
    rx
}

fn parse_logged_title(text: &str) -> Option<(String, String)> {
    let mut name = String::new();
    let mut tid = String::new();
    for line in text.lines() {
        if !tid.is_empty() && !name.is_empty() { break; }
        if tid.is_empty() && line.contains("Load: Loading ") {
            if let Some((pre, post)) = line.rsplit_once('(') {
                let candidate: String = post.chars().take_while(|c| c.is_ascii_hexdigit()).collect();
                if candidate.len() == 16 {
                    tid = candidate.to_uppercase();
                    if let Some((_, before)) = pre.rsplit_once("Load: Loading ") {
                        name = before.trim().to_owned();
                    }
                }
            }
        }
        if name.is_empty() && line.contains("Control data for ") {
            if let Some((_, rest)) = line.split_once("Control data for ") {
                let hex: String = rest.chars().take_while(|c| c.is_ascii_hexdigit()).collect();
                if hex.len() == 16 {
                    tid = hex.to_uppercase();
                }
                if let Some((_, quoted)) = rest.split_once("name=\"") {
                    if let Some((value, _)) = quoted.split_once('"') {
                        name = value.to_owned();
                    }
                }
            }
        }
    }
    if tid.is_empty() || !crate::artwork::is_title_id(&tid) {
        return None;
    }
    Some((tid, name))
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

    #[test]
    fn frameskip_settings_write_real_core_keys() {
        let mut settings = CoreSettings::from_config(
            &crate::library::GameEntry::from_path(std::path::Path::new("Test [0100000000010000].nsp")),
            &crate::config::AppConfig::default(),
            vec![],
        );
        settings.fps_limit = 60;
        settings.frameskip_mode = crate::frameskip::FrameSkipMode::AutoAggressive;
        settings.frameskip_target_fps = 60;
        let mut lines = vec![
            "[Renderer]".into(),
            "fps_limit=0".into(),
            "use_vsync=2".into(),
            "[Core]".into(),
            "sync_core_speed=true".into(),
        ];
        apply_frameskip_settings(&mut lines, &settings);
        assert_eq!(lines.iter().find(|l| l.starts_with("fps_limit=")), Some(&"fps_limit=45".to_owned()));
        assert_eq!(lines.iter().find(|l| l.starts_with("use_vsync=")), Some(&"use_vsync=0".to_owned()));
        assert_eq!(lines.iter().find(|l| l.starts_with("skip_unbuilt_mesh_draws=")), Some(&"skip_unbuilt_mesh_draws=true".to_owned()));
        assert_eq!(lines.iter().find(|l| l.starts_with("skip_cpu_inner_invalidation=")), Some(&"skip_cpu_inner_invalidation=true".to_owned()));
        assert_eq!(lines.iter().find(|l| l.starts_with("sync_core_speed=")), Some(&"sync_core_speed=false".to_owned()));
        assert_eq!(lines.iter().find(|l| l.starts_with("speed_limit=")), Some(&"speed_limit=100".to_owned()));

        settings.frameskip_mode = crate::frameskip::FrameSkipMode::Off;
        apply_frameskip_settings(&mut lines, &settings);
        assert_eq!(lines.iter().find(|l| l.starts_with("fps_limit=")), Some(&"fps_limit=60".to_owned()));
        assert_eq!(lines.iter().find(|l| l.starts_with("skip_unbuilt_mesh_draws=")), Some(&"skip_unbuilt_mesh_draws=false".to_owned()));
    }

    #[test]
    fn brand_settings_strip_identity_and_relocate_legacy_paths() {
        let mut lines = vec![
            "[System]".into(),
            "device_name=Lichii".into(),
            "eden_username=Lichii".into(),
            "theme=lichii".into(),
            "[Data%20Storage]".into(),
            "nand_directory=C:/Users/Om ar/AppData/Roaming/lichii/nand".into(),
            "save_directory=C:/Users/Om ar/AppData/Roaming/lichii/saves".into(),
        ];
        apply_brand_settings(&mut lines);
        assert_eq!(lines.iter().find(|l| l.starts_with("device_name=")), Some(&"device_name=Romaslator".to_owned()));
        assert_eq!(lines.iter().find(|l| l.starts_with("eden_username=")), Some(&"eden_username=Romaslator".to_owned()));
        assert_eq!(lines.iter().find(|l| l.starts_with("theme=")), Some(&"theme=Romaslator".to_owned()));
        assert_eq!(sanitize_legacy_paths(&mut lines), 2);
        let own = forward_slashes(&config_dir());
        assert!(lines.iter().any(|l| l == &format!("nand_directory={own}/nand")));
        assert!(!lines.iter().any(|l| l.contains("AppData/Roaming/lichii")));
    }

    #[test]
    fn caption_fps_parses_rewritten_title() {
        assert_eq!(parse_caption_fps("Romaslator — Pokopia · 58 FPS"), Some(58));
        assert_eq!(parse_caption_fps("Lichii 2026.12.3 | 45.6 FPS"), Some(45));
    }

    #[test]
    fn logged_title_recovers_program_id_and_name() {
        let log = "[   0.568813] Loader <Info> core\\loader\\nca.cpp:184:Load: Control data for 0100000011D90000: name=\"Pokémon Brilliant Diamond\" supported_languages=000070DD\n[   0.568952] Core <Info> core\\core.cpp:632:Load: Loading Pokémon Brilliant Diamond (0100000011D90000) ...\n";
        assert_eq!(parse_logged_title(log), Some(("0100000011D90000".into(), "Pokémon Brilliant Diamond".into())));
        assert_eq!(parse_logged_title("sin id"), None);
    }
}
