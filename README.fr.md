<p align="center"><img src="docs/assets/logo.svg" width="96" alt="Logo OpenWispr"></p>

<h1 align="center">OpenWispr</h1>

<p align="center"><b>Dictée vocale pour Windows qui fonctionne partout, 100 % hors ligne.</b><br>
Inférence Whisper locale, écrit en Rust, un seul exécutable d'environ 20 Mo.</p>

<p align="center">
  <a href="https://github.com/Kinolog76/OpenWispr/releases"><img src="https://img.shields.io/github/v/release/Kinolog76/OpenWispr?label=download" alt="Dernière version"></a>
  <a href="https://github.com/Kinolog76/OpenWispr/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/Kinolog76/OpenWispr/ci.yml?branch=main&label=CI" alt="CI"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4" alt="Windows 10 et 11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-green" alt="MIT"></a>
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.de.md">Deutsch</a> · <b>Français</b> · <a href="README.es.md">Español</a> · <a href="README.ru.md">Русский</a> · <a href="README.uk.md">Українська</a></p>

<p align="center"><img src="docs/screenshots/settings-dark.png" alt="Paramètres OpenWispr en thème sombre"></p>

## Pourquoi OpenWispr

**Il reste discret.** Maintenez un raccourci dans n'importe quel éditeur, navigateur, terminal ou messagerie, parlez puis relâchez : OpenWispr enregistre en RAM, transcrit localement et insère le texte directement au curseur sans voler le focus.

**Il respecte chaque disposition de clavier.** Plutôt que de corrompre accents, cyrillique ou émojis selon la langue clavier active, OpenWispr place du texte UTF-16 propre dans le presse-papiers et envoie une touche physique `Ctrl+V` (`VK_V`, avec restauration optionnelle du presse-papiers), ou saisit directement en Unicode via `SendInput`.

**Votre voix ne quitte jamais votre PC.** La détection de silence (`silero-vad-crs`) et Whisper (`whisper-rs` / `whisper.cpp`) fonctionnent hors ligne dans un seul binaire autonome. Sans API cloud, sans Python et sans télémétrie.

