//! Servidor MCP (Model Context Protocol) integrado en la aplicación.
//!
//! Abre un endpoint HTTP local (`http://127.0.0.1:<puerto>/mcp`, transporte
//! «Streamable HTTP» con respuestas JSON) para que un asistente (Claude Code,
//! Claude Desktop, etc.) controle el editor en vivo: proyectos, medios, texto,
//! efectos, cortes, cabezal de reproducción, deshacer/rehacer…
//!
//! El hilo de red solo habla JSON-RPC; cada llamada a una herramienta viaja por
//! un canal hasta el hilo de la interfaz (`CupApp::poll_mcp`), que es el único
//! que toca el proyecto. Solo escucha en 127.0.0.1 y rechaza peticiones de
//! navegador con `Origin` ajeno (protección frente a DNS rebinding).

use crate::app::{CupApp, Screen, ToolMode};
use cupcraft_core::{ClipKind, TrimEdge};
use eframe::egui;
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::Duration;

pub const FIRST_PORT: u16 = 3011;

/// Llamada a una herramienta pendiente de ejecutar en el hilo de la interfaz.
pub struct McpCall {
    tool: String,
    args: Value,
    reply: Sender<Result<Value, String>>,
}

pub struct Mcp {
    rx: Receiver<McpCall>,
    pub port: u16,
}

impl Mcp {
    /// Arranca el servidor en el primer puerto libre desde `FIRST_PORT`.
    pub fn start(ctx: &egui::Context) -> Option<Mcp> {
        let (listener, port) = (FIRST_PORT..FIRST_PORT + 20).find_map(|p| TcpListener::bind(("127.0.0.1", p)).ok().map(|l| (l, p)))?;
        let (tx, rx) = channel::<McpCall>();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let (tx, ctx) = (tx.clone(), ctx.clone());
                std::thread::spawn(move || {
                    let _ = handle(stream, &tx, &ctx);
                });
            }
        });
        Some(Mcp { rx, port })
    }

    pub fn url(&self) -> String {
        format!("http://127.0.0.1:{}/mcp", self.port)
    }
}

fn handle(mut s: TcpStream, tx: &Sender<McpCall>, ctx: &egui::Context) -> std::io::Result<()> {
    s.set_read_timeout(Some(Duration::from_secs(10)))?;
    let mut buf = Vec::new();
    let mut chunk = [0u8; 4096];
    let head_end = loop {
        if let Some(i) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break i + 4;
        }
        let n = s.read(&mut chunk)?;
        if n == 0 || buf.len() > 64 * 1024 {
            return Ok(());
        }
        buf.extend_from_slice(&chunk[..n]);
    };
    let head = String::from_utf8_lossy(&buf[..head_end]).to_string();
    let mut lines = head.split("\r\n");
    let req = lines.next().unwrap_or("");
    let (method, path) = {
        let mut it = req.split_whitespace();
        (it.next().unwrap_or(""), it.next().unwrap_or(""))
    };
    let header = |name: &str| -> Option<String> {
        head.split("\r\n").skip(1).find_map(|l| {
            let (k, v) = l.split_once(':')?;
            k.trim().eq_ignore_ascii_case(name).then(|| v.trim().to_string())
        })
    };
    // Solo navegación local: Host y Origin deben ser 127.0.0.1 / localhost.
    let local = |v: &str| {
        let v = v.trim_start_matches("http://").trim_start_matches("https://");
        v.starts_with("127.0.0.1") || v.starts_with("localhost") || v.starts_with("[::1]")
    };
    if header("host").is_some_and(|h| !local(&h)) || header("origin").is_some_and(|o| !local(&o)) {
        return respond(&mut s, 403, "Forbidden", "");
    }
    if path.split('?').next() != Some("/mcp") {
        return respond(&mut s, 404, "Not Found", "");
    }
    match method {
        "POST" => {}
        "OPTIONS" => return respond(&mut s, 204, "No Content", ""),
        _ => return respond(&mut s, 405, "Method Not Allowed", ""),
    }
    let len: usize = header("content-length").and_then(|v| v.parse().ok()).unwrap_or(0);
    if len > 8 * 1024 * 1024 {
        return respond(&mut s, 413, "Payload Too Large", "");
    }
    let mut body = buf[head_end..].to_vec();
    while body.len() < len {
        let n = s.read(&mut chunk)?;
        if n == 0 {
            break;
        }
        body.extend_from_slice(&chunk[..n]);
    }
    let Ok(msg) = serde_json::from_slice::<Value>(&body) else {
        return respond(&mut s, 400, "Bad Request", &json!({"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":"JSON inválido"}}).to_string());
    };
    let out = match &msg {
        Value::Array(items) => {
            let rs: Vec<Value> = items.iter().filter_map(|m| rpc(m, tx, ctx)).collect();
            (!rs.is_empty()).then(|| Value::Array(rs))
        }
        m => rpc(m, tx, ctx),
    };
    match out {
        Some(v) => respond(&mut s, 200, "OK", &v.to_string()),
        None => respond(&mut s, 202, "Accepted", ""),
    }
}

