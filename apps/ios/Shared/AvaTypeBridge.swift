import Foundation

/// Typed error from the Rust core, mirroring the FFI error codes:
/// 0 ok, 1 invalid argument, 2 model missing, 3 model
/// corrupt/integrity, 4 download failure, 5 unsupported language,
/// 6 engine init failure, 7 invalid audio, 8 transcription failure,
/// 9 cancelled, 10 language detection failed, 11 unknown pack,
/// 12 internal.
enum AvaTypeError: Error, Equatable {
    case invalidArgument(String)
    case modelMissing(String)
    case modelCorrupt(String)
    case downloadFailure(String)
    case unsupportedLanguage(String)
    case engineInitFailure(String)
    case invalidAudio(String)
    case transcriptionFailure(String)
    case cancelled(String)
    case languageDetectionFailed(String)
    case unknownPack(String)
    case `internal`(String)
    /// App Group container/defaults unavailable (provisioning or
    /// Full Access problem). Not an FFI code; `code` reports 12.
    case appGroupUnavailable(String)

    init(code: Int32, message: String) {
        let text = message.isEmpty ? AvaTypeError.defaultMessage(code: code) : message
        switch code {
        case 1: self = .invalidArgument(text)
        case 2: self = .modelMissing(text)
        case 3: self = .modelCorrupt(text)
        case 4: self = .downloadFailure(text)
        case 5: self = .unsupportedLanguage(text)
        case 6: self = .engineInitFailure(text)
        case 7: self = .invalidAudio(text)
        case 8: self = .transcriptionFailure(text)
        case 9: self = .cancelled(text)
        case 10: self = .languageDetectionFailed(text)
        case 11: self = .unknownPack(text)
        default: self = .internal(text)
        }
    }

    var code: Int32 {
        switch self {
        case .invalidArgument: return 1
        case .modelMissing: return 2
        case .modelCorrupt: return 3
        case .downloadFailure: return 4
        case .unsupportedLanguage: return 5
        case .engineInitFailure: return 6
        case .invalidAudio: return 7
        case .transcriptionFailure: return 8
        case .cancelled: return 9
        case .languageDetectionFailed: return 10
        case .unknownPack: return 11
        case .internal, .appGroupUnavailable: return 12
        }
    }

    var message: String {
        switch self {
        case .invalidArgument(let m), .modelMissing(let m), .modelCorrupt(let m),
             .downloadFailure(let m), .unsupportedLanguage(let m),
             .engineInitFailure(let m), .invalidAudio(let m),
             .transcriptionFailure(let m), .cancelled(let m),
             .languageDetectionFailed(let m), .unknownPack(let m),
             .internal(let m), .appGroupUnavailable(let m):
            return m
        }
    }

    static func defaultMessage(code: Int32) -> String {
        switch code {
        case 1: return "invalid argument"
        case 2: return "model pack is not installed"
        case 3: return "model pack is corrupt or failed integrity check"
        case 4: return "model download failed"
        case 5: return "unsupported language for the selected pack"
        case 6: return "engine failed to initialise"
        case 7: return "invalid or empty audio"
        case 8: return "transcription failed"
        case 9: return "operation cancelled"
        case 10: return "no language selected or detection failed"
        case 11: return "unknown model pack"
        default: return "internal error"
        }
    }
}

extension AvaTypeError: LocalizedError {
    var errorDescription: String? { "[\(code)] \(message)" }
}

/// A validated language + model-pack selection.
struct AvaTypeSelection: Equatable {
    let language: String
    let pack: String
}

/// Dictation performance mode (0.5.4): how much of the phone's
/// CPU dictation may use. Stored in the shared defaults under
/// `dictation_perf`; the raw values are the cross-platform
/// contract ("auto"/"low"/"balanced"/"max", same strings on
/// Android and desktop). Unknown/missing values read as auto.
///
/// The keyboard extension never records or transcribes (iOS
/// keyboard extensions cannot access the microphone), so this
/// budget applies to the containing app's batch transcription.
/// Auto and balanced compute the same budget today, mirroring
/// Android; both ids stay stable so stored preferences never
/// need migration if they diverge.
enum DictationPerfMode: String, CaseIterable {
    case auto, low, balanced, max

