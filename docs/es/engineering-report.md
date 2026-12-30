# Informe de ingeniería — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Estado honesto de AvaType 0.2.0 (sin publicar). Etiquetas de evidencia: compilado / unitario / integración / emulador / físico.

## Implementado

- **Investigación** de Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text y TinyASR con licencias ([research.md](research.md)). Nombre cambiado de VoxType (chocaba con ≥3 proyectos) a AvaType.
- **Núcleo Rust** (`avatype-core`): manifiesto de modelos fijado, descargas de modelos atómicas reanudables verificadas con SHA-256 (+ instalación manual sin conexión, manejo de proxy/NO_PROXY), ayudantes de pipeline de audio, normalización de texto fa/en, diccionario personalizado con sesgo de reconocimiento, ajustes/historial locales, trait `AsrEngine` + implementación TinyASR con sesiones de streaming y detección de idioma.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto), `doctor`. Binario de 4,1 MB.
- **Escritorio** (Tauri 2 + React/TS, fa RTL + en): captura de micrófono (cpal), dictado en streaming con parciales en vivo, ID automático de idioma, inserción con respaldo de portapapeles, bandeja, atajo global Alt+Space, control remoto de instancia única `--toggle`/`--cancel` para Wayland, historial.
- **Android** (Kotlin): aplicación con descarga de modelo y dictado, teclado de voz IME real que confirma texto en cualquier campo, mediante FFI JNI.
- **iOS** (SwiftUI + extensión UIKit): la aplicación contenedora graba y transcribe; la extensión de teclado inserta mediante App Group (las extensiones no tienen acceso al micrófono — documentado, no eludido).
- **FFI** (`avatype-ffi`): enlaces ABI C + JNI sobre el núcleo.
- **CI/CD:** CI (fmt/clippy/pruebas en Linux/Windows/macOS, build del frontend, validación del manifiesto), bundles de escritorio (AppImage/DEB/RPM, MSI/NSIS, DMG), móvil (APK/AAB mediante cargo-ndk, simulador iOS), releases etiquetadas con SHA256SUMS, workflows de calidad de código y seguridad, dependabot, plantillas de issue/PR.
- **Documentación:** README bilingüe, investigación, arquitectura, validación, plataformas, privacidad, solución de problemas; CONTRIBUTING, SECURITY, CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## Realmente probado

| Prueba | Evidencia |
|---|---|
| Transcripción TinyASR fa/en, LID, streaming, marcas de tiempo | integración, Linux x86_64, habla Piper sintética, palabra por palabra |
| Sumas de comprobación del manifiesto de modelos frente a descargas reales | integración |
| Reanudación de descarga (Range), reintento por lectura corta, rechazo por suma de comprobación, instalación atómica | unitario (servidor HTTP local) |
| Audio mono/remuestreo/búfer circular/silencio, diccionario/espaciado/RTL de texto, ida y vuelta de almacenamiento | unitario (8 pruebas del núcleo) |
| Suite de pruebas upstream de TinyASR | unitario (32 pruebas) |
| CLI de extremo a extremo: instalar → doctor → transcribir fa/en auto | integración, Linux |
| Build del frontend de escritorio (tsc + vite) | compilado |
| Capa Rust de escritorio `cargo check` + binario de release (21 MB) | compilado, Linux |
| Crate FFI con función JNI | compilado, Linux |
| Validez del YAML de workflows | analizado |

## Rendimiento medido (esta máquina: VM Linux x86_64, 4 vCPU)

- fa 8,19 s: pasada de archivo 318 ms (RTF 0,039); CLI de extremo a extremo 0,78–1,17 s de tiempo real incluyendo inicio del proceso + carga del modelo; RSS máximo 96 MB.
- en 6,80 s: pasada de archivo 383 ms (RTF 0,056); CLI 0,63–0,67 s; RSS ~91 MB.
- RTF de ráfaga en streaming 0,30–0,39 con 20–23 parciales por clip.
- LID ~105–114 ms, p ≈ 0,95 en ambos idiomas.
- Descarga del paquete de modelos 36,6 MB; instalado 41 MB; carga 0,3–0,9 s.
- Repite con `benchmarks/run.sh`.

Advertencia: habla TTS sintética limpia. La precisión con micrófono real, entornos ruidosos, grabaciones largas y la térmica de teléfonos no están medidos.

## Aún no verificado / incompleto

- **Push a GitHub:** el repositorio `4rsh14/avatype` existe pero el conector GitHub de Muse tiene actualmente acceso de solo lectura (403 al escribir); aún no se ha subido nada, así que CI nunca se ha ejecutado. El primer push será la verdadera puerta de compilación para Windows/macOS/Android/iOS.
- **Android:** no compilado localmente (sin SDK/NDK en el entorno de desarrollo); Kotlin + Gradle + JNI están escritos contra API documentadas. Pruebas en emulador y físicas (Galaxy A52s) pendientes.
- **iOS:** no compilado localmente (sin Xcode); el build de simulador sin firmar está en CI. El IPA firmado requiere secretos de firma.
- **Uso real de escritorio:** la captura de micrófono, el atajo global y la inserción de texto necesitan pruebas físicas en Arch/Wayland, Windows y macOS. La ventana superpuesta y los ajustes por aplicación aún no están construidos; la interfaz de ajustes es mínima (idioma + historial).
- **La descarga de modelo por HTTPS real** no se ejercitó desde el sandbox de desarrollo (el proxy de salida rechaza el cliente HTTP); la misma ruta de código está cubierta por pruebas de reanudación con servidor local e instalaciones con archivos preparados.
- **Fijación de revisión HF:** el manifiesto fija sumas de comprobación y la revisión `main`; fija un SHA de commit antes de la primera release.
- La marca es un icono provisional generado; aún sin capturas de pantalla.
- Sin publicación en tiendas (Play/App Store) — por diseño, necesita autorización explícita y credenciales.

## Obligaciones de licencia

- Todo el producto GPL-3.0-or-later (el código + modelos TinyASR lo requieren).
- El código fuente TinyASR vendored no está modificado excepto campos de empaquetado; `crates/tinyasr/VENDORED.md` registra el commit fijado. Crates.io `tinyasr` 0.1.0 es API v9, de ahí el vendoring de API v10.
- NOTICE lleva la atribución de Silero VAD (MIT) y YODAS v3 (CC BY 3.0). Las licencias de dependencias se comprueban en el workflow de seguridad; la salida de `cargo license` debería revisarse por release.

_Esta traducción es una traducción inicial/automática; las mejoras son bienvenidas._

---

> **AvaType 0.2.0 status note (English; this translation is
> preliminary/machine-translated and may lag the maintained English
> and Persian docs):** 73 language codes across 38 model packs,
> 36.6-46.3 MB per pack download. Desktop dictation is streaming;
> mobile dictation is batch mode (record, then transcribe) with
> voice-dictation keyboards, not full QWERTY keyboards. iOS keyboard
> extensions cannot access the microphone (Apple restriction):
> record in the app, insert from the keyboard. Recognition quality
> is not claimed to be equal for all 73 languages; measured evidence
> covers Persian/English synthetic speech. Without signing secrets,
> Android artifacts are unsigned/debug, iOS is a labelled simulator
> build only, and desktop bundles are unsigned/unnotarized. Nothing
> is published to Google Play or the App Store. The icon is a
> generated placeholder; there are no screenshots yet.
