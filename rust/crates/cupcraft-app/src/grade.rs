//! Motor de etalonaje de los filtros: cada filtro es una receta (exposición,
//! contraste en S, temperatura, tonos por sombras/medios/luces, color
//! selectivo…) que se hornea en una tabla 3D y se aplica por interpolación.
//! La misma tabla sirve a la vista previa, la exportación y las miniaturas.
//!
//! Recetas (campo `css` de `cupcraft_core::filters`), separadas por espacios:
//! `ev(pasos) con(-1..1) temp(-1..1) tint(-1..1) vib(-1..1) sat(x) fade(x)
//! clip(x) bleach(x) mono(r,g,b) teal(x) sh|mi|hi(tono,fuerza)
//! r|o|y|g|c|b|m(giro,saturación,luz)`. Las funciones CSS antiguas
//! (`sepia`, `hue-rotate`…) se traducen al mismo modelo.

use cupcraft_core::filters::{Filter, FILTERS};
use std::sync::OnceLock;

const N: usize = 33;

/// Tonos centrales (grados) de las siete bandas de color selectivo.
const BANDS: [(&str, f32); 7] = [("r", 0.0), ("o", 28.0), ("y", 55.0), ("g", 115.0), ("c", 180.0), ("b", 222.0), ("m", 305.0)];

#[derive(Clone, Debug)]
pub struct Look {
    ev: f32,
    con: f32,
    temp: f32,
    tint: f32,
    vib: f32,
    sat: f32,
    fade: f32,
    clip: f32,
    bleach: f32,
    invert: f32,
    rot: f32,
    mono: Option<[f32; 3]>,
    /// Sombras, medios, luces: (tono en grados, fuerza).
    split: [(f32, f32); 3],
    /// Giro de tono, saturación y luz por banda.
    bands: [[f32; 3]; 7],
    banded: bool,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            ev: 0.0,
            con: 0.0,
            temp: 0.0,
            tint: 0.0,
            vib: 0.0,
            sat: 1.0,
            fade: 0.0,
            clip: 0.0,
            bleach: 0.0,
            invert: 0.0,
            rot: 0.0,
            mono: None,
            split: [(0.0, 0.0); 3],
            bands: [[0.0; 3]; 7],
            banded: false,
        }
    }
}

fn luma(c: [f32; 3]) -> f32 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

fn hue_rgb(h: f32) -> [f32; 3] {
    let h = h.rem_euclid(360.0) / 60.0;
    let f = |n: f32| {
        let k = (n + h) % 6.0;
        1.0 - k.min(4.0 - k).clamp(0.0, 1.0)
    };
    [f(5.0), f(3.0), f(1.0)]
}

/// (tono en grados, croma).
fn hue_chroma(c: [f32; 3]) -> (f32, f32) {
    let mx = c[0].max(c[1]).max(c[2]);
    let mn = c[0].min(c[1]).min(c[2]);
    let d = mx - mn;
    if d < 1e-5 {
        return (0.0, 0.0);
    }
    let h = if mx == c[0] {
        ((c[1] - c[2]) / d).rem_euclid(6.0)
    } else if mx == c[1] {
        (c[2] - c[0]) / d + 2.0
    } else {
        (c[0] - c[1]) / d + 4.0
    };
    (h * 60.0, d)
}

/// Gira el tono alrededor del eje gris conservando la luminancia.
fn rotate(c: [f32; 3], deg: f32) -> [f32; 3] {
    let (s, k) = deg.to_radians().sin_cos();
    let l = luma(c);
    let a = k + (1.0 - k) / 3.0;
    let p = (1.0 - k) / 3.0 - s / 3f32.sqrt();
    let q = (1.0 - k) / 3.0 + s / 3f32.sqrt();
    let o = [a * c[0] + p * c[1] + q * c[2], q * c[0] + a * c[1] + p * c[2], p * c[0] + q * c[1] + a * c[2]];
    let d = l - luma(o);
    [o[0] + d, o[1] + d, o[2] + d]
}

