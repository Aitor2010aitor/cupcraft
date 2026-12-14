//! Sólidos y escenas 3D: el fotograma se usa como textura de poliedros convexos
//! (rayos contra planos), elipsoide/toro/cilindro, láminas, carrusel y sala.
//!
//! Todo gira con el tiempo del clip. La cámara, la luz y las bases de las caras
//! se calculan una vez por fotograma; los rayos que no tocan la esfera
//! envolvente se descartan y solo los bordes se suavizan con muestras extra.
//! El fondo queda transparente (alfa 0).

use crate::fx_engine::*;
use rayon::prelude::*;
use std::f32::consts::{PI, TAU};

pub type V3 = [f32; 3];

pub fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn norm(a: V3) -> V3 {
    let l = dot(a, a).sqrt().max(1e-6);
    [a[0] / l, a[1] / l, a[2] / l]
}
/// Punto `o + d·t`.
pub fn along(o: V3, d: V3, t: f32) -> V3 {
    [o[0] + d[0] * t, o[1] + d[1] * t, o[2] + d[2] * t]
}
/// Rota alrededor de Y y luego de X.
fn rot_yx(v: V3, ay: f32, ax: f32) -> V3 {
    let (sy, cy) = ay.sin_cos();
    let (x, z) = (v[0] * cy + v[2] * sy, -v[0] * sy + v[2] * cy);
    let (sx, cx) = ax.sin_cos();
    [x, v[1] * cx - z * sx, v[1] * sx + z * cx]
}
/// Inversa exacta de `rot_yx` (primero deshace X y después Y).
fn unrot_yx(v: V3, ay: f32, ax: f32) -> V3 {
    let (sx, cx) = (-ax).sin_cos();
    let (y, z) = (v[1] * cx - v[2] * sx, v[1] * sx + v[2] * cx);
    let (sy, cy) = (-ay).sin_cos();
    [v[0] * cy + z * sy, y, -v[0] * sy + z * cy]
}

const CAM_Z: f32 = -2.3;
const FOCAL: f32 = 1.9;

/// Cámara y luz ya llevadas al espacio del objeto (una vez por fotograma).
pub struct View {
    pub o: V3,
    pub light: V3,
    bx: V3,
    by: V3,
    bz: V3,
    aspect: f32,
    w: f32,
    h: f32,
}

impl View {
    /// `ay`/`ax` = guiño y cabeceo del objeto; `lift` = altura (vaivén).
    pub fn new(p: &P, ay: f32, ax: f32, lift: f32) -> View {
        let r = |v: V3| unrot_yx(v, ay, ax);
        View {
            o: r([0.0, -lift, CAM_Z]),
            light: norm(r([-0.45, 0.65, -0.75])),
            bx: r([1.0, 0.0, 0.0]),
            by: r([0.0, 1.0, 0.0]),
            bz: r([0.0, 0.0, 1.0]),
            aspect: p.w / p.h,
            w: p.w,
            h: p.h,
        }
    }

    /// Dirección del rayo del píxel (coordenadas con subpíxel).
    pub fn ray(&self, x: f32, y: f32) -> V3 {
        let u = (x / self.w * 2.0 - 1.0) * self.aspect;
        let v = 1.0 - y / self.h * 2.0;
        let k = |i: usize| self.bx[i] * u + self.by[i] * v + self.bz[i] * FOCAL;
        norm([k(0), k(1), k(2)])
    }

    /// Entrada en la esfera envolvente de radio `r`; `None` si no la toca.
    pub fn enter(&self, d: V3, r: f32) -> Option<f32> {
        let b = dot(self.o, d);
        let disc = b * b - (dot(self.o, self.o) - r * r);
        (disc > 0.0).then(|| (-b - disc.sqrt()).max(0.0))
    }

    /// Luz difusa + brillo especular + contraluz en el borde.
    pub fn shade(&self, c: [f32; 4], n: V3, d: V3) -> [f32; 4] {
        let dif = dot(n, self.light).max(0.0);
        let hv = norm([self.light[0] - d[0], self.light[1] - d[1], self.light[2] - d[2]]);
        let spec = dot(n, hv).max(0.0).powi(36) * 70.0;
        let rim = (1.0 + dot(n, d)).clamp(0.0, 1.0).powi(3) * 26.0;
        let k = 0.48 + 0.62 * dif;
        [c[0] * k + spec + rim, c[1] * k + spec + rim, c[2] * k + spec + rim, c[3]]
    }
}

