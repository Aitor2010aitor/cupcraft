//! Panel de recursos del editor (las 10 pestañas de `panels.js` /
//! `capcut-panels.js`): Archivos, Audio, Texto, Stickers, Efectos,
//! Transiciones, Subtítulos, Filtros, Ajuste y Plantillas. Todo nativo (egui).

use crate::app::{CupApp, Modal, PanelTab};
use crate::format::{format_bytes, format_time};
use crate::icons;
use crate::paint;
use crate::text_styles as cat;
use crate::theme;
use cupcraft_core::{filters, ClipKind, Project, TrackType};
use eframe::egui::{self, Color32, CornerRadius, Rect, Sense, Stroke, StrokeKind, Vec2};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Mutex;

// ----------------------------------------------------------------------
// Catálogos (copiados de la versión web)
// ----------------------------------------------------------------------

pub const STICKER_GROUPS: &[(&str, &[&str])] = &[
    ("Expresiones", &["😀", "😂", "🥹", "😍", "🤩", "😎", "🥳", "😭", "😱", "🤔", "😴", "🤯", "😇", "🫶", "❤️", "💔", "🔥", "✨", "💯", "👍"]),
    ("Naturaleza", &["🌸", "🌺", "🌻", "🍀", "🌴", "⭐", "🌙", "☀️", "🌈", "🦋", "🌊", "❄️", "🍁", "🌿", "🪐"]),
    ("Comida", &["🍕", "🍔", "🌮", "🍣", "🍰", "☕", "🧋", "🍓", "🍉", "🥑"]),
    ("Objetos", &["🎵", "🎶", "🎤", "🎬", "📸", "💎", "👑", "🏆", "🎯", "🎁", "🪄", "💫"]),
    ("Texto/formas", &["💬", "❗", "❓", "⬆️", "⬇️", "➡️", "⭕", "❌", "✅", "🔴", "🟡", "🟢"]),
];

pub const POST_FX: &[(&str, &str, &str)] = &[
    ("radial_blur", "Desenfoque radial", "🌀"),
    ("directional_blur", "Desenfoque lineal", "↔"),
    ("rgb_split", "Separación RGB", "🌈"),
    ("chromatic", "Aberración cromática", "🔴"),
    ("vhs", "VHS", "📼"),
    ("zoom_pulse", "Pulso zoom", "🔎"),
    ("pixelate", "Pixelar", "▦"),
    ("mirror", "Espejo", "🪞"),
    ("vignette", "Viñeta", "⭕"),
    ("grain", "Grano", "🌾"),
    ("posterize", "Posterizar", "🎨"),
    ("wave", "Ola", "〜"),
    ("bloom", "Bloom/brillo", "✨"),
];

pub const CAPCUT_FX: &[(&str, &str, &str)] = &[
    ("bruma_borgona", "Bruma borgoña", "🍷"),
    ("atardecer_ensueno", "Atardecer ensueño", "🌅"),
    ("brillo_brumoso", "Brillo brumoso", "☁"),
    ("pixel_noir", "Pixel Noir", "🎞"),
    ("carino_retro", "Cariño retro", "💌"),
    ("sueno_caqui", "Sueño caqui", "🌿"),
    ("jengibre_suave", "Jengibre suave", "🍊"),
    ("lienzo_embrujado", "Lienzo embrujado", "🎭"),
];

pub const TRANSITION_CATS: &[&str] = &["Todos", "Básicas", "Movimiento", "Zoom", "Cortinilla", "Estilizada", "Impacto", "Elementos", "Tendencia", "Distorsión", "Luz", "Formas", "Drift"];

/// Todas las transiciones del panel: las de siempre más la biblioteca de
/// shaders (`services::trans_gl`).
pub fn all_transitions() -> &'static [(&'static str, &'static str, &'static str)] {
    static ALL: std::sync::OnceLock<Vec<(&'static str, &'static str, &'static str)>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| {
        let gl = crate::services::trans_gl::all();
        TRANSITIONS.iter().copied().chain(gl.iter().map(|t| (t.id.as_str(), t.label.as_str(), t.category.as_str()))).collect()
    })
}

/// Categorías del panel: las fijas y, detrás, las que aporta la biblioteca.
fn transition_cats() -> &'static [&'static str] {
    static CATS: std::sync::OnceLock<Vec<&'static str>> = std::sync::OnceLock::new();
    CATS.get_or_init(|| {
        let mut cats = TRANSITION_CATS.to_vec();
        for (_, _, c) in all_transitions() {
            if !cats.contains(c) {
                cats.push(c);
            }
        }
        cats
    })
}

/// Nombre visible de una transición por su id.
pub fn transition_label(id: &str) -> Option<&'static str> {
    all_transitions().iter().find(|(i, _, _)| *i == id).map(|(_, l, _)| *l)
}

/// (id, etiqueta, categoría) — idéntico a `TRANSITIONS` de `src/filtros/library.js`.
pub const TRANSITIONS: &[(&str, &str, &str)] = &[
    ("fade", "Fundido", "Básicas"),
    ("dissolve", "Disolver", "Básicas"),
    ("black", "Fundido a negro", "Básicas"),
    ("white", "Fundido a blanco", "Básicas"),
    ("flash", "Flash", "Básicas"),
    ("blur", "Desenfoque", "Básicas"),
    ("slide-left", "Deslizar ←", "Movimiento"),
    ("slide-right", "Deslizar →", "Movimiento"),
    ("slide-up", "Deslizar ↑", "Movimiento"),
    ("slide-down", "Deslizar ↓", "Movimiento"),
    ("push-left", "Empujar ←", "Movimiento"),
    ("push-right", "Empujar →", "Movimiento"),
    ("push-up", "Empujar ↑", "Movimiento"),
    ("push-down", "Empujar ↓", "Movimiento"),
    ("diagonal", "Diagonal", "Movimiento"),
    ("swing", "Balanceo", "Movimiento"),
    ("zoom-in", "Acercar", "Zoom"),
    ("zoom-out", "Alejar", "Zoom"),
    ("spin", "Girar", "Zoom"),
    ("rotate-in", "Rotar y entrar", "Zoom"),
    ("crosszoom", "Zoom cruzado", "Zoom"),
    ("pulse", "Pulso", "Zoom"),
    ("warp", "Deformar", "Zoom"),
    ("dolly", "Dolly", "Zoom"),
    ("wipe-left", "Barrido ←", "Cortinilla"),
    ("wipe-right", "Barrido →", "Cortinilla"),
    ("wipe-up", "Barrido ↑", "Cortinilla"),
    ("wipe-down", "Barrido ↓", "Cortinilla"),
    ("iris", "Iris", "Cortinilla"),
    ("barn", "Puertas", "Cortinilla"),
    ("blinds", "Persianas", "Cortinilla"),
    ("clock", "Reloj", "Cortinilla"),
    ("split", "Diagonal partida", "Cortinilla"),
    ("curtain", "Cortina", "Cortinilla"),
    ("blocks", "Bloques", "Cortinilla"),
    ("glitch", "Glitch", "Estilizada"),
    ("film-burn", "Quemadura", "Estilizada"),
    ("vignette", "Viñeta", "Estilizada"),
    ("grain", "Grano", "Estilizada"),
    ("slam-hit", "Golpe Slam", "Impacto"),
    ("shake-punch", "Sacudida Punch", "Impacto"),
    ("earthquake", "Terremoto", "Impacto"),
    ("fire-burst", "Llamarada Fuego", "Elementos"),
    ("lightning-flash", "Rayo Eléctrico", "Elementos"),
    ("smoke-cloud", "Humo Volumétrico", "Elementos"),
    ("glitch-rgb", "Glitch RGB Split", "Tendencia"),
    ("rgb-pulse", "Pulso Cromático", "Tendencia"),
    ("pixelate", "Mosaico Pixel", "Tendencia"),
    ("whip-left", "Latigazo ←", "Movimiento"),
    ("whip-right", "Latigazo →", "Movimiento"),
    ("zoom-snap", "Zoom Snap Rebote", "Zoom"),
    ("spin-slam", "Giro 360° Golpe", "Zoom"),
    ("swirl-warp", "Vórtice Espiral", "Distorsión"),
    ("kaleido", "Caleidoscopio", "Distorsión"),
    ("lens-flare", "Destello Anamórfico", "Luz"),
    ("strobe", "Estroboscopio", "Luz"),
    ("heart-iris", "Iris Corazón", "Formas"),
    ("star-iris", "Iris Estrella", "Formas"),
    ("page-curl", "Pliegue Página", "Cortinilla"),
    ("drift-voronoi", "Voronoi Shatter", "Drift"),
    ("drift-plasma", "Plasma Burn", "Drift"),
    ("drift-liquid", "Liquid Smudge", "Drift"),
    ("drift-matrix", "Matrix Rain", "Drift"),
    ("drift-ink", "Ink Bleed", "Drift"),
    ("drift-interference", "Analog Interference", "Drift"),
    ("drift-honeycomb", "Honeycomb Hexagon", "Drift"),
    ("drift-bubbles", "Bubbling Dissolve", "Drift"),
    ("drift-vhs", "VHS Scanline", "Drift"),
    ("drift-swirl", "Cross Zoom Swirl", "Drift"),
    ("diamond-iris", "Iris Rombo", "Formas"),
    ("cross-iris", "Cruz", "Formas"),
    ("circle-grid", "Círculos", "Formas"),
    ("box-in", "Caja central", "Cortinilla"),
    ("barn-v", "Puertas vertical", "Cortinilla"),
    ("blinds-v", "Persiana vertical", "Cortinilla"),
    ("checker", "Tablero", "Cortinilla"),
    ("wave-wipe", "Barrido ola", "Cortinilla"),
    ("zigzag", "Zigzag", "Cortinilla"),
    ("slash", "Cortes diagonales", "Estilizada"),
    ("pixel-wipe", "Píxeles", "Estilizada"),
    ("flip-h", "Voltear horizontal", "Movimiento"),
    ("flip-v", "Voltear vertical", "Movimiento"),
    ("bounce-drop", "Caída con rebote", "Movimiento"),
    ("squeeze", "Aplastar", "Movimiento"),
    ("tilt-in", "Inclinar", "Movimiento"),
    ("roll-in", "Rodar", "Movimiento"),
    ("elastic-zoom", "Zoom elástico", "Zoom"),
    ("spiral-in", "Espiral", "Zoom"),
    ("light-leak", "Fuga de luz", "Luz"),
    ("prism-flash", "Destello prisma", "Luz"),
    ("bokeh-burst", "Bokeh", "Luz"),
    ("rainbow-sweep", "Arcoíris", "Tendencia"),
    ("shutter", "Obturador", "Impacto"),
];

/// Plantillas de `src/editor/templates.js`.
pub struct Template {
    pub id: &'static str,
    pub name: &'static str,
    pub ratio: &'static str,
    pub size: f64,
    pub content: &'static str,
    pub subtitle: &'static str,
    pub color: &'static str,
    pub accent: &'static str,
    /// Degradado (150°): tres paradas.
    pub art: [&'static str; 3],
}

pub const TEMPLATES: &[Template] = &[
    Template { id: "travel", name: "Viaje cinematográfico", ratio: "16:9", size: 112.0, content: "EL MUNDO\nES TUYO", subtitle: "Un viaje. Mil recuerdos.", color: "#ffffff", accent: "#d9a441", art: ["#0c4a5e", "#2e9a9a", "#d9a441"] },
    Template { id: "vlog", name: "Vlog vertical", ratio: "9:16", size: 92.0, content: "MI DÍA\nEN 60 SEGUNDOS", subtitle: "Hoy en el canal", color: "#ffffff", accent: "#ffb45e", art: ["#48204f", "#b0477f", "#ffb45e"] },
    Template { id: "promo", name: "Promo de producto", ratio: "1:1", size: 116.0, content: "NUEVO\nDROP", subtitle: "Ya disponible", color: "#00e5d0", accent: "#00e5d0", art: ["#0d2b2b", "#0c5b56", "#00e5d0"] },
    Template { id: "quote", name: "Cita inspiradora", ratio: "4:5", size: 74.0, content: "“La creatividad\nno se detiene.”", subtitle: "cupcraft Studio", color: "#ffffff", accent: "#e5c79a", art: ["#3a2a1c", "#8a6136", "#e5c79a"] },
    Template { id: "gaming", name: "Clip de gaming", ratio: "9:16", size: 108.0, content: "CLUTCH\nMAESTRO", subtitle: "Gameplay highlights", color: "#c6a6ff", accent: "#7b4dff", art: ["#17102f", "#4a26a8", "#c6a6ff"] },
    Template { id: "podcast", name: "Episodio de podcast", ratio: "16:9", size: 86.0, content: "EPISODIO 01", subtitle: "Conversaciones que importan", color: "#ffffff", accent: "#f0a35e", art: ["#2a1a14", "#8a4c2b", "#f0a35e"] },
    Template { id: "fashion", name: "Lookbook de moda", ratio: "4:5", size: 96.0, content: "NUEVA\nCOLECCIÓN", subtitle: "Otoño / Invierno", color: "#f5e9df", accent: "#c9a38d", art: ["#241813", "#6f4a3b", "#c9a38d"] },
    Template { id: "food", name: "Receta rápida", ratio: "9:16", size: 82.0, content: "RECETA\nEN 30 SEG", subtitle: "Fácil y delicioso", color: "#ffe0a3", accent: "#f5b84a", art: ["#3a1d12", "#a84f24", "#f5b84a"] },
    Template { id: "tech", name: "Review de tecnología", ratio: "16:9", size: 90.0, content: "LO PROBAMOS\nTODO", subtitle: "Review sin filtros", color: "#8ffcff", accent: "#00b8c4", art: ["#0c1a1d", "#12535c", "#00b8c4"] },
    Template { id: "fitness", name: "Rutina fitness", ratio: "1:1", size: 104.0, content: "SIN\nEXCUSAS", subtitle: "Rutina de 15 minutos", color: "#d8ff6b", accent: "#a8e22e", art: ["#1a2310", "#4d6b1e", "#d8ff6b"] },
];

// ----------------------------------------------------------------------
// Widgets comunes
// ----------------------------------------------------------------------

pub fn chip(ui: &mut egui::Ui, label: &str, active: bool) -> egui::Response {
    let font = egui::FontId::proportional(12.0);
    let galley = ui.painter().layout_no_wrap(crate::i18n::tr(label).into_owned(), font, theme::TEXT);
    let size = Vec2::new(galley.size().x + 20.0, 24.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let fill = if active {
        theme::ACCENT_SOFT
    } else if resp.hovered() {
        theme::ELEV
    } else {
        theme::PANEL2
    };
    ui.painter().rect_filled(rect, 12.0, fill);
    let color = if active { theme::ACCENT } else if resp.hovered() { theme::TEXT } else { theme::MUTED };
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, crate::i18n::tr(label), egui::FontId::proportional(12.0), color);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn section(ui: &mut egui::Ui, text: &str) {
    ui.add_space(6.0);
    ui.label(egui::RichText::new(crate::i18n::tr(text)).size(12.0).color(theme::MUTED).strong());
    ui.add_space(2.0);
}

pub fn hint(ui: &mut egui::Ui, text: &str) {
    ui.label(egui::RichText::new(crate::i18n::tr(text)).size(11.5).color(theme::MUTED2));
}

pub fn search_box(ui: &mut egui::Ui, buf: &mut String, hint_text: &str) {
    let w = ui.available_width();
    egui::Frame::NONE
        .fill(theme::FIELD)
        .corner_radius(CornerRadius::from(6))
        .inner_margin(egui::Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                icons::icon(ui, "search", 14.0, theme::MUTED);
                ui.add(
                    egui::TextEdit::singleline(buf)
                        .hint_text(crate::i18n::tr(hint_text))
                        .frame(egui::Frame::NONE)
                        .desired_width(w - 44.0),
                );
            });
        });
}

pub fn primary_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(egui::RichText::new(crate::i18n::tr(label)).color(theme::ACCENT_INK).strong().size(12.5))
            .fill(theme::ACCENT)
            .corner_radius(CornerRadius::from(6))
            .min_size(Vec2::new(0.0, 28.0)),
    )
}

/// Botón «Eliminar» que pide confirmación en el sitio: al pulsarlo pregunta
/// «¿Eliminar …?» con «Sí» / «No». Devuelve `true` solo al confirmar con «Sí».
pub fn confirm_delete(ui: &mut egui::Ui, key: &str, label: &str, what: &str) -> bool {
    let id = egui::Id::new(("confirm-delete", key));
    if !ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(false) {
        if secondary_button(ui, label).clicked() {
            ui.data_mut(|d| d.insert_temp(id, true));
        }
        return false;
    }
    let mut yes = false;
    ui.label(egui::RichText::new(format!("{} {what}?", crate::i18n::tr("¿Eliminar"))).color(theme::TEXT).strong());
    if ui.add(egui::Button::new(crate::i18n::tr("Sí, eliminar")).fill(theme::DANGER)).clicked() {
        yes = true;
    }
    if secondary_button(ui, "No").clicked() || yes {
        ui.data_mut(|d| d.insert_temp(id, false));
    }
    yes
}

pub fn secondary_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(egui::RichText::new(crate::i18n::tr(label)).color(theme::TEXT).size(12.5))
            .fill(theme::FIELD)
            .corner_radius(CornerRadius::from(6))
            .min_size(Vec2::new(0.0, 28.0)),
    )
}

