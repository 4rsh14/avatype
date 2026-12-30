# 연구: 기존 프로젝트와 TinyASR (2026-12-28)

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

상태: 공개 README, 라이선스, 저장소 구조, 워크플로 목록의 소스 수준 검사. 타사 코드는 실행하거나 복사하지 않았습니다.

## 참고 프로젝트

| 프로젝트 | 스택 | 플랫폼 | ASR | 라이선스 | 증명하는 것 / 한계 |
|---|---|---|---|---|---|
| Voquill | Tauri + TypeScript 모노레포, 모바일 + 데스크톱 + 엔터프라이즈 + CLI | macOS/Windows/Linux, 모바일 | 로컬 Whisper(선택적 GPU) 또는 클라우드 제공자, AI 정리, 용어집 동기화 | AGPL-3.0 | 완전한 제품 표면이 존재하지만 범위(엔터프라이즈, 동기화, 클라우드)가 가벼운 오프라인 도구보다 훨씬 무겁습니다. |
| Handy | Tauri(Rust + React), Nix 패키징 | Windows/macOS/Linux 데스크톱 | Whisper Small/Medium/Turbo/Large + Parakeet V3, Silero VAD | MIT | 가장 가까운 데스크톱 UX 참고: 홀드/토글 단축키, 모든 필드에 붙여넣기, CLI 원격 제어 플래그(`--toggle-transcription`, `--cancel`) — Wayland 우회 패턴. 모바일 없음, 모델은 수백 MB. |
| OpenWhispr | Electron + React, Expo 모바일 | macOS/Windows/Linux, 모바일 | 로컬 Whisper/Parakeet/CoreML + 클라우드 BYOK, 회의, 화자 분리, 에이전트 | MIT | 가장 넓은 기능 세트와 릴리스 매트릭스(dmg/exe/AppImage/deb/rpm)이지만 Electron 풋프린트와 클라우드/에이전트 범위는 가벼움이라는 목표와 모순됩니다. |
| JDrechsler/speech-to-text | Tauri(Svelte) | macOS/Windows/Linux 데스크톱 | 로컬 Whisper(148 MB–1.6 GB) 또는 클라우드 BYOK, LLM 재작성, 앱별 프로필 | MIT | 좋은 패턴: 단축키 시 모델 로드/유휴 후 언로드, Accessibility가 거부될 때 클립보드 폴백, 정직한 "당신의 목소리는 어디로 가는가" 표. 모바일 없음. |
| TinyASR(dkaraush) | 의존성 없는 Rust 라이브러리, C API, WASM | 모바일/데스크톱/브라우저(주장) | INT4 Zipformer/Zapformer, 38개 팩 / 75개 언어, 스트리밍 + 2차 패스, 구두점, 타임스탬프, Silero VAD, tinylid LID, tinypar 문단 | GPL-3.0-or-later(코드 **및** 모델) | 차별화 요소: 팩당 ~30–38 MiB, RAM ~40–46 MB. 페르시아어 팩이 존재하고 `en-fa` 결합 팩도 있습니다. |

## 공식 소스에서 검증한 TinyASR 사실

- Rust 크레이트 `tinyasr` 0.1.0, edition 2024, `crate-type = ["rlib", "staticlib"]`, features는 `std`(기본)와 `c-api`, **의존성 없음**. 네이티브 빌드: `cargo build --release --features c-api` → `libtinyasr.a`, 헤더 `include/tinyasr.h`, `include/tinylid.h`.
- SIMD 커널: ARM i8mm/dotprod/NEON, x86_64 AVX-512 VNNI/AVX-VNNI/AVX2/AVX, WASM SIMD128. CPU 전용.
- Hugging Face `TelegramMessenger/TinyASR`의 모델: `models/*.tzf.gz`(38개 팩), `tinylid.bin.gz`(~4 MiB, 78개 언어), `tinypar.tpar.gz`(~700 KB), `silero_vad.onnx.gz`. `checkpoints/float32/` 아래 float32 체크포인트는 최종 사용자가 절대 다운로드해서는 안 됩니다.
- 페르시아어: FLEURS WER/CER 5.5/1.9, Common Voice 17 11.7/3.1(업스트림 벤치마크, 팩 34.2 MiB). 영어: 7.8/3.4 FLEURS, 13.5/6.6 CV17. 이는 업스트림 수치이며 우리의 측정이 아닙니다.
- `en-fa` 팩이 존재하므로 기본 페르시아어+영어 설치는 두 팩이 아닌 ~35 MiB 단일 다운로드가 될 수 있습니다.
- 라이선스: 라이브러리와 모델은 GPL-3.0-or-later; 업스트림은 배포자에게 앱 소스 공개를 명시적으로 요청합니다. Silero VAD는 MIT; 학습 데이터 YODAS v3는 CC BY 3.0(출처 표시 필요).

## 이 프로젝트의 차이점

1. Whisper 대신 TinyASR 우선: ~35 MiB 팩 하나로 fa+en을 커버하며, 참고 프로젝트의 148 MB–1.6 GB Whisper 다운로드와 대조됩니다.
2. 클라우드 없음, 계정 없음, API 키 없음, 텔레메트리 없음 — 모드가 아니라 전혀 없습니다.
3. 페르시아어/영어 최우선: RTL UI, fa/en 혼합 받아쓰기, fa 사전.
4. 실제 Android IME(InputMethodService)와 규정을 준수하는 iOS 설계(키보드 확장은 마이크 접근이 없어 녹음은 포함 앱에서, 텍스트 삽입은 확장이 App Group을 통해).
5. 전체 제품이 GPL-3.0-or-later로, 허용적 라이선스를 가장하지 않고 TinyASR 의무에 맞춥니다.

## 빌드하여 검증할 열린 질문(가정하지 않음)

- `tinyasr` 0.1.0의 정확한 Rust API 표면(스트리밍 세션 타입, 오디오 형식: 예상 샘플레이트/채널, 스레딩 모델, 취소).
- 크레이트가 crates.io에 게시됐는지 고정된 git 의존성이 필요한지; 어느 쪽이든 커밋으로 고정합니다.
- 모델 파일 로딩: `.tzf.gz` 스트리밍 로드 vs 압축 해제된 `.tzf`.
- Linux ARM64, Windows ARM64, macOS Intel에서의 동작(SIMD 폴백).
- iOS 키보드 확장 메모리 제한 vs ~46 MB 모델 RAM: 모델은 확장 안에 있을 수 없고 포함 앱에 있어야 합니다.

## 이름

원래 작업 이름 "VoxType"는 최소 세 개의 공개 음성 입력 프로젝트(zkwi/VoxType, melody0709/VoxType, prskid1000/voxtype)와 충돌합니다. 프로젝트는 2026-12-28에 **AvaType**(آواتایپ)로 이름이 바뀌었습니다.


_이 번역은 초기 기계 번역입니다. 개선 기여를 환영합니다._
