//! Game library scanner, header inspection, per-game add-ons and saved metadata.

use crate::config::{config_dir, data_dir};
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
    Nup,
    Other,
}

impl GameFormat {
    pub fn from_ext(ext: &str) -> Self {
        match ext.to_ascii_lowercase().as_str() {
            "nsp" => Self::Nsp,
            "xci" => Self::Xci,
            "nro" => Self::Nro,
            "nca" => Self::Nca,
            "nup" => Self::Nup,
            _ => Self::Other,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Nsp => "NSP",
            Self::Xci => "XCI",
            Self::Nro => "NRO",
            Self::Nca => "NCA",
            Self::Nup => "NUP",
            Self::Other => "OTRO",
        }
    }
}

pub fn is_supported_ext(ext: &str) -> bool {
    matches!(ext.to_ascii_lowercase().as_str(), "nsp" | "xci" | "nro" | "nca" | "nup")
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
        let title_id = extract_title_id(stem)
            .or_else(|| resolve_lichii_title_id(stem))
            .unwrap_or_else(|| format!("CUSTOM-{:016X}", stable_hash(stem)));
        let title = clean_title(stem);
        let size_bytes = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
        let detected_container = inspect_magic(path);
        let version = extract_bracket(stem, "v").unwrap_or_default();
        let cover_path = find_cover(path.parent().unwrap_or(path), &title_id, &title);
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

    /// Locate dedicated wide banner / hero art for this title. Portrait covers
    /// are deliberately excluded so library icons never turn into background banners.
    pub fn banner_path(&self) -> Option<PathBuf> {
        let art = config_dir().join("artwork");
        let custom = art.join("custom").join(&self.title_id);
        let dir = self.path.parent().unwrap_or(std::path::Path::new("."));
        let compact = normalize_name(&self.title);
        let mut candidates = Vec::new();
        for ext in ["jpg", "jpeg", "png", "webp"] {
            candidates.push(custom.join(format!("banner.{ext}")));
        }
        for base in [art.join("banner"), art.join("hero"), art.clone(), dir.join("banner"), dir.to_path_buf()] {
            for ext in ["jpg", "jpeg", "png", "webp"] {
                candidates.push(base.join(format!("{}.{ext}", self.title_id)));
                if !compact.is_empty() {
                    candidates.push(base.join(format!("{compact}.{ext}")));
                }
            }
        }
        if let Some(profile) = crate::core_bridge::lichii_profile_dir() {
            let la = profile.join("artwork");
            for folder in ["banner", "hero"] {
                let base = la.join(folder);
                for ext in ["jpg", "jpeg", "png", "webp"] {
                    candidates.push(base.join(format!("{}.{ext}", self.title_id)));
                }
            }
        }
        candidates.into_iter().find(|p| p.is_file() && is_wide_art(p))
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

fn normalize_name(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// Resolve a title ID from Lichii's `mis_saves/<TITLE_ID>_<GameName>` folders
/// when a game container (such as `.nup`) has no title ID in its filename.
pub fn resolve_lichii_title_id(stem: &str) -> Option<String> {
    let root = config_dir();
    let needle = normalize_name(stem);
    if needle.is_empty() {
        return None;
    }
    for sub in ["mis_saves", "backup_saves_manual", "saves"] {
        let dir = root.join(sub);
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        for entry in rd.flatten().take(4096) {
            let Some(name) = entry.file_name().to_str().map(str::to_owned) else { continue };
            let Some((tid, rest)) = name.split_once('_') else { continue };
            if tid.len() == 16
                && tid.chars().all(|c| c.is_ascii_hexdigit())
                && normalize_name(rest).contains(&needle)
            {
                return Some(tid.to_ascii_uppercase());
            }
        }
    }
    None
}

fn inspect_magic(path: &Path) -> String {
    let mut buf = [0u8; 8];
    match std::fs::File::open(path).and_then(|mut f| std::io::Read::read(&mut f, &mut buf)) {
        Ok(4..) if buf.starts_with(b"NUP") => "NUP".into(),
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

/// Vertical game icons / box art only. Wide banners and heroes are never valid
/// library icons, so their aspect ratio is rejected before selection.
fn is_portrait_art(path: &Path) -> bool {
    let Ok((w, h)) = image::image_dimensions(path) else {
        return false;
    };
    if h == 0 || w == 0 {
        return false;
    }
    (w as f32 / h as f32) <= 1.55
}

fn find_cover(dir: &Path, title_id: &str, title: &str) -> Option<PathBuf> {
    let art = config_dir().join("artwork");
    let custom = art.join("custom").join(title_id);
    let compact = normalize_name(title);
    let mut candidates = vec![
        custom.join("custom.png"),
        custom.join("custom.jpg"),
        custom.join("custom.jpeg"),
    ];
    // Portrait icons already cached for installed games, before any wide art.
    if let Some(profile) = crate::core_bridge::lichii_profile_dir() {
        let icons = profile.join("icons");
        for ext in ["png", "jpg", "jpeg"] {
            candidates.push(icons.join(format!("{title_id}.{ext}")));
        }
        let profile_art = profile.join("artwork");
        for folder in ["", "boxart", "cover", "sgdb"] {
            let base = if folder.is_empty() { profile_art.clone() } else { profile_art.join(folder) };
            for ext in ["png", "jpg", "jpeg"] {
                candidates.push(base.join(format!("{title_id}.{ext}")));
            }
        }
    }
    for ext in ["png", "jpg", "jpeg", "webp"] {
        candidates.push(dir.join(format!("{title_id}.{ext}")));
        candidates.push(art.join(format!("{title_id}.{ext}")));
        candidates.push(art.join("cover").join(format!("{title_id}.{ext}")));
        candidates.push(art.join("boxart").join(format!("{title_id}.{ext}")));
        candidates.push(art.join("sgdb").join(format!("{title_id}.{ext}")));
        candidates.push(art.join("icon").join(format!("{title_id}.{ext}")));
    }
    for ext in ["png", "jpg", "jpeg", "webp"] {
        candidates.push(art.join(format!("{compact}.{ext}")));
        candidates.push(art.join("cover").join(format!("{compact}.{ext}")));
        candidates.push(art.join("boxart").join(format!("{compact}.{ext}")));
        candidates.push(art.join(format!("{title}.{ext}")));
        candidates.push(art.join("cover").join(format!("{title}.{ext}")));
        candidates.push(dir.join(format!("cover.{ext}")));
        candidates.push(dir.join(format!("{title}.{ext}")));
    }
    candidates.into_iter().find(|p| p.is_file() && is_portrait_art(p))
}

pub fn cover_is_valid(path: &Option<PathBuf>) -> bool {
    path.as_ref().is_some_and(|p| p.is_file() && is_portrait_art(p))
}

/// Resolve the current icon for a title id without a full library scan.
pub fn find_cover_for_title(title_id: &str, title: &str) -> Option<PathBuf> {
    find_cover(Path::new("."), title_id, title)
}

fn is_wide_art(path: &Path) -> bool {
    let Ok((w, h)) = image::image_dimensions(path) else {
        return false;
    };
    h > 0 && w as f32 / h as f32 >= 1.35
}

pub fn is_wide_art_path(path: &Path) -> bool {
    is_wide_art(path)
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
        let mut lib: Self = std::fs::read_to_string(Self::file())
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
        for game in &mut lib.games {
            let preferred = game.path.parent().and_then(|dir| {
                find_cover(dir, &game.title_id, &game.title)
            });
            if preferred.is_some() && preferred != game.cover_path {
                game.cover_path = preferred;
            } else if !cover_is_valid(&game.cover_path) {
                game.cover_path = None;
            }
        }
        lib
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
                if is_supported_ext(ext) {
                    let p = entry.path();
                    if let Some(existing) = self.games.iter_mut().find(|g| g.path == p) {
                        existing.size_bytes = std::fs::metadata(p).map(|m| m.len()).unwrap_or(0);
                        if existing.title_id.starts_with("CUSTOM-") {
                            if let Some(stem) = p.file_stem().and_then(|s| s.to_str()) {
                                if let Some(tid) = extract_title_id(stem).or_else(|| resolve_lichii_title_id(stem)) {
                                    existing.title_id = tid;
                                }
                            }
                        }
                        if let Some(art) = find_cover(p.parent().unwrap_or(root), &existing.title_id, &existing.title) {
                            if !cover_is_valid(&existing.cover_path) || Some(&art) != existing.cover_path.as_ref() {
                                existing.cover_path = Some(art);
                            }
                        } else if !cover_is_valid(&existing.cover_path) {
                            existing.cover_path = None;
                        }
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
        if !is_supported_ext(&ext) {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nup_format_and_magic_are_recognised() {
        assert_eq!(GameFormat::from_ext("NUP"), GameFormat::Nup);
        assert_eq!(GameFormat::Nup.label(), "NUP");
        assert!(is_supported_ext("nup"));
        let p = std::env::temp_dir().join(format!("romaslator_nup_magic_{}.nup", std::process::id()));
        std::fs::write(&p, b"NUP\x01\x80\x00\x01\x00\x80\x00").unwrap();
        assert_eq!(inspect_magic(&p), "NUP");
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn normalize_name_ignores_spaces_and_case() {
        assert_eq!(normalize_name("Star Fox"), normalize_name("StarFox"));
        assert_eq!(normalize_name("Pokopia"), "pokopia");
    }
}
