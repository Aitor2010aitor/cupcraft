//! Operaciones sobre el proyecto: añadir, mover, recortar, dividir, borrar…
//!
//! Es el equivalente a las acciones de `src/store.js`, con la misma semántica
//! (incluido el encaje automático de clips con `resolve_start`).

use crate::model::{new_id, Adjust, Clip, ClipKind, Project, Track, TrackType};

/// Coloca un clip sin solaparse con los demás de su pista.
///
/// Reproduce el algoritmo de `resolveStart` de la app JS: traslada el inicio
/// al final (o al inicio) de cada clip con el que colisiona, hasta 6 pasadas.
pub fn resolve_start(track: &Track, clip_id: Option<&str>, desired: f64, duration: f64) -> f64 {
    let mut others: Vec<(f64, f64)> = track
        .clips
        .iter()
        .filter(|c| clip_id.map_or(true, |id| c.id != id))
        .map(|c| (c.start, c.duration))
        .collect();
    others.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));

    let mut start = desired.max(0.0);
    for _ in 0..6 {
        let mut moved = false;
        for &(other_start, other_duration) in &others {
            let other_end = other_start + other_duration;
            if start < other_end && start + duration > other_start {
                let prefer_after = desired + duration / 2.0 > other_start + other_duration / 2.0;
                start = if prefer_after { other_end } else { (other_start - duration).max(0.0) };
                moved = true;
            }
        }
        if !moved {
            break;
        }
    }
    start.max(0.0)
}

/// Crea un clip listo para insertar en el timeline (campos por defecto).
pub fn make_clip(kind: ClipKind, name: impl Into<String>, start: f64, duration: f64) -> Clip {
    Clip {
        id: new_id("clip"),
        media_id: None,
        kind,
        name: name.into(),
        start,
        duration,
        in_point: 0.0,
        speed: 1.0,
        volume: 1.0,
        opacity: 1.0,
        scale: 1.0,
        x: 0.0,
        y: 0.0,
        rotate: 0.0,
        filter: "none".into(),
        adjust: Adjust::default(),
        fade_in: 0.0,
        fade_out: 0.0,
        text: None,
        sticker: None,
        gl_filter: None,
        gl_filter_name: None,
        gl_filter_amount: None,
        lut: None,
        lut_name: None,
        lut_amount: None,
        extra: Default::default(),
    }
}

/// Un clip puede ir a cualquier pista: vídeo, audio, texto o superposición
/// (el tipo de pista solo organiza; qué se ve u oye lo decide el clip).
pub fn tracks_compatible(_a: TrackType, _b: TrackType) -> bool {
    true
}

/// Elemento de otra pista enganchado a un clip de la pista principal: cuando
/// el clip se mueve, el elemento va detrás conservando su distancia.
#[derive(Debug, Clone, PartialEq)]
pub struct Link {
    pub item: String,
    pub owner: String,
    pub offset: f64,
    /// Es un efecto de la fila «Efectos» (no un clip de pista).
    pub effect: bool,
}

/// Orden de la pista principal mientras se arrastra `dragged` hasta `desired`.
/// Un clip cambia de sitio con su vecino cuando el borde que avanza pasa el
/// centro de ese vecino; si llega de otra pista cuenta el centro del arrastrado.
pub fn magnet_order(track: &Track, dragged: &str, desired: f64, duration: f64) -> Vec<String> {
    let origin = track.clips.iter().find(|c| c.id == dragged).map(|c| c.start);
    let mut others: Vec<&Clip> = track.clips.iter().filter(|c| c.id != dragged).collect();
    others.sort_by(|a, b| a.start.total_cmp(&b.start));
    let at = others
        .iter()
        .take_while(|o| {
            let center = o.start + o.duration / 2.0;
            match origin {
                Some(s) if o.start < s => desired >= center,
                Some(_) => desired + duration > center,
                None => desired + duration / 2.0 > center,
            }
        })
        .count();
    let mut order: Vec<String> = others.iter().map(|c| c.id.clone()).collect();
    order.insert(at, dragged.to_string());
    order
}

impl Project {
    /// Pista principal: la de vídeo más baja que tenga clips. Las capas se
    /// insertan por encima de ella.
    pub fn main_track_id(&self) -> Option<String> {
        self.tracks.iter().rev().find(|t| t.kind == TrackType::Video && !t.clips.is_empty()).map(|t| t.id.clone())
    }

    /// Ids de los clips de una pista ordenados por inicio.
    pub fn track_order(&self, track_id: &str) -> Vec<String> {
        let mut v: Vec<(f64, &str)> = self.track(track_id).map(|t| t.clips.iter().map(|c| (c.start, c.id.as_str())).collect()).unwrap_or_default();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        v.into_iter().map(|(_, id)| id.to_string()).collect()
    }

    /// Qué textos, capas, efectos y audios separados van enganchados a cada clip
    /// de la pista principal (empiezan dentro de él). La música va por libre.
    pub fn capture_links(&self) -> Vec<Link> {
        let Some(main) = self.main_track_id().and_then(|id| self.track(&id)) else { return Vec::new() };
        let owner_at = |t: f64| main.clips.iter().find(|c| t >= c.start - 1e-6 && t < c.end() - 1e-6);
        let mut links = Vec::new();
        for track in self.tracks.iter().filter(|t| t.id != main.id && !t.locked) {
            for clip in &track.clips {
                let Some(owner) = owner_at(clip.start) else { continue };
                if clip.kind == ClipKind::Audio && (clip.media_id.is_none() || clip.media_id != owner.media_id) {
                    continue;
                }
                links.push(Link { item: clip.id.clone(), owner: owner.id.clone(), offset: clip.start - owner.start, effect: false });
            }
        }
        for fx in self.extra.get("effectClips").and_then(|v| v.as_array()).into_iter().flatten() {
            let (Some(id), Some(start)) = (fx.get("id").and_then(|v| v.as_str()), fx.get("start").and_then(|v| v.as_f64())) else { continue };
            if let Some(owner) = owner_at(start) {
                links.push(Link { item: id.into(), owner: owner.id.clone(), offset: start - owner.start, effect: true });
            }
        }
        links
    }

    /// Recoloca lo enganchado según dónde estén ahora sus clips. `except` no se
    /// toca (lo que el usuario está arrastrando).
    pub fn apply_links(&mut self, links: &[Link], except: Option<&str>) {
        let mut touched: Vec<String> = Vec::new();
        for link in links {
            if except == Some(link.item.as_str()) {
                continue;
            }
            let Some(start) = self.find_clip(&link.owner).map(|(_, c)| (c.start + link.offset).max(0.0)) else { continue };
            if link.effect {
                let list = self.extra.get_mut("effectClips").and_then(|v| v.as_array_mut());
                if let Some(fx) = list.and_then(|l| l.iter_mut().find(|f| f.get("id").and_then(|v| v.as_str()) == Some(link.item.as_str()))) {
                    fx["start"] = serde_json::json!(start);
                }
                continue;
            }
            let Some(track) = self.find_clip(&link.item).map(|(t, _)| t.id.clone()) else { continue };
            if self.place_clip(&link.item, start) && !touched.contains(&track) {
                touched.push(track);
            }
        }
        for id in touched {
            self.spread_track(&id);
        }
    }

    /// Cambia el inicio de un clip junto con sus fotogramas clave.
    fn place_clip(&mut self, clip_id: &str, start: f64) -> bool {
        let Some(clip) = self.find_clip_mut(clip_id) else { return false };
        let delta = start - clip.start;
        if delta.abs() < 1e-9 {
            return false;
        }
        crate::keyframes::shift_keyframes(clip, delta);
        clip.start = start;
        true
    }

    /// Quita los solapes de una pista empujando hacia la derecha.
    fn spread_track(&mut self, track_id: &str) {
        let mut end = 0.0f64;
        for id in self.track_order(track_id) {
            let Some((start, duration)) = self.find_clip(&id).map(|(_, c)| (c.start, c.duration)) else { continue };
            let next = if start < end - 1e-6 { end } else { start };
            self.place_clip(&id, next);
            end = next + duration;
        }
    }

    /// Pone los clips de la pista uno detrás de otro desde 0, en ese orden.
    pub fn pack_track(&mut self, track_id: &str, order: &[String]) {
        let mut at = 0.0;
        for id in order {
            let Some(duration) = self.find_clip(id).filter(|(t, _)| t.id == track_id).map(|(_, c)| c.duration) else { continue };
            self.place_clip(id, at);
            at += duration;
        }
    }

    /// Ejecuta `edit` y, si ha cambiado la pista principal, cierra sus huecos
    /// (`magnet`) y arrastra lo enganchado (`link`).
    pub fn ripple<R>(&mut self, magnet: bool, link: bool, edit: impl FnOnce(&mut Self) -> R) -> R {
        let layout = |p: &Self, id: &str| -> Vec<(String, f64, f64)> {
            p.track(id).map(|t| t.clips.iter().map(|c| (c.id.clone(), c.start, c.duration)).collect()).unwrap_or_default()
        };
        let main = self.main_track_id();
        let before = main.as_deref().map(|id| layout(self, id)).unwrap_or_default();
        let mut links = if link { self.capture_links() } else { Vec::new() };
        let out = edit(self);
        if let Some(main) = main.filter(|id| self.track(id).is_some_and(|t| !t.locked)) {
            let after = layout(self, &main);
            if after != before {
                // Recortes por la izquierda: lo enganchado se queda sobre la misma
                // imagen y el clip conserva su turno aunque invada al anterior.
                let mut keys: Vec<(f64, String)> = Vec::new();
                for (id, start, duration) in &after {
                    let old = before.iter().find(|b| b.0 == *id);
                    let shift = old.map(|b| start - b.1).filter(|s| s.abs() > 1e-9 && old.is_some_and(|b| (b.2 - duration - s).abs() < 1e-6));
                    if let Some(shift) = shift {
                        for l in links.iter_mut().filter(|l| l.owner == *id) {
                            l.offset = if magnet { (l.offset - shift).max(0.0) } else { l.offset - shift };
                        }
                    }
                    keys.push((shift.map_or(*start, |s| start - s), id.clone()));
                }
                if magnet {
                    keys.sort_by(|a, b| a.0.total_cmp(&b.0));
                    let order: Vec<String> = keys.into_iter().map(|(_, id)| id).collect();
                    self.pack_track(&main, &order);
                }
                self.apply_links(&links, None);
            }
        }
        out
    }

