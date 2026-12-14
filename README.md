<div align="center">

<img src="rust/crates/cupcraft-app/src/logo.png" width="96" alt="cupcraft logo">

# cupcraft

**A fast, local, native video editor for your desktop. Written 100% in Rust.**

[![English](https://img.shields.io/badge/English-0a84ff?style=for-the-badge)](README.md)
[![Español](https://img.shields.io/badge/Espa%C3%B1ol-2d2d2d?style=for-the-badge)](docs/i18n/README.es.md)
[![Français](https://img.shields.io/badge/Fran%C3%A7ais-2d2d2d?style=for-the-badge)](docs/i18n/README.fr.md)
[![中文](https://img.shields.io/badge/%E4%B8%AD%E6%96%87-2d2d2d?style=for-the-badge)](docs/i18n/README.zh-CN.md)
[![Português](https://img.shields.io/badge/Portugu%C3%AAs-2d2d2d?style=for-the-badge)](docs/i18n/README.pt-BR.md)
[![Deutsch](https://img.shields.io/badge/Deutsch-2d2d2d?style=for-the-badge)](docs/i18n/README.de.md)
[![日本語](https://img.shields.io/badge/%E6%97%A5%E6%9C%AC%E8%AA%9E-2d2d2d?style=for-the-badge)](docs/i18n/README.ja.md)
[![Русский](https://img.shields.io/badge/%D0%A0%D1%83%D1%81%D1%81%D0%BA%D0%B8%D0%B9-2d2d2d?style=for-the-badge)](docs/i18n/README.ru.md)

[![Latest release](https://img.shields.io/github/v/release/Aitor2010aitor/cupcraft?style=flat-square&color=00c1cd)](https://github.com/Aitor2010aitor/cupcraft/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-green?style=flat-square)](LICENSE)
![Rust](https://img.shields.io/badge/Rust-egui%20%2B%20wgpu-orange?style=flat-square)
![Platforms](https://img.shields.io/badge/Windows%20%C2%B7%20macOS%20%C2%B7%20Linux-lightgrey?style=flat-square)

</div>

cupcraft is a desktop video editor inspired by the workflow and dark interface of CapCut. It is a single native executable: no Electron, no WebView, no Node.js, no server. Everything runs on your machine.

> [!NOTE]
> cupcraft is an original implementation. It does not include binaries, logos, fonts or any proprietary assets from CapCut, and it is not affiliated with or endorsed by ByteDance.

## ✨ Features

- **Multitrack timeline** — video, audio, text, stickers, effects and filters. Split, trim, duplicate, snapping, keyframes and 80-step undo/redo.
- **GPU compositing** — `wgpu` shaders for effects, LUT filters, adjustments and transitions, with a CPU fallback.
- **Text and stickers** — text styles, system and imported fonts, animated stickers (GIF / WebP) and clip animations.
- **Audio** — real-time multitrack mixing with fades, waveforms and local text-to-speech.
- **Local AI tools** — background removal (ONNX) and automatic subtitles (Whisper), run on your computer.
- **Export** — MP4 (H.264 / H.265) and WebM (VP9) through FFmpeg, using hardware encoders (NVENC, QSV, AMF) when available.
- **CapCut import** — reads CapCut drafts (read-only) and converts them into cupcraft projects.
- **Safe projects** — projects are autosaved to a local SQLite database, and closing the app asks whether you want to save.
- **Self-updating** — new versions published on GitHub are offered inside the app.
- **Private** — no account, no cloud, no telemetry. The only network traffic is the update check and downloads you start yourself.

## 🆕 What's new in v0.4.12.22

- **476 filters in 38 categories**: up from 130. The old looks have been regraded too, so they may look a little different in existing projects. Filters now have a category sidebar, sample thumbnails and a large before/after preview when you hover over them.
- **New effects**: 96 ready-made combo effects in 12 groups, plus new 3D and motion effects, all with an animated preview.
- **Text**: 249 text styles, 102 text effects, 51 bubbles and 41 templates, with sharper rendering and animated previews.
- **Subtitles**: 150 caption styles and 30 word-by-word animation modes.
- **Timeline**: reworked main track with a magnet (on by default: it closes the gaps between the clips of the main track, and you can turn it off with its button), real frames on the clips, drag a clip above the top track to create a new layer, and clearer icons.
- **Fixed**: the left panel no longer gets wider when a video is selected, long labels are now cut with an ellipsis, and filters are applied to the clip under the playhead when an audio clip is selected.
- Everything is original to cupcraft: no third-party filters, shaders or covers are used.

## What's new in v0.4.12.21

- **479 new transitions**: the Transitions panel now has a large library of original GPU transitions, sorted into new categories. Hover over any of them to see it animated before applying it, and search by name or by category.
- **Transition duration**: each new transition comes with its own recommended duration, the slider now goes up to 3 seconds, and moving it changes the transition already applied to the selected clip.
- **Better CapCut import**: transitions in imported drafts are now matched by name with their cupcraft equivalent; before, many ended up as a similar but different one.
- **Layer order follows the tracks**: the track that is higher on the timeline is drawn in front, so a sticker placed on a track below the video stays behind it. Text always stays on top. If an older project relied on stickers always being in front, move them to a higher track.

## What's new in v0.4.12.20

- **Fixed: empty projects stayed saved**: if you created a project, added nothing and closed cupcraft (or went back to the home screen) without saving, it still showed up in the project list. Now new projects that are still empty are discarded, and empty leftovers from earlier sessions are cleaned up on startup.

## What's new in v0.4.12.19

- **Big effect preview on hover**: in the Effects panel (and in the clip's Effects tab), hovering over an effect now shows a large floating preview, animated in real time, so you can see what it does before applying it.

## What's new in v0.4.12.18

A big update inspired by CapCut's editing workflow:

- **Shapes**: rectangle, circle, triangle, line, arrow, star and polygon with editable points. Each shape has fill, border, corner radius and perspective, and its size can be animated with keyframes. Shapes are exported like any other layer.
- **Timeline and shortcuts**:
  - a stereo decibel meter next to the timeline;
  - the playhead snaps to clip edges, markers and the start (it can be turned off from the toolbar);
  - you can zoom the preview with the mouse wheel;
  - Ctrl+Shift+C / Ctrl+Shift+V copy and paste a clip's attributes (filter, adjustments, effect, mask, transform, animations, speed, volume) onto the selected clips;
  - Tab / Shift+Tab switch between resource panels;
  - Ctrl+E opens Export, Ctrl+N starts a new project, Ctrl+F toggles full screen, Ctrl+Alt+Q goes back to editing and Ctrl+Q quits.
- **My filters**: save the current clip's filter and adjustments as your own preset (the "Mine" tab in Filters) and reuse it in any project.
- **48 popular looks**: a new "Popular" filter category with looks such as Vivid HD, B&W Cinema, Dark 4K, Teal & Orange and Golden Hour, among others.
- **Christmas text templates**: 15 new text styles for Christmas and New Year.
- **More fonts**: the font picker has a "More fonts on DaFont" button and a "Refresh fonts" button, so a font you've just installed shows up without restarting.
- **Sound effects library**: import your own sound effects. Each subfolder of the `sfx` folder becomes a category, and the effects can be searched and added to the playhead with one click.
- **My library and favorites**: the Media panel has "Project", "My library" and "★ Favorites" tabs.
  - Photos, videos and audio saved to your library (the `library` folder inside the data folder) are available in every project.
  - Right-click any media to save it to your library or to add it to your favorites.
- **Royalty-free music**: 10 original tracks are built into the Audio panel: lo-fi, pop, ambient, epic, electronic, chiptune, corporate, hip hop, romantic and suspense. They are composed and synthesized by cupcraft itself, so you can use them on YouTube and social media without copyright claims. Each track is created the first time you use it and then kept in the `music` folder.

## What's new in v0.4.12.17

- **Copy and paste clips with the keyboard**: Ctrl+C, Ctrl+X and Ctrl+V now work on the timeline (before, they only worked from the right-click menu). The pasted clip goes to the playhead, on the same track if that spot is free, or on another track (a new one if needed) so it never covers another clip.
- **Fixed: Delete only removed one clip of a multiple selection**: the Delete / Backspace key and the right-click "Delete" now remove every selected clip, like the trash button, and one Ctrl+Z brings them all back.

## What's new in v0.4.12.16

- **Sticker library with 2,000+ stickers**: the Stickers panel now has image stickers (3D, animated GIFs, memes, text, arrows, speech bubbles and pixel art) in 18 ordered categories, plus the classic text emojis. Click one and it's added at the playhead on a free overlay track. Sources, all free licenses: [Microsoft Fluent Emoji](https://github.com/microsoft/fluentui-emoji) (MIT), [Google Noto Emoji Animation](https://googlefonts.github.io/noto-emoji-animation/) (CC BY 4.0), [OpenMoji](https://openmoji.org) (CC BY-SA 4.0), [Kenney Emotes Pack](https://kenney.nl/assets/emotes-pack) and [Tiny RPG Emoji Pack](https://opengameart.org/content/tiny-rpg-emoji-pack-i) (CC0), plus text memes, arrows and bubbles made for cupcraft. See `rust/crates/cupcraft-app/assets/stickers/LICENSES.md`.
- **My stickers**: import your own stickers and memes (PNG, animated GIF, WebP or JPG) with "Import my stickers", or drop them in the `stickers` folder inside the data folder. They show up in every project and in the search.
- **Animated effect preview**: hovering an effect layer in the Effects panel plays it live on the thumbnail.
- **Delete AI engines and voices**: Chatterbox, single Piper voices, the whole Piper engine and the Whisper captions model can now be deleted from the app (with a confirmation) to free disk space.
- **Data folder renamed to `cupcraft`**: the old `openCUP` folder is moved automatically the first time you open this version; nothing is lost. The captions engine is now installed in the data folder on every OS.

## What's new in v0.4.12.15

- **Chatterbox AI voice with voice cloning (optional)**: in Text → Text to speech you can now install [Chatterbox](https://github.com/resemble-ai/chatterbox) (MIT, runs 100% locally). It speaks Spanish, English, French, Portuguese, Italian and German, and can clone a voice from a ~10 s reference clip (only use voices you have the right to use). It needs Python 3.10–3.12 and downloads several GB (PyTorch + model) into its own environment; nothing is installed in your system Python. Voice styles still apply on top.

## What's new in v0.4.12.14

- **Text to speech works out of the box on macOS**: the voices built into macOS (Jorge, Mónica, Paulina, Diego…) now appear in the voice list with no download and no internet. Piper stays available as an optional download for more voices.
- **New voice styles**: "Viral announcer (TikTok)" and "Classic robot", next to the existing Loquendo-like styles.

## What's new in v0.4.12.13

- **Fixed: text to speech on macOS** — the Piper installer only supported Windows (it downloaded the Windows zip and tried to write next to the app, which is read-only on macOS, giving "Read-only file system"). Now it downloads the right Piper package for macOS (Intel/Apple Silicon) and Linux, and installs it in the user data folder (`~/Library/Application Support/cupcraft/piper` on macOS).
- **Bold / italic / underline in text export and preview**: the B / I / U style buttons now render in the preview and in exported video with any font (synthetic bold and italic), and the capitalize case works in export.

## What's new in v0.4.12.12

- **Fixed: no admin prompt when installing the captions engine on Linux** ([#7](https://github.com/Aitor2010aitor/cupcraft/issues/7)): the build only asked for administrator rights when cmake, make or g++ were missing, so a missing C compiler made cmake fail with no prompt. Now the C compiler is checked too, and if cmake still fails cupcraft asks for administrator rights, installs/repairs the build tools and retries. Fedora (dnf), Arch (pacman) and openSUSE (zypper) are supported besides Debian/Ubuntu, and the error message now shows cmake's real error.
- **Fixed: an image "duplicated" when moved on a clip with a single keyframe**: moving it at another moment created a second keyframe, so it slid from one place to the other. With only one keyframe, moving the layer now edits that keyframe.

## What's new in v0.4.12.11

- **16 new caption styles**: Viral (Hormozi), Yellow stroke, Impact, Bubble, Pink pill, Dark glass, Cinema, Documentary, Lime, Fire, Neon pink, Hard 3D, Comic, Handwritten, Typewriter and Gamer. Applying a style now also copies its font, case, italics, spacing, stroke, glow, shadow and background.
- **4 new karaoke modes**: Reveal (words appear one by one), Glow, Marker (highlighter under the active word) and Punch (the active word pops).
- **24 new transitions**: diamond, cross and circle-grid iris, box in, vertical barn door and blinds, checker, wave, zigzag, slash, pixel wipe, horizontal/vertical flip, bounce drop, squeeze, tilt, roll, elastic zoom, spiral, light leak, prism flash, bokeh burst, rainbow sweep and shutter.
- **16 new effects**: Night vision, Thermal camera, Infrared, Pop art, Cinema look, Light leak, Bokeh, Sparkle, CRT monitor, Pencil sketch, Film halation, Dreamy, Rain, Snow, Film dust and Fisheye.
- **Effects panel rebuilt**: every effect shows a real live preview (no more emojis), grouped in categories (All, Popular, CapCut style, Color, Blur, Distortion, Stylize, Noise...) with search, and the whole effect library is now available as layers.
- **Motion effects moved to Animation**: shake, oscillate, spin, pulse and the rest of the motion effects now live in the clip's Animation → Motion tab (next to In, Out and Combo), with a live preview on hover.
- **Fix: effect layers now work** on video, images, text and stickers. They were applied before the text was drawn (and sometimes under the video), so nothing changed. Effect layers also get their own inspector with Intensity and the effect's properties.

## What's new in v0.4.12.10

- **Fixed: you couldn't drag text (or other layers) in the preview**: on small text the resize/rotate handles covered almost the whole box, so a drag became a resize and a click did nothing. Handle grab areas now shrink on small boxes, side handles only appear on boxes big enough, and layers can be selected and moved even with effects, transitions, masks or chroma key active.

## What's new in v0.4.12.9

- **Fixed "the download is corrupt (SHA256 does not match)" when updating**: the updater now downloads the binary from the exact release it announced instead of `latest`, so publishing a new version while the app is open no longer breaks the update.

## What's new in v0.4.12.8

- **Text and emoji now render on Linux and macOS**: the preview and export no longer need Windows fonts. They use the system fonts (DejaVu, Liberation, Noto, Arial…) and a bundled colour emoji font (Twemoji by Mozilla, CC-BY 4.0), so stickers, emoji and text show up instead of a black preview.

## What's new in v0.4.12.7

- **FFmpeg bundled in the installers** — the Windows `.exe`, macOS `.dmg` and Linux `.deb` now include FFmpeg and FFprobe, so exporting works without installing anything else (fixes "FFmpeg not found" on Mac and Linux).

## What's new in v0.4.12.6

- **Better CapCut import** — validated against a real CapCut draft: entry/exit animations (with their duration), transitions between clips, position/scale/rotation/opacity keyframes, masks (shape, size, rounded corners, feather, invert), filters, video effects and text now come through.
- **Transitions** — CapCut transition names map to the types cupcraft already renders (push, slide, wipe, iris, barn, clock, split, blinds, glitch, pixelate, spin…).
- **Video effects** — mapped to the cupcraft effect library (blur, glow, glitch, swirl, ripple, mosaic, sepia, invert…). Effects with no equivalent show a warning instead of being dropped silently.

## 🆕 What's new in v0.4.12.5

- **AI control (MCP)** — cupcraft now runs a built-in MCP server on `127.0.0.1:3011` so an assistant (Claude Code, Claude Desktop…) can drive the editor: projects, media, text, effects, cuts, playhead, undo/redo. The port and the ready-to-paste command are shown in Settings. Hand [docs/CONTROL_IA.md](docs/CONTROL_IA.md) to your AI and it knows everything it needs.
- **New MCP tools** — `add_track`, `remove_track`, `set_track`, `set_chroma_key`, `remove_background`, `set_speed` and `set_clip_switch`.
- **Track (lane) management** — right-click a track name to rename it, move it up or down, or delete it (on top of add / hide / mute / lock).
- **Speed curves and speed effects work** — the Curve presets (montage, hero, bullet, cut, flash in/out) and the Speed effects (flash, motion, fade, zoom, alcohol) are now applied in the preview and in the export.
- **Chroma key (green screen)** — the key is now shown live in the preview, not only in the export.
- **Background removal without a model** — the automatic cutout detects the background colour from the image borders, so it works with no ONNX model and no reference plate.
- **Zone blur and the Basic switches** — they now trigger the compositor so they are visible in the preview as well.
- **`design.rs`** — the New project selector (design category, template, quality, FPS and create) lives in its own module.
- **Fixes** — moving or duplicating a clip also moves its keyframes (issue #3).

## 🆕 What's new in v0.4.12.4

- **Keyframes follow the clip** — moving a clip on the timeline now shifts its keyframes with it, fixing the duplicated/contaminated image (issue #3).
- **Font picker with live preview** — the text Font field is now a searchable list that shows every font written in its own typeface, like in CapCut.
- **Your installed fonts** — the list shows the fonts installed on your computer (system and per-user), with their real names, and the chosen font is used in the preview and in the export.
- **Custom project size** — the New project dialog has a new «Custom» category: type the exact width and height in pixels (with a Swap button), and the export uses those exact pixels.
- **Resize from the sides** — the preview now has handles on the middle of each side to change only the width or the height, plus per-axis (non-uniform) scaling.
- **Handles always reachable** — when a clip is huge (e.g. a very long text) its handles stick to the visible edge of the preview, and you can move clips much farther off-canvas.
- **Much larger scale range** — clips can be scaled from 1% up to 2000%, and text/stickers are re-rasterized at higher resolution when enlarged, so they stay sharp instead of pixelating (also in the export).
- **No crash on giant text** — very large text/stickers no longer overflow the GPU texture limit.
- **Redesigned Position and Rotate rows** — compact X/Y fields with one keyframe diamond, a rotate field with a drag dial, and a tidier alignment bar (now also for text).

## 🆕 What's new in v0.4.12.3

- **Version in Settings** — Settings > Preferences now shows the installed version.

## 🆕 What's new in v0.4.12.2

- **Complete translations** — panels, dialogs, inspector, timeline tooltips, toasts and effect/transition names follow the chosen language (English fallback for anything a pack does not cover).

## 🆕 What's new in v0.4.12

- **Keyframe diamonds** — Scale, Position X/Y, Rotation and Opacity now have a ◆ button: click it to add a keyframe at the playhead and animate the property over time. The preview and dragging on the stage follow the keyframes.
- **App language** — a language selector in Settings with Spanish, English, French, German, Portuguese (Brazil), Russian, Japanese and Chinese.
- **Your own language** — export a JSON template with every app text, translate it (by hand or with an AI) and import it back to switch the whole app.
- **More complete translations**: panels, dialogs, inspector, timeline tooltips, toasts and effect/transition names now follow the chosen language (English fallback for any text a pack does not cover).

## 🆕 What's new in v0.4.11.1

- **AI subtitle generator window** — the new **Generate subtitles with AI…** button opens a window where you pick the clip, the voice language and a karaoke effect (each with an animated preview), choose whether to replace the current subtitles, and see if the Whisper model is ready.
- **Whisper download at the top** — the engine/model download button now sits at the very top of the Subtitles panel.
- **Voice panel fixed** — you can always type the text, pick a voice style and add automatic karaoke subtitles. If the Piper engine is missing, one button downloads it with a Spanish voice.
- **More karaoke effects and any color** — color, jump, big word, color box, box + jump, underline and progressive, each with an animated preview, plus a color picker.
- **Fix: some Piper voices failed** with a phoneme error — Amy, Joe and Ald now work.
- **More voices** — Spain Spanish voices and three Loquendo-style presets (an approximation: the real Loquendo voices are commercial and can't be bundled).
- **App language** — switch the interface between Spanish and English in Settings; your choice is remembered.
- **More accurate subtitles** — Whisper Base model, cleaner audio and tighter timing. Text to speech is now labelled Beta.

## 📦 Download

Get the latest build from the [**Releases page**](https://github.com/Aitor2010aitor/cupcraft/releases/latest).

| Platform | File | Notes |
|---|---|---|
| Windows (x64) | `cupcraft-setup-windows-x86_64.exe` | Installer, no administrator rights needed. |
| Windows (x64) | `cupcraft-windows-x86_64.exe` | Portable executable. |
| macOS (Apple Silicon) | `cupcraft-macos-aarch64.dmg` | Installer with FFmpeg bundled. |
| macOS (Apple Silicon) | `cupcraft-macos-aarch64.tar.gz` | Portable, without FFmpeg. |
| macOS (Intel) | `cupcraft-macos-x86_64.dmg` | Installer with FFmpeg bundled. |
| macOS (Intel) | `cupcraft-macos-x86_64.tar.gz` | Portable, without FFmpeg. |
| Linux (x64) | `cupcraft-linux-x86_64.deb` | Installer for Debian / Ubuntu / Linux Mint (double-click, or `sudo apt install ./cupcraft-linux-x86_64.deb`). Adds cupcraft to the app menu. |
| Linux (x64) | `cupcraft-linux-x86_64.tar.gz` | Portable: extract and run `./cupcraft`. |

> [!WARNING]
> macOS and Linux builds are **experimental**. CapCut drafts are only detected automatically on Windows.

> [!IMPORTANT]
> The binaries are not code-signed yet. On Windows, SmartScreen may show a warning (**More info → Run anyway**). On macOS, remove the quarantine flag once:
> ```sh
> tar -xzf cupcraft-macos-*.tar.gz && xattr -dr com.apple.quarantine cupcraft
> ```

### FFmpeg

The installers (Windows `.exe`, macOS `.dmg`, Linux `.deb`) already **bundle FFmpeg**, so nothing else needs installing. If you use the raw executable or the `.tar.gz`, cupcraft looks for [FFmpeg](https://ffmpeg.org/download.html) next to itself and then on your `PATH`.

## 🔄 Updates

When you publish a new release, cupcraft detects it on startup and shows a card with **Update now / Later**. The download is verified with SHA-256, the executable is replaced, your project is saved and the app restarts.

> [!TIP]
> It works without the GitHub API and without tokens: the app only reads public files from the latest release. Details in [docs/RELEASING.md](docs/RELEASING.md).

## 🛠️ Build from source

```sh
git clone https://github.com/Aitor2010aitor/cupcraft.git
cd cupcraft/rust
cargo build --release -p cupcraft-app
```

The binary is created at `rust/target/release/cupcraft-app`. On Windows you can also double-click `compilar.bat`.

> [!NOTE]
> Linux needs the development packages `libasound2-dev`, `libgtk-3-dev`, `libxkbcommon-dev`, `libwayland-dev`, `libssl-dev` and `pkg-config`.

## 🗂️ Where is my data?

| OS | Folder |
|---|---|
| Windows | `%LOCALAPPDATA%\cupcraft` |
| macOS | `~/Library/Application Support/cupcraft` |
| Linux | `~/.local/share/cupcraft` |

## 🧱 Architecture

A Rust workspace split into small crates (`cupcraft-core`, `-persist`, `-render`, `-media`, `-audio`, `-capcut`, `-tts`, `-bridge` and the `-app` binary). See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## 🤝 Credits

| | Role |
|---|---|
| [**AITOR2010**](https://github.com/Aitor2010aitor) | Creator and maintainer |
| [**Claude**](https://www.anthropic.com/claude) (Anthropic) | Co-author — AI pair programmer |

## 📄 License

[MIT](LICENSE) © 2026 AITOR2010

## Credits

Colour emoji: [Twemoji Mozilla](https://github.com/mozilla/twemoji-colr) (graphics © Twitter, Inc. and other contributors, licensed CC-BY 4.0).
