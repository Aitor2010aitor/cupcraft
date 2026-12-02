//! Voz con IA y clonación de voz mediante Chatterbox (MIT, 100 % local).
//!
//! Chatterbox es un modelo de PyTorch, así que se instala en un entorno virtual
//! de Python propio (`<datos>/cupcraft/chatterbox/venv`), sin tocar el Python del
//! sistema ni pedir administrador. Cada generación lanza un script pequeño
//! (`tts.py`) que carga el modelo multilingüe y escribe un WAV.
//!
//! * `ready()`    — ¿está el entorno instalado?
//! * `install()`  — crea el venv y hace `pip install chatterbox-tts` (varios GB).
//! * `generate()` — texto (+ audio de referencia opcional para clonar) → WAV.

use cupcraft_media::ffmpeg::command;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Stdio;

const MARKER: &str = ".installed";

/// Idiomas del modelo multilingüe que ofrece la interfaz: (código, etiqueta).
pub const LANGS: &[(&str, &str)] = &[("es", "Español"), ("en", "English"), ("fr", "Français"), ("pt", "Português"), ("it", "Italiano"), ("de", "Deutsch")];

const SCRIPT: &str = r#"import sys, argparse
import torch
import torchaudio as ta

ap = argparse.ArgumentParser()
ap.add_argument("--text-file", required=True)
ap.add_argument("--out", required=True)
ap.add_argument("--lang", default="es")
ap.add_argument("--ref", default="")
ap.add_argument("--exaggeration", type=float, default=0.5)
ap.add_argument("--cfg", type=float, default=0.5)
a = ap.parse_args()

if torch.cuda.is_available():
    device = "cuda"
elif getattr(torch.backends, "mps", None) and torch.backends.mps.is_available():
    device = "mps"
else:
    device = "cpu"

if device != "cuda":
    _orig_load = torch.load
    torch.load = lambda *args, **kw: _orig_load(*args, **{**kw, "map_location": torch.device(device)})

from chatterbox.mtl_tts import ChatterboxMultilingualTTS

try:
    model = ChatterboxMultilingualTTS.from_pretrained(device=device, t3_model="v3")
except TypeError:
    model = ChatterboxMultilingualTTS.from_pretrained(device=device)

text = open(a.text_file, encoding="utf-8").read().strip()
kw = {"language_id": a.lang}
if a.ref:
    kw["audio_prompt_path"] = a.ref
try:
    wav = model.generate(text, exaggeration=a.exaggeration, cfg_weight=a.cfg, **kw)
except TypeError:
    wav = model.generate(text, **kw)
ta.save(a.out, wav.cpu(), model.sr)
"#;

pub fn dir() -> PathBuf {
    crate::app::app_dir().join("chatterbox")
}

fn venv_python(d: &Path) -> PathBuf {
    if cfg!(windows) {
        d.join("venv").join("Scripts").join("python.exe")
    } else {
        d.join("venv").join("bin").join("python")
    }
}

pub fn ready() -> bool {
    let d = dir();
    d.join(MARKER).is_file() && venv_python(&d).is_file() && d.join("tts.py").is_file()
}

/// Borra el entorno de Python y todo lo instalado (libera varios GB).
pub fn uninstall() -> Result<(), String> {
    let d = dir();
    if !d.exists() {
        return Ok(());
    }
    fs::remove_dir_all(&d).map_err(|e| format!("no se pudo eliminar {}: {e}", d.display()))
}

/// Busca un Python 3.10–3.12 (los que admite Chatterbox): (programa, argumentos previos).
fn find_python() -> Option<(String, Vec<&'static str>)> {
    let cands: Vec<(&str, Vec<&'static str>)> = if cfg!(windows) {
        vec![("py", vec!["-3.11"]), ("py", vec!["-3.12"]), ("py", vec!["-3.10"]), ("python", vec![])]
    } else {
        vec![("python3.11", vec![]), ("python3.12", vec![]), ("python3.10", vec![]), ("python3", vec![])]
    };
    for (prog, pre) in cands {
        let Ok(out) = command(prog).args(&pre).arg("--version").stdout(Stdio::piped()).stderr(Stdio::piped()).output() else { continue };
        if !out.status.success() {
            continue;
        }
        let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        let minor = text.split_whitespace().nth(1).and_then(|v| v.split('.').nth(1)).and_then(|m| m.parse::<u32>().ok());
        if matches!(minor, Some(10..=12)) {
            return Some((prog.to_string(), pre));
        }
    }
    None
}

fn tail(bytes: &[u8]) -> String {
    let s = String::from_utf8_lossy(bytes);
    let lines: Vec<&str> = s.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    lines[lines.len().saturating_sub(2)..].join(" | ")
}