    /// Borra varios clips; las capas que se quedan vacías desaparecen si hay
    /// otra pista del mismo tipo.
    pub fn remove_clips(&mut self, ids: &[String], magnet: bool, link: bool) -> usize {
        let mut emptied = Vec::new();
        let n = self.ripple(magnet, link, |p| {
            let mut n = 0;
            for id in ids {
                let track = p.find_clip(id).map(|(t, _)| t.id.clone());
                if p.remove_clip(id) {
                    n += 1;
                    emptied.extend(track);
                }
            }
            n
        });
        for id in emptied {
            self.prune_track(&id);
        }
        n
    }

    /// Añade un medio en `at`. En la pista principal con imán entra en el corte
    /// más cercano y empuja a lo que viene detrás, sin dejar huecos.
    #[allow(clippy::too_many_arguments)]
    pub fn add_media_ripple(
        &mut self,
        kind: ClipKind,
        name: impl Into<String>,
        duration: f64,
        at: f64,
        media_id: Option<String>,
        magnet: bool,
        link: bool,
    ) -> Option<String> {
        let main = self.main_track_id().filter(|id| magnet && matches!(kind, ClipKind::Video | ClipKind::Image) && self.track(id).is_some_and(|t| !t.locked));
        let Some(main) = main else { return self.add_media_clip(None, kind, name, duration, Some(at), media_id) };
        let links = if link { self.capture_links() } else { Vec::new() };
        let mut order = self.track_order(&main);
        let index = order.iter().filter(|id| self.find_clip(id).is_some_and(|(_, c)| c.start + c.duration / 2.0 < at)).count();
        let mut clip = make_clip(kind, name, at.max(0.0), duration);
        clip.media_id = media_id;
        let id = clip.id.clone();
        order.insert(index, id.clone());
        self.track_mut(&main)?.clips.push(clip);
        self.pack_track(&main, &order);
        self.apply_links(&links, None);
        Some(id)
    }

    /// Quita una pista vacía siempre que quede otra de su tipo.
    pub fn prune_track(&mut self, track_id: &str) -> bool {
        let Some(track) = self.track(track_id) else { return false };
        let kind = track.kind;
        if !track.clips.is_empty() || track.locked || self.tracks.iter().filter(|t| t.kind == kind).count() < 2 {
            return false;
        }
        self.tracks.retain(|t| t.id != track_id);
        true
    }

    /// Duplica un clip; en la pista principal con imán la copia entra justo
    /// detrás y empuja al resto.
    pub fn duplicate_ripple(&mut self, clip_id: &str, magnet: bool, link: bool) -> Option<String> {
        let main = self.main_track_id();
        let in_main = magnet && self.find_clip(clip_id).is_some_and(|(t, _)| Some(&t.id) == main.as_ref());
        let Some(main) = main.filter(|_| in_main) else { return self.duplicate_clip(clip_id) };
        let links = if link { self.capture_links() } else { Vec::new() };
        let mut order = self.track_order(&main);
        let mut copy = self.find_clip(clip_id)?.1.clone();
        copy.id = new_id("clip");
        let id = copy.id.clone();
        let at = order.iter().position(|x| x == clip_id)? + 1;
        order.insert(at, id.clone());
        self.track_mut(&main)?.clips.push(copy);
        self.pack_track(&main, &order);
        self.apply_links(&links, None);
        Some(id)
    }

    /// Vuelve al estado `base`, pero deja (vacías) las pistas creadas después:
    /// así la capa nueva no parpadea mientras se sigue arrastrando.
    pub fn restore_keeping_layers(&mut self, base: &Project) {
        let extra: Vec<(usize, Track)> = self
            .tracks
            .iter()
            .enumerate()
            .filter(|(_, t)| base.track(&t.id).is_none())
            .map(|(i, t)| (i, Track { clips: Vec::new(), ..t.clone() }))
            .collect();
        *self = base.clone();
        for (i, t) in extra {
            let at = i.min(self.tracks.len());
            self.tracks.insert(at, t);
        }
    }

    /// Mueve varios clips a la vez la misma distancia. No hace nada y devuelve
    /// `false` si alguno acabaría encima de un clip que no se mueve; en la pista
    /// principal con imán no hay choque: se reordena y se cierra.
    pub fn shift_clips(&mut self, ids: &[String], delta: f64, magnet: bool) -> bool {
        let main = self.main_track_id().filter(|_| magnet);
        let first = ids.iter().filter_map(|id| self.find_clip(id)).map(|(_, c)| c.start).fold(f64::INFINITY, f64::min);
        if !first.is_finite() {
            return false;
        }
        let delta = delta.max(-first);
        for track in &self.tracks {
            if main.as_deref() == Some(track.id.as_str()) {
                continue;
            }
            for c in track.clips.iter().filter(|c| ids.contains(&c.id)) {
                let (s, e) = (c.start + delta, c.end() + delta);
                if track.locked || track.clips.iter().any(|o| !ids.contains(&o.id) && s < o.end() - 1e-6 && e > o.start + 1e-6) {
                    return false;
                }
            }
        }
        if let Some(main) = main.as_deref() {
            let mut keys: Vec<(f64, String)> = self
                .track(main)
                .map(|t| t.clips.iter().map(|c| (c.start + c.duration / 2.0 + if ids.contains(&c.id) { delta } else { 0.0 }, c.id.clone())).collect())
                .unwrap_or_default();
            keys.sort_by(|a, b| a.0.total_cmp(&b.0));
            let order: Vec<String> = keys.into_iter().map(|(_, id)| id).collect();
            self.pack_track(main, &order);
        }
        for id in ids {
            let Some((track, start)) = self.find_clip(id).map(|(t, c)| (t.id.clone(), c.start)) else { continue };
            if Some(track) != main {
                self.place_clip(id, start + delta);
            }
        }
        true
    }

    /// Hueco libre alrededor de un clip en su pista: (fin del anterior, inicio
    /// del siguiente).
    pub fn neighbours(&self, clip_id: &str) -> (f64, f64) {
        let Some((track, clip)) = self.find_clip(clip_id) else { return (0.0, f64::INFINITY) };
        let others = || track.clips.iter().filter(|c| c.id != clip.id);
        let prev = others().filter(|c| c.start < clip.start).map(Clip::end).fold(0.0, f64::max);
        let next = others().filter(|c| c.start > clip.start).map(|c| c.start).fold(f64::INFINITY, f64::min);
        (prev, next)
    }

    /// Pista destino para un medio: la indicada si coincide en tipo, si no la
    /// primera del tipo adecuado.
    pub fn track_for(&self, wanted: Option<&str>, kind: TrackType) -> Option<&Track> {
        if let Some(id) = wanted {
            if let Some(t) = self.track(id) {
                if t.kind == kind {
                    return Some(t);
                }
            }
        }
        self.tracks.iter().find(|t| t.kind == kind)
    }

    /// Añade un clip de medio a su pista, encajando contra los existentes.
    /// Devuelve el id del clip creado.
    pub fn add_media_clip(
        &mut self,
        track_id: Option<&str>,
        kind: ClipKind,
        name: impl Into<String>,
        duration: f64,
        start: Option<f64>,
        media_id: Option<String>,
    ) -> Option<String> {
        let track_kind = match kind {
            ClipKind::Audio => TrackType::Audio,
            ClipKind::Text => TrackType::Text,
            _ => TrackType::Video,
        };
        let destination = self.track_for(track_id, track_kind)?.id.clone();
        let desired = start.unwrap_or_else(|| {
            self.track(&destination).map(|t| t.end(None)).unwrap_or(0.0)
        });
        let final_start = {
            let track = self.track(&destination)?;
            resolve_start(track, None, desired, duration)
        };
        let mut clip = make_clip(kind, name, final_start, duration);
        clip.media_id = media_id;
        let track = self.track_mut(&destination)?;
        track.clips.push(clip);
        Some(track.clips.last()?.id.clone())
    }

    /// Elimina un clip por id.
    /// Pega una copia de `clip` en `at`: en la pista `prefer` si ese tramo está
    /// libre; si no, en otra pista del mismo tipo libre; si no, en una nueva.
    /// Devuelve el id del clip pegado.
    pub fn paste_clip(&mut self, clip: &Clip, at: f64, prefer: Option<&str>) -> Option<String> {
        let start = at.max(0.0);
        let dur = clip.duration.max(0.01);
        let kind = prefer
            .and_then(|id| self.track(id))
            .map(|t| t.kind)
            .unwrap_or(match clip.kind {
                ClipKind::Audio => TrackType::Audio,
                ClipKind::Text => TrackType::Text,
                ClipKind::Video => TrackType::Video,
                _ => TrackType::Overlay,
            });
        let free = |t: &Track| !t.locked && t.clips.iter().all(|c| c.end() <= start + 1e-6 || c.start >= start + dur - 1e-6);
        let track_id = match prefer.and_then(|id| self.track(id)).filter(|t| free(t)) {
            Some(t) => t.id.clone(),
            None => match self.tracks.iter().find(|t| t.kind == kind && free(t)) {
                Some(t) => t.id.clone(),
                None => self.add_track(kind),
            },
        };
        let mut copy = clip.clone();
        copy.id = new_id("clip");
        copy.start = start;
        let id = copy.id.clone();
        self.track_mut(&track_id)?.clips.push(copy);
        Some(id)
    }

