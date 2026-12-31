import Foundation
import UIKit

/// AvaType theme tokens (0.5.2 pure-black system), shared by the
/// app and the keyboard extension through the App Group
/// preference. Same presets/accents as Android/desktop: pure
/// black is the default, violet is only a small accent, and the
/// recording colour stays semantic and distinct from the accent.
///
/// iOS limits, stated plainly: modes are pure-black / soft-dark /
/// light / system with a curated accent. There is no Material You
/// equivalent, and custom theme JSON import is not implemented on
/// iOS (Android/desktop have it); the keyboard extension only
/// reads the mode/accent the app stored.
enum ThemeMode: String {
    case pureBlack = "pure-black"
    case softDark = "soft-dark"
    case light
    case system

    /// Migration from <=0.5.1 (`dark`/`light`/`system`, absent =
    /// never chose): explicit light/system are respected; explicit
    /// dark and "no choice" land on pure-black, the direct
    /// successor of the old near-black default. Soft-dark is a
    /// new opt-in, never assigned silently.
    static func migrated(from stored: String?) -> ThemeMode {
        switch stored {
        case "light": return .light
        case "system": return .system
        case "soft-dark": return .softDark
        default: return .pureBlack // nil, "dark", "pure-black", junk
        }
    }

    func isDark(systemDark: Bool) -> Bool {
        switch self {
        case .pureBlack, .softDark: return true
        case .light: return false
        case .system: return systemDark
        }
    }
}

/// The 15 colour roles of theme format v1, as 0xRRGGBB ints.
struct AvaThemeColors {
    var bg: Int
    var surface: Int
    var surfaceRaised: Int
    var border: Int
    var text: Int
    var textMuted: Int
    var textFaint: Int
    var accent: Int
    var accentStrong: Int
    var onAccent: Int
    var focus: Int
    var recording: Int
    var success: Int
    var warning: Int
    var danger: Int

    static let pureBlack = AvaThemeColors(
        bg: 0x000000, surface: 0x0A0A0A, surfaceRaised: 0x141414,
        border: 0x262626, text: 0xFFFFFF, textMuted: 0xB8B8B8,
        textFaint: 0x8A8A8A, accent: 0xA78BFA,
        accentStrong: 0xC4B5FD, onAccent: 0x140A2E, focus: 0xC4B5FD,
        recording: 0x2DD4BF, success: 0x34D399, warning: 0xFBBF24,
        danger: 0xF87171)
    static let softDark = AvaThemeColors(
        bg: 0x121212, surface: 0x1B1B1B, surfaceRaised: 0x242424,
        border: 0x333333, text: 0xF2F2F2, textMuted: 0xC4C4C4,
        textFaint: 0x9A9A9A, accent: 0xA78BFA,
        accentStrong: 0xC4B5FD, onAccent: 0x140A2E, focus: 0xC4B5FD,
        recording: 0x2DD4BF, success: 0x34D399, warning: 0xFBBF24,
        danger: 0xF87171)
    static let light = AvaThemeColors(
        bg: 0xFAFAFA, surface: 0xFFFFFF, surfaceRaised: 0xFFFFFF,
        border: 0xD9D9D9, text: 0x111111, textMuted: 0x444444,
        textFaint: 0x666666, accent: 0x6D4AC8,
        accentStrong: 0x55339E, onAccent: 0xFFFFFF, focus: 0x55339E,
        recording: 0x0F766E, success: 0x047857, warning: 0x92400E,
        danger: 0xB91C1C)
}

/// Curated accents, same ids/values as Android. Each has a
/// light-theme variant; `white` becomes near-black there.
struct CuratedAccent {
    let id: String
    let darkHex: Int
    let lightHex: Int
}

enum AvaAccents {
    static let all: [CuratedAccent] = [
        CuratedAccent(id: "violet", darkHex: 0xA78BFA, lightHex: 0x6D4AC8),
        CuratedAccent(id: "mint", darkHex: 0x2DD4BF, lightHex: 0x0F766E),
        CuratedAccent(id: "blue", darkHex: 0x60A5FA, lightHex: 0x1D4ED8),
        CuratedAccent(id: "amber", darkHex: 0xFBBF24, lightHex: 0x92400E),
        CuratedAccent(id: "rose", darkHex: 0xFB7185, lightHex: 0xBE123C),
        CuratedAccent(id: "white", darkHex: 0xFFFFFF, lightHex: 0x111111),
    ]
    static let defaultId = "violet"

    static func normalized(_ id: String?) -> String {
        all.contains { $0.id == id } ? id! : defaultId
    }
}