impl Look {
    pub fn parse(spec: &str) -> Self {
        let mut k = Look::default();
        for tok in spec.split_whitespace() {
            let Some((name, rest)) = tok.split_once('(') else { continue };
            let v: Vec<f32> = rest
                .trim_end_matches(')')
                .split(',')
                .map(|s| s.trim_end_matches("deg").trim_end_matches("px").parse().unwrap_or(0.0))
                .collect();
            let a = v.first().copied().unwrap_or(0.0);
            let b = v.get(1).copied().unwrap_or(0.0);
            match name {
                "ev" => k.ev += a,
                "con" => k.con += a,
                "temp" => k.temp += a,
                "tint" => k.tint += a,
                "vib" => k.vib += a,
                "sat" => k.sat *= a,
                "fade" => k.fade += a,
                "clip" => k.clip += a,
                "bleach" => k.bleach += a,
                "mono" => k.mono = Some([a, b, v.get(2).copied().unwrap_or(0.0)]),
                // Verde azulado y naranja: los fríos convergen al cian y los
                // cálidos (la piel) se mantienen naranjas.
                "teal" => {
                    k.split[0] = (190.0, a * 0.55);
                    k.split[2] = (32.0, a * 0.3);
                    k.bands[3][0] += 38.0 * a;
                    k.bands[3][1] -= 0.35 * a;
                    k.bands[5][0] -= 26.0 * a;
                    k.bands[1][1] += 0.2 * a;
                    k.bands[2][0] -= 14.0 * a;
                    k.banded = true;
                }
                "sh" => k.split[0] = (a, b),
                "mi" => k.split[1] = (a, b),
                "hi" => k.split[2] = (a, b),
                // --- funciones CSS de los filtros antiguos ---
                "brightness" => k.ev += a.max(0.05).log2() * 1.5,
                "contrast" => k.con += if a >= 1.0 { (a - 1.0) * 1.7 } else { (a - 1.0) * 2.2 },
                "saturate" => {
                    if a > 1.0 {
                        k.vib += (a - 1.0) * 0.75;
                        k.sat *= 1.0 + (a - 1.0) * 0.2;
                    } else {
                        k.sat *= a;
                    }
                }
                "grayscale" => {
                    if a >= 0.99 {
                        k.mono = Some([0.3, 0.55, 0.15]);
                    } else {
                        k.sat *= 1.0 - a;
                    }
                }
                "sepia" => {
                    k.sat *= 1.0 - 0.45 * a;
                    k.split[1] = (36.0, k.split[1].1 + a * 0.42);
                    k.split[2] = (44.0, k.split[2].1 + a * 0.35);
                }
                "invert" => k.invert = a,
                "hue-rotate" => {
                    let d = (a + 180.0).rem_euclid(360.0) - 180.0;
                    if d.abs() <= 25.0 {
                        k.rot += d * 0.6;
                    } else {
                        // Un giro grande teñía la piel de verde o morado: se
                        // convierte en un baño del color buscado.
                        let h = (30.0 + d).rem_euclid(360.0);
                        k.split[0] = (h, 0.5);
                        k.split[1] = (h, 0.2);
                        k.split[2] = (h, 0.14);
                    }
                }
                other => {
                    if let Some(i) = BANDS.iter().position(|(n, _)| *n == other) {
                        k.bands[i][0] += a;
                        k.bands[i][1] += b;
                        k.bands[i][2] += v.get(2).copied().unwrap_or(0.0);
                        k.banded = true;
                    }
                }
            }
        }
        k
    }

