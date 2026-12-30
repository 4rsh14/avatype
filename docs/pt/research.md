# Pesquisa: projetos existentes e TinyASR (2026-12-28)

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Estado: inspeção ao nível do código-fonte de READMEs públicos, licenças,
estrutura de repositórios e listas de workflows. Nenhum código de
terceiros foi executado ou copiado.

## Projetos de referência

| Projeto | Stack | Plataformas | ASR | Licença | O que prova / limites |
|---|---|---|---|---|---|
| Voquill | Monorepo Tauri + TypeScript, mobile + desktop + enterprise + CLI | macOS/Windows/Linux, mobile | Whisper local (GPU opcional) ou provedores em nuvem, limpeza com IA, sincronização de glossário | AGPL-3.0 | Existe uma superfície de produto completa, mas o âmbito (enterprise, sincronização, nuvem) é muito mais pesado do que uma ferramenta offline leve. |
| Handy | Tauri (Rust + React), empacotamento Nix | Desktop Windows/macOS/Linux | Whisper Small/Medium/Turbo/Large + Parakeet V3, Silero VAD | MIT | Referência de UX de desktop mais próxima: atalho manter/alternar, colar em qualquer campo, flags de CLI de controle remoto (`--toggle-transcription`, `--cancel`) — o padrão de contorno do Wayland. Sem mobile, os modelos têm centenas de MB. |
| OpenWhispr | Electron + React, mobile Expo | macOS/Windows/Linux, mobile | Whisper/Parakeet/CoreML local + BYOK em nuvem, reuniões, diarização, agentes | MIT | Conjunto de funcionalidades e matriz de lançamento mais amplos (dmg/exe/AppImage/deb/rpm), mas a pegada do Electron e o âmbito nuvem/agentes contradizem o objetivo de leveza. |
| JDrechsler/speech-to-text | Tauri (Svelte) | Desktop macOS/Windows/Linux | Whisper local (148 MB–1.6 GB) ou BYOK em nuvem, reescrita por LLM, perfis por aplicativo | MIT | Bons padrões: carregar o modelo no atalho/descarregar após inatividade, alternativa pela área de transferência quando a Acessibilidade é negada, tabela honesta "para onde vai a minha voz". Sem mobile. |
| TinyASR (dkaraush) | Biblioteca Rust sem dependências, API C, WASM | Mobile/desktop/browser (declarado) | Zipformer/Zapformer INT4, 38 pacotes / 75 idiomas, streaming + segunda passagem, pontuação, marcas de tempo, Silero VAD, LID tinylid, parágrafos tinypar | GPL-3.0-or-later (código **e** modelos) | O diferenciador: ~30–38 MiB por pacote, ~40–46 MB de RAM. Existe o pacote persa; também existe um pacote combinado `en-fa`. |

## Fatos sobre o TinyASR verificados em fontes oficiais

- Crate Rust `tinyasr` 0.1.0, edição 2024, `crate-type = ["rlib", "staticlib"]`,
  funcionalidades `std` (padrão) e `c-api`, **zero dependências**.
  Build nativa: `cargo build --release --features c-api` →
  `libtinyasr.a`, cabeçalhos `include/tinyasr.h`, `include/tinylid.h`.
- Kernels SIMD: ARM i8mm/dotprod/NEON, x86_64 AVX-512 VNNI/AVX-VNNI/AVX2/AVX,
  WASM SIMD128. Só CPU.
- Modelos no Hugging Face `TelegramMessenger/TinyASR`: `models/*.tzf.gz`
  (38 pacotes), `tinylid.bin.gz` (~4 MiB, 78 idiomas), `tinypar.tpar.gz`
  (~700 KB), `silero_vad.onnx.gz`. Os checkpoints float32 em
  `checkpoints/float32/` nunca devem ser baixados pelos utilizadores finais.
- Persa: FLEURS WER/CER 5.5/1.9, Common Voice 17 11.7/3.1 (benchmark a
  montante, pacote de 34.2 MiB). Inglês: 7.8/3.4 FLEURS, 13.5/6.6 CV17.
  Estes são números a montante, não as nossas medições.
- Existe um pacote `en-fa`, por isso a instalação padrão persa+inglês pode
  ser um único download de ~35 MiB em vez de dois pacotes.
- Licença: GPL-3.0-or-later para a biblioteca e os modelos; a montante
  pede-se explicitamente aos distribuidores que publiquem o código-fonte
  do aplicativo. O Silero VAD é MIT; os dados de treino YODAS v3 são
  CC BY 3.0 (atribuição obrigatória).

## O que este projeto faz de diferente

1. TinyASR antes do Whisper: um pacote de ~35 MiB cobre fa+en, contra
   downloads do Whisper de 148 MB–1.6 GB nas referências.
2. Sem nuvem, sem conta, sem chave de API, sem telemetria — de todo, não
   como um modo.
3. Persa/inglês de primeira classe: UI RTL, ditado misto fa/en, dicionário fa.
4. IME Android real (InputMethodService) e um desenho iOS conforme
   (as extensões de teclado não têm acesso ao microfone; a gravação
   acontece no aplicativo contentor, o texto é inserido pela extensão
   através do App Group).
5. GPL-3.0-or-later para todo o produto, em conformidade com as obrigações
   do TinyASR em vez de fingir uma licença permissiva.

## Questões abertas a validar compilando (não assumidas)

- Superfície exata da API Rust do `tinyasr` 0.1.0 (tipo de sessão em
  streaming, formato de áudio: taxa de amostragem/canais esperados, modelo
  de threading, cancelamento).
- Se o crate está publicado no crates.io ou tem de ser uma dependência git
  fixada; fixar por commit em qualquer dos casos.
- Carregamento do arquivo do modelo: carregamento em streaming `.tzf.gz`
  contra `.tzf` descomprimido.
- Comportamento em Linux ARM64, Windows ARM64, macOS Intel (alternativas SIMD).
- Limites de memória da extensão de teclado do iOS contra ~46 MB de RAM do
  modelo: o modelo provavelmente não pode viver na extensão; tem de viver
  no aplicativo contentor.

## Nome

O nome de trabalho original "VoxType" colide com pelo menos três projetos
públicos de digitação por voz (zkwi/VoxType, melody0709/VoxType,
prskid1000/voxtype). O projeto foi renomeado para **AvaType** (آواتایپ)
em 2026-12-28.

_Esta é uma tradução inicial/automática; melhorias são bem-vindas._
