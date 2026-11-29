//! Importador de CapCut del servidor: reutiliza el crate `cupcraft-capcut` (una sola copia
//! del lector de borradores para la app y para las rutas `/api/capcut/*`).

pub use cupcraft_capcut::*;
