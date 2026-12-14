<div align="center">

<img src="../../rust/crates/cupcraft-app/src/logo.png" width="96" alt="cupcraft logo">

# cupcraft

**Un editor de vídeo de escritorio rápido, local y nativo. 100 % Rust.**

[![English](https://img.shields.io/badge/English-2d2d2d?style=for-the-badge)](../../README.md)
[![Español](https://img.shields.io/badge/Espa%C3%B1ol-0a84ff?style=for-the-badge)](README.es.md)
[![Français](https://img.shields.io/badge/Fran%C3%A7ais-2d2d2d?style=for-the-badge)](README.fr.md)
[![中文](https://img.shields.io/badge/%E4%B8%AD%E6%96%87-2d2d2d?style=for-the-badge)](README.zh-CN.md)
[![Português](https://img.shields.io/badge/Portugu%C3%AAs-2d2d2d?style=for-the-badge)](README.pt-BR.md)
[![Deutsch](https://img.shields.io/badge/Deutsch-2d2d2d?style=for-the-badge)](README.de.md)
[![日本語](https://img.shields.io/badge/%E6%97%A5%E6%9C%AC%E8%AA%9E-2d2d2d?style=for-the-badge)](README.ja.md)
[![Русский](https://img.shields.io/badge/%D0%A0%D1%83%D1%81%D1%81%D0%BA%D0%B8%D0%B9-2d2d2d?style=for-the-badge)](README.ru.md)

[![Latest release](https://img.shields.io/github/v/release/Aitor2010aitor/cupcraft?style=flat-square&color=00c1cd)](https://github.com/Aitor2010aitor/cupcraft/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-green?style=flat-square)](../../LICENSE)
![Rust](https://img.shields.io/badge/Rust-egui%20%2B%20wgpu-orange?style=flat-square)
![Platforms](https://img.shields.io/badge/Windows%20%C2%B7%20macOS%20%C2%B7%20Linux-lightgrey?style=flat-square)

</div>

cupcraft es un editor de vídeo de escritorio inspirado en el flujo de trabajo y la interfaz oscura de CapCut. Es un único ejecutable nativo: sin Electron, sin WebView, sin Node.js y sin servidor. Todo se ejecuta en tu equipo.

> [!NOTE]
> cupcraft es una implementación original. No incluye binarios, logotipos, tipografías ni recursos propietarios de CapCut, y no está afiliado ni respaldado por ByteDance.

## ✨ Funciones

- **Línea de tiempo multipista** — vídeo, audio, texto, stickers, efectos y filtros. Dividir, recortar, duplicar, imán, fotogramas clave y 80 pasos de deshacer/rehacer.
- **Composición en GPU** — shaders `wgpu` para efectos, filtros LUT, ajustes y transiciones, con reserva en CPU.
- **Filtros, efectos y transiciones** — 476 filtros en 38 categorías, 479 transiciones nuevas y efectos combinados, 3D y de movimiento, con vista previa animada.
- **Texto y stickers** — 249 estilos de texto, 150 estilos de subtítulos, fuentes del sistema e importadas, más de 2.000 stickers y animaciones de clip.
- **Audio** — mezcla multipista en tiempo real con fundidos, formas de onda y voz sintética local.
- **IA local** — eliminación de fondo (ONNX) y subtítulos automáticos (Whisper), todo en tu ordenador.
- **Exportación** — MP4 (H.264 / H.265) y WebM (VP9) con FFmpeg, usando codificadores por hardware (NVENC, QSV, AMF) si hay.
- **Importar CapCut** — lee borradores de CapCut (solo lectura) y los convierte en proyectos de cupcraft.
- **Proyectos seguros** — guardado automático en una base SQLite local; al cerrar la app te pregunta si quieres guardar.
- **Se actualiza solo** — las nuevas versiones publicadas en GitHub se ofrecen dentro de la app.
- **Privado** — sin cuenta, sin nube, sin telemetría. El único tráfico de red es la comprobación de actualizaciones y las descargas que tú inicies.

## 🆕 Novedades de la v0.4.12.22

- **476 filtros en 38 categorías**: antes eran 130. Los looks antiguos también se han reajustado, así que pueden verse un poco distintos en proyectos existentes. Ahora hay barra lateral de categorías, miniaturas de muestra y una vista previa grande de antes y después al pasar el ratón.
- **Efectos nuevos**: 96 efectos combinados listos para usar en 12 grupos, además de nuevos efectos 3D y de movimiento, todos con vista previa animada.
- **Texto**: 249 estilos, 102 efectos de texto, 51 burbujas y 41 plantillas, con un dibujado más nítido y vistas previas animadas.
- **Subtítulos**: 150 estilos y 30 modos de animación palabra por palabra.
- **Línea de tiempo**: pista principal rehecha con imán (activado por defecto: cierra los huecos entre los clips de la pista principal y se apaga con su botón), fotogramas reales en los clips, capa nueva al arrastrar un clip por encima de la pista superior e iconos más claros.
- **Arreglado**: el panel izquierdo ya no se ensancha al seleccionar un vídeo, los nombres largos se cortan con puntos suspensivos y los filtros se aplican al clip que está bajo el cursor cuando hay un audio seleccionado.
- Todo es original de cupcraft: no se usan filtros, shaders ni portadas de terceros.

## 🆕 Novedades de la v0.4.12.21

- **479 transiciones nuevas**: una gran biblioteca de transiciones originales por GPU, ordenadas en categorías. Pasa el ratón por encima para verlas animadas antes de aplicarlas y búscalas por nombre o categoría.
- **Duración de la transición**: cada una trae su duración recomendada, el control llega hasta 3 segundos y al moverlo cambia la transición ya aplicada al clip.
- **Mejor importación de CapCut**: las transiciones de los borradores se emparejan por nombre con su equivalente en cupcraft.
- **El orden de las capas sigue a las pistas**: la pista más alta se dibuja delante y el texto queda siempre encima. Si en un proyecto antiguo los stickers debían ir delante, súbelos a una pista superior.

## Versiones anteriores

- **0.4.12.20**: los proyectos nuevos y vacíos ya no se quedan guardados al cerrar sin guardar.
- **0.4.12.19**: vista previa grande y animada al pasar el ratón por un efecto.
- **0.4.12.18**: formas con puntos editables, medidor de decibelios, más atajos de teclado, tus propios filtros, biblioteca personal y favoritos, efectos de sonido y 10 pistas de música sin derechos.
- **0.4.12.16**: más de 2.000 stickers y stickers propios.
- **0.4.12.13 a 0.4.12.15**: texto a voz en macOS y Linux, voces integradas de macOS y clonación de voz opcional con Chatterbox.
- **0.4.12.5 a 0.4.12.11**: FFmpeg incluido en los instaladores, curvas de velocidad, croma, control por IA y más estilos de subtítulos, transiciones y efectos.

La lista completa está en el [README en inglés](../../README.md) y en la [página de Releases](https://github.com/Aitor2010aitor/cupcraft/releases).

## 📦 Descarga

Descarga la última versión desde la [**página de Releases**](https://github.com/Aitor2010aitor/cupcraft/releases/latest).

| Plataforma | Archivo | Notas |
|---|---|---|
| Windows (x64) | `cupcraft-setup-windows-x86_64.exe` | Instalador, sin permisos de administrador. |
| Windows (x64) | `cupcraft-windows-x86_64.exe` | Ejecutable portátil. |
| macOS (Apple Silicon) | `cupcraft-macos-aarch64.dmg` | Instalador con FFmpeg incluido. |
| macOS (Apple Silicon) | `cupcraft-macos-aarch64.tar.gz` | Portátil, sin FFmpeg. |
| macOS (Intel) | `cupcraft-macos-x86_64.dmg` | Instalador con FFmpeg incluido. |
| macOS (Intel) | `cupcraft-macos-x86_64.tar.gz` | Portátil, sin FFmpeg. |
| Linux (x64) | `cupcraft-linux-x86_64.deb` | Instalador para Debian / Ubuntu / Linux Mint (doble clic, o `sudo apt install ./cupcraft-linux-x86_64.deb`). Añade cupcraft al menú de aplicaciones. |
| Linux (x64) | `cupcraft-linux-x86_64.tar.gz` | Portátil: extrae y ejecuta `./cupcraft`. |

> [!WARNING]
> Las versiones de macOS y Linux son **experimentales**. Los borradores de CapCut solo se detectan automáticamente en Windows.

> [!IMPORTANT]
> Los binarios aún no están firmados. En Windows, SmartScreen puede mostrar un aviso (**Más información → Ejecutar de todos modos**). En macOS, quita la marca de cuarentena una vez:
> ```sh
> tar -xzf cupcraft-macos-*.tar.gz && xattr -dr com.apple.quarantine cupcraft
> ```

### FFmpeg

Los instaladores (`.exe` de Windows, `.dmg` de macOS y `.deb` de Linux) ya **incluyen FFmpeg**, así que no hace falta instalar nada más. Si usas el ejecutable portátil o el `.tar.gz`, cupcraft busca [FFmpeg](https://ffmpeg.org/download.html) junto al propio programa y después en tu `PATH`.

## 🔄 Actualizaciones

Cuando publicas una nueva release, cupcraft la detecta al arrancar y muestra una tarjeta con **Actualizar ahora / Más tarde**. La descarga se verifica con SHA-256, se reemplaza el ejecutable, se guarda tu proyecto y la app se reinicia.

> [!TIP]
> Funciona sin la API de GitHub y sin tokens: la app solo lee archivos públicos de la última release. Detalles en [docs/RELEASING.md](../RELEASING.md).

## 🛠️ Compilar desde el código

```sh
git clone https://github.com/Aitor2010aitor/cupcraft.git
cd cupcraft/rust
cargo build --release -p cupcraft-app
```

El binario se crea en `rust/target/release/cupcraft-app`. En Windows también puedes hacer doble clic en `compilar.bat`.

> [!NOTE]
> En Linux necesitas los paquetes de desarrollo `libasound2-dev`, `libgtk-3-dev`, `libxkbcommon-dev`, `libwayland-dev`, `libssl-dev` y `pkg-config`.

## 🗂️ ¿Dónde están mis datos?

| OS | |
|---|---|
| Windows | `%LOCALAPPDATA%\cupcraft` |
| macOS | `~/Library/Application Support/cupcraft` |
| Linux | `~/.local/share/cupcraft` |

## 🧱 Arquitectura

Un workspace de Rust dividido en crates pequeños (`cupcraft-core`, `-persist`, `-render`, `-media`, `-audio`, `-capcut`, `-tts`, `-bridge` y el binario `-app`). Consulta [docs/ARCHITECTURE.md](../ARCHITECTURE.md).

## 🤝 Créditos

| | |
|---|---|
| [**AITOR2010**](https://github.com/Aitor2010aitor) | Creador y mantenedor |
| [**Claude**](https://www.anthropic.com/claude) (Anthropic) | Coautor — programador en pareja con IA |

Emojis a color: [Twemoji Mozilla](https://github.com/mozilla/twemoji-colr) (gráficos © Twitter, Inc. y otros colaboradores, con licencia CC-BY 4.0).

## 📄 Licencia

[Licencia MIT](../../LICENSE) © 2026 AITOR2010
