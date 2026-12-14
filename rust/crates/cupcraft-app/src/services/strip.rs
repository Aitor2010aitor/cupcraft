//! Tira de fotogramas de los clips de la línea de tiempo: cada mosaico enseña
//! la imagen real de ese instante. Un hilo los va sacando con ffmpeg, primero
//! los últimos pedidos (lo que se está viendo), y aquí se guardan las texturas.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};

use eframe::egui;

/// Medio y milisegundo del fotograma.
type Key = (String, u64);

struct Job {
    key: Key,
    path: PathBuf,
    size: (u32, u32),
}

#[derive(Default)]
struct State {
    queue: Vec<Job>,
    done: Vec<(Key, (u32, u32), Option<Vec<u8>>)>,
    closed: bool,
}

pub struct Strips {
    shared: Arc<(Mutex<State>, Condvar)>,
    tex: HashMap<Key, (egui::TextureHandle, u64)>,
    /// Pedidos en marcha y los que no han dado imagen (no se repiten).
    asked: HashSet<Key>,
    tick: u64,
}

const MAX_TEX: usize = 600;
const MAX_QUEUE: usize = 96;

impl Strips {
    pub fn new(ctx: egui::Context) -> Self {
        let shared: Arc<(Mutex<State>, Condvar)> = Arc::default();
        let remote = shared.clone();
        std::thread::Builder::new()
            .name("tira-fotogramas".into())
            .spawn(move || {
                let (lock, cond) = &*remote;
                loop {
                    let job = {
                        let Ok(mut st) = lock.lock() else { return };
                        loop {
                            if st.closed {
                                return;
                            }
                            if let Some(job) = st.queue.pop() {
                                break job;
                            }
                            st = match cond.wait(st) {
                                Ok(s) => s,
                                Err(_) => return,
                            };
                        }
                    };
                    let (w, h) = job.size;
                    let image = super::video::FrameStream::open(&job.path, job.key.1 as f64 / 1000.0, w, h, 30.0).and_then(|mut s| s.read_frame());
                    let Ok(mut st) = lock.lock() else { return };
                    st.done.push((job.key, job.size, image));
                    drop(st);
                    ctx.request_repaint();
                }
            })
            .ok();
        Self { shared, tex: HashMap::new(), asked: HashSet::new(), tick: 0 }
    }

    /// Pasa a texturas lo que ha terminado el hilo. Una vez por fotograma.
    pub fn collect(&mut self, ctx: &egui::Context) {
        self.tick += 1;
        let done = self.shared.0.lock().map(|mut s| std::mem::take(&mut s.done)).unwrap_or_default();
        for (key, (w, h), image) in done {
            let Some(rgba) = image else { continue };
            let img = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
            let tex = ctx.load_texture(format!("tira:{}:{}", key.0, key.1), img, egui::TextureOptions::LINEAR);
            self.asked.remove(&key);
            self.tex.insert(key, (tex, self.tick));
        }
        if self.tex.len() > MAX_TEX {
            let mut ages: Vec<u64> = self.tex.values().map(|v| v.1).collect();
            ages.sort_unstable();
            let limit = ages[ages.len() - MAX_TEX * 3 / 4];
            self.tex.retain(|_, v| v.1 >= limit);
        }
    }

    /// Imagen del medio en `time`, con saltos de `step` segundos. Si todavía no
    /// está, la pide (`fetch`) y devuelve mientras la más parecida que haya.
    #[allow(clippy::too_many_arguments)]
    pub fn frame(&mut self, media: &str, path: &Path, time: f64, last: f64, step: f64, size: (u32, u32), fetch: bool) -> Option<egui::TextureId> {
        let at = |step: f64| -> Key { (media.to_string(), (((time / step).floor() * step).clamp(0.0, last.max(0.0)) * 1000.0).round() as u64) };
        let key = at(step);
        if let Some(t) = self.tex.get_mut(&key) {
            t.1 = self.tick;
            return Some(t.0.id());
        }
        if fetch && !self.asked.contains(&key) {
            if let Ok(mut st) = self.shared.0.lock() {
                st.queue.push(Job { key: key.clone(), path: path.to_path_buf(), size });
                self.asked.insert(key);
                if st.queue.len() > MAX_QUEUE {
                    let old = st.queue.remove(0);
                    self.asked.remove(&old.key);
                }
                self.shared.1.notify_one();
            }
        }
        for k in 1..6 {
            let near = at(step * f64::from(1u32 << k));
            if let Some(t) = self.tex.get_mut(&near) {
                t.1 = self.tick;
                return Some(t.0.id());
            }
        }
        None
    }
}

impl Drop for Strips {
    fn drop(&mut self) {
        if let Ok(mut st) = self.shared.0.lock() {
            st.closed = true;
            st.queue.clear();
        }
        self.shared.1.notify_all();
    }
}
