import Foundation

/// Interface-language resolution for AvaType 0.4.0, mirroring
/// Android's LocaleResolver exactly: explicit in-app choice >
/// per-app language > system locales > dictation language >
/// English. Supported: Persian, English, Arabic. Only language
/// tags are consulted — never country, SIM, IP or timezone.
/// Region subtags never change the result (`fa-IR`, `prs` → fa;
/// `ar-EG` → ar); unsupported entries are skipped in list order.
enum InterfaceLanguage {
    static let supported = ["fa", "en", "ar"]
    static let fallback = "en"

    enum Source {
        case explicit, perApp, system, fallback, `default`
    }

    struct Resolution {
        let language: String
        let source: Source
        var isRtl: Bool { language == "fa" || language == "ar" }
    }

    static func normalize(_ tag: String?) -> String? {
        guard let tag, !tag.isEmpty else { return nil }
        let primary = tag.replacingOccurrences(of: "_", with: "-")
            .split(separator: "-").first.map(String.init)?.lowercased()
        guard let primary else { return nil }
        let mapped = (primary == "prs" || primary == "pes") ? "fa" : primary
        return supported.contains(mapped) ? mapped : nil
    }

    static func resolve(
        explicit: String?,
        perApp: [String] = [],
        system: [String] = [],
        fallback fallbackLanguage: String? = nil
    ) -> Resolution {
        if let language = normalize(explicit) {
            return Resolution(language: language, source: .explicit)
        }
        if let language = perApp.compactMap { normalize($0) }.first {
            return Resolution(language: language, source: .perApp)
        }
        if let language = system.compactMap { normalize($0) }.first {
            return Resolution(language: language, source: .system)
        }
        if let language = normalize(fallbackLanguage) {
            return Resolution(language: language, source: .fallback)
        }
        return Resolution(language: fallback, source: .default)
    }

    /// Resolve from live system state. Per-app language on iOS is
    /// reflected in `Bundle.main.preferredLocalizations` (the
    /// bundle declares en/fa/ar; English first so an unsupported
    /// system language falls back to English, not Persian).
    static func currentResolution() -> Resolution {
        resolve(
            explicit: AppPrefs.explicitUiLanguage,
            perApp: Bundle.main.preferredLocalizations,
            system: Locale.preferredLanguages,
            fallback: AvaTypeBridge.selectionOrNil()?.language
        )
    }
}

// ThemeMode / palettes / accents live in Shared/Theme.swift
// (pure-black default, 0.5.2).

/// Interface-language / theme / onboarding preferences in the App
/// Group, so the app and keyboard extension agree. Existing keys
/// (`language`, `pack`, `pendingText`) are never touched here.
enum AppPrefs {
    private static var defaults: UserDefaults? {
        UserDefaults(suiteName: AvaTypeBridge.appGroup)
    }

    static var explicitUiLanguage: String? {
        get { InterfaceLanguage.normalize(defaults?.string(forKey: "ui_language_explicit")) }
        set {
            if let language = InterfaceLanguage.normalize(newValue) {
                defaults?.set(language, forKey: "ui_language_explicit")
            } else {
                defaults?.removeObject(forKey: "ui_language_explicit")
            }
        }
    }

    static var themeMode: ThemeMode {
        get { ThemeMode.migrated(from: defaults?.string(forKey: "theme_mode")) }
        set { defaults?.set(newValue.rawValue, forKey: "theme_mode") }
    }

    /// Curated accent id (see AvaAccents); default violet.
    static var accentId: String {
        get { AvaAccents.normalized(defaults?.string(forKey: "theme_accent")) }
        set { defaults?.set(AvaAccents.normalized(newValue), forKey: "theme_accent") }
    }

    /// Dictation performance mode (0.5.4), shared-defaults key
    /// `dictation_perf`, default auto. Read on every
    /// transcription, so a change applies from the next
    /// dictation (the bridge reloads the engine if the thread
    /// budget changed). The keyboard extension does not
    /// transcribe; this affects the containing app only.
    static var dictationPerfMode: DictationPerfMode {
        get {
            DictationPerfMode.parse(
                defaults?.string(forKey: "dictation_perf"))
        }
        set { defaults?.set(newValue.rawValue, forKey: "dictation_perf") }
    }

    static var onboardingDone: Bool {
        get { defaults?.bool(forKey: "onboarding_done") ?? false }
        set { defaults?.set(newValue, forKey: "onboarding_done") }
    }

    /// Returning users are never forced through onboarding.
    static var shouldShowOnboarding: Bool {
        if onboardingDone { return false }
        if AvaTypeBridge.selectionOrNil() != nil {
            onboardingDone = true
            return false
        }
        return true
    }
}

/// Stable-key interface strings (fa/en/ar), mirroring the Android
/// resources. A Swift table instead of .strings files keeps the
/// XcodeGen project unchanged and lets both targets share it;
/// `scripts/check-strings.py` verifies key parity across the
/// three tables. Missing keys fall back to English, then the key.
enum Strings {
    static func t(_ key: String, _ language: String) -> String {
        table(for: language)[key] ?? en[key] ?? key
    }