/// Tarjeta de cuadrícula: devuelve (rect de la imagen, respuesta).
pub(crate) fn card(ui: &mut egui::Ui, w: f32, h: f32, label: &str, active: bool) -> (Rect, egui::Response) {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h + 18.0), Sense::click());
    let img = Rect::from_min_size(rect.min, Vec2::new(w, h));
    // Fuera de la vista no se maqueta el texto (hay rejillas de cientos de tarjetas).
    if !ui.is_rect_visible(rect) {
        return (img, resp);
    }
    let p = ui.painter();
    p.rect_filled(img, 6.0, theme::PANEL3);
    if active {
        p.rect_stroke(img, 6.0, Stroke::new(2.0, theme::ACCENT), StrokeKind::Inside);
    } else if resp.hovered() {
        p.rect_stroke(img, 6.0, Stroke::new(1.0, theme::MUTED2), StrokeKind::Inside);
    }
    let font = egui::FontId::proportional(11.0);
    let txt = paint::ellipsize(p, &crate::i18n::tr(label), &font, w);
    p.text(
        egui::pos2(rect.center().x, img.bottom() + 9.0),
        egui::Align2::CENTER_CENTER,
        txt,
        font,
        if active { theme::ACCENT } else { theme::MUTED },
    );
    (img, resp.on_hover_cursor(egui::CursorIcon::PointingHand))
}

/// Ancho de la barra lateral de categorías.
const SIDE_W: f32 = 98.0;

/// Panel con las categorías en una barra a la izquierda y el contenido a la
/// derecha, cada uno con su propio desplazamiento. `key` identifica el
/// contenido: al cambiar, la lista vuelve arriba. Devuelve la categoría pulsada.
fn side_layout(ui: &mut egui::Ui, id: &str, groups: &[&str], active: Option<usize>, key: &str, body: impl FnOnce(&mut egui::Ui)) -> Option<usize> {
    let full = ui.available_rect_before_wrap();
    let side = Rect::from_min_max(full.min, egui::pos2(full.left() + SIDE_W, full.bottom()));
    let main = Rect::from_min_max(egui::pos2(side.right() + 10.0, full.top()), full.max);
    let mut pick = None;
    ui.painter().vline(side.right() + 4.0, full.y_range(), Stroke::new(1.0, theme::LINE));
    ui.scope_builder(egui::UiBuilder::new().max_rect(side).id_salt((id, "side")), |ui| {
        egui::ScrollArea::vertical()
            .id_salt((id, "cats"))
            .auto_shrink([false, false])
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                for (i, g) in groups.iter().enumerate() {
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(SIDE_W, 27.0), Sense::click());
                    if !ui.is_rect_visible(r) {
                        continue;
                    }
                    let on = active == Some(i);
                    let p = ui.painter();
                    if on || resp.hovered() {
                        p.rect_filled(r, 6.0, if on { theme::ACCENT_SOFT } else { theme::ELEV });
                    }
                    let font = egui::FontId::proportional(12.0);
                    let txt = paint::ellipsize(p, &crate::i18n::tr(g), &font, SIDE_W - 16.0);
                    let col = if on { theme::ACCENT } else if resp.hovered() { theme::TEXT } else { theme::MUTED };
                    p.text(egui::pos2(r.left() + 8.0, r.center().y), egui::Align2::LEFT_CENTER, txt, font, col);
                    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        pick = Some(i);
                    }
                }
                ui.add_space(12.0);
            });
    });
    ui.scope_builder(egui::UiBuilder::new().max_rect(main).id_salt((id, "main")), |ui| {
        let mem = egui::Id::new((id, "side-key"));
        let mut sa = egui::ScrollArea::vertical().id_salt((id, "list")).auto_shrink([false, false]);
        if ui.data(|d| d.get_temp::<String>(mem)).is_some_and(|k| k != key) {
            sa = sa.vertical_scroll_offset(0.0);
        }
        ui.data_mut(|d| d.insert_temp(mem, key.to_string()));
        sa.show(ui, |ui| {
            ui.set_width(ui.available_width() - 6.0);
            body(ui);
            ui.add_space(12.0);
        });
    });
    pick
}

fn grid_cols(ui: &egui::Ui, min_w: f32) -> (usize, f32) {
    let avail = ui.available_width();
    let gap = 8.0;
    let cols = ((avail + gap) / (min_w + gap)).floor().max(1.0) as usize;
    let w = (avail - gap * (cols as f32 - 1.0)) / cols as f32;
    (cols, w.floor())
}

pub(crate) fn grid<T>(ui: &mut egui::Ui, items: &[T], min_w: f32, mut f: impl FnMut(&mut egui::Ui, &T, f32)) {
    let (cols, w) = grid_cols(ui, min_w);
    for row in items.chunks(cols) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            for it in row {
                f(ui, it, w);
            }
        });
        ui.add_space(6.0);
    }
}

fn selected_clip(app: &CupApp) -> Option<(String, ClipKind)> {
    let id = app.editor.selection()?.to_string();
    let kind = app.editor.project()?.find_clip(&id)?.1.kind;
    Some((id, kind))
}

/// Clip al que se le ponen filtros y ajustes: el seleccionado si tiene imagen;
/// si no, el vídeo o la imagen más alta que haya bajo el cabezal.
pub(crate) fn visual_clip(app: &CupApp) -> Option<String> {
    let visual = |k: ClipKind| matches!(k, ClipKind::Video | ClipKind::Image);
    if let Some((id, _)) = selected_clip(app).filter(|(_, k)| visual(*k)) {
        return Some(id);
    }
    let t = app.playhead;
    let tracks = &app.editor.project()?.tracks;
    let mut clips = tracks.iter().filter(|tr| !tr.hidden && !tr.locked).flat_map(|tr| &tr.clips);
    clips.find(|c| visual(c.kind) && t >= c.start - 1e-6 && t < c.end() + 1e-6).map(|c| c.id.clone())
}

// ----------------------------------------------------------------------
// Contenedor
// ----------------------------------------------------------------------

/// Tira de pestañas (iconos + etiqueta corta) encima del panel de recursos.
/// Ajusta un texto a `max_w`: reduce la fuente hasta `min_px` (como las
/// media queries de `.tab`) y, si aún no cabe, recorta con "…"
/// (`text-overflow: ellipsis`).
pub fn fit_label(p: &egui::Painter, text: &str, max_w: f32, px: f32, min_px: f32) -> (String, f32) {
    let width = |t: &str, f: f32| p.layout_no_wrap(t.to_string(), egui::FontId::proportional(f), Color32::WHITE).size().x;
    let mut f = px;
    while f > min_px && width(text, f) > max_w {
        f -= 0.5;
    }
    if width(text, f) <= max_w {
        return (text.to_string(), f);
    }
    let chars: Vec<char> = text.chars().collect();
    for n in (1..chars.len()).rev() {
        let t: String = chars[..n].iter().collect::<String>() + "…";
        if width(&t, f) <= max_w {
            return (t, f);
        }
    }
    ("…".into(), f)
}

pub fn tab_strip(ui: &mut egui::Ui, app: &mut CupApp) {
    let n = PanelTab::ALL.len() as f32;
    let w = (ui.available_width() / n).floor().max(30.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for tab in PanelTab::ALL {
            let active = app.panel_tab == tab;
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 50.0), Sense::click());
            let p = ui.painter();
            if resp.hovered() && !active {
                p.rect_filled(rect.shrink(2.0), 6.0, theme::PANEL2);
            }
            let c = if active { theme::ACCENT } else if resp.hovered() { theme::TEXT } else { theme::MUTED };
            icons::paint(p, tab.icon(), egui::pos2(rect.center().x, rect.top() + 18.0), 18.0, c);
            let (label, fpx) = fit_label(p, &crate::i18n::tr(tab.short()), w - 4.0, 10.5, 8.0);
            p.text(
                egui::pos2(rect.center().x, rect.top() + 38.0),
                egui::Align2::CENTER_CENTER,
                label,
                egui::FontId::proportional(fpx),
                c,
            );
            if active {
                p.line_segment(
                    [egui::pos2(rect.left() + 8.0, rect.bottom() - 1.0), egui::pos2(rect.right() - 8.0, rect.bottom() - 1.0)],
                    Stroke::new(2.0, theme::ACCENT),
                );
            }
            if resp.on_hover_text(crate::i18n::tr(tab.title())).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                app.panel_tab = tab;
            }
        }
    });
}

pub fn show(ui: &mut egui::Ui, app: &mut CupApp) {
    tab_strip(ui, app);
    ui.painter().hline(ui.max_rect().x_range(), ui.cursor().top(), Stroke::new(1.0, theme::LINE));
    ui.add_space(6.0);
    // Cabecera: título + ayuda.
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(crate::i18n::tr(app.panel_tab.title())).size(14.0).color(theme::TEXT).strong());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if icons::icon_button(ui, "info", 15.0, theme::MUTED, "Ayuda").clicked() {
                app.modal = Some(Modal::Help(app.panel_tab));
            }
        });
    });
    ui.add_space(4.0);
    // Con barra lateral de categorías: cada columna se desplaza por su lado.
    match app.panel_tab {
        PanelTab::Effects => return effects_panel(ui, app),
        PanelTab::Transitions => return transitions_panel(ui, app),
        PanelTab::Filters => return filters_panel(ui, app),
        _ => {}
    }
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        ui.set_width(ui.available_width() - 6.0);
        match app.panel_tab {
            PanelTab::Media => media_panel(ui, app),
            PanelTab::Audio => audio_panel(ui, app),
            PanelTab::Text => text_panel(ui, app),
            PanelTab::Stickers => stickers_panel(ui, app),
            PanelTab::Captions => captions_panel(ui, app),
            PanelTab::Effects | PanelTab::Transitions | PanelTab::Filters => {}
            PanelTab::Adjust => adjust_panel(ui, app),
            PanelTab::Templates => templates_panel(ui, app),
        }
        ui.add_space(12.0);
    });
}

// ----------------------------------------------------------------------
// Archivos multimedia
// ----------------------------------------------------------------------

fn media_thumb(ui: &mut egui::Ui, app: &mut CupApp, m: &cupcraft_core::Media, rect: Rect) {
    let kind = m.kind.as_deref().unwrap_or("");
    let ctx = ui.ctx().clone();
    let key = format!("thumb:{}", m.id);
    if kind == "image" || kind == "video" {
        if app.video.texture(&ctx, &key).is_none() {
            if let Some(path) = app.media_path(m) {
                if kind == "image" {
                    app.video.request_image(&key, &path);
                } else {
                    let (w, h) = crate::services::video::fit_dims(crate::services::media::media_dims(m), 192, 108);
                    let t = m.duration.unwrap_or(1.0).min(1.0) * 0.5;
                    app.video.request_video(&key, &path, t, w, h, false);
                }
            }
        }
    }
    let p = ui.painter_at(rect);
    if let Some((tex, size)) = app.video.texture(&ctx, &key) {
        let s = (rect.width() / size.x).max(rect.height() / size.y);
        let r = Rect::from_center_size(rect.center(), size * s);
        p.image(tex, r, Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
    } else {
        let icon = match kind {
            "audio" => "music",
            "image" => "image",
            _ => "film",
        };
        icons::paint(&p, icon, rect.center(), 24.0, theme::MUTED);
    }
    if let Some(d) = m.duration.filter(|_| kind != "image") {
        let txt = format_time(d);
        let font = egui::FontId::proportional(10.0);
        let g = p.layout_no_wrap(txt.clone(), font.clone(), Color32::WHITE);
        let br = Rect::from_min_size(
            egui::pos2(rect.right() - g.size().x - 10.0, rect.bottom() - 18.0),
            Vec2::new(g.size().x + 6.0, 14.0),
        );
        p.rect_filled(br, 3.0, Color32::from_black_alpha(170));
        p.text(br.center(), egui::Align2::CENTER_CENTER, txt, font, Color32::WHITE);
    }
}

fn media_panel(ui: &mut egui::Ui, app: &mut CupApp) {
    ui.horizontal(|ui| {
        if primary_button(ui, "+ Importar").clicked() {
            app.import_media_dialog();
        }
        if secondary_button(ui, "Proyecto de CapCut").clicked() {
            app.open_capcut();
        }
    });
    hint(ui, "También puedes arrastrar archivos a la ventana.");
    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        for (i, l) in ["Proyecto", "Mi biblioteca", "★ Favoritos"].iter().enumerate() {
            if chip(ui, l, app.media_source == i as u8).clicked() {
                app.media_source = i as u8;
            }
        }
    });
    ui.add_space(4.0);
    search_box(ui, &mut app.media_search, "Buscar en tus medios");
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        for (i, l) in ["Todo", "Video", "Imagen", "Audio"].iter().enumerate() {
            if chip(ui, l, app.media_filter == i as u8).clicked() {
                app.media_filter = i as u8;
            }
        }
    });
    if app.media_source != 0 {
        ui.add_space(6.0);
        library_grid(ui, app, app.media_source == 2);
        return;
    }
    if app.pending_jobs > 0 {
        ui.horizontal(|ui| {
            ui.spinner();
            hint(ui, &format!("Procesando {} archivo(s)…", app.pending_jobs));
        });
    }
    ui.add_space(6.0);
    let q = app.media_search.to_lowercase();
    let filt = app.media_filter;
    let list: Vec<cupcraft_core::Media> = app
        .editor
        .project()
        .map(|p| p.media.clone())
        .unwrap_or_default()
        .into_iter()
        .filter(|m| {
            let k = m.kind.as_deref().unwrap_or("");
            let ok_kind = match filt {
                1 => k == "video",
                2 => k == "image",
                3 => k == "audio",
                _ => true,
            };
            ok_kind && (q.is_empty() || m.name.as_deref().unwrap_or("").to_lowercase().contains(&q))
        })
        .collect();
    if list.is_empty() {
        ui.add_space(30.0);
        ui.vertical_centered(|ui| {
            icons::icon(ui, "upload", 30.0, theme::MUTED2);
            ui.label(egui::RichText::new(crate::i18n::tr("Importa medios para empezar")).color(theme::MUTED));
            hint(ui, "Video, imagen o audio desde tu equipo");
        });
        return;
    }
    let mut add: Option<String> = None;
    let mut remove: Option<String> = None;
    let mut to_lib: Option<(String, bool)> = None;
    grid(ui, &list, 96.0, |ui, m, w| {
        let name = m.name.clone().unwrap_or_else(|| "Medio".into());
        let (img, resp) = card(ui, w, w * 0.62, &name, false);
        media_thumb(ui, app, m, img);
        let fav = crate::library::is_fav(&name);
        if fav {
            fav_badge(ui, img);
        }
        if resp.hovered() {
            icons::paint(ui.painter(), "plus", egui::pos2(img.right() - 12.0, img.top() + 12.0), 16.0, theme::ACCENT);
        }
        let size = m.extra.get("size").and_then(|v| v.as_u64()).unwrap_or(0);
        let resp = resp.on_hover_text(format!("{name}\n{} · clic para añadir a la línea de tiempo", format_bytes(size)));
        if resp.clicked() {
            add = Some(m.id.clone());
        }
        resp.context_menu(|ui| {
            if ui.button(crate::i18n::tr("Añadir a la línea de tiempo")).clicked() {
                add = Some(m.id.clone());
                ui.close();
            }
            if ui.button(crate::i18n::tr("Guardar en mi biblioteca")).clicked() {
                to_lib = Some((m.id.clone(), false));
                ui.close();
            }
            let fav_label = if fav { "Quitar de favoritos" } else { "Añadir a favoritos" };
            if ui.button(crate::i18n::tr(fav_label)).clicked() {
                to_lib = Some((m.id.clone(), !fav));
                ui.close();
            }
            if ui.button(crate::i18n::tr("Eliminar del proyecto")).clicked() {
                remove = Some(m.id.clone());
                ui.close();
            }
        });
    });
    if let Some(id) = add {
        app.add_media_to_timeline(&id);
    }
    if let Some(id) = remove {
        app.remove_media(&id);
    }
    if let Some((id, fav)) = to_lib {
        save_media_to_library(app, &id, fav);
    }
}

/// Estrella de favorito en la esquina de una miniatura.
fn fav_badge(ui: &egui::Ui, img: Rect) {
    let c = egui::pos2(img.left() + 11.0, img.top() + 11.0);
    ui.painter().circle_filled(c, 9.0, Color32::from_black_alpha(160));
    ui.painter().text(c, egui::Align2::CENTER_CENTER, "★", egui::FontId::proportional(12.0), Color32::from_rgb(0xff, 0xd2, 0x4a));
}

/// Copia un medio del proyecto a la biblioteca personal; `fav` también lo marca
/// (o desmarca) como favorito.
fn save_media_to_library(app: &mut CupApp, media_id: &str, fav: bool) {
    let Some(m) = app.editor.project().and_then(|p| p.media.iter().find(|m| m.id == media_id).cloned()) else { return };
    let name = m.name.clone().unwrap_or_else(|| "medio".into());
    if !fav && crate::library::is_fav(&name) {
        // «Quitar de favoritos»: no hace falta copiar nada.
        crate::library::set_fav(&name, false);
        app.toast("Quitado de favoritos");
        return;
    }
    let Some(src) = app.media_path(&m) else {
        app.toast_error("No se encontró el archivo del medio");
        return;
    };
    match crate::library::add_file(&src, &name) {
        Ok(file) => {
            if fav {
                crate::library::set_fav(&file, true);
                if file != name {
                    crate::library::set_fav(&name, true);
                }
                app.toast("Añadido a favoritos");
            } else {
                app.toast("Guardado en tu biblioteca");
            }
        }
        Err(e) => app.toast_error(format!("{}: {e}", crate::i18n::tr("No se pudo guardar en la biblioteca"))),
    }
}

