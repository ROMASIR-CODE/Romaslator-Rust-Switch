//! Forest and wallpaper-derived palettes plus egui visual application.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Serializable RGB triplet used by every configurable UI colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    pub const fn color(self) -> egui::Color32 {
        egui::Color32::from_rgb(self.0, self.1, self.2)
    }

    pub const fn alpha(self, a: u8) -> egui::Color32 {
        egui::Color32::from_rgba_premultiplied(self.0, self.1, self.2, a)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Palette {
    pub name: String,
    pub window_bg: Rgb,
    pub panel_bg: Rgb,
    pub card_bg: Rgb,
    pub menu_accent: Rgb,
    pub button_bg: Rgb,
    pub selected_bg: Rgb,
    pub text: Rgb,
    pub muted_text: Rgb,
    pub border: Rgb,
    pub glow: Rgb,
}

impl Palette {
    pub fn presets() -> Vec<Palette> {
        vec![
            Palette {
                name: "Pino Mate".into(),
                window_bg: Rgb(21, 47, 32),
                panel_bg: Rgb(27, 56, 39),
                card_bg: Rgb(34, 66, 46),
                menu_accent: Rgb(124, 186, 138),
                button_bg: Rgb(43, 86, 58),
                selected_bg: Rgb(60, 116, 78),
                text: Rgb(230, 244, 232),
                muted_text: Rgb(156, 190, 164),
                border: Rgb(72, 118, 84),
                glow: Rgb(152, 212, 162),
            },
            Palette {
                name: "Bosque Profundo".into(),
                window_bg: Rgb(10, 24, 18),
                panel_bg: Rgb(16, 36, 27),
                card_bg: Rgb(22, 48, 35),
                menu_accent: Rgb(94, 196, 120),
                button_bg: Rgb(32, 74, 50),
                selected_bg: Rgb(46, 108, 68),
                text: Rgb(226, 244, 228),
                muted_text: Rgb(143, 181, 154),
                border: Rgb(56, 112, 74),
                glow: Rgb(128, 224, 150),
            },
            Palette {
                name: "Musgo y Roble".into(),
                window_bg: Rgb(20, 26, 16),
                panel_bg: Rgb(31, 40, 24),
                card_bg: Rgb(43, 55, 32),
                menu_accent: Rgb(176, 202, 98),
                button_bg: Rgb(66, 84, 44),
                selected_bg: Rgb(94, 116, 56),
                text: Rgb(240, 242, 216),
                muted_text: Rgb(174, 186, 143),
                border: Rgb(104, 126, 66),
                glow: Rgb(206, 228, 128),
            },
            Palette {
                name: "Claro del Bosque".into(),
                window_bg: Rgb(32, 52, 38),
                panel_bg: Rgb(44, 70, 50),
                card_bg: Rgb(58, 90, 63),
                menu_accent: Rgb(150, 232, 164),
                button_bg: Rgb(70, 116, 78),
                selected_bg: Rgb(92, 150, 99),
                text: Rgb(244, 252, 240),
                muted_text: Rgb(186, 216, 188),
                border: Rgb(106, 160, 112),
                glow: Rgb(184, 250, 196),
            },
            Palette {
                name: "Noche de Pinares".into(),
                window_bg: Rgb(7, 17, 20),
                panel_bg: Rgb(12, 28, 30),
                card_bg: Rgb(18, 39, 39),
                menu_accent: Rgb(82, 186, 148),
                button_bg: Rgb(26, 66, 58),
                selected_bg: Rgb(38, 92, 76),
                text: Rgb(220, 244, 236),
                muted_text: Rgb(126, 174, 158),
                border: Rgb(48, 104, 88),
                glow: Rgb(114, 224, 176),
            },
            Palette {
                name: "Helecho".into(),
                window_bg: Rgb(14, 30, 22),
                panel_bg: Rgb(22, 44, 32),
                card_bg: Rgb(30, 58, 42),
                menu_accent: Rgb(112, 214, 132),
                button_bg: Rgb(42, 94, 60),
                selected_bg: Rgb(56, 124, 76),
                text: Rgb(232, 248, 232),
                muted_text: Rgb(148, 194, 158),
                border: Rgb(66, 134, 84),
                glow: Rgb(148, 240, 166),
            },
            Palette {
                name: "Corteza de Cedro".into(),
                window_bg: Rgb(28, 21, 16),
                panel_bg: Rgb(42, 31, 23),
                card_bg: Rgb(56, 42, 31),
                menu_accent: Rgb(196, 152, 94),
                button_bg: Rgb(82, 60, 42),
                selected_bg: Rgb(116, 84, 55),
                text: Rgb(246, 236, 220),
                muted_text: Rgb(190, 166, 138),
                border: Rgb(126, 94, 64),
                glow: Rgb(226, 182, 118),
            },
            Palette {
                name: "Bruma del Amanecer".into(),
                window_bg: Rgb(22, 38, 42),
                panel_bg: Rgb(32, 54, 58),
                card_bg: Rgb(44, 72, 74),
                menu_accent: Rgb(138, 206, 192),
                button_bg: Rgb(56, 96, 94),
                selected_bg: Rgb(76, 130, 122),
                text: Rgb(234, 248, 244),
                muted_text: Rgb(164, 202, 194),
                border: Rgb(94, 148, 140),
                glow: Rgb(168, 232, 216),
            },
            Palette {
                name: "Carbón y Helecho".into(),
                window_bg: Rgb(9, 10, 10),
                panel_bg: Rgb(16, 20, 18),
                card_bg: Rgb(24, 32, 27),
                menu_accent: Rgb(116, 198, 132),
                button_bg: Rgb(32, 56, 40),
                selected_bg: Rgb(48, 88, 58),
                text: Rgb(232, 242, 232),
                muted_text: Rgb(140, 168, 146),
                border: Rgb(56, 96, 66),
                glow: Rgb(148, 226, 160),
            },
        ]
    }

    pub fn default_pine() -> Self {
        Self::presets().remove(0)
    }

    pub fn default_forest() -> Self {
        Self::default_pine()
    }

    /// Curated wallpapers with palettes sampled from their dominant colours.
    pub fn pokemon_presets() -> Vec<WallpaperPreset> {
        vec![
            WallpaperPreset {
                name: "Breloom · Espora",
                file: "breloom_espora.jpg",
                palette: Palette {
                    name: "Breloom · Espora".into(),
                    window_bg: Rgb(24, 32, 20),
                    panel_bg: Rgb(33, 44, 27),
                    card_bg: Rgb(44, 58, 35),
                    menu_accent: Rgb(154, 196, 116),
                    button_bg: Rgb(64, 88, 48),
                    selected_bg: Rgb(92, 124, 68),
                    text: Rgb(242, 240, 216),
                    muted_text: Rgb(170, 184, 148),
                    border: Rgb(98, 128, 76),
                    glow: Rgb(196, 232, 148),
                },
            },
            WallpaperPreset {
                name: "Breloom · Bosque",
                file: "breloom_bosque.jpg",
                palette: Palette {
                    name: "Breloom · Bosque".into(),
                    window_bg: Rgb(11, 16, 10),
                    panel_bg: Rgb(18, 28, 14),
                    card_bg: Rgb(26, 42, 20),
                    menu_accent: Rgb(104, 182, 74),
                    button_bg: Rgb(38, 84, 34),
                    selected_bg: Rgb(56, 120, 48),
                    text: Rgb(228, 238, 204),
                    muted_text: Rgb(140, 174, 124),
                    border: Rgb(64, 122, 60),
                    glow: Rgb(142, 224, 102),
                },
            },
            WallpaperPreset {
                name: "Gliscor · Nocturno",
                file: "gliscor_nocturno.jpg",
                palette: Palette {
                    name: "Gliscor · Nocturno".into(),
                    window_bg: Rgb(16, 12, 20),
                    panel_bg: Rgb(27, 20, 34),
                    card_bg: Rgb(39, 29, 48),
                    menu_accent: Rgb(229, 92, 80),
                    button_bg: Rgb(66, 44, 86),
                    selected_bg: Rgb(96, 62, 122),
                    text: Rgb(238, 230, 246),
                    muted_text: Rgb(168, 150, 188),
                    border: Rgb(106, 82, 132),
                    glow: Rgb(206, 182, 240),
                },
            },
            WallpaperPreset {
                name: "Gliscor · Luna",
                file: "gliscor_luna.jpg",
                palette: Palette {
                    name: "Gliscor · Luna".into(),
                    window_bg: Rgb(6, 20, 28),
                    panel_bg: Rgb(10, 34, 46),
                    card_bg: Rgb(16, 50, 64),
                    menu_accent: Rgb(84, 196, 214),
                    button_bg: Rgb(24, 78, 96),
                    selected_bg: Rgb(34, 110, 130),
                    text: Rgb(222, 244, 248),
                    muted_text: Rgb(130, 184, 196),
                    border: Rgb(48, 122, 142),
                    glow: Rgb(126, 226, 238),
                },
            },
            WallpaperPreset {
                name: "Blastoise · Cascada",
                file: "blastoise_cascada.jpg",
                palette: Palette {
                    name: "Blastoise · Cascada".into(),
                    window_bg: Rgb(14, 28, 48),
                    panel_bg: Rgb(22, 42, 68),
                    card_bg: Rgb(32, 58, 90),
                    menu_accent: Rgb(116, 176, 232),
                    button_bg: Rgb(42, 82, 126),
                    selected_bg: Rgb(60, 112, 166),
                    text: Rgb(236, 244, 252),
                    muted_text: Rgb(156, 190, 222),
                    border: Rgb(76, 126, 178),
                    glow: Rgb(150, 206, 250),
                },
            },
            WallpaperPreset {
                name: "Blastoise · Esmeralda",
                file: "blastoise_esmeralda.jpg",
                palette: Palette {
                    name: "Blastoise · Esmeralda".into(),
                    window_bg: Rgb(15, 24, 14),
                    panel_bg: Rgb(24, 38, 22),
                    card_bg: Rgb(34, 54, 31),
                    menu_accent: Rgb(146, 198, 112),
                    button_bg: Rgb(52, 86, 44),
                    selected_bg: Rgb(74, 122, 60),
                    text: Rgb(232, 244, 222),
                    muted_text: Rgb(152, 184, 140),
                    border: Rgb(86, 130, 74),
                    glow: Rgb(182, 230, 144),
                },
            },
            WallpaperPreset {
                name: "Blastoise · Azul",
                file: "blastoise_azul.webp",
                palette: Palette {
                    name: "Blastoise · Azul".into(),
                    window_bg: Rgb(7, 24, 40),
                    panel_bg: Rgb(12, 40, 64),
                    card_bg: Rgb(20, 58, 88),
                    menu_accent: Rgb(84, 186, 226),
                    button_bg: Rgb(24, 92, 136),
                    selected_bg: Rgb(36, 128, 180),
                    text: Rgb(226, 244, 252),
                    muted_text: Rgb(134, 186, 212),
                    border: Rgb(48, 124, 166),
                    glow: Rgb(128, 216, 246),
                },
            },
        ]
    }

    /// Derive a legible dark palette directly from any image's dominant hues.
    /// Mid-tone saturated pixels vote by hue; dark backgrounds stay muted so
    /// foreground text keeps high contrast regardless of the source artwork.
    pub fn from_image(path: &Path) -> Option<Palette> {
        let img = image::open(path).ok()?;
        let small = image::imageops::resize(&img.to_rgba8(), 96, 54, image::imageops::FilterType::Triangle);
        let mut buckets = [0.0f32; 24];
        let mut fallback = [0.0f32; 24];
        for px in small.as_raw().chunks_exact(4) {
            let (r, g, b) = (px[0] as f32 / 255.0, px[1] as f32 / 255.0, px[2] as f32 / 255.0);
            let max = r.max(g).max(b);
            let min = r.min(g).min(b);
            let delta = max - min;
            let sat = if max > 0.0 { delta / max } else { 0.0 };
            let hue = if delta < 0.001 {
                0.0
            } else if max == r {
                ((g - b) / delta).rem_euclid(6.0) / 6.0
            } else if max == g {
                ((b - r) / delta + 2.0) / 6.0
            } else {
                ((r - g) / delta + 4.0) / 6.0
            };
            let idx = ((hue * 24.0) as usize).min(23);
            fallback[idx] += 1.0;
            if sat > 0.16 && max > 0.12 && max < 0.97 {
                buckets[idx] += 0.4 + sat;
            }
        }
        let pick = |weights: &[f32; 24]| -> usize {
            (0..24).max_by(|&a, &b| weights[a].total_cmp(&weights[b])).unwrap_or(0)
        };
        let mut main = pick(&buckets);
        if buckets[main] <= 0.0 {
            main = pick(&fallback);
        }
        let h = (main as f32 + 0.5) / 24.0;
        // Prefer a distinct secondary hue for accents when the artwork has one.
        let mut second = None;
        let mut best = 0.0f32;
        for i in 0..24 {
            let dist = ((i as i32 - main as i32).abs().min(24 - (i as i32 - main as i32).abs())) as f32 / 24.0;
            if dist >= 0.13 && buckets[i] > best {
                best = buckets[i];
                second = Some(i);
            }
        }
        let accent_h = second
            .filter(|_| buckets[main] > 0.0 && best >= buckets[main] * 0.35)
            .map(|i| (i as f32 + 0.5) / 24.0)
            .unwrap_or(h);
        let name = path.file_stem().and_then(|s| s.to_str()).unwrap_or("Fondo");
        Some(Palette {
            name: format!("Derivado · {name}"),
            window_bg: hsl_rgb(h, 0.30, 0.08),
            panel_bg: hsl_rgb(h, 0.32, 0.12),
            card_bg: hsl_rgb(h, 0.32, 0.17),
            menu_accent: hsl_rgb(accent_h, 0.58, 0.64),
            button_bg: hsl_rgb(h, 0.40, 0.25),
            selected_bg: hsl_rgb(h, 0.45, 0.34),
            text: hsl_rgb(h, 0.16, 0.94),
            muted_text: hsl_rgb(h, 0.22, 0.70),
            border: hsl_rgb(h, 0.35, 0.32),
            glow: hsl_rgb(accent_h, 0.72, 0.76),
        })
    }

    /// Linear blend for smooth palette transitions between themes.
    pub fn lerp(&self, other: &Palette, t: f32) -> Palette {
        let t = t.clamp(0.0, 1.0);
        let mix = |a: Rgb, b: Rgb| Rgb(
            (a.0 as f32 + (b.0 as f32 - a.0 as f32) * t).round() as u8,
            (a.1 as f32 + (b.1 as f32 - a.1 as f32) * t).round() as u8,
            (a.2 as f32 + (b.2 as f32 - a.2 as f32) * t).round() as u8,
        );
        Palette {
            name: if t >= 0.5 { other.name.clone() } else { self.name.clone() },
            window_bg: mix(self.window_bg, other.window_bg),
            panel_bg: mix(self.panel_bg, other.panel_bg),
            card_bg: mix(self.card_bg, other.card_bg),
            menu_accent: mix(self.menu_accent, other.menu_accent),
            button_bg: mix(self.button_bg, other.button_bg),
            selected_bg: mix(self.selected_bg, other.selected_bg),
            text: mix(self.text, other.text),
            muted_text: mix(self.muted_text, other.muted_text),
            border: mix(self.border, other.border),
            glow: mix(self.glow, other.glow),
        }
    }

    pub fn join(&self, other: &Palette) -> Palette {
        Palette {
            name: other.name.clone(),
            window_bg: other.window_bg,
            panel_bg: other.panel_bg,
            card_bg: other.card_bg,
            menu_accent: other.menu_accent,
            button_bg: other.button_bg,
            selected_bg: other.selected_bg,
            text: other.text,
            muted_text: other.muted_text,
            border: other.border,
            glow: other.glow,
        }
    }

    pub fn apply(&self, ctx: &egui::Context) {
        let mut visuals = egui::Visuals::dark();
        visuals.dark_mode = true;
        visuals.window_fill = self.window_bg.alpha(250);
        visuals.panel_fill = self.panel_bg.alpha(248);
        visuals.faint_bg_color = self.card_bg.alpha(225);
        visuals.extreme_bg_color = self.window_bg.color();
        visuals.override_text_color = Some(self.text.color());
        visuals.hyperlink_color = self.menu_accent.color();
        visuals.error_fg_color = egui::Color32::from_rgb(246, 118, 118);
        visuals.warn_fg_color = egui::Color32::from_rgb(240, 196, 108);
        visuals.window_stroke = egui::Stroke::new(1.0, self.border.alpha(235));
        visuals.selection = egui::style::Selection {
            bg_fill: self.selected_bg.color(),
            stroke: egui::Stroke::new(1.5, self.menu_accent.color()),
        };

        let corner_radius = egui::CornerRadius::same(8);
        let base = egui::style::WidgetVisuals {
            weak_bg_fill: self.card_bg.alpha(245),
            bg_fill: self.button_bg.alpha(248),
            bg_stroke: egui::Stroke::new(1.0, self.border.alpha(235)),
            fg_stroke: egui::Stroke::new(1.2, self.text.color()),
            corner_radius,
            expansion: 0.0,
        };
        visuals.widgets.inactive = base;
        visuals.widgets.hovered = egui::style::WidgetVisuals {
            bg_fill: self.selected_bg.alpha(250),
            weak_bg_fill: self.selected_bg.alpha(235),
            bg_stroke: egui::Stroke::new(1.0, self.menu_accent.alpha(235)),
            fg_stroke: egui::Stroke::new(1.4, self.glow.color()),
            corner_radius,
            expansion: 1.0,
        };
        visuals.widgets.active = egui::style::WidgetVisuals {
            bg_fill: self.selected_bg.color(),
            weak_bg_fill: self.selected_bg.alpha(245),
            bg_stroke: egui::Stroke::new(1.5, self.glow.color()),
            fg_stroke: egui::Stroke::new(1.5, self.text.color()),
            corner_radius,
            expansion: 0.0,
        };
        visuals.widgets.open = visuals.widgets.active;
        visuals.widgets.noninteractive = egui::style::WidgetVisuals {
            weak_bg_fill: self.panel_bg.alpha(240),
            bg_fill: self.panel_bg.alpha(248),
            bg_stroke: egui::Stroke::new(0.5, self.border.alpha(210)),
            fg_stroke: egui::Stroke::new(1.0, self.muted_text.color()),
            corner_radius,
            expansion: 0.0,
        };

        let mut style = (*ctx.style_of(egui::Theme::Dark)).clone();
        style.visuals = visuals;
        style.spacing.item_spacing = egui::vec2(5.0, 3.0);
        style.spacing.button_padding = egui::vec2(5.0, 2.0);
        style.spacing.menu_margin = egui::Margin::same(5);
        style.spacing.window_margin = egui::Margin::same(8);
        style.spacing.interact_size = egui::vec2(36.0, 20.0);
        ctx.set_style_of(egui::Theme::Dark, style);
    }
}

/// A wallpaper file paired with a palette sampled from its own colours.
#[derive(Debug, Clone)]
pub struct WallpaperPreset {
    pub name: &'static str,
    pub file: &'static str,
    pub palette: Palette,
}

impl WallpaperPreset {
    pub fn path(&self) -> PathBuf {
        pokemon_asset_path(self.file)
    }
}

/// A selectable wallpaper: either bundled or imported by the user at runtime.
#[derive(Debug, Clone)]
pub struct WallpaperChoice {
    pub name: String,
    pub path: PathBuf,
    pub palette: Palette,
    pub builtin: bool,
}

impl WallpaperChoice {
    /// Directory holding wallpapers imported from inside the application.
    pub fn user_dir() -> PathBuf {
        crate::config::config_dir().join("wallpapers")
    }

    pub fn builtins() -> Vec<Self> {
        Palette::pokemon_presets()
            .into_iter()
            .map(|p| Self {
                name: p.name.to_owned(),
                path: p.path(),
                palette: p.palette,
                builtin: true,
            })
            .collect()
    }

    /// Read imported wallpapers from disk and derive each one's palette once.
    pub fn load_user() -> Vec<Self> {
        let dir = Self::user_dir();
        let Ok(entries) = std::fs::read_dir(&dir) else {
            return Vec::new();
        };
        let mut files: Vec<PathBuf> = entries
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| {
                p.is_file()
                    && matches!(
                        p.extension().and_then(|s| s.to_str()).map(|s| s.to_ascii_lowercase()).as_deref(),
                        Some("png" | "jpg" | "jpeg" | "webp" | "bmp" | "gif")
                    )
            })
            .collect();
        files.sort();
        files
            .into_iter()
            .map(|path| {
                let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("Fondo");
                let name = stem.replace('_', " ");
                let mut palette = Palette::from_image(&path).unwrap_or_else(Palette::default_pine);
                palette.name = name.clone();
                Self { name, path, palette, builtin: false }
            })
            .collect()
    }

    pub fn all(user: &[Self]) -> Vec<Self> {
        let mut all = Self::builtins();
        all.extend(user.iter().cloned());
        all
    }
}

