//! Per-game artwork editor ported from the native frontend's Game Artwork flow.
//!
//! Local icon / banner overrides live in `artwork/custom/<TITLE_ID>/`, online
//! lookups use a personal API key or the shared read-only artwork proxy, and
//! responses are cached in `artwork/sgdb/api/<hash>.json` exactly like the
//! original catalog lookup. All HTTP goes through WinHTTP (no extra crates).

use crate::config::{config_dir, AppConfig};
use crate::core_bridge::lichii_profile_dir;
use crate::library::find_cover_for_title;
use image::imageops::{resize, FilterType};
use image::ImageFormat;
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
pub const SGDB_PROXY_DEFAULT: &str = "https://xsemu-sgdb-zortos.unkey.app/api/v2";
pub const IIDB_ORIGIN: &str = "https://iidb-api.iisu.network";
pub const IIDB_ASSETS_ORIGIN: &str = "https://assets.iisu.network";

const MAX_JSON_BYTES: usize = 4 * 1024 * 1024;
const MAX_IMAGE_BYTES: usize = 16 * 1024 * 1024;
const CACHE_TTL_SECS: u64 = 7 * 24 * 3600;
const USER_AGENT: &str = "Romaslator/1.0 (Windows NT 10.0; Win64; x64)";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ArtworkCategory {
    #[default]
    Grid,
    Hero,
    Banner,
    Icon,
}

impl ArtworkCategory {
    pub fn label(self) -> &'static str {
        match self {
            Self::Grid => "Cuadrícula",
            Self::Hero => "Hero",
            Self::Banner => "Banner",
            Self::Icon => "Icono",
        }
    }

    pub fn endpoint(self) -> &'static str {
        match self {
            Self::Grid => "grids",
            Self::Hero => "heroes",
            Self::Banner => "heroes",
            Self::Icon => "icons",
        }
    }

    pub fn query(self) -> &'static str {
        match self {
            Self::Grid => "?dimensions=512x512,1024x1024&types=static",
            Self::Hero => "?dimensions=1920x620,3840x1240,1600x650&types=static&nsfw=false&humor=false",
            Self::Banner => "?dimensions=1920x620,3840x1240,1600x650&types=static&nsfw=false&humor=false",
            Self::Icon => "?dimensions=256,512&mimes=image/png",
        }
    }

    pub fn file_stem(self) -> &'static str {
        match self {
            Self::Grid => "grid",
            Self::Hero => "hero",
            Self::Banner => "banner",
            Self::Icon => "icon",
        }
    }

    pub fn iidb_name(self) -> &'static str {
        match self {
            Self::Grid => "boxart",
            Self::Hero => "banner",
            Self::Banner => "banner",
            Self::Icon => "icon",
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
    SearchGames { query: String, api_key: String, proxy: String },
    FetchCategory { game_id: u64, category: ArtworkCategory, api_key: String, proxy: String },
    Thumb { key: String, url: String },
    Download { title_id: String, category: ArtworkCategory, url: String },
    IidbSearch { query: String, api_key: String },
    IidbGallery { parent_id: String, category: ArtworkCategory, api_key: String },
}

