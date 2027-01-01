<div align="center">

# 🎙️ AvaType

### 73개 언어를 지원하는 오프라인 음성 입력 — 무료, 오픈 소스, 프라이버시 우선

[![CI](https://github.com/4rsh14/avatype/actions/workflows/ci.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/ci.yml)
[![Desktop build](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml)
[![Mobile build](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml)
[![Security](https://github.com/4rsh14/avatype/actions/workflows/security.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/security.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](../../LICENSE)

**계정 없음 · 클라우드 없음 · API 키 없음 · 구독 없음 · 텔레메트리 없음**

당신의 목소리는 기기를 떠나지 않습니다.

</div>

<details>
<summary>🌍 이 페이지를 당신의 언어로 읽기 (73개 언어)</summary>

[Afrikaans](../af/README.md) · [አማርኛ](../am/README.md) · [العربية](../ar/README.md) · [অসমীয়া](../as/README.md) · [Azərbaycan](../az/README.md) · [Башҡорт](../ba/README.md) · [Беларуская](../be/README.md) · [Български](../bg/README.md) · [বাংলা](../bn/README.md) · [Bosanski](../bs/README.md) · [Čeština](../cs/README.md) · [Dansk](../da/README.md) · [Deutsch](../de/README.md) · [Ελληνικά](../el/README.md) · [English](../../README.md) · [Español](../es/README.md) · [Eesti](../et/README.md) · [فارسی](../fa/README.md) · [Suomi](../fi/README.md) · [Français](../fr/README.md) · [ગુજરાતી](../gu/README.md) · [עברית](../he/README.md) · [हिन्दी](../hi/README.md) · [Hrvatski](../hr/README.md) · [Magyar](../hu/README.md) · [Հայերեն](../hy/README.md) · [Bahasa Indonesia](../id/README.md) · [Íslenska](../is/README.md) · [Italiano](../it/README.md) · [日本語](../ja/README.md) · [ქართული](../ka/README.md) · [Қазақша](../kk/README.md) · [ខ្មែរ](../km/README.md) · [ಕನ್ನಡ](../kn/README.md) · [한국어](../ko/README.md) · [کوردی](../ku/README.md) · [Кыргызча](../ky/README.md) · [ລາວ](../lo/README.md) · [Lietuvių](../lt/README.md) · [Latviešu](../lv/README.md) · [Македонски](../mk/README.md) · [മലയാളം](../ml/README.md) · [Монгол](../mn/README.md) · [मराठी](../mr/README.md) · [Bahasa Melayu](../ms/README.md) · [မြန်မာ](../my/README.md) · [Nederlands](../nl/README.md) · [Norsk](../no/README.md) · [ଓଡ଼ିଆ](../or/README.md) · [ਪੰਜਾਬੀ](../pa/README.md) · [Polski](../pl/README.md) · [Português](../pt/README.md) · [Română](../ro/README.md) · [Русский](../ru/README.md) · [සිංහල](../si/README.md) · [Slovenčina](../sk/README.md) · [Slovenščina](../sl/README.md) · [Shqip](../sq/README.md) · [Српски](../sr/README.md) · [Svenska](../sv/README.md) · [தமிழ்](../ta/README.md) · [తెలుగు](../te/README.md) · [Тоҷикӣ](../tg/README.md) · [ไทย](../th/README.md) · [Türkmen](../tk/README.md) · [Türkçe](../tr/README.md) · [Татарча](../tt/README.md) · [Українська](../uk/README.md) · [اردو](../ur/README.md) · [Oʻzbek](../uz/README.md) · [Tiếng Việt](../vi/README.md) · [粵語](../yue/README.md) · [中文](../zh/README.md)

</details>

---

AvaType는 Linux, Windows, macOS, Android, iOS용 무료 오픈 소스 **오프라인 우선 음성 입력** 앱으로, Telegram의 [TinyASR](https://github.com/dkaraush/tinyasr) INT4 모델로 동작합니다. 언어를 고르고 모델 팩을 한 번만 다운로드하면(**36.6–46.3 MB**, SHA-256 검증 완료) 인터넷도, 계정도, 추적도 없이 어디서든 받아쓰기할 수 있습니다. 페르시아어와 영어는 하나의 결합 팩에 포함되어 완전한 RTL 지원과 함께 최우선으로 다뤄집니다.

## ✨ 주요 특징

- **73개 언어, 38개 모델 팩** — 페르시아어와 아랍어부터 일본어, 힌디어, 우크라이나어, 광둥어까지. 선택한 팩만 다운로드됩니다.
- **진정한 오프라인** — 인식, 음성 활동 감지, 언어 식별, 문단 나누기가 모두 CPU에서 기기 내 처리됩니다.
- **빠르고 작음** — 노트북 CPU에서 실시간의 약 25배로 측정, RAM 80–95 MB, CLI 4 MB, 데스크톱 바이너리 21 MB.
- **시스템 전체 받아쓰기** — 데스크톱에서는 전역 단축키와 텍스트 삽입, Android에서는 실제 음성 키보드(IME), iOS에서는 규정을 준수하는 앱 + 키보드 확장 흐름.
- **라이브 텍스트** — 구두점, 대문자화, 단어 타임스탬프, 발화 종료 감지를 갖춘 스트리밍 부분 결과.
- **설계부터 프라이빗** — 텔레메트리 없음, 분석 없음, 오디오 업로드 없음, 기본적으로 녹음을 저장하지 않음.

## 📊 측정 성능

Linux x86_64, 합성된 깨끗한 음성(실제 마이크 정확도는 아직 측정 필요 — 합성 음성이 더 쉽습니다):

| 테스트 | 결과 |
|---|---|
| 페르시아어, 8.2초 클립 | 318 ms에 단어 단위 완벽 일치(RTF 0.039), 언어 식별 p = 0.955 |
| 영어, 6.8초 클립 | 383 ms에 완벽 일치(RTF 0.056) |
| 모델 로드 | 0.3–0.9 s |
| 피크 RAM(VAD + LID 포함) | 80–95 MB |
| 페르시아어 + 영어 팩 다운로드 | 총 36.6 MB |

업스트림 TinyASR 벤치마크(우리의 측정이 아님): 페르시아어 FLEURS WER 5.5, 영어 FLEURS WER 7.8. 자세한 내용: [TinyASR 검증](tinyasr-validation.md).

## 🖥️ 플랫폼 및 상태

초기 개발 단계(0.2.0, 미출시). 테스트 증거는 정직하게 표시됩니다 — 컴파일됐다는 것과 실기기 테스트 완료는 다릅니다.

| 부분 | 상태 |
|---|---|
| TinyASR 엔진 검증(fa/en) | ✅ Linux x86_64에서 측정 완료 |
| Rust 코어(모델 관리자, 오디오, 텍스트, 스토리지) | ✅ 단위 + 통합 테스트 |
| CLI(`download-model`, `languages`, `transcribe`, `doctor`) | ✅ Linux에서 엔드투엔드 |
| 데스크톱 앱(Tauri 2, 다크 fa/en RTL UI, 전체 언어 선택기) | ✅ CI에서 빌드; 실제 마이크/삽입 테스트 대기 중 |
| Android 앱 + 음성 IME 키보드 | 🟡 코드 완성, CI가 컴파일 게이트 |
| iOS 앱 + 키보드 확장 | 🟡 코드 완성, CI에서 서명 없는 시뮬레이터 빌드 |
| CI/CD(테스트, 번들, APK/AAB, 태그 릴리스) | ✅ 워크플로 가동 중 |

Google Play나 App Store에는 아무것도 게시되지 않았습니다.

## 🏗️ 작동 방식

```mermaid
flowchart LR
    Mic["🎤 마이크<br/>16 kHz mono"] --> VAD["Silero VAD"]
    VAD --> LID["tinylid<br/>언어 식별"]
    LID --> ASR["TinyASR INT4<br/>스트리밍 + 최종 패스"]
    ASR --> Text["구두점 · 타임스탬프<br/>사전 · 정규화"]
    Text --> Out["⌨️ 모든 앱에 삽입"]
    Models["📦 모델 팩 36.6–46.3 MB<br/>고정 + SHA-256"] -.-> ASR
```

- **엔진:** TinyASR(벤더링됨, Apache-2.0). 인식은 한 번에 정확히 한 언어; "auto"는 먼저 언어 식별을 실행합니다.
- **모델:** Hugging Face(`TelegramMessenger/TinyASR`)에서 한 번만 다운로드하고 [`models/manifest.json`](../../models/manifest.json)에 커밋으로 고정, 재개 가능, 체크섬 검증, 원자적으로 설치. 로컬 파일에서의 수동/오프라인 설치도 지원합니다.
- **데스크톱:** 플랫폼이 허용하는 곳에서는 전역 단축키(Alt+Space), 트레이, 클립보드 폴백을 갖춘 삽입. **Wayland**에서는 전역 단축키를 컴포지터가 제어합니다 — 대신 컴포지터 단축키를 `avatype --toggle`에 바인딩하세요.
- **Android:** 네이티브 앱과 시스템 설정에서 선택할 수 있는 실제 음성 키보드. 받아쓴 텍스트는 모든 필드에 확정됩니다.
- **iOS:** 키보드 확장은 마이크에 접근할 수 없습니다(Apple 제한, 우회하지 않음). AvaType 앱에서 녹음하면 키보드 확장이 공유 App Group을 통해 텍스트를 삽입합니다.

## 🚀 소스에서 빌드

```sh
# 코어 + CLI
cargo test --workspace --release
cargo run --release -p avatype-cli -- languages
cargo run --release -p avatype-cli -- download-model        # fa+en 팩
cargo run --release -p avatype-cli -- download-model de     # 38개 팩 중 하나
cargo run --release -p avatype-cli -- transcribe sample.wav auto

# 데스크톱(Linux에서는 WebKitGTK 필요, 플랫폼 참고 참조)
cd apps/desktop && npm ci && npm run tauri dev
```

Android에는 NDK와 `cargo-ndk`가, iOS에는 Xcode와 XcodeGen이 필요합니다. [아키텍처](architecture.md)와 [플랫폼 참고](platforms.md)를 참조하세요.

## 📚 문서

**73개 언어 전체**의 완전한 문서 — 위에서 당신의 언어를 열거나 한국어로 시작하세요:

- [연구: 유사 프로젝트](research.md)
- [아키텍처](architecture.md)
- [TinyASR 검증](tinyasr-validation.md)
- [플랫폼 참고 및 제한](platforms.md)
- [프라이버시](privacy.md)
- [문제 해결](troubleshooting.md)
- [엔지니어링 보고서](engineering-report.md)

## 🔒 프라이버시

계정 없음, 클라우드 없음, API 키 없음, 텔레메트리나 분석 없음, 오디오 업로드 없음, 백그라운드 네트워킹 없음. 유일한 네트워크 활동은 당신이 시작하는 일회성 모델 다운로드입니다. [프라이버시](privacy.md)를 참조하세요.

## 📄 라이선스

Apache-2.0([LICENSE](../../LICENSE) 참조). TinyASR 코드와 모델은 Apache-2.0; Silero VAD는 MIT; TinyASR 학습 데이터(YODAS v3)는 CC BY 3.0. 전체 출처 표시는 [NOTICE](../../NOTICE)에 있습니다.

## 🤝 기여

[CONTRIBUTING.md](../../CONTRIBUTING.md)를 참조하세요. 73개 언어 중 어느 언어든 번역 개선을 환영합니다; 플랫폼 관련 주장은 표시된 테스트 증거(컴파일됨 / 단위 / 통합 / 에뮬레이터 / 실기기)가 필요합니다.

_이 번역은 초기 기계 번역입니다. 개선 기여를 환영합니다._

_이 번역은 초기 기계 번역입니다. 개선 기여를 환영합니다._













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