fn respond(s: &mut TcpStream, code: u16, text: &str, body: &str) -> std::io::Result<()> {
    let ct = if body.is_empty() { "" } else { "Content-Type: application/json\r\n" };
    write!(s, "HTTP/1.1 {code} {text}\r\n{ct}Content-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len())?;
    s.flush()
}

/// Un mensaje JSON-RPC; `None` si era una notificación (sin respuesta).
fn rpc(m: &Value, tx: &Sender<McpCall>, ctx: &egui::Context) -> Option<Value> {
    let id = m.get("id").cloned()?;
    let method = m.get("method").and_then(Value::as_str).unwrap_or("");
    let params = m.get("params").cloned().unwrap_or(Value::Null);
    let ok = |r: Value| Some(json!({"jsonrpc":"2.0","id":id,"result":r}));
    let err = |c: i32, msg: &str| Some(json!({"jsonrpc":"2.0","id":id,"error":{"code":c,"message":msg}}));
    match method {
        "initialize" => {
            let ver = params.get("protocolVersion").and_then(Value::as_str).unwrap_or("2025-03-26");
            ok(json!({
                "protocolVersion": ver,
                "capabilities": {"tools": {"listChanged": false}},
                "serverInfo": {"name": "cupcraft", "version": env!("CARGO_PKG_VERSION")},
                "instructions": "Controla el editor de vídeo cupcraft abierto en el escritorio. Empieza con get_state; los tiempos son segundos."
            }))
        }
        "ping" => ok(json!({})),
        "tools/list" => ok(json!({ "tools": tool_defs() })),
        "tools/call" => {
            let name = params.get("name").and_then(Value::as_str).unwrap_or("").to_string();
            let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
            let (rtx, rrx) = channel();
            if tx.send(McpCall { tool: name, args, reply: rtx }).is_err() {
                return err(-32603, "La aplicación se está cerrando");
            }
            ctx.request_repaint();
            match rrx.recv_timeout(Duration::from_secs(30)) {
                Ok(Ok(v)) => ok(json!({"content":[{"type":"text","text": serde_json::to_string_pretty(&v).unwrap_or_default()}],"isError":false})),
                Ok(Err(e)) => ok(json!({"content":[{"type":"text","text": e}],"isError":true})),
                Err(_) => err(-32603, "Tiempo de espera agotado esperando a la aplicación"),
            }
        }
        _ => err(-32601, "Método no soportado"),
    }
}

fn tool(name: &str, desc: &str, props: Value, required: &[&str]) -> Value {
    json!({"name": name, "description": desc, "inputSchema": {"type":"object","properties": props, "required": required}})
}

fn tool_defs() -> Vec<Value> {
    let s = |d: &str| json!({"type":"string","description":d});
    let n = |d: &str| json!({"type":"number","description":d});
    vec![
        tool("get_state", "Estado del editor: pantalla, proyecto abierto (pistas y clips), cabezal, selección y herramienta.", json!({}), &[]),
        tool("list_projects", "Lista los proyectos guardados.", json!({}), &[]),
        tool("open_project", "Abre un proyecto guardado por id.", json!({"id": s("id del proyecto")}), &["id"]),
        tool("create_project", "Crea un proyecto vacío y lo abre.", json!({"name": s("nombre")}), &[]),
        tool("list_media", "Medios importados en el proyecto abierto.", json!({}), &[]),
        tool("import_media", "Importa un archivo (ruta absoluta) y lo coloca en la línea de tiempo.", json!({"path": s("ruta absoluta"), "to_timeline": json!({"type":"boolean"})}), &["path"]),
        tool("add_media_to_timeline", "Añade un medio de la biblioteca a la línea de tiempo.", json!({"media_id": s("id del medio"), "start": n("segundo de inicio (por defecto el cabezal)")}), &["media_id"]),
        tool("add_text", "Añade un clip de texto.", json!({"content": s("texto"), "start": n("inicio en s"), "duration": n("duración en s (def. 3)")}), &["content"]),
        tool("list_effects", "Catálogo de efectos: los del panel (para add_effect) y los de la biblioteca (para set_clip_effect).", json!({}), &[]),
        tool("add_effect", "Añade un clip de efecto (capa de ajuste que afecta a todo lo de debajo). Ids de list_effects → panel.", json!({"effect_id": s("id del efecto"), "start": n("inicio en s"), "duration": n("duración en s (def. 4)"), "strength": n("intensidad 0-2 (def. 1)")}), &["effect_id"]),
        tool("set_clip_effect", "Pone (o quita con null) un efecto de la biblioteca en un clip de vídeo/imagen.", json!({"clip_id": s("id del clip"), "effect_id": s("id de biblioteca o vacío para quitar"), "params": json!({"type":"object","description":"p. ej. {\"amount\":70}"})}), &["clip_id"]),
        tool("add_track", "Añade un carril (pista) vacío.", json!({"kind": json!({"type":"string","enum":["video","audio","text","overlay"]}), "name": s("nombre opcional")}), &["kind"]),
        tool("remove_track", "Elimina un carril y todos sus clips.", json!({"track_id": s("id de la pista")}), &["track_id"]),
        tool("set_track", "Renombra, silencia (audio), oculta (vídeo) o bloquea un carril; move=-1 lo sube y move=1 lo baja.", json!({"track_id": s("id"), "name": s("nuevo nombre"), "muted": json!({"type":"boolean"}), "hidden": json!({"type":"boolean"}), "locked": json!({"type":"boolean"}), "move": n("-1 o 1")}), &["track_id"]),
        tool("set_chroma_key", "Croma (pantalla verde): quita un color de un clip de vídeo. Con active=false (o sin él) lo desactiva.", json!({"clip_id": s("id"), "active": json!({"type":"boolean"}), "color": s("color a quitar, p. ej. #00ff00"), "strength": n("0-100 tolerancia"), "shadow": n("0-100 sombra"), "feather": n("0-100 suavizado de bordes"), "cleanup": n("0-100 limpieza")}), &["clip_id"]),
        tool("remove_background", "Elimina el fondo de un clip (recorte automático sin modelo): detecta el color de fondo desde los bordes o usa color.", json!({"clip_id": s("id"), "enabled": json!({"type":"boolean"}), "color": s("color de fondo opcional, p. ej. #00b140")}), &["clip_id"]),
        tool("set_speed", "Velocidad del clip: speed (multiplicador), curve (none, montage, hero, bullet, cut, flashIn, flashOut) y fx (none, flash, motion, fade, zoom, alcohol).", json!({"clip_id": s("id"), "speed": n("0.1-10"), "curve": s("curva de velocidad"), "fx": s("efecto de velocidad")}), &["clip_id"]),
        tool("set_clip_switch", "Activa o desactiva un ajuste básico de vídeo: aiRemove (desenfoque de zona), enhanceQuality, aiExpand, denoise, stabilize, opticalFlow, lighting, autoFrame, flickerRemove, aiMotion, cameraTracking, blurMotion, aiRemix, eyeContact, lipSync.", json!({"clip_id": s("id"), "switch": s("nombre del ajuste"), "enabled": json!({"type":"boolean"})}), &["clip_id", "switch", "enabled"]),
        tool("get_clip", "Datos completos de un clip.", json!({"clip_id": s("id")}), &["clip_id"]),
        tool("update_clip", "Modifica propiedades de un clip con un parche JSON (start, duration, volume, opacity, scale, x, y, rotate, speed, text…).", json!({"clip_id": s("id"), "patch": json!({"type":"object"})}), &["clip_id", "patch"]),
        tool("split", "Corta clips en el instante dado (por defecto el cabezal), opcionalmente solo un clip.", json!({"time": n("segundos"), "clip_id": s("solo este clip")}), &[]),
        tool("delete_clip", "Elimina un clip.", json!({"clip_id": s("id")}), &["clip_id"]),
        tool("duplicate_clip", "Duplica un clip.", json!({"clip_id": s("id")}), &["clip_id"]),
        tool("move_clip", "Mueve un clip a otro instante y/o pista.", json!({"clip_id": s("id"), "start": n("nuevo inicio"), "track_id": s("pista destino")}), &["clip_id"]),
        tool("trim_clip", "Recorta un borde de un clip.", json!({"clip_id": s("id"), "edge": json!({"type":"string","enum":["left","right"]}), "delta": n("segundos (+ acorta desde ese borde hacia dentro)")}), &["clip_id", "edge", "delta"]),
        tool("select_clip", "Selecciona un clip (sin id, deselecciona).", json!({"clip_id": s("id")}), &[]),
        tool("seek", "Mueve el cabezal.", json!({"time": n("segundos")}), &["time"]),
        tool("play", "Reproduce.", json!({}), &[]),
        tool("pause", "Pausa.", json!({}), &[]),
        tool("set_tool", "Herramienta de la línea de tiempo: select o split (tijera).", json!({"tool": json!({"type":"string","enum":["select","split"]})}), &["tool"]),
        tool("undo", "Deshacer.", json!({}), &[]),
        tool("redo", "Rehacer.", json!({}), &[]),
        tool("save", "Guarda el proyecto.", json!({}), &[]),
    ]
}

// ---------------------------------------------------------------------------
// Ejecución en el hilo de la interfaz
// ---------------------------------------------------------------------------

fn str_arg<'a>(a: &'a Value, k: &str) -> Option<&'a str> {
    a.get(k).and_then(Value::as_str).filter(|s| !s.is_empty())
}