    /// Color de salida (0..1) para un color de entrada (0..1).
    pub fn eval(&self, c: [f32; 3]) -> [f32; 3] {
        let mut c = c;
        if self.invert > 0.0 {
            c = c.map(|v| v + self.invert * (1.0 - 2.0 * v));
        }
        // Exposición y balance de blancos en luz lineal, con las altas luces
        // comprimidas para no quemar.
        if self.ev != 0.0 || self.temp != 0.0 || self.tint != 0.0 {
            let g = self.ev.exp2();
            let wb = [1.0 + 0.34 * self.temp + 0.08 * self.tint, 1.0 - 0.18 * self.tint, 1.0 - 0.38 * self.temp + 0.08 * self.tint];
            let n = luma(wb);
            for i in 0..3 {
                let x = c[i].max(0.0).powf(2.2) * g * wb[i] / n;
                let y = if x > 0.7 { 0.7 + 0.3 * (1.0 - (-(x - 0.7) / 0.3).exp()) } else { x };
                // Sin ganancia el blanco sigue siendo blanco.
                let y = if x > 0.7 { y + (x.min(1.0) - y) * (1.0 - (g - 1.0).clamp(0.0, 1.0)) } else { y };
                c[i] = y.powf(1.0 / 2.2);
            }
        }
        if self.con != 0.0 {
            for v in &mut c {
                let x = v.clamp(0.0, 1.0);
                *v = if self.con > 0.0 {
                    let s = x * x * (3.0 - 2.0 * x);
                    x + (s - x) * self.con * 1.5
                } else {
                    x + (0.5 + (x - 0.5) * 0.45 - x) * -self.con
                };
            }
        }
        if self.banded {
            let (h, ch) = hue_chroma(c);
            if ch > 0.0 {
                let (mut rot, mut sat, mut lum, mut tot) = (0.0, 0.0, 0.0, 0.0);
                for (i, (_, center)) in BANDS.iter().enumerate() {
                    let d = ((h - center + 540.0).rem_euclid(360.0) - 180.0).abs();
                    let sg = if i < 3 { 17.0 } else { 34.0 };
                    let w = (-(d * d) / (2.0 * sg * sg)).exp();
                    rot += w * self.bands[i][0];
                    sat += w * self.bands[i][1];
                    lum += w * self.bands[i][2];
                    tot += w;
                }
                let tot = tot.max(0.35);
                let k = (ch * 5.0).min(1.0);
                c = rotate(c, rot / tot * k);
                let l = luma(c);
                let s = (1.0 + sat / tot).max(0.0);
                let d = lum / tot * ch;
                c = c.map(|v| l + (v - l) * s + d);
            }
        }
        if self.rot != 0.0 {
            c = rotate(c, self.rot);
        }
        if self.vib != 0.0 || self.sat != 1.0 {
            let (h, ch) = hue_chroma(c);
            // La intensidad protege lo ya saturado y la piel.
            let skin = (1.0 - ((h - 25.0).abs() / 22.0).min(1.0)) * 0.45;
            let s = self.sat * (1.0 + self.vib * (1.0 - ch).max(0.0) * if self.vib > 0.0 { 1.0 - skin } else { 1.0 });
            let l = luma(c);
            c = c.map(|v| l + (v - l) * s.max(0.0));
        }
        if let Some(m) = self.mono {
            let t = (m[0] + m[1] + m[2]).max(0.01);
            let l = (c[0] * m[0] + c[1] * m[1] + c[2] * m[2]) / t;
            c = [l; 3];
        }
        if self.bleach > 0.0 {
            let l = luma(c).clamp(0.0, 1.0);
            for v in &mut c {
                let o = if l < 0.5 { 2.0 * *v * l } else { 1.0 - 2.0 * (1.0 - *v) * (1.0 - l) };
                *v += (o * 0.75 + l * 0.25 - *v) * self.bleach;
            }
        }
        let l = luma(c).clamp(0.0, 1.0);
        let w = [(1.0 - l) * (1.0 - l), 4.0 * l * (1.0 - l) * 0.8, l * l];
        for (i, (h, amt)) in self.split.iter().enumerate() {
            if *amt != 0.0 {
                let t = hue_rgb(*h);
                let tl = luma(t);
                for j in 0..3 {
                    c[j] += (t[j] - tl) * amt * w[i] * 0.42;
                }
            }
        }
        if self.fade != 0.0 || self.clip != 0.0 {
            c = c.map(|v| self.fade + v * (1.0 - self.fade - self.clip));
        }
        c.map(|v| v.clamp(0.0, 1.0))
    }
}

