//! Vistas previas de los filtros: miniaturas sobre una escena de muestra (la
//! misma haya o no un clip seleccionado) y vista grande de antes/después al
//! pasar el cursor. Usan el mismo motor que el visor.

use crate::app::CupApp;
use crate::{grade, paint, theme};
use cupcraft_core::filters::{self, Filter};
use cupcraft_core::Clip;
use eframe::egui::{self, Color32, Rect, Vec2};
use std::cell::Cell;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

const TW: usize = 128;
const TH: usize = 104;
const BW: usize = 320;
const BH: usize = 200;
/// Tiempo máximo por fotograma dedicado a preparar miniaturas.
const BUDGET_MS: f64 = 7.0;

thread_local! {
    /// (fotograma de la interfaz, ms ya gastados en él).
    static SPENT: Cell<(u64, f64)> = const { Cell::new((0, 0.0)) };
}

/// ¿Queda tiempo en este fotograma para preparar otra miniatura?
pub(crate) fn budget_left(ctx: &egui::Context) -> bool {
    let n = ctx.cumulative_frame_nr();
    let (f, ms) = SPENT.get();
    f != n || ms < BUDGET_MS
}

pub(crate) fn budget_spend(ctx: &egui::Context, since: std::time::Instant) {
    let n = ctx.cumulative_frame_nr();
    let (f, ms) = SPENT.get();
    SPENT.set((n, if f == n { ms } else { 0.0 } + since.elapsed().as_secs_f64() * 1000.0));
}

/// Escena de muestra ya calculada (dibujarla cuesta más que filtrarla).
pub(crate) fn scene(kind: grade::Scene, w: usize, h: usize) -> Arc<Vec<u8>> {
    type Key = (grade::Scene, usize, usize);
    static CACHE: Mutex<Option<HashMap<Key, Arc<Vec<u8>>>>> = Mutex::new(None);
    let mut g = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    g.get_or_insert_with(HashMap::new).entry((kind, w, h)).or_insert_with(|| Arc::new(grade::scene(kind, w, h))).clone()
}

fn base(kind: grade::Scene, w: usize, h: usize) -> Vec<u8> {
    scene(kind, w, h).to_vec()
}

/// Aplica un filtro completo (color y textura) a una imagen RGBA.
pub(crate) fn apply(f: &Filter, px: &mut [u8], w: usize, h: usize, amount: f32) {
    grade::apply_direct(grade::index_of(f.key), px, amount);
    if let Some(gl) = f.gl.filter(|g| filters::is_pure_texture_gl(g)) {
        crate::services::compose::preview_gl_texture(px, w, h, gl, amount as f64);
    }
}

type Cached = (u64, egui::TextureHandle);

fn store(ctx: &egui::Context, key: egui::Id, sig: u64, w: usize, h: usize, px: &[u8]) -> egui::TextureHandle {
    let img = egui::ColorImage::from_rgba_unmultiplied([w, h], px);
    let tex = match ctx.data(|d| d.get_temp::<Cached>(key)) {
        Some((_, mut t)) => {
            t.set(img, egui::TextureOptions::LINEAR);
            t
        }
        None => ctx.load_texture(format!("filtro-{key:?}"), img, egui::TextureOptions::LINEAR),
    };
    ctx.data_mut(|d| d.insert_temp(key, (sig, tex.clone())));
    tex
}

/// Miniatura de una receta cualquiera. Si no da tiempo en este fotograma,
/// devuelve la anterior (o nada) y sigue en el siguiente.
fn thumb_with(ctx: &egui::Context, id: &str, extra_sig: u64, kind: grade::Scene, f: impl FnOnce(&mut [u8])) -> Option<egui::TextureId> {
    let key = egui::Id::new(("filtro-mini", id));
    let want = (kind as u64 * 2) ^ extra_sig.rotate_left(17);
    let old = ctx.data(|d| d.get_temp::<Cached>(key));
    if let Some((s, t)) = &old {
        if *s == want {
            return Some(t.id());
        }
    }
    if !budget_left(ctx) {
        ctx.request_repaint();
        return old.map(|(_, t)| t.id());
    }
    let t0 = std::time::Instant::now();
    let mut px = base(kind, TW, TH);
    f(&mut px);
    let t = store(ctx, key, want, TW, TH, &px);
    budget_spend(ctx, t0);
    Some(t.id())
}

pub(crate) fn thumb(ctx: &egui::Context, f: &Filter) -> Option<egui::TextureId> {
    thumb_with(ctx, f.key, 0, grade::scene_for(f.category), |px| apply(f, px, TW, TH, 1.0))
}

