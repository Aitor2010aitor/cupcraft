//! Motor de texto de cupcraft: dibuja rótulos y subtítulos a partir de los
//! contornos vectoriales de cada letra.
//!
//! Capas, de atrás adelante: fondo → eco → resplandor → sombra → volumen
//! (extrusión) → contornos exteriores → contorno → aberración de color →
//! relleno (color, degradado o textura) → bisel y brillo → contorno interior →
//! subrayado → adornos. Cada letra lleva su propio estado (opacidad, giro,
//! escala, desenfoque, color), así que las animaciones y el karaoke trabajan
//! por letra, palabra o línea.

use super::raster::{emoji_colors, emoji_font, face_for, is_emoji_char, is_invisible_joiner, num, parse_color, rounded_rect, st};
use ab_glyph::{Font, FontArc, GlyphId, OutlineCurve, PxScale, ScaleFont};
use resvg::tiny_skia::{
    BlendMode, Color, FillRule, GradientStop, LineCap, LineJoin, LinearGradient, Paint, Path, PathBuilder, Pixmap, PixmapPaint, Point,
    PremultipliedColorU8, Rect, Shader, SpreadMode, Stroke, Transform,
};
use serde_json::{json, Value};
use std::f32::consts::{PI, TAU};

// ─────────────────────────── Animaciones por letra ───────────────────────────

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum By {
    Letter,
    Word,
    Line,
}

pub struct UnitAnim {
    pub id: &'static str,
    pub label: &'static str,
    /// "in", "out" o "loop".
    pub phase: &'static str,
    kind: &'static str,
    by: By,
    pub dur: f64,
    /// Orden de entrada: 0 de izquierda a derecha, 1 al revés, 2 desde el centro, 3 al azar.
    order: u8,
}

const fn ua(id: &'static str, label: &'static str, phase: &'static str, kind: &'static str, by: By, dur: f64, order: u8) -> UnitAnim {
    UnitAnim { id, label, phase, kind, by, dur, order }
}

use By::{Letter as L, Line as N, Word as W};

/// Catálogo de animaciones por letra / palabra / línea.
pub static UNIT_ANIMS: &[UnitAnim] = &[
    // Entrada
    ua("u-in-rise", "Letras que suben", "in", "rise", L, 0.9, 0),
    ua("u-in-rise-word", "Palabras que suben", "in", "rise", W, 0.9, 0),
    ua("u-in-rise-line", "Líneas que suben", "in", "rise", N, 0.9, 0),
    ua("u-in-drop", "Letras que caen", "in", "drop", L, 1.1, 0),
    ua("u-in-drop-rand", "Lluvia de letras", "in", "drop", L, 1.3, 3),
    ua("u-in-slide", "Deslizar letras", "in", "slide", L, 0.9, 1),
    ua("u-in-slide-word", "Deslizar palabras", "in", "slide", W, 0.9, 0),
    ua("u-in-slide-line", "Líneas cruzadas", "in", "cross", N, 0.8, 0),
    ua("u-in-pop", "Palomitas", "in", "pop", L, 0.9, 0),
    ua("u-in-pop-word", "Palabra a palabra", "in", "pop", W, 1.0, 0),
    ua("u-in-pop-center", "Desde el centro", "in", "pop", L, 0.8, 2),
    ua("u-in-elastic", "Goma elástica", "in", "elastic", L, 1.3, 0),
    ua("u-in-elastic-word", "Palabras de goma", "in", "elastic", W, 1.3, 0),
    ua("u-in-zoom", "Aterrizar", "in", "land", L, 0.9, 0),
    ua("u-in-zoom-word", "Impacto por palabra", "in", "stamp", W, 1.0, 0),
    ua("u-in-stamp", "Sello", "in", "stamp", N, 0.5, 0),
    ua("u-in-blur", "Enfocar letras", "in", "blur", L, 1.0, 0),
    ua("u-in-blur-word", "Enfocar palabras", "in", "blur", W, 1.0, 0),
    ua("u-in-blur-rand", "Niebla", "in", "blur", L, 1.4, 3),
    ua("u-in-fade", "Aparecer por letras", "in", "fade", L, 1.0, 0),
    ua("u-in-fade-rand", "Aparecer al azar", "in", "fade", L, 1.2, 3),
    ua("u-in-spin", "Girar letras", "in", "spin", L, 1.0, 0),
    ua("u-in-flip", "Voltear letras", "in", "flip", L, 1.0, 0),
    ua("u-in-roll", "Persiana", "in", "roll", L, 0.9, 0),
    ua("u-in-swing", "Columpio", "in", "swing", W, 1.4, 0),
    ua("u-in-wave", "Ola", "in", "wave", L, 1.3, 0),
    ua("u-in-scatter", "Reunir letras", "in", "scatter", L, 1.1, 3),
    ua("u-in-expand", "Abrir desde el centro", "in", "expand", L, 0.8, 2),
    ua("u-in-stretch", "Estirar", "in", "stretch", L, 0.8, 0),
    ua("u-in-type", "Máquina con cursor", "in", "type", L, 1.6, 0),
    ua("u-in-glitch", "Interferencia", "in", "glitch", L, 0.9, 3),
    ua("u-in-neon", "Encender neón", "in", "neon", L, 1.4, 3),
    ua("u-in-rainbow", "Arcoíris", "in", "hue", L, 1.2, 0),
    ua("u-in-whip", "Latigazo", "in", "whip", W, 0.8, 0),
    ua("u-in-curtain", "Giro de página", "in", "door", W, 1.0, 0),
    // Salida
    ua("u-out-rise", "Letras que se van", "out", "rise", L, 0.8, 0),
    ua("u-out-drop", "Derrumbe", "out", "fall", L, 1.1, 3),
    ua("u-out-slide", "Salir deslizando", "out", "slide", W, 0.8, 0),
    ua("u-out-pop", "Encoger letras", "out", "pop", L, 0.7, 0),
    ua("u-out-blur", "Desenfocar letras", "out", "blur", L, 0.9, 0),
    ua("u-out-fade", "Borrar por letras", "out", "fade", L, 0.9, 1),
    ua("u-out-spin", "Remolino", "out", "spin", L, 0.9, 0),
    ua("u-out-flip", "Voltear y salir", "out", "flip", L, 0.9, 0),
    ua("u-out-scatter", "Explotar", "out", "scatter", L, 0.8, 3),
    ua("u-out-type", "Borrar escribiendo", "out", "type", L, 1.2, 0),
    ua("u-out-glitch", "Corte digital", "out", "glitch", L, 0.6, 3),
    ua("u-out-neon", "Apagar neón", "out", "neon", L, 1.0, 3),
    ua("u-out-collapse", "Cerrar al centro", "out", "expand", L, 0.7, 2),
    ua("u-out-whip", "Salida rápida", "out", "whip", W, 0.6, 0),
    // Bucle (la duración es el periodo)
    ua("u-loop-wave", "Ola continua", "loop", "wave", L, 1.6, 0),
    ua("u-loop-jump", "Salto por letras", "loop", "jump", L, 1.8, 0),
    ua("u-loop-jump-word", "Salto por palabras", "loop", "jump", W, 1.6, 0),
    ua("u-loop-jelly", "Gelatina", "loop", "jelly", L, 1.2, 0),
    ua("u-loop-shake", "Temblor", "loop", "shake", L, 0.5, 0),
    ua("u-loop-rainbow", "Arcoíris en bucle", "loop", "hue", L, 2.4, 0),
    ua("u-loop-neon", "Neón que falla", "loop", "neon", L, 2.4, 0),
    ua("u-loop-heart", "Latido", "loop", "heart", N, 1.0, 0),
    ua("u-loop-breathe", "Respirar", "loop", "breathe", L, 3.0, 0),
    ua("u-loop-swing", "Balanceo por letras", "loop", "swing", L, 2.0, 0),
    ua("u-loop-glitch", "Glitch", "loop", "glitch", L, 1.6, 0),
    ua("u-loop-glow", "Brillo que pulsa", "loop", "glow", N, 1.6, 0),
    ua("u-loop-sweep", "Destello que cruza", "loop", "sweep", N, 2.0, 0),
    ua("u-loop-spiny", "Giro 3D por letras", "loop", "spiny", L, 2.6, 0),
    ua("u-loop-spot", "Foco por palabras", "loop", "spot", W, 2.0, 0),
    ua("u-loop-float", "Flotar", "loop", "float", W, 3.0, 0),
    ua("u-loop-pulse", "Pulso por palabras", "loop", "pulse", W, 1.6, 0),
    ua("u-loop-hand", "Trazo a mano", "loop", "hand", L, 0.8, 0),
];

pub fn unit_spec(id: &str) -> Option<&'static UnitAnim> {
    UNIT_ANIMS.iter().find(|u| u.id == id)
}

/// Animaciones elegidas en un texto: (fase, id, duración). Los proyectos
/// antiguos guardaban una sola en `animation` con la fase aparte; si esa fase
/// ya tiene su propia animación, manda la nueva.
pub fn slots(val: &Value) -> Vec<(&str, &str, Option<f64>)> {
    let mut out: Vec<(&str, &str, Option<f64>)> = Vec::new();
    let dur = |k: &str| val.get(k).and_then(Value::as_f64);
    for (phase, key, dkey) in [("out", "animationOut", "animationOutDuration"), ("loop", "animationLoop", "animationLoopDuration")] {
        let id = st(val, key, "none");
        if id != "none" && !id.is_empty() {
            out.push((phase, id, dur(dkey)));
        }
    }
    let id = st(val, "animation", "none");
    if id != "none" && !id.is_empty() {
        let by_name = if id.starts_with("out-") { "out" } else if id.starts_with("loop-") { "loop" } else { "in" };
        let phase = unit_spec(id).map(|u| u.phase).unwrap_or_else(|| st(val, "animationPhase", by_name));
        if !out.iter().any(|o| o.0 == phase) {
            out.push((phase, id, dur("animationDuration")));
        }
    }
    out
}

/// Añade a `val` el estado `_unit` de las animaciones por letra activas en ese
/// instante. `local`: segundos desde el inicio del clip.
pub fn unit_anim(val: &Value, local: f64, duration: f64) -> Option<Value> {
    let mut list: Vec<Value> = Vec::new();
    for (phase, id, d) in slots(val) {
        let Some(u) = unit_spec(id) else { continue };
        if u.phase != phase {
            continue;
        }
        let d = d.unwrap_or(u.dur).max(0.1);
        let q = |t: f64, fps: f64| (t * fps).round() / fps;
        match u.phase {
            "in" if local < d => list.push(json!({ "id": u.id, "t": q(local.max(0.0), 60.0), "d": d })),
            "out" if duration - local < d => list.push(json!({ "id": u.id, "t": q((duration - local).max(0.0), 60.0), "d": d })),
            "loop" => list.push(json!({ "id": u.id, "t": q(local.rem_euclid(d), 30.0), "d": d })),
            _ => {}
        }
    }
    if list.is_empty() {
        return None;
    }
    let mut v = val.clone();
    v.as_object_mut()?.insert("_unit".into(), Value::Array(list));
    Some(v)
}

/// Estado animado de una letra. Desplazamientos y desenfoque en tamaños de fuente.
#[derive(Clone, Copy)]
struct Gs {
    a: f32,
    dx: f32,
    dy: f32,
    sx: f32,
    sy: f32,
    rot: f32,
    blur: f32,
    /// Giro de tono en vueltas (None = color propio).
    hue: Option<f32>,
}

const REST: Gs = Gs { a: 1.0, dx: 0.0, dy: 0.0, sx: 1.0, sy: 1.0, rot: 0.0, blur: 0.0, hue: None };

fn hash(i: u32, s: u32) -> f32 {
    let mut x = i.wrapping_mul(0x9E37_79B1) ^ s.wrapping_mul(0x85EB_CA77) ^ 0x27D4_EB2F;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    x = x.wrapping_mul(0x297A_2D39);
    x ^= x >> 15;
    (x & 0xFF_FFFF) as f32 / 16_777_216.0
}

fn c01(v: f32) -> f32 {
    v.clamp(0.0, 1.0)
}
fn out3(q: f32) -> f32 {
    1.0 - (1.0 - q).powi(3)
}
fn out5(q: f32) -> f32 {
    1.0 - (1.0 - q).powi(5)
}
fn back(q: f32) -> f32 {
    1.0 + 2.70158 * (q - 1.0).powi(3) + 1.70158 * (q - 1.0).powi(2)
}
fn elastic(q: f32) -> f32 {
    if q <= 0.0 {
        0.0
    } else if q >= 1.0 {
        1.0
    } else {
        2f32.powf(-9.0 * q) * ((q * 10.0 - 0.75) * TAU / 3.0).sin() + 1.0
    }
}
fn bounce(mut q: f32) -> f32 {
    let (n, d) = (7.5625, 2.75);
    if q < 1.0 / d {
        n * q * q
    } else if q < 2.0 / d {
        q -= 1.5 / d;
        n * q * q + 0.75
    } else if q < 2.5 / d {
        q -= 2.25 / d;
        n * q * q + 0.9375
    } else {
        q -= 2.625 / d;
        n * q * q + 0.984375
    }
}

