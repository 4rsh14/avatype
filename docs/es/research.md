# Investigación: proyectos existentes y TinyASR (2026-12-28)

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Estado: inspección a nivel de código fuente de README públicos, licencias, estructura de repositorios y listas de workflows. No se ejecutó ni copió código de terceros.

## Proyectos de referencia

| Proyecto | Stack | Plataformas | ASR | Licencia | Qué demuestra / límites |
|---|---|---|---|---|---|
| Voquill | Monorepo Tauri + TypeScript, móvil + escritorio + empresa + CLI | macOS/Windows/Linux, móvil | Whisper local (GPU opcional) o proveedores en la nube, limpieza con IA, sincronización de glosario | AGPL-3.0 | Existe una superficie de producto completa, pero el alcance (empresa, sincronización, nube) es mucho más pesado que una herramienta ligera sin conexión. |
| Handy | Tauri (Rust + React), empaquetado Nix | Escritorio Windows/macOS/Linux | Whisper Small/Medium/Turbo/Large + Parakeet V3, Silero VAD | MIT | Referencia de UX de escritorio más cercana: atajo de mantener/alternar, pegar en cualquier campo, flags CLI de control remoto (`--toggle-transcription`, `--cancel`) — el patrón de solución para Wayland. Sin móvil, los modelos son de cientos de MB. |
| OpenWhispr | Electron + React, móvil Expo | macOS/Windows/Linux, móvil | Whisper/Parakeet/CoreML local + nube BYOK, reuniones, diarización, agentes | MIT | Conjunto de funciones y matriz de releases más amplios (dmg/exe/AppImage/deb/rpm), pero la huella de Electron y el alcance de nube/agentes contradicen el objetivo ligero. |
| JDrechsler/speech-to-text | Tauri (Svelte) | Escritorio macOS/Windows/Linux | Whisper local (148 MB–1,6 GB) o nube BYOK, reescritura con LLM, perfiles por aplicación | MIT | Buenos patrones: cargar el modelo al usar el atajo / descargar tras inactividad, respaldo de portapapeles cuando se deniega Accesibilidad, tabla honesta de «¿a dónde va mi voz?». Sin móvil. |
| TinyASR (dkaraush) | Biblioteca Rust sin dependencias, API C, WASM | Móvil/escritorio/navegador (afirmado) | INT4 Zipformer/Zapformer, 38 paquetes / 75 idiomas, streaming + segunda pasada, puntuación, marcas de tiempo, Silero VAD, LID tinylid, párrafos tinypar | GPL-3.0-or-later (código **y** modelos) | El diferenciador: ~30–38 MiB por paquete, ~40–46 MB de RAM. Existe paquete persa; también existe un paquete combinado `en-fa`. |

## Datos de TinyASR verificados en fuentes oficiales

- Crate de Rust `tinyasr` 0.1.0, edición 2024, `crate-type = ["rlib", "staticlib"]`, funciones `std` (por defecto) y `c-api`, **cero dependencias**. Build nativo: `cargo build --release --features c-api` → `libtinyasr.a`, cabeceras `include/tinyasr.h`, `include/tinylid.h`.
- Kernels SIMD: ARM i8mm/dotprod/NEON, x86_64 AVX-512 VNNI/AVX-VNNI/AVX2/AVX, WASM SIMD128. Solo CPU.
- Modelos en Hugging Face `TelegramMessenger/TinyASR`: `models/*.tzf.gz` (38 paquetes), `tinylid.bin.gz` (~4 MiB, 78 idiomas), `tinypar.tpar.gz` (~700 KB), `silero_vad.onnx.gz`. Los checkpoints float32 bajo `checkpoints/float32/` nunca deben ser descargados por usuarios finales.
- Persa: FLEURS WER/CER 5,5/1,9, Common Voice 17 11,7/3,1 (benchmark upstream, paquete 34,2 MiB). Inglés: 7,8/3,4 FLEURS, 13,5/6,6 CV17. Son cifras upstream, no nuestras mediciones.
- Existe un paquete `en-fa`, así que la instalación por defecto persa+inglés puede ser una sola descarga de ~35 MiB en lugar de dos paquetes.
- Licencia: GPL-3.0-or-later para la biblioteca y los modelos; upstream pide explícitamente a los distribuidores que publiquen el código fuente de la aplicación. Silero VAD es MIT; los datos de entrenamiento YODAS v3 son CC BY 3.0 (atribución requerida).

## Qué hace este proyecto de forma diferente

1. TinyASR primero en lugar de Whisper: un paquete de ~35 MiB cubre fa+en, frente a descargas de Whisper de 148 MB–1,6 GB en las referencias.
2. Sin nube, sin cuenta, sin clave de API, sin telemetría — en absoluto, no como un modo.
3. Persa/inglés de primera clase: interfaz RTL, dictado mixto fa/en, diccionario fa.
4. IME real de Android (InputMethodService) y un diseño iOS conforme (las extensiones de teclado no tienen acceso al micrófono; la grabación ocurre en la aplicación contenedora, el texto lo inserta la extensión mediante App Group).
5. GPL-3.0-or-later para todo el producto, cumpliendo las obligaciones de TinyASR en lugar de fingir una licencia permisiva.

## Preguntas abiertas para validar construyendo (no supuestas)

- Superficie exacta de la API de Rust de `tinyasr` 0.1.0 (tipo de sesión de streaming, formato de audio: frecuencia de muestreo/canales esperados, modelo de hilos, cancelación).
- Si la crate está publicada en crates.io o debe ser una dependencia git fijada; fijar por commit en cualquier caso.
- Carga de archivos de modelo: carga en streaming de `.tzf.gz` frente a `.tzf` descomprimido.
- Comportamiento en Linux ARM64, Windows ARM64, macOS Intel (respaldos SIMD).
- Límites de memoria de la extensión de teclado iOS frente a ~46 MB de RAM del modelo: el modelo probablemente no puede vivir en la extensión; debe vivir en la aplicación contenedora.

## Nombre

El nombre de trabajo original «VoxType» choca con al menos tres proyectos públicos de dictado por voz (zkwi/VoxType, melody0709/VoxType, prskid1000/voxtype). El proyecto se renombró a **AvaType** (آواتایپ) el 2026-12-28.

_Esta traducción es una traducción inicial/automática; las mejoras son bienvenidas._
