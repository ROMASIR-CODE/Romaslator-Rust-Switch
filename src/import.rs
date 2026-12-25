//! Emulator profile detection and import wizard (Keep Old Data / Move / Link /
//! Start fresh), matching the Lichii %APPDATA% profile migration flow.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImportMode {
    KeepOldData,
    Move,
    Link,
    StartFresh,
}

impl ImportMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::KeepOldData => "Keep Old Data (copiar sin tocar el original)",
            Self::Move => "Move (copiar y respaldar el original)",
            Self::Link => "Link (compartir directorio)",
            Self::StartFresh => "Start fresh (perfil nuevo)",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::KeepOldData => "Copia saves, config y SD al perfil de Romaslator. El emulador origen queda intacto.",
            Self::Move => "Copia los datos y renombra la carpeta original a *.bak para poder recuperarla.",
            Self::Link => "Enlaza el perfil de Romaslator con el directorio origen; ambos comparten datos.",
            Self::StartFresh => "No importa nada; crea un perfil limpio en %APPDATA%\\romaslator.",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmulatorProfile {
    pub id: &'static str,
    pub name: &'static str,
    pub appdata_name: &'static str,
    pub unix_name: &'static str,
    pub data_dirs: Vec<&'static str>,
}

impl EmulatorProfile {
    pub fn known() -> Vec<Self> {
        vec![
            Self {
                id: "lichii",
                name: "Perfil compatible principal",
                appdata_name: "lichii",
                unix_name: "lichii",
                data_dirs: vec!["config", "saves", "sdmc", "nand", "load", "cache"],
            },
            Self {
                id: "eden",
                name: "Perfil compatible secundario",
                appdata_name: "eden",
                unix_name: "eden",
                data_dirs: vec!["config", "saves", "sdmc", "nand", "load", "cache"],
            },
            Self {
                id: "yuzu",
                name: "yuzu",
                appdata_name: "yuzu",
                unix_name: "yuzu",
                data_dirs: vec!["config", "saves", "sdmc", "nand", "load", "cache"],
            },
            Self {
                id: "sudachi",
                name: "Sudachi",
                appdata_name: "sudachi",
                unix_name: "sudachi",
                data_dirs: vec!["config", "saves", "sdmc", "nand", "load", "cache"],
            },
            Self {
                id: "ryujinx",
                name: "Ryujinx",
                appdata_name: "Ryujinx",
                unix_name: "Ryujinx",
                data_dirs: vec!["Config", "save", "sdcard", "mods", "cache"],
            },
        ]
    }

    pub fn candidates(&self) -> Vec<PathBuf> {
        let mut out = Vec::new();
        if let Some(appdata) = std::env::var_os("APPDATA").map(PathBuf::from) {
            out.push(appdata.join(self.appdata_name));
        }
        if let Some(home) = dirs::home_dir() {
            out.push(home.join(".local").join("share").join(self.unix_name));
            out.push(home.join(".config").join(self.unix_name));
            out.push(home.join(".cache").join(self.unix_name));
        }
        out
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedProfile {
    pub id: String,
    pub name: String,
    pub path: PathBuf,
    pub file_count: usize,
    pub size_bytes: u64,
    pub has_saves: bool,
    pub has_config: bool,
    pub has_sdmc: bool,
    pub has_portable_user: bool,
}

/// Locate an existing Lichii profile directory (case-insensitive on Windows).
pub fn lichii_profile_dir() -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Some(appdata) = std::env::var_os("APPDATA").map(PathBuf::from) {
        candidates.push(appdata.join("Lichii"));
        candidates.push(appdata.join("lichii"));
    }
    if let Some(home) = dirs::home_dir() {
        candidates.push(home.join(".local").join("share").join("lichii"));
        candidates.push(home.join(".config").join("lichii"));
    }
    candidates.into_iter().find(|p| {
        p.is_dir()
            && ["config", "saves", "mis_saves", "sdmc", "nand", "load", "keys", "cache", "artwork"]
                .iter()
                .any(|d| p.join(d).is_dir())
    })
}

/// Read the absolute game directories configured in Lichii's `qt-config.ini`.
/// Special Lichii virtual roots (SDMC, UserNAND, SysNAND) are skipped.
pub fn read_lichii_game_dirs(profile_root: &Path) -> Vec<PathBuf> {
    let text = std::fs::read_to_string(profile_root.join("config").join("qt-config.ini")).unwrap_or_default();
    let mut out = Vec::new();
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else { continue };
        if !(key.starts_with("Paths\\gamedirs\\") || key.starts_with("Paths/gamedirs/"))
            || !key.to_ascii_lowercase().ends_with("\\path")
        {
            continue;
        }
        let value = value.trim();
        let lower = value.to_ascii_lowercase();
        if lower.is_empty()
            || lower == "sdmc"
            || lower == "usernand"
            || lower == "sysnand"
            || lower.starts_with("sdmc\\")
            || lower.starts_with("sdmc/")
        {
            continue;
        }
        let path = PathBuf::from(value);
        if path.is_absolute() && path.is_dir() && !out.contains(&path) {
            out.push(path);
        }
    }
    out
}

