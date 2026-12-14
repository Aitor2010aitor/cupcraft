//! Miniaturas de texto: cada tarjeta dibuja el estilo con el mismo motor que el
//! visor y la exportación (`services::textfx`), ajustado para llenar la tarjeta,
//! y al pasar el ratón reproduce su animación.

use crate::services::{raster, textfx};
use eframe::egui::{self, Color32, Pos2, Rect, Vec2};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::{Mutex, OnceLock};

/// Claves de estilo del texto: todo lo que un estilo puede tocar. Al aplicar uno
/// nuevo se vuelven a su valor por defecto para que no queden restos del anterior.
const STYLE_KEYS: &[&str] = &[
    "lineStyles", "wordColors", "firstWordColor", "letterColors", "gradient", "gradientAngle", "gradientBy", "gradientHard", "texture", "textureColor",
    "hollow", "bevel", "gloss", "strokeGradient", "strokeGradientAngle", "strokes", "innerStrokeWidth", "innerStrokeColor", "extrudeDepth", "extrudeAngle",
    "extrudeColor", "extrudeColor2", "extrudeOutline", "extrudeOutlineColor", "echo", "echoDistance", "echoAngle", "echoColor", "echoColors", "echoAlpha",
    "echoBlur", "echoScale", "echoOutline", "smear", "smearVertical", "smearColor", "chroma", "chromaAngle", "chromaA", "chromaB", "backgroundGradient",
    "backgroundGradientAngle", "backgroundShadow", "backgroundShadowColor", "decor", "decorLayer", "decorCount", "decorSize", "decorColor", "decorColors",
    "highlight", "cursorColor",
];

/// Estilo limpio: valores por defecto y `null` en las claves opcionales.
/// No toca contenido, posición, animación ni efectos.
pub fn clean_style() -> Map<String, Value> {
    let mut o = Map::new();
    for k in STYLE_KEYS {
        o.insert((*k).into(), Value::Null);
    }
    let base = json!({
        "color": "#ffffff", "letterSpacing": 0, "lineSpacing": 1.18, "italic": false, "bold": false, "underline": false, "textCase": "none",
        "shadow": false, "shadowColor": "#000000", "shadowAlpha": 0.58, "shadowBlur": 0.2, "shadowDistance": 0.05, "shadowAngle": 90,
        "strokeColor": "#000000", "strokeWidth": 0, "strokeAlpha": 1, "strokeMode": "outer",
        "background": "transparent", "backgroundAlpha": 1, "backgroundStyle": "rounded", "backgroundRadius": 0.16, "backgroundPadding": 0.22,
        "backgroundBorderColor": "#000000", "backgroundBorderWidth": 0,
        "glow": false, "glowColor": "#00e5d0", "glowBlur": 0.35, "curve": 0
    });
    if let Value::Object(b) = base {
        o.extend(b);
    }
    o
}

/// Parche completo de un estilo sobre un texto que ya existe: limpia el estilo
/// anterior y conserva el tamaño y la posición que haya puesto el usuario.
pub fn style_patch(patch: &Value) -> Value {
    let mut o = clean_style();
    if let Some(p) = patch.as_object() {
        for (k, v) in p {
            if !matches!(k.as_str(), "size" | "x" | "y" | "content") {
                o.insert(k.clone(), v.clone());
            }
        }
    }
    Value::Object(o)
}

/// Texto de muestra con un estilo aplicado.
pub fn sample(content: &str, patch: &Value) -> Value {
    let mut o = Map::new();
    o.insert("size".into(), json!(72));
    o.insert("weight".into(), json!(800));
    o.insert("color".into(), json!("#ffffff"));
    o.insert("align".into(), json!("center"));
    if let Some(p) = patch.as_object() {
        for (k, v) in p {
            if k != "x" && k != "y" {
                o.insert(k.clone(), v.clone());
            }
        }
    }
    o.insert("content".into(), json!(content));
    Value::Object(o)
}

/// Muestra de una animación con el instante que mejor la resume y su duración.
pub fn anim_sample(a: &Value) -> (Value, f64, f64) {
    let d = a.get("duration").and_then(Value::as_f64).unwrap_or(0.6).clamp(0.2, 3.0);
    let v = sample("ARTE", &crate::inspector::anim_patch(a));
    match a.get("phase").and_then(Value::as_str).unwrap_or("in") {
        "out" => (v, 0.0, d + 0.7),
        "loop" => (v, 0.35, (d * 2.0).clamp(2.0, 4.0)),
        _ => (v, d + 0.5, d + 0.8),
    }
}

/// Subtítulo de muestra: sus palabras con tiempos y, si toca, el resalte.
pub fn caption_sample(patch: &Value, kara: Option<&Value>, content: &str) -> Value {
    let mut v = sample(content, patch);
    if let Some(k) = kara {
        v["karaoke"] = k.clone();
        v["words"] = json!(crate::karaoke::even_words(content, 2.0));
    }
    v
}

