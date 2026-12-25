//! Vector icon set and modern pill/card primitives.
//!
//! Every symbol is painted with egui shapes instead of Unicode glyphs: the
//! default proportional font does not contain geometric/miscellaneous symbols,
//! so text-based icons would render as empty boxes.

use eframe::egui::{self, Color32, CornerRadius, Margin, Pos2, Response, Shape, Stroke, StrokeKind, Vec2};

fn tint(c: Color32, alpha: u8) -> Color32 {
    Color32::from_rgba_premultiplied(
        (c.r() as u16 * alpha as u16 / 255) as u8,
        (c.g() as u16 * alpha as u16 / 255) as u8,
        (c.b() as u16 * alpha as u16 / 255) as u8,
        alpha,
    )
}

/// Opaque variant of a colour so controls never let the wallpaper bleed through.
fn solid(c: Color32) -> Color32 {
    Color32::from_rgb(c.r(), c.g(), c.b())
}

fn rect_outline(rect: egui::Rect, radius: CornerRadius, stroke: Stroke) -> Shape {
    Shape::rect_stroke(rect, radius, stroke, StrokeKind::Inside)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Play,
    Stop,
    Pause,
    Resume,
    Add,
    Scan,
    Search,
    Clear,
    Grid,
    List,
    Star,
    Folder,
    FolderOpen,
    Back,
    ArrowLeft,
    ArrowRight,
    ArrowUp,
    ArrowDown,
    Settings,
    Palette,
    Store,
    Import,
    Logs,
    Library,
    Save,
    Info,
    Check,
    Close,
    Chip,
    Display,
    Audio,
    Muted,
    Controller,
    Network,
    Shield,
    Amiibo,
    Mount,
    Unmount,
    Format,
    Restore,
    Download,
    Upload,
    Refresh,
    Expand,
    Contrast,
    Bolt,
    Clock,
    Eye,
    Filter,
    Keyboard,
    Wrench,
    Cloud,
    Game,
    FolderSync,
}

