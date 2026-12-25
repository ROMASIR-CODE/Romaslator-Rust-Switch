//! Per-game artwork editor owned by Romaslator.
//!
//! Online lookup resolves a Switch Title ID against the public Nintendo eShop
//! metadata endpoint (official icon, banner and screenshots), then expands the
//! gallery with Romaslator's own catalog (Steam Store public metadata and CDN
//! assets, no key required) or a personal SteamGridDB key. Responses and
//! thumbnails are cached under the Romaslator profile. All HTTP goes through
//! WinHTTP (no extra crates). Downloaded art is rescaled to the exact aspect
//! ratio the library grid and banner slot render at.

use crate::config::{config_dir, AppConfig};
use crate::library::find_cover_for_title;
use image::imageops::{resize, FilterType};
use image::{GenericImageView, ImageFormat};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
#[cfg(windows)]
use net::http_get;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

pub const SGDB_ORIGIN: &str = "https://www.steamgriddb.com";
pub const SGDB_API_PREFIX: &str = "/api/v2";
pub const NLIB_ORIGIN: &str = "https://api.nlib.cc";
pub const STEAM_STORE_ORIGIN: &str = "https://store.steampowered.com";
pub const STEAM_CDN_ORIGINS: [&str; 2] = [
    "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps",
    "https://cdn.akamai.steamstatic.com/steam/apps",
];

/// Library cards render covers at 2:3 (`cover_h = card_w * 1.5`).
const COVER_W: u32 = 600;
const COVER_H: u32 = 900;
const BANNER_MAX_W: u32 = 3840;
const BANNER_MAX_H: u32 = 1600;

const MAX_JSON_BYTES: usize = 4 * 1024 * 1024;
const MAX_APPDETAILS_BYTES: usize = 16 * 1024 * 1024;
const MAX_IMAGE_BYTES: usize = 16 * 1024 * 1024;
const CACHE_TTL_SECS: u64 = 7 * 24 * 3600;
pub(crate) const USER_AGENT: &str = "Romaslator/1.0 (+https://github.com/ROMASIR-CODE/Romaslator-Rust-Switch)";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ArtworkCategory {
    #[default]
    Grid,
    Hero,
    Banner,
    Icon,
    Photos,
}

impl ArtworkCategory {
    pub fn label(self) -> &'static str {
        match self {
            Self::Grid => "Cuadrícula",
            Self::Hero => "Hero",
            Self::Banner => "Banner",
            Self::Icon => "Icono",
            Self::Photos => "Fotos",
        }
    }

    pub fn endpoint(self) -> &'static str {
        match self {
            Self::Grid => "grids",
            Self::Hero => "heroes",
            Self::Banner => "heroes",
            Self::Icon => "icons",
            Self::Photos => "heroes",
        }
    }

    pub fn query(self) -> &'static str {
        match self {
            Self::Grid => "?dimensions=600x900,300x450&types=static",
            Self::Hero => "?dimensions=1920x620,3840x1240,1600x650&types=static&nsfw=false&humor=false",
            Self::Banner => "?dimensions=1920x620,3840x1240,1600x650&types=static&nsfw=false&humor=false",
            Self::Icon => "?dimensions=256,512&mimes=image/png",
            Self::Photos => "?dimensions=1920x1080,3840x2160&types=static&nsfw=false&humor=false",
        }
    }

    pub fn file_stem(self) -> &'static str {
        match self {
            Self::Grid => "grid",
            Self::Hero => "hero",
            Self::Banner => "banner",
            Self::Icon => "icon",
            Self::Photos => "photos",
        }
    }

    /// Steam CDN asset names, in preference order, for the public catalog source.
    fn steam_assets(self) -> &'static [&'static str] {
        match self {
            Self::Grid => &["library_600x900_2x.jpg", "library_600x900.jpg", "header.jpg", "capsule_616x353.jpg"],
            Self::Hero => &["library_hero_2x.jpg", "library_hero.jpg", "page_bg_generated_v6b.jpg", "header.jpg"],
            Self::Banner => &["header.jpg", "capsule_616x353.jpg", "library_hero.jpg", "page_bg_generated_v6b.jpg"],
            Self::Icon => &["logo_2x.png", "logo.png", "header.jpg"],
            Self::Photos => &["page_bg_generated_v6b.jpg", "library_hero_2x.jpg", "header.jpg"],
        }
    }
}

#[derive(Debug, Clone)]
pub struct ArtworkItem {
    pub id: u64,
    pub name: String,
    pub url: String,
    pub thumb: String,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug)]
pub enum ArtworkRequest {
    SearchGames { query: String, api_key: String },
    FetchCategory { game_id: u64, category: ArtworkCategory, api_key: String },
    AutoById { title_id: String, category: ArtworkCategory, api_key: String },
    Thumb { key: String, url: String },
    Download { title_id: String, category: ArtworkCategory, url: String },
}

#[derive(Debug)]
pub enum ArtworkReply {
    Games(Vec<ArtworkItem>, String),
    Items(ArtworkCategory, Vec<ArtworkItem>, String),
    AutoResult {
        title_id: String,
        name: String,
        category: ArtworkCategory,
        items: Vec<ArtworkItem>,
        message: String,
    },
    Thumb(String, Vec<u8>),
    Applied { title_id: String, category: ArtworkCategory, path: PathBuf, message: String },
    Error(String),
}

pub struct ArtworkWorker {
    tx: Sender<ArtworkReply>,
    rx: Receiver<ArtworkReply>,
    busy: bool,
}

impl Default for ArtworkWorker {
    fn default() -> Self {
        Self::new()
    }
}

impl ArtworkWorker {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel();
        Self { tx, rx, busy: false }
    }

    pub fn is_busy(&self) -> bool {
        self.busy
    }

    pub fn submit(&mut self, req: ArtworkRequest) -> bool {
        if self.busy {
            return false;
        }
        self.busy = true;
        let tx = self.tx.clone();
        thread::spawn(move || {
            let reply = run_request(req);
            let _ = tx.send(reply);
        });
        true
    }

    pub fn poll(&mut self) -> Option<ArtworkReply> {
        match self.rx.try_recv() {
            Ok(reply) => {
                self.busy = false;
                Some(reply)
            }
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => {
                self.busy = false;
                None
            }
        }
    }
}

