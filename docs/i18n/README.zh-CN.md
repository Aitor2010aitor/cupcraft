<div align="center">

<img src="../../rust/crates/cupcraft-app/src/logo.png" width="96" alt="cupcraft logo">

# cupcraft

**快速、本地、原生的桌面视频编辑器，100% Rust 编写。**

[![English](https://img.shields.io/badge/English-2d2d2d?style=for-the-badge)](../../README.md)
[![Español](https://img.shields.io/badge/Espa%C3%B1ol-2d2d2d?style=for-the-badge)](README.es.md)
[![Français](https://img.shields.io/badge/Fran%C3%A7ais-2d2d2d?style=for-the-badge)](README.fr.md)
[![中文](https://img.shields.io/badge/%E4%B8%AD%E6%96%87-0a84ff?style=for-the-badge)](README.zh-CN.md)
[![Português](https://img.shields.io/badge/Portugu%C3%AAs-2d2d2d?style=for-the-badge)](README.pt-BR.md)
[![Deutsch](https://img.shields.io/badge/Deutsch-2d2d2d?style=for-the-badge)](README.de.md)
[![日本語](https://img.shields.io/badge/%E6%97%A5%E6%9C%AC%E8%AA%9E-2d2d2d?style=for-the-badge)](README.ja.md)
[![Русский](https://img.shields.io/badge/%D0%A0%D1%83%D1%81%D1%81%D0%BA%D0%B8%D0%B9-2d2d2d?style=for-the-badge)](README.ru.md)

[![Latest release](https://img.shields.io/github/v/release/Aitor2010aitor/cupcraft?style=flat-square&color=00c1cd)](https://github.com/Aitor2010aitor/cupcraft/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-green?style=flat-square)](../../LICENSE)
![Rust](https://img.shields.io/badge/Rust-egui%20%2B%20wgpu-orange?style=flat-square)
![Platforms](https://img.shields.io/badge/Windows%20%C2%B7%20macOS%20%C2%B7%20Linux-lightgrey?style=flat-square)

</div>

cupcraft 是一款桌面视频编辑器，灵感来自 CapCut 的工作流程和深色界面。它只是一个原生可执行文件：没有 Electron，没有 WebView，没有 Node.js，也没有服务器。所有操作都在你的电脑上运行。

> [!NOTE]
> cupcraft 是原创实现，不包含 CapCut 的任何二进制文件、标志、字体或专有资源，也与字节跳动无关联，未获其认可。

## ✨ 功能

- **多轨时间线** — 视频、音频、文字、贴纸、特效和滤镜。分割、裁剪、复制、吸附、关键帧，以及 80 步撤销/重做。
- **GPU 合成** — 使用 `wgpu` 着色器处理特效、LUT 滤镜、调节和转场，并提供 CPU 回退。
- **滤镜、特效与转场** — 38 个分类共 476 款滤镜、479 款新转场，以及组合、3D 和运动特效，均带动态预览。
- **文字与贴纸** — 文字样式、系统字体和导入字体、动画贴纸（GIF / WebP）以及片段动画。
- **音频** — 带淡入淡出的实时多轨混音、波形显示和本地文字转语音。
- **本地 AI 工具** — 背景移除（ONNX）和自动字幕（Whisper），全部在你的电脑上运行。
- **导出** — 通过 FFmpeg 导出 MP4（H.264 / H.265）和 WebM（VP9），有硬件编码器（NVENC、QSV、AMF）时自动使用。
- **导入 CapCut** — 以只读方式读取 CapCut 草稿并转换为 cupcraft 项目。
- **项目安全** — 自动保存到本地 SQLite 数据库；关闭应用时会询问是否保存。
- **自动更新** — GitHub 上发布的新版本会在应用内提示更新。
- **隐私** — 无需账号、无云端、无遥测。唯一的网络流量是检查更新以及你主动发起的下载。

## 🆕 v0.4.12.22 新功能

- **38 个分类共 476 款滤镜**：此前为 130 款。旧滤镜也重新调过色，因此在已有项目中看起来可能略有不同。滤镜面板新增分类侧栏、示例缩略图，鼠标悬停时会显示大幅的前后对比预览。
- **全新特效**：12 组共 96 款现成的组合特效，以及新的 3D 和运动特效，全部带有动态预览。
- **文字**：249 种文字样式、102 种文字特效、51 种气泡和 41 个模板，渲染更清晰，并带有动态预览。
- **字幕**：150 种字幕样式和 30 种逐词动画模式。
- **时间线**：主轨道重做并加入磁吸功能（默认开启，会自动填补主轨道片段之间的空隙，可用按钮关闭）；片段上显示真实画面；把片段拖到最上方轨道之上即可新建图层；图标更清晰。
- **修复**：选中视频时左侧面板不再变宽；过长的名称以省略号截断；选中音频片段时，滤镜会应用到播放头下方的片段。
- 全部内容均为 cupcraft 原创：不使用任何第三方滤镜、着色器或封面。

## 🆕 v0.4.12.21 新功能

- **479 款新转场**：大型原创 GPU 转场库，按分类整理。应用前将鼠标悬停即可查看动画，并可按名称或分类搜索。
- **转场时长**：每款转场都有推荐时长，滑块最长可调到 3 秒，拖动时会直接修改已应用到片段的转场。
- **改进 CapCut 导入**：草稿中的转场会按名称匹配到 cupcraft 中对应的转场。
- **图层顺序跟随轨道**：越靠上的轨道显示越靠前，文字始终在最上层。如果旧项目需要贴纸在最前面，请把它们移到更高的轨道。

## 更早的版本

- **0.4.12.20**：不保存直接关闭时，新建的空项目不再被保留。
- **0.4.12.19**：鼠标悬停在特效上时显示大幅动态预览。
- **0.4.12.18**：可编辑顶点的形状、分贝表、更多快捷键、自定义滤镜、个人素材库与收藏、音效，以及 10 首免版税音乐。
- **0.4.12.16**：2,000 多款贴纸，并支持导入自己的贴纸。
- **0.4.12.13 至 0.4.12.15**：macOS 和 Linux 支持文字转语音、macOS 内置语音，以及可选的 Chatterbox 声音克隆。
- **0.4.12.5 至 0.4.12.11**：安装包内置 FFmpeg、变速曲线、色度抠图、AI 控制，以及更多字幕样式、转场和特效。

完整列表请见[英文版 README](../../README.md) 和 [Releases 页面](https://github.com/Aitor2010aitor/cupcraft/releases)。

## 📦 下载

请从 [**Releases 页面**](https://github.com/Aitor2010aitor/cupcraft/releases/latest) 下载最新版本。

| 平台 | 文件 | 说明 |
|---|---|---|
| Windows (x64) | `cupcraft-setup-windows-x86_64.exe` | 安装程序，无需管理员权限。 |
| Windows (x64) | `cupcraft-windows-x86_64.exe` | 便携可执行文件。 |
| macOS (Apple Silicon) | `cupcraft-macos-aarch64.dmg` | 安装包，已内置 FFmpeg。 |
| macOS (Apple Silicon) | `cupcraft-macos-aarch64.tar.gz` | 便携版，不含 FFmpeg。 |
| macOS (Intel) | `cupcraft-macos-x86_64.dmg` | 安装包，已内置 FFmpeg。 |
| macOS (Intel) | `cupcraft-macos-x86_64.tar.gz` | 便携版，不含 FFmpeg。 |
| Linux (x64) | `cupcraft-linux-x86_64.deb` | 适用于 Debian / Ubuntu / Linux Mint 的安装包（双击，或 `sudo apt install ./cupcraft-linux-x86_64.deb`）。会把 cupcraft 添加到应用菜单。 |
| Linux (x64) | `cupcraft-linux-x86_64.tar.gz` | 便携版：解压后运行 `./cupcraft`。 |

> [!WARNING]
> macOS 和 Linux 版本目前处于**实验阶段**。仅在 Windows 上会自动检测 CapCut 草稿。

> [!IMPORTANT]
> 可执行文件尚未进行代码签名。在 Windows 上，SmartScreen 可能会显示警告（**更多信息 → 仍要运行**）。在 macOS 上，请先移除一次隔离标记：
> ```sh
> tar -xzf cupcraft-macos-*.tar.gz && xattr -dr com.apple.quarantine cupcraft
> ```

### FFmpeg

安装包（Windows `.exe`、macOS `.dmg`、Linux `.deb`）**已内置 FFmpeg**，无需另外安装。如果使用便携可执行文件或 `.tar.gz`，cupcraft 会先在程序所在目录查找 [FFmpeg](https://ffmpeg.org/download.html)，然后在 `PATH` 中查找。

## 🔄 更新

当你发布新版本后，cupcraft 会在启动时检测到，并弹出带有 **立即更新 / 稍后** 的卡片。下载内容会通过 SHA-256 校验，替换可执行文件，保存当前项目并重启应用。

> [!TIP]
> 无需 GitHub API 和令牌：应用只读取最新 release 中的公开文件。详见 [docs/RELEASING.md](../RELEASING.md)。

## 🛠️ 从源码构建

```sh
git clone https://github.com/Aitor2010aitor/cupcraft.git
cd cupcraft/rust
cargo build --release -p cupcraft-app
```

生成的可执行文件位于 `rust/target/release/cupcraft-app`。在 Windows 上也可以双击 `compilar.bat`。

> [!NOTE]
> Linux 需要安装开发包 `libasound2-dev`、`libgtk-3-dev`、`libxkbcommon-dev`、`libwayland-dev`、`libssl-dev` 和 `pkg-config`。

## 🗂️ 我的数据在哪里？

| OS | |
|---|---|
| Windows | `%LOCALAPPDATA%\cupcraft` |
| macOS | `~/Library/Application Support/cupcraft` |
| Linux | `~/.local/share/cupcraft` |

## 🧱 架构

Rust 工作区，拆分为多个小型 crate（`cupcraft-core`、`-persist`、`-render`、`-media`、`-audio`、`-capcut`、`-tts`、`-bridge` 以及 `-app` 可执行程序）。参见 [docs/ARCHITECTURE.md](../ARCHITECTURE.md)。

## 🤝 致谢

| | |
|---|---|
| [**AITOR2010**](https://github.com/Aitor2010aitor) | 创建者与维护者 |
| [**Claude**](https://www.anthropic.com/claude) (Anthropic) | 共同作者 — AI 结对编程 |

彩色表情符号：[Twemoji Mozilla](https://github.com/mozilla/twemoji-colr)（图形 © Twitter, Inc. 及其他贡献者，采用 CC-BY 4.0 许可）。

## 📄 许可证

[MIT 许可证](../../LICENSE) © 2026 AITOR2010
