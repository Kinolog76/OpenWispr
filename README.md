<p align="center"><img src="docs/assets/logo.svg" width="96" alt="OpenWispr logo"></p>

<h1 align="center">OpenWispr</h1>

<p align="center"><b>Free offline voice dictation for Windows 10 and 11.</b><br>
Use a global push-to-talk hotkey to turn speech into text with Whisper running on your PC. Built in Rust for x64 and ARM64.</p>

<p align="center">
  <a href="https://github.com/Kinolog76/OpenWispr/releases/latest"><img src="https://img.shields.io/github/v/release/Kinolog76/OpenWispr?label=download" alt="Download OpenWispr for Windows"></a>
  <a href="https://github.com/Kinolog76/OpenWispr/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/Kinolog76/OpenWispr/ci.yml?branch=main&label=CI" alt="CI"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4" alt="Windows 10 and 11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-green" alt="MIT"></a>
</p>

<p align="center"><b>English</b> · <a href="README.de.md">Deutsch</a> · <a href="README.fr.md">Français</a> · <a href="README.es.md">Español</a> · <a href="README.ru.md">Русский</a> · <a href="README.uk.md">Українська</a></p>

<p align="center"><img src="docs/screenshots/settings-dark.png" alt="OpenWispr Settings window in the dark theme"></p>

## Why OpenWispr

**It stays out of your way.** Hold a hotkey in any editor, browser, terminal, or messenger, speak, and release — OpenWispr captures audio in memory, transcribes locally, and inserts text directly at your cursor without stealing focus or opening popups over your work.

**It works on every keyboard layout.** Instead of breaking Cyrillic, umlauts, accented characters, or emojis when your keyboard layout doesn't match what you dictated, OpenWispr places clean UTF-16 text into the clipboard and sends a physical virtual-key `Ctrl+V` (`VK_V`) chord (and can restore your previous clipboard right after), or types Unicode directly via `SendInput`.

**Your voice never leaves your PC.** Silence trimming (`silero-vad-crs`) and speech recognition (`whisper-rs` / `whisper.cpp`) run 100% offline inside a single standalone executable. No cloud APIs, no accounts, no Python runtime, and no telemetry.

**It keeps Windows clean.** Settings live in `%APPDATA%\OpenWispr\config.json` and GGML models live in `%USERPROFILE%\.cache\openwispr\models\`. Autostart only touches a single value under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` when you switch it on, and deletes it cleanly when you turn it off.

If OpenWispr is useful to you, a ⭐ on GitHub helps other people find it.

## Features

<table>
  <tr>
    <td width="50%"><img src="docs/screenshots/settings-dark.png" alt="OpenWispr dark theme"></td>
    <td width="50%"><img src="docs/screenshots/settings-light.png" alt="OpenWispr light theme"></td>
  </tr>
  <tr>
    <td>Dark theme with model downloader, cache badge, and live readiness pill.</td>
    <td>Light theme, matching the same DPI-aware <code>eframe</code>/<code>egui</code> design system.</td>
  </tr>
</table>

The screenshots show an earlier Settings layout that included the legacy precision selector.

**Recognition & Models**
- Whisper GGML models from `tiny` and `small` up to `large-v3` and `large-v3-turbo`, downloadable directly inside Settings with progress reporting and cached size readout.
- Embedded Silero VAD (`silero-vad-crs`) trims pauses before inference, cutting Whisper hallucinations on quiet clips and speeding up response time.
- Hallucination & filler-phrase filtering cleans up typical silence artifacts before text hits your cursor.
- Adjustable Beam size (`1` greedy fastest through `5` higher accuracy).
- CPU builds with AVX2 / OpenMP / Portable targets, plus optional GPU acceleration via `--features vulkan` or `--features cuda`.

**Text & Languages**
- Speech recognition across ~90 languages, either auto-detected or pinned to a fixed language code (`en`, `de`, `fr`, `es`, `ru`, `uk`, …) for faster, more accurate output.
- 15 CIS & EU interface localizations with automatic Windows language detection (`GetUserDefaultUILanguage`) and English fallback.
- Auto-punctuation prompt hint and optional spoken punctuation commands ("comma", "period", "new line", «запятая», «точка», …).
- Custom dictionary hint so Whisper spells product names, people, and technical terms accurately.

**Hotkeys & Insertion**
- Low-level global `WH_KEYBOARD_LL` keyboard hook supporting any combination of `Ctrl`, `Win`, `Alt`, and `Shift` (`Ctrl+Win` by default).
- Switch between Push-to-Talk (hold while speaking) and Toggle mode (tap to start, tap to stop).
- Clipboard paste (`VK_V`) with optional automatic clipboard restoration, or direct Unicode `SendInput` typing.
- Audio cues when recording starts or stops.

