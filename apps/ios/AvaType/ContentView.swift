import AVFoundation
import SwiftUI
import UIKit

/// AvaType 0.5.2 design tokens: pure black by default
/// (#000000 / #0A0A0A, violet #A78BFA as a small accent,
/// recording mint #2DD4BF sparingly), soft-dark/light/system
/// modes and a curated accent. Presets/accents live in
/// Shared/Theme.swift so the keyboard extension matches; this
/// struct is the SwiftUI view of the resolved colours. System
/// font, no bundled font.
struct AvaPalette {
    let background: Color
    let surface: Color
    let surfaceContainer: Color
    let surfaceContainerHigh: Color
    let primaryContainer: Color
    let onPrimaryContainer: Color
    let border: Color
    let text: Color
    let muted: Color
    let accent: Color
    let onAccent: Color
    let recording: Color

    init(colors: AvaThemeColors, dark: Bool) {
        func color(_ hex: Int) -> Color {
            Color(uiColor: UIColor(avaHex: hex))
        }
        background = color(colors.bg)
        surface = color(colors.surface)
        surfaceContainer = color(colors.surfaceRaised)
        surfaceContainerHigh = color(
            AvaThemeResolver.mix(colors.surfaceRaised, colors.border, 0.5))
        primaryContainer = color(AvaThemeResolver.mix(
            colors.accent, colors.bg, dark ? 0.78 : 0.86))
        onPrimaryContainer = color(
            dark ? colors.accentStrong : colors.accent)
        border = color(colors.border)
        text = color(colors.text)
        muted = color(colors.textMuted)
        accent = color(colors.accent)
        onAccent = color(colors.onAccent)
        recording = color(colors.recording)
    }
}

/// Spacing / radius / type tokens (brand/tokens.json).
enum AvaTokens {
    static let space1: CGFloat = 4
    static let space2: CGFloat = 8
    static let space3: CGFloat = 12
    static let space4: CGFloat = 16
    static let space5: CGFloat = 24
    static let space6: CGFloat = 32
    static let radiusSm: CGFloat = 12
    static let radiusMd: CGFloat = 16
    static let radiusLg: CGFloat = 20
    static let radiusXl: CGFloat = 28
    static let touchMin: CGFloat = 44
    static let touchPrimary: CGFloat = 56
}

/// The voiceprint waveform motif: drawn bars, no image asset.
struct WaveformView: View {
    let palette: AvaPalette
    private let heights: [CGFloat] = [
        0.22, 0.34, 0.28, 0.46, 0.38, 0.62, 0.5, 0.78, 0.64, 0.9,
        1, 0.82, 0.58, 0.72, 0.44, 0.56, 0.36, 0.48, 0.3, 0.4, 0.24,
    ]
    var body: some View {
        HStack(alignment: .center, spacing: 3) {
            ForEach(Array(heights.enumerated()), id: \.offset) { index, height in
                Capsule()
                    .fill(index == heights.count / 2
                        ? palette.recording : palette.accent)
                    .opacity(0.45 + 0.55 * height)
                    .frame(width: 4, height: max(4, 40 * height))
            }
        }
        .frame(height: 44)
        .accessibilityHidden(true)
    }
}

/// Containing app, AvaType 0.4.0: voice-first Home, History,
/// Models, Settings, plus skippable onboarding for new users.
///
/// Batch dictation only: record here (iOS keyboard extensions
/// cannot access the microphone), stop, then the complete
/// recording is transcribed on-device and handed to the keyboard
/// through the App Group, with copy/share as fallback. No live
/// transcription is claimed. There is no default dictation
/// language, and model downloads start only after an explicit
/// confirm showing pack, size and covered languages.
struct ContentView: View {
    @Environment(\.colorScheme) private var colorScheme
    @State private var uiLanguage =
        InterfaceLanguage.currentResolution().language
    @State private var themeMode = AppPrefs.themeMode
    @State private var accentId = AppPrefs.accentId
    @State private var perfMode = AppPrefs.dictationPerfMode
    @State private var selectedTab = 0
    @State private var status = ""
    @State private var text = ""
    @State private var recording = false
    /// "" means "not chosen yet"; never silently defaulted.
    @State private var lang = AvaTypeBridge.selectionOrNil()?.language ?? ""
    @State private var modelReady = false
    @State private var ensuringModel = false
    @State private var ensureGeneration = 0
    @State private var finishingRecording = false
    @State private var showOnboarding = AppPrefs.shouldShowOnboarding
    @State private var onboardingStep = 0
    @State private var onboardingLang = ""
    @State private var history: [HistoryEntry] = HistoryStore.entries()
    @State private var keepHistory = HistoryStore.keepHistory
    @State private var search = ""
    @State private var pendingDownload: DictationLanguage?
    @State private var installedPacks: Set<String> = []
    // Update notice (0.5.6): main-app only, notice + link.
    // The keyboard extension does no network checks.
    @State private var updateNotice: UpdateChecker.AvailableUpdate?
    @State private var updateCheckEnabled = UpdateChecker.isEnabled
    @State private var updateCheckStatus = ""
    @Environment(\.openURL) private var openURL

    private let recorder = AudioRecorder()

    private var resolvedTheme: (colors: AvaThemeColors, dark: Bool) {
        AvaThemeResolver.resolve(
            mode: themeMode, accentId: accentId,
            systemDark: colorScheme == .dark)
    }
    private var palette: AvaPalette {
        let resolved = resolvedTheme
        return AvaPalette(colors: resolved.colors, dark: resolved.dark)
    }
    private var isRtl: Bool { uiLanguage == "fa" || uiLanguage == "ar" }
    private func t(_ key: String) -> String { Strings.t(key, uiLanguage) }
    private func tf(_ key: String, _ args: [String]) -> String {
        Strings.format(key, uiLanguage, args)
    }