impl Icon {
    /// Paint the symbol inside `rect` with `color`. Coordinates are normalised
    /// to a 16x16 grid and scaled to the requested size.
    pub fn paint(self, ui: &egui::Ui, rect: egui::Rect, color: Color32) {
        let s = rect.width().min(rect.height());
        let o = rect.center() - Vec2::splat(s * 0.5);
        let p = |x: f32, y: f32| Pos2::new(o.x + x * s / 16.0, o.y + y * s / 16.0);
        let stroke = Stroke::new((s * 0.115).max(1.25), color);
        let thin = Stroke::new((s * 0.085).max(1.0), color);
        let dot = |x: f32, y: f32| Shape::circle_filled(p(x, y), (s * 0.075).max(1.0), color);
        let seg = |ax: f32, ay: f32, bx: f32, by: f32| Shape::line_segment([p(ax, ay), p(bx, by)], stroke);
        let poly = |pts: &[(f32, f32)]| {
            Shape::convex_polygon(pts.iter().map(|&(x, y)| p(x, y)).collect(), color, Stroke::NONE)
        };
        let mut shapes = Vec::new();

        match self {
            Self::Play | Self::Resume => shapes.push(poly(&[(4.0, 2.5), (13.5, 8.0), (4.0, 13.5)])),
            Self::Stop => shapes.push(Shape::rect_filled(
                egui::Rect::from_min_max(p(3.5, 3.5), p(12.5, 12.5)),
                CornerRadius::same(((s * 0.12) as u8).max(1)),
                color,
            )),
            Self::Pause => {
                shapes.push(Shape::rect_filled(egui::Rect::from_min_max(p(4.0, 3.0), p(6.8, 13.0)), CornerRadius::ZERO, color));
                shapes.push(Shape::rect_filled(egui::Rect::from_min_max(p(9.2, 3.0), p(12.0, 13.0)), CornerRadius::ZERO, color));
            }
            Self::Add => {
                shapes.push(seg(8.0, 3.0, 8.0, 13.0));
                shapes.push(seg(3.0, 8.0, 13.0, 8.0));
            }
            Self::Scan => {
                for (x, y, dx, dy) in [
                    (2.5, 5.5, 0.0, -3.0), (2.5, 5.5, 3.0, 0.0),
                    (13.5, 5.5, 0.0, -3.0), (13.5, 5.5, -3.0, 0.0),
                    (2.5, 10.5, 0.0, 3.0), (2.5, 10.5, 3.0, 0.0),
                    (13.5, 10.5, 0.0, 3.0), (13.5, 10.5, -3.0, 0.0),
                ] {
                    shapes.push(seg(x, y, x + dx, y + dy));
                }
                shapes.push(seg(5.5, 8.0, 10.5, 8.0));
            }
            Self::Search => {
                shapes.push(Shape::circle_stroke(p(7.0, 7.0), s * 0.27, stroke));
                shapes.push(seg(9.0, 9.0, 13.5, 13.5));
            }
            Self::Clear | Self::Close => {
                shapes.push(seg(4.0, 4.0, 12.0, 12.0));
                shapes.push(seg(12.0, 4.0, 4.0, 12.0));
            }
            Self::Grid => {
                for x in [3.0, 8.5] {
                    for y in [3.0, 8.5] {
                        shapes.push(rect_outline(
                            egui::Rect::from_min_max(p(x, y), p(x + 4.5, y + 4.5)),
                            CornerRadius::same(1), thin,
                        ));
                    }
                }
            }
            Self::List => {
                for (y, len) in [(4.2, 3.0), (8.0, 9.0), (11.8, 9.0)] {
                    shapes.push(dot(3.0, y));
                    shapes.push(seg(5.5, y, 5.5 + len, y));
                }
            }
            Self::Star => {
                let pts = [
                    (8.0, 2.0), (9.8, 6.2), (14.2, 6.4), (10.8, 9.2),
                    (12.0, 13.5), (8.0, 11.0), (4.0, 13.5), (5.2, 9.2),
                    (1.8, 6.4), (6.2, 6.2),
                ];
                shapes.push(Shape::convex_polygon(
                    pts.iter().map(|&(x, y)| p(x, y)).collect(), color, Stroke::NONE,
                ));
            }
            Self::Folder | Self::FolderOpen => {
                shapes.push(Shape::convex_polygon(
                    vec![p(2.0, 4.0), p(6.2, 4.0), p(7.6, 5.8), p(14.0, 5.8), p(14.0, 12.5), p(2.0, 12.5)],
                    color, Stroke::NONE,
                ));
                if self == Self::FolderOpen {
                    shapes.push(seg(2.5, 7.5, 13.5, 7.5));
                }
            }
            Self::Back | Self::ArrowLeft => {
                shapes.push(seg(13.0, 8.0, 3.5, 8.0));
                shapes.push(poly(&[(3.0, 8.0), (7.8, 4.2), (7.8, 11.8)]));
            }
            Self::ArrowRight => {
                shapes.push(seg(3.0, 8.0, 12.5, 8.0));
                shapes.push(poly(&[(13.0, 8.0), (8.2, 4.2), (8.2, 11.8)]));
            }
            Self::ArrowUp => {
                shapes.push(seg(8.0, 13.0, 8.0, 3.5));
                shapes.push(poly(&[(8.0, 3.0), (4.2, 7.8), (11.8, 7.8)]));
            }
            Self::ArrowDown => {
                shapes.push(seg(8.0, 3.0, 8.0, 12.5));
                shapes.push(poly(&[(8.0, 13.0), (4.2, 8.2), (11.8, 8.2)]));
            }
            Self::Settings => {
                shapes.push(Shape::circle_stroke(p(8.0, 8.0), s * 0.18, stroke));
                shapes.push(Shape::circle_stroke(p(8.0, 8.0), s * 0.07, thin));
                for i in 0..8 {
                    let a = i as f32 * std::f32::consts::TAU / 8.0;
                    let (sx, sy) = (a.cos(), a.sin());
                    shapes.push(seg(8.0 + sx * 4.2, 8.0 + sy * 4.2, 8.0 + sx * 6.3, 8.0 + sy * 6.3));
                }
            }
            Self::Palette => {
                shapes.push(Shape::circle_stroke(p(8.0, 8.0), s * 0.36, stroke));
                shapes.push(dot(5.6, 5.6));
                shapes.push(dot(10.4, 5.6));
                shapes.push(dot(5.6, 10.4));
                shapes.push(Shape::rect_filled(egui::Rect::from_min_max(p(9.4, 9.4), p(11.6, 11.6)), CornerRadius::ZERO, color));
            }
            Self::Store => {
                shapes.push(poly(&[(2.5, 6.0), (13.5, 6.0), (12.2, 2.8), (3.8, 2.8)]));
                shapes.push(rect_outline(egui::Rect::from_min_max(p(3.5, 6.0), p(12.5, 13.2)), CornerRadius::same(1), stroke));
                shapes.push(seg(6.2, 6.5, 6.2, 13.0));
                shapes.push(seg(9.8, 6.5, 9.8, 13.0));
            }
            Self::Import => {
                shapes.push(seg(8.0, 2.5, 8.0, 10.0));
                shapes.push(poly(&[(8.0, 12.8), (4.2, 9.0), (11.8, 9.0)]));
                shapes.push(seg(2.5, 13.5, 13.5, 13.5));
            }
            Self::Logs => {
                shapes.push(rect_outline(egui::Rect::from_min_max(p(3.0, 2.2), p(13.0, 13.8)), CornerRadius::same(1), stroke));
                for y in [5.2, 8.0, 10.8] {
                    shapes.push(seg(5.0, y, 11.0, y));
                }
            }
            Self::Library => {
                shapes.push(rect_outline(egui::Rect::from_min_max(p(3.0, 2.5), p(13.0, 13.5)), CornerRadius::same(1), stroke));
                shapes.push(seg(5.5, 2.5, 5.5, 13.5));
                shapes.push(seg(7.2, 6.0, 11.2, 6.0));
                shapes.push(seg(7.2, 8.5, 11.2, 8.5));
            }
            Self::Save | Self::Download => {
                shapes.push(poly(&[(8.0, 13.2), (4.0, 9.2), (12.0, 9.2)]));
                shapes.push(seg(8.0, 2.5, 8.0, 10.5));
                shapes.push(seg(2.5, 13.5, 13.5, 13.5));
            }
            Self::Upload => {
                shapes.push(poly(&[(8.0, 2.8), (4.0, 6.8), (12.0, 6.8)]));
                shapes.push(seg(8.0, 5.5, 8.0, 12.8));
                shapes.push(seg(2.5, 13.5, 13.5, 13.5));
            }
            Self::Info => {
                shapes.push(Shape::circle_stroke(p(8.0, 8.0), s * 0.35, stroke));
                shapes.push(dot(8.0, 5.0));
                shapes.push(seg(8.0, 7.2, 8.0, 11.2));
            }
            Self::Check => {
                shapes.push(seg(3.0, 8.5, 6.5, 12.0));
                shapes.push(seg(6.5, 12.0, 13.0, 4.0));
            }
            Self::Chip => {
                shapes.push(rect_outline(egui::Rect::from_min_max(p(4.0, 4.0), p(12.0, 12.0)), CornerRadius::same(1), stroke));
                shapes.push(rect_outline(egui::Rect::from_min_max(p(6.5, 6.5), p(9.5, 9.5)), CornerRadius::ZERO, thin));
                for v in [6.0, 8.0, 10.0] {
                    shapes.push(seg(v, 1.8, v, 4.0));
                    shapes.push(seg(v, 12.0, v, 14.2));
                    shapes.push(seg(1.8, v, 4.0, v));
                    shapes.push(seg(12.0, v, 14.2, v));
                }
            }
            Self::Display => {
                shapes.push(rect_outline(egui::Rect::from_min_max(p(2.0, 3.0), p(14.0, 11.5)), CornerRadius::same(1), stroke));
                shapes.push(seg(6.0, 13.5, 10.0, 13.5));
                shapes.push(seg(8.0, 11.5, 8.0, 13.5));
            }
            Self::Audio => {
                shapes.push(poly(&[(2.5, 6.2), (5.5, 6.2), (8.5, 3.2), (8.5, 12.8), (5.5, 9.8), (2.5, 9.8)]));
                shapes.push(Shape::line(
                    vec![p(10.8, 5.5), p(12.5, 8.0), p(10.8, 10.5)], stroke,
                ));
                shapes.push(Shape::line(
                    vec![p(12.5, 3.5), p(14.5, 8.0), p(12.5, 12.5)], thin,
                ));
            }
            Self::Muted => {
                shapes.push(poly(&[(2.5, 6.2), (5.5, 6.2), (8.5, 3.2), (8.5, 12.8), (5.5, 9.8), (2.5, 9.8)]));
                shapes.push(Shape::line(vec![p(10.8, 5.8), p(14.2, 10.2)], stroke));
                shapes.push(Shape::line(vec![p(14.2, 5.8), p(10.8, 10.2)], stroke));
            }
            Self::Controller => {
                shapes.push(rect_outline(egui::Rect::from_min_max(p(1.8, 5.0), p(14.2, 11.6)), CornerRadius::same(3), stroke));
                shapes.push(seg(5.0, 7.0, 5.0, 9.6));
                shapes.push(seg(3.7, 8.3, 6.3, 8.3));
                shapes.push(dot(10.5, 7.3));
                shapes.push(dot(12.2, 9.2));
            }
            Self::Network => {
                shapes.push(Shape::circle_stroke(p(8.0, 12.5), s * 0.06, stroke));
                shapes.push(Shape::line(vec![p(5.5, 10.0), p(6.8, 11.4), p(9.2, 11.4), p(10.5, 10.0)], stroke));
                shapes.push(Shape::line(vec![p(3.2, 7.5), p(5.0, 9.0), p(11.0, 9.0), p(12.8, 7.5)], stroke));
                shapes.push(Shape::line(vec![p(1.8, 4.8), p(4.0, 6.6), p(12.0, 6.6), p(14.2, 4.8)], thin));
            }
            Self::Shield => {
                shapes.push(Shape::convex_polygon(
                    vec![p(8.0, 1.8), p(13.5, 4.0), p(12.6, 9.8), p(8.0, 14.2), p(3.4, 9.8), p(2.5, 4.0)],
                    Color32::TRANSPARENT, stroke,
                ));
                shapes.push(seg(5.6, 8.2, 7.4, 10.0));
                shapes.push(seg(7.4, 10.0, 10.8, 6.0));
            }
            Self::Amiibo => {
                shapes.push(rect_outline(egui::Rect::from_min_max(p(3.5, 2.2), p(12.5, 13.8)), CornerRadius::same(2), stroke));
                shapes.push(Shape::circle_stroke(p(8.0, 7.4), s * 0.16, stroke));
                shapes.push(seg(5.6, 11.4, 10.4, 11.4));
            }
            Self::Mount => {
                shapes.push(rect_outline(egui::Rect::from_min_max(p(2.5, 5.5), p(13.5, 12.5)), CornerRadius::same(1), stroke));
                shapes.push(seg(8.0, 2.5, 8.0, 8.5));
                shapes.push(poly(&[(8.0, 10.2), (5.8, 8.0), (10.2, 8.0)]));
            }
            Self::Unmount => {
                shapes.push(rect_outline(egui::Rect::from_min_max(p(2.5, 5.5), p(13.5, 12.5)), CornerRadius::same(1), stroke));
                shapes.push(seg(8.0, 8.5, 8.0, 2.5));
                shapes.push(poly(&[(8.0, 1.8), (5.8, 4.0), (10.2, 4.0)]));
            }
            Self::Format => {
                shapes.push(rect_outline(egui::Rect::from_min_max(p(3.0, 3.0), p(13.0, 13.0)), CornerRadius::same(1), stroke));
                shapes.push(Shape::line(vec![p(5.5, 6.0), p(10.5, 6.0), p(10.5, 10.5), p(5.5, 10.5), p(5.5, 6.0)], thin));
                shapes.push(seg(5.5, 8.2, 10.5, 8.2));
            }
            Self::Restore => {
                shapes.push(Shape::line(vec![p(3.0, 6.0), p(8.0, 2.8), p(13.0, 6.0), p(8.0, 9.2), p(3.0, 6.0)], stroke));
                shapes.push(Shape::line(vec![p(3.0, 10.5), p(8.0, 13.7), p(13.0, 10.5)], thin));
            }
            Self::Refresh => {
                shapes.push(Shape::line(
                    vec![p(13.2, 5.0), p(11.0, 2.8), p(7.0, 2.8), p(3.5, 6.2), p(3.5, 9.8), p(7.0, 13.2), p(11.0, 13.2), p(13.2, 10.8)],
                    stroke,
                ));
                shapes.push(poly(&[(14.0, 3.5), (13.2, 6.5), (11.0, 4.8)]));
            }
            Self::Expand => {
                shapes.push(seg(3.0, 6.0, 3.0, 3.0));
                shapes.push(seg(3.0, 3.0, 6.0, 3.0));
                shapes.push(seg(10.0, 3.0, 13.0, 3.0));
                shapes.push(seg(13.0, 3.0, 13.0, 6.0));
                shapes.push(seg(13.0, 10.0, 13.0, 13.0));
                shapes.push(seg(13.0, 13.0, 10.0, 13.0));
                shapes.push(seg(6.0, 13.0, 3.0, 13.0));
                shapes.push(seg(3.0, 13.0, 3.0, 10.0));
            }
            Self::Contrast => {
                shapes.push(Shape::circle_stroke(p(8.0, 8.0), s * 0.36, stroke));
                shapes.push(Shape::circle_filled(p(8.0, 8.0), s * 0.36 * 0.5, color));
            }
            Self::Bolt => shapes.push(poly(&[(9.5, 1.8), (4.0, 8.8), (7.5, 8.8), (6.2, 14.2), (12.0, 7.0), (8.5, 7.0)])),
            Self::Clock => {
                shapes.push(Shape::circle_stroke(p(8.0, 8.0), s * 0.36, stroke));
                shapes.push(seg(8.0, 8.0, 8.0, 4.8));
                shapes.push(seg(8.0, 8.0, 10.8, 9.6));
            }
            Self::Eye => {
                shapes.push(Shape::line(vec![p(1.6, 8.0), p(5.2, 4.4), p(10.8, 4.4), p(14.4, 8.0), p(10.8, 11.6), p(5.2, 11.6), p(1.6, 8.0)], stroke));
                shapes.push(Shape::circle_stroke(p(8.0, 8.0), s * 0.14, stroke));
            }
            Self::Filter => {
                shapes.push(poly(&[(2.0, 3.0), (14.0, 3.0), (9.6, 8.4), (9.6, 13.4), (6.4, 11.6), (6.4, 8.4)]));
            }
            Self::Keyboard => {
                shapes.push(Shape::rect_stroke(egui::Rect::from_min_max(p(1.6, 4.2), p(14.4, 11.8)), CornerRadius::same(1), stroke, StrokeKind::Inside));
                for x in [4.0, 6.4, 8.8, 11.2] {
                    shapes.push(seg(x, 6.2, x, 7.4));
                }
                for x in [5.2, 7.6, 10.0, 12.4] {
                    shapes.push(seg(x, 8.8, x, 10.0));
                }
                shapes.push(seg(4.4, 10.0, 11.6, 10.0));
            }
            Self::Wrench => {
                shapes.push(Shape::line(vec![p(12.6, 2.4), p(9.6, 4.2), p(9.8, 6.4), p(5.4, 10.8), p(6.8, 12.2), p(11.2, 7.8), p(13.4, 8.0), p(14.0, 5.0)], stroke));
                shapes.push(Shape::circle_stroke(p(4.6, 11.4), s * 0.10, thin));
            }
            Self::Cloud => {
                shapes.push(Shape::line(vec![p(4.0, 12.2), p(2.8, 10.8), p(3.4, 8.2), p(5.6, 7.2), p(6.4, 4.8), p(9.2, 4.0), p(11.8, 5.6), p(13.6, 7.4), p(13.2, 10.6), p(11.6, 12.2), p(4.0, 12.2)], stroke));
            }
            Self::Game => {
                shapes.push(Shape::rect_stroke(egui::Rect::from_min_max(p(2.0, 4.5), p(14.0, 11.5)), CornerRadius::same(3), stroke, StrokeKind::Inside));
                shapes.push(seg(4.2, 8.0, 6.8, 8.0));
                shapes.push(seg(5.5, 6.7, 5.5, 9.3));
                shapes.push(dot(10.8, 7.2));
                shapes.push(dot(12.2, 9.0));
            }
            Self::FolderSync => {
                shapes.push(poly(&[(2.0, 4.0), (6.2, 4.0), (7.6, 5.8), (14.0, 5.8), (14.0, 12.5), (2.0, 12.5)]));
                shapes.push(Shape::line(vec![p(10.2, 8.6), p(11.6, 9.8), p(13.0, 8.6)], thin));
                shapes.push(seg(13.0, 8.6, 13.0, 11.2));
            }
        }
        ui.painter().extend(shapes);
    }
}

