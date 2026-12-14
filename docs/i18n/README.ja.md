<div align="center">

<img src="../../rust/crates/cupcraft-app/src/logo.png" width="96" alt="cupcraft logo">

# cupcraft

**高速・ローカル・ネイティブなデスクトップ動画エディタ。100% Rust 製。**

[![English](https://img.shields.io/badge/English-2d2d2d?style=for-the-badge)](../../README.md)
[![Español](https://img.shields.io/badge/Espa%C3%B1ol-2d2d2d?style=for-the-badge)](README.es.md)
[![Français](https://img.shields.io/badge/Fran%C3%A7ais-2d2d2d?style=for-the-badge)](README.fr.md)
[![中文](https://img.shields.io/badge/%E4%B8%AD%E6%96%87-2d2d2d?style=for-the-badge)](README.zh-CN.md)
[![Português](https://img.shields.io/badge/Portugu%C3%AAs-2d2d2d?style=for-the-badge)](README.pt-BR.md)
[![Deutsch](https://img.shields.io/badge/Deutsch-2d2d2d?style=for-the-badge)](README.de.md)
[![日本語](https://img.shields.io/badge/%E6%97%A5%E6%9C%AC%E8%AA%9E-0a84ff?style=for-the-badge)](README.ja.md)
[![Русский](https://img.shields.io/badge/%D0%A0%D1%83%D1%81%D1%81%D0%BA%D0%B8%D0%B9-2d2d2d?style=for-the-badge)](README.ru.md)

[![Latest release](https://img.shields.io/github/v/release/Aitor2010aitor/cupcraft?style=flat-square&color=00c1cd)](https://github.com/Aitor2010aitor/cupcraft/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-green?style=flat-square)](../../LICENSE)
![Rust](https://img.shields.io/badge/Rust-egui%20%2B%20wgpu-orange?style=flat-square)
![Platforms](https://img.shields.io/badge/Windows%20%C2%B7%20macOS%20%C2%B7%20Linux-lightgrey?style=flat-square)

</div>

cupcraft は、CapCut のワークフローとダークなインターフェースにインスパイアされたデスクトップ動画エディタです。単一のネイティブ実行ファイルで、Electron も WebView も Node.js もサーバーも不要。すべてお使いのパソコン上で動作します。

> [!NOTE]
> cupcraft は独自の実装です。CapCut のバイナリ、ロゴ、フォント、その他の独占的なリソースは含まれておらず、ByteDance との提携や承認もありません。

## ✨ 機能

- **マルチトラックタイムライン** — 動画、音声、テキスト、ステッカー、エフェクト、フィルター。分割、トリム、複製、スナップ、キーフレーム、80 ステップの元に戻す/やり直し。
- **GPU 合成** — エフェクト、LUT フィルター、調整、トランジションに `wgpu` シェーダーを使用（CPU フォールバック付き）。
- **フィルター、エフェクト、トランジション** — 38 カテゴリ・476 種類のフィルター、479 種類の新しいトランジション、組み合わせ・3D・モーションのエフェクト。すべて動くプレビュー付き。
- **テキストとステッカー** — テキストスタイル、システム/取り込みフォント、アニメーションステッカー（GIF / WebP）、クリップアニメーション。
- **オーディオ** — フェード付きのリアルタイムマルチトラックミキシング、波形表示、ローカル音声合成。
- **ローカル AI ツール** — 背景除去（ONNX）と自動字幕（Whisper）をお使いのパソコン上で実行。
- **書き出し** — FFmpeg による MP4（H.264 / H.265）と WebM（VP9）。利用可能な場合はハードウェアエンコーダー（NVENC、QSV、AMF）を使用。
- **CapCut 取り込み** — CapCut のドラフトを読み取り専用で読み込み、cupcraft プロジェクトに変換。
- **安全なプロジェクト** — ローカル SQLite データベースへの自動保存。アプリを閉じるときに保存するか確認します。
- **自動アップデート** — GitHub で公開された新バージョンをアプリ内で案内。
- **プライバシー重視** — アカウント不要、クラウドなし、テレメトリなし。ネットワーク通信は更新確認とご自身が開始したダウンロードのみです。

## 🆕 v0.4.12.22 の新機能

- **38 カテゴリ・476 種類のフィルター**：これまでの 130 種類から増えました。従来のルックも調整し直したため、既存のプロジェクトでは見た目が少し変わることがあります。カテゴリのサイドバーとサンプルのサムネイルを追加し、マウスを重ねると適用前後を比べられる大きなプレビューが表示されます。
- **新しいエフェクト**：12 グループ・96 種類の組み合わせエフェクトに加え、3D とモーションのエフェクトを追加。すべてアニメーションプレビュー付きです。
- **テキスト**：249 種類のスタイル、102 種類のテキストエフェクト、51 種類の吹き出し、41 種類のテンプレート。描画がより鮮明になり、プレビューも動きます。
- **字幕**：150 種類のスタイルと、単語ごとに動く 30 種類のアニメーション。
- **タイムライン**：メイントラックを作り直し、マグネットを追加しました（初期設定でオン。メイントラックのクリップ間の隙間を詰め、ボタンでオフにできます）。クリップに実際のフレームを表示し、最上部のトラックより上へドラッグすると新しいレイヤーができます。アイコンも見やすくなりました。
- **修正**：動画を選択しても左パネルの幅が広がらなくなりました。長い名前は省略記号で切り詰められます。音声クリップの選択中は、再生ヘッドの位置にあるクリップにフィルターが適用されます。
- すべて cupcraft のオリジナルです。第三者のフィルター、シェーダー、カバー画像は使用していません。

## 🆕 v0.4.12.21 の新機能

- **479 種類の新しいトランジション**：オリジナルの GPU トランジションをカテゴリ別に収録。マウスを重ねると適用前に動きを確認でき、名前やカテゴリで検索できます。
- **トランジションの長さ**：それぞれに推奨の長さがあり、スライダーは最大 3 秒まで。動かすと適用済みのトランジションにも反映されます。
- **CapCut の取り込みを改善**：ドラフト内のトランジションを、名前をもとに cupcraft の対応するものへ割り当てます。
- **レイヤー順はトラック順**：上のトラックほど手前に描画され、テキストは常に最前面です。古いプロジェクトでステッカーを手前に出したい場合は、上のトラックへ移動してください。

## 以前のバージョン

- **0.4.12.20**：保存せずに閉じた空の新規プロジェクトが残らなくなりました。
- **0.4.12.19**：エフェクトにマウスを重ねると大きなアニメーションプレビューを表示。
- **0.4.12.18**：頂点を編集できる図形、デシベルメーター、ショートカットの追加、自作フィルター、マイライブラリとお気に入り、効果音、著作権フリーの音楽 10 曲。
- **0.4.12.16**：2,000 種類以上のステッカーと、自分のステッカーの読み込み。
- **0.4.12.13～0.4.12.15**：macOS と Linux での音声読み上げ、macOS 内蔵音声、Chatterbox による音声クローン（任意）。
- **0.4.12.5～0.4.12.11**：インストーラーへの FFmpeg 同梱、速度カーブ、クロマキー、AI による操作、字幕スタイル・トランジション・エフェクトの追加。

すべての変更点は[英語版 README](../../README.md) と [Releases ページ](https://github.com/Aitor2010aitor/cupcraft/releases)をご覧ください。

## 📦 ダウンロード

最新ビルドは [**Releases ページ**](https://github.com/Aitor2010aitor/cupcraft/releases/latest) から入手できます。

| プラットフォーム | ファイル | 備考 |
|---|---|---|
| Windows (x64) | `cupcraft-setup-windows-x86_64.exe` | インストーラー（管理者権限は不要）。 |
| Windows (x64) | `cupcraft-windows-x86_64.exe` | ポータブル実行ファイル。 |
| macOS (Apple Silicon) | `cupcraft-macos-aarch64.dmg` | FFmpeg 同梱のインストーラー。 |
| macOS (Apple Silicon) | `cupcraft-macos-aarch64.tar.gz` | ポータブル版（FFmpeg は含まれません）。 |
| macOS (Intel) | `cupcraft-macos-x86_64.dmg` | FFmpeg 同梱のインストーラー。 |
| macOS (Intel) | `cupcraft-macos-x86_64.tar.gz` | ポータブル版（FFmpeg は含まれません）。 |
| Linux (x64) | `cupcraft-linux-x86_64.deb` | Debian / Ubuntu / Linux Mint 用インストーラー（ダブルクリック、または `sudo apt install ./cupcraft-linux-x86_64.deb`）。アプリメニューに cupcraft が追加されます。 |
| Linux (x64) | `cupcraft-linux-x86_64.tar.gz` | ポータブル版：展開して `./cupcraft` を実行。 |

> [!WARNING]
> macOS 版と Linux 版は**試験的**です。CapCut ドラフトが自動検出されるのは Windows のみです。

> [!IMPORTANT]
> バイナリはまだコード署名されていません。Windows では SmartScreen の警告が表示されることがあります（**詳細情報 → 実行**）。macOS では、一度だけ隔離属性を削除してください：
> ```sh
> tar -xzf cupcraft-macos-*.tar.gz && xattr -dr com.apple.quarantine cupcraft
> ```

### FFmpeg

インストーラー（Windows `.exe`、macOS `.dmg`、Linux `.deb`）には **FFmpeg が同梱**されているため、ほかに何もインストールする必要はありません。ポータブル実行ファイルや `.tar.gz` を使う場合、cupcraft はまず本体と同じ場所、次に `PATH` から [FFmpeg](https://ffmpeg.org/download.html) を探します。

## 🔄 アップデート

新しいリリースを公開すると、cupcraft は起動時にそれを検出し、**今すぐ更新 / あとで** のカードを表示します。ダウンロードは SHA-256 で検証され、実行ファイルが置き換えられ、プロジェクトが保存されてアプリが再起動します。

> [!TIP]
> GitHub API もトークンも不要です。アプリは最新リリースの公開ファイルを読み取るだけです。詳細は [docs/RELEASING.md](../RELEASING.md) をご覧ください。

## 🛠️ ソースからビルド

```sh
git clone https://github.com/Aitor2010aitor/cupcraft.git
cd cupcraft/rust
cargo build --release -p cupcraft-app
```

バイナリは `rust/target/release/cupcraft-app` に作成されます。Windows では `compilar.bat` をダブルクリックしてもビルドできます。

> [!NOTE]
> Linux では、開発用パッケージ `libasound2-dev`、`libgtk-3-dev`、`libxkbcommon-dev`、`libwayland-dev`、`libssl-dev`、`pkg-config` が必要です。

## 🗂️ データの保存場所

| OS | |
|---|---|
| Windows | `%LOCALAPPDATA%\cupcraft` |
| macOS | `~/Library/Application Support/cupcraft` |
| Linux | `~/.local/share/cupcraft` |

## 🧱 アーキテクチャ

小さな crate に分割された Rust ワークスペース（`cupcraft-core`、`-persist`、`-render`、`-media`、`-audio`、`-capcut`、`-tts`、`-bridge`、バイナリの `-app`）。詳しくは [docs/ARCHITECTURE.md](../ARCHITECTURE.md) を参照してください。

## 🤝 クレジット

| | |
|---|---|
| [**AITOR2010**](https://github.com/Aitor2010aitor) | 作者・メンテナー |
| [**Claude**](https://www.anthropic.com/claude) (Anthropic) | 共同作者 — AI ペアプログラマー |

カラー絵文字：[Twemoji Mozilla](https://github.com/mozilla/twemoji-colr)（グラフィック © Twitter, Inc. ほか貢献者、CC-BY 4.0 ライセンス）。

## 📄 ライセンス

[MIT ライセンス](../../LICENSE) © 2026 AITOR2010
