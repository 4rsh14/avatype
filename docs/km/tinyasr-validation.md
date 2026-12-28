# ការផ្ទៀងផ្ទាត់ TinyASR (2026-12-28, Linux x86_64 VM, 4 vCPU)

ម៉ាស៊ីន៖ dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`, crate `tinyasr` 0.1.0, កំណែ API 10, គ្មានការពឹងផ្អែក, edition 2024។ បានសាងសង់ជាមួយ rustc 1.101.0៖ `cargo build --release --features c-api` ក្នុង 29.5 វិនាទី, `libtinyasr.a` 29 MB។ ក៏ត្រូវបានប្រើដោយផ្ទាល់ជាការពឹងផ្អែកផ្លូវ Rust ផងដែរ។

## API ដូចដែលបានផ្ទៀងផ្ទាត់ពីកូដប្រភព

- សំឡេង៖ mono f32 [-1,1] នៅ 16 kHz (`SAMPLE_RATE`)។
- `Models::load_file(asr.tzf, silero_vad.onnx)` ផ្សាយ .tzf ជាលំហូរពីថាស; `Models::load(Files{asr, vad})` ពីបៃ។ ម៉ាស៊ីនផ្ទុកត្រូវតែពន្លា `.tzf.gz` ដោយ gunzip។
- ភាសាតែមួយគត់សម្រាប់ការសម្គាល់ម្តងៗ (`Session::new(&models, "fa", opts)`, `Transcription::new(&models, lang, beam)`); ជ្រើសរើសជាមួយ tinylid (`lid::Model::detect(audio, &models.langs())`) នៅពេលមិនដឹង។
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou), `finish()`។ `Transcription` គឺជា iterator នៃបំណែក `Vec<Word>`។
- `Word { text, start, end, join }` — រួមបញ្ចូលសញ្ញាវណ្ណយុត្តិ ត្រាពេលវេលាគិតជាវិនាទី។
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (ភាពលំអៀងវចនានុក្រម), `set_para(tinypar)` សម្រាប់កថាខណ្ឌ, `Options { beam, low_cpu, .. }`។
- ឈុតលំហូរ 320 ms សម្រាប់ en-fa។ `langs()` = ["en", "fa"]។

## បានវាស់ (សំឡេងសំយោគស្អាត៖ Piper fa_IR-ganji / en_US-lessac)

| | ភាសាពែរ្ស 8.19 វិនាទី | ភាសាអង់គ្លេស 6.80 វិនាទី |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| ដំណាក់កាលឯកសារ 4 threads | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| ដំណាក់កាលឯកសារ 1 thread | 362 ms, RTF 0.044 | — |
| លំហូរ (ការរុញជាបាច់) | 3.18 វិនាទី, RTF 0.39, លទ្ធផលបណ្តោះអាសន្ន 23 | 2.04 វិនាទី, RTF 0.30, លទ្ធផលបណ្តោះអាសន្ន 20 |
| ការផ្ទុកម៉ូដែល | 0.33–0.87 វិនាទី | |
| RSS បន្ទាប់ពីផ្ទុក | ~50 MB | |
| RSS ក្នុងអំឡុង/បន្ទាប់ពី ASR+LID | 79–95 MB | |

ការចម្លងអត្ថបទត្រឹមត្រូវគ្រប់ពាក្យលើគំរូទាំងពីរ រួមទាំង ZWNJ ភាសាពែរ្ស (می‌خواهم) សញ្ញាវណ្ណយុត្តិ និងអក្សរធំ។ ការប្រុងប្រយ័ត្ន៖ សំឡេង TTS សំយោគងាយជាងសំឡេងមីក្រូហ្វូនពិត; ភាពត្រឹមត្រូវលើការថត fa/en ពិត និងលើផ្នែករឹង Android/desktop ពិតនៅត្រូវវាស់បន្ថែម។

RSS ខ្ពស់ជាងការអះអាង ~46 MB របស់ខាងដើម នៅពេលរួមបញ្ចូល VAD + LID + buffer runtime; គ្រោងថវិកាប្រហែល 100 MB ខ្ពស់បំផុតនៅលើ desktop ហើយវាស់ម្តងទៀតនៅលើ Android។

## ឯកសារម៉ូដែល (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| ឯកសារ | បៃ | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

ការដំឡើងលំនាំដើម fa+en ≈ ការទាញយកសរុប 36.6 MB។ កំណត់ revision HF និង checksum ទាំងនេះនៅក្នុង `../../models/manifest.json`; ផ្ទៀងផ្ទាត់ឡើងវិញរាល់ពេល manifest ត្រូវបានធ្វើបច្ចុប្បន្នភាព។

_ការបកប្រែនេះគឺជាការបកប្រែដំបូង/ដោយម៉ាស៊ីន ហើយការកែលម្អវាត្រូវបានស្វាគមន៍។_
