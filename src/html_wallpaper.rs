//! HTML/CSS wallpaper renderer.
//!
//! Parses a bounded, useful subset of HTML wallpapers into an RGBA texture:
//! CSS custom properties, `background-color`, `linear-gradient`,
//! `radial-gradient`, `background-image: url(...)`, `<img src>`, and basic
//! `<svg>` `<rect>`/`<circle>`/`<ellipse>` shapes with solid fills.
//! External URLs are ignored; only files next to the HTML file are loaded.

use image::{imageops::{resize, FilterType}, Rgba, RgbaImage};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

const MAX_DIM: u32 = 2048;

#[derive(Debug, Clone)]
struct Stop {
    pos: f32,
    color: Rgba<u8>,
}

#[derive(Debug, Clone)]
enum Layer {
    Solid(Rgba<u8>),
    Linear { angle_deg: f32, stops: Vec<Stop> },
    Radial { cx: f32, cy: f32, radius: f32, stops: Vec<Stop> },
    Image(PathBuf),
}

#[derive(Debug, Clone)]
struct SvgShape {
    kind: SvgKind,
    color: Rgba<u8>,
}

#[derive(Debug, Clone)]
enum SvgKind {
    Rect(f32, f32, f32, f32),
    Circle(f32, f32, f32),
    Ellipse(f32, f32, f32, f32),
}

pub fn render_html_wallpaper(
    html_path: &Path,
    width: u32,
    height: u32,
) -> Result<RgbaImage, String> {
    let w = width.clamp(64, MAX_DIM);
    let h = height.clamp(64, MAX_DIM);
    let text = std::fs::read_to_string(html_path)
        .map_err(|e| format!("No se pudo leer HTML: {e}"))?;
    let lower = text.to_lowercase();
    let base = html_path.parent().unwrap_or_else(|| Path::new("."));
    let vars = parse_css_vars(&lower);
    let css = collect_css(&lower);
    let mut layers = Vec::new();

    if let Some(color) = find_decl(&css, "background-color").and_then(|v| parse_color(v, &vars)) {
        layers.push(Layer::Solid(color));
    }
    if let Some(value) = find_decl(&css, "background") {
        layers.extend(parse_background_value(&value, &vars, base));
    }
    if let Some(value) = find_decl(&css, "background-image") {
        layers.extend(parse_background_value(&value, &vars, base));
    }
    for src in parse_img_srcs(&lower) {
        let p = resolve_local(base, &src);
        if p.is_file() {
            layers.push(Layer::Image(p));
        }
    }
    if layers.is_empty() {
        layers.push(Layer::Solid(Rgba([12, 30, 20, 255])));
    }

    let mut out = RgbaImage::new(w, h);
    for (x, y, px) in out.enumerate_pixels_mut() {
        let u = x_norm(w, x);
        let v = y_norm(h, y);
        let mut acc = Rgba([0, 0, 0, 0]);
        for layer in &layers {
            let c = match layer {
                Layer::Solid(c) => *c,
                Layer::Linear { angle_deg, stops } => {
                    let rad = angle_deg.to_radians();
                    let t = ((u - 0.5) * rad.sin() + (v - 0.5) * -rad.cos() + 0.5).clamp(0.0, 1.0);
                    sample_stops(stops, t)
                }
                Layer::Radial { cx, cy, radius, stops } => {
                    let dx = (u - cx) * (w as f32 / h as f32).max(1.0);
                    let dy = v - cy;
                    let d = (dx * dx + dy * dy).sqrt() / radius.max(0.01);
                    sample_stops(stops, d.clamp(0.0, 1.0))
                }
                Layer::Image(_) => continue,
            };
            acc = alpha_over(acc, c);
        }
        *px = acc;
    }

    // Background images paint over gradients, letterboxed with cover fit.
    for layer in &layers {
        if let Layer::Image(path) = layer {
            if let Ok(img) = image::open(path) {
                let img = img.to_rgba8();
                let (iw, ih) = img.dimensions();
                let scale = (w as f32 / iw as f32).max(h as f32 / ih as f32);
                let nw = ((iw as f32 * scale).round() as u32).max(1);
                let nh = ((ih as f32 * scale).round() as u32).max(1);
                let resized = resize(&img, nw, nh, FilterType::Lanczos3);
                let ox = (w as i64 - nw as i64) / 2;
                let oy = (h as i64 - nh as i64) / 2;
                for (sx, sy, pixel) in resized.enumerate_pixels() {
                    let dx = ox + sx as i64;
                    let dy = oy + sy as i64;
                    if dx >= 0 && dy >= 0 && (dx as u32) < w && (dy as u32) < h {
                        let dst = out.get_pixel_mut(dx as u32, dy as u32);
                        *dst = alpha_over(*dst, *pixel);
                    }
                }
            }
        }
    }

    // Optional simple SVG overlay shapes.
    for shape in parse_svg_shapes(&text, &vars) {
        paint_svg_shape(&mut out, &shape);
    }
    Ok(out)
}

