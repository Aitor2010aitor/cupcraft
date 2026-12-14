//! Rasterizado CPU de texto y stickers para la exportación (sustituye al
//! `fillText` del `<canvas>` web). Usa ab_glyph con las fuentes del sistema
//! (`%WINDIR%\Fonts`), por lo que no necesita red ni permisos.

use ab_glyph::{Font, FontArc, PxScale, ScaleFont};
use resvg::tiny_skia::{self, Color, FillRule, Paint, PathBuilder, Pixmap, PremultipliedColorU8, Transform};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

/// Carpetas de fuentes del sistema (Windows, macOS y Linux).
fn font_roots() -> Vec<std::path::PathBuf> {
    let mut v = Vec::new();
    let windir = std::env::var("SystemRoot").or_else(|_| std::env::var("WINDIR"));
    if let Ok(w) = windir {
        v.push(std::path::PathBuf::from(w).join("Fonts"));
    } else if cfg!(windows) {
        v.push(std::path::PathBuf::from(r"C:\Windows\Fonts"));
    }
    for d in ["/System/Library/Fonts", "/System/Library/Fonts/Supplemental", "/Library/Fonts", "/usr/share/fonts", "/usr/local/share/fonts"] {
        v.push(std::path::PathBuf::from(d));
    }
    if let Ok(home) = std::env::var("HOME") {
        let home = std::path::PathBuf::from(home);
        v.push(home.join("Library/Fonts"));
        v.push(home.join(".local/share/fonts"));
        v.push(home.join(".fonts"));
    }
    v
}

/// Índice nombre de archivo (en minúsculas) → ruta, recorriendo las carpetas de
/// fuentes (en Linux están en subcarpetas: /usr/share/fonts/truetype/dejavu/…).
fn font_index() -> &'static HashMap<String, std::path::PathBuf> {
    static IDX: OnceLock<HashMap<String, std::path::PathBuf>> = OnceLock::new();
    IDX.get_or_init(|| {
        fn walk(dir: &std::path::Path, depth: u32, out: &mut HashMap<String, std::path::PathBuf>) {
            let Ok(rd) = std::fs::read_dir(dir) else { return };
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    if depth < 5 {
                        walk(&p, depth + 1, out);
                    }
                } else if let Some(n) = p.file_name().and_then(|n| n.to_str()) {
                    out.entry(n.to_lowercase()).or_insert(p);
                }
            }
        }
        let mut out = HashMap::new();
        for r in font_roots() {
            walk(&r, 0, &mut out);
        }
        out
    })
}

fn font_bytes(name: &str) -> Option<Vec<u8>> {
    std::fs::read(font_index().get(&name.to_lowercase())?).ok()
}

fn load_font(candidates: &[&str]) -> Option<FontArc> {
    static CACHE: OnceLock<Mutex<HashMap<String, Option<FontArc>>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let key = candidates.join("|");
    if let Some(f) = cache.lock().ok()?.get(&key) {
        return f.clone();
    }
    let font = candidates.iter().find_map(|c| FontArc::try_from_vec(font_bytes(c)?).ok());
    cache.lock().ok()?.insert(key, font.clone());
    font
}

/// Cara instalada de esa familia: fuente y si hay que engordarla / inclinarla
/// a mano porque la familia no trae ese peso o esa cursiva.
fn installed_face(family: &str, weight: f64, italic: bool) -> Option<(FontArc, bool, bool)> {
    type Face = Option<(FontArc, bool, bool)>;
    static CACHE: OnceLock<Mutex<HashMap<String, Face>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let key = format!("{family}|{}|{italic}", (weight / 100.0).round());
    if let Some(f) = cache.lock().ok()?.get(&key) {
        return f.clone();
    }
    // Hasta que termine el escaneo no se cachea el fallo.
    crate::sysfonts::list()?;
    let font = crate::sysfonts::face(family, weight, italic).and_then(|f| {
        let bytes = std::fs::read(&f.path).ok()?;
        let font = ab_glyph::FontVec::try_from_vec_and_index(bytes, f.index).ok()?;
        Some((FontArc::new(font), weight >= 600.0 && f.weight < 550, italic && !f.italic))
    });
    cache.lock().ok()?.insert(key, font.clone());
    font
}