/// Medios de la biblioteca personal (compartida entre proyectos).
fn library_grid(ui: &mut egui::Ui, app: &mut CupApp, only_favs: bool) {
    use crate::library;
    ui.horizontal_wrapped(|ui| {
        if ui.button(crate::i18n::tr("Añadir a mi biblioteca")).clicked() {
            if let Some(files) = rfd::FileDialog::new()
                .add_filter("Medios", &["mp4", "mov", "mkv", "webm", "avi", "m4v", "wmv", "png", "jpg", "jpeg", "webp", "gif", "bmp", "mp3", "wav", "ogg", "oga", "opus", "m4a", "aac", "flac"])
                .pick_files()
            {
                match library::import(&files) {
                    Ok(n) => app.toast(format!("{} {n}", crate::i18n::tr("Archivos añadidos a tu biblioteca:"))),
                    Err(e) => app.toast_error(format!("{}: {e}", crate::i18n::tr("No se pudo guardar en la biblioteca"))),
                }
            }
        }
        if ui.button(crate::i18n::tr("Abrir carpeta")).clicked() {
            library::open_dir();
        }
        if ui.button(crate::i18n::tr("Actualizar")).clicked() {
            library::reload();
        }
    });
    ui.add_space(4.0);
    let q = app.media_search.trim().to_lowercase();
    let filt = app.media_filter;
    let list: Vec<library::Item> = library::all()
        .into_iter()
        .filter(|i| match filt {
            1 => i.kind == "video",
            2 => i.kind == "image",
            3 => i.kind == "audio",
            _ => true,
        })
        .filter(|i| q.is_empty() || i.name.to_lowercase().contains(&q))
        .filter(|i| !only_favs || library::is_fav(&i.file))
        .collect();
    if list.is_empty() {
        hint(
            ui,
            if only_favs {
                "Aún no tienes favoritos: haz clic derecho en un medio y elige «Añadir a favoritos»."
            } else {
                "Tu biblioteca está vacía. Lo que guardes aquí estará disponible en todos tus proyectos."
            },
        );
        return;
    }
    let mut pick: Option<PathBuf> = None;
    let mut toggle: Option<(String, bool)> = None;
    let mut remove: Option<String> = None;
    grid(ui, &list, 96.0, |ui, it, w| {
        let (img, resp) = card(ui, w, w * 0.62, &it.name, false);
        let key = format!("lib:{}", it.file);
        let ctx = ui.ctx().clone();
        if app.video.texture(&ctx, &key).is_none() {
            match it.kind {
                "image" => app.video.request_image(&key, &it.path),
                "video" => app.video.request_video(&key, &it.path, 0.5, 160, 90, false),
                _ => {}
            }
        }
        let p = ui.painter_at(img);
        if let Some((tex, size)) = app.video.texture(&ctx, &key) {
            let s = (img.width() / size.x).max(img.height() / size.y);
            p.image(tex, Rect::from_center_size(img.center(), size * s), Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
        } else {
            let icon = match it.kind {
                "audio" => "music",
                "image" => "image",
                _ => "film",
            };
            icons::paint(&p, icon, img.center(), 24.0, theme::MUTED);
        }
        let fav = library::is_fav(&it.file);
        if fav {
            fav_badge(ui, img);
        }
        if resp.hovered() {
            icons::paint(ui.painter(), "plus", egui::pos2(img.right() - 12.0, img.top() + 12.0), 16.0, theme::ACCENT);
        }
        let resp = resp.on_hover_text(format!("{}\n{}", it.file, crate::i18n::tr("Clic para añadir a la línea de tiempo")));
        if resp.clicked() {
            pick = Some(it.path.clone());
        }
        resp.context_menu(|ui| {
            if ui.button(crate::i18n::tr("Añadir a la línea de tiempo")).clicked() {
                pick = Some(it.path.clone());
                ui.close();
            }
            let fav_label = if fav { "Quitar de favoritos" } else { "Añadir a favoritos" };
            if ui.button(crate::i18n::tr(fav_label)).clicked() {
                toggle = Some((it.file.clone(), !fav));
                ui.close();
            }
            if ui.button(crate::i18n::tr("Quitar de mi biblioteca")).clicked() {
                remove = Some(it.file.clone());
                ui.close();
            }
        });
    });
    if let Some((file, on)) = toggle {
        library::set_fav(&file, on);
        app.toast(if on { "Añadido a favoritos" } else { "Quitado de favoritos" });
    }
    if let Some(file) = remove {
        match library::remove(&file) {
            Ok(()) => app.toast("Quitado de tu biblioteca"),
            Err(e) => app.toast_error(format!("{e}")),
        }
    }
    if let Some(path) = pick {
        add_file_to_timeline(app, path);
    }
}

/// Añade un archivo externo (biblioteca, música) en el cursor: si el proyecto ya
/// lo tiene importado con el mismo nombre lo reutiliza; si no, lo importa.
fn add_file_to_timeline(app: &mut CupApp, path: PathBuf) {
    let file = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let existing = app.editor.project().and_then(|p| p.media.iter().find(|m| m.name.as_deref() == Some(file.as_str())).map(|m| m.id.clone()));
    match existing {
        Some(id) => app.add_media_to_timeline(&id),
        None => app.import_paths(vec![path], true),
    }
}

// ----------------------------------------------------------------------
// Audio
// ----------------------------------------------------------------------

fn audio_panel(ui: &mut egui::Ui, app: &mut CupApp) {
    ui.horizontal(|ui| {
        if primary_button(ui, "+ Importar audio").clicked() {
            app.import_audio_dialog();
        }
    });
    section(ui, "Grabar voz en off");
    if app.recorder.is_some() {
        let secs = app.recording_secs();
        ui.horizontal(|ui| {
            let t = ui.input(|i| i.time);
            let a = (0.5 + 0.5 * (t * 4.0).sin()) as f32;
            let (r, _) = ui.allocate_exact_size(Vec2::splat(12.0), Sense::hover());
            ui.painter().circle_filled(r.center(), 5.0, paint::with_alpha(theme::DANGER, 0.4 + 0.6 * a));
            ui.label(egui::RichText::new(format!("Grabando {}", format_time(secs))).color(theme::TEXT));
            ui.ctx().request_repaint();
        });
        ui.horizontal(|ui| {
            if primary_button(ui, "Detener y añadir").clicked() {
                app.stop_recording(true);
            }
            if secondary_button(ui, "Descartar").clicked() {
                app.stop_recording(false);
            }
        });
    } else {
        ui.horizontal(|ui| {
            if secondary_button(ui, "🎙 Grabar con el micrófono").clicked() {
                app.start_recording();
            }
        });
        hint(ui, "La grabación se inserta en el cursor como un clip de audio.");
    }
    music_section(ui, app);
    sfx_section(ui, app);
    section(ui, "Audio del proyecto");
    search_box(ui, &mut app.audio_search, "Buscar audio");
    ui.add_space(4.0);
    let q = app.audio_search.to_lowercase();
    let list: Vec<cupcraft_core::Media> = app
        .editor
        .project()
        .map(|p| p.media.iter().filter(|m| m.kind.as_deref() == Some("audio")).cloned().collect())
        .unwrap_or_default();
    let list: Vec<_> = list
        .into_iter()
        .filter(|m| q.is_empty() || m.name.as_deref().unwrap_or("").to_lowercase().contains(&q))
        .collect();
    if list.is_empty() {
        hint(ui, "Aún no hay audio. Importa música o efectos de sonido desde tu equipo.");
    }
    let mut add = None;
    let mut remove = None;
    for m in &list {
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 44.0), Sense::click());
        let p = ui.painter();
        p.rect_filled(rect, 6.0, if resp.hovered() { theme::ELEV } else { theme::PANEL2 });
        let ir = Rect::from_min_size(rect.min + Vec2::new(6.0, 6.0), Vec2::splat(32.0));
        p.rect_filled(ir, 5.0, theme::ACCENT_SOFT);
        icons::paint(p, "music", ir.center(), 16.0, theme::ACCENT);
        let font = egui::FontId::proportional(12.5);
        let name = paint::ellipsize(p, m.name.as_deref().unwrap_or("Audio"), &font, rect.width() - 110.0);
        p.text(egui::pos2(ir.right() + 8.0, rect.top() + 15.0), egui::Align2::LEFT_CENTER, name, font, theme::TEXT);
        p.text(
            egui::pos2(ir.right() + 8.0, rect.top() + 31.0),
            egui::Align2::LEFT_CENTER,
            format_time(m.duration.unwrap_or(0.0)),
            egui::FontId::proportional(11.0),
            theme::MUTED,
        );
        if resp.hovered() {
            icons::paint(p, "plus", egui::pos2(rect.right() - 18.0, rect.center().y), 16.0, theme::ACCENT);
        }
        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        if resp.clicked() {
            add = Some(m.id.clone());
        }
        resp.context_menu(|ui| {
            if ui.button(crate::i18n::tr("Añadir a la línea de tiempo")).clicked() {
                add = Some(m.id.clone());
                ui.close();
            }
            if ui.button(crate::i18n::tr("Eliminar del proyecto")).clicked() {
                remove = Some(m.id.clone());
                ui.close();
            }
        });
        ui.add_space(4.0);
    }
    if let Some(id) = add {
        app.add_media_to_timeline(&id);
    }
    if let Some(id) = remove {
        app.remove_media(&id);
    }
}

/// Efectos de sonido del usuario (`<datos>/sfx/<Categoría>/`), por categorías.
/// Música integrada: pistas originales generadas por CupCraft, sin derechos.
fn music_section(ui: &mut egui::Ui, app: &mut CupApp) {
    use crate::music_gen;
    section(ui, "Música libre de derechos");
    hint(ui, "Música original creada por CupCraft: úsala gratis en YouTube y redes sin reclamaciones de copyright.");
    ui.add_space(4.0);
    let mut pick: Option<&'static music_gen::Track> = None;
    for t in music_gen::TRACKS {
        let pending = music_gen::is_pending(t.id);
        let ready = music_gen::is_ready(t);
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 38.0), Sense::click());
        let p = ui.painter();
        p.rect_filled(rect, 6.0, if resp.hovered() { theme::ELEV } else { theme::PANEL2 });
        let ir = Rect::from_min_size(rect.min + Vec2::new(5.0, 5.0), Vec2::splat(28.0));
        p.rect_filled(ir, 6.0, theme::ACCENT_SOFT);
        icons::paint(p, "music", ir.center(), 14.0, theme::ACCENT);
        let x = ir.right() + 8.0;
        let font = egui::FontId::proportional(12.5);
        let name = paint::ellipsize(p, &crate::i18n::tr(t.name), &font, rect.right() - x - 40.0);
        p.text(egui::pos2(x, rect.top() + 12.0), egui::Align2::LEFT_CENTER, name, font, theme::TEXT);
        let sub = if pending { crate::i18n::tr("Creando la pista…") } else { crate::i18n::tr(t.mood) };
        p.text(egui::pos2(x, rect.bottom() - 11.0), egui::Align2::LEFT_CENTER, sub, egui::FontId::proportional(11.0), theme::MUTED);
        let right = egui::pos2(rect.right() - 16.0, rect.center().y);
        if pending {
            let a = ui.input(|i| i.time) as f32 * 6.0;
            p.circle_stroke(right, 6.0, Stroke::new(1.5, theme::MUTED));
            p.circle_filled(right + Vec2::new(a.cos(), a.sin()) * 6.0, 2.0, theme::ACCENT);
        } else if resp.hovered() {
            icons::paint(p, "plus", right, 15.0, theme::ACCENT);
        } else if !ready {
            icons::paint(p, "download", right, 13.0, theme::MUTED);
        }
        let tip = if ready { "Añadir a la línea de tiempo" } else { "Se crea en unos segundos y se añade a la línea de tiempo" };
        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(crate::i18n::tr(tip));
        if resp.clicked() && !pending {
            pick = Some(t);
        }
        ui.add_space(3.0);
    }
    if let Some(t) = pick {
        if music_gen::is_ready(t) {
            add_file_to_timeline(app, music_gen::path_for(t));
        } else {
            music_gen::request(t);
        }
    }
}

/// Recoge las pistas de música que terminaron de generarse y las añade al cursor.
pub fn poll_music(app: &mut CupApp, ctx: &egui::Context) {
    use crate::music_gen;
    if music_gen::any_pending() {
        ctx.request_repaint_after(std::time::Duration::from_millis(150));
    }
    for (id, res) in music_gen::take_finished() {
        match res {
            Ok(path) => add_file_to_timeline(app, path),
            Err(e) => {
                let name = music_gen::by_id(id).map(|t| crate::i18n::tr(t.name)).unwrap_or_default();
                app.toast_error(format!("{} {name}: {e}", crate::i18n::tr("No se pudo crear la pista")));
            }
        }
    }
}

fn sfx_section(ui: &mut egui::Ui, app: &mut CupApp) {
    use crate::sfx_lib;
    section(ui, "Efectos de sonido");
    let all = sfx_lib::all();
    let cats = sfx_lib::categories(&all);
    ui.horizontal_wrapped(|ui| {
        if ui.button(crate::i18n::tr("Importar efectos")).clicked() {
            if let Some(files) = rfd::FileDialog::new().add_filter("Audio", sfx_lib::EXTS).pick_files() {
                match sfx_lib::import(&files) {
                    Ok(n) => app.toast(format!("{} {n}", crate::i18n::tr("Efectos importados:"))),
                    Err(e) => app.toast_error(format!("{}: {e}", crate::i18n::tr("No se pudieron importar los efectos"))),
                }
            }
        }
        if ui.button(crate::i18n::tr("Abrir carpeta")).clicked() {
            sfx_lib::open_dir();
        }
        if ui.button(crate::i18n::tr("Actualizar")).clicked() {
            sfx_lib::reload();
        }
    });
    if all.is_empty() {
        hint(ui, "Aún no tienes efectos de sonido: pulsa «Importar efectos» o copia audios en la carpeta (cada subcarpeta es una categoría).");
        return;
    }
    search_box(ui, &mut app.sfx_search, "Buscar efectos de sonido");
    ui.add_space(4.0);
    let q = app.sfx_search.trim().to_lowercase();
    if q.is_empty() {
        if !cats.contains(&app.sfx_cat) {
            app.sfx_cat = cats[0].clone();
        }
        ui.horizontal_wrapped(|ui| {
            for c in &cats {
                if chip(ui, c, *c == app.sfx_cat).clicked() {
                    app.sfx_cat = c.clone();
                }
            }
        });
        ui.add_space(6.0);
    }
    let list: Vec<&sfx_lib::Sfx> =
        all.iter().filter(|s| if q.is_empty() { s.cat == app.sfx_cat } else { sfx_lib::matches(s, &q) }).collect();
    if list.is_empty() {
        hint(ui, "No hay efectos que coincidan.");
    }
    let mut pick = None;
    for s in list {
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), Sense::click());
        let p = ui.painter();
        p.rect_filled(rect, 6.0, if resp.hovered() { theme::ELEV } else { theme::PANEL2 });
        let ir = Rect::from_min_size(rect.min + Vec2::new(5.0, 5.0), Vec2::splat(24.0));
        p.rect_filled(ir, 5.0, theme::ACCENT_SOFT);
        icons::paint(p, "music", ir.center(), 13.0, theme::ACCENT);
        let font = egui::FontId::proportional(12.5);
        let right = if q.is_empty() { 40.0 } else { 120.0 };
        let name = paint::ellipsize(p, &s.name, &font, rect.width() - ir.width() - right);
        p.text(egui::pos2(ir.right() + 8.0, rect.center().y), egui::Align2::LEFT_CENTER, name, font, theme::TEXT);
        if !q.is_empty() {
            p.text(
                egui::pos2(rect.right() - 30.0, rect.center().y),
                egui::Align2::RIGHT_CENTER,
                crate::i18n::tr(&s.cat),
                egui::FontId::proportional(11.0),
                theme::MUTED,
            );
        }
        if resp.hovered() {
            icons::paint(p, "plus", egui::pos2(rect.right() - 16.0, rect.center().y), 15.0, theme::ACCENT);
        }
        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(crate::i18n::tr("Añadir a la línea de tiempo"));
        if resp.clicked() {
            pick = Some(s.path.clone());
        }
        ui.add_space(3.0);
    }
    if let Some(path) = pick {
        // Si ya está en el proyecto se reutiliza; si no, se importa y va al cursor.
        let file = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let existing = app.editor.project().and_then(|p| {
            p.media.iter().find(|m| m.kind.as_deref() == Some("audio") && m.name.as_deref() == Some(file.as_str())).map(|m| m.id.clone())
        });
        match existing {
            Some(id) => app.add_media_to_timeline(&id),
            None => app.import_paths(vec![path], true),
        }
    }
}

// ----------------------------------------------------------------------
// Texto
// ----------------------------------------------------------------------

static VOICES: Mutex<Option<Value>> = Mutex::new(None);

/// Vuelve a leer las voces instaladas (tras descargar una nueva).
pub fn refresh_voices() {
    voices(true);
}

fn voices(refresh: bool) -> Value {
    let mut g = VOICES.lock().unwrap_or_else(|e| e.into_inner());
    if refresh || g.is_none() {
        *g = Some(cupcraft_tts::list_voices(&CupApp::tts_root()));
    }
    g.clone().unwrap_or(Value::Null)
}