fn x_norm(w: u32, x: u32) -> f32 {
    x as f32 / w.saturating_sub(1).max(1) as f32
}
fn y_norm(h: u32, y: u32) -> f32 {
    y as f32 / h.saturating_sub(1).max(1) as f32
}

fn alpha_over(bg: Rgba<u8>, fg: Rgba<u8>) -> Rgba<u8> {
    let a = fg[3] as f32 / 255.0;
    if a >= 0.999 {
        return fg;
    }
    let inv = 1.0 - a;
    let mix = |b: u8, f: u8| (b as f32 * inv + f as f32 * a).round().clamp(0.0, 255.0) as u8;
    Rgba([
        mix(bg[0], fg[0]),
        mix(bg[1], fg[1]),
        mix(bg[2], fg[2]),
        (fg[3] as f32 + bg[3] as f32 * inv).clamp(0.0, 255.0) as u8,
    ])
}

fn sample_stops(stops: &[Stop], t: f32) -> Rgba<u8> {
    if stops.is_empty() {
        return Rgba([12, 30, 20, 255]);
    }
    if stops.len() == 1 {
        return stops[0].color;
    }
    for pair in stops.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        if t >= a.pos && t <= b.pos {
            let span = (b.pos - a.pos).max(0.0001);
            let k = ((t - a.pos) / span).clamp(0.0, 1.0);
            let lerp = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * k).round() as u8;
            return Rgba([
                lerp(a.color[0], b.color[0]),
                lerp(a.color[1], b.color[1]),
                lerp(a.color[2], b.color[2]),
                lerp(a.color[3], b.color[3]),
            ]);
        }
    }
    if t < stops[0].pos {
        stops[0].color
    } else {
        stops[stops.len() - 1].color
    }
}

fn collect_css(html_lower: &str) -> String {
    let mut css = String::new();
    for part in html_lower.split("<style") {
        if let Some(end) = part.find('>') {
            let body = &part[end + 1..];
            if let Some(close) = body.find("</style") {
                css.push_str(&body[..close]);
                css.push('\n');
            }
        }
    }
    if let Some(pos) = html_lower.find("<body") {
        let tail = &html_lower[pos..];
        if let Some(end) = tail.find('>') {
            css.push_str(&tail[..end]);
        }
    }
    css
}

fn parse_css_vars(css: &str) -> HashMap<String, String> {
    let mut vars = HashMap::new();
    let mut rest = css;
    while let Some(idx) = rest.find("--") {
        rest = &rest[idx + 2..];
        let name_end = rest.find(':').unwrap_or(0);
        let name = rest[..name_end].trim().to_owned();
        let after = &rest[name_end + 1..];
        let val_end = after.find(';').unwrap_or(after.len().min(120));
        let value = after[..val_end].trim().to_owned();
        if !name.is_empty() && !name.contains(' ') && !value.is_empty() {
            vars.insert(name, value);
        }
        rest = &after[val_end.min(after.len())..];
    }
    vars
}

fn find_decl<'a>(css: &'a str, property: &str) -> Option<&'a str> {
    let needle = format!("{property}:");
    let mut rest = css;
    while let Some(idx) = rest.find(&needle) {
        let after = &rest[idx + needle.len()..];
        let end = after.find(';').unwrap_or(after.len().min(260));
        let value = after[..end].trim();
        if !value.is_empty() {
            return Some(value);
        }
        rest = after;
    }
    None
}