fn req_str<'a>(a: &'a Value, k: &str) -> Result<&'a str, String> {
    str_arg(a, k).ok_or_else(|| format!("Falta el argumento «{k}»"))
}

impl CupApp {
    /// Atiende las llamadas MCP pendientes (una vez por fotograma).
    pub fn poll_mcp(&mut self, ctx: &egui::Context) {
        if self.mcp.is_none() {
            self.mcp = Mcp::start(ctx);
        }
        let mut calls = Vec::new();
        if let Some(m) = &self.mcp {
            while let Ok(c) = m.rx.try_recv() {
                calls.push(c);
            }
        }
        for c in calls {
            let r = self.mcp_tool(&c.tool, &c.args);
            let _ = c.reply.send(r);
        }
    }

    fn mcp_clip(&self, id: &str) -> Result<Value, String> {
        let p = self.editor.project().ok_or("No hay proyecto abierto")?;
        p.find_clip(id).map(|(_, c)| serde_json::to_value(c).unwrap_or(Value::Null)).ok_or_else(|| format!("No existe el clip «{id}»"))
    }

    fn need_project(&self) -> Result<(), String> {
        if self.screen == Screen::Editor && self.editor.project().is_some() {
            Ok(())
        } else {
            Err("No hay proyecto abierto: usa open_project o create_project".into())
        }
    }

