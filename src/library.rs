//! Game library scanner, header inspection, per-game add-ons and saved metadata.

use crate::config::data_dir;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

const MAX_SCAN_FILES: usize = 20_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameFormat {
    Nsp,
    Xci,
    Nro,
    Nca,
    Other,
}

impl GameFormat {
    pub fn from_ext(ext: &str) -> Self {
        match ext.to_ascii_lowercase().as_str() {
            "nsp" => Self::Nsp,
            "xci" => Self::Xci,
            "nro" => Self::Nro,
            "nca" => Self::Nca,
            _ => Self::Other,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Nsp => "NSP",
            Self::Xci => "XCI",
            Self::Nro => "NRO",
            Self::Nca => "NCA",
            Self::Other => "OTRO",
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PerGameSettings {
    pub enabled_addons: Vec<String>,
    pub frameskip_override: Option<u32>,
    pub resolution_scale_override: Option<f32>,
    pub compatibility: Option<String>,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameEntry {
    pub title_id: String,
    pub title: String,
    pub path: PathBuf,
    pub format: GameFormat,
    pub size_bytes: u64,
    pub publisher: String,
    pub version: String,
    pub playtime_minutes: u64,
    pub last_played: Option<DateTime<Utc>>,
    pub favorite: bool,
    pub per_game: PerGameSettings,
    pub cover_path: Option<PathBuf>,
    pub detected_container: String,
}

impl GameEntry {
    pub fn from_path(path: &Path) -> Self {
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        let format = GameFormat::from_ext(ext);
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("Desconocido");
        let title_id = extract_title_id(stem).unwrap_or_else(|| format!("CUSTOM-{:016X}", stable_hash(stem)));
        let title = clean_title(stem);
        let size_bytes = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
        let detected_container = inspect_magic(path);
        let version = extract_bracket(stem, "v").unwrap_or_default();
        let cover_path = find_cover(path, &title_id);
        Self {
            title_id,
            title,
            path: path.to_path_buf(),
            format,
            size_bytes,
            publisher: String::new(),
            version,
            playtime_minutes: 0,
            last_played: None,
            favorite: false,
            per_game: PerGameSettings::default(),
            cover_path,
            detected_container,
        }
    }

    pub fn size_label(&self) -> String {
        let mb = self.size_bytes as f64 / (1024.0 * 1024.0);
        if mb >= 1024.0 {
            format!("{:.2} GB", mb / 1024.0)
        } else {
            format!("{mb:.1} MB")
        }
    }
}

fn clean_title(stem: &str) -> String {
    let mut out = String::new();
    for token in stem.split(['[', '(']) {
        let t = token.trim();
        if !t.is_empty() && !t.chars().all(|c| c.is_ascii_hexdigit() || c == ' ') {
            if !out.is_empty() {
                out.push(' ');
            }
            out.push_str(t);
        }
    }
    let out = out.replace('_', " ").trim().to_owned();
    if out.is_empty() { stem.to_owned() } else { out }
}

fn extract_title_id(stem: &str) -> Option<String> {
    for part in stem.split(['[', ']']) {
        let p = part.trim();
        if p.len() == 16 && p.chars().all(|c| c.is_ascii_hexdigit()) {
            return Some(p.to_ascii_uppercase());
        }
    }
    None
}

fn extract_bracket(stem: &str, prefix: &str) -> Option<String> {
    for part in stem.split(['[', ']']) {
        let p = part.trim();
        if let Some(rest) = p.strip_prefix(prefix) {
            if !rest.is_empty() {
                return Some(rest.to_owned());
            }
        }
    }
    None
}

fn stable_hash(s: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    s.hash(&mut hasher);
    hasher.finish()
}

fn inspect_magic(path: &Path) -> String {
    let mut buf = [0u8; 8];
    match std::fs::File::open(path).and_then(|mut f| std::io::Read::read(&mut f, &mut buf)) {
        Ok(4..) => match &buf[0..4] {
            b"PFS0" => "PFS0 (NSP)".into(),
            b"HFS0" => "HFS0".into(),
            b"HEAD" => "XCI HEAD".into(),
            b"NRO0" => "NRO0 (Homebrew)".into(),
            b"NAX0" => "NAX0".into(),
            _ => "Binario sin cabecera conocida".into(),
        },
        _ => "No legible".into(),
    }
}

fn find_cover(dir: &Path, title_id: &str) -> Option<PathBuf> {
    let candidates = [
        dir.join(format!("{title_id}.jpg")),
        dir.join(format!("{title_id}.png")),
        dir.join("cover.jpg"),
        dir.join("cover.png"),
    ];
    candidates.into_iter().find(|p| p.is_file())
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Library {
    pub games: Vec<GameEntry>,
    pub addons: HashMap<String, Vec<String>>,
}

impl Library {
    pub fn file() -> PathBuf {
        data_dir().join("library.json")
    }

    pub fn load() -> Self {
        std::fs::read_to_string(Self::file())
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> Result<(), String> {
        let file = Self::file();
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(&file, text).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn scan_roots(&mut self, roots: &[PathBuf]) -> usize {
        let mut found = 0usize;
        for root in roots {
            if !root.is_dir() {
                continue;
            }
            let mut seen = 0usize;
            for entry in WalkDir::new(root)
                .max_depth(5)
                .into_iter()
                .filter_map(Result::ok)
                .filter(|e| e.file_type().is_file())
            {
                seen += 1;
                if seen > MAX_SCAN_FILES {
                    break;
                }
                let ext = entry.path().extension().and_then(|e| e.to_str()).unwrap_or("");
                if matches!(ext.to_ascii_lowercase().as_str(), "nsp" | "xci" | "nro" | "nca") {
                    let p = entry.path();
                    if let Some(existing) = self.games.iter_mut().find(|g| g.path == p) {
                        existing.size_bytes = std::fs::metadata(p).map(|m| m.len()).unwrap_or(0);
                        existing.cover_path = find_cover(p.parent().unwrap_or(root), &existing.title_id);
                    } else {
                        self.games.push(GameEntry::from_path(p));
                    }
                    found += 1;
                }
            }
        }
        self.scan_addons();
        self.games.sort_by(|a, b| b.favorite.cmp(&a.favorite).then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase())));
        found
    }

    pub fn add_file(&mut self, path: PathBuf) -> bool {
        if !path.is_file() {
            return false;
        }
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
        if !matches!(ext.as_str(), "nsp" | "xci" | "nro" | "nca") {
            return false;
        }
        if self.games.iter().any(|g| g.path == path) {
            return false;
        }
        self.games.push(GameEntry::from_path(&path));
        self.scan_addons();
        true
    }

    /// Discover update/DLC/mod files sharing a title ID in the same folders.
    pub fn scan_addons(&mut self) {
        self.addons.clear();
        let mut dirs: Vec<PathBuf> = self.games.iter().filter_map(|g| g.path.parent().map(Path::to_path_buf)).collect();
        dirs.sort();
        dirs.dedup();
        for dir in dirs {
            let Ok(rd) = std::fs::read_dir(&dir) else { continue };
            let mut count = 0usize;
            for file in rd.flatten() {
                count += 1;
                if count > 2000 { break; }
                let path = file.path();
                let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else { continue };
                let Some(tid) = extract_title_id(stem) else { continue };
                let label = if stem.contains("[UPD]") || stem.contains("Update") {
                    format!("Actualización · {}", path.file_name().unwrap_or_default().to_string_lossy())
                } else if stem.contains("[DLC]") || stem.contains("DLC") {
                    format!("DLC · {}", path.file_name().unwrap_or_default().to_string_lossy())
                } else if stem.contains("[MOD]") {
                    format!("Parche · {}", path.file_name().unwrap_or_default().to_string_lossy())
                } else {
                    continue;
                };
                self.addons.entry(tid).or_default().push(label);
            }
        }
        for (tid, list) in &self.addons {
            if let Some(game) = self.games.iter_mut().find(|g| &g.title_id == tid) {
                game.per_game.enabled_addons = list.clone();
            }
        }
    }
}
