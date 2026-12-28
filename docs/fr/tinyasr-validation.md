# Validation TinyASR (2026-12-28, VM Linux x86_64, 4 vCPU)

Moteur : dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`, crate `tinyasr` 0.1.0, version d'API 10, zéro dépendance, édition 2024. Construit avec rustc 1.101.0 : `cargo build --release --features c-api` en 29,5 s, `libtinyasr.a` 29 Mo. Aussi utilisé directement comme dépendance de chemin Rust.

## API telle que vérifiée depuis les sources

- Audio : mono f32 [-1,1] à 16 kHz (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` lit le .tzf en streaming depuis le disque ; `Models::load(Files{asr, vad})` depuis des octets. L'hôte doit décompresser (gunzip) le `.tzf.gz`.
- Exactement une langue par reconnaissance (`Session::new(&models, "fa", opts)`, `Transcription::new(&models, lang, beam)`) ; choisir avec tinylid (`lid::Model::detect(audio, &models.langs())`) quand elle est inconnue.
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou), `finish()`. `Transcription` est un itérateur de morceaux `Vec<Word>`.
- `Word { text, start, end, join }` — ponctuation incluse, horodatages en s.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (biais de dictionnaire), `set_para(tinypar)` pour les paragraphes, `Options { beam, low_cpu, .. }`.
- Chunk de streaming de 320 ms pour en-fa. `langs()` = ["en", "fa"].

## Mesuré (parole synthétique propre : Piper fa_IR-ganji / en_US-lessac)

| | Persan 8,19 s | Anglais 6,80 s |
|---|---|---|
| LID | fa, p=0,955, 114 ms | en, p=0,952, 105 ms |
| Passage fichier, 4 threads | 318 ms, RTF 0,039 | 383 ms, RTF 0,056 |
| Passage fichier, 1 thread | 362 ms, RTF 0,044 | — |
| Streaming (envoi en rafale) | 3,18 s, RTF 0,39, 23 partiels | 2,04 s, RTF 0,30, 20 partiels |
| Chargement du modèle | 0,33–0,87 s | |
| RSS après chargement | ~50 Mo | |
| RSS pendant/après ASR+LID | 79–95 Mo | |

La transcription était au mot près sur les deux échantillons, y compris le ZWNJ persan (می‌خواهم), la ponctuation et les majuscules. Réserve : la parole TTS synthétique est plus facile que la parole réelle au microphone ; la précision sur de vrais enregistrements fa/en et sur du matériel Android/bureau physique reste à mesurer.

Le RSS est supérieur à l'affirmation en amont de ~46 Mo une fois VAD + LID + tampons d'exécution inclus ; prévoyez ~100 Mo de pointe sur le bureau, mesurez à nouveau sur Android.

## Fichiers de modèle (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| Fichier | Octets | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30 111 631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1 936 861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3 877 996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714 826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

Installation par défaut fa+en ≈ 36,6 Mo de téléchargement au total. Épinglez la révision HF et ces sommes de contrôle dans `models/manifest.json` ; revérifiez à chaque mise à jour du manifeste.

_Cette traduction est une traduction initiale/automatique ; les améliorations sont les bienvenues._