/// Fuente para dibujar texto: (fuente, negrita sintética, cursiva sintética).
pub(super) fn face_for(family: &str, weight: f64, italic: bool) -> Option<(FontArc, bool, bool)> {
    if let Some(f) = installed_face(family, weight, italic) {
        return Some(f);
    }
    Some((font_for(family, weight)?, false, italic))
}

/// Fuente del sistema más parecida a la familia/peso del estilo original.
pub fn font_for(family: &str, weight: f64) -> Option<FontArc> {
    // Fuente instalada con ese nombre de familia (cara regular).
    if let Some((f, _, _)) = installed_face(family, weight, false) {
        return Some(f);
    }
    let bold = weight >= 600.0;
    let f = family.to_lowercase();
    let list: &[&str] = if f.contains("serif") && !f.contains("sans") || f.contains("georgia") || f.contains("playfair") {
        if bold { &["georgiab.ttf", "timesbd.ttf", "LiberationSerif-Bold.ttf", "DejaVuSerif-Bold.ttf", "NotoSerif-Bold.ttf"] } else { &["georgia.ttf", "times.ttf", "LiberationSerif-Regular.ttf", "DejaVuSerif.ttf", "NotoSerif-Regular.ttf"] }
    } else if f.contains("mono") || f.contains("consol") || f.contains("courier") {
        if bold { &["consolab.ttf", "courbd.ttf", "LiberationMono-Bold.ttf", "DejaVuSansMono-Bold.ttf"] } else { &["consola.ttf", "cour.ttf", "LiberationMono-Regular.ttf", "DejaVuSansMono.ttf"] }
    } else if weight >= 850.0 {
        &["seguibl.ttf", "ariblk.ttf", "segoeuib.ttf", "arialbd.ttf", "Arial Bold.ttf", "LiberationSans-Bold.ttf", "DejaVuSans-Bold.ttf", "NotoSans-Bold.ttf"]
    } else if bold {
        &["segoeuib.ttf", "arialbd.ttf", "Arial Bold.ttf", "LiberationSans-Bold.ttf", "DejaVuSans-Bold.ttf", "NotoSans-Bold.ttf", "segoeui.ttf", "arial.ttf"]
    } else {
        &["segoeui.ttf", "arial.ttf", "Arial.ttf", "LiberationSans-Regular.ttf", "DejaVuSans.ttf", "NotoSans-Regular.ttf", "Ubuntu-R.ttf"]
    };
    load_font(list)
        .or_else(|| load_font(&["arial.ttf", "segoeui.ttf", "Arial.ttf", "LiberationSans-Regular.ttf", "DejaVuSans.ttf", "NotoSans-Regular.ttf"]))
        .or_else(any_system_font)
}

/// Último recurso: la primera fuente instalada que se pueda cargar (así nunca
/// se queda el texto sin dibujar por no tener Arial/Segoe).
fn any_system_font() -> Option<FontArc> {
    static F: OnceLock<Option<FontArc>> = OnceLock::new();
    F.get_or_init(|| {
        let list = crate::sysfonts::list()?;
        list.iter().find_map(|f| FontArc::try_from_vec(std::fs::read(&f.path).ok()?).ok())
    })
    .clone()
}

/// Twemoji (Mozilla, COLR v0, CC-BY 4.0) incluida en la app: da emoji a color en
/// Linux y macOS, donde las fuentes del sistema son de mapa de bits.
static BUNDLED_EMOJI: &[u8] = include_bytes!("../../assets/fonts/Twemoji.Mozilla.ttf");

/// Bytes de la fuente de emoji: Segoe UI Emoji en Windows, Twemoji en el resto.
fn emoji_bytes() -> &'static [u8] {
    static B: OnceLock<Vec<u8>> = OnceLock::new();
    B.get_or_init(|| font_bytes("seguiemj.ttf").unwrap_or_else(|| BUNDLED_EMOJI.to_vec()))
}