    pub fn remove_clip(&mut self, clip_id: &str) -> bool {
        for track in &mut self.tracks {
            let before = track.clips.len();
            track.clips.retain(|c| c.id != clip_id);
            if track.clips.len() != before {
                return true;
            }
        }
        false
    }

    /// Duplica un clip colocándolo justo después del original.
    pub fn duplicate_clip(&mut self, clip_id: &str) -> Option<String> {
        let (track_id, mut clone, desired) = {
            let (track, clip) = self.find_clip(clip_id)?;
            let mut clone = clip.clone();
            clone.id = new_id("clip");
            (track.id.clone(), clone, clip.end())
        };
        let start = {
            let track = self.track(&track_id)?;
            resolve_start(track, None, desired, clone.duration)
        };
        let delta = start - clone.start;
        crate::keyframes::shift_keyframes(&mut clone, delta);
        clone.start = start;
        let track = self.track_mut(&track_id)?;
        track.clips.push(clone);
        track.clips.last().map(|c| c.id.clone())
    }

    /// Divide todos los clips que contengan `time` (el playhead).
    /// Si `only` está indicado, solo se divide ese clip.
    pub fn split_at(&mut self, time: f64, only: Option<&str>) -> usize {
        let mut targets: Vec<(String, String, f64, f64, f64, ClipKind)> = Vec::new();
        for track in &self.tracks {
            for clip in &track.clips {
                if let Some(id) = only {
                    if clip.id != id {
                        continue;
                    }
                }
                if time > clip.start + 0.05 && time < clip.end() - 0.05 {
                    targets.push((
                        track.id.clone(),
                        clip.id.clone(),
                        clip.start,
                        clip.duration,
                        clip.in_point,
                        clip.kind,
                    ));
                }
            }
        }
        let mut done = 0;
        for (_track_id, clip_id, start, duration, in_point, _kind) in targets {
            let right = {
                let (_track, clip) = match self.find_clip(&clip_id) {
                    Some(pair) => pair,
                    None => continue,
                };
                let mut right = clip.clone();
                right.id = new_id("clip");
                right.start = time;
                right.duration = start + duration - time;
                right.in_point = in_point + (time - start) * clip_speed(clip);
                right
            };
            let left_duration = time - start;
            let track_id = self.find_clip(&clip_id).map(|(t, _)| t.id.clone());
            let Some(track_id) = track_id else { continue };
            if let Some(clip) = self.find_clip_mut(&clip_id) {
                clip.duration = left_duration;
            } else {
                continue;
            }
            if let Some(track) = self.track_mut(&track_id) {
                track.clips.push(right);
                done += 1;
            }
        }
        done
    }

    /// Aplica un parche de campos a un clip (los objetos se fusionan).
    pub fn update_clip(&mut self, clip_id: &str, patch: serde_json::Value) {
        let Some(clip) = self.find_clip_mut(clip_id) else { return };
        let Some(map) = patch.as_object() else { return };
        for (key, value) in map {
            match key.as_str() {
                "text" | "sticker" | "adjust" => {
                    // `adjust` también se fusiona con lo que ya tenía el clip
                    // (antes se perdían temperatura, exposición, etc.).
                    let current = match key.as_str() {
                        "text" => clip.text.clone(),
                        "sticker" => clip.sticker.clone(),
                        _ => serde_json::to_value(&clip.adjust).ok(),
                    };
                    let mut merged = match current {
                        Some(serde_json::Value::Object(existing)) => existing,
                        _ => serde_json::Map::new(),
                    };
                    if let Some(extra) = value.as_object() {
                        for (k, v) in extra {
                            merged.insert(k.clone(), v.clone());
                        }
                    }
                    let merged = serde_json::Value::Object(merged);
                    match key.as_str() {
                        "text" => clip.text = Some(merged),
                        "sticker" => clip.sticker = Some(merged),
                        _ => {
                            if let Ok(adjust) = serde_json::from_value::<Adjust>(merged) {
                                clip.adjust = adjust;
                            }
                        }
                    }
                }
                "start" => clip.start = value.as_f64().unwrap_or(clip.start).max(0.0),
                "duration" => clip.duration = value.as_f64().unwrap_or(clip.duration).max(0.1),
                "in" => clip.in_point = value.as_f64().unwrap_or(clip.in_point),
                "filter" => {
                    if let Some(v) = value.as_str() {
                        clip.filter = v.to_string();
                    }
                }
                _ => {
                    // Campos escalares conocidos.
                    match key.as_str() {
                        "speed" => set_f64(value, &mut clip.speed),
                        "volume" => set_f64(value, &mut clip.volume),
                        "opacity" => set_f64(value, &mut clip.opacity),
                        "scale" => set_f64(value, &mut clip.scale),
                        "x" => set_f64(value, &mut clip.x),
                        "y" => set_f64(value, &mut clip.y),
                        "rotate" => set_f64(value, &mut clip.rotate),
                        "fadeIn" => set_f64(value, &mut clip.fade_in),
                        "fadeOut" => set_f64(value, &mut clip.fade_out),
                        "glFilterAmount" => set_opt_f64(value, &mut clip.gl_filter_amount),
                        "lutAmount" => set_opt_f64(value, &mut clip.lut_amount),
                        "name" => {
                            if let Some(v) = value.as_str() {
                                clip.name = v.to_string();
                            }
                        }
                        "glFilter" => clip.gl_filter = value.as_str().map(str::to_string),
                        "glFilterName" => clip.gl_filter_name = value.as_str().map(str::to_string),
                        "lut" => clip.lut = value.as_str().map(str::to_string),
                        "lutName" => clip.lut_name = value.as_str().map(str::to_string),
                        other => {
                            // Campo no modelado: se conserva tal cual.
                            clip.extra.insert(other.to_string(), value.clone());
                        }
                    }
                }
            }
        }
        clip.start = clip.start.max(0.0);
        clip.duration = clip.duration.max(0.1);
    }

    /// Aplica un filtro de la línea a un clip de vídeo o imagen, replicando
    /// `applyFilter` de `panels.js`: al cambiar se limpian los otros motores
    /// (LUT y GL) para que el clip termine con exactamente un filtro.
    ///
    /// Devuelve `false` si el clip no admite filtros o la clave no existe.
    pub fn apply_filter(&mut self, clip_id: &str, key: &str) -> bool {
        let Ok(def) = (if key == "none" {
            Ok(crate::filters::Filter { key: "none", label: "Ninguno", category: "Esenciales", css: "none", gl: None })
        } else {
            crate::filters::by_key(key).copied().ok_or(())
        }) else {
            return false;
        };
        let Some(clip) = self.find_clip_mut(clip_id) else { return false };
        if !matches!(clip.kind, ClipKind::Video | ClipKind::Image) {
            return false;
        }
        if let Some(shader) = def.gl {
            clip.filter = "none".into();
            clip.lut = None;
            clip.lut_amount = Some(1.0);
            clip.gl_filter = Some(shader.to_string());
            clip.gl_filter_name = Some(def.label.to_string());
            clip.gl_filter_amount = Some(1.0);
        } else {
            clip.filter = def.key.to_string();
            clip.lut = None;
            clip.lut_amount = Some(1.0);
            clip.gl_filter = None;
            clip.gl_filter_name = None;
            clip.gl_filter_amount = Some(1.0);
        }
        true
    }

    /// Añade un clip de texto con los valores por defecto (puerto de
    /// `addTextClip` de `src/store.js`). Devuelve su id.
    pub fn add_text_clip(
        &mut self,
        content: &str,
        start: Option<f64>,
        duration: f64,
        preset: Option<&serde_json::Value>,
    ) -> Option<String> {
        let destination = self.track_for(None, TrackType::Text)?.id.clone();
        let desired = start.unwrap_or(0.0);
        let final_start = {
            let track = self.track(&destination)?;
            resolve_start(track, None, desired, duration)
        };
        let preset = preset.cloned().unwrap_or_else(|| serde_json::json!({}));
        let mut text = text_defaults();
        if let Some(obj) = preset.as_object() {
            for (key, value) in obj {
                if key == "text" {
                    if let Some(inner) = value.as_object() {
                        for (k, v) in inner {
                            text.insert(k.clone(), v.clone());
                        }
                    }
                } else {
                    text.insert(key.clone(), value.clone());
                }
            }
        }
        text.insert("content".into(), serde_json::Value::String(content.to_string()));

        let mut clip = make_clip(ClipKind::Text, truncate_name(content, 22), final_start, duration);
        clip.text = Some(serde_json::Value::Object(text));
        let track = self.track_mut(&destination)?;
        track.clips.push(clip);
        track.clips.last().map(|c| c.id.clone())
    }

