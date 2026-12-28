# Επικύρωση TinyASR (2026-12-28, VM Linux x86_64, 4 vCPU)

Μηχανή: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`, crate `tinyasr` 0.1.0, έκδοση API 10, μηδενικές εξαρτήσεις, έκδοση 2024. Κατασκευάστηκε με rustc 1.101.0: `cargo build --release --features c-api` σε 29.5 s, `libtinyasr.a` 29 MB. Χρησιμοποιήθηκε επίσης απευθείας ως εξάρτηση διαδρομής Rust.

## API όπως επαληθεύτηκε από τον πηγαίο κώδικα

- Ήχος: mono f32 [-1,1] στα 16 kHz (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` μεταδίδει το .tzf από τον δίσκο· `Models::load(Files{asr, vad})` από bytes. Ο κεντρικός υπολογιστής πρέπει να αποσυμπιέσει το `.tzf.gz`.
- Ακριβώς μία γλώσσα ανά αναγνώριση (`Session::new(&models, "fa", opts)`, `Transcription::new(&models, lang, beam)`)· επιλέξτε με tinylid (`lid::Model::detect(audio, &models.langs())`) όταν είναι άγνωστη.
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou), `finish()`. Το `Transcription` είναι επαναλήπτης κομματιών `Vec<Word>`.
- `Word { text, start, end, join }` — στίξη περιλαμβάνεται, χρονικές σημάνσεις σε s.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (προκατάληψη λεξικού), `set_para(tinypar)` για παραγράφους, `Options { beam, low_cpu, .. }`.
- Κομμάτι ροής 320 ms για en-fa. `langs()` = ["en", "fa"].

## Μετρημένο (συνθετική καθαρή ομιλία: Piper fa_IR-ganji / en_US-lessac)

| | Περσικά 8.19 s | Αγγλικά 6.80 s |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| Πέρασμα αρχείου, 4 νήματα | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| Πέρασμα αρχείου, 1 νήμα | 362 ms, RTF 0.044 | — |
| Ροή (ώθηση ριπής) | 3.18 s, RTF 0.39, 23 ενδιάμεσα | 2.04 s, RTF 0.30, 20 ενδιάμεσα |
| Φόρτωση μοντέλου | 0.33–0.87 s | |
| RSS μετά τη φόρτωση | ~50 MB | |
| RSS κατά/μετά ASR+LID | 79–95 MB | |

Η μεταγραφή ήταν τέλεια ανά λέξη και στα δύο δείγματα, συμπεριλαμβανομένου του περσικού ZWNJ (می‌خواهم), στίξης και κεφαλαίων. Προειδοποίηση: η συνθετική ομιλία TTS είναι ευκολότερη από την ομιλία πραγματικού μικροφώνου· η ακρίβεια σε πραγματικές ηχογραφήσεις fa/en και σε φυσικό υλικό Android/επιφάνειας εργασίας μένει να μετρηθεί.

Το RSS είναι υψηλότερο από τον ισχυρισμό ~46 MB της πηγής όταν περιλαμβάνονται VAD + LID + ενδιάμεσοι χώροι χρόνου εκτέλεσης· προϋπολογίστε ~100 MB μέγιστο στην επιφάνεια εργασίας, μετρήστε ξανά στο Android.

## Αρχεία μοντέλου (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| Αρχείο | Bytes | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

Προεπιλεγμένη εγκατάσταση fa+en ≈ 36.6 MB λήψη συνολικά. Καρφιτσώστε την αναθεώρηση HF και αυτά τα αθροίσματα ελέγχου στο `models/manifest.json`· επαληθεύστε ξανά σε κάθε αναβάθμιση μανιφέστου.

_Αυτή είναι μια αρχική/μηχανική μετάφραση και η βελτίωσή της είναι ευπρόσδεκτη._
