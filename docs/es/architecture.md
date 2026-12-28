# Arquitectura (registro de decisión, 2026-12-28)

## Decisión

- **Núcleo Rust compartido** (`crates/`): abstracción ASR sobre TinyASR, gestor de modelos, pipeline de audio (remuestreo/mono/búfer circular), VAD/fin de enunciado, posprocesamiento de texto (diccionario, espaciado de puntuación fa/en), almacenamiento (ajustes/historial, solo local), traits de plataforma.
- **Capa de escritorio + móvil: Tauri 2** con una interfaz React + TypeScript (fa/en, RTL). Tauri ofrece instaladores pequeños (WebView del sistema), plugins de bandeja, atajo global, inicio automático y portapapeles en escritorio, y destinos Android/iOS desde la misma base de código.
- **Puentes nativos donde Tauri no puede llegar**:
  - Android: teclado Kotlin `InputMethodService` + servicio en primer plano, llamando al núcleo Rust mediante enlaces estilo JNI/UniFFI.
  - iOS: la aplicación contenedora Swift graba (micrófono), la extensión de teclado solo inserta texto compartido mediante un App Group. Sin intento de eludir la falta documentada de acceso al micrófono en las extensiones de teclado.
  - Linux Wayland: las aplicaciones no pueden registrar atajos globales; la aplicación expone control remoto CLI (`--toggle`, `--cancel`, estilo Handy) para que los usuarios vinculen un atajo del compositor (Hyprland/KDE/GNOME) a él. X11 usa el plugin de atajo global. Inserción de texto: portapapeles + pegado sintético donde se permite, respaldo solo portapapeles, siempre documentado por sesión.
- **Gestor de modelos**: manifiesto versionado (`models/manifest.json`) con revisión de Hugging Face fijada, tamaño y SHA-256 por paquete, descarga reanudable, instalación atómica (descargar → verificar → renombrar), cancelación, instalación manual/sin conexión. Paquete por defecto: `en-fa`. Solo paquetes de ejecución `.tzf.gz`, nunca checkpoints float32.
- **Licencia**: GPL-3.0-or-later para todo el producto (código+modelos TinyASR). NOTICE lleva la atribución de TinyASR, Silero VAD (MIT) y YODAS v3 (CC BY 3.0).

## Por qué no las alternativas

- Electron (OpenWhispr): la huella contradice el objetivo ligero.
- Aplicaciones nativas separadas por plataforma: cinco bases de código, sin núcleo compartido.
- Whisper.cpp: tamaños de modelo (≥148 MB) e historia persa más débil que un paquete fa dedicado de 34 MiB; se mantiene posible tras la abstracción ASR.

## Reglas de honestidad de plataforma

- «Compatible» significa: punto de entrada real + integración probada, etiquetada como compilado / probado unitariamente / probado en integración / emulador / dispositivo físico.
- IPA de iOS solo con credenciales de firma; en caso contrario, archivo de simulador/sin firmar, etiquetado como tal.
- Los límites de inserción y atajo de Wayland se documentan, no se ocultan.

## Orden de construcción

1. Validar TinyASR: compilar en Linux x86_64, transcribir muestras fa+en, medir RAM/latencia/RTF.
2. Núcleo Rust + gestor de modelos + prueba de dictado CLI.
3. Escritorio Tauri (Linux primero: Arch es el sistema del mantenedor).
4. Aplicación Android + IME.
5. Aplicación iOS + extensión de teclado.
6. Matriz CI, empaquetado, automatización de releases, documentación fa/en en todo momento.

_Esta traducción es una traducción inicial/automática; las mejoras son bienvenidas._
