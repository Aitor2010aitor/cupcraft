<div align="center">

<img src="../../rust/crates/cupcraft-app/src/logo.png" width="96" alt="cupcraft logo">

# cupcraft

**Um editor de vídeo de desktop rápido, local e nativo. 100% Rust.**

[![English](https://img.shields.io/badge/English-2d2d2d?style=for-the-badge)](../../README.md)
[![Español](https://img.shields.io/badge/Espa%C3%B1ol-2d2d2d?style=for-the-badge)](README.es.md)
[![Français](https://img.shields.io/badge/Fran%C3%A7ais-2d2d2d?style=for-the-badge)](README.fr.md)
[![中文](https://img.shields.io/badge/%E4%B8%AD%E6%96%87-2d2d2d?style=for-the-badge)](README.zh-CN.md)
[![Português](https://img.shields.io/badge/Portugu%C3%AAs-0a84ff?style=for-the-badge)](README.pt-BR.md)
[![Deutsch](https://img.shields.io/badge/Deutsch-2d2d2d?style=for-the-badge)](README.de.md)
[![日本語](https://img.shields.io/badge/%E6%97%A5%E6%9C%AC%E8%AA%9E-2d2d2d?style=for-the-badge)](README.ja.md)
[![Русский](https://img.shields.io/badge/%D0%A0%D1%83%D1%81%D1%81%D0%BA%D0%B8%D0%B9-2d2d2d?style=for-the-badge)](README.ru.md)

[![Latest release](https://img.shields.io/github/v/release/Aitor2010aitor/cupcraft?style=flat-square&color=00c1cd)](https://github.com/Aitor2010aitor/cupcraft/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-green?style=flat-square)](../../LICENSE)
![Rust](https://img.shields.io/badge/Rust-egui%20%2B%20wgpu-orange?style=flat-square)
![Platforms](https://img.shields.io/badge/Windows%20%C2%B7%20macOS%20%C2%B7%20Linux-lightgrey?style=flat-square)

</div>

O cupcraft é um editor de vídeo de desktop inspirado no fluxo de trabalho e na interface escura do CapCut. É um único executável nativo: sem Electron, sem WebView, sem Node.js e sem servidor. Tudo roda no seu computador.

> [!NOTE]
> O cupcraft é uma implementação original. Não inclui binários, logotipos, fontes nem recursos proprietários do CapCut e não é afiliado nem endossado pela ByteDance.

## ✨ Recursos

- **Linha do tempo multitrilha** — vídeo, áudio, texto, stickers, efeitos e filtros. Dividir, cortar, duplicar, ímã, quadros-chave e 80 passos de desfazer/refazer.
- **Composição na GPU** — shaders `wgpu` para efeitos, filtros LUT, ajustes e transições, com alternativa na CPU.
- **Filtros, efeitos e transições** — 476 filtros em 38 categorias, 479 novas transições e efeitos combinados, 3D e de movimento, com prévia animada.
- **Texto e stickers** — 249 estilos de texto, 150 estilos de legenda, fontes do sistema e importadas, mais de 2.000 stickers e animações de clipe.
- **Áudio** — mixagem multitrilha em tempo real com fades, formas de onda e síntese de voz local.
- **IA local** — remoção de fundo (ONNX) e legendas automáticas (Whisper), tudo no seu computador.
- **Exportação** — MP4 (H.264 / H.265) e WebM (VP9) via FFmpeg, com codificadores por hardware (NVENC, QSV, AMF) quando disponíveis.
- **Importação do CapCut** — lê rascunhos do CapCut (somente leitura) e os converte em projetos do cupcraft.
- **Projetos seguros** — salvamento automático em um banco SQLite local; ao fechar o app, ele pergunta se você quer salvar.
- **Atualização automática** — novas versões publicadas no GitHub são oferecidas dentro do app.
- **Privado** — sem conta, sem nuvem, sem telemetria. O único tráfego de rede é a verificação de atualizações e os downloads que você iniciar.

## 🆕 Novidades da v0.4.12.22

- **476 filtros em 38 categorias**: antes eram 130. Os looks antigos também foram reajustados, então podem ficar um pouco diferentes em projetos existentes. Agora há barra lateral de categorias, miniaturas de exemplo e uma prévia grande de antes e depois ao passar o mouse.
- **Novos efeitos**: 96 efeitos combinados prontos em 12 grupos, além de novos efeitos 3D e de movimento, todos com prévia animada.
- **Texto**: 249 estilos, 102 efeitos de texto, 51 balões e 41 modelos, com renderização mais nítida e prévias animadas.
- **Legendas**: 150 estilos e 30 modos de animação palavra por palavra.
- **Linha do tempo**: trilha principal refeita com ímã (ligado por padrão: fecha os espaços entre os clipes da trilha principal e pode ser desligado no botão), quadros reais nos clipes, nova camada ao arrastar um clipe acima da trilha superior e ícones mais claros.
- **Corrigido**: o painel esquerdo não fica mais largo quando um vídeo está selecionado, os nomes longos são cortados com reticências e os filtros são aplicados ao clipe sob o cursor quando há um áudio selecionado.
- Tudo é original do cupcraft: nenhum filtro, shader ou capa de terceiros é usado.

## 🆕 Novidades da v0.4.12.21

- **479 novas transições**: uma grande biblioteca de transições originais na GPU, organizadas em categorias. Passe o mouse para vê-las animadas antes de aplicar e busque por nome ou categoria.
- **Duração da transição**: cada uma tem sua duração recomendada, o controle vai até 3 segundos e altera a transição já aplicada ao clipe.
- **Importação do CapCut melhorada**: as transições dos rascunhos são associadas pelo nome ao equivalente no cupcraft.
- **A ordem das camadas segue as trilhas**: a trilha mais alta é desenhada na frente e o texto fica sempre por cima. Se um projeto antigo dependia de stickers na frente, mova-os para uma trilha mais alta.

## Versões anteriores

- **0.4.12.20**: projetos novos e vazios não ficam mais salvos ao fechar sem salvar.
- **0.4.12.19**: prévia grande e animada ao passar o mouse sobre um efeito.
- **0.4.12.18**: formas com pontos editáveis, medidor de decibéis, mais atalhos de teclado, seus próprios filtros, biblioteca pessoal e favoritos, efeitos sonoros e 10 músicas livres de direitos.
- **0.4.12.16**: mais de 2.000 stickers e stickers próprios.
- **0.4.12.13 a 0.4.12.15**: texto em fala no macOS e no Linux, vozes integradas do macOS e clonagem de voz opcional com o Chatterbox.
- **0.4.12.5 a 0.4.12.11**: FFmpeg incluído nos instaladores, curvas de velocidade, chroma key, controle por IA e mais estilos de legenda, transições e efeitos.

A lista completa está no [README em inglês](../../README.md) e na [página de Releases](https://github.com/Aitor2010aitor/cupcraft/releases).

## 📦 Download

Baixe a versão mais recente na [**página de Releases**](https://github.com/Aitor2010aitor/cupcraft/releases/latest).

| Plataforma | Arquivo | Observações |
|---|---|---|
| Windows (x64) | `cupcraft-setup-windows-x86_64.exe` | Instalador, sem direitos de administrador. |
| Windows (x64) | `cupcraft-windows-x86_64.exe` | Executável portátil. |
| macOS (Apple Silicon) | `cupcraft-macos-aarch64.dmg` | Instalador com FFmpeg incluído. |
| macOS (Apple Silicon) | `cupcraft-macos-aarch64.tar.gz` | Portátil, sem FFmpeg. |
| macOS (Intel) | `cupcraft-macos-x86_64.dmg` | Instalador com FFmpeg incluído. |
| macOS (Intel) | `cupcraft-macos-x86_64.tar.gz` | Portátil, sem FFmpeg. |
| Linux (x64) | `cupcraft-linux-x86_64.deb` | Instalador para Debian / Ubuntu / Linux Mint (clique duplo, ou `sudo apt install ./cupcraft-linux-x86_64.deb`). Adiciona o cupcraft ao menu de aplicativos. |
| Linux (x64) | `cupcraft-linux-x86_64.tar.gz` | Portátil: extraia e execute `./cupcraft`. |

> [!WARNING]
> As versões para macOS e Linux são **experimentais**. Os rascunhos do CapCut só são detectados automaticamente no Windows.

> [!IMPORTANT]
> Os binários ainda não são assinados. No Windows, o SmartScreen pode exibir um aviso (**Mais informações → Executar assim mesmo**). No macOS, remova a marca de quarentena uma vez:
> ```sh
> tar -xzf cupcraft-macos-*.tar.gz && xattr -dr com.apple.quarantine cupcraft
> ```

### FFmpeg

Os instaladores (`.exe` do Windows, `.dmg` do macOS e `.deb` do Linux) já **incluem o FFmpeg**, então não é preciso instalar mais nada. Se você usar o executável portátil ou o `.tar.gz`, o cupcraft procura o [FFmpeg](https://ffmpeg.org/download.html) ao lado do próprio programa e depois no seu `PATH`.

## 🔄 Atualizações

Quando você publica uma nova release, o cupcraft a detecta ao iniciar e mostra um cartão com **Atualizar agora / Mais tarde**. O download é verificado com SHA-256, o executável é substituído, seu projeto é salvo e o app reinicia.

> [!TIP]
> Funciona sem a API do GitHub e sem tokens: o app lê apenas arquivos públicos da última release. Detalhes em [docs/RELEASING.md](../RELEASING.md).

## 🛠️ Compilar a partir do código

```sh
git clone https://github.com/Aitor2010aitor/cupcraft.git
cd cupcraft/rust
cargo build --release -p cupcraft-app
```

O binário é criado em `rust/target/release/cupcraft-app`. No Windows, você também pode dar um clique duplo em `compilar.bat`.

> [!NOTE]
> No Linux, instale os pacotes de desenvolvimento `libasound2-dev`, `libgtk-3-dev`, `libxkbcommon-dev`, `libwayland-dev`, `libssl-dev` e `pkg-config`.

## 🗂️ Onde ficam meus dados?

| OS | |
|---|---|
| Windows | `%LOCALAPPDATA%\cupcraft` |
| macOS | `~/Library/Application Support/cupcraft` |
| Linux | `~/.local/share/cupcraft` |

## 🧱 Arquitetura

Um workspace Rust dividido em crates pequenos (`cupcraft-core`, `-persist`, `-render`, `-media`, `-audio`, `-capcut`, `-tts`, `-bridge` e o binário `-app`). Veja [docs/ARCHITECTURE.md](../ARCHITECTURE.md).

## 🤝 Créditos

| | |
|---|---|
| [**AITOR2010**](https://github.com/Aitor2010aitor) | Criador e mantenedor |
| [**Claude**](https://www.anthropic.com/claude) (Anthropic) | Coautor — programador em dupla com IA |

Emojis coloridos: [Twemoji Mozilla](https://github.com/mozilla/twemoji-colr) (gráficos © Twitter, Inc. e outros colaboradores, licença CC-BY 4.0).

## 📄 Licença

[Licença MIT](../../LICENSE) © 2026 AITOR2010