/// Append Lichii's configured game directories to the library roots.
pub fn merge_lichii_game_dirs(cfg: &mut crate::config::AppConfig) -> usize {
    let Some(root) = lichii_profile_dir() else { return 0 };
    let mut added = 0;
    for dir in read_lichii_game_dirs(&root) {
        if !cfg.library_roots.contains(&dir) {
            cfg.library_roots.push(dir);
            added += 1;
        }
    }
    added
}

/// On a first launch with no saved Romaslator config, adopt the existing Lichii
/// profile into the Romaslator profile root and pick up its game directories.
/// Later launches never recopy because the completion is recorded in history.
pub fn auto_adopt_lichii(cfg: &mut crate::config::AppConfig) -> Option<ImportRecord> {
    let root = crate::config::config_dir();
    let added = merge_lichii_game_dirs(cfg);
    let state = ImportState::load();
    let already_imported = state
        .history
        .iter()
        .any(|r| r.profile_id == "lichii" && r.destination == root);
    if root.join("import_dismissed").exists()
        || crate::config::AppConfig::config_file().is_file()
        || already_imported
    {
        if added > 0 {
            let _ = cfg.save();
        }
        return None;
    }
    let src = lichii_profile_dir()?;
    if src == root {
        return None;
    }
    let stats = dir_stats(&src, 50_000);
    let profile = DetectedProfile {
        id: "lichii".into(),
        name: "Perfil compatible principal".into(),
        path: src.clone(),
        file_count: stats.0,
        size_bytes: stats.1,
        has_saves: src.join("saves").is_dir() || src.join("mis_saves").is_dir(),
        has_config: src.join("config").is_dir(),
        has_sdmc: src.join("sdmc").is_dir(),
        has_portable_user: false,
    };
    let record = execute_import(&profile, ImportMode::KeepOldData, &root).ok()?;
    let _ = merge_lichii_game_dirs(cfg);
    let _ = cfg.save();
    let _ = std::fs::write(root.join("import_dismissed"), "1");
    Some(record)
}

pub fn detect_profiles(portable_user: Option<&Path>) -> Vec<DetectedProfile> {
    let mut found = Vec::new();
    for profile in EmulatorProfile::known() {
        for candidate in profile.candidates() {
            if !candidate.is_dir() {
                continue;
            }
            let stats = dir_stats(&candidate, 50_000);
            let lower = candidate.to_string_lossy().to_lowercase();
            let has_saves = profile.data_dirs.iter().any(|d| {
                candidate.join(d).is_dir() && d.to_lowercase().contains("save")
            }) || lower.contains("save");
            let has_config = profile.data_dirs.iter().any(|d| {
                candidate.join(d).is_dir() && d.to_lowercase().contains("config")
            });
            let has_sdmc = profile.data_dirs.iter().any(|d| {
                candidate.join(d).is_dir()
                    && (d.to_lowercase().contains("sdmc") || d.to_lowercase().contains("sdcard"))
            });
            found.push(DetectedProfile {
                id: profile.id.to_owned(),
                name: profile.name.to_owned(),
                path: candidate,
                file_count: stats.0,
                size_bytes: stats.1,
                has_saves,
                has_config,
                has_sdmc,
                has_portable_user: portable_user.is_some(),
            });
            break;
        }
    }
    found
}

