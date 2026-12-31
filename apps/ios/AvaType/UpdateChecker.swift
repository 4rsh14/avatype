import Foundation

/// In-app update notice for the iOS main app (0.5.6).
///
/// Honest limit: iOS does not allow an app to update itself
/// outside the App Store, and AvaType is not on the App Store.
/// So this is notice + link only: throttled version.json check,
/// a non-blocking banner, and a button opening the project page
/// where the user gets the new build the same way they got this
/// one (sideload / store, if that ever exists). No download, no
/// install attempt, ever.
///
/// Main app only: this file lives in the AvaType target, not
/// Shared, so the keyboard extension contains no update code and
/// does no network checks. Preferences live in the main app's
/// standard defaults, not the App Group, for the same reason.
///
/// Privacy: one plain HTTPS GET of a static metadata file, at
/// most once per 6 hours on launch, fully opt-out in Settings.
/// No telemetry, account or identifier is sent; the User-Agent
/// is the bare app name. Offline failure on a launch check is
/// silent; a manual check reports its result.
enum UpdateChecker {
    static let versionJsonURL = URL(
        string: "https://4rsh14.github.io/avatype/version.json")!
    static let projectPageURL = URL(
        string: "https://4rsh14.github.io/avatype/")!
    static let checkInterval: TimeInterval = 6 * 60 * 60
    private static let maxMetadataBytes = 512 * 1024

    private static let enabledKey = "update_check_enabled"
    private static let lastCheckKey = "update_last_check_at"
    private static let skippedKey = "update_skipped_version"

    /// Opt-out: enabled unless the user turned it off.
    static var isEnabled: Bool {
        get {
            UserDefaults.standard.object(forKey: enabledKey) as? Bool
                ?? true
        }
        set { UserDefaults.standard.set(newValue, forKey: enabledKey) }
    }

    static var skippedVersion: String? {
        get { UserDefaults.standard.string(forKey: skippedKey) }
        set {
            if let newValue {
                UserDefaults.standard.set(newValue, forKey: skippedKey)
            } else {
                UserDefaults.standard.removeObject(forKey: skippedKey)
            }
        }
    }

    struct AvailableUpdate: Equatable {
        let version: String
        let notes: String
    }

    enum CheckResult: Equatable {
        case upToDate
        case available(AvailableUpdate)
        case failed
    }

    static var currentVersion: String {
        Bundle.main.object(
            forInfoDictionaryKey: "CFBundleShortVersionString")
            as? String ?? "0.0.0"
    }

    /// Launch check: returns an update to announce, or nil when
    /// opted out, throttled, up to date, skipped, or unreachable
    /// (silent). Records the attempt time before fetching so a
    /// failing network is also throttled.
    static func checkOnLaunch() async -> AvailableUpdate? {
        guard isEnabled else { return nil }
        let last = UserDefaults.standard.double(forKey: lastCheckKey)
        let now = Date().timeIntervalSince1970
        // A clock that moved backwards counts as due.
        guard last == 0 || now - last >= checkInterval || now < last
        else { return nil }
        UserDefaults.standard.set(now, forKey: lastCheckKey)
        guard case .available(let update) = await checkNow()
        else { return nil }
        return update.version == skippedVersion ? nil : update
    }

    /// Unthrottled check (Settings button; also used by the
    /// launch check after its throttle gate).
    static func checkNow() async -> CheckResult {
        var request = URLRequest(
            url: versionJsonURL, timeoutInterval: 15)
        request.setValue("AvaType", forHTTPHeaderField: "User-Agent")
        request.setValue(
            "application/json", forHTTPHeaderField: "Accept")
        do {
            // Stream with a hard cap enforced while receiving:
            // buffering first and checking after would let a
            // huge body exhaust memory before the cap applies.
            let (bytes, response) = try await URLSession.shared
                .bytes(for: request)
            guard let http = response as? HTTPURLResponse,
                http.statusCode == 200
            else { return .failed }
            if http.expectedContentLength > Int64(maxMetadataBytes) {
                return .failed
            }
            var data = Data()
            data.reserveCapacity(
                min(maxMetadataBytes, 64 * 1024))
            for try await byte in bytes {
                data.append(byte)
                if data.count > maxMetadataBytes {
                    return .failed
                }
            }
            return decide(
                metadata: data, currentVersion: currentVersion)
        } catch {
            return .failed
        }
    }

    /// Pure decision over a version.json document (schema v1,
    /// crates/avatype-update): newest stable, non-withdrawn
    /// release strictly newer than the running version. Anything
    /// malformed is `.failed`, never a guessed offer; a document
    /// with no newer release is `.upToDate`.
    static func decide(
        metadata: Data, currentVersion: String
    ) -> CheckResult {
        guard
            let root = try? JSONSerialization.jsonObject(
                with: metadata) as? [String: Any],
            (root["schema_version"] as? Int) == 1,
            let releases = root["releases"] as? [[String: Any]]
        else { return .failed }
        var best: AvailableUpdate?
        for release in releases {
            guard (release["channel"] as? String) == "stable",
                (release["withdrawn"] as? Bool) != true,
                let version = release["version"] as? String,
                isValidVersion(version),
                compareVersions(version, currentVersion) > 0
            else { continue }
            if let current = best,
                compareVersions(version, current.version) <= 0
            {
                continue
            }
            best = AvailableUpdate(
                version: version,
                notes: release["notes"] as? String ?? "")
        }
        return best.map(CheckResult.available) ?? .upToDate
    }

    /// Dotted numeric core with an optional -prerelease suffix.
    static func isValidVersion(_ version: String) -> Bool {
        let core = version.split(
            separator: "-", maxSplits: 1).first ?? ""
        let parts = core.split(separator: ".")
        return !parts.isEmpty && parts.count <= 4
            && parts.allSatisfy {
                !$0.isEmpty && $0.allSatisfy(\.isNumber)
            }
    }

    /// -1 / 0 / 1 semver-ish comparison: numeric core first
    /// (missing components are 0), then a release beats its own
    /// prereleases. Prerelease identifiers compare lexically —
    /// enough for stable-channel notices, and never offers a
    /// downgrade.
    static func compareVersions(_ a: String, _ b: String) -> Int {
        func split(_ v: String) -> ([Int], String?) {
            let pieces = v.split(separator: "-", maxSplits: 1)
            let core = (pieces.first ?? "")
                .split(separator: ".")
                .map { Int($0) ?? 0 }
            return (core, pieces.count > 1 ? String(pieces[1]) : nil)
        }
        let (coreA, preA) = split(a)
        let (coreB, preB) = split(b)
        for i in 0..<max(coreA.count, coreB.count) {
            let x = i < coreA.count ? coreA[i] : 0
            let y = i < coreB.count ? coreB[i] : 0
            if x != y { return x < y ? -1 : 1 }
        }
        switch (preA, preB) {
        case (nil, nil): return 0
        case (nil, _): return 1
        case (_, nil): return -1
        case let (x?, y?): return x == y ? 0 : (x < y ? -1 : 1)
        }
    }
}