    var body: some View {
        TabView(selection: $selectedTab) {
            homeTab
                .tabItem { Text(t("tab_home")) }
                .tag(0)
            historyTab
                .tabItem { Text(t("tab_history")) }
                .tag(1)
            modelsTab
                .tabItem { Text(t("tab_models")) }
                .tag(2)
            settingsTab
                .tabItem { Text(t("tab_settings")) }
                .tag(3)
        }
        .tint(palette.accent)
        .foregroundStyle(palette.text)
        .background(palette.background.ignoresSafeArea())
        .environment(\.layoutDirection, isRtl ? .rightToLeft : .leftToRight)
        .preferredColorScheme(
            themeMode == .system ? nil
                : (resolvedTheme.dark ? .dark : .light))
        .fullScreenCover(isPresented: $showOnboarding) {
            onboardingView
        }
        .alert(
            t("download_confirm_title"),
            isPresented: Binding(
                get: { pendingDownload != nil },
                set: { if !$0 { pendingDownload = nil } })
        ) {
            Button(t("action_download")) {
                if let language = pendingDownload {
                    selectLanguage(language, downloadConfirmed: true)
                }
                pendingDownload = nil
            }
            Button(t("mic_cancel"), role: .cancel) { pendingDownload = nil }
        } message: {
            if let language = pendingDownload {
                // Only reached when no covering pack is installed,
                // so the resolved pack is the smallest covering one.
                let pack = resolvedPack(language)
                Text(tf("download_confirm_body", [
                    pack,
                    ModelPacks.sizeLabel(pack) ?? "?",
                    ModelPacks.packLanguages(pack)
                        .map { ModelPacks.isolate($0.native, rtl: $0.rtl) }
                        .joined(separator: ", "),
                ]))
            }
        }
        .task {
            text = history.first?.text ?? ""
            refreshInstalledPacks()
            checkModelReady()
            status = homeStatusText()
            // Throttled, opt-out, silent on failure; never blocks
            // dictation. Notice + project-page link only (iOS
            // cannot self-update outside the App Store).
            updateNotice = await UpdateChecker.checkOnLaunch()
        }
        .overlay(alignment: .top) {
            if let update = updateNotice {
                updateBanner(update)
                    .padding(.horizontal, 12)
                    .padding(.top, 8)
            }
        }
        .onDisappear {
            if recording {
                recorder.cancel()
                recording = false
            }
        }
    }

    // -- Shared pieces -------------------------------------------------

    private func card<Content: View>(
        @ViewBuilder content: () -> Content
    ) -> some View {
        VStack(alignment: .leading, spacing: 8) { content() }
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(16)
            .background(
                palette.surface,
                in: RoundedRectangle(cornerRadius: 18))
            .overlay(
                RoundedRectangle(cornerRadius: 18)
                    .stroke(palette.border))
    }

    private func stateRow(_ label: String, _ value: String) -> some View {
        HStack {
            Text(label).foregroundStyle(palette.muted)
            Spacer()
            Text(value).multilineTextAlignment(.trailing)
        }
        .frame(minHeight: 44)
    }

    private func pillButton(
        _ label: String, filled: Bool, action: @escaping () -> Void
    ) -> some View {
        Button(action: action) {
            Text(label)
                .frame(maxWidth: .infinity, minHeight: 48)
        }
        .buttonStyle(.plain)
        .foregroundStyle(filled ? palette.onAccent : palette.text)
        .background(
            filled ? palette.accent : palette.surface,
            in: Capsule())
        .overlay(Capsule().stroke(filled ? palette.accent : palette.border))
    }

    private func optionRow(
        _ label: String, selected: Bool, action: @escaping () -> Void
    ) -> some View {
        Button(action: action) {
            HStack {
                if selected { Text("✓").foregroundStyle(palette.accent) }
                Text(label)
                Spacer()
            }
            .frame(maxWidth: .infinity, minHeight: 48)
            .padding(.horizontal, 16)
        }
        .buttonStyle(.plain)
        .foregroundStyle(palette.text)
        .background(palette.surface, in: Capsule())
        .overlay(Capsule().stroke(
            selected ? palette.accent : palette.border,
            lineWidth: selected ? 2 : 1))
    }

    private func homeStatusText() -> String {
        if recording {
            return tf("status_listening", ["\(AudioRecorder.maxSeconds)"])
        }
        if finishingRecording { return t("status_transcribing") }
        if lang.isEmpty { return t("status_choose_language") }
        if ensuringModel { return t("status_downloading_model") }
        if !modelReady { return t("status_model_missing") }
        return t("status_ready_offline")
    }

    private var selectedLanguage: DictationLanguage? {
        allLanguages.first { $0.code == lang }
    }

    /// Pack that would serve `language` right now: the stored
    /// pack when it covers the language and is installed, else
    /// the smallest installed covering pack, else the smallest
    /// covering pack (the download choice). Labels, sizes and
    /// coverage always describe this pack, never a pinned one.
    private func resolvedPack(_ language: DictationLanguage) -> String {
        ModelPacks.resolvePack(
            language, installed: installedPacks,
            currentPack: AvaTypeBridge.selectedPack) ?? language.pack
    }

    private var micGranted: Bool {
        AVAudioApplication.shared.recordPermission == .granted
    }

    // -- Home ------------------------------------------------------------