#[derive(Clone)]
struct Still {
    tex: egui::TextureHandle,
    /// Escala de dibujo con la que el texto llena la tarjeta.
    fit: f32,
    /// Del centro de la imagen al centro de lo pintado, en píxeles a `fit`.
    off: Vec2,
    size: Vec2,
}

#[derive(Default)]
struct Cache {
    stills: HashMap<u64, Option<Still>>,
    bytes: usize,
    /// Fotograma actual y milisegundos gastados en él dibujando miniaturas.
    frame: u64,
    spent: f32,
    live: Option<(u64, egui::TextureHandle)>,
}

fn cache() -> &'static Mutex<Cache> {
    static C: OnceLock<Mutex<Cache>> = OnceLock::new();
    C.get_or_init(|| Mutex::new(Cache::default()))
}

/// Milisegundos por fotograma para miniaturas nuevas: la rejilla se va llenando
/// sin que el desplazamiento dé tirones.
const BUDGET_MS: f32 = 12.0;

fn image(pm: &resvg::tiny_skia::Pixmap) -> egui::ColorImage {
    egui::ColorImage::from_rgba_premultiplied([pm.width() as usize, pm.height() as usize], pm.data())
}

/// Caja de lo que de verdad se ve (los halos casi transparentes no cuentan).
fn ink(pm: &resvg::tiny_skia::Pixmap) -> Option<(f32, f32, f32, f32)> {
    let w = pm.width() as usize;
    let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0, 0);
    for (i, p) in pm.pixels().iter().enumerate() {
        if p.alpha() > 70 {
            let (x, y) = (i % w, i / w);
            x0 = x0.min(x);
            x1 = x1.max(x + 1);
            y0 = y0.min(y);
            y1 = y1.max(y + 1);
        }
    }
    (x1 > 0).then_some((x0 as f32, y0 as f32, x1 as f32, y1 as f32))
}

fn fit_to(text: &Value, box_px: Vec2) -> Option<(f32, resvg::tiny_skia::Pixmap, Vec2)> {
    // Primera pasada pequeña, solo para medir.
    let probe = (36.0 / raster::text_font_px(text, 1.0)).min(1.0);
    let pm = textfx::render(text, probe)?;
    let (x0, y0, x1, y1) = ink(&pm)?;
    let k = (box_px.x * 0.88 / (x1 - x0).max(1.0)).min(box_px.y * 0.80 / (y1 - y0).max(1.0));
    let fit = probe * k.min(5.0);
    let off = Vec2::new((x0 + x1) * 0.5 - pm.width() as f32 * 0.5, (y0 + y1) * 0.5 - pm.height() as f32 * 0.5) * (fit / probe);
    Some((fit, textfx::render(text, fit)?, off))
}

/// Instante de la animación que se ve en la miniatura quieta.
fn at(text: &Value, local: f64, duration: f64) -> (Value, Option<raster::TextAnim>) {
    let v = crate::karaoke::apply(text, local);
    let v = textfx::unit_anim(&v, local, duration).unwrap_or(v);
    let a = raster::text_anim(&v, local, duration);
    match a {
        Some(s) if s.reveal < 0.999 => (raster::reveal_text(&v, s.reveal), a),
        _ => (v, a),
    }
}

