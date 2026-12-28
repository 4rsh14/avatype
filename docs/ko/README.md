# AvaType — 한국어

AvaType는 Linux, Windows, macOS, Android, iOS를 위한 무료 오픈 소스 **오프라인 음성 입력**입니다. Telegram의 TinyASR INT4 모델을 사용합니다. 약 36MB를 한 번 다운로드하면 이후에는 인터넷 없이 동작합니다. 계정 없음, 클라우드 없음, 추적 없음 — 목소리가 기기를 떠나지 않습니다.

## 상태

초기 개발 단계(0.1.0, 아직 출시되지 않음). 전체 상태는 영어 README를 참고하세요.

## 소스에서 빌드

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## 라이선스

AvaType는 TinyASR 및 그 모델과 동일한 GNU General Public License v3.0 이상(GPL-3.0-or-later)으로 배포됩니다.

## 링크

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_이 번역은 기계 번역된 초기 버전입니다. 개선 기여를 환영합니다._