fn resolve_var<'a>(value: &'a str, vars: &'a HashMap<String, String>) -> String {
    let mut out = value.to_owned();
    for (k, v) in vars {
        out = out.replace(&format!("var(--{k})"), v);
    }
    out
}

fn parse_color(input: &str, vars: &HashMap<String, String>) -> Option<Rgba<u8>> {
    let s = resolve_var(input.trim(), vars);
    let s = s.trim();
    if let Some(hex) = s.strip_prefix('#') {
        let hex: String = hex.chars().filter(|c| c.is_ascii_hexdigit()).take(8).collect();
        return match hex.len() {
            3 | 4 => {
                let expand = |i: usize| u8::from_str_radix(&format!("{}{}", &hex[i..i+1], &hex[i..i+1]), 16).ok();
                Some(Rgba([
                    expand(0)?, expand(1)?, expand(2)?,
                    if hex.len() == 4 { expand(3)? } else { 255 },
                ]))
            }
            6 | 8 => {
                let byte = |i: usize| u8::from_str_radix(&hex[i..i+2], 16).ok();
                Some(Rgba([
                    byte(0)?, byte(2)?, byte(4)?,
                    if hex.len() == 8 { byte(6)? } else { 255 },
                ]))
            }
            _ => None,
        };
    }
    if let Some(inner) = s.strip_prefix("rgb(").and_then(|x| x.strip_suffix(')')) {
        let nums: Vec<f32> = inner
            .split(|c: char| c == ',' || c == ' ')
            .filter(|p| !p.is_empty())
            .filter_map(|p| p.parse::<f32>().ok())
            .collect();
        if nums.len() >= 3 {
            return Some(Rgba([
                nums[0].clamp(0.0, 255.0) as u8,
                nums[1].clamp(0.0, 255.0) as u8,
                nums[2].clamp(0.0, 255.0) as u8,
                if nums.len() >= 4 { nums[3].clamp(0.0, 1.0) * 255.0 } else { 255.0 } as u8,
            ]));
        }
    }
    let named: &[(&str, Rgba<u8>)] = &[
        ("black", Rgba([0, 0, 0, 255])),
        ("white", Rgba([255, 255, 255, 255])),
        ("forestgreen", Rgba([34, 92, 58, 255])),
        ("darkgreen", Rgba([12, 48, 28, 255])),
        ("green", Rgba([42, 128, 68, 255])),
        ("lime", Rgba([150, 232, 164, 255])),
        ("moss", Rgba([92, 120, 56, 255])),
        ("transparent", Rgba([0, 0, 0, 0])),
    ];
    named.iter().find(|(n, _)| *n == s).map(|(_, c)| *c)
}

fn split_top_level(input: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut depth = 0i32;
    let mut current = String::new();
    for ch in input.chars() {
        match ch {
            '(' => depth += 1,
            ')' => depth = (depth - 1).max(0),
            ',' if depth == 0 => {
                parts.push(current.trim().to_owned());
                current.clear();
                continue;
            }
            _ => {}
        }
        current.push(ch);
    }
    if !current.trim().is_empty() {
        parts.push(current.trim().to_owned());
    }
    parts
}

