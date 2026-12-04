//! Efectos de sonido del usuario: archivos de audio en
//! `<carpeta de datos>/sfx/<Categoría>/`. Cada subcarpeta es una categoría y
//! los sueltos en la raíz van a «Otros». No se incluyen en el programa: viven
//! solo en el equipo del usuario.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub const EXTS: &[&str] = &["mp3", "wav", "ogg", "oga", "opus", "m4a", "aac", "flac"];
const OTHERS: &str = "Otros";
const MINE: &str = "Mis efectos";

#[derive(Clone, Debug)]
pub struct Sfx {
    pub cat: String,
    pub name: String,
    pub path: PathBuf,
}

static CACHE: Mutex<Option<Vec<Sfx>>> = Mutex::new(None);

pub fn dir() -> PathBuf {
    crate::app::app_dir().join("sfx")
}

fn is_audio(p: &Path) -> bool {
    p.extension().and_then(|e| e.to_str()).is_some_and(|e| EXTS.contains(&e.to_ascii_lowercase().as_str()))
}

fn stem(p: &Path) -> String {
    p.file_stem().and_then(|s| s.to_str()).unwrap_or("Efecto").to_string()
}

fn sorted_entries(d: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(d).map(|r| r.flatten().map(|e| e.path()).collect()).unwrap_or_default();
    v.sort_by_key(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase()));
    v
}

/// Lee la carpeta de nuevo (tras importar o copiar archivos a mano).
pub fn scan(root: &Path) -> Vec<Sfx> {
    let mut out = Vec::new();
    for p in sorted_entries(root) {
        if p.is_dir() {
            let cat = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            for f in sorted_entries(&p) {
                if f.is_file() && is_audio(&f) {
                    out.push(Sfx { cat: cat.clone(), name: stem(&f), path: f });
                }
            }
        } else if is_audio(&p) {
            out.push(Sfx { cat: OTHERS.into(), name: stem(&p), path: p });
        }
    }
    out
}

pub fn reload() {
    let list = scan(&dir());
    *CACHE.lock().unwrap_or_else(|e| e.into_inner()) = Some(list);
}

pub fn all() -> Vec<Sfx> {
    let mut g = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    g.get_or_insert_with(|| scan(&dir())).clone()
}

/// Categorías en orden alfabético, con «Otros» al final.
pub fn categories(list: &[Sfx]) -> Vec<String> {
    let mut cats: Vec<String> = Vec::new();
    for s in list {
        if !cats.contains(&s.cat) {
            cats.push(s.cat.clone());
        }
    }
    cats.sort_by_key(|c| (c == OTHERS, c.to_lowercase()));
    cats
}

pub fn matches(s: &Sfx, q: &str) -> bool {
    q.is_empty() || s.name.to_lowercase().contains(q) || s.cat.to_lowercase().contains(q)
}

/// Copia audios elegidos por el usuario a la categoría «Mis efectos».
pub fn import(files: &[PathBuf]) -> std::io::Result<usize> {
    let d = dir().join(MINE);
    std::fs::create_dir_all(&d)?;
    let mut n = 0;
    for f in files.iter().filter(|f| is_audio(f)) {
        if let Some(name) = f.file_name() {
            std::fs::copy(f, d.join(name))?;
            n += 1;
        }
    }
    reload();
    Ok(n)
}

pub fn open_dir() {
    let d = dir();
    let _ = std::fs::create_dir_all(&d);
    #[cfg(target_os = "windows")]
    let cmd = "explorer";
    #[cfg(target_os = "macos")]
    let cmd = "open";
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let cmd = "xdg-open";
    let _ = std::process::Command::new(cmd).arg(d).spawn();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subcarpetas_son_categorias_y_sueltos_van_a_otros() {
        let root = std::env::temp_dir().join(format!("cupcraft-sfx-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("Memes")).unwrap();
        std::fs::write(root.join("Memes").join("Bruh.mp3"), b"x").unwrap();
        std::fs::write(root.join("Memes").join("leeme.txt"), b"x").unwrap();
        std::fs::write(root.join("Pop.WAV"), b"x").unwrap();
        let list = scan(&root);
        assert_eq!(list.len(), 2);
        assert_eq!(categories(&list), vec!["Memes".to_string(), "Otros".to_string()]);
        assert!(list.iter().any(|s| s.cat == "Memes" && s.name == "Bruh"));
        assert!(matches(&list[0], "bru"));
        let _ = std::fs::remove_dir_all(&root);
    }
}
