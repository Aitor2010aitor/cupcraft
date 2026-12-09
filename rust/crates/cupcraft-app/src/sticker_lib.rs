//! Stickers de imagen incluidos en el programa (PNG 3D y GIF animados, ver
//! `sticker_data.rs`): miniaturas del panel y alta en el proyecto como clip de
//! imagen en una pista de superposición.

use crate::app::CupApp;
use crate::services::media;
use crate::sticker_data::{StickerAsset, STICKERS};
use eframe::egui;
use image::AnimationDecoder;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Lado de las miniaturas animadas del panel (los fotogramas se reducen para
/// no ocupar memoria de más: el GIF original es de 160 px).
const ANIM_THUMB: u32 = 64;

enum Thumb {
    Still(egui::TextureHandle),
    Anim { tex: egui::TextureHandle, frames: Vec<egui::ColorImage>, ends: Vec<f64>, total: f64, shown: usize },
}

static THUMBS: Mutex<Option<HashMap<&'static str, Thumb>>> = Mutex::new(None);

pub fn display_name(s: &StickerAsset) -> &'static str {
    if crate::i18n::current_code() == "es" {
        s.name
    } else {
        s.en
    }
}

pub fn by_cat(cat: &str) -> impl Iterator<Item = &'static StickerAsset> + '_ {
    // Primero los animados, luego los estáticos (el orden del catálogo se respeta).
    let anim = STICKERS.iter().filter(move |s| s.cat == cat && s.animated);
    let still = STICKERS.iter().filter(move |s| s.cat == cat && !s.animated);
    anim.chain(still)
}

// ----------------------------------------------------------------------
// Mis stickers: imágenes del usuario en su carpeta de datos
// ----------------------------------------------------------------------

/// Categoría de los stickers propios del usuario.
pub const USER_CAT: &str = "mis";
const USER_EXTS: &[&str] = &["png", "gif", "webp", "jpg", "jpeg"];
/// Tamaño máximo de un sticker propio (los más grandes no se cargan).
const USER_MAX_BYTES: u64 = 25 * 1024 * 1024;

/// Carpeta de «Mis stickers» (`<datos>/stickers`).
pub fn user_dir() -> PathBuf {
    crate::app::app_dir().join("stickers")
}

struct UserCache {
    /// Ruta, tamaño y fecha → sticker ya cargado (no se vuelve a leer).
    known: HashMap<(PathBuf, u64, Option<std::time::SystemTime>), &'static StickerAsset>,
    list: Vec<&'static StickerAsset>,
}

static USER: Mutex<Option<UserCache>> = Mutex::new(None);

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

fn is_animated_gif(bytes: &[u8]) -> bool {
    image::codecs::gif::GifDecoder::new(std::io::Cursor::new(bytes)).map(|d| d.into_frames().take(2).count() > 1).unwrap_or(false)
}

fn load_user_sticker(path: &Path, len: u64) -> Option<&'static StickerAsset> {
    let bytes = std::fs::read(path).ok()?;
    image::guess_format(&bytes).ok()?;
    let stem = path.file_stem()?.to_string_lossy().to_string();
    let file = path.file_name()?.to_string_lossy().to_lowercase();
    let animated = is_animated_gif(&bytes);
    let name = leak(stem.clone());
    Some(Box::leak(Box::new(StickerAsset {
        id: leak(format!("u_{len}_{file}")),
        cat: USER_CAT,
        name,
        en: name,
        tags: leak(stem.to_lowercase()),
        animated,
        alias: false,
        bytes: Box::leak(bytes.into_boxed_slice()),
    })))
}

/// Vuelve a leer la carpeta de «Mis stickers» (solo carga lo nuevo o cambiado).
pub fn reload_user_stickers() {
    let mut files: Vec<(PathBuf, u64, Option<std::time::SystemTime>)> = std::fs::read_dir(user_dir())
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let path = e.path();
            let ext = path.extension()?.to_string_lossy().to_lowercase();
            let meta = e.metadata().ok()?;
            (meta.is_file() && USER_EXTS.contains(&ext.as_str()) && meta.len() <= USER_MAX_BYTES).then(|| (path, meta.len(), meta.modified().ok()))
        })
        .collect();
    files.sort_by_key(|(p, ..)| p.file_name().map(|n| n.to_string_lossy().to_lowercase()));
    let Ok(mut guard) = USER.lock() else { return };
    let cache = guard.get_or_insert_with(|| UserCache { known: HashMap::new(), list: Vec::new() });
    cache.list.clear();
    for key in files {
        let s = match cache.known.get(&key) {
            Some(s) => Some(*s),
            None => load_user_sticker(&key.0, key.1),
        };
        if let Some(s) = s {
            cache.known.insert(key, s);
            cache.list.push(s);
        }
    }
}

/// Stickers propios del usuario (se leen la primera vez que se piden).
pub fn user_stickers() -> Vec<&'static StickerAsset> {
    let loaded = USER.lock().map(|g| g.is_some()).unwrap_or(true);
    if !loaded {
        reload_user_stickers();
    }
    USER.lock().ok().and_then(|g| g.as_ref().map(|c| c.list.clone())).unwrap_or_default()
}

