<div align="center">

<img src="../../rust/crates/cupcraft-app/src/logo.png" width="96" alt="cupcraft logo">

# cupcraft

**Ein schneller, lokaler, nativer Desktop-Videoeditor. Zu 100 % in Rust geschrieben.**

[![English](https://img.shields.io/badge/English-2d2d2d?style=for-the-badge)](../../README.md)
[![Español](https://img.shields.io/badge/Espa%C3%B1ol-2d2d2d?style=for-the-badge)](README.es.md)
[![Français](https://img.shields.io/badge/Fran%C3%A7ais-2d2d2d?style=for-the-badge)](README.fr.md)
[![中文](https://img.shields.io/badge/%E4%B8%AD%E6%96%87-2d2d2d?style=for-the-badge)](README.zh-CN.md)
[![Português](https://img.shields.io/badge/Portugu%C3%AAs-2d2d2d?style=for-the-badge)](README.pt-BR.md)
[![Deutsch](https://img.shields.io/badge/Deutsch-0a84ff?style=for-the-badge)](README.de.md)
[![日本語](https://img.shields.io/badge/%E6%97%A5%E6%9C%AC%E8%AA%9E-2d2d2d?style=for-the-badge)](README.ja.md)
[![Русский](https://img.shields.io/badge/%D0%A0%D1%83%D1%81%D1%81%D0%BA%D0%B8%D0%B9-2d2d2d?style=for-the-badge)](README.ru.md)

[![Latest release](https://img.shields.io/github/v/release/Aitor2010aitor/cupcraft?style=flat-square&color=00c1cd)](https://github.com/Aitor2010aitor/cupcraft/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-green?style=flat-square)](../../LICENSE)
![Rust](https://img.shields.io/badge/Rust-egui%20%2B%20wgpu-orange?style=flat-square)
![Platforms](https://img.shields.io/badge/Windows%20%C2%B7%20macOS%20%C2%B7%20Linux-lightgrey?style=flat-square)

</div>

cupcraft ist ein Desktop-Videoeditor, inspiriert vom Arbeitsablauf und der dunklen Oberfläche von CapCut. Er besteht aus einer einzigen nativen ausführbaren Datei: kein Electron, kein WebView, kein Node.js, kein Server. Alles läuft auf Ihrem Rechner.

> [!NOTE]
> cupcraft ist eine eigenständige Implementierung. Es enthält keine Binärdateien, Logos, Schriften oder proprietären Ressourcen von CapCut und steht in keiner Verbindung zu ByteDance.

## ✨ Funktionen

- **Mehrspur-Timeline** — Video, Audio, Text, Sticker, Effekte und Filter. Teilen, Kürzen, Duplizieren, Einrasten, Keyframes und 80 Schritte Rückgängig/Wiederholen.
- **GPU-Compositing** — `wgpu`-Shader für Effekte, LUT-Filter, Anpassungen und Übergänge, mit CPU-Fallback.
- **Filter, Effekte und Übergänge** — 476 Filter in 38 Kategorien, 479 neue Übergänge sowie Kombi-, 3D- und Bewegungseffekte mit animierter Vorschau.
- **Text und Sticker** — 249 Textstile, 150 Untertitelstile, System- und importierte Schriften, mehr als 2.000 Sticker und Clip-Animationen.
- **Audio** — Echtzeit-Mehrspurmischung mit Überblendungen, Wellenformen und lokaler Sprachsynthese.
- **Lokale KI-Werkzeuge** — Hintergrundentfernung (ONNX) und automatische Untertitel (Whisper), direkt auf Ihrem Computer.
- **Export** — MP4 (H.264 / H.265) und WebM (VP9) über FFmpeg, mit Hardware-Encodern (NVENC, QSV, AMF), sofern vorhanden.
- **CapCut-Import** — liest CapCut-Entwürfe (nur lesend) und wandelt sie in cupcraft-Projekte um.
- **Sichere Projekte** — automatische Speicherung in einer lokalen SQLite-Datenbank; beim Schließen fragt die App, ob gespeichert werden soll.
- **Selbstaktualisierend** — neue, auf GitHub veröffentlichte Versionen werden direkt in der App angeboten.
- **Privat** — kein Konto, keine Cloud, keine Telemetrie. Der einzige Netzwerkverkehr sind die Update-Prüfung und Downloads, die Sie selbst starten.

## 🆕 Neu in v0.4.12.22

- **476 Filter in 38 Kategorien**, vorher waren es 130. Auch die alten Looks wurden neu abgestimmt und können in bestehenden Projekten etwas anders aussehen. Neu sind eine Seitenleiste mit Kategorien, Beispiel-Miniaturen und eine große Vorher-Nachher-Vorschau beim Überfahren mit der Maus.
- **Neue Effekte**: 96 fertige Kombi-Effekte in 12 Gruppen sowie neue 3D- und Bewegungseffekte, alle mit animierter Vorschau.
- **Text**: 249 Textstile, 102 Texteffekte, 51 Sprechblasen und 41 Vorlagen, mit schärferer Darstellung und animierten Vorschauen.
- **Untertitel**: 150 Stile und 30 Animationen Wort für Wort.
- **Timeline**: überarbeitete Hauptspur mit Magnet (standardmäßig an: er schließt Lücken zwischen den Clips der Hauptspur und lässt sich per Schaltfläche abschalten), echte Einzelbilder auf den Clips, neue Ebene durch Ziehen eines Clips über die oberste Spur und klarere Symbole.
- **Behoben**: Das linke Panel wird nicht mehr breiter, wenn ein Video ausgewählt ist, lange Beschriftungen werden mit Auslassungspunkten gekürzt, und Filter wirken auf den Clip unter dem Abspielkopf, wenn ein Audioclip ausgewählt ist.
- Alles stammt von cupcraft selbst: Es werden keine Filter, Shader oder Vorschaubilder Dritter verwendet.

## 🆕 Neu in v0.4.12.21

- **479 neue Übergänge**: eine große Bibliothek eigener GPU-Übergänge, nach Kategorien sortiert. Beim Überfahren mit der Maus sehen Sie sie animiert, und Sie können nach Name oder Kategorie suchen.
- **Dauer der Übergänge**: Jeder bringt eine empfohlene Dauer mit, der Regler reicht bis 3 Sekunden und ändert auch den bereits angewendeten Übergang.
- **Besserer CapCut-Import**: Übergänge aus Entwürfen werden über ihren Namen der Entsprechung in cupcraft zugeordnet.
- **Ebenen folgen den Spuren**: Die höhere Spur liegt vorn, Text bleibt immer ganz oben. Sollten Sticker in einem älteren Projekt vorn liegen, verschieben Sie sie auf eine höhere Spur.

## Frühere Versionen

- **0.4.12.20**: Neue, leere Projekte bleiben nicht mehr gespeichert, wenn Sie ohne Speichern schließen.
- **0.4.12.19**: große animierte Vorschau beim Überfahren eines Effekts.
- **0.4.12.18**: Formen mit bearbeitbaren Punkten, Dezibel-Anzeige, mehr Tastenkürzel, eigene Filter, persönliche Bibliothek und Favoriten, Soundeffekte und 10 lizenzfreie Musikstücke.
- **0.4.12.16**: mehr als 2.000 Sticker und eigene Sticker.
- **0.4.12.13 bis 0.4.12.15**: Sprachausgabe unter macOS und Linux, integrierte macOS-Stimmen und optionales Stimmenklonen mit Chatterbox.
- **0.4.12.5 bis 0.4.12.11**: FFmpeg in den Installern, Geschwindigkeitskurven, Chroma-Key, KI-Steuerung und mehr Untertitelstile, Übergänge und Effekte.

Die vollständige Liste steht im [englischen README](../../README.md) und auf der [Releases-Seite](https://github.com/Aitor2010aitor/cupcraft/releases).

## 📦 Download

Die neueste Version finden Sie auf der [**Releases-Seite**](https://github.com/Aitor2010aitor/cupcraft/releases/latest).

| Plattform | Datei | Hinweise |
|---|---|---|
| Windows (x64) | `cupcraft-setup-windows-x86_64.exe` | Installer, keine Administratorrechte nötig. |
| Windows (x64) | `cupcraft-windows-x86_64.exe` | Portable ausführbare Datei. |
| macOS (Apple Silicon) | `cupcraft-macos-aarch64.dmg` | Installer, FFmpeg enthalten. |
| macOS (Apple Silicon) | `cupcraft-macos-aarch64.tar.gz` | Portable Version, ohne FFmpeg. |
| macOS (Intel) | `cupcraft-macos-x86_64.dmg` | Installer, FFmpeg enthalten. |
| macOS (Intel) | `cupcraft-macos-x86_64.tar.gz` | Portable Version, ohne FFmpeg. |
| Linux (x64) | `cupcraft-linux-x86_64.deb` | Installer für Debian / Ubuntu / Linux Mint (Doppelklick oder `sudo apt install ./cupcraft-linux-x86_64.deb`). Fügt cupcraft dem App-Menü hinzu. |
| Linux (x64) | `cupcraft-linux-x86_64.tar.gz` | Portable: entpacken und `./cupcraft` ausführen. |

> [!WARNING]
> Die macOS- und Linux-Builds sind **experimentell**. CapCut-Entwürfe werden nur unter Windows automatisch gefunden.

> [!IMPORTANT]
> Die Binärdateien sind noch nicht signiert. Unter Windows kann SmartScreen eine Warnung anzeigen (**Weitere Informationen → Trotzdem ausführen**). Unter macOS entfernen Sie einmalig das Quarantäne-Flag:
> ```sh
> tar -xzf cupcraft-macos-*.tar.gz && xattr -dr com.apple.quarantine cupcraft
> ```

### FFmpeg

Die Installer (Windows `.exe`, macOS `.dmg`, Linux `.deb`) **enthalten FFmpeg bereits**, es muss nichts weiter installiert werden. Bei der portablen ausführbaren Datei oder dem `.tar.gz` sucht cupcraft [FFmpeg](https://ffmpeg.org/download.html) zuerst neben dem Programm und dann im `PATH`.

## 🔄 Updates

Wenn Sie ein neues Release veröffentlichen, erkennt cupcraft es beim Start und zeigt eine Karte mit **Jetzt aktualisieren / Später**. Der Download wird per SHA-256 geprüft, die ausführbare Datei ersetzt, Ihr Projekt gespeichert und die App neu gestartet.

> [!TIP]
> Es funktioniert ohne GitHub-API und ohne Token: Die App liest nur öffentliche Dateien des neuesten Releases. Details in [docs/RELEASING.md](../RELEASING.md).

## 🛠️ Aus dem Quellcode bauen

```sh
git clone https://github.com/Aitor2010aitor/cupcraft.git
cd cupcraft/rust
cargo build --release -p cupcraft-app
```

Die Binärdatei entsteht unter `rust/target/release/cupcraft-app`. Unter Windows genügt auch ein Doppelklick auf `compilar.bat`.

> [!NOTE]
> Unter Linux werden die Entwicklungspakete `libasound2-dev`, `libgtk-3-dev`, `libxkbcommon-dev`, `libwayland-dev`, `libssl-dev` und `pkg-config` benötigt.

## 🗂️ Wo liegen meine Daten?

| OS | |
|---|---|
| Windows | `%LOCALAPPDATA%\cupcraft` |
| macOS | `~/Library/Application Support/cupcraft` |
| Linux | `~/.local/share/cupcraft` |

## 🧱 Architektur

Ein Rust-Workspace, aufgeteilt in kleine Crates (`cupcraft-core`, `-persist`, `-render`, `-media`, `-audio`, `-capcut`, `-tts`, `-bridge` und das Binary `-app`). Siehe [docs/ARCHITECTURE.md](../ARCHITECTURE.md).

## 🤝 Mitwirkende

| | |
|---|---|
| [**AITOR2010**](https://github.com/Aitor2010aitor) | Entwickler und Maintainer |
| [**Claude**](https://www.anthropic.com/claude) (Anthropic) | Co-Autor — KI-Pair-Programmer |

Farb-Emojis: [Twemoji Mozilla](https://github.com/mozilla/twemoji-colr) (Grafiken © Twitter, Inc. und weitere Mitwirkende, lizenziert unter CC-BY 4.0).

## 📄 Lizenz

[MIT-Lizenz](../../LICENSE) © 2026 AITOR2010