    /// `%1$s` / `%1$d`-style positional substitution, matching the
    /// Android format strings the translations were written for.
    static func format(
        _ key: String, _ language: String, _ args: [String]
    ) -> String {
        var result = t(key, language)
        for (index, arg) in args.enumerated() {
            result = result
                .replacingOccurrences(of: "%\(index + 1)$s", with: arg)
                .replacingOccurrences(of: "%\(index + 1)$d", with: arg)
        }
        return result
    }

    private static func table(for language: String) -> [String: String] {
        switch language {
        case "fa": return fa
        case "ar": return ar
        default: return en
        }
    }
    static let en: [String: String] = [
        "status_finish_first": "Finish dictating first",
        "app_name": "AvaType",
        "tagline": "Offline voice typing — 73 languages",
        "offline_note": "Your voice never leaves this phone. No account, no cloud, no tracking.",
        "tab_home": "Home",
        "tab_history": "History",
        "tab_models": "Models",
        "tab_settings": "Settings",
        "status_ready_offline": "Ready — works fully offline",
        "status_choose_language": "Choose a dictation language first",
        "status_model_missing": "Model not downloaded yet",
        "status_downloading_model": "Downloading the selected model… (no percentage available)",
        "status_download_failed": "Model download failed: %1$s",
        "status_download_cancelled": "Model download cancelled",
        "status_listening": "Listening… (up to %1$d seconds)",
        "status_transcribing": "Transcribing…",
        "status_live_unavailable_done": "Live transcription was unavailable; transcribed after stop",
        "status_nothing_heard": "Nothing was heard",
        "status_recording_cancelled": "Recording cancelled — nothing was kept",
        "status_error": "Error: %1$s",
        "status_mic_denied": "Microphone permission denied. Enable it in app settings to dictate.",
        "status_timeout": "Reached the %1$d-second limit; transcribing…",
        "status_mic_error": "Microphone error: %1$s",
        "mic_start": "Start dictating",
        "mic_stop": "Stop",
        "mic_cancel": "Cancel",
        "card_language": "Dictation language",
        "card_model": "Model pack",
        "card_microphone": "Microphone",
        "card_keyboard": "AvaType keyboard",
        "value_not_selected": "Not selected",
        "value_installed": "Downloaded",
        "value_not_downloaded": "Not downloaded",
        "value_downloading": "Downloading…",
        "permission_granted": "Allowed",
        "permission_not_granted": "Not allowed",
        "action_choose_model": "Choose language & model",
        "recent_transcript": "Latest transcript",
        "recent_none": "Nothing yet — your latest transcript will appear here.",
        "action_copy": "Copy",
        "copied": "Copied",
        "history_title": "History",
        "history_empty": "No transcripts yet. Dictate something, or share text to AvaType.",
        "history_off_note": "History keeping is off, so new transcripts are not saved. Existing entries stay until you clear them.",
        "history_clear": "Clear history",
        "history_clear_confirm": "Delete all saved transcripts? This cannot be undone.",
        "action_delete": "Delete",
        "source_dictation": "Dictation",
        "source_keyboard": "Keyboard",
        "source_shared": "Shared text",
        "models_title": "Languages & model packs",
        "models_intro": "Each language uses an offline model; some packs cover several languages with one download. Recognition quality varies by language — Persian and English are first-class.",
        "models_search_hint": "Search language or pack…",
        "models_no_results": "No language matches your search.",
        "pack_recommended": "Recommended",
        "action_download": "Download",
        "action_select": "Select",
        "action_selected": "Selected",
        "action_cancel_download": "Cancel download",
        "download_confirm_title": "Download model pack?",
        "download_confirm_body": "Pack %1$s (%2$s) covers: %3$s. It downloads once, is verified, and then works fully offline. Your voice never leaves the phone.",
        "pack_coverage": "Model %1$s: %2$s",
        "pack_desc_recommended": "Persian + English in one offline pack — the recommended choice.",
        "pack_desc_single": "Offline model for %1$s dictation on this phone.",
        "settings_title": "Settings",
        "settings_appearance": "Appearance",
        "theme_pure_black": "Pure black",
        "theme_soft_dark": "Soft dark",
        "theme_light": "Light",
        "theme_system": "System",
        "theme_note": "Pure black is the AvaType default. The keyboard follows this choice.",
        "theme_accent": "Accent colour",
        "accent_violet": "Violet",
        "accent_mint": "Mint",
        "accent_blue": "Blue",
        "accent_amber": "Amber",
        "accent_rose": "Rose",
        "accent_white": "White",
        "settings_interface_language": "Interface language",
        "ui_lang_auto": "Automatic (%1$s)",
        "ui_lang_note": "Automatic follows your per-app or system language. An explicit choice here wins over both.",
        "settings_dictation": "Dictation",
        "settings_dictation_perf": "Dictation performance",
        "settings_dictation_perf_note": "Controls how many CPU cores dictation uses. Automatic uses the fast cores and leaves the rest free; Maximum can warm the phone during long dictation. Applies from the next dictation.",
        "perf_auto": "Automatic (recommended)",
        "perf_low": "Low — saves battery",
        "perf_balanced": "Balanced",
        "perf_max": "Maximum — fastest, more heat",
        "settings_history_privacy": "History & privacy",
        "keep_history": "Keep history",
        "keep_history_note": "Transcripts are stored only on this phone. Audio is never stored.",
        "update_section": "Updates",
        "update_check_toggle": "Check for updates on launch",
        "update_check_note": "At most once every 6 hours, one small metadata file over HTTPS. No telemetry, account or identifier is sent.",
        "update_ios_note": "iOS does not let an app update itself outside the App Store, so AvaType can only tell you a new version exists and link to the project page — it cannot download or install the update for you.",
        "update_available_title": "Version %1$s is available",
        "update_open_project_page": "Open project page",
        "update_later": "Later",
        "update_skip_version": "Skip this version",
        "update_check_now": "Check now",
        "update_checking": "Checking…",
        "update_up_to_date": "You are up to date (%1$s).",
        "update_check_failed": "The update check failed. You may be offline.",
        "settings_about": "About",
        "about_version": "AvaType %1$s",
        "about_limits": "One dictation is capped at %1$d seconds. Recording only happens while the app or keyboard is visible — leaving discards the partial recording, so no background/foreground service runs.",
        "onboarding_skip": "Skip",
        "onboarding_continue": "Continue",
        "onboarding_back": "Back",
        "onboarding_finish": "Start using AvaType",
        "onboarding_step": "Step %1$d of %2$d",
        "ob_welcome_title": "Welcome to AvaType",
        "ob_welcome_body": "Offline voice typing in 73 languages. Your voice never leaves the phone — no account, no cloud. Setup takes a minute and every step can be skipped.",
        "ob_ui_lang_title": "Interface language",
        "ob_ui_lang_body": "Detected from your system. Change it any time in Settings.",
        "ob_spoken_title": "Which language will you speak?",
        "ob_spoken_body": "Persian and English share one recommended pack. You can change this later in Models.",
        "ob_spoken_browse": "Browse all 73 languages",
        "ob_model_title": "Download the model",
        "ob_model_body": "Pack %1$s is %2$s and covers %3$s. Nothing downloads until you confirm. Afterwards dictation works fully offline.",
        "ob_model_download": "Download %1$s",
        "ob_model_later": "Not now",
        "ob_model_ready": "Model already downloaded — ready offline.",
        "ob_mic_title": "Microphone",
        "ob_mic_body": "AvaType needs the microphone only while you dictate, in the app or its keyboard. Audio is processed on the phone and never stored or sent anywhere.",
        "ob_mic_grant": "Allow microphone",
        "ob_mic_granted": "Microphone already allowed.",
        "ob_keyboard_title": "Voice keyboard",
        "ob_finish_title": "All set",
        "ob_finish_body": "Tap Start dictating and speak. Everything you skipped can be finished later in Models and Settings.",
        "ime_space": "Space",
        "ime_backspace": "Backspace",
        "ios_batch_note": "Batch dictation: record, stop, then transcribe on-device. No live transcription.",
        "ios_keyboard_note": "iOS keyboards cannot use the microphone, so recording happens in this app and the keyboard inserts the finished text. Enable the keyboard in Settings > General > Keyboard > Keyboards, and allow Full Access so it can read the shared text.",
        "ios_handoff_ready": "Ready — tap Insert in the AvaType keyboard.",
        "ios_handoff_failed": "Text is ready but handoff to the keyboard failed; copy it instead. (%1$s)",
        "ios_mic_denied": "Microphone access was not granted. Enable it in Settings > Privacy & Security > Microphone.",
        "share_action": "Share",
        "kb_insert": "Insert AvaType text",
        "kb_record_in_app": "Record in AvaType app",
        "kb_no_text": "No text ready — record in the AvaType app. (Batch dictation; not a full QWERTY keyboard.)",
        "kb_app_group_error": "App Group unavailable — allow Full Access for the AvaType keyboard. (%1$s)",
        "kb_open_failed": "Could not open AvaType; open it manually.",
        "kb_next_keyboard": "Next keyboard",
        "kb_newline": "New line",
        "ob_keyboard_body_ios": "Add the AvaType keyboard in Settings > General > Keyboard > Keyboards and allow Full Access. iOS keyboards cannot use the microphone, so you record here and insert from the keyboard.",
    ]
    static let fa: [String: String] = [
        "status_finish_first": "اول ضبط را تمام کنید",
        "app_name": "آواتایپ",
        "tagline": "تایپ صوتی آفلاین — ۷۳ زبان",
        "offline_note": "صدا هرگز از گوشی خارج نمی‌شود. بدون حساب، بدون ابر، بدون ردیابی.",
        "tab_home": "خانه",
        "tab_history": "تاریخچه",
        "tab_models": "مدل‌ها",
        "tab_settings": "تنظیمات",
        "status_ready_offline": "آماده است — کاملاً آفلاین کار می‌کند",
        "status_choose_language": "اول زبان دیکته را انتخاب کنید",
        "status_model_missing": "مدل هنوز دانلود نشده است",
        "status_downloading_model": "در حال دانلود مدل انتخاب‌شده… (درصدی در دسترس نیست)",
        "status_download_failed": "دانلود مدل ناموفق بود: %1$s",
        "status_download_cancelled": "دانلود مدل لغو شد",
        "status_listening": "در حال شنیدن… (حداکثر %1$d ثانیه)",
        "status_transcribing": "در حال رونویسی…",
        "status_live_unavailable_done": "رونویسی زنده در دسترس نبود؛ بعد از توقف رونویسی شد",
        "status_nothing_heard": "چیزی شنیده نشد",
        "status_recording_cancelled": "ضبط لغو شد — چیزی نگه داشته نشد",
        "status_error": "خطا: %1$s",
        "status_mic_denied": "مجوز میکروفون داده نشد؛ برای دیکته در تنظیمات برنامه آن را فعال کنید.",
        "status_timeout": "به سقف %1$d ثانیه رسید؛ در حال رونویسی…",
        "status_mic_error": "خطای میکروفون: %1$s",
        "mic_start": "شروع گفتن",
        "mic_stop": "توقف",
        "mic_cancel": "لغو",
        "card_language": "زبان دیکته",
        "card_model": "پکیج مدل",
        "card_microphone": "میکروفون",
        "card_keyboard": "کیبورد آواتایپ",
        "value_not_selected": "انتخاب نشده",
        "value_installed": "دانلود شده",
        "value_not_downloaded": "دانلود نشده",
        "value_downloading": "در حال دانلود…",
        "permission_granted": "داده شده",
        "permission_not_granted": "داده نشده",
        "action_choose_model": "انتخاب زبان و مدل",
        "recent_transcript": "آخرین متن",
        "recent_none": "هنوز چیزی نیست؛ آخرین متن شما اینجا می‌آید.",
        "action_copy": "کپی",
        "copied": "کپی شد",
        "history_title": "تاریخچه",
        "history_empty": "هنوز متنی نیست. چیزی بگویید، یا متنی را با آواتایپ به اشتراک بگذارید.",
        "history_off_note": "نگهداری تاریخچه خاموش است و متن‌های جدید ذخیره نمی‌شوند. موارد قبلی تا پاک‌کردن دستی می‌مانند.",
        "history_clear": "پاک کردن تاریخچه",
        "history_clear_confirm": "همهٔ متن‌های ذخیره‌شده پاک شوند؟ این کار برگشت‌پذیر نیست.",
        "action_delete": "حذف",
        "source_dictation": "دیکته",
        "source_keyboard": "کیبورد",
        "source_shared": "متن اشتراکی",
        "models_title": "زبان‌ها و مدل‌ها",
        "models_intro": "هر زبان یک مدل آفلاین دارد؛ بعضی مدل‌ها چند زبان را با یک دانلود پوشش می‌دهند. کیفیت تشخیص بین زبان‌ها فرق می‌کند؛ فارسی و انگلیسی درجه‌یک‌اند.",
        "models_search_hint": "جستجوی زبان یا مدل…",
        "models_no_results": "زبانی با جستجوی شما پیدا نشد.",
        "pack_recommended": "پیشنهادی",
        "action_download": "دانلود",
        "action_select": "انتخاب",
        "action_selected": "انتخاب‌شده",
        "action_cancel_download": "لغو دانلود",
        "download_confirm_title": "مدل دانلود شود؟",
        "download_confirm_body": "پکیج %1$s ‏(%2$s) این زبان‌ها را پوشش می‌دهد: %3$s. یک بار دانلود و بررسی می‌شود و بعد کاملاً آفلاین کار می‌کند. صدا هرگز از گوشی خارج نمی‌شود.",
        "pack_coverage": "مدل %1$s: %2$s",
        "pack_desc_recommended": "فارسی و انگلیسی با یک مدل آفلاین؛ پیشنهاد اصلی آواتایپ.",
        "pack_desc_single": "مدل آفلاین تک‌زبانه برای دیکتهٔ %1$s روی گوشی.",
        "settings_title": "تنظیمات",
        "settings_appearance": "ظاهر",
        "theme_pure_black": "مشکی خالص",
        "theme_soft_dark": "تیرهٔ ملایم",
        "theme_light": "روشن",
        "theme_system": "سیستم",
        "theme_note": "مشکی خالص پیش‌فرض آواتایپ است. صفحه‌کلید هم از همین انتخاب پیروی می‌کند.",
        "theme_accent": "رنگ تأکیدی",
        "accent_violet": "بنفش",
        "accent_mint": "نعنایی",
        "accent_blue": "آبی",
        "accent_amber": "کهربایی",
        "accent_rose": "صورتی",
        "accent_white": "سفید",
        "settings_interface_language": "زبان برنامه",
        "ui_lang_auto": "خودکار (%1$s)",
        "ui_lang_note": "حالت خودکار از زبان برنامه یا سیستم پیروی می‌کند. انتخاب صریح اینجا بر هر دو مقدم است.",
        "settings_dictation": "دیکته",
        "settings_dictation_perf": "کارایی دیکته",
        "settings_dictation_perf_note": "مشخص می‌کند دیکته از چند هستهٔ پردازنده استفاده کند. حالت خودکار هسته‌های سریع را به‌کار می‌گیرد و بقیه را آزاد می‌گذارد؛ حالت حداکثر در دیکتهٔ طولانی ممکن است گوشی را گرم کند. از دیکتهٔ بعدی اعمال می‌شود.",
        "perf_auto": "خودکار (پیشنهادی)",
        "perf_low": "کم‌مصرف — صرفه‌جویی در باتری",
        "perf_balanced": "متعادل",
        "perf_max": "حداکثر — سریع‌ترین، گرمای بیشتر",
        "settings_history_privacy": "تاریخچه و حریم خصوصی",
        "keep_history": "نگهداری تاریخچه",
        "keep_history_note": "متن‌ها فقط روی همین گوشی ذخیره می‌شوند. صدا هرگز ذخیره نمی‌شود.",
        "update_section": "به‌روزرسانی",
        "update_check_toggle": "بررسی به‌روزرسانی هنگام اجرا",
        "update_check_note": "حداکثر هر ۶ ساعت یک بار، یک فایل فرادادهٔ کوچک با HTTPS. هیچ دادهٔ ردیابی، حساب یا شناسه‌ای ارسال نمی‌شود.",
        "update_ios_note": "iOS اجازه نمی‌دهد برنامه‌ای بیرون از اپ‌استور خودش را به‌روز کند، پس آواتایپ فقط می‌تواند خبر نسخهٔ جدید را بدهد و به صفحهٔ پروژه پیوند بزند؛ نمی‌تواند به‌روزرسانی را برایتان دانلود یا نصب کند.",
        "update_available_title": "نسخهٔ %1$s موجود است",
        "update_open_project_page": "باز کردن صفحهٔ پروژه",
        "update_later": "بعداً",
        "update_skip_version": "رد کردن این نسخه",
        "update_check_now": "بررسی حالا",
        "update_checking": "در حال بررسی…",
        "update_up_to_date": "به‌روز هستید (%1$s).",
        "update_check_failed": "بررسی به‌روزرسانی ناموفق بود. شاید آفلاین باشید.",
        "settings_about": "درباره",
        "about_version": "آواتایپ %1$s",
        "about_limits": "هر دیکته حداکثر %1$d ثانیه است. ضبط فقط وقتی برنامه یا کیبورد دیده می‌شود انجام می‌شود؛ با خروج، ضبط ناتمام دور انداخته می‌شود و هیچ سرویس پس‌زمینه‌ای اجرا نمی‌شود.",
        "onboarding_skip": "رد کردن",
        "onboarding_continue": "ادامه",
        "onboarding_back": "بازگشت",
        "onboarding_finish": "شروع با آواتایپ",
        "onboarding_step": "گام %1$d از %2$d",
        "ob_welcome_title": "به آواتایپ خوش آمدید",
        "ob_welcome_body": "تایپ صوتی آفلاین در ۷۳ زبان. صدا هرگز از گوشی خارج نمی‌شود؛ بدون حساب و بدون ابر. راه‌اندازی یک دقیقه طول می‌کشد و هر گام قابل رد کردن است.",
        "ob_ui_lang_title": "زبان برنامه",
        "ob_ui_lang_body": "از سیستم شما تشخیص داده شد. هر وقت خواستید در تنظیمات عوضش کنید.",
        "ob_spoken_title": "به چه زبانی صحبت می‌کنید؟",
        "ob_spoken_body": "فارسی و انگلیسی یک مدل پیشنهادی مشترک دارند. بعداً در بخش مدل‌ها قابل تغییر است.",
        "ob_spoken_browse": "مشاهدهٔ هر ۷۳ زبان",
        "ob_model_title": "دانلود مدل",
        "ob_model_body": "پکیج %1$s ‏%2$s است و %3$s را پوشش می‌دهد. تا تأیید نکنید چیزی دانلود نمی‌شود. بعد از آن دیکته کاملاً آفلاین کار می‌کند.",
        "ob_model_download": "دانلود %1$s",
        "ob_model_later": "فعلاً نه",
        "ob_model_ready": "مدل قبلاً دانلود شده و آفلاین آماده است.",
        "ob_mic_title": "میکروفون",
        "ob_mic_body": "آواتایپ فقط هنگام دیکته در برنامه یا کیبوردش به میکروفون نیاز دارد. صدا روی گوشی پردازش می‌شود و هرگز ذخیره یا ارسال نمی‌شود.",
        "ob_mic_grant": "اجازهٔ میکروفون",
        "ob_mic_granted": "مجوز میکروفون قبلاً داده شده است.",
        "ob_keyboard_title": "کیبورد صوتی",
        "ob_finish_title": "همه‌چیز آماده است",
        "ob_finish_body": "روی «شروع گفتن» بزنید و صحبت کنید. هر چه را رد کردید بعداً در مدل‌ها و تنظیمات کامل می‌شود.",
        "ime_space": "فاصله",
        "ime_backspace": "حذف",
        "ios_batch_note": "دیکتهٔ دسته‌ای: ضبط کنید، متوقف کنید، بعد روی گوشی رونویسی می‌شود. رونویسی زنده وجود ندارد.",
        "ios_keyboard_note": "کیبوردهای iOS به میکروفون دسترسی ندارند؛ ضبط در همین برنامه انجام می‌شود و کیبورد متن آماده را درج می‌کند. کیبورد را در تنظیمات > عمومی > صفحه‌کلید > صفحه‌کلیدها فعال کنید و Allow Full Access را بدهید تا متن مشترک را بخواند.",
        "ios_handoff_ready": "آماده است؛ در کیبورد آواتایپ روی «درج متن» بزنید.",
        "ios_handoff_failed": "متن آماده است اما تحویل به کیبورد ناموفق بود؛ کپی کنید. (%1$s)",
        "ios_mic_denied": "دسترسی میکروفون داده نشد. در تنظیمات > حریم خصوصی و امنیت > میکروفون فعالش کنید.",
        "share_action": "اشتراک‌گذاری",
        "kb_insert": "درج متن آواتایپ",
        "kb_record_in_app": "ضبط در برنامهٔ آواتایپ",
        "kb_no_text": "متنی آماده نیست؛ در برنامهٔ آواتایپ ضبط کنید. (دیکتهٔ دسته‌ای است، نه کیبورد کامل.)",
        "kb_app_group_error": "دسترسی به App Group ممکن نیست؛ Allow Full Access را برای کیبورد آواتایپ فعال کنید. (%1$s)",
        "kb_open_failed": "باز کردن آواتایپ ممکن نشد؛ دستی بازش کنید.",
        "kb_next_keyboard": "کیبورد بعدی",
        "kb_newline": "خط جدید",
        "ob_keyboard_body_ios": "کیبورد آواتایپ را در تنظیمات > عمومی > صفحه‌کلید > صفحه‌کلیدها اضافه کنید و Allow Full Access را بدهید. کیبوردهای iOS میکروفون ندارند؛ اینجا ضبط می‌کنید و از کیبورد درج می‌کنید.",
    ]
    static let ar: [String: String] = [
        "status_finish_first": "أنهِ الإملاء أولًا",
        "app_name": "أفاتايب",
        "tagline": "الكتابة الصوتية دون اتصال — ٧٣ لغة",
        "offline_note": "صوتك لا يغادر هذا الهاتف أبدًا. لا حساب ولا سحابة ولا تتبّع.",
        "tab_home": "الرئيسية",
        "tab_history": "السجل",
        "tab_models": "النماذج",
        "tab_settings": "الإعدادات",
        "status_ready_offline": "جاهز — يعمل دون اتصال تمامًا",
        "status_choose_language": "اختر لغة الإملاء أولًا",
        "status_model_missing": "لم يُنزَّل النموذج بعد",
        "status_downloading_model": "جارٍ تنزيل النموذج المحدد… (لا تتوفر نسبة مئوية)",
        "status_download_failed": "فشل تنزيل النموذج: %1$s",
        "status_download_cancelled": "أُلغي تنزيل النموذج",
        "status_listening": "يستمع… (حتى %1$d ثانية)",
        "status_transcribing": "جارٍ النسخ…",
        "status_live_unavailable_done": "لم يكن النسخ المباشر متاحًا؛ تم النسخ بعد التوقف",
        "status_nothing_heard": "لم يُسمع شيء",
        "status_recording_cancelled": "أُلغي التسجيل — لم يُحفظ شيء",
        "status_error": "خطأ: %1$s",
        "status_mic_denied": "رُفض إذن الميكروفون. فعّله في إعدادات التطبيق للإملاء.",
        "status_timeout": "وصل إلى حد %1$d ثانية؛ جارٍ النسخ…",
        "status_mic_error": "خطأ في الميكروفون: %1$s",
        "mic_start": "ابدأ الإملاء",
        "mic_stop": "إيقاف",
        "mic_cancel": "إلغاء",
        "card_language": "لغة الإملاء",
        "card_model": "حزمة النموذج",
        "card_microphone": "الميكروفون",
        "card_keyboard": "لوحة مفاتيح أفاتايب",
        "value_not_selected": "غير محددة",
        "value_installed": "تم التنزيل",
        "value_not_downloaded": "غير منزّلة",
        "value_downloading": "جارٍ التنزيل…",
        "permission_granted": "مسموح",
        "permission_not_granted": "غير مسموح",
        "action_choose_model": "اختيار اللغة والنموذج",
        "recent_transcript": "أحدث نص",
        "recent_none": "لا شيء بعد — سيظهر أحدث نص هنا.",
        "action_copy": "نسخ",
        "copied": "تم النسخ",
        "history_title": "السجل",
        "history_empty": "لا نصوص بعد. أملِ شيئًا، أو شارك نصًا مع أفاتايب.",
        "history_off_note": "حفظ السجل متوقف، لذا لا تُحفظ النصوص الجديدة. تبقى العناصر الحالية حتى تمسحها.",
        "history_clear": "مسح السجل",
        "history_clear_confirm": "حذف كل النصوص المحفوظة؟ لا يمكن التراجع عن هذا.",
        "action_delete": "حذف",
        "source_dictation": "إملاء",
        "source_keyboard": "لوحة المفاتيح",
        "source_shared": "نص مشترك",
        "models_title": "اللغات وحزم النماذج",
        "models_intro": "لكل لغة نموذج يعمل دون اتصال؛ بعض الحزم تغطي لغات عدة بتنزيل واحد. تختلف جودة التعرف حسب اللغة — الفارسية والإنجليزية في المقدمة.",
        "models_search_hint": "ابحث عن لغة أو حزمة…",
        "models_no_results": "لا لغة تطابق بحثك.",
        "pack_recommended": "موصى بها",
        "action_download": "تنزيل",
        "action_select": "اختيار",
        "action_selected": "محددة",
        "action_cancel_download": "إلغاء التنزيل",
        "download_confirm_title": "تنزيل حزمة النموذج؟",
        "download_confirm_body": "الحزمة %1$s ‏(%2$s) تغطي: %3$s. تُنزَّل مرة واحدة وتُتحقق منها، ثم تعمل دون اتصال تمامًا. صوتك لا يغادر الهاتف أبدًا.",
        "pack_coverage": "النموذج %1$s: %2$s",
        "pack_desc_recommended": "الفارسية والإنجليزية في حزمة واحدة دون اتصال — الخيار الموصى به.",
        "pack_desc_single": "نموذج دون اتصال لإملاء %1$s على هذا الهاتف.",
        "settings_title": "الإعدادات",
        "settings_appearance": "المظهر",
        "theme_pure_black": "أسود خالص",
        "theme_soft_dark": "داكن ناعم",
        "theme_light": "فاتح",
        "theme_system": "النظام",
        "theme_note": "الأسود الخالص هو الافتراضي في أفاتايب. لوحة المفاتيح تتبع هذا الاختيار.",
        "theme_accent": "لون التمييز",
        "accent_violet": "بنفسجي",
        "accent_mint": "نعناعي",
        "accent_blue": "أزرق",
        "accent_amber": "كهرماني",
        "accent_rose": "وردي",
        "accent_white": "أبيض",
        "settings_interface_language": "لغة الواجهة",
        "ui_lang_auto": "تلقائي (%1$s)",
        "ui_lang_note": "يتبع الوضع التلقائي لغة التطبيق أو النظام. الاختيار الصريح هنا يتقدم عليهما.",
        "settings_dictation": "الإملاء",
        "settings_dictation_perf": "أداء الإملاء",
        "settings_dictation_perf_note": "يتحكم في عدد أنوية المعالج التي يستخدمها الإملاء. يستخدم الوضع التلقائي الأنوية السريعة ويترك الباقي حرًا؛ وقد يسخّن الوضع الأقصى الهاتف أثناء الإملاء الطويل. يُطبَّق بدءًا من الإملاء التالي.",
        "perf_auto": "تلقائي (موصى به)",
        "perf_low": "منخفض — يوفّر البطارية",
        "perf_balanced": "متوازن",
        "perf_max": "الأقصى — الأسرع، حرارة أكثر",
        "settings_history_privacy": "السجل والخصوصية",
        "keep_history": "حفظ السجل",
        "keep_history_note": "تُحفظ النصوص على هذا الهاتف فقط. الصوت لا يُحفظ أبدًا.",
        "update_section": "التحديثات",
        "update_check_toggle": "فحص التحديثات عند التشغيل",
        "update_check_note": "مرة كل 6 ساعات كحد أقصى، ملف بيانات وصفية صغير عبر HTTPS. لا تُرسل أي بيانات تتبع أو حساب أو معرّف.",
        "update_ios_note": "لا يسمح iOS لأي تطبيق بتحديث نفسه خارج متجر التطبيقات، لذا يستطيع أفاتايب فقط إخبارك بوجود إصدار جديد والربط بصفحة المشروع — لا يستطيع تنزيل التحديث أو تثبيته نيابة عنك.",
        "update_available_title": "الإصدار %1$s متاح",
        "update_open_project_page": "فتح صفحة المشروع",
        "update_later": "لاحقًا",
        "update_skip_version": "تخطي هذا الإصدار",
        "update_check_now": "الفحص الآن",
        "update_checking": "جارٍ الفحص…",
        "update_up_to_date": "أنت محدّث (%1$s).",
        "update_check_failed": "فشل فحص التحديث. ربما أنت غير متصل.",
        "settings_about": "حول",
        "about_version": "أفاتايب %1$s",
        "about_limits": "يُحدَّد كل إملاء بـ %1$d ثانية. يتم التسجيل فقط أثناء ظهور التطبيق أو اللوحة — المغادرة تلغي التسجيل الجزئي، فلا تعمل أي خدمة في الخلفية.",
        "onboarding_skip": "تخطي",
        "onboarding_continue": "متابعة",
        "onboarding_back": "رجوع",
        "onboarding_finish": "ابدأ استخدام أفاتايب",
        "onboarding_step": "الخطوة %1$d من %2$d",
        "ob_welcome_title": "مرحبًا بك في أفاتايب",
        "ob_welcome_body": "كتابة صوتية دون اتصال بـ ٧٣ لغة. صوتك لا يغادر الهاتف أبدًا — لا حساب ولا سحابة. يستغرق الإعداد دقيقة وكل خطوة قابلة للتخطي.",
        "ob_ui_lang_title": "لغة الواجهة",
        "ob_ui_lang_body": "تم اكتشافها من نظامك. غيّرها في أي وقت من الإعدادات.",
        "ob_spoken_title": "بأي لغة ستتحدث؟",
        "ob_spoken_body": "تتشارك الفارسية والإنجليزية حزمة واحدة موصى بها. يمكنك تغيير هذا لاحقًا في النماذج.",
        "ob_spoken_browse": "تصفح كل اللغات الـ٧٣",
        "ob_model_title": "تنزيل النموذج",
        "ob_model_body": "الحزمة %1$s حجمها %2$s وتغطي %3$s. لا يُنزَّل شيء حتى تؤكد. بعدها يعمل الإملاء دون اتصال تمامًا.",
        "ob_model_download": "تنزيل %1$s",
        "ob_model_later": "ليس الآن",
        "ob_model_ready": "النموذج منزّل من قبل — جاهز دون اتصال.",
        "ob_mic_title": "الميكروفون",
        "ob_mic_body": "يحتاج أفاتايب الميكروفون فقط أثناء الإملاء في التطبيق أو لوحته. يُعالج الصوت على الهاتف ولا يُحفظ أو يُرسل أبدًا.",
        "ob_mic_grant": "السماح بالميكروفون",
        "ob_mic_granted": "الميكروفون مسموح من قبل.",
        "ob_keyboard_title": "لوحة المفاتيح الصوتية",
        "ob_finish_title": "كل شيء جاهز",
        "ob_finish_body": "اضغط «ابدأ الإملاء» وتحدث. ما تخطيته يمكن إكماله لاحقًا في النماذج والإعدادات.",
        "ime_space": "مسافة",
        "ime_backspace": "حذف",
        "ios_batch_note": "إملاء دفعي: سجّل، توقف، ثم يُنسخ على الجهاز. لا نسخ مباشر.",
        "ios_keyboard_note": "لا تستطيع لوحات iOS استخدام الميكروفون، لذا يتم التسجيل في هذا التطبيق وتدرج اللوحة النص الجاهز. فعّل اللوحة في الإعدادات > عام > لوحة المفاتيح، واسمح بالوصول الكامل لقراءة النص المشترك.",
        "ios_handoff_ready": "جاهز — اضغط «إدراج» في لوحة أفاتايب.",
        "ios_handoff_failed": "النص جاهز لكن التسليم إلى اللوحة فشل؛ انسخه بدلًا من ذلك. (%1$s)",
        "ios_mic_denied": "لم يُمنح الوصول إلى الميكروفون. فعّله في الإعدادات > الخصوصية والأمن > الميكروفون.",
        "share_action": "مشاركة",
        "kb_insert": "إدراج نص أفاتايب",
        "kb_record_in_app": "التسجيل في تطبيق أفاتايب",
        "kb_no_text": "لا نص جاهز — سجّل في تطبيق أفاتايب. (إملاء دفعي؛ ليست لوحة كاملة.)",
        "kb_app_group_error": "مجموعة التطبيق غير متاحة — اسمح بالوصول الكامل للوحة أفاتايب. (%1$s)",
        "kb_open_failed": "تعذر فتح أفاتايب؛ افتحه يدويًا.",
        "kb_next_keyboard": "اللوحة التالية",
        "kb_newline": "سطر جديد",
        "ob_keyboard_body_ios": "أضف لوحة أفاتايب في الإعدادات > عام > لوحة المفاتيح واسمح بالوصول الكامل. لوحات iOS لا تستخدم الميكروفون؛ تسجّل هنا وتدرج من اللوحة.",
    ]
}
