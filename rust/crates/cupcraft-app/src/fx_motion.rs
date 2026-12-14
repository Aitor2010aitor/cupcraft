//! Vibración y movimiento de cámara: cada efecto se reduce a una pose por
//! fotograma (desplazamiento, giro, escala, aberración de canales, arrastre y
//! ganancia) que se aplica de una pasada. Los bordes se rellenan en espejo, así
//! la sacudida nunca enseña huecos negros.

use crate::fx_engine::*;
use std::f32::consts::TAU;

struct Pose {
    dx: f32,
    dy: f32,
    rot: f32,
    kx: f32,
    ky: f32,
    /// Separación de los canales rojo/azul (px).
    chroma: (f32, f32),
    /// Arrastre lineal (px) y de zoom (fracción del radio).
    blur: (f32, f32),
    zoom_blur: f32,
    gain: f32,
    /// Mezcla de una segunda imagen desplazada (visión doble).
    ghost: f32,
    ghost_off: (f32, f32),
}

const REST: Pose = Pose {
    dx: 0.0,
    dy: 0.0,
    rot: 0.0,
    kx: 1.0,
    ky: 1.0,
    chroma: (0.0, 0.0),
    blur: (0.0, 0.0),
    zoom_blur: 0.0,
    gain: 1.0,
    ghost: 0.0,
    ghost_off: (0.0, 0.0),
};

/// Ruido de valor suave en el tiempo, -1..1.
fn vn(seed: i32, t: f32) -> f32 {
    let i = t.floor();
    let f = t - i;
    let s = f * f * (3.0 - 2.0 * f);
    let (a, b) = (h2(i as i32, seed), h2(i as i32 + 1, seed));
    (a + (b - a) * s) * 2.0 - 1.0
}

/// Golpe que cae exponencialmente cada `every` segundos.
fn hit(t: f32, every: f32, fall: f32) -> f32 {
    (-(t.rem_euclid(every)) * fall).exp()
}

fn mirror(v: f32, n: f32) -> f32 {
    let m = v.rem_euclid((2.0 * n).max(1.0));
    if m > n {
        2.0 * n - m
    } else {
        m
    }
}

pub fn handles(op: Op) -> bool {
    matches!(
        op,
        Op::Quake | Op::RgbShake | Op::Heartbeat | Op::Bounce | Op::HandHeld | Op::ZoomShake | Op::Buzz
            | Op::StrobeShake | Op::Wobble | Op::WaveShake | Op::Whip | Op::Dizzy | Op::PunchIn | Op::Pendulum
    )
}

