//! Fuentes instaladas en este equipo + selector con vista previa.
//!
//! Se leen las carpetas de fuentes de Windows (sistema y usuario) en un hilo
//! de fondo; el nombre real de la familia sale de la tabla `name` de cada
//! archivo. El selector pinta cada nombre con su propia fuente: solo se
//! cargan en egui las fuentes de las filas visibles (o la del texto en uso).

use crate::theme;
use eframe::egui::{self, FontFamily, FontId};
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};
use ttf_parser::{name_id, Face, PlatformId};

#[derive(Clone)]
pub struct SysFont {
    pub family: String,
    pub path: PathBuf,
    pub index: u32,
}

/// Una cara concreta de una familia (Regular, Bold, Black Italic…).
#[derive(Clone)]
pub struct FaceInfo {
    family: String,
    pub weight: u16,
    pub italic: bool,
    pub path: PathBuf,
    pub index: u32,
}

static FACES: OnceLock<Vec<FaceInfo>> = OnceLock::new();

/// Cara instalada de `family` más cercana al peso y la inclinación pedidos.
pub fn face(family: &str, weight: f64, italic: bool) -> Option<FaceInfo> {
    let k = family.to_lowercase();
    FACES
        .get()?
        .iter()
        .filter(|f| f.family == k)
        .min_by_key(|f| (f.weight as i32 - weight as i32).abs() + if f.italic != italic { 1000 } else { 0 })
        .cloned()
}

#[derive(Default)]
struct State {
    list: Option<Arc<Vec<SysFont>>>,
    started: bool,
}

fn state() -> &'static Mutex<State> {
    static S: OnceLock<Mutex<State>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(State::default()))
}

fn font_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    let windir = std::env::var("SystemRoot").or_else(|_| std::env::var("WINDIR")).unwrap_or_else(|_| "C:\\Windows".into());
    dirs.push(PathBuf::from(windir).join("Fonts"));
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        dirs.push(PathBuf::from(local).join("Microsoft").join("Windows").join("Fonts"));
    }
    for d in ["/System/Library/Fonts", "/System/Library/Fonts/Supplemental", "/Library/Fonts", "/usr/share/fonts", "/usr/local/share/fonts"] {
        dirs.push(PathBuf::from(d));
    }
    if let Ok(home) = std::env::var("HOME") {
        let home = PathBuf::from(home);
        dirs.extend([home.join("Library/Fonts"), home.join(".local/share/fonts"), home.join(".fonts")]);
    }
    dirs
}

/// Archivos de una carpeta de fuentes y sus subcarpetas (Linux las anida).
fn collect_files(dir: &std::path::Path, depth: u32, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            if depth < 5 {
                collect_files(&p, depth + 1, out);
            }
        } else if p.is_file() {
            out.push(p);
        }
    }
}

fn pick_name(face: &Face, id: u16) -> Option<String> {
    let mut best: Option<(u8, String)> = None;
    for n in face.names() {
        if n.name_id != id {
            continue;
        }
        let Some(v) = n.to_string() else { continue };
        let v = v.trim().to_string();
        if v.is_empty() {
            continue;
        }
        let score = match (n.platform_id, n.language_id) {
            (PlatformId::Windows, 0x0409) => 3,
            (PlatformId::Windows, _) => 2,
            _ => 1,
        };
        if best.as_ref().map(|(c, _)| score > *c).unwrap_or(true) {
            best = Some((score, v));
        }
    }
    best.map(|(_, v)| v)
}

fn is_regular(sub: &str) -> bool {
    matches!(sub.trim().to_ascii_lowercase().as_str(), "" | "regular" | "normal" | "book" | "roman" | "standard" | "plain")
}

