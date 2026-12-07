<p align="center"><img src="docs/assets/logo.svg" width="96" alt="OpenWispr Logo"></p>

<h1 align="center">OpenWispr</h1>

<p align="center"><b>Spracheingabe für Windows, die überall funktioniert — komplett offline.</b><br>
Lokale Whisper-Erkennung, geschrieben in Rust, eine ~20 MB große EXE.</p>

<p align="center">
  <a href="https://github.com/Kinolog76/OpenWispr/releases"><img src="https://img.shields.io/github/v/release/Kinolog76/OpenWispr?label=download" alt="Aktuelle Version"></a>
  <a href="https://github.com/Kinolog76/OpenWispr/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/Kinolog76/OpenWispr/ci.yml?branch=main&label=CI" alt="CI"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4" alt="Windows 10 und 11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-green" alt="MIT"></a>
</p>

<p align="center"><a href="README.md">English</a> · <b>Deutsch</b> · <a href="README.fr.md">Français</a> · <a href="README.es.md">Español</a> · <a href="README.ru.md">Русский</a> · <a href="README.uk.md">Українська</a></p>

<p align="center"><img src="docs/screenshots/settings-dark.png" alt="OpenWispr Einstellungen im dunklen Design"></p>

## Warum OpenWispr

**Es bleibt im Hintergrund.** Halten Sie in jedem Editor, Browser, Terminal oder Messenger ein Tastenkürzel gedrückt, sprechen Sie und lassen Sie los — OpenWispr nimmt im Arbeitsspeicher auf, transkribiert lokal und fügt den Text direkt am Cursor ein, ohne den Fokus zu stehlen.

**Es funktioniert mit jedem Tastaturlayout.** Statt Umlaute, Kyrillisch, Akzente oder Emojis bei abweichender Tastaturbelegung zu verstümmeln, legt OpenWispr sauberes UTF-16 in die Zwischenablage und sendet ein physisches `Ctrl+V` über `VK_V` (auf Wunsch mit automatischer Wiederherstellung der Zwischenablage) oder tippt direkt per `SendInput`-Unicode.

**Ihre Stimme verlässt niemals Ihren PC.** Stille-Erkennung (`silero-vad-crs`) und Whisper-Inferenz (`whisper-rs` / `whisper.cpp`) laufen zu 100 % offline in einer einzigen ausführbaren Datei. Keine Cloud-APIs, kein Python, keine Telemetrie.

**Es hält Windows sauber.** Einstellungen liegen in `%APPDATA%\OpenWispr\config.json`, heruntergeladene Modelle in `%USERPROFILE%\.cache\openwispr\models\`. Der Autostart schreibt nur dann genau einen Eintrag unter `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, wenn Sie ihn aktivieren.

Wenn Ihnen OpenWispr hilft, freut sich das Projekt über einen ⭐ auf GitHub.

## Funktionen

<table>
  <tr>
    <td width="50%"><img src="docs/screenshots/settings-dark.png" alt="Dunkles Design"></td>
    <td width="50%"><img src="docs/screenshots/settings-light.png" alt="Helles Design"></td>
  </tr>
  <tr>
    <td>Dunkles Design mit Modell-Downloader, Cache-Status und Bereitschafts-Anzeige.</td>
    <td>Helles Design im selben DPI-bewussten <code>eframe</code>/<code>egui</code>-Designsystem.</td>
  </tr>
</table>

Die Screenshots zeigen eine frühere Einstellungsansicht mit der alten Präzisionsauswahl.

**Erkennung & Modelle**
- Whisper-GGML-Modelle von `tiny` und `small` bis `large-v3` und `large-v3-turbo`, direkt im Einstellungsfenster mit Fortschrittsanzeige herunterladbar.
- Integriertes Silero VAD (`silero-vad-crs`) schneidet Pausen vor der Erkennung heraus und verhindert typische Halluzinationen in Stillephasen.
- Einstellbare Beam-Größe (`1` schnellstes Greedy bis `5` präziseres Beam Search).
- CPU-Builds für AVX2 / OpenMP / Portable sowie optional GPU-Beschleunigung über `--features vulkan` oder `--features cuda`.