/// Entrada (q: 0 → 1) o salida (q: 1 → 0) de una unidad. `rel`: distancia
/// horizontal al centro del bloque, en tamaños de fuente.
fn enter(kind: &str, q: f32, i: u32, rel: f32, out: bool) -> Gs {
    let mut g = REST;
    let e = out3(q);
    let r = 1.0 - e;
    let dir = if out { -1.0 } else { 1.0 };
    g.a = c01(q * 2.5);
    match kind {
        "rise" => g.dy = r * 0.75 * dir,
        "drop" => g.dy = -(1.0 - bounce(q)) * 1.3,
        "fall" => {
            g.dy = (1.0 - q).powi(2) * 2.2;
            g.rot = (1.0 - q) * (hash(i, 7) - 0.5) * 120.0;
            g.a = c01(q * 2.0);
        }
        "slide" => g.dx = -r * 0.9 * dir,
        "cross" => g.dx = r * 2.4 * if i % 2 == 0 { -1.0 } else { 1.0 },
        "pop" => {
            let s = if out { e } else { back(q) }.max(0.0);
            (g.sx, g.sy) = (s, s);
            g.a = c01(q * 5.0);
        }
        "elastic" => {
            let s = elastic(q).max(0.0);
            g.sx = s;
            g.sy = 2.0 - s.min(1.9);
            if q < 0.12 {
                g.sy = s;
            }
            g.a = c01(q * 8.0);
        }
        "land" => {
            let s = 1.0 + r * 1.5;
            (g.sx, g.sy) = (s, s);
            g.blur = r * 0.10;
            g.a = e;
        }
        "stamp" => {
            let k = c01(q / 0.45);
            let s = 1.0 + (1.0 - k * k) * 1.3;
            (g.sx, g.sy) = (s, s);
            g.a = c01(k * 1.6);
            if q > 0.45 {
                let d = (1.0 - q) / 0.55;
                g.dx = (q * 90.0).sin() * 0.05 * d;
                g.dy = (q * 70.0).cos() * 0.04 * d;
            }
        }
        "blur" => {
            g.blur = r * 0.45;
            g.a = e;
        }
        "spin" => {
            g.rot = -200.0 * r * dir;
            (g.sx, g.sy) = (e, e);
        }
        "flip" => {
            g.sx = ((1.0 - e) * PI).cos();
            g.a = c01(q * 4.0);
        }
        "roll" => {
            g.sy = e.max(0.001);
            g.dy = r * 0.35;
        }
        "door" => {
            g.sx = back(q).max(0.001);
            g.dx = -r * 0.4;
        }
        "swing" => {
            g.rot = (q * PI * 4.0).cos() * (1.0 - q).powi(2) * 55.0;
            g.dy = -r * 0.2;
        }
        "wave" => g.dy = -(q * TAU * 1.2).sin() * (1.0 - q) * 0.75,
        "scatter" => {
            g.dx = (hash(i, 1) - 0.5) * 5.0 * r;
            g.dy = (hash(i, 2) - 0.5) * 3.6 * r;
            g.rot = (hash(i, 3) - 0.5) * 300.0 * r;
            g.blur = r * 0.06;
            g.a = e;
        }
        "expand" => {
            g.dx = -rel * r;
            g.a = c01(q * 3.0);
        }
        "stretch" => {
            g.sy = 1.0 + r * 1.8;
            g.sx = 0.35 + e * 0.65;
        }
        "type" => g.a = if q > 0.0 { 1.0 } else { 0.0 },
        "glitch" => {
            if q < 1.0 {
                let k = (q * 9.0) as u32;
                g.a = if q <= 0.0 { 0.0 } else if hash(i, 20 + k) > 0.25 { 1.0 } else { 0.0 };
                g.dx = (hash(i, 40 + k) - 0.5) * 0.6 * (1.0 - q);
                g.dy = (hash(i, 60 + k) - 0.5) * 0.25 * (1.0 - q);
                g.sx = 1.0 + (hash(i, 80 + k) - 0.5) * 0.8 * (1.0 - q);
                g.hue = Some(hash(i, 90 + k));
            }
        }
        "neon" => {
            let k = (q * 8.0) as u32;
            g.a = if q >= 0.85 {
                1.0
            } else if q <= 0.0 {
                0.0
            } else if hash(i, 120 + k) > 0.45 {
                0.9
            } else {
                0.12
            };
        }
        "hue" => {
            g.dy = r * 0.4;
            if q < 1.0 {
                g.hue = Some(q * 1.3 + i as f32 * 0.07);
            }
        }
        "whip" => {
            let r = 1.0 - out5(q);
            g.dx = r * 4.0 * dir;
            g.blur = r * 0.35;
            g.sx = 1.0 + r * 0.9;
            g.a = c01(q * 4.0);
        }
        _ => {}
    }
    g
}

/// Bucle: `p` es la fase del periodo (0–1); todo debe cerrar en p = 1.
fn looped(kind: &str, p: f32, i: u32, n: u32, rel: f32) -> Gs {
    let mut g = REST;
    let f = i as f32;
    let nn = n.max(1) as f32;
    // Fase propia de la unidad en una pasada de izquierda a derecha.
    let own = (p * (nn + 2.0) - f) / 2.2;
    let hop = if (0.0..1.0).contains(&own) { (own * PI).sin() } else { 0.0 };
    match kind {
        "wave" => g.dy = (p * TAU - f * 0.55).sin() * 0.13,
        "jump" => {
            g.dy = -hop * 0.42;
            g.sy = 1.0 + hop * 0.12;
            g.sx = 1.0 - hop * 0.06;
        }
        "jelly" => {
            let s = (p * TAU - f * 0.6).sin();
            g.sx = 1.0 + s * 0.11;
            g.sy = 1.0 - s * 0.11;
        }
        "shake" => {
            let k = (p * 8.0) as u32 % 8;
            g.dx = (hash(i, k) - 0.5) * 0.09;
            g.dy = (hash(i, k + 30) - 0.5) * 0.09;
            g.rot = (hash(i, k + 60) - 0.5) * 7.0;
        }
        "hand" => {
            let k = (p * 4.0) as u32 % 4;
            g.dx = (hash(i, k) - 0.5) * 0.03;
            g.dy = (hash(i, k + 30) - 0.5) * 0.05;
            g.rot = (hash(i, k + 60) - 0.5) * 9.0;
            let s = 1.0 + (hash(i, k + 90) - 0.5) * 0.08;
            (g.sx, g.sy) = (s, s);
        }
        "hue" => g.hue = Some((p + 1.0 - f * 0.06).rem_euclid(1.0)),
        "neon" => {
            let k = (p * 24.0) as u32 % 24;
            let broken = hash(i, 5) > 0.6;
            g.a = if broken && hash(i, 200 + k) > 0.62 { 0.2 } else { 1.0 };
        }
        "heart" => {
            let b = |c: f32| (-(p - c).powi(2) / 0.004).exp();
            let s = 1.0 + b(0.15) * 0.12 + b(0.38) * 0.08;
            (g.sx, g.sy) = (s, s);
        }
        "breathe" => g.dx = rel * 0.07 * (0.5 - 0.5 * (p * TAU).cos()),
        "swing" => g.rot = (p * TAU + f * 0.7).sin() * 11.0,
        "glitch" => {
            let k = (p * 16.0) as u32 % 16;
            if hash(k, 9) > 0.62 && hash(i, 300 + k) > 0.45 {
                g.dx = (hash(i, 310 + k) - 0.5) * 0.35;
                g.dy = (hash(i, 330 + k) - 0.5) * 0.12;
                g.sx = 1.0 + (hash(i, 350 + k) - 0.5) * 0.5;
                g.hue = Some(hash(i, 370 + k));
            }
        }
        "spiny" => {
            let a = ((p * 2.0 - f / nn) * PI * 1.0).clamp(0.0, PI) * 2.0;
            let c = a.cos();
            g.sx = if c.abs() < 0.04 { 0.04 } else { c };
        }
        "spot" => {
            let cur = (p * nn) as u32 % n.max(1);
            if cur != i {
                g.a = 0.3;
            } else {
                (g.sx, g.sy) = (1.08, 1.08);
            }
        }
        "float" => {
            g.dy = (p * TAU + f * 1.3).sin() * 0.09;
            g.rot = (p * TAU + f * 2.1).cos() * 2.0;
        }
        "pulse" => {
            let s = 1.0 + hop * 0.16;
            (g.sx, g.sy) = (s, s);
        }
        _ => {}
    }
    g
}

fn combine(a: Gs, b: Gs) -> Gs {
    Gs {
        a: a.a * b.a,
        dx: a.dx + b.dx,
        dy: a.dy + b.dy,
        sx: a.sx * b.sx,
        sy: a.sy * b.sy,
        rot: a.rot + b.rot,
        blur: a.blur.max(b.blur),
        hue: b.hue.or(a.hue),
    }
}

// ─────────────────────────────── Composición ───────────────────────────────

/// Una letra ya colocada. `path` está en coordenadas propias (origen en la
/// línea base, inicio del avance).
struct It {
    path: Option<Path>,
    /// Capas de un emoji a color.
    emoji: Vec<(Path, Option<[u8; 4]>)>,
    x: f32,
    y: f32,
    adv: f32,
    px: f32,
    line: usize,
    /// Palabra (orden de lectura) o `usize::MAX` en los espacios.
    word: usize,
    color: Color,
    ts: Transform,
    gs: Gs,
    /// Orden de pintado: las palabras resaltadas van encima.
    z: u8,
    hidden: bool,
}

struct LineBox {
    x0: f32,
    x1: f32,
    base: f32,
    px: f32,
}

struct Layout {
    items: Vec<It>,
    lines: Vec<LineBox>,
    w: f32,
    h: f32,
}

fn glyph_path(font: &FontArc, id: GlyphId, px: f32, slant: f32) -> Option<Path> {
    let o = font.outline(id)?;
    let k = px / font.height_unscaled();
    let mut pb = PathBuilder::new();
    let mut last: Option<(f32, f32)> = None;
    let m = |p: ab_glyph::Point| (p.x * k + slant * p.y * k, -p.y * k);
    for c in &o.curves {
        let (a, end) = match c {
            OutlineCurve::Line(a, b) => (m(*a), m(*b)),
            OutlineCurve::Quad(a, _, b) => (m(*a), m(*b)),
            OutlineCurve::Cubic(a, _, _, b) => (m(*a), m(*b)),
        };
        if last.map(|l| (l.0 - a.0).abs() + (l.1 - a.1).abs() > 0.001).unwrap_or(true) {
            if last.is_some() {
                pb.close();
            }
            pb.move_to(a.0, a.1);
        }
        match c {
            OutlineCurve::Line(..) => pb.line_to(end.0, end.1),
            OutlineCurve::Quad(_, b, _) => {
                let b = m(*b);
                pb.quad_to(b.0, b.1, end.0, end.1)
            }
            OutlineCurve::Cubic(_, b, c, _) => {
                let (b, c) = (m(*b), m(*c));
                pb.cubic_to(b.0, b.1, c.0, c.1, end.0, end.1)
            }
        }
        last = Some(end);
    }
    if last.is_some() {
        pb.close();
    }
    pb.finish()
}

fn apply_case(s: &str, case: &str) -> String {
    match case {
        "upper" => s.to_uppercase(),
        "lower" => s.to_lowercase(),
        "capitalize" => crate::paint::capitalize(s),
        _ => s.to_string(),
    }
}

fn strings<'a>(v: &'a Value, k: &str) -> Vec<&'a str> {
    v.get(k).and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default()
}