/// Draw one vector icon in a square of `size` points.
pub fn icon(ui: &mut egui::Ui, kind: Icon, size: f32, color: Color32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
    kind.paint(ui, rect, color);
    resp
}

/// Modern pill button (32 px high, 17 px corner radius) with a contextual icon.
pub fn icon_button(ui: &mut egui::Ui, kind: Icon, label: &str, accent: Color32) -> Response {
    pill_button(ui, kind, label, accent, 32.0)
}

/// Pill button with explicit height matching the reversed QSS metrics.
pub fn pill_button(ui: &mut egui::Ui, kind: Icon, label: &str, accent: Color32, height: f32) -> Response {
    let font = egui::FontId::proportional(13.0);
    let icon_size = 14.0;
    let text_width = ui.painter().layout_no_wrap(label.to_owned(), font.clone(), Color32::WHITE).rect.width();
    let width = (if label.is_empty() { 0.0 } else { text_width + 8.0 }) + icon_size + 30.0;
    let size = Vec2::new(width.max(height + 12.0), height);
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    let hovered = resp.hovered();
    let pressed = resp.is_pointer_button_down_on();
    let bg = if pressed {
        tint(accent, 220)
    } else if hovered {
        tint(accent, 150)
    } else {
        tint(accent, 68)
    };
    let stroke = if hovered {
        Stroke::new(1.0, tint(accent, 255))
    } else {
        Stroke::new(1.0, tint(accent, 190))
    };
    let corner = CornerRadius::same(17);
    ui.painter().rect_filled(rect, corner, solid(ui.visuals().panel_fill));
    ui.painter().rect(rect, corner, bg, stroke, egui::StrokeKind::Inside);

    let fg = egui::Color32::from_rgb(236, 246, 236);
    let mut cursor = rect.left() + 14.0;
    let cy = rect.center().y;
    kind.paint(
        ui,
        egui::Rect::from_center_size(Pos2::new(cursor + icon_size * 0.5, cy), Vec2::splat(icon_size)),
        accent,
    );
    cursor += icon_size + 8.0;
    if !label.is_empty() {
        ui.painter().text(
            Pos2::new(cursor, cy),
            egui::Align2::LEFT_CENTER,
            label,
            font,
            fg,
        );
    }
    resp.on_hover_text(label)
}

