import Foundation

/// Where a history entry came from.
enum HistorySource: String, Codable {
    case dictation, keyboard, shared
}

/// One saved transcript. Audio is never stored.
struct HistoryEntry: Codable, Identifiable, Equatable {
    var id: String { "\(timestampMillis)-\(text.hashValue)" }
    let text: String
    let language: String?
    let timestampMillis: Int64
    let source: HistorySource
}

/// Local-only transcript history in the App Group (mirrors
/// Android/desktop: keeping defaults on, capped, clearable,
/// never synced). App Group failures throw, like the bridge —
/// a save that did not happen is never claimed.
enum HistoryStore {
    static let maxEntries = 100
    static let maxTextChars = 20_000

    private static func defaults() throws -> UserDefaults {
        guard let defaults = UserDefaults(suiteName: AvaTypeBridge.appGroup)
        else {
            throw AvaTypeError.appGroupUnavailable(
                "App Group \(AvaTypeBridge.appGroup) defaults unavailable")
        }
        return defaults
    }

    static var keepHistory: Bool {
        get {
            let defaults = UserDefaults(suiteName: AvaTypeBridge.appGroup)
            // Absent key (upgrade/fresh install) means on, like desktop.
            return defaults?.object(forKey: "keep_history") as? Bool ?? true
        }
        set {
            UserDefaults(suiteName: AvaTypeBridge.appGroup)?
                .set(newValue, forKey: "keep_history")
        }
    }

    static func entries() -> [HistoryEntry] {
        guard let data = UserDefaults(suiteName: AvaTypeBridge.appGroup)?
            .data(forKey: "history_entries"),
            let decoded = try? JSONDecoder().decode(
                [HistoryEntry].self, from: data)
        else { return [] }
        return Array(decoded.prefix(maxEntries))
    }

    /// Save one entry when history keeping is on. Returns true
    /// only when the entry was actually stored.
    @discardableResult
    static func add(_ entry: HistoryEntry) -> Bool {
        guard keepHistory else { return false }
        let trimmed = entry.text.trimmingCharacters(
            in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else { return false }
        var all = entries()
        if all.first?.text == trimmed { return true }
        let stored = HistoryEntry(
            text: String(trimmed.prefix(maxTextChars)),
            language: entry.language,
            timestampMillis: entry.timestampMillis,
            source: entry.source)
        all.insert(stored, at: 0)
        return save(Array(all.prefix(maxEntries)))
    }

    static func remove(_ entry: HistoryEntry) {
        save(entries().filter {
            !($0.timestampMillis == entry.timestampMillis
                && $0.text == entry.text)
        })
    }

    static func clear() {
        UserDefaults(suiteName: AvaTypeBridge.appGroup)?
            .removeObject(forKey: "history_entries")
    }

    @discardableResult
    private static func save(_ entries: [HistoryEntry]) -> Bool {
        guard let defaults = try? defaults(),
              let data = try? JSONEncoder().encode(entries)
        else { return false }
        defaults.set(data, forKey: "history_entries")
        return true
    }
}
