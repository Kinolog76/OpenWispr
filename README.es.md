<p align="center"><img src="docs/assets/logo.svg" width="96" alt="Logo de OpenWispr"></p>

<h1 align="center">OpenWispr</h1>

<p align="center"><b>Dictado de voz para Windows que funciona en cualquier aplicación, 100 % sin conexión.</b><br>
Inferencia local de Whisper, escrito en Rust, un único ejecutable de ~20 MB.</p>

<p align="center">
  <a href="https://github.com/Kinolog76/OpenWispr/releases"><img src="https://img.shields.io/github/v/release/Kinolog76/OpenWispr?label=download" alt="Última versión"></a>
  <a href="https://github.com/Kinolog76/OpenWispr/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/Kinolog76/OpenWispr/ci.yml?branch=main&label=CI" alt="CI"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4" alt="Windows 10 y 11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-green" alt="MIT"></a>
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.fr.md">Français</a> · <b>Español</b> · <a href="README.ru.md">Русский</a> · <a href="README.uk.md">Українська</a></p>

<p align="center"><img src="docs/screenshots/settings-dark.png" alt="Configuración de OpenWispr en tema oscuro"></p>

## Por qué OpenWispr

**No interrumpe tu flujo.** Mantén pulsado un atajo en cualquier editor, navegador, terminal o chat, habla y suelta: OpenWispr graba en memoria, transcribe localmente y pega el texto en el cursor sin robar el foco ni abrir ventanas molestas.

**Funciona con cualquier distribución de teclado.** En lugar de estropear tildes, eñes, cirílico o emojis cuando cambia el idioma del teclado, escribe UTF-16 limpio en el portapapeles y envía la tecla virtual física `Ctrl+V` (`VK_V`) —con opción de restaurar tu portapapeles anterior— o escribe directamente Unicode mediante `SendInput`.

**Tu voz nunca sale de tu PC.** El filtro de silencio (`silero-vad-crs`) y el motor Whisper (`whisper-rs` / `whisper.cpp`) se ejecutan 100 % en local dentro de un solo ejecutable. Sin APIs en la nube, sin Python y sin telemetría.