    static func parse(_ raw: String?) -> DictationPerfMode {
        guard let raw else { return .auto }
        return DictationPerfMode(
            rawValue: raw.trimmingCharacters(in: .whitespaces)
                .lowercased()) ?? .auto
    }

    /// Engine thread budget on a device with `processors`
    /// active processors. iOS exposes no big/little topology,
    /// so auto/balanced use half the processors clamped to
    /// 2..4 (thermal-friendly, leaves cores for the UI), low
    /// is 2, max is 6; never above the processor count, and a
    /// single-core device gets 1. A 6-core iPhone: 3/2/3/6.
    func engineThreads(processors: Int) -> Int {
        let procs = Swift.max(1, processors)
        switch self {
        case .low:
            return min(2, procs)
        case .auto, .balanced:
            return min(Swift.max(procs / 2, 2), 4, procs)
        case .max:
            return min(6, procs)
        }
    }

    /// Budget for this device under the stored mode.
    static func currentEngineThreads() -> Int {
        AppPrefs.dictationPerfMode.engineThreads(
            processors: ProcessInfo.processInfo.activeProcessorCount)
    }
}

/// Swift wrapper over the avatype-ffi C ABI (Rust core + TinyASR).
///
/// The model lives in the App Group container so the containing app
/// downloads it once; the keyboard extension only reads shared text
/// (iOS keyboard extensions cannot access the microphone, so the
/// containing app records). Transcription is batch mode: a complete
/// recording is transcribed after the user stops. There is no live
/// or streaming transcription.
///
/// Thread safety: all engine state and FFI calls are serialised on a
/// private serial queue, so concurrent callers cannot race engine
/// creation/free or interleave downloads. Blocking calls
/// (`ensureModel`, `transcribe`) must be made off the main thread.
enum AvaTypeBridge {
    static let appGroup = "group.app.avatype"

    private static let queue = DispatchQueue(label: "app.avatype.bridge")

    // Only touched on `queue`.
    private static var engine: OpaquePointer?
    private static var loadedPack = ""
    /// Thread budget the loaded engine was created with.
    private static var loadedThreads = 0

    // Download cancel-before-start flag; guarded by its own lock so
    // it can be set while a download holds `queue`.
    private static let cancelLock = NSLock()
    private static var cancelRequested = false
    /// Native cancel token of the in-flight download, nil when idle.
    /// Guarded by cancelLock.
    private static var activeCancelToken: OpaquePointer?

    /// Model directory inside the App Group container.
    ///
    /// Throws `appGroupUnavailable` when the container is nil
    /// (missing/mismatched App Group entitlement or provisioning)
    /// instead of silently falling back to Application Support,
    /// which the keyboard extension could never see and which
    /// would split model/selection state between the two targets.
    static func modelDir() throws -> String {
        guard let base = FileManager.default
            .containerURL(forSecurityApplicationGroupIdentifier: appGroup)
        else {
            throw AvaTypeError.appGroupUnavailable(
                "App Group \(appGroup) container unavailable; "
                + "check the App Group entitlement/provisioning "
                + "for both the app and the keyboard extension")
        }
        let dir = base.appendingPathComponent("models", isDirectory: true)
        do {
            try FileManager.default.createDirectory(
                at: dir, withIntermediateDirectories: true)
        } catch {
            throw AvaTypeError.appGroupUnavailable(
                "cannot create model directory in App Group "
                + "\(appGroup): \(error.localizedDescription)")
        }
        return dir.path
    }

    private static var sharedDefaults: UserDefaults? {
        UserDefaults(suiteName: appGroup)
    }

    /// Shared defaults, or an explicit error. A nil suite means
    /// the App Group is not provisioned for this target; writing
    /// through `sharedDefaults?.set` would silently no-op and the
    /// selection/pending text would vanish without any signal.
    private static func requireSharedDefaults() throws -> UserDefaults {
        guard let defaults = sharedDefaults else {
            throw AvaTypeError.appGroupUnavailable(
                "App Group \(appGroup) defaults unavailable; "
                + "check the App Group entitlement/provisioning "
                + "and Allow Full Access for the keyboard")
        }
        return defaults
    }

    // MARK: - Language / pack selection (no silent defaults)

    /// Persisted language code, or nil when the user has not chosen.
    static var selectedLanguage: String? {
        let value = sharedDefaults?.string(forKey: "language")
        return (value?.isEmpty == false) ? value : nil
    }