**Il laisse Windows propre.** Les réglages sont stockés dans `%APPDATA%\OpenWispr\config.json` et les modèles GGML dans `%USERPROFILE%\.cache\openwispr\models\`. Le démarrage automatique n'ajoute qu'une clé sous `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` lorsque vous l'activez.

Si OpenWispr vous est utile, une ⭐ sur GitHub aide d'autres personnes à le découvrir.

## Fonctionnalités

<table>
  <tr>
    <td width="50%"><img src="docs/screenshots/settings-dark.png" alt="Thème sombre"></td>
    <td width="50%"><img src="docs/screenshots/settings-light.png" alt="Thème clair"></td>
  </tr>
  <tr>
    <td>Thème sombre avec gestion des modèles, état du cache et indicateur prêt.</td>
    <td>Thème clair reposant sur le même système d'interface <code>eframe</code>/<code>egui</code>.</td>
  </tr>
</table>

Les captures montrent une ancienne présentation des paramètres avec le sélecteur de précision.

**Reconnaissance & Modèles**
- Modèles GGML Whisper de `tiny` et `small` à `large-v3` et `large-v3-turbo`, téléchargeables directement depuis les paramètres.
- Silero VAD intégré (`silero-vad-crs`) coupe les silences avant l'inférence, limitant les hallucinations et réduisant la latence.
- Beam Search réglable (`1` à `5`), builds CPU AVX2 / OpenMP / Portable et option GPU (`--features vulkan` ou `--features cuda`).

**Texte & Langues**
- ~90 langues reconnues (détection automatique ou code fixe `fr`, `en`, `de`, `es`, `ru`, `uk`…).
- Interface en 15 langues CEI & UE avec détection automatique de la langue Windows (anglais en secours).
- Ponctuation automatique, commandes vocales (« comma », « new line », « запятая »…) et dictionnaire personnalisé.

**Raccourcis & Windows**
- Hook global `WH_KEYBOARD_LL` pour toute combinaison `Ctrl`, `Win`, `Alt`, `Shift` (`Ctrl+Win` par défaut), mode Push-to-Talk ou Bascule.
- Protection d'instance unique (mutex Win32), icône de statut dans la barre des tâches, test micro en direct et démarrage silencieux sans droits administrateur.

## Installation

Lancez [OpenWispr-Setup.exe](https://github.com/Kinolog76/OpenWispr/releases/latest/download/OpenWispr-Setup.exe). Le programme choisit la version pour Intel/AMD ou Windows sur ARM64, fournit les bibliothèques Visual C++ et met à jour une installation existante dans le même dossier. Vos réglages et modèles téléchargés sont conservés.

Les versions portables se lancent directement depuis le fichier EXE téléchargé.

- **Intel & AMD 64 bits modernes (`avx2`)**, `OpenWispr-Portable-Intel-AMD-AVX2.exe` : recommandé pour Intel Haswell+ et AMD Ryzen+.
- **OpenMP multithread (`openmp`)**, `OpenWispr-Portable-Intel-AMD-AVX2-OpenMP.exe` : AVX2 + OpenMP (nécessite `vcomp140.dll`).
- **Universel 64 bits (`portable`)**, `OpenWispr-Portable-Intel-AMD.exe` : compatible avec tout PC Windows x86_64.
- **ARM64 (`arm64`)**, `OpenWispr-Portable-ARM64.exe` : version native pour Windows sur ARM64.

Les exécutables ne sont pas encore signés. SmartScreen peut demander confirmation au premier lancement.

Si Windows signale au lancement d’une version portable une DLL manquante, installez [Microsoft Visual C++ Redistributable v14](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist/) pour l’architecture de votre exécutable. La version OpenMP utilise aussi `VCOMP140.dll` fourni par ce paquet.

La version comprend l’archive du code source `OpenWispr-<version>-source.zip` et `SHA256SUMS.txt`. Avant d’exécuter ou d’extraire le téléchargement, comparez le résultat de `Get-FileHash -LiteralPath ".\fichier" -Algorithm SHA256` avec la ligne correspondante.

<details>
<summary><b>Options CLI &amp; barre système</b></summary>

| Commande / Action | Effet |
| --- | --- |
| `OpenWispr.exe` | Lancer en arrière-plan dans la zone de notification |
| `OpenWispr.exe --settings` | Ouvrir directement la fenêtre des paramètres |
| `OpenWispr.exe --selftest` | Enregistrer cinq secondes avec le micro sélectionné et afficher le texte reconnu |
| Clic gauche / Clic droit → Quitter | Ouvrir les paramètres / Fermer l'application |

</details>

## Utilisation & Paramètres

1. Lancez `OpenWispr.exe` et attendez que l'icône devienne **verte**.
2. Placez le curseur dans n'importe quel champ texte.
3. Maintenez `Ctrl+Win`, parlez puis relâchez — l'icône passe au **bleu** pendant la transcription avant d'insérer le texte.

<details>
<summary><b>Paramètres enregistrés dans %APPDATA%\OpenWispr\config.json</b></summary>

| Paramètre | Description |
| --- | --- |
| **Modèle Whisper** | `tiny` / `base` / `small` / `medium` / `large-v3` / `large-v3-turbo` |
| **Langue parlée** | Code fixe (`fr`, `en`, `ru`, …) ou `auto` |
| **Périphérique** | `CPU` ou `GPU` (si compilé avec `vulkan` / `cuda`) |
| **Beam &amp; VAD** | Largeur de faisceau (`1..5`) et filtre de silence Silero VAD |
| **Ponctuation &amp; Dictionnaire** | Ponctuation auto, commandes vocales et noms personnalisés |
| **Raccourci &amp; Insertion** | Push-to-Talk / Bascule, presse-papiers `VK_V` ou `SendInput` |
| **Thème &amp; Langue UI** | Sombre / Clair + 15 langues (`auto` détecte Windows) |

</details>

## FAQ

<details>
<summary><b>Quel fichier choisir pour Intel, AMD ou ARM64 ?</b></summary>

Les processeurs Intel et AMD utilisent tous deux l'architecture `x64` (`AMD64`). Utilisez `OpenWispr-Portable-Intel-AMD-AVX2.exe` sur Intel/AMD modernes, `OpenWispr-Portable-Intel-AMD.exe` sans AVX2, et `OpenWispr-Portable-ARM64.exe` sur PC Windows ARM64.

</details>

<details>
<summary><b>Que modifie OpenWispr sur le système et comment le supprimer ?</b></summary>

Aucun pilote ni service administrateur. Tout réside dans `%APPDATA%\OpenWispr\config.json` et `%USERPROFILE%\.cache\openwispr\models\`, plus une clé `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` uniquement si le démarrage automatique est activé. Pour désinstaller : désactivez le démarrage auto, quittez l'icône et supprimez l'exe et ces deux dossiers.

</details>

## Compilation depuis les sources

Prérequis sous Windows 10/11 : [Rust 1.95+](https://rustup.rs/) (MSVC), Visual Studio 2022 Build Tools (MSVC + CMake) et LLVM (`winget install LLVM.LLVM`).

```powershell
git clone https://github.com/Kinolog76/OpenWispr.git
cd OpenWispr
$env:LIBCLANG_PATH = "C:\Program Files\LLVM\bin"
cargo test --locked
cargo build --release --locked
```

Exécutez les commandes dans Developer PowerShell avec CMake dans PATH. L’exécutable sera créé dans `target\release\OpenWispr.exe`.

Options : `--features vulkan`, `--features cuda`, `--features openmp`.

## Remerciements, Confidentialité & Licence

Basé sur [whisper-rs](https://docs.rs/whisper-rs) (`whisper.cpp`), [silero-vad-crs](https://crates.io/crates/silero-vad-crs), [eframe / egui](https://github.com/emilk/egui), [cpal](https://github.com/RustAudio/cpal) et [tray-icon](https://github.com/tauri-apps/tray-icon). Inspiré par [Wispr Flow](https://wisprflow.ai/).

L'audio reste en mémoire vive et est supprimé aussitôt après transcription ; la seule requête réseau sert à télécharger une fois le modèle GGML choisi depuis Hugging Face. Licence [MIT](LICENSE). Non affilié à Wispr Flow.