/// Pinta `text` centrado y ajustado a `rect`. Con `play` (ratón encima) corre su
/// animación en bucle de `duration` segundos; sin él, enseña el instante `still_at`.
pub fn paint(ui: &egui::Ui, rect: Rect, text: &Value, play: bool, still_at: f64, duration: f64) {
    if !ui.is_rect_visible(rect) {
        return;
    }
    let ctx = ui.ctx();
    let ppp = ctx.pixels_per_point();
    let box_px = rect.size() * ppp;
    let mut h = std::collections::hash_map::DefaultHasher::new();
    text.to_string().hash(&mut h);
    (box_px.x as u32, box_px.y as u32, (still_at * 100.0) as i64).hash(&mut h);
    let key = h.finish();
    let Ok(mut guard) = cache().lock() else { return };
    let c = &mut *guard;
    let frame = ctx.cumulative_frame_nr();
    if c.frame != frame {
        c.frame = frame;
        c.spent = 0.0;
    }
    let p = ui.painter_at(rect);
    let still = match c.stills.get(&key) {
        Some(s) => s.clone(),
        None => {
            // Las fuentes del sistema se leen en segundo plano: hasta entonces no se
            // guarda nada, o el texto quedaría con una letra de repuesto.
            let ready = crate::sysfonts::list().is_some();
            if !ready || c.spent > BUDGET_MS {
                p.circle_filled(rect.center(), 2.0, Color32::from_white_alpha(40));
                ctx.request_repaint_after(std::time::Duration::from_millis(if ready { 1 } else { 120 }));
                return;
            }
            let t0 = std::time::Instant::now();
            let (val, _) = at(text, still_at, duration);
            let s = fit_to(&val, box_px).map(|(fit, pm, off)| {
                c.bytes += pm.data().len();
                let size = Vec2::new(pm.width() as f32, pm.height() as f32);
                Still { tex: ctx.load_texture("txt-card", image(&pm), egui::TextureOptions::LINEAR), fit, off, size }
            });
            c.spent += t0.elapsed().as_secs_f32() * 1000.0;
            if c.bytes > 96 << 20 {
                c.stills.clear();
                c.bytes = s.as_ref().map(|s| (s.size.x * s.size.y) as usize * 4).unwrap_or(0);
            }
            c.stills.insert(key, s.clone());
            s
        }
    };
    let Some(s) = still else { return };
    let home = rect.center() - s.off / ppp;
    if !play {
        quad(&p, s.tex.id(), home, s.size / ppp, 0.0, Color32::WHITE);
        return;
    }
    // El bucle empieza cuando el ratón entra en la tarjeta.
    let id = egui::Id::new(("txt-live", key));
    let now = ctx.input(|i| i.time);
    let (start, last): (f64, f64) = ctx.data(|d| d.get_temp(id)).unwrap_or((now, -10.0));
    let start = if now - last > 0.4 { now } else { start };
    ctx.data_mut(|d| d.insert_temp(id, (start, now)));
    ctx.request_repaint_after(std::time::Duration::from_millis(16));
    let local = (now - start) % (duration + 0.25);
    let (val, anim) = at(text, local.min(duration), duration);
    let a = anim.unwrap_or(raster::TextAnim { alpha: 1.0, dx: 0.0, dy: 0.0, scale: 1.0, rotate: 0.0, reveal: 1.0 });
    let Some(pm) = textfx::render(&val, s.fit).filter(|_| a.alpha > 0.003) else { return };
    let tex = match &mut c.live {
        Some((k, t)) if *k == key => {
            t.set(image(&pm), egui::TextureOptions::LINEAR);
            t.id()
        }
        slot => {
            let t = ctx.load_texture("txt-live", image(&pm), egui::TextureOptions::LINEAR);
            let id = t.id();
            *slot = Some((key, t));
            id
        }
    };
    let fpx = raster::text_font_px(&val, s.fit) / ppp * a.scale;
    let size = Vec2::new(pm.width() as f32, pm.height() as f32) / ppp * a.scale;
    quad(&p, tex, home + Vec2::new(a.dx, a.dy) * fpx, size, a.rotate, Color32::from_white_alpha((a.alpha.clamp(0.0, 1.0) * 255.0) as u8));
}

pub(crate) fn quad(p: &egui::Painter, tex: egui::TextureId, center: Pos2, size: Vec2, rot_deg: f32, tint: Color32) {
    let (s, c) = rot_deg.to_radians().sin_cos();
    let (hx, hy) = (size.x / 2.0, size.y / 2.0);
    let mut mesh = egui::Mesh::with_texture(tex);
    for (x, y, u, v) in [(-hx, -hy, 0.0, 0.0), (hx, -hy, 1.0, 0.0), (hx, hy, 1.0, 1.0), (-hx, hy, 0.0, 1.0)] {
        mesh.vertices.push(egui::epaint::Vertex { pos: center + Vec2::new(x * c - y * s, x * s + y * c), uv: Pos2::new(u, v), color: tint });
    }
    mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
    p.add(egui::Shape::mesh(mesh));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aplicar_un_estilo_borra_el_anterior_y_respeta_el_tamano() {
        let p = style_patch(&json!({ "size": 200, "y": 3, "color": "#ff0000", "gradient": ["#fff", "#000"] }));
        assert_eq!(p["color"], "#ff0000");
        assert!(p.get("size").is_none() && p.get("y").is_none() && p.get("content").is_none());
        assert!(p["texture"].is_null() && p["gradient"].is_array());
    }

    /// Los `null` que deja `style_patch` no pueden romper el dibujo.
    #[test]
    fn todas_las_plantillas_se_dibujan_tras_limpiar() {
        use crate::text_styles as cat;
        let lists = [cat::text_styles(), cat::text_templates(), cat::text_bubbles(), cat::text_christmas(), cat::text_effects()];
        for v in lists.into_iter().flatten() {
            let patch = v.get("patch").cloned().unwrap_or(json!({}));
            let mut t = sample("Hola tú", &style_patch(&patch));
            t["size"] = json!(40);
            assert!(textfx::render(&t, 0.6).is_some(), "{}", v["id"]);
        }
    }
}