    /// Persisted model pack, or nil when the user has not chosen.
    static var selectedPack: String? {
        let value = sharedDefaults?.string(forKey: "pack")
        return (value?.isEmpty == false) ? value : nil
    }

    /// The persisted selection, validated: the language must exist,
    /// the pack must be known, and the pack must cover the
    /// language (any of its covering packs, not only the
    /// smallest). Legacy installs that persisted only a language
    /// are migrated by deriving (and persisting) that language's
    /// pack; an unknown legacy language is an error, never a
    /// fallback.
    ///
    /// If the stored pack is no longer installed but another
    /// covering pack is (e.g. en-fa was deleted while en-km
    /// remains, for English), the selection resolves to the
    /// smallest installed covering pack and persists it, so
    /// availability, download and transcription all agree. When
    /// no covering pack is installed the stored pack is kept as
    /// the download target.
    static func selection() throws -> AvaTypeSelection {
        // Distinguish "App Group broken" from "nothing chosen yet":
        // the former is a provisioning error, not a prompt to pick
        // a language that then cannot be persisted.
        let defaults = try requireSharedDefaults()
        guard let language = selectedLanguage else {
            throw AvaTypeError.languageDetectionFailed(
                "no dictation language selected yet")
        }
        guard let entry = allLanguages.first(where: { $0.code == language }) else {
            throw AvaTypeError.unsupportedLanguage("unsupported language: \(language)")
        }
        guard let pack = selectedPack else {
            try setLanguage(language)
            return AvaTypeSelection(
                language: language, pack: selectedPack ?? entry.pack)
        }
        guard ModelPacks.allPackIds.contains(pack) else {
            throw AvaTypeError.unknownPack("unknown model pack: \(pack)")
        }
        guard entry.packs.contains(pack) else {
            throw AvaTypeError.unsupportedLanguage(
                "language \(language) does not belong to pack \(pack)")
        }
        if !isPackInstalled(pack),
           let installed = entry.packs.first(where: { isPackInstalled($0) }) {
            defaults.set(installed, forKey: "pack")
            return AvaTypeSelection(language: language, pack: installed)
        }
        return AvaTypeSelection(language: language, pack: pack)
    }

    /// Selection if one is validly persisted, else nil (for UI state).
    static func selectionOrNil() -> AvaTypeSelection? {
        try? selection()
    }

    /// Persist a language together with its resolved model pack:
    /// the current pack when it covers the language and is
    /// installed, else the smallest installed covering pack
    /// (zero download), else the smallest covering pack to
    /// download. Installed state is queried per covering pack
    /// through the core (`avatype_model_installed_pack`).
    static func setLanguage(_ code: String) throws {
        guard let entry = allLanguages.first(where: { $0.code == code }) else {
            throw AvaTypeError.unsupportedLanguage("unsupported language: \(code)")
        }
        let defaults = try requireSharedDefaults()
        let installed = Set(entry.packs.filter { isPackInstalled($0) })
        let pack = ModelPacks.resolvePack(
            entry, installed: installed, currentPack: selectedPack)
            ?? entry.pack
        defaults.set(entry.code, forKey: "language")
        defaults.set(pack, forKey: "pack")
    }

    // MARK: - Last error

    /// Typed error from the core's last-error state. Call immediately
    /// after the failing FFI call, on the same thread (inside the
    /// same `queue` block). `fallback` is used when the core
    /// recorded no error.
    private static func lastError(fallback: Int32) -> AvaTypeError {
        let code = avatype_last_error_code()
        var message = ""
        if let raw = avatype_last_error_message() {
            message = String(cString: raw)
            avatype_string_free(raw)
        }
        return AvaTypeError(code: code != 0 ? code : fallback, message: message)
    }

    // MARK: - Model download

    static func isModelInstalled() throws -> Bool {
        let pack = try selection().pack
        let dir = try modelDir()
        return queue.sync {
            avatype_model_installed_pack(dir, pack) == 1
        }
    }

    /// Whether an arbitrary pack is installed, for the Models
    /// list. Needs no selection and never throws: an unavailable
    /// App Group or unknown pack reads as "not downloaded".
    static func isPackInstalled(_ pack: String) -> Bool {
        guard let dir = try? modelDir() else { return false }
        return queue.sync {
            avatype_model_installed_pack(dir, pack) == 1
        }
    }