    /// Mueve un clip a otro inicio y/o pista (respetando el encaje).
    pub fn move_clip(&mut self, clip_id: &str, start: Option<f64>, track_id: Option<&str>) {
        let Some((origin_id, kind, duration)) = self
            .find_clip(clip_id)
            .map(|(t, c)| (t.id.clone(), t.kind, c.duration))
        else { return };
        let destination = match track_id {
            Some(id) if id != origin_id => self.track(id).filter(|t| tracks_compatible(t.kind, kind)).map(|t| t.id.clone()),
            _ => None,
        };
        let destination_id = destination.unwrap_or_else(|| origin_id.clone());
        let desired = start.unwrap_or_else(|| {
            self.find_clip(clip_id).map(|(_, c)| c.start).unwrap_or(0.0)
        });
        let final_start = match self.track(&destination_id) {
            Some(t) => resolve_start(t, Some(clip_id), desired, duration),
            None => return,
        };
        if destination_id != origin_id {
            let mut moved = None;
            if let Some(origin) = self.track_mut(&origin_id) {
                let pos = origin.clips.iter().position(|c| c.id == clip_id);
                if let Some(pos) = pos {
                    moved = Some(origin.clips.remove(pos));
                }
            }
            if let Some(mut clip) = moved {
                let delta = final_start - clip.start;
                crate::keyframes::shift_keyframes(&mut clip, delta);
                clip.start = final_start;
                if let Some(dest) = self.track_mut(&destination_id) {
                    dest.clips.push(clip);
                }
            }
        } else if let Some(clip) = self.find_clip_mut(clip_id) {
            let delta = final_start - clip.start;
            crate::keyframes::shift_keyframes(clip, delta);
            clip.start = final_start;
        }
    }

    /// Recorta un clip por el borde izquierdo o derecho.
    pub fn trim_clip(&mut self, clip_id: &str, edge: TrimEdge, delta: f64, media_duration: Option<f64>) {
        let Some(clip) = self.find_clip_mut(clip_id) else { return };
        let infinite = matches!(clip.kind, ClipKind::Image | ClipKind::Text | ClipKind::Sticker);
        let source_duration = if infinite {
            f64::INFINITY
        } else {
            let base = media_duration
                .map(|d| (d - clip.in_point).max(0.1))
                .unwrap_or_else(|| (clip.in_point + clip.duration).max(0.1));
            base.max(0.1)
        };
        let speed = clip_speed(clip);
        match edge {
            TrimEdge::Left => {
                let max_start = (clip.start + clip.duration - 0.1).max(0.0);
                // No se puede sacar por la izquierda material que no existe.
                let min_start = if infinite { 0.0 } else { (clip.start - clip.in_point / speed).clamp(0.0, max_start) };
                let next_start = (clip.start + delta).clamp(min_start, max_start);
                let shift = next_start - clip.start;
                clip.start = next_start;
                clip.duration = (clip.duration - shift).max(0.1);
                if !infinite {
                    clip.in_point = (clip.in_point + shift * speed).max(0.0);
                }
            }
            TrimEdge::Right => {
                clip.duration = (clip.duration + delta).clamp(0.1, (source_duration / speed).max(0.1));
            }
        }
    }

    /// Nombre único para una pista nueva del tipo indicado.
    pub fn next_track_name(&self, kind: TrackType) -> String {
        let count = self.tracks.iter().filter(|t| t.kind == kind).count();
        let base = match kind {
            TrackType::Video => "Vídeo",
            TrackType::Audio => "Audio",
            TrackType::Text => "Texto",
            TrackType::Overlay => "Superposición",
        };
        let mut name = if count == 0 { base.to_string() } else { format!("{base} {}", count + 1) };
        let mut n = count + 2;
        while self.tracks.iter().any(|t| t.name == name) {
            name = format!("{base} {n}");
            n += 1;
        }
        name
    }

    /// Crea una pista vacía del tipo `kind` justo encima de la fila `index`
    /// (0 = arriba del todo) y devuelve su id.
    pub fn insert_track_at(&mut self, kind: TrackType, index: usize) -> String {
        let name = self.next_track_name(kind);
        let track = Track { id: new_id("track"), kind, name, muted: false, hidden: false, locked: false, clips: Vec::new() };
        let id = track.id.clone();
        let at = index.min(self.tracks.len());
        self.tracks.insert(at, track);
        id
    }

    /// Añade una pista vacía y devuelve su id.
    pub fn add_track(&mut self, kind: TrackType) -> String {
        let name = self.next_track_name(kind);
        let track = Track { id: new_id("track"), kind, name, muted: false, hidden: false, locked: false, clips: Vec::new() };
        self.tracks.push(track);
        self.tracks.last().map(|t| t.id.clone()).unwrap_or_default()
    }

    /// Recorta la parte izquierda del clip en `time` (Atajo CapCut 'Q').
    pub fn trim_left_at(&mut self, time: f64, only: Option<&str>) -> bool {
        for track in &mut self.tracks {
            for clip in &mut track.clips {
                if let Some(id) = only {
                    if clip.id != id {
                        continue;
                    }
                }
                if time > clip.start + 0.05 && time < clip.end() - 0.05 {
                    let shift = time - clip.start;
                    clip.start = time;
                    clip.duration = (clip.duration - shift).max(0.1);
                    if !matches!(clip.kind, ClipKind::Image | ClipKind::Text | ClipKind::Sticker) {
                        clip.in_point = (clip.in_point + shift * clip_speed(clip)).max(0.0);
                    }
                    return true;
                }
            }
        }
        false
    }

    /// Recorta la parte derecha del clip en `time` (Atajo CapCut 'W').
    pub fn trim_right_at(&mut self, time: f64, only: Option<&str>) -> bool {
        for track in &mut self.tracks {
            for clip in &mut track.clips {
                if let Some(id) = only {
                    if clip.id != id {
                        continue;
                    }
                }
                if time > clip.start + 0.05 && time < clip.end() - 0.05 {
                    clip.duration = (time - clip.start).max(0.1);
                    return true;
                }
            }
        }
        false
    }

    /// Rota un clip 90 grados en el sentido de las agujas del reloj.
    pub fn rotate_clip_90(&mut self, clip_id: &str) -> bool {
        if let Some(clip) = self.find_clip_mut(clip_id) {
            clip.rotate = (clip.rotate + 90.0) % 360.0;
            return true;
        }
        false
    }

    /// Invierte horizontalmente el clip (espejo).
    pub fn flip_clip_horizontal(&mut self, clip_id: &str) -> bool {
        if let Some(clip) = self.find_clip_mut(clip_id) {
            let flipped = clip.extra.get("flip_h").and_then(|v| v.as_bool()).unwrap_or(false);
            clip.extra.insert("flip_h".to_string(), serde_json::json!(!flipped));
            return true;
        }
        false
    }

    /// Invierte la dirección de reproducción del clip.
    pub fn reverse_clip(&mut self, clip_id: &str) -> bool {
        if let Some(clip) = self.find_clip_mut(clip_id) {
            let rev = clip.extra.get("reverse").and_then(|v| v.as_bool()).unwrap_or(false);
            clip.extra.insert("reverse".to_string(), serde_json::json!(!rev));
            return true;
        }
        false
    }

    /// Añade o quita un marcador en el punto `time` del proyecto (Atajo CapCut 'M').
    pub fn toggle_marker(&mut self, time: f64) -> bool {
        let rounded = (time * 10.0).round() / 10.0;
        if let Some(pos) = self.markers.iter().position(|&m| (m - rounded).abs() < 0.15) {
            self.markers.remove(pos);
            false
        } else {
            self.markers.push(rounded);
            self.markers.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            true
        }
    }

    /// Congela un fotograma insertando un clip de 3 segundos estilo CapCut (velocidad 0.0001)
    /// en la posición `time` y desplazando los clips posteriores.
    pub fn freeze_frame(&mut self, clip_id: &str, time: f64) -> Option<String> {
        let mut track_idx = None;
        let mut clip_idx = None;
        for (t_i, track) in self.tracks.iter().enumerate() {
            if let Some(c_i) = track.clips.iter().position(|c| c.id == clip_id) {
                track_idx = Some(t_i);
                clip_idx = Some(c_i);
                break;
            }
        }
        let (t_i, c_i) = (track_idx?, clip_idx?);
        let track = &mut self.tracks[t_i];
        let clip = &mut track.clips[c_i];

        if time < clip.start || time > clip.end() {
            return None;
        }

        let freeze_duration = 3.0;
        let freeze_in = clip.in_point + (time - clip.start) * clip.speed;
        let left_duration = (time - clip.start).max(0.1);
        let right_duration = clip.duration - (time - clip.start);

        clip.duration = left_duration;

        let mut freeze_clip = clip.clone();
        let freeze_id = new_id("clip");
        freeze_clip.id = freeze_id.clone();
        freeze_clip.start = time;
        freeze_clip.duration = freeze_duration;
        freeze_clip.in_point = freeze_in;
        freeze_clip.speed = 0.0001;
        freeze_clip.name = format!("{} (Congelado)", clip.name);

        let mut right_clip_opt = None;
        if right_duration > 0.05 {
            let mut right_clip = clip.clone();
            right_clip.id = new_id("clip");
            right_clip.start = time + freeze_duration;
            right_clip.duration = right_duration;
            right_clip.in_point = freeze_in;
            right_clip.speed = clip.speed;
            right_clip_opt = Some(right_clip);
        }

        let original_clip_id = clip.id.clone();
        let right_id = right_clip_opt.as_ref().map(|c| c.id.clone());

        for other in track.clips.iter_mut() {
            if other.id != original_clip_id && other.start >= time - 0.001 {
                if right_id.as_ref() != Some(&other.id) {
                    other.start += freeze_duration;
                }
            }
        }

        track.clips.push(freeze_clip);
        if let Some(rc) = right_clip_opt {
            track.clips.push(rc);
        }

        Some(freeze_id)
    }

