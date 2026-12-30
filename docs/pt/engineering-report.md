# Relatório de engenharia — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Estado honesto do AvaType 0.2.0 (não lançado). Rótulos de evidência:
compilado / unitário / integração / emulador / físico.

## Implementado

- **Pesquisa** sobre Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text
  e TinyASR com licenças (`docs/en/research.md`). Nome alterado de
  VoxType (colidia com ≥3 projetos) para AvaType.
- **Núcleo Rust** (`avatype-core`): manifesto de modelos fixado, downloads de modelos
  atómicos, retomáveis e verificados por SHA-256 (+ instalação offline manual,
  tratamento de proxy/NO_PROXY), auxiliares do pipeline de áudio, normalização de texto
  fa/en, dicionário personalizado com viés de reconhecimento, configurações/histórico locais,
  trait `AsrEngine` + implementação TinyASR com
  sessões em streaming e detecção de idioma.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto),
  `doctor`. Binário de 4.1 MB.
- **Desktop** (Tauri 2 + React/TS, fa RTL + en): captura de microfone (cpal),
  ditado em streaming com parciais ao vivo, ID de idioma automático, inserção
  com alternativa pela área de transferência, bandeja, atalho global Alt+Space,
  controlo remoto de instância única `--toggle`/`--cancel` para Wayland, histórico.
- **Android** (Kotlin): aplicativo com download de modelo e ditado, teclado
  de voz IME real que insere texto em qualquer campo, através de FFI JNI.
- **iOS** (SwiftUI + extensão UIKit): o aplicativo contentor grava e
  transcreve; a extensão de teclado insere através do App Group (as extensões
  não têm acesso ao microfone — documentado, não contornado).
- **FFI** (`avatype-ffi`): ABI C + ligações JNI sobre o núcleo.
- **CI/CD:** CI (fmt/clippy/testes em Linux/Windows/macOS, build do
  frontend, validação do manifesto), bundles de desktop (AppImage/DEB/RPM,
  MSI/NSIS, DMG), mobile (APK/AAB via cargo-ndk, simulador iOS),
  lançamentos com tag e SHA256SUMS, workflows de qualidade de código e segurança,
  dependabot, modelos de issue/PR.
- **Documentação:** README bilingue, pesquisa, arquitetura, validação,
  plataformas, privacidade, resolução de problemas; CONTRIBUTING, SECURITY,
  CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## Realmente testado

| Teste | Evidência |
|---|---|
| Transcrição TinyASR fa/en, LID, streaming, marcas de tempo | integração, Linux x86_64, fala sintética Piper, perfeita palavra por palavra |
| Checksums do manifesto de modelos contra downloads reais | integração |
| Retoma de download (Range), repetição em leitura curta, rejeição de checksum, instalação atómica | unitário (servidor HTTP local) |
| Áudio mono/reamostragem/buffer circular/silêncio, dicionário/espaçamento/RTL de texto, ida e volta de armazenamento | unitário (8 testes do núcleo) |
| Suite de testes a montante do TinyASR | unitário (32 testes) |
| CLI de ponta a ponta: instalar → doctor → transcrever fa/en auto | integração, Linux |
| Build do frontend de desktop (tsc + vite) | compilado |
| Shell Rust de desktop `cargo check` + binário de lançamento (21 MB) | compilado, Linux |
| Crate FFI com funcionalidade JNI | compilado, Linux |
| Validade YAML dos workflows | analisado |

## Desempenho medido (esta máquina: VM Linux x86_64, 4 vCPU)

- fa 8.19 s: passagem de arquivo 318 ms (RTF 0.039); CLI de ponta a ponta 0.78–1.17 s
  de tempo total incluindo arranque do processo + carregamento do modelo; RSS máx. 96 MB.
- en 6.80 s: passagem de arquivo 383 ms (RTF 0.056); CLI 0.63–0.67 s; RSS ~91 MB.
- RTF de streaming em rajada 0.30–0.39 com 20–23 parciais por clipe.
- LID ~105–114 ms, p ≈ 0.95 ambos os idiomas.
- Download do pacote de modelos 36.6 MB; instalado 41 MB; carregamento 0.3–0.9 s.
- Repetir com `benchmarks/run.sh`.

Ressalva: fala TTS sintética limpa. Precisão com microfone real, ambientes
ruidosos, gravações longas e térmica do telemóvel não estão medidos.

## Ainda não verificado / incompleto

- **Push para o GitHub:** o repositório `4rsh14/avatype` existe mas o conector
  GitHub do Muse tem atualmente acesso só de leitura (403 na escrita);
  ainda nada foi enviado, por isso o CI nunca correu. O primeiro push será o
  verdadeiro portão de compilação para Windows/macOS/Android/iOS.
- **Android:** não compilado localmente (sem SDK/NDK no ambiente de desenvolvimento);
  Kotlin + Gradle + JNI estão escritos segundo APIs documentadas. Testes em emulador
  e físico (Galaxy A52s) pendentes.
- **iOS:** não compilado localmente (sem Xcode); a build de simulador não assinada
  está em CI. O IPA assinado requer segredos de assinatura.
- **Uso real de desktop:** captura de microfone, atalho global e inserção de
  texto precisam de testes físicos em Arch/Wayland, Windows e macOS.
  A janela de sobreposição e as configurações por aplicativo ainda não estão construídas; a UI de configurações
  é mínima (idioma + histórico).
- **Download do modelo por HTTPS real** não foi exercitado a partir da
  sandbox de desenvolvimento (o proxy de saída rejeita o cliente HTTP); o mesmo caminho de código
  é coberto por testes de retoma com servidor local e instalações com arquivos pré-carregados.
- **Fixação da revisão do HF:** o manifesto fixa checksums e a revisão `main`;
  fixar a um SHA de commit antes do primeiro lançamento.
- A marca é um ícone provisório gerado; ainda sem capturas de ecrã.
- Sem publicação em lojas (Play/App Store) — por concepção, precisa de autorização
  explícita e credenciais.

## Obrigações de licenciamento

- Produto inteiro GPL-3.0-or-later (o código + modelos do TinyASR exigem-no).
- O código-fonte vendorizado do TinyASR está sem modificações exceto campos de empacotamento;
  `crates/tinyasr/VENDORED.md` regista o commit fixado. No crates.io
  o `tinyasr` 0.1.0 é API v9, daí a vendorização da API v10.
- O NOTICE contém a atribuição do Silero VAD (MIT) e do YODAS v3 (CC BY 3.0).
  As licenças das dependências são verificadas no workflow de segurança;
  a saída de `cargo license` deve ser revista a cada lançamento.

_Esta é uma tradução inicial/automática; melhorias são bem-vindas._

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
