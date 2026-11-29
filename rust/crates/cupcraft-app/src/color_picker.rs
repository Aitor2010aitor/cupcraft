//! Selector de color propio (sustituye al de egui, con valores 0–1 y
//! "Blending"): cuadro de saturación/brillo, barra de tono, campo HEX y
//! filas copiables en HEX, RGB, HSL, HSV y CMYK.

use eframe::egui;
use egui::epaint::{Hsva, Vertex};
use egui::{pos2, vec2, Color32, CornerRadius, Mesh, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui};

use crate::theme;

const SV_SIZE: egui::Vec2 = egui::Vec2::new(236.0, 160.0);
const HUE_H: f32 = 14.0;

/// Botón con el color actual; al pulsarlo abre el selector. Devuelve
/// `changed()` cuando el usuario cambia el color.
pub(crate) fn color_button(ui: &mut Ui, color: &mut Color32) -> Response {
    let (rect, mut resp) = ui.allocate_exact_size(vec2(30.0, 20.0), Sense::click());
    let resp_hover = resp.hovered();
    ui.painter().rect_filled(rect, 4.0, Color32::from_rgb(color.r(), color.g(), color.b()));
    ui.painter().rect_stroke(
        rect,
        4.0,
        Stroke::new(1.0, if resp_hover { theme::ACCENT } else { theme::LINE_SOFT }),
        StrokeKind::Inside,
    );
    resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);

    let state_id = resp.id.with("cpk-state");
    egui::Popup::from_toggle_button_response(&resp)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            ui.set_width(SV_SIZE.x);
            // El tono/saturación se recuerdan aparte para no perderlos en grises.
            let cur = [color.r(), color.g(), color.b()];
            let (mut hsva, last): (Hsva, [u8; 3]) = ui
                .data_mut(|d| d.get_temp(state_id))
                .unwrap_or_else(|| (Hsva::from_srgb(cur), cur));
            if last != cur {
                hsva = Hsva::from_srgb(cur);
            }
            let mut changed = false;

            changed |= sv_square(ui, &mut hsva);
            ui.add_space(6.0);
            changed |= hue_bar(ui, &mut hsva);
            ui.add_space(8.0);

            // Campo HEX.
            let hex_id = state_id.with("hex");
            let editing = ui.memory(|m| m.has_focus(hex_id));
            let mut buf: String = if editing {
                ui.data_mut(|d| d.get_temp(hex_id)).unwrap_or_else(|| hex_of(cur))
            } else {
                hex_of([hsva.to_srgb()[0], hsva.to_srgb()[1], hsva.to_srgb()[2]])
            };
            ui.horizontal(|ui| {
                let (sw, _) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::hover());
                ui.painter().rect_filled(sw, 5.0, Color32::from_rgb(hsva.to_srgb()[0], hsva.to_srgb()[1], hsva.to_srgb()[2]));
                ui.painter().rect_stroke(sw, 5.0, Stroke::new(1.0, theme::LINE_SOFT), StrokeKind::Inside);
                let r = ui.add(
                    egui::TextEdit::singleline(&mut buf)
                        .id(hex_id)
                        .font(egui::TextStyle::Monospace)
                        .desired_width(f32::INFINITY),
                );
                if r.changed() {
                    ui.data_mut(|d| d.insert_temp(hex_id, buf.clone()));
                    if let Some(rgb) = parse_hex(&buf) {
                        hsva = Hsva::from_srgb(rgb);
                        changed = true;
                    }
                }
            });
            ui.add_space(6.0);

            // Filas copiables.
            let [r, g, b] = hsva.to_srgb();
            let (hh, ss, ll) = hsl(r, g, b);
            let (c, m, y, k) = cmyk(r, g, b);
            let rows = [
                hex_of([r, g, b]),
                format!("rgb({r}, {g}, {b})"),
                format!("hsl({}, {}%, {}%)", hh.round() as i32, (ss * 100.0).round() as i32, (ll * 100.0).round() as i32),
                format!("hsv({}, {:.2}, {:.2})", (hsva.h * 360.0).round() as i32, hsva.s, hsva.v),
                format!(
                    "cmyk({}%, {}%, {}%, {}%)",
                    (c * 100.0).round() as i32,
                    (m * 100.0).round() as i32,
                    (y * 100.0).round() as i32,
                    (k * 100.0).round() as i32
                ),
            ];
            for text in &rows {
                copy_row(ui, text);
            }

            if changed {
                let [r, g, b] = hsva.to_srgb();
                *color = Color32::from_rgb(r, g, b);
                resp.mark_changed();
            }
            let now = [color.r(), color.g(), color.b()];
            ui.data_mut(|d| d.insert_temp(state_id, (hsva, now)));
        });
    resp
}

