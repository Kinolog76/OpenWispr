<p align="center"><img src="docs/assets/logo.svg" width="96" alt="Логотип OpenWispr"></p>

<h1 align="center">OpenWispr</h1>

<p align="center"><b>Голосовой ввод для Windows, который работает везде и полностью офлайн.</b><br>
Локальный Whisper на Rust в одном `.exe` файле ~20 МБ.</p>

<p align="center">
  <a href="https://github.com/Kinolog76/OpenWispr/releases"><img src="https://img.shields.io/github/v/release/Kinolog76/OpenWispr?label=download" alt="Последний релиз"></a>
  <a href="https://github.com/Kinolog76/OpenWispr/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/Kinolog76/OpenWispr/ci.yml?branch=main&label=CI" alt="CI"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4" alt="Windows 10 и 11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-green" alt="MIT"></a>
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.fr.md">Français</a> · <a href="README.es.md">Español</a> · <b>Русский</b> · <a href="README.uk.md">Українська</a></p>

<p align="center"><img src="docs/screenshots/settings-dark.png" alt="Окно настроек OpenWispr в тёмной теме"></p>

## Зачем OpenWispr

**Не мешает работе.** Зажмите горячую клавишу в любом редакторе, браузере, терминале или мессенджере, скажите фразу и отпустите — OpenWispr записывает звук в оперативную память, распознаёт речь локально и вставляет текст прямо в место курсора, не перехватывая фокус окна.

**Работает на любой раскладке клавиатуры.** Вместо посимвольного ввода, который ломает кириллицу, диакритику или эмодзи на английской раскладке, OpenWispr помещает чистый UTF-16 в буфер обмена и нажимает физическую клавишу `Ctrl+V` (`VK_V`, с возможностью сразу вернуть прежний буфер), либо печатает напрямую через `SendInput` Unicode.

**Ваш голос не покидает компьютер.** Отсечение тишины (`silero-vad-crs`) и распознавание (`whisper-rs` / `whisper.cpp`) работают на 100% офлайн внутри одного автономного бинарника. Без облачных ключей, без Python и без телеметрии.

**Не засоряет Windows.** Настройки хранятся в `%APPDATA%\OpenWispr\config.json`, а модели GGML — в `%USERPROFILE%\.cache\openwispr\models\`. Автозапуск добавляет ровно один параметр в `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, только если вы его включите, и чисто удаляет при выключении.

Если OpenWispr оказался полезен — ⭐ на GitHub поможет другим людям найти проект.

## Возможности

<table>
  <tr>
    <td width="50%"><img src="docs/screenshots/settings-dark.png" alt="Тёмная тема OpenWispr"></td>
    <td width="50%"><img src="docs/screenshots/settings-light.png" alt="Светлая тема OpenWispr"></td>
  </tr>
  <tr>
    <td>Тёмная тема с загрузчиком моделей, индикатором кэша и статусом готовности.</td>
    <td>Светлая тема в той же единой дизайн-системе на базе <code>eframe</code>/<code>egui</code>.</td>
  </tr>
</table>

На снимках показан прежний вид настроек с устаревшим переключателем точности.

**Распознавание и модели**
- Модели Whisper GGML от `tiny` и `small` до `large-v3` и `large-v3-turbo` с загрузкой прямо из окна настроек (прогресс-бар и размер в кэше).
- Встроенный фильтр тишины Silero VAD (`silero-vad-crs`) вырезает паузы до запуска модели — меньше галлюцинаций и быстрее отклик.
- Очистка частых фраз-галлюцинаций и слов-паразитов перед вставкой текста.
- Настройка ширины луча (Beam size `1..5`).
- CPU-сборки AVX2 / OpenMP / Portable, а также опциональное ускорение на GPU (`--features vulkan` для AMD/NVIDIA/Intel и `--features cuda` для NVIDIA).