/// Resolve a bundled wallpaper next to the executable first, then in the
/// development tree, so both deployed and repo builds find the same assets.
pub fn pokemon_asset_path(file: &str) -> PathBuf {
    let local = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("assets").join("pokemon").join(file)))
        .filter(|p| p.is_file());
    local.unwrap_or_else(|| {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("assets").join("pokemon").join(file)
    })
}

fn hsl_rgb(h: f32, s: f32, l: f32) -> Rgb {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h * 6.0) % 2.0 - 1.0).abs());
    let m = l - c * 0.5;
    let (r, g, b) = match (h * 6.0) as u32 % 6 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    Rgb(
        ((r + m) * 255.0).clamp(0.0, 255.0).round() as u8,
        ((g + m) * 255.0).clamp(0.0, 255.0).round() as u8,
        ((b + m) * 255.0).clamp(0.0, 255.0).round() as u8,
    )
}

/// RGB editor for one configurable colour slot.
pub fn rgb_field(ui: &mut egui::Ui, label: &str, value: &mut Rgb) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(label);
        let mut rgb = [value.0, value.1, value.2];
        if ui.color_edit_button_srgb(&mut rgb).changed() {
            *value = Rgb(rgb[0], rgb[1], rgb[2]);
            changed = true;
        }
        ui.label(format!("#{:02X}{:02X}{:02X}", value.0, value.1, value.2));
    });
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wallpaper_choices_combine_builtins_and_user_entries() {
        let builtins = WallpaperChoice::builtins();
        assert!(builtins.len() >= 7);
        assert!(builtins.iter().all(|c| c.builtin && c.palette.name == c.name));
        let user = vec![WallpaperChoice {
            name: "Mi fondo".into(),
            path: PathBuf::from("mi_fondo.png"),
            palette: Palette::default_pine(),
            builtin: false,
        }];
        let all = WallpaperChoice::all(&user);
        assert_eq!(all.len(), builtins.len() + 1);
        assert_eq!(all.last().unwrap().name, "Mi fondo");
        assert!(!all.last().unwrap().builtin);
    }

    #[test]
    fn pokemon_presets_resolve_to_real_files() {
        let presets = Palette::pokemon_presets();
        assert!(presets.len() >= 3);
        for preset in presets {
            assert!(preset.path().is_file(), "missing {}", preset.file);
            assert!(!preset.palette.name.is_empty());
        }
    }

    #[test]
    fn palette_derives_from_wallpaper_pixels() {
        let path = pokemon_asset_path("blastoise_cascada.jpg");
        let derived = Palette::from_image(&path).expect("valid jpg");
        assert!(derived.name.contains("blastoise_cascada"));
        // Blue-dominant artwork must yield a cool blue accent, not a green one.
        assert!(derived.menu_accent.2 > derived.menu_accent.0);
        assert!(derived.text.0 > 200);
        assert!(derived.window_bg.0 < 80);
    }

    #[test]
    fn palette_lerp_reaches_target() {
        let a = Palette::default_pine();
        let b = Palette::pokemon_presets().remove(0).palette;
        let mid = a.lerp(&b, 0.5);
        assert_ne!(mid, a);
        assert_ne!(mid, b);
        assert_eq!(a.lerp(&b, 1.0), b);
        assert_eq!(a.lerp(&b, 0.0), a);
    }
}
