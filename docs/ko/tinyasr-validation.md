# TinyASR 검증(2026-12-28, Linux x86_64 VM, 4 vCPU)

엔진: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`, 크레이트 `tinyasr` 0.1.0, API 버전 10, 의존성 없음, edition 2024. rustc 1.101.0으로 빌드: `cargo build --release --features c-api` 29.5 s, `libtinyasr.a` 29 MB. Rust 경로 의존성으로도 직접 사용했습니다.

## 소스에서 검증한 API

- 오디오: 16 kHz 모노 f32 [-1,1] (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)`는 .tzf를 디스크에서 스트리밍; `Models::load(Files{asr, vad})`는 바이트에서. 호스트가 `.tzf.gz`를 gunzip해야 합니다.
- 인식당 정확히 한 언어(`Session::new(&models, "fa", opts)`, `Transcription::new(&models, lang, beam)`); 모를 때는 tinylid(`lid::Model::detect(audio, &models.langs())`)로 선택합니다.
- `Session::push(&[f32]) -> Vec<Event>`(Commit/Replace/Partial/Eou), `finish()`. `Transcription`은 `Vec<Word>` 조각의 이터레이터입니다.
- `Word { text, start, end, join }` — 구두점 포함, 타임스탬프는 초 단위.
- `set_threads(n)`, `set_context_phrases(&[&str], score)`(사전 바이어스), 문단용 `set_para(tinypar)`, `Options { beam, low_cpu, .. }`.
- en-fa 스트리밍 청크 320 ms. `langs()` = ["en", "fa"].

## 측정(합성 깨끗한 음성: Piper fa_IR-ganji / en_US-lessac)

| | 페르시아어 8.19 s | 영어 6.80 s |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| 파일 패스, 4스레드 | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| 파일 패스, 1스레드 | 362 ms, RTF 0.044 | — |
| 스트리밍(버스트 푸시) | 3.18 s, RTF 0.39, 부분 결과 23개 | 2.04 s, RTF 0.30, 부분 결과 20개 |
| 모델 로드 | 0.33–0.87 s | |
| 로드 후 RSS | ~50 MB | |
| ASR+LID 중/후 RSS | 79–95 MB | |

두 샘플 모두 페르시아어 ZWNJ(می‌خواهم), 구두점, 대문자화를 포함해 단어 단위로 완벽했습니다. 주의: 합성 TTS 음성은 실제 마이크 음성보다 쉽습니다; 실제 fa/en 녹음과 실기기 Android/데스크톱 하드웨어에서의 정확도는 아직 측정해야 합니다.

VAD + LID + 런타임 버퍼를 포함하면 RSS는 업스트림의 ~46 MB 주장보다 높습니다; 데스크톱에서는 피크 ~100 MB를 예산으로 잡고 Android에서 다시 측정하세요.

## 모델 파일(Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| 파일 | 바이트 | SHA-256(gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

기본 fa+en 설치는 총 ~36.6 MB 다운로드입니다. HF 리비전과 이 체크섬을 `models/manifest.json`에 고정하고 매니페스트 업데이트마다 다시 검증하세요.


_이 번역은 초기 기계 번역입니다. 개선 기여를 환영합니다._