/// Parche de una burbuja: borra la caja anterior y respeta el resto del estilo.
pub(crate) fn bubble_patch(patch: &Value) -> Value {
    let mut o = json!({ "backgroundStyle": "rounded", "backgroundGradient": null, "backgroundShadow": null, "backgroundBorderWidth": 0, "backgroundAlpha": null, "backgroundRadius": null, "backgroundPadding": null });
    if let (Some(o), Some(p)) = (o.as_object_mut(), patch.as_object()) {
        for (k, v) in p.iter().filter(|(k, _)| !matches!(k.as_str(), "size" | "x" | "y" | "content")) {
            o.insert(k.clone(), v.clone());
        }
    }
    o
}

fn apply_text_patch(app: &mut CupApp, label: &str, sample: &str, patch: &Value) {
    if let Some((id, ClipKind::Text)) = selected_clip(app) {
        // Las burbujas solo cambian la caja; lo demás sustituye el estilo entero.
        let p = if app.text_tab == 1 { bubble_patch(patch) } else { crate::text_preview::style_patch(patch) };
        app.mutate_project(|pr| pr.update_clip(&id, json!({ "text": p })));
        app.toast(format!("Estilo aplicado: {label}"));
        return;
    }
    let content = if app.text_content.trim().is_empty() { sample.to_string() } else { app.text_content.clone() };
    let ph = app.playhead;
    let p = patch.clone();
    let id = app.mutate_project(|pr| pr.add_text_clip(&content, Some(ph), 3.0, Some(&p))).flatten();
    if let Some(id) = id {
        app.editor.select(Some(id));
        app.toast(format!("Texto añadido: {label}"));
    }
}

pub(crate) fn text_card(ui: &mut egui::Ui, w: f32, label: &str, sample: &str, patch: &Value, active: bool) -> egui::Response {
    let (img, resp) = card(ui, w, w * 0.62, label, active);
    if !ui.is_rect_visible(img) {
        return resp;
    }
    let inner = img.shrink(2.0);
    ui.painter().rect_filled(inner, 5.0, Color32::from_rgb(0x1c, 0x1c, 0x1f));
    let moves = ["animation", "animationOut", "animationLoop"].iter().any(|k| !matches!(paint::str_of(patch, k, "none"), "none" | ""));
    let text = crate::text_preview::sample(sample, patch);
    crate::text_preview::paint(ui, inner, &text, moves && resp.hovered(), 1.5, 3.0);
    resp
}

/// Las tres ranuras de animación: fase, etiqueta, clave del id y de la duración.
pub(crate) const ANIM_SLOTS: [(&str, &str, &str, &str); 3] = [
    ("in", "Entrada", "animation", "animationDuration"),
    ("loop", "Bucle", "animationLoop", "animationLoopDuration"),
    ("out", "Salida", "animationOut", "animationOutDuration"),
];

/// Rejilla de animaciones de una fase; al pasar el ratón se ve la de verdad.
pub(crate) fn anim_grid(ui: &mut egui::Ui, text: &Value, slot: usize) -> Option<Value> {
    let (phase, _, key, _) = ANIM_SLOTS[slot.min(2)];
    let cur = paint::str_of(text, key, "none").to_string();
    let mut items: Vec<Option<&Value>> = vec![None];
    items.extend(cat::text_animations().iter().filter(|a| paint::str_of(a, "phase", "in") == phase).map(Some));
    let mut out = None;
    grid(ui, &items, 74.0, |ui, a, w| {
        let Some(a) = a else {
            let (img, r) = card(ui, w, w * 0.72, "Ninguna", cur == "none" || cur.is_empty());
            let c = img.center();
            let st = Stroke::new(1.6, theme::MUTED);
            ui.painter().circle_stroke(c, 10.0, st);
            ui.painter().line_segment([c + Vec2::new(-7.0, 7.0), c + Vec2::new(7.0, -7.0)], st);
            if r.clicked() {
                out = Some(json!({ key: "none" }));
            }
            return;
        };
        let aid = paint::str_of(a, "id", "");
        let (img, r) = card(ui, w, w * 0.72, paint::str_of(a, "label", aid), cur == aid);
        if ui.is_rect_visible(img) {
            let (v, still, dur) = crate::text_preview::anim_sample(a);
            crate::text_preview::paint(ui, img.shrink(5.0), &v, r.hovered(), still, dur);
        }
        if r.clicked() {
            out = Some(crate::inspector::anim_patch(a));
        }
    });
    out
}

/// Avatares locales (`avatarPanel` de panels.js): un emoji sobre un círculo
/// de color, añadido como clip de sticker en el cursor.
fn avatar_panel(ui: &mut egui::Ui, app: &mut CupApp) {
    hint(ui, "Añade un personaje como capa con fondo de color. Después puedes moverlo, escalarlo y combinarlo con tus videos.");
    ui.add_space(6.0);
    let presets = crate::text_styles::avatar_presets();
    let mut pick: Option<(String, String, String)> = None;
    grid(ui, presets, 92.0, |ui, p, w| {
        let emoji = p["emoji"].as_str().unwrap_or("🙂");
        let name = p["name"].as_str().unwrap_or("");
        let color = p["color"].as_str().unwrap_or("#1d6d78");
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, w + 22.0), Sense::click());
        ui.painter().rect_filled(rect, 8.0, if resp.hovered() { theme::ELEV } else { theme::PANEL2 });
        let art = egui::Rect::from_min_size(rect.min + Vec2::new(8.0, 8.0), Vec2::splat(w - 16.0));
        let bg = Color32::from_hex(color).unwrap_or(theme::ACCENT_SOFT);
        ui.painter().circle_filled(art.center(), art.width() / 2.0, bg);
        let sticker = json!({ "content": emoji, "size": 190 });
        paint::paint_text(&ui.painter().with_clip_rect(art), art, &sticker, (art.width() * 0.55) / 190.0);
        ui.painter().text(egui::pos2(rect.center().x, rect.bottom() - 12.0), egui::Align2::CENTER_CENTER, name, egui::FontId::proportional(11.0), theme::TEXT);
        if resp.on_hover_text(format!("Añadir {name}")).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            pick = Some((emoji.to_string(), name.to_string(), color.to_string()));
        }
    });
    if let Some((emoji, name, color)) = pick {
        let ph = app.playhead;
        let preset = json!({ "content": emoji, "size": 190, "background": color, "shape": "circle", "color": "#ffffff" });
        let id = app
            .mutate_project(|p| {
                let id = p.add_sticker_clip(&emoji, Some(5.0), Some(ph), Some(preset))?;
                p.update_clip(&id, json!({ "x": -28.0, "y": 24.0, "scale": 1.0 }));
                Some(id)
            })
            .flatten();
        if let Some(id) = id {
            app.editor.select(Some(id));
            app.toast(format!("Avatar “{name}” añadido"));
        }
    }
    ui.add_space(8.0);
    hint(ui, "La generación de avatares animados con IA requiere conexión y no está disponible sin conexión.");
}

fn text_panel(ui: &mut egui::Ui, app: &mut CupApp) {
    ui.horizontal_wrapped(|ui| {
        // La pestaña Navidad (5) va junto a los estilos, antes de voz y avatares.
        for (i, l) in [(0u8, "Estilos"), (6, "Plantillas"), (5, "Navidad"), (1, "Burbujas"), (2, "Efectos"), (3, "Texto a voz (Beta)"), (4, "Avatares")] {
            if chip(ui, l, app.text_tab == i).clicked() {
                app.text_tab = i;
            }
        }
    });
    ui.add_space(6.0);
    if app.text_tab == 3 {
        tts_panel(ui, app);
        return;
    }
    if app.text_tab == 4 {
        avatar_panel(ui, app);
        return;
    }
    let sel_text = matches!(selected_clip(app), Some((_, ClipKind::Text)));
    if app.text_tab == 0 {
        if primary_button(ui, "+ Añadir texto predeterminado").clicked() {
            let content = if app.text_content.trim().is_empty() { "Texto".to_string() } else { app.text_content.clone() };
            let ph = app.playhead;
            if let Some(id) = app.mutate_project(|p| p.add_text_clip(&content, Some(ph), 3.0, None)).flatten() {
                app.editor.select(Some(id));
                app.toast("Texto añadido");
            }
        }
        ui.add_space(4.0);
        ui.add(
            egui::TextEdit::multiline(&mut app.text_content)
                .hint_text(crate::i18n::tr("Escribe el texto que se insertará (opcional)"))
                .desired_rows(2)
                .desired_width(f32::INFINITY),
        );
    }
    hint(
        ui,
        if sel_text {
            "Se aplicará al texto seleccionado."
        } else {
            "Haz clic en un estilo para insertarlo en el cursor."
        },
    );
    ui.add_space(4.0);
    search_box(ui, &mut app.text_search, "Buscar estilos");
    ui.add_space(6.0);
    let q = app.text_search.to_lowercase();
    let list: Vec<&Value> = match app.text_tab {
        0 => cat::text_styles().iter().collect(),
        1 => cat::text_bubbles().iter().collect(),
        5 => cat::text_christmas().iter().collect(),
        6 => cat::text_templates().iter().collect(),
        _ => cat::text_effects().iter().collect(),
    };
    // Categorías (Neón, 3D, Retro…) de la pestaña actual.
    let mut cats: Vec<String> = Vec::new();
    for v in &list {
        let c = paint::str_of(v, "cat", "");
        if !c.is_empty() && !cats.iter().any(|x| x == c) {
            cats.push(c.to_string());
        }
    }
    let cat_id = egui::Id::new(("text-cat", app.text_tab));
    let mut cur_cat: String = ui.data_mut(|d| d.get_temp(cat_id)).unwrap_or_default();
    if !cats.is_empty() {
        ui.horizontal_wrapped(|ui| {
            if chip(ui, "Todo", cur_cat.is_empty()).clicked() {
                cur_cat.clear();
            }
            for c in &cats {
                if chip(ui, c, &cur_cat == c).clicked() {
                    cur_cat = c.clone();
                }
            }
        });
        ui.data_mut(|d| d.insert_temp(cat_id, cur_cat.clone()));
        ui.add_space(4.0);
    }
    let list: Vec<&Value> = list
        .into_iter()
        .filter(|v| q.is_empty() || paint::str_of(v, "label", "").to_lowercase().contains(&q))
        .filter(|v| cur_cat.is_empty() || paint::str_of(v, "cat", "") == cur_cat)
        .collect();
    let mut clicked: Option<(String, String, Value, String)> = None;
    let sel_style = app.selected_text_style.clone();
    let min_w = if matches!(app.text_tab, 5 | 6) { 130.0 } else { 92.0 };
    let fallback = if app.text_tab == 1 { "Aa" } else { "ARTE" };
    grid(ui, &list, min_w, |ui, v, w| {
        let id = paint::str_of(v, "id", "").to_string();
        let label = paint::str_of(v, "label", "").to_string();
        let sample = crate::i18n::tr(paint::str_of(v, "sample", fallback)).to_string();
        let patch = v.get("patch").cloned().unwrap_or(json!({}));
        let resp = text_card(ui, w, &label, &sample, &patch, sel_style.as_deref() == Some(id.as_str()));
        if resp.clicked() {
            clicked = Some((label, sample, patch, id));
        }
    });
    if let Some((label, sample, patch, id)) = clicked {
        app.selected_text_style = Some(id);
        apply_text_patch(app, &label, &sample, &patch);
    }

    // Tipografía del texto seleccionado.
    if let Some((id, ClipKind::Text)) = selected_clip(app) {
        let text = app.editor.project().and_then(|p| p.find_clip(&id)).and_then(|(_, c)| c.text.clone()).unwrap_or(json!({}));
        section(ui, "Tipografía");
        let mut patch: Option<Value> = None;
        let font = paint::str_of(&text, "font", "Inter").to_string();
        if let Some(f) = crate::sysfonts::picker(ui, "panel-font", &font) {
            patch = Some(json!({ "font": f }));
        }
        let weight = paint::num_of(&text, "weight", 800.0) as i64;
        egui::ComboBox::from_label("Grosor").selected_text(weight.to_string()).show_ui(ui, |ui| {
            for f in cat::text_weights() {
                let v = f.get("value").and_then(|v| v.as_i64()).unwrap_or(400);
                if ui.selectable_label(v == weight, paint::str_of(f, "label", "")).clicked() {
                    patch = Some(json!({ "weight": v }));
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            let case = paint::str_of(&text, "textCase", "none").to_string();
            for f in cat::text_cases() {
                let v = paint::str_of(f, "value", "");
                if chip(ui, paint::str_of(f, "label", v), v == case).on_hover_text(paint::str_of(f, "title", "")).clicked() {
                    patch = Some(json!({ "textCase": v }));
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            let align = paint::str_of(&text, "align", "center").to_string();
            for f in cat::text_aligns() {
                let v = paint::str_of(f, "value", "");
                if chip(ui, paint::str_of(f, "label", v), v == align).clicked() {
                    patch = Some(json!({ "align": v }));
                }
            }
        });
        section(ui, "Animación");
        let sid = egui::Id::new("panel-anim-slot");
        let mut slot: usize = ui.data_mut(|d| d.get_temp(sid)).unwrap_or(0);
        ui.horizontal_wrapped(|ui| {
            for (i, (_, l, key, _)) in ANIM_SLOTS.iter().enumerate() {
                let set = !matches!(paint::str_of(&text, key, "none"), "none" | "");
                let l = if set { format!("{} •", crate::i18n::tr(l)) } else { crate::i18n::tr(l).to_string() };
                if chip(ui, &l, slot == i).clicked() {
                    slot = i;
                }
            }
            if chip(ui, "Quitar todas", false).clicked() {
                patch = Some(json!({ "animation": "none", "animationLoop": "none", "animationOut": "none" }));
            }
        });
        ui.data_mut(|d| d.insert_temp(sid, slot));
        ui.add_space(4.0);
        if let Some(p) = anim_grid(ui, &text, slot) {
            patch = Some(p);
        }
        if let Some(pt) = patch {
            app.mutate_project(|p| p.update_clip(&id, json!({ "text": pt })));
        }
    }
}

fn tts_panel(ui: &mut egui::Ui, app: &mut CupApp) {
    let v = voices(false);
    let available = v.get("available").and_then(|b| b.as_bool()).unwrap_or(false);
    let list: Vec<Value> = v.get("voices").and_then(|a| a.as_array()).cloned().unwrap_or_default();
    let ready = (available && !list.is_empty()) || (app.tts_chatterbox && crate::services::chatterbox::ready());
    let mut do_install_piper = false;
    let mut do_install_chatterbox = false;
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(crate::i18n::tr("BETA")).size(10.5).strong().color(theme::ACCENT_INK).background_color(theme::ACCENT));
        hint(ui, "En pruebas: puede fallar o sonar raro.");
    });
    if !available {
        egui::Frame::NONE.fill(theme::PANEL2).corner_radius(CornerRadius::from(6)).inner_margin(10).show(ui, |ui| {
            ui.label(egui::RichText::new(crate::i18n::tr("Falta el motor de voz")).color(theme::TEXT).strong());
            hint(ui, "Se usa Piper, un motor local (~25 MB + una voz). No se envía nada a internet. Se descarga una sola vez.");
            ui.horizontal(|ui| {
                if ui.add_enabled(app.voice_busy.is_none(), egui::Button::new(crate::i18n::tr("Descargar motor y voz"))).clicked() {
                    do_install_piper = true;
                }
                if secondary_button(ui, "Volver a buscar").clicked() {
                    voices(true);
                }
            });
            if let Some((msg, p)) = &app.voice_busy {
                hint(ui, msg);
                ui.add(egui::ProgressBar::new(*p).show_percentage());
            }
        });
    } else if list.is_empty() {
        hint(ui, "No hay voces instaladas. Descarga una en «Más voces», abajo.");
    } else {
        if app.tts_voice.is_empty() {
            app.tts_voice = list[0].get("id").and_then(|s| s.as_str()).unwrap_or("").to_string();
        }
        section(ui, "Voz");
        let cur_name = list
            .iter()
            .find(|x| paint::str_of(x, "id", "") == app.tts_voice)
            .map(|x| paint::str_of(x, "name", "").to_string())
            .unwrap_or_default();
        egui::ComboBox::from_id_salt("tts-voice").width(ui.available_width() - 8.0).selected_text(cur_name).show_ui(ui, |ui| {
            for x in &list {
                let id = paint::str_of(x, "id", "");
                let label = format!("{} · {}", paint::str_of(x, "name", id), paint::str_of(x, "lang", ""));
                if ui.selectable_label(id == app.tts_voice, label).on_hover_text(paint::str_of(x, "description", "")).clicked() {
                    app.tts_voice = id.to_string();
                }
            }
        });
    }
    section(ui, "Voz con IA (Chatterbox)");
    if crate::services::chatterbox::ready() {
        ui.horizontal(|ui| {
            ui.checkbox(&mut app.tts_chatterbox, crate::i18n::tr("Usar Chatterbox (IA, clona voces)"));
            if confirm_delete(ui, "chatterbox", "Eliminar", "Chatterbox") {
                match crate::services::chatterbox::uninstall() {
                    Ok(()) => {
                        app.tts_chatterbox = false;
                        app.toast("Chatterbox eliminado");
                    }
                    Err(e) => app.toast_error(e),
                }
            }
        });
        if app.tts_chatterbox {
            ui.horizontal_wrapped(|ui| {
                for (code, label) in crate::services::chatterbox::LANGS {
                    if chip(ui, label, app.tts_cb_lang == *code).clicked() {
                        app.tts_cb_lang = code.to_string();
                    }
                }
            });
            hint(ui, "Para clonar una voz, elige un audio limpio de ~10 s (solo voces que tengas derecho a usar). Sin audio usa la voz por defecto. Tarda: carga el modelo en cada generación.");
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut app.tts_cb_ref).hint_text(crate::i18n::tr("Audio de referencia (opcional)")).desired_width(ui.available_width() - 90.0));
                if secondary_button(ui, "Elegir…").clicked() {
                    if let Some(p) = rfd::FileDialog::new().add_filter("Audio", &["wav", "mp3", "m4a", "flac", "ogg"]).pick_file() {
                        app.tts_cb_ref = p.display().to_string();
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(crate::i18n::tr("Expresividad")).color(theme::MUTED));
                ui.add(egui::Slider::new(&mut app.tts_cb_exag, 0.25..=1.5).step_by(0.05));
            });
        }
    } else {
        hint(ui, "Opcional y pesado: necesita Python 3.10–3.12 y descarga varios GB (PyTorch + modelo). Todo en local, gratis (licencia MIT). Puede clonar una voz a partir de un audio.");
        if ui.add_enabled(app.voice_busy.is_none(), egui::Button::new(crate::i18n::tr("Instalar Chatterbox"))).clicked() {
            do_install_chatterbox = true;
        }
        if let Some((msg, p)) = &app.voice_busy {
            hint(ui, msg);
            ui.add(egui::ProgressBar::new(*p));
        }
    }
    section(ui, "Texto");
    ui.add(egui::TextEdit::multiline(&mut app.tts_text).hint_text(crate::i18n::tr("Escribe lo que quieres que se lea")).desired_rows(4).desired_width(f32::INFINITY));
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(crate::i18n::tr("Velocidad")).color(theme::MUTED));
        ui.add(egui::Slider::new(&mut app.tts_speed, 0.5..=2.0).step_by(0.05).suffix("×"));
    });
    section(ui, "Estilo de voz");
    hint(ui, "Cambia el tono como en los vídeos de TikTok (ardilla, grave, robot…). Se aplica con FFmpeg, sin internet.");
    ui.horizontal_wrapped(|ui| {
        for s in crate::services::voices::STYLES {
            if chip(ui, s.label, app.tts_style == s.id).clicked() {
                app.tts_style = s.id.to_string();
            }
        }
    });
    ui.add_space(4.0);
    ui.checkbox(&mut app.tts_captions, crate::i18n::tr("Añadir subtítulos automáticos (karaoke)"));
    ui.add_space(6.0);
    ui.add_enabled_ui(ready && !app.tts_busy && !app.tts_text.trim().is_empty(), |ui| {
        if primary_button(ui, if app.tts_busy { "Generando…" } else { "Generar voz y añadir" }).clicked() {
            app.generate_tts();
        }
    });
    if app.tts_busy {
        ui.spinner();
    }

    let piper_models = cupcraft_tts::models_dir(&CupApp::tts_root());
    if available && piper_models.is_none() {
        section(ui, "Más voces");
        hint(ui, "Opcional: motor Piper (~25 MB + una voz) para más voces. No se envía nada a internet.");
        if ui.add_enabled(app.voice_busy.is_none(), egui::Button::new(crate::i18n::tr("Descargar motor y voz"))).clicked() {
            do_install_piper = true;
        }
        if let Some((msg, p)) = &app.voice_busy {
            ui.add(egui::ProgressBar::new(*p).text(msg.clone()));
        }
    }
    if available && piper_models.is_some() {
        section(ui, "Más voces");
        hint(ui, "Voces de la colección pública de Piper (Hugging Face). Solo se descargan cuando pulsas el botón.");
        let models = piper_models;
        let mut to_install = None;
        let mut to_remove: Option<(std::path::PathBuf, &str)> = None;
        for cv in crate::services::voices::CATALOG {
            let have = models.as_deref().map(|m| crate::services::voices::installed(m, cv.id)).unwrap_or(false);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(crate::i18n::tr(&cv.label)).color(theme::TEXT));
                ui.label(egui::RichText::new(crate::i18n::tr(&cv.size)).color(theme::MUTED));
                if have {
                    ui.label(egui::RichText::new(crate::i18n::tr("Instalada")).color(theme::MUTED));
                    if confirm_delete(ui, cv.id, "Eliminar", cv.label) {
                        to_remove = models.as_deref().map(|m| (m.to_path_buf(), cv.id));
                    }
                } else if ui.add_enabled(app.voice_busy.is_none(), egui::Button::new(crate::i18n::tr("Descargar"))).clicked() {
                    to_install = Some(cv.id);
                }
            });
        }
        if let Some((msg, p)) = &app.voice_busy {
            ui.add(egui::ProgressBar::new(*p).text(msg.clone()));
        }
        if let Some(id) = to_install {
            app.install_voice(id);
        }
        if let Some((m, id)) = to_remove {
            match crate::services::voices::remove_voice(&m, id) {
                Ok(()) => app.toast("Voz eliminada"),
                Err(e) => app.toast_error(e),
            }
            voices(true);
        }
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(crate::i18n::tr("Motor Piper y todas sus voces")).color(theme::MUTED));
            if confirm_delete(ui, "piper-all", "Eliminar todo", "el motor y las voces") {
                if let Some(m) = cupcraft_tts::models_dir(&CupApp::tts_root()) {
                    match crate::services::voices::uninstall_piper(&m) {
                        Ok(()) => app.toast("Motor de voz eliminado"),
                        Err(e) => app.toast_error(e),
                    }
                    voices(true);
                }
            }
        });
    }
    if do_install_piper {
        app.install_piper();
    }
    if do_install_chatterbox {
        app.install_chatterbox();
    }
}