    private var homeTab: some View {
        ScrollView {
            VStack(spacing: 16) {
                WaveformView(palette: palette)
                Text(t("app_name")).font(.title.bold())
                Text(t("tagline")).foregroundStyle(palette.muted)
                Text(t("ios_batch_note"))
                    .font(.footnote)
                    .foregroundStyle(palette.muted)
                    .multilineTextAlignment(.center)
                Text(status)
                    .font(.subheadline)
                    .multilineTextAlignment(.center)
                    .accessibilityAddTraits(.updatesFrequently)

                card {
                    stateRow(
                        t("card_language"),
                        selectedLanguage.map { ModelPacks.title($0) }
                            ?? t("value_not_selected"))
                    stateRow(
                        t("card_model"),
                        selectedLanguage.map {
                            "\(resolvedPack($0)) · " + t(modelReady
                                ? "value_installed"
                                : "value_not_downloaded")
                        } ?? t("value_not_selected"))
                    stateRow(
                        t("card_microphone"),
                        t(micGranted
                            ? "permission_granted"
                            : "permission_not_granted"))
                    if lang.isEmpty {
                        pillButton(t("action_choose_model"), filled: false) {
                            selectedTab = 2
                        }
                    } else if !modelReady && !ensuringModel,
                              let language = selectedLanguage {
                        pillButton(
                            t("action_download") + " · "
                                + (ModelPacks.sizeLabel(resolvedPack(language))
                                    ?? resolvedPack(language)),
                            filled: false
                        ) { pendingDownload = language }
                    }
                    if ensuringModel {
                        pillButton(t("action_cancel_download"), filled: false) {
                            AvaTypeBridge.requestCancelDownload()
                        }
                    }
                }

                Button {
                    toggleRecording()
                } label: {
                    Text(recording ? t("mic_stop") : t("mic_start"))
                        .font(.title3.bold())
                        .frame(maxWidth: .infinity, minHeight: 64)
                }
                .buttonStyle(.plain)
                .foregroundStyle(palette.onAccent)
                .background(
                    recording ? palette.recording : palette.accent,
                    in: Capsule())
                .disabled((lang.isEmpty || !modelReady) && !recording)

                if recording {
                    pillButton(t("mic_cancel"), filled: false) {
                        recorder.cancel()
                        recording = false
                        status = t("status_recording_cancelled")
                    }
                }

                card {
                    Text(t("recent_transcript"))
                        .font(.caption)
                        .foregroundStyle(palette.muted)
                    Text(text.isEmpty ? t("recent_none") : text)
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .foregroundStyle(
                            text.isEmpty ? palette.muted : palette.text)
                    if !text.isEmpty {
                        HStack(spacing: 12) {
                            pillButton(t("action_copy"), filled: false) {
                                UIPasteboard.general.string = text
                                status = t("copied")
                            }
                            ShareLink(item: text) {
                                Text(t("share_action"))
                                    .frame(maxWidth: .infinity, minHeight: 48)
                            }
                            .foregroundStyle(palette.text)
                            .background(palette.surface, in: Capsule())
                            .overlay(Capsule().stroke(palette.border))
                        }
                    }
                }
                Text(t("ios_keyboard_note"))
                    .font(.footnote)
                    .foregroundStyle(palette.muted)
                    .multilineTextAlignment(.center)
                Text(t("offline_note"))
                    .font(.footnote)
                    .foregroundStyle(palette.muted)
                    .multilineTextAlignment(.center)
            }
            .padding()
        }
        .background(palette.background)
    }

    // -- History -----------------------------------------------------------

    private var historyTab: some View {
        ScrollView {
            VStack(spacing: 12) {
                Text(t("history_title"))
                    .font(.title2.bold())
                    .frame(maxWidth: .infinity, alignment: .leading)
                if !keepHistory {
                    Text(t("history_off_note"))
                        .foregroundStyle(palette.muted)
                        .frame(maxWidth: .infinity, alignment: .leading)
                }
                if history.isEmpty {
                    card {
                        WaveformView(palette: palette)
                        Text(t("history_empty"))
                            .foregroundStyle(palette.muted)
                            .multilineTextAlignment(.center)
                            .frame(maxWidth: .infinity)
                    }
                }
                ForEach(history) { entry in
                    card {
                        Text(entry.text)
                            .frame(maxWidth: .infinity, alignment: .leading)
                        Text(historyMeta(entry))
                            .font(.caption)
                            .foregroundStyle(palette.muted)
                        HStack(spacing: 12) {
                            pillButton(t("action_copy"), filled: false) {
                                UIPasteboard.general.string = entry.text
                                status = t("copied")
                            }
                            pillButton(t("action_delete"), filled: false) {
                                HistoryStore.remove(entry)
                                history = HistoryStore.entries()
                            }
                        }
                    }
                }
                if !history.isEmpty {
                    pillButton(t("history_clear"), filled: false) {
                        HistoryStore.clear()
                        history = []
                        text = ""
                    }
                }
            }
            .padding()
        }
        .background(palette.background)
        .onAppear { history = HistoryStore.entries() }
    }

    private func historyMeta(_ entry: HistoryEntry) -> String {
        let date = Date(
            timeIntervalSince1970: Double(entry.timestampMillis) / 1000)
        let formatter = DateFormatter()
        formatter.locale = Locale(identifier: uiLanguage)
        formatter.dateStyle = .short
        formatter.timeStyle = .short
        let source = t("source_\(entry.source.rawValue)")
        let language = entry.language.flatMap { code in
            allLanguages.first { $0.code == code }?.native
        }
        return [formatter.string(from: date), source, language]
            .compactMap { $0 }
            .joined(separator: " · ")
    }

    // -- Models --------------------------------------------------------------

