<div align="center">

# 🎙️ OpenWispr

**Dictée vocale hors ligne, gratuite et universelle pour Windows — binaire natif en Rust.**

Maintenez un raccourci, parlez, relâchez — votre voix est transcrite localement et insérée dans la fenêtre active. Une alternative open-source à l'idée de [Wispr Flow](https://wisprflow.ai/).

![platform](https://img.shields.io/badge/platform-Windows-0078D6)
![rust](https://img.shields.io/badge/rust-2024-orange)
![license](https://img.shields.io/badge/license-MIT-green)
![offline](https://img.shields.io/badge/100%25-offline-success)

[English](README.md) · [Deutsch](README.de.md) · **Français** · [Español](README.es.md) · [Русский](README.ru.md) · [Українська](README.uk.md)

</div>

---

## 🖼️ Interface

| Thème sombre | Thème clair |
|---|---|
| ![Paramètres OpenWispr (Thème sombre)](docs/screenshots/settings-dark.png) | ![Paramètres OpenWispr (Thème clair)](docs/screenshots/settings-light.png) |

## ✨ Fonctionnalités

- ⚡ **Binaire natif Rust** — démarrage instantané, un seul exécutable `OpenWispr.exe` (~20 Mo), sans Python.
- 🔒 **100 % hors ligne** — reconnaissance locale via [`whisper-rs`](https://docs.rs/whisper-rs) (`whisper.cpp`) et Silero VAD intégré (`silero-vad-crs`). L'audio ne quitte jamais votre PC.
- 🌍 **Multilingue** — ~90 langues reconnues ; interface en 15 langues CEI & UE avec détection automatique de la langue Windows.
- 🎨 **Interface moderne** — `eframe`/`egui` avec thèmes sombre/clair, test micro en direct et téléchargement du modèle avec barre de progression.
- ⌨️ **Raccourcis flexibles** — maintenir (Push-to-Talk) ou basculer avec toute combinaison `Ctrl`, `Win`, `Alt`, `Shift` (`Ctrl+Win` par défaut).
- 📋 **Insertion fiable** — collage `Ctrl+V` par code virtuel `VK_V` (accents, cyrillique et émojis sur tout clavier) ou frappe directe Unicode (`SendInput`).
- 🛡️ **Instance unique** — empêche les doublons via mutex Win32.
- 🚀 **Démarrage automatique** — lancement silencieux avec Windows via `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`.

## 🚀 Démarrage rapide

### Option A — Télécharger l'exécutable (recommandé)

1. Téléchargez le `.exe` adapté depuis [Releases](../../releases) :
   - `OpenWispr-v1.2.0-win-x64-cpu-avx2.exe` — recommandé pour les CPU x64 modernes (Intel Haswell+ / AMD Ryzen+).
   - `OpenWispr-v1.2.0-win-x64-cpu-portable.exe` — compatible avec tout PC Windows 64 bits.
   - `OpenWispr-v1.2.0-win-x64-cpu-openmp.exe` — version AVX2 + OpenMP multithread.
2. Lancez `OpenWispr.exe` — l'icône devient grise pendant le chargement, puis **verte**.

> Au premier lancement, le modèle GGML choisi (~460 Mo pour `small`) est téléchargé dans `%USERPROFILE%\.cache\openwispr\models\`.

### Option B — Compiler depuis les sources

Prérequis sous Windows : [Rust](https://rustup.rs/) (MSVC), Visual Studio 2022 Build Tools (MSVC + CMake) et LLVM (`winget install LLVM.LLVM`).

```powershell
git clone https://github.com/Kinolog76/OpenWispr.git
cd OpenWispr
cargo test
cargo build --release
```

Builds GPU optionnels (nécessitent Vulkan SDK ou NVIDIA CUDA Toolkit) :

```powershell
cargo build --release --features vulkan
cargo build --release --features cuda
```

## 🎧 Utilisation & CLI

1. Lancez `OpenWispr.exe` et attendez l'icône **verte**.
2. Placez le curseur dans n'importe quel champ texte.
3. Maintenez `Ctrl+Win`, parlez, relâchez.
4. L'icône passe au **bleu** pendant la transcription, puis le texte apparaît.

**Clic gauche** sur l'icône → Paramètres. **Clic droit → Quitter** pour fermer.

Options CLI : `--settings` (paramètres seuls), `--selftest` (test micro et modèle de 5 secondes).

## 🎛️ Paramètres

Stockés dans `%APPDATA%\OpenWispr\config.json` :

| Paramètre | Description |
|---|---|
| **Modèle Whisper** | `tiny` / `base` / `small` / `medium` / `large-v3` / `large-v3-turbo` |
| **Langue parlée** | Code fixe (`fr`, `en`, `ru`, …) ou `auto` |
| **Périphérique** | `CPU` ou `GPU` (si compilé avec `vulkan` / `cuda`) |
| **Beam** | `1` (plus rapide) à `5` (plus précis) |
| **Filtre silence (VAD)** | Silero VAD supprime les silences et limite les hallucinations |
| **Ponctuation auto** | Encourage virgules, points et majuscules |
| **Ponctuation vocale** | Commandes dictées (« comma », « new line », « запятая »…) |
| **Dictionnaire** | Noms et termes techniques séparés par des virgules |
| **Thème & langue** | Sombre / Clair + 15 langues d'interface (`auto` détecte Windows) |

## 🔐 Confidentialité & 📄 Licence

L'audio reste en mémoire vive et est supprimé aussitôt après transcription. Licence [MIT](LICENSE).
