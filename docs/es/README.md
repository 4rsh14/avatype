# AvaType — آواتایپ

[English](../../README.md) | [فارسی](../fa/README.md)

[Afrikaans](../af/README.md) · [አማርኛ](../am/README.md) · [العربية](../ar/README.md) · [অসমীয়া](../as/README.md) · [Azərbaycan](../az/README.md) · [Башҡорт](../ba/README.md) · [Беларуская](../be/README.md) · [Български](../bg/README.md) · [বাংলা](../bn/README.md) · [Bosanski](../bs/README.md) · [Čeština](../cs/README.md) · [Dansk](../da/README.md) · [Deutsch](../de/README.md) · [Ελληνικά](../el/README.md) · [English](../../README.md) · **Español** · [Eesti](../et/README.md) · [فارسی](../fa/README.md) · [Suomi](../fi/README.md) · [Français](../fr/README.md) · [ગુજરાતી](../gu/README.md) · [עברית](../he/README.md) · [हिन्दी](../hi/README.md) · [Hrvatski](../hr/README.md) · [Magyar](../hu/README.md) · [Հայերեն](../hy/README.md) · [Bahasa Indonesia](../id/README.md) · [Íslenska](../is/README.md) · [Italiano](../it/README.md) · [日本語](../ja/README.md) · [ქართული](../ka/README.md) · [Қазақша](../kk/README.md) · [ខ្មែរ](../km/README.md) · [ಕನ್ನಡ](../kn/README.md) · [한국어](../ko/README.md) · [کوردی](../ku/README.md) · [Кыргызча](../ky/README.md) · [ລາວ](../lo/README.md) · [Lietuvių](../lt/README.md) · [Latviešu](../lv/README.md) · [Македонски](../mk/README.md) · [മലയാളം](../ml/README.md) · [Монгол](../mn/README.md) · [मराठी](../mr/README.md) · [Bahasa Melayu](../ms/README.md) · [မြန်မာ](../my/README.md) · [Nederlands](../nl/README.md) · [Norsk](../no/README.md) · [ଓଡ଼ିଆ](../or/README.md) · [ਪੰਜਾਬੀ](../pa/README.md) · [Polski](../pl/README.md) · [Português](../pt/README.md) · [Română](../ro/README.md) · [Русский](../ru/README.md) · [සිංහල](../si/README.md) · [Slovenčina](../sk/README.md) · [Slovenščina](../sl/README.md) · [Shqip](../sq/README.md) · [Српски](../sr/README.md) · [Svenska](../sv/README.md) · [தமிழ்](../ta/README.md) · [తెలుగు](../te/README.md) · [Тоҷикӣ](../tg/README.md) · [ไทย](../th/README.md) · [Türkmen](../tk/README.md) · [Türkçe](../tr/README.md) · [Татарча](../tt/README.md) · [Українська](../uk/README.md) · [اردو](../ur/README.md) · [Oʻzbek](../uz/README.md) · [Tiếng Việt](../vi/README.md) · [粵語](../yue/README.md) · [中文](../zh/README.md)

**Dictado por voz gratuito, de código abierto y sin conexión en primer lugar** para Linux, Windows, macOS, Android e iOS. El persa y el inglés son de primera clase. Impulsado por los modelos TinyASR INT4 de Telegram: todo el paquete persa + inglés — reconocedor, detección de actividad de voz, identificación de idioma y división en párrafos — es una descarga única de **36,6 MB**. Después de eso, todo funciona sin conexión.

Sin cuenta. Sin nube. Sin clave de API. Sin suscripción. Sin telemetría. Tu voz nunca sale de tu dispositivo.

## Estado

Desarrollo temprano (0.2.0, sin publicar). Lo que existe hoy, con evidencia de pruebas etiquetada honestamente:

