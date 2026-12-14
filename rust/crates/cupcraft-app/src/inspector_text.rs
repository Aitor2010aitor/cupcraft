//! Detalles de un clip de texto (`TEXT_DETAIL_TABS` / `textDetailTabBody` de
//! `src/editor/panels.js`):
//!
//! * Texto: Básico (`textControls`) · Burbuja · Efectos
//! * Animación: Entrada · Bucle · Salida · Subtítulos
//! * Seguimiento · Texto a voz · Avatares de IA
//!
//! Todos los cambios van a `clip.text` (o a la transformación del clip) con
//! `update_clip`. Arrastrar un deslizador deja un solo paso de deshacer.

use crate::app::{CupApp, LeftView, PanelTab};
use crate::panels::{chip, grid, hint, primary_button, secondary_button, section, text_card, ANIM_SLOTS};
use crate::paint;
use crate::text_styles as cat;
use crate::theme;
use cupcraft_core::Clip;
use eframe::egui::{self, Color32, CornerRadius, Sense, Stroke, Vec2};
use serde_json::{json, Map, Value};

const TABS: &[(&str, &str, &[(&str, &str)])] = &[
    ("text", "Texto", &[("basic", "Básico"), ("bubble", "Burbuja"), ("effects", "Efectos")]),
    ("textanim", "Animación", &[("in", "Entrada"), ("loop", "Bucle"), ("out", "Salida"), ("caption", "Subtítulos")]),
    ("tracking", "Seguimiento", &[("tracking", "Seguimiento")]),
    ("tts", "Texto a voz", &[("basic", "Básico")]),
    ("avatar", "Avatares de IA", &[("basic", "Básico")]),
];

#[derive(Clone)]
struct TabState {
    tab: usize,
    subs: [usize; 5],
}

impl Default for TabState {
    fn default() -> Self {
        Self { tab: 0, subs: [0; 5] }
    }
}

/// `TEXT_DEFAULTS` de `src/herramientas/store.js`.
fn defaults() -> Value {
    json!({
        "size": 72, "weight": 800, "color": "#ffffff", "align": "center", "font": "Inter",
        "x": 0, "y": 0, "letterSpacing": 0, "lineSpacing": 1.18,
        "bold": false, "italic": false, "underline": false, "textCase": "none", "opacity": 1,
        "shadow": true, "shadowColor": "#000000", "shadowAlpha": 0.58, "shadowBlur": 0.2,
        "shadowDistance": 0.05, "shadowAngle": 90,
        "strokeColor": "#000000", "strokeWidth": 0, "strokeAlpha": 1, "strokeMode": "outer", "strokeSmoothing": 0,
        "background": "transparent", "backgroundAlpha": 1, "backgroundStyle": "rounded",
        "backgroundRadius": 0.16, "backgroundPadding": 0.22,
        "backgroundBorderColor": "#000000", "backgroundBorderWidth": 0,
        "glow": false, "glowColor": "#00e5d0", "glowBlur": 0.35,
        "curve": 0, "flipX": false, "flipY": false,
        "animation": "none", "animationPhase": "in", "animationDuration": 0.6
    })
}

/// Cambios acumulados durante un fotograma.
#[derive(Default)]
pub(crate) struct Edit {
    pub text: Map<String, Value>,
    pub clip: Map<String, Value>,
    /// Arrastre en curso: no apila historial en cada fotograma.
    pub silent: bool,
    /// Fin de arrastre: guardar en disco.
    pub save: bool,
    pub toast: Option<String>,
}

impl Edit {
    pub fn track(&mut self, r: &egui::Response) -> bool {
        if r.drag_stopped() {
            self.save = true;
        }
        if r.changed() && r.dragged() && !r.drag_started() {
            self.silent = true;
        }
        r.changed()
    }
    fn set(&mut self, key: &str, v: Value) {
        self.text.insert(key.to_string(), v);
    }
    fn merge(&mut self, patch: &Value) {
        if let Some(o) = patch.as_object() {
            for (k, v) in o {
                self.text.insert(k.clone(), v.clone());
            }
        }
    }
}

pub(crate) fn apply(app: &mut CupApp, id: &str, e: Edit) {
    if let Some(msg) = e.toast {
        app.toast(msg);
    }
    if e.text.is_empty() && e.clip.is_empty() {
        if e.save {
            app.save_current();
        }
        return;
    }
    let mut patch = e.clip;
    if !e.text.is_empty() {
        patch.insert("text".into(), Value::Object(e.text));
    }
    let patch = Value::Object(patch);
    if e.silent {
        // Solo lo que afecta al audio obliga a clonar el proyecto al motor.
        let audio = patch.as_object().is_some_and(|o| {
            o.keys().any(|k| !matches!(k.as_str(), "text" | "x" | "y" | "scale" | "rotate" | "opacity" | "fadeIn" | "fadeOut" | "filter" | "adjust" | "extra" | "keyframes" | "transition" | "transitionDuration" | "blend" | "sticker") && !k.starts_with("shape"))
        });
        app.editor.mutate_gesture(|p| p.update_clip(id, patch));
        if audio {
            app.sync_engine();
        }
        if e.save {
            app.save_current();
        }
    } else {
        app.mutate_project(|p| p.update_clip(id, patch));
        app.save_current();
    }
}

