<div align="center">

# 🎙️ OpenWispr (Rust)

**Бесплатный офлайн-голосовой ввод текста для Windows — нативный бинарник на Rust.**

Зажми клавишу, говори, отпусти — речь распознаётся локально и вставляется
в любое активное окно. Свободная open-source-версия идеи
[Wispr Flow](https://wisprflow.ai/).

![platform](https://img.shields.io/badge/platform-Windows-0078D6)
![rust](https://img.shields.io/badge/rust-2024-orange)
![license](https://img.shields.io/badge/license-MIT-green)
![offline](https://img.shields.io/badge/100%25-offline-success)

[English](README.md) · **Русский**

</div>

---

## ✨ Возможности

- ⚡ **Нативный бинарник на Rust** — мгновенный запуск, низкое потребление памяти,
  один исполняемый файл `OpenWispr.exe` без Python и виртуальных окружений.
- 🗣️ **Ввод в любом окне** — браузер, Word, мессенджеры, IDE.
- 🔒 **Полностью офлайн** — распознавание локально через
  [`whisper-rs`](https://docs.rs/whisper-rs) (`whisper.cpp`) и встроенный
  Silero VAD (`silero-vad-crs`). Без облака и подписок.
- 🌍 **Много языков** — русский, украинский, английский и ещё ~90.
- ⌨️ **Свой хоткей** — зажать-и-держать или переключатель; любая комбинация
  модификаторов (`Ctrl+Win` по умолчанию).
- 🎛️ **Нативное окно настроек** — на базе `eframe`/`egui` по клику на иконку в трее.
- 🚀 **Автозапуск** — опционально через `HKCU\...\Run`.
- 🔔 **Статус по цвету иконки** — серая (загрузка), зелёная (готов),
  красная (запись), синяя (обработка).
- 📋 **Вставка под любую раскладку** — через буфер обмена (`Ctrl+V` по
  виртуальному коду `VK_V`), надёжно для кириллицы и эмодзи.

## 🚀 Сборка и запуск из исходников

### Требования для сборки на Windows

- [Rust](https://rustup.rs/) (stable MSVC)
- Visual Studio 2022 Build Tools (MSVC + CMake)
- LLVM (`winget install LLVM.LLVM`) — для `bindgen` при сборке `whisper-rs-sys`

### Запуск

```powershell
cargo test
cargo run --release
```

Либо двойной клик по **`scripts\run.bat`** (или **`scripts\build.bat`** для сборки `dist\OpenWispr\OpenWispr.exe`).

Доступные флаги CLI:
- `OpenWispr.exe` — запуск в системном трее
- `OpenWispr.exe --settings` — открыть окно настроек
- `OpenWispr.exe --selftest` — записать 5 секунд с микрофона и вывести распознанный текст

### Опциональное GPU-ускорение (Vulkan / CUDA)

При наличии Vulkan SDK или CUDA Toolkit можно собрать бинарник с аппаратным ускорением:

```powershell
cargo build --release --features vulkan
# или для NVIDIA CUDA:
cargo build --release --features cuda
```

> При первом запуске приложение автоматически скачивает GGML-модель Whisper
> (~460 МБ для `small`) в `%USERPROFILE%\.cache\openwispr\models\`.

## 📁 Структура проекта

```
src/
  main.rs          Точка входа и CLI (--settings, --selftest)
  config.rs        Конфигурация %APPDATA%\OpenWispr\config.json и автозапуск
  audio.rs         Захват аудио (cpal), выбор микрофона и ресемплинг в 16 кГц
  vad.rs           Фильтр тишины Silero VAD (silero-vad-crs)
  transcriber.rs   Загрузка моделей и распознавание через whisper-rs
  textproc.rs      Постобработка текста, удаление филлеров/галлюцинаций, голосовая пунктуация
  win_input.rs     Глобальный хук клавиш (WH_KEYBOARD_LL), SendInput, буфер обмена
  tray.rs          Иконка и меню в системном трее
  settings_ui.rs   Окно настроек на eframe/egui
```

## 📄 Лицензия

[MIT](LICENSE). Не связано с Wispr Flow.