fn layout(v: &Value, body: &str, px0: f32, flags: (bool, bool), opacity: f32) -> Option<Layout> {
    let (bold, italic) = flags;
    let family = st(v, "font", "Inter");
    let weight = num(v, "weight", 800.0);
    let spacing = num(v, "letterSpacing", 0.0) as f32;
    let leading = (num(v, "lineSpacing", 1.18) / 1.18).clamp(0.3, 4.0) as f32;
    let emoji = emoji_font();
    let colr = emoji_colors();
    let empty = Vec::new();
    let styles = v.get("lineStyles").and_then(Value::as_array).unwrap_or(&empty);
    let base_color = parse_color(st(v, "color", "#ffffff"), opacity);
    let word_colors = strings(v, "wordColors");
    let letter_colors = strings(v, "letterColors");
    let first_word = v.get("firstWordColor").and_then(Value::as_str);

    let mut items: Vec<It> = Vec::new();
    let mut lines: Vec<LineBox> = Vec::new();
    let (mut word, mut in_word, mut letter) = (0usize, false, 0usize);
    let mut y = 0.0;
    let mut widths = Vec::new();
    for (li, raw) in body.split('\n').enumerate() {
        let s = styles.get(li);
        let g = |k: &str| s.and_then(|s| s.get(k));
        let fam = g("font").and_then(Value::as_str).unwrap_or(family);
        let wt = g("weight").and_then(Value::as_f64).unwrap_or(weight);
        let ital = g("italic").and_then(Value::as_bool).unwrap_or(italic);
        let px = px0 * g("scale").and_then(Value::as_f64).unwrap_or(1.0) as f32;
        let sp = g("letterSpacing").and_then(Value::as_f64).map(|x| x as f32).unwrap_or(spacing) * px;
        let line_color = g("color").and_then(Value::as_str).map(|c| parse_color(c, opacity));
        let text = match g("textCase").and_then(Value::as_str) {
            Some(c) => apply_case(raw, c),
            None => raw.to_string(),
        };
        let (font, synth_bold, synth_it) = face_for(fam, if bold { wt.max(700.0) } else { wt }, ital)?;
        let slant = if synth_it { 0.21 } else { 0.0 };
        let scale = PxScale::from(px);
        let sf = font.as_scaled(scale);
        let line_h = (sf.ascent() - sf.descent() + sf.line_gap()).max(px) * leading;
        let base = y + sf.ascent() + (line_h - line_h / leading) * 0.5;
        let mut x = 0.0f32;
        let mut prev: Option<GlyphId> = None;
        let first = items.len();
        in_word = false;
        for ch in text.chars() {
            let id = font.glyph_id(ch);
            let wants_emoji = is_emoji_char(ch) || (id.0 == 0 && !ch.is_whitespace());
            let (f, id, is_emoji) = match &emoji {
                Some(e) if wants_emoji && e.glyph_id(ch).0 != 0 => (e, e.glyph_id(ch), true),
                _ if is_invisible_joiner(ch) => continue,
                _ => (&font, id, false),
            };
            if let Some(p) = prev {
                x += sf.kern(p, id);
            }
            let space = ch.is_whitespace();
            if space {
                in_word = false;
            } else if !in_word {
                in_word = true;
                word += 1;
            }
            let adv = f.as_scaled(scale).h_advance(id);
            let mut layers = Vec::new();
            let mut path = None;
            if is_emoji {
                if let Some((s, n)) = colr.and_then(|c| c.bases.get(&id.0).copied()) {
                    let c = colr.unwrap();
                    for (gid, pal) in c.layers.iter().skip(s).take(n) {
                        if let Some(p) = glyph_path(f, GlyphId(*gid), px, 0.0) {
                            layers.push((p, if *pal == 0xFFFF { None } else { c.palette.get(*pal as usize).copied() }));
                        }
                    }
                }
            }
            if layers.is_empty() && !space {
                path = glyph_path(f, id, px, slant);
                if bold && synth_bold {
                    path = path.map(|p| embolden(p, px * 0.045));
                }
            }
            let w = if space { usize::MAX } else { word - 1 };
            let mut color = line_color.unwrap_or(base_color);
            if !word_colors.is_empty() && w != usize::MAX {
                let c = word_colors[w % word_colors.len()];
                if !c.is_empty() {
                    color = parse_color(c, opacity);
                }
            }
            if let (Some(c), 0) = (first_word, w) {
                color = parse_color(c, opacity);
            }
            if !letter_colors.is_empty() && !space {
                color = parse_color(letter_colors[letter % letter_colors.len()], opacity);
            }
            if !space {
                letter += 1;
            }
            items.push(It {
                path,
                emoji: layers,
                x,
                y: base,
                adv,
                px,
                line: li,
                word: w,
                color,
                ts: Transform::identity(),
                gs: REST,
                z: 0,
                hidden: false,
            });
            x += adv + sp;
            prev = Some(id);
        }
        widths.push((x, first, items.len()));
        lines.push(LineBox { x0: 0.0, x1: x, base, px });
        y += line_h;
    }
    let _ = in_word;
    let w = widths.iter().map(|w| w.0).fold(0.0, f32::max);
    for (i, (lw, a, b)) in widths.iter().enumerate() {
        let dx = match st(v, "align", "center") {
            "left" => 0.0,
            "right" => w - lw,
            _ => (w - lw) * 0.5,
        };
        lines[i].x0 += dx;
        lines[i].x1 += dx;
        for it in &mut items[*a..*b] {
            it.x += dx;
        }
    }
    Some(Layout { items, lines, w, h: y })
}

/// Negrita sintética: se une a la letra su propio contorno.
fn embolden(p: Path, w: f32) -> Path {
    let stroke = Stroke { width: w.max(0.5), line_join: LineJoin::Round, ..Stroke::default() };
    let Some(s) = p.stroke(&stroke, 1.0) else { return p };
    let mut pb = PathBuilder::new();
    pb.push_path(&p);
    pb.push_path(&s);
    pb.finish().unwrap_or(p)
}

// ───────────────────────────── Máscaras y color ─────────────────────────────

fn box_blur_h(src: &[f32], dst: &mut [f32], w: usize, r: usize) {
    let k = 1.0 / (2 * r + 1) as f32;
    for (s, d) in src.chunks_exact(w).zip(dst.chunks_exact_mut(w)) {
        let mut acc: f32 = s.iter().take(r.min(w)).sum();
        for x in 0..w {
            if x + r < w {
                acc += s[x + r];
            }
            if x > r {
                acc -= s[x - r - 1];
            }
            d[x] = acc * k;
        }
    }
}

fn box_blur_v(src: &[f32], dst: &mut [f32], w: usize, h: usize, r: usize) {
    let k = 1.0 / (2 * r + 1) as f32;
    let mut acc = vec![0f32; w];
    for y in 0..r.min(h) {
        for (a, s) in acc.iter_mut().zip(&src[y * w..]) {
            *a += s;
        }
    }
    for y in 0..h {
        if y + r < h {
            for (a, s) in acc.iter_mut().zip(&src[(y + r) * w..(y + r + 1) * w]) {
                *a += s;
            }
        }
        if y > r {
            for (a, s) in acc.iter_mut().zip(&src[(y - r - 1) * w..(y - r) * w]) {
                *a -= s;
            }
        }
        for (d, a) in dst[y * w..(y + 1) * w].iter_mut().zip(&acc) {
            *d = a * k;
        }
    }
}

/// Desenfoque gaussiano aproximado con tres pasadas de caja por eje.
fn blur(buf: &mut Vec<f32>, w: usize, h: usize, sx: f32, sy: f32) {
    let radius = |s: f32| ((s * s * 4.0 + 1.0).sqrt() * 0.5 - 0.5).round().max(0.0) as usize;
    let (rx, ry) = (radius(sx), radius(sy));
    let mut tmp = vec![0f32; buf.len()];
    for _ in 0..3 {
        if rx > 0 {
            box_blur_h(buf, &mut tmp, w, rx);
            std::mem::swap(buf, &mut tmp);
        }
        if ry > 0 {
            box_blur_v(buf, &mut tmp, w, h, ry);
            std::mem::swap(buf, &mut tmp);
        }
    }
}

fn alpha_of(pm: &Pixmap) -> Vec<f32> {
    pm.pixels().iter().map(|p| p.alpha() as f32 / 255.0).collect()
}

/// Pinta `cov` (0–1) con el color que devuelva `f(x, y)` (RGB 0–1 y alfa).
fn paint_cov(pm: &mut Pixmap, cov: &[f32], f: impl Fn(usize, usize) -> ([f32; 3], f32)) {
    let w = pm.width() as usize;
    for (i, (d, c)) in pm.pixels_mut().iter_mut().zip(cov).enumerate() {
        if *c <= 0.002 {
            continue;
        }
        let (rgb, a) = f(i % w, i / w);
        let a = (c * a).clamp(0.0, 1.0);
        if a <= 0.0 {
            continue;
        }
        let inv = 1.0 - a;
        let ch = |s: f32, d: u8| (s.clamp(0.0, 1.0) * a * 255.0 + d as f32 * inv + 0.5) as u8;
        let na = (a * 255.0 + d.alpha() as f32 * inv + 0.5).min(255.0) as u8;
        if let Some(p) = PremultipliedColorU8::from_rgba(ch(rgb[0], d.red()).min(na), ch(rgb[1], d.green()).min(na), ch(rgb[2], d.blue()).min(na), na) {
            *d = p;
        }
    }
}

fn tint(pm: &mut Pixmap, cov: &[f32], c: Color, gain: f32) {
    let rgb = [c.red(), c.green(), c.blue()];
    let a = c.alpha();
    if (gain - 1.0).abs() < 0.001 {
        paint_cov(pm, cov, |_, _| (rgb, a));
    } else {
        let g: Vec<f32> = cov.iter().map(|v| (v * gain).min(1.0)).collect();
        paint_cov(pm, &g, |_, _| (rgb, a));
    }
}

/// Copia desplazada (píxeles enteros) de una máscara.
fn shifted(src: &[f32], w: usize, h: usize, dx: i32, dy: i32) -> Vec<f32> {
    let mut out = vec![0f32; src.len()];
    for y in 0..h as i32 {
        let sy = y - dy;
        if sy < 0 || sy >= h as i32 {
            continue;
        }
        let (a, b) = (dx.max(0), (w as i32 + dx).min(w as i32));
        if b <= a {
            continue;
        }
        let d = (y as usize) * w;
        let s = (sy as usize) * w;
        out[d + a as usize..d + b as usize].copy_from_slice(&src[s + (a - dx) as usize..s + (b - dx) as usize]);
    }
    out
}

/// Barrido de una máscara a lo largo de un vector: el volumen de las letras.
fn extrude(src: &[f32], w: usize, h: usize, vx: f32, vy: f32) -> Vec<f32> {
    let len = vx.hypot(vy).ceil().max(1.0);
    let (ux, uy) = (vx / len, vy / len);
    let mut acc = src.to_vec();
    let mut done = 0.0;
    while done < len {
        let step = (done + 1.0f32).min(len - done);
        let s = shifted(&acc, w, h, (ux * step).round() as i32, (uy * step).round() as i32);
        for (a, b) in acc.iter_mut().zip(&s) {
            *a = a.max(*b);
        }
        done += step;
    }
    acc
}

fn hsv(h: f32, s: f32, v: f32) -> Color {
    let f = |n: f32| {
        let k = (n + h.rem_euclid(1.0) * 6.0) % 6.0;
        v - v * s * k.min(4.0 - k).clamp(0.0, 1.0)
    };
    Color::from_rgba(f(5.0).clamp(0.0, 1.0), f(3.0).clamp(0.0, 1.0), f(1.0).clamp(0.0, 1.0), 1.0).unwrap_or(Color::WHITE)
}

/// Degradado lineal sobre una caja. 90° = de arriba abajo.
fn gradient(colors: &[Color], b: (f32, f32, f32, f32), angle: f32, hard: bool) -> Option<Shader<'static>> {
    let (x0, y0, x1, y1) = b;
    let (cx, cy) = ((x0 + x1) * 0.5, (y0 + y1) * 0.5);
    let (c, s) = (angle.to_radians().cos(), angle.to_radians().sin());
    let half = ((x1 - x0) * c.abs() + (y1 - y0) * s.abs()) * 0.5;
    let n = colors.len().max(2) as f32;
    let mut stops = Vec::new();
    for (i, c) in colors.iter().enumerate() {
        if hard {
            let n = colors.len() as f32;
            stops.push(GradientStop::new(i as f32 / n, *c));
            stops.push(GradientStop::new((i as f32 + 1.0) / n, *c));
        } else {
            stops.push(GradientStop::new(i as f32 / (n - 1.0), *c));
        }
    }
    LinearGradient::new(
        Point::from_xy(cx - c * half, cy - s * half),
        Point::from_xy(cx + c * half, cy + s * half),
        stops,
        SpreadMode::Pad,
        Transform::identity(),
    )
}

fn solid(c: Color) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color(c);
    p.anti_alias = true;
    p
}