/// Giro continuo con un cabeceo suave: (guiño, cabeceo, altura).
pub fn spin(p: &P) -> (f32, f32, f32) {
    (
        p.a * PI * 0.9 + 0.5 + p.t * 0.95,
        -(0.45 * p.a + (p.d - 8.0) * 0.03) + (p.t * 0.9).sin() * 0.16,
        (p.t * 1.5).sin() * 0.045,
    )
}

/// Color del píxel y un identificador de lo que se ve (0 = fondo).
pub type Hit = ([f32; 4], u8);
const CLEAR: [f32; 4] = [0.0; 4];
pub const SKY: Hit = (CLEAR, 0);

/// Pinta con `shade(x, y)`. Donde el identificador cambia entre vecinos hay un
/// borde (silueta o arista): solo ahí se toman 4 muestras.
pub fn render<F: Fn(f32, f32) -> Hit + Sync>(w: usize, h: usize, shade: F) -> Vec<u8> {
    let first: Vec<Hit> = (0..w * h).into_par_iter().with_min_len(w).map(|i| shade((i % w) as f32 + 0.5, (i / w) as f32 + 0.5)).collect();
    gen(w, h, |x, y| {
        let i = y * w + x;
        let (c, id) = first[i];
        let edge = (x > 0 && first[i - 1].1 != id)
            || (x + 1 < w && first[i + 1].1 != id)
            || (y > 0 && first[i - w].1 != id)
            || (y + 1 < h && first[i + w].1 != id);
        if !edge {
            return c;
        }
        let mut acc = [0.0f32; 4];
        for (ox, oy) in [(0.125, 0.375), (0.625, 0.125), (0.875, 0.625), (0.375, 0.875)] {
            let s = shade(x as f32 + ox, y as f32 + oy).0;
            for k in 0..3 {
                acc[k] += s[k].clamp(0.0, 255.0) * s[3];
            }
            acc[3] += s[3];
        }
        if acc[3] < 1.0 {
            return CLEAR;
        }
        [acc[0] / acc[3], acc[1] / acc[3], acc[2] / acc[3], acc[3] / 4.0]
    })
}

/// Repite en espejo en 0..1 (sin costura en las texturas que se repiten).
pub fn mir(v: f32) -> f32 {
    let m = v.rem_euclid(2.0);
    if m > 1.0 {
        2.0 - m
    } else {
        m
    }
}

/// Semiejes de los poliedros con forma de ladrillo.
fn brick_of(op: Op) -> Option<V3> {
    match op {
        Op::Cube | Op::CubeTurn => Some([0.6, 0.6, 0.6]),
        Op::Box => Some([0.9, 0.52, 0.36]),
        _ => None,
    }
}

/// Planos (normal unitaria, distancia) de un poliedro convexo.
fn planes(op: Op) -> Vec<(V3, f32)> {
    if let Some(e) = brick_of(op) {
        let mut v = vec![];
        for i in 0..3 {
            for s in [1.0f32, -1.0] {
                let mut n = [0.0; 3];
                n[i] = s;
                v.push((n, e[i]));
            }
        }
        return v;
    }
    let ax = |n: V3, d: f32| (norm(n), d);
    match op {
        Op::Octahedron => {
            let mut v = vec![];
            for sx in [-1., 1.] {
                for sy in [-1., 1.] {
                    for sz in [-1., 1.] {
                        v.push(ax([sx, sy, sz], 0.55));
                    }
                }
            }
            v
        }
        Op::Pyramid => {
            let s = 0.894;
            vec![ax([0., -1., 0.], 0.5), ax([s, 0.447, 0.], 0.35), ax([-s, 0.447, 0.], 0.35), ax([0., 0.447, s], 0.35), ax([0., 0.447, -s], 0.35)]
        }
        Op::HexPrism => {
            let mut v = vec![ax([0., 0., 1.], 0.45), ax([0., 0., -1.], 0.45)];
            for i in 0..6 {
                let a = i as f32 * PI / 3.0;
                v.push(ax([a.cos(), a.sin(), 0.], 0.62));
            }
            v
        }
        _ => vec![],
    }
}