| Pieza | Estado |
|---|---|
| Validación del motor TinyASR (fa/en) | ✅ medida en Linux x86_64 — [informe](tinyasr-validation.md) |
| Núcleo Rust (gestor de modelos, audio, texto, almacenamiento) | ✅ pruebas unitarias + de integración |
| CLI (`download-model`, `transcribe`, `doctor`) | ✅ de extremo a extremo en Linux |
| Aplicación de escritorio (Tauri 2, fa/en RTL) | ✅ el frontend compila, Rust compila, binario de release de Linux construido; pruebas reales de micrófono/inserción pendientes |
| Aplicación Android + teclado de voz IME | 🟡 código completo, la puerta de compilación es CI (aún sin SDK en el entorno de desarrollo) |
| Aplicación iOS + extensión de teclado | 🟡 código completo, build de simulador sin firmar en CI |
| CI/CD (pruebas, bundles, APK/AAB, releases) | ✅ workflows escritos |

Nada está publicado en Google Play ni en la App Store.

## Cómo funciona

- **Motor:** TinyASR (vendored, Apache-2.0), sesiones en streaming con texto parcial en vivo, detección de fin de turno, puntuación, mayúsculas y marcas de tiempo por palabra. Exactamente un idioma por reconocimiento; «auto» ejecuta primero la identificación de idioma tinylid.
- **Modelos:** descargados una vez desde Hugging Face (`TelegramMessenger/TinyASR`), fijados en `models/manifest.json`, verificados con SHA-256, reanudables, instalados atómicamente. Se admite la instalación manual/sin conexión desde archivos `.gz` locales.
- **Escritorio:** atajo global (Alt+Space) donde la plataforma lo permite, bandeja, inserción de texto con respaldo de portapapeles. En **Wayland** los atajos globales y la entrada sintética los controla el compositor, así que vincula en su lugar un atajo del compositor a `avatype --toggle`.
- **Android:** aplicación nativa más un teclado de voz real (IME) que puedes seleccionar en los ajustes del sistema; el texto dictado se confirma en cualquier campo.
- **iOS:** las extensiones de teclado no pueden acceder al micrófono (restricción de Apple, no eludida). Grabas en la aplicación AvaType; la extensión de teclado inserta el texto mediante el App Group compartido. Respaldo de copiar/compartir incluido.

## Rendimiento medido (Linux x86_64, habla sintética limpia)

- Clip persa de 8,2 s: transcrito palabra por palabra en 318 ms (RTF 0,039, ~25× tiempo real), ID de idioma p = 0,955.
- Clip inglés de 6,8 s: palabra por palabra, 383 ms (RTF 0,056).
- Carga del modelo 0,3–0,9 s; RSS máximo 80–95 MB incluyendo VAD + LID.
- Binario CLI 4,1 MB; binario de escritorio 21 MB.

La precisión con micrófono real y el rendimiento en teléfonos aún deben medirse; el habla sintética es más fácil que el habla real. Benchmarks de TinyASR upstream (no nuestros): persa FLEURS WER 5,5.

## Compilar desde el código fuente

```sh
# Core + CLI
cargo test --workspace --release
cargo run --release -p avatype-cli -- download-model
cargo run --release -p avatype-cli -- transcribe sample.wav auto

# Desktop (needs WebKitGTK on Linux, see docs)
cd apps/desktop && npm ci && npm run tauri dev
```

Android necesita el NDK y `cargo-ndk`; iOS necesita Xcode y XcodeGen. Consulta [arquitectura](architecture.md) y [notas de plataforma](platforms.md).

## Documentación

- [Investigación: proyectos comparables](research.md)
- [Arquitectura](architecture.md)
- [Validación de TinyASR](tinyasr-validation.md)
- [Notas de plataforma y limitaciones](platforms.md)
- [Privacidad](privacy.md)
- [Solución de problemas](troubleshooting.md)

## Licencia

Apache-2.0 (consulta [LICENSE](../../LICENSE)). El código y los modelos de TinyASR son Apache-2.0; Silero VAD es MIT; los datos de entrenamiento de TinyASR (YODAS v3) son CC BY 3.0. Atribución completa en [NOTICE](../../NOTICE).

## Contribuir

Consulta [CONTRIBUTING.md](../../CONTRIBUTING.md). La documentación se publica en inglés y persa a la vez; las afirmaciones sobre plataformas necesitan evidencia de pruebas etiquetada.

_Esta traducción es una traducción inicial/automática; las mejoras son bienvenidas._













---