/// Fuente de emoji a color (capas COLR v0).
pub fn emoji_font() -> Option<FontArc> {
    static F: OnceLock<Option<FontArc>> = OnceLock::new();
    F.get_or_init(|| FontArc::try_from_vec(emoji_bytes().to_vec()).ok()).clone()
}

pub fn parse_color(s: &str, alpha: f32) -> Color {
    let c = crate::paint::hex(s);
    let [r, g, b, a] = c.to_array();
    Color::from_rgba8(r, g, b, ((a as f32) * alpha.clamp(0.0, 1.0)).round() as u8)
}

pub(super) fn num(v: &Value, k: &str, d: f64) -> f64 {
    v.get(k).and_then(Value::as_f64).unwrap_or(d)
}
pub(super) fn st<'a>(v: &'a Value, k: &str, d: &'a str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or(d)
}

struct Glyphs {
    /// (fuente, glifo posicionado) — se mezcla fuente principal y emoji.
    items: Vec<(FontArc, ab_glyph::Glyph, bool)>,
    width: f32,
    height: f32,
    /// Cursiva sintética: desplazamiento horizontal por píxel de altura (0 = recta).
    slant: f32,
    /// Negrita sintética: grosor extra en píxeles (0 = sin engordar).
    bold: f32,
}

fn layout(text: &str, font: &FontArc, px: f32, letter_spacing: f32, align: &str) -> Glyphs {
    let emoji = emoji_font();
    let scale = PxScale::from(px);
    let sf = font.as_scaled(scale);
    let line_h = (sf.ascent() - sf.descent() + sf.line_gap()).max(px);
    let lines: Vec<&str> = text.split('\n').collect();
    let mut widths = Vec::new();
    let mut per_line: Vec<Vec<(FontArc, ab_glyph::Glyph, bool)>> = Vec::new();
    for line in &lines {
        let mut x = 0.0;
        let mut out = Vec::new();
        let mut prev: Option<ab_glyph::GlyphId> = None;
        for ch in line.chars() {
            // Los emoji se dibujan siempre con la fuente de emoji para obtener sus
            // capas de color COLR; selectores de variación y ZWJ no se pintan.
            let (f, id, is_emoji) = {
                let id = font.glyph_id(ch);
                let wants_emoji = is_emoji_char(ch) || (id.0 == 0 && !ch.is_whitespace());
                match &emoji {
                    Some(e) if wants_emoji && e.glyph_id(ch).0 != 0 => (e.clone(), e.glyph_id(ch), true),
                    _ if is_invisible_joiner(ch) => continue,
                    _ => (font.clone(), id, false),
                }
            };
            let fs = f.as_scaled(scale);
            if let Some(p) = prev {
                x += sf.kern(p, id);
            }
            out.push((f.clone(), id.with_scale_and_position(scale, ab_glyph::point(x, 0.0)), is_emoji));
            x += fs.h_advance(id) + letter_spacing;
            prev = Some(id);
        }
        widths.push(x);
        per_line.push(out);
    }
    let block_w = widths.iter().cloned().fold(0.0, f32::max);
    let mut items = Vec::new();
    for (i, mut line) in per_line.into_iter().enumerate() {
        let dx = match align {
            "left" => 0.0,
            "right" => block_w - widths[i],
            _ => (block_w - widths[i]) * 0.5,
        };
        let y = sf.ascent() + i as f32 * line_h;
        for (_, g, _) in line.iter_mut() {
            g.position.x += dx;
            g.position.y = y;
        }
        items.extend(line);
    }
    Glyphs { items, width: block_w, height: line_h * lines.len() as f32, slant: 0.0, bold: 0.0 }
}

