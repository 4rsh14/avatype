import Foundation

/// Swift wrapper over the avatype-ffi C ABI (Rust core + TinyASR).
/// The model lives in the App Group container so the containing app
/// downloads it once; the keyboard extension only reads shared text.
enum AvaTypeBridge {
    static let appGroup = "group.app.avatype"

    static var modelDir: String {
        let base = FileManager.default
            .containerURL(forSecurityApplicationGroupIdentifier: appGroup)
            ?? FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
        let dir = base.appendingPathComponent("models", isDirectory: true)
        try? FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        return dir.path
    }

    /// Selected dictation language (any of the 73), persisted in the
    /// App Group so app and keyboard agree.
    static var language: String {
        get { sharedDefaults?.string(forKey: "language") ?? "fa" }
        set { sharedDefaults?.set(newValue, forKey: "language") }
    }

    static var pack: String {
        allLanguages.first { $0.code == language }?.pack ?? "en-fa"
    }

    static var isModelInstalled: Bool {
        avatype_model_installed_pack(modelDir, pack) == 1
    }

    /// Blocking download; call off the main thread.
    static func ensureModel() -> Bool {
        avatype_ensure_model_pack(modelDir, pack, nil, nil) == 0
    }

    private static var engine: OpaquePointer?
    private static var loadedPack = ""

    static func transcribe(samples: [Float], lang: String) -> String {
        if engine != nil && loadedPack != pack {
            avatype_engine_free(engine)
            engine = nil
        }
        if engine == nil {
            engine = avatype_engine_create_pack(modelDir, pack, 4)
            loadedPack = pack
        }
        guard let engine else { return "" }
        let out = samples.withUnsafeBufferPointer { buf in
            avatype_transcribe(engine, buf.baseAddress, buf.count, lang)
        }
        guard let out else { return "" }
        defer { avatype_string_free(out) }
        return String(cString: out)
    }

    // MARK: - Shared text handoff (app -> keyboard extension)

    private static var sharedDefaults: UserDefaults? {
        UserDefaults(suiteName: appGroup)
    }

    static func storePendingText(_ text: String) {
        sharedDefaults?.set(text, forKey: "pendingText")
    }

    static func takePendingText() -> String? {
        guard let text = sharedDefaults?.string(forKey: "pendingText"),
              !text.isEmpty else { return nil }
        sharedDefaults?.removeObject(forKey: "pendingText")
        return text
    }
}
