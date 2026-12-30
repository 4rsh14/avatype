# របាយការណ៍វិស្វកម្ម — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

ស្ថានភាពស្មោះត្រង់របស់ AvaType 0.2.0 (មិនទាន់ចេញផ្សាយ)។ ស្លាកភស្តុតាង៖ compiled / unit / integration / emulator / physical។

## បានអនុវត្ត

- **ការស្រាវជ្រាវ**អំពី Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text និង TinyASR ជាមួយអាជ្ញាប័ណ្ណ (`research.md`)។ ឈ្មោះត្រូវបានប្តូរពី VoxType (ប៉ះទង្គិចជាមួយគម្រោង ≥3) ទៅ AvaType។
- **ស្នូល Rust** (`avatype-core`)៖ manifest ម៉ូដែលដែលបានកំណត់ជាក់លាក់ ការទាញយកម៉ូដែលតាមបែប atomic ដែលអាចបន្តបាន និងបានផ្ទៀងផ្ទាត់ SHA-256 (+ ការដំឡើងក្រៅបណ្តាញដោយដៃ ការគ្រប់គ្រង proxy/NO_PROXY) ឧបករណ៍ជំនួយបំពង់សំឡេង ការធ្វើឱ្យអត្ថបទ fa/en មានស្តង់ដារ វចនានុក្រមផ្ទាល់ខ្លួនជាមួយភាពលំអៀងការសម្គាល់ ការកំណត់/ប្រវត្តិក្នុងស្រុក trait `AsrEngine` + ការអនុវត្ត TinyASR ជាមួយសម័យលំហូរ និងការរកឃើញភាសា។
- **CLI** (`avatype`)៖ `download-model`, `transcribe` (fa/en/auto), `doctor`។ ឯកសារកម្មវិធី 4.1 MB។
- **Desktop** (Tauri 2 + React/TS, fa RTL + en)៖ ការចាប់យកមីក្រូហ្វូន (cpal) ការនិយាយបញ្ចូលជាលំហូរជាមួយលទ្ធផលបណ្តោះអាសន្នផ្ទាល់ ការកំណត់ភាសាដោយស្វ័យប្រវត្តិ ការបញ្ចូលអត្ថបទជាមួយជម្រើសបម្រុង clipboard ថាសប្រព័ន្ធ (tray) ផ្លូវកាត់សកល Alt+Space ការបញ្ជាពីចម្ងាយ instance តែមួយ `--toggle`/`--cancel` សម្រាប់ Wayland ប្រវត្តិ។
- **Android** (Kotlin)៖ កម្មវិធីជាមួយការទាញយកម៉ូដែល និងការនិយាយបញ្ចូល ក្តារចុចសំឡេង IME ពិតប្រាកដដែលបញ្ចូលអត្ថបទទៅក្នុងប្រអប់ណាមួយ តាមរយៈ JNI FFI។
- **iOS** (SwiftUI + ផ្នែកបន្ថែម UIKit)៖ កម្មវិធីផ្ទុកថត និងចម្លងអត្ថបទ; ផ្នែកបន្ថែមក្តារចុចបញ្ចូលតាមរយៈ App Group (ផ្នែកបន្ថែមគ្មានសិទ្ធិចូលប្រើមីក្រូហ្វូនទេ — បានចងក្រងទុក មិនរំលងទេ)។
- **FFI** (`avatype-ffi`)៖ ការភ្ជាប់ C ABI + JNI នៅពីលើស្នូល។
- **CI/CD៖** CI (fmt/clippy/ការធ្វើតេស្តនៅលើ Linux/Windows/macOS ការសាងសង់ frontend ការផ្ទៀងផ្ទាត់ manifest) កញ្ចប់ desktop (AppImage/DEB/RPM, MSI/NSIS, DMG) ទូរស័ព្ទ (APK/AAB តាមរយៈ cargo-ndk, iOS simulator) ការចេញផ្សាយដែលមានស្លាកជាមួយ SHA256SUMS លំហូរការងារគុណភាពកូដ និងសុវត្ថិភាព dependabot គំរូ issue/PR។
- **ឯកសារ៖** README ពីរភាសា ការស្រាវជ្រាវ ស្ថាបត្យកម្ម ការផ្ទៀងផ្ទាត់ វេទិកា ភាពឯកជន ការដោះស្រាយបញ្ហា; CONTRIBUTING, SECURITY, CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE។