**Mantiene limpio Windows.** La configuración vive en `%APPDATA%\OpenWispr\config.json` y los modelos GGML en `%USERPROFILE%\.cache\openwispr\models\`. El inicio automático solo toca una clave en `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` si lo activas.

Si OpenWispr te resulta útil, una ⭐ en GitHub ayuda a que más personas lo descubran.

## Características

<table>
  <tr>
    <td width="50%"><img src="docs/screenshots/settings-dark.png" alt="Tema oscuro"></td>
    <td width="50%"><img src="docs/screenshots/settings-light.png" alt="Tema claro"></td>
  </tr>
  <tr>
    <td>Tema oscuro con gestor de modelos, estado de caché e indicador listo.</td>
    <td>Tema claro con el mismo sistema visual <code>eframe</code>/<code>egui</code> adaptado a DPI.</td>
  </tr>
</table>

Las capturas muestran un diseño anterior de Ajustes que incluía el selector de precisión.

**Reconocimiento y Modelos**
- Modelos Whisper GGML desde `tiny` y `small` hasta `large-v3` y `large-v3-turbo`, descargables desde Ajustes con barra de progreso.
- Silero VAD integrado (`silero-vad-crs`) recorta silencios previos, reduce alucinaciones y acelera la respuesta.
- Tamaño de haz (`Beam size 1..5`), compilaciones CPU AVX2 / OpenMP / Portable y opción GPU (`--features vulkan` o `--features cuda`).

**Texto e Idiomas**
- Reconoce ~90 idiomas (detección automática o código fijo `es`, `en`, `de`, `fr`, `ru`, `uk`…).
- Interfaz en 15 idiomas de la UE y CEI con detección automática del idioma de Windows (inglés por defecto).
- Puntuación automática, comandos de voz ("comma", "new line", «запятая»…) y diccionario propio.

**Atajos y Windows**
- Hook global `WH_KEYBOARD_LL` compatible con cualquier combinación de `Ctrl`, `Win`, `Alt` y `Shift` (`Ctrl+Win` por defecto), en modo Push-to-Talk o Alternar.
- Protección de instancia única mediante mutex de Win32, icono de estado en bandeja, medidor de micrófono en vivo e inicio silencioso sin permisos de administrador.

## Instalación

Ejecuta [OpenWispr-Setup.exe](https://github.com/Kinolog76/OpenWispr/releases/latest/download/OpenWispr-Setup.exe). El instalador elige la versión para Intel/AMD o Windows en ARM64, incluye las bibliotecas de Visual C++ y actualiza cualquier instalación existente en su carpeta. Conserva tus ajustes y modelos descargados.

Las versiones portátiles se ejecutan directamente desde el EXE descargado.

- **Intel y AMD de 64 bits modernos (`avx2`)**, `OpenWispr-Portable-Intel-AMD-AVX2.exe`: recomendado para Intel Haswell+ y AMD Ryzen+.
- **OpenMP multihilo (`openmp`)**, `OpenWispr-Portable-Intel-AMD-AVX2-OpenMP.exe`: AVX2 + OpenMP (requiere `vcomp140.dll`).
- **Universal de 64 bits (`portable`)**, `OpenWispr-Portable-Intel-AMD.exe`: para cualquier PC Windows x86_64 sin AVX2.
- **ARM64 (`arm64`)**, `OpenWispr-Portable-ARM64.exe`: compilación nativa para Windows en ARM64.

Los binarios aún no llevan firma digital, por lo que Windows SmartScreen puede pedir confirmación la primera vez.

Si al ejecutar una versión portátil Windows indica que falta una DLL, instala [Microsoft Visual C++ Redistributable v14](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist/) para la arquitectura de tu compilación. La variante OpenMP también utiliza `VCOMP140.dll` de ese paquete.

La versión incluye el archivo de código fuente `OpenWispr-<version>-source.zip` y `SHA256SUMS.txt`. Antes de ejecutar o extraer la descarga, compara el resultado de `Get-FileHash -LiteralPath ".\archivo" -Algorithm SHA256` con la línea correspondiente.

<details>
<summary><b>Opciones CLI y bandeja del sistema</b></summary>

| Comando / Acción | Comportamiento |
| --- | --- |
| `OpenWispr.exe` | Iniciar en la bandeja del sistema |
| `OpenWispr.exe --settings` | Abrir directamente la ventana de Ajustes |
| `OpenWispr.exe --selftest` | Graba cinco segundos con el micrófono seleccionado e imprime el texto reconocido |
| Clic izquierdo / Clic derecho → Salir | Abrir Ajustes / Cerrar la aplicación |

</details>

## Uso y Ajustes

1. Inicia `OpenWispr.exe` y espera a que el icono de la bandeja se ponga **verde**.
2. Coloca el cursor en cualquier campo de texto.
3. Mantén pulsado `Ctrl+Win`, habla y suelta — el icono cambia a **azul** mientras transcribe e inserta el texto.

<details>
<summary><b>Ajustes guardados en %APPDATA%\OpenWispr\config.json</b></summary>

| Ajuste | Descripción |
| --- | --- |
| **Modelo Whisper** | `tiny` / `base` / `small` / `medium` / `large-v3` / `large-v3-turbo` |
| **Idioma de voz** | Código fijo (`es`, `en`, `ru`, …) o `auto` |
| **Dispositivo** | `CPU` o `GPU` (si se compila con `vulkan` / `cuda`) |
| **Beam y VAD** | Tamaño de haz (`1..5`) y filtro de silencio Silero VAD |
| **Puntuación y Diccionario** | Puntuación auto, comandos por voz y términos propios |
| **Atajo e Inserción** | Push-to-Talk / Alternar, portapapeles `VK_V` o `SendInput` |
| **Tema e Idioma UI** | Oscuro / Claro + 15 idiomas (`auto` detecta Windows) |

</details>

## FAQ

<details>
<summary><b>¿Qué archivo necesito para Intel, AMD o ARM64?</b></summary>

Tanto los procesadores Intel como los AMD usan arquitectura `x64` (`AMD64`). Usa `OpenWispr-Portable-Intel-AMD-AVX2.exe` en equipos modernos Intel/AMD, `OpenWispr-Portable-Intel-AMD.exe` si no tienes AVX2, y `OpenWispr-Portable-ARM64.exe` en equipos Windows ARM64.

</details>

<details>
<summary><b>¿Qué modifica en Windows y cómo se desinstala?</b></summary>

No instala controladores ni servicios. Solo guarda `%APPDATA%\OpenWispr\config.json` y `%USERPROFILE%\.cache\openwispr\models\`, más una entrada en `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` si activas el inicio automático. Para desinstalarlo, desactiva esa opción, cierra desde la bandeja y borra el ejecutable y esas dos carpetas.

</details>

## Compilar desde el código fuente

Requisitos en Windows 10/11: [Rust 1.95+](https://rustup.rs/) (MSVC), Visual Studio 2022 Build Tools (MSVC + CMake) y LLVM (`winget install LLVM.LLVM`).

```powershell
git clone https://github.com/Kinolog76/OpenWispr.git
cd OpenWispr
$env:LIBCLANG_PATH = "C:\Program Files\LLVM\bin"
cargo test --locked
cargo build --release --locked
```

Ejecuta los comandos en Developer PowerShell con CMake en PATH. El ejecutable se genera en `target\release\OpenWispr.exe`.

Opciones: `--features vulkan`, `--features cuda`, `--features openmp`.

## Agradecimientos, Privacidad y Licencia

Basado en [whisper-rs](https://docs.rs/whisper-rs) (`whisper.cpp`), [silero-vad-crs](https://crates.io/crates/silero-vad-crs), [eframe / egui](https://github.com/emilk/egui), [cpal](https://github.com/RustAudio/cpal) y [tray-icon](https://github.com/tauri-apps/tray-icon). Inspirado en [Wispr Flow](https://wisprflow.ai/).

El audio se procesa únicamente en memoria RAM y se descarta al instante; la única conexión a Internet es la descarga única del modelo GGML elegido desde Hugging Face. Licencia [MIT](LICENSE). No afiliado a Wispr Flow.
