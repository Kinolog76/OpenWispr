<div align="center">

# 🎙️ OpenWispr

**Безкоштовне офлайн-голосове введення тексту для Windows — нативний бінарник на Rust.**

Затисни клавішу, говори, відпусти — мовлення розпізнається локально та вставляється в будь-яке активне вікно. Вільна open-source-версія ідеї [Wispr Flow](https://wisprflow.ai/).

![platform](https://img.shields.io/badge/platform-Windows-0078D6)
![rust](https://img.shields.io/badge/rust-2024-orange)
![license](https://img.shields.io/badge/license-MIT-green)
![offline](https://img.shields.io/badge/100%25-offline-success)

[English](README.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Español](README.es.md) · [Русский](README.ru.md) · **Українська**

</div>

---

## 🖼️ Інтерфейс

| Темна тема | Світла тема |
|---|---|
| ![Налаштування OpenWispr (Темна тема)](docs/screenshots/settings-dark.png) | ![Налаштування OpenWispr (Світла тема)](docs/screenshots/settings-light.png) |

## ✨ Можливості

- ⚡ **Нативний бінарник на Rust** — миттєвий запуск, один файл `OpenWispr.exe` (~20 МБ) без Python і віртуальних середовищ.
- 🔒 **100% офлайн** — локальне розпізнавання через [`whisper-rs`](https://docs.rs/whisper-rs) (`whisper.cpp`) та вбудований Silero VAD (`silero-vad-crs`). Аудіо не залишає комп'ютер.
- 🌍 **Багатомовність** — розпізнає ~90 мов; інтерфейс 15 мовами СНД і ЄС з автовизначенням мови Windows (фолбек на англійську).
- 🎨 **Сучасний UI налаштувань** — на базі `eframe`/`egui` з темною і світлою темами, живою перевіркою мікрофона та завантаженням моделей із прогрес-баром.
- ⌨️ **Власний хоткей** — утримування (Push-to-Talk) або перемикач; будь-яка комбінація `Ctrl`, `Win`, `Alt`, `Shift` (типово `Ctrl+Win`).
- 📋 **Вставка під будь-яку розкладку** — `Ctrl+V` за віртуальним кодом `VK_V` (надійно для кирилиці, українських літер і емодзі) або пряме введення `SendInput` Unicode.
- 🛡️ **Захист від дублів** — неможливо запустити більше одного екземпляра в треї або вікні налаштувань (Win32 mutex).
- 🚀 **Автозапуск** — тихий старт із Windows через `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`.

## 🚀 Швидкий старт

### Варіант А — завантажити готовий `.exe` (рекомендовано)

1. Завантажте потрібний `.exe` зі сторінки [Releases](../../releases):
   - `OpenWispr-v1.2.0-win-x64-cpu-avx2.exe` — рекомендовано для сучасних x64-процесорів (Intel Haswell+ / AMD Ryzen+).
   - `OpenWispr-v1.2.0-win-x64-cpu-portable.exe` — універсальна збірка для будь-яких 64-бітних ПК з Windows.
   - `OpenWispr-v1.2.0-win-x64-cpu-openmp.exe` — збірка AVX2 + OpenMP для багатопотокового прискорення на CPU.
2. Запустіть `OpenWispr.exe` — іконка в треї спершу сіра (завантаження моделі), потім **зелена** (готово).

> Під час першого запуску обрана GGML-модель (~460 МБ для `small`) завантажується в `%USERPROFILE%\.cache\openwispr\models\`. Далі все працює повністю офлайн.

### Варіант Б — збірка з вихідного коду

Вимоги для Windows:
- [Rust](https://rustup.rs/) (stable MSVC)
- Visual Studio 2022 Build Tools (MSVC + CMake)
- LLVM (`winget install LLVM.LLVM`) для `bindgen` (`whisper-rs-sys`)

```powershell
git clone https://github.com/Kinolog76/OpenWispr.git
cd OpenWispr
cargo test
cargo build --release
```

Опціональні GPU-збірки (потрібен встановлений Vulkan SDK або NVIDIA CUDA Toolkit):

```powershell
cargo build --release --features vulkan
cargo build --release --features cuda
```

## 🎧 Користування та CLI

1. Запустіть `OpenWispr.exe` і дочекайтеся **зеленої** іконки в треї.
2. Поставте курсор у будь-яке поле введення (браузер, IDE, Word, месенджер).
3. Затисніть хоткей (`Ctrl+Win`), продиктуйте текст і відпустіть.
4. Іконка стане **синьою** на час розпізнавання, після чого текст вставиться біля курсора.

**Лівий клік по іконці в треї** — вікно налаштувань. **Правий клік → Вихід** — закрити програму.

Прапорці CLI: `--settings` (лише вікно налаштувань), `--selftest` (тест мікрофона та розпізнавання 5 с).

## 🎛️ Налаштування

Зберігаються у `%APPDATA%\OpenWispr\config.json`:

| Налаштування | Опис |
|---|---|
| **Модель Whisper** | `tiny` / `base` / `small` / `medium` / `large-v3` / `large-v3-turbo` |
| **Мова мовлення** | Фіксований код (`uk`, `ru`, `en`, `de`, …) або `auto` |
| **Пристрій** | `CPU` або `GPU` (якщо зібрано з `vulkan` / `cuda`) |
| **Ширина променя (Beam)** | `1` — швидше (Greedy), `5` — точніше (Beam Search) |
| **Фільтр тиші (VAD)** | Silero VAD обрізає паузи та зменшує галюцинації |
| **Автопунктуація** | Підказує моделі ставити коми, крапки та великі літери |
| **Голосові команди** | «запятая», «точка», «новая строка», "comma", "new line" тощо |
| **Власний словник** | Імена та терміни через кому |
| **Тема та мова UI** | Темна / світла тема + 15 мов інтерфейсу (`auto` бере мову Windows) |

## 🔐 Приватність і 📄 Ліцензія

Аудіо записується в оперативну пам'ять, розпізнається локально на пристрої та одразу видаляється. Єдиний мережевий запит — разове завантаження обраної моделі.

Ліцензія [MIT](LICENSE). Не пов'язано з Wispr Flow.