fn n(v: &Value, k: &str) -> f64 {
    paint::num_of(v, k, paint::num_of(&defaults(), k, 0.0))
}
fn s<'a>(v: &'a Value, k: &str, d: &'a str) -> &'a str {
    paint::str_of(v, k, d)
}
fn b(v: &Value, k: &str, d: bool) -> bool {
    paint::bool_of(v, k, d)
}

pub(crate) fn to_hex(c: Color32) -> String {
    format!("#{:02x}{:02x}{:02x}", c.r(), c.g(), c.b())
}

/// Fila «etiqueta ……… valor» + deslizador (`textRangeField`): el valor
/// guardado es `mostrado * factor`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn range(ui: &mut egui::Ui, e: &mut Edit, label: &str, cur: f64, min: f64, max: f64, step: f64, factor: f64, unit: &str) -> Option<f64> {
    range_ex(ui, e, label, cur, min, max, step, factor, unit, None).0
}

/// Estado del rombo de fotogramas clave de un control.
#[derive(Clone, Copy)]
pub(crate) struct KfState {
    /// La propiedad tiene fotogramas clave (está animada).
    pub animated: bool,
    /// Hay un fotograma clave justo en el cursor de reproducción.
    pub on_key: bool,
}

/// Rombo de fotogramas clave: relleno = hay uno aquí, contorno = animada,
/// gris = fija. Devuelve `true` si se pulsó.
pub(crate) fn kf_diamond(ui: &mut egui::Ui, st: KfState) -> bool {
    let (rect, r) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::click());
    let c = rect.center();
    let hot = r.hovered();
    let rad = if hot { 6.5 } else { 5.5 };
    let pts = vec![egui::pos2(c.x, c.y - rad), egui::pos2(c.x + rad, c.y), egui::pos2(c.x, c.y + rad), egui::pos2(c.x - rad, c.y)];
    let col = if st.animated { theme::ACCENT } else if hot { theme::TEXT } else { theme::MUTED };
    let fill = if st.on_key { col } else { Color32::TRANSPARENT };
    ui.painter().add(egui::Shape::convex_polygon(pts, fill, Stroke::new(1.4, col)));
    let tip = if st.on_key {
        crate::i18n::tr("Quitar fotograma clave aquí")
    } else if st.animated {
        crate::i18n::tr("Añadir fotograma clave en este instante")
    } else {
        crate::i18n::tr("Animar: crear fotograma clave en este instante")
    };
    r.on_hover_text(tip.to_string()).clicked()
}

/// Como `range`, con el rombo de fotogramas clave junto a la etiqueta.
/// Devuelve (nuevo valor, rombo pulsado).
#[allow(clippy::too_many_arguments)]
pub(crate) fn range_ex(ui: &mut egui::Ui, e: &mut Edit, label: &str, cur: f64, min: f64, max: f64, step: f64, factor: f64, unit: &str, kf: Option<KfState>) -> (Option<f64>, bool) {
    let mut shown = cur / factor;
    let mut diamond = false;
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(crate::i18n::tr(&label)).size(11.5).color(theme::MUTED));
        if let Some(st) = kf {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                diamond = kf_diamond(ui, st);
            });
        }
    });
    let r = ui.add(
        egui::Slider::new(&mut shown, min..=max)
            .step_by(step)
            .suffix(unit)
            .fixed_decimals(if step < 1.0 { 2 } else { 0 }),
    );
    (e.track(&r).then_some(shown * factor), diamond)
}

fn text_range(ui: &mut egui::Ui, e: &mut Edit, t: &Value, label: &str, key: &str, min: f64, max: f64, step: f64, factor: f64, unit: &str) {
    if let Some(v) = range(ui, e, label, n(t, key), min, max, step, factor, unit) {
        e.set(key, json!(v));
    }
}

fn color_row(ui: &mut egui::Ui, e: &mut Edit, label: &str, key: &str, cur: &str) {
    ui.horizontal(|ui| {
        let mut c = paint::hex(cur);
        if crate::color_picker::color_button(ui, &mut c).changed() {
            e.set(key, json!(to_hex(c)));
        }
        ui.label(egui::RichText::new(crate::i18n::tr(&label)).size(11.5).color(theme::MUTED));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(egui::RichText::new(crate::i18n::tr(&cur)).size(11.0).color(theme::TEXT).monospace());
        });
    });
}

pub(crate) fn switch_row(ui: &mut egui::Ui, label: &str, on: bool) -> bool {
    let mut clicked = false;
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(crate::i18n::tr(&label)).size(12.0).color(theme::TEXT));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let (rect, r) = ui.allocate_exact_size(Vec2::new(30.0, 16.0), Sense::click());
            let p = ui.painter();
            p.rect_filled(rect, 8.0, if on { theme::ACCENT } else { theme::FIELD });
            let x = if on { rect.right() - 8.0 } else { rect.left() + 8.0 };
            p.circle_filled(egui::pos2(x, rect.center().y), 6.0, if on { theme::ACCENT_INK } else { theme::MUTED });
            clicked = r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked();
        });
    });
    clicked
}