/// Compact icon-only square button for tight toolbars.
pub fn icon_only_button(ui: &mut egui::Ui, kind: Icon, tooltip: &str, accent: Color32, size: f32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::click());
    let r = (size * 0.5).min(17.0) as u8;
    let bg = if resp.is_pointer_button_down_on() {
        tint(accent, 210)
    } else if resp.hovered() {
        tint(accent, 135)
    } else {
        tint(accent, 58)
    };
    let corner = CornerRadius::same(r);
    ui.painter().rect_filled(rect, corner, solid(ui.visuals().panel_fill));
    ui.painter().rect(
        rect,
        corner,
        bg,
        Stroke::new(1.0, tint(accent, 190)),
        egui::StrokeKind::Inside,
    );
    let pad = size * 0.24;
    kind.paint(
        ui,
        egui::Rect::from_min_max(
            Pos2::new(rect.left() + pad, rect.top() + pad),
            Pos2::new(rect.right() - pad, rect.bottom() - pad),
        ),
        accent,
    );
    resp.on_hover_text(tooltip)
}

/// Rounded 18 px card frame matching the reversed QSS `QGroupBox[card="true"]`.
pub fn card_frame(panel_bg: Color32, border: Color32, _alpha: u8) -> egui::Frame {
    egui::Frame::default()
        .fill(solid(panel_bg))
        .stroke(Stroke::new(1.0, tint(border, 235)))
        .corner_radius(CornerRadius::same(18))
        .inner_margin(Margin::symmetric(16, 14))
}

