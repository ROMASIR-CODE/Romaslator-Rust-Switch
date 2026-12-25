//! Matte-black banner strip with crisp crossfade transitions for installed games.
//!
//! Banners are discovered from the loaded library (`<TITLE_ID>.jpg|png|webp` in
//! `artwork/banner`, `artwork/hero`, the game folder or imported artwork), so a
//! newly installed game joins the rotation without restarting the frontend.

use crate::config::{config_dir, BannerConfig};
use crate::library::{GameEntry, Library};
use crate::wallpaper::{adjust_image_in_place, to_color_image, WallpaperAdjust};
use image::imageops::{resize, FilterType};
use image::{GenericImageView, RgbaImage};
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Instant;

const BANNER_MAX_W: u32 = 1920;
const BANNER_MAX_H: u32 = 1080;
const SCAN_INTERVAL_SECS: u64 = 2;

struct Banner {
    path: PathBuf,
    title: String,
}

pub struct BannerEngine {
    banners: Vec<Banner>,
    textures: HashMap<PathBuf, (egui::TextureHandle, [u32; 2])>,
    last_scan: Option<Instant>,
    current: usize,
    previous: Option<usize>,
    timer: f32,
    fading: bool,
    fade: f32,
    cache_key: String,
    preferred_path: Option<PathBuf>,
}

impl Default for BannerEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl BannerEngine {
    pub fn new() -> Self {
        Self {
            banners: Vec::new(),
            textures: HashMap::new(),
            last_scan: None,
            current: 0,
            previous: None,
            timer: 0.0,
            fading: true,
            fade: 0.0,
            cache_key: String::new(),
            preferred_path: None,
        }
    }

    /// Keep the banner strip locked to the selected game's artwork.
    /// Passing `None` restores the automatic rotation.
    pub fn select_path(&mut self, path: Option<PathBuf>) {
        if self.preferred_path == path {
            return;
        }
        self.preferred_path = path;
        self.activate_preferred();
    }

    fn activate_preferred(&mut self) {
        if self.preferred_path.is_some() {
            if let Some(idx) = self.preferred_path.as_ref()
                .and_then(|p| self.banners.iter().position(|b| &b.path == p))
            {
                if idx != self.current {
                    self.previous = Some(self.current);
                    self.current = idx;
                    self.timer = 0.0;
                    self.fading = true;
                    self.fade = 0.0;
                }
            }
            return;
        }
        self.previous = None;
        self.timer = 0.0;
        self.fading = true;
        self.fade = 0.0;
    }

    pub fn invalidate(&mut self) {
        self.last_scan = None;
    }

    pub fn count(&self) -> usize {
        self.banners.len()
    }

    pub fn rescan(&mut self) {
        let lib = Library::load();
        let mut found: Vec<Banner> = Vec::new();
        for game in &lib.games {
            if let Some(path) = game.banner_path() {
                found.push(Banner { path, title: game.title.clone() });
            }
        }
        let art = config_dir().join("artwork");
        for folder in ["banner", "hero", "custom"] {
            let dir = art.join(folder);
            let Ok(rd) = std::fs::read_dir(&dir) else { continue };
            for entry in rd.flatten().take(256) {
                let path = entry.path();
                if path.is_dir() {
                    // custom/<TITLE_ID>/banner.jpg
                    let Ok(sub) = std::fs::read_dir(&path) else { continue };
                    for item in sub.flatten().take(8) {
                        let p = item.path();
                        let name = p.file_stem().and_then(|s| s.to_str()).unwrap_or("");
                        if name.eq_ignore_ascii_case("banner") && is_image(&p) && !found.iter().any(|b| b.path == p) {
                            let title = path.file_name().unwrap_or_default().to_string_lossy().to_string();
                            found.push(Banner { path: p, title });
                        }
                    }
                    continue;
                }
                if !is_image(&path) || found.iter().any(|b| b.path == path) {
                    continue;
                }
                if let Ok((w, h)) = image::image_dimensions(&path) {
                    if h == 0 || (w as f32 / h as f32) < 1.35 {
                        continue;
                    }
                }
                let title = path.file_stem().unwrap_or_default().to_string_lossy().to_string();
                found.push(Banner { path, title });
            }
        }
        found.sort_by(|a, b| a.path.cmp(&b.path));
        found.dedup_by(|a, b| a.path == b.path);
        found.sort_by(|a, b| a.path.cmp(&b.path));
        if found.iter().map(|b| &b.path).ne(self.banners.iter().map(|b| &b.path)) {
            let keep = found.get(self.current).map(|b| b.path.clone());
            self.current = keep
                .and_then(|p| found.iter().position(|b| b.path == p))
                .unwrap_or(0);
            self.banners = found;
            self.previous = None;
            self.fading = true;
            self.fade = 0.0;
            self.timer = 0.0;
            self.activate_preferred();
        }
        self.last_scan = Some(Instant::now());
    }