/// Grupo plegable (`<details class="tx-group">`).
pub(crate) fn group(ui: &mut egui::Ui, title: &str, open: bool, body: impl FnOnce(&mut egui::Ui)) {
    egui::CollapsingHeader::new(egui::RichText::new(crate::i18n::tr(&title)).size(12.5).color(theme::TEXT).strong())
        .id_salt(("tx-group", title))
        .default_open(open)
        .show(ui, body);
}

/// Pestañas superiores con subrayado cian (`.detail-tab`).
pub(crate) fn tab_row(ui: &mut egui::Ui, labels: &[&str], active: usize, size: f32) -> Option<usize> {
    let mut out = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        for (i, l) in labels.iter().enumerate() {
            let font = egui::FontId::proportional(size);
            let g = ui.painter().layout_no_wrap(l.to_string(), font.clone(), theme::TEXT);
            let (rect, r) = ui.allocate_exact_size(Vec2::new(g.size().x, size + 10.0), Sense::click());
            let on = i == active;
            let col = if on { theme::TEXT } else if r.hovered() { theme::TEXT } else { theme::MUTED };
            ui.painter().text(egui::pos2(rect.left(), rect.top() + 2.0), egui::Align2::LEFT_TOP, *l, font, col);
            if on {
                ui.painter().hline(rect.x_range(), rect.bottom() - 1.0, Stroke::new(2.0, theme::ACCENT));
            }
            if r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                out = Some(i);
            }
        }
    });
    out
}

pub fn show(ui: &mut egui::Ui, app: &mut CupApp, clip: &Clip) {
    let id = clip.id.clone();
    let mut text = defaults();
    if let (Some(t), Some(o)) = (text.as_object_mut(), clip.text.as_ref().and_then(Value::as_object)) {
        for (k, v) in o {
            t.insert(k.clone(), v.clone());
        }
    }

    // Cabecera: punto · nombre · chip «Texto».
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
        ui.painter().circle_filled(r.center(), 3.5, theme::ACCENT);
        let name = if clip.name.is_empty() { "Texto" } else { clip.name.as_str() };
        ui.label(egui::RichText::new(crate::i18n::tr(&name)).color(theme::TEXT).strong());
        egui::Frame::NONE
            .fill(theme::PANEL3)
            .corner_radius(CornerRadius::from(4))
            .inner_margin(egui::Margin::symmetric(6, 1))
            .show(ui, |ui| ui.label(egui::RichText::new(crate::i18n::tr("Texto")).size(10.5).color(theme::MUTED)));
    });
    ui.add_space(4.0);

    let state_id = egui::Id::new("text-detail-tabs");
    let mut st: TabState = ui.data_mut(|d| d.get_temp(state_id)).unwrap_or_default();
    let labels: Vec<&str> = TABS.iter().map(|t| t.1).collect();
    if let Some(i) = tab_row(ui, &labels, st.tab, 13.0) {
        st.tab = i;
    }
    let (tab, _, subs) = TABS[st.tab];
    if subs.len() > 1 {
        let sl: Vec<&str> = subs.iter().map(|x| x.1).collect();
        if let Some(i) = tab_row(ui, &sl, st.subs[st.tab], 12.0) {
            st.subs[st.tab] = i;
        }
    }
    let sub = subs[st.subs[st.tab].min(subs.len() - 1)].0;
    ui.data_mut(|d| d.insert_temp(state_id, st));
    ui.separator();
    ui.add_space(4.0);

    let mut e = Edit::default();
    match (tab, sub) {
        ("text", "bubble") => bubble_tab(ui, &mut e),
        ("text", "effects") => effects_tab(ui, &mut e),
        ("text", _) => basic_tab(ui, &mut e, clip, &text, app.playhead),
        ("textanim", g) => anim_tab(ui, &mut e, &text, clip, g),
        ("tracking", _) => tracking_tab(ui, &mut e, clip),
        ("tts", _) => {
            tts_tab(ui, app, &text);
        }
        _ => hint(
            ui,
            "Los avatares de IA requieren procesamiento en la nube y no están disponibles en esta versión local. El resto de opciones de texto sí funcionan sin conexión.",
        ),
    }
    apply(app, &id, e);
}

