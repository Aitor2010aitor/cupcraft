//! Biblioteca personal del usuario: fotos, videos y audios en
//! `<carpeta de datos>/library/`, compartidos entre todos los proyectos, más
//! una lista de favoritos (`favorites.json`, nombres de archivo de la biblioteca).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const VIDEO: &[&str] = &["mp4", "mov", "mkv", "webm", "avi", "m4v", "wmv"];
const IMAGE: &[&str] = &["png", "jpg", "jpeg", "webp", "gif", "bmp"];

#[derive(Clone, Debug)]
pub struct Item {
    /// Nombre del archivo (clave de favoritos).
    pub file: String,
    pub name: String,
    pub kind: &'static str,
    pub path: PathBuf,
}

static CACHE: Mutex<Option<Vec<Item>>> = Mutex::new(None);
static FAVS: Mutex<Option<BTreeSet<String>>> = Mutex::new(None);

pub fn dir() -> PathBuf {
    crate::app::app_dir().join("library")
}

fn favs_path() -> PathBuf {
    crate::app::app_dir().join("favorites.json")
}

pub fn kind_of(p: &Path) -> Option<&'static str> {
    let e = p.extension()?.to_str()?.to_ascii_lowercase();
    if VIDEO.contains(&e.as_str()) {
        Some("video")
    } else if IMAGE.contains(&e.as_str()) {
        Some("image")
    } else if crate::sfx_lib::EXTS.contains(&e.as_str()) {
        Some("audio")
    } else {
        None
    }
}

pub fn scan(root: &Path) -> Vec<Item> {
    let mut v: Vec<Item> = std::fs::read_dir(root)
        .map(|r| r.flatten().map(|e| e.path()).collect::<Vec<_>>())
        .unwrap_or_default()
        .into_iter()
        .filter(|p| p.is_file())
        .filter_map(|p| {
            let kind = kind_of(&p)?;
            let file = p.file_name()?.to_string_lossy().into_owned();
            let name = p.file_stem()?.to_string_lossy().into_owned();
            Some(Item { file, name, kind, path: p })
        })
        .collect();
    v.sort_by_key(|i| i.name.to_lowercase());
    v
}

pub fn reload() {
    *CACHE.lock().unwrap_or_else(|e| e.into_inner()) = Some(scan(&dir()));
}

pub fn all() -> Vec<Item> {
    CACHE.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(|| scan(&dir())).clone()
}

/// Nombre libre en la carpeta: «foto.png», «foto (2).png»…
fn free_name(d: &Path, file: &str) -> PathBuf {
    let p = Path::new(file);
    let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("archivo");
    let ext = p.extension().and_then(|s| s.to_str()).map(|e| format!(".{e}")).unwrap_or_default();
    let mut out = d.join(file);
    let mut n = 2;
    while out.exists() {
        out = d.join(format!("{stem} ({n}){ext}"));
        n += 1;
    }
    out
}

/// ¿Ya hay en la biblioteca un archivo con ese nombre y el mismo tamaño?
fn existing_copy(src: &Path, file: &str) -> Option<PathBuf> {
    let target = dir().join(file);
    let a = std::fs::metadata(src).ok()?.len();
    let b = std::fs::metadata(&target).ok()?.len();
    (a == b).then_some(target)
}

/// Copia un archivo a la biblioteca (con `file` como nombre) y devuelve el nombre final.
pub fn add_file(src: &Path, file: &str) -> std::io::Result<String> {
    let d = dir();
    std::fs::create_dir_all(&d)?;
    if let Some(p) = existing_copy(src, file) {
        return Ok(p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
    }
    let dest = free_name(&d, file);
    std::fs::copy(src, &dest)?;
    reload();
    Ok(dest.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default())
}

/// Importa archivos elegidos por el usuario; devuelve cuántos se copiaron.
pub fn import(files: &[PathBuf]) -> std::io::Result<usize> {
    let mut n = 0;
    for f in files.iter().filter(|f| kind_of(f).is_some()) {
        if let Some(name) = f.file_name() {
            add_file(f, &name.to_string_lossy())?;
            n += 1;
        }
    }
    reload();
    Ok(n)
}

/// Quita un archivo de la biblioteca (es una copia: el original no se toca).
pub fn remove(file: &str) -> std::io::Result<()> {
    std::fs::remove_file(dir().join(file))?;
    set_fav(file, false);
    reload();
    Ok(())
}

fn with_favs<R>(f: impl FnOnce(&mut BTreeSet<String>) -> R) -> R {
    let mut g = FAVS.lock().unwrap_or_else(|e| e.into_inner());
    let set = g.get_or_insert_with(|| {
        std::fs::read_to_string(favs_path()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    });
    f(set)
}

pub fn is_fav(file: &str) -> bool {
    with_favs(|s| s.contains(file))
}

pub fn set_fav(file: &str, on: bool) {
    with_favs(|s| {
        let changed = if on { s.insert(file.to_string()) } else { s.remove(file) };
        if changed {
            let _ = std::fs::create_dir_all(crate::app::app_dir());
            let _ = std::fs::write(favs_path(), serde_json::to_string_pretty(s).unwrap_or_default());
        }
    });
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
    fn scan_detects_kinds_and_free_names_do_not_overwrite() {
        let root = std::env::temp_dir().join(format!("cupcraft-lib-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        for f in ["a.MP4", "b.png", "c.mp3", "d.txt"] {
            std::fs::write(root.join(f), b"x").unwrap();
        }
        let list = scan(&root);
        assert_eq!(list.len(), 3);
        assert_eq!(list.iter().map(|i| i.kind).collect::<Vec<_>>(), vec!["video", "image", "audio"]);
        assert_eq!(free_name(&root, "b.png").file_name().unwrap(), "b (2).png");
        assert_eq!(free_name(&root, "z.png").file_name().unwrap(), "z.png");
        let _ = std::fs::remove_dir_all(&root);
    }
}