/// Cara lista para texturizar: normal, distancia, ejes de la textura y medida.
struct Face {
    n: V3,
    d: f32,
    tx: V3,
    ty: V3,
    sx: f32,
    sy: f32,
}

fn faces(op: Op) -> Vec<Face> {
    let ext = brick_of(op);
    planes(op)
        .into_iter()
        .map(|(n, d)| {
            let up = if n[1].abs() > 0.9 { [0.0, 0.0, 1.0] } else { [0.0, 1.0, 0.0] };
            // Mirando la cara desde fuera, la textura se lee de izquierda a derecha.
            let tx = norm(cross(n, up));
            let ty = cross(tx, n);
            let span = |v: V3| match ext {
                Some(e) => 2.0 * (v[0].abs() * e[0] + v[1].abs() * e[1] + v[2].abs() * e[2]),
                None => 1.3,
            };
            Face { n, d, tx, ty, sx: span(tx), sy: span(ty) }
        })
        .collect()
}

pub fn run(op: Op, img: &Img, p: &P) -> Vec<u8> {
    let (w, h) = (img.w, img.h);
    let tex = |u: f32, v: f32| img.bil(u * (p.w - 1.0), v * (p.h - 1.0));
    let (ay, ax, lift) = spin(p);
    match op {
        Op::Ellipsoid => {
            let view = View::new(p, ay, ax, lift);
            let r = [0.78 * (p.w / p.h).clamp(0.7, 1.4), 0.78, 0.78];
            let oo = [view.o[0] / r[0], view.o[1] / r[1], view.o[2] / r[2]];
            let c2 = dot(oo, oo) - 1.0;
            render(w, h, |x, y| {
                let d = view.ray(x, y);
                let dd = [d[0] / r[0], d[1] / r[1], d[2] / r[2]];
                let (a2, b2) = (dot(dd, dd), dot(oo, dd));
                let disc = b2 * b2 - a2 * c2;
                if disc < 0.0 {
                    return SKY;
                }
                let q = along(oo, dd, (-b2 - disc.sqrt()) / a2);
                let lon = q[0].atan2(-q[2]) / PI;
                let lat = q[1].clamp(-1.0, 1.0).asin() / PI;
                let n = norm([q[0] / r[0], q[1] / r[1], q[2] / r[2]]);
                (view.shade(tex(mir(lon + 0.5), 0.5 - lat), n, d), 1)
            })
        }
        Op::Torus => {
            let view = View::new(p, ay, ax - 0.5, lift);
            let (big, small) = (0.66f32, 0.28f32);
            render(w, h, |x, y| {
                let d = view.ray(x, y);
                let Some(mut t) = view.enter(d, big + small + 0.01) else { return SKY };
                let end = t + 2.0 * (big + small);
                for _ in 0..56 {
                    let q = along(view.o, d, t);
                    let len = q[0].hypot(q[2]).max(1e-5);
                    let ring = len - big;
                    let dist = ring.hypot(q[1]) - small;
                    if dist < 0.0025 {
                        let u = mir(q[2].atan2(q[0]) / TAU * 4.0);
                        let v = mir(q[1].atan2(ring) / PI);
                        let n = norm([q[0] * ring / len, q[1], q[2] * ring / len]);
                        return (view.shade(tex(u, v), n, d), 1);
                    }
                    t += dist;
                    if t > end {
                        break;
                    }
                }
                SKY
            })
        }
        Op::Cylinder => {
            let view = View::new(p, ay, ax, lift);
            let (r, hh) = (0.56f32, 0.72f32);
            let o = view.o;
            let c2 = o[0] * o[0] + o[2] * o[2] - r * r;
            render(w, h, |x, y| {
                let d = view.ray(x, y);
                let a2 = (d[0] * d[0] + d[2] * d[2]).max(1e-9);
                let b2 = o[0] * d[0] + o[2] * d[2];
                let disc = b2 * b2 - a2 * c2;
                if disc <= 0.0 {
                    return SKY;
                }
                let q = along(o, d, (-b2 - disc.sqrt()) / a2);
                if q[1].abs() <= hh {
                    let u = mir(q[2].atan2(q[0]) / PI);
                    return (view.shade(tex(u, 0.5 - q[1] / (2.0 * hh)), [q[0] / r, 0.0, q[2] / r], d), 1);
                }
                // Tapas.
                let s = -d[1].signum();
                let q = along(o, d, (s * hh - o[1]) / d[1]);
                if q[0] * q[0] + q[2] * q[2] <= r * r {
                    return (view.shade(tex(0.5 + q[0] / (2.0 * r), 0.5 - q[2] / (2.0 * r)), [0.0, s, 0.0], d), 2);
                }
                SKY
            })
        }
        Op::Card | Op::CardSpin => {
            // Lámina con el fotograma: se mece o da vueltas enseñando el dorso.
            let (ry, rx) = if op == Op::Card {
                ((p.t * 1.1 + 0.9).sin() * p.a * 1.15, (p.t * 0.8 + 0.5).cos() * p.a * 0.5)
            } else {
                (p.t * 1.9 + 0.7, (p.t * 0.7).sin() * 0.25 * p.a)
            };
            let view = View::new(p, ry, rx, lift);
            let (hx, hy) = (p.w / p.h * 0.95, 0.95);
            render(w, h, |x, y| {
                let d = view.ray(x, y);
                if d[2].abs() < 1e-5 {
                    return SKY;
                }
                let t = -view.o[2] / d[2];
                let q = along(view.o, d, t);
                if t <= 0.0 || q[0].abs() > hx || q[1].abs() > hy {
                    return SKY;
                }
                let n = [0.0, 0.0, -d[2].signum()];
                // El dorso no sale en espejo: también se puede leer.
                let u = q[0] * d[2].signum();
                (view.shade(tex(u / (2.0 * hx) + 0.5, 0.5 - q[1] / (2.0 * hy)), n, d), 1)
            })
        }
        Op::Carousel => {
            // Copias del fotograma en corro, girando.
            let n = (p.d * 0.5 + 2.0).round().clamp(3.0, 10.0);
            let hx = 0.95f32;
            let hy = hx * p.h / p.w;
            let rad = hx * 1.1 / (PI / n).tan();
            let mut view = View::new(p, p.t * 0.7 + 0.3, -(0.08 + 0.24 * p.a), 0.0);
            // Se aleja lo justo para que el corro entero quede delante.
            view.o = along(view.o, view.bz, -rad);
            let cards: Vec<(V3, V3)> = (0..n as usize)
                .map(|i| {
                    let (s, c) = (i as f32 / n * TAU).sin_cos();
                    ([s, 0.0, -c], [c, 0.0, s])
                })
                .collect();
            render(w, h, |x, y| {
                let d = view.ray(x, y);
                let mut best = (f32::MAX, SKY);
                for (i, (nv, tx)) in cards.iter().enumerate() {
                    let den = dot(*nv, d);
                    if den.abs() < 1e-5 {
                        continue;
                    }
                    let t = (rad - dot(*nv, view.o)) / den;
                    if t <= 0.0 || t >= best.0 {
                        continue;
                    }
                    let q = along(view.o, d, t);
                    let u = dot(q, *tx);
                    if u.abs() > hx || q[1].abs() > hy {
                        continue;
                    }
                    // Las del fondo, más oscuras: da profundidad.
                    let front = den < 0.0;
                    let (nn, k, su) = if front { (*nv, 1.0, u) } else { ([-nv[0], 0.0, -nv[2]], 0.5, -u) };
                    let c = view.shade(tex(0.5 + su / (2.0 * hx), 0.5 - q[1] / (2.0 * hy)), nn, d);
                    best = (t, ([c[0] * k, c[1] * k, c[2] * k, c[3]], i as u8 + 1));
                }
                best.1
            })
        }
        Op::Room => {
            // Dentro de una sala cuyas paredes son el propio vídeo.
            let mut view = View::new(p, p.t * 0.45 + p.a * 0.9, (p.t * 0.6).sin() * 0.22 * p.a, 0.0);
            view.o = [0.0; 3];
            let e = [1.0f32, 0.72, 1.0];
            render(w, h, |x, y| {
                let d = view.ray(x, y);
                let (mut t, mut axis) = (f32::MAX, 0usize);
                for i in 0..3 {
                    let k = e[i] / d[i].abs().max(1e-6);
                    if k < t {
                        (t, axis) = (k, i);
                    }
                }
                let q = along([0.0; 3], d, t);
                let (u, v) = match axis {
                    0 => (-q[2] * d[0].signum() / e[2], q[1] / e[1]),
                    1 => (q[0] / e[0], -q[2] * d[1].signum() / e[2]),
                    _ => (q[0] * d[2].signum() / e[0], q[1] / e[1]),
                };
                let c = tex(0.5 + u * 0.5, 0.5 - v * 0.5);
                // Oclusión en las esquinas.
                let k = (1.0 - 0.45 * u.abs().powi(6)) * (1.0 - 0.45 * v.abs().powi(6)) * if axis == 1 { 0.75 } else { 1.0 };
                ([c[0] * k, c[1] * k, c[2] * k, c[3]], axis as u8 * 2 + 1 + (d[axis] > 0.0) as u8)
            })
        }
        Op::Flag => {
            // Tela ondeando: la pendiente de la onda da la luz.
            let f = (p.d / 8.0).max(0.2) * TAU * 1.2;
            let amp = p.a * p.h * 0.11;
            let zoom = 1.0 + p.a * 0.16;
            render(w, h, |x, y| {
                let (cx, cy) = ((x - p.cx) * zoom + p.cx, (y - p.cy) * zoom + p.cy);
                let u = cx / p.w;
                let hold = 0.35 + 0.65 * u.clamp(0.0, 1.0);
                let (s, c) = (u * f + cy / p.h * 1.3 - p.t * 4.2).sin_cos();
                let (sx, sy) = (cx + c * amp * 0.35 * hold, cy + s * amp * hold);
                if sx < 0.0 || sy < 0.0 || sx > p.w || sy > p.h {
                    return SKY;
                }
                let q = img.bil(sx, sy);
                let k = 1.0 + c * 0.42 * p.a * hold;
                let g = c.max(0.0).powi(8) * 40.0 * p.a;
                ([q[0] * k + g, q[1] * k + g, q[2] * k + g, q[3]], 1)
            })
        }
        Op::Slats => {
            // Persiana de láminas verticales que se voltean en cascada.
            let n = (p.d + 2.0).round().max(3.0);
            let cw = p.w / n;
            render(w, h, |x, y| {
                let i = (x / cw).floor();
                let lx = x - (i + 0.5) * cw;
                let u = (p.t * 0.55 - i / n * 0.5 + 0.12).rem_euclid(1.0);
                // Media vuelta con aceleración y descanso.
                let e = (u / 0.6).min(1.0);
                let (s, c) = (e * e * (3.0 - 2.0 * e) * PI).sin_cos();
                let ux = lx / c.abs().max(0.02) * (1.0 + s * lx / cw * 0.5);
                let yy = (y - p.cy) * (1.0 + s * lx / cw * 0.6 * p.a) + p.cy;
                if ux.abs() > cw * 0.5 || yy < 0.0 || yy > p.h {
                    return SKY;
                }
                let q = img.bil((i + 0.5) * cw + ux, yy);
                let k = 1.0 - 0.6 * p.a * s * (1.0 - 0.4 * c);
                ([q[0] * k, q[1] * k, q[2] * k, q[3]], (i as i32 % 2) as u8 + 1)
            })
        }
        _ => {
            let fs = faces(op);
            if fs.is_empty() {
                return img.d.to_vec();
            }
            let (ay, ax) = if op == Op::CubeTurn {
                // De cara en cara: un cuarto de vuelta por segundo y descanso.
                let k = p.t.floor();
                let u = ((p.t - k + 0.15) / 0.7).min(1.0);
                ((k + 1.0 - (1.0 - u).powi(3)) * PI * 0.5, -0.35 * p.a)
            } else {
                (ay, ax)
            };
            let view = View::new(p, ay, ax, lift);
            let num: Vec<f32> = fs.iter().map(|f| f.d - dot(f.n, view.o)).collect();
            render(w, h, |x, y| {
                let d = view.ray(x, y);
                if view.enter(d, 1.3).is_none() {
                    return SKY;
                }
                let (mut t0, mut t1) = (0.0f32, 1e9f32);
                let mut face = usize::MAX;
                for (i, f) in fs.iter().enumerate() {
                    let den = dot(f.n, d);
                    if den.abs() < 1e-6 {
                        if num[i] < 0.0 {
                            return SKY;
                        }
                        continue;
                    }
                    let t = num[i] / den;
                    if den < 0.0 {
                        if t > t0 {
                            t0 = t;
                            face = i;
                        }
                    } else if t < t1 {
                        t1 = t;
                    }
                    if t0 > t1 {
                        return SKY;
                    }
                }
                let Some(f) = fs.get(face) else { return SKY };
                let q = along(view.o, d, t0);
                let c = tex(mir(dot(q, f.tx) / f.sx + 0.5), mir(0.5 - dot(q, f.ty) / f.sy));
                (view.shade(c, f.n, d), face as u8 + 1)
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OPS: &[Op] = &[
        Op::Cube, Op::Box, Op::CubeTurn, Op::Cylinder, Op::Ellipsoid, Op::Torus, Op::Pyramid, Op::Octahedron,
        Op::HexPrism, Op::HollowBox, Op::StarPrism, Op::StarPoly, Op::Heart, Op::Cross3, Op::Ring, Op::RasterExtrude,
        Op::Scatter3, Op::Fracture, Op::FlipLayer, Op::Spherize, Op::Card, Op::CardSpin, Op::Carousel, Op::Room,
        Op::Flag, Op::Slats,
    ];

    #[test]
    fn la_rotacion_se_deshace() {
        let v = [0.3, -0.7, 0.5];
        let r = unrot_yx(rot_yx(v, 1.1, 0.6), 1.1, 0.6);
        assert!((0..3).all(|i| (r[i] - v[i]).abs() < 1e-5), "{r:?}");
    }

    /// Todo lo 3D se mueve. Con `HOJA3D=ruta.png` guarda además una lámina de
    /// contactos y escribe el tiempo por fotograma a 1280×720.
    #[test]
    fn lo_3d_se_mueve() {
        let out = std::env::var("HOJA3D").ok();
        let (w, h) = (240usize, 136usize);
        let src = crate::inspector_clip::sample_scene(w, h);
        let hd = crate::inspector_clip::sample_scene(1280, 720);
        let sw = w * 8;
        let mut sheet = vec![24u8; sw * OPS.len().div_ceil(2) * h * 4];
        for (i, op) in OPS.iter().enumerate() {
            assert!(animated(*op), "{op:?} no está marcado como animado");
            let mut prev = vec![];
            for k in 0..4usize {
                let o = run_t(*op, &src, w, h, 0.5, 8.0, 0.1 + k as f32 * 0.55, 3.0);
                assert!(o != prev, "{op:?} no se mueve");
                let (ox, oy) = ((i % 2 * 4 + k) * w, i / 2 * h);
                for (j, c) in o.chunks_exact(4).enumerate() {
                    let a = c[3] as u32;
                    let at = ((oy + j / w) * sw + ox + j % w) * 4;
                    for n in 0..3 {
                        sheet[at + n] = ((c[n] as u32 * a + 26 * (255 - a)) / 255) as u8;
                    }
                    sheet[at + 3] = 255;
                }
                prev = o;
            }
            if out.is_some() {
                let t = std::time::Instant::now();
                run_t(*op, &hd, 1280, 720, 0.5, 8.0, 0.4, 3.0);
                println!("{op:?} {:.1} ms", t.elapsed().as_secs_f64() * 1000.0);
            }
        }
        if let Some(f) = out {
            let size = resvg::tiny_skia::IntSize::from_wh(sw as u32, (sheet.len() / 4 / sw) as u32).unwrap();
            resvg::tiny_skia::Pixmap::from_vec(sheet, size).unwrap().save_png(f).unwrap();
        }
    }
}