/// Card heading with a vector icon and optional trailing content.
pub fn card_header(ui: &mut egui::Ui, kind: Icon, title: &str, subtitle: &str, accent: Color32, muted: Color32) {
    ui.horizontal(|ui| {
        icon(ui, kind, 17.0, accent);
        ui.add_space(4.0);
        ui.label(egui::RichText::new(title).size(15.0).color(accent).strong());
        if !subtitle.is_empty() {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(egui::RichText::new(subtitle).size(11.5).color(muted));
            });
        }
    });
    ui.add_space(4.0);
    ui.separator();
}

/// Consistent option row: icon, label, widget on the right.
pub fn option_row<R>(ui: &mut egui::Ui, kind: Icon, label: &str, accent: Color32, widget: impl FnOnce(&mut egui::Ui) -> R) -> R {
    ui.horizontal(|ui| {
        icon(ui, kind, 15.0, accent);
        ui.label(egui::RichText::new(label).size(13.0).strong());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| widget(ui))
            .inner
    })
    .inner
}

/// Compact standard button with a leading vector icon.
pub fn button(ui: &mut egui::Ui, kind: Icon, label: impl Into<egui::WidgetText>, accent: Color32) -> Response {
    let text = label.into();
    ui.horizontal(|ui| {
        ui.add_space(1.0);
        icon(ui, kind, 14.0, accent);
        ui.add_space(3.0);
        ui.button(text)
    })
    .inner
}