fn parse_background_value(value: &str, vars: &HashMap<String, String>, base: &Path) -> Vec<Layer> {
    let value = resolve_var(value, vars);
    let mut layers = Vec::new();
    for piece in split_top_level(&value) {
        let p = piece.trim();
        if let Some(inner) = p.strip_prefix("linear-gradient(").and_then(|x| x.strip_suffix(')')) {
            let args = split_top_level(inner);
            let mut angle = 180.0f32;
            let mut stop_args = args;
            if let Some(first) = stop_args.first() {
                if let Some(a) = first.trim().strip_suffix("deg").and_then(|s| s.parse::<f32>().ok()) {
                    angle = a;
                    stop_args.remove(0);
                } else if first.trim() == "to" || first.contains("to ") {
                    angle = match first.as_str() {
                        s if s.contains("right") => 90.0,
                        s if s.contains("left") => 270.0,
                        s if s.contains("top") => 0.0,
                        _ => 180.0,
                    };
                    stop_args.remove(0);
                }
            }
            let stops = parse_stops(&stop_args, vars);
            if !stops.is_empty() {
                layers.push(Layer::Linear { angle_deg: angle, stops });
            }
        } else if let Some(inner) = p.strip_prefix("radial-gradient(").and_then(|x| x.strip_suffix(')')) {
            let args = split_top_level(inner);
            let mut cx = 0.5;
            let mut cy = 0.5;
            let radius = 0.85;
            let mut stop_args = args;
            if let Some(first) = stop_args.first() {
                if first.contains("at ") || first.starts_with("circle") || first.starts_with("ellipse") {
                    let coords: Vec<f32> = first
                        .split_whitespace()
                        .filter_map(|tok| tok.trim_end_matches('%').parse::<f32>().ok())
                        .collect();
                    if coords.len() >= 2 {
                        cx = (coords[0] / 100.0).clamp(0.0, 1.0);
                        cy = (coords[1] / 100.0).clamp(0.0, 1.0);
                    }
                    stop_args.remove(0);
                }
            }
            let stops = parse_stops(&stop_args, vars);
            if !stops.is_empty() {
                layers.push(Layer::Radial { cx, cy, radius, stops });
            }
        } else if let Some(inner) = p.strip_prefix("url(").and_then(|x| x.strip_suffix(')')) {
            let raw = inner.trim().trim_matches('"').trim_matches('\'');
            let path = resolve_local(base, raw);
            if path.is_file() {
                layers.push(Layer::Image(path));
            }
        } else if let Some(c) = parse_color(p, vars) {
            layers.push(Layer::Solid(c));
        }
    }
    layers
}

fn parse_stops(args: &[String], vars: &HashMap<String, String>) -> Vec<Stop> {
    let mut stops = Vec::new();
    let count = args.len().max(1) as f32;
    for (i, arg) in args.iter().enumerate() {
        let tokens: Vec<&str> = arg.split_whitespace().collect();
        let pos = tokens
            .iter()
            .rev()
            .find_map(|t| t.trim_end_matches('%').parse::<f32>().ok())
            .map(|v| (v / 100.0).clamp(0.0, 1.0))
            .unwrap_or(i as f32 / (count - 1.0).max(1.0));
        if let Some(color) = parse_color(arg, vars) {
            stops.push(Stop { pos, color });
        }
    }
    stops
}

fn parse_img_srcs(html_lower: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = html_lower;
    while let Some(idx) = rest.find("<img") {
        let after = &rest[idx..];
        let end = after.find('>').unwrap_or(after.len());
        let tag = &after[..end];
        if let Some(pos) = tag.find("src=") {
            let val = &tag[pos + 4..];
            let val = val.trim_start_matches([' ', '=']);
            let quote = val.chars().next().filter(|c| *c == '"' || *c == '\'');
            let raw = if let Some(q) = quote {
                let inner = &val[1..];
                inner.split(q).next().unwrap_or("")
            } else {
                val.split_whitespace().next().unwrap_or("")
            };
            out.push(raw.trim().to_owned());
        }
        rest = &after[end..];
    }
    out
}

fn resolve_local(base: &Path, raw: &str) -> PathBuf {
    let cleaned = raw.replace('\\', "/");
    let path = Path::new(&cleaned);
    let candidate = if path.is_absolute() { path.to_path_buf() } else { base.join(path) };
    // Reject path traversal outside the HTML file's directory.
    let base_can = std::fs::canonicalize(base).unwrap_or_else(|_| base.to_path_buf());
    let cand_can = std::fs::canonicalize(&candidate).unwrap_or(candidate);
    if cand_can.starts_with(&base_can) {
        cand_can
    } else {
        PathBuf::new()
    }
}