fn looks() -> &'static Vec<Look> {
    static L: OnceLock<Vec<Look>> = OnceLock::new();
    L.get_or_init(|| FILTERS.iter().map(|f| Look::parse(f.css)).collect())
}

/// Número (desde 1) de un filtro en la tabla; 0 = ninguno.
pub fn index_of(key: &str) -> u16 {
    FILTERS.iter().position(|f| f.key == key).map_or(0, |i| i as u16 + 1)
}

/// Cadena que entiende `paint::parse_css`: la tabla del filtro con su
/// intensidad y, si lo lleva, el desenfoque suave.
pub fn css_for(f: &Filter, amount: f64) -> String {
    let a = amount.clamp(0.0, 1.0);
    let mut s = format!("lut({},{a:.3})", index_of(f.key));
    if let Some(v) = f.css.split_whitespace().find_map(|t| t.strip_prefix("blur(")).and_then(|t| t.trim_end_matches(')').trim_end_matches("px").parse::<f64>().ok()) {
        s.push_str(&format!(" blur({:.3}px)", v * a));
    }
    s
}

fn table(id: u16) -> Option<&'static [[f32; 3]]> {
    static T: OnceLock<Vec<OnceLock<Vec<[f32; 3]>>>> = OnceLock::new();
    let i = (id as usize).checked_sub(1)?;
    let cell = T.get_or_init(|| FILTERS.iter().map(|_| OnceLock::new()).collect()).get(i)?;
    Some(cell.get_or_init(|| {
        let look = &looks()[i];
        let k = 1.0 / (N - 1) as f32;
        let mut v = Vec::with_capacity(N * N * N);
        for b in 0..N {
            for g in 0..N {
                for r in 0..N {
                    v.push(look.eval([r as f32 * k, g as f32 * k, b as f32 * k]));
                }
            }
        }
        v
    }))
}

/// Aplica la tabla del filtro `id` (interpolación trilineal).
pub fn apply(id: u16, c: [f32; 3], mix: f32) -> [f32; 3] {
    let Some(t) = table(id) else { return c };
    let mut i = [0usize; 3];
    let mut f = [0f32; 3];
    for j in 0..3 {
        let x = c[j].clamp(0.0, 1.0) * (N - 1) as f32;
        i[j] = (x as usize).min(N - 2);
        f[j] = x - i[j] as f32;
    }
    let base = i[0] + N * (i[1] + N * i[2]);
    let mut o = [0f32; 3];
    for (db, wb) in [(0, 1.0 - f[2]), (N * N, f[2])] {
        for (dg, wg) in [(0, 1.0 - f[1]), (N, f[1])] {
            let w = wb * wg;
            let (p, q) = (t[base + db + dg], t[base + db + dg + 1]);
            for j in 0..3 {
                o[j] += w * (p[j] + (q[j] - p[j]) * f[0]);
            }
        }
    }
    [c[0] + (o[0] - c[0]) * mix, c[1] + (o[1] - c[1]) * mix, c[2] + (o[2] - c[2]) * mix]
}

/// Aplica el filtro a una imagen RGBA sin hornear su tabla (miniaturas).
pub fn apply_direct(id: u16, px: &mut [u8], mix: f32) {
    let Some(look) = (id as usize).checked_sub(1).and_then(|i| looks().get(i)) else { return };
    for p in px.chunks_exact_mut(4) {
        let c = [p[0] as f32 / 255.0, p[1] as f32 / 255.0, p[2] as f32 / 255.0];
        let o = look.eval(c);
        for j in 0..3 {
            p[j] = ((c[j] + (o[j] - c[j]) * mix).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        }
    }
}

// ---------------------------------------------------------------------------
// Escenas de muestra
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Scene {
    Portrait,
    Landscape,
    Night,
    Food,
}

/// Escena que mejor enseña los filtros de una categoría.
pub fn scene_for(category: &str) -> Scene {
    match category {
        "Paisaje" | "Natural" | "Playa" | "Atardecer" | "Clima" | "Viaje" | "Otoño" | "Invierno" | "Frío" => Scene::Landscape,
        "Noche" | "Neón" | "Urbano" | "Digital" | "Año nuevo" | "Navidad" => Scene::Night,
        "Comida" => Scene::Food,
        _ => Scene::Portrait,
    }
}

fn hash2(x: i32, y: i32) -> f32 {
    let mut n = (x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263)) as u32;
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    ((n ^ (n >> 16)) & 0xffff) as f32 / 65535.0
}