    private var orderedLanguages: [DictationLanguage] {
        let query = search.trimmingCharacters(in: .whitespaces)
            .lowercased()
        return allLanguages.sorted {
            let aRecommended = $0.packs.contains(ModelPacks.recommendedPack)
            let bRecommended = $1.packs.contains(ModelPacks.recommendedPack)
            if aRecommended != bRecommended { return aRecommended }
            if ($0.code == "fa") != ($1.code == "fa") {
                return $0.code == "fa"
            }
            return $0.english < $1.english
        }.filter { language in
            query.isEmpty
                || language.english.lowercased().contains(query)
                || language.native.lowercased().contains(query)
                || language.code.contains(query)
                || language.packs.contains { $0.contains(query) }
        }
    }

    private var modelsTab: some View {
        ScrollView {
            VStack(spacing: 12) {
                Text(t("models_title"))
                    .font(.title2.bold())
                    .frame(maxWidth: .infinity, alignment: .leading)
                Text(t("models_intro"))
                    .font(.subheadline)
                    .foregroundStyle(palette.muted)
                    .frame(maxWidth: .infinity, alignment: .leading)
                if ensuringModel {
                    Text(status).font(.subheadline)
                    pillButton(t("action_cancel_download"), filled: false) {
                        AvaTypeBridge.requestCancelDownload()
                    }
                }
                TextField(t("models_search_hint"), text: $search)
                    .textFieldStyle(.plain)
                    .padding(14)
                    .frame(minHeight: 52)
                    .background(
                        palette.surface,
                        in: RoundedRectangle(cornerRadius: 16))
                    .overlay(
                        RoundedRectangle(cornerRadius: 16)
                            .stroke(palette.border))
                if orderedLanguages.isEmpty {
                    Text(t("models_no_results"))
                        .foregroundStyle(palette.muted)
                        .padding(.top, 20)
                }
                ForEach(orderedLanguages) { language in
                    modelRow(language)
                }
            }
            .padding()
        }
        .background(palette.background)
        .onAppear { refreshInstalledPacks() }
    }

    private func modelRow(_ language: DictationLanguage) -> some View {
        // Available when ANY covering pack is installed; the
        // download action appears only when none is.
        let installed = ModelPacks.isLanguageAvailable(
            language, installed: installedPacks)
        let pack = resolvedPack(language)
        let selected = language.code == lang
        return card {
            HStack(alignment: .center, spacing: 12) {
                VStack(alignment: .leading, spacing: 4) {
                    Text(ModelPacks.title(language)).font(.headline)
                    if pack == ModelPacks.recommendedPack {
                        Text(t("pack_recommended"))
                            .font(.caption)
                            .foregroundStyle(palette.accent)
                    }
                    Text(
                        t(installed
                            ? "value_installed"
                            : "value_not_downloaded")
                            + (ModelPacks.sizeLabel(pack)
                                .map { " · \($0)" } ?? ""))
                        .font(.subheadline)
                        .foregroundStyle(palette.muted)
                    Text(ModelPacks.coverageLabel(
                        language, pack: pack, uiLanguage: uiLanguage))
                        .font(.caption)
                        .foregroundStyle(palette.muted)
                    Text(ModelPacks.description(
                        language, pack: pack, uiLanguage: uiLanguage))
                        .font(.caption)
                        .foregroundStyle(palette.muted)
                }
                Spacer()
                Button {
                    if installed {
                        selectLanguage(language, downloadConfirmed: false)
                    } else {
                        pendingDownload = language
                    }
                } label: {
                    Text(t(selected && installed
                        ? "action_selected"
                        : (installed ? "action_select" : "action_download")))
                        .frame(minWidth: 92, minHeight: 44)
                }
                .buttonStyle(.plain)
                .foregroundStyle(
                    selected && installed ? palette.accent : palette.onAccent)
                .background(
                    selected && installed ? palette.surface : palette.accent,
                    in: Capsule())
                .overlay(Capsule().stroke(
                    selected && installed ? palette.accent : palette.accent))
                .disabled(selected && installed)
            }
        }
    }

    private func refreshInstalledPacks() {
        // Scan every known pack (all 38), not only each
        // language's smallest covering pack: a pack like "fa"
        // or "en-km" must be found so overlapping languages
        // (fa, en, bn) report available from any covering pack,
        // and availability recomputes if a pack is deleted.
        let packs = ModelPacks.allPackIds
        Task.detached {
            let found = packs.filter { AvaTypeBridge.isPackInstalled($0) }
            await MainActor.run { installedPacks = Set(found) }
        }
    }

    private func selectLanguage(
        _ language: DictationLanguage, downloadConfirmed: Bool
    ) {
        guard !recording, !finishingRecording else {
            status = t("status_finish_first")
            return
        }
        do {
            try AvaTypeBridge.setLanguage(language.code)
            lang = language.code
            ensureGeneration += 1
            checkModelReady()
            status = homeStatusText()
            if downloadConfirmed && !modelReady {
                Task { await ensureModel() }
            }
        } catch {
            status = tf("status_error", [error.localizedDescription])
        }
    }

    private func checkModelReady() {
        // isModelInstalled resolves through any installed
        // covering pack, so this stays true if the stored pack
        // was deleted but another covering pack remains.
        modelReady = (try? AvaTypeBridge.isModelInstalled()) ?? false
        if modelReady, let pack = AvaTypeBridge.selectedPack {
            installedPacks.insert(pack)
        }
    }