/// Copia las imágenes elegidas a «Mis stickers» (sin pisar archivos con el
/// mismo nombre) y devuelve cuántas se copiaron.
pub fn import_user_stickers(files: &[PathBuf]) -> std::io::Result<usize> {
    let dir = user_dir();
    std::fs::create_dir_all(&dir)?;
    let mut n = 0;
    for f in files {
        let Some(ext) = f.extension().map(|e| e.to_string_lossy().to_lowercase()) else { continue };
        if !USER_EXTS.contains(&ext.as_str()) {
            continue;
        }
        let stem = f.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "sticker".into());
        let mut dst = dir.join(format!("{stem}.{ext}"));
        let mut i = 2;
        while dst.exists() {
            dst = dir.join(format!("{stem} ({i}).{ext}"));
            i += 1;
        }
        std::fs::copy(f, &dst)?;
        n += 1;
    }
    reload_user_stickers();
    Ok(n)
}

/// Abre la carpeta de «Mis stickers» en el explorador del sistema.
pub fn open_user_dir() {
    let dir = user_dir();
    let _ = std::fs::create_dir_all(&dir);
    #[cfg(target_os = "windows")]
    let cmd = "explorer";
    #[cfg(target_os = "macos")]
    let cmd = "open";
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let cmd = "xdg-open";
    let _ = std::process::Command::new(cmd).arg(dir).spawn();
}

pub fn matches(s: &StickerAsset, q: &str) -> bool {
    let q = q.trim().to_lowercase();
    q.is_empty()
        || s.name.to_lowercase().contains(&q)
        || s.en.to_lowercase().contains(&q)
        || s.tags.contains(&q)
}

/// Lado máximo de las miniaturas estáticas (con más de 1600 stickers, a
/// tamaño completo ocuparían demasiada memoria de vídeo).
const STILL_THUMB: u32 = 96;

/// Tamaño que cabe en un cuadrado de `max` manteniendo la proporción.
fn fit(w: u32, h: u32, max: u32) -> (u32, u32) {
    if w <= max && h <= max {
        return (w.max(1), h.max(1));
    }
    let k = max as f32 / w.max(h) as f32;
    (((w as f32 * k).round() as u32).max(1), ((h as f32 * k).round() as u32).max(1))
}

fn decode_still(bytes: &[u8]) -> Option<egui::ColorImage> {
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let (w, h) = fit(img.width(), img.height(), STILL_THUMB);
    let img = if (w, h) == img.dimensions() { img } else { image::imageops::resize(&img, w, h, image::imageops::FilterType::Triangle) };
    Some(egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], img.as_raw()))
}

fn decode_anim(bytes: &[u8]) -> Option<(Vec<egui::ColorImage>, Vec<f64>, f64)> {
    let dec = image::codecs::gif::GifDecoder::new(std::io::Cursor::new(bytes)).ok()?;
    let (mut frames, mut ends, mut acc) = (Vec::new(), Vec::new(), 0.0);
    for f in dec.into_frames().take(400) {
        let f = f.ok()?;
        let (n, d) = f.delay().numer_denom_ms();
        let mut delay = if d == 0 { 0.1 } else { n as f64 / d as f64 / 1000.0 };
        if delay < 0.02 {
            delay = 0.1;
        }
        acc += delay;
        let (w, h) = fit(f.buffer().width(), f.buffer().height(), ANIM_THUMB);
        let small = image::imageops::resize(f.buffer(), w, h, image::imageops::FilterType::Triangle);
        frames.push(egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], small.as_raw()));
        ends.push(acc);
    }
    if frames.is_empty() {
        return None;
    }
    Some((frames, ends, acc))
}

/// Pinta la miniatura del sticker en `rect`. `budget` limita cuántas
/// miniaturas nuevas se decodifican por fotograma (la primera visita a una
/// categoría no congela la interfaz); devuelve `false` si aún no está lista.
pub fn paint_thumb(ui: &egui::Ui, rect: egui::Rect, s: &'static StickerAsset, budget: &mut usize) -> bool {
    let ctx = ui.ctx();
    let Ok(mut guard) = THUMBS.lock() else { return false };
    let map = guard.get_or_insert_with(HashMap::new);
    if !map.contains_key(s.id) {
        if *budget == 0 {
            ctx.request_repaint();
            return false;
        }
        *budget -= 1;
        let opts = egui::TextureOptions::LINEAR;
        let thumb = if s.animated {
            decode_anim(s.bytes).map(|(frames, ends, total)| Thumb::Anim {
                tex: ctx.load_texture(format!("stk-{}", s.id), frames[0].clone(), opts),
                frames,
                ends,
                total,
                shown: 0,
            })
        } else {
            decode_still(s.bytes).map(|img| Thumb::Still(ctx.load_texture(format!("stk-{}", s.id), img, opts)))
        };
        let Some(thumb) = thumb else { return false };
        map.insert(s.id, thumb);
    }
    let Some(thumb) = map.get_mut(s.id) else { return false };
    let tex = match thumb {
        Thumb::Still(tex) => tex,
        Thumb::Anim { tex, frames, ends, total, shown } => {
            let t = if *total > 0.0 { ctx.input(|i| i.time) % *total } else { 0.0 };
            let idx = ends.iter().position(|&e| t < e).unwrap_or(frames.len() - 1);
            if idx != *shown {
                tex.set(frames[idx].clone(), egui::TextureOptions::LINEAR);
                *shown = idx;
            }
            ctx.request_repaint_after(std::time::Duration::from_millis(60));
            tex
        }
    };
    // Encaja la imagen en el hueco sin deformarla (flechas y textos no son cuadrados).
    let [tw, th] = tex.size();
    let k = (rect.width() / tw.max(1) as f32).min(rect.height() / th.max(1) as f32);
    let dst = egui::Rect::from_center_size(rect.center(), egui::vec2(tw as f32 * k, th as f32 * k));
    let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
    ui.painter().image(tex.id(), dst, uv, egui::Color32::WHITE);
    true
}

