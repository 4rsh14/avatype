# প্রকৌশল প্রতিবেদন — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

AvaType 0.2.0-এর সৎ অবস্থা (এখনো প্রকাশিত হয়নি)। প্রমাণের লেবেল:
কম্পাইল করা / ইউনিট / ইন্টিগ্রেশন / এমুলেটর / শারীরিক।

## বাস্তবায়িত

- Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text ও TinyASR-এর
  **গবেষণা** লাইসেন্সসহ (`docs/en/research.md`)। নাম VoxType থেকে
  (≥3 প্রকল্পের সঙ্গে সংঘর্ষ) AvaType-এ বদলানো হয়েছে।
- **Rust কোর** (`avatype-core`): পিন করা মডেল ম্যানিফেস্ট, রিজিউমযোগ্য
  SHA-256-যাচাইকৃত অ্যাটমিক মডেল ডাউনলোড (+ ম্যানুয়াল অফলাইন ইনস্টল,
  প্রক্সি/NO_PROXY হ্যান্ডলিং), অডিও পাইপলাইন সহায়ক, fa/en টেক্সট
  স্বাভাবিকীকরণ, শনাক্তকরণ পক্ষপাতসহ কাস্টম অভিধান, স্থানীয়
  সেটিংস/ইতিহাস, `AsrEngine` ট্রেইট + স্ট্রিমিং সেশন ও ভাষা শনাক্তকরণসহ
  TinyASR বাস্তবায়ন।
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto),
  `doctor`। 4.1 MB বাইনারি।
- **ডেস্কটপ** (Tauri 2 + React/TS, fa RTL + en): মাইক ক্যাপচার (cpal),
  লাইভ আংশিকসহ স্ট্রিমিং ডিক্টেশন, অটো ভাষা শনাক্তকরণ, ক্লিপবোর্ড
  ফলব্যাকসহ প্রবেশ, ট্রে, Alt+Space গ্লোবাল শর্টকাট, Wayland-এর জন্য
  `--toggle`/`--cancel` একক-ইনস্ট্যান্স রিমোট, ইতিহাস।
- **Android** (Kotlin): মডেল ডাউনলোড ও ডিক্টেশনসহ অ্যাপ, যেকোনো ফিল্ডে
  টেক্সট কমিট করা সত্যিকারের IME ভয়েস কিবোর্ড, JNI FFI-এর মাধ্যমে।
- **iOS** (SwiftUI + UIKit এক্সটেনশন): ধারণকারী অ্যাপ রেকর্ড ও ট্রান্সক্রাইব
  করে; কিবোর্ড এক্সটেনশন App Group-এর মাধ্যমে প্রবেশ করায় (এক্সটেনশনের
  মাইক্রোফোন অ্যাক্সেস নেই — নথিভুক্ত, বাইপাস করা নয়)।
- **FFI** (`avatype-ffi`): কোরের উপর C ABI + JNI বাইন্ডিং।
- **CI/CD:** CI (Linux/Windows/macOS-এ fmt/clippy/পরীক্ষা, ফ্রন্টএন্ড
  বিল্ড, ম্যানিফেস্ট যাচাই), ডেস্কটপ বান্ডল (AppImage/DEB/RPM,
  MSI/NSIS, DMG), মোবাইল (cargo-ndk-এর মাধ্যমে APK/AAB, iOS সিমুলেটর),
  SHA256SUMS সহ ট্যাগ করা রিলিজ, কোড-মান ও নিরাপত্তা ওয়ার্কফ্লো,
  dependabot, issue/PR টেমপ্লেট।
- **ডকস:** দ্বিভাষিক README, গবেষণা, স্থাপত্য, যাচাইকরণ, প্ল্যাটফর্ম,
  গোপনীয়তা, সমস্যা সমাধান; CONTRIBUTING, SECURITY,
  CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE।

## সত্যিই পরীক্ষিত

| পরীক্ষা | প্রমাণ |
|---|---|
| TinyASR fa/en ট্রান্সক্রিপশন, LID, স্ট্রিমিং, টাইমস্ট্যাম্প | ইন্টিগ্রেশন, Linux x86_64, সিন্থেটিক Piper বক্তৃতা, শব্দে-শব্দে নিখুঁত |
| আসল ডাউনলোডের বিপরীতে মডেল ম্যানিফেস্ট চেকসাম | ইন্টিগ্রেশন |
| ডাউনলোড রিজিউম (Range), সংক্ষিপ্ত-পড়া পুনঃচেষ্টা, চেকসাম প্রত্যাখ্যান, অ্যাটমিক ইনস্টল | ইউনিট (স্থানীয় HTTP সার্ভার) |
| অডিও মনো/রিস্যাম্পল/রিং বাফার/নীরবতা, টেক্সট অভিধান/ব্যবধান/RTL, স্টোরেজ রাউন্ডট্রিপ | ইউনিট (8 কোর পরীক্ষা) |
| TinyASR আপস্ট্রিম পরীক্ষা স্যুট | ইউনিট (32 পরীক্ষা) |
| CLI এন্ড-টু-এন্ড: ইনস্টল → doctor → fa/en auto ট্রান্সক্রাইব | ইন্টিগ্রেশন, Linux |
| ডেস্কটপ ফ্রন্টএন্ড বিল্ড (tsc + vite) | কম্পাইল করা |
| ডেস্কটপ Rust শেল `cargo check` + রিলিজ বাইনারি (21 MB) | কম্পাইল করা, Linux |
| JNI ফিচারসহ FFI ক্রেট | কম্পাইল করা, Linux |
| ওয়ার্কফ্লো YAML বৈধতা | পার্স করা |

