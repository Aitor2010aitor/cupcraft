//! Formas vectoriales (rectángulo, círculo, triángulo, línea, flecha, estrella y
//! polígono con puntos editables), con relleno, borde y perspectiva.
//!
//! Una forma es un clip de sticker cuyo `sticker` lleva `shapeKind`; así hereda
//! posición, escala, giro, opacidad, animaciones y la exportación de los
//! stickers. Las medidas numéricas viven en el propio clip (`shapeW`, `shapeH`,
//! `shapeStrokeW`, `shapeRadius`, `shapePersH`, `shapePersV`) para poder
//! animarlas con fotogramas clave; `resolve` las vuelca en el valor del sticker
//! en cada instante antes de rasterizarlo.

use cupcraft_core::{keyframes as kf, Clip, ClipKind};
use resvg::tiny_skia::{FillRule, LineJoin, Paint, PathBuilder, Pixmap, Stroke, Transform};
use serde_json::{json, Value};

/// (id, nombre, glifo que se ve en la línea de tiempo).
pub const SHAPES: &[(&str, &str, &str)] = &[
    ("rect", "Rectángulo", "■"),
    ("ellipse", "Círculo", "●"),
    ("triangle", "Triángulo", "▲"),
    ("line", "Línea", "━"),
    ("arrow", "Flecha", "➜"),
    ("star", "Estrella", "★"),
    ("polygon", "Polígono", "⬢"),
];

/// Propiedades numéricas animables: (clave del clip, etiqueta, mín, máx, unidad).
pub const NUM_PROPS: &[(&str, &str, f64, f64, &str)] = &[
    ("shapeW", "Ancho", 4.0, 4000.0, "px"),
    ("shapeH", "Alto", 2.0, 4000.0, "px"),
    ("shapeRadius", "Redondeo", 0.0, 100.0, "%"),
    ("shapeStrokeW", "Grosor del borde", 0.0, 200.0, "px"),
    ("shapePersH", "Perspectiva horizontal", -100.0, 100.0, ""),
    ("shapePersV", "Perspectiva vertical", -100.0, 100.0, ""),
];

pub fn is_shape(clip: &Clip) -> bool {
    clip.kind == ClipKind::Sticker && kind_of(clip.sticker.as_ref()).is_some()
}

pub fn kind_of(v: Option<&Value>) -> Option<&str> {
    v?.get("shapeKind").and_then(Value::as_str)
}

pub fn label(kind: &str) -> &'static str {
    SHAPES.iter().find(|s| s.0 == kind).map(|s| s.1).unwrap_or("Forma")
}

/// Vértices de un polígono regular (o del polígono inicial), normalizados a
/// [-0.5, 0.5].
pub fn regular_points(sides: usize) -> Vec<[f64; 2]> {
    let n = sides.clamp(3, 16);
    (0..n)
        .map(|i| {
            let a = -std::f64::consts::FRAC_PI_2 + i as f64 * std::f64::consts::TAU / n as f64;
            [round3(a.cos() * 0.5), round3(a.sin() * 0.5)]
        })
        .collect()
}

fn round3(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}