/// Compact small button with a leading vector icon.
pub fn small_button(ui: &mut egui::Ui, kind: Icon, label: impl Into<egui::WidgetText>, accent: Color32) -> Response {
    let text = label.into();
    ui.horizontal(|ui| {
        icon(ui, kind, 12.0, accent);
        ui.add_space(2.0);
        ui.small_button(text)
    })
    .inner
}

/// Standard checkbox with a leading vector icon.
pub fn checkbox(ui: &mut egui::Ui, kind: Icon, value: &mut bool, label: impl Into<egui::WidgetText>, accent: Color32) -> Response {
    let text = label.into();
    ui.horizontal(|ui| {
        icon(ui, kind, 14.0, if *value { accent } else { tint(accent, 150) });
        ui.add_space(2.0);
        ui.checkbox(value, text)
    })
    .inner
}

/// Selectable row with a leading vector icon that brightens when selected.
pub fn selectable_label(ui: &mut egui::Ui, kind: Icon, selected: bool, label: impl Into<egui::WidgetText>, accent: Color32, glow: Color32) -> Response {
    let text = label.into();
    ui.horizontal(|ui| {
        icon(ui, kind, 14.0, if selected { glow } else { accent });
        ui.add_space(2.0);
        ui.selectable_label(selected, text)
    })
    .inner
}