fn scan() -> Vec<SysFont> {
    // familia en minúsculas -> (fuente, ¿es la cara regular?)
    let mut found: BTreeMap<String, (SysFont, bool)> = BTreeMap::new();
    let mut faces: Vec<FaceInfo> = Vec::new();
    for dir in font_dirs() {
        let mut paths: Vec<PathBuf> = Vec::new();
        collect_files(&dir, 0, &mut paths);
        paths.sort();
        for path in paths {
            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
            if !matches!(ext.as_str(), "ttf" | "otf" | "ttc" | "otc") {
                continue;
            }
            let Ok(data) = std::fs::read(&path) else { continue };
            let count = ttf_parser::fonts_in_collection(&data).unwrap_or(1).min(64);
            for index in 0..count {
                let Ok(face) = Face::parse(&data, index) else { continue };
                let Some(family) = pick_name(&face, name_id::TYPOGRAPHIC_FAMILY).or_else(|| pick_name(&face, name_id::FAMILY)) else { continue };
                let sub = pick_name(&face, name_id::TYPOGRAPHIC_SUBFAMILY).or_else(|| pick_name(&face, name_id::SUBFAMILY)).unwrap_or_default();
                let regular = is_regular(&sub);
                let key = family.to_lowercase();
                faces.push(FaceInfo {
                    family: key.clone(),
                    weight: face.weight().to_number(),
                    italic: face.is_italic(),
                    path: path.clone(),
                    index,
                });
                if let Some((_, r)) = found.get(&key) {
                    if *r || !regular {
                        continue;
                    }
                }
                found.insert(key, (SysFont { family, path: path.clone(), index }, regular));
            }
        }
    }
    let mut v: Vec<SysFont> = found.into_values().map(|(f, _)| f).collect();
    v.sort_by_key(|f| f.family.to_lowercase());
    let _ = FACES.set(faces);
    v
}

/// Lista de fuentes instaladas; `None` mientras el hilo de fondo la escanea.
pub fn list() -> Option<Arc<Vec<SysFont>>> {
    let mut s = state().lock().ok()?;
    if s.list.is_none() && !s.started {
        s.started = true;
        std::thread::spawn(|| {
            let l = Arc::new(scan());
            if let Ok(mut s) = state().lock() {
                s.list = Some(l);
            }
        });
    }
    s.list.clone()
}

/// Inicia el escaneo al arrancar (así el selector ya está listo al abrirlo).
pub fn prefetch() {
    let _ = list();
}

pub fn find(family: &str) -> Option<SysFont> {
    let l = list()?;
    let k = family.to_lowercase();
    l.iter().find(|f| f.family.to_lowercase() == k).cloned()
}

fn key_of(family: &str) -> String {
    format!("sys:{family}")
}

/// Registra la fuente en egui y devuelve su familia cuando ya se puede usar
/// (a partir del pase siguiente al registro). `None` = usa la de por defecto.
pub fn egui_family(ctx: &egui::Context, family: &str) -> Option<FontFamily> {
    static REG: OnceLock<Mutex<HashMap<String, Option<u64>>>> = OnceLock::new();
    let reg = REG.get_or_init(|| Mutex::new(HashMap::new()));
    let mut reg = reg.lock().ok()?;
    let pass = ctx.cumulative_pass_nr();
    match reg.get(family) {
        Some(Some(p)) => return (pass > *p).then(|| FontFamily::Name(key_of(family).into())),
        Some(None) => return None, // no existe o no se pudo leer
        None => {}
    }
    let Some(f) = find(family) else {
        // Aún sin escanear: se reintenta; si ya está escaneado y no existe, se descarta.
        if list().is_some() {
            reg.insert(family.to_string(), None);
        }
        return None;
    };
    let Ok(bytes) = std::fs::read(&f.path) else {
        reg.insert(family.to_string(), None);
        return None;
    };
    let mut data = egui::FontData::from_owned(bytes);
    data.index = f.index;
    let key = key_of(family);
    ctx.add_font(egui::epaint::text::FontInsert::new(
        &key,
        data,
        vec![egui::epaint::text::InsertFontFamily { family: FontFamily::Name(key.clone().into()), priority: egui::epaint::text::FontPriority::Highest }],
    ));
    // Detrás de la fuente propia, el respaldo habitual (emoji, CJK…).
    reg.insert(family.to_string(), Some(pass));
    ctx.request_repaint();
    None
}

/// `FontId` para pintar `family` en la interfaz.
fn preview_font(ctx: &egui::Context, family: &str, size: f32) -> FontId {
    match egui_family(ctx, family) {
        Some(f) => FontId::new(size, f),
        None => theme::font_for(400.0, size),
    }
}