pub(super) fn is_emoji_char(ch: char) -> bool {
    matches!(ch as u32,
        0x1F000..=0x1FAFF | 0x2600..=0x27BF | 0x2B00..=0x2BFF | 0x2300..=0x23FF | 0x3030 | 0x303D | 0x3297 | 0x3299
        | 0x00A9 | 0x00AE | 0x203C | 0x2049 | 0x2122 | 0x2139 | 0x2194..=0x21AA)
}

/// ZWJ, selectores de variación y etiquetas: no deben dibujarse como «tofu».
pub(super) fn is_invisible_joiner(ch: char) -> bool {
    matches!(ch as u32, 0x200D | 0xFE0E | 0xFE0F | 0xE0020..=0xE007F)
}

// ── Tablas de color COLR v0 + CPAL de Segoe UI Emoji ──

pub(super) struct ColorFont {
    /// glifo base → (primera capa, nº de capas)
    pub(super) bases: HashMap<u16, (usize, usize)>,
    /// capas: (glifo, índice de paleta; 0xFFFF = color del texto)
    pub(super) layers: Vec<(u16, u16)>,
    /// paleta 0 en RGBA
    pub(super) palette: Vec<[u8; 4]>,
}

fn be16(b: &[u8], o: usize) -> Option<u16> {
    Some(u16::from_be_bytes([*b.get(o)?, *b.get(o + 1)?]))
}
fn be32(b: &[u8], o: usize) -> Option<u32> {
    Some(u32::from_be_bytes([*b.get(o)?, *b.get(o + 1)?, *b.get(o + 2)?, *b.get(o + 3)?]))
}

fn find_table<'a>(font: &'a [u8], tag: &[u8; 4]) -> Option<&'a [u8]> {
    let n = be16(font, 4)? as usize;
    for i in 0..n {
        let rec = 12 + i * 16;
        if font.get(rec..rec + 4)? == tag {
            let off = be32(font, rec + 8)? as usize;
            let len = be32(font, rec + 12)? as usize;
            return font.get(off..off + len);
        }
    }
    None
}

fn parse_color_font(font: &[u8]) -> Option<ColorFont> {
    let colr = find_table(font, b"COLR")?;
    let cpal = find_table(font, b"CPAL")?;
    let nbase = be16(colr, 2)? as usize;
    let base_off = be32(colr, 4)? as usize;
    let layer_off = be32(colr, 8)? as usize;
    let nlayers = be16(colr, 12)? as usize;
    let mut bases = HashMap::with_capacity(nbase);
    for i in 0..nbase {
        let o = base_off + i * 6;
        bases.insert(be16(colr, o)?, (be16(colr, o + 2)? as usize, be16(colr, o + 4)? as usize));
    }
    let mut layers = Vec::with_capacity(nlayers);
    for i in 0..nlayers {
        let o = layer_off + i * 4;
        layers.push((be16(colr, o)?, be16(colr, o + 2)?));
    }
    let nentries = be16(cpal, 2)? as usize;
    let rec_off = be32(cpal, 8)? as usize;
    let first = be16(cpal, 12)? as usize;
    let mut palette = Vec::with_capacity(nentries);
    for i in 0..nentries {
        let o = rec_off + (first + i) * 4;
        let (b, g, r, a) = (*cpal.get(o)?, *cpal.get(o + 1)?, *cpal.get(o + 2)?, *cpal.get(o + 3)?);
        palette.push([r, g, b, a]);
    }
    Some(ColorFont { bases, layers, palette })
}

pub(super) fn emoji_colors() -> Option<&'static ColorFont> {
    static CF: OnceLock<Option<ColorFont>> = OnceLock::new();
    CF.get_or_init(|| {
        parse_color_font(emoji_bytes())
    })
    .as_ref()
}

