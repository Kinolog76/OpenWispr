<div align="center">

# 🎙️ OpenWispr

**Dictado de voz sin conexión, gratuito y en cualquier ventana para Windows — binario nativo en Rust.**

Mantén pulsado un atajo, habla y suelta: tu voz se transcribe localmente y se inserta en la aplicación activa. Una versión libre y open-source de la idea de [Wispr Flow](https://wisprflow.ai/).

![platform](https://img.shields.io/badge/platform-Windows-0078D6)
![rust](https://img.shields.io/badge/rust-2024-orange)
![license](https://img.shields.io/badge/license-MIT-green)
![offline](https://img.shields.io/badge/100%25-offline-success)

[English](README.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · **Español** · [Русский](README.ru.md) · [Українська](README.uk.md)

</div>

---

## 🖼️ Interfaz

| Tema oscuro | Tema claro |
|---|---|
| ![Configuración de OpenWispr (Tema oscuro)](docs/screenshots/settings-dark.png) | ![Configuración de OpenWispr (Tema claro)](docs/screenshots/settings-light.png) |

## ✨ Características

- ⚡ **Binario nativo en Rust** — inicio instantáneo, un único `OpenWispr.exe` (~20 MB), sin Python ni dependencias externas.
- 🔒 **100 % sin conexión** — reconocimiento local mediante [`whisper-rs`](https://docs.rs/whisper-rs) (`whisper.cpp`) y Silero VAD integrado (`silero-vad-crs`).
- 🌍 **Multilingüe** — reconoce ~90 idiomas; interfaz en 15 idiomas de la UE y CEI con detección automática del idioma de Windows.
- 🎨 **Interfaz moderna** — `eframe`/`egui` con temas oscuro/claro, prueba de micrófono en vivo y descarga de modelos con barra de progreso.
- ⌨️ **Atajos configurables** — mantener (Push-to-Talk) o alternar con cualquier combinación de `Ctrl`, `Win`, `Alt`, `Shift` (`Ctrl+Win` por defecto).
- 📋 **Inserción fiable** — pegado `Ctrl+V` mediante código virtual `VK_V` (tildes, eñes, cirílico y emojis en cualquier distribución) o escritura directa Unicode (`SendInput`).
- 🛡️ **Instancia única** — evita ventanas o iconos duplicados mediante mutex de Win32.
- 🚀 **Inicio con Windows** — arranque silencioso opcional vía `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`.

## 🚀 Inicio rápido

### Opción A — Descargar ejecutable (recomendado)

1. Descarga el `.exe` adecuado desde [Releases](../../releases):
   - `OpenWispr-v1.2.0-win-x64-cpu-avx2.exe` — recomendado para CPU x64 modernas (Intel Haswell+ / AMD Ryzen+).
   - `OpenWispr-v1.2.0-win-x64-cpu-portable.exe` — compatible con cualquier PC Windows de 64 bits.
   - `OpenWispr-v1.2.0-win-x64-cpu-openmp.exe` — compilación AVX2 + OpenMP multihilo.
2. Ejecuta `OpenWispr.exe` — el icono pasa de gris (cargando) a **verde** (listo).

> En el primer inicio se descarga el modelo GGML elegido (~460 MB para `small`) en `%USERPROFILE%\.cache\openwispr\models\`.

### Opción B — Compilar desde el código fuente

Requisitos en Windows: [Rust](https://rustup.rs/) (MSVC), Visual Studio 2022 Build Tools (MSVC + CMake) y LLVM (`winget install LLVM.LLVM`).

```powershell
git clone https://github.com/Kinolog76/OpenWispr.git
cd OpenWispr
cargo test
cargo build --release
```

Compilaciones GPU opcionales (requieren Vulkan SDK o NVIDIA CUDA Toolkit):

```powershell
cargo build --release --features vulkan
cargo build --release --features cuda
```

## 🎧 Uso y CLI

1. Inicia `OpenWispr.exe` y espera al icono **verde**.
2. Coloca el cursor en cualquier campo de texto.
3. Mantén pulsado `Ctrl+Win`, habla y suelta.
4. El icono cambia a **azul** mientras transcribe y pega el texto.

**Clic izquierdo** en la bandeja abre Configuración; **clic derecho → Salir** cierra la app.

Opciones CLI: `--settings` (abrir configuración), `--selftest` (prueba de micrófono y modelo de 5 s).

## 🎛️ Ajustes

Se guardan en `%APPDATA%\OpenWispr\config.json`:

| Ajuste | Descripción |
|---|---|
| **Modelo Whisper** | `tiny` / `base` / `small` / `medium` / `large-v3` / `large-v3-turbo` |
| **Idioma de voz** | Código fijo (`es`, `en`, `ru`, …) o `auto` |
| **Dispositivo** | `CPU` o `GPU` (si se compila con `vulkan` / `cuda`) |
| **Beam** | `1` (más rápido) a `5` (mayor precisión) |
| **Filtro de silencio** | Silero VAD recorta pausas y reduce alucinaciones |
| **Puntuación auto** | Sugiere comas, puntos y mayúsculas |
| **Puntuación por voz** | Comandos hablados ("comma", "new line", «запятая»…) |
| **Diccionario propio** | Nombres y términos separados por comas |
| **Tema e idioma** | Oscuro / Claro + 15 idiomas de interfaz (`auto` detecta Windows) |

## 🔐 Privacidad y 📄 Licencia

El audio se procesa únicamente en memoria y se descarta al instante. Licencia [MIT](LICENSE).
