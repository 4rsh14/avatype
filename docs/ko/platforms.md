# 플랫폼 참고 및 제한

테스트 증거는 표시됩니다: 컴파일됨 / 단위 / 통합 / 에뮬레이터 / 실기기. 플랫폼은 주장하는 수준의 증거가 있을 때만 "지원"됩니다.

## Linux(x86_64 테스트됨; ARM64는 CI 경유)

- 데스크톱 앱: Tauri 2 + WebKitGTK. 빌드 의존성(Debian/Ubuntu): `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev`. Arch: `webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg alsa-lib xdotool`.
- X11: 전역 단축키(Alt+Space)와 합성 타이핑이 동작합니다.
- Wayland(Hyprland/KDE/GNOME): 컴포지터가 전역 단축키와 합성 입력을 제어합니다. 컴포지터 단축키를 `avatype-desktop --toggle`에 바인딩하세요(단일 인스턴스가 실행 중인 앱으로 전달합니다). 텍스트 삽입은 클립보드 + 붙여넣기로 폴백할 수 있으며 일부 컴포지터는 그마저 제한합니다 — 전사는 수동 복사를 위해 앱과 기록에 계속 표시됩니다. 이는 플랫폼 제한으로 우회하지 않고 문서화합니다.
- 모델: `~/.local/share/avatype/models/`.

## Windows(x86_64는 CI 경유; ARM64 계획 중)

- 전역 단축키, 트레이, 클립보드 폴백을 갖춘 합성 타이핑.
- 모델: `%LOCALAPPDATA%\AvaType\models\`.
- CI에서 MSI + NSIS 번들; 서명이 구성될 때까지 서명 없음.

## macOS(Apple Silicon + Intel, CI 경유)

- 전역 단축키, 메뉴 막대 트레이. 합성 타이핑에는 Accessibility 권한이 필요합니다; 없으면 클립보드 폴백을 사용합니다.
- 마이크 권한은 첫 받아쓰기 시 요청됩니다.
- 모델: `~/Library/Application Support/AvaType/models/`.
- CI에서 DMG; 공증은 서명 시크릿이 구성될 때만.

## Android(ARM64 기본; armv7 + x86_64 포함)

- 네이티브 Kotlin 앱 + 실제 IME(`InputMethodService`), 설정 → 언어 및 입력 → 화면 키보드에서 선택 가능.
- 마이크 권한 필요; 모델은 앱 전용 스토리지에 저장됩니다.
- CI에서 디버그 APK, 릴리스 APK, AAB. 릴리스 서명은 키스토어 시크릿이 있을 때만; 명시적 승인 없이 Play Store에 게시하지 않습니다.

## iOS / iPadOS(ARM64)

- 키보드 확장은 **마이크 접근이 없습니다**(Apple 규칙). AvaType는 이를 우회하지 않습니다: 포함 앱에서 녹음하고 기기에서 전사하면 키보드 확장이 공유 App Group에서 텍스트를 삽입합니다. 복사/공유 폴백 포함.
- 키보드에는 App Group 전달을 위해 "전체 접근 허용"이 필요합니다.
- CI에서 서명 없는 시뮬레이터 빌드; 서명된 IPA는 서명 시크릿이 있을 때만. 명시적 승인 없이 App Store에 게시하지 않습니다.


_이 번역은 초기 기계 번역입니다. 개선 기여를 환영합니다._
