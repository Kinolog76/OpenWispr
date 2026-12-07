<p align="center"><img src="docs/assets/logo.svg" width="96" alt="Логотип OpenWispr"></p>

<h1 align="center">OpenWispr</h1>

<p align="center"><b>Голосове введення для Windows, яке працює всюди й повністю офлайн.</b><br>
Локальний Whisper на Rust в одному `.exe` файлі ~20 МБ.</p>

<p align="center">
  <a href="https://github.com/Kinolog76/OpenWispr/releases"><img src="https://img.shields.io/github/v/release/Kinolog76/OpenWispr?label=download" alt="Останній реліз"></a>
  <a href="https://github.com/Kinolog76/OpenWispr/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/Kinolog76/OpenWispr/ci.yml?branch=main&label=CI" alt="CI"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4" alt="Windows 10 і 11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-green" alt="MIT"></a>
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.fr.md">Français</a> · <a href="README.es.md">Español</a> · <a href="README.ru.md">Русский</a> · <b>Українська</b></p>

<p align="center"><img src="docs/screenshots/settings-dark.png" alt="Вікно налаштувань OpenWispr у темній темі"></p>

## Чому OpenWispr

**Не заважає роботі.** Затисніть гарячу клавішу в будь-якому редакторі, браузері, терміналі або месенджері, скажіть фразу й відпустіть — OpenWispr записує звук в оперативну пам'ять, розпізнає мовлення локально та вставляє текст прямо біля курсора, не перехоплюючи фокус вікна.

**Працює з будь-якою розкладкою клавіатури.** Замість посимвольного введення, яке ламає українські літери, кирилицю, діакритику чи емодзі на англійській розкладці, OpenWispr записує чистий UTF-16 у буфер обміну та натискає фізичну клавішу `Ctrl+V` (`VK_V`, із можливістю повернути попередній буфер) або друкує напряму через `SendInput` Unicode.

**Ваш голос не залишає комп'ютер.** Відсікання тиші (`silero-vad-crs`) і розпізнавання (`whisper-rs` / `whisper.cpp`) працюють на 100% офлайн в одному автономному бінарнику. Без хмарних ключів, без Python і без телеметрії.