    /// Cancel the in-flight download via the native cancel token
    /// (cooperative: stops between chunks/retries, partial files
    /// stay for resume, ensureModel throws code 9), or a
    /// not-yet-started one.
    static func requestCancelDownload() {
        cancelLock.lock()
        cancelRequested = true
        let token = activeCancelToken
        cancelLock.unlock()
        if let token {
            avatype_cancel_token_request(token)
        }
    }

    private static func consumeCancelRequest() -> Bool {
        cancelLock.lock()
        defer { cancelLock.unlock() }
        let value = cancelRequested
        cancelRequested = false
        return value
    }

    /// Blocking download; call off the main thread. Concurrent calls
    /// are deduplicated by the serial queue and re-check
    /// installation, so the pack is downloaded at most once.
    /// `progress` receives (downloaded, total) byte counts from the
    /// core on an unspecified thread.
    static func ensureModel(
        progress: ((UInt64, UInt64) -> Void)? = nil
    ) throws {
        let pack = try selection().pack
        let dir = try modelDir()
        try queue.sync {
            if avatype_model_installed_pack(dir, pack) == 1 { return }
            if consumeCancelRequest() {
                throw AvaTypeError.cancelled("model download cancelled")
            }
            let box = ProgressBox(progress)
            let ctx = Unmanaged.passRetained(box).toOpaque()
            defer { Unmanaged<ProgressBox>.fromOpaque(ctx).release() }
            let token = avatype_cancel_token_create()
            cancelLock.lock()
            activeCancelToken = token
            let preCancelled = cancelRequested
            cancelLock.unlock()
            defer {
                cancelLock.lock()
                activeCancelToken = nil
                cancelLock.unlock()
                avatype_cancel_token_free(token)
            }
            if preCancelled {
                avatype_cancel_token_request(token)
            }
            let rc = avatype_ensure_model_pack_cancellable(
                dir, pack,
                { downloaded, total, rawCtx in
                    guard let rawCtx else { return }
                    let box = Unmanaged<ProgressBox>.fromOpaque(rawCtx)
                        .takeUnretainedValue()
                    box.progress?(downloaded, total)
                },
                ctx, token)
            if rc != 0 {
                throw lastError(fallback: 4)
            }
            _ = consumeCancelRequest()
        }
    }

    private final class ProgressBox {
        let progress: ((UInt64, UInt64) -> Void)?
        init(_ progress: ((UInt64, UInt64) -> Void)?) { self.progress = progress }
    }

    // MARK: - Offline speech translation
    //
    // TinyTranslate primary any-to-any (82 languages incl. all 73
    // speech languages), Bergamot fa<->en light/fast fallback.
    // FFI/bridge compile in CI; a settings UI in the containing
    // app is still a follow-up (as in 0.5.9), and the keyboard
    // extension cannot access the microphone (Apple restriction).

    /// Translation status as JSON: Bergamot pairs + tinytranslate
    /// core/language/direction state (see
    /// `avatype_translation_status`). Blocking; call off the main
    /// thread.
    static func translationStatus() throws -> String {
        let dir = try modelDir()
        return try queue.sync {
            guard let raw = avatype_translation_status(dir) else {
                throw lastError(fallback: 12)
            }
            defer { avatype_string_free(raw) }
            return String(cString: raw)
        }
    }

    /// Download one pinned Bergamot pair after explicit user
    /// consent. Blocking; call off the main thread.
    static func ensureTranslation(source: String, target: String) throws {
        try ensureTranslation(
            engine: "bergamot", source: source, target: target)
    }

    /// Download one direction with an explicit engine ("auto" =
    /// TinyTranslate primary, "tinytranslate", "bergamot") after
    /// explicit user consent. Blocking; call off the main thread.
    static func ensureTranslation(
        engine: String, source: String, target: String
    ) throws {
        let dir = try modelDir()
        try queue.sync {
            let rc = avatype_translation_ensure_engine(
                dir, engine, source, target, nil, nil)
            if rc != 0 {
                throw lastError(fallback: 4)
            }
        }
    }