fn dir_stats(root: &Path, max_files: usize) -> (usize, u64) {
    let mut files = 0usize;
    let mut bytes = 0u64;
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        for entry in rd.flatten() {
            let p = entry.path();
            if p.is_dir() {
                stack.push(p);
            } else if let Ok(m) = entry.metadata() {
                files += 1;
                bytes = bytes.saturating_add(m.len());
                if files >= max_files {
                    return (files, bytes);
                }
            }
        }
    }
    (files, bytes)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportRecord {
    pub profile_id: String,
    pub profile_name: String,
    pub source: PathBuf,
    pub mode: ImportMode,
    pub destination: PathBuf,
    pub backup: Option<PathBuf>,
    pub source_backup: Option<PathBuf>,
    pub completed_at: chrono::DateTime<chrono::Utc>,
    pub copied_files: usize,
    pub copied_bytes: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ImportState {
    pub history: Vec<ImportRecord>,
    pub interrupted: Option<ImportRecord>,
}

impl ImportState {
    pub fn file() -> PathBuf {
        crate::config::data_dir().join("import_state.json")
    }

    pub fn load() -> Self {
        std::fs::read_to_string(Self::file())
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> Result<(), String> {
        let file = Self::file();
        if let Some(p) = file.parent() {
            std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        std::fs::write(&file, serde_json::to_string_pretty(self).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())
    }
}

/// Execute a profile import. Existing destination data is never merged or
/// deleted: it is moved into a timestamped backup sibling directory first.
pub fn execute_import(
    profile: &DetectedProfile,
    mode: ImportMode,
    destination_root: &Path,
) -> Result<ImportRecord, String> {
    if mode == ImportMode::StartFresh {
        std::fs::create_dir_all(destination_root).map_err(|e| e.to_string())?;
        return Ok(ImportRecord {
            profile_id: profile.id.clone(),
            profile_name: profile.name.clone(),
            source: profile.path.clone(),
            mode,
            destination: destination_root.to_path_buf(),
            backup: None,
            source_backup: None,
            completed_at: chrono::Utc::now(),
            copied_files: 0,
            copied_bytes: 0,
        });
    }
    if !profile.path.is_dir() {
        return Err(format!("Perfil origen inexistente: {}", profile.path.display()));
    }

    let stamp = chrono::Utc::now().format("%Y%m%d_%H%M%S").to_string();
    let mut state = ImportState::load();
    let mut backup = None;
    let mut source_backup = None;
    let is_root = destination_root == crate::config::config_dir();

    if mode == ImportMode::Link {
        if is_root && destination_root.exists() {
            let dest_bak = destination_root.with_file_name(format!(
                "{}_backup_{stamp}",
                destination_root.file_name().unwrap_or_default().to_string_lossy()
            ));
            if dest_bak.exists() {
                return Err(format!("Ya existe el respaldo: {}", dest_bak.display()));
            }
            std::fs::rename(destination_root, &dest_bak).map_err(|e| format!("Respaldo destino: {e}"))?;
            backup = Some(dest_bak.clone());
            if let Err(e) = link_directory(&profile.path, destination_root) {
                let _ = std::fs::remove_dir_all(destination_root);
                let _ = std::fs::rename(&dest_bak, destination_root);
                return Err(e);
            }
        } else {
            link_directory(&profile.path, destination_root)?;
        }
        let record = ImportRecord {
            profile_id: profile.id.clone(),
            profile_name: profile.name.clone(),
            source: profile.path.clone(),
            mode,
            destination: destination_root.to_path_buf(),
            backup,
            source_backup: None,
            completed_at: chrono::Utc::now(),
            copied_files: profile.file_count,
            copied_bytes: profile.size_bytes,
        };
        state.interrupted = None;
        state.history.push(record.clone());
        state.save()?;
        return Ok(record);
    }

    if is_root {
        std::fs::create_dir_all(destination_root).map_err(|e| e.to_string())?;
    } else if destination_root.exists() {
        let dest_bak = destination_root.with_file_name(format!(
            "{}_backup_{stamp}",
            destination_root.file_name().unwrap_or_default().to_string_lossy()
        ));
        if dest_bak.exists() {
            return Err(format!("Ya existe el respaldo: {}", dest_bak.display()));
        }
        std::fs::rename(destination_root, &dest_bak).map_err(|e| format!("Respaldo destino: {e}"))?;
        backup = Some(dest_bak);
    }

    let record = ImportRecord {
        profile_id: profile.id.clone(),
        profile_name: profile.name.clone(),
        source: profile.path.clone(),
        mode,
        destination: destination_root.to_path_buf(),
        backup: backup.clone(),
        source_backup: None,
        completed_at: chrono::Utc::now(),
        copied_files: 0,
        copied_bytes: 0,
    };
    state.interrupted = Some(record.clone());
    let _ = state.save();

    let result: Result<(usize, u64, Option<PathBuf>), String> = if is_root {
        merge_profile_root(&profile.path, destination_root, &stamp)
    } else {
        copy_tree(&profile.path, destination_root, 200_000, 32 * 1024 * 1024 * 1024)
            .map(|(files, bytes)| (files, bytes, None))
    };

    match result {
        Ok((files, bytes, merged_backup)) => {
            if merged_backup.is_some() {
                backup = merged_backup;
            }
            if mode == ImportMode::Move {
                let src_bak = profile.path.with_file_name(format!(
                    "{}.bak-{stamp}",
                    profile.path.file_name().unwrap_or_default().to_string_lossy()
                ));
                if !src_bak.exists() {
                    std::fs::rename(&profile.path, &src_bak)
                        .map_err(|e| format!("No se pudo respaldar el origen: {e}"))?;
                    source_backup = Some(src_bak);
                }
            }
            let done = ImportRecord {
                copied_files: files,
                copied_bytes: bytes,
                backup: backup.clone(),
                source_backup,
                ..record
            };
            state.interrupted = None;
            state.history.push(done.clone());
            state.save()?;
            Ok(done)
        }
        Err(e) => Err(format!("Importación interrumpida ({e}); se ofrecerá recuperación al relanzar")),
    }
}

/// Merge a source profile into the Romaslator profile root without deleting
/// unrelated files (config, import state). Each conflicting top-level entry is
/// backed up individually before being replaced.
fn merge_profile_root(
    src_root: &Path,
    dst_root: &Path,
    stamp: &str,
) -> Result<(usize, u64, Option<PathBuf>), String> {
    std::fs::create_dir_all(dst_root).map_err(|e| e.to_string())?;
    let mut total_files = 0usize;
    let mut total_bytes = 0u64;
    let mut backup_root: Option<PathBuf> = None;
    let entries = std::fs::read_dir(src_root).map_err(|e| e.to_string())?;
    for entry in entries.flatten() {
        let src = entry.path();
        let name = entry.file_name();
        let dst = dst_root.join(&name);
        if dst.exists() {
            let bak_dir = backup_root
                .get_or_insert_with(|| dst_root.join(format!("_import_backup_{stamp}")))
                .clone();
            std::fs::create_dir_all(&bak_dir).map_err(|e| e.to_string())?;
            let bak_target = bak_dir.join(&name);
            if !bak_target.exists() {
                std::fs::rename(&dst, &bak_target).map_err(|e| format!("Respaldo {}: {e}", dst.display()))?;
            }
        }
        if src.is_dir() {
            let (files, bytes) = copy_tree(&src, &dst, 200_000, 32 * 1024 * 1024 * 1024)?;
            total_files += files;
            total_bytes = total_bytes.saturating_add(bytes);
        } else if src.is_file() {
            std::fs::copy(&src, &dst).map_err(|e| format!("{}: {e}", src.display()))?;
            total_files += 1;
            total_bytes = total_bytes.saturating_add(entry.metadata().map(|m| m.len()).unwrap_or(0));
        }
    }
    Ok((total_files, total_bytes, backup_root))
}

fn copy_tree(src: &Path, dst: &Path, max_files: usize, max_bytes: u64) -> Result<(usize, u64), String> {
    std::fs::create_dir_all(dst).map_err(|e| e.to_string())?;
    let mut files = 0usize;
    let mut bytes = 0u64;
    let mut stack = vec![src.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let rel = dir.strip_prefix(src).map_err(|e| e.to_string())?;
        let target_dir = if rel.as_os_str().is_empty() { dst.to_path_buf() } else { dst.join(rel) };
        std::fs::create_dir_all(&target_dir).map_err(|e| e.to_string())?;
        for entry in std::fs::read_dir(&dir).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            let p = entry.path();
            let rel_file = p.strip_prefix(src).map_err(|e| e.to_string())?;
            let target = dst.join(rel_file);
            if p.is_dir() {
                stack.push(p);
            } else if p.is_file() {
                files += 1;
                if files > max_files || bytes > max_bytes {
                    return Err("Límite de importación superado".into());
                }
                let len = entry.metadata().map(|m| m.len()).unwrap_or(0);
                bytes = bytes.saturating_add(len);
                std::fs::copy(&p, &target).map_err(|e| format!("{}: {e}", p.display()))?;
            }
        }
    }
    Ok((files, bytes))
}

#[cfg(windows)]
fn link_directory(src: &Path, dst: &Path) -> Result<(), String> {
    if dst.exists() {
        return Err(format!("Ya existe: {}", dst.display()));
    }
    if let Some(parent) = dst.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let out = std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(dst)
        .arg(src)
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(format!(
            "mklink /J falló: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(())
}

#[cfg(not(windows))]
fn link_directory(src: &Path, dst: &Path) -> Result<(), String> {
    std::os::unix::fs::symlink(src, dst).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_profiles_have_expected_entries() {
        let all = EmulatorProfile::known();
        assert!(all.iter().any(|p| p.id == "lichii"));
        assert!(all.iter().any(|p| p.id == "eden"));
        assert!(all.iter().any(|p| p.id == "yuzu"));
        assert!(all.iter().any(|p| p.id == "sudachi"));
    }

    #[test]
    fn copy_tree_preserves_nested_structure() {
        let base = std::env::temp_dir().join(format!("romaslator_import_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let src = base.join("src");
        let dst = base.join("dst");
        std::fs::create_dir_all(src.join("saves/0000")).unwrap();
        std::fs::write(src.join("saves/0000/data.bin"), b"hello").unwrap();
        let (files, bytes) = copy_tree(&src, &dst, 100, 1024).unwrap();
        assert_eq!(files, 1);
        assert_eq!(bytes, 5);
        assert_eq!(std::fs::read(dst.join("saves/0000/data.bin")).unwrap(), b"hello");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn import_modes_have_labels() {
        for mode in [ImportMode::KeepOldData, ImportMode::Move, ImportMode::Link, ImportMode::StartFresh] {
            assert!(!mode.label().is_empty());
            assert!(!mode.description().is_empty());
        }
    }

    #[test]
    fn read_lichii_game_dirs_skips_virtual_roots() {
        let base = std::env::temp_dir().join(format!("romaslator_qt_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("config")).unwrap();
        let games = base.join("games");
        std::fs::create_dir_all(&games).unwrap();
        let ini = "Paths\\gamedirs\\size=3\nPaths\\gamedirs\\1\\path=SDMC\nPaths\\gamedirs\\2\\path=UserNAND\n";
        let ini = format!("{ini}Paths\\gamedirs\\3\\path={}\n", games.display());
        std::fs::write(base.join("config/qt-config.ini"), ini).unwrap();
        let dirs = read_lichii_game_dirs(&base);
        assert_eq!(dirs, vec![games]);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn merge_profile_root_keeps_unrelated_files_and_backs_up_conflicts() {
        let base = std::env::temp_dir().join(format!("romaslator_merge_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let src = base.join("src");
        let dst = base.join("dst");
        std::fs::create_dir_all(src.join("mis_saves/0400A3A01EE4C000_Pokopia")).unwrap();
        std::fs::write(src.join("mis_saves/0400A3A01EE4C000_Pokopia/data.bin"), b"save").unwrap();
        std::fs::create_dir_all(&dst).unwrap();
        std::fs::write(dst.join("romaslator.json"), b"{}").unwrap();
        std::fs::create_dir_all(dst.join("mis_saves/OLD")).unwrap();
        std::fs::write(dst.join("mis_saves/OLD/data.bin"), b"old").unwrap();
        let (files, bytes, backup) = merge_profile_root(&src, &dst, "20260101_000000").unwrap();
        assert_eq!(files, 1);
        assert_eq!(bytes, 4);
        assert_eq!(std::fs::read(dst.join("mis_saves/0400A3A01EE4C000_Pokopia/data.bin")).unwrap(), b"save");
        assert_eq!(std::fs::read(dst.join("romaslator.json")).unwrap(), b"{}");
        assert_eq!(
            std::fs::read(backup.unwrap().join("mis_saves/OLD/data.bin")).unwrap(),
            b"old"
        );
        let _ = std::fs::remove_dir_all(&base);
    }
}