fn parse_svg_shapes(text: &str, vars: &HashMap<String, String>) -> Vec<SvgShape> {
    let mut shapes = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find('<') {
        let end = match rest[start..].find('>') {
            Some(e) => start + e + 1,
            None => break,
        };
        let tag = &rest[start..end];
        let tag_lower = tag.to_lowercase();
        let fill = attribute(tag_lower.as_str(), "fill")
            .and_then(|v| parse_color(&v, vars))
            .unwrap_or(Rgba([255, 255, 255, 255]));
        let nums: Vec<f32> = attribute(tag_lower.as_str(), "x")
            .into_iter()
            .chain(attribute(tag_lower.as_str(), "y"))
            .chain(attribute(tag_lower.as_str(), "width"))
            .chain(attribute(tag_lower.as_str(), "height"))
            .chain(attribute(tag_lower.as_str(), "cx"))
            .chain(attribute(tag_lower.as_str(), "cy"))
            .chain(attribute(tag_lower.as_str(), "r"))
            .chain(attribute(tag_lower.as_str(), "rx"))
            .chain(attribute(tag_lower.as_str(), "ry"))
            .filter_map(|v| v.trim_end_matches('%').parse::<f32>().ok())
            .collect();
        let kind = if tag_lower.starts_with("<rect") && nums.len() >= 4 {
            Some(SvgKind::Rect(nums[0] / 100.0, nums[1] / 100.0, nums[2] / 100.0, nums[3] / 100.0))
        } else if tag_lower.starts_with("<circle") && nums.len() >= 3 {
            Some(SvgKind::Circle(nums[0] / 100.0, nums[1] / 100.0, nums[2] / 100.0))
        } else if tag_lower.starts_with("<ellipse") && nums.len() >= 4 {
            Some(SvgKind::Ellipse(nums[0] / 100.0, nums[1] / 100.0, nums[2] / 100.0, nums[3] / 100.0))
        } else {
            None
        };
        if let Some(kind) = kind {
            shapes.push(SvgShape { kind, color: fill });
        }
        rest = &rest[end..];
    }
    shapes
}

fn attribute(tag_lower: &str, name: &str) -> Option<String> {
    let needle = format!("{name}=\"");
    let idx = tag_lower.find(&needle)?;
    let after = &tag_lower[idx + needle.len()..];
    after.find('"').map(|end| after[..end].to_owned())
}

fn paint_svg_shape(img: &mut RgbaImage, shape: &SvgShape) {
    let (w, h) = img.dimensions();
    match shape.kind {
        SvgKind::Rect(x, y, rw, rh) => {
            let x0 = (x * w as f32).round() as i64;
            let y0 = (y * h as f32).round() as i64;
            let x1 = ((x + rw) * w as f32).round() as i64;
            let y1 = ((y + rh) * h as f32).round() as i64;
            for py in y0.max(0)..=y1.min(h as i64 - 1) {
                for px in x0.max(0)..=x1.min(w as i64 - 1) {
                    let dst = img.get_pixel_mut(px as u32, py as u32);
                    *dst = alpha_over(*dst, shape.color);
                }
            }
        }
        SvgKind::Circle(cx, cy, r) => {
            let rpx = r * w as f32;
            let x0 = (cx * w as f32 - rpx).round() as i64;
            let x1 = (cx * w as f32 + rpx).round() as i64;
            let y0 = (cy * h as f32 - rpx).round() as i64;
            let y1 = (cy * h as f32 + rpx).round() as i64;
            for py in y0.max(0)..=y1.min(h as i64 - 1) {
                for px in x0.max(0)..=x1.min(w as i64 - 1) {
                    let dx = px as f32 - cx * w as f32;
                    let dy = py as f32 - cy * h as f32;
                    if dx * dx + dy * dy <= rpx * rpx {
                        let dst = img.get_pixel_mut(px as u32, py as u32);
                        *dst = alpha_over(*dst, shape.color);
                    }
                }
            }
        }
        SvgKind::Ellipse(cx, cy, rx, ry) => {
            let rx_px = rx * w as f32;
            let ry_px = ry * h as f32;
            let x0 = (cx * w as f32 - rx_px).round() as i64;
            let x1 = (cx * w as f32 + rx_px).round() as i64;
            let y0 = (cy * h as f32 - ry_px).round() as i64;
            let y1 = (cy * h as f32 + ry_px).round() as i64;
            for py in y0.max(0)..=y1.min(h as i64 - 1) {
                for px in x0.max(0)..=x1.min(w as i64 - 1) {
                    let dx = (px as f32 - cx * w as f32) / rx_px.max(1.0);
                    let dy = (py as f32 - cy * h as f32) / ry_px.max(1.0);
                    if dx * dx + dy * dy <= 1.0 {
                        let dst = img.get_pixel_mut(px as u32, py as u32);
                        *dst = alpha_over(*dst, shape.color);
                    }
                }
            }
        }
    }
}