// ----------------------------------------------------------------------
// Stickers
// ----------------------------------------------------------------------

/// Pestañas del panel de stickers: «Animados», «Mis stickers» (los del
/// usuario), las categorías del catálogo de imágenes (`sticker_data`) y, al
/// final, «Emojis» (los de texto de siempre).
fn sticker_tabs() -> Vec<&'static str> {
    let mut tabs = vec!["Animados", "Mis stickers"];
    tabs.extend(crate::sticker_data::STICKER_CATS.iter().map(|(_, n)| *n));
    tabs.push("Emojis");
    tabs.push("Formas");
    tabs
}

fn stickers_panel(ui: &mut egui::Ui, app: &mut CupApp) {
    use crate::sticker_data::{StickerAsset, STICKERS, STICKER_CATS};
    use crate::sticker_lib;
    search_box(ui, &mut app.sticker_search, "Buscar stickers");
    ui.add_space(6.0);
    let q = app.sticker_search.trim().to_lowercase();
    let tabs = sticker_tabs();
    let shapes_tab = tabs.len() - 1;
    let emoji_tab = tabs.len() - 2;
    if q.is_empty() {
        ui.horizontal_wrapped(|ui| {
            for (i, name) in tabs.iter().enumerate() {
                if chip(ui, name, app.sticker_group.min(shapes_tab) == i).clicked() {
                    app.sticker_group = i;
                    if i == 1 {
                        // Recoge lo que el usuario haya copiado a mano en la carpeta.
                        sticker_lib::reload_user_stickers();
                    }
                }
            }
        });
        ui.add_space(8.0);
    }
    let tab = app.sticker_group.min(shapes_tab);
    if q.is_empty() && tab == shapes_tab {
        crate::shapes::panel(ui, app);
        return;
    }
    if q.is_empty() && tab == 1 {
        ui.horizontal_wrapped(|ui| {
            if ui.button(crate::i18n::tr("Importar mis stickers")).clicked() {
                if let Some(files) = rfd::FileDialog::new().add_filter("PNG, GIF, WebP, JPG", &["png", "gif", "webp", "jpg", "jpeg"]).pick_files() {
                    match sticker_lib::import_user_stickers(&files) {
                        Ok(n) => app.toast(format!("{} {n}", crate::i18n::tr("Stickers importados:"))),
                        Err(e) => app.toast_error(format!("{}: {e}", crate::i18n::tr("No se pudieron importar los stickers"))),
                    }
                }
            }
            if ui.button(crate::i18n::tr("Abrir carpeta")).clicked() {
                sticker_lib::open_user_dir();
            }
        });
        hint(ui, "Tus propios stickers y memes (PNG, GIF animado, WebP o JPG). Se guardan en tu equipo y se ven en todos tus proyectos.");
        ui.add_space(6.0);
    }

    // Stickers de imagen (3D y animados).
    let list: Vec<&'static StickerAsset> = if !q.is_empty() {
        let cat_hit = |c: &str| STICKER_CATS.iter().any(|(id, n)| *id == c && crate::i18n::tr(n).to_lowercase().contains(&q));
        let mine = sticker_lib::user_stickers().into_iter().filter(|s| sticker_lib::matches(s, &q));
        mine.chain(STICKERS.iter().filter(|s| !s.alias && (sticker_lib::matches(s, &q) || cat_hit(s.cat)))).collect()
    } else if tab == 0 {
        STICKERS.iter().filter(|s| s.animated && !s.alias).collect()
    } else if tab == 1 {
        sticker_lib::user_stickers()
    } else if tab < emoji_tab {
        sticker_lib::by_cat(STICKER_CATS[tab - 2].0).collect()
    } else {
        Vec::new()
    };
    if q.is_empty() && tab == 1 && list.is_empty() {
        hint(ui, "Aún no tienes stickers propios: pulsa «Importar mis stickers» o copia imágenes en la carpeta.");
    }
    let mut pick_img: Option<&'static StickerAsset> = None;
    let mut budget = 6usize;
    grid(ui, &list, 64.0, |ui, s, w| {
        let s: &'static StickerAsset = s;
        let (rect, resp) = ui.allocate_exact_size(Vec2::splat(w), Sense::click());
        ui.painter().rect_filled(rect, 6.0, if resp.hovered() { theme::ELEV } else { theme::PANEL2 });
        let art = rect.shrink(w * 0.1);
        if ui.is_rect_visible(rect) && !sticker_lib::paint_thumb(ui, art, s, &mut budget) {
            ui.painter().circle_filled(rect.center(), w * 0.18, theme::ELEV);
        }
        if s.animated {
            let badge = Rect::from_min_size(rect.right_top() + Vec2::new(-26.0, 4.0), Vec2::new(22.0, 12.0));
            ui.painter().rect_filled(badge, 3.0, Color32::from_black_alpha(150));
            ui.painter().text(badge.center(), egui::Align2::CENTER_CENTER, "GIF", egui::FontId::proportional(8.5), Color32::WHITE);
        }
        let tip = if s.animated { format!("{} · {}", sticker_lib::display_name(s), crate::i18n::tr("Sticker animado")) } else { sticker_lib::display_name(s).to_string() };
        if resp.on_hover_text(tip).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            pick_img = Some(s);
        }
    });
    if let Some(s) = pick_img {
        app.add_image_sticker(s);
    }

    // Emojis de texto: en su pestaña o como resultados de la búsqueda.
    let emojis: Vec<&str> = if !q.is_empty() {
        STICKER_GROUPS.iter().filter(|(n, _)| crate::i18n::tr(n).to_lowercase().contains(&q) || "emojis".contains(&q)).flat_map(|(_, l)| l.iter().copied()).collect()
    } else if tab == emoji_tab {
        STICKER_GROUPS.iter().flat_map(|(_, l)| l.iter().copied()).collect()
    } else {
        Vec::new()
    };
    if !q.is_empty() && list.is_empty() && emojis.is_empty() {
        hint(ui, "No hay stickers que coincidan");
    }
    let mut pick = None;
    grid(ui, &emojis, 52.0, |ui, e, w| {
        let (rect, resp) = ui.allocate_exact_size(Vec2::splat(w), Sense::click());
        ui.painter().rect_filled(rect, 6.0, if resp.hovered() { theme::ELEV } else { theme::PANEL2 });
        let sticker = json!({ "content": e, "size": 160 });
        paint::paint_text(ui.painter(), rect, &sticker, (w * 0.55) / 160.0);
        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            pick = Some(e.to_string());
        }
    });
    ui.add_space(6.0);
    hint(ui, "Stickers: Microsoft Fluent Emoji 3D (MIT) y Google Noto Emoji Animation (CC BY 4.0).");
    hint(ui, "Memes de texto, flechas y bocadillos: creados para cupcraft (fuentes Anton y Bangers, SIL OFL).");
    hint(ui, "Más stickers: OpenMoji (CC BY-SA 4.0), Kenney Emotes Pack y Tiny RPG Emoji Pack de tiopalada (CC0).");
    if let Some(e) = pick {
        let ph = app.playhead;
        if let Some(id) = app.mutate_project(|p| p.add_sticker_clip(&e, Some(3.0), Some(ph), None)).flatten() {
            app.editor.select(Some(id));
            app.toast(format!("Sticker añadido {e}"));
        }
    }
}

// ----------------------------------------------------------------------
// Efectos
// ----------------------------------------------------------------------

/// Categorías de la biblioteca que tienen sentido como capa sobre todo el
/// fotograma (las de texto y croma se aplican desde el inspector del clip).
/// Efectos que solo tienen sentido sobre un clip (no como capa).
pub(crate) const CLIP_ONLY_FX: &[&str] = &["mov_scaleassist", "mov_framerate"];
/// «Movimiento» (vibración, sacudida, oscilar, girar…) también va como capa:
/// sacude todo lo que hay debajo; en el clip sigue en Animación → Movimiento.
pub(crate) const LAYER_FX_CATS: &[&str] = &["Color", "Desenfoque", "Distorsión", "Estilizar", "Ruido", "Repetir", "Ritmo", "3D", "Movimiento"];

fn effects_panel(ui: &mut egui::Ui, app: &mut CupApp) {
    search_box(ui, &mut app.effect_search, "Buscar efectos");
    ui.add_space(6.0);
    let mut groups: Vec<&str> = vec!["Todo", "Populares", "Tendencias"];
    groups.extend(LAYER_FX_CATS.iter().copied());
    groups.extend(crate::combo_fx::CATS.iter().copied());
    let active = app.effect_search.is_empty().then_some(app.effect_group as usize);
    let key = format!("{}|{}", app.effect_group, app.effect_search);
    if let Some(i) = side_layout(ui, "fx", &groups, active, &key, |ui| effects_list(ui, app)) {
        app.effect_group = i as u8;
        app.effect_search.clear();
    }
}

fn effects_list(ui: &mut egui::Ui, app: &mut CupApp) {
    hint(ui, "El efecto se añade como capa en el cursor y afecta a todo lo que hay debajo (vídeo, imágenes, texto y stickers).");
    ui.add_space(4.0);
    let q = app.effect_search.to_lowercase();
    let hit = |l: &str| q.is_empty() || l.to_lowercase().contains(&q);
    // «Todo» o una búsqueda miran en todos los grupos; si no, solo en el elegido.
    let mut list: Vec<(&'static str, &'static str)> = Vec::new();
    let g = app.effect_group as usize;
    let all = g == 0 || !q.is_empty();
    if g == 1 || all {
        list.extend(POST_FX.iter().filter(|(_, l, _)| hit(l)).map(|(i, l, _)| (*i, *l)));
    }
    if g == 2 || all {
        list.extend(CAPCUT_FX.iter().filter(|(_, l, _)| hit(l)).map(|(i, l, _)| (*i, *l)));
    }
    for (n, cat) in LAYER_FX_CATS.iter().enumerate() {
        if g == n + 3 || all {
            list.extend(crate::fx_library::in_category(cat).filter(|d| !d.approx && !CLIP_ONLY_FX.contains(&d.id) && hit(d.label)).map(|d| (d.id, d.label)));
        }
    }
    for (n, cat) in crate::combo_fx::CATS.iter().enumerate() {
        if g == n + 3 + LAYER_FX_CATS.len() || all {
            list.extend(crate::combo_fx::in_category(cat).filter(|c| hit(c.label)).map(|c| (c.id, c.label)));
        }
    }
    let mut seen = std::collections::HashSet::new();
    list.retain(|(id, _)| seen.insert(*id));
    if list.is_empty() {
        hint(ui, "No hay efectos que coincidan.");
    }
    let mut pick = None;
    grid(ui, &list, 92.0, |ui, (id, label), w| {
        let (img, resp) = card(ui, w, w * 0.62, label, false);
        if !ui.is_rect_visible(img) {
            return;
        }
        let p = ui.painter_at(img);
        // Al pasar el cursor: el efecto en vivo; si no, la miniatura fija.
        let tex = if resp.hovered() {
            Some(crate::inspector_clip::layer_live(ui.ctx(), id, ui.input(|i| i.time)).id())
        } else {
            crate::inspector_clip::layer_thumb(ui.ctx(), id)
        };
        crate::filter_preview::paint_thumb(&p, img, tex);
        let resp = resp.on_hover_ui(|ui| {
            crate::inspector_clip::big_preview(ui, label, |ctx, t, w, h| crate::inspector_clip::layer_live_sized(ctx, id, t % 4.0, w, h, "fxlayerlive_big"))
        });
        if resp.clicked() {
            pick = Some((id.to_string(), label.to_string()));
        }
    });
    if let Some((id, label)) = pick {
        let ph = app.playhead;
        if let Some(cid) = app.mutate_project(|p| p.add_effect_clip(&id, &label, Some(4.0), Some(ph), Some(1.0))).flatten() {
            app.editor.select(Some(cid));
        }
        app.toast(format!("Efecto añadido: {label}"));
    }
}

// ----------------------------------------------------------------------
// Transiciones
// ----------------------------------------------------------------------

/// `TRANSITION_FADES` de la web: solo las básicas llevan fundidos.
pub(crate) fn transition_fades(id: &str) -> (f64, f64) {
    match id {
        "fade" => (0.6, 0.6),
        "dissolve" => (0.8, 0.4),
        "black" => (0.9, 0.9),
        "white" => (0.7, 0.7),
        "flash" => (0.25, 0.25),
        _ => (0.0, 0.0),
    }
}