/// Selectable value row with a leading vector icon.
pub fn selectable_value<Value: PartialEq>(
    ui: &mut egui::Ui,
    kind: Icon,
    current_value: &mut Value,
    selected_value: Value,
    label: impl Into<egui::WidgetText>,
    accent: Color32,
    glow: Color32,
) -> Response {
    let text = label.into();
    let selected = *current_value == selected_value;
    ui.horizontal(|ui| {
        icon(ui, kind, 14.0, if selected { glow } else { accent });
        ui.add_space(2.0);
        ui.selectable_value(current_value, selected_value, text)
    })
    .inner
}

/// Menu bar entry with a leading vector icon and a popup body.
pub fn menu_button<R>(
    ui: &mut egui::Ui,
    kind: Icon,
    label: &str,
    accent: Color32,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> Response {
    let mut response = None;
    ui.horizontal(|ui| {
        icon(ui, kind, 14.0, accent);
        ui.add_space(1.0);
        response = Some(ui.menu_button(label, add_contents).response);
    });
    response.expect("menu_button response")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_catalog_is_non_empty() {
        let all = [
            Icon::Play, Icon::Stop, Icon::Pause, Icon::Resume, Icon::Add, Icon::Scan,
            Icon::Search, Icon::Clear, Icon::Grid, Icon::List, Icon::Star, Icon::Folder,
            Icon::FolderOpen, Icon::Back, Icon::ArrowLeft, Icon::ArrowRight, Icon::ArrowUp,
            Icon::ArrowDown, Icon::Settings, Icon::Palette, Icon::Store, Icon::Import,
            Icon::Logs, Icon::Library, Icon::Save, Icon::Info, Icon::Check, Icon::Close,
            Icon::Chip, Icon::Display, Icon::Audio, Icon::Muted, Icon::Controller, Icon::Network,
            Icon::Shield, Icon::Amiibo, Icon::Mount, Icon::Unmount, Icon::Format,
            Icon::Restore, Icon::Download, Icon::Upload, Icon::Refresh, Icon::Expand,
            Icon::Contrast, Icon::Bolt, Icon::Clock, Icon::Eye, Icon::Filter, Icon::Keyboard,
            Icon::Wrench, Icon::Cloud, Icon::Game, Icon::FolderSync,
        ];
        assert_eq!(all.len(), 54);
    }
}
