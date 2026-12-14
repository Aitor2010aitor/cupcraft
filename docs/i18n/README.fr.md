<div align="center">

<img src="../../rust/crates/cupcraft-app/src/logo.png" width="96" alt="cupcraft logo">

# cupcraft

**Un éditeur vidéo de bureau rapide, local et natif. 100 % Rust.**

[![English](https://img.shields.io/badge/English-2d2d2d?style=for-the-badge)](../../README.md)
[![Español](https://img.shields.io/badge/Espa%C3%B1ol-2d2d2d?style=for-the-badge)](README.es.md)
[![Français](https://img.shields.io/badge/Fran%C3%A7ais-0a84ff?style=for-the-badge)](README.fr.md)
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

cupcraft est un éditeur vidéo de bureau inspiré du flux de travail et de l'interface sombre de CapCut. C'est un unique exécutable natif : pas d'Electron, pas de WebView, pas de Node.js, pas de serveur. Tout s'exécute sur votre machine.

> [!NOTE]
> cupcraft est une implémentation originale. Il n'inclut ni binaires, ni logos, ni polices, ni ressources propriétaires de CapCut, et n'est ni affilié à ByteDance ni approuvé par celle-ci.

## ✨ Fonctionnalités

- **Timeline multipiste** — vidéo, audio, texte, stickers, effets et filtres. Découpe, ajustement, duplication, magnétisme, images clés et 80 niveaux d'annulation/rétablissement.
- **Composition GPU** — shaders `wgpu` pour les effets, filtres LUT, réglages et transitions, avec repli sur le CPU.
- **Filtres, effets et transitions** — 476 filtres dans 38 catégories, 479 nouvelles transitions et des effets combinés, 3D et de mouvement, avec aperçu animé.
- **Texte et stickers** — 249 styles de texte, 150 styles de sous-titres, polices système et importées, plus de 2 000 stickers et animations de clips.
- **Audio** — mixage multipiste en temps réel avec fondus, formes d'onde et synthèse vocale locale.
- **IA locale** — suppression d'arrière-plan (ONNX) et sous-titres automatiques (Whisper), directement sur votre ordinateur.
- **Export** — MP4 (H.264 / H.265) et WebM (VP9) via FFmpeg, avec encodeurs matériels (NVENC, QSV, AMF) si disponibles.
- **Import CapCut** — lit les brouillons CapCut (lecture seule) et les convertit en projets cupcraft.
- **Projets en sécurité** — sauvegarde automatique dans une base SQLite locale ; à la fermeture, l'application demande si vous voulez enregistrer.
- **Mise à jour automatique** — les nouvelles versions publiées sur GitHub sont proposées dans l'application.
- **Privé** — pas de compte, pas de cloud, pas de télémétrie. Le seul trafic réseau est la vérification des mises à jour et les téléchargements que vous lancez vous-même.

## 🆕 Nouveautés de la v0.4.12.22

- **476 filtres dans 38 catégories**, contre 130 auparavant. Les anciens looks ont aussi été réétalonnés : ils peuvent paraître légèrement différents dans les projets existants. Les filtres ont désormais une barre latérale de catégories, des vignettes d'exemple et un grand aperçu avant/après au survol.
- **Nouveaux effets** : 96 effets combinés prêts à l'emploi dans 12 groupes, ainsi que de nouveaux effets 3D et de mouvement, tous avec un aperçu animé.
- **Texte** : 249 styles, 102 effets de texte, 51 bulles et 41 modèles, avec un rendu plus net et des aperçus animés.
- **Sous-titres** : 150 styles et 30 modes d'animation mot à mot.
- **Timeline** : piste principale retravaillée avec un aimant (activé par défaut : il supprime les vides entre les clips de la piste principale et se désactive avec son bouton), vraies images sur les clips, nouveau calque en glissant un clip au-dessus de la piste supérieure et icônes plus claires.
- **Corrigé** : le panneau de gauche ne s'élargit plus quand une vidéo est sélectionnée, les libellés longs sont coupés par des points de suspension et les filtres s'appliquent au clip sous la tête de lecture quand un clip audio est sélectionné.
- Tout est propre à cupcraft : aucun filtre, shader ni visuel tiers n'est utilisé.

## 🆕 Nouveautés de la v0.4.12.21

- **479 nouvelles transitions** : une grande bibliothèque de transitions GPU originales, classées par catégories. Survolez-les pour les voir animées avant de les appliquer, et cherchez-les par nom ou par catégorie.
- **Durée des transitions** : chacune a sa durée recommandée, le curseur va jusqu'à 3 secondes et modifie la transition déjà appliquée au clip.
- **Meilleur import CapCut** : les transitions des brouillons sont associées par leur nom à leur équivalent dans cupcraft.
- **L'ordre des calques suit les pistes** : la piste la plus haute est dessinée devant et le texte reste toujours au-dessus. Si un ancien projet comptait sur des stickers au premier plan, placez-les sur une piste plus haute.

## Versions précédentes

- **0.4.12.20** : les nouveaux projets vides ne restent plus enregistrés si vous fermez sans sauvegarder.
- **0.4.12.19** : grand aperçu animé au survol d'un effet.
- **0.4.12.18** : formes à points modifiables, indicateur de décibels, davantage de raccourcis clavier, vos propres filtres, bibliothèque personnelle et favoris, effets sonores et 10 morceaux libres de droits.
- **0.4.12.16** : plus de 2 000 stickers et vos propres stickers.
- **0.4.12.13 à 0.4.12.15** : synthèse vocale sous macOS et Linux, voix intégrées de macOS et clonage de voix facultatif avec Chatterbox.
- **0.4.12.5 à 0.4.12.11** : FFmpeg inclus dans les installateurs, courbes de vitesse, incrustation chroma, contrôle par IA et davantage de styles de sous-titres, de transitions et d'effets.

La liste complète se trouve dans le [README en anglais](../../README.md) et sur la [page des Releases](https://github.com/Aitor2010aitor/cupcraft/releases).

## 📦 Téléchargement

Téléchargez la dernière version sur la [**page des Releases**](https://github.com/Aitor2010aitor/cupcraft/releases/latest).

| Plateforme | Fichier | Remarques |
|---|---|---|
| Windows (x64) | `cupcraft-setup-windows-x86_64.exe` | Installateur, sans droits administrateur. |
| Windows (x64) | `cupcraft-windows-x86_64.exe` | Exécutable portable. |
| macOS (Apple Silicon) | `cupcraft-macos-aarch64.dmg` | Installateur avec FFmpeg inclus. |
| macOS (Apple Silicon) | `cupcraft-macos-aarch64.tar.gz` | Version portable, sans FFmpeg. |
| macOS (Intel) | `cupcraft-macos-x86_64.dmg` | Installateur avec FFmpeg inclus. |
| macOS (Intel) | `cupcraft-macos-x86_64.tar.gz` | Version portable, sans FFmpeg. |
| Linux (x64) | `cupcraft-linux-x86_64.deb` | Installateur pour Debian / Ubuntu / Linux Mint (double-clic, ou `sudo apt install ./cupcraft-linux-x86_64.deb`). Ajoute cupcraft au menu des applications. |
| Linux (x64) | `cupcraft-linux-x86_64.tar.gz` | Portable : extrayez et lancez `./cupcraft`. |

> [!WARNING]
> Les versions macOS et Linux sont **expérimentales**. Les brouillons CapCut ne sont détectés automatiquement que sous Windows.

> [!IMPORTANT]
> Les binaires ne sont pas encore signés. Sous Windows, SmartScreen peut afficher un avertissement (**Informations complémentaires → Exécuter quand même**). Sous macOS, retirez une fois l'indicateur de quarantaine :
> ```sh
> tar -xzf cupcraft-macos-*.tar.gz && xattr -dr com.apple.quarantine cupcraft
> ```

### FFmpeg

Les installateurs (`.exe` Windows, `.dmg` macOS et `.deb` Linux) **incluent déjà FFmpeg** : rien d'autre à installer. Avec l'exécutable portable ou le `.tar.gz`, cupcraft cherche [FFmpeg](https://ffmpeg.org/download.html) à côté du programme, puis dans votre `PATH`.

## 🔄 Mises à jour

Quand vous publiez une nouvelle release, cupcraft la détecte au démarrage et affiche une carte **Mettre à jour / Plus tard**. Le téléchargement est vérifié par SHA-256, l'exécutable est remplacé, votre projet est enregistré et l'application redémarre.

> [!TIP]
> Cela fonctionne sans l'API GitHub et sans jeton : l'application lit seulement des fichiers publics de la dernière release. Détails dans [docs/RELEASING.md](../RELEASING.md).

## 🛠️ Compiler depuis les sources

```sh
git clone https://github.com/Aitor2010aitor/cupcraft.git
cd cupcraft/rust
cargo build --release -p cupcraft-app
```

Le binaire est créé dans `rust/target/release/cupcraft-app`. Sous Windows, vous pouvez aussi double-cliquer sur `compilar.bat`.

> [!NOTE]
> Sous Linux, installez les paquets de développement `libasound2-dev`, `libgtk-3-dev`, `libxkbcommon-dev`, `libwayland-dev`, `libssl-dev` et `pkg-config`.

## 🗂️ Où sont mes données ?

| OS | |
|---|---|
| Windows | `%LOCALAPPDATA%\cupcraft` |
| macOS | `~/Library/Application Support/cupcraft` |
| Linux | `~/.local/share/cupcraft` |

## 🧱 Architecture

Un workspace Rust découpé en petits crates (`cupcraft-core`, `-persist`, `-render`, `-media`, `-audio`, `-capcut`, `-tts`, `-bridge` et le binaire `-app`). Voir [docs/ARCHITECTURE.md](../ARCHITECTURE.md).

## 🤝 Crédits

| | |
|---|---|
| [**AITOR2010**](https://github.com/Aitor2010aitor) | Créateur et mainteneur |
| [**Claude**](https://www.anthropic.com/claude) (Anthropic) | Co-auteur — programmeur IA en binôme |

Emojis en couleur : [Twemoji Mozilla](https://github.com/mozilla/twemoji-colr) (graphismes © Twitter, Inc. et autres contributeurs, sous licence CC-BY 4.0).

## 📄 Licence

[Licence MIT](../../LICENSE) © 2026 AITOR2010