/// Miniatura de un filtro guardado: filtro de la línea a su intensidad + ajuste.
pub(crate) fn thumb_saved(ctx: &egui::Context, id: &str, f: Option<&Filter>, amount: f32, adj: &paint::Fx) -> Option<egui::TextureId> {
    let kind = f.map_or(grade::Scene::Portrait, |f| grade::scene_for(f.category));
    thumb_with(ctx, &format!("mio:{id}"), 1, kind, |px| {
        if let Some(f) = f {
            apply(f, px, TW, TH, amount);
        }
        for c in px.chunks_exact_mut(4) {
            let o = paint::apply_fx(Color32::from_rgb(c[0], c[1], c[2]), adj);
            c[..3].copy_from_slice(&[o.r(), o.g(), o.b()]);
        }
    })
}

fn full_uv() -> Rect {
    Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0))
}

pub(crate) fn paint_thumb(p: &egui::Painter, img: Rect, tex: Option<egui::TextureId>) {
    match tex {
        Some(t) => p.add(egui::epaint::RectShape::filled(img, 5.0, Color32::WHITE).with_texture(t, full_uv())),
        None => p.rect_filled(img, 5.0, theme::PANEL2),
    };
}

/// Vista grande: a la izquierda de la línea el original, a la derecha el
/// filtro; la línea barre sola la imagen.
pub(crate) fn big(ui: &mut egui::Ui, f: &Filter, amount: f32) {
    let ctx = ui.ctx().clone();
    let kind = grade::scene_for(f.category);
    let s = kind as u64 * 2;
    let before_key = egui::Id::new("filtro-grande-antes");
    let after_key = egui::Id::new("filtro-grande-despues");
    let cached = |key: egui::Id, want: u64| ctx.data(|d| d.get_temp::<Cached>(key)).filter(|(s, _)| *s == want).map(|(_, t)| t);
    let want = {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        (s, f.key, (amount * 100.0) as i32).hash(&mut h);
        h.finish()
    };
    let before = cached(before_key, s).unwrap_or_else(|| store(&ctx, before_key, s, BW, BH, &base(kind, BW, BH)));
    let after = cached(after_key, want).unwrap_or_else(|| {
        let mut px = base(kind, BW, BH);
        apply(f, &mut px, BW, BH, amount);
        store(&ctx, after_key, want, BW, BH, &px)
    });
    let (r, _) = ui.allocate_exact_size(Vec2::new(BW as f32, BH as f32), egui::Sense::hover());
    let p = ui.painter_at(r);
    let t = ui.input(|i| i.time) as f32;
    let k = 0.5 - 0.38 * (t * 1.1).cos();
    let x = r.left() + r.width() * k;
    p.image(after.id(), r, full_uv(), Color32::WHITE);
    p.image(
        before.id(),
        Rect::from_min_max(r.min, egui::pos2(x, r.bottom())),
        Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(k, 1.0)),
        Color32::WHITE,
    );
    p.vline(x, r.y_range(), egui::Stroke::new(1.5, Color32::WHITE));
    for (txt, al, pos) in [
        ("Antes", egui::Align2::LEFT_BOTTOM, r.left_bottom() + Vec2::new(8.0, -7.0)),
        ("Después", egui::Align2::RIGHT_BOTTOM, r.right_bottom() + Vec2::new(-8.0, -7.0)),
    ] {
        let txt = crate::i18n::tr(txt);
        p.text(pos + Vec2::splat(1.0), al, &txt, egui::FontId::proportional(11.0), Color32::from_black_alpha(190));
        p.text(pos, al, &txt, egui::FontId::proportional(11.0), Color32::WHITE);
    }
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(crate::i18n::tr(f.label)).size(12.5).strong().color(theme::TEXT));
        ui.label(egui::RichText::new(crate::i18n::tr(f.category)).size(11.0).color(theme::MUTED2));
    });
    ctx.request_repaint();
}

/// Intensidad guardada en el clip (1 si nunca se ha tocado).
pub(crate) fn amount_of(c: &Clip) -> f64 {
    if c.gl_filter.is_none() && c.lut.is_some() { c.lut_amount } else { c.gl_filter_amount }.unwrap_or(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filtro_textura_se_ve_en_la_miniatura() {
        for f in filters::FILTERS.iter().filter(|f| f.gl.is_some_and(filters::is_pure_texture_gl)) {
            let mut color = base(grade::Scene::Portrait, TW, TH);
            let mut full = color.clone();
            grade::apply_direct(grade::index_of(f.key), &mut color, 1.0);
            apply(f, &mut full, TW, TH, 1.0);
            assert_ne!(color, full, "{} no enseña su textura", f.key);
        }
    }
}