/// Valor inicial del sticker y medidas del clip para una forma nueva.
pub fn preset(kind: &str) -> (Value, Vec<(&'static str, f64)>) {
    let glyph = SHAPES.iter().find(|s| s.0 == kind).map(|s| s.2).unwrap_or("■");
    let mut st = json!({
        "content": glyph,
        "shapeKind": kind,
        "fill": "#ffffff",
        "fillOn": true,
        "fillOpacity": 1.0,
        "stroke": "#000000",
        "strokeOn": false,
    });
    if kind == "polygon" {
        st["points"] = json!(regular_points(6));
    }
    let (w, h) = match kind {
        "line" => (600.0, 14.0),
        "arrow" => (480.0, 200.0),
        "rect" => (420.0, 300.0),
        _ => (360.0, 360.0),
    };
    let nums = vec![("shapeW", w), ("shapeH", h), ("shapeRadius", 0.0), ("shapeStrokeW", 8.0), ("shapePersH", 0.0), ("shapePersV", 0.0)];
    (st, nums)
}

/// Valor del sticker con las medidas del clip evaluadas en `time` (tiempo
/// absoluto de la línea de tiempo, como los fotogramas clave). Si el clip no
/// es una forma devuelve `None`.
pub fn resolve(clip: &Clip, val: &Value, time: f64) -> Option<Value> {
    kind_of(Some(val))?;
    let mut v = val.clone();
    let obj = v.as_object_mut()?;
    for (k, ..) in NUM_PROPS {
        let def = default_num(k);
        let base = clip.extra.get(*k).and_then(Value::as_f64).unwrap_or(def);
        let n = kf::keyframe_value(clip, k, time, base);
        obj.insert((*k).to_string(), json!((n * 100.0).round() / 100.0));
    }
    Some(v)
}

pub fn default_num(k: &str) -> f64 {
    match k {
        "shapeW" | "shapeH" => 360.0,
        "shapeStrokeW" => 8.0,
        _ => 0.0,
    }
}

fn n(v: &Value, k: &str) -> f64 {
    v.get(k).and_then(Value::as_f64).unwrap_or_else(|| default_num(k))
}

/// Contorno de la forma en píxeles, centrado en (0, 0), ya con la perspectiva.
pub fn outline(v: &Value, scale: f32) -> Vec<(f32, f32)> {
    let kind = kind_of(Some(v)).unwrap_or("rect");
    let w = (n(v, "shapeW") as f32 * scale).max(1.0);
    let h = (n(v, "shapeH") as f32 * scale).max(1.0);
    let (hw, hh) = (w / 2.0, h / 2.0);
    let mut pts: Vec<(f32, f32)> = match kind {
        "ellipse" => (0..120)
            .map(|i| {
                let a = i as f32 / 120.0 * std::f32::consts::TAU;
                (a.cos() * hw, a.sin() * hh)
            })
            .collect(),
        "triangle" => vec![(0.0, -hh), (hw, hh), (-hw, hh)],
        "line" => vec![(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh)],
        "arrow" => {
            let shaft = hh * 0.36;
            let head = (w * 0.38).min(h * 1.2);
            let bx = hw - head;
            vec![(-hw, -shaft), (bx, -shaft), (bx, -hh), (hw, 0.0), (bx, hh), (bx, shaft), (-hw, shaft)]
        }
        "star" => (0..10)
            .map(|i| {
                let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
                let r = if i % 2 == 0 { 1.0 } else { 0.42 };
                (a.cos() * hw * r, a.sin() * hh * r)
            })
            .collect(),
        "polygon" => {
            let list: Vec<(f32, f32)> = v
                .get("points")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(|p| Some((p.get(0)?.as_f64()? as f32 * w, p.get(1)?.as_f64()? as f32 * h)))
                        .collect()
                })
                .unwrap_or_default();
            if list.len() >= 3 { list } else { regular_points(6).iter().map(|p| (p[0] as f32 * w, p[1] as f32 * h)).collect() }
        }
        _ => {
            // Rectángulo con esquinas redondeadas (0–100 % de la mitad del lado menor).
            let r = (n(v, "shapeRadius") as f32 / 100.0).clamp(0.0, 1.0) * hw.min(hh);
            if r < 0.5 {
                vec![(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh)]
            } else {
                let mut out = Vec::new();
                for (cx, cy, a0) in [(hw - r, -hh + r, -90.0f32), (hw - r, hh - r, 0.0), (-hw + r, hh - r, 90.0), (-hw + r, -hh + r, 180.0)] {
                    for s in 0..=10 {
                        let a = (a0 + s as f32 * 9.0).to_radians();
                        out.push((cx + a.cos() * r, cy + a.sin() * r));
                    }
                }
                out
            }
        }
    };
    // Perspectiva: el lado «cercano» crece y el «lejano» encoge (trapecio).
    let kh = (n(v, "shapePersH") as f32 / 100.0).clamp(-1.0, 1.0) * 0.7;
    let kv = (n(v, "shapePersV") as f32 / 100.0).clamp(-1.0, 1.0) * 0.7;
    if kh != 0.0 || kv != 0.0 {
        for p in pts.iter_mut() {
            let u = (p.0 / hw).clamp(-1.0, 1.0);
            let t = (p.1 / hh).clamp(-1.0, 1.0);
            p.1 *= 1.0 + kh * u;
            p.0 *= 1.0 + kv * t;
        }
    }
    pts
}

