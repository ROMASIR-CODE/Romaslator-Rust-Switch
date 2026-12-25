//! Mod Store: bundled catalog, ZIP installation, activation, integrity hashing
//! and per-title mod management (RomFS / ExeFS / cheats / framework add-ons).

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use zip::ZipArchive;

const BUNDLED_CATALOG: &str = include_str!("../assets/mod_catalog.json");
const MAX_ARCHIVE_BYTES: u64 = 512 * 1024 * 1024;
const MAX_ENTRIES: usize = 4096;
const MAX_UNCOMPRESSED: u64 = 2 * 1024 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ModCategory {
    Graphics,
    Performance,
    Gameplay,
    Translation,
    Cheats,
    Framework,
    Audio,
}

impl ModCategory {
    pub fn label(self) -> &'static str {
        match self {
            Self::Graphics => "Gráficos",
            Self::Performance => "Rendimiento",
            Self::Gameplay => "Jugabilidad",
            Self::Translation => "Traducción",
            Self::Cheats => "Trucos",
            Self::Framework => "Framework",
            Self::Audio => "Audio",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogEntry {
    pub id: String,
    pub name: String,
    pub version: String,
    pub author: String,
    pub category: ModCategory,
    pub description: String,
    pub title_ids: Vec<String>,
    pub file_name: String,
    pub sha256: Option<String>,
    pub source_url: String,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModCatalog {
    pub schema: u32,
    pub updated: String,
    pub entries: Vec<CatalogEntry>,
}

fn strip_bom(s: &str) -> &str {
    s.strip_prefix('\u{FEFF}').unwrap_or(s)
}

impl ModCatalog {
    pub fn bundled() -> Self {
        serde_json::from_str(strip_bom(BUNDLED_CATALOG)).unwrap_or_else(|_| Self {
            schema: 1,
            updated: String::new(),
            entries: Vec::new(),
        })
    }

    pub fn from_file(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("Catalogo: {e}"))?;
        serde_json::from_str(strip_bom(&text)).map_err(|e| format!("Catalogo JSON invalido: {e}"))
    }

    pub fn entries_for(&self, title_id: &str) -> Vec<&CatalogEntry> {
        self.entries
            .iter()
            .filter(|e| e.title_ids.iter().any(|t| t == title_id))
            .collect()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledMod {
    pub id: String,
    pub name: String,
    pub version: String,
    pub category: ModCategory,
    pub title_ids: Vec<String>,
    pub folder: String,
    pub enabled: bool,
    pub sha256: String,
    pub size_bytes: u64,
    pub installed_at: chrono::DateTime<chrono::Utc>,
    pub enabled_for: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ModStoreState {
    pub installed: Vec<InstalledMod>,
}

impl ModStoreState {
    pub fn file(mods_dir: &Path) -> PathBuf {
        mods_dir.join("installed_mods.json")
    }

    pub fn load(mods_dir: &Path) -> Self {
        std::fs::read_to_string(Self::file(mods_dir))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, mods_dir: &Path) -> Result<(), String> {
        std::fs::create_dir_all(mods_dir).map_err(|e| e.to_string())?;
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(Self::file(mods_dir), text).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn active_for(&self, title_id: &str) -> Vec<&InstalledMod> {
        self.installed
            .iter()
            .filter(|m| m.enabled && m.enabled_for.iter().any(|t| t == title_id))
            .collect()
    }

    pub fn toggle(&mut self, index: usize) {
        if let Some(m) = self.installed.get_mut(index) {
            m.enabled = !m.enabled;
        }
    }

    pub fn toggle_for_title(&mut self, index: usize, title_id: &str) {
        if let Some(m) = self.installed.get_mut(index) {
            if let Some(pos) = m.enabled_for.iter().position(|t| t == title_id) {
                m.enabled_for.remove(pos);
            } else {
                m.enabled_for.push(title_id.to_owned());
            }
            m.enabled = !m.enabled_for.is_empty();
        }
    }
}

pub struct ModStore {
    pub catalog: ModCatalog,
    pub state: ModStoreState,
    pub mods_dir: PathBuf,
    pub last_error: Option<String>,
}

impl ModStore {
    pub fn new(mods_dir: PathBuf) -> Self {
        let _ = std::fs::create_dir_all(&mods_dir);
        Self {
            catalog: ModCatalog::bundled(),
            state: ModStoreState::load(&mods_dir),
            mods_dir,
            last_error: None,
        }
    }

    pub fn error(&self) -> Option<&str> {
        self.last_error.as_deref()
    }

    pub fn save(&self) -> Result<(), String> {
        self.state.save(&self.mods_dir)
    }

    pub fn replace_catalog(&mut self, catalog: ModCatalog) {
        self.catalog = catalog;
    }

    /// Install a mod from a `.zip` archive, sanitising paths and verifying size.
    /// Returns the installed record; archives with unsafe paths are rejected whole.
    pub fn install_zip(
        &mut self,
        archive_path: &Path,
        entry: Option<&CatalogEntry>,
    ) -> Result<InstalledMod, String> {
        let meta = std::fs::metadata(archive_path).map_err(|e| format!("Archivo: {e}"))?;
        if meta.len() > MAX_ARCHIVE_BYTES {
            return Err("El ZIP supera el límite de 512 MB".into());
        }
        let sha256 = file_sha256(archive_path)?;
        if let Some(expected) = entry.and_then(|e| e.sha256.as_deref()) {
            if !expected.is_empty() && !expected.eq_ignore_ascii_case(&sha256) {
                return Err(format!(
                    "SHA256 no coincide: esperado {expected}, obtenido {sha256}"
                ));
            }
        }

        let stem = archive_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("mod");
        let id = entry
            .map(|e| e.id.clone())
            .unwrap_or_else(|| slugify(stem));
        let folder = sanitize_filename(&format!("{id}_{}", &sha256[..8]));
        let target_dir = self.mods_dir.join(&folder);
        let temp_dir = self.mods_dir.join(format!(".tmp_{folder}"));
        if temp_dir.exists() {
            std::fs::remove_dir_all(&temp_dir).map_err(|e| e.to_string())?;
        }
        std::fs::create_dir_all(&temp_dir).map_err(|e| e.to_string())?;

        let file = std::fs::File::open(archive_path).map_err(|e| e.to_string())?;
        let mut zip = ZipArchive::new(file).map_err(|e| format!("ZIP inválido: {e}"))?;
        let mut total = 0u64;
        let mut extracted = 0usize;
        let mut result = Err("El ZIP está vacío".into());

        for i in 0..zip.len() {
            let mut item = zip.by_index(i).map_err(|e| e.to_string())?;
            extracted += 1;
            if extracted > MAX_ENTRIES {
                result = Err("Demasiados archivos en el ZIP".into());
                break;
            }
            let name = item.name().replace('\\', "/");
            let rel = safe_relative(&name);
            if rel.as_os_str().is_empty() {
                continue;
            }
            let dest = temp_dir.join(&rel);
            if item.is_dir() {
                if let Err(e) = std::fs::create_dir_all(&dest) {
                    result = Err(format!("Directorio: {e}"));
                    break;
                }
                continue;
            }
            if let Some(parent) = dest.parent() {
                if let Err(e) = std::fs::create_dir_all(parent) {
                    result = Err(format!("Directorio: {e}"));
                    break;
                }
            }
            total += item.size();
            if total > MAX_UNCOMPRESSED {
                result = Err("El ZIP descomprimido supera 2 GB".into());
                break;
            }
            let mut out = match std::fs::File::create(&dest) {
                Ok(f) => f,
                Err(e) => {
                    result = Err(format!("Crear archivo: {e}"));
                    break;
                }
            };
            let mut buf = [0u8; 64 * 1024];
            loop {
                match item.read(&mut buf) {
                    Ok(0) => break,
                    Ok(n) => {
                        if let Err(e) = out.write_all(&buf[..n]) {
                            result = Err(format!("Escribir: {e}"));
                            break;
                        }
                    }
                    Err(e) => {
                        result = Err(format!("Descomprimir: {e}"));
                        break;
                    }
                }
            }
            if result.is_err() {
                break;
            }
        }

        if result.is_err() {
            let _ = std::fs::remove_dir_all(&temp_dir);
            self.last_error = result.as_ref().err().map(|s| s.to_string());
            return result;
        }

        if target_dir.exists() {
            std::fs::remove_dir_all(&target_dir).map_err(|e| e.to_string())?;
        }
        std::fs::rename(&temp_dir, &target_dir).map_err(|e| e.to_string())?;

        let record = InstalledMod {
            name: entry.map(|e| e.name.clone()).unwrap_or_else(|| stem.to_owned()),
            version: entry.map(|e| e.version.clone()).unwrap_or_else(|| "1.0".into()),
            category: entry.map(|e| e.category).unwrap_or(ModCategory::Gameplay),
            title_ids: entry.map(|e| e.title_ids.clone()).unwrap_or_default(),
            id,
            folder,
            enabled: true,
            sha256,
            size_bytes: total,
            installed_at: chrono::Utc::now(),
            enabled_for: Vec::new(),
        };
        if let Some(pos) = self.state.installed.iter().position(|m| m.id == record.id) {
            self.state.installed[pos] = record.clone();
        } else {
            self.state.installed.push(record.clone());
        }
        if let Err(e) = self.save() {
            self.last_error = Some(e.clone());
            return Err(e);
        }
        self.last_error = None;
        Ok(record)
    }

    pub fn uninstall(&mut self, index: usize) -> Result<(), String> {
        let Some(record) = self.state.installed.get(index).cloned() else {
            return Err("Índice de mod inválido".into());
        };
        let dir = self.mods_dir.join(&record.folder);
        if dir.exists() {
            std::fs::remove_dir_all(&dir).map_err(|e| format!("Borrar mod: {e}"))?;
        }
        self.state.installed.remove(index);
        self.save()
    }

    /// Build the effective overlay list for a title: enabled store mods plus any
    /// manually dropped subfolders (Lichii/Eden `load/<TITLE_ID>` layout).
    pub fn effective_paths(&self, title_id: &str) -> Vec<PathBuf> {
        let mut paths = Vec::new();
        for m in self.state.active_for(title_id) {
            let p = self.mods_dir.join(&m.folder);
            if p.is_dir() {
                paths.push(p);
            }
        }
        let root = crate::config::config_dir();
        let load_candidates = [
            self.mods_dir.join("load").join(title_id),
            root.join("load").join(title_id),
        ];
        for load_dir in load_candidates {
            if let Ok(rd) = std::fs::read_dir(&load_dir) {
                for f in rd.flatten().take(256) {
                    let p = f.path();
                    if p.is_dir() && !paths.contains(&p) {
                        paths.push(p);
                    }
                }
            }
        }
        let sdmc_mods = root.join("sdmc").join("ultimate").join("mods");
        if sdmc_mods.is_dir() && !paths.contains(&sdmc_mods) {
            paths.push(sdmc_mods);
        }
        paths
    }
}

fn safe_relative(name: &str) -> PathBuf {
    let mut out = PathBuf::new();
    for comp in Path::new(name).components() {
        match comp {
            Component::Normal(part) => {
                let s = part.to_string_lossy();
                if s != "." && s != ".." && s.len() <= 128 {
                    out.push(part);
                }
            }
            _ => {}
        }
    }
    out
}

fn sanitize_filename(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .take(64)
        .collect()
}

fn slugify(s: &str) -> String {
    let out: String = s
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' })
        .collect();
    let trimmed = out.trim_matches('-').to_string();
    if trimmed.is_empty() { "mod".into() } else { trimmed }
}

fn file_sha256(path: &Path) -> Result<String, String> {
    let mut hasher = Sha256::new();
    let mut file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 { break; }
        hasher.update(&buf[..n]);
    }
    Ok(hex::encode(hasher.finalize()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_catalog_parses() {
        let cat = ModCatalog::bundled();
        assert!(cat.entries.len() >= 4);
        assert!(cat.entries.iter().all(|e| !e.id.is_empty() && !e.name.is_empty()));
    }

    #[test]
    fn path_sanitisation_blocks_traversal() {
        let p = safe_relative("../../evil/../romfs/ok.bin");
        assert_eq!(p, PathBuf::from("evil/romfs/ok.bin"));
        assert!(safe_relative("/absolute/etc/passwd") == PathBuf::from("absolute/etc/passwd"));
    }

    #[test]
    fn installed_state_roundtrip() {
        let mut s = ModStoreState::default();
        s.installed.push(InstalledMod {
            id: "test".into(),
            name: "Test".into(),
            version: "1".into(),
            category: ModCategory::Graphics,
            title_ids: vec!["0100000000010000".into()],
            folder: "test_1234".into(),
            enabled: true,
            sha256: "00".into(),
            size_bytes: 10,
            installed_at: chrono::Utc::now(),
            enabled_for: vec!["0100000000010000".into()],
        });
        assert_eq!(s.active_for("0100000000010000").len(), 1);
        assert_eq!(s.active_for("0100000000020000").len(), 0);
    }

    #[test]
    fn duplicate_title_ids_are_handled_for_toggle() {
        let mut s = ModStoreState::default();
        s.installed.push(InstalledMod {
            id: "a".into(), name: "A".into(), version: "1".into(),
            category: ModCategory::Cheats, title_ids: vec![], folder: "a".into(),
            enabled: false, sha256: String::new(), size_bytes: 0,
            installed_at: chrono::Utc::now(), enabled_for: vec![],
        });
        s.toggle_for_title(0, "T1");
        assert!(s.installed[0].enabled);
        s.toggle_for_title(0, "T2");
        assert_eq!(s.installed[0].enabled_for.len(), 2);
        s.toggle_for_title(0, "T1");
        assert_eq!(s.installed[0].enabled_for, vec!["T2"]);
    }

    #[test]
    fn slug_and_filename_sanitisers() {
        assert_eq!(slugify("My Cool Mod!"), "my-cool-mod");
        assert_eq!(sanitize_filename("a/b\\c:d"), "a_b_c_d");
    }
}
