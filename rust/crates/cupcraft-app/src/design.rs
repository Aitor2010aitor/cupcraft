//! Selector de diseño del proyecto nuevo: categoría, plantilla, calidad, FPS y creación.

use crate::app::CupApp;
use crate::dialogs::{dialog, footer};
use crate::panels::{chip, hint, primary_button, secondary_button};
use crate::paint;
use crate::theme;
use eframe::egui::{self, Color32, Rect, RichText, Sense, Stroke, StrokeKind, Vec2};
use serde_json::{json, Value};


// ----------------------------------------------------------------------
// Datos del diálogo "Nuevo proyecto" (DESIGN_CATEGORIES de la web)
// ----------------------------------------------------------------------

pub struct Design {
    pub id: &'static str,
    pub label: &'static str,
    pub ratio: &'static str,
    pub w: u32,
    pub h: u32,
}

pub const DESIGN_CATS: &[(&str, &[Design])] = &[
    (
        "YouTube",
        &[
            Design { id: "yt-video", label: "Video de YouTube", ratio: "16:9", w: 1920, h: 1080 },
            Design { id: "yt-short", label: "YouTube Shorts", ratio: "9:16", w: 1080, h: 1920 },
        ],
    ),
    (
        "Instagram",
        &[
            Design { id: "ig-reel", label: "Reel de Instagram", ratio: "9:16", w: 1080, h: 1920 },
            Design { id: "ig-story", label: "Historia de Instagram", ratio: "9:16", w: 1080, h: 1920 },
            Design { id: "ig-post", label: "Publicación cuadrada", ratio: "1:1", w: 1080, h: 1080 },
            Design { id: "ig-feed", label: "Publicación vertical", ratio: "4:5", w: 1080, h: 1350 },
        ],
    ),
    (
        "Facebook y TikTok",
        &[
            Design { id: "fb-reel", label: "Reel de Facebook", ratio: "9:16", w: 720, h: 1280 },
            Design { id: "fb-story", label: "Historia de Facebook", ratio: "9:16", w: 720, h: 1280 },
            Design { id: "tiktok", label: "TikTok", ratio: "9:16", w: 720, h: 1280 },
            Design { id: "fb-video", label: "Video de Facebook", ratio: "16:9", w: 1280, h: 720 },
        ],
    ),
    (
        "Más",
        &[
            Design { id: "snapchat", label: "Snapchat", ratio: "9:16", w: 720, h: 1280 },
            Design { id: "x", label: "X (Twitter)", ratio: "16:9", w: 1280, h: 720 },
            Design { id: "linkedin", label: "LinkedIn", ratio: "16:9", w: 1280, h: 720 },
            Design { id: "horizontal", label: "Horizontal", ratio: "16:9", w: 1280, h: 720 },
            Design { id: "square", label: "Cuadrado", ratio: "1:1", w: 1080, h: 1080 },
            Design { id: "vertical", label: "Vertical", ratio: "9:16", w: 720, h: 1280 },
            Design { id: "classic", label: "Clásico", ratio: "4:3", w: 1440, h: 1080 },
        ],
    ),
];

/// (etiqueta, lado corto)
pub const QUALITIES: &[(&str, u32)] = &[("4K", 2160), ("1440p", 1440), ("1080p", 1080), ("720p", 720)];
pub const FPS_OPTS: &[u32] = &[24, 30, 60];

// ----------------------------------------------------------------------
// Nuevo proyecto
// ----------------------------------------------------------------------

fn ratio_preview(ui: &mut egui::Ui, w: u32, h: u32, ratio: &str) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(248.0, 172.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 8.0, theme::BG);
    let inner = rect.shrink(18.0);
    let s = (inner.width() / w as f32).min(inner.height() / h as f32);
    let r = Rect::from_center_size(inner.center(), Vec2::new(w as f32 * s, h as f32 * s));
    paint::rounded_gradient(p, r, 4, Color32::from_rgb(0x1d, 0x3c, 0x40), Color32::from_rgb(0x10, 0x1c, 0x1e));
    p.rect_stroke(r, 4.0, Stroke::new(1.5, theme::ACCENT), StrokeKind::Inside);
    p.text(r.center(), egui::Align2::CENTER_CENTER, ratio, egui::FontId::proportional(14.0), theme::TEXT);
}