## পরিমাপ করা কর্মক্ষমতা (এই মেশিন: Linux x86_64 VM, 4 vCPU)

- fa 8.19 s: ফাইল পাস 318 ms (RTF 0.039); CLI এন্ড-টু-এন্ড 0.78–1.17 s
  ওয়াল প্রসেস শুরু + মডেল লোডসহ; সর্বোচ্চ RSS 96 MB।
- en 6.80 s: ফাইল পাস 383 ms (RTF 0.056); CLI 0.63–0.67 s; RSS ~91 MB।
- প্রতি ক্লিপে 20–23 আংশিকসহ স্ট্রিমিং বার্স্ট RTF 0.30–0.39।
- LID ~105–114 ms, উভয় ভাষায় p ≈ 0.95।
- মডেল প্যাক ডাউনলোড 36.6 MB; ইনস্টল করা 41 MB; লোড 0.3–0.9 s।
- `benchmarks/run.sh` দিয়ে পুনরাবৃত্তি করুন।

সতর্কতা: সিন্থেটিক পরিষ্কার TTS বক্তৃতা। আসল-মাইক্রোফোন নির্ভুলতা,
কোলাহলপূর্ণ পরিবেশ, দীর্ঘ রেকর্ডিং ও ফোনের তাপ অপরিমাপিত।

## এখনো যাচাই হয়নি / অসম্পূর্ণ

- **GitHub পুশ:** রিপোজিটরি `4rsh14/avatype` আছে কিন্তু Muse GitHub
  কানেক্টরের বর্তমানে শুধু-পড়ার অ্যাক্সেস আছে (লেখায় 403); এখনো কিছুই
  পুশ হয়নি, তাই CI কখনো চলেনি। প্রথম পুশ হবে Windows/macOS/Android/iOS-এর
  জন্য আসল কম্পাইল গেট।
- **Android:** স্থানীয়ভাবে কম্পাইল হয়নি (ডেভ পরিবেশে SDK/NDK নেই);
  Kotlin + Gradle + JNI নথিভুক্ত API-এর বিপরীতে লেখা। এমুলেটর ও শারীরিক
  (Galaxy A52s) পরীক্ষা বাকি।
- **iOS:** স্থানীয়ভাবে কম্পাইল হয়নি (Xcode নেই); স্বাক্ষরবিহীন সিমুলেটর
  বিল্ড CI-তে আছে। স্বাক্ষরিত IPA-এর জন্য স্বাক্ষরের সিক্রেট দরকার।
- **ডেস্কটপ আসল ব্যবহার:** মাইক্রোফোন ক্যাপচার, গ্লোবাল শর্টকাট ও টেক্সট
  প্রবেশের Arch/Wayland, Windows ও macOS-এ শারীরিক পরীক্ষা দরকার।
  ওভারলে উইন্ডো ও প্রতি-অ্যাপ সেটিংস এখনো তৈরি হয়নি; সেটিংস UI
  ন্যূনতম (ভাষা + ইতিহাস)।
- **আসল HTTPS-এর মাধ্যমে মডেল ডাউনলোড** ডেভ স্যান্ডবক্স থেকে চালানো
  হয়নি (ইগ্রেস প্রক্সি HTTP ক্লায়েন্ট প্রত্যাখ্যান করে); একই কোড পাথ
  স্থানীয়-সার্ভার রিজিউম পরীক্ষা ও সিড করা ফাইল ইনস্টল দ্বারা কভার করা।
- **HF রিভিশন পিনিং:** ম্যানিফেস্ট চেকসাম ও `main` রিভিশন পিন করে;
  প্রথম রিলিজের আগে কমিট SHA-তে পিন করুন।
- ব্র্যান্ডিং একটি তৈরি করা প্লেসহোল্ডার আইকন; এখনো স্ক্রিনশট নেই।
- স্টোর প্রকাশ নেই (Play/App Store) — নকশা অনুযায়ী, স্পষ্ট অনুমোদন ও
  শংসাপত্র দরকার।

## লাইসেন্সিং বাধ্যবাধকতা

- পুরো পণ্য GPL-3.0-or-later (TinyASR কোড + মডেল এটি দাবি করে)।
- ভেন্ডর করা TinyASR সোর্স প্যাকেজিং ফিল্ড ছাড়া অপরিবর্তিত;
  `crates/tinyasr/VENDORED.md` পিন করা কমিট রেকর্ড করে। Crates.io
  `tinyasr` 0.1.0 হলো API v9, তাই API v10 ভেন্ডর করা।
- NOTICE-এ Silero VAD (MIT) ও YODAS v3 (CC BY 3.0) স্বীকৃতি আছে।
  নির্ভরতার লাইসেন্স নিরাপত্তা ওয়ার্কফ্লোতে পরীক্ষা করা হয়; প্রতি
  রিলিজে `cargo license` আউটপুট পর্যালোচনা করা উচিত।

_এই অনুবাদটি প্রাথমিক/মেশিন-অনূদিত; উন্নতির জন্য অবদান স্বাগত।_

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