impl CupApp {
    /// Añade un sticker de imagen en el cabezal, en una pista de superposición
    /// libre. El archivo se importa una sola vez por proyecto.
    pub fn add_image_sticker(&mut self, s: &'static StickerAsset) {
        if self.editor.project().is_none() {
            return;
        }
        let ext = match image::guess_format(s.bytes) {
            Ok(image::ImageFormat::Gif) => "gif",
            Ok(image::ImageFormat::Jpeg) => "jpg",
            Ok(image::ImageFormat::WebP) => "webp",
            Ok(image::ImageFormat::Bmp) => "bmp",
            _ => "png",
        };
        let file_name = format!("Sticker - {}.{ext}", display_name(s));
        let existing = self.editor.project().and_then(|p| {
            p.media
                .iter()
                .find(|m| m.extra.get("sticker").and_then(|v| v.as_str()) == Some(s.id) || m.name.as_deref() == Some(file_name.as_str()))
                .map(|m| m.id.clone())
        });
        let media_id = match existing {
            Some(id) => id,
            None => match media::import_bytes(self.store.as_mut(), &file_name, ext, s.bytes.to_vec()) {
                Ok(mut m) => {
                    m.extra.insert("sticker".into(), serde_json::json!(s.id));
                    let id = m.id.clone();
                    self.mutate_project(|p| p.media.push(m));
                    id
                }
                Err(e) => {
                    self.toast_error(e);
                    return;
                }
            },
        };
        let ph = self.playhead;
        let name = display_name(s).to_string();
        let id = self
            .mutate_project(|p| {
                let id = p.add_overlay_media_clip(cupcraft_core::ClipKind::Image, name.clone(), 3.0, ph, Some(media_id))?;
                // El medio se ajusta al lienzo: a escala 0.4 queda del tamaño de un sticker.
                p.update_clip(&id, serde_json::json!({ "scale": 0.4 }));
                Some(id)
            })
            .flatten();
        if let Some(id) = id {
            self.editor.select(Some(id));
            self.save_current();
            self.toast(format!("Sticker añadido {name}"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn todos_los_stickers_se_decodifican() {
        for s in STICKERS {
            if s.animated {
                let (frames, _, total) = decode_anim(s.bytes).unwrap_or_else(|| panic!("{} no decodifica", s.id));
                assert!(frames.len() > 1 && total > 0.0, "{} no está animado", s.id);
            } else {
                assert!(decode_still(s.bytes).is_some(), "{} no decodifica", s.id);
            }
        }
        assert!(!crate::sticker_data::STICKER_CATS.iter().any(|(c, _)| *c == USER_CAT));
        assert!(crate::sticker_data::STICKER_CATS.iter().all(|(c, _)| by_cat(c).count() > 0));
    }

    #[test]
    fn sticker_propio_se_carga() {
        let dir = std::env::temp_dir().join(format!("cupcraft-stk-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let png = dir.join("mi meme.png");
        image::RgbaImage::from_pixel(40, 20, image::Rgba([255, 0, 0, 255])).save(&png).unwrap();
        let s = load_user_sticker(&png, 1).expect("se carga");
        assert_eq!(s.name, "mi meme");
        assert!(!s.animated && decode_still(s.bytes).is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn sticker_va_a_superposicion_libre() {
        let mut p = cupcraft_core::Project::new("t");
        let a = p.add_overlay_media_clip(cupcraft_core::ClipKind::Image, "a", 3.0, 1.0, None).unwrap();
        let b = p.add_overlay_media_clip(cupcraft_core::ClipKind::Image, "b", 3.0, 2.0, None).unwrap();
        let ta = p.find_clip(&a).unwrap().0.id.clone();
        let tb = p.find_clip(&b).unwrap().0.id.clone();
        assert_ne!(ta, tb, "si se solapan, va a otra pista");
        assert_eq!(p.find_clip(&b).unwrap().1.start, 2.0);
    }
}
