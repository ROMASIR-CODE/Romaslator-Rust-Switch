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
                name: "Lichii",
                appdata_name: "lichii",
                unix_name: "lichii",
                data_dirs: vec!["config", "saves", "sdmc", "nand", "load", "cache"],
            },
            Self {
                id: "eden",
                name: "Eden",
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

    if mode == ImportMode::Link {
        link_directory(&profile.path, destination_root)?;
        let record = ImportRecord {
            profile_id: profile.id.clone(),
            profile_name: profile.name.clone(),
            source: profile.path.clone(),
            mode,
            destination: destination_root.to_path_buf(),
            backup: None,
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

    if destination_root.exists() {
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

    match copy_tree(&profile.path, destination_root, 200_000, 32 * 1024 * 1024 * 1024) {
        Ok((files, bytes)) => {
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
}