    fn mcp_tool(&mut self, name: &str, a: &Value) -> Result<Value, String> {
        let num = |k: &str| a.get(k).and_then(Value::as_f64);
        match name {
            "get_state" => {
                let project = self.editor.project().map(|p| {
                    json!({"id": p.id, "name": p.name, "ratio": p.ratio, "fps": p.fps, "duration": p.timeline_length(), "tracks": p.tracks, "media_count": p.media.len()})
                });
                Ok(json!({
                    "screen": if self.screen == Screen::Editor { "editor" } else { "home" },
                    "playhead": self.playhead, "playing": self.playing,
                    "selection": self.editor.selection(),
                    "tool": if self.tool_mode == ToolMode::Split { "split" } else { "select" },
                    "project": project,
                }))
            }
            "list_projects" => Ok(json!(self.list_projects().iter().map(|p| json!({"id": p.id, "name": p.name, "updated_at": p.updated_at})).collect::<Vec<_>>())),
            "open_project" => {
                self.open_project(req_str(a, "id")?);
                self.need_project()?;
                Ok(json!({"ok": true}))
            }
            "create_project" => {
                let id = self.new_project_named(str_arg(a, "name").unwrap_or(""));
                Ok(json!({"ok": true, "id": id}))
            }
            "list_media" => {
                self.need_project()?;
                let p = self.editor.project().unwrap();
                Ok(json!(p.media.iter().map(|m| json!({"id": m.id, "name": m.name, "kind": m.kind, "duration": m.duration})).collect::<Vec<_>>()))
            }
            "import_media" => {
                let path = std::path::PathBuf::from(req_str(a, "path")?);
                if !path.is_absolute() || !path.is_file() {
                    return Err("«path» debe ser la ruta absoluta de un archivo existente".into());
                }
                if self.screen != Screen::Editor {
                    self.new_project_named("Proyecto sin título");
                }
                self.import_paths(vec![path], a.get("to_timeline").and_then(Value::as_bool).unwrap_or(true));
                Ok(json!({"ok": true, "note": "Importando en segundo plano; consulta list_media en unos segundos."}))
            }
            "add_media_to_timeline" => {
                self.need_project()?;
                let id = req_str(a, "media_id")?.to_string();
                if let Some(t) = num("start") {
                    self.playhead = t.max(0.0);
                }
                self.add_media_to_timeline(&id);
                Ok(json!({"ok": true}))
            }
            "add_text" => {
                self.need_project()?;
                let (c, start, dur) = (req_str(a, "content")?.to_string(), num("start").unwrap_or(self.playhead), num("duration").unwrap_or(3.0).max(0.1));
                let id = self.mutate_project(|p| p.add_text_clip(&c, Some(start), dur, None)).flatten().ok_or("No se pudo añadir el texto")?;
                self.editor.select(Some(id.clone()));
                self.save_current();
                Ok(json!({"ok": true, "clip_id": id}))
            }
            "list_effects" => Ok(json!({
                "panel_effects": crate::panels::POST_FX.iter().chain(crate::panels::CAPCUT_FX.iter()).map(|(id, l, _)| json!({"id": id, "label": l})).collect::<Vec<_>>(),
                "library_effects": crate::fx_library::LIBRARY.iter().map(|d| json!({"id": d.id, "label": d.label, "category": d.category, "params": d.params.iter().map(|p| json!({"key": p.key, "min": p.min, "max": p.max, "default": p.default})).collect::<Vec<_>>()})).collect::<Vec<_>>(),
            })),
            "add_effect" => {
                self.need_project()?;
                let id = req_str(a, "effect_id")?;
                let label = crate::panels::POST_FX.iter().chain(crate::panels::CAPCUT_FX.iter()).find(|(k, ..)| *k == id).map(|(_, l, _)| l.to_string()).ok_or_else(|| format!("Efecto de panel desconocido «{id}» (mira list_effects)"))?;
                let (id, start, dur, st) = (id.to_string(), num("start").unwrap_or(self.playhead), num("duration").unwrap_or(4.0), num("strength").unwrap_or(1.0));
                let cid = self.mutate_project(|p| p.add_effect_clip(&id, &label, Some(dur), Some(start), Some(st))).flatten().ok_or("No se pudo añadir el efecto")?;
                self.editor.select(Some(cid.clone()));
                self.save_current();
                Ok(json!({"ok": true, "clip_id": cid}))
            }
            "set_clip_effect" => {
                self.need_project()?;
                let cid = req_str(a, "clip_id")?.to_string();
                let eid = str_arg(a, "effect_id").map(str::to_string);
                if let Some(e) = &eid {
                    if crate::fx_library::by_id(e).is_none() {
                        return Err(format!("Efecto de biblioteca desconocido «{e}» (mira list_effects)"));
                    }
                }
                let params = a.get("params").cloned().unwrap_or(Value::Null);
                self.mcp_clip(&cid)?;
                self.mutate_project(|p| p.update_clip(&cid, json!({"effect": eid, "effectParams": params})));
                self.save_current();
                Ok(json!({"ok": true}))
            }
            "add_track" => {
                self.need_project()?;
                let kind = match req_str(a, "kind")? {
                    "video" => cupcraft_core::TrackType::Video,
                    "audio" => cupcraft_core::TrackType::Audio,
                    "text" => cupcraft_core::TrackType::Text,
                    "overlay" => cupcraft_core::TrackType::Overlay,
                    _ => return Err("«kind» debe ser video, audio, text u overlay".into()),
                };
                let nm = str_arg(a, "name").map(str::to_string);
                let id = self
                    .mutate_project(|p| {
                        let id = p.add_track(kind);
                        if let (Some(n), Some(t)) = (nm, p.tracks.iter_mut().find(|t| t.id == id)) {
                            t.name = n;
                        }
                        id
                    })
                    .ok_or("No se pudo añadir el carril")?;
                self.save_current();
                Ok(json!({"ok": true, "track_id": id}))
            }
            "remove_track" => {
                self.need_project()?;
                let tid = req_str(a, "track_id")?.to_string();
                let ok = self
                    .mutate_project(|p| match p.tracks.iter().position(|t| t.id == tid) {
                        Some(i) => {
                            p.tracks.remove(i);
                            true
                        }
                        None => false,
                    })
                    .unwrap_or(false);
                self.save_current();
                if ok { Ok(json!({"ok": true})) } else { Err(format!("No existe la pista «{tid}»")) }
            }
            "set_track" => {
                self.need_project()?;
                let tid = req_str(a, "track_id")?.to_string();
                let (nm, mu, hi, lo, mv) = (
                    str_arg(a, "name").map(str::to_string),
                    a.get("muted").and_then(Value::as_bool),
                    a.get("hidden").and_then(Value::as_bool),
                    a.get("locked").and_then(Value::as_bool),
                    num("move"),
                );
                let ok = self
                    .mutate_project(|p| {
                        let Some(i) = p.tracks.iter().position(|t| t.id == tid) else { return false };
                        let n_tracks = p.tracks.len();
                        let t = &mut p.tracks[i];
                        if let Some(n) = nm {
                            t.name = n;
                        }
                        if let Some(v) = mu {
                            t.muted = v;
                        }
                        if let Some(v) = hi {
                            t.hidden = v;
                        }
                        if let Some(v) = lo {
                            t.locked = v;
                        }
                        if let Some(m) = mv {
                            let j = if m < 0.0 { i.saturating_sub(1) } else { (i + 1).min(n_tracks - 1) };
                            p.tracks.swap(i, j);
                        }
                        true
                    })
                    .unwrap_or(false);
                self.save_current();
                if ok { Ok(json!({"ok": true})) } else { Err(format!("No existe la pista «{tid}»")) }
            }
            "set_chroma_key" => {
                self.need_project()?;
                let cid = req_str(a, "clip_id")?.to_string();
                let cur = self.mcp_clip(&cid)?;
                let mut ck = cur
                    .get("chromaKey")
                    .cloned()
                    .filter(Value::is_object)
                    .unwrap_or_else(|| json!({"color": "#00ff00", "strength": 40, "shadow": 20, "feather": 20, "cleanup": 20}));
                for k in ["color", "strength", "shadow", "feather", "cleanup"] {
                    if let Some(v) = a.get(k) {
                        ck[k] = v.clone();
                    }
                }
                ck["active"] = json!(a.get("active").and_then(Value::as_bool).unwrap_or(false));
                self.mutate_project(|p| p.update_clip(&cid, json!({"chromaKey": ck})));
                self.save_current();
                self.mcp_clip(&cid)
            }
            "remove_background" => {
                self.need_project()?;
                let cid = req_str(a, "clip_id")?.to_string();
                self.mcp_clip(&cid)?;
                let on = a.get("enabled").and_then(Value::as_bool).unwrap_or(true);
                let mut patch = json!({"autoCutout": on});
                if let Some(c) = str_arg(a, "color") {
                    patch["autoCutoutBgColor"] = json!(c);
                }
                self.mutate_project(|p| p.update_clip(&cid, patch));
                self.save_current();
                self.mcp_clip(&cid)
            }
            "set_speed" => {
                self.need_project()?;
                let cid = req_str(a, "clip_id")?.to_string();
                self.mcp_clip(&cid)?;
                let mut patch = json!({});
                if let Some(v) = num("speed") {
                    patch["speed"] = json!(v.clamp(0.1, 10.0));
                }
                if let Some(c) = str_arg(a, "curve") {
                    patch["speedCurve"] = json!(c);
                }
                if let Some(c) = str_arg(a, "fx") {
                    patch["speedFx"] = json!(c);
                }
                self.mutate_project(|p| p.update_clip(&cid, patch));
                self.save_current();
                self.mcp_clip(&cid)
            }
            "set_clip_switch" => {
                self.need_project()?;
                let cid = req_str(a, "clip_id")?.to_string();
                self.mcp_clip(&cid)?;
                let sw = req_str(a, "switch")?;
                const OK: [&str; 15] = [
                    "aiRemove", "enhanceQuality", "aiExpand", "denoise", "stabilize", "opticalFlow", "lighting", "autoFrame",
                    "flickerRemove", "aiMotion", "cameraTracking", "blurMotion", "aiRemix", "eyeContact", "lipSync",
                ];
                if !OK.contains(&sw) {
                    return Err(format!("Ajuste desconocido «{sw}»"));
                }
                let on = a.get("enabled").and_then(Value::as_bool).ok_or("Falta «enabled»")?;
                self.mutate_project(|p| p.update_clip(&cid, json!({ sw: on })));
                self.save_current();
                self.mcp_clip(&cid)
            }
            "get_clip" => self.mcp_clip(req_str(a, "clip_id")?),
            "update_clip" => {
                self.need_project()?;
                let cid = req_str(a, "clip_id")?.to_string();
                self.mcp_clip(&cid)?;
                let patch = a.get("patch").cloned().filter(Value::is_object).ok_or("«patch» debe ser un objeto")?;
                self.mutate_project(|p| p.update_clip(&cid, patch));
                self.save_current();
                self.mcp_clip(&cid)
            }
            "split" => {
                self.need_project()?;
                let t = num("time").unwrap_or(self.playhead);
                let only = str_arg(a, "clip_id").map(str::to_string);
                let n = self.mutate_project(|p| p.split_at(t, only.as_deref())).unwrap_or(0);
                self.save_current();
                Ok(json!({"ok": n > 0, "clips_split": n}))
            }
            "delete_clip" => {
                self.need_project()?;
                let cid = req_str(a, "clip_id")?.to_string();
                let ok = self.mutate_project(|p| p.remove_clip(&cid)).unwrap_or(false);
                self.save_current();
                if ok { Ok(json!({"ok": true})) } else { Err(format!("No existe el clip «{cid}»")) }
            }
            "duplicate_clip" => {
                self.need_project()?;
                let cid = req_str(a, "clip_id")?.to_string();
                let id = self.mutate_project(|p| p.duplicate_clip(&cid)).flatten().ok_or_else(|| format!("No existe el clip «{cid}»"))?;
                self.save_current();
                Ok(json!({"ok": true, "clip_id": id}))
            }
            "move_clip" => {
                self.need_project()?;
                let cid = req_str(a, "clip_id")?.to_string();
                self.mcp_clip(&cid)?;
                let tr = str_arg(a, "track_id").map(str::to_string);
                self.mutate_project(|p| p.move_clip(&cid, num("start"), tr.as_deref()));
                self.save_current();
                self.mcp_clip(&cid)
            }
            "trim_clip" => {
                self.need_project()?;
                let cid = req_str(a, "clip_id")?.to_string();
                self.mcp_clip(&cid)?;
                let edge = match req_str(a, "edge")? {
                    "left" => TrimEdge::Left,
                    "right" => TrimEdge::Right,
                    _ => return Err("«edge» debe ser left o right".into()),
                };
                let delta = num("delta").ok_or("Falta «delta»")?;
                self.mutate_project(|p| p.trim_clip(&cid, edge, delta, None));
                self.save_current();
                self.mcp_clip(&cid)
            }
            "select_clip" => {
                self.need_project()?;
                self.editor.select(str_arg(a, "clip_id").map(str::to_string));
                Ok(json!({"ok": true}))
            }
            "seek" => {
                self.need_project()?;
                self.seek(num("time").ok_or("Falta «time»")?);
                Ok(json!({"ok": true, "playhead": self.playhead}))
            }
            "play" | "pause" => {
                self.need_project()?;
                if self.playing != (name == "play") {
                    self.toggle_play();
                }
                Ok(json!({"ok": true, "playing": self.playing}))
            }
            "set_tool" => {
                self.tool_mode = match req_str(a, "tool")? {
                    "split" => ToolMode::Split,
                    "select" => ToolMode::Select,
                    _ => return Err("«tool» debe ser select o split".into()),
                };
                Ok(json!({"ok": true}))
            }
            "undo" | "redo" => {
                self.need_project()?;
                let ok = if name == "undo" { self.editor.undo() } else { self.editor.redo() };
                self.sync_engine();
                self.save_current();
                Ok(json!({"ok": ok}))
            }
            "save" => {
                self.need_project()?;
                self.save_current();
                Ok(json!({"ok": true}))
            }
            _ => Err(format!("Herramienta desconocida «{name}»")),
        }
    }
}

#[allow(dead_code)]
fn _kinds(_: ClipKind) {}