**Windows**
- Single-instance protection via Win32 named mutexes for both the background tray worker and the Settings window — re-launching focuses Settings instead of spawning duplicates.
- Color-coded tray status icon (grey while loading or after a model load error, green when ready, red while recording, blue while transcribing).
- Live microphone input selector and real-time level meter inside Settings › System.
- Optional silent startup with Windows under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` (no admin rights required).

## macOS preview

OpenWispr for macOS is a menu bar app for Apple Silicon and Intel Macs running macOS 13 or later. Download `OpenWispr-macOS.zip` from the [macOS beta release](https://github.com/Kinolog76/OpenWispr/releases/tag/macos-v1.2.2-beta.1), then extract and open `OpenWispr.app`. The beta uses an ad hoc signature and has no Apple notarization.

Open the microphone icon in the menu bar and select **Keyboard Permissions**. Allow **Input Monitoring** for the global shortcut, **Accessibility** for inserting text, and **Microphone** when macOS asks to record. Hold **Control+Command (⌃⌘)** to dictate and release to insert text. You can select **Control, Command, Option,** and **Shift** in Settings. Clipboard insertion uses **Command+V**.

## Windows installation

Choose one of the four [Windows installers](https://github.com/Kinolog76/OpenWispr/releases/latest). All include the required Visual C++ libraries and upgrade an existing installation in the same folder while preserving settings and cached GGML models.

- **Modern 64-bit Intel & AMD (`avx2`)**, `OpenWispr-Setup-Intel-AMD-AVX2.exe`: recommended for Intel Haswell+ and AMD Ryzen+ PCs.
- **Multi-threaded OpenMP (`openmp`)**, `OpenWispr-Setup-Intel-AMD-AVX2-OpenMP.exe`: AVX2 build with OpenMP threading (uses MSVC `vcomp140.dll`).
- **Universal 64-bit (`portable`)**, `OpenWispr-Setup-Intel-AMD.exe`: runs on any 64-bit x86_64 Windows PC without requiring AVX2.
- **ARM64 (`arm64`)**, `OpenWispr-Setup-ARM64.exe`: native build for Windows on ARM64 devices.

Builds are not code-signed yet, so Windows SmartScreen may ask for confirmation on the first run.

The release also includes `OpenWispr-<version>-source.zip` and `SHA256SUMS.txt`. Compare the output of `Get-FileHash -LiteralPath ".\filename" -Algorithm SHA256` with the corresponding line before running or extracting the download.

On first launch, OpenWispr downloads the selected GGML model (for example ~460 MB for `small`) into `%USERPROFILE%\.cache\openwispr\models\`. Speech recognition runs offline with a cached model.

<details>
<summary><b>CLI flags &amp; tray controls</b></summary>

| Command / Action | Behavior |
| --- | --- |
| `OpenWispr.exe` | Start in the system tray and listen for your hotkey |
| `OpenWispr.exe --settings` | Open the Settings window directly |
| `OpenWispr.exe --selftest` | Record 5 seconds from the configured microphone and print the recognized text |
| Left-click tray icon | Open Settings |
| Right-click tray icon → Exit | Quit OpenWispr |

</details>

## Usage & Settings

1. Run `OpenWispr.exe` and wait until the tray icon turns **green**.
2. Click into any text field (editor, browser, terminal, Word, messenger).
3. Hold your hotkey (default `Ctrl+Win`), speak, and release.
4. The tray icon turns **blue** while transcribing and inserts your text at the cursor.

<details>
<summary><b>All settings stored in %APPDATA%\OpenWispr\config.json</b></summary>

| Setting | Description |
| --- | --- |
| **Whisper model** | `tiny` / `base` / `small` / `medium` / `large-v3` / `large-v3-turbo` |
| **Speech language** | Fixed language code (`en`, `de`, `fr`, `es`, `ru`, `uk`, …) or `auto` |
| **Compute device** | `CPU` or `GPU` (when compiled with `vulkan` or `cuda` features) |
| **Beam size** | `1` (fastest greedy) to `5` (more accurate beam search) |
| **Silence filter (VAD)** | Silero VAD trims pauses and cuts hallucinations |
| **Auto punctuation** | Encourages punctuation and sentence capitalization |
| **Spoken punctuation** | Converts spoken commands ("comma", "new line", «запятая», …) |
| **Custom dictionary** | Comma-separated names, brands, and technical terms |
| **Hotkey &amp; mode** | Any `Ctrl`/`Win`/`Alt`/`Shift` combo; Push-to-Talk or Toggle |
| **Text insertion** | Clipboard `Ctrl+V` (with optional restore) or `SendInput` Unicode |
| **Microphone &amp; autostart** | Input device picker with level meter and `HKCU` Run toggle |
| **Theme &amp; UI language** | Dark / Light theme + 15 UI languages (`auto` matches Windows) |

</details>

## FAQ

In Settings, choose the model and speech language, then save. The first model download requires internet access and sufficient disk space. If loading fails repeatedly, close OpenWispr, remove the affected `ggml-*.bin` from the cache and retry.

<details>
<summary><b>Which .exe should I download for Intel, AMD, or ARM64?</b></summary>

Both Intel and AMD desktop/laptop processors use `x64` (`x86_64` / `AMD64`). Use `OpenWispr-Setup-Intel-AMD-AVX2.exe` for modern Intel (Haswell+) and AMD (Ryzen+) CPUs, `OpenWispr-Setup-Intel-AMD.exe` for older 64-bit hardware without AVX2, and `OpenWispr-Setup-ARM64.exe` for Windows on ARM64 PCs.

</details>

<details>
<summary><b>What does OpenWispr change on my system, and how do I remove it?</b></summary>

OpenWispr installs no drivers, kernel modules, or background services, and needs no administrator privileges. Settings are written to `%APPDATA%\OpenWispr\config.json` and downloaded Whisper models to `%USERPROFILE%\.cache\openwispr\models\`. Only if you turn on **Start with Windows**, it writes one entry under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` (and removes it when you switch it off).