enum AvaThemeResolver {
    /// Resolve mode + accent to concrete colours. The default
    /// violet accent leaves the shipped preset exact; any other
    /// accent re-derives accentStrong/focus/onAccent, and the
    /// recording colour moves to a fallback when the accent
    /// (e.g. mint) would make recording look idle.
    static func resolve(
        mode: ThemeMode, accentId: String, systemDark: Bool
    ) -> (colors: AvaThemeColors, dark: Bool) {
        let dark = mode.isDark(systemDark: systemDark)
        var colors: AvaThemeColors
        switch mode {
        case .pureBlack: colors = .pureBlack
        case .softDark: colors = .softDark
        case .light: colors = .light
        case .system: colors = dark ? .pureBlack : .light
        }
        let id = AvaAccents.normalized(accentId)
        if id != AvaAccents.defaultId,
           let accent = AvaAccents.all.first(where: { $0.id == id }) {
            let value = dark ? accent.darkHex : accent.lightHex
            colors.accent = value
            colors.accentStrong = mix(
                value, dark ? 0xFFFFFF : 0x000000, dark ? 0.25 : 0.20)
            colors.focus = colors.accentStrong
            colors.onAccent = bestOnColor(value)
            if !recordingDistinguishable(colors) {
                let fallbacks = dark
                    ? [0x2DD4BF, 0xFACC15, 0x38BDF8]
                    : [0x0F766E, 0xA16207, 0x0369A1]
                for candidate in fallbacks {
                    var trial = colors
                    trial.recording = candidate
                    if recordingDistinguishable(trial) {
                        colors = trial
                        break
                    }
                }
            }
        }
        return (colors, dark)
    }

    static func recordingDistinguishable(_ colors: AvaThemeColors) -> Bool {
        distance(colors.recording, colors.accent) >= 25 &&
            distance(colors.recording, colors.danger) >= 25
    }

    /// CIELAB delta-E*ab (same rule as avatype-core: >= 25).
    static func distance(_ a: Int, _ b: Int) -> Double {
        func lab(_ color: Int) -> [Double] {
            func lin(_ shift: Int) -> Double {
                let c = Double((color >> shift) & 0xFF) / 255.0
                return c <= 0.04045 ? c / 12.92
                    : pow((c + 0.055) / 1.055, 2.4)
            }
            let r = lin(16), g = lin(8), bl = lin(0)
            let xyz = [
                (r * 0.4124 + g * 0.3576 + bl * 0.1805) / 0.95047,
                r * 0.2126 + g * 0.7152 + bl * 0.0722,
                (r * 0.0193 + g * 0.1192 + bl * 0.9505) / 1.08883,
            ]
            let f = xyz.map {
                $0 > 0.008856 ? cbrt($0) : 7.787 * $0 + 16.0 / 116.0
            }
            return [116 * f[1] - 16, 500 * (f[0] - f[1]),
                    200 * (f[1] - f[2])]
        }
        let x = lab(a), y = lab(b)
        return zip(x, y).map { ($0 - $1) * ($0 - $1) }
            .reduce(0, +).squareRoot()
    }

    static func mix(_ a: Int, _ b: Int, _ fraction: Double) -> Int {
        func channel(_ shift: Int) -> Int {
            let from = Double((a >> shift) & 0xFF)
            let to = Double((b >> shift) & 0xFF)
            return Int(from + (to - from) * fraction)
        }
        return (channel(16) << 16) | (channel(8) << 8) | channel(0)
    }

    /// Black or white, whichever contrasts more on `background`.
    static func bestOnColor(_ background: Int) -> Int {
        func luminance(_ color: Int) -> Double {
            func linear(_ shift: Int) -> Double {
                let s = Double((color >> shift) & 0xFF) / 255
                return s <= 0.03928
                    ? s / 12.92
                    : pow((s + 0.055) / 1.055, 2.4)
            }
            return 0.2126 * linear(16) + 0.7152 * linear(8) +
                0.0722 * linear(0)
        }
        let bg = luminance(background)
        let onBlack = (bg + 0.05) / 0.05
        let onWhite = 1.05 / (bg + 0.05)
        return onBlack >= onWhite ? 0x000000 : 0xFFFFFF
    }
}

extension UIColor {
    convenience init(avaHex hex: Int) {
        self.init(
            red: CGFloat((hex >> 16) & 0xFF) / 255,
            green: CGFloat((hex >> 8) & 0xFF) / 255,
            blue: CGFloat(hex & 0xFF) / 255,
            alpha: 1)
    }
}
