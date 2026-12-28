# TinyASR検証（2026-12-28、Linux x86_64 VM、4 vCPU）

エンジン: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`、クレート`tinyasr` 0.1.0、APIバージョン10、依存ゼロ、edition 2024。rustc 1.101.0でビルド: `cargo build --release --features c-api`を29.5 s、`libtinyasr.a` 29 MB。Rustパス依存としても直接使用しました。

## ソースから検証したAPI

- 音声: 16 kHzのモノf32 [-1,1]（`SAMPLE_RATE`）。
- `Models::load_file(asr.tzf, silero_vad.onnx)`は.tzfをディスクからストリーミング; `Models::load(Files{asr, vad})`はバイト列から。ホストが`.tzf.gz`をgunzipする必要があります。
- 認識はちょうど1言語（`Session::new(&models, "fa", opts)`、`Transcription::new(&models, lang, beam)`）; 不明な場合はtinylid（`lid::Model::detect(audio, &models.langs())`）で選びます。
- `Session::push(&[f32]) -> Vec<Event>`（Commit/Replace/Partial/Eou）、`finish()`。`Transcription`は`Vec<Word>`ピースのイテレータです。
- `Word { text, start, end, join }` — 句読点を含み、タイムスタンプは秒。
- `set_threads(n)`、`set_context_phrases(&[&str], score)`（辞書バイアス）、段落用の`set_para(tinypar)`、`Options { beam, low_cpu, .. }`。
- en-faのストリーミングチャンクは320 ms。`langs()` = ["en", "fa"]。

## 測定（合成クリーン音声: Piper fa_IR-ganji / en_US-lessac）

| | ペルシア語 8.19 s | 英語 6.80 s |
|---|---|---|
| LID | fa、p=0.955、114 ms | en、p=0.952、105 ms |
| ファイルパス、4スレッド | 318 ms、RTF 0.039 | 383 ms、RTF 0.056 |
| ファイルパス、1スレッド | 362 ms、RTF 0.044 | — |
| ストリーミング（一括プッシュ） | 3.18 s、RTF 0.39、23部分結果 | 2.04 s、RTF 0.30、20部分結果 |
| モデル読み込み | 0.33–0.87 s | |
| 読み込み後RSS | 約50 MB | |
| ASR+LID中/後RSS | 79–95 MB | |

両サンプルとも単語単位で完全一致し、ペルシア語のZWNJ（می‌خواهم）、句読点、大文字化を含みます。注意: 合成TTS音声は実際のマイク音声より簡単です; 実際のfa/en録音と実機Android/デスクトップハードウェアでの精度はまだ測定が必要です。

VAD + LID + ランタイムバッファを含めるとRSSは上流の約46 MBという主張より高くなります; デスクトップではピーク約100 MBを予算とし、Androidで再測定してください。

## モデルファイル（Hugging Face TelegramMessenger/TinyASR、main、2026-12-28）

| ファイル | バイト | SHA-256（gz） |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

既定のfa+enインストールは合計約36.6 MBのダウンロードです。HFリビジョンとこれらのチェックサムを`models/manifest.json`に固定し、マニフェスト更新のたびに再検証してください。


_この翻訳は初期の機械翻訳です。改善への貢献を歓迎します。_
