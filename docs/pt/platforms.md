# Notas e limitações das plataformas

As evidências de teste são rotuladas: compilado / unitário / integração / emulador /
físico. Uma plataforma só é "suportada" com evidências ao nível
declarado.

## Linux (x86_64 testado; ARM64 via CI)

- Aplicativo desktop: Tauri 2 + WebKitGTK. Dependências de build (Debian/Ubuntu):
  `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev
  libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev`.
  Arch: `webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg alsa-lib xdotool`.
- X11: o atalho global (Alt+Space) e a digitação sintética funcionam.
- Wayland (Hyprland/KDE/GNOME): os compositores controlam os atalhos globais
  e a entrada sintética. Associe um atalho do compositor a
  `avatype-desktop --toggle` (a instância única encaminha-o para o aplicativo
  em execução). A inserção de texto pode recorrer à área de transferência + colar;
  alguns compositores restringem até isso — a transcrição permanece visível
  no aplicativo e no histórico para cópia manual. Isto é um limite da plataforma,
  documentado em vez de contornado.
- Modelos: `~/.local/share/avatype/models/`.

## Windows (x86_64 via CI; ARM64 planeado)

- Atalho global, bandeja, digitação sintética com alternativa pela área de transferência.
- Modelos: `%LOCALAPPDATA%\AvaType\models\`.
- Bundles MSI + NSIS do CI; não assinados até a assinatura ser configurada.

## macOS (Apple Silicon + Intel via CI)

- Atalho global, bandeja na barra de menus. A digitação sintética requer
  permissão de Acessibilidade; sem ela, usa-se a alternativa pela área de transferência.
- A permissão de microfone é pedida no primeiro ditado.
- Modelos: `~/Library/Application Support/AvaType/models/`.
- DMG do CI; notarização apenas com segredos de assinatura configurados.

## Android (ARM64 principal; armv7 + x86_64 incluídos)

- Aplicativo Kotlin nativo + IME real (`InputMethodService`) selecionável em
  Configurações → Idiomas e entrada → Teclado no ecrã.
- Permissão de microfone necessária; modelo guardado no armazenamento privado do aplicativo.
- APK de depuração, APK de lançamento e AAB do CI. Assinatura de lançamento apenas com
  segredos de keystore; nenhuma publicação na Play Store sem autorização
  explícita.

## iOS / iPadOS (ARM64)

- As extensões de teclado **não têm acesso ao microfone** (regra da Apple).
  O AvaType não contorna isto: grave no aplicativo contentor,
  transcreva no dispositivo, e a extensão de teclado insere o texto
  a partir do App Group partilhado. Alternativa copiar/partilhar incluída.
- O teclado precisa de "Permitir acesso total" para a passagem pelo App Group.
- Builds de simulador não assinadas em CI; IPA assinado apenas com segredos de
  assinatura. Nenhuma publicação na App Store sem autorização explícita.

_Esta é uma tradução inicial/automática; melhorias são bem-vindas._