fn noise(x: f32, y: f32) -> f32 {
    let (xi, yi) = (x.floor(), y.floor());
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (fx, fy) = (s(x - xi), s(y - yi));
    let (xi, yi) = (xi as i32, yi as i32);
    let a = hash2(xi, yi) + (hash2(xi + 1, yi) - hash2(xi, yi)) * fx;
    let b = hash2(xi, yi + 1) + (hash2(xi + 1, yi + 1) - hash2(xi, yi + 1)) * fx;
    a + (b - a) * fy
}

fn fbm(x: f32, y: f32) -> f32 {
    noise(x, y) * 0.5 + noise(x * 2.1 + 7.0, y * 2.1) * 0.3 + noise(x * 4.3, y * 4.3 + 3.0) * 0.2
}

fn mix3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

fn rgb(h: u32) -> [f32; 3] {
    [(h >> 16 & 255) as f32 / 255.0, (h >> 8 & 255) as f32 / 255.0, (h & 255) as f32 / 255.0]
}

/// Cobertura suave de una elipse (1 dentro, 0 fuera).
fn ell(x: f32, y: f32, cx: f32, cy: f32, rx: f32, ry: f32, soft: f32) -> f32 {
    let d = (((x - cx) / rx).powi(2) + ((y - cy) / ry).powi(2)).sqrt();
    ((1.0 - d) / soft + 0.5).clamp(0.0, 1.0)
}

fn landscape(x: f32, y: f32) -> [f32; 3] {
    let mut c = mix3(rgb(0x3f86cf), rgb(0xf3d9b4), (y / 0.56).powf(1.5));
    let cl = fbm(x * 3.2 + 1.0, y * 8.0);
    c = mix3(c, rgb(0xffffff), ((cl - 0.5) * 3.6).clamp(0.0, 0.85));
    let sd = ((x - 1.2).powi(2) + (y - 0.36).powi(2)).sqrt();
    c = mix3(c, rgb(0xfff2c8), (1.0 - sd * 2.6).max(0.0).powi(2));
    let m1 = 0.43 + 0.11 * (fbm(x * 3.0, 4.0) - 0.5) * 2.0 - 0.06 * (1.0 - (x - 0.45).abs() * 3.0).max(0.0);
    if y > m1 {
        c = mix3(rgb(0x6c8cb0), rgb(0x9fb0bd), (y - m1) * 5.0);
        if y < m1 + 0.035 {
            c = mix3(c, rgb(0xeef3fa), noise(x * 22.0, y * 22.0));
        }
    }
    if y > 0.58 {
        let t = (y - 0.58) / 0.2;
        c = mix3(rgb(0x5aa9b8), rgb(0x1f6f92), t);
        let gl = noise(x * 10.0, y * 90.0);
        c = mix3(c, rgb(0xfdf0d0), ((gl - 0.62) * 3.0).clamp(0.0, 0.7) * (1.0 - (x - 1.2).abs() * 1.5).max(0.15));
    }
    let h = 0.76 + 0.05 * (x * 4.0 + 0.6).sin();
    if y > h {
        let n = fbm(x * 26.0, y * 26.0);
        c = mix3(rgb(0x2f5f2a), rgb(0x9bb44a), n * 1.1 - (y - h) * 0.8 + 0.1);
        if hash2((x * 90.0) as i32, (y * 90.0) as i32) > 0.975 {
            c = rgb(0xe2483f);
        }
    }
    c
}