    /// Download only after explicit confirm; progress is real
    /// byte progress from the core callback on iOS.
    private func ensureModel() async {
        guard !lang.isEmpty, !ensuringModel else { return }
        checkModelReady()
        if modelReady {
            status = t("status_ready_offline")
            return
        }
        ensuringModel = true
        let generation = ensureGeneration
        let chosen = lang
        status = t("status_downloading_model")
        let result: Result<Void, Error> = await Task.detached {
            do {
                try AvaTypeBridge.ensureModel { downloaded, total in
                    guard total > 0 else { return }
                    let percent = Int(downloaded * 100 / total)
                    Task { @MainActor in
                        if generation == ensureGeneration {
                            status = "\(percent)%"
                        }
                    }
                }
                return .success(())
            } catch {
                return .failure(error)
            }
        }.value
        ensuringModel = false
        checkModelReady()
        refreshInstalledPacks()
        if generation != ensureGeneration || chosen != lang {
            // Selection changed mid-download; the new pack needs
            // its own explicit confirm, never an auto-download.
            status = homeStatusText()
            return
        }
        switch result {
        case .success:
            status = t("status_ready_offline")
        case .failure(let error):
            if let avaError = error as? AvaTypeError,
               avaError.code == 9 {
                status = t("status_download_cancelled")
            } else {
                status = tf(
                    "status_download_failed", [error.localizedDescription])
            }
        }
    }

    // -- Update notice ---------------------------------------------------------

    private func updateBanner(
        _ update: UpdateChecker.AvailableUpdate
    ) -> some View {
        card {
            Text(tf("update_available_title", [update.version]))
                .font(.headline)
            if !update.notes.isEmpty {
                Text(update.notes)
                    .font(.caption)
                    .foregroundStyle(palette.muted)
                    .lineLimit(4)
            }
            Text(t("update_ios_note"))
                .font(.caption)
                .foregroundStyle(palette.muted)
            pillButton(t("update_open_project_page"), filled: true) {
                openURL(UpdateChecker.projectPageURL)
            }
            HStack(spacing: 10) {
                pillButton(t("update_later"), filled: false) {
                    updateNotice = nil
                }
                pillButton(t("update_skip_version"), filled: false) {
                    UpdateChecker.skippedVersion = update.version
                    updateNotice = nil
                }
            }
        }
        .shadow(radius: 12)
    }

    private func checkForUpdatesNow() {
        updateCheckStatus = t("update_checking")
        Task {
            switch await UpdateChecker.checkNow() {
            case .upToDate:
                updateCheckStatus = tf(
                    "update_up_to_date", [UpdateChecker.currentVersion])
            case .available(let update):
                updateNotice = update
                updateCheckStatus = tf(
                    "update_available_title", [update.version])
            case .failed:
                updateCheckStatus = t("update_check_failed")
            }
        }
    }

    // -- Settings --------------------------------------------------------------
    // Sections mirror desktop where they apply; only working
    // options are shown.

    private var settingsTab: some View {
        ScrollView {
            VStack(spacing: 12) {
                Text(t("settings_title"))
                    .font(.title2.bold())
                    .frame(maxWidth: .infinity, alignment: .leading)

                card {
                    Text(t("settings_appearance")).font(.headline)
                    optionRow(
                        t("theme_pure_black"),
                        selected: themeMode == .pureBlack
                    ) { setTheme(.pureBlack) }
                    optionRow(
                        t("theme_soft_dark"),
                        selected: themeMode == .softDark
                    ) { setTheme(.softDark) }
                    optionRow(t("theme_light"), selected: themeMode == .light) {
                        setTheme(.light)
                    }
                    optionRow(t("theme_system"), selected: themeMode == .system) {
                        setTheme(.system)
                    }
                    Text(t("theme_note"))
                        .font(.caption)
                        .foregroundStyle(palette.muted)
                    Text(t("theme_accent")).font(.headline)
                    HStack(spacing: 10) {
                        ForEach(AvaAccents.all, id: \.id) { accent in
                            Button {
                                accentId = accent.id
                                AppPrefs.accentId = accent.id
                            } label: {
                                Circle()
                                    .fill(Color(uiColor: UIColor(avaHex:
                                        resolvedTheme.dark
                                            ? accent.darkHex
                                            : accent.lightHex)))
                                    .frame(width: 36, height: 36)
                                    .overlay(
                                        Circle().stroke(
                                            accentId == accent.id
                                                ? palette.text
                                                : palette.border,
                                            lineWidth: accentId == accent.id
                                                ? 3 : 1))
                                    .frame(width: 48, height: 48)
                            }
                            .accessibilityLabel(Text(t("accent_\(accent.id)")))
                        }
                    }
                }

                card {
                    Text(t("settings_interface_language")).font(.headline)
                    let explicit = AppPrefs.explicitUiLanguage
                    optionRow(
                        tf("ui_lang_auto", [nativeUiName(uiLanguage)]),
                        selected: explicit == nil
                    ) { setUiLanguage(nil) }
                    ForEach(InterfaceLanguage.supported, id: \.self) { code in
                        optionRow(
                            nativeUiName(code), selected: explicit == code
                        ) { setUiLanguage(code) }
                    }
                    Text(t("ui_lang_note"))
                        .font(.caption)
                        .foregroundStyle(palette.muted)
                }

                card {
                    Text(t("settings_dictation")).font(.headline)
                    stateRow(
                        t("card_language"),
                        selectedLanguage.map { ModelPacks.title($0) }
                            ?? t("value_not_selected"))
                    Text(t("ios_keyboard_note"))
                        .font(.subheadline)
                        .foregroundStyle(palette.muted)
                    pillButton(t("action_choose_model"), filled: false) {
                        selectedTab = 2
                    }
                    Text(t("settings_dictation_perf")).font(.headline)
                    ForEach(DictationPerfMode.allCases, id: \.self) { mode in
                        optionRow(
                            t("perf_\(mode.rawValue)"),
                            selected: perfMode == mode
                        ) {
                            perfMode = mode
                            AppPrefs.dictationPerfMode = mode
                        }
                    }
                    Text(t("settings_dictation_perf_note"))
                        .font(.caption)
                        .foregroundStyle(palette.muted)
                }

                card {
                    Text(t("settings_history_privacy")).font(.headline)
                    Toggle(t("keep_history"), isOn: $keepHistory)
                        .frame(minHeight: 48)
                        .onChange(of: keepHistory) { _, value in
                            HistoryStore.keepHistory = value
                        }
                    Text(t("keep_history_note"))
                        .font(.caption)
                        .foregroundStyle(palette.muted)
                    Text(t("offline_note"))
                        .font(.caption)
                        .foregroundStyle(palette.muted)
                    pillButton(t("history_clear"), filled: false) {
                        HistoryStore.clear()
                        history = []
                        text = ""
                    }
                }

                card {
                    Text(t("update_section")).font(.headline)
                    Toggle(
                        t("update_check_toggle"),
                        isOn: $updateCheckEnabled
                    )
                    .frame(minHeight: 48)
                    .onChange(of: updateCheckEnabled) { _, value in
                        UpdateChecker.isEnabled = value
                    }
                    Text(t("update_check_note"))
                        .font(.caption)
                        .foregroundStyle(palette.muted)
                    Text(t("update_ios_note"))
                        .font(.caption)
                        .foregroundStyle(palette.muted)
                    pillButton(t("update_check_now"), filled: false) {
                        checkForUpdatesNow()
                    }
                    if !updateCheckStatus.isEmpty {
                        Text(updateCheckStatus)
                            .font(.caption)
                            .foregroundStyle(palette.muted)
                    }
                }

                card {
                    Text(t("settings_about")).font(.headline)
                    let version = Bundle.main.object(
                        forInfoDictionaryKey: "CFBundleShortVersionString")
                        as? String ?? ""
                    Text(tf("about_version", [version]))
                        .foregroundStyle(palette.muted)
                    Text(tf("about_limits", ["\(AudioRecorder.maxSeconds)"]))
                        .font(.caption)
                        .foregroundStyle(palette.muted)
                }
            }
            .padding()
        }
        .background(palette.background)
    }