fn vnoise(x: f32, y: f32, s: u32) -> f32 {
    let (xi, yi) = (x.floor(), y.floor());
    let (fx, fy) = (x - xi, y - yi);
    let (fx, fy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let h = |a: f32, b: f32| hash((a as i32 as u32).wrapping_add((b as i32 as u32).wrapping_mul(7919)), s);
    let a = h(xi, yi) * (1.0 - fx) + h(xi + 1.0, yi) * fx;
    let b = h(xi, yi + 1.0) * (1.0 - fx) + h(xi + 1.0, yi + 1.0) * fx;
    a * (1.0 - fy) + b * fy
}

fn fbm(x: f32, y: f32, s: u32) -> f32 {
    vnoise(x, y, s) * 0.5 + vnoise(x * 2.1, y * 2.1, s + 1) * 0.3 + vnoise(x * 4.3, y * 4.3, s + 2) * 0.2
}

fn mix3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = c01(t);
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

/// Texturas de relleno. `x`, `y` en tamaños de fuente; `a` es el color que ya
/// lleva la letra y `b` el secundario. Devuelve color y opacidad.
fn texture(kind: &str, x: f32, y: f32, a: [f32; 3], b: [f32; 3]) -> ([f32; 3], f32) {
    match kind {
        "glitter" => {
            // Lentejuelas: celdas irregulares, cada una con su brillo.
            let (u, v) = (x * 30.0, y * 30.0);
            let (iu, iv) = (u.floor(), v.floor());
            let (mut best, mut id) = (9.0f32, 0u32);
            for j in -1..=1 {
                for i in -1..=1 {
                    let (cu, cv) = (iu + i as f32, iv + j as f32);
                    let k = (cu as i32 as u32).wrapping_mul(31).wrapping_add((cv as i32 as u32).wrapping_mul(7919));
                    let d = (cu + hash(k, 5) - u).hypot(cv + hash(k, 6) - v);
                    if d < best {
                        (best, id) = (d, k);
                    }
                }
            }
            let h = hash(id, 3);
            let big = vnoise(x * 5.0, y * 5.0, 8);
            let c = mix3(mix3(a, [0.0; 3], 0.30), b, (h * 0.8 + big * 0.35).powf(1.6) * (1.0 - best * 0.35));
            (if h > 0.93 { mix3(c, [1.0; 3], 0.95 - best) } else { c }, 1.0)
        }
        "grunge" => {
            let n = fbm(x * 7.0, y * 7.0, 11);
            let scratch = vnoise(x * 2.0, y * 46.0, 14);
            let hole = c01((n - 0.60) * 14.0).max(c01((scratch - 0.83) * 12.0));
            (mix3(a, b, c01((n - 0.4) * 2.0) * 0.35), 1.0 - hole)
        }
        "sketch" => {
            let l = ((x + y * 0.9 + fbm(x * 3.0, y * 3.0, 5) * 0.12) * 30.0).sin() * 0.5 + 0.5;
            let k = c01((l - 0.28 + (fbm(x * 9.0, y * 9.0, 6) - 0.5) * 0.7) * 3.0);
            (a, 0.12 + 0.88 * k)
        }
        "stripes" => (if ((x + y) * 7.0).rem_euclid(1.0) < 0.5 { a } else { b }, 1.0),
        "lines" => (if (y * 13.0).rem_euclid(1.0) < 0.62 { a } else { b }, 1.0),
        "dots" => {
            let (u, v) = (x * 9.0, y * 9.0);
            let off = if (v.floor() as i32) & 1 == 0 { 0.0 } else { 0.5 };
            let (fx, fy) = ((u + off).rem_euclid(1.0) - 0.5, v.rem_euclid(1.0) - 0.5);
            (mix3(b, a, (fx.hypot(fy) - 0.27) * 12.0), 1.0)
        }
        "halftone" => {
            let (u, v) = (x * 12.0, y * 12.0);
            let off = if (v.floor() as i32) & 1 == 0 { 0.0 } else { 0.5 };
            let (fx, fy) = ((u + off).rem_euclid(1.0) - 0.5, v.rem_euclid(1.0) - 0.5);
            let r = c01(y * 0.75) * 0.72;
            (mix3(b, a, (fx.hypot(fy) - r) * 10.0 + 0.5), 1.0)
        }
        "metal" => {
            // Horizonte cromado: cielo claro, franja oscura y suelo.
            let t = y;
            let c = if t < 0.5 {
                mix3(mix3(a, [1.0; 3], 0.75), a, t / 0.5)
            } else if t < 0.56 {
                mix3(a, b, (t - 0.5) / 0.06)
            } else {
                mix3(b, mix3(a, [1.0; 3], 0.35), (t - 0.56) / 0.4)
            };
            let brushed = (vnoise(x * 3.0, y * 90.0, 2) - 0.5) * 0.10;
            ([c[0] + brushed, c[1] + brushed, c[2] + brushed], 1.0)
        }
        "fire" => {
            let t = y + (fbm(x * 4.0, y * 3.0, 21) - 0.5) * 0.9;
            let c = if t < 0.3 {
                mix3([0.75, 0.05, 0.0], [1.0, 0.35, 0.0], t / 0.3)
            } else {
                mix3([1.0, 0.42, 0.0], [1.0, 0.95, 0.45], (t - 0.3) / 0.5)
            };
            (c, 1.0)
        }
        "holo" => {
            let h = fbm(x * 1.6 + y * 0.8, y * 1.8 - x * 0.4, 31) * 2.2 + x * 0.22;
            let c = hsv(h, 0.38, 1.0);
            ([c.red(), c.green(), c.blue()], 1.0)
        }
        "marble" => {
            let n = fbm(x * 3.0, y * 3.0, 41);
            let v = ((x * 2.0 + y * 3.0 + n * 5.0) * PI).sin().abs();
            (mix3(b, a, v.powf(0.35)), 1.0)
        }
        "camo" => {
            let n = fbm(x * 3.2, y * 3.2, 51);
            let m = fbm(x * 3.2 + 9.0, y * 3.2, 57);
            (if n > 0.55 { b } else if m > 0.55 { mix3(a, [0.0; 3], 0.45) } else { a }, 1.0)
        }
        "zebra" => {
            let w = (x * 11.0 + y * 2.5 + (fbm(x * 2.0, y * 3.2, 61) - 0.5) * 5.0) * PI;
            (mix3(b, a, w.sin() * 5.0 + 0.5), 1.0)
        }
        "leopard" => {
            let (u, v) = (x * 6.0, y * 6.0);
            let n = vnoise(u, v, 71) * 0.7 + vnoise(u * 2.2, v * 2.2, 72) * 0.3;
            (if n > 0.47 && n < 0.58 { b } else if n >= 0.58 { mix3(a, b, 0.4) } else { a }, 1.0)
        }
        "water" => {
            let n = ((x * 5.0 + (y * 9.0).sin() * 0.4 + fbm(x * 2.0, y * 2.0, 81) * 3.0) * PI).sin().abs();
            (mix3([1.0; 3], mix3(a, b, y), n.powf(0.25)), 1.0)
        }
        "chalk" => {
            let n = vnoise(x * 60.0, y * 60.0, 91);
            (a, c01((n - 0.22) * 4.0) * 0.95)
        }
        "checker" => {
            let k = ((x * 7.0).floor() as i32 + (y * 7.0).floor() as i32) & 1;
            (if k == 0 { a } else { b }, 1.0)
        }
        "ice" => {
            let n = fbm(x * 5.0, y * 2.4, 101);
            let crack = c01(1.0 - ((n - 0.5).abs() * 34.0));
            (mix3(mix3([1.0; 3], a, y), [1.0; 3], crack * 0.9), 1.0)
        }
        _ => (a, 1.0),
    }
}

// ─────────────────────────────── Dibujo ───────────────────────────────

/// Todo lo que se necesita para pintar un grupo de letras, en píxeles.
struct Style<'a> {
    v: &'a Value,
    px: f32,
    opacity: f32,
    stroke_r: f32,
    stroke_c: Vec<Color>,
    /// Contornos exteriores acumulados: (radio total, color), de dentro afuera.
    outer: Vec<(f32, Color)>,
    gradient: Vec<Color>,
    glow_gain: f32,
    /// Posición (0–1) del destello que cruza el texto.
    sweep: Option<f32>,
    /// Caja del bloque (x0, y0, x1, y1).
    bounds: (f32, f32, f32, f32),
    lines: Vec<LineBox>,
    curved: bool,
}

impl Style<'_> {
    fn f(&self, k: &str, d: f64) -> f32 {
        num(self.v, k, d) as f32
    }
    fn on(&self, k: &str) -> bool {
        self.v.get(k).and_then(Value::as_bool).unwrap_or(false)
    }
    /// Radio de la silueta completa (letra + contornos).
    fn reach(&self) -> f32 {
        self.outer.last().map(|o| o.0).unwrap_or(self.stroke_r).max(self.stroke_r)
    }
    fn line_bounds(&self, line: usize) -> (f32, f32, f32, f32) {
        match self.lines.get(line).filter(|_| !self.curved) {
            Some(l) => (l.x0, l.base - l.px * 0.72, l.x1, l.base + l.px * 0.04),
            None => self.bounds,
        }
    }
}

fn stroke_path(pm: &mut Pixmap, path: &Path, paint: &Paint, width: f32) {
    let s = Stroke { width, line_join: LineJoin::Round, line_cap: LineCap::Round, ..Stroke::default() };
    pm.stroke_path(path, paint, &s, Transform::identity(), None);
}

/// Silueta del grupo engordada `r` píxeles.
fn silhouette(w: u32, h: u32, path: &Path, r: f32) -> Option<Vec<f32>> {
    let mut pm = Pixmap::new(w, h)?;
    let white = solid(Color::WHITE);
    pm.fill_path(path, &white, FillRule::Winding, Transform::identity(), None);
    if r > 0.0 {
        stroke_path(&mut pm, path, &white, r * 2.0);
    }
    Some(alpha_of(&pm))
}

fn same(a: &Color, b: &Color) -> bool {
    a.to_color_u8() == b.to_color_u8()
}