fn pose(op: Op, p: &P) -> Pose {
    let (a, t, m) = (p.a, p.t, p.m);
    // `detalle` = rapidez (8 = normal).
    let f = (p.d / 8.0).clamp(0.12, 2.5);
    let mut o = REST;
    match op {
        Op::Quake => {
            let e = hit(t, 1.1 / f, 3.2);
            let n = t * 22.0;
            o.dx = vn(1, n) * a * m * 0.13 * e;
            o.dy = vn(2, n) * a * m * 0.13 * e;
            o.rot = vn(3, n) * a * 0.09 * e;
            o.kx = 1.0 + a * 0.16 * e;
            o.ky = o.kx;
            o.chroma = (a * m * 0.02 * e * vn(4, n), a * m * 0.012 * e);
            o.blur = (o.dx * 0.35, o.dy * 0.35);
        }
        Op::RgbShake => {
            let n = t * 16.0 * f;
            o.chroma = (vn(5, n) * a * m * 0.07 + a * m * 0.012, vn(6, n) * a * m * 0.04);
            o.dx = vn(7, n) * a * m * 0.02;
        }
        Op::Heartbeat => {
            // Dos latidos seguidos y una pausa.
            let u = (t * f).rem_euclid(1.1);
            let beat = |c: f32, w: f32| (-((u - c) / w).powi(2)).exp();
            let k = beat(0.08, 0.07) + 0.65 * beat(0.34, 0.08);
            o.kx = 1.0 + a * 0.34 * k;
            o.ky = o.kx;
            o.gain = 1.0 + a * 0.18 * k;
            o.zoom_blur = a * 0.05 * k;
        }
        Op::Bounce => {
            let u = (t * f * 1.4 + 0.22).rem_euclid(1.0);
            let y = 4.0 * u * (1.0 - u);
            let sq = (1.0 - y).powi(6);
            o.dy = -a * m * 0.2 * y;
            o.kx = 1.0 + a * 0.18 * sq;
            o.ky = 1.0 - a * 0.16 * sq;
        }
        Op::HandHeld => {
            let n = t * 1.6 * f + 0.4;
            o.dx = (vn(11, n) + 0.35 * vn(12, n * 2.7)) * a * m * 0.06;
            o.dy = (vn(13, n) + 0.35 * vn(14, n * 2.7)) * a * m * 0.05;
            o.rot = vn(15, n * 0.8) * a * 0.04;
            o.kx = 1.0 + a * 0.08;
            o.ky = o.kx;
        }
        Op::ZoomShake => {
            let n = t * 14.0 * f + 0.3;
            let z = vn(21, n).abs();
            o.kx = 1.0 + a * 0.3 * z;
            o.ky = o.kx;
            o.zoom_blur = a * 0.14 * z;
            o.rot = vn(22, n) * a * 0.03;
        }
        Op::Buzz => {
            // Vibración de móvil: ráfagas cortas muy rápidas.
            let on = if (t * f).rem_euclid(0.9) < 0.5 { 1.0 } else { 0.12 };
            let s = (t * TAU * 24.0 + 0.9).sin();
            o.dx = a * m * 0.035 * s * on;
            o.rot = a * 0.012 * s * on;
            o.ghost = 0.4 * on;
            o.ghost_off = (-2.0 * o.dx, 0.0);
        }
        Op::StrobeShake => {
            let k = (t * 12.0 * f).floor() as i32;
            let big = (k & 1) as f32;
            o.kx = 1.0 + a * 0.22 * (1.0 - big);
            o.ky = o.kx;
            o.dx = (h2(k, 31) - 0.5) * a * m * 0.16;
            o.dy = (h2(k, 32) - 0.5) * a * m * 0.12;
            o.gain = 1.0 + a * 0.8 * (1.0 - big);
        }
        Op::Wobble => {
            // Gelatina: giro y estiramiento amortiguados que se repiten.
            let u = (t * f).rem_euclid(1.6);
            let e = (-u * 2.4).exp();
            let s = (u * TAU * 2.6 + 0.9).sin() * e;
            o.rot = a * 0.3 * s;
            o.kx = 1.0 + a * 0.22 * s;
            o.ky = 1.0 - a * 0.18 * s;
        }
        Op::Whip => {
            // Barrido de cámara: la imagen entra girando a toda velocidad y frena.
            let u = ((t * f + 0.12).rem_euclid(1.5) / 0.45).min(1.0);
            let s = u * u * (3.0 - 2.0 * u);
            let vel = 6.0 * u * (1.0 - u);
            o.dx = 2.0 * p.w * (1.0 - s);
            o.blur = (vel * a * p.w * 0.16, 0.0);
        }
        Op::Dizzy => {
            let n = t * f;
            o.dx = (n * 1.3).sin() * a * m * 0.05;
            o.rot = (n * 0.9 + 0.6).sin() * a * 0.1;
            o.kx = 1.0 + a * 0.1 + a * 0.05 * (n * 1.7).sin();
            o.ky = o.kx;
            o.ghost = 0.45;
            o.ghost_off = ((n * 1.9 + 0.8).sin() * a * m * 0.14, (n * 1.1).cos() * a * m * 0.05);
        }
        Op::PunchIn => {
            // Zoom de golpe que se relaja: el clásico de los cortes rápidos.
            let e = hit(t, 1.2 / f, 5.0);
            o.kx = 1.0 + a * 0.6 * e;
            o.ky = o.kx;
            o.zoom_blur = a * 0.18 * e * e;
            o.chroma = (a * m * 0.015 * e, 0.0);
        }
        Op::Pendulum => {
            let s = (t * TAU * 0.5 * f + 0.8).sin();
            o.rot = a * 0.32 * s;
            o.dx = a * m * 0.12 * s;
            o.kx = 1.0 + a * 0.2;
            o.ky = o.kx;
        }
        _ => {}
    }
    o
}