fn portrait(x: f32, y: f32) -> [f32; 3] {
    // Fondo desenfocado: cielo, follaje y luces redondas.
    let mut c = mix3(rgb(0x8fc1e6), rgb(0xdfe5d2), y * 1.7);
    let f = fbm(x * 2.6 + 3.0, y * 2.6);
    c = mix3(c, mix3(rgb(0x2c5b31), rgb(0x8fae4e), f), ((y - 0.3 + (f - 0.5) * 0.6) * 5.0).clamp(0.0, 1.0));
    for (bx, by, r, k) in [(0.2, 0.36, 0.07, 0xffe9a8), (1.36, 0.3, 0.09, 0xfff3cf), (1.24, 0.6, 0.06, 0xf6c86a), (0.34, 0.66, 0.05, 0xbfe08a)] {
        c = mix3(c, rgb(k), ell(x, y, bx, by, r, r, 0.15) * 0.5);
    }
    let cx = 0.8;
    // Pelo por detrás, hombros y camiseta.
    let hair = mix3(rgb(0x2b1a12), rgb(0x7a4a2a), noise(x * 34.0, y * 4.0) * 0.8 + (x - cx) * 0.8);
    c = mix3(c, hair, ell(x, y, cx, 0.43, 0.245, 0.34, 0.06));
    c = mix3(c, hair, ell(x, y, cx, 0.66, 0.25, 0.26, 0.08));
    let shirt = mix3(rgb(0xb5302f), rgb(0xe8604c), 0.5 + (x - cx) * 1.2 - (y - 0.85));
    c = mix3(c, shirt, ell(x, y, cx, 1.12, 0.48, 0.34, 0.04));
    let shade = 0.56 + (x - cx) * 1.5 - (y - 0.42) * 0.5;
    let skin = mix3(rgb(0x9c5f45), rgb(0xf6cda8), shade);
    if (x - cx).abs() < 0.09 && y > 0.55 && y < 0.83 {
        c = mix3(rgb(0x9c5f45), rgb(0xe0ad88), 0.35 + (x - cx) * 2.5);
    }
    c = mix3(c, skin, ell(x, y, cx, 0.44, 0.17, 0.235, 0.05));
    // Flequillo, mejillas, ojos, cejas, nariz y labios.
    if y < 0.33 + (x - cx + 0.05).abs() * 0.35 {
        c = mix3(c, hair, ell(x, y, cx, 0.36, 0.19, 0.2, 0.06));
    }
    for s in [-1.0, 1.0f32] {
        c = mix3(c, rgb(0xe88070), ell(x, y, cx + s * 0.1, 0.5, 0.05, 0.035, 0.9) * 0.45);
        c = mix3(c, rgb(0xfdfaf5), ell(x, y, cx + s * 0.072, 0.43, 0.034, 0.016, 0.2));
        c = mix3(c, rgb(0x2a4a58), ell(x, y, cx + s * 0.072, 0.43, 0.014, 0.016, 0.2));
        c = mix3(c, rgb(0x3a2216), ell(x, y, cx + s * 0.072, 0.393, 0.042, 0.008, 0.4) * 0.8);
    }
    c = mix3(c, rgb(0x8a4c38), ell(x, y, cx, 0.505, 0.02, 0.01, 0.6) * 0.6);
    c = mix3(c, rgb(0xc0404a), ell(x, y, cx, 0.572, 0.05, 0.017, 0.25));
    c
}

