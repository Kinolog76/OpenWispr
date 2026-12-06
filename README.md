<div align="center">

# 🎙️ OpenWispr

**Free, offline, system-wide voice dictation for Windows — native Rust binary.**

Hold a hotkey, speak, release — your words are transcribed locally and inserted into whatever window has focus. A free, open-source take on the core [Wispr Flow](https://wisprflow.ai/) experience.

![platform](https://img.shields.io/badge/platform-Windows-0078D6)
![rust](https://img.shields.io/badge/rust-2024-orange)
![license](https://img.shields.io/badge/license-MIT-green)
![offline](https://img.shields.io/badge/100%25-offline-success)

**English** · [Deutsch](README.de.md) · [Français](README.fr.md) · [Español](README.es.md) · [Русский](README.ru.md) · [Українська](README.uk.md)

</div>

---

## 🖼️ Interface

| Dark theme | Light theme |
|---|---|
| ![OpenWispr Settings (Dark theme)](docs/screenshots/settings-dark.png) | ![OpenWispr Settings (Light theme)](docs/screenshots/settings-light.png) |

## ✨ Features

- ⚡ **Native Rust binary** — instant startup, single standalone `OpenWispr.exe` (~20 MB), no Python or external runtime required.
- 🔒 **100% offline** — speech recognition runs locally via [`whisper-rs`](https://docs.rs/whisper-rs) (`whisper.cpp`) and embedded Silero VAD (`silero-vad-crs`). Your audio never leaves your PC.
- 🌍 **Multilingual speech & UI** — recognizes ~90 languages; UI supports 15 CIS & EU languages with automatic Windows system language detection (English fallback).
- 🎨 **Modern Settings UI** — built with `eframe`/`egui` featuring dark & light themes, live microphone level test, and in-app model downloader with progress bar.
- ⌨️ **Flexible hotkeys** — push-to-talk (hold) or toggle (tap on/off) with any combination of `Ctrl`, `Win`, `Alt`, `Shift` (default `Ctrl+Win`).
- 📋 **Layout-proof insertion** — clipboard `Ctrl+V` via virtual-key `VK_V` (reliable for Cyrillic, accented characters, and emoji on any keyboard layout) or direct `SendInput` Unicode typing.
- 🛡️ **Single-instance guard** — prevents duplicate tray/settings windows via Win32 named mutexes; re-launching focuses Settings.
- 🚀 **Windows autostart** — optional silent launch at sign-in via `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`.

## 🚀 Quick Start

### Option A — Download release binary (recommended)

1. Download the `.exe` matching your hardware from [Releases](../../releases):
   - `OpenWispr-v1.2.0-win-x64-cpu-avx2.exe` — recommended for modern x64 CPUs (Intel Haswell+ / AMD Ryzen+).
   - `OpenWispr-v1.2.0-win-x64-cpu-portable.exe` — compatible with any 64-bit x86_64 Windows PC.
   - `OpenWispr-v1.2.0-win-x64-cpu-openmp.exe` — AVX2 + OpenMP multi-threaded CPU build.
2. Run the executable — the tray icon turns grey while loading/downloading the model, then **green** when ready.

> First launch downloads the selected Whisper GGML model (~460 MB for `small`) to `%USERPROFILE%\.cache\openwispr\models\`. Internet is required once; afterwards everything works offline.

### Option B — Build from source

Prerequisites on Windows:
- [Rust](https://rustup.rs/) (stable MSVC toolchain)
- Visual Studio 2022 Build Tools (MSVC + CMake)
- LLVM (`winget install LLVM.LLVM`) for `whisper-rs-sys` bindings

```powershell
git clone https://github.com/Kinolog76/OpenWispr.git
cd OpenWispr
cargo test
cargo build --release
```

Optional GPU builds (require Vulkan SDK or NVIDIA CUDA Toolkit):

```powershell
cargo build --release --features vulkan
cargo build --release --features cuda
```

## 🎧 Usage & CLI

1. Launch `OpenWispr.exe` — wait until the tray icon turns **green**.
2. Place your cursor in any text input field (browser, IDE, Word, messenger).
3. Hold your hotkey (default `Ctrl+Win`), speak, and release.
4. The icon turns **blue** during transcription and inserts the text at your cursor.

**Left-click the tray icon** to open Settings. **Right-click → Exit** to quit.

CLI flags:
- `OpenWispr.exe` — run in the system tray
- `OpenWispr.exe --settings` — open the Settings window directly
- `OpenWispr.exe --selftest` — record 5 seconds from the microphone and print the recognized text

## 🎛️ Settings

Stored in `%APPDATA%\OpenWispr\config.json` and editable from the Settings window:

| Setting | Description |
|---|---|
| **Whisper model** | `tiny` / `base` / `small` / `medium` / `large-v3` / `large-v3-turbo` |
| **Speech language** | Specific language code (`ru`, `en`, `de`, `uk`, …) or `auto` |
| **Compute device** | `CPU` or `GPU` (when built with `vulkan` / `cuda`) |
| **Beam size** | `1` (fastest greedy) to `5` (higher accuracy) |
| **Silence filter (VAD)** | Embedded Silero VAD trims pauses and cuts hallucinations |
| **Auto punctuation** | Nudges Whisper to output punctuation and capitalization |
| **Spoken punctuation** | Converts spoken commands ("comma", "new line", «запятая», …) |
| **Custom dictionary** | Comma-separated names, brands, and technical terms |
| **Hotkey & mode** | Any modifier combo; Push-to-Talk or Toggle |
| **Text insertion** | Clipboard `Ctrl+V` (with optional restore) or `SendInput` Unicode |
| **Interface & theme** | Dark / Light theme + 15 UI languages (`auto` detects Windows language) |

## 📁 Project Structure

```text
Cargo.toml               Dependencies and build features (vulkan, cuda, openmp)
build.rs                 Generates and embeds the Windows application icon
src/
  main.rs                Entry point and CLI (--settings, --selftest)
  config.rs              JSON config (%APPDATA%\OpenWispr) & Windows Registry autostart
  i18n.rs                15 CIS/EU localizations + Windows UI language auto-detection
  audio.rs               WASAPI microphone capture, resampling, and live mic monitor (cpal)
  vad.rs                 Zero-dependency Silero VAD filtering (silero-vad-crs)
  transcriber.rs         GGML model downloader and Whisper inference (whisper-rs)
  textproc.rs            Hallucination/filler cleanup, spoken punctuation, capitalization
  win_input.rs           Global WH_KEYBOARD_LL hotkey hook, SendInput, clipboard, beeps
  single_instance.rs     Win32 named-mutex guards for tray & settings window
  tray.rs                System tray icon, menu, and background transcription worker
  ui.rs                  Unified reusable UI design system (egui)
  settings_ui.rs         DPI-aware Settings window
```

## 🔐 Privacy & 📄 License

Audio is recorded in memory, transcribed locally on your device, and immediately discarded. The only network request is downloading the GGML Whisper model on first run.

Licensed under [MIT](LICENSE). Not affiliated with Wispr Flow.