## បានធ្វើតេស្តជាក់ស្តែង

| ការធ្វើតេស្ត | ភស្តុតាង |
|---|---|
| ការចម្លងអត្ថបទ TinyASR fa/en, LID, លំហូរ, ត្រាពេលវេលា | integration, Linux x86_64, សំឡេង Piper សំយោគ ត្រឹមត្រូវគ្រប់ពាក្យ |
| checksum manifest ម៉ូដែលធៀបនឹងការទាញយកពិត | integration |
| ការបន្តទាញយក (Range) ការព្យាយាមឡើងវិញនៅពេលអានខ្លី ការបដិសេធ checksum ការដំឡើងតាមបែប atomic | unit (ម៉ាស៊ីនមេ HTTP ក្នុងស្រុក) |
| សំឡេង mono/resample/ring buffer/ភាពស្ងៀម អត្ថបទវចនានុក្រម/គម្លាត/RTL ការផ្ទុកទៅមក | unit (ការធ្វើតេស្តស្នូល 8) |
| សំណុំការធ្វើតេស្តខាងដើមរបស់ TinyASR | unit (ការធ្វើតេស្ត 32) |
| CLI ពីដើមដល់ចប់៖ ដំឡើង → doctor → ចម្លង fa/en auto | integration, Linux |
| ការសាងសង់ frontend desktop (tsc + vite) | compiled |
| សែល Rust desktop `cargo check` + ឯកសារកម្មវិធី release (21 MB) | compiled, Linux |
| Crate FFI ជាមួយមុខងារ JNI | compiled, Linux |
| សុពលភាព YAML លំហូរការងារ | បានវិភាគ (parsed) |

## ដំណើរការដែលបានវាស់ (ម៉ាស៊ីននេះ៖ Linux x86_64 VM, 4 vCPU)

- fa 8.19 វិនាទី៖ ដំណាក់កាលឯកសារ 318 ms (RTF 0.039); CLI ពីដើមដល់ចប់ 0.78–1.17 វិនាទី ពេលវេលាជាក់ស្តែងរួមទាំងការចាប់ផ្តើមដំណើរការ + ការផ្ទុកម៉ូដែល; RSS អតិបរមា 96 MB។
- en 6.80 វិនាទី៖ ដំណាក់កាលឯកសារ 383 ms (RTF 0.056); CLI 0.63–0.67 វិនាទី; RSS ~91 MB។
- RTF លំហូរជាបាច់ 0.30–0.39 ជាមួយលទ្ធផលបណ្តោះអាសន្ន 20–23 ក្នុងមួយឈុត។
- LID ~105–114 ms, p ≈ 0.95 ទាំងពីរភាសា។
- ការទាញយកកញ្ចប់ម៉ូដែល 36.6 MB; បានដំឡើង 41 MB; ការផ្ទុក 0.3–0.9 វិនាទី។
- ធ្វើម្តងទៀតជាមួយ `../../benchmarks/run.sh`។

ការប្រុងប្រយ័ត្ន៖ សំឡេង TTS សំយោគស្អាត។ ភាពត្រឹមត្រូវជាមួយមីក្រូហ្វូនពិត បរិស្ថានមានសំឡេងរំខាន ការថតវែង និងកម្តៅទូរស័ព្ទមិនទាន់បានវាស់ទេ។

## មិនទាន់បានផ្ទៀងផ្ទាត់ / មិនពេញលេញ