// ---------------- Texto · Básico (`textControls`) ----------------
fn basic_tab(ui: &mut egui::Ui, e: &mut Edit, clip: &Clip, t: &Value, playhead: f64) {
    section(ui, "Contenido");
    let mut content = s(t, "content", "").to_string();
    let r = ui.add(egui::TextEdit::multiline(&mut content).desired_rows(3).desired_width(f32::INFINITY).char_limit(400));
    if r.changed() {
        e.silent = true;
        e.set("content", json!(content));
    }
    if r.lost_focus() {
        e.save = true;
    }

    group(ui, "Fuente", true, |ui| {
        let font = s(t, "font", "Inter").to_string();
        if let Some(f) = crate::sysfonts::picker(ui, "tx-font", &font) {
            e.set("font", json!(f));
        }
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(crate::i18n::tr("Tamaño")).size(11.5).color(theme::MUTED));
            let mut size = n(t, "size").round();
            let r = ui.add(egui::DragValue::new(&mut size).range(8.0..=400.0).speed(1.0));
            if e.track(&r) {
                e.set("size", json!(size));
            }
            ui.label(egui::RichText::new(crate::i18n::tr("Grosor")).size(11.5).color(theme::MUTED));
            let weight = n(t, "weight") as i64;
            let wl = cat::text_weights()
                .iter()
                .find(|w| w.get("value").and_then(Value::as_i64) == Some(weight))
                .map(|w| s(w, "label", "").to_string())
                .unwrap_or_else(|| weight.to_string());
            egui::ComboBox::from_id_salt("tx-weight").selected_text(wl).show_ui(ui, |ui| {
                for w in cat::text_weights() {
                    let v = w.get("value").and_then(Value::as_i64).unwrap_or(400);
                    if ui.selectable_label(v == weight, s(w, "label", "")).clicked() {
                        e.set("weight", json!(v));
                    }
                }
            });
        });
    });

    group(ui, "Diseño", true, |ui| {
        ui.horizontal(|ui| {
            for (k, l, tip) in [("bold", "B", "Negrita"), ("italic", "I", "Cursiva"), ("underline", "U", "Subrayado")] {
                let on = b(t, k, false);
                if chip(ui, l, on).on_hover_text(tip).clicked() {
                    e.set(k, json!(!on));
                }
            }
        });
    });

    group(ui, "May./mín.", true, |ui| {
        ui.horizontal_wrapped(|ui| {
            let case = s(t, "textCase", "none");
            for c in cat::text_cases() {
                let v = s(c, "value", "");
                if chip(ui, s(c, "label", v), v == case).on_hover_text(s(c, "title", "")).clicked() {
                    e.set("textCase", json!(v));
                }
            }
        });
    });

    group(ui, "Color", true, |ui| color_row(ui, e, "Color del texto", "color", s(t, "color", "#ffffff")));

    group(ui, "Carácter y línea", true, |ui| {
        text_range(ui, e, t, "Carácter", "letterSpacing", -20.0, 60.0, 1.0, 0.01, "");
        text_range(ui, e, t, "Línea", "lineSpacing", 70.0, 220.0, 1.0, 0.01, "");
    });

    group(ui, "Alineación", true, |ui| {
        ui.horizontal_wrapped(|ui| {
            let align = s(t, "align", "center");
            for a in cat::text_aligns() {
                let v = s(a, "value", "");
                if chip(ui, s(a, "label", v), v == align).clicked() {
                    e.set("align", json!(v));
                }
            }
        });
    });

    group(ui, "Estilo preestablecido", true, |ui| {
        if secondary_button(ui, "⊘ Sin estilo").on_hover_text(crate::i18n::tr("Sin estilo (restablecer color, trazo y fondo)")).clicked() {
            e.merge(&Value::Object(crate::text_preview::clean_style()));
            e.toast = Some("Estilo de texto restablecido".into());
        }
        ui.add_space(4.0);
        style_grid(ui, e, cat::text_styles(), "Estilo");
    });

    group(ui, "Transformación", true, |ui| {
        if secondary_button(ui, "↺ Restablecer transformación").clicked() {
            e.clip.insert("scale".into(), json!(1.0));
            e.clip.insert("rotate".into(), json!(0.0));
            e.clip.insert("x".into(), json!(0.0));
            e.clip.insert("y".into(), json!(0.0));
            e.set("x", json!(0));
            e.set("y", json!(0));
        }
        if let Some(v) = range(ui, e, "Escala", clip.scale, 10.0, 400.0, 1.0, 0.01, "%") {
            e.clip.insert("scale".into(), json!(v));
        }
        crate::inspector_clip::position_row(ui, e, playhead, clip);
        crate::inspector_clip::rotate_row(ui, e, playhead, clip);
        // Alineación en el lienzo (el tamaño de la capa lo mide el visor).
        let (w, h): (f64, f64) = ui.ctx().data(|d| d.get_temp(egui::Id::new(("layer-size-pct", clip.id.clone())))).unwrap_or((0.0, 0.0));
        let modes: [(&str, &str, &str); 6] = [
            ("alignLeft", "Alinear a la izquierda", "left"),
            ("alignCenterH", "Alinear al medio", "center"),
            ("alignRight", "Alinear a la derecha", "right"),
            ("alignTop", "Alinear arriba", "top"),
            ("alignCenterV", "Alinear al centro", "middle"),
            ("alignBottom", "Alinear abajo", "bottom"),
        ];
        ui.add_space(4.0);
        egui::Frame::NONE.fill(theme::PANEL3).corner_radius(CornerRadius::from(4)).inner_margin(egui::Margin::symmetric(4, 2)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                for (i, (icon, tip, mode)) in modes.into_iter().enumerate() {
                    if i == 3 {
                        ui.add_space(4.0);
                    }
                    if crate::icons::icon_button(ui, icon, 14.0, theme::MUTED, &crate::i18n::tr(tip)).clicked() {
                        // x/y del texto se suman a x/y del clip.
                        let (cx, cy) = (clip.x, clip.y);
                        match mode {
                            "left" => e.set("x", json!((-50.0 + w / 2.0 - cx).round())),
                            "center" => e.set("x", json!((-cx).round())),
                            "right" => e.set("x", json!((50.0 - w / 2.0 - cx).round())),
                            "top" => e.set("y", json!((-50.0 + h / 2.0 - cy).round())),
                            "middle" => e.set("y", json!((-cy).round())),
                            _ => e.set("y", json!((50.0 - h / 2.0 - cy).round())),
                        }
                    }
                }
            });
        });
    });

    group(ui, "Mezcla", true, |ui| {
        text_range(ui, e, t, "Opacidad", "opacity", 0.0, 100.0, 1.0, 0.01, "%");
    });

    group(ui, "Trazo", false, |ui| {
        color_row(ui, e, "Color", "strokeColor", s(t, "strokeColor", "#000000"));
        text_range(ui, e, t, "Grosor", "strokeWidth", 0.0, 25.0, 1.0, 0.01, "");
        let mode = s(t, "strokeMode", "outer");
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(crate::i18n::tr("Posición")).size(11.5).color(theme::MUTED));
            for (v, l) in [("outer", "Fuera"), ("center", "Centro"), ("inside", "Dentro")] {
                if chip(ui, l, mode == v).clicked() {
                    e.set("strokeMode", json!(v));
                }
            }
        });
    });

    group(ui, "Fondo", false, |ui| {
        let bg = s(t, "background", "transparent");
        let has_bg = bg != "transparent" && !bg.is_empty();
        ui.horizontal(|ui| {
            let mut c = if has_bg { paint::hex(bg) } else { Color32::BLACK };
            if crate::color_picker::color_button(ui, &mut c).changed() {
                e.set("background", json!(to_hex(c)));
            }
            if secondary_button(ui, if has_bg { "Quitar fondo" } else { "Transparente" }).clicked() {
                e.set("background", json!("transparent"));
            }
        });
        text_range(ui, e, t, "Opacidad", "backgroundAlpha", 0.0, 100.0, 1.0, 0.01, "%");
        text_range(ui, e, t, "Radio", "backgroundRadius", 0.0, 50.0, 1.0, 0.01, "");
        text_range(ui, e, t, "Margen", "backgroundPadding", 0.0, 60.0, 1.0, 0.01, "");
        let style = s(t, "backgroundStyle", "rounded");
        ui.horizontal_wrapped(|ui| {
            ui.label(egui::RichText::new(crate::i18n::tr("Estilo")).size(11.5).color(theme::MUTED));
            for (v, l) in [
                ("rounded", "Redondeado"), ("square", "Recto"), ("pill", "Píldora"), ("skew", "Inclinado"), ("brush", "Brochazo"), ("line", "Por línea"),
                ("line-pill", "Píldora por línea"), ("line-skew", "Inclinado por línea"), ("line-brush", "Brochazo por línea"), ("half", "Subrayado grueso"), ("band", "Banda"),
            ] {
                if chip(ui, l, style == v).clicked() {
                    e.set("backgroundStyle", json!(v));
                }
            }
        });
        color_row(ui, e, "Borde", "backgroundBorderColor", s(t, "backgroundBorderColor", "#000000"));
        text_range(ui, e, t, "Grosor del borde", "backgroundBorderWidth", 0.0, 5.0, 1.0, 0.01, "");
    });

    group(ui, "Brillo", false, |ui| {
        let on = b(t, "glow", false);
        if switch_row(ui, "Resplandor", on) {
            e.set("glow", json!(!on));
        }
        color_row(ui, e, "Color", "glowColor", s(t, "glowColor", "#00e5d0"));
        text_range(ui, e, t, "Intensidad", "glowBlur", 0.0, 120.0, 1.0, 0.01, "");
    });

    pro_groups(ui, e, t);

    group(ui, "Sombra", false, |ui| {
        let on = b(t, "shadow", true);
        if switch_row(ui, "Sombra", on) {
            e.set("shadow", json!(!on));
        }
        color_row(ui, e, "Color", "shadowColor", s(t, "shadowColor", "#000000"));
        text_range(ui, e, t, "Distancia", "shadowDistance", 0.0, 30.0, 1.0, 0.01, "");
        text_range(ui, e, t, "Ángulo", "shadowAngle", -180.0, 180.0, 1.0, 1.0, "°");
        text_range(ui, e, t, "Desenfoque", "shadowBlur", 0.0, 80.0, 1.0, 0.01, "");
        text_range(ui, e, t, "Opacidad", "shadowAlpha", 0.0, 100.0, 1.0, 0.01, "%");
    });

    group(ui, "Curva", false, |ui| {
        text_range(ui, e, t, "Curva", "curve", -100.0, 100.0, 1.0, 1.0, "");
        hint(ui, "Valores positivos curvan el texto hacia arriba; negativos, hacia abajo.");
    });

    group(ui, "Animación", true, |ui| {
        for (phase, label, key, dur) in ANIM_SLOTS {
            let cur = s(t, key, "none").to_string();
            let list: Vec<&Value> = cat::text_animations().iter().filter(|a| s(a, "phase", "in") == phase).collect();
            let cur_label = list.iter().find(|a| s(a, "id", "") == cur).map(|a| crate::i18n::tr(s(a, "label", "")).to_string());
            let on = cur_label.is_some();
            ui.label(egui::RichText::new(crate::i18n::tr(label)).size(11.5).color(theme::MUTED));
            let shown = cur_label.unwrap_or_else(|| crate::i18n::tr("Sin animación").to_string());
            egui::ComboBox::from_id_salt(("tx-anim", phase)).width(ui.available_width() - 8.0).selected_text(shown).show_ui(ui, |ui| {
                if ui.selectable_label(!on, crate::i18n::tr("Sin animación")).clicked() {
                    e.set(key, json!("none"));
                }
                for a in &list {
                    if ui.selectable_label(cur == s(a, "id", ""), crate::i18n::tr(s(a, "label", ""))).clicked() {
                        e.merge(&crate::inspector::anim_patch(a));
                    }
                }
            });
            if on {
                text_range(ui, e, t, "Duración", dur, 0.1, 3.0, 0.05, 1.0, "s");
            }
        }
    });

    ui.add_space(6.0);
    if secondary_button(ui, "↺ Restablecer estilo de texto").clicked() {
        e.merge(&Value::Object(crate::text_preview::clean_style()));
        e.merge(&json!({ "animationLoop": "none", "animationOut": "none" }));
        let mut d = defaults();
        if let Some(o) = d.as_object_mut() {
            // Se conservan el contenido y la posición.
            o.remove("x");
            o.remove("y");
        }
        e.merge(&d);
        e.toast = Some("Estilo de texto restablecido".into());
    }
}