**Sprache & Text**
- Erkennt ~90 gesprochene Sprachen automatisch oder über einen festen Sprachcode (`de`, `en`, `ru`, `uk`, …).
- Oberfläche in 15 GUS- und EU-Sprachen mit automatischer Erkennung der Windows-Sprache (Englisch als Fallback).
- Optionale Auto-Zeichensetzung, gesprochene Satzzeichen („comma“, „new line“, «запятая»…) und eigenes Wörterbuch für Namen und Fachbegriffe.

**Tastenkürzel & Eingabe**
- Systemweiter `WH_KEYBOARD_LL`-Hook für beliebige Kombinationen aus `Ctrl`, `Win`, `Alt` und `Shift` (Standard: `Ctrl+Win`).
- Push-to-Talk (halten) oder Umschalter (antippen).
- Einfügen per `VK_V` (optional mit Wiederherstellung der Zwischenablage) oder direktem `SendInput`-Unicode.

**Windows**
- Einzelinstanz-Schutz per Win32-Mutex für Tray-Prozess und Einstellungsfenster.
- Farbcodiertes Tray-Symbol (grau beim Laden, grün = bereit, blau = Aufnahme/Erkennung, gelb = Fehler).
- Live-Mikrofontest direkt unter Einstellungen › System und stiller Autostart ohne Adminrechte.

## Installation