fn hex_of(c: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

fn parse_hex(s: &str) -> Option<[u8; 3]> {
    let s = s.trim().trim_start_matches('#');
    if !s.is_ascii() {
        return None;
    }
    match s.len() {
        3 => {
            let d = |i: usize| (s.as_bytes()[i] as char).to_digit(16).map(|v| (v * 17) as u8);
            Some([d(0)?, d(1)?, d(2)?])
        }
        6 => {
            let p = |i: usize| u8::from_str_radix(&s[i..i + 2], 16).ok();
            Some([p(0)?, p(2)?, p(4)?])
        }
        _ => None,
    }
}

fn hsl(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
    let (r, g, b) = (r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) / 2.0;
    let d = max - min;
    if d <= f32::EPSILON {
        return (0.0, 0.0, l);
    }
    let s = d / (1.0 - (2.0 * l - 1.0).abs());
    let h = if max == r {
        ((g - b) / d).rem_euclid(6.0)
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    } * 60.0;
    (h, s, l)
}

fn cmyk(r: u8, g: u8, b: u8) -> (f32, f32, f32, f32) {
    let (r, g, b) = (r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0);
    let k = 1.0 - r.max(g).max(b);
    if k >= 1.0 {
        return (0.0, 0.0, 0.0, 1.0);
    }
    ((1.0 - r - k) / (1.0 - k), (1.0 - g - k) / (1.0 - k), (1.0 - b - k) / (1.0 - k), k)
}

/// Fila redondeada con el valor centrado; al pulsarla se copia.
fn copy_row(ui: &mut Ui, text: &str) {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(crate::i18n::tr("Copiar").to_string());
    let hot = resp.hovered();
    let p = ui.painter();
    p.rect_filled(rect, 12.0, if hot { theme::PANEL3 } else { theme::FIELD });
    p.rect_stroke(rect, 12.0, Stroke::new(1.0, theme::LINE_SOFT), StrokeKind::Inside);
    p.text(rect.center(), egui::Align2::CENTER_CENTER, text, egui::FontId::monospace(11.5), theme::TEXT);
    // Icono "copiar" (dos cuadrados solapados).
    let ic = pos2(rect.right() - 16.0, rect.center().y);
    let col = if hot { theme::ACCENT } else { theme::MUTED };
    let cr = CornerRadius::same(1);
    p.rect_stroke(Rect::from_center_size(ic + vec2(1.5, 1.5), vec2(7.0, 7.0)), cr, Stroke::new(1.2, col), StrokeKind::Inside);
    p.rect_filled(Rect::from_center_size(ic - vec2(1.5, 1.5), vec2(7.0, 7.0)), cr, col);
    if resp.clicked() {
        ui.ctx().copy_text(text.to_string());
    }
}

fn quad(mesh: &mut Mesh, r: Rect, tl: Color32, tr: Color32, bl: Color32, br: Color32) {
    let i = mesh.vertices.len() as u32;
    let v = |p, color| Vertex { pos: p, uv: egui::epaint::WHITE_UV, color };
    mesh.vertices.push(v(r.left_top(), tl));
    mesh.vertices.push(v(r.right_top(), tr));
    mesh.vertices.push(v(r.left_bottom(), bl));
    mesh.vertices.push(v(r.right_bottom(), br));
    mesh.indices.extend_from_slice(&[i, i + 1, i + 2, i + 1, i + 3, i + 2]);
}

fn sv_square(ui: &mut Ui, hsva: &mut Hsva) -> bool {
    let (rect, resp) = ui.allocate_exact_size(SV_SIZE, Sense::click_and_drag());
    let hue = Color32::from(Hsva::new(hsva.h, 1.0, 1.0, 1.0));
    let mut mesh = Mesh::default();
    quad(&mut mesh, rect, Color32::WHITE, hue, Color32::BLACK, Color32::BLACK);
    ui.painter().add(Shape::mesh(mesh));
    ui.painter().rect_stroke(rect, 0.0, Stroke::new(1.0, theme::LINE_SOFT), StrokeKind::Inside);

    let mut changed = false;
    if let Some(p) = resp.interact_pointer_pos() {
        hsva.s = ((p.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
        hsva.v = (1.0 - (p.y - rect.top()) / rect.height()).clamp(0.0, 1.0);
        changed = true;
    }
    let cur = pos2(rect.left() + hsva.s * rect.width(), rect.top() + (1.0 - hsva.v) * rect.height());
    ui.painter().circle_stroke(cur, 6.0, Stroke::new(2.0, Color32::WHITE));
    ui.painter().circle_stroke(cur, 7.5, Stroke::new(1.0, Color32::BLACK));
    changed
}

fn hue_bar(ui: &mut Ui, hsva: &mut Hsva) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(SV_SIZE.x, HUE_H), Sense::click_and_drag());
    let mut mesh = Mesh::default();
    let n = 6;
    for i in 0..n {
        let (a, b) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
        let seg = Rect::from_min_max(
            pos2(rect.left() + a * rect.width(), rect.top()),
            pos2(rect.left() + b * rect.width(), rect.bottom()),
        );
        let ca = Color32::from(Hsva::new(a, 1.0, 1.0, 1.0));
        let cb = Color32::from(Hsva::new(b.min(0.9999), 1.0, 1.0, 1.0));
        let cb = if i == n - 1 { Color32::from(Hsva::new(0.0, 1.0, 1.0, 1.0)) } else { cb };
        quad(&mut mesh, seg, ca, cb, ca, cb);
    }
    ui.painter().add(Shape::mesh(mesh));
    ui.painter().rect_stroke(rect, 3.0, Stroke::new(1.0, theme::LINE_SOFT), StrokeKind::Inside);

    let mut changed = false;
    if let Some(p) = resp.interact_pointer_pos() {
        hsva.h = ((p.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
        changed = true;
    }
    let x = rect.left() + hsva.h * rect.width();
    let knob = Rect::from_center_size(pos2(x, rect.center().y), vec2(6.0, HUE_H + 4.0));
    ui.painter().rect_filled(knob, 3.0, Color32::WHITE);
    ui.painter().rect_stroke(knob, 3.0, Stroke::new(1.0, Color32::BLACK), StrokeKind::Outside);
    changed
}
