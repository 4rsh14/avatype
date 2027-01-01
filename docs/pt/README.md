<div align="center">

# 🎙️ AvaType

### Digitação por voz offline para 73 idiomas — gratuita, de código aberto, privada por concepção

[![CI](https://github.com/4rsh14/avatype/actions/workflows/ci.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/ci.yml)
[![Desktop build](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml)
[![Mobile build](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml)
[![Security](https://github.com/4rsh14/avatype/actions/workflows/security.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/security.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](../../LICENSE)

**Sem conta · Sem nuvem · Sem chave de API · Sem assinatura · Sem telemetria**

A sua voz nunca sai do seu dispositivo.

</div>

<details>
<summary>🌍 Leia esta página no seu idioma (73 idiomas)</summary>

[Afrikaans](../af/README.md) · [አማርኛ](../am/README.md) · [العربية](../ar/README.md) · [অসমীয়া](../as/README.md) · [Azərbaycan](../az/README.md) · [Башҡорт](../ba/README.md) · [Беларуская](../be/README.md) · [Български](../bg/README.md) · [বাংলা](../bn/README.md) · [Bosanski](../bs/README.md) · [Čeština](../cs/README.md) · [Dansk](../da/README.md) · [Deutsch](../de/README.md) · [Ελληνικά](../el/README.md) · [English](../../README.md) · [Español](../es/README.md) · [Eesti](../et/README.md) · [فارسی](../fa/README.md) · [Suomi](../fi/README.md) · [Français](../fr/README.md) · [ગુજરાતી](../gu/README.md) · [עברית](../he/README.md) · [हिन्दी](../hi/README.md) · [Hrvatski](../hr/README.md) · [Magyar](../hu/README.md) · [Հայերեն](../hy/README.md) · [Bahasa Indonesia](../id/README.md) · [Íslenska](../is/README.md) · [Italiano](../it/README.md) · [日本語](../ja/README.md) · [ქართული](../ka/README.md) · [Қазақша](../kk/README.md) · [ខ្មែរ](../km/README.md) · [ಕನ್ನಡ](../kn/README.md) · [한국어](../ko/README.md) · [کوردی](../ku/README.md) · [Кыргызча](../ky/README.md) · [ລາວ](../lo/README.md) · [Lietuvių](../lt/README.md) · [Latviešu](../lv/README.md) · [Македонски](../mk/README.md) · [മലയാളം](../ml/README.md) · [Монгол](../mn/README.md) · [मराठी](../mr/README.md) · [Bahasa Melayu](../ms/README.md) · [မြန်မာ](../my/README.md) · [Nederlands](../nl/README.md) · [Norsk](../no/README.md) · [ଓଡ଼ିଆ](../or/README.md) · [ਪੰਜਾਬੀ](../pa/README.md) · [Polski](../pl/README.md) · [Português](README.md) · [Română](../ro/README.md) · [Русский](../ru/README.md) · [සිංහල](../si/README.md) · [Slovenčina](../sk/README.md) · [Slovenščina](../sl/README.md) · [Shqip](../sq/README.md) · [Српски](../sr/README.md) · [Svenska](../sv/README.md) · [தமிழ்](../ta/README.md) · [తెలుగు](../te/README.md) · [Тоҷикӣ](../tg/README.md) · [ไทย](../th/README.md) · [Türkmen](../tk/README.md) · [Türkçe](../tr/README.md) · [Татарча](../tt/README.md) · [Українська](../uk/README.md) · [اردو](../ur/README.md) · [Oʻzbek](../uz/README.md) · [Tiếng Việt](../vi/README.md) · [粵語](../yue/README.md) · [中文](../zh/README.md)

</details>

---

O AvaType é um aplicativo gratuito e de código aberto de **digitação por
voz offline-first** para Linux, Windows, macOS, Android e iOS, baseado
nos modelos INT4 [TinyASR](https://github.com/dkaraush/tinyasr) do
Telegram. Escolha o seu idioma, baixe uma única vez o seu pacote de
modelos (**36.6–46.3 MB**, verificado com SHA-256) e dite em qualquer lugar —
sem internet, sem conta e sem rastreamento. Persa e inglês são
distribuídos num único pacote combinado e têm suporte completo, com
suporte total a RTL.

## ✨ Destaques

- **73 idiomas, 38 pacotes de modelos** — do persa e do árabe ao japonês,
  ao hindi, ao ucraniano e ao cantonês. Só o pacote que você escolher é
  baixado.
- **Verdadeiramente offline** — reconhecimento, detecção de atividade de
  voz, identificação de idioma e divisão em parágrafos funcionam todos no
  dispositivo, na CPU.
- **Rápido e pequeno** — cerca de 25× o tempo real medido numa CPU de
  portátil, 80–95 MB de RAM, CLI de 4 MB, binário de desktop de 21 MB.
- **Ditado em todo o sistema** — atalho global e inserção de texto no
  desktop, um teclado de voz real (IME) no Android e um fluxo conforme de
  aplicativo + extensão de teclado no iOS.
- **Texto ao vivo** — resultados parciais em streaming com pontuação,
  maiúsculas, marcas de tempo por palavra e detecção do fim do turno de
  fala.
- **Privado por arquitetura** — sem telemetria, sem análises, sem envio
  de áudio, sem gravações persistentes por padrão.

## 📊 Desempenho medido

Linux x86_64, fala sintética limpa (a precisão com microfone real ainda
está por medir — a fala sintética é mais fácil):

| Teste | Resultado |
|---|---|
| Persa, clipe de 8.2 s | perfeito palavra por palavra em 318 ms (RTF 0.039), ID de idioma p = 0.955 |
| Inglês, clipe de 6.8 s | perfeito palavra por palavra em 383 ms (RTF 0.056) |
| Carregamento do modelo | 0.3–0.9 s |
| RAM de pico (incl. VAD + LID) | 80–95 MB |
| Download do pacote persa + inglês | 36.6 MB no total |

Benchmarks do TinyASR a montante (não nossos): persa FLEURS WER 5.5,
inglês FLEURS WER 7.8. Detalhes:
[validação do TinyASR](tinyasr-validation.md).

## 🖥️ Plataformas e estado

Desenvolvimento inicial (0.2.0, não lançado). As evidências de teste são
rotuladas honestamente — compilado não é o mesmo que testado fisicamente.

| Componente | Estado |
|---|---|
| Validação do motor TinyASR (fa/en) | ✅ medido em Linux x86_64 |
| Núcleo Rust (gerenciador de modelos, áudio, texto, armazenamento) | ✅ testes unitários + de integração |
| CLI (`download-model`, `languages`, `transcribe`, `doctor`) | ✅ de ponta a ponta em Linux |
| Aplicativo desktop (Tauri 2, UI escura fa/en RTL, seletor de todos os idiomas) | ✅ compila em CI; testes reais de microfone/inserção pendentes |
| Aplicativo Android + teclado IME de voz | 🟡 código completo, portão de compilação CI |
| Aplicativo iOS + extensão de teclado | 🟡 código completo, build de simulador não assinada em CI |
| CI/CD (testes, bundles, APK/AAB, lançamentos com tag) | ✅ workflows ativos |

Nada está publicado no Google Play ou na App Store.

## 🏗️ Como funciona

```mermaid
flowchart LR
    Mic["🎤 Microfone<br/>16 kHz mono"] --> VAD["Silero VAD"]
    VAD --> LID["tinylid<br/>ID de idioma"]
    LID --> ASR["TinyASR INT4<br/>streaming + passagem final"]
    ASR --> Text["Pontuação · marcas de tempo<br/>dicionário · normalização"]
    Text --> Out["⌨️ Inserir em qualquer aplicativo"]
    Models["📦 Pacote de modelos 36.6–46.3 MB<br/>fixado + SHA-256"] -.-> ASR
```

- **Motor:** TinyASR (vendorizado, Apache-2.0). Exatamente um idioma
  por reconhecimento; "auto" executa primeiro a identificação do idioma.
- **Modelos:** baixados uma única vez do Hugging Face
  (`TelegramMessenger/TinyASR`), fixados a um commit em
  [`models/manifest.json`](../../models/manifest.json), retomáveis,
  verificados por checksum, instalados atomicamente. A instalação
  manual/offline a partir de arquivos locais é suportada.
- **Desktop:** atalho global (Alt+Space) onde a plataforma o permite,
  bandeja, inserção com alternativa pela área de transferência. No
  **Wayland** os atalhos globais são controlados pelo compositor — associe
  em vez disso um atalho do compositor a `avatype --toggle`.
- **Android:** aplicativo nativo mais um teclado de voz real que você
  seleciona nas configurações do sistema; o texto ditado é inserido em
  qualquer campo.
- **iOS:** as extensões de teclado não podem acessar o microfone
  (restrição da Apple, nunca contornada). Grave no aplicativo AvaType; a
  extensão de teclado insere o texto através do App Group compartilhado.

## 🚀 Compilar a partir do código-fonte

```sh
# Núcleo + CLI
cargo test --workspace --release
cargo run --release -p avatype-cli -- languages
cargo run --release -p avatype-cli -- download-model        # pacote fa+en
cargo run --release -p avatype-cli -- download-model de     # qualquer um dos 38 pacotes
cargo run --release -p avatype-cli -- transcribe sample.wav auto

# Desktop (é necessário WebKitGTK no Linux, veja as notas de plataforma)
cd apps/desktop && npm ci && npm run tauri dev
```

O Android precisa do NDK e do `cargo-ndk`; o iOS precisa do Xcode e do
XcodeGen. Veja [arquitetura](architecture.md) e
[notas de plataforma](platforms.md).

## 📚 Documentação

Documentação completa em **todos os 73 idiomas** — abra o seu idioma
acima, ou comece pelo inglês:

- [Pesquisa: projetos comparáveis](research.md)
- [Arquitetura](architecture.md)
- [Validação do TinyASR](tinyasr-validation.md)
- [Notas e limitações das plataformas](platforms.md)
- [Privacidade](privacy.md)
- [Resolução de problemas](troubleshooting.md)
- [Relatório de engenharia](engineering-report.md)

## 🔒 Privacidade

Sem conta, sem nuvem, sem chaves de API, sem telemetria ou análises, sem
envio de áudio, sem rede em segundo plano. A única atividade de rede é o
download único do modelo que você inicia. Veja [privacidade](privacy.md).

## 📄 Licença

Apache-2.0 (veja [LICENSE](../../LICENSE)). O código e os modelos
do TinyASR são Apache-2.0; o Silero VAD é MIT; os dados de treino
do TinyASR (YODAS v3) são CC BY 3.0. Atribuição completa em
[NOTICE](../../NOTICE).

## 🤝 Contribuir

Veja [CONTRIBUTING.md](../../CONTRIBUTING.md). Melhorias de tradução para
qualquer um dos 73 idiomas são muito bem-vindas; afirmações sobre
plataformas precisam de evidências de teste rotuladas (compilado /
unitário / integração / emulador / físico).

_Esta é uma tradução inicial/automática; melhorias são bem-vindas._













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