/// Ajustes finos del motor de texto: degradado, textura, volumen, eco…
fn pro_groups(ui: &mut egui::Ui, e: &mut Edit, t: &Value) {
    let z = |k: &str, d: f64| paint::num_of(t, k, d);
    group(ui, "Degradado y textura", false, |ui| {
        let stops: Vec<String> = t.get("gradient").and_then(Value::as_array).map(|a| a.iter().filter_map(|c| c.as_str().map(String::from)).collect()).unwrap_or_default();
        let on = stops.len() > 1;
        if switch_row(ui, "Degradado", on) {
            e.set("gradient", if on { Value::Null } else { json!(["#ffe259", "#ff5f6d"]) });
        }
        if on {
            ui.horizontal_wrapped(|ui| {
                for (i, c) in stops.iter().enumerate() {
                    let mut col = paint::hex(c);
                    if crate::color_picker::color_button(ui, &mut col).changed() {
                        let mut v = stops.clone();
                        v[i] = to_hex(col);
                        e.set("gradient", json!(v));
                    }
                }
                if stops.len() < 5 && chip(ui, "+", false).clicked() {
                    let mut v = stops.clone();
                    v.push("#ffffff".into());
                    e.set("gradient", json!(v));
                }
                if stops.len() > 2 && chip(ui, "−", false).clicked() {
                    e.set("gradient", json!(stops[..stops.len() - 1]));
                }
            });
            if let Some(v) = range(ui, e, "Ángulo", z("gradientAngle", 90.0), 0.0, 360.0, 1.0, 1.0, "°") {
                e.set("gradientAngle", json!(v));
            }
        }
        let tex = s(t, "texture", "").to_string();
        ui.label(egui::RichText::new(crate::i18n::tr("Textura")).size(11.5).color(theme::MUTED));
        ui.horizontal_wrapped(|ui| {
            if chip(ui, "Ninguna", tex.is_empty()).clicked() {
                e.set("texture", Value::Null);
            }
            for (v, l) in TEXTURES {
                if chip(ui, l, tex == *v).clicked() {
                    e.set("texture", json!(v));
                }
            }
        });
        if !tex.is_empty() {
            color_row(ui, e, "Color de la textura", "textureColor", s(t, "textureColor", "#ffffff"));
        }
    });

    group(ui, "Volumen 3D", false, |ui| {
        if let Some(v) = range(ui, e, "Profundidad", z("extrudeDepth", 0.0), 0.0, 60.0, 1.0, 0.01, "") {
            e.set("extrudeDepth", json!(v));
        }
        if z("extrudeDepth", 0.0) > 0.0 {
            if let Some(v) = range(ui, e, "Ángulo", z("extrudeAngle", 45.0), -180.0, 180.0, 1.0, 1.0, "°") {
                e.set("extrudeAngle", json!(v));
            }
            color_row(ui, e, "Color del volumen", "extrudeColor", s(t, "extrudeColor", "#000000"));
        }
        if let Some(v) = range(ui, e, "Relieve", z("bevel", 0.0), 0.0, 100.0, 1.0, 0.01, "") {
            e.set("bevel", json!(v));
        }
    });

    group(ui, "Eco, estela y RGB", false, |ui| {
        if let Some(v) = range(ui, e, "Copias", z("echo", 0.0), 0.0, 8.0, 1.0, 1.0, "") {
            e.set("echo", json!(v.round() as i64));
        }
        if z("echo", 0.0) > 0.0 {
            if let Some(v) = range(ui, e, "Distancia", z("echoDistance", 0.18), 0.0, 60.0, 1.0, 0.01, "") {
                e.set("echoDistance", json!(v));
            }
            if let Some(v) = range(ui, e, "Dirección", z("echoAngle", 90.0), -180.0, 180.0, 1.0, 1.0, "°") {
                e.set("echoAngle", json!(v));
            }
            color_row(ui, e, "Color del eco", "echoColor", s(t, "echoColor", s(t, "color", "#ffffff")));
        }
        if let Some(v) = range(ui, e, "Estela", z("smear", 0.0), 0.0, 100.0, 1.0, 0.01, "") {
            e.set("smear", json!(v));
        }
        if let Some(v) = range(ui, e, "Separación RGB", z("chroma", 0.0), 0.0, 20.0, 1.0, 0.01, "") {
            e.set("chroma", json!(v));
        }
    });

    group(ui, "Adornos", false, |ui| {
        let cur = s(t, "decor", "").to_string();
        ui.horizontal_wrapped(|ui| {
            if chip(ui, "Ninguno", cur.is_empty()).clicked() {
                e.set("decor", Value::Null);
            }
            for (v, l) in [("sparkle", "Destellos"), ("hearts", "Corazones"), ("stars", "Estrellas"), ("bubbles", "Burbujas"), ("confetti", "Confeti"), ("snow", "Nieve"), ("bolts", "Rayos"), ("rays", "Resplandor")] {
                if chip(ui, l, cur == v).clicked() {
                    e.set("decor", json!(v));
                }
            }
        });
        if !cur.is_empty() {
            color_row(ui, e, "Color", "decorColor", s(t, "decorColor", "#ffffff"));
        }
    });
}