    /// Separa el audio de un clip de vídeo a una pista de audio (creándola si no existe)
    /// y silencia el vídeo original (volume = 0.0).
    pub fn separate_audio(&mut self, clip_id: &str) -> Option<String> {
        let (media_id, name, start, duration, in_point, speed, volume, fade_in, fade_out) = {
            let (_track, clip) = self.find_clip(clip_id)?;
            if clip.kind != ClipKind::Video || clip.media_id.is_none() {
                return None;
            }
            (
                clip.media_id.clone(),
                format!("{} (Audio)", clip.name),
                clip.start,
                clip.duration,
                clip.in_point,
                clip.speed,
                clip.volume,
                clip.fade_in,
                clip.fade_out,
            )
        };

        if let Some(clip) = self.find_clip_mut(clip_id) {
            clip.volume = 0.0;
        }

        let audio_track_id = if let Some(t) = self.tracks.iter().find(|t| t.kind == TrackType::Audio) {
            t.id.clone()
        } else {
            self.add_track(TrackType::Audio)
        };

        let new_clip_id = new_id("clip");
        let mut audio_clip = make_clip(ClipKind::Audio, name, start, duration);
        audio_clip.id = new_clip_id.clone();
        audio_clip.media_id = media_id;
        audio_clip.in_point = in_point;
        audio_clip.speed = speed;
        audio_clip.volume = volume;
        audio_clip.fade_in = fade_in;
        audio_clip.fade_out = fade_out;

        if let Some(t) = self.tracks.iter_mut().find(|t| t.id == audio_track_id) {
            t.clips.push(audio_clip);
            Some(new_clip_id)
        } else {
            None
        }
    }

    /// Añade un clip de sticker a la pista de texto o superposición.
    pub fn add_sticker_clip(
        &mut self,
        content: &str,
        duration: Option<f64>,
        start: Option<f64>,
        preset: Option<serde_json::Value>,
    ) -> Option<String> {
        let track_id = self
            .tracks
            .iter()
            .find(|t| t.kind == TrackType::Text || t.kind == TrackType::Overlay)
            .map(|t| t.id.clone())
            .unwrap_or_else(|| self.add_track(TrackType::Text));

        let dur = duration.unwrap_or(4.0).max(0.1);
        let track = self.tracks.iter().find(|t| t.id == track_id)?;
        let final_start = resolve_start(track, None, start.unwrap_or_else(|| track.end(None)), dur);

        let mut clip = make_clip(ClipKind::Sticker, content, final_start, dur);
        let cid = clip.id.clone();
        clip.sticker = Some(preset.unwrap_or_else(|| serde_json::json!({
            "content": content,
            "size": 220,
            "background": "transparent",
            "shape": "none",
            "color": "#ffffff"
        })));

        let t = self.tracks.iter_mut().find(|t| t.id == track_id)?;
        t.clips.push(clip);
        Some(cid)
    }

    /// Añade un clip de medio (imagen de sticker…) en `start` sobre una pista
    /// de superposición que tenga ese tramo libre; si no hay ninguna, crea otra.
    pub fn add_overlay_media_clip(
        &mut self,
        kind: ClipKind,
        name: impl Into<String>,
        duration: f64,
        start: f64,
        media_id: Option<String>,
    ) -> Option<String> {
        let dur = duration.max(0.1);
        let start = start.max(0.0);
        let free = |t: &Track| {
            t.kind == TrackType::Overlay && t.clips.iter().all(|c| c.end() <= start + 1e-6 || c.start >= start + dur - 1e-6)
        };
        let track_id = match self.tracks.iter().find(|t| free(t)) {
            Some(t) => t.id.clone(),
            None => self.add_track(TrackType::Overlay),
        };
        let mut clip = make_clip(kind, name, start, dur);
        clip.media_id = media_id;
        let cid = clip.id.clone();
        self.track_mut(&track_id)?.clips.push(clip);
        Some(cid)
    }

    /// Limpia todos los clips de texto de subtítulos en las pistas de texto.
    pub fn clear_subtitle_clips(&mut self) -> usize {
        let mut count = 0;
        for track in self.tracks.iter_mut().filter(|t| t.kind == TrackType::Text) {
            let initial = track.clips.len();
            track.clips.retain(|c| c.kind != ClipKind::Text);
            count += initial - track.clips.len();
        }
        count
    }

    /// Añade un lote de subtítulos con sincronización temporal.
    pub fn add_subtitle_clips(
        &mut self,
        items: &[serde_json::Value],
        _caption_style: Option<&str>,
        replace: bool,
    ) -> Vec<String> {
        if replace {
            self.clear_subtitle_clips();
        }
        let track_id = self
            .tracks
            .iter()
            .find(|t| t.kind == TrackType::Text)
            .map(|t| t.id.clone())
            .unwrap_or_else(|| self.add_track(TrackType::Text));

        let mut added = Vec::new();
        for item in items {
            let content = item.get("text").and_then(|v| v.as_str()).unwrap_or("").trim();
            if content.is_empty() {
                continue;
            }
            let start = item.get("start").and_then(|v| v.as_f64()).unwrap_or(0.0).max(0.0);
            let duration = item
                .get("duration")
                .and_then(|v| v.as_f64())
                .or_else(|| {
                    let end = item.get("end").and_then(|v| v.as_f64())?;
                    Some(end - start)
                })
                .unwrap_or(2.0)
                .max(0.4);

            let mut clip = make_clip(ClipKind::Text, content, start, duration);
            let cid = clip.id.clone();

            let mut text_obj = serde_json::json!({
                "content": content,
                "size": 56,
                "weight": 600,
                "color": "#ffffff",
                "background": "transparent",
                "shadow": true,
                "align": "center",
                "y": 28.0
            });
            if let Some(words) = item.get("words") {
                if let Some(map) = text_obj.as_object_mut() {
                    map.insert("words".to_string(), words.clone());
                }
            }
            clip.text = Some(text_obj);

            if let Some(t) = self.tracks.iter_mut().find(|t| t.id == track_id) {
                t.clips.push(clip);
                added.push(cid);
            }
        }
        added
    }

