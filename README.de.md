<div align="center">

# 🎙️ OpenWispr

**Kostenlose, systemweite Offline-Spracheingabe für Windows — natives Rust-Programm.**

Tastenkürzel gedrückt halten, sprechen, loslassen — Ihre Sprache wird lokal transkribiert und direkt in jedes aktive Fenster eingefügt. Eine freie Open-Source-Umsetzung der Kernidee von [Wispr Flow](https://wisprflow.ai/).

![platform](https://img.shields.io/badge/platform-Windows-0078D6)
![rust](https://img.shields.io/badge/rust-2024-orange)
![license](https://img.shields.io/badge/license-MIT-green)
![offline](https://img.shields.io/badge/100%25-offline-success)

[English](README.md) · **Deutsch** · [Français](README.fr.md) · [Español](README.es.md) · [Русский](README.ru.md) · [Українська](README.uk.md)

</div>

---

## 🖼️ Programmoberfläche

| Dunkles Design | Helles Design |
|---|---|
| ![OpenWispr Einstellungen (Dunkles Design)](docs/screenshots/settings-dark.png) | ![OpenWispr Einstellungen (Helles Design)](docs/screenshots/settings-light.png) |

## ✨ Funktionen

- ⚡ **Natives Rust-Binary** — sofortiger Start, einzelne `OpenWispr.exe` (~20 MB), kein Python oder Runtime erforderlich.
- 🔒 **100 % offline** — lokale Erkennung über [`whisper-rs`](https://docs.rs/whisper-rs) (`whisper.cpp`) und integriertes Silero VAD (`silero-vad-crs`). Audio verlässt niemals Ihren PC.
- 🌍 **Mehrsprachig** — erkennt ~90 Sprachen; Oberfläche in 15 GUS- und EU-Sprachen inkl. automatischer Windows-Spracherkennung.
- 🎨 **Modernes Einstellungsfenster** — `eframe`/`egui` mit hellem/dunklem Design, Live-Mikrofontest und integriertem Modell-Downloader.
- ⌨️ **Flexible Hotkeys** — Push-to-Talk (halten) oder Umschalter mit beliebiger Kombination aus `Ctrl`, `Win`, `Alt`, `Shift` (Standard `Ctrl+Win`).
- 📋 **Layout-unabhängiges Einfügen** — `Strg+V` über Virtual-Key `VK_V` (zuverlässig für Umlaute, Kyrillisch und Emojis) oder direkte `SendInput`-Unicode-Eingabe.
- 🛡️ **Einzelinstanz-Schutz** — verhindert doppelte Tray- oder Einstellungsfenster über Win32-Mutexe.
- 🚀 **Autostart** — optionaler stiller Start mit Windows über `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`.

## 🚀 Schnellstart

### Option A — Fertige `.exe` herunterladen (empfohlen)

1. Laden Sie die passende `.exe` von [Releases](../../releases) herunter:
   - `OpenWispr-v1.2.0-win-x64-cpu-avx2.exe` — empfohlen für moderne x64-CPUs (Intel Haswell+ / AMD Ryzen+).
   - `OpenWispr-v1.2.0-win-x64-cpu-portable.exe` — für alle 64-Bit-Windows-PCs.
   - `OpenWispr-v1.2.0-win-x64-cpu-openmp.exe` — AVX2 + OpenMP Multi-Thread-Build.
2. Starten Sie `OpenWispr.exe` — das Tray-Symbol wird beim Laden grau und danach **grün**.

> Beim ersten Start wird das gewählte GGML-Modell (~460 MB für `small`) nach `%USERPROFILE%\.cache\openwispr\models\` heruntergeladen. Danach komplett offline nutzbar.

### Option B — Aus dem Quellcode kompilieren

Voraussetzungen unter Windows:
- [Rust](https://rustup.rs/) (stable MSVC)
- Visual Studio 2022 Build Tools (MSVC + CMake)
- LLVM (`winget install LLVM.LLVM`)

```powershell
git clone https://github.com/Kinolog76/OpenWispr.git
cd OpenWispr
cargo test
cargo build --release
```

Optionale GPU-Builds (erfordern Vulkan SDK oder NVIDIA CUDA Toolkit):

```powershell
cargo build --release --features vulkan
cargo build --release --features cuda
```

## 🎧 Bedienung & CLI

1. `OpenWispr.exe` starten, bis das Symbol **grün** wird.
2. Cursor in ein beliebiges Textfeld setzen.
3. Hotkey (`Ctrl+Win`) gedrückt halten, sprechen und loslassen.
4. Während der Erkennung wird das Symbol **blau**, danach erscheint der Text.

**Linksklick** auf das Tray-Symbol öffnet die Einstellungen, **Rechtsklick → Beenden** schließt die App.

CLI-Parameter: `--settings` (nur Einstellungen), `--selftest` (5-Sekunden-Mikrofon- & Modelltest).

## 🎛️ Einstellungen

Gespeichert unter `%APPDATA%\OpenWispr\config.json`:

| Option | Beschreibung |
|---|---|
| **Whisper-Modell** | `tiny` / `base` / `small` / `medium` / `large-v3` / `large-v3-turbo` |
| **Sprache** | Fester Sprachcode (`de`, `en`, `ru`, …) oder `auto` |
| **Rechengerät** | `CPU` oder `GPU` (bei Build mit `vulkan` / `cuda`) |
| **Beam-Größe** | `1` (schnell) bis `5` (präziser) |
| **Stillefilter (VAD)** | Silero VAD entfernt Pausen und reduziert Halluzinationen |
| **Auto-Zeichensetzung** | Interpunktion und Großschreibung |
| **Gesprochene Satzzeichen** | Sprachbefehle wie „comma“, „new line“, «запятая» |
| **Eigenes Wörterbuch** | Kommagetrennte Namen und Fachbegriffe |
| **Design & Sprache** | Dunkel / Hell + 15 Oberflächensprachen (`auto` erkennt Windows-Sprache) |

## 🔐 Datenschutz & 📄 Lizenz

Audio wird nur lokal im Arbeitsspeicher verarbeitet und danach verworfen. Lizenz: [MIT](LICENSE).