To remove OpenWispr completely: turn off **Start with Windows**, exit from the tray icon, and delete the `.exe` along with `%APPDATA%\OpenWispr` and `%USERPROFILE%\.cache\openwispr`.

</details>

<details>
<summary><b>Why does GPU mode say it falls back to CPU?</b></summary>

Prebuilt CPU release binaries do not bundle Vulkan or CUDA runtimes. If you have the Vulkan SDK or NVIDIA CUDA Toolkit installed, compile from source with `--features vulkan` (works on AMD, NVIDIA, and Intel GPUs) or `--features cuda` (NVIDIA).

</details>

## Building from source

Prerequisites on Windows 10 or 11: [Rust 1.95+](https://rustup.rs/) (MSVC toolchain), Visual Studio 2022 Build Tools (MSVC + CMake), and LLVM (`winget install LLVM.LLVM`) for `whisper-rs-sys` bindings.

```powershell
git clone https://github.com/Kinolog76/OpenWispr.git
cd OpenWispr
$env:LIBCLANG_PATH = "C:\Program Files\LLVM\bin"
cargo test --locked
cargo build --release --locked
```

Run the commands in Developer PowerShell with CMake on PATH. The executable is built at `target\release\OpenWispr.exe`.

Optional GPU or OpenMP builds (require Vulkan SDK or NVIDIA CUDA Toolkit for GPU):

```powershell
cargo build --release --locked --features vulkan
cargo build --release --locked --features cuda
cargo build --release --locked --features openmp
```

| Path | |
| --- | --- |
| `Cargo.toml` | Crate dependencies and optional features (`vulkan`, `cuda`, `openmp`) |
| `build.rs` | Generates and embeds the Windows application icon into the binary |
| `src/main.rs` | Entry point and CLI dispatch (`--settings`, `--selftest`) |
| `src/config.rs` | JSON settings (`%APPDATA%\OpenWispr`) and `HKCU` Run autostart |
| `src/i18n.rs` | 15 CIS/EU localizations and Windows UI language auto-detection |
| `src/audio.rs` | WASAPI microphone capture, 16 kHz resampling, and live meter (`cpal`) |
| `src/vad.rs` | Zero-dependency Silero VAD voice activity filtering (`silero-vad-crs`) |
| `src/transcriber.rs` | GGML model downloader and Whisper inference (`whisper-rs`) |
| `src/textproc.rs` | Hallucination/filler cleanup, spoken punctuation, capitalization |
| `src/win_input.rs` | Global `WH_KEYBOARD_LL` hotkey hook, `VK_V` paste, `SendInput`, audio cues |
| `src/single_instance.rs` | Win32 named-mutex guards preventing duplicate tray/settings processes |
| `src/tray.rs` | System tray icon, menu, and background recording/transcription worker |
| `src/ui.rs` | Unified reusable `egui` component kit and light/dark palettes |
| `src/settings_ui.rs` | DPI-aware Settings window (`eframe`/`egui`) |

Bug reports and pull requests are welcome on [GitHub Issues](https://github.com/Kinolog76/OpenWispr/issues).

## Acknowledgements

OpenWispr is powered by [whisper-rs](https://docs.rs/whisper-rs) ([whisper.cpp](https://github.com/ggerganov/whisper.cpp)), [silero-vad-crs](https://crates.io/crates/silero-vad-crs), [eframe / egui](https://github.com/emilk/egui), [cpal](https://github.com/RustAudio/cpal), and [tray-icon](https://github.com/tauri-apps/tray-icon). The workflow is inspired by [Wispr Flow](https://wisprflow.ai/).

## Privacy

OpenWispr collects zero telemetry and never sends audio or transcribed text anywhere. Audio is recorded in RAM, transcribed locally on your CPU or GPU, and immediately discarded. The only network request OpenWispr ever makes is the one-time download of the Whisper GGML model file you choose from Hugging Face when it is not yet in `%USERPROFILE%\.cache\openwispr\models\`.

## License

[MIT](LICENSE). Not affiliated with Wispr Flow.