    /// Añade un clip de efecto visual en la pista Overlay.
    pub fn add_effect_clip(
        &mut self,
        effect_id: &str,
        name: &str,
        duration: Option<f64>,
        start: Option<f64>,
        strength: Option<f64>,
    ) -> Option<String> {
        let track_id = self
            .tracks
            .iter()
            .find(|t| t.kind == TrackType::Overlay)
            .map(|t| t.id.clone())
            .unwrap_or_else(|| self.add_track(TrackType::Overlay));

        let dur = duration.unwrap_or(4.0).max(0.1);
        let track = self.tracks.iter().find(|t| t.id == track_id)?;
        let final_start = resolve_start(track, None, start.unwrap_or_else(|| track.end(None)), dur);

        let mut clip = make_clip(ClipKind::Effect, name, final_start, dur);
        let cid = clip.id.clone();
        clip.extra.insert("effect".to_string(), serde_json::json!(effect_id));
        clip.extra.insert("effect_strength".to_string(), serde_json::json!(strength.unwrap_or(1.0)));

        let t = self.tracks.iter_mut().find(|t| t.id == track_id)?;
        t.clips.push(clip);
        Some(cid)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrimEdge {
    Left,
    Right,
}

/// Escribe un escalar del parche si trae número (los `null`/texto se ignoran,
/// igual que hace `updateClip` en JS cuando el valor no es numérico).
fn set_f64(value: &serde_json::Value, slot: &mut f64) {
    if let Some(v) = value.as_f64() {
        *slot = v;
    }
}

/// Igual que `set_f64` pero para campos opcionales (`glFilterAmount`…): si el
/// valor es `null` se limpia la opción, como en JS.
fn set_opt_f64(value: &serde_json::Value, slot: &mut Option<f64>) {
    if value.is_null() {
        *slot = None;
    } else if let Some(v) = value.as_f64() {
        *slot = Some(v);
    }
}

fn clip_speed(clip: &Clip) -> f64 {
    clip.speed
}

/// Recorta el nombre de clip como hace JS: `content.slice(0, 22)` (por
/// caracteres Unicode, no por bytes).
fn truncate_name(content: &str, max: usize) -> String {
    content.chars().take(max).collect()
}

/// `TEXT_DEFAULTS` de `src/store.js`: valores iniciales de un clip de texto.
fn text_defaults() -> serde_json::Map<String, serde_json::Value> {
    use serde_json::json;
    let value = json!({
        "size": 72,
        "weight": 800,
        "color": "#ffffff",
        "align": "center",
        "font": "Inter",
        "x": 0,
        "y": 0,
        "letterSpacing": 0,
        "lineSpacing": 1.18,
        "bold": false,
        "italic": false,
        "underline": false,
        "textCase": "none",
        "opacity": 1,
        "shadow": true,
        "shadowColor": "#000000",
        "shadowAlpha": 0.58,
        "shadowBlur": 0.2,
        "shadowDistance": 0.05,
        "shadowAngle": 90,
        "strokeColor": "#000000",
        "strokeWidth": 0,
        "strokeAlpha": 1,
        "strokeMode": "outer",
        "strokeSmoothing": 0,
        "background": "transparent",
        "backgroundAlpha": 1,
        "backgroundStyle": "rounded",
        "backgroundRadius": 0.16,
        "backgroundPadding": 0.22,
        "backgroundBorderColor": "#000000",
        "backgroundBorderWidth": 0,
        "glow": false,
        "glowColor": "#00e5d0",
        "glowBlur": 0.35,
        "curve": 0,
        "flipX": false,
        "flipY": false,
        "animation": "none",
        "animationPhase": "in",
        "animationDuration": 0.6,
    });
    value.as_object().cloned().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Project;

    /// Pista principal con clips de 4, 2 y 3 s y un texto a mitad del segundo.
    fn montaje() -> (Project, String, Vec<String>, String) {
        let mut p = Project::new("Demo");
        let ids: Vec<String> = [4.0, 2.0, 3.0]
            .iter()
            .enumerate()
            .map(|(i, d)| p.add_media_clip(None, ClipKind::Video, "v", *d, None, Some(format!("m{i}"))).unwrap())
            .collect();
        let txt = p.add_media_clip(None, ClipKind::Text, "t", 1.0, Some(5.0), None).unwrap();
        (p.clone(), p.main_track_id().unwrap(), ids, txt)
    }

    fn start(p: &Project, id: &str) -> f64 {
        p.find_clip(id).unwrap().1.start
    }

    #[test]
    fn iman_cierra_el_hueco_y_el_texto_sigue_a_su_clip() {
        let (mut p, _, ids, txt) = montaje();
        assert_eq!(p.remove_clips(&ids[..1], true, true), 1);
        assert_eq!((start(&p, &ids[1]), start(&p, &ids[2]), start(&p, &txt)), (0.0, 2.0, 1.0));
        // Sin imán se queda el hueco y nada se mueve.
        let (mut p, _, ids, txt) = montaje();
        p.remove_clips(&ids[..1], false, true);
        assert_eq!((start(&p, &ids[1]), start(&p, &txt)), (4.0, 5.0));
        // Sin vínculo el texto se queda donde estaba.
        let (mut p, _, ids, txt) = montaje();
        p.remove_clips(&ids[..1], true, false);
        assert_eq!(start(&p, &txt), 5.0);
    }

    #[test]
    fn iman_reordena_al_pasar_el_centro_del_vecino() {
        let (mut p, main, ids, txt) = montaje();
        let t = p.track(&main).unwrap().clone();
        let links = p.capture_links();
        assert_eq!(magnet_order(&t, &ids[0], 0.5, 4.0), ids);
        let order = magnet_order(&t, &ids[0], 1.5, 4.0);
        assert_eq!(order, vec![ids[1].clone(), ids[0].clone(), ids[2].clone()]);
        p.pack_track(&main, &order);
        p.apply_links(&links, None);
        assert_eq!((start(&p, &ids[1]), start(&p, &ids[0]), start(&p, &ids[2])), (0.0, 2.0, 6.0));
        assert_eq!(start(&p, &txt), 1.0);
        // Hacia la izquierda y al principio del todo.
        assert_eq!(magnet_order(&t, &ids[2], 0.0, 3.0)[0], ids[2]);
    }

    #[test]
    fn la_musica_no_va_enganchada_pero_el_audio_separado_si() {
        let (mut p, _, ids, _) = montaje();
        let musica = p.add_media_clip(None, ClipKind::Audio, "m", 1.0, Some(4.5), Some("cancion".into())).unwrap();
        let propio = p.add_media_clip(None, ClipKind::Audio, "a", 1.0, Some(7.0), Some("m2".into())).unwrap();
        p.remove_clips(&ids[..1], true, true);
        assert_eq!((start(&p, &musica), start(&p, &propio)), (4.5, 3.0));
    }

    #[test]
    fn los_efectos_siguen_al_clip() {
        let (mut p, _, ids, _) = montaje();
        p.extra.insert("effectClips".into(), serde_json::json!([{ "id": "fx", "start": 6.5, "duration": 1.0 }]));
        p.remove_clips(&ids[1..2], true, true);
        assert_eq!(p.extra["effectClips"][0]["start"], 4.5);
    }

    #[test]
    fn duplicar_en_la_principal_entra_justo_detras() {
        let (mut p, main, ids, _) = montaje();
        let d = p.duplicate_ripple(&ids[0], true, true).unwrap();
        assert_eq!(p.track_order(&main), vec![ids[0].clone(), d.clone(), ids[1].clone(), ids[2].clone()]);
        assert_eq!((start(&p, &d), start(&p, &ids[1])), (4.0, 8.0));
    }

    #[test]
    fn recortar_el_inicio_con_iman_cierra_y_respeta_el_turno() {
        let (mut p, main, ids, txt) = montaje();
        // El segundo clip empieza 0,5 s más tarde: el texto sigue sobre la misma imagen.
        p.ripple(true, true, |p| p.trim_clip(&ids[1], TrimEdge::Left, 0.5, Some(10.0)));
        assert_eq!((start(&p, &ids[1]), start(&p, &ids[2]), start(&p, &txt)), (4.0, 5.5, 4.5));
        // Alargarlo hacia atrás no le hace saltar por encima del primero.
        p.find_clip_mut(&ids[1]).unwrap().in_point = 9.0;
        p.ripple(true, true, |p| p.trim_clip(&ids[1], TrimEdge::Left, -5.0, Some(20.0)));
        assert_eq!(p.track_order(&main), ids);
        assert_eq!(start(&p, &ids[1]), 4.0);
    }

    #[test]
    fn insertar_un_medio_empuja_a_los_de_detras() {
        let (mut p, main, ids, txt) = montaje();
        let n = p.add_media_ripple(ClipKind::Video, "n", 5.0, 3.0, Some("n".into()), true, true).unwrap();
        assert_eq!(p.track_order(&main), vec![ids[0].clone(), n.clone(), ids[1].clone(), ids[2].clone()]);
        assert_eq!((start(&p, &n), start(&p, &ids[1]), start(&p, &txt)), (4.0, 9.0, 10.0));
    }

    #[test]
    fn mover_varios_no_pisa_a_los_demas() {
        let (mut p, _, ids, txt) = montaje();
        assert!(!p.shift_clips(&ids[..1], 1.0, false));
        assert!(p.shift_clips(&[ids[2].clone(), txt.clone()], 2.0, false));
        assert_eq!((start(&p, &ids[2]), start(&p, &txt)), (8.0, 7.0));
        assert!(p.shift_clips(&ids[..1], 10.0, true));
        assert_eq!(start(&p, &ids[1]), 0.0);
    }

    #[test]
    fn recorte_respeta_velocidad_y_material() {
        let mut p = Project::new("Demo");
        let id = p.add_media_clip(None, ClipKind::Video, "v", 2.0, Some(5.0), Some("m".into())).unwrap();
        {
            let c = p.find_clip_mut(&id).unwrap();
            c.speed = 2.0;
            c.in_point = 2.0;
        }
        // 10 s de vídeo desde el 2 a doble velocidad: como mucho 4 s.
        p.trim_clip(&id, TrimEdge::Right, 50.0, Some(10.0));
        assert_eq!(p.find_clip(&id).unwrap().1.duration, 4.0);
        // Hacia la izquierda solo hay 1 s (2 s de material a 2x).
        p.trim_clip(&id, TrimEdge::Left, -3.0, Some(10.0));
        let c = p.find_clip(&id).unwrap().1;
        assert_eq!((c.start, c.in_point, c.duration), (4.0, 0.0, 5.0));
    }

    #[test]
    fn la_capa_nueva_sobrevive_al_volver_atras() {
        let (p, _, _, _) = montaje();
        let mut q = p.clone();
        let capa = q.insert_track_at(TrackType::Video, 0);
        q.restore_keeping_layers(&p);
        assert_eq!(q.tracks[0].id, capa);
        assert_eq!(q.tracks.len(), p.tracks.len() + 1);
        assert!(q.prune_track(&capa));
        assert_eq!(q, p);
    }

    fn project_with_clip() -> Project {
        let mut p = Project::new("Demo");
        let id = p
            .add_media_clip(None, ClipKind::Image, "foto.png", 5.0, None, Some("m1".into()))
            .unwrap();
        assert!(!id.is_empty());
        p
    }

    fn project_with_video_clip() -> Project {
        let mut p = Project::new("Demo");
        let id = p
            .add_media_clip(None, ClipKind::Video, "toma.mp4", 5.0, None, Some("m1".into()))
            .unwrap();
        assert!(!id.is_empty());
        p
    }

    #[test]
    fn resolve_start_pushes_past_collisions() {
        let mut track = Track { id: "t".into(), kind: TrackType::Video, name: "V".into(), muted: false, hidden: false, locked: false, clips: Vec::new() };
        track.clips.push(make_clip(ClipKind::Image, "a", 0.0, 5.0));
        // Deseado dentro del primer clip y más cercano a su final: lo empuja al final.
        let start = resolve_start(&track, None, 4.0, 3.0);
        assert!((start - 5.0).abs() < 1e-9, "start={start}");
        // Deseado antes del clip: lo coloca antes.
        let start = resolve_start(&track, None, 6.0, 3.0);
        assert!((start - 6.0).abs() < 1e-9, "start={start}");
    }

    #[test]
    fn resolve_start_never_goes_negative() {
        let track = Track { id: "t".into(), kind: TrackType::Video, name: "V".into(), muted: false, hidden: false, locked: false, clips: Vec::new() };
        assert_eq!(resolve_start(&track, None, -10.0, 2.0), 0.0);
    }

    #[test]
    fn add_media_clip_appends_to_video_track() {
        let mut p = project_with_clip();
        assert_eq!(p.tracks[1].clips.len(), 1);
        let second = p
            .add_media_clip(None, ClipKind::Image, "otra.png", 5.0, None, Some("m2".into()))
            .unwrap();
        let clip = p.find_clip(&second).unwrap().1;
        assert!((clip.start - 5.0).abs() < 1e-9, "debería ir tras el primero");
    }

    #[test]
    fn audio_clip_goes_to_audio_track() {
        let mut p = Project::new("Demo");
        p.add_media_clip(None, ClipKind::Audio, "cancion.mp3", 10.0, None, None);
        assert_eq!(p.tracks[2].clips.len(), 1);
        assert!(p.tracks[1].clips.is_empty());
    }

    #[test]
    fn paste_goes_to_free_track() {
        let mut p = Project::new("Demo");
        let a = p.add_track(TrackType::Audio);
        let clip = make_clip(ClipKind::Audio, "voz", 0.0, 4.0);
        p.track_mut(&a).unwrap().clips.push(clip.clone());
        // Encima del original: va a otra pista de audio nueva.
        let c1 = p.paste_clip(&clip, 1.0, Some(&a)).unwrap();
        let (t1, k1) = p.find_clip(&c1).unwrap();
        assert_ne!(t1.id, a);
        assert_eq!(t1.kind, TrackType::Audio);
        assert_eq!(k1.start, 1.0);
        assert_ne!(c1, clip.id);
        // Tramo libre: se queda en la misma pista.
        let c2 = p.paste_clip(&clip, 10.0, Some(&a)).unwrap();
        assert_eq!(p.find_clip(&c2).unwrap().0.id, a);
    }

    #[test]
    fn duplicate_places_clip_after_original() {
        let mut p = project_with_clip();
        let original = p.tracks[1].clips[0].id.clone();
        let copy = p.duplicate_clip(&original).unwrap();
        let (start, id) = {
            let c = p.find_clip(&copy).unwrap().1;
            (c.start, c.id.clone())
        };
        assert!((start - 5.0).abs() < 1e-9);
        assert_ne!(id, original);
        assert_eq!(p.tracks[1].clips.len(), 2);
    }

    #[test]
    fn split_creates_two_halves() {
        let mut p = project_with_clip();
        let id = p.tracks[1].clips[0].id.clone();
        let done = p.split_at(2.0, Some(&id));
        assert_eq!(done, 1);
        assert_eq!(p.tracks[1].clips.len(), 2);
        let left = p.find_clip(&id).unwrap().1;
        assert!((left.duration - 2.0).abs() < 1e-9);
        assert!((left.in_point).abs() < 1e-9);
        let right = p.tracks[1].clips.iter().find(|c| c.id != id).unwrap();
        assert!((right.start - 2.0).abs() < 1e-9);
        assert!((right.duration - 3.0).abs() < 1e-9);
        assert!((right.in_point - 2.0).abs() < 1e-9);
    }

    #[test]
    fn split_outside_clip_does_nothing() {
        let mut p = project_with_clip();
        assert_eq!(p.split_at(99.0, None), 0);
        assert_eq!(p.tracks[1].clips.len(), 1);
    }

    #[test]
    fn trim_left_shifts_start_and_in_point() {
        let mut p = project_with_video_clip();
        let id = p.tracks[1].clips[0].id.clone();
        p.trim_clip(&id, TrimEdge::Left, 1.0, Some(30.0));
        let c = p.find_clip(&id).unwrap().1;
        assert!((c.start - 1.0).abs() < 1e-9);
        assert!((c.duration - 4.0).abs() < 1e-9);
        assert!((c.in_point - 1.0).abs() < 1e-9);
    }

    #[test]
    fn trim_right_respects_media_duration() {
        let mut p = project_with_video_clip();
        let id = p.tracks[1].clips[0].id.clone();
        // El medio dura 6 s y el clip ya ocupa 5: solo puede crecer 1.
        p.trim_clip(&id, TrimEdge::Right, 10.0, Some(6.0));
        let c = p.find_clip(&id).unwrap().1;
        assert!((c.duration - 6.0).abs() < 1e-9, "duration={}", c.duration);
    }

    #[test]
    fn image_clips_have_infinite_length_and_keep_their_in_point() {
        // Las imágenes/textos/stickers no se limitan por la duración del medio
        // y su `in` no se mueve al recortar por la izquierda (igual que en JS).
        let mut p = project_with_clip();
        let id = p.tracks[1].clips[0].id.clone();
        p.trim_clip(&id, TrimEdge::Right, 10_000.0, None);
        assert!((p.find_clip(&id).unwrap().1.duration - 10_005.0).abs() < 1e-9);
        p.trim_clip(&id, TrimEdge::Left, 1.0, Some(30.0));
        let c = p.find_clip(&id).unwrap().1;
        assert_eq!(c.in_point, 0.0, "el in de una imagen no cambia");
    }

    #[test]
    fn trim_left_never_eats_the_whole_clip() {
        let mut p = project_with_clip();
        let id = p.tracks[1].clips[0].id.clone();
        p.trim_clip(&id, TrimEdge::Left, -100.0, Some(30.0));
        let c = p.find_clip(&id).unwrap().1;
        assert!(c.duration >= 0.1 - 1e-9);
    }

    #[test]
    fn update_clip_merges_adjust_and_sets_scalars() {
        let mut p = project_with_clip();
        let id = p.tracks[1].clips[0].id.clone();
        let patch = serde_json::json!({
            "adjust": { "brightness": 120 },
            "opacity": 0.5,
            "filter": "vivid",
            "start": 1.5
        });
        p.update_clip(&id, patch);
        let c = p.find_clip(&id).unwrap().1;
        assert_eq!(c.adjust.brightness, 120.0);
        assert_eq!(c.adjust.contrast, 100.0, "los campos no indicados se conservan");
        assert!((c.opacity - 0.5).abs() < 1e-9);
        assert_eq!(c.filter, "vivid");
        assert!((c.start - 1.5).abs() < 1e-9);
    }

    #[test]
    fn update_clip_clamps_start_and_duration() {
        let mut p = project_with_clip();
        let id = p.tracks[1].clips[0].id.clone();
        p.update_clip(&id, serde_json::json!({ "start": -5, "duration": 0 }));
        let c = p.find_clip(&id).unwrap().1;
        assert_eq!(c.start, 0.0);
        assert!((c.duration - 0.1).abs() < 1e-9);
    }

    #[test]
    fn move_clip_to_other_track_of_same_type() {
        let mut p = Project::new("Demo");
        let a = p.add_track(TrackType::Video);
        let b = p.add_track(TrackType::Video);
        let clip = p
            .add_media_clip(Some(&a), ClipKind::Image, "x.png", 5.0, None, None)
            .unwrap();
        p.move_clip(&clip, Some(0.0), Some(&b));
        assert!(p.track(&a).unwrap().clips.is_empty());
        assert_eq!(p.track(&b).unwrap().clips.len(), 1);
    }

    #[test]
    fn move_clip_accepts_track_of_other_type() {
        let mut p = Project::new("Demo");
        let clip = p
            .add_media_clip(None, ClipKind::Image, "x.png", 5.0, None, None)
            .unwrap();
        let audio = p.tracks[2].id.clone();
        p.move_clip(&clip, Some(0.0), Some(&audio));
        // Cualquier clip puede ir a cualquier pista.
        assert!(p.tracks[1].clips.is_empty());
        assert_eq!(p.tracks[2].clips.len(), 1);
    }

    #[test]
    fn apply_color_filter_clears_gl_and_lut() {
        let mut p = project_with_clip();
        let id = p.tracks[1].clips[0].id.clone();
        // Antes: un filtro GL heredado encima.
        p.update_clip(&id, serde_json::json!({ "glFilter": "bruma-borgona", "glFilterName": "Bruma borgoña", "lut": "assets/luts/x.png" }));
        assert!(p.apply_filter(&id, "vivid"));
        let c = p.find_clip(&id).unwrap().1;
        assert_eq!(c.filter, "vivid");
        assert!(c.gl_filter.is_none(), "el GL anterior se limpia");
        assert!(c.gl_filter_name.is_none());
        assert!(c.lut.is_none(), "el LUT anterior se limpia");
        assert_eq!(c.gl_filter_amount, Some(1.0));
        assert_eq!(c.lut_amount, Some(1.0));
    }

    #[test]
    fn apply_gl_filter_sets_shader_and_keeps_filter_none() {
        let mut p = project_with_clip();
        let id = p.tracks[1].clips[0].id.clone();
        p.apply_filter(&id, "vivid");
        assert!(p.apply_filter(&id, "burgundyHaze"));
        let c = p.find_clip(&id).unwrap().1;
        assert_eq!(c.filter, "none", "los filtros GL dejan filter en none");
        assert_eq!(c.gl_filter.as_deref(), Some("bruma-borgona"));
        assert_eq!(c.gl_filter_name.as_deref(), Some("Bruma borgoña"));
        assert_eq!(c.gl_filter_amount, Some(1.0));
        // Exactamente un motor: no queda rastro del color anterior.
        assert_eq!(c.filter, "none");
    }

    #[test]
    fn apply_filter_rejects_text_and_unknown_keys() {
        let mut p = Project::new("Demo");
        // Un clip de texto no admite filtros. (Como en JS, `addMediaToTimeline`
        // solo encaja vídeo/imagen en pistas de vídeo y audio en las de audio,
        // así que el texto lo colocamos a mano en su pista.)
        let text_id = {
            let track = p.track_mut("track_text").unwrap();
            let mut clip = crate::timeline::make_clip(ClipKind::Text, "título", 0.0, 3.0);
            clip.id = "clip_texto_prueba".into();
            track.clips.push(clip);
            "clip_texto_prueba".to_string()
        };
        assert!(!p.apply_filter(&text_id, "vivid"), "el texto no se filtra");
        // Clave inexistente.
        let img = p
            .add_media_clip(None, ClipKind::Image, "foto.png", 5.0, None, None)
            .unwrap();
        assert!(!p.apply_filter(&img, "calabaza"));
        // "none" sí es válida y deja el clip limpio.
        assert!(p.apply_filter(&img, "none"));
        let c = p.find_clip(&img).unwrap().1;
        assert_eq!(c.filter, "none");
        assert!(c.gl_filter.is_none());
        assert!(c.lut.is_none());
    }

    #[test]
    fn update_clip_sets_optional_amounts_from_null_and_numbers() {
        let mut p = project_with_clip();
        let id = p.tracks[1].clips[0].id.clone();
        p.update_clip(&id, serde_json::json!({ "glFilterAmount": 0.4, "lutAmount": 0.6 }));
        assert_eq!(p.find_clip(&id).unwrap().1.gl_filter_amount, Some(0.4));
        assert_eq!(p.find_clip(&id).unwrap().1.lut_amount, Some(0.6));
        p.update_clip(&id, serde_json::json!({ "glFilterAmount": null }));
        assert_eq!(p.find_clip(&id).unwrap().1.gl_filter_amount, None, "null limpia el campo");
    }

    #[test]
    fn add_text_clip_uses_the_text_track_and_defaults() {
        let mut p = Project::new("Demo");
        let id = p.add_text_clip("Tu título aquí", Some(2.0), 5.0, None).unwrap();
        let (track, clip) = p.find_clip(&id).unwrap();
        assert_eq!(track.kind, TrackType::Text, "va a la pista de Texto");
        assert_eq!(clip.kind, ClipKind::Text);
        assert!((clip.start - 2.0).abs() < 1e-9);
        assert_eq!(clip.name, "Tu título aquí", "nombre = contenido (≤22)");
        let text = clip.text.as_ref().unwrap();
        assert_eq!(text["content"], "Tu título aquí");
        assert_eq!(text["size"], 72, "TEXT_DEFAULTS.size");
        assert_eq!(text["font"], "Inter");
        assert_eq!(text["weight"], 800);
        assert_eq!(text["shadow"], true);
        assert_eq!(text["background"], "transparent");
    }

    #[test]
    fn add_text_clip_overrides_preset_fields() {
        let mut p = Project::new("Demo");
        let preset = serde_json::json!({ "size": 96, "weight": 600, "color": "#00e5d0" });
        let id = p.add_text_clip("Hola", Some(0.0), 5.0, Some(&preset)).unwrap();
        let clip = p.find_clip(&id).unwrap().1;
        let text = clip.text.as_ref().unwrap();
        assert_eq!(text["size"], 96, "el preajuste manda");
        assert_eq!(text["weight"], 600);
        assert_eq!(text["color"], "#00e5d0");
        assert_eq!(text["align"], "center", "los no indicados siguen en defaults");
    }

    #[test]
    fn add_text_clip_name_is_limited_to_22_chars() {
        let mut p = Project::new("Demo");
        let long = "ñ".repeat(40);
        let id = p.add_text_clip(&long, None, 5.0, None).unwrap();
        assert_eq!(p.find_clip(&id).unwrap().1.name.chars().count(), 22);
    }

    #[test]
    fn remove_clip_works() {
        let mut p = project_with_clip();
        let id = p.tracks[1].clips[0].id.clone();
        assert!(p.remove_clip(&id));
        assert!(p.tracks[1].clips.is_empty());
        assert!(!p.remove_clip("no-existe"));
    }

    #[test]
    fn next_track_names_are_unique() {
        let mut p = Project::new("Demo");
        assert_eq!(p.next_track_name(TrackType::Video), "Vídeo 2");
        p.add_track(TrackType::Video);
        assert_eq!(p.next_track_name(TrackType::Video), "Vídeo 3");
        assert_eq!(p.next_track_name(TrackType::Audio), "Audio 2");
    }

    #[test]
    fn trim_left_at_cuts_from_playhead() {
        let mut p = project_with_clip();
        let id = p.tracks[1].clips[0].id.clone();
        // Clip inicial en start=0.0, duration=5.0.
        // Recortamos a la izquierda en time=3.0 (el nuevo inicio es 3.0, duración restante 2.0).
        assert!(p.trim_left_at(3.0, Some(&id)));
        let c = p.find_clip(&id).unwrap().1;
        assert_eq!(c.start, 3.0);
        assert!((c.duration - 2.0).abs() < 1e-9);
    }

    #[test]
    fn trim_right_at_cuts_from_playhead() {
        let mut p = project_with_clip();
        let id = p.tracks[1].clips[0].id.clone();
        // Clip inicial en start=0.0, duration=5.0.
        // Recortamos a la derecha en time=2.0 (inicio sigue en 0.0, nueva duración 2.0).
        assert!(p.trim_right_at(2.0, Some(&id)));
        let c = p.find_clip(&id).unwrap().1;
        assert_eq!(c.start, 0.0);
        assert!((c.duration - 2.0).abs() < 1e-9);
    }

    #[test]
    fn rotate_clip_and_flip_work() {
        let mut p = project_with_clip();
        let id = p.tracks[1].clips[0].id.clone();
        assert!(p.rotate_clip_90(&id));
        assert_eq!(p.find_clip(&id).unwrap().1.rotate, 90.0);
        assert!(p.rotate_clip_90(&id));
        assert_eq!(p.find_clip(&id).unwrap().1.rotate, 180.0);
        assert!(p.flip_clip_horizontal(&id));
        assert_eq!(p.find_clip(&id).unwrap().1.extra.get("flip_h").and_then(|v| v.as_bool()), Some(true));
    }

    #[test]
    fn markers_toggle() {
        let mut p = Project::new("Demo");
        assert!(p.toggle_marker(5.0), "agrega marcador");
        assert_eq!(p.markers, vec![5.0]);
        assert!(!p.toggle_marker(5.0), "elimina marcador si ya existe en el punto");
        assert!(p.markers.is_empty());
    }

    #[test]
    fn freeze_frame_splits_and_shifts() {
        let mut p = project_with_clip();
        let clip_id = p.tracks[1].clips[0].id.clone();
        // Clip inicial en start 0.0, duration 5.0
        let freeze_id = p.freeze_frame(&clip_id, 2.0).expect("freeze frame succeed");
        assert_ne!(freeze_id, clip_id);

        let track = &p.tracks[1];
        // Debe haber: clip original acortado a 2s, clip congelado de 3s (start 2s), y clip derecho de 3s (start 5s)
        assert_eq!(track.clips.len(), 3);
        let orig = track.clips.iter().find(|c| c.id == clip_id).unwrap();
        assert_eq!(orig.duration, 2.0);

        let freeze = track.clips.iter().find(|c| c.id == freeze_id).unwrap();
        assert_eq!(freeze.start, 2.0);
        assert_eq!(freeze.duration, 3.0);
        assert_eq!(freeze.speed, 0.0001);

        let right = track.clips.iter().find(|c| c.id != clip_id && c.id != freeze_id).unwrap();
        assert_eq!(right.start, 5.0);
        assert_eq!(right.duration, 3.0);
    }

    #[test]
    fn separate_audio_silences_video_and_creates_audio_clip() {
        let mut p = project_with_video_clip();
        let clip_id = p.tracks[1].clips[0].id.clone();
        let audio_id = p.separate_audio(&clip_id).expect("separate audio succeed");

        // El video original debe estar silenciado
        let vid = p.find_clip(&clip_id).unwrap().1;
        assert_eq!(vid.volume, 0.0);

        // El nuevo clip de audio debe estar en la pista de audio
        let (t, aud) = p.find_clip(&audio_id).unwrap();
        assert_eq!(t.kind, TrackType::Audio);
        assert_eq!(aud.kind, ClipKind::Audio);
        assert_eq!(aud.volume, 1.0);
    }

    #[test]
    fn sticker_and_effect_clips_work() {
        let mut p = Project::new("Demo");
        let sticker_id = p.add_sticker_clip("✨", Some(3.0), Some(1.0), None).unwrap();
        let (t_stk, stk) = p.find_clip(&sticker_id).unwrap();
        assert_eq!(t_stk.kind, TrackType::Text);
        assert_eq!(stk.kind, ClipKind::Sticker);
        assert_eq!(stk.duration, 3.0);
        assert_eq!(stk.start, 1.0);

        let effect_id = p.add_effect_clip("glow", "Resplandor", Some(4.0), Some(0.0), Some(0.8)).unwrap();
        let (t_fx, fx) = p.find_clip(&effect_id).unwrap();
        assert_eq!(t_fx.kind, TrackType::Overlay);
        assert_eq!(fx.kind, ClipKind::Effect);
        assert_eq!(fx.duration, 4.0);
    }

    #[test]
    fn subtitle_clips_add_and_clear() {
        let mut p = Project::new("Demo");
        let items = serde_json::json!([
            { "text": "Hola mundo", "start": 0.0, "duration": 2.0 },
            { "text": "Bienvenidos a cupcraft", "start": 2.5, "duration": 3.0 }
        ]);
        let added = p.add_subtitle_clips(items.as_array().unwrap(), None, false);
        assert_eq!(added.len(), 2);
        let text_track = p.tracks.iter().find(|t| t.kind == TrackType::Text).unwrap();
        assert_eq!(text_track.clips.len(), 2);

        let count = p.clear_subtitle_clips();
        assert_eq!(count, 2);
        let text_track = p.tracks.iter().find(|t| t.kind == TrackType::Text).unwrap();
        assert_eq!(text_track.clips.len(), 0);
    }
}