fn blend_outline(data: &mut [PremultipliedColorU8], w: i32, h: i32, font: &FontArc, glyph: ab_glyph::Glyph, rgba: [u8; 4], slant: f32) {
    let baseline = glyph.position.y;
    let Some(og) = font.outline_glyph(glyph) else { return };
    let b = og.px_bounds();
    let c = Color::from_rgba8(rgba[0], rgba[1], rgba[2], rgba[3]).premultiply().to_color_u8();
    og.draw(|gx, gy, cov| {
        let y = b.min.y as i32 + gy as i32;
        if cov <= 0.0 {
            return;
        }
        if slant == 0.0 {
            blend_px(data, w, h, b.min.x as i32 + gx as i32, y, c, cov.min(1.0));
            return;
        }
        // Cursiva: cada fila se desplaza según su altura sobre la línea base y la
        // cobertura se reparte entre los dos píxeles vecinos (sin dientes).
        let fx = b.min.x + gx as f32 + slant * (baseline - (y as f32 + 0.5));
        let x0 = fx.floor();
        let t = fx - x0;
        blend_px(data, w, h, x0 as i32, y, c, cov.min(1.0) * (1.0 - t));
        blend_px(data, w, h, x0 as i32 + 1, y, c, cov.min(1.0) * t);
    });
}

fn blend_px(data: &mut [PremultipliedColorU8], w: i32, h: i32, x: i32, y: i32, c: tiny_skia::PremultipliedColorU8, a: f32) {
    {
        if x < 0 || y < 0 || x >= w || y >= h || a <= 0.0 {
            return;
        }
        let idx = (y * w + x) as usize;
        let src = [c.red() as f32 * a, c.green() as f32 * a, c.blue() as f32 * a, c.alpha() as f32 * a];
        let dst = data[idx];
        let inv = 1.0 - src[3] / 255.0;
        let px = PremultipliedColorU8::from_rgba(
            (src[0] + dst.red() as f32 * inv).round().min(255.0) as u8,
            (src[1] + dst.green() as f32 * inv).round().min(255.0) as u8,
            (src[2] + dst.blue() as f32 * inv).round().min(255.0) as u8,
            (src[3] + dst.alpha() as f32 * inv).round().min(255.0) as u8,
        );
        if let Some(px) = px {
            data[idx] = px;
        }
    }
}

/// Relleno final: los emoji usan sus capas de color (como `fillText` en el navegador).
fn draw_glyphs_color(pm: &mut Pixmap, g: &Glyphs, ox: f32, oy: f32, color: Color) {
    draw_glyphs_impl(pm, g, ox, oy, color, true);
}

fn draw_glyphs_impl(pm: &mut Pixmap, g: &Glyphs, ox: f32, oy: f32, color: Color, colored: bool) {
    let (w, h) = (pm.width() as i32, pm.height() as i32);
    let fg = color.to_color_u8();
    let fg = [fg.red(), fg.green(), fg.blue(), fg.alpha()];
    let colors = if colored { emoji_colors() } else { None };
    let data = pm.pixels_mut();
    // Negrita sintética: se pinta varias veces desplazada hasta `g.bold` px.
    let steps = if g.bold > 0.0 { g.bold.ceil().max(1.0) as usize } else { 0 };
    for i in 0..=steps {
        let bx = if steps == 0 { 0.0 } else { g.bold * i as f32 / steps as f32 };
        draw_glyph_pass(data, w, h, g, ox + bx, oy, fg, colors);
    }
}

fn draw_glyph_pass(data: &mut [PremultipliedColorU8], w: i32, h: i32, g: &Glyphs, ox: f32, oy: f32, fg: [u8; 4], colors: Option<&ColorFont>) {
    for (font, glyph, is_emoji) in &g.items {
        let mut glyph = glyph.clone();
        glyph.position.x += ox;
        glyph.position.y += oy;
        if let (true, Some(cf)) = (*is_emoji, colors) {
            if let Some(&(first, n)) = cf.bases.get(&glyph.id.0) {
                for &(lg, pi) in cf.layers.iter().skip(first).take(n) {
                    let col = if pi == 0xFFFF {
                        fg
                    } else {
                        let [r, gg, b, a] = cf.palette.get(pi as usize).copied().unwrap_or([255, 255, 255, 255]);
                        [r, gg, b, ((a as f32) * fg[3] as f32 / 255.0).round() as u8]
                    };
                    let layer = ab_glyph::GlyphId(lg).with_scale_and_position(glyph.scale, glyph.position);
                    blend_outline(data, w, h, font, layer, col, g.slant);
                }
                continue;
            }
        }
        blend_outline(data, w, h, font, glyph, fg, g.slant);
    }
}

