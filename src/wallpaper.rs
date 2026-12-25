//! Wallpaper engine: procedural forest, static images, animated GIF and HTML/CSS
//! backgrounds, with live adjustment controls (opacity, blur, brightness, zoom,
//! pan, tint, parallax, fit, animation speed).

use crate::banner::BannerEngine;
use crate::config::BannerConfig;
use crate::html_wallpaper::render_html_wallpaper;
use crate::theme::Rgb;
use image::{imageops::{resize, FilterType}, GenericImageView, Rgba, RgbaImage};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::{Instant, SystemTime};

const MAX_W: u32 = 1600;
const MAX_H: u32 = 1000;
const FOREST_MAX_W: u32 = 560;
const FOREST_MAX_H: u32 = 360;
const MAX_GIF_FRAMES: usize = 120;

/// Matte pine needle green: uniform, zero animation, zero per-frame CPU cost.
pub const PINE_RGB: [u8; 3] = [25, 56, 38];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WallpaperKind {
    Pine,
    Forest,
    Image,
    Gif,
    Html,
    Banners,
    None,
}

impl WallpaperKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Pine => "Pino mate (predeterminado)",
            Self::Forest => "Bosque procedural (animado)",
            Self::Image => "Imagen (PNG / JPG / WebP / BMP)",
            Self::Gif => "GIF animado",
            Self::Html => "HTML / CSS",
            Self::Banners => "Banners de juegos (negro mate · difuminado)",
            Self::None => "Sin fondo",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WallpaperFit {
    Cover,
    Contain,
    Stretch,
    Tile,
}