/// Pinta un conjunto de letras que comparten opacidad y desenfoque.
fn paint_group(pm: &mut Pixmap, items: &[&It], s: &Style, hot: Option<&Hot>) -> Option<()> {
    let (w, h) = (pm.width(), pm.height());
    let (wu, hu) = (w as usize, h as usize);
    let px = s.px;
    let op = s.opacity;
    // Contorno de todo el grupo y rellenos por color y línea.
    let mut all = PathBuilder::new();
    let mut fills: Vec<(usize, Color, PathBuilder)> = Vec::new();
    let mut letters = false;
    for it in items {
        for (p, _) in &it.emoji {
            if let Some(p) = p.clone().transform(it.ts) {
                all.push_path(&p);
            }
        }
        let Some(p) = it.path.clone().and_then(|p| p.transform(it.ts)) else { continue };
        letters = true;
        all.push_path(&p);
        match fills.iter_mut().find(|f| f.0 == it.line && same(&f.1, &it.color)) {
            Some(f) => f.2.push_path(&p),
            None => {
                let mut pb = PathBuilder::new();
                pb.push_path(&p);
                fills.push((it.line, it.color, pb));
            }
        }
    }
    let all = all.finish()?;
    let fills: Vec<(usize, Color, Path)> = fills.into_iter().filter_map(|(l, c, pb)| Some((l, c, pb.finish()?))).collect();
    let reach = s.reach();
    let depth = s.f("extrudeDepth", 0.0) * px;

    // Eco: copias fantasma desenfocadas detrás del texto.
    let echoes = num(s.v, "echo", 0.0) as usize;
    if echoes > 0 {
        let d = s.f("echoDistance", 0.18) * px;
        let ang = s.f("echoAngle", 90.0).to_radians();
        let c0 = parse_color(st(s.v, "echoColor", st(s.v, "color", "#ffffff")), op * s.f("echoAlpha", 0.45));
        let many = strings(s.v, "echoColors");
        let sc = s.f("echoScale", 1.0);
        let b = s.f("echoBlur", 0.0) * px;
        let (cx, cy) = ((s.bounds.0 + s.bounds.2) * 0.5, (s.bounds.1 + s.bounds.3) * 0.5);
        for k in (1..=echoes.min(8)).rev() {
            let kf = k as f32;
            let c = if many.is_empty() { c0 } else { parse_color(many[(k - 1) % many.len()], op * s.f("echoAlpha", 1.0)) };
            let z = 1.0 + (sc - 1.0) * kf;
            let ts = Transform::from_translate(cx + ang.cos() * d * kf, cy + ang.sin() * d * kf).pre_scale(z, z).pre_translate(-cx, -cy);
            let Some(p) = all.clone().transform(ts) else { continue };
            let mut cov = if s.on("echoOutline") {
                let mut t = Pixmap::new(w, h)?;
                stroke_path(&mut t, &p, &solid(Color::WHITE), (px * 0.025).max(1.0));
                alpha_of(&t)
            } else {
                silhouette(w, h, &p, 0.0)?
            };
            if b > 0.3 {
                blur(&mut cov, wu, hu, b * kf, b * kf);
            }
            tint(pm, &cov, c, if s.on("echoOutline") || !many.is_empty() { 1.0 } else { (1.0 - (kf - 1.0) / echoes as f32).max(0.2) });
        }
    }
    // Estela de movimiento.
    let smear = s.f("smear", 0.0) * px;
    if smear > 0.5 {
        let mut cov = silhouette(w, h, &all, 0.0)?;
        // Rastro que se apaga hacia un lado (izquierda o arriba), como una foto barrida.
        let k = (-1.6 / smear).exp();
        if s.on("smearVertical") {
            for y in (0..hu - 1).rev() {
                for x in 0..wu {
                    cov[y * wu + x] = cov[y * wu + x].max(cov[(y + 1) * wu + x] * k);
                }
            }
            blur(&mut cov, wu, hu, px * 0.012, 0.0);
        } else {
            for row in cov.chunks_exact_mut(wu) {
                for x in (0..wu - 1).rev() {
                    row[x] = row[x].max(row[x + 1] * k);
                }
            }
            blur(&mut cov, wu, hu, 0.0, px * 0.012);
        }
        tint(pm, &cov, parse_color(st(s.v, "smearColor", st(s.v, "color", "#ffffff")), op * 0.85), 1.0);
    }
    // Resplandor: halo ancho + halo ceñido, para que se vea luz y no una mancha.
    let glow_color = hot.and_then(|h| h.glow).or_else(|| s.on("glow").then(|| parse_color(st(s.v, "glowColor", "#00e5d0"), op)));
    if let Some(c) = glow_color {
        let r = if s.on("glow") { s.f("glowBlur", 0.35) } else { 0.35 } * px;
        let cov = if s.on("hollow") {
            // Letra hueca: brilla el tubo, no el interior.
            let mut t = Pixmap::new(w, h)?;
            stroke_path(&mut t, &all, &solid(Color::WHITE), (reach + r * 0.05) * 2.0);
            alpha_of(&t)
        } else {
            silhouette(w, h, &all, reach + r * 0.06)?
        };
        let mut wide = cov.clone();
        blur(&mut wide, wu, hu, r * 0.5, r * 0.5);
        let mut tight = cov;
        blur(&mut tight, wu, hu, r * 0.16, r * 0.16);
        tint(pm, &wide, c, 1.5 * s.glow_gain);
        tint(pm, &tight, c, 0.85 * s.glow_gain);
    }
    if s.on("shadow") {
        let c = parse_color(st(s.v, "shadowColor", "#000000"), s.f("shadowAlpha", 0.58) * op);
        let dist = s.f("shadowDistance", 0.05) * px;
        let ang = s.f("shadowAngle", 90.0).to_radians();
        let p = all.clone().transform(Transform::from_translate(ang.cos() * dist, ang.sin() * dist))?;
        let b = s.f("shadowBlur", 0.0) * px * 0.35;
        if b > 0.4 {
            let mut cov = silhouette(w, h, &p, reach)?;
            blur(&mut cov, wu, hu, b, b);
            tint(pm, &cov, c, 1.15);
        } else {
            tint(pm, &silhouette(w, h, &p, reach)?, c, 1.0);
        }
    }
    // Volumen de las letras.
    if depth > 0.5 {
        let ang = s.f("extrudeAngle", 45.0).to_radians();
        let (vx, vy) = (ang.cos() * depth, ang.sin() * depth);
        let ow = s.f("extrudeOutline", 0.0) * px;
        if ow > 0.3 {
            let cov = extrude(&silhouette(w, h, &all, reach + ow)?, wu, hu, vx, vy);
            tint(pm, &cov, parse_color(st(s.v, "extrudeOutlineColor", "#000000"), op), 1.0);
        }
        let cov = extrude(&silhouette(w, h, &all, reach)?, wu, hu, vx, vy);
        let a = parse_color(st(s.v, "extrudeColor", "#000000"), op);
        match s.v.get("extrudeColor2").and_then(Value::as_str) {
            Some(b) => {
                let b = parse_color(b, op);
                let (c1, c2) = ([a.red(), a.green(), a.blue()], [b.red(), b.green(), b.blue()]);
                let (y0, y1) = (s.bounds.1, s.bounds.3 + vy.max(0.0));
                paint_cov(pm, &cov, |_, y| (mix3(c1, c2, (y as f32 - y0) / (y1 - y0).max(1.0)), a.alpha()));
            }
            None => tint(pm, &cov, a, 1.0),
        }
    }
    let hollow = s.on("hollow");
    let mode = st(s.v, "strokeMode", "outer");
    let erase = {
        let mut p = solid(Color::WHITE);
        p.blend_mode = BlendMode::DestinationOut;
        p
    };
    // Contornos exteriores, del mayor al menor.
    for (i, (r, c)) in s.outer.iter().enumerate().rev() {
        if hollow || c.alpha() < 0.99 {
            let inner = if i == 0 { s.stroke_r } else { s.outer[i - 1].0 };
            let mut t = Pixmap::new(w, h)?;
            stroke_path(&mut t, &all, &solid(*c), r * 2.0);
            if inner > 0.0 {
                stroke_path(&mut t, &all, &erase, inner * 2.0);
            }
            t.fill_path(&all, &erase, FillRule::Winding, Transform::identity(), None);
            pm.draw_pixmap(0, 0, t.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
        } else {
            stroke_path(pm, &all, &solid(*c), r * 2.0);
        }
    }
    let stroke_paint = |cs: &[Color]| {
        let mut p = solid(cs.first().copied().unwrap_or(Color::BLACK));
        if cs.len() > 1 {
            if let Some(g) = gradient(cs, s.bounds, s.f("strokeGradientAngle", 90.0), false) {
                p.shader = g;
            }
        }
        p
    };
    if s.stroke_r > 0.0 && mode == "outer" {
        let p = stroke_paint(&s.stroke_c);
        if hollow {
            let mut t = Pixmap::new(w, h)?;
            stroke_path(&mut t, &all, &p, s.stroke_r * 2.0);
            t.fill_path(&all, &erase, FillRule::Winding, Transform::identity(), None);
            pm.draw_pixmap(0, 0, t.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
        } else {
            stroke_path(pm, &all, &p, s.stroke_r * 2.0);
        }
    }
    // Aberración: dos copias de color asomando a los lados.
    let chroma = s.f("chroma", 0.0) * px;
    if chroma > 0.3 {
        let ang = s.f("chromaAngle", 0.0).to_radians();
        for (sign, key, def) in [(-1.0, "chromaA", "#00f0ff"), (1.0, "chromaB", "#ff0050")] {
            let ts = Transform::from_translate(ang.cos() * chroma * sign, ang.sin() * chroma * sign);
            pm.fill_path(&all, &solid(parse_color(st(s.v, key, def), op)), FillRule::Winding, ts, None);
        }
    }

    // Relleno.
    let tex = st(s.v, "texture", "");
    let bevel = s.f("bevel", 0.0);
    let gloss = s.f("gloss", 0.0);
    let needs_layer = !tex.is_empty() || bevel > 0.0 || gloss > 0.0 || s.sweep.is_some();
    if !hollow && letters {
        let mut layer = if needs_layer { Some(Pixmap::new(w, h)?) } else { None };
        {
            let out: &mut Pixmap = layer.as_mut().unwrap_or(pm);
            let own = parse_color(st(s.v, "color", "#ffffff"), op);
            for (line, c, path) in &fills {
                let mut p = solid(*c);
                // El degradado solo cubre las letras que llevan el color general.
                if s.gradient.len() > 1 && same(c, &own) {
                    let b = if st(s.v, "gradientBy", "line") == "all" { s.bounds } else { s.line_bounds(*line) };
                    if let Some(g) = gradient(&s.gradient, b, s.f("gradientAngle", 90.0), s.on("gradientHard")) {
                        p.shader = g;
                    }
                }
                if let Some(wipe) = hot.and_then(|h| h.wipe) {
                    let (x0, x1, t, from) = wipe;
                    let k = c01(t);
                    let stops = vec![GradientStop::new(0.0, *c), GradientStop::new(k, *c), GradientStop::new((k + 0.02).min(1.0), from), GradientStop::new(1.0, from)];
                    if k < 1.0 {
                        if let Some(g) = LinearGradient::new(Point::from_xy(x0, 0.0), Point::from_xy(x1.max(x0 + 1.0), 0.0), stops, SpreadMode::Pad, Transform::identity()) {
                            p.shader = g;
                        }
                    }
                }
                out.fill_path(path, &p, FillRule::Winding, Transform::identity(), None);
            }
        }
        if let Some(mut layer) = layer {
            if !tex.is_empty() {
                let c2 = parse_color(st(s.v, "textureColor", "#000000"), 1.0);
                let c2 = [c2.red(), c2.green(), c2.blue()];
                let k = 1.0 / px;
                let (bx, by) = (s.bounds.0, s.bounds.1);
                let lines: Vec<(f32, f32)> = if s.curved { vec![] } else { s.lines.iter().map(|l| (l.base - l.px * 0.74, l.base + l.px * 0.24)).collect() };
                for (i, d) in layer.pixels_mut().iter_mut().enumerate() {
                    let a = d.alpha();
                    if a == 0 {
                        continue;
                    }
                    let (x, y) = ((i % wu) as f32, (i / wu) as f32);
                    let top = lines.iter().rev().find(|l| y >= l.0).map(|l| l.0).unwrap_or(by);
                    let inv = 1.0 / a as f32;
                    let base = [d.red() as f32 * inv, d.green() as f32 * inv, d.blue() as f32 * inv];
                    let (c, ta) = texture(tex, (x - bx) * k, (y - top) * k, base, c2);
                    let na = a as f32 * ta;
                    let q = |v: f32| (v.clamp(0.0, 1.0) * na + 0.5).min(na.round()) as u8;
                    if let Some(p) = PremultipliedColorU8::from_rgba(q(c[0]), q(c[1]), q(c[2]), na.round() as u8) {
                        *d = p;
                    }
                }
            }
            let cov = alpha_of(&layer);
            if bevel > 0.0 {
                // Luz desde arriba a la izquierda calculada con la pendiente de la
                // máscara desenfocada: da canto redondeado a las letras.
                let mut b = cov.clone();
                let sig = (px * 0.028).max(0.8);
                blur(&mut b, wu, hu, sig, sig);
                let g = sig * 1.9 * bevel;
                paint_cov(&mut layer, &cov, |x, y| {
                    if x == 0 || y == 0 || x + 1 >= wu || y + 1 >= hu {
                        return ([0.0; 3], 0.0);
                    }
                    let i = y * wu + x;
                    let l = ((b[i + 1] - b[i - 1]) * 0.6 + (b[i + wu] - b[i - wu]) * 0.8) * g;
                    if l > 0.0 { ([1.0; 3], (l * 0.9).min(0.85)) } else { ([0.0; 3], (-l * 0.7).min(0.6)) }
                });
            }
            if gloss > 0.0 {
                let lines: Vec<(f32, f32)> = if s.curved { vec![(s.bounds.1, s.bounds.3 - s.bounds.1)] } else { s.lines.iter().map(|l| (l.base - l.px * 0.74, l.px * 0.76)).collect() };
                paint_cov(&mut layer, &cov, |x, y| {
                    let y = y as f32;
                    let Some(l) = lines.iter().rev().find(|l| y >= l.0) else { return ([1.0; 3], gloss * 0.6) };
                    let t = (y - l.0) / l.1;
                    let edge = 0.47 + (x as f32 / px * 1.7).sin() * 0.03;
                    ([1.0; 3], if t < edge { gloss * (0.62 - t * 0.7) } else { 0.0 })
                });
            }
            if let Some(p) = s.sweep {
                let (x0, x1) = (s.bounds.0 - px, s.bounds.2 + px);
                let c = x0 + (x1 - x0) * p;
                paint_cov(&mut layer, &cov, |x, y| {
                    let d = (x as f32 - c + (y as f32 - s.bounds.1) * 0.45) / (px * 0.28);
                    ([1.0; 3], (-d * d).exp() * 0.95)
                });
            }
            pm.draw_pixmap(0, 0, layer.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
        }
    }
    // Contorno sobre la letra o por dentro de ella.
    let inner = s.f("innerStrokeWidth", 0.0) * px;
    let inside = |pm: &mut Pixmap, r: f32, p: &Paint| -> Option<()> {
        let mut t = Pixmap::new(w, h)?;
        stroke_path(&mut t, &all, p, r * 2.0);
        let mut keep = solid(Color::WHITE);
        keep.blend_mode = BlendMode::DestinationIn;
        t.fill_path(&all, &keep, FillRule::Winding, Transform::identity(), None);
        // Fuera de la caja del trazado `fill_path` no toca nada: se recorta a mano.
        let m = silhouette(w, h, &all, 0.0)?;
        for (d, m) in t.pixels_mut().iter_mut().zip(&m) {
            if *m <= 0.0 {
                *d = PremultipliedColorU8::TRANSPARENT;
            }
        }
        pm.draw_pixmap(0, 0, t.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
        Some(())
    };
    if s.stroke_r > 0.0 && mode == "center" {
        stroke_path(pm, &all, &stroke_paint(&s.stroke_c), s.stroke_r);
    } else if s.stroke_r > 0.0 && mode == "inside" {
        inside(pm, s.stroke_r, &stroke_paint(&s.stroke_c));
    }
    if inner > 0.3 {
        inside(pm, inner, &solid(parse_color(st(s.v, "innerStrokeColor", "#ffffff"), op)));
    }
    // Emojis a todo color.
    for it in items {
        for (p, c) in &it.emoji {
            let c = match c {
                Some(c) => Color::from_rgba8(c[0], c[1], c[2], (c[3] as f32 * op) as u8),
                None => it.color,
            };
            pm.fill_path(p, &solid(c), FillRule::Winding, it.ts, None);
        }
    }
    Some(())
}

/// Resalte de karaoke del grupo de la palabra activa.
#[derive(Clone)]
struct Hot {
    glow: Option<Color>,
    /// Barrido de color: (x0, x1, progreso, color de partida).
    wipe: Option<(f32, f32, f32, Color)>,
}

fn blur_pixmap(pm: &mut Pixmap, sigma: f32) {
    let (w, h) = (pm.width() as usize, pm.height() as usize);
    let mut ch: [Vec<f32>; 4] = std::array::from_fn(|k| {
        pm.pixels()
            .iter()
            .map(|p| [p.red(), p.green(), p.blue(), p.alpha()][k] as f32)
            .collect()
    });
    for c in ch.iter_mut() {
        blur(c, w, h, sigma, sigma);
    }
    for (i, d) in pm.pixels_mut().iter_mut().enumerate() {
        let a = (ch[3][i] + 0.5).min(255.0) as u8;
        let q = |v: f32| ((v + 0.5) as u8).min(a);
        if let Some(p) = PremultipliedColorU8::from_rgba(q(ch[0][i]), q(ch[1][i]), q(ch[2][i]), a) {
            *d = p;
        }
    }
}

/// Figuras de los adornos, centradas en el origen con radio 1.
fn deco_shape(kind: &str) -> Option<Path> {
    let mut pb = PathBuilder::new();
    match kind {
        "hearts" => {
            pb.move_to(0.0, 0.9);
            pb.cubic_to(-1.5, -0.1, -0.85, -1.15, 0.0, -0.45);
            pb.cubic_to(0.85, -1.15, 1.5, -0.1, 0.0, 0.9);
        }
        "stars" => {
            for i in 0..10 {
                let r = if i % 2 == 0 { 1.0 } else { 0.45 };
                let a = -PI / 2.0 + i as f32 * PI / 5.0;
                if i == 0 { pb.move_to(a.cos() * r, a.sin() * r) } else { pb.line_to(a.cos() * r, a.sin() * r) }
            }
        }
        "bubbles" | "confetti" => {
            if kind == "bubbles" {
                pb.push_circle(0.0, 0.0, 0.8);
            } else {
                pb.push_rect(Rect::from_xywh(-0.35, -0.75, 0.7, 1.5)?);
            }
        }
        "snow" => {
            for i in 0..3 {
                let (s, c) = (i as f32 * PI / 3.0).sin_cos();
                let (nx, ny) = (-s * 0.12, c * 0.12);
                pb.move_to(c + nx, s + ny);
                pb.line_to(c - nx, s - ny);
                pb.line_to(-c - nx, -s - ny);
                pb.line_to(-c + nx, -s + ny);
                pb.close();
            }
            // Ramitas de cada brazo del copo.
            for i in 0..6 {
                let a = i as f32 * PI / 3.0;
                for side in [-1.0f32, 1.0] {
                    let (bs, bc) = (a + side * 0.85).sin_cos();
                    let (s, c) = a.sin_cos();
                    let (x, y) = (c * 0.5, s * 0.5);
                    let (nx, ny) = (-bs * 0.07, bc * 0.07);
                    let (ex, ey) = (x + bc * 0.42, y + bs * 0.42);
                    let q = [(x + nx, y + ny), (x - nx, y - ny), (ex - nx, ey - ny), (ex + nx, ey + ny)];
                    pb.move_to(q[0].0, q[0].1);
                    for p in &q[1..] {
                        pb.line_to(p.0, p.1);
                    }
                    pb.close();
                }
            }
        }
        "bolts" => {
            for (i, (x, y)) in [(0.15, -1.0), (-0.6, 0.15), (-0.08, 0.15), (-0.2, 1.0), (0.6, -0.25), (0.08, -0.25)].iter().enumerate() {
                if i == 0 { pb.move_to(*x, *y) } else { pb.line_to(*x, *y) }
            }
        }
        "rays" => {
            pb.move_to(-0.16, -0.9);
            pb.line_to(0.16, -0.9);
            pb.line_to(0.05, 0.7);
            pb.line_to(-0.05, 0.7);
        }
        _ => {
            // Destello de cuatro puntas.
            pb.move_to(0.0, -1.0);
            pb.quad_to(0.1, -0.1, 1.0, 0.0);
            pb.quad_to(0.1, 0.1, 0.0, 1.0);
            pb.quad_to(-0.1, 0.1, -1.0, 0.0);
            pb.quad_to(-0.1, -0.1, 0.0, -1.0);
        }
    }
    pb.close();
    pb.finish()
}

fn paint_decor(pm: &mut Pixmap, s: &Style, behind: bool) {
    let kind = st(s.v, "decor", "");
    if kind.is_empty() || kind == "none" || (st(s.v, "decorLayer", "front") == "back") != behind {
        return;
    }
    let Some(shape) = deco_shape(kind) else { return };
    let px = s.px;
    let n = num(s.v, "decorCount", 7.0).clamp(1.0, 40.0) as u32;
    let size = s.f("decorSize", 0.16) * px;
    let colors = {
        let l = strings(s.v, "decorColors");
        if l.is_empty() { vec![st(s.v, "decorColor", "#ffffff")] } else { l }
    };
    let (x0, y0, x1, y1) = s.bounds;
    let (cx, cy) = ((x0 + x1) * 0.5, (y0 + y1) * 0.5);
    let (rx, ry) = ((x1 - x0) * 0.5 + px * 0.16, (y1 - y0) * 0.5 + px * 0.14);
    for i in 0..n {
        let t = (i as f32 + hash(i, 400) * 0.6) / n as f32;
        // Reparto por el perímetro de la caja.
        let per = t * (4.0 * rx + 4.0 * ry);
        let (x, y) = if per < 2.0 * rx {
            (cx - rx + per, cy - ry)
        } else if per < 2.0 * rx + 2.0 * ry {
            (cx + rx, cy - ry + per - 2.0 * rx)
        } else if per < 4.0 * rx + 2.0 * ry {
            (cx + rx - (per - 2.0 * rx - 2.0 * ry), cy + ry)
        } else {
            (cx - rx, cy + ry - (per - 4.0 * rx - 2.0 * ry))
        };
        let (x, y) = (x + (hash(i, 401) - 0.5) * px * 0.16, y + (hash(i, 402) - 0.5) * px * 0.2);
        let r = size * (0.5 + hash(i, 403) * 0.9);
        let rot = match kind {
            "rays" => (y - cy).atan2(x - cx).to_degrees() + 90.0,
            "sparkle" | "snow" => 0.0,
            _ => (hash(i, 404) - 0.5) * 50.0,
        };
        let ts = Transform::from_translate(x, y).pre_concat(Transform::from_rotate(rot)).pre_scale(r, r);
        let c = parse_color(colors[i as usize % colors.len()], s.opacity);
        if kind == "bubbles" {
            if let Some(p) = shape.clone().transform(ts) {
                stroke_path(pm, &p, &solid(c), (r * 0.18).max(1.0));
            }
        } else {
            pm.fill_path(&shape, &solid(c), FillRule::Winding, ts, None);
        }
    }
}

fn skewed(x: f32, y: f32, w: f32, h: f32, k: f32) -> Option<Path> {
    let d = h * k;
    let mut pb = PathBuilder::new();
    pb.move_to(x + d * 0.5, y);
    pb.line_to(x + w + d * 0.5, y);
    pb.line_to(x + w - d * 0.5, y + h);
    pb.line_to(x - d * 0.5, y + h);
    pb.close();
    pb.finish()
}

/// Brochazo: rectángulo con los extremos deshilachados.
fn brushed(x: f32, y: f32, w: f32, h: f32) -> Option<Path> {
    let n = 14;
    let mut pb = PathBuilder::new();
    let jag = |i: i32, s: u32| (hash(i as u32, s) - 0.35) * h * 0.42;
    pb.move_to(x, y + h * 0.05);
    for i in 0..=n {
        let t = i as f32 / n as f32;
        pb.line_to(x + w * t, y + (hash(i as u32, 500) - 0.5) * h * 0.10);
    }
    for i in 0..=n {
        pb.line_to(x + w + jag(i, 501), y + h * i as f32 / n as f32);
    }
    for i in 0..=n {
        let t = 1.0 - i as f32 / n as f32;
        pb.line_to(x + w * t, y + h + (hash(i as u32, 502) - 0.5) * h * 0.10);
    }
    for i in 0..=n {
        pb.line_to(x - jag(i, 503), y + h * (1.0 - i as f32 / n as f32));
    }
    pb.close();
    pb.finish()
}

fn paint_background(pm: &mut Pixmap, s: &Style, size: (f32, f32), origin: (f32, f32), pad: f32, fade: f32) {
    let v = s.v;
    let bg = st(v, "background", "transparent");
    let style = st(v, "backgroundStyle", "rounded");
    let alpha = s.f("backgroundAlpha", 1.0) * s.opacity * fade;
    let radius = s.f("backgroundRadius", 0.16) * s.px;
    let (ox, oy) = origin;
    let full = (ox - pad, oy - pad, size.0 + pad * 2.0, size.1 + pad * 2.0);
    let per_line = |k: f32| -> Vec<(f32, f32, f32, f32)> {
        s.lines
            .iter()
            .filter(|l| l.x1 - l.x0 > 1.0)
            .map(|l| (l.x0 - pad * k, l.base - l.px * 0.80 - pad * 0.45, l.x1 - l.x0 + pad * 2.0 * k, l.px * 1.06 + pad * 0.9))
            .collect()
    };
    let boxes = match style {
        "line" | "line-pill" | "line-skew" | "line-brush" => per_line(1.4),
        "half" => s
            .lines
            .iter()
            .filter(|l| l.x1 - l.x0 > 1.0)
            .map(|l| (l.x0 - pad, l.base - l.px * 0.28, l.x1 - l.x0 + pad * 2.0, l.px * 0.40))
            .collect(),
        "band" => {
            let h = (size.1 * 0.42).max(2.0);
            vec![(ox - pad * 2.0, oy + (size.1 - h) * 0.5, size.0 + pad * 4.0, h)]
        }
        _ => vec![full],
    };
    let colors: Vec<Color> = strings(v, "backgroundGradient").iter().map(|c| parse_color(c, alpha)).collect();
    let bw = s.f("backgroundBorderWidth", 0.0) * s.px * 0.2;
    // Sombra dura de la caja (pegatina, etiqueta).
    let drop = s.f("backgroundShadow", 0.0) * s.px;
    for b in boxes {
        let (x, y, w, h) = b;
        let path = match style {
            "square" | "half" | "band" => rounded_rect(x, y, w, h, 0.01),
            "pill" | "line-pill" => rounded_rect(x, y, w, h, h * 0.5),
            "skew" | "line-skew" => skewed(x, y, w, h, 0.32),
            "brush" | "line-brush" => brushed(x, y, w, h),
            _ => rounded_rect(x, y, w, h, radius.min(h * 0.5)),
        };
        let Some(path) = path else { continue };
        if drop > 0.3 {
            let c = parse_color(st(v, "backgroundShadowColor", "#000000"), alpha);
            pm.fill_path(&path, &solid(c), FillRule::Winding, Transform::from_translate(drop, drop), None);
        }
        if bg != "transparent" && !bg.is_empty() || colors.len() > 1 {
            let mut p = solid(parse_color(bg, alpha));
            if colors.len() > 1 {
                if let Some(g) = gradient(&colors, (x, y, x + w, y + h), s.f("backgroundGradientAngle", 0.0), false) {
                    p.shader = g;
                }
            }
            pm.fill_path(&path, &p, FillRule::Winding, Transform::identity(), None);
        }
        if bw > 0.2 {
            stroke_path(pm, &path, &solid(parse_color(st(v, "backgroundBorderColor", "#000000"), alpha)), bw.max(1.0));
        }
    }
}

// ─────────────────────────────── Entrada ───────────────────────────────

/// Rasteriza el bloque de texto. `scale` = alto del lienzo / 1080.
pub fn render(text: &Value, scale: f32) -> Option<Pixmap> {
    let mut body = st(text, "content", "").to_string();
    if body.trim().is_empty() {
        return None;
    }
    body = apply_case(&body, st(text, "textCase", "none"));
    let flag = |k: &str| text.get(k).and_then(Value::as_bool).unwrap_or(false);
    let px = (num(text, "size", 72.0) as f32 * scale).max(6.0);
    let opacity = num(text, "opacity", 1.0) as f32;
    let gfx = text.get("_glyphFx");
    let kara = text.get("_karaoke").filter(|_| gfx.is_none());
    let mode = kara.and_then(|k| k.get("mode")).and_then(Value::as_str).unwrap_or("color").to_string();
    let mut active = kara.and_then(|k| k.get("idx")).and_then(Value::as_u64).unwrap_or(0) as usize;
    // «Una a una»: el bloque entero es la palabra que suena.
    let single = kara.is_some() && mode.starts_with("one");
    if single {
        body = body.split_whitespace().nth(active).or_else(|| body.split_whitespace().last())?.to_string();
        active = 0;
    }
    let mut lay = layout(text, &body, px, (flag("bold"), flag("italic")), opacity)?;

    // ── Márgenes ──
    let stroke_r = {
        let r = num(text, "strokeWidth", 0.0) as f32 * px * 0.6;
        if r > 0.0 { r.max(0.6) } else { 0.0 }
    };
    let mut acc = if st(text, "strokeMode", "outer") == "outer" { stroke_r } else { 0.0 };
    let outer: Vec<(f32, Color)> = text
        .get("strokes")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|o| {
                    acc += num(o, "w", 0.04) as f32 * px;
                    Some((acc, parse_color(o.get("color")?.as_str()?, opacity * num(o, "alpha", 1.0) as f32)))
                })
                .collect()
        })
        .unwrap_or_default();
    let bg = st(text, "background", "transparent");
    let has_bg = (bg != "transparent" && !bg.is_empty()) || text.get("backgroundGradient").is_some_and(Value::is_array) || num(text, "backgroundBorderWidth", 0.0) > 0.0;
    let pad = if has_bg { num(text, "backgroundPadding", 0.22) as f32 * px } else { 0.0 };
    let f = |k: &str, d: f64| num(text, k, d) as f32 * px;
    let units: Vec<(&'static UnitAnim, f32, f32)> = text
        .get("_unit")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(|u| Some((unit_spec(st(u, "id", ""))?, num(u, "t", 0.0) as f32, num(u, "d", 1.0) as f32))).collect())
        .unwrap_or_default();
    let mut margin = pad * 1.5 + acc + px * 0.15;
    if flag("italic") {
        margin += 0.21 * px;
    }
    if flag("bold") {
        margin += (px * 0.045).max(1.0);
    }
    if let Some(fx) = gfx {
        margin += crate::fx_text::glyph_margin(fx, px);
    }
    if flag("glow") || mode == "glow" || mode == "neon" {
        margin += if flag("glow") { f("glowBlur", 0.35) } else { 0.35 * px } * 1.3;
    }
    if flag("shadow") {
        margin += f("shadowDistance", 0.05) + f("shadowBlur", 0.0) * 0.8;
    }
    margin += f("extrudeDepth", 0.0) + f("extrudeOutline", 0.0) + f("chroma", 0.0) + f("smear", 0.0) * 1.6 + f("backgroundShadow", 0.0);
    let echoes = num(text, "echo", 0.0) as f32;
    if echoes > 0.0 {
        margin += echoes * (f("echoDistance", 0.18) + f("echoBlur", 0.0) * 2.5) + echoes * (num(text, "echoScale", 1.0) as f32 - 1.0).max(0.0) * lay.w.max(lay.h) * 0.5;
    }
    if !st(text, "decor", "").is_empty() && st(text, "decor", "") != "none" {
        margin += px * 0.32 + f("decorSize", 0.16) * 1.4;
    }
    for (u, _, _) in &units {
        margin += px
            * match u.kind {
                "scatter" => 3.2,
                "fall" => 2.6,
                "cross" => 2.4,
                "whip" => 4.6,
                "drop" | "land" | "stamp" => 1.5,
                "stretch" | "elastic" | "spin" => 1.1,
                "breathe" => 0.2 + lay.w / px * 0.04,
                "glow" => 0.8,
                _ => 0.9,
            };
    }
    if kara.is_some() {
        margin += px * match mode.as_str() {
            "big" | "punch" | "one-slam" | "zoom" => 0.5,
            _ => 0.3,
        };
    }

    // ── Estado de cada letra ──
    let (ow, oh) = (lay.w, lay.h);
    let mid = ow * 0.5;
    for it in &mut lay.items {
        it.ts = Transform::identity();
    }
    let n_words = lay.items.iter().filter(|i| i.word != usize::MAX).map(|i| i.word + 1).max().unwrap_or(0);
    // Centro de cada palabra y línea, para girar y escalar alrededor.
    let mut words: Vec<(f32, f32, f32)> = vec![(f32::MAX, f32::MIN, 0.0); n_words];
    for it in &lay.items {
        if it.word != usize::MAX {
            let w = &mut words[it.word];
            *w = (w.0.min(it.x), w.1.max(it.x + it.adv), it.y - it.px * 0.35);
        }
    }
    let mut glow_gain = 1.0;
    let mut sweep = None;
    let mut caret: Option<(f32, f32, f32)> = None;
    let mut bg_fade = 1.0f32;
    for (u, t, d) in &units {
        match (u.phase, u.kind) {
            ("loop", "glow") => glow_gain *= 0.65 + 0.55 * (0.5 - 0.5 * (t / d * TAU).cos()),
            ("loop", "sweep") => sweep = Some((t / d * 1.6).min(1.0)),
            ("in" | "out", _) => bg_fade = bg_fade.min(c01(t / d * 2.5)),
            _ => {}
        }
        let count = match u.by {
            By::Letter => lay.items.iter().filter(|i| i.word != usize::MAX).count(),
            By::Word => n_words,
            By::Line => lay.lines.len(),
        }
        .max(1);
        // Puesto de cada unidad en el orden de entrada.
        let rank = |i: usize| -> f32 {
            match u.order {
                1 => (count - 1 - i) as f32,
                2 => ((i as f32 - (count - 1) as f32 * 0.5).abs() * 2.0).floor(),
                3 => hash(i as u32, 77) * (count - 1) as f32,
                _ => i as f32,
            }
        };
        let own = if count == 1 || u.kind == "type" { if u.kind == "type" { 0.0001 } else { *d } } else { (d * 0.5).max(d / count as f32) };
        let gap = if count > 1 { (d - own) / (count - 1) as f32 } else { 0.0 };
        let mut letter = 0usize;
        for it in lay.items.iter_mut().filter(|i| i.word != usize::MAX) {
            let i = match u.by {
                By::Letter => letter,
                By::Word => it.word,
                By::Line => it.line,
            };
            letter += 1;
            let (cx, cy) = match u.by {
                By::Letter => (it.x + it.adv * 0.5, it.y - it.px * 0.35),
                By::Word => ((words[it.word].0 + words[it.word].1) * 0.5, words[it.word].2),
                By::Line => lay.lines.get(it.line).map(|l| ((l.x0 + l.x1) * 0.5, l.base - l.px * 0.35)).unwrap_or((mid, oh * 0.5)),
            };
            let rel = (cx - mid) / px;
            let g = if u.phase == "loop" {
                looped(u.kind, t / d, i as u32, count as u32, rel)
            } else {
                // En la salida `t` es lo que queda: las primeras letras se van antes.
                let r = if u.phase == "out" { count as f32 - 1.0 - rank(i) } else { rank(i) };
                let q = c01((t - r * gap) / own);
                if u.kind == "type" && q > 0.0 {
                    let x = it.x + it.adv;
                    if caret.map(|c| it.y > c.1 + 1.0 || x > c.0).unwrap_or(true) {
                        caret = Some((x, it.y, it.px));
                    }
                }
                enter(u.kind, if t >= d { 1.0 } else { q }, i as u32, rel, u.phase == "out")
            };
            it.gs = combine(it.gs, g);
            it.ts = it.ts.post_concat(pivot(cx, cy, g, px));
        }
        if u.kind == "type" && caret.is_none() {
            caret = lay.lines.first().map(|l| (l.x0, l.base, l.px));
        }
    }

    // Efectos por letra (`fx_text`).
    if let Some(fx) = gfx {
        let n = lay.items.len();
        for (i, it) in lay.items.iter_mut().enumerate() {
            let (dx, dy, sc, on) = crate::fx_text::glyph_motion(fx, i, n, it.x, px);
            it.hidden |= !on;
            // Escala desde la línea base, como siempre han hecho estos efectos.
            it.ts = it.ts.post_concat(Transform::from_translate(it.x + dx, it.y + dy).pre_scale(sc, sc).pre_translate(-it.x, -it.y));
        }
    }

    // ── Karaoke ──
    let hot_s = kara.and_then(|k| k.get("color")).and_then(Value::as_str).unwrap_or("#ffe600").to_string();
    let hot_c = parse_color(&hot_s, opacity);
    let t = kara.map(|k| num(k, "t", 10.0) as f32).unwrap_or(10.0);
    let dur = kara.map(|k| num(k, "d", 0.3) as f32).unwrap_or(0.3).max(0.05);
    let mut kbox: Option<(f32, f32, f32, f32)> = None;
    let mut hot: Option<Hot> = None;
    if kara.is_some() {
        let on_box = {
            let c = crate::paint::hex(&hot_s).to_array();
            let l = c[0] as f32 * 0.299 + c[1] as f32 * 0.587 + c[2] as f32 * 0.114;
            if l > 150.0 { Color::from_rgba8(20, 20, 20, 255) } else { Color::WHITE }
        };
        let q = c01(t / 0.22);
        let active = kara.map(|k| num(k, "idx", 0.0) as usize).unwrap_or(0);
        let active_line = lay.items.iter().find(|i| i.word == active).map(|i| i.line).unwrap_or(usize::MAX);
        let push = {
            let to = match kara.and_then(|k| k.get("mode")).and_then(Value::as_str).unwrap_or("color") {
                "pop" | "boxpop" => 1.12,
                "big" | "punch" => 1.28,
                "tilt" => 1.15,
                "jelly" => 1.1,
                _ => 1.0,
            };
            let w = words.get(active).map(|w| (w.1 - w.0).max(0.0)).unwrap_or(0.0);
            (to - 1.0) * w * 0.5 / px * q
        };
        let grow = |to: f32| 1.0 + (to - 1.0) * if t > 5.0 { 1.0 } else { back(q) };
        let base = parse_color(st(text, "color", "#ffffff"), opacity);
        for it in lay.items.iter_mut().filter(|i| i.word != usize::MAX) {
            let (x0, x1, cy) = words[it.word];
            let cx = (x0 + x1) * 0.5;
            let mut g = REST;
            let m = mode.as_str();
            if it.word == active {
                it.z = 1;
                match m {
                    "pop" | "boxpop" => {
                        let s = grow(1.12);
                        (g.sx, g.sy) = (s, s);
                    }
                    "big" | "punch" => {
                        let s = grow(1.28);
                        (g.sx, g.sy) = (s, s);
                    }
                    "bounce" => {
                        let k = (c01(t / 0.32) * PI).sin();
                        g.dy = -k * 0.3;
                        g.sy = 1.0 + k * 0.1;
                    }
                    "tilt" => {
                        let s = grow(1.15);
                        (g.sx, g.sy) = (s, s);
                        g.rot = if it.word % 2 == 0 { -6.0 } else { 6.0 } * q;
                    }
                    "slide" | "fade" | "blur" | "zoom" | "flip" | "drop" => {
                        let kind = match m {
                            "slide" => "rise",
                            "zoom" => "land",
                            k => k,
                        };
                        g = enter(kind, q, it.word as u32, 0.0, false);
                    }
                    "one" | "one-slam" | "one-blur" | "one-slide" => {
                        let kind = match m {
                            "one-slam" => "stamp",
                            "one-blur" => "blur",
                            "one-slide" => "rise",
                            _ => "pop",
                        };
                        g = enter(kind, q, it.word as u32, 0.0, false);
                    }
                    "jelly" => {
                        let k = (1.0 - c01(t / 0.5)) * (t * 22.0).sin() * 0.22;
                        (g.sx, g.sy) = (1.1 + k, 1.1 - k);
                    }
                    "shake" => {
                        let k = (t * 24.0) as u32;
                        if t < 0.35 {
                            g.dx = (hash(k, 1) - 0.5) * 0.14;
                            g.dy = (hash(k, 2) - 0.5) * 0.14;
                        }
                    }
                    _ => {}
                }
                it.color = match m {
                    "box" | "boxpop" | "boxslide" => on_box,
                    "marker" | "reveal" | "slide" | "fade" | "blur" | "zoom" | "flip" | "drop" | "one" | "one-slam" | "one-blur" | "one-slide" | "typeword" => {
                        if st(text, "highlight", "").is_empty() && m != "marker" && m != "reveal" { it.color } else if m == "marker" { it.color } else { hot_c }
                    }
                    "glow" | "neon" => parse_color("#ffffff", opacity),
                    _ => hot_c,
                };
            } else {
                let later = it.word > active;
                match m {
                    "reveal" | "slide" | "fade" | "blur" | "zoom" | "flip" | "drop" | "typeword" => it.hidden |= later,
                    "dim" if later => g.a = 0.38,
                    "punch" | "focus" => g.a = 0.38,
                    "wipe" if !later => it.color = hot_c,
                    "neon" => g.a = 0.45,
                    _ => {}
                }
                // La palabra activa crece: las de su línea se apartan para no tocarse.
                if it.line == active_line {
                    g.dx += if later { push } else { -push };
                }
            }
            it.gs = combine(it.gs, g);
            it.ts = it.ts.post_concat(pivot(cx, cy, g, px));
        }
        if let Some((x0, x1, _)) = words.get(active).copied().filter(|w| w.1 > w.0) {
            let it = lay.items.iter().find(|i| i.word == active);
            let (by, wpx) = it.map(|i| (i.y, i.px)).unwrap_or((0.0, px));
            let mut b = (x0, by - wpx * 0.82, x1, by + wpx * 0.24);
            if mode == "boxslide" && active > 0 && t < 5.0 {
                // La caja viaja desde la palabra anterior.
                if let (Some(p), Some(pi)) = (words.get(active - 1), lay.items.iter().find(|i| i.word + 1 == active)) {
                    let e = out3(c01(t / 0.18));
                    let o = (p.0, pi.y - pi.px * 0.82, p.1, pi.y + pi.px * 0.24);
                    let l = |a: f32, b: f32| a + (b - a) * e;
                    b = (l(o.0, b.0), l(o.1, b.1), l(o.2, b.2), l(o.3, b.3));
                }
            }
            kbox = Some(b);
            match mode.as_str() {
                "glow" | "neon" => hot = Some(Hot { glow: Some(hot_c), wipe: None }),
                "wipe" => hot = Some(Hot { glow: None, wipe: Some((x0, x1, t / dur, base)) }),
                _ => {}
            }
        }
    }

    // ── Curva ──
    let curve = num(text, "curve", 0.0) as f32;
    let curved = curve.abs() > 0.5 && ow > 1.0;
    let mut over = (0.0f32, 0.0f32);
    if curved {
        let r = ow / (curve / 100.0 * PI * 1.5);
        let ymid = oh * 0.5;
        for it in &mut lay.items {
            let (pcx, pcy) = (it.x + it.adv * 0.5, it.y);
            let th = (pcx - mid) / r;
            let rr = r + (ymid - pcy);
            let (nx, ny) = (mid + rr * th.sin(), ymid + r - rr * th.cos());
            let ts = Transform::from_translate(nx, ny).pre_concat(Transform::from_rotate(th.to_degrees())).pre_translate(-pcx, -pcy);
            it.ts = it.ts.post_concat(ts);
            over.0 = over.0.max(-(nx - it.px)).max(nx + it.px - ow);
            over.1 = over.1.max(-(ny - it.px)).max(ny + it.px * 0.4 - oh);
        }
        over = (over.0.max(0.0), over.1.max(0.0));
    }

    // ── Lienzo ──
    let (mx, my) = (margin + over.0, margin + over.1);
    let w = (ow + mx * 2.0).ceil().max(1.0);
    let h = (oh + my * 2.0).ceil().max(1.0);
    if w > 16384.0 || h > 16384.0 {
        return None;
    }
    let mut pm = Pixmap::new(w as u32, h as u32)?;
    for it in &mut lay.items {
        it.ts = it.ts.pre_translate(it.x, it.y).post_translate(mx, my);
    }
    if let Some(Hot { wipe: Some(wp), .. }) = hot.as_mut() {
        wp.0 += mx;
        wp.1 += mx;
    }
    let lines: Vec<LineBox> = lay.lines.iter().map(|l| LineBox { x0: l.x0 + mx, x1: l.x1 + mx, base: l.base + my, px: l.px }).collect();
    let top = lines.first().map(|l| l.base - l.px * 0.74).unwrap_or(my);
    let bottom = lines.last().map(|l| l.base + l.px * 0.06).unwrap_or(h - my);
    let stroke_c: Vec<Color> = {
        let a = num(text, "strokeAlpha", 1.0) as f32 * opacity;
        let g = strings(text, "strokeGradient");
        if g.len() > 1 { g.iter().map(|c| parse_color(c, a)).collect() } else { vec![parse_color(st(text, "strokeColor", "#000000"), a)] }
    };
    let style = Style {
        v: text,
        px,
        opacity,
        stroke_r,
        stroke_c,
        outer,
        gradient: strings(text, "gradient").iter().map(|c| parse_color(c, opacity)).collect(),
        glow_gain,
        sweep,
        bounds: if curved { (mx - over.0, my - over.1, mx + ow + over.0, my + oh + over.1) } else { (mx, top, mx + ow, bottom) },
        lines,
        curved,
    };
    if has_bg {
        paint_background(&mut pm, &style, (ow, oh), (mx, my), pad, bg_fade);
    }
    paint_decor(&mut pm, &style, true);
    if let Some(b) = kbox {
        paint_word_box(&mut pm, &style, &mode, &hot_s, (b.0 + mx, b.1 + my, b.2 + mx, b.3 + my), t);
    }

    // ── Grupos por opacidad / desenfoque / capa ──
    for it in &mut lay.items {
        if let Some(hue) = it.gs.hue {
            it.color = {
                let c = hsv(hue, 0.85, 1.0);
                Color::from_rgba(c.red(), c.green(), c.blue(), opacity.clamp(0.0, 1.0)).unwrap_or(c)
            };
        }
    }
    type Key = (u8, u8, u8);
    let mut groups: Vec<(Key, Vec<&It>)> = Vec::new();
    for it in lay.items.iter().filter(|i| !i.hidden && (i.path.is_some() || !i.emoji.is_empty())) {
        let a = (it.gs.a.clamp(0.0, 1.0) * 10.0).round() as u8;
        if a == 0 {
            continue;
        }
        let key = (it.z, a, (it.gs.blur * 24.0).round().min(250.0) as u8);
        match groups.iter_mut().find(|g| g.0 == key) {
            Some(g) => g.1.push(it),
            None => groups.push((key, vec![it])),
        }
    }
    groups.sort_by_key(|g| g.0);
    for ((z, a, b), items) in &groups {
        let hot = if *z == 1 { hot.as_ref() } else { None };
        if *a >= 10 && *b == 0 {
            paint_group(&mut pm, items, &style, hot);
        } else {
            let Some(mut t) = Pixmap::new(pm.width(), pm.height()) else { continue };
            paint_group(&mut t, items, &style, hot);
            if *b > 0 {
                blur_pixmap(&mut t, *b as f32 / 24.0 * px);
            }
            let pp = PixmapPaint { opacity: *a as f32 / 10.0, ..PixmapPaint::default() };
            pm.draw_pixmap(0, 0, t.as_ref(), &pp, Transform::identity(), None);
        }
    }
    if flag("underline") {
        let c = solid(parse_color(st(text, "color", "#ffffff"), opacity));
        for l in style.lines.iter().filter(|l| l.x1 - l.x0 > 1.0) {
            if let Some(r) = Rect::from_xywh(l.x0, l.base + l.px * 0.1, l.x1 - l.x0, (l.px * 0.06).max(1.5)) {
                pm.fill_rect(r, &c, Transform::identity(), None);
            }
        }
    }
    if let Some((x, y, lp)) = caret.filter(|_| !curved) {
        if let Some(r) = Rect::from_xywh(x + mx + lp * 0.04, y + my - lp * 0.74, (lp * 0.06).max(1.5), lp * 0.9) {
            let c = st(text, "cursorColor", st(text, "color", "#ffffff"));
            pm.fill_rect(r, &solid(parse_color(c, opacity)), Transform::identity(), None);
        }
    }
    paint_decor(&mut pm, &style, false);
    let (fx, fy) = (flag("flipX"), flag("flipY"));
    if fx || fy {
        let mut t = Pixmap::new(pm.width(), pm.height())?;
        let ts = Transform::from_translate(if fx { pm.width() as f32 } else { 0.0 }, if fy { pm.height() as f32 } else { 0.0 })
            .pre_scale(if fx { -1.0 } else { 1.0 }, if fy { -1.0 } else { 1.0 });
        t.draw_pixmap(0, 0, pm.as_ref(), &PixmapPaint::default(), ts, None);
        pm = t;
    }
    Some(pm)
}

/// Transformación de un estado animado alrededor de (cx, cy).
fn pivot(cx: f32, cy: f32, g: Gs, px: f32) -> Transform {
    Transform::from_translate(cx + g.dx * px, cy + g.dy * px)
        .pre_concat(Transform::from_rotate(g.rot))
        .pre_scale(if g.sx == 0.0 { 0.001 } else { g.sx }, if g.sy == 0.0 { 0.001 } else { g.sy })
        .pre_translate(-cx, -cy)
}

/// Caja, subrayado o rotulador detrás de la palabra activa.
fn paint_word_box(pm: &mut Pixmap, s: &Style, mode: &str, hot: &str, b: (f32, f32, f32, f32), t: f32) {
    let px = s.px;
    let (x0, y0, x1, y1) = b;
    let q = out3(c01(t / 0.18));
    let (path, alpha) = match mode {
        "box" | "boxpop" | "boxslide" => {
            let pad = px * 0.12;
            let k = if mode == "boxpop" { 1.0 + 0.10 * back(c01(t / 0.2)) } else { 1.0 };
            let (cx, cy) = ((x0 + x1) * 0.5, (y0 + y1) * 0.5);
            let (w, h) = ((x1 - x0 + pad * 2.0) * k, (y1 - y0 + pad) * k);
            (rounded_rect(cx - w * 0.5, cy - h * 0.5, w, h, px * 0.2), 1.0)
        }
        "marker" => {
            let pad = px * 0.08;
            let top = y0 + (y1 - y0) * 0.45;
            (rounded_rect(x0 - pad, top, (x1 - x0 + pad * 2.0) * q.max(0.02), y1 - top, px * 0.06), 0.6)
        }
        "underline" => {
            let th = (px * 0.08).max(2.0);
            (rounded_rect(x0, y1 - th * 0.5, (x1 - x0) * q.max(0.02), th, th * 0.5), 1.0)
        }
        _ => return,
    };
    if let Some(p) = path {
        pm.fill_path(&p, &solid(parse_color(hot, s.opacity * alpha)), FillRule::Winding, Transform::identity(), None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texto_basico_se_dibuja_y_el_vacio_no() {
        assert!(render(&json!({ "content": "  " }), 1.0).is_none());
        let pm = render(&json!({ "content": "Hola", "size": 60 }), 1.0).unwrap();
        assert!(pm.pixels().iter().any(|p| p.alpha() == 255));
    }

    #[test]
    fn cada_animacion_por_letra_mueve_algo_y_acaba_en_reposo() {
        for u in UNIT_ANIMS {
            let key = match u.phase {
                "out" => "animationOut",
                "loop" => "animationLoop",
                _ => "animation",
            };
            let v = json!({ "content": "Hola tú\nya", "size": 40, key: u.id });
            let dur = 10.0;
            let t = if u.phase == "out" { dur - u.dur * 0.5 } else { u.dur * 0.37 };
            let a = unit_anim(&v, t, dur).unwrap_or_else(|| panic!("{} sin estado", u.id));
            let moved = render(&a, 1.0).unwrap();
            let plain = render(&v, 1.0).unwrap();
            assert!(moved.width() != plain.width() || moved.data() != plain.data(), "{} no cambia nada", u.id);
            if u.phase != "loop" {
                assert!(unit_anim(&v, 5.0, dur).is_none(), "{} no termina", u.id);
            }
        }
    }

    /// Lámina de muestras para mirar el resultado a ojo:
    /// `CUPCRAFT_SHEET=salida.png cargo test lamina -- --ignored`.
    #[test]
    #[ignore]
    fn lamina() {
        crate::sysfonts::prefetch();
        while crate::sysfonts::list().is_none() {
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        let out = std::env::var("CUPCRAFT_SHEET").unwrap();
        let items: Vec<Value> = serde_json::from_str(&std::fs::read_to_string(std::env::var("CUPCRAFT_SHEET_IN").unwrap()).unwrap()).unwrap();
        let (cols, cw, ch) = (6usize, 300usize, 180usize);
        let rows = items.len().div_ceil(cols);
        let mut sheet = Pixmap::new((cols * cw) as u32, (rows * ch) as u32).unwrap();
        sheet.fill(Color::from_rgba8(40, 40, 44, 255));
        let t0 = std::time::Instant::now();
        for (i, v) in items.iter().enumerate() {
            let Some(pm) = render(v, 1.0) else { continue };
            let k = ((cw - 8) as f32 / pm.width() as f32).min((ch - 8) as f32 / pm.height() as f32).min(1.0);
            let (x, y) = ((i % cols * cw) as f32, (i / cols * ch) as f32);
            let ts = Transform::from_translate(x + (cw as f32 - pm.width() as f32 * k) * 0.5, y + (ch as f32 - pm.height() as f32 * k) * 0.5).pre_scale(k, k);
            let pp = PixmapPaint { quality: resvg::tiny_skia::FilterQuality::Bicubic, ..PixmapPaint::default() };
            sheet.draw_pixmap(0, 0, pm.as_ref(), &pp, ts, None);
        }
        println!("{} textos en {:?}", items.len(), t0.elapsed());
        sheet.save_png(out).unwrap();
    }
}