#[derive(Debug)]
pub enum ArtworkReply {
    Games(Vec<ArtworkItem>, String),
    Items(ArtworkCategory, Vec<ArtworkItem>, String),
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
        ArtworkRequest::SearchGames { query, api_key, proxy } => {
            let key = api_key.trim();
            let origin = if key.is_empty() { proxy_base(&proxy) } else { SGDB_ORIGIN.to_owned() };
            let path = format!("{}/games/search/{}", api_prefix(&origin), pct_encode(query.trim()));
            let headers = auth_headers(key);
            match fetch_json(&origin, &path, &headers) {
                Ok((status, body)) if status == 200 => {
                    let v = serde_json::from_slice::<serde_json::Value>(&body);
                    match v {
                        Ok(json) => {
                            let items = parse_games(&json);
                            let msg = if items.is_empty() {
                                "Sin coincidencias en el catálogo en línea".to_owned()
                            } else {
                                format!("{} juegos encontrados", items.len())
                            };
                            ArtworkReply::Games(items, msg)
                        }
                        Err(e) => ArtworkReply::Error(format!("Respuesta inválida: {e}")),
                    }
                }
                Ok((status, body)) => ArtworkReply::Error(format!("Catálogo respondió {status}: {}", short_body(&body))),
                Err(e) => ArtworkReply::Error(e),
            }
        }
        ArtworkRequest::FetchCategory { game_id, category, api_key, proxy } => {
            let key = api_key.trim();
            let origin = if key.is_empty() { proxy_base(&proxy) } else { SGDB_ORIGIN.to_owned() };
            let path = format!(
                "{}/{}/game/{}{}",
                api_prefix(&origin),
                category.endpoint(),
                game_id,
                category.query()
            );
            match fetch_json(&origin, &path, &auth_headers(key)) {
                Ok((status, body)) if status == 200 => match serde_json::from_slice::<serde_json::Value>(&body) {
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
            }
        }
        ArtworkRequest::Thumb { key, url } => match http_get(&url, &[], MAX_IMAGE_BYTES) {
            Ok((200, bytes)) if image::load_from_memory(&bytes).is_ok() => ArtworkReply::Thumb(key, bytes),
            Ok((status, _)) => ArtworkReply::Error(format!("Miniatura {status}")),
            Err(_) => ArtworkReply::Error("No se pudo cargar la miniatura".into()),
        },
        ArtworkRequest::Download { title_id, category, url } => {
            match http_get(&url, &[], MAX_IMAGE_BYTES) {
                Ok((200, bytes)) => match apply_downloaded(&title_id, category, &bytes) {
                    Ok((path, message)) => ArtworkReply::Applied { title_id, category, path, message },
                    Err(e) => ArtworkReply::Error(e),
                },
                Ok((status, _)) => ArtworkReply::Error(format!("Descarga respondió {status}")),
                Err(e) => ArtworkReply::Error(e),
            }
        }
        ArtworkRequest::IidbSearch { query, api_key } => {
            let key = api_key.trim();
            if key.is_empty() {
                return ArtworkReply::Error("Introduce una clave de galería iiDB para buscar".into());
            }
            let path = format!("/api/v1/games?search={}", pct_encode(query.trim()));
            match fetch_json(IIDB_ORIGIN, &path, &auth_headers(key)) {
                Ok((200, body)) => match serde_json::from_slice::<serde_json::Value>(&body) {
                    Ok(json) => {
                        let items = parse_games(&json);
                        let msg = format!("{} coincidencias de catálogo", items.len());
                        ArtworkReply::Games(items, msg)
                    }
                    Err(e) => ArtworkReply::Error(format!("Respuesta inválida: {e}")),
                },
                Ok((status, body)) => ArtworkReply::Error(format!("Catálogo respondió {status}: {}", short_body(&body))),
                Err(e) => ArtworkReply::Error(e),
            }
        }
        ArtworkRequest::IidbGallery { parent_id, category, api_key } => {
            let key = api_key.trim();
            if key.is_empty() {
                return ArtworkReply::Error("Introduce una clave de galería iiDB".into());
            }
            let path = format!(
                "/api/v1/games/{}/artwork?category={}",
                pct_encode(&parent_id),
                category.iidb_name()
            );
            match fetch_json(IIDB_ORIGIN, &path, &auth_headers(key)) {
                Ok((200, body)) => match serde_json::from_slice::<serde_json::Value>(&body) {
                    Ok(json) => {
                        let items = parse_artwork(&json);
                        let msg = format!("{} imágenes", items.len());
                        ArtworkReply::Items(category, items, msg)
                    }
                    Err(e) => ArtworkReply::Error(format!("Respuesta inválida: {e}")),
                },
                Ok((status, body)) => ArtworkReply::Error(format!("Galería respondió {status}: {}", short_body(&body))),
                Err(e) => ArtworkReply::Error(e),
            }
        }
    }
}

/// Proxy URLs already include `/api/v2`; only the official origin needs the prefix.
fn api_prefix(origin: &str) -> &'static str {
    if origin.trim_end_matches('/').ends_with(SGDB_API_PREFIX) {
        ""
    } else {
        SGDB_API_PREFIX
    }
}

fn proxy_base(override_url: &str) -> String {
    let custom = override_url.trim();
    if !custom.is_empty() {
        if custom.starts_with("http://") || custom.starts_with("https://") {
            return custom.trim_end_matches('/').to_owned();
        }
        return format!("https://{custom}");
    }
    if let Ok(env) = std::env::var("ROMA_SLATOR_SGDB_PROXY") {
        if !env.trim().is_empty() {
            return env.trim().trim_end_matches('/').to_owned();
        }
    }
    if let Ok(env) = std::env::var("LICHII_SGDB_PROXY") {
        if !env.trim().is_empty() {
            return env.trim().trim_end_matches('/').to_owned();
        }
    }
    SGDB_PROXY_DEFAULT.to_owned()
}

