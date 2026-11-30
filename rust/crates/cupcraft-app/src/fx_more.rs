//! Efectos de tendencia (v0.4.12.11): visión nocturna, térmica, infrarrojo,
//! pop art, grado de cine, fuga de luz, bokeh, purpurina, CRT, boceto,
//! halación, lluvia, nieve, polvo de película, ojo de pez y soñador.
//!
//! Mismas reglas que el resto del motor: RGBA sin premultiplicar, `p.a` es la
//! cantidad (0..1), `p.d` el detalle y `p.t` el tiempo local del clip.

use crate::fx_engine::*;
use std::f32::consts::{PI, TAU};

pub fn handles(op: Op) -> bool {
    matches!(
        op,
        Op::NightVision | Op::Thermal | Op::Infrared | Op::PopArt | Op::CineGrade | Op::LightLeak
            | Op::Bokeh | Op::Sparkle | Op::Crt | Op::Sketch | Op::Halation | Op::Rain | Op::Snow
            | Op::FilmDust | Op::Fisheye | Op::Dreamy
    )
}

/// Efectos de este módulo que cambian con el tiempo.
pub fn animated(op: Op) -> bool {
    matches!(op, Op::NightVision | Op::LightLeak | Op::Sparkle | Op::Crt | Op::Rain | Op::Snow | Op::FilmDust)
}

#[inline]
fn lum(c: [f32; 4]) -> f32 {
    (0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2]) / 255.0
}

#[inline]
fn screen(a: f32, b: f32) -> f32 {
    255.0 - (255.0 - a) * (255.0 - b.clamp(0.0, 255.0)) / 255.0
}

#[inline]
fn screen3(c: [f32; 4], add: [f32; 3], k: f32) -> [f32; 4] {
    [screen(c[0], add[0] * k), screen(c[1], add[1] * k), screen(c[2], add[2] * k), c[3]]
}

#[inline]
fn mix_rgb(c: [f32; 4], o: [f32; 3], k: f32) -> [f32; 4] {
    [lerp(c[0], o[0], k), lerp(c[1], o[1], k), lerp(c[2], o[2], k), c[3]]
}

/// Paleta por tramos: `stops` de (posición 0..1, color 0..255).
fn ramp(stops: &[(f32, [f32; 3])], v: f32) -> [f32; 3] {
    let v = v.clamp(0.0, 1.0);
    for win in stops.windows(2) {
        let ((p0, c0), (p1, c1)) = (win[0], win[1]);
        if v <= p1 {
            let k = ((v - p0) / (p1 - p0).max(1e-5)).clamp(0.0, 1.0);
            return [lerp(c0[0], c1[0], k), lerp(c0[1], c1[1], k), lerp(c0[2], c1[2], k)];
        }
    }
    stops[stops.len() - 1].1
}