/// Parche para poner la transición `tid` (o "none") de `d` segundos en `clip`.
/// La transición es de ENTRADA: solo toca el fundido de entrada (que dura lo
/// mismo que la transición) y retira los fundidos que dejó la transición
/// anterior, sin pisar los que el usuario puso a mano.
pub(crate) fn transition_patch(clip: &cupcraft_core::Clip, tid: &str, d: f64) -> Value {
    let old = clip.extra.get("transition").and_then(Value::as_str).unwrap_or("none");
    let old_d = clip.extra.get("transitionDuration").and_then(Value::as_f64).unwrap_or(0.6);
    let (ofi, ofo) = transition_fades(old);
    let near = |a: f64, b: f64| (a - b).abs() < 0.011;
    let from_old_in = ofi > 0.0 && (near(clip.fade_in, ofi) || near(clip.fade_in, old_d));
    let (fi, _) = transition_fades(tid);
    let fade_in = if fi > 0.0 { d } else if from_old_in { 0.0 } else { clip.fade_in };
    let fade_out = if ofo > 0.0 && near(clip.fade_out, ofo) { 0.0 } else { clip.fade_out };
    let mut patch = json!({ "transition": tid, "transitionDuration": d, "fadeIn": fade_in, "fadeOut": fade_out });
    if tid == "none" {
        patch["transitionLead"] = json!(0.0);
    }
    patch
}

/// Duración al elegir `id`: las de la biblioteca traen la suya (un latigazo es
/// corto, una caída de confeti larga); si ya está puesta manda el deslizador.
fn pick_duration(id: &str, current: &str, slider: f64) -> f64 {
    match crate::services::trans_gl::find(id) {
        Some(t) if id != current => t.duration,
        _ => slider,
    }
}

/// Última transición elegida (para «Aplicar a todos» sin clip seleccionado).
static LAST_TRANSITION: Mutex<String> = Mutex::new(String::new());

fn transitions_panel(ui: &mut egui::Ui, app: &mut CupApp) {
    search_box(ui, &mut app.transition_search, "Buscar transiciones");
    ui.add_space(6.0);
    let cats: Vec<&str> = transition_cats().iter().map(|c| &**c).collect();
    let active = if app.transition_search.is_empty() { cats.iter().position(|c| app.transition_category == *c) } else { None };
    let key = format!("{}|{}", app.transition_category, app.transition_search);
    if let Some(i) = side_layout(ui, "trans", &cats, active, &key, |ui| transitions_list(ui, app)) {
        app.transition_category = cats[i].to_string();
        app.transition_search.clear();
    }
}

fn transitions_list(ui: &mut egui::Ui, app: &mut CupApp) {
    let mut dur_changed = false;
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(crate::i18n::tr("Duración")).color(theme::MUTED));
        let r = ui.add(egui::Slider::new(&mut app.transition_duration, 0.3..=3.0).step_by(0.1).suffix(" s"));
        dur_changed = r.drag_stopped() || (r.changed() && !r.dragged());
    });
    let sel = selected_clip(app);
    let current = sel
        .as_ref()
        .and_then(|(id, _)| app.editor.project()?.find_clip(id).map(|(_, c)| c.extra.get("transition").and_then(|v| v.as_str()).unwrap_or("").to_string()))
        .unwrap_or_default();
    hint(
        ui,
        if sel.is_some() {
            "Se aplica en el corte, entre el clip anterior y el seleccionado. También puedes pulsar «+» en el corte de la línea de tiempo."
        } else {
            "Selecciona un clip en la línea de tiempo para aplicar una transición."
        },
    );
    ui.add_space(4.0);
    // Mover la duración con una transición puesta la cambia en el propio clip.
    if let (true, Some((cid, _))) = (dur_changed && !current.is_empty() && current != "none", &sel) {
        let d = app.transition_duration as f64;
        app.mutate_project(|p| {
            if let Some(patch) = p.find_clip(cid).map(|(_, c)| transition_patch(c, &current, d)) {
                p.update_clip(cid, patch);
            }
        });
    }
    let q = app.transition_search.trim().to_lowercase();
    let list: Vec<&(&str, &str, &str)> = all_transitions()
        .iter()
        .filter(|(_, l, c)| if q.is_empty() { app.transition_category == "Todos" || *c == app.transition_category } else { l.to_lowercase().contains(&q) || c.to_lowercase().contains(&q) })
        .collect();
    let mut pick = None;
    grid(ui, &list, 80.0, |ui, (id, label, _), w| {
        let (img, resp) = card(ui, w, w * 0.62, label, current == *id);
        if !ui.is_rect_visible(img) {
            return;
        }
        let p = ui.painter_at(img);
        // Miniatura: la transición real detenida a mitad de camino.
        crate::filter_preview::paint_thumb(&p, img, crate::trans_preview::thumb(ui.ctx(), id));
        // Al pasar el cursor: la transición real animada en la propia tarjeta.
        if resp.hovered() {
            if let Some(tex) = crate::trans_preview::frame(ui.ctx(), id, pick_duration(id, &current, app.transition_duration as f64)) {
                let r = img.shrink(1.0);
                p.rect_filled(r, 4.0, Color32::BLACK);
                let fit = (r.width() / 16.0).min(r.height() / 9.0);
                let dst = Rect::from_center_size(r.center(), Vec2::new(16.0 * fit, 9.0 * fit));
                p.image(tex, dst, Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
            }
        }
        if resp.clicked() {
            pick = Some((id.to_string(), label.to_string()));
        }
    });
    if let Some((tid, _)) = &pick {
        if let Ok(mut last) = LAST_TRANSITION.lock() {
            *last = tid.clone();
        }
    }
    if let Some((tid, label)) = pick {
        match sel {
            Some((cid, _)) => {
                let d = pick_duration(&tid, &current, app.transition_duration as f64);
                app.transition_duration = d as _;
                app.mutate_project(|p| {
                    if let Some(patch) = p.find_clip(&cid).map(|(_, c)| transition_patch(c, &tid, d)) {
                        p.update_clip(&cid, patch);
                    }
                });
                app.toast(format!("Transición aplicada: {label}"));
            }
            None => app.toast("Selecciona un clip para aplicar la transición"),
        }
    }
    // «Aplicar a todos»: la transición del clip seleccionado (o la última
    // elegida) a todos los clips de vídeo e imagen del proyecto.
    let all_tid = if !current.is_empty() && current != "none" {
        current.clone()
    } else {
        LAST_TRANSITION.lock().map(|s| s.clone()).unwrap_or_default()
    };
    if !all_tid.is_empty() {
        ui.add_space(6.0);
        let label = transition_label(&all_tid).unwrap_or("");
        if primary_button(ui, &format!("Aplicar a todos · {label}")).clicked() {
            let d = app.transition_duration as f64;
            let tid = all_tid.clone();
            let n = app
                .mutate_project(|p| {
                    let ids: Vec<String> = p
                        .tracks
                        .iter()
                        .flat_map(|t| t.clips.iter())
                        .filter(|c| matches!(c.kind, ClipKind::Video | ClipKind::Image))
                        .map(|c| c.id.clone())
                        .collect();
                    for id in &ids {
                        if let Some(patch) = p.find_clip(id).map(|(_, c)| transition_patch(c, &tid, d)) {
                            p.update_clip(id, patch);
                        }
                    }
                    ids.len()
                })
                .unwrap_or(0);
            app.toast(format!("Transición «{label}» aplicada a {n} clips"));
        }
    }
    if let Some((cid, _)) = selected_clip(app) {
        if !current.is_empty() && current != "none" {
            ui.add_space(4.0);
            if secondary_button(ui, "Quitar transición").clicked() {
                app.mutate_project(|p| {
                    let patch = p.find_clip(&cid).map(|(_, c)| {
                        let d = c.extra.get("transitionDuration").and_then(Value::as_f64).unwrap_or(0.6);
                        transition_patch(c, "none", d)
                    });
                    if let Some(patch) = patch {
                        p.update_clip(&cid, patch);
                    }
                });
                app.toast("Transición eliminada");
            }
        }
    }
}

// ----------------------------------------------------------------------
// Subtítulos
// ----------------------------------------------------------------------

fn caption_patch(style: &Value) -> Value {
    let mut o = crate::text_preview::clean_style();
    o.insert("size".into(), json!(56));
    o.insert("weight".into(), json!(600));
    o.insert("shadow".into(), json!(true));
    o.insert("y".into(), json!(34));
    if let Some(s) = style.as_object() {
        for (k, v) in s {
            let skip = matches!(k.as_str(), "id" | "label" | "cat" | "kara" | "sample") || (k == "highlight" && v.as_str() == Some(""));
            if !skip {
                o.insert(k.clone(), v.clone());
            }
        }
    }
    Value::Object(o)
}

/// Resalte por palabra elegido en el panel (`null` si está apagado).
fn caption_kara(app: &CupApp) -> Value {
    if app.caption_karaoke {
        json!({ "color": app.caption_karaoke_color, "mode": app.caption_karaoke_mode })
    } else {
        Value::Null
    }
}

fn caption_style(app: &CupApp) -> Value {
    cat::caption_styles().iter().find(|s| paint::str_of(s, "id", "") == app.caption_style).cloned().unwrap_or(json!({}))
}

/// ¿Es un subtítulo (y no un título suelto)?
fn is_caption(c: &cupcraft_core::Clip) -> bool {
    c.kind == ClipKind::Text && c.text.as_ref().is_some_and(|t| t.get("caption").and_then(Value::as_bool).unwrap_or(false) || t.get("words").is_some_and(Value::is_array))
}

/// Subtítulos del proyecto en orden: (id, inicio, duración, texto).
fn caption_clips(app: &CupApp) -> Vec<(String, f64, f64, String)> {
    let Some(p) = app.editor.project() else { return Vec::new() };
    let mut v: Vec<_> = p
        .tracks
        .iter()
        .flat_map(|t| t.clips.iter())
        .filter(|c| is_caption(c))
        .map(|c| (c.id.clone(), c.start, c.duration, c.text.as_ref().map(|t| paint::str_of(t, "content", "").to_string()).unwrap_or_default()))
        .collect();
    v.sort_by(|a, b| a.1.total_cmp(&b.1));
    v
}

/// Lleva el estilo y el resalte elegidos a los subtítulos que ya existen.
/// Con `style` a `false` solo cambia el resalte.
fn restyle_captions(app: &mut CupApp, style: bool) {
    let clips = caption_clips(app);
    if clips.is_empty() {
        return;
    }
    let mut patch = if style { caption_patch(&caption_style(app)) } else { json!({}) };
    if let Some(o) = patch.as_object_mut() {
        // La altura que haya puesto el usuario se queda.
        o.remove("y");
    }
    let kara = caption_kara(app);
    patch["karaoke"] = kara.clone();
    patch["caption"] = json!(true);
    app.mutate_project(|p| {
        for (id, _, dur, content) in &clips {
            let has = p.find_clip(id).and_then(|(_, c)| c.text.as_ref()).is_some_and(|t| t.get("words").is_some_and(Value::is_array));
            let mut t = patch.clone();
            if !has && !kara.is_null() {
                t["words"] = json!(crate::karaoke::even_words(content, *dur));
            }
            p.update_clip(id, json!({ "text": t }));
        }
    });
}

pub fn apply_captions(app: &mut CupApp, items: Vec<Value>, replace: bool) {
    let mut patch = caption_patch(&caption_style(app));
    patch["caption"] = json!(true);
    let mut items = items;
    if app.caption_karaoke {
        // Karaoke: cada subtítulo guarda los tiempos de sus palabras (los de
        // Whisper si los hay; si no, repartidos por longitud).
        patch["karaoke"] = caption_kara(app);
        for it in &mut items {
            if it.get("words").is_some() {
                continue;
            }
            let start = it.get("start").and_then(Value::as_f64).unwrap_or(0.0);
            let dur = it.get("duration").and_then(Value::as_f64).or_else(|| it.get("end").and_then(Value::as_f64).map(|e| e - start)).unwrap_or(2.0);
            let text = it.get("text").and_then(Value::as_str).unwrap_or("").to_string();
            it["words"] = json!(crate::karaoke::even_words(&text, dur.max(0.4)));
        }
    }
    let sid = app.caption_style.clone();
    let n = app
        .mutate_project(|p| {
            let ids = p.add_subtitle_clips(&items, Some(&sid), replace);
            for id in &ids {
                p.update_clip(id, json!({ "text": patch.clone() }));
            }
            ids.len()
        })
        .unwrap_or(0);
    if n > 0 {
        app.toast(format!("{n} subtítulo(s) añadido(s)"));
    } else {
        app.toast("No hay texto para crear subtítulos");
    }
}

/// Subtítulos en SRT, VTT, LRC o ASS, según la extensión.
fn export_captions(items: &[(String, f64, f64, String)], ext: &str) -> String {
    let hms = |t: f64, sep: char| {
        let ms = (t.max(0.0) * 1000.0).round() as u64;
        format!("{:02}:{:02}:{:02}{sep}{:03}", ms / 3_600_000, ms / 60_000 % 60, ms / 1000 % 60, ms % 1000)
    };
    let ass = |t: f64| {
        let cs = (t.max(0.0) * 100.0).round() as u64;
        format!("{}:{:02}:{:02}.{:02}", cs / 360_000, cs / 6000 % 60, cs / 100 % 60, cs % 100)
    };
    let mut out = match ext {
        "vtt" => "WEBVTT\n\n".to_string(),
        "ass" => concat!(
            "[Script Info]\nScriptType: v4.00+\nPlayResX: 1920\nPlayResY: 1080\n\n[V4+ Styles]\n",
            "Format: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ",
            "ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding\n",
            "Style: Default,Arial,64,&H00FFFFFF,&H000000FF,&H00000000,&H80000000,-1,0,0,0,100,100,0,0,1,3,1,2,60,60,70,1\n\n",
            "[Events]\nFormat: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\n"
        )
        .to_string(),
        _ => String::new(),
    };
    for (i, (_, start, dur, text)) in items.iter().enumerate() {
        let end = start + dur;
        let text = text.trim();
        out += &match ext {
            "vtt" => format!("{} --> {}\n{text}\n\n", hms(*start, '.'), hms(end, '.')),
            "lrc" => {
                let cs = (start.max(0.0) * 100.0).round() as u64;
                format!("[{:02}:{:02}.{:02}]{}\n", cs / 6000, cs / 100 % 60, cs % 100, text.replace('\n', " "))
            }
            "ass" => format!("Dialogue: 0,{},{},Default,,0,0,0,,{}\n", ass(*start), ass(end), text.replace('\n', "\\N")),
            _ => format!("{}\n{} --> {}\n{text}\n\n", i + 1, hms(*start, ','), hms(end, ',')),
        };
    }
    out
}

fn parse_srt_time(s: &str) -> Option<f64> {
    let s = s.trim().replace(',', ".");
    let parts: Vec<&str> = s.split(':').collect();
    // WebVTT permite omitir las horas: MM:SS.mmm.
    if !(2..=3).contains(&parts.len()) {
        return None;
    }
    parts.iter().try_fold(0.0, |acc, p| Some(acc * 60.0 + p.parse::<f64>().ok()?))
}

/// Lector SRT/VTT mínimo.
pub fn parse_srt(text: &str) -> Vec<Value> {
    let mut out = Vec::new();
    let norm = text.replace("\r\n", "\n");
    for block in norm.split("\n\n") {
        let lines: Vec<&str> = block.lines().filter(|l| !l.trim().is_empty()).collect();
        let Some(ti) = lines.iter().position(|l| l.contains("-->")) else { continue };
        let (a, b) = lines[ti].split_once("-->").unwrap_or(("", ""));
        let b = b.split_whitespace().next().unwrap_or("");
        let (Some(start), Some(end)) = (parse_srt_time(a), parse_srt_time(b)) else { continue };
        let body = lines[ti + 1..].join("\n");
        if body.trim().is_empty() {
            continue;
        }
        out.push(json!({ "text": body, "start": start, "end": end }));
    }
    out
}

/// Clips de vídeo/audio con medio, para elegir qué transcribir: (id, nombre, duración).
fn transcribable_clips(app: &CupApp) -> Vec<(String, String, f64)> {
    let Some(p) = app.editor.project() else { return Vec::new() };
    p.tracks
        .iter()
        .flat_map(|t| t.clips.iter())
        .filter(|c| matches!(c.kind, ClipKind::Video | ClipKind::Audio) && c.media_id.is_some())
        .map(|c| (c.id.clone(), c.name.clone(), c.duration))
        .collect()
}

fn fmt_dur(s: f64) -> String {
    let t = s.max(0.0).round() as u64;
    format!("{:02}:{:02}", t / 60, t % 60)
}

