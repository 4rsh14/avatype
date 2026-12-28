# Validação do TinyASR (2026-12-28, VM Linux x86_64, 4 vCPU)

Motor: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`,
crate `tinyasr` 0.1.0, versão de API 10, zero dependências, edição 2024.
Compilado com rustc 1.101.0: `cargo build --release --features c-api` em 29.5 s,
`libtinyasr.a` 29 MB. Também usado diretamente como dependência path Rust.

## API tal como verificada a partir do código-fonte

- Áudio: mono f32 [-1,1] a 16 kHz (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` carrega o .tzf do disco em streaming;
  `Models::load(Files{asr, vad})` a partir de bytes. O anfitrião tem de descomprimir o `.tzf.gz` com gunzip.
- Exatamente um idioma por reconhecimento (`Session::new(&models, "fa", opts)`,
  `Transcription::new(&models, lang, beam)`); escolher com o tinylid
  (`lid::Model::detect(audio, &models.langs())`) quando é desconhecido.
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou),
  `finish()`. `Transcription` é um iterador de pedaços `Vec<Word>`.
- `Word { text, start, end, join }` — pontuação incluída, marcas de tempo em s.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (viés do dicionário),
  `set_para(tinypar)` para parágrafos, `Options { beam, low_cpu, .. }`.
- Bloco de streaming de 320 ms para en-fa. `langs()` = ["en", "fa"].

## Medido (fala sintética limpa: Piper fa_IR-ganji / en_US-lessac)

| | Persa 8.19 s | Inglês 6.80 s |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| Passagem de arquivo, 4 threads | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| Passagem de arquivo, 1 thread | 362 ms, RTF 0.044 | — |
| Streaming (push em rajada) | 3.18 s, RTF 0.39, 23 parciais | 2.04 s, RTF 0.30, 20 parciais |
| Carregamento do modelo | 0.33–0.87 s | |
| RSS após o carregamento | ~50 MB | |
| RSS durante/depois de ASR+LID | 79–95 MB | |

A transcrição foi perfeita palavra por palavra em ambas as amostras, incluindo o ZWNJ
persa (می‌خواهم), a pontuação e as maiúsculas. Ressalva: a fala TTS sintética é
mais fácil do que a fala de microfone real; a precisão em gravações fa/en reais e
em hardware Android/desktop físico ainda está por medir.

O RSS é mais alto do que a afirmação a montante de ~46 MB quando se incluem VAD + LID + buffers de
runtime; orçamentar ~100 MB de pico no desktop, medir novamente no Android.

## Arquivos de modelos (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| Arquivo | Bytes | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

Instalação padrão fa+en ≈ 36.6 MB de download no total. Fixar a revisão do HF e
estes checksums em `models/manifest.json`; reverificar a cada atualização do manifesto.

_Esta é uma tradução inicial/automática; melhorias são bem-vindas._