const TEXTURES: &[(&str, &str)] = &[
    ("glitter", "Purpurina"), ("metal", "Metal"), ("holo", "Holográfico"), ("fire", "Fuego"), ("ice", "Hielo"), ("water", "Agua"), ("marble", "Mármol"), ("grunge", "Gastado"),
    ("chalk", "Tiza"), ("sketch", "Boceto"), ("stripes", "Rayas"), ("lines", "Líneas"), ("dots", "Puntos"), ("halftone", "Semitono"), ("checker", "Ajedrez"), ("camo", "Camuflaje"),
    ("zebra", "Cebra"), ("leopard", "Leopardo"),
];

/// Cuadrícula de muestras «Aa» (`.tx-style-grid`).
fn style_grid(ui: &mut egui::Ui, e: &mut Edit, list: &[Value], what: &str) {
    let mut clicked: Option<(String, Value)> = None;
    let mut cats: Vec<String> = Vec::new();
    for v in list {
        let c = s(v, "cat", "");
        if !c.is_empty() && !cats.iter().any(|x| x == c) {
            cats.push(c.to_string());
        }
    }
    let cid = egui::Id::new(("insp-cat", what));
    let mut cur: String = ui.data_mut(|d| d.get_temp(cid)).unwrap_or_default();
    if !cats.is_empty() {
        ui.horizontal_wrapped(|ui| {
            if chip(ui, "Todo", cur.is_empty()).clicked() {
                cur.clear();
            }
            for c in &cats {
                if chip(ui, c, &cur == c).clicked() {
                    cur = c.clone();
                }
            }
        });
        ui.data_mut(|d| d.insert_temp(cid, cur.clone()));
    }
    let items: Vec<&Value> = list.iter().filter(|v| cur.is_empty() || s(v, "cat", "") == cur).collect();
    let bubble = what == "Burbuja";
    let fallback = if bubble { "Aa" } else { "ARTE" };
    grid(ui, &items, 84.0, |ui, v, w| {
        let label = s(v, "label", "").to_string();
        let patch = v.get("patch").cloned().unwrap_or(json!({}));
        if text_card(ui, w, &label, s(v, "sample", fallback), &patch, false).on_hover_text(&label).clicked() {
            clicked = Some((label, patch));
        }
    });
    if let Some((label, patch)) = clicked {
        e.merge(&if bubble { crate::panels::bubble_patch(&patch) } else { crate::text_preview::style_patch(&patch) });
        e.toast = Some(format!("{what} “{label}” aplicado"));
    }
}