fn auth_headers(key: &str) -> Vec<(String, String)> {
    if key.is_empty() {
        Vec::new()
    } else {
        vec![("Authorization".into(), format!("Bearer {}", key.trim()))]
    }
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
    let text = String::from_utf8_lossy(body);
    text.chars().take(180).collect()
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

fn cache_file(origin: &str, path: &str) -> PathBuf {
    let mut h = Sha256::new();
    h.update(format!("{origin}|{path}").as_bytes());
    let hex: String = hex::encode(h.finalize());
    config_dir().join("artwork").join("sgdb").join("api").join(format!("{}.json", &hex[..16]))
}

fn fetch_json(origin: &str, path: &str, headers: &[(String, String)]) -> Result<(u16, Vec<u8>), String> {
    let cache = cache_file(origin, path);
    if let Ok(text) = std::fs::read_to_string(&cache) {
        if let Ok(entry) = serde_json::from_str::<CacheEntry>(&text) {
            if entry.status == 200 && entry.expires > now_secs() {
                return Ok((200, entry.body.into_bytes()));
            }
        }
    }
    let url = format!("{origin}{path}");
    let (status, body) = http_get(&url, headers, MAX_JSON_BYTES)?;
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

fn parse_games(json: &serde_json::Value) -> Vec<ArtworkItem> {
    let data = json.get("data").and_then(|v| v.as_array())
        .or_else(|| json.get("results").and_then(|v| v.as_array()))
        .or_else(|| json.as_array());
    let Some(data) = data else { return Vec::new() };
    data.iter().take(60).filter_map(|v| {
        let id = v.get("id").and_then(|x| x.as_u64())
            .or_else(|| v.get("id").and_then(|x| x.as_str()).and_then(|s| s.parse().ok()))?;
        let name = v.get("name").or_else(|| v.get("title"))
            .and_then(|x| x.as_str()).unwrap_or("").to_owned();
        let thumb = v.get("thumb").or_else(|| v.get("thumbnail"))
            .and_then(|x| x.as_str()).unwrap_or("").to_owned();
        let url = v.get("url").or_else(|| v.get("image"))
            .and_then(|x| x.as_str()).unwrap_or("").to_owned();
        Some(ArtworkItem { id, name, url, thumb, width: 0, height: 0 })
    }).collect()
}

fn parse_artwork(json: &serde_json::Value) -> Vec<ArtworkItem> {
    let data = json.get("data").and_then(|v| v.as_array())
        .or_else(|| json.get("results").and_then(|v| v.as_array()))
        .or_else(|| json.as_array());
    let Some(data) = data else { return Vec::new() };
    data.iter().take(60).filter_map(|v| {
        let id = v.get("id").and_then(|x| x.as_u64()).unwrap_or(0);
        let url = v.get("url").or_else(|| v.get("full"))
            .and_then(|x| x.as_str()).unwrap_or("").to_owned();
        if url.is_empty() || !url.starts_with("http") {
            return None;
        }
        let thumb = v.get("thumb").and_then(|x| x.as_str()).unwrap_or(&url).to_owned();
        let name = v.get("style").or_else(|| v.get("notes"))
            .and_then(|x| x.as_str()).unwrap_or("Arte").to_owned();
        let width = v.get("width").and_then(|x| x.as_u64()).unwrap_or(0) as u32;
        let height = v.get("height").and_then(|x| x.as_u64()).unwrap_or(0) as u32;
        Some(ArtworkItem { id, name, url, thumb, width, height })
    }).collect()
}

/// Custom art paths owned by the frontend, mirroring the native layout.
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
    let mut bases = vec![config_dir().join("artwork").join("sgdb").join("chosen")];
    if let Some(profile) = lichii_profile_dir() {
        bases.push(profile.join("artwork").join("sgdb").join("chosen"));
    }
    for base in bases {
        if let Ok(text) = std::fs::read_to_string(base.join(title_id)) {
            if let Ok(id) = text.trim().parse::<u64>() {
                return Some(id);
            }
        }
    }
    None
}

pub fn remember_game_id(title_id: &str, game_id: u64) {
    let dir = config_dir().join("artwork").join("sgdb");
    let _ = std::fs::create_dir_all(dir.join("chosen"));
    let _ = std::fs::create_dir_all(dir.join("declined"));
    let _ = std::fs::write(dir.join("chosen").join(title_id), game_id.to_string());
    let _ = std::fs::remove_file(dir.join("declined").join(title_id));
}

/// Seed the proxy game-id map from an already imported catalog profile so
/// artwork lookup works without an API key on first launch.
pub fn seed_chosen_from_profile() -> usize {
    let Some(profile) = lichii_profile_dir() else { return 0 };
    let src = profile.join("artwork").join("sgdb").join("chosen");
    let dst = config_dir().join("artwork").join("sgdb").join("chosen");
    let Ok(rd) = std::fs::read_dir(&src) else { return 0 };
    let _ = std::fs::create_dir_all(&dst);
    let mut copied = 0usize;
    for entry in rd.flatten() {
        let name = entry.file_name();
        let target = dst.join(&name);
        if !target.exists() && entry.path().is_file() {
            if std::fs::copy(entry.path(), &target).is_ok() {
                copied += 1;
            }
        }
    }
    copied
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

fn center_crop_square(img: &image::RgbaImage) -> image::RgbaImage {
    let (w, h) = img.dimensions();
    let side = w.min(h).max(1);
    let x = (w - side) / 2;
    let y = (h - side) / 2;
    image::imageops::crop_imm(img, x, y, side, side).to_image()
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

/// Replace the game's library icon with a 512x512 JPEG stored locally.
pub fn import_local_icon(title_id: &str, src: &Path) -> Result<PathBuf, String> {
    let img = image::open(src).map_err(|e| format!("No se pudo leer la imagen: {e}"))?.to_rgba8();
    let square = center_crop_square(&img);
    let sized = resize(&square, 512, 512, FilterType::Lanczos3);
    let dest = custom_dir(title_id).join("custom.jpg");
    save_jpeg(&to_rgb(&sized), &dest)?;
    Ok(dest)
}

/// Replace the wide background banner with a locally chosen image.
pub fn import_local_banner(title_id: &str, src: &Path) -> Result<PathBuf, String> {
    let img = image::open(src).map_err(|e| format!("No se pudo leer la imagen: {e}"))?.to_rgba8();
    let (w, h) = img.dimensions();
    let scale = (3840.0 / w as f32).min(1600.0 / h as f32).min(1.0);
    let nw = (w as f32 * scale).round().max(1.0) as u32;
    let nh = (h as f32 * scale).round().max(1.0) as u32;
    let sized = resize(&img, nw, nh, FilterType::Lanczos3);
    let dest = custom_dir(title_id).join("banner.jpg");
    save_jpeg(&to_rgb(&sized), &dest)?;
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
    let img = image::load_from_memory(bytes).map_err(|e| format!("Imagen inválida: {e}"))?.to_rgba8();
    match category {
        ArtworkCategory::Icon => {
            let square = center_crop_square(&img);
            let sized = resize(&square, 512, 512, FilterType::Lanczos3);
            let dest = custom_dir(title_id).join("custom.jpg");
            save_jpeg(&to_rgb(&sized), &dest)?;
            Ok((dest, "Icono aplicado a este juego".into()))
        }
        ArtworkCategory::Grid => {
            let (w, h) = img.dimensions();
            let scale = (1024.0 / w as f32).min(1600.0 / h as f32).min(1.0);
            let sized = resize(&img, (w as f32 * scale).max(1.0) as u32, (h as f32 * scale).max(1.0) as u32, FilterType::Lanczos3);
            let dest = custom_dir(title_id).join("custom.jpg");
            save_jpeg(&to_rgb(&sized), &dest)?;
            Ok((dest, "Carátula aplicada a este juego".into()))
        }
        ArtworkCategory::Hero | ArtworkCategory::Banner => {
            let (w, h) = img.dimensions();
            let scale = (3840.0 / w as f32).min(1600.0 / h as f32).min(1.0);
            let sized = resize(&img, (w as f32 * scale).max(1.0) as u32, (h as f32 * scale).max(1.0) as u32, FilterType::Lanczos3);
            let dest = custom_dir(title_id).join("banner.jpg");
            save_jpeg(&to_rgb(&sized), &dest)?;
            let rotation = config_dir().join("artwork").join("banner").join(format!("{title_id}.jpg"));
            let _ = std::fs::copy(&dest, &rotation);
            Ok((dest, "Banner aplicado al hueco del fondo".into()))
        }
    }
}

pub fn refresh_cover_for(title_id: &str, title: &str) -> Option<PathBuf> {
    find_cover_for_title(title_id, title)
}

pub fn artwork_origin_label(cfg: &AppConfig) -> &'static str {
    if cfg.customization.artwork.sgdb_api_key.trim().is_empty() {
        "Proxy compartido (sin clave)"
    } else {
        "Clave personal"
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
mod net {
    use super::USER_AGENT;
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStrExt;

    type HINTERNET = *mut c_void;
    type LPCWSTR = *const u16;

    const WINHTTP_ACCESS_TYPE_DEFAULT_PROXY: u32 = 0;
    const WINHTTP_FLAG_SECURE: u32 = 0x0080_0000;
    const WINHTTP_QUERY_STATUS_CODE: u32 = 19;
    const WINHTTP_QUERY_FLAG_NUMBER: u32 = 0x2000_0000;

    #[link(name = "winhttp")]
    extern "system" {
        fn WinHttpOpen(
            pwszUserAgent: LPCWSTR,
            dwAccessType: u32,
            pwszProxyName: LPCWSTR,
            pwszProxyBypass: LPCWSTR,
            dwFlags: u32,
        ) -> HINTERNET;
        fn WinHttpConnect(
            hSession: HINTERNET,
            pwszServerName: LPCWSTR,
            nServerPort: u16,
            dwReserved: u32,
        ) -> HINTERNET;
        fn WinHttpOpenRequest(
            hConnect: HINTERNET,
            pwszVerb: LPCWSTR,
            pwszObjectName: LPCWSTR,
            pwszVersion: LPCWSTR,
            pwszReferrer: LPCWSTR,
            ppwszAcceptTypes: *const LPCWSTR,
            dwFlags: u32,
        ) -> HINTERNET;
        fn WinHttpSetTimeouts(
            hInternet: HINTERNET,
            dwResolveTimeout: i32,
            dwConnectTimeout: i32,
            dwSendTimeout: i32,
            dwReceiveTimeout: i32,
        ) -> i32;
        fn WinHttpSendRequest(
            hRequest: HINTERNET,
            lpszHeaders: LPCWSTR,
            dwHeadersLength: u32,
            lpOptional: *const c_void,
            dwOptionalLength: u32,
            dwTotalLength: u32,
            dwContext: usize,
        ) -> i32;
        fn WinHttpReceiveResponse(hRequest: HINTERNET, lpReserved: *mut c_void) -> i32;
        fn WinHttpQueryHeaders(
            hRequest: HINTERNET,
            dwInfoLevel: u32,
            pwszName: LPCWSTR,
            lpBuffer: *mut c_void,
            lpdwBufferLength: *mut u32,
            lpdwIndex: *mut u32,
        ) -> i32;
        fn WinHttpReadData(
            hRequest: HINTERNET,
            lpBuffer: *mut c_void,
            dwNumberOfBytesToRead: u32,
            lpdwNumberOfBytesRead: *mut u32,
        ) -> i32;
        fn WinHttpCloseHandle(hInternet: HINTERNET) -> i32;
    }

    struct Handle(HINTERNET);
    impl Drop for Handle {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe { WinHttpCloseHandle(self.0) };
            }
        }
    }

    fn wide(s: &str) -> Vec<u16> {
        std::ffi::OsStr::new(s).encode_wide().chain(Some(0)).collect()
    }

    pub fn http_get(url: &str, headers: &[(String, String)], max_bytes: usize) -> Result<(u16, Vec<u8>), String> {
        let (secure, rest) = if let Some(r) = url.strip_prefix("https://") {
            (true, r)
        } else if let Some(r) = url.strip_prefix("http://") {
            (false, r)
        } else {
            return Err("URL no válida".into());
        };
        let (authority, object) = match rest.find('/') {
            Some(i) => (&rest[..i], &rest[i..]),
            None => (rest, "/"),
        };
        let (host, port) = if let Some((h, p)) = authority.rsplit_once(':') {
            (h, p.parse::<u16>().map_err(|_| "Puerto inválido".to_owned())?)
        } else {
            (authority, if secure { 443 } else { 80 })
        };
        if host.is_empty() {
            return Err("Servidor vacío".into());
        }

        unsafe {
            let session = Handle(WinHttpOpen(
                wide(USER_AGENT).as_ptr(),
                WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
                std::ptr::null(),
                std::ptr::null(),
                0,
            ));
            if session.0.is_null() {
                return Err("No se pudo abrir WinHTTP".into());
            }
            let connect = Handle(WinHttpConnect(session.0, wide(host).as_ptr(), port, 0));
            if connect.0.is_null() {
                return Err("No se pudo conectar al servidor".into());
            }
            let flags = if secure { WINHTTP_FLAG_SECURE } else { 0 };
            let verb = wide("GET");
            let obj = wide(object);
            let accept = wide("*/*");
            let mut accept_types = [accept.as_ptr(), std::ptr::null()];
            let request = Handle(WinHttpOpenRequest(
                connect.0,
                verb.as_ptr(),
                obj.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                accept_types.as_mut_ptr(),
                flags,
            ));
            if request.0.is_null() {
                return Err("No se pudo crear la petición".into());
            }
            WinHttpSetTimeouts(request.0, 5000, 6000, 6000, 18000);

            let mut header_text = String::from("Accept: application/json, image/*\r\n");
            for (k, v) in headers {
                header_text.push_str(&format!("{k}: {v}\r\n"));
            }
            let hdr = wide(&header_text);
            if WinHttpSendRequest(request.0, hdr.as_ptr(), u32::MAX, std::ptr::null(), 0, 0, 0) == 0 {
                return Err("Falló el envío de la petición".into());
            }
            if WinHttpReceiveResponse(request.0, std::ptr::null_mut()) == 0 {
                return Err("Sin respuesta del servidor".into());
            }
            let mut status: u32 = 0;
            let mut size = std::mem::size_of::<u32>() as u32;
            if WinHttpQueryHeaders(
                request.0,
                WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
                std::ptr::null(),
                &mut status as *mut u32 as *mut c_void,
                &mut size,
                std::ptr::null_mut(),
            ) == 0 {
                return Err("No se pudo leer el estado HTTP".into());
            }
            let mut body = Vec::new();
            let mut chunk = [0u8; 16 * 1024];
            loop {
                let mut read = 0u32;
                if WinHttpReadData(
                    request.0,
                    chunk.as_mut_ptr() as *mut c_void,
                    chunk.len() as u32,
                    &mut read,
                ) == 0 || read == 0 {
                    break;
                }
                if body.len() + read as usize > max_bytes {
                    return Err("La respuesta supera el límite de tamaño".into());
                }
                body.extend_from_slice(&chunk[..read as usize]);
            }
            Ok((status as u16, body))
        }
    }
}

#[cfg(not(windows))]
pub fn http_get(_url: &str, _headers: &[(String, String)], _max_bytes: usize) -> Result<(u16, Vec<u8>), String> {
    Err("WinHTTP solo está disponible en Windows".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn category_endpoints_match_catalog() {
        assert_eq!(ArtworkCategory::Grid.endpoint(), "grids");
        assert_eq!(ArtworkCategory::Hero.endpoint(), "heroes");
        assert_eq!(ArtworkCategory::Icon.endpoint(), "icons");
        assert!(ArtworkCategory::Hero.query().contains("1920x620"));
        assert!(ArtworkCategory::Icon.query().contains("image/png"));
    }

    #[test]
    fn api_prefix_is_not_duplicated_for_proxy() {
        assert_eq!(api_prefix(SGDB_PROXY_DEFAULT), "");
        assert_eq!(api_prefix("https://example.org/api/v2/"), "");
        assert_eq!(api_prefix(SGDB_ORIGIN), "/api/v2");
    }

    #[test]
    fn pct_encode_escapes_spaces() {
        assert_eq!(pct_encode("Star Fox 64"), "Star%20Fox%2064");
    }

    #[test]
    fn parse_catalog_and_artwork_payloads() {
        let games = serde_json::json!({"success":true,"data":[{"id":5503567,"name":"Pokopia"}]});
        let parsed = parse_games(&games);
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].id, 5503567);

        let art = serde_json::json!({"success":true,"data":[{"id":147562,"url":"https://cdn.example/a.png","width":1920,"height":620}]});
        let parsed = parse_artwork(&art);
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].width, 1920);
    }

    #[test]
    fn cache_entry_roundtrip() {
        let entry = CacheEntry {
            body: "{\"success\":true}".into(),
            expires: now_secs() + 60,
            path: "/api/v2/grids/game/1".into(),
            status: 200,
            v: 1,
        };
        let text = serde_json::to_string(&entry).unwrap();
        let back: CacheEntry = serde_json::from_str(&text).unwrap();
        assert_eq!(back.body, entry.body);
        assert_eq!(back.status, 200);
    }
}