    private func nativeUiName(_ code: String) -> String {
        switch code {
        case "fa": return "فارسی"
        case "ar": return "العربية"
        default: return "English"
        }
    }

    private func setTheme(_ mode: ThemeMode) {
        themeMode = mode
        AppPrefs.themeMode = mode
    }

    private func setUiLanguage(_ code: String?) {
        AppPrefs.explicitUiLanguage = code
        uiLanguage = InterfaceLanguage.currentResolution().language
    }

    // -- Onboarding --------------------------------------------------------------
    // Skippable at every step, adaptive, never forced on
    // returning users. iOS cannot detect whether its keyboard is
    // enabled, so that step is instructions only — stated plainly.

    private var onboardingView: some View {
        ScrollView {
            VStack(spacing: 16) {
                HStack {
                    Text(tf("onboarding_step", [
                        "\(onboardingStep + 1)", "7",
                    ]))
                    .font(.caption)
                    .foregroundStyle(palette.muted)
                    Spacer()
                    Button(t("onboarding_skip")) { finishOnboarding(tab: 0) }
                        .frame(minWidth: 72, minHeight: 44)
                }
                WaveformView(palette: palette)
                onboardingStepView
                HStack(spacing: 12) {
                    if onboardingStep > 0 {
                        pillButton(t("onboarding_back"), filled: false) {
                            onboardingStep -= 1
                        }
                    }
                    pillButton(
                        t(onboardingStep == 6
                            ? "onboarding_finish"
                            : "onboarding_continue"),
                        filled: true
                    ) {
                        if onboardingStep == 6 {
                            finishOnboarding(tab: 0)
                        } else {
                            if onboardingStep == 2, !onboardingLang.isEmpty,
                               let language = allLanguages.first(where: {
                                   $0.code == onboardingLang
                               }) {
                                selectLanguage(
                                    language, downloadConfirmed: false)
                            }
                            onboardingStep += 1
                        }
                    }
                }
            }
            .padding()
        }
        .background(palette.background)
        .foregroundStyle(palette.text)
        .environment(\.layoutDirection, isRtl ? .rightToLeft : .leftToRight)
        .preferredColorScheme(
            themeMode == .system ? nil
                : (resolvedTheme.dark ? .dark : .light))
    }