fn bubble_tab(ui: &mut egui::Ui, e: &mut Edit) {
    hint(ui, "Elige una burbuja: se aplica al texto seleccionado.");
    ui.add_space(4.0);
    style_grid(ui, e, cat::text_bubbles(), "Burbuja");
    ui.add_space(4.0);
    hint(ui, "También puedes ajustar fondo, borde y radio en Básico → Fondo.");
}

fn effects_tab(ui: &mut egui::Ui, e: &mut Edit) {
    hint(ui, "Efectos que se aplican al texto seleccionado.");
    ui.add_space(4.0);
    style_grid(ui, e, cat::text_effects(), "Efecto");
    section(ui, "Estilo preestablecido");
    style_grid(ui, e, cat::text_styles(), "Estilo");
}

// ---------------- Animación ----------------
fn anim_tab(ui: &mut egui::Ui, e: &mut Edit, t: &Value, clip: &Clip, group_id: &str) {
    if group_id == "caption" {
        karaoke_tab(ui, e, t, clip);
        return;
    }
    let slot = ANIM_SLOTS.iter().position(|a| a.0 == group_id).unwrap_or(0);
    let (_, label, key, dur) = ANIM_SLOTS[slot];
    if secondary_button(ui, "↺ Quitar todas las animaciones").clicked() {
        e.merge(&json!({ "animation": "none", "animationLoop": "none", "animationOut": "none" }));
        e.toast = Some("Animación eliminada".into());
    }
    if !matches!(s(t, key, "none"), "none" | "") {
        text_range(ui, e, t, "Duración", dur, 0.1, 3.0, 0.05, 1.0, "s");
    }
    section(ui, label);
    hint(ui, "Entrada, bucle y salida se pueden combinar.");
    ui.add_space(4.0);
    if let Some(p) = crate::panels::anim_grid(ui, t, slot) {
        e.merge(&p);
        e.toast = Some("Animación de texto aplicada".into());
    }
}