Starten Sie [OpenWispr-Setup.exe](https://github.com/Kinolog76/OpenWispr/releases/latest/download/OpenWispr-Setup.exe). Das Setup wählt die passende Version für Intel/AMD oder Windows auf ARM64, enthält die Visual-C++-Bibliotheken und aktualisiert vorhandene Installationen im selben Ordner. Einstellungen und Modellcache bleiben erhalten.

Die portablen Versionen lassen sich direkt als EXE starten.

- **Moderne 64-Bit Intel & AMD (`avx2`)**, `OpenWispr-Portable-Intel-AMD-AVX2.exe`: empfohlen für Intel Haswell+ und AMD Ryzen+.
- **Multi-Thread OpenMP (`openmp`)**, `OpenWispr-Portable-Intel-AMD-AVX2-OpenMP.exe`: AVX2-Build mit OpenMP (benötigt MSVC `vcomp140.dll`).
- **Universell 64-Bit (`portable`)**, `OpenWispr-Portable-Intel-AMD.exe`: für alle 64-Bit-Windows-PCs ohne AVX2.
- **ARM64 (`arm64`)**, `OpenWispr-Portable-ARM64.exe`: nativer Build für Windows auf ARM64.

Die Builds sind derzeit nicht digital signiert, daher kann Windows SmartScreen beim ersten Start nach einer Bestätigung fragen.

Meldet Windows beim Start einer portablen Version eine fehlende DLL, installieren Sie [Microsoft Visual C++ Redistributable v14](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist/) für die Architektur Ihres Builds. Der OpenMP-Build verwendet zusätzlich `VCOMP140.dll` aus diesem Paket.

Das Release enthält das Quellarchiv `OpenWispr-<version>-source.zip` und `SHA256SUMS.txt`. Vergleichen Sie vor dem Starten oder Entpacken die Ausgabe von `Get-FileHash -LiteralPath ".\Dateiname" -Algorithm SHA256` mit der passenden Zeile.

<details>
<summary><b>CLI-Parameter &amp; Tray-Steuerung</b></summary>

| Befehl / Aktion | Verhalten |
| --- | --- |
| `OpenWispr.exe` | Start im Infobereich (Tray) und Warten auf den Hotkey |
| `OpenWispr.exe --settings` | Einstellungsfenster direkt öffnen |
| `OpenWispr.exe --selftest` | Fünf Sekunden vom ausgewählten Mikrofon aufnehmen und den erkannten Text ausgeben |
| Linksklick auf Tray-Symbol | Einstellungen öffnen |
| Rechtsklick → Beenden | OpenWispr schließen |

</details>

## Bedienung & Einstellungen

1. `OpenWispr.exe` starten, bis das Tray-Symbol **grün** leuchtet.
2. Cursor in ein beliebiges Textfeld setzen.
3. Hotkey (`Ctrl+Win`) gedrückt halten, sprechen, loslassen.
4. Während der Transkription wird das Symbol **blau**, danach wird der Text am Cursor eingefügt.

<details>
<summary><b>Alle Einstellungen in %APPDATA%\OpenWispr\config.json</b></summary>

| Option | Beschreibung |
| --- | --- |
| **Whisper-Modell** | `tiny` / `base` / `small` / `medium` / `large-v3` / `large-v3-turbo` |
| **Sprache** | Fester Code (`de`, `en`, `ru`, …) oder `auto` |
| **Rechengerät** | `CPU` oder `GPU` (bei Build mit `vulkan` / `cuda`) |
| **Beam-Größe** | `1` (schnell) bis `5` (höhere Genauigkeit) |
| **Stillefilter (VAD)** | Silero VAD kürzt Pausen und vermeidet Halluzinationen |
| **Auto-Zeichensetzung** | Interpunktion und Großschreibung |
| **Gesprochene Satzzeichen** | Sprachbefehle („comma“, „new line“, …) |
| **Eigenes Wörterbuch** | Kommagetrennte Namen und Fachbegriffe |
| **Hotkey &amp; Modus** | Beliebige Modifikatoren; Push-to-Talk oder Umschalter |
| **Texteinfügung** | Zwischenablage `Ctrl+V` (mit Wiederherstellung) oder `SendInput` |
| **Design &amp; UI-Sprache** | Dunkel / Hell + 15 Oberflächensprachen (`auto` = Windows-Sprache) |

</details>

## FAQ

Wählen Sie in den Einstellungen Modell und Sprache aus und speichern Sie die Änderungen. Der erste Modelldownload benötigt Internetzugang und freien Speicherplatz. Scheitert das Laden erneut, beenden Sie OpenWispr, löschen Sie die betreffende `ggml-*.bin` aus dem Cache und versuchen Sie es erneut.

<details>
<summary><b>Welche .exe brauche ich für Intel, AMD oder ARM64?</b></summary>

Sowohl Intel- als auch AMD-Prozessoren nutzen `x64` (`AMD64`). Für aktuelle Intel- und AMD-Ryzen-CPUs ist `OpenWispr-Portable-Intel-AMD-AVX2.exe` ideal; für ältere PCs ohne AVX2 `OpenWispr-Portable-Intel-AMD.exe`; für Windows-ARM64-Geräte `OpenWispr-Portable-ARM64.exe`.

</details>

<details>
<summary><b>Was ändert OpenWispr am System und wie deinstalliere ich es?</b></summary>

Keine Treiber, keine Dienste, keine Adminrechte. Einstellungen liegen in `%APPDATA%\OpenWispr\config.json`, Modelle in `%USERPROFILE%\.cache\openwispr\models\`. Nur bei aktiviertem Autostart wird ein Eintrag in `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` angelegt (und beim Deaktivieren wieder gelöscht). Zum Entfernen einfach Autostart abschalten, Programm beenden und die `.exe` sowie beide Ordner löschen.

</details>

## Aus dem Quellcode kompilieren

Voraussetzungen unter Windows 10/11: [Rust 1.95+](https://rustup.rs/) (MSVC), Visual Studio 2022 Build Tools (MSVC + CMake) und LLVM (`winget install LLVM.LLVM`).

```powershell
git clone https://github.com/Kinolog76/OpenWispr.git
cd OpenWispr
$env:LIBCLANG_PATH = "C:\Program Files\LLVM\bin"
cargo test --locked
cargo build --release --locked
```

Führen Sie die Befehle in Developer PowerShell mit CMake im PATH aus. Die ausführbare Datei liegt anschließend unter `target\release\OpenWispr.exe`.

Optionale Builds: `cargo build --release --locked --features vulkan`, `--features cuda`, `--features openmp`.

## Danksagung, Datenschutz & Lizenz

Basiert auf [whisper-rs](https://docs.rs/whisper-rs) (`whisper.cpp`), [silero-vad-crs](https://crates.io/crates/silero-vad-crs), [eframe / egui](https://github.com/emilk/egui), [cpal](https://github.com/RustAudio/cpal) und [tray-icon](https://github.com/tauri-apps/tray-icon). Inspiriert von [Wispr Flow](https://wisprflow.ai/).

Audio wird ausschließlich im Arbeitsspeicher verarbeitet und sofort verworfen; die einzige Netzwerkverbindung ist das einmalige Herunterladen des gewählten GGML-Modells von Hugging Face. Lizenz: [MIT](LICENSE). Nicht mit Wispr Flow verbunden.
