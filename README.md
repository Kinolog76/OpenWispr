<div align="center">

# 🎙️ OpenWispr (Rust)

**Free, offline, system-wide voice dictation for Windows — native Rust binary.**

Hold a hotkey, speak, release — your words are transcribed locally and typed
into whatever app has focus. A free, open-source take on the core
[Wispr Flow](https://wisprflow.ai/) experience.

![platform](https://img.shields.io/badge/platform-Windows-0078D6)
![rust](https://img.shields.io/badge/rust-2024-orange)
![license](https://img.shields.io/badge/license-MIT-green)
![offline](https://img.shields.io/badge/100%25-offline-success)

**English** · [Русский](README.ru.md)

</div>

---

## ✨ Features

- ⚡ **Native Rust binary** — instant startup, low memory footprint, single
  `OpenWispr.exe` with no Python runtime needed.
- 🗣️ **Dictate anywhere** — works in any window: browser, Word, chat apps, IDEs.
- 🔒 **Fully offline** — runs locally via
  [`whisper-rs`](https://docs.rs/whisper-rs) (`whisper.cpp`) and embedded
  Silero VAD (`silero-vad-crs`).
- 🌍 **Multilingual** — Russian, Ukrainian, English and ~90 more languages.
- ⌨️ **Your hotkey** — push-to-talk (hold) or toggle; any modifier combo (`Ctrl+Win` default).
- 🎛️ **Native Settings UI** — built with `eframe`/`egui`, click the tray icon to open.
- 🚀 **Autostart** — optional Windows startup via `HKCU\...\Run`.
- 📋 **Layout-proof paste** — `Ctrl+V` via virtual-key `VK_V`, reliable for Cyrillic and emoji.

## 🚀 Build & Run

### Windows build prerequisites

- [Rust](https://rustup.rs/) (stable MSVC)
- Visual Studio 2022 Build Tools (MSVC + CMake)
- LLVM (`winget install LLVM.LLVM`) for `whisper-rs-sys` `bindgen`

```powershell
cargo test
cargo run --release
```

Or run `scripts\run.bat` / `scripts\build.bat`.

Optional GPU backends (requires Vulkan SDK or CUDA Toolkit):

```powershell
cargo build --release --features vulkan
# or
cargo build --release --features cuda
```

> On first run, the GGML Whisper model (~460 MB for `small`) is downloaded to
> `%USERPROFILE%\.cache\openwispr\models\`.

## 📄 License

[MIT](LICENSE). Not affiliated with Wispr Flow.