    pub fn paint(
        &mut self,
        ctx: &egui::Context,
        rect: egui::Rect,
        cfg: &BannerConfig,
        adjust: &WallpaperAdjust,
        dt: f32,
        layer: egui::LayerId,
    ) {
        if self.last_scan.map(|t| t.elapsed().as_secs() >= SCAN_INTERVAL_SECS).unwrap_or(true) {
            self.rescan();
        }
        if self.banners.is_empty() {
            return;
        }
        if self.preferred_path.is_some()
            && self.preferred_path.as_ref().is_some_and(|p| !self.banners.iter().any(|b| &b.path == p))
        {
            return;
        }
        let inset_x = cfg.inset.clamp(0.0, 120.0);
        let inset_y = (inset_x * 0.45).clamp(6.0, 40.0);
        let inner = egui::Rect::from_min_max(
            egui::pos2(rect.left() + inset_x, rect.top() + inset_y),
            egui::pos2(rect.right() - inset_x, rect.bottom() - inset_y),
        );
        if inner.width() < 40.0 || inner.height() < 40.0 {
            return;
        }
        let aspect = self.current_aspect(ctx, cfg, adjust);
        // Fit the cut-out to the artwork's aspect ratio so the whole banner is
        // visible on any display instead of being centre-cropped on fullscreen.
        let (w, h) = if inner.width() / inner.height() > aspect {
            (inner.height() * aspect, inner.height())
        } else {
            (inner.width(), inner.width() / aspect)
        };
        let section = egui::Rect::from_center_size(inner.center(), egui::vec2(w, h));
        let painter = ctx.layer_painter(layer);
        let matte = egui::Color32::from_rgb(9, 10, 10);
        let corner = egui::CornerRadius::same(14);

        // Feather the matte cut-out into the surrounding wallpaper so the
        // window reads as a recessed slot instead of a solid rectangle.
        let halo = 18.0;
        for i in 0..8 {
            let t = (i + 1) as f32 / 8.0;
            let grow = halo * (1.0 - t);
            let a = ((1.0 - t) * (1.0 - t) * 150.0) as u8;
            painter.rect_filled(
                section.expand(grow),
                egui::CornerRadius::same(14 + grow as u8),
                egui::Color32::from_rgba_premultiplied(9, 10, 10, a),
            );
        }
        painter.rect_filled(section, corner, matte);
        painter.rect_stroke(
            section,
            corner,
            egui::Stroke::new(1.0, egui::Color32::from_rgba_premultiplied(72, 118, 84, 130)),
            egui::StrokeKind::Inside,
        );

        let interval = cfg.interval_seconds.clamp(1.5, 60.0);
        let xfade = cfg.crossfade_seconds.clamp(0.2, interval * 0.8);
        self.timer += dt;
        if self.fading {
            self.fade = (self.timer / xfade).clamp(0.0, 1.0);
            if self.fade >= 1.0 {
                self.fading = false;
                self.previous = None;
                self.timer = 0.0;
                self.fade = 1.0;
            }
        } else if self.preferred_path.is_none() && self.timer >= interval {
            self.previous = Some(self.current);
            self.current = (self.current + 1) % self.banners.len();
            self.timer = 0.0;
            self.fading = true;
            self.fade = 0.0;
        }

        let key = format!(
            "{}|{:.1}|{:.2}|{:.2}|{:02x}{:02x}{:02x}|{:.2}",
            cfg.blur,
            cfg.dim,
            adjust.brightness,
            adjust.opacity,
            adjust.tint.0,
            adjust.tint.1,
            adjust.tint.2,
            adjust.tint_strength
        );
        if key != self.cache_key {
            self.textures.clear();
            self.cache_key = key;
        }

        let blended = self.smoothstep(self.fade);
        if let Some(prev) = self.previous {
            let alpha = ((1.0 - blended) * 255.0) as u8;
            if alpha > 0 {
                self.draw_banner(ctx, &painter, prev, section, cfg, adjust, alpha);
            }
        }
        let alpha = (blended * 255.0) as u8;
        if alpha > 0 {
            self.draw_banner(ctx, &painter, self.current, section, cfg, adjust, alpha);
        }

        // Soft inner vignette at the bottom edge of the cut-out.
        painter.rect_filled(
            egui::Rect::from_min_max(egui::pos2(section.left(), section.bottom() - 22.0), section.right_bottom()),
            egui::CornerRadius::same(14),
            egui::Color32::from_rgba_premultiplied(9, 10, 10, 120),
        );
    }