fn run_request(req: ArtworkRequest) -> ArtworkReply {
    match req {
        ArtworkRequest::SearchGames { query, api_key } => {
            let key = api_key.trim();
            let q = query.trim();
            if q.is_empty() {
                return ArtworkReply::Games(Vec::new(), "Escribe un nombre para buscar".into());
            }
            if !key.is_empty() {
                let path = format!("/api/v2/games/search/{}", pct_encode(q));
                return match fetch_json(SGDB_ORIGIN, &path, &auth_headers(key)) {
                    Ok((200, body)) => match serde_json::from_slice::<serde_json::Value>(&body) {
                        Ok(json) => {
                            let items = parse_sgdb_games(&json);
                            let msg = if items.is_empty() {
                                "Sin coincidencias en SteamGridDB".to_owned()
                            } else {
                                format!("{} juegos encontrados", items.len())
                            };
                            ArtworkReply::Games(items, msg)
                        }
                        Err(e) => ArtworkReply::Error(format!("Respuesta inválida: {e}")),
                    },
                    Ok((status, body)) => ArtworkReply::Error(format!("Catálogo respondió {status}: {}", short_body(&body))),
                    Err(e) => ArtworkReply::Error(e),
                };
            }
            let path = format!("/api/storesearch/?term={}&l=english&cc=US", pct_encode(q));
            match fetch_json(STEAM_STORE_ORIGIN, &path, &[]) {
                Ok((200, body)) => match serde_json::from_slice::<serde_json::Value>(&body) {
                    Ok(json) => {
                        let items = parse_steam_games(&json);
                        let msg = if items.is_empty() {
                            "Sin coincidencias en el catálogo de Romaslator".to_owned()
                        } else {
                            format!("{} juegos encontrados", items.len())
                        };
                        ArtworkReply::Games(items, msg)
                    }
                    Err(e) => ArtworkReply::Error(format!("Respuesta inválida: {e}")),
                },
                Ok((status, body)) => ArtworkReply::Error(format!("Catálogo respondió {status}: {}", short_body(&body))),
                Err(e) => ArtworkReply::Error(e),
            }
        }
        ArtworkRequest::FetchCategory { game_id, category, api_key } => {
            let key = api_key.trim();
            if !key.is_empty() {
                let path = format!(
                    "/api/v2/{}/game/{}{}",
                    category.endpoint(),
                    game_id,
                    category.query()
                );
                return match fetch_json(SGDB_ORIGIN, &path, &auth_headers(key)) {
                    Ok((200, body)) => match serde_json::from_slice::<serde_json::Value>(&body) {
                        Ok(json) => {
                            let items = parse_artwork(&json);
                            let msg = if items.is_empty() {
                                "No hay arte para este título en esta categoría".to_owned()
                            } else {
                                format!("{} imágenes ({})", items.len(), category.label())
                            };
                            ArtworkReply::Items(category, items, msg)
                        }
                        Err(e) => ArtworkReply::Error(format!("Respuesta inválida: {e}")),
                    },
                    Ok((status, body)) => ArtworkReply::Error(format!("Galería respondió {status}: {}", short_body(&body))),
                    Err(e) => ArtworkReply::Error(e),
                };
            }
            // Public Romaslator catalog: validate Steam CDN assets for this appid
            // and cache the bytes so thumbnails and download are instant afterwards.
            let mut items = Vec::new();
            for asset in category.steam_assets() {
                let Some((url, bytes)) = fetch_steam_asset(game_id, asset) else { continue };
                let dims = image::load_from_memory(&bytes)
                    .map(|i| i.dimensions())
                    .unwrap_or((0, 0));
                let cache_key = format!("artcache:{}", url);
                save_image_cache(&cache_key, &bytes);
                items.push(ArtworkItem {
                    id: items.len() as u64 + 1,
                    name: format!("{} · {}", asset.replace('_', " "), category.label()),
                    thumb: url.clone(),
                    url,
                    width: dims.0,
                    height: dims.1,
                });
            }
            let msg = if items.is_empty() {
                "No hay arte público para este ID en esta categoría".to_owned()
            } else {
                format!("{} imágenes ({})", items.len(), category.label())
            };
            ArtworkReply::Items(category, items, msg)
        }
        ArtworkRequest::AutoById { title_id, category, api_key } => {
            auto_by_id(&title_id, category, &api_key)
        }
        ArtworkRequest::Thumb { key, url } => {
            if let Some(bytes) = load_image_cache(&format!("artcache:{url}")) {
                if image::load_from_memory(&bytes).is_ok() {
                    return ArtworkReply::Thumb(key, bytes);
                }
            }
            match http_get(&url, &[], MAX_IMAGE_BYTES) {
                Ok((200, bytes)) if image::load_from_memory(&bytes).is_ok() => {
                    save_image_cache(&format!("artcache:{url}"), &bytes);
                    ArtworkReply::Thumb(key, bytes)
                }
                Ok((status, _)) => ArtworkReply::Error(format!("Miniatura {status}")),
                Err(_) => ArtworkReply::Error("No se pudo cargar la miniatura".into()),
            }
        }
        ArtworkRequest::Download { title_id, category, url } => {
            let bytes = match load_image_cache(&format!("artcache:{url}")) {
                Some(b) => b,
                None => match http_get(&url, &[], MAX_IMAGE_BYTES) {
                    Ok((200, b)) => b,
                    Ok((status, _)) => return ArtworkReply::Error(format!("Descarga respondió {status}")),
                    Err(e) => return ArtworkReply::Error(e),
                },
            };
            match apply_downloaded(&title_id, category, &bytes) {
                Ok((path, message)) => ArtworkReply::Applied { title_id, category, path, message },
                Err(e) => ArtworkReply::Error(e),
            }
        }
    }
}

