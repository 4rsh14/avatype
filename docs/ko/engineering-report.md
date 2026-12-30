# 엔지니어링 보고서 — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

AvaType 0.2.0(미출시)의 정직한 상태. 증거 표시: 컴파일됨 / 단위 / 통합 / 에뮬레이터 / 실기기.

## 구현됨

- **연구**: Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text, TinyASR과 라이선스(`docs/en/research.md`). 이름이 VoxType(≥3개 프로젝트와 충돌)에서 AvaType로 변경됨.
- **Rust 코어**(`avatype-core`): 고정 모델 매니페스트, 재개 가능하고 SHA-256 검증된 원자적 모델 다운로드(+ 수동 오프라인 설치, 프록시/NO_PROXY 처리), 오디오 파이프라인 헬퍼, fa/en 텍스트 정규화, 인식 바이어스를 갖춘 사용자 사전, 로컬 설정/기록, `AsrEngine` 트레이트 + 스트리밍 세션과 언어 감지를 갖춘 TinyASR 구현.
- **CLI**(`avatype`): `download-model`, `transcribe`(fa/en/auto), `doctor`. 4.1 MB 바이너리.
- **데스크톱**(Tauri 2 + React/TS, fa RTL + en): 마이크 캡처(cpal), 라이브 부분 결과를 갖춘 스트리밍 받아쓰기, 자동 언어 식별, 클립보드 폴백 삽입, 트레이, Alt+Space 전역 단축키, Wayland용 `--toggle`/`--cancel` 단일 인스턴스 원격, 기록.
- **Android**(Kotlin): 모델 다운로드와 받아쓰기를 갖춘 앱, JNI FFI를 통해 모든 필드에 텍스트를 확정하는 실제 IME 음성 키보드.
- **iOS**(SwiftUI + UIKit 확장): 포함 앱이 녹음하고 전사; 키보드 확장이 App Group으로 삽입(확장은 마이크 접근 없음 — 문서화됨, 우회하지 않음).
- **FFI**(`avatype-ffi`): 코어 위 C ABI + JNI 바인딩.
- **CI/CD:** CI(Linux/Windows/macOS fmt/clippy/테스트, 프론트엔드 빌드, 매니페스트 검증), 데스크톱 번들(AppImage/DEB/RPM, MSI/NSIS, DMG), 모바일(cargo-ndk 경유 APK/AAB, iOS 시뮬레이터), SHA256SUMS를 갖춘 태그 릴리스, 코드 품질 및 보안 워크플로, dependabot, 이슈/PR 템플릿.
- **문서:** 이중 언어 README, 연구, 아키텍처, 검증, 플랫폼, 프라이버시, 문제 해결; CONTRIBUTING, SECURITY, CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## 실제로 테스트됨

| 테스트 | 증거 |
|---|---|
| TinyASR fa/en 전사, LID, 스트리밍, 타임스탬프 | 통합, Linux x86_64, 합성 Piper 음성, 단어 단위 완벽 |
| 실제 다운로드 대비 모델 매니페스트 체크섬 | 통합 |
| 다운로드 재개(Range), 짧은 읽기 재시도, 체크섬 거부, 원자적 설치 | 단위(로컬 HTTP 서버) |
| 오디오 모노/리샘플/링 버퍼/무음, 텍스트 사전/간격/RTL, 스토리지 왕복 | 단위(코어 테스트 8개) |
| TinyASR 업스트림 테스트 스위트 | 단위(32개 테스트) |
| CLI 엔드투엔드: 설치 → doctor → fa/en auto 전사 | 통합, Linux |
| 데스크톱 프론트엔드 빌드(tsc + vite) | 컴파일됨 |
| 데스크톱 Rust 셸 `cargo check` + 릴리스 바이너리(21 MB) | 컴파일됨, Linux |
| JNI 기능 갖춘 FFI 크레이트 | 컴파일됨, Linux |
| 워크플로 YAML 유효성 | 파싱됨 |

## 측정 성능(이 기기: Linux x86_64 VM, 4 vCPU)

- fa 8.19 s: 파일 패스 318 ms(RTF 0.039); CLI 엔드투엔드 프로세스 시작 + 모델 로드 포함 벽시계 0.78–1.17 s; 최대 RSS 96 MB.
- en 6.80 s: 파일 패스 383 ms(RTF 0.056); CLI 0.63–0.67 s; RSS ~91 MB.
- 스트리밍 버스트 RTF 0.30–0.39, 클립당 부분 결과 20–23개.
- LID ~105–114 ms, 두 언어 모두 p ≈ 0.95.
- 모델 팩 다운로드 36.6 MB; 설치됨 41 MB; 로드 0.3–0.9 s.
- `benchmarks/run.sh`로 반복하세요.

주의: 합성 깨끗한 TTS 음성. 실제 마이크 정확도, 소음 환경, 긴 녹음, 휴대전화 발열은 측정되지 않았습니다.

## 아직 검증되지 않음 / 미완성

- **GitHub 푸시:** 저장소 `4rsh14/avatype`가 존재하지만 Muse GitHub 커넥터는 현재 읽기 전용 접근입니다(쓰기 시 403); 아직 아무것도 푸시되지 않아 CI가 실행된 적이 없습니다. 첫 푸시가 Windows/macOS/Android/iOS의 실제 컴파일 게이트가 됩니다.
- **Android:** 로컬에서 컴파일되지 않음(개발 환경에 SDK/NDK 없음); Kotlin + Gradle + JNI는 문서화된 API를 기준으로 작성됐습니다. 에뮬레이터와 실기기(Galaxy A52s) 테스트 대기 중.
- **iOS:** 로컬에서 컴파일되지 않음(Xcode 없음); 서명 없는 시뮬레이터 빌드가 CI에 있습니다. 서명된 IPA에는 서명 시크릿이 필요합니다.
- **데스크톱 실제 사용:** 마이크 캡처, 전역 단축키, 텍스트 삽입은 Arch/Wayland, Windows, macOS에서 실기기 테스트가 필요합니다. 오버레이 창과 앱별 설정은 아직 구축되지 않음; 설정 UI는 최소(언어 + 기록)입니다.
- **실제 HTTPS 모델 다운로드**는 개발 샌드박스에서 실행되지 않았습니다(송신 프록시가 HTTP 클라이언트 거부); 같은 코드 경로는 로컬 서버 재개 테스트와 시드 파일 설치로 커버됩니다.
- **HF 리비전 고정:** 매니페스트는 체크섬과 `main` 리비전을 고정합니다; 첫 릴리스 전에 커밋 SHA로 고정하세요.
- 브랜딩은 생성된 플레이스홀더 아이콘; 아직 스크린샷 없음.
- 스토어 게시 없음(Play/App Store) — 설계상 명시적 승인과 자격 증명이 필요합니다.

## 라이선스 의무

- 전체 제품 GPL-3.0-or-later(TinyASR 코드 + 모델이 요구).
- 벤더링된 TinyASR 소스는 패키징 필드 외 수정 없음; `crates/tinyasr/VENDORED.md`에 고정 커밋이 기록됩니다. crates.io `tinyasr` 0.1.0은 API v9이므로 API v10을 벤더링합니다.
- NOTICE에 Silero VAD(MIT)와 YODAS v3(CC BY 3.0) 출처 표시가 있습니다. 의존성 라이선스는 보안 워크플로에서 검사됩니다; `cargo license` 출력은 릴리스마다 검토해야 합니다.


_이 번역은 초기 기계 번역입니다. 개선 기여를 환영합니다._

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