**Не засмічує Windows.** Налаштування зберігаються в `%APPDATA%\OpenWispr\config.json`, а моделі GGML — у `%USERPROFILE%\.cache\openwispr\models\`. Автозапуск додає лише один запис у `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` за вашим бажанням і чисто видаляє його при вимкненні.

Якщо OpenWispr став у пригоді — ⭐ на GitHub допоможе іншим знайти проєкт.

## Можливості

<table>
  <tr>
    <td width="50%"><img src="docs/screenshots/settings-dark.png" alt="Темна тема OpenWispr"></td>
    <td width="50%"><img src="docs/screenshots/settings-light.png" alt="Світла тема OpenWispr"></td>
  </tr>
  <tr>
    <td>Темна тема із завантажувачем моделей, індикатором кешу та статусом готовності.</td>
    <td>Світла тема в тій самій єдиній дизайн-системі на базі <code>eframe</code>/<code>egui</code>.</td>
  </tr>
</table>

На знімках показано попередній вигляд налаштувань із застарілим перемикачем точності.

**Розпізнавання та моделі**
- Моделі Whisper GGML від `tiny` і `small` до `large-v3` та `large-v3-turbo` із завантаженням прямо з вікна налаштувань.
- Вбудований Silero VAD (`silero-vad-crs`) обрізає паузи до запуску моделі, зменшуючи галюцинації та пришвидшуючи відповідь.
- Ширина променя (`Beam size 1..5`), CPU-збірки AVX2 / OpenMP / Portable і опційне GPU-прискорення (`--features vulkan` / `--features cuda`).

**Текст і мови**
- Розпізнає ~90 мов автоматично або за фіксованим кодом (`uk`, `ru`, `en`, `de`, …).
- 15 локалізацій інтерфейсу (СНД та ЄС) з автовизначенням мови Windows і фолбеком на англійську.
- Автопунктуація, голосові команди та власний словник для імен, брендів і термінів.

**Хоткеї та Windows**
- Глобальний хук `WH_KEYBOARD_LL` для будь-якої комбінації `Ctrl`, `Win`, `Alt`, `Shift` (`Ctrl+Win` типово), режим Push-to-Talk або Перемикач.
- Захист від дублів (Win32 mutex), кольоровий статус іконки в треї, живий тест мікрофона та тихий автозапуск без прав адміністратора.

## Встановлення

Запустіть [OpenWispr-Setup.exe](https://github.com/Kinolog76/OpenWispr/releases/latest/download/OpenWispr-Setup.exe). Інсталятор обирає збірку для Intel/AMD або Windows на ARM64, містить бібліотеки Visual C++ та оновлює програму в наявній папці. Налаштування й завантажені моделі зберігаються.

Портативні збірки запускаються безпосередньо із завантаженого EXE.

- **Сучасні 64-бітні Intel і AMD (`avx2`)**, `OpenWispr-Portable-Intel-AMD-AVX2.exe` — рекомендовано для Intel Haswell+ і AMD Ryzen+.
- **Багатопотокова OpenMP (`openmp`)**, `OpenWispr-Portable-Intel-AMD-AVX2-OpenMP.exe` — AVX2 + OpenMP (використовує `vcomp140.dll`).
- **Універсальна 64-бітна (`portable`)**, `OpenWispr-Portable-Intel-AMD.exe` — сумісна з будь-якими 64-бітними ПК Windows без AVX2.
- **ARM64 (`arm64`)**, `OpenWispr-Portable-ARM64.exe` — нативна збірка для пристроїв Windows on ARM64.

Бінарники наразі не підписані цифровим підписом, тому під час першого запуску SmartScreen може попросити підтвердження.

Якщо під час запуску портативної збірки Windows повідомляє про відсутню DLL, установіть [Microsoft Visual C++ Redistributable v14](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist/) для архітектури вашої збірки. Збірка OpenMP також використовує `VCOMP140.dll` із цього пакета.

Реліз містить архів вихідного коду `OpenWispr-<version>-source.zip` і файл `SHA256SUMS.txt`. Перед запуском або розпакуванням порівняйте результат `Get-FileHash -LiteralPath ".\ім’я-файлу" -Algorithm SHA256` з відповідним рядком.

<details>
<summary><b>Прапорці CLI та керування з трею</b></summary>

| Команда / Дія | Поведінка |
| --- | --- |
| `OpenWispr.exe` | Запуск у системному треї |
| `OpenWispr.exe --settings` | Відкрити одразу вікно налаштувань |
| `OpenWispr.exe --selftest` | Записати 5 секунд із вибраного мікрофона й вивести розпізнаний текст |
| Лівий клік / Правий клік → Вихід | Відкрити налаштування / Закрити програму |

</details>

## Користування та налаштування

1. Запустіть `OpenWispr.exe` і дочекайтеся **зеленої** іконки в треї.
2. Поставте курсор у будь-яке поле введення.
3. Затисніть `Ctrl+Win`, продиктуйте текст і відпустіть — іконка стане **синьою** під час розпізнавання й вставить текст.

<details>
<summary><b>Усі параметри в %APPDATA%\OpenWispr\config.json</b></summary>

| Параметр | Опис |
| --- | --- |
| **Модель Whisper** | `tiny` / `base` / `small` / `medium` / `large-v3` / `large-v3-turbo` |
| **Мова мовлення** | Фіксований код (`uk`, `ru`, `en`, `de`, …) або `auto` |
| **Пристрій** | `CPU` або `GPU` (якщо зібрано з `vulkan` / `cuda`) |
| **Beam та VAD** | Ширина променя (`1..5`) і фільтр тиші Silero VAD |
| **Пунктуація та Словник** | Автопунктуація, голосові команди й власні терміни |
| **Хоткей та Вставка** | Push-to-Talk / Перемикач, буфер `VK_V` або `SendInput` |
| **Тема та Мова UI** | Темна / світла тема + 15 мов (`auto` бере мову Windows) |

</details>

## Часті питання (FAQ)

Виберіть модель і мову мовлення в налаштуваннях та збережіть зміни. Для першого завантаження моделі потрібні інтернет і вільне місце. Якщо модель знову не завантажується, закрийте OpenWispr, видаліть відповідний `ggml-*.bin` із кешу й повторіть спробу.

<details>
<summary><b>Який .exe завантажити для Intel, AMD чи ARM64?</b></summary>

Процесори Intel і AMD використовують архітектуру `x64` (`AMD64`). Для сучасних ПК підійде `OpenWispr-Portable-Intel-AMD-AVX2.exe`, для старіших процесорів без AVX2 — `OpenWispr-Portable-Intel-AMD.exe`, а для пристроїв Windows ARM64 — `OpenWispr-Portable-ARM64.exe`.

</details>

<details>
<summary><b>Що змінює програма в системі та як її видалити?</b></summary>

Без драйверів, сервісів і прав адміністратора. Дані зберігаються у `%APPDATA%\OpenWispr\config.json` та `%USERPROFILE%\.cache\openwispr\models\`, а запис у `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` створюється лише за увімкненого автозапуску. Для видалення вимкніть автозапуск, закрийте програму та видаліть `.exe` разом із цими двома папками.

</details>

## Збірка з вихідного коду

Вимоги на Windows 10/11: [Rust 1.95+](https://rustup.rs/) (MSVC), Visual Studio 2022 Build Tools (MSVC + CMake) і LLVM (`winget install LLVM.LLVM`).

```powershell
git clone https://github.com/Kinolog76/OpenWispr.git
cd OpenWispr
$env:LIBCLANG_PATH = "C:\Program Files\LLVM\bin"
cargo test --locked
cargo build --release --locked
```

Виконуйте команди в Developer PowerShell із CMake у PATH. Готовий файл з’явиться в `target\release\OpenWispr.exe`.

Опціонально: `--features vulkan`, `--features cuda`, `--features openmp`.

## Подяки, Приватність і Ліцензія

Побудовано на [whisper-rs](https://docs.rs/whisper-rs) (`whisper.cpp`), [silero-vad-crs](https://crates.io/crates/silero-vad-crs), [eframe / egui](https://github.com/emilk/egui), [cpal](https://github.com/RustAudio/cpal) і [tray-icon](https://github.com/tauri-apps/tray-icon). Натхненно [Wispr Flow](https://wisprflow.ai/).

Аудіо записується в оперативну пам'ять, розпізнається локально та одразу видаляється; єдиний мережевий запит — разове завантаження обраної GGML-моделі з Hugging Face. Ліцензія [MIT](LICENSE). Не пов'язано з Wispr Flow.