- **ការរុញទៅ GitHub៖** ឃ្លាំងកូដ `4rsh14/avatype` មានស្រាប់ ប៉ុន្តែឧបករណ៍ភ្ជាប់ GitHub របស់ Muse បច្ចុប្បន្នមានសិទ្ធិតែអានប៉ុណ្ណោះ (403 នៅពេលសរសេរ); គ្មានអ្វីត្រូវបានរុញនៅឡើយ ដូច្នេះ CI មិនដែលបានដំណើរការទេ។ ការរុញលើកដំបូងនឹងជាច្រកទ្វារចងក្រងពិតប្រាកដសម្រាប់ Windows/macOS/Android/iOS។
- **Android៖** មិនបានចងក្រងក្នុងស្រុកទេ (គ្មាន SDK/NDK នៅក្នុងបរិស្ថានអភិវឌ្ឍ)។ Kotlin + Gradle + JNI ត្រូវបានសរសេរទល់នឹង API ដែលបានចងក្រងទុក។ ការធ្វើតេស្ត emulator និងឧបករណ៍ពិត (Galaxy A52s) នៅរង់ចាំ។
- **iOS៖** មិនបានចងក្រងក្នុងស្រុកទេ (គ្មាន Xcode)។ ការសាងសង់ simulator ដែលមិនបានចុះហត្ថលេខាស្ថិតនៅក្នុង CI។ IPA ដែលបានចុះហត្ថលេខាត្រូវការព័ត៌មានសម្ងាត់ចុះហត្ថលេខា។
- **ការប្រើប្រាស់ desktop ពិត៖** ការចាប់យកមីក្រូហ្វូន ផ្លូវកាត់សកល និងការបញ្ចូលអត្ថបទត្រូវការការធ្វើតេស្តលើឧបករណ៍ពិតនៅលើ Arch/Wayland, Windows និង macOS។ បង្អួច overlay និងការកំណត់តាមកម្មវិធីមិនទាន់បានសាងសង់នៅឡើយ; UI ការកំណត់មានតិចតួច (ភាសា + ប្រវត្តិ)។
- **ការទាញយកម៉ូដែលតាមរយៈ HTTPS ពិត** មិនត្រូវបានអនុវត្តពី sandbox អភិវឌ្ឍទេ (proxy ចេញបដិសេធ HTTP client); ផ្លូវកូដដូចគ្នាត្រូវបានគ្របដណ្តប់ដោយការធ្វើតេស្តបន្តជាមួយម៉ាស៊ីនមេក្នុងស្រុក និងការដំឡើងឯកសារដែលបានរៀបចំទុក។
- **ការកំណត់ revision HF៖** manifest កំណត់ checksum និង revision `main`; កំណត់ទៅ SHA commit មុនការចេញផ្សាយលើកដំបូង។
- ម៉ាកសញ្ញាគឺជារូបតំណាងបណ្តោះអាសន្នដែលបានបង្កើត; គ្មានរូបថតអេក្រង់នៅឡើយទេ។
- គ្មានការបោះពុម្ពនៅលើហាងកម្មវិធី (Play/App Store) — តាមការរចនា ត្រូវការការអនុញ្ញាតយ៉ាងច្បាស់ និងព័ត៌មានសម្ងាត់។

## កាតព្វកិច្ចអាជ្ញាប័ណ្ណ

- ផលិតផលទាំងមូល GPL-3.0-or-later (កូដ + ម៉ូដែល TinyASR តម្រូវវា)។
- កូដប្រភព TinyASR ដែលបានបញ្ចូលក្នុងគម្រោងមិនត្រូវបានកែប្រែទេ លើកលែងតែប្រអប់វេចខ្ចប់; `../../crates/tinyasr/VENDORED.md` កត់ត្រា commit ដែលបានកំណត់ជាក់លាក់។ Crates.io `tinyasr` 0.1.0 គឺ API v9 ដូច្នេះទើបបញ្ចូល API v10 ក្នុងគម្រោង។
- NOTICE ផ្ទុកការទទួលស្គាល់ Silero VAD (MIT) និង YODAS v3 (CC BY 3.0)។ អាជ្ញាប័ណ្ណការពឹងផ្អែកត្រូវបានពិនិត្យនៅក្នុងលំហូរការងារសុវត្ថិភាព; លទ្ធផល `cargo license` គួរតែត្រូវបានពិនិត្យឡើងវិញតាមការចេញផ្សាយនីមួយៗ។

_ការបកប្រែនេះគឺជាការបកប្រែដំបូង/ដោយម៉ាស៊ីន ហើយការកែលម្អវាត្រូវបានស្វាគមន៍។_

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
