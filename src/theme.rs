//! Forest palettes and egui visual application for the Romaslator game menu.

use serde::{Deserialize, Serialize};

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
        visuals.window_fill = self.window_bg.alpha(232);
        visuals.panel_fill = self.panel_bg.alpha(228);
        visuals.faint_bg_color = self.card_bg.alpha(140);
        visuals.extreme_bg_color = self.window_bg.alpha(250);
        visuals.override_text_color = Some(self.text.color());
        visuals.hyperlink_color = self.menu_accent.color();
        visuals.error_fg_color = egui::Color32::from_rgb(246, 118, 118);
        visuals.warn_fg_color = egui::Color32::from_rgb(240, 196, 108);
        visuals.window_stroke = egui::Stroke::new(1.0, self.border.alpha(210));
        visuals.selection = egui::style::Selection {
            bg_fill: self.selected_bg.alpha(235),
            stroke: egui::Stroke::new(1.5, self.menu_accent.color()),
        };

        let corner_radius = egui::CornerRadius::same(6);
        let base = egui::style::WidgetVisuals {
            weak_bg_fill: self.card_bg.alpha(210),
            bg_fill: self.button_bg.alpha(225),
            bg_stroke: egui::Stroke::new(1.0, self.border.alpha(190)),
            fg_stroke: egui::Stroke::new(1.2, self.text.color()),
            corner_radius,
            expansion: 0.0,
        };
        visuals.widgets.inactive = base;
        visuals.widgets.hovered = egui::style::WidgetVisuals {
            bg_fill: self.selected_bg.alpha(220),
            weak_bg_fill: self.selected_bg.alpha(170),
            bg_stroke: egui::Stroke::new(1.0, self.menu_accent.alpha(210)),
            fg_stroke: egui::Stroke::new(1.4, self.glow.color()),
            corner_radius,
            expansion: 1.0,
        };
        visuals.widgets.active = egui::style::WidgetVisuals {
            bg_fill: self.selected_bg.alpha(250),
            weak_bg_fill: self.selected_bg.alpha(210),
            bg_stroke: egui::Stroke::new(1.5, self.glow.color()),
            fg_stroke: egui::Stroke::new(1.5, self.text.color()),
            corner_radius,
            expansion: 0.0,
        };
        visuals.widgets.open = visuals.widgets.active;
        visuals.widgets.noninteractive = egui::style::WidgetVisuals {
            weak_bg_fill: self.panel_bg.alpha(160),
            bg_fill: self.panel_bg.alpha(190),
            bg_stroke: egui::Stroke::new(0.5, self.border.alpha(120)),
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