    fn smoothstep(&self, t: f32) -> f32 {
        t * t * (3.0 - 2.0 * t)
    }

    fn banner_texture(
        &mut self,
        ctx: &egui::Context,
        cfg: &BannerConfig,
        adjust: &WallpaperAdjust,
        index: usize,
    ) -> Option<(egui::TextureId, [u32; 2])> {
        let banner = self.banners.get(index)?;
        if let Some((handle, size)) = self.textures.get(&banner.path) {
            return Some((handle.id(), *size));
        }
        let img = load_banner(&banner.path, cfg, adjust).ok()?;
        let size = [img.width(), img.height()];
        let handle = ctx.load_texture(
            format!("romaslator_banner_{}_{}", banner.title, banner.path.display()),
            to_color_image(&img),
            egui::TextureOptions::LINEAR,
        );
        let tex = handle.id();
        self.textures.insert(banner.path.clone(), (handle, size));
        Some((tex, size))
    }

    fn current_aspect(&mut self, ctx: &egui::Context, cfg: &BannerConfig, adjust: &WallpaperAdjust) -> f32 {
        if let Some((_, [w, h])) = self.banner_texture(ctx, cfg, adjust, self.current) {
            if w > 0 && h > 0 {
                return w as f32 / h as f32;
            }
        }
        16.0 / 9.0
    }

    fn draw_banner(
        &mut self,
        ctx: &egui::Context,
        painter: &egui::Painter,
        index: usize,
        section: egui::Rect,
        cfg: &BannerConfig,
        adjust: &WallpaperAdjust,
        alpha: u8,
    ) {
        let Some((tex, [tw, th])) = self.banner_texture(ctx, cfg, adjust, index) else { return };
        let scale = (section.width() / tw as f32).min(section.height() / th as f32);
        let w = tw as f32 * scale;
        let h = th as f32 * scale;
        let target = egui::Rect::from_center_size(section.center(), egui::vec2(w, h));
        painter.image(
            tex,
            target,
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            egui::Color32::from_rgba_premultiplied(255, 255, 255, alpha),
        );
    }
}

fn load_banner(path: &PathBuf, cfg: &BannerConfig, adjust: &WallpaperAdjust) -> Result<RgbaImage, String> {
    let img = image::open(path).map_err(|e| e.to_string())?;
    let (w, h) = img.dimensions();
    let scale = (BANNER_MAX_W as f32 / w as f32).min(BANNER_MAX_H as f32 / h as f32).min(1.0);
    let nw = ((w as f32 * scale).round() as u32).max(1);
    let nh = ((h as f32 * scale).round() as u32).max(1);
    let mut out = resize(&img.to_rgba8(), nw, nh, FilterType::Lanczos3);
    let mut a = adjust.clone();
    // Game banners stay sharp; only the wallpaper behind them may be blurred.
    a.blur = 0.0;
    a.brightness = (a.brightness * (1.0 - cfg.dim.clamp(0.0, 0.8))).clamp(0.15, 2.0);
    adjust_image_in_place(&mut out, &a);
    // Force opaque art so the crossfade tint blends cleanly on the matte band.
    for px in out.pixels_mut() {
        px[3] = 255;
    }
    Ok(out)
}

fn is_image(path: &PathBuf) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| matches!(e.to_ascii_lowercase().as_str(), "jpg" | "jpeg" | "png" | "webp"))
}

/// Discover a banner path for any game entry (used by tests and the UI summary).
pub fn banner_for_game(game: &GameEntry) -> Option<PathBuf> {
    game.banner_path()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn select_path_locks_preferred_banner_with_crossfade() {
        let mut engine = BannerEngine::new();
        engine.banners = vec![
            Banner { path: PathBuf::from("a.jpg"), title: "A".into() },
            Banner { path: PathBuf::from("b.jpg"), title: "B".into() },
        ];
        engine.current = 0;
        engine.fading = false;
        engine.fade = 1.0;
        engine.select_path(Some(PathBuf::from("b.jpg")));
        assert_eq!(engine.current, 1);
        assert_eq!(engine.previous, Some(0));
        assert!(engine.fading);
        engine.select_path(None);
        assert_eq!(engine.previous, None);
    }
}