    @ViewBuilder
    private var onboardingStepView: some View {
        switch onboardingStep {
        case 0:
            VStack(alignment: .leading, spacing: 10) {
                Text(t("ob_welcome_title")).font(.title2.bold())
                Text(t("ob_welcome_body"))
            }
            .frame(maxWidth: .infinity, alignment: .leading)
        case 1:
            VStack(spacing: 10) {
                Text(t("ob_ui_lang_title"))
                    .font(.title2.bold())
                    .frame(maxWidth: .infinity, alignment: .leading)
                Text(t("ob_ui_lang_body"))
                    .foregroundStyle(palette.muted)
                    .frame(maxWidth: .infinity, alignment: .leading)
                let explicit = AppPrefs.explicitUiLanguage
                optionRow(
                    tf("ui_lang_auto", [nativeUiName(uiLanguage)]),
                    selected: explicit == nil
                ) { setUiLanguage(nil) }
                ForEach(InterfaceLanguage.supported, id: \.self) { code in
                    optionRow(nativeUiName(code), selected: explicit == code) {
                        setUiLanguage(code)
                    }
                }
            }
        case 2:
            VStack(spacing: 10) {
                Text(t("ob_spoken_title"))
                    .font(.title2.bold())
                    .frame(maxWidth: .infinity, alignment: .leading)
                Text(t("ob_spoken_body"))
                    .foregroundStyle(palette.muted)
                    .frame(maxWidth: .infinity, alignment: .leading)
                ForEach(["fa", "en", "ar"], id: \.self) { code in
                    if let language = allLanguages.first(where: {
                        $0.code == code
                    }) {
                        optionRow(
                            ModelPacks.title(language),
                            selected: onboardingLang == code || lang == code
                        ) { onboardingLang = code }
                    }
                }
                pillButton(t("ob_spoken_browse"), filled: false) {
                    finishOnboarding(tab: 2)
                }
            }
        case 3:
            onboardingModelStep
        case 4:
            VStack(alignment: .leading, spacing: 10) {
                Text(t("ob_mic_title")).font(.title2.bold())
                Text(t("ob_mic_body"))
                if micGranted {
                    Text(t("ob_mic_granted"))
                } else {
                    pillButton(t("ob_mic_grant"), filled: true) {
                        AVAudioApplication.requestRecordPermission { _ in }
                    }
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
        case 5:
            VStack(alignment: .leading, spacing: 10) {
                Text(t("ob_keyboard_title")).font(.title2.bold())
                Text(t("ob_keyboard_body_ios"))
            }
            .frame(maxWidth: .infinity, alignment: .leading)
        default:
            VStack(alignment: .leading, spacing: 10) {
                Text(t("ob_finish_title")).font(.title2.bold())
                Text(t("ob_finish_body"))
            }
            .frame(maxWidth: .infinity, alignment: .leading)
        }
    }

    @ViewBuilder
    private var onboardingModelStep: some View {
        let code = onboardingLang.isEmpty ? lang : onboardingLang
        let language = allLanguages.first { $0.code == code }
        VStack(alignment: .leading, spacing: 10) {
            Text(t("ob_model_title")).font(.title2.bold())
            if let language {
                let pack = resolvedPack(language)
                Text(tf("ob_model_body", [
                    pack,
                    ModelPacks.sizeLabel(pack) ?? "?",
                    ModelPacks.packLanguages(pack)
                        .map { ModelPacks.isolate($0.native, rtl: $0.rtl) }
                        .joined(separator: ", "),
                ]))
                if ensuringModel {
                    Text(status)
                } else if ModelPacks.isLanguageAvailable(
                            language, installed: installedPacks)
                            || (modelReady && lang == language.code) {
                    Text(t("ob_model_ready"))
                } else {
                    // The button is the explicit confirm: pack,
                    // size and coverage are on screen above it.
                    pillButton(
                        tf("ob_model_download", [
                            ModelPacks.sizeLabel(pack) ?? pack,
                        ]),
                        filled: true
                    ) {
                        selectLanguage(language, downloadConfirmed: true)
                    }
                    Text(t("ob_model_later"))
                        .font(.caption)
                        .foregroundStyle(palette.muted)
                        .frame(maxWidth: .infinity, alignment: .center)
                }
            } else {
                Text(t("status_choose_language"))
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }

    private func finishOnboarding(tab: Int) {
        AppPrefs.onboardingDone = true
        showOnboarding = false
        selectedTab = tab
        status = homeStatusText()
    }

    // -- Dictation --------------------------------------------------------------

    private func toggleRecording() {
        if recording {
            finishRecording()
            return
        }
        guard !lang.isEmpty else {
            status = t("status_choose_language")
            selectedTab = 2
            return
        }
        guard modelReady else {
            status = t("status_model_missing")
            return
        }
        AVAudioApplication.requestRecordPermission { granted in
            DispatchQueue.main.async {
                guard granted else {
                    status = t("ios_mic_denied")
                    return
                }
                do {
                    try recorder.start(
                        onTimeout: {
                            DispatchQueue.main.async {
                                status = tf("status_timeout", [
                                    "\(AudioRecorder.maxSeconds)",
                                ])
                                finishRecording()
                            }
                        },
                        onError: { message in
                            DispatchQueue.main.async {
                                status = tf("status_mic_error", [message])
                                recording = false
                            }
                        })
                    recording = true
                    status = tf("status_listening", [
                        "\(AudioRecorder.maxSeconds)",
                    ])
                } catch {
                    status = tf(
                        "status_mic_error", [error.localizedDescription])
                }
            }
        }
    }

    private func finishRecording() {
        guard recording, !finishingRecording else { return }
        finishingRecording = true
        recording = false
        status = t("status_transcribing")
        let samples = recorder.stop()
        let chosenLang = lang
        Task.detached {
            do {
                let result = try AvaTypeBridge.transcribe(
                    samples: samples, lang: chosenLang)
                await MainActor.run {
                    if result.isEmpty {
                        status = t("status_nothing_heard")
                    } else {
                        text = result
                        HistoryStore.add(HistoryEntry(
                            text: result,
                            language: chosenLang,
                            timestampMillis: Int64(
                                Date().timeIntervalSince1970 * 1000),
                            source: .dictation))
                        history = HistoryStore.entries()
                        do {
                            try AvaTypeBridge.storePendingText(result)
                            status = t("ios_handoff_ready")
                        } catch {
                            // Text stays on screen for copy/share;
                            // never claim the keyboard has it.
                            status = tf("ios_handoff_failed", [
                                error.localizedDescription,
                            ])
                        }
                    }
                    finishingRecording = false
                }
            } catch {
                await MainActor.run {
                    status = tf("status_error", [error.localizedDescription])
                    finishingRecording = false
                }
            }
        }
    }
}

/// Bounded 16 kHz mono float capture via AVAudioEngine (memory only).
///
/// At most `maxSeconds` are kept; at the cap, capture stops accepting
/// audio and `onTimeout` fires once. At most one recorder in the
/// process may capture at a time, repeated `start()` never installs
/// a second tap, and `stop()` is idempotent and clears the samples.
/// Callbacks run on an audio thread; dispatch to the main queue
/// before touching UI and do not call `stop()` synchronously from
/// a callback.
final class AudioRecorder {
    static let maxSeconds = 120
    static let maxSamples = 16000 * maxSeconds

    private let engine = AVAudioEngine()
    private let lock = NSLock()
    private var samples: [Float] = []
    private var tapInstalled = false
    private var accepting = false
    private var timeoutFired = false
    private var ownsActiveSlot = false

    // Process-wide single-recorder guard.
    private static let activeLock = NSLock()
    private static var active = false

    private(set) var isRecording = false

    enum RecorderError: Error, LocalizedError {
        case alreadyRecording
        case microphoneBusy
        case converterUnavailable

        var errorDescription: String? {
            switch self {
            case .alreadyRecording: return "already recording"
            case .microphoneBusy: return "microphone already in use by AvaType"
            case .converterUnavailable: return "audio converter unavailable"
            }
        }
    }

    func start(
        onTimeout: @escaping () -> Void = {},
        onError: @escaping (String) -> Void = { _ in }
    ) throws {
        lock.lock()
        if isRecording {
            lock.unlock()
            throw RecorderError.alreadyRecording
        }
        lock.unlock()

        AudioRecorder.activeLock.lock()
        if AudioRecorder.active {
            AudioRecorder.activeLock.unlock()
            throw RecorderError.microphoneBusy
        }
        AudioRecorder.active = true
        AudioRecorder.activeLock.unlock()
        lock.lock()
        ownsActiveSlot = true
        lock.unlock()

        do {
            let session = AVAudioSession.sharedInstance()
            try session.setCategory(.record, mode: .measurement)
            try session.setActive(true)

            let input = engine.inputNode
            let inputFormat = input.outputFormat(forBus: 0)
            guard let targetFormat = AVAudioFormat(
                commonFormat: .pcmFormatFloat32,
                sampleRate: 16000,
                channels: 1,
                interleaved: false
            ), let converter = AVAudioConverter(from: inputFormat, to: targetFormat) else {
                throw RecorderError.converterUnavailable
            }

            lock.lock()
            samples = []
            samples.reserveCapacity(AudioRecorder.maxSamples)
            accepting = true
            timeoutFired = false
            lock.unlock()

            input.installTap(onBus: 0, bufferSize: 4096, format: inputFormat) { [weak self] buffer, _ in
                guard let self else { return }
                let capacity = AVAudioFrameCount(
                    Double(buffer.frameLength) * 16000 / inputFormat.sampleRate + 1
                )
                guard let converted = AVAudioPCMBuffer(
                    pcmFormat: targetFormat, frameCapacity: capacity
                ) else { return }
                var error: NSError?
                converter.convert(to: converted, error: &error) { _, outStatus in
                    outStatus.pointee = .haveData
                    return buffer
                }
                if let error {
                    self.fail(message: error.localizedDescription, onError: onError)
                    return
                }
                guard let channel = converted.floatChannelData?[0] else { return }
                let chunk = Array(
                    UnsafeBufferPointer(start: channel, count: Int(converted.frameLength)))
                var fireTimeout = false
                self.lock.lock()
                if self.accepting {
                    let room = AudioRecorder.maxSamples - self.samples.count
                    if room > 0 {
                        self.samples.append(contentsOf: chunk.prefix(room))
                    }
                    if self.samples.count >= AudioRecorder.maxSamples {
                        self.accepting = false
                        if !self.timeoutFired {
                            self.timeoutFired = true
                            fireTimeout = true
                        }
                    }
                }
                self.lock.unlock()
                if fireTimeout { onTimeout() }
            }
            lock.lock()
            tapInstalled = true
            lock.unlock()

            engine.prepare()
            try engine.start()
            lock.lock()
            isRecording = true
            lock.unlock()
        } catch {
            teardown()
            throw error
        }
    }

    private func fail(message: String, onError: (String) -> Void) {
        lock.lock()
        let wasAccepting = accepting
        accepting = false
        lock.unlock()
        if wasAccepting { onError(message) }
    }

    /// Stop capture and return the samples. Idempotent: a second
    /// call returns an empty array. Samples are cleared either way.
    func stop() -> [Float] {
        teardown()
        lock.lock()
        defer { lock.unlock() }
        let captured = samples
        samples = []
        return captured
    }

    /// Stop capture and discard the samples.
    func cancel() {
        _ = stop()
    }

    private func teardown() {
        lock.lock()
        let hadTap = tapInstalled
        tapInstalled = false
        accepting = false
        let wasRecording = isRecording
        isRecording = false
        lock.unlock()

        if hadTap {
            engine.inputNode.removeTap(onBus: 0)
        }
        if engine.isRunning {
            engine.stop()
        }
        if hadTap || wasRecording {
            try? AVAudioSession.sharedInstance().setActive(false)
        }
        lock.lock()
        let owned = ownsActiveSlot
        ownsActiveSlot = false
        lock.unlock()
        if owned {
            AudioRecorder.activeLock.lock()
            AudioRecorder.active = false
            AudioRecorder.activeLock.unlock()
        }
    }
}