/// Diálogo «Generador de subtítulos con IA»: clip, idioma, efecto (con vista previa animada),
/// estado del modelo Whisper y botón de inicio.
fn caption_dialog(ctx: &egui::Context, app: &mut CupApp) {
    let Some(mut clip) = app.caption_dialog.clone() else { return };
    let clips = transcribable_clips(app);
    let mut open = true;
    let mut start = false;
    let mut cancel = false;
    let mut install = false;
    let ready = crate::services::whisper::ready();
    egui::Window::new("Generador de subtítulos con IA")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .default_width(470.0)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            let w = ui.available_width();
            section(ui, "Vídeo / Audio a transcribir");
            let cur = clips.iter().find(|c| c.0 == clip).map(|c| format!("{} ({})", c.1, fmt_dur(c.2))).unwrap_or_else(|| "Sin clips de vídeo o audio".into());
            egui::ComboBox::from_id_salt("cap-dlg-clip").width(w - 8.0).selected_text(cur).show_ui(ui, |ui| {
                for (id, name, dur) in &clips {
                    if ui.selectable_label(*id == clip, format!("{name} ({})", fmt_dur(*dur))).clicked() {
                        clip = id.clone();
                    }
                }
            });
            section(ui, "Idioma de la voz");
            let langs = [("auto", "Detectar"), ("es", "Español (es)"), ("en", "Inglés (en)"), ("fr", "Francés (fr)"), ("de", "Alemán (de)"), ("it", "Italiano (it)"), ("pt", "Portugués (pt)")];
            let curl = langs.iter().find(|l| l.0 == app.whisper_lang).map(|l| l.1).unwrap_or("Detectar");
            egui::ComboBox::from_id_salt("cap-dlg-lang").width(w - 8.0).selected_text(curl).show_ui(ui, |ui| {
                for (id, label) in langs {
                    ui.selectable_value(&mut app.whisper_lang, id.to_string(), label);
                }
            });
            section(ui, "Efecto de los subtítulos");
            let cw = (w - 24.0) / 2.0;
            let look = caption_patch(&caption_style(app));
            egui::ScrollArea::vertical().id_salt("fx-presets-scroll").max_height(222.0).show(ui, |ui| {
            egui::Grid::new("fx-presets").num_columns(2).spacing([10.0, 8.0]).show(ui, |ui| {
                for (i, (_, label, kara, mode)) in crate::karaoke::PRESETS.iter().enumerate() {
                    let sel = app.caption_preset == i;
                    let (rect, resp) = ui.allocate_exact_size(Vec2::new(cw, 62.0), Sense::click());
                    if ui.is_rect_visible(rect) {
                        ui.painter().rect_filled(rect, 6.0, Color32::from_rgb(0x1b, 0x1d, 0x24));
                        let k = kara.then(|| json!({ "color": app.caption_karaoke_color, "mode": mode }));
                        let v = crate::text_preview::caption_sample(&look, k.as_ref(), "Hay una avispa");
                        let inner = Rect::from_min_max(rect.min + Vec2::new(6.0, 18.0), rect.max - Vec2::splat(5.0));
                        crate::text_preview::paint(ui, inner, &v, *kara && resp.hovered(), 0.95, 2.0);
                    }
                    ui.painter().text(rect.left_top() + Vec2::new(8.0, 6.0), egui::Align2::LEFT_TOP, *label, egui::FontId::proportional(10.5), theme::MUTED);
                    if sel || resp.hovered() {
                        ui.painter().rect_stroke(rect, 6.0, egui::Stroke::new(if sel { 2.0 } else { 1.0 }, theme::ACCENT2), egui::StrokeKind::Inside);
                    }
                    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        app.caption_preset = i;
                    }
                    if i % 2 == 1 {
                        ui.end_row();
                    }
                }
            });
            });
            section(ui, "Color del resalte");
            ui.horizontal_wrapped(|ui| {
                for (hex, label) in crate::karaoke::COLORS {
                    let sel = app.caption_karaoke_color.eq_ignore_ascii_case(hex);
                    let (r, resp) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::click());
                    ui.painter().rect_filled(r, 12.0, paint::hex(hex));
                    if sel {
                        ui.painter().circle_stroke(r.center(), 13.0, egui::Stroke::new(2.0, Color32::WHITE));
                    }
                    if resp.on_hover_text(*label).clicked() {
                        app.caption_karaoke_color = hex.to_string();
                    }
                }
                let c = paint::hex(&app.caption_karaoke_color);
                let mut cc = Color32::from_rgb(c.r(), c.g(), c.b());
                if crate::color_picker::color_button(ui, &mut cc).on_hover_text(crate::i18n::tr("Otro color")).changed() {
                    app.caption_karaoke_color = format!("#{:02x}{:02x}{:02x}", cc.r(), cc.g(), cc.b());
                }
            });
            ui.add_space(6.0);
            ui.checkbox(&mut app.caption_replace, crate::i18n::tr("Reemplazar subtítulos actuales en la pista de texto"));
            ui.add_space(4.0);
            egui::Frame::NONE.fill(theme::PANEL2).corner_radius(CornerRadius::from(6)).inner_margin(10).show(ui, |ui| {
                ui.set_width(ui.available_width());
                if let Some((msg, p)) = app.whisper_busy.clone() {
                    ui.label(egui::RichText::new(crate::i18n::tr(&msg)).color(theme::TEXT));
                    if p >= 0.0 {
                        ui.add(egui::ProgressBar::new(p).show_percentage());
                    } else {
                        ui.spinner();
                    }
                } else if ready {
                    ui.label(egui::RichText::new(crate::i18n::tr("✓ Modelo Whisper disponible localmente")).color(theme::ACCENT2).strong());
                    hint(ui, "Whisper Base ya está descargado. La transcripción se ejecutará de forma directa en tu PC.");
                    ui.horizontal(|ui| {
                        if confirm_delete(ui, "whisper", "Eliminar modelo", "el modelo Whisper") {
                            match crate::services::whisper::uninstall() {
                                Ok(()) => app.toast("Modelo Whisper eliminado"),
                                Err(e) => app.toast_error(e),
                            }
                        }
                    });
                } else {
                    ui.label(egui::RichText::new(crate::i18n::tr("Falta el modelo Whisper")).color(theme::TEXT).strong());
                    hint(ui, "Hay que descargar el motor y el modelo una sola vez (~140 MB).");
                    if secondary_button(ui, "Descargar motor y modelo").clicked() {
                        install = true;
                    }
                }
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let can = ready && app.whisper_busy.is_none() && !clip.is_empty();
                    ui.add_enabled_ui(can, |ui| {
                        if primary_button(ui, "✨ Iniciar generación").clicked() {
                            start = true;
                        }
                    });
                    if secondary_button(ui, "Cancelar").clicked() {
                        cancel = true;
                    }
                });
            });
        });
    ctx.request_repaint_after(std::time::Duration::from_millis(50));
    if install {
        app.install_whisper();
    }
    if start {
        let (_, _, kara, mode) = crate::karaoke::PRESETS[app.caption_preset.min(crate::karaoke::PRESETS.len() - 1)];
        app.caption_karaoke = kara;
        app.caption_karaoke_mode = mode.to_string();
        app.caption_dialog = None;
        app.transcribe_selected(&clip);
    } else if cancel || !open {
        app.caption_dialog = None;
    } else {
        app.caption_dialog = Some(clip);
    }
}

/// Plantillas de subtítulo por categorías: la tarjeta es el subtítulo de verdad
/// y al pasar el ratón va palabra a palabra.
fn caption_templates(ui: &mut egui::Ui, app: &mut CupApp) {
    let n = caption_clips(app).len();
    if n > 0 {
        hint(ui, &format!("Al elegir una se aplica a los {n} subtítulos del proyecto."));
    } else {
        hint(ui, "Elige una: la usarán los próximos subtítulos.");
    }
    let mut cats: Vec<&str> = Vec::new();
    for s in cat::caption_styles() {
        let c = paint::str_of(s, "cat", "");
        if !c.is_empty() && !cats.contains(&c) {
            cats.push(c);
        }
    }
    let cid = egui::Id::new("caption-cat");
    let mut cur: String = ui.data_mut(|d| d.get_temp(cid)).unwrap_or_else(|| cats.first().unwrap_or(&"").to_string());
    ui.horizontal_wrapped(|ui| {
        if chip(ui, "Todo", cur.is_empty()).clicked() {
            cur.clear();
        }
        for c in &cats {
            if chip(ui, c, cur == *c).clicked() {
                cur = c.to_string();
            }
        }
    });
    ui.data_mut(|d| d.insert_temp(cid, cur.clone()));
    ui.add_space(4.0);
    let items: Vec<&Value> = cat::caption_styles().iter().filter(|s| cur.is_empty() || paint::str_of(s, "cat", "") == cur).collect();
    let mut pick: Option<Value> = None;
    let active = app.caption_style.clone();
    grid(ui, &items, 116.0, |ui, s, w| {
        let id = paint::str_of(s, "id", "");
        let (img, resp) = card(ui, w, w * 0.56, paint::str_of(s, "label", id), active == id);
        if ui.is_rect_visible(img) {
            let inner = img.shrink(2.0);
            ui.painter().rect_filled(inner, 5.0, Color32::from_rgb(0x1c, 0x1c, 0x1f));
            let sample = crate::i18n::tr(paint::str_of(s, "sample", "Así quedan\nahora")).to_string();
            let kara = s.get("kara").filter(|k| k.is_object());
            let v = crate::text_preview::caption_sample(&caption_patch(s), kara, &sample);
            let moves = kara.is_some() || ["animation", "animationLoop"].iter().any(|k| !matches!(paint::str_of(s, k, "none"), "none" | ""));
            crate::text_preview::paint(ui, inner, &v, moves && resp.hovered(), 1.1, 2.0);
        }
        if resp.clicked() {
            pick = Some((*s).clone());
        }
    });
    if let Some(s) = pick {
        app.caption_style = paint::str_of(&s, "id", "").to_string();
        match s.get("kara").filter(|k| k.is_object()) {
            Some(k) => {
                app.caption_karaoke = true;
                app.caption_karaoke_mode = paint::str_of(k, "mode", "color").to_string();
                app.caption_karaoke_color = paint::str_of(k, "color", "#ffe600").to_string();
            }
            None => app.caption_karaoke = false,
        }
        let mode = app.caption_karaoke_mode.clone();
        app.caption_preset = if app.caption_karaoke { crate::karaoke::PRESETS.iter().position(|p| p.2 && p.3 == mode).unwrap_or(1) } else { 0 };
        restyle_captions(app, true);
        let label = paint::str_of(&s, "label", "").to_string();
        app.toast(format!("Plantilla de subtítulos: {label}"));
    }
}

fn captions_panel(ui: &mut egui::Ui, app: &mut CupApp) {
    section(ui, "Subtítulos automáticos");
    if let Some((msg, p)) = app.whisper_busy.clone() {
        hint(ui, &msg);
        if p >= 0.0 {
            ui.add(egui::ProgressBar::new(p).show_percentage());
        } else {
            ui.add(egui::Spinner::new());
        }
    } else if !crate::services::whisper::ready() {
        hint(ui, "Transcribe la voz del clip a subtítulos, 100 % en tu PC (Whisper). La primera vez hay que descargar el motor y el modelo (~140 MB).");
        if primary_button(ui, "Descargar motor y modelo").clicked() {
            app.install_whisper();
        }
    }
    if primary_button(ui, "✨ Generar subtítulos con IA…").clicked() {
        let pick = selected_clip(app).filter(|(_, k)| matches!(k, ClipKind::Video | ClipKind::Audio)).map(|(id, _)| id);
        app.caption_dialog = Some(pick.or_else(|| transcribable_clips(app).first().map(|c| c.0.clone())).unwrap_or_default());
    }
    caption_dialog(ui.ctx(), app);
    section(ui, "Plantillas");
    caption_templates(ui, app);
    section(ui, "Efecto karaoke (estilo TikTok)");
    hint(ui, "El párrafo se ve entero y la palabra que se dice cambia de color a medida que avanza.");
    let mut changed = ui.checkbox(&mut app.caption_karaoke, crate::i18n::tr("Resaltar la palabra que se está diciendo")).changed();
    if app.caption_karaoke {
        ui.horizontal_wrapped(|ui| {
            for (hex, label) in crate::karaoke::COLORS {
                if chip(ui, label, app.caption_karaoke_color.eq_ignore_ascii_case(hex)).clicked() {
                    app.caption_karaoke_color = hex.to_string();
                    changed = true;
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            for (id, label) in crate::karaoke::MODES {
                if chip(ui, label, app.caption_karaoke_mode == *id).clicked() {
                    app.caption_karaoke_mode = id.to_string();
                    changed = true;
                }
            }
        });
    }
    if changed {
        restyle_captions(app, false);
    }
    section(ui, "Subtítulos manuales");
    hint(ui, "Una línea por subtítulo. Se colocan uno tras otro desde el cursor.");
    ui.add(egui::TextEdit::multiline(&mut app.caption_text).hint_text(crate::i18n::tr("Escribe tus subtítulos…")).desired_rows(5).desired_width(f32::INFINITY));
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(crate::i18n::tr("Duración de cada línea")).color(theme::MUTED));
        ui.add(egui::Slider::new(&mut app.caption_duration, 0.5..=8.0).step_by(0.1).suffix(" s"));
    });
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        if primary_button(ui, "Añadir subtítulos").clicked() {
            let mut t = app.playhead;
            let d = app.caption_duration;
            let items: Vec<Value> = app
                .caption_text
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty())
                .map(|l| {
                    let v = json!({ "text": l, "start": t, "duration": d });
                    t += d;
                    v
                })
                .collect();
            apply_captions(app, items, false);
        }
        if secondary_button(ui, "Importar SRT/VTT").clicked() {
            if let Some(path) = rfd::FileDialog::new().add_filter("Subtítulos", &["srt", "vtt"]).pick_file() {
                match std::fs::read_to_string(&path) {
                    Ok(text) => {
                        let items = parse_srt(&text);
                        apply_captions(app, items, false);
                    }
                    Err(e) => app.toast_error(format!("No se pudo leer el archivo: {e}")),
                }
            }
        }
    });
    ui.horizontal_wrapped(|ui| {
        if secondary_button(ui, "Exportar SRT/VTT/ASS/LRC").clicked() {
            let clips = caption_clips(app);
            if clips.is_empty() {
                app.toast("No hay subtítulos que exportar");
            } else if let Some(path) = rfd::FileDialog::new()
                .set_file_name("subtitulos.srt")
                .add_filter("SubRip", &["srt"])
                .add_filter("WebVTT", &["vtt"])
                .add_filter("Advanced SubStation", &["ass"])
                .add_filter("Letra LRC", &["lrc"])
                .save_file()
            {
                let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("srt").to_lowercase();
                match std::fs::write(&path, export_captions(&clips, &ext)) {
                    Ok(()) => app.toast(format!("{} subtítulo(s) exportado(s)", clips.len())),
                    Err(e) => app.toast_error(format!("No se pudo guardar el archivo: {e}")),
                }
            }
        }
        if secondary_button(ui, "Quitar todos los subtítulos").clicked() {
            let n = app.mutate_project(|p| p.clear_subtitle_clips()).unwrap_or(0);
            app.toast(format!("{n} subtítulo(s) eliminado(s)"));
        }
    });
}

// ----------------------------------------------------------------------
// Filtros
// ----------------------------------------------------------------------

/// Categoría interna del panel Filtros para los filtros guardados por el usuario.
pub(crate) const MY_FILTERS: &str = "__mine";

fn my_filters_grid(ui: &mut egui::Ui, app: &mut CupApp, sel: Option<&str>) {
    let mut items: Vec<Value> = vec![json!({ "id": "custom", "label": "Guardar filtro actual" })];
    items.extend(app.custom_filters.iter().cloned());
    let mut pick: Option<Value> = None;
    let mut save = false;
    let mut delete: Option<String> = None;
    grid(ui, &items, 74.0, |ui, p, w| {
        let pid = paint::str_of(p, "id", "").to_string();
        let label = paint::str_of(p, "label", "").to_string();
        let (img, resp) = card(ui, w, w * 0.81, &label, false);
        let painter = ui.painter_at(img.shrink(1.0));
        if pid == "custom" {
            painter.rect_filled(img, 6.0, theme::PANEL2);
            icons::paint(&painter, "plus", img.center(), 20.0, theme::MUTED);
        } else {
            let f = filters::by_key(paint::str_of(p, "filter", "none"));
            let adj: cupcraft_core::Adjust = p.get("adjust").and_then(|a| serde_json::from_value(a.clone()).ok()).unwrap_or_default();
            let tex = crate::filter_preview::thumb_saved(ui.ctx(), &pid, f, paint::num_of(p, "amount", 1.0) as f32, &paint::fx_from_adjust(&adj));
            crate::filter_preview::paint_thumb(&painter, img.shrink(1.0), tex);
        }
        let resp = resp.on_hover_text(crate::i18n::tr(&label));
        if resp.clicked() {
            if pid == "custom" { save = true } else { pick = Some(p.clone()) }
        }
        if pid != "custom" {
            resp.context_menu(|ui| {
                if ui.button(crate::i18n::tr("Eliminar filtro")).clicked() {
                    delete = Some(pid.clone());
                    ui.close();
                }
            });
        }
    });
    if items.len() == 1 {
        hint(ui, "Aplica un filtro y retoca el ajuste; luego pulsa + para guardarlo y reutilizarlo en cualquier proyecto.");
    }
    if let Some(target) = delete {
        app.custom_filters.retain(|v| paint::str_of(v, "id", "") != target);
        app.save_custom_filters();
        app.toast("Filtro eliminado");
    }
    if save {
        match sel {
            Some(_) => app.modal = Some(Modal::SaveFilter { name: format!("{} {}", crate::i18n::tr("Filtro"), app.custom_filters.len() + 1) }),
            None => app.toast("Selecciona un clip de video o imagen"),
        }
    }
    if let Some(p) = pick {
        let Some(id) = sel.map(str::to_string) else {
            app.toast("Selecciona un clip de video o imagen");
            return;
        };
        let key = paint::str_of(&p, "filter", "none").to_string();
        let amount = paint::num_of(&p, "amount", 1.0);
        let adjust = p.get("adjust").cloned().unwrap_or(json!({}));
        let label = paint::str_of(&p, "label", "").to_string();
        let ok = app
            .mutate_project(|pr| {
                let ok = pr.apply_filter(&id, &key);
                if let Some(c) = pr.find_clip_mut(&id) {
                    c.gl_filter_amount = Some(amount);
                }
                pr.update_clip(&id, json!({ "adjust": adjust }));
                ok
            })
            .unwrap_or(false);
        if ok {
            app.toast(format!("Filtro aplicado: {label}"));
        }
    }
}