**Текст и языки**
- Распознавание ~90 языков — автоматически или с фиксированным кодом языка (`ru`, `uk`, `en`, `de`, …) для максимальной точности и скорости.
- 15 локализаций интерфейса (СНГ и ЕС) с автоопределением языка Windows (`GetUserDefaultUILanguage`) и фоллбеком на английский.
- Подсказка автопунктуации и опциональные голосовые команды («запятая», «точка», «новая строка», "comma", "new line" и др.).
- Свой словарь (custom prompt) для точного написания имён, брендов и технических терминов.

**Хоткеи и вставка**
- Системный низкоуровневый хук `WH_KEYBOARD_LL`: любая комбинация `Ctrl`, `Win`, `Alt`, `Shift` (по умолчанию `Ctrl+Win`).
- Два режима работы: Push-to-Talk (удерживать) или Переключатель (нажать — старт, нажать — стоп).
- Вставка через `VK_V` (с возвратом буфера) или прямой посимвольный ввод `SendInput` Unicode, плюс лёгкие звуковые сигналы начала и конца записи.

**Windows**
- Жёсткая защита от дублей через именованные Win32-мутексы (нельзя запустить больше одного экземпляра в трее и больше одного окна настроек — повторный запуск фокусирует Настройки).
- Цветовой статус иконки в трее: серая при загрузке или ошибке модели, зелёная при готовности, красная во время записи, синяя при распознавании.
- Живой индикатор уровня микрофона в разделе «Система» и тихий автозапуск без прав администратора.

## Предварительная версия для macOS