/// Crea el entorno virtual e instala Chatterbox (descarga de varios GB).
pub fn install(progress: &dyn Fn(String, f32)) -> Result<(), String> {
    let d = dir();
    fs::create_dir_all(&d).map_err(|e| format!("no se pudo crear {}: {e}", d.display()))?;
    let _ = fs::remove_file(d.join(MARKER));
    let Some((prog, pre)) = find_python() else {
        return Err("hace falta Python 3.10, 3.11 o 3.12 (python.org); instálalo y vuelve a intentarlo".into());
    };
    let py = venv_python(&d);
    if !py.is_file() {
        progress("Creando entorno de Python…".into(), 0.05);
        let out = command(&prog).args(&pre).args(["-m", "venv"]).arg(d.join("venv")).stdout(Stdio::null()).stderr(Stdio::piped()).output().map_err(|e| format!("python: {e}"))?;
        if !out.status.success() {
            return Err(format!("no se pudo crear el entorno de Python: {}", tail(&out.stderr)));
        }
    }
    progress("Instalando Chatterbox (varios GB, puede tardar mucho)…".into(), 0.15);
    let errlog = d.join("pip-error.log");
    let err_file = fs::File::create(&errlog).map_err(|e| e.to_string())?;
    let mut child = command(&py)
        .args(["-m", "pip", "install", "--upgrade", "--progress-bar", "off", "pip", "setuptools<81", "chatterbox-tts"])
        .stdout(Stdio::piped())
        .stderr(Stdio::from(err_file))
        .spawn()
        .map_err(|e| format!("pip: {e}"))?;
    if let Some(out) = child.stdout.take() {
        use std::io::{BufRead, BufReader};
        let mut n = 0u32;
        for line in BufReader::new(out).lines().map_while(Result::ok) {
            let l = line.trim();
            let what = l.strip_prefix("Collecting ").or_else(|| l.strip_prefix("Downloading "));
            if let Some(w) = what {
                n += 1;
                // Las descargas (torch es lo más grande) ocupan del 15 % al 85 %.
                let p = 0.15 + 0.7 * (1.0 - (-(n as f32) / 25.0).exp());
                progress(format!("Descargando: {}", w.split_whitespace().next().unwrap_or(w)), p);
            } else if l.starts_with("Installing collected packages") {
                progress("Instalando paquetes (puede tardar unos minutos)…".into(), 0.9);
            }
        }
    }
    let ok = child.wait().map(|s| s.success()).unwrap_or(false);
    if !ok {
        let e = fs::read(&errlog).map(|b| tail(&b)).unwrap_or_default();
        return Err(format!("pip no pudo instalar Chatterbox: {e}"));
    }
    let _ = fs::remove_file(&errlog);
    progress("Comprobando la instalación…".into(), 0.95);
    fs::write(d.join("tts.py"), SCRIPT).map_err(|e| e.to_string())?;
    // Comprobación rápida de que se importa.
    let chk = command(&py).args(["-c", "import chatterbox.mtl_tts"]).stdout(Stdio::null()).stderr(Stdio::piped()).output().map_err(|e| format!("python: {e}"))?;
    if !chk.status.success() {
        return Err(format!("Chatterbox se instaló pero no se puede importar: {}", tail(&chk.stderr)));
    }
    fs::write(d.join(MARKER), "ok").map_err(|e| e.to_string())?;
    progress("Listo".into(), 1.0);
    Ok(())
}

/// Genera el audio. `reference` (opcional) es un clip de unos 10 s de la voz a clonar.
pub fn generate(text: &str, lang: &str, reference: Option<&Path>, exaggeration: f32, cfg: f32) -> Result<Vec<u8>, String> {
    if !ready() {
        return Err("Chatterbox no está instalado".into());
    }
    let d = dir();
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|t| t.as_nanos()).unwrap_or(0);
    let txt = std::env::temp_dir().join(format!("cupcraft-cb-{stamp}.txt"));
    let wav = std::env::temp_dir().join(format!("cupcraft-cb-{stamp}.wav"));
    fs::write(&txt, text).map_err(|e| e.to_string())?;
    let mut cmd = command(venv_python(&d));
    cmd.arg(d.join("tts.py")).arg("--text-file").arg(&txt).arg("--out").arg(&wav).args(["--lang", lang]);
    cmd.args(["--exaggeration", &format!("{exaggeration:.2}"), "--cfg", &format!("{cfg:.2}")]);
    if let Some(r) = reference {
        cmd.arg("--ref").arg(r);
    }
    let out = cmd.stdout(Stdio::null()).stderr(Stdio::piped()).output().map_err(|e| format!("python: {e}"));
    let _ = fs::remove_file(&txt);
    let out = out?;
    if !out.status.success() || !wav.is_file() {
        let _ = fs::remove_file(&wav);
        return Err(format!("Chatterbox falló: {}", tail(&out.stderr)));
    }
    let bytes = fs::read(&wav).map_err(|e| e.to_string());
    let _ = fs::remove_file(&wav);
    bytes
}