/// Rasteriza la forma (mismo motor en vista previa y exportación).
pub fn render(v: &Value, scale: f32) -> Option<Pixmap> {
    let pts = outline(v, scale);
    if pts.len() < 3 {
        return None;
    }
    let stroke_on = v.get("strokeOn").and_then(Value::as_bool).unwrap_or(false);
    let sw = if stroke_on { (n(v, "shapeStrokeW") as f32 * scale).max(0.0) } else { 0.0 };
    let fill_on = v.get("fillOn").and_then(Value::as_bool).unwrap_or(true);
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for &(x, y) in &pts {
        x0 = x0.min(x);
        y0 = y0.min(y);
        x1 = x1.max(x);
        y1 = y1.max(y);
    }
    // Centrado en el origen para que la forma no «salte» al cambiar la perspectiva.
    let half_w = x0.abs().max(x1.abs()) + sw + 2.0;
    let half_h = y0.abs().max(y1.abs()) + sw + 2.0;
    let (pw, ph) = ((half_w * 2.0).ceil() as u32, (half_h * 2.0).ceil() as u32);
    if pw == 0 || ph == 0 || pw > 16384 || ph > 16384 {
        return None;
    }
    let mut pm = Pixmap::new(pw, ph)?;
    let mut pb = PathBuilder::new();
    pb.move_to(pts[0].0 + half_w, pts[0].1 + half_h);
    for &(x, y) in &pts[1..] {
        pb.line_to(x + half_w, y + half_h);
    }
    pb.close();
    let path = pb.finish()?;
    if fill_on {
        let op = v.get("fillOpacity").and_then(Value::as_f64).unwrap_or(1.0) as f32;
        let mut paint = Paint::default();
        paint.set_color(crate::services::raster::parse_color(v.get("fill").and_then(Value::as_str).unwrap_or("#ffffff"), op));
        paint.anti_alias = true;
        pm.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
    }
    if sw > 0.0 {
        let mut paint = Paint::default();
        paint.set_color(crate::services::raster::parse_color(v.get("stroke").and_then(Value::as_str).unwrap_or("#000000"), 1.0));
        paint.anti_alias = true;
        let stroke = Stroke { width: sw, line_join: LineJoin::Round, ..Stroke::default() };
        pm.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
    }
    Some(pm)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_shape_renders() {
        for (k, ..) in SHAPES {
            let (mut st, nums) = preset(k);
            for (key, val) in nums {
                st[key] = json!(val);
            }
            st["shapePersH"] = json!(40.0);
            st["strokeOn"] = json!(true);
            let pm = render(&st, 0.5).expect(k);
            assert!(pm.width() > 2 && pm.height() > 2, "{k}");
            assert!(pm.data().chunks(4).any(|p| p[3] > 0), "{k} vacío");
        }
    }
}

// ---------------- Panel «Formas» ----------------

/// Miniatura de una forma (textura cacheada por id).
fn thumb(ctx: &eframe::egui::Context, kind: &str) -> Option<eframe::egui::TextureHandle> {
    use eframe::egui;
    let id = egui::Id::new(("shape-thumb", kind));
    if let Some(t) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return Some(t);
    }
    let (mut st, nums) = preset(kind);
    for (k, v) in nums {
        st[k] = json!(v);
    }
    if kind == "line" {
        st["shapeH"] = json!(40.0);
    }
    let pm = render(&st, 0.25)?;
    let img = egui::ColorImage::from_rgba_premultiplied([pm.width() as usize, pm.height() as usize], pm.data());
    let tex = ctx.load_texture(format!("shape-thumb-{kind}"), img, egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, tex.clone()));
    Some(tex)
}

/// Rejilla de formas del panel de stickers: un clic añade la forma en la aguja.
pub fn panel(ui: &mut eframe::egui::Ui, app: &mut crate::app::CupApp) {
    use crate::theme;
    use eframe::egui::{self, Sense, Vec2};
    crate::panels::hint(ui, "Añade una forma y edita su relleno, borde, perspectiva y puntos en el panel de la derecha.");
    ui.add_space(6.0);
    let mut pick = None;
    crate::panels::grid(ui, SHAPES, 72.0, |ui, (id, name, _), w| {
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, w + 18.0), Sense::click());
        ui.painter().rect_filled(rect, 6.0, if resp.hovered() { theme::ELEV } else { theme::PANEL2 });
        let art = egui::Rect::from_min_size(rect.min, Vec2::splat(w)).shrink(w * 0.18);
        if let Some(t) = thumb(ui.ctx(), id) {
            let s = t.size_vec2();
            let k = (art.width() / s.x).min(art.height() / s.y);
            let r = egui::Rect::from_center_size(art.center(), s * k);
            ui.painter().image(t.id(), r, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
        }
        let label = crate::i18n::tr(name);
        ui.painter().text(egui::pos2(rect.center().x, rect.bottom() - 10.0), egui::Align2::CENTER_CENTER, label.as_ref(), egui::FontId::proportional(10.5), theme::TEXT);
        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            pick = Some(*id);
        }
    });
    if let Some(kind) = pick {
        add(app, kind);
    }
}

pub fn add(app: &mut crate::app::CupApp, kind: &str) {
    let (st, nums) = preset(kind);
    let content = st["content"].as_str().unwrap_or("■").to_string();
    let name = crate::i18n::tr(label(kind)).to_string();
    let ph = app.playhead;
    let id = app
        .mutate_project(|p| {
            let id = p.add_sticker_clip(&content, Some(4.0), Some(ph), Some(st))?;
            let mut patch = serde_json::Map::new();
            patch.insert("name".into(), json!(name));
            for (k, v) in nums {
                patch.insert(k.into(), json!(v));
            }
            p.update_clip(&id, Value::Object(patch));
            Some(id)
        })
        .flatten();
    if let Some(id) = id {
        app.editor.select(Some(id));
        app.toast(format!("{}: {}", crate::i18n::tr("Forma añadida"), crate::i18n::tr(label(kind))));
    }
}