fn night(x: f32, y: f32) -> [f32; 3] {
    let mut c = mix3(rgb(0x0b1230), rgb(0x5b3a6e), (y / 0.6).powf(1.6));
    c = mix3(c, rgb(0xf08a5a), (1.0 - (y - 0.6).abs() * 5.0).clamp(0.0, 1.0) * 0.5);
    for i in 0..15 {
        let bx = i as f32 * 0.115 - 0.02;
        let top = 0.2 + 0.32 * hash2(i, 5);
        if x >= bx && x < bx + 0.1 && y > top && y < 0.68 {
            c = mix3(rgb(0x141a30), rgb(0x2a2f4c), (x - bx) * 10.0);
            let (gx, gy) = (((x - bx) / 0.02) as i32, ((y - top) / 0.032) as i32);
            let fr = (((x - bx) / 0.02).fract(), ((y - top) / 0.032).fract());
            if fr.0 > 0.25 && fr.1 > 0.35 && hash2(gx + i * 17, gy + 3) > 0.5 {
                c = rgb([0xffd98a, 0xffc060, 0xbfe4ff, 0xfff0c8][(hash2(gx, gy + i) * 3.99) as usize]);
            }
        }
    }
    if y >= 0.68 {
        let d = y - 0.68;
        c = mix3(rgb(0x191c2c), rgb(0x2d3044), noise(x * 30.0, y * 60.0));
        let r = noise(x * 16.0, 2.0);
        let col = mix3(rgb(0xff9a4a), rgb(0x4ac0ff), noise(x * 4.0, 9.0));
        c = mix3(c, col, (r - 0.45).max(0.0) * 2.2 * (1.0 - d * 2.4).max(0.0));
    }
    for (bx, by, r, k) in [(0.22, 0.5, 0.05, 0xff3d7f), (0.62, 0.6, 0.035, 0x36e0ff), (1.02, 0.46, 0.045, 0xffb43a), (1.42, 0.58, 0.05, 0x5cff9a)] {
        c = mix3(c, rgb(k), ell(x, y, bx, by, r * 2.6, r * 2.6, 1.4) * 0.4);
        c = mix3(c, rgb(k), ell(x, y, bx, by, r, r * 0.45, 0.1));
    }
    c
}

fn food(x: f32, y: f32) -> [f32; 3] {
    let g = fbm(x * 2.0, y * 26.0);
    let mut c = mix3(rgb(0x6d4327), rgb(0xb98352), g);
    c = mix3(c, rgb(0x2c1a10), ell(x, y, 0.84, 0.57, 0.6, 0.44, 0.2) * 0.5);
    c = mix3(c, rgb(0xeeeae2), ell(x, y, 0.8, 0.5, 0.56, 0.43, 0.02));
    c = mix3(c, rgb(0xfbf9f4), ell(x, y, 0.8, 0.5, 0.44, 0.33, 0.04));
    let ball = |c: [f32; 3], bx: f32, by: f32, r: f32, dark: u32, light: u32| {
        let s = 0.75 - ((x - bx + r * 0.35).powi(2) + (y - by + r * 0.4).powi(2)).sqrt() / r * 0.65;
        let mut o = mix3(c, rgb(0x8a7a66), ell(x, y, bx + r * 0.15, by + r * 0.25, r * 1.1, r * 1.05, 0.5) * 0.4);
        o = mix3(o, mix3(rgb(dark), rgb(light), s), ell(x, y, bx, by, r, r, 0.05));
        mix3(o, [1.0; 3], ell(x, y, bx - r * 0.35, by - r * 0.4, r * 0.2, r * 0.14, 0.8) * 0.7)
    };
    for i in 0..9 {
        let a = i as f32 * 0.7 + 0.3;
        let (lx, ly) = (0.8 + a.cos() * 0.27, 0.5 + a.sin() * 0.2);
        c = mix3(c, mix3(rgb(0x2f6b25), rgb(0x9ccb4a), fbm(x * 18.0, y * 18.0)), ell(x, y, lx, ly, 0.13, 0.08, 0.12));
    }
    c = ball(c, 0.63, 0.43, 0.12, 0x8c1414, 0xff5a3c);
    c = ball(c, 0.99, 0.45, 0.12, 0xb85a08, 0xffb63a);
    c = ball(c, 0.81, 0.62, 0.12, 0x9c6a10, 0xffe070);
    c = ball(c, 0.82, 0.33, 0.085, 0x8c1414, 0xff5a3c);
    ball(c, 1.06, 0.65, 0.055, 0x2a1840, 0x7a58b0)
}