> **AvaType 0.6.0 status note (English; this translation is
> preliminary/machine-translated and may lag the maintained English
> and Persian docs):** **v0.5.9 is the current published release**
> (Apache-2.0) — download it from
> <https://github.com/4rsh14/avatype/releases> or the project
> page <https://4rsh14.github.io/avatype/>. **0.6.0 is in
> development** (not yet published): TinyTranslate any-to-any
> offline speech translation — speak one language, type another,
> direct among all 73 speech languages (82 languages with modular
> shared packs; first direction ~47 MB, each extra language
> ~10 MB, pinned SHA-256, finalized segments only, original text
> as fallback), with Mozilla Bergamot fa<->en kept as the
> light/fast fallback (~15 MB per direction)
> (docs/en/translation.md). 0.5.9: offline speech translation
> fa<->en with Bergamot. 0.5.8: shift types uppercase again in the
> Cyrillic/Greek/Armenian/Georgian keyboards (effectively
> lowercase-only in 0.5.7), and media/subtitle transcription
> misses less speech (inner/outer VAD match, gain
> normalization, suspicious-gap recovery). AvaType is
> not Persian-specific; Persian is a strength, not the
> boundary. 0.5.7: Android keyboard redesign — mic in the
> toolbar instead of oversized voice bars, rebuilt Persian
> layout, and a typeable layout for every one of the 73
> voice-supported languages (globe tap cycles, long-press
> picks; Chinese/Cantonese are Latin layouts without a
> candidate engine yet). 0.5.6: in-app updater — Android checks version.json on
> launch (6h throttle, opt-out), downloads the signed APK
> in-app, verifies SHA-256 and the signing certificate, and
> hands off to Android's native update prompt; desktop
> AppImage/Windows/macOS update via the minisign-verified
> Tauri updater (deb/rpm get verified-download guidance);
> iOS shows an honest notice. 0.5.5: a voice-typing experience
> release — core prefix-diff text synchronization (minimal range
> updates, user-edit freeze/protection, recognized text never
> silently discarded) wired into the Android IME with a
> pure-Kotlin fallback, labelled dictation states with live
> preview and best-partial recovery, session/VAD/decode
> configuration with a configurable final beam, deterministic
> paragraph segmentation, model download/resume/storage
> management, and a Persian regression suite. 0.5.4: dictation
> performance — a smart thread budget on desktop/Android/iOS
> (auto/low/balanced/max, big-core aware on Android), a parallel
> long-dictation final pass on Android, efficiency tuning and an
> official benchmark page. 0.5.3 features: a
> faster media pipeline — parallel speech-segment transcription
> with a smart thread budget, Silero VAD silence skipping,
> streaming bounded-memory decode — plus honest GPU work: a
> feasibility study, runtime GPU detection and backend selection
> in `avatype-agent` (`gpu` CLI, MCP `gpu_status`, 32 tools) with
> explicit CPU fallback until a GPU kernel is measured on real
> hardware, and Android backup/migration export-import. 0.5.2:
> pure-black premium theme system and themes as data (validated
> JSON theme format, `avatype-agent theme` CLI, MCP theme tools).
> 0.5.1: Apache-2.0 licensing after upstream TinyASR relicensed,
> Android debug builds as a separate testing app
> (`app.avatype.debug`) so signed updates install in place,
> Gboard-grade keyboard. Earlier: multilingual model packs
> registered once for all their languages (73 language codes
> across 38 packs), mixed Persian/English code-switching
> preserved, intent-aware local formatting (no cloud LLM), a full
> Android keyboard with voice dictation primary, long/streaming
> recording, and `avatype-agent`, a standalone no-GUI binary
> exposing AvaType over MCP (stdio) and a CLI for AI agents.
> Honest limits: recognition quality is not claimed equal for
> all 73 languages; GPU execution does not exist yet (detection/
> reporting only); iOS ships as a labelled simulator build only
> and its keyboard extension cannot access the microphone (Apple
> restriction) or import custom themes; Android's signed APK is
> self-signed and hosted on the project page; macOS is ad-hoc
> signed/not notarized and Windows is unsigned; nothing is
> published to Google Play or the App Store; physical-device
> testing is still pending (Galaxy A52s + Linux).
> Maintained docs: [English](../../README.md) ·
> [Persian](../fa/README.md).