pub(super) fn rounded_rect(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<tiny_skia::Path> {
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    let mut pb = PathBuilder::new();
    pb.move_to(x + r, y);
    pb.line_to(x + w - r, y);
    pb.quad_to(x + w, y, x + w, y + r);
    pb.line_to(x + w, y + h - r);
    pb.quad_to(x + w, y + h, x + w - r, y + h);
    pb.line_to(x + r, y + h);
    pb.quad_to(x, y + h, x, y + h - r);
    pb.line_to(x, y + r);
    pb.quad_to(x, y, x + r, y);
    pb.close();
    pb.finish()
}

/// Factor extra de resolución para rasterizar texto/stickers cuando se pintan
/// ampliados (escala del clip, animaciones). Se cuantiza en medias octavas para
/// no re-rasterizar en cada fotograma. Sin tope de ampliación: solo lo limita
/// que la textura resultante (`base_max` = lado mayor a escala 1) no pase de
/// `limit` píxeles; entonces se usa la mayor resolución posible.
pub fn quality_boost(mult: f32, base_max: f32, limit: f32) -> f32 {
    if !mult.is_finite() || mult <= 1.0 {
        return 1.0;
    }
    let mut b = 2f32.powf((mult.log2() * 2.0).ceil() / 2.0);
    while b > 1.0 && base_max * b > limit {
        b /= std::f32::consts::SQRT_2;
    }
    if b < 1.05 { 1.0 } else { b }
}

/// Rasteriza el bloque de texto de un clip. `scale` = alto del lienzo / 1080.
pub fn render_text(text: &Value, scale: f32) -> Option<Pixmap> {
    super::textfx::render(text, scale)
}

/// Rasteriza un sticker de emoji/texto con las capas de color COLR/CPAL de
/// Segoe UI Emoji (emoji a todo color, igual que en el navegador).
pub fn render_sticker(sticker: &Value, scale: f32) -> Option<Pixmap> {
    if sticker.get("shapeKind").is_some() {
        return crate::shapes::render(sticker, scale);
    }
    let content = sticker
        .get("content")
        .or_else(|| sticker.get("emoji"))
        .or_else(|| sticker.get("text"))
        .and_then(Value::as_str)
        .unwrap_or("");
    if content.is_empty() {
        return None;
    }
    let px = (num(sticker, "size", 220.0) as f32 * scale).max(8.0);
    let font = emoji_font().or_else(|| font_for("sans", 700.0))?;
    let g = layout(content, &font, px, 0.0, "center");
    let bg = st(sticker, "background", "transparent");
    let has_bg = bg != "transparent" && !bg.is_empty();
    let side = (px * if has_bg { 1.45 } else { 1.18 }).max(g.width.max(g.height)).ceil() as u32;
    let mut pm = Pixmap::new(side, side)?;
    if has_bg {
        let shape = if st(sticker, "shape", "none") == "circle" {
            tiny_skia::PathBuilder::from_circle(side as f32 / 2.0, side as f32 / 2.0, side as f32 / 2.0)
        } else {
            rounded_rect(0.0, 0.0, side as f32, side as f32, side as f32 * 0.22)
        };
        if let Some(path) = shape {
            let mut paint = Paint::default();
            paint.set_color(parse_color(bg, 1.0));
            paint.anti_alias = true;
            pm.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
        }
    }
    let color = parse_color(st(sticker, "color", "#ffffff"), 1.0);
    draw_glyphs_color(&mut pm, &g, (side as f32 - g.width) / 2.0, (side as f32 - g.height) / 2.0, color);
    Some(pm)
}

/// Renderiza un único glifo (emoji a color o símbolo monocromo) centrado en un
/// pixmap cuadrado ajustado, para las partículas del compositor (`drawParticles`).
/// Reutiliza la maquinaria de emoji a color COLR/CPAL.
pub fn render_glyph(glyph: &str, px: f32, color: &str) -> Option<Pixmap> {
    if glyph.is_empty() {
        return None;
    }
    let px = px.max(6.0);
    let font = emoji_font().or_else(|| font_for("sans", 700.0))?;
    let g = layout(glyph, &font, px, 0.0, "center");
    let side = (g.width.max(g.height).max(px).ceil() as u32).saturating_add(2).max(1);
    let mut pm = Pixmap::new(side, side)?;
    let col = parse_color(color, 1.0);
    draw_glyphs_color(&mut pm, &g, (side as f32 - g.width) / 2.0, (side as f32 - g.height) / 2.0, col);
    Some(pm)
}

// ── Animaciones de texto (`textAnimationState` de renderer.js) ──

/// Estado de animación de un texto en un instante: desplazamientos en
/// unidades de tamaño de fuente, escala, giro en grados y fracción visible
/// (máquina de escribir).
#[derive(Clone, Copy, Debug)]
pub struct TextAnim {
    pub alpha: f32,
    pub dx: f32,
    pub dy: f32,
    pub scale: f32,
    pub rotate: f32,
    pub reveal: f32,
}

fn anim_spec(id: &str) -> Option<(&'static str, f64)> {
    crate::text_styles::text_animations().iter().find_map(|a| {
        (a.get("id").and_then(Value::as_str) == Some(id)).then(|| {
            let phase = match a.get("phase").and_then(Value::as_str).unwrap_or("in") {
                "out" => "out",
                "loop" => "loop",
                "caption" => "caption",
                _ => "in",
            };
            (phase, a.get("duration").and_then(Value::as_f64).unwrap_or(0.6))
        })
    })
}

fn ease_out_cubic(v: f64) -> f64 {
    1.0 - (1.0 - v).powi(3)
}

fn ease_out_back(v: f64) -> f64 {
    let c1 = 1.70158;
    let c3 = c1 + 1.0;
    1.0 + c3 * (v - 1.0).powi(3) + c1 * (v - 1.0).powi(2)
}

/// Suma de las animaciones de bloque activas (entrada, salida y bucle a la vez).
/// `local`: segundos desde el inicio del clip; `duration`: duración del clip.
/// Las animaciones por letra (`u-…`) las resuelve `textfx::unit_anim`.
pub fn text_anim(text: &Value, local: f64, duration: f64) -> Option<TextAnim> {
    let mut out: Option<TextAnim> = None;
    for (phase, id, dur) in super::textfx::slots(text) {
        if id.starts_with("u-") {
            continue;
        }
        let Some((_, spec_dur)) = anim_spec(id) else { continue };
        let s = block_anim(id, phase, dur.unwrap_or(spec_dur).max(0.1), local, duration);
        out = Some(match out {
            None => s,
            Some(o) => TextAnim {
                alpha: o.alpha * s.alpha,
                dx: o.dx + s.dx,
                dy: o.dy + s.dy,
                scale: o.scale * s.scale,
                rotate: o.rotate + s.rotate,
                reveal: o.reveal.min(s.reveal),
            },
        });
    }
    out
}

fn block_anim(id: &str, phase: &str, ad: f64, local: f64, duration: f64) -> TextAnim {
    let progress = match phase {
        "in" => (local / ad).clamp(0.0, 1.0),
        "out" => ((duration.max(0.001) - local) / ad).clamp(0.0, 1.0),
        _ => 1.0,
    };
    let e = ease_out_cubic(progress);
    let c01 = |v: f64| v.clamp(0.0, 1.0);
    let t = local;
    let (mut a, mut dx, mut dy, mut sc, mut rot, mut rev) = (1.0, 0.0, 0.0, 1.0, 0.0, 1.0);
    match id {
        "in-fade" | "out-fade" | "out-blur" => a = e,
        "in-slide-up" => { a = e; dy = (1.0 - e) * 0.6; }
        "in-slide-down" => { a = e; dy = -(1.0 - e) * 0.6; }
        "in-slide-left" => { a = e; dx = (1.0 - e) * 0.7; }
        "in-slide-right" => { a = e; dx = -(1.0 - e) * 0.7; }
        "in-zoom" => { a = e; sc = 0.7 + e * 0.3; }
        "in-pop" => { a = c01(e * 3.0); sc = 0.3 + ease_out_back(e) * 0.7; }
        "in-typewriter" => rev = e,
        "in-spin" => { a = e; rot = (1.0 - e) * -22.0; }
        "in-blur" => a = c01(e * 1.5),
        "in-bounce" => { a = c01(e * 1.5); sc = 0.55 + ease_out_back(e) * 0.45; }
        "in-diagonal" => { a = e; dx = (1.0 - e) * 0.45; dy = -(1.0 - e) * 0.35; }
        "in-flip" => { a = e; sc = 0.25 + e * 0.75; rot = (1.0 - e) * 160.0; }
        "out-slide-up" => { a = e; dy = -(1.0 - e) * 0.45; }
        "out-slide-down" => { a = e; dy = (1.0 - e) * 0.45; }
        "out-slide-left" => { a = e; dx = -(1.0 - e) * 0.55; }
        "out-slide-right" => { a = e; dx = (1.0 - e) * 0.55; }
        "out-zoom" => { a = e; sc = 1.0 + (1.0 - e) * 0.5; }
        "out-spin" => { a = e; rot = (1.0 - e) * -150.0; sc = 0.7 + e * 0.3; }
        "loop-wave" => dy = (t * 3.2).sin() * 0.08,
        "loop-pulse" => sc = 1.0 + (t * 4.4).sin() * 0.035,
        "loop-shake" => dx = (t * 38.0).sin() * 0.04 + (t * 23.0).sin() * 0.02,
        "loop-swing" => rot = (t * 2.6).sin() * 3.5,
        "loop-float" => dy = (t * 1.9).sin() * 0.06,
        "loop-blink" => a = 0.55 + ((t * 5.0).sin() + 1.0) * 0.225,
        "loop-orbit" => { dx = (t * 2.8).cos() * 0.08; dy = (t * 2.8).sin() * 0.08; }
        "loop-wiggle" => rot = (t * 7.0).sin() * 4.5,
        _ => {}
    }
    TextAnim { alpha: a as f32, dx: dx as f32, dy: dy as f32, scale: sc as f32, rotate: rot as f32, reveal: rev as f32 }
}

/// Copia del texto recortada por la máquina de escribir (`reveal` < 1).
pub fn reveal_text(text: &Value, reveal: f32) -> Value {
    let mut v = text.clone();
    if reveal < 0.999 {
        let content = st(text, "content", "");
        let n = content.chars().count();
        let k = ((n as f32) * reveal.clamp(0.0, 1.0)).floor() as usize;
        let cut: String = content.chars().take(k).collect();
        if let Some(o) = v.as_object_mut() {
            o.insert("content".into(), Value::String(cut));
        }
    }
    v
}

/// Tamaño de fuente del texto en píxeles para `scale`.
pub fn text_font_px(text: &Value, scale: f32) -> f32 {
    (num(text, "size", 72.0) as f32 * scale).max(6.0)
}

#[cfg(test)]
mod emoji_tests {
    use super::*;

    /// La Twemoji incluida debe leerse con capas de color y tener el 🙂.
    #[test]
    fn bundled_twemoji_has_color_layers() {
        let cf = parse_color_font(BUNDLED_EMOJI).expect("COLR/CPAL");
        let font = FontArc::try_from_vec(BUNDLED_EMOJI.to_vec()).unwrap();
        let id = font.glyph_id('🙂');
        assert_ne!(id.0, 0, "falta el glifo 🙂");
        assert!(cf.bases.contains_key(&id.0), "el 🙂 no tiene capas de color");
    }
}