fn fetch_steam_asset(app_id: u64, asset: &str) -> Option<(String, Vec<u8>)> {
    for origin in STEAM_CDN_ORIGINS {
        let url = format!("{origin}/{app_id}/{asset}");
        if let Some(bytes) = load_image_cache(&format!("artcache:{url}")) {
            if image::load_from_memory(&bytes).is_ok() {
                return Some((url, bytes));
            }
        }
        if let Ok((200, bytes)) = http_get(&url, &[], MAX_IMAGE_BYTES) {
            if image::load_from_memory(&bytes).is_ok() {
                save_image_cache(&format!("artcache:{url}"), &bytes);
                return Some((url, bytes));
            }
        }
    }
    None
}

pub fn is_title_id(s: &str) -> bool {
    let s = s.trim();
    s.len() == 16 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

fn https_eshop_url(url: &str) -> String {
    url.replacen("http://api.nlib.cc", NLIB_ORIGIN, 1)
}

/// Resolve a 16-hex Switch Title ID through the public Nintendo eShop metadata
/// endpoint, then expand the gallery using the resolved name on Steam / SGDB.
fn auto_by_id(title_id: &str, category: ArtworkCategory, api_key: &str) -> ArtworkReply {
    let tid = title_id.trim().to_uppercase();
    if !is_title_id(&tid) {
        return ArtworkReply::Error("El ID del juego debe tener 16 dígitos hexadecimales".into());
    }
    let path = format!("/nx/{tid}?lang=es");
    let mut metadata = match fetch_json(NLIB_ORIGIN, &path, &[]) {
        Ok((200, body)) => serde_json::from_slice::<serde_json::Value>(&body).ok(),
        _ => None,
    };
    if metadata.is_none() {
        let path = format!("/nx/{tid}?lang=en");
        metadata = match fetch_json(NLIB_ORIGIN, &path, &[]) {
            Ok((200, body)) => serde_json::from_slice::<serde_json::Value>(&body).ok(),
            _ => None,
        };
    }
    let Some(json) = metadata else {
        return ArtworkReply::Error(format!("No hay metadatos en línea para el ID {tid}"));
    };
    let name = json.get("name")
        .and_then(|v| v.as_str())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(&tid)
        .to_owned();

    let mut items = nlib_items(&json, category);

    if let Some(app_id) = steam_app_id_for_name(&name) {
        for asset in category.steam_assets() {
            let Some((url, bytes)) = fetch_steam_asset(app_id, asset) else { continue };
            let dims = image::load_from_memory(&bytes).map(|i| i.dimensions()).unwrap_or((0, 0));
            save_image_cache(&format!("artcache:{url}"), &bytes);
            items.push(ArtworkItem {
                id: items.len() as u64 + 1,
                name: format!("{} · Steam", asset.replace('_', " ")),
                url: url.clone(),
                thumb: url,
                width: dims.0,
                height: dims.1,
            });
        }
        if category == ArtworkCategory::Photos {
            for (i, url) in steam_screenshots(app_id).into_iter().enumerate() {
                if items.iter().any(|it| it.url == url) { continue; }
                items.push(ArtworkItem {
                    id: items.len() as u64 + 1,
                    name: format!("Captura Steam #{}", i + 1),
                    url: url.clone(),
                    thumb: url,
                    width: 0,
                    height: 0,
                });
            }
        }
    }

    let key = api_key.trim();
    if !key.is_empty() {
        if let Some(game_id) = sgdb_game_id_for_name(&name, key) {
            let path = format!(
                "/api/v2/{}/game/{}{}",
                category.endpoint(),
                game_id,
                category.query()
            );
            if let Ok((200, body)) = fetch_json(SGDB_ORIGIN, &path, &auth_headers(key)) {
                if let Ok(json) = serde_json::from_slice::<serde_json::Value>(&body) {
                    items.extend(parse_artwork(&json));
                }
            }
        }
    }

    let mut seen = std::collections::HashSet::new();
    items.retain(|it| !it.url.is_empty() && seen.insert(it.url.clone()));
    for (i, it) in items.iter_mut().enumerate() {
        it.id = i as u64 + 1;
    }
    items.truncate(60);
    let msg = if items.is_empty() {
        format!("{name} · sin imágenes disponibles para {}", category.label())
    } else {
        format!("{name} [{tid}] · {} imágenes ({})", items.len(), category.label())
    };
    ArtworkReply::AutoResult { title_id: tid, name, category, items, message: msg }
}

fn nlib_items(json: &serde_json::Value, category: ArtworkCategory) -> Vec<ArtworkItem> {
    let mut items = Vec::new();
    let mut push = |url: Option<&str>, name: String| {
        if let Some(u) = url.filter(|s| !s.is_empty()) {
            let url = https_eshop_url(u);
            items.push(ArtworkItem { id: items.len() as u64 + 1, name, url: url.clone(), thumb: url, width: 0, height: 0 });
        }
    };
    let icon = json.get("icon").and_then(|v| v.as_str());
    let banner = json.get("banner").and_then(|v| v.as_str());
    let screens: Vec<String> = json.get("screens")
        .and_then(|v| v.get("screenshots"))
        .and_then(|v| v.as_array())
        .map(|a| a.iter().filter_map(|s| s.as_str()).map(https_eshop_url).collect())
        .unwrap_or_default();

    match category {
        ArtworkCategory::Grid | ArtworkCategory::Icon => {
            push(icon, "Portada oficial · eShop".into());
        }
        ArtworkCategory::Hero => {
            push(banner, "Banner oficial · eShop".into());
            for (i, url) in screens.iter().take(3).enumerate() {
                push(Some(url), format!("Foto oficial · eShop #{}", i + 1));
            }
        }
        ArtworkCategory::Banner => {
            push(banner, "Banner oficial · eShop".into());
        }
        ArtworkCategory::Photos => {
            for (i, url) in screens.iter().enumerate() {
                push(Some(url), format!("Foto oficial · eShop #{}", i + 1));
            }
        }
    }
    items
}

fn fold_char(ch: char) -> char {
    match ch {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => 'a',
        'è' | 'é' | 'ê' | 'ë' => 'e',
        'ì' | 'í' | 'î' | 'ï' => 'i',
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' => 'o',
        'ù' | 'ú' | 'û' | 'ü' => 'u',
        'ç' | 'ć' | 'č' => 'c',
        'ñ' | 'ń' => 'n',
        'ý' | 'ÿ' => 'y',
        'ž' | 'ź' => 'z',
        _ if ('\u{0300}'..='\u{036f}').contains(&ch) => '\0',
        _ => ch,
    }
}

fn normalized_tokens(s: &str) -> std::collections::HashSet<String> {
    let mut out = std::collections::HashSet::new();
    let mut word = String::new();
    for ch in s.to_lowercase().chars().map(fold_char).filter(|c| *c != '\0') {
        if ch.is_alphanumeric() {
            word.push(ch);
        } else if !word.is_empty() {
            if word.len() > 2 && !matches!(word.as_str(), "the" | "and" | "for" | "nintendo" | "switch" | "edition") {
                out.insert(word.clone());
            }
            word.clear();
        }
    }
    if word.len() > 2 && !matches!(word.as_str(), "the" | "and" | "for" | "nintendo" | "switch" | "edition") {
        out.insert(word);
    }
    out
}

fn steam_app_id_for_name(name: &str) -> Option<u64> {
    let path = format!("/api/storesearch/?term={}&l=english&cc=US", pct_encode(name));
    let (_, body) = fetch_json(STEAM_STORE_ORIGIN, &path, &[]).ok()?;
    let json: serde_json::Value = serde_json::from_slice(&body).ok()?;
    let items = json.get("items")?.as_array()?;
    let want = normalized_tokens(name);
    if want.is_empty() { return None; }
    let lower = name.to_lowercase();
    let mut best: Option<(f32, u64)> = None;
    for item in items.iter().take(25) {
        let Some(id) = item.get("id").and_then(|v| v.as_u64()) else { continue };
        let cand = item.get("name").and_then(|v| v.as_str()).unwrap_or("");
        let got = normalized_tokens(cand);
        let overlap = want.intersection(&got).count() as f32;
        let score = overlap / want.len().max(got.len()) as f32
            + if lower.contains(&cand.to_lowercase()) || cand.to_lowercase().contains(&lower) { 0.35 } else { 0.0 };
        if score >= 0.45 && best.is_none_or(|(s, _)| score > s) {
            best = Some((score, id));
        }
    }
    best.map(|(_, id)| id)
}

fn steam_screenshots(app_id: u64) -> Vec<String> {
    let path = format!("/api/appdetails?appids={app_id}&l=english&cc=US");
    let Ok((200, body)) = fetch_json_max(STEAM_STORE_ORIGIN, &path, &[], MAX_APPDETAILS_BYTES) else {
        return Vec::new();
    };
    let Ok(json) = serde_json::from_slice::<serde_json::Value>(&body) else { return Vec::new() };
    json.get(app_id.to_string())
        .and_then(|v| v.get("data"))
        .and_then(|v| v.get("screenshots"))
        .and_then(|v| v.as_array())
        .map(|a| a.iter()
            .filter_map(|s| s.get("path_full").or_else(|| s.get("path_thumbnail")))
            .filter_map(|s| s.as_str())
            .filter(|s| s.starts_with("http"))
            .take(12)
            .map(|s| s.to_owned())
            .collect())
        .unwrap_or_default()
}

fn sgdb_game_id_for_name(name: &str, key: &str) -> Option<u64> {
    let path = format!("/api/v2/games/search/{}", pct_encode(name));
    let (_, body) = fetch_json(SGDB_ORIGIN, &path, &auth_headers(key)).ok()?;
    let json: serde_json::Value = serde_json::from_slice(&body).ok()?;
    let data = json.get("data").and_then(|v| v.as_array()).or_else(|| json.as_array())?;
    let want = normalized_tokens(name);
    data.iter().take(10).find_map(|v| {
        let cand = v.get("name").and_then(|x| x.as_str()).unwrap_or("");
        let got = normalized_tokens(cand);
        if !want.is_empty() && want.intersection(&got).count() >= 1 {
            v.get("id").and_then(|x| x.as_u64())
        } else {
            None
        }
    })
}

fn auth_headers(key: &str) -> Vec<(String, String)> {
    vec![("Authorization".into(), format!("Bearer {}", key.trim()))]
}

fn pct_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.as_bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(*b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn short_body(body: &[u8]) -> String {
    String::from_utf8_lossy(body).chars().take(180).collect()
}

#[derive(Serialize, Deserialize)]
struct CacheEntry {
    body: String,
    expires: u64,
    path: String,
    status: u16,
    v: u32,
}

fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
}

fn hash_key(key: &str) -> String {
    let mut h = Sha256::new();
    h.update(key.as_bytes());
    hex::encode(h.finalize())
}

fn cache_file(origin: &str, path: &str) -> PathBuf {
    config_dir()
        .join("artwork")
        .join("romaslator")
        .join("api")
        .join(format!("{}.json", &hash_key(&format!("{origin}|{path}"))[..24]))
}

fn image_cache_file(key: &str) -> PathBuf {
    config_dir()
        .join("artwork")
        .join("romaslator")
        .join("img")
        .join(format!("{}.bin", &hash_key(key)[..24]))
}

fn save_image_cache(key: &str, bytes: &[u8]) {
    let path = image_cache_file(key);
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(path, bytes);
}

fn load_image_cache(key: &str) -> Option<Vec<u8>> {
    let path = image_cache_file(key);
    if let Ok(meta) = std::fs::metadata(&path) {
        if now_secs().saturating_sub(meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_secs()) > CACHE_TTL_SECS {
            return None;
        }
    }
    std::fs::read(path).ok()
}

fn fetch_json(origin: &str, path: &str, headers: &[(String, String)]) -> Result<(u16, Vec<u8>), String> {
    fetch_json_max(origin, path, headers, MAX_JSON_BYTES)
}

fn fetch_json_max(origin: &str, path: &str, headers: &[(String, String)], limit: usize) -> Result<(u16, Vec<u8>), String> {
    let cache = cache_file(origin, path);
    if let Ok(text) = std::fs::read_to_string(&cache) {
        if let Ok(entry) = serde_json::from_str::<CacheEntry>(&text) {
            if entry.status == 200 && entry.expires > now_secs() {
                return Ok((200, entry.body.into_bytes()));
            }
        }
    }
    let url = format!("{origin}{path}");
    let (status, body) = http_get(&url, headers, limit)?;
    if status == 200 {
        let entry = CacheEntry {
            body: String::from_utf8_lossy(&body).into_owned(),
            expires: now_secs() + CACHE_TTL_SECS,
            path: path.to_owned(),
            status,
            v: 1,
        };
        if let Ok(text) = serde_json::to_string(&entry) {
            if let Some(parent) = cache.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let _ = std::fs::write(&cache, text);
        }
    }
    Ok((status, body))
}

fn parse_steam_games(json: &serde_json::Value) -> Vec<ArtworkItem> {
    let Some(items) = json.get("items").and_then(|v| v.as_array()) else {
        return Vec::new();
    };
    items
        .iter()
        .take(60)
        .filter_map(|v| {
            let id = v.get("id").and_then(|x| x.as_u64())?;
            let name = v.get("name").and_then(|x| x.as_str()).unwrap_or("").to_owned();
            let thumb = v.get("tiny_image").and_then(|x| x.as_str()).unwrap_or("").to_owned();
            Some(ArtworkItem { id, name, url: String::new(), thumb, width: 0, height: 0 })
        })
        .collect()
}

fn parse_sgdb_games(json: &serde_json::Value) -> Vec<ArtworkItem> {
    let data = json.get("data").and_then(|v| v.as_array()).or_else(|| json.as_array());
    let Some(data) = data else { return Vec::new() };
    data.iter()
        .take(60)
        .filter_map(|v| {
            let id = v.get("id").and_then(|x| x.as_u64())?;
            let name = v.get("name").and_then(|x| x.as_str()).unwrap_or("").to_owned();
            let thumb = v.get("thumb").and_then(|x| x.as_str()).unwrap_or("").to_owned();
            Some(ArtworkItem { id, name, url: String::new(), thumb, width: 0, height: 0 })
        })
        .collect()
}

fn parse_artwork(json: &serde_json::Value) -> Vec<ArtworkItem> {
    let data = json.get("data").and_then(|v| v.as_array())
        .or_else(|| json.get("results").and_then(|v| v.as_array()))
        .or_else(|| json.as_array());
    let Some(data) = data else { return Vec::new() };
    data.iter()
        .take(60)
        .filter_map(|v| {
            let id = v.get("id").and_then(|x| x.as_u64()).unwrap_or(0);
            let url = v.get("url").or_else(|| v.get("full"))
                .and_then(|x| x.as_str()).unwrap_or("").to_owned();
            if !url.starts_with("http") {
                return None;
            }
            let thumb = v.get("thumb").and_then(|x| x.as_str()).unwrap_or(&url).to_owned();
            let name = v.get("style").or_else(|| v.get("notes"))
                .and_then(|x| x.as_str()).unwrap_or("Arte").to_owned();
            let width = v.get("width").and_then(|x| x.as_u64()).unwrap_or(0) as u32;
            let height = v.get("height").and_then(|x| x.as_u64()).unwrap_or(0) as u32;
            Some(ArtworkItem { id, name, url, thumb, width, height })
        })
        .collect()
}

/// Custom art paths owned by Romaslator.
pub fn custom_dir(title_id: &str) -> PathBuf {
    config_dir().join("artwork").join("custom").join(title_id)
}

pub fn custom_icon_path(title_id: &str) -> Option<PathBuf> {
    for ext in ["jpg", "png", "jpeg", "webp"] {
        let p = custom_dir(title_id).join(format!("custom.{ext}"));
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

pub fn custom_banner_path(title_id: &str) -> Option<PathBuf> {
    for ext in ["jpg", "png", "jpeg", "webp"] {
        let p = custom_dir(title_id).join(format!("banner.{ext}"));
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

pub fn chosen_game_id(title_id: &str) -> Option<u64> {
    let file = config_dir().join("artwork").join("romaslator").join("chosen").join(title_id);
    std::fs::read_to_string(file).ok()?.trim().parse().ok()
}

pub fn remember_game_id(title_id: &str, game_id: u64) {
    let dir = config_dir().join("artwork").join("romaslator");
    let _ = std::fs::create_dir_all(dir.join("chosen"));
    let _ = std::fs::write(dir.join("chosen").join(title_id), game_id.to_string());
}

fn save_jpeg(img: &image::RgbImage, path: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let tmp = path.with_extension("tmp");
    let mut file = std::fs::File::create(&tmp).map_err(|e| e.to_string())?;
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut file, 92)
        .encode(img.as_raw(), img.width(), img.height(), image::ColorType::Rgb8.into())
        .map_err(|e| e.to_string())?;
    drop(file);
    std::fs::rename(&tmp, path).map_err(|e| e.to_string())?;
    Ok(())
}

fn to_rgb(img: &image::RgbaImage) -> image::RgbImage {
    let mut rgb = image::RgbImage::new(img.width(), img.height());
    for (dst, src) in rgb.pixels_mut().zip(img.pixels()) {
        dst[0] = src[0];
        dst[1] = src[1];
        dst[2] = src[2];
    }
    rgb
}

/// Fit any source artwork into a 2:3 cover without stretching: blurred cover
/// fills the margin around a crisp contain-scaled foreground.
fn fit_cover(img: &image::RgbaImage) -> image::RgbImage {
    let (sw, sh) = img.dimensions();
    let target_ratio = COVER_W as f32 / COVER_H as f32;
    let src_ratio = sw as f32 / sh as f32;
    let mut canvas = image::RgbImage::new(COVER_W, COVER_H);

    if (src_ratio - target_ratio).abs() < 0.01 {
        return to_rgb(&resize(img, COVER_W, COVER_H, FilterType::Lanczos3));
    }

    // Blurred cover background fills the whole canvas.
    let cover_scale = (COVER_W as f32 / sw as f32).max(COVER_H as f32 / sh as f32);
    let cw = (sw as f32 * cover_scale).round().max(1.0) as u32;
    let ch = (sh as f32 * cover_scale).round().max(1.0) as u32;
    let bg = resize(img, cw, ch, FilterType::Triangle);
    let bx = (cw.saturating_sub(COVER_W)) / 2;
    let by = (ch.saturating_sub(COVER_H)) / 2;
    let blurred = image::imageops::blur(&bg, 14.0);
    for y in 0..COVER_H {
        for x in 0..COVER_W {
            let px = blurred.get_pixel(bx + x, by + y);
            canvas.put_pixel(x, y, image::Rgb([
                (px[0] as f32 * 0.45) as u8,
                (px[1] as f32 * 0.45) as u8,
                (px[2] as f32 * 0.45) as u8,
            ]));
        }
    }

    // Crisp contain-scaled foreground centered over the blurred fill.
    let contain_scale = (COVER_W as f32 / sw as f32).min(COVER_H as f32 / sh as f32);
    let fw = (sw as f32 * contain_scale).round().max(1.0) as u32;
    let fh = (sh as f32 * contain_scale).round().max(1.0) as u32;
    let fg = to_rgb(&resize(img, fw, fh, FilterType::Lanczos3));
    let ox = (COVER_W - fw) / 2;
    let oy = (COVER_H - fh) / 2;
    image::imageops::replace(&mut canvas, &fg, ox as i64, oy as i64);
    canvas
}

/// Keep the source aspect ratio, bounded to the banner texture limits.
fn fit_banner(img: &image::RgbaImage) -> image::RgbImage {
    let (w, h) = img.dimensions();
    let scale = (BANNER_MAX_W as f32 / w as f32).min(BANNER_MAX_H as f32 / h as f32).min(1.0);
    let nw = (w as f32 * scale).round().max(1.0) as u32;
    let nh = (h as f32 * scale).round().max(1.0) as u32;
    to_rgb(&resize(img, nw, nh, FilterType::Lanczos3))
}

/// Replace the game's library icon with a 600x900 (2:3) JPEG stored locally.
pub fn import_local_icon(title_id: &str, src: &Path) -> Result<PathBuf, String> {
    let img = image::open(src).map_err(|e| format!("No se pudo leer la imagen: {e}"))?.to_rgba8();
    let dest = custom_dir(title_id).join("custom.jpg");
    save_jpeg(&fit_cover(&img), &dest)?;
    Ok(dest)
}

/// Replace the wide background banner with a locally chosen image.
pub fn import_local_banner(title_id: &str, src: &Path) -> Result<PathBuf, String> {
    let img = image::open(src).map_err(|e| format!("No se pudo leer la imagen: {e}"))?.to_rgba8();
    let dest = custom_dir(title_id).join("banner.jpg");
    save_jpeg(&fit_banner(&img), &dest)?;
    let rotation = config_dir().join("artwork").join("banner").join(format!("{title_id}.jpg"));
    let _ = std::fs::copy(&dest, &rotation);
    Ok(dest)
}

pub fn remove_local_icon(title_id: &str) {
    for path in [custom_dir(title_id).join("custom.jpg"), custom_dir(title_id).join("custom.png")] {
        let _ = std::fs::remove_file(path);
    }
}

pub fn remove_local_banner(title_id: &str) {
    for path in [
        custom_dir(title_id).join("banner.jpg"),
        custom_dir(title_id).join("banner.png"),
        config_dir().join("artwork").join("banner").join(format!("{title_id}.jpg")),
        config_dir().join("artwork").join("banner").join(format!("{title_id}.png")),
    ] {
        let _ = std::fs::remove_file(path);
    }
}

fn apply_downloaded(title_id: &str, category: ArtworkCategory, bytes: &[u8]) -> Result<(PathBuf, String), String> {
    let img = image::load_from_memory(bytes)
        .map_err(|e| format!("Imagen inválida: {e}"))?
        .to_rgba8();
    match category {
        ArtworkCategory::Grid | ArtworkCategory::Icon => {
            let dest = custom_dir(title_id).join("custom.jpg");
            save_jpeg(&fit_cover(&img), &dest)?;
            let label = if category == ArtworkCategory::Icon {
                "Icono aplicado a este juego (600x900, sin deformar)"
            } else {
                "Carátula aplicada a este juego (600x900, sin deformar)"
            };
            Ok((dest, label.into()))
        }
        ArtworkCategory::Hero | ArtworkCategory::Banner | ArtworkCategory::Photos => {
            let dest = custom_dir(title_id).join("banner.jpg");
            save_jpeg(&fit_banner(&img), &dest)?;
            let rotation = config_dir().join("artwork").join("banner").join(format!("{title_id}.jpg"));
            let _ = std::fs::copy(&dest, &rotation);
            Ok((dest, "Banner aplicado al hueco del fondo (proporción conservada)".into()))
        }
    }
}

pub fn refresh_cover_for(title_id: &str, title: &str) -> Option<PathBuf> {
    find_cover_for_title(title_id, title)
}

pub fn artwork_origin_label(cfg: &AppConfig) -> &'static str {
    if cfg.customization.artwork.sgdb_api_key.trim().is_empty() {
        "Catálogo Romaslator (sin clave)"
    } else {
        "SteamGridDB (clave personal)"
    }
}

/// Kept for parity with cached binary artwork thumbnails in memory.
pub fn decode_thumb(bytes: &[u8]) -> Option<egui::ColorImage> {
    let img = image::load_from_memory_with_format(bytes, ImageFormat::Jpeg)
        .or_else(|_| image::load_from_memory(bytes))
        .ok()?
        .to_rgba8();
    let (w, h) = img.dimensions();
    Some(egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], img.as_raw()))
}

#[cfg(windows)]
pub(crate) mod net {
    use super::USER_AGENT;
    use std::ffi::c_void;

    type HINTERNET = *mut c_void;
    type LPCWSTR = *const u16;

    const WINHTTP_ACCESS_TYPE_DEFAULT_PROXY: u32 = 0;
    const WINHTTP_FLAG_SECURE: u32 = 0x0080_0000;
    const HTTP_QUERY_STATUS_CODE: u32 = 19;
    const HTTP_QUERY_FLAG_NUMBER: u32 = 0x2000_0000;
    const HTTP_QUERY_LOCATION: u32 = 33;
    const WINHTTP_OPTION_USER_AGENT: u32 = 28;
    const ERROR_SUCCESS: u32 = 0;

    #[link(name = "winhttp")]
    extern "system" {
        fn WinHttpOpen(agent: LPCWSTR, access_type: u32, proxy: LPCWSTR, bypass: LPCWSTR, flags: u32) -> HINTERNET;
        fn WinHttpConnect(session: HINTERNET, server: LPCWSTR, port: u16, reserved: u32) -> HINTERNET;
        fn WinHttpOpenRequest(
            connect: HINTERNET, verb: LPCWSTR, object: LPCWSTR, version: LPCWSTR,
            referrer: LPCWSTR, types: *const LPCWSTR, flags: u32,
        ) -> HINTERNET;
        fn WinHttpSetOption(handle: HINTERNET, option: u32, buffer: *const c_void, len: u32) -> i32;
        fn WinHttpSendRequest(
            request: HINTERNET, headers: LPCWSTR, headers_len: u32, optional: *const c_void,
            optional_len: u32, total_len: u32, context: usize,
        ) -> i32;
        fn WinHttpReceiveResponse(request: HINTERNET, reserved: *mut c_void) -> i32;
        fn WinHttpQueryHeaders(
            request: HINTERNET, info: u32, name: LPCWSTR, buffer: *mut c_void,
            len: *mut u32, index: *mut u32,
        ) -> i32;
        fn WinHttpReadData(request: HINTERNET, buffer: *mut c_void, to_read: u32, read: *mut u32) -> i32;
        fn WinHttpCloseHandle(handle: HINTERNET) -> i32;
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    pub fn http_get(url: &str, headers: &[(String, String)], limit: usize) -> Result<(u16, Vec<u8>), String> {
        http_get_inner(url, headers, limit, 0)
    }

    fn http_get_inner(url: &str, headers: &[(String, String)], limit: usize, depth: u32) -> Result<(u16, Vec<u8>), String> {
        if depth > 5 {
            return Err("Demasiadas redirecciones HTTP".into());
        }
        let (origin, path, secure) = if let Some(rest) = url.strip_prefix("https://") {
            let (host, p) = rest.split_once('/').unwrap_or((rest, ""));
            (host.to_owned(), format!("/{p}"), true)
        } else if let Some(rest) = url.strip_prefix("http://") {
            let (host, p) = rest.split_once('/').unwrap_or((rest, ""));
            (host.to_owned(), format!("/{p}"), false)
        } else {
            return Err("URL no válida".into());
        };
        let (host, port) = match origin.rsplit_once(':') {
            Some((h, p)) => (h.to_owned(), p.parse::<u16>().unwrap_or(443)),
            None => (origin.clone(), if secure { 443 } else { 80 }),
        };
        unsafe {
            let session = WinHttpOpen(wide(USER_AGENT).as_ptr(), WINHTTP_ACCESS_TYPE_DEFAULT_PROXY, std::ptr::null(), std::ptr::null(), 0);
            if session.is_null() {
                return Err("WinHTTP no pudo abrir sesión".into());
            }
            let ua = wide(USER_AGENT);
            let _ = WinHttpSetOption(session, WINHTTP_OPTION_USER_AGENT, ua.as_ptr() as *const c_void, (ua.len() * 2) as u32);
            let connect = WinHttpConnect(session, wide(&host).as_ptr(), port, 0);
            if connect.is_null() {
                WinHttpCloseHandle(session);
                return Err("WinHTTP no pudo conectar".into());
            }
            let flags = if secure { WINHTTP_FLAG_SECURE } else { 0 };
            let request = WinHttpOpenRequest(
                connect, wide("GET").as_ptr(), wide(&path).as_ptr(), std::ptr::null(),
                std::ptr::null(), std::ptr::null(), flags,
            );
            if request.is_null() {
                WinHttpCloseHandle(connect);
                WinHttpCloseHandle(session);
                return Err("WinHTTP no pudo crear la petición".into());
            }
            let mut raw_headers = String::new();
            for (k, v) in headers {
                raw_headers.push_str(&format!("{k}: {v}\r\n"));
            }
            let hdr = if raw_headers.is_empty() { None } else { Some(wide(&raw_headers)) };
            let hdr_ptr = hdr.as_ref().map(|h| h.as_ptr()).unwrap_or(std::ptr::null());
            let hdr_len = hdr.as_ref().map(|h| (h.len() - 1) * 2).unwrap_or(0) as u32;
            let ok = WinHttpSendRequest(request, hdr_ptr, hdr_len, std::ptr::null(), 0, 0, 0);
            let result = if ok == 0 {
                Err(format!("WinHTTP SendRequest falló ({})", std::io::Error::last_os_error()))
            } else if WinHttpReceiveResponse(request, std::ptr::null_mut()) == 0 {
                Err(format!("WinHTTP ReceiveResponse falló ({})", std::io::Error::last_os_error()))
            } else {
                let mut status: u32 = 0;
                let mut len = std::mem::size_of::<u32>() as u32;
                let _ = WinHttpQueryHeaders(request, HTTP_QUERY_STATUS_CODE | HTTP_QUERY_FLAG_NUMBER, std::ptr::null(), &mut status as *mut u32 as *mut c_void, &mut len, std::ptr::null_mut());
                if matches!(status, 301 | 302 | 303 | 307 | 308) {
                    let mut loc = [0u16; 2048];
                    let mut loc_len = (loc.len() * 2) as u32;
                    let ok = WinHttpQueryHeaders(request, HTTP_QUERY_LOCATION, std::ptr::null(), loc.as_mut_ptr() as *mut c_void, &mut loc_len, std::ptr::null_mut());
                    WinHttpCloseHandle(request);
                    WinHttpCloseHandle(connect);
                    WinHttpCloseHandle(session);
                    if ok != 0 {
                        let count = (loc_len as usize / 2).min(loc.len());
                        let location = String::from_utf16_lossy(&loc[..count]);
                        let next = if location.starts_with("http://") || location.starts_with("https://") {
                            location
                        } else if location.starts_with('/') {
                            format!("{}://{}{}", if secure { "https" } else { "http" }, origin, location)
                        } else {
                            return Err(format!("Redirección no válida: {location}"));
                        };
                        return http_get_inner(&next, headers, limit, depth + 1);
                    }
                    return Err("Redirección HTTP sin destino".into());
                }
                let mut out = Vec::new();
                let mut chunk = [0u8; 16384];
                loop {
                    let mut read = 0u32;
                    if WinHttpReadData(request, chunk.as_mut_ptr() as *mut c_void, chunk.len() as u32, &mut read) == 0 || read == 0 {
                        break;
                    }
                    if out.len() + read as usize > limit {
                        WinHttpCloseHandle(request);
                        WinHttpCloseHandle(connect);
                        WinHttpCloseHandle(session);
                        return Err("Respuesta demasiado grande".into());
                    }
                    out.extend_from_slice(&chunk[..read as usize]);
                }
                Ok((status as u16, out))
            };
            WinHttpCloseHandle(request);
            WinHttpCloseHandle(connect);
            WinHttpCloseHandle(session);
            let _ = ERROR_SUCCESS;
            result
        }
    }
}

#[cfg(not(windows))]
pub(crate) mod net {
    pub fn http_get(_url: &str, _headers: &[(String, String)], _limit: usize) -> Result<(u16, Vec<u8>), String> {
        Err("HTTP requiere Windows/WinHTTP".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steam_search_parses_appid_and_thumb() {
        let json = serde_json::json!({"items":[{"id":12345,"name":"Pokemon","tiny_image":"https://example.com/a.jpg"}]});
        let items = parse_steam_games(&json);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].id, 12345);
        assert_eq!(items[0].thumb, "https://example.com/a.jpg");
    }

    #[test]
    fn sgdb_gallery_parses_url() {
        let json = serde_json::json!({"data":[{"id":7,"url":"https://cdn.example.com/grid.png","thumb":"https://cdn.example.com/t.png","width":600,"height":900}]});
        let items = parse_artwork(&json);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].width, 600);
        assert!(items[0].url.starts_with("http"));
    }

    #[test]
    fn cover_fit_keeps_2_to_3_ratio() {
        let img = image::RgbaImage::from_pixel(400, 400, image::Rgba([200, 40, 80, 255]));
        let out = fit_cover(&img);
        assert_eq!(out.dimensions(), (COVER_W, COVER_H));
    }

    #[test]
    fn banner_fit_keeps_aspect() {
        let img = image::RgbaImage::from_pixel(4000, 1000, image::Rgba([10, 20, 30, 255]));
        let out = fit_banner(&img);
        assert_eq!(out.dimensions(), (BANNER_MAX_W, 960));
    }

    #[test]
    fn title_id_validation_requires_sixteen_hex_digits() {
        assert!(is_title_id("0100000011d90000"));
        assert!(is_title_id("010018E011D92000"));
        assert!(!is_title_id("CUSTOM-317371937ACD7AE3"));
        assert!(!is_title_id("1234"));
    }

    #[test]
    fn nlib_metadata_builds_gallery_per_category() {
        let json = serde_json::json!({
            "name": "Pokémon™ Brilliant Diamond",
            "icon": "http://api.nlib.cc/nx/0100000011D90000/icon",
            "banner": "http://api.nlib.cc/nx/0100000011D90000/banner",
            "screens": {"screenshots": [
                "http://api.nlib.cc/nx/0100000011D90000/screen/1",
                "http://api.nlib.cc/nx/0100000011D90000/screen/2"
            ]}
        });
        let grid = nlib_items(&json, ArtworkCategory::Grid);
        assert_eq!(grid.len(), 1);
        assert!(grid[0].url.starts_with("https://api.nlib.cc/"));
        let photos = nlib_items(&json, ArtworkCategory::Photos);
        assert_eq!(photos.len(), 2);
        let banner = nlib_items(&json, ArtworkCategory::Banner);
        assert_eq!(banner.len(), 1);
    }

    #[test]
    fn name_tokens_ignore_edition_noise() {
        let a = normalized_tokens("Pokémon™ Brilliant Diamond");
        let b = normalized_tokens("Pokemon Brilliant Diamond Nintendo Switch");
        assert_eq!(a.intersection(&b).count(), 3);
    }

    #[test]
    fn live_auto_by_id_fetches_official_art() {
        if std::env::var("ROMASLATOR_LIVE_ART").as_deref() != Ok("1") {
            return;
        }
        println!("probe nlib: {:?}", fetch_json(NLIB_ORIGIN, "/nx/0100000011D90000?lang=es", &[]).map(|(s, b)| (s, b.len())));
        for (tid, cat) in [
            ("0100000011D90000", ArtworkCategory::Grid),
            ("0100000011D90000", ArtworkCategory::Banner),
            ("0100000011D90000", ArtworkCategory::Photos),
            ("010018E011D92000", ArtworkCategory::Grid),
            ("0100633007D48000", ArtworkCategory::Grid),
            ("0100633007D48000", ArtworkCategory::Photos),
        ] {
            match auto_by_id(tid, cat, "") {
                ArtworkReply::AutoResult { name, items, message, .. } => {
                    assert!(!items.is_empty(), "{tid} {cat:?}: {message}");
                    let (status, bytes) = http_get(&items[0].url, &[], MAX_IMAGE_BYTES)
                        .expect("thumb download");
                    assert_eq!(status, 200);
                    assert!(image::load_from_memory(&bytes).is_ok(), "invalid image for {name}");
                    println!("{tid} {:?} -> {} | items={} first={} ({} bytes)", cat, name, items.len(), items[0].name, bytes.len());
                }
                other => panic!("{tid} {cat:?}: {other:?}"),
            }
        }
    }
}
