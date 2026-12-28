# Arquitetura (registo de decisão, 2026-12-28)

## Decisão

- **Núcleo Rust partilhado** (`crates/`): abstração ASR sobre o TinyASR,
  gerenciador de modelos, pipeline de áudio (reamostragem/mono/buffer
  circular), VAD/fim de enunciado, pós-processamento de texto (dicionário,
  espaçamento de pontuação fa/en), armazenamento (configurações/histórico,
  só local), traits de plataforma.
- **Shell desktop + mobile: Tauri 2** com uma única UI React + TypeScript
  (fa/en, RTL). O Tauri oferece instaladores pequenos (WebView do sistema),
  bandeja, atalho global, arranque automático e plugins de área de
  transferência no desktop, e alvos Android/iOS a partir da mesma base de
  código.
- **Pontes nativas onde o Tauri não chega**:
  - Android: teclado Kotlin `InputMethodService` + serviço em primeiro
    plano, chamando o núcleo Rust através de ligações ao estilo JNI/UniFFI.
  - iOS: o aplicativo contentor Swift grava (microfone), a extensão de
    teclado apenas insere texto partilhado através de um App Group.
    Nenhuma tentativa de contornar a falta documentada de acesso ao
    microfone nas extensões de teclado.
  - Linux Wayland: os atalhos globais não podem ser registados pelos
    aplicativos; o aplicativo expõe controlo remoto por CLI (`--toggle`,
    `--cancel`, ao estilo Handy) para os utilizadores lhe associarem um
    atalho do compositor (Hyprland/KDE/GNOME). O X11 usa o plugin
    global-shortcut. Inserção de texto: área de transferência + colar
    sintético onde permitido, alternativa só com área de transferência,
    sempre documentado por sessão.
- **Gerenciador de modelos**: manifesto versionado (`models/manifest.json`)
  com revisão do Hugging Face fixada, tamanho e SHA-256 por pacote,
  download retomável, instalação atómica (baixar → verificar → renomear),
  cancelamento, instalação manual/offline. Pacote padrão: `en-fa`. Apenas
  pacotes de runtime `.tzf.gz`, nunca checkpoints float32.
- **Licença**: GPL-3.0-or-later para todo o produto (código+modelos do
  TinyASR). O NOTICE contém a atribuição do TinyASR, do Silero VAD (MIT) e
  do YODAS v3 (CC BY 3.0).

## Por que não as alternativas

- Electron (OpenWhispr): a pegada contradiz o objetivo de leveza.
- Aplicativos nativos separados por plataforma: cinco bases de código, sem
  núcleo partilhado.
- Whisper.cpp: tamanhos de modelo (≥148 MB) e uma história do persa mais
  fraca do que um pacote fa dedicado de 34 MiB; mantido como possibilidade
  atrás da abstração ASR.

## Regras de honestidade sobre plataformas

- "Suportado" significa: ponto de entrada real + integração testada,
  rotulado como compilado / testado unitariamente / testado em integração /
  emulador / dispositivo físico.
- IPA iOS apenas com credenciais de assinatura; caso contrário, arquivo de
  simulador/não assinado, rotulado como tal.
- Os limites de inserção e atalho no Wayland são documentados, não
  escondidos.

## Ordem de compilação

1. Validar o TinyASR: compilar em Linux x86_64, transcrever amostras
   fa+en, medir RAM/latência/RTF.
2. Núcleo Rust + gerenciador de modelos + prova de ditado por CLI.
3. Desktop Tauri (Linux primeiro: o Arch é o sistema do mantenedor).
4. Aplicativo Android + IME.
5. Aplicativo iOS + extensão de teclado.
6. Matriz CI, empacotamento, automação de lançamentos, documentação fa/en
   ao longo de todo o caminho.

_Esta é uma tradução inicial/automática; melhorias são bem-vindas._
