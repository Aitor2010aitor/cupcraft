//! Render sin ventana de la interfaz, solo para revisar el diseño.
//!
//! `UISHOT=guion.txt cargo test -- ui_shot` ejecuta un guion de órdenes contra
//! una `CupApp` con su propia carpeta de datos temporal y pinta por software
//! los triángulos de egui en un PNG. No abre ventanas ni toca los proyectos.

use crate::app::{CupApp, PanelTab};
use eframe::egui::{self, epaint::ImageData, Pos2, TextureId, Vec2};
use std::collections::HashMap;

#[derive(Default)]
struct Soft {
    tex: HashMap<TextureId, ([usize; 2], Vec<[f32; 4]>)>,
}

fn px_of(c: egui::Color32) -> [f32; 4] {
    let [r, g, b, a] = c.to_array();
    [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, a as f32 / 255.0]
}

impl Soft {
    fn apply(&mut self, d: &egui::TexturesDelta) {
        for (id, deltas) in &d.set {
            for delta in deltas {
                let ImageData::Color(img) = &delta.image;
                let data: Vec<[f32; 4]> = img.pixels.iter().map(|c| px_of(*c)).collect();
                match delta.pos {
                    None => {
                        self.tex.insert(*id, (img.size, data));
                    }
                    Some([x, y]) => {
                        if let Some((size, px)) = self.tex.get_mut(id) {
                            for row in 0..img.size[1] {
                                let to = (y + row) * size[0] + x;
                                let from = row * img.size[0];
                                px[to..to + img.size[0]].copy_from_slice(&data[from..from + img.size[0]]);
                            }
                        }
                    }
                }
            }
        }
    }

    fn sample(&self, t: &([usize; 2], Vec<[f32; 4]>), u: f32, v: f32) -> [f32; 4] {
        let ([w, h], px) = (t.0, &t.1);
        let (x, y) = (u * w as f32 - 0.5, v * h as f32 - 0.5);
        let (x0, y0) = (x.floor(), y.floor());
        let (fx, fy) = (x - x0, y - y0);
        let at = |i: f32, j: f32| px[(j.clamp(0.0, h as f32 - 1.0) as usize) * w + i.clamp(0.0, w as f32 - 1.0) as usize];
        let (a, b, c, d) = (at(x0, y0), at(x0 + 1.0, y0), at(x0, y0 + 1.0), at(x0 + 1.0, y0 + 1.0));
        std::array::from_fn(|k| (a[k] * (1.0 - fx) + b[k] * fx) * (1.0 - fy) + (c[k] * (1.0 - fx) + d[k] * fx) * fy)
    }

    fn draw(&self, prims: &[egui::ClippedPrimitive], w: usize, h: usize, ppp: f32) -> Vec<u8> {
        let mut out = vec![[0.0f32, 0.0, 0.0]; w * h];
        for p in prims {
            let egui::epaint::Primitive::Mesh(mesh) = &p.primitive else { continue };
            let Some(tex) = self.tex.get(&mesh.texture_id) else { continue };
            let clip = (
                (p.clip_rect.left() * ppp).round().max(0.0) as i64,
                (p.clip_rect.top() * ppp).round().max(0.0) as i64,
                ((p.clip_rect.right() * ppp).round() as i64).min(w as i64),
                ((p.clip_rect.bottom() * ppp).round() as i64).min(h as i64),
            );
            for t in mesh.indices.chunks_exact(3) {
                let v = [&mesh.vertices[t[0] as usize], &mesh.vertices[t[1] as usize], &mesh.vertices[t[2] as usize]];
                let q: [(f32, f32); 3] = std::array::from_fn(|i| (v[i].pos.x * ppp, v[i].pos.y * ppp));
                let area = (q[1].0 - q[0].0) * (q[2].1 - q[0].1) - (q[2].0 - q[0].0) * (q[1].1 - q[0].1);
                if area.abs() < 1e-9 {
                    continue;
                }
                let lo = |f: fn(&(f32, f32)) -> f32| q.iter().map(f).fold(f32::MAX, f32::min).floor() as i64;
                let hi = |f: fn(&(f32, f32)) -> f32| q.iter().map(f).fold(f32::MIN, f32::max).ceil() as i64;
                let (x0, x1) = (lo(|p| p.0).max(clip.0), hi(|p| p.0).min(clip.2));
                let (y0, y1) = (lo(|p| p.1).max(clip.1), hi(|p| p.1).min(clip.3));
                let col: [[f32; 4]; 3] = std::array::from_fn(|i| px_of(v[i].color));
                for y in y0..y1 {
                    for x in x0..x1 {
                        let (cx, cy) = (x as f32 + 0.5, y as f32 + 0.5);
                        let e = |a: usize, b: usize| ((q[b].0 - q[a].0) * (cy - q[a].1) - (q[b].1 - q[a].1) * (cx - q[a].0)) / area;
                        let b = [e(1, 2), e(2, 0), e(0, 1)];
                        if b.iter().any(|k| *k < 0.0) {
                            continue;
                        }
                        // Empate en aristas compartidas: solo cuenta el lado «superior izquierdo».
                        let edge = |i: usize, a: usize, c: usize| {
                            b[i] == 0.0 && {
                                let (dx, dy) = ((q[c].0 - q[a].0) * area.signum(), (q[c].1 - q[a].1) * area.signum());
                                !(dy < 0.0 || (dy == 0.0 && dx > 0.0))
                            }
                        };
                        if edge(0, 1, 2) || edge(1, 2, 0) || edge(2, 0, 1) {
                            continue;
                        }
                        let u = (0..3).map(|i| v[i].uv.x * b[i]).sum::<f32>();
                        let w_ = (0..3).map(|i| v[i].uv.y * b[i]).sum::<f32>();
                        let s = self.sample(tex, u, w_);
                        let c: [f32; 4] = std::array::from_fn(|k| s[k] * (0..3).map(|i| col[i][k] * b[i]).sum::<f32>());
                        let o = &mut out[y as usize * w + x as usize];
                        for k in 0..3 {
                            o[k] = c[k] + o[k] * (1.0 - c[3]);
                        }
                    }
                }
            }
        }
        out.iter().flat_map(|c| c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8)).collect()
    }
}