pub fn run(op: Op, img: &Img, p: &P) -> Vec<u8> {
    let (w, h) = (img.w, img.h);
    let a = p.a.clamp(0.0, 1.0);
    let t = p.t;
    let frame = (t * 24.0) as i32;
    match op {
        // ------------------------------------------------- visión nocturna
        Op::NightVision => gen(w, h, |x, y| {
            let c = img.at(x as i32, y as i32);
            let l = (lum(c) * 1.7 + 0.06).min(1.0);
            let noise = (h2(x as i32, y as i32 + frame * 7919) - 0.5) * 0.3;
            let scan = if y % 2 == 0 { 0.82 } else { 1.0 };
            let dist = ((x as f32 - p.cx).hypot(y as f32 - p.cy)) / p.rmax;
            let vig = 1.0 - smooth(0.45, 1.0, dist) * 0.85;
            let g = ((l + noise) * scan * vig).clamp(0.0, 1.0);
            mix_rgb(c, [g * 60.0, g * 255.0, g * 70.0], a)
        }),
        // ------------------------------------------------- cámara térmica
        Op::Thermal => {
            let pal = [
                (0.0, [0.0, 0.0, 20.0]),
                (0.2, [40.0, 0.0, 140.0]),
                (0.4, [190.0, 0.0, 150.0]),
                (0.6, [255.0, 60.0, 20.0]),
                (0.8, [255.0, 190.0, 0.0]),
                (1.0, [255.0, 255.0, 230.0]),
            ];
            gen(w, h, |x, y| {
                let c = img.at(x as i32, y as i32);
                mix_rgb(c, ramp(&pal, lum(c)), a)
            })
        }
        // ------------------------------------------------- infrarrojo
        Op::Infrared => gen(w, h, |x, y| {
            let c = img.at(x as i32, y as i32);
            let (r, g, b) = (c[0], c[1], c[2]);
            // El verde (vegetación) pasa a rosa/rojo; el azul se vuelve cian.
            let o = [(g * 1.15 + r * 0.25).min(255.0), (r * 0.45 + b * 0.35), (b * 0.75 + g * 0.35).min(255.0)];
            mix_rgb(c, o, a)
        }),
        // ------------------------------------------------- pop art
        Op::PopArt => {
            let pals: [[[f32; 3]; 4]; 3] = [
                [[20.0, 20.0, 90.0], [255.0, 40.0, 130.0], [255.0, 210.0, 0.0], [250.0, 250.0, 240.0]],
                [[10.0, 60.0, 70.0], [0.0, 200.0, 190.0], [255.0, 120.0, 40.0], [255.0, 245.0, 200.0]],
                [[60.0, 0.0, 90.0], [255.0, 0.0, 90.0], [0.0, 220.0, 255.0], [255.0, 255.0, 120.0]],
            ];
            let pal = pals[(p.d.max(1.0) as usize - 1) % 3];
            gen(w, h, |x, y| {
                let c = img.at(x as i32, y as i32);
                let i = ((lum(c) * 4.0) as usize).min(3);
                mix_rgb(c, pal[i], a)
            })
        }
        // ------------------------------------------------- grado de cine
        Op::CineGrade => {
            let bar = p.h * 0.12 * a;
            gen(w, h, |x, y| {
                let yf = y as f32 + 0.5;
                let c = img.at(x as i32, y as i32);
                if yf < bar || yf > p.h - bar {
                    return [0.0, 0.0, 0.0, c[3]];
                }
                let l = lum(c);
                // Sombras verde azuladas, luces anaranjadas, algo más de contraste.
                let tint = [lerp(0.0, 255.0, l), lerp(110.0, 165.0, l), lerp(130.0, 80.0, l)];
                let con = |v: f32| ((v / 255.0 - 0.5) * 1.15 + 0.5) * 255.0;
                let base = [con(c[0]), con(c[1]), con(c[2]), c[3]];
                mix_rgb(base, [(base[0] + tint[0]) * 0.5, (base[1] + tint[1]) * 0.5, (base[2] + tint[2]) * 0.5], a * 0.7)
            })
        }
        // ------------------------------------------------- fuga de luz
        Op::LightLeak => {
            let blobs = [
                ([255.0, 140.0, 40.0], 0.15 + 0.25 * (t * 0.6).sin(), 0.3, 0.55),
                ([255.0, 60.0, 100.0], 0.85 + 0.2 * (t * 0.45 + 1.0).cos(), 0.75, 0.5),
                ([255.0, 220.0, 130.0], 0.5 + 0.35 * (t * 0.3 + 2.0).sin(), 0.05, 0.4),
            ];
            gen(w, h, |x, y| {
                let mut c = img.at(x as i32, y as i32);
                for (col, bx, by, r) in blobs.iter() {
                    let d = ((x as f32 / p.w - bx) * p.w / p.m).hypot((y as f32 / p.h - by) * p.h / p.m);
                    let k = (1.0 - d / r).max(0.0);
                    if k > 0.0 {
                        c = screen3(c, *col, k * k * a);
                    }
                }
                c
            })
        }
        // ------------------------------------------------- bokeh
        Op::Bokeh => {
            let n = (p.d.clamp(1.0, 20.0) * 3.0) as i32 + 6;
            let circles: Vec<(f32, f32, f32, [f32; 4])> = (0..n)
                .map(|i| {
                    let cx = h2(i, 11) * p.w;
                    let cy = h2(i, 23) * p.h;
                    let r = (0.04 + h2(i, 37) * 0.08) * p.m;
                    let col = img.at(cx as i32, cy as i32);
                    (cx, cy, r, col)
                })
                .collect();
            gen(w, h, |x, y| {
                let mut c = img.at(x as i32, y as i32);
                for (cx, cy, r, col) in circles.iter() {
                    let d = (x as f32 - cx).hypot(y as f32 - cy);
                    if d < *r {
                        // Disco con borde algo más brillante, como un bokeh real.
                        let edge = smooth(0.7, 1.0, d / r) * 0.35 + 0.45;
                        let soft = 1.0 - smooth(0.85, 1.0, d / r);
                        let tint = [col[0] * 0.6 + 100.0, col[1] * 0.6 + 100.0, col[2] * 0.6 + 100.0];
                        c = screen3(c, tint, edge * soft * a);
                    }
                }
                c
            })
        }
        // ------------------------------------------------- purpurina
        Op::Sparkle => {
            let cs = (p.m / 12.0).max(4.0);
            gen(w, h, |x, y| {
                let mut c = img.at(x as i32, y as i32);
                let (gx, gy) = ((x as f32 / cs) as i32, (y as f32 / cs) as i32);
                let mut s = 0.0f32;
                for oy in -1..=1 {
                    for ox in -1..=1 {
                        let (cx, cy) = (gx + ox, gy + oy);
                        if h2(cx, cy * 7 + 3) > 0.55 {
                            continue;
                        }
                        let sx = (cx as f32 + 0.2 + h2(cx, cy) * 0.6) * cs;
                        let sy = (cy as f32 + 0.2 + h2(cy, cx + 5) * 0.6) * cs;
                        if lum(img.at(sx as i32, sy as i32)) < 0.3 {
                            continue;
                        }
                        let tw = ((t * 5.0 + h2(cx * 3, cy) * TAU).sin() * 0.5 + 0.5).powf(1.5);
                        let len = cs * (0.5 + h2(cx, cy * 3) * 0.6);
                        let (dx, dy) = ((x as f32 - sx).abs(), (y as f32 - sy).abs());
                        let arm = |u: f32, v: f32| (1.0 - u / len).max(0.0) * (-(v * v) / 1.2).exp();
                        let core = (-(dx * dx + dy * dy) / (cs * 0.04).max(1.5)).exp();
                        s += (arm(dx, dy) + arm(dy, dx) + core) * tw;
                    }
                }
                if s > 0.0 {
                    c = screen3(c, [255.0, 250.0, 225.0], s.min(1.0) * a);
                }
                c
            })
        }
        // ------------------------------------------------- monitor CRT
        Op::Crt => {
            let k = 0.22 * a;
            let roll = (t * 0.25).fract();
            gen(w, h, |x, y| {
                let nx = (x as f32 + 0.5 - p.cx) / p.cx;
                let ny = (y as f32 + 0.5 - p.cy) / p.cy;
                let r2 = nx * nx + ny * ny;
                let (sx, sy) = (nx * (1.0 + k * r2), ny * (1.0 + k * r2));
                if sx.abs() > 1.0 || sy.abs() > 1.0 {
                    return [0.0, 0.0, 0.0, 255.0];
                }
                let mut c = img.bil(sx * p.cx + p.cx - 0.5, sy * p.cy + p.cy - 0.5);
                // Máscara de fósforo RGB y líneas de barrido.
                let ch = x % 3;
                for i in 0..3 {
                    let m = if i == ch { 1.0 } else { 1.0 - 0.35 * a };
                    c[i] *= m;
                }
                let scan = if y % 3 == 0 { 1.0 - 0.35 * a } else { 1.0 };
                let band = (1.0 - ((y as f32 / p.h - roll).abs() / 0.05)).max(0.0) * 0.12 * a;
                let vig = 1.0 - smooth(0.5, 1.4, r2.sqrt()) * 0.6 * a;
                for i in 0..3 {
                    c[i] = (c[i] * scan * vig * (1.0 + 0.15 * a) + band * 255.0).min(255.0);
                }
                c
            })
        }
        // ------------------------------------------------- boceto a lápiz
        Op::Sketch => gen(w, h, |x, y| {
            let (xi, yi) = (x as i32, y as i32);
            let l = |dx: i32, dy: i32| img.luma(xi + dx, yi + dy);
            let gx = l(1, -1) + 2.0 * l(1, 0) + l(1, 1) - l(-1, -1) - 2.0 * l(-1, 0) - l(-1, 1);
            let gy = l(-1, 1) + 2.0 * l(0, 1) + l(1, 1) - l(-1, -1) - 2.0 * l(0, -1) - l(1, -1);
            let edge = (gx.hypot(gy) * 1.6).min(1.0);
            let shade = 1.0 - (1.0 - l(0, 0)) * 0.35;
            let hatch = if (x + y) % 4 == 0 && l(0, 0) < 0.4 { 0.85 } else { 1.0 };
            let v = ((1.0 - edge) * shade * hatch).clamp(0.0, 1.0);
            let c = img.at(xi, yi);
            mix_rgb(c, [v * 250.0, v * 246.0, v * 236.0], a)
        }),
        // ------------------------------------------------- halación de película
        Op::Halation => {
            let r = ((p.m * 0.035) as usize).max(2);
            let bl = blur(img.d, w, h, r);
            let b = Img { d: &bl, w, h };
            gen(w, h, |x, y| {
                let c = img.at(x as i32, y as i32);
                let bright = ((lum(b.at(x as i32, y as i32)) - 0.5) / 0.5).max(0.0);
                screen3(c, [255.0, 80.0, 40.0], bright * a * 1.2)
            })
        }
        // ------------------------------------------------- lluvia
        Op::Rain => {
            let cw = (p.m / 140.0).max(1.0);
            gen(w, h, |x, y| {
                let c = img.at(x as i32, y as i32);
                let mut out = [c[0] * (1.0 - 0.18 * a), c[1] * (1.0 - 0.15 * a), c[2] * (1.0 - 0.08 * a), c[3]];
                // Gotas inclinadas: columna desplazada según la altura.
                let xs = x as f32 + y as f32 * 0.18;
                let col = (xs / cw) as i32;
                if h2(col, 91) < 0.3 {
                    let sp = 0.8 + h2(col, 17) * 0.8;
                    let period = p.h * (0.5 + h2(col, 5) * 0.6);
                    let len = p.h * (0.06 + h2(col, 29) * 0.06);
                    let yy = (y as f32 - t * p.h * 1.6 * sp + h2(col, 3) * period).rem_euclid(period);
                    if yy < len {
                        let k = (yy / len) * 0.55 * a;
                        out = screen3(out, [200.0, 215.0, 235.0], k);
                    }
                }
                out
            })
        }
        // ------------------------------------------------- nieve
        Op::Snow => {
            let mut layers = Vec::new();
            for (i, cs) in [(0, p.m / 6.0), (1, p.m / 10.0), (2, p.m / 16.0)] {
                layers.push((i, cs.max(4.0), 0.25 + 0.2 * (2 - i) as f32));
            }
            gen(w, h, |x, y| {
                let mut c = img.at(x as i32, y as i32);
                for (i, cs, speed) in layers.iter() {
                    let fy = y as f32 - t * p.h * speed;
                    let (gx, gy) = ((x as f32 / cs).floor() as i32, (fy / cs).floor() as i32);
                    if h2(gx + i * 101, gy) > 0.6 {
                        continue;
                    }
                    let sway = (t * 1.3 + h2(gy, gx) * TAU).sin() * 0.15;
                    let fx = (gx as f32 + 0.3 + h2(gx, gy + 7) * 0.4 + sway) * cs;
                    let fyc = (gy as f32 + 0.3 + h2(gy, gx + 13) * 0.4) * cs;
                    let r = cs * (0.06 + h2(gx + 3, gy) * 0.08);
                    let d = (x as f32 - fx).hypot(fy - fyc);
                    if d < r {
                        c = screen3(c, [255.0, 255.0, 255.0], (1.0 - smooth(0.5, 1.0, d / r)) * a);
                    }
                }
                c
            })
        }
        // ------------------------------------------------- polvo de película
        Op::FilmDust => {
            let f = (t * 12.0) as i32;
            let flick = 1.0 + (h2(f, 77) - 0.5) * 0.12 * a;
            let lines: Vec<(f32, f32)> = (0..3).filter(|i| h2(f, *i + 40) < 0.6).map(|i| (h2(f, i) * p.w, 0.6 + h2(i, f) * 0.4)).collect();
            gen(w, h, |x, y| {
                let c = img.at(x as i32, y as i32);
                let l = lum(c);
                let sep = [l * 255.0 * 1.07, l * 255.0 * 0.95, l * 255.0 * 0.78];
                let mut o = mix_rgb(c, sep, a * 0.45);
                for i in 0..3 {
                    o[i] *= flick;
                }
                let mut dark = 0.0f32;
                for (lx, k) in lines.iter() {
                    let d = (x as f32 - lx - (y as f32 * 0.01).sin() * 2.0).abs();
                    if d < 1.0 {
                        dark = dark.max((1.0 - d) * k);
                    }
                }
                let (bx, by) = ((x / 2) as i32, (y / 2) as i32);
                if h2(bx + f * 131, by) > 0.996 {
                    dark = dark.max(0.9);
                }
                for i in 0..3 {
                    o[i] *= 1.0 - dark * a * 0.85;
                }
                o
            })
        }
        // ------------------------------------------------- ojo de pez
        Op::Fisheye => {
            let rad = p.rmax;
            let pow = 1.0 + a * 1.2;
            gen(w, h, |x, y| {
                let (dx, dy) = (x as f32 + 0.5 - p.cx, y as f32 + 0.5 - p.cy);
                let d = dx.hypot(dy);
                let r = d / rad;
                if r >= 1.0 || d < 1e-4 {
                    return img.at(x as i32, y as i32);
                }
                let s = r.powf(pow) / r;
                img.bil(p.cx + dx * s - 0.5, p.cy + dy * s - 0.5)
            })
        }
        // ------------------------------------------------- soñador
        Op::Dreamy => {
            let r = ((p.m * 0.025) as usize).max(2);
            let bl = blur(img.d, w, h, r);
            let b = Img { d: &bl, w, h };
            gen(w, h, |x, y| {
                let c = img.at(x as i32, y as i32);
                let s = b.at(x as i32, y as i32);
                let mut o = [screen(c[0], s[0] * 0.7), screen(c[1], s[1] * 0.7), screen(c[2], s[2] * 0.7), c[3]];
                // Negros levantados y un toque rosado.
                o = [o[0] * 0.9 + 30.0, o[1] * 0.88 + 22.0, o[2] * 0.9 + 32.0, o[3]];
                mix_rgb(c, [o[0], o[1], o[2]], a)
            })
        }
        _ => {
            let _ = PI;
            img.d.to_vec()
        }
    }
}
