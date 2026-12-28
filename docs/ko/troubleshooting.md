# 문제 해결

**모델 다운로드 실패**
연결을 확인하고 다시 시도하세요 — 다운로드는 중단된 곳에서 재개되고 체크섬 검증됩니다. 프록시 뒤에서는 `HTTPS_PROXY`를 설정하세요. 오프라인 대안: `huggingface.co/TelegramMessenger/TinyASR/tree/main/models`에서 `.gz` 파일을 다른 기기로 복사해 로컬 설치; `models/manifest.json`의 체크섬이 일치해야 합니다.

**`avatype doctor`가 MISSING이라고 함**
`avatype download-model`을 실행하세요. 출력되는 모델 디렉터리가 파일(`en-fa.tzf`, `silero_vad.onnx`, `tinylid.bin`, `tinypar.tpar`)이 있어야 할 곳입니다.

**Linux에서 단축키가 작동하지 않음**
아마 Wayland입니다. 컴포지터 단축키를 `avatype-desktop --toggle`에 바인딩하세요. X11에서는 다른 것이 Alt+Space를 소유하지 않는지 확인하세요.

**텍스트가 삽입되지 않음**
일부 앱/컴포지터는 합성 입력을 차단합니다. AvaType는 클립보드 + 붙여넣기로 폴백합니다; 그것도 차단되면 앱 창이나 기록에서 복사하세요. macOS에서는 Accessibility 권한을 부여하세요.

**자동 모드에서 언어가 틀림**
매우 짧은 클립은 식별하기 어렵습니다. 완전한 문장을 말하거나 فارسی / English를 명시적으로 선택하세요.

**Android 키보드가 나타나지 않음**
설정 → 언어 및 입력 → 화면 키보드에서 AvaType를 활성화한 뒤 지구본 키로 키보드를 전환하세요. 먼저 AvaType 앱을 한 번 열어 모델을 다운로드하세요.

**iOS 키보드가 녹음할 수 없음**
맞습니다 — Apple은 키보드 확장의 마이크 사용을 허용하지 않습니다. AvaType 앱에서 녹음한 뒤 키보드에서 삽입하세요. 전달이 작동하도록 "전체 접근 허용"을 활성화하세요.


_이 번역은 초기 기계 번역입니다. 개선 기여를 환영합니다._