struct Rig {
    ctx: egui::Context,
    app: CupApp,
    soft: Soft,
    size: Vec2,
    ppp: f32,
    time: f64,
    out: Option<egui::FullOutput>,
}

impl Rig {
    fn frame(&mut self, events: Vec<egui::Event>) {
        let mut raw = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, self.size)),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        raw.viewports.entry(egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(self.ppp);
        self.time += 1.0 / 30.0;
        let mut frame = eframe::Frame::_new_kittest();
        let app = &mut self.app;
        let out = self.ctx.run_ui(raw, |ui| eframe::App::ui(app, ui, &mut frame));
        self.soft.apply(&out.textures_delta);
        self.out = Some(out);
    }

    fn settle(&mut self, n: usize) {
        for _ in 0..n {
            self.frame(vec![]);
            std::thread::sleep(std::time::Duration::from_millis(12));
        }
    }

    fn button(&mut self, pos: Pos2, pressed: bool, button: egui::PointerButton, modifiers: egui::Modifiers) {
        self.frame(vec![egui::Event::PointerMoved(pos), egui::Event::PointerButton { pos, button, pressed, modifiers }]);
    }

    fn shot(&mut self, path: &str) {
        let Some(out) = self.out.take() else { return };
        let prims = self.ctx.tessellate(out.shapes, out.pixels_per_point);
        let (w, h) = ((self.size.x * self.ppp) as usize, (self.size.y * self.ppp) as usize);
        let rgb = self.soft.draw(&prims, w, h, self.ppp);
        image::save_buffer(path, &rgb, w as u32, h as u32, image::ColorType::Rgb8).expect("png");
    }
}

#[test]
fn ui_shot() {
    let Ok(script) = std::env::var("UISHOT") else { return };
    let dir = std::path::PathBuf::from(std::env::var("UISHOT_DIR").expect("UISHOT_DIR"));
    std::fs::create_dir_all(&dir).expect("carpeta");
    // Carpeta de datos propia: los proyectos del usuario no se tocan.
    std::env::set_var("LOCALAPPDATA", &dir);
    assert!(crate::app::app_dir().starts_with(&dir));

    let ctx = egui::Context::default();
    let cc = eframe::CreationContext::_new_kittest(ctx.clone());
    let app = CupApp::new(&cc);
    let mut r = Rig { ctx, app, soft: Soft::default(), size: Vec2::new(1440.0, 860.0), ppp: 1.0, time: 0.0, out: None };
    let text = std::fs::read_to_string(&script).expect("guion");
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let a: Vec<&str> = line.split_whitespace().collect();
        let n = |i: usize| a.get(i).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0);
        let none = egui::Modifiers::NONE;
        let left = egui::PointerButton::Primary;
        match a[0] {
            "size" => r.size = Vec2::new(n(1), n(2)),
            "ppp" => r.ppp = n(1),
            "project" => {
                r.app.new_project_named("Prueba");
            }
            "import" => {
                r.app.import_paths(vec![a[1].into()], a.get(2) == Some(&"tl"));
                while r.app.pending_jobs > 0 {
                    r.settle(1);
                }
            }
            "tab" => r.app.panel_tab = *PanelTab::ALL.iter().find(|t| format!("{t:?}") == a[1]).expect("pestaña"),
            "seek" => r.app.playhead = n(1) as f64,
            "zoom" => r.app.zoom = n(1) as f64,
            "wait" => r.settle(n(1) as usize),
            "move" => r.frame(vec![egui::Event::PointerMoved(Pos2::new(n(1), n(2)))]),
            "click" | "rclick" => {
                let b = if a[0] == "click" { left } else { egui::PointerButton::Secondary };
                let p = Pos2::new(n(1), n(2));
                r.frame(vec![egui::Event::PointerMoved(p)]);
                r.button(p, true, b, none);
                r.button(p, false, b, none);
                r.settle(2);
            }
            "drag" | "hold" => {
                let (p, q) = (Pos2::new(n(1), n(2)), Pos2::new(n(3), n(4)));
                r.frame(vec![egui::Event::PointerMoved(p)]);
                r.button(p, true, left, none);
                for i in 1..=8 {
                    r.frame(vec![egui::Event::PointerMoved(p + (q - p) * (i as f32 / 8.0))]);
                }
                if a[0] == "drag" {
                    r.button(q, false, left, none);
                    r.settle(2);
                }
            }
            "scroll" => {
                r.frame(vec![egui::Event::PointerMoved(Pos2::new(n(1), n(2)))]);
                r.frame(vec![egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: Vec2::new(0.0, n(3)),
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Unknown,
                    modifiers: none,
                }]);
                r.settle(12);
            }
            "clips" => {
                let p = r.app.editor.project().expect("proyecto");
                for t in &p.tracks {
                    for c in &t.clips {
                        println!("{:?} {:.2}+{:.2} {}", t.kind, c.start, c.duration, c.name);
                    }
                }
                println!("--");
            }
            "shot" => r.shot(a[1]),
            other => panic!("orden desconocida: {other}"),
        }
    }
}