impl WallpaperFit {
    pub fn label(self) -> &'static str {
        match self {
            Self::Cover => "Cubrir",
            Self::Contain => "Ajustar",
            Self::Stretch => "Estirar",
            Self::Tile => "Mosaico",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WallpaperAdjust {
    pub opacity: f32,
    pub blur: f32,
    pub brightness: f32,
    pub zoom: f32,
    pub offset_x: f32,
    pub offset_y: f32,
    pub tint: Rgb,
    pub tint_strength: f32,
    pub parallax: f32,
    pub animation_speed: f32,
    pub fit: WallpaperFit,
    pub animate_forest: bool,
}

impl Default for WallpaperAdjust {
    fn default() -> Self {
        Self {
            opacity: 1.0,
            blur: 0.0,
            brightness: 1.0,
            zoom: 1.0,
            offset_x: 0.0,
            offset_y: 0.0,
            tint: Rgb(PINE_RGB[0], PINE_RGB[1], PINE_RGB[2]),
            tint_strength: 0.0,
            parallax: 0.0,
            animation_speed: 1.0,
            fit: WallpaperFit::Cover,
            animate_forest: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WallpaperConfig {
    pub kind: WallpaperKind,
    pub path: Option<PathBuf>,
    pub adjust: WallpaperAdjust,
}

impl Default for WallpaperConfig {
    fn default() -> Self {
        Self {
            kind: WallpaperKind::Pine,
            path: None,
            adjust: WallpaperAdjust::default(),
        }
    }
}

/// Solid matte pine texture; an 8x8 buffer scales to any window with no noise.
pub fn render_pine(w: u32, h: u32) -> RgbaImage {
    RgbaImage::from_pixel(w.clamp(1, 8), h.clamp(1, 8), Rgba([PINE_RGB[0], PINE_RGB[1], PINE_RGB[2], 255]))
}

pub struct WallpaperEngine {
    texture: Option<egui::TextureHandle>,
    prev_texture: Option<egui::TextureHandle>,
    crossfade: f32,
    transition_key: String,
    cache_key: String,
    gif_frames: Vec<RgbaImage>,
    gif_delays: Vec<u32>,
    gif_index: usize,
    gif_timer: f32,
    forest_clock: f32,
    last_error: Option<String>,
    last_reload: Instant,
    source_mtime: Option<SystemTime>,
    pub banners: BannerEngine,
    pub banner_config: BannerConfig,
}

impl Default for WallpaperEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl WallpaperEngine {
    pub fn new() -> Self {
        Self {
            texture: None,
            prev_texture: None,
            crossfade: 1.0,
            transition_key: String::new(),
            cache_key: String::new(),
            gif_frames: Vec::new(),
            gif_delays: Vec::new(),
            gif_index: 0,
            gif_timer: 0.0,
            forest_clock: 0.0,
            last_error: None,
            last_reload: Instant::now() - std::time::Duration::from_secs(10),
            source_mtime: None,
            banners: BannerEngine::new(),
            banner_config: BannerConfig::default(),
        }
    }

    pub fn error(&self) -> Option<&str> {
        self.last_error.as_deref()
    }

    pub fn is_transitioning(&self) -> bool {
        self.prev_texture.is_some() && self.crossfade < 1.0
    }

    pub fn invalidate(&mut self) {
        self.cache_key.clear();
        self.gif_frames.clear();
        self.gif_delays.clear();
        self.last_reload = Instant::now() - std::time::Duration::from_secs(10);
        self.banners.invalidate();
    }

    pub fn paint(
        &mut self,
        ctx: &egui::Context,
        rect: egui::Rect,
        cfg: &WallpaperConfig,
        dt: f32,
        pointer: Option<egui::Vec2>,
    ) {
        if cfg.kind == WallpaperKind::None {
            return;
        }

        let source_key = format!("{:?}|{:?}", cfg.kind, cfg.path);
        if source_key != self.transition_key {
            self.transition_key = source_key;
            self.prev_texture = self.texture.take();
            self.crossfade = if self.prev_texture.is_some() { 0.0 } else { 1.0 };
        }

        let size = ((rect.width() / 1.5).clamp(320.0, MAX_W as f32)) as u32;
        let target = (size, ((size as f32 * rect.height() / rect.width().max(1.0)).clamp(200.0, MAX_H as f32)) as u32);
        // The procedural forest is a soft background: a small texture upscaled
        // linearly looks identical and costs ~6x less CPU/GPU per animation tick.
        let forest_target = fit_dimensions(target.0, target.1, FOREST_MAX_W, FOREST_MAX_H);
        let a = &cfg.adjust;
        let pixel_key = format!(
            "{:?}|{:?}|{:.2}|{:.1}|{:.2}|{:02x}{:02x}{:02x}|{:.2}|{:.1}|{}|{}x{}",
            cfg.kind,
            cfg.path,
            a.opacity,
            a.blur,
            a.brightness,
            a.tint.0,
            a.tint.1,
            a.tint.2,
            a.tint_strength,
            a.animation_speed,
            a.fit as u8,
            target.0,
            target.1
        );
        let mtime = cfg.path.as_ref().and_then(|p| std::fs::metadata(p).ok()).and_then(|m| m.modified().ok());

        if cfg.kind == WallpaperKind::Pine {
            if self.cache_key != pixel_key || self.texture.is_none() {
                let mut base = render_pine(8, 8);
                adjust_image_in_place(&mut base, a);
                self.texture = Some(ctx.load_texture(
                    "romaslator_wallpaper",
                    to_color_image(&base),
                    egui::TextureOptions::NEAREST,
                ));
                self.cache_key = pixel_key;
                self.last_error = None;
            }
        } else if cfg.kind == WallpaperKind::Gif && !self.gif_frames.is_empty() {
            let delay = self.gif_delays.get(self.gif_index).copied().unwrap_or(80) as f32
                / a.animation_speed.clamp(0.1, 4.0);
            self.gif_timer += dt * 1000.0;
            if self.gif_timer >= delay.max(16.0) {
                self.gif_timer = 0.0;
                self.gif_index = (self.gif_index + 1) % self.gif_frames.len();
                let frame = &self.gif_frames[self.gif_index];
                let mut adjusted = adjust_image(frame, a);
                if a.fit == WallpaperFit::Tile {
                    adjusted = tile_image(&adjusted, target.0, target.1);
                }
                self.texture = Some(ctx.load_texture(
                    "romaslator_wallpaper",
                    to_color_image(&adjusted),
                    egui::TextureOptions::LINEAR,
                ));
                self.cache_key = format!("{pixel_key}#{}", self.gif_index);
            }
        } else if cfg.kind == WallpaperKind::Forest && a.animate_forest {
            self.forest_clock += dt * a.animation_speed;
            let phase = (self.forest_clock * 4.0) as u64;
            let key = format!("{pixel_key}#{phase}");
            if key != self.cache_key {
                let mut base = render_forest(forest_target.0, forest_target.1, self.forest_clock);
                adjust_image_in_place(&mut base, a);
                self.texture = Some(ctx.load_texture(
                    "romaslator_wallpaper",
                    to_color_image(&base),
                    egui::TextureOptions::LINEAR,
                ));
                self.cache_key = key;
            }
        } else if mtime != self.source_mtime || self.cache_key != pixel_key || self.texture.is_none() {
            match self.load_source(cfg, if cfg.kind == WallpaperKind::Forest { forest_target } else { target }) {
                Ok(base) => {
                    let mut adjusted = adjust_image(&base, a);
                    if a.fit == WallpaperFit::Tile {
                        adjusted = tile_image(&adjusted, target.0, target.1);
                    }
                    self.texture = Some(ctx.load_texture(
                        "romaslator_wallpaper",
                        to_color_image(&adjusted),
                        egui::TextureOptions::LINEAR,
                    ));
                    self.cache_key = pixel_key;
                    self.source_mtime = mtime;
                    self.last_error = None;
                }
                Err(e) => {
                    self.last_error = Some(e);
                    let fallback = adjust_image(&render_forest(forest_target.0, forest_target.1, 0.0), a);
                    self.texture = Some(ctx.load_texture(
                        "romaslator_wallpaper",
                        to_color_image(&fallback),
                        egui::TextureOptions::LINEAR,
                    ));
                    self.cache_key = format!("fallback|{pixel_key}");
                }
            }
        }

        // Reload HTML when the file changes on disk.
        if cfg.kind == WallpaperKind::Html
            && self.last_reload.elapsed() > std::time::Duration::from_millis(600)
            && mtime != self.source_mtime
        {
            self.invalidate();
            self.last_reload = Instant::now();
        }

        if let Some(tex) = &self.texture {
            let zoom = a.zoom.clamp(0.5, 3.0);
            let mut ox = a.offset_x;
            let mut oy = a.offset_y;
            if a.parallax > 0.0 {
                if let Some(p) = pointer {
                    ox += p.x * 0.08 * a.parallax;
                    oy += p.y * 0.08 * a.parallax;
                }
            }
            let uv = if a.fit == WallpaperFit::Tile {
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0))
            } else {
                let span_x = (1.0 / zoom).clamp(0.2, 1.0);
                let span_y = (1.0 / zoom).clamp(0.2, 1.0);
                let cx = (0.5 + ox).clamp(span_x * 0.5, 1.0 - span_x * 0.5);
                let cy = (0.5 + oy).clamp(span_y * 0.5, 1.0 - span_y * 0.5);
                egui::Rect::from_min_max(
                    egui::pos2(cx - span_x * 0.5, cy - span_y * 0.5),
                    egui::pos2(cx + span_x * 0.5, cy + span_y * 0.5),
                )
            };
            if self.prev_texture.is_some() {
                self.crossfade = (self.crossfade + dt / 0.35).clamp(0.0, 1.0);
            }
            let t = self.crossfade * self.crossfade * (3.0 - 2.0 * self.crossfade);
            let layer = ctx.layer_painter(egui::LayerId::background());
            if let Some(prev) = &self.prev_texture {
                if t < 1.0 {
                    layer.image(prev.id(), rect, uv, egui::Color32::from_white_alpha(((1.0 - t) * 255.0) as u8));
                } else {
                    self.prev_texture = None;
                }
            }
            layer.image(tex.id(), rect, uv, egui::Color32::from_white_alpha((t * 255.0) as u8));
        }

    }

    /// Lock the banner strip to the artwork of the currently selected game.
    pub fn select_banner(&mut self, path: Option<PathBuf>) {
        self.banners.select_path(path);
    }

    /// Paint the inset banner window on its own background layer inside a
    /// reserved strip of the screen, behind every menu and option widget.
    pub fn paint_banner_window(
        &mut self,
        ctx: &egui::Context,
        rect: egui::Rect,
        cfg: &WallpaperConfig,
        dt: f32,
    ) {
        if !self.banner_config.enabled || !self.banner_config.show_in_library {
            return;
        }
        if cfg.kind != WallpaperKind::Banners && !self.banner_config.show_in_any_wallpaper {
            return;
        }
        // Paint on the base background layer *before* any panel is enqueued.
        // A separate Order::Background layer would be registered after the
        // panel layer and egui would draw it on top of the selection buttons.
        let layer = egui::LayerId::background();
        self.banners.paint(ctx, rect, &self.banner_config, &cfg.adjust, dt, layer);
    }

    fn load_source(&mut self, cfg: &WallpaperConfig, target: (u32, u32)) -> Result<RgbaImage, String> {
        match cfg.kind {
            WallpaperKind::Pine => Ok(render_pine(8, 8)),
            WallpaperKind::Forest => Ok(render_forest(target.0, target.1, 0.0)),
            WallpaperKind::Banners => Ok(render_pine(8, 8)),
            WallpaperKind::None => Ok(RgbaImage::new(target.0, target.1)),
            WallpaperKind::Image | WallpaperKind::Gif | WallpaperKind::Html => {
                let path = cfg.path.as_ref().ok_or_else(|| "No se seleccionó archivo de fondo".to_owned())?;
                if !path.is_file() {
                    return Err(format!("Archivo no encontrado: {}", path.display()));
                }
                match cfg.kind {
                    WallpaperKind::Gif => self.load_gif(path, target),
                    WallpaperKind::Html => {
                        self.last_reload = Instant::now();
                        render_html_wallpaper(path, target.0, target.1)
                    }
                    _ => {
                        let img = image::open(path).map_err(|e| format!("No se pudo decodificar: {e}"))?;
                        let (w, h) = img.dimensions();
                        let scale = if cfg.adjust.fit == WallpaperFit::Contain {
                            (target.0 as f32 / w as f32).min(target.1 as f32 / h as f32)
                        } else {
                            (target.0 as f32 / w as f32).max(target.1 as f32 / h as f32)
                        };
                        let nw = ((w as f32 * scale).round() as u32).clamp(1, MAX_W);
                        let nh = ((h as f32 * scale).round() as u32).clamp(1, MAX_H);
                        Ok(resize(&img.to_rgba8(), nw, nh, FilterType::Lanczos3))
                    }
                }
            }
        }
    }

    fn load_gif(&mut self, path: &PathBuf, target: (u32, u32)) -> Result<RgbaImage, String> {
        let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
        let mut decoder = gif::DecodeOptions::new();
        decoder.set_color_output(gif::ColorOutput::RGBA);
        let mut reader = decoder.read_info(file).map_err(|e| e.to_string())?;
        self.gif_frames.clear();
        self.gif_delays.clear();
        let mut first: Option<RgbaImage> = None;
        while let Some(frame) = reader.read_next_frame().map_err(|e| e.to_string())? {
            if self.gif_frames.len() >= MAX_GIF_FRAMES {
                break;
            }
            let (w, h) = (frame.width as u32, frame.height as u32);
            if w == 0 || h == 0 || w > 4096 || h > 4096 {
                continue;
            }
            let img = RgbaImage::from_raw(w, h, frame.buffer.to_vec())
                .ok_or_else(|| "Frame GIF corrupto".to_owned())?;
            let (tw, th) = fit_dimensions(w, h, target.0, target.1);
            let resized = resize(&img, tw, th, FilterType::Triangle);
            if first.is_none() {
                first = Some(resized.clone());
            }
            self.gif_frames.push(resized);
            self.gif_delays.push(u32::from(frame.delay.max(2)) * 10);
        }
        self.gif_index = 0;
        self.gif_timer = 0.0;
        first.ok_or_else(|| "El GIF no contiene frames válidos".to_owned())
    }
}

fn fit_dimensions(w: u32, h: u32, max_w: u32, max_h: u32) -> (u32, u32) {
    let scale = (max_w as f32 / w as f32).min(max_h as f32 / h as f32).min(1.0);
    (((w as f32 * scale).round() as u32).max(1), ((h as f32 * scale).round() as u32).max(1))
}

pub(crate) fn to_color_image(img: &RgbaImage) -> egui::ColorImage {
    let (w, h) = img.dimensions();
    egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], img.as_raw())
}

fn adjust_image(src: &RgbaImage, a: &WallpaperAdjust) -> RgbaImage {
    let mut out = src.clone();
    adjust_image_in_place(&mut out, a);
    out
}

pub(crate) fn adjust_image_in_place(out: &mut RgbaImage, a: &WallpaperAdjust) {
    let radius = a.blur.clamp(0.0, 24.0) as i32;
    if radius > 0 {
        *out = box_blur(out, radius.min(10), 2);
    }
    let brightness = a.brightness.clamp(0.25, 2.0);
    let alpha = (a.opacity.clamp(0.05, 1.0) * 255.0) as u8;
    let ts = a.tint_strength.clamp(0.0, 1.0);
    let tint = [a.tint.0 as f32, a.tint.1 as f32, a.tint.2 as f32];
    let keep = 1.0 - ts;
    let ar = alpha as f32 / 255.0;
    for px in out.pixels_mut() {
        px[0] = ((px[0] as f32 * brightness) * keep + tint[0] * ts).clamp(0.0, 255.0) as u8;
        px[1] = ((px[1] as f32 * brightness) * keep + tint[1] * ts).clamp(0.0, 255.0) as u8;
        px[2] = ((px[2] as f32 * brightness) * keep + tint[2] * ts).clamp(0.0, 255.0) as u8;
        px[3] = (px[3] as f32 * ar).clamp(0.0, 255.0) as u8;
    }
}

fn tile_image(src: &RgbaImage, w: u32, h: u32) -> RgbaImage {
    let (sw, sh) = src.dimensions();
    let mut out = RgbaImage::new(w, h);
    for y in 0..h {
        for x in 0..w {
            *out.get_pixel_mut(x, y) = *src.get_pixel(x % sw.max(1), y % sh.max(1));
        }
    }
    out
}

/// Two-pass separable box blur with sliding-window prefix sums: O(n) per pixel.
fn box_blur(src: &RgbaImage, radius: i32, passes: usize) -> RgbaImage {
    let (w, h) = src.dimensions();
    let mut current = src.clone();
    for _ in 0..passes {
        let mut tmp = RgbaImage::new(w, h);
        for y in 0..h {
            let mut sum = [0u64; 4];
            let mut count = 0u64;
            for dx in -radius..=radius {
                let x = dx.clamp(0, w as i32 - 1) as u32;
                let p = current.get_pixel(x, y);
                for c in 0..4 {
                    sum[c] += p[c] as u64;
                }
                count += 1;
            }
            for x in 0..w {
                let val = Rgba([
                    (sum[0] / count) as u8,
                    (sum[1] / count) as u8,
                    (sum[2] / count) as u8,
                    (sum[3] / count) as u8,
                ]);
                *tmp.get_pixel_mut(x, y) = val;
                let remove = (x as i32 - radius).clamp(0, w as i32 - 1) as u32;
                let add = (x as i32 + radius + 1).clamp(0, w as i32 - 1) as u32;
                let pr = current.get_pixel(remove, y);
                let pa = current.get_pixel(add, y);
                for c in 0..4 {
                    sum[c] = sum[c] + pa[c] as u64 - pr[c] as u64;
                }
            }
        }
        let mut out = RgbaImage::new(w, h);
        for x in 0..w {
            let mut sum = [0u64; 4];
            let mut count = 0u64;
            for dy in -radius..=radius {
                let y = dy.clamp(0, h as i32 - 1) as u32;
                let p = tmp.get_pixel(x, y);
                for c in 0..4 {
                    sum[c] += p[c] as u64;
                }
                count += 1;
            }
            for y in 0..h {
                let val = Rgba([
                    (sum[0] / count) as u8,
                    (sum[1] / count) as u8,
                    (sum[2] / count) as u8,
                    (sum[3] / count) as u8,
                ]);
                *out.get_pixel_mut(x, y) = val;
                let remove = (y as i32 - radius).clamp(0, h as i32 - 1) as u32;
                let add = (y as i32 + radius + 1).clamp(0, h as i32 - 1) as u32;
                let pr = tmp.get_pixel(x, remove);
                let pa = tmp.get_pixel(x, add);
                for c in 0..4 {
                    sum[c] = sum[c] + pa[c] as u64 - pr[c] as u64;
                }
            }
        }
        current = out;
    }
    current
}

/// Deterministic forest/nature wallpaper rendered procedurally (no external assets).
pub fn render_forest(w: u32, h: u32, time: f32) -> RgbaImage {
    let w = w.clamp(64, FOREST_MAX_W);
    let h = h.clamp(64, FOREST_MAX_H);
    let mut img = RgbaImage::new(w, h);
    let wf = w as f32;
    let hf = h as f32;

    // Precompute the horizontal vignette term; the sky glow uses a cubic
    // polynomial instead of exp() to keep animated redraws off the hot path.
    let vig_x: Vec<f32> = (0..w).map(|x| ((x as f32 / wf - 0.5).powi(2)) * 0.9).collect();
    let sun_dx: Vec<f32> = (0..w).map(|x| ((x as f32 / wf - 0.72) * 1.5).powi(2)).collect();

    for y in 0..h {
        let v = y as f32 / hf;
        let sky = mix_rgb([8, 26, 20], [64, 114, 78], (v * 1.35).clamp(0.0, 1.0));
        let sun_dy = (v - 0.36).powi(2);
        let vig_y = ((v - 0.5).powi(2)) * 0.9;
        for x in 0..w {
            let t = (1.0 - (sun_dx[x as usize] + sun_dy) * 1.4).max(0.0);
            let glow = t * t * t * 0.55;
            let mut c = mix_rgb(sky, [198, 232, 164], glow);
            c = scale_rgb(c, 1.0 - (vig_x[x as usize] + vig_y));
            *img.get_pixel_mut(x, y) = Rgba([c[0], c[1], c[2], 255]);
        }
    }

    // Three mountain layers with soft mist between them.
    for (layer, base_y, amp, color) in [
        (0i32, 0.58f32, 0.075f32, [26, 62, 48u8]),
        (1, 0.66, 0.055, [18, 48, 36]),
        (2, 0.74, 0.04, [12, 34, 26]),
    ] {
        let phase = layer as f32 * 2.1;
        for x in 0..w {
            let u = x as f32 / wf;
            let ridge = base_y
                + (u * 6.5 + phase).sin() * amp
                + (u * 15.0 + phase * 1.7).sin() * amp * 0.32;
            let y0 = (ridge * hf) as u32;
            for y in y0..h {
                let depth = (y as f32 - y0 as f32) / (h - y0).max(1) as f32;
                let c = mix_rgb(color, [8, 24, 18], depth * 0.5);
                *img.get_pixel_mut(x, y) = Rgba([c[0], c[1], c[2], 255]);
            }
        }
    }

    // Mist band over the valley.
    for y in (hf * 0.60) as u32..(hf * 0.80) as u32 {
        let v = (y as f32 / hf - 0.60) / 0.20;
        let strength = (1.0 - (v * 2.0 - 1.0).powi(2)).max(0.0) * 0.22;
        for x in 0..w {
            let px = img.get_pixel_mut(x, y);
            let c = mix_rgb([px[0], px[1], px[2]], [176, 214, 178], strength);
            *px = Rgba([c[0], c[1], c[2], 255]);
        }
    }

    // Deterministic conifer forest in three depth planes.
    let mut seed = 0x5EED_2019u64;
    let mut rand = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((seed >> 33) as f32) / (u32::MAX as f32)
    };
    for (depth, count, base, height_range, color) in [
        (0u32, 38u32, 0.76f32, (0.13f32, 0.22f32), [14, 42, 30u8]),
        (1, 28, 0.85, (0.18, 0.32), [9, 30, 22]),
        (2, 20, 0.98, (0.26, 0.44), [5, 19, 14]),
    ] {
        let _ = depth;
        for _ in 0..count {
            let cx = rand() * wf;
            let top = (base - height_range.0 - rand() * (height_range.1 - height_range.0)) * hf;
            let bottom = (base + 0.08) * hf;
            let half_w = (bottom - top) * (0.18 + rand() * 0.12);
            let sway = (time * (0.35 + rand() * 0.4) + cx * 0.01).sin() * 1.2;
            for y in (top.max(0.0) as u32)..(bottom.min(hf) as u32) {
                let t = (y as f32 - top) / (bottom - top).max(1.0);
                let span = half_w * t.powf(0.85);
                let center = cx + sway * t;
                let x0 = (center - span).max(0.0) as u32;
                let x1 = (center + span).min(wf - 1.0) as u32;
                let shade = 0.75 + 0.35 * t;
                let c = scale_rgb(color, shade);
                for x in x0..=x1 {
                    let edge = 1.0 - ((x as f32 - center) / span.max(1.0)).abs() * 0.25;
                    let cc = scale_rgb(c, edge);
                    *img.get_pixel_mut(x, y) = Rgba([cc[0], cc[1], cc[2], 255]);
                }
            }
            // Trunk for the nearest plane.
            if depth == 2 {
                let tx = cx as i32;
                for y in (bottom * 0.72) as u32..bottom.min(hf) as u32 {
                    for dx in -2..=2 {
                        let x = (tx + dx) as u32;
                        if x < w {
                            *img.get_pixel_mut(x, y) = Rgba([10, 22, 16, 255]);
                        }
                    }
                }
            }
        }
    }

    // Animated fireflies / pollen drifting through the trees.
    for i in 0..48u32 {
        let fx = ((rand() * wf + time * (4.0 + rand() * 8.0)) % wf).round() as u32;
        let fy = ((0.45 + rand() * 0.45) * hf + (time * (2.0 + rand() * 3.0) + i as f32).sin() * 6.0) as u32;
        let pulse = ((time * 1.8 + i as f32 * 0.7).sin() * 0.5 + 0.5).max(0.0);
        if fx < w && fy < h {
            let px = img.get_pixel_mut(fx, fy);
            let c = mix_rgb([px[0], px[1], px[2]], [214, 248, 150], 0.35 + pulse * 0.6);
            *px = Rgba([c[0], c[1], c[2], 255]);
        }
    }
    img
}

fn mix_rgb(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t) as u8,
        (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t) as u8,
        (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t) as u8,
    ]
}

fn scale_rgb(c: [u8; 3], k: f32) -> [u8; 3] {
    [
        (c[0] as f32 * k).clamp(0.0, 255.0) as u8,
        (c[1] as f32 * k).clamp(0.0, 255.0) as u8,
        (c[2] as f32 * k).clamp(0.0, 255.0) as u8,
    ]
}