pub fn new_project(
    ctx: &egui::Context,
    app: &mut CupApp,
    cat: &mut usize,
    tpl: &mut usize,
    quality: &mut usize,
    fps: &mut usize,
    name: &mut String,
) -> bool {
    dialog(ctx, "new-project", "Elige el diseño de tu vídeo", 860.0, |ui| {
        // La última categoría («Personalizado») no tiene plantillas: el tamaño se escribe a mano.
        let custom_cat = DESIGN_CATS.len();
        *cat = (*cat).min(custom_cat);
        let is_custom = *cat == custom_cat;
        let size_id = egui::Id::new("np-custom-size");
        let (mut cw, mut ch) = ui.ctx().data(|d| d.get_temp::<(u32, u32)>(size_id)).unwrap_or((1920, 1080));
        if !is_custom {
            *tpl = (*tpl).min(DESIGN_CATS[*cat].1.len() - 1);
        }
        let mut create: Option<(String, String, u32, u32, u32, Value)> = None;
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 18.0;
            // Categorías
            ui.vertical(|ui| {
                ui.set_width(150.0);
                ui.label(RichText::new(crate::i18n::tr("Elegir diseño")).color(theme::MUTED).size(12.0));
                ui.add_space(4.0);
                let names: Vec<&str> = DESIGN_CATS.iter().map(|(c, _)| *c).chain(std::iter::once("Personalizado")).collect();
                for (i, c) in names.iter().enumerate() {
                    let active = *cat == i;
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(150.0, 30.0), Sense::click());
                    if active || resp.hovered() {
                        ui.painter().rect_filled(r, 6.0, if active { theme::ACCENT_SOFT } else { theme::PANEL2 });
                    }
                    ui.painter().text(
                        r.left_center() + Vec2::new(10.0, 0.0),
                        egui::Align2::LEFT_CENTER,
                        *c,
                        egui::FontId::proportional(13.0),
                        if active { theme::ACCENT } else { theme::TEXT },
                    );
                    if resp.clicked() {
                        // Se aplica al terminar el fotograma: el resto de columnas ya usan la categoría anterior.
                        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("np-pick-cat"), i));
                    }
                }
            });
            // Plantillas
            ui.vertical(|ui| {
                ui.set_width(220.0);
                if is_custom {
                    ui.label(RichText::new(crate::i18n::tr("Tamaño personalizado")).color(theme::MUTED).size(12.0));
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(crate::i18n::tr("Ancho")).size(12.0).color(theme::TEXT));
                        ui.add(egui::DragValue::new(&mut cw).range(16..=16384).suffix(" px"));
                    });
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(crate::i18n::tr("Alto")).size(12.0).color(theme::TEXT));
                        ui.add(egui::DragValue::new(&mut ch).range(16..=16384).suffix(" px"));
                    });
                    ui.add_space(4.0);
                    if secondary_button(ui, "Intercambiar").clicked() {
                        std::mem::swap(&mut cw, &mut ch);
                    }
                    ui.add_space(4.0);
                    ui.add(egui::Label::new(RichText::new(crate::i18n::tr("Escribe el ancho y el alto exactos del vídeo en píxeles.")).size(11.5).color(theme::MUTED)).wrap());
                }
                if !is_custom {
                    ui.label(RichText::new(crate::i18n::tr("Plantilla")).color(theme::MUTED).size(12.0));
                    ui.add_space(4.0);
                }
                let designs: &[Design] = if is_custom { &[] } else { DESIGN_CATS[*cat].1 };
                for (i, d) in designs.iter().enumerate() {
                    let active = *tpl == i;
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(220.0, 40.0), Sense::click());
                    let p = ui.painter();
                    p.rect_filled(r, 6.0, if active { theme::ACCENT_SOFT } else if resp.hovered() { theme::PANEL2 } else { theme::PANEL });
                    if active {
                        p.rect_stroke(r, 6.0, Stroke::new(1.0, theme::ACCENT), StrokeKind::Inside);
                    }
                    // Icono con la forma de la relación de aspecto.
                    let s = 18.0 / d.w.max(d.h) as f32;
                    let ir = Rect::from_center_size(r.left_center() + Vec2::new(18.0, 0.0), Vec2::new(d.w as f32 * s, d.h as f32 * s));
                    p.rect_stroke(ir, 2.0, Stroke::new(1.3, if active { theme::ACCENT } else { theme::MUTED }), StrokeKind::Inside);
                    p.text(r.left_top() + Vec2::new(36.0, 7.0), egui::Align2::LEFT_TOP, d.label, egui::FontId::proportional(12.5), theme::TEXT);
                    p.text(
                        r.left_top() + Vec2::new(36.0, 23.0),
                        egui::Align2::LEFT_TOP,
                        format!("{} · {}×{}", d.ratio, d.w, d.h),
                        egui::FontId::proportional(11.0),
                        theme::MUTED,
                    );
                    if resp.clicked() {
                        *tpl = i;
                    }
                    if resp.double_clicked() {
                        let (w, h) = scaled(d, QUALITIES[*quality].1);
                        create = Some((name.clone(), d.ratio.to_string(), w, h, FPS_OPTS[*fps], json!({ "id": d.id, "label": d.label })));
                    }
                    ui.add_space(4.0);
                }
            });
            // Calidad, fps y vista previa
            ui.vertical(|ui| {
                if !is_custom {
                    ui.label(RichText::new(crate::i18n::tr("Calidad")).color(theme::MUTED).size(12.0));
                    ui.horizontal(|ui| {
                        for (i, (l, _)) in QUALITIES.iter().enumerate() {
                            if chip(ui, l, *quality == i).clicked() {
                                *quality = i;
                            }
                        }
                    });
                    ui.add_space(8.0);
                }
                ui.label(RichText::new(crate::i18n::tr("Fotogramas por segundo")).color(theme::MUTED).size(12.0));
                ui.horizontal(|ui| {
                    for (i, f) in FPS_OPTS.iter().enumerate() {
                        if chip(ui, &format!("{f} fps"), *fps == i).clicked() {
                            *fps = i;
                        }
                    }
                });
                ui.add_space(8.0);
                ui.label(RichText::new(crate::i18n::tr("Vista previa")).color(theme::MUTED).size(12.0));
                let (w, h, ratio) = if is_custom {
                    (cw, ch, simple_ratio(cw, ch))
                } else {
                    let d = &DESIGN_CATS[*cat].1[*tpl];
                    let (w, h) = scaled(d, QUALITIES[*quality].1);
                    (w, h, d.ratio.to_string())
                };
                ratio_preview(ui, w, h, &ratio);
                ui.label(RichText::new(format!("{w}×{h} · {ratio}")).color(theme::TEXT).size(12.5));
                hint(ui, "La vista previa muestra la relación de aspecto del lienzo");
                ui.add_space(8.0);
                ui.label(RichText::new(crate::i18n::tr("Nombre")).color(theme::MUTED).size(12.0));
                ui.add(egui::TextEdit::singleline(name).char_limit(80).desired_width(248.0));
            });
        });
        let mut later = false;
        let mut cont = false;
        let mut cancel = false;
        footer(ui, |ui| {
            cont = primary_button(ui, "Continuar").clicked();
            later = secondary_button(ui, "Decidir más tarde").clicked();
            cancel = secondary_button(ui, "Cancelar").clicked();
        });
        ui.ctx().data_mut(|d| d.insert_temp(size_id, (cw, ch)));
        if let Some(i) = ui.ctx().data_mut(|d| d.remove_temp::<usize>(egui::Id::new("np-pick-cat"))) {
            *cat = i;
            *tpl = 0;
        }
        if cont {
            if is_custom {
                let (w, h) = (cw & !1, ch & !1);
                create = Some((name.clone(), format!("{w}:{h}"), w, h, FPS_OPTS[*fps], json!({ "id": "custom", "label": "Personalizado", "w": w, "h": h })));
            } else {
                let d = &DESIGN_CATS[*cat].1[*tpl];
                let (w, h) = scaled(d, QUALITIES[*quality].1);
                create = Some((name.clone(), d.ratio.to_string(), w, h, FPS_OPTS[*fps], json!({ "id": d.id, "label": d.label })));
            }
        }
        if later {
            create = Some((name.clone(), "16:9".to_string(), 1920, 1080, 30, json!({ "id": "later" })));
        }
        let done = create.is_some();
        if let Some((n, ratio, w, h, f, design)) = create {
            app.save_current();
            app.create_designed_project(&n, &ratio, w, h, f, design);
            app.toast("Proyecto creado");
        }
        !(done || cancel)
    })
}

/// Relación reducida (p. ej. 1920×1080 → «16:9»).
fn simple_ratio(w: u32, h: u32) -> String {
    let (mut a, mut b) = (w, h);
    while b != 0 {
        (a, b) = (b, a % b);
    }
    let g = a.max(1);
    let (rw, rh) = (w / g, h / g);
    if rw > 99 || rh > 99 { format!("{w}:{h}") } else { format!("{rw}:{rh}") }
}

/// Escala el diseño para que su lado corto coincida con la calidad elegida.
fn scaled(d: &Design, short: u32) -> (u32, u32) {
    let s = short as f64 / d.w.min(d.h) as f64;
    let even = |v: f64| ((v / 2.0).round() * 2.0) as u32;
    (even(d.w as f64 * s), even(d.h as f64 * s))
}