OpenWispr для macOS работает в строке меню на Mac с Apple Silicon и Intel, начиная с macOS 13. Скачайте `OpenWispr-macOS.zip` со [страницы бета-релиза](https://github.com/Kinolog76/OpenWispr/releases/tag/macos-v1.2.2-beta.1), распакуйте архив и откройте `OpenWispr.app`. Бета-сборка подписана подписью ad hoc и не проходила нотариальное заверение Apple.

Нажмите значок микрофона в строке меню и выберите **Разрешения клавиатуры**. Разрешите **Мониторинг ввода** для горячих клавиш, **Универсальный доступ** для вставки текста и **Микрофон**, когда macOS запросит доступ к записи. Удерживайте **Control+Command (⌃⌘)** во время диктовки и отпустите клавиши для вставки. В настройках доступны **Control, Command, Option** и **Shift**. Вставка через буфер использует **Command+V**.

## Установка на Windows

Выберите один из четырёх [установщиков Windows](https://github.com/Kinolog76/OpenWispr/releases/latest). Каждый включает библиотеки Visual C++ и обновляет установленную версию в той же папке. Настройки и загруженные GGML-модели сохраняются.

- **Современные 64-битные Intel и AMD (`avx2`)**, `OpenWispr-Setup-Intel-AMD-AVX2.exe` — рекомендуется для Intel Haswell+ и AMD Ryzen+.
- **Многопоточная OpenMP (`openmp`)**, `OpenWispr-Setup-Intel-AMD-AVX2-OpenMP.exe` — сборка AVX2 + OpenMP (использует `vcomp140.dll` из VC++ Redistributable).
- **Универсальная 64-битная (`portable`)**, `OpenWispr-Setup-Intel-AMD.exe` — подходит для любых старых и новых 64-битных ПК на Windows без требования AVX2.
- **ARM64 (`arm64`)**, `OpenWispr-Setup-ARM64.exe` — нативная сборка для устройств Windows on ARM64.

Бинарники пока не подписаны цифровой подписью, поэтому при первом запуске Windows SmartScreen может запросить подтверждение.

В релиз входят архив исходников `OpenWispr-<version>-source.zip` и файл `SHA256SUMS.txt`. Перед запуском или распаковкой сравните результат `Get-FileHash -LiteralPath ".\имя-файла" -Algorithm SHA256` с соответствующей строкой.

При первом старте OpenWispr скачает выбранную GGML-модель (например, ~460 МБ для `small`) в `%USERPROFILE%\.cache\openwispr\models\`. После этого всё работает полностью без интернета.

<details>
<summary><b>Флаги CLI и управление в трее</b></summary>

| Команда / Действие | Поведение |
| --- | --- |
| `OpenWispr.exe` | Запуск в системном трее (слушает глобальный хоткей) |
| `OpenWispr.exe --settings` | Открыть сразу окно настроек |
| `OpenWispr.exe --selftest` | Записать 5 секунд с выбранного микрофона и вывести распознанный текст |
| Левый клик по иконке | Открыть настройки |
| Правый клик → Выход | Завершить программу |

</details>

## Как пользоваться и настройки

1. Запустите `OpenWispr.exe` и дождитесь, пока иконка в трее станет **зелёной**.
2. Поставьте курсор в любое поле ввода (редактор, браузер, терминал, Word, мессенджер).
3. Зажмите хоткей (по умолчанию `Ctrl+Win`), продиктуйте текст и отпустите — иконка станет **синей** на время распознавания и вставит готовый текст.

<details>
<summary><b>Все параметры в %APPDATA%\OpenWispr\config.json</b></summary>

| Параметр | Описание |
| --- | --- |
| **Модель Whisper** | `tiny` / `base` / `small` / `medium` / `large-v3` / `large-v3-turbo` |
| **Язык речи** | Фиксированный код (`ru`, `uk`, `en`, `de`, …) или `auto` |
| **Устройство** | `CPU` или `GPU` (при сборке с `vulkan` / `cuda`) |
| **Ширина луча (Beam)** | `1` — быстрее (Greedy), `5` — точнее (Beam Search) |
| **Фильтр тишины (VAD)** | Silero VAD вырезает паузы и снижает количество галлюцинаций |
| **Автопунктуация** | Помогает модели расставлять знаки препинания и заглавные буквы |
| **Голосовые команды** | «запятая», «точка», «новая строка», "comma", "new line" и др. |
| **Свой словарь** | Имена, бренды и термины через запятую |
| **Хоткей и режим** | Любые модификаторы; Push-to-Talk или Переключатель |
| **Вставка текста** | Буфер обмена `Ctrl+V` (с возвратом) или `SendInput` Unicode |
| **Микрофон и автозапуск** | Выбор устройства ввода с тест-полоской уровня и автозапуск `HKCU` |
| **Тема и язык UI** | Тёмная / светлая тема + 15 языков (`auto` берёт язык Windows) |

</details>

## Частые вопросы (FAQ)

Выберите модель и язык речи в настройках и сохраните изменения. Для первой загрузки модели нужны интернет и свободное место. Если модель повторно не загружается, закройте OpenWispr, удалите соответствующий `ggml-*.bin` из кэша и попробуйте снова.

<details>
<summary><b>Какой .exe качать для Intel, AMD или ARM64?</b></summary>

И процессоры Intel, и процессоры AMD (Ryzen и др.) используют архитектуру `x64` (`AMD64`). Для современных ПК Intel и AMD берите `OpenWispr-Setup-Intel-AMD-AVX2.exe`, для старых 64-битных процессоров без AVX2 — `OpenWispr-Setup-Intel-AMD.exe`, а для ноутбуков на Windows ARM64 (Snapdragon и др.) — `OpenWispr-Setup-ARM64.exe`.

</details>

<details>
<summary><b>Что программа меняет в системе и как её полностью удалить?</b></summary>

OpenWispr не устанавливает драйверы и службы и не требует прав администратора. Настройки лежат в `%APPDATA%\OpenWispr\config.json`, модели — в `%USERPROFILE%\.cache\openwispr\models\`. Запись в реестр (`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`) создаётся только при включении автозапуска и удаляется при его выключении. Чтобы удалить программу: выключите автозапуск, закройте её в трее и удалите `.exe` вместе с двумя указанными папками.

</details>

<details>
<summary><b>Почему при выборе GPU используется CPU?</b></summary>

Готовые CPU-сборки не включают Vulkan/CUDA. Чтобы включить аппаратное ускорение на GPU (Vulkan работает и на видеокартах AMD, и на NVIDIA/Intel; CUDA — на NVIDIA), соберите проект из исходников с `--features vulkan` или `--features cuda` при установленном соответствующем SDK.

</details>

## Сборка из исходников

Требования на Windows 10 или 11: [Rust 1.95+](https://rustup.rs/) (тулчейн MSVC), Visual Studio 2022 Build Tools (MSVC + CMake) и LLVM (`winget install LLVM.LLVM`) для генерации биндингов `whisper-rs-sys`.

```powershell
git clone https://github.com/Kinolog76/OpenWispr.git
cd OpenWispr
$env:LIBCLANG_PATH = "C:\Program Files\LLVM\bin"
cargo test --locked
cargo build --release --locked
```

Выполняйте команды в Developer PowerShell, где CMake доступен через PATH. Готовый файл появится в `target\release\OpenWispr.exe`.

Опциональные сборки с GPU или OpenMP:

```powershell
cargo build --release --locked --features vulkan
cargo build --release --locked --features cuda
cargo build --release --locked --features openmp
```

| Путь | Назначение |
| --- | --- |
| `Cargo.toml` | Зависимости и опциональные фичи (`vulkan`, `cuda`, `openmp`) |
| `build.rs` | Генерация и вшивание иконки Windows-приложения в `.exe` |
| `src/main.rs` | Точка входа и разбор CLI-флагов (`--settings`, `--selftest`) |
| `src/config.rs` | JSON-конфиг (`%APPDATA%\OpenWispr`) и автозапуск в `HKCU\...\Run` |
| `src/i18n.rs` | 15 локализаций (СНГ + ЕС) и автоопределение языка Windows |
| `src/audio.rs` | Захват микрофона через WASAPI, ресемплинг в 16 кГц, тест уровня (`cpal`) |
| `src/vad.rs` | Фильтр голосовой активности Silero VAD (`silero-vad-crs`) |
| `src/transcriber.rs` | Загрузчик GGML-моделей и распознавание через `whisper-rs` |
| `src/textproc.rs` | Фильтрация галлюцинаций, голосовые команды и пунктуация |
| `src/win_input.rs` | Глобальный хук `WH_KEYBOARD_LL`, вставка `VK_V`, `SendInput`, звуковые сигналы |
| `src/single_instance.rs` | Win32-мутексы для защиты от повторного запуска трея и настроек |
| `src/tray.rs` | Иконка и меню в трее, фоновый воркер записи и распознавания |
| `src/ui.rs` | Единая библиотека переиспользуемых `egui`-компонентов и тем |
| `src/settings_ui.rs` | DPI-адаптивное окно настроек (`eframe`/`egui`) |

Баг-репорты и предложения приветствуются в [GitHub Issues](https://github.com/Kinolog76/OpenWispr/issues).

## Благодарности

OpenWispr построен на [whisper-rs](https://docs.rs/whisper-rs) ([whisper.cpp](https://github.com/ggerganov/whisper.cpp)), [silero-vad-crs](https://crates.io/crates/silero-vad-crs), [eframe / egui](https://github.com/emilk/egui), [cpal](https://github.com/RustAudio/cpal) и [tray-icon](https://github.com/tauri-apps/tray-icon). Идея интерфейса вдохновлена [Wispr Flow](https://wisprflow.ai/).

## Приватность

OpenWispr не собирает никакой телеметрии и никуда не отправляет ваш голос или текст. Аудио записывается в оперативную память, распознаётся локально и сразу удаляется. Единственный сетевой запрос — разовое скачивание выбранной GGML-модели Whisper с Hugging Face, если её ещё нет в `%USERPROFILE%\.cache\openwispr\models\`.

## Лицензия

[MIT](LICENSE). Проект не связан с Wispr Flow.
