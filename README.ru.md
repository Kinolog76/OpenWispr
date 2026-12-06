<div align="center">

# 🎙️ OpenWispr

**Бесплатный офлайн-голосовой ввод текста для Windows — нативное приложение на Rust.**

Зажми клавишу, говори, отпусти — речь распознаётся локально и вставляется в любое активное окно. Свободная open-source-версия идеи [Wispr Flow](https://wisprflow.ai/).

![platform](https://img.shields.io/badge/platform-Windows-0078D6)
![rust](https://img.shields.io/badge/rust-2024-orange)
![license](https://img.shields.io/badge/license-MIT-green)
![offline](https://img.shields.io/badge/100%25-offline-success)

[English](README.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Español](README.es.md) · **Русский** · [Українська](README.uk.md)

</div>

---

## 🖼️ Интерфейс

| Тёмная тема | Светлая тема |
|---|---|
| ![Настройки OpenWispr (Тёмная тема)](docs/screenshots/settings-dark.png) | ![Настройки OpenWispr (Светлая тема)](docs/screenshots/settings-light.png) |

## ✨ Возможности

- ⚡ **Нативный бинарник на Rust** — мгновенный старт, один файл `OpenWispr.exe` (~20 МБ) без Python и виртуальных окружений.
- 🔒 **100% офлайн** — локальное распознавание через [`whisper-rs`](https://docs.rs/whisper-rs) (`whisper.cpp`) и встроенный Silero VAD (`silero-vad-crs`). Звук не покидает компьютер.
- 🌍 **Мультиязычность** — распознаёт ~90 языков; интерфейс на 15 языках СНГ и ЕС с автоопределением языка Windows (фоллбек на английский).
- 🎨 **Современный UI настроек** — на базе `eframe`/`egui` с тёмной и светлой темами, живой проверкой микрофона и загрузкой моделей с прогресс-баром.
- ⌨️ **Свой хоткей** — зажать-и-держать (Push-to-Talk) или переключатель; любая комбинация `Ctrl`, `Win`, `Alt`, `Shift` (по умолчанию `Ctrl+Win`).
- 📋 **Вставка под любую раскладку** — `Ctrl+V` по виртуальному коду `VK_V` (надёжно для кириллицы и эмодзи) или посимвольный ввод `SendInput` Unicode.
- 🛡️ **Защита от дублей** — нельзя запустить больше одного экземпляра в трее и больше одного окна настроек (Win32 mutex).
- 🚀 **Автозапуск** — тихий старт с Windows через `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`.

## 🚀 Быстрый старт

### Вариант А — скачать готовый `.exe` (рекомендуется)

1. Скачайте подходящий `.exe` со страницы [Releases](../../releases):
   - `OpenWispr-v1.2.0-win-x64-cpu-avx2.exe` — рекомендуется для современных x64-процессоров (Intel Haswell+ / AMD Ryzen+).
   - `OpenWispr-v1.2.0-win-x64-cpu-portable.exe` — универсальная сборка для любых 64-битных ПК на Windows.
   - `OpenWispr-v1.2.0-win-x64-cpu-openmp.exe` — сборка AVX2 + OpenMP для многопоточного ускорения на CPU.
2. Запустите `OpenWispr.exe` — иконка в трее сначала серая (загрузка модели), затем **зелёная** (готов).

> При первом запуске выбранная GGML-модель (~460 МБ для `small`) скачивается в `%USERPROFILE%\.cache\openwispr\models\`. Дальше всё работает полностью офлайн.

### Вариант Б — сборка из исходников

Требования на Windows:
- [Rust](https://rustup.rs/) (stable MSVC)
- Visual Studio 2022 Build Tools (MSVC + CMake)
- LLVM (`winget install LLVM.LLVM`) для `bindgen` (`whisper-rs-sys`)

```powershell
git clone https://github.com/Kinolog76/OpenWispr.git
cd OpenWispr
cargo test
cargo build --release
```

Опциональные GPU-сборки (требуют установленный Vulkan SDK или NVIDIA CUDA Toolkit):

```powershell
cargo build --release --features vulkan
cargo build --release --features cuda
```

## 🎧 Как пользоваться и CLI

1. Запустите `OpenWispr.exe` и дождитесь **зелёной** иконки в трее.
2. Поставьте курсор в любое поле ввода (браузер, IDE, Word, мессенджер).
3. Зажмите хоткей (`Ctrl+Win`), продиктуйте текст и отпустите.
4. Иконка станет **синей** на время распознавания, затем текст вставится у курсора.

**Левый клик по иконке в трее** — окно настроек. **Правый клик → Выход** — закрыть программу.

Флаги CLI: `--settings` (только окно настроек), `--selftest` (тест микрофона и распознавания 5 сек).

## 🎛️ Настройки

Хранятся в `%APPDATA%\OpenWispr\config.json` и редактируются через интерфейс:

| Настройка | Описание |
|---|---|
| **Модель Whisper** | `tiny` / `base` / `small` / `medium` / `large-v3` / `large-v3-turbo` |
| **Язык речи** | Фиксированный код (`ru`, `uk`, `en`, `de`, …) или `auto` |
| **Устройство** | `CPU` или `GPU` (при сборке с `vulkan` / `cuda`) |
| **Ширина луча (Beam)** | `1` — быстрее (Greedy), `5` — точнее (Beam Search) |
| **Фильтр тишины (VAD)** | Silero VAD вырезает паузы и снижает количество галлюцинаций |
| **Автопунктуация** | Помогает модели ставить запятые, точки и заглавные буквы |
| **Голосовые команды** | «запятая», «точка», «новая строка», "comma", "new line" и др. |
| **Свой словарь** | Имена и термины через запятую |
| **Тема и язык UI** | Тёмная / светлая тема + 15 языков интерфейса (`auto` берёт язык Windows) |

## 📁 Структура проекта

```text
Cargo.toml               Зависимости и фичи (vulkan, cuda, openmp)
build.rs                 Генерация и вшивание иконки приложения в .exe
src/
  main.rs                Точка входа и CLI (--settings, --selftest)
  config.rs              Конфигурация %APPDATA%\OpenWispr и автозапуск в реестре
  i18n.rs                15 локализаций (СНГ + ЕС) и автоопределение языка Windows
  audio.rs               Захват аудио (cpal), ресемплинг в 16 кГц и тест микрофона
  vad.rs                 Фильтр тишины Silero VAD (silero-vad-crs)
  transcriber.rs         Загрузка GGML-моделей и распознавание через whisper-rs
  textproc.rs            Удаление филлеров/галлюцинаций, голосовая пунктуация
  win_input.rs           Хук клавиш WH_KEYBOARD_LL, SendInput, буфер обмена
  single_instance.rs     Защита от запуска второго экземпляра (Win32 mutex)
  tray.rs                Иконка/меню в трее и фоновый воркер распознавания
  ui.rs                  Единая библиотека переиспользуемых UI-компонентов (egui)
  settings_ui.rs         Окно настроек
```

## 🔐 Приватность и 📄 Лицензия

Аудио пишется в оперативную память, распознаётся локально и сразу отбрасывается. Единственный сетевой запрос — разовое скачивание выбранной модели.

Лицензия [MIT](LICENSE). Не связано с Wispr Flow.