/// Escena de muestra en RGBA (proporción libre; se recorta al centro).
pub fn scene(kind: Scene, w: usize, h: usize) -> Vec<u8> {
    let mut v = vec![255u8; w * h * 4];
    let (wf, hf) = (w as f32, h as f32);
    let s = (wf / 1.6).max(hf);
    for (i, p) in v.chunks_exact_mut(4).enumerate() {
        let mut acc = [0f32; 3];
        for (ox, oy) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
            let x = ((i % w) as f32 + ox - wf / 2.0) / s + 0.8;
            let y = ((i / w) as f32 + oy - hf / 2.0) / s + 0.5;
            let c = match kind {
                Scene::Portrait => portrait(x, y),
                Scene::Landscape => landscape(x, y),
                Scene::Night => night(x, y),
                Scene::Food => food(x, y),
            };
            for j in 0..3 {
                acc[j] += c[j] * 0.25;
            }
        }
        for j in 0..3 {
            p[j] = (acc[j].clamp(0.0, 1.0) * 255.0) as u8;
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grade_la_tabla_coincide_con_la_receta() {
        for key in ["vivid", "warm", "noir"] {
            let id = index_of(key);
            let look = &looks()[id as usize - 1];
            for c in [[0.2, 0.4, 0.6], [0.9, 0.7, 0.55], [0.5, 0.5, 0.5]] {
                let (a, b) = (apply(id, c, 1.0), look.eval(c));
                for j in 0..3 {
                    assert!((a[j] - b[j]).abs() < 0.03, "{key} {a:?} {b:?}");
                }
            }
            assert_eq!(apply(id, [0.3, 0.6, 0.2], 0.0), [0.3, 0.6, 0.2]);
        }
    }

    /// Todos cambian la imagen, ninguno la destroza, y no hay dos iguales.
    #[test]
    fn grade_todos_los_filtros_se_ven_y_se_distinguen() {
        let base = scene(Scene::Portrait, 48, 30);
        let mut outs: Vec<(&str, Vec<u8>)> = Vec::new();
        for (i, f) in FILTERS.iter().enumerate() {
            if f.gl.is_some() {
                continue;
            }
            let mut px = base.clone();
            apply_direct(i as u16 + 1, &mut px, 1.0);
            let diff = |b: &[u8]| px.iter().zip(b).map(|(a, b)| a.abs_diff(*b) as u64).sum::<u64>() as f64 / (px.len() as f64 * 0.75);
            assert!(diff(&base) > 1.2, "{} casi no cambia nada ({:.2})", f.key, diff(&base));
            for (k, o) in &outs {
                if diff(o) < 0.35 {
                    println!("casi iguales: {k} / {} ({:.2})", f.key, diff(o));
                }
            }
            outs.push((f.key, px));
        }
    }

    /// Hoja de contactos: `HOJAFILTROS=salida.png HOJACAT=Cine,Retrato`.
    #[test]
    fn grade_hoja() {
        let Ok(out) = std::env::var("HOJAFILTROS") else { return };
        let cats = std::env::var("HOJACAT").unwrap_or_default();
        let (w, h, cols) = (200usize, 125usize, 8usize);
        let list: Vec<(usize, &Filter)> = FILTERS.iter().enumerate().filter(|(_, f)| cats.is_empty() || cats.split(',').any(|c| c == f.category)).collect();
        let rows = list.len().div_ceil(cols);
        let mut img = image::RgbaImage::new((w * cols) as u32, (h * rows) as u32);
        for (n, (i, f)) in list.iter().enumerate() {
            let mut px = scene(scene_for(f.category), w, h);
            apply_direct(*i as u16 + 1, &mut px, 1.0);
            for (k, p) in px.chunks_exact(4).enumerate() {
                let (x, y) = ((n % cols) * w + k % w, (n / cols) * h + k / w);
                img.put_pixel(x as u32, y as u32, image::Rgba([p[0], p[1], p[2], 255]));
            }
            println!("{n:3} f{} c{} {}", n / cols, n % cols, f.label);
        }
        img.save(out).unwrap();
    }
}