    /// Delete one downloaded direction from an engine
    /// (TinyTranslate shared files other directions need survive).
    /// Returns bytes freed. Blocking; call off the main thread.
    static func deleteTranslation(
        engine: String, source: String, target: String
    ) throws -> Int64 {
        let dir = try modelDir()
        return try queue.sync {
            let freed = avatype_translation_delete_engine(
                dir, engine, source, target)
            if freed < 0 {
                throw lastError(fallback: 12)
            }
            return freed
        }
    }

    /// Translate one finalized segment offline (auto engine).
    /// Throws (including model-not-downloaded, code 2) so the
    /// caller can commit the original text instead. Blocking;
    /// call off the main thread.
    static func translateText(
        _ text: String, source: String, target: String
    ) throws -> String {
        try translateText(
            text, source: source, target: target,
            engine: "auto", beam: 1)
    }

    /// Like `translateText` with explicit engine + beam (1..4).
    static func translateText(
        _ text: String, source: String, target: String,
        engine: String, beam: UInt8
    ) throws -> String {
        let dir = try modelDir()
        return try queue.sync {
            guard let raw = avatype_translate_text_engine(
                dir, text, source, target, engine, beam
            ) else {
                throw lastError(fallback: 12)
            }
            defer { avatype_string_free(raw) }
            return String(cString: raw)
        }
    }

    // MARK: - Batch transcription

    /// Batch-transcribe a complete recording. `lang` must belong to
    /// the selected pack, or be "auto" for core-side detection.
    /// Returns "" when nothing was heard. Blocking; call off the
    /// main thread.
    static func transcribe(samples: [Float], lang: String) throws -> String {
        guard !samples.isEmpty else {
            throw AvaTypeError.invalidAudio("empty recording")
        }
        let selection = try selection()
        if lang != "auto" {
            let entry = allLanguages.first(where: { $0.code == lang })
            guard entry?.packs.contains(selection.pack) == true else {
                throw AvaTypeError.unsupportedLanguage(
                    "language \(lang) is not in pack \(selection.pack)")
            }
        }
        let dir = try modelDir()
        return try queue.sync {
            // Reload when the pack or the dictation-perf thread
            // budget changed since load (0.5.4: computed budget
            // instead of a hardcoded 4). No live sessions exist
            // on iOS, so the reload is immediate on next use;
            // a perf-setting change applies from the next
            // dictation.
            let threads = DictationPerfMode.currentEngineThreads()
            if engine != nil
                && (loadedPack != selection.pack
                    || loadedThreads != threads) {
                avatype_engine_free(engine)
                engine = nil
                loadedPack = ""
                loadedThreads = 0
            }
            if engine == nil {
                engine = avatype_engine_create_pack(
                    dir, selection.pack, Int32(threads))
                if engine == nil {
                    throw lastError(fallback: 6)
                }
                loadedPack = selection.pack
                loadedThreads = threads
            }
            guard let engine else {
                throw lastError(fallback: 6)
            }
            let out = samples.withUnsafeBufferPointer { buf in
                avatype_transcribe(engine, buf.baseAddress, buf.count, lang)
            }
            guard let out else {
                throw lastError(fallback: 8)
            }
            defer { avatype_string_free(out) }
            let text = String(cString: out)
            if text.isEmpty && avatype_last_error_code() != 0 {
                throw lastError(fallback: 8)
            }
            return text
        }
    }

    // MARK: - Shared text handoff (app -> keyboard extension)

    /// Store text for the keyboard extension. Throws when the
    /// App Group is unavailable so the caller can tell the user
    /// to copy/share instead of claiming the keyboard has it.
    static func storePendingText(_ text: String) throws {
        try requireSharedDefaults().set(text, forKey: "pendingText")
    }

    /// Pending text without consuming it (keyboard status peek).
    /// Throws when the App Group is unavailable, so "no text" and
    /// "cannot read the shared slot" are distinguishable in UI.
    static func peekPendingText() throws -> String? {
        let text = try requireSharedDefaults()
            .string(forKey: "pendingText")
        return (text?.isEmpty == false) ? text : nil
    }

    /// Consume the pending text. Throws when the App Group is
    /// unavailable; returns nil only when the slot is empty.
    static func takePendingText() throws -> String? {
        let defaults = try requireSharedDefaults()
        guard let text = defaults.string(forKey: "pendingText"),
              !text.isEmpty else { return nil }
        defaults.removeObject(forKey: "pendingText")
        return text
    }
}