/// Resalte palabra a palabra del texto seleccionado.
fn karaoke_tab(ui: &mut egui::Ui, e: &mut Edit, t: &Value, clip: &Clip) {
    let kara = t.get("karaoke").filter(|k| k.is_object());
    let mode = kara.map(|k| s(k, "mode", "color").to_string());
    let color = kara.map(|k| s(k, "color", "#ffe600").to_string()).unwrap_or_else(|| "#ffe600".into());
    hint(ui, "La palabra que se dice se resalta a medida que avanza.");
    let mut c = paint::hex(&color);
    let mut set: Option<(String, String)> = None;
    ui.horizontal(|ui| {
        if crate::color_picker::color_button(ui, &mut c).changed() {
            set = Some((mode.clone().unwrap_or_else(|| "color".into()), to_hex(c)));
        }
        ui.label(egui::RichText::new(crate::i18n::tr("Color del resalte")).size(11.5).color(theme::MUTED));
        if mode.is_some() && secondary_button(ui, "Quitar").clicked() {
            e.set("karaoke", Value::Null);
        }
    });
    ui.add_space(4.0);
    // La muestra lleva el estilo del propio texto, con tres palabras.
    let mut look = t.clone();
    if let Some(o) = look.as_object_mut() {
        for k in ["animation", "animationLoop", "animationOut", "opacity"] {
            o.remove(k);
        }
    }
    grid(ui, crate::karaoke::MODES, 110.0, |ui, (id, label), w| {
        let (img, r) = crate::panels::card(ui, w, w * 0.5, label, mode.as_deref() == Some(*id));
        if ui.is_rect_visible(img) {
            let k = json!({ "mode": id, "color": color });
            let v = crate::text_preview::caption_sample(&look, Some(&k), "Hay una avispa");
            crate::text_preview::paint(ui, img.shrink(5.0), &v, r.hovered(), 0.95, 2.0);
        }
        if r.clicked() {
            set = Some((id.to_string(), color.clone()));
        }
    });
    if let Some((m, c)) = set {
        e.set("karaoke", json!({ "mode": m, "color": c }));
        if !t.get("words").is_some_and(Value::is_array) {
            e.set("words", json!(crate::karaoke::even_words(s(t, "content", ""), clip.duration)));
        }
    }
}

// ---------------- Seguimiento ----------------
fn tracking_tab(ui: &mut egui::Ui, e: &mut Edit, clip: &Clip) {
    let x = |k: &str, d: f64| clip.extra.get(k).and_then(Value::as_f64).unwrap_or(d);
    let tracking = clip.extra.get("textTracking").and_then(Value::as_str).unwrap_or("none").to_string();
    section(ui, "Tipo de seguimiento");
    ui.horizontal_wrapped(|ui| {
        for (v, l) in [("none", "Ninguno"), ("direction", "Dirección"), ("object", "Seguir objeto")] {
            if chip(ui, l, tracking == v).clicked() {
                e.clip.insert("textTracking".into(), json!(v));
            }
        }
    });
    if tracking != "none" {
        if let Some(v) = range(ui, e, "Dirección", x("textTrackAngle", 0.0).round(), -180.0, 180.0, 1.0, 1.0, "°") {
            e.clip.insert("textTrackAngle".into(), json!(v));
        }
        if let Some(v) = range(ui, e, "Escala", x("textTrackScale", 1.0), 10.0, 400.0, 1.0, 0.01, "%") {
            e.clip.insert("textTrackScale".into(), json!(v));
        }
        if let Some(v) = range(ui, e, "Distancia", x("textTrackDistance", 0.0).round(), -100.0, 100.0, 1.0, 1.0, "%") {
            e.clip.insert("textTrackDistance".into(), json!(v));
        }
    }
    ui.add_space(4.0);
    hint(ui, "El seguimiento automático de CapCut usa la nube. Aquí el texto se coloca y se anima en local con fotogramas clave.");
}

// ---------------- Texto a voz ----------------
fn tts_tab(ui: &mut egui::Ui, app: &mut CupApp, t: &Value) {
    section(ui, "Texto del clip");
    let mut content = s(t, "content", "").to_string();
    ui.add(egui::TextEdit::multiline(&mut content).desired_rows(4).desired_width(f32::INFINITY).interactive(false));
    ui.add_space(4.0);
    let label = if app.tts_busy { "Generando…" } else { "▶ Generar voz con este texto" };
    if primary_button(ui, label).clicked() && !app.tts_busy {
        app.tts_text = content;
        app.generate_tts();
    }
    if secondary_button(ui, "🎤 Abrir Texto a voz completo").clicked() {
        app.left_view = LeftView::Media;
        app.panel_tab = PanelTab::Text;
        app.text_tab = 3;
    }
    ui.add_space(4.0);
    hint(ui, "El panel izquierdo «Texto → Texto a voz» genera audio con Piper en local y con las voces instaladas en Windows.");
}