/// Selector de fuente: botón con la fuente actual y lista desplegable con
/// buscador y vista previa de cada fuente instalada. Devuelve la elegida.
pub fn picker(ui: &mut egui::Ui, id_salt: &str, current: &str) -> Option<String> {
    let mut chosen = None;
    let ctx = ui.ctx().clone();
    let w = (ui.available_width() - 8.0).max(120.0);
    let (rect, btn) = ui.allocate_exact_size(egui::vec2(w, 26.0), egui::Sense::click());
    let hot = btn.hovered();
    ui.painter().rect_filled(rect, 4.0, if hot { theme::PANEL3 } else { theme::FIELD });
    let font = preview_font(&ctx, current, 13.0);
    ui.painter().text(egui::pos2(rect.left() + 8.0, rect.center().y), egui::Align2::LEFT_CENTER, current, font, theme::TEXT);
    ui.painter().text(egui::pos2(rect.right() - 8.0, rect.center().y), egui::Align2::RIGHT_CENTER, "⏷", FontId::proportional(11.0), theme::MUTED);
    let btn = btn.on_hover_cursor(egui::CursorIcon::PointingHand);

    egui::Popup::from_toggle_button_response(&btn)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .width(w.max(280.0))
        .show(|ui| {
            let q_id = egui::Id::new(("font-search", id_salt));
            let mut q: String = ui.data_mut(|d| d.get_temp(q_id)).unwrap_or_default();
            let search = ui.add(egui::TextEdit::singleline(&mut q).hint_text(crate::i18n::tr("Buscar fuente").to_string()).desired_width(f32::INFINITY));
            if search.changed() {
                ui.data_mut(|d| d.insert_temp(q_id, q.clone()));
            }
            more_fonts_footer(ui);
            ui.add_space(4.0);
            let Some(all) = list() else {
                ui.label(egui::RichText::new(crate::i18n::tr("Cargando fuentes instaladas…").to_string()).size(11.5).color(theme::MUTED));
                ui.ctx().request_repaint();
                return;
            };
            let needle = q.trim().to_lowercase();
            let shown: Vec<&SysFont> = all.iter().filter(|f| needle.is_empty() || f.family.to_lowercase().contains(&needle)).collect();
            ui.label(egui::RichText::new(format!("{} ({})", crate::i18n::tr("Fuentes instaladas"), shown.len())).size(10.5).color(theme::MUTED));
            if shown.is_empty() {
                ui.label(egui::RichText::new(crate::i18n::tr("Sin resultados").to_string()).size(11.5).color(theme::MUTED));
                return;
            }
            let row_h = 30.0;
            egui::ScrollArea::vertical().max_height(340.0).auto_shrink([false, true]).show_rows(ui, row_h, shown.len(), |ui, range| {
                for f in &shown[range] {
                    let (r, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), row_h), egui::Sense::click());
                    let on = f.family.eq_ignore_ascii_case(current);
                    if resp.hovered() {
                        ui.painter().rect_filled(r, 4.0, theme::PANEL3);
                    }
                    if on {
                        ui.painter().text(egui::pos2(r.left() + 8.0, r.center().y), egui::Align2::LEFT_CENTER, "✓", FontId::proportional(12.0), theme::ACCENT);
                    }
                    let font = preview_font(&ctx, &f.family, 16.0);
                    ui.painter().text(egui::pos2(r.left() + 26.0, r.center().y), egui::Align2::LEFT_CENTER, &f.family, font, theme::TEXT);
                    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        chosen = Some(f.family.clone());
                    }
                }
            });
            if chosen.is_some() {
                ui.close();
            }
        });
    chosen
}

/// Pie del selector: enlace a DaFont y botón para volver a leer las fuentes
/// instaladas (tras instalar una descargada no hace falta reiniciar).
fn more_fonts_footer(ui: &mut egui::Ui) {
    ui.add_space(4.0);
    ui.separator();
    ui.horizontal_wrapped(|ui| {
        if ui.button(crate::i18n::tr("Más fuentes en DaFont ↗")).on_hover_text(crate::i18n::tr("Descarga una fuente, instálala y pulsa «Actualizar fuentes».")).clicked() {
            open_url("https://www.dafont.com/");
        }
        if ui.button(crate::i18n::tr("Actualizar fuentes")).clicked() {
            rescan();
        }
    });
}

/// Abre una dirección web en el navegador predeterminado.
pub fn open_url(url: &str) {
    #[cfg(windows)]
    let _ = std::process::Command::new("explorer").arg(url).spawn();
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(url).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = std::process::Command::new("xdg-open").arg(url).spawn();
}

/// Vuelve a escanear las carpetas de fuentes en segundo plano; la lista
/// anterior sigue disponible hasta que termina.
pub fn rescan() {
    std::thread::spawn(|| {
        let l = Arc::new(scan());
        if let Ok(mut s) = state().lock() {
            s.list = Some(l);
            s.started = true;
        }
    });
}