fn filters_panel(ui: &mut egui::Ui, app: &mut CupApp) {
    let sel = visual_clip(app);
    search_box(ui, &mut app.filter_query, "Buscar filtros");
    ui.add_space(6.0);
    filter_bar(ui, app, sel.as_deref());
    let mut groups: Vec<&str> = vec!["Todos", "Míos"];
    groups.extend(filters::CATEGORIES.iter().copied());
    let q = app.filter_query.trim().to_string();
    let active = match app.filter_category.as_deref() {
        _ if !q.is_empty() => None,
        None => Some(0),
        Some(MY_FILTERS) => Some(1),
        Some(c) => groups.iter().position(|g| *g == c),
    };
    let key = format!("{:?}|{q}", app.filter_category);
    if let Some(i) = side_layout(ui, "filtros", &groups, active, &key, |ui| filters_list(ui, app, sel.as_deref(), &q)) {
        app.filter_category = match i {
            0 => None,
            1 => Some(MY_FILTERS.to_string()),
            _ => Some(groups[i].to_string()),
        };
        app.filter_query.clear();
    }
}

/// Filtro puesto en el clip: nombre, intensidad, guardar y quitar.
fn filter_bar(ui: &mut egui::Ui, app: &mut CupApp, sel: Option<&str>) {
    let Some(id) = sel else {
        hint(ui, "Selecciona un clip de video o imagen para aplicarle un filtro.");
        ui.add_space(4.0);
        return;
    };
    let Some((label, amount, adjusted)) = app.editor.project().and_then(|p| p.find_clip(id)).map(|(_, c)| {
        let key = filters::line_key_for_clip(&c.filter, c.gl_filter.as_deref(), c.lut.as_deref());
        let label = key.and_then(filters::by_key).map(|f| f.label.to_string()).or_else(|| c.lut.as_ref().map(|_| c.lut_name.clone().unwrap_or_else(|| "Filtro".into())));
        (label, crate::filter_preview::amount_of(c), !paint::fx_from_adjust(&c.adjust).is_identity())
    }) else {
        return;
    };
    let mut save = false;
    if let Some(label) = label {
        egui::Frame::NONE.fill(theme::PANEL2).corner_radius(CornerRadius::from(6)).inner_margin(egui::Margin::symmetric(8, 4)).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(crate::i18n::tr(&label)).size(12.0).color(theme::TEXT).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if icons::icon_button(ui, "trash", 14.0, theme::MUTED, "Quitar filtro").clicked() {
                        app.mutate_project(|p| p.apply_filter(id, "none"));
                        app.toast("Filtro eliminado");
                    }
                    if icons::icon_button(ui, "plus", 14.0, theme::MUTED, "Guardar como mi filtro").clicked() {
                        save = true;
                    }
                });
            });
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(crate::i18n::tr("Intensidad")).size(11.5).color(theme::MUTED));
                let mut v = (amount * 100.0).round() as i64;
                ui.spacing_mut().slider_width = (ui.available_width() - 76.0).max(60.0);
                if ui.add(egui::Slider::new(&mut v, 0..=100).suffix(" %")).changed() {
                    let a = v as f64 / 100.0;
                    app.editor.mutate_gesture(|p| {
                        if let Some(c) = p.find_clip_mut(id) {
                            if c.gl_filter.is_none() && c.lut.is_some() {
                                c.lut_amount = Some(a);
                            } else {
                                c.gl_filter_amount = Some(a);
                            }
                        }
                    });
                    app.save_current();
                }
            });
        });
        ui.add_space(6.0);
    } else if adjusted && secondary_button(ui, "Guardar como mi filtro").clicked() {
        save = true;
    }
    if save {
        app.modal = Some(Modal::SaveFilter { name: format!("{} {}", crate::i18n::tr("Filtro"), app.custom_filters.len() + 1) });
    }
}

fn filters_list(ui: &mut egui::Ui, app: &mut CupApp, sel: Option<&str>, q: &str) {
    if app.filter_category.as_deref() == Some(MY_FILTERS) && q.is_empty() {
        my_filters_grid(ui, app, sel);
        return;
    }
    let current = sel.and_then(|id| {
        let c = app.editor.project()?.find_clip(id)?.1;
        Some(filters::line_key_for_clip(&c.filter, c.gl_filter.as_deref(), c.lut.as_deref())?.to_string())
    });
    // Una búsqueda mira en todas las categorías.
    let list = if q.is_empty() { filters::search(app.filter_category.as_deref(), None) } else { filters::search(None, Some(q)) };
    if list.is_empty() {
        hint(ui, "No hay filtros que coincidan.");
    }
    let mut pick: Option<(String, String)> = None;
    grid(ui, &list, 78.0, |ui, f, w| {
        let on = current.as_deref() == Some(f.key);
        let (img, resp) = card(ui, w, w * 0.81, f.label, on);
        if !ui.is_rect_visible(img) {
            return;
        }
        let tex = crate::filter_preview::thumb(ui.ctx(), f);
        crate::filter_preview::paint_thumb(ui.painter(), img.shrink(1.0), tex);
        if on || resp.hovered() {
            let s = if on { Stroke::new(2.0, theme::ACCENT) } else { Stroke::new(1.5, theme::TEXT) };
            ui.painter().rect_stroke(img, 6.0, s, StrokeKind::Inside);
        }
        let resp = resp.on_hover_ui(|ui| crate::filter_preview::big(ui, f, 1.0));
        if resp.clicked() {
            pick = Some((f.key.to_string(), f.label.to_string()));
        }
    });
    if let Some((key, label)) = pick {
        match sel {
            Some(id) => {
                if app.mutate_project(|p| p.apply_filter(id, &key)).unwrap_or(false) {
                    app.toast(format!("Filtro aplicado: {label}"));
                }
            }
            None => app.toast("Selecciona un clip de video o imagen"),
        }
    }
}

// ----------------------------------------------------------------------
// Ajuste
// ----------------------------------------------------------------------

fn adjust_panel(ui: &mut egui::Ui, app: &mut CupApp) {
    let sel = visual_clip(app);
    ui.horizontal_wrapped(|ui| {
        for c in cat::adjust_categories() {
            let c = c.as_str().unwrap_or("");
            if chip(ui, c, app.adjust_cat == c).clicked() {
                app.adjust_cat = c.to_string();
            }
        }
    });
    ui.add_space(6.0);
    let Some(id) = sel else {
        hint(ui, "Selecciona un clip de video o imagen para ajustarlo.");
        return;
    };
    // Presets
    let presets: Vec<Value> = if app.adjust_cat == "Tuyos" {
        let mut v = vec![cat::adjust_presets().first().cloned().unwrap_or(json!({}))];
        v.extend(app.custom_adjusts.iter().cloned());
        v
    } else {
        cat::adjust_presets().iter().filter(|p| paint::str_of(p, "category", "") == app.adjust_cat).cloned().collect()
    };
    let mut pick: Option<(Value, String)> = None;
    let mut save = false;
    let mut delete: Option<usize> = None;
    let custom_n = app.custom_adjusts.len();
    let is_tuyos = app.adjust_cat == "Tuyos";
    grid(ui, &presets, 74.0, |ui, p, w| {
        let pid = paint::str_of(p, "id", "");
        let label = paint::str_of(p, "label", "").to_string();
        let (img, resp) = card(ui, w, w * 0.81, &label, false);
        let painter = ui.painter_at(img.shrink(1.0));
        if pid == "custom" {
            painter.rect_filled(img, 6.0, theme::PANEL2);
            icons::paint(&painter, "plus", img.center(), 20.0, theme::MUTED);
        } else if let Some(adj) = p.get("adjust").filter(|a| a.is_object()) {
            let a: cupcraft_core::Adjust = serde_json::from_value(adj.clone()).unwrap_or_default();
            let fx = paint::fx_from_adjust(&a);
            paint::scene(&painter, img.shrink(1.0), &|c| paint::apply_fx(c, &fx));
        }
        let resp = resp.on_hover_text(&label);
        if resp.clicked() {
            if pid == "custom" {
                save = true;
            } else {
                pick = Some((p.get("adjust").cloned().unwrap_or(json!({})), label.clone()));
            }
        }
        if is_tuyos && pid != "custom" {
            resp.context_menu(|ui| {
                if ui.button(crate::i18n::tr("Eliminar ajuste")).clicked() {
                    if let Some(i) = (0..custom_n).find(|_| true).and(Some(0)) {
                        let _ = i;
                    }
                    delete = Some(pid.to_string().len()); // marcador; se resuelve abajo por id
                    ui.close();
                }
            });
            if delete.is_some() {
                delete = None;
                // Buscar por id
                let target = pid.to_string();
                ui.memory_mut(|m| m.data.insert_temp(egui::Id::new("adj-del"), target));
            }
        }
    });
    if let Some(target) = ui.memory_mut(|m| m.data.remove_temp::<String>(egui::Id::new("adj-del"))) {
        delete = app.custom_adjusts.iter().position(|v| paint::str_of(v, "id", "") == target);
    }
    if let Some(i) = delete {
        app.custom_adjusts.remove(i);
        app.save_custom_adjusts();
        app.toast("Ajuste eliminado");
    }
    if save {
        app.modal = Some(Modal::SaveAdjust { name: format!("Ajuste {}", app.custom_adjusts.len() + 1) });
    }
    if let Some((adj, label)) = pick {
        let mut full = json!({ "brightness": 100, "contrast": 100, "saturate": 100, "grayscale": 0, "sepia": 0, "hue": 0 });
        if let (Some(f), Some(a)) = (full.as_object_mut(), adj.as_object()) {
            for (k, v) in a {
                f.insert(k.clone(), v.clone());
            }
        }
        let cid = id.clone();
        app.mutate_project(|p| p.update_clip(&cid, json!({ "adjust": full })));
        app.toast(format!("Ajuste aplicado: {label}"));
    }

    // Controles manuales.
    section(ui, "Ajuste manual");
    let Some(clip) = app.editor.project().and_then(|p| p.find_clip(&id)).map(|(_, c)| c.clone()) else { return };
    let mut adj = serde_json::to_value(&clip.adjust).unwrap_or(json!({}));
    let mut changed = false;
    for (key, label, lo, hi, def) in [
        ("brightness", "Brillo", 0.0, 200.0, 100.0),
        ("contrast", "Contraste", 0.0, 200.0, 100.0),
        ("saturate", "Saturación", 0.0, 200.0, 100.0),
        ("hue", "Tono", -180.0, 180.0, 0.0),
        ("sepia", "Sepia", 0.0, 100.0, 0.0),
        ("grayscale", "Blanco y negro", 0.0, 100.0, 0.0),
    ] {
        let mut v = paint::num_of(&adj, key, def);
        ui.horizontal(|ui| {
            ui.add_sized([96.0, 18.0], egui::Label::new(egui::RichText::new(crate::i18n::tr(&label)).color(theme::MUTED)));
            if ui.add(egui::Slider::new(&mut v, lo..=hi).step_by(1.0)).changed() {
                adj[key] = json!(v);
                changed = true;
            }
        });
    }
    let mut opacity = clip.opacity * 100.0;
    let mut scale = clip.scale * 100.0;
    let mut rotate = clip.rotate;
    let mut geo: Option<Value> = None;
    ui.horizontal(|ui| {
        ui.add_sized([96.0, 18.0], egui::Label::new(egui::RichText::new(crate::i18n::tr("Opacidad")).color(theme::MUTED)));
        if ui.add(egui::Slider::new(&mut opacity, 0.0..=100.0).suffix(" %")).changed() {
            geo = Some(json!({ "opacity": opacity / 100.0 }));
        }
    });
    ui.horizontal(|ui| {
        ui.add_sized([96.0, 18.0], egui::Label::new(egui::RichText::new(crate::i18n::tr("Escala")).color(theme::MUTED)));
        if ui.add(egui::Slider::new(&mut scale, 10.0..=400.0).suffix(" %")).changed() {
            geo = Some(json!({ "scale": scale / 100.0 }));
        }
    });
    ui.horizontal(|ui| {
        ui.add_sized([96.0, 18.0], egui::Label::new(egui::RichText::new(crate::i18n::tr("Rotación")).color(theme::MUTED)));
        if ui.add(egui::Slider::new(&mut rotate, -180.0..=180.0).suffix("°")).changed() {
            geo = Some(json!({ "rotate": rotate }));
        }
    });
    if changed {
        let cid = id.clone();
        // Cambios continuos: sin entrada de historial por cada paso del deslizador.
        app.editor.mutate_gesture(|p| p.update_clip(&cid, json!({ "adjust": adj })));
        app.sync_engine();
    }
    if let Some(g) = geo {
        let cid = id.clone();
        app.editor.mutate_gesture(|p| p.update_clip(&cid, g));
        app.sync_engine();
    }
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        if secondary_button(ui, "Restablecer").clicked() {
            let cid = id.clone();
            app.mutate_project(|p| {
                p.update_clip(&cid, json!({ "adjust": { "brightness": 100, "contrast": 100, "saturate": 100, "grayscale": 0, "sepia": 0, "hue": 0 } }))
            });
            app.toast("Ajustes restablecidos");
        }
        if secondary_button(ui, "Guardar como ajuste").clicked() {
            app.modal = Some(Modal::SaveAdjust { name: format!("Ajuste {}", app.custom_adjusts.len() + 1) });
        }
    });
}

// ----------------------------------------------------------------------
// Plantillas
// ----------------------------------------------------------------------

pub fn template_card(ui: &mut egui::Ui, t: &Template, w: f32) -> egui::Response {
    let h = w * 0.62;
    let (img, resp) = card(ui, w, h, t.name, false);
    let p = ui.painter_at(img);
    let c0 = paint::hex(t.art[0]);
    let c1 = paint::hex(t.art[1]);
    let c2 = paint::hex(t.art[2]);
    // Degradado diagonal aproximado en franjas.
    let n = 24;
    for i in 0..n {
        let f = i as f32 / n as f32;
        let col = if f < 0.55 { paint::lerp(c0, c1, f / 0.55) } else { paint::lerp(c1, c2, (f - 0.55) / 0.45) };
        let x0 = img.left() + img.width() * f;
        let r = Rect::from_min_max(egui::pos2(x0, img.top()), egui::pos2(x0 + img.width() / n as f32 + 1.0, img.bottom()));
        p.rect_filled(r, 0.0, col);
    }
    let text = json!({ "content": t.content, "size": t.size, "weight": 900, "color": t.color, "align": "center", "shadow": true });
    paint::paint_text(&p, img.translate(Vec2::new(0.0, -h * 0.08)), &text, (h * 0.18) / t.size as f32);
    let sub = json!({ "content": t.subtitle, "size": 40, "weight": 500, "color": t.accent, "align": "center" });
    paint::paint_text(&p, img.translate(Vec2::new(0.0, h * 0.3)), &sub, (h * 0.07) / 40.0);
    p.text(
        img.right_top() + Vec2::new(-6.0, 6.0),
        egui::Align2::RIGHT_TOP,
        t.ratio,
        egui::FontId::proportional(10.0),
        Color32::from_white_alpha(200),
    );
    resp
}

/// Crea un proyecto nuevo a partir de la plantilla (puerto de `applyTemplate`).
pub fn apply_template(app: &mut CupApp, t: &Template) {
    app.save_current();
    app.new_project_named(t.name);
    let ratio = t.ratio.to_string();
    let content = t.content.to_string();
    let subtitle = t.subtitle.to_string();
    let main = json!({ "size": t.size, "weight": 900, "color": t.color, "x": 0, "y": -6 });
    let sub = json!({ "size": (t.size * 0.42).round(), "weight": 500, "color": if t.accent.is_empty() { "#ffffff" } else { t.accent }, "x": 0, "y": 32 });
    let first = app.mutate_project(move |p: &mut Project| {
        p.ratio = ratio;
        p.resolution = "1080p".into();
        p.fps = 30;
        let first = p.add_text_clip(&content, Some(0.4), 6.0, Some(&main));
        if !subtitle.is_empty() {
            let track = p.add_track(TrackType::Text);
            if let Some(id) = p.add_text_clip(&subtitle, Some(0.4), 6.0, Some(&sub)) {
                p.move_clip(&id, Some(0.4), Some(&track));
            }
        }
        first
    });
    app.fps = 30;
    if let Some(Some(id)) = first {
        let start = app.editor.project().and_then(|p| p.find_clip(&id)).map(|(_, c)| c.start).unwrap_or(0.4);
        app.seek(start + 0.05);
        app.editor.select(Some(id));
    }
    app.save_current();
    app.panel_tab = PanelTab::Text;
    app.toast("Plantilla aplicada. Añade tus medios para completarla.");
}

fn templates_panel(ui: &mut egui::Ui, app: &mut CupApp) {
    hint(ui, "Se creará un proyecto nuevo con la plantilla; el proyecto actual se guarda antes.");
    ui.add_space(6.0);
    let mut pick = None;
    grid(ui, TEMPLATES, 130.0, |ui, t, w| {
        if template_card(ui, t, w).on_hover_text(format!("{} · {}", t.name, t.ratio)).clicked() {
            pick = Some(t.id);
        }
    });
    if let Some(id) = pick {
        if let Some(t) = TEMPLATES.iter().find(|t| t.id == id) {
            apply_template(app, t);
        }
    }
}