pub fn run(op: Op, img: &Img, p: &P) -> Vec<u8> {
    let (w, h) = (img.w, img.h);
    let fetch = |x: f32, y: f32| img.bil(mirror(x, p.w - 1.0), mirror(y, p.h - 1.0));
    if op == Op::WaveShake {
        // Ondas que cruzan la imagen de arriba abajo, con los canales desfasados.
        let f = (p.d / 8.0).clamp(0.12, 2.5);
        let amp = p.a * p.m * 0.06;
        return gen(w, h, |x, y| {
            let (xf, yf) = (x as f32, y as f32);
            let v = yf / p.h;
            let s = (v * TAU * 2.0 - p.t * TAU * 1.5 * f).sin() + 0.4 * (v * TAU * 5.0 + p.t * TAU * 2.3 * f).sin();
            let c = |k: f32| fetch(xf + s * amp * k, yf + s * 0.5 * amp * k);
            let (r, g, b) = (c(1.25), c(1.0), c(0.75));
            [r[0], g[1], b[2], g[3]]
        });
    }
    let o = pose(op, p);
    let (sn, cs) = (-o.rot).sin_cos();
    let n = if o.blur.0.hypot(o.blur.1) > 0.8 || o.zoom_blur > 0.004 { 10 } else { 1 };
    let chroma = o.chroma.0.abs() + o.chroma.1.abs() > 0.3;
    gen(w, h, |x, y| {
        let mut acc = [0.0f32; 4];
        for i in 0..n {
            let u = if n == 1 { 0.0 } else { i as f32 / (n - 1) as f32 - 0.5 };
            let z = 1.0 - o.zoom_blur * (u + 0.5);
            let px = (x as f32 - p.cx) * z + o.blur.0 * u - o.dx;
            let py = (y as f32 - p.cy) * z + o.blur.1 * u - o.dy;
            let (qx, qy) = ((px * cs - py * sn) / o.kx + p.cx, (px * sn + py * cs) / o.ky + p.cy);
            let mut c = fetch(qx, qy);
            if chroma {
                c[0] = fetch(qx + o.chroma.0, qy + o.chroma.1)[0];
                c[2] = fetch(qx - o.chroma.0, qy - o.chroma.1)[2];
            }
            if o.ghost > 0.0 {
                c = mix4(c, fetch(qx + o.ghost_off.0, qy + o.ghost_off.1), o.ghost);
            }
            for k in 0..4 {
                acc[k] += c[k];
            }
        }
        let k = 1.0 / n as f32;
        [acc[0] * k * o.gain, acc[1] * k * o.gain, acc[2] * k * o.gain, acc[3] * k]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_vibracion_cambia_con_el_tiempo_y_no_deja_huecos() {
        let (w, h) = (64usize, 40usize);
        let src: Vec<u8> = (0..w * h).flat_map(|i| [(i % w * 4) as u8, (i / w * 6) as u8, ((i / 5) % 2 * 200) as u8, 255]).collect();
        let ops = [
            Op::Quake, Op::RgbShake, Op::Heartbeat, Op::Bounce, Op::HandHeld, Op::ZoomShake, Op::Buzz,
            Op::StrobeShake, Op::Wobble, Op::WaveShake, Op::Whip, Op::Dizzy, Op::PunchIn, Op::Pendulum,
        ];
        for op in ops {
            assert!(handles(op) && animated(op), "{op:?}");
            let a = run_t(op, &src, w, h, 0.7, 8.0, 0.05, 3.0);
            let b = run_t(op, &src, w, h, 0.7, 8.0, 0.31, 3.0);
            assert!(a != b, "{op:?} no se mueve");
            assert!(a.chunks_exact(4).chain(b.chunks_exact(4)).all(|c| c[3] >= 254), "{op:?} deja huecos");
        }
    }
}
